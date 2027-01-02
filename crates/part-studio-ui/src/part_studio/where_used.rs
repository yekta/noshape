//! A part's Where used… (Parts list menu; live2 11-14, feel/whereused.json, feel/whereused/*.png): a 380 px left panel
//! "Where used" ×: the part and a version selector, then "Results:" with Refresh and the version filter, one row per
//! assembly, drawing or Derived feature using it (another document's prefixed ↳), its version and state. Live lists
//! versions only and only for company documents; ours searches this document's workspace ("Main") too and the
//! documents on this computer (`noshape_ops::where_used`).

use super::PartStudioView;
use crate::os_menu::OsContextMenuExt as _;
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use noshape_model::reference::BodyId;
use noshape_ops::where_used::Use;

/// Live's filter of the results.
pub const FILTERS: [&str; 4] = ["Latest revision", "All revisions", "Latest versions", "All versions"];

pub struct WhereUsedPanel {
    pub body: BodyId,
    pub part: String,
    /// The search's result (None while it runs).
    pub uses: Option<Vec<Use>>,
    /// The version shown ("Main" or a version's name) and the filter (an index of [`FILTERS`]).
    pub version: String,
    pub filter: usize,
    pub selected: Option<usize>,
    version_open: bool,
    filter_open: bool,
    _task: Option<Task<()>>,
}

impl WhereUsedPanel {
    /// The versions offered: Main, then each version a use pins.
    pub fn versions(&self) -> Vec<String> {
        let mut v = vec!["Main".to_string()];
        for u in self.uses.iter().flatten() {
            if !v.contains(&u.version) {
                v.push(u.version.clone());
            }
        }
        v
    }

    /// The uses of the version shown.
    pub fn shown(&self) -> Vec<&Use> {
        self.uses.iter().flatten().filter(|u| u.version == self.version).collect()
    }
}

impl PartStudioView {
    /// Parts list › Where used…: the panel, and the search run off the UI thread.
    /// The part's Where used panel, from another tab (an assembly instance's Where used for <part>…).
    pub fn show_where_used(&mut self, body: BodyId, cx: &mut Context<Self>) {
        self.select_part(body.clone(), cx);
        self.open_where_used(body, cx);
    }

    pub(super) fn open_where_used(&mut self, body: BodyId, cx: &mut Context<Self>) {
        let part = self.display.body(&body).map(|b| b.name.clone()).unwrap_or_default();
        self.ui.where_used = Some(WhereUsedPanel { body: body.clone(), part, uses: None, version: "Main".into(), filter: 3, selected: None, version_open: false, filter_open: false, _task: None });
        self.refresh_where_used(cx);
    }

    /// (Re)run the search (the panel's Refresh).
    fn refresh_where_used(&mut self, cx: &mut Context<Self>) {
        let Some(body) = self.ui.where_used.as_ref().map(|w| w.body.clone()) else { return };
        let (doc, name, path) = {
            let d = self.doc.read(cx);
            (d.session.doc.clone(), d.session.name(), d.session.path.clone())
        };
        let others = crate::part_studio_hooks::other_documents(&path);
        let tab = self.tab;
        let task = cx.spawn(async move |this, cx| {
            let uses = cx.background_spawn(async move { noshape_ops::where_used::where_used(&doc, &name, &path, tab, &body, &others) }).await;
            let _ = this.update(cx, |this, cx| {
                if let Some(w) = &mut this.ui.where_used {
                    w.uses = Some(uses);
                    w.selected = None;
                }
                cx.notify();
            });
        });
        if let Some(w) = &mut self.ui.where_used {
            w.uses = None;
            w._task = Some(task);
        }
        cx.notify();
    }

