//! Assemblies: inserting parts, mates, moving and fixing instances.

use super::{doc_field, s, strings};
use crate::error::OpError;
use crate::ops::query::{len_scale, pt, units_json};
use crate::registry::{Args, Op, OpOutput, opt, req};
use crate::{Ctx, OpenDoc, assembly as sa, doc, refs};
use glam::{DMat4, DQuat, DVec3};
use noshape_kernel::{Curve, ShapeType, Surface};
use noshape_model::assembly::eval::{AssemblyResult, SolveOptions, configured, inference_candidates};
use noshape_model::assembly::{Assembly, InstanceId, InstanceSource, Mate, MateConnectorRef, MateId, MateType, Placement};
use noshape_model::document::{TabContent, TabId};
use noshape_model::quantity_text::commit_text;
use noshape_model::reference::Reference;
use noshape_units::{Dim, ExprValue, UnitPrefs, VariableScope};
use serde_json::{Value, json};

pub(super) fn asm_field() -> crate::registry::Field {
    opt("tab", s(), "Assembly tab, by name or id. Default: the tab the window shows if it is an Assembly (tab_activate, an import), else the first Assembly.")
}

mod features;
mod more;
mod positions;
mod standard;
pub(crate) use positions::exploded_offsets;
mod structure;

const CONNECTOR_DOC: &str = "A mate connector: {\"instance\": instance id or name (a part inside a subassembly by its path, \"Sub <1> > Part 1 <1>\"), \"entity\": a face/edge/vertex id of that instance (from assembly_entities), \"inference\": where on it (center, centroid, midpoint, vertex (an edge's start), vertex_end (its end), top_axis, mid_axis, bottom_axis, origin; default: the entity's first implicit point, its centroid or center)}, or a candidate from assembly_connectors {\"instance\", \"reference\", \"align\"}, or {\"origin\": true} for the assembly origin, or {\"connector\": an assembly mate connector id or name}. Optional \"flip\": true flips that connector's primary axis, \"reorient\": 0–3 quarter turns of its secondary axis, \"move\": {\"x\", \"y\", \"z\", \"rotation_axis\": \"x\"|\"y\"|\"z\", \"rotation\"} moves it (the mate dialog's connector Move; expressions).";

pub fn ops() -> Vec<Op> {
    let connector = json!({ "type": "object" });
    vec![
        Op {
            group: "assembly",
            verb: "insert",
            summary: "Insert a part (or a whole Part Studio, or a subassembly) into an Assembly",
            description: "The Insert dialog. Inserting the same item again offsets the new instance along X so they don't overlap. `document` + `version` insert from another document at a named version (the dialog's Other documents: a part, a whole Part Studio, or an Assembly as one subassembly, \"Versioned … from other document\"); `document` + `part_number` (+ `revision`) one of its released items at the version it was released at (View released items). Returns the instance id; place it with mates or assembly_transform.",
            fields: vec![
                doc_field(),
                asm_field(),
                opt("source", s(), "Part Studio or Assembly tab (name or id) to insert from (in `document` when given); required but with `part_number`."),
                opt("part", s(), "A part of that Part Studio (`body:…` id or part name); default: the whole Part Studio."),
                opt("rigid", json!({ "type": "boolean" }), "The whole Part Studio (no `part`): true (default) as one instance (the dialog's \"Insert entire Part Studio as rigid\"); false each of its parts as an instance of its own, as the dialog does with that off; the reply lists them in `inserted`."),
                opt("sketch", s(), "A sketch of that Part Studio (feature id or name): the Insert dialog's sketches."),
                opt("configuration", json!({ "type": ["object", "string"] }), "Configuration of the source: {input id: value}, or the Insert dialog's \"default\" (Reset to default) / \"last_viewed\" (Set to last viewed: the configuration the source shows; not with `document`)."),
                opt("document", s(), "Another .noshape document to insert from (with `version`)."),
                opt("version", s(), "With `document`: the name of one of its versions (the dialog lists named versions)."),
                opt("part_number", s(), "With `document`: View released items: its released part or assembly with this part number, inserted at the version it was released at (no `source` / `part` / `version`)."),
                opt("revision", s(), "With `part_number`: the revision (default the newest released one; obsoleted ones are not offered)."),
            ],
            mutates: true,
            destructive: false,
            run: insert,
        },
        Op {
            group: "assembly",
            verb: "list",
            summary: "An assembly's instances, mates and degrees of freedom",
            description: "Solves the assembly and lists the instances (id, name, source, placement: translation in workspace units and rotation quaternion xyzw, fixed/hidden/suppressed, remaining DOF, `error` when its row is red, e.g. \"Failed to resolve instance.\"), every part occurrence with nested ones (path \"Sub <1> > Part 1 <1>\", where its Part Studio coordinates are in the assembly), the Mate features list's mates (id, name, type, ok, error message; a Replicate's or part pattern's mates are its `patterns` entry's `mates`) and the mate relations (id, name, type, mates, ratio, reverse, suppressed, ok / inactive / message).",
            fields: vec![doc_field(), asm_field()],
            mutates: false,
            destructive: false,
            run: list,
        },
        Op {
            group: "assembly",
            verb: "entities",
            summary: "An instance's faces, edges or vertices, in assembly (world) coordinates, with ids for mates",
            description: "Like query_entities for one instance: ids, surface/curve type, centroid/midpoint, normal, axis and radius, all placed where the instance is in the assembly. The same filters, in assembly coordinates: `surface`, `curve`, `normal`, `direction`, `near` (closest first) and `at` (the closest entity to each point, in order).",
            fields: vec![
                doc_field(),
                asm_field(),
                req("instance", s(), "Instance id or name; a part inside a subassembly by its path (\"Sub <1> > Part 1 <1>\"), a subassembly for all its parts."),
                req("kind", json!({ "type": "string", "enum": ["faces", "edges", "vertices"] }), "Which entities."),
                opt("surface", json!({ "type": "string" }), "Faces: only this surface type (plane, cylinder, ...)."),
                opt("curve", json!({ "type": "string", "enum": ["line", "circle", "other"] }), "Edges: only this curve type."),
                opt("normal", json!({ "type": "array", "items": { "type": "number" } }), "Faces: outward normal in assembly coordinates."),
                opt("direction", json!({ "type": "array", "items": { "type": "number" }, "minItems": 3, "maxItems": 3 }), "Edges: lines parallel to this direction (either way) or circles around it, within 1°."),
                opt("near", json!({ "type": "array", "items": { "type": ["number", "string"] }, "minItems": 3, "maxItems": 3 }), "Sort by distance from this point (assembly coordinates, workspace units)."),
                opt("at", json!({ "type": "array", "items": { "type": "array", "items": { "type": ["number", "string"] }, "minItems": 3, "maxItems": 3 }, "minItems": 1 }), "Points: the closest entity to each, in order (replaces `near` / `limit`)."),
                opt("limit", json!({ "type": "integer" }), "At most this many (default 200)."),
            ],
            mutates: false,
            destructive: false,
            run: entities,
        },
        Op {
            group: "assembly",
            verb: "connectors",
            summary: "The implicit mate connector points on an instance's face, edge or vertex",
            description: "The points Onshape offers while hovering an entity (centroid, vertices, edge midpoints, circle centers, cylinder axis ends...), each with its world position and Z axis, ready to pass as a mate connector.",
            fields: vec![doc_field(), asm_field(), req("instance", s(), "Instance id or name; a part inside a subassembly by its path (\"Sub <1> > Part 1 <1>\")."), req("entity", s(), "Face, edge or vertex id from assembly_entities.")],
            mutates: false,
            destructive: false,
            run: connectors,
        },
        Op {
            group: "assembly",
            verb: "mate",
            summary: "Add or edit a mate between mate connectors (Fastened, Revolute, Slider, Planar, Cylindrical, Pin slot, Ball, Parallel, Tangent, Width)",
            description: Box::leak(format!("The mate dialog: picks two connectors, solves the mate (the first connector's instance moves to the second, as in Onshape), and commits. {CONNECTOR_DOC} Offsets are expressions (\"5 mm\", \"90 deg\").").into_boxed_str()),
            fields: vec![
                doc_field(),
                asm_field(),
                opt("mate", s(), "Edit this existing mate (id `mate:…` or name), as its Edit… dialog: fields not given keep their values. Without it a new mate is added (`type`, `a`, `b` required)."),
                opt("type", json!({ "type": "string", "enum": MateType::ALL.iter().map(|t| mate_type_id(*t)).collect::<Vec<_>>() }), "Mate type."),
                opt("a", connector.clone(), "First connector (its instance moves). Width: the first tab connector."),
                opt("b", connector.clone(), "Second connector. Width: the first width connector. Tangent: may be left out, the mate is then made in error (\"Tangent mate needs two entities.\"), as ✓ after one pick."),
                opt("c", connector.clone(), "Width: the second width connector."),
                opt("d", connector, "Width: the second tab connector (optional)."),
                opt("name", s(), "Name (default \"Fastened 1\", ...)."),
                opt("flip_primary", json!({ "type": "boolean" }), "Flip primary axis: true flips it, as the dialog's button (Onshape's primaryAxisAlignment; default: keep the moving instance's current orientation, like the dialog)."),
                opt("reorient_secondary", json!({ "type": "integer", "minimum": 0, "maximum": 3 }), "Reorient secondary axis: quarter turns about the primary axis (the dialog's button clicks, 0-3)."),
                opt("offset", json!({ "type": "object" }), "Offset: {\"x\", \"y\", \"z\": length, \"rotation\": angle} expressions where the mate type allows them."),
                opt("rotation_axis", json!({ "type": "string", "enum": ["x", "y", "z"], "default": "x" }), "Axis of the rotation offset (a new mate's: x, as the dialog's \"Rotate about X\")."),
                opt("limits", json!({ "type": "object" }), "Limits: {\"<axis>\": {\"min\": expr, \"max\": expr}} for the mate type's axes (Revolute rz; Slider z; Cylindrical z, rz; Pin slot x, rz; Planar x, y, rz; Parallel x, y, z, rz; Ball cone)."),
                opt("tangent_propagation", json!({ "type": "boolean", "default": true }), "Tangent mates: Tangent propagation."),
                opt("solve_all", json!({ "type": "boolean" }), "Solve every mate (the dialog's Solve) instead of only moving this mate's first instance."),
                opt("reset", json!({ "type": "boolean" }), "With `mate`: the mate menu's Reset, its degrees of freedom back to 0 (\"Reset : <mate>\"; not Fastened, Tangent or Width)."),
                opt("apply_limit", json!({ "type": "object", "properties": { "axis": { "type": "string", "enum": ["rz", "x", "y", "z"] }, "end": { "type": "string", "enum": ["min", "max"] } } }), "With `mate`: the mate menu's Apply limit position ▸ Min / Max <axis> limit: the mate moved to that limit, the others as they are (\"Apply limit position : <mate>\"); `message` is live's toast (\"Min Z angle limit has been applied to Revolute 1\"). `axis` defaults to the mate's first limited one."),
            ],
            mutates: true,
            destructive: false,
            run: mate,
        },
        Op {
            group: "assembly",
            verb: "snap",
            summary: "Snap mode: move an instance's connector onto another's and fasten them",
            description: Box::leak(format!("Snap mode (Shift+S): a mate connector on each of two instances; the first one's instance moves its connector onto the second, the frames aligned (not flipped: top face onto top face sinks it in, the tops flush), (the second moves when the first is fixed and it isn't), and a Fastened mate joins them. One edit (\"Insert : Fastened (snap)\"). Refused as the app refuses: the same instance, both instances fixed. {CONNECTOR_DOC}").into_boxed_str()),
            fields: vec![doc_field(), asm_field(), req("a", json!({ "type": "object" }), "The connector on the instance to move."), req("b", json!({ "type": "object" }), "The connector to snap onto.")],
            mutates: true,
            destructive: false,
            run: snap,
        },
        Op {
            group: "assembly",
            verb: "transform",
            summary: "Move an instance to a placement",
            description: "Sets the instance's translation (workspace units) and optional rotation (axis + angle) as when dragging it or using Transform; mates then pull mated instances.",
            fields: vec![
                doc_field(),
                asm_field(),
                req("instance", s(), "Instance id or name; an instance of a flexible subassembly instance by its path, \"Sub <1> > Part 1 <1>\", at any depth through flexible subassemblies (placed in this assembly, one place per occurrence, the subassemblies untouched)."),
                req("translation", json!({ "type": "array", "items": { "type": ["number", "string"] }, "minItems": 3, "maxItems": 3 }), "[x, y, z]."),
                opt("axis", json!({ "type": "array", "items": { "type": "number" }, "minItems": 3, "maxItems": 3 }), "Rotation axis."),
                opt("angle", json!({ "type": ["number", "string"] }), "Rotation angle (\"90 deg\")."),
                opt("also", json!({ "type": "array", "items": { "type": "object", "properties": { "instance": { "type": "string" }, "translation": { "type": "array", "items": { "type": ["number", "string"] }, "minItems": 3, "maxItems": 3 }, "axis": { "type": "array", "items": { "type": "number" }, "minItems": 3, "maxItems": 3 }, "angle": { "type": ["number", "string"] } }, "required": ["instance", "translation"] } }), "More instances moved in the same edit and solved once, as live's occurrence transforms of several: a flexible subassembly's instances placed together, its mates not pulling one back toward the others' old places."),
            ],
            mutates: true,
            destructive: false,
            run: transform,
        },
        Op {
            group: "assembly",
            verb: "set_state",
            summary: "Fix/unfix, hide/show or suppress/unsuppress instances",
            description: "",
            fields: vec![
                doc_field(),
                asm_field(),
                req("instances", strings(), "Instance ids or names; an instance inside a subassembly instance by its path, \"Sub <1>/Part 1 <1>\" (fixed and hidden only: kept on this assembly)."),
                opt("fixed", json!({ "type": "boolean" }), "Fix or unfix."),
                opt("hidden", json!({ "type": "boolean" }), "Hide or show."),
                opt("suppressed", json!({ "type": "boolean" }), "Suppress or unsuppress."),
                opt("state", json!({ "type": "string", "enum": ["fixed", "unfixed", "hidden", "shown", "suppressed", "unsuppressed"] }), "One of the above by name (instead of its boolean)."),
            ],
            mutates: true,
            destructive: false,
            run: set_state,
        },
        Op {
            group: "assembly",
            verb: "delete",
            summary: "Delete instances, mates or other assembly features",
            description: "",
            fields: vec![doc_field(), asm_field(), opt("instances", strings(), "Instance ids or names."), opt("mates", strings(), "Mate, relation, group, mate connector or pattern ids or names (a pattern takes its instances with it).")],
            mutates: true,
            destructive: true,
            run: delete,
        },
    ]
    .into_iter()
    .chain(more::ops())
    .chain(features::ops())
    .chain(positions::ops())
    .chain(structure::ops())
    .chain(standard::ops())
    .collect()
}

