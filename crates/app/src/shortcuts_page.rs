//! The keyboard shortcuts page that the shortcut map's ↗ opens in its own
//! window (live menus/629, dom/proj-shortcuts-fullpage.txt): the title at the
//! top left; every section in two half-width columns (General, Sketch,
//! Drawing | 3D view, Part Studio, Assembly, Feature Studio), each a blue
//! title over the shortcut map's rows (key chips right-aligned at 40 % of the
//! column, the action 14 px after them, 39 px apart); the legend in a bar
//! fixed at the bottom; a footer line with the version at the right (Onshape's
//! copyright and Terms links are its own, rule 6 / cloud).

use crate::shortcuts::{self, SheetRow, Tab};
use crate::theme::p;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

/// Live: column-major, left then right.
const COLUMNS: [&[Tab]; 2] = [&[Tab::General, Tab::Sketch, Tab::Drawing], &[Tab::View3d, Tab::PartStudio, Tab::Assembly, Tab::FeatureStudio]];

struct ShortcutsWindow {
    handle: AnyWindowHandle,
}

impl Global for ShortcutsWindow {}

pub struct ShortcutsPage {
    scroll: ScrollHandle,
}

/// The page's window size: the opener's (live ↗ is a plain link, so the new
/// tab has the browser window's size, behaviours "icons2 (10-23) keyboard
/// shortcuts POP-OUT page"), else 1280 × 900.
pub fn page_size(opener: Option<Size<Pixels>>) -> Size<Pixels> {
    opener.filter(|s| s.width > px(0.) && s.height > px(0.)).unwrap_or(noshape_ui::length::page_window())
}

/// Opens the page at the opener window's size, or brings an open one to the
/// front.
pub fn show(opener: Option<Size<Pixels>>, cx: &mut App) {
    if let Some(g) = cx.try_global::<ShortcutsWindow>() {
        let handle = g.handle;
        if handle.update(cx, |_, window, _| window.activate_window()).is_ok() {
            return;
        }
    }
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(None, page_size(opener), cx))),
        window_min_size: Some(noshape_ui::length::shortcuts_window_least()),
        #[cfg(target_os = "linux")]
        window_decorations: Some(WindowDecorations::Client),
        app_id: Some("dev.noshape.noshape".into()),
        ..noshape_ui::window_options()
    };
    match crate::os_menu::open_window(options, cx, |window, cx| {
        window.set_window_title("Keyboard shortcuts — Noshape");
        cx.new(|_| ShortcutsPage { scroll: ScrollHandle::new() })
    }) {
        Ok((handle, _)) => cx.set_global(ShortcutsWindow { handle }),
        Err(e) => log::error!("could not open the keyboard shortcuts page: {e:#}"),
    }
}

/// A row's key chips (alternatives split by "/"), as in the shortcut map.
fn keys(r: &SheetRow) -> Div {
    let pal = p();
    let mut row = h_flex().gap(noshape_ui::spaced(4.)).justify_end();
    for (i, group) in r.keys.iter().enumerate() {
        if i > 0 {
            row = row.child(div().px(noshape_ui::spaced(2.)).text_size(noshape_ui::text_step(16.)).text_color(pal.text).child("/"));
        }
        for k in group {
            row = row.child(crate::preferences_window::key_chip(k.clone(), r.style));
        }
    }
    row
}

