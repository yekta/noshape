//! Three-way merge of tabs (Onshape's "Merge changes" for a tab).
//!
//! Part Studios merge feature-by-feature (matched by feature id): changes
//! made on only one side are applied; features changed on both sides are
//! reported as conflicts and keep "ours", or the source's in a Merge
//! ([`merge_from_source`]: live ver-flow-merge-same-feature, B1's name wins; a feature one side deleted is gone). Assemblies merge item by item
//! ([`merge_json`]). Other tab kinds merge whole-tab (one-sided changes
//! win, otherwise ours).

use crate::document::{Tab, TabContent};
use crate::params::ParamValue;
use crate::partstudio::{Feature, PartStudio};
use crate::reference::FeatureId;
use crate::sketch_feature::SketchData;
use serde_json::Value;
use std::collections::{HashMap, HashSet};

#[derive(Debug, Default, Clone, PartialEq)]
pub struct MergeReport {
    pub conflicts: Vec<FeatureId>,
    pub added: Vec<FeatureId>,
    pub removed: Vec<FeatureId>,
    pub changed: Vec<FeatureId>,
    /// Changes of one side that the other side's took the place of: the names of what was changed.
    pub dropped: Vec<String>,
}

pub fn merge_part_studio(base: &PartStudio, ours: &PartStudio, theirs: &PartStudio) -> (PartStudio, MergeReport) {
    merge_part_studio_with(base, ours, theirs, false)
}

/// [`merge_part_studio`] where a feature changed on both sides takes theirs when `theirs_wins`.
pub fn merge_part_studio_with(base: &PartStudio, ours: &PartStudio, theirs: &PartStudio, theirs_wins: bool) -> (PartStudio, MergeReport) {
    let mut report = MergeReport::default();
    // (The numbers of its parts aren't an edit of a feature: they come together at the end.)
    let index = |ps: &PartStudio| -> HashMap<FeatureId, Feature> { ps.features.iter().map(|f| (f.id, Feature { part_numbers: None, ..f.clone() })).collect() };
    let b = index(base);
    let o = index(ours);
    let t = index(theirs);
    let mut result = ours.clone();

    // Changes and deletions coming from theirs.
    for (id, bf) in &b {
        let of = o.get(id);
        let tf = t.get(id);
        match (of, tf) {
            (Some(of), Some(tf)) if tf != bf => {
                if of == bf {
                    if let Some(slot) = result.features.iter_mut().find(|f| f.id == *id) {
                        *slot = tf.clone();
                    }
                    report.changed.push(*id);
                } else if of != tf {
                    let together = if theirs_wins { sketches_together(bf, of, tf) } else { None };
                    let (merged, clash) = together.unwrap_or_else(|| (tf.clone(), true));
                    if clash {
                        report.conflicts.push(*id);
                    }
                    if theirs_wins && let Some(slot) = result.features.iter_mut().find(|f| f.id == *id) {
                        *slot = merged;
                    }
                }
            }
            // Deleted in theirs: gone, also when ours edited it in a Merge (live ws-1118: Main renamed Sketch 1, B1
            // deleted it, merged: gone; deleted in ours and edited in theirs stays deleted, below).
            (Some(of), None) => {
                if of != bf {
                    report.conflicts.push(*id);
                }
                if of == bf || theirs_wins {
                    result.features.retain(|f| f.id != *id);
                    report.removed.push(*id);
                }
            }
            _ => {}
        }
    }
    // Additions from theirs: insert after the nearest preceding feature that exists in the result.
    let base_ids: HashSet<FeatureId> = b.keys().copied().collect();
    for (i, tf) in theirs.features.iter().enumerate() {
        if base_ids.contains(&tf.id) || o.contains_key(&tf.id) {
            continue;
        }
        let mut insert_at = 0;
        for prev in theirs.features[..i].iter().rev() {
            if let Some(p) = result.features.iter().position(|f| f.id == prev.id) {
                insert_at = p + 1;
                break;
            }
        }
        if insert_at < result.features.len() {
            result.keep_made_order();
        }
        result.features.insert(insert_at.min(result.features.len()), tf.clone());
        report.added.push(tf.id);
    }
    let mut clashes = Clashes::new(theirs_wins);
    for f in report.conflicts.iter().filter_map(|id| o.get(id)) {
        clashes.item = Some(f.name.clone());
        clashes.note("");
    }
    clashes.item = None;
    if let Some(rest) = merge_rest(base, ours, theirs, &mut clashes) {
        report.dropped = clashes.dropped;
        result = PartStudio { features: result.features, made_order: result.made_order, ..rest };
    }
    let numbers = |ps: &PartStudio, id: FeatureId| ps.feature(id).and_then(|f| f.part_numbers.clone());
    for f in &mut result.features {
        let (b, o, t) = (numbers(base, f.id), numbers(ours, f.id), numbers(theirs, f.id));
        f.part_numbers = match (o, t) {
            (Some(o), Some(t)) => Some(crate::part_numbers::merged(b.as_deref().unwrap_or_default(), &o, &t, theirs_wins)),
            (o, t) => o.or(t),
        };
    }
    result.rollback = None;
    (result, report)
}

