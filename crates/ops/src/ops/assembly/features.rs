//! Assembly features besides mates and patterns: groups, mate relations,
//! mate connectors, replace instance, rename, suppress / hide.

use super::{assembly, asm_field, commit, describe, expr, find_instance, find_mate, parse_connector, resolve_entity, solve, target};
use crate::error::OpError;
use crate::ops::{doc_field, s, strings};
use crate::registry::{Args, Op, OpOutput, opt, req};
use crate::{Ctx, assembly as sa, doc, refs};
use noshape_model::assembly::eval::SolveOptions;
use noshape_model::assembly::{AsmMateConnector, InstanceId, InstanceSource, MateId, RelationType};
use noshape_model::document::{TabContent, TabId};
use noshape_model::reference::Reference;
use noshape_units::ExprValue;
use serde_json::{Value, json};

const RELATIONS: [(&str, RelationType); 4] = [("gear", RelationType::Gear), ("rack_and_pinion", RelationType::RackAndPinion), ("screw", RelationType::Screw), ("linear", RelationType::Linear)];

pub fn ops() -> Vec<Op> {
    let connector = json!({ "type": "object" });
    vec![
        Op {
            group: "assembly",
            verb: "group",
            summary: "Group instances so they move as one rigid body",
            description: "The Group dialog (one or more instances, or a pattern: a pattern's copy stands for its pattern, whose copies all join). Give `edit` to change an existing group's instances. One edit (\"Insert : Group\" / \"Edit : Group\").",
            fields: vec![doc_field(), asm_field(), req("instances", strings(), "Instance ids or names (two or more, or a pattern's copy)."), opt("edit", s(), "An existing group to edit (id or name).")],
            mutates: true,
            destructive: false,
            run: group,
        },
        Op {
            group: "assembly",
            verb: "relation",
            summary: "Couple two mates: gear, rack and pinion, screw or linear relation",
            description: "The mate relation dialogs. Gear couples two revolute (or cylindrical) mates by `ratio`; rack and pinion a revolute and a slider by the distance per revolution; screw one cylindrical mate's rotation and translation (one mate); linear two sliders. The coupling is measured from the mates' current positions. One edit (\"Insert : Gear relation\").",
            fields: vec![
                doc_field(),
                asm_field(),
                req("type", json!({ "type": "string", "enum": RELATIONS.iter().map(|r| r.0).collect::<Vec<_>>() }), "Relation type."),
                req("mates", strings(), "The two mates (ids or names); screw: one cylindrical mate. A flexible subassembly's mate through its instances: \"Sub <1> > Revolute 1\" (listed as \"inst:N > mate:M\")."),
                opt("ratio", json!({ "type": ["string", "number"] }), "Gear / linear: the ratio (default 1); rack and pinion / screw: the distance per revolution (default 25 mm). An expression in the assembly's variables (#name)."),
                opt("reverse", json!({ "type": "boolean" }), "Reverse direction."),
                opt("edit", s(), "An existing relation to edit (id or name)."),
            ],
            mutates: true,
            destructive: false,
            run: relation,
        },
        Op {
            group: "assembly",
            verb: "mate_connector",
            summary: "Create or edit an assembly mate connector",
            description: "The Mate connector dialog: a connector on an instance's geometry (or the assembly origin), moved with its instance; mates use it as {\"connector\": \"mc:<id>\" or its name}. One edit (\"Insert : Mate connector 1\").",
            fields: vec![
                doc_field(),
                asm_field(),
                opt("on", connector.clone(), "Origin entity (required for a new connector): a mate connector argument as in assembly_mate ({\"instance\", \"entity\", \"inference\"} or {\"origin\": true})."),
                opt("between", connector.clone(), "Origin type Between entities: the origin is halfway between `on` and this entity (same instance)."),
                opt("primary_axis", connector.clone(), "Realign: the Z axis along this entity (face normal, edge direction)."),
                opt("secondary_axis", connector.clone(), "Realign: the X axis toward this entity's direction."),
                opt("flip_primary", json!({ "type": "boolean" }), "Flip primary axis."),
                opt("reorient", json!({ "type": "integer", "minimum": 0, "maximum": 3 }), "Reorient secondary axis: quarter turns about Z."),
                opt("offset", json!({ "type": "object" }), "Move: {\"x\", \"y\", \"z\": distances, \"rotation\": angle, \"rotation_axis\": \"x\" | \"y\" | \"z\" (default z)}, in the connector's frame."),
                opt("hidden", json!({ "type": "boolean" }), "Hide the connector."),
                opt("name", s(), "Name (default \"Mate connector 1\"...)."),
                opt("edit", s(), "An existing assembly mate connector to edit (id or name)."),
            ],
            mutates: true,
            destructive: false,
            run: mate_connector,
        },
        Op {
            group: "assembly",
            verb: "replace",
            summary: "Replace instances with another part, sketch, Part Studio or assembly",
            description: "Replace instances: each instance (with `all`, every instance of the same source) gets the new source and keeps its position and its mates' connectors (a connector whose geometry the replacement lacks makes its mate fail). The source: a Part Studio (whole, a `part` or a `sketch`) or an Assembly of this document, with `document` + `version` one of another document's named versions (the Replace dialog's Other documents) or + `part_number` (and `revision`) one of its released items (View released items), or with `component` Standard content. One edit per instance (\"Replace instance : Part 2\").",
            fields: vec![
                doc_field(),
                asm_field(),
                opt("instance", s(), "Instance id or name."),
                opt("instances", json!({ "type": "array", "items": { "type": "string" } }), "Several instances (ids or names), as the dialog's Instances to replace."),
                opt("source", s(), "Part Studio or Assembly tab (name or id), in `document` when given; required but with `component`."),
                opt("component", s(), "Standard content: the component (with `standard`, `category`, `class` when its name is ambiguous, and `size`, `length`)."),
                opt("standard", s(), "Standard content: the standard."),
                opt("category", s(), "Standard content: the category."),
                opt("class", s(), "Standard content: the class."),
                opt("size", s(), "Standard content: the size (default its default)."),
                opt("length", s(), "Standard content: the length."),
                opt("part", s(), "A part of that Part Studio (`body:…` id or part name); default: the whole Part Studio."),
                opt("sketch", s(), "A sketch of that Part Studio (feature id or name)."),
                opt("configuration", json!({ "type": "object" }), "Configuration of the source: {input id: value}."),
                opt("document", s(), "Another .noshape document (with `version`)."),
                opt("version", s(), "With `document`: the name of one of its versions."),
                opt("part_number", s(), "With `document`: View released items: its released part or assembly with this part number, at the version it was released at (no `source` / `part` / `version`)."),
                opt("revision", s(), "With `part_number`: the revision (default the newest released one)."),
                opt("all", json!({ "type": "boolean" }), "Replace all instances of the same source."),
            ],
            mutates: true,
            destructive: false,
            run: replace,
        },
        Op {
            group: "assembly",
            verb: "reorder",
            summary: "Reorder a mate, mate connector, relation or group in the list (drag and drop)",
            description: "Drags `feature` onto `before` in the Mate features list (rows of one kind among themselves, as the list allows). One edit (\"Reorder\").",
            fields: vec![doc_field(), asm_field(), req("feature", s(), "The row to move: name or id."), req("before", s(), "The row it lands on (it goes before it): name or id.")],
            mutates: true,
            destructive: false,
            run: reorder,
        },
        Op {
            group: "assembly",
            verb: "mate_value",
            summary: "Type a mate's value: the parts move so that degree of freedom reads it",
            description: "A mate's value box (while dragging, or its indicator's): the instances move so `dof` (rz, x, y or z, as the mate allows) reads `value` as Onshape shows it, the other mates enforced. One edit (\"Move : <mate>\").",
            fields: vec![doc_field(), asm_field(), req("mate", s(), "Mate name or id."), req("dof", json!({ "type": "string", "enum": ["rz", "x", "y", "z"] }), "The degree of freedom."), req("value", json!({ "type": ["string", "number"] }), "The value (\"30 deg\", \"12 mm\"; bare numbers in the document's units).")],
            mutates: true,
            destructive: false,
            run: mate_value,
        },
        Op {
            group: "assembly",
            verb: "rename",
            summary: "Rename an instance, mate, relation, group, pattern or mate connector",
            description: "Rename in the instance list. One edit (\"Rename : <new name>\").",
            fields: vec![doc_field(), asm_field(), opt("instance", s(), "Instance id or name."), opt("feature", s(), "Mate, relation, group, pattern or connector id or name."), req("name", s(), "The new name.")],
            mutates: true,
            destructive: false,
            run: rename,
        },
        Op {
            group: "assembly",
            verb: "set_feature_state",
            summary: "Suppress or unsuppress mates, relations, groups, patterns and mate connectors; show or hide mate connectors",
            description: "The list's Suppress / Unsuppress (\"Suppress mate\", \"Suppress pattern\", \"Suppress mate connector\"; a configured mate changes in the default configuration) and Hide / Show of mates, groups (their row menu's \"Hide\" / \"Show\") and mate connectors (\"Hide mate connector\"). Features already in the asked state are left alone.",
            fields: vec![doc_field(), asm_field(), req("features", strings(), "Feature ids or names."), opt("suppressed", json!({ "type": "boolean" }), "Suppress or unsuppress."), opt("hidden", json!({ "type": "boolean" }), "Mates, groups and mate connectors: hide or show.")],
            mutates: true,
            destructive: false,
            run: set_feature_state,
        },
    ]
}