fn section(tab: Tab, custom: &shortcuts::Shortcuts, cx: &App) -> Div {
    let pal = p();
    let rows = shortcuts::sheet_rows(custom, tab).into_iter().map(|r| {
        h_flex()
            .h(noshape_ui::lg(39.))
            .flex_none()
            .gap(noshape_ui::spaced(14.))
            .child(div().w(relative(0.396)).flex_none().child(keys(&r)))
            .child(
                h_flex()
                    .flex_1()
                    .text_size(noshape_ui::text_step(14.))
                    .text_color(pal.text)
                    .child(r.name)
                    // Live: the lock's 20 px box right after the name (4 px blank before the glyph).
                    .when(r.locked, |d| d.child(crate::assets::icon("lock", 20., cx)))
                    .when(r.conflict, |d| d.child(div().ml(noshape_ui::room(3.5)).child(crate::assets::icon("shortcut-conflict", 16., cx)))),
            )
    });
    v_flex()
        .pt(px(if noshape_ui::floating() { noshape_ui::t().space.md } else { 2. }))
        .pb(noshape_ui::spaced(16.))
        // Live: the title over the actions' column, blue, 16 px, 34 px above the first row.
        .child(h_flex().h(noshape_ui::item_height(30.)).gap(noshape_ui::spaced(13.)).child(div().w(relative(0.396)).flex_none()).child(div().text_size(noshape_ui::text_step(16.)).font_weight(noshape_ui::semibold()).text_color(pal.emphasis).map(noshape_ui::page_section_name).child(tab.label())))
        .children(rows)
}

impl Render for ShortcutsPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let pal = p();
        let custom = shortcuts::current();
        let columns = COLUMNS.iter().map(|tabs| v_flex().w(relative(0.5)).flex_none().children(tabs.iter().map(|t| section(*t, &custom, cx))));
        v_flex()
            .size_full()
            .bg(noshape_ui::role::surface_panel())
            .map(noshape_ui::page_ground)
            .text_color(pal.text)
            // The window's own bar (moving, closing); live is a browser popup.
            .child(crate::files::small_window_bar("Keyboard shortcuts", cx))
            .child(div().flex_none().h(noshape_ui::text_line(45.)).px(noshape_ui::spaced(if noshape_ui::floating() { 16. } else { 10. })).flex().items_center().text_size(noshape_ui::text_step(19.)).text_color(noshape_ui::role::modal_title_quiet()).map(noshape_ui::page_section_name).child(div().relative().top(noshape_ui::spaced(3.)).child("Keyboard shortcuts")))
            // Chrome's scrollbar on the page's right edge (live: the columns are half of what is left).
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .relative()
                    .map(noshape_ui::page_alone)
                    .child(div().id("sc-page-rows").size_full().overflow_y_scroll().track_scroll(&self.scroll).pr(px(gpui_kit::component::menu::NATIVE_SCROLLBAR_WIDTH)).child(h_flex().items_start().children(columns)))
                    .map(|d| if noshape_ui::floating() { d.vertical_scrollbar(&self.scroll) } else { d.child(gpui_kit::component::menu::native_scrollbar(&self.scroll, cx)) })
                    .on_drag_move(cx.listener(|this, e: &DragMoveEvent<gpui_kit::component::menu::NativeThumbDrag>, window, cx| {
                        gpui_kit::component::menu::native_scrollbar_drag(&this.scroll, e.event.position.y);
                        window.refresh();
                        cx.notify();
                    })),
            )
            // Live: the legend 10 px under the bar's top line (not centred).
            .child(div().flex_none().h(noshape_ui::text_line(72.)).pt(noshape_ui::spaced(10.)).when(!noshape_ui::floating(), |d| d.border_t_1().border_color(pal.border)).flex().items_start().justify_center().child(noshape_app_core::shortcut_sheet::legend(cx)))
            .child(h_flex().flex_none().h(noshape_ui::item_height(29.)).when(!noshape_ui::floating(), |d| d.border_t_1().border_color(noshape_ui::role::shell_version_line())).px(px(noshape_ui::t().shell.version_left)).justify_end().text_size(noshape_ui::text_step(11.)).text_color(pal.text_muted).child(format!("({})", crate::VERSION)))
    }
}

#[cfg(test)]
mod tests {
    // Not `super::*`: gpui's `test` attribute would shadow the built-in one.
    use super::page_size;
    use gpui_kit::{px, size};

    #[test]
    fn page_opens_at_the_openers_size() {
        assert_eq!(page_size(Some(size(px(1919.), px(1079.)))), size(px(1919.), px(1079.)));
        assert_eq!(page_size(None), size(px(1280.), px(900.)));
        assert_eq!(page_size(Some(size(px(0.), px(0.)))), size(px(1280.), px(900.)));
    }
}
