//! Onshape's "My account › Preferences" page as a window (live:
//! shortcuts/32-47, dom/customize-keyboard-shortcuts.txt): the account
//! header, the left navigation (the local pages Profile and Preferences),
//! and the Preferences sections that apply locally: Mouse controls
//! (mouse_prefs.rs), Part Studio settings,
//! Assembly settings, Keyboard shortcuts (tabs, the 472x456 list with
//! Edit / Reset on hover, the legend, Reset all, the "Edit shortcut"
//! popup) and Shortcut toolbars. Opened from the documents page's account
//! menu and from "Customize keyboard shortcuts" in the Shift+/ sheet
//! (scrolled to Keyboard shortcuts, like Onshape's
//! `/user/settings?focusView=customize-keyboard-shortcuts`).

use crate::actions::CloseWindow;
use crate::os_ui as os;
use noshape_ops::prefs::ToolbarPrefs;
use crate::shortcuts::{self, Entry, KeyStyle, Recorded, Tab};
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::{Icon, IconName, WindowExt as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use serde::{Deserialize, Serialize};

const CONTEXT: &str = "Preferences";
/// Left navigation width (live 220 px incl. its 1 px border).
const NAV_W: f32 = 220.;
/// Content inset from the navigation (live: headings' rule starts at 245).
const CONTENT_PAD: f32 = 25.;
/// Keyboard shortcut list (live 472x456).
const LIST_W: f32 = 472.;
const LIST_H: f32 = 456.;
/// "Edit shortcut" popup width.
const POPUP_W: f32 = 600.;

// ----------------------------------------------------------------- prefs

/// Part Studio / Assembly settings of the page.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListPrefs {
    /// "Display parts list properties" (Part Studio parts list).
    #[serde(default)]
    pub parts_list_properties: bool,
    /// "Display instance list properties" (Assembly instance list).
    #[serde(default)]
    pub instance_list_properties: bool,
    /// Drawings › "Background color of model space": Light view (default Dark).
    #[serde(default)]
    pub drawing_light_model_space: bool,
    /// Language › Display language (an `i18n::LANGUAGES` code; None: English).
    #[serde(default)]
    pub language: Option<String>,
    /// Theming › Dark mode, for versions from before `mode`.
    #[serde(default)]
    pub dark_mode: bool,
    /// Theming › Look, once one is picked ([`ListPrefs::picked`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub look: Option<crate::theme::Look>,
    /// The mark of a pick: 0.4.118 to 0.4.121 saved Classic with any other setting, for people who never picked it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub look_picked: bool,
    /// Theming › Light mode, Dark mode or Same as system.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<crate::theme::Shade>,
    /// Environment profile settings: the user's profiles (the default one is
    /// implicit) and the selected one (None: "Noshape (default)").
    #[serde(default)]
    pub env_profiles: Vec<crate::prefs_general::EnvProfile>,
    #[serde(default)]
    pub env_profile: Option<String>,
    /// Feature dialog widths the user dragged, per feature type (live:
    /// `panelLayoutManager.<user>.feature-dialog.<type>` in localStorage).
    #[serde(default)]
    pub feature_dialog_widths: std::collections::BTreeMap<String, u32>,
    /// Updates › off: no checks for a new release (crates/app updates.rs).
    #[serde(default)]
    pub updates_off: bool,
}

fn list_prefs_path() -> std::path::PathBuf {
    crate::paths::config_dir().join("preferences.json")
}

impl ListPrefs {
    pub fn load() -> Self {
        std::fs::read_to_string(list_prefs_path()).ok().and_then(|t| serde_json::from_str::<Self>(&t).ok()).unwrap_or_default().picked()
    }

    /// Without its mark a Classic was never picked; any other look can only have been.
    fn picked(mut self) -> Self {
        self.look = self.look.filter(|look| self.look_picked || *look != crate::theme::Look::Classic);
        self.look_picked = self.look.is_some();
        self
    }

    pub fn save(&self) {
        if let Ok(t) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(list_prefs_path(), t);
        }
    }
}

/// Whether Part Studios show parts list properties (Preferences › Part
/// Studio settings; the parts list's "Show/Hide parts list properties"
/// changes it too).
pub fn parts_list_properties() -> bool {
    ListPrefs::load().parts_list_properties
}

pub fn set_parts_list_properties(on: bool) {
    let mut p = ListPrefs::load();
    p.parts_list_properties = on;
    p.save();
}

pub fn set_instance_list_properties(on: bool) {
    let mut p = ListPrefs::load();
    p.instance_list_properties = on;
    p.save();
}

// ----------------------------------------------------------------- window

/// The page (left navigation) and where to scroll.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Page {
    Profile,
    Preferences,
    /// Preferences, scrolled to Keyboard shortcuts.
    KeyboardShortcuts,
    /// Preferences, scrolled to User export rules (the Export dialogs' "View
    /// export rules"; live: the section after Material libraries).
    ExportRules,
}

struct PrefsWindow {
    handle: AnyWindowHandle,
    view: WeakEntity<PreferencesView>,
}
impl Global for PrefsWindow {}