/// A sketch both sides of a merge changed (their curves numbered alike, [`crate::sketch_ids`]): what either drew, deleted
/// or dimensioned, and `theirs` where both changed the same; whether they did.
fn sketches_together(base: &Feature, ours: &Feature, theirs: &Feature) -> Option<(Feature, bool)> {
    const SKETCH: &str = "sketch";
    let sketch = |f: &Feature| match f.params.get(SKETCH) {
        Some(ParamValue::Sketch(s)) => Some(s.clone()),
        _ => None,
    };
    let (b, o, t) = (sketch(base)?, sketch(ours)?, sketch(theirs)?);
    let mut sides = [serde_json::to_value(&*b).ok()?, serde_json::to_value(&*o).ok()?, serde_json::to_value(&*t).ok()?];
    // (Deleted on one side: gone, also where the other side's solve moved it.)
    for list in ["/sketch/entities", "/sketch/constraints"] {
        let ids = |v: &Value| -> HashSet<String> { v.pointer(list).and_then(Value::as_object).into_iter().flat_map(|m| m.keys().cloned()).collect() };
        let (in_ours, in_theirs) = (ids(&sides[1]), ids(&sides[2]));
        let gone: Vec<String> = ids(&sides[0]).into_iter().filter(|id| !in_ours.contains(id) || !in_theirs.contains(id)).collect();
        for m in sides.iter_mut().filter_map(|v| v.pointer_mut(list)?.as_object_mut()) {
            gone.iter().for_each(|id| drop(m.remove(id)));
        }
    }
    // (Where a solve left the curves on either side is for the next solve to say.)
    const SOLVED: [&str; 10] = ["pos", "aux", "anchor", "radius", "major", "minor", "held direction", "next entity", "next constraint", "origins"];
    let mut clashes = Clashes::new(true);
    let mut merged: SketchData = serde_json::from_value(merge_values("", &sides[0], &sides[1], &sides[2], &mut clashes)).ok()?;
    let mut clash = clashes.dropped.iter().any(|d| !SOLVED.contains(&d.as_str()));
    merged.sketch.count_on_from(o.sketch.next_ids());
    merged.sketch.count_on_from(t.sketch.next_ids());
    merged.sketch.order_as(&o.sketch, &t.sketch);
    merged.drop_loose_ends();
    merged.origins = t.origins.clone();
    let without = |f: &Feature| {
        let mut f = f.clone();
        f.params.set(SKETCH, ParamValue::Sketch(Default::default()));
        f
    };
    let (rb, ro, rt) = (without(base), without(ours), without(theirs));
    clash |= rb != ro && rb != rt && ro != rt;
    let mut out = if rt == rb { ours.clone() } else { theirs.clone() };
    out.params.set(SKETCH, ParamValue::Sketch(std::sync::Arc::new(merged)));
    Some((out, clash))
}

/// Everything but the features: names and properties of the parts, colours, configuration, folders, views, contexts.
fn merge_rest(base: &PartStudio, ours: &PartStudio, theirs: &PartStudio, clashes: &mut Clashes) -> Option<PartStudio> {
    let rest = |ps: &PartStudio| serde_json::to_value(PartStudio { features: Vec::new(), made_order: Vec::new(), ..ps.clone() }).ok();
    let merged = merge_values("", &rest(base)?, &rest(ours)?, &rest(theirs)?, clashes);
    serde_json::from_value(merged).ok()
}

