//! Default tolerances: what a Part Studio's Default sizes go by, and a Variable Studio's rules for them.

use super::{doc_field, edit_studio, s, sketch, studio_target, tab_field};
use crate::error::OpError;
use crate::registry::{Args, Op, OpOutput, opt, req};
use crate::{Ctx, OpenDoc, doc};
use noshape_model::annotations::PRECISION_STANDARD;
use noshape_model::document::{Document, TabContent, TabId};
use noshape_model::tolerance_rules::{AppliedTolerances, Deviation, PRECISIONS, Rule, RuleType, Sizes, ToleranceClass, ToleranceRule, sorted};
use noshape_units::UnitPrefs;
use serde_json::{Value, json};

pub fn ops() -> Vec<Op> {
    let amount = json!({ "description": "A number (workspace units) or an expression like \"0.3 mm\", both ways; or {\"upper\", \"lower\"}, what is added to the size for its largest and its smallest: {\"upper\": 0.3, \"lower\": -0.1}.", "type": ["number", "string", "object"] });
    let rules = json!({ "type": "array", "items": { "type": "object", "properties": {
        "type": { "type": "string", "enum": RULE_TYPES.map(|(name, _)| name) },
        "name": { "type": "string", "description": "custom_linear, custom_angular: the class's name (default Untitled)." },
        "class_id": { "type": "string", "description": "custom_linear, custom_angular: the 'schemaClass' a custom feature gives its sizes in setDimensionedEntities (default untitled)." },
        "constant": amount,
        "precision": { "type": "array", "items": amount, "minItems": 8, "maxItems": 8, "description": "One for a size with the workspace's decimals, then with 0, 1, … 6 of its own." },
        "range": { "type": "array", "items": { "type": "object", "properties": { "up_to": { "type": ["number", "string"] }, "over": { "type": ["number", "string"] }, "tolerance": amount }, "required": ["tolerance"], "description": "`up_to` or `over`, and the tolerance of those sizes." }, "minItems": 1 },
    }, "required": ["type"] } });
    vec![
        Op {
            group: "part",
            verb: "default_tolerances",
            summary: "A Part Studio's default tolerances (Model definitions): read, select, remove",
            description: "Model definitions › Select default tolerances… and the field's Remove: `standard` is what every dimension whose tolerance type is Default gets: one of the library's (ISO 2768-c, ISO 2768-f, ISO 2768-m, ISO 2768-v, Precision (.xxx default)) or a Variable Studio with tolerance rules (variable_tolerances); \"none\" removes it. `document` + `version` take another document's Variable Studio at a named version. Replies with the `standard` applied (and the `version` of another document's), its `tolerances` (the Default tolerances section) and the `characteristics` (Type, Nominal value, Tolerance, Upper limit, Lower limit). Without `standard`, only reads.",
            fields: vec![
                doc_field(),
                tab_field(),
                opt("standard", s(), "The default tolerances: a library name, a Variable Studio's name or id, or \"none\" (default: read them)."),
                opt("document", s(), "Another .noshape document's Variable Studio (with `version`)."),
                opt("version", s(), "With `document`: the name of one of its versions."),
            ],
            mutates: true,
            destructive: false,
            run: default_tolerances,
        },
        Op {
            group: "variable",
            verb: "tolerances",
            summary: "A Variable Studio's default tolerance rules (Edit default tolerances): read, set",
            description: "What the pencil beside a Part Studio's Default tolerances section edits: per type of size (linear, angular, chamfer_angle, chamfer_distance, fillet_radius; custom_linear and custom_angular, a class of a custom feature's sizes, as often as you like) one rule: `constant` (one tolerance), `precision` (by the size's decimals) or `range` (by the size: the nearest `up_to` above it, else the nearest `over` below it, else none). Without a rule of their own, chamfer distances and fillet radii go by the linear one. `rules` replaces them all, [] takes them out; they are kept in the order of the types above, ranges by size. One edit (\"Edit default tolerances\"). Without `rules`, only reads. A Part Studio goes by them once part_default_tolerances selects the studio.",
            fields: vec![doc_field(), req("tab", s(), "The Variable Studio, by name or id."), opt("rules", rules, "The rules.")],
            mutates: true,
            destructive: false,
            run: studio_tolerances,
        },
    ]
}

const RULE_TYPES: [(&str, RuleType); 7] = [
    ("linear", RuleType::Linear),
    ("angular", RuleType::Angular),
    ("chamfer_angle", RuleType::ChamferAngle),
    ("chamfer_distance", RuleType::ChamferDistance),
    ("fillet_radius", RuleType::FilletRadius),
    ("custom_linear", RuleType::CustomLinear),
    ("custom_angular", RuleType::CustomAngular),
];

/// The picker's ISO 2768-1 grades and its Precision type; "none" is the field's Remove.
const STANDARDS: [&str; 6] = ["ISO 2768-c", "ISO 2768-f", "ISO 2768-m", "ISO 2768-v", PRECISION_STANDARD, "none"];

