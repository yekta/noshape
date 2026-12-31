//! Drawing editor: Onshape's Sheet properties panel (empty-sheet menu ›
//! Sheet properties…, sheet row › Properties…): Scale (editable, with a
//! list), Format (the sheet template) with the Select a DWT button, Size,
//! Reference (+ link to the reference tab).

use crate::drawing_view::*;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputEvent, InputState};
use crate::os_ui::OsDropdownExt as _;
use gpui_kit::component::{Sizable as _, h_flex, v_flex};
use gpui_kit::*;
use gpui_kit::prelude::FluentBuilder as _;
use noshape_model::drawing::sheet::format_scale;
use noshape_model::drawing::views::SourceKey;
use noshape_model::drawing::*;

/// Sheet properties panel state: the sheet and its scale field.
pub struct SheetPropsState {
    pub sheet: usize,
    pub scale: Entity<InputState>,
    /// Size › Custom: width and height (drawing units).
    pub width: Entity<InputState>,
    pub height: Entity<InputState>,
    /// Width / height: their last committed texts, the one focused at the
    /// last render, the Enter subscriptions.
    lens: [std::rc::Rc<std::cell::RefCell<String>>; 2],
    focused: Option<usize>,
    _subs: Vec<Subscription>,
}

/// Commit a width / height field (Enter, or leaving it): live's text.
fn commit_len_field(st: &Entity<InputState>, last: &std::cell::RefCell<String>, inches: bool, window: &mut Window, cx: &mut App) {
    let text = commit_sheet_len(&st.read(cx).value(), &last.borrow(), inches);
    *last.borrow_mut() = text.clone();
    if st.read(cx).value() != text {
        st.update(cx, |s, cx| s.set_value(text, window, cx));
    }
}

/// Zone counts of Size › Custom (live 825: 0–20).
const ZONES: [u32; 11] = [0, 2, 4, 6, 8, 10, 12, 14, 16, 18, 20];

/// A sheet length (mm) in the drawing's units ("17 in", "432 mm").
fn sheet_len(mm: f64, inches: bool) -> String {
    let v = if inches { mm / 25.4 } else { mm };
    let t = format!("{v:.3}");
    let t = t.trim_end_matches('0').trim_end_matches('.');
    format!("{t} {}", if inches { "in" } else { "mm" })
}

/// A typed sheet length in mm (a bare number is in the drawing's units).
fn parse_sheet_len(text: &str, inches: bool) -> Option<f64> {
    let t = text.trim();
    let (num, unit) = match t.find(|c: char| c.is_ascii_alphabetic()) {
        Some(i) => (t[..i].trim(), t[i..].trim()),
        None => (t, ""),
    };
    let v = num.parse::<f64>().ok()?;
    let mm = match unit {
        "in" => v * 25.4,
        "mm" => v,
        "cm" => v * 10.0,
        "" if inches => v * 25.4,
        "" => v,
        _ => return None,
    };
    // Help H:sheets: at most 1800 in x 1800 in.
    (mm > 0.0 && mm <= 1800.0 * 25.4).then_some(mm)
}

/// A width / height field's text after a commit (live `XeInput
/// OsUnitLengthLineEdit`): a number gets the drawing's unit ("12" →
/// "12 in", "1+1" → "1 in": the leading number), a number with its own unit
/// stays as typed ("300 mm"), anything else reverts to `last`.
pub fn commit_sheet_len(text: &str, last: &str, inches: bool) -> String {
    let t = text.trim();
    let Some(n) = crate::drawing_wt::leading_number(t) else { return last.to_string() };
    if t.find(|c: char| c.is_ascii_alphabetic()).is_some() && parse_sheet_len(t, inches).is_some() {
        return t.to_string();
    }
    let mm = if inches { n * 25.4 } else { n };
    if parse_sheet_len(&sheet_len(mm, inches), inches).is_none() {
        return last.to_string();
    }
    sheet_len(mm, inches)
}


type Act = std::rc::Rc<dyn Fn(&mut DrawingEditor, &mut Window, &mut Context<DrawingEditor>)>;

