//! Drawing slice 5: what the drawing tools commit, as plain functions of
//! the picks. The app's tool clicks (`drawing_tools.rs`, `drawing_extra.rs`)
//! and the agent API build the same views, annotations, breaks, crops and
//! tables with them.

use super::geom::*;
use super::{DimTool, EdgeRef, Pick, PickedPoint, Profile, SheetPick, TableTool};
use noshape_model::drawing::build::ViewPlacement;
use noshape_model::drawing::views;
use noshape_model::drawing::*;

/// The Section view tool's second click: snapped to horizontal / vertical
/// from `a` when within 8 degrees of it.
pub fn ortho_point(a: [f64; 2], c: [f64; 2]) -> [f64; 2] {
    let d = sub(c, a);
    let ang = d[1].atan2(d[0]).to_degrees().rem_euclid(180.0);
    if !(8.0..=172.0).contains(&ang) {
        [c[0], a[1]]
    } else if (ang - 90.0).abs() < 8.0 {
        [a[0], c[1]]
    } else {
        c
    }
}

impl SheetPick<'_> {
    /// A cutting line through sheet point `a` along sheet direction `e`,
    /// extended across view `pid` (view coordinates).
    pub fn extend_cut(&self, pid: ViewId, a: [f64; 2], e: [f64; 2]) -> Option<([f64; 2], [f64; 2])> {
        let pl = self.placement(pid)?;
        let corners = [pl.min, [pl.max[0], pl.min[1]], pl.max, [pl.min[0], pl.max[1]]];
        let ts: Vec<f64> = corners.iter().map(|k| dot(sub(*k, a), e)).collect();
        let t0 = ts.iter().cloned().fold(f64::MAX, f64::min) - 6.0;
        let t1 = ts.iter().cloned().fold(f64::MIN, f64::max) + 6.0;
        Some((pl.to_view([a[0] + e[0] * t0, a[1] + e[1] * t0]), pl.to_view([a[0] + e[0] * t1, a[1] + e[1] * t1])))
    }

    /// A snap point of view `pid` under `c` off the current cutting line: a
    /// jog for the Section view tool (help drawing_section_view step 7).
    pub fn section_jog_at(&self, pid: ViewId, c: [f64; 2]) -> Option<[f64; 2]> {
        let super::Tool::Section { line: Some((a, b)), jogs, .. } = self.tool else { return None };
        let q = self.snap_at(c).filter(|s| s.view == pid)?.p;
        let line = super::jogged_line(*a, *b, jogs);
        let off = line.windows(2).all(|w| views::dist_to_segment(q, w[0], w[1]) > 1e-6);
        off.then_some(q)
    }

}

impl SheetPick<'_> {
    /// Auxiliary view (Normal): the straight model edge under the cursor:
    /// its view, its sheet direction and its midpoint (view coordinates).
    pub fn aux_edge(&self) -> Option<(ViewId, [f64; 2], [f64; 2])> {
        let Some(Pick::Line { a, b }) = self.line_pick() else { return None };
        let pl = self.placement(a.view)?;
        Some((a.view, norm(sub(pl.to_sheet(b.p), pl.to_sheet(a.p))), [(a.p[0] + b.p[0]) / 2.0, (a.p[1] + b.p[1]) / 2.0]))
    }

    /// Why a view can't be the parent of a new view of `tool` (the status
    /// text the tool shows), if it can't.
    pub fn view_refusal(&self, tool: &str, view: ViewId) -> Option<&'static str> {
        let sheet = self.drawing.sheets.get(self.sheet)?;
        let v = sheet.view(view)?;
        let detail = matches!(v.kind, ViewKind::Detail { .. });
        match tool {
            // Help H:projected_view.
            "projected" if detail => Some("Projected views can't be created from detail views"),
            "auxiliary" if detail || !v.breaks.is_empty() => Some("Auxiliary views can't be created from detail or break views"),
            "angular_section" if !v.breaks.is_empty() => Some("Angular section views can't be created from views with breaks"),
            "break" if detail => Some("Break views can't be created from detail views"),
            // Help drawing_section_view: no breaks on views with angular cut lines.
            "break" if sheet.has_angular_cut(view) => Some("Break views can't be created on views with angular section lines"),
            "crop" if detail || !v.breaks.is_empty() || v.flat => Some("Crop views can't be created from detail, break or flat pattern views"),
            _ => None,
        }
    }
}

/// Edge to edge centerline on two edges: their middle line, the ends paired
/// along the first edge.
pub fn edge_pair_centerline(a1: [f64; 2], b1: [f64; 2], a: [f64; 2], b: [f64; 2]) -> ([f64; 2], [f64; 2]) {
    let dir = norm(sub(b1, a1));
    let (a2, b2) = if dot(sub(b, a), dir) >= 0.0 { (a, b) } else { (b, a) };
    let mid = |p: [f64; 2], q: [f64; 2]| [(p[0] + q[0]) * 0.5, (p[1] + q[1]) * 0.5];
    // Non-parallel edges (a chamfer and an edge): their bisector, from the corner across both edges' extent (live
    // drw-dims-1123 centerline.md).
    let dir2 = norm(sub(b2, a2));
    if (dir[0] * dir2[1] - dir[1] * dir2[0]).abs() > 1e-6
        && let Some(x) = AnnotationKind::line_intersection(a1, b1, a2, b2)
    {
        let d = norm([dir[0] + dir2[0], dir[1] + dir2[1]]);
        let ts = [a1, b1, a2, b2].map(|p| dot(sub(p, x), d));
        let (lo, hi) = (ts.iter().copied().fold(f64::INFINITY, f64::min), ts.iter().copied().fold(f64::NEG_INFINITY, f64::max));
        return ([x[0] + d[0] * lo, x[1] + d[1] * lo], [x[0] + d[0] * hi, x[1] + d[1] * hi]);
    }
    (mid(a1, a2), mid(b1, b2))
}

fn slot_refs<'a>(v: impl IntoIterator<Item = (u8, &'a Option<PointRef>)>) -> Vec<AnnotationRef> {
    v.into_iter().filter_map(|(slot, r)| r.clone().map(|point| AnnotationRef { slot, point })).collect()
}

/// 2 point centerline from `a` to `b` (one view), placed at `position`.
pub fn centerline(id: u64, a: &PickedPoint, b: &PickedPoint, position: [f64; 2]) -> Annotation {
    let refs = slot_refs([(0u8, &a.r), (1u8, &b.r)]);
    Annotation { id, kind: AnnotationKind::Centerline { view: a.view, a: a.p, b: b.p, tips: [0.0; 2] }, position, refs, ..Default::default() }
}

/// Edge to edge centerline `p`-`q` in `view` (no point references).
pub fn edge_centerline(id: u64, view: ViewId, p: [f64; 2], q: [f64; 2], position: [f64; 2]) -> Annotation {
    Annotation { id, kind: AnnotationKind::Centerline { view, a: p, b: q, tips: [0.0; 2] }, position, ..Default::default() }
}

/// 3 point / 2 point circle centerline through `points` (one view); None
/// when they make no circle.
pub fn circle_centerline(id: u64, points: &[PickedPoint], position: [f64; 2]) -> Option<Annotation> {
    let view = points.first()?.view;
    let pts: Vec<[f64; 2]> = points.iter().map(|p| p.p).collect();
    AnnotationKind::circle_centerline(&pts)?;
    let refs = slot_refs(points.iter().enumerate().map(|(k, p)| (k as u8, &p.r)));
    Some(Annotation { id, kind: AnnotationKind::CircleCenterline { view, points: pts }, position, refs, ..Default::default() })
}

/// Virtual sharp of two straight edges (`a1`-`b1` with its model edge, then
/// `a`-`b`) in `view`; the status text when they are parallel.
pub fn virtual_sharp(id: u64, view: ViewId, first: (&PickedPoint, &PickedPoint, &Option<EdgeRef>), second: (&PickedPoint, &PickedPoint, &Option<EdgeRef>), position: [f64; 2]) -> Result<Annotation, &'static str> {
    let ((a1, b1, e1), (a, b, edge)) = (first, second);
    if AnnotationKind::line_intersection(a1.p, b1.p, a.p, b.p).is_none() {
        return Err("The edges are parallel");
    }
    let mut refs = slot_refs([(0u8, &a1.r), (1, &b1.r), (2, &a.r), (3, &b.r)]);
    // Slot 4: the intersection itself, for associative dimensions to it.
    if let (Some((body, name)), Some((body2, name2))) = (e1.clone(), edge.clone()) {
        refs.push(AnnotationRef { slot: 4, point: PointRef::Intersection { body, name, body2, name2 } });
    }
    Ok(Annotation { id, kind: AnnotationKind::VirtualSharp { view, a1: a1.p, b1: b1.p, a2: a.p, b2: b.p }, position, refs, ..Default::default() })
}

/// Break view: the band between sheet points `f` and `c` of the view at
/// `pl` (across x when `vertical`); None when it is empty.
pub fn view_break(pl: &ViewPlacement, vertical: bool, f: [f64; 2], c: [f64; 2], style: BreakStyle, gap_mm: f64) -> Option<ViewBreak> {
    let (a, b) = (pl.to_view(f), pl.to_view(c));
    let k = if vertical { 0 } else { 1 };
    let (lo, hi) = (a[k].min(b[k]), a[k].max(b[k]));
    (hi - lo > 1e-6).then_some(ViewBreak { vertical, a: lo, b: hi, gap_mm, style })
}

/// Crop view: a circle (center `f`, through `c`) or the rectangle with
/// corners `f` and `c` (sheet points) of the view at `pl`.
pub fn view_crop(pl: &ViewPlacement, circle: bool, f: [f64; 2], c: [f64; 2]) -> Option<Crop> {
    if circle {
        let r = len(sub(c, f)) / (pl.scale * 1000.0);
        (r > 1e-7).then(|| Crop::Circle { center: pl.to_view(f), radius: r })
    } else {
        let corners = [f, [c[0], f[1]], c, [f[0], c[1]]];
        (len(sub(c, f)) > 1.0).then(|| Crop::Polygon(corners.iter().map(|k| pl.to_view(*k)).collect()))
    }
}

