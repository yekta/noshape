//! Named positions and exploded views.

use super::{assembly, asm_field, commit, find_instance, find_mate, parse_connector, resolve_entity, solve, target};
use crate::error::OpError;
use crate::ops::query::len_scale;
use crate::ops::{doc_field, s, strings};
use crate::registry::{Args, Op, OpOutput, opt, req};
use crate::{Ctx, OpenDoc, assembly as sa};
use glam::DVec3;
use noshape_model::assembly::eval::{AssemblyResult, SolveOptions};
use noshape_model::assembly::{Assembly, ExplodeStep, ExplodedView, InstanceId, InstanceSource, MateConnectorRef, MateId, NamedPosition};
use noshape_model::document::{TabContent, TabId};
use noshape_model::drawing::{AssemblyViewList, ListChange};
use noshape_units::{Dim, EmptyScope, UnitPrefs};
use serde_json::{Value, json};

const POSITION_ACTIONS: [&str; 10] = ["add", "update", "apply", "duplicate", "delete", "rename", "move_up", "move_down", "set_value", "set_sub"];
const DOFS: [&str; 4] = ["rz", "tx", "ty", "tz"];

pub fn ops() -> Vec<Op> {
    vec![
        Op {
            group: "assembly",
            verb: "named_position",
            summary: "Named positions: add, update, apply, duplicate, rename, reorder, delete, set a driving value",
            description: "The Named positions panel. `add` stores the current state (\"Named position 1\"...); `update` stores the current state in an existing position; `apply` moves the assembly to a position (its driving mates' values are imposed, the other mates stay); `set_value` sets a driving mate's value in a position (see assembly_named_position_drivers). Each action is one edit with the panel's text (\"Insert : Named position 1\", \"Apply named position : Open\"...).",
            fields: vec![
                doc_field(),
                asm_field(),
                req("action", json!({ "type": "string", "enum": POSITION_ACTIONS }), "What to do."),
                opt("position", s(), "The position: its name or 1-based row (all actions but add)."),
                opt("name", s(), "add: the new position's name; rename: the new name."),
                opt("mate", s(), "set_value: the driving mate (id or name)."),
                opt("dof", json!({ "type": "string", "enum": DOFS }), "set_value: the mate's value: rz = rotation about Z, tx / ty / tz = translation."),
                opt("value", json!({ "type": ["string", "number"] }), "set_value: the value (angle or length expression)."),
                opt("instance", s(), "set_sub: a subassembly column (see assembly_add_to_named_positions): instance id or name."),
                opt("sub_position", s(), "set_sub: one of that subassembly's own named positions."),
            ],
            mutates: true,
            destructive: false,
            run: named_position,
        },
        Op {
            group: "assembly",
            verb: "add_to_named_positions",
            summary: "Add a subassembly to named positions (instance menu)",
            description: "The subassembly instance menu's \"Add to named positions…\": the subassembly becomes a column of the Named positions table, where each position picks one of the subassembly's own named positions (assembly_named_position set_sub; applying the position locks the subassembly to it). With no named position yet, \"Named position 1\" is made from the current state. Returns the toast.",
            fields: vec![doc_field(), asm_field(), req("instance", s(), "The subassembly instance: id or name.")],
            mutates: true,
            destructive: false,
            run: add_to_named_positions,
        },
        Op {
            group: "assembly",
            verb: "named_position_drivers",
            summary: "Choose the mates (and their degrees of freedom) that drive named positions",
            description: "The Driving mate selector: each driver is a mate and one of its free values (revolute: rz; slider: tz; cylindrical: tz, rz; pin slot: tx, rz; planar: tx, ty, rz; parallel: tx, ty, tz, rz). Replaces the list. One edit (\"Driving mate selector\").",
            fields: vec![doc_field(), asm_field(), req("drivers", json!({ "type": "array", "items": { "type": "object" } }), "[{\"mate\": id or name, \"dof\": \"rz\" | \"tx\" | \"ty\" | \"tz\"}]")],
            mutates: true,
            destructive: false,
            run: drivers,
        },
        Op {
            group: "assembly",
            verb: "exploded_view",
            summary: "Exploded views: add, rename, duplicate or delete a view or a step, reorder steps",
            description: "The Exploded views panel: `add` creates \"Explode N\" (renamed to `name` if given); `rename` renames a view (or its `step`); `duplicate` copies a view after it (\"<view> Copy 1\", the row menu's Duplicate); `delete` deletes a view (or its `step`); `move` drags `step` to row `to` in the explode mode's step list (\"Reorder : Explode steps\"); `lines` (with `on`) is the view's Show all explode lines / Hide all explode lines (every step's lines; one edit with that name); `reset` is Reset starting position: the view starts from where the parts stood when it was added, after it from where they are now. Add steps with assembly_explode_step.",
            fields: vec![
                doc_field(),
                asm_field(),
                req("action", json!({ "type": "string", "enum": ["add", "rename", "duplicate", "delete", "move", "lines", "reset"] }), "What to do."),
                opt("on", json!({ "type": "boolean" }), "lines: show (true) or hide (false) all explode lines."),
                opt("view", s(), "The view: its name or 1-based row."),
                opt("step", json!({ "type": "integer", "minimum": 1 }), "A step of the view (1-based)."),
                opt("name", s(), "add / rename: the name."),
                opt("to", json!({ "type": "integer", "minimum": 1 }), "move: the step's new row (1-based)."),
            ],
            mutates: true,
            destructive: true,
            run: exploded_view,
        },
        Op {
            group: "assembly",
            verb: "explode_step",
            summary: "Add or edit an explode step: move or rotate instances",
            description: "An explode step of a view: translate the instances `distance` along `direction`, or rotate them by `angle` about `direction` (through `pivot`, the picked connector's origin, or the instances' center). `direction` is a world vector [x, y, z] or a mate connector (its Z axis). One edit (\"Edit : Explode step\").",
            fields: vec![
                doc_field(),
                asm_field(),
                req("view", s(), "The view: its name or 1-based row."),
                req("instances", strings(), "Instance ids or names."),
                req("direction", json!({ "type": ["array", "object"] }), "Direction / rotation axis: [x, y, z] or a mate connector (see assembly_mate)."),
                opt("flip", json!({ "type": "boolean", "default": false }), "The other way along the direction (or about the axis): the dialog's icon right of Direction."),
                opt("distance", json!({ "type": ["string", "number"] }), "Translate by this distance."),
                opt("angle", json!({ "type": ["string", "number"] }), "Rotate by this angle instead."),
                opt("pivot", json!({ "type": "array", "items": { "type": "number" } }), "Rotation pivot [x, y, z] in document units."),
                opt("lines", json!({ "type": "boolean", "default": true }), "Show explode lines."),
                opt("line_entities", json!({ "type": "array", "items": { "type": "object" } }), "The dialog's \"Edges, vertices, or faces\" the explode lines start from: [{\"instance\", \"entity\"}] (default the instances' centers; on edit, kept unless given)."),
                opt("step", json!({ "type": "integer", "minimum": 1 }), "Edit this step (1-based) instead of adding one."),
            ],
            mutates: true,
            destructive: false,
            run: explode_step,
        },
        Op {
            group: "assembly",
            verb: "animate",
            summary: "Animate a mate: the assembly at a step of the Animate dialog's run (not saved)",
            description: "The mate context menu's Animate… dialog: the mate's degree of freedom `dof` runs from `start` to `end` in `steps` steps (defaults as the dialog fills them: the mate's limits, else 0 → 360 deg or 0 → 25 mm; 300 steps). Returns the chooser's degrees of freedom, the run's values and the instances' placements at step `frame` (value = start + (end − start)·frame/steps; Single playback stops on the last step, Loop and Reciprocate repeat these). Like the dialog, nothing is saved: the assembly goes back to its positions when the dialog closes.",
            fields: vec![
                doc_field(),
                asm_field(),
                opt("mate", s(), "The mate (id or name); default the first unsuppressed mate with degrees of freedom."),
                opt("dof", json!({ "type": "string", "enum": DOFS }), "The degree of freedom (\"Select degree of freedom\"): rz = rotation about Z, tx / ty / tz = translation; needed when the mate has several."),
                opt("start", json!({ "type": ["string", "number"] }), "Start value (angle or length expression)."),
                opt("end", json!({ "type": ["string", "number"] }), "End value."),
                opt("steps", json!({ "type": "integer", "minimum": 2, "default": 300 }), "Steps."),
                opt("frame", json!({ "type": "integer", "minimum": 0 }), "The step to show (0 = start; default the last step, the end)."),
            ],
            mutates: false,
            destructive: false,
            run: animate,
        },
        Op {
            group: "assembly",
            verb: "display_state",
            summary: "Display states: add, apply, update, rename, remove",
            description: "The Display states panel: `add` saves which instances and mates are hidden now as a new state `name` (\"Add display state : Front\"); `apply` shows and hides them as the state says (instances added since keep theirs); `update` saves the current visibility into the state; `rename` to `name`; `remove`. One edit each with the panel's text.",
            fields: vec![
                doc_field(),
                asm_field(),
                req("action", json!({ "type": "string", "enum": ["add", "apply", "update", "rename", "remove"] }), "What to do."),
                opt("state", s(), "The display state: its name or 1-based row (all actions but add)."),
                opt("name", s(), "add: the new state's name; rename: the new name."),
            ],
            mutates: true,
            destructive: false,
            run: display_state,
        },
    ]
}

