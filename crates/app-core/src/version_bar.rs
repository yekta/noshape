//! The bar that replaces a tab's toolbar while a version or a history change is viewed (live navigation/301,
//! docver-1121): "Versions are view only. Viewing V1." with the tab's own buttons, [Return to <workspace>] and the
//! versions help (?).

use crate::doc_model::{DocEvent, DocModel};
use gpui_kit::component::h_flex;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

/// "Versions are view only. Viewing <version>." (the Drawing's has no full stop: live docver-1121).
pub fn version_text(version: &str, full_stop: bool) -> String {
    format!("Versions are view only. Viewing {version}{}", if full_stop { "." } else { "" })
}

/// A button of the bar (white, grey border), as its Restore to … and Custom features.
pub fn bar_button(id: &'static str, label: impl Into<SharedString>) -> Stateful<Div> {
    let label: SharedString = label.into();
    let mark = label.clone();
    div()
        .id(id)
        .map(move |d| crate::ui_script::mark(d, move || format!("button:{mark}")))
        .h(noshape_ui::item_height(24.))
        .px(noshape_ui::spaced(8.))
        .flex()
        .items_center()
        .gap(noshape_ui::between(4.))
        .rounded(px(noshape_ui::t().tool.radius))
        .border_1()
        .border_color(noshape_ui::role::border_control())
        .bg(noshape_ui::role::surface_panel())
        .cursor_pointer()
        .hover(|d| d.bg(noshape_ui::button_pointed(noshape_ui::role::row_hover())))
        .text_size(noshape_ui::text_step(12.))
        .map(noshape_ui::pane_button)
        .child(label)
}

/// The bar: `text`, the tab's `extras`, [Return to <workspace>] and, for a version, the help (?).
pub fn render(id: &'static str, doc: &Entity<DocModel>, text: String, extras: Vec<AnyElement>, help: bool, cx: &App) -> AnyElement {
    let branch = {
        let s = &doc.read(cx).session;
        s.store.branch(s.branch).map(|b| b.name).unwrap_or_else(|_| "Main".into())
    };
    let doc = doc.clone();
    let back = div()
        .id("vb-return")
        .map(|d| crate::ui_script::mark(d, || format!("button:Return to {branch}")))
        .h(noshape_ui::item_height(24.))
        .px(noshape_ui::spaced(8.))
        .flex()
        .items_center()
        .rounded(px(noshape_ui::t().tool.radius))
        .bg(noshape_ui::role::accent_fill())
        .cursor_pointer()
        .text_size(noshape_ui::text_step(12.))
        .text_color(noshape_ui::role::text_on_accent())
        .map(|d| noshape_ui::page_primary(d, true, None))
        .child(format!("Return to {branch}"))
        // Back to the workspace; the Versions and history panel closes (live ver-view-version-return).
        .on_click(move |_, _, cx| {
            doc.update(cx, |d, cx| {
                if d.session.view_microversion(None).is_ok() {
                    d.reloaded(cx);
                    cx.emit(DocEvent::Ui(noshape_ops::UiRequest::CloseHistory));
                }
            })
        });
    // Its ? opens help on versions (live: help versionshistorymanager).
    let help = help.then(|| {
        div()
            .id("vb-help")
            .map(|d| crate::ui_script::mark(d, || "button:Versions help".into()))
            .size(noshape_ui::length::glyph_lg())
            .rounded(noshape_ui::round())
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .map(noshape_ui::quiet_icon)
            .child(crate::ui::glyph("help-dot", 17.8, noshape_ui::role::icon_help()))
            .on_click(|_, _, cx| crate::help::open("Versions and workspaces", cx))
    });
    crate::ui::toolbar()
        .id(id)
        .debug_selector(move || id.into())
        .justify_center()
        .child(
            h_flex()
                .h(noshape_ui::item_height(32.))
                .mt(noshape_ui::spaced(-4.))
                .px(noshape_ui::spaced(20.))
                .joined()
                .gap(noshape_ui::between(10.))
                .bg(noshape_ui::role::surface_panel())
                .rounded_b(noshape_ui::corner(10.))
                .map(noshape_ui::toolbar_notice)
                .child(crate::ui::with_tooltip("tt-vb-text", text.clone(), div().id("vb-text").debug_selector({ let t = text.clone(); move || format!("vb-text {t}") }).text_size(noshape_ui::text_step(14.)).font_weight(noshape_ui::semibold()).text_color(noshape_ui::role::text_primary()).child(text)))
                .children(extras)
                .child(back)
                .children(help),
        )
        .into_any_element()
}