impl DrawingEditor {
    /// Sheet properties › Select a DWT: the document's .dwt file tabs (or
    /// Import…); the sheet takes the template's format.
    fn select_dwt(&mut self, si: usize, window: &mut Window, cx: &mut Context<Self>) {
        let ed = cx.entity();
        crate::drawing_hooks::pick_file(self.doc.clone(), "Select a DWT", &[noshape_model::file_tab::FileKind::Template], &["dwt"], window, cx, move |file, _, cx| {
            let result = file.bytes().ok_or_else(|| "The file can't be read".to_string()).and_then(|b| dwt::read_dwt(&b));
            ed.update(cx, |t, cx| match result {
                Ok(templates) => {
                    let name = file.file_name.clone();
                    t.edit("Select a DWT", cx, |d| d.apply_dwt(si, &name, &templates));
                    t.fitted = false;
                }
                Err(e) => {
                    t.status = Some(format!("Select a DWT failed: {e}").into());
                    cx.notify();
                }
            });
        });
    }

    pub fn open_sheet_props(&mut self, sheet: usize, window: &mut Window, cx: &mut Context<Self>) {
        if self.drawing.sheets.get(sheet).is_none() {
            return;
        }
        self.drop_view_props(cx);
        let s = &self.drawing.sheets[sheet];
        self.panel = None;
        let text = noshape_model::drawing::sheet::scale_text(s.scale, s.scale_text.as_deref());
        let (w, h) = s.size.size_mm();
        let inches = !self.drawing.units_mm;
        // Live (Wt widgets): the scale combo puts the caret at the click; the
        // width / height `XeInput`s select all; Esc never reverts the text (it
        // closes the dialog).
        let scale = cx.new(|cx| InputState::new(window, cx).select_on_focus(false).revert_on_escape(false).default_value(text));
        let width = cx.new(|cx| InputState::new(window, cx).revert_on_escape(false).default_value(sheet_len(w, inches)));
        let height = cx.new(|cx| InputState::new(window, cx).revert_on_escape(false).default_value(sheet_len(h, inches)));
        // Opened, the scale is all selected: typed text replaces it (live2 drw-sheet-properties-scale: "1:2").
        if self.view_only(cx) {
            window.focus(&self.focus, cx);
        } else {
            scale.update(cx, |st, cx| {
                st.focus(window, cx);
                st.select_all(window, cx);
            });
        }
        let lens = [&width, &height].map(|f| std::rc::Rc::new(std::cell::RefCell::new(f.read(cx).value().to_string())));
        let commit = |field: &Entity<InputState>, last: std::rc::Rc<std::cell::RefCell<String>>, window: &mut Window, cx: &mut Context<Self>| {
            cx.subscribe_in(field, window, move |_, st, ev: &InputEvent, window, cx| {
                if matches!(ev, InputEvent::PressEnter { .. }) {
                    commit_len_field(st, &last, inches, window, cx);
                }
            })
        };
        let _subs = vec![commit(&width, lens[0].clone(), window, cx), commit(&height, lens[1].clone(), window, cx)];
        self.sheet_props = Some(SheetPropsState { sheet, scale, width, height, lens, focused: None, _subs });
        cx.notify();
    }

    /// A width / height field that lost the focus commits like Enter
    /// (checked at each render: these inputs get no blur event).
    pub fn track_sheet_len_focus(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let inches = !self.drawing.units_mm;
        let Some(st) = self.sheet_props.as_mut() else { return };
        let fields = [st.width.clone(), st.height.clone()];
        let now = fields.iter().position(|f| f.read(cx).focus_handle(cx).is_focused(window));
        let before = std::mem::replace(&mut st.focused, now);
        if let Some(i) = before.filter(|i| Some(*i) != now) {
            let last = st.lens[i].clone();
            commit_len_field(&fields[i], &last, inches, window, cx);
        }
    }