/// The named positions and exploded views, for assembly_list.
pub(super) fn json(a: &Assembly) -> (Value, Value) {
    let positions: Vec<Value> = a.named_positions.iter().map(|p| json!(p.name)).collect();
    // `steps`: the count; `step_instances`: each step's instances, in order.
    let views: Vec<Value> = a
        .exploded_views
        .iter()
        .map(|v| json!({ "name": v.name, "steps": v.steps.len(), "step_instances": v.steps.iter().map(|s| s.instances.iter().map(|i| format!("inst:{}", i.0)).collect::<Vec<_>>()).collect::<Vec<_>>(), "step_line_entities": v.steps.iter().map(|s| s.line_refs.len()).collect::<Vec<_>>() }))
        .collect();
    (json!(positions), json!(views))
}

fn row(names: Vec<&str>, key: &str, field: &str) -> Result<usize, OpError> {
    let k = key.trim();
    names
        .iter()
        .position(|n| *n == k)
        .or_else(|| names.iter().position(|n| n.eq_ignore_ascii_case(k)))
        .or_else(|| k.parse::<usize>().ok().filter(|i| (1..=names.len()).contains(i)).map(|i| i - 1))
        .ok_or_else(|| OpError::not_found(format!("no `{key}`; have: {}", names.join(", "))).with_param(field))
}

