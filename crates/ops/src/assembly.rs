//! Assembly edits, shared by the Assembly view and the agent API. Every
//! commit first folds in the latest solved placements ([`fold_solved`]), as
//! the view does, so instances stay where the mates put them.

use noshape_model::assembly::analysis::{InstanceInterference, NotComputed};
use noshape_model::assembly::eval::{mate_dofs, AssemblyResult, ExternalStudios as _, InstancePath, SolveOptions, Solved};
use noshape_model::assembly::config::{self as acfg, ConfigTarget};
use noshape_model::assembly::{AsmMateConnector, Assembly, Group, Instance, InstanceId, InstancePattern, InstanceSource, Mate, MateConnectorRef, MateId, MateType, NamedPosition, Placement, Relation, RelationType, SubassemblyLock, StudioContents};
use noshape_model::configuration::ConfigValues;
use noshape_model::document::{Document, TabContent, TabId};
use noshape_model::params::ParamValue;
use noshape_model::reference::BodyId;
use noshape_units::ExprValue;
use std::collections::HashMap;

/// Copy the solver's placements (and flexible subassemblies' nested
/// positions) into the instances before an edit is committed.
pub fn fold_solved(a: &mut Assembly, result: &AssemblyResult) {
    let solved = &result.solved;
    let flexible = &result.prepared.flexible;
    for (id, p) in &solved.placements {
        if let Some(i) = a.instance_mut(*id) {
            i.placement = *p;
            // Flexible subassemblies keep their parts' positions here.
            if flexible.contains(id) {
                let mut n: Vec<(InstanceId, Placement)> = solved.nested.iter().filter(|(k, _)| k.len() == 2 && k[0] == *id).map(|(k, q)| (k[1], *q)).collect();
                n.sort_by_key(|(c, _)| *c);
                i.nested = n;
                // Deeper, in flexible subassemblies inside it: relative to the subassembly instance holding each.
                for (k, q) in solved.nested.iter().filter(|(k, _)| k.len() > 2 && k[0] == *id) {
                    let Some(holder) = solved.nested.get(&k[..k.len() - 1]) else { continue };
                    let rel = Placement::from_dmat4(&(holder.to_dmat4().inverse() * q.to_dmat4()));
                    let key = k[1..].to_vec();
                    i.nested_deep.retain(|(p, _)| *p != key);
                    i.nested_deep.push((key, rel));
                }
                i.nested_deep.sort_by(|a, b| a.0.cmp(&b.0));
            }
        }
    }
}

/// A part of a Part Studio to insert: (body, part name, bounding box).
pub type CatalogPart = (BodyId, String, Option<(glam::DVec3, glam::DVec3)>);

/// "Insert : Part 1" / "Insert : Part Studio 1".
pub fn insert_description(studio_name: &str, part: Option<&CatalogPart>) -> String {
    match part {
        Some((_, n, _)) => format!("Insert : {n}"),
        None => format!("Insert : {studio_name}"),
    }
}

/// Insert dialog › a part (or the whole Part Studio) in configuration
/// `config`. Later instances of the same item are offset along X so they
/// don't overlap.
pub fn insert_part(a: &mut Assembly, studio: TabId, studio_name: &str, part: Option<CatalogPart>, config: ConfigValues) -> InstanceId {
    insert_part_after(a, studio, studio_name, part, config, |source, a| a.instances.iter().filter(|i| i.source == *source).count())
}

/// [`insert_part`] with `copies` earlier ones of the item to stand off from: the Insert dialog's own.
pub fn insert_part_after(a: &mut Assembly, studio: TabId, studio_name: &str, part: Option<CatalogPart>, config: ConfigValues, copies: impl FnOnce(&InstanceSource, &Assembly) -> usize) -> InstanceId {
    let id = InstanceId(a.next_id());
    let (source, base, size) = match part {
        Some((b, n, bb)) => (InstanceSource::Part { studio, body: b, config }, n, bb.map(|(lo, hi)| hi - lo)),
        None => (InstanceSource::PartStudio { studio, config }, studio_name.to_string(), None),
    };
    // Live (qa5 pass 7, A18): the same part again starts at +1/8 of its
    // bounding box per earlier instance (a 40 x 20 x 10 block: 5, 2.5,
    // 1.25 mm); a different part at the origin.
    let same = copies(&source, a) as f64;
    let step = size.map(|d| d / 8.0).unwrap_or(glam::DVec3::new(0.05 / 8.0, 0.0, 0.0));
    let placement = Placement { translation: (step * same).into(), rotation: [0.0, 0.0, 0.0, 1.0] };
    let name = a.next_instance_name(&base);
    a.instances.push(Instance { id, name, source, placement, fixed: false, hidden: false, suppressed: false, lock: SubassemblyLock::Flexible, nested: Vec::new(), nested_deep: Vec::new(), best_tessellation: false, library_content: false, contents: Default::default(), reference_designator: None, unsuppressed_if: None });
    id
}

/// Insert dialog › every part of a Part Studio, as in the studio: they move as one, a repeat's offset the same for all
/// (live hm1226-asm-bomrows4 s15-s24: the second copy dropped with a click, both parts at one place).
pub fn insert_studio_parts(a: &mut Assembly, studio: TabId, studio_name: &str, parts: Vec<CatalogPart>, config: ConfigValues) -> Vec<InstanceId> {
    let bounds = parts.iter().filter_map(|p| p.2).reduce(|(lo, hi), (l, h)| (lo.min(l), hi.max(h)));
    let earlier = |b: &BodyId| a.instances.iter().filter(|i| matches!(&i.source, InstanceSource::Part { studio: s, body, config: c } if *s == studio && body == b && *c == config)).count();
    let copies = parts.iter().map(|p| earlier(&p.0)).max().unwrap_or(0) as f64;
    let step = bounds.map(|(lo, hi)| (hi - lo) / 8.0).unwrap_or(glam::DVec3::new(0.05 / 8.0, 0.0, 0.0));
    let placement = Placement { translation: (step * copies).into(), rotation: [0.0, 0.0, 0.0, 1.0] };
    let ids: Vec<InstanceId> = parts.into_iter().map(|p| insert_part(a, studio, studio_name, Some(p), config.clone())).collect();
    for i in a.instances.iter_mut().filter(|i| ids.contains(&i.id)) {
        i.placement = placement;
    }
    ids
}

/// Instance menu "Select instances with same configuration" (`same_part`
/// false: any part of the same Part Studio in the same configuration) and
/// "… with same part and same configuration" (live qa5 CA2).
pub fn same_configuration(doc: &Document, a: &Assembly, id: InstanceId, same_part: bool) -> Vec<InstanceId> {
    let Some(inst) = a.instance(id) else { return Vec::new() };
    // Standard content: the same component, size and options (each is its own part and configuration).
    if let InstanceSource::Standard { spec } = &inst.source {
        return a.instances.iter().filter(|i| i.source.standard() == Some(spec)).map(|i| i.id).collect();
    }
    // A value that is the default's counts as none given.
    let changed = |doc: &Document, tab: TabId, config: &ConfigValues| match doc.tab(tab).map(|t| &t.content) {
        Some(TabContent::PartStudio(ps)) => noshape_model::assembly::bom::changed_values(&ps.configuration.inputs, config),
        Some(TabContent::Assembly(a)) => noshape_model::assembly::bom::changed_values(&a.configuration.inputs, config),
        _ => config.clone(),
    };
    let key = |s: &InstanceSource| match s {
        InstanceSource::Part { studio, body, config } => Some((studio.to_string(), Some(body.clone()), changed(doc, *studio, config))),
        InstanceSource::PartStudio { studio, config } => Some((studio.to_string(), None, changed(doc, *studio, config))),
        InstanceSource::Assembly { assembly, config } => Some((assembly.to_string(), None, changed(doc, *assembly, config))),
        InstanceSource::External { key, body, config } => {
            let config = crate::derived::ExternalDocs.studio(key).map_or_else(|| config.clone(), |(d, tab)| changed(&d, tab, config));
            Some((key.clone(), body.clone(), config))
        }
        _ => None,
    };
    let Some((studio, body, config)) = key(&inst.source) else { return vec![id] };
    a.instances
        .iter()
        .filter(|i| key(&i.source).is_some_and(|(s, b, c)| s == studio && c == config && (!same_part || b == body)))
        .map(|i| i.id)
        .collect()
}

/// Whether freshly inserted `ids` are all the assembly has (they went into an
/// empty assembly). Onshape places that first insert with the Part Studio
/// origin on the assembly origin, and it does not follow the cursor; later
/// inserts start there too (the same part again at a slight offset,
/// [`insert_part`]) and follow the cursor once it enters the graphics area,
/// landing where it is clicked (help: Insert parts and assemblies; live
/// behaviours "Insert dialog").
pub fn inserted_into_empty(a: &Assembly, ids: &[InstanceId]) -> bool {
    !ids.is_empty() && a.instances.iter().all(|i| ids.contains(&i.id))
}

/// "Insert : Fastened 1" / "Edit : Fastened 1".
pub fn mate_description(m: &Mate, editing: bool) -> String {
    if editing { format!("Edit : {}", m.name) } else { format!("Insert : {}", m.name) }
}

/// Accept the mate dialog: a new mate is appended, hidden like Onshape's
/// (live: a new mate's row is light grey, tooltip "… (Hidden)"; j shows
/// mates); an edited one replaces the old, with configured parameters going
/// to the current configuration.
pub fn commit_mate(a: &mut Assembly, mut m: Mate, editing: Option<MateId>, values: &ConfigValues) {
    match editing.and_then(|id| a.mates.iter().position(|x| x.id == id)) {
        Some(i) => {
            a.store_mate_edit(&mut m, values);
            a.mates[i] = m;
        }
        None => {
            m.hidden = true;
            a.mates.push(m);
        }
    }
}

/// The instance a mate preview moves (live: drawn amber while the dialog is
/// open): the first connector's, unless it is fixed (then the second's).
pub fn mate_preview_moving(a: &Assembly, m: &Mate) -> InstanceId {
    let fixed = |id: InstanceId| id == InstanceId::ORIGIN || a.instance(id).is_some_and(|i| i.fixed);
    if fixed(m.a.instance) { m.b.instance } else { m.a.instance }
}

