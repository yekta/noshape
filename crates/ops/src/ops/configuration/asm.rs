//! The config ops on an Assembly tab (the assembly's Configuration panel):
//! inputs and configurations as in a Part Studio; configured columns are an
//! instance's suppression or a mate's parameters.

use super::text;
use crate::error::OpError;
use crate::registry::Args;
use crate::{Ctx, OpenDoc, asm_config, config, doc};
use noshape_model::assembly::{Assembly, MateId};
use noshape_model::assembly::config::{ConfigTarget, param, param_dim};
use noshape_model::configuration::{ConfigInputKind, ConfigValues, VariableKind};
use noshape_model::document::{TabContent, TabId};
use noshape_model::params::ParamValue;
use noshape_model::quantity_text::commit_text;
use noshape_units::ExprValue;
use serde_json::{Value, json};

/// Whether `tab` names an Assembly.
pub(crate) fn is_assembly(ctx: &mut Ctx, a: &Args) -> Result<bool, OpError> {
    let Some(t) = a.opt_str("tab")? else { return Ok(false) };
    let od = ctx.doc(a.opt_str("doc")?)?;
    Ok(doc::find_tab(od.doc(), t).ok().and_then(|id| od.doc().tab(id)).is_some_and(|x| matches!(x.content, TabContent::Assembly(_))))
}

fn target<'a>(ctx: &'a mut Ctx, a: &Args) -> Result<(&'a mut OpenDoc, TabId), OpError> {
    let od = ctx.doc(a.opt_str("doc")?)?;
    let tab = od.tab_of_kind(a.opt_str("tab")?, "Assembly", |c| matches!(c, TabContent::Assembly(_)))?;
    Ok((od, tab))
}

fn asm(od: &OpenDoc, tab: TabId) -> &Assembly {
    match od.doc().tab(tab).map(|t| &t.content) {
        Some(TabContent::Assembly(a)) => a,
        _ => unreachable!("checked by target"),
    }
}

/// The values the assembly is solved in: defaults, then the active choice.
pub(crate) fn values(od: &OpenDoc, tab: TabId, a: &Assembly) -> ConfigValues {
    let mut v = a.configuration.defaults();
    if let Some(chosen) = od.active_config.get(&tab) {
        v.0.extend(config::fitting(&a.configuration.inputs, chosen, &od.doc().settings.units).0);
    }
    v
}

fn find_input(a: &Assembly, key: &str, field: &str) -> Result<String, OpError> {
    let inputs = &a.configuration.inputs;
    inputs
        .iter()
        .find(|i| i.id == key)
        .or_else(|| inputs.iter().find(|i| i.name == key || i.name.eq_ignore_ascii_case(key)))
        .map(|i| i.id.clone())
        .ok_or_else(|| OpError::not_found(format!("no configuration input `{key}`; inputs: {}", inputs.iter().map(|i| format!("{} ({})", i.name, i.id)).collect::<Vec<_>>().join(", "))).with_param(field))
}

fn find_option(a: &Assembly, input: &str, key: &str, field: &str) -> Result<String, OpError> {
    match a.configuration.inputs.iter().find(|i| i.id == input).map(|i| &i.kind) {
        Some(ConfigInputKind::List { options, .. }) => options
            .iter()
            .find(|o| o.id == key)
            .or_else(|| options.iter().find(|o| o.name == key || o.name.eq_ignore_ascii_case(key)))
            .map(|o| o.id.clone())
            .ok_or_else(|| OpError::not_found(format!("no configuration `{key}`; configurations: {}", options.iter().map(|o| format!("{} ({})", o.name, o.id)).collect::<Vec<_>>().join(", "))).with_param(field)),
        _ => Err(OpError::param("input", "not a List input")),
    }
}

fn target_name(a: &Assembly, t: ConfigTarget) -> String {
    match t {
        ConfigTarget::Instance(id) => a.instance(id).map(|i| i.name.clone()),
        ConfigTarget::Mate(id) => a.mate(id).map(|m| m.name.clone()),
        ConfigTarget::Pattern(id) => a.pattern(id).map(|p| p.name.clone()),
        ConfigTarget::Connector(id) => a.connectors.iter().find(|c| c.id == id).map(|c| c.name.clone()),
    }
    .unwrap_or_default()
}

