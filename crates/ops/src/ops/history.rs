//! Undo/redo, versions, branches (Versions and history panel).

use super::{doc_field, s};
use crate::error::OpError;
use crate::registry::{Args, Op, OpOutput, opt, req};
use crate::{Ctx, doc};
use serde_json::json;

pub fn ops() -> Vec<Op> {
    vec![
        Op {
            group: "history",
            verb: "undo",
            summary: "Undo the last edit",
            description: "With `tab`, undoes the last edit of that tab (Onshape's undo is per tab); otherwise the last edit of the document. `description` names the edit undone.",
            fields: vec![doc_field(), opt("tab", s(), "Tab whose edit to undo.")],
            mutates: true,
            destructive: false,
            run: undo,
        },
        Op {
            group: "history",
            verb: "redo",
            summary: "Redo the last undone edit",
            description: "",
            fields: vec![doc_field(), opt("tab", s(), "Tab whose edit to redo.")],
            mutates: true,
            destructive: false,
            run: redo,
        },
        Op {
            group: "history",
            verb: "list",
            summary: "The edit history of the current branch, newest first",
            description: "Microversions with their description (\"Part Studio 1 :: Insert feature : Extrude 1\"), author and time (ms since 1970), plus versions and branches. The Versions and history panel's search ▾ filters them: `tab` (changes to that tab), `kinds` (changes to tabs of these kinds), `modified_by`, a `from` / `to` time range, and `search` (text in the description); `limit` counts the entries that pass.",
            fields: vec![
                doc_field(),
                opt("limit", json!({ "type": "integer", "minimum": 1 }), "At most this many entries (default 50)."),
                opt("search", s(), "Only entries whose description contains this (any case)."),
                opt("tab", s(), "Only changes to this tab (name or id)."),
                opt("kinds", json!({ "type": "array", "items": { "type": "string", "enum": crate::history_filter::KINDS } }), "Only changes to tabs of these kinds."),
                opt("modified_by", json!({ "type": "string", "enum": ["any", "only_me", "not_me"] }), "Modified by (default any)."),
                opt("from", json!({ "type": "integer" }), "Only changes at or after this time (ms since 1970)."),
                opt("to", json!({ "type": "integer" }), "Only changes at or before this time (ms since 1970)."),
            ],
            mutates: false,
            destructive: false,
            run: list,
        },
        Op {
            group: "history",
            verb: "create_version",
            summary: "Create a named version of the current state, or of a history entry (Create version here…)",
            description: "As the Create version dialog: `name` is required, at most 255 characters (as the dialog: its message says 256). `at` makes the version at a history entry (an `id` from history_list) instead of the workspace's latest state. `publish` ticks \"Publish FeatureScript\" (offered when the document has a Feature Studio, and for a history entry).",
            fields: vec![
                doc_field(),
                req("name", s(), "Version name (\"V1\")."),
                opt("description", s(), "Description."),
                opt("at", s(), "A history entry's microversion id (history_list): Create version here…"),
                opt("publish", json!({ "type": "boolean" }), "Publish FeatureScript: the version's Feature Studios become available to other documents."),
            ],
            mutates: true,
            destructive: false,
            run: create_version,
        },
        Op {
            group: "history",
            verb: "version_properties",
            summary: "A version's or workspace's Properties… (name and description)",
            description: "The Versions and history panel's row menu › Properties…: renames `version` or `branch` (a workspace) and sets its description. Not an undoable edit (as in the app).",
            fields: vec![doc_field(), opt("version", s(), "Version name or id; the document's Start by its name (\"Start\" until renamed)."), opt("branch", s(), "Branch (workspace) id, or its name when no other workspace has it."), opt("name", s(), "New name."), opt("description", s(), "New description (empty clears it).")],
            mutates: true,
            destructive: false,
            run: version_properties,
        },
        Op {
            group: "history",
            verb: "publish",
            summary: "A version's Publish FeatureScript…: publish its custom features and tables",
            description: "The version row menu › Publish FeatureScript…: allowed once every requirement is met (at least one custom feature or table, a PDF in the document, no FeatureScript errors or warnings, every custom feature described and used in a Part Studio, every Feature Studio committed); the error lists the unmet ones. Published versions are found by the documents page's advanced search (Published FeatureScript).",
            fields: vec![doc_field(), req("version", s(), "Version name or id; the document's Start by its name (\"Start\" until renamed).")],
            mutates: true,
            destructive: false,
            run: publish,
        },
        Op {
            group: "history",
            verb: "create_branch",
            summary: "Create a branch (workspace) from the current state, or from a version (Branch to create workspace…), and switch to it",
            description: "The Create workspace dialog (a version row's Branch to create workspace…): `name` (required, at most 256 characters: \"Name is required and cannot exceed 256 characters.\"), `description` (at most 10000 characters; the workspace's Properties… show it), and Open new workspace (`open`, default on: switch to it; off: stay where you are).",
            fields: vec![
                doc_field(),
                req("name", s(), "Branch name."),
                opt("version", s(), "The version (name or id) to branch from, as its row's Branch to create workspace…; default: the current state."),
                opt("description", s(), "Description."),
                opt("open", json!({ "type": "boolean" }), "Open new workspace (default true)."),
            ],
            mutates: true,
            destructive: false,
            run: create_branch,
        },
        Op {
            group: "history",
            verb: "switch_branch",
            summary: "Switch to another branch",
            description: "",
            fields: vec![doc_field(), req("branch", s(), "Branch name or id.")],
            mutates: true,
            destructive: false,
            run: switch_branch,
        },
        Op {
            group: "history",
            verb: "delete_branch",
            summary: "Delete a workspace (its row's Delete); deleting the current one lands viewing the version it was branched from",
            description: "The workspace row's Delete (live: \"This will delete workspace B2.\", for the current workspace \"…and navigate you to V1.\"). The default workspace can't be deleted. Its history stays in the graph; history_restore_branch brings it back (☰ › Restore deleted workspaces…). Returns the notice (\"Deleted workspace B2.\") and `viewing`: the version now viewed when the current workspace was deleted.",
            fields: vec![doc_field(), req("branch", s(), "Workspace name or id.")],
            mutates: true,
            destructive: true,
            run: delete_branch,
        },
        Op {
            group: "history",
            verb: "restore_branch",
            summary: "Restore a deleted workspace (☰ › Restore deleted workspaces…, or the delete notice's Restore)",
            description: "",
            fields: vec![doc_field(), req("branch", s(), "Deleted workspace name or id.")],
            mutates: true,
            destructive: false,
            run: restore_branch,
        },
        Op {
            group: "history",
            verb: "merge",
            summary: "Merge another workspace or a version into the current one (Merge into current workspace…)",
            description: "As the Merge dialog: the overall strategy (`strategy`) opens on what the dialog opens on (Merge changes when both workspaces changed something it can merge, Replace when only the source changed, else Keep); `tabs` sets a changed tab's own strategy. With Merge changes, a tab changed only in the source is replaced, one changed only in the current workspace kept, and a Part Studio or Assembly edited on both sides merges feature by feature. Returns the changed tabs with their strategies, the app's notice (\"Merged B1 into Main.\") and `revert_to`: its \"Revert to before this merge\" is history_restore to that microversion. `dropped` in the answer names what both sides had changed and only one side's change is kept of.",
            fields: vec![
                doc_field(),
                opt("branch", s(), "Workspace to merge from (name or id)."),
                opt("version", s(), "A version to merge from instead (name or id)."),
                opt("strategy", json!({ "type": "string", "enum": ["keep", "merge", "replace"] }), "Overall merge strategy: Keep <current workspace>, Merge changes, Replace with <source>."),
                opt("tabs", json!({ "type": "object", "additionalProperties": { "type": "string", "enum": ["keep", "merge", "replace"] } }), "Tab merge strategy per changed tab (by name): keep, merge (Part Studios and Assemblies edited on both sides) or replace."),
            ],
            mutates: true,
            destructive: false,
            run: merge,
        },
        Op {
            group: "history",
            verb: "restore",
            summary: "Restore the document to an earlier microversion or version",
            description: "Adds a new microversion with that state (history is kept), named `Restore 2m 55s back: \"<the restored point's change>\"`. The Restore dialog's Keep per tab: `keep` lists the tabs that stay as they are.",
            fields: vec![doc_field(), req("to", s(), "Microversion id or version name/id (from history_list)."), opt("keep", json!({ "type": "array", "items": { "type": "string" } }), "Tabs (names or ids) kept as they are (Tab restore strategy: Keep); the others are restored.")],
            mutates: true,
            destructive: false,
            run: restore,
        },
    ]
}

