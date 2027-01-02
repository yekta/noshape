//! The Reference manager's panel (live 111, 294-296, 604-607, hm1222-framemenu2): 330 x 433 at the top left, the tabs
//! Update to latest | Selective update, "Newer versions available for N documents", a row per document ("V1 ⇨ V2") with a
//! checkbox and its Version graph on Selective update, and Update all / Update selected.

use crate::os_ui::{GLYPH_CLOSE, glyph};
use gpui_kit::component::{Icon, IconName, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use std::rc::Rc;
use std::sync::Arc;

/// What a row's icon says of its reference; a reference to this document's own workspace ("Main ⇨ V1") has none.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ReferenceMark {
    /// A version of this document, not of another one.
    pub own: bool,
    pub newer: bool,
    /// Its assembly's own references are out of date (live hm1227-asm-updnest2).
    pub inside: bool,
}

impl ReferenceMark {
    pub fn tip(self) -> &'static str {
        match (self.inside, self.own, self.newer) {
            (true, ..) => "Instances in assembly have newer versions",
            (_, true, false) => "Versioned reference from current document",
            (_, true, true) => "Versioned reference from current document with newer version",
            (_, false, false) => "Versioned reference from other document",
            (_, false, true) => "Versioned reference from other document with newer version",
        }
    }

    pub fn render(self, row: usize, cx: &App) -> AnyElement {
        let icon = if self.inside { "instances-newer-version" } else if self.newer { "inserted-version-update" } else { "list-versioned" };
        div()
            .id(SharedString::from(format!("rm-mark-{row}")))
            .debug_selector(move || format!("rm-mark-{row}"))
            .flex_none()
            .mr(noshape_ui::spaced(6.))
            .child(crate::assets::icon(icon, 16., cx))
            .tooltip(crate::ui::tooltip(self.tip()))
            .into_any_element()
    }
}

pub struct ReferenceRow {
    pub name: String,
    pub current: String,
    /// What the update moves it to.
    pub to: String,
    pub checked: bool,
    pub mark: Option<ReferenceMark>,
    /// The document's thumbnail (66 x 40 in the row, live 111).
    pub thumbnail: Option<Arc<RenderImage>>,
}

pub struct ReferencePanel {
    /// An update is being made in the background: the button waits.
    pub updating: bool,
    /// 0 Update to latest, 1 Selective update.
    pub tab: u8,
    /// How many documents have a newer version.
    pub newer: usize,
    pub rows: Vec<ReferenceRow>,
    /// The open Version graph in place of the rows (live 295): the document, its versions and the picked one.
    pub graph: Option<(String, Vec<String>, usize)>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ReferenceAct {
    Close,
    Tab(u8),
    Check(usize),
    /// A row's Version graph opened.
    Graph(usize),
    /// The Version graph left without a pick.
    Back,
    Pick(usize),
    Update,
}

pub type OnReference = Rc<dyn Fn(ReferenceAct, &mut Window, &mut App)>;

impl ReferencePanel {
    /// Update all needs a newer version, Update selected a ticked row that changes (live ver-linked-selective-update;
    /// "V2 ⇨ V2" ticked leaves it off, hm1223-refdlg).
    pub fn enabled(&self) -> bool {
        if self.updating {
            return false;
        }
        if self.tab == 0 { self.newer > 0 } else { self.rows.iter().any(|r| r.checked && r.to != r.current) }
    }

    fn info(&self) -> String {
        if self.updating {
            return "Updating…".into();
        }
        format!("Newer versions available for {} document{}", self.newer, if self.newer == 1 { "" } else { "s" })
    }

    /// As live's recorder reads it (ver-linked-selective-update): the tabs, the line, each document's "current ⇨ chosen"
    /// (a checkbox on Selective update), the open Version graph's header and the button's state.
    pub fn state(&self) -> serde_json::Value {
        use serde_json::json;
        let mut fields = vec![json!({ "label": self.info(), "kind": "text", "text": "" })];
        for r in &self.rows {
            let text = format!("{} ⇨ {}", r.current, r.to);
            fields.push(if self.tab == 1 { json!({ "label": r.name, "kind": "boolean", "checked": r.checked, "text": text }) } else { json!({ "label": r.name, "kind": "string", "text": text }) });
        }
        if let Some((name, versions, picked)) = &self.graph {
            fields.push(json!({ "label": name, "kind": "string", "text": versions.get(*picked) }));
        }
        json!({ "title": "Reference manager", "kind": "feature", "tabs": [{ "label": "Update to latest", "selected": self.tab == 0 }, { "label": "Selective update", "selected": self.tab == 1 }], "fields": fields, "error": null, "ok": if self.enabled() { "enabled" } else { "disabled" } })
    }

