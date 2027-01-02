//! Documents and tabs.

use super::{doc_field, s};
use crate::docedit;
use crate::error::OpError;
use crate::registry::{Args, Op, OpOutput, opt, req};
use crate::{Ctx, OpenDoc, doc};
use noshape_model::Document;
use noshape_units::{AngleUnit, LengthUnit, OTHER_UNITS, OTHER_UNITS_SHOWN};
use serde_json::{Value, json};
use std::path::Path;

pub fn ops() -> Vec<Op> {
    vec![
        Op {
            group: "document",
            verb: "create",
            summary: "Create a new document file",
            description: "Creates a .noshape document (one SQLite file holding every tab and the whole edit history). Like a new Onshape document it has \"Part Studio 1\" and \"Assembly 1\". Becomes the current document. Every later edit is saved immediately as a microversion (there is no Save).",
            fields: vec![
                opt("path", s(), "Where to create it: a full path (\"/home/ann/parts/bracket.noshape\"), or a file name (\"bracket\", \"bracket.noshape\") for the documents folder the app lists (noshape's documents folder in the user's Documents). Default: a new \"Untitled <n>.noshape\" there. Must not exist. The reply's `path` is where it is."),
                opt("length_unit", json!({ "type": "string", "enum": ["mm", "cm", "m", "in", "ft", "yd", "um"] }), "Workspace length unit (default mm): bare numbers in length fields use it."),
                opt("angle_unit", json!({ "type": "string", "enum": ["deg", "rad"] }), "Workspace angle unit (default deg)."),
                opt("if_exists", json!({ "type": "string", "enum": ["error", "open"] }), "A file already at `path`: \"error\" (default) or \"open\" (opens it, the reply says `existed`). A document this session made and hasn't edited yet opens either way."),
            ],
            mutates: true,
            destructive: false,
            run: create,
        },
        Op {
            group: "document",
            verb: "update_workspace",
            summary: "Move the workspace to the latest feature library (FeatureScript standard library) version (☰ › Update workspace…)",
            description: "Noshape ships one standard library, so a workspace is always at the latest: the reply says so in Onshape's words (`message`) with the version (`std_version`). References to other documents' versions are updated with document_update_references.",
            fields: vec![doc_field()],
            mutates: false,
            destructive: false,
            run: update_workspace,
        },
        Op {
            group: "document",
            verb: "update_references",
            summary: "References to other documents' versions with a newer version (the Reference manager's Update to latest), and updating them",
            description: "Lists the Derived features and inserted Variable Studios that use an older version of another document than its newest one (`outdated`: what, its version, the newest). With `apply`, points them all at their newest version in one edit, as the Reference manager's Update all. `linked` lists every document referred to with its version and the ones it offers (Selective update); `documents` moves only those, each to its `version` or the newest. `missing` lists the linked documents that weren't found where they were, beside this document or in the library, or that more than one file could be: give each its `file` in `documents` (the notice's Choose file…).",
            fields: vec![doc_field(), opt("apply", json!({ "type": "boolean", "default": false }), "Update them all."), opt("documents", json!({ "type": "array", "items": { "type": "object", "properties": { "document": { "type": "string" }, "version": { "type": "string" }, "file": { "type": "string" } }, "required": ["document"] } }), "Selective update: only these documents (by name), each to a version of its Version graph (default: the newest). With `file`: where a missing document is now.")],
            mutates: true,
            destructive: false,
            run: update_references,
        },
        Op {
            group: "document",
            verb: "open",
            summary: "Open a document file and make it current",
            description: "Opens an existing .noshape file. Later calls without `doc` use it. A feature whose regeneration stopped the last process that evaluated it (a kernel crash) is rolled back on open (the rollback bar above it, one history entry) and named in `recovered`, so the document opens; edit or delete it, then move the rollback bar back. Tabs that an older version moved here together, and that lost each other on the way, are linked again when the document they came from is in the same folder or in the library (one history entry, named in `recovered` too).",
            fields: vec![req("path", s(), "Path of the .noshape file.")],
            mutates: false,
            destructive: false,
            run: open,
        },
        Op {
            group: "document",
            verb: "info",
            summary: "Describe a document: tabs, units, history state",
            description: "Lists the tabs in tab-bar order (id, name, kind), the workspace units, the branch, whether it is protected (workspace protection) or read-only, and whether undo/redo are available.",
            fields: vec![doc_field()],
            mutates: false,
            destructive: false,
            run: info,
        },
        Op {
            group: "document",
            verb: "close",
            summary: "Close an open document",
            description: "Forgets the document in this session (its file stays). Edits are already saved.",
            fields: vec![doc_field()],
            mutates: false,
            destructive: false,
            run: close,
        },
        Op {
            group: "document",
            verb: "protect",
            summary: "Turn on workspace protection for a branch",
            description: "Versions and history › workspace row › Workspace protection… › Enable workspace protection. A protected workspace takes no direct model edits (geometry, drawings, tabs, settings, undo/redo, restore): those fail with error `protected`. Make changes on another branch and merge them in; versions, branches and merges stay allowed.",
            fields: vec![doc_field(), opt("branch", s(), "Branch name or id (default: the current one).")],
            mutates: true,
            destructive: false,
            run: protect,
        },
        Op {
            group: "document",
            verb: "unprotect",
            summary: "Turn off workspace protection for a branch",
            description: "Clears Enable workspace protection: the workspace takes edits again.",
            fields: vec![doc_field(), opt("branch", s(), "Branch name or id (default: the current one).")],
            mutates: true,
            destructive: false,
            run: unprotect,
        },
        Op {
            group: "document",
            verb: "set_units",
            summary: "Change the workspace units",
            description: "Document › Workspace units: the units bare numbers take and values are shown in.",
            fields: vec![
                doc_field(),
                opt("length_unit", json!({ "type": "string", "enum": ["mm", "cm", "m", "in", "ft", "yd", "um"] }), "Length unit."),
                opt("angle_unit", json!({ "type": "string", "enum": ["deg", "rad"] }), "Angle unit."),
                opt("length_precision", json!({ "type": "integer", "minimum": 0, "maximum": 8 }), "Decimals shown for lengths."),
                opt("angle_precision", json!({ "type": "integer", "minimum": 0, "maximum": 8 }), "Decimals shown for angles."),
                opt("other_units", json!({ "type": "object", "additionalProperties": { "type": "string" } }), "The dialog's other rows by name and unit: {\"Pressure\": \"Pascal\", \"Density\": \"Kilogram per cubic meter\"}."),
            ],
            mutates: true,
            destructive: false,
            run: set_units,
        },
        Op {
            group: "tab",
            verb: "create",
            summary: "Insert a new tab (Part Studio, Assembly, Drawing, Variable Studio, Feature Studio, Material Library)",
            description: "The tab bar's \"+\" menu. Gets the next default name (\"Part Studio 2\") unless `name` is given, and goes after `after` (default: the end).",
            fields: vec![
                doc_field(),
                req("kind", json!({ "type": "string", "enum": docedit::TAB_KINDS.iter().map(|k| k.0).collect::<Vec<_>>() }), "Tab kind."),
                opt("name", s(), "Name (default: next default name)."),
                opt("after", s(), "Tab (name or id) to place the new tab after."),
            ],
            mutates: true,
            destructive: false,
            run: tab_create,
        },
        Op {
            group: "tab",
            verb: "rename",
            summary: "Rename a tab",
            description: "",
            fields: vec![doc_field(), req("tab", s(), "Tab name or id."), req("name", s(), "New name.")],
            mutates: true,
            destructive: false,
            run: tab_rename,
        },
        Op {
            group: "tab",
            verb: "properties",
            summary: "A Part Studio's, Variable Studio's, Feature Studio's or file's Properties… (tab menu)",
            description: "Without fields, replies with the tab's properties. Name (the tab's: an undoable rename), description, part number, revision, vendor, project, product line, titles, Not revision managed, Exclude from all BOMs, Unit of measure and custom properties, kept with the document as release management reads them. Fields not given keep their value; an empty text clears it. Assemblies: assembly_properties; drawings: drawing_properties.",
            fields: vec![doc_field(), req("tab", s(), "Tab name or id."), opt("name", s(), "Name."), opt("description", s(), "Description."), opt("part_number", s(), "Part number."), opt("revision", s(), "Revision.")]
                .into_iter()
                .chain(super::parts::meta_fields())
                .collect(),
            mutates: true,
            destructive: false,
            run: tab_properties,
        },
        Op {
            group: "tab",
            verb: "duplicate",
            summary: "Duplicate a tab",
            description: "Tab › Duplicate: \"<name> Copy 1\" right after it.",
            fields: vec![doc_field(), req("tab", s(), "Tab name or id.")],
            mutates: true,
            destructive: false,
            run: tab_duplicate,
        },
        Op {
            group: "tab",
            verb: "paste",
            summary: "Copy a tab into a document (Tab › Copy to clipboard, then + › Paste tab)",
            description: "In its own document: a copy that uses the same tabs (\"Part Studio 1 Copy 1\"). From another document (`from`): the tabs it uses come along; a name already taken gets \" (1)\".",
            fields: vec![
                doc_field(),
                req("tab", s(), "Name or id of the tab to copy."),
                opt("from", s(), "The document the tab is in (as `doc`; default: the one it is pasted into)."),
                opt("after", s(), "Tab to put it behind (name or id; default: at the end, in its own document behind the copied tab)."),
            ],
            mutates: true,
            destructive: false,
            run: tab_paste,
        },
        Op {
            group: "tab",
            verb: "show_code",
            summary: "A Part Studio's FeatureScript representation (Tab › Show code)",
            description: "The view-only code the Part Studio tab's Show code panel shows: the FeatureScript version and geometry.fs import, the \"Default Units\" annotation, main / build / buildPrivate = definePartStudio(…), and one `features.<id> = function(id) { … }` block per feature in list order: every parameter of std's precondition (enums as `Type.VALUE`, quantities as `{ 'value' : try(…), 'expression' : \"…\" }.value`), selections as packed persistent queries (`qCompressed`) in Onshape's form with our feature and sketch entity ids, a sketch's entities, constraints and initial guess.",
            fields: vec![doc_field(), req("tab", s(), "Part Studio tab name or id.")],
            mutates: false,
            destructive: false,
            run: tab_show_code,
        },
        Op {
            group: "tab",
            verb: "delete",
            summary: "Delete a tab",
            description: "As in Onshape, undo does not bring it back (history restore does). Fails if it is the last tab. Other tabs that use it (assembly instances, drawings, derived parts) are listed in the reply; they will show errors.",
            fields: vec![doc_field(), req("tab", s(), "Tab name or id.")],
            mutates: true,
            destructive: true,
            run: tab_delete,
        },
        Op {
            group: "tab",
            verb: "folder_create",
            summary: "Create a tab folder",
            description: "The tab bar's \"+\" › Create folder: \"Folder 1\" (next free number) unless `name` is given, inside `folder` (default: the root). Folders nest up to Onshape's depth limit.",
            fields: vec![doc_field(), opt("name", s(), "Folder name (default: the next \"Folder N\")."), opt("folder", s(), "Folder (name or id) to create it in (default: the root).")],
            mutates: true,
            destructive: false,
            run: tab_folder_create,
        },
        Op {
            group: "tab",
            verb: "move",
            summary: "Move a tab or tab folder into a folder, out to its parent, or before another tab",
            description: "Dragging a tab onto a folder tab (or onto 🏠: the root), Tab › Move to parent folder (`to_parent`), or dragging it along the bar (`before`: it goes in front of that tab, in that tab's folder). Like Onshape, the tab order isn't undoable; moving between folders is. Refused for a folder into itself or past the depth limit.",
            fields: vec![
                doc_field(),
                req("tab", s(), "Tab or folder (name or id) to move."),
                opt("folder", s(), "Target folder (name or id); omit (without `to_parent` / `before`) for the root."),
                opt("to_parent", json!({ "type": "boolean" }), "Move to parent folder: out of its folder into the one around it."),
                opt("before", s(), "Tab or folder (name or id) to put it in front of."),
            ],
            mutates: true,
            destructive: false,
            run: tab_move,
        },
        Op {
            group: "tab",
            verb: "move_to_document",
            summary: "Move tabs to a new or another document (Tab › Move to document…)",
            description: "The tabs (or tab folders, with what they hold), and the tabs they use unless `referenced` is false, go to a new document named `name` (\"Untitled document\" by default, its file next to this document's) or, with `document`, into that existing document, which gets a version named `version` with them; they are deleted here. What is left behind refers to them there; tabs moved without those they use refer back to this document, which gets a version for it. Not undoable, as Onshape's. The other document must not be open in another window. A document keeps at least one tab.",
            fields: vec![
                doc_field(),
                req("tabs", json!({ "type": "array", "items": { "type": "string" } }), "Tabs or folders (names or ids) to move."),
                opt("name", s(), "The new document's name (default \"Untitled document\")."),
                opt("document", s(), "An existing document's path to move them into instead (Other documents)."),
                opt("version", s(), "With `document`: the Target version name (default the next one, \"V2\")."),
                opt("referenced", json!({ "type": "boolean", "default": true }), "Move all referenced tabs: the tabs the moved ones use (a Part Studio's Variable Studio) go too."),
            ],
            mutates: true,
            destructive: true,
            run: tab_move_to_document,
        },
        Op {
            group: "tab",
            verb: "folder_unpack",
            summary: "Unpack a tab folder",
            description: "Folder › Unpack: the folder goes; its tabs and folders move to its parent, at the end of the tab list (as Onshape).",
            fields: vec![doc_field(), req("folder", s(), "Folder name or id.")],
            mutates: true,
            destructive: false,
            run: tab_folder_unpack,
        },
    ]
}