/// Opens the page (or brings the open one to the front) at `page`.
pub fn show(page: Page, cx: &mut App) {
    if let Some(g) = cx.try_global::<PrefsWindow>() {
        let (handle, view) = (g.handle, g.view.clone());
        let shown = handle.update(cx, |_, window, cx| {
            window.activate_window();
            let _ = view.update(cx, |v, cx| v.go_to(page, cx));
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
        window.set_window_title(&crate::i18n::window_title("My account"));
        let view = cx.new(|cx| PreferencesView::new(page, window, cx));
        // The ui-parity driver's Preferences page (tests/ui-parity/README.md "Documents page and Preferences").
        let weak = view.downgrade();
        crate::ui_script::register_page(window.window_handle().window_id(), move |window, cx| {
            weak.upgrade().map(|v| {
                v.update(cx, |_, cx| cx.notify());
                v.read(cx).ui_state(window, cx)
            }).unwrap_or(serde_json::Value::Null)
        });
        let fh = view.read(cx).focus.clone();
        window.defer(cx, move |window, cx| fh.focus(window, cx));
        view
    }) {
        Ok((handle, view)) => cx.set_global(PrefsWindow { handle, view: view.downgrade() }),
        Err(e) => log::error!("could not open the preferences window: {e:#}"),
    }
}

/// Called when a window closed: forgets the page if it was that one.
pub fn forget_if(id: WindowId, cx: &mut App) -> bool {
    let is_prefs = cx.try_global::<PrefsWindow>().is_some_and(|g| g.handle.window_id() == id);
    if is_prefs {
        cx.remove_global::<PrefsWindow>();
    }
    is_prefs
}

/// The account pages' title bar: the logo, and the user at the right.
pub fn account_title_bar(cx: &App) -> AnyElement {
    noshape_ui::title_bar(|bar| bar.h(px(crate::ui::navbar_h())).bg(noshape_ui::role::surface_title_bar()).border_b_1().border_color(noshape_ui::role::border_subtle()))
        .child(
            h_flex()
                .w_full()
                .h_full()
                .child(crate::ui::logo("account-logo", cx).when(!noshape_ui::floating(), |d| d.font_weight(noshape_ui::light())))
                .child(div().flex_1())
                .child(
                    h_flex()
                        .pr(noshape_ui::room(14.))
                        .gap(px(noshape_ui::icon_gap(5.)))
                        .child(crate::assets::icon("user-avatar", 22., cx))
                        .child(div().text_size(noshape_ui::text_step(14.)).text_color(noshape_ui::role::text_primary()).max_w(px(noshape_ui::t().prefs.account)).truncate().child(crate::ui::user_text(noshape_store::local_user_name()))),
                ),
        )
        .into_any_element()
}

/// The open "Edit shortcut" popup.
struct EditShortcut {
    entry: &'static Entry,
    /// The combination pressed (canonical), not yet confirmed.
    pressed: Option<String>,
    /// "Disable shortcut", and its state when the popup opened.
    disable: bool,
    was_disabled: bool,
    /// The ⓘ popover (invalid keys) is shown.
    info: bool,
    /// Takes the key presses while the popup is open.
    _keys: Subscription,
}

impl EditShortcut {
    fn changed(&self) -> bool {
        self.pressed.is_some() || self.disable != self.was_disabled
    }
}

pub struct PreferencesView {
    focus: FocusHandle,
    page: Page,
    scroll: ScrollHandle,
    saved: ListPrefs,
    edited: ListPrefs,
    tab: Tab,
    list_scroll: ScrollHandle,
    edit: Option<EditShortcut>,
    /// Scroll Keyboard shortcuts into view once laid out (as the browser's
    /// `focusView`: its top at the top, or as far as the page scrolls).
    scroll_to_shortcuts: bool,
    /// Scroll to the last sections (User export rules) once laid out.
    scroll_to_end: bool,
    /// Shortcut toolbars: the context shown (0 = Sketch, 1 = Part Studio,
    /// 2 = Assembly).
    toolbar_context: usize,
    /// The assembly's S toolbar (skb, assembly_toolbar.rs): saved and draft.
    asm_toolbar: crate::assembly_view::AsmToolbarPrefs,
    asm_toolbar_draft: crate::assembly_view::AsmToolbarPrefs,
    /// Saved toolbar preferences, and the Shortcut toolbars draft that
    /// "Save shortcut toolbar settings" writes (live: ticks apply on Save).
    toolbar: ToolbarPrefs,
    /// Toolbars › Reset to defaults was clicked: greyed for the rest of the visit (live prefs-toolbars-reset).
    toolbars_reset: bool,
    toolbar_draft: ToolbarPrefs,
    /// A tick was clicked since the last save (live: unticking it again
    /// leaves Save enabled, dk-pref-save-disabled).
    toolbar_dirty: bool,
    name: Entity<InputState>,
    name_saved: String,
    /// Material libraries section (material_prefs.rs).
    materials: Entity<crate::material_prefs::MaterialLibrariesView>,
    /// Mouse controls section (mouse_prefs.rs).
    mouse: Entity<crate::mouse_prefs::MousePrefsView>,
    /// Units section (units_prefs.rs).
    units: Entity<crate::units_prefs::UnitsPrefsView>,
    /// Decimal format section (units_prefs.rs).
    decimal: Entity<crate::units_prefs::DecimalPrefsView>,
    language: Entity<crate::prefs_general::LanguagePrefsView>,
    theming: Entity<crate::theming::ThemingPrefsView>,
    env_profile: Entity<crate::prefs_general::EnvProfilePrefsView>,
    updates: Entity<crate::prefs_general::UpdatesPrefsView>,
    export_rules: Entity<crate::prefs_export_rules::ExportRulesPrefsView>,
    /// Drawings section (drawing_prefs.rs).
    drawings: Entity<crate::drawing_prefs::DrawingPrefsView>,
    _subs: Vec<Subscription>,
}

impl Focusable for PreferencesView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl PreferencesView {
    /// The ui-parity state of the Preferences page: the fields its sections noted as they were drawn.
    fn ui_state(&self, window: &Window, cx: &App) -> serde_json::Value {
        // The page itself holding the focus is live's body: none.
        let focus = if window.focused(cx).is_some() && !self.focus.is_focused(window) { serde_json::json!({ "kind": "other" }) } else { serde_json::json!({ "kind": "none" }) };
        // The sections are separate views drawn in any order: listed as the page shows them.
        const PAGE_ORDER: [&str; 14] = ["Language", "Theming", "Decimal format", "Units", "Mouse controls", "Environment profile settings", "Part Studio settings", "Assembly settings", "Keyboard shortcuts", "Shortcut toolbars", "Toolbars", "Drawings", "Material libraries", "User export rules"];
        // Updates and the look (noshape's own: no Onshape counterpart) are left out.
        let mut fields: Vec<serde_json::Value> = crate::ui_script::take_fields().into_iter().filter(|f| !f["label"].as_str().is_some_and(|l| l.starts_with("Updates › ") || l.starts_with("Look › "))).collect();
        fields.sort_by_key(|f| {
            let section = f["label"].as_str().and_then(|l| l.split(" › ").next()).unwrap_or_default();
            PAGE_ORDER.iter().position(|s| *s == section).unwrap_or(PAGE_ORDER.len())
        });
        // As the page shows them: in the display language (the controls keep their English names as targets); unit
        // names stay English (live prefs-language-save: "Degree", "Millimeter").
        for f in &mut fields {
            let unit = f["label"].as_str().is_some_and(|l| l.starts_with("Units › ") && !l.ends_with("Time format"));
            if let Some(v) = f["value"].as_str().filter(|_| !unit) {
                f["value"] = serde_json::json!(crate::i18n::tr(v));
            }
            // The toolbar's tools by their names on the page.
            if f["label"] == "Shortcut toolbars › Tools"
                && let Some(items) = f["value"].as_array()
            {
                f["value"] = serde_json::json!(items.iter().map(|i| i.as_str().map(crate::i18n::tr).unwrap_or_default()).collect::<Vec<_>>());
            }
            // (Keyboard shortcuts' tab select is read as "Tab" in every language.)
            // (A table's own name is live's reader's, not the page's: English in every language, live prefs-language-save
            // "Material-Bibliotheken › Libraries".)
            if let Some((section, table)) = f["label"].as_str().and_then(|l| l.split_once(" › ")).filter(|(_, t)| matches!(*t, "Libraries" | "Rules")) {
                f["label"] = serde_json::json!(format!("{} › {table}", crate::units_prefs::shown_label(section)));
            } else if let Some(l) = f["label"].as_str().filter(|l| *l != "Keyboard shortcuts › Tab") {
                f["label"] = serde_json::json!(l.split(" › ").map(crate::units_prefs::shown_label).collect::<Vec<_>>().join(" › "));
            } else if f["label"] == "Keyboard shortcuts › Tab" {
                f["label"] = serde_json::json!(format!("{} › Tab", crate::i18n::tr("Keyboard shortcuts")));
            }
        }
        serde_json::json!({
            "focus": focus,
            "dialog": crate::ui_script::open_dialog(),
            "list": crate::os_menu::ui_state(cx).or_else(crate::ui_script::open_list),
            "selection": null,
            "features": null,
            "parts": [],
            "message": crate::ui_script::window_message(window.window_handle().window_id()).or_else(|| crate::prefs_general::shown_toast(cx)),
            "tooltip": null,
            "undo": null,
            "sketch": null,
            "drawing": null,
            "document": null,
            "preferences": { "fields": fields },
        })
    }

    fn new(page: Page, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let name_saved = crate::doc_files::user_name_pref().unwrap_or_default();
        let name = cx.new(|cx| InputState::new(window, cx).placeholder(noshape_store::os_login()).default_value(name_saved.clone()));
        let subs = vec![cx.subscribe_in(&name, window, |_: &mut Self, _, ev: &InputEvent, _, cx| {
            if matches!(ev, InputEvent::Change) {
                cx.notify();
            }
        })];
        let saved = ListPrefs::load();
        crate::theming::follow_system(window, cx).detach();
        let mut this = Self {
            focus: cx.focus_handle(),
            page,
            scroll: ScrollHandle::new(),
            saved: saved.clone(),
            edited: saved,
            tab: Tab::General,
            list_scroll: ScrollHandle::new(),
            edit: None,
            scroll_to_shortcuts: false,
            scroll_to_end: false,
            toolbar_context: 0,
            toolbar: ToolbarPrefs::load(),
            toolbars_reset: false,
            toolbar_draft: ToolbarPrefs::load(),
            toolbar_dirty: false,
            asm_toolbar: crate::assembly_view::AsmToolbarPrefs::load(),
            asm_toolbar_draft: crate::assembly_view::AsmToolbarPrefs::load(),
            name,
            name_saved,
            materials: cx.new(crate::material_prefs::MaterialLibrariesView::new),
            mouse: cx.new(|_| crate::mouse_prefs::MousePrefsView::new()),
            units: cx.new(|_| crate::units_prefs::UnitsPrefsView::new()),
            decimal: cx.new(|_| crate::units_prefs::DecimalPrefsView::default()),
            language: cx.new(|_| crate::prefs_general::LanguagePrefsView::default()),
            theming: cx.new(crate::theming::ThemingPrefsView::new),
            env_profile: cx.new(|_| crate::prefs_general::EnvProfilePrefsView::default()),
            updates: cx.new(|_| crate::prefs_general::UpdatesPrefsView),
            export_rules: cx.new(|_| crate::prefs_export_rules::ExportRulesPrefsView),
            drawings: cx.new(|_| crate::drawing_prefs::DrawingPrefsView::new()),
            _subs: subs,
        };
        this.go_to(page, cx);
        this
    }

    fn go_to(&mut self, page: Page, cx: &mut Context<Self>) {
        self.page = page;
        match page {
            // The sections are the scroll area's children: Keyboard shortcuts is the fourth.
            Page::KeyboardShortcuts => self.scroll_to_shortcuts = true,
            Page::ExportRules => self.scroll_to_end = true,
            _ => self.scroll.set_offset(point(px(0.), px(0.))),
        }
        cx.notify();
    }

    // ------------------------------------------------------------ edit popup

    fn open_edit(&mut self, entry: &'static Entry, window: &mut Window, cx: &mut Context<Self>) {
        let was_disabled = shortcuts::current().is_disabled(entry);
        let view = cx.entity().downgrade();
        let wid = window.window_handle().window_id();
        // The focused box takes every key press (also those bound to
        // commands, like Ctrl+Q), as the browser's input does.
        let keys = cx.intercept_keystrokes(move |ev, window, cx| {
            if window.window_handle().window_id() != wid {
                return;
            }
            let Some(view) = view.upgrade() else { return };
            cx.stop_propagation();
            let k = ev.keystroke.clone();
            view.update(cx, |this, cx| this.on_key(&k, cx));
        });
        self.edit = Some(EditShortcut { entry, pressed: None, disable: was_disabled, was_disabled, info: false, _keys: keys });
        cx.notify();
    }

    fn on_key(&mut self, k: &Keystroke, cx: &mut Context<Self>) {
        match shortcuts::record(k) {
            Recorded::Key(key) => {
                if let Some(ed) = &mut self.edit {
                    ed.pressed = Some(key);
                }
                cx.notify();
            }
            Recorded::Confirm => self.confirm_edit(cx),
            Recorded::Cancel => self.close_edit(cx),
            Recorded::Ignored => {}
        }
    }

    /// ✓ / Enter: saves right away (greyed until something changed).
    fn confirm_edit(&mut self, cx: &mut Context<Self>) {
        let Some(ed) = self.edit.as_ref().filter(|e| e.changed()) else { return };
        let (entry, key, disable) = (ed.entry, ed.pressed.clone(), ed.disable);
        shortcuts::update(cx, |s| {
            s.assign(entry, key, disable);
        });
        self.close_edit(cx);
    }

    fn close_edit(&mut self, cx: &mut Context<Self>) {
        self.edit = None;
        cx.notify();
    }

    /// The popup's Reset to default: the default key in the field (an unassigned default resets at once).
    fn reset_in_popup(&mut self, entry: &'static Entry, cx: &mut Context<Self>) {
        let Some(key) = entry.default.and_then(shortcuts::canonical_str) else {
            self.reset_entry(entry, cx);
            self.close_edit(cx);
            return;
        };
        if let Some(ed) = &mut self.edit {
            ed.pressed = Some(key);
            ed.disable = false;
        }
        cx.notify();
    }

    fn reset_entry(&mut self, entry: &'static Entry, cx: &mut Context<Self>) {
        shortcuts::update(cx, |s| s.reset(entry));
        cx.notify();
    }

    fn confirm_reset_all(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.edit = None;
        // Onshape: a Bootstrap modal near the top.
        window.open_dialog(cx, |dialog, _, cx| {
            os::modal(dialog, "Reset shortcuts to defaults?", 600.)
                .child(noshape_ui::modal_words_body().child("Are you sure you want to reset all keyboard shortcuts to default values?"))
                .footer(os::modal_footer().child(os::modal_ok(os::primary_button("kb-reset-all-ok", "Reset"))).child(os::modal_cancel(os::cancel_button("kb-reset-all-cancel", "Cancel", cx))))
                .on_ok(|_, window, cx| {
                    shortcuts::update(cx, |s| s.reset_all());
                    window.refresh();
                    true
                })
        });
        cx.notify();
    }

    // ------------------------------------------------------------ rendering

    fn render_title_bar(&self, cx: &App) -> AnyElement {
        account_title_bar(cx)
    }

    fn render_header(&self) -> AnyElement {
        h_flex()
            .h(px(noshape_ui::t().prefs.band))
            .flex_none()
            .pl(noshape_ui::room(10.))
            .gap(noshape_ui::room(15.))
            .border_b_1()
            .border_color(noshape_ui::role::border_pane())
            .text_size(noshape_ui::text_step(24.))
            .map(noshape_ui::page_bar)
            .map(|d| {
                if !noshape_ui::floating() {
                    return d.child(div().font_weight(noshape_ui::medium()).text_color(noshape_ui::role::text_emphasis()).child("My account"));
                }
                d.child(div().text_color(noshape_ui::role::text_secondary()).child("My account")).child(crate::ui::glyph("ui-chevron-right", 12., noshape_ui::role::text_secondary()))
            })
            .child(div().map(|d| if noshape_ui::floating() { d.font_weight(FontWeight(noshape_ui::t().font.weight.medium)).text_color(noshape_ui::role::text_primary()) } else { d.text_color(noshape_ui::role::text_secondary()) }).child(match self.page {
                Page::Profile => crate::ui::spec_text("Profile"),
                // Live German (locales/de_DE-prefs-units): "Mein Konto
                // Preferences", the page name left in English (the left list
                // reads "Voreinstellungen"); French translates it (prefs/1886).
                _ if crate::i18n::current() == "de" => crate::ui::user_text("Preferences"),
                _ => crate::ui::spec_text("Preferences"),
            }))
            .into_any_element()
    }

    fn render_nav(&self, cx: &mut Context<Self>) -> AnyElement {
        let item = |id: &'static str, label: &'static str, page: Page, active: bool, cx: &mut Context<Self>| {
            if noshape_ui::floating() {
                return noshape_ui::start_nav(div().id(id), active, false)
                    .px(px(noshape_ui::t().start.nav.inset))
                    .child(label)
                    .map(|d| crate::ui_script::mark(d, move || format!("nav:{label}")))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.go_to(page, cx)));
            }
            div()
                .id(id)
                .h(noshape_ui::item_height(27.))
                .pl(noshape_ui::room(10.))
                .flex()
                .items_center()
                // Live navigation/61: 14 px.
                .text_size(noshape_ui::text_step(14.))
                .text_color(noshape_ui::role::text_primary())
                .cursor_pointer()
                .when(active, |d| d.bg(noshape_ui::role::accent_outline()).font_weight(noshape_ui::bold()))
                .when(!active, |d| d.hover(|d| d.text_color(noshape_ui::role::accent_fill())))
                .child(label)
                .map(|d| crate::ui_script::mark(d, move || format!("nav:{label}")))
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.go_to(page, cx)))
        };
        let on_profile = self.page == Page::Profile;
        v_flex()
            .shares_rows()
            .w(px(NAV_W))
            .h_full()
            .flex_none()
            .pt(noshape_ui::room(10.))
            .border_r_1()
            .border_color(noshape_ui::role::border_pane())
            .map(noshape_ui::page_side)
            .child(item("nav-profile", "Profile", Page::Profile, on_profile, cx))
            .child(item("nav-preferences", "Preferences", Page::Preferences, !on_profile, cx))
            .into_any_element()
    }

    /// A section heading: 18 px / 500 over a 1 px `#333` rule.
    pub fn heading(title: impl Into<SharedString>, extra: Option<AnyElement>) -> Div {
        Self::heading_at(15., title, extra)
    }

    /// [`Self::heading`], its text `left` in.
    pub fn heading_at(left: f32, title: impl Into<SharedString>, extra: Option<AnyElement>) -> Div {
        let title: SharedString = title.into();
        crate::ui_script::set_section(&title);
        v_flex().child(
            h_flex()
                .h(noshape_ui::item_height(32.))
                .pl(noshape_ui::room(left))
                .gap(noshape_ui::after_page_name(6.))
                .border_b_1()
                .border_color(noshape_ui::role::text_primary())
                .map(noshape_ui::page_section)
                .child(div().text_size(noshape_ui::text_step(18.)).font_weight(noshape_ui::medium()).text_color(noshape_ui::role::text_primary()).map(noshape_ui::page_section_name).child(title))
                .children(extra),
        )
    }

    /// A browser checkbox (13 px, `#767676` outline) with its 13.33 px label.
    fn checkbox(id: &'static str, label: &'static str, on: bool) -> Stateful<Div> {
        let name = crate::ui_script::note_control(label, "checkbox", serde_json::json!(on));
        Self::checkbox_named(id, label, on, name)
    }

    /// [`Self::checkbox`] of a popup (the Edit shortcut one): clickable by name but no field of the page (its modal
    /// lists it).
    fn popup_checkbox(id: &'static str, label: &'static str, on: bool) -> Stateful<Div> {
        Self::checkbox_named(id, label, on, crate::ui_script::in_section(label))
    }

    fn checkbox_named(id: &'static str, label: &'static str, on: bool, name: String) -> Stateful<Div> {
        let line = h_flex()
            .id(id)
            .map(|d| crate::ui_script::mark(d, || format!("checkbox:{name}")))
            .h(noshape_ui::item_height(27.))
            .gap(noshape_ui::check_gap(4.))
            .cursor_pointer()
            .text_size(noshape_ui::text_step(13.33))
            .text_color(noshape_ui::role::text_primary())
            .map(noshape_ui::page_check);
        noshape_ui::page_setting(line, noshape_ui::page_switch(Self::checkbox_box(on), on), label)
    }

    /// "Save … settings": Onshape's primary button, faded until changed.
    pub(crate) fn save_button(id: &'static str, label: impl Into<SharedString>, enabled: bool) -> Stateful<Div> {
        let label: SharedString = label.into();
        let name = crate::ui_script::note_control(&label, "button", serde_json::json!(enabled));
        let button = div().id(id).debug_selector(|| format!("button:{name}")).map(|d| crate::ui_script::mark(d, || format!("button:{name}")));
        if noshape_ui::floating() {
            return noshape_ui::page_button(button, enabled).child(label);
        }
        button
            .h(noshape_ui::item_height(34.))
            .px(noshape_ui::room(11.))
            .flex()
            .items_center()
            .rounded(noshape_ui::corner(3.))
            .bg(if enabled { noshape_ui::role::action_fill() } else { noshape_ui::role::action_disabled() })
            .text_size(noshape_ui::text_step(14.))
            .text_color(if enabled { noshape_ui::role::text_on_accent() } else { noshape_ui::role::action_disabled_text() })
            .when(enabled, |d| d.cursor_pointer().hover(|d| d.bg(noshape_ui::role::action_hover())))
            .child(label)
    }

    fn render_list_settings(&self, cx: &mut Context<Self>) -> (AnyElement, AnyElement) {
        let ps = self.edited.parts_list_properties;
        let asm = self.edited.instance_list_properties;
        let ps_changed = ps != self.saved.parts_list_properties;
        let asm_changed = asm != self.saved.instance_list_properties;
        let part_studio = Self::heading("Part Studio settings", None)
            .child(div().mt(noshape_ui::room(14.)).pl(noshape_ui::room(15.)).child(Self::checkbox("pref-parts-props", "Display parts list properties", ps).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                this.edited.parts_list_properties = !this.edited.parts_list_properties;
                cx.notify();
            }))))
            .child(h_flex().mt(noshape_ui::room(25.)).pl(noshape_ui::room(15.)).child(Self::save_button("pref-save-ps", "Save Part Studio settings", ps_changed).when(ps_changed, |b| {
                b.on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    set_parts_list_properties(this.edited.parts_list_properties);
                    this.saved.parts_list_properties = this.edited.parts_list_properties;
                    crate::prefs_general::toast(crate::i18n::tr("Part Studio settings updated."), cx);
                    cx.notify();
                }))
            })))
            .into_any_element();
        let assembly = Self::heading("Assembly settings", None)
            .mt(noshape_ui::section_gap(38.))
            .child(div().mt(noshape_ui::room(14.)).pl(noshape_ui::room(15.)).child(Self::checkbox("pref-instance-props", "Display instance list properties", asm).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                this.edited.instance_list_properties = !this.edited.instance_list_properties;
                cx.notify();
            }))))
            .child(h_flex().mt(noshape_ui::room(25.)).pl(noshape_ui::room(15.)).child(Self::save_button("pref-save-asm", "Save assembly settings", asm_changed).when(asm_changed, |b| {
                b.on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    set_instance_list_properties(this.edited.instance_list_properties);
                    this.saved.instance_list_properties = this.edited.instance_list_properties;
                    crate::prefs_general::toast(crate::i18n::tr("Assembly settings updated."), cx);
                    cx.notify();
                }))
            })))
            .into_any_element();
        // The checkboxes sit 15 px in, under the heading text.
        (div().child(part_studio).into_any_element(), div().child(assembly).into_any_element())
    }

    fn render_shortcuts(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let s = shortcuts::current();
        crate::ui_script::set_section("Keyboard shortcuts");
        crate::ui_script::note_control("Tab", "select", serde_json::json!(self.tab.label()));
        let tabs: Vec<AnyElement> = Tab::CUSTOMIZE.iter().map(|&t| {
            let on = t == self.tab;
            let tab = div().id(SharedString::from(format!("kb-tab-{}", t.label()))).map(|d| crate::ui_script::mark(d, || format!("button:{}", crate::ui_script::in_section(t.label()))));
            let tab = match noshape_ui::floating() {
                true => noshape_ui::page_tab(tab, on),
                false => tab
                    .h_full()
                    .px(noshape_ui::room(5.))
                    .flex()
                    .items_center()
                    .cursor_pointer()
                    .text_size(noshape_ui::text_step(14.7))
                    .text_color(if on { noshape_ui::role::accent_fill() } else { noshape_ui::role::text_primary() })
                    .when(on, |d| d.font_weight(noshape_ui::medium()).border_b_3().pt(noshape_ui::room(3.)).border_color(noshape_ui::role::accent_fill()))
                    .when(!on, |d| d.hover(|d| d.text_color(noshape_ui::role::accent_fill()))),
            };
            tab
                .child(t.label())
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.tab = t;
                    this.edit = None;
                    this.list_scroll.set_offset(point(px(0.), px(0.)));
                    cx.notify();
                }))
                .into_any_element()
        }).collect();
        let rows: Vec<AnyElement> = shortcuts::entries(self.tab).map(|e| self.render_row(e, &s, cx)).collect();
        // After the rows (live: the customized rows, then Reset all).
        crate::ui_script::note_control("Reset all", "button", serde_json::json!(true));
        let list = div()
            .id("kb-list")
            .mt(noshape_ui::room(11.))
            .map(|d| if noshape_ui::floating() { d.w_0().min_w_full() } else { d.w(px(LIST_W)) })
            .h(px(LIST_H))
            .border_1()
            .border_color(noshape_ui::role::border_subtle())
            .map(noshape_ui::page_box)
            .overflow_y_scroll()
            .track_scroll(&self.list_scroll)
            .child(v_flex().pt(noshape_ui::room(6.)).pb(noshape_ui::room(6.)).children(rows))
            .vertical_scrollbar(&self.list_scroll);
        let left = v_flex()
            // As wide as its tabs need: some languages' are wider than the list.
            .map(|d| if noshape_ui::floating() { d.min_w(px(LIST_W)) } else { d.w(px(LIST_W)) })
            .flex_none()
            .child(h_flex().h(noshape_ui::lg(35.)).gap(noshape_ui::room(15.)).items_end().border_b_1().border_color(noshape_ui::role::border_subtle()).map(noshape_ui::page_line).when(noshape_ui::floating(), |d| d.joined()).children(tabs))
            .child(list);
        let right = v_flex()
            .ml(noshape_ui::room(20.))
            .flex_none()
            .child(h_flex().child(div().map(|d| crate::ui_script::mark(d, || format!("button:{}", crate::ui_script::in_section("Reset all")))).child(os::primary_button("kb-reset-all", "Reset all").on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.confirm_reset_all(window, cx))))))
            .child(Self::legend(cx));
        let help = crate::ui::help_link("Keyboard shortcuts", div()).child(crate::assets::icon("help-gray", 18., cx)).into_any_element();
        let popup = self.render_popup(window, cx);
        Self::heading("Keyboard shortcuts", Some(help))
            .mt(noshape_ui::section_gap(38.))
            .relative()
            .child(h_flex().mt(noshape_ui::room(16.)).pl(noshape_ui::room(15.)).items_start().child(left).child(right))
            .children(popup)
            .into_any_element()
    }

    /// Customized / Onshape default / Disabled / Has conflict / *.
    fn legend(cx: &App) -> AnyElement {
        let row = |chip: AnyElement, label: &'static str| h_flex().gap(noshape_ui::room(5.)).child(chip).child(div().text_size(noshape_ui::text_step(13.33)).font_weight(noshape_ui::semibold()).text_color(noshape_ui::role::text_primary()).map(noshape_ui::page_label).child(label));
        v_flex()
            .mt(noshape_ui::room(20.))
            .w(px(noshape_ui::t().prefs.legend))
            .pt(noshape_ui::room(15.))
            .pb(noshape_ui::room(14.))
            .px(noshape_ui::room(12.))
            .gap(noshape_ui::room(14.))
            .border_1()
            .border_color(noshape_ui::role::text_primary())
            .rounded(noshape_ui::corner(4.))
            .map(noshape_ui::page_box)
            .child(row(key_chip("example", KeyStyle::Customized).into_any_element(), "Customized"))
            .child(row(key_chip("example", KeyStyle::Default).into_any_element(), "Noshape default"))
            .child(row(key_chip("example", KeyStyle::Disabled).into_any_element(), "Disabled"))
            .child(row(crate::assets::icon("shortcut-conflict", 18., cx), "Has conflict").mt(noshape_ui::spaced(-4.)))
            .child(h_flex().mt(noshape_ui::spaced(-4.)).gap(noshape_ui::room(5.)).text_size(noshape_ui::text_step(13.33)).text_color(noshape_ui::role::text_primary()).child("*").child(div().font_weight(noshape_ui::semibold()).child("applies in drawing sketches")))
            .into_any_element()
    }

    fn render_row(&self, e: &'static Entry, s: &shortcuts::Shortcuts, cx: &mut Context<Self>) -> AnyElement {
        let style = s.style(e);
        let key = s.key(e);
        let chips: Vec<AnyElement> = match &key {
            Some(k) => shortcuts::key_chips(k).into_iter().map(|c| key_chip(c, style).into_any_element()).collect(),
            None => vec![key_chip("Unassigned", style).into_any_element()],
        };
        let customized = s.is_customized(e);
        // Live (prefs-shortcut-disable): a disabled row keeps its greyed chips, has no reset icon (Edit's Disable
        // shortcut box brings it back) and reads as no key.
        let disabled = style == KeyStyle::Disabled;
        // A changed row as it shows (the rest are Onshape's defaults).
        if customized {
            crate::ui_script::note_control(e.name, "shortcut", serde_json::json!(key.as_deref().filter(|_| !disabled).map(shortcuts::key_text)));
        }
        let group = SharedString::from(format!("kb-row-{}", e.id));
        h_flex()
            .id(SharedString::from(format!("kb-{}", e.id)))
            .group(group.clone())
            .h(noshape_ui::md(if key.is_some() { 37. } else { 35. }))
            .flex_none()
            .child(h_flex().w(px(noshape_ui::t().prefs.chips)).flex_none().justify_end().gap(noshape_ui::room(4.)).children(chips))
            .child(div().ml(noshape_ui::room(13.)).text_size(noshape_ui::text_step(14.)).text_color(noshape_ui::role::text_primary()).child(e.name))
            .when(s.has_conflict(e), |d| d.child(div().ml(noshape_ui::room(6.)).child(crate::assets::icon("shortcut-conflict", 16., cx))))
            .child(
                div()
                    .id(SharedString::from(format!("kb-edit-{}", e.id)))
                    .map(|d| crate::ui_script::mark(d, || format!("button:{}", crate::ui_script::in_section(&format!("Edit {}", e.name)))))
                    .ml(noshape_ui::after_page_name(8.))
                    .cursor_pointer()
                    .opacity(0.)
                    .group_hover(group.clone(), |d| d.opacity(1.))
                    .map(noshape_ui::quiet_icon)
                    .child(crate::assets::icon("shortcut-edit", 18., cx))
                    .tooltip(crate::ui::tooltip("Edit"))
                    .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| this.open_edit(e, window, cx))),
            )
            .when(customized && !disabled, |d| {
                d.child(
                    div()
                        .id(SharedString::from(format!("kb-reset-{}", e.id)))
                        .map(|d| crate::ui_script::mark(d, || format!("button:{}", crate::ui_script::in_section(&format!("Reset {}", e.name)))))
                        .ml(noshape_ui::room(12.))
                        .cursor_pointer()
                        .opacity(0.)
                        .group_hover(group, |d| d.opacity(1.))
                        .map(noshape_ui::quiet_icon)
                        .child(crate::assets::icon("shortcut-reset", 18., cx))
                        .tooltip(crate::ui::tooltip("Reset"))
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.reset_entry(e, cx))),
                )
            })
            .into_any_element()
    }

    /// The 600 px "Edit shortcut: <name>" popup, at the top of the
    /// Keyboard shortcuts section, centered in the window.
    fn render_popup(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let ed = self.edit.as_ref()?;
        let s = shortcuts::current();
        let entry = ed.entry;
        let changed = ed.changed();
        let conflicts = ed.pressed.as_ref().map(|k| s.conflicts_for(entry, k)).unwrap_or_default();
        let can_reset = s.is_customized(entry);
        let width = f32::from(window.viewport_size().width);
        let left = ((width - POPUP_W) / 2.0 - NAV_W - CONTENT_PAD).max(0.0);
        let text = ed.pressed.as_deref().map(shortcuts::key_text).unwrap_or_default();
        // The alert as the page's message, its names after the sentence (live prefs-shortcut-edit-conflict).
        match conflicts.as_slice() {
            [] => {}
            [o] => crate::ui_script::note_message(conflict_text(o.name)),
            many => crate::ui_script::note_message(format!("{} {}", conflict_text(""), many.iter().map(|o| o.name).collect::<Vec<_>>().join(" "))),
        }
        crate::ui_script::note_dialog(|| {
            // Live prefs-shortcut-disable: with Disable shortcut ticked the hint and Reset to default go.
            let disabled: Vec<&str> = [(!changed).then_some("Confirm"), (!can_reset && !ed.disable).then_some("Reset to default")].into_iter().flatten().collect();
            let buttons: &[&str] = if ed.disable { &["Confirm", "Cancel"] } else { &["Confirm", "Cancel", "Reset to default"] };
            let hint = (!ed.disable).then_some("Press desired key combination and confirm");
            serde_json::json!({ "kind": "modal", "title": format!("Edit shortcut: {}", entry.name), "fields": [{ "label": "Shortcut", "kind": "input", "value": text }, { "label": "Disable shortcut", "kind": "checkbox", "value": ed.disable }], "buttons": buttons, "disabled": disabled, "ok": if changed { "enabled" } else { "disabled" }, "text": hint })
        });
        // ✓: green `#009400` (faded until something changed), ✕: `#bd3039`.
        let ok = div()
            .id("kb-edit-ok")
            .map(|d| crate::ui_script::mark(d, || "button:Keyboard shortcuts › Confirm".into()))
            .w(noshape_ui::length::slot_lg())
            .h(noshape_ui::item_height(25.))
            .flex()
            .items_center()
            .justify_center()
            .map(|d| match noshape_ui::floating() {
                true => noshape_ui::accept_box(d, !changed, true),
                false => d.bg(noshape_ui::role::success_fill()).when(!changed, |d| d.opacity(noshape_ui::faded(0.2))),
            })
            .when(changed, |d| d.cursor_pointer())
            .child(noshape_ui::accept_sign(Icon::new(IconName::Check).size(noshape_ui::glyph_step(18.)).text_color(noshape_ui::role::text_on_accent())))
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.confirm_edit(cx)));
        let close = div()
            .id("kb-edit-cancel")
            .map(|d| crate::ui_script::mark(d, || "button:Keyboard shortcuts › Cancel".into()))
            .size(noshape_ui::xs(22.))
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .when(noshape_ui::floating(), |d| noshape_ui::cancel_box(d, true))
            .child(match noshape_ui::floating() {
                true => noshape_ui::cancel_sign(div()),
                false => os::glyph(CROSS, 14., noshape_ui::role::danger_fill()).into_any_element(),
            })
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.close_edit(cx)));
        let field = div()
            .w(px(noshape_ui::t().prefs.keys_field))
            .h(noshape_ui::item_height(34.))
            .flex()
            .items_center()
            .justify_center()
            .rounded(noshape_ui::corner(4.))
            .border(px(if noshape_ui::floating() { noshape_ui::t().size.border } else { 2. }))
            .border_color(noshape_ui::role::border_focus())
            .text_size(noshape_ui::text_step(14.))
            .text_color(noshape_ui::role::text_primary())
            .child(text);
        let info = div()
            .id("kb-edit-info")
            .relative()
            .ml(noshape_ui::room(6.))
            .child(crate::assets::icon("info", 18., cx))
            .on_hover(cx.listener(|this, hovered: &bool, _, cx| {
                if let Some(ed) = &mut this.edit {
                    ed.info = *hovered;
                }
                cx.notify();
            }))
            .when(ed.info, |d| d.child(invalid_keys_popover(cx)));
        let echo = ed.pressed.as_ref().map(|k| h_flex().mt(noshape_ui::room(12.)).h(noshape_ui::item_height(26.)).justify_center().gap(noshape_ui::room(4.)).children(shortcuts::key_chips(k).into_iter().map(|c| key_chip(c, KeyStyle::Customized))));
        let alert = (!conflicts.is_empty()).then(|| {
            let names: Vec<&'static str> = conflicts.iter().map(|o| o.name).collect();
            let sentence = match names.as_slice() {
                [one] => crate::ui::text_with_name(conflict_text, &crate::i18n::tr(one)).into_any_element(),
                _ => v_flex().child(conflict_text("")).children(names.iter().map(|n| div().font_weight(noshape_ui::bold()).child(*n))).into_any_element(),
            };
            h_flex()
                .mt(noshape_ui::room(12.))
                .mx(noshape_ui::room(10.))
                .min_h(px(noshape_ui::t().prefs.warning))
                .px(noshape_ui::room(6.))
                .py(noshape_ui::room(6.))
                .items_start()
                .gap(noshape_ui::room(2.))
                .bg(noshape_ui::role::warning_soft())
                .border_1()
                .border_color(noshape_ui::role::border_warning())
                .rounded(noshape_ui::corner(3.))
                .map(noshape_ui::page_warning)
                .child(div().pt(noshape_ui::room(2.)).child(crate::assets::icon("warning", 18., cx)))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .text_size(noshape_ui::text_step(14.))
                        .line_height(noshape_ui::text_line(21.))
                        .text_color(noshape_ui::role::text_primary())
                        .child(sentence),
                )
        });
        let disable = ed.disable;
        let footer = h_flex()
            .mt(noshape_ui::spaced(if ed.pressed.is_some() { 22. } else { 18. }))
            .h(noshape_ui::xs(22.))
            .px(noshape_ui::room(10.))
            .child(Self::popup_checkbox("kb-edit-disable", "Disable shortcut", disable).text_size(noshape_ui::text_step(14.)).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                if let Some(ed) = &mut this.edit {
                    ed.disable = !ed.disable;
                }
                cx.notify();
            })))
            .child(div().flex_1())
            .when(!disable, |d| d.child(
                h_flex()
                    .id("kb-edit-reset")
                    .map(|d| crate::ui_script::mark(d, || "button:Keyboard shortcuts › Reset to default".into()))
                    .gap(noshape_ui::room(6.))
                    .text_size(noshape_ui::text_step(14.))
                    .text_color(if noshape_ui::floating() { noshape_ui::role::text_primary() } else { noshape_ui::role::text_faint() })
                    .map(|d| noshape_ui::off_label(d, !can_reset, 0.6))
                    .child("Reset to default")
                    // Live (studios 2336): only the ↺ reacts, filling the field with the default; Confirm applies it.
                    .child(
                        div()
                            .id("kb-edit-reset-icon")
                            .child(noshape_ui::off_mark(div().child(crate::assets::icon("shortcut-reset", 18., cx)), !can_reset))
                            .when(can_reset, |d| d.cursor_pointer().on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.reset_in_popup(entry, cx)))),
                    ),
            ));
        Some(
            v_flex()
                .id("kb-edit-popup")
                .absolute()
                .top(noshape_ui::spaced(15.))
                .left(px(left))
                .w(px(POPUP_W))
                .pt(noshape_ui::spaced(41.))
                .pb(noshape_ui::room(17.))
                .bg(noshape_ui::role::surface_panel())
                .border_1()
                .border_color(noshape_ui::role::prefs_popup_line())
                .shadow(noshape_ui::large_shadow())
                .map(noshape_ui::page_popup)
                .occlude()
                .on_mouse_down_out(cx.listener(|this, _: &MouseDownEvent, window, cx| {
                    window.press_only_drawn();
                    this.close_edit(cx);
                }))
                .child(h_flex().absolute().top(noshape_ui::spaced(10.)).right(noshape_ui::spaced(14.)).gap(noshape_ui::room(8.)).child(ok).child(close))
                .child(div().h(noshape_ui::item_height(30.)).flex().justify_center().items_center().text_size(noshape_ui::text_step(20.)).text_color(noshape_ui::role::text_primary()).child(format!("Edit shortcut: {}", entry.name)))
                .child(div().mt(noshape_ui::room(3.)).h(noshape_ui::xs(20.)).flex().justify_center().items_center().text_size(noshape_ui::text_step(14.7)).text_color(noshape_ui::role::text_primary()).when(!disable, |d| d.child("Press desired key combination and confirm")))
                .child(h_flex().mt(noshape_ui::room(22.)).justify_center().child(div().w(noshape_ui::spaced(24.))).child(field).child(info))
                .children(echo)
                .children(alert)
                .child(footer)
                .into_any_element(),
        )
    }

    fn render_toolbars(&mut self, cx: &mut Context<Self>) -> AnyElement {
        // Live: Sketch (the default) | Part Studio | Assembly | Drawing.
        let contexts = vec!["Sketch".to_string(), "Part Studio".to_string(), "Assembly".to_string(), "Drawing".to_string()];
        crate::ui_script::set_section("Shortcut toolbars");
        let toolbar = crate::ui_script::note_control("Toolbar", "select", serde_json::json!(contexts.get(self.toolbar_context)));
        let select = os::select_field("tb-context", contexts, self.toolbar_context, {
            let view = cx.entity().downgrade();
            move |i, _, cx| {
                let _ = view.update(cx, |this, cx| {
                    this.toolbar_context = i;
                    cx.notify();
                });
            }
        })
        .w(noshape_ui::length::field_xl())
        .map(|d| crate::ui_script::mark(d, || format!("field:{toolbar}")));
        // Tools that can be on the 5x2 S toolbar (id, name, icon), and the ones shown.
        use crate::preferences_hooks as sc;
        let (items, shown): (Vec<(String, String, SharedString)>, Vec<String>) = if self.toolbar_context == 3 {
            use crate::drawing_keys as dk;
            let all = dk::SHORTCUT_CATALOGUE.iter().map(|t| (t.0.to_string(), t.0.to_string(), crate::assets::icon_path(t.1))).collect();
            (all, self.toolbar_draft.drawing_shortcut_tools(&dk::DEFAULT_SHORTCUT_TOOLS))
        } else if self.toolbar_context == 2 {
            let all = crate::assembly_view::shortcut_catalog().into_iter().map(|(id, name, icon)| (id.to_string(), name.to_string(), crate::assets::icon_path(icon))).collect();
            (all, self.asm_toolbar_draft.shortcut_tools())
        } else if self.toolbar_context == 1 {
            let all = sc::part_studio_toolbar_tools();
            (all, self.toolbar_draft.shortcut_tools())
        } else {
            // Onshape's own list and wording (live: "Extrude", "Revolve" first,
            // "Center point rectangle", "Use").
            let all = sc::sketch_prefs_rows().into_iter().map(|(id, name, icon)| (id, name.to_string(), icon)).collect();
            (all, self.toolbar_draft.sketch_shortcut_tools(&sc::default_sketch_shortcut_names()))
        };
        let context = self.toolbar_context;
        let changed = self.toolbar_dirty || self.toolbar_draft.shortcut_tools != self.toolbar.shortcut_tools || self.toolbar_draft.sketch_shortcut_tools != self.toolbar.sketch_shortcut_tools || self.asm_toolbar_draft.shortcut_tools != self.asm_toolbar.shortcut_tools || self.toolbar_draft.drawing_shortcut_tools != self.toolbar.drawing_shortcut_tools;
        let rows: Vec<AnyElement> = items
            .iter()
            .enumerate()
            .map(|(i, (id, name, icon))| {
                let on = shown.contains(id);
                let id2 = id.clone();
                h_flex()
                    .id(SharedString::from(format!("tb-item-{i}")))
                    .map(|d| crate::ui_script::mark(d, || format!("checkbox:{}", crate::ui_script::in_section(name))))
                    .h(noshape_ui::item_height(26.))
                    .pl(noshape_ui::room(6.))
                    .gap(px(noshape_ui::icon_gap(10.)))
                    .rounded(noshape_ui::sm_corner(0.))
                    .map(|d| noshape_ui::answering(d, false))
                    .cursor_pointer()
                    .child(Self::checkbox_box(on))
                    .child(crate::assets::icon(icon, 20., cx))
                    .child(div().text_size(noshape_ui::text_step(14.)).text_color(noshape_ui::role::text_primary()).child(name.clone()))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        if context == 3 {
                            this.toolbar_draft.toggle_drawing_shortcut(&id2, &crate::drawing_keys::DEFAULT_SHORTCUT_TOOLS);
                        } else if context == 2 {
                            this.asm_toolbar_draft.toggle_shortcut(&id2);
                        } else if context == 1 {
                            this.toolbar_draft.toggle_shortcut(&id2);
                        } else {
                            this.toolbar_draft.toggle_sketch_shortcut(&id2, &sc::default_sketch_shortcut_names());
                        }
                        this.toolbar_dirty = true;
                        cx.notify();
                    }))
                    .into_any_element()
            })
            .collect();
        // Live: the ticked tools in list order (a newly ticked tool takes its list place).
        // Live (z3): every ticked tool in list order, rows of five; no cap.
        // The ticked tools (the preview's), in list order: one field rather than a checkbox per tool.
        crate::ui_script::note_control("Tools", "list", serde_json::json!(items.iter().filter(|(i, _, _)| shown.contains(i)).map(|(_, n, _)| n.clone()).collect::<Vec<_>>()));
        let preview_icons: Vec<SharedString> = items.iter().filter(|(i, _, _)| shown.contains(i)).map(|(_, _, icon)| icon.clone()).collect();
        let preview = div()
            .ml(noshape_ui::room(23.))
            .p(noshape_ui::room(4.))
            .bg(noshape_ui::role::surface_panel())
            .border_1()
            .border_color(noshape_ui::role::border_subtle())
            .shadow(noshape_ui::small_shadow())
            .map(noshape_ui::page_box)
            .map(noshape_ui::grid_box)
            .when(preview_icons.is_empty(), |d| d.child(div().px(noshape_ui::room(6.)).py(noshape_ui::room(8.)).text_size(noshape_ui::text_step(13.)).italic().text_color(noshape_ui::role::text_hint()).map(noshape_ui::empty_line).when(noshape_ui::floating(), |d| d.h(px(noshape_ui::t().size.md.height)).py_0().flex().items_center()).child("No tools added")))
            .child(v_flex().children(preview_icons.chunks(5).map(|row| h_flex().children(row.iter().map(|icon| div().size(noshape_ui::item_height(34.)).flex().items_center().justify_center().child(crate::assets::icon(icon, 20., cx))).collect::<Vec<_>>()))));
        Self::heading("Shortcut toolbars", None)
            .mt(noshape_ui::section_gap(38.))
            .child(div().mt(noshape_ui::room(16.)).pl(noshape_ui::room(16.)).child(select))
            .child(
                h_flex()
                    .mt(noshape_ui::room(6.))
                    .pl(noshape_ui::room(15.))
                    .items_start()
                    .child(div().id("tb-list").w(px(noshape_ui::t().prefs.tools)).h(px(noshape_ui::t().prefs.tools_tall)).border_1().border_color(noshape_ui::role::border_subtle()).map(noshape_ui::page_box).overflow_y_scroll().child(v_flex().py(noshape_ui::room(4.)).children(rows)))
                    .child(preview),
            )
            .child(h_flex().mt(noshape_ui::room(10.)).pl(noshape_ui::room(15.)).child(Self::save_button("tb-save", "Save shortcut toolbar settings", changed).when(changed, |b| {
                b.on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    // Keep the toolbar customizations saved meanwhile (Customize toolbar…).
                    let mut saved = ToolbarPrefs::load();
                    saved.shortcut_tools = this.toolbar_draft.shortcut_tools.clone();
                    saved.sketch_shortcut_tools = this.toolbar_draft.sketch_shortcut_tools.clone();
                    saved.drawing_shortcut_tools = this.toolbar_draft.drawing_shortcut_tools.clone();
                    saved.save();
                    this.toolbar = saved;
                    // The assembly's S toolbar (its other toolbar settings kept).
                    let mut asm = crate::assembly_view::AsmToolbarPrefs::load();
                    asm.shortcut_tools = this.asm_toolbar_draft.shortcut_tools.clone();
                    asm.save();
                    this.asm_toolbar = asm;
                    this.toolbar_dirty = false;
                    crate::prefs_general::toast(crate::i18n::tr("Shortcut toolbar settings updated."), cx);
                    cx.notify();
                }))
            })))
            // Toolbars (live prefs/04): "Reset to defaults" puts the Part Studio
            // and Assembly toolbars back (tool sets, removed tools, Search tools).
            .child(
                Self::heading("Toolbars", None).mt(noshape_ui::section_gap(38.)).child(
                    h_flex().mt(noshape_ui::room(16.)).pl(noshape_ui::room(15.)).child(Self::save_button("tb-reset", "Reset to defaults", !self.toolbars_reset).on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                        if this.toolbars_reset {
                            return;
                        }
                        this.toolbars_reset = true;
                        let mut ps = ToolbarPrefs::load();
                        ps.removed.clear();
                        ps.group_order.clear();
                        ps.hide_search = false;
                        ps.save();
                        this.toolbar = ps;
                        // The assembly toolbar (assembly_toolbar.rs): tool sets, removed
                        // tools and Search tools back; its S toolbar kept, like the Part Studio's.
                        let mut asm = crate::assembly_view::AsmToolbarPrefs::load();
                        asm.order.clear();
                        asm.removed.clear();
                        asm.hide_search = false;
                        asm.save();
                        window.refresh();
                        cx.notify();
                    }))),
                ),
            )
            // Live drawing/482: 15 px to the Drawings heading.
            .child(div().h(noshape_ui::section_gap(15.)))
            .into_any_element()
    }

    pub fn checkbox_box(on: bool) -> Div {
        crate::os_ui::checkbox_box(on)
    }

    fn render_profile(&self, cx: &mut Context<Self>) -> AnyElement {
        let value = self.name.read(cx).value().trim().to_string();
        let changed = value != self.name_saved.trim();
        let os_name = noshape_store::os_user_name();
        Self::heading("Profile", None)
            .child(
                v_flex()
                    .form_row()
                    .mt(noshape_ui::room(14.))
                    .pl(noshape_ui::room(15.))
                    .w(px(noshape_ui::t().prefs.editor))
                    .gap(noshape_ui::room(6.))
                    .child(os::field_label("Name"))
                    .child(os::input_h(Input::new(&self.name), 32.).when(noshape_ui::floating(), |d| d.px(noshape_ui::field_side(0.))).text_size(noshape_ui::text_step(14.)).map(noshape_ui::input_box))
                    .child(div().text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_secondary()).map(noshape_ui::page_note).child(format!("Shown as the author in Versions and history. Leave empty to use your account name ({os_name})."))),
            )
            .child(h_flex().mt(noshape_ui::room(25.)).pl(noshape_ui::room(15.)).child(Self::save_button("profile-save", "Save", changed).when(changed, |b| {
                b.on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                    let v = this.name.read(cx).value().to_string();
                    crate::doc_files::set_user_name_pref(&v);
                    this.name_saved = v.trim().to_string();
                    crate::preferences_hooks::refresh_start_window(cx);
                    window.refresh();
                    cx.notify();
                }))
            })))
            .into_any_element()
    }
}