/// Solve options while the mate dialog previews `m` (before Solve): only
/// this mate is solved, and the second connector's instance stays put
/// unless one of the two is fixed (help: Mates).
pub fn mate_preview_options(a: &Assembly, m: &Mate) -> noshape_model::assembly::eval::SolveOptions {
    let mut opts = noshape_model::assembly::eval::SolveOptions::default();
    let fixed = |id: InstanceId| a.instance(id).is_some_and(|i| i.fixed);
    // The other part stays (a Width mate's second pick may be on the moving
    // part too: its tabs given first, api benchmark F19).
    let other = m.connectors().map(|c| c.instance).find(|i| *i != m.a.instance).unwrap_or(m.b.instance);
    if !fixed(m.a.instance) && !fixed(other) {
        opts.hold.push(other);
    }
    opts.only_mate = Some(m.id);
    opts
}

/// The assembly as evaluated in configuration `values` (the configuration
/// chosen above the instance list).
pub fn effective(a: &Assembly, values: &ConfigValues) -> Assembly {
    let mut asm = a.clone();
    if asm.has_configured() {
        asm.apply_configuration(values);
    }
    asm
}

/// "Fix" / "Unfix".
pub fn fix_description(fixed: bool) -> &'static str {
    if fixed { "Fix" } else { "Unfix" }
}

pub fn set_fixed(a: &mut Assembly, ids: &[InstanceId], fixed: bool) {
    for id in ids {
        if let Some(i) = a.instance_mut(*id) {
            i.fixed = fixed;
        }
    }
}

/// "Hide" / "Show".
pub fn hide_description(hidden: bool) -> &'static str {
    if hidden { "Hide" } else { "Show" }
}

pub fn set_hidden(a: &mut Assembly, ids: &[InstanceId], hidden: bool) {
    for id in ids {
        if let Some(i) = a.instance_mut(*id) {
            i.hidden = hidden;
        }
    }
}

/// Which of some instances, occurrences in subassemblies and mate features were hidden at one time.
#[derive(Clone, Debug, PartialEq)]
pub struct Visibility {
    instances: HashMap<InstanceId, bool>,
    occurrences: HashMap<Vec<InstanceId>, bool>,
    features: HashMap<MateId, bool>,
}

impl Visibility {
    /// What `f` changes of `a`, before and after it; `None` when it hides and shows nothing.
    pub fn change(a: &mut Assembly, f: impl FnOnce(&mut Assembly)) -> Option<(Self, Self)> {
        let mut before = Self::of(a);
        f(a);
        let mut after = Self::of(a);
        // (An occurrence without an entry is shown.)
        for path in before.occurrences.keys() {
            after.occurrences.entry(path.clone()).or_default();
        }
        for path in after.occurrences.keys() {
            before.occurrences.entry(path.clone()).or_default();
        }
        before.instances.retain(|id, hidden| after.instances.get(id) != Some(hidden));
        before.occurrences.retain(|path, hidden| after.occurrences.get(path) != Some(hidden));
        before.features.retain(|id, hidden| after.features.get(id) != Some(hidden));
        let any = !before.instances.is_empty() || !before.occurrences.is_empty() || !before.features.is_empty();
        any.then(|| {
            let now = before.now(a);
            (before, now)
        })
    }

    fn of(a: &Assembly) -> Self {
        let mates = a.mates.iter().map(|m| (m.id, m.hidden));
        let connectors = a.connectors.iter().map(|c| (c.id, c.hidden));
        let groups = a.groups.iter().map(|g| (g.id, g.hidden));
        Self {
            instances: a.instances.iter().map(|i| (i.id, i.hidden)).collect(),
            occurrences: a.occurrences.iter().map(|(p, s)| (p.clone(), s.hidden)).collect(),
            features: mates.chain(connectors).chain(groups).collect(),
        }
    }

    /// The same ones as they are now.
    pub fn now(&self, a: &Assembly) -> Self {
        let mut now = Self::of(a);
        now.instances.retain(|id, _| self.instances.contains_key(id));
        now.features.retain(|id, _| self.features.contains_key(id));
        let occurrences = self.occurrences.keys().map(|p| (p.clone(), now.occurrences.get(p).copied().unwrap_or_default())).collect();
        Self { occurrences, ..now }
    }

    /// Hidden and shown as then; everything else stays.
    pub fn put(&self, a: &mut Assembly) {
        for i in &mut a.instances {
            i.hidden = self.instances.get(&i.id).copied().unwrap_or(i.hidden);
        }
        for (path, hidden) in &self.occurrences {
            a.set_occurrence(path, |s| s.hidden = *hidden);
        }
        let then = |id: MateId, now: bool| self.features.get(&id).copied().unwrap_or(now);
        a.mates.iter_mut().for_each(|m| m.hidden = then(m.id, m.hidden));
        a.connectors.iter_mut().for_each(|c| c.hidden = then(c.id, c.hidden));
        a.groups.iter_mut().for_each(|g| g.hidden = then(g.id, g.hidden));
    }
}

/// "Suppress" / "Unsuppress".
pub fn suppress_description(s: bool) -> &'static str {
    if s { "Suppress" } else { "Unsuppress" }
}

/// Suppress instances; a configured suppression changes the current
/// configuration's value instead.
pub fn set_suppressed(a: &mut Assembly, ids: &[InstanceId], s: bool, values: &ConfigValues) {
    use noshape_model::assembly::config as acfg;
    for id in ids {
        if a.set_configured_value(acfg::ConfigTarget::Instance(*id), acfg::param::UNSUPPRESSED, values, noshape_model::params::ParamValue::Bool(!s)) {
            continue;
        }
        if let Some(i) = a.instance_mut(*id) {
            i.suppressed = s;
        }
    }
}

pub const DELETE_INSTANCES: &str = "Delete instances";

pub fn delete_instances(a: &mut Assembly, ids: &[InstanceId]) {
    for id in ids {
        a.remove_instance(*id);
    }
    a.pinned_references.retain(|x| !ids.contains(x));
    a.prune_configured();
}

/// "Delete : Fastened 1" (a mate, relation, group, mate connector or pattern).
pub fn delete_mate_description(a: &Assembly, id: MateId) -> String {
    let name = a
        .mate(id)
        .map(|m| m.name.clone())
        .or_else(|| a.relations.iter().find(|r| r.id == id).map(|r| r.name.clone()))
        .or_else(|| a.groups.iter().find(|g| g.id == id).map(|g| g.name.clone()))
        .or_else(|| a.connectors.iter().find(|c| c.id == id).map(|c| c.name.clone()))
        .or_else(|| a.pattern(id).map(|p| p.name.clone()));
    format!("Delete : {}", name.unwrap_or_default())
}

pub fn delete_mate(a: &mut Assembly, id: MateId) {
    a.remove_mate(id);
    a.prune_configured();
}

/// Default primary-axis alignment of a new mate (live assembly/760–780):
/// the moving (first) instance keeps its orientation, so the Z axes agree
/// when they point the same way now and are opposed otherwise. Perpendicular
/// axes (a tie) align them (live "qa4 round 5 s3 mate flip" (4): a pin laid
/// on its side gets the aligned Revolute of the upright pin).
pub fn default_flip_primary(result: &AssemblyResult, a: &noshape_model::assembly::MateConnectorRef, b: &noshape_model::assembly::MateConnectorRef, units: &noshape_units::UnitPrefs) -> Option<bool> {
    let (fa, fb) = (result.connector_world(a, units)?, result.connector_world(b, units)?);
    Some(flip_for_axes(fa.z(), fb.z()))
}

/// A new mate's secondary-axis turn (`reorient_secondary`, live's PLUS_X, PLUS_Y, MINUS_X, MINUS_Y): the quarter turn
/// nearest the one bringing the 1st connector's X, turned back, onto the 2nd's X, a half way to the counter-clockwise
/// one, MINUS_Y when the 2nd's X is along the 1st's Z (live mated-frame-turn-1129, mated-frame-tie-1129 and
/// edge-pick-connectors-1129, all 22 takes; the primary flip and which part moves don't change it).
pub fn default_reorient(result: &AssemblyResult, a: &noshape_model::assembly::MateConnectorRef, b: &noshape_model::assembly::MateConnectorRef, units: &noshape_units::UnitPrefs) -> Option<u8> {
    let (fa, fb) = (result.connector_world(a, units)?, result.connector_world(b, units)?);
    Some(turn_for_axes(fa.x(), fa.y(), fb.x()))
}

/// [`default_reorient`] for the 1st connector's X and Y and the 2nd's X.
/// Live has no rule for an X halfway between two: the rounding of the cosine and sine of a rounded corner's middle
/// angle decides (225°: 0.7071067811865477 along x, …475 along y; 135°: …475 and …476), so the larger is x's when both
/// have one sign, else y's (edge-pick-connectors-1129 e4, e5; asm-spline-revolute-pin-to-fillet-arc-ok).
pub fn turn_for_axes(xa: glam::DVec3, ya: glam::DVec3, xb: glam::DVec3) -> u8 {
    let product = xb.x * xb.y;
    let nudge = if product.abs() < 1e-9 { 0.0 } else { 1e-8 * product.signum() };
    let xb = glam::DVec3::new(xb.x * (1.0 + nudge), xb.y, xb.z);
    let (along, across) = (xa.dot(xb), ya.dot(xb));
    if along.hypot(across) < 1e-9 {
        return 3;
    }
    let quarters = ((-across).atan2(along) / std::f64::consts::FRAC_PI_2 + 0.5 + 1e-9).floor() as i64;
    quarters.rem_euclid(4) as u8
}

/// [`default_flip_primary`] for two connector Z axes (true: aligned).
pub fn flip_for_axes(za: glam::DVec3, zb: glam::DVec3) -> bool {
    za.dot(zb) > -1e-9
}