/// A tab or tab folder by name or id.
fn find_tab_or_folder(d: &Document, key: &str, param: &'static str) -> Result<noshape_model::document::TabId, OpError> {
    let k = key.trim();
    if let Some(f) = d.settings.folders.iter().find(|f| f.id.to_string() == k || f.name == k) {
        return Ok(f.id);
    }
    doc::find_tab(d, k).map_err(|e| e.with_param(param))
}

fn find_folder(d: &Document, key: &str, param: &'static str) -> Result<noshape_model::document::TabId, OpError> {
    let k = key.trim();
    d.settings.folders.iter().find(|f| f.id.to_string() == k || f.name == k).map(|f| f.id).ok_or_else(|| {
        let names: Vec<&str> = d.settings.folders.iter().map(|f| f.name.as_str()).collect();
        OpError::not_found(format!("no tab folder `{key}`; folders: {}", names.join(", "))).with_param(param)
    })
}

fn tab_folder_create(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let od = ctx.doc(a.opt_str("doc")?)?;
    let parent = a.opt_str("folder")?.map(|f| find_folder(od.doc(), f, "folder")).transpose()?;
    let name = match a.opt_str("name")? {
        Some(n) => n.to_string(),
        None => od.doc().next_folder_name(parent),
    };
    if parent.is_some_and(|p| od.doc().ancestors(p).len() + 2 > noshape_model::document::MAX_FOLDER_DEPTH) {
        return Err(OpError::invalid("folders don't nest that deep").with_param("folder"));
    }
    let id = od.session.edit_document("Create folder", |d| d.add_folder(&name, parent))?;
    Ok(json!({ "folder": { "id": id.to_string(), "name": name } }).into())
}

