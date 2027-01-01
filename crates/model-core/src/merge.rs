//! Three-way merge of tabs (Onshape's "Merge changes" for a tab).
//!
//! Part Studios merge feature-by-feature (matched by feature id): changes
//! made on only one side are applied; features changed on both sides are
//! reported as conflicts and keep "ours", or the source's in a Merge
//! ([`merge_from_source`]: live ver-flow-merge-same-feature, B1's name wins; a feature one side deleted is gone). Assemblies merge item by item
//! ([`merge_json`]). Other tab kinds merge whole-tab (one-sided changes
//! win, otherwise ours).

use crate::document::{Tab, TabContent};
use crate::partstudio::{Feature, PartStudio};
use crate::reference::FeatureId;
use std::collections::{HashMap, HashSet};

#[derive(Debug, Default, Clone, PartialEq)]
pub struct MergeReport {
    pub conflicts: Vec<FeatureId>,
    pub added: Vec<FeatureId>,
    pub removed: Vec<FeatureId>,
    pub changed: Vec<FeatureId>,
}

pub fn merge_part_studio(base: &PartStudio, ours: &PartStudio, theirs: &PartStudio) -> (PartStudio, MergeReport) {
    merge_part_studio_with(base, ours, theirs, false)
}

/// [`merge_part_studio`] where a feature changed on both sides takes theirs when `theirs_wins`.
pub fn merge_part_studio_with(base: &PartStudio, ours: &PartStudio, theirs: &PartStudio, theirs_wins: bool) -> (PartStudio, MergeReport) {
    let mut report = MergeReport::default();
    let index = |ps: &PartStudio| -> HashMap<FeatureId, Feature> { ps.features.iter().map(|f| (f.id, f.clone())).collect() };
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
                    report.conflicts.push(*id);
                    if theirs_wins && let Some(slot) = result.features.iter_mut().find(|f| f.id == *id) {
                        *slot = tf.clone();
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
    // Configuration / properties: take theirs if only they changed.
    if ours.configuration == base.configuration && theirs.configuration != base.configuration {
        result.configuration = theirs.configuration.clone();
    } else if theirs_wins && theirs.configuration != base.configuration {
        merge_configuration_from_source(&base.configuration, &theirs.configuration, &mut result.configuration);
    }
    if ours.part_properties == base.part_properties && theirs.part_properties != base.part_properties {
        result.part_properties = theirs.part_properties.clone();
    }
    if ours.property_tables == base.property_tables && theirs.property_tables != base.property_tables {
        result.property_tables = theirs.property_tables.clone();
    }
    if ours.annotations == base.annotations && theirs.annotations != base.annotations {
        result.annotations = theirs.annotations.clone();
    }
    if ours.default_tolerances == base.default_tolerances && theirs.default_tolerances != base.default_tolerances {
        result.default_tolerances = theirs.default_tolerances.clone();
    }
    result.keep_part_colours(&theirs.part_colours);
    result.rollback = None;
    (result, report)
}

/// A Merge where both sides changed the configuration: the source's inputs if it changed them, and each configured
/// parameter the source changed takes the source's whole value list (live dm batch 2: Main's Large 50 mm lost to B1's
/// Small 25 / Large 45, no conflict).
fn merge_configuration_from_source(base: &crate::configuration::Configuration, theirs: &crate::configuration::Configuration, result: &mut crate::configuration::Configuration) {
    if theirs.inputs != base.inputs {
        result.inputs = theirs.inputs.clone();
    }
    let same = |a: &crate::configuration::ConfiguredParam, b: &crate::configuration::ConfiguredParam| a.feature == b.feature && a.param == b.param;
    for t in &theirs.configured {
        if base.configured.contains(t) {
            continue;
        }
        match result.configured.iter_mut().find(|r| same(r, t)) {
            Some(r) => *r = t.clone(),
            None => result.configured.push(t.clone()),
        }
    }
    for b in &base.configured {
        if !theirs.configured.iter().any(|t| same(t, b)) {
            result.configured.retain(|r| !same(r, b));
        }
    }
}

/// A Part Studio as `theirs` has it, with the feature values `ours` changed since `base` (what `theirs` changed too stays
/// theirs).
pub fn with_late_values(base: Option<&[u8]>, ours: Option<&[u8]>, theirs: Option<&[u8]>) -> Option<Vec<u8>> {
    let as_is = || theirs.map(<[u8]>::to_vec);
    let parse = |b: Option<&[u8]>| b.and_then(|b| serde_json::from_slice::<Tab>(b).ok());
    let (Some(b), Some(o), Some(mut t)) = (parse(base), parse(ours), parse(theirs)) else { return as_is() };
    let (TabContent::PartStudio(bp), TabContent::PartStudio(op), TabContent::PartStudio(tp)) = (&b.content, &o.content, &mut t.content) else { return as_is() };
    let mut any = false;
    for of in &op.features {
        let (Some(bf), Some(tf)) = (bp.feature(of.id), tp.features.iter_mut().find(|f| f.id == of.id)) else { continue };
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
    merge_tab_blobs_with(base, ours, theirs, false)
}

/// A Merge of `theirs` (the source) into `ours`: as [`merge_tab_blobs`], a Part Studio's feature changed on both
/// sides taking the source's (live ver-flow-merge-same-feature: the same feature renamed on both, B1's name wins).
pub fn merge_from_source(base: Option<&[u8]>, ours: Option<&[u8]>, theirs: Option<&[u8]>) -> Option<Vec<u8>> {
    merge_tab_blobs_with(base, ours, theirs, true)
}

fn merge_tab_blobs_with(base: Option<&[u8]>, ours: Option<&[u8]>, theirs: Option<&[u8]>, theirs_wins: bool) -> Option<Vec<u8>> {
    let parse = |b: Option<&[u8]>| {
        let mut tab = b.and_then(|b| serde_json::from_slice::<Tab>(b).ok())?;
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
                let (merged, _) = merge_part_studio_with(bp, op, tp, theirs_wins);
                o.content = TabContent::PartStudio(merged);
                if o.name == b.name {
                    o.name = t.name.clone();
                }
                return serde_json::to_vec(&o).ok();
            }
            // Assemblies merge item by item (instances, mates, connectors, …
            // matched by id; other fields one by one).
            if let (TabContent::Assembly(_), TabContent::Assembly(_), TabContent::Assembly(_)) = (&b.content, &o.content, &t.content) {
                let (Ok(bv), Ok(ov), Ok(tv)) = (serde_json::to_value(&b.content), serde_json::to_value(&o.content), serde_json::to_value(&t.content)) else { return ours.map(|x| x.to_vec()) };
                if let Ok(merged) = serde_json::from_value::<TabContent>(merge_json(&bv, &ov, &tv)) {
                    o.content = merged;
                }
                if o.name == b.name {
                    o.name = t.name.clone();
                }
                return serde_json::to_vec(&o).ok();
            }
            // Feature Studios merge as a whole: take theirs if only they changed.
            if let (TabContent::FeatureStudio(bf), TabContent::FeatureStudio(of), TabContent::FeatureStudio(tf)) = (&b.content, &o.content, &t.content) {
                if of == bf && tf != bf {
                    o.content = TabContent::FeatureStudio(tf.clone());
                }
                if o.name == b.name {
                    o.name = t.name.clone();
                }
                return serde_json::to_vec(&o).ok();
            }
            ours.map(|x| x.to_vec())
        }
        _ => ours.map(|x| x.to_vec()),
    }
}