    pub fn render(self, act: OnReference, cx: &App) -> AnyElement {
        let (tab, enabled, info) = (self.tab, self.enabled(), self.info());
        let on = |a: ReferenceAct| {
            let act = act.clone();
            move |_: &ClickEvent, window: &mut Window, cx: &mut App| act(a, window, cx)
        };
        let tab_button = |id: &'static str, label: &'static str, ix: u8| {
            div()
                .id(id)
                .debug_selector(move || id.into())
                .map(|d| crate::ui_script::mark(d, move || format!("button:{label}")))
                .flex_1()
                .h(noshape_ui::item_height(32.))
                .flex()
                .items_center()
                .justify_center()
                .text_size(noshape_ui::text_step(12.))
                .cursor_pointer()
                .map(|d| if tab == ix { d.font_weight(noshape_ui::medium()).text_color(noshape_ui::role::accent_fill()).border_b_2().border_color(noshape_ui::role::accent_fill()) } else { d.text_color(noshape_ui::role::text_primary()) })
                .map(|d| noshape_ui::pane_tab(d, tab == ix))
                .child(label)
                .on_click(on(ReferenceAct::Tab(ix)))
        };
        let body = match self.graph {
            Some((name, versions, picked)) => {
                let (back, pick) = (act.clone(), act.clone());
                let leave = |act: &OnReference, a: ReferenceAct, window: &mut Window, cx: &mut App| {
                    crate::ui_script::note_list(None);
                    act(a, window, cx);
                };
                let picker = crate::version_picker::version_picker(&name, &versions, picked, move |w, cx| leave(&back, ReferenceAct::Back, w, cx), move |k, w, cx| leave(&pick, ReferenceAct::Pick(k), w, cx), cx);
                div().flex_1().min_h_0().bg(noshape_ui::sheet(noshape_ui::role::surface_panel())).child(picker).into_any_element()
            }
            None => {
                let rows = self.rows.into_iter().enumerate().map(|(i, r)| row(i, r, tab == 1, &on, cx)).collect::<Vec<_>>();
                v_flex()
                    .flex_1()
                    .min_h_0()
                    .bg(noshape_ui::role::surface_panel())
                    .pt(noshape_ui::spaced(6.))
                    .child(
                        h_flex()
                            .h(noshape_ui::item_height(30.))
                            .map(|d| noshape_ui::lined_strip(d, 3.))
                            .when(noshape_ui::floating(), |d| d.pl(noshape_ui::text_inset() - px(noshape_ui::t().tool.icon_room)))
                            .gap(px(noshape_ui::icon_gap(0.)))
                            .map(|d| noshape_ui::line_inside(d, noshape_ui::role::surface_band()))
                            .debug_selector(|| "rm-newer".into())
                            // Live dialog-reference-manager: the two-tone 20 px icon, text right after it.
                            .child(div().debug_selector(|| "rm-newer-icon".into()).child(crate::assets::icon("inserted-version-update", 20., cx)))
                            .child(div().text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_primary()).child(info)),
                    )
                    .child(v_flex().id("rm-rows").flex_1().min_h_0().when(noshape_ui::floating(), |d| d.pt(noshape_ui::room(6.))).overflow_y_scroll().children(rows))
                    .into_any_element()
            }
        };
        let update = if tab == 0 { "Update all" } else { "Update selected" };
        let close = act.clone();
        v_flex()
            .map(|d| noshape_ui::padded(d, 330., 3.))
            .h(noshape_ui::form_height(404.))
            .bg(noshape_ui::role::form_fill())
            .map(noshape_ui::form_edge)
            .child(
                noshape_ui::padded_header(noshape_ui::form_header(), 3.)
                    .child(noshape_ui::form_title(div()).child(div().debug_selector(|| "rm-title".into()).child("Reference manager")))
                    .child(
                        div()
                            .id("rm-close")
                            .debug_selector(|| "rm-close".into())
                            .map(|d| noshape_ui::cancel_box(d, false))
                            .opacity(noshape_ui::whole(0.5))
                            .cursor_pointer()
                            // Bootstrap `btn-close` (live 111: an 11 px ✕).
                            .child(noshape_ui::cancel_sign(glyph(GLYPH_CLOSE, 20., noshape_ui::role::text_strong())))
                            .on_click(move |_, w, cx| {
                                crate::ui_script::note_list(None);
                                close(ReferenceAct::Close, w, cx);
                            }),
                    ),
            )
            .child(
                h_flex()
                    .bg(noshape_ui::role::surface_panel())
                    .border_b_1().border_color(noshape_ui::rule(noshape_ui::role::surface_well()))
                    .map(|d| noshape_ui::first_tabs(d, 3., px(0.)))
                    .child(tab_button("rm-tab-latest", "Update to latest", 0))
                    .child(tab_button("rm-tab-selective", "Selective update", 1)),
            )
            .child(body)
            .child(
                h_flex().h(noshape_ui::text_line(46.)).map(|d| if noshape_ui::floating() { d.mx(noshape_ui::spaced(3.)) } else { d.px(noshape_ui::spaced(5.)) }).justify_end().border_t_1().border_b_1().border_color(noshape_ui::seam(noshape_ui::role::surface_band())).child(
                    div()
                        .id("rm-update")
                        .debug_selector(|| "rm-update".into())
                        .map(|d| crate::ui_script::mark(d, move || format!("button:{update}")))
                        .h(noshape_ui::item_height(34.))
                        .px(noshape_ui::spaced(10.5))
                        .flex()
                        .items_center()
                        .rounded(noshape_ui::corner(5.25))
                        // Disabled: a pale blue, the text still white (live drawing/294).
                        .bg(if enabled { noshape_ui::role::accent_fill() } else { noshape_ui::role::drawing_go_off() })
                        .text_size(noshape_ui::text_step(14.))
                        .text_color(noshape_ui::role::text_on_accent())
                        .map(|d| noshape_ui::page_primary(d, enabled, None))
                        .child(update)
                        .when(enabled, |d| d.cursor_pointer().on_click(on(ReferenceAct::Update))),
                ),
            )
            .child(noshape_ui::padded_help(4., 3.).child(crate::ui::help_sign("References", 15.6, noshape_ui::role::icon_help_strong())))
            .map(noshape_ui::form_outline)
            .into_any_element()
    }
}