/// API names of the configurable parameters.
const PARAMS: [(&str, &str); 19] = [
    ("suppressed", param::UNSUPPRESSED),
    ("offset", param::OFFSET),
    ("offset_x", param::OFFSET_X),
    ("offset_y", param::OFFSET_Y),
    ("offset_z", param::OFFSET_Z),
    ("rotation", param::ROTATION),
    ("flip_primary", param::FLIP),
    ("distance", param::DISTANCE),
    ("count", param::COUNT),
    ("distance2", param::DISTANCE_2),
    ("count2", param::COUNT_2),
    ("angle", param::ANGLE),
    ("realign", param::REALIGN),
    ("move", param::MOVE),
    ("translation_x", param::TRANSLATION[0]),
    ("translation_y", param::TRANSLATION[1]),
    ("translation_z", param::TRANSLATION[2]),
    ("rotation_axis", param::ROTATION_AXIS),
    ("reorient_secondary", param::REORIENT),
];

fn param_name(p: &str) -> String {
    PARAMS.iter().find(|x| x.1 == p).map(|x| x.0.to_string()).unwrap_or_else(|| p.to_string())
}

fn describe(a: &Assembly) -> Value {
    let mut v = super::describe_inputs(&a.configuration.inputs);
    v["configured"] = json!(a
        .configuration
        .configured
        .iter()
        .map(|c| {
            let vals: serde_json::Map<String, Value> = c
                .values
                .iter()
                .map(|(k, v)| {
                    let j = match v {
                        // Unsuppressed and the Z axes agreeing are stored; the
                        // API says suppressed and flipped (as the dialogs).
                        ParamValue::Bool(b) if c.param == param::UNSUPPRESSED || c.param == param::FLIP => json!(!b),
                        ParamValue::Bool(b) => json!(b),
                        ParamValue::Expr(e) => json!(e.text),
                        ParamValue::Text(t) => json!(t),
                        _ => Value::Null,
                    };
                    (k.clone(), j)
                })
                .collect();
            let mut j = json!({ "input": c.input, "param": param_name(&c.param), "values": vals });
            match c.target {
                ConfigTarget::Instance(id) => j["instance"] = json!(format!("inst:{}", id.0)),
                ConfigTarget::Mate(id) => j["mate"] = json!(format!("mate:{}", id.0)),
                ConfigTarget::Pattern(id) => j["pattern"] = json!(format!("pattern:{}", id.0)),
                ConfigTarget::Connector(id) => j["connector"] = json!(format!("mc:{}", id.0)),
            }
            j["name"] = json!(target_name(a, c.target));
            j
        })
        .collect::<Vec<_>>());
    v
}

fn edit(od: &mut OpenDoc, tab: TabId, desc: &str, f: impl FnOnce(&mut Assembly) -> Result<Value, OpError>) -> Result<crate::registry::OpOutput, OpError> {
    // On a copy first, so a failing edit changes nothing.
    let mut copy = asm(od, tab).clone();
    let mut v = f(&mut copy)?;
    od.session.edit_tab(tab, desc, |c| *c = TabContent::Assembly(Box::new(copy)))?;
    if !v.is_object() {
        v = json!({});
    }
    v["configuration"] = describe(asm(od, tab));
    Ok(v.into())
}

pub(super) fn list(ctx: &mut Ctx, a: &Args) -> Result<crate::registry::OpOutput, OpError> {
    let (od, tab) = target(ctx, a)?;
    let x = asm(od, tab);
    let mut v = describe(x);
    v["active"] = json!(values(od, tab, x).0);
    Ok(v.into())
}