/// The ✕ of the edit popup.
const CROSS: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="4"><path d="m2.9 2.9 14.2 14.2m0-14.2L2.9 17.1"/></svg>"#;
/// The context menu key (≣) of the invalid keys list.
const MENU_KEY: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" fill="currentColor"><path d="M1.25 1.25h17.5V20H1.25zm1.25 1.25v16.25h15V2.5z"/><path d="M5 6.25h10V7.5H5zM5 10h10v1.25H5zm0 3.75h10V15H5z"/></svg>"#;

/// The Edit shortcut popup's alert: one other action on the key by name; several ("" here) by "multiple shortcuts",
/// their names listed under it.
fn conflict_text(name: &str) -> String {
    if name.is_empty() {
        "Other shortcuts already use this combination. If you confirm, they stop working.".into()
    } else {
        format!("This combination is already in use by {name}. Confirming the changes will disable the shortcut {name}.")
    }
}

/// The ⓘ popover: "The following keys are not valid entries:".
fn invalid_keys_popover(cx: &App) -> AnyElement {
    let chip = |t: &str| key_chip(t.to_string(), KeyStyle::Default).into_any_element();
    let menu = div().h(noshape_ui::item_height(26.)).px(noshape_ui::room(5.)).flex().items_center().border_1().border_b_2().border_color(noshape_ui::role::border_control()).rounded(noshape_ui::corner(2.)).map(|d| noshape_ui::page_key(d, false, false)).child(os::glyph(MENU_KEY, 16., noshape_ui::role::text_primary())).into_any_element();
    let cell = |c: AnyElement| div().w(px(noshape_ui::t().prefs.info_cell)).flex().justify_center().child(c);
    let pairs: Vec<(AnyElement, AnyElement)> = vec![(chip("Win"), chip("num lock")), (chip("backspace"), chip("← ↑ → ↓")), (chip("caps lock"), chip("scroll lock")), (chip("f1-12"), menu)];
    let _ = cx;
    div()
        .absolute()
        .left(px(noshape_ui::t().prefs.info_left))
        .top(px(-noshape_ui::t().prefs.info_up))
        .w(px(noshape_ui::t().prefs.info))
        .py(noshape_ui::room(12.))
        .bg(noshape_ui::role::surface_panel())
        .border_1()
        .border_color(noshape_ui::role::border_field())
        .rounded(noshape_ui::corner(4.))
        .shadow(noshape_ui::menu_shadow())
            .map(noshape_ui::page_popup)
        .child(div().px(noshape_ui::room(14.)).text_size(noshape_ui::text_step(13.33)).text_color(noshape_ui::role::text_primary()).child("The following keys are not valid entries:"))
        .child(v_flex().mt(noshape_ui::room(6.)).gap(noshape_ui::room(8.)).children(pairs.into_iter().map(|(a, b)| h_flex().child(cell(a)).child(cell(b)))))
        .into_any_element()
}