/// A document's row: its checkbox and Version graph on Selective update.
fn row<F: Fn(&ClickEvent, &mut Window, &mut App) + 'static>(i: usize, r: ReferenceRow, selective: bool, on: &impl Fn(ReferenceAct) -> F, cx: &App) -> AnyElement {
    let (box_name, graph_name) = (r.name.clone(), r.name.clone());
    let new = noshape_ui::floating();
    h_flex()
        .id(SharedString::from(format!("rm-row-{i}")))
        .h(noshape_ui::lg(40.))
        .when(!new, |d| d.my(noshape_ui::spaced(2.)))
        .flex_none()
        .map(|d| noshape_ui::picture_row(d, 3., selective))
        .when(new && selective, |d| d.on_click(on(ReferenceAct::Check(i))))
        .debug_selector(move || format!("rm-row-{i}"))
        .when(selective, |d| {
            d.child(
                div().w(noshape_ui::text_width(19.)).pl(noshape_ui::spaced(4.)).child(
                    div()
                        .id(SharedString::from(format!("rm-check-{i}")))
                        .debug_selector(move || format!("rm-check-{i}"))
                        .map(|e| crate::ui_script::mark(e, || format!("checkbox:{box_name}")))
                        .size(noshape_ui::text_width(13.))
                        .rounded(noshape_ui::corner(2.))
                        .border_1()
                        .border_color(noshape_ui::role::border_tick_off())
                        .bg(if r.checked { noshape_ui::role::accent_fill() } else { noshape_ui::role::surface_panel() })
                        .when(r.checked, |d| d.child(Icon::new(IconName::Check).size(noshape_ui::length::glyph_xs()).text_color(noshape_ui::check_ink(noshape_ui::role::text_on_accent()))))
                        .map(|d| noshape_ui::check_frame(d, r.checked))
                        .when(!new, |d| d.on_click(on(ReferenceAct::Check(i)))),
                ),
            )
        })
        .child(div().w(noshape_ui::length::picture_width()).h(noshape_ui::length::picture_height()).px(noshape_ui::spaced(2.)).flex_none().flex().items_center().justify_center().child(match r.thumbnail {
            Some(image) => img(image).w(noshape_ui::length::picture_width() - noshape_ui::spaced(4.)).h(noshape_ui::length::picture_height()).object_fit(ObjectFit::Contain).into_any_element(),
            None => crate::assets::icon("document", 32., cx).into_any_element(),
        }))
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .pl(noshape_ui::spaced(4.))
                .child(div().text_size(noshape_ui::text_step(14.67)).font_weight(noshape_ui::medium()).text_color(noshape_ui::role::text_primary()).truncate().child(crate::ui::user_text(r.name)))
                .child(div().text_size(noshape_ui::text_step(12.)).opacity(noshape_ui::muted(0.5)).text_color(noshape_ui::role::text_primary()).truncate().child(format!("{} ⇨ {}", r.current, r.to))),
        )
        .children(r.mark.map(|m| m.render(i, cx)))
        .when(selective, |d| {
            let graph = on(ReferenceAct::Graph(i));
            d.child(
                div()
                    .id(SharedString::from(format!("rm-graph-{i}")))
                    .debug_selector(move || format!("rm-graph-{i}"))
                    .map(|e| crate::ui_script::mark(e, || format!("button:Version graph:{graph_name}")))
                    .when(!new, |d| d.mr(noshape_ui::spaced(21.)))
                    .size(noshape_ui::item_height(30.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(noshape_ui::t().radius.control))
                    .border_1()
                    .border_color(noshape_ui::role::border_control())
                    .cursor_pointer()
                    .map(|d| noshape_ui::pane_push(d, true))
                    .tooltip(crate::ui::tooltip("Version graph"))
                    .child(crate::ui::glyph("version-graph", 20., noshape_ui::role::text_primary()))
                    .on_click(move |e, window, cx| {
                        if new {
                            cx.stop_propagation();
                        }
                        graph(e, window, cx);
                    }),
            )
        })
        .into_any_element()
}