pub(super) fn quantity(v: &Value, dim: Dim, units: &UnitPrefs, field: &str) -> Result<f64, OpError> {
    let text = match v {
        Value::String(t) => t.clone(),
        Value::Number(n) => n.to_string(),
        _ => return Err(OpError::param(field, "an expression or a number")),
    };
    noshape_units::evaluate_as(&text, dim, units, &EmptyScope).map(|q| q.value).map_err(|e| OpError::param(field, &e.to_string()))
}

/// Commit with `solved` in place of the current solution (the app's
/// apply_solved followed by an edit).
/// An edit that changes the order of the exploded views or named positions: one undo step that also keeps the
/// document's drawing views of this assembly on the same one (they refer to them by position).
fn commit_view_list(od: &mut OpenDoc, tab: TabId, desc: &str, result: &AssemblyResult, list: AssemblyViewList, change: ListChange, f: impl FnOnce(&mut Assembly)) -> Result<(), OpError> {
    // Labelled as the tab's own edits ("Assembly 1 :: Move down").
    let label = format!("{} :: {desc}", od.doc().tab(tab).map(|t| t.name.as_str()).unwrap_or_default());
    od.session.edit_document(&label, |d| {
        if let Some(TabContent::Assembly(a)) = d.tab_mut(tab).map(|t| &mut t.content) {
            sa::fold_solved(a, result);
            f(a);
        }
        d.remap_assembly_views(tab, list, change);
    })?;
    Ok(())
}

pub(super) fn commit_solved(od: &mut OpenDoc, tab: TabId, desc: &str, mut result: AssemblyResult, solved: noshape_model::assembly::eval::Solved, f: impl FnOnce(&mut Assembly)) -> Result<(), OpError> {
    result.solved = solved;
    commit(od, tab, desc, &result, f)
}

fn animate(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let (od, tab) = target(ctx, a)?;
    let units = od.doc().settings.units;
    let asm = assembly(od, tab)?.clone();
    let mate = match a.opt_str("mate")? {
        Some(k) => asm.mate(find_mate(&asm, k).map_err(|e| e.with_param("mate"))?),
        None => asm.mates.iter().find(|m| !m.suppressed && !sa::anim_dofs(m.mate_type).is_empty()),
    }
    .cloned()
    .ok_or_else(|| OpError::invalid("Select a mate with degrees of freedom to animate.").with_param("mate"))?;
    let dofs = sa::anim_dofs(mate.mate_type);
    let names = || dofs.iter().map(|d| DOFS[*d]).collect::<Vec<_>>().join(", ");
    if dofs.is_empty() {
        return Err(OpError::invalid(format!("{} has no degrees of freedom to animate", mate.name)).with_param("mate"));
    }
    let dof = match a.opt_str("dof")? {
        Some(d) => DOFS.iter().position(|x| *x == d).filter(|ix| dofs.contains(ix)).ok_or_else(|| OpError::param("dof", &format!("{} moves along: {}", mate.name, names())))?,
        None if dofs.len() == 1 => dofs[0],
        None => return Err(OpError::param("dof", &format!("Select degree of freedom: {}", names()))),
    };
    let (start_text, end_text) = sa::anim_defaults(&mate, dof, &units);
    let dim = if dof == 0 { Dim::ANGLE } else { Dim::LENGTH };
    // The dialog runs up to 100 revolutions.
    let lim = |v: f64| if dof == 0 { v.clamp(-100.0 * std::f64::consts::TAU, 100.0 * std::f64::consts::TAU) } else { v };
    let value = |field: &str, default: String| -> Result<(String, f64), OpError> {
        let v = a.get(field).cloned().unwrap_or(Value::String(default));
        let q = quantity(&v, dim, &units, field)?;
        Ok((v.as_str().map_or_else(|| v.to_string(), str::to_string), lim(q)))
    };
    let (start_text, start) = value("start", start_text)?;
    let (end_text, end) = value("end", end_text)?;
    let steps = a.get("steps").map(|v| v.as_u64().filter(|n| *n >= 2).ok_or_else(|| OpError::param("steps", "a whole number, 2 or more"))).transpose()?.unwrap_or(300);
    let frame = a.get("frame").map(|v| v.as_u64().filter(|n| *n <= steps).ok_or_else(|| OpError::param("frame", &format!("0 to {steps}")))).transpose()?.unwrap_or(steps);
    let v = start + (end - start) * frame as f64 / steps as f64;
    let result = solve(od, tab, &SolveOptions::default())?;
    let at: std::collections::HashMap<_, _> = result.solved.placements.iter().cloned().collect();
    let solved = result.prepared.solve(&SolveOptions { hold_values: vec![(mate.id, dof, v)], start: Some(at), nested_start: Some(result.solved.nested.clone()), ..Default::default() });
    let k = len_scale(&units);
    let shown = |x: f64| if dof == 0 { x.to_degrees() } else { x * k };
    let instances: Vec<Value> = asm
        .instances
        .iter()
        .map(|i| {
            let p = solved.placement(i.id).unwrap_or(i.placement);
            let t = DVec3::from(p.translation) * k;
            json!({ "id": format!("inst:{}", i.id.0), "name": i.name, "translation": [t.x, t.y, t.z], "rotation": p.rotation })
        })
        .collect();
    Ok(json!({
        "mate": format!("mate:{}", mate.id.0),
        "mate_name": mate.name,
        "dofs": dofs.iter().map(|d| DOFS[*d]).collect::<Vec<_>>(),
        "dof": DOFS[dof],
        "start": start_text,
        "end": end_text,
        "steps": steps,
        "frame": frame,
        "value": shown(v),
        "value_unit": if dof == 0 { "deg".to_string() } else { units.length.symbol().to_string() },
        "converged": solved.converged,
        "instances": instances,
    })
    .into())
}