fn instances(asm: &noshape_model::assembly::Assembly, a: &Args, key: &str) -> Result<Vec<noshape_model::assembly::InstanceId>, OpError> {
    a.array(key)?.iter().enumerate().map(|(i, v)| find_instance(asm, v.as_str().unwrap_or_default(), &format!("{key}[{i}]"))).collect()
}

fn group(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let (od, tab) = target(ctx, a)?;
    let asm = assembly(od, tab)?.clone();
    // A pattern's copy stands for its pattern (live 1681, as the dialog).
    let mut ids = Vec::new();
    let mut patterns = Vec::new();
    for id in instances(&asm, a, "instances")? {
        match asm.generated_by(id) {
            Some(p) if !patterns.contains(&p.id) => patterns.push(p.id),
            Some(_) => {}
            None if !ids.contains(&id) => ids.push(id),
            None => {}
        }
    }
    if ids.is_empty() && patterns.is_empty() {
        return Err(OpError::param("instances", sa::GROUP_TOO_FEW));
    }
    let editing = match a.opt_str("edit")? {
        Some(k) => Some(asm.groups.iter().find(|g| g.name == k || format!("group:{}", g.id.0) == k || g.id.0.to_string() == k).map(|g| g.id).ok_or_else(|| OpError::not_found(format!("no group `{k}`")).with_param("edit"))?),
        None => None,
    };
    let result = solve(od, tab, &SolveOptions::default())?;
    let id = commit(od, tab, sa::group_description(editing.is_some()), &result, |a| sa::commit_group(a, editing, ids, patterns))?;
    let name = assembly(od, tab)?.groups.iter().find(|g| g.id == id).map(|g| g.name.clone()).unwrap_or_default();
    let mut v = describe(od, tab)?;
    v["group"] = json!(format!("group:{}", id.0));
    v["name"] = json!(name);
    Ok(v.into())
}