/// A callout placed in empty space: no leader, its text at `c`.
pub fn free_callout(id: u64, c: [f64; 2], text: String, style: CalloutStyle) -> Annotation {
    let mut kind = AnnotationKind::balloon(ViewId(0), c, text);
    if let AnnotationKind::Balloon { callout, .. } = &mut kind {
        *callout = CalloutStyle { free: true, ..style };
    }
    Annotation { id, kind, position: c, ..Default::default() }
}

impl SheetPick<'_> {
    /// Callout `a`'s leader end moved to `anchor`: the part of the edge there, else the one under it.
    pub fn settle_callout_end(&self, a: &mut Annotation, anchor: &PickedPoint) {
        if let AnnotationKind::Balloon { callout, .. } = &mut a.kind
            && anchor.r.is_none()
        {
            callout.part = self.part_near(anchor.view, anchor.p);
        }
        self.finish_callout(a, anchor);
    }

    /// A callout with a leader clicked on a face or a silhouette (no edge,
    /// no snap point): the part on the line of sight (qa5 D8).
    pub fn finish_callout(&self, a: &mut Annotation, anchor: &PickedPoint) {
        if let AnnotationKind::Balloon { callout, .. } = &mut a.kind
            && callout.part.is_none()
            && callout.on.is_none()
            && anchor.r.is_none()
        {
            callout.part = self.part_under(anchor.view, anchor.p);
            callout.on_face |= super::pending::leader_dot(false, callout.part.is_some() && views::view_source(self.current_sheet(), anchor.view).and_then(|(k, _)| self.sources.get(&k)).is_some_and(|s| s.assembly));
        }
    }
}

impl SheetPick<'_> {
    /// The Max/min and Foreshorten dimension tools' click at the cursor:
    /// what it adds to `picks`.
    pub fn more_dimension_pick(&self, kind: DimTool, picks: &mut Vec<Pick>) {
        match (kind, picks.len()) {
            (DimTool::MaxMin, 0) => picks.extend(self.circle_at()),
            (DimTool::MaxMin, 1) => {
                let Some(Pick::CircleAt { view, center, .. }) = picks.first().cloned() else { return };
                // Another circle, a point, else a straight edge (qa
                // DWG-MAXMIN-LINE; help: any other non-curve geometry).
                let second = match self.circle_at() {
                    Some(Pick::CircleAt { view: v, center: c2, .. }) if v == view && len(sub(c2, center)) < 1e-9 => None,
                    Some(p @ Pick::CircleAt { view: v, .. }) if v == view => Some(p),
                    _ => self.snap_at(self.cursor).filter(|p| p.view == view).map(Pick::Point).or_else(|| self.line_pick().filter(|l| matches!(l, Pick::Line { a, .. } if a.view == view))),
                };
                picks.extend(second);
            }
            (DimTool::Foreshorten, 0) => picks.extend(self.axis_pick()),
            (DimTool::Foreshorten, 1) => {
                let view = match &picks[0] {
                    Pick::Line { a, .. } => a.view,
                    _ => return,
                };
                // A circle or arc: its centre (live request 1718: the value
                // is always to the circle centre); a snap point, a model
                // edge, any drawn line (silhouettes have no model edge),
                // else the clicked point itself.
                let e = self
                    .circle_pick(self.cursor)
                    .or_else(|| self.arc_pick())
                    .and_then(|c| match c {
                        Pick::Circle { view: v, center, r, .. } | Pick::Arc { view: v, center, r, .. } if v == view => Some(Pick::Point(PickedPoint { view, p: center, r })),
                        _ => None,
                    })
                    .or_else(|| self.snap_at(self.cursor).filter(|p| p.view == view).map(Pick::Point))
                    .or_else(|| self.line_pick().filter(|l| matches!(l, Pick::Line { a, .. } if a.view == view)))
                    .or_else(|| self.raw_line_pick().filter(|l| matches!(l, Pick::Line { a, .. } if a.view == view)))
                    .or_else(|| self.placement(view).filter(|pl| pl.contains(self.cursor, 2.0)).map(|pl| Pick::Point(PickedPoint { view, p: pl.to_view(self.cursor), r: None })));
                // A click on nothing drops the first pick (live drw-dimension-foreshorten-silhouette-only s2).
                match e {
                    Some(e) => picks.push(e),
                    None => picks.clear(),
                }
            }
            _ => {}
        }
    }

    /// A chamfer dimension in Drawing properties' "Dimensions" style: its
    /// two legs as linear dimensions (None: kept as a chamfer callout).
    pub fn chamfer_as_dimensions(&self, a: &Annotation) -> Option<Vec<Annotation>> {
        let AnnotationKind::ChamferDimension { view, a: pa, b: pb, c: pc, d: pd } = a.kind else { return None };
        let u = [pb[0] - pa[0], pb[1] - pa[1]];
        let w = [pd[0] - pc[0], pd[1] - pc[1]];
        let (lu, lw) = (len(u), len(w));
        if lu < 1e-12 || lw < 1e-12 {
            return None;
        }
        let wn = [w[0] / lw, w[1] / lw];
        let along = u[0] * wn[0] + u[1] * wn[1];
        let ang = (along.abs() / lu).min(1.0).acos().to_degrees();
        let p = &self.drawing.props;
        let as_dims = if (ang - 45.0).abs() < 0.05 { p.chamfer_45_dimension } else { p.chamfer_dimension };
        if !as_dims {
            return None;
        }
        let corner = [pa[0] + wn[0] * along, pa[1] + wn[1] * along];
        let id = a.id;
        let leg = |k: u64, x: [f64; 2], y: [f64; 2], slot: Option<(u8, u8)>| {
            let refs: Vec<AnnotationRef> = match slot {
                Some((from, to)) => a.refs.iter().filter(|r| r.slot == from).map(|r| AnnotationRef { slot: to, point: r.point.clone() }).collect(),
                None => Vec::new(),
            };
            Annotation { id: id + k, kind: AnnotationKind::LinearDimension { view, a: x, b: y, offset: 6.0, orientation: DimOrientation::Aligned, override_text: None }, position: a.position, refs, ..Default::default() }
        };
        Some(vec![leg(0, pa, corner, Some((0, 0))), leg(1, corner, pb, Some((1, 1)))])
    }
}

/// A circle picked by the Centermark tool.
#[derive(Clone, Debug)]
pub struct CmCircle {
    pub view: ViewId,
    pub center: [f64; 2],
    pub radius: f64,
    pub r: Option<PointRef>,
}

/// The Centermark dialog: `mode` 0 Single, 1 Circular, 2 Linear, and its
/// options (the defaults are the dialog's when it opens).
#[derive(Clone, Copy, Debug)]
pub struct CentermarkOpts {
    pub mode: u8,
    pub reference_center: bool,
    pub bolt_circle: bool,
    pub radial_lines: bool,
    pub pattern: bool,
    pub connecting: bool,
}

impl Default for CentermarkOpts {
    fn default() -> Self {
        Self { mode: 0, reference_center: true, bolt_circle: true, radial_lines: false, pattern: true, connecting: true }
    }
}

/// Centermark (Single): the mark of one circle, placed at `position`.
pub fn centermark(id: u64, c: &CmCircle, position: [f64; 2]) -> Annotation {
    let refs = c.r.clone().map(|point| vec![AnnotationRef { slot: 0, point }]).unwrap_or_default();
    Annotation { id, kind: AnnotationKind::Centermark { view: c.view, center: c.center, size: c.radius * 1.25, angle: 0.0, arms: [0.0; 4] }, position, refs, ..Default::default() }
}

/// Circular / Linear centermark ✓: the marks (and their centerlines, bolt
/// circle, reference center) of `picks` (one view), and the edit's name.
pub fn centermark_set(picks: &[CmCircle], o: &CentermarkOpts) -> (Vec<(AnnotationKind, Vec<AnnotationRef>)>, &'static str) {
    let mut new: Vec<(AnnotationKind, Vec<AnnotationRef>)> = Vec::new();
    let name = if o.mode == 1 { "Circular centermark" } else { "Linear centermark" };
    let Some(first) = picks.first() else { return (new, name) };
    let view = first.view;
    let centers: Vec<[f64; 2]> = picks.iter().map(|p| p.center).collect();
    let mark = |c: &CmCircle, angle: f64| (AnnotationKind::Centermark { view, center: c.center, size: c.radius * 1.25, angle, arms: [0.0; 4] }, c.r.clone().map(|point| vec![AnnotationRef { slot: 0, point }]).unwrap_or_default());
    if o.mode == 1 {
        // Pattern center: the circle through the first three centers (or the mean).
        let pc = match centers.len() {
            1 | 2 => {
                let n = centers.len() as f64;
                centers.iter().fold([0.0, 0.0], |a, c| [a[0] + c[0] / n, a[1] + c[1] / n])
            }
            _ => AnnotationKind::circle_centerline(&centers[..3]).map(|(c, _)| c).unwrap_or(centers[0]),
        };
        for c in picks {
            let angle = if o.pattern { (c.center[1] - pc[1]).atan2(c.center[0] - pc[0]) } else { 0.0 };
            new.push(mark(c, angle));
            if o.radial_lines {
                new.push((AnnotationKind::Centerline { view, a: pc, b: c.center, tips: [0.0; 2] }, vec![]));
            }
        }
        if o.bolt_circle && centers.len() >= 2 {
            // Through three hole centers (associative), else center + a hole.
            let (pts, refs): (Vec<[f64; 2]>, Vec<AnnotationRef>) = if centers.len() >= 3 {
                (centers[..3].to_vec(), picks[..3].iter().enumerate().filter_map(|(k, p)| p.r.clone().map(|point| AnnotationRef { slot: k as u8, point })).collect())
            } else {
                (vec![pc, centers[0]], vec![])
            };
            new.push((AnnotationKind::CircleCenterline { view, points: pts }, refs));
        }
        if o.reference_center {
            let s = picks.iter().map(|p| p.radius).fold(f64::MAX, f64::min) * 0.6;
            new.push((AnnotationKind::Centermark { view, center: pc, size: s, angle: 0.0, arms: [0.0; 4] }, vec![]));
        }
    } else {
        for c in picks {
            new.push(mark(c, 0.0));
        }
        if o.connecting {
            for w in picks.windows(2) {
                new.push((AnnotationKind::Centerline { view, a: w[0].center, b: w[1].center, tips: [0.0; 2] }, vec![]));
            }
        }
    }
    (new, name)
}

