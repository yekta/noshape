//! Sketch feature.

use crate::params::ParamValue;
use crate::reference::{FeatureId, Reference, Role, Source, TopoName};
use crate::naming::Name;
use crate::regen::context::SketchResult;
use crate::regen::eval::{EvalCtx, FResult};
use noshape_sketch::regions::Region;
use noshape_sketch::{ConstraintId, ConstraintKind};
use noshape_units::Dim;
use std::collections::BTreeMap;
use std::sync::Arc;

pub use noshape_model_data::sketch_feature::CONFIGURED_DIMENSION_PREFIX;

/// A sketch without a plane, or whose plane is gone (live: the row tooltip "Sketch 2 did not regenerate properly:
/// Select a sketch plane." with "1 missing selection"; a new sketch's blue bubble reads it without the period).
pub const NO_SKETCH_PLANE: &str = "Select a sketch plane.";

pub fn eval(ev: &mut EvalCtx) -> FResult<()> {
    let Some(plane_ref) = ev.query("sketchPlane").first().cloned() else {
        return crate::regen::eval::err_at(&["sketchPlane"], NO_SKETCH_PLANE);
    };
    // A plane that no longer resolves (a face of a deleted feature: live er387-sketch-ref-gone) is a missing selection.
    let Some(frame) = ev.resolve_sketch_plane(&plane_ref) else {
        ev.refused.push(plane_ref);
        return crate::regen::eval::err_at(&["sketchPlane"], NO_SKETCH_PLANE);
    };
    if let Some((part, _)) = match &plane_ref {
        crate::reference::Reference::Face(n) => crate::sheetmetal::flat_face_of(n),
        _ => None,
    } {
        ev.ctx.flat_sketches.insert(ev.feature, part);
    }
    let data = match ev.params.get("sketch") {
        Some(ParamValue::Sketch(d)) => d.clone(),
        _ => Default::default(),
    };
    let mut sk = data.sketch.clone();
    // Re-project used ("Use") 3D geometry so it follows upstream changes:
    // vertices, edges (exact or sampled projections, pierce points), plane
    // traces and silhouettes of curved faces.
    // A sketch that held before its used geometry moved (a feature above edited) follows it with the least change of
    // the whole sketch: c2-hunting-knife's Extrude 1 0.02 mm deeper slid Sketch 6's mirrored groove 2.3 mm along the
    // blade under the one-at-a-time placement, and Extrude 3 then cut away the corner Sketches 7, 8 and 11 use.
    let held = !(data.external_refs.is_empty() && data.intersections.is_empty()) && sk.holds();
    let mut lost_ids = Vec::new();
    let mut silhouettes: BTreeMap<String, Vec<noshape_sketch::Curve2>> = BTreeMap::new();
    for (eid, r) in &data.external_refs {
        let id = noshape_sketch::EntityId(*eid);
        // The Origin used as a point.
        if matches!(r, crate::reference::Reference::Origin) {
            let _ = sk.set_point(id, frame.to_local(ev.ctx.defaults.origin().unwrap_or(glam::DVec3::ZERO)));
            continue;
        }
        // An implicit point used (a circular edge's centre).
        if let crate::reference::Reference::Implicit { on, inference } = r {
            match crate::regen::implicit::implicit_connector(ev, on, *inference) {
                Some(c) => {
                    let _ = sk.set_point(id, frame.to_local(c.origin));
                }
                None => lost_ids.push(id),
            }
            continue;
        }
        // Projected model vertices (snapped to while sketching).
        if matches!(r, crate::reference::Reference::Vertex(_) | crate::reference::Reference::MeshPoint { .. }) {
            match ev.resolve_vertex_point(r) {
                Some(p) => {
                    let _ = sk.set_point(id, frame.to_local(p));
                }
                None => lost_ids.push(id),
            }
            continue;
        }
        // Planes (and planar faces) appear as their trace line.
        let curved_face = matches!(r, crate::reference::Reference::Face(_)) && {
            let f = ev.resolve_faces(std::slice::from_ref(r));
            f.first().and_then(|&(bi, fi)| ev.face_shape(bi, fi).ok()).is_some_and(|f| !f.is_planar())
        };
        if !curved_face && let Some(pl) = (!matches!(r, crate::reference::Reference::Edge(_))).then(|| ev.resolve_plane(r)).flatten() {
            match plane_trace(&pl, &frame) {
                Some((p, d)) => update_trace(&mut sk, id, p, d),
                None => lost_ids.push(id),
            }
            continue;
        }
        if curved_face {
            let key = format!("{r:?}");
            if !silhouettes.contains_key(&key) {
                let f = ev.resolve_faces(std::slice::from_ref(r));
                let sil = f.first().and_then(|&(bi, fi)| ev.face_shape(bi, fi).ok()).map(|f| face_silhouettes(&f, &frame)).unwrap_or_default();
                silhouettes.insert(key.clone(), sil);
            }
            let cands: Vec<SectionCurve> = silhouettes[&key].iter().cloned().map(SectionCurve::Exact).collect();
            if cands.is_empty() || update_intersection(&mut sk, &[*eid], &cands) > 0 {
                lost_ids.push(id);
            }
            continue;
        }
        // Entities of other sketches are used like model edges / vertices.
        let edge = if let crate::reference::Reference::SketchEntity { .. } = r {
            let Some(shape) = crate::regen::measure::resolve_shapes(&ev.ctx, r).into_iter().next() else {
                lost_ids.push(id);
                continue;
            };
            if let Ok(p) = shape.vertex_point() {
                let _ = sk.set_point(id, frame.to_local(p));
                continue;
            }
            shape
        } else {
            let edges = ev.resolve_edges(std::slice::from_ref(r));
            let Some(&(bi, ei)) = edges.first() else {
                lost_ids.push(id);
                continue;
            };
            let Ok(edge) = ev.edge_shape(bi, ei) else { continue };
            edge
        };
        // An end a Trim or Split cut off a used edge: kept at that end of its projection.
        if let Some(&at_end) = data.use_ends.get(eid) {
            match project_edge_with(&edge, &frame, true) {
                Some(SectionCurve::Exact(c)) => {
                    let (t0, t1) = c.domain();
                    let _ = sk.set_point(id, c.point(if at_end { t1 } else { t0 }));
                }
                _ => lost_ids.push(id),
            }
            continue;
        }
        if sk.kind(id) == Some(noshape_sketch::EntityKind::Point) {
            // Pierce point: where the edge crosses the sketch plane.
            match pierce_point(&edge, &frame) {
                Some(p) => {
                    let _ = sk.set_point(id, p);
                }
                None => lost_ids.push(id),
            }
            continue;
        }
        match project_edge_with(&edge, &frame, sk.kind(id) != Some(noshape_sketch::EntityKind::FitSpline)) {
            Some(SectionCurve::Exact(c)) => update_external(&mut sk, id, &c),
            Some(sampled) => {
                update_intersection(&mut sk, &[*eid], &[sampled]);
            }
            None => {}
        }
    }
    // Live (skasm plane-use-1125 (10)): a used entity whose source is gone stays where it was, as free geometry (drawn
    // blue); points it shares with geometry still used stay fixed.
    let missing = lost_ids.len();
    if missing > 0 {
        let lost: std::collections::HashSet<_> = lost_ids.iter().copied().collect();
        let kept: std::collections::HashSet<_> = sk.entities().filter(|e| e.external && !lost.contains(&e.id)).flat_map(|e| e.point_refs()).collect();
        for id in lost_ids {
            let points = sk.entity(id).map(|e| e.point_refs()).unwrap_or_default();
            for p in points.into_iter().filter(|p| !kept.contains(p)).chain([id]) {
                if let Some(e) = sk.entity_mut(p) {
                    e.external = false;
                }
            }
        }
    }
    // Re-section intersected faces so intersection curves follow the model.
    let mut lost = 0;
    for link in &data.intersections {
        let faces = ev.resolve_faces(std::slice::from_ref(&link.face));
        let curves = match faces.first() {
            Some(&(bi, fi)) => ev.face_shape(bi, fi).ok().and_then(|f| section_face(&f, &frame).ok()).unwrap_or_default(),
            None => Vec::new(),
        };
        lost += update_intersection(&mut sk, &link.entities, &curves);
    }
    // Live (clamp-guillem's Boceto 6): a WARNING, whatever was lost.
    if missing + lost > 0 {
        ev.warnings.push("Some external references are missing.".into());
    } else if !data.dropped_refs.is_empty() {
        ev.warnings.push("A constraint has missing references.".into());
    }
    if !data.external_refs.is_empty() {
        sk.carry_with_projected(&data.sketch);
    }
    // Expression-driven dimensions. The ones whose value changes are kept:
    // a single changed dimension solves like an edit in the sketch (only its
    // geometry moves, live SK5), not as a fresh solve of everything.
    let mut problems = Vec::new();
    let mut changed: Vec<ConstraintId> = Vec::new();
    // An unchanged value isn't set again: that would count as an edit and
    // drop the sketch's cached DOF analysis (re-done every drag frame).
    let mut set_value = |sk: &mut noshape_sketch::Sketch, id: ConstraintId, v: f64| {
        let old = sk.constraint(id).and_then(|c| c.kind.value());
        if old.is_some_and(|old| (old - v).abs() > 1e-12 * old.abs().max(1.0)) {
            changed.push(id);
        }
        if old != Some(v) {
            let _ = sk.set_dimension_value(id, v);
        }
    };
    let mut unevaluated = false;
    for (cid, expr) in &data.dimension_exprs {
        let id = ConstraintId(*cid);
        let Some(c) = sk.constraint(id) else { continue };
        if !c.driving {
            continue;
        }
        let dim = match c.kind {
            ConstraintKind::Angle { .. } | ConstraintKind::ArcAngle { .. } => Dim::ANGLE,
            ConstraintKind::Rho { .. } => Dim::UNITLESS,
            _ => Dim::LENGTH,
        };
        // Ellipse axes are typed as diameters but stored as radii.
        let scale = c.kind.display_scale();
        // A line's negative length is the flipped line's (live sketch-dim-typed-negative: "-10 mm"), one between two Points
        // the same distance (live2 hm1231-sk-dimsign-points: "-20 mm", no Point moves).
        let sideless = sk.is_sideless_length(&c.kind);
        match ev.eval_text(&expr.text, dim) {
            Ok(q) => set_value(&mut sk, id, if sideless { (q.value / scale).abs() } else { q.value / scale }),
            Err(_) => unevaluated = true,
        }
    }
    // Configured dimensions ("Configure dimension"): the configuration's
    // value for this dimension overrides its expression.
    for (key, v) in ev.params.0.iter() {
        let (Some(cid), crate::params::ParamValue::Expr(expr)) = (key.strip_prefix(CONFIGURED_DIMENSION_PREFIX).and_then(|c| c.parse::<u32>().ok()), v) else { continue };
        let id = ConstraintId(cid);
        let Some(c) = sk.constraint(id) else { continue };
        let dim = match c.kind {
            ConstraintKind::Angle { .. } | ConstraintKind::ArcAngle { .. } => Dim::ANGLE,
            ConstraintKind::Rho { .. } => Dim::UNITLESS,
            _ => Dim::LENGTH,
        };
        // Ellipse axes are typed as diameters but stored as radii.
        let scale = c.kind.display_scale();
        match ev.eval_text(&expr.text, dim) {
            Ok(q) => set_value(&mut sk, id, q.value / scale),
            Err(_) => unevaluated = true,
        }
    }
    // Live (variables-1125: a Variable that fails): one warning for every dimension whose expression fails.
    if unevaluated {
        problems.push("Some dimension expressions could not be evaluated.".into());
    }
    // Text expressions (Convert to expression): evaluate, and size the box
    // to the evaluated text before solving.
    let mut data = data;
    if data.texts.iter().any(|t| t.expression) {
        for t in std::sync::Arc::make_mut(&mut data).texts.iter_mut().filter(|t| t.expression) {
            match eval_text_expression(ev, &t.text) {
                Ok(v) if !v.trim().is_empty() => {
                    t.text = v;
                    let _ = t.fit_box(&mut sk, t.layout().width);
                }
                Ok(_) => problems.push("The text expression is empty".into()),
                Err(e) => problems.push(e),
            }
        }
    }
    changed.sort();
    changed.dedup();
    let last_solved = sk.clone();
    if changed.len() > 1
        && let Some(opts) = sk.slot_widths_options(&changed)
        && !sk.solve_with(&opts).is_solved()
    {
        sk = last_solved.clone();
    }
    let mut report = match changed.as_slice() {
        [] if held => sk.solve_with(&noshape_sketch::SolveOptions { analyze: !sk.analysis_current(), ..Default::default() }),
        // One new value (a variable, a configuration): placed as live's
        // regeneration does (least change), not as an edit in the editor.
        [one] => {
            sk.scale_slot_for_variable(*one);
            let opts = noshape_sketch::SolveOptions { constructive: true, ..sk.dimension_edit_options(*one) };
            sk.solve_with(&opts)
        }
        // The DOF analysis (fully / under defined) depends on the
        // constraints, not on where a drag moved the geometry: the sketch's
        // cached one is reused while nothing else changed.
        // New values place what they move as live does (constructive).
        _ if sk.analysis_current() => sk.solve_with(&noshape_sketch::SolveOptions { analyze: false, constructive: true, ..Default::default() }),
        _ => sk.solve_with(&noshape_sketch::SolveOptions { constructive: true, ..Default::default() }),
    };
    // Live (qa4 DIM-UNSOLVED-GEOM): a sketch that can't be solved keeps its
    // last solved shape, not the rest solved around the conflict.
    // (Nor one whose solve fails: live errors-1118's triangle with a side typed longer than the other two, the row red.)
    let unsolved = !report.is_solved();
    if unsolved {
        sk = last_solved;
    }
    // Text glyph outlines follow their (solved) text boxes, red when the box is over-defined (live sketch-hover-over-c:
    // a Fixed text dimensioned to the Origin).
    data.add_text_outlines(&mut sk);
    for t in &data.texts {
        use noshape_sketch::ConstraintState as S;
        if !t.box_entities().into_iter().any(|e| report.state(e) == Some(S::OverConstrained)) {
            continue;
        }
        let glyphs: Vec<_> = sk.entities().map(|e| e.id).filter(|e| noshape_sketch::text::glyph_text_id(*e).is_some_and(|g| noshape_sketch::text::glyph_id_base(g) == noshape_sketch::text::glyph_id_base(t.id))).collect();
        report.entity_states.extend(glyphs.into_iter().map(|e| (e, S::OverConstrained)));
    }
    let (regions, imprinted, split) = imprint(ev, &frame, &sk, sk.regions());
    let wires = sk.wires();
    let mut dimension_text = BTreeMap::new();
    for c in sk.constraints() {
        if let Some(v) = c.kind.value() {
            let q = match c.kind {
                ConstraintKind::Angle { .. } | ConstraintKind::ArcAngle { .. } => noshape_units::Quantity::new(v, Dim::ANGLE),
                ConstraintKind::Rho { .. } => noshape_units::Quantity::new(v, Dim::UNITLESS),
                _ => noshape_units::Quantity::new(v, Dim::LENGTH),
            };
            let mut text = noshape_units::format_quantity(q, ev.units);
            if matches!(c.kind, ConstraintKind::Diameter { .. }) {
                text = format!("Ø{text}");
            } else if matches!(c.kind, ConstraintKind::Radius { .. }) {
                text = format!("R{text}");
            }
            if !c.driving {
                text = format!("({text})");
            }
            dimension_text.insert(c.id.0, text);
        }
    }
    if unsolved {
        ev.warnings.push("Sketch could not be solved.".into());
    }
    // Live (spline-image-1125 (4)): a spline whose end lies on its own start without being closed is degenerate; so
    // is one whose end handle has no length (sp466-handle-shorten s33: the start handle's tip dropped on the start).
    let same = |a: &noshape_sketch::EntityId, b: &noshape_sketch::EntityId| sk.point(*a).zip(sk.point(*b)).is_some_and(|(p, q)| (p - q).length() < 1e-9);
    let degenerate = sk.entities().any(|e| match &e.geometry {
        noshape_sketch::Geometry::FitSpline { points, handles: Some((h0, h1)) } => match (points.first(), points.last()) {
            (Some(a), Some(b)) => (a != b && same(a, b)) || same(a, h0) || same(b, h1),
            _ => false,
        },
        _ => false,
    });
    if degenerate {
        problems.push("Some of the geometry intersects itself or is degenerate.".into());
    }
    if !problems.is_empty() {
        ev.warnings.push(problems.join("; "));
    }
    let name = ev.name.to_string();
    ev.ctx.sketches.retain(|s| s.feature != ev.feature);
    let images = data
        .images
        .iter()
        .map(|i| crate::regen::context::SketchResultImage { id: i.id, box_points: i.box_points.clone(), data_base64: i.data_base64.clone() })
        .collect();
    ev.ctx.sketches.push(Arc::new(SketchResult { feature: ev.feature, name, frame, sketch: sk, report, regions, imprinted, split, wires, dimension_text, images, legacy_edge_directions: ev.ctx.legacy_edge_directions, bodies: None }));
    Ok(())
}