    pub(super) fn render_where_used(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let w = self.ui.where_used.as_ref()?;
        let (part, version, filter, selected) = (w.part.clone(), w.version.clone(), w.filter, w.selected);
        let (versions, version_open, filter_open) = (w.versions(), w.version_open, w.filter_open);
        let loading = w.uses.is_none();
        let rows: Vec<Use> = w.shown().into_iter().cloned().collect();
        let used_anywhere = w.uses.as_ref().is_some_and(|u| !u.is_empty());
        let me = self.doc.read(cx).session.path.clone();
        let menu_list = |id: &'static str, items: Vec<String>, current: usize, pick: fn(&mut PartStudioView, usize), cx: &mut Context<Self>| {
            // Deferred: the rows below would paint over it.
            let list = v_flex().id(id).occlude().min_w(noshape_ui::text_width(160.)).py(noshape_ui::spaced(4.)).bg(noshape_ui::role::surface_panel()).border_1().border_color(noshape_ui::role::border_subtle()).shadow(noshape_ui::menu_shadow()).map(noshape_ui::page_menu).children(items.into_iter().enumerate().map(|(i, t)| {
                div()
                    .id(SharedString::from(format!("{id}-{i}")))
                    .px(noshape_ui::spaced(10.))
                    .h(noshape_ui::md(24.))
                    .flex()
                    .items_center()
                    .text_size(noshape_ui::text_step(12.))
                    .when(i == current, |d| d.font_weight(noshape_ui::medium()))
                    .map(noshape_ui::menu_row)
                    .hover(|d| d.bg(noshape_ui::role::state_hover()))
                    .cursor_pointer()
                    .child(t)
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        pick(this, i);
                        cx.notify();
                    }))
            }));
            crate::ui::popup_under(26.).child(deferred(anchored().snap_to_window_with_margin(noshape_ui::window_room()).child(list)).with_priority(1))
        };
        let mut body = v_flex().flex_1().min_h_0().px(px(noshape_ui::padded_side(10., 4.))).pt(noshape_ui::spaced(8.)).gap(noshape_ui::between(6.));
        // The part and the version selector.
        let current = versions.iter().position(|v| *v == version).unwrap_or(0);
        body = body.child(
            h_flex()
                .pl(noshape_ui::text_inset())
                .gap(noshape_ui::between(8.))
                .child(div().debug_selector(|| "wu-part".into()).child(crate::assets::icon("part", 16., cx)))
                .child(div().flex_1().truncate().text_size(noshape_ui::text_step(13.)).font_weight(noshape_ui::medium()).child(part.clone()))
                .child(
                    div()
                        .id("wu-version")
                        .debug_selector(|| "wu-version".into())
                        .relative()
                        .h(noshape_ui::md(24.))
                        .pl(noshape_ui::field_side(8.))
                        .pr(noshape_ui::spaced(8.))
                        .flex()
                        .items_center()
                        .gap(noshape_ui::between(4.))
                        .border_1()
                        .border_color(noshape_ui::role::border_subtle())
                        .map(noshape_ui::input_box)
                        .map(|d| noshape_ui::answering(d, version_open))
                        .text_size(noshape_ui::text_step(12.))
                        .cursor_pointer()
                        .child(div().debug_selector(|| "wu-version-words".into()).child(version.clone()))
                        .child(crate::ui::menu_arrow("ui-select-caret", 8., noshape_ui::role::text_mark()))
                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            if let Some(w) = &mut this.ui.where_used {
                                w.version_open = !w.version_open;
                            }
                            cx.notify();
                        }))
                        .when(version_open, |d| {
                            d.child(menu_list("wu-versions", versions.clone(), current, |this, i| {
                                if let Some(w) = &mut this.ui.where_used {
                                    w.version = w.versions().get(i).cloned().unwrap_or_else(|| "Main".into());
                                    w.version_open = false;
                                    w.selected = None;
                                }
                            }, cx))
                        }),
                ),
        );
        if loading {
            body = body.child(noshape_ui::empty_line(div().text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_secondary())).child("Searching…"));
        } else if !used_anywhere {
            // Live: the part used nowhere.
            body = body.child(div().px(noshape_ui::text_inset()).text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_secondary()).child(format!("{part} is not used in any versions.")));
        } else {
            body = body.child(
                h_flex()
                    .when(noshape_ui::floating(), |d| d.pl(noshape_ui::text_inset()))
                    .joined()
                    .gap(noshape_ui::between(6.))
                    .child(noshape_ui::name_beside(div(), noshape_ui::between(6.)).text_size(noshape_ui::text_step(12.)).font_weight(noshape_ui::medium()).debug_selector(|| "wu-results-name".into()).child("Results:"))
                    .child(div().id("wu-refresh").cursor_pointer().map(noshape_ui::quiet_icon).child(crate::ui::glyph("refresh", 14., noshape_ui::role::text_secondary())).tooltip(crate::ui::tooltip("Refresh")).on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.refresh_where_used(cx))))
                    .child(div().flex_1())
                    .child(
                        div()
                            .id("wu-filter")
                            .relative()
                            .h(noshape_ui::md(24.))
                            .px(noshape_ui::spaced(8.))
                            .flex()
                            .items_center()
                            .gap(noshape_ui::between(4.))
                            .text_size(noshape_ui::text_step(12.))
                            .cursor_pointer()
                            .map(noshape_ui::quiet_box)
                            .child(FILTERS[filter])
                            .child(crate::ui::menu_arrow("ui-select-caret", 8., noshape_ui::role::text_mark()))
                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                if let Some(w) = &mut this.ui.where_used {
                                    w.filter_open = !w.filter_open;
                                }
                                cx.notify();
                            }))
                            .when(filter_open, |d| {
                                d.child(menu_list("wu-filters", FILTERS.map(String::from).to_vec(), filter, |this, i| {
                                    if let Some(w) = &mut this.ui.where_used {
                                        w.filter = i;
                                        w.filter_open = false;
                                    }
                                }, cx))
                            }),
                    ),
            );
            let mut list = v_flex().joined().gap(noshape_ui::inset(6.));
            for (i, u) in rows.iter().enumerate() {
                let other = noshape_ops::doc_library::canonical(&u.path) != noshape_ops::doc_library::canonical(&me);
                let icon = match u.kind {
                    "assembly" => "tab-assembly",
                    "drawing" => "tab-drawing",
                    _ => "tab-part-studio",
                };
                let tip = format!("{} -> {}", u.document, u.element);
                let open = u.path.clone();
                list = list.child(
                    h_flex()
                        .id(SharedString::from(format!("wu-row-{i}")))
                        .h(noshape_ui::md(28.))
                        .px(noshape_ui::spaced(4.))
                        .joined()
                        .gap(noshape_ui::between(6.))
                        .text_size(noshape_ui::text_step(12.))
                        .when(selected == Some(i), |d| noshape_ui::chosen_row(d, noshape_ui::role::state_selected()))
                        .map(noshape_ui::list_item)
                        .map(|d| noshape_ui::hovered_row(d, selected == Some(i), noshape_ui::role::state_hover()))
                        .cursor_pointer()
                        .when(other, |d| d.child(div().text_color(noshape_ui::role::text_secondary()).child("↳")))
                        .child(crate::assets::icon(icon, 16., cx))
                        .child(div().flex_1().truncate().child(u.element.clone()))
                        .child(div().text_color(noshape_ui::role::text_secondary()).child(u.version.clone()))
                        .child(div().px(noshape_ui::spaced(6.)).rounded(noshape_ui::round()).bg(noshape_ui::role::part_studio_in_progress()).text_size(noshape_ui::text_step(11.)).map(noshape_ui::page_badge).child("In progress"))
                        .tooltip(crate::ui::tooltip(tip))
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            if let Some(w) = &mut this.ui.where_used {
                                w.selected = Some(i);
                            }
                            cx.notify();
                        }))
                        .os_context_menu({
                            let view = cx.entity();
                            move |menu, _, _| {
                                let (v, path) = (view.clone(), open.clone());
                                menu.item(crate::os_menu::OsMenuItem::new("Open in new browser tab").on_click(move |_, _, cx| {
                                    v.update(cx, |this, cx| this.open_linked_document(path.clone(), cx));
                                }))
                            }
                        }),
                );
            }
            body = body.child(list);
        }
        Some(
            v_flex()
                .id("where-used")
                .debug_selector(|| "where-used".into())
                .occlude()
                .absolute()
                .left(noshape_ui::spaced(40.))
                .top_0()
                .bottom_0()
                .map(|d| noshape_ui::padded(d, 380., 4.))
                .bg(noshape_ui::role::form_fill())
                .map(noshape_ui::form_edge)
                .text_color(noshape_ui::role::text_primary())
                .child(
                    noshape_ui::padded_header(noshape_ui::form_header(), 4.)
                        .child(noshape_ui::form_title(div()).pl(noshape_ui::inset(2.)).child("Where used"))
                        .child(
                            div()
                                .id("wu-close")
                                .map(|d| noshape_ui::cancel_box(d, false))
                                .cursor_pointer()
                                .child(noshape_ui::cancel_sign(crate::ui::glyph("close", 12., noshape_ui::role::text_secondary())))
                                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                    this.ui.where_used = None;
                                    cx.notify();
                                })),
                        ),
                )
                .child(body)
                .into_any_element(),
        )
    }
}