fn tab_move(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let od = ctx.doc(a.opt_str("doc")?)?;
    let id = find_tab_or_folder(od.doc(), a.str("tab")?, "tab")?;
    let before = a.opt_str("before")?.map(|b| find_tab_or_folder(od.doc(), b, "before")).transpose()?;
    let to_parent = a.bool_or("to_parent", false)?;
    let target = if let Some(b) = before {
        od.doc().parent_of(b)
    } else if to_parent {
        let Some(p) = od.doc().parent_of(id) else { return Err(OpError::invalid("it isn't in a folder").with_param("to_parent")) };
        od.doc().parent_of(p)
    } else {
        a.opt_str("folder")?.map(|f| find_folder(od.doc(), f, "folder")).transpose()?
    };
    if od.doc().parent_of(id) != target {
        let moved = od.session.edit_document("Move to folder", |d| {
            let moved = d.set_parent(id, target);
            if moved && target.is_some() {
                d.move_to_end_of_order(id);
            }
            moved
        })?;
        if !moved {
            return Err(OpError::invalid("a folder can't go into itself or nest deeper than Onshape allows").with_param("folder"));
        }
    }
    if let Some(b) = before {
        // Live: a reorder isn't undoable.
        od.session.edit_document_not_undoable("Reorder tabs", |d| d.move_in_order(id, Some(b)))?;
    }
    let folder = target.and_then(|t| od.doc().folder(t)).map(|f| f.name.clone());
    Ok(json!({ "moved": id.to_string(), "folder": folder }).into())
}