/// assembly_list's `relations` (qa API-ASM-RELATIONS): each relation's
/// name, type, mates, ratio, reverse and suppressed, with the solve's state
/// (ok, inactive, message: "One or more mates in this relation are invalid.").
pub(super) fn relations_json(a: &noshape_model::assembly::Assembly, r: &noshape_model::assembly::eval::AssemblyResult) -> Vec<Value> {
    a.relations
        .iter()
        .map(|x| {
            let st = r.relations.iter().find(|s| s.id == x.id);
            json!({
                "id": format!("mate:{}", x.id.0),
                "name": x.name,
                "type": RELATIONS.iter().find(|k| k.1 == x.relation_type).map(|k| k.0),
                "mates": x.mates.iter().zip(&x.mate_paths).map(|(m, p)| p.iter().map(|i| format!("inst:{} > ", i.0)).collect::<String>() + &format!("mate:{}", m.0)).collect::<Vec<_>>(),
                "ratio": x.ratio.text,
                "reverse": x.reverse,
                "suppressed": x.suppressed,
                "ok": st.map(|s| s.ok),
                "inactive": st.map(|s| s.inactive),
                "message": st.and_then(|s| s.message.clone()),
            })
        })
        .collect()
}

/// A relation's mate: this assembly's (id or name), or a flexible subassembly's through its instances
/// ("Sub <1> > Revolute 1", live infento Gear 2): (the path to that subassembly, the mate, its type).
fn relation_mate(d: &noshape_model::Document, asm: &noshape_model::assembly::Assembly, key: &str) -> Result<(Vec<InstanceId>, MateId, noshape_model::assembly::MateType), OpError> {
    let mut parts: Vec<&str> = key.split(" > ").map(str::trim).collect();
    let mate = parts.pop().unwrap_or_default();
    let mut level = asm;
    let mut path = Vec::new();
    for name in parts {
        let id = find_instance(level, name, "mates")?;
        let Some(inst) = level.instance(id) else { return Err(OpError::param("mates", &format!("no instance `{name}`"))) };
        let InstanceSource::Assembly { assembly: tab, .. } = &inst.source else { return Err(OpError::param("mates", &format!("`{name}` is not a subassembly"))) };
        if !inst.lock.is_flexible() {
            return Err(OpError::param("mates", &format!("`{name}` is locked: only a flexible subassembly's mates can be related")));
        }
        let Some(TabContent::Assembly(sub)) = d.tab(*tab).map(|t| &t.content) else { return Err(OpError::param("mates", &format!("`{name}`'s assembly is missing"))) };
        path.push(id);
        level = sub;
    }
    let id = find_mate(level, mate)?;
    let m = level.mate(id).ok_or_else(|| OpError::not_found(format!("no mate `{key}`")).with_param("mates"))?;
    Ok((path, id, m.mate_type))
}