fn set_scope(od: &mut crate::OpenDoc, a: &Args) -> Result<(), OpError> {
    od.session.active_tab = match a.opt_str("tab")? {
        Some(t) => Some(doc::find_tab(od.doc(), t)?),
        None => None,
    };
    Ok(())
}

fn undo(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let od = ctx.doc(a.opt_str("doc")?)?;
    set_scope(od, a)?;
    let done = od.session.undo()?;
    let what = if done { od.session.last_undone() } else { None };
    Ok(json!({ "undone": done, "description": what, "can_undo": od.session.can_undo(), "can_redo": od.session.can_redo() }).into())
}

fn redo(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let od = ctx.doc(a.opt_str("doc")?)?;
    set_scope(od, a)?;
    let done = od.session.redo()?;
    let what = if done { od.session.last_redone() } else { None };
    Ok(json!({ "redone": done, "description": what, "can_undo": od.session.can_undo(), "can_redo": od.session.can_redo() }).into())
}

fn list(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let od = ctx.doc(a.opt_str("doc")?)?;
    use crate::history_filter::{HistoryFilter, KINDS, ModifiedBy, changed_tabs};
    let limit = a.opt_u64("limit")?.unwrap_or(50) as usize;
    let mut f = HistoryFilter::default();
    if let Some(t) = a.opt_str("tab")? {
        f.tab = Some(crate::doc::tab_of_kind(od.doc(), Some(t), "tab", |_| true).map_err(|e| e.with_param("tab"))?);
    }
    for (i, k) in a.opt_array("kinds")?.into_iter().flatten().enumerate() {
        f.kinds.push(KINDS.into_iter().find(|x| Some(*x) == k.as_str()).ok_or_else(|| OpError::param(&format!("kinds[{i}]"), &KINDS.join(", ")))?);
    }
    f.by = match a.opt_str("modified_by")? {
        None | Some("any") => ModifiedBy::Any,
        Some("only_me") => ModifiedBy::OnlyMe,
        Some("not_me") => ModifiedBy::NotMe,
        Some(_) => return Err(OpError::param("modified_by", "any, only_me or not_me")),
    };
    let time = |k: &str| a.get(k).map(|v| v.as_i64().ok_or_else(|| OpError::param(k, "ms since 1970 (an entry's `time`)"))).transpose();
    (f.from, f.to) = (time("from")?, time("to")?);
    let q = a.opt_str("search")?.unwrap_or("").trim().to_lowercase();
    let store = &od.session.store;
    let hist = store.history(od.session.branch).map_err(|e| OpError::new("io", e.to_string()))?;
    let doc = &od.session.doc;
    let entries: Vec<_> = hist.iter().filter(|m| (q.is_empty() || m.description.to_lowercase().contains(&q)) && f.matches(m, doc, || changed_tabs(store, m))).take(limit).map(|m| json!({ "id": m.id.to_string(), "description": m.description, "author": m.author, "time": format!("{:?}", m.created) })).collect();
    let versions: Vec<_> = store.list_versions().map_err(|e| OpError::new("io", e.to_string()))?.into_iter().map(|v| json!({ "id": v.id.to_string(), "name": v.name, "description": v.description, "microversion": v.microversion.to_string() })).collect();
    let branches: Vec<_> = store.list_branches().map_err(|e| OpError::new("io", e.to_string()))?.into_iter().map(|b| json!({ "id": b.id.to_string(), "name": b.name, "current": b.id == od.session.branch })).collect();
    Ok(json!({ "history": entries, "versions": versions, "branches": branches }).into())
}

