//! noshape: a fast, fully local, parametric CAD application.
// Release builds on Windows are GUI apps (no console window).
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
// `cargo test`/`clippy --all-targets` hit "recursion limit reached while expanding
// `#[test]`" at the default of 128.
#![recursion_limit = "256"]

// The app's base layer (docs/CRATES.md), under its old paths.
use noshape_app_core::{actions, assets, cached_slice, camera_menu, cursor, derived, doc_files, doc_model, file_tab_view, gpu, graphics_prefs, i18n, navigation, notifications, os_menu, os_ui, repair_mode, scene_builder, session, start_library, start_thumbnail, theme, ui, viewport};
// The Drawing studio UI (docs/CRATES.md), under its old paths; what it needs of the app: `register_drawing_hooks`.
use noshape_drawing_ui::{drawing_create, drawing_view};
// The Assembly studio UI (docs/CRATES.md), under its old paths; what it needs of the app: `register_assembly_hooks`.
use noshape_assembly_ui::{assembly_scene, assembly_view};
// The Part Studio UI (docs/CRATES.md), under its old paths; what it needs of the app: `register_part_studio_hooks`.
use noshape_part_studio_ui::part_studio;
// The Variable Studio UI (docs/CRATES.md), under its old paths; what it needs of the app: `register_variable_hooks`.
use noshape_variable_studio_ui::{variable_insert, variable_studio};
// Preferences (docs/CRATES.md), under their old paths; what they need of the app: `register_preferences_hooks`.
use noshape_preferences_ui::{material_libraries, preferences_window, units_prefs};
// Release management (docs/CRATES.md), under its old paths; what it needs of the app: `register_release_hooks`.
use noshape_release_ui::{company_settings, release_dialog, release_settings};
// The Feature Studio UI (docs/CRATES.md), under its old paths; what it needs of the app: `register_feature_studio_hooks`.
use noshape_feature_studio_ui::{feature_studio, fs_notices, fs_search, std_source};
// Versions and history (docs/CRATES.md), under their old paths; what they need of the app: `register_history_hooks`.
use noshape_history_ui::{compare_mode, history_panel};
// The documents page (docs/CRATES.md), under its old path; what it needs of the app: `register_start_hooks`.
use noshape_start_ui::start_window;
mod about;
mod help_menu;
mod system_check;
mod agent_setup;
mod updates;
#[cfg(unix)]
mod quit_signals;
#[cfg(test)]
mod quit_tests;
#[cfg(test)]
mod start_links_tests;
#[cfg(test)]
mod state_tests;
#[cfg(test)]
mod tooltip_rehover_tests;
#[cfg(test)]
mod notification_job_tests;
#[cfg(test)]
mod tab_manager_tests;
#[cfg(test)]
mod workspace_tests;
mod cli_mode;
mod live_server;
mod open_requests;
mod doc_dialogs;
mod shortcuts_page;
mod import_dialog;
mod material_library_view;
mod ref_manager;
mod files;
mod last_viewed;
mod workspace_protection;
mod doc_panels;
mod shortcuts;
mod smoke;
mod soak;
mod ui_script;
mod window_place;
mod tab_manager;
mod tab_thumbs;
mod workspace;

use gpui_kit::component::{Theme, ThemeMode};
use gpui_kit::*;
use std::path::PathBuf;

/// The app's version: the release workflow stamps the tag's (`NOSHAPE_VERSION`,
/// "0.4.3"; "0.0.0-<sha>" for untagged runs), else the crate's.
pub(crate) const VERSION: &str = match option_env!("NOSHAPE_VERSION") {
    Some(v) => v,
    None => env!("CARGO_PKG_VERSION"),
};

/// The build as the documents page shows it, Onshape's "version.commit"
/// ("0.4.4.c8d74e607a47"; the version alone outside a git checkout).
pub(crate) fn build_label() -> String {
    match option_env!("NOSHAPE_COMMIT") {
        Some(c) => format!("{VERSION}.{c}"),
        None => VERSION.to_string(),
    }
}

