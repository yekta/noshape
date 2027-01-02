//! Drawing editor: Onshape's Callout dialog (live drawing/180–185): five
//! property buttons (Part property, BOM table property, Instance property,
//! Flag note, Cut list table property) that insert tokens, the text above,
//! the left | centre | right boxes (the centre "Table: Item No.", focused),
//! the text below, then Insert symbol, Text height, Border shape and Border
//! size. Shown while the Callout tool is active (new callouts take it) or
//! to edit a callout (double-click / Edit…).

use crate::drawing_view::*;
use crate::os_ui::OsDropdownExt as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputState, InputToken};
use gpui_kit::component::{Selectable as _, Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use noshape_model::drawing::{AnnotationKind, CalloutBorder, CalloutStyle, TableKind};

/// The text boxes, in [`CalloutDlg::inputs`] order.
const ABOVE: usize = 0;
const LEFT: usize = 1;
const CENTRE: usize = 2;
const RIGHT: usize = 3;
const BELOW: usize = 4;
/// How wide the boxes above and below the others are, and the row of choices under them.
fn box_width() -> f32 {
    if noshape_ui::floating() { 384. } else { 356. }
}
/// The boxes at either side of the symbol's.
const SIDE_WIDTH: f32 = 83.;

/// The width of the box in the middle: what the boxes beside it and the gaps leave.
fn centre_width() -> f32 {
    if noshape_ui::floating() { box_width() - 2. * (SIDE_WIDTH + f32::from(noshape_ui::between(10.))) } else { 170. }
}
const HEIGHT: usize = 5;

/// The centre box's default: the BOM item number (a callout's empty text).
const ITEM: &str = "{bom.item}";

/// Border size choices: 0 = Tight Fit.
const SIZES: [(u8, &str); 6] = [(0, "Tight Fit"), (1, "1 Character"), (2, "2 Characters"), (3, "3 Characters"), (4, "4 Characters"), (5, "5 Characters")];

/// Insert symbol choices.
pub const SYMBOLS: [(&str, &str); 10] = [("Ø", "Diameter"), ("°", "Degree"), ("±", "Plus/minus"), ("⌴", "Counterbore"), ("⌵", "Countersink"), ("↧", "Depth"), ("□", "Square"), ("⌒", "Arc length"), ("∠", "Angle"), ("℄", "Centerline")];

/// A select choice of the dialog: label, checked, what it sets.
type StyleChoice = (String, bool, std::rc::Rc<dyn Fn(&mut CalloutStyle)>);

/// Callout dialog state.
pub struct CalloutDlg {
    /// Editing this callout (else the Callout tool's settings).
    pub edit: Option<u64>,
    pub style: CalloutStyle,
    inputs: Vec<Entity<InputState>>,
    /// The box tokens go into (the last focused, else the centre).
    target: usize,
    /// The values as last read (for previews without a context).
    cached: (String, CalloutStyle),
    /// The focused box (its blue frame).
    focused: Option<usize>,
    /// Once the anchor is picked: the centre's text as the callout shows it ("1"; live workflows-1123 10 s15).
    shown: Option<String>,
}

/// The callout dialog's property tokens: group (its button and the token's
/// label prefix), name, code. Live shows them as "<group>: <name>" tokens
/// ("Table: Item No.", drawing.md A23), in its lists' order (live2 hm1231-drw-look-deja).
const CALLOUT_TOKENS: &[(&str, &str, &str)] = &[
    ("Part", "Name", "{part.name}"),
    ("Part", "Description", "{part.description}"),
    ("Part", "Part number", "{part.number}"),
    ("Part", "Revision", "{part.revision}"),
    ("Part", "State", "{part.state}"),
    ("Part", "Vendor", "{part.vendor}"),
    ("Part", "Project", "{part.project}"),
    ("Part", "Product line", "{part.product_line}"),
    ("Part", "Material", "{part.material}"),
    ("Part", "Title 1", "{part.title1}"),
    ("Part", "Title 2", "{part.title2}"),
    ("Part", "Title 3", "{part.title3}"),
    ("Part", "Category", "{part.category}"),
    ("Part", "Not revision managed", "{part.not_revision_managed}"),
    ("Part", "Exclude from all BOMs", "{part.exclude_from_bom}"),
    ("Part", "Unit of measure", "{part.unit_of_measure}"),
    ("Part", "Mass", "{part.mass}"),
    ("Table", "Item No.", "{bom.item}"),
    ("Table", "Part Number", "{bom.number}"),
    ("Table", "Description", "{bom.description}"),
    ("Table", "Qty.", "{bom.quantity}"),
    ("Instance", "Reference designator", "{instance.designator}"),
    ("Cut list", "Item", "{cut.item}"),
    ("Cut list", "Quantity", "{cut.quantity}"),
];

/// Codes the lists no longer offer; a callout that has one still shows it as its token.
const EARLIER_TOKENS: &[(&str, &str, &str)] = &[("Table", "Name", "{bom.name}"), ("Table", "Material", "{bom.material}")];

fn all_tokens() -> impl Iterator<Item = &'static (&'static str, &'static str, &'static str)> {
    CALLOUT_TOKENS.iter().chain(EARLIER_TOKENS)
}

