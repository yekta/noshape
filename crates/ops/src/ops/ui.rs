//! The document window: what a user does with the window that isn't an
//! edit, so an agent can do it and read it back. The tab shown, the Tab
//! manager, the instance and in-context navigation, viewing a version,
//! compare and repair, the drawing's sheets. Each one changes the
//! document's [`crate::window::WindowState`] (read with `ui_state`) and,
//! with the app open on the document (live mode), the window does the same.

use noshape_scene::look_choice::{Look, Shade, own_look, themes_folder};
use super::{doc_field, s, show, tab_json};
use crate::error::OpError;
use crate::registry::{Args, Op, OpOutput, opt, req};
use crate::window::{CompareRequest, CompareSide, TabSort, UiRequest, tab_compare, tab_kind, tab_manager_rows};
use crate::{Ctx, OpenDoc, doc};
use noshape_model::assembly::InstanceSource;
use noshape_model::document::{Document, TabContent, TabId};
use noshape_store::MicroversionId;
use serde_json::{Value, json};

fn strings() -> Value {
    json!({ "type": "array", "items": { "type": "string" } })
}

pub fn ops() -> Vec<Op> {
    vec![
        Op {
            group: "ui",
            verb: "state",
            summary: "The document window's state: the tab shown, panels, the version viewed, compare and repair",
            description: "What the window shows besides the model: the tab shown (`active_tab`), the version viewed (`viewing`, null: the workspace), the Tab manager (open, search), the drawings whose Sheets panel is open, compare mode (base and target) and the Repair panel. Set by the window tools (tab_activate, tab_manager, history_view, history_compare, history_repair_view, drawing_sheets_panel…); with the app open (live mode) they change its window too, and the tab shown, the 3D tabs' cameras and the Part Studios' selections are the window's own (where the user orbited, what they picked), and `window` is what the active Part Studio shows: the focused field, the open dialog with each field's text and state, an open list or menu, the selection, the feature list and the message bar (tests/ui-parity/README.md's state).",
            fields: vec![doc_field()],
            mutates: false,
            destructive: false,
            run: state,
        },
        Op {
            group: "ui",
            verb: "preferences",
            summary: "Graphics preferences (the camera menu's Graphics preferences…), the Sketch dialog's options, the look and dark mode",
            description: "The user's Graphics preferences: `graphics` without fields replies with them (ambient_occlusion 0–1, ground_shadow and soft_light 0–1: the new look's shadow and light, fov_deg 20–120, line widths in px 0.1–3, shininess 0.01–1, colors \"#rrggbb\", construction [dash, gap, dash, gap] px); with fields, those change and are saved (per user, for every document), as the dialog's ✓ does. render_image draws with them; with the app open (live mode) every window applies them at once. `dark_mode` turns dark mode on or off (Preferences › Theming, the account menu's View in dark mode beta), saved and applied at once with the app open. `look` is Preferences › Theming › Look: \"classic\", \"new\" or the file of a theme of the user's own in the themes folder (docs/THEMES.md; the reply's `themes` lists them, each with its mode or its `faults`); `mode` is \"light\", \"dark\" or \"system\" (as the computer is set; an own theme has its own). `sketch_options` are the Sketch dialog's checkboxes (show_constraints, show_expressions, show_errors; live's defaults: errors only), kept per user as accepting a sketch with them changed does: every sketch opened next shows them.",
            fields: vec![
                opt("graphics", json!({ "type": "object" }), "Preferences to change, by name (see the reply)."),
                opt("dark_mode", json!({ "type": "boolean" }), "Dark mode on (true) or off (false)."),
                opt("look", json!({ "type": "string" }), "\"classic\", \"new\" or a file from the reply's `themes`."),
                opt("mode", json!({ "type": "string", "enum": ["light", "dark", "system"] }), "Light, dark or as the computer is set."),
                opt("sketch_options", json!({ "type": "object" }), "The Sketch dialog's Show constraints / Show expressions / Show errors to change: `show_constraints`, `show_expressions`, `show_errors` (booleans)."),
            ],
            mutates: false,
            destructive: false,
            run: preferences,
        },
        Op {
            group: "ui",
            verb: "toolbar",
            summary: "The Part Studio's or Assembly's toolbar customization (Customize toolbar…) and the S shortcut toolbars",
            description: "The user's toolbar settings (per user, for every document): `removed` (tool ids taken off the Part Studio toolbar), `group_order` (the tool sets' order, indices of the default sets), `hide_search` (Hide \"Search tools\"), `shortcut_tools` (the S toolbar's feature tool ids; null: Onshape's ten), `sketch_shortcut_tools` / `drawing_shortcut_tools` (the sketch and drawing S toolbars' tools by name; null: the defaults), `custom_features` (Add custom features: the custom features of document versions on the ⊞ tool, their `type` ids from feature_types with `document` and `version`; set the list to add or Remove one). Without `set` replies with them; `set` changes the given ones and saves them, as Customize toolbar… and Preferences › Shortcut toolbars do. With `tab` an Assembly, the assembly toolbar's: `removed` (its tool ids, `sets` lists them), `order` (the tool sets' order), `hide_search`, `shortcut_tools` (Preferences › Shortcut toolbars › Assembly: tool ids; null: Onshape's eleven). With the app open the windows' toolbars follow.",
            fields: vec![
                doc_field(),
                opt("tab", s(), "An Assembly tab for the assembly toolbar (default: the Part Studio toolbar)."),
                opt("set", json!({ "type": "object" }), "Settings to change (see the reply)."),
                opt("add_custom_features", strings(), "Add custom features (the ⊞ panel's rows): custom feature `type` ids to put on the toolbar (a Feature Studio's row: all of its features), for every Part Studio of this user, kept alphabetical; the reply's `messages` are live's toasts."),
                opt("remove_custom_features", strings(), "Custom feature `type` ids taken off the toolbar (a second click in the panel, or Remove in the ▾)."),
                opt("document", s(), "With add_custom_features: the document the features come from (a .noshape path), for the toast's version."),
                opt("version", s(), "With `document`: its named version (\"V1\"): the toast says \"from version V1\" (\"from published version V1\" when published)."),
            ],
            mutates: false,
            destructive: false,
            run: toolbar,
        },
        Op {
            group: "ui",
            verb: "custom_colors",
            summary: "The user's Custom colors in the color dialogs (Appearance; + and a swatch's Update color / Delete)",
            description: "The colors saved with + under Custom colors, per user, for every part and document, in the order they were added. `add` puts one at the end, `update` gives the one at that index another `color`, `delete` takes one away. Without arguments: reads them.",
            fields: vec![
                opt("add", s(), "A color to save (#rrggbb), also when it is already there."),
                opt("update", json!({ "type": "integer", "minimum": 0 }), "The index of the color to change (with `color`)."),
                opt("color", s(), "With `update`: its new color (#rrggbb)."),
                opt("delete", json!({ "type": "integer", "minimum": 0 }), "The index of the color to take away."),
            ],
            mutates: false,
            destructive: false,
            run: custom_colors,
        },
        Op {
            group: "ui",
            verb: "search_tools",
            summary: "Search tools… (Alt+C): the tools a text finds, in Onshape's order",
            description: "The toolbar's Search tools box: in a Part Studio the tools (features, custom features included; with `sketch`, in a sketch: the sketch toolbar's tools by their plain names) whose names hold the typed letters in order, ranked by where the first letter matches, then how tightly the letters sit; in an Assembly the toolbar tools whose names start with the text, then contain it, then hold its letters in order (shorter names first; at most 10). Each with its id (feature_add `type` / the assembly tool's icon) and key. Start one with feature_add or the assembly ops.",
            fields: vec![doc_field(), opt("tab", s(), "Part Studio or Assembly tab, by name or id. Default: the window's tab."), req("text", s(), "The search text."), opt("sketch", json!({ "type": "boolean" }), "Part Studio: search as in a sketch (the sketch tools).")],
            mutates: false,
            destructive: false,
            run: search_tools,
        },
        Op {
            group: "ui",
            verb: "shortcuts",
            summary: "The keyboard shortcuts (Help › Keyboard shortcuts, the Shift+/ sheet)",
            description: "The sheet's rows per tab (General, Part Studio, Assembly, 3D view, Sketch, Feature Studio, Drawing): each action with a key (the user's customized key, else Onshape's default; `customized`, `disabled`) and the Onshape-controlled ones (`locked`), by name. `tab` keeps one tab; `search` matches names and keys, as the sheet's search box.",
            fields: vec![opt("tab", json!({ "type": "string", "enum": ["General", "Part Studio", "Assembly", "3D view", "Sketch", "Feature Studio", "Drawing"] }), "Only this tab."), opt("search", s(), "Search text (names and keys).")],
            mutates: false,
            destructive: false,
            run: shortcuts,
        },
        Op {
            group: "tab",
            verb: "activate",
            summary: "Show a tab (click it in the tab bar)",
            description: "The tab the window shows (`ui_state` › active_tab); with the app open (live mode) its window switches to it.",
            fields: vec![doc_field(), req("tab", s(), "Tab name or id.")],
            mutates: false,
            destructive: false,
            run: activate,
        },
        Op {
            group: "tab",
            verb: "manager",
            summary: "The Tab manager: the tabs matching a search and type filters, sorted",
            description: "The Tab manager (Alt+T) as it lists the tabs: `search` (in the names, case-insensitive), `kinds` (type filters: partstudio, assembly, drawing, variables, featurestudio, materiallibrary, file), `sort` (tab_order with folders, name_asc, name_desc, type). `open` (default true) opens it in the window (live mode) with that search; false closes it. `activate` shows one of the rows (Enter on it).",
            fields: vec![
                doc_field(),
                opt("search", s(), "Search text."),
                opt("kinds", strings(), "Type filters."),
                opt("sort", json!({ "type": "string", "enum": ["tab_order", "name_asc", "name_desc", "type"] }), "Sort order (default tab_order)."),
                opt("open", json!({ "type": "boolean", "default": true }), "Open (true) or close the panel."),
                opt("activate", s(), "Show this tab (name or id)."),
            ],
            mutates: false,
            destructive: false,
            run: manager,
        },
        Op {
            group: "assembly",
            verb: "switch_to_tab",
            summary: "The Part Studio or Assembly an instance comes from (instance menu › Switch to …)",
            description: "Instance (or BOM row) menu › Switch to <Part Studio> / <Assembly>: the source tab (id, name, kind), the part and the configuration the instance shows; the window shows the tab (live mode). Instances from another document: assembly_open_linked_document.",
            fields: vec![doc_field(), super::assembly::asm_field(), req("instance", s(), "Instance id or name.")],
            mutates: false,
            destructive: false,
            run: switch_to_tab,
        },
        Op {
            group: "assembly",
            verb: "open_linked_document",
            summary: "The document version an instance comes from (instance menu › Open linked document)",
            description: "For an instance inserted from another document: its path, the version and the tab; with the app open (live mode) that version opens in a window on the tab, as the menu item does.",
            fields: vec![doc_field(), super::assembly::asm_field(), req("instance", s(), "Instance id or name.")],
            mutates: false,
            destructive: false,
            run: open_linked_document,
        },
        Op {
            group: "context",
            verb: "go_to_assembly",
            summary: "The assembly of the Assembly context a Part Studio shows (in-context banner › Go to assembly)",
            description: "Modeling in context: the shown context's assembly tab; the window switches to it (live mode).",
            fields: vec![doc_field(), opt("tab", s(), "Part Studio tab (default: the first).")],
            mutates: false,
            destructive: false,
            run: go_to_assembly,
        },
        Op {
            group: "history",
            verb: "view",
            summary: "View the document at a version or history entry (Versions and history › Open), or return to the workspace",
            description: "Open a version or change read-only, as the history panel's Open does: every later call reads the document as it was then, edits are refused (\"This is a read-only view of history…\") until `to` \"workspace\". Replies with what the version holds (tabs; Part Studios' features and parts). With the app open (live mode) its window shows it.",
            fields: vec![doc_field(), req("to", s(), "A version name or id, a microversion id (history_list), or \"workspace\".")],
            mutates: true,
            destructive: false,
            run: view,
        },
        Op {
            group: "history",
            verb: "compare",
            summary: "Compare two history points (Versions and history › Compare)",
            description: "Compare mode between `base` (default: what the window shows, the workspace or the version viewed) and `target` (a version, a change or \"workspace\"): each tab's state (differs, same, not_supported for drawings, only_in_base) and, per Part Studio that differs, its features' changes (added, removed, modified, moved; parameters changed). `stop` leaves compare mode. With the app open (live mode) the window enters compare mode.",
            fields: vec![doc_field(), opt("target", s(), "Version name or id, microversion, or \"workspace\"."), opt("base", s(), "The other side (default: what the window shows)."), opt("stop", json!({ "type": "boolean" }), "Leave compare mode.")],
            mutates: false,
            destructive: false,
            run: compare,
        },
        Op {
            group: "history",
            verb: "repair_view",
            summary: "View a history entry in the Repair panel (Versions and history › View in repair)",
            description: "The Part Studios as they were at `at` (a version or a change), to repair references broken since: their features (with status) and parts. With the app open (live mode) the Repair panel opens on it. `close` closes it.",
            fields: vec![doc_field(), opt("at", s(), "Version name or id, or microversion."), opt("close", json!({ "type": "boolean" }), "Close the Repair panel.")],
            mutates: false,
            destructive: false,
            run: repair_view,
        },
        Op {
            group: "drawing",
            verb: "switch_sheet",
            summary: "Show another sheet (sheet tabs; First / Last / Next / Previous sheet)",
            description: "The sheet the drawing shows: `sheet` (number or name) or `step` first | last | next | previous (Home / End / Page down / Page up). As in Onshape a sheet switch is an undoable change (\"Switch sheet\"); the window follows it (live mode).",
            fields: vec![doc_field(), super::drawing::drawing_field(), super::drawing::sheet_field(), opt("step", json!({ "type": "string", "enum": ["first", "last", "next", "previous"] }), "Instead of `sheet`.")],
            mutates: true,
            destructive: false,
            run: switch_sheet,
        },
        Op {
            group: "drawing",
            verb: "sheets_panel",
            summary: "The Sheets panel: every sheet with its views and tables (Ctrl+S, Display sheet menu)",
            description: "What the Sheets panel lists: each sheet (number, name, the one shown) with its views (id, kind, label) and tables (id, kind). `open` (default true) opens it in the window (live mode); false closes it.",
            fields: vec![doc_field(), super::drawing::drawing_field(), opt("open", json!({ "type": "boolean", "default": true }), "Open (true) or close the panel.")],
            mutates: false,
            destructive: false,
            run: sheets_panel,
        },
        Op {
            group: "ui",
            verb: "notifications",
            summary: "The Notifications panel: list, Only show unread, Mark all as read, Expand all, Delete all",
            description: "The bell's Notifications panel (the app's own: imports and their steps, kept for the app's session): the notifications newest first as the panel lists them (all, or only the unread with `only_unread`), each with its title, message, time (s since 1970), unread, expanded, failed, steps and link, and the bell's unread count. `only_unread` sets the panel's Only show unread switch; `action` is the panel's ⋮ menu: mark_all_read, expand_all, delete_all. Without the app open (live mode) there are none.",
            fields: vec![
                doc_field(),
                opt("only_unread", json!({ "type": "boolean" }), "Only show unread."),
                opt("action", json!({ "type": "string", "enum": ["mark_all_read", "expand_all", "delete_all"] }), "The ⋮ menu's Mark all as read, Expand all or Delete all."),
            ],
            mutates: false,
            destructive: false,
            run: notifications,
        },
    ]
}

