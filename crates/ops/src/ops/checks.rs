//! What a regeneration leaves to look at: failed features, and those that are OK without all of their selections.

use super::{api_status, doc_field};
use crate::error::OpError;
use crate::registry::{Args, Op, OpOutput};
use crate::{Ctx, OpenDoc};
use noshape_model::assembly::{Assembly, MateId};
use noshape_model::assembly::eval::AssemblyResult;
use noshape_model::display::{FeatureState, FeatureStatus, StudioDisplay};
use noshape_model::document::{TabContent, TabId};
use noshape_model::params::{ParamValue, ParamValues};
use noshape_model::partstudio::{Feature, PartStudio};
use serde_json::{Map, Value, json};

pub fn ops() -> Vec<Op> {
    vec![Op {
        group: "document",
        verb: "check",
        summary: "Check a whole document: every failed feature, mate and instance, and every feature with a missing selection",
        description: "Regenerates every Part Studio and solves every Assembly (drawings aren't checked). `ok` is true when nothing failed and no selection is missing. `tabs` lists the others, each with `failed` (feature or mate, name, message) and `warnings`: features whose status is Ok or Warning but need a look, as the ⚠ in the feature list. A feature that lost one of several selections stays Ok, as in Onshape, and does its work on the rest: its message is \"1 missing selection\", and `missing_ids` names the lost ids by parameter.",
        fields: vec![doc_field()],
        mutates: false,
        destructive: false,
        run: check,
    }]
}

/// The message a feature's row shows: its own, else how many selections it lost.
pub(super) fn message(s: &FeatureState) -> Option<String> {
    s.message.clone().or_else(|| (s.missing > 0).then(|| noshape_model::regen::missing_text(s.missing)))
}

/// The lost selections of `f`, by the parameter that holds them.
pub(super) fn missing_ids(f: &Feature, s: &FeatureState) -> Option<Value> {
    fn walk(values: &ParamValues, s: &FeatureState, out: &mut Map<String, Value>) {
        for (param, value) in &values.0 {
            match value {
                ParamValue::Query(q) => {
                    let lost: Vec<Value> = q.iter().filter(|r| s.missing_refs.contains(r)).map(|r| json!(crate::refs::to_id(r))).collect();
                    if lost.is_empty() {
                        continue;
                    }
                    if let Some(list) = out.entry(param.to_string()).or_insert_with(|| json!([])).as_array_mut() {
                        list.extend(lost);
                    }
                }
                ParamValue::Array(rows) => rows.iter().for_each(|row| walk(row, s, out)),
                _ => {}
            }
        }
    }
    let mut out = Map::new();
    walk(&f.params, s, &mut out);
    (!out.is_empty()).then_some(Value::Object(out))
}

/// The features that failed, and those that didn't but need a look.
pub(super) fn to_look_at(ps: &PartStudio, display: &StudioDisplay) -> (Vec<Value>, Vec<Value>) {
    let (mut failed, mut warnings) = (Vec::new(), Vec::new());
    for f in &ps.features {
        let Some(s) = display.feature_state(f.id) else { continue };
        let status = api_status(s);
        let error = status == FeatureStatus::Error;
        if !error && status != FeatureStatus::Warning && s.missing == 0 {
            continue;
        }
        let mut row = json!({ "feature": f.id.to_string(), "name": f.name, "message": message(s), "faulty_params": s.faulty });
        if s.missing > 0 {
            row["missing_selections"] = json!(s.missing);
        }
        if let Some(ids) = missing_ids(f, s) {
            row["missing_ids"] = ids;
        }
        if error { failed.push(row) } else { warnings.push(row) }
    }
    (failed, warnings)
}

/// What the instance list marks with an error.
fn assembly_failures(a: &Assembly, r: &AssemblyResult) -> Vec<Value> {
    let row = |id: MateId, name: Option<&str>, message: Option<&str>| json!({ "feature": format!("mate:{}", id.0), "name": name, "message": message });
    let instances = r.nodes.iter().filter_map(|n| {
        let e = n.error.as_deref()?;
        let path: Vec<String> = n.path.iter().map(|i| format!("inst:{}", i.0)).collect();
        Some(json!({ "instance": path.join(" > "), "name": n.name, "message": e }))
    });
    let mates = r.mates.iter().filter(|m| !m.ok && !m.inactive).map(|m| row(m.id, a.mate(m.id).map(|x| x.name.as_str()), m.message.as_deref()));
    let relations = r.relations.iter().filter(|x| !x.ok && !x.inactive).map(|x| row(x.id, a.relations.iter().find(|y| y.id == x.id).map(|y| y.name.as_str()), x.message.as_deref()));
    let connectors = r.connectors.iter().filter(|c| c.message.is_some() && c.frame.is_none()).map(|c| row(c.id, a.connector(c.id).map(|x| x.name.as_str()), c.message.as_deref()));
    let patterns = r.pattern_errors.iter().map(|(id, m)| row(*id, a.pattern(*id).map(|p| p.name.as_str()), Some(m)));
    instances.chain(mates).chain(relations).chain(connectors).chain(patterns).collect()
}

fn check_tab(od: &mut OpenDoc, tab: TabId) -> Result<(Vec<Value>, Vec<Value>), OpError> {
    match od.doc().tab(tab).map(|t| &t.content) {
        Some(TabContent::PartStudio(_)) => {
            let r = od.regenerate(tab, None)?;
            Ok(to_look_at(crate::doc::studio(od.doc(), tab)?, &r.display))
        }
        Some(TabContent::Assembly(_)) => {
            let (a, r) = super::assembly::solved(od, tab)?;
            Ok((assembly_failures(&a, &r), Vec::new()))
        }
        _ => Ok((Vec::new(), Vec::new())),
    }
}

fn check(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let od = ctx.doc(a.opt_str("doc")?)?;
    let tabs: Vec<(TabId, String)> = od.doc().tabs.iter().filter(|t| matches!(t.content, TabContent::PartStudio(_) | TabContent::Assembly(_))).map(|t| (t.id, t.name.clone())).collect();
    let mut found = Vec::new();
    for (tab, name) in &tabs {
        let (failed, warnings) = check_tab(od, *tab)?;
        if !failed.is_empty() || !warnings.is_empty() {
            found.push(json!({ "tab": tab.to_string(), "name": name, "failed": failed, "warnings": warnings }));
        }
    }
    Ok(json!({ "ok": found.is_empty(), "checked": tabs.len(), "tabs": found }).into())
}