/// A key chip (`span.key`): 26 px, 1 px outline with a 2 px bottom, 14 px
/// text. Customized: blue outline; disabled: gray struck-through text.
pub fn key_chip(text: impl Into<SharedString>, style: KeyStyle) -> Div {
    let border = if style == KeyStyle::Customized { noshape_ui::role::accent_fill() } else { noshape_ui::role::border_control() };
    div()
        .h(noshape_ui::item_height(26.))
        .min_w(noshape_ui::xs(20.))
        .flex_none()
        .px(noshape_ui::room(5.))
        .flex()
        .items_center()
        .justify_center()
        .border_1()
        .border_b_2()
        .border_color(border)
        .rounded(noshape_ui::corner(2.))
        .bg(noshape_ui::role::surface_panel())
        .text_size(noshape_ui::text_step(14.))
        .text_color(if style == KeyStyle::Disabled { noshape_ui::role::text_faint() } else { noshape_ui::role::text_primary() })
        .when(style == KeyStyle::Disabled, |d| d.line_through())
        .map(|d| noshape_ui::page_key(d, style == KeyStyle::Customized, style == KeyStyle::Disabled))
        .child(text.into())
}

impl Render for PreferencesView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        crate::assets::set_scale_factor(window.scale_factor());
        if self.scroll_to_shortcuts {
            // The sections are the scroll area's children: Keyboard shortcuts is the ninth.
            match self.scroll.bounds_for_item(8) {
                Some(section) if self.page != Page::Profile => {
                    let off = self.scroll.offset();
                    let top = section.top() - self.scroll.bounds().top() - off.y;
                    let y = top.min(self.scroll.max_offset().y).max(px(0.));
                    self.scroll.set_offset(point(off.x, -y));
                    self.scroll_to_shortcuts = false;
                }
                _ => window.request_animation_frame(),
            }
        }
        if self.scroll_to_end {
            // User export rules is the 13th section (live: `focusView=export-rules`).
            match self.scroll.bounds_for_item(12) {
                Some(section) if self.page != Page::Profile => {
                    let off = self.scroll.offset();
                    let top = section.top() - self.scroll.bounds().top() - off.y;
                    let y = top.min(self.scroll.max_offset().y).max(px(0.));
                    self.scroll.set_offset(point(off.x, -y));
                    self.scroll_to_end = false;
                }
                _ => window.request_animation_frame(),
            }
        }
        let content: Vec<AnyElement> = if self.page == Page::Profile {
            vec![self.render_profile(cx)]
        } else {
            let (ps, asm) = self.render_list_settings(cx);
            // Live's order (behaviours "My account › Preferences, full page").
            vec![
                self.language.clone().into_any_element(),
                self.theming.clone().into_any_element(),
                self.decimal.clone().into_any_element(),
                self.units.clone().into_any_element(),
                self.mouse.clone().into_any_element(),
                self.env_profile.clone().into_any_element(),
                ps,
                asm,
                self.render_shortcuts(window, cx),
                self.render_toolbars(cx),
                self.drawings.clone().into_any_element(),
                self.materials.clone().into_any_element(),
                self.export_rules.clone().into_any_element(),
                self.updates.clone().into_any_element(),
            ]
        };
        v_flex()
            .size_full()
            .bg(noshape_ui::role::surface_panel())
            .map(noshape_ui::page_ground)
            .text_color(noshape_ui::role::text_primary())
            .key_context(CONTEXT)
            .track_focus(&self.focus)
            .on_action(cx.listener(|_, _: &CloseWindow, window, _| window.remove_window()))
            .relative()
            .child(self.render_title_bar(cx))
            .child(self.render_header())
            .child(
                h_flex()
                    .flex_1()
                    .min_h_0()
                    .items_start()
                    .map(noshape_ui::page_room)
                    .child(self.render_nav(cx))
                    .child(
                        div()
                            .id("prefs-content")
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .flex()
                            .flex_col()
                            .pl(px(CONTENT_PAD))
                            .pr(noshape_ui::spaced(55.))
                            .pt(noshape_ui::spaced(34.))
                            .map(noshape_ui::page_sheet)
                            .shares_rows()
                            .overflow_y_scroll()
                            .track_scroll(&self.scroll)
                            .children(content)
                            .vertical_scrollbar(&self.scroll),
                    ),
            )
            .children(crate::prefs_general::toast_overlay(cx))
    }
}

