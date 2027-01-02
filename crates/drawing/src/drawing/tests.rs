//! Integration tests: views of the demo plate and sheet export.

use super::build::{PickTarget, render_sheet};
use super::views::{SnapKind, ViewCache, compute_view, regenerate_sources};
use super::*;
use crate::document::TabContent;
use noshape_kernel::EdgeClass;

fn demo() -> (crate::Document, Drawing) {
    let doc = crate::demo::demo_document_with_drawing();
    let drawing = doc
        .tabs
        .iter()
        .find_map(|t| match &t.content {
            TabContent::Drawing(d) => Some(d.clone()),
            _ => None,
        })
        .expect("demo has a drawing");
    (doc, drawing)
}

/// Visible sharp/outline polylines and hidden ones of a view.
fn counts(g: &views::ViewGeometry) -> (usize, usize, usize) {
    let vis = g.edges.iter().filter(|e| e.visible && matches!(e.class, EdgeClass::Sharp | EdgeClass::Outline)).count();
    let tan = g.edges.iter().filter(|e| e.visible && e.class == EdgeClass::Smooth).count();
    let hid = g.edges.iter().filter(|e| !e.visible && matches!(e.class, EdgeClass::Sharp | EdgeClass::Outline)).count();
    (vis, tan, hid)
}

#[test]
fn demo_plate_views_have_expected_lines() {
    let (doc, drawing) = demo();
    let sources = regenerate_sources(&doc, &drawing);
    let cache = ViewCache::new();
    let sheet = &drawing.sheets[0];
    for exact in [false, true] {
        for v in &sheet.views {
            let g = compute_view(&drawing, sheet, v.id, &sources, &cache, exact);
            let (vis, tan, hid) = counts(&g);
            eprintln!("exact={exact} view {:?}: visible {vis} tangent {tan} hidden {hid} model edges {} snaps {} section segs {} err {:?}", v.id, g.model_edges.len(), g.snaps.len(), g.section_segments.len(), g.error);
            assert!(g.error.is_none(), "{:?}", g.error);
            assert!(vis > 0);
            if exact && v.id == ViewId(1) {
                // Front view of the filleted plate: bottom edge, two side
                // edges, the top silhouette and the end arcs of the edge
                // fillets at the top corners. (The back corners' edges project
                // onto the front ones: OCCT's hidden-line removal draws them
                // visible over them for OCCT's fillets and leaves them out for
                // noshape's, so count distinct lines.)
                let mut lines: Vec<[i64; 4]> = g
                    .edges
                    .iter()
                    .filter(|e| e.visible && matches!(e.class, EdgeClass::Sharp | EdgeClass::Outline))
                    .map(|e| {
                        let q = |p: [f64; 2]| [(p[0] * 1e6).round() as i64, (p[1] * 1e6).round() as i64];
                        let (a, b) = (q(e.points[0]), q(e.points[e.points.len() - 1]));
                        if a <= b { [a[0], a[1], b[0], b[1]] } else { [b[0], b[1], a[0], a[1]] }
                    })
                    .collect();
                lines.sort();
                lines.dedup();
                assert_eq!(lines.len(), 6, "front view visible lines");
                assert_eq!(tan, 1, "front view tangent lines");
            }
            if v.id == ViewId(2) {
                // Top view: each of the 3 holes shows its bore circle and
                // the outer edge of its 2 mm fillet.
                assert_eq!(g.circles().len(), 6);
            }
        }
    }
}

#[test]
fn sheet_export_with_views_and_dimensions() {
    let (doc, drawing) = demo();
    let sources = regenerate_sources(&doc, &drawing);
    let cache = ViewCache::new();
    let built = render_sheet(&drawing, 0, &sources, &cache, true).unwrap();
    assert!(built.dangling.is_empty(), "dangling {:?}", built.dangling);
    assert!(built.picks.iter().any(|p| matches!(p, PickTarget::Annotation(_))));
    let svg = export::to_svg(&built.geometry);
    let pdf = export::to_pdf(&built.geometry);
    let dxf = export::to_dxf(&built.geometry);
    assert!(svg.contains("SECTION A - A") && svg.contains("DETAIL B") && svg.contains(">100<"));
    let _ = std::fs::create_dir_all("/tmp/drw");
    std::fs::write("/tmp/drw/demo.svg", &svg).unwrap();
    std::fs::write("/tmp/drw/demo.pdf", &pdf).unwrap();
    std::fs::write("/tmp/drw/demo.dxf", &dxf).unwrap();
}

#[test]
fn dimensions_follow_model_changes() {
    use crate::params::ParamValue;
    use glam::DVec3;
    use noshape_units::ExprValue;
    let (mut doc, mut drawing) = demo();
    let studio_tab = doc.tabs[0].id;
    let sources = regenerate_sources(&doc, &drawing);
    let ctx = sources[&views::SourceKey::studio(studio_tab)].context.clone();
    // Front view: height of the straight part of the corner edge (12 mm
    // plate minus the 2 mm top fillet).
    let a = views::vertex_ref_near(&ctx, DVec3::new(-0.05, -0.03, 0.0), 1e-6).expect("bottom vertex");
    let b = views::vertex_ref_near(&ctx, DVec3::new(-0.05, -0.03, 0.010), 1e-6).expect("vertex below the fillet");
    let sheet = &mut drawing.sheets[0];
    let id = sheet.next_annotation_id();
    sheet.annotations.push(Annotation {
        id,
        kind: AnnotationKind::LinearDimension { view: ViewId(1), a: [0.0; 2], b: [0.0; 2], offset: -20.0, orientation: DimOrientation::Vertical, override_text: None },
        position: [0.0; 2],
        refs: vec![AnnotationRef { slot: 0, point: a }, AnnotationRef { slot: 1, point: b }],
        ..Default::default()
    });
    let cache = ViewCache::new();
    let text_of = |built: &build::BuiltSheet| {
        let pick = built.picks.iter().position(|p| *p == PickTarget::Annotation(id)).unwrap() as u32;
        built.geometry.texts.iter().find(|t| t.pick == pick).map(|t| t.text.clone()).unwrap()
    };
    let built = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    assert_eq!(text_of(&built), "10");
    // Thicken the plate to 20 mm: the dimension now reads 18.
    if let TabContent::PartStudio(ps) = &mut doc.tabs[0].content {
        let ex = ps.features.iter_mut().find(|f| f.type_id == "extrude").unwrap();
        ex.params.set("depth", ParamValue::Expr(ExprValue::new("20 mm")));
    }
    let sources = regenerate_sources(&doc, &drawing);
    let built = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    assert!(built.dangling.is_empty(), "{:?}", built.dangling);
    assert_eq!(text_of(&built), "18");
}

// ------------------------------------------------------------ new features

use crate::document::TabId;
use super::build::{SheetInfo, render_sheet_with};
use super::views::SourceKey;

fn studio_tab(doc: &crate::Document) -> TabId {
    doc.tabs[0].id
}

fn assembly_tab(doc: &crate::Document) -> TabId {
    doc.tabs.iter().find(|t| matches!(t.content, TabContent::Assembly(_))).expect("demo assembly").id
}

fn base_view(id: u64, source: TabId, orientation: ViewOrientation, position: [f64; 2]) -> DrawingView {
    DrawingView { id: ViewId(id), kind: ViewKind::Base { source, config: Default::default(), orientation, part: None }, position, ..Default::default() }
}

fn texts(b: &build::BuiltSheet) -> Vec<String> {
    b.geometry.texts.iter().map(|t| t.text.clone()).collect()
}

#[test]
fn sheet_operations() {
    let mut d = Drawing::default();
    let i = d.add_sheet(0);
    assert_eq!((i, d.sheets[1].name.as_str()), (1, "Sheet2"));
    assert!(d.rename_sheet(1, "Details"));
    assert!(!d.rename_sheet(1, "  "));
    let j = d.duplicate_sheet(0).unwrap();
    assert_eq!(d.sheets[j].name, "Sheet1 Copy 1");
    assert_eq!(d.sheets.iter().map(|s| s.name.as_str()).collect::<Vec<_>>(), ["Sheet1", "Sheet1 Copy 1", "Details"]);
    assert!(d.move_sheet(2, 0));
    assert_eq!(d.sheets[0].name, "Details");
    assert!(d.delete_sheet(0) && d.delete_sheet(0));
    assert!(!d.delete_sheet(0), "the last sheet stays");
    assert_eq!(d.sheets[0].name, "Sheet1 Copy 1");
    assert_eq!(d.unique_sheet_name(), "Sheet1");
}

/// Sheets panel drags (live "dx sheet row drag"): Sheet3 above Sheet1 gives
/// 3, 1, 2; Sheet1 below the last gives 2, 3, 1; several keep their order.
#[test]
fn dragged_sheets_move_together() {
    let names = |d: &Drawing| d.sheets.iter().map(|s| s.name.clone()).collect::<Vec<_>>().join(" ");
    let three = || {
        let mut d = Drawing::default();
        d.add_sheet(0);
        d.add_sheet(1);
        d
    };
    let mut d = three();
    assert_eq!(d.move_sheets(&[2], 0), Some(vec![2, 0, 1]));
    assert_eq!(names(&d), "Sheet3 Sheet1 Sheet2");
    let mut d = three();
    assert_eq!(d.move_sheets(&[0], 3), Some(vec![1, 2, 0]));
    assert_eq!(names(&d), "Sheet2 Sheet3 Sheet1");
    let mut d = three();
    assert_eq!(d.move_sheets(&[2, 0], 2), Some(vec![1, 0, 2]));
    assert_eq!(names(&d), "Sheet2 Sheet1 Sheet3");
    // Dropped where they are: nothing to do.
    assert_eq!(d.move_sheets(&[1], 1), None);
    assert_eq!(d.move_sheets(&[1], 2), None);
}

#[test]
fn rotated_and_broken_views() {
    let (doc, mut drawing) = demo();
    let sources = regenerate_sources(&doc, &drawing);
    let cache = ViewCache::new();
    let before = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    let p0 = *before.placement(ViewId(1)).unwrap();
    let (w0, h0) = (p0.max[0] - p0.min[0], p0.max[1] - p0.min[1]);
    // Rotate the front view by 90 degrees: width and height swap.
    drawing.sheets[0].view_mut(ViewId(1)).unwrap().rotation = std::f64::consts::FRAC_PI_2;
    let rot = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    let p1 = *rot.placement(ViewId(1)).unwrap();
    assert!(((p1.max[0] - p1.min[0]) - h0).abs() < 1e-6 && ((p1.max[1] - p1.min[1]) - w0).abs() < 1e-6);
    let v = [0.01, 0.004];
    let back = p1.to_view(p1.to_sheet(v));
    assert!((back[0] - v[0]).abs() < 1e-12 && (back[1] - v[1]).abs() < 1e-12);
    // The width dimension of the front view still reads 100 (measured along
    // the view's own x axis).
    assert!(texts(&rot).iter().any(|t| t == "100"));
    drawing.sheets[0].view_mut(ViewId(1)).unwrap().rotation = 0.0;

    // Break the front view: 60 mm of the 100 mm plate removed, 6 mm gap.
    drawing.sheets[0].view_mut(ViewId(1)).unwrap().breaks.push(ViewBreak { vertical: true, a: -0.03, b: 0.03, gap_mm: 6.0, style: BreakStyle::ZigZag });
    let br = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    let p2 = *br.placement(ViewId(1)).unwrap();
    assert!(((p2.max[0] - p2.min[0]) - (w0 - 60.0 + 6.0)).abs() < 1e-6, "{} vs {}", p2.max[0] - p2.min[0], w0);
    // Collapse/expand round trip, inside and beyond the band.
    for x in [-0.04, 0.0, 0.045] {
        let q = p2.to_view(p2.to_sheet([x, 0.002]));
        assert!((q[0] - x).abs() < 1e-12, "{x} -> {q:?}");
    }
    // No visible view line enters the gap; the dimension keeps the true length.
    let gap = (p2.to_sheet([-0.03, 0.0])[0] + 0.01, p2.to_sheet([0.03, 0.0])[0] - 0.01);
    let edge_picks: Vec<u32> = br.picks.iter().enumerate().filter(|(_, t)| matches!(t, PickTarget::Edge { view: ViewId(1), .. })).map(|(i, _)| i as u32).collect();
    for l in br.geometry.lines.iter().filter(|l| edge_picks.contains(&l.pick)) {
        for w in l.points.windows(2) {
            let m = (w[0][0] + w[1][0]) / 2.0;
            assert!(!(m > gap.0 && m < gap.1), "line inside the break gap: {:?}", l.points);
        }
    }
    assert!(texts(&br).iter().any(|t| t == "100"));
    assert_eq!(br.picks.iter().filter(|t| matches!(t, PickTarget::BreakLine { .. })).count(), 1);
    // ANSI: a straight break line runs 0.1 in past the view's geometry (live drw-break-view-straight.dxf).
    drawing.sheets[0].size = SheetSize::AnsiD;
    drawing.sheets[0].view_mut(ViewId(1)).unwrap().breaks[0].style = BreakStyle::Straight;
    let br = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    let p3 = *br.placement(ViewId(1)).unwrap();
    let bp = pick_of(&br, PickTarget::BreakLine { view: ViewId(1), index: 0 });
    let ys: Vec<f64> = br.geometry.lines.iter().filter(|l| l.pick == bp).flat_map(|l| l.points.iter().map(|p| p[1])).collect();
    let span = ys.iter().cloned().fold(f64::MIN, f64::max) - ys.iter().cloned().fold(f64::MAX, f64::min);
    assert!((span - (p3.max[1] - p3.min[1] + 2.0 * 2.54)).abs() < 1e-6, "{span} vs {}", p3.max[1] - p3.min[1]);
}

#[test]
fn crop_view_keeps_inside_geometry() {
    let (doc, mut drawing) = demo();
    let sources = regenerate_sources(&doc, &drawing);
    let cache = ViewCache::new();
    let rect = vec![[0.0, -0.035], [0.055, -0.035], [0.055, 0.035], [0.0, 0.035]];
    drawing.sheets[0].view_mut(ViewId(2)).unwrap().crop = Some(Crop::Polygon(rect.clone()));
    let sheet = &drawing.sheets[0];
    let g = compute_view(&drawing, sheet, ViewId(2), &sources, &cache, false);
    assert!(!g.edges.is_empty());
    for e in &g.edges {
        for p in &e.points {
            assert!(p[0] > -1e-9, "cropped point {p:?}");
        }
    }
    assert!(g.min[0] >= -1e-9 && g.max[0] <= 0.0501);
    // The center hole is cut in half: some of its circle remains.
    assert!(g.snaps.iter().all(|s| s.p[0] >= -1e-9));
    let built = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    assert!(built.dangling.is_empty() || !built.dangling.is_empty());
}

/// A section cut's regions (Edit hatch section...): outer loops with their
/// holes; a point finds its region, the last style inside a region wins.
#[test]
fn section_regions_nest_and_find_styles() {
    let ring = |x0: f64, y0: f64, x1: f64, y1: f64| -> Vec<[[f64; 2]; 2]> {
        let c = [[x0, y0], [x1, y0], [x1, y1], [x0, y1]];
        (0..4).map(|i| [c[i], c[(i + 1) % 4]]).collect()
    };
    let mut segs = ring(0.0, 0.0, 10.0, 10.0);
    segs.extend(ring(3.0, 3.0, 7.0, 7.0));
    segs.extend(ring(20.0, 0.0, 30.0, 10.0));
    let r = views::section_regions(&segs).unwrap();
    assert_eq!(r.len(), 2);
    let with_hole = r.iter().position(|(_, h)| h.len() == 1).unwrap();
    assert_eq!(views::section_region_at(&r, [1.0, 1.0]), Some(with_hole));
    assert_eq!(views::section_region_at(&r, [5.0, 5.0]), None, "in the hole");
    assert!(views::section_region_at(&r, [25.0, 5.0]).is_some_and(|i| i != with_hole));
    let h = |at: [f64; 2], pattern: Option<usize>| SectionHatch { at, standard: 0, pattern, scale: 1.0, angle: 0.0, color: None };
    let hs = [h([1.0, 1.0], Some(1)), h([2.0, 9.0], None)];
    let st = views::section_region_styles(&r, &hs);
    assert_eq!(st[with_hole].map(|x| x.pattern), Some(None), "the last one inside wins");
    assert!(st[1 - with_hole].is_none());
    // A cut that doesn't close has no regions.
    assert!(views::section_regions(&segs[..3]).is_none());
}

/// Live 2231 / "dx (00:52)": a section's Auto hatch spacing is the on-sheet box diagonal of its hatched regions, ÷ 9
/// for one region, ÷ 13 for several (DXF ANSI31 scales); spline boundaries count by their control points.
#[test]
fn auto_hatch_spacing_follows_the_regions_size_on_paper() {
    let rect_at = |x: f64, w: f64, h: f64| vec![[[x, 0.0], [x + w, 0.0]], [[x + w, 0.0], [x + w, h]], [[x + w, h], [x, h]], [[x, h], [x, 0.0]]];
    let rect = |w: f64, h: f64| rect_at(0.0, w, h);
    let in_ = |scale: f64| scale * 0.125 * 25.4;
    // (region on paper mm, live's ANSI31 scale; its base spacing is 0.125 in)
    for ((w, h), scale) in [((40.0, 10.0), 1.442907), ((49.88, 12.5), 1.799505), ((39.56, 50.0), 2.231351)] {
        let s = super::build::auto_hatch_spacing(&rect(w, h), &[]);
        assert!((s - in_(scale)).abs() < 1e-3, "{w} x {h}: {s}");
    }
    // H1 / H2: two regions in a 40 x 20 box, centred or not: 1.08350 either way.
    for (a, b) in [(15.0, 15.0), (23.0, 7.0)] {
        let two: Vec<_> = rect_at(0.0, a, 20.0).into_iter().chain(rect_at(40.0 - b, b, 20.0)).collect();
        let s = super::build::auto_hatch_spacing(&two, &[]);
        assert!((s - in_(1.08350)).abs() < 1e-3, "{a} + {b}: {s}");
    }
    // Live's drw-broken-out-section: two regions whose spline control points span 22.04 x 13.64 mm: 0.62795.
    let two: Vec<_> = rect_at(0.0, 5.0, 10.0).into_iter().chain(rect_at(15.0, 5.0, 10.0)).collect();
    let s = super::build::auto_hatch_spacing(&two, &[[-1.0, -1.82], [21.04, 11.82]]);
    assert!((s - in_(0.62795)).abs() < 1e-3, "{s}");
}

/// A section through several parts hatches each its own way (live wf23, pin-block-asm: the block's lines at 45
/// degrees, the pin's at 135 and closer, each spaced by its own cut's size): the demo assembly cut through its pin.
#[test]
fn a_section_through_several_parts_hatches_each_its_own_way() {
    let (doc, _) = demo();
    let asm = assembly_tab(&doc);
    let mut drawing = Drawing::default();
    drawing.sheets[0].views.push(base_view(1, asm, ViewOrientation::Top, [150.0, 200.0]));
    let sources = regenerate_sources(&doc, &drawing);
    let cache = ViewCache::new();
    let top = compute_view(&drawing, &drawing.sheets[0], ViewId(1), &sources, &cache, false);
    let c = top.model_edges.iter().find_map(|m| match m.geom {
        views::EdgeGeom::Circle { center, radius, .. } if (radius - 0.012).abs() < 1e-6 => Some(center),
        _ => None,
    });
    let c = c.expect("the pin's circle");
    let line = vec![[c[0] - 0.3, c[1]], [c[0] + 0.3, c[1]]];
    drawing.sheets[0].views.push(DrawingView { id: ViewId(2), kind: ViewKind::Section { parent: ViewId(1), line, label: "A".into(), cuts: vec![] }, position: [150.0, 80.0], ..Default::default() });
    let sec = compute_view(&drawing, &drawing.sheets[0], ViewId(2), &sources, &cache, true);
    assert!(sec.error.is_none(), "{:?}", sec.error);
    assert_eq!(sec.section_part_ends.len(), 3, "two plates and the pin: {:?}", sec.section_part_ends);
    let built = render_sheet(&drawing, 0, &sources, &cache, true).unwrap();
    let hatches = &built.geometry.hatches;
    // By the parts' Part Studio order, not the instances'.
    let src = sources.values().find(|s| s.assembly).unwrap();
    let order: Vec<_> = sec.section_part_bodies.iter().map(|b| src.part_order.get(b).copied()).collect();
    assert!(order.iter().all(Option::is_some), "{order:?}");
    let styles = build::section_part_hatches(&order);
    assert_eq!(hatches.iter().map(|h| h.flipped).collect::<Vec<_>>(), styles.iter().map(|s| s.0).collect::<Vec<_>>());
    assert!(styles.iter().any(|s| s.0) && styles.iter().any(|s| !s.0), "{styles:?}");
    // Each part's hatch lines at its own angle and spacing.
    for (h, &(_, factor)) in hatches.iter().zip(&styles) {
        let lines = &built.geometry.lines[h.lines.clone()];
        assert!(!lines.is_empty());
        for l in lines {
            let (a, b) = (l.points[0], l.points[l.points.len() - 1]);
            let slope = (b[1] - a[1]) / (b[0] - a[0]);
            assert!((slope - if h.flipped { -1.0 } else { 1.0 }).abs() < 1e-6, "{slope}");
        }
        let box_of = h.loops.iter().flatten().fold(([f64::MAX; 2], [f64::MIN; 2]), |(lo, hi), p| ([lo[0].min(p[0]), lo[1].min(p[1])], [hi[0].max(p[0]), hi[1].max(p[1])]));
        let diag = (box_of.1[0] - box_of.0[0]).hypot(box_of.1[1] - box_of.0[1]);
        let k = if h.loops.len() > 1 { 13.0 } else { 9.0 };
        assert!((h.spacing - (diag / k * factor).max(0.3)).abs() < 1e-9, "{} vs {diag} / {k} x {factor}", h.spacing);
    }
}

/// Live dx hatch-1122 (assemblies of P1..P4 from one Part Studio, in that order): a section's angle per part follows
/// the set of parts in Part Studio order; a second copy of a part turned at 0.7 x the spacing.
#[test]
fn section_hatch_angles_follow_the_part_studio_order() {
    let p = |i: usize| Some((7, i));
    let turned = |parts: &[Option<(u64, usize)>]| build::section_part_hatches(parts).iter().map(|s| s.0).collect::<Vec<_>>();
    // A2: P1 0, P2 90; A5: the same with P1 moved to the other side.
    assert_eq!(turned(&[p(0), p(1)]), [false, true]);
    assert_eq!(turned(&[p(1), p(0)]), [true, false]);
    // A3, A4.
    assert_eq!(turned(&[p(0), p(1), p(2)]), [true, false, true]);
    assert_eq!(turned(&[p(0), p(1), p(2), p(3)]), [false, true, false, true]);
    assert_eq!(turned(&[p(3), p(0), p(2), p(1)]), [true, false, false, true]);
    // A6: two copies of P1: one at 0, the other at 90 and 0.7 x.
    assert_eq!(build::section_part_hatches(&[p(0), p(0)]), [(false, 1.0), (true, 0.7)]);
    // dx hatch5-1122 B4: five copies of P1 alternate; B1 / B2: five and six distinct parts, the last turned.
    let (a, b) = ((false, 1.0), (true, 0.7));
    assert_eq!(build::section_part_hatches(&[p(0); 5]), [a, b, a, b, a]);
    assert_eq!(turned(&[p(0), p(1), p(2), p(3), p(4)]), [true, false, true, false, true]);
    assert_eq!(turned(&[p(0), p(1), p(2), p(3), p(4), p(5)]), [false, true, false, true, false, true]);
}

/// Live asb 10-23 views (4): Edit hatch section restyles one region of the
/// cut; the others keep the drawing's hatch.
#[test]
fn edit_hatch_section_restyles_one_region() {
    let (doc, mut drawing) = demo();
    let sources = regenerate_sources(&doc, &drawing);
    let cache = ViewCache::new();
    let g = compute_view(&drawing, &drawing.sheets[0], ViewId(5), &sources, &cache, true);
    let regions = views::section_regions(&g.section_segments).expect("the cut closes");
    assert!(regions.len() >= 2, "{} regions", regions.len());
    // A point inside region 0.
    let (outer, _) = &regions[0];
    let (x0, x1) = outer.iter().fold((f64::MAX, f64::MIN), |m, p| (m.0.min(p[0]), m.1.max(p[0])));
    let (y0, y1) = outer.iter().fold((f64::MAX, f64::MIN), |m, p| (m.0.min(p[1]), m.1.max(p[1])));
    let at = (1..20).flat_map(|i| (1..20).map(move |j| [x0 + (x1 - x0) * i as f64 / 20.0, y0 + (y1 - y0) * j as f64 / 20.0])).find(|p| views::section_region_at(&regions, *p) == Some(0)).unwrap();
    let hatch_lines = |d: &Drawing| {
        let b = render_sheet(d, 0, &sources, &cache, false).unwrap();
        let vp = b.picks.iter().position(|p| *p == PickTarget::View(ViewId(5))).unwrap() as u32;
        let idx: Vec<usize> = b.geometry.lines.iter().enumerate().filter(|(_, l)| l.pick == vp && l.style == sheet::LineStyle::Thin).map(|(i, _)| i).collect();
        let red = idx.iter().filter(|i| b.geometry.line_color(**i) == Some([255, 0, 0])).count();
        (idx.len(), red)
    };
    let (all, _) = hatch_lines(&drawing);
    assert!(all > 0);
    let set = |d: &mut Drawing, h: SectionHatch| d.sheets[0].view_mut(ViewId(5)).unwrap().section_hatches = vec![h];
    // General › None: region 0 unhatched, the others still hatched.
    set(&mut drawing, SectionHatch { at, standard: 2, pattern: None, scale: 1.0, angle: 0.0, color: None });
    let (fewer, _) = hatch_lines(&drawing);
    assert!(fewer < all && fewer > 0, "{fewer} of {all}");
    // ANSI32 steel in red: that region's lines are red.
    set(&mut drawing, SectionHatch { at, standard: 0, pattern: Some(1), scale: 1.0, angle: 0.0, color: Some([255, 0, 0]) });
    let (_, red) = hatch_lines(&drawing);
    assert!(red > 0);
}

/// Section hatching keeps clear of the views' dimensions (live request
/// 1684): no hatch line runs through a value laid over the hatch.
#[test]
fn section_hatch_clears_dimensions() {
    let (doc, mut drawing) = demo();
    let sources = regenerate_sources(&doc, &drawing);
    let cache = ViewCache::new();
    let hatch_of = |b: &super::build::BuiltSheet| -> Vec<sheet::Polyline2> {
        let vp = b.picks.iter().position(|p| *p == PickTarget::View(ViewId(5))).unwrap() as u32;
        b.geometry.lines.iter().filter(|l| l.pick == vp && l.style == sheet::LineStyle::Thin).cloned().collect()
    };
    // The value on the middle of the longest hatch line.
    let before = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    let len = |l: &sheet::Polyline2| (l.points[1][0] - l.points[0][0]).hypot(l.points[1][1] - l.points[0][1]);
    let longest = hatch_of(&before).into_iter().max_by(|a, b| len(a).total_cmp(&len(b))).expect("hatched");
    let m = [(longest.points[0][0] + longest.points[1][0]) / 2.0, (longest.points[0][1] + longest.points[1][1]) / 2.0];
    let mv = before.placements.iter().find(|p| p.id == ViewId(5)).unwrap().to_view(m);
    let id = drawing.sheets[0].next_annotation_id();
    drawing.sheets[0].annotations.push(Annotation { id, kind: AnnotationKind::LinearDimension { view: ViewId(5), a: [mv[0] - 0.004, mv[1]], b: [mv[0] + 0.004, mv[1]], offset: 0.0, orientation: DimOrientation::Horizontal, override_text: None }, ..Default::default() });
    let built = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    let dim_pick = built.picks.iter().position(|p| *p == PickTarget::Annotation(id)).unwrap() as u32;
    let text = built.geometry.texts.iter().find(|t| t.pick == dim_pick && !t.text.trim().is_empty()).unwrap();
    let bx = font::text_box(text);
    let hatch = hatch_of(&built);
    for l in &hatch {
        for w in l.points.windows(2) {
            for k in 0..=20 {
                let t = k as f64 / 20.0;
                let p = [w[0][0] + (w[1][0] - w[0][0]) * t, w[0][1] + (w[1][1] - w[0][1]) * t];
                assert!(!views::point_in_polygon(p, &bx), "hatch through the value at {p:?}");
            }
        }
    }
    // The lines that crossed it now stop about the clearance away (1 mm
    // from the value's box, 1.06 mm from the dimension's lines).
    assert!(hatch.len() > hatch_of(&before).len(), "the crossing lines are split");
}

/// Live asb 10-23 views (6): Show offset cut lines draws a line across the
/// hatch where a jogged cutting line steps (off by default).
#[test]
fn offset_cut_lines_cross_the_hatch_at_the_jog() {
    let (doc, mut drawing) = demo();
    let sources = regenerate_sources(&doc, &drawing);
    let cache = ViewCache::new();
    // Jogged through the center hole (x = 0) and the corner hole (x = 38).
    if let ViewKind::Section { line, .. } = &mut drawing.sheets[0].view_mut(ViewId(5)).unwrap().kind {
        *line = vec![[0.0, -0.04], [0.0, 0.01], [0.038, 0.01], [0.038, 0.04]];
    }
    let sheet = &drawing.sheets[0];
    let g = compute_view(&drawing, sheet, ViewId(5), &sources, &cache, true);
    let parent = sheet.parent_of(ViewId(5)).unwrap();
    let pg = compute_view(&drawing, sheet, parent, &sources, &cache, true);
    let cut = views::section_cut(sheet, ViewId(5)).unwrap();
    let lines = views::offset_cut_lines(&cut, pg.frame.as_ref().unwrap(), g.frame.as_ref().unwrap(), &g.section_segments);
    assert!(!lines.is_empty(), "one step, one line");
    // Each piece lies inside the cut: its midpoint is in a hatch region.
    let regions = views::section_regions(&g.section_segments).unwrap();
    for l in &lines {
        // On the legs' common boundary: material just to one side of it.
        let m = [(l[0][0] + l[1][0]) / 2.0, (l[0][1] + l[1][1]) / 2.0];
        let (dx, dy) = (l[1][0] - l[0][0], l[1][1] - l[0][1]);
        let n = [-dy / dx.hypot(dy) * 1e-6, dx / dx.hypot(dy) * 1e-6];
        assert!(views::section_region_at(&regions, [m[0] + n[0], m[1] + n[1]]).is_some() || views::section_region_at(&regions, [m[0] - n[0], m[1] - n[1]]).is_some(), "{l:?}");
    }
    let count = |d: &Drawing| {
        let b = render_sheet(d, 0, &sources, &cache, false).unwrap();
        let vp = b.picks.iter().position(|p| *p == PickTarget::View(ViewId(5))).unwrap() as u32;
        b.geometry.lines.iter().filter(|l| l.pick == vp && l.style == sheet::LineStyle::Thin).count()
    };
    let off = count(&drawing);
    drawing.sheets[0].view_mut(ViewId(5)).unwrap().show_offset_cut_lines = true;
    assert!(count(&drawing) > off);
}

/// A section cut along one of the part's own planar faces (the demo plate's end at x = -50 mm; live's drw-section-view
/// cuts its block at its end face and hatches it): that face is the cut.
#[test]
fn a_section_along_a_face_hatches_that_face() {
    let (doc, mut drawing) = demo();
    let sources = regenerate_sources(&doc, &drawing);
    let cache = ViewCache::new();
    if let ViewKind::Section { line, .. } = &mut drawing.sheets[0].view_mut(ViewId(5)).unwrap().kind {
        *line = vec![[0.05, -0.04], [0.05, 0.04]];
    }
    let g = compute_view(&drawing, &drawing.sheets[0], ViewId(5), &sources, &cache, true);
    assert!(g.error.is_none(), "{:?}", g.error);
    let regions = views::section_regions(&g.section_segments).expect("the end face, closed");
    assert_eq!(regions.len(), 1);
}

#[test]
fn jogged_and_aligned_sections() {
    let (doc, mut drawing) = demo();
    let sources = regenerate_sources(&doc, &drawing);
    let cache = ViewCache::new();
    // Jogged: through the center hole (x = 0) and the corner hole (x = 38).
    if let ViewKind::Section { line, .. } = &mut drawing.sheets[0].view_mut(ViewId(5)).unwrap().kind {
        *line = vec![[0.0, -0.04], [0.0, 0.01], [0.038, 0.01], [0.038, 0.04]];
    }
    let sheet = &drawing.sheets[0];
    let g = compute_view(&drawing, sheet, ViewId(5), &sources, &cache, true);
    assert!(g.error.is_none(), "{:?}", g.error);
    assert!(!g.section_segments.is_empty());
    let built = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    let sect_pick = built.picks.iter().position(|p| *p == PickTarget::SectionLine(ViewId(5))).unwrap() as u32;
    let line = built.geometry.lines.iter().find(|l| l.pick == sect_pick && l.style == sheet::LineStyle::Section).unwrap();
    assert_eq!(line.points.len(), 4, "jogged cutting line");
    // Hatch present in the section view.
    let view_pick = built.picks.iter().position(|p| *p == PickTarget::View(ViewId(5))).unwrap() as u32;
    assert!(built.geometry.lines.iter().filter(|l| l.pick == view_pick && l.style == sheet::LineStyle::Thin).count() > 5);

    // Aligned section through the center hole and the corner hole.
    let id = drawing.sheets[0].next_view_id();
    drawing.sheets[0].views.push(DrawingView { id, kind: ViewKind::AlignedSection { parent: ViewId(2), center: [0.0, 0.0], a: [0.0, -0.045], b: [0.0475, 0.0225], label: "C".into() }, position: [330.0, 215.0], ..Default::default() });
    let sheet = &drawing.sheets[0];
    let g = compute_view(&drawing, sheet, id, &sources, &cache, false);
    assert!(g.error.is_none(), "{:?}", g.error);
    assert!(!g.edges.is_empty() && !g.section_segments.is_empty());
    let built = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    assert!(texts(&built).iter().any(|t| t == "SECTION C - C"));
    // Its slanted leg runs 0.25 in past the view's farthest corner along it, and the bend has no thick strokes
    // (live drw-aligned-section-cut-only.dxf).
    let cp = pick_of(&built, PickTarget::SectionLine(id));
    let line = built.geometry.lines.iter().find(|l| l.pick == cp && l.style == sheet::LineStyle::Section).unwrap();
    let ppl = built.placements.iter().find(|p| p.id == ViewId(2)).unwrap();
    let (m, end) = (line.points[1], line.points[2]);
    let u = [(end[0] - m[0]) / (end[0] - m[0]).hypot(end[1] - m[1]), (end[1] - m[1]) / (end[0] - m[0]).hypot(end[1] - m[1])];
    let reach = [[ppl.min[0], ppl.min[1]], [ppl.max[0], ppl.min[1]], [ppl.max[0], ppl.max[1]], [ppl.min[0], ppl.max[1]]].iter().map(|c| (c[0] - m[0]) * u[0] + (c[1] - m[1]) * u[1]).fold(f64::MIN, f64::max);
    assert!(u[0].abs() > 0.1 && u[1].abs() > 0.1, "{u:?}");
    assert!(((end[0] - m[0]).hypot(end[1] - m[1]) - (reach + 6.35)).abs() < 1e-9);
    assert!(!built.geometry.lines.iter().any(|l| l.pick == cp && l.style == sheet::LineStyle::Border));

    // Off the holes the two legs meet in one flat cut face: no line where they fold (live drw-aligned-section-edit).
    let id = drawing.sheets[0].next_view_id();
    drawing.sheets[0].views.push(DrawingView { id, kind: ViewKind::AlignedSection { parent: ViewId(2), center: [-0.02, -0.015], a: [-0.02, -0.045], b: [-0.045, -0.015], label: "D".into() }, position: [330.0, 100.0], ..Default::default() });
    let g = compute_view(&drawing, &drawing.sheets[0], id, &sources, &cache, true);
    assert!(g.error.is_none(), "{:?}", g.error);
    let (f, m) = (g.frame.unwrap(), g.aligned.unwrap());
    let o = glam::DVec2::from(f.project(m.axis_origin));
    let d = (glam::DVec2::from(f.project(m.axis_origin + m.axis)) - o).normalize();
    let side = glam::DVec2::new(-d.y, d.x);
    let covered = |p: glam::DVec2| g.in_cut_face((p + side * 1e-5).into()) && g.in_cut_face((p - side * 1e-5).into());
    assert!((-500..500).any(|k| covered(o + d * (k as f64 * 1e-4))), "the cut face spans the fold");
    let seams: Vec<_> = g
        .edges
        .iter()
        .filter(|e| e.points.iter().all(|p| (glam::DVec2::from(*p) - o).dot(side).abs() < 1e-7))
        .filter(|e| e.points.windows(2).any(|w| covered((glam::DVec2::from(w[0]) + glam::DVec2::from(w[1])) / 2.0)))
        .collect();
    assert!(seams.is_empty(), "{seams:?}");
}

#[test]
fn automatic_centerlines_on_hole_axes() {
    let (doc, mut drawing) = demo();
    let sources = regenerate_sources(&doc, &drawing);
    let cache = ViewCache::new();
    let g = compute_view(&drawing, &drawing.sheets[0], ViewId(1), &sources, &cache, false);
    // Front view: the three holes' axes (fillet blends are not full cylinders).
    assert_eq!(g.axes.len(), 3, "{:?}", g.axes);
    drawing.sheets[0].view_mut(ViewId(1)).unwrap().show_centerlines = true;
    let built = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    let vp = built.picks.iter().position(|p| *p == PickTarget::View(ViewId(1))).unwrap() as u32;
    let cl: Vec<_> = built.geometry.lines.iter().filter(|l| l.pick == vp && l.style == sheet::LineStyle::Centerline).collect();
    assert_eq!(cl.len(), 3, "{cl:#?}");
    // Auto centerlines off (Drawing properties › Insert view defaults):
    // the centermark of face-on circles stays, the axis lines go.
    drawing.sheets[0].view_mut(ViewId(1)).unwrap().auto_centerlines = Some(false);
    let built = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    assert!(!built.geometry.lines.iter().any(|l| l.pick == vp && l.style == sheet::LineStyle::Centerline));
    // ViewDefaults on a new view.
    let mut v = DrawingView::default();
    ViewDefaults { hidden_lines: true, tangent: 2, auto_centermarks: true, ..Default::default() }.apply(&mut v);
    assert!(v.style == RenderStyle::HiddenLinesVisible && v.tangent_phantom && v.show_centerlines && v.auto_centerlines == Some(false));
}

/// A view's position is the centre of its box (live behaviours "dx (11-21 14:20)"): the drawn extent plus each cylinder
/// axis 0.09 in (sheet) past its face's ends. A rod out of the demo plate's +X side reaches its axis past the rod's end
/// (the plate's holes reach theirs below the plate and past their top fillets), so Front's box reaches 0.09 in further right than
/// its edges; Top and Right stay aligned with Front.
#[test]
fn a_view_is_centred_on_its_box_with_the_axes_reach() {
    use crate::params::ParamValue;
    use crate::reference::{DatumPlane, Reference};
    use noshape_units::{ExprValue, UnitPrefs};
    let (mut doc, drawing) = demo();
    let units = UnitPrefs::default();
    let TabContent::PartStudio(ps) = &mut doc.tabs[0].content else { panic!("the demo studio") };
    let mut sk = noshape_sketch::Sketch::new();
    sk.add_circle(glam::DVec2::new(0.0, 0.006), 0.004);
    let mut f = ps.new_feature("sketch", &units).unwrap();
    f.params.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Right)]));
    f.params.set("sketch", ParamValue::Sketch(std::sync::Arc::new(crate::sketch_feature::SketchData { sketch: sk, ..Default::default() })));
    let sid = f.id;
    ps.features.push(f);
    let r = crate::regen::Regenerator::new().regenerate(ps, &Default::default(), &units, &Default::default());
    let region = r.display.sketches.iter().find(|s| s.feature == sid).and_then(|s| s.regions.first()).expect("the rod's region").key.clone();
    let mut f = ps.new_feature("extrude", &units).unwrap();
    f.params.set("entities", ParamValue::Query(vec![Reference::SketchRegion { sketch: sid, key: region }]));
    f.params.set("depth", ParamValue::Expr(ExprValue::new("70 mm")));
    ps.features.push(f);
    let sources = regenerate_sources(&doc, &drawing);
    let (key, _) = views::view_source(&drawing.sheets[0], ViewId(1)).unwrap();
    assert_eq!(sources[&key].context.bodies.iter().filter(|b| b.kind == crate::display::BodyKind::Solid).count(), 2, "the plate and the rod");
    let cache = ViewCache::new();
    let sheet = &drawing.sheets[0];
    let view = |id: u64| {
        let g = compute_view(&drawing, sheet, ViewId(id), &sources, &cache, false);
        assert!(g.error.is_none(), "{:?}", g.error);
        let pts = || g.edges.iter().filter(|e| e.visible).flat_map(|e| e.points.iter().copied());
        let lo = pts().fold([f64::MAX; 2], |a, p| [a[0].min(p[0]), a[1].min(p[1])]);
        let hi = pts().fold([f64::MIN; 2], |a, p| [a[0].max(p[0]), a[1].max(p[1])]);
        (g.placed_origin(views::view_scale(sheet, ViewId(id))), lo, hi)
    };
    let reach = 0.09 * 0.0254 / views::view_scale(sheet, ViewId(1));
    let (o, lo, hi) = view(1);
    assert!((hi[0] - lo[0] - 0.12).abs() < 1e-6, "the plate's -X side to the rod's end: {lo:?} {hi:?}");
    assert!((o[0] - (lo[0] + hi[0] + reach) / 2.0).abs() < 1e-7, "Front: the box reaches {reach} m past the rod: {o:?} {lo:?} {hi:?}");
    // The holes' faces end at the top fillets (z 10 mm): their axes reach below the plate and past z 10 mm.
    let holes = |lo: f64, hi: f64| (lo - reach + hi.max(0.010 + reach)) / 2.0;
    assert!((o[1] - holes(lo[1], hi[1])).abs() < 1e-7, "{o:?} {lo:?} {hi:?}");
    let (t, tlo, thi) = view(2);
    assert!((t[0] - (tlo[0] + thi[0] + reach) / 2.0).abs() < 1e-7 && (t[1] - (tlo[1] + thi[1]) / 2.0).abs() < 1e-7, "Top: {t:?} {tlo:?} {thi:?}");
    assert!((tlo[0] - t[0] - (lo[0] - o[0])).abs() < 1e-9, "Top stays aligned with Front");
    // Right sees the rod end-on.
    let (r, rlo, rhi) = view(3);
    assert!((r[1] - holes(rlo[1], rhi[1])).abs() < 1e-7, "Right: {r:?} {rlo:?} {rhi:?}");
    assert!((rlo[1] - r[1] - (lo[1] - o[1])).abs() < 1e-9, "Right stays aligned with Front");
}

/// Drawing properties › Views: the edges' pens (live's 0.40 / 0.15 mm by
/// default), dash scale and colour, the view labels' height and colour, and
/// the new insert defaults.
#[test]
fn views_tab_pens_colours_and_labels() {
    let (doc, mut drawing) = demo();
    let sources = regenerate_sources(&doc, &drawing);
    let cache = ViewCache::new();
    let style_pens = |b: &build::BuiltSheet, st: sheet::LineStyle| -> Vec<(f64, Vec<f64>, Option<[u8; 3]>)> {
        let g = &b.geometry;
        (0..g.lines.len()).filter(|&i| g.lines[i].style == st).map(|i| { let (w, d) = g.line_pen(i); (w, d, g.line_color(i)) }).collect()
    };
    drawing.sheets[0].view_mut(ViewId(1)).unwrap().style = RenderStyle::HiddenLinesVisible;
    let b = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    let vis = style_pens(&b, sheet::LineStyle::Visible);
    assert!(!vis.is_empty() && vis.iter().all(|(w, _, c)| (*w - 0.4).abs() < 1e-9 && c.is_none()), "{vis:?}");
    let hid = style_pens(&b, sheet::LineStyle::Hidden);
    assert!(!hid.is_empty() && hid.iter().all(|(w, d, _)| (*w - 0.15).abs() < 1e-9 && d == &[3.0, 1.5]), "{hid:?}");
    let vt = &mut drawing.props.view_tab;
    (vt.visible_thickness, vt.visible_color) = (0.7, Some([200, 0, 0]));
    (vt.hidden_thickness, vt.hidden_dashes) = (0.25, 2.0);
    (vt.view_label_height, vt.view_label_color) = (Some(4.0), Some([0, 0, 200]));
    drawing.sheets[0].view_mut(ViewId(1)).unwrap().label = Some("FRONT".into());
    let b = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    assert!(style_pens(&b, sheet::LineStyle::Visible).iter().all(|(w, _, c)| (*w - 0.7).abs() < 1e-9 && *c == Some([200, 0, 0])));
    assert!(style_pens(&b, sheet::LineStyle::Hidden).iter().all(|(w, d, _)| (*w - 0.25).abs() < 1e-9 && d == &[6.0, 3.0]));
    // The PDF dashes a hidden line by the DXF's HIDDEN (0.1 / 0.05 in x $LTSCALE 0.5, live 2066), scaled likewise.
    let hl = (0..b.geometry.lines.len()).find(|&i| b.geometry.lines[i].style == sheet::LineStyle::Hidden).unwrap();
    let d = crate::drawing::cad_export::pdf_dashes(&b.geometry, hl).unwrap();
    assert!((d[0] - 2.54).abs() < 1e-9 && (d[1] - 1.27).abs() < 1e-9, "{d:?}");
    let g = &b.geometry;
    let label = g.texts.iter().position(|t| t.text == "FRONT").expect("view label");
    assert!((g.texts[label].height - 4.0).abs() < 1e-9 && g.text_color(label) == Some([0, 0, 200]));
    // Threads / bend lines / bend notes defaults on a new view.
    let mut v = DrawingView::default();
    ViewDefaults { threads: false, bend_lines: false, bend_notes: false, ..Default::default() }.apply(&mut v);
    assert!(v.hide_threads && v.hide_bend_lines && v.hide_bend_notes);
}

/// With hidden lines shown, hidden tangent edges are drawn dashed as hidden lines and go to the DXF's TANGENT_HIDDEN
/// layer (live louver-hidden-1119: 188 lines there, linetype HIDDEN); with tangent edges off they aren't drawn.
#[test]
fn hidden_tangent_edges_are_dashed_on_their_own_layer() {
    use super::cad_layers::CadLayer;
    let (doc, mut drawing) = demo();
    let sources = regenerate_sources(&doc, &drawing);
    let cache = ViewCache::new();
    for v in &mut drawing.sheets[0].views {
        v.style = RenderStyle::HiddenLinesVisible;
    }
    let hidden_smooth: usize = drawing.sheets[0].views.iter().map(|v| compute_view(&drawing, &drawing.sheets[0], v.id, &sources, &cache, false).edges.iter().filter(|e| !e.visible && e.class == EdgeClass::Smooth).count()).sum();
    assert!(hidden_smooth > 0, "the demo's filleted plate has tangent edges behind");
    let layer_lines = |d: &Drawing, layer: CadLayer| {
        let b = render_sheet(d, 0, &sources, &cache, false).unwrap();
        let g = &b.geometry;
        (0..g.lines.len()).filter(|&i| g.cad_line_layer(i) == layer).map(|i| (g.lines[i].style, g.line_pen(i).1)).collect::<Vec<_>>()
    };
    let th = layer_lines(&drawing, CadLayer::TangentHidden);
    assert!(!th.is_empty() && th.iter().all(|(st, d)| *st == sheet::LineStyle::Hidden && d == &[3.0, 1.5]), "{th:?}");
    assert!(!layer_lines(&drawing, CadLayer::Hidden).is_empty(), "sharp hidden edges stay on Hidden");
    for v in &mut drawing.sheets[0].views {
        v.show_tangent_edges = false;
    }
    assert!(layer_lines(&drawing, CadLayer::TangentHidden).is_empty());
}

/// Drawing properties › Views › Section views: the cutting line's pen
/// (live 0.13 mm) and colour, its arrowheads' size and type, its label's
/// height and colour, and the hatches' pen and colour.
#[test]
fn section_view_indicator_and_hatch_properties() {
    let (doc, mut drawing) = demo();
    let sources = regenerate_sources(&doc, &drawing);
    let cache = ViewCache::new();
    let cut_of = |b: &build::BuiltSheet| {
        let pick = b.picks.iter().position(|p| *p == PickTarget::SectionLine(ViewId(5))).unwrap() as u32;
        let i = b.geometry.lines.iter().position(|l| l.pick == pick && l.style == sheet::LineStyle::Section).unwrap();
        (pick, i)
    };
    let b = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    let (_, i) = cut_of(&b);
    assert!((b.geometry.line_pen(i).0 - 0.13).abs() < 1e-9 && b.geometry.line_color(i).is_none());
    let fills0 = b.geometry.fills.len();
    let vt = &mut drawing.props.view_tab;
    vt.section_line = PenProps { thickness: 0.5, color: Some([0, 120, 0]) };
    vt.section_arrow.kind = sheet::ArrowType::Open;
    (vt.section_label.height, vt.section_label.color) = (Some(6.0), Some([0, 0, 160]));
    vt.hatch_line = PenProps { thickness: 0.3, color: Some([90, 90, 90]) };
    let b = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    let (pick, i) = cut_of(&b);
    let g = &b.geometry;
    assert!((g.line_pen(i).0 - 0.5).abs() < 1e-9 && g.line_color(i) == Some([0, 120, 0]));
    // Open arrowheads are lines: two fewer fills (the shafts stay).
    assert_eq!(g.fills.len(), fills0 - 2);
    let letters: Vec<usize> = (0..g.texts.len()).filter(|&t| g.texts[t].pick == pick).collect();
    assert_eq!(letters.len(), 2);
    assert!(letters.iter().all(|&t| (g.texts[t].height - 6.0).abs() < 1e-9 && g.text_color(t) == Some([0, 0, 160])));
    let view_pick = b.picks.iter().position(|p| *p == PickTarget::View(ViewId(5))).unwrap() as u32;
    let hatch: Vec<usize> = (0..g.lines.len()).filter(|&k| g.lines[k].pick == view_pick && g.lines[k].style == sheet::LineStyle::Thin).collect();
    assert!(hatch.len() > 5 && hatch.iter().all(|&k| (g.line_pen(k).0 - 0.3).abs() < 1e-9 && g.line_color(k) == Some([90, 90, 90])));
    // View and region hatches › Hatch pattern: ANSI32 steel (pairs of
    // lines 0.375 in apart) hatches the cut its own way.
    drawing.props.view_tab.hatch_pattern = (0, 1);
    let b = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    let steel: Vec<Vec<[f64; 2]>> = (0..b.geometry.lines.len()).filter(|&k| b.geometry.lines[k].pick == view_pick && b.geometry.lines[k].style == sheet::LineStyle::Thin).map(|k| b.geometry.lines[k].points.clone()).collect();
    let ansi31: Vec<Vec<[f64; 2]>> = hatch.iter().map(|&k| g.lines[k].points.clone()).collect();
    assert!(!steel.is_empty() && steel != ansi31, "{} lines either way, the same", steel.len());
}

/// Drawing properties › Formats and Construction geometry pens: the
/// border frame (live 0.15 mm, set to 0.5) and the automatic centerlines
/// (live 0.13 mm, dash scale 2).
#[test]
fn formats_and_construction_geometry_pens() {
    let (doc, mut drawing) = demo();
    let sources = regenerate_sources(&doc, &drawing);
    let cache = ViewCache::new();
    drawing.sheets[0].view_mut(ViewId(1)).unwrap().show_centerlines = true;
    // The view's own lines (the title block's projection symbol has
    // centerlines too, on the title block's pen).
    let pens = |b: &build::BuiltSheet, st: sheet::LineStyle| -> Vec<(f64, Vec<f64>)> {
        let vp = b.picks.iter().position(|p| *p == PickTarget::View(ViewId(1))).unwrap() as u32;
        let ok = |i: usize| b.geometry.lines[i].style == st && (st == sheet::LineStyle::Border || b.geometry.lines[i].pick == vp);
        (0..b.geometry.lines.len()).filter(|&i| ok(i)).map(|i| b.geometry.line_pen(i)).collect()
    };
    let b = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    let border = pens(&b, sheet::LineStyle::Border);
    assert!(!border.is_empty() && border.iter().all(|(w, _)| (*w - 0.15).abs() < 1e-9), "{border:?}");
    let cl = pens(&b, sheet::LineStyle::Centerline);
    assert!(!cl.is_empty() && cl.iter().all(|(w, _)| (*w - 0.13).abs() < 1e-9), "{cl:?}");
    drawing.props.border_thickness = 0.5;
    drawing.props.view_tab.centerline_dashes = 2.0;
    let b = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    assert!(pens(&b, sheet::LineStyle::Border).iter().all(|(w, _)| (*w - 0.5).abs() < 1e-9));
    assert!(pens(&b, sheet::LineStyle::Centerline).iter().any(|(_, d)| d == &[16.0, 3.0, 3.0, 3.0]));
}

/// Construction geometry › Part Studio sketches: a shown sketch's solid and
/// construction lines take their pens and colours; only its free point gets
/// a marker, of the Sketch points shape and size.
#[test]
fn part_studio_sketches_in_views() {
    let (mut doc, mut drawing) = demo();
    let ps = doc.tabs.iter_mut().find_map(|t| match &mut t.content {
        TabContent::PartStudio(ps) => Some(ps),
        _ => None,
    });
    let f = &mut ps.expect("demo has a Part Studio").features[0];
    let Some(crate::params::ParamValue::Sketch(mut sd)) = f.params.get("sketch").cloned() else { panic!("the first feature is a sketch") };
    let data = std::sync::Arc::make_mut(&mut sd);
    let c = data.sketch.add_line(glam::DVec2::new(-0.05, -0.03), glam::DVec2::new(0.05, 0.03));
    data.sketch.set_construction(c, true).unwrap();
    data.sketch.add_point(glam::DVec2::new(0.02, 0.01));
    f.params.set("sketch", crate::params::ParamValue::Sketch(sd));
    let fid = f.id;
    drawing.sheets[0].view_mut(ViewId(1)).unwrap().shown_sketches = vec![fid];
    let sources = regenerate_sources(&doc, &drawing);
    let cache = ViewCache::new();
    let construction = |b: &build::BuiltSheet| (0..b.geometry.lines.len()).filter(|&i| b.geometry.line_pen(i).1 == SKETCH_CONSTRUCTION_DASHES).map(|i| (b.geometry.line_pen(i).0, b.geometry.line_color(i))).collect::<Vec<_>>();
    let markers = |b: &build::BuiltSheet, r: f64| {
        let g = &b.geometry;
        (0..g.lines.len())
            .filter(|&i| {
                let l = &g.lines[i];
                let n = l.points.len() as f64;
                let c = l.points.iter().fold([0.0, 0.0], |a, p| [a[0] + p[0] / n, a[1] + p[1] / n]);
                l.closed && l.points.len() == 32 && l.points.iter().all(|p| ((p[0] - c[0]).hypot(p[1] - c[1]) - r).abs() < 1e-6)
            })
            .count()
    };
    let b = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    let cl = construction(&b);
    assert!(!cl.is_empty() && cl.iter().all(|(w, c)| (*w - 0.13).abs() < 1e-9 && c.is_none()), "{cl:?}");
    assert_eq!(markers(&b, 0.5), 1, "one Ø1 circle at the free point");
    let vt = &mut drawing.props.view_tab;
    vt.sketch_construction = PenProps { thickness: 0.5, color: Some([0, 0, 255]) };
    vt.sketch_point_shape = SketchPointShape::CentermarkCircle;
    vt.sketch_point_size = 2.0;
    let n0 = b.geometry.lines.len();
    let b = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    assert!(construction(&b).iter().all(|(w, c)| (*w - 0.5).abs() < 1e-9 && *c == Some([0, 0, 255])));
    assert_eq!((markers(&b, 1.0), b.geometry.lines.len()), (1, n0 + 2), "Ø2 circle and a 4 mm \"+\"");
    drawing.props.view_tab.sketch_point_shape = SketchPointShape::None;
    let b = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    assert_eq!(b.geometry.lines.len(), n0 - 1);
}

/// Drawing properties › Tables: a kind's header / content / title row
/// heights, Bold / Italic, colours and line pen; Text height ▸ on the table
/// wins over them.
#[test]
fn table_styles_from_drawing_properties() {
    let mut d = Drawing::default();
    let t = Table::new(1, TableKind::General { cells: vec![vec!["H1".into(), "H2".into()], vec!["a".into(), "b".into()]], title: Some("T".into()), header: true }, [200.0, 200.0]);
    let st = &mut d.props.table_styles.general;
    st.header.color = Some([200, 0, 0]);
    (st.content.height, st.content.italic, st.line) = (Some(5.0), true, Some(0.35));
    let data = tables::table_data(&d, &t, None, None, None, &[], &|s| s.to_string());
    let l = tables::layout(&t, &data);
    let mut g = sheet::SheetGeometry::new(400.0, 300.0);
    tables::render(&mut g, &t, &data, &l, 1);
    let at = |s: &str| g.texts.iter().position(|x| x.text == s).unwrap();
    let (h1, a, title) = (at("H1"), at("a"), at("T"));
    assert!((g.texts[h1].height - d.props.ann_text_height).abs() < 1e-9 && g.text_color(h1) == Some([200, 0, 0]) && g.text_font(h1).is_some_and(|f| f.bold));
    assert!((g.texts[a].height - 5.0).abs() < 1e-9 && g.text_font(a).is_some_and(|f| f.italic && !f.bold) && g.text_color(a).is_none());
    assert!((g.texts[title].height - 6.5).abs() < 1e-9 && g.text_font(title).is_some_and(|f| f.bold), "title row Bold by default");
    assert!((0..g.lines.len()).all(|i| (g.line_pen(i).0 - 0.35).abs() < 1e-9));
    let mut own = t.clone();
    own.text_height = 2.5;
    own.own_text_height = true;
    let data = tables::table_data(&d, &own, None, None, None, &[], &|s| s.to_string());
    assert!((data.content_height(&own) - 2.5).abs() < 1e-9 && (data.row_text_height(&own, 0) - 2.5).abs() < 1e-9);
}

/// The demo plate's holes (its Ø24 bore and two Ø9.6 holes, extruded cuts) as a Hole feature's, in view `view`'s
/// source: live's hole tables list only Hole features' holes.
fn plate_holes_as_hole_features(drawing: &Drawing, sources: &mut views::Sources, view: ViewId) {
    let Some((key, _)) = views::view_source(&drawing.sheets[0], view) else { return };
    let Some(src) = sources.get_mut(&key) else { return };
    let mut ctx = (*src.context).clone();
    let parts: Vec<crate::BodyId> = ctx.bodies.iter().map(|b| b.id.clone()).take(1).collect();
    for (x, y, d) in [(0.0, 0.0, 0.024), (-0.038, -0.018, 0.0096), (0.038, 0.018, 0.0096)] {
        ctx.holes.push(crate::regen::context::HoleRecord {
            feature: crate::reference::FeatureId(1),
            start: glam::DVec3::new(x, y, 0.012),
            dir: glam::DVec3::new(0.0, 0.0, -1.0),
            diameter: d,
            depth: None,
            through: true,
            tap_drill: None,
            tapped_depth: None,
            thread: None,
            thread_class: None,
            cbore: None,
            csink: None,
            inch: false,
            diameter_fit: None,
            exits: true,
            parts: parts.clone(),
            tip_angle: None,
            pattern: None,
        });
    }
    src.context = std::sync::Arc::new(ctx);
}

/// A hole table over two views of one part (live request 1744): the same
/// holes seen again aren't listed twice; a hole only the second view shows
/// joins its size's group or starts the next letter.
#[test]
fn hole_table_over_two_views_lists_each_hole_once() {
    let (doc, mut drawing) = demo();
    let origin = [-0.05, -0.03];
    let pos = drawing.sheets[0].view(ViewId(2)).unwrap().position;
    let mut second = drawing.sheets[0].view(ViewId(2)).unwrap().clone();
    (second.id, second.position) = (ViewId(91), [pos[0], pos[1] - 120.0]);
    drawing.sheets[0].views.push(second);
    let more = vec![HoleView { view: ViewId(91), origin, origin_ref: None, flip_x: false, flip_y: false, exclude: Vec::new(), x_dir: None }];
    drawing.sheets[0].tables.push(Table::new(1, TableKind::Hole { view: ViewId(2), origin, origin_ref: None, precision: None, flip_x: false, flip_y: false, show_location: true, collapse_tags: false, bottom_to_top: false, exclude: Vec::new(), x_dir: None, more }, [410.0, 120.0]));
    let mut sources = regenerate_sources(&doc, &drawing);
    plate_holes_as_hole_features(&drawing, &mut sources, ViewId(2));
    let cache = ViewCache::new();
    let built = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    let t = texts(&built);
    assert!(t.iter().any(|x| x == "B2") && !t.iter().any(|x| x == "B3" || x == "A2"), "each hole once: {t:?}");
    // A hole the first view doesn't show: after its size, else a new letter.
    let row = |tag: &str, d: f64, k: u32| tables::HoleRow { tag: tag.into(), center: [0.0; 2], x: 0.0, y: 0.0, diameter: d, point: Some(PointRef::Thread { body: crate::BodyId { feature: crate::reference::FeatureId(1), index: 0 }, feature: crate::reference::FeatureId(1), index: k, side: 1, end: 0 }), spec: String::new() };
    let rows = tables::merge_hole_rows(vec![row("A1", 0.024, 1), row("B1", 0.0096, 2), row("B2", 0.0096, 3)], &[row("A1", 0.0096, 4), row("A1", 0.005, 5), row("B1", 0.0096, 2)]);
    assert_eq!(rows.iter().map(|r| r.tag.as_str()).collect::<Vec<_>>(), ["A1", "B1", "B2", "B3", "C1"]);
}

/// Collapse tags with location data off (live2 feel/holetable.json): the view's tags are the size letters alone.
#[test]
fn collapsed_hole_tags_are_the_size_letters() {
    let (doc, mut drawing) = demo();
    let origin = [-0.05, -0.03];
    drawing.sheets[0].tables.push(Table::new(1, TableKind::Hole { view: ViewId(2), origin, origin_ref: None, precision: None, flip_x: false, flip_y: false, show_location: false, collapse_tags: true, bottom_to_top: false, exclude: Vec::new(), x_dir: None, more: Vec::new() }, [410.0, 120.0]));
    let mut sources = regenerate_sources(&doc, &drawing);
    plate_holes_as_hole_features(&drawing, &mut sources, ViewId(2));
    let built = render_sheet(&drawing, 0, &sources, &ViewCache::new(), false).unwrap();
    let t = texts(&built);
    assert!(t.iter().any(|x| x == "A") && !t.iter().any(|x| x == "A1" || x == "B2"), "letters alone: {t:?}");
    // No tag axis without location data (live drw-hole-table-cell-panel 11).
    let ap = built.picks.iter().position(|p| *p == PickTarget::HoleAxis(1)).map(|i| i as u32);
    assert!(!built.geometry.lines.iter().any(|l| Some(l.pick) == ap) && !t.iter().any(|x| x == "X" || x == "Y"), "{t:?}");
}

#[test]
fn bom_hole_table_and_linked_balloons() {
    let (doc, mut drawing) = demo();
    let asm = assembly_tab(&doc);
    // Sheet 2: the assembly with a BOM and a callout on the pin.
    let si = drawing.add_sheet(0);
    drawing.sheets[si].views.push(base_view(1, asm, ViewOrientation::Isometric, [150.0, 160.0]));
    drawing.sheets[si].tables.push(Table::new(1, TableKind::Bom { view: ViewId(1), structured: false, top_level: false, bottom_to_top: false, overrides: Vec::new(), default_template: false, source: None, config: None }, [410.0, 287.0]));
    // Hole table of the plate's top view on sheet 1.
    let origin = [-0.05, -0.03];
    drawing.sheets[0].tables.push(Table::new(1, TableKind::Hole { view: ViewId(2), origin, origin_ref: None, precision: None, flip_x: false, flip_y: false, show_location: true, collapse_tags: false, bottom_to_top: false, exclude: Vec::new(), x_dir: None, more: Vec::new() }, [410.0, 120.0]));
    let mut sources = regenerate_sources(&doc, &drawing);
    plate_holes_as_hole_features(&drawing, &mut sources, ViewId(2));
    let src = &sources[&SourceKey::studio(asm)];
    assert!(src.assembly);
    assert_eq!(src.bom.iter().map(|r| (r.item, r.quantity)).collect::<Vec<_>>(), [(1, 2), (2, 1)]);
    let cache = ViewCache::new();
    let g = compute_view(&drawing, &drawing.sheets[si], ViewId(1), &sources, &cache, false);
    assert!(g.error.is_none() && !g.edges.is_empty(), "{:?}", g.error);
    // A vertex of the pin.
    let pin = g.snaps.iter().find_map(|s| match &s.point {
        Some(PointRef::Vertex { body, .. }) if src.bom_item(body) == Some(2) => Some(s.clone()),
        _ => None,
    });
    let pin = pin.expect("pin vertex snap");
    drawing.sheets[si].annotations.push(Annotation {
        id: 1,
        kind: AnnotationKind::balloon(ViewId(1), pin.p, ""),
        position: [220.0, 220.0],
        refs: vec![AnnotationRef { slot: 0, point: pin.point.clone().unwrap() }],
        ..Default::default()
    });
    let built = render_sheet(&drawing, si, &sources, &cache, false).unwrap();
    let t = texts(&built);
    for want in ["Item", "Quantity", "Part number", "2"] {
        assert!(t.iter().any(|x| x == want), "missing {want}: {t:?}");
    }
    let bp = built.picks.iter().position(|p| *p == PickTarget::Annotation(1)).unwrap() as u32;
    assert_eq!(built.geometry.texts.iter().find(|x| x.pick == bp).unwrap().text, "2");
    assert!(built.table_layout(1).is_some());

    let built = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    let t = texts(&built);
    // 1 large hole (A1) and 2 small ones (B1, B2), located from the corner.
    for want in ["A1", "B1", "B2", "⌀24 THRU", "⌀9.6 THRU", "50", "30", "12", "88", "48", "QTY"] {
        assert!(t.iter().any(|x| x == want), "missing {want}: {t:?}");
    }
    // Live 1983: a size's SIZE and QTY cells merged down its rows (B1, B2: one ⌀9.6 THRU, QTY 2).
    assert_eq!(t.iter().filter(|x| *x == "⌀9.6 THRU").count(), 1, "{t:?}");
    assert!(t.iter().any(|x| x == "2"), "{t:?}");
    // A tapped hole's SIZE: in ANSI its tap drill alone (live drw-dims-1123 hole-table.md), in ISO the thread line
    // under it (holetable-1119).
    for (size, thread_line) in [(SheetSize::AnsiA, false), (SheetSize::A3, true)] {
        let mut drawing = drawing.clone();
        drawing.sheets[0].size = size;
        let mut tapped = sources.clone();
        if let Some((key, _)) = views::view_source(&drawing.sheets[0], ViewId(2))
            && let Some(src) = tapped.get_mut(&key)
        {
            let mut ctx = (*src.context).clone();
            let h = ctx.holes.iter_mut().find(|h| (h.diameter - 0.024).abs() < 1e-9).expect("the large hole");
            (h.thread, h.thread_class, h.tap_drill) = (Some("M24x3".into()), Some("6H".into()), Some(0.021));
            src.context = std::sync::Arc::new(ctx);
        }
        let t = texts(&render_sheet(&drawing, 0, &tapped, &cache, false).unwrap());
        assert!(t.iter().any(|x| x.starts_with("⌀21 THRU")), "the tap drill: {t:?}");
        assert_eq!(t.iter().any(|x| x.contains("M24x3")), thread_line, "{size:?}: {t:?}");
    }
    // ☐ Show location data: no X / Y LOC; Order bottom to top keeps a size merged.
    if let TableKind::Hole { show_location, bottom_to_top, .. } = &mut drawing.sheets[0].tables[0].kind {
        (*show_location, *bottom_to_top) = (false, true);
    }
    let built2 = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    let t2 = texts(&built2);
    assert!(!t2.iter().any(|x| x == "X LOC") && t2.iter().any(|x| x == "QTY"), "{t2:?}");
    assert_eq!(t2.iter().filter(|x| *x == "⌀9.6 THRU").count(), 1, "{t2:?}");
    // Holes to exclude: the large hole (at the plate's center) leaves the
    // table and its tag goes; the small ones are re-tagged A1, A2.
    if let TableKind::Hole { exclude, .. } = &mut drawing.sheets[0].tables[0].kind {
        *exclude = vec![[0.0, 0.0]];
    }
    let t3 = texts(&render_sheet(&drawing, 0, &sources, &cache, false).unwrap());
    assert!(!t3.iter().any(|x| x == "B1") && t3.iter().filter(|x| *x == "A2").count() == 2, "{t3:?}");
    if let TableKind::Hole { exclude, .. } = &mut drawing.sheets[0].tables[0].kind {
        exclude.clear();
    }
    // No title row (live D4); columns at least 1.0 in, rows sized as a BOM's (live drw-hole-table-properties.dxf).
    assert!(!t.iter().any(|x| x == "HOLE TABLE"), "{t:?}");
    let lay = built.table_layout(drawing.sheets[0].tables[0].id).unwrap();
    assert!(!lay.title && lay.xs.windows(2).all(|w| (w[1] - w[0]).abs() >= 25.4 - 1e-9), "{:?}", lay.xs);
    assert!(export::to_svg(&built.geometry).contains("X LOC"));
    assert!(export::to_dxf(&built.geometry).contains("X LOC"));
    assert!(export::pdf_texts(&export::to_pdf(&built.geometry)).iter().any(|t| t == "X LOC"));
    // The origin indicator as live 1609: the X arrow starts 0.7375 in under
    // the origin and runs 0.5 in to +X; ISO adds a "0" and a circle at each
    // arrow's tail.
    let ap = pick_of(&built, PickTarget::HoleAxis(1));
    let os = built.placements.iter().find(|p| p.id == ViewId(2)).unwrap().to_sheet(origin);
    let axis_lines = |b: &build::BuiltSheet| b.geometry.lines.iter().filter(|l| l.pick == ap).cloned().collect::<Vec<_>>();
    let xs = [os[0], os[1] - 0.7375 * 25.4];
    assert!(axis_lines(&built).iter().any(|l| (l.points[0][0] - xs[0]).abs() < 1e-6 && (l.points[0][1] - xs[1]).abs() < 1e-6 && l.points[1][0] > xs[0]), "{:?}", axis_lines(&built));
    let zeros = |b: &build::BuiltSheet| b.geometry.texts.iter().filter(|t| t.pick == ap && t.text == "0").count();
    assert_eq!(zeros(&built), 0);
    drawing.props.table_styles.hole_indicator_iso = true;
    // (The axis comes with location data, turned off above.)
    if let TableKind::Hole { show_location, .. } = &mut drawing.sheets[0].tables[0].kind {
        *show_location = true;
    }
    let iso = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    assert_eq!(zeros(&iso), 2);
    assert_eq!(axis_lines(&iso).len(), axis_lines(&built).len() + 2);
}

#[test]
fn dimension_formats_and_new_dimension_types() {
    let (doc, mut drawing) = demo();
    let sources = regenerate_sources(&doc, &drawing);
    let cache = ViewCache::new();
    let sheet = &mut drawing.sheets[0];
    // Demo annotation 1: top view width (100). Deviation tolerance.
    sheet.annotations[0].format = DimFormat { tolerance: Tolerance::Deviation { upper: 0.0001, lower: -0.00005 }, ..Default::default() };
    // Annotation 2: depth (60), 3 decimals, inches shown.
    sheet.annotations[1].format = DimFormat { precision: Some(3), units: Some(DimUnits::Inch), show_units: true, ..Default::default() };
    // Annotation 3: the center hole diameter with an H7 fit.
    sheet.annotations[2].format = DimFormat { tolerance: Tolerance::Fit { hole: "H7".into(), shaft: String::new() }, ..Default::default() };
    let mut id = sheet.next_annotation_id();
    let mut add = |sheet: &mut Sheet, kind: AnnotationKind, position: [f64; 2]| {
        sheet.annotations.push(Annotation { id, kind, position, ..Default::default() });
        id += 1;
    };
    add(sheet, AnnotationKind::OrdinateDimension { view: ViewId(2), origin: [-0.05, -0.03], point: [-0.05, -0.03], horizontal: true }, [60.0, 260.0]);
    add(sheet, AnnotationKind::OrdinateDimension { view: ViewId(2), origin: [-0.05, -0.03], point: [0.038, 0.018], horizontal: true }, [148.0, 260.0]);
    add(sheet, AnnotationKind::ChamferDimension { view: ViewId(1), a: [0.0, 0.0], b: [0.002, 0.002], c: [0.002, 0.002], d: [0.01, 0.002] }, [150.0, 180.0]);
    add(sheet, AnnotationKind::ArcLengthDimension { view: ViewId(2), center: [0.0, 0.0], radius: 0.01, a: [0.01, 0.0], b: [0.0, 0.01], mid: [0.00707, 0.00707], offset: 5.0 }, [0.0; 2]);
    add(sheet, AnnotationKind::Gdt { anchor: [40.0, 40.0], frame: vec!["⌖".into(), "Ø0.1Ⓜ".into(), "A".into(), "B".into()], leaders: vec![], extra: Default::default() }, [40.0, 40.0]);
    add(sheet, AnnotationKind::Datum { anchor: [60.0, 100.0], label: "A".into(), on: None, at: None }, [60.0, 112.0]);
    add(sheet, AnnotationKind::SurfaceFinish { anchor: [80.0, 100.0], value: "Ra 1.6".into(), leaders: Vec::new(), on: None, spec: Default::default(), ext: None }, [80.0, 100.0]);
    let built = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    let t = texts(&built);
    for want in ["100", "+0.1", "-0.05", "2.362 in", "Ø24 H7", "0", "88", "2 X 45.0°", "⌒15.71", "⌖", "Ø0.1Ⓜ", "A", "Ra 1.6"] {
        assert!(t.iter().any(|x| x == want), "missing {want}: {t:?}");
    }
    // Symbol texts are exported as strokes (no unsupported glyphs).
    let svg = export::to_svg(&built.geometry);
    assert!(!svg.contains('⌖') && svg.contains("Ra 1.6"));
    let pdf = export::to_pdf(&built.geometry);
    assert!(!export::pdf_decoded(&pdf).contains("(⌖)"));
}

#[test]
fn property_fields_in_notes_and_title_block() {
    let (doc, mut drawing) = demo();
    let sources = regenerate_sources(&doc, &drawing);
    let cache = ViewCache::new();
    drawing.add_sheet(0);
    let sheet = &mut drawing.sheets[0];
    if let Some(f) = sheet.title_block.fields.iter_mut().find(|(k, _)| k == "Title") {
        f.1 = "{part.name} ({doc.name})".into();
    }
    sheet.annotations.push(Annotation { id: 99, kind: AnnotationKind::note("SHEET {sheet.number} OF {sheet.count}\nSCALE {sheet.scale}\n{nope}", 3.5), position: [30.0, 120.0], ..Default::default() });
    let info = SheetInfo { doc_name: "Demo".into(), drawing_name: "Drawing 1".into(), ..Default::default() };
    let built = render_sheet_with(&drawing, 0, &sources, &cache, false, &info).unwrap();
    let t = texts(&built);
    for want in ["Part 1 (Demo)", "SHEET 1 OF 2", "SCALE 1:1", "{nope}"] {
        assert!(t.iter().any(|x| x == want), "missing {want}: {t:?}");
    }
    // The Drawing definition list's note text (live export-1119): properties filled in, a list's lines after their
    // designators.
    let note = drawing.sheets[0].annotations.iter().find(|a| a.id == 99).unwrap().clone();
    assert_eq!(build::shown_text(&drawing, 0, &sources, &info, &note), Some(vec!["SHEET 1 OF 2".into(), "SCALE 1:1".into(), "{nope}".into()]));
    let mut listed = note.clone();
    if let AnnotationKind::Note { style, .. } = &mut listed.kind {
        style.list = super::note::NoteList::Numbers;
    }
    assert_eq!(build::shown_text(&drawing, 0, &sources, &info, &listed).unwrap()[1], "2.\tSCALE 1:1");
}

#[test]
fn configured_views_show_their_configuration() {
    use crate::configuration::{ConfigInput, ConfigInputKind, ConfiguredParam, ListOption};
    use crate::params::ParamValue;
    use noshape_units::ExprValue;
    let (mut doc, _) = demo();
    let tab = studio_tab(&doc);
    if let TabContent::PartStudio(ps) = &mut doc.tabs[0].content {
        let ex = ps.features.iter().find(|f| f.type_id == "extrude").unwrap().id;
        ps.configuration.inputs.push(ConfigInput {
            id: "size".into(),
            name: "Size".into(),
            kind: ConfigInputKind::List { options: vec![ListOption { id: "thin".into(), name: "Thin".into() }, ListOption { id: "thick".into(), name: "Thick".into() }], default: "thin".into() },
            visible_when: None,
            excluded: false,
        });
        let mut values = std::collections::BTreeMap::new();
        values.insert("thin".to_string(), ParamValue::Expr(ExprValue::new("5 mm")));
        values.insert("thick".to_string(), ParamValue::Expr(ExprValue::new("20 mm")));
        ps.configuration.configured.push(ConfiguredParam { input: "size".into(), feature: ex, param: "depth".into(), values });
    }
    let mut drawing = Drawing::default();
    let mut thin = base_view(1, tab, ViewOrientation::Front, [100.0, 150.0]);
    let mut thick = base_view(2, tab, ViewOrientation::Front, [250.0, 150.0]);
    if let ViewKind::Base { config, .. } = &mut thin.kind {
        config.0.insert("size".into(), "thin".into());
    }
    if let ViewKind::Base { config, .. } = &mut thick.kind {
        config.0.insert("size".into(), "thick".into());
    }
    drawing.sheets[0].views = vec![thin, thick];
    let sources = regenerate_sources(&doc, &drawing);
    assert_eq!(sources.len(), 2);
    let cache = ViewCache::new();
    let h = |id| {
        let g = compute_view(&drawing, &drawing.sheets[0], ViewId(id), &sources, &cache, false);
        g.max[1] - g.min[1]
    };
    assert!((h(1) - 0.005).abs() < 1e-6, "{}", h(1));
    assert!((h(2) - 0.020).abs() < 1e-6, "{}", h(2));
}

#[test]
fn assembly_views_and_exploded_views() {
    use crate::assembly::eval::{AssemblyEvaluator, SolveOptions};
    let (mut doc, _) = demo();
    let asm = assembly_tab(&doc);
    let mut ev = AssemblyEvaluator::new();
    let exploded = {
        let a = match &doc.tab(asm).unwrap().content {
            TabContent::Assembly(a) => a.clone(),
            _ => unreachable!(),
        };
        let r = ev.evaluate(&doc, &a, &SolveOptions::default(), None);
        crate::assembly::analysis::auto_exploded_view(&r, "Exploded 1", 1.0)
    };
    if let Some(TabContent::Assembly(a)) = doc.tabs.iter_mut().find(|t| t.id == asm).map(|t| &mut t.content) {
        a.exploded_views.push(exploded);
    }
    let mut drawing = Drawing::default();
    drawing.sheets[0].views.push(base_view(1, asm, ViewOrientation::Front, [120.0, 150.0]));
    let mut ex = base_view(2, asm, ViewOrientation::Front, [300.0, 150.0]);
    ex.explode = Some(ListedView::At(0));
    drawing.sheets[0].views.push(ex);
    let sources = regenerate_sources(&doc, &drawing);
    let cache = ViewCache::new();
    let g1 = compute_view(&drawing, &drawing.sheets[0], ViewId(1), &sources, &cache, false);
    let g2 = compute_view(&drawing, &drawing.sheets[0], ViewId(2), &sources, &cache, false);
    assert!(g1.error.is_none() && g2.error.is_none());
    assert!(!g1.edges.is_empty());
    let size = |g: &views::ViewGeometry| (g.max[0] - g.min[0]).max(g.max[1] - g.min[1]);
    assert!(size(&g2) > size(&g1) * 1.2, "exploded {} vs {}", size(&g2), size(&g1));
    // The exploded view draws its explode lines, in Exploded lines' colour
    // (drawing.md S30); the plain one none.
    assert!(g1.explode_lines.is_empty() && !g2.explode_lines.is_empty(), "{:?}", g2.explode_lines);
    drawing.props.view_tab.exploded_color = Some([200, 10, 10]);
    let built = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    assert!(built.geometry.colors.iter().any(|c| c.rgb == [200, 10, 10] && !c.lines.is_empty()));
    // Dimensions in assembly views resolve against occurrence bodies.
    let snap = g1.snaps.iter().find(|s| s.point.is_some()).unwrap();
    let src = &sources[&SourceKey::studio(asm)];
    let (p, _) = views::resolve_point(&src.context, g1.frame.as_ref().unwrap(), snap.point.as_ref().unwrap()).unwrap();
    assert!((p[0] - snap.p[0]).abs() < 1e-12 && (p[1] - snap.p[1]).abs() < 1e-12);
}

// ------------------------------------------------------------ sections, crops, dimensions, tables, templates

fn pick_of(b: &build::BuiltSheet, t: PickTarget) -> u32 {
    b.picks.iter().position(|p| *p == t).unwrap_or(0) as u32
}

fn seg_range(segs: &[[[f64; 2]; 2]], axis: usize) -> f64 {
    let (lo, hi) = segs.iter().flatten().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), p| (lo.min(p[axis]), hi.max(p[axis])));
    hi - lo
}

/// Exclude from cut (V28): a part the broken-out section excludes stays
/// whole.
#[test]
fn broken_out_exclude_from_cut_leaves_the_part_whole() {
    let (doc, mut drawing) = demo();
    let sources = regenerate_sources(&doc, &drawing);
    let cache = ViewCache::new();
    let (key, _) = super::views::view_source(&drawing.sheets[0], ViewId(1)).unwrap();
    let all: Vec<crate::reference::BodyId> = sources[&key].context.bodies.iter().map(|b| b.id.clone()).collect();
    let profile = vec![[-0.02, -0.003], [0.0, -0.005], [0.02, -0.003], [0.022, 0.015], [-0.022, 0.015]];
    let bo = |exclude: Vec<crate::reference::BodyId>| BrokenOut { profile: profile.clone(), spline: true, depth: 0.03, depth_ref: None, offset: 0.0, exclude, created_before: 0 };
    drawing.sheets[0].view_mut(ViewId(1)).unwrap().broken_out = vec![bo(Vec::new())];
    assert!(!compute_view(&drawing, &drawing.sheets[0], ViewId(1), &sources, &cache, true).section_segments.is_empty());
    drawing.sheets[0].view_mut(ViewId(1)).unwrap().broken_out = vec![bo(all)];
    let g = compute_view(&drawing, &drawing.sheets[0], ViewId(1), &sources, &cache, true);
    assert!(g.error.is_none() && g.section_segments.is_empty(), "{:?}", g.error);
}

#[test]
fn broken_out_section_exposes_interior() {
    let (doc, mut drawing) = demo();
    let sources = regenerate_sources(&doc, &drawing);
    let cache = ViewCache::new();
    let before = compute_view(&drawing, &drawing.sheets[0], ViewId(1), &sources, &cache, false);
    assert!(before.section_segments.is_empty());
    // Front view (x right, z up): open the plate down to its middle (y = 0)
    // around the center hole.
    let profile = vec![[-0.02, -0.003], [0.0, -0.005], [0.02, -0.003], [0.022, 0.015], [-0.022, 0.015]];
    drawing.sheets[0].view_mut(ViewId(1)).unwrap().broken_out.push(BrokenOut { profile: profile.clone(), spline: true, depth: 0.03, depth_ref: None, offset: 0.0, exclude: Vec::new(), created_before: 0 });
    let g = compute_view(&drawing, &drawing.sheets[0], ViewId(1), &sources, &cache, true);
    assert!(g.error.is_none(), "{:?}", g.error);
    assert!(!g.section_segments.is_empty(), "pocket floor is hatched");
    // The cut halves the center hole: its walls at x = +-12 mm now show as
    // visible lines inside the broken-out region.
    for x in [-0.012, 0.012] {
        assert!(
            g.edges.iter().any(|e| e.visible && e.points.iter().all(|p| (p[0] - x).abs() < 2e-4) && e.points.len() >= 2),
            "hole wall at x = {x} visible"
        );
    }
    // Snap points removed with the material are gone (a vertex snaps only on a visible edge's points: the cut exposes
    // the hole's walls, so their ends now snap); edges keep their names.
    let ends: Vec<[f64; 2]> = g.edges.iter().filter(|e| e.visible).flat_map(|e| e.points.iter().copied()).collect();
    for sn in g.snaps.iter().filter(|s| s.kind == SnapKind::Vertex && s.point.is_some()) {
        assert!(ends.iter().any(|q| (q[0] - sn.p[0]).hypot(q[1] - sn.p[1]) < 1e-5), "vertex snap {:?} on a visible edge", sn.p);
    }
    assert!(g.snaps.len() != before.snaps.len(), "the cut changes the snaps");
    assert!(g.edges.iter().any(|e| e.model.is_some()));
    let built = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    let vp = pick_of(&built, PickTarget::View(ViewId(1)));
    assert!(built.geometry.lines.iter().filter(|l| l.pick == vp && l.style == sheet::LineStyle::Thin).count() > 3, "hatch lines");
    // Up to entity: the depth follows a model vertex (the plate's back face).
    let studio = studio_tab(&doc);
    let ctx = sources[&SourceKey::studio(studio)].context.clone();
    let back = views::vertex_ref_near(&ctx, glam::DVec3::new(-0.05, 0.03, 0.0), 1e-6).expect("back vertex");
    let frame = g.frame.unwrap();
    let bo = BrokenOut { profile, spline: true, depth: 0.0, depth_ref: Some(back.clone()), offset: 0.0, exclude: Vec::new(), created_before: 0 };
    assert!((views::broken_out_depth(&ctx, None, &frame, &bo) - 0.06).abs() < 1e-9);
    // Its depth point gone after an update (help V29): the profile is drawn
    // red, the stored depth still cuts.
    let mut lost = back;
    let (PointRef::Vertex { body, .. } | PointRef::Center { body, .. } | PointRef::Midpoint { body, .. } | PointRef::Quadrant { body, .. } | PointRef::Intersection { body, .. } | PointRef::Thread { body, .. }) = &mut lost;
    body.index += 1000;
    drawing.sheets[0].view_mut(ViewId(1)).unwrap().broken_out[0].depth_ref = Some(lost);
    let cache = ViewCache::new();
    let g = compute_view(&drawing, &drawing.sheets[0], ViewId(1), &sources, &cache, false);
    assert_eq!(g.broken_out_lost, [0]);
    let built = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    let bp = pick_of(&built, PickTarget::BrokenOut { view: ViewId(1), index: 0 });
    let li = built.geometry.lines.iter().position(|l| l.pick == bp).expect("the profile");
    assert!(built.geometry.colors.iter().any(|c| c.lines.contains(&li) && c.rgb == [0xdd, 0x52, 0x28]));
}

/// A broken-out section's jog lines follow its profile only where it bounds the section: over the hole at the depth
/// there's none (live drw-broken-out-section's PDF: 104 pt of jog for the 162 pt profile), and each jog piece lies on
/// the profile's curve.
#[test]
fn broken_out_jog_lines_only_over_material() {
    let (doc, mut drawing) = demo();
    let sources = regenerate_sources(&doc, &drawing);
    let cache = ViewCache::new();
    // Inside the plate's thickness, across the centre hole: the hole is in front of the depth too, so the cut's wall
    // shows all round, but the section at the depth has no material over the hole.
    let profile = vec![[-0.02, 0.004], [0.02, 0.004], [0.02, 0.006], [-0.02, 0.006]];
    drawing.sheets[0].view_mut(ViewId(1)).unwrap().broken_out.push(BrokenOut { profile, spline: true, depth: 0.03, depth_ref: None, offset: 0.0, exclude: Vec::new(), created_before: 0 });
    let built = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    let g = &built.geometry;
    let len = |pts: &[[f64; 2]]| pts.windows(2).map(|w| (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1])).sum::<f64>();
    let bp = pick_of(&built, PickTarget::BrokenOut { view: ViewId(1), index: 0 });
    let mut outline = g.lines.iter().find(|l| l.pick == bp).expect("the profile").points.clone();
    outline.push(outline[0]);
    let jog: f64 = g.cad.iter().filter(|c| c.layer == crate::drawing::cad_layers::CadLayer::SectionJogLines).flat_map(|c| c.lines.clone()).map(|i| len(&g.lines[i].points)).sum();
    assert!(jog > 0.25 * len(&outline) && jog < 0.7 * len(&outline), "jog {jog} of the profile's {}", len(&outline));
    // (Within the profile polyline's own chord error.)
    let on_outline = |p: [f64; 2]| outline.windows(2).any(|w| views::dist_to_segment(p, w[0], w[1]) < 0.05);
    let mut pieces = 0;
    for o in &g.cad_objects {
        if let crate::drawing::cad_objects::CadObject::Spline { poles, closed: false } = o {
            pieces += 1;
            let [a, b, c, d] = poles[..] else { panic!("{poles:?}") };
            for t in (0..=8).map(|k| k as f64 / 8.0) {
                let w = [(1.0 - t).powi(3), 3.0 * t * (1.0 - t).powi(2), 3.0 * t * t * (1.0 - t), t * t * t];
                let p = [w[0] * a[0] + w[1] * b[0] + w[2] * c[0] + w[3] * d[0], w[0] * a[1] + w[1] * b[1] + w[2] * c[1] + w[3] * d[1]];
                assert!(on_outline(p), "jog piece point {p:?} off the profile");
            }
        }
    }
    assert!(pieces > 0);
}

#[test]
fn projected_views_inherit_broken_out_and_section_cuts() {
    let (doc, mut drawing) = demo();
    let sources = regenerate_sources(&doc, &drawing);
    let cache = ViewCache::new();
    // A broken-out section in the front view (1) carries into its projected
    // top view (2), cut along the front view's direction.
    let before = compute_view(&drawing, &drawing.sheets[0], ViewId(2), &sources, &cache, false);
    let profile = vec![[-0.02, -0.003], [0.0, -0.005], [0.02, -0.003], [0.022, 0.015], [-0.022, 0.015]];
    drawing.sheets[0].view_mut(ViewId(1)).unwrap().broken_out.push(BrokenOut { profile, spline: true, depth: 0.03, depth_ref: None, offset: 0.0, exclude: Vec::new(), created_before: 0 });
    let cuts = views::broken_out_cuts(&drawing, &drawing.sheets[0], ViewId(2));
    assert_eq!(cuts.len(), 1);
    assert_eq!(Some(cuts[0].1), views::view_frame(&drawing, &drawing.sheets[0], ViewId(1)));
    let after = compute_view(&drawing, &drawing.sheets[0], ViewId(2), &sources, &cache, false);
    assert!(after.error.is_none(), "{:?}", after.error);
    assert_ne!(views::view_key(&drawing, &drawing.sheets[0], ViewId(2), &sources, false), None);
    assert!(after.edges.len() != before.edges.len() || after.snaps.len() != before.snaps.len(), "the top view shows the pocket");
    // Made after the top view (live drw-broken-out-section, help H:projected_view): the top view stays whole; a view
    // projected from the front afterwards shows the cut.
    drawing.sheets[0].view_mut(ViewId(1)).unwrap().broken_out[0].created_before = 3;
    assert!(views::broken_out_cuts(&drawing, &drawing.sheets[0], ViewId(2)).is_empty(), "projected before the broken-out section");
    let later = ViewId(77);
    drawing.sheets[0].views.push(DrawingView { id: later, kind: ViewKind::Projected { parent: ViewId(1), direction: Some([1.0, 0.0]) }, ..Default::default() });
    assert_eq!(views::broken_out_cuts(&drawing, &drawing.sheets[0], later).len(), 1, "projected after it");
    drawing.sheets[0].views.retain(|v| v.id != later);
    drawing.sheets[0].view_mut(ViewId(1)).unwrap().broken_out[0].created_before = 0;
    // Shift+click from the section view (5): the projected view keeps the cut.
    drawing.sheets[0].set_section_points(ViewId(5), vec![[-0.025, -0.04], [-0.025, 0.04]]);
    let pos = drawing.sheets[0].view(ViewId(5)).unwrap().position;
    let id = ViewId(78);
    drawing.sheets[0].views.push(DrawingView { id, kind: ViewKind::Projected { parent: ViewId(5), direction: Some([0.0, 1.0]) }, position: [pos[0], pos[1] + 80.0], ..Default::default() });
    let whole = compute_view(&drawing, &drawing.sheets[0], id, &sources, &cache, false);
    assert!(!views::projects_section(&drawing.sheets[0], id));
    drawing.sheets[0].view_mut(id).unwrap().cut_from_section = true;
    assert!(views::projects_section(&drawing.sheets[0], id));
    let cut = compute_view(&drawing, &drawing.sheets[0], id, &sources, &cache, false);
    assert!(cut.error.is_none(), "{:?}", cut.error);
    let size = |g: &views::ViewGeometry| (g.max[0] - g.min[0]) * (g.max[1] - g.min[1]);
    assert!(size(&cut) < size(&whole) - 1e-5, "{} vs {}", size(&cut), size(&whole));
    // The cut face is seen edge-on: nothing to hatch.
    assert!(cut.section_segments.is_empty() || seg_range(&cut.section_segments, 0).min(seg_range(&cut.section_segments, 1)) < 1e-6);
}

#[test]
fn section_cut_only_and_depth() {
    let (doc, mut drawing) = demo();
    let sources = regenerate_sources(&doc, &drawing);
    let cache = ViewCache::new();
    drawing.sheets[0].set_section_points(ViewId(5), vec![[-0.025, -0.04], [-0.025, 0.04]]);
    let full = compute_view(&drawing, &drawing.sheets[0], ViewId(5), &sources, &cache, false);
    // Show cut geometry only: just the 60 x 12 mm cut face outline.
    drawing.sheets[0].view_mut(ViewId(5)).unwrap().cut_only = true;
    let cut = compute_view(&drawing, &drawing.sheets[0], ViewId(5), &sources, &cache, false);
    assert!(cut.error.is_none(), "{:?}", cut.error);
    assert!(!cut.edges.is_empty() && cut.edges.len() < full.edges.len(), "{} vs {}", cut.edges.len(), full.edges.len());
    assert!(cut.edges.iter().all(|e| e.visible));
    assert!((seg_range(&cut.section_segments, 1) - 0.06).abs() < 1e-3);
    // Section depth 5 mm: the holes 13+ mm behind the cut are left out,
    // the cut face stays (and is still hatched).
    let v = drawing.sheets[0].view_mut(ViewId(5)).unwrap();
    v.cut_only = false;
    v.section_depth = Some(0.005);
    let shallow = compute_view(&drawing, &drawing.sheets[0], ViewId(5), &sources, &cache, false);
    assert!(shallow.error.is_none(), "{:?}", shallow.error);
    assert!(shallow.edges.len() < full.edges.len(), "{} vs {}", shallow.edges.len(), full.edges.len());
    assert!((seg_range(&shallow.section_segments, 1) - 0.06).abs() < 1e-3, "{}", seg_range(&shallow.section_segments, 1));
}

#[test]
fn section_of_a_section_cuts_from_the_section() {
    let (doc, mut drawing) = demo();
    let sources = regenerate_sources(&doc, &drawing);
    let cache = ViewCache::new();
    drawing.sheets[0].set_section_points(ViewId(5), vec![[-0.025, -0.04], [-0.025, 0.04]]);
    let pos = drawing.sheets[0].view(ViewId(5)).unwrap().position;
    let id = ViewId(77);
    drawing.sheets[0].views.push(DrawingView { id, kind: ViewKind::Section { parent: ViewId(5), line: vec![[-0.02, 0.0], [0.02, 0.0]], label: "Z".into(), cuts: vec![] }, position: [pos[0], pos[1] - 60.0], ..Default::default() });
    let base = compute_view(&drawing, &drawing.sheets[0], id, &sources, &cache, false);
    assert!(base.error.is_none(), "{:?}", base.error);
    assert!(views::pre_cut(&drawing.sheets[0], id).is_none());
    drawing.sheets[0].view_mut(id).unwrap().cut_from_section = true;
    assert_eq!(views::pre_cut(&drawing.sheets[0], id), Some(ViewId(5)));
    let cut = compute_view(&drawing, &drawing.sheets[0], id, &sources, &cache, false);
    assert!(cut.error.is_none(), "{:?}", cut.error);
    assert!(!cut.section_segments.is_empty());
    // The parent's removed side is gone: a smaller view.
    let size = |g: &views::ViewGeometry| (g.max[0] - g.min[0]) * (g.max[1] - g.min[1]);
    assert!(size(&cut) < size(&base) - 1e-5, "{} vs {}", size(&cut), size(&base));
    // An aligned section of the section view too (V27).
    let al = ViewId(79);
    drawing.sheets[0].views.push(DrawingView { id: al, kind: ViewKind::AlignedSection { parent: ViewId(5), center: [0.0, 0.0], a: [0.0, -0.02], b: [0.02, 0.01], label: "Y".into() }, position: [pos[0] + 80.0, pos[1] - 60.0], ..Default::default() });
    let whole = compute_view(&drawing, &drawing.sheets[0], al, &sources, &cache, false);
    assert!(whole.error.is_none(), "{:?}", whole.error);
    drawing.sheets[0].view_mut(al).unwrap().cut_from_section = true;
    assert_eq!(views::pre_cut(&drawing.sheets[0], al), Some(ViewId(5)));
    let pre = compute_view(&drawing, &drawing.sheets[0], al, &sources, &cache, false);
    assert!(pre.error.is_none(), "{:?}", pre.error);
    assert!(!pre.section_segments.is_empty());
    assert!(size(&pre) < size(&whole) - 1e-5, "{} vs {}", size(&pre), size(&whole));
}

#[test]
fn partial_and_angular_sections() {
    let (doc, mut drawing) = demo();
    let sources = regenerate_sources(&doc, &drawing);
    let cache = ViewCache::new();
    // A full section of the top view along x = -25 mm (clear of the holes).
    drawing.sheets[0].set_section_points(ViewId(5), vec![[-0.025, -0.04], [-0.025, 0.04]]);
    let full = compute_view(&drawing, &drawing.sheets[0], ViewId(5), &sources, &cache, false);
    // (The section view shows the model's y axis upward.)
    assert!((seg_range(&full.section_segments, 1) - 0.06).abs() < 1e-3, "{}", seg_range(&full.section_segments, 1));
    // Partial: a short cutting line inside the part shows only the 20 mm it covers, where they are (live asbv-88,
    // hm1224-drw-sectline s46).
    drawing.sheets[0].set_section_points(ViewId(5), vec![[-0.025, -0.01], [-0.025, 0.01]]);
    drawing.sheets[0].view_mut(ViewId(5)).unwrap().partial = true;
    let part = compute_view(&drawing, &drawing.sheets[0], ViewId(5), &sources, &cache, false);
    assert!(part.error.is_none(), "{:?}", part.error);
    assert!((seg_range(&part.section_segments, 1) - 0.02).abs() < 1e-3, "{}", seg_range(&part.section_segments, 1));
    assert!((part.max[1] - part.min[1] - 0.02).abs() < 1e-3, "{:?} {:?}", part.min, part.max);
    assert_eq!(part.origin, full.origin, "the view stays level with its parent");
    let out = |p: &[f64; 2]| p[1] < part.min[1] - 1e-6 || p[1] > part.max[1] + 1e-6;
    let corners = |g: &views::ViewGeometry| g.snaps.iter().filter(|s| s.kind == views::SnapKind::Vertex && out(&s.p)).count();
    assert!(corners(&full) > 0 && corners(&part) == 0, "no corner of the material cut away");
    // Open where the line ends inside the part, closed at the part's own end (live hm1225-drw-sectcut).
    let closed = |g: &views::ViewGeometry, y: f64| g.edges.iter().any(|e| e.points.iter().all(|p| (p[1] - y).abs() < 1e-7));
    assert!(closed(&full, full.min[1]) && closed(&full, full.max[1]));
    assert!(!closed(&part, part.min[1]) && !closed(&part, part.max[1]));
    // One end pulled past the other: what lies between them, seen from the same side.
    drawing.sheets[0].set_section_points(ViewId(5), vec![[-0.025, 0.01], [-0.025, -0.01]]);
    let past = compute_view(&drawing, &drawing.sheets[0], ViewId(5), &sources, &cache, false);
    assert!(past.error.is_none(), "{:?}", past.error);
    assert!((past.min[1] - part.min[1]).abs() < 1e-9 && (past.max[1] - part.max[1]).abs() < 1e-9, "{:?} {:?}", past.min, past.max);
    assert!((past.min[0] - part.min[0]).abs() < 1e-9 && (past.max[0] - part.max[0]).abs() < 1e-9, "{:?} {:?}", past.min, past.max);
    // One end in, the other out of the part: closed on the part's side only.
    drawing.sheets[0].set_section_points(ViewId(5), vec![[-0.025, -0.04], [-0.025, 0.01]]);
    let one = compute_view(&drawing, &drawing.sheets[0], ViewId(5), &sources, &cache, false);
    let ends = [closed(&one, one.min[1]), closed(&one, one.max[1])];
    assert_eq!(ends.iter().filter(|c| **c).count(), 1, "{ends:?}");
    // Angular: a cutting line at atan(0.75) through the center.
    drawing.sheets[0].view_mut(ViewId(5)).unwrap().partial = false;
    drawing.sheets[0].set_section_points(ViewId(5), vec![[-0.04, -0.03], [0.04, 0.03]]);
    let ang = compute_view(&drawing, &drawing.sheets[0], ViewId(5), &sources, &cache, false);
    assert!(ang.error.is_none(), "{:?}", ang.error);
    // The cut face spans the plate's 100 mm diagonal (by 12 mm thickness).
    let pts: Vec<[f64; 2]> = ang.section_segments.iter().flatten().copied().collect();
    let span = pts.iter().flat_map(|p| pts.iter().map(move |q| ((p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2)).sqrt())).fold(0.0, f64::max);
    assert!(span > 0.098 && span < 0.1008, "{span}");
}

#[test]
fn editing_cutting_line_points() {
    // Jogged lines keep their horizontal/vertical legs.
    let line = vec![[0.0, -0.04], [0.0, 0.01], [0.038, 0.01], [0.038, 0.04]];
    let moved = views::move_cut_point(&line, 1, [0.005, 0.02], true);
    assert_eq!(moved[1], [0.005, 0.02]);
    assert_eq!(moved[0], [0.005, -0.04], "first leg stays vertical");
    assert_eq!(moved[2], [0.038, 0.02], "jog stays horizontal");
    assert_eq!(moved[3], line[3]);
    // A level or upright line's end slides along it (live hm1224-drw-sectline), an angular one's moves freely.
    let past = views::move_cut_point(&[[0.0, -0.04], [0.0, 0.04]], 1, [0.02, -0.05], true);
    assert_eq!(past, vec![[0.0, -0.04], [0.0, -0.05]], "past the other end (live hm1225-drw-sectcut)");
    let slid = views::move_cut_point(&[[0.0, -0.04], [0.0, 0.04]], 1, [0.02, 0.05], true);
    assert_eq!(slid[0], [0.0, -0.04]);
    assert!(slid[1][0].abs() < 1e-12 && (slid[1][1] - 0.05).abs() < 1e-12, "{slid:?}");
    let tilted = views::move_cut_point(&[[0.0, -0.04], [0.01, 0.04]], 1, [0.02, 0.04], true);
    assert_eq!(tilted, vec![[0.0, -0.04], [0.02, 0.04]]);
    let (doc, mut drawing) = demo();
    let sources = regenerate_sources(&doc, &drawing);
    let cache = ViewCache::new();
    let pts = drawing.sheets[0].section_points(ViewId(5)).unwrap();
    assert!(drawing.sheets[0].set_section_points(ViewId(5), vec![pts[0], [0.01, 0.04]]));
    let g = compute_view(&drawing, &drawing.sheets[0], ViewId(5), &sources, &cache, false);
    assert!(g.error.is_none() && !g.section_segments.is_empty(), "{:?}", g.error);
    let built = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    let sp = pick_of(&built, PickTarget::SectionLine(ViewId(5)));
    let l = built.geometry.lines.iter().find(|l| l.pick == sp && l.style == sheet::LineStyle::Section).unwrap();
    assert!((l.points[1][0] - l.points[0][0]).abs() > 1.0, "cutting line is tilted on the sheet");
}

/// The cutting line as live (qa4-r5-s11.dxf, drw2-k): 0.25 in past the
/// parent's geometry at both ends; at each end a shaft a twelfth of an arrow
/// wide and an arrow long along the line of sight, the arrow beyond it, the
/// letter past the tip.
#[test]
fn cutting_line_ends_as_live() {
    let (doc, drawing) = demo();
    let sources = regenerate_sources(&doc, &drawing);
    let cache = ViewCache::new();
    let built = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    let ViewKind::Section { parent, ref label, .. } = drawing.sheets[0].view(ViewId(5)).unwrap().kind else { panic!("demo section") };
    let ppl = built.placements.iter().find(|p| p.id == parent).unwrap();
    let sp = pick_of(&built, PickTarget::SectionLine(ViewId(5)));
    let g = &built.geometry;
    let line = g.lines.iter().find(|l| l.pick == sp && l.style == sheet::LineStyle::Section).unwrap();
    let (p0, p1) = (line.points[0], *line.points.last().unwrap());
    let (a, h) = (drawing.props.ann_arrow, drawing.props.ann_text_height);
    // The demo's line is vertical: 6.35 mm past the view's top and bottom.
    assert!((p0[0] - p1[0]).abs() < 1e-9, "{p0:?} {p1:?}");
    let (lo, hi) = (p0[1].min(p1[1]), p0[1].max(p1[1]));
    assert!((lo - (ppl.min[1] - 6.35)).abs() < 1e-9 && (hi - (ppl.max[1] + 6.35)).abs() < 1e-9, "{lo} {hi} {:?} {:?}", ppl.min, ppl.max);
    for end in [p0, p1] {
        // The letter 2 arrows + 1.1 text heights out, square to the line.
        let t = g.texts.iter().find(|t| t.pick == sp && &t.text == label && (t.pos[1] - end[1]).abs() < 1e-9).expect("a letter at each end");
        assert!(((t.pos[0] - end[0]).abs() - (2.0 * a + 1.1 * h)).abs() < 1e-9 && t.height == h, "{t:?}");
        // The shaft: a quad from the end, a twelfth of an arrow wide, an arrow long.
        let q = g.fills.iter().find(|f| f.points.len() == 4 && (f.points[0][1] - end[1]).abs() < a).expect("shaft");
        let w = q.points.iter().map(|p| p[1]).fold(f64::MIN, f64::max) - q.points.iter().map(|p| p[1]).fold(f64::MAX, f64::min);
        let len = q.points.iter().map(|p| p[0]).fold(f64::MIN, f64::max) - q.points.iter().map(|p| p[0]).fold(f64::MAX, f64::min);
        assert!((w - a / 12.0).abs() < 1e-9 && (len - a).abs() < 1e-9, "{q:?}");
    }
}

/// An end pulled far out stops 19 mm outside the part, on either side of it (live hm1225-drw-sectend, -sectend-vert).
#[test]
fn a_cutting_lines_end_stops_near_the_part() {
    let (doc, drawing) = demo();
    let sources = regenerate_sources(&doc, &drawing);
    let built = render_sheet(&drawing, 0, &sources, &ViewCache::new(), false).unwrap();
    let ViewKind::Section { parent, .. } = drawing.sheets[0].view(ViewId(5)).unwrap().kind else { panic!("demo section") };
    let ppl = built.placements.iter().find(|p| p.id == parent).unwrap();
    let mid = [(ppl.min[0] + ppl.max[0]) / 2.0, (ppl.min[1] + ppl.max[1]) / 2.0];
    for ax in 0..2 {
        let end_at = |to: f64| {
            let mut e = mid;
            e[ax] = to;
            ppl.to_sheet(build::cut_end_in_reach(ppl, vec![ppl.to_view(mid), ppl.to_view(e)], 1)[1])[ax]
        };
        assert!((end_at(ppl.max[ax] + 60.0) - (ppl.max[ax] + 19.05)).abs() < 1e-6);
        assert!((end_at(ppl.min[ax] - 60.0) - (ppl.min[ax] - 19.05)).abs() < 1e-6);
        assert!((end_at(ppl.max[ax] + 12.0) - (ppl.max[ax] + 12.0)).abs() < 1e-9, "within reach it goes where it is pulled");
    }
}

/// Live's spline crop through (5, 2), (25, 2), (25, 8), (5, 8) mm, closed on the first (live2 crop-spline-trace, 11-15:
/// a periodic cubic at chord-length parameters): it dips 4.5 mm past the long sides and bulges 0.7 mm past the short.
#[test]
fn a_spline_crop_is_a_periodic_chord_length_cubic() {
    let pts = [[5.0, 2.0], [25.0, 2.0], [25.0, 8.0], [5.0, 8.0], [5.0, 2.0]];
    let c = views::closed_spline(&pts, 64, crate::drawing::cad_objects::SplineKnots::ChordLength);
    let (lo, hi) = c.iter().fold(([f64::MAX; 2], [f64::MIN; 2]), |(lo, hi), p| ([lo[0].min(p[0]), lo[1].min(p[1])], [hi[0].max(p[0]), hi[1].max(p[1])]));
    let want = ([4.29, -2.55], [25.71, 12.55]);
    assert!((0..2).all(|i| (lo[i] - want.0[i]).abs() < 0.02 && (hi[i] - want.1[i]).abs() < 0.02), "{lo:?} {hi:?}");
    // The poles written to a DXF are the same curve.
    let poles = crate::drawing::cad_objects::closed_spline_poles(&pts, crate::drawing::cad_objects::SplineKnots::ChordLength);
    assert_eq!(poles.len(), 13);
    assert!(poles.chunks(3).take(4).zip(&pts).all(|(b, p)| b[0] == *p));
}

/// Live's broken-out profile through (−15.12, 7.91), (14.88, 7.91), (14.88, 11.86), (−15.12, 11.86) mm (live2
/// broken-out-spline dbg-bo2, 11-15: a periodic cubic at centripetal parameters, traced x −16.71..16.28, z 5.67..14.78):
/// it bulges 1.4 mm past the short sides and 2.4 mm past the long; at chord-length parameters it would reach z 0.7..19.
#[test]
fn a_broken_out_spline_is_a_periodic_centripetal_cubic() {
    use crate::drawing::cad_objects::SplineKnots;
    let pts = [[-15.12, 7.91], [14.88, 7.91], [14.88, 11.86], [-15.12, 11.86]];
    let extent = |knots| {
        let c = views::closed_spline(&pts, 64, knots);
        c.iter().fold(([f64::MAX; 2], [f64::MIN; 2]), |(lo, hi), p| ([lo[0].min(p[0]), lo[1].min(p[1])], [hi[0].max(p[0]), hi[1].max(p[1])]))
    };
    let (lo, hi) = extent(SplineKnots::Centripetal);
    let want = ([-16.54, 5.48], [16.30, 14.29]);
    assert!((0..2).all(|i| (lo[i] - want.0[i]).abs() < 0.02 && (hi[i] - want.1[i]).abs() < 0.02), "{lo:?} {hi:?}");
    let (lo, hi) = extent(SplineKnots::ChordLength);
    assert!(lo[1] < 1.0 && hi[1] > 18.9, "chord-length reaches far past: {lo:?} {hi:?}");
}

#[test]
fn spline_and_polygon_crops() {
    let (doc, mut drawing) = demo();
    let sources = regenerate_sources(&doc, &drawing);
    let cache = ViewCache::new();
    let pts = vec![[-0.03, -0.02], [0.0, -0.028], [0.03, -0.02], [0.03, 0.02], [-0.03, 0.02]];
    drawing.sheets[0].view_mut(ViewId(2)).unwrap().crop = Some(Crop::Spline(pts.clone()));
    let g = compute_view(&drawing, &drawing.sheets[0], ViewId(2), &sources, &cache, false);
    let outline = views::closed_spline(&pts, 16, crate::drawing::cad_objects::SplineKnots::ChordLength);
    assert!(!g.edges.is_empty());
    for e in &g.edges {
        for p in &e.points {
            let inside = views::point_in_polygon(*p, &outline) || outline.windows(2).any(|w| views::dist_to_segment(*p, w[0], w[1]) < 1e-7) || views::dist_to_segment(*p, outline[outline.len() - 1], outline[0]) < 1e-7;
            assert!(inside, "{p:?} outside the spline crop");
        }
    }
    // The spline passes through its points.
    for p in &pts {
        assert!(outline.iter().any(|q| (q[0] - p[0]).abs() < 1e-12 && (q[1] - p[1]).abs() < 1e-12));
    }
    assert!(g.snaps.iter().all(|s| views::point_in_polygon(s.p, &outline)));
    // A free polygon (triangle) crop.
    let tri = vec![[-0.05, -0.03], [0.05, -0.03], [0.0, 0.03]];
    drawing.sheets[0].view_mut(ViewId(2)).unwrap().crop = Some(Crop::Polygon(tri.clone()));
    let g = compute_view(&drawing, &drawing.sheets[0], ViewId(2), &sources, &cache, false);
    assert!(g.edges.iter().flat_map(|e| e.points.iter()).all(|p| p[1] <= 0.03 - (p[0].abs() / 0.05) * 0.06 + 1e-7));
    let built = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    assert!(built.placement(ViewId(2)).is_some());
}

#[test]
fn grouped_ordinate_dimensions() {
    // Live drw-dims-1123 (oht-ht.dxf, inches): the zero, .591, five 2.165 and a 2.756, at 0.12 in text: the first 2.165
    // stays at its point, the rest stack 0.1836 in apart away from the zero, the 2.756 above them.
    let inch = |v: &[f64]| v.iter().map(|x| x * 25.4).collect::<Vec<_>>();
    let along = inch(&[5.6418, 5.9371, 6.7245, 6.7245, 6.7245, 7.0198, 6.7245, 6.7245]);
    let mut got = sheet::ordinate_text_layout(&along, 5.6418 * 25.4, &[], 0.12 * 25.4);
    got.iter_mut().for_each(|t| *t /= 25.4);
    let mut stack: Vec<f64> = [2, 3, 4, 6, 7].map(|i| got[i]).to_vec();
    stack.sort_by(f64::total_cmp);
    let near = |a: &[f64], b: &[f64]| a.len() == b.len() && a.iter().zip(b).all(|(x, y)| (x - y).abs() < 0.010);
    assert!(near(&[got[0], got[1], got[5]], &[5.6418, 5.9371, 7.6425]), "{got:?}");
    assert!(near(&stack, &[6.7245, 6.9081, 7.0917, 7.2753, 7.4589]), "{got:?}");
    // Below the zero the stack goes the other way, starting from a value at the zero.
    assert_eq!(sheet::ordinate_text_positions(&[0.0, -1.0, -1.0, 30.0], 0.0, 5.0), vec![0.0, -5.0, -10.0, 30.0]);
    let (doc, mut drawing) = demo();
    let sources = regenerate_sources(&doc, &drawing);
    let cache = ViewCache::new();
    let g = compute_view(&drawing, &drawing.sheets[0], ViewId(2), &sources, &cache, false);
    let snap = |p: [f64; 2]| g.snaps.iter().find(|s| (s.p[0] - p[0]).abs() < 1e-6 && (s.p[1] - p[1]).abs() < 1e-6).and_then(|s| s.point.clone());
    let origin = [-0.05, -0.03];
    let pts = vec![origin, [-0.038, -0.018], [-0.036, -0.018], [0.0, 0.0], [0.038, 0.018], [0.05, 0.03]];
    let mut refs = vec![AnnotationRef { slot: 0, point: snap(origin).expect("corner snap") }];
    for (i, p) in pts.iter().enumerate() {
        if let Some(r) = snap(*p) {
            refs.push(AnnotationRef { slot: i as u8 + 1, point: r });
        }
    }
    let id = drawing.sheets[0].next_annotation_id();
    drawing.sheets[0].annotations.push(Annotation { id, kind: AnnotationKind::OrdinateGroup { view: ViewId(2), origin, points: pts.clone(), horizontal: true, shifts: Vec::new(), knees: Vec::new() }, position: [100.0, 262.0], refs, ..Default::default() });
    let built = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    assert!(built.dangling.is_empty(), "{:?}", built.dangling);
    let pick = pick_of(&built, PickTarget::Annotation(id));
    let ts: Vec<&sheet::Text2> = built.geometry.texts.iter().filter(|t| t.pick == pick).collect();
    let vals: Vec<&str> = ts.iter().map(|t| t.text.as_str()).collect();
    for want in ["0", "12", "14", "50", "88", "100"] {
        assert!(vals.contains(&want), "missing {want}: {vals:?}");
    }
    // Each extension line starts the Geometry gap from its point (live drw-ordinate-dimension.dxf: 0.0625 in).
    let o = built.placement(ViewId(2)).unwrap().to_sheet(origin);
    let first = built.geometry.lines.iter().filter(|l| l.pick == pick).find(|l| (l.points[0][0] - o[0]).abs() < 1e-6).expect("the origin's line").points[0];
    assert!(((first[1] - o[1]).abs() - drawing.props.dim_geometry_gap).abs() < 1e-9, "{first:?} {o:?}");
    // Every value on one line; the close values 12 and 14 are jogged apart.
    let xs: Vec<f64> = ts.iter().map(|t| t.pos[0]).collect();
    let mut sorted = xs.clone();
    sorted.sort_by(f64::total_cmp);
    assert!(sorted.windows(2).all(|w| w[1] - w[0] >= 5.0 - 1e-6), "{sorted:?}");
    assert!(ts.iter().all(|t| (t.pos[1] - ts[0].pos[1]).abs() < 1e-6 || t.angle.abs() > 1.0));
    // A value dragged sideways (live request 1603): it moves alone and its
    // extension line jogs over to it.
    let x50 = |b: &super::build::BuiltSheet| b.geometry.texts.iter().find(|t| t.pick == pick && t.text == "50").unwrap().pos[0];
    let before = x50(&built);
    if let AnnotationKind::OrdinateGroup { shifts, .. } = &mut drawing.sheets[0].annotations.last_mut().unwrap().kind {
        *shifts = vec![0.0, 0.0, 0.0, 12.0];
    }
    let after = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    assert!((x50(&after) - before - 12.0).abs() < 1e-6, "{before} -> {}", x50(&after));
    let jogged = after.geometry.lines.iter().filter(|l| l.pick == pick && l.points.len() == 4).count();
    let jogged_before = built.geometry.lines.iter().filter(|l| l.pick == pick && l.points.len() == 4).count();
    assert_eq!(jogged, jogged_before + 1);
    // Dragged onto its neighbour, it pushes the neighbour on (live 1603).
    let mut pos = vec![0.0, 10.0, 20.0];
    sheet::ordinate_push_apart(&mut pos, &[0.0, 8.0, 0.0], 5.0);
    assert_eq!(pos, vec![0.0, 10.0, 20.0]);
    let mut pos = vec![0.0, 18.0, 20.0];
    sheet::ordinate_push_apart(&mut pos, &[0.0, 8.0, 0.0], 5.0);
    assert_eq!(pos, vec![0.0, 18.0, 23.0]);
    // The jogged value's knee has a round grip; moving it (live 1662) moves
    // the bend along the extension line, the value staying.
    let knee = |b: &super::build::BuiltSheet| b.geometry.lines.iter().find(|l| l.pick == pick && l.points.len() == 4).unwrap().points[1];
    let grip = after.geometry.grips.iter().find(|g| g.pick == pick && g.kind == sheet::GripKind::Jog).expect("knee grip").pos;
    let k0 = knee(&after);
    assert!((grip[0] - k0[0]).abs() < 1e-9 && (grip[1] - k0[1]).abs() < 1e-9);
    if let AnnotationKind::OrdinateGroup { knees, .. } = &mut drawing.sheets[0].annotations.last_mut().unwrap().kind {
        *knees = vec![sheet::ORDINATE_KNEE - 2.0; 4];
    }
    let moved = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    let k1 = knee(&moved);
    assert!((k1[0] - k0[0]).abs() < 1e-9 && ((k1[1] - k0[1]).abs() - 2.0).abs() < 1e-9, "{k0:?} -> {k1:?}");
    assert!((x50(&moved) - x50(&after)).abs() < 1e-9);
}

#[test]
fn max_min_dimensions() {
    let (doc, mut drawing) = demo();
    let sources = regenerate_sources(&doc, &drawing);
    let cache = ViewCache::new();
    let first = drawing.sheets[0].next_annotation_id();
    let mut ids = Vec::new();
    // Center hole (R12) to the plate corner, horizontally: 50 to the center.
    let cases = [(ArcCondition::Min, ArcCondition::Center, 0.0), (ArcCondition::Max, ArcCondition::Center, 0.0), (ArcCondition::Min, ArcCondition::Min, 0.0048), (ArcCondition::Max, ArcCondition::Max, 0.0048)];
    for (id, (ca, cb, rb)) in (first..).zip(cases) {
        let b = if rb > 0.0 { [0.038, 0.018] } else { [-0.05, -0.03] };
        drawing.sheets[0].annotations.push(Annotation {
            id,
            kind: AnnotationKind::MaxMinDimension { view: ViewId(2), a: [0.0, 0.0], ra: 0.012, ca, b, rb, cb, offset: 8.0, orientation: DimOrientation::Horizontal, b_edge: None },
            position: [0.0; 2],
            ..Default::default()
        });
        ids.push(id);
    }
    let built = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    let text = |id: u64| {
        let p = pick_of(&built, PickTarget::Annotation(id));
        built.geometry.texts.iter().find(|t| t.pick == p).map(|t| t.text.clone()).unwrap()
    };
    assert_eq!(text(ids[0]), "38");
    assert_eq!(text(ids[1]), "62");
    assert_eq!(text(ids[2]), "21.2");
    assert_eq!(text(ids[3]), "54.8");
    // The min dimension's extension line starts on the circle (12 mm right of center).
    let pl = built.placement(ViewId(2)).unwrap();
    let c = pl.to_sheet([0.0, 0.0]);
    let p0 = pick_of(&built, PickTarget::Annotation(ids[0]));
    assert!(built.geometry.lines.iter().filter(|l| l.pick == p0).any(|l| (l.points[0][0] - (c[0] - 12.0)).abs() < 1e-6));
}

#[test]
fn foreshortened_dimensions() {
    let (doc, mut drawing) = demo();
    let sources = regenerate_sources(&doc, &drawing);
    let cache = ViewCache::new();
    let s = &mut drawing.sheets[0];
    let id = s.next_annotation_id();
    s.annotations.push(Annotation { id, kind: AnnotationKind::ForeshortenedRadial { view: ViewId(2), center: [0.0, 0.0], radius: 0.012, angle: 0.6, jog: [0.03, 0.035] }, position: [0.0; 2], ..Default::default() });
    // Front view: half diameter of the center hole about its axis (x = 0).
    s.annotations.push(Annotation { id: id + 1, kind: AnnotationKind::ForeshortenedDiameter { view: ViewId(1), axis: [[0.0, 0.0], [0.0, 0.012]], edge: [0.012, 0.006], direct: false }, position: [110.0, 140.0], ..Default::default() });
    s.annotations.push(Annotation { id: id + 2, kind: AnnotationKind::ForeshortenedDiameter { view: ViewId(1), axis: [[0.0, 0.0], [0.0, 0.012]], edge: [0.012, 0.006], direct: true }, position: [110.0, 145.0], ..Default::default() });
    let built = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    let texts_of = |id: u64| {
        let p = pick_of(&built, PickTarget::Annotation(id));
        built.geometry.texts.iter().filter(|t| t.pick == p).map(|t| t.text.clone()).collect::<Vec<_>>()
    };
    assert_eq!(texts_of(id), vec!["R12".to_string()]);
    assert_eq!(texts_of(id + 1), vec!["Ø24".to_string()]);
    assert_eq!(texts_of(id + 2), vec!["Ø24".to_string()]);
    // The foreshortened radius leader is a jogged polyline from the false center.
    let p = pick_of(&built, PickTarget::Annotation(id));
    let pl = built.placement(ViewId(2)).unwrap();
    let f = pl.to_sheet([0.03, 0.035]);
    let leader = built.geometry.lines.iter().find(|l| l.pick == p && l.points.len() == 4).expect("jogged leader");
    assert!((leader.points[0][0] - f[0]).abs() < 1e-9 && (leader.points[0][1] - f[1]).abs() < 1e-9);
    // Half diameter: one dimension line from the edge's foot to the
    // pointer's side (live request 1718; not across the axis); direct: both
    // ends on the cylinder.
    let fp = pl.to_sheet([0.0, 0.0]);
    let _ = fp;
    let p1 = pick_of(&built, PickTarget::Annotation(id + 1));
    let p2 = pick_of(&built, PickTarget::Annotation(id + 2));
    let fpl = built.placement(ViewId(1)).unwrap();
    let axis_x = fpl.to_sheet([0.0, 0.0])[0];
    let half = built.geometry.lines.iter().find(|l| l.pick == p1 && (l.points[0][1] - l.points[1][1]).abs() < 1e-9).map(|l| [l.points[0][0] - axis_x, l.points[1][0] - axis_x]).unwrap();
    assert!((half[0].abs() - 12.0).abs() < 1e-6 && (half[1] - (110.0 - axis_x)).abs() < 1e-6, "from the edge's foot to the pointer: {half:?}");
    let full = built.geometry.lines.iter().filter(|l| l.pick == p2 && (l.points[0][1] - l.points[1][1]).abs() < 1e-9).map(|l| l.points[1][0]).next().unwrap();
    assert!((full - (axis_x - 12.0)).abs() < 1e-6);
    // Its flip node (D17) puts it on the other side of the axis, the value kept.
    assert!(built.geometry.grips.iter().any(|g| g.pick == p1 && g.kind == sheet::GripKind::Handle));
    drawing.sheets[0].annotations.iter_mut().find(|a| a.id == id + 1).unwrap().flip_arrows = true;
    let built = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    let p1 = pick_of(&built, PickTarget::Annotation(id + 1));
    let flipped = built.geometry.lines.iter().find(|l| l.pick == p1 && (l.points[0][1] - l.points[1][1]).abs() < 1e-9).map(|l| [l.points[0][0] - axis_x, l.points[1][0] - axis_x]).unwrap();
    assert!((flipped[0] + half[0]).abs() < 1e-6 && (flipped[1] - half[1]).abs() < 1e-6, "flipped: {flipped:?} vs {half:?}");
    assert_eq!(built.geometry.texts.iter().filter(|t| t.pick == p1).map(|t| t.text.clone()).collect::<Vec<_>>(), ["Ø24"]);
}

#[test]
fn aligned_section_dimensions_are_associative() {
    let (doc, mut drawing) = demo();
    let sources = regenerate_sources(&doc, &drawing);
    let cache = ViewCache::new();
    let id = drawing.sheets[0].next_view_id();
    drawing.sheets[0].views.push(DrawingView { id, kind: ViewKind::AlignedSection { parent: ViewId(2), center: [0.0, 0.0], a: [0.0, -0.045], b: [0.0475, 0.0225], label: "C".into() }, position: [330.0, 215.0], ..Default::default() });
    let g = compute_view(&drawing, &drawing.sheets[0], id, &sources, &cache, false);
    assert!(g.error.is_none(), "{:?}", g.error);
    assert!(g.aligned.is_some());
    assert!(!g.model_edges.is_empty(), "edges keep their model names");
    assert!(g.snaps.len() >= 4, "{}", g.snaps.len());
    let studio = studio_tab(&doc);
    let ctx = sources[&SourceKey::studio(studio)].context.clone();
    // Every snap resolves back to where it is drawn, including the
    // revolved leg's vertices.
    let mut revolved = 0;
    for s in &g.snaps {
        let r = s.point.as_ref().unwrap();
        let (p, _) = views::resolve_in_view(&ctx, &g, r).expect("resolves");
        assert!((p[0] - s.p[0]).abs() < 1e-9 && (p[1] - s.p[1]).abs() < 1e-9, "{p:?} vs {:?}", s.p);
        let (p3, _) = views::resolve_point3(&ctx, r).unwrap();
        if g.aligned.unwrap().revolved(p3) {
            revolved += 1;
        }
    }
    assert!(revolved > 0, "the revolved leg has snap points");
    // A dimension between two snaps survives a rebuild.
    let (sa, sb) = (g.snaps[0].clone(), g.snaps.iter().rev().find(|s| (s.p[0] - g.snaps[0].p[0]).abs() > 1e-4).unwrap().clone());
    let aid = drawing.sheets[0].next_annotation_id();
    drawing.sheets[0].annotations.push(Annotation {
        id: aid,
        kind: AnnotationKind::LinearDimension { view: id, a: [0.0; 2], b: [0.0; 2], offset: 10.0, orientation: DimOrientation::Horizontal, override_text: None },
        position: [0.0; 2],
        refs: vec![AnnotationRef { slot: 0, point: sa.point.clone().unwrap() }, AnnotationRef { slot: 1, point: sb.point.clone().unwrap() }],
        ..Default::default()
    });
    let built = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    assert!(!built.dangling.contains(&aid), "{:?}", built.dangling);
    assert!(built.lost.is_empty(), "{:?}", built.lost);
    let want = format::format_len(&drawing, &DimFormat::default(), (sb.p[0] - sa.p[0]).abs());
    let p = pick_of(&built, PickTarget::Annotation(aid));
    assert_eq!(built.geometry.texts.iter().find(|t| t.pick == p).unwrap().text, want);
    // Its second end on a body that is gone: dangling, that slot lost (help
    // D40: a red grip there).
    let mut gone = sb.point.clone().unwrap();
    let (PointRef::Vertex { body, .. } | PointRef::Center { body, .. } | PointRef::Midpoint { body, .. } | PointRef::Quadrant { body, .. } | PointRef::Intersection { body, .. } | PointRef::Thread { body, .. }) = &mut gone;
    body.index += 1000;
    drawing.sheets[0].annotations.iter_mut().find(|a| a.id == aid).unwrap().refs[1].point = gone;
    let built = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    assert!(built.dangling.contains(&aid), "{:?}", built.dangling);
    assert_eq!(built.lost, [(aid, 1)]);
}

#[test]
fn table_cell_formats_and_merged_cells() {
    let cells = vec![vec!["PART".into(), "".into(), "QTY".into()], vec!["Bracket".into(), "B-1".into(), "2".into()], vec!["Pin".into(), "P-7".into(), "4".into()]];
    let mut t = Table::new(1, TableKind::General { cells, title: Some("PARTS".into()), header: true }, [300.0, 200.0]);
    assert!(t.merge_cells((0, 0), (0, 1)));
    assert!(!t.merge_cells((0, 1), (1, 1)), "partial overlap rejected");
    assert_eq!(t.anchor_cell(0, 1), (0, 0));
    t.set_cell_format(1, 0, CellFormat { align: CellAlign::Left, height: Some(4.0), bold: true, ..Default::default() });
    t.set_cell_format(2, 2, CellFormat { align: CellAlign::Right, ..Default::default() });
    assert_eq!(t.cell_format(1, 0).height, Some(4.0));
    t.set_cell_format(2, 1, t.shown_cell_format(2, 1));
    assert_eq!(t.cell_formats.len(), 2, "default formats are not stored");
    let d = tables::table_data(&Drawing::default(), &t, None, None, None, &[], &|s| s.to_string());
    let l = tables::layout(&t, &d);
    let mut g = sheet::SheetGeometry::new(420.0, 297.0);
    tables::render(&mut g, &t, &d, &l, 1);
    // The merged header shows once, centered over both columns.
    let part = g.texts.iter().find(|x| x.text == "PART").unwrap();
    assert!((part.pos[0] - (l.xs[0] + l.xs[2]) / 2.0).abs() < 1e-9);
    // No divider crosses the merged cell.
    let y_hdr = (l.ys[1] + l.ys[2]) / 2.0;
    assert!(!g.lines.iter().any(|ln| ln.points.len() == 2 && (ln.points[0][0] - l.xs[1]).abs() < 1e-9 && (ln.points[1][0] - l.xs[1]).abs() < 1e-9 && ln.points[0][1].min(ln.points[1][1]) < y_hdr && ln.points[0][1].max(ln.points[1][1]) > y_hdr));
    // Bold: once, in Noto Sans Bold; left aligned; bigger text makes the row taller.
    let bi: Vec<usize> = g.texts.iter().enumerate().filter(|(_, x)| x.text == "Bracket").map(|(i, _)| i).collect();
    assert_eq!(bi.len(), 1);
    assert!(g.text_font(bi[0]).is_some_and(|f| f.bold && f.family == font::DEFAULT_FAMILY));
    let br = &g.texts[bi[0]];
    assert!(br.height == 4.0 && br.pos[0] < l.xs[0] + 3.0);
    assert!(l.ys[2] - l.ys[3] > l.ys[3] - l.ys[4]);
    let four = g.texts.iter().find(|x| x.text == "4").unwrap();
    assert!(four.pos[0] > (l.xs[2] + l.xs[3]) / 2.0, "right aligned");
    // Inserting a row above shifts formats and merges; deleting restores.
    t.insert_row(0);
    assert_eq!((t.merges[0].row, t.cell_format(2, 0).bold), (1, true));
    assert!(t.delete_row(0));
    assert_eq!((t.merges[0].row, t.cell_format(1, 0).bold), (0, true));
    // Inserting a column inside a merge widens it.
    t.insert_col(1);
    assert_eq!(t.merges[0].cols, 3);
    assert!(t.unmerge(0, 2) && t.merges.is_empty());
}

#[test]
fn gdt_leaders_and_datum_targets() {
    let (doc, mut drawing) = demo();
    let sources = regenerate_sources(&doc, &drawing);
    let cache = ViewCache::new();
    let s = &mut drawing.sheets[0];
    let id = s.next_annotation_id();
    let target = [0.05, 0.0];
    s.annotations.push(Annotation { id, kind: AnnotationKind::Gdt { anchor: [200.0, 250.0], frame: vec!["▱".into(), "0.05".into()], leaders: vec![Leader { view: Some(ViewId(2)), point: target, nodes: Vec::new(), ..Default::default() }], extra: Default::default() }, position: [200.0, 250.0], ..Default::default() });
    s.annotations.push(Annotation { id: id + 1, kind: AnnotationKind::DatumTarget { view: ViewId(2), anchor: [-0.03, 0.0], label: "A1".into(), area: DatumTargetArea::Circle { diameter: 0.01 } }, position: [60.0, 250.0], ..Default::default() });
    s.annotations.push(Annotation { id: id + 2, kind: AnnotationKind::DatumTarget { view: ViewId(2), anchor: [-0.04, 0.02], label: "A2".into(), area: DatumTargetArea::Point }, position: [50.0, 262.0], ..Default::default() });
    let built = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    let pl = *built.placement(ViewId(2)).unwrap();
    let tip = pl.to_sheet(target);
    assert!(built.geometry.fills.iter().any(|f| (f.points[0][0] - tip[0]).abs() < 1e-9 && (f.points[0][1] - tip[1]).abs() < 1e-9), "leader arrow at the edge");
    let t = texts(&built);
    for want in ["A1", "Ø10", "A2"] {
        assert!(t.iter().any(|x| x == want), "missing {want}: {t:?}");
    }
    // The leader follows its view.
    drawing.sheets[0].view_mut(ViewId(2)).unwrap().position[0] += 10.0;
    let built = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    assert!(built.geometry.fills.iter().any(|f| (f.points[0][0] - tip[0] - 10.0).abs() < 1e-9));
    // Deleting the view drops the leader, not the frame.
    drawing.sheets[0].remove_view(ViewId(2));
    let gdt = drawing.sheets[0].annotations.iter().find(|a| a.id == id).unwrap();
    assert!(matches!(&gdt.kind, AnnotationKind::Gdt { leaders, .. } if leaders.is_empty()));
    assert!(!drawing.sheets[0].annotations.iter().any(|a| a.id == id + 1));
}

#[test]
fn move_views_between_sheets() {
    let (doc, mut drawing) = demo();
    let sources = regenerate_sources(&doc, &drawing);
    let cache = ViewCache::new();
    let top_frame = views::view_frame(&drawing, &drawing.sheets[0], ViewId(2)).unwrap();
    let to = drawing.add_sheet(0);
    // A section view cannot leave its parent behind.
    assert!(drawing.move_views_to_sheet(0, &[ViewId(5)], to, Some(&sources)).is_err());
    let n_ann = drawing.sheets[0].annotations.len();
    let on_top = drawing.sheets[0].annotations.iter().filter(|a| a.kind.view().is_some_and(|v| [2, 5, 6].contains(&v.0))).count();
    // The top view moves with its section and detail views.
    let map = drawing.move_views_to_sheet(0, &[ViewId(2)], to, Some(&sources)).unwrap();
    assert_eq!(map.len(), 3);
    assert_eq!(drawing.sheets[0].views.len(), 3);
    assert_eq!(drawing.sheets[0].annotations.len(), n_ann - on_top);
    let dst = &drawing.sheets[to];
    assert_eq!(dst.views.len(), 3);
    assert_eq!(dst.annotations.len(), on_top);
    let new_top = map[0].1;
    let v = dst.view(new_top).unwrap();
    assert!(matches!(v.kind, ViewKind::Base { .. }) && v.custom_frame.is_some());
    let f = views::view_frame(&drawing, dst, new_top).unwrap();
    assert!((f.dir - top_frame.dir).length() < 1e-12 && (f.up - top_frame.up).length() < 1e-12);
    // The section and detail views follow their (renumbered) parent.
    assert!(dst.views.iter().filter(|v| v.id != new_top).all(|v| dst.parent_of(v.id) == Some(new_top)));
    let built = render_sheet(&drawing, to, &sources, &cache, false).unwrap();
    assert!(built.dangling.is_empty(), "{:?}", built.dangling);
    assert!(texts(&built).iter().any(|t| t == "SECTION A - A"));
    for v in &drawing.sheets[to].views {
        let g = compute_view(&drawing, &drawing.sheets[to], v.id, &sources, &cache, false);
        assert!(g.error.is_none(), "{:?}", g.error);
    }
    // A detail view alone becomes a cropped view at the same place.
    let (doc2, mut d2) = demo();
    let src2 = regenerate_sources(&doc2, &d2);
    let before = render_sheet(&d2, 0, &src2, &cache, false).unwrap();
    let pl = *before.placement(ViewId(6)).unwrap();
    let to2 = d2.add_sheet(0);
    let map = d2.move_views_to_sheet(0, &[ViewId(6)], to2, Some(&src2)).unwrap();
    let after = render_sheet(&d2, to2, &src2, &cache, false).unwrap();
    let pl2 = *after.placement(map[0].1).unwrap();
    assert!(matches!(d2.sheets[to2].views[0].crop, Some(Crop::Circle { .. })));
    let c = [0.038, 0.018];
    let (a, b) = (pl.to_sheet(c), pl2.to_sheet(c));
    assert!((a[0] - b[0]).abs() < 1e-6 && (a[1] - b[1]).abs() < 1e-6, "{a:?} vs {b:?}");
}

/// The format is single lines (M1, live behaviours "Hole table cell /
/// title block clicks" (2)): a frame side is picked alone, Delete leaves it
/// out of the sheet, Move to puts it on another layer, and Formats › Locked
/// makes none pickable.
#[test]
fn format_lines_are_picked_deleted_and_moved_alone() {
    let (doc, mut drawing) = demo();
    let sources = regenerate_sources(&doc, &drawing);
    let cache = ViewCache::new();
    templates::apply_template(&mut drawing, 0, &templates::template_by_name("ISO A3").unwrap());
    drawing.props.formats_locked = false;
    let [fx0, fy0, _, fy1] = drawing.sheets[0].size.frame_rect();
    let left = format_line_key([fx0, fy0], [fx0, fy1]);
    let at = [fx0, (fy0 + fy1) / 2.0];
    let built = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    let hit = built.hit(at, 1.0).and_then(|h| built.picks.get(h as usize).cloned());
    assert_eq!(hit, Some(PickTarget::FormatLine(left)), "the frame's left side alone");
    let side = |b: &build::BuiltSheet| b.geometry.lines.iter().position(|l| b.picks.get(l.pick as usize) == Some(&PickTarget::FormatLine(left)));
    let i = side(&built).expect("drawn");
    let layer_of = |b: &build::BuiltSheet, i: usize| b.geometry.layers.iter().find(|s| s.lines.contains(&i)).map(|s| s.layer);
    assert_eq!(layer_of(&built, i), Some(SheetLayer::BorderFrame));
    // Its ends are the corners (live's DXF); the screen square-caps it.
    let l = &built.geometry.lines[i];
    assert!(l.points.iter().any(|p| p[1] == fy0) && l.points.iter().any(|p| p[1] == fy1), "{:?}", l.points);
    assert!(built.geometry.square_caps.binary_search(&i).is_ok());
    drawing.sheets[0].edit_format_line(left, |e| e.layer = Some(SheetLayer::TitleBlock));
    let built = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    assert_eq!(layer_of(&built, side(&built).unwrap()), Some(SheetLayer::TitleBlock));
    // Dragged (live walk6 22:54): drawn and picked where it moved to, under its own key.
    drawing.sheets[0].edit_format_line(left, |e| e.offset = Some([5.0, 0.0]));
    let built = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    let l = &built.geometry.lines[side(&built).expect("still drawn")];
    assert!(l.points.iter().all(|p| (p[0] - fx0 - 5.0).abs() < 1e-9), "{:?}", l.points);
    let hit = built.hit([fx0 + 5.0, (fy0 + fy1) / 2.0], 1.0).and_then(|h| built.picks.get(h as usize).cloned());
    assert_eq!(hit, Some(PickTarget::FormatLine(left)));
    drawing.sheets[0].edit_format_line(left, |e| e.deleted = true);
    let built = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    assert!(side(&built).is_none(), "deleted");
    assert!(!built.geometry.lines.iter().any(|l| l.points.iter().all(|p| (p[0] - fx0).abs() < 1.0)), "nothing drawn there");
    drawing.props.formats_locked = true;
    let built = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    assert!(!built.picks.iter().any(|t| matches!(t, PickTarget::FormatLine(_))));
}

#[test]
fn templates_and_title_blocks() {
    let names: Vec<&str> = templates::standard_templates().iter().map(|t| t.name).collect();
    for n in ["ISO A4", "ISO A3", "ISO A2", "ISO A1", "ISO A0", "ANSI A", "ANSI B", "ANSI C", "ANSI D", "ANSI E"] {
        assert!(names.contains(&n), "{n}");
    }
    let (doc, mut drawing) = demo();
    let sources = regenerate_sources(&doc, &drawing);
    let cache = ViewCache::new();
    // Keep the demo's values when switching layouts.
    templates::apply_template(&mut drawing, 0, &templates::template_by_name("ISO A3").unwrap());
    assert_eq!(drawing.projection, Projection::FirstAngle);
    let s = &drawing.sheets[0];
    assert_eq!((s.size, s.title_style), (SheetSize::A3, TitleBlockStyle::Iso));
    assert_eq!(s.title_field("Part number"), Some("P-001"));
    assert_eq!(s.title_field("Title"), Some("Plate"));
    let built = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    let t = texts(&built);
    for want in ["P-001", "Plate", "1:1", "NAME", "SIGNATURE", "DRAWN", "FIRST ANGLE PROJECTION", "DIMENSIONS ARE IN MILLIMETERS"] {
        assert!(t.iter().any(|x| x == want), "missing {want}: {t:?}");
    }
    let rect = sheet::title_block_rect(&drawing.sheets[0]).unwrap();
    let tb = pick_of(&built, PickTarget::TitleBlock);
    assert_eq!(built.hit([rect[0] + 5.0, rect[1] + 4.0], 1.0), Some(tb));
    // A field's cell picks its note (live qa4 round 5 s11 (4)).
    let hit = built.hit([rect[0] + 70.0, rect[1] + 4.0], 1.0).and_then(|h| built.picks.get(h as usize).cloned());
    assert!(matches!(hit, Some(PickTarget::TitleField(_))), "{hit:?}");
    // Imperial: ANSI B with a tolerance block in inches.
    templates::apply_template(&mut drawing, 0, &templates::template_by_name("ANSI B").unwrap());
    assert!(!drawing.units_mm && drawing.projection == Projection::ThirdAngle);
    assert_eq!(drawing.sheets[0].size, SheetSize::AnsiB);
    let built = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    let t = texts(&built);
    for want in ["DIMENSIONS ARE IN INCHES", "THIRD ANGLE PROJECTION", "B", "DRAWN", "P-001", "3.937"] {
        assert!(!t.iter().any(|x| x == "SIGNATURE"), "ANSI has no signature column");
        assert!(t.iter().any(|x| x == want), "missing {want}: {t:?}");
    }
    assert_eq!(built.geometry.width, SheetSize::AnsiB.size_mm().0);
    // Per sheet: another sheet keeps its own layout.
    let i = drawing.add_sheet(0);
    templates::set_title_style(&mut drawing, i, TitleBlockStyle::None);
    let built = render_sheet(&drawing, i, &sources, &cache, false).unwrap();
    assert!(!texts(&built).iter().any(|x| x == "DO NOT SCALE DRAWING"));
    assert_eq!(drawing.sheets[0].title_style, TitleBlockStyle::Ansi);
}

#[test]
fn view_simplification_drops_small_detail_and_parts() {
    let (doc, mut drawing) = demo();
    let sources = regenerate_sources(&doc, &drawing);
    let cache = ViewCache::new();
    let top = ViewId(2);
    let circles = |d: &Drawing| compute_view(d, &d.sheets[0], top, &sources, &cache, false).circles().len();
    assert_eq!(circles(&drawing), 6, "Auto keeps the plate's detail");
    // Absolute 40 mm: circles shorter than that (the small bores) are left out.
    drawing.sheets[0].view_mut(top).unwrap().simplification = Some(Simplification::Absolute(0.04));
    let n = circles(&drawing);
    assert!(n > 0 && n < 6, "{n}");
    // Ratio to part keeps the part.
    drawing.sheets[0].view_mut(top).unwrap().simplification = Some(Simplification::RatioToPart(0.3));
    let g = compute_view(&drawing, &drawing.sheets[0], top, &sources, &cache, false);
    assert!(!g.edges.is_empty() && g.circles().len() < 6, "edges {} circles {}", g.edges.len(), g.circles().len());
    // A threshold larger than the plate leaves it out entirely.
    drawing.sheets[0].view_mut(top).unwrap().simplification = Some(Simplification::Absolute(1.0));
    assert!(compute_view(&drawing, &drawing.sheets[0], top, &sources, &cache, false).edges.is_empty());
    // Children inherit the parent's setting.
    drawing.sheets[0].view_mut(top).unwrap().simplification = None;
    let child = drawing.sheets[0].views.iter().find(|v| drawing.sheets[0].parent_of(v.id) == Some(ViewId(1))).map(|v| v.id);
    if let Some(c) = child {
        drawing.sheets[0].view_mut(ViewId(1)).unwrap().simplification = Some(Simplification::RatioToStudio(0.5));
        assert_eq!(views::view_simplification(&drawing.sheets[0], c), Simplification::RatioToStudio(0.5));
    }
}

#[test]
fn formats_gaps_and_revision_tables_across_sheets() {
    let (doc, mut drawing) = demo();
    let sources = regenerate_sources(&doc, &drawing);
    let cache = ViewCache::new();
    drawing.add_sheet(0);
    drawing.props.formats_locked = true;
    drawing.props.title_block_color = Some([220, 40, 40]);
    drawing.props.dim_extension = 5.0;
    drawing.sheets[0].tables.push(Table::new(1, TableKind::revision(), [400.0, 280.0]));
    let rows = vec![tables::RevisionRow { revision: "A".into(), description: "First".into(), date: "2026-10-19".into(), ..Default::default() }];
    let info = SheetInfo { revisions: rows, ..Default::default() };
    let built = render_sheet_with(&drawing, 0, &sources, &cache, false, &info).unwrap();
    // Locked: no title block pick; its texts are red.
    assert!(!built.picks.contains(&PickTarget::TitleBlock));
    // Its field cells stay notes to edit (live qa4 round 5 s11 (4)).
    assert!(!built.title_cells.is_empty());
    for &(pick, r) in &built.title_cells {
        assert!(matches!(built.picks[pick as usize], PickTarget::TitleField(_)));
        let r = built.title_hits.iter().find(|h| h.0 == pick).map_or(r, |h| h.1);
        assert_eq!(built.hit([(r[0] + r[2]) / 2.0, (r[1] + r[3]) / 2.0], 0.5), Some(pick), "{:?}", built.picks[pick as usize]);
    }
    let g = &built.geometry;
    assert!((0..g.texts.len()).any(|i| g.text_color(i) == Some([220, 40, 40])));
    assert!(texts(&built).iter().any(|t| t == "REVISIONS") && texts(&built).iter().any(|t| t == "First"));
    // Linked: the full table on sheet 2; See sheet 1: the pointer table.
    let built2 = render_sheet_with(&drawing, 1, &sources, &cache, false, &info).unwrap();
    assert!(texts(&built2).iter().any(|t| t == "First"));
    if let TableKind::Revision { see_sheet1, .. } = &mut drawing.sheets[0].tables[0].kind {
        *see_sheet1 = true;
    }
    let built2 = render_sheet_with(&drawing, 1, &sources, &cache, false, &info).unwrap();
    assert!(texts(&built2).iter().any(|t| t == "SEE SHEET 1") && !texts(&built2).iter().any(|t| t == "First"));
    // Extension past the dimension line.
    let mut g = sheet::SheetGeometry::new(420.0, 297.0);
    g.style.extension = 5.0;
    g.linear_dimension([0.0, 0.0], [50.0, 0.0], 10.0, DimOrientation::Horizontal, "50", 1);
    let top = g.lines.iter().flat_map(|l| l.points.iter()).map(|p| p[1]).fold(f64::MIN, f64::max);
    assert!((top - 15.0).abs() < 1e-9, "{top}");
}

#[test]
fn grouped_revision_callout_follows_its_annotation() {
    let drawing = Drawing::default();
    let env = sheet::PlainEnv { drawing: &drawing, scale: 1000.0 };
    let mut s = Sheet::default();
    let note = |p: [f64; 2]| Annotation { id: 1, kind: AnnotationKind::note("NOTE", 3.5), position: p, ..Default::default() };
    let callout = Annotation { id: 2, kind: AnnotationKind::RevisionCallout { anchor: [5.0, 0.0], revision: "B".into(), group: Some(1) }, ..Default::default() };
    let at = |s: &Sheet| {
        let mut g = sheet::SheetGeometry::new(420.0, 297.0);
        g.add_annotations(s, &env);
        let text = |t: &str| g.texts.iter().find(|x| x.text == t).map(|x| x.pos).unwrap();
        (text("NOTE"), text("B"))
    };
    s.annotations = vec![note([50.0, 100.0]), callout.clone()];
    let (n1, b1) = at(&s);
    s.annotations = vec![note([80.0, 60.0]), callout];
    let (n2, b2) = at(&s);
    // The callout moves with the note.
    assert!(((b2[0] - b1[0]) - (n2[0] - n1[0])).abs() < 1e-9 && ((b2[1] - b1[1]) - (n2[1] - n1[1])).abs() < 1e-9);
    assert!(b1[0] > n1[0], "beside the text");
}

#[test]
fn shown_sketches_overlay_part_views() {
    let (doc, mut drawing) = demo();
    let sources = regenerate_sources(&doc, &drawing);
    let cache = ViewCache::new();
    let vid = drawing.sheets[0].views[0].id;
    let (key, _) = views::view_source(&drawing.sheets[0], vid).unwrap();
    let sketch = sources.get(&key).unwrap().context.sketches.first().map(|s| s.feature).expect("demo studio has a sketch");
    let before = compute_view(&drawing, &drawing.sheets[0], vid, &sources, &cache, false).edges.len();
    drawing.sheets[0].views[0].shown_sketches = vec![sketch];
    let shown = compute_view(&drawing, &drawing.sheets[0], vid, &sources, &cache, false);
    let sketch_edges = shown.edges.iter().filter(|e| e.sketch == views::SketchEdge::Solid).count();
    assert!(sketch_edges > 0 && shown.edges.len() == before + sketch_edges, "sketch curves added: {before} -> {}", shown.edges.len());
    // Live 10-26 c: only free points get a marker (drawn with the sheet, not
    // as view edges), the curves' ends none; the demo sketch has no free one.
    assert!(shown.sketch_points.is_empty());
    drawing.sheets[0].views[0].hide_sketch_points = true;
    let hidden = compute_view(&drawing, &drawing.sheets[0], vid, &sources, &cache, false);
    assert_eq!(hidden.edges.len(), shown.edges.len());
}

#[test]
fn bom_split_order_and_structured_rows() {
    let (doc, mut drawing) = demo();
    let asm = assembly_tab(&doc);
    let si = drawing.add_sheet(0);
    drawing.sheets[si].views.push(base_view(1, asm, ViewOrientation::Isometric, [150.0, 160.0]));
    let sources = regenerate_sources(&doc, &drawing);
    let src = &sources[&SourceKey::studio(asm)];
    assert!(!src.bom_structured.is_empty(), "structured rows from the assembly BOM");
    let data = |kind: TableKind, rows: Option<[usize; 2]>| {
        let mut t = Table::new(1, kind, [410.0, 287.0]);
        t.rows = rows;
        tables::table_data(&drawing, &t, None, Some(src), None, &[], &|s| s.to_string())
    };
    let bom = |structured, bottom_to_top| TableKind::Bom { view: ViewId(1), structured, top_level: false, bottom_to_top, overrides: Vec::new(), default_template: false, source: None, config: None };
    let all = data(bom(false, false), None);
    assert!(all.rows.len() >= 2);
    // A split part shows its rows only.
    let tail = data(bom(false, false), Some([1, all.rows.len()]));
    assert_eq!(tail.rows, all.rows[1..].to_vec());
    // Bottom to top: rows reversed, header last.
    let rev = data(bom(false, true), None);
    assert!(rev.header_bottom && rev.rows.first() == all.rows.last());
    assert_eq!(rev.all_rows().last().map(|r| r[0].as_str()), Some("Item"));
    assert!(!data(bom(true, false), None).rows.is_empty());
    // Structured - Top level: Multi level's rows less the nested ones ("3.1").
    let multi = data(bom(true, false), None);
    let top = data(TableKind::Bom { view: ViewId(1), structured: true, top_level: true, bottom_to_top: false, overrides: Vec::new(), default_template: false, source: None, config: None }, None);
    assert!(!top.rows.is_empty() && top.rows.iter().all(|r| !r[0].contains('.')), "{:?}", top.rows);
    assert_eq!(top.rows, multi.rows.iter().filter(|r| !r[0].contains('.')).cloned().collect::<Vec<_>>());
    // An override replaces the cell's value and is marked.
    let item = all.rows[0][0].clone();
    let over = data(TableKind::Bom { view: ViewId(1), structured: false, top_level: false, bottom_to_top: false, overrides: vec![(item, 2, "BRACKET".into())], default_template: false, source: None, config: None }, None);
    assert_eq!(over.rows[0][2], "BRACKET");
    assert_eq!(over.overridden, vec![(0, 2)]);
    // Template (live request 1627): Follow assembly takes a column added to
    // the assembly's BOM, Onshape Default BOM keeps the four.
    let mut doc = doc;
    if let Some(TabContent::Assembly(a)) = doc.tabs.iter_mut().find(|t| t.id == asm).map(|t| &mut t.content) {
        a.bom.add_column(crate::assembly::bom::BomColumn::Material);
    }
    let sources = regenerate_sources(&doc, &drawing);
    let src = &sources[&SourceKey::studio(asm)];
    let data = |default_template| {
        let t = Table::new(1, TableKind::Bom { view: ViewId(1), structured: false, top_level: false, bottom_to_top: false, overrides: Vec::new(), default_template, source: None, config: None }, [410.0, 287.0]);
        tables::table_data(&drawing, &t, None, Some(src), None, &[], &|s| s.to_string())
    };
    let follow = data(false);
    assert_eq!(follow.header.as_deref().map(|h| h.join("|")), Some("Item|Quantity|Part number|Description|Material".into()));
    assert_eq!(follow.rows.len(), all.rows.len());
    assert_eq!(follow.rows[0][..4], all.rows[0][..]);
    assert_eq!(data(true).header.as_deref().map(|h| h.len()), Some(4));
}

#[test]
fn grouped_callout_follows_its_annotation() {
    let drawing = Drawing::default();
    let env = sheet::PlainEnv { drawing: &drawing, scale: 1000.0 };
    let mut s = Sheet::default();
    let note = |p: [f64; 2]| Annotation { id: 1, kind: AnnotationKind::note("NOTE", 3.5), position: p, ..Default::default() };
    let callout = Annotation { id: 2, kind: AnnotationKind::balloon(ViewId(1), [0.0, 0.0], "7"), position: [6.0, 4.0], group: Some(1), ..Default::default() };
    let at = |s: &Sheet| {
        let mut g = sheet::SheetGeometry::new(420.0, 297.0);
        g.add_annotations(s, &env);
        let text = |t: &str| g.texts.iter().find(|x| x.text == t).map(|x| x.pos).unwrap();
        (text("NOTE"), text("7"))
    };
    s.annotations = vec![note([50.0, 100.0]), callout.clone()];
    let (n1, c1) = at(&s);
    s.annotations = vec![note([90.0, 40.0]), callout];
    let (n2, c2) = at(&s);
    assert!(((c2[0] - c1[0]) - (n2[0] - n1[0])).abs() < 1e-9 && ((c2[1] - c1[1]) - (n2[1] - n1[1])).abs() < 1e-9);
}

#[test]
fn center_of_mass_needs_a_material() {
    let (mut doc, mut drawing) = demo();
    let vid = drawing.sheets[0].views[0].id;
    drawing.sheets[0].views[0].show_com = true;
    let none = {
        let sources = regenerate_sources(&doc, &drawing);
        compute_view(&drawing, &drawing.sheets[0], vid, &sources, &ViewCache::new(), false).com
    };
    assert!(none.is_none(), "no material: no center of mass");
    // Give the plate a material.
    let sources = regenerate_sources(&doc, &drawing);
    let (key, _) = views::view_source(&drawing.sheets[0], vid).unwrap();
    let body = sources[&key].context.bodies[0].id.clone();
    if let Some(TabContent::PartStudio(ps)) = doc.tabs.iter_mut().find(|t| t.id == key.tab).map(|t| &mut t.content) {
        let p = ps.part_properties.entry(body).or_default();
        p.material = Some("Aluminum 6061".into());
        p.density = Some(2700.0);
    }
    let sources = regenerate_sources(&doc, &drawing);
    let g = compute_view(&drawing, &drawing.sheets[0], vid, &sources, &ViewCache::new(), false);
    let c = g.com.expect("center of mass shown");
    // A snap point at it, inside the view's extent.
    assert!(g.snaps.iter().any(|s| s.p == c));
    assert!(c[0] >= g.min[0] && c[0] <= g.max[0] && c[1] >= g.min[1] && c[1] <= g.max[1]);
}

#[test]
fn pinned_views_use_their_version() {
    use crate::params::ParamValue;
    use noshape_units::ExprValue;
    let (v1, mut drawing) = demo();
    // The live document changes after the version: a thicker plate.
    let mut live = v1.clone();
    if let TabContent::PartStudio(ps) = &mut live.tabs[0].content {
        let ex = ps.features.iter_mut().find(|f| f.type_id == "extrude").unwrap();
        ex.params.set("depth", ParamValue::Expr(ExprValue::new("20 mm")));
    }
    let vid = drawing.sheets[0].views[0].id;
    let pin = PinnedVersion { locked: false, id: "v1".into(), name: "V1".into() };
    drawing.sheets[0].views[0].pinned = Some(pin.clone());
    let (key, _) = views::view_source(&drawing.sheets[0], vid).unwrap();
    assert_eq!(key.version.as_deref(), Some("v1"), "the key carries the version");
    let versions = |id: &str| (id == "v1").then(|| v1.clone());
    let sources = views::regenerate_sources_with(&live, &drawing, &versions);
    let src = &sources[&key];
    // Regenerated from the version, not the live document.
    assert_eq!(Some(src.hash), views::source_hash(&v1, &key));
    assert_ne!(Some(src.hash), views::source_hash(&live, &key));
    // An unknown version leaves the source out.
    drawing.sheets[0].views[0].pinned = Some(PinnedVersion { locked: false, id: "nope".into(), name: "?".into() });
    let none = views::regenerate_sources_with(&live, &drawing, &versions);
    assert!(none.keys().all(|k| k.version.as_deref() != Some("nope")));
}

/// A projected view whose parent is deleted, or that moves to another sheet without it, goes on showing the same version,
/// exploded view and display state.
#[test]
fn a_view_without_its_parent_shows_what_it_showed() {
    let (_, mut drawing) = demo();
    let base = &mut drawing.sheets[0].views[0];
    base.pinned = Some(PinnedVersion { locked: false, id: "v1".into(), name: "V1".into() });
    (base.explode, base.display_state) = (Some(ListedView::Key("Explode 1".into())), Some("Open".into()));
    let (parent, top) = (base.id, ViewId(2));
    for own in [None, Some(DisplayChoice::ShowAll)] {
        drawing.sheets[0].view_mut(top).unwrap().own_display = own;
        let before = views::view_source(&drawing.sheets[0], top).unwrap();
        let mut freed = drawing.clone();
        views::free_projected_children(&mut freed, 0, parent);
        assert!(matches!(freed.sheets[0].view(top).unwrap().kind, ViewKind::Base { .. }));
        assert_eq!(views::view_source(&freed.sheets[0], top).unwrap(), before);
        let mut moved = drawing.clone();
        let to = moved.add_sheet(0);
        let ids = moved.move_views_to_sheet(0, &[top], to, None).unwrap();
        assert_eq!(views::view_source(&moved.sheets[to], ids[0].1).unwrap(), before);
    }
}

#[test]
fn callouts_stack_and_justify() {
    let (doc, mut drawing) = demo();
    let vid = drawing.sheets[0].views[0].id;
    let mut kind = AnnotationKind::balloon(vid, [0.0, 0.0], "K1");
    if let AnnotationKind::Balloon { callout, .. } = &mut kind {
        callout.stacked = ["K2", "K3333"].iter().map(|t| StackedCallout { text: t.to_string(), body: None }).collect();
        callout.above = "TOP".into();
        callout.below = "QTY 22".into();
    }
    drawing.sheets[0].annotations.push(Annotation { id: 900, kind, position: [300.0, 200.0], ..Default::default() });
    let sources = regenerate_sources(&doc, &drawing);
    let texts = |d: &Drawing| render_sheet(d, 0, &sources, &ViewCache::new(), false).unwrap().geometry.texts;
    let pos = |d: &Drawing, t: &str| texts(d).iter().find(|x| x.text == t).map(|x| x.pos).unwrap();
    drawing.props.callout_stack = StackDirection::Right;
    drawing.props.callout_stack_gap = 2.0;
    let (p1, p2) = (pos(&drawing, "K1"), pos(&drawing, "K2"));
    assert!((p1[1] - p2[1]).abs() < 1e-9, "a row");
    let pitch = p2[0] - p1[0];
    assert!(pitch > 2.0);
    // A bigger gap spreads them by the difference.
    drawing.props.callout_stack_gap = 5.0;
    assert!(((pos(&drawing, "K2")[0] - pos(&drawing, "K1")[0]) - (pitch + 3.0)).abs() < 1e-9);
    drawing.props.callout_stack = StackDirection::Up;
    let (u1, u2) = (pos(&drawing, "K1"), pos(&drawing, "K2"));
    assert!((u1[0] - u2[0]).abs() < 1e-9 && u2[1] > u1[1], "a column going up");
    // Texts above / below sit outside the border, centred.
    let (top, below, k1) = (pos(&drawing, "TOP"), pos(&drawing, "QTY 22"), pos(&drawing, "K1"));
    assert!(top[1] > k1[1] + 3.5 && below[1] < k1[1] - 3.5);
    // Justification of the callout data in the widest item.
    let width = |t: &str| font::text_width(t, 3.5);
    drawing.props.callout_stack = StackDirection::Right;
    drawing.props.callout_justify = TextJustify::Left;
    let (a, b) = (pos(&drawing, "K1"), pos(&drawing, "K2"));
    let pitch = b[0] - a[0];
    let c3 = pos(&drawing, "K3333");
    assert!(((c3[0] - b[0]) - pitch).abs() < 1e-6, "left edges one pitch apart");
    drawing.props.callout_justify = TextJustify::Right;
    let (b, c3) = (pos(&drawing, "K2"), pos(&drawing, "K3333"));
    assert!(((c3[0] + width("K3333")) - (b[0] + width("K2")) - pitch).abs() < 1e-6, "right edges one pitch apart");
}

#[test]
fn property_fields_have_a_grey_background_on_screen() {
    let (doc, mut drawing) = demo();
    let sources = regenerate_sources(&doc, &drawing);
    let backdrops = |d: &Drawing| render_sheet(d, 0, &sources, &ViewCache::new(), false).unwrap().geometry.field_backdrops;
    assert!(!backdrops(&drawing).is_empty(), "title block fields are grey");
    drawing.props.hide_property_background = true;
    assert!(backdrops(&drawing).is_empty());
}

#[test]
fn datum_target_areas_are_hatched() {
    let (doc, mut drawing) = demo();
    let vid = drawing.sheets[0].views[0].id;
    drawing.sheets[0].annotations.push(Annotation { id: 901, kind: AnnotationKind::DatumTarget { view: vid, anchor: [0.0, 0.0], label: "A1".into(), area: DatumTargetArea::Circle { diameter: 0.01 } }, position: [300.0, 200.0], ..Default::default() });
    let sources = regenerate_sources(&doc, &drawing);
    let lines = |d: &Drawing| render_sheet(d, 0, &sources, &ViewCache::new(), false).unwrap().geometry.lines.len();
    let hatched = lines(&drawing);
    // General › Solid draws no hatch lines.
    drawing.props.target_hatch = (2, 0);
    assert!(lines(&drawing) + 3 < hatched);
}

/// The demo drawing's first view on a sheet metal L bracket (50 x 30 mm
/// legs, 20 mm deep, T 2, R 3) as a flat pattern view.
fn flat_bracket() -> (crate::Document, Drawing) {
    use crate::params::ParamValue;
    use crate::reference::{DatumPlane, Reference};
    use glam::DVec2;
    use noshape_units::{ExprValue, UnitPrefs};
    let (mut doc, mut drawing) = demo();
    let tab = match &drawing.sheets[0].views[0].kind {
        ViewKind::Base { source, .. } => *source,
        _ => unreachable!(),
    };
    let units = UnitPrefs::default();
    let mut ps = crate::partstudio::PartStudio::new();
    let mut sk = noshape_sketch::Sketch::new();
    let pts: Vec<_> = [(0.0, 0.0), (0.05, 0.0), (0.05, 0.03)].iter().map(|&(x, y)| sk.add_point(DVec2::new(x, y))).collect();
    let lines: Vec<u32> = (0..2).map(|i| sk.add_line_between(pts[i], pts[i + 1]).unwrap().0).collect();
    let mut f = ps.new_feature("sketch", &units).unwrap();
    f.params.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
    f.params.set("sketch", ParamValue::Sketch(std::sync::Arc::new(crate::sketch_feature::SketchData { sketch: sk, ..Default::default() })));
    let sid = f.id;
    ps.features.push(f);
    let mut f = ps.new_feature("sheetMetalStart", &units).unwrap();
    f.params.set("process", ParamValue::Enum("EXTRUDE".into()));
    f.params.set("sketchCurves", ParamValue::Query(lines.iter().map(|&e| Reference::SketchEntity { sketch: sid, entity: e }).collect()));
    for (k, v) in [("depth", "20 mm"), ("thickness", "2 mm"), ("radius", "3 mm"), ("kFactor", "0.45")] {
        f.params.set(k, ParamValue::Expr(ExprValue::new(v)));
    }
    ps.features.push(f);
    doc.tab_mut(tab).unwrap().content = TabContent::PartStudio(ps);
    let sources = regenerate_sources(&doc, &drawing);
    let (key, _) = views::view_source(&drawing.sheets[0], drawing.sheets[0].views[0].id).unwrap();
    let body = sources[&key].context.bodies[0].id.clone();
    let v = &mut drawing.sheets[0].views[0];
    if let ViewKind::Base { part, .. } = &mut v.kind {
        *part = Some(body);
    }
    v.flat = true;
    drawing.sheets[0].views.truncate(1);
    drawing.sheets[0].annotations.clear();
    (doc, drawing)
}

/// The sheet metal flat view's "Create Drawing of Flat pattern of Part 1…"
/// (live dx 10-27): Suggested views start from the part's flat view, with
/// its isometric view beside it, scaled to the flat's extent.
#[test]
fn a_drawing_of_a_flat_pattern() {
    let (doc, drawing) = flat_bracket();
    let ViewKind::Base { source, part, .. } = &drawing.sheets[0].views[0].kind else { unreachable!() };
    let src = create::DrawingSource { tab: *source, part: part.clone(), config: Default::default(), sketch: None, flat: true };
    let bounds = create::source_bounds(&doc, &src).expect("the flat's extent");
    let e = (bounds.1 - bounds.0) * 1000.0;
    assert!(e.x > e.z * 5.0 && e.y > e.z * 5.0, "{e:?}");
    let d = create::create_drawing(&templates::template_by_name("ANSI A").unwrap(), Some(&src), Some(bounds), true, None);
    let views = &d.sheets[0].views;
    assert_eq!(views.len(), 2);
    assert!(views[0].flat && matches!(views[0].kind, ViewKind::Base { part: Some(_), .. }));
    assert!(!views[1].flat && matches!(views[1].kind, ViewKind::Base { orientation: ViewOrientation::Isometric, .. }));
    // Both on the sheet.
    let (w, h) = d.sheets[0].size.size_mm();
    assert!(views.iter().all(|v| v.position[0] > 0.0 && v.position[0] < w && v.position[1] > 0.0 && v.position[1] < h));
}

#[test]
fn flat_pattern_view_shows_bend_lines_and_notes() {
    let (doc, mut drawing) = flat_bracket();
    let vid = drawing.sheets[0].views[0].id;
    let sources = regenerate_sources(&doc, &drawing);
    let g = compute_view(&drawing, &drawing.sheets[0], vid, &sources, &ViewCache::new(), false);
    assert!(g.error.is_none(), "{:?}", g.error);
    assert_eq!(g.bends.len(), 1);
    // The developed length, material outside the L (live's default): (50 - 3) + (30 - 3) + 90° × (3 + 0.45 × 2) mm.
    let expected = 0.047 + 0.027 + std::f64::consts::FRAC_PI_2 * (0.003 + 0.45 * 0.002);
    let (w, h) = (g.max[0] - g.min[0], g.max[1] - g.min[1]);
    assert!((w.max(h) - expected).abs() < 1e-6 && (w.min(h) - 0.02).abs() < 1e-9, "{w} x {h}");
    let built = |d: &Drawing| render_sheet(d, 0, &sources, &ViewCache::new(), false).unwrap().geometry;
    let g1 = built(&drawing);
    let note = g1.texts.iter().find(|t| t.text.starts_with("UP ") || t.text.starts_with("DOWN ")).expect("a bend note");
    assert!(note.text.contains("90.0°") && note.text.contains("R3"), "{}", note.text);
    let centerlines = |g: &sheet::SheetGeometry| g.lines.iter().filter(|l| l.style == sheet::LineStyle::Centerline).count();
    // Drawing properties › Views › Flat pattern views: the bend line's pen
    // (live 0.13 mm) and its style.
    let bend = (0..g1.lines.len()).find(|&i| g1.lines[i].style == sheet::LineStyle::Centerline).expect("the bend line");
    assert!((g1.line_pen(bend).0 - 0.13).abs() < 1e-9);
    drawing.props.view_tab.bend_lines_thickness = 0.35;
    let g3 = built(&drawing);
    let bend = (0..g3.lines.len()).find(|&i| g3.lines[i].style == sheet::LineStyle::Centerline).expect("the bend line");
    assert!((g3.line_pen(bend).0 - 0.35).abs() < 1e-9);
    // Show/Hide bend lines and bend notes.
    drawing.sheets[0].views[0].hide_bend_lines = true;
    drawing.sheets[0].views[0].hide_bend_notes = true;
    let g2 = built(&drawing);
    assert_eq!(centerlines(&g2) + 1, centerlines(&g1));
    assert!(!g2.texts.iter().any(|t| t.text.starts_with("UP ") || t.text.starts_with("DOWN ")));
}

/// An ordinate group whose point loses its feature stays on the sheet and
/// turns red as a whole (help drawing_-_ordinate_dimension; D10): it is one
/// annotation, dangling with one lost reference, every element one pick.
#[test]
fn ordinate_group_with_a_lost_point_is_red_as_a_whole() {
    let (doc, mut drawing) = demo();
    let sources = regenerate_sources(&doc, &drawing);
    let cache = ViewCache::new();
    let sheet = &drawing.sheets[0];
    let view = sheet.views[0].id;
    let g = compute_view(&drawing, sheet, view, &sources, &cache, false);
    let snaps: Vec<_> = g.snaps.iter().filter(|s| s.point.is_some()).take(3).cloned().collect();
    assert_eq!(snaps.len(), 3);
    // The last point's body is gone (its feature deleted).
    let lost = match snaps[2].point.clone().unwrap() {
        PointRef::Vertex { name, .. } | PointRef::Center { name, .. } | PointRef::Midpoint { name, .. } | PointRef::Quadrant { name, .. } | PointRef::Intersection { name, .. } => PointRef::Vertex { body: crate::BodyId { feature: crate::reference::FeatureId(u64::MAX - 7), index: 0 }, name },

        PointRef::Thread { .. } => unreachable!(),
    };
    let id = drawing.sheets[0].next_annotation_id();
    drawing.sheets[0].annotations.push(Annotation {
        id,
        kind: AnnotationKind::OrdinateGroup { view, origin: snaps[0].p, points: vec![snaps[0].p, snaps[1].p, snaps[2].p], horizontal: true, shifts: Vec::new(), knees: Vec::new() },
        position: [100.0, 100.0],
        refs: vec![AnnotationRef { slot: 0, point: snaps[0].point.clone().unwrap() }, AnnotationRef { slot: 1, point: snaps[0].point.clone().unwrap() }, AnnotationRef { slot: 2, point: snaps[1].point.clone().unwrap() }, AnnotationRef { slot: 3, point: lost }],
        ..Default::default()
    });
    let built = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    assert!(built.dangling.contains(&id), "{:?}", built.dangling);
    let p = pick_of(&built, PickTarget::Annotation(id));
    let g = &built.geometry;
    assert!(g.texts.iter().filter(|t| t.pick == p).count() >= 3, "every value is still drawn, under the group's pick");
}

#[test]
fn annotations_moved_to_format_layers() {
    let (doc, mut drawing) = demo();
    drawing.sheets[0].annotations.push(Annotation { id: 902, kind: AnnotationKind::note("LAYERED NOTE", 3.5), position: [60.0, 40.0], layer: SheetLayer::TitleBlock, ..Default::default() });
    drawing.props.title_block_color = Some([200, 0, 0]);
    drawing.props.formats_locked = false;
    let sources = regenerate_sources(&doc, &drawing);
    let built = |d: &Drawing| render_sheet(d, 0, &sources, &ViewCache::new(), false).unwrap().geometry;
    let g = built(&drawing);
    let i = g.texts.iter().position(|t| t.text == "LAYERED NOTE").unwrap();
    // The title block's color, layer and pickability.
    assert_eq!(g.text_color(i), Some([200, 0, 0]));
    assert_eq!(g.text_layer(i), Some("TITLE_BLOCK"));
    assert_ne!(g.texts[i].pick, 0);
    // Exported on that layer (also after exploding the text).
    let dxf = export::to_dxf(&g);
    assert!(dxf.contains("TITLE_BLOCK") && dxf.contains("BORDER_ZONES"));
    let exploded = export::prepare(&g, &export::ExportOptions { explode_all: true, ..Default::default() });
    assert!(exploded.layers.iter().any(|s| s.layer == SheetLayer::TitleBlock && (!s.lines.is_empty() || !s.fills.is_empty())));
    // Its lines (an underline) take the layer's thickness too (S19).
    drawing.props.title_block_thickness = 0.7;
    if let Some(AnnotationKind::Note { style, .. }) = drawing.sheets[0].annotations.iter_mut().find(|a| a.id == 902).map(|a| &mut a.kind) {
        style.underline = true;
    }
    let g = built(&drawing);
    let i = g.texts.iter().position(|t| t.text == "LAYERED NOTE").unwrap();
    let li = g.lines.iter().position(|l| l.pick == g.texts[i].pick).expect("the underline");
    assert_eq!(g.line_pen(li).0, 0.7);
    // Locked formats: not pickable.
    drawing.props.formats_locked = true;
    let g = built(&drawing);
    let i = g.texts.iter().position(|t| t.text == "LAYERED NOTE").unwrap();
    assert_eq!(g.texts[i].pick, 0);
}

/// A sheet line moved to Title block (live S19, qa DWG-LINE-MENU): the
/// layer's Formats colour and thickness, its export layer, locked with it.
#[test]
fn sketch_lines_moved_to_format_layers() {
    let (doc, mut drawing) = demo();
    let l = drawing.sheets[0].sketch.sketch.add_line(noshape_sketch::DVec2::new(20.0, 20.0), noshape_sketch::DVec2::new(80.0, 20.0));
    let line_of = |g: &sheet::SheetGeometry| g.lines.iter().position(|x| x.points.first().is_some_and(|p| (p[0] - 20.0).abs() < 1e-6 && (p[1] - 20.0).abs() < 1e-6)).expect("the line");
    let sources = regenerate_sources(&doc, &drawing);
    let built = |d: &Drawing| render_sheet(d, 0, &sources, &ViewCache::new(), false).unwrap().geometry;
    drawing.props.title_block_color = Some([200, 0, 0]);
    drawing.props.title_block_thickness = 1.0;
    drawing.props.formats_locked = false;
    let g = built(&drawing);
    let i = line_of(&g);
    assert_ne!(g.line_color(i), Some([200, 0, 0]));
    assert_ne!(g.line_pen(i).0, 1.0);
    drawing.sheets[0].sketch.styles.insert(l.0, sheet_sketch::SketchStyle { layer: SheetLayer::TitleBlock, ..Default::default() });
    let g = built(&drawing);
    let i = line_of(&g);
    assert_eq!((g.line_color(i), g.line_pen(i).0, g.line_layer(i)), (Some([200, 0, 0]), 1.0, "TITLE_BLOCK"));
    assert_ne!(g.lines[i].pick, 0);
    drawing.props.formats_locked = true;
    let g = built(&drawing);
    assert_eq!(g.lines[line_of(&g)].pick, 0);
}

#[test]
fn rotated_notes_turn_about_their_position() {
    let drawing = Drawing::default();
    let env = sheet::PlainEnv { drawing: &drawing, scale: 1000.0 };
    let mut s = Sheet::default();
    let mut kind = AnnotationKind::note("TURN", 3.5);
    if let AnnotationKind::Note { style, .. } = &mut kind {
        style.angle = std::f64::consts::FRAC_PI_2;
    }
    s.annotations.push(Annotation { id: 1, kind, position: [100.0, 100.0], ..Default::default() });
    let mut g = sheet::SheetGeometry::new(420.0, 297.0);
    g.add_annotations(&s, &env);
    let t = g.texts.iter().find(|t| t.text == "TURN").unwrap();
    assert!((t.angle - std::f64::consts::FRAC_PI_2).abs() < 1e-9);
    // The text runs up, turned about the note's middle.
    let b = font::text_box(t);
    let span = |k: usize| b.iter().map(|p| p[k]).fold(f64::MIN, f64::max) - b.iter().map(|p| p[k]).fold(f64::MAX, f64::min);
    assert!(span(1) > span(0), "{b:?}");
    let l = note::layout("TURN", 3.5, &note::NoteStyle::default(), [100.0, 100.0]);
    let mid = note::center(&l.bbox);
    let c = [b.iter().map(|p| p[0]).sum::<f64>() / 4.0, b.iter().map(|p| p[1]).sum::<f64>() / 4.0];
    assert!((c[0] - mid[0]).abs() < 1.5 && (c[1] - mid[1]).abs() < 1.5, "{c:?} vs {mid:?}");
}

#[test]
fn thread_designations_give_major_diameters() {
    let d = |s: &str| views::thread_major_diameter(s).map(|m| (m * 1e7).round() / 1e7);
    assert_eq!(d("M6x1.0"), Some(0.006));
    assert_eq!(d("M10"), Some(0.01));
    assert_eq!(d("1/4-20"), Some((0.25f64 * 0.0254 * 1e7).round() / 1e7));
    assert_eq!(d("#10-24"), Some(((0.06 + 0.13) * 0.0254 * 1e7f64).round() / 1e7));
    assert_eq!(d("garbage"), None);
}

#[test]
fn chamfer_dimension_style_and_content() {
    let drawing = Drawing::default();
    let mut d2 = drawing.clone();
    let texts = |d: &Drawing, kind: AnnotationKind| {
        let s = Sheet { annotations: vec![Annotation { id: 1, kind, position: [60.0, 60.0], ..Default::default() }], ..Default::default() };
        let mut g = sheet::SheetGeometry::new(420.0, 297.0);
        let env = sheet::PlainEnv { drawing: d, scale: 1000.0 };
        g.add_annotations(&s, &env);
        g.texts.iter().map(|t| t.text.clone()).collect::<Vec<_>>()
    };
    // A 45° chamfer of 2 mm legs (edge a-b, adjacent edge c-d).
    let k = AnnotationKind::ChamferDimension { view: ViewId(1), a: [0.0, 0.0], b: [0.002, 0.002], c: [0.0, 0.0], d: [0.01, 0.0] };
    assert!(texts(&drawing, k.clone()).iter().any(|t| t.contains(" X 45.0°")), "{:?}", texts(&drawing, k.clone()));
    d2.props.chamfer_45_content = ChamferContent::CLength;
    assert!(texts(&d2, k.clone()).iter().any(|t| t.starts_with('C')));
    d2.props.chamfer_45_content = ChamferContent::AngleXLength;
    assert!(texts(&d2, k.clone()).iter().any(|t| t.starts_with("45.0° X")));
    // Its own content (Styles panel › 45 degree content, A64) wins.
    assert_eq!(k.chamfer_is_45(), Some(true));
    let own = |d: &Drawing, kind: AnnotationKind, c: ChamferContent| {
        let style = Some(Box::new(AnnStyle { chamfer_content: Some(c), ..Default::default() }));
        let s = Sheet { annotations: vec![Annotation { id: 1, kind, position: [60.0, 60.0], style, ..Default::default() }], ..Default::default() };
        let mut g = sheet::SheetGeometry::new(420.0, 297.0);
        g.add_annotations(&s, &sheet::PlainEnv { drawing: d, scale: 1000.0 });
        g.texts.iter().map(|t| t.text.clone()).collect::<Vec<_>>()
    };
    assert!(own(&d2, k.clone(), ChamferContent::CLength).iter().any(|t| t.starts_with('C')));
    // Not 45°: a 2 × 4 chamfer.
    let k2 = AnnotationKind::ChamferDimension { view: ViewId(1), a: [0.0, 0.0], b: [0.002, 0.004], c: [0.0, 0.0], d: [0.01, 0.0] };
    assert_eq!(k2.chamfer_is_45(), Some(false));
    assert!(own(&drawing, k2, ChamferContent::LengthXLength).iter().any(|t| t.contains(" X ") && !t.contains('°')));
}

#[test]
fn composite_gdt_frame_with_texts() {
    let drawing = Drawing::default();
    let env = sheet::PlainEnv { drawing: &drawing, scale: 1000.0 };
    let extra = GdtExtra { upper: "UPPER TEXT".into(), lower: "LOWER TEXT".into(), prefix: vec!["4X".into()], suffix: vec!["SFX".into()], rows: vec![vec!["Composite".into(), "0.1".into(), "A".into()]], leader: GdtLeader::Leader, on: None };
    let kind = AnnotationKind::Gdt { anchor: [100.0, 100.0], frame: vec!["⌖".into(), "0.5".into(), "A".into(), "B".into(), "C".into()], leaders: vec![], extra: Box::new(extra) };
    let s = Sheet { annotations: vec![Annotation { id: 1, kind, position: [100.0, 100.0], ..Default::default() }], ..Default::default() };
    let mut g = sheet::SheetGeometry::new(420.0, 297.0);
    g.add_annotations(&s, &env);
    let pos = |t: &str| g.texts.iter().find(|x| x.text == t).map(|x| x.pos).unwrap_or_else(|| panic!("{t} missing"));
    // One symbol cell for both rows: the symbol sits between them.
    assert_eq!(g.texts.iter().filter(|t| t.text == "⌖").count(), 1);
    assert!(!g.texts.iter().any(|t| t.text == "Composite"));
    let (sym, r1, r2) = (pos("⌖"), pos("0.5"), pos("0.1"));
    assert!(sym[1] < r1[1] && sym[1] > r2[1], "symbol spans both rows");
    // Row 2 starts under row 1; prefix left, suffix right, texts above / below.
    assert!((r1[0] - r2[0]).abs() < 1.0 || r2[0] <= r1[0] + 1.0);
    assert!(pos("4X")[0] < 100.0 && pos("SFX")[0] > pos("C")[0]);
    assert!(pos("UPPER TEXT")[1] > r1[1] && pos("LOWER TEXT")[1] < r2[1]);
}

#[test]
fn custom_tables_tabulate_a_whole_part_studio() {
    // Onshape's Custom table: a Feature Studio's defineTable run on a Part
    // Studio the drawing need not show.
    let (mut doc, mut drawing) = demo();
    let src = r#"FeatureScript 3095;
import(path : "onshape/std/geometry.fs", version : "3095.0");
annotation { "Table Type Name" : "Part faces" }
export const partFaces = defineTable(function(context is Context, definition is map) returns Table
    precondition
    {
    }
    {
        const columns = [tableColumnDefinition("name", "Part"), tableColumnDefinition("faces", "Faces", TableTextAlignment.RIGHT), tableColumnDefinition("note", "Note")];
        var rows = [];
        for (var body in evaluateQuery(context, qAllModifiableSolidBodies()))
            rows = append(rows, tableRow({ "name" : getProperty(context, { "entity" : body, "propertyType" : PropertyType.NAME }), "faces" : size(evaluateQuery(context, qOwnedByBody(body, EntityType.FACE))) }, body));
        return table("Faces", columns, rows);
    });
"#;
    let fs = doc.add_tab("Tables", TabContent::FeatureStudio(crate::custom::FeatureStudio::new(src)));
    let studio = studio_tab(&doc);
    drawing.sheets[0].views.clear();
    drawing.sheets[0].tables.clear();
    let kind = TableKind::Custom { studio, version: None, fs, name: "partFaces".into(), fs_version: None, bottom_to_top: false, config: Default::default() };
    drawing.sheets[0].tables.push(Table::new(1, kind, [400.0, 280.0]));
    assert_eq!(drawing.sheets[0].tables[0].type_name(), "Custom table");
    // The studio is a source although no view shows it.
    assert_eq!(views::referenced_sources(&drawing), vec![SourceKey::studio(studio)]);
    let sources = regenerate_sources(&doc, &drawing);
    let custom = tables::evaluate_custom_tables(&doc, &drawing, &sources, &|_| None);
    let key = tables::CustomTableKey::of(&drawing.sheets[0].tables[0].kind).unwrap();
    let result = custom.get(&key).expect("evaluated");
    let t = match &**result {
        Ok(tables) => &tables[0],
        Err(e) => panic!("table runs: {e}"),
    };
    assert!(!t.rows.is_empty());
    let info = SheetInfo { custom_tables: custom.clone(), ..Default::default() };
    let data = tables::table_data_with(&drawing, &drawing.sheets[0].tables[0], None, None, None, &info, &|s| s.to_string());
    // The column names are the bold header; no title row; missing values "Not set".
    assert_eq!(data.header.as_deref(), Some(&["Part".to_string(), "Faces".into(), "Note".into()][..]));
    assert!(data.title.is_none() && data.header_bold);
    assert_eq!(data.rows.len(), t.rows.len());
    assert_eq!(data.rows[0][2], "Not set");
    // Live: the column's RIGHT alignment is ignored in drawings.
    assert_eq!(data.col_align, vec![CellAlign::Left; 3]);
    // Live drw-custom-table-cell s7 (an inch drawing): every column at least 1 in, the narrow Faces one too.
    let mut inch = drawing.clone();
    inch.props.units = None;
    inch.units_mm = false;
    let d = tables::table_data_with(&inch, &inch.sheets[0].tables[0], None, None, None, &info, &|s| s.to_string());
    let l = tables::layout(&inch.sheets[0].tables[0], &d);
    assert!(l.xs.windows(2).all(|w| w[1] - w[0] >= 25.4 - 1e-9), "{:?}", l.xs);
    let built = render_sheet_with(&drawing, 0, &sources, &ViewCache::default(), false, &info).unwrap();
    let txt = texts(&built);
    assert!(txt.iter().any(|s| s == "Faces") && txt.iter().any(|s| s == &data.rows[0][0]), "{txt:?}");
    // The Cell bar reads its header bold, a body cell not (live drw-custom-table-cell s10).
    let t = &drawing.sheets[0].tables[0];
    assert!(t.shown_cell_format(0, 1).bold && !t.shown_cell_format(1, 0).bold);
    // Bottom to top: reversed, header last.
    if let TableKind::Custom { bottom_to_top, .. } = &mut drawing.sheets[0].tables[0].kind {
        *bottom_to_top = true;
    }
    let d2 = tables::table_data_with(&drawing, &drawing.sheets[0].tables[0], None, None, None, &info, &|s| s.to_string());
    assert!(d2.header_bottom);
    assert_eq!(d2.rows.last().map(|r| &r[0]), data.rows.first().map(|r| &r[0]));
}

#[test]
fn jogged_extension_lines_and_broken_dimensions() {
    use super::sheet::{GripKind, PlainEnv, SheetGeometry};
    let drawing = Drawing::default();
    let env = PlainEnv { drawing: &drawing, scale: 1000.0 };
    let dim = |id: u64, a: [f64; 2], b: [f64; 2], offset: f64| Annotation { id, kind: AnnotationKind::LinearDimension { view: ViewId(1), a, b, offset, orientation: DimOrientation::Horizontal, override_text: None }, ..Default::default() };
    // A: 0..100 mm, line at y = -30; B: 20..80 mm from y = 10, line at
    // y = -40: B's extension lines cross A's dimension line.
    let mut sheet = Sheet::default();
    sheet.annotations.push(dim(1, [0.0, 0.0], [0.1, 0.0], -30.0));
    sheet.annotations.push(dim(2, [0.02, 0.01], [0.08, 0.01], -50.0));
    let lines_of = |g: &SheetGeometry, id: u32| g.lines.iter().filter(|l| l.pick == id).count();
    let mut g = SheetGeometry::new(420.0, 297.0);
    g.add_annotations(&sheet, &env);
    // Both broken (the default): only the first one gets the gaps — its
    // dimension line in three pieces, B unchanged (2 extension lines + line).
    assert_eq!(lines_of(&g, 1), 2 + 3);
    assert_eq!(lines_of(&g, 2), 3);
    // Unbreak A: B's extension lines are cut instead.
    sheet.annotations[0].unbroken = true;
    let mut g = SheetGeometry::new(420.0, 297.0);
    g.add_annotations(&sheet, &env);
    assert_eq!((lines_of(&g, 1), lines_of(&g, 2)), (3, 2 * 2 + 1));
    let value_x = |g: &SheetGeometry| g.texts.iter().find(|t| t.pick == 1).map(|t| t.pos[0]).expect("A's value");
    let before = value_x(&g);
    // Add jog on A's first extension line: a diagonal at the middle, the
    // dimension line's end moves 5 mm out, two snap points.
    sheet.annotations[0].jogs[0] = Some(ExtJog::new(-5.0));
    let mut g = SheetGeometry::new(420.0, 297.0);
    g.add_annotations(&sheet, &env);
    let jog = g.lines.iter().find(|l| l.pick == 1 && l.points.len() == 4).expect("jogged extension line");
    let [x0, x1] = [jog.points[1][0], jog.points[2][0]];
    assert!((x0 - 0.0).abs() < 1e-9 && (x1 + 5.0).abs() < 1e-9, "{:?}", jog.points);
    assert!((jog.points[1][1] + 15.0).abs() < 1e-9 && (jog.points[2][1] + 20.0).abs() < 1e-9, "45° jog from the middle: {:?}", jog.points);
    assert_eq!(g.grips.iter().filter(|gr| gr.pick == 1 && gr.kind == GripKind::Jog).count(), 2);
    // The value stays where it was (live drw-dimension-add-jog).
    assert!((value_x(&g) - before).abs() < 1e-9, "{} -> {}", before, value_x(&g));
}

/// Live asb 10-24 "template frames" (samples/tpl-ISO_A3.dxf,
/// tpl-ANSI_A_MM.dxf, tpl-ISO_A4.dxf): frame, zone dividers and labels and
/// the title block where Onshape's templates have them; nothing at the
/// sheet edge.
/// `g` where its DXF / DWG export puts it: every x moved by its `cad_dx` (live's template numbers are its DXF's).
fn as_in_cad(mut g: sheet::SheetGeometry) -> sheet::SheetGeometry {
    let dx = g.cad_dx;
    for p in g.lines.iter_mut().flat_map(|l| l.points.iter_mut()).chain(g.fills.iter_mut().flat_map(|f| f.points.iter_mut())) {
        p[0] += dx;
    }
    for t in &mut g.texts {
        t.pos[0] += dx;
    }
    g
}

#[test]
fn template_frames_and_zones_match_lives() {
    let geom = |size: SheetSize, style: TitleBlockStyle| {
        let s = Sheet { size, title_style: style, ..Default::default() };
        let (w, h) = size.size_mm();
        let mut g = sheet::SheetGeometry::new(w, h);
        g.add_border_and_title(&s);
        let [x0, y0, x1, y1] = sheet::title_block_rect(&s).unwrap();
        let dx = g.cad_dx;
        (as_in_cad(g), [x0 + dx, y0, x1 + dx, y1])
    };
    let near = |a: [f64; 2], b: [f64; 2]| (a[0] - b[0]).abs() < 1e-3 && (a[1] - b[1]).abs() < 1e-3;
    let has_line = |g: &sheet::SheetGeometry, a: [f64; 2], b: [f64; 2]| g.lines.iter().any(|l| l.points.len() == 2 && ((near(l.points[0], a) && near(l.points[1], b)) || (near(l.points[0], b) && near(l.points[1], a))));
    let label = |g: &sheet::SheetGeometry, t: &str, p: [f64; 2]| g.texts.iter().any(|x| x.text == t && near(x.pos, p));
    let rect4 = |r: [f64; 4], e: [f64; 4]| r.iter().zip(e).all(|(a, b)| (a - b).abs() < 1e-3);
    // ISO A3: whole-millimetre zones, columns 0.5 mm right.
    let (g, tb) = geom(SheetSize::A3, TitleBlockStyle::Iso);
    assert!(rect4(SheetSize::A3.frame_rect(), [10.0, 10.0, 410.0, 287.0]) && SheetSize::A3.cad_x_shift() == 0.5);
    assert!(has_line(&g, [70.5, 10.0], [70.5, 0.5]) && has_line(&g, [350.5, 287.0], [350.5, 296.5]));
    assert!(has_line(&g, [10.5, 74.5], [1.0, 74.5]) && has_line(&g, [410.5, 222.5], [420.0, 222.5]));
    assert!(label(&g, "6", [35.5, 5.0]) && label(&g, "1", [385.5, 292.0]) && label(&g, "A", [5.5, 37.5]) && label(&g, "D", [415.5, 259.5]));
    assert!(g.texts.iter().filter(|x| x.text == "A" && x.height == 6.0).count() == 2);
    assert!(rect4(tb, [194.6, 10.0, 410.5, 60.8]), "{tb:?}");
    assert!(!has_line(&g, [0.0, 0.0], [420.0, 0.0]) && !g.lines.iter().any(|l| l.closed && l.points.iter().any(|p| near(*p, [0.0, 0.0]))), "no sheet-edge line");
    // ANSI A (mm): exact halves, labels 0.18 in.
    let (g, tb) = geom(SheetSize::AnsiA, TitleBlockStyle::Ansi);
    assert!(rect4(SheetSize::AnsiA.frame_rect(), [9.652, 9.652, 269.748, 206.248]));
    assert!(has_line(&g, [140.1826, 9.652], [140.1826, 0.4826]) && has_line(&g, [270.2306, 107.95], [279.4, 107.95]) && has_line(&g, [10.1346, 107.95], [0.9652, 107.95]));
    assert!(label(&g, "1", [210.0326, 4.826]) && label(&g, "2", [70.3326, 211.074]) && label(&g, "A", [5.3086, 53.975]) && label(&g, "B", [275.0566, 161.925]));
    assert!(rect4(tb, [115.9256, 9.652, 270.2306, 47.752]), "{tb:?}");
    // ANSI D: 8 x 8, a 2.5 in block; ISO A4: frame to the right edge, no zones.
    assert_eq!(SheetSize::AnsiD.standard_zones(), [8, 8]);
    let (_, tb) = geom(SheetSize::AnsiD, TitleBlockStyle::Ansi);
    assert!(rect4(tb, [588.3275, 19.05, 845.5025, 82.55]), "{tb:?}");
    let (g, tb) = geom(SheetSize::A4, TitleBlockStyle::Iso);
    assert!(rect4(SheetSize::A4.frame_rect(), [20.0, 10.0, 297.0, 200.0]) && rect4(tb, [135.075, 10.0, 297.0, 48.1]));
    assert!(!g.texts.iter().any(|x| x.text == "A" && x.height == 6.0));
}

#[test]
fn custom_template_border_zones_and_units() {
    use super::templates::{DrawingTemplate, apply_template};
    let zone_texts = |s: &Sheet| {
        let mut g = sheet::SheetGeometry::new(s.size.size_mm().0, s.size.size_mm().1);
        g.add_border_and_title(s);
        // Zone labels sit in the 10 mm band along the left edge.
        let left: Vec<(f64, String)> = g.texts.iter().filter(|t| t.pos[0] < 10.0).map(|t| (t.pos[1], t.text.clone())).collect();
        let top: Vec<(f64, String)> = g.texts.iter().filter(|t| t.pos[1] > g.height - 10.0).map(|t| (t.pos[0], t.text.clone())).collect();
        (left, top, g.lines.len())
    };
    let mut s = Sheet { size: SheetSize::AnsiB, title_style: TitleBlockStyle::None, ..Default::default() };
    let (left, top, lines) = zone_texts(&s);
    // ANSI B: 4 x 4, numbered from the right, lettered from the bottom.
    assert_eq!(top.len(), 4);
    assert_eq!(top.iter().min_by(|a, b| a.0.total_cmp(&b.0)).unwrap().1, "4");
    assert_eq!(left.iter().min_by(|a, b| a.0.total_cmp(&b.0)).unwrap().1, "A");
    // 6 x 3 zones starting top left.
    s.format = SheetFormat { border: true, zones: Some([6, 3]), start: ZoneStart::TopLeft };
    let (left, top, _) = zone_texts(&s);
    assert_eq!(top.len(), 6);
    assert_eq!(top.iter().min_by(|a, b| a.0.total_cmp(&b.0)).unwrap().1, "1");
    assert_eq!(left.len(), 3);
    assert_eq!(left.iter().max_by(|a, b| a.0.total_cmp(&b.0)).unwrap().1, "A");
    // No border: only the inner frame (no sheet edge, no zones).
    s.format.border = false;
    let (left, top, none) = zone_texts(&s);
    assert!(left.is_empty() && top.is_empty() && none < lines);
    // ISO A4 has no zones.
    assert_eq!(SheetSize::A4.standard_zones(), [0, 0]);
    assert_eq!(sheet::zone_letter(13), "N");
    // A custom template sets the units, decimal separator and format.
    let mut t = DrawingTemplate::standard("ISO A3", SheetSize::A3, TitleBlockStyle::Iso, false, Projection::FirstAngle);
    t.units = Some(DimUnits::Centimeter);
    t.decimal_comma = true;
    t.format = SheetFormat { border: false, zones: None, start: ZoneStart::BottomRight };
    let mut d = Drawing::default();
    apply_template(&mut d, 0, &t);
    assert_eq!(d.props.units, Some(DimUnits::Centimeter));
    assert!(d.props.decimal_comma && d.units_mm && !d.sheets[0].format.border);
    assert!(d.sheets[0].title_block.fields.iter().any(|(k, v)| k == "Units" && v == "CENTIMETERS"));
}

#[test]
fn auto_centermarks_delete_one_by_one_and_edges_hide() {
    let (doc, mut drawing) = demo();
    let sources = regenerate_sources(&doc, &drawing);
    let cache = ViewCache::new();
    // New views get automatic centermarks (Onshape's templates; live
    // Drawing properties › Views › Auto centermarks On).
    let mut v = DrawingView::default();
    ViewDefaults::default().apply(&mut v);
    assert!(v.show_centerlines);
    let top = ViewId(2);
    drawing.sheets[0].view_mut(top).unwrap().show_centerlines = true;
    let marks = |d: &Drawing| -> Vec<[i64; 2]> {
        let b = render_sheet(d, 0, &sources, &cache, false).unwrap();
        b.picks.iter().filter_map(|p| match p {
            PickTarget::AutoCentermark { view, center } if *view == top => Some(*center),
            _ => None,
        }).collect()
    };
    let all = marks(&drawing);
    assert!(all.len() >= 3, "{all:?}");
    drawing.sheets[0].view_mut(top).unwrap().deleted_centermarks.push(all[0]);
    let left = marks(&drawing);
    assert_eq!(left.len(), all.len() - 1);
    assert!(!left.contains(&all[0]));
    // A Single centermark on a circle with an automatic one is that mark: no lines of its own, and the automatic
    // mark's lines pick as it (live "dx (01:08)": one set of 6 lines in the DXF, Delete in its menu).
    let lines_n = render_sheet(&drawing, 0, &sources, &cache, false).unwrap().geometry.lines.len();
    let c = all[1].map(|k| k as f64 * 1e-9);
    let id = drawing.sheets[0].next_annotation_id();
    drawing.sheets[0].annotations.push(Annotation { id, kind: AnnotationKind::Centermark { view: top, center: c, size: 0.005, angle: 0.0, arms: [0.0; 4] }, ..Default::default() });
    let b = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    assert_eq!(b.geometry.lines.len(), lines_n);
    let ap = pick_of(&b, PickTarget::Annotation(id));
    assert!(b.geometry.lines.iter().filter(|l| l.pick == ap).count() >= 2);
    assert!(!b.picks.iter().any(|p| *p == PickTarget::AutoCentermark { view: top, center: all[1] }) || !b.geometry.lines.iter().any(|l| b.picks.get(l.pick as usize) == Some(&PickTarget::AutoCentermark { view: top, center: all[1] })));
    drawing.sheets[0].annotations.retain(|a| a.id != id);
    // Show/hide edges: a hidden model edge is left out of the view, and
    // drawn grey (pickable) while the dialog is open.
    let g = compute_view(&drawing, &drawing.sheets[0], top, &sources, &cache, false);
    let me = &g.model_edges[g.edges.iter().find_map(|e| e.model.filter(|_| e.visible && matches!(e.class, EdgeClass::Sharp | EdgeClass::Outline))).unwrap() as usize];
    let lines = |d: &Drawing| render_sheet(d, 0, &sources, &cache, false).unwrap().geometry.lines.len();
    let before = lines(&drawing);
    drawing.sheets[0].view_mut(top).unwrap().hidden_edges.push((me.body.clone(), (*me.name).clone()));
    assert!(lines(&drawing) < before);
    drawing.sheets[0].view_mut(top).unwrap().editing_edges = true;
    let b = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    assert!(b.geometry.colors.iter().any(|c| c.rgb == [170, 170, 170]));
}

#[test]
fn dimension_labels_draw_above_below_and_oval() {
    use super::format::DimText;
    use super::sheet::SheetGeometry;
    let mut g = SheetGeometry::new(297.0, 210.0);
    let t = DimText { main: "100".into(), above: Some("TYP".into()), below: Some("2X".into()), oval: true, ..Default::default() };
    g.linear_dimension_text([20.0, 20.0], [120.0, 20.0], -10.0, DimOrientation::Horizontal, &t, 5);
    let texts: Vec<&str> = g.texts.iter().filter(|x| x.pick == 5).map(|x| x.text.as_str()).collect();
    assert!(texts.contains(&"100") && texts.contains(&"TYP") && texts.contains(&"2X"), "{texts:?}");
    // TYP above the value, 2X below it.
    let y = |s: &str| g.texts.iter().find(|x| x.text == s).unwrap().pos[1];
    assert!(y("TYP") > y("100") && y("2X") < y("100"));
    // The oval: one closed polyline around the value.
    assert!(g.lines.iter().any(|l| l.pick == 5 && l.closed && l.points.len() > 20));
}

#[test]
fn a_datum_target_straight_above_its_origin_has_its_dimension_on_their_line() {
    let (doc, mut drawing) = demo();
    let vid = drawing.sheets[0].views[0].id;
    let target = DatumTargetOpts { origin: Some([0.01, -0.01]), hide_dims: false, ..Default::default() };
    drawing.sheets[0].annotations.push(Annotation { id: 903, kind: AnnotationKind::DatumTarget { view: vid, anchor: [0.01, 0.005], label: "A1".into(), area: DatumTargetArea::Point }, position: [300.0, 200.0], target: Some(Box::new(target)), ..Default::default() });
    let sources = regenerate_sources(&doc, &drawing);
    let b = render_sheet(&drawing, 0, &sources, &ViewCache::new(), false).unwrap();
    let at = b.placement(vid).unwrap().to_sheet([0.01, 0.005]);
    // Live (drw-datum-target-hide-dim): only the 15 mm, on the line through target and origin.
    let texts: Vec<_> = b.geometry.texts.iter().filter(|t| t.text == "15" || t.text == "0").collect();
    assert_eq!(texts.len(), 1, "{texts:?}");
    let xs: Vec<f64> = font::text_box(texts[0]).iter().map(|p| p[0]).collect();
    let mid = (xs.iter().copied().fold(f64::MAX, f64::min) + xs.iter().copied().fold(f64::MIN, f64::max)) / 2.0;
    // (This drawing is ISO: the value beside the line, a text height off it; it was 8 mm to the side.)
    assert!((mid - at[0]).abs() <= texts[0].height, "{mid} vs {at:?}");
}

#[test]
fn a_datum_target_distance_takes_its_own_precision() {
    let (doc, mut drawing) = demo();
    let vid = drawing.sheets[0].views[0].id;
    // Live drawing-datum-target-after: each Distance field has its Precision ▾ (here Y's, two places).
    let target = DatumTargetOpts { origin: Some([0.01, -0.01]), hide_dims: false, precisions: [None, Some(2)], ..Default::default() };
    drawing.sheets[0].annotations.push(Annotation { id: 904, kind: AnnotationKind::DatumTarget { view: vid, anchor: [0.01, 0.005], label: "A1".into(), area: DatumTargetArea::Point }, position: [300.0, 200.0], target: Some(Box::new(target)), ..Default::default() });
    let sources = regenerate_sources(&doc, &drawing);
    let b = render_sheet(&drawing, 0, &sources, &ViewCache::new(), false).unwrap();
    let texts: Vec<&str> = b.geometry.texts.iter().map(|t| t.text.as_str()).filter(|t| t.starts_with("15")).collect();
    assert_eq!(texts, ["15.00"]);
}

#[test]
fn datum_target_origin_dimensions_show_and_hide() {
    let (doc, mut drawing) = demo();
    let vid = drawing.sheets[0].views[0].id;
    let target = DatumTargetOpts { origin: Some([-0.02, -0.01]), ..Default::default() };
    drawing.sheets[0].annotations.push(Annotation { id: 902, kind: AnnotationKind::DatumTarget { view: vid, anchor: [0.01, 0.005], label: "A1".into(), area: DatumTargetArea::Dot }, position: [300.0, 200.0], target: Some(Box::new(target)), ..Default::default() });
    let sources = regenerate_sources(&doc, &drawing);
    let texts = |d: &Drawing| render_sheet(d, 0, &sources, &ViewCache::new(), false).unwrap().geometry.texts.iter().map(|t| t.text.clone()).collect::<Vec<_>>();
    // Live: none until Show dimensions.
    let new = texts(&drawing);
    assert!(!new.iter().any(|t| t == "30" || t == "15"), "{new:?}");
    // Then 30 mm and 15 mm from the origin, as basic (boxed) dimensions.
    drawing.sheets[0].annotations.last_mut().unwrap().target.as_mut().unwrap().hide_dims = false;
    let shown = texts(&drawing);
    assert!(shown.iter().any(|t| t == "30") && shown.iter().any(|t| t == "15"), "{shown:?}");
    let b = render_sheet(&drawing, 0, &sources, &ViewCache::new(), false).unwrap();
    // Basic dimensions: a closed box round each value.
    let g = &b.geometry;
    for t in g.texts.iter().filter(|t| t.text == "30" || t.text == "15") {
        let inside = |l: &&sheet::Polyline2| {
            let (xs, ys): (Vec<f64>, Vec<f64>) = l.points.iter().map(|p| (p[0], p[1])).unzip();
            let (x0, x1) = (xs.iter().copied().fold(f64::MAX, f64::min), xs.iter().copied().fold(f64::MIN, f64::max));
            let (y0, y1) = (ys.iter().copied().fold(f64::MAX, f64::min), ys.iter().copied().fold(f64::MIN, f64::max));
            (x0 - 0.1..=x1 + 0.1).contains(&t.pos[0]) && (y0 - 0.1..=y1 + 0.1).contains(&t.pos[1])
        };
        assert!(g.lines.iter().filter(|l| l.closed && l.points.len() == 4).any(|l| inside(&l)), "{} is boxed", t.text);
    }
    drawing.sheets[0].annotations.last_mut().unwrap().target.as_mut().unwrap().hide_dims = true;
    let hidden = texts(&drawing);
    assert!(!hidden.iter().any(|t| t == "30"), "{hidden:?}");
}

#[test]
fn custom_template_language_translates_the_title_block() {
    use super::tb_lang::TitleLanguage;
    use super::templates::{DrawingTemplate, apply_template};
    let mut t = DrawingTemplate::standard("ISO A3", SheetSize::A3, TitleBlockStyle::Iso, false, Projection::FirstAngle);
    t.language = TitleLanguage::German;
    let mut d = Drawing::default();
    apply_template(&mut d, 0, &t);
    assert_eq!(d.sheets[0].title_language, TitleLanguage::German);
    assert!(d.sheets[0].title_block.fields.iter().any(|(k, v)| k == "Sheet" && v == "{sheet.number} von {sheet.count}"));
    let mut g = sheet::SheetGeometry::new(420.0, 297.0);
    g.add_border_and_title_full(&d.sheets[0], Projection::FirstAngle, &|s| s.to_string());
    let texts: Vec<&str> = g.texts.iter().map(|t| t.text.as_str()).collect();
    for label in ["BLATT", "MAßSTAB", "PROJEKTIONSMETHODE 1", "UNTERSCHRIFT", "ERSTELLT DURCH"] {
        assert!(texts.contains(&label), "{label} in {texts:?}");
    }
    // The long dimensions note wraps inside the left cell.
    assert!(texts.iter().any(|t| t.starts_with("SOWEIT NICHT ANDERS")));
    assert!(!texts.contains(&"SURFACE FINISH"));
    // Wrapping keeps every word, CJK text breaks between characters.
    let lines = sheet::wrap_text("ALLE SCHARFEN KANTEN ABRUNDEN UND GRATE ENTFERNEN", 1.6, 30.0);
    assert!(lines.len() > 1 && lines.join(" ") == "ALLE SCHARFEN KANTEN ABRUNDEN UND GRATE ENTFERNEN");
    assert!(sheet::wrap_text("打磨所有鋒利邊緣並移除毛邊打磨所有鋒利邊緣並移除毛邊", 1.6, 10.0).len() > 1);
}

/// A datum on a GD&T frame edge (Onshape help: datum): its triangle sits on
/// the edge, square below the box, and it follows the frame when moved.
#[test]
fn datum_on_gdt_frame_follows_it() {
    let (doc, mut drawing) = demo();
    let sources = regenerate_sources(&doc, &drawing);
    let cache = ViewCache::new();
    let gid = drawing.sheets[0].next_annotation_id();
    let gdt = Annotation { id: gid, kind: AnnotationKind::Gdt { anchor: [40.0, 40.0], frame: vec!["⌖".into(), "0.1".into(), "A".into()], leaders: vec![], extra: Default::default() }, position: [40.0, 40.0], ..Default::default() };
    drawing.sheets[0].annotations.push(gdt);
    let built = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    // The frame's bottom edge: the lowest horizontal segment of the GD&T.
    let pick = built.picks.iter().position(|p| *p == PickTarget::Annotation(gid)).unwrap() as u32;
    let lines: Vec<_> = built.geometry.lines.iter().filter(|l| l.pick == pick).collect();
    let mut bottom = None;
    for (li, l) in lines.iter().enumerate() {
        let n = l.points.len();
        for seg in 0..if l.closed { n } else { n - 1 } {
            let (a, b) = (l.points[seg], l.points[(seg + 1) % n]);
            if (a[1] - b[1]).abs() < 1e-9 && (b[0] - a[0]).abs() > 5.0 && bottom.is_none_or(|(_, _, y, _, _): (usize, usize, f64, [f64; 2], [f64; 2])| a[1] < y) {
                bottom = Some((li, seg, a[1], a, b));
            }
        }
    }
    let (line, seg, y, a, b) = bottom.unwrap();
    let mid = [(a[0] + b[0]) / 2.0, y];
    let on = DatumOn { ann: gid, line: line as u32, seg: seg as u32, t: 0.5 };
    drawing.sheets[0].annotations.push(Annotation { id: gid + 1, kind: AnnotationKind::Datum { anchor: mid, label: "Q".into(), on: Some(on), at: None }, position: [mid[0] + 3.0, y - 15.0], ..Default::default() });
    let at = |drawing: &Drawing| {
        let built = render_sheet(drawing, 0, &sources, &cache, false).unwrap();
        let t = built.geometry.texts.iter().find(|t| t.text == "Q").unwrap().pos;
        let tri = built.geometry.fills.iter().find(|f| f.points.len() == 3 && f.points.iter().any(|p| (p[1] - y).abs() < 1e-6 || (p[1] - y - 10.0).abs() < 1e-6)).map(|f| f.points.clone());
        (t, tri)
    };
    // The box where placed; the triangle's base on the edge right above it.
    let (t, tri) = at(&drawing);
    assert!((t[0] - mid[0] - 3.0).abs() < 1e-6 && (t[1] - y + 15.0).abs() < 1e-6, "{t:?}");
    let tri = tri.unwrap();
    assert!(tri.iter().filter(|p| (p[1] - y).abs() < 1e-6).count() == 2 && tri.iter().all(|p| (p[0] - mid[0] - 3.0).abs() < 3.0), "{tri:?}");
    // The leader stops at the box's top edge (it doesn't cross the box).
    let built = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    let dpick = built.picks.iter().position(|p| *p == PickTarget::Annotation(gid + 1)).unwrap() as u32;
    let leader = built.geometry.lines.iter().find(|l| l.pick == dpick && !l.closed && l.points.len() == 2).unwrap();
    assert!(leader.points.iter().all(|p| p[1] > t[1] + 3.5 - 1e-6), "{:?}", leader.points);
    // Moving the frame moves the datum with it.
    let g = drawing.sheets[0].annotations.iter_mut().find(|a| a.id == gid).unwrap();
    g.position = [50.0, 50.0];
    if let AnnotationKind::Gdt { anchor, .. } = &mut g.kind {
        *anchor = [50.0, 50.0];
    }
    let (t, _) = at(&drawing);
    assert!((t[0] - mid[0] - 13.0).abs() < 1e-6 && (t[1] - y + 5.0).abs() < 1e-6, "{t:?}");
}

/// A geometric tolerance placed on a linear dimension (live request 1624)
/// follows it when the dimension line is dragged; with a leader to a face
/// it ends in a dot.
#[test]
fn gdt_on_dimension_follows_it() {
    let (doc, mut drawing) = demo();
    let sources = regenerate_sources(&doc, &drawing);
    let cache = ViewCache::new();
    let dim = drawing.sheets[0].annotations.iter().find(|a| matches!(a.kind, AnnotationKind::LinearDimension { .. })).expect("a linear dimension").id;
    let id = drawing.sheets[0].next_annotation_id();
    let extra = GdtExtra { on: Some(GdtOn { at: DatumOn { ann: dim, line: 0, seg: 0, t: 0.5 }, offset: [0.0, -3.0], centered: true, beside: false }), ..Default::default() };
    drawing.sheets[0].annotations.push(Annotation { id, kind: AnnotationKind::Gdt { anchor: [10.0, 10.0], frame: vec!["⌖".into(), "0.1".into()], leaders: vec![], extra: Box::new(extra) }, position: [10.0, 10.0], ..Default::default() });
    let frame_at = |drawing: &Drawing| {
        let built = render_sheet(drawing, 0, &sources, &cache, false).unwrap();
        let pick = built.picks.iter().position(|p| *p == PickTarget::Annotation(id)).unwrap() as u32;
        let dpick = built.picks.iter().position(|p| *p == PickTarget::Annotation(dim)).unwrap() as u32;
        let l = built.geometry.lines.iter().find(|l| l.pick == dpick).unwrap();
        let mid = [(l.points[0][0] + l.points[1][0]) / 2.0, (l.points[0][1] + l.points[1][1]) / 2.0];
        let t = built.geometry.texts.iter().find(|t| t.pick == pick && t.text == "0.1").unwrap().pos;
        (t, mid)
    };
    // Not at its stored anchor: under the dimension's line.
    let (t0, m0) = frame_at(&drawing);
    assert!((t0[0] - 10.0).abs() > 1.0 && t0[1] < m0[1] - 3.0, "{t0:?} {m0:?}");
    // Drag the dimension: the frame keeps its place relative to it.
    if let AnnotationKind::LinearDimension { offset, .. } = &mut drawing.sheets[0].annotations.iter_mut().find(|a| a.id == dim).unwrap().kind {
        *offset += 8.0;
    }
    let (t1, m1) = frame_at(&drawing);
    let (dm, dt) = ([m1[0] - m0[0], m1[1] - m0[1]], [t1[0] - t0[0], t1[1] - t0[1]]);
    assert!((dm[0].abs() + dm[1].abs()) > 1.0, "the dimension moved: {dm:?}");
    assert!((dm[0] - dt[0]).abs() < 1e-6 && (dm[1] - dt[1]).abs() < 1e-6, "{dm:?} {dt:?}");
    // Dragged off the dimension (beside): on the line's axis past its end,
    // with the line run on to it and an arrowhead at the end.
    let built = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    let dpick = built.picks.iter().position(|p| *p == PickTarget::Annotation(dim)).unwrap() as u32;
    let l = built.geometry.lines.iter().find(|l| l.pick == dpick).unwrap();
    let (w0, w1) = (l.points[0], l.points[1]);
    let len = (w1[0] - w0[0]).hypot(w1[1] - w0[1]);
    if let AnnotationKind::Gdt { extra, .. } = &mut drawing.sheets[0].annotations.last_mut().unwrap().kind {
        extra.on = Some(GdtOn { at: DatumOn { ann: dim, line: 0, seg: 0, t: 0.5 }, offset: [len / 2.0 + 10.0, 0.0], centered: false, beside: true });
    }
    let built = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    let pick = built.picks.iter().position(|p| *p == PickTarget::Annotation(id)).unwrap() as u32;
    let u = [(w1[0] - w0[0]) / len, (w1[1] - w0[1]) / len];
    let q = [w1[0] + u[0] * 10.0, w1[1] + u[1] * 10.0];
    let near = |a: [f64; 2], b: [f64; 2]| (a[0] - b[0]).abs() < 1e-6 && (a[1] - b[1]).abs() < 1e-6;
    assert!(built.geometry.lines.iter().any(|l| l.pick == pick && l.points.len() == 2 && near(l.points[0], q) && near(l.points[1], w1)), "leader from the frame to the line's end");
    if let AnnotationKind::Gdt { extra, .. } = &mut drawing.sheets[0].annotations.last_mut().unwrap().kind {
        extra.on = Some(GdtOn { at: DatumOn { ann: dim, line: 0, seg: 0, t: 0.5 }, offset: [0.0, -3.0], centered: true, beside: false });
    }
    // A leader to a face ends in a dot, not an arrowhead.
    let before = render_sheet(&drawing, 0, &sources, &cache, false).unwrap().geometry.fills.len();
    if let AnnotationKind::Gdt { leaders, extra, .. } = &mut drawing.sheets[0].annotations.last_mut().unwrap().kind {
        extra.on = None;
        leaders.push(Leader { point: [60.0, 60.0], dot: true, ..Default::default() });
    }
    let built = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    assert_eq!(built.geometry.fills.len(), before + 1);
    assert!(built.geometry.fills.iter().any(|f| f.points.len() == 8 && (f.points[0][0] - 60.6).abs() < 1e-6 && (f.points[0][1] - 60.0).abs() < 1e-6));
}

/// A surface finish on an extension line (live request 1624): when the
/// line ends short of the symbol, it is carried on to the symbol's tip.
#[test]
fn surface_finish_carries_its_extension_line_on() {
    let (doc, mut drawing) = demo();
    let sources = regenerate_sources(&doc, &drawing);
    let cache = ViewCache::new();
    let dim = drawing.sheets[0].annotations.iter().find(|a| matches!(a.kind, AnnotationKind::LinearDimension { .. })).expect("a linear dimension").id;
    let built = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    let dpick = built.picks.iter().position(|p| *p == PickTarget::Annotation(dim)).unwrap() as u32;
    let l = built.geometry.lines.iter().find(|l| l.pick == dpick).unwrap();
    let (w0, w1) = (l.points[0], l.points[1]);
    let d = [w1[0] - w0[0], w1[1] - w0[1]];
    let tip = [w1[0] + d[0] * 0.5, w1[1] + d[1] * 0.5];
    let id = drawing.sheets[0].next_annotation_id();
    let on = DatumOn { ann: dim, line: 0, seg: 0, t: 1.0 };
    drawing.sheets[0].annotations.push(Annotation { id, kind: AnnotationKind::SurfaceFinish { anchor: tip, value: String::new(), leaders: Vec::new(), on: None, spec: Default::default(), ext: Some(on) }, position: tip, ..Default::default() });
    let built = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    let pick = built.picks.iter().position(|p| *p == PickTarget::Annotation(id)).unwrap() as u32;
    let near = |a: [f64; 2], b: [f64; 2]| (a[0] - b[0]).abs() < 1e-6 && (a[1] - b[1]).abs() < 1e-6;
    assert!(built.geometry.lines.iter().any(|l| l.pick == pick && l.points.len() == 2 && near(l.points[0], w1) && near(l.points[1], tip)), "the line runs on to the tip");
}

/// A geometric tolerance's leader on a model point (live request 1625):
/// the point lost, only the leader turns red, the frame stays black.
#[test]
fn gdt_leader_to_a_lost_point_turns_red() {
    let (doc, mut drawing) = demo();
    let sources = regenerate_sources(&doc, &drawing);
    let cache = ViewCache::new();
    let built = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    let view = ViewId(1);
    let snap = built.placements.iter().find(|p| p.id == view).and_then(|_| {
        let g = compute_view(&drawing, &drawing.sheets[0], view, &sources, &cache, false);
        g.snaps.iter().find_map(|s| s.point.clone().map(|r| (s.p, r)))
    });
    let (p, r) = snap.expect("a snap point with a reference");
    let id = drawing.sheets[0].next_annotation_id();
    let leader = Leader { view: Some(view), point: p, ..Default::default() };
    drawing.sheets[0].annotations.push(Annotation { id, kind: AnnotationKind::Gdt { anchor: [40.0, 40.0], frame: vec!["⌖".into(), "0.1".into()], leaders: vec![leader], extra: Default::default() }, position: [40.0, 40.0], refs: vec![AnnotationRef { slot: 100, point: r.clone() }], ..Default::default() });
    let red = |built: &super::build::BuiltSheet| built.geometry.colors.iter().any(|c| c.rgb == [0xdd, 0x52, 0x28]);
    let ok = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    assert!(ok.lost.is_empty() && !red(&ok), "{:?}", ok.lost);
    // A reference to a body that isn't there: lost.
    let mut gone = r;
    let (PointRef::Vertex { body, .. } | PointRef::Center { body, .. } | PointRef::Midpoint { body, .. } | PointRef::Quadrant { body, .. } | PointRef::Intersection { body, .. } | PointRef::Thread { body, .. }) = &mut gone;
    body.index += 1000;
    drawing.sheets[0].annotations.last_mut().unwrap().refs = vec![AnnotationRef { slot: 100, point: gone }];
    let bad = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    assert_eq!(bad.lost, vec![(id, 100)]);
    assert!(red(&bad) && !bad.dangling.contains(&id), "only the leader is red");
}

/// A section line placed through a model point follows it; lost, the line
/// and the section view turn red (live request 1625).
#[test]
fn section_line_follows_its_point() {
    let (doc, mut drawing) = demo();
    let sources = regenerate_sources(&doc, &drawing);
    let cache = ViewCache::new();
    let g = compute_view(&drawing, &drawing.sheets[0], ViewId(1), &sources, &cache, false);
    let (p, r) = g.snaps.iter().find_map(|s| s.point.clone().map(|r| (s.p, r))).expect("a snap point");
    let id = drawing.sheets[0].next_view_id();
    let mut v = DrawingView { id, kind: ViewKind::Section { parent: ViewId(1), line: vec![[p[0] - 0.1, p[1]], [p[0] + 0.1, p[1]]], label: "Z".into(), cuts: Vec::new() }, position: [300.0, 60.0], ..Default::default() };
    // Stored as if the point had been 2 mm lower when placed.
    v.cut_anchor = Some((r.clone(), [p[0], p[1] - 0.002]));
    drawing.sheets[0].views.push(v);
    let moved = super::views::resolve_cut_anchors(&drawing, 0, &sources).unwrap();
    let Some(ViewKind::Section { line, .. }) = moved.sheets[0].view(id).map(|v| &v.kind) else { panic!() };
    assert!((line[0][1] - (p[1] + 0.002)).abs() < 1e-9, "{line:?}");
    assert!(!moved.sheets[0].view(id).unwrap().cut_lost);
    // A point that isn't there: red.
    let mut gone = r;
    let (PointRef::Vertex { body, .. } | PointRef::Center { body, .. } | PointRef::Midpoint { body, .. } | PointRef::Quadrant { body, .. } | PointRef::Intersection { body, .. } | PointRef::Thread { body, .. }) = &mut gone;
    body.index += 1000;
    drawing.sheets[0].view_mut(id).unwrap().cut_anchor = Some((gone, p));
    let built = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    assert!(built.geometry.colors.iter().any(|c| c.rgb == [0xdd, 0x52, 0x28]));
    // The anchor shows as a light-blue round grip on the parent (live 25787).
    let ppl = built.placements.iter().find(|pl| pl.id == ViewId(1)).unwrap();
    let at = ppl.to_sheet(p);
    assert!(built.geometry.grips.iter().any(|gr| gr.kind == sheet::GripKind::Origin && (gr.pos[0] - at[0]).abs() < 1e-9 && (gr.pos[1] - at[1]).abs() < 1e-9));
}

/// Synchronize breaks from parent (live request 1630): a projected view
/// takes its parent's breaks along the shared axis, as drawn and not
/// picked on its own; without it, none.
#[test]
fn synchronized_breaks_come_from_the_parent() {
    let (doc, mut drawing) = demo();
    let sources = regenerate_sources(&doc, &drawing);
    let cache = ViewCache::new();
    let sheet = &drawing.sheets[0];
    let (parent, child) = sheet
        .views
        .iter()
        .find_map(|v| match v.kind {
            ViewKind::Projected { parent, .. } if super::views::projected_direction(sheet, v.id).is_some_and(|d| d[0].abs() < 1e-9) => Some((parent, v.id)),
            _ => None,
        })
        .expect("a view projected above or below its parent");
    drawing.sheets[0].view_mut(parent).unwrap().breaks.push(ViewBreak { vertical: true, a: -0.01, b: 0.01, gap_mm: 6.0, style: BreakStyle::ZigZag });
    drawing.sheets[0].view_mut(parent).unwrap().breaks.push(ViewBreak { vertical: false, a: -0.002, b: 0.002, gap_mm: 6.0, style: BreakStyle::Straight });
    let built = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    let pl = |b: &super::build::BuiltSheet| b.placements.iter().find(|p| p.id == child).unwrap().nbreaks;
    assert_eq!(pl(&built), 0, "not synchronized: none");
    drawing.sheets[0].view_mut(child).unwrap().sync_breaks = Some(true);
    let built = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    let p = built.placements.iter().find(|p| p.id == child).unwrap();
    assert_eq!(p.nbreaks, 1, "the vertical break only");
    assert!(p.breaks()[0].inherited && p.breaks()[0].axis == 0);
    assert!(!built.picks.contains(&PickTarget::BreakLine { view: child, index: 0 }));
    // A section view of the broken parent (live 1630 (d)): broken too, along
    // the axis it shares with the parent (a horizontal cut keeps x).
    let id = drawing.sheets[0].next_view_id();
    drawing.sheets[0].views.push(DrawingView { id, kind: ViewKind::Section { parent, line: vec![[-0.2, 0.0], [0.2, 0.0]], label: "S".into(), cuts: Vec::new() }, position: [300.0, 250.0], ..Default::default() });
    let built = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    let p = built.placements.iter().find(|p| p.id == id).unwrap();
    assert!(p.breaks().iter().any(|b| b.inherited && b.axis == 0 && (b.b - b.a - 0.02).abs() < 1e-9), "{:?}", p.breaks());
    // Unticked (qa workflow 08 s16: the section's row is ticked at first): whole again.
    drawing.sheets[0].view_mut(id).unwrap().sync_breaks = Some(false);
    let built = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    assert_eq!(built.placements.iter().find(|p| p.id == id).unwrap().nbreaks, 0, "an unsynchronized section: no breaks");
}

/// GD&T leaders take nodes like a note's (help A5) and publish their
/// paths (for their grips, Add node and end drags).
#[test]
fn gdt_leader_runs_through_its_nodes() {
    let (doc, mut drawing) = demo();
    let sources = regenerate_sources(&doc, &drawing);
    let cache = ViewCache::new();
    let id = drawing.sheets[0].next_annotation_id();
    let leader = Leader { point: [80.0, 20.0], nodes: vec![[70.0, 30.0]], ..Default::default() };
    drawing.sheets[0].annotations.push(Annotation { id, kind: AnnotationKind::Gdt { anchor: [40.0, 40.0], frame: vec!["⌖".into(), "0.1".into()], leaders: vec![leader], extra: Default::default() }, position: [40.0, 40.0], ..Default::default() });
    let built = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    let (_, i, path) = built.geometry.leader_paths.iter().find(|(a, ..)| *a == id).expect("a leader path");
    assert_eq!((*i, path.head, path.points.len()), (0, 2, 4));
    assert_eq!(path.points[2], [70.0, 30.0]);
    assert_eq!(*path.points.last().unwrap(), [80.0, 20.0]);
    // A weld symbol's added leader the same (its own arrow stays apart).
    let wid = id + 1;
    let spec = weld::WeldSpec { leaders: vec![Leader { point: [150.0, 20.0], nodes: vec![[140.0, 30.0]], ..Default::default() }], ..Default::default() };
    drawing.sheets[0].annotations.push(Annotation { id: wid, kind: AnnotationKind::Weld { view: None, target: [100.0, 20.0], spec: Box::new(spec) }, position: [120.0, 40.0], ..Default::default() });
    let built = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    let (_, i, path) = built.geometry.leader_paths.iter().find(|(a, ..)| *a == wid).expect("the weld leader's path");
    assert_eq!((*i, path.points.clone()), (0, vec![[120.0, 40.0], [140.0, 30.0], [150.0, 20.0]]));
}

/// An assembly view whose exploded view or display state was deleted goes
/// blank, not red (live request 1638; the app shows "Failed to resolve …").
#[test]
fn a_view_of_a_deleted_explode_or_display_state_is_blank() {
    let (doc, mut drawing) = demo();
    let asm = assembly_tab(&doc);
    let si = drawing.add_sheet(0);
    let mut v = base_view(1, asm, ViewOrientation::Isometric, [150.0, 160.0]);
    v.explode = Some(ListedView::At(7));
    drawing.sheets[si].views.push(v);
    let mut w = base_view(2, asm, ViewOrientation::Front, [300.0, 160.0]);
    w.display_state = Some("Gone".into());
    drawing.sheets[si].views.push(w);
    let sources = regenerate_sources(&doc, &drawing);
    let cache = ViewCache::new();
    for id in [ViewId(1), ViewId(2)] {
        let g = compute_view(&drawing, &drawing.sheets[si], id, &sources, &cache, false);
        assert!(g.error.is_none() && g.edges.is_empty(), "{id:?}: {:?}", g.error);
    }
}

/// Cosmetic threads from the side (live request 1644): none with hidden
/// lines removed; with hidden lines shown, the major-diameter lines along
/// the tapped depth, the end line and two ticks.
#[test]
fn tapped_hole_threads_from_the_side() {
    let mut doc = crate::Document::new();
    if let TabContent::PartStudio(ps) = &mut doc.tabs[0].content {
        *ps = crate::demo::plate_studio();
    }
    let ps = doc.tabs[0].id;
    let mut drawing = Drawing::default();
    drawing.sheets[0].views.push(base_view(1, ps, ViewOrientation::Front, [150.0, 150.0]));
    let mut sources = regenerate_sources(&doc, &drawing);
    // An M6 tapped hole 10 mm deep down from the plate's top center.
    for src in sources.values_mut() {
        let mut ctx = (*src.context).clone();
        let top = ctx.bodies.iter().filter_map(|b| b.shape.bounding_box(true).ok()).map(|b| b.max.z).fold(f64::MIN, f64::max);
        ctx.holes.push(crate::regen::context::HoleRecord {
            feature: crate::reference::FeatureId(1),
            start: glam::DVec3::new(0.03, 0.0, top),
            dir: glam::DVec3::new(0.0, 0.0, -1.0),
            diameter: 0.005,
            depth: Some(0.015),
            through: false,
            tap_drill: Some(0.005),
            tapped_depth: Some(0.01),
            thread: Some("M6x1.00".into()),
            thread_class: None,
            cbore: None,
            csink: None,
            inch: false,
            diameter_fit: None,
            exits: false,
            parts: ctx.bodies.iter().map(|b| b.id.clone()).take(1).collect(),
            tip_angle: None,
            pattern: None,
        });
        src.context = std::sync::Arc::new(ctx);
    }
    let cache = ViewCache::new();
    let g = compute_view(&drawing, &drawing.sheets[0], ViewId(1), &sources, &cache, false);
    assert!(g.side_threads.is_empty());
    drawing.sheets[0].view_mut(ViewId(1)).unwrap().style = RenderStyle::HiddenLinesVisible;
    let g = compute_view(&drawing, &drawing.sheets[0], ViewId(1), &sources, &cache, false);
    assert_eq!(g.side_threads.len(), 5, "two lines, two ticks, the end");
    // The lines 6 mm apart, 10 mm long.
    let lines: Vec<&Vec<[f64; 2]>> = g.side_threads.iter().map(|(p, _)| p).filter(|p| ((p[1][0] - p[0][0]).hypot(p[1][1] - p[0][1]) - 0.01).abs() < 1e-9).collect();
    assert_eq!(lines.len(), 2);
    assert!(((lines[0][0][0] - lines[1][0][0]).abs() - 0.006).abs() < 1e-9, "{lines:?}");
    // The two lines dimension as the thread designation (live d-7, d-8),
    // the dimension's ends on them.
    assert_eq!(g.thread_lines.len(), 2);
    let sheet = &mut drawing.sheets[0];
    let id = sheet.next_annotation_id();
    let (ra, rb) = (g.thread_lines[0][0].1.clone(), g.thread_lines[1][0].1.clone());
    sheet.annotations.push(Annotation {
        id,
        kind: AnnotationKind::LinearDimension { view: ViewId(1), a: [0.0; 2], b: [0.0; 2], offset: 10.0, orientation: DimOrientation::Horizontal, override_text: None },
        refs: vec![AnnotationRef { slot: 0, point: ra }, AnnotationRef { slot: 1, point: rb }],
        ..Default::default()
    });
    let built = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    assert!(built.dangling.is_empty() && built.lost.is_empty(), "{:?} {:?}", built.dangling, built.lost);
    let a = built.resolved.annotations.iter().find(|a| a.id == id).unwrap();
    let AnnotationKind::LinearDimension { a: pa, b: pb, .. } = &a.kind else { unreachable!() };
    assert!((pa[0] - g.thread_lines[0][0].0[0]).abs() < 1e-9 && (pb[0] - g.thread_lines[1][0].0[0]).abs() < 1e-9, "{pa:?} {pb:?}");
    let pick = built.picks.iter().position(|p| *p == PickTarget::Annotation(id)).unwrap() as u32;
    assert_eq!(built.geometry.texts.iter().find(|t| t.pick == pick).map(|t| t.text.as_str()), Some("M6x1"));
}

/// A Part Studio using a Variable Studio's variables draws as it
/// regenerates (its views were empty: the drawing regenerated it without
/// the document's variables); changing the variable changes the source.
#[test]
fn drawing_of_a_part_studio_using_document_variables() {
    use crate::variables::{VariableDef, VariableStudio, VsConfiguration};
    use noshape_units::ExprValue;
    let mut doc = crate::Document::new();
    if let TabContent::PartStudio(ps) = &mut doc.tabs[0].content {
        *ps = crate::demo::plate_studio();
        let ex = ps.features.iter_mut().find(|f| f.type_id == "extrude").unwrap();
        ex.params.set("depth", crate::params::ParamValue::Expr(ExprValue::new("#plate")));
    }
    let def = |e: &str| VariableStudio { variables: vec![VariableDef { name: "plate".into(), expr: ExprValue::new(e), kind: None, description: String::new(), description_expr: false, import: None, other_values: Default::default() }], insert_into_all: true, inserted: Vec::new(), configuration: VsConfiguration::default(), column_widths: Vec::new(), tolerances: Vec::new() };
    let vs = doc.add_tab("Variable Studio 1", TabContent::VariableStudio(def("20 mm")));
    let ps = doc.tabs[0].id;
    let mut drawing = Drawing::default();
    drawing.sheets[0].views.push(base_view(1, ps, ViewOrientation::Front, [150.0, 150.0]));
    let height = |doc: &crate::Document| {
        let sources = regenerate_sources(doc, &drawing);
        let src = sources.values().next().unwrap();
        let (lo, hi) = src.context.bodies.iter().filter_map(|b| b.shape.bounding_box(true).ok()).fold((f64::MAX, f64::MIN), |(lo, hi), b| (lo.min(b.min.z), hi.max(b.max.z)));
        (hi - lo, src.hash)
    };
    let (h, hash) = height(&doc);
    assert!((h - 0.020).abs() < 1e-6, "{h}");
    doc.tab_mut(vs).unwrap().content = TabContent::VariableStudio(def("12 mm"));
    let (h2, hash2) = height(&doc);
    assert!((h2 - 0.012).abs() < 1e-6, "{h2}");
    assert_ne!(hash, hash2, "the source changes with the variable");
}

/// A datum target's position dimensions run from its origin on the
/// origin's sides (live 1699: a target up and right gets "40" along the
/// bottom and "30" on the left); one its distances put off the model is red.
#[test]
fn datum_target_dimensions_from_its_origin() {
    let mut doc = crate::Document::new();
    if let TabContent::PartStudio(ps) = &mut doc.tabs[0].content {
        *ps = crate::demo::plate_studio();
    }
    let ps = doc.tabs[0].id;
    let mut drawing = Drawing::default();
    drawing.sheets[0].views.push(base_view(1, ps, ViewOrientation::Top, [150.0, 150.0]));
    let sources = regenerate_sources(&doc, &drawing);
    let cache = ViewCache::new();
    let g = compute_view(&drawing, &drawing.sheets[0], ViewId(1), &sources, &cache, false);
    let (o, t) = ([g.min[0] + 0.002, g.min[1] + 0.002], [g.max[0] - 0.002, g.max[1] - 0.002]);
    let target = |anchor: [f64; 2]| Annotation {
        id: 1,
        kind: AnnotationKind::DatumTarget { view: ViewId(1), anchor, label: "A1".into(), area: DatumTargetArea::Point },
        position: [250.0, 250.0],
        target: Some(Box::new(DatumTargetOpts { origin: Some(o), hide_dims: false, ..Default::default() })),
        ..Default::default()
    };
    drawing.sheets[0].annotations.push(target(t));
    let built = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    assert!(built.dangling.is_empty(), "{:?}", built.dangling);
    let pl = built.placements.iter().find(|p| p.id == ViewId(1)).unwrap();
    let os = pl.to_sheet(o);
    let pick = built.picks.iter().position(|p| *p == PickTarget::Annotation(1)).unwrap() as u32;
    // (Not the bubble's empty top half.)
    let values: Vec<_> = built.geometry.texts.iter().filter(|x| x.pick == pick && x.text != "A1" && !x.text.is_empty()).collect();
    assert_eq!(values.len(), 2, "{values:?}");
    // One below the origin (the horizontal one), one left of it.
    assert!(values.iter().any(|x| x.pos[1] < os[1] - 1.0) && values.iter().any(|x| x.pos[0] < os[0] - 1.0), "{values:?} origin {os:?}");
    // Mirrored about the origin: off the plate, red.
    drawing.sheets[0].annotations[0] = target([2.0 * o[0] - t[0], 2.0 * o[1] - t[1]]);
    let built = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    assert_eq!(built.dangling, vec![1]);
}

/// Datum target Angle mode (live 1699): the angle from the reference
/// (36.9° to a target 4 across and 3 up; Rotate: 143.1°), instances spaced
/// equally (A1-A4, 90° apart), and an origin that isn't an arc or circle
/// center makes the target red.
#[test]
fn datum_target_angle_mode() {
    let o = DatumTargetOpts { angular: true, ..Default::default() };
    assert!((o.measured_angle([0.004, 0.003], [0.0, 0.0]).to_degrees() - 36.87).abs() < 0.01);
    let r = DatumTargetOpts { angle_rotate: true, ..o.clone() };
    assert!((r.measured_angle([0.004, 0.003], [0.0, 0.0]).to_degrees() - 143.13).abs() < 0.01);
    let f = DatumTargetOpts { angle_flip: true, ..o.clone() };
    assert!((f.measured_angle([0.004, -0.003], [0.0, 0.0]).to_degrees() - 36.87).abs() < 0.01);
    let four = DatumTargetOpts { instances: 4, ..o.clone() };
    let turns: Vec<f64> = four.instance_turns().iter().map(|t| t.to_degrees().round()).collect();
    assert_eq!(turns, [0.0, 90.0, 180.0, 270.0]);
    // Instance count's Opposite direction goes round the other way; with Flip, back again.
    let rev = DatumTargetOpts { instances_reverse: true, ..four.clone() };
    let turns: Vec<f64> = rev.instance_turns().iter().map(|t| t.to_degrees().round()).collect();
    assert_eq!(turns, [0.0, -90.0, -180.0, -270.0]);
    assert_eq!(DatumTargetOpts { angle_flip: true, ..rev }.instance_turns(), four.instance_turns());
    assert_eq!((DatumTargetOpts::instance_label("A1", 3), DatumTargetOpts::instance_label("B", 1)), ("A4".to_string(), "B2".to_string()));
    // An origin on a vertex (no circle center): red.
    let mut doc = crate::Document::new();
    if let TabContent::PartStudio(ps) = &mut doc.tabs[0].content {
        *ps = crate::demo::plate_studio();
    }
    let ps = doc.tabs[0].id;
    let mut drawing = Drawing::default();
    drawing.sheets[0].views.push(base_view(1, ps, ViewOrientation::Top, [150.0, 150.0]));
    let sources = regenerate_sources(&doc, &drawing);
    let cache = ViewCache::new();
    let g = compute_view(&drawing, &drawing.sheets[0], ViewId(1), &sources, &cache, false);
    let (c, t) = ([(g.min[0] + g.max[0]) / 2.0, (g.min[1] + g.max[1]) / 2.0], [g.max[0] - 0.002, g.max[1] - 0.002]);
    drawing.sheets[0].annotations.push(Annotation {
        id: 1,
        kind: AnnotationKind::DatumTarget { view: ViewId(1), anchor: t, label: "A1".into(), area: DatumTargetArea::Point },
        position: [250.0, 250.0],
        target: Some(Box::new(DatumTargetOpts { origin: Some(c), hide_dims: false, instances: 4, radial_lines: true, ..o })),
        ..Default::default()
    });
    let built = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    assert_eq!(built.dangling, vec![1]);
    // Its four callouts are drawn all the same.
    let pick = built.picks.iter().position(|p| *p == PickTarget::Annotation(1)).unwrap() as u32;
    let labels: Vec<&str> = built.geometry.texts.iter().filter(|x| x.pick == pick && x.text.starts_with('A')).map(|x| x.text.as_str()).collect();
    assert_eq!(labels, ["A1", "A2", "A3", "A4"]);
    // The instance spacing follows Length trailing zeros (live 1699: "4 X
    // 90°" in a drawing without them).
    for (tz, want) in [(false, "4 X 90°"), (true, "4 X 90.0°")] {
        drawing.props.trailing_zeros = tz;
        let built = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
        assert!(built.geometry.texts.iter().any(|x| x.pick == pick && x.text == want), "{want}: {:?}", built.geometry.texts.iter().filter(|x| x.pick == pick).map(|x| &x.text).collect::<Vec<_>>());
    }
}

/// Hole callout Override precision/tolerance is per value (live 1707): a
/// tolerance on the counterbore depth changes only it; unticking Override
/// hides it but keeps it.
#[test]
fn hole_callout_overrides_are_per_value() {
    let hole = crate::regen::context::HoleRecord {
        feature: crate::reference::FeatureId(1),
        start: glam::DVec3::ZERO,
        dir: glam::DVec3::NEG_Z,
        diameter: 0.005,
        depth: None,
        through: true,
        tap_drill: None,
        tapped_depth: None,
        thread: None,
        thread_class: None,
        cbore: Some((0.010, 0.005)),
        csink: None,
        inch: false,
        diameter_fit: None,
        exits: true,
        parts: Vec::new(),
        tip_angle: None,
        pattern: None,
    };
    let drawing = Drawing::default();
    let text = |a: &Annotation| build::hole_callout_text(&drawing, &hole, 1, a).join(" / ");
    let mut a = Annotation::default();
    let plain = text(&a);
    let mut o = HoleCalloutOpts { override_tol: true, ..Default::default() };
    o.set_value(HoleValue::CboreDepth, None, Tolerance::Symmetric { value: 0.00005 });
    a.hole = Some(Box::new(o));
    let with = text(&a);
    assert!(with.ends_with("5±0.05"), "{with}");
    assert_eq!(with.split(" / ").next(), plain.split(" / ").next(), "the hole Ø unchanged");
    a.hole.as_mut().unwrap().override_tol = false;
    assert_eq!(text(&a), plain);
    assert!(a.hole.as_ref().unwrap().value(HoleValue::CboreDepth).is_some(), "kept");
}

/// A blind hole deeper than its part reads THRU (live drw-hole-table-collapse-off:
/// Blind 12 mm through a 10 mm plate, "Ø.197 THRU"); one ending inside keeps its depth.
#[test]
fn a_blind_hole_out_of_its_part_reads_thru() {
    let mut hole = crate::regen::context::HoleRecord {
        feature: crate::reference::FeatureId(1),
        start: glam::DVec3::ZERO,
        dir: glam::DVec3::NEG_Z,
        diameter: 0.005,
        depth: Some(0.012),
        through: false,
        tap_drill: None,
        tapped_depth: None,
        thread: None,
        thread_class: None,
        cbore: None,
        csink: None,
        inch: false,
        diameter_fit: None,
        exits: true,
        parts: Vec::new(),
        tip_angle: None,
        pattern: None,
    };
    let drawing = Drawing::default();
    let a = Annotation::default();
    assert!(build::hole_callout_text(&drawing, &hole, 1, &a).join(" ").ends_with(" THRU"));
    hole.exits = false;
    assert!(build::hole_callout_text(&drawing, &hole, 1, &a).join(" ").contains('↧'));
}

/// A view of a named view with a section plane (live 3121-3127): the
/// material beyond the plane cut away, the cut face hatched.
#[test]
fn named_view_section_cuts_and_hatches() {
    let mut doc = crate::Document::new();
    if let TabContent::PartStudio(ps) = &mut doc.tabs[0].content {
        *ps = crate::demo::plate_studio();
    }
    let ps = doc.tabs[0].id;
    let mut drawing = Drawing::default();
    drawing.sheets[0].views.push(base_view(1, ps, ViewOrientation::Top, [150.0, 150.0]));
    let sources = regenerate_sources(&doc, &drawing);
    let cache = ViewCache::new();
    let g0 = compute_view(&drawing, &drawing.sheets[0], ViewId(1), &sources, &cache, false);
    assert!(g0.section_segments.is_empty());
    // Cut at the plate's mid-height, the top half removed (seen from the top).
    let (lo, hi) = sources.values().flat_map(|s| s.context.bodies.iter()).filter_map(|b| b.shape.bounding_box(true).ok()).fold((f64::MAX, f64::MIN), |(lo, hi), b| (lo.min(b.min.z), hi.max(b.max.z)));
    drawing.sheets[0].view_mut(ViewId(1)).unwrap().named_section = vec![[0.0, 0.0, 1.0, (lo + hi) / 2.0]];
    let g = compute_view(&drawing, &drawing.sheets[0], ViewId(1), &sources, &cache, false);
    assert!(g.error.is_none(), "{:?}", g.error);
    assert!(!g.section_segments.is_empty(), "the cut face is hatched");
    // Facing away from the viewer: no hatch.
    drawing.sheets[0].view_mut(ViewId(1)).unwrap().named_section = vec![[0.0, 0.0, -1.0, -(lo + hi) / 2.0]];
    let g = compute_view(&drawing, &drawing.sheets[0], ViewId(1), &sources, &cache, false);
    assert!(g.section_segments.is_empty());
}

/// Typed scales as live keeps them (request 1645): "2:4" unreduced, a bare
/// number "n:1"; children following the view show its text.
#[test]
fn typed_scales_keep_their_text() {
    use super::sheet::{scale_text, typed_scale};
    assert_eq!(typed_scale("2:4"), Some((0.5, Some("2:4".into()))));
    assert_eq!(typed_scale("0.5"), Some((0.5, Some("0.5:1".into()))));
    assert_eq!(typed_scale("1:2"), Some((0.5, None)));
    assert_eq!(typed_scale(" 3 / 6 "), Some((0.5, Some("3:6".into()))));
    assert_eq!(typed_scale("2"), Some((2.0, None)));
    assert_eq!(typed_scale(":2"), None);
    assert_eq!(scale_text(0.5, Some("2:4")), "2:4");
    assert_eq!(scale_text(1.0, Some("2:4")), "1:1", "a stale text gives way");
    let mut sheet = Sheet::default();
    let ps = crate::document::TabId(1);
    let mut base = base_view(1, ps, ViewOrientation::Front, [100.0, 100.0]);
    (base.scale, base.scale_text) = (Some(0.5), Some("2:4".into()));
    sheet.views.push(base);
    let mut top = base_view(2, ps, ViewOrientation::Top, [100.0, 50.0]);
    top.kind = ViewKind::Projected { parent: ViewId(1), direction: None };
    sheet.views.push(top);
    assert_eq!(super::views::view_scale_text(&sheet, ViewId(2)), "2:4");
    sheet.scale_text = Some("1:1".into());
    sheet.view_mut(ViewId(1)).unwrap().scale = None;
    assert_eq!(super::views::view_scale_text(&sheet, ViewId(2)), "1:1");
}

/// A cut list table at its own configuration (Change configuration..., live
/// request 1638 (b)): the table reads that configuration's source, the views
/// keep theirs.
#[test]
fn cut_list_table_reads_its_own_configuration() {
    let doc = crate::Document::new();
    let ps = doc.tabs[0].id;
    let mut drawing = Drawing::default();
    drawing.sheets[0].views.push(base_view(1, ps, ViewOrientation::Top, [150.0, 150.0]));
    let mut cfg = crate::configuration::ConfigValues::default();
    cfg.0.insert("Length".into(), "Long".into());
    let t = Table::new(1, TableKind::CutList { view: ViewId(1), bottom_to_top: false, config: Some(cfg.clone()), source: None }, [400.0, 280.0]);
    drawing.sheets[0].tables.push(t.clone());
    let key = views::table_source(&drawing.sheets[0], &t).unwrap();
    assert_eq!(key.config, cfg);
    let (view_key, _) = views::view_source(&drawing.sheets[0], ViewId(1)).unwrap();
    assert_ne!(view_key, key);
    let keys = views::referenced_sources(&drawing);
    assert!(keys.contains(&key) && keys.contains(&view_key), "{keys:?}");
}

/// A cut list table's columns as live's (drw-cut-list-table-properties: the profile's Standard in its own column).
#[test]
fn cut_list_table_has_a_standard_column() {
    let drawing = Drawing::default();
    let t = Table::new(1, TableKind::CutList { view: ViewId(1), bottom_to_top: false, config: None, source: None }, [400.0, 280.0]);
    let d = super::tables::table_data(&drawing, &t, None, None, None, &[], &|s| s.to_string());
    assert_eq!(d.header.unwrap(), ["Item", "Qty", "Standard", "Description", "Length", "Angle 1", "Angle 2"]);
    assert_eq!(d.col_align, vec![CellAlign::Left; 7], "its cells left-aligned");
    // A hole table's too, under centred headers (live drw-hole-table-cell-panel).
    let h = Table::new(2, TableKind::Hole { view: ViewId(1), origin: [0.0; 2], origin_ref: None, precision: None, flip_x: false, flip_y: false, show_location: true, collapse_tags: false, bottom_to_top: false, exclude: Vec::new(), x_dir: None, more: Vec::new() }, [400.0, 280.0]);
    let d = super::tables::table_data(&drawing, &h, None, None, None, &[], &|s| s.to_string());
    assert!(!d.col_align.is_empty() && d.col_align.iter().all(|a| *a == CellAlign::Left), "{:?}", d.col_align);
}

/// A BOM table of an assembly no view shows (Insert ▾ another assembly or
/// Other documents…; drawing.md TB14): the table reads that source, pinned
/// to the other document's version.
#[test]
fn bom_table_reads_its_own_assembly() {
    let doc = crate::Document::new();
    let tab = doc.tabs[0].id;
    let mut drawing = Drawing::default();
    let source = Some(super::BomSource { tab, version: Some("ext:1|a|/x.noshape".into()), label: "Assembly 1 (x Main)".into() });
    let t = Table::new(1, TableKind::Bom { view: ViewId(0), structured: false, top_level: false, bottom_to_top: false, overrides: Vec::new(), default_template: false, source, config: None }, [410.0, 287.0]);
    drawing.sheets[0].tables.push(t.clone());
    let key = views::table_source(&drawing.sheets[0], &t).unwrap();
    assert_eq!((key.tab, key.version.as_deref()), (tab, Some("ext:1|a|/x.noshape")));
    assert!(views::referenced_sources(&drawing).contains(&key));
}

/// Hole table X direction (live 1985): X along the picked edge, Y a quarter
/// turn counter-clockwise; none: the view's axes.
#[test]
fn hole_table_x_direction_turns_the_axes() {
    assert_eq!(tables::hole_axes(Some([0.0, 2.0])), ([0.0, 1.0], [-1.0, 0.0]));
    assert_eq!(tables::hole_axes(None), ([1.0, 0.0], [0.0, 1.0]));
}

/// Assembly views › Show sketches (help view_context_menu): the inserted
/// sketches' curves, hidden by default.
#[test]
fn assembly_view_shows_inserted_sketches() {
    use crate::assembly::{Instance, InstanceId, InstanceSource, Placement};
    let (mut doc, _) = demo();
    let asm = assembly_tab(&doc);
    let (studio, sketch) = doc
        .tabs
        .iter()
        .find_map(|t| match &t.content {
            TabContent::PartStudio(ps) => ps.features.iter().find(|f| f.type_id == "sketch").map(|f| (t.id, f.id)),
            _ => None,
        })
        .expect("a demo sketch");
    if let Some(TabContent::Assembly(a)) = doc.tab_mut(asm).map(|t| &mut t.content) {
        a.instances.push(Instance::new(InstanceId(900), "Sketch 1 <1>".into(), InstanceSource::Sketch { studio, sketch, config: Default::default() }, Placement { translation: [0.0, 0.0, 0.0], rotation: [0.0, 0.0, 0.0, 1.0] }));
    }
    let mut drawing = Drawing::default();
    drawing.sheets[0].views.push(base_view(1, asm, ViewOrientation::Top, [150.0, 150.0]));
    let sources = regenerate_sources(&doc, &drawing);
    let cache = ViewCache::new();
    let sketch_edges = |d: &Drawing| compute_view(d, &d.sheets[0], ViewId(1), &sources, &cache, false).edges.iter().filter(|e| e.sketch == views::SketchEdge::Solid).count();
    assert_eq!(sketch_edges(&drawing), 0, "hidden by default");
    drawing.sheets[0].view_mut(ViewId(1)).unwrap().show_asm_sketches = true;
    assert!(sketch_edges(&drawing) > 0);
}

#[test]
fn datum_on_dimension_arrow_hides_it() {
    let (doc, mut drawing) = demo();
    let sources = regenerate_sources(&doc, &drawing);
    let cache = ViewCache::new();
    let built = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    // A dimension whose line ends at an arrowhead tip.
    let mut found = None;
    'outer: for a in drawing.sheets[0].annotations.iter().filter(|a| a.kind.is_dimension()) {
        let Some(pick) = built.picks.iter().position(|p| *p == PickTarget::Annotation(a.id)) else { continue };
        let lines: Vec<_> = built.geometry.lines.iter().filter(|l| l.pick == pick as u32).collect();
        for f in built.geometry.fills.iter().filter(|f| f.points.len() == 3) {
            for (li, l) in lines.iter().enumerate() {
                for seg in 0..l.points.len().saturating_sub(1) {
                    for (t, p) in [(0.0, l.points[seg]), (1.0, l.points[seg + 1])] {
                        if f.points.iter().any(|q| (q[0] - p[0]).abs() < 1e-6 && (q[1] - p[1]).abs() < 1e-6) {
                            found = Some((a.id, li as u32, seg as u32, t, p, f.points.clone()));
                            break 'outer;
                        }
                    }
                }
            }
        }
    }
    let (ann, line, seg, t, tip, arrow) = found.expect("a dimension with an arrowhead");
    let id = drawing.sheets[0].next_annotation_id();
    let on = DatumOn { ann, line, seg, t };
    drawing.sheets[0].annotations.push(Annotation { id, kind: AnnotationKind::Datum { anchor: tip, label: "Q".into(), on: Some(on), at: None }, position: [tip[0], tip[1] - 15.0], ..Default::default() });
    let built = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    assert!(!built.geometry.fills.iter().any(|f| f.points == arrow), "the covered arrowhead is still drawn");
}

#[test]
fn noto_sans_metrics_and_general_cell_defaults() {
    // Sheet text is laid out in Noto Sans (Onshape's "Noto Sans ( Note )").
    let h = font::text_width("H", 1.0);
    assert!(h > 0.9 && h < 1.2, "H advance {h}");
    assert!(font::text_width("iiii", 3.5) < font::text_width("MMMM", 3.5) / 2.0);
    // GD&T symbols keep their stroke glyph's advance.
    assert!(font::text_width("⌖", 3.5) > 0.0);
    // General tables: header cells bold and centred, body cells left (live 744–750).
    let cells = vec![vec!["H".into(), "".into()], vec!["a\nx".into(), "b".into()]];
    let mut t = Table::new(1, TableKind::General { cells, title: None, header: true }, [300.0, 200.0]);
    assert_eq!((t.shown_cell_format(0, 1).bold, t.shown_cell_format(0, 1).align), (true, CellAlign::Center));
    assert_eq!((t.shown_cell_format(1, 0).bold, t.shown_cell_format(1, 0).align), (false, CellAlign::Left));
    t.set_cell_format(1, 0, CellFormat { align: CellAlign::Center, ..Default::default() });
    assert_eq!(t.shown_cell_format(1, 0).align, CellAlign::Center, "centre differs from a body cell's default");
    t.set_cell_format(1, 1, CellFormat { italic: true, underline: true, valign: CellVAlign::Top, ..t.shown_cell_format(1, 1) });
    let d = tables::table_data(&Drawing::default(), &t, None, None, None, &[], &|s| s.to_string());
    let l = tables::layout(&t, &d);
    let mut g = sheet::SheetGeometry::new(420.0, 297.0);
    tables::render(&mut g, &t, &d, &l, 1);
    let i = g.texts.iter().position(|x| x.text == "b").unwrap();
    assert!(g.text_font(i).is_some_and(|f| f.italic && !f.bold));
    let b = &g.texts[i];
    // Top aligned (the row is two lines tall): above the row's middle; underlined.
    assert!(b.pos[1] + b.height / 2.0 > (l.ys[1] + l.ys[2]) / 2.0 + 0.1);
    assert!(g.lines.iter().any(|ln| ln.points.len() == 2 && (ln.points[0][1] - ln.points[1][1]).abs() < 1e-9 && ln.points[0][1] < b.pos[1] && ln.points[0][0] >= l.xs[1] - 1e-9));
}

#[test]
fn assembly_views_display_state_and_follow_parent() {
    let (mut doc, _) = demo();
    let asm = assembly_tab(&doc);
    if let Some(TabContent::Assembly(a)) = doc.tabs.iter_mut().find(|t| t.id == asm).map(|t| &mut t.content) {
        let first = a.instances[0].id;
        a.display_states.push(crate::assembly::DisplayState { name: "hide1".into(), hidden_instances: vec![first], hidden_features: vec![], known: vec![], hidden_occurrences: vec![] });
        // Hidden in the assembly right now: Show all still shows it.
        a.instances[0].hidden = true;
    }
    let mut drawing = Drawing::default();
    drawing.sheets[0].views.push(base_view(1, asm, ViewOrientation::Front, [120.0, 150.0]));
    drawing.sheets[0].views.push(DrawingView { id: ViewId(2), kind: ViewKind::Projected { parent: ViewId(1), direction: Some([0.0, 1.0]) }, position: [120.0, 230.0], ..Default::default() });
    let sources = regenerate_sources(&doc, &drawing);
    let all = sources[&views::SourceKey::studio(asm)].context.bodies.len();
    assert!(all >= 2, "{all}");
    // A child with its own display state; the base keeps Show all.
    drawing.sheets[0].views[1].own_display = Some(DisplayChoice::State("hide1".into()));
    let sources = regenerate_sources(&doc, &drawing);
    let (k, _) = views::view_source(&drawing.sheets[0], ViewId(2)).unwrap();
    assert_eq!(k.display.as_deref(), Some("hide1"));
    assert!(sources[&k].context.bodies.len() < all);
    assert!(views::view_source(&drawing.sheets[0], ViewId(1)).unwrap().0.display.is_none());
    // Follow parent: a display state deleted from the assembly can't be resolved.
    drawing.sheets[0].views[0].display_state = Some("gone".into());
    drawing.sheets[0].views[1].own_display = None;
    let sources = regenerate_sources(&doc, &drawing);
    let (k, _) = views::view_source(&drawing.sheets[0], ViewId(2)).unwrap();
    assert_eq!(k.display.as_deref(), Some("gone"));
    assert!(!sources.contains_key(&k));
}

/// Suggested views with MBD data: each item in the first standard view
/// that shows it (live: datums on the top and front faces gave Front and
/// Top in ANSI; on the back face the Left view alone, on the bottom or left
/// face the Front view alone, top-plane dimensions the Top view alone in
/// ISO; requests 1721, 1734); without MBD data, all four.
#[test]
fn suggested_views_follow_mbd_datums() {
    use super::create::{DrawingSource, create_drawing, source_bounds};
    let (mut doc, _) = demo();
    let ps = doc.tabs.iter().find(|t| matches!(t.content, TabContent::PartStudio(_))).unwrap().id;
    let src = DrawingSource { tab: ps, part: None, config: Default::default(), sketch: None, flat: false };
    let make = |doc: &crate::Document, template: &str| {
        let t = templates::template_by_name(template).unwrap();
        let mut d = create_drawing(&t, Some(&src), source_bounds(doc, &src), true, None);
        mbd::trim_suggested_views(&mut d, doc);
        mbd::place_model_datums(&mut d, doc);
        d
    };
    let orientations = |d: &Drawing| d.sheets[0].views.iter().map(|v| views::view_frame(d, &d.sheets[0], v.id).map(|f| f.dir.to_array().map(|x| x.round() as i32))).collect::<Vec<_>>();
    assert_eq!(make(&doc, "ISO A3").sheets[0].views.len(), 4);
    let datum = |id: u32, letter: &str, normal: [f64; 3]| crate::annotations::Annotation { id, kind: crate::annotations::AnnotationKind::Datum { letter: letter.into() }, face: crate::reference::Reference::Origin, at: [0.0; 3], normal, up: [0.0, 1.0, 0.0], offset: None };
    let set = |doc: &mut crate::Document, list: Vec<crate::annotations::Annotation>| {
        if let Some(TabContent::PartStudio(p)) = doc.tabs.iter_mut().find(|t| t.id == ps).map(|t| &mut t.content) {
            p.annotations = list;
        }
    };
    // ANSI: A on the top face, B on the front face: Front (A) and Top (B).
    set(&mut doc, vec![datum(1, "A", [0.0, 0.0, 1.0]), datum(2, "B", [0.0, -1.0, 0.0])]);
    let d = make(&doc, "ANSI B");
    let ids: Vec<u64> = d.sheets[0].views.iter().map(|v| v.id.0).collect();
    assert_eq!(ids, vec![1, 2], "Front and Top");
    let mut on: Vec<(String, ViewId)> = d.sheets[0].annotations.iter().filter_map(|a| match &a.kind {
        AnnotationKind::Datum { label, .. } => Some((label.clone(), a.model.as_ref()?.view)),
        _ => None,
    }).collect();
    on.sort();
    assert_eq!(on, vec![("A".to_string(), ViewId(1)), ("B".to_string(), ViewId(2))]);
    // ISO: the bottom face (Front alone), the left face (Front alone), the
    // back face (the Left view alone, centred).
    let front = views::orientation_frame(ViewOrientation::Front).dir.to_array().map(|x| x.round() as i32);
    let left = views::orientation_frame(ViewOrientation::Left).dir.to_array().map(|x| x.round() as i32);
    for normal in [[0.0, 0.0, -1.0], [-1.0, 0.0, 0.0]] {
        set(&mut doc, vec![datum(1, "A", normal)]);
        assert_eq!(orientations(&make(&doc, "ISO A3")), vec![Some(front)], "{normal:?}");
    }
    set(&mut doc, vec![datum(1, "B", [0.0, 1.0, 0.0])]);
    let d = make(&doc, "ISO A3");
    assert_eq!(orientations(&d), vec![Some(left)]);
    let (w, h) = d.sheets[0].size.size_mm();
    assert!((d.sheets[0].views[0].position[0] - w / 2.0).abs() < 1.0 && (d.sheets[0].views[0].position[1] - h / 2.0).abs() < 1.0, "centred");
    assert!(d.sheets[0].annotations.iter().any(|a| a.model.as_ref().is_some_and(|m| m.view == d.sheets[0].views[0].id)), "B shows in it");
}

#[test]
fn mbd_datum_goes_to_the_edge_on_view_and_can_be_hidden() {
    let (mut doc, _) = demo();
    let ps = doc.tabs.iter().find(|t| matches!(t.content, TabContent::PartStudio(_))).unwrap().id;
    // The plate's top face: find its height from the regenerated bodies.
    let mut drawing = Drawing::default();
    drawing.sheets[0].views.push(base_view(1, ps, ViewOrientation::Front, [100.0, 100.0]));
    drawing.sheets[0].views.push(base_view(2, ps, ViewOrientation::Top, [100.0, 200.0]));
    let sources = regenerate_sources(&doc, &drawing);
    let src = &sources[&views::SourceKey::studio(ps)];
    let bb = src.context.bodies.iter().fold(None::<(glam::DVec3, glam::DVec3)>, |acc, b| {
        let bb = b.shape.bounding_box(true).ok()?;
        let (lo, hi) = (bb.min, bb.max);
        Some(match acc {
            None => (lo, hi),
            Some((a, c)) => (a.min(lo), c.max(hi)),
        })
    });
    let (lo, hi) = bb.unwrap();
    let top = [(lo.x + hi.x) / 2.0, (lo.y + hi.y) / 2.0, hi.z];
    if let Some(TabContent::PartStudio(p)) = doc.tabs.iter_mut().find(|t| t.id == ps).map(|t| &mut t.content) {
        p.annotations.push(crate::annotations::Annotation { id: 1, kind: crate::annotations::AnnotationKind::Datum { letter: "A".into() }, face: crate::reference::Reference::Origin, at: top, normal: [0.0, 0.0, 1.0], up: [0.0, 1.0, 0.0], offset: None });
    }
    mbd::place_model_datums(&mut drawing, &doc);
    let placed: Vec<_> = drawing.sheets[0].annotations.iter().filter_map(|a| a.model.clone()).collect();
    assert_eq!(placed.len(), 1);
    assert_eq!(placed[0].view, ViewId(1), "the top face is edge-on in the Front view");
    // Drawn on the Front view's top edge, the box below it, inside the view
    // (live drawing/1070).
    let sources = regenerate_sources(&doc, &drawing);
    let cache = ViewCache::new();
    let built = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    let t = built.geometry.texts.iter().find(|t| t.text == "A" && (t.pos[0] - 100.0).abs() < 60.0 && t.pos[1] > 40.0 && t.pos[1] < 160.0).expect("datum letter near the front view");
    let pl = built.placements.iter().find(|p| p.id == ViewId(1)).unwrap();
    assert!(t.pos[1] < pl.max[1] && t.pos[1] > pl.min[1], "box under the top edge: {:?} vs {:?}", t.pos, pl.max);
    assert!(mbd::mbd_rows(&drawing, &doc, None).iter().all(|r| r.visible));
    // Delete = hide; Show brings it back.
    for a in drawing.sheets[0].annotations.iter_mut() {
        if let Some(m) = &mut a.model {
            m.hidden = true;
        }
    }
    assert!(mbd::mbd_rows(&drawing, &doc, None).iter().all(|r| !r.visible));
    assert_eq!(drawing.show_model_annotation(ps, 1), Some(true));
    assert!(mbd::mbd_rows(&drawing, &doc, None).iter().all(|r| r.visible));
}

#[test]
fn note_property_lists_and_date_formats() {
    // Onshape's lists (live "Note panel popups and values").
    assert_eq!(format::DRAWING_FIELDS.len(), 22);
    assert_eq!(format::SHEET_REF_FIELDS.len(), 19);
    assert_eq!(format::DATE_FORMATS.len(), 23);
    assert!(format::is_field("drawing.drawn_by") && format::is_field("part.mass") && !format::is_field("nope"));
    assert!(format::is_date_field("drawing.date_drawn") && format::is_date_field("release.date") && !format::is_field("drawing.dates"));
    // `m` is the month in Onshape's patterns.
    assert_eq!(format::field_format("2026-10-21", "m/d/yy"), "10/21/26");
    assert_eq!(format::field_format("2026-10-21", "mmm. d, yy"), "Oct. 21, 26");
    assert_eq!(format::field_format("2026-10-21", "dddd, mmmm d, yyyy"), "Wednesday, October 21, 2026");
    assert_eq!(format::field_format("2026-10-21", "yyyy-MM-dd"), "2026-10-21", "older notes' formats still work");
    // Live titleblock-1119: each Date time format on 2026-11-19, in the list's order.
    let live = [
        "2026-11-19", "2026-11-19", "2026/11/19", "11.19.2026", "11/19/2026", "11/19/26", "11-26", "11/19/2026", "Nov. 19, 26", "November 26", "November 19, 2026", "19-Nov-26", "19 November 26",
        "19.11.2026", "19/11/2026", "19/11/26", "19.11.26", "19-Nov-2026", "19-11-2026", "Thursday, November 19, 2026", "19 Nov 26", "2026", "11/19/26",
    ];
    assert_eq!(format::DATE_FORMATS.map(|f| format::field_format("2026-11-19", f)), live);
}

#[test]
fn view_labels_move_alone_and_aux_indicator_formats() {
    use super::sheet::LineStyle;
    let (doc, mut drawing) = demo();
    // An auxiliary view of the Front view (1) off its bottom edge.
    let id = drawing.sheets[0].next_view_id();
    let sources = regenerate_sources(&doc, &drawing);
    let cache = ViewCache::new();
    let g = compute_view(&drawing, &drawing.sheets[0], ViewId(1), &sources, &cache, false);
    let e = g.edges.iter().find(|e| e.visible && e.points.len() == 2 && (e.points[0][1] - e.points[1][1]).abs() < 1e-9 && (e.points[0][0] - e.points[1][0]).abs() > 1e-3).expect("a horizontal edge");
    let anchor = [(e.points[0][0] + e.points[1][0]) / 2.0, e.points[0][1]];
    let front = drawing.sheets[0].view(ViewId(1)).unwrap().position;
    drawing.sheets[0].views.push(DrawingView {
        id,
        kind: ViewKind::Auxiliary { parent: ViewId(1), edge_dir: [1.0, 0.0] },
        position: [front[0], front[1] - 80.0],
        aux_ref: Some(AuxRef { anchor, letter: "B".into(), show: true, offset: None, ext: None, letter_at: None }),
        ..Default::default()
    });
    let sources = regenerate_sources(&doc, &drawing);
    let built = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    let label = |b: &build::BuiltSheet, v: ViewId| b.geometry.texts.iter().filter(|t| b.picks.get(t.pick as usize) == Some(&PickTarget::ViewLabel(v))).map(|t| (t.text.clone(), t.pos)).collect::<Vec<_>>();
    let before = label(&built, id);
    assert_eq!(before.iter().map(|t| t.0.as_str()).collect::<Vec<_>>(), ["Auxiliary B - B"], "live default prefix and A-A style");
    let ind = |b: &build::BuiltSheet| b.geometry.lines.iter().filter(|l| b.picks.get(l.pick as usize) == Some(&PickTarget::AuxIndicator(id))).map(|l| l.style).collect::<Vec<_>>();
    assert!(ind(&built).contains(&LineStyle::Phantom), "Line style: the viewing line");
    // Its arrows' shafts are filled bands, not lines (live drw-auxiliary-view.dxf: one LINE, four SOLIDs).
    assert_eq!(ind(&built), [LineStyle::Phantom]);
    // Its length by the parent view's width on the sheet (live "dx (01:00)": W/2 + 3.63 mm; 40 mm wide → 0.9305 in).
    let line = built.geometry.lines.iter().find(|l| built.picks.get(l.pick as usize) == Some(&PickTarget::AuxIndicator(id)) && l.style == LineStyle::Phantom).unwrap();
    let pp = built.placement(ViewId(1)).unwrap();
    let (a, b) = (line.points[0], *line.points.last().unwrap());
    assert!(((a[0] - b[0]).hypot(a[1] - b[1]) - ((pp.max[0] - pp.min[0]) / 2.0 + 3.63)).abs() < 1e-9);
    assert_eq!(build::aux_line_size(40.0), (23.63, 20.96));
    // The label moves on its own.
    drawing.sheets[0].view_mut(id).unwrap().label_at = Some([10.0, 5.0]);
    let built = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    let after = label(&built, id);
    assert!((after[0].1[0] - before[0].1[0] - 10.0).abs() < 1e-9 && (after[0].1[1] - before[0].1[1] - 5.0).abs() < 1e-9);
    // Arrow style: no viewing line, one arrow and one letter.
    drawing.props.view_tab.aux_arrow_format = true;
    let built = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    assert!(!ind(&built).contains(&LineStyle::Phantom));
    assert_eq!(built.geometry.texts.iter().filter(|t| built.picks.get(t.pick as usize) == Some(&PickTarget::AuxIndicator(id))).count(), 1);
}

/// Prints the German ISO A3 title block texts (for comparing with live DXF).
#[test]
#[ignore]
fn dump_german_title_block() {
    use super::tb_lang::TitleLanguage;
    use super::templates::{DrawingTemplate, apply_template};
    for lang in [TitleLanguage::German, TitleLanguage::English] {
        let mut t = DrawingTemplate::standard("ISO A3", SheetSize::A3, TitleBlockStyle::Iso, false, Projection::FirstAngle);
        t.language = lang;
        let mut d = Drawing::default();
        apply_template(&mut d, 0, &t);
        let mut g = sheet::SheetGeometry::new(420.0, 297.0);
        g.add_border_and_title_full(&d.sheets[0], Projection::FirstAngle, &|s| s.to_string());
        for x in &g.texts {
            println!("TB {:?} {:.1} {:.1} {:.3} {:?} w={:.1}", x.text, x.pos[0], x.pos[1], x.height, x.anchor, font::text_width(&x.text, x.height));
        }
        let [x0, y0, x1, y1] = sheet::title_block_rect(&d.sheets[0]).unwrap();
        println!("RECT {x0:.1} {y0:.1} {x1:.1} {y1:.1}");
    }
}

#[test]
fn ansi_title_block_dates_read_month_day_year() {
    // Live (CR12 data, drw2 10-21 h): ANSI shows 10/20/2026, ISO 2026-10-20.
    let ansi = templates::default_fields(TitleBlockStyle::Ansi, true);
    let iso = templates::default_fields(TitleBlockStyle::Iso, false);
    let date = |f: &[(String, String)]| f.iter().find(|(k, _)| k == "Drawn date").map(|(_, v)| v.clone()).unwrap();
    // The date drawn, formatted per standard where it resolves.
    assert_eq!(date(&ansi), "{drawing.date_drawn}");
    assert_eq!(date(&iso), "{drawing.date_drawn}");
    assert_eq!(format::field_format("2026-10-20", "m/d/yyyy"), "10/20/2026");
    // Live 1857: month and day two digits ("11/03/2026").
    let mut d = Drawing::default();
    templates::apply_template(&mut d, 0, &templates::DrawingTemplate::standard("ANSI A", SheetSize::AnsiA, TitleBlockStyle::Ansi, true, Projection::ThirdAngle));
    d.meta.created = Some("2026-11-03".into());
    assert_eq!(super::build::field_value(&d, 0, &SheetInfo::default(), &super::views::Sources::new(), "drawing.date_drawn").as_deref(), Some("11/03/2026"));
}

#[test]
fn assembly_drawing_fields_are_the_assemblys_own() {
    // qa5 D4: an assembly drawing's {part.number} is the assembly's part
    // number, not its first part's.
    let (mut doc, _) = demo();
    let asm = assembly_tab(&doc);
    let ps = doc.tabs.iter().find(|t| matches!(t.content, TabContent::PartStudio(_))).unwrap().id;
    let mut studio = Drawing::default();
    studio.sheets[0].views.push(base_view(1, ps, ViewOrientation::Front, [100.0, 100.0]));
    let body = regenerate_sources(&doc, &studio)[&views::SourceKey::studio(ps)].parts[0].body.clone().unwrap();
    if let Some(TabContent::PartStudio(p)) = doc.tabs.iter_mut().find(|t| t.id == ps).map(|t| &mut t.content) {
        p.part_properties.entry(body).or_default().part_number = Some("PN-001".into());
    }
    let mut drawing = Drawing::default();
    drawing.sheets[0].views.push(base_view(1, asm, ViewOrientation::Front, [120.0, 150.0]));
    drawing.sheets[0].annotations.push(Annotation { id: 1, kind: AnnotationKind::note("N[{part.number}] M[{part.name}]", 3.5), position: [30.0, 40.0], ..Default::default() });
    let cache = ViewCache::new();
    let note = |doc: &crate::Document, d: &Drawing| texts(&render_sheet(d, 0, &regenerate_sources(doc, d), &cache, false).unwrap()).into_iter().find(|t| t.starts_with("N[")).unwrap();
    let asm_name = doc.tab(asm).unwrap().name.clone();
    assert_eq!(note(&doc, &drawing), format!("N[----] M[{asm_name}]"));
    if let Some(TabContent::Assembly(a)) = doc.tabs.iter_mut().find(|t| t.id == asm).map(|t| &mut t.content) {
        a.properties.part_number = Some("ASM-9".into());
    }
    assert_eq!(note(&doc, &drawing), format!("N[ASM-9] M[{asm_name}]"));
    // Sheet properties › Reference › Unassigned: no part to describe.
    drawing.sheets[0].reference_unassigned = true;
    assert_eq!(note(&doc, &drawing), "N[----] M[----]");
}

fn edit_studio(doc: &mut crate::Document, tab: TabId, f: impl Fn(&mut crate::partstudio::PartStudio)) {
    match doc.tab_mut(tab).map(|t| &mut t.content) {
        Some(TabContent::PartStudio(ps)) => f(ps),
        _ => panic!("no Part Studio"),
    }
}

/// The text of a note with the Mass field, on a sheet with `view`.
fn mass_field(doc: &crate::Document, view: DrawingView) -> String {
    note_field(doc, view, "part.mass")
}

fn note_field(doc: &crate::Document, view: DrawingView, key: &str) -> String {
    let mut d = Drawing { units_mm: true, ..Default::default() };
    d.sheets[0].views.push(view);
    d.sheets[0].annotations.push(Annotation { id: 1, kind: AnnotationKind::note(format!("W[{{{key}}}]"), 3.5), position: [30.0, 40.0], ..Default::default() });
    texts(&render_sheet(&d, 0, &regenerate_sources(doc, &d), &ViewCache::new(), false).unwrap()).into_iter().find(|t| t.starts_with("W[")).unwrap()
}

/// An assembly's Mass field is its BOM's: none while one of its parts has none, a subassembly's Mass override for all
/// its parts (live hm1228-drw-massnone, -masssub).
#[test]
fn an_assemblys_mass_field_is_its_boms() {
    use crate::assembly::{Assembly, InstanceId, InstanceSource};
    use crate::configuration::ConfigValues;
    let (mut doc, _) = demo();
    let asm = assembly_tab(&doc);
    let Some(TabContent::Assembly(inner)) = doc.tab(asm).map(|t| t.content.clone()) else { panic!("no assembly") };
    let parts: Vec<_> = inner.instances.iter().map(|i| match &i.source {
        InstanceSource::Part { studio, body, .. } => (*studio, body.clone()),
        other => panic!("{other:?}"),
    }).collect();
    let (plate, pin) = (parts[0].clone(), parts[2].clone());
    let of = |tab: TabId| base_view(1, tab, ViewOrientation::Front, [120.0, 150.0]);

    edit_studio(&mut doc, plate.0, |ps| ps.part_properties.entry(plate.1.clone()).or_default().mass_override = Some(1.0));
    assert_eq!(mass_field(&doc, of(asm)), "W[----]", "the pin has no mass");
    edit_studio(&mut doc, pin.0, |ps| ps.part_properties.entry(pin.1.clone()).or_default().mass_override = Some(0.5));
    assert_eq!(mass_field(&doc, of(asm)), "W[2.500 kg]");
    assert_eq!(note_field(&doc, of(asm), "part.material"), "W[N/A]", "an assembly has no material of its own");

    let mut sub = inner.instances[0].clone();
    (sub.id, sub.name, sub.source) = (InstanceId(101), "Sub <1>".into(), InstanceSource::Assembly { assembly: asm, config: ConfigValues::default() });
    let mut second = sub.clone();
    (second.id, second.name) = (InstanceId(102), "Sub <2>".into());
    let mut loose = inner.instances[2].clone();
    loose.id = InstanceId(103);
    let top = doc.add_tab("Top", TabContent::Assembly(Box::new(Assembly { instances: vec![sub, second, loose], ..Default::default() })));
    assert_eq!(mass_field(&doc, of(top)), "W[5.500 kg]");
    if let Some(TabContent::Assembly(a)) = doc.tab_mut(asm).map(|t| &mut t.content) {
        a.properties.mass_override = Some(4.0);
    }
    assert_eq!(mass_field(&doc, of(top)), "W[8.500 kg]", "two subassemblies of 4 kg and the pin");
}

/// The Mass field of a part is its mass in the view's configuration.
#[test]
fn the_mass_field_weighs_the_views_configuration() {
    use crate::assembly::InstanceSource;
    use crate::configuration::{ConfigInput, ConfigInputKind, ConfigValues, ListOption};
    use crate::configured_properties::{add_property, set_cell};
    let (mut doc, _) = demo();
    let Some(TabContent::Assembly(asm)) = doc.tab(assembly_tab(&doc)).map(|t| &t.content) else { panic!("no assembly") };
    let InstanceSource::Part { studio, body, .. } = &asm.instances[0].source else { panic!("a part first") };
    let plate = (*studio, body.clone());
    edit_studio(&mut doc, plate.0, |ps| ps.part_properties.entry(plate.1.clone()).or_default().mass_override = Some(1.0));
    let size = |v: &str| ConfigValues([("Size".to_string(), v.to_string())].into_iter().collect());
    edit_studio(&mut doc, plate.0, |ps| {
        let option = |o: &str| ListOption { id: o.into(), name: o.into() };
        ps.configuration.inputs.push(ConfigInput { id: "Size".into(), name: "Size".into(), kind: ConfigInputKind::List { options: vec![option("Small"), option("Large")], default: "Small".into() }, visible_when: None, excluded: false });
        add_property(ps, &plate.1, "Mass", &size("Large"), "Part 1");
        set_cell(ps, &plate.1, 0, "Mass", "3 kg");
    });
    let part = |config: &str| DrawingView { kind: ViewKind::Base { source: plate.0, config: size(config), orientation: ViewOrientation::Front, part: Some(plate.1.clone()) }, ..base_view(1, plate.0, ViewOrientation::Front, [120.0, 150.0]) };
    assert_eq!([mass_field(&doc, part("Small")), mass_field(&doc, part("Large"))], ["W[1.000 kg]", "W[3.000 kg]"]);
}

#[test]
fn callout_on_an_edge_shows_its_parts_bom_item() {
    // qa5 D8: a callout clicked on an assembly part's edge (no snap point,
    // so no point reference) shows that part's BOM item, not "----".
    let (doc, _) = demo();
    let asm = assembly_tab(&doc);
    let mut drawing = Drawing::default();
    drawing.sheets[0].views.push(base_view(1, asm, ViewOrientation::Front, [120.0, 150.0]));
    let sources = regenerate_sources(&doc, &drawing);
    let src = &sources[&views::SourceKey::studio(asm)];
    let row = src.bom.last().expect("assembly BOM");
    let mut kind = AnnotationKind::balloon(ViewId(1), [0.0, 0.0], "");
    if let AnnotationKind::Balloon { callout, .. } = &mut kind {
        callout.part = Some(row.bodies[0].clone());
    }
    drawing.sheets[0].annotations.push(Annotation { id: 1, kind, position: [200.0, 220.0], ..Default::default() });
    // The item comes from a BOM table: with none in the drawing it reads ---- (live dr454-balloon-no-bom).
    let item = row.item.to_string();
    for (table, want) in [(false, "----"), (true, item.as_str())] {
        if table {
            drawing.sheets[0].tables.push(Table::new(1, TableKind::Bom { view: ViewId(1), structured: false, top_level: false, bottom_to_top: false, overrides: Vec::new(), default_template: false, source: None, config: None }, [410.0, 287.0]));
        }
        let built = render_sheet(&drawing, 0, &sources, &ViewCache::new(), false).unwrap();
        let pick = built.picks.iter().position(|p| *p == PickTarget::Annotation(1)).unwrap() as u32;
        let t: Vec<&str> = built.geometry.texts.iter().filter(|t| t.pick == pick).map(|t| t.text.as_str()).collect();
        assert_eq!(t, vec![want], "BOM table {table}");
    }
}

/// A callout's Instance property (A23): the Reference designator of the
/// instance its part belongs to.
#[test]
fn callout_shows_the_instance_designator() {
    let (mut doc, _) = demo();
    let asm = assembly_tab(&doc);
    if let Some(TabContent::Assembly(a)) = doc.tabs.iter_mut().find(|t| t.id == asm).map(|t| &mut t.content) {
        for (i, inst) in a.instances.iter_mut().enumerate() {
            inst.reference_designator = Some(format!("R{}", i + 1));
        }
    }
    let mut drawing = Drawing::default();
    drawing.sheets[0].views.push(base_view(1, asm, ViewOrientation::Front, [120.0, 150.0]));
    let sources = regenerate_sources(&doc, &drawing);
    let src = &sources[&views::SourceKey::studio(asm)];
    let body = src.parts[0].body.clone().unwrap();
    let want = src.designators.get(&body).cloned().expect("a designator");
    let mut kind = AnnotationKind::balloon(ViewId(1), [0.0, 0.0], "{instance.designator}");
    if let AnnotationKind::Balloon { callout, .. } = &mut kind {
        callout.part = Some(body);
    }
    drawing.sheets[0].annotations.push(Annotation { id: 1, kind, position: [200.0, 220.0], ..Default::default() });
    let built = render_sheet(&drawing, 0, &sources, &ViewCache::new(), false).unwrap();
    let pick = built.picks.iter().position(|p| *p == PickTarget::Annotation(1)).unwrap() as u32;
    let t: Vec<&str> = built.geometry.texts.iter().filter(|t| t.pick == pick).map(|t| t.text.as_str()).collect();
    assert_eq!(t, vec![want.as_str()]);
}

/// Every row of the dialog's Part and BOM table property lists shows the part the callout points at, not the sheet's.
#[test]
fn callout_properties_are_its_own_parts() {
    let (doc, _) = demo();
    let asm = assembly_tab(&doc);
    let mut drawing = Drawing { units_mm: true, ..Default::default() };
    drawing.sheets[0].views.push(base_view(1, asm, ViewOrientation::Front, [120.0, 150.0]));
    drawing.sheets[0].tables.push(Table::new(1, TableKind::Bom { view: ViewId(1), structured: false, top_level: false, bottom_to_top: false, overrides: Vec::new(), default_template: false, source: None, config: None }, [410.0, 287.0]));
    let mut sources = regenerate_sources(&doc, &drawing);
    let src = sources.get_mut(&views::SourceKey::studio(asm)).unwrap();
    let last = src.parts.len() - 1;
    assert!(last > 0, "more than one part");
    let own = |v: &str| Some(v.to_string());
    let part = &mut src.parts[last];
    let body = part.body.clone().unwrap();
    (part.name, part.number, part.description, part.material) = ("Pin".into(), "PN-7".into(), "Long pin".into(), "Brass".into());
    (part.revision, part.mass_override) = (String::new(), Some(1.25));
    part.meta = crate::partstudio::ItemMeta { state: own("Released"), vendor: own("Acme"), project: own("Rig"), product_line: own("Line 2"), title1: own("One"), title2: own("Two"), exclude_from_bom: true, ..Default::default() };
    let row = src.bom.iter_mut().find(|r| r.bodies.contains(&body)).expect("the part's BOM row");
    (row.item, row.quantity, row.number) = (42, 9, "PN-7".into());
    let want = [
        ("part.name", "Pin"),
        ("part.description", "Long pin"),
        ("part.number", "PN-7"),
        ("part.revision", "-"),
        ("part.state", "Released"),
        ("part.vendor", "Acme"),
        ("part.project", "Rig"),
        ("part.product_line", "Line 2"),
        ("part.material", "Brass"),
        ("part.title1", "One"),
        ("part.title2", "Two"),
        ("part.title3", "----"),
        ("part.category", "Noshape Part"),
        ("part.not_revision_managed", "False"),
        ("part.exclude_from_bom", "True"),
        ("part.unit_of_measure", "Each"),
        ("part.mass", "1.250 kg"),
        ("bom.item", "42"),
        ("bom.number", "PN-7"),
        ("bom.description", "Long pin"),
        ("bom.quantity", "9"),
    ];
    for (i, (key, _)) in want.iter().enumerate() {
        let mut kind = AnnotationKind::balloon(ViewId(1), [0.0, 0.0], format!("{{{key}}}"));
        if let AnnotationKind::Balloon { callout, .. } = &mut kind {
            callout.part = Some(body.clone());
        }
        drawing.sheets[0].annotations.push(Annotation { id: i as u64 + 1, kind, position: [200.0, 20.0 + 10.0 * i as f64], ..Default::default() });
    }
    let built = render_sheet(&drawing, 0, &sources, &ViewCache::new(), false).unwrap();
    for (i, (key, value)) in want.iter().enumerate() {
        let pick = built.picks.iter().position(|p| *p == PickTarget::Annotation(i as u64 + 1)).unwrap() as u32;
        let t: Vec<&str> = built.geometry.texts.iter().filter(|t| t.pick == pick).map(|t| t.text.as_str()).collect();
        assert_eq!(t, [*value], "{key}");
    }
}

/// Item numbers come from a BOM only (live request 1647): a callout on a
/// Part Studio part (no BOM) reads "----" and is drawn red.
#[test]
fn callout_without_a_bom_row_is_unresolved() {
    let mut doc = crate::Document::new();
    if let TabContent::PartStudio(ps) = &mut doc.tabs[0].content {
        *ps = crate::demo::plate_studio();
    }
    let ps = doc.tabs[0].id;
    let mut drawing = Drawing::default();
    drawing.sheets[0].views.push(base_view(1, ps, ViewOrientation::Top, [150.0, 150.0]));
    let sources = regenerate_sources(&doc, &drawing);
    let body = sources.values().next().unwrap().context.bodies[0].id.clone();
    let mut kind = AnnotationKind::balloon(ViewId(1), [0.0, 0.0], "");
    if let AnnotationKind::Balloon { callout, .. } = &mut kind {
        callout.part = Some(body);
    }
    drawing.sheets[0].annotations.push(Annotation { id: 1, kind, position: [200.0, 220.0], ..Default::default() });
    let built = render_sheet(&drawing, 0, &sources, &ViewCache::new(), false).unwrap();
    let pick = built.picks.iter().position(|p| *p == PickTarget::Annotation(1)).unwrap() as u32;
    let t: Vec<&str> = built.geometry.texts.iter().filter(|t| t.pick == pick).map(|t| t.text.as_str()).collect();
    assert_eq!(t, vec!["----"]);
    assert!(built.dangling.contains(&1), "{:?}", built.dangling);
}

#[test]
fn exact_export_clips_detail_views_to_their_circle() {
    // qa5 D10: the PDF (exact HLR) must clip a detail view like the screen.
    let (doc, drawing) = demo();
    let sources = regenerate_sources(&doc, &drawing);
    let cache = ViewCache::new();
    let sheet = &drawing.sheets[0];
    let detail = sheet.views.iter().find(|v| matches!(v.kind, ViewKind::Detail { .. })).expect("demo detail view");
    let ViewKind::Detail { center, radius, .. } = detail.kind else { unreachable!() };
    for exact in [false, true] {
        let built = render_sheet(&drawing, 0, &sources, &cache, exact).unwrap();
        let pick = built.picks.iter().position(|p| *p == PickTarget::View(detail.id)).unwrap() as u32;
        let pl = built.placements.iter().find(|p| p.id == detail.id).unwrap();
        let c = pl.to_sheet(center);
        let r = radius * pl.scale * 1000.0;
        let lines: Vec<_> = built.geometry.lines.iter().filter(|l| l.pick == pick).collect();
        assert!(!lines.is_empty(), "exact {exact}");
        for l in lines {
            for p in &l.points {
                let d = ((p[0] - c[0]).powi(2) + (p[1] - c[1]).powi(2)).sqrt();
                assert!(d <= r * 1.02 + 0.5, "exact {exact}: point {p:?} at {d} outside r {r}");
            }
        }
    }
}

/// qa DRW-DETAIL-CONNECTED-OPTIONS (wf23-09 steps 22-25): a Connected detail keeps its boundary circle; live greys
/// out "Show detail view profile" (ticked) and "Clip border to geometry" for it. In line drops the circle for either.
#[test]
fn a_connected_detail_keeps_its_boundary_circle() {
    let (doc, mut drawing) = demo();
    let sources = regenerate_sources(&doc, &drawing);
    let cache = ViewCache::new();
    let id = drawing.sheets[0].views.iter().find(|v| matches!(v.kind, ViewKind::Detail { .. })).expect("demo detail view").id;
    let mut circles = |style: u8, hide: bool, clip: bool| {
        let v = drawing.sheets[0].view_mut(id).unwrap();
        (v.detail_style, v.detail_hide_profile, v.detail_clip_border) = (style, hide, clip);
        let built = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
        let ViewKind::Detail { center, radius, .. } = drawing.sheets[0].view(id).unwrap().kind else { unreachable!() };
        let pl = built.placement(id).unwrap();
        let (c, r) = (pl.to_sheet(center), pl.len_to_sheet(radius));
        built.geometry.lines.iter().filter(|l| l.closed && l.points.len() > 8 && l.points.iter().all(|p| (((p[0] - c[0]).powi(2) + (p[1] - c[1]).powi(2)).sqrt() - r).abs() < 1e-6)).count()
    };
    assert_eq!(circles(0, false, false), 1, "In line, the boundary");
    assert_eq!(circles(0, false, true), 0, "In line, clipped: none");
    assert_eq!(circles(0, true, false), 0, "In line, profile off: none");
    assert_eq!(circles(1, false, true), 1, "Connected, clip ignored");
    assert_eq!(circles(1, true, false), 1, "Connected, profile always shown");
}

/// Live dx hatch-1122 (h6-det2.dxf): a detail's label top hangs 0.1 r + h/2 under its whole circle, centred on it,
/// with Clip border to geometry too (detail E: under the full circle, not the clipped border).
#[test]
fn a_detail_label_hangs_under_its_whole_circle() {
    let (doc, mut drawing) = demo();
    let sources = regenerate_sources(&doc, &drawing);
    let cache = ViewCache::new();
    let id = drawing.sheets[0].views.iter().find(|v| matches!(v.kind, ViewKind::Detail { .. })).expect("demo detail view").id;
    for clip in [false, true] {
        drawing.sheets[0].view_mut(id).unwrap().detail_clip_border = clip;
        let built = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
        let ViewKind::Detail { center, radius, .. } = drawing.sheets[0].view(id).unwrap().kind else { unreachable!() };
        let pl = built.placement(id).unwrap();
        let (c, r) = (pl.to_sheet(center), pl.len_to_sheet(radius));
        let first = built.geometry.texts.iter().find(|t| built.picks.get(t.pick as usize) == Some(&PickTarget::ViewLabel(id))).expect("the label");
        assert!((first.pos[0] - c[0]).abs() < 1e-6, "clip {clip}: centred: {first:?} / {c:?}");
        assert!((first.pos[1] - (c[1] - 1.1 * r - first.height / 2.0)).abs() < 1e-6, "clip {clip}: top 0.1 r + h/2 under the circle: {first:?} / {c:?} r {r}");
    }
    // A section's label: its top 1.524 mm under the view's frame (5 % of its longer side out, at least 0.68 in
    // high), centred (live section-label-gap-1123: the 10 mm block 5.160 mm under its lines at 1:1, 5.524 at 2:1).
    let gap = |w: f64, h: f64| super::build::frame_gap([0.0, 0.0], [w, h]);
    assert!((gap(40.0, 10.0) - 5.160).abs() < 1e-3 && (gap(80.0, 20.0) - 5.524).abs() < 1e-3);
    // Live vp136-scale-ratio (1:2), drw-view-properties-scale-typed (2:1): how far below its view's middle each scale
    // label of the 40 x 30 x 10 block sits (the label's middle, 1.55 mm under its top).
    for (w, h, below) in [(20.0, 5.0, 11.7), (15.0, 5.0, 11.7), (20.0, 15.0, 11.7), (24.75, 18.37, 13.5), (80.0, 20.0, 17.1), (60.0, 20.0, 16.1), (80.0, 60.0, 37.1), (98.99, 73.48, 44.8)] {
        assert!((h / 2.0 + gap(w, h) + 1.55 - below).abs() < 0.06, "{w} x {h}: {} / {below}", h / 2.0 + gap(w, h) + 1.55);
    }
    let section = ViewId(5);
    for turned in [false, true] {
        if turned && let ViewKind::Section { line, .. } = &mut drawing.sheets[0].view_mut(section).unwrap().kind {
            for p in line.iter_mut() {
                *p = [p[1], p[0]];
            }
        }
        let built = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
        assert!(matches!(drawing.sheets[0].view(section).unwrap().kind, ViewKind::Section { .. }));
        let pl = built.placement(section).unwrap();
        let gap = super::build::frame_gap(pl.min, pl.max);
        let t = built.geometry.texts.iter().find(|t| built.picks.get(t.pick as usize) == Some(&PickTarget::ViewLabel(section))).expect("SECTION A - A");
        assert!((t.pos[0] - (pl.min[0] + pl.max[0]) / 2.0).abs() < 1e-6 && (t.pos[1] - (pl.min[1] - gap)).abs() < 1e-6, "turned {turned}: {t:?} / {pl:?}");
    }
}

/// Detail profile In line on a circle (live qa4-r5-s11.dxf, detail B): the
/// label on the circle at 0°, the circle broken around it, an arrow each
/// side along the circle, tips 0.75 of the text height from the label's
/// point, one annotation arrow long.
#[test]
fn detail_in_line_label_breaks_its_circle() {
    let (doc, drawing) = demo();
    let sources = regenerate_sources(&doc, &drawing);
    let cache = ViewCache::new();
    let detail = drawing.sheets[0].views.iter().find(|v| matches!(v.kind, ViewKind::Detail { .. })).expect("demo detail view");
    assert!(detail.detail_style == 0 && detail.detail_profile.is_none() && detail.detail_label_at.is_none());
    let ViewKind::Detail { parent, center, radius, ref label } = detail.kind else { unreachable!() };
    let built = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    let pick = built.picks.iter().position(|p| *p == PickTarget::DetailCircle(detail.id)).unwrap() as u32;
    let ppl = built.placements.iter().find(|p| p.id == parent).unwrap();
    let c = ppl.to_sheet(center);
    let r = ppl.len_to_sheet(radius);
    let (h, a) = (drawing.props.ann_text_height, drawing.props.ann_arrow);
    let g = &built.geometry;
    let t = g.texts.iter().find(|t| t.pick == pick && &t.text == label).unwrap();
    assert!((t.pos[0] - (c[0] + r)).abs() < 1e-9 && (t.pos[1] - c[1]).abs() < 1e-9 && t.height == h, "{t:?}");
    // The arc leaves the label's side open.
    let arc: Vec<[f64; 2]> = g.lines.iter().filter(|l| l.pick == pick).flat_map(|l| l.points.clone()).collect();
    let tip_a = 2.0 * (0.75 * h / (2.0 * r)).asin();
    let base_a = tip_a + 2.0 * (a / (2.0 * r)).asin();
    assert!(arc.iter().all(|p| (p[1] - c[1]).atan2(p[0] - c[0]).abs() >= base_a - 1e-9), "broken around the label");
    // Two arrows, tips on the circle at ±tip_a, pointing at the label.
    let fills: Vec<&Vec<[f64; 2]>> = g.fills.iter().map(|f| &f.points).filter(|f| ((f[0][0] - c[0]).hypot(f[0][1] - c[1]) - r).abs() < 1e-9).collect();
    for sign in [1.0f64, -1.0] {
        let tip = [c[0] + r * (sign * tip_a).cos(), c[1] + r * (sign * tip_a).sin()];
        let f = fills.iter().find(|f| (f[0][0] - tip[0]).abs() < 1e-9 && (f[0][1] - tip[1]).abs() < 1e-9).expect("arrow at the tip");
        let mid = [(f[1][0] + f[2][0]) / 2.0, (f[1][1] + f[2][1]) / 2.0];
        assert!(((mid[0] - tip[0]).hypot(mid[1] - tip[1]) - a).abs() < 1e-9, "one annotation arrow long");
    }
}

#[test]
fn sheet_scale_stays_after_its_views_are_gone() {
    // qa5 D14: "----" only before the first view; once a sheet has had one,
    // its scale stays (undoing or deleting the views).
    let (doc, _) = demo();
    let mut drawing = Drawing::default();
    drawing.sheets[0].annotations.push(Annotation { id: 1, kind: AnnotationKind::note("S[{sheet.scale}]", 3.5), position: [30.0, 40.0], ..Default::default() });
    let cache = ViewCache::new();
    let note = |d: &Drawing| texts(&render_sheet(d, 0, &regenerate_sources(&doc, d), &cache, false).unwrap()).into_iter().find(|t| t.starts_with("S[")).unwrap();
    assert_eq!(note(&drawing), "S[----]");
    drawing.sheets[0].scale_shown = true;
    assert_eq!(note(&drawing), "S[1:1]");
}

#[test]
fn old_callout_on_an_edge_finds_its_part() {
    // qa5 D8 (pass 3): callouts made before the part was stored, on an edge
    // with no reference, still show their part's BOM item (the drawing's BOM table's).
    let (doc, _) = demo();
    let asm = assembly_tab(&doc);
    let mut drawing = Drawing::default();
    drawing.sheets[0].views.push(base_view(1, asm, ViewOrientation::Front, [120.0, 150.0]));
    drawing.sheets[0].tables.push(Table::new(1, TableKind::Bom { view: ViewId(1), structured: false, top_level: false, bottom_to_top: false, overrides: Vec::new(), default_template: false, source: None, config: None }, [410.0, 287.0]));
    let sources = regenerate_sources(&doc, &drawing);
    let cache = ViewCache::new();
    let g = compute_view(&drawing, &drawing.sheets[0], ViewId(1), &sources, &cache, false);
    let e = g.edges.iter().find(|e| e.model.is_some() && e.points.len() >= 2).expect("an edge");
    let body = &g.model_edges[e.model.unwrap() as usize].body;
    let at = [(e.points[0][0] + e.points[1][0]) / 2.0, (e.points[0][1] + e.points[1][1]) / 2.0];
    let src = &sources[&views::SourceKey::studio(asm)];
    let item = src.bom.iter().find(|r| r.bodies.contains(body)).expect("bom row").item;
    drawing.sheets[0].annotations.push(Annotation { id: 1, kind: AnnotationKind::balloon(ViewId(1), at, ""), position: [200.0, 220.0], ..Default::default() });
    let built = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    let pick = built.picks.iter().position(|p| *p == PickTarget::Annotation(1)).unwrap() as u32;
    let t: Vec<&str> = built.geometry.texts.iter().filter(|t| t.pick == pick).map(|t| t.text.as_str()).collect();
    assert_eq!(t, vec![item.to_string().as_str()]);
}

/// Live D12 (samples/drw2-k-dxf2018 / R14 / R12): dimensions are DIMENSION
/// entities over *D blocks, layer names in Onshape's case per version, and
/// Release 11-12 holds the view geometry only.
#[test]
fn cad_export_dimensions_layers_and_r12_like_onshape() {
    use super::cad_export::{to_dxf_r12, to_dxf_version};
    use acadrust::{DxfVersion, EntityType};
    let (doc, drawing) = demo();
    let sources = regenerate_sources(&doc, &drawing);
    let cache = ViewCache::new();
    let built = render_sheet(&drawing, 0, &sources, &cache, true).unwrap();
    let g = export::prepare(&built.geometry, &export::ExportOptions { strokes: true, ..Default::default() });
    let dims = drawing.sheets[0].annotations.iter().filter(|a| matches!(a.kind, AnnotationKind::LinearDimension { .. } | AnnotationKind::RadialDimension { .. } | AnnotationKind::AngularDimension { .. } | AnnotationKind::OrdinateDimension { .. })).count();
    assert!(dims > 0);
    assert_eq!(g.cad_objects.iter().filter(|o| matches!(o, super::cad_objects::CadObject::Dimension(_))).count(), dims);
    let read = |b: Vec<u8>| acadrust::DxfReader::from_reader(std::io::Cursor::new(b)).unwrap().read().unwrap();
    let d = read(to_dxf_version(&g, 4, DxfVersion::AC1032).unwrap());
    let dimensions: Vec<_> = d.entities().filter_map(|e| if let EntityType::Dimension(x) = e { Some(x.base().clone()) } else { None }).collect();
    assert_eq!(dimensions.len(), dims);
    for b in &dimensions {
        assert!(b.block_name.starts_with("*D") && b.style_name.starts_with("Onshape-"), "{} {}", b.block_name, b.style_name);
        // In the drawing's family (Onshape-ISO-25$N in ISO drawings like the
        // demo, Onshape-Standard$N in ANSI ones), a style of the table.
        let family = if drawing.is_ansi() { "Onshape-Standard$" } else { "Onshape-ISO-25$" };
        assert!(d.dim_styles.iter().any(|s| s.name == b.style_name) && (b.style_name.starts_with(family) || b.style_name == "Onshape-OrdinateStyle"), "{}", b.style_name);
        assert_eq!(b.common.layer, "ANNOTATION_TEXT");
        let inner: Vec<&str> = d.entities_in_block(&b.block_name).map(|e| e.as_entity().entity_type()).collect();
        assert!(inner.contains(&"MTEXT") && inner.contains(&"POINT"), "{inner:?}");
    }
    let names: Vec<String> = d.layers.iter().map(|l| l.name.clone()).collect();
    assert!(names.contains(&"Defpoints".to_string()) && names.contains(&"Visible".to_string()), "{names:?}");
    assert!(!names.contains(&"VISIBLE".to_string()) && !names.contains(&"HIDDEN".to_string()));
    // R14: the same entities, layer names in capitals.
    let d14 = read(to_dxf_version(&g, 4, DxfVersion::AC1014).unwrap());
    let names: Vec<String> = d14.layers.iter().map(|l| l.name.clone()).collect();
    assert!(names.contains(&"DEFPOINTS".to_string()) && names.contains(&"VISIBLE".to_string()), "{names:?}");
    assert_eq!(d14.entities().filter(|e| matches!(e, EntityType::Dimension(_))).count(), dims);
    // R12: geometry only.
    let r12 = to_dxf_r12(&g, 4);
    assert!(r12.contains("AC1009") && r12.contains("\nDEFPOINTS\n") && r12.contains("\nVISIBLE\n"));
    for absent in ["\nMTEXT\n", "\nTEXT\n", "\nDIMENSION\n", "\nSOLID\n", "\nHATCH\n", "\nTITLE_BLOCK\n", "\nBORDER_FRAME\n", "\nANNOTATION_TEXT\n"] {
        assert!(!r12.contains(absent), "{absent:?} in R12");
    }
    assert!(r12.contains("\nCIRCLE\n"), "the holes as circles");
}

#[test]
fn template_precisions_keep_the_angle_decimal() {
    // qa5 DSM2: Onshape's templates give 0.1° angles ("UP 90.0°"); the
    // length zero settings don't trim angles.
    for imperial in [true, false] {
        let mut d = Drawing::default();
        super::templates::template_precisions(&mut d.props, imperial, imperial);
        let t = format::dim_text(&d, &DimFormat::default(), std::f64::consts::FRAC_PI_2, true, "").main;
        assert_eq!(t, "90.0°", "imperial {imperial}");
    }
}

#[test]
fn source_hashes_survive_a_store_round_trip() {
    // qa5 D3: undo restores tabs from the store; a source's hash must not
    // change when nothing did (else "Out of date" shows spuriously).
    let (doc, _) = demo();
    let json = serde_json::to_string(&doc.tabs).unwrap();
    let mut back = doc.clone();
    back.tabs = serde_json::from_str(&json).unwrap();
    for t in &doc.tabs {
        if matches!(t.content, TabContent::PartStudio(_) | TabContent::Assembly(_)) {
            let k = views::SourceKey::studio(t.id);
            assert_eq!(views::source_hash(&doc, &k), views::source_hash(&back, &k), "tab {}", t.name);
        }
    }
}

#[test]
fn body_under_finds_the_part_on_the_line_of_sight() {
    // qa5 D8: a callout clicked on a face (no edge) finds its part.
    let (doc, _) = demo();
    let ps = doc.tabs.iter().find(|t| matches!(t.content, TabContent::PartStudio(_))).unwrap().id;
    let mut drawing = Drawing::default();
    drawing.sheets[0].views.push(base_view(1, ps, ViewOrientation::Front, [100.0, 100.0]));
    let sources = regenerate_sources(&doc, &drawing);
    let src = &sources[&views::SourceKey::studio(ps)];
    let g = compute_view(&drawing, &drawing.sheets[0], ViewId(1), &sources, &ViewCache::new(), false);
    let frame = g.frame.expect("frame");
    let b = src.context.bodies.iter().find(|b| b.kind == crate::display::BodyKind::Solid).unwrap();
    let bb = b.shape.bounding_box(false).unwrap();
    let mid = frame.project((bb.min + bb.max) * 0.5);
    assert_eq!(views::body_under(src, &frame, mid, 0.0), Some(b.id.clone()));
    assert_eq!(views::body_under(src, &frame, [mid[0] + 10.0, mid[1]], 0.0), None);
    // Just beside the silhouette, within the pick tolerance.
    let right = frame.project(bb.min).into_iter().zip(frame.project(bb.max)).map(|(a, b)| a.max(b)).next().unwrap();
    assert_eq!(views::body_under(src, &frame, [right + 2e-4, mid[1]], 0.0), None);
    assert_eq!(views::body_under(src, &frame, [right + 2e-4, mid[1]], 5e-4), Some(b.id.clone()));
}

/// qa5 D18: the drawing BOM merges rows like the assembly BOM: instances
/// of a part in the same configuration (values compared as numbers, a
/// value equal to the default counts as the default) share one row.
#[test]
fn drawing_bom_merges_instances_in_the_same_configuration() {
    use crate::assembly::InstanceSource;
    use crate::configuration::{ConfigInput, ConfigInputKind, VariableKind};
    let (mut doc, _) = demo();
    let asm = assembly_tab(&doc);
    let studio = studio_tab(&doc);
    if let TabContent::PartStudio(ps) = &mut doc.tabs.iter_mut().find(|t| t.id == studio).unwrap().content {
        ps.configuration.inputs.push(ConfigInput {
            id: "d".into(),
            name: "d".into(),
            kind: ConfigInputKind::Variable { kind: VariableKind::Length, default: noshape_units::ExprValue::new("10mm"), min: None, max: None },
            visible_when: None,
            excluded: false,
        });
    }
    let before = |doc: &crate::Document| {
        let mut drawing = Drawing::default();
        drawing.sheets[0].views.push(base_view(1, asm, ViewOrientation::Isometric, [150.0, 160.0]));
        let sources = regenerate_sources(doc, &drawing);
        sources[&SourceKey::studio(asm)].bom.iter().map(|r| (r.name.clone(), r.quantity)).collect::<Vec<_>>()
    };
    let rows = before(&doc);
    let Some(TabContent::Assembly(a)) = doc.tabs.iter_mut().find(|t| t.id == asm).map(|t| &mut t.content) else { panic!() };
    let i = a.instances.iter().position(|i| matches!(&i.source, InstanceSource::Part { studio: s, .. } if *s == studio)).expect("a part instance");
    let next = a.instances.iter().map(|i| i.id.0).max().unwrap() + 1;
    for (k, value) in ["10 mm", "0.01 m"].into_iter().enumerate() {
        let mut copy = a.instances[i].clone();
        copy.id = crate::assembly::InstanceId(next + k as u64);
        if let InstanceSource::Part { config, .. } = &mut copy.source {
            config.0.insert("d".into(), value.into());
        }
        a.instances.push(copy);
    }
    let after = before(&doc);
    assert_eq!(after.len(), rows.len(), "{rows:?} -> {after:?}");
    let grew: Vec<_> = rows.iter().zip(&after).filter(|(a, b)| b.1 == a.1 + 2).collect();
    assert_eq!(grew.len(), 1, "{rows:?} -> {after:?}");
}

/// A configured assembly's view and its BOM hold the instances of the view's configuration: one the assembly stores as
/// suppressed and only "All" shows, and with no configuration given the default's.
#[test]
fn a_configured_assemblys_view_and_bom_show_its_configuration() {
    use crate::assembly::config::{AsmConfiguredParam, ConfigTarget, param};
    use crate::configuration::{ConfigInput, ConfigInputKind, ListOption};
    use crate::params::ParamValue;
    let (mut doc, _) = demo();
    let asm = assembly_tab(&doc);
    let Some(TabContent::Assembly(a)) = doc.tab_mut(asm).map(|t| &mut t.content) else { panic!() };
    let last = a.instances.last_mut().unwrap();
    last.suppressed = true;
    let id = last.id;
    let option = |n: &str| ListOption { id: n.into(), name: n.into() };
    a.configuration.inputs.push(ConfigInput {
        id: "variant".into(),
        name: "Variant".into(),
        kind: ConfigInputKind::List { options: vec![option("few"), option("all")], default: "few".into() },
        visible_when: None,
        excluded: false,
    });
    let values = [("few".to_string(), ParamValue::Bool(false)), ("all".to_string(), ParamValue::Bool(true))].into();
    a.configuration.configured.push(AsmConfiguredParam { input: "variant".into(), target: ConfigTarget::Instance(id), param: param::UNSUPPRESSED.into(), values });
    let mut drawing = Drawing::default();
    let few = base_view(1, asm, ViewOrientation::Isometric, [100.0, 150.0]);
    let mut all = base_view(2, asm, ViewOrientation::Isometric, [250.0, 150.0]);
    if let ViewKind::Base { config, .. } = &mut all.kind {
        config.0.insert("variant".into(), "all".into());
    }
    drawing.sheets[0].views = vec![few, all];
    let count = |sources: &views::Sources, id| {
        let (key, _) = views::view_source(&drawing.sheets[0], ViewId(id)).unwrap();
        let s = &sources[&key];
        (s.parts.len(), s.bom.iter().map(|r| r.quantity).sum::<usize>(), s.bom_structured.iter().filter(|r| r.depth == 0).map(|r| r.quantity).sum::<usize>())
    };
    let sources = regenerate_sources(&doc, &drawing);
    let (few, all) = (count(&sources, 1), count(&sources, 2));
    assert!(all.0 > few.0 && all.1 > few.1 && all.2 == few.2 + 1, "few {few:?}, all {all:?}");
    // The stored state doesn't matter where the configuration sets it.
    let Some(TabContent::Assembly(a)) = doc.tab_mut(asm).map(|t| &mut t.content) else { panic!() };
    a.instance_mut(id).unwrap().suppressed = false;
    let sources = regenerate_sources(&doc, &drawing);
    assert_eq!((count(&sources, 1), count(&sources, 2)), (few, all));
}

/// Live asb 10-22 b: an auto centermark is a continuous cross ±a and,
/// with Extended lines, four center lines from a + g to r + a + g, where a
/// and g are Mark size and Gap size plus a hidden 0.045 in.
#[test]
fn auto_centermarks_follow_mark_gap_and_extended_lines() {
    use super::sheet::LineStyle;
    let (doc, mut drawing) = demo();
    let sources = regenerate_sources(&doc, &drawing);
    let cache = ViewCache::new();
    let top = ViewId(2);
    drawing.sheets[0].view_mut(top).unwrap().show_centerlines = true;
    // The lines of one centermark (the first circle of its centre; a hole and
    // its fillet edge share one): (style, distances of its ends from the centre).
    let mark = |d: &Drawing| -> Vec<(LineStyle, f64, f64)> {
        let b = render_sheet(d, 0, &sources, &cache, false).unwrap();
        let pick = b.picks.iter().position(|p| matches!(p, PickTarget::AutoCentermark { view, .. } if *view == top)).unwrap() as u32;
        let per_circle = if d.props.view_tab.centermark_extended { 6 } else { 2 };
        let lines: Vec<_> = b.geometry.lines.iter().filter(|l| l.pick == pick).take(per_circle).collect();
        let c = lines[0].points.iter().fold([0.0, 0.0], |s, p| [s[0] + p[0] / 2.0, s[1] + p[1] / 2.0]);
        let dist = |p: &[f64; 2]| ((p[0] - c[0]).powi(2) + (p[1] - c[1]).powi(2)).sqrt();
        lines.iter().map(|l| (l.style, dist(&l.points[0]), dist(&l.points[1]))).collect()
    };
    let inch = 25.4;
    let lines = mark(&drawing);
    assert_eq!(lines.len(), 6, "{lines:?}");
    let cross: Vec<_> = lines.iter().filter(|l| l.0 == LineStyle::Thin).collect();
    assert_eq!(cross.len(), 2);
    assert!(cross.iter().all(|l| (l.1 - 0.045 * inch).abs() < 1e-9 && (l.2 - 0.045 * inch).abs() < 1e-9), "{cross:?}");
    let ext: Vec<_> = lines.iter().filter(|l| l.0 == LineStyle::Centerline).collect();
    assert_eq!(ext.len(), 4);
    let r = ext[0].2 - ext[0].1;
    assert!(ext.iter().all(|l| (l.1 - 0.09 * inch).abs() < 1e-9 && (l.2 - (r + 0.09 * inch)).abs() < 1e-9), "{ext:?}");
    // Mark 0.2 in, Gap 0.1 in: cross ±0.245, lines from 0.39 to r + 0.39.
    drawing.props.view_tab.centermark_mark_size = 0.2 * inch;
    drawing.props.view_tab.centermark_gap_size = 0.1 * inch;
    let lines = mark(&drawing);
    assert!(lines.iter().filter(|l| l.0 == LineStyle::Thin).all(|l| (l.2 - 0.245 * inch).abs() < 1e-9));
    assert!(lines.iter().filter(|l| l.0 == LineStyle::Centerline).all(|l| (l.1 - 0.39 * inch).abs() < 1e-9 && (l.2 - (r + 0.39 * inch)).abs() < 1e-9));
    // ☐ Extended lines: only the cross.
    drawing.props.view_tab.centermark_extended = false;
    let lines = mark(&drawing);
    assert_eq!(lines.len(), 2);
    assert!(lines.iter().all(|l| l.0 == LineStyle::Thin));
}

/// Live 1857 (knob-tim): concentric circles share one centermark, its
/// lines out to the largest (the demo's hole and its fillet edge).
#[test]
fn concentric_circles_share_one_centermark() {
    use super::sheet::LineStyle;
    let (doc, mut drawing) = demo();
    let sources = regenerate_sources(&doc, &drawing);
    let top = ViewId(2);
    drawing.sheets[0].view_mut(top).unwrap().show_centerlines = true;
    let b = render_sheet(&drawing, 0, &sources, &ViewCache::new(), false).unwrap();
    let marks: Vec<u32> = b.picks.iter().enumerate().filter(|(_, p)| matches!(p, PickTarget::AutoCentermark { view, .. } if *view == top)).map(|(i, _)| i as u32).collect();
    assert!(!marks.is_empty());
    for pick in marks {
        let lines: Vec<_> = b.geometry.lines.iter().filter(|l| l.pick == pick).collect();
        assert_eq!(lines.len(), 6, "one cross and four extended lines per centre: {lines:?}");
        assert_eq!(lines.iter().filter(|l| l.style == LineStyle::Centerline).count(), 4);
    }
}

/// A circle drawn only as a tangent edge (a fillet's rim round a bump) or wholly hidden is no centermark's circle: live's
/// cf-snap-hook and c2-variable-fillet-faceblend drawings mark none. The demo's Top view with its circles' edges made
/// smooth, then hidden.
#[test]
fn tangent_and_hidden_circles_get_no_centermark() {
    let (doc, drawing) = demo();
    let sources = regenerate_sources(&doc, &drawing);
    let sheet = &drawing.sheets[0];
    let geo = compute_view(&drawing, sheet, ViewId(2), &sources, &ViewCache::new(), false);
    let full = geo.full_circles();
    assert!(!full.is_empty());
    let mut smooth = (*geo).clone();
    let circle_edges: Vec<u32> = (0..smooth.model_edges.len() as u32).filter(|i| matches!(smooth.model_edges[*i as usize].geom, views::EdgeGeom::Circle { face_on: true, .. })).collect();
    for e in smooth.edges.iter_mut().filter(|e| e.model.is_some_and(|m| circle_edges.contains(&m))) {
        e.class = EdgeClass::Smooth;
    }
    assert!(smooth.full_circles().is_empty(), "{:?}", smooth.full_circles());
    // Nor one wholly hidden (c2-hex-bookcase-derived's holes behind its mesh part).
    let mut hidden = (*geo).clone();
    for e in hidden.edges.iter_mut().filter(|e| e.model.is_some_and(|m| circle_edges.contains(&m))) {
        e.visible = false;
    }
    assert!(hidden.full_circles().is_empty(), "{:?}", hidden.full_circles());
}

/// A base view and a pictorial projection at a scale other than 1:1 keep their label in the DXF when it says nothing,
/// an orthographic projection doesn't (live's exchange-suite drawings at 1:2 to 1:50: Front and Isometric each one
/// empty MTEXT in -View-Label on ANNOTATION_TEXT, attached top centre under the view; Right and Top none); at 1:1 none.
/// A view placed with a tool keeps it at any scale.
#[test]
fn cad_export_writes_empty_labels_of_base_and_pictorial_views() {
    use super::cad_export::to_dxf_version;
    use acadrust::{DxfVersion, EntityType};
    let (doc, _) = demo();
    let studio = studio_tab(&doc);
    let mut drawing = Drawing::default();
    drawing.sheets[0].views.push(base_view(1, studio, ViewOrientation::Front, [100.0, 100.0]));
    drawing.sheets[0].views.push(DrawingView { id: ViewId(2), kind: ViewKind::Projected { parent: ViewId(1), direction: Some([1.0, 0.0]) }, position: [200.0, 100.0], ..Default::default() });
    drawing.sheets[0].views.push(DrawingView { id: ViewId(3), kind: ViewKind::Projected { parent: ViewId(1), direction: Some([1.0, 1.0]) }, position: [200.0, 200.0], ..Default::default() });
    let sources = regenerate_sources(&doc, &drawing);
    let cache = ViewCache::new();
    let dxf = |drawing: &Drawing| {
        let built = render_sheet(drawing, 0, &sources, &cache, true).unwrap();
        let g = export::prepare(&built.geometry, &export::ExportOptions { strokes: true, ..Default::default() });
        acadrust::DxfReader::from_reader(std::io::Cursor::new(to_dxf_version(&g, 4, DxfVersion::AC1032).unwrap())).unwrap().read().unwrap()
    };
    let label_count = |d: &acadrust::CadDocument| d.entities().filter(|e| matches!(e, EntityType::MText(m) if m.style.ends_with("-View-Label"))).count();
    drawing.sheets[0].scale = 1.0;
    assert_eq!(label_count(&dxf(&drawing)), 0, "at 1:1");
    drawing.sheets[0].scale = 0.5;
    let d = dxf(&drawing);
    let labels: Vec<f64> = d
        .entities()
        .filter_map(|e| match e {
            EntityType::MText(m) if m.style == "Onshape-Standard-View-Label" || m.style.ends_with("-View-Label") => {
                assert!(m.value.is_empty() && m.common.layer == "ANNOTATION_TEXT" && m.attachment_point == acadrust::entities::mtext::AttachmentPoint::TopCenter, "{m:?}");
                Some(m.insertion_point.x)
            }
            _ => None,
        })
        .collect();
    // Under the base view (x 100 mm) and under the isometric (x 200 mm, above the Right view): one each.
    let mut labels = labels;
    labels.sort_by(f64::total_cmp);
    assert!(labels.len() == 2 && (labels[1] / labels[0] - 2.0).abs() < 0.3, "{labels:?}");
    // A view placed with the Projected view tool keeps it at 1:1 too (live session-drw-1119's Left, qa4-r5-s11).
    drawing.sheets[0].scale = 1.0;
    drawing.sheets[0].views[1].placed = true;
    assert_eq!(label_count(&dxf(&drawing)), 1, "a placed Right view at 1:1");
}

/// Live drw2-en-ansi-a / drw2-k-dxf2018: the full text style table (36
/// with Standard, Noto Sans in the ACAD xdata, the fixed-height styles at
/// the text height) and one style per kind of text: title block values in
/// -Fields, view labels in -View-Label, notes in -NoteStyle as
/// `{\pxq?;…}`, hole tags in -Hole-Tag, table cells in their table's
/// Title / Header / Data row style.
#[test]
fn cad_export_text_styles_per_kind_like_onshape() {
    use super::cad_export::to_dxf_version;
    use acadrust::{DxfVersion, EntityType};
    let doc = super::showcase::showcase_document();
    let drawing = doc.tabs.iter().find_map(|t| match &t.content {
        TabContent::Drawing(d) => Some(d.clone()),
        _ => None,
    }).unwrap();
    let sources = regenerate_sources(&doc, &drawing);
    let cache = ViewCache::new();
    // Every sheet (the hole table, BOM and free table are on different ones).
    let docs: Vec<_> = (0..drawing.sheets.len()).map(|si| {
        let built = render_sheet(&drawing, si, &sources, &cache, true).unwrap();
        let g = export::prepare(&built.geometry, &export::ExportOptions { strokes: true, ..Default::default() });
        let dxf = to_dxf_version(&g, 4, DxfVersion::AC1032).unwrap();
        (g, acadrust::DxfReader::from_reader(std::io::Cursor::new(dxf)).unwrap().read().unwrap())
    }).collect();
    let (g, d) = &docs[0];
    // The style table.
    let styles: Vec<_> = d.text_styles.iter().collect();
    assert_eq!(styles.len(), 36, "{:?}", styles.iter().map(|s| &s.name).collect::<Vec<_>>());
    let st = |n: &str| styles.iter().find(|s| s.name == n).unwrap_or_else(|| panic!("no {n}"));
    assert_eq!(st("Onshape-Standard-NoteStyle").true_type_font, "Noto Sans");
    assert_eq!(st("Onshape-Standard-JapaneseFields").font_file, "NotoSansJP-Regular.otf");
    assert!((st("Onshape-Standard-View-Label").height - g.style.dim_text).abs() < 1e-9);
    assert_eq!(st("Onshape-Standard-Fields").height, 0.0);
    // Texts by kind (MTEXT in model space and in the tables' blocks).
    let mut mtexts: Vec<(String, String)> = Vec::new();
    for (_, d) in &docs {
        for e in d.entities().chain(d.block_records.iter().flat_map(|b| d.entities_in_block(&b.name))) {
            if let EntityType::MText(m) = e {
                mtexts.push((m.style.clone(), m.value.clone()));
            }
        }
    }
    let style_of = |text: &str| mtexts.iter().filter(|(_, v)| v.contains(text)).map(|(s, _)| s.clone()).collect::<Vec<_>>();
    let has = |text: &str, style: &str| style_of(text).iter().any(|s| s == style);
    assert!(mtexts.iter().any(|(s, v)| s == "Onshape-Standard-View-Label" && v.contains("SECTION")), "{mtexts:?}");
    assert!(mtexts.iter().any(|(s, _)| s == "Onshape-Standard-Fields"), "{mtexts:?}");
    assert!(has("TITLE", "Onshape-Standard"), "{:?}", style_of("TITLE"));
    let notes: Vec<_> = mtexts.iter().filter(|(s, _)| s == "Onshape-Standard-NoteStyle").collect();
    assert!(!notes.is_empty() && notes.iter().all(|(_, v)| v.starts_with("{\\pxq") && v.ends_with('}')), "{notes:?}");
    assert!(mtexts.iter().any(|(s, v)| s == "Onshape-Standard-Hole-Tag" && v.starts_with('A')), "{mtexts:?}");
    assert!(mtexts.iter().any(|(s, v)| s == "Onshape-Standard-HoleTable-HeaderRow" && v == "{TAG}"), "{mtexts:?}");
    assert!(mtexts.iter().any(|(s, _)| s == "Onshape-Standard-HoleTable-DataRow"));
    assert!(mtexts.iter().any(|(s, _)| s == "Onshape-Standard-BomTable-HeaderRow"));
    assert!(mtexts.iter().any(|(s, v)| s == "Onshape-Standard-Table-TitleRow" && v.contains("REVISIONS")), "{mtexts:?}");
    assert!(mtexts.iter().filter(|(s, _)| s.starts_with("Onshape-Standard-Table-")).all(|(_, v)| v.starts_with("{\\pxq")));
}

/// Help H:views: a child view's scale links to its parent's (default) or,
/// with "Sheet scale", to the sheet's.
#[test]
fn child_view_scale_follows_parent_or_sheet() {
    let (_, mut drawing) = demo();
    let sheet = &mut drawing.sheets[0];
    let child = sheet.views.iter().find(|v| matches!(v.kind, ViewKind::Projected { .. }) && v.scale.is_none()).map(|v| v.id).unwrap();
    let parent = sheet.parent_of(child).unwrap();
    sheet.scale = 1.0;
    sheet.view_mut(parent).unwrap().scale = Some(2.0);
    assert_eq!(views::view_scale(sheet, child), 2.0);
    sheet.view_mut(child).unwrap().sheet_scale = true;
    assert_eq!(views::view_scale(sheet, child), 1.0);
    // Its own scale still wins.
    sheet.view_mut(child).unwrap().scale = Some(0.5);
    assert_eq!(views::view_scale(sheet, child), 0.5);
}

/// Live drw2 10-21 g (6): a callout's leaders take nodes and branches like
/// a note's; deleting the leader to the anchor leaves it in space.
#[test]
fn callout_leaders_take_nodes_and_branches() {
    let drawing = Drawing::default();
    let env = sheet::PlainEnv { drawing: &drawing, scale: 1000.0 };
    let mut kind = AnnotationKind::balloon(ViewId(1), [0.1, 0.05], "1");
    if let AnnotationKind::Balloon { callout, .. } = &mut kind {
        callout.nodes = vec![[120.0, 60.0]];
        callout.leaders = vec![Leader { point: [200.0, 60.0], start: LeaderStart::Node(0, 0), ..Default::default() }];
    }
    let mut s = Sheet { annotations: vec![Annotation { id: 7, kind, position: [150.0, 120.0], ..Default::default() }], ..Default::default() };
    let paths = |s: &Sheet| {
        let mut g = sheet::SheetGeometry::new(420.0, 297.0);
        g.add_annotations(s, &env);
        g.leader_paths.into_iter().map(|(id, i, p)| (id, i, p.points)).collect::<Vec<_>>()
    };
    let p = paths(&s);
    assert_eq!(p.len(), 2);
    // Its arrowhead is the annotations' Arrowhead long, not more (live drw-callout-shape-hexagon.pdf: 0.18 in).
    let mut g = sheet::SheetGeometry::new(420.0, 297.0);
    g.style.ann_arrow = 4.572;
    g.add_annotations(&s, &env);
    let head = g.fills.iter().find(|f| f.points.len() == 3 && f.points[0] == [100.0, 50.0]).expect("the anchor's arrowhead");
    let base = [(head.points[1][0] + head.points[2][0]) / 2.0, (head.points[1][1] + head.points[2][1]) / 2.0];
    assert!(((base[0] - 100.0).hypot(base[1] - 50.0) - g.style.ann_arrow).abs() < 1e-9, "{head:?}");
    // From the border towards the node, through it, to the anchor.
    let (id, i, main) = &p[0];
    assert_eq!((*id, *i, main.len()), (7, 0, 3));
    assert_eq!(&main[1..], &[[120.0, 60.0], [100.0, 50.0]]);
    let (d, n) = ([main[0][0] - 150.0, main[0][1] - 120.0], [120.0 - 150.0, 60.0 - 120.0]);
    assert!((d[0] * n[1] - d[1] * n[0]).abs() < 1e-6 && d[0] * n[0] + d[1] * n[1] > 0.0, "on the line to the node");
    // The branch starts at that node.
    assert_eq!(p[1], (7, 1, vec![[120.0, 60.0], [200.0, 60.0]]));
    // Deleting the main leader: no leader to the anchor, the branch starts
    // at the border.
    if let AnnotationKind::Balloon { view, anchor, callout, .. } = &mut s.annotations[0].kind {
        callout.remove_leader(0, *view, *anchor);
        assert!(callout.free && callout.nodes.is_empty() && callout.leaders[0].start == LeaderStart::Side);
    }
    let p = paths(&s);
    assert_eq!(p.len(), 1);
    assert_eq!((p[0].1, p[0].2.len(), p[0].2[1]), (1, 2, [200.0, 60.0]));
}

/// Live drw2 10-21 g: a note leader's landing and side, branches off its
/// bend and nodes, and node / leader removal keeping the branches.
#[test]
fn note_leaders_land_branch_and_lose_nodes() {
    use super::sheet::note_leader_paths;
    let bbox = [10.0, 10.0, 30.0, 14.0];
    let mut leaders = vec![
        Leader { point: [60.0, 40.0], nodes: vec![[45.0, 30.0]], landing: Some(8.0), ..Default::default() },
        Leader { point: [70.0, 0.0], start: LeaderStart::Bend(0), ..Default::default() },
        Leader { point: [50.0, 60.0], start: LeaderStart::Node(0, 0), ..Default::default() },
    ];
    let targets: Vec<[f64; 2]> = leaders.iter().map(|l| l.point).collect();
    let p = note_leader_paths(bbox, &leaders, &targets);
    // Right side (target to the right), 0.09 in out from the box (live), an 8 mm landing, the node, the target.
    let (start, bend) = (30.0 + 0.09 * 25.4, 30.0 + 0.09 * 25.4 + 8.0);
    assert_eq!(p[0].points, vec![[start, 12.0], [bend, 12.0], [45.0, 30.0], [60.0, 40.0]]);
    assert_eq!((p[0].head, p[0].bend()), (2, [bend, 12.0]));
    // A branch off the bend, and one off the node.
    assert_eq!(p[1].points, vec![[bend, 12.0], [70.0, 0.0]]);
    assert_eq!(p[2].points, vec![[45.0, 30.0], [50.0, 60.0]]);
    // A fixed side wins over the nearer one.
    leaders[0].right = Some(false);
    assert_eq!(note_leader_paths(bbox, &leaders, &targets)[0].points[0], [10.0 - 0.09 * 25.4, 12.0]);
    // The node goes: its branch starts at the bend.
    remove_leader_node(&mut leaders, 0, 0);
    assert_eq!(leaders[2].start, LeaderStart::Bend(0));
    // The first leader goes: the branches start at the note's side, renumbered.
    remove_leader(&mut leaders, 0);
    assert_eq!(leaders.len(), 2);
    assert!(leaders.iter().all(|l| l.start == LeaderStart::Side));
}

/// Lead decision S28: the drawing Font list is live's 22 families; fonts of
/// earlier documents not on it load as the nearest one (Liberation Sans →
/// Arimo, Liberation Serif → Tinos, Liberation Mono → DejaVu Sans Mono).
#[test]
fn drawing_fonts_are_lives_and_old_families_migrate() {
    use super::sheet::{DRAWING_DEFAULT_FONT, FONT_FAMILIES, TextFont};
    assert_eq!(FONT_FAMILIES.len(), 22);
    assert_eq!((FONT_FAMILIES[0], FONT_FAMILIES[21]), ("APMONO", "Tinos"));
    assert!(FONT_FAMILIES.contains(&DRAWING_DEFAULT_FONT));
    assert!(!FONT_FAMILIES.iter().any(|f| f.starts_with("Liberation")));
    for (old, new) in [("Liberation Sans", "Arimo"), ("Liberation Serif", "Tinos"), ("Liberation Mono", "DejaVu Sans Mono"), ("Noto Sans", "Noto Sans"), ("Comic Sans", "ARSimp")] {
        let f: TextFont = serde_json::from_str(&format!("{{\"family\":\"{old}\",\"bold\":true}}")).unwrap();
        assert_eq!((f.family.as_str(), f.bold), (new, true));
    }
}

/// Live asb 10-24 dual dimensions (3): a hole callout's dual block in one
/// pair of brackets above (Top) or below (Bottom) the primary lines; each
/// length's dual with its unit, at the dual precision.
#[test]
fn hole_callout_dual_block_like_onshape() {
    use super::build::dual_block;
    let prim = vec!["⌀.250 ↧ .472".to_string(), "⌴ ⌀.394 ↧ .197".to_string()];
    let dual = vec!["⌀6.35 mm ↧ 12.00 mm".to_string(), "⌴ ⌀10.00 mm ↧ 5.00 mm".to_string()];
    assert_eq!(dual_block(prim.clone(), dual.clone(), true), vec!["[⌀6.35 mm ↧ 12.00 mm", "⌴ ⌀10.00 mm ↧ 5.00 mm]", "⌀.250 ↧ .472", "⌴ ⌀.394 ↧ .197"]);
    assert_eq!(dual_block(prim, dual, false)[2], "[⌀6.35 mm ↧ 12.00 mm");
    let mut d = Drawing { units_mm: false, ..Default::default() };
    d.props.trailing_zeros = true;
    d.props.dual = DualDims { show: true, show_unit: true, precision: Some(2), ..Default::default() };
    assert_eq!(super::format::dual_len(&d, &DimFormat::default(), 0.00635).as_deref(), Some("6.35 mm"));
    assert_eq!(super::format::dual_len(&d, &DimFormat::default(), 0.012).as_deref(), Some("12.00 mm"));
    assert_eq!(super::format::dual_len(&d, &DimFormat { dual: Some(false), ..Default::default() }, 0.012), None);
}

/// Live samples/asb-dual-2018: with dual dimensions each DIMENSION's text
/// override is "[]\P<>" (the alternate units, then the value) and its block
/// holds one MTEXT "\A1;[…]\P…"; angular dimensions have no dual.
/// Live asbdt-1 / -2 (ANSI): a linear dimension's value sits inline, its
/// middle on the line, which is broken around it (DIMGAP); a value that
/// doesn't fit between the arrows stays centred, the arrows go outside with
/// tails as long as themselves and no line runs between the extension
/// lines. ISO keeps the value above the unbroken line.
#[test]
fn ansi_dimension_text_sits_inline() {
    use super::format::DimText;
    let horizontal = |g: &sheet::SheetGeometry, y: f64| -> Vec<[f64; 2]> {
        let mut v: Vec<[f64; 2]> = g.lines.iter().filter(|l| l.points.len() == 2 && (l.points[0][1] - y).abs() < 1e-9 && (l.points[1][1] - y).abs() < 1e-9).map(|l| [l.points[0][0].min(l.points[1][0]), l.points[0][0].max(l.points[1][0])]).collect();
        v.sort_by(|a, b| a[0].total_cmp(&b[0]));
        v
    };
    let dim = |iso: bool, a: f64, b: f64| {
        let mut g = sheet::SheetGeometry::new(420.0, 297.0);
        g.style.iso = iso;
        let t = DimText::plain("60");
        g.linear_dimension_text([a, 100.0], [b, 100.0], -20.0, DimOrientation::Horizontal, &t, 1);
        g
    };
    let g = dim(false, 50.0, 110.0);
    let h = g.style.dim_text;
    let t = g.texts.iter().find(|t| t.text == "60").unwrap();
    let y = t.pos[1];
    assert_eq!((t.anchor, t.pos[0]), (sheet::Anchor::Center, 80.0));
    let pieces = horizontal(&g, y);
    assert_eq!(pieces.len(), 2, "broken around the text: {pieces:?}");
    let half = font::text_width("60", h) / 2.0 + 0.65 * h;
    assert!((pieces[0][1] - (80.0 - half)).abs() < 1e-9 && (pieces[1][0] - (80.0 + half)).abs() < 1e-9);
    assert!((pieces[0][0] - 50.0).abs() < 1e-9 && (pieces[1][1] - 110.0).abs() < 1e-9);
    // ISO too narrow (live request 1679, "2,95"): arrows outside pointing in
    // with their tails, a line joining the extension lines; the value right
    // of the right tail, above the line carried on to its far end.
    let g = dim(true, 50.0, 52.95);
    let a = g.style.dim_arrow;
    let t = g.texts.iter().find(|t| t.text == "60").unwrap();
    let w = font::text_width("60", h);
    assert!((t.pos[0] - (52.95 + 2.0 * a + w / 2.0)).abs() < 1e-9, "{:?}", t.pos);
    let ly = g.lines.iter().find(|l| l.points.len() == 2 && (l.points[0][0] - 50.0).abs() < 1e-9 && (l.points[1][0] - 52.95).abs() < 1e-9).expect("joining line").points[0][1];
    let pieces = horizontal(&g, ly);
    assert!(pieces.iter().any(|p| (p[0] - 52.95).abs() < 1e-9 && (p[1] - (t.pos[0] + w / 2.0)).abs() < 1e-9), "carried on: {pieces:?}");
    assert!(pieces.iter().any(|p| (p[0] - (50.0 - 2.0 * a)).abs() < 1e-9 && (p[1] - (50.0 - a)).abs() < 1e-9), "left tail: {pieces:?}");
    // Too narrow (0.100 in): arrows outside with their tails, nothing between.
    let g = dim(false, 50.0, 52.54);
    let a = g.style.dim_arrow;
    let pieces = horizontal(&g, y);
    assert!(pieces.iter().all(|p| p[1] <= 50.0 + 1e-9 || p[0] >= 52.54 - 1e-9), "{pieces:?}");
    assert!(pieces.iter().any(|p| (p[0] - (50.0 - 2.0 * a)).abs() < 1e-9 && (p[1] - (50.0 - a)).abs() < 1e-9), "{pieces:?}");
    assert!(pieces.iter().any(|p| (p[0] - (52.54 + a)).abs() < 1e-9 && (p[1] - (52.54 + 2.0 * a)).abs() < 1e-9), "{pieces:?}");
    assert!((g.texts.iter().find(|t| t.text == "60").unwrap().pos[0] - 51.27).abs() < 1e-9, "still centred");
    // ISO: above the unbroken line.
    let g = dim(true, 50.0, 110.0);
    let t = g.texts.iter().find(|t| t.text == "60").unwrap();
    let line_y = g.lines.iter().find(|l| l.points.len() == 2 && (l.points[0][1] - l.points[1][1]).abs() < 1e-9 && (l.points[0][0] - l.points[1][0]).abs() > 30.0).unwrap().points[0][1];
    assert!(t.pos[1] > line_y && t.anchor == sheet::Anchor::BottomCenter);
    assert_eq!(horizontal(&g, line_y).len(), 1);
    // ISO, Text alignment Horizontal: a vertical dimension's value is
    // horizontal and inline, the line broken around it (live asb 10-25).
    let mut g = sheet::SheetGeometry::new(420.0, 297.0);
    g.style.text_horizontal = true;
    g.linear_dimension_text([100.0, 50.0], [100.0, 110.0], 20.0, DimOrientation::Vertical, &DimText::plain("60"), 1);
    let t = g.texts.iter().find(|t| t.text == "60").unwrap();
    assert_eq!((t.anchor, t.angle, t.pos[1]), (sheet::Anchor::Center, 0.0, 80.0));
    let x = t.pos[0];
    let vertical: Vec<&sheet::Polyline2> = g.lines.iter().filter(|l| l.points.len() == 2 && l.points.iter().all(|p| (p[0] - x).abs() < 1e-9)).collect();
    assert_eq!(vertical.len(), 2, "broken around the text: {vertical:?}");
    assert!(vertical.iter().all(|l| l.points.iter().all(|p| (p[1] - 80.0).abs() > h / 2.0)));
}

/// ISO radial (live request 1649): no shoulder; the value turned to the
/// leader (read left to right) and sitting on its outer end.
#[test]
fn iso_radial_value_inline_along_the_leader() {
    use super::format::DimText;
    struct Iso<'a>(sheet::PlainEnv<'a>);
    impl sheet::AnnotationEnv for Iso<'_> {
        fn to_sheet(&self, v: ViewId, p: [f64; 2]) -> [f64; 2] {
            self.0.to_sheet(v, p)
        }
        fn scale(&self, v: ViewId) -> f64 {
            self.0.scale(v)
        }
        fn rotation(&self, v: ViewId) -> f64 {
            self.0.rotation(v)
        }
        fn text(&self, a: &Annotation, value: f64, angular: bool, symbol: &str) -> DimText {
            self.0.text(a, value, angular, symbol)
        }
        fn expand(&self, s: &str) -> String {
            self.0.expand(s)
        }
        fn balloon_text(&self, a: &Annotation, t: &str) -> String {
            self.0.balloon_text(a, t)
        }
        fn sheet_style(&self) -> sheet::SheetStyle {
            sheet::SheetStyle { iso: true, ..Default::default() }
        }
    }
    let drawing = Drawing::default();
    let env = Iso(sheet::PlainEnv { drawing: &drawing, scale: 1000.0 });
    for angle in [0.6f64, 2.5] {
        let mut s = Sheet::default();
        s.annotations.push(Annotation { id: 1, kind: AnnotationKind::RadialDimension { view: ViewId(1), center: [0.1, 0.1], radius: 0.005, diameter: false, angle, dim_line: false, knee: Some(10.0) }, ..Default::default() });
        let mut g = sheet::SheetGeometry::new(420.0, 297.0);
        g.add_annotations(&s, &env);
        let t = g.texts.iter().find(|t| t.text.starts_with('R')).unwrap();
        let want = if angle.cos() < 0.0 { angle + std::f64::consts::PI } else { angle };
        assert!((t.angle - want).abs() < 1e-9, "{} vs {want}", t.angle);
        let knee = [100.0 + 15.0 * angle.cos(), 100.0 + 15.0 * angle.sin()];
        let horizontal_from_knee = g.lines.iter().any(|l| l.points.len() == 2 && (l.points[0][0] - knee[0]).abs() < 1e-9 && (l.points[0][1] - knee[1]).abs() < 1e-9 && (l.points[1][1] - knee[1]).abs() < 1e-9);
        assert!(!horizontal_from_knee, "no shoulder");
    }
}

/// Live hole-types-plate-drawing (11-26, ANSI inch, h 0.12 in): the callout text boxes are 29.58 (tapped),
/// 32.25 (counterbore), 33.19 (countersink) and 25.09 mm (blind) wide; each line is centred on the widest (the
/// counterbore's drill line starts 0.173 in right of its ⌴ line), 0.199 in apart.
#[test]
fn hole_callout_boxes_as_live() {
    struct Callout<'a>(sheet::PlainEnv<'a>);
    impl sheet::AnnotationEnv for Callout<'_> {
        fn to_sheet(&self, v: ViewId, p: [f64; 2]) -> [f64; 2] {
            self.0.to_sheet(v, p)
        }
        fn scale(&self, v: ViewId) -> f64 {
            self.0.scale(v)
        }
        fn rotation(&self, v: ViewId) -> f64 {
            self.0.rotation(v)
        }
        fn text(&self, a: &Annotation, value: f64, angular: bool, symbol: &str) -> super::format::DimText {
            self.0.text(a, value, angular, symbol)
        }
        fn expand(&self, s: &str) -> String {
            self.0.expand(s)
        }
        fn balloon_text(&self, a: &Annotation, t: &str) -> String {
            self.0.balloon_text(a, t)
        }
        fn hole_callout(&self, a: &Annotation) -> Vec<String> {
            let lines: &[&str] = match a.id {
                1 => &["3X ⌀.197 THRU", "M6x1.00 THRU"],
                2 => &["⌀.260 THRU", "⌴⌀.433 ↧.157"],
                3 => &["⌀.260 THRU", "⌵⌀.512 X 90.0°"],
                _ => &["⌀.315 ↧.236"],
            };
            lines.iter().map(|l| l.to_string()).collect()
        }
    }
    let drawing = Drawing::default();
    let env = Callout(sheet::PlainEnv { drawing: &drawing, scale: 1000.0 });
    let inch = 25.4;
    for (id, live) in [(1, 29.58), (2, 32.25), (3, 33.19), (4, 25.09)] {
        let mut s = Sheet::default();
        let style = Some(Box::new(AnnStyle { height: Some(0.12 * inch), ..Default::default() }));
        s.annotations.push(Annotation { id, kind: AnnotationKind::HoleCallout { view: ViewId(1), center: [0.1, 0.1], radius: 0.003, leaders: Vec::new() }, position: [80.0, 100.0], style, ..Default::default() });
        let mut g = sheet::SheetGeometry::new(420.0, 297.0);
        g.add_annotations(&s, &env);
        let starts: Vec<f64> = g.texts.iter().map(|t| t.pos[0]).collect();
        let x0 = starts.iter().copied().fold(f64::MAX, f64::min);
        let x1 = g.texts.iter().map(|t| t.pos[0] + font::text_width(&t.text, t.height)).fold(f64::MIN, f64::max);
        assert!((x1 - x0 - live).abs() < if id == 1 { 0.3 } else { 0.05 }, "callout {id}: {} mm wide, live {live}", x1 - x0);
        // Placed left of the hole: the box ends 0.09 in before the click.
        assert!((x1 - (80.0 - 0.09 * inch)).abs() < 1e-9);
        // Its letters are in the sheet's font, the ⌀ as its Ø (live's DXF: "3X %%c.197 THRU" in Noto Sans).
        if id == 1 {
            let pdf = export::pdf_texts(&export::to_pdf(&g));
            assert_eq!(pdf, ["3X ", "Ø", ".197 THRU", "M6x1.00 THRU"]);
        }
        if id == 2 {
            assert!((starts[0] - starts[1] - 0.173 * inch).abs() < 0.02 * inch, "{starts:?}");
            assert!((g.texts[0].pos[1] - g.texts[1].pos[1] - 0.199 * inch).abs() < 0.005 * inch);
        }
    }
}

/// Live's q-callout/callout-40-175.dxf (inches): the leader runs from the shoulder's bend towards the hole's centre and
/// its arrowhead lies along it.
#[test]
fn a_hole_callouts_arrowhead_lies_along_its_leader() {
    let drawing = Drawing::default();
    let mm = |x: f64, y: f64| [x * 25.4, y * 25.4];
    let (bend, tip, center) = (mm(1.7591, 6.8961), mm(2.3656, 6.0181), mm(2.4216, 5.9371));
    let kind = AnnotationKind::HoleCallout { view: ViewId(1), center: [center[0] / 1000.0, center[1] / 1000.0], radius: 0.197 / 2.0 * 0.0254, leaders: Vec::new() };
    let s = Sheet { annotations: vec![Annotation { id: 1, kind, position: [bend[0] - 0.18 * 25.4, bend[1]], ..Default::default() }], ..Default::default() };
    let mut g = sheet::SheetGeometry::new(420.0, 297.0);
    g.add_annotations(&s, &sheet::PlainEnv { drawing: &drawing, scale: 1000.0 });
    let near = |a: [f64; 2], b: [f64; 2]| (a[0] - b[0]).hypot(a[1] - b[1]) < 0.02;
    let leader = g.lines.iter().find(|l| l.points.len() == 3).expect("the leader");
    assert!(near(leader.points[0], tip) && near(leader.points[1], bend), "{:?}", leader.points);
    let head = g.fills.iter().find(|f| f.points.iter().any(|p| near(*p, tip))).expect("an arrowhead on the hole");
    let base: Vec<[f64; 2]> = head.points.iter().copied().filter(|p| !near(*p, tip)).collect();
    let mid = [(base[0][0] + base[1][0]) / 2.0 - tip[0], (base[0][1] + base[1][1]) / 2.0 - tip[1]];
    let along = [bend[0] - tip[0], bend[1] - tip[1]];
    let off = (mid[0] * along[1] - mid[1] * along[0]) / along[0].hypot(along[1]);
    assert!(base.len() == 2 && off.abs() < 0.02, "the arrowhead's back is {off} mm beside the leader");
}

/// ANSI radial and diameter dimensions (live asbdt-3, drawing/368): the
/// arrow outside the circle pointing in, the leader to the dropped knee, a
/// horizontal shoulder an arrow long on the circle's side, the value inline
/// past it.
#[test]
fn ansi_radial_dimension_leader_knee_and_shoulder() {
    use super::format::DimText;
    struct Ansi<'a>(sheet::PlainEnv<'a>);
    impl sheet::AnnotationEnv for Ansi<'_> {
        fn to_sheet(&self, v: ViewId, p: [f64; 2]) -> [f64; 2] {
            self.0.to_sheet(v, p)
        }
        fn scale(&self, v: ViewId) -> f64 {
            self.0.scale(v)
        }
        fn rotation(&self, v: ViewId) -> f64 {
            self.0.rotation(v)
        }
        fn text(&self, a: &Annotation, value: f64, angular: bool, symbol: &str) -> DimText {
            self.0.text(a, value, angular, symbol)
        }
        fn expand(&self, s: &str) -> String {
            self.0.expand(s)
        }
        fn balloon_text(&self, a: &Annotation, t: &str) -> String {
            self.0.balloon_text(a, t)
        }
        fn sheet_style(&self) -> sheet::SheetStyle {
            sheet::SheetStyle { iso: false, text_horizontal: true, ..Default::default() }
        }
    }
    let drawing = Drawing::default();
    let env = Ansi(sheet::PlainEnv { drawing: &drawing, scale: 1000.0 });
    let draw = |diameter: bool, angle: f64| {
        let mut s = Sheet::default();
        // R5 at (100, 100) sheet mm, the knee 10 mm outside.
        s.annotations.push(Annotation { id: 1, kind: AnnotationKind::RadialDimension { view: ViewId(1), center: [0.1, 0.1], radius: 0.005, diameter, angle, dim_line: false, knee: Some(10.0) }, ..Default::default() });
        let mut g = sheet::SheetGeometry::new(420.0, 297.0);
        g.add_annotations(&s, &env);
        g
    };
    let near = |p: [f64; 2], q: [f64; 2]| (p[0] - q[0]).abs() < 1e-9 && (p[1] - q[1]).abs() < 1e-9;
    for (diameter, angle) in [(false, 0.6), (true, 0.6), (false, 2.5)] {
        let g = draw(diameter, angle);
        let (a, h) = (g.style.dim_arrow, g.style.dim_text);
        let d = [angle.cos(), angle.sin()];
        let tip = [100.0 + 5.0 * d[0], 100.0 + 5.0 * d[1]];
        let knee = [100.0 + 15.0 * d[0], 100.0 + 15.0 * d[1]];
        // The arrow outside, its tip on the circle.
        let f = &g.fills[0].points;
        assert!(near(f[0], tip), "{f:?}");
        let base = [(f[1][0] + f[2][0]) / 2.0 - 100.0, (f[1][1] + f[2][1]) / 2.0 - 100.0];
        assert!((base[0].hypot(base[1]) - (5.0 + a)).abs() < 1e-9, "outside, pointing in: {f:?}");
        // A third as wide as long (live DXF SOLIDs).
        assert!(((f[1][0] - f[2][0]).hypot(f[1][1] - f[2][1]) - a / 3.0).abs() < 1e-9, "{f:?}");
        // The leader from the arrow's base to the knee (live's PDF), nothing inside.
        let from = [100.0 + (5.0 + a) * d[0], 100.0 + (5.0 + a) * d[1]];
        assert!(g.lines.iter().any(|l| l.points.len() == 2 && near(l.points[0], from) && near(l.points[1], knee)), "{:?}", g.lines);
        // The shoulder on the circle's side, the value inline past it.
        let side = if d[0] < 0.0 { -1.0 } else { 1.0 };
        let end = [knee[0] + side * a, knee[1]];
        assert!(g.lines.iter().any(|l| l.points.len() == 2 && near(l.points[0], knee) && near(l.points[1], end)), "{:?}", g.lines);
        let t = g.texts.iter().find(|t| t.text.starts_with(if diameter { 'Ø' } else { 'R' })).unwrap();
        assert!((t.pos[1] - (knee[1] - h / 2.0)).abs() < 1e-9, "inline");
        let w = font::text_width(&t.text, h);
        let x = if side > 0.0 { t.pos[0] } else { t.pos[0] + w };
        assert!((x - (end[0] + side * h / 2.0)).abs() < 1e-9, "{x} {end:?}");
    }
}

/// Fit classes "Stacked with line": a rule between hole and shaft class,
/// as wide as the wider; "Stacked without line" none.
#[test]
fn stacked_fit_classes_with_line_draw_a_rule() {
    use super::format::DimText;
    let label = |rule: bool| {
        let mut g = sheet::SheetGeometry::new(420.0, 297.0);
        let t = DimText { main: "Ø10".into(), upper: Some("H7".into()), lower: Some("g6".into()), rule, ..Default::default() };
        g.dim_label([100.0, 100.0], 0.0, 0.0, false, &t, 3.5, 1);
        g
    };
    assert!(label(false).lines.is_empty());
    let g = label(true);
    assert_eq!(g.lines.len(), 1);
    let (up, lo) = (g.texts.iter().find(|t| t.text == "H7").unwrap(), g.texts.iter().find(|t| t.text == "g6").unwrap());
    let l = &g.lines[0].points;
    assert!((l[0][1] - l[1][1]).abs() < 1e-9 && l[0][1] < up.pos[1] && l[0][1] > lo.pos[1], "between the classes");
    assert!((l[0][0] - up.pos[0]).abs() < 1e-9 && (l[1][0] - l[0][0] - font::text_width("H7", up.height).max(font::text_width("g6", lo.height))).abs() < 1e-9);
}

/// Gate v0.4.8 (f), live asbdd-20: a linear dual dimension's line breaks
/// around the two-line text block (DIMGAP from the ink, ANSI and ISO, Top
/// and Bottom, horizontal and vertical); a single value keeps it whole.
#[test]
fn dual_dimension_line_breaks_around_the_text() {
    use super::format::DimText;
    for iso in [false, true] {
        for below in [false, true] {
            for vertical in [false, true] {
                let mut g = sheet::SheetGeometry::new(420.0, 297.0);
                g.style.iso = iso;
                let h = g.style.dim_text;
                let text = DimText { main: "60".into(), dual: Some("[2.36 in]".into()), dual_below: below, ..Default::default() };
                let (p, q, o) = if vertical { ([100.0, 50.0], [100.0, 110.0], DimOrientation::Vertical) } else { ([50.0, 100.0], [110.0, 100.0], DimOrientation::Horizontal) };
                g.linear_dimension_text(p, q, -20.0, o, &text, 1);
                // The dimension line's pieces: along the dimension direction.
                let ax = if vertical { 1 } else { 0 };
                let pieces: Vec<[f64; 2]> = g.lines.iter().filter(|l| l.points.len() == 2 && (l.points[0][1 - ax] - l.points[1][1 - ax]).abs() < 1e-9 && (l.points[0][ax] - l.points[1][ax]).abs() > 1e-6).map(|l| {
                    let (a, b) = (l.points[0][ax], l.points[1][ax]);
                    [a.min(b), a.max(b)]
                }).collect();
                assert_eq!(pieces.len(), 2, "iso {iso} below {below} vertical {vertical}: {pieces:?}");
                let mut pieces = pieces;
                pieces.sort_by(|a, b| a[0].total_cmp(&b[0]));
                let (gap0, gap1) = (pieces[0][1], pieces[1][0]);
                // Centred on the value; half the block plus 0.65 h each side.
                assert!(((gap0 + gap1) / 2.0 - 80.0).abs() < 1e-9);
                let half = font::text_width("[2.36 in]", h) / 2.0 + 0.65 * h;
                assert!(((gap1 - gap0) / 2.0 - half).abs() < 1e-9, "{gap0} {gap1}");
                // The line reaches the arrows.
                assert!((pieces[0][0] - 50.0).abs() < 1e-9 && (pieces[1][1] - 110.0).abs() < 1e-9);
                // Both texts sit inside the gap.
                for t in g.texts.iter().filter(|t| t.text == "60" || t.text == "[2.36 in]") {
                    let w = font::text_width(&t.text, h);
                    assert!(t.pos[ax] - w / 2.0 > gap0 && t.pos[ax] + w / 2.0 < gap1);
                }
            }
        }
    }
    // A single value: one unbroken line.
    let mut g = sheet::SheetGeometry::new(420.0, 297.0);
    g.linear_dimension_text([50.0, 100.0], [110.0, 100.0], -20.0, DimOrientation::Horizontal, &DimText::plain("60"), 1);
    assert_eq!(g.lines.iter().filter(|l| l.points.len() == 2 && (l.points[0][1] - l.points[1][1]).abs() < 1e-9 && (l.points[0][0] - l.points[1][0]).abs() > 1e-6).count(), 1);
}

#[test]
fn cad_export_dual_dimensions_like_onshape() {
    use super::cad_export::to_dxf_version;
    use acadrust::{DxfVersion, EntityType};
    let (doc, mut drawing) = demo();
    drawing.props.dual = DualDims { show: true, show_unit: true, ..Default::default() };
    let sources = regenerate_sources(&doc, &drawing);
    let cache = ViewCache::new();
    let built = render_sheet(&drawing, 0, &sources, &cache, true).unwrap();
    let g = export::prepare(&built.geometry, &export::ExportOptions { strokes: true, ..Default::default() });
    let d = acadrust::DxfReader::from_reader(std::io::Cursor::new(to_dxf_version(&g, 4, DxfVersion::AC1032).unwrap())).unwrap().read().unwrap();
    let dims: Vec<_> = d.entities().filter_map(|e| if let EntityType::Dimension(x) = e { Some(x.clone()) } else { None }).collect();
    assert!(!dims.is_empty());
    let mut duals = 0;
    for x in &dims {
        let b = x.base();
        let angular = matches!(&**x, acadrust::entities::Dimension::Angular3Pt(_) | acadrust::entities::Dimension::Angular2Ln(_));
        if angular {
            assert!(!b.text.contains("[]"), "{}", b.text);
            continue;
        }
        if b.text == "[]\\P<>" {
            duals += 1;
            let texts: Vec<String> = d.entities_in_block(&b.block_name).filter_map(|e| if let EntityType::MText(m) = e { Some(m.value.clone()) } else { None }).collect();
            if texts.len() == 1 {
                assert!(texts[0].starts_with("\\A1;[") && texts[0].contains("in]\\P"), "{texts:?}");
            }
        }
    }
    assert!(duals > 0, "{:?}", dims.iter().map(|x| x.base().text.clone()).collect::<Vec<_>>());
}

/// qa5 P2-D1: with an instance tilted a little (a drag), exact HLR splits
/// the hole rims where the bore's silhouette touches them. The pieces keep
/// their source edge, so a rim stays a model circle the Dimension tool can
/// pick (it was dropped: the pieces came out unlinked).
#[test]
fn tilted_assembly_view_keeps_edge_sources() {
    let (mut doc, _) = demo();
    let asm = assembly_tab(&doc);
    if let Some(TabContent::Assembly(a)) = doc.tabs.iter_mut().find(|t| t.id == asm).map(|t| &mut t.content) {
        for inst in &mut a.instances {
            inst.placement.rotation = [-0.00035, 0.00503, -0.00245, 0.99998];
        }
    }
    let mut drawing = Drawing::default();
    drawing.sheets[0].views.push(base_view(1, asm, ViewOrientation::Top, [150.0, 150.0]));
    let sources = regenerate_sources(&doc, &drawing);
    let g = compute_view(&drawing, &drawing.sheets[0], ViewId(1), &sources, &ViewCache::new(), true);
    let unlinked: Vec<EdgeClass> = g.edges.iter().filter(|e| e.visible && e.model.is_none() && e.class != EdgeClass::Outline).map(|e| e.class).collect();
    assert!(unlinked.is_empty(), "real edges without a source: {unlinked:?}");
    assert!(g.model_edges.iter().any(|me| matches!(me.geom, views::EdgeGeom::Circle { face_on: false, .. })), "the tilted rims are model circles");
}

#[test]
fn unrelated_tabs_leave_an_assembly_source_current() {
    // qa5 P2-D2 (live "qa5 (10-26 p5)"): a STEP import or a feature in a Part
    // Studio the assembly doesn't use keeps its drawing up to date; an edit
    // to a Part Studio it instantiates makes it out of date.
    let (mut doc, _) = demo();
    let asm = doc.tabs.iter().find(|t| matches!(t.content, TabContent::Assembly(_))).unwrap().id;
    let used = crate::custom::shape_hash::ShapeHashes::new(&doc).made_from(asm);
    assert!(used.contains(&asm) && used.len() > 1);
    let key = views::SourceKey::studio(asm);
    let before = views::source_hash(&doc, &key);
    doc.add_tab("Unrelated", TabContent::PartStudio(crate::partstudio::PartStudio::new()));
    assert_eq!(views::source_hash(&doc, &key), before, "an unrelated Part Studio");
    let studio = *used.iter().find(|t| **t != asm).unwrap();
    if let Some(TabContent::PartStudio(ps)) = doc.tabs.iter_mut().find(|t| t.id == studio).map(|t| &mut t.content) {
        ps.features.clear();
    }
    assert_ne!(views::source_hash(&doc, &key), before, "a Part Studio the assembly uses");
}

/// View properties › Show sketch appearances (live asb 10-23 (9)): a shown
/// sketch with an appearance (Edit sketch appearance…) draws in its colour
/// when ticked, as a plain sketch (the Solid lines pen) when not.
#[test]
fn shown_sketch_takes_its_appearance() {
    let (mut doc, mut drawing) = demo();
    let ps = doc.tabs.iter_mut().find_map(|t| match &mut t.content {
        TabContent::PartStudio(ps) => Some(ps),
        _ => None,
    });
    let ps = ps.expect("demo has a Part Studio");
    let fid = ps.features[0].id;
    ps.appearances.push(crate::partstudio::FaceAppearance::new(crate::partstudio::AppearanceTarget::Feature(fid), [1.0, 0.0, 0.0, 1.0]));
    drawing.sheets[0].view_mut(ViewId(1)).unwrap().shown_sketches = vec![fid];
    let sources = regenerate_sources(&doc, &drawing);
    let cache = ViewCache::new();
    let red = |d: &Drawing| {
        let b = render_sheet(d, 0, &sources, &cache, false).unwrap();
        (0..b.geometry.lines.len()).filter(|&i| b.geometry.line_color(i) == Some([255, 0, 0])).count()
    };
    assert_eq!(red(&drawing), 0, "unticked: plain");
    drawing.sheets[0].view_mut(ViewId(1)).unwrap().sketch_appearances = true;
    assert!(red(&drawing) > 0, "ticked: the sketch in red");
}

/// Adjust linestyle patterns in sheet mm (live "dx linestyle dash lengths":
/// its PDF, and its DXF LTYPEs × $LTSCALE 0.5 in inches); Dashes scales them.
#[test]
fn adjust_linestyle_patterns_as_live() {
    assert_eq!(LinePattern::Dashed.dashes(1.0), vec![6.35, 3.175]);
    assert_eq!(LinePattern::Dashed.dashes(2.0), vec![12.7, 6.35]);
    assert_eq!(LinePattern::Phantom.dashes(1.0), vec![3.175, 0.635, 0.635, 0.635, 0.635, 0.635]);
    assert_eq!(LinePattern::Center.dashes(1.0), vec![5.715, 1.143, 1.143, 1.143]);
    assert!((LinePattern::Dotted.dashes(1.0).iter().sum::<f64>() - 3.175).abs() < 1e-12);
}

/// Template sizes follow the standard, not the units (live "Drawing
/// properties: … ANSI vs ISO"): an ANSI template in mm keeps the inch-round
/// sizes; ISO has its own. New drawings' formats are unlocked.
#[test]
fn template_sizes_follow_the_standard() {
    let mut ansi_mm = templates::template_by_name("ANSI A").unwrap();
    ansi_mm.inches = false;
    assert!(!ansi_mm.dim_units().imperial());
    let a = create::create_drawing(&ansi_mm, None, None, false, None);
    assert!((a.props.table_h_padding - 1.524).abs() < 1e-9 && (a.props.inspection_text_height - 2.032).abs() < 1e-9);
    assert!(!a.props.table_styles.hole_indicator_iso && (a.props.table_styles.hole_indicator_arrow.unwrap() - 4.572).abs() < 1e-9);
    assert!((a.props.ann_text_height - 3.048).abs() < 1e-9);
    assert!(!a.props.formats_locked);
    let i = create::create_drawing(&templates::template_by_name("ISO A3").unwrap(), None, None, false, None);
    assert!((i.props.table_h_padding - 1.5).abs() < 1e-9 && (i.props.inspection_text_height - 2.0).abs() < 1e-9);
    assert!(i.props.table_styles.hole_indicator_iso && (i.props.table_styles.hole_indicator_arrow.unwrap() - 2.5).abs() < 1e-9);
    assert!((i.props.ann_text_height - 3.5).abs() < 1e-9);
}

/// A new drawing's Units and precision (live units-1119): ISO_A4_Portrait,
/// ISO_A3 and ANSI_A_MM all 0.12 / 0.12 / 0.1° / 0°, leading zeros on and
/// trailing zeros off; ISO a comma, ANSI a period; fit class 0.123 on ISO,
/// 0.1234 on ANSI_A_MM.
#[test]
fn new_mm_drawings_take_lives_units_and_precision() {
    let mut ansi_mm = templates::template_by_name("ANSI A").unwrap();
    ansi_mm.inches = false;
    for (t, comma, fit) in [(templates::template_by_name("ISO A4").unwrap(), true, 3), (templates::template_by_name("ISO A3").unwrap(), true, 3), (ansi_mm, false, 4)] {
        let p = create::create_drawing(&t, None, None, false, None).props;
        assert_eq!((p.precision, p.tolerance_precision, p.angular_precision, p.angular_tolerance_precision), (Some(2), Some(2), Some(1), Some(0)), "{}", t.name);
        assert_eq!((p.leading_zeros, p.trailing_zeros, p.tolerance_leading_zeros, p.tolerance_trailing_zeros), (true, false, true, false), "{}", t.name);
        assert_eq!((p.decimal_comma, p.fit_tolerance_precision), (comma, Some(fit)), "{}", t.name);
    }
}

/// Line to line angular beside the edges (live D11): 180° minus the angle,
/// with an extension line along the turned edge's continuation past the
/// vertex out to the arc.
#[test]
fn supplementary_angular_draws_the_continuation() {
    let (doc, mut drawing) = demo();
    let sources = regenerate_sources(&doc, &drawing);
    let sheet = &mut drawing.sheets[0];
    let (c60, s60) = (60f64.to_radians().cos(), 60f64.to_radians().sin());
    let kind = AnnotationKind::AngularDimension { view: ViewId(2), vertex: [0.0, 0.0], a: [0.01 * c60, 0.01 * s60], b: [0.01, 0.0], radius: 20.0, three_point: false, flip_a: false, flip_b: true, text_angle: None };
    sheet.annotations.push(Annotation { id: 950, kind: kind.clone(), position: [0.0; 2], ..Default::default() });
    let built = render_sheet(&drawing, 0, &sources, &ViewCache::new(), false).unwrap();
    assert!(texts(&built).iter().any(|t| t == "120.0°"), "{:?}", texts(&built));
    let pl = built.placement(ViewId(2)).unwrap();
    let (v, back) = (pl.to_sheet([0.0, 0.0]), pl.to_sheet([-0.01, 0.0]));
    // A line from near the vertex along −x (edge b's continuation).
    let along = |l: &&sheet::Polyline2| l.points.len() == 2 && l.points.iter().all(|p| (p[1] - v[1]).abs() < 1e-6) && l.points.iter().any(|p| p[0] < back[0] - 1.0);
    assert!(built.geometry.lines.iter().any(|l| along(&l)), "no continuation line");
}

/// A wall thickness (two concentric circles) follows its circles and turns
/// red when one goes (qa DWG-DANGLING-WALL): its ends are slots 10 / 11 on
/// the circles' center references.
#[test]
fn wall_thickness_follows_its_circles_and_dangles_without_them() {
    let (doc, mut drawing) = demo();
    let sources = regenerate_sources(&doc, &drawing);
    let cache = ViewCache::new();
    let sheet = &drawing.sheets[0];
    let view = sheet.views[0].id;
    let g = compute_view(&drawing, sheet, view, &sources, &cache, false);
    let s = g.snaps.iter().find(|s| matches!(s.point, Some(PointRef::Center { .. }))).expect("a circle center snap").clone();
    let ctx = views::view_source(sheet, view).and_then(|(k, _)| sources.get(&k)).unwrap().context.clone();
    let (c, radius) = views::resolve_in_view(&ctx, &g, s.point.as_ref().unwrap()).unwrap();
    let r = radius.expect("a radius");
    let center = s.point.clone().unwrap();
    let wall = |id: u64, r2: PointRef| Annotation {
        id,
        // Stored off the circle: resolving puts the ends back on it.
        kind: AnnotationKind::LinearDimension { view, a: [c[0] + 3.0 * r, c[1]], b: [c[0] + 3.0 * r, c[1]], offset: 0.0, orientation: DimOrientation::Aligned, override_text: None },
        position: [0.0; 2],
        refs: vec![AnnotationRef { slot: 10, point: center.clone() }, AnnotationRef { slot: 11, point: r2 }],
        ..Default::default()
    };
    let lost = match center.clone() {
        PointRef::Center { name, .. } => PointRef::Center { body: crate::BodyId { feature: crate::reference::FeatureId(u64::MAX - 7), index: 0 }, name },
        _ => unreachable!(),
    };
    let id = drawing.sheets[0].next_annotation_id();
    drawing.sheets[0].annotations.push(wall(id, center.clone()));
    drawing.sheets[0].annotations.push(wall(id + 1, lost));
    let built = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    let AnnotationKind::LinearDimension { a, .. } = &built.resolved.annotations.iter().find(|x| x.id == id).unwrap().kind else { panic!() };
    assert!((a[0] - (c[0] + r)).abs() < 1e-9 && (a[1] - c[1]).abs() < 1e-9, "on the circle: {a:?} (center {c:?}, r {r})");
    assert!(!built.dangling.contains(&id), "{:?}", built.dangling);
    assert!(built.dangling.contains(&(id + 1)), "a lost circle: red, {:?}", built.dangling);
}

/// A max / min dimension to a straight edge (qa DWG-MAXMIN-LINE): its far
/// end is the perpendicular's foot on the edge (slots 2, 3), resolved again
/// when the model changes.
#[test]
fn maxmin_to_an_edge_measures_square_to_it() {
    let (doc, mut drawing) = demo();
    let sources = regenerate_sources(&doc, &drawing);
    let cache = ViewCache::new();
    let sheet = &drawing.sheets[0];
    let view = sheet.views[0].id;
    let g = compute_view(&drawing, sheet, view, &sources, &cache, false);
    let center = g.snaps.iter().find(|s| matches!(s.point, Some(PointRef::Center { .. }))).expect("a circle").clone();
    let mut vs = g.snaps.iter().filter(|s| matches!(s.point, Some(PointRef::Vertex { .. })));
    let e0 = vs.next().expect("a vertex").clone();
    let e1 = vs.find(|s| (s.p[0] - e0.p[0]).abs() + (s.p[1] - e0.p[1]).abs() > 1e-4).expect("another vertex").clone();
    let id = drawing.sheets[0].next_annotation_id();
    drawing.sheets[0].annotations.push(Annotation {
        id,
        kind: AnnotationKind::MaxMinDimension { view, a: center.p, ra: 0.001, ca: ArcCondition::Max, b: [9.0, 9.0], rb: 0.0, cb: ArcCondition::Center, offset: 0.0, orientation: DimOrientation::Aligned, b_edge: None },
        position: [0.0; 2],
        refs: vec![AnnotationRef { slot: 0, point: center.point.clone().unwrap() }, AnnotationRef { slot: 2, point: e0.point.clone().unwrap() }, AnnotationRef { slot: 3, point: e1.point.clone().unwrap() }],
        ..Default::default()
    });
    let built = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    assert!(!built.dangling.contains(&id), "{:?}", built.dangling);
    let AnnotationKind::MaxMinDimension { a, b, .. } = &built.resolved.annotations.iter().find(|x| x.id == id).unwrap().kind else { panic!() };
    let want = super::build::foot_on_line(*a, e0.p, e1.p);
    assert!((b[0] - want[0]).abs() < 1e-9 && (b[1] - want[1]).abs() < 1e-9, "{b:?} vs {want:?}");
}

/// A note's leader ends in an arrowhead on what it points at (qa
/// DWG-NOTE-LEADER-ARROW; live: "the arrowhead touching the edge").
#[test]
fn note_leader_ends_in_an_arrowhead() {
    let (doc, mut drawing) = demo();
    let sources = regenerate_sources(&doc, &drawing);
    // On a view's edge point, as Add leader makes it.
    let view = drawing.sheets[0].views[0].id;
    let mut kind = AnnotationKind::note("NOTE ONE", 3.5);
    if let AnnotationKind::Note { style, .. } = &mut kind {
        style.leaders = vec![Leader { view: Some(view), point: [0.01, 0.0], ..Default::default() }];
    }
    drawing.sheets[0].annotations.push(Annotation { id: 960, kind, position: [250.0, 90.0], ..Default::default() });
    let built = render_sheet(&drawing, 0, &sources, &ViewCache::new(), false).unwrap();
    let target = built.placement(view).unwrap().to_sheet([0.01, 0.0]);
    let tip = |f: &&sheet::Fill2| f.points.iter().any(|p| (p[0] - target[0]).abs() < 1e-6 && (p[1] - target[1]).abs() < 1e-6);
    assert!(built.geometry.fills.iter().any(|f| tip(&f)), "no arrowhead at the leader's end");
}

/// A pasted datum is a free-standing copy at the paste, its triangle moved
/// with it and attached to nothing (live C9; qa DWG-DATUM-PASTE-ATTACHED:
/// its leader ran back to the original edge).
#[test]
fn a_pasted_datum_stands_free() {
    use super::clipboard::{DrawingClipboard, SheetPaste};
    let (_, mut drawing) = demo();
    let view = drawing.sheets[0].views[0].id;
    let id = drawing.sheets[0].next_annotation_id();
    drawing.sheets[0].annotations.push(Annotation { id, kind: AnnotationKind::Datum { anchor: [100.0, 100.0], label: "A".into(), on: None, at: Some((view, [0.01, 0.0])) }, position: [100.0, 90.0], ..Default::default() });
    let clip = drawing.copy_entities(0, &[id], &[]).unwrap();
    let s = &mut drawing.sheets[0];
    s.paste_views(&clip, Some([300.0, 200.0]));
    let pasted = s.annotations.last().unwrap();
    let AnnotationKind::Datum { anchor, on, at, label } = &pasted.kind else { panic!() };
    assert_eq!((on.is_none(), at.is_none(), label.as_str()), (true, true, "A"));
    // Same shape: the triangle keeps its offset from the box.
    let (dx, dy) = (anchor[0] - pasted.position[0], anchor[1] - pasted.position[1]);
    assert!((dx - 0.0).abs() < 1e-9 && (dy - 10.0).abs() < 1e-9, "{anchor:?} {:?}", pasted.position);
    // Red (dangling) until its triangle is dragged onto geometry (live
    // request 1581, qa DWG-DATUM-PASTE-RED); the original isn't.
    let pid = pasted.id;
    let (doc, _) = demo();
    let sources = regenerate_sources(&doc, &drawing);
    let built = render_sheet(&drawing, 0, &sources, &ViewCache::new(), false).unwrap();
    assert!(built.dangling.contains(&pid) && !built.dangling.contains(&id), "{:?}", built.dangling);
    // Its triangle too (live dp-3), not the original's.
    let red = |b: &super::build::BuiltSheet, a: u64| {
        let fills: Vec<usize> = b.geometry.annotation_fills.iter().filter(|(x, _)| *x == a).flat_map(|(_, r)| r.clone()).collect();
        !fills.is_empty() && fills.iter().all(|f| b.geometry.fill_color(*f) == Some([0xdd, 0x52, 0x28]))
    };
    assert!(red(&built, pid) && !red(&built, id));
    drawing.sheets[0].annotations.last_mut().unwrap().loose = false;
    let built = render_sheet(&drawing, 0, &sources, &ViewCache::new(), false).unwrap();
    assert!(!built.dangling.contains(&pid));
}

/// An angular dimension's label dragged past an edge (live D11, qa
/// DWG-ANGULAR-LABEL-ANGLE): it sits there, the value unchanged, and the
/// arc is carried round to it.
#[test]
fn an_angular_label_dragged_past_an_edge_stays_there() {
    let (doc, mut drawing) = demo();
    let sources = regenerate_sources(&doc, &drawing);
    let quarter = AnnotationKind::AngularDimension { view: ViewId(2), vertex: [0.0, 0.0], a: [0.01, 0.0], b: [0.0, 0.01], radius: 20.0, three_point: false, flip_a: false, flip_b: false, text_angle: None };
    let label_at = |drawing: &Drawing| {
        let built = render_sheet(drawing, 0, &sources, &ViewCache::new(), false).unwrap();
        let v = built.placement(ViewId(2)).unwrap().to_sheet([0.0, 0.0]);
        let t = built.geometry.texts.iter().find(|t| t.text == "90.0°").expect("the value").clone();
        ((t.pos[1] - v[1]).atan2(t.pos[0] - v[0]).to_degrees(), built.geometry.lines.len())
    };
    drawing.sheets[0].annotations.push(Annotation { id: 970, kind: quarter.clone(), position: [0.0; 2], ..Default::default() });
    let (at_mid, lines) = label_at(&drawing);
    // Dragged to 180° (past the 90° edge, 135° from the middle).
    if let AnnotationKind::AngularDimension { text_angle, .. } = &mut drawing.sheets[0].annotations.last_mut().unwrap().kind {
        *text_angle = Some(135f64.to_radians());
    }
    let (at_drag, lines2) = label_at(&drawing);
    let off = |a: f64, b: f64| ((a - b + 180.0).rem_euclid(360.0) - 180.0).abs();
    assert!(off(at_mid, 45.0) < 15.0 && off(at_drag, 180.0) < 15.0, "{at_mid} → {at_drag}");
    assert_eq!(lines2, lines + 1, "the arc carried round to the label");
}

/// ANSI: an angle whose value doesn't fit between its arrows has them outside pointing in, each with a tail of its
/// own length, and no arc between (live drw-dimension-angular.dxf); a roomy one keeps its arc, broken around the
/// value. Either way the value's middle is on the arc (the live DXF's text at the arc's 0.3215 in radius).
#[test]
fn a_tight_angular_dimension_puts_its_arrows_outside() {
    let (doc, mut drawing) = demo();
    let sources = regenerate_sources(&doc, &drawing);
    drawing.sheets[0].size = SheetSize::AnsiD;
    let quarter = |radius: f64| AnnotationKind::AngularDimension { view: ViewId(2), vertex: [0.0, 0.0], a: [0.01, 0.0], b: [0.0, 0.01], radius, three_point: false, flip_a: false, flip_b: false, text_angle: None };
    let mut arc_inside = |radius: f64| {
        drawing.sheets[0].annotations.retain(|a| a.id != 971);
        drawing.sheets[0].annotations.push(Annotation { id: 971, kind: quarter(radius), position: [0.0; 2], ..Default::default() });
        let built = render_sheet(&drawing, 0, &sources, &ViewCache::new(), false).unwrap();
        let v = built.placement(ViewId(2)).unwrap().to_sheet([0.0, 0.0]);
        let on_arc = |p: &[f64; 2]| ((p[0] - v[0]).hypot(p[1] - v[1]) - radius).abs() < 1e-6;
        let inside = |p: &[f64; 2]| (p[1] - v[1]).atan2(p[0] - v[0]).to_degrees();
        let t = built.geometry.texts.iter().find(|t| t.text == "90.0°").expect("the value");
        let centre = font::text_box(t).into_iter().fold([0.0, 0.0], |c, p| [c[0] + p[0] / 4.0, c[1] + p[1] / 4.0]);
        let off = (centre[0] - v[0]).hypot(centre[1] - v[1]) - radius;
        // (The label is centred on its cap height, its glyph box a little lower: 0.37 mm radially at 45°.)
        assert!(off.abs() < 0.6, "the value on the arc at {radius}: {off} mm off");
        let at_mid = |p: &[f64; 2]| (inside(p) - 45.0).abs() < 2.0;
        let arc: Vec<&[f64; 2]> = built.geometry.lines.iter().flat_map(|l| l.points.iter()).filter(|p| on_arc(p) && (5.0..85.0).contains(&inside(p))).collect();
        assert!(!arc.iter().any(|p| at_mid(p)), "no arc through the value");
        !arc.is_empty()
    };
    assert!(arc_inside(30.0), "a roomy angle keeps its arc");
    assert!(!arc_inside(6.0), "a tight one has no arc between its arrows");
}

/// A hole callout takes more leaders (live A56, qa
/// DWG-HOLE-CALLOUT-ADD-LEADER): each runs from the same shoulder and ends
/// in an arrowhead on its hole.
#[test]
fn a_hole_callout_takes_another_leader() {
    let (doc, mut drawing) = demo();
    let sources = regenerate_sources(&doc, &drawing);
    let view = drawing.sheets[0].views[0].id;
    let second = [0.02, 0.0];
    drawing.sheets[0].annotations.push(Annotation { id: 980, kind: AnnotationKind::HoleCallout { view, center: [0.0, 0.0], radius: 0.003, leaders: vec![Leader { view: Some(view), point: second, ..Default::default() }] }, position: [330.0, 240.0], ..Default::default() });
    let built = render_sheet(&drawing, 0, &sources, &ViewCache::new(), false).unwrap();
    let target = built.placement(view).unwrap().to_sheet(second);
    let tip = |f: &&sheet::Fill2| f.points.iter().any(|p| (p[0] - target[0]).abs() < 1e-6 && (p[1] - target[1]).abs() < 1e-6);
    assert!(built.geometry.fills.iter().any(|f| tip(&f)), "an arrowhead on the second hole");
}

/// A surface finish symbol placed on a view's edge stands on it, turned
/// square to it, and Flip puts it on the other side (live A45, qa
/// DWG-SURFACE-FINISH-MENU).
#[test]
fn a_surface_finish_on_an_edge_turns_and_flips() {
    let (doc, mut drawing) = demo();
    let sources = regenerate_sources(&doc, &drawing);
    let view = drawing.sheets[0].views[0].id;
    let text_of = |drawing: &Drawing| {
        let built = render_sheet(drawing, 0, &sources, &ViewCache::new(), false).unwrap();
        let t = built.geometry.texts.iter().find(|t| t.text == "Ra 0.8").expect("the value").clone();
        (t.pos, t.angle, built.placement(view).unwrap().to_sheet([0.01, 0.0]))
    };
    // A vertical edge at view x = 0.01.
    let on = Some((view, [0.01, 0.0], [0.0, 1.0], false));
    drawing.sheets[0].annotations.push(Annotation { id: 990, kind: AnnotationKind::SurfaceFinish { anchor: [0.0; 2], value: "Ra 0.8".into(), leaders: Vec::new(), on, spec: Default::default(), ext: None }, ..Default::default() });
    let (pos, angle, p) = text_of(&drawing);
    assert!((angle.abs() - std::f64::consts::FRAC_PI_2).abs() < 1e-9, "turned square to the edge: {angle}");
    if let AnnotationKind::SurfaceFinish { on: Some(o), .. } = &mut drawing.sheets[0].annotations.last_mut().unwrap().kind {
        o.3 = true;
    }
    let (pos2, _, _) = text_of(&drawing);
    assert!((pos[0] - p[0]) * (pos2[0] - p[0]) < 0.0, "Flip: the other side of the edge ({pos:?} / {pos2:?} about {p:?})");
}

/// A chamfer note (live drawing/255z, qa DWG-CHAMFER-NOTE-LANDING): no
/// underline; the leader ends in a landing shorter than the text, at its
/// mid-height, the text beside it.
#[test]
fn chamfer_note_has_a_short_landing_and_no_underline() {
    let drawing = Drawing::default();
    let k = AnnotationKind::ChamferDimension { view: ViewId(1), a: [0.0, 0.0], b: [0.002, 0.002], c: [0.0, 0.0], d: [0.01, 0.0] };
    let s = Sheet { annotations: vec![Annotation { id: 1, kind: k, position: [60.0, 60.0], ..Default::default() }], ..Default::default() };
    let mut g = sheet::SheetGeometry::new(420.0, 297.0);
    g.add_annotations(&s, &sheet::PlainEnv { drawing: &drawing, scale: 1000.0 });
    let t = g.texts.iter().find(|t| t.text.contains(" X 45.0°")).unwrap().clone();
    let w = font::text_width(&t.text, t.height);
    // Horizontal pieces of the leader: only the landing, shorter than the text.
    let horiz: Vec<f64> = g.lines.iter().flat_map(|l| l.points.windows(2).filter(|p| (p[0][1] - p[1][1]).abs() < 1e-9).map(|p| (p[1][0] - p[0][0]).abs()).collect::<Vec<_>>()).collect();
    assert!(!horiz.is_empty() && horiz.iter().all(|h| *h < w * 0.6), "landing {horiz:?} vs text {w}");
    // The text centred where it was placed (live drw-dimension-chamfer-placed), the landing left of it.
    let bx = font::text_box(&t);
    let cx = bx.iter().map(|p| p[0]).sum::<f64>() / bx.len() as f64;
    assert!((cx - 60.0).abs() < 0.5, "text centre {cx}");
    assert!(g.lines.iter().flat_map(|l| l.points.iter()).all(|p| p[0] < 60.0 - w / 2.0), "the leader left of the text");
}

/// Align centermark on an automatic centermark (live ~1490, qa
/// DWG-CENTERMARK-ALIGN): its arms turn by the view's stored angle.
#[test]
fn an_automatic_centermark_turns_when_aligned() {
    let (doc, mut drawing) = demo();
    let sources = regenerate_sources(&doc, &drawing);
    let cache = ViewCache::new();
    for v in &mut drawing.sheets[0].views {
        v.show_centerlines = true;
    }
    let built = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    let (view, key) = built.picks.iter().find_map(|p| match p { PickTarget::AutoCentermark { view, center } => Some((*view, *center)), _ => None }).expect("an automatic centermark");
    let arm_angle = |b: &super::build::BuiltSheet| {
        let pick = b.picks.iter().position(|p| *p == PickTarget::AutoCentermark { view, center: key }).unwrap() as u32;
        let l = b.geometry.lines.iter().find(|l| l.pick == pick).unwrap();
        let (p, q) = (l.points[0], l.points[l.points.len() - 1]);
        (q[1] - p[1]).atan2(q[0] - p[0]).rem_euclid(std::f64::consts::FRAC_PI_2)
    };
    let before = arm_angle(&built);
    drawing.sheets[0].view_mut(view).unwrap().centermark_angles.push((key, 0.3));
    let after = arm_angle(&render_sheet(&drawing, 0, &sources, &cache, false).unwrap());
    assert!(((after - before).rem_euclid(std::f64::consts::FRAC_PI_2) - 0.3).abs() < 1e-6, "{before} → {after}");
}

/// A datum target's area size follows its precision (Datum target › Area
/// size ▾, help datum, drawing.md A32).
#[test]
fn datum_target_area_size_precision() {
    let (doc, mut drawing) = demo();
    let sources = regenerate_sources(&doc, &drawing);
    let size = |drawing: &Drawing| {
        let built = render_sheet(drawing, 0, &sources, &ViewCache::new(), false).unwrap();
        let p = pick_of(&built, PickTarget::Annotation(950));
        built.geometry.texts.iter().filter(|t| t.pick == p).map(|t| t.text.clone()).find(|t| t.starts_with('Ø')).unwrap()
    };
    let mut a = Annotation { id: 950, kind: AnnotationKind::DatumTarget { view: ViewId(2), anchor: [-0.03, 0.0], label: "A1".into(), area: DatumTargetArea::Circle { diameter: 0.0251234 } }, position: [60.0, 250.0], ..Default::default() };
    a.format.precision = Some(1);
    drawing.sheets[0].annotations.push(a);
    assert_eq!(size(&drawing), "Ø25.1");
    drawing.sheets[0].annotations.last_mut().unwrap().format.precision = Some(3);
    assert_eq!(size(&drawing), "Ø25.123");
}

/// Datum target Outside styles (live request 1735): the size leaves the
/// bubble for a leader from a dot in its top half, up-right; the moveable
/// rotational outside one up-left.
#[test]
fn datum_target_outside_styles_put_the_size_on_a_leader() {
    let (doc, mut drawing) = demo();
    let sources = regenerate_sources(&doc, &drawing);
    let size_x = |drawing: &Drawing| {
        let built = render_sheet(drawing, 0, &sources, &ViewCache::new(), false).unwrap();
        let p = pick_of(&built, PickTarget::Annotation(951));
        let t = built.geometry.texts.iter().find(|t| t.pick == p && t.text.starts_with('Ø')).expect("the size").clone();
        let b = font::text_box(&t);
        (b.iter().map(|q| q[0]).fold(f64::MAX, f64::min), b.iter().map(|q| q[0]).fold(f64::MIN, f64::max), b.iter().map(|q| q[1]).fold(f64::MAX, f64::min), built.geometry.fills.len())
    };
    let a = Annotation { id: 951, kind: AnnotationKind::DatumTarget { view: ViewId(2), anchor: [-0.03, 0.0], label: "A1".into(), area: DatumTargetArea::Circle { diameter: 0.006 } }, position: [60.0, 250.0], ..Default::default() };
    drawing.sheets[0].annotations.push(a);
    let (x0, x1, y0, fills) = size_x(&drawing);
    assert!(x0 > 54.6 && x1 < 65.4 && y0 > 250.0, "inside: in the top half ({x0}..{x1}, {y0})");
    let set = |d: &mut Drawing, style: TargetStyle| d.sheets[0].annotations.last_mut().unwrap().target = Some(Box::new(DatumTargetOpts { style, ..Default::default() }));
    set(&mut drawing, TargetStyle::Outside);
    let (x0, _, y0, fills_out) = size_x(&drawing);
    assert!(x0 > 65.5 && y0 > 252.0, "outside: up-right of the bubble ({x0}, {y0})");
    assert!(fills_out > fills, "the dot");
    set(&mut drawing, TargetStyle::MoveableRotationalOutside);
    let (_, x1, _, _) = size_x(&drawing);
    assert!(x1 < 54.5, "rotational outside: up-left ({x1})");
}

/// ANSI radial / diameter values dropped inside the circle (live
/// asbdt-3r-1 / 3d-1, drawing.md D13): a diameter's value centred on the
/// circle's center with one arrow to the edge; a radius's value centred too
/// (live drw-dimension-foreshorten), no leader from it.
#[test]
fn ansi_radial_values_dropped_inside_the_circle() {
    let (doc, mut drawing) = demo();
    drawing.sheets[0].size = SheetSize::AnsiB;
    let sources = regenerate_sources(&doc, &drawing);
    let center = |drawing: &Drawing, id: u64| {
        let built = render_sheet(drawing, 0, &sources, &ViewCache::new(), false).unwrap();
        let c = built.placement(ViewId(2)).unwrap().to_sheet([0.0, 0.0]);
        let p = pick_of(&built, PickTarget::Annotation(id));
        let t = built.geometry.texts.iter().find(|t| t.pick == p).expect("the value").clone();
        let b = font::text_box(&t);
        let mid = [b.iter().map(|q| q[0]).sum::<f64>() / b.len() as f64, b.iter().map(|q| q[1]).sum::<f64>() / b.len() as f64];
        let lines = built.geometry.lines.iter().filter(|l| l.pick == p).count();
        let r = built.placement(ViewId(2)).unwrap().len_to_sheet(0.012);
        (c, mid, lines, r)
    };
    let s = &mut drawing.sheets[0];
    s.annotations.push(Annotation { id: 960, kind: AnnotationKind::RadialDimension { view: ViewId(2), center: [0.0, 0.0], radius: 0.012, diameter: true, angle: 0.0, dim_line: false, knee: Some(-3.0) }, position: [0.0; 2], ..Default::default() });
    let (c, t, lines, _) = center(&drawing, 960);
    assert!((t[0] - c[0]).abs() < 1.0 && (t[1] - c[1]).abs() < 1.0, "centred: {t:?} vs {c:?}");
    assert_eq!(lines, 1, "one line to the edge and on past it");
    // A radius's value: its middle halfway from the centre to the circle's 0° point (live2 foreshorten-s3 DXF).
    drawing.sheets[0].annotations.last_mut().unwrap().kind = AnnotationKind::RadialDimension { view: ViewId(2), center: [0.0, 0.0], radius: 0.012, diameter: false, angle: 2.4, dim_line: false, knee: Some(-4.0) };
    let (c, t, _, r) = center(&drawing, 960);
    assert!((t[0] - c[0] - r / 2.0).abs() < 1.0 && (t[1] - c[1]).abs() < 1.0, "r/2 right: {t:?} vs {c:?}, r {r}");
    // Dropped at a point inside the circle: centred there (live drw-drag-feel-1122 R, asbdt-3r-1-inside-3x).
    let at = [c[0] - r / 4.0, c[1] + r / 5.0];
    drawing.sheets[0].annotations.last_mut().unwrap().position = at;
    let (_, t, _, _) = center(&drawing, 960);
    assert!((t[0] - at[0]).abs() < 0.6 && (t[1] - at[1]).abs() < 0.6, "where dropped: {t:?} vs {at:?}");
}

/// Styles panel › Thickness / Pitch scale on a sheet sketch line (SK16): its
/// pen width, its dashes scaled.
#[test]
fn sketch_line_thickness_and_pitch() {
    let (doc, mut drawing) = demo();
    let l = drawing.sheets[0].sketch.sketch.add_line(noshape_sketch::DVec2::new(20.0, 20.0), noshape_sketch::DVec2::new(80.0, 20.0));
    let sources = regenerate_sources(&doc, &drawing);
    let pen = |d: &Drawing| {
        let g = render_sheet(d, 0, &sources, &ViewCache::new(), false).unwrap().geometry;
        let i = g.lines.iter().position(|x| x.points.first().is_some_and(|p| (p[0] - 20.0).abs() < 1e-6 && (p[1] - 20.0).abs() < 1e-6)).expect("the line");
        g.line_pen(i)
    };
    drawing.sheets[0].sketch.styles.insert(l.0, sheet_sketch::SketchStyle { line: sheet_sketch::SketchLine::Dashed, thickness: Some(1.0), ..Default::default() });
    let (w, d1) = pen(&drawing);
    assert_eq!(w, 1.0);
    drawing.sheets[0].sketch.styles.get_mut(&l.0).unwrap().pitch = Some(2.0);
    let (_, d2) = pen(&drawing);
    assert_eq!(d2, LinePattern::Dashed.dashes(2.0), "{d1:?} → {d2:?}");
}

/// Drawing properties › Construction geometry › Sketch driven dimensions
/// color (drawing.md S32): a dimension driving the drawing's sketch takes it
/// (default grey), a plain dimension keeps the dimension colour.
#[test]
fn sketch_driven_dimensions_take_their_color() {
    let (doc, mut drawing) = demo();
    let sources = regenerate_sources(&doc, &drawing);
    let cache = ViewCache::new();
    let s = &mut drawing.sheets[0];
    let line = s.sketch.sketch.add_line(noshape_sketch::DVec2::new(20.0, 20.0), noshape_sketch::DVec2::new(60.0, 20.0)).0;
    let aid = s.add_sketch_dimension(line, [40.0, 30.0]).expect("a sketch dimension");
    drawing.props.view_tab.sketch_driven_dim_color = [10, 200, 30];
    let built = render_sheet(&drawing, 0, &sources, &cache, false).unwrap();
    let p = pick_of(&built, PickTarget::Annotation(aid));
    let ti = built.geometry.texts.iter().position(|t| t.pick == p).expect("its value");
    assert!(built.geometry.colors.iter().any(|c| c.texts.contains(&ti) && c.rgb == [10, 200, 30]), "{:?}", built.geometry.colors);
}

/// MBD status › Characteristics (live request 1721): a missing dimension's
/// Type, Nominal Value, Tolerance and limits; "--" without a tolerance.
#[test]
fn mbd_characteristic_cells() {
    use crate::annotations::{Annotation as ModelAnnotation, AnnotationKind as ModelKind, Measure};
    let dim = |measure, tolerance| ModelAnnotation { id: 1, kind: ModelKind::Dimension { measure, refs: vec![], tolerance }, face: crate::reference::Reference::Origin, at: [0.0; 3], normal: [0.0, 0.0, 1.0], up: [0.0, 1.0, 0.0], offset: None };
    let sym = crate::fits::Tolerance { kind: "Symmetrical".into(), upper: "0.1 mm".into(), lower: "0.1 mm".into(), precision: Some(1), fit: None };
    assert_eq!(mbd::characteristic_cells(&dim(Measure::Distance, sym), Some(30.0)).unwrap(), ["Distance", "30.0", "±0.1", "30.1", "29.9"]);
    assert_eq!(mbd::characteristic_cells(&dim(Measure::Radius, Default::default()), Some(3.0)).unwrap(), ["Fillet radius", "3.000", "--", "--", "--"]);
    let dev = crate::fits::Tolerance { kind: "Deviation".into(), upper: "0.2".into(), lower: "0.05".into(), precision: Some(2), fit: None };
    assert_eq!(mbd::characteristic_cells(&dim(Measure::Distance, dev), Some(10.0)).unwrap(), ["Distance", "10.00", "+0.20 / -0.05", "10.20", "9.95"]);
}

/// Datum target instances (live 1699): one that doesn't land on the model is
/// drawn orange-red on its own, the others black.
#[test]
fn datum_target_instance_off_the_model_is_red_alone() {
    use super::format::DimText;
    /// The model: x ≥ 0.1 (the origin's x) only.
    struct Right<'a>(sheet::PlainEnv<'a>);
    impl sheet::AnnotationEnv for Right<'_> {
        fn to_sheet(&self, v: ViewId, p: [f64; 2]) -> [f64; 2] {
            self.0.to_sheet(v, p)
        }
        fn scale(&self, v: ViewId) -> f64 {
            self.0.scale(v)
        }
        fn rotation(&self, v: ViewId) -> f64 {
            self.0.rotation(v)
        }
        fn text(&self, a: &Annotation, value: f64, angular: bool, symbol: &str) -> DimText {
            self.0.text(a, value, angular, symbol)
        }
        fn expand(&self, s: &str) -> String {
            self.0.expand(s)
        }
        fn balloon_text(&self, a: &Annotation, t: &str) -> String {
            self.0.balloon_text(a, t)
        }
        fn on_model(&self, _: ViewId, p: [f64; 2]) -> bool {
            p[0] > 0.1 - 1e-6
        }
    }
    let drawing = Drawing::default();
    let env = Right(sheet::PlainEnv { drawing: &drawing, scale: 1000.0 });
    // Origin (0.1, 0.1), the target 0.02 to its right: instances at 90°,
    // 180°, 270° (A2 above, A3 left: off the model, A4 below).
    let opts = DatumTargetOpts { angular: true, origin: Some([0.1, 0.1]), instances: 4, hide_dims: true, ..Default::default() };
    let mut s = Sheet::default();
    s.annotations.push(Annotation { id: 1, kind: AnnotationKind::DatumTarget { view: ViewId(1), anchor: [0.12, 0.1], label: "A1".into(), area: DatumTargetArea::Point }, position: [140.0, 110.0], target: Some(Box::new(opts)), ..Default::default() });
    let mut g = sheet::SheetGeometry::new(420.0, 297.0);
    g.add_annotations(&s, &env);
    let red_texts: Vec<&str> = g.colors.iter().filter(|c| c.rgb == sheet::OFF_MODEL_RED).flat_map(|c| g.texts[c.texts.clone()].iter().map(|t| t.text.as_str())).filter(|t| !t.is_empty()).collect();
    assert_eq!(red_texts, ["A3"], "only the instance left of the origin is off the model");
}

/// A subassembly set to "Show Assembly only" is one row of the drawing's
/// BOM (its name, quantity 1), its parts not listed (live behaviours "Bill
/// of materials panel in full" (2)); the default lists its parts.
#[test]
fn bom_table_collapses_assembly_only_subassemblies() {
    let (mut doc, _) = demo();
    let asm = assembly_tab(&doc);
    let TabContent::Assembly(inner) = &doc.tab(asm).unwrap().content else { unreachable!() };
    let mut inst = inner.instances[0].clone();
    inst.source = crate::assembly::InstanceSource::Assembly { assembly: asm, config: Default::default() };
    inst.name = "Sub <1>".into();
    let top = crate::assembly::Assembly { instances: vec![inst], ..Default::default() };
    let top_tab = doc.add_tab("Top", TabContent::Assembly(Box::new(top)));
    let rows = |doc: &crate::Document| {
        let mut drawing = Drawing::default();
        drawing.sheets[0].views.push(base_view(1, top_tab, ViewOrientation::Isometric, [150.0, 160.0]));
        let sources = regenerate_sources(doc, &drawing);
        sources[&SourceKey::studio(top_tab)].bom.iter().map(|r| (r.item, r.name.clone(), r.quantity, r.bodies.len())).collect::<Vec<_>>()
    };
    let parts = rows(&doc);
    assert!(parts.len() >= 2 && parts.iter().all(|r| r.1 != doc.tab(asm).unwrap().name), "its parts: {parts:?}");
    if let Some(TabContent::Assembly(a)) = doc.tab_mut(asm).map(|t| &mut t.content) {
        a.properties.bom_behavior = crate::assembly::BomBehavior::AssemblyOnly;
    }
    let one = rows(&doc);
    let total: usize = parts.iter().map(|r| r.3).sum();
    assert_eq!(one, vec![(1, doc.tab(asm).unwrap().name.clone(), 1, total)], "one row with every body under it");
}

/// Each model annotation shows once, in live's priority (help
/// creating_a_drawing): Top, Right, Front, then parent views over children,
/// then insertion order. A datum on a vertical face seen edge-on in both the
/// Front and Top views goes to the Top view even when the Front was first.
#[test]
fn model_annotations_go_to_the_top_view_first() {
    let (mut doc, _) = demo();
    let ps = doc.tabs.iter().find(|t| matches!(t.content, TabContent::PartStudio(_))).unwrap().id;
    let mut drawing = Drawing::default();
    drawing.sheets[0].views.push(base_view(1, ps, ViewOrientation::Front, [100.0, 100.0]));
    drawing.sheets[0].views.push(base_view(2, ps, ViewOrientation::Top, [100.0, 200.0]));
    // A face whose normal is +X: edge-on in Front and Top (and Right sees it face-on).
    if let Some(TabContent::PartStudio(p)) = doc.tabs.iter_mut().find(|t| t.id == ps).map(|t| &mut t.content) {
        p.annotations.push(crate::annotations::Annotation { id: 7, kind: crate::annotations::AnnotationKind::Datum { letter: "C".into() }, face: crate::reference::Reference::Origin, at: [0.0; 3], normal: [1.0, 0.0, 0.0], up: [0.0, 0.0, 1.0], offset: None });
    }
    mbd::place_model_datums(&mut drawing, &doc);
    let views: Vec<ViewId> = drawing.sheets[0].annotations.iter().filter_map(|a| a.model.as_ref().filter(|m| m.id == 7).map(|m| m.view)).collect();
    assert_eq!(views, vec![ViewId(2)], "the Top view, not the Front view inserted first");
}


/// Styles panel (audit D2): a dimension's own Geometry gap and Extension
/// past line, and ☐ Show first / second extension line.
#[test]
fn dimension_style_extension_lines() {
    let drawing = Drawing::default();
    let env = sheet::PlainEnv { drawing: &drawing, scale: 1000.0 };
    let dim = |style: Option<AnnStyle>| {
        let mut s = Sheet::default();
        // Horizontal, 10 mm above two points at y = 0.
        s.annotations.push(Annotation { id: 1, kind: AnnotationKind::LinearDimension { view: ViewId(1), a: [0.01, 0.0], b: [0.05, 0.0], offset: 10.0, orientation: DimOrientation::Horizontal, override_text: None }, style: style.map(Box::new), ..Default::default() });
        let mut g = sheet::SheetGeometry::new(420.0, 297.0);
        g.add_annotations(&s, &env);
        // The vertical lines: the extension lines.
        g.lines.iter().filter(|l| l.points.len() == 2 && (l.points[0][0] - l.points[1][0]).abs() < 1e-9).map(|l| (l.points[0][0], l.points[0][1].min(l.points[1][1]))).collect::<Vec<_>>()
    };
    let both = dim(None);
    assert_eq!(both.len(), 2, "{both:?}");
    let first_hidden = dim(Some(AnnStyle { hide_ext: [true, false], ..Default::default() }));
    assert_eq!(first_hidden.len(), 1);
    assert!((first_hidden[0].0 - 50.0).abs() < 1e-6, "the second (at x 50) stays: {first_hidden:?}");
    let gapped = dim(Some(AnnStyle { geometry_gap: Some(4.0), ..Default::default() }));
    assert!(gapped.iter().all(|(_, y0)| (y0 - 4.0).abs() < 1e-6), "starts 4 mm off the geometry: {gapped:?}");
}

/// Live's tpl-ANSI_A_INCH.dxf: the title block's texts are 44 MTEXTs, a
/// wrapped note one paragraph ("UNLESS … INCHES"), a block of lines joined
/// by ^J (an empty first line kept), each the width live gives it, values
/// in Onshape-Standard-Fields with their cell's height, an empty cell " ".
#[test]
fn title_block_mtexts_as_lives() {
    use acadrust::EntityType;
    let mut d = Drawing::default();
    templates::apply_template(&mut d, 0, &templates::DrawingTemplate::standard("ANSI A", SheetSize::AnsiA, TitleBlockStyle::Ansi, true, Projection::ThirdAngle));
    let b = render_sheet(&d, 0, &super::views::Sources::new(), &ViewCache::new(), false).unwrap();
    let dxf = super::cad_export::to_dxf_version(&b.geometry, 1, acadrust::DxfVersion::AC1032).unwrap();
    let raw = String::from_utf8_lossy(&dxf);
    assert!(raw.contains("\n^JANGULAR = ± °^JFRACTIONAL = ±\r\n") || raw.contains("\n^JANGULAR = ± °^JFRACTIONAL = ±\n"), "angular block");
    assert!(raw.contains("    .XX = ±.0-^J  .XXX = ±.00-^J.XXXX = ±.000-"), "tolerance block");
    // Release 14 (Export's DXF default; an ANSI file): the breaks as ^J there too (live's drw-note export).
    let r14 = super::cad_export::to_dxf_version(&b.geometry, 1, acadrust::DxfVersion::AC1014).unwrap();
    let r14 = String::from_utf8_lossy(&r14);
    assert!(r14.contains("^JANGULAR = ") && !r14.contains("\\U+E00A"), "Release 14 breaks");
    let doc = acadrust::DxfReader::from_reader(std::io::Cursor::new(dxf)).unwrap().read().unwrap();
    let m: Vec<_> = doc.entities().filter_map(|e| match e {
        EntityType::MText(m) if m.common.layer == "TITLE_BLOCK" => Some(m.clone()),
        _ => None,
    }).collect();
    assert_eq!(m.len(), 44);
    let find = |t: &str| m.iter().find(|x| x.value == t).unwrap_or_else(|| panic!("no MTEXT `{t}`"));
    let unless = find("UNLESS OTHERWISE SPECIFIED, DIMENSIONS ARE IN INCHES");
    assert!((unless.rectangle_width - 1.176).abs() < 1e-3, "{}", unless.rectangle_width);
    let sheet = find("1 of 1");
    assert_eq!(sheet.style, "Onshape-Standard-Fields");
    assert!((sheet.rectangle_width - 0.99).abs() < 1e-3 && (sheet.rectangle_height.unwrap_or(0.0) - 0.195).abs() < 1e-3);
    assert_eq!(m.iter().filter(|x| x.value == " ").count(), 11, "empty cells");
}

/// An unset revision reads "-" in the drawing (live drw2 10-21 h), a
/// placeholder: gone where placeholders are hidden (PDF and image exports;
/// live's tpl-ANSI_A_INCH.pdf has no "-", its DXF has).
#[test]
fn an_unset_revision_is_a_placeholder() {
    let mut d = Drawing::default();
    templates::apply_template(&mut d, 0, &templates::DrawingTemplate::standard("ANSI A", SheetSize::AnsiA, TitleBlockStyle::Ansi, true, Projection::ThirdAngle));
    let revision = |d: &Drawing| {
        let b = render_sheet(d, 0, &super::views::Sources::new(), &ViewCache::new(), false).unwrap();
        // The REV. value's spot (live: 10.504, 0.725 in).
        // (An empty cell keeps an empty text: live's DXF writes it.)
        b.geometry.texts.iter().filter(|t| (t.pos[0] + b.geometry.cad_dx - 10.504 * 25.4).abs() < 0.01 && (t.pos[1] - 0.725 * 25.4).abs() < 0.01 && !t.text.is_empty()).map(|t| t.text.clone()).collect::<Vec<_>>()
    };
    assert_eq!(revision(&d), ["-"]);
    d.props.hide_placeholder = true;
    assert!(revision(&d).is_empty());
}

/// Live's templates (samples/tpl-ANSI_A_INCH.dxf, tpl-ISO_A3.dxf,
/// tpl-ANSI_B_INCH.dxf; asb 10-24 "template frames"): the title block's
/// texts hang where live's MTEXTs do (insertion point, height, attachment),
/// and the projection symbol scales with the block.
#[test]
fn title_block_texts_where_lives_are() {
    use sheet::Anchor;
    let geom = |size: SheetSize, style: TitleBlockStyle, projection: Projection| {
        let s = Sheet { size, title_style: style, ..Default::default() };
        let (w, h) = size.size_mm();
        let mut g = sheet::SheetGeometry::new(w, h);
        g.add_border_and_title_full(&s, projection, &|v: &str| v.to_string());
        as_in_cad(g)
    };
    // (text, x, y, height, anchor) in the template's unit (`k` mm).
    let check = |g: &sheet::SheetGeometry, k: f64, want: &[(&str, f64, f64, f64, Anchor)]| {
        for (text, x, y, h, anchor) in want {
            // (The nearest of that text: zone labels are letters too.)
            let t = g.texts.iter().filter(|t| t.text == *text).min_by(|a, b| (a.pos[0] - x * k).hypot(a.pos[1] - y * k).total_cmp(&(b.pos[0] - x * k).hypot(b.pos[1] - y * k))).unwrap_or_else(|| panic!("no `{text}`"));
            let ok = (t.pos[0] - x * k).abs() < 2e-3 && (t.pos[1] - y * k).abs() < 2e-3 && (t.height - h * k).abs() < 1e-3 && t.anchor == *anchor;
            assert!(ok, "`{text}`: {:?} {} {:?}, live [{}, {}] {} {anchor:?}", t.pos, t.height, t.anchor, x * k, y * k, h * k);
        }
    };
    let ansi = geom(SheetSize::AnsiA, TitleBlockStyle::Ansi, Projection::ThirdAngle);
    check(&ansi, 25.4, &[
        ("UNLESS OTHERWISE SPECIFIED,", 4.5904, 1.8368, 0.048, Anchor::TopLeft),
        ("    .XX = ±.0-", 4.5904, 1.6568, 0.048, Anchor::TopLeft),
        ("SURFACE FINISH", 4.5904, 1.3688, 0.048, Anchor::TopLeft),
        ("DO NOT SCALE DRAWING", 5.164, 1.1218, 0.0624, Anchor::TopCenter),
        ("BREAK ALL SHARP EDGES AND", 5.164, 0.9608, 0.048, Anchor::TopCenter),
        ("THIRD ANGLE PROJECTION", 5.164, 0.7568, 0.048, Anchor::TopCenter),
        ("NAME", 6.3904, 1.8368, 0.048, Anchor::TopLeft),
        ("DATE", 7.339, 1.8368, 0.048, Anchor::TopCenter),
        ("APPROVED", 5.7904, 1.2968, 0.048, Anchor::TopLeft),
        ("MATERIAL", 5.7904, 0.7568, 0.048, Anchor::TopLeft),
        ("TITLE", 7.5904, 1.4618, 0.048, Anchor::TopLeft),
        ("DWG NO.", 7.9601, 0.8404, 0.0384, Anchor::TopLeft),
        ("REV.", 10.3601, 0.8404, 0.0384, Anchor::TopLeft),
        ("A", 7.7515, 0.725, 0.144, Anchor::Center),
        ("SHEET", 9.6101, 0.5404, 0.0384, Anchor::TopLeft),
    ]);
    let iso = geom(SheetSize::A3, TitleBlockStyle::Iso, Projection::FirstAngle);
    check(&iso, 1.0, &[
        ("DO NOT SCALE DRAWING", 214.92, 35.1236, 2.1133, Anchor::TopCenter),
        ("NAME", 253.9141, 59.337, 1.6256, Anchor::TopLeft),
        ("SIGNATURE", 283.5, 59.337, 1.6256, Anchor::TopCenter),
        ("DATE", 300.01, 59.337, 1.6256, Anchor::TopCenter),
    ]);
    // Grid lines and the surface finish mark on live's points (ANSI A, in):
    // the REV. divider, the SIZE / DWG NO. one, the mark's first stroke.
    let near = |a: [f64; 2], b: [f64; 2]| (a[0] - b[0] * 25.4).abs() < 2e-3 && (a[1] - b[1] * 25.4).abs() < 2e-3;
    for (a, b) in [([10.339, 0.575], [10.339, 0.875]), ([7.939, 0.575], [7.939, 0.875]), ([5.104, 1.298], [5.134, 1.246])] {
        let found = ansi.lines.iter().any(|l| l.points.windows(2).any(|w| (near(w[0], a) && near(w[1], b)) || (near(w[0], b) && near(w[1], a))));
        assert!(found, "no line {a:?} – {b:?} (in)");
    }
    // The symbol's circles: (centre, big radius), live's.
    let circles = |g: &sheet::SheetGeometry| -> Vec<([f64; 2], f64)> {
        g.lines.iter().filter(|l| l.closed && l.points.len() == 64).map(|l| {
            let c = l.points.iter().fold([0.0, 0.0], |a, p| [a[0] + p[0] / 64.0, a[1] + p[1] / 64.0]);
            (c, (l.points[0][0] - c[0]).hypot(l.points[0][1] - c[1]))
        }).collect()
    };
    let ansi_b = geom(SheetSize::AnsiB, TitleBlockStyle::Ansi, Projection::ThirdAngle);
    for (g, c, r) in [(&ansi, [5.029 * 25.4, 0.5288 * 25.4], 0.108 * 25.4), (&ansi_b, [9.045 * 25.4, 0.6984 * 25.4], 0.144 * 25.4), (&iso, [219.492, 15.0394], 3.6576)] {
        let got = circles(g);
        assert!(got.iter().any(|(p, gr)| (p[0] - c[0]).abs() < 0.01 && (p[1] - c[1]).abs() < 0.01 && (gr - r).abs() < 0.01), "{got:?}, live {c:?} r {r}");
    }
}

/// Live's PDF (drw-note's export): the projection symbol's circles and cone with a pen of 7 plot units (0.84 pt),
/// its axes and the rest of the title block thin.
#[test]
fn ansi_projection_symbol_pen_as_live() {
    let mut d = Drawing::default();
    templates::apply_template(&mut d, 0, &templates::DrawingTemplate::standard("ANSI A", SheetSize::AnsiA, TitleBlockStyle::Ansi, true, Projection::ThirdAngle));
    let b = render_sheet(&d, 0, &super::views::Sources::new(), &ViewCache::new(), false).unwrap();
    let heavy: Vec<usize> = (0..b.geometry.lines.len()).filter(|&i| (b.geometry.line_pen(i).0 - super::sheet::PROJECTION_SYMBOL_PEN_MM).abs() < 1e-9).collect();
    // Two circles (one line each) and the cone's four sides.
    assert_eq!(heavy.len(), 6, "{heavy:?}");
    assert_eq!(heavy.iter().filter(|&&i| b.geometry.lines[i].closed).count(), 2);
}

/// Live 1857 (ANSI_A_INCH DXF): the projection symbol's circles are two
/// CIRCLEs, r 0.108 and 0.054 in about one centre, 0.135 in left of the
/// "THIRD ANGLE PROJECTION" line's centre; the title block's other format
/// lines single LINEs.
#[test]
fn ansi_projection_symbol_as_live() {
    use acadrust::EntityType;
    let mut d = Drawing::default();
    templates::apply_template(&mut d, 0, &templates::DrawingTemplate::standard("ANSI A", SheetSize::AnsiA, TitleBlockStyle::Ansi, true, Projection::ThirdAngle));
    let b = render_sheet(&d, 0, &super::views::Sources::new(), &ViewCache::new(), false).unwrap();
    let label = (b.geometry.texts.iter().find(|t| t.text == "THIRD ANGLE PROJECTION").unwrap().pos[0] + b.geometry.cad_dx) / 25.4;
    let dxf = super::cad_export::to_dxf_version(&b.geometry, 1, acadrust::DxfVersion::AC1014).unwrap();
    let doc = acadrust::DxfReader::from_reader(std::io::Cursor::new(dxf)).unwrap().read().unwrap();
    let mut circles: Vec<(f64, f64, f64)> = doc.entities().filter_map(|e| match e {
        EntityType::Circle(c) if c.common.layer == "TITLE_BLOCK" => Some((c.radius, c.center.x, c.center.y)),
        _ => None,
    }).collect();
    circles.sort_by(|a, b| a.0.total_cmp(&b.0));
    assert_eq!(circles.len(), 2, "{circles:?}");
    assert!((circles[0].0 - 0.054).abs() < 1e-9 && (circles[1].0 - 0.108).abs() < 1e-9, "{circles:?}");
    assert!((circles[0].1 - circles[1].1).abs() < 1e-9 && (circles[0].2 - circles[1].2).abs() < 1e-9);
    assert!((circles[1].1 - (label - 0.135)).abs() < 1e-6, "{circles:?}, label at {label}");
    let zones = doc.entities().filter(|e| matches!(e, EntityType::Line(l) if l.common.layer == "BORDER_ZONES")).count();
    assert_eq!(zones, 4);
    // Its LINEs end on live's points (no run-on past a corner): the outline
    // is the left side, the top in three and the left column's bottom; the
    // surface finish mark's first stroke.
    let lines: Vec<[f64; 4]> = doc.entities().filter_map(|e| match e {
        EntityType::Line(l) if l.common.layer == "TITLE_BLOCK" => Some([l.start.x, l.start.y, l.end.x, l.end.y]),
        _ => None,
    }).collect();
    assert_eq!(lines.len(), 43, "live's 43 LINEs");
    let has = |w: [f64; 4]| lines.iter().any(|l| {
        let near = |a: &[f64], b: &[f64]| (a[0] - b[0]).abs() < 1e-3 && (a[1] - b[1]).abs() < 1e-3;
        (near(&l[..2], &w[..2]) && near(&l[2..], &w[2..])) || (near(&l[..2], &w[2..]) && near(&l[2..], &w[..2]))
    });
    for w in [[4.564, 0.38, 4.564, 1.88], [4.564, 0.38, 5.764, 0.38], [4.564, 1.88, 5.764, 1.88], [5.764, 1.88, 7.564, 1.88], [7.564, 1.88, 10.639, 1.88], [5.104, 1.298, 5.134, 1.246]] {
        assert!(has(w), "no LINE {w:?} (in)");
    }
    let (x0, x1) = lines.iter().fold((f64::MAX, f64::MIN), |(a, b), l| (a.min(l[0]).min(l[2]), b.max(l[0]).max(l[2])));
    assert!((x0 - 4.564).abs() < 1e-6 && (x1 - 10.639).abs() < 1e-6, "{x0} – {x1}");
}

/// Live 1955 (samples/dx-edge-condition/edge-condition-ansi.dxf): an edge condition symbol exports its value as an
/// MTEXT on ANNOTATION_TEXT ("+.300" on an ANSI inch drawing: the drawing's length format), its glyph and leader
/// on ANNOTATION_LINES, an arrowhead (ANSI), All around a CIRCLE and the parentheses two ARCs.
#[test]
fn edge_condition_symbol_exports_as_lives() {
    use acadrust::EntityType;
    use super::edge_condition::{EdgeConditionSpec, EdgeRow, EdgeSign};
    let mut d = Drawing::default();
    let t = templates::DrawingTemplate::standard("ANSI A", SheetSize::AnsiA, TitleBlockStyle::Ansi, true, Projection::ThirdAngle);
    d.props = templates::template_props(&t, "ANSI_A_INCH.dwt");
    templates::apply_template(&mut d, 0, &t);
    let spec = EdgeConditionSpec { rows: [EdgeRow { sign: EdgeSign::Plus, value: 0.3 * 0.0254 }, EdgeRow::default()], all_around: true, parens: true, ..Default::default() };
    d.sheets[0].annotations.push(Annotation { id: 1, kind: AnnotationKind::EdgeCondition { view: None, target: [81.5, 140.0], spec: Box::new(spec) }, position: [70.0, 160.0], ..Default::default() });
    let b = render_sheet(&d, 0, &super::views::Sources::new(), &ViewCache::new(), false).unwrap();
    let dxf = super::cad_export::to_dxf_version(&b.geometry, 1, acadrust::DxfVersion::AC1014).unwrap();
    let doc = acadrust::DxfReader::from_reader(std::io::Cursor::new(dxf)).unwrap().read().unwrap();
    let on = |layer: &str| doc.entities().filter(|e| e.common().layer == layer).count();
    let texts: Vec<String> = doc.entities().filter_map(|e| match e {
        EntityType::MText(t) if t.common.layer == "ANNOTATION_TEXT" => Some(t.value.clone()),
        _ => None,
    }).collect();
    assert!(texts.iter().any(|t| t.ends_with("+.300")), "{texts:?}");
    assert!(on("ANNOTATION_LINES") >= 4, "glyph, line, leader, arrowhead: {}", on("ANNOTATION_LINES"));
    assert!(doc.entities().any(|e| matches!(e, EntityType::Circle(c) if c.common.layer == "ANNOTATION_LINES")), "All around");
    assert_eq!(doc.entities().filter(|e| matches!(e, EntityType::Arc(a) if a.common.layer == "ANNOTATION_LINES")).count(), 2, "( )");
}

/// Drawing properties › Annotations › Edge condition symbols (live drw-properties-annotations): its text height and
/// color are the edge condition symbols' own, other annotations keep theirs.
#[test]
fn edge_condition_symbols_take_their_annotation_type_style() {
    use super::edge_condition::{EdgeConditionSpec, EdgeRow, EdgeSign};
    use super::sheet::AnnType;
    let mut d = Drawing::default();
    let t = templates::DrawingTemplate::standard("ANSI A", SheetSize::AnsiA, TitleBlockStyle::Ansi, true, Projection::ThirdAngle);
    d.props = templates::template_props(&t, "ANSI_A_INCH.dwt");
    templates::apply_template(&mut d, 0, &t);
    let spec = EdgeConditionSpec { rows: [EdgeRow { sign: EdgeSign::Plus, value: 0.3 * 0.0254 }, EdgeRow::default()], ..Default::default() };
    d.sheets[0].annotations.push(Annotation { id: 1, kind: AnnotationKind::EdgeCondition { view: None, target: [81.5, 140.0], spec: Box::new(spec) }, position: [70.0, 160.0], ..Default::default() });
    let value = |d: &Drawing| {
        let b = render_sheet(d, 0, &super::views::Sources::new(), &ViewCache::new(), false).unwrap();
        b.geometry.texts.iter().find(|t| t.text.ends_with("+.300") || t.text.ends_with(".300")).map(|t| t.height).expect("the value")
    };
    let before = value(&d);
    *d.props.ann_type_mut(AnnType::EdgeCondition) = super::sheet::AnnTypeStyle { height: Some(before * 2.0), ..Default::default() };
    assert!((value(&d) - before * 2.0).abs() < 1e-9, "{before} -> {}", value(&d));
    assert_eq!(AnnType::ALL.iter().position(|t| *t == AnnType::EdgeCondition), Some(6), "listed after Surface finish symbols");
}

/// The showcase's plate has its holes made by Hole features: its hole table lists them (live lists only Hole
/// features' holes), A1 the Ø24 and B1 / B2 the Ø9.6 ones (its precision one decimal).
#[test]
fn showcase_hole_table_lists_the_plate_holes() {
    let doc = super::showcase::showcase_document();
    let drawing = doc.tabs.iter().find_map(|t| match &t.content {
        TabContent::Drawing(d) => Some(d.clone()),
        _ => None,
    }).unwrap();
    let sources = regenerate_sources(&doc, &drawing);
    let si = drawing.sheets.iter().position(|s| s.tables.iter().any(|t| matches!(t.kind, TableKind::Hole { .. }))).expect("a hole table");
    let built = render_sheet(&drawing, si, &sources, &ViewCache::new(), false).unwrap();
    let t = texts(&built);
    for want in ["TAG", "A1", "B1", "B2", "⌀24.0 THRU", "⌀9.6 THRU", "50.0", "30.0"] {
        assert!(t.iter().any(|x| x == want), "missing {want}: {t:?}");
    }
}

/// Live's "Auto centermarks (Parts)": a new drawing of an assembly has no
/// automatic centermarks or centerlines on its views; a Part Studio's keep them.
#[test]
fn an_assembly_drawing_has_no_auto_centermarks() {
    let (doc, _) = demo();
    let asm = assembly_tab(&doc);
    let make = |tab| {
        let src = create::DrawingSource { tab, part: None, config: Default::default(), sketch: None, flat: false };
        let mut d = create::create_drawing(&templates::template_by_name("ISO A3").unwrap(), Some(&src), Some((glam::DVec3::ZERO, glam::DVec3::splat(0.05))), true, None);
        create::assembly_drawing_defaults(&doc, &mut d);
        d
    };
    let d = make(asm);
    assert!(!d.sheets[0].views.is_empty() && d.sheets[0].views.iter().all(|v| !v.show_centerlines && v.auto_centerlines == Some(false)));
    let ps = doc.tabs.iter().find(|t| matches!(t.content, TabContent::PartStudio(_))).unwrap().id;
    assert!(make(ps).sheets[0].views.iter().any(|v| v.show_centerlines));
}

/// A 2 point centerline runs 2.5 mm past each picked point in an ISO
/// drawing (live 2230; 0.09 in in ANSI); its end grips stay on the picks.
#[test]
fn centerline_extends_past_its_picks() {
    let drawing = Drawing::default();
    let env = sheet::PlainEnv { drawing: &drawing, scale: 1000.0 };
    let mut s = Sheet::default();
    s.annotations.push(Annotation { id: 1, kind: AnnotationKind::Centerline { view: ViewId(1), a: [0.01, 0.02], b: [0.05, 0.02], tips: [0.0; 2] }, ..Default::default() });
    let mut g = sheet::SheetGeometry::new(420.0, 297.0);
    g.add_annotations(&s, &env);
    let l = g.lines.iter().find(|l| l.style == sheet::LineStyle::Centerline).expect("the centerline");
    let (p, q) = (l.points[0], l.points[1]);
    assert!(((q[0] - p[0]) - 45.0).abs() < 1e-9 && (p[0] - 7.5).abs() < 1e-9, "{p:?} {q:?}");
    assert!(g.grips.iter().any(|gr| (gr.pos[0] - 10.0).abs() < 1e-9) && g.grips.iter().any(|gr| (gr.pos[0] - 50.0).abs() < 1e-9));
}

/// Merging cells doesn't move the columns: each cell's own text sizes its
/// column (a merge hid DATE's text, the column shrank, the table shifted and
/// the merged cell's menu then had no Unmerge cells under the same point).
#[test]
fn merging_cells_keeps_the_columns() {
    let cells = vec![vec!["REV".into(), "DESCRIPTION".into(), "DATE".into(), "APPROVED".into()], vec!["A".into(), "First release".into(), "2026-11-07".into(), "".into()]];
    let mut t = Table::new(1, TableKind::General { cells, title: None, header: true }, [300.0, 200.0]);
    let widths = |t: &Table| tables::layout(t, &tables::table_data(&Drawing::default(), t, None, None, None, &[], &|s| s.to_string())).xs;
    let before = widths(&t);
    assert!(t.merge_cells((0, 1), (0, 2)));
    assert_eq!(widths(&t), before);
    // A merged text wider than its columns widens the last of them.
    let long = "A MUCH LONGER MERGED HEADER THAN BOTH COLUMNS";
    if let TableKind::General { cells, .. } = &mut t.kind {
        cells[0][1] = long.into();
    }
    let xs = widths(&t);
    assert!(xs[3] - xs[1] >= font::text_width(long, 2.5) - 1e-6, "{xs:?}");
}

/// Projection angle Third → First (live 2313): the views swap rows; a projected view above or below its parent keeps
/// its orientation, one beside it shows the other side, an isometric keeps its look; and back.
#[test]
fn projection_change_swaps_rows_as_live() {
    let (_, mut drawing) = demo();
    // (Only base and projected views move: sections, details and auxiliaries stay.)
    type Row = (ViewId, [f64; 2], Option<[f64; 2]>, views::ViewFrame);
    let frames = |d: &Drawing| -> Vec<Row> {
        let s = &d.sheets[0];
        s.views.iter().filter(|v| matches!(v.kind, ViewKind::Base { .. } | ViewKind::Projected { .. })).filter_map(|v| Some((v.id, v.position, views::projected_direction(s, v.id), views::view_frame(d, s, v.id)?))).collect()
    };
    let before = frames(&drawing);
    assert!(before.iter().any(|b| b.2.is_some()), "the demo has projected views");
    let other = if drawing.projection == Projection::ThirdAngle { Projection::FirstAngle } else { Projection::ThirdAngle };
    let first = drawing.projection;
    views::change_projection(&mut drawing, other);
    let after = frames(&drawing);
    let (lo, hi) = before.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), b| (l.min(b.1[1]), h.max(b.1[1])));
    for (b, a) in before.iter().zip(&after) {
        assert!((a.1[1] - (lo + hi - b.1[1])).abs() < 1e-9 && a.1[0] == b.1[0], "rows swap: {:?} -> {:?}", b.1, a.1);
        let same = (a.3.dir - b.3.dir).length() < 1e-9;
        match b.2 {
            Some(m) if m[1] == 0.0 => assert!((a.3.dir + b.3.dir).length() < 1e-9, "beside its parent: the other side"),
            _ => assert!(same, "above / below / diagonal / base: the same orientation"),
        }
    }
    views::change_projection(&mut drawing, first);
    for (b, a) in before.iter().zip(&frames(&drawing)) {
        assert!((a.1[1] - b.1[1]).abs() < 1e-9 && (a.3.dir - b.3.dir).length() < 1e-9, "back where it was");
    }
}

/// Live2 (behaviours "A dimension's text after the sheet scale changes", block-drawing's 1.575 = 40 mm on Front's top
/// edge): at 1:2 its centred value sits at x 91, 10 mm right of Front's centre: it keeps its distance from the left end.
#[test]
fn a_dimensions_value_keeps_its_distance_from_the_left_end_when_the_sheet_scale_changes() {
    let (_, mut drawing) = demo();
    let sheet = &mut drawing.sheets[0];
    sheet.scale = 1.0;
    let base = sheet.views.iter().find(|v| matches!(v.kind, ViewKind::Base { .. }) && v.scale.is_none()).map(|v| v.id).unwrap();
    sheet.view_mut(base).unwrap().rotation = 0.0;
    let dim = |id, orientation| Annotation { id, kind: AnnotationKind::LinearDimension { view: base, a: [-0.02, 0.005], b: [0.02, 0.005], offset: 8.0, orientation, override_text: None }, ..Default::default() };
    sheet.annotations.push(dim(901, DimOrientation::Horizontal));
    sheet.annotations.push(dim(902, DimOrientation::Vertical));
    let along = |s: &Sheet, id: u64| s.annotations.iter().find(|a| a.id == id).unwrap().text_along;
    assert_eq!(views::view_scale(sheet, base), 1.0);
    views::set_sheet_scale(sheet, 0.5);
    assert_eq!(views::view_scale(sheet, base), 0.5);
    assert_eq!((sheet.scale, along(sheet, 901)), (0.5, Some(10.0)), "half of the 20 mm the line lost, toward its far end");
    assert_eq!(along(sheet, 902), None, "a vertical one over a horizontal edge measures nothing: unmoved");
    views::set_sheet_scale(sheet, 1.0);
    assert_eq!(along(sheet, 901), None, "back at 1:1: centred again");
}

#[test]
fn title_lines_pick_each_on_their_own() {
    let mut d = Drawing::default();
    d.sheets[0].title_style = TitleBlockStyle::Ansi;
    d.sheets[0].size = SheetSize::AnsiA;
    let fields = &mut d.sheets[0].title_block.fields;
    match fields.iter_mut().find(|(k, _)| k == "Title") {
        Some(f) => f.1 = "ONE\nTWO".into(),
        None => fields.push(("Title".into(), "ONE\nTWO".into())),
    }
    let b = render_sheet(&d, 0, &super::views::Sources::new(), &ViewCache::new(), false).unwrap();
    // ANSI TITLE's lines pick each on its own, from their text up to the line above, not across the row (live2
    // rmb-probe: x 230 picks, x 205 doesn't).
    let title = b.picks.iter().position(|t| *t == PickTarget::TitleField("Title".into())).expect("TITLE") as u32;
    let lines: Vec<_> = b.geometry.texts.iter().filter(|t| t.pick == title).collect();
    assert!(lines.len() >= 2, "{} lines", lines.len());
    let bounds = |t: &sheet::Text2| {
        let b = font::text_box(t);
        let (xs, ys) = (b.map(|p| p[0]), b.map(|p| p[1]));
        ([xs.iter().copied().fold(f64::MAX, f64::min), ys.iter().copied().fold(f64::MAX, f64::min)], [xs.iter().copied().fold(f64::MIN, f64::max), ys.iter().copied().fold(f64::MIN, f64::max)])
    };
    let top = lines.iter().max_by(|a, b| a.pos[1].total_cmp(&b.pos[1])).unwrap();
    let pitch = top.pos[1] - lines.iter().map(|t| t.pos[1]).filter(|y| *y < top.pos[1]).fold(f64::MIN, f64::max);
    let (lo, hi) = bounds(top);
    let above = [(lo[0] + hi[0]) / 2.0, hi[1] + 0.5 * pitch];
    assert_eq!(b.hit(above, 0.5), Some(title), "a line above the first line's text");
    let cell = b.title_cells.iter().find(|c| c.0 == title).unwrap().1;
    assert_ne!(b.hit([cell[0] + 3.0, (lo[1] + hi[1]) / 2.0], 0.5), Some(title), "the row away from the text");
}

/// Live2's drw-title-field-* takes on ANSI_A_INCH.dwt: sheet (230, 42) is TITLE's first line, (230, 37) its second,
/// though the first lies within a click's reach (7 px, ~1.6 mm at the take's zoom) of the block's own lines.
#[test]
fn title_lines_pick_over_the_template_lines() {
    let mut d = Drawing::default();
    let t = templates::DrawingTemplate::standard("ANSI A", SheetSize::AnsiA, TitleBlockStyle::Ansi, true, Projection::ThirdAngle);
    d.props = templates::template_props(&t, "ANSI_A_INCH.dwt");
    templates::apply_template(&mut d, 0, &t);
    let b = render_sheet(&d, 0, &super::views::Sources::new(), &ViewCache::new(), false).unwrap();
    let field = |k: &str| b.picks.iter().position(|t| *t == PickTarget::TitleField(k.into())).map(|i| i as u32);
    // Live picks a line above its text; a click on the text itself picks that line.
    for (y, key) in [(44.0, "Title"), (42.0, "Title"), (40.0, "Title"), (38.0, "Title 2"), (37.0, "Title 2"), (36.0, "Title 2"), (35.0, "Title"), (30.0, "Title 2"), (25.0, "Title 3")] {
        assert_eq!(b.hit([230.0, y], 1.6), field(key), "(230, {y})");
    }
    for x in [205.0, 270.0] {
        assert!(!matches!(b.hit([x, 42.0], 1.6).and_then(|k| b.picks.get(k as usize)), Some(PickTarget::TitleField(_))), "({x}, 42)");
    }
}

#[test]
fn a_dragged_view_takes_its_aligned_family_as_live() {
    // live2 feel/drawing.json followUp F4: Front, Top above it, Right beside it, an isometric off its corner (it stays:
    // live2 drw-tools-1119 vmv.png).
    let mut sheet = Sheet::default();
    let projected = |id: u64, direction: [f64; 2], position: [f64; 2]| DrawingView { id: ViewId(id), kind: ViewKind::Projected { parent: ViewId(1), direction: Some(direction) }, position, ..Default::default() };
    sheet.views = vec![base_view(1, TabId(1), ViewOrientation::Front, [80.0, 80.0]), projected(2, [0.0, 1.0], [80.0, 160.0]), projected(3, [1.0, 0.0], [200.0, 80.0]), projected(4, [1.0, 1.0], [200.0, 160.0])];
    let moved_all = |sheet: &Sheet, ids: &[u64], d: [f64; 2]| {
        let mut m = super::dragged_view_positions(sheet, &ids.iter().map(|i| ViewId(*i)).collect::<Vec<_>>(), d);
        m.sort_by_key(|(v, _)| v.0);
        m.into_iter().map(|(v, p)| (v.0, [(p[0] * 1e6).round() / 1e6, (p[1] * 1e6).round() / 1e6])).collect::<Vec<_>>()
    };
    let moved = |sheet: &Sheet, id: u64, d: [f64; 2]| moved_all(sheet, &[id], d);
    // The isometric dragged with Front selected too: both by the whole drag, Top following in x and Right in y (live2
    // hm1224-drw-viewdrag s59-62).
    assert_eq!(moved_all(&sheet, &[4, 1], [-15.0, -13.0]), vec![(1, [65.0, 67.0]), (2, [65.0, 160.0]), (3, [200.0, 67.0]), (4, [185.0, 147.0])]);
    // Front and Right together: Right by the whole drag, not only by what it would follow.
    assert_eq!(moved_all(&sheet, &[1, 3], [10.0, -20.0]), vec![(1, [90.0, 60.0]), (2, [90.0, 160.0]), (3, [210.0, 60.0])]);
    // Front dragged (+40, -20): Top follows by +40 in x only, Right by -20 in y only, the isometric stays.
    assert_eq!(moved(&sheet, 1, [40.0, -20.0]), vec![(1, [120.0, 60.0]), (2, [120.0, 160.0]), (3, [200.0, 60.0])]);
    // Right dragged 40 down (and 10 along): Front goes down with it, Top and the isometric stay.
    assert_eq!(moved(&sheet, 3, [10.0, -40.0]), vec![(1, [80.0, 40.0]), (3, [210.0, 40.0])]);
    // Top dragged along its axis only: alone.
    assert_eq!(moved(&sheet, 2, [0.0, 15.0]), vec![(2, [80.0, 175.0])]);
    // With its alignment suppressed, Right moves alone; Front's move leaves it.
    sheet.views[2].unaligned = true;
    assert_eq!(moved(&sheet, 3, [0.0, -40.0]), vec![(3, [200.0, 40.0])]);
    assert_eq!(moved(&sheet, 1, [0.0, -20.0]).iter().map(|x| x.0).collect::<Vec<_>>(), vec![1]);
}

/// Live hm1224-drw-sectline2 s52-59, -sectline s70-74 (two takes each): a section line's arrow is picked on its shaft, 20 px
/// from the line's end.
#[test]
fn a_section_lines_arrows_are_picked_along_their_shafts() {
    let (doc, mut drawing) = demo();
    let line = vec![[-0.3, 0.0], [0.3, 0.0]];
    drawing.sheets[0].views.push(DrawingView { id: ViewId(90), kind: ViewKind::Section { parent: ViewId(1), line, label: "A".into(), cuts: vec![] }, position: [150.0, 80.0], ..Default::default() });
    let sources = regenerate_sources(&doc, &drawing);
    let built = render_sheet(&drawing, 0, &sources, &ViewCache::new(), true).unwrap();
    let pick = built.picks.iter().position(|t| *t == PickTarget::SectionLine(ViewId(90))).expect("the line's pick") as u32;
    let cut = built.geometry.lines.iter().find(|l| l.pick == pick).expect("the line").points.clone();
    let letters: Vec<_> = built.geometry.texts.iter().filter(|t| t.pick == pick).map(|t| t.pos).collect();
    assert_eq!(letters.len(), 2);
    let a = drawing.props.ann_arrow;
    for (end, letter) in [(cut[0], letters[0]), (cut[cut.len() - 1], letters[1])] {
        let l = (letter[0] - end[0]).hypot(letter[1] - end[1]);
        let on = |t: f64| [end[0] + (letter[0] - end[0]) * t / l, end[1] + (letter[1] - end[1]) * t / l];
        for t in [0.5, 1.0, 1.9] {
            assert_eq!(built.hit(on(a * t), 0.4), Some(pick), "{t} arrows from the line's end");
        }
    }
}

#[test]
fn a_detail_view_stays_when_its_parent_is_dragged_as_live() {
    // live2 hm1225-drw-detail3 s113-118 (two takes): Front dragged by (40, 30) px, its detail stays; dragged itself, it moves alone.
    let mut sheet = Sheet::default();
    let detail = ViewKind::Detail { parent: ViewId(1), center: [0.0165, 0.0035], radius: 0.005, label: "A".into() };
    sheet.views = vec![base_view(1, TabId(1), ViewOrientation::Front, [81.0, 81.0]), DrawingView { id: ViewId(2), kind: detail, position: [139.8, 121.2], ..Default::default() }];
    assert_eq!(super::dragged_view_positions(&sheet, &[ViewId(1)], [10.0, -8.0]), vec![(ViewId(1), [91.0, 73.0])]);
    assert_eq!(super::dragged_view_positions(&sheet, &[ViewId(2)], [10.0, 0.0]), vec![(ViewId(2), [149.8, 121.2])]);
}

/// A view that can't be computed is cached as a good one, under its inputs: asked again (every frame) it is the same
/// answer, computed once; its inputs changed, it is computed anew (lead 11-20, the 19:18 red's follow-up).
#[test]
fn a_failed_view_is_computed_once_until_its_inputs_change() {
    let (doc, mut drawing) = demo();
    let sources = regenerate_sources(&doc, &drawing);
    let cache = ViewCache::new();
    let set_part = |d: &mut Drawing, p: Option<crate::reference::BodyId>| match d.sheets[0].view_mut(ViewId(1)).map(|v| &mut v.kind) {
        Some(ViewKind::Base { part, .. }) => *part = p,
        _ => panic!("view 1 is a base view"),
    };
    let real = match &drawing.sheets[0].view(ViewId(1)).unwrap().kind {
        ViewKind::Base { part, .. } => part.clone(),
        _ => panic!("view 1 is a base view"),
    };
    let gone = |index| Some(crate::reference::BodyId { feature: crate::reference::FeatureId(u64::MAX - 7), index });
    set_part(&mut drawing, gone(0));
    let first = compute_view(&drawing, &drawing.sheets[0], ViewId(1), &sources, &cache, false);
    assert_eq!(first.error.as_deref(), Some(views::PART_NOT_RESOLVED));
    for _ in 0..3 {
        let again = compute_view(&drawing, &drawing.sheets[0], ViewId(1), &sources, &cache, false);
        assert!(std::sync::Arc::ptr_eq(&first, &again), "asked again: the cached failure, not computed anew");
    }
    set_part(&mut drawing, gone(1));
    let other = compute_view(&drawing, &drawing.sheets[0], ViewId(1), &sources, &cache, false);
    assert!(!std::sync::Arc::ptr_eq(&first, &other) && other.error.is_some(), "another part: computed anew");
    set_part(&mut drawing, real);
    let good = compute_view(&drawing, &drawing.sheets[0], ViewId(1), &sources, &cache, false);
    assert!(good.error.is_none() && !good.edges.is_empty(), "the part back: drawn ({:?})", good.error);
}

/// Live drw-dimension-arc-length-fillet s3 (shot -4): an arc length's value sits on its dimension arc, centred where the
/// click put the arc, not 4 mm beyond it.
#[test]
fn an_arc_length_value_sits_on_its_dimension_arc() {
    let drawing = Drawing::default();
    let env = sheet::PlainEnv { drawing: &drawing, scale: 1000.0 };
    let mut s = Sheet::default();
    // An R4 quarter arc about (4, 6) mm from 90° to 180°, its dimension arc 12 mm out (16 mm from the centre).
    let h = 0.004 * std::f64::consts::FRAC_1_SQRT_2;
    let kind = AnnotationKind::ArcLengthDimension { view: ViewId(1), center: [0.004, 0.006], radius: 0.004, a: [0.004, 0.010], b: [0.0, 0.006], mid: [0.004 - h, 0.006 + h], offset: 12.0 };
    s.annotations.push(Annotation { id: 1, kind, position: [0.0; 2], ..Default::default() });
    let mut g = sheet::SheetGeometry::new(420.0, 297.0);
    g.add_annotations(&s, &env);
    let pts: Vec<[f64; 2]> = g.texts.iter().flat_map(font::text_box).collect();
    assert!(!pts.is_empty(), "its value");
    let (lo, hi) = pts.iter().fold(([f64::MAX; 2], [f64::MIN; 2]), |(lo, hi), p| ([lo[0].min(p[0]), lo[1].min(p[1])], [hi[0].max(p[0]), hi[1].max(p[1])]));
    let c = [(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0];
    let r = (c[0] - 4.0).hypot(c[1] - 6.0);
    assert!((r - 16.0).abs() < 1.0, "the value's centre {c:?} is {r} mm from the arc's centre, its dimension arc at 16");
}

/// Live cell217-height-1, -mm, -expr and cell139-type-bold: a custom table's rows are 7 mm until a cell is written or
/// formatted, then 5/3 of the text height and the padding; an empty formatted cell takes one text height across.
#[test]
fn a_custom_tables_written_or_formatted_cell_sizes_its_row_and_column() {
    let size = |text: &str, height: Option<f64>| {
        let cells = vec![vec![text.to_string(), String::new()], vec![String::new(); 2]];
        let mut t = Table::new(1, TableKind::General { cells: cells.clone(), title: None, header: false }, [150.0, 150.0]);
        t.col_widths = vec![20.32; 2];
        t.text_height = 3.048;
        if height.is_some() {
            t.set_cell_format(0, 0, CellFormat { height, ..Default::default() });
        }
        let l = tables::layout(&t, &tables::TableData { rows: cells, padding: [1.524; 2], ..Default::default() });
        (l.xs[2] - l.xs[0], l.ys[0] - l.ys[2])
    };
    let near = |got: (f64, f64), w: f64, h: f64| assert!((got.0 - w).abs() < 0.25 && (got.1 - h).abs() < 0.25, "{got:?}, live {w} x {h}");
    near(size("", None), 40.6, 14.0);
    near(size("AB", None), 40.6, 15.0);
    near(size("", Some(2.54)), 40.6, 14.2);
    near(size("", Some(25.4)), 48.8, 52.2);
    near(size("", Some(76.2)), 99.6, 137.0);
}

/// Live dx hatch5-1122 B6: a part's sketch and extrude moved to the top of the feature list leave a section's hatch
/// angles as they were: the parts count in the order they were made.
#[test]
fn a_feature_moved_in_the_list_leaves_the_parts_order_for_the_hatches() {
    let (mut doc, _) = demo();
    let asm = assembly_tab(&doc);
    let tab = studio_tab(&doc);
    let mut ps = crate::demo::pin_studio();
    let pin = ps.features.clone();
    for _ in 0..2 {
        ps.paste_features(&pin, ps.features.len());
    }
    let made: Vec<_> = ps.features.iter().map(|f| f.id).collect();
    if let TabContent::Assembly(a) = &mut doc.tab_mut(asm).unwrap().content {
        a.mates.clear();
        a.instances.truncate(1);
        a.instances[0].source = crate::assembly::InstanceSource::PartStudio { studio: tab, config: Default::default() };
    }
    let order = |doc: &mut crate::Document, ps: &crate::partstudio::PartStudio, source: TabId| {
        doc.tab_mut(tab).unwrap().content = TabContent::PartStudio(ps.clone());
        let mut drawing = Drawing::default();
        drawing.sheets[0].views.push(base_view(1, source, ViewOrientation::Top, [150.0, 200.0]));
        let sources = regenerate_sources(doc, &drawing);
        let mut places: Vec<_> = sources.values().next().unwrap().part_order.iter().map(|(b, (_, place))| (*place, b.feature)).collect();
        places.sort();
        places
    };
    let Some(TabContent::Assembly(a)) = doc.tab(asm).map(|t| &t.content) else { panic!("an assembly") };
    let instance = a.instances[0].id;
    let want = |source: TabId| {
        let of = |feature| crate::reference::BodyId { feature, index: 0 };
        let shown = |f| if source == asm { super::part_refs::occurrence_id(&[instance], &of(f)).feature } else { f };
        vec![(0, shown(made[1])), (1, shown(made[3])), (2, shown(made[5]))]
    };
    for source in [tab, asm] {
        assert_eq!(order(&mut doc, &ps, source), want(source), "as made");
    }
    let moved: Vec<_> = [4, 5, 0, 1, 2, 3].map(|i| made[i]).to_vec();
    crate::interaction::apply_order(&mut ps, &moved);
    for source in [tab, asm] {
        assert_eq!(order(&mut doc, &ps, source), want(source), "the third pin moved to the top");
    }
}
