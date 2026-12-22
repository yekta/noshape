//! The third edge of a corner whose two other edges are rounded already. The two rounds (radius `r1`) meet in a mitre there,
//! on which a ball of the third's radius `r` has no place (`r` = `r1`: it is centred on both axes) or doesn't fit. Live gives
//! what rounding the third edge first gives: its round, and the two others carried on round it, a torus (a sphere for
//! `r` = `r1`). Built as the corner's prism less one revolved body, exact for planar walls and an edge square to the third.

use crate::naming::Name;
use crate::reference::{Role, TopoName};
use crate::regen::eval::{EvalCtx, FResult, NamedShape};
use glam::DVec3;
use noshape_kernel as k;
use noshape_kernel::{Shape, ShapeType};
use std::collections::BTreeMap;
use std::sync::Arc;

struct Tool {
    solid: NamedShape,
    concave: bool,
    /// The mitres it takes.
    mitres: Vec<usize>,
}

/// What an end of the edge runs into: nothing to carry on (a plane square to it), or a mitre of two rounds of this radius.
struct End {
    r: f64,
    mitre: Option<usize>,
}

/// An edge's two walls: their outward normals, their directions away from it, and how far along them its round starts.
struct Walls {
    faces: [usize; 2],
    n: [DVec3; 2],
    u: [DVec3; 2],
    concave: bool,
    setback: f64,
}

struct Part {
    shape: Shape,
    faces: Vec<Shape>,
    edges: Vec<Shape>,
    edge_faces: Vec<Vec<u32>>,
    names: Vec<Name>,
    tol: f64,
}

impl Part {
    fn ends(&self, e: usize) -> Option<[DVec3; 2]> {
        let i = self.edges[e].edge_info().ok()?;
        Some([i.start, i.end])
    }

    /// The edge of faces `a` and `b` that ends at `v`, and its other end.
    fn edge_at(&self, v: DVec3, a: usize, b: usize) -> Option<(usize, DVec3)> {
        (0..self.edges.len()).filter(|&e| self.edge_faces[e].len() == 2 && [a, b].iter().all(|&f| self.edge_faces[e].contains(&(f as u32)))).find_map(|e| {
            let [p, q] = self.ends(e)?;
            if p.distance(v) < self.tol { Some((e, q)) } else { (q.distance(v) < self.tol).then_some((e, p)) }
        })
    }

    fn on_face(&self, f: usize, p: DVec3) -> bool {
        k::make_vertex(p).and_then(|v| k::distance(&self.faces[f], &v)).is_ok_and(|d| d.distance < self.tol)
    }

    /// What the edge of `walls` runs into at `v`, going `out`.
    fn end(&self, v: DVec3, out: DVec3, &Walls { faces: walls, n, u, concave, setback }: &Walls) -> Option<End> {
        let mut others: Vec<usize> = Vec::new();
        for e in 0..self.edges.len() {
            if self.ends(e).is_some_and(|p| p.iter().any(|p| p.distance(v) < self.tol)) {
                others.extend(self.edge_faces[e].iter().map(|&f| f as usize).filter(|f| !walls.contains(f)));
            }
        }
        others.sort_unstable();
        others.dedup();
        if let [f] = others[..] {
            let k::Surface::Plane(_) = self.faces[f].face_surface().ok()? else { return None };
            let square = self.faces[f].normal_at_point(v).ok()?.normalize().dot(out).abs() > 1.0 - 1e-12;
            return square.then_some(End { r: 0.0, mitre: None });
        }
        let [f, g] = others[..] else { return None };
        let mut radii = [0.0; 2];
        for i in 0..2 {
            // (The round along wall `i`: tangent to it at `v`, on the edge's own side.)
            let along = |f: usize| {
                let Ok(k::Surface::Cylinder { origin, axis, radius, .. }) = self.faces[f].face_surface() else { return None };
                let centre = v + n[i] * if concave { radius } else { -radius };
                let axis = axis.normalize();
                (axis.dot(u[i]).abs() > 1.0 - 1e-12 && (centre - origin).reject_from_normalized(axis).length() < self.tol).then_some(radius)
            };
            let round = [f, g].into_iter().find(|&f| along(f).is_some() && self.edge_at(v, f, walls[i]).is_some())?;
            radii[i] = along(round)?;
            // It goes on past where the edge's own round ends.
            let (_, far) = self.edge_at(v, round, walls[i])?;
            if (far - v).dot(u[i]) < setback - self.tol {
                return None;
            }
        }
        let (mitre, far) = self.edge_at(v, f, g)?;
        ((radii[0] - radii[1]).abs() < self.tol && ((far - v).dot(out) - radii[0]).abs() < self.tol).then_some(End { r: radii[0], mitre: Some(mitre) })
    }