fn mate_type_id(t: MateType) -> String {
    format!("{t:?}").to_lowercase()
}

fn is_assembly(c: &TabContent) -> bool {
    matches!(c, TabContent::Assembly(_))
}

pub(super) fn target<'a>(ctx: &'a mut Ctx, a: &Args) -> Result<(&'a mut OpenDoc, TabId), OpError> {
    let od = ctx.doc(a.opt_str("doc")?)?;
    let tab = od.tab_of_kind(a.opt_str("tab")?, "Assembly", is_assembly)?;
    Ok((od, tab))
}

pub(super) fn assembly(od: &OpenDoc, tab: TabId) -> Result<&Assembly, OpError> {
    match od.doc().tab(tab).map(|t| &t.content) {
        Some(TabContent::Assembly(a)) => Ok(a),
        _ => Err(OpError::param("tab", "not an Assembly")),
    }
}

/// The document and Assembly tab a call names.
pub(crate) fn asm_target<'a>(ctx: &'a mut Ctx, a: &Args) -> Result<(&'a mut OpenDoc, TabId), OpError> {
    target(ctx, a)
}

/// Solve assembly `asm` (tab `tab`) in its current configuration.
pub(crate) fn solve_assembly(od: &mut OpenDoc, tab: TabId, asm: &Assembly, opts: &SolveOptions) -> AssemblyResult {
    let eff = configured(od.doc(), asm, &super::configuration::asm::values(od, tab, asm)).into_owned();
    od.evaluate_assembly(&eff, opts)
}

/// Assembly `asm` as its window shows it: solved, with the window's active
/// exploded view (view_display `exploded_view`) applied.
pub(crate) fn shown_assembly(od: &mut OpenDoc, tab: TabId, asm: &Assembly) -> AssemblyResult {
    let mut r = solve_assembly(od, tab, asm, &Default::default());
    let shown = od.window.display.get(&tab).and_then(|d| d.explode.clone());
    if let Some((ev, e)) = shown.and_then(|e| Some((asm.exploded_views.iter().find(|v| v.name == e.view)?, e))) {
        let solved = r.solved.clone();
        r.apply_placements_progress(solved, Some((ev, e.progress.map_or(f64::INFINITY, |p| p as f64))));
    }
    r
}

/// What Zoom to fit frames in an assembly: its shown instances.
pub(crate) fn fit_box(asm: &Assembly, r: &AssemblyResult) -> Option<(glam::DVec3, glam::DVec3)> {
    asm.instances.iter().filter(|i| !i.hidden).filter_map(|i| r.instance_bounds(i.id)).fold(None, |acc, (l, h)| Some(acc.map_or((l, h), |(x, y): (glam::DVec3, glam::DVec3)| (x.min(l), y.max(h)))))
}

/// Assembly `tab` in its chosen configuration.
fn configured_assembly(od: &OpenDoc, tab: TabId) -> Result<Assembly, OpError> {
    let a = assembly(od, tab)?;
    Ok(configured(od.doc(), a, &super::configuration::asm::values(od, tab, a)).into_owned())
}

/// Solve the assembly in its default configuration.
fn solve(od: &mut OpenDoc, tab: TabId, opts: &SolveOptions) -> Result<AssemblyResult, OpError> {
    let asm = configured_assembly(od, tab)?;
    Ok(od.evaluate_assembly(&asm, opts))
}

/// Assembly `tab` in its chosen configuration, and its solution.
pub(super) fn solved(od: &mut OpenDoc, tab: TabId) -> Result<(Assembly, AssemblyResult), OpError> {
    let asm = configured_assembly(od, tab)?;
    let r = od.evaluate_assembly(&asm, &SolveOptions::default());
    Ok((asm, r))
}

/// Commit an assembly edit the way the view does: fold in the latest
/// solved placements (`result`), then apply `f`.
pub(crate) fn commit<R>(od: &mut OpenDoc, tab: TabId, desc: &str, result: &AssemblyResult, f: impl FnOnce(&mut Assembly) -> R) -> Result<R, OpError> {
    let r = od.session.edit_tab(tab, desc, |c| match c {
        TabContent::Assembly(a) => {
            sa::fold_solved(a, result);
            Some(f(a))
        }
        _ => None,
    })?;
    r.flatten().ok_or_else(|| OpError::param("tab", "not an Assembly"))
}

pub(crate) fn find_instance(a: &Assembly, key: &str, field: &str) -> Result<InstanceId, OpError> {
    let k = key.trim();
    let by_id = k.strip_prefix("inst:").unwrap_or(k).parse::<u64>().ok().map(InstanceId);
    a.instances
        .iter()
        .find(|i| Some(i.id) == by_id)
        .or_else(|| a.instances.iter().find(|i| i.name == k || i.name.eq_ignore_ascii_case(k)))
        .map(|i| i.id)
        .ok_or_else(|| OpError::not_found(format!("no instance `{key}`; instances: {}", a.instances.iter().map(|i| format!("{} (inst:{})", i.name, i.id.0)).collect::<Vec<_>>().join(", "))).with_param(field))
}

