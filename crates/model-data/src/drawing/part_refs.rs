//! What a drawing refers to an assembly's parts by: the instance's own id ([`occurrence_id`]), in every place of a sheet
//! that holds one ([`Sheet::part_refs`]).

use super::{AddedSource, Annotation, AnnotationKind, DrawingView, PointRef, Sheet, TableKind, ViewId, ViewKind};
use crate::assembly::InstanceId;
use crate::reference::{BodyId, FeatureId, TopoName};
use crate::stable_hash::stable_hash;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

const OCCURRENCE: u64 = 1 << 63;

/// The id of part `body` of the instance at `path`: the same whatever comes before it in the list, in every
/// configuration and version of the assembly.
pub fn occurrence_id(path: &[InstanceId], body: &BodyId) -> BodyId {
    let id = stable_hash(&(path, body.feature.0, body.index));
    BodyId { feature: FeatureId(OCCURRENCE | id), index: body.index & 0xFFFF }
}

/// The id a part had in drawings made before it was the instance's own: its place among the assembly's parts.
pub fn numbered_id(place: usize, body: &BodyId) -> BodyId {
    BodyId { feature: body.feature, index: ((place as u32 + 1) << 16) | (body.index & 0xFFFF) }
}

fn is_numbered(id: &BodyId) -> bool {
    id.feature.0 & OCCURRENCE == 0 && id.index >= 1 << 16 && id.index != u32::MAX
}

/// The id of no part: what a part's becomes when it isn't there.
pub fn lost_part(id: &BodyId) -> BodyId {
    BodyId { feature: FeatureId(OCCURRENCE | id.feature.0), index: id.index }
}

/// What the numbered ids of a view that has since gone to another source or state still count in
/// (the drawing crate's `keep_numbered`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct NumberedIn {
    #[serde(flatten)]
    pub source: AddedSource,
    /// Pinned: the version (`source.at` is empty).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
}

/// A part id, with the name of the face, edge or vertex of that part it is there for.
type Visit<'a> = &'a mut dyn FnMut(ViewId, &mut BodyId, Option<&mut TopoName>);

fn in_point(p: &mut PointRef, view: ViewId, f: Visit) {
    match p {
        PointRef::Vertex { body, name } | PointRef::Center { body, name } | PointRef::Midpoint { body, name } | PointRef::Quadrant { body, name, .. } => f(view, body, Some(name)),
        PointRef::Thread { body, .. } => f(view, body, None),
        PointRef::Intersection { body, name, body2, name2 } => {
            f(view, body, Some(name));
            f(view, body2, Some(name2));
        }
    }
}

fn in_view(v: &mut DrawingView, f: Visit) {
    let id = v.id;
    if let ViewKind::Base { part: Some(b), .. } = &mut v.kind {
        f(id, b, None);
    }
    let points = v.cut_anchor.iter_mut().map(|(p, _)| p).chain(&mut v.section_depth_ref).chain(v.broken_out.iter_mut().flat_map(|b| &mut b.depth_ref));
    points.for_each(|p| in_point(p, id, f));
    let edges = v.hidden_edges.iter_mut().map(|(b, n)| (b, n)).chain(v.edge_styles.iter_mut().map(|s| (&mut s.body, &mut s.name)));
    edges.for_each(|(b, n)| f(id, b, Some(n)));
    let parts = v.exclude_from_cut.iter_mut().chain(&mut v.hidden_parts).chain(v.broken_out.iter_mut().flat_map(|b| &mut b.exclude));
    parts.for_each(|b| f(id, b, None));
}

fn in_annotation(a: &mut Annotation, f: Visit) {
    let view = a.kind.view();
    for r in &mut a.refs {
        // (A geometric tolerance's leaders, slots 100 on, are each on a view of their own.)
        let of = match &a.kind {
            AnnotationKind::Gdt { leaders, .. } if r.slot >= 100 => leaders.get(r.slot as usize - 100).and_then(|l| l.view),
            _ => view,
        };
        if let Some(v) = of {
            in_point(&mut r.point, v, f);
        }
    }
    let Some(view) = view else { return };
    if let Some(p) = a.target.as_mut().and_then(|t| t.origin_ref.as_mut()) {
        in_point(p, view, f);
    }
    if let AnnotationKind::Balloon { callout, .. } = &mut a.kind {
        callout.part.iter_mut().chain(callout.stacked.iter_mut().flat_map(|s| &mut s.body)).for_each(|b| f(view, b, None));
    }
}

impl Sheet {
    /// Every part id the sheet holds, with the view whose source it is a part of.
    pub fn part_refs(&mut self, f: &mut dyn FnMut(ViewId, &mut BodyId)) {
        self.named_refs(&mut |view, id, _| f(view, id));
    }

    /// [`Self::part_refs`] with the names of what they are there for.
    pub fn named_refs(&mut self, f: Visit) {
        self.views.iter_mut().for_each(|v| in_view(v, f));
        self.annotations.iter_mut().for_each(|a| in_annotation(a, f));
        for t in &mut self.tables {
            let TableKind::Hole { view, origin_ref, more, .. } = &mut t.kind else { continue };
            origin_ref.iter_mut().for_each(|p| in_point(p, *view, f));
            for m in more {
                m.origin_ref.iter_mut().for_each(|p| in_point(p, m.view, f));
            }
        }
    }

    /// The views something on the sheet refers to a part of.
    pub fn views_with_parts(&mut self) -> Vec<ViewId> {
        let mut out = Vec::new();
        self.part_refs(&mut |v, _| {
            if !out.contains(&v) {
                out.push(v);
            }
        });
        out
    }