/// The rows of a property button's list: name and code.
fn tokens_of(group: &str) -> Vec<(&'static str, String)> {
    CALLOUT_TOKENS.iter().filter(|(g, _, _)| *g == group).map(|(_, l, c)| (*l, c.to_string())).collect()
}

/// A callout property code as its token ("Table: Item No.").
fn callout_token(code: &str) -> Option<gpui_kit::component::input::InlineToken> {
    let (g, l, c) = all_tokens().find(|(_, _, c)| *c == code)?;
    Some(gpui_kit::component::input::InlineToken::new(c.to_string(), c.to_string()).with_label(token_label(g, l)))
}

/// "Table: Item No."; a BOM table's headings are the table's own text, so live leaves them as they are in every language.
fn token_label(group: &str, name: &str) -> String {
    let name = if group == "Table" { name.to_string() } else { crate::i18n::tr(name) };
    format!("{}: {name}", crate::i18n::tr(group))
}

/// The byte ranges of the callout codes in `text` (BOM, instance and cut
/// list codes aren't sheet fields).
fn callout_codes(text: &str) -> Vec<std::ops::Range<usize>> {
    let mut out = Vec::new();
    for (_, _, c) in all_tokens().filter(|(g, _, _)| *g != "Part") {
        let mut at = 0;
        while let Some(i) = text[at..].find(c).map(|i| at + i) {
            out.push(i..i + c.len());
            at = i + c.len();
        }
    }
    out.sort_by_key(|r| r.start);
    out
}

impl DrawingEditor {
    fn new_callout_dlg(&mut self, edit: Option<u64>, text: &str, style: CalloutStyle, window: &mut Window, cx: &mut Context<Self>) -> CalloutDlg {
        let h = style.height.unwrap_or(self.drawing.props.ann_type(noshape_model::drawing::sheet::AnnType::Callouts).height.unwrap_or(self.drawing.props.ann_text_height));
        let height = if self.drawing.units_mm { noshape_model::drawing::format::format_number(h, None, 2).to_string() } else { format!("{:.4}", h / 25.4) };
        let vals = [style.above.clone(), style.left.clone(), text.to_string(), style.right.clone(), style.below.clone(), height];
        let inputs = vals
            .into_iter()
            .map(|v| {
                let st = cx.new(|cx| InputState::new(window, cx).select_on_focus(false).revert_on_escape(false).default_value(v.clone()));
                // Its properties as tokens.
                let mut c = gpui_kit::component::input::InputContent::new(v.clone());
                for r in crate::drawing_note::field_codes(&v).into_iter().chain(callout_codes(&v)) {
                    if let Some(t) = callout_token(&v[r.clone()])
                        && let Ok(next) = c.clone().with_token(r, t)
                    {
                        c = next;
                    }
                }
                if !c.tokens().is_empty() {
                    st.update(cx, |s, cx| s.set_value(c, window, cx));
                }
                st
            })
            .collect();
        CalloutDlg { edit, cached: (text.to_string(), style.clone()), style, inputs, target: CENTRE, focused: None, shown: None }
    }

    /// Create / drop the dialog with the Callout tool (called from render).
    pub fn sync_callout_dlg(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let active = matches!(self.tool, Tool::Balloon { .. });
        let placing = self.callout_dlg.as_ref().is_some_and(|d| d.edit.is_none());
        if active && self.callout_dlg.is_none() {
            // Live: "Table: Item No." in the centre box, focused.
            let d = self.new_callout_dlg(None, ITEM, CalloutStyle::default(), window, cx);
            d.inputs[CENTRE].update(cx, |s, cx| s.focus(window, cx));
            self.callout_dlg = Some(d);
        } else if !active && placing {
            self.callout_dlg = None;
        }
        // The anchor click shows the centre's text resolved, unfocused; the
        // placement click brings the token back, focused (live workflows-1123 10 s15-s16).
        let anchor = match &self.tool {
            Tool::Balloon { anchor: Some(p) } => Some(p.clone()),
            _ => None,
        };
        let shown = match (&anchor, self.callout_dlg.as_ref().map(|d| d.shown.is_some())) {
            (Some(p), Some(false)) => Some(self.pending_annotation().and_then(|mut a| {
                self.pk().finish_callout(&mut a, p);
                noshape_model::drawing::build::callout_shown_text(&self.drawing, self.sheet, &self.sources, &self.info, &a)
            })),
            _ => None,
        };
        let Some(d) = &mut self.callout_dlg else { return };
        if let Some(t) = shown {
            d.shown = Some(t.unwrap_or_default());
        } else if anchor.is_none() && d.shown.take().is_some() {
            d.inputs[CENTRE].update(cx, |s, cx| s.focus(window, cx));
        }
        d.focused = d.inputs.iter().position(|s| s.read(cx).focus_handle(cx).is_focused(window));
    }