/// The Export dialogs' "View export rules" (live: a small blue link next to
/// the File name label): opens Preferences at User export rules; the
/// dialog stays open.
pub fn export_rules_link(id: &'static str) -> Stateful<Div> {
    div()
        .id(id)
        .pb(noshape_ui::spaced(1.))
        .text_size(noshape_ui::text_step(12.))
        .text_color(noshape_ui::role::text_action())
        .map(noshape_ui::page_link)
        .cursor_pointer()
        .hover(|d| d.underline())
        .child("View export rules")
        .map(|d| crate::ui_script::mark(d, || "button:View export rules".into()))
        .on_click(|_, _, cx| show(Page::ExportRules, cx))
}

#[cfg(test)]
#[path = "preferences_tests.rs"]
mod look_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use std::prelude::v1::test;

    #[test]
    fn list_prefs_round_trip() {
        let p = ListPrefs { parts_list_properties: true, instance_list_properties: false, ..Default::default() };
        let text = serde_json::to_string(&p).unwrap_or_default();
        assert!(text.contains("partsListProperties"));
        assert_eq!(serde_json::from_str::<ListPrefs>(&text).ok(), Some(p));
        assert_eq!(serde_json::from_str::<ListPrefs>("{}").ok(), Some(ListPrefs::default()));
    }

    #[test]
    fn conflict_alert_bolds_both_names() {
        let (text, places) = crate::i18n::tr_named(conflict_text, "Line*");
        assert_eq!(places.len(), 2);
        assert!(places.iter().all(|place| &text[place.clone()] == "Line*"));
    }
}
