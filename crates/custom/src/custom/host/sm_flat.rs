//! `@sheetMetalApplyInFlat` (std sheetMetalBuiltIns.fs, used by Corner
//! break: sheetMetalCornerBreak.fs → SMEdgeBlendImpl): a fillet or chamfer
//! applied in the flat, i.e. to the definition sheet's corner behind each
//! picked part vertex or edge (they share its association attribute). The
//! corner's two straight sides are cut back and joined by a tangent arc
//! (fillet, `radius`) or a line (chamfer: `width`, `width1`/`width2` or `width` at `angle`).
//! Corners of a planar definition face's loops are supported (a wall's free
//! corner, a hole's corner); a corner at a bend's end is live's "Invalid input
//! selections.".

use super::query::{Ent, QueryCx, evaluate_refs};
use super::sheetmetal::{associations, joints, sm_attribute};
use super::{context_arg, convert::*, run_op};
use crate::naming::Name;
use crate::reference::BodyId;
use crate::regen::eval::{FResult, FeatureError, err};
use crate::regen::features::blend_section::curvature_profile;
use glam::DVec3;
use noshape_featurescript::interp::{Interp, NativeFn, R};
use noshape_featurescript::value::Value;
use noshape_kernel as k;
use noshape_kernel::{Shape, ShapeType};

pub const NATIVES: &[(&str, NativeFn)] = &[("sheetMetalApplyInFlat", sheet_metal_apply_in_flat)];

const TOL: f64 = 1e-7;

fn fe(e: impl ToString) -> FeatureError {
    FeatureError::new(e.to_string())
}

/// How a corner is broken. A chamfer's first side is the one the turn to the other is counter-clockwise from about
/// the definition face's normal; Opposite direction swaps them (live c2-cov2-sm-corner-break-relief-joint, a plate on
/// Top: two offsets 4 / 8, opposite, take 8 along the y = 0 side at (700, 0); an offset-angle chamfer's 6 mm runs along
/// the x = 700 side at (700, 60)).
#[derive(Clone, Copy)]
enum Break {
    Fillet(f64),
    /// An asymmetric, conic or curvature continuous fillet: the distances along the first and the second side at a square corner (live's
    /// radius and other radius, flipped onto the first side by Flip: R 4 / 9 at (800, 60) runs 9 along x = 800).
    Section(f64, f64, Section),
    /// A fillet whose tangent points lie this far apart (live's Width control: 8 mm at a square corner, R 5.657).
    FilletWidth(f64, Section),
    /// The distances along the first and the second side.
    Chamfer(f64, f64),
    /// The distance along one side (the second with `true`) and the angle from it.
    ChamferAngle(f64, f64, bool),
}

/// A fillet's cross section, as the Fillet feature's.
#[derive(Clone, Copy, PartialEq)]
enum Section {
    /// Circular, elliptical where the two distances differ.
    Round,
    Rho(f64),
    /// Curvature continuous with the sides, by its magnitude.
    Curvature(f64),
}

/// The curve across a broken corner: a fillet's arc of this radius, a conic of this weight about the corner, a
/// curvature continuous one of this magnitude, a chamfer.
enum Corner {
    Arc(f64),
    Conic(f64),
    Curvature(f64),
    Line,
}

fn fillet_by_radius(i: &mut Interp, def: &Value, section: Section) -> R<Break> {
    let r = def_length_opt(def, "radius").ok_or_else(|| i.error("sheetMetalApplyInFlat: a fillet needs radius"))?;
    let other = if def_bool(def, "isAsymmetric", false) { def_length_opt(def, "otherRadius") } else { None };
    Ok(match other {
        None if section == Section::Round => Break::Fillet(r),
        Some(o) if def_bool(def, "flipAsymmetric", false) => Break::Section(o, r, section),
        o => Break::Section(r, o.unwrap_or(r), section),
    })
}