    /// Edit… / double-click on a callout.
    pub fn open_callout_edit(&mut self, id: u64, window: &mut Window, cx: &mut Context<Self>) {
        let Some((text, style)) = self.current_sheet().annotations.iter().find(|a| a.id == id).and_then(|a| match &a.kind {
            AnnotationKind::Balloon { text, callout, .. } => Some((text.clone(), callout.clone())),
            _ => None,
        }) else {
            return;
        };
        self.tool = Tool::Select;
        self.panel = None;
        let text = if text.trim().is_empty() { ITEM.to_string() } else { text };
        self.callout_dlg = Some(self.new_callout_dlg(Some(id), &text, style, window, cx));
        cx.notify();
    }

    /// The dialog's text (centre box) and style.
    pub fn callout_values(&self, cx: &App) -> Option<(String, CalloutStyle)> {
        let d = self.callout_dlg.as_ref()?;
        let v = |i: usize| d.inputs[i].read(cx).value().to_string();
        let mut s = d.style.clone();
        s.above = v(ABOVE);
        s.left = v(LEFT);
        s.right = v(RIGHT);
        s.below = v(BELOW);
        let inch = !self.drawing.units_mm;
        s.height = v(HEIGHT).trim().trim_end_matches("in").trim_end_matches("mm").trim().parse::<f64>().ok().filter(|h| *h > 0.0).map(|h| if inch { h * 25.4 } else { h });
        // The token alone is the item number: an empty text, as before.
        let centre = v(CENTRE);
        Some((if centre.trim() == ITEM { String::new() } else { centre }, s))
    }

    /// The cached values (refreshed by [`Self::refresh_callout_values`]).
    pub fn callout_values_now(&self) -> Option<(String, CalloutStyle)> {
        self.callout_dlg.as_ref().map(|d| d.cached.clone())
    }

    /// Re-read the dialog into its cache (render, and before placing).
    pub fn refresh_callout_values(&mut self, cx: &App) {
        let v = self.callout_values(cx);
        if let (Some(d), Some(v)) = (&mut self.callout_dlg, v) {
            d.cached = v;
        }
    }

    fn close_callout_dlg(&mut self, ok: bool, cx: &mut Context<Self>) {
        let values = self.callout_values(cx);
        let Some(d) = self.callout_dlg.take() else { return };
        if ok
            && let (Some(id), Some((text, style))) = (d.edit, values)
        {
            self.edit_sheet("Edit callout", cx, |s| {
                if let Some(AnnotationKind::Balloon { text: t, callout, .. }) = s.annotations.iter_mut().find(|a| a.id == id).map(|a| &mut a.kind) {
                    *t = text;
                    // Keep what the dialog doesn't show.
                    let (on_face, stacked) = (callout.on_face, std::mem::take(&mut callout.stacked));
                    *callout = CalloutStyle { on_face, stacked, ..style };
                }
            });
        }
        if d.edit.is_none() {
            self.tool = Tool::Select;
        }
        cx.notify();
    }

    /// Insert a property (as a token: live's grey "Table: Item No." button)
    /// or a symbol into the target box, at its caret.
    fn callout_insert(&mut self, token: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(d) = &self.callout_dlg else { return };
        let input = d.inputs[d.target].clone();
        let token = token.to_string();
        input.update(cx, |s, cx| match callout_token(&token) {
            Some(t) if s.replace_with_token(t.clone(), window, cx).is_ok() => {}
            _ => s.insert(token.clone(), window, cx),
        });
        cx.notify();
    }