fn named_position(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let (od, tab) = target(ctx, a)?;
    let units = od.doc().settings.units;
    let asm = assembly(od, tab)?.clone();
    let action = a.str("action")?;
    let result = solve(od, tab, &SolveOptions::default())?;
    let mut warning = None;
    let pos = || -> Result<usize, OpError> { row(asm.named_positions.iter().map(|p| p.name.as_str()).collect(), a.opt_str("position")?.ok_or_else(|| OpError::param("position", "required"))?, "position") };
    let name_of = |i: usize| asm.named_positions[i].name.clone();
    match action {
        "add" => {
            let name = a.opt_str("name")?.map(|n| n.trim().to_string()).filter(|n| !n.is_empty()).unwrap_or_else(|| sa::next_named_position_name(&asm));
            let np = sa::capture_named_position(&asm, &result, name.clone());
            commit(od, tab, &format!("Insert : {name}"), &result, |a| a.insert_named_position(usize::MAX, np))?;
        }
        "update" => {
            let i = pos()?;
            let np = sa::capture_named_position(&asm, &result, name_of(i));
            commit(od, tab, &format!("Update named position : {}", name_of(i)), &result, |a| {
                if let Some(p) = a.named_positions.get_mut(i) {
                    p.placements = np.placements;
                    p.mate_values = np.mate_values;
                }
            })?;
        }
        "apply" => {
            let i = pos()?;
            let solved = sa::apply_named_position(&asm, &result, &asm.named_positions[i]);
            warning = sa::named_position_warning(&asm, &result, &asm.named_positions[i], &solved);
            commit_solved(od, tab, &format!("Apply named position : {}", name_of(i)), result, solved, |a| sa::lock_subs_to(a, i))?;
        }
        "set_sub" => {
            let i = pos()?;
            let inst = find_instance(&asm, a.opt_str("instance")?.ok_or_else(|| OpError::param("instance", "required"))?, "instance")?;
            if !asm.position_subs.contains(&inst) {
                return Err(OpError::param("instance", "not a column of the named positions (assembly_add_to_named_positions first)"));
            }
            let name = a.opt_str("sub_position")?.ok_or_else(|| OpError::param("sub_position", "required"))?.to_string();
            let theirs = positions_of(od, &asm, &result, inst);
            let Some(key) = theirs.iter().find(|p| p.name == name).map(|p| p.key().to_string()) else {
                let names = theirs.iter().map(|p| p.name.as_str()).collect::<Vec<_>>();
                return Err(OpError::param("sub_position", &format!("not a named position of the subassembly ({})", if names.is_empty() { "it has none".to_string() } else { names.join(", ") })));
            };
            commit(od, tab, "Named position value", &result, |a| sa::set_sub_position(a, i, inst, key))?;
        }
        "duplicate" => {
            let i = pos()?;
            let mut np = asm.named_positions[i].clone();
            np.name = sa::duplicate_position_name(&asm, &np.name);
            commit_view_list(od, tab, &format!("Duplicate named position : {}", np.name), &result, AssemblyViewList::NamedPositions, ListChange::Inserted(i + 1), |a| a.insert_named_position(i + 1, np))?;
        }
        "delete" => {
            let i = pos()?;
            commit_view_list(od, tab, &format!("Delete named position : {}", name_of(i)), &result, AssemblyViewList::NamedPositions, ListChange::Removed(i), |a| {
                if i < a.named_positions.len() {
                    a.named_positions.remove(i);
                }
            })?;
        }
        "rename" => {
            let i = pos()?;
            let name = a.opt_str("name")?.map(|n| n.trim().to_string()).filter(|n| !n.is_empty()).ok_or_else(|| OpError::param("name", "the new name"))?;
            commit(od, tab, &format!("Rename named position : {name}"), &result, |a| {
                if let Some(p) = a.named_positions.get_mut(i) {
                    p.rename(name.clone());
                }
            })?;
        }
        "move_up" | "move_down" => {
            let i = pos()?;
            let down = action == "move_down";
            let j = if down { i + 1 } else { i.wrapping_sub(1) };
            if j >= asm.named_positions.len() {
                return Err(OpError::param("position", if down { "already the last" } else { "already the first" }));
            }
            commit_view_list(od, tab, if down { "Move down" } else { "Move up" }, &result, AssemblyViewList::NamedPositions, ListChange::Swapped(i, j), |a| a.named_positions.swap(i, j))?;
        }
        "set_value" => {
            let i = pos()?;
            let mate = find_mate(&asm, a.opt_str("mate")?.ok_or_else(|| OpError::param("mate", "required"))?).map_err(|e| e.with_param("mate"))?;
            let ix = DOFS.iter().position(|d| Some(*d) == a.opt_str("dof").ok().flatten()).ok_or_else(|| OpError::param("dof", "rz, tx, ty or tz"))?;
            let q = quantity(a.get("value").ok_or_else(|| OpError::param("value", "required"))?, if ix == 0 { Dim::ANGLE } else { Dim::LENGTH }, &units, "value")?;
            let current = result.solved.mate_values.get(&mate).copied().unwrap_or_default();
            commit(od, tab, "Named position value", &result, |a| sa::set_position_value(a, i, mate, ix, q, current))?;
        }
        _ => return Err(OpError::param("action", &POSITION_ACTIONS.join(", "))),
    }
    let now = assembly(od, tab)?;
    let mut out = json!({ "named_positions": now.named_positions.iter().map(|p| json!({ "name": p.name, "mate_values": p.mate_values.iter().map(|(m, v)| json!({ "mate": format!("mate:{}", m.0), "rz_deg": v[0].to_degrees(), "t": [v[1] * len_scale(&units), v[2] * len_scale(&units), v[3] * len_scale(&units)] })).collect::<Vec<_>>() })).collect::<Vec<_>>() });
    if let Some(w) = warning {
        out["warning"] = json!(w);
    }
    Ok(out.into())
}