/// A Part Studio as `theirs` has it, with the feature values `ours` changed since `base` (what `theirs` changed too stays
/// theirs).
pub fn with_late_values(base: Option<&[u8]>, ours: Option<&[u8]>, theirs: Option<&[u8]>) -> Option<Vec<u8>> {
    let as_is = || theirs.map(<[u8]>::to_vec);
    let parse = |b: Option<&[u8]>| b.and_then(|b| crate::deep_names::read_json::<Tab>(b).ok());
    let (Some(b), Some(o), Some(mut t)) = (parse(base), parse(ours), parse(theirs)) else { return as_is() };
    let (TabContent::PartStudio(bp), TabContent::PartStudio(op), TabContent::PartStudio(tp)) = (&b.content, &o.content, &mut t.content) else { return as_is() };
    let mut any = false;
    for of in &op.features {
        let (Some(bf), Some(tf)) = (bp.feature(of.id), tp.features.iter_mut().find(|f| f.id == of.id)) else { continue };
        if tf.part_numbers.is_none() && of.part_numbers.is_some() {
            tf.part_numbers = of.part_numbers.clone();
            any = true;
        }
        for (k, v) in &of.params.0 {
            if bf.params.get(k) != Some(v) && bf.params.get(k) == tf.params.get(k) {
                tf.params.set(k, v.clone());
                any = true;
            }
        }
    }
    let configured = |ps: &PartStudio, c: &crate::configuration::ConfiguredParam| ps.configuration.configured.iter().find(|x| x.feature == c.feature && x.param == c.param).cloned();
    for oc in &op.configuration.configured {
        let (Some(bc), Some(tc)) = (configured(bp, oc), tp.configuration.configured.iter_mut().find(|x| x.feature == oc.feature && x.param == oc.param)) else { continue };
        for (row, v) in &oc.values {
            if bc.values.get(row) != Some(v) && bc.values.get(row) == tc.values.get(row) {
                tc.values.insert(row.clone(), v.clone());
                any = true;
            }
        }
    }
    if any { serde_json::to_vec(&t).ok() } else { as_is() }
}

/// Merge serialized tabs; returns merged bytes (None = deleted).
pub fn merge_tab_blobs(base: Option<&[u8]>, ours: Option<&[u8]>, theirs: Option<&[u8]>) -> Option<Vec<u8>> {
    merge_tab_blobs_with(base, ours, theirs, false).0
}

/// A Merge of `theirs` (the source) into `ours`: as [`merge_tab_blobs`], a Part Studio's feature changed on both
/// sides taking the source's (live ver-flow-merge-same-feature: the same feature renamed on both, B1's name wins).
/// Also what was dropped: "Assembly 1: Fastened 1".
pub fn merge_from_source(base: Option<&[u8]>, ours: Option<&[u8]>, theirs: Option<&[u8]>) -> (Option<Vec<u8>>, Vec<String>) {
    merge_tab_blobs_with(base, ours, theirs, true)
}