/// Targets of a part pattern / replicate: (code, target connector, initial placement).
pub type PatternTargets = Vec<(u32, noshape_model::assembly::MateConnectorRef, Option<Placement>)>;

/// "Insert : Linear pattern 1" / "Edit : Linear pattern 1".
pub fn pattern_description(name: &str, editing: bool) -> String {
    format!("{} : {name}", if editing { "Edit" } else { "Insert" })
}

/// The pattern dialog's default distance (angle) and instance count (live
/// "qa5 assembly" 6: Distance 25 mm, Angle 360 deg, Instance count 2).
pub fn pattern_defaults(circular: bool) -> (&'static str, &'static str) {
    if circular { ("360 deg", "2") } else { ("25 mm", "2") }
}

/// The mate a part pattern / replicate follows: the selected mate when it
/// uses the seed, else the seed's only own (not generated) mate.
pub fn seed_mate(a: &Assembly, seed: InstanceId, selected: Option<MateId>) -> Option<MateId> {
    let mates: Vec<&Mate> = a.mates.iter().filter(|m| m.uses_instance(seed) && a.mate_generated_by(m.id).is_none()).collect();
    if let Some(sel) = selected
        && mates.iter().any(|m| m.id == sel)
    {
        return Some(sel);
    }
    (mates.len() == 1).then(|| mates[0].id)
}

/// Replicate's default match scope (help: Replicate 6): the first edge
/// option when the seed mate's target is an edge, else the first face one.
pub fn default_replicate_scope(a: &Assembly, seed: InstanceId, mate: MateId) -> noshape_model::assembly::ReplicateScope {
    use noshape_model::assembly::ReplicateScope;
    use noshape_model::reference::Reference;
    let Some(m) = a.mate(mate) else { return ReplicateScope::FacesInParts };
    let target = if m.a.instance == seed { &m.b } else { &m.a };
    // (A mate connector's: the entity it stands on.)
    let target = target.connector.and_then(|id| a.connectors.iter().find(|c| c.id == id)).map_or(target, |c| &c.on);
    let entity = match &target.reference {
        Reference::Implicit { on, .. } => &**on,
        r => r,
    };
    // Live (behaviours "qa (2026-10-27, P2 batch 2)" (4)): an edge-based mate starts on "Match edges on face".
    if matches!(entity, Reference::Edge(_)) { ReplicateScope::EdgesOnFace } else { ReplicateScope::FacesInParts }
}

/// Accept the pattern dialog: the pattern replaces its old version (or is
/// appended), then its instances are generated, on `targets` for a part
/// pattern / replicate. Returns the instances created.
pub fn commit_pattern(a: &mut Assembly, pat: InstancePattern, targets: Option<PatternTargets>) -> Vec<InstanceId> {
    let id = pat.id;
    match a.patterns.iter().position(|p| p.id == id) {
        Some(i) => a.patterns[i] = pat,
        None => a.patterns.push(pat),
    }
    match targets {
        Some(t) => a.sync_matched_pattern(id, t),
        None => a.sync_pattern(id),
    }
}

/// The Interference detection dialog's rows: (row index, "A and B", the
/// overlap's size "w x h x d"); with Show top level only, one row per pair
/// of top-level instances, named by them.
pub fn interference_rows(result: &AssemblyResult, rows: &[InstanceInterference], top_only: bool, units: &noshape_units::UnitPrefs) -> Vec<(usize, String, String)> {
    let len = |x: f64| noshape_units::format_quantity(noshape_units::Quantity::new(x, noshape_units::Dim::LENGTH), units);
    let size = |r: &InstanceInterference| {
        let (lo, hi) = r.overlap.bounds;
        let size = hi - lo;
        format!("{} x {} x {}", len(size.x), len(size.y), len(size.z))
    };
    pair_labels(result, rows.iter().map(|r| (&r.a, &r.b)), top_only).into_iter().map(|(k, label)| (k, label, size(&rows[k]))).collect()
}

/// The pairs whose overlap couldn't be computed, named as [`interference_rows`] names them: (row index, "A and B", why).
pub fn not_computed_rows(result: &AssemblyResult, rows: &[NotComputed], top_only: bool) -> Vec<(usize, String, String)> {
    pair_labels(result, rows.iter().map(|r| (&r.a, &r.b)), top_only).into_iter().map(|(k, label)| (k, label, rows[k].reason.clone())).collect()
}

/// A row of the dialog's list for a pair that couldn't be computed ("A and B" is `label`).
pub fn not_computed_label(label: &str) -> String {
    format!("{label}: couldn't be computed")
}

/// Live's message over an Interference detection that couldn't compute every pair, and whether it could compute none.
pub fn interference_message(pairs: usize, not_computed: usize) -> Option<(bool, &'static str)> {
    match not_computed {
        0 => None,
        n if n >= pairs => Some((true, "An error occurred while checking for interferences.")),
        _ => Some((false, "Some interferences may be missing. Try again with a subset of instances.")),
    }
}

fn pair_labels<'a>(result: &AssemblyResult, pairs: impl Iterator<Item = (&'a InstancePath, &'a InstancePath)>, top_only: bool) -> Vec<(usize, String)> {
    let name = |p: &[InstanceId]| -> String {
        let p = if top_only { &p[..1] } else { p };
        result.node(p).map(|n| n.name.clone()).unwrap_or_default()
    };
    let mut out = Vec::new();
    let mut seen: Vec<(InstanceId, InstanceId)> = Vec::new();
    for (k, (a, b)) in pairs.enumerate() {
        if top_only {
            let pair = (a[0].min(b[0]), a[0].max(b[0]));
            if a[0] == b[0] || seen.contains(&pair) {
                continue;
            }
            seen.push(pair);
        }
        out.push((k, format!("{} and {}", name(a), name(b))));
    }
    out
}

/// "Insert : Group" / "Edit : Group".
pub fn group_description(editing: bool) -> &'static str {
    if editing { "Edit : Group" } else { "Insert : Group" }
}

/// The Group dialog's check.
pub const GROUP_TOO_FEW: &str = "Select instances to group.";

/// Accept the Group dialog: a new group ("Group 1"...) or the edited
/// group's instances. Returns the group's id.
/// A pattern's copy picked is taken as its pattern (live 1681).
pub fn commit_group(a: &mut Assembly, editing: Option<MateId>, ids: Vec<InstanceId>, patterns: Vec<MateId>) -> MateId {
    if let Some(gid) = editing {
        if let Some(g) = a.groups.iter_mut().find(|g| g.id == gid) {
            g.instances = ids;
            g.patterns = patterns;
        }
        return gid;
    }
    let id = MateId(a.next_id());
    let name = a.next_feature_name("Group");
    a.groups.push(Group { id, name, instances: ids, suppressed: false, patterns, hidden: true });
    id
}

/// A relation's base name ("Gear" -> "Gear 1", "Insert : Gear relation").
pub fn relation_name(kind: RelationType) -> &'static str {
    match kind {
        RelationType::Gear => "Gear",
        RelationType::RackAndPinion => "Rack and pinion",
        RelationType::Screw => "Screw",
        RelationType::Linear => "Linear",
    }
}

/// The relation dialog's default ratio (gear / linear) or distance per
/// revolution (rack and pinion, screw); live (behaviours.md "Assembly
/// relation dialogs"): "Relation ratio 1", "Distance per revolution 25 mm".
pub fn relation_default_ratio(kind: RelationType) -> &'static str {
    match kind {
        RelationType::Gear | RelationType::Linear => "1",
        RelationType::RackAndPinion | RelationType::Screw => "25 mm",
    }
}

/// The relation dialog's value row label.
pub fn relation_value_label(kind: RelationType) -> &'static str {
    match kind {
        RelationType::Gear | RelationType::Linear => "Relation ratio",
        RelationType::RackAndPinion | RelationType::Screw => "Distance per revolution",
    }
}

/// A mate's entry in the relation dialog's Mate(s) field: the coupled
/// degree of freedom ("⟳ - z - Revolute 1": rotation about z, "↹ - z -
/// Slider 1": translation along z); a screw's one cylindrical mate is just
/// its name (it uses both). `slot`: 0 the first mate, 1 the second.
pub fn relation_mate_label(kind: RelationType, slot: usize, mate_type: MateType, name: &str) -> String {
    let rotational = match kind {
        RelationType::Gear => true,
        RelationType::RackAndPinion => slot == 0,
        RelationType::Linear => false,
        RelationType::Screw => return name.to_string(),
    };
    let axis = match (rotational, mate_type) {
        (true, MateType::Revolute | MateType::Cylindrical | MateType::PinSlot | MateType::Planar | MateType::Parallel) => "z",
        (false, MateType::Slider | MateType::Cylindrical | MateType::Parallel) => "z",
        (false, MateType::PinSlot | MateType::Planar) => "x",
        _ => return name.to_string(),
    };
    format!("{} - {axis} - {name}", if rotational { "⟳" } else { "↹" })
}

/// "Insert : Gear relation" (also when editing, as the dialog does).
pub fn relation_description(kind: RelationType) -> String {
    format!("Insert : {} relation", relation_name(kind))
}

/// The relation dialog's checks: two different mates (a screw uses one),
/// of types the relation couples. `Err((is_error, message))`.
pub fn check_relation(a: &Assembly, kind: RelationType, first: Option<MateId>, second: Option<MateId>) -> Result<[MateId; 2], (bool, String)> {
    let screw = kind == RelationType::Screw;
    let (Some(x), Some(y)) = (first, if screw { first } else { second }) else { return Err((false, "Select two mates for the relation.".into())) };
    if x == y && !screw {
        return Err((false, "A relation needs two different mates.".into()));
    }
    if let (Some(ma), Some(mb)) = (a.mate(x), a.mate(y))
        && let Err(e) = noshape_model::assembly::eval::relation_values(kind, ma.mate_type, mb.mate_type)
    {
        return Err((true, e));
    }
    Ok([x, y])
}