fn create_version(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let od = ctx.doc(a.opt_str("doc")?)?;
    let name = a.str("name")?.trim();
    // Live docver-1121: 256 characters are refused too, whatever the words say.
    if name.is_empty() || name.chars().count() > 255 {
        return Err(OpError::param("name", "Name is required and cannot exceed 256 characters."));
    }
    let at = match a.opt_str("at")? {
        Some(key) => {
            let mv: noshape_store::MicroversionId = key.parse().map_err(|_| OpError::param("at", &format!("\"{key}\" isn't a history entry's id (history_list)")))?;
            od.session.store.microversion(mv).map_err(|_| OpError::not_found(format!("no history entry `{key}` in this document")).with_param("at"))?;
            Some(mv)
        }
        None => None,
    };
    let publish = a.bool_or("publish", false)?;
    let has_fs = od.session.doc.tabs.iter().any(|t| matches!(t.content, noshape_model::document::TabContent::FeatureStudio(_)));
    if publish && at.is_none() && !has_fs {
        return Err(OpError::param("publish", "Publish FeatureScript is offered only when the document has a Feature Studio"));
    }
    let description = a.opt_str("description")?.unwrap_or("");
    let v = match at {
        Some(mv) => od.session.store.create_version(mv, name, description).map_err(io)?,
        None => od.session.create_version(name, description)?,
    };
    if publish {
        od.session.store.set_meta(&format!("{}{v}", crate::versions::PUBLISHED_FS_KEY), Some(b"1")).map_err(io)?;
    }
    Ok(json!({ "version": v.to_string(), "name": name, "published": publish }).into())
}