/// The Note panel's ✓ for a new note at `position`: the note (empty text:
/// none). New notes take Drawing properties › Notes text height (else All
/// annotations'); a typed `height` becomes the new Notes default.
pub fn new_note(d: &mut Drawing, sheet: usize, text: String, height: Option<f64>, style: noshape_model::drawing::note::NoteStyle, position: [f64; 2]) -> Option<Annotation> {
    if text.trim().is_empty() {
        return None;
    }
    let id = d.sheets.get(sheet)?.next_annotation_id();
    let default_h = d.props.ann_type(noshape_model::drawing::sheet::AnnType::Notes).height.unwrap_or(d.props.ann_text_height);
    let height_mm = height.unwrap_or(default_h);
    if height.is_some_and(|h| (h - default_h).abs() > 1e-9) {
        d.props.ann_type_mut(noshape_model::drawing::sheet::AnnType::Notes).height = Some(height_mm);
    }
    Some(Annotation { id, kind: AnnotationKind::Note { text, height_mm, style }, position, ..Default::default() })
}

/// The Geometric tolerance tool's click: the frame (and its extra rows /
/// texts) placed at `position`, without leaders.
pub fn gdt(id: u64, position: [f64; 2], frame: Vec<String>, extra: GdtExtra) -> Annotation {
    Annotation { id, kind: AnnotationKind::Gdt { anchor: position, frame, leaders: vec![], extra: Box::new(extra) }, position, ..Default::default() }
}

/// The Surface finish panel's ✓: the symbol with `value` (the first right
/// cell) and `spec` where the tool was clicked.
pub fn surface_finish(id: u64, position: [f64; 2], value: String, spec: SfSpec) -> Annotation {
    Annotation { id, kind: AnnotationKind::SurfaceFinish { anchor: position, value, leaders: Vec::new(), on: None, spec: Box::new(spec), ext: None }, position, ..Default::default() }
}

/// The Surface finish panel's starting value (live request 1628: empty).
pub const SURFACE_FINISH_DEFAULT: &str = "";

impl SheetPick<'_> {
    /// A surface finish symbol placed at sheet point `at` on a view's
    /// straight edge (the hovered one) stands on it (live A45): (view, the
    /// foot on the edge and its direction in view coordinates, not flipped).
    pub fn surface_finish_on(&self, at: [f64; 2]) -> Option<(ViewId, [f64; 2], [f64; 2], bool)> {
        // On a circular edge (help A44): at the nearest point of the circle,
        // along its tangent, on the outside.
        if let Some((view, me)) = self.hovered_edge()
            && let views::EdgeGeom::Circle { center, radius, .. } = me.geom
        {
            let (foot, dir, inside) = foot_on_circle(center, radius, self.placement(view)?.to_view(at));
            return Some((view, foot, dir, inside));
        }
        let Some(Pick::Line { a, b }) = self.line_pick() else { return None };
        let pl = self.placement(a.view)?;
        let v = pl.to_view(at);
        let d = [b.p[0] - a.p[0], b.p[1] - a.p[1]];
        let l2 = (d[0] * d[0] + d[1] * d[1]).max(1e-30);
        let t = (((v[0] - a.p[0]) * d[0] + (v[1] - a.p[1]) * d[1]) / l2).clamp(0.0, 1.0);
        Some((a.view, [a.p[0] + d[0] * t, a.p[1] + d[1] * t], d, false))
    }

    /// A surface finish symbol clicked on a hovered dimension's line (live
    /// request 1624: an extension line): it stands on the line, square to
    /// it, on the side away from the dimension's value, and stays with the
    /// view (in the dimension's view coordinates, as on an edge).
    pub fn surface_finish_on_dimension(&self, at: [f64; 2]) -> Option<(ViewId, [f64; 2], [f64; 2], bool)> {
        let (on, q, w0, w1) = self.hovered_dim_segment(at)?;
        let a = self.drawing.sheets.get(self.sheet)?.annotations.iter().find(|a| a.id == on.ann)?;
        let view = a.kind.view()?;
        let pl = self.placement(view)?;
        let d = norm(sub(w1, w0));
        let foot = pl.to_view(q);
        let dir = sub(pl.to_view(add2(q, d)), foot);
        // The side the symbol takes unflipped (as drawn: upper / right).
        let mut n = [-d[1], d[0]];
        if n[1] < -1e-9 || (n[1].abs() <= 1e-9 && n[0] < 0.0) {
            n = [-n[0], -n[1]];
        }
        let value = self.built?.resolved.annotations.iter().find(|x| x.id == on.ann).map(|x| x.position).unwrap_or(q);
        Some((view, foot, dir, dot(n, sub(q, value)) < 0.0))
    }

    /// Where on the hovered dimension's lines `c` is (a surface finish on
    /// an extension line keeps it, live request 1624).
    pub fn hovered_dim_on(&self, c: [f64; 2]) -> Option<DatumOn> {
        self.hovered_dim_segment(c).map(|s| s.0)
    }

    /// A geometric tolerance clicked on a dimension's value (live request
    /// 1624): centred under the value, following the dimension (attached to
    /// its line nearest the value).
    pub fn gdt_on_dimension_value(&self, c: [f64; 2]) -> Option<GdtOn> {
        let b = self.built?;
        let sheet = self.drawing.sheets.get(self.sheet)?;
        let (dim, lo, hi) = b.geometry.texts.iter().find_map(|t| {
            let q = noshape_model::drawing::font::text_box(t);
            let (lo, hi) = q.iter().fold(([f64::MAX; 2], [f64::MIN; 2]), |(lo, hi), p| ([lo[0].min(p[0]), lo[1].min(p[1])], [hi[0].max(p[0]), hi[1].max(p[1])]));
            let inside = c[0] >= lo[0] && c[0] <= hi[0] && c[1] >= lo[1] && c[1] <= hi[1];
            match b.picks.get(t.pick as usize) {
                Some(noshape_model::drawing::build::PickTarget::Annotation(a)) if inside && sheet.annotations.iter().any(|x| x.id == *a && x.kind.is_dimension()) => Some((*a, lo, hi)),
                _ => None,
            }
        })?;
        let mid = [(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0];
        let (q, at) = self.attach_at(mid, f64::INFINITY, &|a: &Annotation| a.id == dim)?;
        let top = [mid[0], lo[1] - 1.0];
        Some(GdtOn { at, offset: sub(top, q), centered: true, beside: false })
    }

    /// A geometric tolerance clicked on a hovered dimension's line (live
    /// request 1624: an extension line): its left edge on the line at the
    /// click, keeping its distance to the dimension line when the dimension
    /// moves (attached at the line's end nearer the value: an extension
    /// line's end at the dimension line).
    pub fn gdt_on_dimension_line(&self, c: [f64; 2]) -> Option<GdtOn> {
        let (mut at, q, w0, w1) = self.hovered_dim_segment(c)?;
        let value = self.built?.resolved.annotations.iter().find(|x| x.id == at.ann).map(|x| x.position).unwrap_or(q);
        let (t, end) = if len(sub(w0, value)) <= len(sub(w1, value)) { (0.0, w0) } else { (1.0, w1) };
        at.t = t;
        Some(GdtOn { at, offset: sub(q, end), centered: false, beside: false })
    }

    /// The hovered dimension's line nearest `c`: where on it, the point and
    /// the segment's ends.
    fn hovered_dim_segment(&self, c: [f64; 2]) -> Option<DimSegment> {
        let b = self.built?;
        let Some(noshape_model::drawing::build::PickTarget::Annotation(id)) = self.hover.and_then(|h| b.picks.get(h as usize)) else { return None };
        let id = *id;
        let (q, on) = self.attach_at(c, f64::INFINITY, &|a: &Annotation| a.id == id && a.kind.is_dimension())?;
        let (w0, w1) = self.attach_segment(&on)?;
        Some((on, q, w0, w1))
    }

    /// The ends of the segment of an annotation's lines `on` names, as
    /// built (sheet mm).
    pub fn attach_segment(&self, on: &DatumOn) -> Option<([f64; 2], [f64; 2])> {
        let b = self.built?;
        let l = b.geometry.lines.iter().filter(|l| matches!(b.picks.get(l.pick as usize), Some(noshape_model::drawing::build::PickTarget::Annotation(x)) if *x == on.ann)).nth(on.line as usize)?;
        let (i, n) = (on.seg as usize, l.points.len());
        Some((*l.points.get(i)?, l.points[(i + 1) % n]))
    }

    /// The Weld symbol tool's first click: the entity the arrow points at
    /// (a snap point or a view's geometry, in its view), else the sheet point.
    pub fn weld_target(&self, c: [f64; 2]) -> (Option<ViewId>, [f64; 2]) {
        match self.snap_at(c).or_else(|| self.any_point(c)) {
            Some(p) => (Some(p.view), p.p),
            None => (None, c),
        }
    }
}

/// The point of a circle nearest to `v`, the tangent there, and whether a symbol's side as drawn (upper / right of the
/// edge) is inside the circle.
pub(super) fn foot_on_circle(center: [f64; 2], radius: f64, v: [f64; 2]) -> ([f64; 2], [f64; 2], bool) {
    let r = sub(v, center);
    let n = if len(r) > 1e-12 { norm(r) } else { [0.0, 1.0] };
    let dir = [-n[1], n[0]];
    let mut side = [-dir[1], dir[0]];
    if side[1] < -1e-9 || (side[1].abs() <= 1e-9 && side[0] < 0.0) {
        side = [-side[0], -side[1]];
    }
    ([center[0] + n[0] * radius, center[1] + n[1] * radius], dir, dot(side, n) < 0.0)
}

/// Where on a dimension's lines a click is: the attachment, the point and
/// the segment's ends (sheet mm).
type DimSegment = (DatumOn, [f64; 2], [f64; 2], [f64; 2]);