/// Accept the relation dialog. `base`: the mates' current values
/// (`AssemblyResult::relation_base`), the coupling's reference.
pub fn commit_relation(a: &mut Assembly, editing: Option<MateId>, kind: RelationType, mates: [MateId; 2], ratio: ExprValue, reverse: bool, base: Option<[f64; 2]>) -> MateId {
    if let Some(id) = editing
        && let Some(x) = a.relations.iter_mut().find(|x| x.id == id)
    {
        x.relation_type = kind;
        x.mates = mates;
        x.ratio = ratio;
        x.reverse = reverse;
        x.base = base;
        return id;
    }
    let id = MateId(a.next_id());
    let name = a.next_feature_name(relation_name(kind));
    a.relations.push(Relation { id, name, relation_type: kind, mates, ratio, reverse, suppressed: false, base, mate_paths: Default::default() });
    id
}

/// Accept the Mate connector dialog: mates using the connector follow its
/// owner; the connector replaces its old version or is appended.
pub fn commit_connector(a: &mut Assembly, c: AsmMateConnector) {
    for m in &mut a.mates {
        for r in std::iter::once(&mut m.a).chain(std::iter::once(&mut m.b)).chain(m.extra.iter_mut()) {
            if r.connector == Some(c.id) {
                r.instance = c.on.instance;
            }
        }
    }
    match a.connectors.iter().position(|x| x.id == c.id) {
        Some(i) => a.connectors[i] = c,
        None => a.connectors.push(c),
    }
}

/// Suppress / Unsuppress of a mate, relation or group ("Suppress mate"):
/// a configured mate's value changes in configuration `values`.
pub fn toggle_mate_suppressed(a: &mut Assembly, id: MateId, values: &ConfigValues) {
    let now = a.configured(values).mate(id).map(|m| m.suppressed);
    if let Some(now) = now
        && a.set_configured_value(ConfigTarget::Mate(id), acfg::param::UNSUPPRESSED, values, ParamValue::Bool(now))
    {
        return;
    }
    if let Some(m) = a.mates.iter_mut().find(|m| m.id == id) {
        m.suppressed = !m.suppressed;
    }
    if let Some(r) = a.relations.iter_mut().find(|r| r.id == id) {
        r.suppressed = !r.suppressed;
    }
    if let Some(g) = a.groups.iter_mut().find(|g| g.id == id) {
        g.suppressed = !g.suppressed;
    }
}

/// "Replace instance : Part 2".
pub fn replace_description(base: &str) -> String {
    format!("Replace instance : {base}")
}

/// Replace instance `id` (with `all`, every instance of the same source)
/// by `source`. Mates keep their references: where the replacement lacks
/// the same geometry names they fail, as live ("Mate cannot resolve mate
/// connectors.", qa5 MT9). Returns (replaced, 0); `old` / `new` are kept for
/// the agent API's signature.
pub fn replace_instance(a: &mut Assembly, id: InstanceId, source: InstanceSource, base: &str, all: bool, _old: &AssemblyResult, _new: Option<(&noshape_model::regen::context::Context, Option<&BodyId>)>) -> (usize, usize) {
    (a.replace_instance(id, source, base, all).len(), 0)
}

/// The message after Replace instance.
pub fn replace_message(count: usize, remapped: usize) -> String {
    if remapped > 0 { format!("Replaced {count} instance(s); {remapped} mate reference(s) matched to the nearest geometry of the same type.") } else { format!("Replaced {count} instance(s); mates are kept where the new geometry has the same names.") }
}

/// The degrees of freedom of a mate that a named position can drive, in
/// the Driving mate selector's order (0 = rotation about Z, 1..3 =
/// translation along X / Y / Z).
pub fn driven_dofs(t: noshape_model::assembly::MateType) -> &'static [u8] {
    use noshape_model::assembly::MateType;
    match t {
        MateType::Revolute => &[0],
        MateType::Slider => &[3],
        MateType::Cylindrical => &[3, 0],
        MateType::PinSlot => &[1, 0],
        MateType::Planar => &[1, 2, 0],
        MateType::Parallel => &[1, 2, 3, 0],
        _ => &[],
    }
}

/// A mate's degrees of freedom in the Animate dialog's "Select degree of
/// freedom" order: the rotation first, then X, Y, Z translations ("⟳ - z",
/// "↹ - x", …); value indices as in `Solved::mate_values`.
pub fn anim_dofs(t: MateType) -> Vec<usize> {
    let mut v: Vec<usize> = noshape_model::assembly::eval::mate_dofs(t).iter().map(|(ix, _)| *ix).collect();
    v.sort_by_key(|ix| (*ix != 0, *ix));
    v
}

/// The Animate dialog's Start / End defaults for value `dof` of mate `m`:
/// the mate's limits, else a full turn ("0 deg" → "360 deg") or a span
/// (live 2287/2288: 0 mm → 25 mm).
pub fn anim_defaults(m: &Mate, dof: usize, units: &noshape_units::UnitPrefs) -> (String, String) {
    let key = match dof {
        0 => "rz",
        1 => "x",
        2 => "y",
        _ => "z",
    };
    let fmt = |v: f64| {
        if dof == 0 {
            // Onshape's angle fields read "360 deg".
            let d = noshape_units::to_fixed(v.to_degrees(), 3);
            format!("{} deg", d.trim_end_matches('0').trim_end_matches('.'))
        } else {
            noshape_units::format_quantity(noshape_units::Quantity::meters(v), units)
        }
    };
    // Start / End default to the mate's limits (Onshape), else a full turn / a span.
    if let Some(l) = m.limits.iter().find(|(k, _)| k == key).map(|(_, l)| l.clone())
        && let (Some(a), Some(b)) = (l.min, l.max)
    {
        return (a.text, b.text);
    }
    if dof == 0 { (fmt(0.0), fmt(std::f64::consts::TAU)) } else { (fmt(0.0), fmt(0.025)) }
}

/// Select other… in an assembly: the instances (top level) the ray from
/// `o` along `d` passes through, nearest first; with Isolate on, only the
/// isolated ones.
pub fn instances_under(result: &AssemblyResult, isolate: Option<&noshape_model::assembly::OccurrenceSet>, o: glam::DVec3, d: glam::DVec3) -> Vec<InstanceId> {
    use noshape_model::display::BodyKind;
    let mut hits: Vec<(f64, InstanceId)> = Vec::new();
    for occ in &result.occurrences {
        if occ.hidden || !matches!(occ.kind, BodyKind::Solid | BodyKind::Surface) {
            continue;
        }
        if isolate.is_some_and(|s| !noshape_model::assembly::occurrence_in(s, &occ.path)) {
            continue;
        }
        let inv = occ.transform.inverse();
        let (lo, ld) = (inv.transform_point3(o), inv.transform_vector3(d));
        let m = &occ.mesh;
        let pos = |i: u32| m.positions.get(i as usize).map(|p| glam::DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64)).unwrap_or_default();
        let mut best: Option<f64> = None;
        for t in m.indices.as_chunks::<3>().0 {
            if let Some(tt) = noshape_scene::camera_ops::ray_triangle(lo, ld, pos(t[0]), pos(t[1]), pos(t[2]))
                && best.is_none_or(|b| tt < b)
            {
                best = Some(tt);
            }
        }
        if let Some(t) = best {
            match hits.iter_mut().find(|(_, id)| *id == occ.top()) {
                Some(h) => h.0 = h.0.min(t),
                None => hits.push((t, occ.top())),
            }
        }
    }
    hits.sort_by(|a, b| a.0.total_cmp(&b.0));
    hits.into_iter().map(|(_, id)| id).collect()
}

/// Add named position's default name: "Named position N".
pub fn next_named_position_name(a: &Assembly) -> String {
    let mut k = a.named_positions.len() + 1;
    while a.named_positions.iter().any(|p| p.name == format!("Named position {k}")) {
        k += 1;
    }
    format!("Named position {k}")
}

/// A named position holding the current state (placements and the driving
/// mates' values).
pub fn capture_named_position(a: &Assembly, result: &AssemblyResult, name: String) -> NamedPosition {
    NamedPosition { name, key: None, placements: result.solved.placements.clone(), mate_values: result.named_position_values(a), sub_positions: Vec::new() }
}

/// Apply a position: its driving values are imposed (the other mates stay
/// as they are); without driving mates its stored placements are solved.
pub fn apply_named_position(a: &Assembly, result: &AssemblyResult, np: &NamedPosition) -> noshape_model::assembly::eval::Solved {
    let hold: Vec<(MateId, usize, f64)> = a.position_drivers.iter().filter_map(|(m, ix)| np.mate_values.iter().find(|(x, _)| x == m).map(|(_, v)| (*m, *ix as usize, v[*ix as usize]))).collect();
    if hold.is_empty() {
        return result.prepared.solve_named_position(np);
    }
    let mut start: std::collections::HashMap<InstanceId, Placement> = result.solved.placements.iter().cloned().collect();
    for (id, p) in &np.placements {
        start.insert(*id, *p);
    }
    result.prepared.solve(&noshape_model::assembly::eval::SolveOptions { start: Some(start), hold_values: hold, ..Default::default() })
}

/// What Apply named position says in place of "<name> is applied.": a driver mate in error (live's web client), or a
/// driver that `solved` left off the position's value (help "Named positions": some Mate values could not be applied).
pub fn named_position_warning(a: &Assembly, result: &AssemblyResult, np: &NamedPosition, solved: &noshape_model::assembly::eval::Solved) -> Option<&'static str> {
    let drivers = || a.position_drivers.iter().map(|(m, ix)| (*m, *ix as usize));
    if drivers().any(|(m, _)| result.mates.iter().any(|s| s.id == m && !s.ok && !s.inactive)) {
        return Some("Mates with errors cannot be applied.");
    }
    let missed = |(m, ix): (MateId, usize)| {
        let Some((_, want)) = np.mate_values.iter().find(|(x, _)| *x == m) else { return false };
        let Some(got) = solved.mate_values.get(&m) else { return true };
        let d = got[ix] - want[ix];
        let d = if ix == 0 { d - (d / std::f64::consts::TAU).round() * std::f64::consts::TAU } else { d };
        d.abs() > 1e-6
    };
    drivers().any(missed).then_some("Some Mate values could not be applied.")
}