    pub fn render_callout_dlg(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        self.refresh_callout_values(cx);
        let d = self.callout_dlg.as_ref()?;
        // (The panel's texts in reading order for the ui-parity runner, as live's recorder reads them: live 2146.)
        // (Its selects' options: read as fields by live's recorder since 11-17.3, live dr454-balloon-no-bom.)
        crate::ui_script::note_dialog(|| {
            let options = CalloutBorder::ALL.iter().map(|b| b.name()).chain(SIZES.iter().map(|s| s.1));
            let lines = std::iter::once(("Callout".to_string(), false)).chain(options.map(|o| (o.to_string(), true))).collect();
            let size = SIZES.iter().find(|s| s.0 == d.style.chars).map_or("2 Characters", |s| s.1);
            let fields = serde_json::json!([{ "label": "Border shape", "kind": "select", "value": d.style.border.name() }, { "label": "Border size", "kind": "select", "value": size }]);
            crate::drawing_panels::panel_text(serde_json::json!({ "kind": "drawing-panel", "title": "Callout", "fields": fields }), lines)
        });
        let ink = noshape_ui::role::text_primary();
        let inputs = d.inputs.clone();
        let style = d.style.clone();
        let editing = d.edit.is_some();
        let (focused, shown) = (d.focused, d.shown.clone());
        let ed = cx.entity();
        // Flag notes and cut lists enable their buttons.
        let sheet = self.current_sheet();
        let has_flags = sheet.annotations.iter().any(|a| matches!(&a.kind, AnnotationKind::Note { style, .. } if !style.flags.is_empty()));
        let has_cut_list = self.drawing.sheets.iter().flat_map(|s| &s.tables).any(|t| matches!(t.kind, TableKind::CutList { .. }));
        // A property button: icon + caret, a list of tokens.
        let prop = |id: &'static str, icon: AnyElement, tip: &'static str, enabled: bool, items: Vec<(&'static str, String)>| {
            let ed = ed.clone();
            let btn = Button::new(id).ghost().xsmall().w(noshape_ui::text_width(45.)).h(noshape_ui::md(30.)).map(noshape_ui::tall_button).dropdown_caret(true).child(icon).tooltip(tip);
            let btn = btn.when(!enabled, |b| b.opacity(noshape_ui::faded(0.4))).map(|b| noshape_ui::still_button(b, !enabled));
            if !enabled {
                return btn.into_any_element();
            }
            btn.os_dropdown_menu(SharedString::from(format!("{id}-dd")), false, move |mut m, _, _| {
                for (label, token) in &items {
                    let (e, token) = (ed.clone(), token.clone());
                    let row = crate::os_menu::OsMenuItem::new(*label);
                    let row = if id == "callout-bom" { row.user() } else { row };
                    m = m.item(row.on_click(move |_, window, cx| e.update(cx, |t, cx| t.callout_insert(&token, window, cx))));
                }
                m
            })
            .into_any_element()
        };
        let (part_props, bom_props, inst_props) = (tokens_of("Part"), tokens_of("Table"), tokens_of("Instance"));
        // A text box that becomes the token target when clicked (live: 1 px
        // #ddd frame, radius 4, the focused one #1b5faa; its text centred
        // on the first line).
        let boxed = |i: usize, w: f32, h: f32, cx: &mut Context<Self>| {
            let text = match (i == CENTRE, &shown) {
                (true, Some(t)) => h_flex().h(noshape_ui::xs(20.)).justify_center().child(div().bg(noshape_ui::role::border_divider()).text_color(noshape_ui::role::drawing_field_ink()).child(t.clone())).into_any_element(),
                _ => Input::new(&inputs[i]).token(|t, _, _| InputToken::new(t).when(noshape_ui::floating(), |d| d.rounded(px(noshape_ui::t().size.xs.radius)))).appearance(false).text_align(TextAlign::Center).h(noshape_ui::xs(20.)).xsmall().into_any_element(),
            };
            div()
                .w(px(w))
                .h(px(h))
                .px(noshape_ui::typed_side(3.))
                .py(noshape_ui::spaced(2.))
                .bg(noshape_ui::role::surface_panel())
                .border_1()
                .border_color(if focused == Some(i) { noshape_ui::role::border_pane_active() } else { noshape_ui::role::border_divider() })
                .rounded(noshape_ui::corner(4.))
                .map(noshape_ui::input_box)
                .text_size(noshape_ui::text_step(13.33))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _: &MouseDownEvent, _, _| {
                        if let Some(d) = &mut this.callout_dlg {
                            d.target = i;
                        }
                    }),
                )
                .child(text)
        };
        let select = |id: &'static str, label: String, w: f32, items: Vec<StyleChoice>| {
            let ed = ed.clone();
            let shown = label.clone();
            Button::new(id).debug_selector(|| id.into()).label(label).ghost().xsmall().w(px(w)).dropdown_caret(true).map(noshape_ui::choice_value).map(noshape_ui::line_box).os_dropdown_menu(SharedString::from(format!("{id}-dd")), true, move |mut m, _, _| {
                for (l, on, f) in &items {
                    let (e, f) = (ed.clone(), f.clone());
                    m = m.item(crate::os_menu::OsMenuItem::new(l.clone()).checked(*on).on_click(move |_, _, cx| {
                        e.update(cx, |t, cx| {
                            if let Some(d) = &mut t.callout_dlg {
                                f(&mut d.style);
                            }
                            cx.notify();
                        })
                    }));
                }
                m
            }).map(|d| crate::ui_script::mark(d, move || format!("dropdown:{shown}")))
        };
        let borders: Vec<StyleChoice> = CalloutBorder::ALL.iter().map(|&b| (b.name().to_string(), style.border == b, std::rc::Rc::new(move |s: &mut CalloutStyle| { s.border = b; if b == CalloutBorder::Underline { s.chars = 0; } }) as std::rc::Rc<dyn Fn(&mut CalloutStyle)>)).collect();
        let sizes: Vec<StyleChoice> = SIZES.iter().map(|&(n, l)| (l.to_string(), style.chars == n, std::rc::Rc::new(move |s: &mut CalloutStyle| s.chars = n) as std::rc::Rc<dyn Fn(&mut CalloutStyle)>)).collect();
        let size_label = SIZES.iter().find(|s| s.0 == style.chars).map(|s| s.1).unwrap_or("2 Characters");
        let symbols = {
            let ed = ed.clone();
            Button::new("callout-symbol").label("Ø").ghost().xsmall().w(noshape_ui::text_width(if noshape_ui::floating() { 56. } else { 45. })).dropdown_caret(true).map(noshape_ui::choice_word).map(noshape_ui::line_box).os_dropdown_menu("callout-symbol-dd", false, move |mut m, _, _| {
                for (sym, name) in SYMBOLS {
                    let e = ed.clone();
                    m = m.item(crate::os_menu::OsMenuItem::new(format!("{sym}  {name}")).on_click(move |_, window, cx| e.update(cx, |t, cx| t.callout_insert(sym, window, cx))));
                }
                m
            })
        };
        Some(
            v_flex()
                .id("dr-callout-dlg")
                .key_context("CalloutDialog")
                .absolute()
                .top(px(DIALOG_TOP))
                .left(px(self.dialog_left()))
                .w(px(box_width() + 2. * noshape_ui::side_room(4.)))
                .bg(noshape_ui::role::form_fill())
                .map(noshape_ui::drawing_card)
                .text_color(ink)
                .text_size(noshape_ui::text_step(12.))
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .map(|d| Self::over_sheet(d, cx))
                .on_mouse_up(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(
                    noshape_ui::drawing_header()
                        .child(noshape_ui::drawing_title("Callout"))
                        .child(div().id("callout-ok").map(|d| noshape_ui::drawing_accept(d, !editing)).cursor_pointer().child(crate::drawing_chrome::ok_check(18.)).when(editing, |d| d.on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.close_callout_dlg(true, cx)))))
                        .child(div().id("callout-cancel").map(noshape_ui::drawing_cancel).cursor_pointer().child(crate::drawing_chrome::cancel_x(cx)).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.close_callout_dlg(false, cx)))),
                )
                .child(
                    v_flex().shares_rows()
                        .pt(noshape_ui::spaced(4.))
                        .px(px(noshape_ui::side_room(4.)))
                        .pb(px(noshape_ui::side_room(4.)))
                        .gap(px(noshape_ui::row_gap(4.)))
                        .child(
                            h_flex().joined()
                                .gap(noshape_ui::between(2.))
                                .child(prop("callout-part", crate::assets::icon("callout-part", 18., cx), "Part property", true, part_props))
                                .child(prop("callout-bom", crate::assets::icon("callout-bom", 18., cx), "BOM table property", true, bom_props))
                                .child(prop("callout-inst", crate::assets::icon("callout-instance", 18., cx), "Instance property", true, inst_props))
                                .child(prop("callout-flag", crate::ui::glyph("note", 18., ink).into_any_element(), "Flag note", has_flags, vec![]))
                                .child(prop("callout-cut", crate::ui::glyph("cut-list", 18., ink).into_any_element(), "Cut list table property", has_cut_list, tokens_of("Cut list"))),
                        )
                        .child(boxed(ABOVE, box_width(), 26., cx))
                        .child(h_flex().joined().gap(noshape_ui::between(10.)).child(boxed(LEFT, SIDE_WIDTH, 66., cx)).child(boxed(CENTRE, centre_width(), 66., cx)).child(boxed(RIGHT, SIDE_WIDTH, 66., cx)))
                        .child(boxed(BELOW, box_width(), 26., cx))
                        .child(
                            h_flex().joined()
                                .gap(if noshape_ui::floating() { noshape_ui::between(10.) } else { noshape_ui::between(2.) })
                                .when(noshape_ui::floating(), |d| d.w(px(box_width())))
                                .child(symbols)
                                .child(div().w(noshape_ui::text_width(75.)).when(noshape_ui::floating(), |d| d.flex_1().min_w_0()).map(noshape_ui::line_field).child(Input::new(&inputs[HEIGHT]).appearance(!noshape_ui::floating()).text_size(noshape_ui::typed_label(13.33)).text_color(noshape_ui::ink(noshape_ui::role::text_label())).xsmall().px(noshape_ui::typed_side(4.))))
                                .child(select("callout-border", style.border.name().into(), 115., borders))
                                .child(select("callout-size", size_label.into(), 115., sizes)),
                        ),
                )
                .into_any_element(),
        )
    }
}