/// Three-way merge of JSON values: a side's change wins over an unchanged
/// other side; objects merge key by key; lists of objects that all carry
/// an `"id"` merge item by item (additions from theirs after the item they
/// follow there, deletions on one side applied when the other side left
/// the item alone); anything changed differently on both sides keeps ours.
pub fn merge_json(base: &serde_json::Value, ours: &serde_json::Value, theirs: &serde_json::Value) -> serde_json::Value {
    use serde_json::Value;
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
                        out.insert(k.clone(), merge_json(bv, ov, tv));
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
        (Value::Array(b), Value::Array(o), Value::Array(t)) => {
            let id = |v: &Value| v.get("id").map(|i| i.to_string());
            let keyed = |a: &Vec<Value>| a.iter().all(|v| id(v).is_some());
            if !(keyed(b) && keyed(o) && keyed(t)) || (o.is_empty() && t.is_empty()) {
                return ours.clone();
            }
            let find = |a: &Vec<Value>, k: &str| a.iter().find(|v| id(v).as_deref() == Some(k)).cloned();
            let mut out: Vec<Value> = Vec::with_capacity(o.len().max(t.len()));
            for ov in o {
                let k = id(ov).unwrap_or_default();
                match (find(b, &k), find(t, &k)) {
                    (Some(bv), Some(tv)) => out.push(merge_json(&bv, ov, &tv)),
                    // Deleted by theirs: gone unless ours changed it.
                    (Some(bv), None) if bv == *ov => {}
                    _ => out.push(ov.clone()),
                }
            }
            for (i, tv) in t.iter().enumerate() {
                let k = id(tv).unwrap_or_default();
                if find(b, &k).is_some() || find(o, &k).is_some() {
                    continue;
                }
                let at = t[..i].iter().rev().find_map(|p| out.iter().position(|x| id(x) == id(p))).map_or(0, |p| p + 1);
                out.insert(at.min(out.len()), tv.clone());
            }
            Value::Array(out)
        }
        _ => ours.clone(),
    }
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
        assert_eq!(m, json!({"instances": [{"id": 1, "x": 5}, {"id": 4, "x": 1}, {"id": 3, "x": 0}], "mates": [{"id": 9}], "name": "b"}));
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

    #[test]
    fn a_merge_keeps_the_part_colours_of_both_sides() {
        let mut base = studio_with(1);
        let common = base.features[0].id;
        base.part_colours = vec![(common, 0)];
        let add = |ps: &PartStudio, depth: u64, colour: usize| {
            let mut ps = ps.clone();
            let mut f = ps.new_feature("extrude", &UnitPrefs::default()).unwrap();
            f.id = crate::reference::FeatureId(1000 + depth);
            ps.part_colours.push((f.id, colour));
            ps.features.push(f);
            ps
        };
        let (ours, theirs) = (add(&base, 1, 1), add(&base, 2, 4));
        let (merged, _) = merge_part_studio(&base, &ours, &theirs);
        let colours: Vec<_> = merged.features.iter().map(|f| merged.part_colour(f.id)).collect();
        assert_eq!((colours.len(), merged.part_colours.len()), (3, 3));
        for (id, colour) in [(common, 0), (ours.features[1].id, 1), (theirs.features[1].id, 4)] {
            assert_eq!(merged.part_colour(id), Some(colour));
        }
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
