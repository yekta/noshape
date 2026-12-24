//! Curve features (wire bodies): Helix, 3D fit spline, Projected curve,
//! Bridging curve, Composite curve, Intersection curve, Trim curve,
//! Isoparametric curve, Edit curve, Routing curve, Offset curve; Isocline
//! reports a clear error.

use super::bshared::{add_wire_bodies, chain_wires, curve_edges, extent_along, face_shapes, order_chain, replace_wire_body, sample_chain, sketch_edge};
use crate::display::BodyKind;
use crate::naming::ShapeNames;
use crate::reference::Reference;
use crate::regen::eval::{EvalCtx, FResult, FeatureError, err, err_at};
use glam::{DQuat, DVec3};
use noshape_kernel as k;
use noshape_kernel::{Shape, ShapeType};
use std::collections::BTreeMap;
use std::f64::consts::{PI, TAU};

// ------------------------------------------------------------------ helix

/// Where a helix's angles start (helix.fs takes the axis frame through alignCanonically): world x across the axis, and
/// for an axis along x, z cross the axis (live L35: cylinders along -z, -x and (0.5, 0, 0.866)).
fn helix_x(z: DVec3) -> DVec3 {
    let x = DVec3::X - z * z.x;
    if x.length_squared() > 1e-8 { x.normalize() } else { DVec3::Z.cross(z).normalize() }
}

/// A helix's frame as helix.fs's local coordinate system: where it starts (on its axis), its way (Opposite
/// direction applied), its start direction and radius, its taper, and the face's height for Cylinder / Cone.
pub(crate) fn helix_frame(ev: &EvalCtx) -> FResult<(DVec3, DVec3, DVec3, f64, f64, Option<f64>)> {
    let axis_type = ev.enum_("axisType").to_string();
    let opposite = ev.bool("oppositeDirection");
    Ok(match axis_type.as_str() {
        "AXIS" => {
            // helix.fs: "Select an object with an axis." on the axis field.
            let no_axis = || crate::regen::eval::err_at(&["axis"], "Select an object with an axis.");
            let Some(r) = ev.query("axis").first() else { return no_axis() };
            let Some((o, d)) = ev.resolve_axis(r) else { return no_axis() };
            let opp_origin = ev.bool("oppositeOrigin");
            // Axis start at one end of a linear edge.
            let mut origin = o;
            let mut dir = d;
            if let Some(&(bi, ei)) = ev.resolve_edges(std::slice::from_ref(r)).first()
                && let Ok(e) = ev.edge_shape(bi, ei)
                && let Ok((a, b)) = e.endpoints()
                && matches!(e.edge_curve(), Ok(k::Curve::Line { .. }))
            {
                origin = if opp_origin { b } else { a };
                dir = (b - a).normalize();
                if opp_origin {
                    dir = -dir;
                }
            } else if opp_origin {
                dir = -dir;
            }
            if opposite {
                dir = -dir;
            }
            (origin, dir, helix_x(dir), ev.length("startRadius")?, 0.0, None)
        }
        "CIRCLE" => {
            let no_circle = || crate::regen::eval::err_at(&["edge"], "Select a circle or arc.");
            // A model edge or a sketch circle / arc (the field takes both, as live).
            let Some(e) = curve_edges(ev, ev.query("edge")).ok().and_then(|v| v.into_iter().next()) else { return no_circle() };
            let k::Curve::Circle { center, axis, x_dir, radius } = e.edge_curve()? else { return no_circle() };
            let z = if opposite { -axis } else { axis };
            // An extruded sketch circle's edge starts where the sketch circle does, at the sketch's x, as Parasolid's
            // cap edge keeps the sketch circle (asm-hand-drill-pinslot studio bb72f3's Helix 1); ours sits on the
            // cylinder's seam.
            let x_dir = ev.query("edge").first().and_then(|r| sketch_x_of_edge(ev, r, axis)).unwrap_or(x_dir);
            (center, z.normalize(), x_dir, radius, 0.0, None)
        }
        _ => {
            let Some(&(bi, fi)) = ev.resolve_faces(ev.query("entities")).first() else { return crate::regen::eval::err_at(&["entities"], "Select a cone or cylinder.") };
            let face = ev.face_shape(bi, fi)?;
            match face.face_surface()? {
                k::Surface::Cylinder { origin, axis, radius, .. } => {
                    let a = axis.normalize();
                    let (lo, hi) = extent_along(&face, origin, a)?;
                    if opposite { (origin + a * hi, -a, helix_x(-a), radius, 0.0, Some(hi - lo)) } else { (origin + a * lo, a, helix_x(a), radius, 0.0, Some(hi - lo)) }
                }
                k::Surface::Cone { origin, axis, ref_radius, half_angle, .. } => {
                    let a = axis.normalize();
                    let (lo, hi) = extent_along(&face, origin, a)?;
                    let rad = |t: f64| ref_radius + t * half_angle.tan();
                    if opposite {
                        (origin + a * hi, -a, helix_x(-a), rad(hi), -half_angle, Some(hi - lo))
                    } else {
                        (origin + a * lo, a, helix_x(a), rad(lo), half_angle, Some(hi - lo))
                    }
                }
                _ => return crate::regen::eval::err_at(&["entities"], "Select a cone or cylinder."),
            }
        }
    })
}

pub fn helix(ev: &mut EvalCtx) -> FResult<()> {
    let axis_type = ev.enum_("axisType").to_string();
    let (mut base, mut z, mut x, mut r0, mut taper, geom_height) = helix_frame(ev)?;
    // The axis frame's own x (the circle's), which helix.fs measures the end's angle from.
    let x0 = x;
    let left_handed = ev.is("handedness", "CCW");
    // Start condition.
    if ev.is("startType", "START_POINT") {
        // Live L34: no start point reads "Cannot resolve entities.", no field.
        let Some(p) = ev.query("startPoint").first().and_then(|r| ev.resolve_vertex_point(r)) else { return err("Cannot resolve entities.") };
        // helix.fs clampWorldPointToRadius: the point must lie in the plane
        // of the axis start; it is then moved radially onto the helix.
        if (p - base).dot(z).abs() > 1e-9 {
            return crate::regen::eval::err_at(&["startPoint"], "Start point and axis start should be coplanar normal to helix direction.");
        }
        let radial = p - base;
        if radial.length() < 1e-9 {
            return err("The start point lies on the helix axis");
        }
        if axis_type == "AXIS" {
            r0 = radial.length();
        }
        x = radial.normalize();
    } else {
        let a = ev.angle("startAngle")?;
        x = DQuat::from_axis_angle(z, a) * (x - z * z.dot(x)).normalize();
    }
    let path = ev.enum_("pathType").to_string();
    let (height, revs) = if path == "TURNS_PITCH" {
        let revs = ev.real("revolutions")?;
        (ev.length("helicalPitch")? * revs, revs)
    } else {
        let mut end_frac = None;
        let height = if ev.is("endType", "END_POINT") {
            let Some(p) = ev.query("endPoint").first().and_then(|r| ev.resolve_vertex_point(r)) else { return err("Cannot resolve entities.") };
            let mut h = (p - base).dot(z);
            // helix.fs: on a face the end point must be level with the face's
            // end (on an axis the point sets the height).
            if let Some(gh) = geom_height
                && (h.abs() - gh).abs() > 1e-9
            {
                return crate::regen::eval::err_at(&["endPoint"], "End point and axis end should be coplanar normal to helix direction.");
            }
            if h < 0.0 {
                // End point below the start: run the other way.
                z = -z;
                taper = -taper;
                h = -h;
            }
            let radial = p - (base + z * h);
            if axis_type == "AXIS" && radial.length() > 1e-9 && h > 1e-12 {
                taper = ((radial.length() - r0) / h).atan();
            }
            // As helix.fs: both points in the axis frame (fromWorld), angleBetween from its x, start to end. Its
            // coordinates are taken clean of float noise (to 1e-12 m), as Parasolid's are: an end point on the axis then
            // gives live's angle (c2-fan-blade-sweep's Helix 1, live 2440: the end's offset purely along the axis,
            // projected on the circle's x axis -1.8e-18 m, so π and 9.5 turns, not ours' 10.108 from 1e-17 m of noise).
            let clean = |v: DVec3| (v * 1e12).round() / 1e12;
            let y0 = z.cross(x0);
            let d = clean(p) - clean(base);
            let to_end = d.dot(y0).atan2(d.dot(x0));
            let to_start = x.dot(y0).atan2(x.dot(x0));
            let mut ang = to_end - to_start;
            if left_handed {
                ang = -ang;
            }
            end_frac = Some(ang.rem_euclid(TAU) / TAU);
            h
        } else {
            let h = match geom_height {
                Some(h) => h,
                None => ev.length("height")?,
            };
            if axis_type == "AXIS" && ev.bool("endRadToggle") && h > 1e-12 {
                taper = ((ev.length("endRadius")? - r0) / h).atan();
            }
            h
        };
        let raw = if path == "PITCH" {
            let p = ev.length("helicalPitch")?;
            if p < 1e-12 {
                return crate::regen::eval::err_at(&["helicalPitch"], "Error regenerating: a parameter is out of range.");
            }
            height / p
        } else {
            ev.real("revolutions")?
        };
        let revs = match end_frac {
            Some(frac) => {
                let round_up = if path == "PITCH" { ev.bool("roundUpPitch") } else { ev.bool("roundUpTurns") };
                let n = if round_up { (raw - frac).ceil() } else { (raw - frac).floor() }.max(0.0);
                let r = n + frac;
                let r = if r < 1e-9 { 1.0 } else { r };
                // helix.fs: an end point sets the revolutions and pitch shown
                // read-only in the dialog.
                ev.computed.push(("actualRevolutions".into(), crate::display::ComputedValue::Text(noshape_units::format_number(r, 6))));
                ev.computed.push(("actualPitch".into(), crate::display::ComputedValue::Length(height / r)));
                r
            }
            None => raw,
        };
        (height, revs)
    };
    if height < 1e-9 {
        return flat_spiral(ev, base, z, x, r0, revs, left_handed, &path);
    }
    if revs < 1e-9 {
        return crate::regen::eval::err_at(&["revolutions"], "Error regenerating: a parameter is out of range.");
    }
    // helix.fs: a zero start radius with an end radius swaps the ends (live
    // L33: a conical spiral out from the axis); both zero fails.
    if r0 < 1e-9 {
        let r_end = height * taper.tan();
        if r_end.abs() < 1e-9 {
            return err("Start or end radius should be greater than 0.");
        }
        let turn = std::f64::consts::TAU * revs * if left_handed { -1.0 } else { 1.0 };
        let x_end = DQuat::from_axis_angle(z, turn) * x;
        let (b2, z2, x2) = (base + z * height, -z, x_end);
        base = b2;
        z = z2;
        x = x2;
        r0 = r_end;
        taper = -taper;
    }
    let pitch = height / revs;
    let frame = k::Plane::new(base, z, x);
    let wire = k::make_helix(&frame, r0, pitch, height, left_handed, taper)?;
    // helix.fs drawConstructionEnds: the end profiles as magenta debug
    // geometry, a circle across the axis at each end (a point at a zero
    // radius) and its centre (live 2111).
    if ev.bool("showStartEndProfiles") {
        let y = z.cross(x).normalize_or_zero();
        for (c, r) in [(base, r0), (base + z * height, r0 + height * taper.tan())] {
            if r > 1e-9 {
                ev.debug.lines.push((0..=96).map(|i| {
                    let a = TAU * i as f64 / 96.0;
                    let p = c + (x * a.cos() + y * a.sin()) * r;
                    [p.x as f32, p.y as f32, p.z as f32]
                }).collect());
            }
            ev.debug.points.push([c.x as f32, c.y as f32, c.z as f32]);
        }
    }
    add_wire_bodies(ev, vec![wire])
}

/// Flat (Archimedean) spiral in the plane normal to `z`: radius from `r0`
/// to the end radius / end point over the revolutions (Pitch = radial growth per turn).
#[allow(clippy::too_many_arguments)]
fn flat_spiral(ev: &mut EvalCtx, base: DVec3, z: DVec3, x: DVec3, r0: f64, revs: f64, left_handed: bool, path: &str) -> FResult<()> {
    let r1 = if ev.is("endType", "END_POINT") {
        let Some(p) = ev.query("endPoint").first().and_then(|r| ev.resolve_vertex_point(r)) else { return err("Cannot resolve entities.") };
        let radial = p - base - z * (p - base).dot(z);
        radial.length()
    } else if ev.bool("endRadToggle") {
        ev.length("endRadius")?
    } else {
        return crate::regen::eval::err_at(&["height"], "Error regenerating: a parameter is out of range.");
    };
    let dr = r1 - r0;
    let revs = if path == "PITCH" {
        let p = ev.length("helicalPitch")?;
        if p < 1e-12 {
            return crate::regen::eval::err_at(&["helicalPitch"], "Error regenerating: a parameter is out of range.");
        }
        dr.abs() / p
    } else {
        revs
    };
    if revs < 1e-9 || dr.abs() < 1e-12 {
        return crate::regen::eval::err_at(&["revolutions"], "Error regenerating: a parameter is out of range.");
    }
    let y = z.cross(x);
    let sgn = if left_handed { -1.0 } else { 1.0 };
    let n = ((revs * 48.0).ceil() as usize).max(8);
    let pts: Vec<DVec3> = (0..=n)
        .map(|i| {
            let t = i as f64 / n as f64;
            let a = sgn * TAU * revs * t;
            base + (x * a.cos() + y * a.sin()) * (r0 + dr * t)
        })
        .collect();
    let wire = k::make_interpolated_spline(&pts, &[], false)?;
    add_wire_bodies(ev, vec![wire])
}

// ------------------------------------------------------------------ fit spline