fn sheet_metal_apply_in_flat(i: &mut Interp, a: Vec<Value>) -> R<Value> {
    let cx = context_arg(i, &a)?;
    let id = id_arg(i, &a, 1)?;
    let def = def_arg(i, &a, 2)?;
    let picks = evaluate_refs(i, &cx, def.get("entities"))?;
    let how = if def_enum(&def, "crossSection").as_deref() == Some("CHAMFER") {
        let length = |i: &mut Interp, key: &str| def_length_opt(&def, key).ok_or_else(|| i.error(format!("sheetMetalApplyInFlat: a chamfer needs {key}")));
        let opposite = def_bool(&def, "oppositeDirection", false);
        match def_enum(&def, "chamferType").as_deref() {
            Some("TWO_OFFSETS") => {
                let (a, b) = (length(i, "width1")?, length(i, "width2")?);
                if opposite { Break::Chamfer(b, a) } else { Break::Chamfer(a, b) }
            }
            Some("OFFSET_ANGLE") => Break::ChamferAngle(length(i, "width")?, def_angle(i, &def, "angle")?, opposite),
            _ => {
                let w = length(i, "width")?;
                Break::Chamfer(w, w)
            }
        }
    } else {
        let section = match def_enum(&def, "crossSection").as_deref() {
            Some("CONIC") => def_number(&def, "rho").map_or(Section::Round, Section::Rho),
            Some("CURVATURE") => def_number(&def, "magnitude").map_or(Section::Round, Section::Curvature),
            _ => Section::Round,
        };
        if def_enum(&def, "blendControlType").as_deref() == Some("WIDTH") {
            Break::FilletWidth(def_length_opt(&def, "width").ok_or_else(|| i.error("sheetMetalApplyInFlat: a fillet needs width"))?, section)
        } else {
            fillet_by_radius(i, &def, section)?
        }
    };
    // The definition corners behind the picks: (definition body, vertex point).
    let corners: Vec<(BodyId, DVec3)> = {
        let st = cx.state.lock();
        let q = QueryCx::new(&st);
        let mut out = Vec::new();
        let mut beside_bend = false;
        for r in &picks {
            let mine = associations(&st, r);
            if mine.is_empty() {
                continue;
            }
            for (b, body) in st.ctx.bodies.iter().enumerate() {
                if sm_attribute(&st, &q.to_ref(&Ent::Body(b)), "MODEL").is_none() {
                    continue;
                }
                // A corner at a bend's end (live q-flat-ops-1119: the plate's corner beside the flange, "Invalid input
                // selections.").
                let bend_ends: Vec<DVec3> = joints(&st, &q, b).0.keys().filter_map(|e| body.shape.sub_shape(ShapeType::Edge, *e).ok()?.edge_info().ok()).flat_map(|i| [i.start, i.end]).collect();
                for v in 0..body.vertices.len() {
                    if associations(&st, &q.to_ref(&Ent::Vertex(b, v))).iter().any(|x| mine.contains(x))
                        && let Ok(p) = body.shape.sub_shape(ShapeType::Vertex, v).and_then(|s| s.vertex_point())
                        && !out.iter().any(|(id, q): &(BodyId, DVec3)| id == &body.id && q.distance(p) < TOL)
                    {
                        beside_bend |= bend_ends.iter().any(|e| e.distance(p) < TOL);
                        out.push((body.id.clone(), p));
                    }
                }
            }
        }
        if beside_bend {
            drop(q);
            drop(st);
            return Err(super::raise_error(i, "INVALID_INPUT", None));
        }
        out
    };
    if corners.is_empty() {
        return Err(i.error("sheetMetalApplyInFlat: no sheet metal corner selected"));
    }
    run_op(i, &cx, &id, "SHEET_METAL_CORNER_BREAK_FAILED", |ev| {
        // Every corner of a sheet broken first, then sewn once (a louver panel's 40 slot corners).
        let mut ids: Vec<&BodyId> = Vec::new();
        for (b, _) in &corners {
            if !ids.contains(&b) {
                ids.push(b);
            }
        }
        for body_id in ids {
            let Some(bi) = ev.ctx.bodies.iter().position(|b| &b.id == body_id) else { continue };
            let body = ev.ctx.bodies[bi].clone();
            let mut built = body.shape.faces();
            for (_, v) in corners.iter().filter(|(b, _)| b == body_id) {
                let mut changed = false;
                for f in built.iter_mut() {
                    if let Some(nf) = break_corner(f, *v, how)? {
                        *f = nf;
                        changed = true;
                    }
                }
                if !changed {
                    return err("Corner break is only supported at a wall's free corner yet");
                }
            }
            let (shape, names) = resewn(&built, &body.faces)?;
            ev.replace_body(bi, shape, names);
        }
        Ok(())
    })?;
    Ok(Value::Undefined)
}