fn notifications(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    use crate::window::NoticeAct;
    let doc = a.opt_str("doc")?;
    let mut acts = Vec::new();
    if let Some(on) = a.get("only_unread").and_then(Value::as_bool) {
        acts.push(NoticeAct::OnlyUnread(on));
    }
    match a.opt_str("action")? {
        None => {}
        Some("mark_all_read") => acts.push(NoticeAct::MarkAllRead),
        Some("expand_all") => acts.push(NoticeAct::ExpandAll),
        Some("delete_all") => acts.push(NoticeAct::DeleteAll),
        Some(_) => return Err(OpError::param("action", "mark_all_read, expand_all or delete_all")),
    }
    for act in acts {
        show(ctx, doc, UiRequest::Notifications(act))?;
    }
    let n = &ctx.doc(doc)?.window.notifications;
    let rows: Vec<Value> = n
        .items
        .iter()
        .filter(|i| !n.only_unread || i.unread)
        .map(|i| json!({ "title": i.title, "message": i.body, "time": i.time, "unread": i.unread, "expanded": i.open, "failed": i.failed, "steps": i.steps, "link": i.link }))
        .collect();
    Ok(json!({ "only_unread": n.only_unread, "unread": n.items.iter().filter(|i| i.unread).count(), "notifications": rows }).into())
}