fn relation(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let (od, tab) = target(ctx, a)?;
    let asm = assembly(od, tab)?.clone();
    let ty = a.str("type")?.to_lowercase().replace([' ', '-'], "_");
    let kind = RELATIONS.iter().find(|r| r.0 == ty).map(|r| r.1).ok_or_else(|| OpError::param("type", "gear, rack_and_pinion, screw or linear"))?;
    let picked: Vec<_> = a.array("mates")?.iter().map(|v| relation_mate(od.doc(), &asm, v.as_str().unwrap_or_default())).collect::<Result<_, _>>()?;
    let own = picked.iter().all(|p| p.0.is_empty());
    let (mates, paths) = if own {
        let ids: Vec<MateId> = picked.iter().map(|p| p.1).collect();
        (sa::check_relation(&asm, kind, ids.first().copied(), ids.get(1).copied()).map_err(|(_, e)| OpError::param("mates", &e))?, Default::default())
    } else {
        let screw = kind == RelationType::Screw;
        let (Some(x), Some(y)) = (picked.first(), if screw { picked.first() } else { picked.get(1) }) else { return Err(OpError::param("mates", "Select two mates for the relation.")) };
        noshape_model::assembly::eval::relation_values(kind, x.2, y.2).map_err(|e| OpError::param("mates", &e))?;
        ([x.1, y.1], [x.0.clone(), y.0.clone()])
    };
    let editing = match a.opt_str("edit")? {
        Some(k) => Some(asm.relations.iter().find(|r| r.name == k || format!("mate:{}", r.id.0) == k || r.id.0.to_string() == k).map(|r| r.id).ok_or_else(|| OpError::not_found(format!("no relation `{k}`")).with_param("edit"))?),
        None => None,
    };
    let ratio = match a.get("ratio") {
        Some(Value::String(t)) => t.clone(),
        Some(Value::Number(n)) => n.to_string(),
        _ => editing.and_then(|id| asm.relations.iter().find(|r| r.id == id)).map(|r| r.ratio.text.clone()).unwrap_or_else(|| sa::relation_default_ratio(kind).into()),
    };
    let reverse = a.bool_or("reverse", editing.and_then(|id| asm.relations.iter().find(|r| r.id == id)).is_some_and(|r| r.reverse))?;
    // As the regeneration reads it: in the assembly's variables, a length per revolution or a plain ratio.
    let vars = noshape_model::assembly::eval::assembly_variables(od.doc(), &asm);
    let units = od.doc().settings.units;
    let dim = if matches!(kind, RelationType::Screw | RelationType::RackAndPinion) { noshape_units::Dim::LENGTH } else { noshape_units::Dim::UNITLESS };
    if noshape_units::evaluate_as(&ratio, dim, &units, &vars).or_else(|_| noshape_units::evaluate_as(&ratio, noshape_units::Dim::UNITLESS, &units, &vars)).is_err() {
        return Err(OpError::param("ratio", "Enter a valid expression."));
    }
    let result = solve(od, tab, &SolveOptions::default())?;
    let base = result.relation_base_at(&asm, kind, mates, &paths);
    let id = commit(od, tab, &sa::relation_description(kind), &result, |a| {
        let id = sa::commit_relation(a, editing, kind, mates, ExprValue::new(ratio), reverse, base);
        if let Some(r) = a.relations.iter_mut().find(|r| r.id == id) {
            r.mate_paths = paths;
        }
        id
    })?;
    let name = assembly(od, tab)?.relations.iter().find(|r| r.id == id).map(|r| r.name.clone()).unwrap_or_default();
    let mut v = describe(od, tab)?;
    v["relation"] = json!(format!("mate:{}", id.0));
    v["name"] = json!(name);
    Ok(v.into())
}

