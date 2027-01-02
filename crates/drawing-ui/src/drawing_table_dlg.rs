//! Drawing editor: Onshape's BOM table and Cut list table dialogs (live
//! drawing/188, help cutlist-table-01): Insert + the source (an assembly
//! for BOMs, a Part Studio with frames for cut lists, from the drawing's
//! views), Template "Follow assembly" and BOM type (BOM only), Order, and
//! Select fixed corner. The table's outline follows the cursor; a click
//! places it.

use crate::drawing_view::*;
use crate::os_ui::OsDropdownExt as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use noshape_model::drawing::views::{self, SourceKey};
use noshape_model::drawing::{TableCorner, TableKind, ViewId};

/// The room of the names in the properties of a table; the narrower dialogs that insert one have 20 px less.
pub(crate) const NAMES: f32 = 92.;

/// A dialog that inserts a table; the new look has room for the whole names of its choices.
pub(crate) fn insert_width() -> f32 {
    noshape_ui::padded_side(210., 252.)
}

const CORNERS: [TableCorner; 4] = [TableCorner::TopLeft, TableCorner::TopRight, TableCorner::BottomLeft, TableCorner::BottomRight];

/// BOM / cut list table dialog state.
pub struct TableDlg {
    pub kind: TableTool,
    /// The table edited (BOM / Cut list table properties); None while inserting.
    pub table: Option<u64>,
    original: Option<(TableKind, TableCorner)>,
    /// The view whose source the table lists.
    pub view: Option<ViewId>,
    pub structured: bool,
    /// Structured - Top level (else Multi level).
    pub top_level: bool,
    pub bottom_to_top: bool,
    pub corner: TableCorner,
    /// Template: "Noshape Default BOM" (else "Follow assembly").
    pub default_template: bool,
    /// A BOM of an assembly no view of the sheet shows (this document's or
    /// another one's; drawing.md TB14), instead of `view`'s.
    pub bom_source: Option<noshape_model::drawing::BomSource>,
    /// BOM data: an uploaded file's rows (the first the header), placed as a
    /// static table (help bom_table: "BOM data (an uploaded file)").
    pub bom_data: Option<Vec<Vec<String>>>,
    /// A cut list's composite part, from Insert › Select a composite part (live2 2278).
    pub cut_source: Option<noshape_model::drawing::CompositeSource>,
}

impl DrawingEditor {
    /// Views of the current sheet whose source suits the table (assemblies
    /// for BOMs, Part Studios for cut lists), one per source, with names.
    pub(crate) fn table_sources(&self, kind: TableTool) -> Vec<(ViewId, String)> {
        let sheet = self.current_sheet();
        let mut seen: Vec<SourceKey> = Vec::new();
        let mut out = Vec::new();
        for v in sheet.real_views() {
            let Some((key, _)) = views::view_source(sheet, v.id) else { continue };
            let Some(src) = self.sources.get(&key) else { continue };
            let fits = match kind {
                TableTool::Bom => src.assembly,
                // A Part Studio with frames (live: none listed for a plain block).
                TableTool::CutList => !src.assembly && !src.context.frame_members.is_empty(),
                _ => false,
            };
            if fits && !seen.contains(&key) {
                seen.push(key);
                out.push((v.id, src.name.clone()));
            }
        }
        out
    }

    /// Create / drop the dialog with the BOM table and Cut list table tools.
    pub fn sync_table_dlg(&mut self) {
        let kind = match &self.tool {
            Tool::Table { kind: k @ (TableTool::Bom | TableTool::CutList), .. } => Some(*k),
            _ => None,
        };
        match kind {
            Some(k) if self.table_dlg.as_ref().is_none_or(|d| d.kind != k) => {
                // The selected view (if it fits), else the first fitting one.
                let sources = self.table_sources(k);
                let preferred = match &self.tool {
                    Tool::Table { view: Some(v), .. } => sources.iter().find(|(x, _)| x == v).map(|s| s.0),
                    _ => None,
                };
                let view = preferred.or_else(|| sources.first().map(|s| s.0));
                self.table_dlg = Some(TableDlg { kind: k, table: None, original: None, view, structured: false, top_level: false, bottom_to_top: false, corner: TableCorner::TopRight, default_template: false, bom_source: None, bom_data: None, cut_source: None });
            }
            Some(_) => {}
            // The properties dialog of a placed table stays.
            None if self.table_dlg.as_ref().is_some_and(|d| d.table.is_none()) => {
                self.table_dlg = None;
                self.close_composite_chooser();
            }
            None => {}
        }
    }

    /// Right-click › BOM table properties… / Cut list table properties….
    pub fn open_table_props(&mut self, id: u64, cx: &mut Context<Self>) {
        let Some(t) = self.current_sheet().table(id).cloned() else { return };
        let default_template = matches!(t.kind, TableKind::Bom { default_template: true, .. });
        let bom_source = match &t.kind {
            TableKind::Bom { source, .. } => source.clone(),
            _ => None,
        };
        let cut_source = match &t.kind {
            TableKind::CutList { source, .. } => source.clone(),
            _ => None,
        };
        let (kind, view, structured, top_level, bottom_to_top) = match t.kind {
            TableKind::Bom { view, structured, top_level, bottom_to_top, .. } => (TableTool::Bom, view, structured, top_level, bottom_to_top),
            TableKind::CutList { view, bottom_to_top, .. } => (TableTool::CutList, view, false, false, bottom_to_top),
            _ => return,
        };
        self.tool = Tool::Select;
        self.table_dlg = Some(TableDlg { kind, table: Some(id), original: Some((t.kind.clone(), t.corner)), view: Some(view), structured, top_level, bottom_to_top, corner: t.corner, default_template, bom_source, bom_data: None, cut_source });
        cx.notify();
    }