// ------------------------------------------------------------ state, tabs

fn state(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let od = ctx.doc(a.opt_str("doc")?)?;
    let w = od.window.clone();
    let active = w.active_tab.filter(|t| od.doc().tab(*t).is_some()).or_else(|| od.doc().ordered_tabs().first().map(|t| t.id));
    Ok(json!({
        "active_tab": active.map(|t| tab_json(od, t)),
        "viewing": od.session.viewing_version(),
        "tab_manager": { "open": w.tab_manager.is_some(), "search": w.tab_manager },
        "sheets_panel_open": w.sheets_panel.iter().map(|t| tab_json(od, *t)).collect::<Vec<_>>(),
        "compare": w.compare.as_ref().map(|c| json!({ "base": c.base_label, "target": c.target_label })),
        "repair": w.repair.as_ref().map(|r| json!({ "at": r.0.to_string(), "label": r.1 })),
        "cameras": w.cameras.iter().map(|(t, vc)| {
            let mut v = super::camera::camera_json(vc, super::query::len_scale(&od.doc().settings.units));
            v["tab"] = tab_json(od, *t);
            v
        }).collect::<Vec<_>>(),
        "display": w.display.iter().map(|(t, d)| {
            let mut v = super::display::display_json(d, matches!(od.doc().tab(*t).map(|t| &t.content), Some(noshape_model::document::TabContent::Assembly(_))));
            v["tab"] = tab_json(od, *t);
            v
        }).collect::<Vec<_>>(),
        "selection": w.selection.iter().filter(|(_, s)| !s.is_empty()).map(|(t, s)| json!({ "tab": tab_json(od, *t), "selected": s })).collect::<Vec<_>>(),
        "lists": w.lists.iter().map(|(t, l)| json!({ "tab": tab_json(od, *t), "filter": l.filter, "folders_open": l.folders_open.iter().map(|(k, v)| (k.to_string(), json!(v))).collect::<serde_json::Map<_, _>>(), "expanded": l.expanded, "expanded_mates": l.expanded_mates })).collect::<Vec<_>>(),
        "drawing_zoom": w.sheets.iter().map(|(t, sv)| json!({ "tab": tab_json(od, *t), "zoom": sv.zoom, "center": sv.center, "viewport": sv.size })).collect::<Vec<_>>(),
        // Live mode: what the user's Part Studio shows (its open dialog and fields, lists, feature list).
        "window": w.ui,
    })
    .into())
}