/// The themes' fonts, bundled so every platform renders the same.
fn load_fonts(cx: &mut App) {
    let fonts: Vec<std::borrow::Cow<'static, [u8]>> = vec![
        std::borrow::Cow::Borrowed(include_bytes!("../assets/fonts/Roboto-Regular.ttf")),
        std::borrow::Cow::Borrowed(include_bytes!("../assets/fonts/Roboto-Medium.ttf")),
        std::borrow::Cow::Borrowed(include_bytes!("../assets/fonts/Roboto-SemiBold.ttf")),
        std::borrow::Cow::Borrowed(include_bytes!("../assets/fonts/Roboto-Bold.ttf")),
        std::borrow::Cow::Borrowed(include_bytes!("../assets/fonts/Roboto-Italic.ttf")),
        // Noshape's own look (tools/fonts/make-ui-font.py).
        std::borrow::Cow::Borrowed(include_bytes!("../assets/fonts/DMSans-Regular.ttf")),
        std::borrow::Cow::Borrowed(include_bytes!("../assets/fonts/DMSans-Medium.ttf")),
        std::borrow::Cow::Borrowed(include_bytes!("../assets/fonts/DMSans-SemiBold.ttf")),
        std::borrow::Cow::Borrowed(include_bytes!("../assets/fonts/DMSans-Bold.ttf")),
        // Rows edited while regeneration is paused (live: bold italic).
        std::borrow::Cow::Borrowed(include_bytes!("../assets/fonts/Roboto-BoldItalic.ttf")),
        // Placeholders (Onshape: `input::placeholder { font-style: italic; font-weight: 300 }`).
        std::borrow::Cow::Borrowed(include_bytes!("../assets/fonts/Roboto-LightItalic.ttf")),
        // Measure values (Onshape's `.measurement-value`: Inconsolata 14 px / 600).
        std::borrow::Cow::Borrowed(include_bytes!("../assets/fonts/Inconsolata-Regular.ttf")),
        std::borrow::Cow::Borrowed(include_bytes!("../assets/fonts/Inconsolata-Bold.ttf")),
        // Tolerance, hole and note symbols, for systems without a symbol font (tools/fonts/make-symbol-font.py).
        std::borrow::Cow::Borrowed(include_bytes!("../assets/fonts/NoshapeSymbols.ttf")),
    ];
    if let Err(e) = cx.text_system().add_fonts(fonts) {
        log::warn!("could not load the UI font: {e:#}");
    }
    // The drawing fonts, for notes and table cells edited in place.
    let drawing: Vec<std::borrow::Cow<'static, [u8]>> = noshape_sketch::text::font_files().map(std::borrow::Cow::Borrowed).collect();
    if let Err(e) = cx.text_system().add_fonts(drawing) {
        log::warn!("could not load the drawing fonts: {e:#}");
    }
}

/// Onshape's light theme (colors from `theme.rs`, which cites the tokens).
fn apply_theme(cx: &mut App) {
    load_fonts(cx);
    Theme::change(ThemeMode::Light, None, cx);
    crate::theme::states_at_once(cx);
    // Preferences › Language and Theming, as saved.
    {
        let prefs = crate::preferences_window::ListPrefs::load();
        crate::i18n::set_current(prefs.language.as_deref().unwrap_or(crate::i18n::DEFAULT));
        if let Err(fault) = noshape_preferences_ui::theming::start(cx) {
            noshape_preferences_ui::theming::say_fault(&String::from(prefs.look), &fault, cx);
        }
        // Company settings: drawings' revision tables follow its template.
        crate::release_settings::release_settings();
    }
    // Live document/70 (Ace): the Feature Studio gutter is 42 px for one-digit
    // line counts, numbers 21 px in, a 14 px fold column, the code 4 px after it,
    // the current line's cell #dcdcdc (patched gpui-base).
    // Feature Studio squiggles show Ace's tooltip, drawn by feature_studio.rs.
    gpui_kit::base::input::set_app_diagnostic_hover(true);
    // Ace's gutter markers (live document/fs-gutter-*): the notice icons, 13 px
    // in the 16 px cell 2 px into the gutter, with Ace's tooltip.
    cx.set_global(gpui_kit::base::input::GutterMarkerRenderer(std::rc::Rc::new(feature_studio::gutter_marker)));
    noshape_app_core::file_tab_view::set_reimport(import_dialog::reimport);
    apply_kit_theme(cx);
}

/// GPUI Kit's theme from the palette in effect: at startup, and again when
/// Preferences › Theming changes (live applies the theme without a reload).
/// In dark mode the light one is kept too, for what stays light (a drawing's
/// panels and their controls, qa DARK-DRAWING-PANEL-CONTROLS).
pub(crate) fn apply_kit_theme(cx: &mut App) {
    let light = gpui_kit::hex_theme_active().then(|| {
        gpui_kit::with_light_colors(|| fill_kit_theme(cx));
        cx.global::<Theme>().clone()
    });
    Theme::set_light_copy(cx, light);
    fill_kit_theme(cx);
}

