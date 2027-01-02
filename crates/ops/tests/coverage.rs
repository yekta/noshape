//! Every UI command has an agent operation (or is listed as planned or
//! UI-only), checked against the app's own command registries.

use noshape_ops::coverage::{Cover, MENUS, SHORTCUTS};
use noshape_ops::{registry, values};
use std::collections::BTreeSet;

const SHORTCUT_CMDS_RS: &str = include_str!("../../part-studio-ui/src/part_studio/shortcut_cmds.rs");

/// `<prefix>:<name>` ids of the shortcut registry (`ENTRIES`).
fn shortcut_ids() -> Vec<String> {
    noshape_ops::shortcuts::ENTRIES.iter().map(|e| e.id.to_string()).collect()
}

/// Part Studio shortcut names that open a feature: (name, feature type).
fn feature_shortcuts() -> Vec<(String, String)> {
    let start = SHORTCUT_CMDS_RS.find("const FEATURES").expect("FEATURES");
    let body = &SHORTCUT_CMDS_RS[start..start + SHORTCUT_CMDS_RS[start..].find("];").expect("end")];
    body.lines()
        .filter_map(|l| {
            let p: Vec<&str> = l.split('"').collect();
            (p.len() >= 4).then(|| (p[1].to_string(), p[3].to_string()))
        })
        .collect()
}

fn tool_exists(name: &str) -> bool {
    registry::by_tool_name(name).is_some()
}

#[test]
fn every_ui_command_is_listed() {
    let ids = shortcut_ids();
    assert!(ids.len() > 200, "parsed {} shortcut ids; did shortcuts.rs change shape?", ids.len());
    let features = feature_shortcuts();
    assert!(features.len() > 60);
    assert!(tool_exists("feature_add") && tool_exists("sketch_create"));
    let listed: BTreeSet<&str> = SHORTCUTS.iter().map(|(id, _)| *id).collect();
    let mut missing = Vec::new();
    for id in &ids {
        let name = id.split_once(':').map(|x| x.1).unwrap_or("").trim_end_matches('*');
        if id.starts_with("partStudio:")
            && let Some((_, ty)) = features.iter().find(|(n, _)| n == name)
        {
            assert!(noshape_model::features::get(ty).is_some(), "{id} opens unknown feature type {ty}");
            continue;
        }
        if !listed.contains(id.as_str()) {
            missing.push(id.clone());
        }
    }
    assert!(missing.is_empty(), "UI commands with no entry in crates/ops/src/coverage.rs: {missing:?}");
    let stale: Vec<&&str> = listed.iter().filter(|l| !ids.iter().any(|i| i == **l)).collect();
    assert!(stale.is_empty(), "coverage.rs lists commands the UI no longer has: {stale:?}");
    for (id, c) in SHORTCUTS {
        if let Cover::Op(t) = c {
            assert!(tool_exists(t), "{id}: no operation `{t}`");
        }
    }
}