fn tab_move_to_document(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let target = a.opt_str("document")?.map(std::path::PathBuf::from);
    if let Some(t) = &target {
        if !t.exists() {
            return Err(OpError::invalid(format!("{} doesn't exist", t.display())).with_param("document"));
        }
        let canon = |p: &Path| p.canonicalize().unwrap_or_else(|_| p.to_path_buf());
        if ctx.open_paths().iter().any(|p| canon(p) == canon(t)) || ctx.live_server(t).is_some() {
            return Err(OpError::invalid("the document is open: close it first").with_param("document"));
        }
    }
    let name = a.opt_str("name")?.unwrap_or("Untitled document").to_string();
    let version = match (&target, a.opt_str("version")?) {
        (None, Some(_)) => return Err(OpError::param("version", "only with `document`: a new document starts with the tabs")),
        (Some(_), Some(v)) if v.trim().is_empty() => return Err(OpError::param("version", "enter a version name")),
        (Some(_), Some(v)) => v.to_string(),
        (Some(t), None) => crate::tab_move::offered_version(t).map_err(|e| OpError::invalid(format!("{e:#}")).with_param("document"))?,
        (None, None) => String::new(),
    };
    let od = ctx.doc(a.opt_str("doc")?)?;
    if target.as_deref().is_some_and(|t| t.canonicalize().ok() == od.session.path.canonicalize().ok()) {
        return Err(OpError::invalid("the tabs are already in this document").with_param("document"));
    }
    let keys = a.array("tabs")?;
    if keys.is_empty() {
        return Err(OpError::param("tabs", "select a tab to move"));
    }
    let mut ids = Vec::new();
    for k in keys {
        let Some(k) = k.as_str() else { return Err(OpError::param("tabs", "tab names or ids (strings)")) };
        ids.push(find_tab_or_folder(od.doc(), k, "tabs")?);
    }
    if a.bool_or("referenced", true)? {
        ids.extend(crate::tab_move::referenced(od.doc(), &ids));
    }
    let names: Vec<String> = ids.iter().filter_map(|t| od.doc().tab(*t).map(|x| x.name.clone()).or_else(|| od.doc().folder(*t).map(|f| f.name.clone()))).collect();
    let dest = match &target {
        Some(t) => crate::tab_move::Destination::Existing { path: t, version: &version },
        None => crate::tab_move::Destination::New(&name),
    };
    let path = crate::tab_move::move_tabs(&mut od.session, &ids, dest).map_err(|e| OpError::invalid(format!("{e:#}")).with_param(if target.is_some() { "document" } else { "tabs" }))?;
    let to = noshape_store::Document::open_read_only(&path).ok().and_then(|d| d.meta().ok()).map(|m| m.name).unwrap_or_else(|| name.clone());
    Ok(json!({ "moved": names, "document": path.display().to_string(), "message": crate::tab_move::moved_message(&names, &to), "tabs": describe(od)["tabs"] }).into())
}