fn fill_kit_theme(cx: &mut App) {
    let pal = theme::p();
    // Onshape (live dom/caret-inputs.json): `input::placeholder { font-style:
    // italic; font-weight: 300 }` in `rgb(102, 102, 102)`.
    cx.set_global(gpui_kit::base::input::PlaceholderStyle { italic: true, weight: Some(FontWeight::LIGHT), color: Some(noshape_ui::role::text_secondary().into()) });
    // Squiggles (live document/fs-squiggles-zoom8x): errors #df5528, warnings
    // #fcc81a (the kit's theme status colors are a stub without tree-sitter).
    cx.set_global(gpui_kit::base::input::DiagnosticColors { error: gpui_kit::rgb(0xdf5528).into(), warning: gpui_kit::rgb(0xfcc81a).into(), info: gpui_kit::rgb(0x3d8fd1).into(), hint: gpui_kit::rgb(0x3d8fd1).into() });
    let white: Hsla = gpui_kit::rgb_static(0xffffff).into();
    let dark = gpui_kit::hex_theme_active();
    // Live (sketch/13): text selected in a focused field is Chrome's
    // `#3367d1` with white text, `#0a3ea8` in dark (dk-932); code editors
    // keep `t.selection` below (patched gpui-base, vendor/gpui-base).
    cx.set_global(gpui_kit::base::input::PlainSelectionColors { background: gpui_kit::rgb_static(if dark { 0x0a3ea8 } else { 0x3367d1 }).into(), foreground: white });
    // Feature Studio's current-line gutter cell: light #dcdcdc; dark (Ace
    // twilight, live dom/dark-drawing-fs-vs.json) white at 3%.
    let active_cell = if dark { gpui_kit::rgba_static(0xffffff08) } else { gpui_kit::rgb(0xdcdcdc) };
    cx.set_global(gpui_kit::base::input::CodeGutterMetrics { min_digits: 1, number_inset: px(15.), right_margin: px(0.), fold_width: px(14.), text_gap: px(4.), active_background: Some(active_cell.into()), band_to_edge: noshape_ui::floating() });
    if noshape_ui::floating() {
        cx.set_global(gpui_kit::base::input::TextBoxLook { side: px(noshape_ui::t().select.left), bare: noshape_ui::typed_side(0.) });
    }
    cx.set_global(gpui_kit::component::input::FrameColors(noshape_ui::field_frame()));
    cx.set_global(gpui_kit::component::select::CaretIcon(noshape_ui::choice_arrow().map(|side| (crate::assets::icon_path("tool-caret"), side))));
    cx.set_global(gpui_kit::base::FlipPopups(noshape_ui::floating()));
    Theme::update(cx, |t| {
        t.font_family = theme::ui_font().into();
        t.font_size = px(14.);
        let look = noshape_ui::t();
        (t.radius, t.radius_lg) = if noshape_ui::floating() { (px(look.radius.control), px(look.radius.popup)) } else { (px(4.), px(5.)) };
        t.menu = noshape_ui::floating().then(noshape_ui::popup_menu_look);
        t.tip = noshape_ui::floating().then(os_menu::plain_tip);
        t.check = noshape_ui::floating().then(noshape_ui::library_check);
        t.shadow = false;
        t.floating = noshape_ui::floating();
        t.background = pal.app_bg.into();
        t.foreground = pal.text.into();
        t.border = pal.border.into();
        t.window_border = pal.border_strong.into();
        // Primary buttons stay #1651b0 in dark (live dk-910/920: Create,
        // Share, Try Professional).
        let action = &noshape_ui::t().action;
        let [fill, hover, pressed, text] = [action.fill, action.hover, action.pressed, action.text].map(noshape_ui::paint);
        t.primary = fill;
        t.primary_hover = hover;
        t.primary_active = pressed;
        t.primary_foreground = text;
        t.button_primary = fill;
        t.button_primary_hover = hover;
        t.button_primary_active = pressed;
        t.button_primary_foreground = text;
        t.secondary = pal.panel.into();
        t.secondary_hover = pal.panel_hover.into();
        t.secondary_active = pal.panel_active.into();
        t.secondary_foreground = pal.text.into();
        t.button = pal.panel.into();
        t.button_hover = pal.panel_hover.into();
        t.button_active = pal.panel_active.into();
        t.button_foreground = pal.text.into();
        t.popover = pal.panel_raised.into();
        t.popover_foreground = pal.text.into();
        t.muted = pal.panel_hover.into();
        t.muted_foreground = pal.text_muted.into();
        t.input = pal.field_outline.into();
        t.ring = pal.focus.into();
        t.caret = pal.text.into();
        t.title_bar = pal.panel_inactive.into();
        t.title_bar_border = pal.border.into();
        t.accent = noshape_ui::menu_hover(pal.panel_hover.into());
        t.accent_foreground = pal.text.into();
        t.list_hover = pal.row_hover.into();
        t.list_active = pal.accent_soft.into();
        t.list_active_border = pal.accent_soft.into();
        t.tab_bar = pal.tab_bar.into();
        t.tab = pal.tab_inactive.into();
        t.tab_active = pal.panel.into();
        t.tab_foreground = pal.text_muted.into();
        t.tab_active_foreground = pal.text.into();
        t.danger = pal.error.into();
        t.success = pal.success.into();
        t.warning = pal.warning.into();
        t.info = pal.info.into();
        t.link = noshape_ui::role::text_action().into();
        t.scrollbar_thumb = gpui_kit::rgb(0xc1c1c1).into();
        t.scrollbar_thumb_hover = gpui_kit::rgb(0xa8a8a8).into();
        t.selection = noshape_ui::role::accent_outline().into();
        // Feature dialog preview slider: #777 track, white thumb (§1.6).
        let [track, knob] = if noshape_ui::floating() {
            [look.form.foot.track_on, look.form.foot.knob].map(noshape_ui::paint)
        } else {
            [0x777777, 0xffffff].map(|own| gpui_kit::rgb(own).into())
        };
        t.slider_bar = track;
        t.slider_thumb = knob;
        // Modal backdrop: Bootstrap's 50% black, as Onshape's modals.
        t.overlay = gpui_kit::rgba(0x00000080).into();
        // Feature Studio code editor (Onshape's Ace editor, help images):
        // #f0f0f0 gutter, dark line numbers, #ededed current line. Dark: Ace
        // twilight on #333 (live dom/dark-drawing-fs-vs.json): #232323 gutter,
        // #e2e2e2 numbers, the current line white at 3%.
        let (gutter, active, number) = if dark { (0x232323ff, 0xffffff08, 0xe2e2e2ff) } else { (0xf0f0f0ff, 0xedededff, 0x333333ff) };
        let mut code = (*t.highlight_theme).clone();
        code.style.editor_gutter_background = Some(gpui_kit::rgba_static(gutter).into());
        code.style.editor_active_line = Some(gpui_kit::rgba_static(active).into());
        code.style.editor_line_number = Some(gpui_kit::rgba_static(number).into());
        code.style.editor_active_line_number = Some(gpui_kit::rgba_static(number).into());
        if noshape_ui::floating() {
            let look = noshape_ui::t();
            t.scrollbar_thumb = noshape_ui::paint(look.icon.secondary);
            t.scrollbar_thumb_hover = noshape_ui::paint(look.icon.quiet);
            // The code on the same sheet as its toolbar.
            let sheet = Some(noshape_ui::paint(look.surface.panel));
            code.style.editor_background = sheet;
            code.style.editor_gutter_background = sheet;
            code.style.editor_active_line = Some(noshape_ui::paint(look.state.hover));
            code.style.editor_line_number = Some(noshape_ui::paint(look.text.secondary));
            code.style.editor_active_line_number = Some(noshape_ui::paint(look.text.primary));
        }
        t.highlight_theme = std::sync::Arc::new(code);
    });
}

