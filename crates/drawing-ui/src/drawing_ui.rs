//! Drawing editor chrome: toolbar, status bar, inline property panels
//! (note text, title block, scales, labels). Export: `drawing_export`.

use crate::drawing_view::*;
use crate::theme::with_alpha as theme_with_alpha;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Escape, Input, InputEvent, InputState, TextareaState};
use gpui_kit::component::{Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use noshape_model::drawing::*;

/// Parse "1:2", "2:1", "1/2", "0.5" into a scale factor.
pub use noshape_ops::drawing::parse_scale;

impl DrawingEditor {
    pub fn render_status(&mut self, cx: &mut Context<Self>) -> AnyElement {
        // Live has no tool hints (behaviours "qa (2026-10-28, P3) drawing tool
        // hints: none in live", qa DWG-TOOL-HINTS-PREVIEW): the tools show a
        // preview at the cursor instead.
        let mut parts: Vec<String> = Vec::new();
        if self.computing {
            parts.push("computing views…".into());
        }
        // Out of date: Onshape's only cue is the bright yellow Update button.
        if let Some(b) = &self.built
            && !b.dangling.is_empty()
        {
            parts.push(format!("{} dangling annotation(s)", b.dangling.len()));
        }
        // Messages (errors, prompts) are Onshape's message bubble at the
        // top center (os_ui::message_bubble), closed with its ×; a document's notice shows in its place.
        let bubble = self.status.clone().filter(|_| self.notice.is_none()).map(|msg| {
            let kind = if msg.contains("failed") || msg.contains("Error") { crate::ui::AlertKind::Error } else { crate::ui::AlertKind::Info };
            let ed = cx.entity();
            div().absolute().top(noshape_ui::spaced(8.)).left_0().right_0().flex().justify_center().child(crate::os_ui::message_bubble("dr-toast", kind, msg, move |_, _, cx| {
                ed.update(cx, |this, cx| {
                    this.status = None;
                    cx.notify();
                })
            }, cx))
        });
        // Onshape has no status bar: the tool prompt and drawing state show as
        // quiet text at the bottom-left of the drawing area.
        let quiet = (!parts.is_empty()).then(|| {
            h_flex()
                .gap(noshape_ui::spaced(12.))
                .absolute()
                .bottom(noshape_ui::spaced(6.))
                .left(noshape_ui::spaced(10.))
                .px(noshape_ui::spaced(6.))
                .py(noshape_ui::spaced(2.))
                .rounded(px(noshape_ui::t().radius.control))
                .bg(theme_with_alpha(noshape_ui::role::surface_panel(), 0.85))
                .text_size(noshape_ui::text_step(12.))
                .text_color(noshape_ui::role::text_secondary())
                .children(parts)
        });
        div().absolute().inset_0().children(bubble).children(quiet).into_any_element()
    }

    // ------------------------------------------------------------ panels

    pub fn render_panel(&mut self, window: &Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        if matches!(self.panel, Some(Panel::Note { .. })) || self.cell_inplace_box().is_some() {
            return self.render_note_panel(window, cx);
        }
        // Broken-out section before its profile closes (live 12604).
        if self.panel.is_none() && matches!(self.tool, Tool::BrokenOut { done: false, .. }) {
            return Some(self.render_broken_out_start(cx));
        }
        let panel = self.panel.as_ref()?;
        // Live's feature-style dialogs confirm with ✓ ✕ in the title row
        // (Broken-out section, live 6132 / 12604), the rest with OK / Cancel.
        let checkmark = matches!(panel, Panel::BrokenOut { .. });
        let (title, rows): (&str, Vec<AnyElement>) = match panel {
            Panel::Note { edit, .. } => {
                let title = if edit.is_some() { "Edit note" } else { "Note" };
                (title, self.note_panel_rows(cx))
            }
            Panel::Datum { .. } | Panel::SurfaceFinish { .. } | Panel::Cell { .. } | Panel::SheetName { .. } | Panel::Rotation { .. } => self.extra_panel_rows(cx)?,
            Panel::BrokenOut { .. } | Panel::CellResize { .. } | Panel::DatumTarget { .. } => self.more_panel_rows(cx)?,
            Panel::ImageProps { .. } => return self.render_image_props(cx),
            Panel::TitleBlock { inputs } => (
                "Title block (fields like {part.name}, {sheet.scale} allowed)",
                inputs
                    .iter()
                    .map(|(k, st)| h_flex().gap(noshape_ui::room(7.)).child(div().w(noshape_ui::text_width(90.)).text_size(noshape_ui::text_step(10.5)).text_color(noshape_ui::role::text_secondary()).map(noshape_ui::panel_setting_name).child(k.clone())).child(Input::new(st).xsmall().w(noshape_ui::length::field_wide()).map(noshape_ui::kit_field)).into_any_element())
                    .collect(),
            ),
        };
        Some(
            v_flex()
                .id("dr-panel")
                .debug_selector(|| "dr-panel".into())
                // Live (qa4's input audit): Esc in Rename sheet (and the other
                // small panels) cancels: the panel closes, nothing applied.
                // In a field Esc is the input's Escape action (dispatched
                // before key listeners, and it reverts an edit), so catch the
                // action too.
                .capture_action(cx.listener(|this, _: &Escape, window, cx| {
                    this.cancel_panel(cx);
                    window.focus(&this.focus, cx);
                    cx.stop_propagation();
                    cx.notify();
                }))
                .capture_key_down(cx.listener(|this, e: &KeyDownEvent, window, cx| {
                    if e.keystroke.key == "escape" {
                        this.cancel_panel(cx);
                        window.focus(&this.focus, cx);
                        cx.stop_propagation();
                        cx.notify();
                    }
                }))
                .absolute()
                .top(px(DIALOG_TOP))
                .left(px(self.dialog_left()))
                .p(noshape_ui::room(10.5))
                .joined()
                .gap(noshape_ui::room(7.))
                .bg(noshape_ui::form_ground(noshape_ui::role::surface_raised().into()))
                .border_1()
                .border_color(noshape_ui::role::border_control())
                .rounded(noshape_ui::corner(5.25))
                .shadow(noshape_ui::menu_shadow())
                .map(noshape_ui::page_dialog)
                .text_size(noshape_ui::text_step(12.25))
                .text_color(noshape_ui::role::text_primary())
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .map(|d| Self::over_sheet(d, cx))
                .on_mouse_up(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(
                    h_flex()
                        .joined()
                        .gap(noshape_ui::room(3.5))
                        .map(|d| noshape_ui::inner_header(d, 12.))
                        .child(noshape_ui::form_title(div()).when(!noshape_ui::floating(), |d| d.font_weight(noshape_ui::semibold())).child(title))
                        .when(checkmark, |h| {
                            h.child(div().id("dr-panel-check").map(|d| noshape_ui::drawing_apply(d, false)).cursor_pointer().child(crate::drawing_chrome::ok_check(16.)).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.apply_panel(cx))))
                                .child(div().id("dr-panel-x").map(noshape_ui::drawing_cancel).cursor_pointer().child(crate::drawing_chrome::cancel_x(cx)).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.cancel_panel(cx))))
                        }),
                )
                .children(rows)
                .when(!checkmark, |v| v.child(
                    h_flex()
                        .joined()
                        .gap(noshape_ui::foot_gap(7.))
                        .justify_end()
                        .child(Button::new("dr-panel-cancel").label("Cancel").ghost().small().h(noshape_ui::md(21.)).map(noshape_ui::tall_button).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.cancel_panel(cx))))
                        .child(Button::new("dr-panel-ok").label("OK").primary().small().h(noshape_ui::md(21.)).map(noshape_ui::tall_button).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.apply_panel(cx)))),
                ))
                .into_any_element(),
        )
    }

    /// The floating "Note" ✓ ✕ panel just above the note (live drawing/225)
    /// or the table cell (live 741) edited in place.
    fn render_note_panel(&mut self, window: &Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (b, above) = match self.cell_inplace_box() {
            Some(b) => (b, 0.0),
            None => (self.note_inplace_box(cx)?, 27.0),
        };
        let rows = self.note_panel_rows(cx);
        let width = noshape_ui::roomy_width(noshape_ui::padded_side(394., 396.), 4.);
        // Above the text (and the note's ruler); below it (a table: below the
        // whole table) when there is no room under the toolbar (qa
        // NOTE-PANEL-UNDER-PROPS: ✓ ✕ hidden).
        // (A switch has a row of its own over the flag's fields.)
        let flag_rows = match self.panel {
            Some(Panel::Note { .. }) if noshape_ui::switches() => noshape_ui::switch_row_height() + noshape_ui::md(28.),
            Some(Panel::Note { .. }) => noshape_ui::md(28.),
            _ => px(0.),
        };
        let (apart, below) = (px(noshape_ui::row_gap(0.)), px(noshape_ui::side_room(4.)));
        let panel_h = 28.0 + f64::from(noshape_ui::drawing_bar_more(28.)) + f64::from(noshape_ui::md(30.) * 3. + flag_rows + apart * rows.len().saturating_sub(1) as f32 + noshape_ui::spaced(4.) + below);
        let over = b.text_top.min(b.top) - above - 6.0;
        // (Live hm1228-drw-massnone: above while all of it fits, its top on the window's edge.)
        let (top, bottom) = if over - panel_h < -1.0 { (Some((self.cell_table_bottom().unwrap_or(0.0).max(b.top + b.height) + 6.0) as f32), None) } else { (None, Some((self.page_px()[1] - over) as f32)) };
        // Inside the graphics area: clear of Drawing properties / the right
        // panels and their icon strip (qa NOTE-PANEL-UNDER-PROPS).
        let right = self.size_px()[0] - if self.drawing_props.open || self.right_panel.is_some() { f64::from(crate::drawing_panels::panel_w()) + 35.0 } else { 0.0 };
        let left = (b.left - 3.0).min(right - f64::from(width) - 4.0).max(4.0) as f32;
        let color_dlg = self.render_note_color(px(width), px(right as f32), window, cx);
        Some(
            v_flex()
                .id("dr-note-panel")
                .debug_selector(|| "dr-note-panel".into())
                .absolute()
                .left(px(left))
                .when_some(top, |d, t| d.top(px(t)))
                .when_some(bottom, |d, y| d.bottom(px(y)))
                // Live: 394 px (dom/drawing-note-edit-dialog.txt).
                .w(px(width))
                .bg(noshape_ui::role::form_fill())
                .map(noshape_ui::drawing_card)
                .text_color(noshape_ui::role::text_primary())
                .capture_any_mouse_down(cx.listener(|this, _: &MouseDownEvent, window, cx| this.note_color_press_outside(window, cx)))
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .map(|d| Self::over_sheet(d, cx))
                .on_mouse_up(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(
                    noshape_ui::drawing_header()
                        .child(noshape_ui::drawing_title("Note"))
                        .child(div().id("note-ok").debug_selector(|| "note-ok".into()).map(|d| noshape_ui::drawing_accept(d, false)).cursor_pointer().child(crate::drawing_chrome::ok_check(18.)).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.apply_panel(cx))))
                        .child(div().id("note-cancel").debug_selector(|| "note-cancel".into()).map(noshape_ui::drawing_cancel).cursor_pointer().child(crate::drawing_chrome::cancel_x(cx)).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.discard_inplace(cx)))),
                )
                .child(v_flex().gap(apart).pt(noshape_ui::spaced(4.)).pb(below).px(px(noshape_ui::side_room(4.))).text_size(noshape_ui::text_step(12.)).children(rows))
                .children(color_dlg)
                .into_any_element(),
        )
    }

    pub fn textarea(&mut self, value: &str, rows: usize, window: &mut Window, cx: &mut Context<Self>) -> Entity<TextareaState> {
        let st = cx.new(|cx| TextareaState::new(window, cx).rows(rows).default_value(value.to_string()));
        st.update(cx, |s, cx| s.focus(window, cx));
        // Opened from a click on the canvas: the canvas takes the focus back
        // while that click is handled, so focus the editor again after it.
        let again = st.downgrade();
        window.defer(cx, move |window, cx| {
            if let Some(st) = again.upgrade() {
                st.update(cx, |s, cx| s.focus(window, cx));
            }
        });
        st
    }

    /// A drawing panel field. Onshape's drawing editor uses Wt widgets, not
    /// the Part Studio's fields (live behaviours.md "Input behaviour outside
    /// feature dialogs"): a click puts the caret at the click point (nothing
    /// selected) and Esc never reverts the text (it passes to the panel,
    /// which ignores it or closes, e.g. the Note editor).
    pub fn input(&mut self, value: &str, window: &mut Window, cx: &mut Context<Self>) -> Entity<InputState> {
        let st = cx.new(|cx| InputState::new(window, cx).select_on_focus(false).revert_on_escape(false).default_value(value.to_string()));
        let sub = cx.subscribe_in(&st, window, |this: &mut Self, _, ev: &InputEvent, _, cx| {
            if let InputEvent::PressEnter { .. } = ev {
                this.apply_panel(cx);
            }
        });
        self._subs.push(sub);
        st
    }

    pub fn focus_input(st: &Entity<InputState>, window: &mut Window, cx: &mut Context<Self>) {
        st.update(cx, |s, cx| {
            s.focus(window, cx);
            s.select_all(window, cx);
        });
        // Opened from a menu or a double click: focus again after their own
        // focus handling (else Esc and typing go to the canvas).
        let again = st.downgrade();
        window.defer(cx, move |window, cx| {
            if let Some(st) = again.upgrade() {
                st.update(cx, |s, cx| {
                    s.focus(window, cx);
                    s.select_all(window, cx);
                });
            }
        });
    }

    pub fn open_note_panel(&mut self, edit: Option<u64>, pos: [f64; 2], window: &mut Window, cx: &mut Context<Self>) {
        let note = edit
            .and_then(|id| self.drawing.sheets[self.sheet].annotations.iter().find(|a| a.id == id))
            .and_then(|a| if let AnnotationKind::Note { text, height_mm, style } = &a.kind { Some((text.clone(), *height_mm, style.clone())) } else { None });
        // New notes: Drawing properties › Annotations › Notes text height, else All annotations'.
        let default_h = self.drawing.props.ann_type(noshape_model::drawing::sheet::AnnType::Notes).height.unwrap_or(self.drawing.props.ann_text_height);
        let (text, h, mut style) = note.unwrap_or((String::new(), default_h, Default::default()));
        if edit.is_none()
            && let Some(l) = self.note_leader.take()
        {
            style.leaders.push(l);
        }
        // Properties show as their values (live, qa DWG-PROPERTY-FIELD).
        let content = self.note_content(&text);
        let input = self.textarea(&text, 5, window, cx);
        input.update(cx, |s, cx| s.set_value(content, window, cx));
        // Tab moves the text to the next tab stop of the ruler.
        input.update(cx, |s, cx| s.set_tab_size(gpui_kit::component::input::TabSize { tab_size: 4, hard_tabs: true }, cx));
        let height = self.input(&crate::drawing_note::note_height_text(h, self.drawing.units_mm), window, cx);
        self.panel = Some(Panel::Note { input, edit, pos, height, style, field: None });
        cx.notify();
    }

    /// A title block field's cell opens the Note editor in place, its text
    /// the field's (live qa4 round 5 s11 (4): the cell is a note, editable
    /// while the formats are locked).
    pub fn open_title_field(&mut self, key: String, window: &mut Window, cx: &mut Context<Self>) {
        let Some(b) = self.built.as_ref() else { return };
        let target = noshape_model::drawing::build::PickTarget::TitleField(key.clone());
        let Some(&(pick, r)) = b.title_cells.iter().find(|(p, _)| b.picks.get(*p as usize) == Some(&target)) else { return };
        let shown = b.geometry.texts.iter().find(|t| t.pick == pick);
        let h = shown.map(|t| t.height).unwrap_or(self.drawing.props.ann_text_height);
        // The editor has the field's alignment (live 726: a centred title field shows Center and Middle, as the
        // note it becomes once exploded).
        let style = {
            use noshape_model::drawing::{note::{NoteAlign, NoteVAlign}, sheet::Anchor};
            let anchor = shown.map(|t| t.anchor);
            let align = if matches!(anchor, Some(Anchor::Center | Anchor::TopCenter | Anchor::BottomCenter)) { NoteAlign::Center } else { NoteAlign::Left };
            let valign = match anchor {
                Some(Anchor::Center) => NoteVAlign::Middle,
                Some(Anchor::BottomLeft | Anchor::BottomCenter) => NoteVAlign::Bottom,
                _ => NoteVAlign::Top,
            };
            noshape_model::drawing::note::NoteStyle { align, valign, ..Default::default() }
        };
        let text = self.drawing.sheets[self.sheet].title_field(&key).unwrap_or("").to_string();
        // Its properties as fields (live S18: grey "----" while empty).
        let content = self.note_content(&text);
        let input = self.textarea(&text, 5, window, cx);
        input.update(cx, |s, cx| s.set_value(content, window, cx));
        input.update(cx, |s, cx| s.set_tab_size(gpui_kit::component::input::TabSize { tab_size: 4, hard_tabs: true }, cx));
        let height = self.input(&crate::drawing_note::note_height_text(h, self.drawing.units_mm), window, cx);
        let pos = [r[0] + 1.0, r[3] - 1.0];
        self.panel = Some(Panel::Note { input, edit: None, pos, height, style, field: Some(key) });
        cx.notify();
    }

    /// A title block field's cell (sheet mm) and text height on the built sheet.
    pub(crate) fn title_cell(&self, key: &str) -> Option<([f64; 4], f64)> {
        let b = self.built.as_ref()?;
        let target = noshape_model::drawing::build::PickTarget::TitleField(key.to_string());
        let &(pick, r) = b.title_cells.iter().find(|(p, _)| b.picks.get(*p as usize) == Some(&target))?;
        Some((r, b.geometry.texts.iter().find(|t| t.pick == pick).map(|t| t.height).unwrap_or(self.drawing.props.ann_text_height)))
    }

    /// A title block field made a note of its own, then `then` on it, one
    /// undo step (drawing.md S18: Explode note, Move to, Bring to front …).
    pub fn with_field_note(&mut self, key: &str, description: &str, cx: &mut Context<Self>, then: impl FnOnce(&mut Sheet, u64)) -> Option<u64> {
        let (cell, h) = self.title_cell(key)?;
        let mut id = 0;
        self.edit_sheet(description, cx, |s| {
            id = noshape_scene::drawing_tools::promote_title_field(s, key, cell, h);
            then(s, id);
        });
        Some(id)
    }

    /// Title block field › Copy: a note with the field's text (its property
    /// codes) and height at the cell, on the clipboard like a copied note.
    pub fn copy_title_field(&mut self, key: &str, cx: &mut Context<Self>) {
        let Some(b) = self.built.as_ref() else { return };
        let target = noshape_model::drawing::build::PickTarget::TitleField(key.to_string());
        let Some(&(pick, r)) = b.title_cells.iter().find(|(p, _)| b.picks.get(*p as usize) == Some(&target)) else { return };
        let h = b.geometry.texts.iter().find(|t| t.pick == pick).map(|t| t.height).unwrap_or(self.drawing.props.ann_text_height);
        let text = self.drawing.sheets[self.sheet].title_field(key).unwrap_or("").to_string();
        let mut d = self.drawing.clone();
        let s = &mut d.sheets[self.sheet];
        let id = s.next_annotation_id();
        s.annotations.push(Annotation { id, kind: AnnotationKind::Note { text, height_mm: h, style: Default::default() }, position: [r[0] + 1.0, r[3] - 1.0], ..Default::default() });
        if let Ok(c) = d.copy_selection(self.sheet, &[id], &[], &[], &[]) {
            cx.write_to_clipboard(ClipboardItem::new_string(c.to_json()));
        }
    }

    pub fn open_title_panel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let fields = self.drawing.sheets[self.sheet].title_block.fields.clone();
        let inputs: Vec<(String, Entity<InputState>)> = fields.iter().map(|(k, v)| (k.clone(), self.input(v, window, cx))).collect();
        if let Some((_, first)) = inputs.first() {
            Self::focus_input(first, window, cx);
        }
        self.panel = Some(Panel::TitleBlock { inputs });
        cx.notify();
    }

    pub fn apply_panel(&mut self, cx: &mut Context<Self>) {
        let Some(panel) = self.panel.take() else { return };
        match panel {
            Panel::Note { input, edit, pos, height, style, field } => {
                let text = self.note_text(&input, cx);
                let h = crate::drawing_note::parse_note_height(&height.read(cx).value(), self.drawing.units_mm);
                if let Some(key) = field {
                    self.edit_sheet("Edit title block", cx, |s| noshape_scene::drawing_tools::set_title_field(s, &key, text.trim_end()));
                } else if text.trim().is_empty() {
                    if let Some(id) = edit {
                        self.edit_sheet("Delete note", cx, |s| s.annotations.retain(|a| a.id != id));
                    }
                } else if let Some(id) = edit {
                    self.edit_sheet("Edit note", cx, |s| {
                        if let Some(AnnotationKind::Note { text: t, height_mm, style: st }) = s.annotations.iter_mut().find(|a| a.id == id).map(|a| &mut a.kind) {
                            *t = text;
                            *st = style;
                            if let Some(h) = h {
                                *height_mm = h;
                            }
                        }
                    });
                } else {
                    // New notes take Drawing properties › Notes text height;
                    // a typed height becomes the new Notes default.
                    let sheet = self.sheet;
                    if let Some(mut note) = noshape_scene::drawing_tools::new_note(&mut self.drawing, sheet, text, h, style, pos) {
                        // A note with a leader: its text centred on the click, the leader meeting its side (live2
                        // drw-note-leader-edge-first; a plain note hangs from it).
                        if let AnnotationKind::Note { text, height_mm, style } = &note.kind
                            && !style.leaders.is_empty()
                        {
                            let b = noshape_model::drawing::note::layout(text, *height_mm, style, note.position).bbox;
                            note.position[1] += (b[3] - b[1]).abs() / 2.0;
                        }
                        self.edit_sheet("Note", cx, |s| s.annotations.push(note));
                        // Live (UNDO3): a new note takes two undo steps, the
                        // 1st a client-only text-editing entry.
                        self.doc.update(cx, |d, cx| d.push_client_step(cx));
                    }
                    // The Note tool stays for the next note (live 2063: Esc ends it).
                    if !matches!(self.tool, Tool::Note) {
                        self.tool = Tool::Select;
                    }
                }
            }
            Panel::TitleBlock { inputs } => {
                let values: Vec<(String, String)> = inputs.iter().map(|(k, st)| (k.clone(), st.read(cx).value().to_string())).collect();
                self.edit_sheet("Edit title block", cx, |s| s.title_block.fields = values);
            }
            other => self.apply_extra_panel(other, cx),
        }
        self.update_preview(cx);
        cx.notify();
    }

}

#[cfg(test)]
mod tests {
    use super::parse_scale;

    #[test]
    fn scales() {
        assert_eq!(parse_scale("1:2"), Some(0.5));
        assert_eq!(parse_scale("2:1"), Some(2.0));
        assert_eq!(parse_scale("0.25"), Some(0.25));
        assert_eq!(parse_scale("x"), None);
    }
}