/// Instance menu "Add to named positions…" (live 2027, no dialog): subassembly `id` becomes a column of the Named
/// positions table, each position to pick one of its own named positions; with no position yet, "Named position 1"
/// is made from the current state. Returns the toast ("<instance> added to named positions") and the new
/// position's row, if one was made.
pub fn add_to_named_positions(a: &mut Assembly, id: InstanceId, result: &AssemblyResult) -> Result<(String, Option<usize>), String> {
    let inst = a.instance(id).ok_or("no such instance")?;
    let linked = || result.node(&[id]).is_some_and(|n| n.linked.is_some());
    if !matches!(inst.source, noshape_model::assembly::InstanceSource::Assembly { .. }) && !linked() {
        return Err("Only subassemblies can be added to named positions".into());
    }
    let toast = format!("{} added to named positions", inst.name);
    if !a.position_subs.contains(&id) {
        a.position_subs.push(id);
    }
    let made = a.named_positions.is_empty().then(|| {
        let name = next_named_position_name(a);
        let np = capture_named_position(a, result, name);
        a.insert_named_position(0, np);
        0
    });
    Ok((toast, made))
}

/// Position `i`'s choice for subassembly column `id`: one of the subassembly's named positions, by its key.
pub fn set_sub_position(a: &mut Assembly, i: usize, id: InstanceId, key: String) {
    let Some(np) = a.named_positions.get_mut(i) else { return };
    match np.sub_positions.iter_mut().find(|(x, _)| *x == id) {
        Some(e) => e.1 = key,
        None => np.sub_positions.push((id, key)),
    }
}

/// Applying a named position locks each subassembly column to the position it picks.
pub fn lock_subs_to(a: &mut Assembly, i: usize) {
    let Some(np) = a.named_positions.get(i).cloned() else { return };
    for (id, key) in np.sub_positions {
        if a.position_subs.contains(&id) {
            set_lock(a, id, SubassemblyLock::Named(key));
        }
    }
}

/// Duplicate named position's name: "<name> Copy 1", "<name> Copy 2"... (live asm-named-position-duplicate).
pub fn duplicate_position_name(a: &Assembly, name: &str) -> String {
    let mut k = 1;
    while a.named_positions.iter().any(|p| p.name == format!("{name} Copy {k}")) {
        k += 1;
    }
    format!("{name} Copy {k}")
}

/// The directions a mate's shown distances ([`noshape_model::assembly::solver::mate_values`]) run along: how far the first
/// connector lies from the second, along the first one's arrow, as its limits count (live hm1227-asm-slidersign-*: 10 mm
/// down a hole reads +10 when the connectors face each other, whichever was picked first).
pub fn mate_value_axes(r: &AssemblyResult, id: MateId) -> Option<[glam::DVec3; 3]> {
    let ms = r.mates.iter().find(|m| m.id == id)?;
    let turn = ms.frame_a?.rotation * r.prepared.xy_turn(id, ms.values[0])?.inverse();
    Some([turn * glam::DVec3::X, turn * glam::DVec3::Y, turn * glam::DVec3::Z])
}

/// The parts moved so that mate `id`'s shown value `ix` becomes `v`. Its other values stay, unless the other mates don't
/// let them: then only that one is asked for (a distance together with the other distances).
pub fn solve_mate_value(r: &AssemblyResult, id: MateId, mate_type: MateType, ix: usize, v: f64) -> Option<Solved> {
    let ms = r.mates.iter().find(|m| m.id == id)?;
    let mut target = ms.values;
    target[ix] = v;
    let start: std::collections::HashMap<InstanceId, Placement> = r.solved.placements.iter().cloned().collect();
    let solve = |all: bool| {
        let held = mate_dofs(mate_type).iter().map(|(k, _)| *k).filter(|k| all || (ix == 0) == (*k == 0));
        r.prepared.solve(&SolveOptions { hold_values: held.map(|k| (id, k, target[k])).collect(), start: Some(start.clone()), nested_start: Some(r.solved.nested.clone()), ..Default::default() })
    };
    let kept = solve(true);
    let off = kept.mate_values.get(&id).map_or(f64::MAX, |got| if ix == 0 { ((got[0] - v) * 0.5).sin().abs() } else { (got[ix] - target[ix]).abs() });
    Some(if off < 1e-7 { kept } else { solve(false) })
}

/// Reference manager › Update: instances (in `scope`, else all) referencing `key` re-pointed at `new_key`. The count.
pub fn repoint_external(a: &mut Assembly, key: &str, new_key: &str, scope: Option<&[InstanceId]>) -> usize {
    let mut n = 0;
    let pinned = &a.pinned_references;
    for i in a.instances.iter_mut().filter(|i| scope.is_none_or(|s| s.contains(&i.id)) && !pinned.contains(&i.id)) {
        if let InstanceSource::External { key: k, .. } = &mut i.source
            && k == key
        {
            *k = new_key.to_string();
            n += 1;
        }
    }
    n
}

/// Change to version… of this document's own parts, Part Studios and subassemblies (in `scope`, else all): they
/// become references to that version of the document at `path`. The count.
pub fn local_to_version(a: &mut Assembly, path: &std::path::Path, microversion: noshape_store::MicroversionId, scope: Option<&[InstanceId]>) -> usize {
    let mut n = 0;
    for i in a.instances.iter_mut().filter(|i| scope.is_none_or(|s| s.contains(&i.id))) {
        let (tab, body, config) = match &i.source {
            InstanceSource::Part { studio, body, config } => (*studio, Some(body.clone()), config.clone()),
            InstanceSource::PartStudio { studio, config } => (*studio, None, config.clone()),
            // A subassembly: that version of the Assembly (evaluated as a linked assembly).
            InstanceSource::Assembly { assembly, config } => (*assembly, None, config.clone()),
            _ => continue,
        };
        let key = crate::derived::ExternalRef { path: path.to_path_buf(), microversion, tab: tab.to_string() }.key();
        i.source = InstanceSource::External { key, body, config };
        n += 1;
    }
    n
}

/// Duplicate exploded view's name: "<name> Copy 1", "<name> Copy 2"... (live asm-explode-duplicate).
pub fn duplicate_exploded_view_name(a: &Assembly, name: &str) -> String {
    let mut k = 1;
    while a.exploded_views.iter().any(|v| v.name == format!("{name} Copy {k}")) {
        k += 1;
    }
    format!("{name} Copy {k}")
}

/// Set a driving value of position `row` (a mate's value index `ix`);
/// `current`: the mate's values now, for a mate the position hasn't stored.
pub fn set_position_value(a: &mut Assembly, row: usize, mate: MateId, ix: usize, value: f64, current: [f64; 4]) {
    if let Some(np) = a.named_positions.get_mut(row) {
        match np.mate_values.iter_mut().find(|(m, _)| *m == mate) {
            Some((_, v)) => v[ix] = value,
            None => {
                let mut v = current;
                v[ix] = value;
                np.mate_values.push((mate, v));
            }
        }
    }
}

/// Add exploded view's name: "Explode N".
pub fn next_exploded_view_name(a: &Assembly) -> String {
    format!("Explode {}", a.exploded_views.len() + 1)
}

#[cfg(test)]
mod tests {
    /// Live (behaviours "qa4 round 5 s3 mate flip" (4), assembly/760–780): the
    /// Z axes agree when they point the same way and when they are
    /// perpendicular; opposed ones flip.
    #[test]
    fn default_flip_ties_align() {
        use glam::DVec3;
        assert!(flip_for_axes(DVec3::Z, DVec3::Z));
        assert!(flip_for_axes(DVec3::NEG_Y, DVec3::Z));
        assert!(!flip_for_axes(DVec3::NEG_Z, DVec3::Z));
    }