/// The named positions of subassembly instance `id`'s own assembly (this document's tabs).
/// The named positions of subassembly instance `id`'s own assembly.
pub(super) fn positions_of(od: &OpenDoc, asm: &Assembly, result: &AssemblyResult, id: InstanceId) -> Vec<NamedPosition> {
    if let Some(InstanceSource::Assembly { assembly, .. }) = asm.instance(id).map(|i| &i.source)
        && let Some(TabContent::Assembly(sub)) = od.doc().tab(*assembly).map(|t| &t.content)
    {
        return sub.named_positions.clone();
    }
    // Another document's assembly: its own there.
    result.node(&[id]).and_then(|n| n.linked.as_ref()).map(|(_, a)| a.named_positions.clone()).unwrap_or_default()
}

fn add_to_named_positions(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let (od, tab) = target(ctx, a)?;
    let asm = assembly(od, tab)?.clone();
    let inst = find_instance(&asm, a.str("instance")?, "instance")?;
    let result = solve(od, tab, &SolveOptions::default())?;
    let mut probe = asm.clone();
    let (toast, _) = sa::add_to_named_positions(&mut probe, inst, &result).map_err(|e| OpError::param("instance", &e))?;
    commit(od, tab, &toast, &result, |a| {
        let _ = sa::add_to_named_positions(a, inst, &result);
    })?;
    let now = assembly(od, tab)?;
    Ok(json!({ "toast": toast, "columns": now.position_subs.iter().filter_map(|i| now.instance(*i).map(|x| x.name.clone())).collect::<Vec<_>>(), "named_positions": now.named_positions.iter().map(|p| p.name.clone()).collect::<Vec<_>>() }).into())
}

fn drivers(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let (od, tab) = target(ctx, a)?;
    let asm = assembly(od, tab)?.clone();
    let mut picked: Vec<(MateId, u8)> = Vec::new();
    for (i, d) in a.array("drivers")?.iter().enumerate() {
        let field = format!("drivers[{i}]");
        let m = find_mate(&asm, d.get("mate").and_then(Value::as_str).ok_or_else(|| OpError::param(&field, "{\"mate\", \"dof\"}"))?).map_err(|e| e.with_param(field.clone()))?;
        let ix = DOFS.iter().position(|x| Some(*x) == d.get("dof").and_then(Value::as_str)).ok_or_else(|| OpError::param(&format!("{field}.dof"), "rz, tx, ty or tz"))? as u8;
        let t = asm.mate(m).map(|x| x.mate_type).ok_or_else(|| OpError::param(&field, "not a mate"))?;
        if !sa::driven_dofs(t).contains(&ix) {
            return Err(OpError::param(&format!("{field}.dof"), &format!("this mate's driving values: {}", sa::driven_dofs(t).iter().map(|i| DOFS[*i as usize]).collect::<Vec<_>>().join(", "))));
        }
        picked.push((m, ix));
    }
    // The mates' order, each mate's values in the selector's order.
    let mut mates: Vec<MateId> = Vec::new();
    for (m, _) in &picked {
        if !mates.contains(m) {
            mates.push(*m);
        }
    }
    let mut list = Vec::new();
    for m in mates {
        let t = asm.mate(m).map(|x| x.mate_type).expect("checked");
        for ix in sa::driven_dofs(t) {
            if picked.contains(&(m, *ix)) {
                list.push((m, *ix));
            }
        }
    }
    let result = solve(od, tab, &SolveOptions::default())?;
    let out: Vec<Value> = list.iter().map(|(m, ix)| json!({ "mate": format!("mate:{}", m.0), "dof": DOFS[*ix as usize] })).collect();
    commit(od, tab, "Driving mate selector", &result, |a| a.position_drivers = list)?;
    Ok(json!({ "drivers": out }).into())
}