fn find_mate(a: &Assembly, key: &str) -> Result<MateId, OpError> {
    let k = key.trim();
    let by_id = k.strip_prefix("mate:").unwrap_or(k).parse::<u64>().ok().map(MateId);
    a.mates
        .iter()
        .find(|m| Some(m.id) == by_id || m.name == k)
        .map(|m| m.id)
        .or_else(|| a.relations.iter().find(|r| Some(r.id) == by_id || r.name == k).map(|r| r.id))
        .or_else(|| more::find_feature(a, k))
        .or_else(|| structure::find_folder(a, k))
        .ok_or_else(|| OpError::not_found(format!("no mate `{key}`")).with_param("mates"))
}

fn source_json(s: &InstanceSource, d: &noshape_model::Document) -> Value {
    let tab = |t: &TabId| d.tab(*t).map(|x| x.name.clone()).unwrap_or_else(|| t.to_string());
    match s {
        InstanceSource::Part { studio, body, .. } => json!({ "part_studio": tab(studio), "part": refs::body_id(body) }),
        InstanceSource::PartStudio { studio, .. } => json!({ "part_studio": tab(studio) }),
        InstanceSource::Assembly { assembly, .. } => json!({ "assembly": tab(assembly) }),
        InstanceSource::Sketch { studio, sketch, .. } => json!({ "part_studio": tab(studio), "sketch": sketch.to_string() }),
        InstanceSource::Standard { spec } => json!({ "standard_content": spec.part_name() }),
        // A version of this or another document (Change to version).
        InstanceSource::External { key, body, .. } if crate::derived::ExternalRef::parse(key).is_some() => {
            let r = crate::derived::ExternalRef::parse(key).expect("checked");
            let mut v = json!({ "document": r.path.file_name().map(|f| f.to_string_lossy().to_string()), "microversion": r.microversion.to_string(), "tab": r.tab });
            if let Some(b) = body {
                v["part"] = json!(refs::body_id(b));
            }
            json!({ "version_of": v })
        }
        other => json!({ "other": format!("{other:?}").chars().take(80).collect::<String>() }),
    }
}

fn describe(od: &mut OpenDoc, tab: TabId) -> Result<Value, OpError> {
    let units = od.doc().settings.units;
    let k = len_scale(&units);
    let r = solve(od, tab, &SolveOptions::default())?;
    let a = assembly(od, tab)?;
    // As the active configuration makes it: suppression, and a configured pattern's copies (live 2209).
    let eff = configured(od.doc(), a, &super::configuration::asm::values(od, tab, a)).into_owned();
    let instances: Vec<Value> = eff
        .instances
        .iter()
        .map(|i| {
            let p = r.solved.placement(i.id).unwrap_or(i.placement);
            let mut v = json!({
                "id": format!("inst:{}", i.id.0),
                "name": i.name,
                "source": source_json(&i.source, od.doc()),
                "translation": pt(DVec3::from(p.translation), k),
                "rotation": p.rotation,
                "fixed": i.fixed,
                "hidden": i.hidden,
                "suppressed": eff.instance(i.id).map_or(i.suppressed, |e| e.suppressed),
                "dof": r.solved.instance_dof.get(&i.id),
            });
            instance_extras(&mut v, i);
            // A lock by its position's name now (none left of it: what it was).
            if let noshape_model::assembly::SubassemblyLock::Named(key) = &i.lock
                && let Some(p) = positions::positions_of(od, a, &r, i.id).into_iter().find(|p| p.key() == key.as_str())
            {
                v["lock"] = json!(p.name);
            }
            // The row's red error (live dm-1120: "Failed to resolve instance." after a configuration without its part).
            if let Some(e) = r.nodes.iter().find(|n| n.path == [i.id]).and_then(|n| n.error.as_deref()) {
                // (A copy its mates pull off its pattern: the red row has no text in live, the pattern's says why.)
                let pattern = || eff.patterns.iter().find(|p| p.generated.iter().any(|g| g.instance == i.id) && r.pattern_errors.iter().any(|(id, _)| *id == p.id));
                let why = e.is_empty().then(pattern).flatten().and_then(|p| r.pattern_errors.iter().find(|(id, _)| *id == p.id).map(|(_, why)| format!("{}: {why}", p.name)));
                v["error"] = json!(why.as_deref().unwrap_or(e));
            }
            if a.pinned_references.contains(&i.id) {
                v["reference_pinned"] = json!(true);
            }
            v
        })
        .collect();
    let mate_json = |m: &Mate| {
        let st = r.mates.iter().find(|s| s.id == m.id);
        let mut v = json!({ "id": format!("mate:{}", m.id.0), "name": m.name, "type": mate_type_id(m.mate_type), "a": format!("inst:{}", m.a.instance.0), "b": format!("inst:{}", m.b.instance.0), "ok": st.map(|s| s.ok), "message": st.and_then(|s| s.message.clone()), "suppressed": m.suppressed, "hidden": m.hidden });
        // The dialog's settings (as assembly_mate takes them).
        v["flip_primary"] = json!(m.flip_primary == (m.mate_type == MateType::Tangent));
        if m.reorient_secondary != 0 {
            v["reorient_secondary"] = json!(m.reorient_secondary);
        }
        let mut off = serde_json::Map::new();
        for (k, e) in [("x", &m.offset_x), ("y", &m.offset_y), ("z", &m.offset_z), ("rotation", &m.rotation)] {
            if let Some(e) = e {
                off.insert(k.into(), json!(e.text));
            }
        }
        if !off.is_empty() {
            v["offset"] = Value::Object(off);
            v["rotation_axis"] = json!(["x", "y", "z"].get(m.rotation_axis as usize).copied().unwrap_or("z"));
        }
        if !m.limits.is_empty() {
            v["limits"] = m.limits.iter().map(|(k, l)| (k.clone(), json!({ "min": l.min.as_ref().map(|e| e.text.clone()), "max": l.max.as_ref().map(|e| e.text.clone()) }))).collect::<serde_json::Map<_, _>>().into();
        }
        if m.mate_type == MateType::Tangent {
            v["tangent_propagation"] = json!(m.tangent_propagation);
        }
        v
    };
    // As the Mate features list (live asm-audit-1126 mb11): a Replicate's or part pattern's mates are listed under it,
    // not at the top.
    let mates: Vec<Value> = a.mates.iter().filter(|m| a.mate_generated_by(m.id).is_none()).map(mate_json).collect();
    let mut patterns = more::patterns_json(a);
    for (v, p) in patterns.iter_mut().zip(&a.patterns) {
        let made: Vec<Value> = a.pattern_mates(p).map(mate_json).collect();
        if !made.is_empty() {
            v["mates"] = json!(made);
        }
    }
    let (named_positions, exploded_views) = positions::json(a);
    // Every part occurrence, nested ones too, where it is in the assembly (Onshape's occurrences): its path's names
    // ("Sub <1> > Part 1 <1>"), its Part Studio coordinates' place.
    let mut seen: std::collections::HashSet<&[InstanceId]> = std::collections::HashSet::new();
    let occurrences: Vec<Value> = r
        .occurrences
        .iter()
        .filter(|o| seen.insert(&o.path))
        .map(|o| {
            let names: Vec<String> = (1..=o.path.len()).map(|n| r.node(&o.path[..n]).map(|x| x.name.clone()).unwrap_or_default()).collect();
            let (_, rot, t) = o.transform.to_scale_rotation_translation();
            json!({ "path": names.join(" > "), "translation": pt(t, k), "rotation": [rot.x, rot.y, rot.z, rot.w], "hidden": o.hidden })
        })
        .collect();
    Ok(json!({ "units": units_json(&units), "instances": instances, "occurrences": occurrences, "mates": mates, "relations": features::relations_json(a, &r), "folders": structure::folders_json(a), "patterns": patterns, "named_positions": named_positions, "exploded_views": exploded_views, "dof": r.solved.dof, "converged": r.solved.converged }))
}

/// An instance's menu settings, when not the defaults.
fn instance_extras(v: &mut Value, i: &noshape_model::assembly::Instance) {
    let config = match &i.source {
        InstanceSource::Part { config, .. } | InstanceSource::PartStudio { config, .. } | InstanceSource::Assembly { config, .. } | InstanceSource::MirroredPart { config, .. } | InstanceSource::Sketch { config, .. } | InstanceSource::External { config, .. } => Some(config),
        _ => None,
    };
    if let Some(c) = config.filter(|c| !c.is_empty()) {
        v["configuration"] = json!(c.0);
    }
    if crate::assembly::is_whole_part_studio(&i.source) {
        v["contents"] = json!(i.contents);
    }
    match &i.lock {
        noshape_model::assembly::SubassemblyLock::Flexible => {}
        noshape_model::assembly::SubassemblyLock::Current => v["lock"] = json!("current"),
        noshape_model::assembly::SubassemblyLock::Named(n) => v["lock"] = json!(n),
    }
    if i.best_tessellation {
        v["best_tessellation"] = json!(true);
    }
    if let Some(r) = &i.reference_designator {
        v["reference_designator"] = json!(r);
    }
    if let Some(e) = &i.unsuppressed_if {
        v["unsuppressed_if"] = json!(e);
    }
}

