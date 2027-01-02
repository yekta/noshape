//! Drawing editor toolbar (live DOM toolbar-drawing.txt, in its order):
//! Undo, Redo | Update | views | dimensions | symbols | notes and tables |
//! centerlines | sketch | constraints | inserts | inspection. Narrow
//! windows (live behaviours.md "Drawing toolbar breakpoints",
//! dom/drawing-toolbar-thresholds.json): three fixed layouts by the
//! toolbar's width (the window minus 46 px), not a fit: Full from 1707,
//! Medium from 1373 (Dimension, the centerlines and Line…Sketch point fold
//! into split tools), else Compact (the view, dimension, symbol, note and
//! centerline categories fold too, side by side without separators, and
//! the inserts); no overflow button.

use crate::drawing_sketch::{SkCon, SkTool};
use crate::drawing_view::*;
use gpui_kit::component::button::Button;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use noshape_model::drawing::views;
use std::rc::Rc;

/// One toolbar tool: its button, tooltip / menu label, action and an
/// optional ▾ dropdown.
pub struct TbTool {
    pub id: &'static str,
    pub icon: &'static str,
    pub tip: &'static str,
    pub active: bool,
    pub run: EditorAction,
    pub more: Option<(&'static str, Vec<MenuEntry>)>,
    /// Greyed (opacity 0.3) and not clickable.
    pub disabled: bool,
}

/// Live drawing toolbar (dom/drawing-toolbar-widths.json, 1920 px): 30 px
/// buttons 2 px apart; a split tool is 1 px in, then its 30 px face, a 12 px
/// caret and 2 px after it; a separator puts 18 px between two buttons.
const CELL: f32 = 30.;
const CARET_W: f32 = 12.;
const SEP_W: f32 = 14.;

/// A tool's side: every toolbar's in the new look.
fn cell() -> Pixels {
    noshape_ui::md(CELL)
}

fn sep() -> Div {
    if noshape_ui::floating() {
        return crate::ui::tool_separator();
    }
    div().flex_none().w(px(SEP_W)).flex().justify_center().child(crate::ui::tool_separator())
}

/// [`crate::ui::tool_group`] at the drawing's sizes.
/// `off`: none of its tools can be used.
fn split(name: SharedString, main: Button, caret: Button, off: bool) -> Div {
    if noshape_ui::floating() {
        return noshape_ui::still_group(name, main.w(cell()).h(cell()), caret.w(px(crate::ui::tool_caret_w())).h(cell()), [off; 2]);
    }
    crate::ui::tool_group(name, main.w(px(CELL)).h(px(CELL)), caret.w(px(CARET_W)).h(px(CELL))).ml(noshape_ui::spaced(1.)).mr(noshape_ui::spaced(2.))
}

/// The running drawing tool's button has a fill of its own in Classic, hovered or not (live drawing/20–22, 127); the new
/// look's running tools have one everywhere.
fn active_fill(button: Button, active: bool) -> Button {
    if active && !noshape_ui::floating() { button.bg(noshape_ui::role::drawing_tool_on()) } else { button }
}

fn tb(id: &'static str, icon: &'static str, tip: &'static str, active: bool, run: impl Fn(&mut DrawingEditor, &mut Window, &mut Context<DrawingEditor>) + 'static) -> TbTool {
    TbTool { id, icon, tip, active, run: Rc::new(run), more: None, disabled: false }
}

/// A tool that just switches to `tool`.
fn tool(id: &'static str, icon: &'static str, tip: &'static str, active: bool, t: impl Fn() -> Tool + 'static) -> TbTool {
    tb(id, icon, tip, active, move |e, w, cx| {
        w.focus(&e.focus, cx);
        e.set_tool(t(), cx)
    })
}

impl TbTool {
    fn with_more(mut self, caret: &'static str, items: Vec<MenuEntry>) -> Self {
        self.more = Some((caret, items));
        self
    }