    fn tool(&self, feature: crate::reference::FeatureId, e: usize, r: f64) -> FResult<Option<Tool>> {
        let (Some([p, q]), &[a, b]) = (self.ends(e), &self.edge_faces[e][..]) else { return Ok(None) };
        let (walls, len, along) = ([a as usize, b as usize], p.distance(q), (q - p).normalize());
        let middle = p.lerp(q, 0.5);
        let (mut n, mut u) = ([DVec3::ZERO; 2], [DVec3::ZERO; 2]);
        for i in 0..2 {
            n[i] = self.faces[walls[i]].normal_at_point(middle)?.normalize();
            let side = along.cross(n[i]).normalize();
            let step = 1e-2 * len.min(r);
            let Some(into) = [side, -side].into_iter().find(|s| self.on_face(walls[i], middle + *s * step)) else { return Ok(None) };
            u[i] = into;
        }
        let concave = u[0].dot(n[1]) > 0.0;
        let half = 0.5 * u[0].angle_between(u[1]);
        if !(0.05..1.52).contains(&half) {
            return Ok(None);
        }
        let setback = r / half.tan();
        if (0..2).any(|i| [0.01, 0.5, 0.99].iter().any(|&t| !self.on_face(walls[i], p.lerp(q, t) + u[i] * setback))) {
            return Ok(None);
        }
        let around = Walls { faces: walls, n, u, concave, setback };
        let (Some(low), Some(high)) = (self.end(p, -along, &around), self.end(q, along, &around)) else { return Ok(None) };
        // (Outside, `r1` = `r` is the rolling balls' own.)
        let least = |r1: f64| if concave { r1 - self.tol } else { r1 + self.tol };
        if [&low, &high].iter().any(|x| x.mitre.is_some() && r < least(x.r)) || low.mitre.is_none() && high.mitre.is_none() {
            return Ok(None);
        }
        let (from, to) = (-low.r, len + high.r);
        let away = (u[0] + u[1]).normalize();
        let centre = p + away * (r / half.sin());
        let corners = [p, p + u[0] * setback, centre, p + u[1] * setback].map(|c| c + along * from);
        let sides: Vec<Shape> = (0..4).map(|i| k::make_line(corners[i], corners[(i + 1) % 4])).collect::<k::Result<_>>()?;
        let prism = k::extrude(&k::make_face_from_wire(&k::make_wire(&sides)?, true)?, along * (to - from))?.shape;
        // The body the walls keep: the round's cylinder, its ends turned in by the two other rounds.
        let at = |rho: f64, h: f64| centre + away * rho + along * h;
        let s = std::f64::consts::FRAC_1_SQRT_2;
        let mut outline: Vec<Shape> = Vec::new();
        let mut line = |a: (f64, f64), b: (f64, f64)| -> FResult<()> {
            if (a.0 - b.0).hypot(a.1 - b.1) > self.tol {
                outline.push(k::make_line(at(a.0, a.1), at(b.0, b.1))?);
            }
            Ok(())
        };
        let inner = |r1: f64| if r - r1 < self.tol { 0.0 } else { r - r1 };
        line((0.0, from), (inner(low.r), from))?;
        line((r, 0.0), (r, len))?;
        line((inner(high.r), to), (0.0, to))?;
        line((0.0, to), (0.0, from))?;
        for (x, h, way) in [(&low, 0.0, -1.0), (&high, len, 1.0)] {
            if x.mitre.is_some() {
                outline.push(k::make_arc_3pts(at(r, h), at(r - x.r * (1.0 - s), h + way * x.r * s), at(inner(x.r), h + way * x.r))?);
            }
        }
        let kept = k::revolve(&k::make_face_from_wire(&k::make_wire(&outline)?, true)?, centre, along, std::f64::consts::TAU)?.shape;
        let solid = k::cut(&prism, &kept)?.shape;
        if solid.count(ShapeType::Solid) != 1 {
            return Ok(None);
        }
        let name = |role: Role| Arc::new(TopoName::face(feature, role));
        let edge = &self.names[e];
        let names = solid
            .faces()
            .iter()
            .map(|f| {
                let end = |b: k::BoundingBox| if (b.center() - middle).dot(along) < 0.0 { &low } else { &high };
                match f.face_surface()? {
                    k::Surface::Plane(_) => Ok(name(Role::Generated(edge.clone()))),
                    k::Surface::Cylinder { .. } => Ok(name(Role::Blend(edge.clone()))),
                    _ => Ok(name(Role::Blend(end(f.bounding_box(false)?).mitre.map_or(edge, |m| &self.names[m]).clone()))),
                }
            })
            .collect::<FResult<Vec<Name>>>()?;
        Ok(Some(Tool { solid: NamedShape::new(solid, names), concave, mitres: [low.mitre, high.mitre].into_iter().flatten().collect() }))
    }
}