/// The menu item labels of the app's sources, by area (see
/// `coverage::MENUS`): `item("…")`, `icon_item("…")`, `footer_menu_row("…")`, `OsMenuItem::new("…")`.
fn menu_labels() -> BTreeSet<String> {
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../app/src");
    let core = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../app-core/src");
    let drawing = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../drawing-ui/src");
    let assembly = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../assembly-ui/src");
    let part_studio = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../part-studio-ui/src");
    let variables = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../variable-studio-ui/src");
    let history = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../history-ui/src");
    let mut files: Vec<(String, std::path::PathBuf)> = Vec::new();
    let tops = std::fs::read_dir(&src).expect("app sources").chain(std::fs::read_dir(&core).expect("app-core sources")).chain(std::fs::read_dir(&drawing).expect("drawing-ui sources")).chain(std::fs::read_dir(&assembly).expect("assembly-ui sources")).chain(std::fs::read_dir(&part_studio).expect("part-studio-ui sources")).chain(std::fs::read_dir(&variables).expect("variable-studio-ui sources")).chain(std::fs::read_dir(&history).expect("history-ui sources"));
    // Source files only (a crate's test folder, like drawing-ui's drawing_ui_tests/, isn't one).
    for e in tops.flatten().filter(|e| e.path().is_file()) {
        let name = e.file_name().to_string_lossy().to_string();
        let area = if name.starts_with("assembly_") {
            "assembly"
        } else if name.starts_with("drawing_") {
            "drawing"
        } else if name.starts_with("variable_") || name == "history_panel.rs" {
            "document"
        } else if name == "feature_dialog.rs" {
            "partStudio"
        } else if name == "camera_menu.rs" {
            "view"
        } else if name == "agent_setup.rs" || name == "about.rs" || name == "help_menu.rs" {
            "app"
        } else {
            continue;
        };
        files.push((area.into(), e.path()));
    }
    // A studio crate's folders (not its tests) are its area's.
    fn walk(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
        for e in std::fs::read_dir(dir).expect("sources").flatten() {
            let path = e.path();
            let name = e.file_name().to_string_lossy().to_string();
            if name.contains("test") {
                continue;
            }
            if path.is_dir() {
                walk(&path, out);
            } else if name.ends_with(".rs") {
                out.push(path);
            }
        }
    }
    for (area, dir) in [("partStudio", part_studio.clone()), ("assembly", assembly.clone()), ("drawing", drawing.clone())] {
        for sub in std::fs::read_dir(&dir).expect("sources").flatten().map(|e| e.path()).filter(|p| p.is_dir()) {
            let mut paths = Vec::new();
            walk(&sub, &mut paths);
            files.extend(paths.into_iter().map(|p| (area.to_string(), p)));
        }
    }
    // Whole crates: the Feature Studio, release management, preferences; the notifications panel.
    for (area, krate) in [("featureStudio", "feature-studio-ui"), ("release", "release-ui"), ("app", "preferences-ui")] {
        let mut paths = Vec::new();
        walk(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(krate).join("src"), &mut paths);
        files.extend(paths.into_iter().map(|p| (area.to_string(), p)));
    }
    files.push(("app".into(), core.join("notifications.rs")));
    // The documents page.
    files.push(("documents".into(), std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../start-ui/src/start_window.rs")));
    // The history's filter, on that page and in a document.
    files.extend(["documents", "document"].map(|area| (area.to_string(), core.join("history_filter_panel.rs"))));
    let mut out = BTreeSet::new();
    for (area, path) in files {
        let text = std::fs::read_to_string(&path).expect("read source");
        for pat in ["item(\"", "footer_menu_row(\"", "OsMenuItem::new(\""] {
            let mut from = 0;
            while let Some(k) = text[from..].find(pat) {
                let at = from + k;
                from = at + pat.len();
                // `item(` alone or as `icon_item(`, not inside another name.
                if pat.starts_with("item") {
                    let before = text[..at].chars().next_back().unwrap_or(' ');
                    if (before.is_alphanumeric() || before == '_') && !text[..at].ends_with("icon_") {
                        continue;
                    }
                }
                let literal = |rest: &str| {
                    let b = rest.as_bytes();
                    let mut end = 0;
                    while end < b.len() && !(b[end] == b'"' && (end == 0 || b[end - 1] != b'\\')) {
                        end += 1;
                    }
                    end
                };
                let rest = &text[from..];
                let end = literal(rest);
                // A local `item(id, label, …)`: the label is the second string (an `icon_item(label, icon, …)`'s is the first).
                let local = pat.starts_with("footer_") || pat.starts_with("item") && !text[..at].ends_with("icon_");
                let label = match rest[end + 1..].strip_prefix(", \"").filter(|_| local) {
                    Some(next) => &next[..literal(next)],
                    None => &rest[..end],
                };
                out.insert(format!("{area}:{label}"));
            }
        }
    }
    out
}

/// Every operation of the required groups has examples; each is a JSON
/// object naming only the operation's fields, with every required one.
#[test]
fn every_operation_has_examples() {
    use noshape_ops::examples;
    let mut bad_enums = Vec::new();
    for (tool, list) in examples::EXAMPLES {
        let op = registry::by_tool_name(tool).unwrap_or_else(|| panic!("examples for unknown operation {tool}"));
        for e in *list {
            let v: serde_json::Value = serde_json::from_str(e).unwrap_or_else(|err| panic!("{tool}: example {e} isn't JSON: {err}"));
            let o = v.as_object().unwrap_or_else(|| panic!("{tool}: example {e} isn't an object"));
            for (k, val) in o {
                let f = op.fields.iter().find(|f| f.name == k).unwrap_or_else(|| panic!("{tool}: example {e} names `{k}`, not a field"));
                // A value of an enum field is one of its options.
                if let (Some(options), Some(x)) = (f.schema.get("enum").and_then(serde_json::Value::as_array), val.as_str())
                    && !options.iter().any(|o| o == x)
                {
                    bad_enums.push(format!("{tool}: example {e}: `{k}` is not one of {options:?}"));
                }
            }
            for f in op.fields.iter().filter(|f| f.required) {
                assert!(o.contains_key(f.name), "{tool}: example {e} lacks required `{}`", f.name);
            }
        }
    }
    assert!(bad_enums.is_empty(), "examples with values their schema doesn't allow:\n{}", bad_enums.join("\n"));
    let missing: Vec<String> = registry::all().iter().filter(|o| examples::REQUIRED_GROUPS.contains(&o.group) && examples::of(&o.tool_name()).is_empty()).map(|o| o.tool_name()).collect();
    assert!(missing.is_empty(), "operations without examples (crates/ops/src/examples.rs): {missing:?}");
}

#[test]
fn every_menu_item_is_listed() {
    let labels = menu_labels();
    assert!(labels.len() > 300, "parsed {} menu labels; did the menus change shape?", labels.len());
    let listed: BTreeSet<&str> = MENUS.iter().map(|(id, _)| *id).collect();
    let missing: Vec<&String> = labels.iter().filter(|l| !listed.contains(l.as_str())).collect();
    let lines = |v: Vec<String>| v.join("\n");
    assert!(missing.is_empty(), "menu items with no entry in crates/ops/src/coverage.rs MENUS; add these lines (each mapped to the operation that does it):\n{}", lines(missing.iter().map(|l| format!("    ({l:?}, Op(\"…\")),")).collect()));
    let stale: Vec<&&str> = listed.iter().filter(|l| !labels.contains(**l)).collect();
    assert!(stale.is_empty(), "MENUS lists items the UI no longer has; remove these lines:\n{}", lines(stale.iter().map(|l| format!("    ({l:?}, …),")).collect()));
    for (id, c) in MENUS {
        if let Cover::Op(t) = c {
            assert!(tool_exists(t), "{id}: no operation `{t}`");
        }
    }
}

/// Planned menu items, per area: these only go down (lower them as ops land).
#[test]
fn menu_coverage_report() {
    const CEILINGS: [(&str, usize); 4] = [("partStudio", 0), ("assembly", 0), ("drawing", 0), ("document", 0)];
    for (area, ceiling) in CEILINGS {
        let all: Vec<&(&str, Cover)> = MENUS.iter().filter(|(id, _)| id.starts_with(&format!("{area}:"))).collect();
        let planned: Vec<&str> = all.iter().filter(|c| matches!(c.1, Cover::Planned)).map(|c| c.0).collect();
        eprintln!("{area} menus: {} items, {} planned", all.len(), planned.len());
        assert!(planned.len() <= ceiling, "{area}: {} planned menu items ({planned:?}), ceiling {ceiling}", planned.len());
    }
}

/// Every toolbar / shortcut command has an operation or a UI-only reason:
/// none is left Planned.
#[test]
fn coverage_report() {
    let features = feature_shortcuts().len();
    let ops = SHORTCUTS.iter().filter(|c| matches!(c.1, Cover::Op(_))).count();
    let planned = SHORTCUTS.iter().filter(|c| matches!(c.1, Cover::Planned)).count();
    let ui = SHORTCUTS.iter().filter(|c| matches!(c.1, Cover::Ui(_))).count();
    let total = features + SHORTCUTS.len();
    let types = noshape_model::features::all().count();
    eprintln!(
        "agent API coverage: {}/{} UI commands ({} feature shortcuts, {ops} other ops), {ui} UI-only, {planned} planned; {types} feature types via feature_add; {} operations",
        features + ops + ui,
        total,
        features,
        registry::all().len()
    );
    let left: Vec<&str> = SHORTCUTS.iter().filter(|c| matches!(c.1, Cover::Planned)).map(|c| c.0).collect();
    assert!(left.is_empty(), "shortcut commands without an operation: {left:?}");
}

/// Every built-in feature type's dialog defaults convert to the API's JSON
/// and back unchanged, and its schema generates.
#[test]
fn every_feature_type_round_trips_through_json() {
    let units = noshape_units::UnitPrefs::default();
    let doc = noshape_model::Document::new();
    let ps = noshape_model::PartStudio::new();
    let mut n = 0;
    for ty in noshape_model::features::all() {
        let f = ps.new_feature(ty.id, &units).expect("new feature");
        let schema = values::feature_schema(&ty.params, &units, Some(&f.params));
        assert!(schema["properties"].is_object(), "{}", ty.id);
        let json = values::values_to_json(Some(&ty.params), &f.params);
        let mut back = f.params.clone();
        let obj = json.as_object().unwrap().clone();
        values::apply(&ty.params, &mut back, &obj, &units, &doc, &noshape_units::EmptyScope).unwrap_or_else(|e| panic!("{}: {}", ty.id, e.to_json()));
        for (k, v) in &f.params.0 {
            if matches!(v, noshape_model::ParamValue::Sketch(_)) {
                continue;
            }
            // Expressions keep their text; cached values are recomputed.
            let same = match (v, back.get(k)) {
                (noshape_model::ParamValue::Expr(a), Some(noshape_model::ParamValue::Expr(b))) => a.text == b.text,
                (a, b) => Some(a) == b,
            };
            assert!(same, "{}.{k}: {v:?} -> {:?}", ty.id, back.get(k));
        }
        n += 1;
    }
    assert!(n >= 86, "{n} feature types");
}

/// docs/AGENT_API.md's operation reference is the registry's (regenerate
/// with `UPDATE_DOCS=1 cargo test -p noshape-ops --test all coverage::`).
#[test]
fn agent_api_reference_is_current() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/AGENT_API.md");
    let doc = std::fs::read_to_string(path).expect("docs/AGENT_API.md");
    let new = noshape_ops::reference::splice(&doc).expect("the generated-reference markers in docs/AGENT_API.md");
    if std::env::var_os("UPDATE_DOCS").is_some() {
        std::fs::write(path, &new).expect("write docs/AGENT_API.md");
        return;
    }
    assert!(new == doc, "docs/AGENT_API.md's operation reference is out of date: run `UPDATE_DOCS=1 cargo test -p noshape-ops --test all coverage::`");
}

/// Conditional parameters say when the dialog shows them (agent usability:
/// an agent can't see the dialog).
#[test]
fn schema_says_when_parameters_show() {
    let units = noshape_units::UnitPrefs::default();
    let ps = noshape_model::PartStudio::new();
    let desc = |ty: &str, p: &str| {
        let t = noshape_model::features::get(ty).unwrap();
        let f = ps.new_feature(ty, &units).unwrap();
        values::feature_schema(&t.params, &units, Some(&f.params))["properties"][p]["description"].as_str().unwrap().to_string()
    };
    let depth = desc("hole", "holeDepthV3");
    assert!(depth.contains("shown with the defaults; hidden, and ignored, when endStyleV2 is UP_TO_NEXT or UP_TO_ENTITY or THROUGH"), "{depth}");
    let width = desc("chamfer", "width");
    assert!(width.contains("shown with the defaults"), "{width}");
    let other = desc("moveFace", "surfacesAndFaces");
    assert!(other.contains("hidden with the defaults") && other.contains("outputType is CREATE"), "{other}");
    let faces = desc("moveFace", "moveFaces");
    assert!(faces.contains("shown with the defaults") && faces.contains("outputType is CREATE"), "{faces}");
}

/// Everything a user can do in the window an agent can do too (navigation
/// and view actions included): no entry is UI-only (98 before the sweep).
#[test]
fn no_ui_only_entries() {
    let ui: Vec<&str> = SHORTCUTS.iter().chain(MENUS.iter()).filter(|(_, c)| matches!(c, Cover::Ui(_))).map(|(id, _)| *id).collect();
    assert!(ui.is_empty(), "{} UI-only entries: an agent must be able to do what a user can; give each an operation (live mode doing the same in the window)\n{}", ui.len(), ui.join("\n"));
}

/// Every help link in the app (`help::open("<section>", cx)`) opens a section of the offline user guide (no links to
/// Onshape's website: lead 11-08).
#[test]
fn every_help_link_names_a_guide_section() {
    let crates = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut files = Vec::new();
    let mut stack = vec![crates];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
            let p = e.path();
            if p.is_dir() && !p.ends_with("target") && !p.ends_with("tests") {
                stack.push(p);
            } else if p.extension().is_some_and(|x| x == "rs") {
                files.push(p);
            }
        }
    }
    let mut bad = Vec::new();
    let mut seen = 0;
    for f in files {
        let text = std::fs::read_to_string(&f).unwrap_or_default();
        // The name in a call may stand on a line of its own.
        let calls = ["help::open(", "help_link(", "help_mark(", "help_mark_or(", "help_sign(", "label_help(", "modal_help(", "help_dot(", "diag_help("];
        for rest in calls.iter().flat_map(|call| text.match_indices(call).map(|(i, _)| text[i + call.len()..].trim_start())) {
            let Some(rest) = rest.strip_prefix('"') else { continue };
            let Some(end) = rest.find('"') else { continue };
            let section = &rest[..end];
            seen += 1;
            if section != "noshape help" && noshape_ops::about::guide_section(section).is_none() {
                bad.push(format!("{}: \"{section}\"", f.display()));
            }
        }
        assert!(!text.contains("cad.onshape.com/help"), "{}: links to Onshape's help (use help::open with a guide section)", f.display());
    }
    assert!(seen > 60, "found {seen} help links");
    assert!(bad.is_empty(), "help links to sections the guide doesn't have:\n{}", bad.join("\n"));
}

