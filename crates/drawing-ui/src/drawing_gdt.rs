//! Drawing editor: Onshape's Geometric tolerance dialog (live
//! drawing/200–215, dom/drawing-gdt-*): Upper text; the label row Prefix ·
//! Type · Tolerance · Datums · Suffix; one frame row per frame (prefix box,
//! Type dropdown, the tolerance box with its before / value / after slots,
//! three datum boxes, suffix box); the button row [+] Add frame, Leader ▾
//! (Leader, All around, All over) and Ø (Show/hide symbols: the palette,
//! whose symbols are enabled per focused slot); Lower text. With the tool
//! active, clicks place frames (the dialog stays open; Esc closes it);
//! Edit… / double-click edits one (✓ applies).

use crate::drawing_view::*;
use crate::os_ui::OsDropdownExt as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::{Disableable as _, Selectable as _, Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use noshape_model::drawing::{AnnotationKind, GdtExtra, GdtLeader};

/// The Type list (glyph, name) in Onshape's order.
pub use noshape_scene::drawing_tools::GDT_TYPES;

/// The symbol palette (glyph, tooltip) in Onshape's order.
pub const PALETTE: [(&str, &str); 28] = [
    ("Ø", "Specify diameter"),
    ("SØ", "Spherical diameter"),
    ("SR", "Spherical radius"),
    ("Ⓜ", "Maximum material condition"),
    ("Ⓛ", "Least material condition"),
    ("Ⓕ", "Free state"),
    ("Ⓣ", "Tangent plane"),
    ("Ⓢ", "Regardless of feature size"),
    ("Ⓟ", "Projected tolerance zone"),
    ("Ⓤ", "Unequally disposed profile"),
    ("CR", "Controlled radius"),
    ("R", "Radius"),
    ("CF", "Continuous feature"),
    ("ST", "Statistical tolerance"),
    ("□", "Square"),
    ("Ⓘ", "Independency"),
    ("▷", "Translation"),
    ("SF", "Spot face"),
    ("↔", "Between"),
    ("⟼", "From to"),
    ("⟷", "From to"),
    ("°", "Degree"),
    ("℄", "Centerline"),
    ("⌵", "Countersink"),
    ("⌴", "Counterbore"),
    ("↧", "Depth"),
    ("⌒", "Arc length"),
    ("±", "Plus/minus"),
];

/// Slots of a frame row, in [`GdtRow::inputs`] order.
const PREFIX: usize = 0;
const BEFORE: usize = 1;
const VALUE: usize = 2;
const AFTER: usize = 3;
const DATUM0: usize = 4;
const SUFFIX: usize = 7;

/// One frame row of the dialog: its Type (index into [`GDT_TYPES`], or
/// None = Composite) and its boxes.
pub struct GdtRow {
    pub symbol: Option<usize>,
    inputs: Vec<Entity<InputState>>,
}

/// Geometric tolerance dialog state.
pub struct GdtDlg {
    /// Editing this frame (else the tool's settings for new frames).
    pub edit: Option<u64>,
    pub rows: Vec<GdtRow>,
    upper: Entity<InputState>,
    lower: Entity<InputState>,
    pub leader: GdtLeader,
    pub symbols: bool,
    /// The focused slot (row, slot; usize::MAX rows = upper / lower text).
    focus: (usize, usize),
}

/// Split a tolerance cell "Ø0.1Ⓜ" into before / value / after.
fn split_tolerance(cell: &str) -> (String, String, String) {
    let before: String = ["SØ", "Ø", "⌀"].iter().find(|p| cell.starts_with(**p)).map(|p| p.to_string()).unwrap_or_default();
    let rest = &cell[before.len()..];
    let after: String = rest.chars().rev().take_while(|c| "ⓂⓁⒻⓅⓈⓉⓊ".contains(*c)).collect::<Vec<_>>().into_iter().rev().collect();
    (before, rest[..rest.len() - after.len()].to_string(), after)
}

/// Symbols allowed in a slot (Onshape enables the rest only in texts).
fn allowed(slot: usize, sym: &str) -> bool {
    match slot {
        BEFORE => matches!(sym, "Ø" | "SØ"),
        VALUE => false,
        AFTER => matches!(sym, "Ⓜ" | "Ⓛ" | "Ⓕ" | "Ⓟ"),
        s if (DATUM0..DATUM0 + 3).contains(&s) => matches!(sym, "Ⓜ" | "Ⓛ" | "Ⓕ"),
        _ => true,
    }
}

impl DrawingEditor {
    fn gdt_row(&mut self, symbol: Option<usize>, cells: &[String], prefix: &str, suffix: &str, window: &mut Window, cx: &mut Context<Self>) -> GdtRow {
        let (before, value, after) = split_tolerance(cells.get(1).map(String::as_str).unwrap_or(""));
        let vals = [prefix.to_string(), before, value, after, cells.get(2).cloned().unwrap_or_default(), cells.get(3).cloned().unwrap_or_default(), cells.get(4).cloned().unwrap_or_default(), suffix.to_string()];
        let inputs = vals.into_iter().map(|v| cx.new(|cx| InputState::new(window, cx).select_on_focus(false).revert_on_escape(false).default_value(v))).collect();
        GdtRow { symbol, inputs }
    }

    fn new_gdt_dlg(&mut self, edit: Option<u64>, frame: &[String], extra: &GdtExtra, window: &mut Window, cx: &mut Context<Self>) -> GdtDlg {
        let sym = |c: Option<&String>| c.and_then(|s| GDT_TYPES.iter().position(|(g, _)| g == s));
        let first_sym = sym(frame.first()).or(Some(0));
        let mut rows = vec![self.gdt_row(first_sym, frame, extra.prefix.first().map(String::as_str).unwrap_or(""), extra.suffix.first().map(String::as_str).unwrap_or(""), window, cx)];
        for (i, r) in extra.rows.iter().enumerate() {
            let row = self.gdt_row(sym(r.first()), r, extra.prefix.get(i + 1).map(String::as_str).unwrap_or(""), extra.suffix.get(i + 1).map(String::as_str).unwrap_or(""), window, cx);
            rows.push(row);
        }
        let upper = cx.new(|cx| InputState::new(window, cx).select_on_focus(false).revert_on_escape(false).placeholder_style(gpui_kit::base::input::PlaceholderStyle { italic: true, weight: Some(noshape_ui::regular()), color: Some(noshape_ui::role::drawing_hint().into()) }).default_value(extra.upper.clone()));
        let lower = cx.new(|cx| InputState::new(window, cx).select_on_focus(false).revert_on_escape(false).placeholder_style(gpui_kit::base::input::PlaceholderStyle { italic: true, weight: Some(noshape_ui::regular()), color: Some(noshape_ui::role::drawing_hint().into()) }).default_value(extra.lower.clone()));
        // The Tolerance field takes the keys at once (qa5 D7: it looked
        // focused but typing went to the canvas). Deferred: the dialog is
        // created while rendering.
        let tol = rows[0].inputs[VALUE].downgrade();
        window.defer(cx, move |window, cx| {
            if let Some(st) = tol.upgrade() {
                st.update(cx, |s, cx| s.focus(window, cx));
            }
        });
        GdtDlg { edit, rows, upper, lower, leader: extra.leader, symbols: false, focus: (0, VALUE) }
    }

    /// Create / drop the dialog with the Geometric tolerance tool.
    pub fn sync_gdt_dlg(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let active = matches!(self.tool, Tool::Gdt);
        let placing = self.gdt_dlg.as_ref().is_some_and(|d| d.edit.is_none());
        if active && self.gdt_dlg.is_none() {
            self.gdt_dlg = Some(self.new_gdt_dlg(None, &[], &GdtExtra::default(), window, cx));
        } else if !active && placing {
            self.gdt_dlg = None;
        }
        self.limit_gdt_texts(window, cx);
    }

    /// The help's limits (H:geometric_tolerance): Upper text 50 characters,
    /// Lower text 200, Prefix / Suffix 20 each, up to 7 symbols on each side
    /// of the tolerance.
    fn limit_gdt_texts(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(d) = &self.gdt_dlg else { return };
        let mut boxes: Vec<(Entity<InputState>, usize)> = vec![(d.upper.clone(), 50), (d.lower.clone(), 200)];
        for r in &d.rows {
            boxes.extend([(r.inputs[PREFIX].clone(), 20), (r.inputs[SUFFIX].clone(), 20), (r.inputs[BEFORE].clone(), 7), (r.inputs[AFTER].clone(), 7)]);
        }
        for (st, max) in boxes {
            let v = st.read(cx).value().to_string();
            if v.chars().count() > max {
                let cut: String = v.chars().take(max).collect();
                st.update(cx, |s, cx| s.set_value(cut, window, cx));
            }
        }
    }

    /// Edit… / double-click on a geometric tolerance.
    pub fn open_gdt_edit(&mut self, id: u64, window: &mut Window, cx: &mut Context<Self>) {
        let Some((frame, extra)) = self.current_sheet().annotations.iter().find(|a| a.id == id).and_then(|a| match &a.kind {
            AnnotationKind::Gdt { frame, extra, .. } => Some((frame.clone(), (**extra).clone())),
            _ => None,
        }) else {
            return;
        };
        self.tool = Tool::Select;
        self.gdt_dlg = Some(self.new_gdt_dlg(Some(id), &frame, &extra, window, cx));
        cx.notify();
    }

    /// The dialog's frame (first row) and extra, None when nothing is entered.
    pub(crate) fn gdt_values(&self, cx: &App) -> Option<(Vec<String>, GdtExtra)> {
        let d = self.gdt_dlg.as_ref()?;
        let v = |e: &Entity<InputState>| e.read(cx).value().to_string();
        let rows: Vec<noshape_scene::drawing_tools::GdtRowValues> = d
            .rows
            .iter()
            .map(|r| noshape_scene::drawing_tools::GdtRowValues {
                symbol: r.symbol,
                prefix: v(&r.inputs[PREFIX]),
                before: v(&r.inputs[BEFORE]),
                value: v(&r.inputs[VALUE]),
                after: v(&r.inputs[AFTER]),
                datums: [0, 1, 2].map(|k| v(&r.inputs[DATUM0 + k])),
                suffix: v(&r.inputs[SUFFIX]),
            })
            .collect();
        noshape_scene::drawing_tools::gdt_values(&rows, &v(&d.upper), &v(&d.lower), d.leader)
    }

    /// A click with the tool (the dialog stays open; help A41): on a
    /// dimension the frame goes under its value and follows it (grouped);
    /// on a view snap the click anchors a leader and the next click places
    /// the frame; on an edge the frame goes there, without a leader, and
    /// moves with the view (live2 gtol-1119, as 11-07: a second click places
    /// a second frame); elsewhere it goes on the sheet.
    pub fn gdt_click(&mut self, cx: &mut Context<Self>) -> bool {
        if !matches!(self.tool, Tool::Gdt) {
            return false;
        }
        // Nothing entered: the default frame, the position symbol (live 11-26 q-gdt-retake: with every slot empty an
        // edge click starts a leader and the next click places one ⌖ frame; ✓ waits for an entry).
        let (frame, extra) = self.gdt_values(cx).unwrap_or_else(|| (vec![noshape_scene::drawing_tools::GDT_TYPES[0].0.to_string(), String::new()], Default::default()));
        let c = self.cursor;
        let id = self.current_sheet().next_annotation_id();
        // The second click of a leader placement.
        if let Some(l) = self.note_leader.take() {
            let mut a = noshape_scene::drawing_tools::gdt(id, c, frame, extra);
            if let AnnotationKind::Gdt { leaders, .. } = &mut a.kind {
                leaders.push(l);
            }
            // Associative: a lost point turns the leader red (live 1625).
            if let Some(r) = self.leader_ref.take() {
                a.refs.push(noshape_model::drawing::AnnotationRef { slot: 100, point: r });
            }
            self.edit_sheet("Geometric tolerance", cx, |s| s.annotations.push(a));
            // The leader's rubber band goes with the pending leader.
            self.update_preview(cx);
            return true;
        }
        // On a dimension's value: centred under it; on its lines (an
        // extension line): the left edge on the line. Either follows the
        // dimension (live request 1624).
        let pk = self.pk();
        let on_dim = pk.gdt_on_dimension_value(c).or_else(|| if self.snap_at(c).is_none() { pk.gdt_on_dimension_line(c) } else { None });
        if let Some(on) = on_dim {
            let mut extra = extra;
            extra.on = Some(on);
            self.edit_sheet("Geometric tolerance", cx, |s| s.annotations.push(noshape_scene::drawing_tools::gdt(id, c, frame, extra)));
            cx.notify();
            return true;
        }
        // A view snap (a dimension's end sits on one): a leader to it.
        if let Some(p) = self.snap_at(c) {
            self.note_leader = Some(noshape_model::drawing::Leader { view: Some(p.view), point: p.p, ..Default::default() });
            self.leader_ref = p.r.clone();
            cx.notify();
            return true;
        }
        // On an edge: a leader from the point clicked, the next click places the frame (live drw-dims-1123 gdt.md; gtol-1119
        // had recorded a frame on the edge with no leader).
        if self.pk().hovered_edge().is_some()
            && let Some(p) = self.pk().snap_or_edge_point(c)
        {
            self.note_leader = Some(noshape_model::drawing::Leader { view: Some(p.view), point: p.p, ..Default::default() });
            self.leader_ref = p.r.clone();
            cx.notify();
            return true;
        }
        // Inside a face region: a leader from a dot there (live request 1624).
        if let Some(l) = self.face_leader(c) {
            self.note_leader = Some(l);
            self.leader_ref = None;
            cx.notify();
            return true;
        }
        self.edit_sheet("Geometric tolerance", cx, |s| s.annotations.push(noshape_scene::drawing_tools::gdt(id, c, frame, extra)));
        cx.notify();
        true
    }

    /// A leader ending in a dot at sheet point `c` inside a view (a face
    /// region), for the Geometric tolerance and Surface finish tools.
    pub fn face_leader(&self, c: [f64; 2]) -> Option<noshape_model::drawing::Leader> {
        let view = self.pk().view_containing(c)?;
        let point = self.placement(view)?.to_view(c);
        Some(noshape_model::drawing::Leader { view: Some(view), point, dot: true, ..Default::default() })
    }

    pub fn close_gdt_dlg(&mut self, ok: bool, cx: &mut Context<Self>) {
        let values = self.gdt_values(cx);
        let Some(d) = self.gdt_dlg.take() else { return };
        if ok
            && let (Some(id), Some((frame, extra))) = (d.edit, values)
        {
            self.edit_sheet("Edit geometric tolerance", cx, |s| {
                if let Some(AnnotationKind::Gdt { frame: f, extra: e, .. }) = s.annotations.iter_mut().find(|a| a.id == id).map(|a| &mut a.kind) {
                    *f = frame;
                    let on = e.on;
                    **e = extra;
                    e.on = on;
                }
            });
        }
        if d.edit.is_none() {
            self.tool = Tool::Select;
        }
        cx.notify();
    }

    fn gdt_insert(&mut self, sym: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(d) = &self.gdt_dlg else { return };
        let (row, slot) = d.focus;
        let input = match row {
            usize::MAX if slot == 0 => d.upper.clone(),
            usize::MAX => d.lower.clone(),
            r => match d.rows.get(r) {
                Some(r) => r.inputs[slot].clone(),
                None => return,
            },
        };
        let sym = sym.to_string();
        input.update(cx, |s, cx| {
            let v = format!("{}{sym}", s.value());
            s.set_value(v, window, cx);
        });
        cx.notify();
    }

    pub fn render_gdt_dlg(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let entered = self.gdt_values(cx).is_some();
        let d = self.gdt_dlg.as_ref()?;
        // (The panel's texts in reading order for the ui-parity runner, as live's recorder reads them: live 2146.)
        crate::ui_script::note_dialog(|| serde_json::json!({ "kind": "drawing-panel", "title": "Geometric tolerance", "text": ["Geometric tolerance", "Prefix", "Type", "Tolerance", "Datums", "Suffix", "+"] }));
        let ink = noshape_ui::role::text_primary();
        let ed = cx.entity();
        let focus = d.focus;
        let leader = d.leader;
        let show_symbols = d.symbols;
        let frames = d.rows.len();
        let (upper, lower) = (d.upper.clone(), d.lower.clone());
        let rows: Vec<(Option<usize>, Vec<Entity<InputState>>)> = d.rows.iter().map(|r| (r.symbol, r.inputs.clone())).collect();
        // A slot (live dom drawing-gdt-dialog-empty): a borderless input over a
        // `#999` underline; it records the focused slot (for the symbol palette).
        let slot_box = |row: usize, slot: usize, input: &Entity<InputState>, w: f32, cx: &mut Context<Self>| {
            div()
                .w(px(w))
                .h(noshape_ui::md(24.))
                .border_b_1()
                .border_color(noshape_ui::rule(noshape_ui::role::text_hint()))
                .map(|slot_box| noshape_ui::tolerance_slot(slot_box, focus == (row, slot)))
                .text_size(noshape_ui::text_step(16.))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _: &MouseDownEvent, _, cx| {
                        if let Some(d) = &mut this.gdt_dlg {
                            d.focus = (row, slot);
                        }
                        cx.notify();
                    }),
                )
                .child(Input::new(input).text_size(noshape_ui::text_step(21.)).appearance(false).small().text_color(noshape_ui::ink(noshape_ui::role::text_label())).px(px(0.)).pl(noshape_ui::typed_side(0.)))
        };
        // A 69 x 34 cell: 1 px `#ccc`, radius 4, the slot 6 px in.
        let cell = |row: usize, slot: usize, input: &Entity<InputState>, cx: &mut Context<Self>| div().w(noshape_ui::text_width(69.)).h(noshape_ui::md(34.)).flex_none().px(noshape_ui::spaced(6.)).pt(noshape_ui::spaced(2.)).border_1().border_color(noshape_ui::role::border_field()).rounded(noshape_ui::corner(4.)).bg(crate::drawing_view::panel_ground()).map(noshape_ui::tolerance_frame).child(slot_box(row, slot, input, 55., cx));
        // Label columns as live: Prefix 87, Type 67, Tolerance 239, Datums 245, Suffix.
        let label_row = h_flex().ml(noshape_ui::text_inset()).h(noshape_ui::xs(20.)).mt(noshape_ui::card_gap(3.)).text_size(noshape_ui::text_step(14.)).child(div().w(noshape_ui::text_width(87.)).child("Prefix")).child(div().w(noshape_ui::text_width(67.)).child("Type")).child(div().w(noshape_ui::text_width(239.)).child("Tolerance")).child(div().w(noshape_ui::text_width(245.)).child("Datums")).child(div().child("Suffix"));
        let sep = || div().w(noshape_ui::hairline()).h(noshape_ui::md(34.)).mx(noshape_ui::spaced(8.)).flex_none().bg(noshape_ui::role::border_divider());
        let mut frame_rows = v_flex().joined().mt(noshape_ui::spaced(6.)).gap(noshape_ui::between(6.));
        for (ri, (symbol, inputs)) in rows.iter().enumerate() {
            // Type: the 14 types; rows after the first start with Composite.
            let ed2 = ed.clone();
            let cur = *symbol;
            let label = match cur {
                Some(i) => GDT_TYPES[i].0.to_string(),
                None => "⌖⌖".to_string(),
            };
            // Live: a 50 x 30 white button, 1 px `#ccc`, radius 4: the symbol and a caret.
            let type_btn = Button::new(("gdt-type", ri)).child(div().text_size(noshape_ui::text_step(18.)).child(label)).ghost().small().w(noshape_ui::text_width(50.)).h(noshape_ui::item_height(30.)).text_size(noshape_ui::text_step(16.)).border_1().border_color(noshape_ui::role::border_field()).rounded(noshape_ui::corner(4.)).bg(crate::drawing_view::panel_ground()).map(noshape_ui::choice_value).map(noshape_ui::input_box).dropdown_caret(true).tooltip(match cur {
                Some(i) => GDT_TYPES[i].1,
                None => "Composite",
            });
            let type_btn = type_btn.os_dropdown_menu(SharedString::from(format!("gdt-type-{ri}-dd")), false, move |mut m, _, _| {
                // The symbol is the row's icon, its name the row (live2 drw-gtol-type-list: rows read "Position").
                let mut items: Vec<(Option<usize>, &str, &str)> = Vec::new();
                if ri > 0 {
                    items.push((None, "", "Composite"));
                }
                items.extend(GDT_TYPES.iter().enumerate().map(|(i, (g, n))| (Some(i), *g, *n)));
                for (v, g, l) in items {
                    let e = ed2.clone();
                    let row = crate::os_menu::OsMenuItem::new(l.to_string());
                    let row = if g.is_empty() { row } else { row.glyph(g) };
                    m = m.item(row.checked(v == cur).on_click(move |_, _, cx| {
                        e.update(cx, |t, cx| {
                            if let Some(r) = t.gdt_dlg.as_mut().and_then(|d| d.rows.get_mut(ri)) {
                                r.symbol = v;
                            }
                            cx.notify();
                        })
                    }));
                }
                m
            });
            // Right-click a later row: Move up / Move down / Remove.
            let n = rows.len();
            let row_menu = cx.listener(move |_, e: &MouseDownEvent, window, cx| {
                if ri == 0 {
                    return;
                }
                cx.stop_propagation();
                let mut entries: Vec<MenuEntry> = Vec::new();
                if ri > 1 {
                    entries.push(MenuEntry::item("Move up", move |t, _, cx| {
                        if let Some(d) = &mut t.gdt_dlg {
                            d.rows.swap(ri, ri - 1);
                        }
                        cx.notify();
                    }));
                }
                if ri + 1 < n {
                    entries.push(MenuEntry::item("Move down", move |t, _, cx| {
                        if let Some(d) = &mut t.gdt_dlg {
                            d.rows.swap(ri, ri + 1);
                        }
                        cx.notify();
                    }));
                }
                entries.push(MenuEntry::item("Remove", move |t, _, cx| {
                    if let Some(d) = &mut t.gdt_dlg
                        && ri < d.rows.len()
                    {
                        d.rows.remove(ri);
                    }
                    cx.notify();
                }));
                let ed = cx.entity();
                let menu = crate::os_menu::OsMenu::build(window, cx, move |m, window, cx| fill_os_menu(m.drawing_context(), &entries, &ed, window, cx));
                crate::drawing_view::open_drawing_menu(e.position, menu, window, cx);
            });
            frame_rows = frame_rows.child(
                h_flex()
                    .pl(noshape_ui::inset(1.))
                    .on_mouse_down(MouseButton::Right, row_menu)
                    .child(cell(ri, PREFIX, &inputs[PREFIX], cx))
                    .child(sep())
                    .child(type_btn)
                    .child(div().w(noshape_ui::spaced(16.)))
                    .child({
                        // The tolerance cell: 221 x 34, the active one 2 px `#abcbff`.
                        let active = focus.0 == ri && (BEFORE..=AFTER).contains(&focus.1);
                        h_flex()
                            .joined()
                            .w(noshape_ui::text_width(221.))
                            .h(noshape_ui::md(34.))
                            .flex_none()
                            .px(noshape_ui::spaced(6.))
                            .pt(noshape_ui::spaced(2.))
                            .rounded(noshape_ui::corner(4.))
                            .bg(crate::drawing_view::panel_ground())
                            .when(active, |d| d.border(noshape_ui::strong_line()).border_color(noshape_ui::role::drawing_list_line()))
                            .when(!active, |d| d.border_1().border_color(noshape_ui::role::border_field()))
                            .map(noshape_ui::tolerance_frame)
                            .child(slot_box(ri, BEFORE, &inputs[BEFORE], 69., cx))
                            .child(div().w(noshape_ui::spaced(6.)))
                            .child(slot_box(ri, VALUE, &inputs[VALUE], 49., cx))
                            .child(div().w(noshape_ui::spaced(6.)))
                            .child(slot_box(ri, AFTER, &inputs[AFTER], 69., cx))
                    })
                    .child(sep())
                    .child(cell(ri, DATUM0, &inputs[DATUM0], cx))
                    .child(div().w(noshape_ui::spaced(10.)))
                    .child(cell(ri, DATUM0 + 1, &inputs[DATUM0 + 1], cx))
                    .child(div().w(noshape_ui::spaced(10.)))
                    .child(cell(ri, DATUM0 + 2, &inputs[DATUM0 + 2], cx))
                    .child(sep())
                    .child(cell(ri, SUFFIX, &inputs[SUFFIX], cx)),
            );
        }
        let ed3 = ed.clone();
        let leader_btn = Button::new("gdt-leader").child(div().text_size(noshape_ui::text_step(16.)).child("↙")).ghost().small().w(noshape_ui::text_width(50.)).h(noshape_ui::item_height(30.)).text_size(noshape_ui::text_step(16.)).border_1().border_color(noshape_ui::role::border_field()).rounded(noshape_ui::corner(4.)).bg(crate::drawing_view::panel_ground()).map(noshape_ui::choice_value).map(noshape_ui::input_box).dropdown_caret(true).tooltip("Leader").os_dropdown_menu("gdt-leader-dd", false, move |mut m, _, _| {
            for (l, v) in [("Leader", GdtLeader::Leader), ("All around", GdtLeader::AllAround), ("All over", GdtLeader::AllOver)] {
                let e = ed3.clone();
                m = m.item(crate::os_menu::OsMenuItem::new(l).checked(leader == v).on_click(move |_, _, cx| {
                    e.update(cx, |t, cx| {
                        if let Some(d) = &mut t.gdt_dlg {
                            d.leader = v;
                        }
                        cx.notify();
                    })
                }));
            }
            m
        });
        let palette = show_symbols.then(|| {
            let mut grid = h_flex().joined().flex_wrap().gap(noshape_ui::between(2.));
            for (i, (sym, tip)) in PALETTE.iter().enumerate() {
                let enabled = if focus.0 == usize::MAX || focus.1 == PREFIX || focus.1 == SUFFIX { true } else { allowed(focus.1, sym) };
                grid = grid.child(
                    div()
                        .id(("gdt-sym", i))
                        .size(noshape_ui::item_height(30.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .border_1()
                        .border_color(noshape_ui::role::border_field())
                        .rounded(noshape_ui::field_corner(0.))
                        .map(|d| noshape_ui::pane_push(d, enabled))
                        .text_size(noshape_ui::text_step(14.))
                        .tooltip(crate::ui::tooltip(*tip))
                        .when(!enabled, |d| d.opacity(noshape_ui::faded(0.3)))
                        .when(enabled, |d| d.cursor_pointer().on_click(cx.listener(move |this, _: &ClickEvent, window, cx| this.gdt_insert(sym, window, cx))))
                        .child(*sym),
                );
            }
            grid
        });
        // Upper / Lower text: a 28 px underlined field, its placeholder italic
        // `#999` (live 200).
        let text_box = |which: usize, input: &Entity<InputState>, placeholder: &'static str, cx: &mut Context<Self>| {
            div()
                .relative()
                .h(noshape_ui::md(28.))
                .border_b_1()
                .border_color(noshape_ui::hover_line(if focus == (usize::MAX, which) { noshape_ui::role::accent_fill() } else { ink }, noshape_ui::role::text_hint()))
                .map(noshape_ui::input_box)
                .map(noshape_ui::field_middle)
                .text_size(noshape_ui::text_step(14.))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _: &MouseDownEvent, _, cx| {
                        if let Some(d) = &mut this.gdt_dlg {
                            d.focus = (usize::MAX, which);
                        }
                        cx.notify();
                    }),
                )
                .child(crate::ui::input_with_placeholder(input, placeholder, cx).appearance(false).small().text_size(noshape_ui::typed_size(21.)).text_color(noshape_ui::ink(noshape_ui::role::text_label())).pl(noshape_ui::typed_side(0.)))
        };
        // Live: ✓ is enabled once something is entered (placing: it ends the tool).
        let can_accept = entered;
        Some(
            v_flex()
                .id("dr-gdt-dlg")
                // Esc in its fields closes it (actions.rs; live2 drw-geometric-tolerance-dialog).
                .key_context("GdtDialog")
                .absolute()
                .top(px(DIALOG_TOP))
                .left(px(self.dialog_left()))
                .map(|d| noshape_ui::drawing_room(d, 726., 9.))
                .bg(noshape_ui::role::form_fill())
                .map(noshape_ui::drawing_card)
                .text_color(ink)
                .text_size(noshape_ui::text_step(12.))
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_mouse_move(cx.listener(Self::pointer_off_sheet))
                .on_mouse_up(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(
                    noshape_ui::padded_header(noshape_ui::drawing_header(), 9.)
                        .child(noshape_ui::drawing_title("Geometric tolerance"))
                        .child(div().id("gdt-ok").map(|d| noshape_ui::drawing_accept(d, !can_accept)).when(can_accept, |d| d.cursor_pointer().on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.close_gdt_dlg(true, cx)))).child(crate::drawing_chrome::ok_check(18.)))
                        .child(div().id("gdt-cancel").map(noshape_ui::drawing_cancel).cursor_pointer().child(crate::drawing_chrome::cancel_x(cx)).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.close_gdt_dlg(false, cx)))),
                )
                .child(
                    v_flex()
                        .p(noshape_ui::spaced(9.))
                        .child(text_box(0, &upper, "Upper text", cx))
                        .child(label_row)
                        .child(frame_rows)
                        .child(
                    h_flex()
                        .mt(noshape_ui::spaced(11.))
                        .pl(noshape_ui::inset(1.))
                        .pb(noshape_ui::spaced(10.))
                        .joined()
                        .gap(noshape_ui::between(6.))
                        .border_b_1()
                        .border_color(noshape_ui::rule(noshape_ui::role::border_divider()))
                        // Up to 5 frames (help).
                        .child(Button::new("gdt-add").child(div().text_size(noshape_ui::text_step(20.)).child("+")).ghost().small().w(noshape_ui::text_width(50.)).h(noshape_ui::item_height(30.)).text_size(noshape_ui::text_step(20.)).border_1().border_color(noshape_ui::role::border_field()).rounded(noshape_ui::corner(4.)).map(noshape_ui::pane_button).tooltip("Add frame").disabled(frames >= 5).on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                            let row = this.gdt_row(None, &[], "", "", window, cx);
                            if let Some(d) = &mut this.gdt_dlg {
                                d.rows.push(row);
                            }
                            cx.notify();
                        })))
                        .child(leader_btn)
                        .child(Button::new("gdt-symbols").child(div().text_size(noshape_ui::text_step(16.)).child("Ø")).ghost().small().w(noshape_ui::text_width(50.)).h(noshape_ui::item_height(30.)).text_size(noshape_ui::text_step(16.)).border_1().border_color(noshape_ui::role::border_field()).rounded(noshape_ui::corner(4.)).map(noshape_ui::pane_button).tooltip("Show/hide symbols").when(show_symbols, |b| b.selected(true)).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            if let Some(d) = &mut this.gdt_dlg {
                                d.symbols = !d.symbols;
                            }
                            cx.notify();
                        }))),
                )
                        .children(palette.map(|p| p.mt(noshape_ui::line_room(6.))))
                        .child(div().mt(noshape_ui::line_room(6.)).child(text_box(1, &lower, "Lower text", cx))),
                )
                .into_any_element(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::split_tolerance;

    #[test]
    fn tolerance_slots() {
        assert_eq!(split_tolerance("Ø0.1Ⓜ"), ("Ø".into(), "0.1".into(), "Ⓜ".into()));
        assert_eq!(split_tolerance("0.05"), (String::new(), "0.05".into(), String::new()));
        assert_eq!(split_tolerance("SØ0.2ⓁⓅ"), ("SØ".into(), "0.2".into(), "ⓁⓅ".into()));
    }
}