/// Entity ids of the face edges imprinted on a sketch (above any sketch entity's; region keys take one more bit).
pub const IMPRINT_ENTITY: u32 = 1 << 30;

/// Whether a sketch entity id is an imprinted face edge's (text boxes' glyph outlines lie above them).
pub fn is_imprint_entity(id: u32) -> bool {
    (IMPRINT_ENTITY..noshape_sketch::text::glyph_id_base(1)).contains(&id)
}

/// Which of a sketch's regions are inner loops, which live's qSketchRegion(…, filterInnerLoops = true) and a sketch row's
/// preselection leave out: a region whose own outline curves are all holes of another region (a piece of an inner
/// region too), or a disc a line joins to another region's outline, inside it (asm-isaac-ball a04711). A piece of a
/// ring the face's edge split off is none (motor-mount-jack). Imprinted regions are never inner nor compared.
pub fn inner_regions(s: &SketchResult) -> Vec<bool> {
    let shown: Vec<usize> = (0..s.regions.len()).filter(|&i| !s.imprinted.get(i).copied().unwrap_or(false)).collect();
    let mut out = vec![false; s.regions.len()];
    for (&i, inner) in shown.iter().zip(inner_among(&shown.iter().map(|&i| &s.regions[i]).collect::<Vec<_>>())) {
        out[i] = inner;
    }
    // (The face's round edge keeps the piece a sketch circle lies on, so a disc on the face's hole has no curve of its
    // own left: the sketch's region it was before the imprint tells. Infento 1dc32b's Extrude 15, a ring round a bore.)
    let by_face = |i: usize| !s.regions[i].outer.sources.iter().any(|x| !is_imprint_entity(x.entity.0));
    if shown.iter().any(|&i| !out[i] && by_face(i)) {
        let whole: Vec<_> = s.split.iter().collect();
        let holes: Vec<_> = whole.iter().zip(inner_among(&whole)).filter(|(_, inner)| *inner).map(|(r, _)| *r).collect();
        for &i in shown.iter().filter(|&&i| by_face(i)) {
            let p = s.regions[i].interior_point();
            out[i] = out[i] || holes.iter().any(|h| h.contains(p));
        }
    }
    out
}

/// [`inner_regions`]' rule among these regions.
fn inner_among(regions: &[&Region]) -> Vec<bool> {
    use std::collections::BTreeSet;
    let n = regions.len();
    let ents = |l: &noshape_sketch::regions::ProfileLoop| l.sources.iter().map(|x| x.entity.0).collect::<BTreeSet<u32>>();
    let outer: Vec<BTreeSet<u32>> = regions.iter().map(|r| ents(&r.outer)).collect();
    let all: Vec<BTreeSet<u32>> = regions.iter().zip(&outer).map(|(r, o)| r.holes.iter().flat_map(&ents).chain(o.iter().copied()).collect()).collect();
    let holes: Vec<BTreeSet<u32>> = all.iter().zip(&outer).map(|(a, o)| a - o).collect();
    let bbox: Vec<_> = regions.iter().map(|r| r.outer.bbox()).collect();
    let own = |e: &u32| !is_imprint_entity(*e);
    let others = |r: usize| (0..n).filter(move |&o| o != r);
    let in_hole_of = |o: usize, mine: &BTreeSet<u32>| !mine.is_empty() && mine.is_subset(&holes[o]);
    let inner_by_own = |r: usize| {
        let mine: BTreeSet<u32> = outer[r].iter().copied().filter(own).collect();
        others(r).any(|o| in_hole_of(o, &mine))
    };
    let within = |r: usize, o: usize| (0..2).all(|i| bbox[r].min[i] > bbox[o].min[i] + 1e-9 && bbox[r].max[i] < bbox[o].max[i] - 1e-9);
    let enclosed = |r: usize| all[r].len() == 1 && all[r].iter().all(own) && others(r).any(|o| all[o].is_superset(&all[r]) && within(r, o));
    let inner = |r: usize| {
        if enclosed(r) {
            return true;
        }
        if outer[r].iter().any(own) {
            return inner_by_own(r);
        }
        others(r).any(|o| inner_by_own(o) && in_hole_of(o, &outer[r]))
    };
    (0..n).map(inner).collect()
}

/// The sketch's regions with its plane's face imprinted, as live unless Disable imprinting: the face's edges split the
/// sketch's own regions, and the face's pieces outside them are regions too (sketch faces that qSketchRegion leaves
/// out). The regions, which of them are such pieces, and the sketch's own regions that were split.
fn imprint(ev: &EvalCtx, frame: &crate::display::PlaneFrame, sk: &noshape_sketch::Sketch, own: Vec<Region>) -> (Vec<Region>, Vec<bool>, Vec<Region>) {
    let plain = |own| (own, Vec::new(), Vec::new());
    let Some(plane) = ev.query("sketchPlane").first().cloned() else { return plain(own) };
    // (Not in a studio saved before imprinting: its references name the regions it had then.)
    if ev.bool("disableImprinting") || noshape_kernel::legacy_topology() {
        return plain(own);
    }
    // A part's face, or another sketch's region (live 1747: "Face of Sketch 2").
    let face = match &plane {
        Reference::Face(_) => ev.resolve_faces(std::slice::from_ref(&plane)).first().and_then(|&(bi, fi)| Some((ev.face_shape(bi, fi).ok()?, Edges::Of(bi)))),
        Reference::SketchRegion { sketch, key } => {
            ev.resolve_region(*sketch, key).and_then(|(s, r)| crate::regen::eval::region_profile(&s, &r, Source::Index(0)).ok()).map(|p| (p.shape, Edges::Named(p.edge_sources)))
        }
        _ => None,
    };
    let Some((face, named)) = face else { return plain(own) };
    let edges = face.edges();
    let mut extra = Vec::new();
    for (i, e) in edges.iter().enumerate() {
        let Some(c) = face_edge_curve(e, frame) else { return plain(own) };
        extra.push((noshape_sketch::EntityId(IMPRINT_ENTITY + i as u32), c));
    }
    let ids: std::collections::HashSet<&noshape_sketch::regions::RegionId> = own.iter().map(|o| &o.id).collect();
    // (A first filter only, `contains` decides: control-point boxes and polygons made once; exact spline boxes and
    // a tessellation per test were most of an imprint, 3-11 ms a sketch on a face.)
    let boxes: Vec<_> = own.iter().map(|o| o.hull_bbox()).collect();
    let testers: Vec<std::cell::OnceCell<noshape_sketch::regions::RegionTester>> = own.iter().map(|_| std::cell::OnceCell::new()).collect();
    // Every closed piece is a region: the face's, those the sketch's curves close with the face's edges off it (live:
    // c2-duct-multipart's Sketch 5 triangles between a dangling line, a diagonal and the face's edge), and a hole's
    // inside, closed by the face's edges alone (live: asm-robotic-arm's Sketch 3 on a frame's face: JPC inside JPG).
    let (mut regions, mut imprinted) = (Vec::new(), Vec::new());
    for r in sk.regions_with(&extra, !crate::regen::std_route::legacy_imprint_arcs()) {
        let inside = ids.contains(&r.id) || {
            let p = r.interior_point();
            own.iter().zip(&boxes).zip(&testers).any(|((o, b), t)| b.contains(p) && t.get_or_init(|| o.tester()).contains(p))
        };
        regions.push(r);
        imprinted.push(!inside);
    }
    let kept: std::collections::HashSet<noshape_sketch::regions::RegionId> = regions.iter().map(|r| r.id.clone()).collect();
    let split = own.into_iter().filter(|o| !kept.contains(&o.id)).collect();
    // The sketch's own regions first, as without imprinting.
    let (mut first, mut pieces): (Vec<_>, Vec<_>) = regions.into_iter().zip(imprinted).partition(|(_, p)| !p);
    first.append(&mut pieces);
    let (mut regions, imprinted): (Vec<Region>, _) = first.into_iter().unzip();
    if !crate::regen::std_route::legacy_imprint_numbers() {
        let names: Vec<Name> = match named {
            Edges::Of(bi) => {
                let body = &ev.ctx.bodies[bi];
                let place = |e| body.shape.index_of(e, noshape_kernel::ShapeType::Edge);
                edges.iter().enumerate().map(|(i, e)| place(e).and_then(|k| body.edges.get(k)).cloned().unwrap_or_else(|| wire(Source::Index(i as u32)))).collect()
            }
            Edges::Named(sources) => sources.into_iter().map(wire).collect(),
        };
        renumber(&mut regions, &imprint_numbers(&names, |f| ev.features.order_of(f)));
    }
    (regions, imprinted, split)
}