/// What the Drawing studio (noshape-drawing-ui) needs of the app: the workspace, other documents' windows, file tabs,
/// the release log, the documents library, Create version, the export rules link, a preference, the Part Studios'
/// regenerations.
fn register_drawing_hooks() {
    noshape_drawing_ui::drawing_hooks::register(noshape_drawing_ui::drawing_hooks::Hooks {
        import: workspace::request_import,
        open_document_window: |path, gpu, cx| files::open_document_window(path, None, gpu, cx),
        pick_file: |doc, title, kinds, exts, window, cx, on_pick| file_tab_view::pick_file_flyout(doc, title, kinds, exts, window, cx, on_pick),
        release_log: release_dialog::release_log,
        watermark_text: release_dialog::drawing_watermark_text,
        library_docs: || start_library::Library::default().scan(&start_library::ScanInput::current()).docs,
        create_version: history_panel::open_create_version_in,
        export_rules_link: preferences_window::export_rules_link,
        light_model_space: || preferences_window::ListPrefs::load().drawing_light_model_space,
        studio_context: part_studio::committed_context,
        last_viewed_config: release_dialog::last_viewed_config,
    });
}

/// What the Assembly studio (noshape-assembly-ui) needs of the app: other documents' windows, the documents library
/// and its folders, the release dialogs, Create version, tab properties, a preference, the Part Studio's Export and
/// Input propagation dialogs, the Variable Studio's tables.
fn register_assembly_hooks() {
    noshape_assembly_ui::assembly_hooks::register(noshape_assembly_ui::assembly_hooks::Hooks {
        open_document_window: |path, gpu, cx| files::open_document_window(path, None, gpu, cx),
        open_version_window: |path, version, gpu, cx| files::open_version_window(path, version, gpu, cx).map(|(handle, _)| handle),
        library_docs: || start_library::Library::default().scan(&start_library::ScanInput::current()).docs,
        watched_folders: files::watched_folders,
        subfolders: start_window::subfolders,
        file_thumbnail: start_library::file_thumbnail,
        release_part_items: release_dialog::part_items,
        release_tab_items: release_dialog::tab_items,
        open_release_candidate: release_dialog::open_release_candidate,
        open_part_revision_history: release_dialog::open_part_revision_history,
        open_tab_revision_history: release_dialog::open_tab_revision_history,
        last_viewed_config: release_dialog::last_viewed_config,
        create_version: history_panel::open_create_version,
        tab_properties: |doc, tab, window, cx| doc_dialogs::tab_properties(doc, tab, None, window, cx),
        instance_list_properties: || preferences_window::ListPrefs::load().instance_list_properties,
        set_instance_list_properties: preferences_window::set_instance_list_properties,
        open_export_modal: part_studio::export::open_export_modal_with,
        open_propagation_dialog: part_studio::input_propagation::open_propagation_dialog,
        variable_table: |doc, studio, host, window, cx| cx.new(|cx| variable_studio::VariableStudioView::new_in_panel(doc, studio, host, window, cx)).into(),
        readonly_variable_table: |doc, element, r, k, n, cx| variable_insert::readonly_table(doc, variable_insert::InsertTarget::Element(element), r, k, n, cx),
        variable_panel_footer: variable_insert::panel_footer,
    });
    noshape_assembly_ui::assembly_view::decode_cached_display_early();
}