pub(super) fn activate(ctx: &mut Ctx, args: &Args) -> Result<crate::registry::OpOutput, OpError> {
    let (od, tab) = target(ctx, args)?;
    let units = od.doc().settings.units;
    let a = asm(od, tab);
    let mut chosen = if args.bool_or("reset", false)? { Default::default() } else { od.active_config.get(&tab).cloned().unwrap_or_default() };
    for (key, v) in args.object("values")?.into_iter().flatten() {
        let field = format!("values.{key}");
        let id = find_input(a, key, &field)?;
        let input = a.configuration.inputs.iter().find(|i| i.id == id).expect("found");
        let value = match (&input.kind, v) {
            (ConfigInputKind::List { .. }, Value::String(o)) => find_option(a, &id, o, &field)?,
            (ConfigInputKind::Checkbox { .. }, Value::Bool(b)) => b.to_string(),
            (ConfigInputKind::Checkbox { .. }, Value::String(b)) if b == "true" || b == "false" => b.clone(),
            (ConfigInputKind::Variable { .. }, v) => {
                let t = text(v, &field)?;
                if let Some(msg) = config::value_error(input, &t, &units) {
                    return Err(OpError::param(&field, &msg));
                }
                config::typed_value(input, &t, &units)
            }
            (ConfigInputKind::Text { .. }, v) => text(v, &field)?,
            (ConfigInputKind::List { .. }, _) => return Err(OpError::param(&field, "a configuration id or name")),
            (ConfigInputKind::Checkbox { .. }, _) => return Err(OpError::param(&field, "true or false")),
        };
        chosen.0.insert(id, value);
    }
    od.active_config.insert(tab, chosen);
    if args.bool_or("remember", false)? {
        od.remember_config(tab);
    }
    let x = asm(od, tab);
    let mut v = json!({ "active": values(od, tab, x).0 });
    super::one_shot_note(ctx, &mut v);
    Ok(v.into())
}

pub(super) fn add_input(ctx: &mut Ctx, a: &Args) -> Result<crate::registry::OpOutput, OpError> {
    let (od, tab) = target(ctx, a)?;
    let kind = a.str("kind")?;
    let label = match kind {
        "list" => "List",
        "checkbox" => "Checkbox",
        "variable" => "Variable",
        _ => return Err(OpError::param("kind", "list, checkbox or variable")),
    };
    let name = a.opt_str("name")?.map(|n| n.trim_start_matches('#').to_string());
    if kind == "variable" && name.as_deref().is_some_and(|n| !noshape_model::variable_table::is_identifier(n)) {
        return Err(OpError::param("name", "Variable name must be a letter followed by a string of letters or numbers."));
    }
    let vkind = match a.opt_str("variable_kind")?.unwrap_or("LENGTH") {
        "ANGLE" => VariableKind::Angle,
        "INTEGER" => VariableKind::Integer,
        "REAL" => VariableKind::Real,
        "TEXT" => VariableKind::Text,
        _ => VariableKind::Length,
    };
    // Live's Checkbox dialog: a required Name, Default checked.
    if kind == "checkbox" && name.as_deref().is_none_or(|n| n.trim().is_empty()) {
        return Err(OpError::param("name", "a checkbox needs a name (its FeatureScript id is made from it)"));
    }
    let checked = a.bool_or("default", true)?;
    let value = a.get("value").map(|v| text(v, "value")).transpose()?;
    let range = super::range_arg(a)?;
    let units = od.doc().settings.units;
    edit(od, tab, config::ADD_INPUT, |x| {
        let id = asm_config::add_input(x, label, name.as_deref());
        if let Some(ConfigInputKind::Checkbox { default }) = x.configuration.inputs.iter_mut().find(|i| i.id == id).map(|i| &mut i.kind) {
            *default = checked;
        }
        if kind == "variable"
            && let Some(ConfigInputKind::Variable { kind: k, default, min, max }) = x.configuration.inputs.iter_mut().find(|i| i.id == id).map(|i| &mut i.kind)
        {
            *k = vkind;
            if let Some(v) = &value {
                *default = ExprValue::new(v.clone());
            }
            (*min, *max) = range.clone().unzip();
            config::complete_units(&mut x.configuration.inputs, &id, &units);
        }
        Ok(json!({ "input": id }))
    })
}

pub(super) fn edit_input(ctx: &mut Ctx, a: &Args) -> Result<crate::registry::OpOutput, OpError> {
    let (od, tab) = target(ctx, a)?;
    let id = find_input(asm(od, tab), a.str("input")?, "input")?;
    let range = super::range_arg(a)?;
    if range.is_some() && a.get("value").is_none() {
        return Err(OpError::param("range", "give `value` with `range`"));
    }
    let mut out = None;
    if let Some(n) = a.opt_str("name")? {
        let n = n.to_string();
        out = Some(edit(od, tab, config::RENAME_INPUT, |x| {
            asm_config::rename_input(x, &id, &n);
            Ok(json!({ "input": id }))
        })?);
    }
    if let Some(v) = a.get("value") {
        let v = text(v, "value")?;
        let units = od.doc().settings.units;
        out = Some(edit(od, tab, config::EDIT_VARIABLE_INPUT, |x| {
            config::edit_variable_input(&mut x.configuration.inputs, &id, ExprValue::new(v), range);
            config::complete_units(&mut x.configuration.inputs, &id, &units);
            Ok(json!({ "input": id }))
        })?);
    }
    out.ok_or_else(|| OpError::invalid("nothing to change: give `name` or `value`"))
}