fn view_row(asm: &Assembly, key: &str) -> Result<usize, OpError> {
    row(asm.exploded_views.iter().map(|v| v.name.as_str()).collect(), key, "view")
}

fn step_row(asm: &Assembly, v: usize, a: &Args) -> Result<Option<usize>, OpError> {
    match a.opt_u64("step")? {
        Some(k) if k >= 1 && (k as usize) <= asm.exploded_views[v].steps.len() => Ok(Some(k as usize - 1)),
        Some(_) => Err(OpError::param("step", &format!("1..{}", asm.exploded_views[v].steps.len()))),
        None => Ok(None),
    }
}

fn exploded_view(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let (od, tab) = target(ctx, a)?;
    let asm = assembly(od, tab)?.clone();
    let result = solve(od, tab, &SolveOptions::default())?;
    let name = a.opt_str("name")?.map(|n| n.trim().to_string()).filter(|n| !n.is_empty());
    match a.str("action")? {
        "add" => {
            let n = sa::next_exploded_view_name(&asm);
            let view = ExplodedView { name: n.clone(), steps: vec![], start: result.solved.placements.clone() };
            commit(od, tab, &format!("Insert : {n}"), &result, |a| a.exploded_views.push(view))?;
            if let Some(name) = name {
                let i = asm.exploded_views.len();
                commit(od, tab, &format!("Rename : {name}"), &result, |a| a.exploded_views[i].name = name.clone())?;
            }
        }
        "rename" => {
            let v = view_row(&asm, a.opt_str("view")?.ok_or_else(|| OpError::param("view", "required"))?)?;
            let name = name.ok_or_else(|| OpError::param("name", "the new name"))?;
            let step = step_row(&asm, v, a)?;
            commit(od, tab, &format!("Rename : {name}"), &result, |a| match step {
                Some(k) => a.exploded_views[v].steps[k].name = Some(name.clone()),
                None => a.exploded_views[v].name = name.clone(),
            })?;
        }
        "duplicate" => {
            let v = view_row(&asm, a.opt_str("view")?.ok_or_else(|| OpError::param("view", "required"))?)?;
            let mut copy = asm.exploded_views[v].clone();
            copy.name = sa::duplicate_exploded_view_name(&asm, &copy.name);
            let desc = format!("Duplicate : {}", copy.name);
            commit_view_list(od, tab, &desc, &result, AssemblyViewList::ExplodedViews, ListChange::Inserted(v + 1), |a| a.exploded_views.insert(v + 1, copy))?;
        }
        "delete" => {
            let v = view_row(&asm, a.opt_str("view")?.ok_or_else(|| OpError::param("view", "required"))?)?;
            match step_row(&asm, v, a)? {
                Some(k) => commit(od, tab, "Delete : Explode step", &result, |a| {
                    a.exploded_views[v].steps.remove(k);
                })?,
                None => commit_view_list(od, tab, &format!("Delete : {}", asm.exploded_views[v].name), &result, AssemblyViewList::ExplodedViews, ListChange::Removed(v), |a| {
                    a.exploded_views.remove(v);
                })?,
            }
        }
        "move" => {
            let v = view_row(&asm, a.opt_str("view")?.ok_or_else(|| OpError::param("view", "required"))?)?;
            let from = step_row(&asm, v, a)?.ok_or_else(|| OpError::param("step", "the step to move"))?;
            let n = asm.exploded_views[v].steps.len();
            let to = a.opt_u64("to")?.filter(|t| (1..=n as u64).contains(t)).ok_or_else(|| OpError::param("to", &format!("1..{n}")))? as usize - 1;
            if to != from {
                commit(od, tab, "Reorder : Explode steps", &result, |a| {
                    a.exploded_views[v].move_step(from, to);
                })?;
            }
        }
        "lines" => {
            let v = view_row(&asm, a.opt_str("view")?.ok_or_else(|| OpError::param("view", "required"))?)?;
            let on = a.get("on").and_then(Value::as_bool).ok_or_else(|| OpError::param("on", "true (Show all explode lines) or false (Hide all explode lines)"))?;
            commit(od, tab, if on { "Show all explode lines" } else { "Hide all explode lines" }, &result, |a| {
                for st in &mut a.exploded_views[v].steps {
                    st.lines = on;
                }
            })?;
        }
        "reset" => {
            let v = view_row(&asm, a.opt_str("view")?.ok_or_else(|| OpError::param("view", "required"))?)?;
            let now = result.solved.placements.clone();
            commit(od, tab, &format!("Reset starting position : {}", asm.exploded_views[v].name), &result, |a| a.exploded_views[v].start = now)?;
        }
        _ => return Err(OpError::param("action", "add, rename, duplicate, delete, move, lines or reset")),
    }
    // The window's active view follows a rename and ends with a delete; a
    // changed step list shows all its steps again.
    let old = a.opt_str("view")?.and_then(|v| view_row(&asm, v).ok()).map(|v| asm.exploded_views[v].name.clone());
    let renamed = assembly(od, tab)?.exploded_views.iter().map(|v| v.name.clone()).find(|n| !asm.exploded_views.iter().any(|o| &o.name == n));
    if let (Some(old), Some(d)) = (old, od.window.display.get_mut(&tab))
        && d.explode.as_ref().is_some_and(|e| e.view == old)
    {
        match a.str("action")? {
            "delete" if a.get("step").is_none() => d.explode = None,
            "rename" if a.get("step").is_none() => {
                if let (Some(e), Some(view)) = (d.explode.as_mut(), renamed) {
                    e.view = view;
                }
            }
            "delete" | "move" => {
                if let Some(e) = d.explode.as_mut() {
                    e.progress = None;
                }
            }
            _ => {}
        }
    }
    let now = assembly(od, tab)?;
    Ok(json!({ "exploded_views": json(now).1 }).into())
}

