//! What a drawing refers to an assembly's parts by: the instance's own id ([`occurrence_id`]), in every place of a sheet
//! that holds one ([`Sheet::part_refs`]).

use super::{AddedSource, Annotation, AnnotationKind, DrawingView, PointRef, Sheet, TableKind, ViewId, ViewKind};
use crate::assembly::InstanceId;
use crate::reference::{BodyId, FeatureId};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::hash::{Hash, Hasher};

const OCCURRENCE: u64 = 1 << 63;

/// The id of part `body` of the instance at `path`: the same whatever comes before it in the list, in every
/// configuration and version of the assembly.
pub fn occurrence_id(path: &[InstanceId], body: &BodyId) -> BodyId {
    // (Written in files: a hash that stays the same in every version of the program.)
    let mut h = Fnv(0xcbf2_9ce4_8422_2325);
    path.hash(&mut h);
    (body.feature.0, body.index).hash(&mut h);
    BodyId { feature: FeatureId(OCCURRENCE | h.finish()), index: body.index & 0xFFFF }
}

/// The id a part had in drawings made before it was the instance's own: its place among the assembly's parts.
pub fn numbered_id(place: usize, body: &BodyId) -> BodyId {
    BodyId { feature: body.feature, index: ((place as u32 + 1) << 16) | (body.index & 0xFFFF) }
}

fn is_numbered(id: &BodyId) -> bool {
    id.feature.0 & OCCURRENCE == 0 && id.index >= 1 << 16 && id.index != u32::MAX
}

/// The id of no part: what a numbered id becomes when its part isn't there.
fn lost(id: &BodyId) -> BodyId {
    BodyId { feature: FeatureId(OCCURRENCE | id.feature.0), index: id.index }
}

struct Fnv(u64);

impl Hasher for Fnv {
    fn finish(&self) -> u64 {
        // (Mixed, so that ids that differ in one bit don't end close to each other.)
        let mut x = self.0;
        for m in [0xff51_afd7_ed55_8ccd_u64, 0xc4ce_b9fe_1a85_ec53] {
            x = (x ^ (x >> 33)).wrapping_mul(m);
        }
        x ^ (x >> 33)
    }
    fn write(&mut self, bytes: &[u8]) {
        for b in bytes {
            self.0 = (self.0 ^ u64::from(*b)).wrapping_mul(0x100_0000_01b3);
        }
    }
    fn write_u32(&mut self, n: u32) {
        self.write(&n.to_le_bytes());
    }
    fn write_u64(&mut self, n: u64) {
        self.write(&n.to_le_bytes());
    }
    fn write_usize(&mut self, n: usize) {
        self.write(&(n as u64).to_le_bytes());
    }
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

type Visit<'a> = &'a mut dyn FnMut(ViewId, &mut BodyId);

fn in_point(p: &mut PointRef, view: ViewId, f: Visit) {
    match p {
        PointRef::Vertex { body, .. } | PointRef::Center { body, .. } | PointRef::Midpoint { body, .. } | PointRef::Quadrant { body, .. } | PointRef::Thread { body, .. } => f(view, body),
        PointRef::Intersection { body, body2, .. } => {
            f(view, body);
            f(view, body2);
        }
    }
}

fn in_view(v: &mut DrawingView, f: Visit) {
    let id = v.id;
    if let ViewKind::Base { part: Some(b), .. } = &mut v.kind {
        f(id, b);
    }
    let points = v.cut_anchor.iter_mut().map(|(p, _)| p).chain(&mut v.section_depth_ref).chain(v.broken_out.iter_mut().flat_map(|b| &mut b.depth_ref));
    points.for_each(|p| in_point(p, id, f));
    let edges = v.hidden_edges.iter_mut().map(|(b, _)| b).chain(v.edge_styles.iter_mut().map(|s| &mut s.body));
    let parts = v.exclude_from_cut.iter_mut().chain(&mut v.hidden_parts).chain(v.broken_out.iter_mut().flat_map(|b| &mut b.exclude));
    edges.chain(parts).for_each(|b| f(id, b));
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
        callout.part.iter_mut().chain(callout.stacked.iter_mut().flat_map(|s| &mut s.body)).for_each(|b| f(view, b));
    }
}

impl Sheet {
    /// Every part id the sheet holds, with the view whose source it is a part of.
    pub fn part_refs(&mut self, f: &mut dyn FnMut(ViewId, &mut BodyId)) {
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
                *id = names.get(id).cloned().unwrap_or_else(|| lost(id));
            }
        });
    }
}
