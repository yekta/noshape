//! Bill of materials of an Assembly (the right strip's "BOM Table" panel,
//! live assembly/181–187): BOM type Flattened / Structured, the default
//! columns Item | Quantity | Part number | Description plus the "Add column"
//! properties, the ⋯ options (Show excluded/suppressed, Show top level
//! assembly row), Copy table and Export to CSV. Cell edits write the
//! part's (or subassembly's) Properties, like Onshape.

use super::eval::AssemblyResult;
use super::standard::StandardSpec;
use super::eval::InstancePath;
use super::{Assembly, BomBehavior, InstanceSource};
pub use noshape_model_data::assembly::bom::*;
use crate::configuration::ConfigValues;
use crate::document::{Document, TabContent, TabId};
use crate::partstudio::{PartProperties, RELEASE_STATES};
use crate::display::BodyKind;
use crate::reference::BodyId;





/// Cell texts (live 374–375).
pub const NO_VALUE: &str = "No value";
pub const NOT_APPLICABLE: &str = "N/A";
pub const NO_MATERIAL: &str = "- None -";

/// Default unit of measure of a part.
pub const DEFAULT_UNIT_OF_MEASURE: &str = "Each";





/// What a BOM row stands for.
#[derive(Clone, Debug, PartialEq)]
pub enum BomSource {
    /// A part of a Part Studio of this document.
    Part { studio: TabId, body: BodyId, config: ConfigValues, mirrored: bool },
    /// A part of another document (read-only properties).
    External { key: String, body: Option<BodyId>, config: ConfigValues },
    /// Standard content.
    Standard(StandardSpec),
    /// A subassembly (Assembly tab of this document) in its instance's configuration.
    Assembly { tab: TabId, config: ConfigValues },
    /// An Assembly of another document (read-only properties).
    ExternalAssembly { key: String, config: ConfigValues },
}

impl BomSource {
    /// A subassembly row (this document's or another's).
    pub fn is_assembly(&self) -> bool {
        matches!(self, BomSource::Assembly { .. } | BomSource::ExternalAssembly { .. })
    }
}

/// One BOM row.
#[derive(Clone, Debug)]
pub struct BomLine {
    /// Item number ("1", "2", "3.1"); "--" for excluded rows and the
    /// assembly name for the top level assembly row (live).
    pub item: Option<String>,
    /// Nesting level (Structured).
    pub depth: usize,
    pub source: BomSource,
    pub name: String,
    pub quantity: usize,
    /// The instances the row counts.
    pub instances: Vec<InstancePath>,
    /// Excluded from BOMs (Item "--", at the end) or suppressed in this one (Item "--*", at its own place); only listed
    /// with Show excluded/suppressed.
    pub excluded: bool,
    /// Suppressed in its Assembly's BOM alone (Suppress from this BOM).
    pub suppressed: bool,
    /// The top level assembly row.
    pub top_level: bool,
    /// Has child rows (Structured subassembly).
    pub has_children: bool,
    /// Mass of one piece in kg, worked out when the table has the Mass column; None where a part has none.
    pub mass: Option<f64>,
}

/// One part / subassembly use found while walking the assembly tree.
struct Use {
    source: BomSource,
    name: String,
    path: InstancePath,
    excluded: bool,
    /// Taken out of its Assembly's own BOM (`BomSettings::suppressed`).
    suppressed: bool,
    /// Subassembly children (Structured).
    children: Vec<Use>,
    behavior: BomBehavior,
    /// In kg: an assembly's Mass override, then what [`weigh`] gives.
    mass: Option<f64>,
}

/// A part's properties in configuration `config`: its own, with its configured properties for that configuration.
fn part_props<'a>(doc: &'a Document, studio: TabId, body: &BodyId, config: &ConfigValues) -> Option<std::borrow::Cow<'a, PartProperties>> {
    match doc.tab(studio).map(|t| &t.content) {
        Some(TabContent::PartStudio(ps)) => crate::configured_properties::part_properties_in(ps, body, config),
        _ => None,
    }
}

/// The property `kind` a custom feature gave `line`'s part (its first instance's Part Studio result); none for a copy
/// of standard content (`PartStudio::standard_content`).
fn feature_property(doc: &Document, result: &AssemblyResult, line: &BomLine, kind: &str) -> Option<String> {
    let BomSource::Part { studio, body, .. } = &line.source else { return None };
    if matches!(doc.tab(*studio).map(|t| &t.content), Some(TabContent::PartStudio(ps)) if ps.standard_content) {
        return None;
    }
    let path = line.instances.first()?;
    result.occurrences.iter().find(|o| &o.path == path && &o.body == body)?.context.feature_property(body, kind)
}

/// A part of another document's properties, from its pinned document.
fn external_props<'a>(result: &'a AssemblyResult, key: &str, body: &BodyId, config: &ConfigValues) -> Option<std::borrow::Cow<'a, PartProperties>> {
    let (d, tab) = result.external_docs.get(key)?;
    part_props(d, *tab, body, config)
}

