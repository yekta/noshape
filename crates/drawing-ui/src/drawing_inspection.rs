//! Drawing editor: Onshape's Inspection item tool (right end of the
//! toolbar, with the "Hide inspection items" toggle): Manual (click
//! annotations; numbers increase) or Automatic (Scope: drawing, sheet or
//! selected view; Preview), the border shape, Reorder inspection items,
//! Remove (all) inspection item(s), and the "Inspection list" CSV.

use crate::drawing_view::*;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputState};
use crate::os_ui::OsDropdownExt as _;
use gpui_kit::component::{Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use noshape_model::drawing::build::PickTarget;
use noshape_model::drawing::inspection::Scope;
use noshape_model::drawing::*;

/// Inspection item dialog state.
pub struct InspectionDlg {
    pub automatic: bool,
    /// Automatic scope: 0 drawing, 1 current sheet, 2 selected view.
    pub scope: u8,
    /// Reorder: the next number to assign (typed in the Number field).
    pub reorder: Option<Entity<InputState>>,
    /// Edit (double-click / context menu): the item and its Number field.
    pub edit: Option<(u64, Entity<InputState>)>,
    /// Manual: the hovered annotation previewed with the next number.
    pub hover: Option<u64>,
    /// Manual: the Number field (the next number; it counts up per item).
    pub number: Option<Entity<InputState>>,
    /// The items' border shape and size in characters (None: the drawing's).
    pub shape: Option<InspectionShape>,
    pub chars: Option<u8>,
    /// The items' text height (drawing units; the drawing's Inspection items › Text to start).
    pub height: Option<Entity<InputState>>,
    /// An item was placed since the dialog opened (its ✓ is pale until then, live drw-inspection-item 6 / 7).
    pub placed: bool,
}

impl DrawingEditor {
    pub fn open_inspection(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let again = self.inspection.is_some();
        self.leave_panels(cx);
        self.inspection = match again {
            true => None,
            false => {
                let next = self.drawing.next_inspection_number().to_string();
                let number = cx.new(|cx| InputState::new(window, cx).select_on_focus(false).revert_on_escape(false).default_value(next));
                let height = Some(self.inspection_height_field(None, window, cx));
                Some(InspectionDlg { automatic: false, scope: 0, reorder: None, edit: None, hover: None, number: Some(number), shape: None, chars: None, height, placed: false })
            }
        };
        self.set_preview(None, cx);
        self.tool = Tool::Select;
        // (No prompt: live drw-inspection-item 6 shows the dialog alone.)
        self.status = None;
        cx.notify();
    }

    /// Context menu › Reorder inspection items: type a number, click items (live2 drw-inspection-reorder: the field
    /// starts empty).
    pub fn start_reorder_inspection(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let st = cx.new(|cx| InputState::new(window, cx).select_on_focus(false).revert_on_escape(false));
        self.inspection = Some(InspectionDlg { automatic: false, scope: 0, reorder: Some(st), edit: None, hover: None, number: None, shape: None, chars: None, height: None, placed: false });
        self.status = Some("Reorder inspection items: click the items in their new order".into());
        cx.notify();
    }

    /// Edit an item (double-click it, or Edit in its context menu): the
    /// Inspection item dialog on it (live2 drw-inspection-edit: Manual | Automatic, Number, its shape and width); the
    /// checkmark applies.
    pub fn edit_inspection(&mut self, id: u64, window: &mut Window, cx: &mut Context<Self>) {
        let Some(a) = self.drawing.sheets[self.sheet].annotations.iter().find(|a| a.id == id) else { return };
        let Some(n) = a.inspection else { return };
        let (shape, chars, own) = (a.inspection_shape, a.inspection_chars, a.inspection_height);
        let st = cx.new(|cx| InputState::new(window, cx).select_on_focus(false).revert_on_escape(false).default_value(n.to_string()));
        let height = Some(self.inspection_height_field(own, window, cx));
        self.inspection = Some(InspectionDlg { automatic: false, scope: 0, reorder: None, edit: Some((id, st)), hover: None, number: None, shape, chars, height, placed: true });
        self.selection = vec![Sel::Annotation(id)];
        cx.notify();
    }

    /// The Text height field: `own` (mm) or the drawing's, four decimals in the drawing's units ("0.0800").
    fn inspection_height_field(&self, own: Option<f64>, window: &mut Window, cx: &mut Context<Self>) -> Entity<InputState> {
        let text = crate::drawing_note::note_height_text(own.unwrap_or(self.drawing.props.inspection_text_height), self.drawing.units_mm);
        cx.new(|cx| InputState::new(window, cx).select_on_focus(true).default_value(text))
    }

    /// The dialog's text height for its items in mm (None: the drawing's).
    fn inspection_height(&self, cx: &App) -> Option<f64> {
        let st = self.inspection.as_ref()?.height.as_ref()?;
        let h = crate::drawing_note::parse_note_height(&st.read(cx).value(), self.drawing.units_mm)?;
        let shown = |mm: f64| crate::drawing_note::note_height_text(mm, self.drawing.units_mm);
        (shown(h) != shown(self.drawing.props.inspection_text_height)).then_some(h)
    }

    /// The annotation whose inspection bubble is under pick `pick`.
    pub fn inspection_at(&self, pick: Option<u32>) -> Option<u64> {
        match self.built.as_ref()?.picks.get(pick? as usize)? {
            PickTarget::Inspection(id) => Some(*id),
            _ => None,
        }
    }

    /// End of a bubble drag: the number moves to the annotation under the
    /// cursor (Onshape: drag an inspection item onto another annotation).
    pub fn drop_inspection(&mut self, from: u64, cx: &mut Context<Self>) {
        self.update_hover(cx);
        let Some(Sel::Annotation(to)) = self.sel_at(self.hover, self.cursor) else { return };
        if to == from {
            return;
        }
        self.edit_sheet("Move inspection item", cx, |s| noshape_scene::drawing_tools::move_inspection(s, from, to));
        self.selection = vec![Sel::Annotation(to)];
    }

    /// Manual mode: hovering an annotation previews its inspection item.
    pub fn inspection_hover(&mut self, cx: &mut Context<Self>) {
        let Some(d) = &self.inspection else { return };
        if d.automatic || d.edit.is_some() {
            return;
        }
        let reorder = d.reorder.as_ref().map(|st| st.read(cx).value().trim().parse::<u32>().unwrap_or(1));
        let typed = d.number.as_ref().and_then(|st| st.read(cx).value().trim().parse::<u32>().ok());
        let (shape, chars) = (d.shape, d.chars);
        let height = self.inspection_height(cx);
        let prev = d.hover;
        let id = match self.sel_at(self.hover, self.cursor) {
            Some(Sel::Annotation(id)) if reorder.is_some() || self.drawing.sheets[self.sheet].annotations.iter().any(|a| a.id == id && a.inspection.is_none()) => Some(id),
            _ => None,
        };
        if id == prev {
            return;
        }
        if let Some(d) = &mut self.inspection {
            d.hover = id;
        }
        let preview = id.map(|id| {
            let n = reorder.or(typed).unwrap_or_else(|| self.drawing.next_inspection_number());
            let mut dr = self.drawing.clone();
            if let Some(a) = dr.sheets[self.sheet].annotations.iter_mut().find(|a| a.id == id) {
                a.inspection = Some(n);
                if reorder.is_none() {
                    (a.inspection_shape, a.inspection_chars, a.inspection_height) = (shape, chars, height);
                }
            }
            dr
        });
        self.set_preview(preview, cx);
    }

    /// Esc: close without applying (drops the hover preview).
    pub fn cancel_inspection(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(d) = self.inspection.take() else { return false };
        if d.hover.is_some() {
            self.set_preview(None, cx);
        }
        true
    }

    /// Checkmark: apply an edited number, close the dialog.
    fn close_inspection(&mut self, cx: &mut Context<Self>) {
        let height = self.inspection_height(cx);
        if let Some(InspectionDlg { edit: Some((id, st)), shape, chars, .. }) = self.inspection.take()
            && let Ok(n) = st.read(cx).value().trim().parse::<u32>()
        {
            self.edit_sheet("Edit inspection item", cx, |s| {
                noshape_scene::drawing_tools::set_inspection(s, id, Some(n));
                if let Some(a) = s.annotations.iter_mut().find(|a| a.id == id) {
                    (a.inspection_shape, a.inspection_chars, a.inspection_height) = (shape, chars, height);
                }
            });
        }
        self.status = None;
        self.set_preview(None, cx);
        cx.notify();
    }

    /// Click while the dialog is open (Manual / Reorder). True when used.
    pub fn inspection_click(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(d) = &self.inspection else { return false };
        if d.automatic || d.edit.is_some() {
            return d.automatic;
        }
        let reorder = d.reorder.clone();
        let (field, shape, chars) = (d.number.clone(), d.shape, d.chars);
        let height = self.inspection_height(cx);
        self.update_hover(cx);
        let Some(Sel::Annotation(id)) = self.sel_at(self.hover, self.cursor) else { return true };
        let typed = |st: &Entity<InputState>| st.read(cx).value().trim().parse::<u32>().ok();
        let number = match (&reorder, &field) {
            (Some(st), _) => typed(st).unwrap_or(1),
            (None, Some(st)) => typed(st).unwrap_or_else(|| self.drawing.next_inspection_number()),
            (None, None) => self.drawing.next_inspection_number(),
        };
        self.preview = None;
        if let Some(d) = &mut self.inspection {
            d.hover = None;
            d.placed = true;
        }
        let manual = reorder.is_none();
        self.edit_sheet("Inspection item", cx, |s| {
            noshape_scene::drawing_tools::set_inspection(s, id, Some(number));
            if manual && let Some(a) = s.annotations.iter_mut().find(|a| a.id == id) {
                (a.inspection_shape, a.inspection_chars, a.inspection_height) = (shape, chars, height);
            }
        });
        // The Number field increments after each item (Onshape).
        if let Some(st) = reorder.or(field) {
            st.update(cx, |s, cx| s.set_value((number + 1).to_string(), window, cx));
        }
        true
    }

    /// Automatic: number the scope (Preview applies; Undo reverts).
    fn inspection_preview(&mut self, cx: &mut Context<Self>) {
        let Some(d) = &self.inspection else { return };
        let view = self.selection.iter().find_map(|s| s.as_view());
        let scope = match (d.scope, view) {
            (1, _) => Scope::Sheet(self.sheet),
            (2, Some(v)) => Scope::View(self.sheet, v),
            (2, None) => {
                self.status = Some("Select a view for the scope".into());
                cx.notify();
                return;
            }
            _ => Scope::Drawing,
        };
        let (shape, chars) = (d.shape, d.chars);
        let height = self.inspection_height(cx);
        let mut n = 0;
        self.edit("Inspection items", cx, |dr| {
            let before: Vec<Vec<bool>> = dr.sheets.iter().map(|s| s.annotations.iter().map(|a| a.inspection.is_some()).collect()).collect();
            n = dr.auto_inspection(scope);
            for (s, had) in dr.sheets.iter_mut().zip(&before) {
                for (a, had) in s.annotations.iter_mut().zip(had) {
                    if a.inspection.is_some() && !had {
                        (a.inspection_shape, a.inspection_chars, a.inspection_height) = (shape, chars, height);
                    }
                }
            }
        });
        if let Some(d) = &mut self.inspection {
            d.placed |= n > 0;
        }
        self.status = Some(format!("{n} inspection items added").into());
        cx.notify();
    }

    pub fn toggle_hide_inspection(&mut self, cx: &mut Context<Self>) {
        let hide = !self.drawing.props.hide_inspection;
        // In a version (view only) it hides them on screen only.
        if self.doc.read(cx).session.viewing.is_some() {
            self.drawing.props.hide_inspection = hide;
            self.refresh(cx);
            cx.notify();
            return;
        }
        self.edit(if hide { "Hide inspection items" } else { "Show inspection items" }, cx, |d| d.props.hide_inspection = hide);
    }

    /// The context menu of an inspection bubble (live 2226).
    pub fn inspection_entries(&self, a: &Annotation) -> Vec<MenuEntry> {
        if a.inspection.is_none() {
            return vec![];
        }
        let id = a.id;
        let mut out = vec![
            MenuEntry::item("Edit...", move |t, w, cx| t.edit_inspection(id, w, cx)),
            MenuEntry::item("Reorder inspection items...", move |t, w, cx| t.start_reorder_inspection(w, cx)),
            MenuEntry::item("Remove inspection item", move |t, _, cx| {
                t.edit_sheet("Remove inspection item", cx, |s| noshape_scene::drawing_tools::set_inspection(s, id, None))
            }),
            MenuEntry::item("Remove all inspection items", |t, _, cx| t.edit("Remove all inspection items", cx, |d| d.remove_all_inspection())),
        ];
        // Clear selection · Zoom to fit, no Delete.
        out.extend(Self::selection_tail().into_iter().take(3));
        out
    }

    /// Inspection rows with hole callout texts from the model; `all` = the
    /// Drawing definition list.
    pub fn inspection_rows(&self, all: bool) -> Vec<noshape_model::drawing::inspection::InspectionRow> {
        let (d, sources, info) = (&self.drawing, &self.sources, &self.info);
        self.drawing.inspection_rows_with(&|si, a| noshape_model::drawing::build::shown_text(d, si, sources, info, a), all)
    }

    /// Export › Inspection list / Drawing definition list (CSV).
    pub fn export_inspection_list(&mut self, all: bool, window: &mut Window, cx: &mut Context<Self>) {
        let name = self.doc.read(cx).session.doc.tab(self.tab).map(|t| t.name.clone()).unwrap_or_else(|| "Drawing".into());
        let csv = noshape_model::drawing::inspection::rows_csv(&self.drawing, &self.inspection_rows(all));
        let doc = self.doc.clone();
        let file = format!("{name} {}.csv", if all { "drawing definition list" } else { "inspection list" });
        crate::file_dialogs::request_save_path("Export inspection list", file, "csv", window, cx, move |path, cx| {
            crate::export_store::say_written(&doc, &path, std::fs::write(&path, csv), cx);
        });
    }

    pub fn render_inspection_dlg(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let d = self.inspection.as_ref()?;
        let (automatic, scope) = (d.automatic, d.scope);
        let reorder = d.reorder.clone();
        let edit = d.edit.as_ref().map(|e| e.1.clone());
        let number = d.number.clone();
        let height = d.height.clone();
        let ready = d.placed || d.reorder.is_some();
        let tab = |id: &'static str, label: &'static str, on: bool, value: bool, cx: &mut Context<Self>| {
            // Live drw-inspection-item 6: the two tabs share the width, 29 px.
            div()
                .id(id)
                .map(|d| crate::ui_script::mark(d, || format!("tab:{label}")))
                .flex_1()
                .h(noshape_ui::md(29.))
                .flex()
                .items_center()
                .justify_center()
                .text_size(noshape_ui::text_step(13.33))
                .cursor_pointer()
                .border_b_1()
                .when(on, |e| e.border_b_2().border_color(noshape_ui::role::accent_fill()).text_color(noshape_ui::role::text_emphasis()).font_weight(noshape_ui::medium()))
                .when(!on, |e| e.border_color(noshape_ui::role::border_divider()).text_color(noshape_ui::role::text_primary()))
                .map(|d| noshape_ui::pane_tab(d, on))
                .child(label)
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    if let Some(d) = &mut this.inspection {
                        d.automatic = value;
                        d.reorder = None;
                    }
                    cx.notify();
                }))
        };
        let ed = cx.entity();
        // Shape and Border size: the drawing's entry is listed again with
        // " (Drawing)" right after it, and is the default (live 2132).
        let (own_shape, own_chars) = (d.shape, d.chars);
        let (drawing_shape, drawing_chars) = (self.drawing.props.inspection_shape, self.drawing.props.inspection_border_chars);
        let shape_items: Vec<(String, Option<InspectionShape>)> = InspectionShape::ALL
            .iter()
            .flat_map(|&s| {
                let mut v = vec![(s.name().to_string(), Some(s))];
                if s == drawing_shape {
                    v.push((format!("{} (Drawing)", s.name()), None));
                }
                v
            })
            .collect();
        let chars_name = |n: u8| match n {
            0 => "Tight Fit".to_string(),
            1 => "1 Character".to_string(),
            n => format!("{n} Characters"),
        };
        let chars_items: Vec<(String, Option<u8>)> = (0..=5u8)
            .flat_map(|n| {
                let mut v = vec![(chars_name(n), Some(n))];
                if n == drawing_chars {
                    v.push((format!("{} (Drawing)", chars_name(n)), None));
                }
                v
            })
            .collect();
        let shape_label = shape_items.iter().find(|i| i.1 == own_shape).map(|i| i.0.clone()).unwrap_or_default();
        let chars_label = chars_items.iter().find(|i| i.1 == own_chars).map(|i| i.0.clone()).unwrap_or_default();
        let fields = serde_json::json!([{ "label": "Border shape", "kind": "select", "value": shape_label }, { "label": "Border size", "kind": "select", "value": chars_label }]);
        let ed2 = ed.clone();
        let items2 = shape_items.clone();
        // A select's look (live drw-inspection-item 6): its value at the left, the caret at the right edge.
        let select = |id: &'static str, label: String| {
            let mark = format!("dropdown:{label}");
            crate::ui_script::mark(
                h_flex()
                    .id(id)
                    .debug_selector(|| id.into())
                    .map(|d| if noshape_ui::floating() { d.w_full() } else { d.w(noshape_ui::text_width(164.)) })
                    .h(noshape_ui::md(24.))
                    .pl(noshape_ui::typed_side(5.))
                    .pr(noshape_ui::spaced(4.))
                    .justify_between()
                    .cursor_pointer()
                    .when(noshape_ui::floating(), |d| d.gap(noshape_ui::spaced(4.)))
                    .child(div().map(noshape_ui::choice_name).text_size(noshape_ui::text_step(13.33)).text_color(noshape_ui::role::text_primary()).child(label))
                    .child(crate::ui::menu_arrow("ui-select-caret", 8., noshape_ui::role::text_label())),
                move || mark.clone(),
            )
        };
        let shapes = select("insp-shape", shape_label).os_dropdown_menu("insp-shape-dd", true, move |mut m, _, _| {
            for (label, v) in &items2 {
                let (e, v) = (ed2.clone(), *v);
                m = m.item(crate::os_menu::OsMenuItem::new(label.clone()).checked(v == own_shape).on_click(move |_, _, cx| {
                    e.update(cx, |t, cx| {
                        if let Some(d) = &mut t.inspection {
                            d.shape = v;
                        }
                        cx.notify();
                    })
                }));
            }
            m
        });
        let ed2 = ed.clone();
        let items2 = chars_items.clone();
        let widths = select("insp-chars", chars_label).os_dropdown_menu("insp-chars-dd", true, move |mut m, _, _| {
            for (label, v) in &items2 {
                let (e, v) = (ed2.clone(), *v);
                m = m.item(crate::os_menu::OsMenuItem::new(label.clone()).checked(v == own_chars).on_click(move |_, _, cx| {
                    e.update(cx, |t, cx| {
                        if let Some(d) = &mut t.inspection {
                            d.chars = v;
                        }
                        cx.notify();
                    })
                }));
            }
            m
        });
        // In the new look a field takes the room its row leaves it.
        let wide = |field: AnyElement| if noshape_ui::floating() { div().flex_1().min_w_0().child(field).into_any_element() } else { field };
        let row = |label: &'static str, body: AnyElement| h_flex().h(px(noshape_ui::line_row(30.))).px(noshape_ui::inset(6.)).child(div().ml(noshape_ui::text_inset()).mr(noshape_ui::name_gap()).w(noshape_ui::length::label_sm()).text_size(noshape_ui::text_step(12.)).child(label)).child(wide(body)).into_any_element();
        let mut body = v_flex().p(noshape_ui::spaced(3.)).gap(noshape_ui::card_gap(0.));
        let mut text: Vec<String> = vec![(if reorder.is_some() { "Reorder inspection items" } else { "Inspection item" }).into()];
        let mut options = 0..0;
        if let Some(st) = reorder.as_ref() {
            // Live (live2 drw-inspection-reorder): the instruction, then Number: (empty until typed).
            const HINT: &str = "Enter new inspection item identifier and then select the item to renumber";
            body = body.child(div().px(noshape_ui::inset(6.)).mx(noshape_ui::text_inset()).py(noshape_ui::spaced(4.)).text_size(noshape_ui::text_step(12.)).child(HINT)).child(row("Number:", Input::new(st).small().map(noshape_ui::kit_field).into_any_element()));
            text.extend([HINT.into(), "Number:".into()]);
            let v = st.read(cx).value().to_string();
            if !v.is_empty() {
                text.push(v);
            }
        } else {
            body = body.child(h_flex().map(|d| noshape_ui::first_tabs(d, 0., noshape_ui::spaced(3.))).when(noshape_ui::floating(), |d| d.mb(px(0.))).child(tab("insp-manual", "Manual", !automatic, false, cx)).child(tab("insp-auto", "Automatic", automatic, true, cx)));
            text.extend(["Manual".into(), "Automatic".into()]);
            // Number in both modes (live behaviours D6: Automatic adds Scope and Preview), and when editing an item:
            // its value in a small grey box sized to it (live drw-inspection-item 6).
            if let Some(st) = edit.as_ref().or(number.as_ref()) {
                let v = st.read(cx).value().to_string();
                let w = 8. * v.chars().count().max(1) as f32 + 6.;
                body = body.child(
                    h_flex()
                        .h(noshape_ui::md(26.))
                        .px(noshape_ui::inset(5.))
                        .gap(if noshape_ui::floating() { noshape_ui::name_gap() } else { noshape_ui::card_gap(3.) })
                        .child(div().ml(noshape_ui::text_inset()).text_size(noshape_ui::text_step(12.)).child("Number:"))
                        .child(match noshape_ui::floating() {
                            true => noshape_ui::input_box(div().w(px(w + 48.)).h(noshape_ui::md(26.)).flex().items_center()).child(Input::new(st).appearance(false).text_size(noshape_ui::text_step(13.)).xsmall().px(noshape_ui::typed_side(0.))),
                            false => div().w(px(w)).bg(noshape_ui::role::drawing_number_field()).child(Input::new(st).appearance(false).text_size(noshape_ui::text_step(12.)).xsmall()),
                        }),
                );
                text.extend(["Number:".into(), v]);
            }
            // Text height · Border shape · Border size, each underlined with its caret (live: 74 / 166 / 166 px).
            let cell = |w: f32, child: AnyElement| div().joined().w(px(w)).h(noshape_ui::md(24.)).flex().items_center().border_b_1().border_color(noshape_ui::role::border_divider()).map(noshape_ui::input_box).child(child);
            let mut opts = h_flex().joined().px(noshape_ui::inset(1.)).gap(noshape_ui::card_gap(3.)).h(noshape_ui::md(28.));
            if let Some(h) = height.as_ref() {
                let field = h_flex().map(|d| if noshape_ui::floating() { d.w_full().pr(noshape_ui::spaced(4.)) } else { d.w(noshape_ui::text_width(72.)).pl(noshape_ui::spaced(1.)).pr(noshape_ui::spaced(4.)) }).child(div().flex_1().child(Input::new(h).appearance(false).text_size(noshape_ui::text_step(13.33)).text_color(noshape_ui::role::text_primary()).xsmall().px(noshape_ui::typed_side(4.)))).child(crate::ui::menu_arrow("ui-select-caret", 8., noshape_ui::role::text_label()));
                opts = opts.child(cell(if noshape_ui::floating() { 88. } else { 74. }, crate::ui_script::mark(field, || "dropdown:Text height".into()).into_any_element()));
            }
            // The new look's two selects share what the height leaves: the last ends where the panel's other fields do.
            let select = |name: &'static str, list: Stateful<Div>| {
                let list = list.when(noshape_ui::floating(), |d| d.w_full());
                noshape_ui::answering(cell(166., list.into_any_element()), false).debug_selector(|| name.into()).when(noshape_ui::floating(), |d| d.flex_1().min_w_0())
            };
            body = body.child(opts.child(select("insp-shape-box", shapes)).child(select("insp-chars-box", widths)));
            // (The selects' options: left out of the text for later recorders, live drw-inspection-diameter s6.)
            let start = text.len();
            text.extend(shape_items.iter().map(|i| i.0.clone()));
            text.extend(chars_items.iter().map(|i| i.0.clone()));
            options = start..text.len();
            if automatic {
                // Live 2132: Scope ▾ (Drawing · Current sheet · Views) + Preview.
                let labels = ["Drawing", "Current sheet", "Views"];
                let ed3 = ed.clone();
                let scope_btn = Button::new("insp-scope").label(labels[scope as usize]).ghost().small().w(noshape_ui::length::field_lg()).dropdown_caret(true).map(noshape_ui::choice_value).map(noshape_ui::input_box).os_dropdown_menu("insp-scope-dd", true, move |mut m, _, _| {
                    for (i, l) in labels.iter().enumerate() {
                        let e = ed3.clone();
                        m = m.item(crate::os_menu::OsMenuItem::new(*l).checked(i as u8 == scope).on_click(move |_, _, cx| {
                            e.update(cx, |t, cx| {
                                if let Some(d) = &mut t.inspection {
                                    d.scope = i as u8;
                                }
                                cx.notify();
                            })
                        }));
                    }
                    m
                });
                body = body.child(row("Scope:", scope_btn.into_any_element())).child(
                    div().px(noshape_ui::inset(6.)).py(noshape_ui::spaced(4.)).child(Button::new("insp-preview").label("Preview").map(noshape_ui::outlined).small().on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.inspection_preview(cx)))),
                );
                text.push("Scope:".into());
                text.extend(labels.map(String::from));
                text.push("Preview".into());
            }
        }
        crate::ui_script::note_dialog(|| {
            let mut j = serde_json::json!({ "kind": "drawing-panel", "title": text[0] });
            if reorder.is_none() {
                j["fields"] = fields;
            }
            crate::drawing_panels::panel_text(j, text.iter().enumerate().map(|(i, t)| (t.clone(), options.contains(&i))).collect())
        });
        Some(
            v_flex()
                .id("dr-inspection-dlg")
                .absolute()
                .top(px(DIALOG_TOP))
                .left(px(self.dialog_left()))
                .bg(noshape_ui::role::form_fill())
                .map(|d| noshape_ui::drawing_room(d, if noshape_ui::floating() { 456. } else { 420. }, 3.))
                .map(noshape_ui::drawing_card)
                .text_color(noshape_ui::role::text_primary())
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .map(|d| Self::over_sheet(d, cx))
                .on_mouse_up(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(
                    noshape_ui::padded_header(noshape_ui::drawing_header(), 3.)
                        .child(noshape_ui::drawing_title(if reorder.is_some() { "Reorder inspection items" } else { "Inspection item" }))
                        // ✓ pale until an item is placed, then ✕ (live drw-inspection-item 6 / 7).
                        .child(
                            div()
                                .id("insp-ok")
                                .map(|d| noshape_ui::drawing_accept(d, !ready))
                                .cursor_pointer()
                                .child(crate::drawing_chrome::ok_check(18.))
                                .when(ready, |d| d.on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.close_inspection(cx)))),
                        )
                        .child(
                            div()
                                .id("insp-cancel")
                                .map(noshape_ui::drawing_cancel).cursor_pointer()
                                .child(crate::drawing_chrome::cancel_x(cx))
                                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                    this.cancel_inspection(cx);
                                    cx.notify();
                                })),
                        ),
                )
                .child(body)
                .into_any_element(),
        )
    }
}
