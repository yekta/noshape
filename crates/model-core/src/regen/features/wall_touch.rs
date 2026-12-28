//! Rounds along a plate's straight side that runs into a boss's wall tangent to it. The wall and the top meet in a concave
//! foot arc that leaves the touching point along the picked edge. Live's round stops at the wall carried on into the
//! plate, and goes no further than the touching point unless the edge across it is rounded too (hm1226-boss-edges).

use crate::regen::eval::{FResult, NamedShape};
use glam::DVec3;
use noshape_kernel as k;
use noshape_kernel::{Shape, ShapeType};

/// A boss's wall touched by a picked edge at `at`; `inward`: from the edge into the plate; `out`: the way on past the last
/// picked edge there. `axis` leaves the plate.
pub struct TouchedWall {
    axis: DVec3,
    centre: DVec3,
    radius: f64,
    at: DVec3,
    inward: DVec3,
    out: Option<DVec3>,
}

/// Within some 0.03 degrees.
const ALONG: f64 = 1.0 - 1e-7;

/// The walls the straight ones of `edges` touch at their ends.
pub fn touched_walls(shape: &Shape, edges: &[usize]) -> Vec<TouchedWall> {
    walls(shape, edges).unwrap_or_default()
}

fn walls(shape: &Shape, picked: &[usize]) -> FResult<Vec<TouchedWall>> {
    let (edges, faces, edge_faces, vertex_edges) = (shape.edges(), shape.faces(), shape.edge_faces()?, shape.vertex_edges()?);
    let mut out = Vec::new();
    for &e in picked {
        let Some(edge) = edges.get(e) else { continue };
        let info = edge.edge_info()?;
        let [a, b] = edge_faces[e][..] else { continue };
        if !matches!(info.curve, k::Curve::Line { .. }) {
            continue;
        }
        for v in edge.vertices() {
            let Some(vi) = shape.index_of(&v, ShapeType::Vertex) else { continue };
            let at = v.vertex_point()?;
            let along = (edge.point_at(0.5 * (info.first_param + info.last_param))? - at).normalize_or_zero();
            for &foot in &vertex_edges[vi] {
                let foot = foot as usize;
                let [fa, fb] = edge_faces[foot][..] else { continue };
                if picked.contains(&foot) {
                    continue;
                }
                let Some((top, side, wall)) = [(a, b, fa, fb), (a, b, fb, fa), (b, a, fa, fb), (b, a, fb, fa)].into_iter().find(|x| x.0 == x.2 && x.1 != x.3).map(|x| (x.0, x.1, x.3)) else { continue };
                let k::Surface::Cylinder { origin, axis, radius, .. } = faces[wall as usize].face_surface()? else { continue };
                let axis = axis.normalize();
                let centre = origin + axis * (at - origin).dot(axis);
                let (n, m) = (faces[top as usize].normal_at_point(at)?.normalize_or_zero(), faces[side as usize].normal_at_point(at)?.normalize_or_zero());
                // (The boss's own wall, not a bore's, and tangent to the side.)
                let away = (at - centre).normalize_or_zero();
                if !faces[top as usize].is_planar() || !faces[side as usize].is_planar() || n.dot(axis).abs() < ALONG || m.dot(away) < ALONG || faces[wall as usize].normal_at_point(at)?.dot(away) < 0.0 {
                    continue;
                }
                // (A wall standing on the top: one only below it is the plate's own round end.)
                let b = faces[wall as usize].bounding_box(true)?;
                if (b.center() - at).dot(n) + (0.5 * (b.max - b.min)).dot(n.abs()) < 1e-3 * radius {
                    continue;
                }
                let runs_on = vertex_edges[vi].iter().any(|&o| o as usize != e && picked.contains(&(o as usize)));
                out.push(TouchedWall { axis: axis * n.dot(axis).signum(), centre, radius, at, inward: -(n + m), out: (!runs_on).then_some(-along) });
                break;
            }
        }
    }
    Ok(out)
}

/// `tool` (a convex round's) without what lies past the last picked edge's end at a wall, and without what lies in the walls,
/// carried on into the plate as deep as the round goes (`reach`): the far side's edges run on under a boss.
pub fn outside_walls(tool: &NamedShape, walls: &[TouchedWall], reach: f64, scale: f64) -> FResult<Vec<NamedShape>> {
    let tol = scale * 1e-7;
    let mut pieces = vec![tool.shape.clone()];
    for w in walls {
        let Some(out) = w.out else { continue };
        let plane = k::Plane { origin: w.at, x_dir: out.any_orthonormal_vector(), normal: out };
        let mut kept = Vec::new();
        for piece in &pieces {
            let cells = k::split_by_plane(piece, &plane)?.shape.solids();
            // (The tool overshoots the plate's faces, so the touching point is inside it.)
            let past = w.at + (out + w.inward) * scale * 1e-5;
            let n = cells.len();
            let mut left = Vec::new();
            for c in cells {
                if n < 2 || c.classify_point(past, 0.1 * tol)? != k::PointClass::Inside {
                    left.push(c);
                }
            }
            kept.extend(if left.len() == n { vec![piece.clone()] } else { left });
        }
        pieces = kept;
    }
    let mut done: Vec<&TouchedWall> = Vec::new();
    for w in walls {
        let same = |o: &&TouchedWall| (o.radius - w.radius).abs() < tol && (o.centre - w.centre).reject_from(w.axis).length() < tol && o.axis.dot(w.axis).abs() > ALONG;
        if done.iter().any(|o| same(o) && o.axis.dot(w.axis) > 0.0 && (o.at - w.at).dot(w.axis).abs() < tol) {
            continue;
        }
        done.push(w);
        // (The seam away from every touching point: OCCT cuts a side tangent to a cylinder wrongly on its seam.)
        let ats: Vec<DVec3> = walls.iter().filter(|o| same(o)).map(|o| (o.at - w.centre).reject_from(w.axis).normalize_or_zero()).collect();
        let x = w.axis.any_orthonormal_vector();
        let seam = (0..12).map(|i| glam::DQuat::from_axis_angle(w.axis, i as f64 * std::f64::consts::PI / 6.0) * x).min_by(|p, q| {
            let near = |d: &DVec3| ats.iter().map(|a| a.dot(*d)).fold(f64::MIN, f64::max);
            near(p).total_cmp(&near(q))
        });
        let frame = k::Plane { origin: w.centre - w.axis * 1.05 * reach, x_dir: seam.unwrap_or(x), normal: w.axis };
        let boss = k::make_cylinder(&frame, w.radius, 2.0 * scale, std::f64::consts::TAU)?;
        let mut kept = Vec::new();
        for piece in &pieces {
            kept.extend(k::boolean(k::BooleanOp::Cut, std::slice::from_ref(piece), std::slice::from_ref(&boss), &k::BooleanOptions::default())?.shape.solids());
        }
        pieces = kept;
    }
    let faces = tool.shape.faces();
    let name = |f: &Shape| {
        let q = super::helpers_a::point_on_face_estimate(f);
        let i = q.and_then(|q| faces.iter().position(|g| g.contains_point(q, scale * 1e-6).unwrap_or(false))).unwrap_or(0);
        tool.names.faces[i].clone()
    };
    Ok(pieces.into_iter().map(|p| { let names = p.faces().iter().map(name).collect(); NamedShape::new(p, names) }).collect())
}