    /// `help`: the tool whose help popover shows (its own tooltip goes: live's popover covers it).
    fn render(self, ed: &Entity<DrawingEditor>, help: Option<&'static str>, cx: &mut Context<DrawingEditor>) -> AnyElement {
        // Named by its tooltip without the shortcut, for the ui-parity driver (tests/ui-parity: `{"tool": "Note"}`).
        let tip = self.tip;
        let quiet = help == Some(tip);
        let button = div().joined().id(SharedString::from(format!("tbh-{}", self.id))).flex_none().on_hover(cx.listener(move |this, on: &bool, window, cx| this.tool_hover(tip, *on, window, cx))).child(self.render_button(ed, quiet, cx));
        crate::ui_script::wrap(button.into_any_element(), || format!("tool:{}", tip.split(" (").next().unwrap_or(tip)))
    }

    fn render_button(self, ed: &Entity<DrawingEditor>, quiet: bool, cx: &mut Context<DrawingEditor>) -> AnyElement {
        if self.disabled {
            let b = match self.more {
                None => crate::ui::tool_button(self.id, self.icon, false, cx).debug_selector(|| self.id.into()).w(cell()).h(cell()).map(|b| noshape_ui::still_button(b, true)).when(!quiet, |b| b.tooltip(self.tip).tooltip_show_delay(crate::drawing_help::tip_delay())).into_any_element(),
                Some((caret, _)) => split(SharedString::from(format!("drg-{}", self.id)), crate::ui::split_tool_button(self.id, self.icon, false, cx).debug_selector(|| self.id.into()).when(!quiet, |b| b.tooltip(self.tip).tooltip_show_delay(crate::drawing_help::tip_delay())), crate::ui::tool_caret_blue(caret, cx).when(!quiet, |b| b.tooltip(self.tip).tooltip_show_delay(crate::drawing_help::tip_delay())), true).into_any_element(),
            };
            return div().opacity(noshape_ui::faded(0.3)).child(b).into_any_element();
        }
        let run = self.run.clone();
        let tip = self.tip;
        let click = cx.listener(move |this, _: &ClickEvent, window, cx| {
            this.tool_clicked(tip, cx);
            run(this, window, cx)
        });
        match self.more {
            None => crate::ui::tool_button(self.id, self.icon, self.active, cx).debug_selector(|| self.id.into()).w(cell()).h(cell()).map(|b| active_fill(b, self.active)).when(!quiet, |b| b.tooltip(self.tip).tooltip_show_delay(crate::drawing_help::tip_delay())).on_click(click).into_any_element(),
            Some((caret, items)) => {
                let ed = ed.clone();
                // The ▾ for the ui-parity driver (`{"tool": "Dimension", "menu": …}`).
                let more = crate::ui_script::mark(crate::ui::tool_caret_blue(caret, cx).when(!quiet, |b| b.tooltip(self.tip).tooltip_show_delay(crate::drawing_help::tip_delay())).on_click(move |e, w, cx| open_tool_menu(&items, &ed, e, w, cx)), || format!("caret:{}", tip.split(" (").next().unwrap_or(tip)));
                split(SharedString::from(format!("drg-{}", self.id)), crate::ui::split_tool_button(self.id, self.icon, self.active, cx).debug_selector(|| self.id.into()).map(|b| active_fill(b, self.active)).when(!quiet, |b| b.tooltip(self.tip).tooltip_show_delay(crate::drawing_help::tip_delay())).on_click(click), more, false).into_any_element()
            }
        }
    }

