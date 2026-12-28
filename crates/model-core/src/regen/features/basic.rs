//! Boolean, Variable and Delete part (Plane: see `cplane`).

use crate::regen::eval::{EvalCtx, FResult, NamedShape, err, err_at};
use noshape_kernel as k;
use noshape_units::Dim;

/// Onshape's notes for a Boolean that changes nothing (live qa5 BOOL1) or whose parts only touch.
use crate::regen::eval::{NO_GEOMETRY_CHANGE, TOUCHING_INTERSECT};

/// The steps of work OCCT's face offset of an offset Subtract's tool may take (k::with_work: the same cut on every
/// machine, where its 2 s deadline offset a tool on a fast one and not on a slow one). NOSHAPE_WORK_TRACE=1 prints them.
const OFFSET_WORK: u64 = 200_000;
/// The most points k::offset_solid marches along one face's edges.
const OFFSET_FACE_BUDGET: u32 = 20_000;

/// Whether the shapes are one group, each touching another of it (along a face, an edge or at a point).
fn one_touching_group(shapes: &[k::Shape]) -> bool {
    let mut group = vec![false; shapes.len()];
    let Some(first) = group.first_mut() else { return true };
    *first = true;
    let mut grew = true;
    while grew {
        grew = false;
        for j in 0..shapes.len() {
            if !group[j] && (0..shapes.len()).any(|i| group[i] && k::touching(&shapes[i], &shapes[j], 1e-9).unwrap_or(false)) {
                group[j] = true;
                grew = true;
            }
        }
    }
    group.iter().all(|&g| g)
}

/// The edges the union of `inputs` made, recorded as this feature's ([`crate::regen::context::Context::edge_owners`]):
/// a united part's edges between faces of two different inputs that lie on none of the inputs' edges (an old edge
/// whose face a coplanar one merged into keeps its feature: it is on one).
fn union_edge_owners(ev: &mut EvalCtx, inputs: &[std::sync::Arc<crate::regen::context::Body>]) {
    use crate::reference::{Reference, TopoName};
    let mut part_of: std::collections::HashMap<&TopoName, usize> = std::collections::HashMap::new();
    for (i, b) in inputs.iter().enumerate() {
        for f in &b.faces {
            part_of.entry(f.root()).or_insert(i);
        }
    }
    // Each old edge's box once: a new edge's midpoint is measured only against the old edges whose box holds it
    // (one distance to a compound of every old edge per new edge cost c2-wire-clip-imported's Boolean 2 two thirds
    // of its 1 s on the Mac, live 287 ms). The fast box, grown by a quarter of its diagonal: it follows the edge's
    // polygon when it has one, which a curve leaves by its deflection (an exact box per edge cost as much as the
    // distances). An edge without a box is always measured.
    // Made on the first edge between two parts.
    let old_edges: std::cell::OnceCell<Vec<(k::Shape, Option<k::BoundingBox>)>> = std::cell::OnceCell::new();
    let near = |p: glam::DVec3| -> Vec<k::Shape> {
        let old = old_edges.get_or_init(|| inputs.iter().flat_map(|b| b.shape.edges()).map(|e| {
            let bb = e.bounding_box(false).ok().map(|b| {
                let pad = 0.25 * b.size().length() + 1e-6;
                k::BoundingBox { min: b.min - glam::DVec3::splat(pad), max: b.max + glam::DVec3::splat(pad) }
            });
            (e, bb)
        }).collect());
        old.iter().filter(|(_, bb)| bb.as_ref().is_none_or(|b| (0..3).all(|i| p[i] >= b.min[i] && p[i] <= b.max[i]))).map(|(e, _)| e.clone()).collect()
    };
    let mut made = Vec::new();
    for b in ev.ctx.bodies.iter().filter(|b| !inputs.iter().any(|i| std::sync::Arc::ptr_eq(i, b))) {
        let shapes = b.shape.edges();
        for (name, e) in b.edges.iter().zip(&shapes) {
            let TopoName::Edge { faces, .. } = &**name else { continue };
            let (Some(a), Some(c)) = (part_of.get(faces[0].root()), part_of.get(faces[1].root())) else { continue };
            if a == c {
                continue;
            }
            let on_old = e.edge_info().and_then(|i| e.point_at(0.5 * (i.first_param + i.last_param))).is_ok_and(|p| {
                let cands = near(p);
                !cands.is_empty() && k::make_vertex(p).and_then(|v| k::distance(&k::Shape::compound(&cands), &v)).is_ok_and(|d| d.distance < 1e-7)
            });
            if !on_old {
                made.push((Reference::Edge((**name).clone()), ev.feature));
            }
        }
    }
    ev.ctx.edge_owners.extend(made);
}