fn mate_connector(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let (od, tab) = target(ctx, a)?;
    let units = od.doc().settings.units;
    let asm = assembly(od, tab)?.clone();
    let before = solve(od, tab, &SolveOptions::default())?;
    let existing: Option<AsmMateConnector> = match a.opt_str("edit")? {
        Some(k) => Some(asm.connectors.iter().find(|c| c.name == k || format!("mc:{}", c.id.0) == k || c.id.0.to_string() == k).cloned().ok_or_else(|| OpError::not_found(format!("no assembly mate connector `{k}`")).with_param("edit"))?),
        None => None,
    };
    let pick = |od: &crate::OpenDoc, key: &str| connector_arg(&asm, od, tab, &before, &units, a, key);
    let on = match pick(od, "on")? {
        Some(c) => c,
        None => existing.as_ref().map(|c| c.on.clone()).ok_or_else(|| OpError::param("on", "Pick an origin entity (geometry, an inference point or the assembly origin)."))?,
    };
    let (id, name) = match &existing {
        Some(c) => (c.id, a.opt_str("name")?.map(|n| n.trim().to_string()).unwrap_or_else(|| c.name.clone())),
        None => (MateId(asm.next_id()), a.opt_str("name")?.map(|n| n.trim().to_string()).unwrap_or_else(|| asm.next_feature_name("Mate connector"))),
    };
    let mut c = existing.clone().unwrap_or_else(|| AsmMateConnector::new(id, name.clone(), on.clone()));
    c.name = name.clone();
    c.on = on;
    if let Some(f) = a.get("flip_primary").and_then(Value::as_bool) {
        c.flip_primary = f;
    }
    if let Some(r) = a.get("reorient").and_then(Value::as_u64) {
        c.reorient = (r % 4) as u8;
    }
    if let Some(h) = a.get("hidden").and_then(Value::as_bool) {
        c.hidden = h;
    }
    if let Some(b) = pick(od, "between")? {
        c.between = Some(b);
    }
    let (p, q) = (pick(od, "primary_axis")?, pick(od, "secondary_axis")?);
    if p.is_some() || q.is_some() {
        c.primary_axis = p.or(c.primary_axis);
        c.secondary_axis = q.or(c.secondary_axis);
    }
    if let Some(off) = a.object("offset")? {
        c.translation = [expr(off, "x"), expr(off, "y"), expr(off, "z")];
        c.rotation = expr(off, "rotation");
        if let Some(ax) = off.get("rotation_axis").and_then(Value::as_str) {
            c.rotation_axis = ["x", "y", "z"].iter().position(|x| x.eq_ignore_ascii_case(ax)).ok_or_else(|| OpError::param("offset.rotation_axis", "x, y or z"))? as u8;
        }
        // The dialog's Move box: on when there is something to move by.
        c.move_off = c.translation.iter().all(Option::is_none) && c.rotation.is_none();
    }
    let desc = if existing.is_some() { format!("Edit : {name}") } else { format!("Insert : {name}") };
    commit(od, tab, &desc, &before, |a| sa::commit_connector(a, c))?;
    let mut v = describe(od, tab)?;
    v["connector"] = json!(format!("mc:{}", id.0));
    v["name"] = json!(name);
    Ok(v.into())
}

/// A connector argument for the Mate connector dialog: geometry or the
/// origin, not another connector.
fn connector_arg(asm: &noshape_model::assembly::Assembly, od: &crate::OpenDoc, tab: noshape_model::document::TabId, before: &noshape_model::assembly::eval::AssemblyResult, units: &noshape_units::UnitPrefs, a: &Args, key: &str) -> Result<Option<noshape_model::assembly::MateConnectorRef>, OpError> {
    match a.get(key) {
        Some(v) if !v.is_null() => {
            let c = resolve_entity(before, parse_connector(asm, od, tab, v, key)?, units);
            if c.connector.is_some() {
                return Err(OpError::param(key, "Pick geometry or the origin for a mate connector."));
            }
            Ok(Some(c))
        }
        _ => Ok(None),
    }
}

fn replace(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let (od, tab) = target(ctx, a)?;
    let asm = assembly(od, tab)?.clone();
    let ids: Vec<InstanceId> = match (a.opt_str("instance")?, a.opt_array("instances")?) {
        (Some(i), None) => vec![find_instance(&asm, i, "instance")?],
        (None, Some(list)) if !list.is_empty() => list.iter().enumerate().map(|(i, v)| find_instance(&asm, v.as_str().unwrap_or_default(), &format!("instances[{i}]"))).collect::<Result<_, _>>()?,
        _ => return Err(OpError::invalid("give `instance` or `instances`")),
    };
    let (source, base) = match (a.opt_str("document")?, a.opt_str("version")?) {
        _ if a.opt_str("component")?.is_some() => {
            let c = super::standard::find_component(a)?;
            let spec = super::standard::apply_spec(noshape_model::assembly::standard::StandardSpec::new(c), c, a)?;
            let name = spec.part_name();
            (InstanceSource::Standard { spec }, name)
        }
        (Some(document), _) => {
            let (source, label, _) = external_source(a, document)?;
            (source, label)
        }
        (None, Some(_)) => return Err(OpError::param("document", "required with `version`")),
        (None, None) if a.get("part_number").is_some() => return Err(OpError::param("document", "required with `part_number`")),
        (None, None) => replacement_here(od, tab, a)?,
    };
    let all = a.bool_or("all", false)?;
    let mut count = 0;
    for id in ids {
        let before = solve(od, tab, &SolveOptions::default())?;
        count += commit(od, tab, &sa::replace_description(&base), &before, |asm| sa::replace_instance(asm, id, source.clone(), &base, all, &before, None))?.0;
    }
    let mut v = describe(od, tab)?;
    v["message"] = json!(sa::replace_message(count, 0));
    Ok(v.into())
}

