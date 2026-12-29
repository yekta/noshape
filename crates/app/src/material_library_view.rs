//! Material Library tab (help image custom-mat-library-1): the blue
//! "To edit this material library:" box with Download sample, then the
//! table titled with the tab name: Filter by name; # | Category | Name ▴▾ |
//! Density with a unit select. Tab menu Update… / Export… (workspace)
//! read and write the CSV ([`update`], [`export`]).

use crate::doc_model::{DocEvent, DocModel};
use crate::os_ui as os;
use crate::theme::p;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::{WindowExt as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use noshape_model::TabContent;
use noshape_model::document::TabId;
use noshape_model::material_library::{DENSITY_UNITS, LibraryMaterial, MaterialLibrary};
use std::cell::Cell;
use std::rc::Rc;

pub struct MaterialLibraryView {
    tab: TabId,
    doc: Entity<DocModel>,
    filter: Entity<InputState>,
    /// Index into `DENSITY_UNITS` of the Density column.
    unit: Rc<Cell<usize>>,
    /// Name column sort: None, ascending, descending.
    sort: Option<bool>,
    focus: FocusHandle,
    _subs: Vec<Subscription>,
}

impl Focusable for MaterialLibraryView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl MaterialLibraryView {
    pub fn new(doc: Entity<DocModel>, tab: TabId, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let filter = cx.new(|cx| InputState::new(window, cx).select_on_focus(false).revert_on_escape(false).placeholder("Filter by name"));
        let subs = vec![
            cx.subscribe_in(&doc, window, |_: &mut Self, _, _: &DocEvent, _, cx| cx.notify()),
            cx.subscribe_in(&filter, window, |_: &mut Self, _, ev: &InputEvent, _, cx| {
                if matches!(ev, InputEvent::Change) {
                    cx.notify();
                }
            }),
        ];
        Self { tab, doc, filter, unit: Rc::new(Cell::new(0)), sort: None, focus: cx.focus_handle(), _subs: subs }
    }

    fn library<'a>(&self, cx: &'a App) -> Option<&'a MaterialLibrary> {
        match &self.doc.read(cx).session.doc.tab(self.tab)?.content {
            TabContent::MaterialLibrary(l) => Some(l),
            _ => None,
        }
    }
}

/// Tab › Export…: the library as a CSV file.
pub fn export(doc: Entity<DocModel>, tab: TabId, window: &mut Window, cx: &mut App) {
    let d = &doc.read(cx).session.doc;
    let Some(t) = d.tab(tab) else { return };
    let TabContent::MaterialLibrary(lib) = &t.content else { return };
    let (csv, name) = (lib.to_csv(), t.name.clone());
    crate::files::request_save_path("Export", format!("{name}.csv"), "csv", window, cx, move |path, cx| {
        if let Err(e) = std::fs::write(&path, csv) {
            doc.update(cx, |_, cx| cx.emit(DocEvent::Error(format!("Export failed: {e}"))));
        }
    });
}

/// Tab › Update…: choose a CSV file, show its contents (OK / Cancel), then
/// replace the library with it.
pub fn update(doc: Entity<DocModel>, tab: TabId, window: &mut Window, cx: &mut App) {
    let handle = window.window_handle();
    crate::files::request_open_path("Update", "CSV files", &["csv"], window, cx, move |path, cx| {
        let parsed = std::fs::read_to_string(&path).map_err(|e| e.to_string()).and_then(|t| MaterialLibrary::from_csv(&t));
        // The in-app prompt calls back inside its window's update: open the
        // contents dialog once that (and the prompt) is done.
        cx.defer(move |cx| match parsed {
            Err(e) => doc.update(cx, |_, cx| cx.emit(DocEvent::Error(format!("Could not read the material library: {e}")))),
            Ok(lib) => {
                let _ = handle.update(cx, |_, window, cx| confirm(doc.clone(), tab, lib, window, cx));
            }
        });
    });
}