/// The Edge condition symbol tool's second click: the symbol with `spec`, its glyph's corner at `position`, the
/// leader to the edge point `target`.
pub fn edge_condition(id: u64, view: Option<ViewId>, target: [f64; 2], spec: noshape_model::drawing::edge_condition::EdgeConditionSpec, position: [f64; 2]) -> Annotation {
    Annotation { id, kind: AnnotationKind::EdgeCondition { view, target, spec: Box::new(spec) }, position, ..Default::default() }
}

/// The Weld symbol tool's second click: the symbol with `spec`, its
/// reference line starting at `position`.
pub fn weld(id: u64, view: Option<ViewId>, target: [f64; 2], spec: noshape_model::drawing::weld::WeldSpec, position: [f64; 2]) -> Annotation {
    Annotation { id, kind: AnnotationKind::Weld { view, target, spec: Box::new(spec) }, position, ..Default::default() }
}

/// The Revision table dialog (defaults as it opens for a new table).
#[derive(Clone, Copy, Debug)]
pub struct RevisionTableOpts {
    pub see_sheet1: bool,
    pub visible_rows: u32,
    pub newest_top: bool,
    pub hide_callouts: bool,
    pub corner: TableCorner,
}

impl Default for RevisionTableOpts {
    fn default() -> Self {
        Self { see_sheet1: true, visible_rows: 5, newest_top: false, hide_callouts: false, corner: TableCorner::TopRight }
    }
}

/// The dialog's settings as a revision table kind (`old`: the edited
/// table's, keeping its texts).
pub fn revision_table_kind(o: &RevisionTableOpts, old: Option<&TableKind>) -> TableKind {
    let mut k = old.cloned().filter(|k| matches!(k, TableKind::Revision { .. })).unwrap_or_else(TableKind::revision);
    if let TableKind::Revision { see_sheet1, visible_rows, newest_top, hide_callouts, .. } = &mut k {
        (*see_sheet1, *visible_rows, *newest_top, *hide_callouts) = (o.see_sheet1, o.visible_rows, o.newest_top, o.hide_callouts);
    }
    k
}

/// Revision table tool click: the table with its fixed corner at `c`.
pub fn revision_table(id: u64, o: &RevisionTableOpts, c: [f64; 2]) -> Table {
    let mut t = Table::new(id, revision_table_kind(o, None), c);
    t.corner = o.corner;
    t
}

/// The revision new callouts get: the latest (pending first), else "A".
pub fn latest_revision(info: &noshape_model::drawing::build::SheetInfo) -> String {
    info.revisions.last().map(|r| r.revision.clone()).unwrap_or_else(|| noshape_model::release::next_label(None))
}

/// Add revision callout: the triangle with `revision` at `c`.
pub fn revision_callout(id: u64, c: [f64; 2], revision: String) -> Annotation {
    Annotation { id, kind: AnnotationKind::RevisionCallout { anchor: c, revision, group: None }, position: c, ..Default::default() }
}

/// Jogged section: the orthogonal continuation (in the view's frame) from
/// `last` toward `target`.
pub fn ortho_view(last: [f64; 2], target: [f64; 2]) -> [f64; 2] {
    let d = sub(target, last);
    if d[0].abs() >= d[1].abs() { [target[0], last[1]] } else { [last[0], target[1]] }
}

impl SheetPick<'_> {
    /// A click for the jogged / aligned section and broken-out tools: a snap
    /// point (of `view` when given), else the point in the view under `c`.
    pub fn view_point(&self, c: [f64; 2], view: Option<ViewId>) -> Option<PickedPoint> {
        if let Some(p) = self.snap_at(c).filter(|p| view.is_none_or(|v| v == p.view)) {
            return Some(p);
        }
        let v = view.or_else(|| self.view_at(c))?;
        let pl = self.placement(v)?;
        Some(PickedPoint { view: v, p: pl.to_view(c), r: None })
    }

    /// A click of a profile tool (Crop view, Broken-out section, Detail view profiles): a snap point, else onto the
    /// nearest visible edge within 6 px on screen, inside the material or out (live2 crop-snap-reach outside, and
    /// crop-snap-inside 11-15: snapped at 5.5 px inside, free from 6.5), else the point in the view under `c`.
    pub fn profile_point(&self, c: [f64; 2], view: Option<ViewId>) -> Option<PickedPoint> {
        if let Some(p) = self.snap_at(c).filter(|p| view.is_none_or(|v| v == p.view)) {
            return Some(p);
        }
        let v = view.or_else(|| self.view_at(c))?;
        let pl = self.placement(v)?;
        let q = pl.to_view(c);
        let Some(g) = self.geoms.get(&v) else { return Some(PickedPoint { view: v, p: q, r: None }) };
        let reach = self.tol_mm(6.0) / (pl.scale * 1000.0);
        let nearest = g
            .edges
            .iter()
            .filter(|e| e.visible)
            .flat_map(|e| e.points.windows(2).map(|w| (w[0], w[1])))
            .map(|(a, b)| {
                let ab = sub(b, a);
                let l2 = ab[0] * ab[0] + ab[1] * ab[1];
                let t = if l2 > 0.0 { (((q[0] - a[0]) * ab[0] + (q[1] - a[1]) * ab[1]) / l2).clamp(0.0, 1.0) } else { 0.0 };
                let f = [a[0] + ab[0] * t, a[1] + ab[1] * t];
                (len(sub(f, q)), f)
            })
            .min_by(|x, y| x.0.total_cmp(&y.0))
            .filter(|(d, _)| *d <= reach)
            .map(|(_, f)| f);
        Some(PickedPoint { view: v, p: nearest.unwrap_or(q), r: None })
    }

    /// A cutting line's two end segments extended past the view's geometry.
    pub fn extend_line_ends(&self, view: ViewId, points: &[[f64; 2]]) -> Vec<[f64; 2]> {
        let mut pts = points.to_vec();
        let Some(g) = self.geoms.get(&view) else { return pts };
        let n = pts.len();
        if n < 2 {
            return pts;
        }
        let margin = (g.max[0] - g.min[0]).max(g.max[1] - g.min[1]) * 0.08 + 1e-4;
        let corners = [[g.min[0] - margin, g.min[1] - margin], [g.max[0] + margin, g.min[1] - margin], [g.max[0] + margin, g.max[1] + margin], [g.min[0] - margin, g.max[1] + margin]];
        let reach = |from: [f64; 2], dir: [f64; 2]| corners.iter().map(|k| dot(sub(*k, from), dir)).fold(0.0f64, f64::max);
        let d0 = norm(sub(pts[0], pts[1]));
        let t0 = reach(pts[1], d0).max(len(sub(pts[0], pts[1])));
        pts[0] = add2(pts[1], mul(d0, t0));
        let d1 = norm(sub(pts[n - 1], pts[n - 2]));
        let t1 = reach(pts[n - 2], d1).max(len(sub(pts[n - 1], pts[n - 2])));
        pts[n - 1] = add2(pts[n - 2], mul(d1, t1));
        pts
    }
}

/// A general table cell typed (✓ of the cell editor): the cell grid grows
/// to hold `row`, `col`.
pub fn set_general_cell(t: &mut Table, row: usize, col: usize, text: &str) {
    if let TableKind::General { cells, .. } = &mut t.kind {
        while cells.len() <= row {
            cells.push(vec![]);
        }
        let n = cells.iter().map(|r| r.len()).max().unwrap_or(0).max(col + 1);
        for r in cells.iter_mut() {
            r.resize(n, String::new());
        }
        cells[row][col] = text.to_string();
    }
}

/// The Break view dialog's default gap: 6 mm, or 0.25 in in inch drawings.
pub fn default_break_gap_mm(units_mm: bool) -> f64 {
    if units_mm { 6.0 } else { 0.25 * 25.4 }
}

/// A new BOM table stays at the configuration its view shows now (live hm1228-drw-varviews).
pub fn keep_bom_config(table: &mut Table, sheet: &Sheet) {
    if let TableKind::Bom { view, source: None, config, .. } = &mut table.kind {
        *config = views::view_source(sheet, *view).map(|(k, _)| k.config);
    }
}

/// A BOM, cut list or hole table of `view` placed at `position`, and the
/// edit's description.
pub fn view_table(id: u64, kind: TableTool, view: ViewId, origin: Option<PickedPoint>, position: [f64; 2]) -> (Table, &'static str) {
    let tk = match kind {
        TableTool::Bom => TableKind::Bom { view, structured: false, top_level: false, bottom_to_top: false, overrides: Vec::new(), default_template: false, source: None, config: None },
        TableTool::CutList => TableKind::CutList { view, bottom_to_top: false, config: None, source: None },
        _ => TableKind::Hole { view, origin: origin.as_ref().map(|o| o.p).unwrap_or([0.0; 2]), origin_ref: origin.and_then(|o| o.r), precision: None, flip_x: false, flip_y: false, show_location: true, collapse_tags: false, bottom_to_top: false, exclude: Vec::new(), x_dir: None, more: Vec::new() },
    };
    let name = match kind {
        TableTool::Bom => "BOM table",
        TableTool::CutList => "Cut list table",
        _ => "Hole table",
    };
    (Table::new(id, tk, position), name)
}

/// Edit hatch section... (live asb 10-23 views (4)): the region of the
/// view's cut containing `at` (view coordinates) takes `style` (its `at` is
/// set to `at`; None: back to the drawing's hatch). False when `at` isn't
/// in a region of `geo`'s cut.
pub fn set_section_hatch(v: &mut DrawingView, geo: &views::ViewGeometry, at: [f64; 2], style: Option<SectionHatch>) -> bool {
    let Some(regions) = views::section_regions(&geo.section_segments) else { return false };
    let Some(k) = views::section_region_at(&regions, at) else { return false };
    v.section_hatches.retain(|h| views::section_region_at(&regions, h.at) != Some(k));
    if let Some(h) = style {
        v.section_hatches.push(SectionHatch { at, ..h });
    }
    true
}