fn merge_tab_blobs_with(base: Option<&[u8]>, ours: Option<&[u8]>, theirs: Option<&[u8]>, theirs_wins: bool) -> (Option<Vec<u8>>, Vec<String>) {
    let parse = |b: Option<&[u8]>| {
        let mut tab = b.and_then(|b| crate::deep_names::read_json::<Tab>(b).ok())?;
        match &mut tab.content {
            TabContent::PartStudio(ps) => ps.upgrade_saved_params(),
            TabContent::Drawing(d) => d.upgrade_title_lines(),
            _ => {}
        }
        Some(tab)
    };
    match (parse(base), parse(ours), parse(theirs)) {
        (Some(b), Some(mut o), Some(t)) => {
            if let (TabContent::PartStudio(bp), TabContent::PartStudio(op), TabContent::PartStudio(tp)) = (&b.content, &o.content, &t.content) {
                let (merged, report) = merge_part_studio_with(bp, op, tp, theirs_wins);
                o.content = TabContent::PartStudio(merged);
                if o.name == b.name || theirs_wins && t.name != b.name {
                    o.name = t.name.clone();
                }
                let dropped = report.dropped.iter().map(|d| format!("{}: {d}", o.name)).collect();
                return (serde_json::to_vec(&o).ok(), dropped);
            }
            // Assemblies and Variable Studios merge item by item (instances, mates, connectors, … matched by id, variables
            // by name; other fields one by one).
            if let (TabContent::Assembly(_), TabContent::Assembly(_), TabContent::Assembly(_)) | (TabContent::VariableStudio(_), TabContent::VariableStudio(_), TabContent::VariableStudio(_)) = (&b.content, &o.content, &t.content) {
                let (Ok(bv), Ok(ov), Ok(tv)) = (serde_json::to_value(&b.content), serde_json::to_value(&o.content), serde_json::to_value(&t.content)) else { return (ours.map(|x| x.to_vec()), Vec::new()) };
                let mut clashes = Clashes::new(theirs_wins);
                if let Ok(merged) = serde_json::from_value::<TabContent>(merge_values("", &bv, &ov, &tv, &mut clashes)) {
                    o.content = merged;
                }
                if o.name == b.name || theirs_wins && t.name != b.name {
                    o.name = t.name.clone();
                }
                let dropped = clashes.dropped.iter().map(|d| format!("{}: {d}", o.name)).collect();
                return (serde_json::to_vec(&o).ok(), dropped);
            }
            // Feature Studios merge as a whole: take theirs if only they changed.
            if let (TabContent::FeatureStudio(bf), TabContent::FeatureStudio(of), TabContent::FeatureStudio(tf)) = (&b.content, &o.content, &t.content) {
                let both = of != bf && tf != bf && of != tf;
                if tf != bf && (of == bf || theirs_wins) {
                    o.content = TabContent::FeatureStudio(tf.clone());
                }
                if o.name == b.name || theirs_wins && t.name != b.name {
                    o.name = t.name.clone();
                }
                let dropped = if both { vec![o.name.clone()] } else { Vec::new() };
                return (serde_json::to_vec(&o).ok(), dropped);
            }
            (if theirs_wins && base != theirs { theirs } else { ours }.map(|x| x.to_vec()), if base != theirs && base != ours && ours != theirs { vec![o.name] } else { Vec::new() })
        }
        _ => (ours.map(|x| x.to_vec()), Vec::new()),
    }
}

/// Which side a value takes that both changed, and what was dropped for it.
struct Clashes {
    theirs_win: bool,
    /// The item it is in, by its name.
    item: Option<String>,
    dropped: Vec<String>,
}

/// What tells a list's items apart.
#[derive(Clone, Copy)]
enum Items {
    /// These fields of theirs.
    Fields(&'static [&'static str]),
    /// The first of these fields they have.
    Either(&'static [&'static str]),
    /// Their first value: pairs of a thing and what is said about it.
    First,
    /// Nothing but themselves: a set.
    Themselves,
}

impl Items {
    /// The items of list `field`; None: one value (a vector, steps whose order matters).
    fn of(field: &str) -> Option<Items> {
        Some(match field {
            // Renamed, a position keeps its first name as its key.
            "named_positions" | "exploded_views" => Items::Either(&["key", "name"]),
            "display_states" | "named_views" => Items::Fields(&["name"]),
            "configured" => Items::Fields(&["feature", "target", "variable", "param", "field"]),
            "variables" => Items::Fields(&["name"]),
            // A pattern's copies.
            "generated" => Items::Fields(&["seed", "index"]),
            "hidden" => Items::Fields(&["copy"]),
            "appearances" => Items::Fields(&["target"]),
            "property_tables" => Items::Fields(&["part"]),
            "rows" => Items::Fields(&["config"]),
            // A sketch's intersection curves.
            "intersections" => Items::Fields(&["entities"]),
            "part_properties" | "placements" | "start" | "mate_values" | "sub_positions" | "occurrences" | "bend_order" | "default_names" | "plane_sizes" | "plane_centers" | "nested" | "nested_deep" => Items::First,
            "instances" | "patterns" | "features" | "hidden_instances" | "hidden_features" | "hidden_occurrences" | "known" | "position_subs" | "position_drivers" | "pinned_references" | "auto_hidden" | "hidden_defaults" | "made_order" | "suppressed" => Items::Themselves,
            _ => return None,
        })
    }

    fn key(self, item: &Value) -> Option<String> {
        match self {
            Items::Fields(names) => {
                let of: Vec<Option<&Value>> = names.iter().map(|n| item.get(n)).collect();
                of.iter().any(Option::is_some).then(|| format!("{of:?}"))
            }
            Items::Either(names) => names.iter().find_map(|n| item.get(n)).map(Value::to_string),
            Items::First => item.get(0).map(Value::to_string),
            Items::Themselves => Some(item.to_string()),
        }
    }
}

