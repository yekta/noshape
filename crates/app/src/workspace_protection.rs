//! Onshape's workspace protection (help "Workspace Protections"): a
//! protected workspace takes no direct model edits (geometry, drawings,
//! tabs); changes are made on a branch and merged in. Versions, branches
//! and merges stay allowed. The check is `Session::is_protected` (ops); here
//! the Versions and history row's "Workspace protection…" dialog and the
//! banner shown while the protected workspace is active.
//!
//! The dialog follows live wp-902; the banner follows the help text (its
//! live capture is still open, REQUESTS ui2 10-20 23:30).

use crate::doc_model::{DocEvent, DocModel};
use crate::os_ui as os;
use gpui_kit::component::WindowExt as _;
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use noshape_store::BranchId;
use std::cell::Cell;
use std::rc::Rc;

/// Workspace row › Workspace protection… (live wp-902,
/// dom/ui2-workspace-protection-dialog.html): a 600 px modal "Workspace
/// protection for [name]" (the name in a yellow-outlined chip), ☐ Enable
/// workspace protection, the blue "Workspace protection restrictions" box
/// and [Apply] (enabled once changed) [Cancel]. Drawings out of date in the
/// current workspace give live's yellow "These tabs should be updated: …"
/// notice above the checkbox, which is then disabled.
pub fn open_dialog(doc: Entity<DocModel>, branch: BranchId, window: &mut Window, cx: &mut App) {
    let saved = doc.read(cx).session.branch_protected(branch);
    let name = doc.read(cx).session.store.branch(branch).map(|b| b.name).unwrap_or_default();
    let lane = crate::history_panel::branch_lane(&doc.read(cx).session.store, branch);
    let on = Rc::new(Cell::new(saved));
    let stale: Vec<String> = if branch == doc.read(cx).session.branch { crate::history_panel::stale_drawings(&doc.read(cx).session).into_iter().map(|(_, n)| n).collect() } else { Vec::new() };
    window.open_dialog(cx, move |dialog, _, cx| {
        let (doc, on2) = (doc.clone(), on.clone());
        let changed = on.get() != saved;
        let info = noshape_ui::role::text_action();
        let bullets = |items: &[&'static str]| v_flex().pl(noshape_ui::spaced(28.)).children(items.iter().map(|t| h_flex().gap(noshape_ui::between(10.)).child(div().child("•")).child(div().child(*t))));
        let words = [
            noshape_ui::modal_word(div().text_size(noshape_ui::text_step(18.)).font_weight(noshape_ui::medium()).text_color(noshape_ui::role::text_primary()), false).child("Workspace protection for").into_any_element(),
            noshape_ui::modal_word(div().px(noshape_ui::spaced(4.)).rounded(px(noshape_ui::t().radius.control)).border_1().border_color(noshape_ui::role::border_editing()).bg(noshape_ui::role::modal_branch()).text_size(noshape_ui::text_step(18.)).font_weight(noshape_ui::medium()).text_color(noshape_ui::role::modal_branch_text()), false).map(|d| crate::history_panel::lane_chip(d, lane)).child(crate::ui::user_text(name.clone())).into_any_element(),
        ];
        let title = crate::os_ui::modal_words(600., 48., words);
        os::modal(dialog, format!("Workspace protection for {name}"), 600.)
            .title(title)
            .child(
                v_flex()
                    .px(noshape_ui::modal_side(11.))
                    .pt(noshape_ui::spaced(4.))
                    .pb(noshape_ui::spaced(20.))
                    .joined()
                    .gap(noshape_ui::between(10.))
                    .text_size(noshape_ui::text_step(14.))
                    .text_color(noshape_ui::role::text_primary())
                    .when(!stale.is_empty(), |d| {
                        d.child(
                            h_flex()
                                .p(noshape_ui::spaced(14.))
                                .gap(noshape_ui::between(6.))
                                .rounded(noshape_ui::corner(5.25))
                                .border_1()
                                .border_color(noshape_ui::role::border_warning())
                                .bg(noshape_ui::role::warning_soft())
                                .map(noshape_ui::page_notice)
                                .child("These tabs should be updated:")
                                .child(div().text_color(noshape_ui::role::text_action()).child(stale.join(", ")))
                                // An alert of its own for live's recorder (ver-protection-drawings-notice: "These tabs should
                                // be updated: Part 1 Drawing 1 / Workspace protection restrictions …"; live 3339's " , ").
                                .map(|d| noshape_app_core::ui_script::mark_message(d, || format!("These tabs should be updated: {}", stale.join(" , ")))),
                        )
                    })
                    .child({
                        let on = on.clone();
                        let blocked = !stale.is_empty();
                        let value = on.get();
                        noshape_app_core::ui_script::note_modal_field(|| serde_json::json!({ "label": "Enable workspace protection", "kind": "checkbox", "value": value }));
                        // (The box, or the switch's name, is what a script clicks, as live's input: the row's middle can sit under a toast.)
                        const NAME: &str = "Enable workspace protection";
                        let row = if noshape_ui::switches() {
                            let state = if blocked { noshape_ui::State::Disabled } else { noshape_ui::State::Idle };
                            let name = noshape_app_core::ui_script::mark(div().debug_selector(|| "ws-protect-box".into()), || format!("checkbox:{NAME}")).child(NAME);
                            noshape_ui::toggle("ws-protect", h_flex().child(name), value, false, state).debug_selector(|| "ws-protect".into()).focusable()
                        } else {
                            h_flex()
                                .id("ws-protect")
                                // A clicked checkbox takes the keyboard (live ver-protection-enable).
                                .focusable()
                                .when(blocked, |d| d.opacity(noshape_ui::greyed(0.5)))
                                .h(noshape_ui::item_height(26.))
                                .gap(noshape_ui::check_gap(6.))
                                .cursor_pointer()
                                .map(if blocked { noshape_ui::page_check_off } else { noshape_ui::page_check })
                                .child(div().debug_selector(|| "ws-protect-box".into()).size(noshape_ui::text_width(13.)).flex_none().map(|d| noshape_app_core::ui_script::mark(d, || "checkbox:Enable workspace protection".into())).flex().items_center().justify_center().rounded(noshape_ui::corner(2.)).border_1().border_color(if on.get() { noshape_ui::role::border_tick() } else { noshape_ui::role::border_tick_off() }).bg(if on.get() { noshape_ui::role::border_tick() } else { noshape_ui::role::surface_panel() }).when(on.get(), |d| d.child(gpui_kit::component::Icon::new(gpui_kit::component::IconName::Check).size(noshape_ui::glyph_step(11.)).text_color(noshape_ui::role::text_on_accent()))).map(|d| noshape_ui::check_frame(d, on.get())))
                                .child(div().font_weight(noshape_ui::semibold()).child(NAME))
                        };
                        row
                            .on_click(move |_, window, _| {
                                if blocked {
                                    return;
                                }
                                on.set(!on.get());
                                window.refresh();
                            })
                    })
                    .child(
                        v_flex()
                            .px(noshape_ui::spaced(15.))
                            .py(noshape_ui::spaced(14.))
                            .rounded(px(noshape_ui::t().radius.control))
                            .bg(noshape_ui::role::info_soft())
                            .border_1()
                            .border_color(noshape_ui::role::info_outline())
                            .line_height(noshape_ui::text_line(21.))
                            .text_color(info)
                            .map(noshape_ui::note_box)
                            .child(div().font_weight(noshape_ui::bold()).child("Workspace protection restrictions"))
                            .child(div().child("A protected workspace can't be edited directly. Changes come in from another workspace by merging:"))
                            .child(bullets(&["Restrict geometry changes to merges only", "Restrict drawings changes to merges only", "Restrict metadata changes to merges only", "Restrict adding new tabs to merges only"]))
                            .child(div().mt(noshape_ui::spaced(14.)).child("Actions that are allowed in this workspace:"))
                            .child(bullets(&["Release management", "Refresh drawing updates", "Version creation, branching and merging"]))
                            .child(
                                div()
                                    .id("ws-protect-learn")
                                    .map(|d| noshape_app_core::ui_script::mark(d, || "button:Learn more about workspace protection".into()))
                                    .mt(noshape_ui::spaced(14.))
                                    .font_weight(noshape_ui::bold())
                                    .underline()
                                    .map(noshape_ui::underlined_words)
                                    .cursor_pointer()
                                    .child("Learn more about workspace protection")
                                    // Live: help (cshid=protections).
                                    .on_click(|_, _, cx| noshape_app_core::help::open("Workspace protection", cx)),
                            )
                            .map(|d| noshape_app_core::ui_script::mark_message(d, || "Workspace protection restrictions A protected workspace can't be edited directly. Changes come in from another workspace by merging: Restrict geometry changes to merges only Restrict drawings changes to merges only Restrict metadata changes to merges only Restrict adding new tabs to merges only Actions that are allowed in this workspace: Release management Refresh drawing updates Version creation, branching and merging Learn more about workspace protection".into())),
                    ),
            )
            // Live: Apply stays pale until the box changes; Enter does the same.
            .footer(os::modal_footer().child(os::modal_ok(div().child(os::dimmed(os::primary_button("ok", "Apply"), !changed)))).child(os::modal_cancel(os::cancel_button("cancel", "Cancel", cx))))
            .on_ok(move |_, _, cx| {
                let v = on2.get();
                if v == saved {
                    return false;
                }
                let r = doc.update(cx, |d, _| d.session.set_branch_protected(branch, v));
                doc.update(cx, |d, cx| match r {
                    // Live ver-protection-enable: a bubble either way.
                    Ok(()) => {
                        d.reloaded(cx);
                        cx.emit(DocEvent::Info("Workspace protection settings updated.".into()));
                    }
                    Err(e) => cx.emit(DocEvent::Error(format!("{e:#}"))),
                });
                true
            })
    });
}

/// The message on a protected workspace's drawings (live wp-928).
const BANNER_MESSAGE: &str = "Workspace protection enabled.  Changes must be merged in from another workspace.";

/// While the protected workspace is active, Onshape's view-only-mode bar in
/// the toolbar row (live wp-928 / 930: white, 32 px, rounded below, 14 px
/// `#333` / 600): a Part Studio shows the read-only document's "This
/// document is view only. [Make a copy to edit] (?)", a drawing (and the
/// other tabs) "Workspace protection enabled.  Changes must be merged in
/// from another workspace." (501 px, truncated) and (?). workspace.rs puts
/// it over the toolbar row.
pub fn render_banner(doc: &Entity<DocModel>, part_studio: bool, cx: &App) -> Option<AnyElement> {
    let s = &doc.read(cx).session;
    if !s.is_protected() {
        return None;
    }
    let help = crate::ui::help_link("Workspace protection", div().size(noshape_ui::text_line(18.)).flex_none().rounded(noshape_ui::round()).flex().items_center().justify_center().text_size(noshape_ui::text_step(12.)).font_weight(noshape_ui::bold())).child(crate::ui::glyph("help-dot", 20.0, noshape_ui::role::icon_help()));
    let bar = h_flex().id("protected-banner").h(noshape_ui::item_height(32.)).px(noshape_ui::spaced(20.)).gap(noshape_ui::between(10.)).bg(noshape_ui::role::surface_panel()).border_1().border_t_0().border_color(noshape_ui::role::border_field()).rounded_b(noshape_ui::corner(6.)).text_size(noshape_ui::text_step(14.)).font_weight(noshape_ui::semibold()).text_color(noshape_ui::role::text_primary()).map(noshape_ui::toolbar_notice);
    Some(if part_studio {
        let d = doc.clone();
        bar.child("This document is view only.")
            .child(
                div()
                    .id("protected-copy")
                    .h(noshape_ui::item_height(24.))
                    .px(noshape_ui::spaced(8.))
                    .flex()
                    .items_center()
                    .rounded(px(noshape_ui::t().radius.control))
                    .bg(noshape_ui::role::accent_fill())
                    .cursor_pointer()
                    .text_size(noshape_ui::text_step(12.))
                    .font_weight(noshape_ui::regular())
                    .text_color(noshape_ui::role::text_on_accent())
                    .map(|d| noshape_ui::page_primary(d, true, None))
                    .child("Make a copy to edit")
                    .on_click(move |_, window, cx| crate::doc_dialogs::copy_workspace(d.clone(), window, cx)),
            )
            .child(help)
            .into_any_element()
    } else {
        bar.max_w(noshape_ui::text_width(501.)).child(div().min_w_0().truncate().child(BANNER_MESSAGE)).child(help).into_any_element()
    })
}