/// A crop or broken-out boundary left on the sheet when its cut goes:
/// view coordinates (meters).
pub enum Boundary {
    Circle { center: [f64; 2], radius: f64 },
    Polygon(Vec<[f64; 2]>),
    Spline(Vec<[f64; 2]>),
}

/// Remove crop / Remove section keep their boundary (live asb 10-23 views
/// (3)): it stays on the sheet as a plain sketch circle, polygon or closed
/// spline (sheet mm) in view `view`'s placement.
pub fn keep_boundary(sheet: &mut Sheet, pl: &ViewPlacement, b: Boundary) {
    use noshape_sketch::DVec2;
    let at = |p: [f64; 2]| {
        let s = pl.to_sheet(p);
        DVec2::new(s[0], s[1])
    };
    let sk = &mut sheet.sketch.sketch;
    match b {
        Boundary::Circle { center, radius } => {
            sk.add_circle(at(center), pl.len_to_sheet(radius));
        }
        Boundary::Polygon(pts) if pts.len() >= 2 => {
            let q: Vec<DVec2> = pts.iter().map(|p| at(*p)).collect();
            for (i, a) in q.iter().enumerate() {
                sk.add_line(*a, q[(i + 1) % q.len()]);
            }
        }
        Boundary::Spline(pts) if pts.len() >= 3 => {
            // A closed spline's points end on the first (a profile stores each point once): live2
            // drw-broken-out-remove keeps a spline and its 4 points.
            let mut q: Vec<DVec2> = pts.iter().map(|p| at(*p)).collect();
            q.dedup_by(|a, b| a.distance(*b) < 1e-9);
            if q.len() > 1 && q[0].distance(q[q.len() - 1]) > 1e-9 {
                q.push(q[0]);
            }
            if sk.add_closed_fit_spline(&q).is_err() {
                for (i, a) in q.iter().enumerate() {
                    sk.add_line(*a, q[(i + 1) % q.len()]);
                }
            }
        }
        _ => {}
    }
}

/// A title block field's text (its cell edited as a note); a key the
/// layout lacks is added.
pub fn set_title_field(sheet: &mut Sheet, key: &str, text: &str) {
    // A field made a note: its text.
    if let Some(AnnotationKind::Note { text: t, .. }) = sheet.annotations.iter_mut().find(|a| a.title_field.as_deref() == Some(key)).map(|a| &mut a.kind) {
        *t = text.to_string();
        return;
    }
    match sheet.title_block.fields.iter_mut().find(|(k, _)| k == key) {
        Some((_, v)) => *v = text.to_string(),
        None => sheet.title_block.fields.push((key.to_string(), text.to_string())),
    }
}

/// A title block field made a note of its own (live: every field is a note;
/// Explode note, Add leader, Move to, Bring to front act on it): a note with
/// the field's text and text height `h`, centred in its `cell` (sheet mm,
/// [x0, y0, x1, y1]) on the Title block layer. The field's own value moves
/// into the note. Returns the note (the existing one when made before).
pub fn promote_title_field(sheet: &mut Sheet, key: &str, cell: [f64; 4], h: f64) -> u64 {
    if let Some(a) = sheet.title_field_note(key) {
        return a.id;
    }
    let text = match sheet.title_field(key).unwrap_or("") {
        // The format's automatic values, as fields.
        "" if key == "Scale" => "{sheet.scale}".to_string(),
        "" if key == "Size" => sheet.size.label().to_string(),
        v => v.to_string(),
    };
    if let Some((_, v)) = sheet.title_block.fields.iter_mut().find(|(k, _)| k == key) {
        v.clear();
    }
    let id = sheet.next_annotation_id();
    let style = note::NoteStyle { width: Some((cell[2] - cell[0] - 2.0).max(h)), align: note::NoteAlign::Center, valign: note::NoteVAlign::Middle, ..Default::default() };
    sheet.annotations.push(Annotation {
        id,
        kind: AnnotationKind::Note { text, height_mm: h, style },
        position: [cell[0] + 1.0, (cell[1] + cell[3]) / 2.0],
        layer: SheetLayer::TitleBlock,
        title_field: Some(key.to_string()),
        ..Default::default()
    });
    id
}

/// Remove crop: the view uncropped, its boundary kept as a sketch entity.
pub fn remove_crop(sheet: &mut Sheet, pl: Option<&ViewPlacement>, view: ViewId) {
    let Some(crop) = sheet.view_mut(view).and_then(|v| v.crop.take()) else { return };
    if let Some(pl) = pl {
        let b = match crop {
            Crop::Circle { center, radius } => Boundary::Circle { center, radius },
            Crop::Polygon(p) => Boundary::Polygon(p),
            Crop::Spline(p) => Boundary::Spline(p),
        };
        keep_boundary(sheet, pl, b);
    }
}

/// Remove section on broken-out section `index` of `view`: that one goes,
/// its profile kept as a sketch spline (polygon).
pub fn remove_broken_out(sheet: &mut Sheet, pl: Option<&ViewPlacement>, view: ViewId, index: usize) {
    let Some(v) = sheet.view_mut(view) else { return };
    if index >= v.broken_out.len() {
        return;
    }
    let b = v.broken_out.remove(index);
    if let Some(pl) = pl {
        keep_boundary(sheet, pl, if b.spline { Boundary::Spline(b.profile) } else { Boundary::Polygon(b.profile) });
    }
}

/// Why a broken-out section can't go on view `view` (help
/// broken_out_section_view: not from Section, Detail or Aligned section
/// views), or None.
pub fn broken_out_refused(sheet: &noshape_model::drawing::Sheet, view: ViewId) -> Option<&'static str> {
    use noshape_model::drawing::ViewKind;
    matches!(sheet.view(view)?.kind, ViewKind::Section { .. } | ViewKind::Detail { .. } | ViewKind::AlignedSection { .. }).then_some("Broken-out sections can't be created from section, detail or aligned section views")
}

/// The Broken-out section dialog's ✓: a blind depth (meters, > 0) or up to
/// a model point. `None`: invalid depth. New profiles are splines.
pub fn broken_out(profile: Vec<[f64; 2]>, spline: bool, depth: Option<f64>, depth_ref: Option<PointRef>, offset: f64) -> Option<BrokenOut> {
    let depth = depth.filter(|d| d.is_finite() && *d > 0.0).or(depth_ref.as_ref().map(|_| 0.0))?;
    let offset = if depth_ref.is_some() && offset.is_finite() { offset } else { 0.0 };
    Some(BrokenOut { profile, spline, depth, depth_ref, offset, exclude: Vec::new(), created_before: 0 })
}

/// The Broken-out section dialog's Blind depth (live: 25 mm, 1 in in
/// inch drawings).
pub fn broken_out_blind_default(units: DimUnits) -> f64 {
    if matches!(units, DimUnits::Millimeter | DimUnits::Centimeter | DimUnits::Meter) { 0.025 } else { 0.0254 }
}

/// Add broken-out section `b` to a view (made before view `next`: the sheet's next view id), or replace its
/// `edit`th one (keeping when that was made).
pub fn set_broken_out(v: &mut DrawingView, edit: Option<usize>, mut b: BrokenOut, next: ViewId) {
    match edit {
        Some(i) if i < v.broken_out.len() => {
            b.created_before = v.broken_out[i].created_before;
            v.broken_out[i] = b;
        }
        _ => {
            b.created_before = next.0;
            v.broken_out.push(b);
        }
    }
}

impl SheetPick<'_> {
    /// The Hatch region dialog's click: the smallest closed sheet-sketch
    /// profile containing sheet point `s`, else the smallest closed region
    /// of the visible edges of the view there (view coordinates). Detail and
    /// break views take no hatches.
    pub fn hatch_profile_at(&self, s: [f64; 2]) -> Option<(Profile, Option<ViewId>)> {
        use noshape_sketch::DVec2;
        let sheet = self.drawing.sheets.get(self.sheet)?;
        let c = DVec2::new(s[0], s[1]);
        let regions = sheet.sketch.sketch.regions();
        let pts = |l: &noshape_sketch::ProfileLoop, tol: f64| l.tessellate(tol).into_iter().map(|p| [p.x, p.y]).collect::<Vec<_>>();
        if let Some(r) = regions.iter().filter(|r| r.contains(c)).min_by(|a, b| a.area().abs().total_cmp(&b.area().abs())) {
            return Some(((pts(&r.outer, 0.05), r.holes.iter().map(|h| pts(h, 0.05)).collect()), None));
        }
        let v = self.view_at(s)?;
        let view = sheet.view(v)?;
        if matches!(view.kind, ViewKind::Detail { .. }) || !view.breaks.is_empty() {
            return None;
        }
        Some((self.view_region_at(v, s)?, Some(v)))
    }

    /// A straight section view is partial when an end of its cutting line lies inside the part (a closed region of the
    /// parent view's visible edges), or on an edge of it: a line along the part's side (live hm1224-drw-sectline s46).
    pub fn section_partial(&self, view: &noshape_model::drawing::DrawingView) -> Option<bool> {
        /// mm, to each side of the line.
        const BESIDE: f64 = 0.05;
        let ViewKind::Section { parent, line, .. } = &view.kind else { return None };
        let (a, b) = (line.first()?, line.last()?);
        let pl = self.placement(*parent)?;
        let (sa, sb) = (pl.to_sheet(*a), pl.to_sheet(*b));
        let l = (sb[0] - sa[0]).hypot(sb[1] - sa[1]).max(1e-9);
        let side = [-(sb[1] - sa[1]) / l * BESIDE, (sb[0] - sa[0]) / l * BESIDE];
        let inside = |p: &[f64; 2]| {
            let s = pl.to_sheet(*p);
            [0.0, 1.0, -1.0].iter().any(|k| self.view_region_at(*parent, [s[0] + side[0] * k, s[1] + side[1] * k]).is_some())
        };
        Some(inside(a) || inside(b))
    }

    /// The smallest closed region of view `v`'s visible edges containing
    /// sheet point `s` (view coordinates).
    pub fn view_region_at(&self, v: ViewId, s: [f64; 2]) -> Option<Profile> {
        use noshape_sketch::DVec2;
        let pts = |l: &noshape_sketch::ProfileLoop, tol: f64| l.tessellate(tol).into_iter().map(|p| [p.x, p.y]).collect::<Vec<_>>();
        let pl = self.placement(v)?;
        let g = self.geoms.get(&v)?;
        let mut sk = noshape_sketch::Sketch::new();
        let mut n = 0;
        for e in g.edges.iter().filter(|e| e.visible) {
            for w in e.points.windows(2) {
                if ((w[1][0] - w[0][0]).powi(2) + (w[1][1] - w[0][1]).powi(2)).sqrt() > 1e-9 {
                    sk.add_line(DVec2::new(w[0][0], w[0][1]), DVec2::new(w[1][0], w[1][1]));
                    n += 1;
                }
            }
            if n > 6000 {
                break;
            }
        }
        let p = pl.to_view(s);
        let c = DVec2::new(p[0], p[1]);
        let regions = sk.regions();
        let r = regions.iter().filter(|r| r.contains(c)).min_by(|a, b| a.area().abs().total_cmp(&b.area().abs()))?;
        Some((pts(&r.outer, 1e-5), r.holes.iter().map(|h| pts(h, 1e-5)).collect()))
    }
}