/// The properties of an occurrence's part in its instance's configuration, also of another document's part.
pub fn occurrence_props<'a>(doc: &'a Document, result: &'a AssemblyResult, o: &super::eval::PartOccurrence) -> Option<std::borrow::Cow<'a, PartProperties>> {
    match &o.external {
        Some(key) => external_props(result, key, &o.body, &o.config),
        None => part_props(doc, o.studio, &o.body, &o.config),
    }
}

/// `config` without the entries a Part Studio's defaults give anyway (or
/// that aren't its inputs): instances in the same configuration share one
/// BOM row however their values were stored (qa5 CA6).
pub fn canonical_config(doc: &Document, studio: TabId, config: &ConfigValues) -> ConfigValues {
    let Some(TabContent::PartStudio(ps)) = doc.tab(studio).map(|t| &t.content) else { return config.clone() };
    // Inputs excluded from properties count as their default in the BOM.
    let excluded = |k: &str| ps.configuration.inputs.iter().any(|i| i.id == k && i.excluded);
    let mut values = changed_values(&ps.configuration.inputs, config);
    values.0.retain(|k, _| !excluded(k));
    values
}

/// `config` without the entries that `inputs`' defaults give anyway (or that aren't among them).
pub fn changed_values(inputs: &[crate::configuration::ConfigInput], config: &ConfigValues) -> ConfigValues {
    let defaults = crate::configuration::Configuration { inputs: inputs.to_vec(), configured: Vec::new() }.defaults();
    // "10 mm" typed into a variable input equals a "10mm" default.
    let same = |a: &str, b: &str| {
        a.trim() == b.trim()
            || match (noshape_units::evaluate(a, &noshape_units::EmptyScope), noshape_units::evaluate(b, &noshape_units::EmptyScope)) {
                (Ok(x), Ok(y)) => x.dim == y.dim && (x.value - y.value).abs() <= 1e-12 * x.value.abs().max(y.value.abs()).max(1.0),
                _ => false,
            }
    };
    ConfigValues(config.0.iter().filter(|(k, v)| defaults.0.get(*k).is_some_and(|d| !same(d, v))).map(|(k, v)| (k.clone(), v.clone())).collect())
}

fn assembly_of(doc: &Document, tab: TabId) -> Option<&Assembly> {
    match doc.tab(tab).map(|t| &t.content) {
        Some(TabContent::Assembly(a)) => Some(a),
        _ => None,
    }
}

/// Part name of an occurrence of `path` with `body` (solved result), else
/// the part's Properties name.
fn part_name(doc: &Document, result: &AssemblyResult, path: &InstancePath, studio: Option<TabId>, body: &BodyId) -> String {
    if let Some(o) = result.occurrences.iter().find(|o| &o.path == path && &o.body == body) {
        return o.body_name.clone();
    }
    if let Some(o) = result.occurrences.iter().find(|o| Some(o.studio) == studio && &o.body == body) {
        return o.body_name.clone();
    }
    studio.and_then(|s| part_props(doc, s, body, &ConfigValues::default())).and_then(|p| p.name.clone()).unwrap_or_else(|| "Part".into())
}

