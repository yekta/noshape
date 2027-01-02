//! Company settings (Onshape: user menu › Company settings; Help
//! enterprise_settings and its images in research ui2-help): a breadcrumb bar
//! "Company settings › <section>" over a left navigation and the section's
//! page. The sections are the Company plan's that work on this computer:
//! Custom properties, Numbering schemes, Release management and Revision
//! tools (users, teams,
//! webhooks and the other cloud sections have no local counterpart).

use crate::actions::CloseWindow;
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

/// The left navigation's sections, in Onshape's order.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Section {
    CustomProperties,
    NumberingSchemes,
    ReleaseManagement,
    RevisionTools,
}

impl Section {
    pub(crate) const ALL: [Section; 4] = [Section::CustomProperties, Section::NumberingSchemes, Section::ReleaseManagement, Section::RevisionTools];

    fn label(self) -> &'static str {
        match self {
            Section::CustomProperties => "Custom properties",
            Section::NumberingSchemes => "Numbering schemes",
            Section::ReleaseManagement => "Release management",
            Section::RevisionTools => "Revision tools",
        }
    }
}

/// Help image (enterprise settings › Revision tools, 1:1): the navigation is
/// 200 px, its rows 30 px of 15 px text.
const NAV_W: f32 = 200.;
const NAV_ROW: f32 = 30.;
/// The breadcrumb bar.
const BAR_H: f32 = 50.;

struct CompanyWindow {
    handle: AnyWindowHandle,
    view: WeakEntity<CompanySettingsView>,
}
impl Global for CompanyWindow {}

/// Opens Company settings at `section` (or brings the open page to the front there).
pub fn show(section: Section, cx: &mut App) {
    if let Some(g) = cx.try_global::<CompanyWindow>() {
        let (handle, view) = (g.handle, g.view.clone());
        let shown = handle.update(cx, |_, window, cx| {
            window.activate_window();
            let _ = view.update(cx, |v, cx| v.go_to(section, cx));
        });
        if shown.is_ok() {
            return;
        }
    }
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(None, noshape_ui::length::page_window(), cx))),
        window_min_size: Some(noshape_ui::length::least_window()),
        #[cfg(target_os = "linux")]
        window_decorations: Some(WindowDecorations::Client),
        app_id: Some("dev.noshape.noshape".into()),
        ..noshape_ui::window_options()
    };
    match crate::os_menu::open_window(options, cx, |window, cx| {
        window.set_window_title(&crate::i18n::window_title("Company settings"));
        let view = cx.new(|cx| CompanySettingsView::new(section, window, cx));
        // The ui-parity driver's state of this window: the section shown, the open dialog and menu, the message.
        let weak = view.downgrade();
        crate::ui_script::register_page(window.window_handle().window_id(), move |window, cx| {
            let section = weak.upgrade().map(|v| v.read(cx).section.label());
            serde_json::json!({
                "focus": { "kind": "none" },
                "dialog": crate::ui_script::open_dialog(),
                "list": crate::os_menu::ui_state(cx).or_else(crate::ui_script::open_list),
                "message": crate::ui_script::window_message(window.window_handle().window_id()),
                "company": { "section": section },
            })
        });
        let fh = view.read(cx).focus.clone();
        window.defer(cx, move |window, cx| fh.focus(window, cx));
        view
    }) {
        Ok((handle, view)) => cx.set_global(CompanyWindow { handle, view: view.downgrade() }),
        Err(e) => log::error!("could not open company settings: {e:#}"),
    }
}

/// Called when a window closed: forgets the page if it was that one.
pub fn forget_if(id: WindowId, cx: &mut App) -> bool {
    let is_company = cx.try_global::<CompanyWindow>().is_some_and(|g| g.handle.window_id() == id);
    if is_company {
        cx.remove_global::<CompanyWindow>();
    }
    is_company
}

pub struct CompanySettingsView {
    section: Section,
    focus: FocusHandle,
    scroll: ScrollHandle,
    release: Entity<crate::release_prefs::ReleasePrefsView>,
    numbering: Entity<crate::numbering_prefs::NumberingPrefsView>,
    revision_tools: Entity<crate::revision_tools::RevisionToolsView>,
    custom: Entity<crate::custom_props::CustomPropsView>,
}