    /// Live mated-frame-turn-1129 (angles.json), mated-frame-tie-1129 (an2-out.json) and edge-pick-connectors-1129
    /// (epc-out.json): each take's connector frames
    /// (x, y, z, part axes; both parts unturned) and the mate's secondaryAxisAlignment.
    #[test]
    fn default_turn_brings_the_x_axes_together_as_live() {
        use glam::DVec3;
        let v = |a: [f64; 3]| DVec3::from_array(a);
        let identity = [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]];
        let spline_end = [[0.6402, 0.7682, 0.], [0., 0., -1.], [-0.7682, 0.6402, 0.]];
        let pin = [[1., 0., 0.], [0., -1., 0.], [0., 0., -1.]];
        let front = [[1., 0., 0.], [0., 0., 1.], [0., -1., 0.]];
        let right = [[0., 1., 0.], [0., 0., 1.], [1., 0., 0.]];
        let left = [[0., 1., 0.], [0., 0., -1.], [-1., 0., 0.]];
        let back = [[1., 0., 0.], [0., 0., -1.], [0., 1., 0.]];
        let h = std::f64::consts::FRAC_1_SQRT_2;
        let (arc, other_arc) = ([[h, h, 0.], [0., 0., 1.], [h, -h, 0.]], [[h, -h, 0.], [0., 0., 1.], [-h, -h, 0.]]);
        let fillet_edge = [[1., -0.0008, 0.], [0., 0., 1.], [-0.0008, -1., 0.]];
        let takes = [
            ("a/c", spline_end, identity, 0),
            ("b/d", identity, spline_end, 3),
            ("e", pin, identity, 0),
            ("f", identity, pin, 0),
            ("e2", pin, front, 0),
            ("f2", front, pin, 0),
            ("h", identity, right, 3),
            ("g/g1/g6, all four tied", right, identity, 3),
            ("g2", left, identity, 3),
            ("g3", front, identity, 0),
            ("g4", back, identity, 0),
            ("g5", right, front, 3),
            ("g7", identity, left, 3),
            // Live mate-turn-tie-1222: a fillet along x (its frame is the left face's) and a pin's axis.
            ("fillet a/b, the pin first", pin, left, 1),
            ("fillet d, the fillet first, tied", left, pin, 3),
            ("fillet f, a right face, then the pin, tied", right, pin, 3),
            ("e1", identity, fillet_edge, 0),
            ("e4, PLUS_X and MINUS_Y tied", identity, arc, 0),
            ("e5, PLUS_X and PLUS_Y tied", identity, other_arc, 1),
            // Live asm-spline-revolute-pin-to-fillet-arc-ok: e5's tie as the pin sees it, on e4's arc.
            ("a pin, then e4's arc, PLUS_X and PLUS_Y tied", pin, arc, 0),
        ];
        let got: Vec<_> = takes.iter().map(|(n, a, b, _)| (*n, turn_for_axes(v(a[0]), v(a[1]), v(b[0])))).collect();
        let want: Vec<_> = takes.iter().map(|(n, _, _, t)| (*n, *t)).collect();
        assert_eq!(got, want);
    }

    use super::*;
    use glam::DVec3;

    fn part(index: u32, width: f64) -> CatalogPart {
        let body = BodyId { feature: noshape_model::reference::FeatureId(1), index };
        (body, format!("Part {}", index + 1), Some((DVec3::ZERO, DVec3::new(width, 0.01, 0.01))))
    }

    #[test]
    fn mate_preview_moves_the_first_picked_unless_fixed() {
        use noshape_model::assembly::{MateConnectorRef, MateType};
        use noshape_model::reference::Reference;
        let mut a = Assembly::default();
        let p0 = insert_part(&mut a, TabId(7), "Part Studio 1", Some(part(0, 0.04)), ConfigValues::default());
        let p1 = insert_part(&mut a, TabId(7), "Part Studio 1", Some(part(1, 0.02)), ConfigValues::default());
        let c = |i: InstanceId| MateConnectorRef::on(i, vec![], Reference::Origin);
        let m = Mate::new(MateId(9), "Revolute 1".into(), MateType::Revolute, c(p1), c(p0));
        assert_eq!(mate_preview_moving(&a, &m), p1, "the first picked moves");
        a.instance_mut(p1).unwrap().fixed = true;
        assert_eq!(mate_preview_moving(&a, &m), p0, "a fixed first pick stays; the other moves");
    }

    #[test]
    fn new_mates_are_hidden_edited_ones_keep_their_visibility() {
        use noshape_model::assembly::{MateConnectorRef, MateType};
        use noshape_model::reference::Reference;
        let mut a = Assembly::default();
        let c = |i: u64| MateConnectorRef::on(InstanceId(i), vec![], Reference::Origin);
        let m = Mate::new(MateId(5), "Fastened 1".into(), MateType::Fastened, c(1), c(2));
        commit_mate(&mut a, m, None, &ConfigValues::default());
        assert!(a.mates[0].hidden, "live: a new mate is hidden");
        let mut shown = a.mates[0].clone();
        shown.hidden = false;
        commit_mate(&mut a, shown, Some(MateId(5)), &ConfigValues::default());
        assert!(!a.mates[0].hidden, "editing keeps the mate's own visibility");
    }

    #[test]
    fn first_insert_lands_at_the_origin_later_ones_follow_the_cursor() {
        let mut a = Assembly::default();
        let studio = TabId(7);
        // The first instance into an empty assembly: origins aligned, placed
        // there without following the cursor.
        let first = insert_part(&mut a, studio, "Part Studio 1", Some(part(0, 0.04)), ConfigValues::default());
        assert!(inserted_into_empty(&a, &[first]));
        assert_eq!(a.instance(first).unwrap().placement, Placement::default());
        // The same part again starts at +1/8 of its bounding box (live qa5
        // pass 7: 5, 2.5, 1.25 for a 40 x 20 x 10 block); it then follows
        // the cursor once that enters the graphics area.
        let second = insert_part(&mut a, studio, "Part Studio 1", Some(part(0, 0.04)), ConfigValues::default());
        assert!(!inserted_into_empty(&a, &[second]));
        let t = DVec3::from(a.instance(second).unwrap().placement.translation);
        assert!((t - DVec3::new(0.005, 0.00125, 0.00125)).length() < 1e-12, "{t:?}");
        // Another part starts with its origin on the assembly origin.
        let other = insert_part(&mut a, studio, "Part Studio 1", Some(part(1, 0.02)), ConfigValues::default());
        assert!(!inserted_into_empty(&a, &[other]));
        assert_eq!(a.instance(other).unwrap().placement, Placement::default());
        // A whole Part Studio's parts into an empty assembly: all at the origin.
        let mut b = Assembly::default();
        let ids = vec![insert_part(&mut b, studio, "Part Studio 1", Some(part(0, 0.04)), ConfigValues::default()), insert_part(&mut b, studio, "Part Studio 1", Some(part(1, 0.02)), ConfigValues::default())];
        assert!(inserted_into_empty(&b, &ids));
        assert!(ids.iter().all(|id| b.instance(*id).unwrap().placement == Placement::default()));
    }

    #[test]
    fn a_studio_inserted_twice_keeps_its_parts_together() {
        let mut a = Assembly::default();
        let parts = || vec![part(0, 0.04), part(1, 0.02)];
        let at = |a: &Assembly, ids: &[InstanceId]| ids.iter().map(|id| a.instance(*id).unwrap().placement).collect::<Vec<_>>();
        let first = insert_studio_parts(&mut a, TabId(7), "Part Studio 1", parts(), ConfigValues::default());
        assert_eq!(at(&a, &first), vec![Placement::default(); 2]);
        let second = insert_studio_parts(&mut a, TabId(7), "Part Studio 1", parts(), ConfigValues::default());
        let placed = at(&a, &second);
        assert_eq!(placed[0], placed[1], "one place for both");
        assert!((DVec3::from(placed[0].translation) - DVec3::new(0.005, 0.00125, 0.00125)).length() < 1e-12, "{placed:?}");
        // With only one of them there already as well.
        insert_part(&mut a, TabId(7), "Part Studio 1", Some(part(1, 0.02)), ConfigValues::default());
        let third = insert_studio_parts(&mut a, TabId(7), "Part Studio 1", parts(), ConfigValues::default());
        let placed = at(&a, &third);
        assert_eq!(placed[0], placed[1], "one place for both");
    }

    /// qa5 A13: the relation dialog's defaults and Mate(s) entries as live.
    #[test]
    fn relation_dialog_matches_live() {
        assert_eq!(relation_default_ratio(RelationType::Gear), "1");
        assert_eq!(relation_default_ratio(RelationType::Screw), "25 mm");
        assert_eq!(relation_value_label(RelationType::RackAndPinion), "Distance per revolution");
        assert_eq!(relation_value_label(RelationType::Linear), "Relation ratio");
        assert_eq!(relation_mate_label(RelationType::Gear, 1, MateType::Cylindrical, "Cylindrical 1"), "⟳ - z - Cylindrical 1");
        assert_eq!(relation_mate_label(RelationType::RackAndPinion, 1, MateType::Slider, "Slider 1"), "↹ - z - Slider 1");
        assert_eq!(relation_mate_label(RelationType::Linear, 1, MateType::Cylindrical, "Cylindrical 1"), "↹ - z - Cylindrical 1");
        assert_eq!(relation_mate_label(RelationType::Screw, 0, MateType::Cylindrical, "Cylindrical 1"), "Cylindrical 1");
    }

    /// qa5 CA2: the instance menu's "Select instances with same (part and
    /// same) configuration".
    #[test]
    fn select_instances_with_same_configuration() {
        let (doc, mut a) = (Document::default(), Assembly::default());
        let studio = TabId(7);
        let big = ConfigValues([("size".to_string(), "Big".to_string())].into_iter().collect());
        let p0 = insert_part(&mut a, studio, "Part Studio 1", Some(part(0, 0.04)), big.clone());
        let p0b = insert_part(&mut a, studio, "Part Studio 1", Some(part(0, 0.04)), big.clone());
        let p1 = insert_part(&mut a, studio, "Part Studio 1", Some(part(1, 0.02)), big.clone());
        let small = insert_part(&mut a, studio, "Part Studio 1", Some(part(0, 0.04)), ConfigValues::default());
        assert_eq!(same_configuration(&doc, &a, p0, false), vec![p0, p0b, p1]);
        assert_eq!(same_configuration(&doc, &a, p0, true), vec![p0, p0b]);
        assert_eq!(same_configuration(&doc, &a, small, true), vec![small]);
    }
}

// ------------------------------------------------------------ instance menu

pub const MOVE_TO_NEW_SUBASSEMBLY: &str = "Move to new subassembly";
pub const CREATE_EMPTY_SUBASSEMBLY: &str = "Create empty subassembly";
pub const DISSOLVE_SUBASSEMBLY: &str = "Dissolve subassembly";

fn assembly_mut(doc: &mut noshape_model::Document, tab: TabId) -> Option<&mut Assembly> {
    match doc.tab_mut(tab).map(|t| &mut t.content) {
        Some(noshape_model::document::TabContent::Assembly(a)) => Some(a),
        _ => None,
    }
}

/// Instances Move to new subassembly takes (pattern / mirror copies stay).
pub fn movable_to_subassembly(a: &Assembly, ids: &[InstanceId]) -> Vec<InstanceId> {
    ids.iter().copied().filter(|id| a.instance(*id).is_some() && a.generated_by(*id).is_none()).collect()
}

/// Move to new subassembly: a new Assembly tab holding the instances (and
/// their mates and dependent patterns), inserted in their place. Returns the
/// new instance.
pub fn move_to_new_subassembly(doc: &mut noshape_model::Document, tab: TabId, ids: &[InstanceId]) -> Option<InstanceId> {
    let name = noshape_model::assembly::ops::next_assembly_tab_name(doc);
    let sub_tab = doc.add_tab(&name, noshape_model::document::TabContent::Assembly(Box::default()));
    let (sub, sid) = assembly_mut(doc, tab)?.move_to_new_subassembly(ids, sub_tab, &name);
    if let Some(t) = doc.tab_mut(sub_tab) {
        t.content = noshape_model::document::TabContent::Assembly(Box::new(sub));
    }
    Some(sid)
}