fn walk(doc: &Document, asm: &Assembly, prefix: &InstancePath, result: &AssemblyResult, depth: usize, out: &mut Vec<Use>) {
    if depth > 16 {
        return;
    }
    for inst in &asm.instances {
        let mut path = prefix.clone();
        path.push(inst.id);
        // A suppressed instance is not in the BOM at all, even with Show
        // excluded/suppressed (live).
        if inst.suppressed || result.node(&path).is_some_and(|n| n.suppressed) {
            continue;
        }
        let from = out.len();
        match &inst.source {
            InstanceSource::Part { studio, body, config } | InstanceSource::MirroredPart { studio, body, config, .. } => {
                let excluded = part_props(doc, *studio, body, config).is_some_and(|p| p.meta.exclude_from_bom);
                let mirrored = matches!(inst.source, InstanceSource::MirroredPart { .. });
                let mut name = part_name(doc, result, &path, Some(*studio), body);
                if mirrored {
                    name = format!("{name} (mirrored)");
                }
                out.push(Use { source: BomSource::Part { studio: *studio, body: body.clone(), config: canonical_config(doc, *studio, config), mirrored }, name, path, excluded, suppressed: false, children: Vec::new(), behavior: BomBehavior::default(), mass: None });
            }
            InstanceSource::PartStudio { studio, config } => {
                // Every solid / surface part of the rigid Part Studio instance.
                for o in result.occurrences.iter().filter(|o| o.path == path && o.kind != BodyKind::Wire) {
                    let excluded = part_props(doc, *studio, &o.body, config).is_some_and(|p| p.meta.exclude_from_bom);
                    out.push(Use { source: BomSource::Part { studio: *studio, body: o.body.clone(), config: canonical_config(doc, *studio, config), mirrored: false }, name: o.body_name.clone(), path: path.clone(), excluded, suppressed: false, children: Vec::new(), behavior: BomBehavior::default(), mass: None });
                }
            }
            // A Derived mirror: each of its parts as drawn (a Transform copy the source's part, a Derived one the
            // "-Mirrored" Part Studio's).
            InstanceSource::DerivedMirror { .. } => {
                for o in result.occurrences.iter().filter(|o| o.path.starts_with(&path)) {
                    let excluded = part_props(doc, o.studio, &o.body, &o.config).is_some_and(|p| p.meta.exclude_from_bom);
                    out.push(Use { source: BomSource::Part { studio: o.studio, body: o.body.clone(), config: canonical_config(doc, o.studio, &o.config), mirrored: false }, name: o.body_name.clone(), path: o.path.clone(), excluded, suppressed: false, children: Vec::new(), behavior: BomBehavior::default(), mass: None });
                }
            }
            InstanceSource::External { key, body: None, config } if result.node(&path).is_some_and(|n| n.linked.is_some()) => {
                let Some((name, sub)) = result.node(&path).and_then(|n| n.linked.clone()) else { continue };
                let mut children = Vec::new();
                walk(doc, &sub, &path, result, depth + 1, &mut children);
                let excluded = sub.properties.meta.exclude_from_bom;
                out.push(Use { source: BomSource::ExternalAssembly { key: key.clone(), config: config.clone() }, name, path, excluded, suppressed: false, children, behavior: sub.properties.bom_behavior, mass: sub.properties.mass_override });
            }
            InstanceSource::External { key, body, config } => {
                // Its Exclude from all BOMs in its own document (ASM-BOM-EXTERNAL).
                let excluded = |b: &BodyId| external_props(result, key, b, config).is_some_and(|p| p.meta.exclude_from_bom);
                match body {
                    Some(b) => {
                        let name = part_name(doc, result, &path, None, b);
                        out.push(Use { source: BomSource::External { key: key.clone(), body: Some(b.clone()), config: config.clone() }, name, excluded: excluded(b), path, suppressed: false, children: Vec::new(), behavior: BomBehavior::default(), mass: None });
                    }
                    None => {
                        for o in result.occurrences.iter().filter(|o| o.path == path && o.kind != BodyKind::Wire) {
                            out.push(Use { source: BomSource::External { key: key.clone(), body: Some(o.body.clone()), config: config.clone() }, name: o.body_name.clone(), path: path.clone(), excluded: excluded(&o.body), suppressed: false, children: Vec::new(), behavior: BomBehavior::default(), mass: None });
                        }
                    }
                }
            }
            InstanceSource::Standard { spec } => {
                let name = result.occurrences.iter().find(|o| o.path == path).map(|o| o.body_name.clone()).unwrap_or_else(|| spec.component.clone());
                out.push(Use { source: BomSource::Standard(spec.clone()), name, path, excluded: false, suppressed: false, children: Vec::new(), behavior: BomBehavior::default(), mass: None });
            }
            // Sketches are not BOM items.
            InstanceSource::Sketch { .. } => {}
            InstanceSource::Assembly { assembly, config } => {
                let Some(stored) = assembly_of(doc, *assembly) else { continue };
                // The subassembly in the instance's configuration (as evaluated): its rows, and its own row per
                // configuration.
                let sub = &*super::eval::configured(doc, stored, config);
                let config = if stored.has_configured() { config.clone() } else { ConfigValues::default() };
                let mut children = Vec::new();
                walk(doc, sub, &path, result, depth + 1, &mut children);
                let name = doc.tab(*assembly).map(|t| t.name.clone()).unwrap_or_default();
                let excluded = sub.properties.meta.exclude_from_bom;
                out.push(Use { source: BomSource::Assembly { tab: *assembly, config }, name, path, excluded, suppressed: false, children, behavior: sub.properties.bom_behavior, mass: sub.properties.mass_override });
            }
        }
        if asm.bom.suppressed.contains(&inst.id) {
            out[from..].iter_mut().for_each(|u| u.suppressed = true);
        }
    }
}

/// The uses one row stands for: those it counts and those suppressed in their Assembly's own BOM.
struct Row {
    first: Use,
    counted: Vec<InstancePath>,
    suppressed: Vec<InstancePath>,
}

/// Group uses with the same source (and exclusion) into rows, in first-appearance order. `together`: a part's suppressed
/// uses share the row of the others (live's Flattened type), else they are a row of their own.
fn group(uses: Vec<Use>, together: bool) -> Vec<Row> {
    let mut rows: Vec<Row> = Vec::new();
    for u in uses {
        let (path, suppressed) = (u.path.clone(), u.suppressed);
        let same = |r: &Row| r.first.source == u.source && r.first.excluded == u.excluded && (together || r.first.suppressed == suppressed);
        let i = rows.iter().position(same).unwrap_or_else(|| {
            rows.push(Row { first: u, counted: Vec::new(), suppressed: Vec::new() });
            rows.len() - 1
        });
        if suppressed { rows[i].suppressed.push(path) } else { rows[i].counted.push(path) }
    }
    rows
}