/// What the Part Studio (noshape-part-studio-ui) needs of the app: other documents' windows, the documents library,
/// the release dialogs, Create version, preferences and the shortcuts page, the Variable Studio's tables, Compare and
/// Repair, the added material libraries.
fn register_part_studio_hooks() {
    noshape_part_studio_ui::part_studio_hooks::register(noshape_part_studio_ui::part_studio_hooks::Hooks {
        open_document_window: |path, gpu, cx| files::open_document_window(path, None, gpu, cx),
        library_docs: || start_library::Library::default().scan(&start_library::ScanInput::current()).docs,
        other_documents: doc_files::other_documents,
        release_log: release_dialog::release_log,
        release_part_items: release_dialog::part_items,
        open_release_candidate: release_dialog::open_release_candidate,
        open_revision_history: release_dialog::open_revision_history,
        note_viewed_config: release_dialog::note_viewed_config,
        last_viewed_config: release_dialog::last_viewed_config,
        create_version: history_panel::open_create_version_in,
        export_rules_link: preferences_window::export_rules_link,
        parts_list_properties: preferences_window::parts_list_properties,
        set_parts_list_properties: preferences_window::set_parts_list_properties,
        feature_dialog_width: |type_id| preferences_window::ListPrefs::load().feature_dialog_widths.get(type_id).copied(),
        set_feature_dialog_width: |type_id, width| {
            let mut prefs = preferences_window::ListPrefs::load();
            prefs.feature_dialog_widths.insert(type_id.to_string(), width);
            prefs.save();
        },
        variable_table: |doc, studio, host, window, cx| cx.new(|cx| variable_studio::VariableStudioView::new_in_panel(doc, studio, host, window, cx)).into(),
        readonly_variable_table: |doc, element, r, k, n, cx| variable_insert::readonly_table(doc, variable_insert::InsertTarget::Element(element), r, k, n, cx),
        variable_table_state: |view, cx| view.clone().downcast::<variable_studio::VariableStudioView>().map(|v| v.read(cx).ui_table(cx)).unwrap_or_default(),
        variable_panel_footer: variable_insert::panel_footer,
        variable_type_cell: |id, options, current, on_select| variable_studio::type_cell(id, options, current, on_select),
        compare_blend: compare_mode::blend,
        compare_documents: compare_mode::documents,
        compare_panel: compare_mode::render_panel,
        compare_slider: compare_mode::render_slider,
        compare_select: compare_mode::select_feature,
        compare_selected: compare_mode::selected_feature,
        repair_open: repair_mode::is_open,
        repair_close: repair_mode::close,
        repair_panel: repair_mode::render_panel,
        materials_of: material_libraries::materials_of,
        open_add_material_library: |on_add, window, cx| material_libraries::open(on_add, window, cx),
        code_view: |code, window, cx| cx.new(|cx| noshape_feature_studio_ui::feature_studio::ReadonlyCode::new(code, window, cx)).into(),
    });
}

/// What the Variable Studio (noshape-variable-studio-ui) needs of the app: other documents' windows, Create version.
fn register_variable_hooks() {
    noshape_variable_studio_ui::variable_hooks::register(noshape_variable_studio_ui::variable_hooks::Hooks {
        open_document_window: |path, gpu, cx| files::open_document_window(path, None, gpu, cx),
        create_version: history_panel::open_create_version_in,
    });
}

/// What the Preferences pages (noshape-preferences-ui) need of the app: the Part Studio's tools for the Shortcut
/// toolbars page, refreshing the documents page, re-theming the app.
fn register_preferences_hooks() {
    noshape_preferences_ui::preferences_hooks::register(noshape_preferences_ui::preferences_hooks::Hooks {
        part_studio_toolbar_tools: || {
            part_studio::shortcut_cmds::toolbar_feature_ids()
                .into_iter()
                .filter_map(|id| noshape_model::features::get(id).map(|t| (id.to_string(), t.name.to_string(), part_studio::feature_icon(id))))
                .collect()
        },
        sketch_prefs_rows: part_studio::shortcut_cmds::sketch_prefs_rows,
        default_sketch_shortcut_names: part_studio::shortcut_cmds::default_sketch_shortcut_names,
        refresh_start_window: start_window::refresh,
        apply_kit_theme,
    });
}