    /// The tool's rows in a collapsed category's dropdown.
    fn menu_rows(&self) -> Vec<MenuEntry> {
        let run = self.run.clone();
        let mut out = vec![MenuEntry::item(self.tip, move |e, w, cx| run(e, w, cx)).with_icon(self.icon)];
        if let Some((_, items)) = &self.more {
            for m in items {
                match m {
                    MenuEntry::Item { label, .. } if label.as_ref() == self.tip => {}
                    MenuEntry::Separator => {}
                    m => out.push(m.clone()),
                }
            }
        }
        out
    }
}

/// A category collapsed to one split tool (`gi`: its index, for ids).
fn collapsed(gi: usize, group: Vec<TbTool>, ed: &Entity<DrawingEditor>, cx: &mut Context<DrawingEditor>) -> Option<AnyElement> {
    let first = group.first()?;
    let (icon, tip) = (first.icon, first.tip);
    // Greyed tools stay out of the ▾ and the face runs the first one left.
    let all_disabled = group.iter().all(|t| t.disabled);
    let run = group.iter().find(|t| !t.disabled).map(|t| t.run.clone());
    let active = group.iter().any(|t| t.active);
    // A tool also listed in another's ▾ (Aligned section view, Broken-out
    // section) shows once.
    let mut seen = std::collections::HashSet::new();
    let items: Vec<MenuEntry> = group.iter().filter(|t| !t.disabled).flat_map(|t| t.menu_rows()).filter(|m| !matches!(m, MenuEntry::Item { label, .. } if !seen.insert(label.clone()))).collect();
    if all_disabled {
        return Some(div().opacity(noshape_ui::faded(0.3)).child(split(SharedString::from(format!("drg-c{gi}")), crate::ui::split_tool_button(SharedString::from(format!("dr-c{gi}")), icon, false, cx).tooltip(tip).tooltip_show_delay(crate::drawing_help::tip_delay()), crate::ui::tool_caret_blue(SharedString::from(format!("dr-c{gi}-more")), cx).tooltip(tip).tooltip_show_delay(crate::drawing_help::tip_delay()), true)).into_any_element());
    }
    let run = run?;
    let ed = ed.clone();
    Some(
        split(
            SharedString::from(format!("drg-c{gi}")),
            crate::ui::split_tool_button(SharedString::from(format!("dr-c{gi}")), icon, active, cx).map(|b| active_fill(b, active)).tooltip(tip).tooltip_show_delay(crate::drawing_help::tip_delay()).on_click(cx.listener(move |this, _: &ClickEvent, window, cx| run(this, window, cx))),
            crate::ui::tool_caret_blue(SharedString::from(format!("dr-c{gi}-more")), cx).tooltip(tip).tooltip_show_delay(crate::drawing_help::tip_delay()).on_click(move |e, w, cx| open_tool_menu(&items, &ed, e, w, cx)),
            false,
        )
        .into_any_element(),
    )
}

impl DrawingEditor {
    /// The tool categories after Update, in live order.
    fn toolbar_groups(&self) -> Vec<Vec<TbTool>> {
        let t = self.tool.clone();
        let dim_kind = if let Tool::Dimension { kind, .. } = t { Some(kind) } else { None };
        // Onshape's Dimension dropdown (live, in order). The 2 point, point to
        // line and line to line tools use the smart linear dimension's picks.
        let dim = |kind: DimTool| move |e: &mut DrawingEditor, _: &mut Window, cx: &mut Context<DrawingEditor>| e.set_tool(Tool::Dimension { kind, picks: vec![] }, cx);
        let dims_menu = vec![
            MenuEntry::item("Dimension (d)", dim(DimTool::Linear)).with_icon("linear-dim"),
            MenuEntry::item("Chamfer dimension", dim(DimTool::Chamfer)).with_icon("chamfer-dim"),
            MenuEntry::item("Maximum or minimum dimension (ctrl+m)", dim(DimTool::MaxMin)).with_icon("driven-dimension"),
            MenuEntry::item("2 point linear dimension", dim(DimTool::Point2)).with_icon("dim-point-to-point"),
            MenuEntry::item("Point to line dimension", dim(DimTool::PointLine)).with_icon("dim-point-to-line"),
            MenuEntry::item("Line to line dimension", dim(DimTool::LineLine)).with_icon("dim-line-to-line"),
            MenuEntry::item("Line to line angular dimension", dim(DimTool::Angle)).with_icon("angular-dim"),
            MenuEntry::item("3 point angular dimension", dim(DimTool::Angle3)).with_icon("dim-angular-3pt"),
            MenuEntry::item("Arc length dimension", dim(DimTool::ArcLength)).with_icon("arc-length-dim"),
            MenuEntry::item("Radial dimension (shift+r)", dim(DimTool::Radius)).with_icon("radial-dim"),
            MenuEntry::item("Diameter dimension (shift+d)", dim(DimTool::Diameter)).with_icon("diameter-dim"),
            MenuEntry::item("Foreshorten dimension (shift+h)", dim(DimTool::Foreshorten)).with_icon("dim-foreshorten"),
        ];
        let table = |kind: TableTool| move || Tool::Table { kind, view: None, origin: None };
        let is_table = |k: TableTool| matches!(t, Tool::Table { kind, .. } if kind == k);
        let mut groups = vec![
            vec![
                // Insert view: Onshape opens its empty panel; [Insert] opens
                // "Select a part or assembly" (live drawing/122, 170a).
                tb("dr-insert", "base-view", "Insert view", matches!(t, Tool::InsertView { .. }) || (self.insert.chooser.is_some() && !self.chooser.composite && !self.chooser.studio) || self.insert.panel, |e, _, cx| e.open_insert_panel(cx)),
                tool("dr-proj", "projected-view", "Projected view (p)", matches!(t, Tool::Projected { .. }), || Tool::Projected { parent: None }),
                tool("dr-aux", "auxiliary-view", "Auxiliary view", matches!(t, Tool::Auxiliary { .. }), || Tool::Auxiliary { parent: None }),
                tool("dr-sect", "section-view", "Section view", matches!(t, Tool::Section { .. } | Tool::JoggedSection { .. }), || Tool::Section { parent: None, p0: None, line: None, partial: false, jogs: vec![] }),
                tool("dr-aligned-sect", "drawing-aligned-section", "Aligned section view", matches!(t, Tool::AlignedSection { .. }), || Tool::AlignedSection { parent: None, center: None, a: None, b: None }),
                tool("dr-brokenout", "broken-out-section", "Broken-out section", matches!(t, Tool::BrokenOut { .. }), || Tool::BrokenOut { parent: None, points: vec![], done: false }),
                tool("dr-detail", "detail-view", "Detail view", matches!(t, Tool::Detail { .. }), || Tool::Detail { parent: None, center: None, radius: None }),
                tool("dr-break", "broken-view", "Break view", matches!(t, Tool::Break { .. }), || Tool::Break { parent: None, first: None, vertical: true }),
                // Live: no ▾; the shapes are in the Crop view dialog.
                tb("dr-crop", "crop-view", "Crop view", matches!(t, Tool::Crop { .. } | Tool::CropPoly { .. }), |e, w, cx| {
                    w.focus(&e.focus, cx);
                    e.start_crop(cx)
                }),
            ],
            vec![
                tool("dr-dim", "linear-dim", "Dimension (d)", dim_kind.is_some(), || Tool::Dimension { kind: DimTool::Linear, picks: vec![] }).with_more("dr-dim-more", dims_menu),
                tool("dr-ord", "ordinate-dim", "Ordinate dimension", matches!(t, Tool::Ordinate { .. }), || Tool::Ordinate { origin: None, horizontal: None, group: None }),
                tool("dr-holecallout", "hole-callout", "Hole/thread callout", matches!(t, Tool::HoleCallout { .. }), || Tool::HoleCallout { circle: None }),
            ],
            vec![
                tool("dr-datum", "datum", "Datum", matches!(t, Tool::Datum { .. } | Tool::DatumTarget { .. }), || Tool::Datum { anchor: None }),
                tool("dr-gdt", "gdt", "Geometric tolerance", matches!(t, Tool::Gdt), || Tool::Gdt),
                tool("dr-sf", "surface-finish", "Surface finish symbol", matches!(t, Tool::SurfaceFinish), || Tool::SurfaceFinish),
                tool("dr-weld", "weld-symbol", "Weld symbol", matches!(t, Tool::Weld), || Tool::Weld),
                tool("dr-edge-condition", "drawing-edge-condition", "Edge condition symbol", matches!(t, Tool::EdgeCondition), || Tool::EdgeCondition),
            ],
            vec![
                tool("dr-note", "note", "Note (n)", matches!(t, Tool::Note), || Tool::Note),
                tool("dr-balloon", "callout", "Callout", matches!(t, Tool::Balloon { .. }), || Tool::Balloon { anchor: None }),
                tool("dr-table", "table", "Table", is_table(TableTool::General), table(TableTool::General)),
                tool("dr-bomtable", "drawing-bom", "BOM table", is_table(TableTool::Bom), table(TableTool::Bom)),
                // Only with release management's managed workflows on (live uidiff-1118; see the end).
                tool("dr-revtable", "revision-table", "Revision table", is_table(TableTool::Revision), table(TableTool::Revision)),
                tool("dr-cutlist", "drawing-cutlist-table", "Cut list table", is_table(TableTool::CutList), table(TableTool::CutList)),
                tool("dr-holetable", "drawing-hole-table", "Hole table", is_table(TableTool::Hole), table(TableTool::Hole)),
                tool("dr-customtable", "drawing-custom-table", "Custom table", is_table(TableTool::Custom), table(TableTool::Custom)),
            ],
            vec![
                tool("dr-cline", "centerline", "2 point centerline", matches!(t, Tool::Centerline { .. }), || Tool::Centerline { first: None }),
                tool("dr-ecline", "centerline-edge", "Edge to edge centerline", matches!(t, Tool::EdgeCenterline { .. }), || Tool::EdgeCenterline { first: None }),
                tool("dr-ccline3", "centerline-circle3", "3 point circle centerline", matches!(t, Tool::CircleCenterline { three: true, .. }), || Tool::CircleCenterline { three: true, points: vec![] }),
                tool("dr-ccline2", "centerline-circle2", "2 point circle centerline", matches!(t, Tool::CircleCenterline { three: false, .. }), || Tool::CircleCenterline { three: false, points: vec![] }),
                tool("dr-cmark", "centermark", "Centermark", matches!(t, Tool::Centermark), || Tool::Centermark),
                tool("dr-vsharp", "virtual-sharp", "Virtual sharp", matches!(t, Tool::VirtualSharp { .. }), || Tool::VirtualSharp { first: None }),
            ],
        ];
        groups.extend(self.sketch_groups());
        // A drawing of an imported DWG / DXF has no model reference: the view
        // tools and the model tables are greyed (live dom/dwg-toolbar-sheet-vs-model.json).
        if self.drawing.sheets.iter().any(|s| s.imported.is_some()) {
            const NEEDS_MODEL: [&str; 13] = ["dr-insert", "dr-proj", "dr-aux", "dr-sect", "dr-aligned-sect", "dr-brokenout", "dr-detail", "dr-break", "dr-crop", "dr-bomtable", "dr-cutlist", "dr-holetable", "dr-customtable"];
            for t in groups.iter_mut().flatten().filter(|t| NEEDS_MODEL.contains(&t.id)) {
                t.disabled = true;
            }
        }
        groups.push(vec![
            tb("dr-dwg-insert", "dwg-insert", "Insert DXF or DWG", false, |e, w, cx| e.insert_cad_file(w, cx)),
            tb("dr-image", "image", "Insert image", matches!(t, Tool::PlaceImage { .. }), |e, w, cx| e.insert_image(w, cx)),
            tb("dr-painter", "format-painter", "Format painter", self.painter.is_some(), |e, w, cx| {
                w.focus(&e.focus, cx);
                e.toggle_format_painter(cx)
            }),
        ]);
        groups.push(vec![
            tb("dr-inspection", "inspection-item", "Inspection item", self.inspection.is_some(), |e, w, cx| {
                w.focus(&e.focus, cx);
                e.open_inspection(w, cx)
            }),
            tb("dr-inspection-hide", "inspection-hide", "Hide inspection items", self.drawing.props.hide_inspection, |e, _, cx| e.toggle_hide_inspection(cx)),
        ]);
        if !noshape_ops::release_settings::managed_workflows() {
            for g in &mut groups {
                g.retain(|t| t.id != "dr-revtable");
            }
        }
        groups
    }