/// A stacked instance row being dragged (its index); no ghost.
#[derive(Clone)]
struct StackDrag(usize);

impl Render for StackDrag {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

/// Add stacked callouts (live drawing/191–194): the anchor callout, the
/// picked instances ("Stacked instances", each with ✕), and Add instances
/// from BOM (then clicks on the BOM table's first column add its rows).
pub struct StackDlg {
    pub id: u64,
    pub picks: Vec<(String, noshape_model::BodyId)>,
    pub from_bom: bool,
    /// The Stacked instances list in reorder mode (live request 1682: ⇅
    /// "Reorder items" shows ≡ drag handles and DONE, the × buttons hide).
    pub reorder: bool,
}

impl DrawingEditor {
    /// The source model of a callout's view.
    fn callout_source(&self, id: u64) -> Option<&noshape_model::drawing::views::SourceModel> {
        let a = self.current_sheet().annotations.iter().find(|a| a.id == id)?;
        let (key, _) = noshape_model::drawing::views::view_source(self.current_sheet(), a.kind.view()?)?;
        self.sources.get(&key)
    }

    /// Callout menu › Add stacked callouts… (drawings with a BOM table).
    pub fn open_stack_dlg(&mut self, id: u64, cx: &mut Context<Self>) {
        let Some(AnnotationKind::Balloon { callout, .. }) = self.current_sheet().annotations.iter().find(|a| a.id == id).map(|a| &a.kind) else { return };
        let bodies: Vec<noshape_model::BodyId> = callout.stacked.iter().filter_map(|s| s.body.clone()).collect();
        let name = |b: &noshape_model::BodyId| self.callout_source(id).and_then(|s| s.part(Some(b))).map(|p| p.name.clone()).unwrap_or_default();
        let picks = bodies.iter().map(|b| (name(b), b.clone())).collect();
        // Its view framed while the dialog is open, the instances picked there (live drw-callout-stacked-add).
        let view = self.current_sheet().annotations.iter().find(|a| a.id == id).and_then(|a| a.kind.view());
        self.selection = view.map(Sel::View).into_iter().collect();
        self.stack_dlg = Some(StackDlg { id, picks, from_bom: false, reorder: false });
        self.tool = Tool::Select;
        cx.notify();
    }