/// The replacement in this document: a Part Studio (whole, a part or a sketch) or another Assembly.
fn replacement_here(od: &mut crate::OpenDoc, tab: TabId, a: &Args) -> Result<(InstanceSource, String), OpError> {
    let src = doc::find_tab(od.doc(), a.str("source")?).map_err(|e| e.with_param("source"))?;
    let config = crate::ops::source_config_arg(od, src, a)?;
    let src_name = od.doc().tab(src).map(|t| t.name.clone()).unwrap_or_default();
    match od.doc().tab(src).map(|t| &t.content) {
        Some(TabContent::PartStudio(ps)) if a.get("sketch").is_some() => {
            if a.get("part").is_some() {
                return Err(OpError::param("sketch", "give `part` or `sketch`, not both"));
            }
            let sk = crate::ops::feature_arg(ps, a, "sketch")?;
            let f = ps.feature(sk).filter(|f| f.type_id == "sketch").ok_or_else(|| OpError::param("sketch", "not a sketch"))?;
            Ok((InstanceSource::Sketch { studio: src, sketch: sk, config }, f.name.clone()))
        }
        Some(TabContent::PartStudio(_)) => match a.opt_str("part")? {
            Some(p) => {
                let r = od.regenerate(src, Some(&config))?;
                let b = r.display.bodies.iter().find(|b| matches!(refs::parse_str(p), Some(Reference::Body(id)) if id == b.id) || b.name == p).ok_or_else(|| OpError::param("part", &format!("no part `{p}` in the source Part Studio; its parts: {}", r.display.bodies.iter().map(|b| format!("{} ({})", b.name, crate::refs::body_id(&b.id))).collect::<Vec<_>>().join(", "))))?;
                Ok((InstanceSource::Part { studio: src, body: b.id.clone(), config }, b.name.clone()))
            }
            None => Ok((InstanceSource::PartStudio { studio: src, config }, src_name)),
        },
        Some(TabContent::Assembly(_)) if src != tab && !sa::contains_assembly(od.doc(), src, tab, 0) => Ok((InstanceSource::Assembly { assembly: src, config }, src_name)),
        Some(TabContent::Assembly(_)) => Err(OpError::param("source", "that assembly contains this one")),
        _ => Err(OpError::param("source", "a Part Studio or another Assembly")),
    }
}

/// Another document's part, Part Studio or Assembly as an instance source (the Insert and Replace dialogs' Other
/// documents), in the default configuration unless `configuration` says another: at a named `version` (`source`, `part`), or a released
/// item by `part_number` (`revision`: default the newest) at the version it was released at (View released items).
/// Returns the source, the instance's label and the item's name.
pub(super) fn external_source(a: &Args, document: &str) -> Result<(InstanceSource, String, String), OpError> {
    use noshape_model::assembly::eval::AssemblyEvaluator;
    if a.get("sketch").is_some() {
        return Err(OpError::param("sketch", "not with `document`: other documents give parts, Part Studios and assemblies"));
    }
    let version = match (a.opt_str("version")?, a.opt_str("part_number")?) {
        (Some(_), Some(_)) => return Err(OpError::param("part_number", "give `version` (with `source`) or a released item's `part_number`, not both")),
        (None, None) => return Err(OpError::param("version", "required with `document`: one of its named versions (or a released item's `part_number`)")),
        (None, Some(pn)) => return released_source(a, document, pn),
        (Some(v), None) => v,
    };
    if a.get("revision").is_some() {
        return Err(OpError::param("revision", "with `part_number`"));
    }
    let (path, v, snapshot) = crate::derived::named_version(document, version)?;
    let src = doc::find_tab(&snapshot, a.str("source")?).map_err(|e| e.with_param("source"))?;
    let t = snapshot.tab(src).ok_or_else(|| OpError::param("source", "no such tab in that version"))?;
    let config = match a.get("configuration") {
        Some(Value::String(s)) if s == "default" => Default::default(),
        Some(Value::String(_)) => return Err(OpError::param("configuration", "with `document`: {input id: value} or \"default\"")),
        _ => crate::ops::source_config_in(&snapshot, src, a)?,
    };
    let key = crate::derived::ExternalRef { path, microversion: v.microversion, tab: src.to_string() }.key();
    let (body, label) = match &t.content {
        TabContent::PartStudio(_) => match a.opt_str("part")? {
            Some(p) => {
                let mut ev = AssemblyEvaluator::default();
                ev.set_external(std::sync::Arc::new(crate::derived::ExternalDocs));
                let (_, r) = ev.external_studio(&key, &config).ok_or_else(|| OpError::param("source", "that version's Part Studio could not be read"))?;
                let b = r.display.bodies.iter().find(|b| matches!(refs::parse_str(p), Some(Reference::Body(id)) if id == b.id) || b.name == p).ok_or_else(|| OpError::param("part", "no such part in that Part Studio"))?;
                (Some(b.id.clone()), b.name.clone())
            }
            None => (None, t.name.clone()),
        },
        TabContent::Assembly(_) if a.get("part").is_some() => return Err(OpError::param("part", "only for a Part Studio")),
        TabContent::Assembly(_) => (None, t.name.clone()),
        _ => return Err(OpError::param("source", "a Part Studio or Assembly of that document")),
    };
    Ok((InstanceSource::External { key, body, config }, label, t.name.clone()))
}