pub fn fit_spline(ev: &mut EvalCtx) -> FResult<()> {
    // std's approximateResults (the Maximum deviation it shows, live fs70-approx-tol: 0.566 mm).
    if ev.bool("approximate") && crate::regen::custom_features::host().is_some() {
        return crate::regen::custom_features::evaluate_std(ev, "fitSpline.fs", "fitSpline");
    }
    let edge = if ev.is("fitType", "EDGES") {
        let edges = curve_edges(ev, ev.query("edges"))?;
        if edges.is_empty() {
            return crate::regen::eval::err_at(&["edges"], "Select tangent continuous edges to be approximated by a spline.");
        }
        // opSplineThroughEdges' errors name no field (live fs70-edges-two, fs70-edges-chain).
        let Ok(chain) = order_chain(&edges, 1e-6) else {
            return err(crate::regen::custom_features::error_text("SPLINE_THROUGH_EDGES_SELECTED_EDGES_DONT_FORM_CHAIN"));
        };
        let closed = {
            let pts = sample_chain(&chain, 1)?;
            pts.len() > 2 && (pts[0] - pts[pts.len() - 1]).length() < 1e-6
        };
        let joints = chain.len() - usize::from(!closed);
        for i in 0..joints {
            let ((e, rev), (next, _)) = (&chain[i], &chain[(i + 1) % chain.len()]);
            let (a, b) = e.endpoints()?;
            let at = if *rev { a } else { b };
            if let (Some(t0), Some(t1)) = (edge_tangent_nearest(e, at), edge_tangent_nearest(next, at))
                && t0.cross(t1).length() > 1e-3
            {
                return err(crate::regen::custom_features::error_text("SPLINE_THROUGH_EDGES_TANGENT_DISCONTINUITY_AT_EDGE_ENDS"));
            }
        }
        let mut pts = sample_chain(&chain, 24)?;
        if closed {
            pts.pop();
            k::make_interpolated_spline(&pts, &[], true)?
        } else {
            // The edges' own curves joined exactly (an interpolation through their samples ripples along the lines,
            // which moves an approximation's knots: live core approx-knots-1210).
            let joined = k::concat_edges(&chain.iter().map(|(e, _)| e.clone()).collect::<Vec<_>>())?;
            let joined = if joined.endpoints()?.0.distance(pts[0]) > 1e-7 { joined.reversed()? } else { joined };
            k::make_bspline_edge(&joined.edge_bspline()?)?
        }
    } else {
        let refs = ev.query("vertices");
        let mut pts = Vec::new();
        for r in refs {
            match ev.resolve_vertex_point(r) {
                Some(p) => pts.push(p),
                None => return crate::regen::eval::err_at(&["vertices"], "Select at least two vertices to make a spline."),
            }
        }
        pts.dedup_by(|a, b| (*a - *b).length() < 1e-9);
        let closed = ev.bool("closed");
        if closed && pts.len() > 1 && (pts[0] - pts[pts.len() - 1]).length() < 1e-9 {
            pts.pop();
        }
        if closed && pts.len() < 3 {
            return crate::regen::eval::err_at(&["vertices"], "Select at least three vertices to make a closed spline.");
        }
        if pts.len() < 2 {
            return crate::regen::eval::err_at(&["vertices"], "Select at least two vertices to make a spline.");
        }
        if !closed {
            // The picked direction and the magnitude, negated by its flip (std).
            // std: an edge's magnitude is scaled by the points' summed square-root spacing over its end segment's.
            let sqrt_sum: f64 = pts.windows(2).map(|w| w[0].distance(w[1]).sqrt()).sum();
            let ends = [(pts[0], pts[0].distance(pts[1])), (pts[pts.len() - 1], pts[pts.len() - 1].distance(pts[pts.len() - 2]))];
            let dir = |id: &'static str, mag: &'static str, flip: &str, curvature: &str| -> FResult<Option<(DVec3, f64, f64)>> {
                let (at, seg) = ends[usize::from(!id.starts_with("start"))];
                // std's getEndCondition: matching curvature needs a direction, and an edge for it (psui's
                // fit-spline-match-curvature: live marks Start direction).
                let matching = ev.bool(curvature);
                let Some(r) = ev.query(id).first() else {
                    return if matching { crate::regen::eval::err_at(&[id], crate::regen::custom_features::error_text("FIT_SPLINE_NEED_DIRECTION_FOR_CURVATURE")) } else { Ok(None) };
                };
                if matching && matches!(r, Reference::Face(_) | Reference::Plane(_) | Reference::FeaturePlane(_) | Reference::ConstructionPlane { .. } | Reference::MateConnector { .. }) {
                    return crate::regen::eval::err_at(&[id], crate::regen::custom_features::error_text("FIT_SPLINE_CURVATURE_FACE"));
                }
                // An edge: its own tangent where it comes nearest the end point (std's getEndCondition; c2-surf-
                // workshop-cpcurves' 3D fit spline 4 starts along a sketch spline it ends on).
                let edge = matches!(r, Reference::Edge(_) | Reference::SketchEntity { .. } | Reference::SketchRegionEdge { .. })
                    .then(|| curve_edges(ev, std::slice::from_ref(r)).ok())
                    .flatten()
                    .and_then(|v| v.into_iter().next());
                let (d, scale) = match edge {
                    Some(e) => (edge_tangent_nearest(&e, at).ok_or_else(|| FeatureError::at(&[id], "Cannot evaluate tangency for end condition."))?, sqrt_sum / seg.sqrt().max(1e-300)),
                    None => (ev.resolve_direction(r).ok_or_else(|| FeatureError::at(&[id], "Cannot evaluate tangency for end condition."))?, 1.0),
                };
                let m = ev.real(mag)?;
                if m.abs() < 1e-12 {
                    return crate::regen::eval::err_at(&[mag], if mag.starts_with("start") { "Start magnitude cannot be 0." } else { "End magnitude cannot be 0." });
                }
                Ok(Some((d.normalize_or_zero(), m * if ev.bool(flip) { -1.0 } else { 1.0 }, scale)))
            };
            let s = dir("startDirection", "startMagnitude", "oppositeDirectionStart", "matchStartCurvature")?;
            let e = dir("endDirection", "endMagnitude", "oppositeDirectionEnd", "matchEndCurvature")?;
            // std's addFitSplineManipulators: at each end with a direction, an arrow along the picked direction
            // (back from the end) whose offset is the signed magnitude times the points' box diagonal / 3.
            let (lo, hi) = pts.iter().fold((pts[0], pts[0]), |(lo, hi), p| (lo.min(*p), hi.max(*p)));
            let span = (hi - lo).length();
            for (key, end, at, back, primary) in [("startManipulator", s, pts[0], false, "startMagnitude"), ("endManipulator", e, pts[pts.len() - 1], true, "endMagnitude")] {
                let Some((d, m, _)) = end else { continue };
                let direction = if back { -d } else { d };
                ev.manipulators.push((key.into(), crate::display::FeatureManipulator::Linear { base: at, direction, offset: m * span / 3.0, min: f64::NEG_INFINITY, max: f64::INFINITY, secondary: false, tangential: false, primary: Some(primary.into()) }));
            }
            // Each end with a direction takes std's derivative (the magnitude times the points' box diagonal) at the
            // centripetal parameters on [0, 1], an end without one natural (live's 3D fit spline 2 of
            // c2-surf-intro-examples, 171.648 mm; OCCT's interpolation gave the free end a zero derivative, 170.589 mm,
            // and with both ends bulged: c2-surf-intro-boundary's 3D fit spline 1 reached x 32.70, live 33.94).
            if s.is_some() || e.is_some() {
                let at = |c: Option<(DVec3, f64, f64)>| c.map(|(d, m, k)| d * m * k * span);
                return add_wire_bodies(ev, vec![k::make_wire(&[fit_spline_edge(&pts, at(s), at(e))?])?]);
            }
        }
        // Two vertices and no end directions: a line, as live's (asm-rack-pinion's Transform axis through two points).
        // Open, std's centripetal parameters with natural ends (live 11-29, a 5-point 3D fit spline: 2.66825 mm and
        // its end tangents to 4 digits; OCCT's interpolation made it 2.87926 mm, its start 12 deg off).
        if let [a, b] = pts.as_slice() {
            k::make_line(*a, *b)?
        } else if closed {
            k::make_interpolated_spline(&pts, &[], true)?
        } else {
            fit_spline_edge(&pts, None, None)?
        }
    };
    add_wire_bodies(ev, vec![k::make_wire(&[edge])?])
}

// ------------------------------------------------------------------ projected curve

pub fn project_curves(ev: &mut EvalCtx) -> FResult<()> {
    if ev.is("curveProjectionType", "CURVE_TO_FACE") {
        let tools = curve_edges(ev, ev.query("dropTools"))?;
        if tools.is_empty() {
            return crate::regen::eval::err_at(&["dropTools"], "Cannot resolve entities.");
        }
        // The direction before the targets (std dropCurve; live pc61-ctf-miss: the edge picked, Direction is red).
        let dir = if ev.is("projectionType", "DIRECTION") {
            let Some(r) = ev.query("directionQuery").first() else { return crate::regen::eval::err_at(&["directionQuery"], "Cannot resolve entities.") };
            let d = ev.resolve_direction(r).ok_or_else(|| crate::regen::eval::FeatureError::at(&["directionQuery"], "Cannot resolve entities."))?;
            Some(if ev.bool("oppositeDirection") { -d } else { d })
        } else {
            None
        };
        let targets = face_shapes(ev, ev.query("targets"), true, "targets")?;
        if targets.is_empty() {
            return crate::regen::eval::err_at(&["targets"], "Cannot resolve entities.");
        }
        let target = Shape::compound(&targets);
        let mut projected = Vec::new();
        // A curve that misses the targets gives nothing, with no warning (live pc104-ctf-two-edges).
        for w in chain_wires(&tools)? {
            if let Ok(res) = k::project_curves(&w, &target, dir) {
                projected.extend(res.edges());
            }
        }
        // A target face holding the direction only meets the curve along it (live pc104-ctf-part: Targets Part 1 gives
        // its top and bottom lines, not the front face's outline), and faces sharing an edge give it once.
        let along = |e: &Shape| dir.is_some_and(|d| e.endpoints().is_ok_and(|(a, b)| matches!(e.edge_curve(), Ok(k::Curve::Line { .. })) && (b - a).normalize_or_zero().cross(d).length() < 1e-9));
        let key = |e: &Shape| e.edge_info().ok().map(|i| (i.start, i.end, (i.start + i.end) * 0.5));
        let mut kept: Vec<Shape> = Vec::new();
        for e in projected.into_iter().filter(|e| !along(e)) {
            let same = |o: &Shape| key(o).zip(key(&e)).is_some_and(|((a, b, m), (c, d, n))| m.distance(n) < 1e-9 && ((a.distance(c) < 1e-9 && b.distance(d) < 1e-9) || (a.distance(d) < 1e-9 && b.distance(c) < 1e-9)));
            if !kept.iter().any(same) {
                kept.push(e);
            }
        }
        let projected = kept;
        let wires = chain_wires(&projected)?;
        if wires.is_empty() {
            return err("No projections found with current selections.");
        }
        return add_wire_bodies(ev, wires);
    }
    // Two sketches: intersect the extrusions of both sketch curve sets.
    let mut sets = Vec::new();
    for id in ["sketchEdges1", "sketchEdges2"] {
        let refs = ev.query(id);
        let mut sketch = None;
        let mut edges = Vec::new();
        for r in refs {
            // A sketch picked in the feature list is its edges (live pc104-ts-feature-list: "Edges of Sketch 2").
            let s = match r {
                Reference::SketchEntity { sketch: s, .. } | Reference::Sketch(s) => *s,
                _ => continue,
            };
            if sketch.is_some_and(|x| x != s) {
                return crate::regen::eval::err_at(&[id], "The curves in each list must be from the same sketch.");
            }
            sketch = Some(s);
            match r {
                Reference::SketchEntity { entity, .. } => edges.extend(sketch_edge(ev, s, *entity)?),
                _ => edges.extend(curve_edges(ev, std::slice::from_ref(r))?),
            }
        }
        let Some(s) = sketch else { return crate::regen::eval::err_at(&[id], "Cannot resolve entities.") };
        let frame = ev.ctx.sketch(s).map(|x| x.frame).ok_or_else(|| FeatureError::at(&[id], "Cannot resolve entities."))?;
        if edges.is_empty() {
            return crate::regen::eval::err_at(&[id], "Cannot resolve entities.");
        }
        sets.push((frame, edges));
    }
    if sets[0].0.normal.cross(sets[1].0.normal).length() < 1e-9 {
        return err("The sketches cannot be parallel.");
    }
    let ext = ev.model_extent() * 2.0;
    let mut prisms = Vec::new();
    for (frame, edges) in &sets {
        let mut faces = Vec::new();
        for e in edges {
            let r = k::extrude_between(e, -frame.normal * ext, frame.normal * ext, 0.0)?;
            faces.push(r.shape);
        }
        prisms.push(Shape::compound(&faces));
    }
    let sec = k::section(&prisms[0], &prisms[1])?;
    // Parasolid's intersection is one curve between the prisms' ends: OCCT's section comes in pieces (c2-projected-curve-enclose:
    // 4 edges, live 2, split where the curve meets the arc's prism's end lines).
    let mut ends: Vec<(DVec3, DVec3)> = Vec::new();
    for (frame, edges) in &sets {
        for e in edges {
            if let Ok((a, b)) = e.endpoints()
                && a.distance(b) > 1e-9
            {
                ends.push((a, frame.normal));
                ends.push((b, frame.normal));
            }
        }
    }
    let at_end = |p: DVec3| ends.iter().any(|(q, n)| (p - *q).reject_from_normalized(*n).length() < 1e-7);
    let joined = join_runs(sec.shape.edges(), at_end)?;
    // Each curve keeps its curve on the curved face of an extrusion it lies on: live fills a loop of them with that
    // surface (c2-projected-curve-enclose's Fill 1: the cylinder of sketch 2's arc).
    let curved: Vec<Shape> = prisms.iter().flat_map(|p| p.faces()).filter(|f| matches!(f.face_surface(), Ok(k::Surface::Cylinder { .. } | k::Surface::Cone { .. } | k::Surface::Sphere { .. } | k::Surface::Torus { .. }))).collect();
    let joined: Vec<Shape> = joined.into_iter().map(|e| curved.iter().try_fold(e, |e, f| k::edge_on_face(&e, f))).collect::<Result<_, _>>()?;
    let wires = chain_wires(&joined)?;
    if wires.is_empty() {
        return err("Error regenerating.");
    }
    add_wire_bodies(ev, wires)
}

/// Chained edges joined into one edge between their stops (a vertex `stop` keeps, or one that isn't between two edges);
/// a closed run without stops one closed edge.
fn join_runs(edges: Vec<Shape>, stop: impl Fn(DVec3) -> bool) -> FResult<Vec<Shape>> {
    let ends: Vec<(DVec3, DVec3)> = edges.iter().map(|e| e.endpoints()).collect::<Result<_, _>>()?;
    let near = |a: DVec3, b: DVec3| a.distance(b) < 1e-7;
    let degree = |p: DVec3| ends.iter().map(|(a, b)| usize::from(near(*a, p)) + usize::from(near(*b, p))).sum::<usize>();
    let stops = |p: DVec3| stop(p) || degree(p) != 2;
    let mut used = vec![false; edges.len()];
    let mut out = Vec::new();
    let walk = |from: usize, start: DVec3, used: &mut [bool]| -> FResult<Shape> {
        used[from] = true;
        let mut run = vec![edges[from].clone()];
        let other = |i: usize, p: DVec3| if near(ends[i].0, p) { ends[i].1 } else { ends[i].0 };
        let mut cur = other(from, start);
        while !stops(cur) && !near(cur, start) {
            let Some(j) = (0..edges.len()).find(|&j| !used[j] && (near(ends[j].0, cur) || near(ends[j].1, cur))) else { break };
            used[j] = true;
            run.push(edges[j].clone());
            cur = other(j, cur);
        }
        Ok(if run.len() == 1 { run.remove(0) } else { k::concat_edges(&run)? })
    };
    for i in 0..edges.len() {
        for p in [ends[i].0, ends[i].1] {
            if !used[i] && stops(p) {
                out.push(walk(i, p, &mut used)?);
            }
        }
    }
    for i in 0..edges.len() {
        if !used[i] {
            out.push(walk(i, ends[i].0, &mut used)?);
        }
    }
    Ok(out)
}

// ------------------------------------------------------------------ bridging curve

struct Side {
    pos: DVec3,
    tangent: Option<DVec3>,
}

/// An edge's tangent, along its own direction, at its point nearest `p` (sampled, then narrowed).
fn edge_tangent_nearest(e: &Shape, p: DVec3) -> Option<DVec3> {
    let i = e.edge_info().ok()?;
    let (f, l) = (i.first_param, i.last_param);
    let dist = |u: f64| e.point_at(u).map_or(f64::INFINITY, |q| q.distance(p));
    let n = 256;
    let best = (0..=n).map(|j| f + (l - f) * j as f64 / n as f64).min_by(|a, b| dist(*a).total_cmp(&dist(*b)))?;
    let step = (l - f) / n as f64;
    let (mut lo, mut hi) = ((best - step).max(f.min(l)), (best + step).min(f.max(l)));
    for _ in 0..60 {
        let (a, b) = (lo + (hi - lo) / 3.0, hi - (hi - lo) / 3.0);
        if dist(a) < dist(b) { hi = b } else { lo = a }
    }
    let t = e.tangent_at(0.5 * (lo + hi)).ok()?.normalize_or_zero();
    let t = if e.orientation() == k::Orientation::Reversed { -t } else { t };
    (t != DVec3::ZERO).then_some(t)
}

/// Tangent of an edge at `pos` (one of its ends or an interior point),
/// pointing away from the edge interior when `pos` is an end.
fn edge_tangent_at(e: &Shape, pos: DVec3, toward: Option<DVec3>) -> FResult<DVec3> {
    let info = e.edge_info()?;
    let (f, l) = (info.first_param, info.last_param);
    let pf = e.point_at(f)?;
    let pl = e.point_at(l)?;
    let span = (l - f).abs().max(1e-12);
    let (t, inner) = if (pos - pf).length() < 1e-7 {
        (e.tangent_at(f)?, Some(e.point_at(f + span * 0.01)?))
    } else if (pos - pl).length() < 1e-7 {
        (e.tangent_at(l)?, Some(e.point_at(l - span * 0.01)?))
    } else {
        // Interior point: tangent at the closest sampled parameter.
        let n = 64;
        let mut best = (f64::INFINITY, f);
        for i in 0..=n {
            let p = f + (l - f) * i as f64 / n as f64;
            let d = (e.point_at(p)? - pos).length();
            if d < best.0 {
                best = (d, p);
            }
        }
        (e.tangent_at(best.1)?, None)
    };
    let t = t.normalize_or(DVec3::X);
    let sign = match (inner, toward) {
        (Some(q), _) => (pos - q).dot(t).signum(),
        (None, Some(o)) => (o - pos).dot(t).signum(),
        _ => 1.0,
    };
    Ok(t * if sign == 0.0 { 1.0 } else { sign })
}

/// One end of a bridging curve from `field`'s selections (side1 the start, side2 the end).
fn bridge_side(ev: &EvalCtx, field: &'static str, refs: &[Reference], other: Option<DVec3>, param: Option<f64>) -> FResult<Option<Side>> {
    // std bridgingCurve.fs: a selection that no longer resolves leaves the side empty.
    let gone = || {
        FeatureError::at(&[field], if field == "side1" {
            "Select a vertex or edge at the start position, and optionally an edge or face with the starting direction/curvature."
        } else {
            "Select a vertex or edge at the ending position, and optionally an edge or face with the ending direction/curvature."
        })
    };
    let mut point = None;
    let mut edge = None;
    let mut face = None;
    let mut mc_z = None;
    for r in refs {
        match r {
            Reference::MateConnector { .. } | Reference::Implicit { .. } => {
                let c = ev.resolve_connector(r).ok_or_else(gone)?;
                point = Some(c.origin);
                mc_z = Some(c.z);
            }
            Reference::Edge(_) => {
                let &(bi, ei) = ev.resolve_edges(std::slice::from_ref(r)).first().ok_or_else(gone)?;
                edge = Some(ev.edge_shape(bi, ei)?);
            }
            Reference::Face(_) => {
                let &(bi, fi) = ev.resolve_faces(std::slice::from_ref(r)).first().ok_or_else(gone)?;
                face = Some(ev.face_shape(bi, fi)?);
            }
            Reference::SketchEntity { sketch, entity } => match ev.resolve_vertex_point(r) {
                Some(p) => point = Some(p),
                None => edge = sketch_edge(ev, *sketch, *entity)?,
            },
            _ => point = ev.resolve_vertex_point(r).or(point),
        }
    }
    if let Some(z) = mc_z {
        return Ok(Some(Side { pos: point.unwrap_or_default(), tangent: Some(z) }));
    }
    if let Some(e) = edge {
        let info = e.edge_info()?;
        let pos = match (point, param) {
            (Some(p), _) => p,
            (None, Some(t)) => e.point_at(info.first_param + (info.last_param - info.first_param) * t)?,
            (None, None) => {
                let (a, b) = (e.point_at(info.first_param)?, e.point_at(info.last_param)?);
                match other {
                    Some(o) if (a - o).length() < (b - o).length() => a,
                    _ => b,
                }
            }
        };
        let t = edge_tangent_at(&e, pos, other)?;
        return Ok(Some(Side { pos, tangent: Some(t) }));
    }
    if let (Some(f), Some(p)) = (&face, point) {
        let n = f.normal_at_point(p)?;
        let t = other.map(|o| o - p).map(|d| d - n * d.dot(n)).filter(|d| d.length() > 1e-12).map(|d| d.normalize());
        return Ok(Some(Side { pos: p, tangent: t }));
    }
    if face.is_some() {
        return crate::regen::eval::err_at(&[field], "Select a vertex or an edge on each side.");
    }
    Ok(point.map(|pos| Side { pos, tangent: None }))
}