fn look_named(name: &str) -> Result<Look, OpError> {
    let look = Look::from(name.to_string());
    let Look::Own(file) = &look else {
        return if String::from(look.clone()) == name { Ok(look) } else { Err(OpError::param("look", "\"classic\", \"new\" or the file of a theme in the themes folder")) };
    };
    match own_look(file).map(|own| own.theme) {
        None => Err(OpError::param("look", &format!("there is no {file} in {}", themes_folder().display()))),
        Some(Err(fault)) => Err(OpError::param("look", &fault.to_string())),
        Some(Ok(_)) => Ok(look),
    }
}

fn preferences(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let mut prefs = crate::prefs::load_graphics();
    if let Some(set) = a.object("graphics")?.filter(|m| !m.is_empty()) {
        prefs = crate::prefs::graphics_with(&prefs, set).map_err(|(field, why)| OpError::param(&format!("graphics.{field}"), &why))?;
        crate::prefs::save_graphics(&prefs);
        ctx.reload_prefs = true;
    }
    if a.get("dark_mode").is_some() {
        crate::prefs::set_dark_mode(a.bool_or("dark_mode", false)?);
        ctx.reload_prefs = true;
    }
    // Both are checked before either is saved.
    let look = a.opt_str("look")?.map(look_named).transpose()?;
    let mode = a.opt_str("mode")?.map(|name| Shade::ALL.iter().find(|(n, _)| *n == name).map(|(_, shade)| *shade).ok_or_else(|| OpError::param("mode", "one of light, dark, system"))).transpose()?;
    if let Some(look) = look {
        crate::prefs::set_look(look);
        ctx.reload_prefs = true;
    }
    if let Some(mode) = mode {
        crate::prefs::set_mode(mode);
        ctx.reload_prefs = true;
    }
    let mut sk = noshape_scene::sketch_mode::sketch_options();
    if let Some(set) = a.object("sketch_options")?.filter(|m| !m.is_empty()) {
        for (k, v) in set {
            let field = format!("sketch_options.{k}");
            let on = v.as_bool().ok_or_else(|| OpError::param(&field, "true or false"))?;
            match k.as_str() {
                "show_constraints" => sk.show_constraints = on,
                "show_expressions" => sk.show_expressions = on,
                "show_errors" => sk.show_errors = on,
                _ => return Err(OpError::param(&field, "one of show_constraints, show_expressions, show_errors")),
            }
        }
        noshape_scene::sketch_mode::save_sketch_options(sk);
        ctx.reload_prefs = true;
    }
    let sketch_options = json!({ "show_constraints": sk.show_constraints, "show_expressions": sk.show_expressions, "show_errors": sk.show_errors });
    let (look, mode) = crate::prefs::theming();
    Ok(json!({ "graphics": crate::prefs::graphics_json(&prefs), "look": String::from(look), "mode": mode.name(), "dark_mode": mode == Shade::Dark, "themes": crate::prefs::themes_json(), "sketch_options": sketch_options, "shown_in_app": ctx.serving }).into())
}

fn toolbar(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    use crate::prefs::ToolbarPrefs;
    if let Some(k) = a.opt_str("tab")? {
        let od = ctx.doc(a.opt_str("doc")?)?;
        let tab = doc::find_tab(od.doc(), k)?;
        match od.doc().tab(tab).map(|t| &t.content) {
            Some(TabContent::Assembly(_)) => return asm_toolbar(ctx, a),
            Some(TabContent::PartStudio(_)) => {}
            _ => return Err(OpError::param("tab", "a Part Studio or an Assembly")),
        }
    }
    let mut prefs = ToolbarPrefs::load();
    // Add custom features / Remove (live 2361, 2213): one by one, the list alphabetical, the user's own for every
    // Part Studio.
    let mut messages: Vec<String> = Vec::new();
    let (adds, removes) = (a.opt_array("add_custom_features")?, a.opt_array("remove_custom_features")?);
    if adds.is_some() || removes.is_some() {
        let from = match (a.opt_str("document")?, a.opt_str("version")?) {
            (Some(d), Some(v)) => format!(" from {}", super::feature::version_phrase(d, v)?),
            (Some(_), None) => return Err(OpError::param("version", "the document's named version (\"V1\")")),
            _ => String::new(),
        };
        // (The open document's own Feature Studios too.)
        if let Ok(od) = ctx.doc(a.opt_str("doc")?) {
            let _ = noshape_model::custom::DocumentScripts::from_document(od.doc());
        }
        for (i, v) in adds.into_iter().flatten().enumerate() {
            let field = format!("add_custom_features[{i}]");
            let id = v.as_str().ok_or_else(|| OpError::param(&field, "a custom feature type id"))?;
            let t = noshape_model::features::get(id).filter(|_| id.starts_with("custom:")).ok_or_else(|| OpError::param(&field, &format!("no custom feature `{id}` (feature_types with `document` and `version`)")))?;
            if prefs.custom_features.iter().all(|f| f.type_id != id) {
                prefs.custom_features.push(crate::prefs::CustomTool { type_id: id.to_string(), name: t.name.to_string() });
                messages.push(format!("Custom feature \"{}\" was added to your toolbar{from}.", t.name));
            }
        }
        for (i, v) in removes.into_iter().flatten().enumerate() {
            let id = v.as_str().ok_or_else(|| OpError::param(&format!("remove_custom_features[{i}]"), "a custom feature type id"))?;
            prefs.custom_features.retain(|f| f.type_id != id);
        }
        prefs.custom_features.sort_by_key(|f| f.name.to_lowercase());
        prefs.save();
        ctx.reload_prefs = true;
        reload_toolbars(ctx, a)?;
    }
    if let Some(set) = a.object("set")?.filter(|m| !m.is_empty()) {
        // Feature tool ids (a document's custom features when one is open).
        if let Ok(od) = ctx.doc(a.opt_str("doc")?) {
            let _ = noshape_model::custom::DocumentScripts::from_document(od.doc());
        }
        let tool_ids = |key: &str, v: &Value| -> Result<Vec<String>, OpError> {
            let l = v.as_array().ok_or_else(|| OpError::param(&format!("set.{key}"), "a list of tool ids"))?;
            l.iter()
                .map(|x| match x.as_str() {
                    Some(id) if noshape_model::features::get(id).is_some() => Ok(id.to_string()),
                    _ => Err(OpError::param(&format!("set.{key}"), &format!("unknown tool {x} (feature_types)"))),
                })
                .collect()
        };
        let names = |key: &str, v: &Value| -> Result<Option<Vec<String>>, OpError> {
            match v {
                Value::Null => Ok(None),
                Value::Array(l) => l.iter().map(|x| x.as_str().map(str::to_string).ok_or_else(|| OpError::param(&format!("set.{key}"), "tool names"))).collect::<Result<_, _>>().map(Some),
                _ => Err(OpError::param(&format!("set.{key}"), "a list of tool names, or null for the defaults")),
            }
        };
        for (k, v) in set {
            match k.as_str() {
                "removed" => prefs.removed = tool_ids(k, v)?,
                "group_order" => prefs.group_order = v.as_array().and_then(|l| l.iter().map(|x| x.as_u64().map(|n| n as usize)).collect()).ok_or_else(|| OpError::param("set.group_order", "tool set indices"))?,
                "hide_search" => prefs.hide_search = v.as_bool().ok_or_else(|| OpError::param("set.hide_search", "true or false"))?,
                "shortcut_tools" => prefs.shortcut_tools = if v.is_null() { None } else { Some(tool_ids(k, v)?) },
                "sketch_shortcut_tools" => prefs.sketch_shortcut_tools = names(k, v)?,
                "drawing_shortcut_tools" => prefs.drawing_shortcut_tools = names(k, v)?,
                "custom_features" => {
                    prefs.custom_features = tool_ids(k, v)?.into_iter().filter_map(|id| noshape_model::features::get(&id).map(|t| crate::prefs::CustomTool { type_id: id, name: t.name.to_string() })).collect();
                    // (Alphabetical, as the toolbar lists them.)
                    prefs.custom_features.sort_by_key(|f| f.name.to_lowercase());
                }
                _ => return Err(OpError::param(&format!("set.{k}"), "removed, group_order, hide_search, shortcut_tools, sketch_shortcut_tools, drawing_shortcut_tools or custom_features")),
            }
        }
        prefs.save();
        ctx.reload_prefs = true;
        reload_toolbars(ctx, a)?;
    }
    let mut out = json!({ "toolbar": prefs, "shortcut_tools": prefs.shortcut_tools() });
    if !messages.is_empty() {
        out["messages"] = json!(messages);
    }
    Ok(out.into())
}