/// The file contents (help image custom-mat-library-2): every column, OK / Cancel.
fn confirm(doc: Entity<DocModel>, tab: TabId, lib: MaterialLibrary, window: &mut Window, cx: &mut App) {
    window.open_dialog(cx, move |dialog, _, cx| {
        let pal = p();
        let header: Vec<String> = ["Category", "Name", "Density [kg/m^3]"].iter().map(|s| s.to_string()).chain(lib.extra_columns.iter().cloned()).collect();
        let cell = |t: String, bold: bool| preview_cell(div()).py(noshape_ui::spaced(4.)).text_size(noshape_ui::text_step(14.)).text_color(pal.text).when(bold, |d| d.font_weight(noshape_ui::bold())).child(t);
        let head = h_flex().items_end().children(header.into_iter().map(|h| cell(h, true)));
        let rows = lib.materials.iter().map(|m| {
            h_flex().items_start().child(cell(m.category.clone(), false)).child(cell(m.name.clone(), false)).child(cell(format!("{}", m.density), false)).children(m.extra.iter().map(|e| cell(e.clone(), false)))
        });
        let (doc, lib2) = (doc.clone(), lib.clone());
        os::modal(dialog, "Update", 680.)
            .child(os::modal_body().child(div().id("ml-preview").max_h(noshape_ui::text_line(420.)).overflow_scroll().child(v_flex().child(head).children(rows))))
            .footer(os::modal_footer().child(os::modal_ok(os::primary_button("ok", "OK"))).child(os::modal_cancel(os::cancel_button("cancel", "Cancel", cx))))
            .on_ok(move |_, _, cx| {
                let lib = lib2.clone();
                doc.update(cx, |d, cx| {
                    d.edit_tab(tab, noshape_ops::appearance::UPDATE_MATERIAL_LIBRARY, cx, move |c| {
                        if let TabContent::MaterialLibrary(l) = c {
                            *l = lib;
                        }
                    });
                });
                true
            })
    });
}

/// The room at the sides of the page's boxes and cells: one and the same in the new look, `own` in Classic.
fn room(own: f32) -> Pixels {
    noshape_ui::spaced(if noshape_ui::floating() { 12. } else { own })
}

/// A cell of Update's table. The new look starts the first column under the title and shares the dialog's width out.
fn preview_cell(cell: Div) -> Div {
    let least = noshape_ui::text_width(110.);
    if noshape_ui::floating() { cell.flex_1().min_w(least).pr(noshape_ui::spaced(12.)) } else { cell.w(least).flex_none().px(noshape_ui::spaced(5.)) }
}