    /// Editing a table: apply the dialog live.
    pub(crate) fn apply_table_dlg(&mut self, cx: &mut Context<Self>) {
        if let Some(d) = &self.table_dlg
            && let Some(id) = d.table
        {
            let (structured_v, top_v, bottom, corner, template, src) = (d.structured, d.top_level, d.bottom_to_top, d.corner, d.default_template, d.bom_source.clone());
            self.edit_table(id, if d.kind == TableTool::Bom { "BOM table properties" } else { "Cut list table properties" }, cx, |t| {
                match &mut t.kind {
                    TableKind::Bom { structured, top_level, bottom_to_top, default_template, source, .. } => (*structured, *top_level, *bottom_to_top, *default_template, *source) = (structured_v, top_v, bottom, template, src),
                    TableKind::CutList { bottom_to_top, .. } => *bottom_to_top = bottom,
                    _ => {}
                }
                t.corner = corner;
            });
        }
        cx.notify();
    }

    /// BOM data…: a CSV file (this document's, another one's or imported)
    /// as the table's rows.
    pub(crate) fn pick_bom_data(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let ed = cx.entity().downgrade();
        crate::drawing_hooks::pick_file(self.doc.clone(), "BOM data", &[noshape_model::file_tab::FileKind::Csv], &["csv"], window, cx, move |file, _, cx| {
            let text = file.bytes().map(|b| String::from_utf8_lossy(&b).to_string()).unwrap_or_default();
            let rows = noshape_scene::drawing_tools::table_edit::parse_csv(&text);
            let _ = ed.update(cx, |t, cx| {
                if let Some(d) = &mut t.table_dlg
                    && !rows.is_empty()
                {
                    d.bom_data = Some(rows);
                    d.bom_source = None;
                }
                t.update_preview(cx);
                cx.notify();
            });
        });
    }

    pub fn close_table_dlg(&mut self, accept: bool, cx: &mut Context<Self>) {
        let Some(d) = self.table_dlg.take() else { return };
        self.close_composite_chooser();
        match (d.table, d.original) {
            (Some(id), Some((kind, corner))) if !accept => self.edit_table(id, "Table properties", cx, |t| {
                t.kind = kind;
                t.corner = corner;
            }),
            (None, _) => self.tool = Tool::Select,
            _ => {}
        }
        // The placement preview goes with it (qa DWG-TABLE-ESC-GHOST).
        self.update_preview(cx);
        cx.notify();
    }