/// Flattened: parts at every level; a subassembly set to "Show Assembly
/// only" counts as one item instead of its parts.
fn flatten(uses: Vec<Use>, out: &mut Vec<Use>) {
    for u in uses {
        if u.source.is_assembly() {
            if u.behavior == BomBehavior::AssemblyOnly {
                out.push(Use { children: Vec::new(), ..u });
            } else {
                let (excluded, suppressed) = (u.excluded, u.suppressed);
                let mut kids = Vec::new();
                flatten(u.children, &mut kids);
                for mut k in kids {
                    k.excluded |= excluded;
                    k.suppressed |= suppressed;
                    out.push(k);
                }
            }
        } else {
            out.push(u);
        }
    }
}

/// Structured: subassembly rows with their own rows indented below
/// ("Show components only" lifts the components a level up, "Show
/// Assembly only" hides them).
fn structure(uses: Vec<Use>) -> Vec<Use> {
    let mut out = Vec::new();
    for mut u in uses {
        if u.source.is_assembly() {
            let kids = structure(std::mem::take(&mut u.children));
            match u.behavior {
                BomBehavior::ComponentsOnly => {
                    let (excluded, suppressed) = (u.excluded, u.suppressed);
                    out.extend(kids.into_iter().map(|mut k| {
                        k.excluded |= excluded;
                        k.suppressed |= suppressed;
                        k
                    }));
                }
                BomBehavior::AssemblyOnly => out.push(u),
                BomBehavior::AssemblyAndComponents => {
                    u.children = kids;
                    out.push(u);
                }
            }
        } else {
            out.push(u);
        }
    }
    out
}

fn emit(uses: Vec<Use>, prefix: &str, depth: usize, settings: &BomSettings, out: &mut Vec<BomLine>) {
    let line = |item: String, u: Use, instances: Vec<InstancePath>, suppressed: bool| BomLine {
        item: Some(item),
        depth,
        quantity: instances.len(),
        instances,
        excluded: u.excluded || suppressed,
        suppressed,
        top_level: false,
        has_children: false,
        mass: u.mass,
        source: u.source,
        name: u.name,
    };
    let mut n = 0;
    let mut excluded = Vec::new();
    for Row { mut first, counted, suppressed } in group(uses, settings.bom_type == BomType::Flattened) {
        let gone = counted.is_empty();
        if first.excluded {
            // Live: Exclude from all BOMs wins over the row's own suppression.
            excluded.push(line("--".into(), first, [counted, suppressed].concat(), gone));
            continue;
        }
        if gone {
            // Live (hm1226-asm-bomrows, -bomrows2): shown at its own place, the others keep their numbers.
            if settings.show_excluded {
                out.push(line("--*".into(), first, suppressed, true));
            }
            continue;
        }
        n += 1;
        let item = if prefix.is_empty() { n.to_string() } else { format!("{prefix}.{n}") };
        // Live, Flattened: "1*" where some of the part's instances are suppressed; the row counts the others.
        let shown = if settings.show_excluded && !suppressed.is_empty() { format!("{item}*") } else { item.clone() };
        let children = std::mem::take(&mut first.children);
        out.push(BomLine { has_children: !children.is_empty(), ..line(shown, first, counted, false) });
        emit(children, &item, depth + 1, settings, out);
    }
    if settings.show_excluded {
        out.extend(excluded);
    }
}

/// The same row of the table before and after a change of what it shows.
pub fn same_row(a: &BomLine, b: &BomLine) -> bool {
    a.top_level == b.top_level && a.source == b.source && (a.top_level || a.instances.iter().any(|p| b.instances.contains(p)))
}

/// The rows sorted by a column, each level under its own parent, and numbered again from the top (live
/// hm1226-asm-bomrows). Rows excluded from all BOMs and the top level assembly's row stay at the end.
pub fn sort(doc: &Document, result: &AssemblyResult, lines: Vec<BomLine>, col: BomColumn, descending: bool) -> Vec<BomLine> {
    let keyed = lines.into_iter().map(|l| {
        let text = cell(doc, result, &l, col).text();
        let number = matches!(col, BomColumn::Quantity | BomColumn::Mass).then(|| text.split_whitespace().next()?.parse::<f64>().ok()).flatten();
        (number.unwrap_or(0.), text.to_lowercase(), l)
    });
    let mut out = Vec::new();
    sort_level(keyed.collect(), "", descending, &mut out);
    out
}