    /// ✓: apply the typed scale and close.
    fn accept_sheet_props(&mut self, cx: &mut Context<Self>) {
        let Some(st) = self.sheet_props.take() else { return };
        // The text as typed is kept: "2:4", "0.5" → "0.5:1" (live request 1645).
        if let Some((s, text)) = noshape_model::drawing::sheet::typed_scale(&st.scale.read(cx).value())
            && self.drawing.sheets.get(st.sheet).is_some_and(|x| (x.scale - s).abs() > 1e-12 || x.scale_text != text)
        {
            let i = st.sheet;
            self.edit("Sheet scale", cx, |d| {
                noshape_model::drawing::views::set_sheet_scale(&mut d.sheets[i], s);
                d.sheets[i].scale_text = text;
            });
        }
        // Size › Custom: the typed width and height.
        let inches = !self.drawing.units_mm;
        if let Some(SheetSize::Custom { width_mm, height_mm }) = self.drawing.sheets.get(st.sheet).map(|x| x.size) {
            let w = parse_sheet_len(&st.width.read(cx).value(), inches).unwrap_or(width_mm);
            let h = parse_sheet_len(&st.height.read(cx).value(), inches).unwrap_or(height_mm);
            if (w - width_mm).abs() > 1e-9 || (h - height_mm).abs() > 1e-9 {
                let i = st.sheet;
                self.edit("Sheet size", cx, |d| d.sheets[i].size = SheetSize::Custom { width_mm: w, height_mm: h });
                self.fitted = false;
            }
        }
        cx.notify();
    }

    /// The source tab of the sheet's first base view (title block properties).
    fn sheet_reference(&self, sheet: &Sheet, cx: &App) -> Option<(noshape_model::document::TabId, String)> {
        sheet.real_views().find_map(|v| match &v.kind {
            ViewKind::Base { source, part, .. } => {
                let tab = self.doc.read(cx).session.doc.tab(*source)?.name.clone();
                let part_name = part.as_ref().and_then(|b| self.sources.get(&SourceKey::studio(*source)).and_then(|s| s.context.bodies.iter().find(|x| &x.id == b).map(|x| x.name.clone())));
                Some((*source, part_name.map(|p| format!("{tab} {p}")).unwrap_or(tab)))
            }
            _ => None,
        })
    }