/// Face `f` with its corner at `v` broken, if `v` is a corner of one of its loops (the outer one, or a hole's: live's
/// c2-sm-corner-break rounds its louver slots' corners) between two straight sides.
fn break_corner(f: &Shape, v: DVec3, how: Break) -> FResult<Option<Shape>> {
    let Some(pl) = f.face_plane().map_err(fe)? else { return Ok(None) };
    let size = |w: &Shape| w.bounding_box(false).map_or(0.0, |b| b.diagonal());
    let wires = f.wires();
    let Some(outer) = wires.iter().max_by(|a, b| size(a).total_cmp(&size(b))).cloned() else { return Ok(None) };
    let normal = |s: &Shape| -> FResult<DVec3> {
        let [u0, u1, v0, v1] = s.uv_bounds().map_err(fe)?;
        s.normal_at_uv((u0 + u1) * 0.5, (v0 + v1) * 0.5).map_err(fe)
    };
    let n = normal(f)?;
    let mut loops: Vec<Shape> = Vec::with_capacity(wires.len());
    let mut broken = false;
    for w in &wires {
        match (broken, broken_loop(w, v, n, how)?) {
            (false, Some(nw)) => {
                broken = true;
                loops.push(nw);
            }
            _ => loops.push(w.clone()),
        }
    }
    if !broken {
        return Ok(None);
    }
    let k = wires.iter().position(|w| w.is_same(&outer)).unwrap_or(0);
    let outer = loops.remove(k);
    let mut face = k::make_face(&k::Plane::new(pl.origin, n, pl.unit_x()), &outer, &loops).map_err(fe)?;
    if normal(&face)?.dot(n) < 0.0 {
        face = face.reversed().map_err(fe)?;
    }
    Ok(Some(face))
}

