//! Help › About (live: the ? menu's last row, its About modal; onshape-research/live/psui/about-1105): an 800 px
//! modal 25 px from the top with no title bar and a ✕ in its corner: the logo and wordmark, the copyright, Open
//! CASCADE's notice, the link to the open source components' notices (shipped with the app, opened by the system,
//! offline) and the build in the footer.

use crate::os_menu::{OsMenu, OsMenuItem};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::component::WindowExt as _;
use gpui_kit::component::dialog::DialogClose;
use gpui_kit::component::{Icon, h_flex};
use gpui_kit::*;
use noshape_ops::about::{COPYRIGHT, OCCT_NOTICE};

actions!(noshape_about, [ShowAbout]);

/// The macOS app menu's "About Noshape" (the other OSs' Help menus have the row): the modal in the active window.
pub fn init(cx: &mut App) {
    cx.on_action(|_: &ShowAbout, cx| {
        // (After the menu's dispatch: an update of the window it went to fails from inside it.)
        cx.defer(|cx| {
            let mut w = cx.active_window().or_else(|| cx.windows().first().copied());
            if w.is_none() {
                crate::files::show_start_window(cx);
                w = cx.active_window().or_else(|| cx.windows().first().copied());
            }
            if let Some(w) = w
                && let Err(e) = w.update(cx, |_, window, cx| open(window, cx))
            {
                log::error!("about: could not open the dialog: {e:#}");
            }
        });
    });
}

/// The Help menu's About row (live: "About", after System check).
pub fn help_item(menu: OsMenu) -> OsMenu {
    menu.item(OsMenuItem::new("About").on_click(|_, window, cx| open(window, cx)))
}

/// The About modal in `window`.
pub fn open(window: &mut Window, cx: &mut App) {
    window.open_dialog(cx, |dialog, _, cx| {
        // Live's reader: a modal with no title, fields or buttons (its content is an iframe).
        noshape_app_core::ui_script::note_dialog(|| serde_json::json!({ "kind": "modal", "title": "", "fields": [], "buttons": [] }));
        // Live's colours: text #131313, links #0000ee, the version #666, the footer's rule #dee2e6, the ✕ #999.
        let dialog = dialog.margin_top(px(noshape_ui::t().modal.about_top)).close_button(false).p_0().gap_0();
        if noshape_ui::floating() {
            return compact(dialog, cx);
        }
        dialog
            .w(noshape_ui::text_width(800.))
            .rounded(noshape_ui::corner(5.))
            .child(
                div()
                    .relative()
                    .h(noshape_ui::text_line(472.))
                    .px(noshape_ui::spaced(30.))
                    .pt(noshape_ui::spaced(37.))
                    .text_size(noshape_ui::text_step(14.))
                    .line_height(noshape_ui::text_line(22.))
                    .text_color(noshape_ui::role::modal_about_text())
                    .child(
                        div().absolute().top(noshape_ui::spaced(12.)).right(noshape_ui::spaced(12.)).child(DialogClose::new().child(
                            div().id("about-close").size(noshape_ui::item_height(24.)).flex().items_center().justify_center().cursor_pointer().text_color(noshape_ui::role::text_hint()).hover(|d| d.text_color(noshape_ui::role::text_secondary())).child(Icon::empty().data(crate::os_ui::GLYPH_MODAL_CLOSE).size(noshape_ui::glyph_step(18.))),
                        )),
                    )
                    .child(
                        h_flex()
                            .h(noshape_ui::text_line(75.))
                            .gap(noshape_ui::between(14.))
                            .child(crate::assets::icon("noshape-logo", 64., cx))
                            .child(div().text_size(noshape_ui::text_step(44.)).line_height(noshape_ui::text_line(52.)).text_color(noshape_ui::role::modal_about_name()).child("Noshape")),
                    )
                    .child(div().mt(noshape_ui::spaced(20.)).debug_selector(|| "about-copyright".into()).child(COPYRIGHT))
                    .child(div().mt(noshape_ui::spaced(20.)).max_w(noshape_ui::text_width(740.)).child(OCCT_NOTICE))
                    .child(
                        div()
                            .mt(noshape_ui::spaced(20.))
                            .flex()
                            .flex_wrap()
                            .child(notices_link(noshape_ui::role::modal_about_link().into()))
                            .child("\u{a0}used in Noshape."),
                    ),
            )
            .footer(
                h_flex()
                    .w_full()
                    .h(noshape_ui::text_line(52.))
                    .justify_center()
                    .map(|d| noshape_ui::line_above(d, noshape_ui::role::border_rule()))
                    .text_size(noshape_ui::text_step(14.))
                    .text_color(noshape_ui::role::text_secondary())
                    .debug_selector(|| "about-version".into())
                    .child(crate::build_label()),
            )
    });
}