pub(super) fn branch_id(od: &crate::OpenDoc, key: &str) -> Result<noshape_store::BranchId, OpError> {
    let list = od.session.store.list_branches().map_err(|e| OpError::new("io", e.to_string()))?;
    pick_branch(&list, key, ("branch", "branches")).map(|b| b.id)
}

/// The workspace of `list` whose id is `key`, or whose name is when no other shares it: workspaces may share a name,
/// as in Onshape (lead 11-18). `what` names one in the error, `all` the list ("branch", "branches").
fn pick_branch<'a>(list: &'a [noshape_store::BranchInfo], key: &str, (what, all): (&str, &str)) -> Result<&'a noshape_store::BranchInfo, OpError> {
    if let Some(b) = list.iter().find(|b| b.id.to_string() == key) {
        return Ok(b);
    }
    let named: Vec<_> = list.iter().filter(|b| b.name == key).collect();
    match named[..] {
        [b] => Ok(b),
        [] => Err(OpError::not_found(format!("no {what} `{key}`; {all}: {}", list.iter().map(|b| b.name.clone()).collect::<Vec<_>>().join(", "))).with_param("branch")),
        _ => Err(OpError::invalid(format!("{} workspaces are named `{key}`: give one's id ({})", named.len(), named.iter().map(|b| b.id.to_string()).collect::<Vec<_>>().join(", "))).with_param("branch")),
    }
}