/// Where the names of an imprinted face's edges are: a body's, or a sketch region's sides.
enum Edges {
    Of(usize),
    Named(Vec<Source>),
}

fn wire(source: Source) -> Name {
    Arc::new(TopoName::Wire { feature: FeatureId(0), source })
}

/// The name with `of` each feature in it, its sketches too.
fn with_features(n: &Name, of: impl Fn(FeatureId) -> FeatureId) -> Name {
    let source = |s: &mut Source| match s {
        Source::Sketch { sketch, .. } | Source::Region { sketch, .. } => {
            *sketch = of(*sketch);
            true
        }
        _ => false,
    };
    let plain = |n: &Name| {
        let mut new = (**n).clone();
        let drawn = match &mut new {
            TopoName::Face { feature, role: Role::Side(s) | Role::Profile(s) | Role::CapStart(Some(s)) | Role::CapEnd(Some(s)) } | TopoName::Wire { feature, source: s } => {
                *feature = of(*feature);
                source(s)
            }
            _ => false,
        };
        drawn.then(|| Arc::new(new))
    };
    n.remade(plain, &of)
}

/// The numbers of a face's edges among the imprinted ones, by their names, so each keeps its own when a size changes the
/// order the kernel holds them in: a hash of the name without its features' ids (a copy of them, in a pattern or pasted,
/// has others), or the next free number where two share it, the earlier features' first (`place` in the list).
fn imprint_numbers(names: &[Name], place: impl Fn(FeatureId) -> Option<usize>) -> Vec<u32> {
    let span = noshape_sketch::text::glyph_id_base(1) - IMPRINT_ENTITY;
    if names.len() >= span as usize {
        return (0..names.len() as u32).collect();
    }
    let hash = |n: &Name| {
        let text = serde_json::to_vec(&*with_features(n, |_| FeatureId(0))).unwrap_or_default();
        let h = text.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, &b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3));
        ((h ^ (h >> 32)) % u64::from(span)) as u32
    };
    let mut numbers: Vec<u32> = names.iter().map(hash).collect();
    let mut order: Vec<usize> = (0..names.len()).collect();
    let placed = |n: &Name| with_features(n, |f| FeatureId(place(f).map_or(u64::MAX, |p| p as u64)));
    order.sort_by(|&a, &b| numbers[a].cmp(&numbers[b]).then_with(|| placed(&names[a]).cmp(&placed(&names[b]))).then_with(|| names[a].cmp(&names[b])));
    let mut taken: std::collections::HashSet<u32> = std::collections::HashSet::new();
    let shared: Vec<usize> = order.into_iter().filter(|&i| !taken.insert(numbers[i])).collect();
    for i in shared {
        while !taken.insert(numbers[i]) {
            numbers[i] = (numbers[i] + 1) % span;
        }
    }
    numbers
}

/// The regions' imprinted edges, numbered by their places in the face, get `numbers`.
fn renumber(regions: &mut [Region], numbers: &[u32]) {
    let new = |s: &mut noshape_sketch::regions::SegmentSource| {
        if let Some(n) = s.entity.0.checked_sub(IMPRINT_ENTITY).and_then(|i| numbers.get(i as usize)) {
            s.entity.0 = IMPRINT_ENTITY + n;
        }
    };
    for r in regions {
        r.holes.iter_mut().chain([&mut r.outer]).flat_map(|l| &mut l.sources).for_each(new);
        r.id.boundary.iter_mut().for_each(new);
        r.id.boundary.sort();
    }
}

/// A planar face's edge in its sketch: lines and arcs as such, other curves as their exact B-spline.
fn face_edge_curve(edge: &noshape_kernel::Shape, frame: &crate::display::PlaneFrame) -> Option<noshape_sketch::Curve2> {
    if let Some(c) = project_edge(edge, frame) {
        return Some(c);
    }
    let b = edge.edge_bspline().ok()?;
    let ctrl: Vec<_> = b.poles.iter().map(|&p| frame.to_local(p)).collect();
    let flat: Vec<f64> = b.knots.iter().zip(&b.mults).flat_map(|(&t, &m)| std::iter::repeat_n(t, m as usize)).collect();
    if !b.periodic {
        return Some(noshape_sketch::Curve2::Nurbs(noshape_sketch::Nurbs { degree: b.degree as usize, knots: flat, ctrl, weights: b.weights }));
    }
    // A closed edge's periodic curve (a hole's full ellipse or closed spline: asm-isaac-ball a04711's in-context face
    // under Sketch 1) unrolled: its poles and the first `degree` again, its knots continued a period either side.
    let (p, n) = (b.degree as usize, ctrl.len());
    let (&first, &last) = (b.knots.first()?, b.knots.last()?);
    let m0 = *b.mults.first()? as usize;
    let period = last - first;
    let one: Vec<f64> = flat[..flat.len().checked_sub(m0)?].to_vec();
    if one.len() != n || m0 > p + 1 || period <= 0.0 {
        return None;
    }
    let lead = (p + 1 - m0) as isize;
    let knots = (-lead..n as isize + 2 * p as isize + 1 - lead).map(|j| one[j.rem_euclid(n as isize) as usize] + period * j.div_euclid(n as isize) as f64).collect();
    let ctrl = (0..n + p).map(|i| ctrl[i % n]).collect();
    let weights = b.weights.map(|w| (0..n + p).map(|i| w[i % n]).collect());
    Some(noshape_sketch::Curve2::Nurbs(noshape_sketch::Nurbs { degree: p, knots, ctrl, weights }.clamped()))
}

/// Splits `text` at top-level occurrences of `sep` (outside quotes and parentheses).
fn split_top(text: &str, sep: char) -> Vec<String> {
    let (mut out, mut cur, mut depth, mut quoted) = (Vec::new(), String::new(), 0i32, false);
    for ch in text.chars() {
        match ch {
            '"' => quoted = !quoted,
            '(' | '[' if !quoted => depth += 1,
            ')' | ']' if !quoted => depth -= 1,
            c if c == sep && !quoted && depth == 0 => {
                out.push(std::mem::take(&mut cur));
                continue;
            }
            _ => {}
        }
        cur.push(ch);
    }
    out.push(cur);
    out
}

/// `name(argument)`'s argument when the whole of `text` is that one call.
fn call_argument<'a>(text: &'a str, name: &str) -> Option<&'a str> {
    let inner = text.strip_prefix(name)?.strip_prefix('(')?.strip_suffix(')')?;
    let mut depth = 0i32;
    for ch in inner.chars() {
        depth += match ch {
            '(' => 1,
            ')' => -1,
            _ => 0,
        };
        if depth < 0 {
            return None;
        }
    }
    (depth == 0).then_some(inner)
}

/// A number with up to `max` decimals, trailing zeros removed.
fn trim_number(v: f64, max: usize) -> String {
    let s = format!("{v:.max$}");
    if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s }
}

/// Evaluates a sketch text expression: string literals ("..."), numeric
/// expressions (variables, units, functions; unitless results print as
/// numbers, lengths and angles with their unit), `roundToPrecision(x, n)`,
/// `toString(x)` and `~` concatenation (Onshape's text expressions).
pub fn eval_text_expression(ev: &EvalCtx, text: &str) -> Result<String, String> {
    let mut out = String::new();
    for piece in split_top(text, '~') {
        let mut p = piece.trim();
        while let Some(inner) = call_argument(p, "toString") {
            p = inner.trim();
        }
        if p.is_empty() {
            continue;
        }
        if p.len() >= 2 && p.starts_with('"') && p.ends_with('"') {
            out.push_str(&p[1..p.len() - 1].replace("\\\"", "\""));
            continue;
        }
        if let Some(inner) = p.strip_prefix("roundToPrecision(").and_then(|r| r.strip_suffix(')')) {
            let args = split_top(inner, ',');
            if args.len() == 2 {
                let x = ev.eval_text(args[0].trim(), Dim::UNITLESS).map_err(|e| e.message)?.value;
                let n = ev.eval_text(args[1].trim(), Dim::UNITLESS).map_err(|e| e.message)?.value.round().clamp(0.0, 12.0) as usize;
                out.push_str(&format!("{x:.n$}"));
                continue;
            }
        }
        let v = ev
            .eval_text(p, Dim::UNITLESS)
            .map(|q| trim_number(q.value, 6))
            .or_else(|_| ev.eval_text(p, Dim::LENGTH).map(|q| noshape_units::format_quantity(q, ev.units)))
            .or_else(|_| ev.eval_text(p, Dim::ANGLE).map(|q| noshape_units::format_quantity(q, ev.units)))
            .map_err(|e| e.message)?;
        out.push_str(&v);
    }
    Ok(out)
}

/// Project a 3D edge onto a sketch plane (orthogonal projection).
pub fn project_edge(edge: &noshape_kernel::Shape, frame: &crate::display::PlaneFrame) -> Option<noshape_sketch::Curve2> {
    use noshape_kernel as k;
    use noshape_sketch::Curve2;
    let info = edge.edge_info().ok()?;
    match info.curve {
        k::Curve::Line { .. } => Some(Curve2::Line { a: frame.to_local(info.start), b: frame.to_local(info.end) }),
        k::Curve::Circle { center, axis, radius, .. } if axis.normalize().dot(frame.normal).abs() > 1.0 - 1e-9 => {
            let c = frame.to_local(center);
            if info.closed {
                return Some(Curve2::Circle { center: c, radius });
            }
            let ang = |p: glam::DVec3| {
                let d = frame.to_local(p) - c;
                d.y.atan2(d.x)
            };
            // The edge runs CCW around its axis; seen from the sketch normal it is
            // CCW when the axis agrees with the normal.
            let (mut a0, mut a1) = (ang(info.start), ang(info.end));
            if axis.dot(frame.normal) < 0.0 {
                std::mem::swap(&mut a0, &mut a1);
            }
            let mut e = a1;
            while e <= a0 {
                e += std::f64::consts::TAU;
            }
            Some(Curve2::Arc { center: c, radius, start_angle: a0, end_angle: e })
        }
        // An ellipse seen as a circle (a cylinder cut obliquely, seen along its axis: c2-hunting-knife's Sketch 16
        // offsets such an edge as a circle, live): its projected semi-axes equal and perpendicular.
        k::Curve::Ellipse { center, axis, x_dir, major_radius, minor_radius } => {
            let c = frame.to_local(center);
            let u = frame.to_local(center + x_dir.normalize() * major_radius) - c;
            let v = frame.to_local(center + axis.normalize().cross(x_dir.normalize()) * minor_radius) - c;
            let radius = u.length();
            if radius < 1e-12 || (v.length() - radius).abs() > 1e-7 * radius || u.dot(v).abs() > 1e-7 * radius * radius {
                return None;
            }
            if info.closed {
                return Some(Curve2::Circle { center: c, radius });
            }
            let ang = |p: glam::DVec3| {
                let d = frame.to_local(p) - c;
                d.y.atan2(d.x)
            };
            // The edge runs CCW from u to v; seen from the sketch normal it is CCW when u × v is positive.
            let (mut a0, mut a1) = (ang(info.start), ang(info.end));
            if u.perp_dot(v) < 0.0 {
                std::mem::swap(&mut a0, &mut a1);
            }
            let mut e = a1;
            while e <= a0 {
                e += std::f64::consts::TAU;
            }
            Some(Curve2::Arc { center: c, radius, start_angle: a0, end_angle: e })
        }
        _ => None,
    }
}

/// Projection of any edge onto the sketch plane: exact for lines, circles
/// in planes parallel to the sketch and circles seen obliquely (ellipses),
/// sampled (fit spline) otherwise.
pub fn project_edge_any(edge: &noshape_kernel::Shape, frame: &crate::display::PlaneFrame) -> Option<SectionCurve> {
    project_edge_with(edge, frame, true)
}