fn explode_step(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let (od, tab) = target(ctx, a)?;
    let units = od.doc().settings.units;
    let k = len_scale(&units);
    let asm = assembly(od, tab)?.clone();
    let v = view_row(&asm, a.str("view")?)?;
    let editing = step_row(&asm, v, a)?;
    let ids: Vec<_> = a.array("instances")?.iter().enumerate().map(|(i, x)| find_instance(&asm, x.as_str().unwrap_or_default(), &format!("instances[{i}]"))).collect::<Result<_, _>>()?;
    if ids.is_empty() {
        return Err(OpError::param("instances", "at least one instance"));
    }
    let result = solve(od, tab, &SolveOptions::default())?;
    // Direction: a vector, or a connector's Z axis (its origin is the pivot).
    let (dir, origin) = match a.get("direction") {
        Some(Value::Array(c)) => (DVec3::new(c.first().and_then(Value::as_f64).unwrap_or(0.0), c.get(1).and_then(Value::as_f64).unwrap_or(0.0), c.get(2).and_then(Value::as_f64).unwrap_or(0.0)), None),
        Some(o @ Value::Object(_)) => {
            let c = resolve_entity(&result, parse_connector(&asm, od, tab, o, "direction")?, &units);
            let f = result.connector_world(&c, &units).ok_or_else(|| OpError::param("direction", "the connector doesn't resolve"))?;
            (f.z(), Some(f.origin))
        }
        _ => return Err(OpError::param("direction", "[x, y, z] or a mate connector")),
    };
    let picked = match a.get("direction") {
        // (A pivot of its own: a fixed axis, not the connector's.)
        Some(o @ Value::Object(_)) if a.opt_array("pivot")?.is_none() => Some(resolve_entity(&result, parse_connector(&asm, od, tab, o, "direction")?, &units)),
        _ => None,
    };
    let flip = a.bool_or("flip", false)?;
    let dir = dir.normalize_or_zero() * if flip { -1.0 } else { 1.0 };
    if dir == DVec3::ZERO {
        return Err(OpError::param("direction", "a non-zero vector"));
    }
    let mut step = match (a.get("distance"), a.get("angle")) {
        (Some(d), None) => ExplodeStep::translate(ids, (dir * quantity(d, Dim::LENGTH, &units, "distance")?).into()),
        (None, Some(t)) => {
            let pivot = match a.opt_array("pivot")? {
                Some(p) => Some([p.first().and_then(Value::as_f64).unwrap_or(0.0) / k, p.get(1).and_then(Value::as_f64).unwrap_or(0.0) / k, p.get(2).and_then(Value::as_f64).unwrap_or(0.0) / k]),
                None => origin.map(Into::into),
            };
            let mut s = ExplodeStep::rotate(ids, dir.into(), quantity(t, Dim::ANGLE, &units, "angle")?, pivot.unwrap_or_default());
            s.pivot = pivot;
            s
        }
        _ => return Err(OpError::invalid("give `distance` (translate) or `angle` (rotate)")),
    };
    step.lines = a.bool_or("lines", true)?;
    // (A vector is the step as dragged: nothing picked to flip later.)
    (step.specify, step.flip) = (picked.is_some(), picked.is_some() && flip);
    step.direction = picked;
    if let (Some(_), Some(d)) = (&step.direction, a.get("distance")) {
        step.distance = Some(quantity(d, Dim::LENGTH, &units, "distance")?);
    }
    let line_refs: Option<Vec<MateConnectorRef>> = match a.opt_array("line_entities")? {
        Some(list) => Some(list.iter().enumerate().map(|(i, e)| parse_connector(&asm, od, tab, e, &format!("line_entities[{i}]"))).collect::<Result<_, _>>()?),
        None => None,
    };
    commit(od, tab, "Edit : Explode step", &result, |a| {
        let steps = &mut a.exploded_views[v].steps;
        match editing {
            Some(k) => {
                step.name = steps[k].name.clone();
                step.line_refs = line_refs.unwrap_or_else(|| std::mem::take(&mut steps[k].line_refs));
                steps[k] = step;
            }
            None => {
                step.line_refs = line_refs.unwrap_or_default();
                steps.push(step);
            }
        }
    })?;
    let ev = assembly(od, tab)?.exploded_views[v].clone();
    if let Some(e) = od.window.display.get_mut(&tab).and_then(|d| d.explode.as_mut()).filter(|e| e.view == ev.name) {
        e.progress = None;
    }
    // Where the view puts the instances it moves (all its steps), to check
    // the step without a render.
    let moved = exploded_offsets(od, tab, &ev, f64::INFINITY)?;
    Ok(json!({ "view": ev.name, "steps": ev.steps.len(), "exploded": moved }).into())
}