/// The Hatch region dialog's profile list after a click picked `picked`: a
/// profile already listed toggles off; editing a hatch, it replaces the one.
pub fn hatch_toggle(profiles: &mut Vec<(Profile, Option<ViewId>)>, picked: (Profile, Option<ViewId>), editing: bool) {
    match profiles.iter().position(|p| *p == picked) {
        Some(i) => {
            profiles.remove(i);
        }
        None if editing => *profiles = vec![picked],
        None => profiles.push(picked),
    }
}

/// The Hatch region dialog's ✓ on the sheet sketch: replace hatch `edit`
/// (if any) and add `regions`.
pub fn apply_hatches(sketch: &mut noshape_model::drawing::sheet_sketch::SheetSketch, edit: Option<u64>, regions: Vec<noshape_model::drawing::sheet_sketch::HatchRegion>) {
    if let Some(id) = edit {
        sketch.hatches.retain(|x| x.id != id);
    }
    sketch.hatches.extend(regions);
}

/// The Custom table dialog's table kind: Part Studio `studio` at `version` (this document's version id, another
/// document's version key, None: the workspace), custom table `name` of Feature Studio `fs` (at `fs_version`, another
/// document's version, or this workspace), the studio's configuration `config` (empty: its default).
pub fn custom_table_kind(studio: noshape_model::document::TabId, version: Option<String>, fs: noshape_model::document::TabId, name: String, fs_version: Option<String>, bottom_to_top: bool, config: noshape_model::configuration::ConfigValues) -> TableKind {
    TableKind::Custom { studio, version, fs, name, fs_version, bottom_to_top, config }
}

/// A custom table placed by the Custom table dialog's click.
pub fn custom_table(id: u64, kind: TableKind, corner: TableCorner, position: [f64; 2]) -> Table {
    let mut t = Table::new(id, kind, position);
    t.corner = corner;
    t
}

impl SheetPick<'_> {
    /// Insert image: the box from the drag start to the pointer, the image's
    /// aspect kept; a plain click places it 30 mm high at the click.
    pub fn image_box(&self, start: [f64; 2], aspect: f64) -> ([f64; 2], [f64; 2]) {
        let c = self.cursor;
        let (dx, dy) = ((c[0] - start[0]).abs(), (c[1] - start[1]).abs());
        if dx.max(dy) < self.tol_mm(4.0) {
            return (start, [30.0 * aspect, 30.0]);
        }
        let h = (dx / aspect).max(dy);
        let w = h * aspect;
        let x = if c[0] < start[0] { start[0] - w } else { start[0] };
        let y = if c[1] < start[1] { start[1] - h } else { start[1] };
        ([x, y], [w, h])
    }
}

/// An image file's width / height (Insert image keeps it).
pub fn image_aspect(bytes: &[u8]) -> Result<f64, String> {
    let img = image::load_from_memory(bytes).map_err(|e| e.to_string())?;
    Ok(img.width() as f64 / img.height().max(1) as f64)
}

/// Insert image: the image goes on the sheet; its id.
pub fn add_sheet_image(s: &mut Sheet, name: String, data_base64: std::sync::Arc<str>, pos: [f64; 2], size: [f64; 2]) -> u64 {
    let id = s.images.iter().map(|i| i.id).max().unwrap_or(0) + 1;
    s.images.push(SheetImage { id, name, data_base64, pos, size, layer: SheetLayer::Drawing });
    id
}

/// Insert DXF or DWG: the file's model-space wireframe as sheet sketch
/// geometry at its own coordinates, in the file's unit (else the
/// drawing's); the entities created (the caller solves the sketch).
/// Insert DXF or DWG: the file's model-space wireframe becomes sheet
/// sketch geometry and its TEXT / MTEXT editable notes (live: "simple
/// notes become editable Notes", colors dropped), at the file's own
/// coordinates in its unit (else the drawing's). The sheet sketch is left
/// unsolved. Returns the entity and note counts.
pub fn insert_cad(sheet: &mut Sheet, bytes: &[u8], units_mm: bool) -> Result<(usize, usize), String> {
    let d = noshape_sketch::cad::parse_cad(bytes).map_err(|e| e.to_string())?;
    let (spaces, _) = noshape_sketch::cad::parse_cad_spaces(bytes).map_err(|e| e.to_string())?;
    let scale = d.unit_scale.map(|m| m * 1000.0).unwrap_or(if units_mm { 1.0 } else { 25.4 });
    let n = sheet.sketch.sketch.insert_drawing(&d, scale, noshape_sketch::DVec2::ZERO).len();
    let mut notes = 0;
    for t in spaces.iter().filter(|s| s.model).flat_map(|s| &s.texts) {
        // TEXT's %% control codes (MTEXT comes plain).
        let text = t.text.replace("%%c", "Ø").replace("%%C", "Ø").replace("%%d", "°").replace("%%D", "°").replace("%%p", "±").replace("%%P", "±");
        if text.trim().is_empty() {
            continue;
        }
        // The file's anchor is the baseline start; a note's is its top left.
        let (h, p) = (t.height * scale, t.position * scale);
        let (s, c) = t.rotation.sin_cos();
        let style = note::NoteStyle { angle: t.rotation, ..Default::default() };
        let id = sheet.next_annotation_id();
        sheet.annotations.push(Annotation { id, kind: AnnotationKind::Note { text, height_mm: h, style }, position: [p.x - s * h, p.y + c * h], ..Default::default() });
        notes += 1;
    }
    Ok((n, notes))
}

// ------------------------------------------------------------ drawing sketch

impl SheetPick<'_> {
    /// The sheet sketch point nearest `c` (within 6 px), if any.
    pub fn sketch_point_at(&self, c: [f64; 2]) -> Option<(noshape_sketch::EntityId, [f64; 2])> {
        let tol = self.tol_mm(6.0);
        let sk = &self.drawing.sheets.get(self.sheet)?.sketch.sketch;
        sk.entities()
            .filter(|e| matches!(e.geometry, noshape_sketch::Geometry::Point { .. }) && !e.external)
            .filter_map(|e| sk.point(e.id).map(|p| (e.id, [p.x, p.y])))
            .filter(|(_, p)| ((p[0] - c[0]).powi(2) + (p[1] - c[1]).powi(2)).sqrt() < tol)
            .min_by(|a, b| {
                let d = |p: [f64; 2]| (p[0] - c[0]).powi(2) + (p[1] - c[1]).powi(2);
                d(a.1).total_cmp(&d(b.1))
            })
    }

    /// The hovered sheet sketch entity (curves via their pick id).
    pub fn sketch_entity_at(&self) -> Option<noshape_sketch::EntityId> {
        match self.built?.picks.get(self.hover? as usize)? {
            noshape_model::drawing::build::PickTarget::SketchEntity(id) => Some(noshape_sketch::EntityId(*id)),
            _ => None,
        }
    }

    /// Where a sketch click lands: an existing sketch point, a view snap
    /// point, or the pointer (with horizontal / vertical inference from
    /// `from`, within 1.5°), else `aligned` (the pointer aligned with woken
    /// end points). Returns (point, existing point id, inferred H/V).
    pub fn sketch_target(&self, from: Option<[f64; 2]>, aligned: [f64; 2]) -> ([f64; 2], Option<noshape_sketch::EntityId>, Option<super::SkCon>) {
        let c = self.cursor;
        if let Some((id, p)) = self.sketch_point_at(c) {
            return (p, Some(id), None);
        }
        if let Some(p) = self.snap_at(c).and_then(|s| self.pick_sheet(&s)) {
            return (p, None, None);
        }
        if let Some(f) = from {
            let d = [c[0] - f[0], c[1] - f[1]];
            let l = (d[0] * d[0] + d[1] * d[1]).sqrt();
            if l > 1e-6 {
                let a = d[1].atan2(d[0]).to_degrees().rem_euclid(180.0);
                if !(1.5..=178.5).contains(&a) {
                    return ([c[0], f[1]], None, Some(super::SkCon::Horizontal));
                }
                if (a - 90.0).abs() < 1.5 {
                    return ([f[0], c[1]], None, Some(super::SkCon::Vertical));
                }
            }
        }
        (aligned, None, None)
    }
}

fn v2(p: [f64; 2]) -> noshape_sketch::DVec2 {
    noshape_sketch::DVec2::new(p[0], p[1])
}

/// Line tool: a line from `a` (or existing point `from`) to `p` (or existing
/// point `end`), Horizontal / Vertical when inferred; its end point.
pub fn sketch_line(sk: &mut noshape_sketch::Sketch, from: Option<noshape_sketch::EntityId>, a: [f64; 2], end: Option<noshape_sketch::EntityId>, p: [f64; 2], infer: Option<super::SkCon>) -> noshape_sketch::EntityId {
    use noshape_sketch::ConstraintKind;
    let start = from.unwrap_or_else(|| sk.add_point(v2(a)));
    let end = end.unwrap_or_else(|| sk.add_point(v2(p)));
    if let Ok(line) = sk.add_line_between(start, end) {
        match infer {
            Some(super::SkCon::Horizontal) => {
                let _ = sk.add_constraint(ConstraintKind::Horizontal { a: line, b: None });
            }
            Some(super::SkCon::Vertical) => {
                let _ = sk.add_constraint(ConstraintKind::Vertical { a: line, b: None });
            }
            _ => {}
        }
    }
    end
}