fn tab_folder_unpack(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let od = ctx.doc(a.opt_str("doc")?)?;
    let id = find_folder(od.doc(), a.str("folder")?, "folder")?;
    let name = od.doc().folder(id).map(|f| f.name.clone()).unwrap_or_default();
    od.session.edit_document("Unpack folder", |d| d.unpack_folder(id))?;
    Ok(json!({ "unpacked": name }).into())
}

fn length_unit(s: &str) -> Result<LengthUnit, OpError> {
    s.parse().map_err(|_| OpError::param("length_unit", "unknown length unit (mm, cm, m, in, ft, yd, um)"))
}

fn angle_unit(s: &str) -> Result<AngleUnit, OpError> {
    s.parse().map_err(|_| OpError::param("angle_unit", "unknown angle unit (deg, rad)"))
}

pub(crate) fn describe(od: &OpenDoc) -> Value {
    let d = od.doc();
    let folder_of = |id| d.parent_of(id).and_then(|p| d.folder(p)).map(|f| f.name.clone());
    let tabs: Vec<Value> = d.ordered_tabs().iter().map(|t| json!({ "id": t.id.to_string(), "name": t.name, "kind": t.content.kind_name(), "folder": folder_of(t.id) })).collect();
    let folders: Vec<Value> = d.settings.folders.iter().map(|f| json!({ "id": f.id.to_string(), "name": f.name, "folder": folder_of(f.id) })).collect();
    let u = &d.settings.units;
    let mut v = json!({
        "path": od.session.path.display().to_string(),
        "name": od.session.name(),
        "tabs": tabs,
        "folders": folders,
        "units": {
            "length": u.length.to_string(),
            "angle": u.angle.to_string(),
            "length_precision": u.length_precision,
            "angle_precision": u.angle_precision,
            "other": OTHER_UNITS.iter().enumerate().map(|(i, o)| (o.0.to_string(), json!(u.other_unit_name(i)))).collect::<serde_json::Map<_, _>>(),
        },
        "can_undo": od.session.can_undo(),
        "can_redo": od.session.can_redo(),
        "read_only": od.session.read_only(),
        "branch": od.session.store.list_branches().ok().and_then(|l| l.into_iter().find(|b| b.id == od.session.branch)).map(|b| b.name),
        "protected": od.session.is_protected(),
    });
    // Features that had stopped a process while regenerating, rolled back on open (qa DOC-POISON).
    if !od.session.recovered.is_empty() {
        v["recovered"] = json!(od.session.recovered);
    }
    v
}

/// Where `document_create` makes its file: a full path as given, a bare name (".noshape" added) in the documents
/// folder, nothing: a free "Untitled <n>.noshape" there; another relative path from `relative_to` (the shell's folder
/// for a CLI call; the documents folder for the MCP server, whose own folder means nothing to the user). Always
/// absolute.
pub fn new_document_path(path: Option<&str>, documents: &Path, relative_to: Option<&Path>) -> Result<std::path::PathBuf, OpError> {
    let p = match path.map(str::trim).filter(|p| !p.is_empty()) {
        None => (1..).map(|n| documents.join(format!("Untitled {n}.noshape"))).find(|p| !p.exists()).expect("a free name"),
        Some(p) => {
            let given = Path::new(p);
            let bare = given.parent().is_none_or(|d| d.as_os_str().is_empty());
            let mut p = match relative_to {
                _ if bare => documents.join(given),
                Some(base) if given.is_relative() => base.join(given),
                _ => given.to_path_buf(),
            };
            if p.extension().is_none() {
                p.set_extension("noshape");
            }
            p
        }
    };
    if p.is_absolute() {
        return Ok(p);
    }
    std::env::current_dir().map(|d| d.join(&p)).map_err(|e| OpError::new("io", format!("the current folder: {e}")).with_param("path"))
}

fn create(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let mut d = Document::new();
    if let Some(u) = a.opt_str("length_unit")? {
        d.settings.units.length = length_unit(u)?;
    }
    if let Some(u) = a.opt_str("angle_unit")? {
        d.settings.units.angle = angle_unit(u)?;
    }
    let documents = ctx.documents.clone().unwrap_or_else(noshape_scene::documents_dir);
    let relative_to = if ctx.one_shot { None } else { Some(documents.as_path()) };
    let path = new_document_path(a.opt_str("path")?, &documents, relative_to)?;
    if path.exists() {
        // `if_exists: "open"`, or this session's own document still as it was made (an agent's retry).
        if a.opt_str("if_exists")? == Some("open") || ctx.is_unedited_creation(&path) {
            let od = ctx.open(&path).map_err(|e| e.with_param("path"))?;
            let mut v = describe(od);
            v["existed"] = json!(true);
            return Ok(v.into());
        }
        return Err(OpError::invalid(format!("{} already exists: open it with document_open (or document_create with if_exists \"open\"), or choose another name", path.display())).with_param("path"));
    }
    let od = ctx.create(&path, d)?;
    Ok(describe(od).into())
}