/// View released items: the released part or assembly with this part number (and revision), at its release's version.
fn released_source(a: &Args, document: &str, part_number: &str) -> Result<(InstanceSource, String, String), OpError> {
    for k in ["source", "part", "configuration"] {
        if a.get(k).is_some() {
            return Err(OpError::param(k, "not with `part_number`: the released item is the part or assembly"));
        }
    }
    let path = std::path::Path::new(document);
    let path = path.canonicalize().map_err(|e| OpError::param("document", &format!("{}: {e}", path.display())))?;
    let items = crate::release::document_released_items(&path).map_err(|e| OpError::param("document", &format!("can't read it: {e}")))?;
    let revision = a.opt_str("revision")?;
    let r = items.iter().find(|r| r.part_number == part_number && revision.is_none_or(|x| r.revision == x)).ok_or_else(|| {
        let revisions: Vec<&str> = items.iter().filter(|r| r.part_number == part_number).map(|r| r.revision.as_str()).collect();
        if !revisions.is_empty() {
            return OpError::param("revision", &format!("released revisions of {part_number}: {}", revisions.join(", ")));
        }
        if items.is_empty() {
            return OpError::param("part_number", "the document has no released parts or assemblies");
        }
        OpError::param("part_number", &format!("released items: {}", items.iter().map(|r| format!("{} {} ({})", r.part_number, r.name, r.revision)).collect::<Vec<_>>().join(", ")))
    })?;
    let key = crate::derived::ExternalRef { path, microversion: r.microversion, tab: r.tab.to_string() }.key();
    Ok((InstanceSource::External { key, body: r.part.clone(), config: Default::default() }, r.name.clone(), r.name.clone()))
}

fn rename(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let (od, tab) = target(ctx, a)?;
    let asm = assembly(od, tab)?.clone();
    let name = a.str("name")?.trim().to_string();
    if name.is_empty() {
        return Err(OpError::param("name", "a name"));
    }
    let (inst, feat) = match (a.opt_str("instance")?, a.opt_str("feature")?) {
        (Some(i), None) => (Some(find_instance(&asm, i, "instance")?), None),
        (None, Some(f)) => (None, Some(find_mate(&asm, f).map_err(|e| e.with_param("feature"))?)),
        _ => return Err(OpError::invalid("give `instance` or `feature`")),
    };
    // Renaming an instance to its own name is no edit.
    if !inst.and_then(|i| asm.instance(i)).is_some_and(|i| i.name == name) {
        let result = solve(od, tab, &SolveOptions::default())?;
        let n = name.clone();
        commit(od, tab, &format!("Rename : {name}"), &result, move |a| a.rename(inst, feat, &n))?;
    }
    Ok(describe(od, tab)?.into())
}