    /// The sketch tools (live order) and the constraints.
    fn sketch_groups(&self) -> Vec<Vec<TbTool>> {
        let cur = match &self.tool {
            Tool::Sketch { tool, .. } => Some(*tool),
            _ => None,
        };
        let con = match &self.tool {
            Tool::Constrain { kind, .. } => Some(*kind),
            _ => None,
        };
        let sk = |t: SkTool| move || Tool::Sketch { tool: t, pts: vec![], from: None };
        let menu = |items: &[(SkTool, &'static str, &'static str)]| -> Vec<MenuEntry> {
            items.iter().map(|&(t, label, icon)| MenuEntry::item(label, move |e, _, cx| e.set_tool(Tool::Sketch { tool: t, pts: vec![], from: None }, cx)).with_icon(icon)).collect()
        };
        // The ▾ rows without their keys (live's takes: "Coincident", "Center point rectangle"; the Dimension ▾ rows keep
        // theirs, "Radial dimension (shift+r)").
        let cons: Vec<MenuEntry> = [
            (SkCon::Horizontal, "Horizontal", "horizontal"),
            (SkCon::Vertical, "Vertical", "vertical"),
            (SkCon::Coincident, "Coincident", "coincident"),
            (SkCon::Perpendicular, "Perpendicular", "perpendicular"),
            (SkCon::Parallel, "Parallel", "parallel"),
            (SkCon::Tangent, "Tangent", "tangent"),
        ]
        .iter()
        .map(|&(k, label, icon)| MenuEntry::item(label, move |e, _, cx| e.set_tool(Tool::Constrain { kind: k, picks: vec![] }, cx)).with_icon(icon))
        .collect();
        vec![
            vec![
                tool("dr-sk-line", "drawing-line", "Line (l)", cur == Some(SkTool::Line), sk(SkTool::Line)),
                tool("drg-sk-circle-main", "circle", "Center point circle (c)", matches!(cur, Some(SkTool::Circle | SkTool::Circle3)), sk(SkTool::Circle)).with_more("dr-sk-circle-more", menu(&[(SkTool::Circle, "Center point circle (c)", "circle"), (SkTool::Circle3, "3 point circle", "three-point-circle")])),
                tool("dr-sk-tarc", "tangent-arc", "Tangent arc", cur == Some(SkTool::TangentArc), sk(SkTool::TangentArc)),
                tool("drg-sk-rect-main", "corner-rectangle", "Corner rectangle (g)", matches!(cur, Some(SkTool::CornerRect | SkTool::CenterRect)), sk(SkTool::CornerRect)).with_more("dr-sk-rect-more", menu(&[(SkTool::CornerRect, "Corner rectangle", "corner-rectangle"), (SkTool::CenterRect, "Center point rectangle", "center-rectangle")])),
                tool("drg-sk-spline-main", "spline", "Spline", matches!(cur, Some(SkTool::Spline | SkTool::SplinePoint)), sk(SkTool::Spline)).with_more("dr-sk-spline-more", menu(&[(SkTool::Spline, "Spline", "spline"), (SkTool::SplinePoint, "Spline point", "spline-point")])),
                tool("dr-sk-point", "point-sketch", "Sketch point", cur == Some(SkTool::Point), sk(SkTool::Point)),
                tb("dr-sk-hatch", "hatch-region", "Hatch region", self.hatch_dlg.is_some(), |e, w, cx| {
                    w.focus(&e.focus, cx);
                    e.open_hatch_dialog(None, w, cx)
                }),
                tool("dr-sk-trim", "trim", "Trim (m)", cur == Some(SkTool::Trim), sk(SkTool::Trim)),
            ],
            vec![tool("dr-sk-con", "horizontal", "Horizontal (h)", con.is_some(), || Tool::Constrain { kind: SkCon::Horizontal, picks: vec![] }).with_more("dr-sk-con-more", cons)],
        ]
    }

