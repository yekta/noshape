//! Drawing slice 3: grips of selected annotations (dimension jogs and
//! attachment points, centermark arms) and annotations dragged by the
//! pointer, from `crates/app/src/drawing_jog.rs` and `drawing_tools.rs`.

use super::geom::*;
use super::{Sel, SheetPick};
use noshape_model::drawing::sheet::{LinearFrame, linear_frame};
use noshape_model::drawing::{Annotation, AnnotationKind, ViewId, views};

/// Distance from `c` to segment `a`-`b`.
/// An arc length dimension placed (or dragged) at sheet point `at`: its
/// `mid` (view coordinates, the point on the circle toward `at`, so the
/// side of the arc the pointer is on is measured: across the arc's ends,
/// the conjugate; help drawing_-_arc_length_dimension) and its offset from
/// the arc (sheet mm).
pub fn arc_length_place(pl: &noshape_model::drawing::build::ViewPlacement, center: [f64; 2], radius: f64, at: [f64; 2]) -> ([f64; 2], f64) {
    let c = pl.to_sheet(center);
    let v = sub(at, c);
    let offset = (len(v) - pl.len_to_sheet(radius)).max(2.0);
    let mid_sheet = if len(v) > 1e-9 { [c[0] + v[0] / len(v) * pl.len_to_sheet(radius), c[1] + v[1] / len(v) * pl.len_to_sheet(radius)] } else { c };
    (pl.to_view(mid_sheet), offset)
}

pub fn seg_dist(c: [f64; 2], a: [f64; 2], b: [f64; 2]) -> f64 {
    len(sub(c, seg_nearest(c, a, b)))
}

/// The point of segment `a`-`b` nearest to `c`.
fn seg_nearest(c: [f64; 2], a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    let d = [b[0] - a[0], b[1] - a[1]];
    let l2 = d[0] * d[0] + d[1] * d[1];
    let t = if l2 > 1e-18 { (((c[0] - a[0]) * d[0] + (c[1] - a[1]) * d[1]) / l2).clamp(0.0, 1.0) } else { 0.0 };
    [a[0] + d[0] * t, a[1] + d[1] * t]
}

/// A centermark's center, arm ends (+x, +y, −x, −y) and arm lengths.
pub type CentermarkArms = ([f64; 2], [[f64; 2]; 4], [f64; 4]);

/// An automatic centermark's arm being dragged: its view and center key, its center (sheet), the arm's direction,
/// its default reach and its extension now (sheet mm).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AutoArm {
    pub view: ViewId,
    pub key: [i64; 2],
    pub center: [f64; 2],
    pub dir: [f64; 2],
    pub base: f64,
    pub ext: f64,
}

/// How near another value's old level a pulled ordinate value snaps level with it (live hm1225-drw-orddrag4: at 7.5 px,
/// not at 8.5; hm1226-drw-orddrag5: as many at half the zoom).
const ORDINATE_LEVEL_SNAP_PX: f64 = 8.0;

/// An ordinate group laid out on the sheet: measured axis `u`, leader direction `n`, the members `pts` and their value
/// texts' positions along `u`.
struct OrdinateTexts {
    u: [f64; 2],
    n: [f64; 2],
    pts: Vec<[f64; 2]>,
    at: Vec<f64>,
}