/// The windows' toolbars follow saved settings (with a document open).
fn reload_toolbars(ctx: &mut Ctx, a: &Args) -> Result<(), OpError> {
    if ctx.doc(a.opt_str("doc")?).is_ok() {
        show(ctx, a.opt_str("doc")?, UiRequest::ReloadToolbars)?;
    }
    Ok(())
}

fn custom_colors(_: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    use crate::custom_colors as saved;
    let color = |name: &str| a.opt_str(name)?.map(|t| crate::appearance::parse_hex(t).ok_or_else(|| OpError::param(name, "a color as #rrggbb"))).transpose();
    let index = |name: &str| {
        let Some(i) = a.opt_u64(name)? else { return Ok(None) };
        let count = saved::current().len();
        if i >= count as u64 {
            return Err(OpError::param(name, &format!("there are {count} custom colors (the first is 0)")));
        }
        Ok(Some(i as usize))
    };
    let (add, new, update, delete) = (color("add")?, color("color")?, index("update")?, index("delete")?);
    if [add.is_some(), update.is_some(), delete.is_some()].into_iter().filter(|x| *x).count() > 1 {
        return Err(OpError::param("add", "one of add, update or delete at a time"));
    }
    match (update, new) {
        (Some(i), Some(c)) => saved::update(i, c),
        (Some(_), None) => return Err(OpError::param("color", "the new color of the one to update (#rrggbb)")),
        (None, Some(_)) => return Err(OpError::param("update", "the index of the color to change")),
        (None, None) => {}
    }
    if let Some(c) = add {
        saved::add(c);
    }
    if let Some(i) = delete {
        saved::remove(i);
    }
    let colors: Vec<String> = saved::current().iter().map(|c| format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2])).collect();
    Ok(json!({ "custom_colors": colors }).into())
}

/// ui_toolbar on an Assembly: its toolbar's tool sets and the S toolbar.
fn asm_toolbar(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    use crate::prefs::{ASM_SHORTCUT_EXTRAS, ASM_TOOLSETS, AsmToolbarPrefs, asm_tool_info};
    let mut prefs = AsmToolbarPrefs::load();
    if let Some(set) = a.object("set")?.filter(|m| !m.is_empty()) {
        let ids = |key: &str, v: &Value, extras: bool| -> Result<Vec<String>, OpError> {
            let l = v.as_array().ok_or_else(|| OpError::param(&format!("set.{key}"), "a list of tool ids"))?;
            l.iter()
                .map(|x| match x.as_str() {
                    Some(id) if ASM_TOOLSETS.iter().any(|s| s.contains(&id)) || (extras && ASM_SHORTCUT_EXTRAS.iter().any(|e| e.0 == id)) => Ok(id.to_string()),
                    _ => Err(OpError::param(&format!("set.{key}"), &format!("unknown tool {x} (the reply's `sets` list them)"))),
                })
                .collect()
        };
        for (k, v) in set {
            match k.as_str() {
                "removed" => prefs.removed = ids(k, v, false)?,
                "order" => prefs.order = v.as_array().and_then(|l| l.iter().map(|x| x.as_u64().map(|n| n as usize).filter(|n| *n < ASM_TOOLSETS.len())).collect()).ok_or_else(|| OpError::param("set.order", &format!("tool set indices 0 to {}", ASM_TOOLSETS.len() - 1)))?,
                "hide_search" => prefs.hide_search = v.as_bool().ok_or_else(|| OpError::param("set.hide_search", "true or false"))?,
                "shortcut_tools" => prefs.shortcut_tools = if v.is_null() { None } else { Some(ids(k, v, true)?) },
                _ => return Err(OpError::param(&format!("set.{k}"), "removed, order, hide_search or shortcut_tools")),
            }
        }
        prefs.save();
        reload_toolbars(ctx, a)?;
    }
    let sets: Vec<Value> = prefs.sets().into_iter().map(|(i, tools)| json!({ "index": i, "tools": tools.iter().map(|id| json!({ "id": id, "name": asm_tool_info(id).0 })).collect::<Vec<_>>() })).collect();
    Ok(json!({ "toolbar": prefs, "sets": sets, "shortcut_tools": prefs.shortcut_tools() }).into())
}