/// The new look's: as tall as what it says, the version under the name instead of in a footer.
fn compact(dialog: gpui_kit::component::dialog::Dialog, cx: &mut App) -> gpui_kit::component::dialog::Dialog {
    let t = noshape_ui::t();
    let corner = px(t.modal.right - t.modal.pad);
    noshape_ui::modal(dialog.w(noshape_ui::modal_width(520.))).child(
        noshape_ui::modal_body()
            .pt(px(t.modal.pad))
            .pb(px(t.modal.pad))
            .gap(px(t.space.lg))
            .line_height(relative(t.font.line.normal))
            .child(
                h_flex()
                    .items_start()
                    .gap(px(t.space.md))
                    // The drawing keeps a tenth of its side free: the logo itself starts where the text does.
                    .child(div().flex_none().debug_selector(|| "about-logo".into()).ml(px(-t.modal.header / 10.)).child(crate::assets::icon("noshape-logo", t.modal.header, cx)))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(noshape_ui::modal_title(false).text_size(px(t.font.size.heading)).child("Noshape"))
                            .child(div().text_color(noshape_ui::paint(t.text.secondary)).debug_selector(|| "about-version".into()).child(crate::build_label())),
                    )
                    // In the corner, as every dialog's.
                    .child(div().flex_none().debug_selector(|| "about-cross".into()).mt(corner).mr(corner).child(crate::os_ui::modal_cross("about-close"))),
            )
            .child(div().debug_selector(|| "about-copyright".into()).child(COPYRIGHT))
            .child(OCCT_NOTICE)
            .child(div().flex().flex_wrap().child(notices_link(noshape_ui::paint(t.accent.text))).child("\u{a0}used in Noshape.")),
    )
}

fn notices_link(ink: Hsla) -> Stateful<Div> {
    div().id("about-oss").debug_selector(|| "about-oss".into()).text_color(ink).underline().cursor_pointer().on_click(|_, _, cx| open_notices(cx)).child("Open source software components")
}

/// The notices written out and opened by the system's viewer (offline: they ship with the app; `app_about`).
fn open_notices(cx: &mut App) {
    match noshape_ops::about::notices_file() {
        Ok(path) => system_open(&path, cx),
        Err(e) => log::error!("about: could not write the notices: {e:#}"),
    }
}

#[cfg(not(test))]
fn system_open(path: &std::path::Path, cx: &App) {
    cx.open_with_system(path);
}

#[cfg(test)]
thread_local! {
    /// What the link would have opened (the test platform opens nothing).
    static OPENED: std::cell::RefCell<Option<std::path::PathBuf>> = const { std::cell::RefCell::new(None) };
}

#[cfg(test)]
fn system_open(path: &std::path::Path, _: &App) {
    OPENED.with(|o| *o.borrow_mut() = Some(path.to_path_buf()));
}

#[cfg(test)]
mod tests {
    use super::{OPENED, ShowAbout, init};
    use gpui_kit::component::WindowExt as _;
    use gpui_kit::{AnyWindowHandle, AppContext as _, Bounds, Context, IntoElement, Modifiers, ParentElement as _, Point, Render, Styled as _, TestAppContext, VisualTestContext, Window, WindowBounds, WindowOptions, div, px, size};

    struct HelpHost;