    /// Right-click with cells of a general table selected (help
    /// drawings-table-contextmenu-04): Insert ▸ Column Left / Column Right /
    /// Row Above / Row Below, Remove ▸, Duplicate ▸ | Size ▸ | Merge ▸,
    /// Unmerge, Resize… | Copy.
    pub fn general_cell_entries(&self, t: &noshape_model::drawing::Table, cs: crate::drawing_cells::CellSel) -> Vec<MenuEntry> {
        let id = t.id;
        let (r0, r1, c0, c1) = (*cs.rows().start(), *cs.rows().end(), *cs.cols().start(), *cs.cols().end());
        // Duplicate ▸ leaves nothing selected, the Cell panel closed.
        let edit = |label: &'static str, f: Box<dyn Fn(&mut noshape_model::drawing::Table)>| {
            let f = std::rc::Rc::new(f);
            MenuEntry::item(label, move |ed, _, cx| {
                let f = f.clone();
                ed.cell_sel = None;
                ed.selection.clear();
                ed.edit_table(id, label, cx, move |t| f(t));
            })
        };
        // Insert ▸ keeps the Cell panel and its cell, moved along by a row above or a column left (live
        // drw-table-insert-row-1122: Row Below, the top-right cell stays selected).
        let insert = |label: &'static str, shift: (usize, usize), f: Box<dyn Fn(&mut noshape_model::drawing::Table)>| {
            let f = std::rc::Rc::new(f);
            MenuEntry::item(label, move |ed, _, cx| {
                let f = f.clone();
                ed.edit_table(id, label, cx, move |t| f(t));
                if let Some(c) = ed.cell_sel.as_mut().filter(|c| c.table == id) {
                    c.a = (c.a.0 + shift.0, c.a.1 + shift.1);
                    c.b = (c.b.0 + shift.0, c.b.1 + shift.1);
                    cx.notify();
                }
            })
        };
        // Merge ▸ and Unmerge keep the cells selected (live2 drw-table-cells-merge s12, -unmerge s15: the Cell panel
        // stays, Merge / Unmerge swapped).
        let keep = |label: &'static str, f: Box<dyn Fn(&mut noshape_model::drawing::Table)>| {
            let f = std::rc::Rc::new(f);
            MenuEntry::item(label, move |ed, _, cx| {
                let f = f.clone();
                ed.edit_table(id, label, cx, move |t| f(t));
            })
        };
        // Remove ▸ Columns / Rows: one cell stays selected where the first removed one was (live: its Cell panel
        // stays open).
        let remove = |label: &'static str, f: Box<dyn Fn(&mut noshape_model::drawing::Table)>| {
            let f = std::rc::Rc::new(f);
            MenuEntry::item(label, move |ed, _, cx| {
                let f = f.clone();
                ed.cell_sel = None;
                ed.edit_table(id, label, cx, move |t| f(t));
                let dims = ed.current_sheet().table(id).and_then(|t| match &t.kind {
                    noshape_model::drawing::TableKind::General { cells, .. } => Some((cells.len(), cells.first().map_or(0, Vec::len))),
                    _ => None,
                });
                if let Some((rows, cols)) = dims.filter(|d| d.0 > 0 && d.1 > 0) {
                    let at = (r0.min(rows - 1), c0.min(cols - 1));
                    ed.cell_sel = Some(crate::drawing_cells::CellSel { table: id, a: at, b: at });
                    cx.notify();
                }
            })
        };
        let mut out = vec![
            MenuEntry::Submenu(
                "Insert".into(),
                vec![
                    insert("Column Left", (0, 1), Box::new(move |t| t.insert_col(c0))),
                    insert("Column Right", (0, 0), Box::new(move |t| t.insert_col(c1 + 1))),
                    insert("Row Above", (1, 0), Box::new(move |t| t.insert_row(r0))),
                    insert("Row Below", (0, 0), Box::new(move |t| t.insert_row(r1 + 1))),
                ],
            ),
            MenuEntry::Submenu(
                "Remove".into(),
                vec![
                    remove("Columns", Box::new(move |t| {
                        for c in (c0..=c1).rev() {
                            t.delete_col(c);
                        }
                    })),
                    remove("Rows", Box::new(move |t| {
                        for r in (r0..=r1).rev() {
                            t.delete_row(r);
                        }
                    })),
                ],
            ),
            MenuEntry::Submenu("Duplicate".into(), vec![edit("Columns", Box::new(move |t| t.duplicate_cols(c0, c1))), edit("Rows", Box::new(move |t| t.duplicate_rows(r0, r1)))]),
            MenuEntry::Separator,
        ];
        let mut size = self.size_entries(t, cs);
        let resize = size.pop();
        out.extend(size);
        out.push(MenuEntry::Separator);
        // Live drawing/538: Merge ▸ All / Horizontal / Vertical (greyed for
        // one cell); a block has no Resize….
        let multi = r1 > r0 || c1 > c0;
        // (Horizontal needs two columns, Vertical two rows: live2 drw-table-cells-merge s11, one row's Vertical greyed.)
        let merge = vec![
            keep("All", Box::new(move |t| {
                t.merge_cells((r0, c0), (r1, c1));
            })),
            keep("Horizontal", Box::new(move |t| {
                for r in r0..=r1 {
                    t.merge_cells((r, c0), (r, c1));
                }
            }))
            .disabled(c1 == c0),
            keep("Vertical", Box::new(move |t| {
                for c in c0..=c1 {
                    t.merge_cells((r0, c), (r1, c));
                }
            }))
            .disabled(r1 == r0),
        ]
        .into_iter()
        .collect();
        // Live (behaviours 1498, qa DWG-CELL-MERGE-GREY): for one cell
        // "Merge ▸" itself is greyed (an empty submenu).
        // (A merged cell is a block too: live2 drw-table-cells-unmerge s14, Merge ▸ offered on it.)
        let block = multi || t.merge_at(r0, c0).is_some_and(|m| m.rows > 1 || m.cols > 1);
        out.push(MenuEntry::Submenu("Merge".into(), if block { merge } else { Vec::new() }));
        // Unmerge leaves the block it split selected (live2 drw-table-cells-unmerge s15: Merge enabled again).
        let merged = t.merge_at(r0, c0);
        out.push(
            MenuEntry::item("Unmerge", move |ed, _, cx| {
                if let Some(m) = merged {
                    ed.cell_sel = Some(crate::drawing_cells::CellSel { table: id, a: (m.row, m.col), b: (m.row + m.rows - 1, m.col + m.cols - 1) });
                }
                ed.edit_table(id, "Unmerge", cx, move |t| {
                    t.unmerge(r0, c0);
                });
            })
            .disabled(merged.is_none()),
        );
        let resize = resize.filter(|_| !multi);
        out.extend(resize);
        out.push(MenuEntry::Separator);
        out.push(MenuEntry::item("Copy", |ed, _, cx| {
            ed.copy_cells(cx);
        }));
        out
    }

    /// Right-click with cells of a BOM, cut list, custom or hole table selected (live dom/context-menus-drawing:
    /// bom-table-cell; live2 drw-hole-table-cell-rmb): Size ▸ Columns Equally / Rows Equally (of the selected
    /// columns / rows), Resize… | Copy. Several cells: no Resize… (live drw-table-cell-menu s23).
    pub fn cell_size_entries(&self, t: &noshape_model::drawing::Table, cs: crate::drawing_cells::CellSel) -> Vec<MenuEntry> {
        let mut out = self.size_entries(t, cs);
        if cs.a != cs.b {
            out.truncate(1);
        }
        out.push(MenuEntry::Separator);
        out.push(MenuEntry::item("Copy", |ed, _, cx| {
            ed.copy_cells(cx);
        }));
        out
    }

    /// Size ▸ and Resize….
    pub(crate) fn size_entries(&self, t: &noshape_model::drawing::Table, cs: crate::drawing_cells::CellSel) -> Vec<MenuEntry> {
        let id = t.id;
        let Some(l) = self.built.as_ref().and_then(|b| b.table_layout(id)).cloned() else { return Vec::new() };
        let widths: Vec<f64> = l.xs.windows(2).map(|w| w[1] - w[0]).collect();
        let heights: Vec<f64> = l.ys.windows(2).skip(l.title as usize).map(|w| w[0] - w[1]).collect();
        // A merged cell counts with every row and column it spans (live2 drw-hole-table-cell-rmb: a hole size's cell
        // over three rows offers Rows Equally).
        let (mut cols, mut rows): (Vec<usize>, Vec<usize>) = (cs.cols().collect(), cs.rows().collect());
        for m in l.merges.iter().filter(|m| cs.rows().any(|r| cs.cols().any(|c| m.contains(r, c)))) {
            rows.extend(m.row..m.row + m.rows);
            cols.extend(m.col..m.col + m.cols);
        }
        for v in [&mut cols, &mut rows] {
            v.sort_unstable();
            v.dedup();
        }
        cols.retain(|c| *c < widths.len());
        rows.retain(|r| *r < heights.len());
        let (l1, l2, c1, r1) = (l.clone(), l.clone(), cols.clone(), rows.clone());
        let size = vec![
            MenuEntry::item("Columns Equally", move |t, _, cx| {
                t.edit_table(id, "Size columns equally", cx, |t| noshape_scene::drawing_tools::table_edit::columns_equally_of(t, &l1, &c1));
            })
            .disabled(cols.len() < 2),
            MenuEntry::item("Rows Equally", move |t, _, cx| {
                t.edit_table(id, "Size rows equally", cx, |t| noshape_scene::drawing_tools::table_edit::rows_equally_of(t, &l2, &r1));
            })
            .disabled(rows.len() < 2),
        ];
        let col = cs.a.1;
        let (w, h) = (widths.get(col).copied().unwrap_or(20.0), heights.get(cs.a.0).copied().unwrap_or(t.row_height));
        vec![
            MenuEntry::Submenu("Size".into(), size),
            MenuEntry::item("Resize...", move |t, win, cx| {
                let width = t.input(&noshape_model::drawing::format::format_number(w, None, 2), win, cx);
                let height = t.input(&noshape_model::drawing::format::format_number(h, None, 2), win, cx);
                t.panel = Some(Panel::CellResize { table: id, col, width, height });
                cx.notify();
            }),
        ]
    }

    /// A click with the dialog open: place the table there. True when used.
    /// The BOM or cut list table the dialog would place at sheet point `at`
    /// (inserting, a source chosen), and its edit's name.
    fn table_dlg_table(&self, at: [f64; 2]) -> Option<(noshape_model::drawing::Table, &'static str)> {
        let d = self.table_dlg.as_ref().filter(|d| d.table.is_none())?;
        let id = self.current_sheet().next_table_id();
        if let Some(rows) = &d.bom_data {
            let mut t = noshape_model::drawing::Table::new(id, TableKind::General { cells: rows.clone(), title: None, header: true }, at);
            t.corner = d.corner;
            return Some((t, "BOM table"));
        }
        let (kind, name) = match d.kind {
            TableTool::Bom => {
                let view = if d.bom_source.is_some() { ViewId(0) } else { d.view? };
                (TableKind::Bom { view, structured: d.structured, top_level: d.top_level, bottom_to_top: d.bottom_to_top, overrides: Vec::new(), default_template: d.default_template, source: d.bom_source.clone(), config: None }, "BOM table")
            }
            // Nothing to place until Insert picks a composite part (live2 2278: a click places nothing).
            _ => (TableKind::CutList { view: ViewId(0), bottom_to_top: d.bottom_to_top, config: None, source: Some(d.cut_source.clone()?) }, "Cut list table"),
        };
        let mut t = noshape_model::drawing::Table::new(id, kind, at);
        noshape_scene::drawing_tools::keep_bom_config(&mut t, self.current_sheet());
        t.corner = d.corner;
        Some((t, name))
    }

    /// The BOM / cut list table being placed, at the pointer (as the hole
    /// table's).
    pub fn table_dlg_preview(&self) -> Option<noshape_model::drawing::Table> {
        self.table_dlg_table(self.cursor).map(|(t, _)| t)
    }

    pub fn table_dlg_click(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(d) = &self.table_dlg else { return false };
        if d.table.is_some() {
            return false;
        }
        let Some((t, name)) = self.table_dlg_table(self.cursor) else { return true };
        let id = t.id;
        self.edit_sheet(name, cx, |s| s.tables.push(t));
        self.table_dlg = None;
        self.tool = Tool::Select;
        // One click places it and it stays selected (live2 bomsel-1118, tables-1118 d3).
        self.selection = vec![Sel::Table(id)];
        self.cell_sel = None;
        self.placed_table = Some(id);
        cx.notify();
        true
    }

    pub fn render_table_dlg(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let d = self.table_dlg.as_ref()?;
        let ink = noshape_ui::role::text_primary();
        let ed = cx.entity();
        let bom = d.kind == TableTool::Bom;
        let editing = d.table.is_some();
        let source_tab = d.cut_source.as_ref().map(|s| s.tab).or_else(|| d.view.and_then(|v| views::view_source(self.current_sheet(), v)).map(|(k, _)| k.tab));
        let sources = self.table_sources(d.kind);
        // The listed view of the table's source (one per source; the table's
        // own view may not be the one listed).
        let key_of = |v: ViewId| views::view_source(self.current_sheet(), v).map(|(k, _)| k);
        let source_label = match &d.bom_source {
            _ if d.bom_data.is_some() => "BOM data".to_string(),
            // A picked composite: its Part Studio and its name, on the Insert row's ▾ (live 2299; live2
            // drw-cut-list-table-properties: "Part Studio 1 Composite part 1").
            _ if !bom && d.cut_source.is_some() => d
                .cut_source
                .as_ref()
                .and_then(|c| {
                    let studio = self.sources.get(&SourceKey { version: c.version.clone(), ..SourceKey::studio(c.tab) }).map(|s| s.name.clone()).or_else(|| self.doc.read(cx).session.doc.tab(c.tab).map(|t| t.name.clone()))?;
                    Some(format!("{studio} {}", c.label))
                })
                .unwrap_or_default(),
            // (A cut list's Insert row is empty until a composite part is picked: live2 drw-cut-list-table-properties.)
            _ if !bom => String::new(),
            Some(s) => s.label.clone(),
            None => sources.iter().find(|s| Some(s.0) == d.view || (d.view.is_some() && key_of(s.0) == d.view.and_then(key_of))).map(|s| s.1.clone()).unwrap_or_default(),
        };
        // Cut list table properties › Configurations (live request 1638 (b)).
        let config_line = d
            .table
            .filter(|_| d.kind == TableTool::CutList)
            .and_then(|id| self.current_sheet().table(id))
            .and_then(|t| views::table_source(self.current_sheet(), t))
            .map(|k| self.config_summary(k.tab, k.version.as_deref(), &k.config, cx))
            .filter(|s| !s.is_empty());
        type Set = std::rc::Rc<dyn Fn(&mut TableDlg)>;
        let select = |id: &'static str, label: String, w: f32, items: Vec<(String, bool, Set)>| {
            let ed = ed.clone();
            // "Noshape Default BOM" is wider than the button: that list
            // takes its own width.
            let as_select = id != "table-dlg-template";
            let shown = label.clone();
            // The sources are tabs, views and assemblies: names, never translated.
            let names = id == "table-dlg-source" && d.bom_data.is_none();
            // Properties open with their first select focused (live b-ok-panel, drw-cut-list-table-properties 10: a blue line).
            // Inserting a BOM: its source (live workflows-1123 10 s1).
            let focused = if editing { id == if bom { "table-dlg-template" } else { "table-dlg-order" } } else { bom && id == "table-dlg-source" };
            let value = div().debug_selector(|| format!("{id}-name")).map(noshape_ui::choice_name).text_size(noshape_ui::text_step(13.33)).map(|v| if names { v.child(crate::ui::user_text(label.clone())) } else { v.child(label.clone()) });
            Button::new(id).debug_selector(|| id.into()).accessibility_label(label).child(value).ghost().small().w(px(w)).when(noshape_ui::floating(), |b| b.w_full()).h(noshape_ui::md(25.)).dropdown_caret(true).text_color(noshape_ui::role::text_primary()).rounded_none().map(|b| if focused { b.border_b_2().border_color(noshape_ui::role::accent_fill()) } else { b.border_b_1().border_color(noshape_ui::rule(noshape_ui::role::border_divider())) }).map(noshape_ui::choice_value).map(noshape_ui::input_box).os_dropdown_menu(SharedString::from(format!("{id}-dd")), as_select, move |mut m, _, _| {
                for (l, on, f) in &items {
                    let (e, f) = (ed.clone(), f.clone());
                    let item = crate::os_menu::OsMenuItem::new(l.clone());
                    let item = if id == "table-dlg-source" { item.user() } else { item };
                    m = m.item(item.checked(*on).on_click(move |_, _, cx| {
                        e.update(cx, |t, cx| {
                            if let Some(d) = &mut t.table_dlg {
                                f(d);
                            }
                            // Another assembly: its source for the preview.
                            t.ensure_sources(false, cx);
                            t.apply_table_dlg(cx);
                        })
                    }));
                }
                m
            }).map(|d| crate::ui_script::mark(d, move || format!("dropdown:{shown}")))
        };
        let mut source_items: Vec<(String, bool, Set)> = sources.iter().map(|(v, n)| {
            let v = *v;
            (n.clone(), Some(v) == d.view && d.bom_source.is_none(), std::rc::Rc::new(move |d: &mut TableDlg| {
                d.view = Some(v);
                (d.bom_source, d.bom_data) = (None, None);
            }) as Set)
        }).collect();
        // BOMs: this document's other assemblies too (help bom_table:
        // Current document › Assemblies; drawing.md TB14).
        if bom {
            let shown: Vec<noshape_model::document::TabId> = sources.iter().filter_map(|(v, _)| key_of(*v).map(|k| k.tab)).collect();
            for t in self.doc.read(cx).session.doc.ordered_tabs() {
                if !matches!(t.content, noshape_model::document::TabContent::Assembly(_)) || shown.contains(&t.id) {
                    continue;
                }
                let s = noshape_model::drawing::BomSource { tab: t.id, version: None, label: t.name.clone() };
                let on = d.bom_source.as_ref() == Some(&s);
                source_items.push((t.name.clone(), on, std::rc::Rc::new(move |d: &mut TableDlg| (d.bom_source, d.bom_data) = (Some(s.clone()), None)) as Set));
            }
        }
        // Live (behaviours 11140; 2131): Flattened / Structured - Top level / Structured - Multi level.
        let types: Vec<(String, bool, Set)> = vec![
            ("Flattened".into(), !d.structured, std::rc::Rc::new(|d: &mut TableDlg| d.structured = false) as Set),
            ("Structured - Top level".into(), d.structured && d.top_level, std::rc::Rc::new(|d: &mut TableDlg| (d.structured, d.top_level) = (true, true)) as Set),
            ("Structured - Multi level".into(), d.structured && !d.top_level, std::rc::Rc::new(|d: &mut TableDlg| (d.structured, d.top_level) = (true, false)) as Set),
        ];
        let type_label = types.iter().find(|t| t.1).map(|t| t.0.clone()).unwrap_or_default();
        // Live request 1627: exactly these two.
        let templates: Vec<(String, bool, Set)> = vec![
            ("Follow assembly".into(), !d.default_template, std::rc::Rc::new(|d: &mut TableDlg| d.default_template = false) as Set),
            ("Noshape Default BOM".into(), d.default_template, std::rc::Rc::new(|d: &mut TableDlg| d.default_template = true) as Set),
        ];
        let orders: Vec<(String, bool, Set)> = vec![
            ("Top to bottom".into(), !d.bottom_to_top, std::rc::Rc::new(|d: &mut TableDlg| d.bottom_to_top = false) as Set),
            ("Bottom to top".into(), d.bottom_to_top, std::rc::Rc::new(|d: &mut TableDlg| d.bottom_to_top = true) as Set),
        ];
        let sel_w = if editing { 208. } else { 120. };
        // Live b-ok-panel: labels at 9 px, values at 85 (selects 4 px further left), text rows 25 px, select rows 28.
        let names = if editing { NAMES } else { NAMES - 20. };
        // An Insert button as wide as the names, so that the source beside it begins where the fields do.
        let beside_source = noshape_ui::text_inset() + px(names) - noshape_ui::between(4.);
        let row = |label: &'static str, body: AnyElement| noshape_ui::table_fact(label, names, [26., 9., 6., 76., 11.], body).into_any_element();
        let srow = |label: &'static str, body: AnyElement| noshape_ui::table_field(label, names, [28., 9., 6., 72., 11.], body).into_any_element();
        let value = || noshape_ui::table_value(12.);
        let corner = d.corner;
        let dot = noshape_ui::padded_side(1., 2.);
        let corner_btn = |k: TableCorner, i: usize, cx: &mut Context<Self>| {
            let on = corner == k;
            let (top, left) = (matches!(k, TableCorner::TopLeft | TableCorner::TopRight), matches!(k, TableCorner::TopLeft | TableCorner::BottomLeft));
            div()
                .id(("table-corner", i))
                .size(noshape_ui::sm(24.))
                .when(noshape_ui::floating(), |e| e.flex().items_center().justify_center())
                .relative()
                .cursor_pointer()
                .border_1()
                .border_color(noshape_ui::role::drawing_field_line())
                .when(on, |e| e.border_b_2().border_color(noshape_ui::role::accent_fill()))
                .map(|e| noshape_ui::page_tile(e, on))
                .child(crate::ui::glyph("table", 20., ink))
                .child(noshape_ui::corner_dot(top, left, px(dot)).bg(ink))
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    if let Some(d) = &mut this.table_dlg {
                        d.corner = k;
                    }
                    this.apply_table_dlg(cx);
                }))
        };
        let corners: Vec<AnyElement> = CORNERS.iter().enumerate().map(|(i, k)| corner_btn(*k, i, cx).into_any_element()).collect();
        let (doc_name, ws_name) = {
            let doc = self.doc.read(cx);
            (doc.name().to_string(), doc.session.store.branch(doc.session.branch).map(|b| b.name).unwrap_or_else(|_| "Main".into()))
        };
        // (Cut list table properties: "Cut list:" "Cut list : Composite part 1", live 2299.)
        let ref_text = match (bom, &d.cut_source) {
            (true, _) => format!("BOM : {source_label}"),
            (false, Some(c)) => format!("Cut list : {}", c.label),
            (false, None) => source_label.clone(),
        };
        let ref_label = if bom { "Reference:" } else { "Cut list:" };
        crate::ui_script::note_dialog(|| {
            // Every text shown, in reading order (README "### Drawings"; live 2131): the selects' options too.
            let title = match (bom, editing) {
                (true, false) => "BOM table",
                (false, false) => "Cut list table",
                (true, true) => "BOM table properties",
                (false, true) => "Cut list table properties",
            };
            let mut text: Vec<String> = vec![title.into()];
            if editing {
                text.extend(["Document:".into(), doc_name.clone(), "Workspace:".into(), ws_name.clone(), ref_label.into(), ref_text.clone(), "In progress".into()]);
            } else {
                text.extend(["Insert".into(), source_label.clone()]);
            }
            if let Some(c) = &config_line {
                text.extend(["Configurations".into(), c.clone()]);
            }
            if editing {
                text.push("Sheet".into());
                text.extend(self.drawing.sheets.iter().map(|s| s.name.clone()));
            }
            if !bom {
                text.extend(["Order", "Top to bottom", "Bottom to top", "Select fixed corner"].map(String::from));
                text.retain(|t| !t.is_empty());
                return serde_json::json!({ "kind": "drawing-panel", "title": title, "text": text });
            }
            // A BOM's selects as live2's 2026-11-18.1 recorder reads them (the six drw-bom-* retakes): their options for
            // recorders before 2026-11-17.3 only, the values as fields ("Use existing" the source, unlabelled in BOM table
            // properties, whose Sheet select reads "").
            let source_at = text.iter().position(|t| *t == source_label).filter(|_| !editing);
            let mut lines = crate::drawing_panels::PanelText(text.into_iter().enumerate().map(|(i, t)| (t, Some(i) == source_at)).collect());
            lines.text("Template").options(["Follow assembly", "Noshape Default BOM"]).text("BOM type").options(["Flattened", "Structured - Top level", "Structured - Multi level"]).text("Order").options(["Top to bottom", "Bottom to top"]).text("Select fixed corner");
            let template = if d.default_template { "Noshape Default BOM" } else { "Follow assembly" };
            let order = if d.bottom_to_top { "Bottom to top" } else { "Top to bottom" };
            let field = |label: &str, value: &str| serde_json::json!({ "label": label, "kind": "select", "value": value });
            let fields = if editing {
                vec![field("", ""), field("", template), field("", &type_label), field("", order)]
            } else {
                vec![field("Use existing", &source_label), field("Template", template), field("BOM type", &type_label), field("Order", order)]
            };
            crate::drawing_panels::panel_text(serde_json::json!({ "kind": "drawing-panel", "title": title, "fields": fields }), lines.0)
        });
        Some(
            v_flex()
                .id("dr-table-dlg")
                .debug_selector(|| "dr-table-dlg".into())
                .capture_key_down(cx.listener(|this, e: &KeyDownEvent, _, cx| {
                    if e.keystroke.key == "escape" {
                        cx.stop_propagation();
                        this.close_table_dlg(false, cx);
                    }
                }))
                .absolute()
                .top(px(DIALOG_TOP))
                .left(px(self.dialog_left()))
                // Live: 295 px with the table's properties, 210 inserting.
                .w(px(if editing { noshape_ui::roomy_width(295., 4.) } else { insert_width() }))
                .pb(px(noshape_ui::side_room(6.)))
                .bg(noshape_ui::role::form_fill())
                .map(noshape_ui::drawing_card)
                .text_color(ink)
                .text_size(noshape_ui::text_step(12.))
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .map(|d| Self::over_sheet(d, cx))
                .on_mouse_up(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(
                    noshape_ui::drawing_bar(28., 11.)
                        .child(noshape_ui::drawing_title(match (bom, editing) {
                            (true, false) => "BOM table",
                            (false, false) => "Cut list table",
                            (true, true) => "BOM table properties",
                            (false, true) => "Cut list table properties",
                        }))
                        .when(editing, |h| h.child(div().id("table-dlg-ok").map(|d| noshape_ui::drawing_apply(d, false)).cursor_pointer().child(crate::drawing_chrome::ok_check(16.)).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.close_table_dlg(true, cx)))))
                        .child(div().id("table-dlg-close").map(noshape_ui::drawing_cancel).cursor_pointer().child(crate::drawing_chrome::cancel_x(cx)).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.close_table_dlg(false, cx)))),
                )
                // Properties: the Reference link to the source tab (help TB18);
                // inserting: Insert + the drawing's suitable sources.
                // Live 2132: Document:, Workspace:, Reference: "BOM : <assembly>" with its "In progress" badge.
                .when(editing, |v| {
                    v.child(div().h(noshape_ui::spaced(4.))).child(row("Document:", value().child(crate::ui::user_text(doc_name.clone())).into_any_element()))
                        .child(row("Workspace:", value().child(crate::ui::user_text(ws_name.clone())).into_any_element()))
                        // The source's icon and link, its "In progress" pill on the line below.
                        .child(row(
                            ref_label,
                            h_flex()
                                .gap(noshape_ui::between(6.))
                                .child(crate::assets::icon(if bom { "tab-assembly" } else { "composite-part" }, 18., cx))
                                .child(
                                    value()
                                        .id("table-dlg-ref")
                                        .text_color(noshape_ui::role::accent_fill())
                                        .map(noshape_ui::link_words)
                                        .cursor_pointer()
                                        .child(crate::ui::user_text(ref_text.clone()))
                                        .when_some(source_tab, |l, tab| l.on_click(move |_, w, cx| crate::actions::request_activate_tab(tab, w, cx))),
                                )
                                .into_any_element(),
                        ))
                        .child({
                            let state = div().h(noshape_ui::sm(22.)).px(noshape_ui::spaced(3.)).flex().items_center().rounded(noshape_ui::corner(2.)).bg(noshape_ui::role::surface_chip()).text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_primary()).map(noshape_ui::page_badge).child("In progress");
                            if noshape_ui::floating() {
                                row("", h_flex().child(state).into_any_element())
                            } else {
                                h_flex().pl(px(noshape_ui::side_room(83.))).pt(noshape_ui::spaced(3.)).pb(noshape_ui::spaced(4.)).child(state).into_any_element()
                            }
                        })
                })
                .when_some(config_line, |v, text| v.child(row("Configurations", value().text_color(ink).child(crate::ui::user_text(text)).into_any_element())))
                // A cut list: Insert opens Select a composite part (live2 2278).
                .when(!editing && !bom, |v| {
                    let picked = d.cut_source.is_some().then(|| source_label.clone());
                    let in_column = noshape_ui::floating() && picked.is_some();
                    v.child(
                        h_flex().joined().px(px(noshape_ui::side_room(4.))).pt(noshape_ui::spaced(2.)).gap(noshape_ui::between(4.)).when(noshape_ui::floating(), |d| d.mb(px(noshape_ui::t().form.gap))).child(
                            h_flex()
                                .id("table-dlg-insert-composite")
                                .map(|d| if in_column { d.flex_none().w(beside_source) } else { d.flex_1() })
                                .map(|d| crate::ui_script::mark(d, || "button:Insert".into()))
                                .h(noshape_ui::md(26.))
                                .justify_center()
                                .gap(noshape_ui::between(6.))
                                .border_1()
                                .border_color(noshape_ui::role::border_subtle())
                                .rounded(px(noshape_ui::t().radius.small))
                                .map(noshape_ui::pane_button)
                                .cursor_pointer()
                                .text_size(noshape_ui::text_step(13.))
                                .hover(|d| d.bg(noshape_ui::button_pointed(noshape_ui::role::row_hover())))
                                .child(crate::assets::icon("insert", 14., cx))
                                .child("Insert")
                                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.open_composite_chooser(cx))),
                        )
                        // The picked composite's Part Studio, a ▾ that opens the chooser again.
                        .when_some(picked, |h, studio| {
                            h.child(
                                h_flex()
                                    .map(|d| noshape_ui::library_value(d, 4.))
                                    .id("table-dlg-composite-source")
                                    .debug_selector(|| "table-dlg-composite-source".into())
                                    .map(|d| if in_column { d.flex_1().min_w_0() } else { d.w(noshape_ui::text_width(110.)) })
                                    .h(noshape_ui::md(26.))
                                    .border_b_1()
                                    .border_color(noshape_ui::role::border_divider())
                                    .map(noshape_ui::input_box)
                                    .cursor_pointer()
                                    .text_size(noshape_ui::typed_size(12.))
                                    .child(div().debug_selector(|| "table-dlg-composite-source-name".into()).flex_1().min_w_0().truncate().child(crate::ui::user_text(studio)))
                                    .child(crate::ui::tool_arrow(cx))
                                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.open_composite_chooser(cx))),
                            )
                        }),
                    )
                })
                // Live workflows-1123 10 s1: an Insert button (Select a BOM) and the source select.
                .when(!editing && bom, |v| {
                    v.child(
                        h_flex()
                            .joined()
                            .px(px(noshape_ui::side_room(4.)))
                            .pt(noshape_ui::spaced(2.))
                            .gap(noshape_ui::between(4.))
                            .when(noshape_ui::floating(), |d| d.mb(px(noshape_ui::t().form.gap)))
                            .child(
                                h_flex()
                                    .id("table-dlg-insert-bom")
                                    .debug_selector(|| "table-dlg-insert-bom".into())
                                    .map(|d| if noshape_ui::floating() { d.flex_none().w(beside_source) } else { d.flex_1() })
                                    .map(|d| crate::ui_script::mark(d, || "button:Insert".into()))
                                    .h(noshape_ui::md(26.))
                                    .justify_center()
                                    .gap(noshape_ui::between(6.))
                                    .border_1()
                                    .border_color(noshape_ui::role::border_subtle())
                                    .rounded(px(noshape_ui::t().radius.small))
                                    .map(noshape_ui::pane_button)
                                    .cursor_pointer()
                                    .text_size(noshape_ui::text_step(13.))
                                    .hover(|d| d.bg(noshape_ui::button_pointed(noshape_ui::role::row_hover())))
                                    .child(crate::assets::icon("insert", 14., cx))
                                    .child("Insert")
                                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.open_bom_chooser(cx))),
                            )
                            .map(|row| {
                                let source = select("table-dlg-source", source_label.clone(), 120., source_items);
                                if noshape_ui::floating() { row.child(div().flex_1().min_w_0().child(source)) } else { row.child(source) }
                            }),
                    )
                })
                .when_some(d.table.filter(|_| editing), |v, id| {
                    let names: Vec<String> = self.drawing.sheets.iter().map(|s| s.name.clone()).collect();
                    let cur = self.sheet;
                    let ed = ed.clone();
                    let name = names.get(cur).cloned().unwrap_or_default();
                    // One sheet: its name as text (live b-ok-panel "Sheet1").
                    if names.len() == 1 {
                        return v.child(row("Sheet", value().child(crate::ui::user_text(name)).into_any_element()));
                    }
                    let sheet = Button::new("table-dlg-sheet").accessibility_label(name.clone()).child(div().map(noshape_ui::choice_name).text_size(noshape_ui::text_step(13.33)).child(crate::ui::user_text(name))).ghost().small().w(noshape_ui::text_width(208.)).when(noshape_ui::floating(), |b| b.w_full()).h(noshape_ui::md(25.)).text_color(noshape_ui::role::text_primary()).dropdown_caret(true).border_b_1().border_color(noshape_ui::role::border_divider()).rounded_none().map(noshape_ui::choice_value).map(noshape_ui::input_box).os_dropdown_menu("table-dlg-sheet-dd", true, move |mut m, _, _| {
                        for (i, n) in names.iter().enumerate() {
                            let e = ed.clone();
                            m = m.item(crate::os_menu::OsMenuItem::new(n.clone()).user().checked(i == cur).on_click(move |_, _, cx| {
                                e.update(cx, |t, cx| {
                                    if i != cur {
                                        t.close_table_dlg(true, cx);
                                        t.move_table_to_sheet(id, Some(i), cx);
                                    }
                                })
                            }));
                        }
                        m
                    });
                    let sheet = sheet.into_any_element();
                    v.child(if noshape_ui::floating() { srow("Sheet", sheet) } else { row("Sheet", sheet) })
                })
                .when(bom, |v| v.child(srow("Template", select("table-dlg-template", if d.default_template { "Noshape Default BOM".into() } else { "Follow assembly".into() }, sel_w, templates).into_any_element())).child(srow("BOM type", select("table-dlg-type", type_label.clone(), sel_w, types).into_any_element())))
                .child(srow("Order", select("table-dlg-order", if d.bottom_to_top { "Bottom to top".into() } else { "Top to bottom".into() }, sel_w, orders).into_any_element()))
                .child(div().pl(px(noshape_ui::side_room(10.))).ml(noshape_ui::text_inset()).pt(noshape_ui::spaced(if editing { 10. } else { 4. })).text_size(noshape_ui::text_step(11.)).map(noshape_ui::corner_title).child("Select fixed corner"))
                // Live: properties' corners 72 px apart from 28 px in (b-ok-panel); inserting 52 apart.
                .child(h_flex().pl(px(noshape_ui::side_room(if editing { 28. } else { 16. }))).pt(noshape_ui::spaced(4.)).gap(noshape_ui::spaced(if editing { 48. } else { 28. })).children(corners))
                .into_any_element(),
        )
    }
}