fn search_tools(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    use crate::tool_search::{ASSEMBLY_TOOLS, assembly_rank, studio_rank};
    let od = ctx.doc(a.opt_str("doc")?)?;
    let d = od.doc();
    let tab = match a.opt_str("tab")? {
        Some(k) => doc::find_tab(d, k)?,
        None => od.window.active_tab.filter(|t| d.tab(*t).is_some_and(|t| matches!(t.content, TabContent::PartStudio(_) | TabContent::Assembly(_)))).or_else(|| d.ordered_tabs().into_iter().find(|t| matches!(t.content, TabContent::PartStudio(_))).map(|t| t.id)).ok_or_else(|| OpError::not_found("the document has no Part Studio").with_param("tab"))?,
    };
    let text = a.str("text")?;
    let tools: Vec<Value> = match d.tab(tab).map(|t| &t.content) {
        Some(TabContent::Assembly(_)) => assembly_rank(&ASSEMBLY_TOOLS.iter().map(|t| t.1).collect::<Vec<_>>(), text).into_iter().map(|i| json!({ "name": ASSEMBLY_TOOLS[i].1, "icon": ASSEMBLY_TOOLS[i].0, "keys": ASSEMBLY_TOOLS[i].2 })).collect(),
        Some(TabContent::PartStudio(_)) if a.bool_or("sketch", false)? => {
            crate::tool_search::sketch_rank(text).into_iter().map(|t| json!({ "name": t.name(), "keys": t.shortcut() })).collect()
        }
        Some(TabContent::PartStudio(_)) => {
            // Only tools: hidden feature types are not in live's tool search either.
            let scripts = noshape_model::custom::DocumentScripts::from_document(d);
            let types: Vec<&'static noshape_model::features::FeatureType> = noshape_model::features::all().filter(|t| t.in_toolbar).chain(scripts.feature_types()).collect();
            let key = |name: &str| crate::shortcuts::entries(crate::shortcuts::Tab::PartStudio).find(|e| e.name == name).and_then(|e| e.default);
            studio_rank(&types.iter().map(|t| t.name).collect::<Vec<_>>(), text).into_iter().map(|i| json!({ "name": types[i].name, "type": types[i].id, "keys": key(types[i].name) })).collect()
        }
        _ => return Err(OpError::invalid("tool search is a Part Studio's or Assembly's").with_param("tab")),
    };
    Ok(json!({ "tab": tab_json(od, tab), "tools": tools }).into())
}

fn shortcuts(_: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    use crate::shortcuts::{LOCKED, Tab, entries};
    // The user's customizations (the app's keyboard-shortcuts.json: id -> {key, disabled}).
    #[derive(serde::Deserialize, Default)]
    struct Custom {
        #[serde(default)]
        key: Option<String>,
        #[serde(default)]
        disabled: bool,
    }
    let custom: std::collections::BTreeMap<String, Custom> = std::fs::read_to_string(noshape_scene::config_dir().join("keyboard-shortcuts.json")).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    let only = a.opt_str("tab")?;
    let q = a.opt_str("search")?.unwrap_or("").trim().to_lowercase();
    let mut out = Vec::new();
    for tab in Tab::SHEET.iter().filter(|t| only.is_none_or(|o| t.label() == o)) {
        let mut rows: Vec<Value> = LOCKED.iter().filter(|(t, _, _)| t == tab).map(|(_, k, n)| json!({ "name": n, "keys": k, "locked": true })).collect();
        for e in entries(*tab) {
            let c = custom.get(e.id);
            let Some(key) = c.and_then(|c| c.key.clone()).or_else(|| e.default.map(str::to_string)) else { continue };
            rows.push(json!({ "name": e.name, "keys": key, "id": e.id, "customized": c.is_some(), "disabled": c.is_some_and(|c| c.disabled) }));
        }
        rows.retain(|r| q.is_empty() || r["name"].as_str().is_some_and(|n| n.to_lowercase().contains(&q)) || r["keys"].as_str().is_some_and(|k| [k.to_lowercase(), k.to_lowercase().replace(['-', ' '], "+")].iter().any(|k| k.contains(&q))));
        rows.sort_by_key(|r| r["name"].as_str().unwrap_or("").to_lowercase());
        if !rows.is_empty() || only.is_some() {
            out.push(json!({ "tab": tab.label(), "rows": rows }));
        }
    }
    Ok(json!({ "tabs": out }).into())
}

fn activate(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let doc_arg = a.opt_str("doc")?;
    let od = ctx.doc(doc_arg)?;
    let tab = doc::find_tab(od.doc(), a.str("tab")?).map_err(|e| e.with_param("tab"))?;
    let mut out = json!({ "tab": tab_json(od, tab) });
    out["shown_in_app"] = json!(show(ctx, doc_arg, UiRequest::ActivateTab(tab))?);
    Ok(out.into())
}

fn manager(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let doc_arg = a.opt_str("doc")?;
    let search = a.opt_str("search")?.unwrap_or("").to_string();
    let kinds: Vec<String> = match a.opt_array("kinds")? {
        None => Vec::new(),
        Some(l) => l
            .iter()
            .enumerate()
            .map(|(i, v)| v.as_str().filter(|k| crate::window::TAB_KINDS.contains(k)).map(str::to_string).ok_or_else(|| OpError::param(&format!("kinds[{i}]"), &format!("one of {}", crate::window::TAB_KINDS.join(", ")))))
            .collect::<Result<_, _>>()?,
    };
    let sort = match a.opt_str("sort")?.unwrap_or("tab_order") {
        "tab_order" => TabSort::TabOrder,
        "name_asc" => TabSort::NameAsc,
        "name_desc" => TabSort::NameDesc,
        "type" => TabSort::Type,
        _ => return Err(OpError::param("sort", "tab_order, name_asc, name_desc or type")),
    };
    let od = ctx.doc(doc_arg)?;
    let kind_refs: Vec<&str> = kinds.iter().map(String::as_str).collect();
    let rows: Vec<Value> = tab_manager_rows(od.doc(), &search, &kind_refs, sort, &tab_kind)
        .into_iter()
        .map(|(id, name, kind)| json!({ "id": id.to_string(), "name": name, "kind": kind, "folder": od.doc().is_folder(id) }))
        .collect();
    let activate = match a.opt_str("activate")? {
        Some(t) => Some(doc::find_tab(od.doc(), t).map_err(|e| e.with_param("activate"))?),
        None => None,
    };
    let open = a.bool_or("open", true)?;
    let mut shown = show(ctx, doc_arg, UiRequest::TabManager(open.then(|| search.clone())))?;
    if let Some(t) = activate {
        shown = show(ctx, doc_arg, UiRequest::ActivateTab(t))?;
    }
    Ok(json!({ "rows": rows, "open": open, "shown_in_app": shown }).into())
}