/// What release management (noshape-release-ui) needs of the app: other documents' and versions' windows, Create
/// version, the workspace's Export.
fn register_release_hooks() {
    noshape_release_ui::release_hooks::register(noshape_release_ui::release_hooks::Hooks {
        open_document_window: |path, gpu, cx| files::open_document_window(path, None, gpu, cx),
        open_version_window: |path, version, gpu, cx| files::open_version_window(path, version, gpu, cx).map(|(handle, ws)| (handle, ws.read(cx).doc.clone())),
        create_version: history_panel::open_create_version,
        request_export: workspace::request_export,
        request_released_export: workspace::request_released_export,
    });
}

/// What the Feature Studio (noshape-feature-studio-ui) needs of the app: Create version, a Feature Studio of a version
/// in a window of its own (std's source).
fn register_feature_studio_hooks() {
    noshape_feature_studio_ui::feature_studio_hooks::register(noshape_feature_studio_ui::feature_studio_hooks::Hooks {
        create_version: history_panel::open_create_version_in,
        open_studio_in_version: |path, version, module, line, column, gpu, cx| {
            let (handle, ws) = files::open_version_window(path, version, gpu, cx)?;
            // After the new window has shown its first tab.
            handle.update(cx, |_, window, cx| {
                window.defer(cx, move |window, cx| ws.update(cx, |w, cx| w.goto_studio(&module, line, column, window, cx)));
            })?;
            Ok(())
        },
    });
}

/// What Versions and history (noshape-history-ui) need of the app: the Part Studio's feature icons, the Workspace
/// protection dialog.
fn register_history_hooks() {
    noshape_history_ui::history_hooks::register(noshape_history_ui::history_hooks::Hooks {
        feature_icon: part_studio::feature_icon,
        workspace_protection: workspace_protection::open_dialog,
        open_new_window: |doc, at, tab, cx| {
            let gpu = cx.global::<gpu::GpuGlobal>().0.clone();
            match at {
                Some(mv) => {
                    let path = doc.read(cx).session.path.clone();
                    files::open_version_window(path, mv, gpu, cx).map(|_| ())
                }
                None => {
                    let s = &doc.read(cx).session;
                    match tab.or(s.active_tab).or_else(|| s.doc.ordered_tabs().first().map(|t| t.id)) {
                        Some(tab) => files::open_tab_window(doc, tab, gpu, cx),
                        None => Ok(()),
                    }
                }
            }
        },
        open_workspace_window: |doc, branch, cx| {
            let gpu = cx.global::<gpu::GpuGlobal>().0.clone();
            let path = doc.read(cx).session.path.clone();
            files::open_workspace_window(path, branch, gpu, cx)
        },
        open_compare_window: |doc, base, target, cx| {
            let gpu = cx.global::<gpu::GpuGlobal>().0.clone();
            let (path, branch) = {
                let s = &doc.read(cx).session;
                (s.path.clone(), s.branch)
            };
            // On the compared workspace (live: …/w/<B1>/and/w/<Main>/m/<base>), else this one.
            let on = match base.0 {
                noshape_history_ui::compare_mode::Side::Workspace(b) => b,
                noshape_history_ui::compare_mode::Side::Entry(_) => branch,
            };
            let (_, ws) = files::open_branch_window(path, on, gpu, cx)?;
            let doc = ws.read(cx).doc.clone();
            noshape_history_ui::compare_mode::compare(&doc, base, target, cx)
        },
    });
}

/// What the documents page (noshape-start-ui) needs of the app: a document's window, the build label.
pub(crate) fn register_start_hooks() {
    noshape_start_ui::start_hooks::register(noshape_start_ui::start_hooks::Hooks { open_document_window: files::open_document_window, open_document_at: files::open_document_at, versions_page: files::versions_page, build_label, import_dialog: import_dialog::open_for_page, help_items: help_menu::items, rename_open_document: files::rename_open_document });
    noshape_app_core::os_menu::set_floating(updates::card);
}