fn create_branch(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let od = ctx.doc(a.opt_str("doc")?)?;
    let from = match a.opt_str("version")? {
        Some(v) => version_info(od, v)?.microversion,
        None => od.session.head()?,
    };
    let name = a.str("name")?.trim();
    if name.is_empty() || name.chars().count() > 256 {
        return Err(OpError::param("name", "Name is required and cannot exceed 256 characters."));
    }
    let desc = a.opt_str("description")?.unwrap_or("");
    if desc.chars().count() > 10000 {
        return Err(OpError::param("description", "Maximum of 10000 characters"));
    }
    let open = a.bool_or("open", true)?;
    let b = if open { od.session.branch_from(from, name)? } else { od.session.store.create_branch(from, name).map_err(|e| OpError::new("io", format!("{e:#}")))? };
    if !desc.is_empty() {
        od.session.store.set_meta(&format!("{}{b}", crate::versions::WORKSPACE_DESCRIPTION_KEY), Some(desc.as_bytes())).map_err(|e| OpError::new("io", format!("{e:#}")))?;
    }
    Ok(json!({ "branch": b.to_string(), "name": name, "description": desc, "current": od.session.branch == b }).into())
}

fn switch_branch(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let od = ctx.doc(a.opt_str("doc")?)?;
    let b = branch_id(od, a.str("branch")?)?;
    od.session.switch_branch(b)?;
    Ok(json!({ "branch": b.to_string() }).into())
}

fn delete_branch(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let od = ctx.doc(a.opt_str("doc")?)?;
    let b = branch_id(od, a.str("branch")?)?;
    let info = od.session.store.branch(b).map_err(|e| OpError::new("io", e.to_string()))?;
    if info.is_default {
        return Err(OpError::invalid("the default workspace can't be deleted").with_param("branch"));
    }
    let viewing = od.session.delete_branch(b)?;
    Ok(json!({ "deleted": info.name, "message": format!("Deleted workspace {}.", info.name), "viewing": viewing }).into())
}

fn restore_branch(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let od = ctx.doc(a.opt_str("doc")?)?;
    let key = a.str("branch")?;
    let deleted: Vec<noshape_store::BranchInfo> = od.session.store.graph().map_err(|e| OpError::new("io", e.to_string()))?.branches.into_iter().filter(|b| b.deleted).collect();
    let b = pick_branch(&deleted, key, ("deleted workspace", "deleted"))?;
    od.session.store.restore_branch(b.id).map_err(|e| OpError::invalid(e.to_string()).with_param("branch"))?;
    Ok(json!({ "restored": b.name, "branch": b.id.to_string() }).into())
}

