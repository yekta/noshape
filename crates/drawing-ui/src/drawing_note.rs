//! Drawing editor: Onshape's floating Note panel (live drawing/225,
//! dom/drawing-note-edit-dialog.txt, 394 px wide): Font and Text height
//! (becomes the new Notes default); Bold, Italic, Underline, Strikethrough,
//! Color, then the Line spacing (1.0–3.0, space before / after paragraphs),
//! Horizontal alignment (disabled with leaders), List, Vertical alignment
//! (disabled with leaders) and Note order popups; Insert symbol, Insert
//! drawing property, Insert sheet reference property, Text format and Date
//! time format (enabled with the caret in a property); Flag notes with the
//! border shape and size.

use crate::drawing_view::*;
use crate::os_ui::OsDropdownExt as _;
use gpui_kit::component::input::{Input, TextareaState};
use gpui_kit::component::{Sizable as _, h_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use noshape_model::drawing::format::{DATE_FORMATS, DRAWING_FIELDS, SHEET_REF_FIELDS, TEXT_FORMATS, is_date_field, is_field};
use noshape_model::drawing::note::{FlagShape, NoteAlign, NoteList, NoteStyle, NoteVAlign};
use noshape_model::drawing::sheet::{DRAWING_DEFAULT_FONT, FONT_FAMILIES, TextFont};

type Set = std::rc::Rc<dyn Fn(&mut NoteStyle)>;

/// A popup entry: label, icon, checked, action (None: a separator).
type Entry = Option<(String, Option<&'static str>, bool, Set)>;

const SPACINGS: [f64; 5] = [1.0, 1.5, 2.0, 2.5, 3.0];
/// A flag's size, and the text's height over it, in the new look.
const FLAG_SIZE_WIDE: f32 = 130.;

/// Note symbols (live: Insert symbol, one column, in this order).
pub const SYMBOLS: [&str; 15] = ["°", "Ø", "℄", "⌵", "↧", "⌴", "□", "⌒", "⌓", "±", "Ⓤ", "Ⓘ", "✟", "✝", "▷"];

/// The `{key|format}` property token ending right at byte offset `at` (live:
/// Text format / Date time format apply just after an inserted property).
fn field_at(text: &str, at: usize) -> Option<(std::ops::Range<usize>, String)> {
    let at = at.min(text.len());
    let before = text[..at].strip_suffix('}')?;
    let open = before.rfind('{')?;
    let inner = &before[open + 1..];
    let key = inner.split('|').next().unwrap_or("").to_string();
    is_field(&key).then_some((open..at, key))
}

/// The Note panel's Text height: four decimals in the drawing's units, no
/// unit (live: "3.5000" in a mm drawing, "0.1200" in an inch one).
pub fn note_height_text(mm: f64, units_mm: bool) -> String {
    format!("{:.4}", if units_mm { mm } else { mm / 25.4 })
}

/// A typed Text height (drawing units, or with an explicit mm / in) in mm.
pub fn parse_note_height(s: &str, units_mm: bool) -> Option<f64> {
    let t = s.trim();
    let (num, mm_per) = if let Some(n) = t.strip_suffix("mm") {
        (n, 1.0)
    } else if let Some(n) = t.strip_suffix("in").or_else(|| t.strip_suffix('"')) {
        (n, 25.4)
    } else {
        (t, if units_mm { 1.0 } else { 25.4 })
    };
    num.trim().parse::<f64>().ok().map(|v| v * mm_per).filter(|v| *v > 0.1)
}

/// A Cell panel's typed Text height in mm: its leading number in drawing units, the rest ignored (live
/// cell217-height-expr: "0.1+0.1" is 0.1; cell217-height-mm: "3 mm" is 3 in an inch drawing).
pub fn parse_cell_height(s: &str, units_mm: bool) -> Option<f64> {
    let t = s.trim_start();
    let sign = usize::from(t.starts_with(['+', '-']));
    let mut dot = false;
    let len = sign + t[sign..].chars().take_while(|c| c.is_ascii_digit() || (*c == '.' && !std::mem::replace(&mut dot, true))).count();
    let v = t[..len].parse::<f64>().ok()?;
    Some(v * if units_mm { 1.0 } else { 25.4 }).filter(|v| *v > 0.1)
}

/// The `{key|format}` property codes of `text`: their byte ranges.
pub fn field_codes(text: &str) -> Vec<std::ops::Range<usize>> {
    let mut out = Vec::new();
    let mut at = 0;
    while let Some(i) = text[at..].find('{').map(|i| at + i) {
        match text[i..].find('}').map(|j| i..i + j + 1).filter(|r| is_field(text[r.start + 1..r.end - 1].split('|').next().unwrap_or("").trim())) {
            Some(r) => {
                at = r.end;
                out.push(r);
            }
            None => at = i + 1,
        }
    }
    out
}

/// Index of the list item (non-empty paragraph) holding byte offset `at`.
fn item_at(text: &str, at: usize) -> Option<usize> {
    let para = text[..at.min(text.len())].matches('\n').count();
    let lines: Vec<&str> = text.split('\n').collect();
    lines.get(para).filter(|l| !l.trim().is_empty())?;
    Some(lines[..para].iter().filter(|l| !l.trim().is_empty()).count())
}

impl DrawingEditor {
    /// A property token's value as the sheet shows it (its text format applied).
    fn field_shown(&self, token: &str) -> String {
        let lookup = |k: &str| noshape_model::drawing::build::field_value(&self.drawing, self.sheet, &self.info, &self.sources, k);
        noshape_model::drawing::format::expand_fields(token, &lookup)
    }

    /// A property field as an atomic token of a note editor: its text the
    /// `{key|format}` code (what the note keeps), its label the value the
    /// sheet shows, "----" while empty (live drw2 10-21 h: a light-grey
    /// highlighted run, live-updating; S18, A23).
    pub fn field_token(&self, code: &str) -> gpui_kit::component::input::InlineToken {
        let v = self.field_shown(code);
        let label = if v.trim().is_empty() { "----".to_string() } else { v.replace('\n', " ") };
        gpui_kit::component::input::InlineToken::new(code.to_string(), code.to_string()).with_label(label)
    }

    /// A note's text for its editor: each property code as a field token.
    pub fn note_content(&self, text: &str) -> gpui_kit::component::input::InputContent {
        let mut c = gpui_kit::component::input::InputContent::new(text.to_string());
        for r in field_codes(text) {
            let t = self.field_token(&text[r.clone()]);
            if let Ok(next) = c.clone().with_token(r, t) {
                c = next;
            }
        }
        c
    }

    /// Note editor `input`'s text (its fields are their codes).
    pub fn note_text(&self, input: &Entity<TextareaState>, cx: &App) -> String {
        input.read(cx).value().to_string()
    }

    /// Insert drawing / sheet reference property: one field at the caret.
    fn insert_note_field(&mut self, input: &Entity<TextareaState>, token: &str, window: &mut Window, cx: &mut Context<Self>) {
        let t = self.field_token(token);
        input.update(cx, |s, cx| {
            if s.replace_with_token(t, window, cx).is_err() {
                s.insert(token.to_string(), window, cx);
            }
        });
        cx.notify();
    }

    /// The field at the caret of note editor `input` (just after it or in
    /// it): its range and key.
    fn note_field_at(&self, input: &Entity<TextareaState>, at: usize, cx: &App) -> Option<(std::ops::Range<usize>, String)> {
        let st = input.read(cx);
        let span = st.tokens().iter().find(|t| t.range().start < at && at <= t.range().end)?;
        let code = span.token().text().to_string();
        Some((span.range(), code[1..code.len() - 1].split('|').next().unwrap_or("").trim().to_string()))
    }

    /// Text format / Date time format of the field at `range`: its new code.
    fn reformat_note_field(&mut self, input: &Entity<TextareaState>, range: std::ops::Range<usize>, token: String, window: &mut Window, cx: &mut Context<Self>) {
        let t = self.field_token(&token);
        input.update(cx, |s, cx| {
            let _ = s.replace_range_with_token(range, t, window, cx);
        });
        cx.notify();
    }

    /// Change the open note editor's style.
    fn note_style(&mut self, f: &dyn Fn(&mut NoteStyle), cx: &mut Context<Self>) {
        match &mut self.panel {
            Some(Panel::Note { style, .. }) => f(style),
            Some(Panel::Cell { note: Some(n), .. }) => f(&mut n.style),
            _ => {}
        }
        cx.notify();
    }

    /// The Note panel's rows (live 225; for a general table cell live 743–750:
    /// no Note order and no Flag notes, Line spacing and List disabled).
    pub fn note_panel_rows(&mut self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let (input, height, st, cell) = match &self.panel {
            Some(Panel::Note { input, height, style, .. }) => (input.clone(), height.clone(), style.clone(), false),
            Some(Panel::Cell { input, note: Some(n), .. }) => (input.clone(), n.height.clone(), n.style.clone(), true),
            _ => return Vec::new(),
        };
        let ed = cx.entity();
        let text = input.read(cx).value().to_string();
        let cursor = input.read(cx).cursor();
        let menu = |items: Vec<Entry>| {
            let ed = ed.clone();
            move |mut m: crate::os_menu::OsMenu, _: &mut Window, _: &mut Context<crate::os_menu::OsMenu>| {
                for it in &items {
                    let Some((l, icon, on, f)) = it else {
                        m = m.separator();
                        continue;
                    };
                    let (e, f) = (ed.clone(), f.clone());
                    let mut item = crate::os_menu::OsMenuItem::new(l.clone()).checked(*on).on_click(move |_, _, cx| e.update(cx, |t, cx| t.note_style(&*f, cx)));
                    if let Some(i) = icon {
                        item = item.icon_name(i);
                    }
                    m = m.item(item);
                }
                m
            }
        };
        // 30 × 30 toolbar buttons (28 px image, 4 px padding).
        let button = |id: &'static str, icon: &'static str, tip: &'static str, on: bool, can: bool, cx: &App| {
            div()
                .id(id)
                .size(noshape_ui::md(30.))
                .p(noshape_ui::spaced(1.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(noshape_ui::t().radius.small))
                .opacity(noshape_ui::whole(0.95))
                .cursor_pointer()
                // Live 1140: pressed = #cfdbe5 with a 1 px #9aa5af border.
                .border_1()
                .border_color(if on { Hsla::from(noshape_ui::role::border_switched()) } else { gpui_kit::transparent_black() })
                .when(on, |d| d.bg(noshape_ui::switched(noshape_ui::role::surface_switched())))
                .map(|d| noshape_ui::page_toggle(d, on))
                .when(!on && noshape_ui::answers(can), |d| d.hover(|d| d.bg(noshape_ui::role::row_hover())))
                .tooltip(crate::ui::tooltip(tip))
                .child(crate::assets::icon(icon, 20., cx))
        };
        // 45 × 30 popup buttons: the icon and a 8 × 4 caret.
        let popup = |id: &'static str, icon: &'static str, tip: &'static str, enabled: bool, cx: &App| {
            crate::ui_script::mark(div().id(id).debug_selector(move || id.to_string()), move || format!("button:{tip}"))
                .w(noshape_ui::text_width(noshape_ui::padded_side(45., 42.)))
                .h(noshape_ui::md(30.))
                .p(noshape_ui::spaced(1.))
                .flex()
                .items_center()
                .rounded(px(noshape_ui::t().radius.small))
                .map(noshape_ui::button_scale)
                .opacity(if enabled { noshape_ui::whole(0.95) } else { noshape_ui::faded(0.3) })
                .when(enabled, |d| d.cursor_pointer().hover(|d| d.bg(noshape_ui::role::row_hover())))
                .tooltip(crate::ui::tooltip(tip))
                .child(div().size(noshape_ui::sm(28.)).flex().items_center().justify_center().child(crate::assets::icon(icon, 20., cx)))
                .child(crate::ui::menu_arrow("drawing-tool-caret", 12., noshape_ui::role::drawing_field_ink()))
        };
        // Popup buttons open a menu under them; the Font / Flag selects open a
        // list as wide as the box (`select`).
        let with_menu = |b: Stateful<Div>, id: &'static str, enabled: bool, select: bool, items: Vec<Entry>| -> AnyElement {
            if enabled { b.os_dropdown_menu(SharedString::from(format!("{id}-dd")), select, menu(items)).into_any_element() } else { b.into_any_element() }
        };
        let entry = |l: &str, icon: Option<&'static str>, on: bool, f: Set| -> Entry { Some((l.to_string(), icon, on, f)) };
        let free = st.leaders.is_empty();
        let (bold, italic) = st.font.as_ref().map(|f| (f.bold, f.italic)).unwrap_or((false, false));
        // Live (asb 10-24): SHX fonts disable Bold and Italic.
        let shx = st.font.as_ref().is_some_and(|f| noshape_model::drawing::sheet::is_shx(&f.family));
        fn font_mut(s: &mut NoteStyle) -> &mut TextFont {
            s.font.get_or_insert_with(|| TextFont { family: DRAWING_DEFAULT_FONT.into(), bold: false, italic: false })
        }

        // Row 1: Font (238 × 24) and Text height (75 × 24).
        let font_label = match &st.font {
            Some(f) if f.family != DRAWING_DEFAULT_FONT => f.family.clone(),
            _ => "Noto Sans ( Note )".to_string(),
        };
        // Live's list (2063): the families in order, the note style's own "Noto Sans ( Note )" in its place.
        let mut fonts: Vec<Entry> = Vec::new();
        for fam in FONT_FAMILIES.iter().copied() {
            if fam == DRAWING_DEFAULT_FONT {
                fonts.push(entry("Noto Sans ( Note )", None, st.font.as_ref().is_none_or(|f| f.family == DRAWING_DEFAULT_FONT), std::rc::Rc::new(|s: &mut NoteStyle| match &mut s.font {
                    Some(f) if f.bold || f.italic => f.family = DRAWING_DEFAULT_FONT.into(),
                    _ => s.font = None,
                })));
                continue;
            }
            fonts.push(entry(fam, None, st.font.as_ref().is_some_and(|f| f.family == fam), std::rc::Rc::new(move |s: &mut NoteStyle| {
                let (b, i) = s.font.as_ref().map(|f| (f.bold, f.italic)).filter(|_| !noshape_model::drawing::sheet::is_shx(fam)).unwrap_or((false, false));
                s.font = Some(TextFont { family: fam.into(), bold: b, italic: i });
            })));
        }
        let font_names: Vec<String> = fonts.iter().flatten().map(|e| e.0.clone()).collect();
        let font_value = font_label.clone();
        let field = |w: f32| div().w(px(w)).h(noshape_ui::md(24.)).bg(crate::drawing_view::panel_ground()).border_1().border_color(noshape_ui::role::border_frame()).rounded(px(noshape_ui::t().radius.small)).map(noshape_ui::input_box);
        // The height is shown whole, as wide as the flag's size; the font takes the rest.
        let height_wide = noshape_ui::padded_side(75., FLAG_SIZE_WIDE);
        // (Found by its value, as live's select: live2 drw-note-panel-dropdowns.)
        let font_box = crate::ui_script::mark(field(238.).when(noshape_ui::floating(), |d| d.w_full()), { let v = font_label.clone(); move || format!("dropdown:{v}") })
            .id("note-font")
            .debug_selector(|| "note-font".into())
            .pl(noshape_ui::field_side(6.))
            .pr(noshape_ui::spaced(6.))
            .flex()
            .items_center()
            .cursor_pointer()
            .text_size(noshape_ui::text_step(13.33))
            .text_color(noshape_ui::ink(noshape_ui::role::text_label()))
            .tooltip(crate::ui::tooltip("Font"))
            .child(div().flex_1().overflow_hidden().whitespace_nowrap().child(font_label))
            .child(crate::ui::menu_arrow("ui-select-caret", 8., noshape_ui::role::text_mark()));
        let row1 = h_flex().joined()
            .h(noshape_ui::md(30.))
            .map(|row| if noshape_ui::floating() { row.gap(px(noshape_ui::t().space.sm)) } else { row.ml(noshape_ui::spaced(-1.)).gap(noshape_ui::between(1.)) })
            .child(div().when(noshape_ui::floating(), |d| d.flex_1()).child(with_menu(font_box, "note-font", true, true, fonts)))
            .child(field(height_wide).debug_selector(|| "note-height".into()).flex_none().flex().items_center().pr(noshape_ui::spaced(6.)).child(div().flex_1().child(Input::new(&height).appearance(false).text_size(noshape_ui::text_step(13.33)).text_color(noshape_ui::ink(noshape_ui::role::text_label())).xsmall().px(noshape_ui::typed_side(4.)).pr(noshape_ui::typed_end(4.)))).child(crate::ui::menu_arrow("ui-select-caret", 8., noshape_ui::role::text_mark())));

        // Row 2: B I U S, Color, Line spacing, Horizontal alignment, List,
        // Vertical alignment, Note order.
        let toggle = |id: &'static str, icon: &'static str, tip: &'static str, on: bool, f: fn(&mut NoteStyle), cx: &mut Context<Self>| crate::ui_script::mark(button(id, icon, tip, on, true, cx), move || format!("toggle:{tip}")).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.note_style(&f, cx)));
        let swatch = match st.color {
            Some(c) => crate::drawing_color::rgb_hex(c),
            None => 0,
        };
        let color = div().id("note-color");
        let color = if noshape_ui::floating() {
            // A button as its neighbours: the colour is as large as their icons.
            let shown = noshape_ui::page_swatch(div().size(px(noshape_ui::t().size.md.icon)), swatch);
            color.size(noshape_ui::md(30.)).flex().items_center().justify_center().map(|d| noshape_ui::page_toggle(d, false)).hover(|d| d.bg(noshape_ui::role::row_hover())).child(shown)
        } else {
            color.size(noshape_ui::item_height(23.)).mx(noshape_ui::spaced(1.)).bg(gpui_kit::rgb_static(swatch))
        };
        let color = crate::ui_script::mark(color.cursor_pointer().tooltip(crate::ui::tooltip("Color")), || "button:Color".into());
        let mut spacing: Vec<Entry> = SPACINGS.iter().map(|&v| entry(&format!("{v:.1}"), None, (st.line_spacing - v).abs() < 1e-9, std::rc::Rc::new(move |s: &mut NoteStyle| s.line_spacing = v))).collect();
        spacing.push(None);
        spacing.push(entry(if st.space_before { "Remove space before paragraph" } else { "Add space before paragraph" }, None, false, std::rc::Rc::new(|s: &mut NoteStyle| s.space_before = !s.space_before)));
        spacing.push(entry(if st.space_after { "Remove space after paragraph" } else { "Add space after paragraph" }, None, false, std::rc::Rc::new(|s: &mut NoteStyle| s.space_after = !s.space_after)));
        let aligns = [(NoteAlign::Left, "Left", "note-align-left"), (NoteAlign::Center, "Center", "note-align-center"), (NoteAlign::Right, "Right", "note-align-right"), (NoteAlign::Justified, "Justify", "note-align-justify")];
        let aligns = &aligns[..if cell { 3 } else { 4 }];
        let align_icon = aligns.iter().find(|a| a.0 == st.align).map(|a| a.2).unwrap_or("note-align-left");
        let align: Vec<Entry> = aligns.iter().map(|&(a, l, _)| entry(l, None, st.align == a, std::rc::Rc::new(move |s: &mut NoteStyle| s.align = a))).collect();
        // Live (ui/icons2-note-panel, -list-numbers-*): the List button keeps the
        // bulleted list icon whichever list is picked.
        let list_icon = |_: NoteList| "note-list-bullets";
        // Live: Numbers, Bullets, Uppercase / Lowercase letters (no "None");
        // picking the current one again ends the list. The alignment, list and
        // order menus are text only, with a check on the current option
        // (ui/icons2-note-menu-*).
        let lists: Vec<Entry> = NoteList::ALL.iter().skip(1).map(|&l| entry(l.name(), None, st.list == l, std::rc::Rc::new(move |s: &mut NoteStyle| s.list = if s.list == l { NoteList::None } else { l }))).collect();
        let valigns = [(NoteVAlign::Top, "Top", "note-valign-top"), (NoteVAlign::Middle, "Middle", "note-valign-middle"), (NoteVAlign::Bottom, "Bottom", "note-valign-bottom")];
        let valign_icon = if free { valigns.iter().find(|v| v.0 == st.valign).map(|v| v.2).unwrap_or("note-valign-top") } else { "note-valign-middle" };
        let valign: Vec<Entry> = valigns.iter().map(|&(v, l, _)| entry(l, None, st.valign == v, std::rc::Rc::new(move |s: &mut NoteStyle| s.valign = v))).collect();
        let order: Vec<Entry> = vec![
            entry("Bottom to top", None, st.bottom_to_top, std::rc::Rc::new(|s: &mut NoteStyle| s.bottom_to_top = true)),
            entry("Top to bottom", None, !st.bottom_to_top, std::rc::Rc::new(|s: &mut NoteStyle| s.bottom_to_top = false)),
        ];
        let row2 = h_flex().joined()
            .h(noshape_ui::md(30.))
            .pl(noshape_ui::spaced(1.))
            .gap(noshape_ui::between(2.))
            .child(if shx {
                button("note-b", "note-bold", "Bold", false, false, cx).opacity(noshape_ui::faded(0.4))
            } else {
                toggle("note-b", "note-bold", "Bold", bold, |s| {
                    let f = font_mut(s);
                    f.bold = !f.bold;
                }, cx)
            })
            .child(if shx {
                button("note-i", "note-italic", "Italic", false, false, cx).opacity(noshape_ui::faded(0.4))
            } else {
                toggle("note-i", "note-italic", "Italic", italic, |s| {
                    let f = font_mut(s);
                    f.italic = !f.italic;
                }, cx)
            })
            .child(toggle("note-u", "note-underline", "Underline", st.underline, |s| s.underline = !s.underline, cx))
            .child(toggle("note-s", "note-strike", "Strikethrough", st.strikethrough, |s| s.strikethrough = !s.strikethrough, cx))
            // Live 1137: opens the "Note color" panel under it.
            .child(color.on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.open_note_color(window, cx))))
            .child(with_menu(popup("note-spacing", "note-line-spacing", "Line spacing", !cell, cx), "note-spacing", !cell, false, spacing))
            .child(with_menu(popup("note-align", align_icon, "Horizontal alignment", free, cx), "note-align", free, false, align))
            .child(with_menu(popup("note-list", list_icon(st.list), "List", !cell, cx), "note-list", !cell, false, lists))
            .child(with_menu(popup("note-valign", valign_icon, "Vertical alignment", free, cx), "note-valign", free, false, valign))
            .when(!cell, |r| r.child(with_menu(popup("note-order", if st.bottom_to_top { "note-order-up" } else { "note-order-down" }, "Note order", true, cx), "note-order", true, false, order)));

        // Row 3: Insert symbol, Insert drawing property, Insert sheet
        // reference property, Text format, Date time format.
        let insert_menu = |items: Vec<(String, String)>, fields: bool| {
            let (inp, ed) = (input.clone(), ed.clone());
            move |mut m: crate::os_menu::OsMenu, _: &mut Window, _: &mut Context<crate::os_menu::OsMenu>| {
                // Live's note popups (dom drawing-note-popups, nt-pop-drawprop): a property list 206 px wide, 26 px
                // rows 5 px in, at most 341 px tall then scrolled, 1 px under its button; the symbols 47 px, 21 px rows.
                m = if fields { m.min_width(206.).row_height(26.).text_inset(5.).max_height(341., 1.) } else { m.min_width(47.).row_height(21.).text_inset(5.) };
                for (label, token) in &items {
                    let (inp, ed, token) = (inp.clone(), ed.clone(), token.clone());
                    m = m.item(crate::os_menu::OsMenuItem::new(label.clone()).on_click(move |_, w, cx| {
                        if fields {
                            ed.update(cx, |this, cx| this.insert_note_field(&inp, &token, w, cx));
                        } else {
                            inp.update(cx, |s, cx| s.insert(token.clone(), w, cx));
                        }
                    }));
                }
                m
            }
        };
        let symbols: Vec<(String, String)> = SYMBOLS.iter().map(|s| (s.to_string(), s.to_string())).collect();
        // Live (behaviours request 1577): an inserted property's Text format
        // is All uppercase at first; a date keeps its date format.
        let token = |key: &str| if is_date_field(key) { format!("{{{key}}}") } else { format!("{{{key}|upper}}") };
        // Then the active custom properties, by name (live: "then active
        // custom properties in alphabetical order", drawing.md A15).
        use noshape_ops::custom_properties::{CustomTarget, active_for};
        let custom = |t: CustomTarget, prefix: &str| active_for(t).into_iter().map(|p| (p.name.clone(), token(&format!("{prefix}{}", p.name)))).collect::<Vec<_>>();
        let mut drawing_props: Vec<(String, String)> = DRAWING_FIELDS.iter().map(|(k, n)| (n.to_string(), token(k))).collect();
        drawing_props.extend(custom(CustomTarget::Drawing, noshape_model::drawing::format::DRAWING_CUSTOM));
        let mut sheet_props: Vec<(String, String)> = SHEET_REF_FIELDS.iter().map(|(k, n)| (n.to_string(), token(k))).collect();
        sheet_props.extend(custom(CustomTarget::Part, noshape_model::drawing::format::PART_CUSTOM));
        let symbol_btn = crate::ui_script::mark(div(), || "button:Insert symbol".into())
            .id("note-symbol")
            .debug_selector(|| "note-symbol".into())
            .w(noshape_ui::text_width(noshape_ui::padded_side(45., 42.)))
            .h(noshape_ui::md(30.))
            .p(noshape_ui::spaced(1.))
            .flex()
            .items_center()
            .rounded(px(noshape_ui::t().radius.small))
            .map(noshape_ui::button_scale)
            .opacity(noshape_ui::whole(0.95))
            .cursor_pointer()
            .hover(|d| d.bg(noshape_ui::role::row_hover()))
            .tooltip(crate::ui::tooltip("Insert symbol"))
            .child(div().size(noshape_ui::sm(28.)).flex().items_center().justify_center().text_size(noshape_ui::text_step(17.)).text_color(noshape_ui::role::text_primary()).child("Ø"))
            .child(crate::ui::menu_arrow("drawing-tool-caret", 12., noshape_ui::role::drawing_field_ink()));
        // Text format / Date time format: for the property at the caret (a
        // field shown as its value, or a typed token).
        let shown_at = self.note_field_at(&input, cursor, cx);
        let at = if shown_at.is_some() { None } else { field_at(&text, cursor) };
        let key_at = shown_at.as_ref().map(|f| f.1.clone()).or_else(|| at.as_ref().map(|a| a.1.clone()));
        let is_date = key_at.as_ref().is_some_and(|k| is_date_field(k));
        let reformat = |fmts: Vec<(String, String)>| {
            let (inp, range, key, ed, field) = (input.clone(), at.as_ref().map(|a| a.0.clone()), key_at.clone().unwrap_or_default(), ed.clone(), shown_at.as_ref().map(|f| f.0.clone()));
            move |mut m: crate::os_menu::OsMenu, _: &mut Window, _: &mut Context<crate::os_menu::OsMenu>| {
                for (label, fmt) in &fmts {
                    let (inp, range, tok, ed, field) = (inp.clone(), range.clone(), if fmt.is_empty() { format!("{{{key}}}") } else { format!("{{{key}|{fmt}}}") }, ed.clone(), field.clone());
                    m = m.item(crate::os_menu::OsMenuItem::new(label.clone()).on_click(move |_, w, cx| {
                        if let Some(r) = field.clone() {
                            ed.update(cx, |this, cx| this.reformat_note_field(&inp, r, tok.clone(), w, cx));
                            return;
                        }
                        let Some(r) = range.clone() else { return };
                        inp.update(cx, |s, cx| {
                            let mut v = s.value().to_string();
                            if r.end <= v.len() {
                                v.replace_range(r.clone(), &tok);
                                s.set_value(v, w, cx);
                            }
                        })
                    }));
                }
                m
            }
        };
        let text_formats: Vec<(String, String)> = TEXT_FORMATS.iter().map(|(f, n)| (n.to_string(), f.to_string())).collect();
        let date_formats: Vec<(String, String)> = DATE_FORMATS.iter().map(|f| (f.to_string(), f.to_string())).collect();
        let tf_on = key_at.is_some() && !is_date;
        let tf_btn = popup("note-tf", "note-text-format", "Text format", tf_on, cx);
        let df_btn = popup("note-df", "note-date", "Date time format", is_date, cx);
        let row3 = h_flex().joined()
            .h(noshape_ui::md(30.))
            .pl(noshape_ui::spaced(1.))
            .gap(noshape_ui::between(2.))
            .child(symbol_btn.os_dropdown_menu("note-symbol-dd", false, insert_menu(symbols, false)))
            .child(popup("note-dprop", "note-drawing-prop", "Insert drawing property", true, cx).os_dropdown_menu("note-dprop-dd", false, insert_menu(drawing_props, true)))
            .child(popup("note-sprop", "note-sheet-prop", "Insert sheet reference property", true, cx).os_dropdown_menu("note-sprop-dd", false, insert_menu(sheet_props, true)))
            .child(if tf_on { tf_btn.os_dropdown_menu("note-tf-dd", false, reformat(text_formats)).into_any_element() } else { tf_btn.into_any_element() })
            .child(if is_date { df_btn.os_dropdown_menu("note-df-dd", false, reformat(date_formats)).into_any_element() } else { df_btn.into_any_element() });

        // Row 4: Flag notes (list items only) with the border shape and size.
        let item = if st.list != NoteList::None { item_at(&text, cursor) } else { None };
        let flagged = item.is_some_and(|i| st.flags.contains(&i));
        let default_shape = self.drawing.props.flag_shape;
        let flag_on = flagged;
        // Unflagged notes show the drawing's shape ("Flag (Drawing)").
        let shown_shape = if st.flags.is_empty() { default_shape } else { st.flag_shape };
        let shape_label = if shown_shape == default_shape { format!("{} (Drawing)", shown_shape.name()) } else { shown_shape.name().to_string() };
        // (Live 2063: the drawing's own shape reads "Flag (Drawing)" in the list too.)
        let shape_name = |k: FlagShape| if k == default_shape { format!("{} (Drawing)", k.name()) } else { k.name().to_string() };
        let shapes: Vec<Entry> = FlagShape::ALL.iter().map(|&k| entry(&shape_name(k), None, st.flag_shape == k, std::rc::Rc::new(move |s: &mut NoteStyle| s.flag_shape = k))).collect();
        crate::ui_script::note_dialog(|| {
            // Every text shown, in reading order (README "### Drawings"; live 2063).
            let mut text = crate::drawing_panels::PanelText::default();
            text.text("Note").options(font_names);
            // A table cell's panel has no Flag notes row (live 743–750).
            if !cell {
                text.text("Flag notes").options(shapes.iter().flatten().map(|e| e.0.clone())).options((0..=5).map(size_name));
            }
            let old = crate::drawing_panels::panel_text(serde_json::json!({ "kind": "drawing-panel", "title": "Note" }), text.0);
            // Live's recorder since 2026-11-15.1 reads its controls (live2 drw-note-move-to-title-block 11-15); the
            // runner takes `old`, the panel's texts, for older takes.
            let toggle = |label: &str, on: bool, enabled: bool| serde_json::json!({ "label": label, "kind": "toggle", "value": on, "enabled": enabled });
            let menu = |label: &str, enabled: bool| serde_json::json!({ "label": label, "kind": "menu-button", "enabled": enabled });
            // A table cell's (live2 drw-table-cells-insert-row 11-16): no Note order or flag rows, Line spacing and List
            // greyed.
            if cell {
                return serde_json::json!({
                    "kind": "cell-format",
                    "title": "Note",
                    "fields": [
                        { "label": "Font", "kind": "select", "value": font_value },
                        { "label": "Text height", "kind": "combo", "value": height.read(cx).value().to_string() },
                        toggle("Bold", bold, !shx),
                        toggle("Italic", italic, !shx),
                        toggle("Underline", st.underline, true),
                        toggle("Strikethrough", st.strikethrough, true),
                        menu("Line spacing", false),
                        menu("Horizontal alignment", true),
                        menu("List", false),
                        menu("Vertical alignment", true),
                        menu("Insert symbol", true),
                        menu("Insert drawing property", true),
                        menu("Insert sheet reference property", true),
                        menu("Text format", tf_on),
                        menu("Date time format", is_date),
                    ],
                    "old": old,
                    "texts": ["Color"],
                });
            }
            serde_json::json!({
                "kind": "cell-format",
                "title": "Note",
                "fields": [
                    { "label": "Font", "kind": "select", "value": font_value },
                    { "label": "Text height", "kind": "combo", "value": height.read(cx).value().to_string() },
                    toggle("Bold", bold, !shx),
                    toggle("Italic", italic, !shx),
                    toggle("Underline", st.underline, true),
                    toggle("Strikethrough", st.strikethrough, true),
                    menu("Line spacing", true),
                    // (Greyed for a note with a leader: live2 drw-note-leader-edge-first s3.)
                    menu("Horizontal alignment", free),
                    menu("List", true),
                    menu("Vertical alignment", free),
                    menu("Note order", true),
                    menu("Insert symbol", true),
                    menu("Insert drawing property", true),
                    menu("Insert sheet reference property", true),
                    menu("Text format", tf_on),
                    menu("Date time format", is_date),
                    // (Live's reader takes the Flag notes checkbox for a second Text height, its value "on".)
                    { "label": "Text height", "kind": "combo", "value": "on" },
                    { "label": "Border shape", "kind": "select", "value": shape_label.clone() },
                    { "label": "Border size", "kind": "select", "value": size_name(st.flag_chars) },
                ],
                "old": old,
                "texts": ["Color"],
            })
        });
        let sizes: Vec<Entry> = (0..=5u8).map(|n| entry(&size_name(n), None, st.flag_chars == n, std::rc::Rc::new(move |s: &mut NoteStyle| s.flag_chars = n))).collect();
        // Live's Border size (behaviours note-opts-1119, border/z*.png): Tight fit, then 1 to 5 characters.
        fn size_name(n: u8) -> String {
            match n {
                0 => "Tight fit".into(),
                1 => "1 Character".into(),
                n => format!("{n} Characters"),
            }
        }
        let flag_select = |id: &'static str, w: f32, label: String| {
            div()
                .id(id)
                .debug_selector(move || id.to_string())
                .w(px(w))
                .h(noshape_ui::md(26.))
                .pl(noshape_ui::field_side(6.))
                .pr(noshape_ui::spaced(4.))
                .flex()
                .items_center()
                .bg(crate::drawing_view::panel_ground())
                .border_b_1()
                .border_color(noshape_ui::role::border_divider())
                .map(noshape_ui::input_box)
                .text_size(noshape_ui::text_step(13.33))
                .text_color(noshape_ui::ink(noshape_ui::role::text_label()))
                .opacity(if flag_on { 1.0 } else { noshape_ui::greyed(0.5) })
                .when(flag_on, |d| d.cursor_pointer())
                .child(div().flex_1().whitespace_nowrap().child(label))
                .child(crate::ui::menu_arrow("ui-select-caret", 8., noshape_ui::role::text_mark()))
        };
        let flag_box = crate::drawing_chrome::DrCheckbox::new("note-flag").label("Flag notes").checked(flagged).disabled(item.is_none()).on_click(cx.listener(move |this, v: &bool, _, cx| {
            let (v, Some(i)) = (*v, item) else { return };
            this.note_style(&move |s: &mut NoteStyle| {
                s.flags.retain(|x| *x != i);
                if v {
                    if s.flags.is_empty() {
                        s.flag_shape = default_shape;
                    }
                    s.flags.push(i);
                }
            }, cx)
        }));
        let shape_sel = flag_select("note-flag-shape", 166., shape_label);
        let size_sel = flag_select("note-flag-size", noshape_ui::padded_side(105., FLAG_SIZE_WIDE), size_name(st.flag_chars));
        let flag_box = div().text_size(noshape_ui::text_step(12.)).when(item.is_none() && !noshape_ui::switches(), |d| d.opacity(noshape_ui::greyed(0.5))).child(flag_box);
        let shape_sel = with_menu(shape_sel.when(noshape_ui::switches(), |d| d.w_full()), "note-flag-shape", flag_on, true, shapes);
        let size_sel = with_menu(size_sel, "note-flag-size", flag_on, true, sizes);
        let flag_rows = if noshape_ui::switches() {
            let fields = h_flex().joined().w_full().gap(px(noshape_ui::t().space.sm)).child(div().flex_1().child(shape_sel)).child(size_sel);
            vec![flag_box.into_any_element(), fields.into_any_element()]
        } else {
            let row = h_flex().joined()
                .h(noshape_ui::md(28.))
                .child(flag_box.w(noshape_ui::text_width(85.)).pl(noshape_ui::spaced(4.)))
                .child(div().w(noshape_ui::spaced(14.)))
                .child(shape_sel)
                .child(div().w(noshape_ui::spaced(15.)))
                .child(size_sel);
            vec![row.into_any_element()]
        };

        // The text and its ruler are edited in place on the sheet
        // (`render_note_inplace`).
        let mut rows = vec![row1.into_any_element(), row2.into_any_element(), row3.into_any_element()];
        if !cell {
            rows.extend(flag_rows);
        }
        rows
    }
}

#[cfg(test)]
mod tests {
    use super::{field_codes, parse_cell_height};

    /// Live cell217-height-1/-expr/-mm, cell139-height-*: the Cell panel's Text height takes the leading number.
    #[test]
    fn a_cells_text_height_takes_its_leading_number() {
        let inch = |s: &str| parse_cell_height(s, false).map(|mm| (mm / 25.4 * 1e4).round() / 1e4);
        let got = ["1", "0.1+0.1", "3 mm", "0", "abc", "-1", ".5x"].map(inch);
        assert_eq!(got, [Some(1.), Some(0.1), Some(3.), None, None, None, Some(0.5)]);
    }

    #[test]
    fn field_codes_find_property_tokens() {
        let t = "A {part.name|upper} {nope} {date}";
        let r = field_codes(t);
        assert_eq!(r.iter().map(|r| &t[r.clone()]).collect::<Vec<_>>(), ["{part.name|upper}", "{date}"]);
    }
}