fn sort_level(rows: Vec<(f64, String, BomLine)>, prefix: &str, descending: bool, out: &mut Vec<BomLine>) {
    let Some(depth) = rows.first().map(|r| r.2.depth) else { return };
    let mut blocks: Vec<Vec<(f64, String, BomLine)>> = Vec::new();
    for r in rows {
        match blocks.last_mut() {
            Some(b) if r.2.depth > depth => b.push(r),
            _ => blocks.push(vec![r]),
        }
    }
    let at_end = |l: &BomLine| l.top_level || l.item.as_deref() == Some("--");
    blocks.sort_by(|a, b| {
        let (a, b) = (&a[0], &b[0]);
        let by_value = a.0.total_cmp(&b.0).then_with(|| a.1.cmp(&b.1));
        at_end(&a.2).cmp(&at_end(&b.2)).then(if at_end(&a.2) {
            std::cmp::Ordering::Equal
        } else if descending {
            by_value.reverse()
        } else {
            by_value
        })
    });
    let mut n = 0;
    for mut block in blocks {
        let children = block.split_off(1);
        let Some((_, _, mut head)) = block.pop() else { continue };
        if at_end(&head) || head.item.as_deref() == Some("--*") {
            out.push(head);
            continue;
        }
        n += 1;
        let item = if prefix.is_empty() { n.to_string() } else { format!("{prefix}.{n}") };
        let star = if head.item.as_deref().is_some_and(|i| i.ends_with('*')) { "*" } else { "" };
        head.item = Some(format!("{item}{star}"));
        out.push(head);
        sort_level(children, &item, descending, out);
    }
}

/// The BOM rows of Assembly tab `tab` (solved as `result`).
pub fn lines(doc: &Document, tab: TabId, result: &AssemblyResult, settings: &BomSettings) -> Vec<BomLine> {
    let Some(asm) = assembly_of(doc, tab) else { return Vec::new() };
    lines_of(doc, tab, asm, result, settings)
}

/// The same for `asm`, the assembly of `tab` in the configuration `result` shows. None after a crash.
pub fn lines_of(doc: &Document, tab: TabId, asm: &Assembly, result: &AssemblyResult, settings: &BomSettings) -> Vec<BomLine> {
    try_lines_of(doc, tab, asm, result, settings).unwrap_or_default()
}

/// What a BOM shows for rows that crashed.
pub const CRASHED: &str = "Internal error while making this table";

pub fn try_lines_of(doc: &Document, tab: TabId, asm: &Assembly, result: &AssemblyResult, settings: &BomSettings) -> Result<Vec<BomLine>, &'static str> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| made_lines(doc, tab, asm, result, settings))).map_err(|_| CRASHED)
}

fn made_lines(doc: &Document, tab: TabId, asm: &Assembly, result: &AssemblyResult, settings: &BomSettings) -> Vec<BomLine> {
    super::eval::crash::crash_if_asked(super::eval::crash::Stage::Table, asm);
    let mut uses = Vec::new();
    walk(doc, asm, &Vec::new(), result, 0, &mut uses);
    let mut mass = None;
    if settings.columns.contains(&BomColumn::Mass) {
        let bodies = result.occurrences.iter().map(|o| ((o.path.as_slice(), &o.body), o)).collect();
        mass = asm.properties.mass_override.or(weigh_all(&mut uses, doc, result, &bodies).flatten());
    }
    let uses = match settings.bom_type {
        BomType::Flattened => {
            let mut flat = Vec::new();
            flatten(uses, &mut flat);
            flat
        }
        BomType::Structured => structure(uses),
    };
    let mut out = Vec::new();
    emit(uses, "", 0, settings, &mut out);
    // The top level assembly row goes at the bottom, its name as the Item.
    if settings.show_top_level {
        let name = doc.tab(tab).map(|t| t.name.clone()).unwrap_or_default();
        out.push(BomLine { item: Some(name.clone()), depth: 0, source: BomSource::Assembly { tab, config: ConfigValues::default() }, name, quantity: 1, instances: Vec::new(), excluded: false, suppressed: false, top_level: true, has_children: false, mass });
    }
    out
}

/// A cell's content.
#[derive(Clone, Debug, PartialEq)]
pub enum BomCell {
    Text(String),
    Check(bool),
    /// Appearance swatch (linear RGBA).
    Color([f32; 4]),
}

impl BomCell {
    pub fn text(&self) -> String {
        match self {
            BomCell::Text(t) => t.clone(),
            BomCell::Check(b) => b.to_string(),
            BomCell::Color(c) => {
                let s = |v: f32| {
                    let v = v.clamp(0.0, 1.0);
                    let srgb = if v <= 0.003_130_8 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 };
                    (srgb * 255.0).round() as u8
                };
                format!("#{:02x}{:02x}{:02x}", s(c[0]), s(c[1]), s(c[2]))
            }
        }
    }
}

/// Mass of one piece of a row, in the document's mass unit ("No value" without a material).
fn mass_text(doc: &Document, line: &BomLine) -> String {
    let (unit, per_kg) = doc.settings.units.mass();
    line.mass.map_or_else(|| NO_VALUE.into(), |m| format!("{} {unit}", noshape_units::format_value(m * per_kg, 3)))
}

type Bodies<'a> = std::collections::HashMap<(&'a [super::InstanceId], &'a BodyId), &'a super::eval::PartOccurrence>;

/// Gives each of `uses` its mass and returns their sum: Some(None) where one of them has none (live hm1227-bom-mass),
/// None without a solid among them.
fn weigh_all(uses: &mut [Use], doc: &Document, result: &AssemblyResult, bodies: &Bodies) -> Option<Option<f64>> {
    uses.iter_mut().filter_map(|u| weigh(u, doc, result, bodies)).reduce(|a, b| Some(a? + b?))
}