/// Center point circle (on existing center point `from`, else at `a`)
/// through `p`, or a corner / center point rectangle from `a` to `p`.
pub fn sketch_two_click(sk: &mut noshape_sketch::Sketch, tool: super::SkTool, from: Option<noshape_sketch::EntityId>, a: [f64; 2], p: [f64; 2]) {
    match tool {
        super::SkTool::Circle => {
            let r = ((p[0] - a[0]).powi(2) + (p[1] - a[1]).powi(2)).sqrt();
            if r > 1e-6 {
                match from {
                    Some(c) => {
                        let _ = sk.add_circle_at(c, r);
                    }
                    None => {
                        sk.center_circle(v2(a), r);
                    }
                }
            }
        }
        super::SkTool::CornerRect => {
            sk.corner_rectangle(v2(a), v2(p));
        }
        _ => {
            sk.center_rectangle(v2(a), v2(p));
        }
    }
}

/// The spline through the clicked points (repeats dropped); false with
/// fewer than two.
pub fn sketch_spline(sk: &mut noshape_sketch::Sketch, pts: &[[f64; 2]]) -> bool {
    let mut pts = pts.to_vec();
    pts.dedup_by(|a, b| ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt() < 1e-6);
    if pts.len() < 2 {
        return false;
    }
    let p: Vec<noshape_sketch::DVec2> = pts.iter().map(|p| v2(*p)).collect();
    let _ = sk.add_fit_spline(&p);
    true
}

/// Trim: a point is deleted, a curve trimmed at `c`.
pub fn sketch_trim(sk: &mut noshape_sketch::Sketch, id: noshape_sketch::EntityId, c: [f64; 2]) {
    if matches!(sk.entity(id).map(|e| &e.geometry), Some(noshape_sketch::Geometry::Point { .. })) {
        sk.remove_entity(id);
    } else {
        let _ = sk.trim(id, v2(c));
    }
}

// ------------------------------------------------------------ inspection items

/// Inspection item: annotation `id`'s number (None removes it).
pub fn set_inspection(s: &mut Sheet, id: u64, n: Option<u32>) {
    if let Some(a) = s.annotations.iter_mut().find(|a| a.id == id) {
        a.inspection = n;
        if n.is_none() {
            (a.inspection_shape, a.inspection_chars, a.inspection_height) = (None, None, None);
        }
    }
}

/// Drag an inspection item onto another annotation: the number moves with
/// its shape, size and text height.
pub fn move_inspection(s: &mut Sheet, from: u64, to: u64) {
    let Some(a) = s.annotations.iter_mut().find(|a| a.id == from) else { return };
    let moved = (a.inspection.take(), a.inspection_shape.take(), a.inspection_chars.take(), a.inspection_height.take());
    if let Some(b) = s.annotations.iter_mut().find(|a| a.id == to) {
        (b.inspection, b.inspection_shape, b.inspection_chars, b.inspection_height) = moved;
    }
}

/// A Drawing properties panel edit: with ☑ Lock drawing properties on
/// before and after, nothing but the lock changes; the drawing's metric flag
/// follows the chosen units.
pub fn set_drawing_props(d: &mut Drawing, f: impl FnOnce(&mut DrawingProps)) {
    let before = d.props.clone();
    f(&mut d.props);
    if before.locked && d.props.locked {
        d.props = before;
        return;
    }
    // Choosing other units resets the precision to theirs (live2 drawprops-1119: Inches fractional and Feet and inches
    // 1/256, Millimeters 0.12), unless the same change set one.
    let unit_of = |p: &DrawingProps| p.units.unwrap_or(if d.units_mm { DimUnits::Millimeter } else { DimUnits::Inch });
    if let Some(u) = d.props.units
        && u != unit_of(&before)
        && d.props.precision == before.precision
    {
        d.props.precision = Some(noshape_model::drawing::format::units_switch_precision(u));
        if d.props.tolerance_precision == before.tolerance_precision {
            d.props.tolerance_precision = Some(noshape_model::drawing::format::units_switch_tolerance_precision(u));
        }
        // The chamfer dimension keeps its own length precision (live2 drawprops-1119: 5/8 X 45.0°, 15.000 X 45.0°).
        if d.props.chamfer_length_precision.is_none() {
            d.props.chamfer_length_precision = Some(noshape_model::drawing::format::default_digits(unit_of(&before)) as u8);
        }
    }
    if let Some(u) = d.props.units {
        d.units_mm = !u.imperial();
    }
}

impl SheetPick<'_> {
    /// Auxiliary view: the fold line under the pointer for the dialog's
    /// mode (0 Normal: a straight model edge; 1 In line: a sheet sketch line
    /// or a centerline annotation; 2 Axis: a hole's axis seen side-on, the
    /// view looking down it): (view, edge direction on the sheet, anchor in
    /// view coordinates).
    pub fn aux_pick(&self, mode: u8) -> Option<(ViewId, [f64; 2], [f64; 2])> {
        let c = self.cursor;
        let sheet = self.drawing.sheets.get(self.sheet)?;
        match mode {
            1 => {
                let tol = self.tol_mm(6.0);
                let sk = &sheet.sketch.sketch;
                let sketch_line = sk.entities().find_map(|e| {
                    let noshape_sketch::Geometry::Line { start, end } = e.geometry else { return None };
                    let (a, b) = (sk.point(start)?, sk.point(end)?);
                    let (a, b) = ([a.x, a.y], [b.x, b.y]);
                    (views::dist_to_segment(c, a, b) < tol).then_some((a, b))
                });
                let (sa, sb) = sketch_line.or_else(|| {
                    sheet.annotations.iter().find_map(|a| {
                        let AnnotationKind::Centerline { view, a: pa, b: pb, .. } = &a.kind else { return None };
                        let pl = self.placement(*view)?;
                        let (sa, sb) = (pl.to_sheet(*pa), pl.to_sheet(*pb));
                        (views::dist_to_segment(c, sa, sb) < tol).then_some((sa, sb))
                    })
                })?;
                let mid = [(sa[0] + sb[0]) / 2.0, (sa[1] + sb[1]) / 2.0];
                let v = self.view_at(mid)?;
                let pl = self.placement(v)?;
                Some((v, norm(sub(sb, sa)), pl.to_view(mid)))
            }
            2 => {
                let v = self.view_at(c)?;
                let pl = self.placement(v)?;
                let g = self.geoms.get(&v)?;
                let vp = pl.to_view(c);
                let tol = self.tol_mm(8.0) / (pl.scale * 1000.0);
                let axis = g
                    .axes
                    .iter()
                    .copied()
                    .filter(|a| views::dist_to_segment(vp, a[0], a[1]) < tol)
                    .min_by(|a, b| views::dist_to_segment(vp, a[0], a[1]).total_cmp(&views::dist_to_segment(vp, b[0], b[1])))
                    .or_else(|| match self.line_pick() {
                        Some(Pick::Line { a, b }) => Some([a.p, b.p]),
                        _ => None,
                    })?;
                let (sa, sb) = (pl.to_sheet(axis[0]), pl.to_sheet(axis[1]));
                let d = norm(sub(sb, sa));
                Some((v, [-d[1], d[0]], [(axis[0][0] + axis[1][0]) / 2.0, (axis[0][1] + axis[1][1]) / 2.0]))
            }
            _ => self.aux_edge(),
        }
    }
}

impl SheetPick<'_> {
    /// Datum tool's first click on a GD&T frame edge or a dimension's lines
    /// (the red crosshair): the point on the line and where it is.
    pub fn datum_attach_at(&self, c: [f64; 2]) -> Option<([f64; 2], DatumOn)> {
        // Help datum (drawing.md A31): GD&T frames, dimensions and hole
        // callouts, not radius / diameter dimensions that are or could
        // become foreshortened (those in detail and cropped views, where
        // they are placed foreshortened; help D15).
        let sheet = self.current_sheet();
        let may_foreshorten = |a: &Annotation| {
            matches!(a.kind, AnnotationKind::RadialDimension { .. })
                && a.kind.view().and_then(|v| sheet.view(v)).is_some_and(|v| matches!(v.kind, noshape_model::drawing::ViewKind::Detail { .. }) || v.crop.is_some())
        };
        self.attach_at(c, self.tol_mm(5.0), &|a: &Annotation| {
            matches!(a.kind, AnnotationKind::Gdt { .. } | AnnotationKind::HoleCallout { .. }) || (a.kind.is_dimension() && !matches!(a.kind, AnnotationKind::ForeshortenedRadial { .. } | AnnotationKind::ForeshortenedDiameter { .. }) && !may_foreshorten(a))
        })
    }

    /// The Callout tool's first click on a dimension (help callout_balloon:
    /// linear and angular dimensions): the dimension under the pointer (its
    /// lines or text; the nearest point of its lines), else the nearest
    /// dimension line.
    pub fn dimension_attach_at(&self, c: [f64; 2]) -> Option<([f64; 2], DatumOn)> {
        let tol = self.tol_mm(5.0);
        let b = self.built?;
        if let Some(noshape_model::drawing::build::PickTarget::Annotation(id)) = b.hit(c, tol).and_then(|h| b.picks.get(h as usize)) {
            let id = *id;
            if let Some(x) = self.attach_at(c, f64::INFINITY, &|a: &Annotation| a.id == id && a.kind.is_dimension()) {
                return Some(x);
            }
        }
        self.attach_at(c, tol, &|a: &Annotation| a.kind.is_dimension())
    }

    /// [`Self::dimension_attach_at`] as the callout's anchor (in the
    /// dimension's view) and where it sits.
    pub fn dimension_anchor(&self, c: [f64; 2]) -> Option<(PickedPoint, DatumOn)> {
        let (q, on) = self.dimension_attach_at(c)?;
        let view = self.drawing.sheets.get(self.sheet)?.annotations.iter().find(|a| a.id == on.ann)?.kind.view()?;
        Some((PickedPoint { view, p: self.placement(view)?.to_view(q), r: None }, on))
    }

    /// The point of an annotation's drawn lines nearest `c` (within `tol`),
    /// on annotations `ok` accepts.
    fn attach_at(&self, c: [f64; 2], tol: f64, ok: &dyn Fn(&Annotation) -> bool) -> Option<([f64; 2], DatumOn)> {
        let b = self.built?;
        let sheet = self.drawing.sheets.get(self.sheet)?;
        let mut best: Option<(f64, [f64; 2], DatumOn)> = None;
        let mut count: std::collections::HashMap<u64, u32> = Default::default();
        for l in &b.geometry.lines {
            let Some(noshape_model::drawing::build::PickTarget::Annotation(id)) = b.picks.get(l.pick as usize) else { continue };
            let line = *count.entry(*id).and_modify(|n| *n += 1).or_insert(0);
            if !sheet.annotations.iter().find(|a| a.id == *id).is_some_and(ok) {
                continue;
            }
            let n = l.points.len();
            for seg in 0..if l.closed && n > 2 { n } else { n.saturating_sub(1) } {
                let (w0, w1) = (l.points[seg], l.points[(seg + 1) % n]);
                let d = sub(w1, w0);
                let dd = (d[0] * d[0] + d[1] * d[1]).max(1e-12);
                let t = (((c[0] - w0[0]) * d[0] + (c[1] - w0[1]) * d[1]) / dd).clamp(0.0, 1.0);
                let q = [w0[0] + d[0] * t, w0[1] + d[1] * t];
                let dist = len(sub(c, q));
                if dist < tol && best.as_ref().is_none_or(|b| dist < b.0) {
                    best = Some((dist, q, DatumOn { ann: *id, line, seg: seg as u32, t }));
                }
            }
        }
        best.map(|(_, q, o)| (q, o))
    }
}

