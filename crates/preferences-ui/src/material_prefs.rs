//! My account › Preferences › Material libraries: the libraries added from
//! the Material panel, with Remove, and [Add material library…] (Help:
//! "Manage my material libraries in account preferences"; live prefs/05).

use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

pub struct MaterialLibrariesView;

impl MaterialLibrariesView {
    pub fn new(_: &mut Context<Self>) -> Self {
        Self
    }
}

/// A Preferences section: the page's 18 px / 500 heading over a 1 px `#333`
/// rule from the content edge, the section's content 15 px in (live prefs/04–05).
fn heading(title: &'static str) -> Div {
    v_flex().pl(noshape_ui::room(15.)).child(h_flex().ml(noshape_ui::spaced(-15.)).h(noshape_ui::item_height(32.)).pl(noshape_ui::room(15.)).border_b_1().border_color(noshape_ui::role::text_primary()).map(noshape_ui::page_section).child(div().text_size(noshape_ui::text_step(18.)).font_weight(noshape_ui::medium()).text_color(noshape_ui::role::text_primary()).map(noshape_ui::page_section_name).child(title)))
}

/// Material libraries table: three 425 px columns (cells 22 px in; they
/// shrink in narrower windows), the action column right-aligned (live
/// prefs/05, 1919).
const LIB_COL: f32 = 425.;

impl Render for MaterialLibrariesView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let libs = crate::material_libraries::added();
        crate::ui_script::set_section("Material libraries");
        let mut listed: Vec<String> = Vec::new();
        if crate::material_libraries::onshape_listed() {
            listed.push("Noshape Material Library".into());
        }
        listed.extend(libs.iter().map(|l| l.name.clone()));
        crate::ui_script::note_control("Libraries", "list", serde_json::json!(listed));
        crate::ui_script::note_control("Add material library…", "button", serde_json::json!(true));
        // Live's 425 px columns (1919 px window) share the width here, so the
        // Remove buttons stay in view in narrower windows.
        let cell = |t: String| div().w(px(LIB_COL)).flex_shrink(1.).min_w_0().pl(noshape_ui::room(if noshape_ui::floating() { 8. } else { 22. })).pr(noshape_ui::room(8.)).truncate().child(t);
        // Live (prefs/05): every row has a small primary Remove (26 px, 12 px
        // text, 15 px from the right), the Onshape library's too.
        let remove = |id: SharedString, library: &str, cx: &mut Context<Self>, f: Box<dyn Fn()>| {
            let name = crate::ui_script::in_section(&format!("Remove {library}"));
            let removed = library.to_string();
            div()
                .id(id)
                .map(|d| crate::ui_script::mark(d, || format!("button:{name}")))
                .when(!noshape_ui::floating(), |d| d.mr(noshape_ui::room(15.)))
                .flex_none()
                .map(|d| match noshape_ui::floating() {
                    true => noshape_ui::page_row_button(d),
                    false => d
                        .h(noshape_ui::item_height(26.))
                        .px(noshape_ui::room(8.))
                        .flex()
                        .items_center()
                        .rounded(noshape_ui::corner(3.5))
                        // #1651b0 in both themes (live dk-pref-toolbar-sketch-hover).
                        .bg(noshape_ui::role::action_fill())
                        .text_size(noshape_ui::text_step(12.))
                        .text_color(noshape_ui::role::text_on_accent())
                        .cursor_pointer()
                        .hover(|d| d.bg(noshape_ui::role::action_hover())),
                })
                .child("Remove")
                .on_click(cx.listener(move |_, _: &ClickEvent, _, cx| {
                    f();
                    crate::prefs_general::toast(crate::i18n::tr("Material library __libraryName__ is removed.").replace("__libraryName__", &removed), cx);
                    cx.notify();
                }))
        };
        // The header has the same trailing spacer and action column, so
        // the cells line up with their titles at every width.
        let action = || h_flex().flex_none().w(px(noshape_ui::t().prefs.action));
        // Live (prefs/1919): rows 42 px, the text 43 px under the header's.
        let row = |name: String, document: String, owner: String, button: Stateful<Div>| h_flex().h(noshape_ui::lg(42.)).text_size(noshape_ui::text_step(14.)).text_color(noshape_ui::role::text_primary()).map(noshape_ui::page_label).child(cell(name)).child(cell(document)).child(cell(owner)).child(div().flex_1()).child(action().justify_end().child(button));
        let mut lib_rows: Vec<AnyElement> = Vec::new();
        if crate::material_libraries::onshape_listed() {
            let b = remove("matlib-remove-onshape".into(), "Noshape Material Library", cx, Box::new(|| crate::material_libraries::set_onshape_listed(false)));
            lib_rows.push(row("Noshape Material Library".into(), "std.mat".into(), "Noshape".into(), b).into_any_element());
        }
        for (i, l) in libs.iter().enumerate() {
            let b = remove(
                SharedString::from(format!("matlib-remove-{i}")),
                &l.name,
                cx,
                Box::new(move || {
                    let mut list = crate::material_libraries::added();
                    if i < list.len() {
                        list.remove(i);
                        crate::material_libraries::set_added(&list);
                    }
                }),
            );
            lib_rows.push(row(l.name.clone(), l.document.clone(), l.owner.clone(), b).into_any_element());
        }
        v_flex()
            .w_full()
            .child(
                heading("Material libraries")
                    .mt(noshape_ui::section_gap(38.))
                    .child(
                        v_flex()
                            .mt(noshape_ui::room(19.))
                            // Live: the table stops 15 px before the rule's end.
                            .mr(noshape_ui::room(15.))
                            .child(h_flex().h(noshape_ui::lg(44.)).border_b_1().border_color(noshape_ui::role::prefs_head_line()).text_size(noshape_ui::text_step(14.)).font_weight(noshape_ui::bold()).text_color(noshape_ui::role::text_primary()).map(noshape_ui::page_head).child(cell("Library".into())).child(cell("Document".into())).child(cell("Owner".into())).child(div().flex_1()).child(action()))
                            .children(lib_rows),
                    )
                    // Live (prefs/05): [Add material library…] under the table
                    // opens the "Add material library" modal.
                    // Live 1902, 1919: a primary (blue) button 50 px under the last
                    // row, the next section's rule 50 px under it.
                    .child(h_flex().mt(noshape_ui::section_foot(50.)).mb(noshape_ui::section_gap(18.)).child(div().map(|d| crate::ui_script::mark(d, || format!("button:{}", crate::ui_script::in_section("Add material library…")))).child(crate::os_ui::primary_button("matlib-add-library", "Add material library…").on_click(cx.listener(|_, _: &ClickEvent, window, cx| {
                        let view = cx.entity();
                        crate::material_libraries::open(move |_, _, cx| view.update(cx, |_, cx| cx.notify()), window, cx);
                    }))))),
            )
    }
}