fn merge(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    use crate::merge_plan::{Change, Strategy};
    let od = ctx.doc(a.opt_str("doc")?)?;
    let (from, from_branch, source) = match (a.opt_str("branch")?, a.opt_str("version")?) {
        (Some(key), None) => {
            let b = branch_id(od, key)?;
            (od.session.store.head(b).map_err(io)?, Some(b), od.session.store.branch(b).map_err(io)?.name)
        }
        (None, Some(key)) => {
            let v = version_info(od, key)?;
            (v.microversion, None, v.name)
        }
        (Some(_), Some(_)) => return Err(OpError::param("version", "give a workspace (`branch`) or a version to merge from, not both")),
        (None, None) => return Err(OpError::param("branch", "required: the workspace to merge from (or `version`)")),
    };
    let tabs = crate::merge_plan::merge_tabs(&od.session, from, false).map_err(|e| OpError::invalid(format!("{e:#}")).with_param(if from_branch.is_some() { "branch" } else { "version" }))?;
    if od.session.is_protected() && tabs.changed.iter().any(|t| t.ours != Change::None) {
        return Err(OpError::invalid(crate::merge_plan::PROTECTED_NOTICE).with_param("branch"));
    }
    let parse = |v: &str, param: &str| match v {
        "keep" => Ok(Strategy::Keep),
        "merge" => Ok(Strategy::Merge),
        "replace" => Ok(Strategy::Replace),
        other => Err(OpError::param(param, &format!("\"{other}\": keep, merge or replace"))),
    };
    let (opening, merge_offered) = tabs.opening();
    let overall = match a.opt_str("strategy")? {
        Some(v) => parse(v, "strategy")?,
        None => opening,
    };
    if overall == Strategy::Merge && !merge_offered {
        return Err(OpError::param("strategy", "Merge changes is offered only when both workspaces changed a Part Studio or Assembly: keep or replace"));
    }
    let mut chosen: Vec<Strategy> = tabs.changed.iter().map(|t| t.default_for(overall)).collect();
    for (name, v) in a.object("tabs")?.into_iter().flatten() {
        let Some(i) = tabs.changed.iter().position(|t| t.tab.name == *name) else {
            let names: Vec<&str> = tabs.changed.iter().map(|t| t.tab.name.as_str()).collect();
            return Err(OpError::param("tabs", &format!("\"{name}\" has no changes to merge; changed tabs: {}", names.join(", "))));
        };
        let st = parse(v.as_str().unwrap_or_default(), "tabs")?;
        if !tabs.changed[i].options().contains(&st) {
            return Err(OpError::param("tabs", &format!("\"{name}\": Merge changes is offered only for a Part Studio or Assembly edited in both workspaces: keep or replace")));
        }
        chosen[i] = st;
    }
    let picks: std::collections::HashMap<&str, noshape_store::MergePick> = tabs.changed.iter().zip(&chosen).map(|(t, s)| (t.blob.as_str(), s.pick())).collect();
    let before = od.session.head()?;
    let out = od.session.merge_picked(from, &source, from_branch, |n| picks.get(n).copied().unwrap_or(noshape_store::MergePick::Auto))?;
    let target = od.session.store.branch(od.session.branch).map(|x| x.name).unwrap_or_default();
    let message = (!out.up_to_date).then(|| crate::merge_plan::merged_notice(&source, &target, &out.dropped));
    let word = |s: &Strategy| match s {
        Strategy::Keep => "keep",
        Strategy::Merge => "merge",
        Strategy::Replace => "replace",
    };
    let changed: Vec<serde_json::Value> = tabs.changed.iter().zip(&chosen).map(|(t, s)| json!({ "tab": t.tab.name, "current": t.ours.label(), "source": t.theirs.label(), "strategy": word(s) })).collect();
    Ok(json!({ "microversion": out.microversion.to_string(), "conflicts": out.conflicts, "dropped": out.dropped, "up_to_date": out.up_to_date, "strategy": word(&overall), "tabs": changed, "message": message, "revert_to": (!out.up_to_date).then(|| before.to_string()) }).into())
}

fn restore(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let od = ctx.doc(a.opt_str("doc")?)?;
    let key = a.str("to")?;
    let versions = od.session.store.list_versions().map_err(|e| OpError::new("io", e.to_string()))?;
    let mv = match versions.iter().find(|v| v.name == key || v.id.to_string() == key) {
        Some(v) => v.microversion,
        None => key.parse().map_err(|_| OpError::param("to", "not a microversion or version"))?,
    };
    let mut keep = Vec::new();
    for v in a.opt_array("keep")?.into_iter().flatten() {
        let key = v.as_str().ok_or_else(|| OpError::param("keep", "each entry is a tab name or id"))?;
        keep.push(noshape_model::document::Document::blob_name(doc::find_tab(&od.session.doc, key).map_err(|_| OpError::param("keep", &format!("no tab \"{key}\"")))?));
    }
    od.session.restore_picked(mv, |blob| keep.iter().any(|k| k == blob))?;
    Ok(json!({ "restored_to": mv.to_string() }).into())
}

fn io(e: impl std::fmt::Display) -> OpError {
    OpError::new("io", e.to_string())
}