fn rough_position(ev: &EvalCtx, refs: &[Reference]) -> Option<DVec3> {
    refs.iter().find_map(|r| {
        ev.resolve_vertex_point(r).or_else(|| ev.resolve_edges(std::slice::from_ref(r)).first().and_then(|&(bi, ei)| ev.edge_shape(bi, ei).ok()?.edge_info().ok().map(|i| (i.start + i.end) * 0.5)))
    })
}

pub fn bridging_curve(ev: &mut EvalCtx) -> FResult<()> {
    // std's bridgingCurve.fs (computeBridgingControlPoints: real curvature and flow matching, std's control-point
    // manipulators); natively only without the FeatureScript host.
    if crate::regen::custom_features::host().is_some() && std::env::var_os("NOSHAPE_BRIDGE_NATIVE").is_none() {
        return crate::regen::custom_features::evaluate_std(ev, "bridgingCurve.fs", "bridgingCurve");
    }
    let (q1, q2) = (ev.query("side1"), ev.query("side2"));
    if q1.is_empty() {
        return crate::regen::eval::err_at(&["side1"], "Select a vertex or edge at the start position, and optionally an edge or face with the starting direction/curvature.");
    }
    if q2.is_empty() {
        return crate::regen::eval::err_at(&["side2"], "Select a vertex or edge at the ending position, and optionally an edge or face with the ending direction/curvature.");
    }
    let edit_pos = ev.bool("editEdgePositions");
    let p1 = if edit_pos { Some(ev.real("startEdgeParameter")?) } else { None };
    let p2 = if edit_pos { Some(ev.real("endEdgeParameter")?) } else { None };
    let hint2 = rough_position(ev, q2);
    let s1 = bridge_side(ev, "side1", q1, hint2, p1)?.ok_or_else(|| crate::regen::eval::FeatureError::at(&["side1"], "Select a vertex or edge at the start position, and optionally an edge or face with the starting direction/curvature."))?;
    let s2 = bridge_side(ev, "side2", q2, Some(s1.pos), p2)?.ok_or_else(|| crate::regen::eval::FeatureError::at(&["side2"], "Select a vertex or edge at the ending position, and optionally an edge or face with the ending direction/curvature."))?;
    let chord = (s2.pos - s1.pos).length();
    if chord < 1e-9 {
        return err("Bridging curve start and end points must be distinct.");
    }
    let (m1, m2) = if ev.is("method", "MAGNITUDE_BIAS") {
        let m = ev.real("magnitude")?;
        let b = ev.real("bias")?;
        (m * 2.0 * (1.0 - b), m * 2.0 * b)
    } else if ev.bool("editControlPoints") {
        (ev.real("side1Magnitude")?, ev.real("side2Magnitude")?)
    } else {
        (1.0, 1.0)
    };
    for (side, flip, mag, which) in [("match1", "flip1", m1, "start"), ("match2", "flip2", m2, "end")] {
        let _ = flip;
        if !ev.is(side, "POSITION") && mag.abs() < 1e-12 {
            return err(format!("The {which} magnitude can't be zero"));
        }
    }
    if ["match1", "match2"].iter().any(|s| ev.is(s, "CURVATURE") || ev.is(s, "G3")) {
        ev.warnings.push("Curvature and flow matching are approximated with tangency".into());
    }
    let t1 = if ev.is("match1", "POSITION") { None } else { s1.tangent.map(|t| if ev.bool("flip1") { -t } else { t }) };
    let t2 = if ev.is("match2", "POSITION") { None } else { s2.tangent.map(|t| if ev.bool("flip2") { -t } else { t }) };
    let poles = match (t1, t2) {
        (Some(a), Some(b)) => vec![s1.pos, s1.pos + a * chord / 3.0 * m1, s2.pos + b * chord / 3.0 * m2, s2.pos],
        (Some(a), None) => vec![s1.pos, s1.pos + a * chord / 2.0 * m1, s2.pos],
        (None, Some(b)) => vec![s1.pos, s2.pos + b * chord / 2.0 * m2, s2.pos],
        (None, None) => vec![s1.pos, s2.pos],
    };
    let deg = poles.len() as u32 - 1;
    let edge = k::make_bspline(&poles, None, &[0.0, 1.0], &[deg + 1, deg + 1], deg, false)?;
    add_wire_bodies(ev, vec![k::make_wire(&[edge])?])
}

// ------------------------------------------------------------------ composite / intersection

pub fn composite_curve(ev: &mut EvalCtx) -> FResult<()> {
    // std's approximateResults (its fit and the Maximum deviation it shows, live cc87-approx-settings: 1.915 mm).
    if ev.bool("approximate") && crate::regen::custom_features::host().is_some() {
        return crate::regen::custom_features::evaluate_std(ev, "compositeCurve.fs", "compositeCurve");
    }
    let edges = curve_edges(ev, ev.query("edges"))?;
    if edges.is_empty() {
        return crate::regen::eval::err_at(&["edges"], "At least one edge is required.");
    }
    let wires = chain_wires(&edges)?;
    add_wire_bodies(ev, wires)
}

pub fn intersection_curve(ev: &mut EvalCtx) -> FResult<()> {
    if ev.bool("approximate") && crate::regen::custom_features::host().is_some() {
        return crate::regen::custom_features::evaluate_std(ev, "faceIntersection.fs", "intersectionCurve");
    }
    let g1 = face_shapes(ev, ev.query("group1"), true, "group1")?;
    let g2 = face_shapes(ev, ev.query("group2"), true, "group2")?;
    if g1.is_empty() || g2.is_empty() {
        return crate::regen::eval::err_at(if g1.is_empty() { &["group1"] } else { &["group2"] }, "Cannot resolve entities.");
    }
    if g1.iter().any(|a| g2.iter().any(|b| a.is_same(b))) {
        return err("Selections must be unique.");
    }
    let sec = k::section(&Shape::compound(&g1), &Shape::compound(&g2))?;
    // Each curve runs along n1 x n2, the first group's face normal crossed with the second's (live core
    // q-manualblend-ic1: both of Intersection curve 1's edges).
    let near = |fs: &[Shape], p: DVec3| {
        let v = k::make_vertex(p).ok()?;
        fs.iter().filter_map(|f| k::distance(&v, f).ok().map(|d| (d.distance, f))).min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, f)| f.clone())
    };
    let along = |e: &Shape| -> FResult<f64> {
        let info = e.edge_info()?;
        let t = (info.first_param + info.last_param) * 0.5;
        let (p, tan) = (e.point_at(t)?, e.tangent_at(t)?);
        Ok(match (near(&g1, p), near(&g2, p)) {
            (Some(a), Some(b)) => a.normal_at_point(p)?.cross(b.normal_at_point(p)?).dot(tan),
            _ => 0.0,
        })
    };
    let mut flip = Vec::new();
    for e in sec.shape.edges() {
        if along(&e)? < 0.0 {
            flip.push(e);
        }
    }
    let shape = if flip.is_empty() { sec.shape } else { k::reverse_edge_curves(&sec.shape, &flip)? };
    let wires = chain_wires(&shape.edges())?;
    if wires.is_empty() {
        return err("No intersections found with current selections.");
    }
    add_wire_bodies(ev, wires)
}

// ------------------------------------------------------------------ trim curve

/// End of a chain: point, outward tangent, the end edge.
fn chain_end(chain: &[(Shape, bool)], at_end: bool) -> FResult<(DVec3, DVec3, Shape)> {
    let (e, rev) = if at_end { chain.last() } else { chain.first() }.cloned().ok_or_else(|| FeatureError::new("Empty curve"))?;
    let (a, b) = e.endpoints()?;
    // Chain direction runs a -> b unless reversed.
    let p = match (at_end, rev) {
        (true, false) | (false, true) => b,
        _ => a,
    };
    let t = edge_tangent_at(&e, p, None)?;
    Ok((p, t, e))
}

/// Move curve boundary › Extend: the end of a wire's chain that grows (the one nearer the help point, the other with
/// Opposite direction; the chain's last without a help point), whether it is the chain's last, and its point, outward
/// tangent and edge.
fn extended_end(chain: &[(Shape, bool)], help: Option<DVec3>, flip: bool) -> FResult<(bool, (DVec3, DVec3, Shape))> {
    let (ps, ..) = chain_end(chain, false)?;
    let (pe, ..) = chain_end(chain, true)?;
    let at_end = match help {
        Some(h) => (h - pe).length() <= (h - ps).length(),
        None => true,
    } != flip;
    Ok((at_end, chain_end(chain, at_end)?))
}

/// Move curve boundary's distance arrow (moveCurveBoundary.fs addExtendCurveManipulator: Extend, Blind, with a help
/// point; the first curve): the original end that grows and its outward tangent.
pub(crate) fn extend_curve_anchor(ev: &EvalCtx) -> Option<(DVec3, DVec3)> {
    if !ev.is("moveBoundaryType", "EXTEND") || !ev.is("endCondition", "BLIND") {
        return None;
    }
    let help = ev.resolve_vertex_point(ev.query("helpPoint").first()?)?;
    let bi = *wire_body_indices(ev).ok()?.first()?;
    let chain = order_chain(&ev.ctx.bodies[bi].shape.edges(), 1e-6).ok()?;
    let (_, (p, t, _)) = extended_end(&chain, Some(help), ev.bool("flipHeuristics")).ok()?;
    Some((p, t))
}

fn wire_body_indices(ev: &EvalCtx) -> FResult<Vec<usize>> {
    let refs = ev.query("wires");
    let idx: Vec<usize> = ev.resolve_bodies(refs).into_iter().filter(|&i| ev.ctx.bodies[i].kind == BodyKind::Wire).collect();
    if idx.is_empty() {
        return crate::regen::eval::err_at(&["wires"], "Select a curve to adjust.");
    }
    Ok(idx)
}

/// Distance along the ray (p, t) to the first hit of `target`, if any.
fn ray_hit(ev: &EvalCtx, r: &Reference, p: DVec3, t: DVec3) -> FResult<Option<f64>> {
    if let Some(f) = ev.resolve_plane(r)
        && matches!(r, Reference::Plane(_) | Reference::FeaturePlane(_) | Reference::ConstructionPlane { .. } | Reference::MateConnector { .. } | Reference::Implicit { .. })
    {
        let den = t.dot(f.normal);
        if den.abs() < 1e-12 {
            return Ok(None);
        }
        let s = (f.origin - p).dot(f.normal) / den;
        return Ok((s > 1e-9).then_some(s));
    }
    if matches!(r, Reference::Vertex(_) | Reference::SketchEntity { .. } | Reference::Origin)
        && let Some(q) = ev.resolve_vertex_point(r)
    {
        // Only a point the extension runs through (live tc66-extend-upto-vertex: a block's corner off it fails).
        let s = (q - p).dot(t);
        return Ok((s > 1e-9 && (q - p - t * s).length() < 1e-7).then_some(s));
    }
    let shapes = match r {
        Reference::Edge(_) => curve_edges(ev, std::slice::from_ref(r))?,
        _ => face_shapes(ev, std::slice::from_ref(r), false, "extendTo")?,
    };
    if shapes.is_empty() {
        return Ok(None);
    }
    let long = k::make_line(p, p + t * ev.model_extent() * 4.0)?;
    let sec = k::section(&long, &Shape::compound(&shapes))?;
    let best = sec.shape.vertices().iter().filter_map(|v| v.vertex_point().ok()).map(|q| (q - p).dot(t)).filter(|s| *s > 1e-9).fold(f64::INFINITY, f64::min);
    Ok(best.is_finite().then_some(best))
}

/// Trim curve: the feature's own checks of an extension (live tc66-extend-*: Up to entity's field red first, then both
/// curve fields), then [`move_curve_boundary`].
pub fn trim_curve(ev: &mut EvalCtx) -> FResult<()> {
    if ev.is("moveBoundaryType", "EXTEND") {
        // The curves first: an empty later field stays ok while they are (live tc66-trim-flip s13).
        wire_body_indices(ev)?;
        if ev.is("endCondition", "UP_TO_ENTITY") && ev.query("extendTo").is_empty() {
            return crate::regen::eval::err_at(&["extendTo"], "Select a boundary to extend to.");
        }
        // (Up to entity extends the chain's end without one: live tc114-upto-crossed, the Right plane its curve crosses,
        // fails on the curves alone.)
        if ev.is("endCondition", "BLIND") && ev.query("helpPoint").is_empty() {
            return crate::regen::eval::err_at(&["wires", "helpPoint"], "Select help point to choose end of curve to extend from.");
        }
    }
    move_curve_boundary(ev)
}

/// std's opMoveCurveBoundary (a custom feature's call extends without a help point: the chain's end).
pub fn move_curve_boundary(ev: &mut EvalCtx) -> FResult<()> {
    let bodies = wire_body_indices(ev)?;
    let help = ev.query("helpPoint").first().and_then(|r| ev.resolve_vertex_point(r));
    let flip = ev.bool("flipHeuristics");
    if ev.is("moveBoundaryType", "EXTEND") {
        for bi in bodies {
            let edges = ev.ctx.bodies[bi].shape.edges();
            let chain = order_chain(&edges, 1e-6)?;
            let (at_end, (p, t, end_edge)) = extended_end(&chain, help, flip)?;
            let dist = if ev.is("endCondition", "UP_TO_ENTITY") {
                let mut best = f64::INFINITY;
                for r in ev.query("extendTo") {
                    if let Some(s) = ray_hit(ev, r, p, t)? {
                        best = best.min(s);
                    }
                }
                if !best.is_finite() {
                    return crate::regen::eval::err_at(&["wires"], "Curve extension does not intersect boundary.");
                }
                best
            } else {
                ev.length("extensionDistance")?
            };
            if dist < 1e-12 {
                continue;
            }
            // A line or arc grows in place, one edge (live c2-cov-trim-curve's Trim curve 2: the line 40 -> 55 mm long, 1 edge).
            let (a, b) = end_edge.endpoints()?;
            let far = if (a - p).length() < (b - p).length() { b } else { a };
            let grown = match end_edge.edge_curve()? {
                k::Curve::Circle { center, axis, radius, .. } if ev.is("extensionShape", "CURVATURE") => {
                    // Continue along the circle by the arc length.
                    let ang = dist / radius;
                    let r0 = p - center;
                    let sense = if axis.cross(r0).dot(t) >= 0.0 { 1.0 } else { -1.0 };
                    let rot = |a: f64| center + DQuat::from_axis_angle(axis.normalize(), sense * a) * r0;
                    let total = end_edge.length()? / radius + ang;
                    let back = |a: f64| center + DQuat::from_axis_angle(axis.normalize(), sense * a) * (far - center);
                    if total < std::f64::consts::TAU - 1e-6 {
                        (k::make_arc_3pts(far, back(total * 0.5), back(total))?, true)
                    } else {
                        (k::make_arc_3pts(p, rot(ang * 0.5), rot(ang))?, false)
                    }
                }
                k::Curve::Line { .. } => (k::make_line(far, p + t * dist)?, true),
                _ => (k::make_line(p, p + t * dist)?, false),
            };
            let mut all: Vec<Shape> = chain.iter().map(|(e, _)| e.clone()).collect();
            match (grown, at_end) {
                ((e, true), true) => {
                    if let Some(l) = all.last_mut() {
                        *l = e;
                    }
                }
                ((e, true), false) => all[0] = e,
                ((e, false), true) => all.push(e),
                ((e, false), false) => all.insert(0, e),
            }
            let wire = k::make_wire(&all)?;
            replace_wire_body(ev, bi, wire);
        }
        return Ok(());
    }
    // Trim: split at the boundary entities and keep the piece nearest the help point.
    let refs = ev.query("trimTo");
    if refs.is_empty() {
        return crate::regen::eval::err_at(&["trimTo"], "Select a boundary to trim to.");
    }
    for bi in bodies {
        let shape = ev.ctx.bodies[bi].shape.clone();
        let mut tools = Vec::new();
        for r in refs {
            match r {
                Reference::Edge(_) | Reference::SketchEntity { .. } if ev.resolve_vertex_point(r).is_none() => tools.extend(curve_edges(ev, std::slice::from_ref(r))?),
                Reference::Vertex(_) | Reference::SketchEntity { .. } | Reference::Origin => {
                    let q = ev.resolve_vertex_point(r).ok_or_else(|| crate::regen::eval::FeatureError::at(&["trimTo"], "Select a boundary to trim to."))?;
                    let d = k::distance(&shape, &k::make_vertex(q)?)?;
                    tools.push(k::make_vertex(d.point_a)?);
                }
                Reference::Body(_) => {
                    for b in ev.resolve_bodies(std::slice::from_ref(r)) {
                        if b != bi {
                            tools.push(ev.ctx.bodies[b].shape.clone());
                        }
                    }
                }
                _ => tools.extend(face_shapes(ev, std::slice::from_ref(r), true, "trimTo")?),
            }
        }
        if tools.is_empty() {
            return crate::regen::eval::err_at(&["trimTo"], "Select a boundary to trim to.");
        }
        // A failed trim blames the curves (live tc66-trim-face s21: a face the line never reaches).
        trim_wire_at(ev, bi, &tools, help, flip).map_err(|mut e| {
            if e.faulty.is_empty() {
                e.faulty = vec!["wires"];
            }
            e
        })?;
    }
    Ok(())
}