fn open(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    // A bare or relative name the server's own folder doesn't hold: the documents folder's.
    let given = Path::new(a.str("path")?);
    let path = if given.is_relative() && !given.exists() && !ctx.one_shot {
        let documents = ctx.documents.clone().unwrap_or_else(noshape_scene::documents_dir);
        let mut p = documents.join(given);
        if p.extension().is_none() {
            p.set_extension("noshape");
        }
        p
    } else {
        given.to_path_buf()
    };
    let od = ctx.open(&path).map_err(|e| e.with_param("path"))?;
    Ok(describe(od).into())
}

fn info(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    Ok(describe(ctx.doc(a.opt_str("doc")?)?).into())
}

fn close(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let p = ctx.close(a.opt_str("doc")?)?;
    Ok(json!({ "closed": p.display().to_string() }).into())
}

fn set_protected(ctx: &mut Ctx, a: &Args, on: bool) -> Result<OpOutput, OpError> {
    let od = ctx.doc(a.opt_str("doc")?)?;
    let b = match a.opt_str("branch")? {
        Some(k) => super::history::branch_id(od, k)?,
        None => od.session.branch,
    };
    od.session.set_branch_protected(b, on)?;
    let mut v = describe(od);
    v["changed_branch"] = json!(b.to_string());
    Ok(v.into())
}

fn protect(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    set_protected(ctx, a, true)
}

fn unprotect(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    set_protected(ctx, a, false)
}

fn set_units(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let od = ctx.doc(a.opt_str("doc")?)?;
    let mut u = od.doc().settings.units;
    if let Some(x) = a.opt_str("length_unit")? {
        u.length = length_unit(x)?;
    }
    if let Some(x) = a.opt_str("angle_unit")? {
        u.angle = angle_unit(x)?;
    }
    if let Some(p) = a.opt_u64("length_precision")? {
        u.length_precision = p.min(8) as u8;
    }
    if let Some(p) = a.opt_u64("angle_precision")? {
        u.angle_precision = p.min(8) as u8;
    }
    for (row, unit) in a.object("other_units")?.into_iter().flatten() {
        let i = OTHER_UNITS.iter().position(|o| o.0 == row).ok_or_else(|| OpError::param("other_units", &format!("Workspace units has no row \"{row}\"")))?;
        let names = OTHER_UNITS[i].2;
        let k = OTHER_UNITS_SHOWN[i].iter().find(|&&k| Some(names[k as usize]) == unit.as_str()).ok_or_else(|| {
            let offered: Vec<&str> = OTHER_UNITS_SHOWN[i].iter().map(|&k| names[k as usize]).collect();
            OpError::param("other_units", &format!("{row} takes one of: {}", offered.join(", ")))
        })?;
        u.other[i].0 = *k;
    }
    od.session.set_units(u, docedit::UNITS_DESCRIPTION)?;
    Ok(describe(od).into())
}

fn tab_create(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let od = ctx.doc(a.opt_str("doc")?)?;
    // The kind as document_info prints it ("Part Studio") or in snake case
    // ("variable_studio") works too.
    let kind: String = a.str("kind")?.chars().filter(|c| !c.is_whitespace() && *c != '_' && *c != '-').collect::<String>().to_lowercase();
    let (base, content) = docedit::new_tab_content(&kind).ok_or_else(|| OpError::param("kind", &format!("unknown tab kind; one of {}", docedit::TAB_KINDS.iter().map(|k| k.0).collect::<Vec<_>>().join(", "))))?;
    let after = match a.opt_str("after")? {
        Some(t) => Some(doc::find_tab(od.doc(), t).map_err(|e| e.with_param("after"))?),
        None => None,
    };
    let name = a.opt_str("name")?.map(str::to_string);
    let id = od.session.edit_document(&docedit::insert_tab_description(base), |d| {
        let id = docedit::insert_tab(d, base, content, after);
        if let Some(n) = &name {
            docedit::rename_tab(d, id, n);
        }
        id
    })?;
    let t = od.doc().tab(id).expect("created");
    Ok(json!({ "tab": { "id": id.to_string(), "name": t.name, "kind": t.content.kind_name() } }).into())
}

fn tab_rename(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let od = ctx.doc(a.opt_str("doc")?)?;
    let tab = doc::find_tab(od.doc(), a.str("tab")?)?;
    let name = a.str("name")?.trim().to_string();
    if name.is_empty() {
        return Err(OpError::param("name", "must not be empty"));
    }
    // Onshape: a tab rename isn't undoable (qa5 TABS5).
    od.session.edit_document_not_undoable(&docedit::rename_tab_description(&name), |d| docedit::rename_tab(d, tab, &name))?;
    Ok(json!({ "tab": tab.to_string(), "name": name }).into())
}