pub(super) fn delete_input(ctx: &mut Ctx, a: &Args) -> Result<crate::registry::OpOutput, OpError> {
    let (od, tab) = target(ctx, a)?;
    let id = find_input(asm(od, tab), a.str("input")?, "input")?;
    edit(od, tab, config::DELETE_INPUT, |x| {
        x.delete_config_input(&id);
        Ok(json!({ "deleted": id }))
    })
}

pub(super) fn add_option(ctx: &mut Ctx, a: &Args) -> Result<crate::registry::OpOutput, OpError> {
    let (od, tab) = target(ctx, a)?;
    let id = find_input(asm(od, tab), a.str("input")?, "input")?;
    let name = a.str("name")?.trim().to_string();
    if name.is_empty() {
        return Err(OpError::param("name", "must not be empty"));
    }
    edit(od, tab, config::ADD_OPTION, |x| asm_config::add_option(x, &id, &name).map(|o| json!({ "option": o })).ok_or_else(|| OpError::param("input", "not a List input")))
}

pub(super) fn edit_option(ctx: &mut Ctx, a: &Args) -> Result<crate::registry::OpOutput, OpError> {
    let (od, tab) = target(ctx, a)?;
    let x = asm(od, tab);
    let input = find_input(x, a.str("input")?, "input")?;
    let option = find_option(x, &input, a.str("option")?, "option")?;
    // The Configuration panel's row menu (live workflow 24, as the Part Studio's).
    if a.bool_or("set_default", false)? {
        return edit(od, tab, config::SET_DEFAULT_OPTION, |x| {
            asm_config::set_default_option(x, &input, &option);
            Ok(json!({ "default": option }))
        });
    }
    if let Some(by) = a.get("move").and_then(|v| v.as_i64()) {
        return edit(od, tab, config::MOVE_OPTION, |x| {
            asm_config::move_option(x, &input, &option, by as isize);
            Ok(json!({ "moved": option }))
        });
    }
    if a.bool_or("duplicate", false)? {
        return edit(od, tab, config::DUPLICATE_OPTION, |x| asm_config::duplicate_option(x, &input, &option).map(|o| json!({ "option": o })).ok_or_else(|| OpError::param("option", "not found")));
    }
    if a.bool_or("delete", false)? {
        return edit(od, tab, config::DELETE_OPTION, |x| {
            asm_config::delete_option(x, &input, &option);
            Ok(json!({ "deleted": option }))
        });
    }
    let name = a.opt_str("name")?.ok_or_else(|| OpError::invalid("give `name` or `delete`"))?.trim().to_string();
    edit(od, tab, config::RENAME_OPTION, |x| {
        asm_config::rename_option(x, &input, &option, &name);
        Ok(json!({ "option": option }))
    })
}

/// The configured target and parameter of config_configure / set_value.
fn column(a: &Assembly, args: &Args) -> Result<(ConfigTarget, &'static str), OpError> {
    let p = args.str("param")?;
    let pid = PARAMS.iter().find(|x| x.0 == p).map(|x| x.1).ok_or_else(|| OpError::param("param", &format!("no configurable parameter `{p}`; one of: {}", PARAMS.iter().map(|x| x.0).collect::<Vec<_>>().join(", "))))?;
    let by = |name: &str, id: MateId, k: &str, prefix: &str| name == k || format!("{prefix}:{}", id.0) == k || id.0.to_string() == k;
    let t = match (args.opt_str("instance")?, args.opt_str("mate")?, args.opt_str("pattern")?, args.opt_str("connector")?) {
        (Some(i), None, None, None) => {
            if pid != param::UNSUPPRESSED {
                return Err(OpError::param("param", "an instance configures only `suppressed`"));
            }
            ConfigTarget::Instance(crate::ops::assembly::find_instance(a, i, "instance")?)
        }
        (None, Some(m), None, None) => ConfigTarget::Mate(a.mates.iter().find(|x| by(&x.name, x.id, m, "mate")).map(|x| x.id).ok_or_else(|| OpError::param("mate", "no such mate"))?),
        (None, None, Some(k), None) => ConfigTarget::Pattern(a.patterns.iter().filter(|x| matches!(x.kind, noshape_model::assembly::PatternKind::Linear { .. } | noshape_model::assembly::PatternKind::Circular { .. })).find(|x| by(&x.name, x.id, k, "pattern")).map(|x| x.id).ok_or_else(|| OpError::param("pattern", "no such linear or circular pattern"))?),
        (None, None, None, Some(k)) => ConfigTarget::Connector(a.connectors.iter().find(|x| by(&x.name, x.id, k, "mc")).map(|x| x.id).ok_or_else(|| OpError::param("connector", "no such mate connector"))?),
        _ => return Err(OpError::invalid("give one of `instance`, `mate`, `pattern` or `connector`")),
    };
    if a.config_param_value(t, pid).is_none() {
        return Err(OpError::param("param", &format!("{} has no {p}", target_name(a, t))));
    }
    Ok((t, pid))
}