/// Wire body `bi` split by `tools` (shapes it meets), the piece nearest `help` kept (with `flip`, the others; without
/// a help point, the piece at the chain's end: live tc66-undo keeps the spline's x > 0 side, 59.0504 of 71.7513 mm, and
/// tc66-trim-flip its start). Trim curve's trim and std's opMoveCurveBoundary to points.
pub fn trim_wire_at(ev: &mut EvalCtx, bi: usize, tools: &[Shape], help: Option<DVec3>, flip: bool) -> FResult<()> {
    let shape = ev.ctx.bodies[bi].shape.clone();
    let res = k::split(std::slice::from_ref(&shape), tools, &k::BooleanOptions::default())?;
    let pieces = chain_split_pieces(&res.shape, tools)?;
    if pieces.len() < 2 {
        return crate::regen::eval::err_at(&["wires"], "Curve does not intersect boundary.");
    }
    let anchor = match help {
        Some(h) => h,
        None => order_chain(&shape.edges(), 1e-6).and_then(|c| chain_end(&c, true)).map(|x| x.0)?,
    };
    let keep_idx = pieces
        .iter()
        .enumerate()
        .map(|(i, p)| (i, k::distance(p, &k::make_vertex(anchor).unwrap_or_default()).map(|d| d.distance).unwrap_or(f64::INFINITY)))
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|x| x.0)
        .unwrap_or(0);
    let kept: Vec<Shape> = if flip { pieces.iter().enumerate().filter(|(i, _)| *i != keep_idx).map(|(_, p)| p.clone()).collect() } else { vec![pieces[keep_idx].clone()] };
    let shape = if kept.len() == 1 { kept[0].clone() } else { Shape::compound(&kept) };
    replace_wire_body(ev, bi, shape);
    Ok(())
}

/// Wires of the split result: edges of the curve only, regrouped into
/// chains separated at split vertices.
fn chain_split_pieces(split: &Shape, tools: &[Shape]) -> FResult<Vec<Shape>> {
    let tool_edges: Vec<Shape> = tools.iter().flat_map(|t| t.edges()).collect();
    let edges: Vec<Shape> = split.edges().into_iter().filter(|e| !tool_edges.iter().any(|t| t.is_same(e))).collect();
    // Split vertices: points where the curve met the tools.
    let cut_points: Vec<DVec3> = {
        let mut v = Vec::new();
        for e in &edges {
            for vx in e.vertices() {
                if let Ok(p) = vx.vertex_point()
                    && tools.iter().any(|t| k::distance(t, &vx).map(|d| d.distance < 1e-6).unwrap_or(false))
                {
                    v.push(p);
                }
            }
        }
        v
    };
    // Union-find over edges sharing a non-cut endpoint.
    let n = edges.len();
    let ends: Vec<(DVec3, DVec3)> = edges.iter().map(|e| e.endpoints()).collect::<Result<_, _>>()?;
    let mut parent: Vec<usize> = (0..n).collect();
    fn find(p: &mut [usize], i: usize) -> usize {
        let mut i = i;
        while p[i] != i {
            p[i] = p[p[i]];
            i = p[i];
        }
        i
    }
    let is_cut = |q: DVec3| cut_points.iter().any(|c| (*c - q).length() < 1e-6);
    for i in 0..n {
        for j in (i + 1)..n {
            for a in [ends[i].0, ends[i].1] {
                for b in [ends[j].0, ends[j].1] {
                    if (a - b).length() < 1e-6 && !is_cut(a) {
                        let (ri, rj) = (find(&mut parent, i), find(&mut parent, j));
                        parent[ri] = rj;
                    }
                }
            }
        }
    }
    let mut groups: BTreeMap<usize, Vec<Shape>> = BTreeMap::new();
    for (i, e) in edges.iter().enumerate() {
        let r = find(&mut parent, i);
        groups.entry(r).or_default().push(e.clone());
    }
    let mut out = Vec::new();
    for (_, g) in groups {
        let chain = order_chain(&g, 1e-6)?;
        let es: Vec<Shape> = chain.into_iter().map(|(e, _)| e).collect();
        out.push(k::make_wire(&es).unwrap_or_else(|_| Shape::compound(&es)));
    }
    Ok(out)
}

// ------------------------------------------------------------------ isocline / offset curve

/// Offset curve on planar faces (geodesic = Euclidean on a plane).
/// The x of the sketch whose curve an edge's face was swept from (the edge between an extrusion's side and a cap),
/// square to `axis`; None for other edges.
fn sketch_x_of_edge(ev: &EvalCtx, r: &Reference, axis: DVec3) -> Option<DVec3> {
    use crate::reference::{Role, Source, TopoName};
    let Reference::Edge(TopoName::Edge { faces, .. }) = r else { return None };
    let sketch = faces.iter().find_map(|f| match f.as_ref() {
        TopoName::Face { role: Role::Side(Source::Sketch { sketch, .. }), .. } => Some(*sketch),
        _ => None,
    })?;
    let frame = ev.ctx.sketch(sketch)?.frame;
    let a = axis.normalize();
    let x = frame.x - a * frame.x.dot(a);
    (x.length() > 1e-9).then(|| x.normalize())
}

const OFFSET_FAILED: &str = "Could not compute offset with given parameters.";

pub fn offset_curve(ev: &mut EvalCtx) -> FResult<()> {
    let split = ev.is("scope", "OFFSET_EXTEND_AND_SPLIT");
    let extend = split || ev.is("scope", "OFFSET_AND_EXTEND");
    let refs = ev.query("edges");
    if refs.is_empty() {
        return crate::regen::eval::err_at(&["edges"], "Select edges to offset.");
    }
    let found = ev.resolve_edges(refs);
    if found.is_empty() {
        return crate::regen::eval::err_at(&["edges"], "Select edges to offset.");
    }
    let d = ev.length("distance")?;
    if d < 1e-12 {
        return crate::regen::eval::err_at(&["distance"], "Error regenerating: a parameter is out of range.");
    }
    let targets = face_shapes(ev, ev.query("targets"), false, "targets")?;
    let edges: Vec<Shape> = found.iter().map(|&(bi, ei)| ev.edge_shape(bi, ei)).collect::<FResult<_>>()?;
    // Each part's edges offset on their own (live oc125-two-parts: a block's edge and a cylinder's circle, two wires).
    let mut groups: Vec<Vec<usize>> = Vec::new();
    for (i, &(bi, _)) in found.iter().enumerate() {
        match groups.iter_mut().find(|g| found[g[0]].0 == bi) {
            Some(g) => g.push(i),
            None => groups.push(vec![i]),
        }
    }
    let mut wires = Vec::new();
    for g in groups {
        let found: Vec<(usize, usize)> = g.iter().map(|&i| found[i]).collect();
        let edges: Vec<Shape> = g.iter().map(|&i| edges[i].clone()).collect();
        wires.extend(offset_edges(ev, &found, &edges, &targets, d, extend, split)?);
    }
    if wires.is_empty() {
        return Ok(());
    }
    add_wire_bodies(ev, wires)
}

/// One part's edges offset: the wires made (none when split onto the face or when they miss the targets).
fn offset_edges(ev: &mut EvalCtx, found: &[(usize, usize)], edges: &[Shape], targets: &[Shape], d: f64, extend: bool, split: bool) -> FResult<Vec<Shape>> {
    // Candidate faces: targets, else the face the first edge runs onto.
    let flip = ev.bool("oppositeDirection");
    let face = if let Some(f) = targets.first() {
        f.clone()
    } else {
        let (bi, ei) = found[0];
        let Some(f) = offset_face(&ev.ctx.bodies[bi].shape, ei, &edges[0], flip)? else { return crate::regen::eval::err_at(&["edges"], "Offset only works on non-curve edges.") };
        f
    };
    // Edges leaving the first one's face plane (a block's top edges round a corner, each down its own side): the plane's
    // offset can't move them, each goes down its own face as a geodesic one (live
    // c2-cov2-curves-project-bridge-fit-offset-helix's Offset curve euclidean round extend trim: 2 edges, 3 vertices).
    let off_plane = face.face_plane()?.is_some_and(|pl| {
        let (n, o) = (pl.unit_normal(), pl.origin);
        edges.iter().filter_map(|e| e.endpoints().ok()).any(|(a, b)| n.dot(a - o).abs() > 1e-7 || n.dot(b - o).abs() > 1e-7)
    });
    // Round gap fill too: offsets down a prism's sides meet at its corners, leaving no gaps (live oc125-p1-loop-round-out s43).
    if targets.is_empty() && ((!extend && ev.is("offsetType", "GEODESIC")) || off_plane) {
        let mut picks = Vec::new();
        for (&(bi, ei), e) in found.iter().zip(edges) {
            let Some(f) = offset_face(&ev.ctx.bodies[bi].shape, ei, e, flip)? else { break };
            picks.push((e.clone(), f));
        }
        // Edges round one face all go its way or all off it, as the first one (an edge's own direction picks its face:
        // live oc125-p1-loop-round-out takes the round's arc down the side with the lines).
        if picks.len() == edges.len() && found.iter().all(|&(bi, _)| bi == found[0].0) {
            let body = &ev.ctx.bodies[found[0].0].shape;
            let ef = body.edge_faces()?;
            let adj = |ei: usize| ef.get(ei).cloned().unwrap_or_default();
            if let Some(c) = adj(found[0].1).into_iter().find(|f| found.iter().all(|&(_, ei)| adj(ei).contains(f))) {
                let common = body.sub_shape(ShapeType::Face, c as usize)?;
                let on_common = picks[0].1.is_same(&common);
                for (p, &(_, ei)) in picks.iter_mut().zip(found) {
                    match adj(ei).into_iter().find(|f| *f != c) {
                        Some(o) if !on_common => p.1 = body.sub_shape(ShapeType::Face, o as usize)?,
                        _ if on_common => p.1 = common.clone(),
                        _ => {}
                    }
                }
            }
        }
        let one_plane = face.face_plane()?.is_some() && picks.iter().all(|(_, f)| f.is_same(&face));
        if picks.len() == edges.len()
            && !one_plane
            && found.iter().all(|&(bi, _)| bi == found[0].0)
            && let Some(wires) = prismatic_offset(&ev.ctx.bodies[found[0].0].shape, &picks, d)?
        {
            return Ok(wires.iter().map(|es| k::make_wire(es)).collect::<Result<Vec<_>, _>>()?);
        }
        if let [(e, f)] = picks.as_slice()
            && let Some(pieces) = walked_offset(&ev.ctx.bodies[found[0].0].shape, e, f, d)?
        {
            return Ok(pieces.iter().map(|p| k::make_wire(std::slice::from_ref(p))).collect::<Result<Vec<_>, _>>()?);
        }
    }
    let Some(pl) = face.face_plane()? else {
        let body = ev.ctx.bodies.iter().find(|b| b.shape.index_of(&face, ShapeType::Face).is_some()).map(|b| b.shape.clone());
        let new_edges = offset_parallels(body.as_ref(), &face, edges, d, ev.is("offsetType", "EUCLIDEAN"))?;
        return finish_offset(ev, &face, new_edges, extend, split);
    };
    let n = pl.unit_normal();
    let chain = order_chain(edges, 1e-6)?;
    let round = ev.is("gapFill", "ROUND");
    // Base samples of each edge in chain direction (2 points for lines).
    let mut bases: Vec<(Vec<DVec3>, bool)> = Vec::new();
    for c in &chain {
        let pts = sample_chain(std::slice::from_ref(c), 24)?;
        let linear = matches!(c.0.edge_curve()?, k::Curve::Line { .. });
        bases.push((if linear { vec![pts[0], pts[pts.len() - 1]] } else { pts }, linear));
    }
    // (A closed edge's points wrap round: its ends' neighbours are each other's (live 2538: the pin's top edge 2 mm in
    // is a Ø6 circle).)
    let closed = |pts: &[DVec3]| pts.len() > 2 && (pts[0] - pts[pts.len() - 1]).length() < 1e-9;
    let offset_pts = |pts: &[DVec3], dist: f64| -> Vec<DVec3> {
        let m = pts.len();
        let wraps = closed(pts);
        // (An open curve's ends take a second-order tangent: a one-sided one moved a round's 3 mm offset 0.1 mm along
        // at each end, 11.19 mm for live's 10.9951 (oc125-p1-arc-flip).)
        (0..m).map(|i| {
            let t = match (i, wraps) {
                (0, false) if m > 2 => pts[1] * 4.0 - pts[0] * 3.0 - pts[2],
                (_, false) if m > 2 && i + 1 == m => pts[i] * 3.0 - pts[i - 1] * 4.0 + pts[i - 2],
                (0, false) => pts[1] - pts[0],
                (_, false) if i + 1 == m => pts[i] - pts[i - 1],
                (0, true) => pts[1] - pts[m - 2],
                (_, true) if i + 1 == m => pts[1] - pts[m - 2],
                _ => pts[i + 1] - pts[i - 1],
            };
            pts[i] + n.cross(t.normalize_or(DVec3::X)) * dist
        }).collect()
    };
    // Side: the offset of the first edge's middle must lie on the face (a curve's middle sample, not its chord's: both
    // chords of a round's arc 3 mm either way lie on the top face, live oc125-p1-arc-flip).
    let on_face = |dist: f64| -> f64 {
        let o = offset_pts(&bases[0].0, dist);
        let q = if o.len() > 2 { o[o.len() / 2] } else { (o[0] + o[1]) * 0.5 };
        k::make_vertex(q).and_then(|v| k::distance(&face, &v)).map(|x| x.distance).unwrap_or(f64::INFINITY)
    };
    let inward = if on_face(d) <= on_face(-d) { d } else { -d };
    // With target faces (live 1813): Flip off offsets a boundary edge away from the face, Flip on onto it; without,
    // the side on the face its edge borders.
    let dist = if targets.is_empty() || ev.bool("oppositeDirection") { inward } else { -inward };
    let mut new_edges: Vec<Shape> = Vec::new();
    let mut prev_end: Option<(DVec3, DVec3)> = None;
    for ((base, linear), c) in bases.iter().zip(&chain) {
        let pts = offset_pts(base, dist);
        // An offset past the curve's bend folds back nearer to it (live oc125-ell-flip-7: a 12 x 6 ellipse 7 mm in).
        if !*linear {
            for &p in &pts {
                if k::make_vertex(p).and_then(|v| k::distance(&c.0, &v)).is_ok_and(|x| x.distance < d * (1.0 - 1e-3)) {
                    // The op's own failure: no field at fault (live oc125-ell-flip-7).
                    return Err(FeatureError::new(OFFSET_FAILED));
                }
            }
        }
        if let Some((pe, corner)) = prev_end
            && (pe - pts[0]).length() > 1e-9
        {
            if round {
                let mid = corner + ((pe - corner) + (pts[0] - corner)).normalize_or(DVec3::X) * d;
                new_edges.push(k::make_arc_3pts(pe, mid, pts[0])?);
            } else {
                new_edges.push(k::make_line(pe, pts[0])?);
            }
        }
        new_edges.push(if *linear {
            k::make_line(pts[0], pts[pts.len() - 1])?
        } else if closed(base) {
            k::make_interpolated_spline(&pts[..pts.len() - 1], &[], true)?
        } else {
            k::make_interpolated_spline(&pts, &[], false)?
        });
        prev_end = Some((pts[pts.len() - 1], base[base.len() - 1]));
    }
    // The offset as far as it lies on the face (live: a side leaning in stops it there).
    if !targets.is_empty() {
        let tol = 1e-7 * ev.model_extent().max(1e-3);
        let inside = k::common(&k::make_wire(&new_edges)?, &face).ok().map(|r| r.shape.edges()).unwrap_or_default();
        let inside: Vec<Shape> = inside.into_iter().filter(|e| e.length().is_ok_and(|l| l > tol)).collect();
        if inside.is_empty() {
            ev.warnings.push("The highlighted chains did not produce any offset with the given parameters.".into());
            return Ok(Vec::new());
        }
        let length = |es: &[Shape]| es.iter().map(|e| e.length()).sum::<Result<f64, _>>();
        if length(&inside)? < length(&new_edges)? - tol {
            // Rebuilt to run forward along the offset (the extension and the trim walk them so).
            let start = new_edges[0].endpoints()?.0;
            let mut chain = order_chain(&inside, 1e-6)?;
            let ends = sample_chain(&chain, 2)?;
            if (ends[ends.len() - 1] - start).length() < (ends[0] - start).length() {
                chain.reverse();
                chain.iter_mut().for_each(|c| c.1 = !c.1);
            }
            let mut fwd = Vec::new();
            for c in &chain {
                let pts = sample_chain(std::slice::from_ref(c), 24)?;
                fwd.push(if matches!(c.0.edge_curve()?, k::Curve::Line { .. }) { k::make_line(pts[0], pts[pts.len() - 1])? } else { k::make_interpolated_spline(&pts, &[], false)? });
            }
            new_edges = fwd;
        }
    }
    finish_offset(ev, &face, new_edges, extend, split)
}