/// The views a Delete of `sel` removes (a label's, an indicator's, a cutting line's or a detail circle's is its view's: live u-944).
pub fn deleted_views(sel: &[super::Sel]) -> Vec<ViewId> {
    use super::Sel;
    sel.iter().filter_map(|x| match x {
        Sel::View(v) | Sel::ViewLabel(v) | Sel::AuxIndicator(v) | Sel::CutLine(v) | Sel::DetailCircle(v) => Some(*v),
        _ => None,
    }).collect()
}

/// Delete: the selected views (with their labels and indicators),
/// annotations (callouts grouped with them; a datum from the model is only
/// hidden), tables, sketch entities, hatches, images, view breaks and
/// automatic centermarks.
pub fn delete_selection(s: &mut Sheet, sel: &[super::Sel]) {
    use super::Sel;
    // Breaks first (indices shift when removed).
    let mut breaks: Vec<(ViewId, usize)> = sel.iter().filter_map(|x| if let Sel::Break(v, i) = x { Some((*v, *i)) } else { None }).collect();
    breaks.sort_by_key(|b| std::cmp::Reverse(b.1));
    for (v, i) in breaks {
        if let Some(v) = s.view_mut(v)
            && i < v.breaks.len()
        {
            v.breaks.remove(i);
        }
    }
    for x in sel {
        match x {
            // A label's Delete is its view's (live u-944: the view menu).
            Sel::View(v) | Sel::ViewLabel(v) | Sel::AuxIndicator(v) | Sel::CutLine(v) | Sel::DetailCircle(v) => s.remove_view(*v),
            // Callouts grouped with the annotation go with it.
            // A datum from the model is hidden, not removed (MBD status › Show).
            Sel::Annotation(a) if s.annotations.iter().any(|n| n.id == *a && n.model.is_some()) => {
                if let Some(m) = s.annotations.iter_mut().find(|n| n.id == *a).and_then(|n| n.model.as_mut()) {
                    m.hidden = true;
                }
            }
            // So do callouts on it (help callout_balloon).
            Sel::Annotation(a) => s.annotations.retain(|n| {
                n.id != *a && n.group != Some(*a) && !matches!(n.kind, AnnotationKind::RevisionCallout { group: Some(g), .. } if g == *a) && !matches!(&n.kind, AnnotationKind::Balloon { callout, .. } if callout.on.is_some_and(|o| o.ann == *a))
            }),
            Sel::Table(t) => s.tables.retain(|n| n.id != *t),
            // A hole table's tag axis isn't deleted on its own (live: no Delete in its menu).
            // (An edge alone isn't deleted, nor its view.)
            Sel::HoleAxis(_) | Sel::Edge(..) => {}
            Sel::Sketch(e) => {
                s.sketch.sketch.remove_entity(noshape_sketch::EntityId(*e));
            }
            Sel::Hatch(h) => s.sketch.hatches.retain(|x| x.id != *h),
            Sel::Image(i) => s.images.retain(|x| x.id != *i),
            // Nor an automatic centermark (live dr443-centermark-delete-undo: Delete changes nothing; its menu has none).
            Sel::AutoCentermark(..) => {}
            Sel::Break(..) => {}
            // A format line: left out while the template draws it.
            Sel::FormatLine(k) => s.edit_format_line(*k, |e| e.deleted = true),
        }
    }
    let _ = s.sketch.sketch.solve();
}

/// The closed loop of sheet sketch `sk` whose curve passes within `tol` of `p` (sheet mm): its outline, the smallest
/// such loop (Crop / Detail view picking an existing closed profile: live 1404, the curve is picked, not its inside).
pub fn closed_loop_through(sk: &noshape_sketch::Sketch, p: [f64; 2], tol: f64) -> Option<Vec<[f64; 2]>> {
    closed_loop_curves_through(sk, p, tol).map(|(outline, _)| outline)
}

/// [`closed_loop_through`] with the sketch curves bounding the loop (a view made from it takes them off the sheet:
/// live2 drw-crop-existing-profile, drw-detail-existing-profile).
pub fn closed_loop_curves_through(sk: &noshape_sketch::Sketch, p: [f64; 2], tol: f64) -> Option<(Vec<[f64; 2]>, Vec<noshape_sketch::EntityId>)> {
    let near = |pts: &[noshape_sketch::DVec2]| pts.windows(2).any(|w| super::jog::seg_dist(p, [w[0].x, w[0].y], [w[1].x, w[1].y]) <= tol);
    let regions = sk.regions();
    regions
        .iter()
        .flat_map(|r| std::iter::once(&r.outer).chain(r.holes.iter()))
        .map(|l| (l.signed_area().abs(), l.tessellate(0.05), l))
        .filter(|(_, pts, _)| near(pts))
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, pts, l)| (pts.into_iter().map(|q| [q.x, q.y]).collect(), l.sources.iter().map(|s| s.entity).collect()))
}

#[cfg(test)]
mod title_field_tests {
    use noshape_model::drawing::build::{PickTarget, render_sheet};
    use noshape_model::drawing::views::{Sources, ViewCache};
    use noshape_model::drawing::*;

    /// A title block field made a note (S18): the value moves into the
    /// note, setting the field edits the note, the format no longer draws or
    /// picks the field, and the note stays pickable with the formats locked.
    #[test]
    fn title_field_becomes_a_note() {
        let mut d = Drawing::default();
        super::set_title_field(&mut d.sheets[0], "Title", "BRACKET");
        let (sources, cache) = (Sources::new(), ViewCache::new());
        let b = render_sheet(&d, 0, &sources, &cache, false).unwrap();
        let (pick, cell) = *b.title_cells.iter().find(|(p, _)| b.picks[*p as usize] == PickTarget::TitleField("Title".into())).unwrap();
        let h = b.geometry.texts.iter().find(|t| t.pick == pick).unwrap().height;
        let id = super::promote_title_field(&mut d.sheets[0], "Title", cell, h);
        assert_eq!(super::promote_title_field(&mut d.sheets[0], "Title", cell, h), id, "made once");
        assert_eq!(d.sheets[0].title_field("Title"), Some("BRACKET"));
        assert!(d.sheets[0].title_block.fields.iter().any(|(k, v)| k == "Title" && v.is_empty()));
        super::set_title_field(&mut d.sheets[0], "Title", "PLATE");
        assert!(matches!(&d.sheets[0].annotations[0].kind, AnnotationKind::Note { text, .. } if text == "PLATE"));
        d.props.formats_locked = true;
        let b = render_sheet(&d, 0, &sources, &cache, false).unwrap();
        assert!(!b.picks.contains(&PickTarget::TitleField("Title".into())), "no field pick");
        let texts: Vec<&str> = b.geometry.texts.iter().filter(|t| t.text == "PLATE").map(|t| t.text.as_str()).collect();
        assert_eq!(texts.len(), 1, "drawn once, by the note");
        let note_pick = b.picks.iter().position(|p| *p == PickTarget::Annotation(id)).unwrap() as u32;
        assert!(b.geometry.texts.iter().any(|t| t.text == "PLATE" && t.pick == note_pick), "editable while locked");
        // Delete (the note gone): the field is empty.
        d.sheets[0].annotations.clear();
        assert_eq!(d.sheets[0].title_field("Title"), Some(""));
    }
}

#[cfg(test)]
mod edge_pair_tests {
    use super::*;

    /// Live drw-dims-1123 centerline.md: edge to edge on non-parallel edges gives their bisector; parallel edges the
    /// middle line.
    #[test]
    fn edge_to_edge_centerline_bisects_non_parallel_edges() {
        let (p, q) = edge_pair_centerline([0., 0.], [10., 0.], [0., 0.], [0., 10.]);
        let d = norm(sub(q, p));
        assert!((d[0] - d[1]).abs() < 1e-9 && d[0] > 0.0, "45° bisector: {p:?} {q:?}");
        assert!(p[0].abs() < 1e-9 && p[1].abs() < 1e-9, "from the corner: {p:?}");
        let (p, q) = edge_pair_centerline([0., 0.], [10., 0.], [10., 4.], [0., 4.]);
        assert!((p[1] - 2.0).abs() < 1e-9 && (q[1] - 2.0).abs() < 1e-9 && (q[0] - p[0]).abs() > 9.0, "the middle line: {p:?} {q:?}");
    }
}