fn set_feature_state(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let (od, tab) = target(ctx, a)?;
    let asm = assembly(od, tab)?.clone();
    let ids: Vec<MateId> = a.array("features")?.iter().map(|v| find_mate(&asm, v.as_str().unwrap_or_default()).map_err(|e| e.with_param("features"))).collect::<Result<_, _>>()?;
    let (sup, hid) = (a.get("suppressed").and_then(Value::as_bool), a.get("hidden").and_then(Value::as_bool));
    if sup.is_none() && hid.is_none() {
        return Err(OpError::invalid("give `suppressed` or `hidden`"));
    }
    let values = asm.configuration.defaults();
    for id in ids {
        let asm = assembly(od, tab)?.clone();
        let conf = asm.configured(&values);
        if let Some(want) = sup {
            let now = conf.mate(id).map(|m| m.suppressed).or_else(|| asm.relations.iter().find(|r| r.id == id).map(|r| r.suppressed)).or_else(|| asm.groups.iter().find(|g| g.id == id).map(|g| g.suppressed));
            let pattern = asm.pattern(id).map(|p| p.suppressed);
            let connector = asm.connectors.iter().find(|c| c.id == id).map(|c| c.suppressed);
            let result = solve(od, tab, &SolveOptions::default())?;
            match (now, pattern, connector) {
                (Some(now), _, _) if now != want => commit(od, tab, "Suppress mate", &result, |a| sa::toggle_mate_suppressed(a, id, &values))?,
                (None, Some(now), _) if now != want => commit(od, tab, "Suppress pattern", &result, |a| {
                    if let Some(p) = a.patterns.iter_mut().find(|p| p.id == id) {
                        p.suppressed = !p.suppressed;
                    }
                })?,
                // A mate connector's menu › Suppress / Unsuppress.
                (None, None, Some(now)) if now != want => commit(od, tab, "Suppress mate connector", &result, |a| {
                    if let Some(c) = a.connectors.iter_mut().find(|c| c.id == id) {
                        c.suppressed = want;
                    }
                })?,
                (None, None, None) => return Err(OpError::param("features", "only mates, relations, groups, patterns and mate connectors can be suppressed")),
                _ => {}
            }
        }
        if let Some(want) = hid {
            // A mate connector's Hide / Show (its own label), a mate's or a group's ("Hide" / "Show", as the row menu).
            let connector = asm.connectors.iter().find(|c| c.id == id).map(|c| c.hidden);
            let now = connector.or_else(|| asm.mates.iter().find(|m| m.id == id).map(|m| m.hidden)).or_else(|| asm.groups.iter().find(|g| g.id == id).map(|g| g.hidden));
            let Some(now) = now else {
                return Err(OpError::param("features", "only mates, groups and assembly mate connectors are hidden here (instances: assembly_set_state)"));
            };
            if now != want {
                let result = solve(od, tab, &SolveOptions::default())?;
                let desc = match (connector.is_some(), want) {
                    (true, true) => "Hide mate connector",
                    (true, false) => "Show mate connector",
                    (false, true) => "Hide",
                    (false, false) => "Show",
                };
                commit(od, tab, desc, &result, |a| a.set_mates_hidden(&[id], want))?;
            }
        }
    }
    Ok(describe(od, tab)?.into())
}

fn mate_value(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    use noshape_model::assembly::eval::{limit_index, mate_dofs};
    let (od, tab) = target(ctx, a)?;
    let units = od.doc().settings.units;
    let asm = assembly(od, tab)?.clone();
    let id = find_mate(&asm, a.str("mate")?).map_err(|e| e.with_param("mate"))?;
    let m = asm.mate(id).ok_or_else(|| OpError::param("mate", "not a mate"))?;
    let ix = limit_index(a.str("dof")?).filter(|k| *k < 4).ok_or_else(|| OpError::param("dof", "rz, x, y or z"))?;
    let dofs = mate_dofs(m.mate_type);
    if !dofs.iter().any(|(k, _)| *k == ix) {
        return Err(OpError::param("dof", &format!("{} has no such degree of freedom ({})", m.name, dofs.iter().map(|(_, n)| *n).collect::<Vec<_>>().join(", "))));
    }
    let dim = if ix == 0 { noshape_units::Dim::ANGLE } else { noshape_units::Dim::LENGTH };
    let v = super::positions::quantity(a.get("value").expect("required"), dim, &units, "value")?;
    let r = solve(od, tab, &SolveOptions::default())?;
    let ms = r.mates.iter().find(|x| x.id == id).ok_or_else(|| OpError::param("mate", "the mate doesn't solve"))?;
    let (Some(fa), Some(fb)) = (ms.frame_a, ms.frame_b) else { return Err(OpError::param("mate", "its mate connectors don't resolve")) };
    // As the app's value box: the typed value is Onshape's, the matching solver values held (all translations together).
    let goal = sa::solver_values_for(&fa, &fb, ms.values, ix, v);
    let holds: Vec<(MateId, usize, f64)> = dofs.iter().map(|(k, _)| *k).filter(|k| (ix == 0) == (*k == 0)).map(|k| (id, k, goal[k])).collect();
    let start = r.solved.placements.iter().cloned().collect();
    let solved = r.prepared.solve(&SolveOptions { hold_values: holds, start: Some(start), nested_start: Some(r.solved.nested.clone()), ..Default::default() });
    let name = m.name.clone();
    super::positions::commit_solved(od, tab, &format!("Move : {name}"), r, solved, |_| {})?;
    Ok(describe(od, tab)?.into())
}

fn reorder(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let (od, tab) = target(ctx, a)?;
    let asm = assembly(od, tab)?.clone();
    let moved = find_mate(&asm, a.str("feature")?).map_err(|e| e.with_param("feature"))?;
    let onto = find_mate(&asm, a.str("before")?).map_err(|e| e.with_param("before"))?;
    if moved == onto {
        return Ok(describe(od, tab)?.into());
    }
    let mut check = asm.clone();
    if !check.move_feature_before(moved, onto) {
        return Err(OpError::param("before", "a row of the same kind (mates among mates, connectors among connectors…)"));
    }
    let result = solve(od, tab, &SolveOptions::default())?;
    commit(od, tab, "Reorder", &result, |x| {
        x.move_feature_before(moved, onto);
    })?;
    Ok(describe(od, tab)?.into())
}