/// Whether curved `edge` runs against both its neighbours in plane `f`'s loop: OCCT runs a round's arc against the
/// face it cuts back, live with it (oc125-p1-arc-flip s8: the arc alone goes down the round unflipped, as the lines).
fn against_its_loop(f: &Shape, edge: &Shape) -> FResult<bool> {
    if matches!(edge.edge_curve()?, k::Curve::Line { .. }) || f.face_plane()?.is_none() {
        return Ok(false);
    }
    let o = f.edge_orientation_in(edge)?;
    let (a, b) = edge.endpoints()?;
    let mut others = Vec::new();
    for e in f.edges() {
        let (c, d) = e.endpoints()?;
        if !e.is_same(edge) && [a, b].into_iter().any(|p| (p - c).length() < 1e-7 || (p - d).length() < 1e-7) {
            others.push(f.edge_orientation_in(&e)?);
        }
    }
    Ok(matches!(others.as_slice(), [x, y] if x == y && *x != o))
}

/// The face an edge's offset runs onto without targets: the one it borders reversed (Flip: forward), as live, off the
/// face the edges bound (1813's front wall, the pin's side, cv50's fillets round a top face).
fn offset_face(body: &Shape, ei: usize, edge: &Shape, flip: bool) -> FResult<Option<Shape>> {
    let adj = body.edge_faces()?.get(ei).cloned().unwrap_or_default();
    let faces = adj.iter().map(|&fi| body.sub_shape(ShapeType::Face, fi as usize)).collect::<Result<Vec<_>, _>>()?;
    let mut against = false;
    for f in &faces {
        against |= against_its_loop(f, edge)?;
    }
    let want = if flip != against { k::Orientation::Forward } else { k::Orientation::Reversed };
    let mut pick = None;
    for f in &faces {
        if f.edge_orientation_in(edge)? == want {
            pick = Some(f.clone());
            break;
        }
    }
    Ok(pick.or_else(|| faces.first().cloned()))
}

/// Straight edges on faces running along them (planes, cylinders round a parallel axis: live cv50's top face edges on
/// their R5 fillets), each moved `d` along the part's cross-section through its middle (geodesic), and arcs on a side
/// running along their axis, each the concentric arc through its middle's walk (live oc125-p1-loop-flip: a round's top
/// arc 25 mm down its 20 mm side and 5 mm in across the bottom). While all stay on their own faces the offsets join with
/// linear gap fill, each line extended to where it meets the next as an edge of its own (cv50 3 mm: 30, 20 and eight
/// 2.8232 mm pieces); else each is a curve of its own as long as its edge (12 mm: 30, 20, 30, 20) unless it crosses its
/// neighbour's. None where it doesn't apply.
fn prismatic_offset(body: &Shape, picks: &[(Shape, Shape)], d: f64) -> FResult<Option<Vec<Vec<Shape>>>> {
    let chain = order_chain(&picks.iter().map(|(e, _)| e.clone()).collect::<Vec<_>>(), 1e-6)?;
    let boundary = Shape::compound(&body.faces());
    let on_boundary = |p: DVec3| k::make_vertex(p).and_then(|v| k::distance(&boundary, &v)).is_ok_and(|x| x.distance < 1e-7);
    let mut pieces: Vec<Piece> = Vec::new();
    let mut stays = true;
    for (e, rev) in &chain {
        let Some((_, face)) = picks.iter().find(|(p, _)| p.is_same(e)) else { return Ok(None) };
        let (mut a, mut b) = e.endpoints()?;
        if *rev {
            std::mem::swap(&mut a, &mut b);
        }
        let piece = match e.edge_curve()? {
            k::Curve::Line { .. } => {
                let mid = (a + b) / 2.0;
                let Some((q, stayed)) = section_walk(body, face, mid, (b - a).normalize(), d)? else { return Ok(None) };
                let shift = q - mid;
                stays &= stayed;
                Piece { a: a + shift, b: b + shift, arc: None }
            }
            k::Curve::Circle { center, axis, .. } if (a - b).length() > 1e-7 => {
                let s = sample_chain(&[(e.clone(), *rev)], 24)?;
                let i = s.len() / 2;
                let (mid, t) = (s[i], (s[i + 1] - s[i - 1]).normalize());
                let Some((q, stayed)) = section_walk(body, face, mid, t, d)? else { return Ok(None) };
                let c = center + axis * axis.dot(q - center);
                let r = (q - c).length();
                if r < 1e-9 {
                    return Ok(None);
                }
                let round = |p: DVec3| {
                    let v = p - center;
                    c + (v - axis * axis.dot(v)).normalize() * r
                };
                stays &= stayed;
                Piece { a: round(a), b: round(b), arc: Some(q) }
            }
            _ => return Ok(None),
        };
        if ![piece.a, piece.arc.unwrap_or((piece.a + piece.b) / 2.0), piece.b].into_iter().all(on_boundary) {
            return Ok(None);
        }
        pieces.push(piece);
    }
    let separate = |ps: &[Piece]| -> FResult<Vec<Vec<Shape>>> { ps.iter().map(|p| Ok(vec![p.edge()?])).collect() };
    let m = pieces.len();
    let mut ends = Vec::with_capacity(m);
    for (e, rev) in &chain {
        let (a, b) = e.endpoints()?;
        ends.push(if *rev { (b, a) } else { (a, b) });
    }
    let closed = m > 1 && (ends[0].0 - ends[m - 1].1).length() < 1e-6;
    if stays {
        return Ok(Some(match join_pieces(&pieces, closed)? {
            Some(edges) => vec![edges],
            None => separate(&pieces)?,
        }));
    }
    // Off their faces, neighbours' offsets join only where they cross (live oc125-p1-loop 25 mm: one curve; cv50's
    // apart ends, a curve each); an arc's, where they meet.
    let joins = |l: &Piece, n: &Piece| {
        if l.arc.is_some() || n.arc.is_some() {
            return (l.b - n.a).length() < 1e-6;
        }
        meet_lines((l.a, l.b), (n.a, n.b)).is_some_and(|(s, r, _)| (-1e-9..=(l.b - l.a).length() + 1e-9).contains(&s) && (-1e-9..=(n.b - n.a).length() + 1e-9).contains(&r))
    };
    let linked = |i: usize| (ends[i - 1].1 - ends[i % m].0).length() < 1e-6 && joins(&pieces[i - 1], &pieces[i % m]);
    if closed && (1..=m).all(linked) && let Some(edges) = join_pieces(&pieces, true)? {
        return Ok(Some(vec![edges]));
    }
    let mut out = Vec::new();
    let mut from = 0;
    for i in 1..=m {
        if i < m && linked(i) {
            continue;
        }
        let run = &pieces[from..i];
        match join_pieces(run, false)? {
            Some(edges) if run.len() > 1 => out.push(edges),
            _ => out.extend(separate(run)?),
        }
        from = i;
    }
    Ok(Some(out))
}

/// An offset edge: a line, or an arc through `arc`.
#[derive(Clone, Copy)]
struct Piece {
    a: DVec3,
    b: DVec3,
    arc: Option<DVec3>,
}

impl Piece {
    fn edge(&self) -> FResult<Shape> {
        Ok(match self.arc {
            Some(m) => k::make_arc_3pts(self.a, m, self.b)?,
            None => k::make_line(self.a, self.b)?,
        })
    }
}

/// Where line (a, b) (a + s u) meets line (c, e) (c + r v): (s, r, the point).
fn meet_lines((a, b): (DVec3, DVec3), (c, e): (DVec3, DVec3)) -> Option<(f64, f64, DVec3)> {
    let (u, v) = ((b - a).normalize(), (e - c).normalize());
    let w = a - c;
    let (uv, uw, vw) = (u.dot(v), u.dot(w), v.dot(w));
    let den = 1.0 - uv * uv;
    if den < 1e-12 {
        return None;
    }
    let (s, r) = ((uv * vw - uw) / den, (vw - uv * uw) / den);
    let (p, q) = (a + u * s, c + v * r);
    ((p - q).length() < 1e-7).then_some((s, r, p))
}

/// Offset pieces joined with linear gap fill: each line trimmed or extended (as an edge of its own) to where it meets the
/// next line; an arc meets its neighbours end to end. None when two neighbours don't meet.
fn join_pieces(pieces: &[Piece], closed: bool) -> FResult<Option<Vec<Shape>>> {
    let m = pieces.len();
    let mut trimmed = pieces.to_vec();
    let mut before: Vec<Option<Shape>> = vec![None; m];
    let mut after: Vec<Option<Shape>> = vec![None; m];
    for i in 0..if closed { m } else { m - 1 } {
        let j = (i + 1) % m;
        let (l, n) = (pieces[i], pieces[j]);
        if l.arc.is_some() || n.arc.is_some() {
            if (l.b - n.a).length() > 1e-6 {
                return Ok(None);
            }
            continue;
        }
        let Some((s, r, c)) = meet_lines((l.a, l.b), (n.a, n.b)) else { return Ok(None) };
        if s > (l.b - l.a).length() + 1e-9 {
            after[i] = Some(k::make_line(l.b, c)?);
        } else {
            trimmed[i].b = c;
        }
        if r < -1e-9 {
            before[j] = Some(k::make_line(c, n.a)?);
        } else {
            trimmed[j].a = c;
        }
    }
    let mut edges = Vec::new();
    for i in 0..m {
        edges.extend(before[i].take());
        edges.push(trimmed[i].edge()?);
        edges.extend(after[i].take());
    }
    Ok(Some(edges))
}

/// A straight edge's geodesic offset that runs off its face: each cross-section walked `d` round the part, a curve for
/// each run of the edge whose walks end on one face (live lofts-projected: 40 mm round a 5 mm tab, three curves, on
/// the tab's far side above and below the plate and on the plate's side between). None while the walk stays on `face`.
fn walked_offset(body: &Shape, edge: &Shape, face: &Shape, d: f64) -> FResult<Option<Vec<Shape>>> {
    if !matches!(edge.edge_curve()?, k::Curve::Line { .. }) {
        return Ok(None);
    }
    let (a, b) = edge.endpoints()?;
    let t = (b - a).normalize();
    let faces = body.faces();
    let near = |s: &Shape, q: DVec3| k::make_vertex(q).and_then(|v| k::distance(s, &v)).map(|x| x.distance).unwrap_or(f64::INFINITY);
    // Where the walk from the edge's point at `s` ends, and the face it ends on.
    let walk = |s: f64| -> FResult<Option<(DVec3, usize)>> {
        let Ok(Some((q, _))) = section_walk(body, face, a + (b - a) * s, t, d) else { return Ok(None) };
        Ok(faces.iter().position(|f| near(f, q) < 1e-7).map(|i| (q, i)))
    };
    let Some((_, stayed)) = section_walk(body, face, (a + b) * 0.5, t, d)? else { return Ok(None) };
    if stayed {
        return Ok(None);
    }
    const N: usize = 16;
    let mut keys = Vec::with_capacity(N);
    for i in 0..N {
        let Some((_, f)) = walk((i as f64 + 0.5) / N as f64)? else { return Ok(None) };
        keys.push(f);
    }
    // Each run's span of the edge, its ends found by halving between samples that end on different faces.
    // The edge's ends: 1 µm in, as live's offsets (0.7 µm). Sections that near a face snap onto it or don't close: a
    // run's last sample is 10 µm or more in, carried on straight to there.
    let len = (b - a).length();
    let eps = 1e-6 / len;
    let inside = |from: f64, dir: f64| -> FResult<Option<f64>> {
        let mut m = 10.0 * eps;
        while m < 1e-3 / len {
            if walk(from + dir * m)?.is_some() {
                return Ok(Some(from + dir * m));
            }
            m *= 4.0;
        }
        Ok(None)
    };
    let (Some(first), Some(last)) = (inside(0.0, 1.0)?, inside(1.0, -1.0)?) else { return Ok(None) };
    // Each run's span (its first and last parameters whose walks end on its face), found by
    // halving from both sides between samples that end on different faces (between them sections don't close).
    let edge_of = |key: usize, mut ok: f64, mut off: f64| -> FResult<f64> {
        while (off - ok).abs() * len > 1e-7 {
            let m = (ok + off) * 0.5;
            if walk(m)?.is_some_and(|(_, f)| f == key) {
                ok = m;
            } else {
                off = m;
            }
        }
        Ok(ok)
    };
    let corners: Vec<f64> = body.vertices().iter().filter_map(|v| v.vertex_point().ok()).map(|v| (v - a).dot(t) / len).collect();
    let mut spans: Vec<((f64, f64), (f64, f64))> = Vec::new();
    let mut lo = (first, eps);
    for i in 1..N {
        if keys[i] == keys[i - 1] {
            continue;
        }
        let (s0, s1) = ((i as f64 - 0.5) / N as f64, (i as f64 + 0.5) / N as f64);
        // The runs meet at the body's vertex there (the section through it doesn't close), 0.7 µm short of it each: the
        // one level between the samples, else the one nearest where the halvings meet.
        let mut levels: Vec<f64> = corners.iter().copied().filter(|&c| (s0..=s1).contains(&c)).collect();
        levels.sort_by(f64::total_cmp);
        levels.dedup_by(|x, y| (*x - *y).abs() * len < 1e-9);
        let at = if let [c] = levels.as_slice() {
            *c
        } else {
            let (end, start) = (edge_of(keys[i - 1], s0, s1)?, edge_of(keys[i], s1, s0)?);
            let mid = (end + start) / 2.0;
            levels.iter().copied().filter(|&c| (end - eps..=start + eps).contains(&c)).min_by(|x, y| (x - mid).abs().total_cmp(&(y - mid).abs())).unwrap_or(mid)
        };
        let (to1, to0) = (at - 0.7 * eps, at + 0.7 * eps);
        let (Some(u1), Some(u0)) = (inside(to1, -1.0)?, inside(to0, 1.0)?) else { return Ok(None) };
        spans.push((lo, (u1, to1)));
        lo = (u0, to0);
    }
    spans.push((lo, (last, 1.0 - eps)));
    let mut pieces = Vec::new();
    for ((u0, to0), (u1, to1)) in spans {
        let mut at = Vec::new();
        for j in 0..=8 {
            let s = u0 + (u1 - u0) * j as f64 / 8.0;
            let Some((q, _)) = walk(s)? else { return Ok(None) };
            at.push((s, q));
        }
        let reach = |(s, q): (f64, DVec3), (sn, qn): (f64, DVec3), to: f64| q + (q - qn) * ((s - to) / (sn - s));
        let mut pts: Vec<DVec3> = at.iter().map(|&(_, q)| q).collect();
        pts[0] = reach(at[0], at[1], to0);
        pts[8] = reach(at[8], at[7], to1);
        pieces.push(k::make_interpolated_spline(&pts, &[], false)?);
    }
    Ok(Some(pieces))
}