    /// A sheet click while the panel is open: an instance in a view, or a
    /// BOM row (first column) in BOM mode. True when used.
    pub fn stack_click(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(d) = &self.stack_dlg else { return false };
        let (id, from_bom) = (d.id, d.from_bom);
        let c = self.cursor;
        let body = if from_bom {
            // The BOM row under the cursor: its item number → its first part.
            let sheet = self.current_sheet();
            let hit = sheet.tables.iter().filter(|t| matches!(t.kind, TableKind::Bom { .. })).find_map(|t| {
                let l = self.built.as_ref()?.table_layout(t.id)?;
                if !l.contains(c, 0.0) || c[0] > *l.xs.get(1)? {
                    return None;
                }
                let t0 = l.title as usize + 1;
                let r = (t0..l.ys.len() - 1).find(|&k| c[1] <= l.ys[k] && c[1] >= l.ys[k + 1])?;
                Some((t.id, r - l.title as usize))
            });
            hit.and_then(|(table, r)| {
                let item: usize = self.cell_text(table, r, 0).trim().parse().ok()?;
                self.callout_source(id)?.bom.iter().find(|e| e.item == item)?.bodies.first().cloned()
            })
        } else {
            // An instance's edge: its part (a point on it carries no
            // reference when it isn't a snap point).
            self.any_point(c).and_then(|p| p.r).map(|r| r.body().clone()).or_else(|| self.pk().hovered_edge().map(|(_, me)| me.body))
        };
        let Some(body) = body else { return true };
        let name = self.callout_source(id).and_then(|s| s.part(Some(&body))).map(|p| p.name.clone()).unwrap_or_default();
        if let Some(d) = &mut self.stack_dlg {
            d.picks.push((name, body));
        }
        cx.notify();
        true
    }

    fn close_stack_dlg(&mut self, ok: bool, cx: &mut Context<Self>) {
        let Some(d) = self.stack_dlg.take() else { return };
        self.selection.clear();
        if ok {
            let stacked: Vec<noshape_model::drawing::StackedCallout> = d.picks.iter().map(|(_, b)| noshape_model::drawing::StackedCallout { text: String::new(), body: Some(b.clone()) }).collect();
            self.edit_sheet("Add stacked callouts", cx, |s| {
                if let Some(AnnotationKind::Balloon { callout, .. }) = s.annotations.iter_mut().find(|a| a.id == d.id).map(|a| &mut a.kind) {
                    callout.stacked = stacked;
                }
            });
        }
        cx.notify();
    }