pub(super) fn configure(ctx: &mut Ctx, args: &Args) -> Result<crate::registry::OpOutput, OpError> {
    let (od, tab) = target(ctx, args)?;
    let a = asm(od, tab);
    let input = find_input(a, args.str("input")?, "input")?;
    if !matches!(a.configuration.inputs.iter().find(|i| i.id == input).map(|i| &i.kind), Some(ConfigInputKind::List { .. } | ConfigInputKind::Checkbox { .. })) {
        return Err(OpError::param("input", "a List or Checkbox input"));
    }
    let (t, p) = column(a, args)?;
    if a.configuration.configured.iter().any(|c| c.target == t && c.param == p) {
        return Err(OpError::param("param", "already configured"));
    }
    let name = target_name(a, t);
    let desc = match t {
        ConfigTarget::Instance(_) => asm_config::configure_suppression_description(&name),
        ConfigTarget::Pattern(_) | ConfigTarget::Connector(_) if p == param::UNSUPPRESSED => asm_config::configure_suppression_description(&name),
        _ => asm_config::configure_mate_description(&name),
    };
    edit(od, tab, &desc, |x| {
        if asm_config::configure(x, &input, t, p) { Ok(json!({ "configured": param_name(p) })) } else { Err(OpError::param("param", "the mate has no such parameter")) }
    })
}

pub(super) fn set_value(ctx: &mut Ctx, args: &Args) -> Result<crate::registry::OpOutput, OpError> {
    let (od, tab) = target(ctx, args)?;
    let a = asm(od, tab);
    let (t, p) = column(a, args)?;
    let index = a.configuration.configured.iter().position(|c| c.target == t && c.param == p).ok_or_else(|| OpError::param("param", "not configured; use config_configure first"))?;
    let input = a.configuration.configured[index].input.clone();
    let key = match args.get("configuration").expect("required") {
        Value::Bool(b) => b.to_string(),
        Value::String(s) if s == "true" || s == "false" => s.clone(),
        Value::String(s) => find_option(a, &input, s, "configuration")?,
        _ => return Err(OpError::param("configuration", "configuration id/name or true/false")),
    };
    let raw = args.get("value").ok_or_else(|| OpError::param("value", "required"))?;
    let value = if noshape_model::assembly::config::param_is_bool(p) {
        let b = raw.as_bool().ok_or_else(|| OpError::param("value", "true or false"))?;
        // `suppressed` / flipped in the API; the column stores Unsuppressed /
        // the model's flag.
        ParamValue::Bool(if p == param::UNSUPPRESSED || p == param::FLIP { !b } else { b })
    } else {
        let given = text(raw, "value")?;
        let vars = noshape_model::assembly::eval::assembly_variables(od.doc(), a);
        ParamValue::Expr(ExprValue::new(param_dim(p).map_or(given.clone(), |dim| commit_text(&given, dim, &od.doc().settings.units, &vars))))
    };
    edit(od, tab, config::EDIT_CONFIGURED_VALUE, |x| {
        asm_config::set_cell(x, index, &key, value);
        Ok(json!({ "set": { "param": param_name(p), "configuration": key } }))
    })
}

/// Visibility conditions… of an assembly input.
pub(super) fn visibility(ctx: &mut Ctx, a: &Args) -> Result<crate::registry::OpOutput, OpError> {
    let (od, tab) = target(ctx, a)?;
    let x = asm(od, tab);
    let input = find_input(x, a.str("input")?, "input")?;
    let v = super::visibility_arg(a)?;
    super::check_visibility(&x.configuration.inputs, &input, &v)?;
    edit(od, tab, config::EDIT_VISIBILITY, |x| {
        asm_config::set_visibility(x, &input, v);
        Ok(json!({ "input": input }))
    })
}

