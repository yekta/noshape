//! Thin creation type shared by Extrude, Revolve and Sweep: wall curves are
//! offset in their plane into thin planar regions, which the feature then
//! sweeps like solid profiles.
//!
//! * Wall thicknesses: `thickness1` on one side and `thickness2` on the
//!   other (`flipWall` swaps them), or `thickness / 2` on both sides with
//!   Mid plane.
//! * Closed loops (sketch regions, planar faces, closed curve chains): every
//!   boundary loop is offset by `kernel::offset_wire_2d`; side 1 is outside
//!   the loop (Onshape's "offset1 points outward"), side 2 inside. Outer
//!   offsets try a sharp (intersection) join first and fall back to arcs.
//! * Open chains (sketch curves, edges): side 1 is to the left of the first
//!   selected edge's direction seen from the plane normal; the two offset
//!   curves are joined by straight end caps. Chains of collinear lines (which
//!   the kernel offset can't place in a plane) are translated instead.
//!
//! Naming: each region edge gets the source of the wall edge it was offset
//! from, tagged with its side (1 / 2) or end cap (3 = start, 4 = end) by
//! [`side_source`], so the wall faces of a thin feature have distinct,
//! stable names (`Side(<tagged source>)`).

use super::helpers_a::*;
use crate::display::PlaneFrame;
use crate::reference::{FeatureId, Reference, Source, TopoName};
use crate::regen::eval::{EvalCtx, FResult, Profile, err, kernel_plane};
use glam::DVec3;
use noshape_kernel as k;
use noshape_kernel::Shape;
use std::sync::Arc;

/// Wall thicknesses (side 1, side 2) from the Thin block.
pub fn thicknesses(ev: &EvalCtx) -> FResult<(f64, f64)> {
    let (mut t1, mut t2) = if ev.bool("midplane") {
        let t = ev.length("thickness")? * 0.5;
        (t, t)
    } else {
        (ev.length("thickness1")?, ev.length("thickness2")?)
    };
    if !ev.bool("midplane") && ev.bool("flipWall") {
        std::mem::swap(&mut t1, &mut t2);
    }
    if !(t1 >= 0.0 && t2 >= 0.0) || t1 + t2 <= 1e-9 {
        return crate::regen::eval::err_at(if ev.bool("midplane") { &["thickness"] } else { &["thickness1", "thickness2"] }, "Error regenerating: a parameter is out of range.");
    }
    Ok((t1, t2))
}

/// A wall source tagged with its side so the two walls (and the end caps)
/// generated from one curve get distinct names.
pub fn side_source(src: &Source, side: u16) -> Source {
    match src {
        Source::Sketch { sketch, entity, segment } => Source::Sketch { sketch: *sketch, entity: *entity, segment: segment.wrapping_add(side.wrapping_mul(0x1000)) },
        Source::Topo(n) => Source::Topo(Arc::new(TopoName::Split { parent: n.clone(), by: FeatureId(0), ordinal: 0xF000 + side })),
        Source::Region { sketch, key } => {
            let mut key = key.clone();
            key.push(0xF000_0000 + side as u32);
            Source::Region { sketch: *sketch, key }
        }
        Source::Index(i) => Source::Index(i.wrapping_add(side as u32 * 1_000_000)),
    }
}

/// Thin regions for the `wallShape` selection of a Thin feature.
pub fn thin_profiles(ev: &EvalCtx, refs: &[Reference]) -> FResult<Vec<Profile>> {
    thin_profiles_sided(ev, refs, WallSide::Left, false)
}