    pub fn render_stack_dlg(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let d = self.stack_dlg.as_ref()?;
        let ink = noshape_ui::role::text_primary();
        let anchor = self.current_sheet().annotations.iter().find(|a| a.id == d.id).and_then(|a| {
            // Its reference, else the part stored when it was placed on an edge.
            let stored = match &a.kind {
                AnnotationKind::Balloon { callout, .. } => callout.part.clone(),
                _ => None,
            };
            let body = a.refs.iter().find(|r| r.slot == 0).map(|r| r.point.body().clone()).or(stored)?;
            self.callout_source(d.id)?.part(Some(&body)).map(|p| p.name.clone())
        });
        let mut list = v_flex()
            .debug_selector(|| "stack-list".into())
            .mx(noshape_ui::spaced(4.))
            .p(noshape_ui::spaced(4.))
            .border_1()
            .border_color(noshape_ui::role::accent_fill())
            .bg(noshape_ui::role::drawing_picked()).map(|d| noshape_ui::pane_picks(d, true))
            .child(h_flex().child(noshape_ui::picks_hint(div()).debug_selector(|| "stack-hint".into()).flex_1().text_size(noshape_ui::text_step(10.)).text_color(noshape_ui::role::text_secondary()).child("Stacked instances")).child(
                // Live request 1682: ⇅ ("Reorder items") switches the list to
                // reorder mode, DONE back.
                div()
                    .id("stack-reorder")
                    .text_size(noshape_ui::text_step(11.))
                    .text_color(if d.reorder { noshape_ui::role::accent_fill() } else { noshape_ui::role::text_secondary() })
                    .cursor_pointer()
                    .map(noshape_ui::word_button)
                    .child(if d.reorder { "DONE" } else { "⇅" })
                    .when(!d.reorder, |e| e.tooltip(crate::ui::tooltip("Reorder items")))
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        if let Some(d) = &mut this.stack_dlg {
                            d.reorder = !d.reorder;
                        }
                        cx.notify();
                    })),
            ));
        let reorder = d.reorder;
        for (i, (name, _)) in d.picks.iter().enumerate() {
            let row = h_flex().id(("stack-row", i)).h(noshape_ui::xs(20.)).gap(noshape_ui::between(4.));
            // Reorder mode: a ≡ handle, the row dragged onto another moves
            // there; else its × removes it.
            let row = if reorder {
                row.cursor_grab()
                    .on_drag(StackDrag(i), |d, _, _, cx| cx.new(|_| d.clone()))
                    .on_drop(cx.listener(move |this, from: &StackDrag, _, cx| {
                        if let Some(d) = &mut this.stack_dlg
                            && from.0 < d.picks.len()
                            && i < d.picks.len()
                        {
                            let x = d.picks.remove(from.0);
                            d.picks.insert(i, x);
                        }
                        cx.notify();
                    }))
                    .child(div().text_color(noshape_ui::role::text_secondary()).child("≡"))
                    .child(div().flex_1().text_size(noshape_ui::text_step(12.)).child(crate::ui::user_text(name.clone())))
            } else {
                row.child(div().flex_1().text_size(noshape_ui::text_step(12.)).child(crate::ui::user_text(name.clone()))).child(
                    div().id(("stack-x", i)).px(noshape_ui::spaced(4.)).cursor_pointer().text_color(noshape_ui::role::text_secondary()).map(|d| noshape_ui::take_out(d, px(0.))).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        if let Some(d) = &mut this.stack_dlg
                            && i < d.picks.len()
                        {
                            d.picks.remove(i);
                        }
                        cx.notify();
                    })),
                )
            };
            list = list.child(row);
        }
        // Its texts for the ui-parity runner (live2 drw-callout-stacked-add).
        crate::ui_script::note_dialog(|| {
            let mut text: Vec<String> = vec!["Stacked callouts".into(), "Anchor:".into()];
            text.extend(anchor.clone());
            text.extend(["Add instances from BOM".to_string(), "Stacked instances".to_string()]);
            text.extend(d.picks.iter().map(|(n, _)| n.clone()));
            serde_json::json!({ "kind": "drawing-panel", "title": "Stacked callouts", "text": text })
        });
        Some(
            v_flex()
                .id("dr-stack-dlg")
                .absolute()
                .top(px(DIALOG_TOP))
                .left(px(self.dialog_left()))
                .debug_selector(|| "dr-stack-dlg".into())
                .map(|d| noshape_ui::drawing_room(d, if noshape_ui::floating() { 240. } else { 200. }, 4.))
                .pb(px(noshape_ui::side_room(4.)))
                .joined()
                .gap(noshape_ui::between(4.))
                .bg(noshape_ui::role::form_fill())
                .map(noshape_ui::drawing_card)
                .text_color(ink)
                .text_size(noshape_ui::text_step(12.))
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .map(|d| Self::over_sheet(d, cx))
                .on_mouse_up(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(
                    noshape_ui::padded_header(noshape_ui::drawing_header(), 4.)
                        .child(noshape_ui::drawing_title(div().debug_selector(|| "dr-title".into()).child("Stacked callouts")))
                        .child(div().id("stack-ok").map(|d| noshape_ui::drawing_accept(d, false)).cursor_pointer().child(crate::drawing_chrome::ok_check(18.)).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.close_stack_dlg(true, cx))))
                        .child(div().id("stack-cancel").map(noshape_ui::drawing_cancel).cursor_pointer().child(crate::drawing_chrome::cancel_x(cx)).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.close_stack_dlg(false, cx)))),
                )
                .child(h_flex().px(px(noshape_ui::padded_side(8., 4.)) + noshape_ui::text_inset()).gap(noshape_ui::between(10.)).child(div().debug_selector(|| "stack-anchor".into()).text_size(noshape_ui::text_step(11.)).child("Anchor:")).child(div().text_size(noshape_ui::text_step(11.)).child(anchor.unwrap_or_default())))
                .child(
                    div().mx(noshape_ui::spaced(4.)).child(Button::new("stack-from-bom").label("Add instances from BOM").map(noshape_ui::outlined).small().w_full().when(d.from_bom, |b| b.selected(true)).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        if let Some(d) = &mut this.stack_dlg {
                            d.from_bom = !d.from_bom;
                        }
                        cx.notify();
                    }))),
                )
                .child(list)
                .into_any_element(),
        )
    }

    /// The yellow "Select BOM instances" banner with Done (BOM mode).
    pub fn render_stack_banner(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !self.stack_dlg.as_ref().is_some_and(|d| d.from_bom) {
            return None;
        }
        Some(
            h_flex()
                .absolute()
                .top(px(DIALOG_TOP))
                .left(px(0.))
                .right(px(0.))
                .justify_center()
                .child(
                    h_flex()
                        .gap(noshape_ui::between(12.))
                        .px(noshape_ui::spaced(14.))
                        .h(noshape_ui::md(32.))
                        .bg(noshape_ui::role::drawing_remark())
                        .border_1()
                        .border_color(noshape_ui::role::drawing_remark_line())
                        .map(noshape_ui::page_notice)
                        .text_size(noshape_ui::text_step(12.))
                        .child("Select BOM instances")
                        .child(Button::new("stack-bom-done").label("Done").small().h(noshape_ui::sm(21.)).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            if let Some(d) = &mut this.stack_dlg {
                                d.from_bom = false;
                            }
                            cx.notify();
                        }))),
                )
                .into_any_element(),
        )
    }
}