/// F1 in a sketch opens the guide at the current or last tool (live shortcuts-1123): every sketch tool has a section.
#[test]
fn every_sketch_tool_has_a_guide_section() {
    let missing: Vec<_> = noshape_ops::tool_search::all_sketch_tools().map(|t| t.help_title()).chain(["Sketch tools"]).filter(|t| noshape_ops::about::guide_section(t).is_none()).collect();
    assert!(missing.is_empty(), "sketch tools without a guide section: {missing:?}");
    let line = noshape_ops::about::guide_section("Line").unwrap_or_default();
    assert!(line.starts_with("#### Line") && !line.contains("#### Midpoint line"), "one tool's section: {line}");
}

/// Live 11-18 (Preferences › Keyboard shortcuts, General): "Create release", Unassigned, before "Create version".
#[test]
fn the_general_shortcuts_list_create_release_unassigned() {
    use noshape_ops::shortcuts::{ENTRIES, Tab};
    let general: Vec<(&str, Option<&str>)> = ENTRIES.iter().filter(|e| e.tab == Tab::General).map(|e| (e.name, e.default)).collect();
    let at = general.iter().position(|(n, _)| *n == "Create release").expect("Create release listed");
    assert_eq!(general[at].1, None, "Unassigned");
    assert_eq!(general[at + 1].0, "Create version");
}