fn main() {
    // `noshape mcp`, `noshape <command> …`: the CLI, no window.
    let os_args: Vec<std::ffi::OsString> = std::env::args_os().collect();
    if let Some(code) = cli_mode::run(&os_args) {
        std::process::exit(code);
    }
    // A document for an app already running goes to it (its window comes forward), before a bundle or window starts.
    if open_requests::hand_over(&std::env::args().skip(1).collect::<Vec<_>>()) {
        return;
    }
    if cfg!(target_os = "macos") && cli_mode::reopen_as_bundle(&os_args) {
        return;
    }
    noshape_render::perf::process_start();
    // Feature dialogs' remembered values last across sessions (live 1987); not under the ui-parity driver, whose
    // runs must not depend on one another, unless the run starts from given ones (its own config dir's, the
    // scenario's "remembered": live's account state).
    if std::env::var_os("NOSHAPE_UI_SCRIPT").is_none() || std::env::var_os("NOSHAPE_UI_REMEMBERED").is_some() {
        noshape_app_core::feature_settings::enable();
    }
    // A reopened tab shows its cached display at once (lead 11-06); not under the ui-parity driver.
    if std::env::var_os("NOSHAPE_UI_SCRIPT").is_none() {
        noshape_app_core::display_cache::enable(option_env!("NOSHAPE_COMMIT"));
    }
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info,naga=warn,wgpu=warn,zbus=warn,tracing=warn")).init();
    // Initializes the GPU on a background thread; the first use waits for it.
    let gpu = gpu::Gpu::new().expect("could not start the GPU thread");
    noshape_render::perf::milestone("GPU thread started");
    // Regeneration evaluates custom features and the features std runs through the FeatureScript host.
    noshape_model::custom::register();
    // Feature Studio imports of other documents / versions read their snapshots.
    noshape_model::custom::set_external_tab_loader(derived::external_tab);
    register_drawing_hooks();
    register_assembly_hooks();
    register_part_studio_hooks();
    // The Shift+/ Keyboard shortcuts sheet every studio opens.
    noshape_app_core::shortcut_sheet::register(noshape_app_core::shortcut_sheet::Hooks {
        key_chip: |text, style| preferences_window::key_chip(text, style),
        show_keyboard_shortcuts: |cx| preferences_window::show(preferences_window::Page::KeyboardShortcuts, cx),
        show_shortcuts_page: shortcuts_page::show,
    });
    register_variable_hooks();
    register_preferences_hooks();
    register_release_hooks();
    register_feature_studio_hooks();
    register_history_hooks();
    register_start_hooks();
    // The "?" help links open the offline guide.
    noshape_app_core::help::set_opener(help_menu::open_section);
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    // `--reopen <list>`: started by an update's helper with the documents that were open (updates.rs).
    let reopen = args.iter().position(|a| a == "--reopen").map(|i| {
        let list = args.get(i + 1).cloned().unwrap_or_default();
        args.drain(i..(i + 2).min(args.len()));
        updates::reopen_list(std::path::Path::new(&list))
    });
    // `--update-failed <message>`: an update's helper couldn't install the new version and started this one again.
    let update_failed = args.iter().position(|a| a == "--update-failed").map(|i| {
        let message = args.get(i + 1).cloned().unwrap_or_default();
        args.drain(i..(i + 2).min(args.len()));
        message
    });
    let demo = args.iter().any(|a| a == "--demo");
    let path = args.iter().find(|a| !a.starts_with("--")).map(PathBuf::from);
    // A ui-parity scenario opens its own start document.
    let path = if ui_script::enabled() { ui_script::prepare() } else { path };
    // Its store read on a thread while the app and its window start (files::prefetch_session).
    if let Some(p) = path.as_ref().filter(|_| reopen.is_none() && !demo) {
        files::prefetch_session(p);
    }

    let app = gpui_kit::application().with_assets(assets::AppAssets);
    noshape_render::perf::milestone("GPUI application created");
    // Documents the OS asks to open (macOS: Finder, `open`; at launch they come before the app starts) and those a
    // second start hands over.
    let (open_tx, open_rx) = async_channel::unbounded::<PathBuf>();
    let os_opens = open_tx.clone();
    app.on_open_urls(move |urls| {
        for p in urls.iter().filter_map(|u| open_requests::url_path(u)) {
            let _ = os_opens.send_blocking(p);
        }
    });
    // macOS: clicking the dock icon with no windows open shows the start window.
    app.on_reopen(|cx| {
        if cx.windows().is_empty() {
            files::show_start_window(cx);
        }
    });
    app.run(move |cx| {
        noshape_render::perf::milestone("GPUI app started");
        // Launched to open documents (macOS's open event, not an argument): the first as if given, the rest after it.
        let mut launch_opens: Vec<PathBuf> = std::iter::from_fn(|| open_rx.try_recv().ok()).collect();
        let path = path.clone().or_else(|| (!launch_opens.is_empty() && reopen.is_none()).then(|| launch_opens.remove(0)));
        gpui_kit::init(cx);
        noshape_render::perf::milestone("gpui-kit initialized");
        // Onshape's text (Chrome) is grayscale anti-aliased, without the
        // colour fringes of subpixel rendering.
        cx.set_text_rendering_mode(gpui_kit::TextRenderingMode::Grayscale);
        apply_theme(cx);
        noshape_render::perf::milestone("theme applied");
        graphics_prefs::init(cx);
        // The default keys with the user's customizations (Preferences › Keyboard shortcuts).
        shortcuts::init(cx, actions::default_key_bindings());
        feature_studio::bind_keys(cx);
        variable_studio::bind_keys(cx);
        assembly_view::bind_keys(cx);
        // Mouse controls (also hands "Use pen input as mouse" to the platform).
        navigation::MouseControls::current();
        // Preferences › Decimal format (comma decimals in expressions and values).
        units_prefs::apply();
        cx.set_global(gpu::GpuGlobal(gpu.clone()));
        cx.on_action(|_: &actions::Quit, cx| cx.quit());
        noshape_render::perf::milestone("preferences and keys set");

        files::init(cx);
        // A scripted run sets its windows' size itself.
        if !ui_script::enabled() {
            window_place::init(noshape_app_core::paths::config_dir().join("document_window.json"), cx);
        }
        // Help › Install command line tool… / Connect to coding agents… (and the macOS app menu).
        agent_setup::init(cx);
        about::init(cx);
        // Updates: checked at launch and every 5 minutes, a card floating at the bottom of every window.
        updates::init(cx);
        noshape_render::perf::milestone("app initialized");
        // NOSHAPE_PERF: a 50 ms tick on the UI thread; one late by more than 100 ms is the UI thread busy (no click or
        // orbit gets an answer meanwhile).
        if noshape_render::perf::enabled() {
            cx.spawn(async move |cx| loop {
                let (t, cpu) = (std::time::Instant::now(), noshape_render::perf::thread_cpu_ms());
                cx.background_executor().timer(std::time::Duration::from_millis(50)).await;
                let late = t.elapsed().as_secs_f64() * 1000.0 - 50.0;
                if late > 100.0 {
                    // (Its own CPU meanwhile: near the stall, the UI thread was working; far under, it waited for a core.)
                    noshape_render::perf::milestone(&format!("ui stall {late:.0} ms (ui cpu {:.0} ms)", noshape_render::perf::thread_cpu_ms() - cpu));
                }
            })
            .detach();
        }
        if let Some(message) = update_failed.filter(|m| !m.is_empty()) {
            updates::note(&format!("update failed: {message}"));
            start_window::show_with_error(message, cx);
        }
        if let Some(docs) = reopen.filter(|d| !d.is_empty()) {
            let mut opened = 0;
            for doc in docs {
                match files::open_document_window_at(doc.path.clone(), None, doc.place, gpu.clone(), cx) {
                    Ok(_) => opened += 1,
                    Err(e) => log::error!("could not reopen {}: {e:#}", doc.path.display()),
                }
            }
            updates::note(&format!("reopened {opened} document(s)"));
            if cx.windows().is_empty() {
                files::show_start_window(cx);
            }
        } else if let (Some(cycles), Some(p)) = (soak::cycles(), path.clone()) {
            soak::start(p, cycles, gpu.clone(), cx);
        } else if path.is_some() || args.iter().any(|a| a.starts_with("--demo")) {
            let path = path.clone().unwrap_or_else(files::new_document_path);
            let initial = if args.iter().any(|a| a == "--demo-drawing-full") {
                Some(noshape_model::drawing::showcase::showcase_document())
            } else if args.iter().any(|a| a == "--demo-fab") {
                Some(noshape_model::demo_fab::fabrication_document())
            } else if args.iter().any(|a| a == "--demo-tables") {
                Some(noshape_model::demo_fab::custom_tables_document())
            } else if args.iter().any(|a| a == "--demo-drawing") { Some(noshape_model::demo::demo_document_with_drawing()) } else if demo { Some(noshape_model::demo::demo_document()) } else { None };
            // A file that can't be opened (damaged, not a noshape document,
            // stale side files) lands on the Documents page with an error,
            // never a panic.
            if let Err(e) = files::open_document_window(path, initial, gpu.clone(), cx) {
                log::error!("could not open document: {e:#}");
                start_window::show_with_error(format!("Could not open document: {e:#}"), cx);
            }
        } else {
            files::show_start_window(cx);
        }
        for p in launch_opens.drain(..) {
            open_requests::open(&p, gpu.clone(), cx);
        }
        let server = open_requests::serve(open_tx.clone());
        let g = gpu.clone();
        cx.spawn(async move |cx| {
            let _server = server;
            while let Ok(p) = open_rx.recv().await {
                cx.update(|cx| open_requests::open(&p, g.clone(), cx));
            }
        })
        .detach();
        // A page scenario (the documents page, Preferences) runs from the app, across its windows.
        if ui_script::enabled() && let Some(page) = ui_script::page_start() {
            if page == "preferences" {
                noshape_preferences_ui::preferences_window::show(noshape_preferences_ui::preferences_window::Page::Preferences, cx);
            }
            ui_script::start_page(cx);
        }
        agent_setup::first_launch(cx);
        // Quitting ends the process once the windows are gone (gpui awaits this after closing them), before the exit
        // handlers: a tab's or an assembly's evaluation still in the kernel would run on its state torn down under it
        // (qa's QUIT-ABORT-DOCK: heap corruption on the dock after tab switches).
        cx.on_app_quit(|_| async {
            noshape_kernel::exit_now(0);
        })
        .detach();
        #[cfg(unix)]
        quit_signals::install(cx);
        let g2 = gpu.clone();
        cx.on_action(move |_: &actions::NewDocument, cx| {
            let _ = &g2;
            start_window::show_and_create(cx);
        });
        let g3 = gpu.clone();
        cx.on_action(move |_: &actions::OpenDocument, cx| files::prompt_open(g3.clone(), cx));
    });
}

// UI tests get their own settings directory, not the user's ~/.config/noshape (noshape-ui-test-support).
#[cfg(test)]
use noshape_ui_test_support as _;