pub fn boolean(ev: &mut EvalCtx) -> FResult<()> {
    let tools_idx = ev.resolve_bodies(ev.query("tools"));
    if tools_idx.is_empty() {
        // As Onshape's opBoolean, its `tools` at fault (live ui-parity boolean-new-edit-reedit: with Keep tools
        // remembered on, the new dialog runs and Tools is red).
        return err_at(&["tools"], "Cannot resolve entities.");
    }
    let op = ev.enum_("operationType").to_string();
    match op.as_str() {
        "UNION" => {
            if tools_idx.len() < 2 {
                return err("Need at least two parts or surfaces for a Boolean operation.");
            }
            // One union of all the parts: those that touch become one part
            // (the first one's), parts apart keep theirs (qa5 BOOL1: the old
            // tool-by-tool removal by index deleted an unpicked part).
            // The first-picked part keeps its name, id and colour (live NAME2:
            // Pin, then Part 1 → "Pin").
            let refs = ev.query("tools").to_vec();
            let mut picked = tools_idx.clone();
            picked.sort_by_key(|&i| refs.iter().position(|r| ev.resolve_bodies(std::slice::from_ref(r)).contains(&i)).unwrap_or(usize::MAX));
            let before = ev.ctx.bodies.len();
            let picked_shapes: Vec<k::Shape> = picked.iter().filter_map(|&i| ev.ctx.bodies.get(i)).map(|b| b.shape.clone()).collect();
            // ☑ Keep tools: the union is a new part and the tools stay as they were (live, asm-hand-drill-pinslot's
            // studio 9fbc05: three parts after it, the union 3605.4 mm³ and both gears unchanged; as Intersect's).
            let kept = ev.bool("keepTools").then(|| ev.ctx.bodies.clone());
            let surfaces: Vec<_> = picked.iter().filter_map(|&i| ev.ctx.bodies.get(i)).filter(|b| b.kind == crate::display::BodyKind::Surface).map(|b| b.id.clone()).collect();
            let inputs: Vec<std::sync::Arc<crate::regen::context::Body>> = picked.iter().filter_map(|&i| ev.ctx.bodies.get(i).cloned()).collect();
            ev.fuse_targets(&picked, Vec::new(), &k::BooleanOptions::default())?;
            // Surfaces united: a solid where they close, as std's makeSolid (c2-surf-workshop-knifehandle's Boolean 1: the
            // Handle and its end cap one solid part, as live).
            if surfaces.len() == picked.len() {
                super::bshared::close_surfaces(ev, &surfaces)?;
            }
            if let Some(saved) = kept
                && ev.ctx.bodies.len() < before
            {
                // (The pieces that hold two or more of the parts: a part apart from the rest comes back alone, kept as it
                // was and not copied (live bu486-union-apart-l: 5 parts, the 4 tools and the touching pair's union).)
                let roots: Vec<std::collections::HashSet<_>> = inputs.iter().map(|b| b.faces.iter().map(|n| n.root()).collect()).collect();
                let merged = |b: &crate::regen::context::Body| roots.iter().filter(|r| b.faces.iter().any(|n| r.contains(n.root()))).count() >= 2;
                let made: Vec<NamedShape> = ev.ctx.bodies.iter().filter(|b| !saved.iter().any(|s| std::sync::Arc::ptr_eq(s, b)) && merged(b)).map(|b| NamedShape { shape: b.shape.clone(), names: b.shape_names() }).collect();
                let kind = picked.first().and_then(|&i| saved.get(i)).map_or(crate::display::BodyKind::Solid, |b| b.kind);
                ev.ctx.bodies = saved;
                for (i, m) in made.into_iter().enumerate() {
                    ev.add_new_bodies(m, kind, i as u32)?;
                }
                return Ok(());
            }
            union_edge_owners(ev, &inputs);
            // Live (qa5 BOOL1, union-apart-1208 K O): parts apart stay as they were, INFO "no geometry change"; parts
            // touching only along an edge or at a point stay apart too, with no note when they all touch as one group
            // (live 1760's pair) and the note when a part is left apart from the rest (live O).
            if ev.ctx.bodies.len() == before && !one_touching_group(&picked_shapes) {
                ev.infos.push(NO_GEOMETRY_CHANGE.into());
            }
            Ok(())
        }
        "SUBTRACTION" | "INTERSECTION" => {
            // Targets are Subtract's: Intersect ignores them, hidden from a Subtract before (live ev1212-bool-subtract-
            // targets-then-intersect s18: one tool and Part 1 left in Targets fails).
            let targets = if op == "SUBTRACTION" { ev.resolve_bodies(ev.query("targets")) } else { Vec::new() };
            if targets.is_empty() && op == "SUBTRACTION" {
                // Live (qa5 boolean, Subtract with no Targets; errors-1123: the Targets box at fault).
                return err_at(&["targets"], "Cannot resolve entities.");
            }
            // Live boolean-same-1207: a tool among the targets fails the whole feature, no field marked.
            if op == "SUBTRACTION" && targets.iter().any(|t| tools_idx.contains(t)) {
                return err("Cannot subtract a part from itself.");
            }
            let tool_ids: Vec<_> = tools_idx.iter().map(|&i| ev.ctx.bodies[i].id.clone()).collect();
            // Offset (boolean.fs): copies of the tools with their picked faces (every face, Offset all) offset by the
            // distance as Move face's Offset, subtracted in their place; the tools stay or go as without it. A zero
            // distance offsets nothing (V1700_BOOLEAN_ZERO_OFFSET).
            let offset = if op == "SUBTRACTION" && ev.bool("offset") { ev.length("offsetDistance")? * if ev.bool("oppositeDirection") { -1.0 } else { 1.0 } } else { 0.0 };
            let picked = (offset.abs() > 1e-12 && !ev.bool("offsetAll")).then(|| ev.resolve_faces(ev.query("entitiesToOffset")));
            // boolean.fs BOOLEAN_OFFSET_NO_FACES: none of the tools' faces picked; the field stays unred (live boolean-subtract-offset-ok s8).
            if picked.as_ref().is_some_and(|p| !p.iter().any(|f| tools_idx.contains(&f.0))) {
                return err("Select faces to offset.");
            }
            // Each tool's picked faces (every face with Offset all), offset on all threads (c2-fan-blade-sweep's four
            // threaded copies), then named in order.
            let picks: Vec<(std::sync::Arc<crate::regen::context::Body>, Vec<k::Shape>)> = tools_idx
                .iter()
                .map(|&i| {
                    let b = ev.ctx.bodies[i].clone();
                    let faces: Vec<usize> = match &picked {
                        _ if offset.abs() <= 1e-12 => Vec::new(),
                        None => (0..b.faces.len()).collect(),
                        Some(p) => p.iter().filter(|f| f.0 == i).map(|f| f.1).collect(),
                    };
                    let shapes = faces.iter().filter_map(|&f| b.shape.sub_shape(k::ShapeType::Face, f).ok()).collect();
                    (b, shapes)
                })
                .collect();
            let (legacy, stop) = (k::kernel_legacy(), k::stop_state());
            let offset_tool = |b: &crate::regen::context::Body, shapes: &[k::Shape]| -> Option<k::OpResult> {
                if shapes.is_empty() {
                    return None;
                }
                // (OCCT's face offset of planes, cylinders, cones, spheres and tori, within a work bound; free-form faces
                // as their exact offsets (k::offset_solid: OCCT's failed after 32 s on c2-fan-blade-sweep's thread
                // flanks); else the tool as it is.)
                let analytic = shapes.iter().all(|f| matches!(f.face_surface(), Ok(k::Surface::Plane(_) | k::Surface::Cylinder { .. } | k::Surface::Cone { .. } | k::Surface::Sphere { .. } | k::Surface::Torus { .. })));
                let res = if analytic {
                    match k::with_work("boolean.offset", OFFSET_WORK, || k::offset_faces(&b.shape, shapes, offset)) {
                        (_, true) => None,
                        (r, false) => r.ok(),
                    }
                } else {
                    k::offset_solid(&b.shape, shapes, &[offset], OFFSET_FACE_BUDGET).inspect_err(|e| log::debug!("boolean: {e}: {}", k::last_offset_report())).ok()
                };
                let res = res.filter(|r| r.shape.is_valid() && r.shape.count(k::ShapeType::Solid) > 0);
                if res.is_none() {
                    log::debug!("boolean: the tools' faces not offset (the offset failed)");
                }
                res
            };
            let offsets: Vec<Option<k::OpResult>> = if picks.iter().filter(|(_, s)| !s.is_empty()).count() >= 2 {
                use rayon::prelude::*;
                picks.par_iter().map(|(b, shapes)| k::with_stop_state(stop, || k::with_kernel_legacy(legacy.clone(), || offset_tool(b, shapes)))).collect()
            } else {
                picks.iter().map(|(b, shapes)| offset_tool(b, shapes)).collect()
            };
            let mut tools: Vec<NamedShape> = Vec::with_capacity(tools_idx.len());
            // A Subtract's tool faces left in its targets are the Boolean's: the target's colour, not the tool's face or
            // feature appearances (live appearance-1123 q5 Subtract).
            let rename = op == "SUBTRACTION" && !ev.ctx.legacy_cut_face_names;
            for ((b, _), res) in picks.iter().zip(offsets) {
                let names = b.shape_names();
                let Some(res) = res else {
                    tools.push(if rename { NamedShape::new(b.shape.clone(), super::helpers_a::rebrand(ev, names.faces)) } else { NamedShape { shape: b.shape.clone(), names } });
                    continue;
                };
                let role = |n: &crate::naming::Name| crate::reference::Role::Offset(n.clone());
                let names = ev.name_result(&[&names], &res.history, &res.shape, &std::collections::BTreeMap::new(), Some(&role));
                tools.push(NamedShape::new(res.shape, names));
            }
            if op == "INTERSECTION" && tools_idx.len() < 2 {
                // Live (ui-parity boolean-intersect): one part fails, as Union's (opBoolean's input check).
                return err("Need at least two parts or surfaces for a Boolean operation.");
            }
            if op == "INTERSECTION" {
                // Intersect all tools with each other: keep the common volume in the first.
                // Live ("qa5 booleans"): the common volume is a new part (new
                // id and colour); the tools go.
                let first = tools_idx[0];
                let others = tools[1..].to_vec();
                // ☑ Keep tools keeps every tool (live BOOL2).
                let kept: Vec<(usize, std::sync::Arc<crate::regen::context::Body>)> = if ev.bool("keepTools") { tools_idx.iter().map(|&i| (i, ev.ctx.bodies[i].clone())).collect() } else { Vec::new() };
                let saved = ev.ctx.bodies.clone();
                ev.boolean_into(&[first], others, k::BooleanOp::Common)?;
                let first_id = tool_ids[0].clone();
                // Parts that don't meet: nothing is made and nothing changes
                // (qa5 INT2; the untouched first part isn't a result).
                let untouched = ev.ctx.bodies.iter().any(|b| std::sync::Arc::ptr_eq(b, &saved[first]));
                let made: Vec<NamedShape> = if untouched { Vec::new() } else { ev.ctx.bodies.iter().filter(|b| b.id == first_id || (b.id.feature == ev.feature && !tool_ids.contains(&b.id))).map(|b| NamedShape { shape: b.shape.clone(), names: b.shape_names() }).collect() };
                if made.is_empty() {
                    ev.ctx.bodies = saved;
                    // Parts that only touch (two blocks face to face, live
                    // BOOL-TOUCH-INFO): they go (unless kept), with live's
                    // shorter info; parts apart change nothing (INT2).
                    let first_shape = ev.ctx.bodies[first].shape.clone();
                    let touching = tools_idx[1..].iter().any(|&i| k::touching(&first_shape, &ev.ctx.bodies[i].shape, 1e-9).unwrap_or(false));
                    if touching {
                        if !ev.bool("keepTools") {
                            ev.ctx.bodies.retain(|b| !tool_ids.contains(&b.id));
                        }
                        ev.infos.push(TOUCHING_INTERSECT.into());
                        return Ok(());
                    }
                    // Parts apart: ☑ Keep tools changes nothing (INT2); without it both go, silently (live errors-1123
                    // intersect-no-overlap: status OK, an empty Part Studio).
                    if ev.bool("keepTools") {
                        ev.infos.push(NO_GEOMETRY_CHANGE.into());
                    } else {
                        ev.ctx.bodies.retain(|b| !tool_ids.contains(&b.id));
                    }
                    return Ok(());
                }
                let kind = ev.ctx.bodies.iter().find(|b| b.id == first_id).map(|b| b.kind).unwrap_or(crate::display::BodyKind::Solid);
                let feature = ev.feature;
                ev.ctx.bodies.retain(|b| !tool_ids.contains(&b.id) && b.id.feature != feature);
                for (i, b) in kept {
                    let at = i.min(ev.ctx.bodies.len());
                    ev.ctx.bodies.insert(at, b);
                }
                for (i, m) in made.into_iter().enumerate() {
                    ev.add_new_bodies(m, kind, i as u32)?;
                }
                ev.ctx.bodies.inherit_changes(&tool_ids, feature);
                return Ok(());
            }
            let before: Vec<(crate::reference::BodyId, k::Shape)> = targets.iter().map(|&i| (ev.ctx.bodies[i].id.clone(), ev.ctx.bodies[i].shape.clone())).collect();
            ev.boolean_into(&targets, tools, k::BooleanOp::Cut)?;
            // A subtraction that leaves every target as it was (live oracle_p1 B5).
            if before.iter().all(|(id, s)| ev.ctx.bodies.position_id(id).is_some_and(|i| crate::regen::eval::unchanged(s, &ev.ctx.bodies[i].shape))) {
                ev.infos.push(crate::regen::eval::TOOLS_MISS_TARGETS.into());
            }
            if !ev.bool("keepTools") {
                ev.ctx.bodies.remove_ids(&tool_ids);
            }
            Ok(())
        }
        other => err(format!("Unknown boolean operation {other}")),
    }
}