/// [`project_edge_any`]; with `exact_splines` off a B-spline edge is sampled (a Use made before it was exact: a fit
/// spline through its samples, which keeps following the model).
fn project_edge_with(edge: &noshape_kernel::Shape, frame: &crate::display::PlaneFrame, exact_splines: bool) -> Option<SectionCurve> {
    use glam::{DVec2, DVec3};
    use noshape_kernel as k;
    if let Some(c) = project_edge(edge, frame) {
        return Some(SectionCurve::Exact(c));
    }
    let info = edge.edge_info().ok()?;
    if let k::Curve::Circle { center, axis, x_dir, radius } = info.curve {
        let a = axis.normalize();
        let cos = a.dot(frame.normal).abs();
        if cos > 1e-6 {
            // A circle seen obliquely is an ellipse: the axis direction in
            // the plane foreshortens by cos, the perpendicular stays.
            let c2 = frame.to_local(center);
            let in_plane = frame.normal.cross(a);
            let major3 = if in_plane.length() < 1e-12 { x_dir.normalize() } else { in_plane.normalize() };
            let m2 = frame.to_local(center + major3 * radius) - c2;
            if info.closed {
                return Some(SectionCurve::Exact(noshape_sketch::Curve2::Ellipse { center: c2, major: m2, minor: radius * cos }));
            }
        }
    }
    let t = k::tessellate(edge, 1e-5, 0.05, false).ok()?;
    if t.edges.is_empty() {
        return None;
    }
    let pl: Vec<DVec2> = t.edge_polyline(0).iter().map(|v| frame.to_local(DVec3::new(v[0] as f64, v[1] as f64, v[2] as f64))).collect();
    // An edge seen end-on (normal to the sketch) projects to a point.
    let len: f64 = pl.windows(2).map(|w| (w[1] - w[0]).length()).sum();
    if len < 1e-9 {
        return None;
    }
    // A planar curve seen edge-on (a circle whose plane holds the sketch normal) projects onto a line: that line
    // between its extremes, as live (c2-rings-loft's Sketch 1: a point Coincident with such a circle lies on the line
    // past the circle's extent; sampled, it went back and forth on itself and held the point within it).
    let far = pl.iter().copied().max_by(|a, b| (*a - pl[0]).length().total_cmp(&(*b - pl[0]).length()))?;
    if let Some(d) = (far - pl[0]).try_normalize()
        && pl.iter().all(|p| (*p - pl[0]).perp_dot(d).abs() <= 1e-9 + 1e-7 * len)
    {
        let along = |p: &DVec2| (*p - pl[0]).dot(d);
        let (lo, hi) = pl.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), p| (lo.min(along(p)), hi.max(along(p))));
        // The extremes from the exact geometry (the tessellation's points are single precision: a Use joined to
        // another edge's exact end missed it by 3 nm, c2-fan-blade-sweep's Sketch 5): the edge's ends, a circle's
        // points farthest along the line.
        let mut exact: Vec<DVec2> = vec![frame.to_local(info.start), frame.to_local(info.end)];
        // How far the tessellation may stop short of an exact extreme: a circle's samples (0.05 rad apart) miss its
        // farthest point by up to r (1 - cos 0.05) (c2-valve-config's Sketch 3: an R 56 circle seen edge-on reached
        // 55.990 mm, so its Use missed live's line).
        let mut reach = 1e-6;
        if let k::Curve::Circle { center, axis, radius, .. } = info.curve {
            let d3 = frame.x * d.x + frame.y * d.y;
            let a = axis.normalize();
            if let Some(v) = (d3 - a * a.dot(d3)).try_normalize() {
                exact.extend([frame.to_local(center + v * radius), frame.to_local(center - v * radius)]);
            }
            reach += 1e-5 + radius * (1.0 - 0.05f64.cos());
        }
        let snap = |t: f64| exact.iter().map(along).filter(|e| (e - t).abs() <= reach).min_by(|x, y| (x - t).abs().total_cmp(&(y - t).abs())).unwrap_or(t);
        let foot = |t: f64| exact.iter().find(|p| (along(p) - t).abs() <= 1e-12).copied().unwrap_or(pl[0] + d * t);
        let (lo, hi) = (snap(lo), snap(hi));
        // A whole circle's line ends at its start vertex (its seam; live text23-pin-use-face s17: a pin's top edge,
        // seam at -x as Parasolid's frame, used from Front as (5, 30) to (-5, 30)).
        let (lo, hi) = if (info.start - info.end).length() < 1e-9 { (hi, lo) } else { (lo, hi) };
        return Some(SectionCurve::Exact(noshape_sketch::Curve2::Line { a: foot(lo), b: foot(hi) }));
    }
    // A B-spline or Bézier edge projects exactly: its poles projected, its knots (on 0..1) and weights kept, as live's
    // Use stores it (c2-parting-line-draft-parting-line's Sketch 3: a fit through samples missed the part's parting edge
    // by 0.13 mm, and the Split by its extrusion left slivers).
    if exact_splines
        && matches!(info.curve, k::Curve::BSpline { periodic: false, .. } | k::Curve::Bezier { .. })
        && let Some(n) = projected_nurbs(edge, frame)
    {
        return Some(SectionCurve::Exact(noshape_sketch::Curve2::Nurbs(n)));
    }
    resample(&pl, SECTION_SAMPLES).map(SectionCurve::Sampled)
}

/// A non-periodic B-spline edge's orthogonal projection onto the sketch plane, exact (the projection is affine).
fn projected_nurbs(edge: &noshape_kernel::Shape, frame: &crate::display::PlaneFrame) -> Option<noshape_sketch::Nurbs> {
    let b = edge.edge_bspline().ok()?;
    let (k0, k1) = (*b.knots.first()?, *b.knots.last()?);
    if b.periodic || k1 <= k0 {
        return None;
    }
    let knots = b.knots.iter().zip(&b.mults).flat_map(|(k, m)| std::iter::repeat_n((k - k0) / (k1 - k0), *m as usize)).collect();
    let n = noshape_sketch::Nurbs { degree: b.degree as usize, knots, ctrl: b.poles.iter().map(|p| frame.to_local(*p)).collect(), weights: b.weights };
    n.is_valid().then_some(n)
}

/// Where an edge crosses the sketch plane (Pierce): bracketed on samples along the curve, then halved down on the curve
/// itself (exact on an arc, not on a chord of its tessellation).
pub fn pierce_point(edge: &noshape_kernel::Shape, frame: &crate::display::PlaneFrame) -> Option<glam::DVec2> {
    use glam::DVec3;
    const SAMPLES: usize = 64;
    let info = edge.edge_info().ok()?;
    let h = |p: DVec3| (p - frame.origin).dot(frame.normal);
    let at = |t: f64| edge.point_at(t).ok();
    let (t0, t1) = (info.first_param, info.last_param);
    let mut best: Option<(f64, DVec3, f64)> = None;
    let mut prev: Option<(f64, f64)> = None;
    for i in 0..=SAMPLES {
        let t = t0 + (t1 - t0) * i as f64 / SAMPLES as f64;
        let p = at(t)?;
        let v = h(p);
        if best.is_none_or(|b| v.abs() < b.0) {
            best = Some((v.abs(), p, t));
        }
        if let Some((ta, va)) = prev
            && va * v <= 0.0
            && (va - v).abs() > 1e-15
        {
            let (mut lo, mut hi, mut vlo) = (ta, t, va);
            for _ in 0..80 {
                let m = 0.5 * (lo + hi);
                let vm = h(at(m)?);
                if vlo * vm <= 0.0 {
                    hi = m;
                } else {
                    (lo, vlo) = (m, vm);
                }
            }
            return Some(frame.to_local(at(0.5 * (lo + hi))?));
        }
        prev = Some((t, v));
    }
    // Lines (straight edges) extended to the plane.
    if let noshape_kernel::Curve::Line { .. } = info.curve {
        let d = info.end - info.start;
        let den = d.dot(frame.normal);
        if den.abs() > 1e-12 {
            let s = (frame.origin - info.start).dot(frame.normal) / den;
            return Some(frame.to_local(info.start + d * s));
        }
    }
    // A curve that touches the plane without crossing it (a circle tangent to it, c2-loft-paths-guides' Sketch 5): the
    // touching point, the nearest sample refined.
    let (_, _, tb) = best?;
    let step = (t1 - t0) / SAMPLES as f64;
    let (mut lo, mut hi) = ((tb - step).max(t0), (tb + step).min(t1));
    let dist = |t: f64| at(t).map_or(f64::INFINITY, |p| h(p).abs());
    for _ in 0..100 {
        let (a, b) = (lo + (hi - lo) / 3.0, hi - (hi - lo) / 3.0);
        if dist(a) < dist(b) {
            hi = b;
        } else {
            lo = a;
        }
    }
    let t = 0.5 * (lo + hi);
    (dist(t) < 1e-7).then(|| at(t).map(|p| frame.to_local(p))).flatten()
}

/// Trace of a plane in the sketch plane: a point on it and its direction
/// (sketch coordinates). `None` when the planes are parallel.
pub fn plane_trace(plane: &crate::display::PlaneFrame, frame: &crate::display::PlaneFrame) -> Option<(glam::DVec2, glam::DVec2)> {
    let d3 = frame.normal.cross(plane.normal);
    if d3.length() < 1e-9 {
        return None;
    }
    let d3 = d3.normalize();
    // In-plane direction perpendicular to the trace, towards the other plane.
    let w = frame.normal.cross(d3);
    let den = w.dot(plane.normal);
    if den.abs() < 1e-15 {
        return None;
    }
    let s = (plane.origin - frame.origin).dot(plane.normal) / den;
    let p3 = frame.origin + w * s;
    let p = frame.to_local(p3);
    let d = frame.to_local(p3 + d3) - p;
    Some((p, d.normalize()))
}

/// Move a trace line (external line entity) onto a new trace, keeping its
/// length and centering it at the projection of its old midpoint.
pub fn update_trace(sk: &mut noshape_sketch::Sketch, id: noshape_sketch::EntityId, p: glam::DVec2, d: glam::DVec2) {
    let Some((s, e)) = sk.endpoints(id) else { return };
    let (Some(a), Some(b)) = (sk.point(s), sk.point(e)) else { return };
    let half = ((b - a).length() * 0.5).max(1e-6);
    let m = (a + b) * 0.5;
    let c = p + d * (m - p).dot(d);
    let dir = if (b - a).dot(d) < 0.0 { -d } else { d };
    let _ = sk.set_point(s, c - dir * half);
    let _ = sk.set_point(e, c + dir * half);
}

/// Silhouette curves of a curved face seen normal to the sketch plane
/// (Use silhouette edges): cylinders, cones, spheres and tori whose
/// silhouettes are trackable analytic curves.
pub fn face_silhouettes(face: &noshape_kernel::Shape, frame: &crate::display::PlaneFrame) -> Vec<noshape_sketch::Curve2> {
    use glam::DVec3;
    use noshape_kernel::Surface;
    use noshape_sketch::Curve2;
    let Ok(surf) = face.face_surface() else { return Vec::new() };
    let n = frame.normal;
    // Extent of the face along a 3D direction (from its bounding box corners).
    let extent = |o: DVec3, a: DVec3| -> Option<(f64, f64)> {
        let bb = face.bounding_box(true).ok()?;
        let (lo, hi) = (bb.min, bb.max);
        let mut r = (f64::INFINITY, f64::NEG_INFINITY);
        for i in 0..8 {
            let c = DVec3::new(if i & 1 == 0 { lo.x } else { hi.x }, if i & 2 == 0 { lo.y } else { hi.y }, if i & 4 == 0 { lo.z } else { hi.z });
            let t = (c - o).dot(a);
            r = (r.0.min(t), r.1.max(t));
        }
        Some(r)
    };
    let line = |p: DVec3, q: DVec3| Curve2::Line { a: frame.to_local(p), b: frame.to_local(q) };
    match surf {
        Surface::Cylinder { origin, axis, radius, .. } => {
            let a = axis.normalize();
            let side = n.cross(a);
            if side.length() < 1e-9 {
                // Axis normal to the sketch: the silhouette is the circle.
                return vec![Curve2::Circle { center: frame.to_local(origin), radius }];
            }
            let side = side.normalize() * radius;
            let Some((t0, t1)) = extent(origin, a) else { return Vec::new() };
            // One loop's sense whichever way the axis runs: the second line back (live text23-pin-use-face s10).
            vec![line(origin + side + a * t0, origin + side + a * t1), line(origin - side + a * t1, origin - side + a * t0)]
        }
        Surface::Sphere { center, radius, .. } => vec![Curve2::Circle { center: frame.to_local(center), radius }],
        Surface::Torus { center, axis, major_radius, minor_radius } if axis.normalize().dot(n).abs() > 1.0 - 1e-9 => {
            let c = frame.to_local(center);
            vec![Curve2::Circle { center: c, radius: major_radius + minor_radius }, Curve2::Circle { center: c, radius: (major_radius - minor_radius).abs() }]
        }
        Surface::Cone { axis, half_angle, apex, .. } if axis.normalize().dot(n).abs() < 1e-9 => {
            // Axis in a plane parallel to the sketch: two generators from the apex.
            let a = axis.normalize();
            let side = n.cross(a).normalize();
            let Some((t0, t1)) = extent(apex, a) else { return Vec::new() };
            let (c, s) = (half_angle.cos(), half_angle.sin());
            [1.0, -1.0]
                .iter()
                .map(|k| {
                    let g = a * c + side * (s * *k);
                    let (u0, u1) = (t0.max(0.0) / c, t1 / c);
                    line(apex + g * u0, apex + g * u1)
                })
                .filter(|l| l.length() > 1e-9)
                .collect()
        }
        _ => Vec::new(),
    }
}