/// Where Thickness 1 of an open wall goes.
pub enum WallSide<'a> {
    /// Left of the first edge seen from the plane normal (the offset-wire
    /// operation's convention).
    Left,
    /// Live "psb (10-24 c/e)": on d × D, d the first edge's direction and D
    /// the feature's positive sweep direction at a point of the wall
    /// (Extrude: the sketch normal; Revolve: the turning direction about the
    /// axis as directed; Sweep: along the path), whatever Opposite says.
    Along(&'a dyn Fn(&PlaneFrame, DVec3) -> DVec3),
    /// [`WallSide::Along`] for closed curves too (Sweep: live q-thin-wall-side-1119, a circle's wall inside or out by
    /// its own direction × the path's at the wall, a sketch curve or a face's edge alike; c2-surf-workshop-cpcurves'
    /// Sweep 5 goes in from Part 2's rim).
    AlongClosedToo(&'a dyn Fn(&PlaneFrame, DVec3) -> DVec3),
}

/// [`thin_profiles`] with the open walls' side given by `side`. Closed loops
/// get Thickness 1 outside, or with `by_loop_direction` (Revolve) inside
/// when the loop runs counter-clockwise seen from the sketch normal (its
/// first sketch edge's direction; live "fs (10-25 j)").
pub fn thin_profiles_sided(ev: &EvalCtx, refs: &[Reference], side: WallSide, by_loop_direction: bool) -> FResult<Vec<Profile>> {
    let (t1, t2) = thicknesses(ev)?;
    let mut out = Vec::new();
    // Closed loops of regions and planar faces.
    let face_refs: Vec<Reference> = refs.iter().filter(|r| matches!(r, Reference::SketchRegion { .. } | Reference::Face(_))).cloned().collect();
    for p in ev.profiles(&face_refs)? {
        let edges = p.shape.edges();
        for w in p.shape.wires() {
            let sources: Vec<SourcedEdge> = w
                .edges()
                .into_iter()
                .map(|e| {
                    let src = edges.iter().position(|x| x.is_same(&e)).and_then(|i| p.edge_sources.get(i).cloned()).unwrap_or(Source::Index(0));
                    SourcedEdge { shape: e, source: src }
                })
                .collect();
            // A swept face's or region's Thickness 1 follows the rule of a closed curve's (live sw405-thin-tips: the front
            // face of a 10 mm block swept along a top edge goes in, its walls meeting; sw405-thin-top: a wall inside the rim).
            let inward = match &side {
                WallSide::AlongClosedToo(d) => loop_wall_goes_inward(&w, &p.frame, *d)?,
                _ => by_loop_direction && runs_ccw(&w, &sources, p.frame.normal),
            };
            let (a, b) = if inward { (t2, t1) } else { (t1, t2) };
            out.push(closed_wall(&p.frame, &w, &sources, a, b, p.key.clone())?);
        }
    }
    // Curves: sketch entities, whole sketches, edges, wire bodies.
    let curve_refs: Vec<Reference> = refs.iter().filter(|r| !matches!(r, Reference::SketchRegion { .. } | Reference::Face(_))).cloned().collect();
    let edges = resolve_curves(ev, &curve_refs)?;
    if !edges.is_empty() {
        let sketch_frame = curve_refs.iter().find_map(|r| match r {
            Reference::SketchEntity { sketch, .. } | Reference::Sketch(sketch) => ev.ctx.sketch(*sketch).map(|s| s.frame),
            _ => None,
        });
        for (i, w) in wires_from(&edges)?.into_iter().enumerate() {
            let chain: Vec<SourcedEdge> = edges.iter().filter(|e| w.edges().iter().any(|x| x.is_same(&e.shape) || same_edge(x, &e.shape))).cloned().collect();
            let chain = if chain.is_empty() { edges.clone() } else { chain };
            let frame = match (sketch_frame, &side) {
                (Some(f), _) => f,
                (None, WallSide::Along(d) | WallSide::AlongClosedToo(d)) => wire_frame(&w).or_else(|e| line_frame(&w, *d).ok_or(e))?,
                (None, WallSide::Left) => wire_frame(&w)?,
            };
            let key = chain.first().map(|e| e.source.clone()).unwrap_or(Source::Index(i as u32));
            if w.is_closed().unwrap_or(false) || closed_chain(&w) {
                let inward = match &side {
                    WallSide::AlongClosedToo(d) => {
                        let first = chain.first().map(|s| s.shape.clone()).unwrap_or_else(|| w.edges()[0].clone());
                        let (m, left) = left_of(&first, frame.normal)?;
                        let i = first.edge_info()?;
                        let t = first.tangent_at((i.first_param + i.last_param) * 0.5)?;
                        let inside = if edge_runs_ccw(&w, &first, frame.normal) { left } else { -left };
                        t.cross(d(&frame, m)).dot(inside) > 0.0
                    }
                    _ => by_loop_direction && runs_ccw(&w, &chain, frame.normal),
                };
                let (a, b) = if inward { (t2, t1) } else { (t1, t2) };
                out.push(closed_wall(&frame, &w, &chain, a, b, key)?);
            } else {
                let first = chain.first().map(|s| s.shape.clone()).unwrap_or_else(|| w.edges()[0].clone());
                let (m, left) = left_of(&first, frame.normal)?;
                let on_left = match &side {
                    WallSide::Left => true,
                    WallSide::Along(d) | WallSide::AlongClosedToo(d) => {
                        let i = first.edge_info()?;
                        let t = first.tangent_at((i.first_param + i.last_param) * 0.5)?;
                        t.cross(d(&frame, m)).dot(left) >= 0.0
                    }
                };
                let (a, b) = if on_left { (t1, t2) } else { (t2, t1) };
                out.push(open_wall(&frame, &w, &chain, a, b, key)?);
            }
        }
    }
    if out.is_empty() {
        return err("Select edges or faces to define the path of the thin wall.");
    }
    Ok(out)
}

/// Whether a face's loop `w` walls in: its direction (counter-clockwise about the face's own normal) × the sweep
/// direction points inside it.
fn loop_wall_goes_inward(w: &Shape, frame: &PlaneFrame, d: &dyn Fn(&PlaneFrame, DVec3) -> DVec3) -> FResult<bool> {
    let e = w.edges().into_iter().next().ok_or_else(|| fe("Failed to thicken swept body, check thickness."))?;
    let (m, left) = left_of(&e, frame.normal)?;
    let i = e.edge_info()?;
    let t = e.tangent_at((i.first_param + i.last_param) * 0.5)?;
    let ccw = edge_runs_ccw(w, &e, frame.normal) == (e.orientation() != k::Orientation::Reversed);
    Ok(t.cross(d(frame, m)).dot(if ccw { left } else { -left }) > 0.0)
}

fn same_edge(a: &Shape, b: &Shape) -> bool {
    match (edge_mid(a), edge_mid(b)) {
        (Some(p), Some(q)) => p.distance(q) < 1e-9 && (a.length().unwrap_or(0.0) - b.length().unwrap_or(0.0)).abs() < 1e-9,
        _ => false,
    }
}

fn closed_chain(w: &Shape) -> bool {
    ends(w).is_none()
}

/// Plane frame of a planar (non-collinear) wire.
/// The wall curves of a Thin selection as wires with their planes: the loops
/// of regions and faces, and the chains of curves.
pub fn wall_wires(ev: &EvalCtx, refs: &[Reference]) -> FResult<Vec<(Shape, PlaneFrame)>> {
    let mut out = Vec::new();
    let face_refs: Vec<Reference> = refs.iter().filter(|r| matches!(r, Reference::SketchRegion { .. } | Reference::Face(_))).cloned().collect();
    for p in ev.profiles(&face_refs)? {
        out.extend(p.shape.wires().into_iter().map(|w| (w, p.frame)));
    }
    let curve_refs: Vec<Reference> = refs.iter().filter(|r| !matches!(r, Reference::SketchRegion { .. } | Reference::Face(_))).cloned().collect();
    let edges = resolve_curves(ev, &curve_refs)?;
    if !edges.is_empty() {
        let sketch_frame = curve_refs.iter().find_map(|r| match r {
            Reference::SketchEntity { sketch, .. } | Reference::Sketch(sketch) => ev.ctx.sketch(*sketch).map(|s| s.frame),
            _ => None,
        });
        for w in wires_from(&edges)? {
            let frame = match sketch_frame {
                Some(f) => f,
                None => wire_frame(&w)?,
            };
            out.push((w, frame));
        }
    }
    Ok(out)
}

/// A straight wall (a part's edge: no plane of its own): the plane through it square to the feature's direction there,
/// as Onshape's sweep of it into a sheet thickened (live depth batch 3's sweep-thin-edge-no-trim, 11-26).
fn line_frame(w: &Shape, along: &dyn Fn(&PlaneFrame, DVec3) -> DVec3) -> Option<PlaneFrame> {
    let (a, b) = ends(w)?;
    let t = (b - a).try_normalize()?;
    if w.vertices().iter().any(|v| v.vertex_point().map_or(true, |p| (p - a).cross(t).length() > 1e-9)) {
        return None;
    }
    let m = (a + b) * 0.5;
    let any = t.any_orthonormal_vector();
    let d = along(&PlaneFrame { origin: m, x: t, y: any.cross(t), normal: any }, m);
    let normal = (d - t * t.dot(d)).try_normalize()?;
    Some(PlaneFrame { origin: m, x: t, y: normal.cross(t), normal })
}

/// Whether a Thin selection has a wall of a part's edges with no plane (a line), or a part's face: Onshape's sweep finds
/// no planes to trim its ends to (sweep.fs THIN_SWEEP_FAILED_TO_FIND_TRIM_PLANES_WARNING; live sw405-thin-flip, -top).
pub fn has_planeless_part_wall(ev: &EvalCtx, refs: &[Reference]) -> FResult<bool> {
    if refs.iter().any(|r| matches!(r, Reference::Face(_))) {
        return Ok(true);
    }
    let curve_refs: Vec<Reference> = refs.iter().filter(|r| !matches!(r, Reference::SketchRegion { .. } | Reference::Face(_) | Reference::SketchEntity { .. } | Reference::Sketch(_))).cloned().collect();
    let edges = resolve_curves(ev, &curve_refs)?;
    if edges.is_empty() {
        return Ok(false);
    }
    // (A straight wire is planeless though OCCT can lend it the plane of a face its edge lies on.)
    Ok(wires_from(&edges)?.iter().any(|w| straight(w) || w.find_plane(1e-6).ok().flatten().is_none()))
}

/// Whether a wire's edges all lie on one line.
fn straight(w: &Shape) -> bool {
    let lines: Option<Vec<(DVec3, DVec3)>> = w.edges().iter().map(|e| match e.edge_curve() {
        Ok(k::Curve::Line { origin, direction }) => direction.try_normalize().map(|d| (origin, d)),
        _ => None,
    }).collect();
    let Some(lines) = lines else { return false };
    let Some(&(o, d)) = lines.first() else { return false };
    lines.iter().all(|&(p, e)| e.cross(d).length() < 1e-9 && (p - o).cross(d).length() < 1e-9)
}

fn wire_frame(w: &Shape) -> FResult<PlaneFrame> {
    let pl = w.find_plane(1e-6)?.ok_or_else(|| fe("Selected entities should lay in parallel planes."))?;
    Ok(PlaneFrame { origin: pl.origin, x: pl.unit_x(), y: pl.unit_normal().cross(pl.unit_x()), normal: pl.unit_normal() })
}

/// End points of an open wire (vertices with a single edge), or None when closed.
fn ends(w: &Shape) -> Option<(DVec3, DVec3)> {
    let ve = w.vertex_edges().ok()?;
    let verts = w.vertices();
    let free: Vec<DVec3> = ve.iter().enumerate().filter(|(_, es)| es.len() == 1).filter_map(|(i, _)| verts.get(i)?.vertex_point().ok()).collect();
    (free.len() == 2).then(|| (free[0], free[1]))
}

fn offset(w: &Shape, d: f64, open: bool) -> FResult<Shape> {
    // A lone circle is offset directly: OCCT's 2D offset (its bisecting
    // locus) can crash on a wire of one circle edge.
    if !open
        && let [e] = w.edges().as_slice()
        && e.is_closed().unwrap_or(false)
        && let Ok(k::Curve::Circle { center, axis, radius, .. }) = e.edge_curve()
    {
        if radius + d <= 1e-12 {
            return err("Failed to create the shape - offset value for the first direction is too large.");
        }
        return Ok(k::make_wire(&[k::make_circle(center, axis, radius + d)?])?);
    }
    let r = k::offset_wire_2d(w, d, k::JoinType::Intersection, open).or_else(|_| k::offset_wire_2d(w, d, k::JoinType::Arc, open)).map_err(kerr("Failed to create the shape - offset value for the first direction is too large."))?;
    let r = r.wires().into_iter().next().unwrap_or(r);
    Ok(r)
}

fn area_of(w: &Shape) -> f64 {
    k::make_face_from_wire(w, true).and_then(|f| f.area()).unwrap_or(0.0)
}

/// Whether `s` is a closed planar wire (a thin loft's profile it walls by
/// offsets, [`wall_loops`]).
pub fn closed_planar_wire(s: &Shape) -> bool {
    s.shape_type() == noshape_kernel::ShapeType::Wire && closed_chain(s) && wire_frame(s).is_ok()
}

/// A closed loop's wall: the loop offset `t_out` outwards and `t_in`
/// inwards in its plane (the loop itself for a 0 side).
pub fn wall_loops(w: &Shape, t_out: f64, t_in: f64) -> FResult<(Shape, Shape)> {
    let a0 = area_of(w);
    let probe = t_out.max(t_in);
    let grow = offset(w, probe, false).map(|o| area_of(&o) > a0).unwrap_or(true);
    let s = if grow { 1.0 } else { -1.0 };
    let outer = if t_out > 0.0 { offset(w, s * t_out, false)? } else { w.clone() };
    let inner = if t_in > 0.0 {
        let i = offset(w, -s * t_in, false).map_err(|_| fe("Failed to create the shape - offset value for the second direction is too large."))?;
        if area_of(&i) <= 1e-18 {
            return err("Failed to create the shape - offset value for the second direction is too large.");
        }
        i
    } else {
        w.clone()
    };
    Ok((outer, inner))
}

/// [`wall_loops`] of a polygon lofted between planar sides (`sides`): each edge offset in its plane so that the wall's
/// face lies `t_out` / `t_in` off its side along the side's normal, as live's thin loft (c2-opt-loft-periodic-trim-thin's
/// Loft 2, 30 to 20 mm squares 40 mm apart, 2 mm out: an outer square of 34.031 mm, not 34). None when an edge isn't a
/// line on one planar side.
pub fn normal_wall_loops(w: &Shape, sides: &Shape, t_out: f64, t_in: f64) -> Option<(Shape, Shape)> {
    let n0 = wire_frame(w).ok()?.normal;
    let mut segs: Vec<(DVec3, DVec3)> = w
        .edges()
        .iter()
        .map(|e| e.edge_info().ok().filter(|i| matches!(i.curve, k::Curve::Line { .. })).map(|i| (i.start, i.end)))
        .collect::<Option<_>>()?;
    // The corners in order, counter-clockwise about the plane's normal.
    let (a, b) = segs.pop()?;
    let mut poly = vec![a, b];
    while !segs.is_empty() {
        let last = *poly.last()?;
        let i = segs.iter().position(|(p, q)| p.distance(last) < 1e-9 || q.distance(last) < 1e-9)?;
        let (p, q) = segs.swap_remove(i);
        poly.push(if p.distance(last) < 1e-9 { q } else { p });
    }
    if poly.len() < 4 || poly[0].distance(*poly.last()?) > 1e-9 {
        return None;
    }
    poly.pop();
    let n = poly.len();
    if (0..n).map(|i| poly[i].cross(poly[(i + 1) % n]).dot(n0)).sum::<f64>() < 0.0 {
        poly.reverse();
    }
    let planes: Vec<k::Plane> = sides.faces().iter().filter_map(|f| f.face_plane().ok().flatten()).collect();
    // Per edge: its direction, outward in the plane, and the in-plane offset of a unit offset of its side.
    let edges: Vec<(DVec3, DVec3, DVec3, f64)> = (0..n)
        .map(|i| {
            let (a, b) = (poly[i], poly[(i + 1) % n]);
            let dir = (b - a).normalize();
            let out = dir.cross(n0);
            let mut on = planes.iter().filter(|q| q.normal.dot(n0).abs() < 1.0 - 1e-9 && [a, b].iter().all(|p| (*p - q.origin).dot(q.normal).abs() < 1e-8));
            let q = on.next()?;
            if on.any(|o| o.normal.cross(q.normal).length() > 1e-9) {
                return None;
            }
            let nf = q.normal * q.normal.dot(out).signum();
            let m = (nf - n0 * nf.dot(n0)).length();
            (m > 1e-9).then_some((a, dir, out, 1.0 / m))
        })
        .collect::<Option<_>>()?;
    let ring = |t: f64| -> Option<Shape> {
        if t == 0.0 {
            return Some(w.clone());
        }
        let line = |i: usize| (edges[i].0 + edges[i].2 * (t * edges[i].3), edges[i].1);
        let corners: Vec<DVec3> = (0..n)
            .map(|i| {
                let ((ap, dp), (ac, dc)) = (line((i + n - 1) % n), line(i));
                let den = dc.cross(dp).dot(n0);
                (den.abs() > 1e-12).then(|| ac - dc * ((ac - ap).cross(dp).dot(n0) / den))
            })
            .collect::<Option<_>>()?;
        let lines: Vec<Shape> = (0..n).map(|i| k::make_line(corners[i], corners[(i + 1) % n])).collect::<Result<_, _>>().ok()?;
        k::make_wire(&lines).ok()
    };
    Some((ring(t_out)?, ring(-t_in)?))
}

/// Thin wall around a closed loop.
fn closed_wall(frame: &PlaneFrame, w: &Shape, sources: &[SourcedEdge], t_out: f64, t_in: f64, key: Source) -> FResult<Profile> {
    let (mut outer, mut inner) = wall_loops(w, t_out, t_in)?;
    let mut face = k::make_face(&kernel_plane(frame), &outer, std::slice::from_ref(&inner)).map_err(kerr("Failed to create sheet body from source and offset wire."))?;
    // A cap the offset left invalid (its offset curves: hat8's "Riser legs", whose chamfers then took seconds) is
    // made again on B-splines within 1e-9 of them; a valid one stays as it is (other parts' faces lying on it).
    if !face.is_valid() {
        let (o, i) = (k::offset_curves_as_bsplines(&outer)?, k::offset_curves_as_bsplines(&inner)?);
        if let Ok(f) = k::make_face(&kernel_plane(frame), &o, std::slice::from_ref(&i))
            && f.is_valid()
        {
            (outer, inner, face) = (o, i, f);
        }
    }
    let edge_sources = tag_sources(&face, &outer, &inner, sources, None);
    Ok(Profile { shape: face, frame: *frame, edge_sources, key, from_face: false, was: Default::default() })
}

/// Whether a closed loop runs counter-clockwise around `n` in the direction
/// of its first sketch edge (the lowest source: the first one drawn).
/// Whether edge `e` of the closed wire `w` runs counter-clockwise about `n` along its own curve: the wire's signed area
/// from points along each edge in wire order (a lone circle too), against `e`'s sense in the wire.
fn edge_runs_ccw(w: &Shape, e: &Shape, n: DVec3) -> bool {
    let mut pts = Vec::new();
    for x in w.edges() {
        let Ok(i) = x.edge_info() else { continue };
        let back = x.orientation() == k::Orientation::Reversed;
        for j in 0..16 {
            let f = if back { 1.0 - j as f64 / 16.0 } else { j as f64 / 16.0 };
            if let Ok(p) = x.point_at(i.first_param + (i.last_param - i.first_param) * f) {
                pts.push(p);
            }
        }
    }
    let area: f64 = (0..pts.len()).map(|i| pts[i].cross(pts[(i + 1) % pts.len()]).dot(n)).sum();
    let along = w.edges().into_iter().find(|x| x.is_same(e)).is_none_or(|x| x.orientation() != k::Orientation::Reversed);
    (area > 0.0) == along
}

fn runs_ccw(w: &Shape, sources: &[SourcedEdge], n: DVec3) -> bool {
    // The wire's own sense: its signed area about `n`, edge by edge in wire order.
    let mut pts = Vec::new();
    for e in w.edges() {
        if let Ok(i) = e.edge_info() {
            pts.push(i.start);
            if let Ok(m) = e.point_at((i.first_param + i.last_param) * 0.5) {
                pts.push(m);
            }
        }
    }
    let area: f64 = (0..pts.len()).map(|i| pts[i].cross(pts[(i + 1) % pts.len()]).dot(n)).sum();
    let Some(first) = sources.iter().min_by(|a, b| a.source.cmp(&b.source)) else { return area > 0.0 };
    // The first edge as drawn (its curve runs start → end) against its sense
    // in the wire (a reversed edge is traversed against its curve).
    let Some(in_wire) = w.edges().into_iter().find(|e| e.is_same(&first.shape)) else { return area > 0.0 };
    let along = in_wire.orientation() != k::Orientation::Reversed;
    (area > 0.0) == along
}

/// Unit vector to the left of the first selected edge (around `n`), at its midpoint.
fn left_of(e: &Shape, n: DVec3) -> FResult<(DVec3, DVec3)> {
    let i = e.edge_info()?;
    let t_mid = (i.first_param + i.last_param) * 0.5;
    let m = e.point_at(t_mid)?;
    let t = e.tangent_at(t_mid)?;
    let left = n.cross(t).normalize_or_zero();
    if left.length_squared() < 0.5 {
        return err("Selected entities should lay in parallel planes.");
    }
    Ok((m, left))
}

/// Offset an open wire by `d` towards `left` (side test at `m`). Collinear
/// line chains are translated.
fn offset_side(w: &Shape, d: f64, m: DVec3, left: DVec3) -> FResult<Shape> {
    if d <= 0.0 {
        return Ok(w.clone());
    }
    let side_of = |o: &Shape| -> Option<f64> {
        let v = k::make_vertex(m).ok()?;
        let dd = k::distance(&v, o).ok()?;
        Some((dd.point_b - m).dot(left))
    };
    if let Ok(o) = offset(w, d, true)
        && let Some(sd) = side_of(&o)
    {
        if sd > 0.0 {
            return Ok(o);
        }
        if let Ok(o2) = offset(w, -d, true)
            && side_of(&o2).is_some_and(|x| x > 0.0)
        {
            return Ok(o2);
        }
    }
    // Straight chains have no plane for the kernel offset: translate.
    let straight = w.edges().iter().all(|e| matches!(e.edge_curve(), Ok(k::Curve::Line { .. })));
    if straight {
        return Ok(w.translated(left * d)?);
    }
    err("Failed to create the shape - offset value for the first direction is too large.")
}

/// A thin loft's wall loop around an open planar chain: its offsets `t1` to
/// the right of its first edge (live 1677: Flip wall off grows to the right
/// of the drawing direction) about its plane's normal (flipped to agree with
/// `reference`: the first profile's sketch normal) and `t2` to the left,
/// joined by end caps; with the loop's corner at the chain's start on the `t1` side, so the
/// loops of several profiles loft corner to corner. None for a chain with no
/// plane (a straight line).
pub fn open_wall_loop(w: &Shape, reference: Option<DVec3>, t1: f64, t2: f64) -> FResult<Option<(Shape, DVec3, DVec3)>> {
    if closed_chain(w) {
        return Ok(None);
    }
    let Ok(frame) = wire_frame(w) else { return Ok(None) };
    let normal = match reference {
        Some(r) if r.dot(frame.normal) < 0.0 => -frame.normal,
        _ => frame.normal,
    };
    let first = w.edges()[0].clone();
    let (m, left) = left_of(&first, normal)?;
    let o1 = offset_side(w, t1, m, -left)?;
    let o2 = offset_side(w, t2, m, left).map_err(|_| fe("Failed to create the shape - offset value for the second direction is too large."))?;
    let (ws, we) = ends(w).ok_or_else(|| fe("Failed to thicken lofted body, check thickness."))?;
    let pair = |o: &Shape| -> FResult<(DVec3, DVec3)> {
        let (a, b) = ends(o).ok_or_else(|| fe("Failed to thicken lofted body, check thickness."))?;
        Ok(if a.distance(ws) + b.distance(we) <= a.distance(we) + b.distance(ws) { (a, b) } else { (b, a) })
    };
    let (o1s, o1e) = pair(&o1)?;
    let (o2s, o2e) = pair(&o2)?;
    let mut edges: Vec<Shape> = o1.edges();
    edges.extend(o2.edges());
    edges.push(k::make_line(o1s, o2s)?);
    edges.push(k::make_line(o1e, o2e)?);
    let wires = k::edges_to_wires(&Shape::compound(&edges), 1e-6)?;
    match wires.as_slice() {
        [one] => Ok(Some((one.clone(), o1s, normal))),
        _ => err("Failed to thicken lofted body, check thickness."),
    }
}

/// Thin wall along an open chain: two offsets joined by end caps.
fn open_wall(frame: &PlaneFrame, w: &Shape, sources: &[SourcedEdge], t1: f64, t2: f64, key: Source) -> FResult<Profile> {
    let first = sources.first().map(|s| s.shape.clone()).unwrap_or_else(|| w.edges()[0].clone());
    let (m, left) = left_of(&first, frame.normal)?;
    let o1 = offset_side(w, t1, m, left)?;
    let o2 = offset_side(w, t2, m, -left).map_err(|_| fe("Failed to create the shape - offset value for the second direction is too large."))?;
    let (ws, we) = ends(w).ok_or_else(|| fe("Failed to perform an offset wire operation."))?;
    let pair = |o: &Shape| -> FResult<(DVec3, DVec3)> {
        let (a, b) = ends(o).ok_or_else(|| fe("Failed to perform an offset wire operation."))?;
        Ok(if a.distance(ws) + b.distance(we) <= a.distance(we) + b.distance(ws) { (a, b) } else { (b, a) })
    };
    let (o1s, o1e) = pair(&o1)?;
    let (o2s, o2e) = pair(&o2)?;
    let mut edges: Vec<Shape> = o1.edges();
    edges.extend(o2.edges());
    let cap_s = k::make_line(o1s, o2s)?;
    let cap_e = k::make_line(o1e, o2e)?;
    edges.push(cap_s.clone());
    edges.push(cap_e.clone());
    let wires = k::edges_to_wires(&Shape::compound(&edges), 1e-6)?;
    let outline = match wires.as_slice() {
        [one] => one.clone(),
        _ => return err("Failed to create sheet body from source and offset wire."),
    };
    let face = k::make_face(&kernel_plane(frame), &outline, &[]).map_err(kerr("Failed to create sheet body from source and offset wire."))?;
    let edge_sources = tag_sources(&face, &o1, &o2, sources, Some((ws, we)));
    Ok(Profile { shape: face, frame: *frame, edge_sources, key, from_face: false, was: Default::default() })
}

/// Source of every edge of a thin region (see the module docs).
fn tag_sources(face: &Shape, side1: &Shape, side2: &Shape, sources: &[SourcedEdge], open_ends: Option<(DVec3, DVec3)>) -> Vec<Source> {
    let tol = 1e-7;
    let dist = |p: DVec3, s: &Shape| -> f64 { k::make_vertex(p).ok().and_then(|v| k::distance(&v, s).ok()).map(|d| d.distance).unwrap_or(f64::INFINITY) };
    let nearest = |p: DVec3| -> Source {
        sources
            .iter()
            .map(|s| (dist(p, &s.shape), &s.source))
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|x| x.1.clone())
            .unwrap_or(Source::Index(0))
    };
    face.edges()
        .iter()
        .enumerate()
        .map(|(i, e)| {
            let Some(m) = edge_mid(e) else { return Source::Index(i as u32) };
            let (d1, d2) = (dist(m, side1), dist(m, side2));
            if d1 < tol && d1 <= d2 {
                side_source(&nearest(m), 1)
            } else if d2 < tol {
                side_source(&nearest(m), 2)
            } else {
                // End cap of an open wall: keyed by the chain end it closes.
                let cap = match open_ends {
                    Some((s, e2)) if m.distance(s) <= m.distance(e2) => 3,
                    Some(_) => 4,
                    None => 5,
                };
                side_source(&nearest(m), cap)
            }
        })
        .collect()
}