    /// The parts of view `of` have other ids now: those in `moves`, the others as they are.
    pub fn move_parts(&mut self, of: ViewId, moves: &HashMap<BodyId, BodyId>) {
        self.part_refs(&mut |v, id| {
            if v == of && let Some(now) = moves.get(id) {
                *id = now.clone();
            }
        });
    }

    /// The views that hold numbered ids (of an assembly; a Part Studio's body can look like one).
    pub fn numbered_views(&mut self) -> Vec<ViewId> {
        let mut out = Vec::new();
        self.part_refs(&mut |v, id| {
            if is_numbered(id) && !out.contains(&v) {
                out.push(v);
            }
        });
        out
    }

    /// The numbered ids of view `of` become their parts' own ids (`names`; a part that isn't there: lost).
    pub fn name_numbered(&mut self, of: ViewId, names: &HashMap<BodyId, BodyId>) {
        self.part_refs(&mut |v, id| {
            if v == of && is_numbered(id) {
                *id = names.get(id).cloned().unwrap_or_else(|| lost_part(id));
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::drawing::{AnnotationRef, BrokenOut, DatumTargetOpts, HoleView, StackedCallout, Table};
    use crate::reference::Role;

    /// The part ids in `v`, written as a file has them.
    fn written(v: &serde_json::Value, out: &mut Vec<u64>) {
        match v {
            serde_json::Value::Array(a) => a.iter().for_each(|v| written(v, out)),
            serde_json::Value::Object(o) => {
                if let (2, Some(_), Some(i)) = (o.len(), o.get("feature"), o.get("index").and_then(|i| i.as_u64())) {
                    out.push(i);
                }
                o.values().for_each(|v| written(v, out));
            }
            _ => {}
        }
    }

    #[test]
    fn every_part_id_of_a_sheet_is_reached() {
        let view = ViewId(1);
        let mut n = 0;
        let mut body = || {
            n += 1;
            numbered_id(n, &BodyId { feature: FeatureId(7), index: 0 })
        };
        let name = TopoName::Face { feature: FeatureId(7), role: Role::CapStart(None) };
        let mut at = || PointRef::Vertex { body: body(), name: name.clone() };
        let mut v = DrawingView { id: view, cut_anchor: Some((at(), [0.0; 2])), section_depth_ref: Some(at()), ..Default::default() };
        v.broken_out.push(BrokenOut { profile: Vec::new(), spline: false, depth: 0.0, depth_ref: Some(at()), offset: 0.0, exclude: Vec::new(), created_before: 0 });
        let refs = vec![AnnotationRef { slot: 0, point: at() }];
        let target = Some(Box::new(DatumTargetOpts { origin_ref: Some(at()), ..Default::default() }));
        let mut kind = AnnotationKind::balloon(view, [0.0; 2], "");
        let mut table = Table::new(1, serde_json::from_str(r#"{"Hole":{"view":1,"origin":[0.0,0.0]}}"#).unwrap(), [0.0; 2]);
        let TableKind::Hole { origin_ref, more, .. } = &mut table.kind else { unreachable!() };
        *origin_ref = Some(at());
        more.push(HoleView { view, origin: [0.0; 2], origin_ref: Some(at()), flip_x: false, flip_y: false, exclude: Vec::new(), x_dir: None });
        let two = PointRef::Intersection { body: body(), name: name.clone(), body2: body(), name2: name.clone() };
        v.broken_out[0].exclude.push(body());
        v.exclude_from_cut.push(body());
        v.hidden_parts.push(body());
        v.hidden_edges.push((body(), name.clone()));
        if let AnnotationKind::Balloon { callout, .. } = &mut kind {
            callout.part = Some(body());
            callout.stacked.push(StackedCallout { text: String::new(), body: Some(body()) });
        }
        let mut sheet = Sheet { views: vec![v], tables: vec![table], ..Default::default() };
        let more_refs = vec![AnnotationRef { slot: 1, point: two }];
        sheet.annotations = vec![Annotation { id: 1, kind: kind.clone(), refs, target, ..Default::default() }, Annotation { id: 2, kind: AnnotationKind::balloon(view, [0.0; 2], ""), refs: more_refs, ..Default::default() }];
        let ids = |s: &Sheet| {
            let mut out = Vec::new();
            written(&serde_json::to_value(s).unwrap(), &mut out);
            out
        };
        assert_eq!(ids(&sheet).len(), n, "{:?}", ids(&sheet));
        assert_eq!(sheet.numbered_views(), [view]);
        let to = BodyId { feature: FeatureId(OCCURRENCE), index: 0 };
        let names = (1..=n).map(|i| (numbered_id(i, &BodyId { feature: FeatureId(7), index: 0 }), to.clone())).collect();
        sheet.name_numbered(view, &names);
        assert!(ids(&sheet).iter().all(|i| *i == 0), "{:?}", ids(&sheet));
        assert!(sheet.numbered_views().is_empty());
    }

    /// Files hold these: they must never change.
    #[test]
    fn an_instances_part_id_is_the_same_in_every_version() {
        let body = BodyId { feature: FeatureId(0x1234_5678_9abc), index: 3 };
        let id = occurrence_id(&[InstanceId(1), InstanceId(2)], &body);
        assert_eq!((format!("{:x}", id.feature.0), id.index), ("aa8e6e6ae3bb2aec".to_string(), 3));
    }
}