fn insert(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    match (a.opt_str("document")?, a.opt_str("version")?) {
        (Some(_), _) if a.get("rigid").is_some() => return Err(OpError::param("rigid", "for a Part Studio of this document (no `document`)")),
        (Some(document), _) => return insert_external(ctx, a, document),
        (None, Some(_)) => return Err(OpError::param("document", "required with `version`")),
        (None, None) if a.get("part_number").is_some() => return Err(OpError::param("document", "required with `part_number`")),
        (None, None) => {}
    }
    let (od, tab) = target(ctx, a)?;
    let src = doc::find_tab(od.doc(), a.str("source")?).map_err(|e| e.with_param("source"))?;
    // The Insert dialog's configuration menu: Reset to default / Set to last viewed (the source's chosen one).
    let config = match a.get("configuration") {
        Some(Value::String(s)) if s == "default" => Default::default(),
        Some(Value::String(s)) if s == "last_viewed" => od.last_viewed_config(src).unwrap_or_default(),
        Some(Value::String(_)) => return Err(OpError::param("configuration", "{input id: value}, \"default\" or \"last_viewed\"")),
        _ => super::source_config_arg(od, src, a)?,
    };
    let src_name = od.doc().tab(src).map(|t| t.name.clone()).unwrap_or_default();
    let result = solve(od, tab, &SolveOptions::default())?;
    let id = match &od.doc().tab(src).map(|t| &t.content) {
        Some(TabContent::PartStudio(ps)) if a.get("sketch").is_some() => {
            if a.get("part").is_some() {
                return Err(OpError::param("sketch", "give `part` or `sketch`, not both"));
            }
            let sk = super::feature_arg(ps, a, "sketch")?;
            let f = ps.feature(sk).filter(|f| f.type_id == "sketch").ok_or_else(|| OpError::param("sketch", "not a sketch"))?;
            let name = f.name.clone();
            commit(od, tab, &format!("Insert : {name}"), &result, |asm| sa::insert_sketch(asm, src, sk, &name, config))?
        }
        Some(TabContent::PartStudio(_)) if !a.bool_or("rigid", true)? => {
            if a.get("part").is_some() {
                return Err(OpError::param("rigid", "for a whole Part Studio, without `part`"));
            }
            use noshape_model::display::BodyKind;
            let r = od.regenerate(src, Some(&config))?;
            let parts: Vec<sa::CatalogPart> = r.display.bodies.iter().filter(|b| matches!(b.kind, BodyKind::Solid | BodyKind::Surface)).map(|b| (b.id.clone(), b.name.clone(), b.bounds)).collect();
            if parts.is_empty() {
                return Err(OpError::param("source", "that Part Studio has no parts"));
            }
            let desc = sa::insert_description(&src_name, parts.last());
            let ids = commit(od, tab, &desc, &result, |asm| sa::insert_studio_parts(asm, src, &src_name, parts, config))?;
            let mut v = describe(od, tab)?;
            v["inserted"] = json!(ids.iter().map(|i| format!("inst:{}", i.0)).collect::<Vec<_>>());
            return Ok(v.into());
        }
        Some(TabContent::PartStudio(_)) => {
            let part = match a.opt_str("part")? {
                Some(p) => {
                    let r = od.regenerate(src, Some(&config))?;
                    let b = r.display.bodies.iter().find(|b| matches!(refs::parse_str(p), Some(Reference::Body(id)) if id == b.id) || b.name == p).ok_or_else(|| OpError::param("part", &format!("no part `{p}` in the source Part Studio; its parts: {}", r.display.bodies.iter().map(|b| format!("{} ({})", b.name, crate::refs::body_id(&b.id))).collect::<Vec<_>>().join(", "))))?;
                    Some((b.id.clone(), b.name.clone(), b.bounds))
                }
                None => None,
            };
            let desc = sa::insert_description(&src_name, part.as_ref());
            commit(od, tab, &desc, &result, |asm| sa::insert_part(asm, src, &src_name, part, config))?
        }
        Some(TabContent::Assembly(_)) if !sa::contains_assembly(od.doc(), src, tab, 0) => commit(od, tab, &format!("Insert : {src_name}"), &result, |asm| {
            let id = InstanceId(asm.next_id());
            let name = asm.next_instance_name(&src_name);
            asm.instances.push(noshape_model::assembly::Instance::new(id, name, InstanceSource::Assembly { assembly: src, config }, Placement::default()));
            id
        })?,
        Some(TabContent::Assembly(_)) => return Err(OpError::param("source", "that assembly contains this one")),
        _ => return Err(OpError::param("source", "a Part Studio or another Assembly")),
    };
    let mut v = describe(od, tab)?;
    v["instance"] = json!(format!("inst:{}", id.0));
    v["name"] = json!(assembly(od, tab)?.instance(id).map(|i| i.name.clone()));
    Ok(v.into())
}

/// Insert › Other documents: a part or Part Studio of another document, or
/// its Assembly as one subassembly, pinned to a named version or to a
/// released item's version.
fn insert_external(ctx: &mut Ctx, a: &Args, document: &str) -> Result<OpOutput, OpError> {
    let (source, label, item) = features::external_source(a, document)?;
    let (od, tab) = target(ctx, a)?;
    let result = solve(od, tab, &SolveOptions::default())?;
    let id = commit(od, tab, &format!("Insert : {item} (other document)"), &result, |asm| {
        let id = InstanceId(asm.next_id());
        let name = asm.next_instance_name(&label);
        asm.instances.push(noshape_model::assembly::Instance::new(id, name, source, Placement::default()));
        id
    })?;
    let mut v = describe(od, tab)?;
    v["instance"] = json!(format!("inst:{}", id.0));
    v["name"] = json!(assembly(od, tab)?.instance(id).map(|i| i.name.clone()));
    Ok(v.into())
}

fn list(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let (od, tab) = target(ctx, a)?;
    Ok(describe(od, tab)?.into())
}

/// A face's normal in the assembly (View normal to on a face): `v` is
/// {"instance", "entity": a face id} as assembly_mate takes.
pub(crate) fn face_normal(od: &mut OpenDoc, tab: TabId, v: &Value) -> Result<DVec3, OpError> {
    use noshape_model::reference::Inference;
    let asm = assembly(od, tab)?.clone();
    let units = od.doc().settings.units;
    let c = parse_connector(&asm, od, tab, v, "refs[0]")?;
    let r = solve(od, tab, &SolveOptions::default())?;
    let o = occurrence(&r, c.instance).ok_or_else(|| OpError::param("refs[0].instance", "an instance with a part"))?;
    let at = match &c.reference {
        Reference::Implicit { .. } => c.reference.clone(),
        f => Reference::Implicit { on: Box::new(f.clone()), inference: Inference::Centroid },
    };
    let f = noshape_model::assembly::eval::resolve_connector_in(&o.context, Some(&o.body), &at, &units).ok_or_else(|| OpError::param("refs[0].entity", "a planar face of the instance"))?;
    Ok(noshape_model::assembly::eval::matrix_frame(&o.transform).mul(&f).z())
}

fn occurrence(r: &AssemblyResult, inst: InstanceId) -> Option<&noshape_model::assembly::eval::PartOccurrence> {
    r.occurrences.iter().find(|o| o.path.first() == Some(&inst))
}

/// An entity assembly_entities lists: its point in the assembly, its JSON,
/// and (for `at`) its shape with the instance's placement.
type Listed = (DVec3, Value, Option<(noshape_kernel::Shape, DMat4)>);

