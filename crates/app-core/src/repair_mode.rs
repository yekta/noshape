//! Versions and history › Repair / View in repair (help "Repairing", live
//! document/rp-900–914, dom/ui2-repair-panel.html): a Part Studio shown as
//! it was at a history entry, in a 567 px panel docked right of the
//! graphics, to repair references broken since.
//! - the history header's wrench "Repair" toggles a picking mode (banner
//!   "Select a history entry to repair this Part Studio"); the next entry
//!   clicked opens in Repair ([`picking`], [`toggle_picking`]);
//! - change and version rows have "View in repair" ([`open`]);
//! - the panel ([`render_panel`]): blue "Repair" title, a pill "Viewing
//!   <entry>" with ↗ and ?, the view-only graphics (part-studio-ui's repair_view.rs: [`document`] regenerated,
//!   following the main camera while [`synchronized`]), and
//!   the "Synchronize view" toggle at the bottom left;
//! - the Part Studio's right strip gains the wrench "Repair panel", which
//!   closes it ([`close`]).
//!
//! The state is per document window (a global keyed by the DocModel).

use crate::doc_model::{DocEvent, DocModel};
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use noshape_model::document::Document;
use noshape_store::MicroversionId;
use std::collections::HashMap;
use std::sync::Arc;

/// The panel's width (live rp-906).
pub const PANEL_W: f32 = 567.;

pub struct RepairSession {
    pub mv: MicroversionId,
    /// "V2", or "Main :: Insert new tab : ui iso" for a change.
    pub label: String,
    pub doc: Arc<Document>,
    pub synchronized: bool,
}

#[derive(Default)]
struct State {
    sessions: HashMap<EntityId, RepairSession>,
    picking: HashMap<EntityId, bool>,
}
impl Global for State {}

fn changed(doc: &Entity<DocModel>, cx: &mut App) {
    doc.update(cx, |_, cx| cx.notify());
    cx.refresh_windows();
}

/// View in repair: the document at `mv` in the Repair panel.
pub fn open(doc: &Entity<DocModel>, mv: MicroversionId, label: String, cx: &mut App) -> anyhow::Result<()> {
    let at = {
        let s = &doc.read(cx).session;
        Document::from_blobs(&s.store.read_all(mv)?)?
    };
    let st = cx.default_global::<State>();
    st.picking.remove(&doc.entity_id());
    st.sessions.insert(doc.entity_id(), RepairSession { mv, label, doc: Arc::new(at), synchronized: true });
    changed(doc, cx);
    Ok(())
}

/// The strip's "Repair panel" wrench: close the panel.
pub fn close(doc: &Entity<DocModel>, cx: &mut App) {
    if cx.default_global::<State>().sessions.remove(&doc.entity_id()).is_some() {
        changed(doc, cx);
    }
}

pub fn is_open(doc: &Entity<DocModel>, cx: &App) -> bool {
    cx.try_global::<State>().is_some_and(|s| s.sessions.contains_key(&doc.entity_id()))
}

/// The history header's wrench: picking a history entry to repair from.
pub fn picking(doc: &Entity<DocModel>, cx: &App) -> bool {
    cx.try_global::<State>().and_then(|s| s.picking.get(&doc.entity_id())).copied().unwrap_or(false)
}

pub fn toggle_picking(doc: &Entity<DocModel>, cx: &mut App) {
    let st = cx.default_global::<State>();
    let on = st.picking.get(&doc.entity_id()).copied().unwrap_or(false);
    st.picking.insert(doc.entity_id(), !on);
    changed(doc, cx);
}

/// The document as it was at the repaired entry (the panel's graphics: part-studio-ui repair_view.rs).
pub fn document(doc: &Entity<DocModel>, cx: &App) -> Option<Arc<Document>> {
    cx.try_global::<State>().and_then(|s| s.sessions.get(&doc.entity_id())).map(|s| s.doc.clone())
}

/// Whether the repair view follows the main camera ("Synchronize view", on
/// by default).
pub fn synchronized(doc: &Entity<DocModel>, cx: &App) -> bool {
    cx.try_global::<State>().and_then(|s| s.sessions.get(&doc.entity_id())).is_some_and(|s| s.synchronized)
}