impl CompanySettingsView {
    fn new(section: Section, window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            section,
            focus: cx.focus_handle(),
            scroll: ScrollHandle::new(),
            release: cx.new(|cx| crate::release_prefs::ReleasePrefsView::new(window, cx)),
            numbering: cx.new(|cx| crate::numbering_prefs::NumberingPrefsView::new(window, cx)),
            revision_tools: cx.new(|cx| crate::revision_tools::RevisionToolsView::new(window, cx)),
            custom: cx.new(|cx| crate::custom_props::CustomPropsView::new(window, cx)),
        }
    }

    pub fn go_to(&mut self, section: Section, cx: &mut Context<Self>) {
        if self.section != section {
            self.section = section;
            self.scroll.set_offset(point(px(0.), px(0.)));
        }
        cx.notify();
    }

    fn render_bar(&self) -> AnyElement {
        h_flex()
            .h(px(BAR_H))
            .flex_none()
            .px(noshape_ui::room(10.))
            .gap(noshape_ui::room(8.))
            .bg(noshape_ui::role::surface_quiet())
            .text_size(noshape_ui::text_step(18.))
            .map(|d| if noshape_ui::floating() { noshape_ui::page_bar(d.bg(transparent_black())) } else { d })
            .child(div().text_color(noshape_ui::role::text_secondary()).child("Company settings"))
            .child(crate::ui::glyph("ui-chevron-right", 12., noshape_ui::role::text_secondary()))
            .child(div().font_weight(noshape_ui::medium()).text_color(noshape_ui::role::text_primary()).child(self.section.label()))
            .into_any_element()
    }

    fn render_nav(&self, cx: &mut Context<Self>) -> AnyElement {
        let rows = Section::ALL.into_iter().map(|s| {
            let active = s == self.section;
            if noshape_ui::floating() {
                return noshape_ui::start_nav(div().id(SharedString::from(format!("company-nav-{}", s.label()))), active, false)
                    .px(px(noshape_ui::t().start.nav.inset))
                    .child(s.label())
                    .map(|d| crate::ui_script::mark(d, move || format!("nav:{}", s.label())))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.go_to(s, cx)));
            }
            h_flex()
                .id(SharedString::from(format!("company-nav-{}", s.label())))
                .map(|d| crate::ui_script::mark(d, move || format!("nav:{}", s.label())))
                .h(noshape_ui::md(NAV_ROW))
                .pl(noshape_ui::room(20.))
                .relative()
                .text_size(noshape_ui::text_step(15.))
                .cursor_pointer()
                .when(active, |d| d.font_weight(noshape_ui::semibold()).text_color(noshape_ui::role::accent_fill()).child(div().absolute().left_0().top_0().bottom_0().w(px(noshape_ui::t().release.nav_mark)).bg(noshape_ui::role::accent_fill())))
                .when(!active, |d| d.text_color(noshape_ui::role::text_primary()).hover(|d| d.text_color(noshape_ui::role::accent_fill())))
                .child(s.label())
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.go_to(s, cx)))
        });
        v_flex()
            .shares_rows()
            .w(px(NAV_W))
            .h_full()
            .flex_none()
            .pt(noshape_ui::room(14.))
            .border_r_1()
            .border_color(noshape_ui::rule(noshape_ui::role::release_nav_line()))
            .map(noshape_ui::page_side)
            .children(rows)
            .into_any_element()
    }
}

impl Render for CompanySettingsView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        crate::assets::set_scale_factor(window.scale_factor());
        let page: AnyElement = match self.section {
            Section::NumberingSchemes => self.numbering.clone().into_any_element(),
            Section::ReleaseManagement => self.release.clone().into_any_element(),
            Section::RevisionTools => self.revision_tools.clone().into_any_element(),
            Section::CustomProperties => self.custom.clone().into_any_element(),
        };
        v_flex()
            .size_full()
            .bg(noshape_ui::role::surface_panel())
            .map(noshape_ui::page_ground)
            .text_color(noshape_ui::role::text_primary())
            .track_focus(&self.focus)
            .on_action(cx.listener(|_, _: &CloseWindow, window, _| window.remove_window()))
            .child(crate::preferences_window::account_title_bar(cx))
            .child(self.render_bar())
            .child(
                h_flex().flex_1().min_h_0().items_start().map(noshape_ui::page_room).child(self.render_nav(cx)).child(
                    div()
                        .id("company-content")
                        .shares_rows()
                        .debug_selector(|| "company-page".into())
                        .flex_1()
                        .min_w_0()
                        .h_full()
                        .overflow_y_scroll()
                        .track_scroll(&self.scroll)
                        // Help image: the heading row 10 px under the bar.
                        .pt(noshape_ui::room(10.))
                        .pl(noshape_ui::room(15.))
                        .pr(px(if noshape_ui::floating() { 15. } else { 30. }))
                        .pb(noshape_ui::spaced(40.))
                        .map(noshape_ui::page_sheet)
                        .child(page),
                ),
            )
            // Success toasts ("Noshape Default revision table updated.").
            .relative()
            .children(crate::prefs_general::toast_overlay(cx))
    }
}