/// The point `d` from `p` along the cross-section of `body` normal to `t`, setting off onto `face`, and whether it is
/// still on `face` there. None without a cross-section loop through `p` that runs onto `face`, or one shorter than `d`.
fn section_walk(body: &Shape, face: &Shape, p: DVec3, t: DVec3, d: f64) -> FResult<Option<(DVec3, bool)>> {
    let near = |s: &Shape, q: DVec3| k::make_vertex(q).and_then(|v| k::distance(s, &v)).map(|x| x.distance).unwrap_or(f64::INFINITY);
    let wires = k::section_wires(body, &k::Plane::new(p, t, t.any_orthonormal_vector()))?;
    let Some(w) = wires.into_iter().find(|w| near(w, p) < 1e-7) else { return Ok(None) };
    let chain = order_chain(&w.edges(), 1e-6)?;
    // The loop's points in order (the last is the first), and whether each segment lies on `face`.
    let mut pts: Vec<DVec3> = Vec::new();
    let mut on: Vec<bool> = Vec::new();
    for c in &chain {
        let s = sample_chain(std::slice::from_ref(c), 512)?;
        let f = near(face, s[s.len() / 2]) < 1e-7;
        if pts.is_empty() {
            pts.push(s[0]);
        }
        for q in &s[1..] {
            pts.push(*q);
            on.push(f);
        }
    }
    let n = on.len();
    if n < 3 || (pts[n] - pts[0]).length() > 1e-6 {
        return Ok(None);
    }
    let Some(start) = (0..n).min_by(|&i, &j| (pts[i] - p).length().total_cmp(&(pts[j] - p).length())) else { return Ok(None) };
    if (pts[start] - p).length() > 1e-6 {
        return Ok(None);
    }
    let forward = if on[start] {
        true
    } else if on[(start + n - 1) % n] {
        false
    } else {
        return Ok(None);
    };
    let (mut i, mut left, mut stayed) = (start, d, true);
    for _ in 0..n {
        let (j, seg) = if forward { ((i + 1) % n, i) } else { ((i + n - 1) % n, (i + n - 1) % n) };
        let (a, b) = (pts[i], pts[j]);
        let len = (b - a).length();
        stayed &= on[seg];
        if left <= len {
            return Ok(Some((a + (b - a) * (left / len.max(1e-300)), stayed)));
        }
        left -= len;
        i = j;
    }
    Ok(None)
}

/// The offset's scope: extended to the face's boundary, imprinted on it, trimmed.
fn finish_offset(ev: &mut EvalCtx, face: &Shape, mut new_edges: Vec<Shape>, extend: bool, split: bool) -> FResult<Vec<Shape>> {
    if extend {
        extend_to_face_boundary(&mut new_edges, face, ev.model_extent())?;
    }
    if split {
        // A geodesic offset split onto its face leaves a spline there, straight as it is (live
        // c2-cov2-curves-project-bridge-fit-offset-helix's Offset curve split approximate: the top's 60 mm edge at y 32 a
        // SPLINE; the Euclidean one before it LINEs).
        if ev.is("offsetType", "GEODESIC") {
            for e in new_edges.iter_mut() {
                if let Ok(k::Curve::Line { .. }) = e.edge_curve() {
                    let (a, b) = e.endpoints()?;
                    *e = k::make_bspline(&[a, a.lerp(b, 1.0 / 3.0), a.lerp(b, 2.0 / 3.0), b], None, &[0.0, 1.0], &[4, 4], 3, false)?;
                }
            }
        }
        split_by_offset(ev, face, &new_edges)?;
        return Ok(Vec::new());
    }
    let wire = k::make_wire(&new_edges)?;
    Ok(vec![if extend && ev.bool("trim") { trim_offset(ev, &wire, &new_edges)? } else { wire }])
}

/// Circles around a cylinder's or cone's axis offset on its face (live 2538, start pin: the top edge 2 mm down the
/// side is the circle at z 28): each point moved along the face's generator, the same for a geodesic and a Euclidean
/// distance. A Euclidean offset as far as the edge's radius fails in live (its tube about the edge folds onto itself).
fn offset_parallels(body: Option<&Shape>, face: &Shape, edges: &[Shape], d: f64, euclidean: bool) -> FResult<Vec<Shape>> {
    let unsupported = || err("Offset curve supports planar faces, and circles around a cylinder's or cone's axis");
    // Lines along a cylinder (a fillet's edge, live oc76-euclidean): turned about its axis, by the arc (geodesic) or the
    // chord (Euclidean) of the distance.
    if let k::Surface::Cylinder { origin, axis, radius, .. } = face.face_surface()?
        && edges.iter().all(|e| matches!(e.edge_curve(), Ok(k::Curve::Line { direction, .. }) if direction.normalize().cross(axis.normalize()).length() < 1e-9))
    {
        if euclidean && d >= 2.0 * radius - 1e-9 {
            return crate::regen::eval::err_at(&["edges"], OFFSET_FAILED);
        }
        let angle = if euclidean { 2.0 * (d / (2.0 * radius)).asin() } else { d / radius };
        let turn = |p: DVec3, t: f64| origin + DQuat::from_axis_angle(axis.normalize(), t) * (p - origin);
        let (a, b) = edges[0].endpoints()?;
        let off_face = |t: f64| k::make_vertex(turn((a + b) * 0.5, t)).and_then(|v| k::distance(face, &v)).map(|x| x.distance).unwrap_or(f64::INFINITY);
        let Some(t) = [angle, -angle].into_iter().find(|&t| off_face(t) < 1e-7 * d.max(1e-3)) else {
            return crate::regen::eval::err_at(&["edges"], OFFSET_FAILED);
        };
        return edges.iter().map(|e| {
            let (p, q) = e.endpoints()?;
            k::make_line(turn(p, t), turn(q, t)).map_err(|e| FeatureError::at(&["edges"], format!("{OFFSET_FAILED} ({e})")))
        }).collect();
    }
    let tol = 1e-7 * d.max(1e-3);
    let gap = |p: DVec3| k::make_vertex(p).and_then(|v| k::distance(face, &v)).map(|x| x.distance).unwrap_or(f64::INFINITY);
    // Sections across an extruded side (an ellipse's or a spline's, live oc125-ell-flip-2, -spl-targets): moved along it.
    if let k::Surface::Extrusion { direction } = face.face_surface()? {
        let dir = direction.normalize();
        let mut mid = None;
        for e in edges {
            let info = e.edge_info()?;
            let pts: Vec<DVec3> = (0..=8).map(|i| e.point_at(info.first_param + (info.last_param - info.first_param) * i as f64 / 8.0)).collect::<Result<_, _>>()?;
            if pts.iter().any(|p| (*p - pts[0]).dot(dir).abs() > 1e-9) {
                return unsupported();
            }
            mid.get_or_insert(pts[4]);
        }
        let Some(mid) = mid else { return unsupported() };
        // Past the side's end the op fails, no field at fault (live oc125-ell-flip-2 s6).
        let Some(s) = [d, -d].into_iter().find(|&s| gap(mid + dir * s) < tol) else {
            return Err(FeatureError::new(OFFSET_FAILED));
        };
        return edges.iter().map(|e| e.translated(dir * s).map_err(|e| FeatureError::at(&["edges"], format!("{OFFSET_FAILED} ({e})")))).collect();
    }
    let (axis, apex) = match face.face_surface()? {
        k::Surface::Cylinder { axis, .. } => (axis.normalize(), None),
        k::Surface::Cone { axis, apex, .. } => (axis.normalize(), Some(apex)),
        _ => return unsupported(),
    };
    let generator = |p: DVec3| apex.map_or(axis, |a: DVec3| (p - a).normalize_or(axis));
    let mut moved: Vec<(Vec<DVec3>, bool)> = Vec::new();
    for e in edges {
        let k::Curve::Circle { axis: ca, radius, .. } = e.edge_curve()? else { return unsupported() };
        if ca.normalize().cross(axis).length() > 1e-9 {
            return unsupported();
        }
        // (Live marks the Edges field: psui's offset-curve-euclidean-round.)
        if euclidean && d >= radius - 1e-9 {
            return crate::regen::eval::err_at(&["edges"], OFFSET_FAILED);
        }
        let info = e.edge_info()?;
        let pts: Vec<DVec3> = [0.0, 0.5, 1.0].iter().map(|t| e.point_at(info.first_param + (info.last_param - info.first_param) * t)).collect::<Result<_, _>>()?;
        let closed = (pts[0] - pts[2]).length() < 1e-9;
        moved.push((pts, closed));
    }
    let at = |pts: &[DVec3], s: f64| -> Vec<DVec3> { pts.iter().map(|&p| p + generator(p) * s).collect() };
    let off_face = |s: f64| -> f64 {
        let q = at(&moved[0].0, s)[1];
        k::make_vertex(q).and_then(|v| k::distance(face, &v)).map(|x| x.distance).unwrap_or(f64::INFINITY)
    };
    let s = [d, -d].into_iter().map(|s| (off_face(s), s)).filter(|(g, _)| *g < tol).map(|(_, s)| s).next();
    let Some(s) = s else {
        return match body {
            Some(body) if apex.is_none() && !euclidean => over_rim(body, face, &moved, axis, d, tol),
            _ => crate::regen::eval::err_at(&["edges"], OFFSET_FAILED),
        };
    };
    moved.iter().map(|(pts, closed)| {
        let q = at(pts, s);
        let shape = if *closed {
            let center = q[1] - (q[1] - q[0]) * 0.5;
            let r = (q[1] - center).length();
            k::make_circle(center, axis, r)
        } else {
            k::make_arc_3pts(q[0], q[1], q[2])
        };
        shape.map_err(|e| FeatureError::at(&["edges"], format!("{OFFSET_FAILED} ({e})")))
    }).collect()
}

/// Full circles round a cylinder whose offset runs past the side's far rim: the rest goes on across the flat face there
/// (live oc125-cyl-top-25: the r 10 cylinder's top circle 25 mm down its 20 mm side is an r 5 circle on the bottom).
fn over_rim(body: &Shape, side: &Shape, circles: &[(Vec<DVec3>, bool)], axis: DVec3, d: f64, tol: f64) -> FResult<Vec<Shape>> {
    fn failed<T>() -> FResult<T> {
        crate::regen::eval::err_at(&["edges"], OFFSET_FAILED)
    }
    let gap = |f: &Shape, p: DVec3| k::make_vertex(p).and_then(|v| k::distance(f, &v)).map(|x| x.distance).unwrap_or(f64::INFINITY);
    let start = circles[0].0[1];
    let step = d * 1e-3;
    let Some(sign) = [1.0, -1.0].into_iter().find(|s| gap(side, start + axis * (s * step)) < step * 0.1) else { return failed() };
    let mut h = 0.0f64;
    for e in side.edges() {
        let (a, b) = e.endpoints()?;
        h = h.max((a - start).dot(axis) * sign).max((b - start).dot(axis) * sign);
    }
    let rest = d - h;
    if rest <= tol {
        return failed();
    }
    let rim = start + axis * (sign * h);
    let across = body.faces().into_iter().find(|f| {
        !f.is_same(side) && gap(f, rim) < tol && f.face_plane().ok().flatten().is_some_and(|p| p.unit_normal().cross(axis).length() < 1e-9)
    });
    let Some(across) = across else { return failed() };
    circles.iter().map(|(pts, closed)| {
        if !closed {
            return failed();
        }
        let center = pts[1] - (pts[1] - pts[0]) * 0.5 + axis * (sign * h);
        let out = (pts[1] + axis * (sign * h) - center).normalize_or(DVec3::X);
        let r = (pts[1] - pts[0]).length() * 0.5;
        let Some(r) = [r - rest, r + rest].into_iter().find(|&q| q > tol && gap(&across, center + out * q) < tol) else { return failed() };
        k::make_circle(center, axis, r).map_err(|e| FeatureError::at(&["edges"], format!("{OFFSET_FAILED} ({e})")))
    }).collect()
}

/// Offset, extend and split (live 1813): the offset's edges imprinted on the face's body, no wire body.
fn split_by_offset(ev: &mut EvalCtx, face: &Shape, edges: &[Shape]) -> FResult<()> {
    let Some(bi) = ev.ctx.bodies.iter().position(|b| b.shape.index_of(face, ShapeType::Face).is_some()) else {
        return err("Select target faces");
    };
    let body = ev.ctx.bodies[bi].clone();
    let res = k::imprint_kept(&body.shape, edges).map_err(|e| FeatureError::new(format!("The faces could not be split: {e}")))?;
    let names = ev.name_result(&[&body.shape_names(), &ShapeNames::default()], &res.history, &res.shape, &BTreeMap::new(), None);
    ev.replace_body(bi, res.shape, names);
    Ok(())
}

/// The point and unit tangent at arc length `s` along a chain of forward edges.
fn chain_point_at_length(edges: &[Shape], s: f64) -> FResult<(DVec3, DVec3)> {
    let mut left = s.max(0.0);
    for (i, e) in edges.iter().enumerate() {
        let len = e.length()?;
        if left > len && i + 1 < edges.len() {
            left -= len;
            continue;
        }
        let info = e.edge_info()?;
        let (a, b) = (info.first_param, info.last_param);
        // Arc length along the edge by its chords, then the parameter there.
        let n = 256;
        let mut prev = e.point_at(a)?;
        let mut acc = 0.0;
        let mut u = b;
        for j in 1..=n {
            let t = a + (b - a) * j as f64 / n as f64;
            let p = e.point_at(t)?;
            let d = (p - prev).length();
            if acc + d >= left {
                let f = if d > 0.0 { (left - acc) / d } else { 0.0 };
                u = t - (b - a) / n as f64 * (1.0 - f);
                break;
            }
            acc += d;
            prev = p;
        }
        return Ok((e.point_at(u)?, e.tangent_at(u)?.normalize_or_zero()));
    }
    err("Unable to trim to specifications.")
}

/// Offset and extend's Trim (std offsetCurveOnFace.fs): Start trim and End trim (Equal trim: the start's) off the
/// curve's ends, with std's two trim arrows along the curve at the cuts.
fn trim_offset(ev: &mut EvalCtx, wire: &Shape, edges: &[Shape]) -> FResult<Shape> {
    let (start, end) = edges.first().zip(edges.last()).map(|(f, l)| (f.endpoints().map(|x| x.0), l.endpoints().map(|x| x.1))).ok_or_else(|| FeatureError::new("Unable to trim to specifications."))?;
    if (start? - end?).length() < 1e-9 {
        return err("Cannot trim closed offset curve.");
    }
    let s0 = ev.length("startTrim")?;
    let s1 = if ev.bool("equalTrim") { s0 } else { ev.length("endTrim")? };
    let total: f64 = edges.iter().map(|e| e.length()).sum::<Result<f64, _>>()?;
    let fail = s0 + s1 > total - 1e-9;
    let (p0, t0) = chain_point_at_length(edges, s0.min(total))?;
    let (p1, t1) = chain_point_at_length(edges, (total - s1).max(0.0))?;
    use crate::display::FeatureManipulator as M;
    let arrow = |base: DVec3, direction: DVec3, primary: &str| M::Linear { base, direction, offset: 0.0, min: f64::NEG_INFINITY, max: f64::INFINITY, secondary: false, tangential: false, primary: Some(primary.into()) };
    ev.manipulators.push(("startTrimManipulator".into(), arrow(p0 + t0 * (s0 - total).max(0.0), t0, "startTrim")));
    if !ev.bool("equalTrim") {
        ev.manipulators.push(("endTrimManipulator".into(), arrow(p1 + t1 * (total - s1).min(0.0), t1, "endTrim")));
    }
    if fail {
        return Err(FeatureError { faulty: vec!["startTrim", "endTrim"], ..FeatureError::new("Unable to trim to specifications.") });
    }
    let cuts: Vec<DVec3> = [(s0, p0), (s1, p1)].into_iter().filter(|(d, _)| *d > 1e-12).map(|(_, p)| p).collect();
    if cuts.is_empty() {
        return Ok(wire.clone());
    }
    let tools: Vec<Shape> = cuts.iter().map(|p| k::make_vertex(*p)).collect::<Result<_, _>>()?;
    let res = k::split(std::slice::from_ref(wire), &tools, &k::BooleanOptions::default())?;
    let (mid, _) = chain_point_at_length(edges, s0 + (total - s0 - s1) / 2.0)?;
    let at = k::make_vertex(mid)?;
    chain_split_pieces(&res.shape, &tools)?
        .into_iter()
        .min_by(|a, b| k::distance(a, &at).map(|d| d.distance).unwrap_or(f64::INFINITY).total_cmp(&k::distance(b, &at).map(|d| d.distance).unwrap_or(f64::INFINITY)))
        .ok_or_else(|| FeatureError::new("Unable to trim to specifications."))
}

/// Offset and extend: each open end of the offset chain continues along its tangent to the face's boundary.
fn extend_to_face_boundary(edges: &mut Vec<Shape>, face: &Shape, extent: f64) -> FResult<()> {
    let (Some(first), Some(last)) = (edges.first(), edges.last()) else { return Ok(()) };
    let start = first.endpoints()?.0;
    let end = last.endpoints()?.1;
    if (start - end).length() < 1e-9 {
        return Ok(());
    }
    let boundary = Shape::compound(&face.edges());
    // The nearest boundary crossing ahead of `p` along `t`.
    let hit = |p: DVec3, t: DVec3| -> FResult<Option<DVec3>> {
        let ray = k::make_line(p, p + t * extent * 4.0)?;
        let sec = k::section(&ray, &boundary)?;
        let best = sec.shape.vertices().iter().filter_map(|v| v.vertex_point().ok()).map(|q| (q - p).dot(t)).filter(|s| *s > 1e-9).fold(f64::INFINITY, f64::min);
        Ok(best.is_finite().then(|| p + t * best))
    };
    // The chain's edges are new and run forward, start to end.
    let t0 = -first.tangent_at(first.edge_info()?.first_param)?.normalize_or_zero();
    let t1 = last.tangent_at(last.edge_info()?.last_param)?.normalize_or_zero();
    let (start_hit, end_hit) = (hit(start, t0)?, hit(end, t1)?);
    // Each extension its own edge (live 1813: three edges).
    if let Some(q) = start_hit {
        edges.insert(0, k::make_line(q, start)?);
    }
    if let Some(q) = end_hit {
        edges.push(k::make_line(end, q)?);
    }
    Ok(())
}

