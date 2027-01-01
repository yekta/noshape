//! A curved extruded side's edges as live lists them (live2 hm1227-asm-mc-spline-sides, thirteen parts): which comes first
//! and which way each runs. A mate connector on the side takes the first one's middle, away from the others.

use crate::reference::{Look, Reference, Role, Source, TopoName};
use crate::regen::context::{Body, Context};
use crate::regen::eval::EvalCtx;
use glam::DVec3;
use noshape_kernel::{Orientation, Shape, ShapeType, Surface};

#[derive(Clone, Copy, PartialEq)]
enum Cap {
    Start,
    End,
}

/// What an edge of the side borders on.
enum Beside<'a> {
    Cap(Cap),
    /// Another side of the extrude.
    Side,
    /// A fillet or chamfer, of this edge.
    Blend(&'a TopoName, crate::reference::FeatureId),
    Other,
}

struct SideEdge<'a> {
    index: usize,
    beside: Beside<'a>,
    /// Along the side's loop, counterclockwise from outside.
    from: DVec3,
    to: DVec3,
    middle: DVec3,
    /// Its curve's own way at the middle.
    along: DVec3,
    outer: bool,
}

/// The cap a face is, or a fillet or chamfer on that cap's edge comes from.
fn cap_of(face: &TopoName) -> Option<Cap> {
    let mut cap = None;
    face.look(|n| match n {
        TopoName::Face { role: Role::CapStart(_), .. } => {
            cap = Some(Cap::Start);
            Look::Found
        }
        TopoName::Face { role: Role::CapEnd(_), .. } => {
            cap = Some(Cap::End);
            Look::Found
        }
        TopoName::Face { role: Role::Blend(edge), .. } if matches!(edge.root(), TopoName::Edge { .. }) => Look::Inside,
        TopoName::Split { .. } | TopoName::Edge { .. } => Look::Inside,
        _ => Look::Past,
    });
    cap
}

fn side_edges(body: &Body, face: usize) -> Option<Vec<SideEdge<'_>>> {
    let TopoName::Face { role: Role::Side(Source::Sketch { .. }), .. } = body.faces.get(face)?.root() else { return None };
    let shape = body.shape.sub_shape(ShapeType::Face, face).ok()?;
    let extent = |w: &Shape| w.bounding_box(false).map_or(0.0, |b| b.diagonal());
    let outer = shape.wires().into_iter().max_by(|a, b| extent(a).total_cmp(&extent(b)))?.edges();
    let faces = body.shape.edge_faces().ok()?;
    let edge = |index: usize| -> Option<SideEdge<'_>> {
        let e = body.shape.sub_shape(ShapeType::Edge, index).ok()?;
        let info = e.edge_info().ok()?;
        let [middle, along, ..] = e.derivatives_at((info.first_param + info.last_param) * 0.5).ok()?;
        let other = faces[index].iter().find(|&&f| f as usize != face).and_then(|&f| body.faces.get(f as usize));
        let beside = match other.map(|n| n.root()) {
            Some(TopoName::Face { role: Role::Blend(of), feature }) => Beside::Blend(of, *feature),
            Some(TopoName::Face { role: Role::Side(_), .. }) => Beside::Side,
            Some(n) => cap_of(n).map_or(Beside::Other, Beside::Cap),
            None => Beside::Other,
        };
        let back = shape.edge_orientation_in(&e).ok()? == Orientation::Reversed;
        let (from, to) = if back { (info.end, info.start) } else { (info.start, info.end) };
        Some(SideEdge { index, beside, from, to, middle, along, outer: outer.iter().any(|o| o.is_same(&e)) })
    };
    Some((0..faces.len()).filter(|&i| faces[i].contains(&(face as u32))).filter_map(edge).collect())
}