fn entities(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let (od, tab) = target(ctx, a)?;
    let units = od.doc().settings.units;
    let k = len_scale(&units);
    let under = find_occurrence(od.doc(), assembly(od, tab)?, a.str("instance")?, "instance")?;
    // As given back: a nested occurrence by its path, as assembly_mate takes it.
    let shown = if under.len() > 1 { a.str("instance")?.to_string() } else { format!("inst:{}", under[0].0) };
    let r = solve(od, tab, &SolveOptions::default())?;
    let kind = a.str("kind")?;
    let surface = a.opt_str("surface")?;
    let normal = a.opt_array("normal")?.map(|n| DVec3::new(n.first().and_then(Value::as_f64).unwrap_or(0.0), n.get(1).and_then(Value::as_f64).unwrap_or(0.0), n.get(2).and_then(Value::as_f64).unwrap_or(0.0)).normalize_or_zero());
    let limit = a.opt_u64("limit")?.unwrap_or(200) as usize;
    let curve = a.opt_str("curve")?;
    let point = |key: &'static str, x: &Value| -> Result<DVec3, OpError> {
        let c = x.as_array().filter(|c| c.len() == 3).ok_or_else(|| OpError::param(key, "three coordinates"))?;
        let v: Vec<f64> = c.iter().map(|x| crate::ops::sketch::length_value(x, &units).map(|m| m * k)).collect::<Result<_, _>>().map_err(|e| e.with_param(key))?;
        Ok(DVec3::new(v[0], v[1], v[2]) / k)
    };
    let near = a.get("near").map(|x| point("near", x)).transpose()?;
    let at: Option<Vec<DVec3>> = a.opt_array("at")?.map(|ps| ps.iter().map(|x| point("at", x)).collect::<Result<_, _>>()).transpose()?;
    let direction = match a.opt_array("direction")? {
        Some(n) => {
            let v: Vec<f64> = n.iter().filter_map(Value::as_f64).collect();
            if v.len() != 3 || DVec3::new(v[0], v[1], v[2]).length() == 0.0 {
                return Err(OpError::param("direction", "three numbers, not all 0"));
            }
            Some(DVec3::new(v[0], v[1], v[2]).normalize())
        }
        None => None,
    };
    let parallel = |d: DVec3| direction.is_none_or(|w| d.length() > 0.0 && d.angle_between(w).min(d.angle_between(-w)) < 1f64.to_radians());
    let mut out: Vec<Listed> = Vec::new();
    for o in r.occurrences.iter().filter(|o| o.path.starts_with(&under)) {
        let Some(body) = o.context.body(&o.body) else { continue };
        let m: DMat4 = o.transform;
        match kind {
            "faces" => {
                for (i, name) in body.faces.iter().enumerate() {
                    let Ok(f) = body.shape.sub_shape(ShapeType::Face, i) else { continue };
                    let st = f.face_surface().ok();
                    let sname = match &st {
                        Some(Surface::Plane(_)) => "plane",
                        Some(Surface::Cylinder { .. }) => "cylinder",
                        Some(Surface::Cone { .. }) => "cone",
                        Some(Surface::Sphere { .. }) => "sphere",
                        Some(Surface::Torus { .. }) => "torus",
                        _ => "other",
                    };
                    if surface.is_some_and(|s| s != sname) {
                        continue;
                    }
                    let n = f.face_plane().ok().flatten().map(|p| m.transform_vector3(p.normal).normalize());
                    if let Some(want) = normal
                        && !n.is_some_and(|n| n.angle_between(want) < 1f64.to_radians())
                    {
                        continue;
                    }
                    let mut v = json!({ "id": refs::to_id(&Reference::Face((**name).clone())), "surface": sname, "centroid": pt(m.transform_point3(f.centroid().unwrap_or_default()), k) });
                    if let Some(n) = n {
                        v["normal"] = json!([n.x, n.y, n.z]);
                    }
                    if let Some(Surface::Cylinder { origin, axis, radius, .. }) = st {
                        let d = m.transform_vector3(axis);
                        v["axis"] = json!({ "origin": pt(m.transform_point3(origin), k), "direction": [d.x, d.y, d.z] });
                        v["radius"] = json!(radius * k);
                    }
                    if let Ok(ar) = f.area() {
                        v["area"] = json!(ar * k * k);
                    }
                    let c = m.transform_point3(f.centroid().unwrap_or_default());
                    out.push((c, v, at.is_some().then(|| (f.clone(), m))));
                }
            }
            "edges" => {
                // Onshape's edges only (no seams or degenerated edges).
                let shown = body.shape.shown_topology().unwrap_or_default();
                for (i, name) in body.edges.iter().enumerate() {
                    if !shown.edges.get(i).copied().unwrap_or(true) {
                        continue;
                    }
                    let Ok(e) = body.shape.sub_shape(ShapeType::Edge, i) else { continue };
                    let Ok(info) = e.edge_info() else { continue };
                    let mid = noshape_kernel::linear_properties(&e).map(|p| p.center).unwrap_or((info.start + info.end) * 0.5);
                    let mut v = json!({ "id": refs::to_id(&Reference::Edge((**name).clone())), "length": info.length * k, "midpoint": pt(m.transform_point3(mid), k) });
                    let along = match info.curve {
                        Curve::Circle { center, radius, axis, .. } => {
                            v["curve"] = json!("circle");
                            v["center"] = pt(m.transform_point3(center), k);
                            v["radius"] = json!(radius * k);
                            m.transform_vector3(axis)
                        }
                        Curve::Line { direction, .. } => {
                            v["curve"] = json!("line");
                            let d = m.transform_vector3(direction);
                            v["direction"] = json!([d.x, d.y, d.z]);
                            d
                        }
                        _ => {
                            v["curve"] = json!("other");
                            DVec3::ZERO
                        }
                    };
                    if curve.is_some_and(|c| v["curve"] != c) || !parallel(along) {
                        continue;
                    }
                    out.push((m.transform_point3(mid), v, at.is_some().then(|| (e.clone(), m))));
                }
            }
            "vertices" => {
                // Onshape's vertices only (none at seam ends or on full circles).
                let shown = body.shape.shown_topology().unwrap_or_default();
                for (i, name) in body.vertices.iter().enumerate() {
                    if !shown.vertices.get(i).copied().unwrap_or(true) {
                        continue;
                    }
                    let Ok(p) = body.shape.sub_shape(ShapeType::Vertex, i).and_then(|x| x.vertex_point()) else { continue };
                    out.push((m.transform_point3(p), json!({ "id": refs::to_id(&Reference::Vertex((**name).clone())), "position": pt(m.transform_point3(p), k) }), None));
                }
            }
            _ => return Err(OpError::param("kind", "faces, edges or vertices")),
        }
    }
    if out.is_empty() && !r.occurrences.iter().any(|o| o.path.starts_with(&under)) {
        return Err(OpError::invalid("the instance has no parts (suppressed or failed?)").with_param("instance"));
    }
    if let Some(points) = at {
        // As query_entities: the entity closest to each point, then the
        // closer centroid / midpoint.
        let mut list = Vec::new();
        for p in &points {
            let gap = |x: &Listed| match &x.2 {
                Some((sh, m)) => noshape_kernel::make_vertex(m.inverse().transform_point3(*p)).and_then(|v| noshape_kernel::distance(sh, &v)).map(|d| d.distance).unwrap_or(f64::INFINITY),
                None => x.0.distance(*p),
            };
            let best = out.iter().map(|x| ((gap(x) / 1e-7).round(), x.0.distance(*p), x)).min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
            list.push(best.map(|(_, _, x)| x.1.clone()).unwrap_or(Value::Null));
        }
        return Ok(json!({ "units": units_json(&units), "instance": shown, "count": list.len(), kind: list }).into());
    }
    if let Some(p) = near {
        out.sort_by(|x, y| x.0.distance(p).total_cmp(&y.0.distance(p)));
    }
    let n = out.len();
    let out: Vec<Value> = out.into_iter().take(limit).map(|x| x.1).collect();
    Ok(json!({ "units": units_json(&units), "instance": shown, "count": n, kind: out }).into())
}

fn connectors(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let (od, tab) = target(ctx, a)?;
    let units = od.doc().settings.units;
    let k = len_scale(&units);
    let key = a.str("instance")?;
    let path = find_occurrence(od.doc(), assembly(od, tab)?, key, "instance")?;
    let on = refs::parse(a.get("entity").expect("required")).map_err(|e| e.with_param("entity"))?;
    let r = solve(od, tab, &SolveOptions::default())?;
    let o = r.occurrences.iter().find(|o| o.path.starts_with(&path)).ok_or_else(|| OpError::param("instance", "the instance has no parts"))?;
    // The instance as assembly_mate takes it back: a nested part by its path.
    let instance = if path.len() > 1 { key.to_string() } else { format!("inst:{}", path[0].0) };
    let cands = inference_candidates(&o.context, Some(&o.body), &on, &units);
    let out: Vec<Value> = cands
        .iter()
        .map(|c| {
            let mc = c.connector(&o.path);
            let mut v = json!({ "instance": instance, "reference": refs::to_id(&c.reference) });
            if let Some(al) = &c.align {
                v["align"] = json!(refs::to_id(al));
            }
            if let Some(f) = r.connector_world(&mc, &units) {
                v["position"] = pt(f.origin, k);
                let z = f.z();
                v["z"] = json!([z.x, z.y, z.z]);
            }
            v
        })
        .collect();
    Ok(json!({ "units": units_json(&units), "connectors": out }).into())
}

/// A mate connector argument.
fn parse_connector(a: &Assembly, od: &OpenDoc, tab: TabId, v: &Value, field: &str) -> Result<MateConnectorRef, OpError> {
    let _ = tab;
    let o = v.as_object().ok_or_else(|| OpError::param(field, CONNECTOR_DOC))?;
    let mut c = if o.get("origin").and_then(Value::as_bool) == Some(true) {
        MateConnectorRef::origin()
    } else if let Some(k) = o.get("connector").and_then(Value::as_str) {
        // An assembly mate connector (assembly_mate_connector).
        let mc = a.connectors.iter().find(|c| c.name == k || format!("mc:{}", c.id.0) == k || c.id.0.to_string() == k).ok_or_else(|| OpError::not_found(format!("no assembly mate connector `{k}`")).with_param(format!("{field}.connector")))?;
        MateConnectorRef::assembly_connector(mc.id, mc.owner())
    } else {
        let path = find_occurrence(od.doc(), a, o.get("instance").and_then(Value::as_str).ok_or_else(|| OpError::param(&format!("{field}.instance"), "instance id or name"))?, &format!("{field}.instance"))?;
        let reference = match (o.get("reference"), o.get("entity")) {
            (Some(r), _) => refs::parse(r).map_err(|e| e.with_param(format!("{field}.reference")))?,
            (None, Some(e)) => {
                let on = refs::parse(e).map_err(|e| e.with_param(format!("{field}.entity")))?;
                match o.get("inference").and_then(Value::as_str) {
                    Some(name) => {
                        let inf = refs::INFERENCES.iter().find(|i| refs::to_id(&Reference::Implicit { on: Box::new(Reference::Origin), inference: **i }).split(':').nth(1) == Some(name)).copied().ok_or_else(|| OpError::param(&format!("{field}.inference"), "center, centroid, midpoint, vertex, vertex_end, top_axis, mid_axis, bottom_axis or origin"))?;
                        Reference::Implicit { on: Box::new(on), inference: inf }
                    }
                    None => on,
                }
            }
            _ => return Err(OpError::param(field, "give `entity` (with optional `inference`) or `reference`")),
        };
        let mut c = MateConnectorRef::on(path[0], path[1..].to_vec(), reference);
        if let Some(al) = o.get("align") {
            c.align = Some(Box::new(refs::parse(al).map_err(|e| e.with_param(format!("{field}.align")))?));
        }
        c
    };
    if o.get("flip").and_then(Value::as_bool) == Some(true) {
        c.flip = true;
    }
    // The mate dialog's connector Reorient secondary axis (quarter turns) and Move (an implicit connector's offset).
    if let Some(q) = o.get("reorient") {
        c.rotate_quarters = q.as_u64().filter(|q| *q < 4).ok_or_else(|| OpError::param(&format!("{field}.reorient"), "0 to 3 quarter turns"))? as u8;
    }
    if let Some(m) = o.get("move") {
        let m = m.as_object().ok_or_else(|| OpError::param(&format!("{field}.move"), "{\"x\", \"y\", \"z\", \"rotation_axis\", \"rotation\"}"))?;
        let (units, vars) = (od.doc().settings.units, noshape_model::assembly::eval::assembly_variables(od.doc(), a));
        let text = |k: &str, dim| expr(m, k, dim, &units, &vars);
        let rotation_axis = match m.get("rotation_axis").and_then(Value::as_str) {
            None | Some("z") => 2,
            Some("x") => 0,
            Some("y") => 1,
            Some(_) => return Err(OpError::param(&format!("{field}.move.rotation_axis"), "x, y or z")),
        };
        c.moved = Some(Box::new(noshape_model::assembly::ConnectorMove { translation: [text("x", Dim::LENGTH), text("y", Dim::LENGTH), text("z", Dim::LENGTH)], rotation_axis, rotation: text("rotation", Dim::ANGLE), off: false }));
    }
    Ok(c)
}