/// The panel's chrome (live rp-906): title, the "Viewing …" pill and the
/// sync toggle around `graphics` (the view-only graphics).
pub fn render_panel(doc: &Entity<DocModel>, graphics: Option<AnyElement>, cx: &App) -> Option<AnyElement> {
    let s = cx.try_global::<State>()?.sessions.get(&doc.entity_id())?;
    let sync = s.synchronized;
    let d = doc.clone();
    let floating = noshape_ui::floating();
    let viewing = |bar: Div| {
        bar.gap(noshape_ui::after_name(10.))
            .text_size(noshape_ui::text_step(14.))
            .text_color(noshape_ui::role::text_primary())
            .child(format!("Viewing {}", s.label))
            .child({
                // The entry in a window of its own, read-only (as a version row's Open in new
                // browser tab).
                let (open_doc, mv) = (doc.clone(), s.mv);
                div()
                    .id("repair-new-tab")
                    .map(|d| crate::ui_script::mark(d, || "button:Open in new browser tab".into()))
                    .size(noshape_ui::xs(18.))
                    .map(noshape_ui::quiet_icon)
                    .cursor_pointer()
                    .tooltip(crate::ui::tooltip("Open in new browser tab"))
                    .child(crate::assets::icon("open-external", 18., cx))
                    .on_click(move |_, _, cx| {
                        open_doc.update(cx, |d, cx| {
                            let path = d.session.path.clone();
                            cx.emit(DocEvent::Ui(noshape_ops::UiRequest::OpenDocument { path, version: Some(mv), external_key: None }));
                        })
                    })
            })
            .child(div().when(!noshape_ui::floating(), |d| d.size(noshape_ui::length::glyph_xl())).child(crate::ui::help_link("Repair", div()).child(crate::assets::icon("help-filled", 20., cx))))
    };
    // The new look says both in one card; the graphics of either view are painted under the whole window, so the panel has
    // no ground of its own there.
    let head = if floating {
        h_flex()
            .h(noshape_ui::lg(28.))
            .flex_none()
            .px(noshape_ui::spaced(12.))
            .map(noshape_ui::pane_side)
            .child(noshape_ui::centred_title(div().flex_1()).font_weight(noshape_ui::semibold()).child("Repair"))
            .child(viewing(h_flex()))
    } else {
        div()
            .h(noshape_ui::item_height(28.))
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .border_b_2()
            .border_color(noshape_ui::role::accent_fill())
            .text_size(noshape_ui::text_step(14.))
            .font_weight(noshape_ui::semibold())
            .text_color(noshape_ui::role::accent_fill())
            .child("Repair")
    };
    let banner = (!floating).then(|| {
        div().absolute().top(noshape_ui::spaced(6.)).left_0().right_0().flex().justify_center().child(viewing(
            h_flex()
                .h(noshape_ui::item_height(30.))
                .px(noshape_ui::spaced(20.))
                .bg(noshape_ui::role::surface_panel())
                .border_1()
                .border_color(noshape_ui::role::border_field())
                .rounded_b(noshape_ui::corner(6.)),
        ))
    });
    let line = noshape_ui::rule(noshape_ui::role::border_subtle());
    Some(
        v_flex()
            .w(px(PANEL_W))
            .h_full()
            .flex_none()
            .relative()
            .when(!floating, |d| d.bg(noshape_ui::role::surface_panel()).border_l_1().border_color(line))
            .child(head)
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .relative()
                    .when(floating, |d| d.mt(noshape_ui::spaced(8.)).border_l_1().border_color(line))
                    .map(|d| crate::ui_script::mark(d, || "button:Repair graphics".into()))
                    .children(graphics)
                    .children(banner),
            )
            // "Synchronize view": a round toggle at the bottom left, on by default.
            .child(
                div()
                    .id("repair-sync")
                    .debug_selector(|| "repair-sync".into())
                    .map(|d| crate::ui_script::mark(d, || "button:Synchronize view".into()))
                    .occlude()
                    .absolute()
                    .left(noshape_ui::spaced(10.))
                    .bottom(noshape_ui::spaced(8.))
                    .size(noshape_ui::md(30.))
                    .rounded(noshape_ui::round())
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .when(sync, |d| d.bg(noshape_ui::role::surface_band()))
                    .hover(|d| if sync && noshape_ui::floating() { d } else { d.bg(noshape_ui::role::surface_band()) })
                    .map(|d| noshape_ui::page_toggle(d, sync))
                    .tooltip(crate::ui::tooltip("Synchronize view"))
                    .child(crate::assets::icon("sync-view", 20., cx))
                    .on_click(move |_, _, cx| {
                        if let Some(s) = cx.default_global::<State>().sessions.get_mut(&d.entity_id()) {
                            s.synchronized = !s.synchronized;
                        }
                        changed(&d, cx);
                    }),
            )
            .into_any_element(),
    )
}