    pub fn render_sheet_props(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let st = self.sheet_props.as_ref()?;
        let si = st.sheet;
        let sheet = self.drawing.sheets.get(si)?.clone();
        let ed = cx.entity();
        let dropdown = |id: &'static str, current: String, items: Vec<(String, bool, Act)>| {
            let ed = ed.clone();
            // (Found by the shown value, as live's runner names a select: `dropdown: A`, drw-sheet-properties-custom-zones.)
            let shown = current.clone();
            // The reference is a tab's name; the sizes stay English in every language, "Custom" too (live hm1231-drw-look-deja).
            let named = move |label: &str| id == "sp-size" || id == "sp-ref" && label != "Unassigned";
            let button = Button::new(id).debug_selector(move || id.into());
            let button = if named(&current) { button.accessibility_label(current.clone()).child(div().min_w_0().whitespace_nowrap().text_ellipsis().child(crate::ui::user_text(current))) } else { button.label(current) };
            button
                .map(move |b| crate::ui_script::mark(b, move || format!("dropdown:{shown}")))
                .ghost()
                .small()
                .w_full()
                .dropdown_caret(true)
                .border_b_1()
                .border_color(noshape_ui::rule(noshape_ui::role::border_divider()))
                .rounded_none()
                .map(noshape_ui::choice_value)
                .map(noshape_ui::input_box)
                .os_dropdown_menu(SharedString::from(format!("{id}-dd")), true, move |mut menu, _, _| {
                    for (label, checked, f) in &items {
                        let (e, f) = (ed.clone(), f.clone());
                        let item = crate::os_menu::OsMenuItem::new(label.clone());
                        let item = if named(label) { item.user() } else { item };
                        menu = menu.item(item.checked(*checked).on_click(move |_, w, cx| e.update(cx, |this, cx| f(this, w, cx))));
                    }
                    menu
                })
        };
        let row = |label: &'static str, body: AnyElement, extra: Option<AnyElement>| {
            h_flex()
                .h(px(noshape_ui::line_row(28.)))
                .child(div().ml(noshape_ui::text_inset()).w(noshape_ui::text_width(85.)).flex_none().pl(noshape_ui::inset(5.)).text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_primary()).child(label))
                .child(div().flex_1().min_w_0().child(body))
                .child(div().w(noshape_ui::md(26.)).ml(px(noshape_ui::padded_side(2., noshape_ui::t().space.xs))).flex_none().children(extra))
        };
        // Scale: the typed text, plus Onshape's list.
        let scale_items: Vec<(String, bool, Act)> = noshape_model::drawing::sheet::SCALE_LIST
            .iter()
            .map(|&s| {
                let act: Act = std::rc::Rc::new(move |t: &mut DrawingEditor, w: &mut Window, cx: &mut Context<DrawingEditor>| {
                    t.edit("Sheet scale", cx, |d| {
                        noshape_model::drawing::views::set_sheet_scale(&mut d.sheets[si], s);
                        d.sheets[si].scale_text = None;
                    });
                    if let Some(p) = &t.sheet_props {
                        p.scale.update(cx, |i, cx| i.set_value(format_scale(s), w, cx));
                    }
                });
                (format_scale(s), (sheet.scale - s).abs() < 1e-12, act)
            })
            .collect();
        let ed2 = ed.clone();
        let scale_menu = Button::new("sp-scale-list").ghost().small().w(if noshape_ui::floating() { noshape_ui::xs(0.) } else { noshape_ui::length::slot_sm() }).h(noshape_ui::sm(21.)).p_0().dropdown_caret(true).os_dropdown_menu("sp-scale-list-dd", false, move |mut menu, _, _| {
            for (label, checked, f) in &scale_items {
                let (e, f) = (ed2.clone(), f.clone());
                menu = menu.item(crate::os_menu::OsMenuItem::new(label.clone()).checked(*checked).on_click(move |_, w, cx| e.update(cx, |this, cx| f(this, w, cx))));
            }
            menu
        }).when(noshape_ui::floating(), |b| b.mr(px(-noshape_ui::t().space.xxs)));
        let scale_field = h_flex().border_b_1().border_color(noshape_ui::role::accent_fill()).map(noshape_ui::combo_box).map(noshape_ui::line_height).child(div().flex_1().child(Input::new(&st.scale).text_size(noshape_ui::text_step(13.33)).text_color(noshape_ui::ink(noshape_ui::role::text_label())).appearance(false).small())).child(scale_menu).into_any_element();
        // Format: "Custom" (DWTs come from the picker button); a picked DWT
        // lists {the DWT, Custom} and Custom detaches it (live z2, 2084).
        let noop: Act = std::rc::Rc::new(|_: &mut DrawingEditor, _: &mut Window, _: &mut Context<DrawingEditor>| {});
        let (format_label, format_items) = match &sheet.dwt {
            Some(name) => {
                let detach: Act = std::rc::Rc::new(move |t: &mut DrawingEditor, _: &mut Window, cx: &mut Context<DrawingEditor>| t.edit("Format", cx, |d| d.detach_dwt(si)));
                (name.clone(), vec![(name.clone(), true, noop), ("Custom".to_string(), false, detach)])
            }
            None => ("Custom".to_string(), vec![("Custom".to_string(), true, noop)]),
        };
        // The tooltip on a wrapper: ours is what the ui-parity state reads (live2 drw-sheet-properties-custom-zones s4
        // hovers this button).
        let dwt = div().id("sp-dwt-tip").map(|d| crate::ui_script::mark(d, || "button:Select a DWT".into())).tooltip(crate::ui::tooltip("Select a DWT")).child(Button::new("sp-dwt")
            .ghost()
            .small()
            .p_0()
            .border_1()
            .border_color(noshape_ui::role::border_frame())
            .rounded_none()
            .map(noshape_ui::pane_button)
            .map(|b| noshape_ui::field_tool(b, 26.))
            .child(crate::assets::icon(&crate::assets::icon_path("title-block"), 18., cx))
            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| this.select_dwt(si, window, cx))))
            .into_any_element();
        // Size: Onshape lists the standard's sizes (A, A Portrait, B, C, D;
        // A4, A4 Portrait, A3 … A0), then Custom (live 825).
        let ansi = match sheet.size {
            SheetSize::Custom { .. } => !self.drawing.units_mm,
            s => s.is_ansi(),
        };
        let mut sizes: Vec<SheetSize> = SheetSize::standard_list(ansi).to_vec();
        if !matches!(sheet.size, SheetSize::Custom { .. }) && !sizes.contains(&sheet.size) {
            sizes.push(sheet.size);
        }
        let mut size_items: Vec<(String, bool, Act)> = sizes
            .into_iter()
            .map(|s| {
                let act: Act = std::rc::Rc::new(move |t: &mut DrawingEditor, _: &mut Window, cx: &mut Context<DrawingEditor>| {
                    t.edit("Sheet size", cx, |d| d.sheets[si].size = s);
                    t.fitted = false;
                });
                (s.list_name().to_string(), s == sheet.size, act)
            })
            .collect();
        let is_custom = matches!(sheet.size, SheetSize::Custom { .. });
        size_items.push((
            "Custom".into(),
            is_custom,
            std::rc::Rc::new(move |t: &mut DrawingEditor, _: &mut Window, cx: &mut Context<DrawingEditor>| {
                // Custom keeps the current paper size, with the border, and starts with its standard's zones (live).
                t.edit("Sheet size", cx, |d| {
                    let sh = &mut d.sheets[si];
                    if !matches!(sh.size, SheetSize::Custom { .. }) {
                        let (w, h) = sh.size.size_mm();
                        sh.format.zones = Some(noshape_model::drawing::SheetFormat::custom_zones(sh.size));
                        sh.size = SheetSize::Custom { width_mm: w, height_mm: h };
                    }
                });
                t.fitted = false;
            }),
        ));
        let size_label = sheet.size.list_name().to_string();
        // Size › Custom: width × height, Zones (start corner, horizontal and
        // vertical counts) and Include border.
        let custom_rows: Vec<AnyElement> = if is_custom && sheet.dwt.is_none() {
            let format = sheet.format;
            let [nx, ny] = format.zone_counts(sheet.size);
            let zone_items = |vertical: bool| -> Vec<(String, bool, Act)> {
                ZONES
                    .iter()
                    .map(|&n| {
                        let act: Act = std::rc::Rc::new(move |t: &mut DrawingEditor, _: &mut Window, cx: &mut Context<DrawingEditor>| {
                            t.edit("Sheet zones", cx, |d| {
                                let sh = &mut d.sheets[si];
                                let mut z = sh.format.zone_counts(sh.size);
                                z[vertical as usize] = n;
                                sh.format.zones = Some(z);
                            });
                        });
                        (n.to_string(), n == if vertical { ny } else { nx }, act)
                    })
                    .collect()
            };
            let start_items: Vec<(String, bool, Act)> = [(ZoneStart::BottomRight, "Start from bottom right"), (ZoneStart::TopLeft, "Start from top left")]
                .into_iter()
                .map(|(z, l)| {
                    let act: Act = std::rc::Rc::new(move |t: &mut DrawingEditor, _: &mut Window, cx: &mut Context<DrawingEditor>| t.edit("Sheet zones", cx, |d| d.sheets[si].format.start = z));
                    (l.to_string(), format.start == z, act)
                })
                .collect();
            let start_label = if format.start == ZoneStart::TopLeft { "Start from top left" } else { "Start from bottom right" };
            let icon = |name: &str, cx: &App| div().flex_none().child(crate::assets::icon(name, 24., cx));
            let len_field = |input: &Entity<InputState>| div().flex_1().min_w_0().border_b_1().border_color(noshape_ui::role::border_divider()).map(noshape_ui::input_box).child(Input::new(input).text_size(noshape_ui::text_step(13.33)).text_color(noshape_ui::ink(noshape_ui::role::text_label())).appearance(false).small()).into_any_element();
            let border = format.border;
            let mut rows = vec![row("", h_flex().ml(noshape_ui::sign_before(24.)).gap(noshape_ui::between(4.)).child(icon("sheet-width", cx)).child(len_field(&st.width)).child(icon("sheet-height", cx)).child(len_field(&st.height)).into_any_element(), None).into_any_element()];
            // Zones only with the border (live2 drw-sheet-properties-custom-zones s9: Include border off hides them).
            if border {
                rows.push(row("Zones", dropdown("sp-zone-start", start_label.into(), start_items).into_any_element(), None).into_any_element());
                rows.push(row("", h_flex().ml(noshape_ui::sign_before(24.)).gap(noshape_ui::between(4.)).child(icon("zones-horizontal", cx)).child(div().flex_1().child(dropdown("sp-hzones", nx.to_string(), zone_items(false)))).child(icon("zones-vertical", cx)).child(div().flex_1().child(dropdown("sp-vzones", ny.to_string(), zone_items(true)))).into_any_element(), None).into_any_element());
            }
            rows.push(
                div()
                    .pl(noshape_ui::inset(8.))
                    .py(noshape_ui::spaced(6.))
                    .child(crate::drawing_chrome::DrCheckbox::new("sp-border").label("Include border").checked(border).on_click(cx.listener(move |this, on: &bool, _, cx| {
                        let on = *on;
                        this.edit("Sheet border", cx, |d| d.sheets[si].format.border = on);
                    })))
                    .into_any_element(),
            );
            rows
        } else {
            Vec::new()
        };
        // Live 124 / 2184: the sheet's part and "Unassigned" (grey when chosen, or with no view to reference).
        let reference = self.sheet_reference(&sheet, cx).filter(|_| !sheet.reference_unassigned);
        let unassigned = reference.is_none();
        let ref_label = reference.as_ref().map(|r| r.1.clone()).unwrap_or_else(|| "Unassigned".into());
        let set_ref = |unassigned: bool| -> Act {
            std::rc::Rc::new(move |t: &mut DrawingEditor, _: &mut Window, cx: &mut Context<DrawingEditor>| {
                if t.drawing.sheets.get(si).is_some_and(|s| s.reference_unassigned != unassigned) {
                    t.edit("Sheet reference", cx, |d| d.sheets[si].reference_unassigned = unassigned);
                }
            })
        };
        let mut ref_items: Vec<(String, bool, Act)> = self.sheet_reference(&sheet, cx).map(|r| (r.1, !unassigned, set_ref(false))).into_iter().collect();
        ref_items.push(("Unassigned".into(), unassigned, set_ref(true)));
        let link = Some(match reference {
            None => div()
                .size(noshape_ui::md(26.))
                .flex()
                .items_center()
                .justify_center()
                .bg(noshape_ui::role::surface_group())
                .rounded(noshape_ui::field_corner(0.))
                .map(noshape_ui::pane_button)
                .opacity(noshape_ui::faded(0.5))
                .child(crate::assets::icon(&crate::assets::icon_path("link"), 16., cx))
                .into_any_element(),
            Some((tab, _)) => Button::new("sp-ref-link")
                .ghost()
                .small()
                .p_0()
                .map(noshape_ui::pane_button)
                .map(|b| noshape_ui::field_tool(b, 26.))
                .child(crate::assets::icon(&crate::assets::icon_path("link"), 16., cx))
                .tooltip("Switch to reference")
                .on_click(move |_, w, cx| crate::actions::request_activate_tab(tab, w, cx))
                .into_any_element(),
        });
        crate::ui_script::note_dialog(|| {
            // (The selects' options are read by recorders before 2026-11-17.3 only; later ones read their values.)
            let mut text = crate::drawing_panels::PanelText::default();
            text.text("Sheet properties");
            if sheet.imported.as_ref().is_some_and(|m| m.model) {
                text.texts(["Size", "Letter (8.50 x 11.00 Inches)"]);
                return crate::drawing_panels::panel_text(serde_json::json!({ "kind": "drawing-panel", "title": "Sheet properties" }), text.0);
            }
            let on = |items: &[(String, bool, Act)]| items.iter().find(|i| i.1).map(|i| i.0.clone()).unwrap_or_default();
            let select = |label: &str, value: String| serde_json::json!({ "label": label, "kind": "select", "value": value });
            let mut fields = vec![select("Format", format_label.clone())];
            text.texts(["Scale", "Format"]).options(format_items.iter().map(|i| i.0.clone()));
            if sheet.dwt.is_none() {
                text.text("Size").options(size_items.iter().map(|i| i.0.clone()));
                fields.push(select("Size", on(&size_items)));
            }
            // Size › Custom: the zones (with the border only) and Include border (live2 drw-sheet-properties-custom-zones).
            if is_custom && sheet.dwt.is_none() {
                let f = sheet.format;
                let [nx, ny] = f.zone_counts(sheet.size);
                if f.border {
                    let start = if f.start == ZoneStart::TopLeft { "Start from top left" } else { "Start from bottom right" };
                    text.text("Zones").options(["Start from bottom right", "Start from top left"]).options(ZONES.iter().map(|n| n.to_string())).options(ZONES.iter().map(|n| n.to_string()));
                    fields.extend([select("Zones", start.into()), select("Horizontal zones", nx.to_string()), select("Vertical zones", ny.to_string())]);
                }
                text.text("Include border");
                fields.push(serde_json::json!({ "label": "Include border", "kind": "checkbox", "value": f.border }));
            }
            text.text("Reference").options(ref_items.iter().map(|i| i.0.clone()));
            fields.push(select("Reference", on(&ref_items)));
            crate::drawing_panels::panel_text(serde_json::json!({ "kind": "drawing-panel", "title": "Sheet properties", "fields": fields }), text.0)
        });
        Some(
            v_flex()
                .id("dr-sheet-props")
                // One Esc closes it, also from its focused Scale field (live, request 1596).
                .capture_key_down(cx.listener(|this, e: &KeyDownEvent, _, cx| {
                    if e.keystroke.key == "escape" {
                        cx.stop_propagation();
                        this.sheet_props = None;
                        cx.notify();
                    }
                }))
                .absolute()
                .top(px(DIALOG_TOP))
                .left(px(self.dialog_left()))
                .bg(noshape_ui::role::form_fill())
                .map(|d| noshape_ui::drawing_room(d, 299., 3.))
                .map(noshape_ui::drawing_card)
                .text_color(noshape_ui::role::text_primary())
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_mouse_move(cx.listener(Self::pointer_off_sheet))
                .on_mouse_up(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(
                    noshape_ui::padded_header(noshape_ui::drawing_header(), 3.)
                        .child(noshape_ui::drawing_title("Sheet properties"))
                        .child(
                            div()
                                .id("sp-ok")
                                .map(|d| noshape_ui::drawing_accept(d, false))
                                .cursor_pointer()
                                .child(crate::drawing_chrome::ok_check(18.))
                                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.accept_sheet_props(cx))),
                        )
                        .child(
                            div()
                                .id("sp-cancel")
                                .map(noshape_ui::drawing_cancel).cursor_pointer()
                                .child(crate::drawing_chrome::cancel_x(cx))
                                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                    this.sheet_props = None;
                                    cx.notify();
                                })),
                        ),
                )
                // An imported model space (live drawing/970): only its Size,
                // "Letter (8.50 x 11.00 Inches)", greyed and read-only.
                .when(sheet.imported.as_ref().is_some_and(|m| m.model), |d| {
                    d.child(v_flex().p(noshape_ui::spaced(3.)).child(row("Size", div().opacity(noshape_ui::muted(0.5)).px(noshape_ui::spaced(8.)).text_size(noshape_ui::text_step(13.33)).text_color(noshape_ui::role::text_label()).child("Letter (8.50 x 11.00 Inches)").into_any_element(), None)))
                })
                .when(!sheet.imported.as_ref().is_some_and(|m| m.model), |d| {
                    let fields = v_flex()
                        .p(noshape_ui::spaced(3.))
                        .child(row(crate::i18n::word("drawing", "Scale"), scale_field, None))
                        // (Live2 drw-sheet-properties-custom-zones s4: the Format list's tooltip.)
                        .child(row("Format", div().id("sp-format-tip").tooltip(crate::ui::tooltip("Select a DWT")).child(dropdown("sp-format", format_label, format_items)).into_any_element(), Some(dwt)))
                        // A DWT fixes the size (live z2 (1)): no Size row.
                        .when(sheet.dwt.is_none(), |d| d.child(row("Size", dropdown("sp-size", size_label, size_items).into_any_element(), None)))
                        .children(custom_rows)
                        .child(row("Reference", div().when(unassigned, |d| d.text_color(noshape_ui::role::border_control())).child(dropdown("sp-ref", ref_label, ref_items)).into_any_element(), link));
                    d.child(self.view_only_fields(fields, cx))
                })
                .into_any_element(),
        )
    }
}