/// Create empty subassembly: a new, empty Assembly tab inserted here.
pub fn create_empty_subassembly(doc: &mut noshape_model::Document, tab: TabId) -> Option<InstanceId> {
    let name = noshape_model::assembly::ops::next_assembly_tab_name(doc);
    let sub_tab = doc.add_tab(&name, noshape_model::document::TabContent::Assembly(Box::default()));
    let parent = assembly_mut(doc, tab)?;
    let id = InstanceId(parent.next_id());
    let n = parent.next_instance_name(&name);
    parent.instances.push(Instance::new(id, n, InstanceSource::Assembly { assembly: sub_tab, config: Default::default() }, Placement::default()));
    Some(id)
}

/// Dissolve subassembly: its instances and mates move up into this
/// assembly; the subassembly tab is left empty when nothing else uses it.
/// Returns the instances made.
pub fn dissolve_subassemblies(doc: &mut noshape_model::Document, tab: TabId, ids: &[InstanceId]) -> Vec<InstanceId> {
    use noshape_model::document::TabContent;
    let mut created = Vec::new();
    for sid in ids {
        let Some(InstanceSource::Assembly { assembly: sub_tab, .. }) = assembly_mut(doc, tab).and_then(|p| p.instance(*sid)).map(|i| i.source.clone()) else { continue };
        let Some(TabContent::Assembly(sub)) = doc.tab(sub_tab).map(|t| t.content.clone()) else { continue };
        if let Some(parent) = assembly_mut(doc, tab) {
            created.extend(parent.dissolve_subassembly(*sid, &sub));
        }
        let used_elsewhere = doc.tabs.iter().any(|t| match &t.content {
            TabContent::Assembly(a) => a.instances.iter().any(|i| matches!(i.source, InstanceSource::Assembly { assembly, .. } if assembly == sub_tab)),
            _ => false,
        });
        if !used_elsewhere && let Some(t) = doc.tab_mut(sub_tab) {
            t.content = TabContent::Assembly(Box::default());
        }
    }
    created
}

/// Paste's history entry ("Paste Part 1 <1>", "Paste 3 items").
pub fn paste_description(clip: &noshape_model::assembly::ops::InstanceClipboard) -> String {
    match clip.instances.as_slice() {
        [one] => format!("Paste {}", one.name),
        all => format!("Paste {} items", all.len()),
    }
}

pub fn best_tessellation_description(on: bool) -> &'static str {
    if on { "Use best available tessellation" } else { "Use automatic tessellation setting" }
}

pub fn set_best_tessellation(a: &mut Assembly, ids: &[InstanceId], on: bool) {
    for id in ids {
        if let Some(i) = a.instance_mut(*id) {
            i.best_tessellation = on;
        }
    }
}

pub const INSTANCE_PROPERTIES_DESCRIPTION: &str = "Instance properties";

/// Pin reference / Unpin reference of an instance of another document's version (live 2464: no dialog, no toast).
pub fn set_reference_pinned(a: &mut Assembly, id: InstanceId, on: bool) {
    a.pinned_references.retain(|x| *x != id);
    if on {
        a.pinned_references.push(id);
    }
}

pub fn pin_reference_description(on: bool) -> &'static str {
    if on { "Pin reference" } else { "Unpin reference" }
}

/// Instance properties…: the Reference designator (empty clears it).
pub fn set_reference_designator(a: &mut Assembly, id: InstanceId, value: &str) {
    if let Some(i) = a.instance_mut(id) {
        i.reference_designator = Some(value.trim().to_string()).filter(|s| !s.is_empty());
    }
}

/// Lock / follow position: the history entry and the message the view shows (`was`: the lock before;
/// `position`: the name of the position it locks to).
pub fn lock_description(name: &str, lock: &SubassemblyLock, was: &SubassemblyLock, position: Option<&str>) -> (String, String) {
    let message = match lock {
        SubassemblyLock::Flexible if matches!(was, SubassemblyLock::Named(_)) => "Assembly is unlocked from named position.".to_string(),
        // Live asm-menu-unlock: unlocking a subassembly locked at its current position.
        SubassemblyLock::Flexible => format!("{name} position unlocked."),
        SubassemblyLock::Current => format!("{name} locked at current position."),
        SubassemblyLock::Named(key) => format!("{name} locked at named position {}.", position.unwrap_or(key)),
    };
    (format!("Lock/follow position : {name}"), message)
}

pub fn set_lock(a: &mut Assembly, id: InstanceId, lock: SubassemblyLock) {
    if let Some(i) = a.instance_mut(id) {
        i.lock = lock;
    }
}

/// What a Dynamic suppression expression is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DynTarget {
    Instance(InstanceId),
    Mate(MateId),
    /// An instance folder (its instances).
    Folder(MateId),
}

pub const DYNAMIC_SUPPRESSION_DESCRIPTION: &str = "Dynamic suppression";

/// Set (or remove, `None`) an "Unsuppressed if" expression.
pub fn set_unsuppressed_if(a: &mut Assembly, target: DynTarget, text: Option<String>) {
    let text = text.filter(|t| !t.trim().is_empty());
    match target {
        DynTarget::Instance(id) => {
            if let Some(i) = a.instance_mut(id) {
                i.unsuppressed_if = text;
            }
        }
        DynTarget::Mate(id) => {
            if let Some(m) = a.mates.iter_mut().find(|m| m.id == id) {
                m.unsuppressed_if = text;
            } else if a.patterns.iter().any(|p| p.id == id) || a.relations.iter().any(|r| r.id == id) || a.groups.iter().any(|g| g.id == id) || a.connector(id).is_some() {
                match text {
                    Some(t) => a.unsuppressed_if.insert(id, t),
                    None => a.unsuppressed_if.remove(&id),
                };
            }
        }
        DynTarget::Folder(id) => {
            if let Some(f) = a.folders.iter_mut().find(|f| f.id == id) {
                f.unsuppressed_if = text;
            }
        }
    }
}

pub const ADD_FOLDER_DESCRIPTION: &str = "Add selection to folder";
pub const UNPACK_FOLDER_DESCRIPTION: &str = "Unpack folder";

/// Add selection to folder… with the name typed in its popup (empty: the
/// default "New folder").
pub fn add_folder(a: &mut Assembly, instances: &[InstanceId], features: &[MateId], name: &str) -> MateId {
    let id = a.add_folder(instances, features);
    let name = name.trim();
    if !name.is_empty()
        && let Some(f) = a.folders.iter_mut().find(|f| f.id == id)
    {
        f.name = name.to_string();
    }
    id
}

pub fn change_configuration_description(name: &str) -> String {
    format!("Change configuration : {name}")
}

pub const EDIT_PART_STUDIO_DESCRIPTION: &str = "Edit Part Studio instance";

/// A Part Studio inserted as one rigid instance, of this document or of another one.
pub fn is_whole_part_studio(source: &InstanceSource) -> bool {
    match source {
        InstanceSource::PartStudio { .. } => true,
        InstanceSource::External { key, body: None, .. } => crate::derived::ExternalDocs.studio(key).is_some_and(|(doc, tab)| matches!(doc.tab(tab).map(|t| &t.content), Some(TabContent::PartStudio(_)))),
        _ => false,
    }
}

/// The ✓ of Edit Part Studio instance; false when it leaves everything as it was (no undo step then, live
/// hm1227-asm-rigid-edit4).
pub fn edit_part_studio_instance(asm: &mut Assembly, id: InstanceId, contents: StudioContents, config: Option<ConfigValues>) -> bool {
    let Some(inst) = asm.instance_mut(id) else { return false };
    let mut changed = std::mem::replace(&mut inst.contents, contents) != contents;
    if let (Some(new), InstanceSource::PartStudio { config, .. } | InstanceSource::External { config, .. }) = (config, &mut inst.source)
        && *config != new
    {
        *config = new;
        changed = true;
    }
    changed
}

/// Does assembly `tab` (transitively) contain assembly `target`?
pub fn contains_assembly(doc: &noshape_model::Document, tab: TabId, target: TabId, depth: usize) -> bool {
    if tab == target || depth > 16 {
        return true;
    }
    let Some(noshape_model::document::TabContent::Assembly(a)) = doc.tab(tab).map(|t| &t.content) else { return false };
    a.instances.iter().any(|i| match &i.source {
        InstanceSource::Assembly { assembly, .. } | InstanceSource::DerivedMirror { assembly, .. } => contains_assembly(doc, *assembly, target, depth + 1),
        _ => false,
    })
}

/// The instance list's drops: onto an instance row (above it), a folder
/// row or a subassembly instance row.
pub const REORDER_INSTANCES: &str = "Reorder instances";
pub const ADD_TO_FOLDER: &str = "Add to folder";
pub const MOVE_TO_SUBASSEMBLY: &str = "Move to subassembly";
pub const CYCLIC_SUBASSEMBLY: &str = "Cannot move the instance into the subassembly because it would create cyclical references";

/// Whether moving `ids` into subassembly instance `sub_inst` would put a
/// subassembly inside itself.
pub fn would_cycle(doc: &noshape_model::Document, a: &Assembly, ids: &[InstanceId], sub_inst: InstanceId) -> bool {
    let Some(InstanceSource::Assembly { assembly: sub_tab, .. }) = a.instance(sub_inst).map(|i| &i.source) else { return false };
    ids.iter().any(|id| a.instance(*id).is_some_and(|i| matches!(i.source, InstanceSource::Assembly { assembly, .. } if contains_assembly(doc, assembly, *sub_tab, 0))))
}