/// Three-way merge of JSON values: a side's change wins over an unchanged
/// other side; objects merge key by key; lists of objects that all carry
/// an `"id"`, and the lists [`Items::of`] knows, merge item by item (additions
/// from theirs after the item they follow there, deletions on one side applied
/// when the other side left the item alone); anything changed differently on both sides keeps ours.
pub fn merge_json(base: &Value, ours: &Value, theirs: &Value) -> Value {
    merge_values("", base, ours, theirs, &mut Clashes::new(false))
}

fn merge_values(field: &str, base: &Value, ours: &Value, theirs: &Value, clashes: &mut Clashes) -> Value {
    if ours == theirs || theirs == base {
        return ours.clone();
    }
    if ours == base {
        return theirs.clone();
    }
    match (base, ours, theirs) {
        (Value::Object(b), Value::Object(o), Value::Object(t)) => {
            let mut out = o.clone();
            for (k, tv) in t {
                match (b.get(k), o.get(k)) {
                    (Some(bv), Some(ov)) => {
                        out.insert(k.clone(), merge_values(k, bv, ov, tv, clashes));
                    }
                    // Lists and maps are left out while they're empty.
                    (None, Some(ov)) if ov != tv => {
                        let empty = match ov {
                            Value::Array(_) => Value::Array(Vec::new()),
                            Value::Object(_) => Value::Object(Default::default()),
                            _ => Value::Null,
                        };
                        out.insert(k.clone(), merge_values(k, &empty, ov, tv, clashes));
                    }
                    // Added by theirs only.
                    (None, None) => {
                        out.insert(k.clone(), tv.clone());
                    }
                    // Deleted by ours: stays deleted unless theirs changed it.
                    (Some(bv), None) if bv != tv => {
                        out.insert(k.clone(), tv.clone());
                    }
                    _ => {}
                }
            }
            // Deleted by theirs, untouched by ours.
            for (k, bv) in b {
                if !t.contains_key(k) && o.get(k) == Some(bv) {
                    out.remove(k);
                }
            }
            Value::Object(out)
        }
        // A context's parts, each in its place ([`crate::in_context::number_alike`]).
        (Value::Array(b), Value::Array(o), Value::Array(t)) if field == "bodies" && b.len() == o.len() && o.len() == t.len() => {
            let one = |((b, o), t): ((&Value, &Value), &Value)| if o == t || t == b { o.clone() } else if o == b { t.clone() } else { clashes.pick(field, o, t) };
            Value::Array(b.iter().zip(o).zip(t).map(one).collect())
        }
        (Value::Array(b), Value::Array(o), Value::Array(t)) => {
            let by_id = |v: &Value| v.get("id").map(Value::to_string);
            let all = |key: &dyn Fn(&Value) -> Option<String>| [b, o, t].iter().all(|l| l.iter().all(|v| key(v).is_some()));
            let known = Items::of(field);
            let by_kind = |v: &Value| known.and_then(|k| k.key(v));
            let key: &dyn Fn(&Value) -> Option<String> = if all(&by_id) {
                &by_id
            } else if all(&by_kind) {
                &by_kind
            } else {
                return clashes.pick(field, ours, theirs);
            };
            Value::Array(merge_lists(field, b, o, t, key, clashes))
        }
        _ => clashes.pick(field, ours, theirs),
    }
}

impl Clashes {
    fn new(theirs_win: bool) -> Self {
        Clashes { theirs_win, item: None, dropped: Vec::new() }
    }

    fn note(&mut self, field: &str) {
        self.note_as(field, "");
    }

    fn note_deleted(&mut self, field: &str) {
        self.note_as(field, " (deleted)");
    }

    fn note_as(&mut self, field: &str, more: &str) {
        let what = self.item.clone().unwrap_or_else(|| field.replace('_', " ")) + more;
        if !self.dropped.contains(&what) {
            self.dropped.push(what);
        }
    }