// ------------------------------------------------------------------ isoparametric curve

pub fn isoparametric_curve(ev: &mut EvalCtx) -> FResult<()> {
    let Some(&(bi, fi)) = ev.resolve_faces(ev.query("face")).first() else { return crate::regen::eval::err_at(&["face"], "Select face to create isoparametric curve.") };
    let face = ev.face_shape(bi, fi)?;
    let [u0, u1, v0, v1] = face.uv_bounds()?;
    let along_u = ev.is("directionType", "U_DIRECTION");
    // Round a closed direction (a torus's tube) its two ends are one isoline.
    let at = |t: f64, s: f64| if along_u { face.point_at_uv(u0 + (u1 - u0) * t, v0 + (v1 - v0) * s) } else { face.point_at_uv(u0 + (u1 - u0) * s, v0 + (v1 - v0) * t) };
    let mut periodic = true;
    for j in 0..=4 {
        let s = j as f64 / 4.0;
        periodic &= at(0.0, s)?.distance(at(1.0, s)?) < 1e-9;
    }
    let mut positions = Vec::new();
    if ev.bool("equalSpacing") {
        // Auto-spaced isolines run from one end of the face's range to the other (live cv50: U on an R5 fillet's face
        // gives its two edges and the middle, V only the middle, its ends being the mitres' corner points), round a
        // closed direction n apart (live ip117-torus: three tube circles 120° apart).
        let n = ev.integer("nCurves")?.max(1);
        positions = match n {
            1 => vec![0.5],
            _ if periodic => (0..n).map(|i| i as f64 / n as f64).collect(),
            _ => (0..n).map(|i| i as f64 / (n - 1) as f64).collect(),
        };
    } else {
        let items = ev.params.array("uvParamList");
        if items.is_empty() {
            return err("Select an option for position.");
        }
        // Std: a Select point with nothing picked is a warning and skipped; with no curve left the feature fails
        // (live iso72-point: the title turns red with the same text).
        let no_point = crate::regen::custom_features::error_text("ISOPARAMETRIC_CURVE_SELECT_POINT");
        for item in items {
            if item.bool("selectPoint") {
                let Some(p) = item.query("point").first().and_then(|r| ev.resolve_vertex_point(r)) else {
                    if !ev.warnings.contains(&no_point) {
                        ev.warnings.push(no_point.clone());
                    }
                    continue;
                };
                let pr = face.project_point(p)?;
                positions.push(if along_u { (pr.u - u0) / (u1 - u0) } else { (pr.v - v0) / (v1 - v0) });
            } else {
                positions.push(ev.eval_num_in(item, "uvValue", crate::params::NumKind::Real)?);
            }
        }
        if positions.is_empty() {
            ev.warnings.clear();
            return err(no_point);
        }
    }
    let mut wires = Vec::new();
    let mut missed = false;
    let n = 32;
    for t in positions {
        let t = t.clamp(0.0, 1.0);
        // U direction: the curves of constant u (live cv50: along an R5 fillet's axis).
        let uv = |s: f64| if along_u { (u0 + (u1 - u0) * t, v0 + (v1 - v0) * s) } else { (u0 + (u1 - u0) * s, v0 + (v1 - v0) * t) };
        let param = |p: DVec3| -> FResult<f64> {
            let pr = face.project_point(p)?;
            Ok(if along_u { (pr.v - v0) / (v1 - v0) } else { (pr.u - u0) / (u1 - u0) })
        };
        let mut made = false;
        // Each isoline is trimmed to the face (a run per stretch inside it).
        for (a, b) in iso_runs_on_face(&face, &uv, &param)? {
            let mut pts = Vec::with_capacity(n + 1);
            for i in 0..=n {
                let (u, v) = uv(a + (b - a) * i as f64 / n as f64);
                pts.push(face.point_at_uv(u, v)?);
            }
            if pts.windows(2).map(|w| (w[1] - w[0]).length()).sum::<f64>() < 1e-6 {
                continue;
            }
            let closed = (pts[0] - pts[n]).length() < 1e-9;
            // A closed one along the face's boundary isn't made, an open one is (live ip117: a cylinder's and a cone's
            // end circles left out, a freeform side's end splines and lines made).
            if closed && !periodic && (t < 1e-12 || t > 1.0 - 1e-12) {
                continue;
            }
            // The surface's own isoline (live ip117 / cv-isoparametric: a plane's or cylinder's lines, a cylinder's circles).
            let (fixed, s0, s1) = if along_u { (u0 + (u1 - u0) * t, v0 + (v1 - v0) * a, v0 + (v1 - v0) * b) } else { (v0 + (v1 - v0) * t, u0 + (u1 - u0) * a, u0 + (u1 - u0) * b) };
            let e = face.iso_edge(along_u, fixed, s0, s1)?;
            wires.push(k::make_wire(&[e])?);
            made = true;
        }
        missed |= !made;
    }
    if missed {
        ev.infos.push(SOME_ISO_CURVES_FAILED.into());
    }
    add_wire_bodies(ev, wires)
}

const SOME_ISO_CURVES_FAILED: &str = "Some curves could not be created.";

/// The stretches (from, to) of an isoline `uv(s)`, s in 0..1, that lie on the face: their ends found by bisection, then
/// put on the face's boundary where the isoline crosses it (`param` maps a point back to s), as the in-face test is only
/// as sharp as the boundary edges' tolerance (a fillet's mitres).
fn iso_runs_on_face(face: &Shape, uv: &dyn Fn(f64) -> (f64, f64), param: &dyn Fn(DVec3) -> FResult<f64>) -> FResult<Vec<(f64, f64)>> {
    const M: usize = 64;
    let inside = |s: f64| -> FResult<bool> {
        let (u, v) = uv(s);
        Ok(face.contains_uv(u, v, 1e-7)?)
    };
    let edge = |mut on: f64, mut off: f64| -> FResult<f64> {
        for _ in 0..40 {
            let mid = (on + off) / 2.0;
            if inside(mid)? { on = mid } else { off = mid }
        }
        Ok(on)
    };
    let flags = (0..=M).map(|i| inside(i as f64 / M as f64)).collect::<FResult<Vec<bool>>>()?;
    let mut runs = Vec::new();
    let mut i = 0;
    while i <= M {
        if !flags[i] {
            i += 1;
            continue;
        }
        let j = (i..=M).take_while(|&j| flags[j]).last().unwrap_or(i);
        let s = |k: usize| k as f64 / M as f64;
        let a = if i == 0 { 0.0 } else { edge(s(i), s(i - 1))? };
        let b = if j == M { 1.0 } else { edge(s(j), s(j + 1))? };
        runs.push((a, b));
        i = j + 1;
    }
    if runs.iter().all(|&(a, b)| a == 0.0 && b == 1.0) {
        return Ok(runs);
    }
    let at = |s: f64| -> FResult<DVec3> {
        let (u, v) = uv(s);
        Ok(face.point_at_uv(u, v)?)
    };
    let line = k::make_interpolated_spline(&(0..=M).map(|i| at(i as f64 / M as f64)).collect::<FResult<Vec<_>>>()?, &[], false)?;
    let crossings: Vec<DVec3> = k::section(&line, &Shape::compound(&face.edges()))?.shape.vertices().iter().filter_map(|v| v.vertex_point().ok()).collect();
    let snap = |s: f64| -> FResult<f64> {
        if s == 0.0 || s == 1.0 {
            return Ok(s);
        }
        let p = at(s)?;
        match crossings.iter().min_by(|a, b| (**a - p).length().total_cmp(&(**b - p).length())) {
            Some(&c) if (c - p).length() < 1e-4 => Ok(param(c)?.clamp(0.0, 1.0)),
            _ => Ok(s),
        }
    };
    runs.into_iter().map(|(a, b)| Ok((snap(a)?, snap(b)?))).collect()
}

// ------------------------------------------------------------------ edit curve

pub fn edit_curve(ev: &mut EvalCtx) -> FResult<()> {
    // std's editCurve.fs (its approximation, elevation, planarization and control point edits, its triad and UVN
    // manipulators); natively only without the FeatureScript host.
    if crate::regen::custom_features::host().is_some() && std::env::var_os("NOSHAPE_EDIT_CURVE_NATIVE").is_none() {
        return crate::regen::custom_features::evaluate_std(ev, "editCurve.fs", "editCurve");
    }
    let refs = ev.query("wire");
    let edges = curve_edges(ev, refs)?;
    if edges.is_empty() {
        return crate::regen::eval::err_at(&["wire"], "Select curves.");
    }
    let single_body = match refs {
        [r @ Reference::Body(_)] => ev.resolve_bodies(std::slice::from_ref(r)).first().copied().filter(|&i| ev.ctx.bodies[i].kind == BodyKind::Wire),
        _ => None,
    };
    if single_body.is_none() && edges.len() > 1 && !ev.bool("approximate") {
        return crate::regen::eval::err_at(&["wire"], "Input curve has multiple edges. It needs to be reapproximated.");
    }
    let chain = order_chain(&edges, 1e-6)?;
    let ends = sample_chain(&chain, 1)?;
    let closed = ends.len() > 2 && (ends[0] - ends[ends.len() - 1]).length() < 1e-7;
    let mut pts = if ev.bool("approximate") {
        let n = ev.integer("approximationMaxCPs")?.max(4) as usize;
        resample(&sample_chain(&chain, 64)?, n)
    } else {
        sample_chain(&chain, 48)?
    };
    let mut changed = ev.bool("approximate");
    if ev.bool("planarize") {
        let (o, n) = match ev.enum_("planeReference") {
            "YZPLANE" => (DVec3::ZERO, DVec3::X),
            "XZPLANE" => (DVec3::ZERO, DVec3::Y),
            "XYPLANE" => (DVec3::ZERO, DVec3::Z),
            "CUSTOM" => {
                let Some(r) = ev.query("referencePlane").first() else { return crate::regen::eval::err_at(&["referencePlane"], "Select reference plane.") };
                let f = ev.resolve_plane(r).ok_or_else(|| FeatureError::new("Cannot resolve plane."))?;
                (f.origin, f.normal)
            }
            _ => best_fit_plane(&pts).ok_or_else(|| crate::regen::eval::FeatureError::at(&["wire"], "Cannot compute best fit plane."))?,
        };
        for p in &mut pts {
            *p -= n * (*p - o).dot(n);
        }
        changed = true;
    }
    let mut shape = if changed {
        if closed {
            pts.pop();
        }
        k::make_wire(&[k::make_interpolated_spline(&pts, &[], closed)?])?
    } else {
        k::make_wire(&chain.into_iter().map(|(e, _)| e).collect::<Vec<_>>())?
    };
    if ev.bool("editControlPoints") && !ev.params.array("controlPointEdits").is_empty() {
        shape = edit_control_points(ev, &shape)?;
    }
    match single_body {
        Some(bi) => {
            replace_wire_body(ev, bi, shape);
            Ok(())
        }
        None => add_wire_bodies(ev, vec![shape]),
    }
}

/// Apply the "Points overrides" of Edit curve: the curve (one edge) is
/// converted to its exact B-spline (`Shape::edge_bspline`), each override
/// moves control point `index` to its reference point (default: the
/// original control point) plus the X/Y/Z offset, and multiplies its weight.
/// Offsets are along world axes in XYZ mode; in the UVN modes U follows the
/// curve tangent at the closest curve point (UVN tangent) or the control
/// polygon leg (UVN control polygon), N is the curve plane normal (or a
/// perpendicular), V = N x U.
fn edit_control_points(ev: &EvalCtx, wire: &Shape) -> FResult<Shape> {
    let edges = wire.edges();
    let [edge] = edges.as_slice() else { return crate::regen::eval::err_at(&["wire"], "Input curve has multiple edges. It needs to be reapproximated.") };
    let mut d = edge.edge_bspline()?;
    let n = d.poles.len();
    let orig = d.poles.clone();
    let normal = wire.find_plane(1e-7).ok().flatten().map(|p| p.unit_normal());
    let mode = ev.enum_("editPointMode").to_string();
    let info = edge.edge_info()?;
    for item in ev.params.array("controlPointEdits") {
        let idx = ev.eval_num_in(item, "index", crate::params::NumKind::Integer)?.round();
        if idx < 0.0 || idx as usize >= n {
            return err(format!("Control point index {} is too large (the curve has {n} control points)", idx as i64));
        }
        let i = idx as usize;
        let base = match item.query("reference").first() {
            Some(r) => ev.resolve_vertex_point(r).ok_or_else(|| FeatureError::new("A control point reference no longer exists"))?,
            None => orig[i],
        };
        let off = DVec3::new(
            ev.eval_num_in(item, "x", crate::params::NumKind::Length).unwrap_or(0.0),
            ev.eval_num_in(item, "y", crate::params::NumKind::Length).unwrap_or(0.0),
            ev.eval_num_in(item, "z", crate::params::NumKind::Length).unwrap_or(0.0),
        );
        let off = if mode == "XYZ" {
            off
        } else {
            let u = if mode == "UVN_CONTROL_POLYGON" {
                let (a, b) = if i + 1 < n { (orig[i], orig[i + 1]) } else { (orig[i.saturating_sub(1)], orig[i]) };
                (b - a).normalize_or_zero()
            } else {
                // Tangent at the curve point closest to the control point.
                let samples = 64;
                let (mut best, mut best_d) = (info.first_param, f64::INFINITY);
                for k2 in 0..=samples {
                    let t = info.first_param + (info.last_param - info.first_param) * k2 as f64 / samples as f64;
                    if let Ok(p) = edge.point_at(t)
                        && p.distance(orig[i]) < best_d
                    {
                        best_d = p.distance(orig[i]);
                        best = t;
                    }
                }
                edge.tangent_at(best).unwrap_or(DVec3::X).normalize_or_zero()
            };
            let u = if u.length_squared() < 0.5 { DVec3::X } else { u };
            let nn = normal.filter(|v| v.cross(u).length() > 1e-6).unwrap_or_else(|| u.any_orthonormal_vector());
            let nn = (nn - u * nn.dot(u)).normalize();
            let v = nn.cross(u);
            u * off.x + v * off.y + nn * off.z
        };
        d.poles[i] = base + off;
        let w = ev.eval_num_in(item, "weight", crate::params::NumKind::Real).unwrap_or(1.0);
        if (w - 1.0).abs() > 1e-12 {
            if w <= 0.0 {
                return crate::regen::eval::err_at(&["controlPointEdits"], "Error regenerating: a parameter is out of range.");
            }
            let ws = d.weights.get_or_insert_with(|| vec![1.0; n]);
            ws[i] *= w;
        }
    }
    Ok(k::make_wire(&[k::make_bspline_edge(&d)?])?)
}

/// Resample a polyline to `n` points evenly spaced by arc length.
fn resample(pts: &[DVec3], n: usize) -> Vec<DVec3> {
    let mut cum = vec![0.0];
    for w in pts.windows(2) {
        cum.push(cum.last().copied().unwrap_or(0.0) + (w[1] - w[0]).length());
    }
    let total = cum.last().copied().unwrap_or(0.0);
    if total <= 0.0 || n < 2 {
        return pts.to_vec();
    }
    let mut out = Vec::with_capacity(n);
    let mut j = 0;
    for i in 0..n {
        let s = total * i as f64 / (n - 1) as f64;
        while j + 1 < cum.len() - 1 && cum[j + 1] < s {
            j += 1;
        }
        let seg = (cum[j + 1] - cum[j]).max(1e-300);
        let t = ((s - cum[j]) / seg).clamp(0.0, 1.0);
        out.push(pts[j].lerp(pts[j + 1], t));
    }
    out
}

/// Least-squares plane through points: (centroid, unit normal).
fn best_fit_plane(pts: &[DVec3]) -> Option<(DVec3, DVec3)> {
    if pts.len() < 3 {
        return None;
    }
    let c = pts.iter().fold(DVec3::ZERO, |a, p| a + *p) / pts.len() as f64;
    let mut m = nalgebra::Matrix3::<f64>::zeros();
    for p in pts {
        let d = *p - c;
        let v = nalgebra::Vector3::new(d.x, d.y, d.z);
        m += v * v.transpose();
    }
    let eig = m.symmetric_eigen();
    let (imin, _) = eig.eigenvalues.iter().enumerate().min_by(|a, b| a.1.total_cmp(b.1))?;
    let n = eig.eigenvectors.column(imin);
    let n = DVec3::new(n[0], n[1], n[2]);
    (n.length() > 1e-12).then(|| (c, n.normalize()))
}

// ------------------------------------------------------------------ routing curve