/// Tab › Properties… of the tabs whose metadata the store keeps (keys `tab_description:<id>` …, as the app's dialog).
fn tab_properties(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    use noshape_model::document::TabContent;
    let od = ctx.doc(a.opt_str("doc")?)?;
    let tab = doc::find_tab(od.doc(), a.str("tab")?)?;
    match od.doc().tab(tab).map(|t| &t.content) {
        Some(TabContent::Assembly(_)) => return Err(OpError::param("tab", "an assembly's Properties…: use assembly_properties")),
        Some(TabContent::Drawing(_)) => return Err(OpError::param("tab", "a drawing's Properties…: use drawing_properties")),
        _ => {}
    }
    let io = |e: noshape_store::StoreError| OpError::new("io", e.to_string());
    let key = |k: &str| format!("{k}:{}", tab.0);
    let text = |od: &OpenDoc, k: &str| od.session.store.get_meta(&key(k)).ok().flatten().map(|b| String::from_utf8_lossy(&b).to_string()).unwrap_or_default();
    let mut meta: noshape_model::partstudio::ItemMeta = serde_json::from_str(&text(od, "tab_item_meta")).unwrap_or_default();
    meta.not_revision_managed = text(od, "tab_not_revision_managed") == "1";
    let before = meta.clone();
    super::parts::apply_meta(a, &mut meta)?;
    let mut values: Vec<(&str, String)> = ["tab_description", "tab_part_number", "tab_revision"].into_iter().map(|k| (k, text(od, k))).collect();
    for (field, v) in ["description", "part_number", "revision"].into_iter().zip(values.iter_mut()) {
        if let Some(x) = a.opt_str(field)? {
            v.1 = x.trim().to_string();
        }
    }
    let new_name = a.opt_str("name")?.map(|n| n.trim().to_string());
    if new_name.as_deref() == Some("") {
        return Err(OpError::param("name", "must not be empty"));
    }
    let changed = values.iter().any(|(k, v)| *v != text(od, k)) || meta != before;
    if changed {
        let store = &mut od.session.store;
        for (k, v) in &values {
            store.set_meta(&key(k), Some(v.as_bytes()).filter(|b| !b.is_empty())).map_err(io)?;
        }
        store.set_meta(&key("tab_not_revision_managed"), meta.not_revision_managed.then_some(&b"1"[..])).map_err(io)?;
        store.set_meta(&key("tab_item_meta"), Some(serde_json::to_string(&meta).unwrap_or_default().as_bytes())).map_err(io)?;
    }
    if let Some(name) = new_name
        && od.doc().tab(tab).is_some_and(|t| t.name != name)
    {
        od.session.edit_document(&docedit::rename_tab_description(&name), |d| docedit::rename_tab(d, tab, &name))?;
    }
    let name = od.doc().tab(tab).map(|t| t.name.clone()).unwrap_or_default();
    let mut out = serde_json::to_value(&meta).unwrap_or_else(|_| json!({}));
    out["tab"] = json!(tab.to_string());
    out["name"] = json!(name);
    out["not_revision_managed"] = json!(meta.not_revision_managed);
    for (k, v) in values {
        out[k.trim_start_matches("tab_")] = json!(v);
    }
    Ok(out.into())
}

fn tab_duplicate(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let od = ctx.doc(a.opt_str("doc")?)?;
    let tab = doc::find_tab(od.doc(), a.str("tab")?)?;
    let name = od.doc().tab(tab).map(|t| t.name.clone()).unwrap_or_default();
    let id = od.session.edit_document(&docedit::duplicate_tab_description(&name), |d| docedit::duplicate_tab(d, tab))?.ok_or_else(|| OpError::not_found("tab vanished"))?;
    let t = od.doc().tab(id).expect("created");
    Ok(json!({ "tab": { "id": id.to_string(), "name": t.name, "kind": t.content.kind_name() } }).into())
}

fn tab_paste(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let into = ctx.doc(a.opt_str("doc")?)?.session.path.to_string_lossy().to_string();
    let from = match a.opt_str("from")? {
        Some(from) => ctx.doc(Some(from)).map_err(|e| e.with_param("from"))?,
        None => ctx.doc(Some(&into))?,
    };
    let tab = doc::find_tab(from.doc(), a.str("tab")?)?;
    let copied = crate::tab_move::CopiedTab::of(&from.session, tab).ok_or_else(|| OpError::not_found("tab vanished"))?;
    let od = ctx.doc(Some(&into))?;
    let after = match a.opt_str("after")? {
        Some(t) => Some(find_tab_or_folder(od.doc(), t, "after")?),
        None => a.opt_str("from")?.is_none().then_some(tab),
    };
    let (pasted, id, what) = copied.pasted(od.doc(), &od.session.path, after).map_err(|e| OpError::invalid(format!("{e:#}")).with_param("tab"))?;
    od.session.edit_document(&what, |d| *d = pasted)?;
    let t = od.doc().tab(id).expect("pasted");
    Ok(json!({ "tab": { "id": id.to_string(), "name": t.name, "kind": t.content.kind_name() }, "message": what, "tabs": describe(od)["tabs"] }).into())
}

fn tab_show_code(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let od = ctx.doc(a.opt_str("doc")?)?;
    let tab = doc::find_tab(od.doc(), a.str("tab")?)?;
    let Some(noshape_model::document::TabContent::PartStudio(ps)) = od.doc().tab(tab).map(|t| &t.content) else {
        return Err(OpError::param("tab", "Show code is only for a Part Studio"));
    };
    let code = crate::show_code::part_studio_code(ps, &od.doc().settings.units);
    Ok(json!({ "code": code }).into())
}