fn version_info(od: &crate::OpenDoc, key: &str) -> Result<noshape_store::VersionInfo, OpError> {
    let list = od.session.store.list_versions().map_err(|e| OpError::new("io", e.to_string()))?;
    list.iter().find(|v| v.id.to_string() == key || v.name == key).cloned().ok_or_else(|| OpError::not_found(if list.is_empty() { "the document has no versions (history_create_version)".into() } else { format!("no version `{key}`; versions: {}", list.iter().map(|v| v.name.clone()).collect::<Vec<_>>().join(", ")) }).with_param("version"))
}

/// `key` names the document's Start (no version has that name or id): its current name, or "Start".
fn is_start(od: &crate::OpenDoc, key: &str) -> bool {
    let named = od.session.store.list_versions().is_ok_and(|l| l.iter().any(|v| v.id.to_string() == key || v.name == key));
    !named && (key == od.session.store.start_name() || key == "Start")
}

fn version_properties(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let od = ctx.doc(a.opt_str("doc")?)?;
    let (name, desc) = (a.opt_str("name")?.map(str::trim), a.opt_str("description")?);
    if name.is_some_and(str::is_empty) {
        return Err(OpError::param("name", "must not be empty"));
    }
    match (a.opt_str("version")?, a.opt_str("branch")?) {
        (Some(v), None) if is_start(od, v) => {
            let (old_n, old_d) = od.session.store.start_version().map_err(io)?;
            let (n, d) = (name.unwrap_or(&old_n).to_string(), desc.unwrap_or(&old_d).to_string());
            od.session.store.update_start_version(&n, &d).map_err(io)?;
            Ok(json!({ "version": "start", "name": n, "description": d }).into())
        }
        (Some(v), None) => {
            let info = version_info(od, v)?;
            let (n, d) = (name.unwrap_or(&info.name).to_string(), desc.unwrap_or(&info.description).to_string());
            od.session.store.update_version(info.id, &n, &d).map_err(io)?;
            Ok(json!({ "version": info.id.to_string(), "name": n, "description": d }).into())
        }
        (None, Some(b)) => {
            let id = branch_id(od, b)?;
            let key = format!("{}{id}", crate::versions::WORKSPACE_DESCRIPTION_KEY);
            if let Some(n) = name {
                od.session.store.rename_branch(id, n).map_err(io)?;
            }
            if let Some(d) = desc {
                od.session.store.set_meta(&key, (!d.is_empty()).then_some(d.as_bytes())).map_err(io)?;
            }
            let d = od.session.store.get_meta(&key).ok().flatten().map(|d| String::from_utf8_lossy(&d).into_owned()).unwrap_or_default();
            let n = od.session.store.list_branches().map_err(io)?.into_iter().find(|x| x.id == id).map(|x| x.name).unwrap_or_default();
            Ok(json!({ "branch": id.to_string(), "name": n, "description": d }).into())
        }
        _ => Err(OpError::invalid("give `version` or `branch`").with_param("version")),
    }
}

fn publish(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let od = ctx.doc(a.opt_str("doc")?)?;
    let key = a.str("version")?;
    let id = if is_start(od, key) { None } else { Some(version_info(od, key)?.id) };
    let (meta_key, name, mv) = crate::versions::publish_target(&od.session.store, id).ok_or_else(|| OpError::not_found(format!("no version `{key}`")).with_param("version"))?;
    let at = noshape_model::document::Document::from_blobs(&od.session.store.read_all(mv).map_err(io)?).map_err(io)?;
    let checks = crate::versions::publish_checklist(&at);
    let unmet: Vec<&str> = checks.iter().filter(|c| !c.1).map(|c| c.0).collect();
    if !unmet.is_empty() {
        return Err(OpError::invalid(format!("Requirements to publish not met: {}", unmet.join("; "))).with_param("version"));
    }
    od.session.store.set_meta(&meta_key, Some(b"1")).map_err(io)?;
    Ok(json!({ "version": id.map_or("start".to_string(), |i| i.to_string()), "name": name, "published": true }).into())
}