/// Update an external entity's geometry in place from a projected curve.
pub fn update_external(sk: &mut noshape_sketch::Sketch, id: noshape_sketch::EntityId, c: &noshape_sketch::Curve2) {
    let external = |sk: &noshape_sketch::Sketch, p: noshape_sketch::EntityId| sk.entity(p).is_some_and(|e| e.external);
    use noshape_sketch::{Curve2, Geometry};
    let Some(e) = sk.entity(id).cloned() else { return };
    match (&e.geometry, c) {
        // An end a Trim or Split cut stays (it's no longer the edge's: not external); live keeps it where its other
        // constraints hold it.
        (Geometry::Line { start, end }, Curve2::Line { a, b }) => {
            // An edge turned round since the sketch was solved (a chamfer's edge senses) keeps the line's way: offsets
            // and distances measured from its side stay on it (qa's cf-surface-pattern: Sketch 7's square 9.144 mm).
            let was = sk.point(*end).zip(sk.point(*start)).map(|(e, s)| e - s);
            let (a, b) = if was.is_some_and(|w| w.dot(*b - *a) < 0.0) { (b, a) } else { (a, b) };
            for (p, q) in [(*start, *a), (*end, *b)] {
                if external(sk, p) {
                    let _ = sk.set_point(p, q);
                }
            }
        }
        (Geometry::Circle { center, .. }, Curve2::Circle { center: c2, radius }) => {
            let _ = sk.set_point(*center, *c2);
            if let Some(ent) = sk.entity_mut(id)
                && let Geometry::Circle { radius: r, .. } = &mut ent.geometry
            {
                *r = *radius;
            }
        }
        (Geometry::Arc { center, start, end }, Curve2::Arc { center: c2, radius, start_angle, end_angle }) => {
            let _ = sk.set_point(*center, *c2);
            for (p, angle) in [(*start, *start_angle), (*end, *end_angle)] {
                if external(sk, p) {
                    let _ = sk.set_point(p, *c2 + glam::DVec2::from_angle(angle) * *radius);
                }
            }
        }
        (Geometry::Ellipse { center, .. }, Curve2::Ellipse { center: c2, major, minor }) => {
            let _ = sk.set_point(*center, *c2);
            if let Some(ent) = sk.entity_mut(id)
                && let Geometry::Ellipse { major: m, minor: n, .. } = &mut ent.geometry
            {
                *m = *major;
                *n = *minor;
            }
        }
        (Geometry::BSpline { control: points, .. }, _) => {
            let Curve2::Nurbs(n) = c else { return };
            let mut points = points.clone();
            // A section's pole count follows the model: its end points stay (constraints hold them), the inner ones
            // are added or dropped.
            if n.ctrl.len() != points.len() && n.ctrl.len() >= 2 && points.len() >= 2 && external(sk, id) {
                let last = points.pop().unwrap_or(id);
                let surplus = points.split_off(points.len().min(n.ctrl.len() - 1));
                while points.len() < n.ctrl.len() - 1 {
                    let Ok(p) = sk.add_entity(Geometry::Point { pos: n.ctrl[points.len()] }, false, true) else { return };
                    points.push(p);
                }
                points.push(last);
                if let Some(Geometry::BSpline { control, .. }) = sk.entity_mut(id).map(|e| &mut e.geometry) {
                    *control = points.clone();
                }
                sk.remove_entities(&surplus);
            }
            if n.ctrl.len() == points.len() {
                for (p, q) in points.iter().zip(&n.ctrl) {
                    let _ = sk.set_point(*p, *q);
                }
                if let Some(ent) = sk.entity_mut(id)
                    && let Geometry::BSpline { degree, knots, weights, .. } = &mut ent.geometry
                {
                    (*degree, *knots, *weights) = (n.degree, n.knots.clone(), n.weights.clone());
                }
            }
        }
        _ => {}
    }
}

/// Number of points of a sampled (free-form) intersection curve.
pub const SECTION_SAMPLES: usize = 13;

/// A section curve: exact (a line, circle, arc or the kernel's B-spline in the sketch plane) or sampled (a curve with
/// no B-spline form, interpolated by a fit spline through [`SECTION_SAMPLES`] points).
#[derive(Clone, Debug, PartialEq)]
pub enum SectionCurve {
    Exact(noshape_sketch::Curve2),
    Sampled(Vec<glam::DVec2>),
}

impl SectionCurve {
    /// [`SECTION_SAMPLES`] points along it, for an Intersection made as a fit spline before sections were exact.
    fn samples(&self) -> Option<Vec<glam::DVec2>> {
        match self {
            SectionCurve::Sampled(p) => Some(p.clone()),
            SectionCurve::Exact(c) => resample(&c.tessellate(1e-7), SECTION_SAMPLES),
        }
    }

    fn mid(&self) -> glam::DVec2 {
        match self {
            SectionCurve::Exact(c) => {
                let (a, b) = c.domain();
                c.point((a + b) * 0.5)
            }
            SectionCurve::Sampled(p) => p[p.len() / 2],
        }
    }
}

/// Intersection of a model face with the sketch plane, as sketch curves.
pub fn section_face(face: &noshape_kernel::Shape, frame: &crate::display::PlaneFrame) -> Result<Vec<SectionCurve>, String> {
    use glam::{DVec2, DVec3};
    let plane = noshape_kernel::Plane::new(frame.origin, frame.normal, frame.x);
    let sec = noshape_kernel::section_plane(face, &plane).map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    for e in sec.edges() {
        if let Some(c) = project_edge(&e, frame) {
            out.push(SectionCurve::Exact(section_line_from_right(c)));
            continue;
        }
        // A free-form section is the kernel's B-spline, exact as live's (manualblend's Sketch 6: a G3 spline joined to
        // a fit through 13 samples could not be solved).
        if let Some(n) = projected_nurbs(&e, frame) {
            out.push(SectionCurve::Exact(noshape_sketch::Curve2::Nurbs(n)));
            continue;
        }
        let Ok(t) = noshape_kernel::tessellate(&e, 1e-5, 0.05, false) else { continue };
        if t.edges.is_empty() {
            continue;
        }
        let pl: Vec<DVec2> = t.edge_polyline(0).iter().map(|v| frame.to_local(DVec3::new(v[0] as f64, v[1] as f64, v[2] as f64))).collect();
        if let Some(pts) = resample(&pl, SECTION_SAMPLES) {
            out.push(SectionCurve::Sampled(pts));
        }
    }
    Ok(out)
}

/// A straight section runs from its end on the sketch's right (the upper one when upright), as live
/// (pi160-int-top: a box's top face, pi160-int-side: its side).
fn section_line_from_right(c: noshape_sketch::Curve2) -> noshape_sketch::Curve2 {
    let noshape_sketch::Curve2::Line { a, b } = c else { return c };
    let right = |p: glam::DVec2, q: glam::DVec2| if (p.x - q.x).abs() > 1e-9 { p.x > q.x } else { p.y > q.y };
    if right(a, b) { c } else { noshape_sketch::Curve2::Line { a: b, b: a } }
}

/// `n` points equally spaced by arc length along a polyline.
fn resample(pl: &[glam::DVec2], n: usize) -> Option<Vec<glam::DVec2>> {
    if pl.len() < 2 || n < 2 {
        return None;
    }
    let mut acc = vec![0.0];
    for w in pl.windows(2) {
        acc.push(acc.last().unwrap() + (w[1] - w[0]).length());
    }
    let total = *acc.last().unwrap();
    if total < 1e-12 {
        return None;
    }
    let mut out = Vec::with_capacity(n);
    let mut j = 0;
    for i in 0..n {
        let s = total * i as f64 / (n - 1) as f64;
        while j + 2 < acc.len() && acc[j + 1] < s {
            j += 1;
        }
        let seg = (acc[j + 1] - acc[j]).max(1e-300);
        out.push(pl[j].lerp(pl[j + 1], ((s - acc[j]) / seg).clamp(0.0, 1.0)));
    }
    Some(out)
}

/// Adds section curves as fixed external sketch geometry. Returns the
/// created curve entities (in section order).
pub fn add_section_curves(sk: &mut noshape_sketch::Sketch, curves: &[SectionCurve]) -> Vec<noshape_sketch::EntityId> {
    let mut out = Vec::new();
    for c in curves {
        match c {
            SectionCurve::Exact(c) => {
                if let Ok(r) = sk.use_external(c)
                    && let Some(&id) = r.created.last()
                {
                    out.push(id);
                }
            }
            SectionCurve::Sampled(pts) => {
                if let Ok(id) = sk.add_fit_spline(pts) {
                    let _ = sk.set_external(id, true);
                    out.push(id);
                }
            }
        }
    }
    out
}

/// Updates intersection entities from freshly computed section curves,
/// matching each entity to the nearest compatible new curve. Returns the
/// number of entities that found no match.
pub fn update_intersection(sk: &mut noshape_sketch::Sketch, entities: &[u32], curves: &[SectionCurve]) -> usize {
    use noshape_sketch::{Curve2, EntityId, EntityKind, Geometry};
    let mut used = vec![false; curves.len()];
    let mut lost = 0;
    for &e in entities {
        let id = EntityId(e);
        let (Some(kind), Some(old)) = (sk.kind(id), sk.curve(id)) else { continue };
        let (a, b) = old.domain();
        let old_mid = old.point((a + b) * 0.5);
        let compatible = |c: &SectionCurve| match (kind, c) {
            (EntityKind::Line, SectionCurve::Exact(Curve2::Line { .. })) => true,
            (EntityKind::Circle, SectionCurve::Exact(Curve2::Circle { .. })) => true,
            (EntityKind::Arc, SectionCurve::Exact(Curve2::Arc { .. })) => true,
            (EntityKind::BSpline, SectionCurve::Exact(Curve2::Nurbs(_))) => true,
            (EntityKind::FitSpline, c) => c.samples().is_some_and(|p| sk.entity(id).is_some_and(|en| en.point_refs().len() == p.len())),
            _ => false,
        };
        let best = curves
            .iter()
            .enumerate()
            .filter(|(i, c)| !used[*i] && compatible(c))
            .min_by(|x, y| (x.1.mid() - old_mid).length().total_cmp(&(y.1.mid() - old_mid).length()));
        let Some((i, c)) = best else {
            lost += 1;
            continue;
        };
        used[i] = true;
        match (kind, c) {
            // A sketch saved while free-form sections were sampled takes the exact curve now, as a new one would.
            (EntityKind::FitSpline, SectionCurve::Exact(n @ Curve2::Nurbs(nurbs))) if sk.entity(id).is_some_and(|en| en.external) => {
                let Some(points) = sk.entity(id).and_then(|en| match &en.geometry {
                    Geometry::FitSpline { points, handles: None } => Some(points.clone()),
                    _ => None,
                }) else {
                    continue;
                };
                if let Some(en) = sk.entity_mut(id) {
                    en.geometry = Geometry::BSpline { control: points, degree: nurbs.degree, knots: nurbs.knots.clone(), weights: nurbs.weights.clone() };
                }
                update_external(sk, id, n);
            }
            (EntityKind::FitSpline, c) => {
                let refs = sk.entity(id).map(|en| en.point_refs()).unwrap_or_default();
                for (p, q) in refs.iter().zip(c.samples().unwrap_or_default()) {
                    let _ = sk.set_point(*p, q);
                }
            }
            (_, SectionCurve::Exact(c)) => update_external(sk, id, c),
            _ => {}
        }
    }
    lost
}