impl Render for MaterialLibraryView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let pal = p();
        let name = self.doc.read(cx).session.doc.tab(self.tab).map(|t| t.name.clone()).unwrap_or_default();
        let q = self.filter.read(cx).value().trim().to_lowercase();
        let (_, per_unit) = DENSITY_UNITS[self.unit.get().min(DENSITY_UNITS.len() - 1)];
        let mut mats: Vec<LibraryMaterial> = self.library(cx).map(|l| l.materials.clone()).unwrap_or_default();
        mats.retain(|m| q.is_empty() || m.name.to_lowercase().contains(&q) || m.category.to_lowercase().contains(&q));
        if let Some(asc) = self.sort {
            mats.sort_by_key(|m| m.name.to_lowercase());
            if !asc {
                mats.reverse();
            }
        }
        let (doc, sample_doc) = (self.doc.clone(), self.doc.clone());
        let bullet = |t: AnyElement| h_flex().items_start().gap(noshape_ui::between(8.)).child("•").child(t);
        let link = |id: &'static str, t: &'static str| div().id(id).text_color(noshape_ui::role::text_action()).underline().cursor_pointer().child(t);
        // Live's recorder reads the box as the page's message (doc-plus-create-material-library).
        let info = v_flex()
            .map(|d| noshape_app_core::ui_script::mark_message(d, || INFO_TEXT.into()))
            .px(room(14.))
            .pt(noshape_ui::spaced(12.))
            .pb(room(14.))
            .rounded(px(noshape_ui::t().radius.control))
            .bg(pal.info_fill)
            .border_1()
            .border_color(pal.info_outline)
            .text_size(noshape_ui::text_step(14.))
            .text_color(pal.info_text)
            .map(noshape_ui::note_box)
            .joined()
            .gap(noshape_ui::between(2.))
            .child("To edit this material library:")
            .child(v_flex().pl(noshape_ui::spaced(12.)).child(bullet(div().child("Right-click the tab and choose Export to get a CSV file, or download a sample.").into_any_element())).child(bullet(div().child("Add, change or remove materials in the file, then save it.").into_any_element())).child(bullet(div().child("Right-click the tab again, choose Update and pick your file.").into_any_element())).child(bullet(
                h_flex()
                    .child(link("ml-version", "Create a version").on_click(move |_, window, cx| crate::history_panel::open_create_version_in(doc.clone(), window, cx)))
                    .child("\u{a0}of this document to make this material library available for use.")
                    .into_any_element(),
            )))
            .child(
                h_flex()
                    .pt(noshape_ui::spaced(24.))
                    .child(div().flex_1().font_weight(noshape_ui::semibold()).child(link("ml-learn", "Learn more about custom materials").on_click(|_, _, cx| noshape_app_core::help::open("Custom materials", cx))))
                    .child(os::primary_button("ml-sample", "Download sample").on_click(move |_, window, cx| {
                        let doc = sample_doc.clone();
                        let csv = MaterialLibrary::sample().to_csv();
                        crate::files::request_save_path("Download sample", "Material library sample.csv".into(), "csv", window, cx, move |path, cx| {
                            if let Err(e) = std::fs::write(&path, csv) {
                                doc.update(cx, |_, cx| cx.emit(DocEvent::Error(format!("Could not save the sample: {e}"))));
                            }
                        });
                    })),
            );
        let unit_cell = div().w(noshape_ui::text_width(90.)).child(os::select_field("ml-unit", DENSITY_UNITS.iter().map(|u| u.0.to_string()).collect(), self.unit.get(), {
            let u = self.unit.clone();
            move |i, window, _| {
                u.set(i);
                window.refresh();
            }
        }));
        let th = |w: Option<f32>| {
            let d = h_flex().h(noshape_ui::lg(38.)).px(room(10.)).border_r_1().border_color(noshape_ui::rule(noshape_ui::role::border_control())).text_size(noshape_ui::text_step(14.)).font_weight(noshape_ui::semibold()).text_color(pal.text);
            match w {
                Some(w) => d.w(px(w)).flex_none(),
                None => d.flex_1(),
            }
        };
        let sort = self.sort;
        let header = h_flex()
            .border_t_1()
            .border_color(noshape_ui::rule(noshape_ui::role::border_control()))
            .bg(noshape_ui::sheet(noshape_ui::role::surface_panel()))
            .child(th(Some(64.)).child("#"))
            .child(th(Some(130.)).child("Category"))
            .child(
                th(None)
                    .id("ml-sort")
                    .cursor_pointer()
                    .child(div().flex_1().child("Name"))
                    .child(crate::ui::sort_mark(sort.map(|up| !up), os::glyph(if sort == Some(false) { os::GLYPH_CARET } else { os::GLYPH_CARET_UP }, 8., if sort.is_some() { pal.text } else { pal.text_faint })))
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.sort = match this.sort {
                            None => Some(true),
                            Some(true) => Some(false),
                            Some(false) => None,
                        };
                        cx.notify();
                    })),
            )
            .child(th(Some(170.)).border_r_0().gap(noshape_ui::between(8.)).child(div().flex_1().child("Density")).child(unit_cell));
        let rows = mats.iter().enumerate().map(|(i, m)| {
            let td = |w: Option<f32>, t: String| {
                let d = div().h(noshape_ui::item_height(34.)).px(room(10.)).flex().items_center().text_size(noshape_ui::text_step(14.)).text_color(pal.text).truncate().child(t);
                match w {
                    Some(w) => d.w(px(w)).flex_none(),
                    None => d.flex_1().min_w_0(),
                }
            };
            h_flex()
                .border_t_1()
                .border_color(noshape_ui::rule(noshape_ui::role::border_divider()))
                .child(td(Some(64.), (i + 1).to_string()))
                .child(td(Some(130.), m.category.clone()))
                .child(td(None, m.name.clone()))
                .child(td(Some(170.), format!("{}", (m.density / per_unit * 1e4).round() / 1e4)))
        });
        let table = v_flex()
            .border_1()
            .border_color(noshape_ui::role::border_control())
            .map(noshape_ui::page_frame)
            .child(
                h_flex()
                    .h(noshape_ui::lg(36.))
                    .px(room(6.))
                    .bg(noshape_ui::role::surface_band())
                    .map(|d| noshape_ui::table_title(d, noshape_ui::rule(noshape_ui::role::border_control())))
                    .child(div().flex_1().text_size(noshape_ui::text_step(16.)).text_color(pal.text).child(crate::ui::user_text(name)))
                    .child(div().w(noshape_ui::text_width(170.)).child(noshape_ui::page_input(Input::new(&self.filter).h(noshape_ui::item_height(if noshape_ui::floating() { 32. } else { 26. })).text_size(noshape_ui::text_step(14.)), false))),
            )
            .child(header)
            .children(rows);
        let page = div()
            .id("material-library")
            .size_full()
            .track_focus(&self.focus)
            .bg(noshape_ui::sheet(noshape_ui::role::surface_panel()))
            .overflow_y_scroll()
            .child(v_flex().w(noshape_ui::text_width(660.)).mx_auto().pt(noshape_ui::spaced(48.)).pb(noshape_ui::spaced(40.)).gap(room(14.)).child(info).child(table));
        noshape_ui::file_sheet(page.into_any_element())
    }
}

/// The info box's text as live's recorder reads it (its bullets, links and button in a line).
const INFO_TEXT: &str = "To edit this material library: Right-click the tab and choose Export to get a CSV file, or download a sample. Add, change or remove materials in the file, then save it. Right-click the tab again, choose Update and pick your file. Create a version of this document to make this material library available for use. Learn more about custom materials Download sample";