#[cfg(test)]
impl DrawingEditor {
    /// The Callout dialog's centre box: its text, the focused box, the text shown once the anchor is picked.
    pub(crate) fn callout_centre_state(&self, cx: &App) -> Option<(String, Option<usize>, Option<String>)> {
        let d = self.callout_dlg.as_ref()?;
        Some((d.inputs[CENTRE].read(cx).value().to_string(), d.focused, d.shown.clone()))
    }
}

#[cfg(test)]
mod tests {
    use super::{EARLIER_TOKENS, SIZES, callout_token, token_label, tokens_of};
    use noshape_model::drawing::CalloutBorder;

    /// Live's lists, top to bottom (live2 hm1231-drw-look-deja); its Appearance row isn't here yet.
    #[test]
    fn the_property_lists_are_lives_in_its_order() {
        let names = |group: &str| tokens_of(group).into_iter().map(|(n, _)| n).collect::<Vec<_>>();
        assert_eq!(names("Part"), ["Name", "Description", "Part number", "Revision", "State", "Vendor", "Project", "Product line", "Material", "Title 1", "Title 2", "Title 3", "Category", "Not revision managed", "Exclude from all BOMs", "Unit of measure", "Mass"]);
        assert_eq!(names("Table"), ["Item No.", "Part Number", "Description", "Qty."]);
        for (_, _, code) in EARLIER_TOKENS {
            assert!(callout_token(code).is_some(), "an earlier callout's {code} is still a token");
        }
    }

    /// Live2 hm1231-drw-look-deja: the Callout dialog with the account in German and in Japanese.
    #[test]
    fn the_callouts_words_are_lives_in_german_and_japanese() {
        if !noshape_ui_test_support::run_alone(module_path!(), "the_callouts_words_are_lives_in_german_and_japanese", None) {
            return;
        }
        let tr = crate::i18n::tr;
        let borders = |of: &[CalloutBorder]| of.iter().map(|b| tr(b.name())).collect::<Vec<_>>();
        let shapes = [CalloutBorder::Diamond, CalloutBorder::Flag, CalloutBorder::Hexagon, CalloutBorder::Octagon, CalloutBorder::SplitCircle, CalloutBorder::SquareCircle];
        crate::i18n::set_current("de");
        assert_eq!((token_label("Table", "Item No."), token_label("Part", "Part number")), ("Tabelle: Item No.".into(), "Bauteil: Bauteilnummer".into()));
        assert_eq!(borders(&shapes), ["Diamant", "Kennzeichnung", "Hexagon", "Oktagon", "Geteilter Kreis", "Quadrat - Kreis"]);
        assert_eq!((tr(SIZES[0].1), tr("Part property")), ("Enger Rahmen".into(), "Bauteil-Eigenschaft".into()));
        crate::i18n::set_current("ja");
        assert_eq!(token_label("Table", "Item No."), "テーブル: Item No.");
        assert_eq!(borders(&shapes), ["ひし形", "フラグ", "六角形", "八角形", "円を分割", "正方形円"]);
        assert_eq!((tr(SIZES[0].1), tr("Part property")), ("タイトフィット".into(), "パーツのプロパティ".into()));
    }
}