/// A bare entity on an instance stands for its first implicit point (the
/// one the dialog highlights first), unless it is already a connector.
fn resolve_entity(r: &AssemblyResult, c: MateConnectorRef, units: &UnitPrefs) -> MateConnectorRef {
    if c.connector.is_some() || c.instance == InstanceId::ORIGIN || matches!(c.reference, Reference::Implicit { .. } | Reference::MateConnector { .. }) {
        return c;
    }
    let full: Vec<InstanceId> = std::iter::once(c.instance).chain(c.path.iter().copied()).collect();
    let Some(o) = r.occurrences.iter().find(|o| o.path == full).or_else(|| occurrence(r, c.instance).filter(|_| c.path.is_empty())) else { return c };
    match inference_candidates(&o.context, Some(&o.body), &c.reference, units).first() {
        Some(p) => {
            let mut n = p.connector(&o.path);
            n.flip = c.flip;
            n.rotate_quarters = c.rotate_quarters;
            n.moved = c.moved;
            n
        }
        None => c,
    }
}

/// A value as the dialog's field keeps it: a bare number with the document's unit.
fn expr(o: &serde_json::Map<String, Value>, key: &str, dim: Dim, units: &UnitPrefs, vars: &dyn VariableScope) -> Option<ExprValue> {
    let text = match o.get(key)? {
        Value::Number(n) => n.to_string(),
        Value::String(s) => s.clone(),
        _ => return None,
    };
    Some(ExprValue::new(commit_text(&text, dim, units, vars)))
}

fn snap(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let (od, tab) = target(ctx, a)?;
    let units = od.doc().settings.units;
    let asm = assembly(od, tab)?.clone();
    let before = solve(od, tab, &SolveOptions::default())?;
    let conn = |key: &str| -> Result<MateConnectorRef, OpError> { Ok(resolve_entity(&before, parse_connector(&asm, od, tab, a.get(key).ok_or_else(|| OpError::param(key, "required"))?, key)?, &units)) };
    let (src, dst) = (conn("a")?, conn("b")?);
    // Refused before anything is written.
    sa::snap(&mut asm.clone(), &before, src.clone(), dst.clone(), &units).map_err(OpError::invalid)?;
    let id = commit(od, tab, sa::SNAP_DESCRIPTION, &before, |x| sa::snap(x, &before, src, dst, &units).ok())?;
    let mut v = describe(od, tab)?;
    v["mate"] = json!(id.map(|m| format!("mate:{}", m.0)));
    Ok(v.into())
}

fn mate(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let (od, tab) = target(ctx, a)?;
    let units = od.doc().settings.units;
    let asm = assembly(od, tab)?.clone();
    let before = solve(od, tab, &SolveOptions::default())?;
    // Editing: the mate as it is; new: from type and the two connectors.
    let editing = match a.opt_str("mate")? {
        Some(key) => Some(find_mate(&asm, key)?),
        None => None,
    };
    // Mate menu › Reset: solved with its values held at 0 (as the view's reset_mate).
    if a.bool_or("reset", false)? {
        let id = editing.ok_or_else(|| OpError::param("mate", "required with `reset`"))?;
        let m = asm.mates.iter().find(|m| m.id == id).cloned().expect("found");
        if matches!(m.mate_type, MateType::Fastened | MateType::Tangent | MateType::Width) {
            return Err(OpError::param("reset", "Fastened, Tangent and Width mates have no values to reset"));
        }
        let solved = before.prepared.solve(&SolveOptions { locks: vec![(id, [0.0; 4])], ..Default::default() });
        positions::commit_solved(od, tab, &format!("Reset : {}", m.name), before, solved, |_| {})?;
        let mut v = describe(od, tab)?;
        v["mate"] = json!(format!("mate:{}", id.0));
        return Ok(v.into());
    }
    // Mate menu › Apply limit position › Min / Max: solved with that value held (as the view's apply_limit_position).
    if let Some(al) = a.object("apply_limit")? {
        let id = editing.ok_or_else(|| OpError::param("mate", "required with `apply_limit`"))?;
        let m = asm.mates.iter().find(|m| m.id == id).cloned().expect("found");
        let max = match al.get("end").and_then(|v| v.as_str()) {
            Some("max") => true,
            Some("min") => false,
            _ => return Err(OpError::param("apply_limit", "`end` is \"min\" or \"max\"")),
        };
        let key = match al.get("axis").and_then(|v| v.as_str()) {
            Some(k) => k.to_string(),
            None => m.limits.iter().map(|(k, _)| k.clone()).find(|k| k != "cone").ok_or_else(|| OpError::param("apply_limit", "the mate has no limits"))?,
        };
        let (Some(ix), Some(l)) = (noshape_model::assembly::eval::limit_index(&key), m.limits.iter().find(|(k, _)| *k == key).map(|(_, l)| l.clone())) else {
            return Err(OpError::param("apply_limit", &format!("the mate has no {key} limit")));
        };
        if before.mates.iter().any(|s| s.id == id && !s.ok) {
            return Err(OpError::invalid("Mates with errors cannot be applied."));
        }
        let dim = if ix == 0 { noshape_units::Dim::ANGLE } else { noshape_units::Dim::LENGTH };
        let Some(v) = (if max { l.max } else { l.min }).and_then(|e| noshape_units::evaluate_as(&e.text, dim, &units, &noshape_units::EmptyScope).ok()).map(|q| q.value) else {
            return Err(OpError::invalid("Unable to apply limit"));
        };
        let solved = before.prepared.solve(&SolveOptions { hold_values: vec![(id, ix, v)], ..Default::default() });
        positions::commit_solved(od, tab, &format!("Apply limit position : {}", m.name), before, solved, |_| {})?;
        let mut v = describe(od, tab)?;
        v["mate"] = json!(format!("mate:{}", id.0));
        v["message"] = json!(format!("{} has been applied to {}", noshape_model::assembly::eval::limit_label(&key, max), m.name));
        return Ok(v.into());
    }
    let old = editing.and_then(|id| asm.mates.iter().find(|m| m.id == id).cloned());
    let mate_type = match (a.opt_str("type")?, &old) {
        (Some(ty), _) => MateType::ALL.into_iter().find(|t| mate_type_id(*t) == ty.to_lowercase().replace([' ', '_'], "")).ok_or_else(|| OpError::param("type", "unknown mate type"))?,
        (None, Some(m)) => m.mate_type,
        (None, None) => return Err(OpError::param("type", "required for a new mate")),
    };
    let conn = |key: &str| -> Result<Option<MateConnectorRef>, OpError> {
        match a.get(key) {
            Some(v) => Ok(Some(resolve_entity(&before, parse_connector(&asm, od, tab, v, key)?, &units))),
            None => Ok(None),
        }
    };
    let (ca, cb) = match (conn("a")?, conn("b")?, &old) {
        (Some(x), Some(y), _) => (x, y),
        (Some(x), None, None) if mate_type == MateType::Tangent => (x.clone(), x),
        (x, y, Some(m)) => (x.unwrap_or_else(|| m.a.clone()), y.unwrap_or_else(|| m.b.clone())),
        (None, _, None) => return Err(OpError::param("a", "required for a new mate")),
        (_, None, None) => return Err(OpError::param("b", "required for a new mate")),
    };
    // Both on one instance: made, and the evaluation flags it "Mate connectors are on same instance.", as live's dialog
    // and REST (OPS-TANGENT-MATE; behaviours "skasm (2026-11-04 00:22, P3)").
    let id = editing.unwrap_or_else(|| MateId(asm.next_id()));
    let name = match (a.opt_str("name")?, &old) {
        (Some(n), _) => n.trim().to_string(),
        // A default name follows the new type ("Revolute 1" → "Slider 1"), as in the dialog.
        (None, Some(m)) => noshape_model::default_names::retyped(&m.name, m.mate_type.name(), mate_type.name()),
        (None, None) => asm.next_feature_name(mate_type.name()),
    };
    let mut m = match &old {
        Some(o) => Mate { mate_type, a: ca.clone(), b: cb.clone(), name: name.clone(), ..o.clone() },
        None => Mate::new(id, name.clone(), mate_type, ca.clone(), cb.clone()),
    };
    if let Some(o) = &old {
        m.keep_axes_of(o);
    }
    // (The model's flag is true when the Z axes agree: not flipped; a Tangent's is its flip alone, unflipped by
    // default: see `Mate::starts_inside`.)
    let tangent = m.mate_type == MateType::Tangent;
    if tangent && old.as_ref().is_none_or(|o| o.mate_type != MateType::Tangent) {
        m.starts_inside = before.tangent_lies_inside(&asm, id, &ca, &cb, &units);
    }
    m.flip_primary = match (a.get("flip_primary").and_then(Value::as_bool), &old) {
        (Some(f), _) => f == tangent,
        (None, Some(o)) => o.flip_primary,
        (None, None) if tangent => false,
        (None, None) => sa::default_flip_primary(&before, &ca, &cb, &units).unwrap_or(false),
    };
    if let Some(r) = a.opt_u64("reorient_secondary")? {
        m.reorient_secondary = (r % 4) as u8;
    } else if old.is_none() && !tangent {
        m.reorient_secondary = sa::default_reorient(&before, &ca, &cb, &units).unwrap_or(0);
    }
    let vars = noshape_model::assembly::eval::assembly_variables(od.doc(), &asm);
    if let Some(off) = a.object("offset")? {
        let length = |k: &str| expr(off, k, Dim::LENGTH, &units, &vars);
        (m.offset_x, m.offset_y, m.offset_z) = (length("x"), length("y"), length("z"));
        m.rotation = expr(off, "rotation", Dim::ANGLE, &units, &vars);
    }
    if let Some(ax) = a.opt_str("rotation_axis")? {
        m.rotation_axis = match ax {
            "x" => 0,
            "y" => 1,
            "z" => 2,
            _ => return Err(OpError::param("rotation_axis", "x, y or z")),
        };
    }
    if let Some(lim) = a.object("limits")? {
        let keys = noshape_model::assembly::eval::limit_keys(mate_type);
        let mut out = Vec::new();
        for (k, v) in lim {
            if !keys.contains(&k.as_str()) {
                return Err(OpError::param("limits", &format!("{} mates limit {}", mate_type.name(), if keys.is_empty() { "nothing".to_string() } else { keys.join(", ") })));
            }
            let Some(side) = v.as_object() else { return Err(OpError::param("limits", "each axis is {\"min\": expr, \"max\": expr}")) };
            let dim = noshape_model::quantity_text::limit_dim(k);
            let (min, max) = (expr(side, "min", dim, &units, &vars), expr(side, "max", dim, &units, &vars));
            if min.is_some() || max.is_some() {
                out.push((k.clone(), noshape_model::assembly::Limits { min, max }));
            }
        }
        m.limits = out;
    }
    // As the dialog's fields: a name no inserted Variable Studio or configuration defines is refused (live dm-1120).
    let offsets = [("offset.x", &m.offset_x), ("offset.y", &m.offset_y), ("offset.z", &m.offset_z), ("offset.rotation", &m.rotation)];
    let limits = m.limits.iter().flat_map(|(_, l)| [("limits", &l.min), ("limits", &l.max)]);
    for (key, e) in offsets.into_iter().chain(limits) {
        if e.as_ref().is_some_and(|e| noshape_units::evaluate(&e.text, &vars).is_err()) {
            return Err(OpError::param(key, "Enter a valid expression."));
        }
    }
    m.tangent_propagation = a.bool_or("tangent_propagation", m.tangent_propagation)?;
    if mate_type == MateType::Width {
        let c = conn("c")?.or_else(|| m.extra.first().cloned()).ok_or_else(|| OpError::param("c", "Two width mate connectors are required."))?;
        let d = conn("d")?.or_else(|| m.extra.get(1).cloned());
        m.extra = std::iter::once(c).chain(d).collect();
    } else {
        m.extra.clear();
    }
    // Preview solve with the mate, as the dialog does, then commit with
    // those placements folded in.
    let mut preview = configured(od.doc(), &asm, &asm.configuration.defaults()).into_owned();
    match preview.mates.iter_mut().find(|x| x.id == id) {
        Some(slot) => *slot = m.clone(),
        None => preview.mates.push(m.clone()),
    }
    let mut opts = if a.bool_or("solve_all", false)? { SolveOptions::default() } else { sa::mate_preview_options(&preview, &m) };
    // A new mate brings its connectors together (free values zero), as the
    // dialog does (live "qa4 round 5 s3 mate flip": Cylindrical and Planar
    // land at t (0,0,−30), the connectors coincident).
    if editing.is_none() && opts.only_mate.is_some() {
        let units = od.doc().settings.units;
        opts.hold_values.extend(noshape_model::assembly::eval::new_mate_holds(&m, &units));
        // Two free parts: the one live keeps in place (the dialog's rule).
        if opts.hold.len() == 1 && m.mate_type != MateType::Width {
            let current = od.evaluate_assembly(&configured(od.doc(), &asm, &asm.configuration.defaults()), &SolveOptions::default());
            opts.hold = vec![noshape_model::assembly::eval::new_mate_stays(&current, &m, &units)];
        }
    }
    let solved = od.evaluate_assembly(&preview, &opts);
    let ok = solved.mates.iter().find(|s| s.id == id).map(|s| (s.ok, s.message.clone()));
    let values = asm.configuration.defaults();
    commit(od, tab, &sa::mate_description(&m, editing.is_some()), &solved, |a| sa::commit_mate(a, m, editing, &values))?;
    let mut v = describe(od, tab)?;
    v["mate"] = json!(format!("mate:{}", id.0));
    v["name"] = json!(name);
    if let Some((ok, msg)) = ok {
        v["mate_ok"] = json!(ok);
        if let Some(msg) = msg {
            v["mate_message"] = json!(msg);
        }
    }
    Ok(v.into())
}