/// The configuration inputs of an instance's source: a Part Studio or
/// assembly of this document, or of a version of it (Change to version).
fn source_inputs(od: &OpenDoc, i: &noshape_model::assembly::Instance) -> Vec<noshape_model::configuration::ConfigInput> {
    use noshape_model::assembly::InstanceSource as S;
    let of_tab = |d: &noshape_model::Document, tab: &str| match d.tabs.iter().find(|t| t.id.to_string() == tab).map(|t| &t.content) {
        Some(TabContent::PartStudio(ps)) => ps.configuration.inputs.clone(),
        Some(TabContent::Assembly(x)) => x.configuration.inputs.clone(),
        _ => Vec::new(),
    };
    match &i.source {
        S::Part { studio, .. } | S::PartStudio { studio, .. } | S::MirroredPart { studio, .. } | S::Sketch { studio, .. } => of_tab(od.doc(), &studio.to_string()),
        S::Assembly { assembly, .. } => of_tab(od.doc(), &assembly.to_string()),
        S::External { key, .. } => crate::derived::ExternalRef::parse(key)
            .filter(|r| crate::derived::same_document(&r.path, &od.session.path))
            .and_then(|r| {
                let d = noshape_model::Document::from_blobs(&od.session.store.read_all(r.microversion).ok()?).ok()?;
                Some(of_tab(&d, &r.tab))
            })
            .unwrap_or_default(),
        S::Standard { .. } | S::DerivedMirror { .. } => Vec::new(),
    }
}

/// Input propagation… of an assembly input to its instances.
pub(super) fn propagate(ctx: &mut Ctx, a: &Args) -> Result<crate::registry::OpOutput, OpError> {
    if a.get("features").is_some() {
        return Err(OpError::param("features", "Part Studios only; an assembly's input propagates to instances (`instances`)"));
    }
    let (od, tab) = target(ctx, a)?;
    let x = asm(od, tab).clone();
    let input = find_input(&x, a.str("input")?, "input")?;
    let candidates = asm_config::propagation_candidates(&x, &input, &|i| source_inputs(od, i));
    if candidates.is_empty() {
        return Err(OpError::param("input", "no instance's source has a List or Checkbox input with this id"));
    }
    let picks: Vec<(String, noshape_model::assembly::InstanceId)> = match a.opt_array("instances")? {
        Some(list) => list
            .iter()
            .enumerate()
            .map(|(k, v)| {
                let field = format!("instances[{k}]");
                let id = crate::ops::assembly::find_instance(&x, v.as_str().unwrap_or_default(), &field)?;
                candidates.iter().find(|c| c.0 == id).map(|c| (input.clone(), c.0)).ok_or_else(|| OpError::param(&field, "not an instance this input can propagate to"))
            })
            .collect::<Result<_, _>>()?,
        None => candidates.iter().map(|c| (input.clone(), c.0)).collect(),
    };
    let out = edit(od, tab, config::INPUT_PROPAGATION, |x| {
        asm_config::propagate_inputs(x, &picks);
        Ok(json!({}))
    })?;
    let x = asm(od, tab).clone();
    let mut v = out.value;
    v["candidates"] = json!(asm_config::propagation_candidates(&x, &input, &|i| source_inputs(od, i)).iter().map(|c| json!({ "instance": format!("inst:{}", c.0.0), "name": c.1, "propagated": c.2 })).collect::<Vec<_>>());
    Ok(v.into())
}

/// Input ⋯ › Copy input: "<name> copy" after the others.
pub(super) fn duplicate_input(ctx: &mut Ctx, a: &Args) -> Result<crate::registry::OpOutput, OpError> {
    let (od, tab) = target(ctx, a)?;
    let input = find_input(asm(od, tab), a.str("input")?, "input")?;
    edit(od, tab, asm_config::COPY_INPUT, |x| {
        let before: Vec<String> = x.configuration.inputs.iter().map(|i| i.id.clone()).collect();
        asm_config::duplicate_input(x, &input);
        let new = x.configuration.inputs.iter().find(|i| !before.contains(&i.id)).map(|i| i.id.clone());
        Ok(json!({ "input": new }))
    })
}