#[cfg(test)]
mod text_expression_tests {
    /// Live pi160-int-top / pi160-int-side: a box's top and side faces sectioned by the Front plane run from the
    /// sketch's right (x 30 to -10 on the top, z 10 to -10 on the side), whatever way the kernel's section edge runs.
    #[test]
    fn a_straight_section_runs_from_the_sketchs_right() {
        use glam::{DVec2, DVec3};
        let frame = crate::display::PlaneFrame::FRONT;
        let solid = noshape_kernel::make_box_corners(DVec3::new(-0.01, -0.005, -0.01), DVec3::new(0.03, 0.015, 0.01)).unwrap();
        let line = |at: DVec3| {
            let face = solid.faces().into_iter().find(|f| (f.centroid().unwrap() - at).length() < 1e-9).unwrap();
            match super::section_face(&face, &frame).unwrap().as_slice() {
                [super::SectionCurve::Exact(noshape_sketch::Curve2::Line { a, b })] => (*a, *b),
                other => panic!("{} curves", other.len()),
            }
        };
        let near = |p: DVec2, q: DVec2| (p - q).length() < 1e-9;
        let (a, b) = line(DVec3::new(0.01, 0.005, 0.01));
        assert!(near(a, DVec2::new(0.03, 0.01)) && near(b, DVec2::new(-0.01, 0.01)), "{a} {b}");
        let (a, b) = line(DVec3::new(0.03, 0.005, 0.0));
        assert!(near(a, DVec2::new(0.03, 0.01)) && near(b, DVec2::new(0.03, -0.01)), "{a} {b}");
    }

    /// c2-loft-paths-guides' Sketch 5 (plane x = -50.8 mm): its PIERCE targets are circles of r 50.8 about x = 0 that
    /// only touch the plane: the touching point (it was none: no sample crossed it).
    #[test]
    fn a_circle_touching_the_plane_pierces_it_where_it_touches() {
        let frame = crate::display::PlaneFrame { origin: glam::DVec3::new(-0.0508, 0.0, 0.0), ..crate::display::PlaneFrame::RIGHT };
        // Turned off the samples: its touching point between two of them.
        for turn in [0.0f64, 0.0123] {
            let axis = glam::DVec3::new(0.0, (1.0 - turn * turn).sqrt(), 0.0) + glam::DVec3::new(0.0, 0.0, turn);
            let edge = noshape_kernel::make_circle(glam::DVec3::new(0.0, 0.254, 0.0), axis.normalize(), 0.0508).unwrap();
            let p = super::pierce_point(&edge, &frame).expect("where it touches");
            assert!((frame.to_world(p) - glam::DVec3::new(-0.0508, 0.254, 0.0)).length() < 1e-6, "{p}");
        }
    }

    /// Live text23-pin-use-face s10: Use on a pin's side (r 5, 30 tall on Top) from Front gives (-5,0)-(-5,30) and
    /// (5,30)-(5,0), whichever way its axis runs.
    #[test]
    fn a_cylinders_silhouette_lines_run_round_one_loop() {
        use glam::{DVec2, DVec3};
        for (z, normal) in [(0.0, DVec3::Z), (0.03, DVec3::NEG_Z)] {
            let solid = noshape_kernel::make_cylinder(&noshape_kernel::Plane::new(DVec3::new(0.0, 0.0, z), normal, DVec3::X), 0.005, 0.03, std::f64::consts::TAU).unwrap();
            let side = solid.faces().into_iter().find(|f| !f.is_planar()).expect("the side");
            let mut got: Vec<(DVec2, DVec2)> = super::face_silhouettes(&side, &crate::display::PlaneFrame::FRONT)
                .into_iter()
                .map(|c| match c {
                    noshape_sketch::Curve2::Line { a, b } => (a, b),
                    c => panic!("{c:?}"),
                })
                .collect();
            got.sort_by(|p, q| p.0.x.total_cmp(&q.0.x));
            let want = [(DVec2::new(-0.005, 0.0), DVec2::new(-0.005, 0.03)), (DVec2::new(0.005, 0.03), DVec2::new(0.005, 0.0))];
            assert_eq!(got.len(), 2, "{got:?}");
            assert!(got.iter().zip(&want).all(|(g, w)| (g.0 - w.0).length() < 1e-9 && (g.1 - w.1).length() < 1e-9), "axis {normal}: {got:?}");
        }
    }

    use super::*;