    pub fn render_toolbar(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let ed = cx.entity();
        // Live docver-1121: a version replaces the toolbar with its bar, here without the full stop and with Hide
        // inspection items before Return to Main.
        if let Some(version) = self.doc.read(cx).session.viewing_version() {
            let hide = crate::version_bar::bar_button("vb-hide-inspection", "Hide inspection items")
                .when(self.drawing.props.hide_inspection, |d| d.bg(noshape_ui::role::state_pressed()))
                .child(crate::assets::icon("inspection-hide", 16., cx))
                .on_click(cx.listener(|e, _: &ClickEvent, _, cx| e.toggle_hide_inspection(cx)))
                .into_any_element();
            return crate::version_bar::render("drawing-version-bar", &self.doc, crate::version_bar::version_text(&version, false), vec![hide], true, cx);
        }
        let help = self.help_hover.as_ref().filter(|h| h.shown || h.clicked).map(|h| h.tip);
        // An image whose tab is gone also makes it out of date (live 1613 (a):
        // Update highlighted until the image is dropped).
        let out_of_date = self.out_of_date || self.images_stale(cx);
        let up_to_date = !out_of_date && self.sources.len() >= views::referenced_sources(&self.drawing).len();
        let imported = self.drawing.sheets.iter().any(|s| s.imported.is_some());
        let groups = self.toolbar_groups();
        let container = f32::from(window.viewport_size().width) - 46. - noshape_ui::toolbar_sides();
        // (Where the tools of the width of `CELL` still fit.)
        let grown = f32::from(cell()) / CELL;
        let (medium, compact) = (container < 1707. * grown, container < 1373. * grown);
        let mut bar = crate::ui::toolbar()
            .joined()
            .when(!noshape_ui::floating(), |b| b.pl(noshape_ui::spaced(4.)))
            .child(crate::ui::undo_redo_with(&self.doc, f32::from(cell()), ("Undo (ctrl+z)", "Redo (ctrl+y)"), cx))
            .child(sep())
            .child(crate::ui_script::wrap(
                // Onshape: the update button is highlighted (#fcda7f, #fab601 border) when out of date.
                div().id("tbh-dr-update").flex_none().on_hover(cx.listener(|this, on: &bool, window, cx| this.tool_hover("Update from this workspace (ctrl+q)", *on, window, cx))).child(crate::ui::tool_button("dr-update", "drawing-update", false, cx)
                    .w(cell())
                    .h(cell())
                    .when(out_of_date, |b| b.bg(noshape_ui::role::border_warning()).border(noshape_ui::strong_line()).border_color(noshape_ui::role::border_editing()))
                    .opacity(if imported { noshape_ui::faded(0.3) } else if up_to_date { noshape_ui::faded(0.4) } else { 1.0 })
                    .map(|b| noshape_ui::still_button(b, up_to_date || imported))
                    .when(help != Some("Update from this workspace (ctrl+q)"), |b| b.tooltip("Update from this workspace (ctrl+q)").tooltip_show_delay(crate::drawing_help::tip_delay()))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.tool_clicked("Update from this workspace (ctrl+q)", cx);
                        if !up_to_date {
                            this.update_drawing(cx)
                        }
                    })))
                    .into_any_element(),
                || "tool:Update from this workspace".into(),
            ));
        for (gi, mut g) in groups.into_iter().enumerate() {
            // Compact: views…centerlines fold side by side (one separator
            // before them), the inserts fold too.
            if !(compact && (1..=4).contains(&gi)) {
                bar = bar.child(sep());
            }
            match gi {
                // Dimensions: Medium folds Ordinate and Hole callout into the
                // Dimension ▾; Compact keeps Dimension ▾ and folds the rest
                // into an Ordinate dimension ▾.
                1 if compact => {
                    let rest = g.split_off(1.min(g.len()));
                    for t in g {
                        bar = bar.child(t.render(&ed, help, cx));
                    }
                    bar = bar.children(collapsed(gi + 100, rest, &ed, cx));
                }
                1 | 4 if medium => bar = bar.children(collapsed(gi, g, &ed, cx)),
                0 | 2 | 3 | 7 if compact => bar = bar.children(collapsed(gi, g, &ed, cx)),
                // Sketch: Line…Sketch point fold into Line ▾; Hatch region and
                // Trim stay.
                5 if medium => {
                    let keep = g.split_off(6.min(g.len()));
                    bar = bar.children(collapsed(gi, g, &ed, cx));
                    for t in keep {
                        bar = bar.child(t.render(&ed, help, cx));
                    }
                }
                _ => {
                    for t in g {
                        bar = bar.child(t.render(&ed, help, cx));
                    }
                }
            }
        }
        bar
            .into_any_element()
    }
}