/// The side's first edge: the one on its sketch's plane, or once an edge of the side was rounded, the one before the last
/// rounded one, counterclockwise from outside.
pub fn first_edge(ctx: &Context, body: &Body, face: usize) -> Option<usize> {
    let mut edges = side_edges(body, face)?;
    edges.retain(|e| e.outer);
    let before = |e: &SideEdge| edges.iter().position(|p| p.index != e.index && p.to.distance(e.from) < 1e-7);
    let rounded = |e: &SideEdge| match e.beside {
        Beside::Blend(of, by) => {
            let last = |same: &dyn Fn(&TopoName) -> bool| ctx.rounded_edges.iter().rposition(|(f, n)| *f == by && same(n));
            // (Of one rounded edge's two pieces, the one after an older edge.)
            let after_old = before(e).is_some_and(|p| !matches!(edges[p].beside, Beside::Blend(..)));
            Some((last(&|n| n == of).or_else(|| last(&|_| true)), after_old))
        }
        _ => None,
    };
    let newest = edges.iter().filter_map(|e| Some((rounded(e)?, e))).max_by_key(|(when, _)| *when);
    match newest {
        Some((_, e)) => before(e).map(|p| edges[p].index),
        None => edges.iter().find(|e| matches!(e.beside, Beside::Cap(Cap::Start))).map(|e| e.index),
    }
}

/// The way live runs an edge of the side: round a cap as its sketch curve was drawn, up the side toward the sketch.
/// None where it goes round with the side's loop (a rounded edge), or isn't known.
fn own_way(ctx: &Context, body: &Body, face: usize, edge: usize) -> Option<DVec3> {
    let edges = side_edges(body, face)?;
    let e = edges.iter().find(|e| e.index == edge)?;
    match e.beside {
        Beside::Cap(_) => {
            let TopoName::Face { role: Role::Side(Source::Sketch { sketch, entity, .. }), .. } = body.faces[face].root() else { return None };
            let s = ctx.sketch_holding(*sketch, *entity)?;
            let curve = s.sketch.curve(noshape_sketch::EntityId(*entity))?;
            let drawn = curve.tangent(curve.closest(s.frame.to_local(e.middle)).0);
            let drawn = s.frame.to_world(drawn) - s.frame.to_world(glam::DVec2::ZERO);
            Some(e.along.normalize() * drawn.dot(e.along).signum())
        }
        Beside::Side => {
            let middle = |cap: Cap| {
                let on = |e: &&SideEdge| match e.beside {
                    Beside::Cap(c) => c == cap,
                    Beside::Blend(of, _) => matches!(of.root(), TopoName::Edge { faces, .. } if faces.iter().any(|f| cap_of(f) == Some(cap))),
                    _ => false,
                };
                edges.iter().find(on).map(|e| e.middle)
            };
            let toward = middle(Cap::Start).map(|p| p - e.middle).or_else(|| middle(Cap::End).map(|p| e.middle - p))?;
            Some(e.along.normalize() * toward.dot(e.along).signum())
        }
        _ => None,
    }
}

/// Z of a connector at the middle of a curved side's edge ((body, face) and (body, edge)): the edge's own way, else (a
/// rounded edge; `own` off: a connector saved before the own way was known) the way the side's loop runs it (live
/// spline-fillet-asm: the fillet's edge along its top -y).
pub fn middle_way(ev: &EvalCtx, (bi, fi): (usize, usize), (be, ei): (usize, usize), own: bool) -> Option<DVec3> {
    if own && be == bi && let Some(d) = own_way(&ev.ctx, &ev.ctx.bodies[bi], fi, ei) {
        return Some(d);
    }
    let face = ev.face_shape(bi, fi).ok()?;
    if !matches!(face.face_surface(), Ok(Surface::Bezier { .. } | Surface::BSpline { .. } | Surface::Extrusion { .. })) {
        return None;
    }
    let edge = ev.edge_shape(be, ei).ok()?;
    let i = edge.edge_info().ok()?;
    let [_, d, ..] = edge.derivatives_at((i.first_param + i.last_param) * 0.5).ok()?;
    // (An edge not bounding the face keeps the face's normal: a stored connector must still resolve.)
    let back = face.edge_orientation_in(&edge).ok()? == Orientation::Reversed;
    (d.length() > 1e-12).then(|| if back { -d } else { d }.normalize())
}

/// The alignment of a point on a side's edge that runs [`own_way`]; a saved connector aligned to the face itself keeps
/// going round with its loop.
pub fn own_way_on(face: &Reference) -> Reference {
    Reference::Implicit { on: Box::new(face.clone()), inference: crate::reference::Inference::Midpoint }
}