    /// `of` with what it drops said of `item` of the list `field`.
    fn within<T>(&mut self, field: &str, item: &Value, of: impl FnOnce(&mut Self) -> T) -> T {
        let name = item.get("name").or_else(|| item.get(1)?.get("name")).and_then(Value::as_str).filter(|n| !n.is_empty()).map(str::to_string);
        let around = self.item.clone();
        self.item = name.or_else(|| around.clone()).or_else(|| Some(field.replace('_', " ")));
        let out = of(self);
        self.item = around;
        out
    }

    fn pick(&mut self, field: &str, ours: &Value, theirs: &Value) -> Value {
        self.note(field);
        if self.theirs_win { theirs.clone() } else { ours.clone() }
    }
}

fn merge_lists(field: &str, base: &[Value], ours: &[Value], theirs: &[Value], key: &dyn Fn(&Value) -> Option<String>, clashes: &mut Clashes) -> Vec<Value> {
    let index = |l: &[Value]| -> HashMap<Option<String>, usize> { l.iter().enumerate().rev().map(|(i, v)| (key(v), i)).collect() };
    let (in_base, in_ours, in_theirs) = (index(base), index(ours), index(theirs));
    let mut out: Vec<Value> = Vec::with_capacity(ours.len().max(theirs.len()));
    for ov in ours {
        let k = key(ov);
        match (in_base.get(&k).map(|i| &base[*i]), in_theirs.get(&k).map(|i| &theirs[*i])) {
            // A Merge takes the whole value list of a configured parameter the source changed (live dm batch 2: Main's
            // Large 50 mm lost to B1's Small 25 / Large 45, no conflict).
            (Some(bv), Some(tv)) if field == "configured" && clashes.theirs_win && bv != tv => out.push(tv.clone()),
            (Some(bv), Some(tv)) => out.push(clashes.within(field, ov, |c| merge_values("", bv, ov, tv, c))),
            (None, Some(tv)) => out.push(clashes.within(field, ov, |c| merge_values("", &Value::Null, ov, tv, c))),
            // Deleted by theirs: gone unless ours changed it.
            (Some(bv), None) if bv == ov => {}
            // In a Merge also then, as a Part Studio's features (live ws-1118).
            (Some(_), None) if clashes.theirs_win => clashes.within(field, ov, |c| c.note_deleted(field)),
            _ => out.push(ov.clone()),
        }
    }
    let mut follows: Option<Option<String>> = None;
    for tv in theirs {
        let k = key(tv);
        if !in_base.contains_key(&k) && !in_ours.contains_key(&k) {
            let mut at = follows.as_ref().and_then(|f| out.iter().position(|x| key(x) == *f)).map_or(0, |p| p + 1);
            // Ours' new ones there go first (live hm0102-doc-mergeall MP4 to MP6).
            while out.get(at).is_some_and(|x| !in_base.contains_key(&key(x))) {
                at += 1;
            }
            out.insert(at, tv.clone());
            follows = Some(k);
        } else if out.iter().any(|x| key(x) == k) {
            follows = Some(k);
        } else if in_base.get(&k).is_some_and(|i| &base[*i] != tv) {
            clashes.within(field, tv, |c| c.note_deleted(field));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use noshape_units::UnitPrefs;

    #[test]
    fn json_merges_items_by_id() {
        use serde_json::json;
        let base = json!({"instances": [{"id": 1, "x": 0}, {"id": 2, "x": 0}], "mates": [], "name": "a"});
        let ours = json!({"instances": [{"id": 1, "x": 5}, {"id": 2, "x": 0}, {"id": 3, "x": 0}], "mates": [], "name": "a"});
        let theirs = json!({"instances": [{"id": 1, "x": 0}, {"id": 4, "x": 1}], "mates": [{"id": 9}], "name": "b"});
        let m = merge_json(&base, &ours, &theirs);
        // Ours' edit of 1 and addition of 3 kept, theirs' deletion of 2 and
        // additions of 4 and the mate taken, theirs' rename taken.
        assert_eq!(m, json!({"instances": [{"id": 1, "x": 5}, {"id": 3, "x": 0}, {"id": 4, "x": 1}], "mates": [{"id": 9}], "name": "b"}));
        // Both changed the same value: ours.
        assert_eq!(merge_json(&json!(1), &json!(2), &json!(3)), json!(2));
    }

    fn studio_with(n: usize) -> PartStudio {
        let mut ps = PartStudio::new();
        for _ in 0..n {
            let f = ps.new_feature("extrude", &UnitPrefs::default()).unwrap();
            ps.features.push(f);
        }
        ps
    }

    /// Redo of an edit undone when an arrow's value came in: the edit's own changes, and that value where it changed none.
    #[test]
    fn a_late_value_goes_into_what_the_redone_edit_left() {
        use crate::configuration::ConfiguredParam;
        use crate::params::ParamValue;
        let mut base = studio_with(2);
        let (a, b) = (base.features[0].id, base.features[1].id);
        base.configuration.configured.push(ConfiguredParam { input: "size".into(), feature: b, param: "late".into(), values: [("Large".to_string(), ParamValue::Bool(false))].into() });
        let blob = |ps: &PartStudio| serde_json::to_vec(&Tab { id: noshape_model_data::document::TabId(1), name: "Part Studio 1".into(), content: TabContent::PartStudio(ps.clone()) }).unwrap();
        let mut ours = base.clone();
        ours.features[0].params.set("late", ParamValue::Bool(true));
        ours.features[0].params.set("both", ParamValue::Text("late".into()));
        ours.configuration.configured[0].values.insert("Large".into(), ParamValue::Bool(true));
        let mut theirs = base.clone();
        theirs.features[0].params.set("both", ParamValue::Text("edit".into()));
        theirs.features[0].name = "Renamed".into();
        let redone = |theirs: &PartStudio| {
            let tab: Tab = serde_json::from_slice(&with_late_values(Some(&blob(&base)), Some(&blob(&ours)), Some(&blob(theirs))).unwrap()).unwrap();
            let TabContent::PartStudio(ps) = tab.content else { panic!("a Part Studio") };
            ps
        };
        let ps = redone(&theirs);
        let f = ps.feature(a).unwrap();
        assert_eq!((f.name.as_str(), f.params.bool("late"), f.params.text("both")), ("Renamed", true, "edit"));
        assert_eq!(ps.configuration.configured[0].values["Large"], ParamValue::Bool(true));
        theirs.features.remove(0);
        assert!(redone(&theirs).feature(a).is_none(), "a redone Delete deletes");
    }

    #[test]
    fn one_sided_edits_merge() {
        let base = studio_with(2);
        let mut ours = base.clone();
        let mut theirs = base.clone();
        ours.features[0].name = "Ours".into();
        theirs.features[1].name = "Theirs".into();
        let added = theirs.new_feature("fillet", &UnitPrefs::default()).unwrap();
        theirs.features.push(added.clone());
        let (m, r) = merge_part_studio(&base, &ours, &theirs);
        assert_eq!(m.features.len(), 3);
        assert_eq!(m.features[0].name, "Ours");
        assert_eq!(m.features[1].name, "Theirs");
        assert_eq!(m.features[2].id, added.id);
        assert!(r.conflicts.is_empty());
    }

    #[test]
    fn both_sided_edit_is_conflict_keeping_ours() {
        let base = studio_with(1);
        let mut ours = base.clone();
        let mut theirs = base.clone();
        ours.features[0].name = "A".into();
        theirs.features[0].name = "B".into();
        let (m, r) = merge_part_studio(&base, &ours, &theirs);
        assert_eq!(m.features[0].name, "A");
        assert_eq!(r.conflicts.len(), 1);
        // A Merge: the source's (live ver-flow-merge-same-feature).
        let (m, r) = merge_part_studio_with(&base, &ours, &theirs, true);
        assert_eq!(m.features[0].name, "B");
        assert_eq!(r.conflicts.len(), 1);
    }

    /// Live ws-1118: edited on one side and deleted on the other, a Merge leaves it deleted both ways.
    #[test]
    fn a_merge_deletes_what_one_side_deleted_and_the_other_edited() {
        let base = studio_with(2);
        let mut edited = base.clone();
        edited.features[0].name = "Renamed".into();
        let mut deleted = base.clone();
        deleted.features.remove(0);
        let (m, _) = merge_part_studio_with(&base, &edited, &deleted, true);
        assert_eq!(m.features.len(), 1, "edited in the target, deleted in the source: gone");
        let (m, _) = merge_part_studio_with(&base, &deleted, &edited, true);
        assert_eq!(m.features.len(), 1, "deleted in the target, edited in the source: stays deleted");
    }
}