impl SheetPick<'_> {
    /// A linear dimension's geometry on the sheet (resolved positions).
    pub fn dimension_frame(&self, a: &Annotation) -> Option<LinearFrame> {
        let AnnotationKind::LinearDimension { view, a: pa, b: pb, offset, orientation, .. } = &a.kind else { return None };
        let pl = self.placement(*view)?;
        let p = &self.drawing.props;
        Some(linear_frame(pl.to_sheet(*pa), pl.to_sheet(*pb), *offset, *orientation, &a.jogs, p.lock_jog_45, p.dim_geometry_gap, p.dim_extension))
    }

    /// The resolved annotation `id` (model geometry followed).
    pub fn resolved_annotation(&self, id: u64) -> Option<Annotation> {
        self.built.and_then(|b| b.resolved.annotations.iter().find(|a| a.id == id).cloned()).or_else(|| self.current_sheet().annotations.iter().find(|a| a.id == id).cloned())
    }

    /// The extension line (0 / 1) of linear dimension `a` under the cursor.
    pub fn extension_line_at(&self, a: &Annotation) -> Option<usize> {
        let f = self.dimension_frame(a)?;
        let tol = self.tol_mm(6.0);
        (0..2).filter_map(|k| {
            let (src, u, l) = f.legs[k];
            // The leg, jogged or not: model point to the dimension line.
            let pts = match a.jogs[k] {
                Some(j) => {
                    let drop = if self.drawing.props.lock_jog_45 { j.shift.abs() } else { j.drop };
                    let j0 = [src[0] + u[0] * l * j.at, src[1] + u[1] * l * j.at];
                    let j1 = [j0[0] + u[0] * drop + f.dir[0] * j.shift, j0[1] + u[1] * drop + f.dir[1] * j.shift];
                    vec![src, j0, j1, [src[0] + u[0] * l + f.dir[0] * j.shift, src[1] + u[1] * l + f.dir[1] * j.shift]]
                }
                None => vec![src, [src[0] + u[0] * l, src[1] + u[1] * l]],
            };
            let d = pts.windows(2).map(|w| seg_dist(self.cursor, w[0], w[1])).fold(f64::INFINITY, f64::min);
            (d < tol).then_some((k, d))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(k, _)| k)
    }

    /// A jog snap point of the selected dimension under `start`: (dimension,
    /// extension line, the far point).
    pub fn jog_grip_at(&self, start: [f64; 2]) -> Option<(Annotation, usize, bool)> {
        let tol = self.tol_mm(5.0);
        self.selection.iter().find_map(|s| {
            let Sel::Annotation(id) = s else { return None };
            let a = self.resolved_annotation(*id)?;
            let f = self.dimension_frame(&a)?;
            // jog_points: (start, end) per jogged extension line, in order.
            let mut i = 0;
            for k in 0..2 {
                if a.jogs[k].is_none() {
                    continue;
                }
                for far in [false, true] {
                    let p = f.jog_points.get(i).copied()?;
                    i += 1;
                    if seg_dist(start, p, p) < tol {
                        return Some((a.clone(), k, far));
                    }
                }
            }
            None
        })
    }

    /// A centermark's arm ends (+x, +y, −x, −y) on the sheet, its center and
    /// arm directions.
    pub fn centermark_arms(&self, a: &Annotation) -> Option<CentermarkArms> {
        let AnnotationKind::Centermark { view, center, size, angle, arms } = &a.kind else { return None };
        let pl = self.placement(*view)?;
        let c = pl.to_sheet(*center);
        let rot = pl.rotation + angle;
        let (u, w) = ([rot.cos(), rot.sin()], [-rot.sin(), rot.cos()]);
        let dirs = [u, w, [-u[0], -u[1]], [-w[0], -w[1]]];
        let lens = [0, 1, 2, 3].map(|i| pl.len_to_sheet(size + arms[i]));
        Some((c, dirs, lens))
    }

    /// An arm-end grip of a centermark under `start`, while its grips show: it hovered or selected (live2
    /// drw-centermark follow-up: drags start from hover). (mark, arm).
    pub fn centermark_grip_at(&self, start: [f64; 2]) -> Option<(Annotation, usize)> {
        let tol = self.tol_mm(5.0);
        let hovered = self.hover.and_then(|h| self.sel_of_pick(h));
        self.selection.iter().chain(hovered.iter()).find_map(|s| {
            let Sel::Annotation(id) = s else { return None };
            let a = self.resolved_annotation(*id)?;
            let (c, dirs, lens) = self.centermark_arms(&a)?;
            (0..4).find(|k| seg_dist(start, [c[0] + dirs[*k][0] * lens[*k], c[1] + dirs[*k][1] * lens[*k]], [c[0] + dirs[*k][0] * lens[*k], c[1] + dirs[*k][1] * lens[*k]]) < tol).map(|k| (a.clone(), k))
        })
    }

    /// An automatic centermark's arm-end grip under `start`, while its grips show (it hovered or selected, or its
    /// view selected; live2 drw-centermark follow-up).
    pub fn auto_centermark_grip_at(&self, start: [f64; 2]) -> Option<AutoArm> {
        use noshape_model::drawing::build::{PickTarget, same_centre};
        use noshape_model::drawing::sheet::GripKind;
        let b = self.built?;
        let tol = self.tol_mm(5.0);
        let hovered = self.hover.and_then(|h| self.sel_of_pick(h));
        let shows = |view: ViewId, key: [i64; 2]| {
            self.selection.iter().chain(hovered.iter()).any(|s| matches!(s, Sel::AutoCentermark(v, k) if *v == view && *k == key) || *s == Sel::View(view))
        };
        let (pick, view, key) = b.picks.iter().enumerate().find_map(|(i, t)| match t {
            PickTarget::AutoCentermark { view, center } if shows(*view, *center) && b.geometry.grips.iter().any(|g| g.pick == i as u32 && g.kind == GripKind::Jog && len(sub(start, g.pos)) < tol) => Some((i as u32, *view, *center)),
            _ => None,
        })?;
        let grips: Vec<_> = b.geometry.grips.iter().filter(|g| g.pick == pick).collect();
        let center = grips.iter().find(|g| g.kind == GripKind::Origin)?.pos;
        let end = grips.iter().filter(|g| g.kind == GripKind::Jog).min_by(|a, c| len(sub(start, a.pos)).total_cmp(&len(sub(start, c.pos))))?.pos;
        let reach = len(sub(end, center));
        if reach < 1e-9 {
            return None;
        }
        let ext = self.current_sheet().view(view)?.centermark_extensions.iter().find(|(k, _)| same_centre(*k, key)).map_or(0.0, |(_, e)| e.max(0.0));
        Some(AutoArm { view, key, center, dir: [(end[0] - center[0]) / reach, (end[1] - center[1]) / reach], base: reach - ext, ext })
    }

    /// The automatic centermark centred at sheet point `c` (within 0.5 mm): its view and key, its default reach and
    /// its extension (sheet mm).
    pub fn auto_centermark_at(&self, c: [f64; 2]) -> Option<(ViewId, [i64; 2], f64, f64)> {
        use noshape_model::drawing::build::{PickTarget, same_centre};
        use noshape_model::drawing::sheet::GripKind;
        let b = self.built?;
        let (pick, view, key) = b.picks.iter().enumerate().find_map(|(i, t)| match t {
            PickTarget::AutoCentermark { view, center } if b.geometry.grips.iter().any(|g| g.pick == i as u32 && g.kind == GripKind::Origin && len(sub(g.pos, c)) < 0.5) => Some((i as u32, *view, *center)),
            _ => None,
        })?;
        let center = b.geometry.grips.iter().find(|g| g.pick == pick && g.kind == GripKind::Origin)?.pos;
        let reach = b.geometry.grips.iter().filter(|g| g.pick == pick && g.kind == GripKind::Jog).map(|g| len(sub(g.pos, center))).fold(0.0, f64::max);
        let ext = self.current_sheet().view(view)?.centermark_extensions.iter().find(|(k, _)| same_centre(*k, key)).map_or(0.0, |(_, e)| e.max(0.0));
        Some((view, key, reach - ext, ext))
    }

    /// The extension an automatic centermark's arm dragged to the cursor gets: the pointer's reach along it past the
    /// default; `None` short of the default (live: a red ⊘, nothing changes).
    pub fn dragged_auto_centermark(&self, arm: &AutoArm) -> Option<f64> {
        let along = (self.cursor[0] - arm.center[0]) * arm.dir[0] + (self.cursor[1] - arm.center[1]) * arm.dir[1];
        (along >= arm.base).then_some(along - arm.base)
    }

    /// Where arm `k` of the centermark `orig`, dragged near the cursor,
    /// crosses a drawn edge of its view: (sheet mm from the center, the
    /// point). Live A55: a red diamond snap shows there (not with Shift).
    pub fn centermark_edge_snap(&self, orig: &Annotation, k: usize) -> Option<(f64, [f64; 2])> {
        let (c, dirs, _) = self.centermark_arms(orig)?;
        let view = orig.kind.view()?;
        let (pl, g) = (self.placement(view)?, self.geoms.get(&view)?);
        let d = dirs[k];
        let along = dot(sub(self.cursor, c), d);
        let tol = self.tol_mm(8.0);
        let mut best: Option<(f64, [f64; 2])> = None;
        // Not the mark's own hole (live2 drw-centermark follow-up: a Single mark pulled to 2 px inside it stays there).
        let own = |e: &noshape_model::drawing::views::ViewEdge| {
            matches!(e.model.and_then(|m| g.model_edges.get(m as usize)).map(|me| &me.geom), Some(noshape_model::drawing::views::EdgeGeom::Circle { center, .. }) if len(sub(pl.to_sheet(*center), c)) < 1e-3)
        };
        for e in g.edges.iter().filter(|e| e.visible && !own(e)) {
            for w in e.points.windows(2) {
                let (p, q) = (pl.to_sheet(w[0]), pl.to_sheet(w[1]));
                let s = sub(q, p);
                let den = d[0] * s[1] - d[1] * s[0];
                if den.abs() < 1e-12 {
                    continue;
                }
                let r = sub(p, c);
                let (t, u) = ((r[0] * s[1] - r[1] * s[0]) / den, (r[0] * d[1] - r[1] * d[0]) / den);
                if t > 0.5 && (0.0..=1.0).contains(&u) && (t - along).abs() < tol && best.is_none_or(|(b, _)| (t - along).abs() < (b - along).abs()) {
                    best = Some((t, [c[0] + d[0] * t, c[1] + d[1] * t]));
                }
            }
        }
        best
    }

    /// The centermark `orig` with arm `k`'s end dragged to the cursor: all
    /// four arms change by the same amount (the end snapping onto a drawn
    /// edge it crosses), only that arm with Shift (no snap).
    pub fn dragged_centermark(&self, orig: &Annotation, k: usize, shift: bool) -> Annotation {
        let mut a = orig.clone();
        let Some((c, dirs, lens)) = self.centermark_arms(orig) else { return a };
        let snap = if shift { None } else { self.centermark_edge_snap(orig, k) };
        let AnnotationKind::Centermark { view, size, arms, .. } = &mut a.kind else { return a };
        let Some(pl) = self.placement(*view) else { return a };
        let along = snap.map(|s| s.0).unwrap_or_else(|| (self.cursor[0] - c[0]) * dirs[k][0] + (self.cursor[1] - c[1]) * dirs[k][1]);
        // Sheet mm -> view units.
        let per = pl.len_to_sheet(1.0).max(1e-12);
        let delta = (along.max(0.5) - lens[k]) / per;
        let min = -*size * 0.9;
        if shift {
            arms[k] = (arms[k] + delta).max(min);
        } else {
            for x in arms.iter_mut() {
                *x = (*x + delta).max(min);
            }
        }
        a
    }

    /// A centerline's two tips on the sheet.
    pub fn centerline_ends(&self, a: &Annotation) -> Option<[[f64; 2]; 2]> {
        let AnnotationKind::Centerline { view, a: pa, b: pb, tips } = &a.kind else { return None };
        let pl = self.placement(*view)?;
        Some(noshape_model::drawing::sheet::centerline_tips(pl.to_sheet(*pa), pl.to_sheet(*pb), !self.drawing.is_ansi(), tips.map(|t| pl.len_to_sheet(t))))
    }

    /// A tip grip of a selected centerline under `start`: (centerline, end 0 / 1). Not where the picked point's own dot
    /// is nearer.
    pub fn centerline_grip_at(&self, start: [f64; 2]) -> Option<(Annotation, usize)> {
        let tol = self.tol_mm(5.0);
        self.selection.iter().find_map(|s| {
            let Sel::Annotation(id) = s else { return None };
            let a = self.resolved_annotation(*id)?;
            let dot = self.attach_points(&a).into_iter().map(|(_, p)| len(sub(start, p))).fold(f64::MAX, f64::min);
            let k = self.centerline_ends(&a)?.iter().position(|p| len(sub(start, *p)) < tol.min(dot))?;
            Some((a, k))
        })
    }

    /// The middle snap of a selected centerline on no model points under
    /// `start` (dragging it moves the centerline; help A51).
    pub fn centerline_middle_at(&self, start: [f64; 2]) -> Option<Annotation> {
        let tol = self.tol_mm(5.0);
        self.selection.iter().find_map(|s| {
            let Sel::Annotation(id) = s else { return None };
            let a = self.resolved_annotation(*id)?;
            let [p, q] = self.centerline_ends(&a)?;
            (a.refs.is_empty() && len(sub(start, [(p[0] + q[0]) / 2.0, (p[1] + q[1]) / 2.0])) < tol).then_some(a)
        })
    }

    /// The centerline `orig` with tip `k` dragged to the cursor along its line: only how far it runs past its picked
    /// point changes, inside it too (live 12-15 grip-drags), at least 1 mm of it left on the sheet.
    pub fn dragged_centerline(&self, orig: &Annotation, k: usize) -> Annotation {
        let mut a = orig.clone();
        let Some(ends) = self.centerline_ends(orig) else { return a };
        let AnnotationKind::Centerline { view, a: pa, b: pb, tips } = &mut a.kind else { return a };
        let Some(pl) = self.placement(*view) else { return a };
        let (p, q) = (pl.to_sheet(*pa), pl.to_sheet(*pb));
        let out = if k == 0 { norm(sub(p, q)) } else { norm(sub(q, p)) };
        let to = dot(sub(self.cursor, ends[1 - k]), out).max(1.0);
        tips[k] += (to - dot(sub(ends[k], ends[1 - k]), out)) / pl.len_to_sheet(1.0).max(1e-12);
        a
    }

    /// An attachment point (light-blue grip) of a selected linear dimension
    /// under `start`: (dimension, end 0 / 1).
    pub fn attach_grip_at(&self, start: [f64; 2]) -> Option<(Annotation, usize)> {
        let tol = self.tol_mm(5.0);
        self.selection.iter().find_map(|s| {
            let Sel::Annotation(id) = s else { return None };
            let a = self.resolved_annotation(*id)?;
            self.attach_points(&a).into_iter().find(|(_, p)| len(sub(start, *p)) < tol).map(|(k, _)| (a.clone(), k))
        })
    }

    /// A selected dimension's blue grips on its referenced geometry (sheet
    /// mm) and the reference slot each re-attaches: a linear dimension's two
    /// ends; a radial's point on its circle; a 3 point angular's vertex and
    /// leg points; an ordinate's base and measured points (live behaviours
    /// D26).
    pub fn attach_points(&self, a: &Annotation) -> Vec<(usize, [f64; 2])> {
        // A datum's triangle (not one on another annotation).
        if let AnnotationKind::Datum { anchor, on: None, at, .. } = &a.kind {
            let p = at.and_then(|(v, p)| self.placement(v).map(|pl| pl.to_sheet(p))).unwrap_or(*anchor);
            return vec![(0, p)];
        }
        if let Some(f) = self.dimension_frame(a) {
            return vec![(0, f.legs[0].0), (1, f.legs[1].0)];
        }
        let Some(pl) = a.kind.view().and_then(|v| self.placement(v)) else { return Vec::new() };
        match &a.kind {
            AnnotationKind::Centermark { center, .. } => vec![(0, pl.to_sheet(*center))],
            AnnotationKind::Centerline { a: pa, b: pb, .. } => vec![(0, pl.to_sheet(*pa)), (1, pl.to_sheet(*pb))],
            AnnotationKind::RadialDimension { center, radius, angle, .. } => {
                let (c, r) = (pl.to_sheet(*center), pl.len_to_sheet(*radius));
                vec![(0, [c[0] + r * angle.cos(), c[1] + r * angle.sin()])]
            }
            AnnotationKind::AngularDimension { vertex, a: pa, b: pb, three_point: true, .. } => vec![(0, pl.to_sheet(*vertex)), (1, pl.to_sheet(*pa)), (2, pl.to_sheet(*pb))],
            AnnotationKind::OrdinateDimension { origin, point, .. } => vec![(0, pl.to_sheet(*origin)), (1, pl.to_sheet(*point))],
            AnnotationKind::OrdinateGroup { origin, points, .. } => std::iter::once((0, pl.to_sheet(*origin))).chain(points.iter().enumerate().map(|(i, p)| (i + 1, pl.to_sheet(*p)))).collect(),
            _ => Vec::new(),
        }
    }

    /// The nearest point on a visible view edge within reach of sheet point
    /// `s` (by geometry, not the hover).
    fn edge_point_near(&self, s: [f64; 2]) -> Option<super::PickedPoint> {
        let tol = self.tol_mm(5.0);
        let mut best: Option<(f64, super::PickedPoint)> = None;
        for (view, g) in self.geoms.iter() {
            let Some(pl) = self.placement(*view) else { continue };
            for e in g.edges.iter().filter(|e| e.visible) {
                for w in e.points.windows(2) {
                    let (a, b) = (pl.to_sheet(w[0]), pl.to_sheet(w[1]));
                    let d = sub(b, a);
                    let l2 = d[0] * d[0] + d[1] * d[1];
                    let t = if l2 > 0.0 { (((s[0] - a[0]) * d[0] + (s[1] - a[1]) * d[1]) / l2).clamp(0.0, 1.0) } else { 0.0 };
                    let q = [a[0] + d[0] * t, a[1] + d[1] * t];
                    let dist = len(sub(s, q));
                    if dist < tol && best.as_ref().is_none_or(|(bd, _)| dist < *bd) {
                        best = Some((dist, super::PickedPoint { view: *view, p: pl.to_view(q), r: None }));
                    }
                }
            }
        }
        best.map(|(_, p)| p)
    }

    /// Where a weld's arrow or a finish symbol placed on an edge touches it: the view and the point (view coordinates).
    fn symbol_tip(a: &Annotation) -> Option<(ViewId, [f64; 2])> {
        match &a.kind {
            AnnotationKind::Weld { view: Some(v), target, .. } => Some((*v, *target)),
            AnnotationKind::SurfaceFinish { on: Some((v, p, ..)), leaders, ext: None, .. } if leaders.is_empty() => Some((*v, *p)),
            _ => None,
        }
    }

    /// The visible edges of `view` through its point `p`, with every visible piece of the same model edges.
    fn edges_through(&self, view: ViewId, p: [f64; 2]) -> Vec<usize> {
        let (Some(g), Some(pl)) = (self.geoms.get(&view), self.placement(view)) else { return Vec::new() };
        let s = pl.to_sheet(p);
        let touches = |e: &views::ViewEdge| e.visible && e.points.windows(2).any(|w| seg_dist(s, pl.to_sheet(w[0]), pl.to_sheet(w[1])) < 0.05);
        let on: Vec<usize> = (0..g.edges.len()).filter(|i| touches(&g.edges[*i])).collect();
        let same = |i: usize| g.edges[i].model.is_some() && on.iter().any(|j| g.edges[*j].model == g.edges[i].model);
        (0..g.edges.len()).filter(|i| on.contains(i) || (g.edges[*i].visible && same(*i))).collect()
    }

    /// The view and its edges a weld, an attached finish symbol or a datum stands on.
    pub fn symbol_edges(&self, a: &Annotation) -> Option<(ViewId, Vec<usize>)> {
        let datum = if let AnnotationKind::Datum { at, .. } = &a.kind { *at } else { None };
        let (view, p) = datum.or_else(|| Self::symbol_tip(a))?;
        Some((view, self.edges_through(view, p)))
    }

    /// The weld or attached finish symbol whose tip is under `start`, and the view's edge it stands on.
    pub fn symbol_tip_at(&self, start: [f64; 2]) -> Option<(Annotation, ViewId, u32)> {
        let tol = self.tol_mm(super::GRIPSIZE_PX);
        self.current_sheet().annotations.iter().find_map(|a| {
            let (view, p) = Self::symbol_tip(a)?;
            if len(sub(start, self.placement(view)?.to_sheet(p))) >= tol {
                return None;
            }
            Some((a.clone(), view, *self.edges_through(view, p).first()? as u32))
        })
    }

    /// `orig` with its tip slid along its edge to the point nearest the cursor; the text stays (live
    /// hm1227-drw-symdrag2, -symdrag3).
    pub fn slid_symbol(&self, orig: &Annotation) -> Annotation {
        let mut a = orig.clone();
        let Some((view, p)) = Self::symbol_tip(orig) else { return a };
        let (Some(g), Some(pl)) = (self.geoms.get(&view), self.placement(view)) else { return a };
        let c = pl.to_view(self.cursor);
        let pieces = self.edges_through(view, p).into_iter().flat_map(|i| g.edges[i].points.windows(2).map(move |w| (i, w[0], w[1])));
        let nearest = pieces.map(|(i, a, b)| (i, a, b, seg_nearest(c, a, b))).min_by(|x, y| len(sub(c, x.3)).total_cmp(&len(sub(c, y.3))));
        let Some((edge, s0, s1, foot)) = nearest else { return a };
        match &mut a.kind {
            AnnotationKind::Weld { target, .. } => *target = foot,
            AnnotationKind::SurfaceFinish { on: Some((_, at, dir, flipped)), .. } => {
                let circle = g.edges[edge].model.and_then(|m| g.model_edges.get(m as usize)).and_then(|m| match m.geom {
                    views::EdgeGeom::Circle { center, radius, face_on: true, .. } => Some((center, radius)),
                    _ => None,
                });
                if let Some((center, radius)) = circle {
                    // It keeps to its side of the circle, out or in.
                    let was = super::commit::foot_on_circle(center, radius, *at).2 != *flipped;
                    let (q, d, inside) = super::commit::foot_on_circle(center, radius, foot);
                    (*at, *dir, *flipped) = (q, d, inside != was);
                } else {
                    let d = sub(s1, s0);
                    (*at, *dir) = (foot, if dot(d, *dir) < 0.0 { [-d[0], -d[1]] } else { d });
                }
            }
            _ => {}
        }
        a
    }

    /// The direction of `leader` when it stands square on a straight edge of `view` at `foot` (view coordinates).
    fn square_to_its_edge(&self, view: ViewId, foot: [f64; 2], leader: [f64; 2]) -> Option<[f64; 2]> {
        let pl = self.placement(view)?;
        let (s, n) = (pl.to_sheet(foot), norm(leader));
        let g = self.geoms.get(&view)?;
        g.edges.iter().filter(|e| e.visible && e.points.len() == 2).any(|e| {
            let (a, b) = (pl.to_sheet(e.points[0]), pl.to_sheet(e.points[1]));
            len(sub(b, a)) > 0.0 && dot(norm(sub(b, a)), n).abs() < 1e-3 && seg_dist(s, a, b) < 0.05
        }).then_some(n)
    }

    /// The dimension `orig` with end `k` re-attached to the snap point under
    /// the cursor (same view), keeping the other end (help: "dragging any of
    /// its grip points to another edge, point or center re-attaches that end").
    pub fn reattached(&self, orig: &Annotation, k: usize) -> Annotation {
        let mut a = orig.clone();
        // A centermark's center onto a circle: that circle's mark (help
        // D40: a dangling one is fixed by its red grip).
        if let AnnotationKind::Centermark { view, center, size, .. } = &mut a.kind {
            if let Some(super::Pick::Circle { view: v, center: c, radius: r, r: rf }) = self.circle_pick(self.cursor)
                && v == *view
            {
                (*center, *size) = (c, r * 1.25);
                a.refs.retain(|x| x.slot != 0);
                if let Some(point) = rf {
                    a.refs.push(noshape_model::drawing::AnnotationRef { slot: 0, point });
                }
            }
            return a;
        }
        // A radial onto another circle: its center and radius.
        if let AnnotationKind::RadialDimension { view, center, radius, .. } = &mut a.kind {
            if let Some(super::Pick::Circle { view: v, center: c, radius: r, r: rf }) = self.circle_pick(self.cursor)
                && v == *view
            {
                (*center, *radius) = (c, r);
                a.refs.retain(|x| x.slot != 0);
                if let Some(point) = rf {
                    a.refs.push(noshape_model::drawing::AnnotationRef { slot: 0, point });
                }
            }
            return a;
        }
        // Midpoints and quadrants too (help D22: available when editing a
        // placed dimension). A datum's triangle also lands anywhere on a view
        // edge (qa DWG-DATUM-PASTE-RED: during the drag the hover is the
        // view, not the edge).
        let datum = matches!(a.kind, AnnotationKind::Datum { on: None, .. });
        let Some(sp) = self.snap_at_with(self.cursor, true).or_else(|| if datum { self.edge_point_near(self.cursor) } else { None }) else { return a };
        // A datum's triangle dropped on view geometry: attached there, the
        // box staying put (qa DWG-DATUM-PASTE-RED: a pasted one is red until then).
        if let AnnotationKind::Datum { anchor, on: None, at, .. } = &mut a.kind {
            if let Some(pl) = self.placement(sp.view) {
                (*anchor, *at) = (pl.to_sheet(sp.p), Some((sp.view, sp.p)));
                a.refs.retain(|r| r.slot != 0);
                if let Some(point) = sp.r {
                    a.refs.push(noshape_model::drawing::AnnotationRef { slot: 0, point });
                }
                a.loose = false;
            }
            return a;
        }
        if a.kind.view() != Some(sp.view) {
            return a;
        }
        let target = match &mut a.kind {
            AnnotationKind::LinearDimension { a: pa, b: pb, .. } | AnnotationKind::Centerline { a: pa, b: pb, .. } => Some(if k == 0 { pa } else { pb }),
            AnnotationKind::AngularDimension { vertex, a: pa, b: pb, three_point: true, .. } => Some(match k {
                0 => vertex,
                1 => pa,
                _ => pb,
            }),
            AnnotationKind::OrdinateDimension { origin, point, .. } => Some(if k == 0 { origin } else { point }),
            AnnotationKind::OrdinateGroup { origin, points, .. } => if k == 0 { Some(origin) } else { points.get_mut(k - 1) },
            _ => None,
        };
        if let Some(t) = target {
            *t = sp.p;
            a.refs.retain(|r| r.slot != k as u8);
            if let Some(point) = sp.r {
                a.refs.push(noshape_model::drawing::AnnotationRef { slot: k as u8, point });
            }
        }
        a
    }

    /// The dimension `orig` with jog `k`'s snap point (`far`: the end of
    /// the diagonal, else its start) dragged to the cursor.
    pub fn dragged_jog(&self, orig: &Annotation, k: usize, far: bool) -> Annotation {
        let mut a = orig.clone();
        let (Some(f), Some(mut j)) = (self.dimension_frame(orig), orig.jogs[k]) else { return a };
        let (src, u, l) = f.legs[k];
        let c = self.cursor;
        let rel = [c[0] - src[0], c[1] - src[1]];
        let along_u = rel[0] * u[0] + rel[1] * u[1];
        if far {
            // The diagonal's end: sideways = shift, further along = drop.
            let j0 = l * j.at;
            j.shift = rel[0] * f.dir[0] + rel[1] * f.dir[1];
            j.drop = (along_u - j0).max(0.0);
        } else if l > 1e-9 {
            j.at = (along_u / l).clamp(0.02, 0.98);
        }
        a.jogs[k] = Some(j);
        a
    }

    /// Ordinate group `a` laid out on the sheet.
    fn ordinate_texts(&self, a: &Annotation) -> Option<OrdinateTexts> {
        let AnnotationKind::OrdinateGroup { view, origin, points, horizontal, shifts, .. } = &a.kind else { return None };
        let pl = self.placement(*view)?;
        let rot = noshape_model::drawing::views::view_rotation(self.current_sheet(), *view);
        let u = noshape_model::drawing::views::rotate2(if *horizontal { [1.0, 0.0] } else { [0.0, 1.0] }, rot);
        let n = noshape_model::drawing::views::rotate2(if *horizontal { [0.0, 1.0] } else { [1.0, 0.0] }, rot);
        let pts: Vec<[f64; 2]> = points.iter().map(|p| pl.to_sheet(*p)).collect();
        let along: Vec<f64> = pts.iter().map(|p| dot(*p, u)).collect();
        let at = noshape_model::drawing::sheet::ordinate_text_layout(&along, dot(pl.to_sheet(*origin), u), shifts, self.drawing.props.dim_text_height);
        Some(OrdinateTexts { u, n, pts, at })
    }

    /// The ordinate group member of `a` whose value is at sheet point `s` (near the group's level), with the measured
    /// axis on the sheet.
    fn ordinate_member_at(&self, a: &Annotation, s: [f64; 2]) -> Option<(usize, [f64; 2])> {
        let OrdinateTexts { u, n, at, .. } = self.ordinate_texts(a)?;
        let dh = self.drawing.props.dim_text_height;
        if (dot(s, n) - dot(a.position, n)).abs() > 3.0 * dh {
            return None;
        }
        at.iter()
            .enumerate()
            .map(|(i, t)| (i, (t - dot(s, u)).abs()))
            .filter(|(_, d)| *d < dh)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _)| (i, u))
    }

    /// The middle of value `i` of the ordinate group `a` on the sheet; `None`: it isn't drawn.
    fn ordinate_value_middle(&self, a: &Annotation, i: usize) -> Option<[f64; 2]> {
        let OrdinateTexts { u, n, pts, at } = self.ordinate_texts(a)?;
        let picks = self.picks_of(Sel::Annotation(a.id));
        let g = &self.built?.geometry;
        let (value, text) = g
            .ordinate_values
            .iter()
            .filter_map(|v| Some((v, g.texts.get(v.texts.start)?)))
            .filter(|(v, t)| picks.contains(&t.pick) && len(sub(v.feature, pts[i])) < 1e-6)
            .min_by(|(v, _), (w, _)| (dot(v.leader, u) - at[i]).abs().total_cmp(&(dot(w.leader, u) - at[i]).abs()))?;
        // (The sheet drawn may already show the pull: how far the value is from its leader's end stays the same.)
        let (from, level) = (sub(noshape_model::drawing::font::text_middle(text), value.leader), dot(a.position, n));
        Some([u[0] * at[i] + n[0] * level + from[0], u[1] * at[i] + n[1] * level + from[1]])
    }

    /// Where the middle of value `i` of the ordinate group `a` goes with the pointer at `c`: level with another value's
    /// middle as it was before the pull when that's close, else to the pointer (live hm1225-drw-orddrag4).
    fn level_with_the_values(&self, a: &Annotation, i: usize, c: [f64; 2]) -> [f64; 2] {
        let Some(OrdinateTexts { n, pts, .. }) = self.ordinate_texts(a) else { return c };
        (0..pts.len())
            .filter(|&k| k != i)
            .filter_map(|k| Some(dot(self.ordinate_value_middle(a, k)?, n) - dot(c, n)))
            .filter(|off| off.abs() <= self.tol_mm(ORDINATE_LEVEL_SNAP_PX))
            .min_by(|p, q| p.abs().total_cmp(&q.abs()))
            .map_or(c, |off| [c[0] + n[0] * off, c[1] + n[1] * off])
    }

    /// The middle of the value of the ordinate group `a` pressed at `s`.
    pub fn ordinate_pressed_middle(&self, a: &Annotation, s: [f64; 2]) -> Option<[f64; 2]> {
        self.ordinate_value_middle(a, self.ordinate_member_at(a, s)?.0)
    }

    /// A jogged ordinate value of `a` whose knee (round grip) is at sheet point `s`: its index, the extension line's
    /// direction on the sheet and the side the values sit on (live request 1662).
    fn ordinate_knee_at(&self, a: &Annotation, s: [f64; 2]) -> Option<(usize, [f64; 2], f64)> {
        let AnnotationKind::OrdinateGroup { knees, .. } = &a.kind else { return None };
        let OrdinateTexts { u, n, pts, at } = self.ordinate_texts(a)?;
        if pts.is_empty() {
            return None;
        }
        let level = dot(a.position, n);
        let mean = pts.iter().map(|p| dot(*p, n)).sum::<f64>() / pts.len() as f64;
        let sg = if level >= mean { 1.0 } else { -1.0 };
        (0..pts.len())
            .filter(|&i| (at[i] - dot(pts[i], u)).abs() >= 1e-6)
            .map(|i| {
                let l0 = dot(pts[i], n) + sg;
                let k = level - sg * knees.get(i).copied().filter(|k| *k > 0.0).unwrap_or(noshape_model::drawing::sheet::ORDINATE_KNEE);
                let k = if (k - l0) * sg < 0.0 { l0 } else { k };
                let along = dot(pts[i], u);
                let p = [u[0] * along + n[0] * k, u[1] * along + n[1] * k];
                (i, (p[0] - s[0]).hypot(p[1] - s[1]))
            })
            .filter(|(_, d)| *d < 1.5)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _)| (i, n, sg))
    }

    /// Where the leader's end lies, from the circle's centre `cs` (radius `r` on the sheet), once the radial dimension
    /// `orig`'s value is pulled by `d`: the value's middle moves with the pointer, round the circle and into it (live2
    /// hm1225-drw-raddrag2). `None`: its value isn't drawn.
    fn radial_drop(&self, orig: &Annotation, cs: [f64; 2], r: f64, d: [f64; 2]) -> Option<[f64; 2]> {
        let AnnotationKind::RadialDimension { diameter, angle, knee, .. } = orig.kind else { return None };
        let picks = self.picks_of(Sel::Annotation(orig.id));
        let text = self.built?.geometry.texts.iter().find(|t| picks.contains(&t.pick))?;
        let half = noshape_model::drawing::font::text_width(&text.text, text.height) / 2.0;
        let (props, ansi) = (&self.drawing.props, self.drawing.is_ansi());
        // From the leader's end to the value's middle: along the shoulder, or on along the leader.
        let shoulder = ansi && props.dim_text_horizontal;
        let on = match (shoulder, ansi) {
            (true, _) => props.dim_arrow + 0.5 * props.dim_text_height + half,
            (false, true) => 0.3 * props.dim_text_height + half,
            (false, false) => half + 0.5,
        };
        let side = |x: f64| if x < 0.0 { -1.0 } else { 1.0 };
        let inside = ansi && knee.is_some_and(|k| k < 0.0);
        let from = if inside {
            let p = sub(orig.position, cs);
            if diameter { [0.0, 0.0] } else if len(p) < r { p } else { [r / 2.0, 0.0] }
        } else {
            let k = r + knee.unwrap_or(12.0).max(props.dim_arrow + 1.0);
            let (u, k) = ([angle.cos(), angle.sin()], if shoulder { k } else { k + on });
            [u[0] * k + if shoulder { side(u[0]) * on } else { 0.0 }, u[1] * k]
        };
        let to = [from[0] + d[0], from[1] + d[1]];
        if ansi && len(to) < r {
            return Some(to);
        }
        let v = if shoulder { [side(to[0]) * (to[0].abs() - on).max(1e-6), to[1]] } else { let l = len(to).max(1e-9); [to[0] * (l - on) / l, to[1] * (l - on) / l] };
        // Never inside the circle: the value is outside.
        let l = len(v).max(1e-9);
        Some(if l < r { [v[0] * r / l, v[1] * r / l] } else { v })
    }

    /// The annotation `orig` (resolved) dragged from `start` to the cursor.
    pub fn dragged_annotation(&self, orig: &Annotation, start: [f64; 2]) -> Annotation {
        let c = self.cursor;
        let d = sub(c, start);
        let mut a = orig.clone();
        let pl = a.kind.view().and_then(|v| self.placement(v));
        match &mut a.kind {
            AnnotationKind::LinearDimension { a: pa, b: pb, offset, orientation, .. } => {
                if let Some(pl) = pl {
                    let (p, q) = (pl.to_sheet(*pa), pl.to_sheet(*pb));
                    *offset = dim_offset(p, q, *orientation, c);
                    // The value follows the pointer along the line (D24; live
                    // asbdt-1a…c); back near the middle it is centred again.
                    let dir = match orientation {
                        noshape_model::drawing::DimOrientation::Horizontal => [1.0, 0.0],
                        noshape_model::drawing::DimOrientation::Vertical => [0.0, 1.0],
                        noshape_model::drawing::DimOrientation::Aligned => norm(sub(q, p)),
                    };
                    let s = orig.text_along.unwrap_or(0.0) + dot(d, dir);
                    a.text_along = (s.abs() > 1.0).then_some(s);
                }
            }
            AnnotationKind::RadialDimension { view, center, radius, angle, knee, .. } => {
                if let Some(pl) = pl {
                    let cs = pl.to_sheet(*center);
                    let k = self.radial_drop(orig, cs, pl.len_to_sheet(*radius), d).map_or(c, |v| [cs[0] + v[0], cs[1] + v[1]]);
                    let v = sub(k, cs);
                    *angle = v[1].atan2(v[0]);
                    *knee = self.radial_knee(*view, *center, *radius, k);
                    // (Inside the circle the value stands where it is let go.)
                    if knee.is_some_and(|n| n < 0.0) {
                        a.position = k;
                    }
                }
            }
            AnnotationKind::AngularDimension { vertex, radius, a: pa, b: pb, three_point, .. } => {
                if let Some(pl) = &pl {
                    *radius = len(sub(c, pl.to_sheet(*vertex))).max(3.0);
                    // 3 point angular: across a leg, the arc measures 360° minus the angle.
                    if *three_point && !in_sweep(pl.to_sheet(*vertex), pl.to_sheet(*pa), pl.to_sheet(*pb), c) {
                        std::mem::swap(pa, pb);
                        for r in &mut a.refs {
                            r.slot = match r.slot {
                                1 => 2,
                                2 => 1,
                                s => s,
                            };
                        }
                    }
                }
            }
            AnnotationKind::MaxMinDimension { a: pa, b: pb, offset, orientation, .. } => {
                if let Some(pl) = pl {
                    *offset = dim_offset(pl.to_sheet(*pa), pl.to_sheet(*pb), *orientation, c);
                }
            }
            AnnotationKind::ArcLengthDimension { center, radius, mid, offset, .. } => {
                if let Some(pl) = pl {
                    (*mid, *offset) = arc_length_place(&pl, *center, *radius, c);
                }
            }
            AnnotationKind::ForeshortenedRadial { jog, .. } => {
                // Dragging moves the false center.
                if let Some(pl) = pl {
                    *jog = pl.to_view(add2(pl.to_sheet(*jog), d));
                }
            }
            AnnotationKind::SurfaceFinish { anchor, .. } | AnnotationKind::RevisionCallout { anchor, .. } => {
                *anchor = [anchor[0] + d[0], anchor[1] + d[1]];
            }
            AnnotationKind::Gdt { anchor, extra, .. } => {
                *anchor = [anchor[0] + d[0], anchor[1] + d[1]];
                // Under a dimension's value it stays bound to it, sliding
                // along its line (the drag across ignored; live request
                // 1624); on an extension line it moves freely.
                let seg = extra.on.as_ref().filter(|o| o.centered || o.beside).and_then(|o| self.attach_segment(&o.at));
                if let Some(o) = &mut extra.on {
                    match seg {
                        Some((w0, w1)) => {
                            let u = norm(sub(w1, w0));
                            let s0 = if o.beside { o.offset[0] } else { dot(o.offset, u) };
                            *o = noshape_model::drawing::GdtOn { offset: [s0 + dot(d, u), 0.0], centered: false, beside: true, ..*o };
                        }
                        None => o.offset = [o.offset[0] + d[0], o.offset[1] + d[1]],
                    }
                }
            }
            // An edge to edge centerline (no model points) moves by its
            // middle snap (help A51).
            AnnotationKind::Centerline { a: pa, b: pb, .. } if orig.refs.is_empty() => {
                if let Some(pl) = pl {
                    *pa = pl.to_view(add2(pl.to_sheet(*pa), d));
                    *pb = pl.to_view(add2(pl.to_sheet(*pb), d));
                }
            }
            // A jogged value's knee grip slides along its extension line
            // only: the bend height, the value staying put (live request
            // 1662).
            AnnotationKind::OrdinateGroup { points, knees, .. } if self.ordinate_knee_at(orig, start).is_some() => {
                let (i, n, sg) = self.ordinate_knee_at(orig, start).expect("checked");
                knees.resize(points.len(), 0.0);
                let cur = if knees[i] > 0.0 { knees[i] } else { noshape_model::drawing::sheet::ORDINATE_KNEE };
                knees[i] = (cur - sg * dot(d, n)).max(3.5);
            }
            // A value under the pointer moves sideways alone, its extension line jogging over to it (live request
            // 1603), and takes the whole chain along outwards or inwards (live hm1225-drw-orddrag s30).
            AnnotationKind::OrdinateGroup { points, shifts, .. } if self.ordinate_member_at(orig, start).is_some() => {
                let (i, u) = self.ordinate_member_at(orig, start).expect("checked");
                shifts.resize(points.len(), 0.0);
                // Its middle goes to the pointer, wherever on it the press was (live hm1225-drw-orddrag3).
                let to = self.ordinate_value_middle(orig, i).map_or(d, |m| sub(self.level_with_the_values(orig, i, c), m));
                let along = dot(to, u);
                shifts[i] += along;
                a.position = [orig.position[0] + to[0] - u[0] * along, orig.position[1] + to[1] - u[1] * along];
            }
            AnnotationKind::Datum { anchor, on: None, at: Some((view, foot)), .. } => {
                a.position = match self.square_to_its_edge(*view, *foot, sub(orig.position, *anchor)) {
                    // On a straight edge the letter only slides along its leader, over the edge to the other side too
                    // (live hm1225-drw-datumdrag).
                    Some(n) => {
                        let out = dot(sub(orig.position, *anchor), n) + dot(d, n);
                        let out = if out.abs() < DATUM_LEADER_MIN { DATUM_LEADER_MIN.copysign(out) } else { out };
                        [anchor[0] + n[0] * out, anchor[1] + n[1] * out]
                    }
                    None => [orig.position[0] + d[0], orig.position[1] + d[1]],
                };
            }
            _ => a.position = [orig.position[0] + d[0], orig.position[1] + d[1]],
        }
        // An angular dimension's label goes where it is dragged (the arc
        // follows round to it; live D11).
        if let Some(pl) = a.kind.view().and_then(|v| self.placement(v))
            && let Some((v, pa, pb)) = a.kind.angular_legs()
        {
            let (v, pa, pb) = (pl.to_sheet(v), pl.to_sheet(pa), pl.to_sheet(pb));
            let ang = |p: [f64; 2]| (p[1] - v[1]).atan2(p[0] - v[0]);
            let a0 = ang(pa);
            let a1 = a0 + (ang(pb) - a0).rem_euclid(std::f64::consts::TAU);
            let rel = (ang(c) - (a0 + a1) / 2.0 + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI;
            if let AnnotationKind::AngularDimension { text_angle, .. } = &mut a.kind {
                *text_angle = (rel.abs() > 1e-9).then_some(rel);
            }
        }
        // Keep the stored (unresolved) inputs of the committed annotation;
        // only the placement changes.
        if let Some(committed) = self.drawing.sheets.get(self.sheet).and_then(|s| s.annotations.iter().find(|x| x.id == a.id)) {
            let mut out = committed.clone();
            out.position = a.position;
            out.text_along = a.text_along;
            match (&mut out.kind, &a.kind) {
                (AnnotationKind::LinearDimension { offset, .. }, AnnotationKind::LinearDimension { offset: o, .. }) => *offset = *o,
                (AnnotationKind::RadialDimension { angle, knee, .. }, AnnotationKind::RadialDimension { angle: g, knee: k, .. }) => {
                    *angle = *g;
                    *knee = *k;
                }
                (AnnotationKind::AngularDimension { radius, a: pa, b: pb, text_angle, .. }, AnnotationKind::AngularDimension { radius: r, a: na, text_angle: ta, .. }) => {
                    *radius = *r;
                    *text_angle = *ta;
                    // Legs swapped by the drag: swap the stored legs and their references too.
                    let swapped = matches!(&orig.kind, AnnotationKind::AngularDimension { a: oa, b: ob, .. } if na == ob && oa != ob);
                    if swapped {
                        std::mem::swap(pa, pb);
                        for r in &mut out.refs {
                            r.slot = match r.slot {
                                1 => 2,
                                2 => 1,
                                s => s,
                            };
                        }
                    }
                }
                (AnnotationKind::SurfaceFinish { anchor, .. }, AnnotationKind::SurfaceFinish { anchor: n, .. }) => *anchor = *n,
                (AnnotationKind::Gdt { anchor, extra, .. }, AnnotationKind::Gdt { anchor: n, extra: e, .. }) => {
                    *anchor = *n;
                    extra.on = e.on;
                }
                (AnnotationKind::RevisionCallout { anchor, .. }, AnnotationKind::RevisionCallout { anchor: n, .. }) => *anchor = *n,
                (AnnotationKind::MaxMinDimension { offset, .. }, AnnotationKind::MaxMinDimension { offset: o, .. }) => *offset = *o,
                (AnnotationKind::OrdinateGroup { shifts, knees, .. }, AnnotationKind::OrdinateGroup { shifts: s, knees: k, .. }) => {
                    shifts.clone_from(s);
                    knees.clone_from(k);
                }
                (AnnotationKind::ArcLengthDimension { mid, offset, .. }, AnnotationKind::ArcLengthDimension { mid: m, offset: o, .. }) => {
                    *mid = *m;
                    *offset = *o;
                }
                (AnnotationKind::ForeshortenedRadial { jog, .. }, AnnotationKind::ForeshortenedRadial { jog: j, .. }) => *jog = *j,
                (AnnotationKind::Centerline { a: pa, b: pb, .. }, AnnotationKind::Centerline { a: na, b: nb, .. }) if orig.refs.is_empty() => (*pa, *pb) = (*na, *nb),
                _ => {}
            }
            return out;
        }
        a
    }
}

#[cfg(test)]
mod arc_length_tests {
    use noshape_model::drawing::ViewId;
    use noshape_model::drawing::build::ViewPlacement;

    /// The quarter arc from 0° to 90° (radius 10 mm in a 1:1 view): placed
    /// beside it, `mid` is on it; placed across its ends, on the conjugate.
    #[test]
    fn arc_length_follows_the_side_the_pointer_is_on() {
        let pl = ViewPlacement::new(ViewId(1), [0.0, 0.0], [100.0, 100.0], 1.0);
        let c = pl.to_sheet([0.0, 0.0]);
        let r = pl.len_to_sheet(0.01);
        let angle = |at: [f64; 2]| {
            let (m, off) = super::arc_length_place(&pl, [0.0, 0.0], 0.01, at);
            assert!(off >= 2.0);
            m[1].atan2(m[0]).to_degrees().rem_euclid(360.0)
        };
        let k = (r + 8.0) / 2f64.sqrt();
        assert!((angle([c[0] + k, c[1] + k]) - 45.0).abs() < 1.0);
        assert!((angle([c[0] - k, c[1] - k]) - 225.0).abs() < 1.0);
    }
}