// ------------------------------------------------------------ assembly / context

fn instance_source(ctx: &mut Ctx, a: &Args) -> Result<InstanceSource, OpError> {
    let (od, tab) = super::assembly::target(ctx, a)?;
    let asm = super::assembly::assembly(od, tab)?;
    let id = super::assembly::find_instance(asm, a.str("instance")?, "instance")?;
    Ok(asm.instance(id).expect("found").source.clone())
}

fn switch_to_tab(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let doc_arg = a.opt_str("doc")?;
    let source = instance_source(ctx, a)?;
    if source.external_key().is_some() {
        return Err(OpError::param("instance", "it comes from another document: assembly_open_linked_document"));
    }
    let tab = match &source {
        InstanceSource::Assembly { assembly, .. } => Some(*assembly),
        other => other.studio(),
    }
    .ok_or_else(|| OpError::param("instance", "it comes from no tab of this document (standard content)"))?;
    let od = ctx.doc(doc_arg)?;
    let mut out = json!({ "target": tab_json(od, tab) });
    if let InstanceSource::Part { body, config, .. } = &source {
        let name = od.regenerate(tab, Some(config)).ok().and_then(|r| r.display.bodies.iter().find(|b| b.id == *body).map(|b| b.name.clone()));
        out["part"] = json!({ "id": crate::refs::body_id(body), "name": name });
        out["configuration"] = json!(config.0);
    }
    out["shown_in_app"] = json!(show(ctx, doc_arg, UiRequest::ActivateTab(tab))?);
    Ok(out.into())
}

fn open_linked_document(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let doc_arg = a.opt_str("doc")?;
    let source = instance_source(ctx, a)?;
    let key = source.external_key().ok_or_else(|| OpError::param("instance", "it comes from this document: assembly_switch_to_tab"))?.to_string();
    let r = crate::derived::ExternalRef::parse(&key).ok_or_else(|| OpError::param("instance", "its reference can't be read"))?;
    let mut out = json!({ "document": r.path.display().to_string(), "version": r.microversion.to_string(), "tab": r.tab });
    out["shown_in_app"] = json!(show(ctx, doc_arg, UiRequest::OpenDocument { path: r.path, version: Some(r.microversion), external_key: Some(key) })?);
    Ok(out.into())
}

fn go_to_assembly(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let doc_arg = a.opt_str("doc")?;
    let od = ctx.doc(doc_arg)?;
    let tab = od.tab_of_kind(a.opt_str("tab")?, "Part Studio", |c| matches!(c, TabContent::PartStudio(_)))?;
    let ps = doc::studio(od.doc(), tab)?;
    let c = ps.active_context.and_then(|id| ps.contexts.iter().find(|c| c.id == id)).ok_or_else(|| OpError::param("tab", "no Assembly context is shown (assembly_edit_in_context, context_show)"))?;
    let asm = c.assembly;
    let mut out = json!({ "target": tab_json(od, asm), "context": c.name });
    out["shown_in_app"] = json!(show(ctx, doc_arg, UiRequest::ActivateTab(asm))?);
    Ok(out.into())
}

// ------------------------------------------------------------ history

/// A history point by version name / id, microversion id, or "workspace"
/// (None).
fn history_point(od: &OpenDoc, key: &str, param: &str) -> Result<Option<MicroversionId>, OpError> {
    if key == "workspace" {
        return Ok(None);
    }
    let versions = od.session.store.list_versions().map_err(|e| OpError::new("io", e.to_string()))?;
    match versions.iter().find(|v| v.name == key || v.id.to_string() == key) {
        Some(v) => Ok(Some(v.microversion)),
        None => key.parse().map(Some).map_err(|_| OpError::param(param, "a version name or id, a microversion id (history_list), or \"workspace\"")),
    }
}

/// How the window names a history point: "V2", or "<branch> :: <change>".
fn point_label(od: &OpenDoc, mv: Option<MicroversionId>) -> String {
    let branch = od.session.store.list_branches().ok().and_then(|bs| bs.into_iter().find(|b| b.id == od.session.branch)).map(|b| b.name).unwrap_or_else(|| "Main".into());
    let Some(mv) = mv else { return branch };
    if let Some(v) = od.session.store.list_versions().ok().and_then(|vs| vs.into_iter().find(|v| v.microversion == mv)) {
        return v.name;
    }
    let desc = od.session.store.history(od.session.branch).ok().and_then(|h| h.into_iter().find(|m| m.id == mv).map(|m| m.description));
    match desc {
        Some(d) => format!("{branch} :: {d}"),
        None => mv.to_string(),
    }
}

fn read_at(od: &OpenDoc, mv: Option<MicroversionId>) -> Result<Document, OpError> {
    let store = &od.session.store;
    let mv = match mv {
        Some(m) => m,
        None => store.head(od.session.branch).map_err(|e| OpError::new("io", e.to_string()))?,
    };
    Document::from_blobs(&store.read_all(mv).map_err(|e| OpError::new("io", e.to_string()))?).map_err(|e| OpError::new("io", e.to_string()))
}

/// A document state's tabs, and its Part Studios' features (with their
/// status) and parts.
fn summary(d: &Document) -> Value {
    let mut regen = noshape_model::regen::Regenerator::new();
    let tabs: Vec<Value> = d
        .ordered_tabs()
        .into_iter()
        .map(|t| {
            let mut v = json!({ "id": t.id.to_string(), "name": t.name, "kind": tab_kind(&t.content) });
            if let TabContent::PartStudio(ps) = &t.content {
                let r = regen.regenerate(ps, &Default::default(), &d.settings.units, &Default::default());
                v["features"] = json!(ps.features.iter().map(|f| json!({ "id": f.id.to_string(), "name": f.name, "type": f.type_id, "status": r.display.feature_state(f.id).map(|s| format!("{:?}", crate::ops::api_status(s))) })).collect::<Vec<_>>());
                v["parts"] = json!(r.display.bodies.iter().map(|b| json!({ "id": crate::refs::body_id(&b.id), "name": b.name })).collect::<Vec<_>>());
            }
            v
        })
        .collect();
    json!(tabs)
}