/// The top-level instances an exploded view moves with `progress` of its
/// steps shown: each one's offset from where the view starts (document
/// units) and whether it turned.
pub(crate) fn exploded_offsets(od: &mut OpenDoc, tab: TabId, ev: &ExplodedView, progress: f64) -> Result<Vec<Value>, OpError> {
    let now = assembly(od, tab)?.clone();
    let mut r = solve(od, tab, &SolveOptions::default())?;
    let solved = r.solved.clone();
    r.apply_placements_progress(solved.clone(), Some((ev, 0.0)));
    let before: std::collections::HashMap<_, _> = r.occurrences.iter().map(|o| (o.top(), o.transform)).collect();
    r.apply_placements_progress(solved, Some((ev, progress)));
    let k = len_scale(&od.doc().settings.units);
    let mut moved: Vec<Value> = Vec::new();
    for i in &now.instances {
        let (Some(o), Some(b)) = (r.occurrences.iter().find(|o| o.top() == i.id), before.get(&i.id)) else { continue };
        let d = o.transform.transform_point3(DVec3::ZERO) - b.transform_point3(DVec3::ZERO);
        let turned = (o.transform.transform_vector3(DVec3::X) - b.transform_vector3(DVec3::X)).length() > 1e-9;
        if d.length() > 1e-12 || turned {
            moved.push(json!({ "instance": i.name, "offset": [d.x * k, d.y * k, d.z * k], "turned": turned }));
        }
    }
    Ok(moved)
}

fn display_state(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let (od, tab) = target(ctx, a)?;
    let asm = assembly(od, tab)?.clone();
    let result = solve(od, tab, &SolveOptions::default())?;
    let state = || -> Result<usize, OpError> { row(asm.display_states.iter().map(|d| d.name.as_str()).collect(), a.opt_str("state")?.ok_or_else(|| OpError::param("state", "required"))?, "state") };
    let new_name = || -> Result<String, OpError> { a.opt_str("name")?.map(|n| n.trim().to_string()).filter(|n| !n.is_empty()).ok_or_else(|| OpError::param("name", "a name")) };
    match a.str("action")? {
        "add" => {
            let name = new_name()?;
            if asm.display_states.iter().any(|d| d.name == name) {
                return Err(OpError::param("name", "There is already a display state with this name."));
            }
            commit(od, tab, &format!("Add display state : {name}"), &result, |x| x.save_display_state(&name))?;
        }
        "apply" => {
            let i = state()?;
            commit(od, tab, &format!("Apply display state : {}", asm.display_states[i].name), &result, |x| x.apply_display_state(i))?;
        }
        "update" => {
            let name = asm.display_states[state()?].name.clone();
            commit(od, tab, &format!("Update display state : {name}"), &result, |x| x.save_display_state(&name))?;
        }
        "rename" => {
            let i = state()?;
            let name = new_name()?;
            commit(od, tab, &format!("Rename display state : {name}"), &result, |x| {
                if let Some(d) = x.display_states.get_mut(i) {
                    d.name = name.clone();
                }
            })?;
        }
        "remove" => {
            let i = state()?;
            commit(od, tab, "Remove display state", &result, |x| {
                if i < x.display_states.len() {
                    x.display_states.remove(i);
                }
            })?;
        }
        _ => return Err(OpError::param("action", "add, apply, update, rename or remove")),
    }
    let now = assembly(od, tab)?;
    Ok(json!({
        "display_states": now.display_states.iter().map(|d| json!({ "name": d.name, "hidden_instances": d.hidden_instances.iter().filter_map(|i| now.instance(*i)).map(|i| i.name.clone()).collect::<Vec<_>>() })).collect::<Vec<_>>(),
        "hidden_instances": now.instances.iter().filter(|i| i.hidden).map(|i| i.name.clone()).collect::<Vec<_>>(),
    })
    .into())
}