/// Gives `u` its mass and returns it (Some(None): a part without a material); None when it isn't a solid.
fn weigh(u: &mut Use, doc: &Document, result: &AssemblyResult, bodies: &Bodies) -> Option<Option<f64>> {
    let (props, body) = match &u.source {
        BomSource::Assembly { .. } | BomSource::ExternalAssembly { .. } => {
            let sum = weigh_all(&mut u.children, doc, result, bodies);
            if u.mass.is_some() {
                return Some(u.mass);
            }
            u.mass = sum.flatten();
            return sum;
        }
        BomSource::Part { studio, body, config, .. } => (part_props(doc, *studio, body, config), body),
        BomSource::External { key, body: Some(body), config } => (external_props(result, key, body, config), body),
        _ => return Some(None),
    };
    let o = bodies.get(&(u.path.as_slice(), body))?;
    if !matches!(o.kind, crate::display::BodyKind::Solid) {
        return None;
    }
    let volume = || o.context.bodies.iter().find(|b| &b.id == body).and_then(|b| noshape_kernel::volume_properties(&b.shape).ok()).map(|p| p.mass);
    u.mass = props.and_then(|p| p.mass_override.or_else(|| Some(p.material.as_ref().and(p.density)? * volume()?)));
    Some(u.mass)
}

/// The content of `col` for `line`.
pub fn cell(doc: &Document, result: &AssemblyResult, line: &BomLine, col: BomColumn) -> BomCell {
    let t = |s: Option<&String>| BomCell::Text(s.cloned().unwrap_or_default());
    match col {
        BomColumn::Item => return BomCell::Text(line.item.clone().unwrap_or_default()),
        BomColumn::Quantity if line.top_level => return BomCell::Text(String::new()),
        BomColumn::Quantity => return BomCell::Text(line.quantity.to_string()),
        BomColumn::Name => return BomCell::Text(line.name.clone()),
        // The top level row (live): N/A where an assembly has no value.
        BomColumn::Appearance | BomColumn::Material | BomColumn::TessellationQuality if line.top_level => return BomCell::Text(NOT_APPLICABLE.into()),
        BomColumn::Mass => return BomCell::Text(mass_text(doc, line)),
        _ => {}
    }
    // This document's parts, and another document's from its pinned copy (ASM-BOM-EXTERNAL).
    let part = match &line.source {
        BomSource::Part { studio, body, config, .. } => Some(part_props(doc, *studio, body, config)),
        BomSource::External { key, body: Some(body), config } if result.external_docs.contains_key(key) => Some(external_props(result, key, body, config)),
        _ => None,
    };
    match &line.source {
        _ if part.is_some() => {
            let owned = part.flatten();
            let props = owned.as_deref();
            let meta = props.map(|p| &p.meta);
            // A value the user set wins over one a custom feature set (live bjr wire clip: "OPG006"'s Description).
            let or_feature = |own: Option<&String>, kind: &str| match own {
                Some(v) => BomCell::Text(v.clone()),
                None => BomCell::Text(feature_property(doc, result, line, kind).unwrap_or_default()),
            };
            match col {
                BomColumn::PartNumber => or_feature(props.and_then(|p| p.part_number.as_ref()), "PART_NUMBER"),
                BomColumn::Description => or_feature(props.and_then(|p| p.description.as_ref()), "DESCRIPTION"),
                BomColumn::Revision => t(props.and_then(|p| p.revision.as_ref())),
                BomColumn::State => BomCell::Text(meta.map_or(RELEASE_STATES[0], |m| m.state()).into()),
                BomColumn::Vendor => t(meta.and_then(|m| m.vendor.as_ref())),
                BomColumn::Project => t(meta.and_then(|m| m.project.as_ref())),
                BomColumn::ProductLine => t(meta.and_then(|m| m.product_line.as_ref())),
                BomColumn::Title1 => t(meta.and_then(|m| m.title1.as_ref())),
                BomColumn::Title2 => t(meta.and_then(|m| m.title2.as_ref())),
                BomColumn::Title3 => t(meta.and_then(|m| m.title3.as_ref())),
                BomColumn::NotRevisionManaged => BomCell::Check(meta.is_some_and(|m| m.not_revision_managed)),
                BomColumn::UnitOfMeasure => BomCell::Text(meta.and_then(|m| m.unit_of_measure.clone()).unwrap_or_else(|| DEFAULT_UNIT_OF_MEASURE.into())),
                BomColumn::Material => BomCell::Text(props.and_then(|p| p.material.clone()).unwrap_or_else(|| NO_MATERIAL.into())),
                // "Default" until the part gets an appearance (live 374).
                BomColumn::Appearance => match props.and_then(|p| p.appearance.as_ref()).map(|a| a.color) {
                    Some(c) => BomCell::Color(c),
                    None => BomCell::Text("Default".into()),
                },
                BomColumn::TessellationQuality => BomCell::Text(props.and_then(|p| p.tessellation).unwrap_or(crate::partstudio::TessQuality::Auto).label().into()),
                BomColumn::SubassemblyBomBehavior => BomCell::Text(String::new()),
                BomColumn::Item | BomColumn::Quantity | BomColumn::Name | BomColumn::Mass => unreachable!(),
            }
        }
        BomSource::Assembly { .. } | BomSource::ExternalAssembly { .. } => {
            // Another document's Assembly: its own properties, read-only.
            let linked = line.instances.first().and_then(|p| result.node(p)).and_then(|n| n.linked.clone());
            let p = match &line.source {
                BomSource::Assembly { tab, .. } => assembly_of(doc, *tab).map(|a| (*a.properties).clone()),
                _ => linked.map(|(_, a)| (*a.properties).clone()),
            };
            let Some(p) = p.as_ref() else { return BomCell::Text(String::new()) };
            match col {
                BomColumn::PartNumber => t(p.part_number.as_ref()),
                BomColumn::Description => t(p.description.as_ref()),
                BomColumn::Revision => t(p.revision.as_ref()),
                BomColumn::State => BomCell::Text(p.meta.state().into()),
                BomColumn::Vendor => t(p.meta.vendor.as_ref()),
                BomColumn::Project => t(p.meta.project.as_ref()),
                BomColumn::ProductLine => t(p.meta.product_line.as_ref()),
                BomColumn::Title1 => t(p.meta.title1.as_ref()),
                BomColumn::Title2 => t(p.meta.title2.as_ref()),
                BomColumn::Title3 => t(p.meta.title3.as_ref()),
                BomColumn::NotRevisionManaged => BomCell::Check(p.meta.not_revision_managed),
                BomColumn::UnitOfMeasure => BomCell::Text(p.meta.unit_of_measure.clone().unwrap_or_else(|| DEFAULT_UNIT_OF_MEASURE.into())),
                BomColumn::SubassemblyBomBehavior => BomCell::Text(p.bom_behavior.label().into()),
                _ => BomCell::Text(String::new()),
            }
        }
        BomSource::Standard(spec) => match col {
            BomColumn::Description => BomCell::Text(spec.description()),
            BomColumn::State => BomCell::Text(RELEASE_STATES[0].into()),
            BomColumn::UnitOfMeasure => BomCell::Text(DEFAULT_UNIT_OF_MEASURE.into()),
            _ => BomCell::Text(String::new()),
        },
        BomSource::Part { .. } | BomSource::External { .. } => match col {
            BomColumn::State => BomCell::Text(RELEASE_STATES[0].into()),
            BomColumn::UnitOfMeasure => BomCell::Text(DEFAULT_UNIT_OF_MEASURE.into()),
            _ => BomCell::Text(String::new()),
        },
    }
}