/// Rounds `edges` when each is such a third edge or a mitre at its end. False (nothing done) for any other.
pub fn third_corner_blend(ev: &mut EvalCtx, bi: usize, edges: &[usize], r: f64) -> FResult<bool> {
    let body = ev.ctx.bodies[bi].clone();
    let shape = body.shape.clone();
    let scale = shape.bounding_box(false)?.diagonal();
    let part = Part { faces: shape.faces(), edges: shape.edges(), edge_faces: shape.edge_faces()?, names: body.edges.clone(), tol: scale * 1e-7, shape };
    let straight = |e: usize| part.edge_faces[e].len() == 2 && part.edge_faces[e].iter().all(|&f| part.faces[f as usize].is_planar());
    let mut tools = Vec::new();
    for &e in edges.iter().filter(|&&e| straight(e)) {
        let Some(tool) = part.tool(ev.feature, e, r)? else { return Ok(false) };
        tools.push(tool);
    }
    if tools.is_empty() || !edges.iter().all(|&e| straight(e) || tools.iter().any(|t| t.mitres.contains(&e))) {
        return Ok(false);
    }
    let mut now = NamedShape { shape: part.shape.clone(), names: body.shape_names() };
    for (op, concave) in [(k::BooleanOp::Fuse, true), (k::BooleanOp::Cut, false)] {
        let solids: Vec<NamedShape> = tools.iter().filter(|t| t.concave == concave).map(|t| t.solid.clone()).collect();
        if solids.is_empty() {
            continue;
        }
        let (after, names) = super::sheetmetal_util::bool_named(ev, op, &now, &solids)?;
        if after.count(ShapeType::Solid) != part.shape.count(ShapeType::Solid) || !after.is_valid() || !super::blend_section::within_tools(&now.shape, &after, op, &solids) {
            return Ok(false);
        }
        now = NamedShape::new(after, names);
    }
    let un = k::unify_same_domain(&now.shape)?;
    let names = ev.name_result(&[&now.names], &un.history, &un.shape, &BTreeMap::new(), None);
    ev.replace_body(bi, un.shape, names);
    Ok(true)
}