/// One move of `assembly_transform`: an instance's new place, as stored.
enum Move {
    Top(InstanceId, [f64; 3], Option<[f64; 4]>),
    /// An instance of a flexible subassembly instance: its `nested` place.
    Nested(InstanceId, InstanceId, Placement),
    /// Deeper: the top instance's `nested_deep` place, by path below it.
    Deep(InstanceId, Vec<InstanceId>, Placement),
}

/// One move as asked: the occurrence's path, its translation and rotation.
type Wanted = (Vec<InstanceId>, [f64; 3], Option<[f64; 4]>);

/// The instance, translation and rotation of one move (the op's own fields, or one of `also`).
fn move_args(od: &OpenDoc, tab: TabId, a: &Args) -> Result<Wanted, OpError> {
    let units = od.doc().settings.units;
    let asm = assembly(od, tab)?;
    let path = find_occurrence(od.doc(), asm, a.str("instance")?, "instance")?;
    let t = a.array("translation")?;
    let mut xyz = [0.0; 3];
    for (i, v) in t.iter().take(3).enumerate() {
        xyz[i] = crate::ops::sketch::length_value(v, &units).map_err(|e| e.with_param(format!("translation[{i}]")))?;
    }
    let rotation = match (a.opt_array("axis")?, a.get("angle")) {
        (Some(ax), Some(ang)) => {
            let axis = DVec3::new(ax.first().and_then(Value::as_f64).unwrap_or(0.0), ax.get(1).and_then(Value::as_f64).unwrap_or(0.0), ax.get(2).and_then(Value::as_f64).unwrap_or(1.0)).normalize_or_zero();
            let text = match ang {
                Value::Number(n) => n.to_string(),
                Value::String(s) => s.clone(),
                _ => return Err(OpError::param("angle", "an angle")),
            };
            let q = noshape_units::evaluate_as(&text, noshape_units::Dim::ANGLE, &units, &noshape_units::EmptyScope).map_err(|e| OpError::param("angle", &e.to_string()))?;
            let r = DQuat::from_axis_angle(axis, q.value);
            Some([r.x, r.y, r.z, r.w])
        }
        _ => None,
    };
    Ok((path, xyz, rotation))
}

/// The stored place a move sets, and its name for the edit.
fn resolve_move(od: &OpenDoc, asm: &Assembly, result: &AssemblyResult, (path, xyz, rotation): Wanted) -> Result<(String, Move), OpError> {
    match path.as_slice() {
        [inst] => Ok((asm.instance(*inst).map(|i| i.name.clone()).unwrap_or_default(), Move::Top(*inst, xyz, rotation))),
        // An instance of a flexible subassembly instance: placed in this assembly (the instance's own `nested`
        // position, where its subassembly's solve starts), as dragging it does; the subassembly is untouched.
        [sub, child] => {
            let (sub, child) = (*sub, *child);
            let top = asm.instance(sub).ok_or_else(|| OpError::param("instance", "no such subassembly instance"))?;
            let InstanceSource::Assembly { assembly: def, .. } = top.source else { return Err(OpError::param("instance", "its first part is not a subassembly instance")) };
            if !top.lock.is_flexible() {
                return Err(OpError::param("instance", "the subassembly instance is locked: only a flexible one's instances move in this assembly"));
            }
            let own = match od.doc().tab(def).map(|t| &t.content) {
                Some(TabContent::Assembly(d)) => d.instance(child).map(|i| (i.name.clone(), i.placement)),
                _ => None,
            };
            let (child_name, own) = own.ok_or_else(|| OpError::param("instance", "no such instance in the subassembly"))?;
            let top_m = top.placement.to_dmat4();
            let start = top.nested.iter().find(|(c, _)| *c == child).map(|(_, q)| *q).or_else(|| result.solved.nested.get(&[sub, child][..]).copied()).unwrap_or(own);
            let world_rotation = rotation.unwrap_or_else(|| Placement::from_dmat4(&(top_m * start.to_dmat4())).rotation);
            let world = Placement { translation: xyz, rotation: world_rotation };
            let q = Placement::from_dmat4(&(top_m.inverse() * world.to_dmat4()));
            Ok((format!("{} > {child_name}", top.name), Move::Nested(sub, child, q)))
        }
        // Deeper, inside flexible subassemblies of a flexible subassembly instance: placed in this assembly too (the
        // top instance's `nested_deep`, relative to the subassembly instance holding it), one per occurrence as live.
        [sub, inner @ ..] => {
            let sub = *sub;
            let top = asm.instance(sub).ok_or_else(|| OpError::param("instance", "no such subassembly instance"))?;
            if !top.lock.is_flexible() {
                return Err(OpError::param("instance", "the subassembly instance is locked: only a flexible one's instances move in this assembly"));
            }
            // Down the definitions: the holder's frame in this assembly (each level where this instance stores it,
            // else where its subassembly has it), the moved instance's own place and its name.
            let mut frame = top.placement.to_dmat4();
            let mut def = match top.source {
                InstanceSource::Assembly { assembly, .. } => assembly,
                _ => return Err(OpError::param("instance", "its first part is not a subassembly instance")),
            };
            let mut names = vec![top.name.clone()];
            let mut own = Placement::default();
            for (k, id) in inner.iter().enumerate() {
                let Some(TabContent::Assembly(d)) = od.doc().tab(def).map(|t| &t.content) else { return Err(OpError::param("instance", "no such instance in the subassembly")) };
                let i = d.instance(*id).ok_or_else(|| OpError::param("instance", "no such instance in the subassembly"))?;
                names.push(i.name.clone());
                let stored = if k == 0 { top.nested.iter().find(|(c, _)| c == id).map(|(_, q)| *q) } else { top.nested_deep.iter().find(|(p, _)| p[..] == inner[..=k]).map(|(_, q)| *q) };
                own = stored.unwrap_or(i.placement);
                if k + 1 == inner.len() {
                    break;
                }
                if !i.lock.is_flexible() {
                    return Err(OpError::param("instance", "a subassembly instance on the way is locked: its instances move with it"));
                }
                frame *= own.to_dmat4();
                def = match i.source {
                    InstanceSource::Assembly { assembly, .. } => assembly,
                    _ => return Err(OpError::param("instance", "no such instance in the subassembly")),
                };
            }
            let world_rotation = rotation.unwrap_or_else(|| Placement::from_dmat4(&(frame * own.to_dmat4())).rotation);
            let world = Placement { translation: xyz, rotation: world_rotation };
            let q = Placement::from_dmat4(&(frame.inverse() * world.to_dmat4()));
            Ok((names.join(" > "), Move::Deep(sub, inner.to_vec(), q)))
        }
        _ => Err(OpError::param("instance", "an instance, or an instance inside a flexible subassembly instance (\"Sub <1> > Part 1 <1>\")")),
    }
}