fn default_tolerances(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let (od, tab) = studio_target(ctx, a)?;
    let source = (a.opt_str("document")?, a.opt_str("version")?);
    match a.opt_str("standard")? {
        Some(want) => {
            let standard = chosen(od.doc(), want, source)?;
            if doc::studio(od.doc(), tab)?.default_tolerances != standard {
                let step = if standard.is_some() { "Select default tolerances" } else { "Remove default tolerances" };
                edit_studio(od, tab, step, |ps| {
                    ps.default_tolerances = standard;
                    Ok(())
                })?;
            }
        }
        None if source != (None, None) => return Err(OpError::param("standard", "required with `document`: the Variable Studio")),
        None => {}
    }
    let ps = doc::studio(od.doc(), tab)?;
    let applied = AppliedTolerances::of(od.doc(), ps.default_tolerances.as_deref());
    let groups = applied.as_ref().map(|a| a.groups(&od.doc().settings.units)).unwrap_or_default();
    let tolerances: Vec<Value> = groups.iter().map(|g| json!({ "title": g.title, "rows": g.rows })).collect();
    let version = ps.default_tolerances.as_deref().and_then(crate::derived::ExternalRef::parse).and_then(|r| crate::workspace_update::version_label(&r));
    Ok(json!({ "standard": applied.as_ref().map(AppliedTolerances::name), "version": version, "tolerances": tolerances, "characteristics": crate::export::inspection_rows(od.doc(), ps) }).into())
}

/// What a Part Studio keeps for `want`: a library name, a Variable Studio's key, nothing for "none".
fn chosen(doc: &Document, want: &str, source: (Option<&str>, Option<&str>)) -> Result<Option<String>, OpError> {
    match source {
        (Some(path), Some(version)) => {
            let (path, v, snapshot) = crate::derived::named_version(path, version)?;
            let tab = variable_studio(&snapshot, want).ok_or_else(|| unknown(&snapshot, want, &[]))?;
            Ok(Some(crate::derived::ExternalRef { path, microversion: v.microversion, tab: tab.to_string() }.key()))
        }
        (Some(_), None) => Err(OpError::param("version", "required with `document`: one of its named versions")),
        (None, Some(_)) => Err(OpError::param("document", "required with `version`")),
        (None, None) => match STANDARDS.into_iter().find(|t| t.eq_ignore_ascii_case(want)) {
            Some("none") => Ok(None),
            Some(known) => Ok(Some(known.into())),
            None => Ok(Some(variable_studio(doc, want).ok_or_else(|| unknown(doc, want, &STANDARDS))?.to_string())),
        },
    }
}

fn variable_studio(doc: &Document, key: &str) -> Option<TabId> {
    let id = doc::find_tab(doc, key).ok()?;
    matches!(doc.tab(id)?.content, TabContent::VariableStudio(_)).then_some(id)
}

fn unknown(doc: &Document, want: &str, standards: &[&str]) -> OpError {
    let studios = doc.tabs.iter().filter(|t| matches!(t.content, TabContent::VariableStudio(_))).map(|t| t.name.as_str());
    let known: Vec<&str> = standards.iter().copied().chain(studios).collect();
    let known = if known.is_empty() { "the document has no Variable Studio".into() } else { format!("one of: {}", known.join(", ")) };
    OpError::param("standard", &format!("no default tolerances `{want}`; {known}"))
}

fn studio_tolerances(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let od = ctx.doc(a.opt_str("doc")?)?;
    let tab = variable_studio(od.doc(), a.str("tab")?).ok_or_else(|| OpError::param("tab", "not a Variable Studio of the document"))?;
    let units = od.doc().settings.units;
    if let Some(list) = a.opt_array("rules")? {
        let rules = list.iter().enumerate().map(|(i, v)| rule(v, &format!("rules[{i}]"), &units)).collect::<Result<Vec<_>, _>>()?;
        if let Some(i) = (1..rules.len()).filter(|i| !rules[*i].kind.is_custom()).find(|i| rules[..*i].iter().any(|r| r.kind == rules[*i].kind)) {
            return Err(OpError::param(&format!("rules[{i}].type"), "has a rule already"));
        }
        let rules = sorted(rules);
        if studio_rules(od, tab) != rules {
            od.session.edit_tab(tab, "Edit default tolerances", |c| {
                if let TabContent::VariableStudio(v) = c {
                    v.tolerances = rules;
                }
            })?;
        }
    }
    let rules: Vec<Value> = studio_rules(od, tab).iter().map(|r| rule_json(r, &units)).collect();
    Ok(json!({ "studio": od.doc().tab(tab).map(|t| t.name.clone()), "rules": rules }).into())
}

fn studio_rules(od: &OpenDoc, tab: TabId) -> Vec<ToleranceRule> {
    match od.doc().tab(tab).map(|t| &t.content) {
        Some(TabContent::VariableStudio(v)) => v.tolerances.clone(),
        _ => Vec::new(),
    }
}

