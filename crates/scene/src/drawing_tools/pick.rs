//! Drawing picking (slice 2): what lies under a sheet point, given the
//! built sheet and the view geometry. A borrowed view of the editor's
//! state, so the app's `DrawingEditor` and the headless drawing tools share
//! one implementation (moved from `crates/app/src/drawing_view.rs`,
//! `drawing_tools.rs`, `drawing_more.rs`, `drawing_smart.rs` and
//! `drawing_images.rs`).

use super::geom::{len, norm, sub};
use super::{DimTool, Pick, PickedPoint, Sel, TableTool, Tool};
use noshape_model::drawing::build::{BuiltSheet, PickTarget, ViewPlacement};
use noshape_model::drawing::views::{self, EdgeGeom, SnapKind, Sources, ViewGeometry};
use noshape_model::drawing::{AnnotationKind, Drawing, PointRef, Sheet, ViewId};
use std::collections::HashMap;
use std::sync::Arc;

/// How far (screen px) a view's snap point reaches with the Dimension tool (live2 feel/drawing.json D3: a vertex up to
/// 7 px and not at 9; behaviours "dsn"'s 10–13 px was more).
pub const SNAP_REACH_PX: f64 = 8.0;
/// A circle centre's reach (live2 batch 1, 11-18 16:15: lit at 9 px and not at 11, on the diagonal and from inside the
/// hole alike; 11-13 had 7 / 9).
pub const CENTER_SNAP_REACH_PX: f64 = 10.0;
/// A circle centerline click takes a circle's quadrant within this reach, else its top quadrant (live
/// drw-centerline-circle-3-point clicks on the quadrants; drw-dims-1123 a click off them).
pub const QUADRANT_CLICK_REACH_PX: f64 = 3.0;
/// The 2 point centerline's reach to a view's points (live2 ann-1118: lit 9 px from a vertex on the diagonal, not at 10).
pub const CENTERLINE_SNAP_REACH_PX: f64 = 9.5;

/// How far a view's box stands out from its geometry, per length of the geometry's longer side (live drwm-7 at 4.3
/// px/mm: Right 128 px wide framed 8 px out, Top 172 px 9, Isometric 212 px 12; drw-hover-1122: Front at 2:1, 343 px,
/// 19 px).
pub const VIEW_FRAME_PAD: f64 = 0.055;
/// The least height of a view's box, its geometry centred (live drwm-7: Front and Right of a 10 mm block both 76 px
/// tall at 4.3 px/mm, 17 px above and below).
pub const VIEW_FRAME_MIN_H_MM: f64 = 17.7;
/// How far past its box a view lights and takes a click in Select, in sheet mm (it scales with the zoom; live
/// drw-hover-1122: lit to 22-24 px out from a box drawn 19-19.5 px out at 4.3 px/mm; reach-px-1119: 13 px at 3.93
/// px/mm around a 1:1 view of the 40 mm block).
pub const VIEW_REACH_MM: f64 = 1.0;

/// A view's box (sheet mm, bottom-left and top-right) around its geometry's box `min`-`max`.
pub fn view_frame_box(min: [f64; 2], max: [f64; 2]) -> ([f64; 2], [f64; 2]) {
    let pad = VIEW_FRAME_PAD * (max[0] - min[0]).max(max[1] - min[1]);
    let (mut a, mut c) = ([min[0] - pad, min[1] - pad], [max[0] + pad, max[1] + pad]);
    if c[1] - a[1] < VIEW_FRAME_MIN_H_MM {
        let mid = (min[1] + max[1]) / 2.0;
        (a[1], c[1]) = (mid - VIEW_FRAME_MIN_H_MM / 2.0, mid + VIEW_FRAME_MIN_H_MM / 2.0);
    }
    (a, c)
}

/// Whether sheet point `s` is within a view's reach: its box and [`VIEW_REACH_MM`] past it.
pub fn in_view_reach(p: &ViewPlacement, s: [f64; 2]) -> bool {
    let (a, c) = view_frame_box(p.min, p.max);
    let r = VIEW_REACH_MM;
    s[0] >= a[0] - r && s[0] <= c[0] + r && s[1] >= a[1] - r && s[1] <= c[1] + r
}

/// The tools' pick reach (screen px): Graebert's PICKBOX, 7 at DPR 1 (live drawing-sysvars.json; getIntersected uses
/// it for every tool).
pub const PICKBOX_PX: f64 = 7.0;
/// A grip's reach (screen px): GRIPSIZE 6 (live drawing-sysvars.json, XeGrip.IsMouseOver).
pub const GRIPSIZE_PX: f64 = 6.0;

/// Select's hover reach (screen px) for a line, short of it (live drw-hover-1122: a centerline lights at 7 px, not 8;
/// D1: a dimension line at 6, not 8), and from a text's box (live2 feel/drawing.json D1).
pub const SELECT_LINE_REACH_PX: f64 = 8.0;
/// Select's hover reach (screen px) for a format line, short of it: the sheet border lights at 8 px, not 9 (live
/// drw-hover-1122).
pub const SELECT_FORMAT_REACH_PX: f64 = 9.0;
pub const SELECT_TEXT_REACH_PX: f64 = 9.0;
/// The Dimension tool lights a centerline 8 px off it, not 9 (live drw-hover-1122).
pub const TOOL_CENTERLINE_REACH_PX: f64 = 9.0;
/// Select's hover reach (screen px) from a note's leader: it lights the note at 8 px, not at 10 (live2 batch 1, 11-18
/// 16:15; 11-13 had 10 / 12).
pub const SELECT_LEADER_REACH_PX: f64 = 9.0;

/// The editor state picking reads.
#[derive(Clone, Copy)]
pub struct SheetPick<'a> {
    /// The drawing as committed.
    pub drawing: &'a Drawing,
    /// The drawing shown (a preview while one is open, else the drawing).
    pub display: &'a Drawing,
    pub sheet: usize,
    pub built: Option<&'a BuiltSheet>,
    pub geoms: &'a HashMap<ViewId, Arc<ViewGeometry>>,
    pub tool: &'a Tool,
    /// The hovered pick id.
    pub hover: Option<u32>,
    /// The pointer, in sheet millimeters.
    pub cursor: [f64; 2],
    /// Pixels per sheet millimeter.
    pub zoom: f64,
    /// Shift+Q: midpoints and quadrant points snap.
    pub snap_mid_quad: bool,
    pub selection: &'a [Sel],
    /// The views' model sources.
    pub sources: &'a Sources,
}

/// The smallest view rectangle containing `s` (with a margin in mm).
fn smallest_view(b: &BuiltSheet, s: [f64; 2], margin: f64) -> Option<&ViewPlacement> {
    smallest(b.placements.iter().filter(|p| p.contains(s, margin)))
}

fn smallest<'a>(views: impl Iterator<Item = &'a ViewPlacement>) -> Option<&'a ViewPlacement> {
    let area = |p: &ViewPlacement| (p.max[0] - p.min[0]) * (p.max[1] - p.min[1]);
    views.min_by(|a, c| area(a).total_cmp(&area(c)))
}