fn transform(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let (od, tab) = target(ctx, a)?;
    let mut wanted = vec![move_args(od, tab, a)?];
    for (k, v) in a.opt_array("also")?.into_iter().flatten().enumerate() {
        wanted.push(move_args(od, tab, &Args { op: a.op, value: v }).map_err(|e| e.under(&format!("also[{k}]")))?);
    }
    let result = solve(od, tab, &SolveOptions::default())?;
    let asm = assembly(od, tab)?;
    let mut names = Vec::new();
    let mut moves = Vec::new();
    for (k, w) in wanted.into_iter().enumerate() {
        let (name, m) = resolve_move(od, asm, &result, w).map_err(|e| if k == 0 { e } else { e.under(&format!("also[{}]", k - 1)) })?;
        names.push(name);
        moves.push(m);
    }
    // As the app's triad move: the moved instances held where asked and the rest solved round them, so mated
    // followers come along (live's drag of asm-scissor-lift's Top moved 132 instances), committed as solved. A fixed
    // one (the translator holds all while it places them) is set where asked.
    let targets: Vec<(InstanceId, Placement)> = moves
        .iter()
        .filter_map(|m| match m {
            Move::Top(inst, xyz, rotation) if asm.instance(*inst).is_some_and(|i| !i.fixed) => {
                let now = result.solved.placements.iter().find(|(i, _)| i == inst).map(|(_, p)| *p).or_else(|| asm.instance(*inst).map(|i| i.placement))?;
                Some((*inst, Placement { translation: *xyz, rotation: rotation.unwrap_or(now.rotation) }))
            }
            _ => None,
        })
        .collect();
    let result = if targets.is_empty() { result } else { solve(od, tab, &SolveOptions { targets, ..Default::default() })? };
    // All in one edit: a flexible subassembly's instances placed together, its mates not pulling each back toward
    // the others' old places (as live's occurrence transforms of several at once).
    commit(od, tab, &format!("Move : {}", names.join(", ")), &result, |a| {
        for m in moves {
            match m {
                // Placed by the solve.
                Move::Top(inst, ..) if a.instance(inst).is_some_and(|i| !i.fixed) => {}
                Move::Top(inst, xyz, rotation) => {
                    if let Some(i) = a.instance_mut(inst) {
                        i.placement.translation = xyz;
                        if let Some(r) = rotation {
                            i.placement.rotation = r;
                        }
                    }
                }
                Move::Nested(sub, child, q) => {
                    if let Some(i) = a.instance_mut(sub) {
                        i.nested.retain(|(c, _)| *c != child);
                        i.nested.push((child, q));
                    }
                }
                Move::Deep(sub, key, q) => {
                    if let Some(i) = a.instance_mut(sub) {
                        i.nested_deep.retain(|(p, _)| *p != key);
                        i.nested_deep.push((key, q));
                    }
                }
            }
        }
    })?;
    Ok(describe(od, tab)?.into())
}

/// An occurrence by path ("Sub <1>/Part 1 <1>", or Onshape's "Sub <1> > Part 1 <1>"; ids or names at each level
/// through same-document subassemblies).
pub(crate) fn find_occurrence(d: &noshape_model::Document, a: &Assembly, key: &str, field: &str) -> Result<Vec<InstanceId>, OpError> {
    // A name with a slash is one instance ("Socket button head cap screw 1/4-20 x 0.625 <1>").
    if let Some(i) = a.instances.iter().find(|i| i.name == key.trim()) {
        return Ok(vec![i.id]);
    }
    let mut asm = a.clone();
    let mut out = Vec::new();
    let sep = if key.contains(" > ") { " > " } else { "/" };
    for (k, part) in key.split(sep).enumerate() {
        if k > 0 {
            let Some(InstanceSource::Assembly { assembly, .. }) = asm.instance(out[k - 1]).map(|i| i.source.clone()) else {
                return Err(OpError::not_found(format!("`{key}`: its part {k} is not a subassembly instance")).with_param(field));
            };
            asm = match d.tab(assembly).map(|t| &t.content) {
                Some(TabContent::Assembly(x)) => (**x).clone(),
                _ => return Err(OpError::not_found(format!("`{key}`: no subassembly")).with_param(field)),
            };
        }
        out.push(find_instance(&asm, part, field)?);
    }
    Ok(out)
}

/// The assembly the last instance of an occurrence's path stands in.
pub(crate) fn occurrence_holder(d: &noshape_model::Document, a: &Assembly, path: &[InstanceId]) -> Option<Assembly> {
    let mut asm = a.clone();
    for id in &path[..path.len().checked_sub(1)?] {
        let InstanceSource::Assembly { assembly, .. } = asm.instance(*id)?.source else { return None };
        asm = match &d.tab(assembly)?.content {
            TabContent::Assembly(x) => (**x).clone(),
            _ => return None,
        };
    }
    Some(asm)
}

fn set_state(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let (od, tab) = target(ctx, a)?;
    let asm = assembly(od, tab)?;
    let paths = a.array("instances")?.iter().enumerate().map(|(i, v)| find_occurrence(od.doc(), asm, v.as_str().unwrap_or_default(), &format!("instances[{i}]"))).collect::<Result<Vec<_>, _>>()?;
    let ids: Vec<InstanceId> = paths.iter().filter(|p| p.len() == 1).map(|p| p[0]).collect();
    let nested: Vec<Vec<InstanceId>> = paths.into_iter().filter(|p| p.len() > 1).collect();
    let values = super::configuration::asm::values(od, tab, asm);
    // `state` names one of them ("fixed", "unfixed", "hidden", "shown",
    // "suppressed", "unsuppressed"): what agents try first.
    let state = match a.opt_str("state")? {
        None => None,
        Some(st) => Some(STATES.iter().find(|x| x.0 == st).map(|x| (x.1, x.2)).ok_or_else(|| OpError::param("state", &format!("one of {}", STATES.iter().map(|x| x.0).collect::<Vec<_>>().join(", "))))?),
    };
    let flag = |k: &str| a.get(k).and_then(Value::as_bool).or(state.filter(|s| s.0 == k).map(|s| s.1));
    let mut changed = false;
    if let Some(f) = flag("fixed") {
        let r = solve(od, tab, &SolveOptions::default())?;
        commit(od, tab, sa::fix_description(f), &r, |a| {
            sa::set_fixed(a, &ids, f);
            for p in &nested {
                a.set_occurrence(p, |s| s.fixed = f);
            }
        })?;
        changed = true;
    }
    if let Some(h) = flag("hidden") {
        let r = solve(od, tab, &SolveOptions::default())?;
        commit(od, tab, sa::hide_description(h), &r, |a| {
            sa::set_hidden(a, &ids, h);
            for p in &nested {
                a.set_occurrence(p, |s| s.hidden = h);
            }
        })?;
        changed = true;
    }
    if let Some(s) = flag("suppressed") {
        if !nested.is_empty() {
            return Err(OpError::param("instances", "an instance inside a subassembly is suppressed in the subassembly itself"));
        }
        let r = solve(od, tab, &SolveOptions::default())?;
        commit(od, tab, sa::suppress_description(s), &r, |a| sa::set_suppressed(a, &ids, s, &values))?;
        changed = true;
    }
    if !changed {
        return Err(OpError::invalid("give fixed, hidden, suppressed or state"));
    }
    Ok(describe(od, tab)?.into())
}

/// assembly_set_state's `state` values: (name, field, value).
const STATES: [(&str, &str, bool); 6] = [("fixed", "fixed", true), ("unfixed", "fixed", false), ("hidden", "hidden", true), ("shown", "hidden", false), ("suppressed", "suppressed", true), ("unsuppressed", "suppressed", false)];

fn delete(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let (od, tab) = target(ctx, a)?;
    let asm = assembly(od, tab)?.clone();
    let insts = match a.opt_array("instances")? {
        Some(l) => l.iter().enumerate().map(|(i, v)| find_instance(&asm, v.as_str().unwrap_or_default(), &format!("instances[{i}]"))).collect::<Result<Vec<_>, _>>()?,
        None => Vec::new(),
    };
    let mates = match a.opt_array("mates")? {
        Some(l) => l.iter().map(|v| find_mate(&asm, v.as_str().unwrap_or_default())).collect::<Result<Vec<_>, _>>()?,
        None => Vec::new(),
    };
    if insts.is_empty() && mates.is_empty() {
        return Err(OpError::invalid("give instances or mates"));
    }
    for m in mates {
        let r = solve(od, tab, &SolveOptions::default())?;
        let desc = sa::delete_mate_description(&asm, m);
        commit(od, tab, &desc, &r, |a| sa::delete_mate(a, m))?;
    }
    if !insts.is_empty() {
        let r = solve(od, tab, &SolveOptions::default())?;
        commit(od, tab, sa::DELETE_INSTANCES, &r, |a| sa::delete_instances(a, &insts))?;
    }
    Ok(describe(od, tab)?.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mate_type_ids_are_unique() {
        let ids: Vec<String> = MateType::ALL.iter().map(|t| mate_type_id(*t)).collect();
        let mut d = ids.clone();
        d.dedup();
        assert_eq!(ids.len(), d.len());
    }
}