fn tab_delete(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let od = ctx.doc(a.opt_str("doc")?)?;
    let tab = doc::find_tab(od.doc(), a.str("tab")?)?;
    if od.doc().tabs.len() <= 1 {
        return Err(OpError::invalid("a document keeps at least one tab").with_param("tab"));
    }
    let name = od.doc().tab(tab).map(|t| t.name.clone()).unwrap_or_default();
    let users: Vec<String> = od.doc().tab_users(tab).into_iter().filter_map(|u| od.doc().tab(u).map(|t| t.name.clone())).collect();
    od.session.edit_document_not_undoable(&docedit::delete_tab_description(&name), |d| {
        d.remove_tab(tab);
    })?;
    Ok(json!({ "deleted": name, "users_now_broken": users }).into())
}

fn update_workspace(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    ctx.doc(a.opt_str("doc")?)?;
    Ok(json!({ "updated": false, "std_version": noshape_featurescript::STD_VERSION, "message": crate::workspace_update::LATEST_MESSAGE }).into())
}

fn update_references(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    use crate::workspace_update as wu;
    let od = ctx.doc(a.opt_str("doc")?)?;
    let list = wu::outdated(od.doc());
    let linked: Vec<wu::LinkedDocument> = wu::linked_documents(wu::links(od.doc())).into_iter().chain(wu::library_documents(od.doc())).collect();
    if let Some(picks) = a.opt_array("documents")? {
        let (files, picks): (Vec<&Value>, Vec<&Value>) = picks.iter().partition(|p| p["file"].is_string());
        if !files.is_empty() {
            let found = choose_files(od, &files)?;
            if picks.is_empty() {
                return Ok(json!({ "found": found }).into());
            }
        }
        let mut moves = Vec::new();
        for p in picks {
            let name = p["document"].as_str().ok_or_else(|| OpError::param("documents", "name each document"))?;
            let of: Vec<&wu::LinkedDocument> = linked.iter().filter(|d| d.name == name).collect();
            if of.is_empty() {
                return Err(OpError::param("documents", &format!("no linked document {name:?}")));
            }
            for d in of {
                let pick = match p["version"].as_str() {
                    None => d.default_pick(),
                    Some(v) => d.version_names().iter().position(|n| n == v).ok_or_else(|| OpError::param("documents", &format!("{name} has no version {v:?} ({})", d.version_names().join(", "))))?,
                };
                if d.moves(pick) {
                    moves.push((d, pick));
                }
            }
        }
        if !moves.is_empty() {
            od.session.edit_document(wu::DESCRIPTION, |doc| moves.iter().for_each(|(d, pick)| d.update(*pick, doc)))?;
        }
        let rows: Vec<Value> = moves.iter().map(|(d, pick)| json!({ "document": d.name, "from": d.current, "to": d.version_names()[*pick] })).collect();
        return Ok(json!({ "updated": rows }).into());
    }
    let rows: Vec<Value> = list.iter().map(|o| json!({ "reference": o.label, "from": o.from, "to": o.to.label })).collect();
    if a.bool_or("apply", false)? && !list.is_empty() {
        od.session.edit_document(wu::DESCRIPTION, |d| list.iter().for_each(|o| wu::apply(o, d)))?;
        return Ok(json!({ "updated": rows }).into());
    }
    let linked: Vec<Value> = linked.iter().map(|d| json!({ "document": d.name, "version": d.current, "versions": d.version_names(), "newer": d.newer.is_some() })).collect();
    let mut v = json!({ "outdated": rows, "linked": linked });
    let missing = crate::links::missing(&crate::links::places(od.doc()));
    if !missing.is_empty() {
        v["missing"] = missing.iter().map(|p| json!({ "document": crate::links::name_at(p), "path": p.display().to_string() })).collect();
    } else if list.is_empty() {
        v["note"] = json!("All references to other documents are up to date.");
    }
    Ok(v.into())
}

/// Points the links to documents that weren't found at the files the user names.
fn choose_files(od: &mut crate::OpenDoc, picks: &[&Value]) -> Result<Vec<Value>, OpError> {
    let missing = crate::links::missing(&crate::links::places(od.doc()));
    let mut out = Vec::new();
    for p in picks {
        let (name, file) = (p["document"].as_str().unwrap_or_default(), p["file"].as_str().unwrap_or_default());
        let of: Vec<_> = missing.iter().filter(|m| crate::links::name_at(m) == name || m.to_str() == Some(name)).collect();
        let [path] = of[..] else {
            return Err(OpError::param("documents", &if of.is_empty() { format!("no missing document {name:?}") } else { format!("{} missing documents are called {name:?}: give its path", of.len()) }));
        };
        od.session.choose_linked_file(path, std::path::Path::new(file)).map_err(|e| OpError::param("documents", &format!("{e:#}")))?;
        out.push(json!({ "document": name, "file": file }));
    }
    Ok(out)
}