fn rule(v: &Value, at: &str, units: &UnitPrefs) -> Result<ToleranceRule, OpError> {
    let field = |name: &str| format!("{at}.{name}");
    let types = || RULE_TYPES.map(|(name, _)| name).join(", ");
    let kind = v["type"].as_str().and_then(|t| RULE_TYPES.into_iter().find(|(name, _)| *name == t)).ok_or_else(|| OpError::param(&field("type"), &format!("one of: {}", types())))?.1;
    let class = kind.is_custom().then(ToleranceClass::default);
    let own = |name: &str| v[name].as_str().map(str::trim).filter(|n| !n.is_empty()).map(String::from);
    if let Some(name) = ["name", "class_id"].into_iter().find(|n| class.is_none() && !v[*n].is_null()) {
        return Err(OpError::param(&field(name), "only a custom class has one"));
    }
    let class = class.map(|c| ToleranceClass { name: own("name").unwrap_or(c.name), id: own("class_id").unwrap_or(c.id) });
    let given: Vec<&str> = ["constant", "precision", "range"].into_iter().filter(|k| !v[*k].is_null()).collect();
    let [form] = given[..] else { return Err(OpError::param(at, "one of `constant`, `precision` and `range`")) };
    let at = field(form);
    let list = || v[form].as_array().filter(|l| !l.is_empty()).ok_or_else(|| OpError::param(&at, "a list"));
    let rule = match form {
        "constant" => Rule::Constant(deviation(&v[form], kind, &at, units)?),
        "precision" => {
            let rows = list()?.iter().enumerate().map(|(i, v)| deviation(v, kind, &format!("{at}[{i}]"), units)).collect::<Result<Vec<_>, _>>()?;
            Rule::Precision(rows.try_into().map_err(|_| OpError::param(&at, &format!("one for each of: {}", PRECISIONS.join(", "))))?)
        }
        _ => {
            let rows = list()?.iter().enumerate().map(|(i, v)| {
                let at = format!("{at}[{i}]");
                let limit = |name: &str| not_below_zero(amount(&v[name], kind, &format!("{at}.{name}"), units)?, &format!("{at}.{name}"));
                let sizes = match (v["up_to"].is_null(), v["over"].is_null()) {
                    (false, true) => Sizes::UpTo(limit("up_to")?),
                    (true, false) => Sizes::Over(limit("over")?),
                    _ => return Err(OpError::param(&at, "either `up_to` or `over`")),
                };
                Ok((sizes, deviation(&v["tolerance"], kind, &format!("{at}.tolerance"), units)?))
            });
            Rule::Range(rows.collect::<Result<Vec<_>, OpError>>()?)
        }
    };
    Ok(ToleranceRule { kind, class, rule })
}

fn deviation(v: &Value, kind: RuleType, at: &str, units: &UnitPrefs) -> Result<Deviation, OpError> {
    if !v.is_object() {
        return not_below_zero(amount(v, kind, at, units)?, at).map(Deviation::both);
    }
    let side = |name: &str| amount(&v[name], kind, &format!("{at}.{name}"), units);
    Ok(Deviation { upper: side("upper")?, lower: side("lower")? })
}

fn amount(v: &Value, kind: RuleType, at: &str, units: &UnitPrefs) -> Result<f64, OpError> {
    if kind.is_angle() { sketch::angle_value(v, units) } else { sketch::length_value(v, units) }.map_err(|e| e.with_param(at))
}

fn not_below_zero(value: f64, at: &str) -> Result<f64, OpError> {
    if value < 0. { Err(OpError::param(at, "not below 0")) } else { Ok(value) }
}

/// A rule as `rules` takes it, in workspace units.
fn rule_json(r: &ToleranceRule, units: &UnitPrefs) -> Value {
    let factor = units.si_factor(r.kind.dim());
    let number = |v: f64| json!((v / factor * 1e9).round() / 1e9);
    let sides = |d: Deviation| if d.is_symmetrical() { number(d.upper) } else { json!({ "upper": number(d.upper), "lower": number(d.lower) }) };
    let mut out = json!({ "type": RULE_TYPES.iter().find(|(_, k)| *k == r.kind).map(|(name, _)| *name) });
    if let Some(class) = &r.class {
        out["name"] = json!(class.name);
        out["class_id"] = json!(class.id);
    }
    match &r.rule {
        Rule::Constant(d) => out["constant"] = sides(*d),
        Rule::Precision(rows) => out["precision"] = rows.iter().map(|d| sides(*d)).collect(),
        Rule::Range(rows) => out["range"] = rows.iter().map(|(sizes, d)| json!({ (if matches!(sizes, Sizes::UpTo(_)) { "up_to" } else { "over" }): number(sizes.limit()), "tolerance": sides(*d) })).collect(),
    }
    out
}