/// Loop `wire` with its corner at `v` broken, if `v` is one of its corners between two straight sides (its other
/// edges kept as they are: a corner broken before stays). `n`: the face's normal.
fn broken_loop(wire: &Shape, v: DVec3, n: DVec3, how: Break) -> FResult<Option<Shape>> {
    let edges = wire.edges();
    let mut lines: Vec<(DVec3, DVec3, bool)> = Vec::with_capacity(edges.len());
    for e in &edges {
        let info = e.edge_info().map_err(fe)?;
        lines.push((info.start, info.end, matches!(info.curve, k::Curve::Line { .. })));
    }
    // The two sides at v: (edge, its far end).
    let at_v: Vec<(usize, DVec3)> = lines
        .iter()
        .enumerate()
        .filter_map(|(j, (a, b, _))| if a.distance(v) < TOL { Some((j, *b)) } else if b.distance(v) < TOL { Some((j, *a)) } else { None })
        .collect();
    let [(e1, prev), (e2, next)] = at_v.as_slice() else { return Ok(None) };
    if !lines[*e1].2 || !lines[*e2].2 {
        return Ok(None);
    }
    let (d1, d2) = ((*prev - v).normalize(), (*next - v).normalize());
    let theta = d1.dot(d2).clamp(-1.0, 1.0).acos();
    if theta < 1e-6 || theta > std::f64::consts::PI - 1e-6 {
        return Ok(None);
    }
    // Side 1 (towards `prev`) comes first when the turn from it to side 2 is counter-clockwise about `n`.
    let one_first = n.dot(d1.cross(d2)) > 0.0;
    let firsts = |a: f64, b: f64| if one_first { (a, b) } else { (b, a) };
    // The distances along sides 1 and 2, and the corner's curve.
    let fillet = |r: f64| {
        let t = r / (theta * 0.5).tan();
        (t, t, Corner::Arc(r))
    };
    let across = |section: Section| -> FResult<Corner> {
        Ok(match section {
            Section::Round => Corner::Conic((theta * 0.5).sin()),
            Section::Rho(rho) if rho <= 0.0 || rho >= 1.0 => return err("Rho must be between 0 and 1"),
            Section::Rho(rho) => Corner::Conic(rho / (1.0 - rho)),
            Section::Curvature(m) => Corner::Curvature(m),
        })
    };
    let (r1, r2, curve) = match how {
        Break::Fillet(r) => fillet(r),
        // At equal distances, whatever the section.
        Break::FilletWidth(w, section) => {
            let (t, _, arc) = fillet(w / (2.0 * (theta * 0.5).cos()));
            (t, t, if section == Section::Round { arc } else { across(section)? })
        }
        // Offsets a1 / a2 from sides 2 / 1, the distances along them at a square corner.
        Break::Section(a, b, section) => {
            let (a1, a2) = firsts(a, b);
            let (s, c) = theta.sin_cos();
            ((a1 + a2 * c) / s, (a2 + a1 * c) / s, across(section)?)
        }
        Break::Chamfer(a, b) => {
            let (x, y) = firsts(a, b);
            (x, y, Corner::Line)
        }
        // The chamfer line leaves the distance's side at the angle: it meets the other side at d sin a / sin(θ + a).
        Break::ChamferAngle(d, angle, second) => {
            if (theta + angle).sin() <= 1e-9 {
                return err("The corner break is larger than the corner's sides");
            }
            let other = d * angle.sin() / (theta + angle).sin();
            let (x, y) = if second { firsts(other, d) } else { firsts(d, other) };
            (x, y, Corner::Line)
        }
    };
    // A side may be taken whole: two breaks of half its length meet on it (c2-sm-side-cuts-tab's Corner break 1: R21 on
    // a 42 mm edge, live OK).
    if r1 > prev.distance(v) + TOL || r2 > next.distance(v) + TOL {
        return err("The corner break is larger than the corner's sides");
    }
    let (p1, p2) = (v + d1 * r1, v + d2 * r2);
    let corner = match curve {
        Corner::Arc(r) => {
            let bis = (d1 + d2).normalize();
            let centre = v + bis * (r / (theta * 0.5).sin());
            k::make_arc_3pts(p1, centre - bis * r, p2).map_err(fe)?
        }
        Corner::Conic(w) => k::make_bspline(&[p1, v, p2], Some(&[1.0, w, 1.0]), &[0.0, 1.0], &[3, 3], 2, false).map_err(fe)?,
        Corner::Curvature(m) => curvature_profile(v, p1, p2, m)?,
        Corner::Line => k::make_line(p1, p2).map_err(fe)?,
    };
    let mut out: Vec<Shape> = Vec::with_capacity(edges.len() + 1);
    for (j, e) in edges.iter().enumerate() {
        if j == *e1 {
            if prev.distance(p1) > TOL {
                out.push(k::make_line(*prev, p1).map_err(fe)?);
            }
        } else if j == *e2 {
            if p2.distance(*next) > TOL {
                out.push(k::make_line(p2, *next).map_err(fe)?);
            }
        } else {
            out.push(e.clone());
        }
    }
    out.push(corner);
    Ok(Some(k::make_wire(&out).map_err(fe)?))
}

/// The faces sewn back into one sheet; each keeps its old face's name.
fn resewn(built: &[Shape], names: &[Name]) -> FResult<(Shape, Vec<Name>)> {
    if built.len() == 1 {
        return Ok((built[0].clone(), names.to_vec()));
    }
    let sewn = k::sew(built, TOL, false).map_err(fe)?.shape;
    let key = |f: &Shape| f.bounding_box(false).map(|b| (b.center(), b.diagonal())).ok();
    let keys: Vec<_> = built.iter().map(key).collect();
    let order = sewn
        .faces()
        .iter()
        .map(|f| {
            let kf = key(f)?;
            let j = keys.iter().position(|k| k.is_some_and(|k| k.0.distance(kf.0) < 1e-9 && (k.1 - kf.1).abs() < 1e-9))?;
            names.get(j).cloned()
        })
        .collect::<Option<Vec<Name>>>()
        .ok_or_else(|| fe("The broken sheet's faces could not be matched"))?;
    Ok((sewn, order))
}