    #[test]
    fn splits_concatenations_outside_quotes_and_calls() {
        assert_eq!(split_top(r#""a ~ b" ~ #x ~ f(1 ~ 2)"#, '~'), vec![r#""a ~ b" "#, " #x ", " f(1 ~ 2)"]);
        assert_eq!(split_top("roundToPrecision(#l / in, 3)", ','), vec!["roundToPrecision(#l / in, 3)"]);
        assert_eq!(trim_number(2.500, 6), "2.5");
        assert_eq!(trim_number(3.0, 6), "3");
        assert_eq!(call_argument("toString(roundToPrecision(#t / mm, 0))", "toString"), Some("roundToPrecision(#t / mm, 0)"));
        assert_eq!(call_argument("toString(#a) + toString(#b)", "toString"), None);
    }

    #[test]
    fn ellipse_diameter_expressions_regenerate_as_radii() {
        use crate::configuration::ConfigValues;
        use crate::partstudio::PartStudio;
        use crate::reference::{DatumPlane, Reference};
        use crate::regen::{RegenOptions, Regenerator};
        use crate::sketch_feature::SketchData;
        let units = noshape_units::UnitPrefs::default();
        let mut sk = noshape_sketch::Sketch::new();
        let e = sk.add_ellipse(glam::DVec2::ZERO, glam::DVec2::new(0.01, 0.0), 0.005);
        let cid = sk.add_constraint(ConstraintKind::EllipseRadius { ellipse: e, major: true, value: 0.01 }).unwrap();
        let mut data = SketchData { sketch: sk, ..Default::default() };
        // Typed as a diameter (Onshape shows ellipse axes as diameters).
        data.dimension_exprs.insert(cid.0, noshape_units::ExprValue::new("2 * 15 mm"));
        let mut ps = PartStudio::new();
        let mut f = ps.new_feature("sketch", &units).unwrap();
        f.params.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
        f.params.set("sketch", ParamValue::Sketch(std::sync::Arc::new(data)));
        ps.features.push(f);
        let r = Regenerator::new().regenerate(&ps, &ConfigValues::default(), &units, &RegenOptions::default());
        let solved = &r.context.sketches[0].sketch;
        let v = solved.constraint(cid).unwrap().kind.value().unwrap();
        assert!((v - 0.015).abs() < 1e-12, "stored radius = typed diameter / 2, got {v}");
    }

    /// Live sketch-dim-typed-negative: a line's length typed "-10 mm" regenerates as the flipped line, 10 long.
    #[test]
    fn a_lines_negative_length_regenerates_as_the_flipped_line() {
        use crate::configuration::ConfigValues;
        use crate::partstudio::PartStudio;
        use crate::reference::{DatumPlane, Reference};
        use crate::regen::{RegenOptions, Regenerator};
        use crate::sketch_feature::SketchData;
        let units = noshape_units::UnitPrefs::default();
        let mut sk = noshape_sketch::Sketch::new();
        let l = sk.add_line(glam::DVec2::ZERO, glam::DVec2::new(-0.01, 0.0));
        let cid = sk.add_constraint(ConstraintKind::Length { curve: l, value: 0.01 }).unwrap();
        let mut data = SketchData { sketch: sk, ..Default::default() };
        data.dimension_exprs.insert(cid.0, noshape_units::ExprValue::new("-10 mm"));
        let mut ps = PartStudio::new();
        let mut f = ps.new_feature("sketch", &units).unwrap();
        f.params.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
        f.params.set("sketch", ParamValue::Sketch(std::sync::Arc::new(data)));
        ps.features.push(f);
        let r = Regenerator::new().regenerate(&ps, &ConfigValues::default(), &units, &RegenOptions::default());
        let solved = &r.context.sketches[0].sketch;
        assert_eq!(solved.constraint(cid).unwrap().kind.value(), Some(0.01));
        let c = solved.curve(l).unwrap();
        assert!((c.length() - 0.01).abs() < 1e-9 && c.end_point().x < 0.0, "the flipped line stays, got {:?}", c.end_point());
    }

    #[test]
    fn a_negative_distance_between_two_points_regenerates_without_moving_them() {
        use crate::configuration::ConfigValues;
        use crate::partstudio::PartStudio;
        use crate::reference::{DatumPlane, Reference};
        use crate::regen::{RegenOptions, Regenerator};
        use crate::sketch_feature::SketchData;
        let units = noshape_units::UnitPrefs::default();
        let mut sk = noshape_sketch::Sketch::new();
        let ends = [glam::DVec2::ZERO, glam::DVec2::new(0.016, -0.012)];
        let [a, b] = ends.map(|p| sk.add_point(p));
        let cid = sk.add_constraint(ConstraintKind::Distance { a, b, value: 0.02, mode: noshape_sketch::DistanceMode::Minimum }).unwrap();
        let mut data = SketchData { sketch: sk, ..Default::default() };
        data.dimension_exprs.insert(cid.0, noshape_units::ExprValue::new("-20 mm"));
        let mut ps = PartStudio::new();
        let mut f = ps.new_feature("sketch", &units).unwrap();
        f.params.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
        f.params.set("sketch", ParamValue::Sketch(std::sync::Arc::new(data)));
        ps.features.push(f);
        let r = Regenerator::new().regenerate(&ps, &ConfigValues::default(), &units, &RegenOptions::default());
        let solved = &r.context.sketches[0].sketch;
        assert_eq!(solved.constraint(cid).unwrap().kind.value(), Some(0.02));
        for (p, was) in [a, b].into_iter().zip(ends) {
            assert!((solved.point(p).unwrap() - was).length() < 1e-9, "the Point stays, got {:?}", solved.point(p));
        }
    }

    /// live2 01-01 (arm, elbow, side): a shape follows the drawn sketch and the present values, never the way there: past
    /// its turning point refused with the drawn points, back from it on the drawn side.
    #[test]
    fn a_sketch_with_two_solutions_returns_to_its_drawn_side() {
        use crate::configuration::ConfigValues;
        use crate::partstudio::PartStudio;
        use crate::reference::{DatumPlane, Reference};
        use crate::regen::{RegenOptions, Regenerator};
        use crate::sketch_feature::SketchData;
        use noshape_sketch::{EntityId, Sketch};
        fn v(x: f64, y: f64) -> glam::DVec2 {
            glam::DVec2::new(x, y) * 1e-3
        }
        let units = noshape_units::UnitPrefs::default();
        let start = || {
            let mut sk = Sketch::new();
            let origin = sk.add_point(glam::DVec2::ZERO);
            sk.set_external(origin, true).unwrap();
            (sk, origin)
        };
        // (The watched points, the sized dimension's drawn value and its change at 1.)
        let arm = || {
            let (mut sk, origin) = start();
            let l = sk.add_line(glam::DVec2::ZERO, v(16.0, 12.0));
            let (a, b) = sk.endpoints(l).unwrap();
            sk.add_constraint(ConstraintKind::Coincident { a, b: origin }).unwrap();
            sk.add_constraint(ConstraintKind::Length { curve: l, value: 0.02 }).unwrap();
            let d = sk.add_constraint(ConstraintKind::VerticalDistance { a: origin, b, value: 0.012 }).unwrap();
            (sk, vec![b], d, 12.0, 8.0)
        };
        let elbow = || {
            let (mut sk, origin) = start();
            let p = [v(0.0, 0.0), v(12.0, 16.0), v(24.0, 0.0)].map(|q| sk.add_point(q));
            for k in 0..2 {
                let l = sk.add_line_between(p[k], p[k + 1]).unwrap();
                sk.add_constraint(ConstraintKind::Length { curve: l, value: 0.02 }).unwrap();
            }
            sk.add_constraint(ConstraintKind::Coincident { a: p[0], b: origin }).unwrap();
            sk.add_constraint(ConstraintKind::Horizontal { a: p[2], b: Some(origin) }).unwrap();
            let d = sk.add_constraint(ConstraintKind::HorizontalDistance { a: origin, b: p[2], value: 0.024 }).unwrap();
            (sk, vec![p[1], p[2]], d, 24.0, 16.0)
        };
        let side = || {
            let (mut sk, origin) = start();
            let (wall, bar) = (sk.add_line(v(10.0, 0.0), v(10.0, 20.0)), sk.add_line(v(15.0, 5.0), v(15.0, 12.0)));
            let ((w, _), (b, _)) = (sk.endpoints(wall).unwrap(), sk.endpoints(bar).unwrap());
            for (l, mm) in [(wall, 0.02), (bar, 0.007)] {
                sk.add_constraint(ConstraintKind::Vertical { a: l, b: None }).unwrap();
                sk.add_constraint(ConstraintKind::Length { curve: l, value: mm }).unwrap();
            }
            sk.add_constraint(ConstraintKind::Horizontal { a: w, b: Some(origin) }).unwrap();
            sk.add_constraint(ConstraintKind::VerticalDistance { a: origin, b, value: 0.005 }).unwrap();
            sk.add_constraint(ConstraintKind::Distance { a: bar, b: wall, value: 0.005, mode: noshape_sketch::DistanceMode::Minimum }).unwrap();
            let d = sk.add_constraint(ConstraintKind::HorizontalDistance { a: origin, b: w, value: 0.01 }).unwrap();
            (sk, vec![w, b], d, 10.0, 20.0)
        };
        type Live = fn(f64) -> Vec<(f64, f64)>;
        let arm_live: Live = |t| vec![if t > 1.0 { (16.0, 12.0) } else { let h = 12.0 + 8.0 * t; ((400.0 - h * h).max(0.0).sqrt(), h) }];
        let elbow_live: Live = |t| if t > 1.0 { vec![(12.0, 16.0), (24.0, 0.0)] } else { let h = 12.0 + 8.0 * t; vec![(h, (400.0 - h * h).max(0.0).sqrt()), (2.0 * h, 0.0)] };
        let side_live: Live = |t| vec![(10.0 + 20.0 * t, 0.0), (15.0 + 20.0 * t, 5.0)];
        type Made = (Sketch, Vec<EntityId>, ConstraintId, f64, f64);
        let cases: [(&str, Made, Live, bool); 3] = [("arm", arm(), arm_live, true), ("elbow", elbow(), elbow_live, true), ("side", side(), side_live, false)];
        for (name, (sk, watched, dim, drawn, by), live, turns) in cases {
            for order in [&[1.0, 0.0][..], &[0.5], &[0.25, 0.5, 0.75, 1.0, 0.0], &[1.2, 1.0, 0.5, 0.0]] {
                let mut ps = PartStudio::new();
                let mut f = ps.new_feature("sketch", &units).unwrap();
                f.params.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
                ps.features.push(f);
                let mut regen = Regenerator::new();
                for &t in order {
                    let mut data = SketchData { sketch: sk.clone(), ..Default::default() };
                    data.dimension_exprs.insert(dim.0, noshape_units::ExprValue::new(format!("{drawn} mm + {by} mm * {t}")));
                    ps.features[0].params.set("sketch", ParamValue::Sketch(std::sync::Arc::new(data)));
                    let r = regen.regenerate(&ps, &ConfigValues::default(), &units, &RegenOptions::default());
                    let now = &r.context.sketches[0];
                    assert_eq!(now.report.is_solved(), !(turns && t > 1.0), "{name} {order:?} at {t}: {:?}", now.report.status);
                    for (p, (x, y)) in watched.iter().zip(live(t)) {
                        let at = now.sketch.point(*p).unwrap();
                        // (Where the two solutions meet, a length right to 1e-10 m leaves the point 1e-6 m to either side.)
                        let near = if turns && t == 1.0 { 2e-6 } else { 1e-7 };
                        assert!(at.distance(v(x, y)) < near, "{name} {order:?} at {t}: {:.6} is not live's ({x}, {y})", at * 1e3);
                    }
                }
            }
        }
    }

    /// Live (qa4 DIM-UNSOLVED-GEOM): a dimension set against an Equal keeps
    /// the last solved shape and is listed with the conflict (red).
    #[test]
    fn unsolvable_sketch_keeps_its_last_solved_shape() {
        use crate::configuration::ConfigValues;
        use crate::partstudio::PartStudio;
        use crate::reference::{DatumPlane, Reference};
        use crate::regen::{RegenOptions, Regenerator};
        use crate::sketch_feature::SketchData;
        let units = noshape_units::UnitPrefs::default();
        let mut sk = noshape_sketch::Sketch::new();
        let a = sk.add_line(glam::DVec2::new(0.0, 0.0), glam::DVec2::new(0.0, 0.032));
        let b = sk.add_line(glam::DVec2::new(0.02, 0.0), glam::DVec2::new(0.02, 0.032));
        let lb = sk.add_constraint(ConstraintKind::Length { curve: b, value: 0.032 }).unwrap();
        sk.add_constraint(ConstraintKind::Vertical { a, b: None }).unwrap();
        sk.add_constraint(ConstraintKind::Vertical { a: b, b: None }).unwrap();
        sk.add_constraint(ConstraintKind::Length { curve: a, value: 0.032 }).unwrap();
        sk.add_constraint(ConstraintKind::Equal { a, b }).unwrap();
        // (Both lengths and the Equal already over-define it, as in live.)
        assert!(!sk.solve().is_solved());
        sk.set_dimension_value(lb, 0.05).unwrap();
        let mut ps = PartStudio::new();
        let mut f = ps.new_feature("sketch", &units).unwrap();
        f.params.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
        f.params.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })));
        ps.features.push(f);
        let r = Regenerator::new().regenerate(&ps, &ConfigValues::default(), &units, &RegenOptions::default());
        let res = &r.context.sketches[0];
        assert!(res.report.conflicting().contains(&lb), "{:?}", res.report.status);
        let len = res.sketch.curve(b).unwrap().length();
        assert!((len - 0.032).abs() < 1e-12, "the last solved shape stays: {len}");
    }

    /// c2-hunting-knife's Sketch 6 (Extrude 3's groove, mirrored about a plane, its arc started on Extrude 1's top
    /// edge): the used edge 0.02 mm higher moves the groove 0.02 mm, not 2.3 mm along the edge (live knife-depth-1125:
    /// arc start (4, 2.02), line end (75, 1.3069), all 52 rows OK).
    #[test]
    fn a_mirrored_profile_follows_its_used_edge_by_the_least_change() {
        use crate::configuration::ConfigValues;
        use crate::partstudio::PartStudio;
        use crate::reference::{DatumPlane, Reference};
        use crate::regen::{RegenOptions, Regenerator};
        use crate::sketch_feature::SketchData;
        use noshape_sketch::{Curve2, DistanceMode, EntityId};
        let units = noshape_units::UnitPrefs::default();
        let m = |x: f64, y: f64| glam::DVec2::new(x * 1e-3, y * 1e-3);
        let mut sk = noshape_sketch::Sketch::new();
        let edge = *sk.use_external(&Curve2::Line { a: m(-5.0, 2.0), b: m(80.0, 2.0) }).unwrap().created.last().unwrap();
        let axis = *sk.use_external(&Curve2::Line { a: m(-5.0, 0.0), b: m(80.0, 0.0) }).unwrap().created.last().unwrap();
        let p0 = sk.add_point(m(4.742366115, 1.9));
        let p1 = sk.add_point(m(75.0, 1.286870918));
        let slope = sk.add_line_between(p0, p1).unwrap();
        let c = sk.add_point(m(4.768545721, 4.899885769));
        let p4 = sk.add_point(m(4.0, 2.0));
        let arc = sk.add_arc_between(c, p4, p0).unwrap();
        let p7 = sk.add_point(m(75.0, 2.0));
        let top = sk.add_line_between(p4, p7).unwrap();
        let end = sk.add_line_between(p7, p1).unwrap();
        let q7 = sk.add_point(m(75.0, -2.0));
        let q1 = sk.add_point(m(75.0, -1.286870918));
        let end2 = sk.add_line_between(q7, q1).unwrap();
        let qc = sk.add_point(m(4.768545721, -4.899885769));
        let q0 = sk.add_point(m(4.742366115, -1.9));
        let q4 = sk.add_point(m(4.0, -2.0));
        let arc2 = sk.add_arc_between(qc, q0, q4).unwrap();
        let slope2 = sk.add_line_between(q0, q1).unwrap();
        let top2 = sk.add_line_between(q4, q7).unwrap();
        for k in [
            ConstraintKind::Horizontal { a: top, b: None },
            ConstraintKind::Vertical { a: end2, b: None },
            ConstraintKind::Tangent { a: arc, b: slope },
            ConstraintKind::Coincident { a: edge, b: p4 },
            ConstraintKind::Vertical { a: p7, b: Some(p1) },
            ConstraintKind::Radius { curve: arc, value: 3e-3 },
            ConstraintKind::Distance { a: edge, b: p0, value: 0.1e-3, mode: DistanceMode::Center },
            ConstraintKind::Angle { a: edge, b: slope, value: 0.5f64.to_radians() },
        ] {
            sk.add_constraint(k).unwrap();
        }
        for (a, b) in [(end, end2), (p7, q7), (p1, q1), (arc, arc2), (p0, q0), (p4, q4), (slope, slope2), (top, top2)] {
            sk.add_constraint(ConstraintKind::Symmetric { a, b, axis }).unwrap();
        }
        assert!(sk.solve().is_solved());
        let mut ps = PartStudio::new();
        let mut plane = ps.new_feature("cPlane", &units).unwrap();
        plane.params.set("entities", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
        plane.params.set("cplaneType", ParamValue::Enum("OFFSET".into()));
        plane.params.set("offset", ParamValue::Expr(noshape_units::ExprValue::new("2 mm")));
        let plane_id = plane.id;
        ps.features.push(plane);
        let mut f = ps.new_feature("sketch", &units).unwrap();
        f.params.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Front)]));
        let external_refs = [(edge, Reference::FeaturePlane(plane_id)), (axis, Reference::Plane(DatumPlane::Top))].map(|(e, r): (EntityId, _)| (e.0, r));
        f.params.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, external_refs: external_refs.into(), ..Default::default() })));
        ps.features.push(f);
        let at = |ps: &PartStudio| {
            let r = Regenerator::new().regenerate(ps, &ConfigValues::default(), &units, &RegenOptions::default());
            let res = &r.context.sketches[0];
            assert!(res.report.is_solved(), "{:?}", res.report.status);
            [p4, p1].map(|p| res.sketch.point(p).unwrap() * 1e3)
        };
        let before = at(&ps);
        assert!((before[0] - glam::DVec2::new(4.0, 2.0)).length() < 1e-6, "{before:?}");
        ps.features[0].params.set("offset", ParamValue::Expr(noshape_units::ExprValue::new("2.02 mm")));
        let after = at(&ps);
        assert!((after[0] - glam::DVec2::new(4.0, 2.02)).length() < 1e-3, "the arc's start slid: {after:?}");
        assert!((after[1].y - 1.3069).abs() < 1e-3 && (after[1].x - 75.0).abs() < 0.01, "{after:?}");
    }

    /// Live snaph-madeup: a shape without a place of its own goes along with the two points of a sketch below that it
    /// hangs on. With only one of them moved it stays by the other.
    #[test]
    fn a_shape_goes_along_with_the_points_of_a_sketch_below() {
        use crate::configuration::ConfigValues;
        use crate::partstudio::PartStudio;
        use crate::reference::{DatumPlane, Reference};
        use crate::regen::{RegenOptions, Regenerator};
        use crate::sketch_feature::SketchData;
        let units = noshape_units::UnitPrefs::default();
        let m = |x: f64, y: f64| glam::DVec2::new(x * 1e-3, y * 1e-3);
        let mut ps = PartStudio::new();
        let sketch = |ps: &mut PartStudio, data: SketchData| {
            let mut f = ps.new_feature("sketch", &units).unwrap();
            let id = f.id;
            f.params.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
            f.params.set("sketch", ParamValue::Sketch(std::sync::Arc::new(data)));
            ps.features.push(f);
            id
        };
        let below = |a: f64, b: f64| {
            let mut sk = noshape_sketch::Sketch::new();
            let ids = [(a, 0.0), (b, 0.0)].map(|(x, y)| sk.add_point(m(x, y)).0);
            (SketchData { sketch: sk, ..Default::default() }, ids)
        };
        let (data, points) = below(9.0, 6.0);
        let sid = sketch(&mut ps, data);
        let mut sk = noshape_sketch::Sketch::new();
        let p = [(9.0, 0.0), (6.0, 0.0), (9.0, -3.0), (6.0, -3.5), (7.5, -8.0)].map(|(x, y)| sk.add_point(m(x, y)));
        for e in &p[..2] {
            sk.set_external(*e, true).unwrap();
        }
        for (a, b) in [(0, 2), (1, 3), (2, 3), (2, 4), (4, 3)] {
            sk.add_line_between(p[a], p[b]).unwrap();
        }
        let external_refs = [0, 1].map(|i| (p[i].0, Reference::SketchEntity { sketch: sid, entity: points[i] }));
        sketch(&mut ps, SketchData { sketch: sk, external_refs: external_refs.into(), ..Default::default() });
        for (a, b, by) in [(9.0, 6.0, 0.0), (11.4, 8.4, 2.4), (4.0, 1.0, -5.0), (11.4, 6.0, 0.0)] {
            ps.features[0].params.set("sketch", ParamValue::Sketch(std::sync::Arc::new(below(a, b).0)));
            let r = Regenerator::new().regenerate(&ps, &ConfigValues::default(), &units, &RegenOptions::default());
            let res = &r.context.sketches[1];
            assert!(res.report.is_solved(), "{:?}", res.report.status);
            let now = p.map(|e| res.sketch.point(e).unwrap() * 1e3);
            let want = [(a, 0.0), (b, 0.0), (9.0 + by, -3.0), (6.0 + by, -3.5), (7.5 + by, -8.0)];
            for (q, (x, y)) in now.iter().zip(want) {
                assert!(q.distance(glam::DVec2::new(x, y)) < 1e-6, "points at {a} and {b}: {q} instead of ({x}, {y})");
            }
        }
    }

    /// Live errors-1118: a triangle with two 100 mm sides and the third typed 300 can't be solved: the row says so
    /// ("Sketch could not be solved.", ours said nothing) and the last shape stays.
    #[test]
    fn a_sketch_whose_solve_fails_says_so() {
        use crate::configuration::ConfigValues;
        use crate::partstudio::PartStudio;
        use crate::reference::{DatumPlane, Reference};
        use crate::regen::{RegenOptions, Regenerator};
        use crate::sketch_feature::SketchData;
        use glam::DVec2;
        let units = noshape_units::UnitPrefs::default();
        let mut sk = noshape_sketch::Sketch::new();
        let p: Vec<_> = [DVec2::new(0.0, 0.0), DVec2::new(0.1, 0.0), DVec2::new(0.05, 0.0866)].iter().map(|q| sk.add_point(*q)).collect();
        let a = sk.add_line_between(p[0], p[1]).unwrap();
        let b = sk.add_line_between(p[1], p[2]).unwrap();
        let c = sk.add_line_between(p[2], p[0]).unwrap();
        sk.add_constraint(ConstraintKind::Length { curve: a, value: 0.1 }).unwrap();
        sk.add_constraint(ConstraintKind::Length { curve: b, value: 0.1 }).unwrap();
        let lc = sk.add_constraint(ConstraintKind::Length { curve: c, value: 0.1 }).unwrap();
        assert!(sk.solve().is_solved());
        let before = sk.curve(c).unwrap().length();
        sk.set_dimension_value(lc, 0.3).unwrap();
        let mut ps = PartStudio::new();
        let mut f = ps.new_feature("sketch", &units).unwrap();
        let id = f.id;
        f.params.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
        f.params.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })));
        ps.features.push(f);
        let r = Regenerator::new().regenerate(&ps, &ConfigValues::default(), &units, &RegenOptions::default());
        let st = r.display.feature_state(id).unwrap();
        assert!(st.message.as_deref().is_some_and(|m| m.contains("Sketch could not be solved.")), "{st:?}");
        assert!((r.context.sketches[0].sketch.curve(c).unwrap().length() - before).abs() < 1e-9, "the last shape stays");
    }

    /// Live mistakes-1125: a rectangle dimensioned 40 x 20 with a third length on its opposite side, conflicting (30)
    /// or only redundant (40), fails as a whole: the row red with "Sketch could not be solved.".
    #[test]
    fn an_over_defining_or_redundant_dimension_fails_the_sketch() {
        use crate::configuration::ConfigValues;
        use crate::display::FeatureStatus;
        use crate::partstudio::PartStudio;
        use crate::reference::{DatumPlane, Reference};
        use crate::regen::{RegenOptions, Regenerator};
        use crate::sketch_feature::SketchData;
        use glam::DVec2;
        let units = noshape_units::UnitPrefs::default();
        for top in [0.03, 0.04] {
            let mut sk = noshape_sketch::Sketch::new();
            let p: Vec<_> = [(0.0, 0.0), (0.04, 0.0), (0.04, 0.02), (0.0, 0.02)].iter().map(|q| sk.add_point(DVec2::new(q.0, q.1))).collect();
            let l: Vec<_> = (0..4).map(|i| sk.add_line_between(p[i], p[(i + 1) % 4]).unwrap()).collect();
            for (i, &line) in l.iter().enumerate() {
                sk.add_constraint(if i % 2 == 0 { ConstraintKind::Horizontal { a: line, b: None } } else { ConstraintKind::Vertical { a: line, b: None } }).unwrap();
            }
            sk.add_constraint(ConstraintKind::Length { curve: l[0], value: 0.04 }).unwrap();
            sk.add_constraint(ConstraintKind::Length { curve: l[1], value: 0.02 }).unwrap();
            sk.add_constraint(ConstraintKind::Length { curve: l[2], value: top }).unwrap();
            let mut ps = PartStudio::new();
            let mut f = ps.new_feature("sketch", &units).unwrap();
            let id = f.id;
            f.params.set("sketchPlane", ParamValue::Query(vec![Reference::Plane(DatumPlane::Top)]));
            f.params.set("sketch", ParamValue::Sketch(std::sync::Arc::new(SketchData { sketch: sk, ..Default::default() })));
            ps.features.push(f);
            let r = Regenerator::new().regenerate(&ps, &ConfigValues::default(), &units, &RegenOptions::default());
            let st = r.display.feature_state(id).unwrap();
            assert_eq!((st.status, st.message.as_deref()), (FeatureStatus::Error, Some("Sketch could not be solved.")), "top {top}: {st:?}");
        }
    }

    #[test]
    fn plane_trace_of_perpendicular_planes() {
        use crate::display::PlaneFrame;
        // The Front plane seen from a Top sketch: the sketch x axis.
        let (p, d) = plane_trace(&PlaneFrame::FRONT, &PlaneFrame::TOP).unwrap();
        assert!(p.y.abs() < 1e-12 && d.y.abs() < 1e-12 && (d.x.abs() - 1.0).abs() < 1e-12);
        assert!(plane_trace(&PlaneFrame::TOP, &PlaneFrame::TOP).is_none());
        let mut sk = noshape_sketch::Sketch::new();
        let l = sk.add_line(glam::DVec2::new(-1.0, 3.0), glam::DVec2::new(1.0, 3.0));
        update_trace(&mut sk, l, p, d);
        let c = sk.curve(l).unwrap();
        assert!(c.start_point().y.abs() < 1e-12 && c.end_point().y.abs() < 1e-12 && (c.length() - 2.0).abs() < 1e-12);
    }

    /// manualblend's Sketch 6: a free-form face's section is the kernel's B-spline (it was a fit through 13 samples,
    /// whose ends a G3 spline could not be solved to); an update with more or fewer poles keeps its end points.
    #[test]
    fn a_free_form_section_is_exact_and_keeps_its_ends_through_updates() {
        use glam::{DVec2, DVec3};
        use noshape_sketch::Curve2;
        let poles = [DVec3::ZERO, DVec3::new(0.01, 0.02, 0.0), DVec3::new(0.03, -0.01, 0.0), DVec3::new(0.04, 0.01, 0.0)];
        let edge = noshape_kernel::make_bspline(&poles, None, &[0.0, 1.0], &[4, 4], 3, false).unwrap();
        let wall = noshape_kernel::extrude(&edge, DVec3::new(0.0, 0.0, 0.02)).unwrap().shape;
        let face = wall.faces().into_iter().next().unwrap();
        let frame = crate::display::PlaneFrame { origin: DVec3::new(0.0, 0.0, 0.01), ..crate::display::PlaneFrame::TOP };
        let curves = super::section_face(&face, &frame).unwrap();
        let [super::SectionCurve::Exact(Curve2::Nurbs(n))] = curves.as_slice() else { panic!("{curves:?}") };
        let bezier = |t: f64| {
            let s = 1.0 - t;
            poles[0] * s * s * s + poles[1] * 3.0 * s * s * t + poles[2] * 3.0 * s * t * t + poles[3] * t * t * t
        };
        let at = |t: f64| frame.to_local(bezier(t) + DVec3::new(0.0, 0.0, 0.01));
        // The distance to the true curve: its nearest of 400 samples, then golden-section search around it.
        let off = |q: DVec2| {
            let i = (0..=400).min_by(|a, b| at(*a as f64 / 400.0).distance(q).total_cmp(&at(*b as f64 / 400.0).distance(q))).unwrap();
            let (mut lo, mut hi) = (((i as f64) - 1.0).max(0.0) / 400.0, ((i as f64) + 1.0).min(400.0) / 400.0);
            for _ in 0..80 {
                let (m1, m2) = (lo + (hi - lo) * 0.382, hi - (hi - lo) * 0.382);
                if at(m1).distance(q) < at(m2).distance(q) { hi = m2 } else { lo = m1 }
            }
            at((lo + hi) * 0.5).distance(q)
        };
        let c = Curve2::Nurbs(n.clone());
        let (t0, t1) = c.domain();
        let worst = (0..=50).map(|i| off(c.point(t0 + (t1 - t0) * i as f64 / 50.0))).fold(0.0, f64::max);
        assert!(worst < 2e-7, "{worst}");

        let mut sk = noshape_sketch::Sketch::new();
        let id = super::add_section_curves(&mut sk, &curves)[0];
        let ends = |sk: &noshape_sketch::Sketch| {
            let r = sk.entity(id).unwrap().point_refs();
            (r[0], r[r.len() - 1], r.len())
        };
        let (first, last, _) = ends(&sk);
        for m in [n.insert_knot(0.3).insert_knot(0.6).insert_knot(0.8), n.clone()] {
            super::update_external(&mut sk, id, &Curve2::Nurbs(m.clone()));
            assert_eq!(ends(&sk), (first, last, m.ctrl.len()));
            assert_eq!(sk.entities().count(), m.ctrl.len() + 1, "no points left over");
            let (a, b) = (sk.curve(id).unwrap(), Curve2::Nurbs(m));
            assert!(a.point(0.37).distance(b.point(0.37)) < 1e-12);
        }

        // A sketch saved while free-form sections were sampled (qa's manualblend corpus copy) regenerates to the same
        // exact curve, keeping its end points.
        let mut old = noshape_sketch::Sketch::new();
        let sampled = super::SectionCurve::Sampled(super::resample(&c.tessellate(1e-7), super::SECTION_SAMPLES).unwrap());
        let id = super::add_section_curves(&mut old, std::slice::from_ref(&sampled))[0];
        let refs = old.entity(id).unwrap().point_refs();
        assert_eq!(super::update_intersection(&mut old, &[id.0], &curves), 0);
        assert_eq!(old.kind(id), Some(noshape_sketch::EntityKind::BSpline));
        let now = old.entity(id).unwrap().point_refs();
        assert_eq!((now[0], now[now.len() - 1], now.len()), (refs[0], refs[refs.len() - 1], n.ctrl.len()));
        assert!(old.curve(id).unwrap().point(0.37).distance(c.point(0.37)) < 1e-12);
    }
}