pub fn variable(ev: &mut EvalCtx) -> FResult<()> {
    let name = ev.params.text("name").trim().trim_start_matches('#').to_string();
    if name.is_empty() || !name.chars().next().is_some_and(|c| c.is_alphabetic() || c == '_') || !name.chars().all(|c| c.is_alphanumeric() || c == '_') {
        return err_at(&["name"], "Variable name must be a letter followed by a string of letters or numbers.");
    }
    // Measured (variable.fs): a distance (minimum or maximum, or one of its
    // components), the total length of edges, or a diameter / radius.
    if ev.is("mode", "MEASURED") {
        use crate::regen::measure;
        let value = match ev.enum_("measurementMode") {
            "LENGTH" => {
                let refs = ev.query("lengthEntities").to_vec();
                if refs.is_empty() {
                    return crate::regen::eval::err_at(&["lengthEntities"], "Select entities to measure.");
                }
                measure::total_length(&ev.ctx, &refs)
            }
            "DIAMETER" => {
                let Some(r) = ev.query("diameterEntity").first().cloned() else { return crate::regen::eval::err_at(&["diameterEntity"], "Select entity to measure.") };
                let d = measure::entity_diameter(&ev.ctx, &r).ok_or_else(|| crate::regen::eval::FeatureError::new("Unable to find geometry with a diameter in query.".to_string()))?;
                if ev.bool("radius") { d / 2.0 } else { d }
            }
            _ => {
                let refs = ev.query("entityCouple").to_vec();
                let [a, b] = refs.as_slice() else {
                    return match refs.len() {
                        0 => crate::regen::eval::err_at(&["entityCouple"], "Select the first entity to measure between."),
                        1 => err("Select the second entity to measure between."),
                        _ => err("Only two entities can be selected for distance measurement."),
                    };
                };
                let d = measure::entity_distance(&ev.ctx, a, b, ev.is("minmax", "MAXIMUM"), ev.bool("extendEntities")).ok_or_else(|| crate::regen::eval::FeatureError::new("Could not measure between the selections".to_string()))?;
                // std variable.fs selectDistanceComponent: the value along the
                // chosen axis, whether or not the Axis measurements group is
                // open (a group's fold is the dialog's only).
                match ev.enum_("componentSelector") {
                    "X" => d.delta.x.abs(),
                    "Y" => d.delta.y.abs(),
                    "Z" => d.delta.z.abs(),
                    "CUSTOM" => {
                        let Some(r) = ev.query("customDirection").first().cloned() else { return err(crate::regen::custom_features::error_text("VARIABLE_SELECT_CUSTOM_DIRECTION")) };
                        let dir = ev.resolve_direction(&r).ok_or_else(|| crate::regen::eval::FeatureError::at(&["customDirection"], "Select custom direction.".to_string()))?;
                        d.delta.dot(dir.normalize_or_zero()).abs()
                    }
                    _ => d.distance,
                }
            }
        };
        ev.ctx.variables.insert(name, noshape_units::Quantity::new(value, Dim::LENGTH));
        // The list name shows the measured value ("#d = 95.635 mm").
        ev.computed.push(("measuredValue".into(), crate::display::ComputedValue::Length(value)));
        return Ok(());
    }
    // From import: std's variable.fs reads the CSV tab (rows / columns by
    // index, range or label, the conversion factor).
    if ev.is("mode", "TABLE") {
        return crate::regen::custom_features::evaluate_std(ev, "variable.fs", "assignVariable");
    }
    let q = match ev.enum_("variableType") {
        "LENGTH" => noshape_units::Quantity::new(ev.length("lengthValue")?, Dim::LENGTH),
        "ANGLE" => noshape_units::Quantity::new(ev.angle("angleValue")?, Dim::ANGLE),
        "NUMBER" => noshape_units::Quantity::new(ev.real("numberValue")?, Dim::UNITLESS),
        _ => {
            let text = ev.params.text("anyValue").to_string();
            // A string (c2-config-parts' configured part names, `"mm MGN9 Linear Rail"`) is a FeatureScript value, not
            // a quantity: what a custom feature's getVariable reads.
            if let Some(s) = string_literal(&text) {
                ev.ctx.variables.remove(&name);
                ev.ctx.fs_variables.insert(name, noshape_featurescript::Value::str(s));
                return Ok(());
            }
            let scope_vars = ev.ctx.variables.clone();
            let scope = noshape_units::LayeredScope { inner: &scope_vars, outer: ev.outer_vars };
            noshape_units::evaluate(&text, &scope).map_err(|e| crate::regen::eval::FeatureError::new(format!("{text}: {e}")))?
        }
    };
    ev.ctx.fs_variables.remove(&name);
    ev.ctx.variables.insert(name, q);
    Ok(())
}

/// A FeatureScript string literal's text (`"a \"b\""` is `a "b"`), else None.
fn string_literal(text: &str) -> Option<String> {
    let inner = text.trim().strip_prefix('"')?.strip_suffix('"')?;
    let mut out = String::new();
    let mut chars = inner.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => out.push(match chars.next()? {
                'n' => '\n',
                't' => '\t',
                e => e,
            }),
            '"' => return None,
            c => out.push(c),
        }
    }
    Some(out)
}

pub fn delete_bodies(ev: &mut EvalCtx) -> FResult<()> {
    let ids: Vec<_> = ev.resolve_bodies(ev.query("entities")).into_iter().map(|i| ev.ctx.bodies[i].id.clone()).collect();
    if ids.is_empty() {
        return crate::regen::eval::err_at(&["entities"], "Select entities to delete.");
    }
    ev.ctx.bodies.retain(|b| !ids.contains(&b.id));
    Ok(())
}