fn view(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let od = ctx.doc(a.opt_str("doc")?)?;
    let mv = history_point(od, a.str("to")?, "to")?;
    od.session.view_microversion(mv).map_err(|e| OpError::new("history", format!("{e:#}")))?;
    let label = point_label(od, mv);
    Ok(json!({ "viewing": od.session.viewing_version(), "label": label, "tabs": summary(od.doc()) }).into())
}

fn compare(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let doc_arg = a.opt_str("doc")?;
    if a.bool_or("stop", false)? {
        let shown = show(ctx, doc_arg, UiRequest::Compare(None))?;
        return Ok(json!({ "comparing": false, "shown_in_app": shown }).into());
    }
    let od = ctx.doc(doc_arg)?;
    let target = history_point(od, a.opt_str("target")?.ok_or_else(|| OpError::param("target", "required (or `stop`)"))?, "target")?;
    // The base: given, else what the window shows.
    let base = match a.opt_str("base")? {
        Some(b) => history_point(od, b, "base")?,
        None => od.session.viewing,
    };
    let side = |mv: Option<MicroversionId>| match mv {
        Some(m) => CompareSide::Entry(m),
        None => CompareSide::Workspace(od.session.branch),
    };
    let (bd, td) = (read_at(od, base)?, read_at(od, target)?);
    let req = CompareRequest { base: side(base), base_label: point_label(od, base), target: side(target), target_label: point_label(od, target) };
    let tabs: Vec<Value> = bd
        .ordered_tabs()
        .into_iter()
        .filter_map(|t| {
            let st = tab_compare(&bd, &td, t.id)?;
            let mut v = json!({ "id": t.id.to_string(), "name": t.name, "status": st.name() });
            if st == crate::window::TabCompare::Differs
                && let (TabContent::PartStudio(b), Some(TabContent::PartStudio(tt))) = (&t.content, td.tab(t.id).map(|x| &x.content))
            {
                let feats: Vec<Value> = noshape_model::compare::compare_features(b, tt)
                    .into_iter()
                    .filter(|f| f.status.is_some() || f.moved.is_some())
                    .map(|f| {
                        let status = match (&f.status, f.moved) {
                            (_, Some(_)) => "moved",
                            (Some(noshape_model::compare::ChangeKind::Added), _) => "added",
                            (Some(noshape_model::compare::ChangeKind::Removed), _) => "removed",
                            _ => "modified",
                        };
                        json!({ "id": f.id.to_string(), "name": f.name, "type": f.type_id, "status": status })
                    })
                    .collect();
                v["features"] = json!(feats);
            }
            Some(v)
        })
        .collect();
    let (bl, tl) = (req.base_label.clone(), req.target_label.clone());
    let shown = show(ctx, doc_arg, UiRequest::Compare(Some(req)))?;
    Ok(json!({ "comparing": true, "base": bl, "target": tl, "tabs": tabs, "shown_in_app": shown }).into())
}

fn repair_view(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let doc_arg = a.opt_str("doc")?;
    if a.bool_or("close", false)? {
        let shown = show(ctx, doc_arg, UiRequest::Repair(None))?;
        return Ok(json!({ "open": false, "shown_in_app": shown }).into());
    }
    let od = ctx.doc(doc_arg)?;
    let mv = history_point(od, a.opt_str("at")?.ok_or_else(|| OpError::param("at", "required (or `close`)"))?, "at")?.ok_or_else(|| OpError::param("at", "a version or change, not the workspace"))?;
    let label = point_label(od, Some(mv));
    let tabs = summary(&read_at(od, Some(mv))?);
    let shown = show(ctx, doc_arg, UiRequest::Repair(Some((mv, label.clone()))))?;
    Ok(json!({ "open": true, "label": label, "tabs": tabs, "shown_in_app": shown }).into())
}

// ------------------------------------------------------------ drawings

fn drawing_tab(ctx: &mut Ctx, a: &Args) -> Result<TabId, OpError> {
    let od = ctx.doc(a.opt_str("doc")?)?;
    super::drawing::drawing_tab(od, a)
}

fn switch_sheet(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let od = ctx.doc(a.opt_str("doc")?)?;
    let tab = super::drawing::drawing_tab(od, a)?;
    let mut d = crate::drawing::drawing_of(od.doc(), tab).cloned().expect("drawing");
    let n = d.sheets.len();
    let cur = d.active_sheet.min(n.saturating_sub(1));
    let i = match (a.opt_str("step")?, a.get("sheet")) {
        (Some(_), Some(_)) => return Err(OpError::param("step", "give `sheet` or `step`")),
        (Some("first"), None) => 0,
        (Some("last"), None) => n - 1,
        (Some("next"), None) => (cur + 1).min(n - 1),
        (Some("previous"), None) => cur.saturating_sub(1),
        (Some(_), None) => return Err(OpError::param("step", "first, last, next or previous")),
        (None, Some(_)) => super::drawing::sheet_index(&d, a)?,
        (None, None) => return Err(OpError::param("sheet", "give `sheet` or `step`")),
    };
    if i != cur {
        d.active_sheet = i;
        super::drawing::commit(od, tab, i, d, "Switch sheet")?;
    }
    let mut out = super::drawing::reply(od, tab, i, false)?;
    out["shown_sheet"] = json!(i + 1);
    Ok(out.into())
}

fn sheets_panel(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let doc_arg = a.opt_str("doc")?;
    let tab = drawing_tab(ctx, a)?;
    let od = ctx.doc(doc_arg)?;
    let d = crate::drawing::drawing_of(od.doc(), tab).cloned().expect("drawing");
    let cur = d.active_sheet.min(d.sheets.len().saturating_sub(1));
    let sheets: Vec<Value> = d
        .sheets
        .iter()
        .enumerate()
        .map(|(i, s)| {
            json!({
                "sheet": i + 1,
                "name": s.name,
                "shown": i == cur,
                "views": s.views.iter().map(|v| json!({ "id": v.id.0, "kind": super::drawing::kind_name(&v.kind), "label": v.label, "name": v.name })).collect::<Vec<_>>(),
                "tables": s.tables.iter().map(|t| json!({ "id": t.id, "kind": super::drawing::variant_name(&t.kind) })).collect::<Vec<_>>(),
            })
        })
        .collect();
    let open = a.bool_or("open", true)?;
    let shown = show(ctx, doc_arg, UiRequest::SheetsPanel { tab, open })?;
    Ok(json!({ "sheets": sheets, "open": open, "shown_in_app": shown }).into())
}