/// Dropped onto subassembly instance `sub_inst`: the instances move into
/// that subassembly (its tab), keeping their places. Err when one of them
/// is or contains that subassembly. The moved instances.
pub fn move_into_subassembly(doc: &mut noshape_model::Document, tab: TabId, ids: &[InstanceId], sub_inst: InstanceId) -> Result<Vec<InstanceId>, &'static str> {
    use noshape_model::document::TabContent;
    let Some(TabContent::Assembly(parent)) = doc.tab(tab).map(|t| &t.content) else { return Ok(vec![]) };
    let Some(InstanceSource::Assembly { assembly: sub_tab, .. }) = parent.instance(sub_inst).map(|i| i.source.clone()) else { return Ok(vec![]) };
    if would_cycle(doc, parent, ids, sub_inst) {
        return Err(CYCLIC_SUBASSEMBLY);
    }
    let Some(TabContent::Assembly(mut sub)) = doc.tab(sub_tab).map(|t| t.content.clone()) else { return Ok(vec![]) };
    let mut moved = Vec::new();
    if let Some(TabContent::Assembly(parent)) = doc.tab_mut(tab).map(|t| &mut t.content) {
        moved = parent.move_into_subassembly(ids, sub_inst, &mut sub);
    }
    if let Some(t) = doc.tab_mut(sub_tab) {
        t.content = TabContent::Assembly(sub);
    }
    Ok(moved)
}

/// The Mirror strategy's Update (live "skb (10-23 15:30)").
pub const CREATE_MIRRORED_STUDIO: &str = "Create mirrored Part Studio";

/// The sources of the Derived mirror seeds, once each: the Part Studios of part instances and the assemblies of
/// subassembly instances.
pub fn derived_seed_studios(a: &Assembly, derived: &[InstanceId]) -> Vec<TabId> {
    let mut out = Vec::new();
    for id in derived {
        if let Some(InstanceSource::Part { studio: tab, .. } | InstanceSource::Assembly { assembly: tab, .. }) = a.instance(*id).map(|i| &i.source)
            && !out.contains(tab)
        {
            out.push(*tab);
        }
    }
    out
}

/// A Mirror's (source, its "-Mirrored" Part Studio or assembly) pairs for its Derived seeds: the Derived copies use
/// the mirrored studio's parts and the mirrored assemblies.
pub fn mirrored_studios(doc: &noshape_model::Document, a: &Assembly, derived: &[InstanceId]) -> Vec<(TabId, TabId)> {
    derived_seed_studios(a, derived).into_iter().filter_map(|s| doc.mirrored_tab(s).map(|m| (s, m))).collect()
}

/// Snap mode's edit (the history text).
pub const SNAP_DESCRIPTION: &str = "Insert : Fastened (snap)";

/// Snap mode (Shift+S; a mate connector on each of two instances): the
/// first pick's instance moves onto the second, frames aligned (the second
/// moves instead when the first is fixed and it isn't), and a Fastened mate
/// joins them. Refused with the app's message. The new mate.
pub fn snap(a: &mut Assembly, result: &AssemblyResult, src: MateConnectorRef, dst: MateConnectorRef, units: &noshape_units::UnitPrefs) -> Result<MateId, &'static str> {
    if src.instance == dst.instance {
        return Err("Snap: pick the target on a different instance.");
    }
    let (Some(fs), Some(fd)) = (result.connector_world(&src, units), result.connector_world(&dst, units)) else {
        return Err("Snap: a mate connector could not be resolved.");
    };
    let fixed = |id: InstanceId, a: &Assembly| id == InstanceId::ORIGIN || a.instance(id).is_some_and(|i| i.fixed);
    let (mover, moving, stay, fm, ft) = if fixed(src.instance, a) && !fixed(dst.instance, a) { (dst.instance, dst, src, fd, fs) } else { (src.instance, src, dst, fs, fd) };
    if fixed(mover, a) {
        return Err("Snap: both instances are fixed.");
    }
    let pose = result.solved.placement(mover).ok_or("Snap: a mate connector could not be resolved.")?;
    let np = noshape_model::assembly::eval::snap_placement(&pose, &fm, &ft);
    if let Some(i) = a.instance_mut(mover) {
        i.placement = np;
    }
    let id = MateId(a.next_id());
    let name = a.next_feature_name("Fastened");
    // The snap leaves the frames aligned, so the Fastened holds them flipped (its own alignment is face to face).
    let mut m = Mate::new(id, name, MateType::Fastened, moving, stay);
    m.flip_primary = true;
    a.mates.push(m);
    Ok(id)
}

/// Insert a Part Studio sketch as an instance ("Insert : Sketch 1").
pub fn insert_sketch(a: &mut Assembly, studio: TabId, sketch: noshape_model::FeatureId, name: &str, config: ConfigValues) -> InstanceId {
    let id = InstanceId(a.next_id());
    let n = a.next_instance_name(name);
    a.instances.push(Instance::new(id, n, InstanceSource::Sketch { studio, sketch, config }, Placement::default()));
    id
}

// ------------------------------------------------------------ standard content

/// Where Insert puts standard content in a hole.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stack {
    /// Insert: a washer or nut goes under a bolt already in the hole.
    Plain,
    /// Insert closest to selection: against the picked face, what was there
    /// moves onto the new part.
    Closest,
    /// Insert furthest from selection: at the far end of the stack.
    Furthest,
}

/// Live (behaviours "Standard content: … stacking").
pub const STACK_TOPPED: &str = "Component on top of existing stack cannot accept additional top stack components.";

fn stacks(a: &Assembly, id: InstanceId) -> bool {
    use noshape_model::assembly::standard;
    a.instance(id).and_then(|i| i.source.standard()).and_then(standard::component).is_some_and(|c| !c.shape.has_length())
}

fn same_connector(c: &MateConnectorRef, at: &MateConnectorRef) -> bool {
    c.instance == at.instance && c.path == at.path && c.reference == at.reference && c.align == at.align
}

/// The fastened mate on connector `at`: its index and whether `at` is its `b`.
fn held(a: &Assembly, at: &MateConnectorRef) -> Option<(usize, bool)> {
    a.mates.iter().position(|m| !m.suppressed && m.mate_type == MateType::Fastened && (same_connector(&m.b, at) || same_connector(&m.a, at))).map(|k| (k, same_connector(&a.mates[k].b, at)))
}

/// Insert furthest from selection: the free connector at the outer end of
/// the stack on `hole` (past every nut and washer); None when a bolt or
/// screw tops it.
fn stack_end(a: &Assembly, hole: &MateConnectorRef) -> Option<MateConnectorRef> {
    use noshape_model::assembly::standard;
    let mut at = hole.clone();
    for _ in 0..32 {
        let Some((k, at_is_b)) = held(a, &at) else { return Some(at) };
        let other = if at_is_b { a.mates[k].a.clone() } else { a.mates[k].b.clone() };
        if !stacks(a, other.instance) {
            return None;
        }
        let next = if other.reference == standard::connector_reference(0) { 1 } else { 0 };
        at = MateConnectorRef::on(other.instance, other.path.clone(), standard::connector_reference(next));
    }
    Some(at)
}

/// Insert furthest onto a stack topped by a bolt is refused.
pub fn stack_topped(a: &Assembly, holes: &[MateConnectorRef]) -> bool {
    holes.iter().any(|h| stack_end(a, h).is_none())
}

pub fn insert_standard_description(spec: &noshape_model::assembly::standard::StandardSpec) -> String {
    format!("Insert : {}", spec.part_name())
}

/// Insert standard content: one instance per hole, fastened there (or one
/// unplaced instance without holes). `flip`: the `a` key while inserting.
pub fn insert_standard(a: &mut Assembly, spec: &noshape_model::assembly::standard::StandardSpec, holes: &[MateConnectorRef], flip: bool, mode: Stack) -> Vec<InstanceId> {
    use noshape_model::assembly::standard;
    let base = spec.part_name();
    let mut ids = Vec::new();
    for _ in 0..holes.len().max(1) {
        let id = InstanceId(a.next_id());
        let name = a.next_instance_name(&base);
        a.instances.push(Instance::new(id, name, InstanceSource::Standard { spec: spec.clone() }, Placement::default()));
        ids.push(id);
    }
    // (Connectors into the part, live's sense: flipped back for the Fastened, the part outside the face as before.)
    let into = standard::connectors_into_part(spec);
    for (id, hole) in ids.iter().zip(holes) {
        let mut src = MateConnectorRef::on(*id, vec![], standard::connector_reference(0));
        src.flip = flip != into;
        let mut top = MateConnectorRef::on(*id, vec![], standard::connector_reference(1));
        top.flip = into;
        let fastened = |a: &mut Assembly, x: MateConnectorRef, y: MateConnectorRef| {
            let mid = MateId(a.next_id());
            let n = a.next_feature_name("Fastened");
            a.mates.push(Mate::new(mid, n, MateType::Fastened, x, y));
        };
        if mode == Stack::Furthest {
            let at = stack_end(a, hole).unwrap_or_else(|| hole.clone());
            fastened(a, src, at);
            continue;
        }
        // Closest (and Insert of a washer / nut into a hole holding a
        // bolt): the part goes against the face. Live: the face's
        // Fastened is re-pointed from what sat there to the new part,
        // and a new Fastened joins the new part's top to it.
        let under = held(a, hole).filter(|(k, at_is_b)| {
            let other = if *at_is_b { &a.mates[*k].a } else { &a.mates[*k].b };
            stacks(a, *id) && (mode == Stack::Closest || !stacks(a, other.instance))
        });
        match under {
            Some((k, at_is_b)) => {
                let m = &mut a.mates[k];
                let was = if at_is_b { std::mem::replace(&mut m.a, src) } else { std::mem::replace(&mut m.b, src) };
                fastened(a, top, was);
            }
            None => fastened(a, src, hole.clone()),
        }
    }
    ids
}

pub fn edit_standard_description(spec: &noshape_model::assembly::standard::StandardSpec) -> String {
    format!("Edit standard content : {}", spec.part_name())
}

/// The same for content of the user's own library.
pub fn edit_own_standard_description(name: &str) -> String {
    format!("Edit standard content : {name}")
}

/// Edit standard content instance: the instances take the new size /
/// length (mates stay: face names do not depend on the size).
pub fn edit_standard(a: &mut Assembly, ids: &[InstanceId], spec: &noshape_model::assembly::standard::StandardSpec) {
    let name = spec.part_name();
    for id in ids {
        let base = a.next_instance_name(&name);
        if let Some(i) = a.instance_mut(*id) {
            i.source = InstanceSource::Standard { spec: spec.clone() };
            i.name = base;
        }
    }
}