#[cfg(test)]
mod imprint_number_tests {
    use super::*;

    fn edge(feature: u64, sketch: u64, entity: u32) -> Name {
        let face = |role| Arc::new(TopoName::Face { feature: FeatureId(feature), role });
        let drawn = Source::Sketch { sketch: FeatureId(sketch), entity, segment: 0 };
        Arc::new(TopoName::edge(face(Role::CapEnd(None)), face(Role::Side(drawn)), 0))
    }

    #[test]
    fn a_faces_edges_keep_their_numbers_in_any_order() {
        let place = |f: FeatureId| Some(f.0 as usize);
        // (Two features drawn alike: their edges' names differ in the features only.)
        let names: Vec<Name> = (1..40).flat_map(|e| [edge(2, 1, e), edge(9, 8, e)]).collect();
        let numbers = imprint_numbers(&names, place);
        let distinct: std::collections::HashSet<u32> = numbers.iter().copied().collect();
        assert_eq!(distinct.len(), names.len());
        let turned: Vec<Name> = names.iter().rev().cloned().collect();
        let mut back = imprint_numbers(&turned, place);
        back.reverse();
        assert_eq!(back, numbers);
        // Pasted: other ids, in the same order in the list.
        let pasted: Vec<Name> = (1..40).flat_map(|e| [edge(700, 900, e), edge(300, 500, e)]).collect();
        let order = [900, 700, 500, 300];
        assert_eq!(imprint_numbers(&pasted, |f| order.iter().position(|&o| o == f.0)), numbers);
    }
}