pub fn routing_curve(ev: &mut EvalCtx) -> FResult<()> {
    let base = match ev.query("curveBaseCSys").first() {
        Some(r) => match ev.resolve_connector(r) {
            Some(c) => (c.origin, c.x, c.z.cross(c.x), c.z),
            None => (ev.resolve_vertex_point(r).ok_or_else(|| FeatureError::new("Curve reference could not be resolved"))?, DVec3::X, DVec3::Y, DVec3::Z),
        },
        None => (DVec3::ZERO, DVec3::X, DVec3::Y, DVec3::Z),
    };
    let items = ev.params.array("points");
    let mut pts: Vec<DVec3> = Vec::new();
    let mut tangents: Vec<DVec3> = Vec::new();
    let mut radii: Vec<Option<f64>> = Vec::new();
    for item in items {
        let num = |id: &str| ev.eval_num_in(item, id, crate::params::NumKind::Length);
        let (dx, dy, dz) = (num("dx")?, num("dy")?, num("dz")?);
        let p = match item.enum_("referenceType") {
            "VERTEX" => {
                let r = item.query("vertex").first().ok_or_else(|| FeatureError::new("Select a vertex for each vertex-referenced point"))?;
                ev.resolve_vertex_point(r).ok_or_else(|| FeatureError::new("A point's vertex no longer exists"))? + DVec3::new(dx, dy, dz)
            }
            "CURVE" => {
                let edges = curve_edges(ev, item.query("curve"))?;
                if edges.is_empty() {
                    return crate::regen::eval::err_at(&["points"], "No curve selected.");
                }
                let samples = sample_chain(&order_chain(&edges, 1e-6)?, 64)?;
                let t = ev.eval_num_in(item, "curveParameter", crate::params::NumKind::Real)?.clamp(0.0, 1.0);
                point_at_fraction(&samples, t) + DVec3::new(dx, dy, dz)
            }
            "RELATIVE" => pts.last().copied().unwrap_or(base.0) + DVec3::new(dx, dy, dz),
            _ => base.0 + base.1 * dx + base.2 * dy + base.3 * dz,
        };
        let tangent = if item.bool("hasDerivative") {
            let d = match item.enum_("derivativeAlignment") {
                "X" => base.1,
                "Y" => base.2,
                "DIRECTION" => item.query("derivativeDirection").first().and_then(|r| ev.resolve_direction(r)).ok_or_else(|| FeatureError::new("Select a derivative direction"))?,
                _ => base.3,
            };
            let m = ev.eval_num_in(item, "magnitude", crate::params::NumKind::Real)?;
            d * m * if item.bool("oppositeDirection") { -1.0 } else { 1.0 }
        } else {
            DVec3::ZERO
        };
        let radius = if item.bool("overrideBendRadius") { Some(ev.eval_num_in(item, "pointBendRadius", crate::params::NumKind::Length)?) } else { None };
        pts.push(p);
        tangents.push(tangent);
        radii.push(radius);
    }
    if pts.is_empty() {
        match ev.enum_("inputType") {
            "VERTEX" => {
                for r in ev.query("inputVertices") {
                    pts.push(ev.resolve_vertex_point(r).ok_or_else(|| FeatureError::new("A selected vertex no longer exists"))?);
                }
            }
            "CURVE" => {
                let edges = curve_edges(ev, ev.query("inputCurve"))?;
                if !edges.is_empty() {
                    let samples = sample_chain(&order_chain(&edges, 1e-6)?, 64)?;
                    let n = ev.integer("samples")?.max(2);
                    for i in 0..n {
                        pts.push(point_at_fraction(&samples, i as f64 / (n - 1) as f64));
                    }
                }
            }
            _ => {}
        }
        tangents = vec![DVec3::ZERO; pts.len()];
        radii = vec![None; pts.len()];
    }
    // Drop consecutive duplicates.
    let mut keep = vec![true; pts.len()];
    for i in 1..pts.len() {
        if (pts[i] - pts[i - 1]).length() < 1e-9 {
            keep[i] = false;
        }
    }
    let filt = |v: Vec<DVec3>| -> Vec<DVec3> { v.into_iter().zip(keep.iter()).filter(|(_, k)| **k).map(|(x, _)| x).collect() };
    let radii: Vec<Option<f64>> = radii.into_iter().zip(keep.iter()).filter(|(_, k)| **k).map(|(x, _)| x).collect();
    let mut pts = filt(pts);
    let mut tangents = filt(tangents);
    let closed = ev.bool("isPeriodic");
    if closed && pts.len() > 2 && (pts[0] - pts[pts.len() - 1]).length() < 1e-9 {
        pts.pop();
        tangents.pop();
    }
    // std's texts on the Points list (live 1722); the title reads
    // "Routing curve (0 mm)" then.
    ev.computed.push(("curveLength".into(), crate::display::ComputedValue::Length(0.0)));
    if !closed && pts.len() < 2 {
        return err_at(&["points"], "Create at least two non-coincident points.");
    }
    if closed && pts.len() < 3 {
        return err_at(&["points"], "Create at least three non-coincident points.");
    }
    let wire = if ev.is("curveType", "POLYLINE") {
        let global = ev.length("bendRadius")?;
        let r: Vec<f64> = (0..pts.len()).map(|i| radii.get(i).copied().flatten().unwrap_or(global)).collect();
        lines_before_arcs(&filleted_polyline(&pts, &r, closed)?)?
    } else {
        // std's opFitSpline (live: 91.693 mm through (40, 30, 10), (0, 30, 10), (40, 0, 10); closed 134.227 mm). A
        // derivative is its axis times the magnitude times the points' box diagonal (std totalSpan; live rc68-derivative:
        // the last point's X at 1 and 2, 93.916 and 95.005 mm); only at the ends, the fit with end derivatives, else
        // OCCT's interpolation through them.
        let (lo, hi) = pts.iter().fold((DVec3::splat(f64::MAX), DVec3::splat(f64::MIN)), |(lo, hi), p| (lo.min(*p), hi.max(*p)));
        let tangents: Vec<DVec3> = tangents.iter().map(|t| *t * (hi - lo).length()).collect();
        let nonzero = |t: &DVec3| t.length_squared() > 0.0;
        let inner = tangents.len() > 2 && tangents[1..tangents.len() - 1].iter().any(nonzero);
        if !closed && !tangents.iter().any(nonzero) && ev.bool("hasTargetLength") {
            target_length_spline(&pts, ev.length("targetLength")?)?
        } else if !closed && !inner && tangents.iter().any(nonzero) {
            let end = |t: Option<&DVec3>| t.copied().filter(nonzero);
            k::make_wire(&[fit_spline_edge(&pts, end(tangents.first()), end(tangents.last()))?])?
        } else if tangents.iter().any(nonzero) {
            k::make_wire(&[k::make_interpolated_spline(&pts, &tangents, closed)?])?
        } else {
            let ring: Vec<DVec3> = if closed { pts.iter().chain(pts.first()).copied().collect() } else { pts.clone() };
            k::make_wire(&[fit_spline_edge(&ring, None, None)?])?
        }
    };
    // The feature's name: "Routing curve (61.825 mm)" (std's name template).
    let length = wire.length().unwrap_or(0.0);
    ev.computed.retain(|(k, _)| k != "curveLength");
    ev.computed.push(("curveLength".into(), crate::display::ComputedValue::Length(length)));
    add_wire_bodies(ev, vec![wire])
}

/// std's opFitSpline with a target length (live rc68-target-length: through the three corners at 120 mm a 6-pole, 10-knot
/// cubic): the natural spline's derivatives at its points, all scaled by one factor till the curve is `target` long; a
/// length out of reach is FIT_SPLINE_LENGTH_CONVERGENCE_FAILURE (rc215-target-short: 50 mm, under the 90 mm of chords).
fn target_length_spline(pts: &[DVec3], target: f64) -> FResult<Shape> {
    let fail = || err(crate::regen::custom_features::error_text("FIT_SPLINE_LENGTH_CONVERGENCE_FAILURE"));
    let n = pts.len();
    // Centripetal parameters on [0, 1], as the fit without a target.
    let mut t = vec![0.0];
    for w in pts.windows(2) {
        t.push(t.last().unwrap() + (w[1] - w[0]).length().sqrt());
    }
    let span = t[n - 1];
    t.iter_mut().for_each(|x| *x /= span);
    let h: Vec<f64> = t.windows(2).map(|w| w[1] - w[0]).collect();
    // The natural spline's derivatives (zero second derivative at the ends): a tridiagonal system, Thomas' sweep.
    let (mut a, mut b, mut c, mut d) = (vec![0.0; n], vec![0.0; n], vec![0.0; n], vec![DVec3::ZERO; n]);
    for i in 0..n {
        if i > 0 {
            a[i] = 1.0 / h[i - 1];
            b[i] += 2.0 / h[i - 1];
            d[i] += 3.0 * (pts[i] - pts[i - 1]) / (h[i - 1] * h[i - 1]);
        }
        if i + 1 < n {
            c[i] = 1.0 / h[i];
            b[i] += 2.0 / h[i];
            d[i] += 3.0 * (pts[i + 1] - pts[i]) / (h[i] * h[i]);
        }
    }
    for i in 1..n {
        let f = a[i] / b[i - 1];
        b[i] -= f * c[i - 1];
        let prev = d[i - 1] * f;
        d[i] -= prev;
    }
    let mut m = vec![DVec3::ZERO; n];
    m[n - 1] = d[n - 1] / b[n - 1];
    for i in (0..n - 1).rev() {
        m[i] = (d[i] - m[i + 1] * c[i]) / b[i];
    }
    // Each span a cubic Bézier: the poles beside the points along their derivatives.
    let poles = |s: f64| -> Vec<DVec3> {
        let mut out = vec![pts[0]];
        for i in 0..n - 1 {
            out.push(pts[i] + m[i] * (s * h[i] / 3.0));
            out.push(pts[i + 1] - m[i + 1] * (s * h[i] / 3.0));
        }
        out.push(pts[n - 1]);
        out
    };
    // Gauss-Legendre (8 nodes) on 16 pieces of each span.
    const G: [(f64, f64); 4] = [(0.183_434_642_495_649_8, 0.362_683_783_378_362), (0.525_532_409_916_329, 0.313_706_645_877_887_3), (0.796_666_477_413_626_7, 0.222_381_034_453_374_5), (0.960_289_856_497_536_3, 0.101_228_536_290_376_3)];
    let length = |s: f64| -> f64 {
        let p = poles(s);
        let mut total = 0.0;
        for i in 0..n - 1 {
            let (b0, b3) = (pts[i], pts[i + 1]);
            let (b1, b2) = (p[2 * i + 1], p[2 * i + 2]);
            let speed = |u: f64| (3.0 * ((1.0 - u) * (1.0 - u) * (b1 - b0) + 2.0 * u * (1.0 - u) * (b2 - b1) + u * u * (b3 - b2))).length();
            for j in 0..16 {
                let (lo, w) = (j as f64 / 16.0, 1.0 / 16.0);
                for (x, wt) in G {
                    total += 0.5 * w * wt * (speed(lo + w * 0.5 * (1.0 - x)) + speed(lo + w * 0.5 * (1.0 + x)));
                }
            }
        }
        total
    };
    // The scale by bisection: from the chords (0) up, doubling the top till it passes the target.
    let (mut lo, mut hi) = (0.0, 1.0);
    if length(lo) > target {
        return fail();
    }
    while length(hi) < target {
        hi *= 2.0;
        if hi > 1e6 {
            return fail();
        }
    }
    for _ in 0..100 {
        let mid = 0.5 * (lo + hi);
        if length(mid) < target {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let mut knots = vec![0.0];
    let mut mults = vec![4];
    for &x in &t[1..n - 1] {
        knots.push(x);
        mults.push(2);
    }
    knots.push(1.0);
    mults.push(4);
    Ok(k::make_wire(&[k::make_bspline(&poles(0.5 * (lo + hi)), None, &knots, &mults, 3, false)?])?)
}

/// std's opFitSpline: a cubic B-spline through `pts` at their centripetal parameters on [0, 1], each end with its
/// derivative or natural without one (live 2052; c2-surf-intro-examples' 3D fit spline 2 has only an end one);
/// periodic where the last point is the first; through two points and no derivatives a line.
pub fn fit_spline_edge(pts: &[DVec3], start: Option<DVec3>, end: Option<DVec3>) -> FResult<Shape> {
    if pts.len() < 2 {
        return err("A spline needs at least two points");
    }
    // (std Jog reads its fitted bend reference with evLine.)
    if pts.len() == 2 && start.is_none() && end.is_none() {
        return Ok(k::make_line(pts[0], pts[1])?);
    }
    let closed = pts.len() > 2 && (pts[0] - pts[pts.len() - 1]).length() < 1e-9;
    let ends = start.zip(end);
    // Closed: periodic at the centripetal parameters, as a closed sketch spline (cf-3d-spline's box as live's).
    let fit = if closed && ends.is_none() { noshape_sketch::nurbs::fit_3d_closed(pts) } else { None };
    if closed && fit.is_none() {
        // (OCCT's periodic interpolation runs over the chord length.)
        let chord: f64 = pts.windows(2).map(|w| (w[1] - w[0]).length()).sum::<f64>().max(1e-300);
        let tangents: Vec<DVec3> = ends.map(|(s, e)| vec![s / chord, e / chord]).unwrap_or_default();
        return Ok(k::make_interpolated_spline(&pts[..pts.len() - 1], &tangents, true)?);
    }
    let (knots, poles) = fit.or_else(|| noshape_sketch::nurbs::fit_3d_ends(pts, start, end)).ok_or_else(|| FeatureError::new("The spline could not be fitted"))?;
    let mut unique: Vec<f64> = Vec::new();
    let mut mults: Vec<u32> = Vec::new();
    for k in knots {
        match mults.last_mut() {
            Some(m) if unique.last().is_some_and(|&u| (k - u).abs() < 1e-15) => *m += 1,
            _ => {
                unique.push(k);
                mults.push(1);
            }
        }
    }
    Ok(k::make_bspline(&poles, None, &unique, &mults, 3, false)?)
}

fn point_at_fraction(samples: &[DVec3], t: f64) -> DVec3 {
    let r = resample(samples, 201);
    let i = ((r.len() - 1) as f64 * t).round() as usize;
    r[i.min(r.len() - 1)]
}

/// A bent polyline's edges as Onshape lists them: the lines, then the arcs,
/// each in path order (live "fs (10-25 d)": opPolyline, the Routing curve).
pub fn lines_before_arcs(wire: &Shape) -> FResult<Shape> {
    let is_line: Vec<bool> = wire.edges().iter().map(|e| e.edge_info().is_ok_and(|i| matches!(i.curve, k::Curve::Line { .. }))).collect();
    let n = is_line.len() as u32;
    let order: Vec<u32> = (0..n).filter(|i| is_line[*i as usize]).chain((0..n).filter(|i| !is_line[*i as usize])).collect();
    Ok(k::wire_with_edge_order(wire, &order)?)
}

/// Polyline with tangent fillet arcs of radius `r[i]` at corner i (0 = sharp).
pub fn filleted_polyline(pts: &[DVec3], r: &[f64], closed: bool) -> FResult<Shape> {
    let n = pts.len();
    // Corner geometry: (tangent-in point, arc mid, tangent-out point).
    let mut corners: Vec<Option<(DVec3, DVec3, DVec3)>> = vec![None; n];
    for i in 0..n {
        if !closed && (i == 0 || i == n - 1) {
            continue;
        }
        let rad = r[i];
        if rad <= 0.0 {
            continue;
        }
        let p = pts[i];
        let a = pts[(i + n - 1) % n];
        let b = pts[(i + 1) % n];
        let (u1, u2) = ((a - p).normalize(), (b - p).normalize());
        let theta = u1.dot(u2).clamp(-1.0, 1.0).acos();
        if theta < 1e-6 || (PI - theta) < 1e-6 {
            continue;
        }
        let dist = rad / (theta * 0.5).tan();
        let bis = (u1 + u2).normalize();
        let c = p + bis * (rad / (theta * 0.5).sin());
        corners[i] = Some((p + u1 * dist, c - bis * rad, p + u2 * dist));
    }
    // A segment must hold the trims of the bends at both its ends (a bend
    // trims both its segments by the same length; live opPolyline: [30, 30]
    // on a 40 mm segment is POLYLINE_INVALID_BEND, [5, 25] fits).
    let trim = |i: usize| corners[i].map_or(0.0, |(t0, _, _)| (t0 - pts[i]).length());
    for i in 0..if closed { n } else { n - 1 } {
        let j = (i + 1) % n;
        if trim(i) + trim(j) > (pts[j] - pts[i]).length() + 1e-12 {
            return err("Cannot create bend at given point.");
        }
    }
    let mut edges = Vec::new();
    let segs = if closed { n } else { n - 1 };
    for i in 0..segs {
        let j = (i + 1) % n;
        let start = corners[i].map(|c| c.2).unwrap_or(pts[i]);
        let end = corners[j].map(|c| c.0).unwrap_or(pts[j]);
        if (end - start).length() > 1e-9 {
            edges.push(k::make_line(start, end)?);
        }
        if let Some((t0, m, t1)) = corners[j]
            && (closed || j != n - 1)
        {
            edges.push(k::make_arc_3pts(t0, m, t1)?);
        }
    }
    Ok(k::make_wire(&edges)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Live L35's three cylinders.
    #[test]
    fn helix_angles_start_where_live_does() {
        let tilted = DVec3::new(0.5, 0.0, 0.75f64.sqrt());
        for (z, x) in [(-DVec3::Z, DVec3::X), (-DVec3::X, -DVec3::Y), (tilted, DVec3::new(0.75f64.sqrt(), 0.0, -0.5))] {
            assert!(helix_x(z).distance(x) < 1e-12, "{z:?}: {:?}", helix_x(z));
        }
    }
}