/// Whether a row's cell can be edited (this document's parts and
/// subassemblies only).
pub fn editable(line: &BomLine, col: BomColumn) -> bool {
    if line.top_level && col == BomColumn::SubassemblyBomBehavior {
        return false;
    }
    match &line.source {
        BomSource::Part { .. } => col.edit() != CellEdit::ReadOnly && col != BomColumn::SubassemblyBomBehavior,
        BomSource::Assembly { .. } => col.edit() != CellEdit::ReadOnly && col != BomColumn::TessellationQuality,
        BomSource::Standard(_) | BomSource::External { .. } | BomSource::ExternalAssembly { .. } => false,
    }
}

fn opt(v: &str) -> Option<String> {
    (!v.is_empty()).then(|| v.to_string())
}

/// Write an edited cell into the part's (or subassembly's) Properties.
/// Returns false when nothing changed. `pieces`: the part's studio's (`Context::pieces`), which keep their names.
pub fn set_cell(doc: &mut Document, line: &BomLine, col: BomColumn, value: &str, pieces: &[(BodyId, BodyId)]) -> bool {
    if !editable(line, col) {
        return false;
    }
    match &line.source {
        BomSource::Part { studio, body, .. } => {
            let Some(TabContent::PartStudio(ps)) = doc.tab_mut(*studio).map(|t| &mut t.content) else { return false };
            if matches!(col, BomColumn::Name) {
                ps.keep_pieces_look(body, pieces);
            }
            let p = ps.part_properties.entry(body.clone()).or_default();
            let before = p.clone();
            match col {
                BomColumn::PartNumber => p.part_number = opt(value),
                BomColumn::Description => p.description = opt(value),
                BomColumn::Name => p.name = opt(value),
                BomColumn::Revision => p.revision = opt(value),
                BomColumn::Vendor => p.meta.vendor = opt(value),
                BomColumn::Project => p.meta.project = opt(value),
                BomColumn::ProductLine => p.meta.product_line = opt(value),
                BomColumn::Title1 => p.meta.title1 = opt(value),
                BomColumn::Title2 => p.meta.title2 = opt(value),
                BomColumn::Title3 => p.meta.title3 = opt(value),
                BomColumn::NotRevisionManaged => p.meta.not_revision_managed = value == "true",
                BomColumn::UnitOfMeasure => p.meta.unit_of_measure = (value != DEFAULT_UNIT_OF_MEASURE).then(|| value.to_string()),
                BomColumn::TessellationQuality => {
                    p.tessellation = crate::partstudio::TessQuality::ALL.iter().copied().find(|q| q.label() == value).filter(|q| *q != crate::partstudio::TessQuality::Auto)
                }
                _ => return false,
            }
            *p != before
        }
        BomSource::Assembly { tab, .. } => {
            if col == BomColumn::Name {
                let Some(t) = doc.tab_mut(*tab) else { return false };
                if value.trim().is_empty() || t.name == value {
                    return false;
                }
                t.name = value.trim().to_string();
                return true;
            }
            let Some(TabContent::Assembly(a)) = doc.tab_mut(*tab).map(|t| &mut t.content) else { return false };
            let p = &mut a.properties;
            let before = (**p).clone();
            match col {
                BomColumn::PartNumber => p.part_number = opt(value),
                BomColumn::Description => p.description = opt(value),
                BomColumn::Revision => p.revision = opt(value),
                BomColumn::Vendor => p.meta.vendor = opt(value),
                BomColumn::Project => p.meta.project = opt(value),
                BomColumn::ProductLine => p.meta.product_line = opt(value),
                BomColumn::Title1 => p.meta.title1 = opt(value),
                BomColumn::Title2 => p.meta.title2 = opt(value),
                BomColumn::Title3 => p.meta.title3 = opt(value),
                BomColumn::NotRevisionManaged => p.meta.not_revision_managed = value == "true",
                BomColumn::UnitOfMeasure => p.meta.unit_of_measure = (value != DEFAULT_UNIT_OF_MEASURE).then(|| value.to_string()),
                BomColumn::SubassemblyBomBehavior => match BomBehavior::ALL.iter().copied().find(|b| b.label() == value) {
                    Some(b) => p.bom_behavior = b,
                    None => return false,
                },
                _ => return false,
            }
            **p != before
        }
        _ => false,
    }
}