impl<'a> SheetPick<'a> {
    pub fn current_sheet(&self) -> &'a Sheet {
        let d = self.display;
        &d.sheets[self.sheet.min(d.sheets.len().saturating_sub(1))]
    }

    /// Sheet millimeters of `px` screen pixels.
    pub fn tol_mm(&self, px: f64) -> f64 {
        px / self.zoom
    }

    /// The pick the active tool highlights under the cursor.
    /// Select: the note (or callout) whose leader runs within [`SELECT_LEADER_REACH_PX`] of the pointer.
    fn leader_reach(&self) -> Option<u32> {
        let r = self.tol_mm(SELECT_LEADER_REACH_PX);
        let id = match super::annotation_edit::leader_hit(self.built, &self.current_sheet().annotations, self.cursor, r, r)? {
            super::LeaderHit::Stroke { id, .. } | super::LeaderHit::Node { id, .. } | super::LeaderHit::Bend { id, .. } => id,
        };
        self.built?.picks.iter().position(|t| matches!(t, PickTarget::Annotation(a) if *a == id)).map(|i| i as u32)
    }

    pub fn hover_at(&self) -> Option<u32> {
        let tol = self.tol_mm(PICKBOX_PX);
        // Select: lines light within SELECT_LINE_REACH_PX, a text within 8 px of its box (not at 10), a format line
        // within SELECT_FORMAT_REACH_PX; the tools keep their own reach.
        let hover = match self.tool {
            Tool::Select => self
                .built
                .and_then(|b| b.hit_reach(self.cursor, self.tol_mm(SELECT_LINE_REACH_PX), self.tol_mm(SELECT_TEXT_REACH_PX)))
                .map(|h| self.centerline_on_edge(h).or_else(|| self.centermark_of_edge(h)).unwrap_or(h))
                .or_else(|| self.leader_reach())
                .or_else(|| self.built?.hit_where(self.cursor, self.tol_mm(SELECT_FORMAT_REACH_PX), &|t| matches!(t, PickTarget::FormatLine(_)))),
            _ => self.built.and_then(|b| b.hit(self.cursor, tol)),
        };
        let on_edge = hover.and_then(|h| self.built?.picks.get(h as usize)).is_none_or(|t| matches!(t, PickTarget::Edge { .. }));
        let hover = if on_edge && matches!(self.tool, Tool::Select) { self.dimension_over_edges().or(hover) } else { hover };
        // Tools that take only view edges (or sketch geometry) look for those
        // under whatever else is on top (an annotation, a centerline).
        let edges_only = |also_sketch: bool| self.built.and_then(|b| b.hit_where(self.cursor, tol, &|t: &PickTarget| matches!(t, PickTarget::Edge { .. }) || (also_sketch && matches!(t, PickTarget::SketchEntity(_)))));
        // Live2 feel/drawing.json (tables_live2_1013 centerlines): Centermark lights a circle (an ellipse in an
        // isometric view too) from 6 px and never a straight edge; Edge to edge centerline an edge from 6 px.
        let reach6 = self.tol_mm(6.0);
        let is_circle = |t: &PickTarget| matches!(t, PickTarget::Edge { view, edge } if matches!(self.edge_geom(*view, *edge), Some(EdgeGeom::Circle { .. })));
        let hover = match self.tool {
            Tool::Centermark => self.built.and_then(|b| b.hit_where(self.cursor, reach6, &is_circle)).or(hover.filter(|h| self.built.and_then(|b| b.picks.get(*h as usize)).is_some_and(|t| !matches!(t, PickTarget::Edge { .. })))),
            Tool::EdgeCenterline { .. } => self.built.and_then(|b| b.hit_where(self.cursor, reach6, &|t: &PickTarget| matches!(t, PickTarget::Edge { .. }))).or(hover),
            Tool::Dimension { kind: DimTool::Point2, .. } => hover,
            // Once a callout's anchor or a detail's centre is placed nothing under the pointer lights (live workflows-1123
            // 09 s6, 10 s15/s17).
            Tool::Balloon { anchor: Some(_) } | Tool::Detail { center: Some(_), .. } => None,
            // The smart dimension also takes a centerline, lit within 8 px (live drw-hover-1122), the nearer of the two.
            Tool::Dimension { kind: DimTool::Linear, .. } => {
                let near = |reach: f64, accept: &dyn Fn(&PickTarget) -> bool| self.built.and_then(|b| b.nearest_where(self.cursor, accept)).filter(|(_, d)| *d < reach);
                let edge = near(tol, &|t: &PickTarget| matches!(t, PickTarget::Edge { .. } | PickTarget::SketchEntity(_)));
                let line = near(self.tol_mm(TOOL_CENTERLINE_REACH_PX), &|t: &PickTarget| self.is_centerline(t));
                match (edge, line) {
                    (Some(e), Some(l)) => Some(if l.1 < e.1 { l.0 } else { e.0 }),
                    (e, l) => e.or(l).map(|(k, _)| k).or(hover),
                }
            }
            // Hole callout lights a hole's circle (live drw-dims-1123 hole-callout.md), nothing else.
            Tool::HoleCallout { circle: None } => self.built.and_then(|b| b.hit_where(self.cursor, tol, &|t: &PickTarget| self.is_hole_edge(t))),
            Tool::Sketch { .. } | Tool::Constrain { .. } => edges_only(true).or(hover),
            Tool::Dimension { .. } | Tool::Auxiliary { .. } | Tool::Centerline { .. } | Tool::CircleCenterline { .. } | Tool::VirtualSharp { .. } | Tool::Balloon { .. } | Tool::Ordinate { .. } | Tool::Note | Tool::Datum { anchor: None } => edges_only(false).or(hover),
            // A surface finish symbol stands on the edge under it (live A45);
            // both it and a geometric tolerance also take a dimension (live
            // request 1624), under whatever else is on top.
            Tool::SurfaceFinish | Tool::Gdt => {
                let sheet = self.current_sheet();
                let is_dim = |id: &u64| sheet.annotations.iter().any(|a| a.id == *id && a.kind.is_dimension());
                self.built.and_then(|b| b.hit_where(self.cursor, tol, &|t: &PickTarget| matches!(t, PickTarget::Edge { .. }) || matches!(t, PickTarget::Annotation(id) if is_dim(id)))).or(hover)
            }
            _ => hover,
        };
        let hover = match (self.tool, hover) {
            // A thread line nearer than the edge: it is highlighted instead
            // (the tool's overlay).
            (Tool::Dimension { .. }, Some(h)) if self.thread_line_near(Some(h)).is_some() => None,
            // 2 point linear takes points only: no edge highlight.
            (Tool::Dimension { kind: DimTool::Point2, .. }, _) => None,
            // The smart dimension also dimensions drawing sketch geometry (SK7).
            (Tool::Dimension { kind: DimTool::Linear, .. }, Some(h)) => match self.built.and_then(|b| b.picks.get(h as usize)) {
                Some(PickTarget::Edge { .. } | PickTarget::SketchEntity(_)) => Some(h),
                Some(t) if self.is_centerline(t) => Some(h),
                _ => None,
            },
            // Radial and diameter also take a centermark (help D13); diameter a cylinder's silhouette (live drw-dims-1123
            // diameter.md, help D15).
            (Tool::Dimension { kind: kind @ (DimTool::Radius | DimTool::Diameter), .. }, Some(h)) => match self.built.and_then(|b| b.picks.get(h as usize)) {
                Some(PickTarget::Edge { view, edge }) => match self.edge_geom(*view, *edge) {
                    Some(EdgeGeom::Circle { .. }) => Some(h),
                    Some(EdgeGeom::Line { a, b }) if *kind == DimTool::Diameter && self.silhouette_axis_offset(*view, a, b).is_some() => Some(h),
                    None if *kind == DimTool::Diameter
                        && matches!(self.silhouette_line_of(h), Some(Pick::Line { a, b }) if self.silhouette_axis_offset(a.view, a.p, b.p).is_some()) =>
                    {
                        Some(h)
                    }
                    _ => None,
                },
                Some(PickTarget::Annotation(id)) if self.current_sheet().annotations.iter().any(|a| a.id == *id && matches!(a.kind, AnnotationKind::Centermark { .. })) => Some(h),
                _ => None,
            },
            // Invalid picks don't light (live drw-dims-1123): circles in Angular, a parallel or repeated 2nd line there,
            // a non-parallel 2nd line in Line to line.
            (Tool::Dimension { kind: kind @ (DimTool::Angle | DimTool::LineLine), picks }, Some(h)) => match self.built.and_then(|b| b.picks.get(h as usize)) {
                Some(PickTarget::Edge { view, edge }) => match (self.edge_geom(*view, *edge), picks.first()) {
                    (Some(EdgeGeom::Line { a, b }), Some(Pick::Line { a: a1, b: b1 })) => {
                        let (u, v) = (norm(sub(b1.p, a1.p)), norm(sub(b, a)));
                        let cross = (u[0] * v[1] - u[1] * v[0]).abs();
                        let repeated = len(sub(a, a1.p)).min(len(sub(a, b1.p))) < 1e-9 && len(sub(b, a1.p)).min(len(sub(b, b1.p))) < 1e-9;
                        let fits = a1.view == *view && !repeated && if *kind == DimTool::Angle { cross >= 1e-6 } else { cross < 1e-6 };
                        fits.then_some(h)
                    }
                    (Some(EdgeGeom::Line { .. } | EdgeGeom::Circle { face_on: false, .. }), _) => Some(h),
                    _ => None,
                },
                _ => None,
            },
            // Dimension-like tools (and the surface finish symbol) only care
            // about view edges.
            // A note's leader attaches to a view edge too, and a datum's triangle (lit orange, live2 ann-1118).
            (Tool::Dimension { .. } | Tool::Auxiliary { .. } | Tool::Centermark | Tool::Centerline { .. } | Tool::CircleCenterline { .. } | Tool::EdgeCenterline { .. } | Tool::VirtualSharp { .. } | Tool::Balloon { .. } | Tool::Ordinate { .. } | Tool::Note | Tool::Datum { anchor: None }, Some(h)) => match self.built.and_then(|b| b.picks.get(h as usize)) {
                Some(PickTarget::Edge { .. }) => Some(h),
                _ => None,
            },
            (Tool::HoleCallout { circle: None }, h) => h,
            // Geometric tolerance (help A41) and surface finish (live request
            // 1624): a dimension they attach to, or a view edge.
            (Tool::Gdt | Tool::SurfaceFinish, Some(h)) => match self.built.and_then(|b| b.picks.get(h as usize)) {
                Some(PickTarget::Edge { .. }) => Some(h),
                Some(PickTarget::Annotation(id)) if self.current_sheet().annotations.iter().any(|a| a.id == *id && a.kind.is_dimension()) => Some(h),
                _ => None,
            },
            // Sketch tools and constraints: sketch geometry and view edges.
            (Tool::Sketch { .. } | Tool::Constrain { .. }, Some(h)) => match self.built.and_then(|b| b.picks.get(h as usize)) {
                Some(PickTarget::Edge { .. } | PickTarget::SketchEntity(_)) => Some(h),
                _ => None,
            },
            (
                Tool::Select
                | Tool::Projected { parent: None }
                | Tool::Section { parent: None, .. }
                | Tool::BrokenOut { parent: None, .. }
                | Tool::CropPoly { parent: None, .. }
                | Tool::Detail { parent: None, .. }
                | Tool::JoggedSection { parent: None, .. }
                | Tool::AlignedSection { parent: None, .. }
                | Tool::Crop { parent: None, .. }
                | Tool::Break { parent: None, .. }
                | Tool::Table { kind: TableTool::Bom | TableTool::Hole | TableTool::CutList, view: None, .. },
                h,
            ) => h,
            _ => None,
        };
        // In select mode, hovering anywhere inside a view highlights it.
        match (hover, self.tool, self.built) {
            (None, Tool::Select, Some(b)) => self.view_under(self.cursor).and_then(|p| b.picks.iter().position(|t| *t == PickTarget::View(p.id))).map(|i| i as u32),
            (h, _, _) => h,
        }
    }

    /// A centerline lit where it runs on a view's edge: the edge instead, which stands for its view in Select (live2
    /// feel/drawing.json D2: a centerline over a view edge, the click takes the view; 3 px inside the view, the
    /// centerline). On the edge: no farther from the pointer than the centerline, give or take a pixel.
    fn centerline_on_edge(&self, h: u32) -> Option<u32> {
        let b = self.built?;
        let PickTarget::Annotation(id) = b.picks.get(h as usize)? else { return None };
        let a = self.current_sheet().annotations.iter().find(|a| a.id == *id)?;
        if !matches!(a.kind, AnnotationKind::Centerline { .. } | AnnotationKind::CircleCenterline { .. }) {
            return None;
        }
        let (_, dc) = b.nearest_where(self.cursor, &|t: &PickTarget| *t == PickTarget::Annotation(*id))?;
        let (edge, de) = b.nearest_where(self.cursor, &|t: &PickTarget| matches!(t, PickTarget::Edge { .. }))?;
        (de <= dc + self.tol_mm(1.0)).then_some(edge)
    }

    /// The centre mark of the circle edge `h` is (live2 drw-centermark: hovering or clicking a hole lights and takes
    /// its centre mark; a press on it still drags the view): a Single mark on it first, else the view's own.
    pub fn centermark_of_edge(&self, h: u32) -> Option<u32> {
        use noshape_model::drawing::build::{centermark_key, same_centre};
        let b = self.built?;
        let PickTarget::Edge { view, edge } = b.picks.get(h as usize)? else { return None };
        let Some(EdgeGeom::Circle { center, .. }) = self.edge_geom(*view, *edge) else { return None };
        let key = centermark_key(center);
        let sheet = self.current_sheet();
        let single = |t: &PickTarget| match t {
            PickTarget::Annotation(id) => sheet.annotations.iter().any(|a| a.id == *id && matches!(&a.kind, AnnotationKind::Centermark { view: v, center: c, .. } if v == view && same_centre(centermark_key(*c), key))),
            _ => false,
        };
        let auto = |t: &PickTarget| matches!(t, PickTarget::AutoCentermark { view: v, center: c } if v == view && same_centre(*c, key));
        b.picks.iter().position(single).or_else(|| b.picks.iter().position(auto)).map(|i| i as u32)
    }

    /// Pick ids of `view`'s circle edges round the centre mark key `key` (the hole a centre mark marks).
    pub fn centermark_circle_picks(&self, view: ViewId, key: [i64; 2]) -> Vec<u32> {
        use noshape_model::drawing::build::{centermark_key, same_centre};
        let Some(b) = self.built else { return Vec::new() };
        let round = |v: ViewId, e: u32| matches!(self.edge_geom(v, e), Some(EdgeGeom::Circle { center, .. }) if same_centre(centermark_key(center), key));
        b.picks.iter().enumerate().filter(|(_, t)| matches!(t, PickTarget::Edge { view: v, edge } if *v == view && round(*v, *edge))).map(|(i, _)| i as u32).collect()
    }

    /// The dimension that wins over the view's edges under the pointer: the nearest with a line within the pickbox, its
    /// extension lines counted from the points it measures, over the gap (live2 drawing/extoveredge.json: hover, click
    /// and right-click alike, on the corner itself, to 6 px past it, not 7).
    fn dimension_over_edges(&self) -> Option<u32> {
        /// mm on the sheet: longer than the gap (1/16 in) an extension line leaves at its point.
        const GAP: f64 = 2.5;
        let b = self.built?;
        let sheet = self.current_sheet();
        let reach = self.tol_mm(PICKBOX_PX);
        let dimension = |id: u64| sheet.annotations.iter().find(|a| a.id == id).is_some_and(|a| matches!(a.kind, AnnotationKind::OrdinateDimension { .. } | AnnotationKind::OrdinateGroup { .. } | AnnotationKind::RadialDimension { .. } | AnnotationKind::AngularDimension { .. }) || self.dimension_frame(a).is_some());
        let dims: Vec<(u32, u64)> = b.picks.iter().enumerate().filter_map(|(i, t)| match t {
            PickTarget::Annotation(id) if dimension(*id) => Some((i as u32, *id)),
            _ => None,
        }).collect();
        if dims.is_empty() {
            return None;
        }
        let mut best = b.nearest_where(self.cursor, &|t| matches!(t, PickTarget::Annotation(id) if dims.iter().any(|d| d.1 == *id)));
        for (pick, id) in dims {
            let points = self.resolved_annotation(id).map(|a| self.attach_points(&a)).unwrap_or_default();
            for (_, p) in points.into_iter().filter(|(_, p)| len(sub(*p, self.cursor)) < reach + GAP) {
                let drawn = b.geometry.lines.iter().filter(|l| l.pick == pick).flat_map(|l| &l.points).copied();
                let Some(start) = drawn.min_by(|q, r| len(sub(*q, p)).total_cmp(&len(sub(*r, p)))).filter(|q| len(sub(*q, p)) <= GAP) else { continue };
                let d = views::dist_to_segment(self.cursor, p, start);
                if best.is_none_or(|(_, bd)| d < bd) {
                    best = Some((pick, d));
                }
            }
        }
        best.filter(|(_, d)| *d < reach).map(|(k, _)| k)
    }

    /// The view a Select press at `at` drags when it lands on a hole circle that lights its centre mark (live2
    /// drw-centermark t5: the circle is the view's geometry).
    pub fn hole_press_view(&self, at: [f64; 2]) -> Option<ViewId> {
        let b = self.built?;
        let e = b.hit_reach(at, self.tol_mm(SELECT_LINE_REACH_PX), self.tol_mm(SELECT_TEXT_REACH_PX))?;
        self.centermark_of_edge(e)?;
        b.picks.get(e as usize)?.view()
    }

    pub fn placement(&self, view: ViewId) -> Option<ViewPlacement> {
        self.built?.placement(view).copied()
    }

    /// A radial dimension's knee at the sheet point `c`: its distance
    /// outside the circle (sheet mm).
    pub fn radial_knee(&self, view: ViewId, center: [f64; 2], radius: f64, c: [f64; 2]) -> Option<f64> {
        let pl = self.placement(view)?;
        let cs = pl.to_sheet(center);
        Some(len(sub(c, cs)) - len(sub(pl.to_sheet([center[0] + radius, center[1]]), cs)))
    }

    /// The view under a sheet point (smallest containing view rectangle).
    /// The smallest view whose box holds sheet point `s` (no margin): a
    /// crop profile's view, not a neighbour whose corner snaps nearby.
    pub fn view_containing(&self, s: [f64; 2]) -> Option<ViewId> {
        smallest_view(self.built?, s, 0.0).map(|p| p.id)
    }

    pub fn view_at(&self, s: [f64; 2]) -> Option<ViewId> {
        if let Some(h) = self.hover
            && let Some(v) = self.sel_of_pick(h).and_then(|s| s.as_view())
        {
            return Some(v);
        }
        smallest_view(self.built?, s, 2.0).map(|p| p.id)
    }

    /// Pick ids belonging to a selection entry.
    pub fn picks_of(&self, sel: Sel) -> Vec<u32> {
        let Some(b) = self.built else { return vec![] };
        b.picks
            .iter()
            .enumerate()
            .filter(|(_, t)| match (sel, t) {
                (Sel::View(v), t) => t.view() == Some(v),
                (Sel::Annotation(a), PickTarget::Annotation(b) | PickTarget::Inspection(b)) => a == *b,
                (Sel::Table(a), PickTarget::Table(b)) | (Sel::HoleAxis(a), PickTarget::HoleAxis(b)) => a == *b,
                (Sel::Break(v, i), PickTarget::BreakLine { view, index }) => v == *view && i == *index,
                (Sel::Sketch(a), PickTarget::SketchEntity(b)) => a == *b,
                (Sel::Hatch(a), PickTarget::Hatch(b)) => a == *b,
                (Sel::Image(a), PickTarget::Image(b)) => a == *b,
                (Sel::AutoCentermark(v, c), PickTarget::AutoCentermark { view, center }) => v == *view && c == *center,
                (Sel::ViewLabel(v), PickTarget::ViewLabel(w)) | (Sel::AuxIndicator(v), PickTarget::AuxIndicator(w)) | (Sel::CutLine(v), PickTarget::SectionLine(w)) | (Sel::DetailCircle(v), PickTarget::DetailCircle(w)) => v == *w,
                (Sel::FormatLine(a), PickTarget::FormatLine(b)) => a == *b,
                (Sel::Edge(v, e), PickTarget::Edge { view, edge }) => v == *view && e == *edge,
                _ => false,
            })
            .map(|(i, _)| i as u32)
            .collect()
    }

    /// The selectable entity a pick id belongs to.
    pub fn sel_of_pick(&self, pick: u32) -> Option<Sel> {
        match self.built?.picks.get(pick as usize)? {
            PickTarget::Edge { view, edge } => Some(Sel::Edge(*view, *edge)),
            PickTarget::View(v) | PickTarget::BrokenOut { view: v, .. } => Some(Sel::View(*v)),
            PickTarget::Annotation(a) | PickTarget::Inspection(a) => Some(Sel::Annotation(*a)),
            PickTarget::Table(t) => Some(Sel::Table(*t)),
            PickTarget::HoleAxis(t) => Some(Sel::HoleAxis(*t)),
            PickTarget::BreakLine { view, index } => Some(Sel::Break(*view, *index)),
            PickTarget::SketchEntity(id) => Some(Sel::Sketch(*id)),
            PickTarget::Hatch(id) => Some(Sel::Hatch(*id)),
            PickTarget::Image(id) => Some(Sel::Image(*id)),
            PickTarget::AuxIndicator(v) => Some(Sel::AuxIndicator(*v)),
            PickTarget::SectionLine(v) => Some(Sel::CutLine(*v)),
            PickTarget::DetailCircle(v) => Some(Sel::DetailCircle(*v)),
            PickTarget::ViewLabel(v) => Some(Sel::ViewLabel(*v)),
            PickTarget::AutoCentermark { view, center } => Some(Sel::AutoCentermark(*view, *center)),
            PickTarget::FormatLine(k) => Some(Sel::FormatLine(*k)),
            _ => None,
        }
    }

    /// The image under a sheet point (topmost).
    pub fn image_at(&self, c: [f64; 2]) -> Option<u64> {
        self.current_sheet().images.iter().rev().find(|i| c[0] >= i.pos[0] && c[1] >= i.pos[1] && c[0] <= i.pos[0] + i.size[0] && c[1] <= i.pos[1] + i.size[1]).map(|i| i.id)
    }

    /// The entity under the cursor: the picked geometry/annotation, else the
    /// view whose rectangle contains the point.
    pub fn sel_at(&self, pick: Option<u32>, s: [f64; 2]) -> Option<Sel> {
        if let Some(sel) = pick.and_then(|p| self.sel_of_pick(p)) {
            return Some(sel);
        }
        // Inserted images (borderless images have no pickable lines).
        if let Some(id) = self.image_at(s) {
            return Some(Sel::Image(id));
        }
        self.view_under(s).map(|p| Sel::View(p.id))
    }

    /// The view a click at `s` off its geometry takes: one whose section cut face is there, over any view box
    /// behind it (live drw-aligned-section-edit), else the smallest view box holding it.
    fn view_under(&self, s: [f64; 2]) -> Option<&'a ViewPlacement> {
        let built = self.built?;
        smallest(built.placements.iter().filter(|p| p.contains(s, 0.0) && self.geoms.get(&p.id).is_some_and(|g| g.in_cut_face(p.to_view(s))))).or_else(|| smallest(built.placements.iter().filter(|p| in_view_reach(p, s))))
    }

    /// Snap point (vertex / circle center) of a view near a sheet point.
    pub fn snap_at(&self, s: [f64; 2]) -> Option<PickedPoint> {
        self.snap_at_with(s, self.snap_mid_quad && matches!(self.tool, Tool::Dimension { .. }))
    }

    /// [`Self::snap_at`], with edge midpoints and circle quadrants when
    /// `mid_quad` (Shift+Q while dimensioning; always for a placed
    /// dimension's grips, help D22).
    pub fn snap_at_with(&self, s: [f64; 2], mid_quad: bool) -> Option<PickedPoint> {
        let built = self.built?;
        let mut best: Option<(f64, PickedPoint)> = None;
        let reach = self.tol_mm(if matches!(self.tool, Tool::Centerline { .. }) { CENTERLINE_SNAP_REACH_PX } else { SNAP_REACH_PX });
        let center_reach = self.tol_mm(CENTER_SNAP_REACH_PX);
        for pl in &built.placements {
            if !pl.contains(s, center_reach.max(reach).max(3.0)) {
                continue;
            }
            let Some(g) = self.geoms.get(&pl.id) else { continue };
            let vp = pl.to_view(s);
            let tol = reach / (pl.scale * 1000.0);
            let center_tol = center_reach / (pl.scale * 1000.0);
            for sn in &g.snaps {
                let dv = len(sub(sn.p, vp));
                if dv > if sn.kind == SnapKind::Center { center_tol } else { tol } {
                    continue;
                }
                let d = dv * pl.scale * 1000.0;
                // Prefer vertices over centers at equal distance.
                let d = if sn.kind == SnapKind::Center { d + 0.01 } else { d };
                if best.as_ref().is_none_or(|(bd, _)| d < *bd) {
                    best = Some((d, PickedPoint { view: pl.id, p: sn.p, r: sn.point.clone() }));
                }
            }
            // Construction annotations: virtual sharps, circle centerline
            // centers and centerline ends (help A50) are snap points too.
            for a in self.current_sheet().annotations.iter().filter(|a| a.kind.view() == Some(pl.id)) {
                let slot = |s: u8| a.refs.iter().find(|r| r.slot == s).map(|r| r.point.clone());
                let cand: Vec<([f64; 2], Option<PointRef>)> = match &a.kind {
                    AnnotationKind::VirtualSharp { a1, b1, a2, b2, .. } => AnnotationKind::line_intersection(*a1, *b1, *a2, *b2).map(|x| (x, slot(4))).into_iter().collect(),
                    AnnotationKind::CircleCenterline { points, .. } => AnnotationKind::circle_centerline(points).map(|(cc, _)| (cc, None)).into_iter().collect(),
                    AnnotationKind::Centerline { a: pa, b: pb, .. } => vec![(*pa, slot(0)), (*pb, slot(1))],
                    _ => Vec::new(),
                };
                for (p, r) in cand {
                    let d = len(sub(p, vp)) * pl.scale * 1000.0;
                    if len(sub(p, vp)) <= tol && best.as_ref().is_none_or(|(bd, _)| d < *bd) {
                        best = Some((d, PickedPoint { view: pl.id, p, r }));
                    }
                }
            }
            // Shift+Q: edge midpoints and circle quadrant points.
            if mid_quad {
                for me in &g.model_edges {
                    let mut cand: Vec<([f64; 2], PointRef)> = Vec::new();
                    match me.geom {
                        EdgeGeom::Line { a, b } => cand.push(([(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5], PointRef::Midpoint { body: me.body.clone(), name: (*me.name).clone() })),
                        EdgeGeom::Circle { center, radius, face_on: true, mid, .. } => {
                            let closed = closed_circle(&me.ends);
                            if !closed {
                                cand.push((mid, PointRef::Midpoint { body: me.body.clone(), name: (*me.name).clone() }));
                            }
                            for k in 0..4u8 {
                                let a = f64::from(k) * std::f64::consts::FRAC_PI_2;
                                cand.push(([center[0] + radius * a.cos(), center[1] + radius * a.sin()], PointRef::Quadrant { body: me.body.clone(), name: (*me.name).clone(), k }));
                            }
                        }
                        _ => {}
                    }
                    for (p, r) in cand {
                        let d = len(sub(p, vp)) * pl.scale * 1000.0;
                        if len(sub(p, vp)) <= tol && best.as_ref().is_none_or(|(bd, _)| d + 0.02 < *bd) {
                            best = Some((d, PickedPoint { view: pl.id, p, r: Some(r) }));
                        }
                    }
                }
            }
        }
        best.map(|(_, p)| p)
    }

    /// The hovered projected edge: (view, model edge).
    /// The part of the view edge nearest to `p` (view coordinates) within
    /// the pick tolerance.
    pub fn part_near(&self, view: ViewId, p: [f64; 2]) -> Option<noshape_model::BodyId> {
        let pl = self.placement(view)?;
        let g = self.geoms.get(&view)?;
        let s = pl.to_sheet(p);
        let tol = self.tol_mm(6.0);
        // The nearest drawn (visible) edge decides: a model edge gives its
        // part, a silhouette (no model edge) the body it outlines (qa
        // BALLOON-WRONG-ITEM: a pin's silhouette took the plate edge behind).
        let (_, model) = g
            .edges
            .iter()
            .filter(|e| e.visible)
            .filter_map(|e| {
                let d = e.points.windows(2).map(|w| views::dist_to_segment(s, pl.to_sheet(w[0]), pl.to_sheet(w[1]))).fold(f64::INFINITY, f64::min);
                (d < tol).then_some((d, e.model))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))?;
        match model.and_then(|m| g.model_edges.get(m as usize)) {
            Some(me) => Some(me.body.clone()),
            None => self.part_under(view, p),
        }
    }

    /// The part under `p` (view coordinates): the front-most body on the
    /// line of sight (faces and silhouettes).
    pub fn part_under(&self, view: ViewId, p: [f64; 2]) -> Option<noshape_model::BodyId> {
        let frame = self.geoms.get(&view)?.frame?;
        let (key, _) = views::view_source(&self.drawing.sheets[self.sheet], view)?;
        // The pick tolerance in view units.
        let pl = self.placement(view)?;
        let (a, b) = (pl.to_sheet([0.0, 0.0]), pl.to_sheet([1.0, 0.0]));
        let per_unit = len(sub(b, a)).max(1e-12);
        views::body_under(self.sources.get(&key)?, &frame, p, self.tol_mm(6.0) / per_unit)
    }

    /// A centermark already marks view `view`'s circle at `center` (live2 tables_live2_1013: clicking it adds nothing).
    /// The drawing's own sheet: the displayed one holds the hovered circle's preview cross.
    pub fn has_centermark(&self, view: ViewId, center: [f64; 2]) -> bool {
        let Some(sheet) = self.drawing.sheets.get(self.sheet) else { return false };
        sheet.annotations.iter().any(|a| matches!(&a.kind, AnnotationKind::Centermark { view: v, center: c, .. } if *v == view && (c[0] - center[0]).abs() < 1e-9 && (c[1] - center[1]).abs() < 1e-9))
    }

    /// The geometry of view `view`'s edge `edge` (None: a silhouette with no model edge).
    pub fn edge_geom(&self, view: ViewId, edge: u32) -> Option<EdgeGeom> {
        let g = self.geoms.get(&view)?;
        let m = g.edges.get(edge as usize)?.model?;
        Some(g.model_edges.get(m as usize)?.geom.clone())
    }

    /// A face-on circle bounding a hole: what Hole callout takes.
    fn is_hole_edge(&self, t: &PickTarget) -> bool {
        let PickTarget::Edge { view, edge } = t else { return false };
        let Some(g) = self.geoms.get(view) else { return false };
        let Some(me) = g.edges.get(*edge as usize).and_then(|e| e.model).and_then(|m| g.model_edges.get(m as usize)) else { return false };
        matches!(me.geom, EdgeGeom::Circle { face_on: true, .. }) && self.is_hole_circle(*view, me.center_ref().as_ref())
    }

    pub fn hovered_edge(&self) -> Option<(ViewId, views::ModelEdge)> {
        let h = self.hover?;
        let PickTarget::Edge { view, edge } = self.built?.picks.get(h as usize)?.clone() else { return None };
        let g = self.geoms.get(&view)?;
        let m = g.edges.get(edge as usize)?.model?;
        Some((view, g.model_edges.get(m as usize)?.clone()))
    }

    pub fn line_pick(&self) -> Option<Pick> {
        if let Some(p) = self.thread_line_near(self.hover) {
            return Some(p);
        }
        if let Some(p) = self.hovered_centerline() {
            return Some(p);
        }
        let Some((view, me)) = self.hovered_edge() else { return self.silhouette_line_pick() };
        // A circle seen edge-on: the segment it projects to, end to end across its diameter (live2 errors-1119-asmdrw:
        // Dimension on a pin's edge-on circle gives a linear .394, not a diameter).
        if let EdgeGeom::Circle { face_on: false, .. } = me.geom
            && let Some([c, u, v]) = me.conic
        {
            let half = if len(u) >= len(v) { u } else { v };
            let (a, b) = (sub(c, half), [c[0] + half[0], c[1] + half[1]]);
            return (len(half) > 1e-9).then_some(Pick::Line { a: PickedPoint { view, p: a, r: None }, b: PickedPoint { view, p: b, r: None } });
        }
        let EdgeGeom::Line { a, b } = me.geom else { return None };
        let pa = me.ends[0].clone().map(|(r, p)| PickedPoint { view, p, r: Some(r) }).unwrap_or(PickedPoint { view, p: a, r: None });
        let pb = me.ends[1].clone().map(|(r, p)| PickedPoint { view, p, r: Some(r) }).unwrap_or(PickedPoint { view, p: b, r: None });
        if len(sub(pa.p, pb.p)) < 1e-9 {
            return None;
        }
        Some(Pick::Line { a: pa, b: pb })
    }

    /// A side-view cosmetic thread line under the cursor (live request 1644
    /// d-7: pickable for dimensions), when nearer than the edge `hover`.
    pub fn thread_line_near(&self, hover: Option<u32>) -> Option<Pick> {
        if !matches!(self.tool, Tool::Dimension { .. }) {
            return None;
        }
        let c = self.cursor;
        let view = self.view_at(c)?;
        let pl = self.placement(view)?;
        let g = self.geoms.get(&view)?;
        let dist = |a: [f64; 2], b: [f64; 2]| views::dist_to_segment(c, pl.to_sheet(a), pl.to_sheet(b));
        let [(a, ra), (b, rb)] = g.thread_lines.iter().map(|l| (dist(l[0].0, l[1].0), l)).filter(|(d, _)| *d < self.tol_mm(6.0)).min_by(|x, y| x.0.total_cmp(&y.0)).map(|(d, l)| (d, l.clone())).filter(|(d, _)| {
            let h = hover.and_then(|h| match self.built?.picks.get(h as usize)? {
                PickTarget::Edge { view: v, edge } if *v == view => g.edges.get(*edge as usize),
                _ => None,
            });
            h.is_none_or(|e| e.points.windows(2).map(|w| dist(w[0], w[1])).fold(f64::INFINITY, f64::min) > *d)
        })?.1;
        Some(Pick::Line { a: PickedPoint { view, p: a, r: Some(ra) }, b: PickedPoint { view, p: b, r: Some(rb) } })
    }

    /// A hovered centermark: the circle it marks (help D13: radial and
    /// diameter dimensions pick an arc, circle or centermark): the view's
    /// circle at its center whose radius × 1.25 is nearest its size.
    fn centermark_circle(&self) -> Option<Pick> {
        let h = self.hover?;
        let built = self.built?;
        let PickTarget::Annotation(id) = built.picks.get(h as usize)? else { return None };
        let a = built.resolved.annotations.iter().find(|a| a.id == *id)?;
        let AnnotationKind::Centermark { view, center, size, .. } = &a.kind else { return None };
        let g = self.geoms.get(view)?;
        g.circles()
            .into_iter()
            .filter(|(c, _, _)| len(sub(*c, *center)) < 1e-9)
            .min_by(|x, y| (x.1 * 1.25 - size).abs().total_cmp(&(y.1 * 1.25 - size).abs()))
            .map(|(center, radius, r)| Pick::Circle { view: *view, center, radius, r })
    }

    /// A hovered straight drawn line with no model edge (an HLR silhouette
    /// of a cylinder or cone): its ends, unreferenced. Two of them on one
    /// cylinder give a Ø dimension (help drawing_-_dimension, D2).
    fn silhouette_line_pick(&self) -> Option<Pick> {
        self.silhouette_line_of(self.hover?)
    }

    fn silhouette_line_of(&self, h: u32) -> Option<Pick> {
        let PickTarget::Edge { view, edge } = self.built?.picks.get(h as usize)?.clone() else { return None };
        let e = self.geoms.get(&view)?.edges.get(edge as usize)?;
        if e.model.is_some() {
            return None;
        }
        let (a, b) = (*e.points.first()?, *e.points.last()?);
        let l = len(sub(b, a));
        if l < 1e-9 {
            return None;
        }
        // Straight: every point on the chord.
        let u = [(b[0] - a[0]) / l, (b[1] - a[1]) / l];
        if e.points.iter().any(|p| ((p[0] - a[0]) * u[1] - (p[1] - a[1]) * u[0]).abs() > l * 1e-4) {
            return None;
        }
        Some(Pick::Line { a: PickedPoint { view, p: a, r: None }, b: PickedPoint { view, p: b, r: None } })
    }

    /// The hovered arc (open circular edge).
    pub fn arc_pick(&self) -> Option<Pick> {
        let (view, me) = self.hovered_edge()?;
        let EdgeGeom::Circle { center, radius, mid, .. } = me.geom else { return None };
        let (Some((ra, pa)), Some((rb, pb))) = (me.ends[0].clone(), me.ends[1].clone()) else { return None };
        if len(sub(pa, pb)) < 1e-9 {
            return None;
        }
        Some(Pick::Arc { view, center, radius, a: PickedPoint { view, p: pa, r: Some(ra) }, b: PickedPoint { view, p: pb, r: Some(rb) }, mid, r: me.center_ref() })
    }

    /// Whether a picked circle is a hole's (a Hole feature's, which the Hole/thread callout takes; live2 2177: not
    /// a plain cylindrical cut's).
    pub fn is_hole_circle(&self, view: ViewId, r: Option<&PointRef>) -> bool {
        let Some(r) = r else { return false };
        let Some((key, _)) = views::view_source(&self.drawing.sheets[self.sheet], view) else { return false };
        let Some(src) = self.sources.get(&key) else { return false };
        let Some((c, Some(radius))) = views::resolve_point3(&src.context, r) else { return false };
        src.context.holes.iter().any(|h| h.matches_circle(c, radius, radius * 1e-3 + 1e-7))
    }

    pub fn circle_pick(&self, s: [f64; 2]) -> Option<Pick> {
        // (A circle seen edge-on is a line in the view: `line_pick`'s, as live's Dimension gives it a linear one.)
        if let Some((view, me)) = self.hovered_edge()
            && let EdgeGeom::Circle { center, radius, face_on: true, .. } = me.geom
        {
            return Some(Pick::Circle { view, center, radius, r: me.center_ref() });
        }
        if let Some(p) = self.centermark_circle() {
            return Some(p);
        }
        let view = self.view_at(s)?;
        let pl = self.placement(view)?;
        let g = self.geoms.get(&view)?;
        let vp = pl.to_view(s);
        let tol = self.tol_mm(6.0) / (pl.scale * 1000.0);
        // Circle centerlines (bolt circles) can be dimensioned too.
        let construction: Vec<([f64; 2], f64, Option<PointRef>)> = self
            .current_sheet()
            .annotations
            .iter()
            .filter(|a| a.kind.view() == Some(view))
            .filter_map(|a| if let AnnotationKind::CircleCenterline { points, .. } = &a.kind { AnnotationKind::circle_centerline(points).map(|(c, r)| (c, r, None)) } else { None })
            .collect();
        g.circles()
            .into_iter()
            .chain(construction)
            .filter(|(c, r, _)| (len(sub(vp, *c)) - r).abs() < tol)
            .min_by(|a, b| (len(sub(vp, a.0)) - a.1).abs().total_cmp(&(len(sub(vp, b.0)) - b.1).abs()))
            .map(|(center, radius, r)| Pick::Circle { view, center, radius, r })
    }

    /// A point in a view: snap, else the point on a hovered edge (the click
    /// projected onto it: an ordinate base clicked beside an edge measures
    /// from the edge, qa4 R5v3-S11-a), else free.
    /// A 2 point centerline's click (help A50: snaps optional): the snap
    /// point there (in `view` when given), else the spot itself in that view
    /// or the view under it.
    pub fn centerline_point(&self, s: [f64; 2], view: Option<ViewId>) -> Option<PickedPoint> {
        if let Some(p) = self.snap_at(s).filter(|p| view.is_none_or(|v| v == p.view)) {
            return Some(p);
        }
        let view = view.or_else(|| self.view_at(s))?;
        Some(PickedPoint { view, p: self.placement(view)?.to_view(s), r: None })
    }

    pub fn any_point(&self, s: [f64; 2]) -> Option<PickedPoint> {
        if let Some(p) = self.snap_or_edge_point(s) {
            return Some(p);
        }
        let view = self.view_at(s)?;
        let pl = self.placement(view)?;
        Some(PickedPoint { view, p: pl.to_view(s), r: None })
    }

    /// A snap point, else the point on the hovered edge nearest the click (a
    /// note's leader attaches to an edge, live behaviours "Note leader").
    /// A circle centerline's click on a face-on circle: its top quadrant, unless the click is on its centre (live
    /// drw-dims-1123 centerline.md: ModeQuad points, the centre needs an exact click).
    pub fn circle_click_point(&self, s: [f64; 2]) -> Option<PickedPoint> {
        // On its centre: that point. On a quadrant: that one (live drw-centerline-circle-3-point: the right, top and
        // left quadrants make the hole's circle; its prompt: "hole centers, end, mid or quad points").
        let snap = self.snap_at(s);
        if snap.as_ref().is_some_and(|p| matches!(p.r, Some(PointRef::Center { .. }))) {
            return snap;
        }
        if let Some((view, me)) = self.hovered_edge()
            && let EdgeGeom::Circle { center, radius, face_on: true, .. } = me.geom
        {
            // The quadrant within reach of the click (a seam vertex there is the same point), else the top one.
            let pl = self.placement(view)?;
            let quad = |k: u8| {
                let a = f64::from(k) * std::f64::consts::FRAC_PI_2;
                [center[0] + radius * a.cos(), center[1] + radius * a.sin()]
            };
            let k = (0..4u8).find(|k| len(sub(pl.to_sheet(quad(*k)), s)) <= self.tol_mm(QUADRANT_CLICK_REACH_PX)).unwrap_or(1);
            let r = match me.center_ref() {
                Some(PointRef::Center { body, name }) => Some(PointRef::Quadrant { body, name, k }),
                _ => None,
            };
            return Some(PickedPoint { view, p: quad(k), r });
        }
        self.snap_or_edge_point(s)
    }

    /// The Note tool's leader anchor on a centerline (within 8 px) or the sheet's inner frame line (7 px), sheet mm: the
    /// nearest point on it (live drw-hover-1122 tN-centerline / tN-border and its reach table).
    pub fn note_line_anchor(&self, s: [f64; 2]) -> Option<[f64; 2]> {
        let b = self.built?;
        let nearest = |a: [f64; 2], e: [f64; 2]| {
            let d = sub(e, a);
            let l2 = d[0] * d[0] + d[1] * d[1];
            let t = if l2 > 0.0 { (((s[0] - a[0]) * d[0] + (s[1] - a[1]) * d[1]) / l2).clamp(0.0, 1.0) } else { 0.0 };
            let q = [a[0] + d[0] * t, a[1] + d[1] * t];
            (q, len(sub(q, s)))
        };
        let centerlines = b.geometry.lines.iter().filter(|l| l.pick != 0 && b.picks.get(l.pick as usize).is_some_and(|t| self.is_centerline(t)));
        let on_centerline = centerlines.flat_map(|l| l.points.windows(2).map(|w| nearest(w[0], w[1])).collect::<Vec<_>>()).filter(|(_, d)| *d < self.tol_mm(8.0));
        let [x0, y0, x1, y1] = self.current_sheet().size.frame_rect();
        let frame = [[x0, y0], [x1, y0], [x1, y1], [x0, y1], [x0, y0]];
        let on_frame = frame.windows(2).map(|w| nearest(w[0], w[1])).filter(|(_, d)| *d < self.tol_mm(7.0)).collect::<Vec<_>>();
        on_centerline.chain(on_frame).min_by(|a, b| a.1.total_cmp(&b.1)).map(|(q, _)| q)
    }

    pub fn snap_or_edge_point(&self, s: [f64; 2]) -> Option<PickedPoint> {
        if let Some(p) = self.snap_at(s) {
            return Some(p);
        }
        if let Some((view, me)) = self.hovered_edge()
            && let Some(pl) = self.placement(view)
        {
            let vp = pl.to_view(s);
            let p = match me.geom {
                EdgeGeom::Line { a, b } => {
                    let d = sub(b, a);
                    let l2 = d[0] * d[0] + d[1] * d[1];
                    let t = if l2 > 0.0 { ((vp[0] - a[0]) * d[0] + (vp[1] - a[1]) * d[1]) / l2 } else { 0.0 };
                    let t = t.clamp(0.0, 1.0);
                    [a[0] + d[0] * t, a[1] + d[1] * t]
                }
                // Face-on only: a circle seen edge-on (a line in the view) gives the click itself (live dr463-balloon-second-pick s17).
                EdgeGeom::Circle { center, radius, face_on: true, .. } if len(sub(vp, center)) > 1e-12 => {
                    let k = radius / len(sub(vp, center));
                    [center[0] + (vp[0] - center[0]) * k, center[1] + (vp[1] - center[1]) * k]
                }
                _ => vp,
            };
            return Some(PickedPoint { view, p, r: None });
        }
        // A drawn line of a view (silhouettes have no model edge).
        if let Some(Pick::Line { a, b }) = self.line_pick().or_else(|| self.raw_line_pick())
            && let Some(pl) = self.placement(a.view)
        {
            let vp = pl.to_view(s);
            let d = sub(b.p, a.p);
            let l2 = d[0] * d[0] + d[1] * d[1];
            let t = if l2 > 0.0 { (((vp[0] - a.p[0]) * d[0] + (vp[1] - a.p[1]) * d[1]) / l2).clamp(0.0, 1.0) } else { 0.0 };
            return Some(PickedPoint { view: a.view, p: [a.p[0] + d[0] * t, a.p[1] + d[1] * t], r: None });
        }
        None
    }

    pub fn pick_sheet(&self, p: &PickedPoint) -> Option<[f64; 2]> {
        Some(self.placement(p.view)?.to_sheet(p.p))
    }

    /// A 2 point or edge to edge centerline (not a circle's).
    fn is_centerline(&self, t: &PickTarget) -> bool {
        let PickTarget::Annotation(id) = t else { return false };
        self.current_sheet().annotations.iter().any(|a| a.id == *id && matches!(a.kind, AnnotationKind::Centerline { .. }))
    }

    /// The hovered centerline as a line between its ends (the Dimension tool's hover).
    fn hovered_centerline(&self) -> Option<Pick> {
        if !matches!(self.tool, Tool::Dimension { .. }) {
            return None;
        }
        let built = self.built?;
        let PickTarget::Annotation(id) = built.picks.get(self.hover? as usize)? else { return None };
        let a = built.resolved.annotations.iter().find(|a| a.id == *id)?;
        let AnnotationKind::Centerline { view, a: pa, b: pb, .. } = &a.kind else { return None };
        let r = |slot: u8| a.refs.iter().find(|x| x.slot == slot).map(|x| x.point.clone());
        Some(Pick::Line { a: PickedPoint { view: *view, p: *pa, r: r(0) }, b: PickedPoint { view: *view, p: *pb, r: r(1) } })
    }

    /// The axis under the cursor: a centerline annotation, an automatic
    /// centerline of a view, else a straight edge.
    pub fn axis_pick(&self) -> Option<Pick> {
        let c = self.cursor;
        let built = self.built?;
        let tol = self.tol_mm(6.0);
        for a in &built.resolved.annotations {
            if let AnnotationKind::Centerline { view, a: pa, b: pb, .. } = &a.kind
                && let Some(pl) = self.placement(*view)
                && views::dist_to_segment(c, pl.to_sheet(*pa), pl.to_sheet(*pb)) < tol
            {
                let r = |slot: u8| a.refs.iter().find(|x| x.slot == slot).map(|x| x.point.clone());
                return Some(Pick::Line { a: PickedPoint { view: *view, p: *pa, r: r(0) }, b: PickedPoint { view: *view, p: *pb, r: r(1) } });
            }
        }
        for pl in &built.placements {
            let Some(g) = self.geoms.get(&pl.id) else { continue };
            for ax in &g.axes {
                if views::dist_to_segment(c, pl.to_sheet(ax[0]), pl.to_sheet(ax[1])) < tol {
                    return Some(Pick::Line { a: PickedPoint { view: pl.id, p: ax[0], r: None }, b: PickedPoint { view: pl.id, p: ax[1], r: None } });
                }
            }
        }
        self.line_pick()
    }

    /// The hovered drawn line of a view (also silhouettes and cut edges
    /// without a model edge), as its end points.
    pub fn raw_line_pick(&self) -> Option<Pick> {
        let h = self.hover?;
        let PickTarget::Edge { view, edge } = self.built?.picks.get(h as usize)?.clone() else { return None };
        let pts = &self.geoms.get(&view)?.edges.get(edge as usize)?.points;
        let (a, b) = (*pts.first()?, *pts.last()?);
        let l = len(sub(b, a));
        if l < 1e-9 || pts.iter().any(|p| ((p[0] - a[0]) * (b[1] - a[1]) - (p[1] - a[1]) * (b[0] - a[0])).abs() / l > l * 1e-3) {
            return None;
        }
        Some(Pick::Line { a: PickedPoint { view, p: a, r: None }, b: PickedPoint { view, p: b, r: None } })
    }

    /// The circle under the cursor with the clicked point on it.
    pub fn circle_at(&self) -> Option<Pick> {
        let Some(Pick::Circle { view, center, radius, r }) = self.circle_pick(self.cursor) else { return None };
        let at = self.placement(view)?.to_view(self.cursor);
        Some(Pick::CircleAt { view, center, radius, r, at })
    }

    /// What the smart tool picks under the cursor: a vertex or center
    /// snap, else the hovered edge (line, arc or circle).
    pub fn smart_pick(&self, c: [f64; 2]) -> Option<Pick> {
        if let Some(p) = self.snap_at(c) {
            return Some(Pick::Point(p));
        }
        self.line_pick().or_else(|| self.arc_pick()).or_else(|| self.hovered_edge().and_then(|_| self.circle_pick(c)))
    }
}

/// A full circle among a view's model edges: no end vertices, or one seam
/// vertex at both ends (an arc has two apart).
pub fn closed_circle(ends: &[Option<(PointRef, [f64; 2])>; 2]) -> bool {
    match (&ends[0], &ends[1]) {
        (Some((_, a)), Some((_, b))) => (a[0] - b[0]).hypot(a[1] - b[1]) < 1e-9,
        _ => true,
    }
}
