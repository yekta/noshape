//! Variable Studio › Variable type "From import" (help: Variable Studio ›
//! "Importing a variable from a CSV table", image csv-variables-02): the
//! Value cell's pencil opens the Variable dialog on its From import tab:
//! Name, CSV file (Select CSV file… → the document's CSV file tabs or
//! Import), ⌄ Row and ⌄ Column (Access type: By index / By index range /
//! By label / All values; Index (0-based), Min / Max index, Value +
//! Regular expression; Result type: Single value / Array / Map + Label
//! column / row index), ☐ Conversion factor, Description; ✓ / ✕.

use crate::doc_model::DocModel;
use crate::os_ui as os;
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::{WindowExt as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use noshape_model::TabContent;
use noshape_model::document::TabId;
use noshape_model::file_tab::FileKind;
use noshape_model::variables::{CsvAccess, CsvAxis, CsvResult, VarKind, VariableStudio};
use std::cell::RefCell;
use std::rc::Rc;

const ACCESS: [(&str, CsvAccess); 4] = [("By index", CsvAccess::ByIndex), ("By index range", CsvAccess::ByIndexRange), ("By label", CsvAccess::ByLabel), ("All values", CsvAccess::All)];
const RESULTS: [(&str, CsvResult); 3] = [("Single value", CsvResult::Single), ("Array", CsvResult::Array), ("Map", CsvResult::Map)];

/// The dialog's text fields of one axis (Row or Column).
struct AxisFields {
    index: Entity<InputState>,
    min: Entity<InputState>,
    max: Entity<InputState>,
    label: Entity<InputState>,
    label_index: Entity<InputState>,
}

impl AxisFields {
    fn new(a: &CsvAxis, window: &mut Window, cx: &mut App) -> Self {
        let num = |v: usize, window: &mut Window, cx: &mut App| cx.new(|cx| InputState::new(window, cx).default_value(v.to_string()));
        Self { index: num(a.index, window, cx), min: num(a.min, window, cx), max: num(a.max, window, cx), label: cx.new(|cx| InputState::new(window, cx).default_value(a.label.clone())), label_index: num(a.label_index, window, cx) }
    }

    /// Read the fields into `a`.
    fn apply(&self, a: &mut CsvAxis, cx: &App) {
        let n = |st: &Entity<InputState>, d: usize| st.read(cx).value().trim().parse().unwrap_or(d);
        a.index = n(&self.index, a.index);
        a.min = n(&self.min, a.min);
        a.max = n(&self.max, a.max);
        a.label = self.label.read(cx).value().to_string();
        a.label_index = n(&self.label_index, a.label_index);
    }
}

/// Open the dialog for variable `i` of the Variable Studio `tab`.
pub fn open(doc: Entity<DocModel>, tab: TabId, i: usize, window: &mut Window, cx: &mut App) {
    let Some(var) = studio(&doc, tab, cx).and_then(|s| s.variables.get(i)).cloned() else { return };
    let imp = Rc::new(RefCell::new(var.import.clone().unwrap_or_default()));
    let name = cx.new(|cx| InputState::new(window, cx).default_value(var.name.clone()));
    let desc = cx.new(|cx| InputState::new(window, cx).default_value(var.description.clone()));
    let conv_on = Rc::new(std::cell::Cell::new(imp.borrow().conversion.is_some()));
    let conv = cx.new(|cx| InputState::new(window, cx).default_value(imp.borrow().conversion.clone().unwrap_or_else(|| "1 in".into())));
    let (row, col) = (Rc::new(AxisFields::new(&imp.borrow().row, window, cx)), Rc::new(AxisFields::new(&imp.borrow().column, window, cx)));
    let open_sections = Rc::new(std::cell::Cell::new((true, true)));
    window.open_dialog(cx, move |dialog, window, cx| {
        let state = imp.borrow().clone();
        let file_name = state.file.and_then(|t| doc.read(cx).session.doc.tab(t)).filter(|t| matches!(t.content, TabContent::File(_))).map(|t| t.name.clone());
        let preview = noshape_model::variables::import_value(&doc.read(cx).session.doc, &state).map(|v| v.to_string()).unwrap_or_else(|_| "?".into());
        let title = format!("#{} = {}", name.read(cx).value(), preview);
        let underline = |st: &Entity<InputState>| gpui_kit::base::input::input_frame(div().flex_1().border_b_1().border_color(noshape_ui::role::border_field()).map(noshape_ui::input_box).child(Input::new(st).appearance(false).h(noshape_ui::text_line(26.)).text_size(noshape_ui::text_step(14.))));
        // The new look: a feature dialog's settings, each under its name.
        let newer = noshape_ui::floating();
        let typed = |label: &'static str, st: &Entity<InputState>| os::param_row(label, os::input_h(Input::new(st).appearance(false).px(noshape_ui::typed_side(3.)), 24.));
        let under = |row: AnyElement| div().w_full().pt(px(noshape_ui::row_gap(0.))).child(row);
        let num_row = |label: &'static str, st: &Entity<InputState>| if newer { typed(label, st) } else { h_flex().h(noshape_ui::item_height(30.)).pl(noshape_ui::spaced(18.)).gap(noshape_ui::between(8.)).child(div().text_size(noshape_ui::text_step(13.33)).text_color(noshape_ui::role::text_secondary()).child(label)).child(div().w(noshape_ui::length::field_xs()).ml_auto().child(Input::new(st).appearance(false).h(noshape_ui::text_line(26.)).text_size(noshape_ui::text_step(14.)).text_right())) };
        let select = |id: &'static str, opts: Vec<String>, cur: usize, set: Rc<dyn Fn(usize)>| os::select_field(id, opts, cur, move |k, w, _| {
            set(k);
            w.refresh();
        });
        let axis_section = |is_row: bool, fields: &Rc<AxisFields>, a: &CsvAxis| {
            let (title, sec_id, label_index_label) = if is_row { ("Row", "imp-row", "Label column index") } else { ("Column", "imp-col", "Label row index") };
            let open = if is_row { open_sections.get().0 } else { open_sections.get().1 };
            let os2 = open_sections.clone();
            let header = h_flex()
                .id(sec_id)
                .when(newer, |d| d.mt(px(noshape_ui::row_gap(0.))))
                .h(noshape_ui::md(32.))
                .gap(noshape_ui::between(6.))
                .when(newer, |d| d.pl(noshape_ui::text_inset()))
                .map(|d| noshape_ui::fold_title(d, noshape_ui::text_inset()))
                .cursor_pointer()
                .child(crate::ui::fold_arrow(open, os::glyph(if open { os::GLYPH_CHEVRON_DOWN } else { os::GLYPH_CHEVRON_RIGHT }, 14., noshape_ui::role::text_primary())))
                .child(div().text_size(noshape_ui::text_step(14.)).when(newer, |d| d.font_weight(noshape_ui::medium())).text_color(noshape_ui::role::text_primary()).child(title))
                .on_click(move |_, w, _| {
                    let (r, c) = os2.get();
                    os2.set(if is_row { (!r, c) } else { (r, !c) });
                    w.refresh();
                });
            let mut body = if newer { v_flex() } else { v_flex().pl(noshape_ui::spaced(10.)).gap(noshape_ui::between(2.)) };
            if open {
                let (i1, i2) = (imp.clone(), imp.clone());
                let access = select(
                    if is_row { "imp-row-access" } else { "imp-col-access" },
                    ACCESS.iter().map(|x| x.0.to_string()).collect(),
                    ACCESS.iter().position(|x| x.1 == a.access).unwrap_or(0),
                    Rc::new(move |k| {
                        let mut s = i1.borrow_mut();
                        let ax = if is_row { &mut s.row } else { &mut s.column };
                        ax.access = ACCESS[k].1;
                    }),
                );
                body = body.child(if newer { os::param_row_plain("Access type", access) } else { div().pl(noshape_ui::spaced(18.)).child(access) });
                match a.access {
                    CsvAccess::ByIndex => body = body.child(num_row("Index (0-based)", &fields.index)),
                    CsvAccess::ByIndexRange => body = body.child(num_row("Min index", &fields.min)).child(num_row("Max index", &fields.max)),
                    CsvAccess::ByLabel => {
                        let i3 = imp.clone();
                        let regex = a.regex;
                        let as_regex = os::checkbox(if is_row { "imp-row-re" } else { "imp-col-re" }, "Regular expression", regex).on_click(move |_, w, _| {
                            let mut s = i3.borrow_mut();
                            let ax = if is_row { &mut s.row } else { &mut s.column };
                            ax.regex = !regex;
                            w.refresh();
                        });
                        body = if newer {
                            body.child(typed("Value", &fields.label)).child(under(as_regex.into_any_element()))
                        } else {
                            body.child(h_flex().h(noshape_ui::md(30.)).pl(noshape_ui::spaced(18.)).gap(noshape_ui::between(8.)).child(div().text_size(noshape_ui::text_step(13.33)).text_color(noshape_ui::role::text_secondary()).child("Value")).child(underline(&fields.label)))
                                .child(div().pl(noshape_ui::spaced(14.)).child(as_regex))
                        };
                    }
                    CsvAccess::All => {}
                }
                let result = select(
                    if is_row { "imp-row-res" } else { "imp-col-res" },
                    RESULTS.iter().map(|x| x.0.to_string()).collect(),
                    RESULTS.iter().position(|x| x.1 == a.result).unwrap_or(0),
                    Rc::new(move |k| {
                        let mut s = i2.borrow_mut();
                        let ax = if is_row { &mut s.row } else { &mut s.column };
                        ax.result = RESULTS[k].1;
                    }),
                );
                body = body.child(if newer {
                    os::param_row_plain("Result type", result)
                } else {
                    h_flex()
                        .h(noshape_ui::md(34.))
                        .pl(noshape_ui::spaced(18.))
                        .gap(noshape_ui::between(8.))
                        .child(div().text_size(noshape_ui::text_step(13.33)).text_color(noshape_ui::role::text_secondary()).child("Result type"))
                        .child(div().w(noshape_ui::length::field_lg()).ml_auto().child(result))
                });
                if a.result == CsvResult::Map {
                    body = body.child(num_row(label_index_label, &fields.label_index));
                }
            }
            v_flex().child(header).child(body)
        };
        let (d1, imp1) = (doc.clone(), imp.clone());
        let file_field = h_flex()
            .id("imp-file")
            .h(noshape_ui::md(34.))
            .px(noshape_ui::spaced(8.))
            .gap(noshape_ui::between(8.))
            .border_1()
            .border_color(noshape_ui::role::border_field())
            .cursor_pointer()
            .rounded(noshape_ui::field_corner(0.))
            .map(|d| noshape_ui::pane_push(d, true))
            .child(os::page_icon(os::GLYPH_DOCUMENT, 18., noshape_ui::role::text_secondary(), cx))
            .child(div().text_size(noshape_ui::text_step(14.)).text_color(if file_name.is_some() { noshape_ui::role::text_primary() } else { noshape_ui::role::text_faint() }).child(file_name.clone().unwrap_or_else(|| "Select CSV file...".into())))
            .on_click(move |_, window, cx| {
                let (doc, imp) = (d1.clone(), imp1.clone());
                crate::file_tab_view::pick_file(d1.clone(), "Select CSV file", &[FileKind::Csv], &["csv"], window, cx, move |f, window, cx| {
                    // The picked (or just imported) CSV file tab.
                    let id = doc.read(cx).session.doc.tabs.iter().find(|t| matches!(&t.content, TabContent::File(x) if *x == f)).map(|t| t.id);
                    imp.borrow_mut().file = id;
                    window.refresh();
                });
            });
        let conv_on2 = conv_on.clone();
        let conversion_on = conv_on.get();
        let conversion = os::checkbox("imp-conv", "Conversion factor", conversion_on).on_click(move |_, w, _| {
            conv_on2.set(!conv_on2.get());
            w.refresh();
        });
        let body = if newer {
            // A low window scrolls the settings under the name and the tabs.
            let above = noshape_ui::form_place_in_window().y + noshape_ui::form_height(noshape_ui::t().size.control + noshape_ui::t().shell.side);
            v_flex()
                .id("imp-settings")
                .shares_rows()
                .max_h(window.viewport_size().height - above)
                .overflow_y_scroll()
                .child(
                    v_flex()
                        .flex_none()
                        .px(px(noshape_ui::side_room(0.)))
                        .pb(px(noshape_ui::side_room(0.)))
                        .child(typed("Name", &name))
                        .child(os::param_row_plain("CSV file", file_field.w_full()))
                        .child(axis_section(true, &row, &state.row))
                        .child(axis_section(false, &col, &state.column))
                        .child(under(conversion.into_any_element()))
                        .when(conversion_on, |d| d.child(under(noshape_ui::param_value(div().w_full()).child(os::input_h(Input::new(&conv).appearance(false).px(noshape_ui::typed_side(3.)), 24.)).into_any_element())))
                        .child(typed("Description", &desc)),
                )
                .into_any_element()
        } else {
            v_flex()
                .shares_rows()
                .p(noshape_ui::spaced(10.))
                .gap(noshape_ui::between(6.))
                .child(h_flex().gap(noshape_ui::between(8.)).child(div().text_size(noshape_ui::text_step(13.33)).text_color(noshape_ui::role::text_secondary()).child("Name")).child(underline(&name)))
                .child(div().text_size(noshape_ui::text_step(13.33)).text_color(noshape_ui::role::text_secondary()).child("CSV file"))
                .child(file_field)
                .child(axis_section(true, &row, &state.row))
                .child(axis_section(false, &col, &state.column))
                .child(conversion)
                .when(conversion_on, |d| d.child(div().pl(noshape_ui::spaced(18.)).child(underline(&conv))))
                .child(h_flex().gap(noshape_ui::between(8.)).child(div().text_size(noshape_ui::text_step(13.33)).text_color(noshape_ui::role::text_secondary()).child("Description")).child(underline(&desc)))
                .into_any_element()
        };
        const WAYS: [&str; 3] = ["Assigned", "Measured", "From import"];
        let tabs = if noshape_ui::floating() {
            div().px(px(noshape_ui::side_room(0.))).pt(noshape_ui::line_room(0.)).child(noshape_ui::form_tabs(WAYS.into_iter().map(|t| noshape_ui::read_tab(div().id(t), t == "From import", None, t))))
        } else {
            h_flex().h(noshape_ui::md(32.)).border_b_1().border_color(noshape_ui::role::border_field()).text_size(noshape_ui::text_step(14.)).children(WAYS.into_iter().map(|t| {
                let on = t == "From import";
                div().flex_1().h_full().flex().items_center().justify_center().text_color(if on { noshape_ui::role::accent_fill() } else { noshape_ui::role::text_primary() }).when(on, |d| d.border_b_2().border_color(noshape_ui::role::accent_fill())).child(t)
            }))
        };
        let (doc2, imp2, row2, col2, name2, desc2, conv2, conv_on3) = (doc.clone(), imp.clone(), row.clone(), col.clone(), name.clone(), desc.clone(), conv.clone(), conv_on.clone());
        let dialog = if newer {
            let accept = os::modal_ok(div().id("imp-ok").map(|d| noshape_ui::accept_box(d, false, false)).cursor_pointer().child(noshape_ui::accept_sign(crate::assets::icon("dialog-ok", 24., cx))));
            let cancel = os::modal_cancel(div().id("imp-cancel").map(|d| noshape_ui::cancel_box(d, true)).cursor_pointer().child(noshape_ui::cancel_sign(crate::assets::icon("dialog-cancel", 24., cx))));
            let place = noshape_ui::form_place_in_window();
            dialog
                .w(noshape_ui::length::pane())
                .margin_left(place.x)
                .margin_top(place.y)
                .overlay(false)
                .gap_0()
                .rounded_none()
                .border_0()
                .bg(noshape_ui::form_fill())
                .map(noshape_ui::form_edge_look)
                .child(noshape_ui::form_header().child(noshape_ui::form_title(div()).min_w_0().truncate().child(title)).child(accept).child(cancel))
        } else {
            dialog.w(noshape_ui::text_width(260.)).title(
                h_flex()
                    .joined()
                    .w_full()
                    .h(noshape_ui::lg(36.))
                    .pl(noshape_ui::spaced(8.))
                    .gap(noshape_ui::between(4.))
                    .child(div().flex_1().min_w_0().truncate().text_size(noshape_ui::text_step(14.)).font_weight(noshape_ui::bold()).text_color(noshape_ui::role::text_primary()).child(title))
                    .child(os::modal_ok(div().id("imp-ok").size(noshape_ui::item_height(36.)).flex().items_center().justify_center().bg(noshape_ui::role::modal_page_accept()).map(|d| noshape_ui::page_accept_box(d, false)).cursor_pointer().child(noshape_ui::accept_sign(gpui_kit::component::Icon::new(gpui_kit::component::IconName::Check).size(noshape_ui::glyph_step(20.)).text_color(noshape_ui::role::text_on_accent())))))
                    .child(os::modal_cancel(div().id("imp-cancel").size(noshape_ui::item_height(36.)).flex().items_center().justify_center().map(noshape_ui::page_cancel_box).cursor_pointer().child(noshape_ui::cancel_sign(os::glyph(os::GLYPH_CLOSE, 18., noshape_ui::role::modal_page_cancel()))))),
            )
        };
        dialog
            .p_0()
            .close_button(false)
            .child(tabs)
            .child(body)
            .when(newer, noshape_ui::form_outline)
            .on_ok(move |_, _, cx| {
                let mut s = imp2.borrow().clone();
                row2.apply(&mut s.row, cx);
                col2.apply(&mut s.column, cx);
                s.conversion = conv_on3.get().then(|| conv2.read(cx).value().trim().to_string()).filter(|c| !c.is_empty());
                let (vname, vdesc) = (name2.read(cx).value().trim().to_string(), desc2.read(cx).value().to_string());
                doc2.update(cx, |d, cx| {
                    d.edit_tab(tab, "Edit variable", cx, |c| {
                        if let TabContent::VariableStudio(vs) = c
                            && let Some(v) = vs.variables.get_mut(i)
                        {
                            if !vname.is_empty() {
                                v.name = vname;
                            }
                            v.description = vdesc;
                            v.kind = Some(VarKind::FromImport);
                            v.import = Some(s);
                        }
                    });
                });
                true
            })
    });
}

fn studio<'a>(doc: &Entity<DocModel>, tab: TabId, cx: &'a App) -> Option<&'a VariableStudio> {
    match &doc.read(cx).session.doc.tab(tab)?.content {
        TabContent::VariableStudio(v) => Some(v),
        _ => None,
    }
}