fn csv_field(s: &str) -> String {
    if s.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

/// Export to CSV's file name.
pub fn csv_file_name(assembly: &str) -> String {
    format!("BOM of {assembly}.csv")
}

/// Whether a cell shows Onshape's pink "No value" (Mass without a material).
pub fn is_missing_value(c: &BomCell, col: BomColumn) -> bool {
    col == BomColumn::Mass && *c == BomCell::Text(NO_VALUE.into())
}

/// The table as text: a header row of column names, then one row per BOM
/// line. `csv`: comma separated with quoting (Export to CSV), else tab
/// separated (Copy table, pastes into spreadsheets).
pub fn table_text(doc: &Document, result: &AssemblyResult, lines: &[BomLine], settings: &BomSettings, csv: bool) -> String {
    let sep = if csv { "," } else { "\t" };
    let field = |s: &str| if csv { csv_field(s) } else { s.replace(['\t', '\n'], " ") };
    let mut out = settings.columns.iter().map(|c| field(c.label())).collect::<Vec<_>>().join(sep);
    out.push('\n');
    for l in lines {
        let row: Vec<String> = settings
            .columns
            .iter()
            .map(|c| {
                let text = cell(doc, result, l, *c).text();
                // Onshape writes the top level row's Item without spaces ("Assembly1").
                if l.top_level && *c == BomColumn::Item { field(&text.replace(' ', "")) } else { field(&text) }
            })
            .collect();
        out.push_str(&row.join(sep));
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::configuration::{ConfigInput, ConfigInputKind, VariableKind};
    use crate::document::DocumentSettings;
    use crate::partstudio::PartStudio;

    /// qa5 CA6: two instances back in the default configuration share one
    /// BOM row, whatever their stored values look like.
    #[test]
    fn instances_in_the_same_configuration_share_a_row() {
        let mut ps = PartStudio::default();
        let input = |id: &str, kind| ConfigInput { id: id.into(), name: id.into(), kind, visible_when: None, excluded: false };
        ps.configuration.inputs.push(input("d", ConfigInputKind::Variable { kind: VariableKind::Length, default: noshape_units::ExprValue::new("10 mm"), min: None, max: None }));
        let mut doc = Document { settings: DocumentSettings::default(), tabs: Vec::new() };
        let tab = doc.add_tab("Part Studio 1", TabContent::PartStudio(ps));
        let cfg = |v: &str| ConfigValues([("d".to_string(), v.to_string())].into_iter().collect());
        assert_eq!(canonical_config(&doc, tab, &cfg("10 mm")), ConfigValues::default());
        assert_eq!(canonical_config(&doc, tab, &cfg("10mm")), ConfigValues::default());
        assert_eq!(canonical_config(&doc, tab, &ConfigValues::default()), ConfigValues::default());
        assert_eq!(canonical_config(&doc, tab, &cfg("25 mm")), cfg("25 mm"));
    }
}