    impl Render for HelpHost {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div().size_full().child(noshape_start_ui::start_window::help_menu(cx))
        }
    }

    fn draw(cx: &mut TestAppContext, w: AnyWindowHandle) {
        cx.update_window(w, |_, window, cx| window.draw(cx).clear(cx)).unwrap();
        cx.run_until_parked();
    }

    fn host(cx: &mut TestAppContext) -> AnyWindowHandle {
        cx.update(gpui_kit::init);
        crate::register_start_hooks();
        cx.update(init);
        let bounds = Bounds { origin: Point::default(), size: size(px(1200.), px(800.)) };
        // (app-core's window: it draws the open menu, as the app's windows do.)
        let w = cx.update(|cx| crate::os_menu::open_window(WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() }, cx, |_, cx| cx.new(|_| HelpHost)).unwrap().0);
        draw(cx, w);
        w
    }

    /// The About modal as live's: the copyright, Open CASCADE's notice, the components link and the build; the link
    /// opens the notices shipped with the app.
    fn assert_about(cx: &mut TestAppContext, w: AnyWindowHandle) {
        assert!(cx.update_window(w, |_, window, cx| window.has_active_dialog(cx)).unwrap(), "the About modal is open");
        let mut vcx = VisualTestContext::from_window(w, cx);
        for part in ["about-copyright", "about-oss", "about-version"] {
            assert!(vcx.debug_bounds(part).is_some(), "{part} shown");
        }
        let modal = vcx.debug_bounds("about-copyright").unwrap();
        assert!(modal.origin.y > px(25.), "below the modal's top");
        let link = vcx.debug_bounds("about-oss").unwrap();
        vcx.simulate_click(link.center(), Modifiers::default());
        draw(cx, w);
        let opened = OPENED.with(|o| o.borrow_mut().take()).expect("the link opened the notices");
        let text = std::fs::read_to_string(&opened).unwrap();
        assert_eq!(text, noshape_ops::about::NOTICES);
        assert!(text.contains("Open CASCADE exception"), "Open CASCADE's LGPL in the notices");
    }

    /// Help › About (the start window's ? menu; a document's has the same items): live's last row, after System check,
    /// opens the About modal.
    #[gpui::test]
    fn help_about_opens_the_about_modal(cx: &mut TestAppContext) {
        let w = host(cx);
        let menu = noshape_start_ui::start_window::HELP_MENU;
        let mut vcx = VisualTestContext::from_window(w, cx);
        let b = vcx.debug_bounds(menu).expect("the Help button");
        vcx.simulate_click(b.center(), Modifiers::default());
        draw(cx, w);
        let rows = cx.update(|cx| noshape_app_core::os_ui::open_dropdown_labels(menu, cx)).expect("the Help menu is open");
        assert!(rows.iter().position(|r| r == "About") == rows.iter().position(|r| r == "System check").map(|i| i + 1), "{rows:?}");
        // (The dropdown's rows are laid out in the frame after it opens.)
        draw(cx, w);
        let mut vcx = VisualTestContext::from_window(w, cx);
        let row = vcx.debug_bounds("menu:About").expect("the About row");
        vcx.simulate_click(row.center(), Modifiers::default());
        draw(cx, w);
        assert_about(cx, w);
    }

    /// The macOS app menu's About noshape (its action): the same modal in the active window.
    #[gpui::test]
    fn the_app_menus_about_opens_the_about_modal(cx: &mut TestAppContext) {
        let w = host(cx);
        cx.update_window(w, |_, window, _| window.activate_window()).unwrap();
        cx.update(|cx| cx.dispatch_action(&ShowAbout));
        draw(cx, w);
        assert_about(cx, w);
    }

    #[gpui::test]
    fn the_new_looks_about_is_as_tall_as_its_text(cx: &mut TestAppContext) {
        if noshape_ui_test_support::run_in_each_theme(module_path!(), "the_new_looks_about_is_as_tall_as_its_text", crate::theme::set_dark).is_some() {
            return;
        }
        let w = host(cx);
        cx.update_window(w, |_, window, cx| super::open(window, cx)).unwrap();
        draw(cx, w);
        {
            let mut vcx = VisualTestContext::from_window(w, cx);
            let [version, copyright, link, logo, cross] = ["about-version", "about-copyright", "about-oss", "about-logo", "about-cross"].map(|part| vcx.debug_bounds(part).unwrap());
            assert!(logo.left() < copyright.left(), "the room in the drawing stands outside the text: {logo:?}, {copyright:?}");
            assert_eq!(cross.right() - copyright.right(), px(noshape_ui::t().modal.pad - noshape_ui::t().modal.right), "the cross in the corner");
            assert!(version.bottom() <= copyright.top() && copyright.bottom() < link.top(), "the version under the name, the notices last");
            assert!(link.bottom() - version.top() < px(200.), "no empty room: {version:?} to {link:?}");
        }
        assert_about(cx, w);
    }
}
