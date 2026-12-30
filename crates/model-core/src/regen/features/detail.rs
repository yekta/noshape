//! Fillet, chamfer and shell.

use crate::naming::Name;
use crate::reference::Role;
use crate::regen::eval::{EvalCtx, FResult, err};
use noshape_kernel as k;
use glam::DVec3;
use noshape_kernel::{Shape, ShapeType};
use std::collections::{BTreeMap, BTreeSet};

/// Group resolved (body, edge) pairs by body.
fn by_body(items: Vec<(usize, usize)>) -> BTreeMap<usize, Vec<usize>> {
    let mut m: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (b, e) in items {
        m.entry(b).or_default().push(e);
    }
    m
}

/// Expand an edge set across tangent-continuous neighbors (tangent
/// propagation): edges meeting at a shared vertex with parallel tangents
/// (within ~1 degree) are added transitively. Shared by fillet, chamfer and
/// face blend.
pub fn propagate_tangent(shape: &k::Shape, edges: &[usize]) -> Vec<usize> {
    propagate(shape, edges, |_| ())
}

/// [`propagate_tangent`], running on over slivers unless `cut_slivers`.
fn tangent_chain(shape: &k::Shape, edges: &[usize], cut_slivers: bool) -> Vec<usize> {
    propagate(shape, edges, |links| links.cut_slivers = cut_slivers)
}

/// Whether a round or chamfer of `edges` alone would run on past them: also into an edge of the other kind leaving their
/// end straight on, which no chain takes (c2-config-parts-screws' foot circle under the head: the thread's edge).
pub fn runs_on(shape: &k::Shape, edges: &[usize], cut_slivers: bool) -> bool {
    propagate(shape, edges, |links| (links.cut_slivers, links.into_other_kind) = (cut_slivers, true)).len() > edges.len()
}

/// The chain of picked faces' edges: on to the tangent edges they share a face with (live fillet-face-chain-1223: a block's
/// corner face rounds its whole outline; live 2202 / 2227: cf-surface-pattern's ellipse stops where the next edges run
/// between other faces).
fn picked_faces_chain(shape: &k::Shape, edges: &[usize], cut_slivers: bool) -> Vec<usize> {
    propagate(shape, edges, |links| (links.cut_slivers, links.on_a_face) = (cut_slivers, true))
}

/// A fillet's chain: [`propagate_tangent`] stopping where the convexity changes, over edges between two faces only
/// (asm-isaac-ball's Fillet 2, as live; chamfers keep running on: c2-rings-loft's Chamfer 3).
fn fillet_chain(shape: &k::Shape, edges: &[usize]) -> Vec<usize> {
    propagate(shape, edges, |links| links.any_convexity = false)
}

/// The part of the `picked` concave edges' tangent `chain` of their own kind, where that runs on into convex ones: live's
/// round stops there (asm-scissor-lift's 37a1a7 Fillet 3: a tab's round by its wall, the tab's bottom edge beyond).
fn concave_part(shape: &k::Shape, picked: &[usize], chain: &[usize]) -> Option<Vec<usize>> {
    let links = TangentLinks::new(shape)?;
    if picked.iter().any(|&e| links.convexity(e) >= 0) || chain.iter().all(|&e| links.convexity(e) <= 0) {
        return None;
    }
    Some(fillet_chain(shape, picked))
}

fn propagate(shape: &k::Shape, edges: &[usize], rules: impl FnOnce(&mut TangentLinks)) -> Vec<usize> {
    let Some(mut links) = TangentLinks::new(shape) else { return edges.to_vec() };
    rules(&mut links);
    let mut set: BTreeSet<usize> = edges.iter().copied().collect();
    // Each edge with the chain's convexity so far (a smooth edge's 0 takes its neighbour's: it can't bridge a concave
    // run to a convex one).
    let mut stack: Vec<(usize, i32)> = edges.iter().map(|&e| (e, links.convexity(e))).collect();
    while let Some((ei, c)) = stack.pop() {
        for o in links.neighbours(ei) {
            let co = links.convexity(o);
            if !links.any_convexity && c * co < 0 {
                continue;
            }
            if set.insert(o) {
                stack.push((o, if co != 0 { co } else { c }));
            }
        }
    }
    set.into_iter().collect()
}

/// The edges through each of `points`, None where one has none.
fn edges_at(shape: &k::Shape, points: &[DVec3], tol: f64) -> FResult<Option<Vec<usize>>> {
    let edges = shape.edges();
    let mut found = Vec::new();
    for p in points {
        let v = k::make_vertex(*p)?;
        let Some(e) = edges.iter().position(|e| k::distance(&v, e).is_ok_and(|d| d.distance < tol)) else { return Ok(None) };
        found.push(e);
    }
    Ok(Some(found))
}

/// The mixed corners [`concave_first`] takes: all three edges picked, or two; of those, only where every concave edge ends
/// square on a plane, the corner an exact torus.
#[derive(Clone, Copy, PartialEq)]
enum MixedCorners {
    Picked,
    ThirdUnpicked,
    ThirdUnpickedSquare,
}

impl MixedCorners {
    /// The steps of work a try may take, on all threads: three times what the largest one v0.4.118 builds too took
    /// (40k at square corners, 86k at others; the largest of all that came out 198k). The last of them stands in for an error, which mustn't take seconds longer.
    fn work(self) -> u64 {
        match self {
            MixedCorners::Picked => u64::MAX,
            MixedCorners::ThirdUnpickedSquare => 125_000,
            MixedCorners::ThirdUnpicked => 260_000,
        }
    }
}

/// A round's edges with a mixed corner (three picked edges at a vertex, convex and concave) as live's: the concave ones
/// rounded first, then the convex ones with the edges they run on into tangentially round the concave rounds, so each
/// such corner is one face of their chain 3.5 back from the vertex (c2-genesis-trunk-hanger's "3.7": six corner faces of
/// 40.115 mm², live conic-fillet-corners-1201), not caps where the tools crossed. False (the body as it was) where
/// either pass fails, None where there's no such corner.
/// At corners whose third edge isn't picked, the convex rounds roll round the concave ones and off the part along that
/// edge's side (live fillet-face-chain-duct-1224's face; an L-bracket's inner face). There too where two convex picks in
/// line end at a concave one, the fourth edge not picked.
/// Where that third edge is concave too (the wall stands out past the face below the convex pick), the other way round:
/// the concave rounds roll on round the convex ones until that face ends them (live's duct-1227).
fn concave_first(ev: &mut EvalCtx, bi: usize, edges: &[usize], spec: &super::blend_section::BlendSpec, corners: MixedCorners) -> FResult<Option<bool>> {
    super::blend_section::with_tools_work(corners.work(), || rounds_in_turn(ev, bi, edges, spec, corners, true))
}

/// [`concave_first`]; `may_turn`: the convex rounds first where live has them so, the concave ones first where that fails.
fn rounds_in_turn(ev: &mut EvalCtx, bi: usize, edges: &[usize], spec: &super::blend_section::BlendSpec, corners: MixedCorners, may_turn: bool) -> FResult<Option<bool>> {
    let before = ev.ctx.bodies[bi].clone();
    let shape = &before.shape;
    let Some(links) = TangentLinks::new(shape) else { return Ok(None) };
    let convexity: BTreeMap<usize, i32> = edges.iter().map(|&e| (e, links.convexity(e))).collect();
    let beside_unpicked = corners != MixedCorners::Picked;
    // (Four edges at a vertex: a concave pick and two convex ones in line.)
    let in_line = |ve: &[u32]| {
        let of = |sign: i32| ve.iter().map(|&e| e as usize).filter(|e| convexity.get(e) == Some(&sign)).collect::<Vec<_>>();
        let (convex, concave) = (of(1), of(-1));
        ve.len() == 4 && concave.len() == 1 && convex.len() == 2 && links.share_a_face(convex[0], convex[1]) && links.neighbours(convex[0]).contains(&convex[1])
    };
    let mixed: Vec<&Vec<u32>> = links
        .vertex_edges
        .iter()
        .filter(|ve| {
            let picked: Vec<i32> = ve.iter().filter_map(|e| convexity.get(&(*e as usize)).copied()).collect();
            ve.len() == 3 && picked.len() == if beside_unpicked { 2 } else { 3 } && picked.contains(&1) && picked.contains(&-1)
                || beside_unpicked && in_line(ve)
        })
        .collect();
    let square = |ve: &[u32], first: i32| {
        let Some(&c) = ve.iter().find(|e| convexity.get(&(**e as usize)) == Some(&first)) else { return false };
        let Ok(k::Curve::Line { direction, .. }) = links.edges[c as usize].edge_info().map(|i| i.curve) else { return false };
        let mut others = ve.iter().filter(|e| **e != c && (ve.len() == 3 || convexity.contains_key(&(**e as usize)))).map(|&e| &links.edge_faces[e as usize]);
        let (Some(a), Some(b)) = (others.next(), others.next()) else { return false };
        a.iter().filter(|f| b.contains(f)).any(|&f| matches!(links.faces[f as usize].face_surface(), Ok(k::Surface::Plane(p)) if p.normal.normalize().cross(direction.normalize()).length() < 1e-6))
    };
    let straight = |e: &usize| matches!(links.edges[*e].edge_info().map(|i| i.curve), Ok(k::Curve::Line { .. }));
    let third_concave = |ve: &[u32]| ve.len() == 3 && ve.iter().map(|&e| e as usize).find(|e| !convexity.contains_key(e)).is_some_and(|e| links.convexity(e) < 0);
    let turned = may_turn && corners == MixedCorners::ThirdUnpickedSquare && edges.iter().all(straight) && mixed.iter().all(|ve| third_concave(ve) && square(ve, 1));
    let first = if turned { 1 } else { -1 };
    let (before_others, others): (Vec<usize>, Vec<usize>) = edges.iter().partition(|&&e| convexity[&e] * first > 0);
    // (Before OCCT only where the first rounds are straight and so quickly cut: one lofted round c2-rib-wrap's bent rib took 0.9 s.)
    if corners == MixedCorners::ThirdUnpickedSquare && !before_others.iter().all(straight) {
        return Ok(None);
    }
    // (A straight edge's section is set against its faces' tangents: beside a curved wall it's off by the wall's bend, the
    // round's patch open along it; neg972-before-mirror's plate running into a boss.)
    let between_planes = |e: &usize| !straight(e) || links.edge_faces[*e].iter().all(|&f| links.faces[f as usize].is_planar());
    if beside_unpicked && !edges.iter().all(between_planes) {
        return Ok(None);
    }
    if mixed.is_empty() || (corners == MixedCorners::ThirdUnpickedSquare && !mixed.iter().all(|ve| square(ve, first))) || others.iter().any(|e| convexity[e] == 0) {
        return Ok(None);
    }
    // (Each other edge found again by its middle: the first rounds only cut them back at their ends.)
    let middles: Vec<DVec3> = others.iter().filter_map(|&e| links.edges[e].edge_info().ok().and_then(|i| links.edges[e].point_at(0.5 * (i.first_param + i.last_param)).ok())).collect();
    if middles.len() != others.len() {
        return Ok(None);
    }
    let bodies = ev.ctx.bodies.len();
    let restore = |ev: &mut EvalCtx| -> FResult<Option<bool>> {
        // (A pass that split the part put its pieces after it.)
        while ev.ctx.bodies.len() > bodies {
            ev.ctx.bodies.remove(bi + 1);
        }
        ev.ctx.bodies[bi] = before.clone();
        if turned {
            return rounds_in_turn(ev, bi, edges, spec, corners, false);
        }
        Ok(Some(false))
    };
    // (Two concave picks round an outside corner, as a flush gusset's foot: their rounds run on to a mitre, where sections end
    // in caps.)
    let mitred = beside_unpicked
        && links.vertex_edges.iter().any(|ve| ve.len() == 3 && ve.iter().filter(|&&e| convexity.get(&(e as usize)) == Some(&-1)).count() == 2 && ve.iter().any(|&e| !edges.contains(&(e as usize)) && links.convexity(e as usize) == 1));
    let rounded = (mitred || turned) && rounds_with_mitres(ev, bi, &before_others, spec.r1).is_ok();
    if (!rounded && super::blend_section::section_blend(ev, bi, &before_others, spec).is_err()) || ev.ctx.bodies.len() != bodies {
        return restore(ev);
    }
    let now = ev.ctx.bodies[bi].shape.clone();
    let tol = now.bounding_box(false).map(|b| b.diagonal()).unwrap_or(1.0) * 1e-7;
    let now_edges = now.edges();
    let Some(picked) = edges_at(&now, &middles, tol)? else { return restore(ev) };
    let chain = tangent_chain(&now, &picked, true);
    let spec = super::blend_section::BlendSpec { over_rounds: true, ..spec.clone() };
    if !beside_unpicked {
        if super::blend_section::section_blend(ev, bi, &chain, &spec).is_err() || ev.ctx.bodies.len() != bodies {
            return restore(ev);
        }
        return Ok(Some(true));
    }
    // (Only on the new rounds' own ends, each next to a pick; each run on its own, its ends rolling off the part.)
    let middle = |e: usize| now_edges[e].edge_info().ok().and_then(|i| now_edges[e].point_at(0.5 * (i.first_param + i.last_param)).ok());
    let ends = |e: usize| now_edges[e].endpoints().map(|(a, b)| [a, b]).unwrap_or([DVec3::NAN; 2]);
    let meet = |e: usize, o: usize| ends(o).iter().any(|a| ends(e).iter().any(|b| a.distance(*b) < tol));
    let new = |e: usize| middle(e).and_then(|p| k::make_vertex(p).ok()).is_some_and(|v| links.edges.iter().all(|o| k::distance(&v, o).is_ok_and(|d| d.distance > tol)));
    // (Where two picks are in line the concave round stands out past the second one's face: not the edge between the two,
    // which folds back along the new arc.)
    let in_line_at: Vec<DVec3> = links.vertex_edges.iter().zip(&links.vertices).filter(|(ve, _)| in_line(ve)).filter_map(|(_, v)| v.vertex_point().ok()).collect();
    let stands_out = |e: usize| ends(e).iter().any(|a| in_line_at.iter().any(|b| a.distance(*b) < tol));
    let mut left: Vec<usize> = chain.into_iter().filter(|&e| picked.contains(&e) || (picked.iter().any(|&o| meet(e, o)) && new(e) && !stands_out(e))).collect();
    let mut runs = Vec::new();
    while let Some(first) = left.pop() {
        let mut run = vec![first];
        while let Some(i) = left.iter().position(|&e| run.iter().any(|&o| meet(e, o))) {
            run.push(left.remove(i));
        }
        let Some(middles) = run.iter().map(|&e| middle(e)).collect::<Option<Vec<DVec3>>>() else { return restore(ev) };
        runs.push((run.iter().any(|&e| new(e)), middles));
    }
    // (Such a second pick before the arc beside it: its round ends in the part, the arc's cuts it off.)
    if !in_line_at.is_empty() {
        runs.sort_by_key(|(over_round, _)| *over_round);
    }
    for (_, run) in runs {
        let Some(edges) = edges_at(&ev.ctx.bodies[bi].shape, &run, tol)? else { return restore(ev) };
        if super::blend_section::section_blend(ev, bi, &edges, &spec).is_err() || ev.ctx.bodies.len() != bodies {
            return restore(ev);
        }
    }
    Ok(Some(true))
}

/// OCCT's rounds of straight edges, one valid solid.
fn rounds_with_mitres(ev: &mut EvalCtx, bi: usize, edges: &[usize], r: f64) -> FResult<()> {
    let body = ev.ctx.bodies[bi].clone();
    let shapes = edges.iter().map(|&e| body.shape.sub_shape(ShapeType::Edge, e)).collect::<Result<Vec<_>, _>>()?;
    let res = k::fillet_checked(&body.shape, &shapes, &vec![r; shapes.len()])?;
    if res.shape.count(ShapeType::Solid) != 1 || !res.shape.is_valid() {
        return err("the rounds with their mitres aren't one valid solid");
    }
    let names = ev.name_result(&[&body.shape_names()], &res.history, &res.shape, &BTreeMap::new(), Some(&blend_role));
    ev.replace_body(bi, res.shape, names);
    Ok(())
}

/// Picks with corners between planes where two convex straight ones meet a convex edge that isn't picked, where OCCT rounds
/// them only apart: each group between such corners rounded on the part as it was, what the others took off cut from the
/// first, their rounds meeting in mitres (live hm1228-fillet-tipface: a narrow face's four edges at a 25 degree tip;
/// Infento's 74d3d6 Fillet 10: a corner beside a wall thinner than the radius).
/// False, the body as it was, where there's one group only or the mitres don't come out.
fn rounded_apart(ev: &mut EvalCtx, bi: usize, edges: &[usize], r: f64, spec: &super::blend_section::BlendSpec) -> FResult<bool> {
    use super::sheetmetal_util::{body_named, bool_named};
    let before = ev.ctx.bodies[bi].clone();
    let Some(links) = TangentLinks::new(&before.shape) else { return Ok(false) };
    let straight = |e: usize| matches!(links.edges[e].edge_info().map(|i| i.curve), Ok(k::Curve::Line { .. })) && links.edge_faces[e].iter().all(|&f| links.faces[f as usize].is_planar());
    let mitre = |at: &[u32]| at.len() == 3 && at.iter().filter(|&&e| edges.contains(&(e as usize))).count() == 2 && at.iter().all(|&e| links.convexity(e as usize) > 0 && straight(e as usize));
    let (mut left, mut groups) = (edges.to_vec(), Vec::new());
    while let Some(first) = left.pop() {
        let mut group = vec![first];
        while let Some(i) = left.iter().position(|e| links.vertex_edges.iter().any(|at| at.contains(&(*e as u32)) && group.iter().any(|&o| at.contains(&(o as u32))) && !mitre(at))) {
            group.push(left.remove(i));
        }
        groups.push(group);
    }
    // (The one with concave edges first: its rounds add to the part.)
    let convex = |group: &[usize]| group.iter().all(|&e| links.convexity(e) > 0);
    groups.sort_by_key(|g| convex(g));
    if groups.len() < 2 || !groups[1..].iter().all(|g| convex(g)) {
        return Ok(false);
    }
    let made = (|| -> FResult<Option<(Shape, Vec<Name>)>> {
        let had = before.shape.count(ShapeType::Face) as i64;
        let mut faces = had;
        let mut rounded = Vec::new();
        for group in &groups {
            ev.ctx.bodies[bi] = before.clone();
            // (An inward edge between two rims before them, as where those three are picked alone.)
            let in_turn = group.len() > 1 && !convex(group) && concave_first(ev, bi, group, spec, MixedCorners::ThirdUnpickedSquare).is_ok_and(|r| r == Some(true));
            if !in_turn && rounds_with_mitres(ev, bi, group, r).is_err() {
                super::blend_section::rolling_ball_blend_any(ev, bi, group, r, None)?;
            }
            faces += ev.ctx.bodies[bi].shape.count(ShapeType::Face) as i64 - had;
            rounded.push(body_named(&ev.ctx.bodies[bi]));
        }
        let whole = body_named(&before);
        let mut tools = Vec::new();
        for other in &rounded[1..] {
            let (off, names) = bool_named(ev, k::BooleanOp::Cut, &whole, std::slice::from_ref(other))?;
            tools.push(crate::regen::eval::NamedShape::new(off, names));
        }
        let (cut, names) = bool_named(ev, k::BooleanOp::Cut, &rounded[0], &tools)?;
        let fits = cut.is_valid()
            && cut.count(ShapeType::Solid) == 1
            && cut.count(ShapeType::Face) as i64 == faces
            && super::blend_section::within_tools(&rounded[0].shape, &cut, k::BooleanOp::Cut, &tools);
        Ok(fits.then_some((cut, names)))
    })();
    ev.ctx.bodies[bi] = before;
    let Ok(Some((shape, names))) = made else { return Ok(false) };
    ev.replace_body(bi, shape, names);
    Ok(true)
}

/// Those of `edges` with an angle between their two faces: neither a cylinder's seam nor a smooth edge.
fn sharp_edges(shape: &k::Shape, edges: &[usize]) -> Vec<k::Shape> {
    let Some(links) = TangentLinks::new(shape) else { return vec![] };
    edges.iter().filter(|&&e| links.convexity(e) != 0).filter_map(|&e| links.edges.get(e).cloned()).collect()
}

/// Those of `edges` whose faces turn by less than 0.1 rad all along, not smooth: OCCT's blends take them for tangent and
/// leave them out beside other picks. Each with its largest turn.
fn shallow_edges(shape: &k::Shape, edges: &[usize]) -> Vec<(usize, f64)> {
    let Some(links) = TangentLinks::new(shape) else { return vec![] };
    edges.iter().filter(|&&e| links.convexity(e) != 0).filter_map(|&e| links.turn(e).filter(|t| *t < 0.1).map(|t| (e, t))).collect()
}

/// The convex ones of the `shallow_edges`, from 0.1 degrees on (below that an edge is as good as smooth).
pub(super) fn shallow_convex_edges(shape: &k::Shape, edges: &[usize]) -> Vec<usize> {
    let shallow = shallow_edges(shape, edges);
    let Some(links) = TangentLinks::new(shape).filter(|_| !shallow.is_empty()) else { return vec![] };
    shallow.into_iter().filter(|&(e, turn)| turn >= 0.1f64.to_radians() && links.convexity(e) > 0).map(|(e, _)| e).collect()
}

pub(super) fn all_convex(shape: &k::Shape, edges: &[usize]) -> bool {
    TangentLinks::new(shape).is_some_and(|links| edges.iter().all(|&e| links.convexity(e) > 0))
}

/// The `shallow` ones of `edges` rounded alone, before the others: the others' numbers on that body, with the new rounds'
/// ends between them. None, the body as it was, where either round fails, an edge isn't found again or a shallow one is
/// sharp again beside the others. (OCCT's round first: past one cut by its section the others went by it as if it were
/// still sharp, a slit of 0.03 to 0.1 mm at the turn.)
fn shallow_first(ev: &mut EvalCtx, bi: usize, edges: &[usize], shallow: &[usize], spec: &super::blend_section::BlendSpec) -> FResult<Option<Vec<usize>>> {
    type Way = fn(&mut EvalCtx, usize, &[usize], &super::blend_section::BlendSpec) -> FResult<()>;
    let ways: [Way; 3] = [
        |ev, bi, edges, spec| rounds_with_mitres(ev, bi, edges, spec.r1),
        |ev, bi, edges, spec| super::blend_section::rolling_ball_blend_any(ev, bi, edges, spec.r1, None),
        super::blend_section::section_blend,
    ];
    let was = ev.ctx.bodies[bi].clone();
    let bodies = ev.ctx.bodies.len();
    for way in ways {
        if way(ev, bi, shallow, spec).is_ok()
            && ev.ctx.bodies.len() == bodies
            && let Some(rest) = others_beside(&was.shape, &ev.ctx.bodies[bi].shape, edges, shallow, spec.r1)?
        {
            return Ok(Some(rest));
        }
        // (A pass that split the part put its pieces after it.)
        while ev.ctx.bodies.len() > bodies {
            ev.ctx.bodies.remove(bi + 1);
        }
        ev.ctx.bodies[bi] = was.clone();
    }
    Ok(None)
}

/// The edges of `now`, `shape` with the `shallow` ones of `edges` rounded, that round the rest of them, where they do.
fn others_beside(shape: &k::Shape, now: &k::Shape, edges: &[usize], shallow: &[usize], r: f64) -> FResult<Option<Vec<usize>>> {
    let before = shape.edges();
    let middle = |e: &k::Shape| e.edge_info().ok().and_then(|i| e.point_at(0.5 * (i.first_param + i.last_param)).ok());
    let others: Vec<usize> = edges.iter().copied().filter(|e| !shallow.contains(e)).collect();
    // (Found again by their middles: the first rounds only cut them back at their ends.)
    let middles: Vec<DVec3> = others.iter().filter_map(|&e| middle(&before[e])).collect();
    if others.is_empty() || middles.len() != others.len() {
        return Ok(None);
    }
    let tol = now.bounding_box(false).map(|b| b.diagonal()).unwrap_or(1.0) * 1e-7;
    let Some(picked) = edges_at(now, &middles, tol)? else { return Ok(None) };
    let now_edges = now.edges();
    let ends = |e: usize| now_edges[e].endpoints().map(|(a, b)| [a, b]).unwrap_or([DVec3::NAN; 2]);
    let at_picks = |e: usize| ends(e).iter().all(|a| picked.iter().any(|&o| ends(o).iter().any(|b| a.distance(*b) < tol)));
    let between: Vec<usize> = tangent_chain(now, &picked, true).into_iter().filter(|e| !picked.contains(e) && at_picks(*e)).collect();
    let rest: Vec<usize> = picked.into_iter().chain(between).collect();
    let picks: Vec<k::Shape> = rest.iter().map(|&e| now_edges[e].clone()).collect();
    let Ok(res) = k::fillet_checked(now, &picks, &vec![r; picks.len()]) else { return Ok(None) };
    let sharp = super::blend_section::left_sharp(now, &res.shape, &sharp_edges(now, &rest)) || super::blend_section::left_sharp(shape, &res.shape, &sharp_edges(shape, shallow));
    Ok((!sharp).then_some(rest))
}

/// Edges meeting at a shared vertex with parallel tangents (within ~1 degree), of one convexity: a chain stops where a
/// concave edge runs on into a convex one (asm-isaac-ball's Fillet 2: a tab's underside rounded into the cylinder below
/// it, the tab's corner rounds' convex bottom edges left out, as live).
struct TangentLinks {
    edges: Vec<k::Shape>,
    vertices: Vec<k::Shape>,
    vertex_edges: Vec<Vec<u32>>,
    shape: k::Shape,
    edge_faces: Vec<Vec<u32>>,
    faces: Vec<k::Shape>,
    convexity: std::cell::RefCell<BTreeMap<usize, i32>>,
    /// Tangent neighbours whatever their convexity and faces ([`propagate_tangent`]); off for a fillet's chain.
    any_convexity: bool,
    /// Stopping where a face thins to nothing between a convex and a concave edge ([`TangentLinks::sliver`]).
    cut_slivers: bool,
    /// Only on to edges with a face in common ([`picked_faces_chain`]).
    on_a_face: bool,
    /// Also from a convex edge into a concave one, or back, where an edge of its own kind goes straight on ([`runs_on`]).
    into_other_kind: bool,
}

impl TangentLinks {
    fn new(shape: &k::Shape) -> Option<Self> {
        Some(TangentLinks {
            edges: shape.edges(),
            vertices: shape.vertices(),
            vertex_edges: shape.vertex_edges().ok()?,
            shape: shape.clone(),
            edge_faces: shape.edge_faces().ok()?,
            faces: shape.faces(),
            convexity: Default::default(),
            any_convexity: true,
            cut_slivers: true,
            on_a_face: false,
            into_other_kind: false,
        })
    }

    /// +1 convex, -1 concave, 0 smooth or unknown: the sign of (n_a × n_b) · t at the edge's middle, t its tangent as
    /// its first face runs it.
    fn convexity(&self, ei: usize) -> i32 {
        if let Some(&c) = self.convexity.borrow().get(&ei) {
            return c;
        }
        let c = (|| {
            let fs = self.edge_faces.get(ei)?;
            let (a, b) = (self.faces.get(*fs.first()? as usize)?, self.faces.get(*fs.get(1)? as usize)?);
            let edge = self.edges.get(ei)?;
            let ea = edge.oriented(a.edge_orientation_in(edge).ok()?).ok()?;
            let info = ea.edge_info().ok()?;
            let t = (info.first_param + info.last_param) * 0.5;
            let (p, tan) = (ea.point_at(t).ok()?, ea.tangent_at(t).ok()?);
            let c = a.normal_at_point(p).ok()?.normalize_or_zero().cross(b.normal_at_point(p).ok()?.normalize_or_zero()).dot(tan.normalize_or_zero());
            Some(if c > 1e-6 { 1 } else if c < -1e-6 { -1 } else { 0 })
        })()
        .unwrap_or(0);
        self.convexity.borrow_mut().insert(ei, c);
        c
    }

    /// Whether a round of radius `r` goes three times as deep under the edge as the edge lies off its faces: no deeper,
    /// the cut of its tool loses the ends (c2-surf-workshop-knifehandle's 26 degree edge at 1 mm: 0.026 and 0.013 mm).
    fn round_clears_edge(&self, ei: usize, r: f64) -> bool {
        let clears = || {
            let (edge, fs) = (self.edges.get(ei)?, self.edge_faces.get(ei)?);
            let (a, b) = (self.faces.get(*fs.first()? as usize)?, self.faces.get(*fs.get(1)? as usize)?);
            let info = edge.edge_info().ok()?;
            let (mut depth, mut off) = (f64::MAX, 0.0f64);
            for i in 1..8 {
                let p = edge.point_at(info.first_param + (info.last_param - info.first_param) * f64::from(i) / 8.0).ok()?;
                let turn = a.normal_at_point(p).ok()?.normalize_or_zero().dot(b.normal_at_point(p).ok()?.normalize_or_zero());
                depth = depth.min(r * ((2.0 / (1.0 + turn).max(1e-9)).sqrt() - 1.0));
                off = off.max((a.project_point(p).ok()?.point - p).length()).max((b.project_point(p).ok()?.point - p).length());
            }
            Some(depth > 3.0 * off)
        };
        clears().unwrap_or(true)
    }

    /// The largest angle between the two faces' normals at five points of an edge, its ends left out.
    fn turn(&self, ei: usize) -> Option<f64> {
        let fs = self.edge_faces.get(ei)?;
        let (a, b) = (self.faces.get(*fs.first()? as usize)?, self.faces.get(*fs.get(1)? as usize)?);
        let edge = self.edges.get(ei)?;
        let info = edge.edge_info().ok()?;
        [0.02, 0.25, 0.5, 0.75, 0.98].iter().try_fold(0.0f64, |most, f| {
            let p = edge.point_at(info.first_param + (info.last_param - info.first_param) * f).ok()?;
            let (m, n) = (a.normal_at_point(p).ok()?.normalize_or_zero(), b.normal_at_point(p).ok()?.normalize_or_zero());
            Some(most.max(m.cross(n).length().atan2(m.dot(n))))
        })
    }

    /// Whether every one of `edges` that isn't smooth, and one at least, turns by less than 0.1 degrees.
    fn as_good_as_smooth(&self, edges: &[usize]) -> bool {
        let mut turned = edges.iter().filter(|&&e| self.convexity(e) != 0).peekable();
        turned.peek().is_some() && turned.all(|&e| self.turn(e).is_some_and(|t| t < 0.1f64.to_radians()))
    }

    fn share_a_face(&self, a: usize, b: usize) -> bool {
        self.edge_faces.get(a).zip(self.edge_faces.get(b)).is_some_and(|(fa, fb)| fa.iter().any(|f| fb.contains(f)))
    }

    /// An edge between two pieces of one cylinder, plane or the like (a boss's wall and the plate's round end below it):
    /// live has one face there and no edge, so no chain runs along it.
    fn within_a_surface(&self, ei: usize) -> bool {
        let Some([a, b]) = self.edge_faces.get(ei).map(Vec::as_slice) else { return false };
        let (Some(a), Some(b)) = (self.faces.get(*a as usize), self.faces.get(*b as usize)) else { return false };
        self.convexity(ei) == 0
            && matches!(a.face_surface(), Ok(k::Surface::Plane(_) | k::Surface::Cylinder { .. } | k::Surface::Cone { .. } | k::Surface::Sphere { .. } | k::Surface::Torus { .. }))
            && crate::regen::context::same_surface(a, b)
    }

    /// A convex and a concave edge of one face: folded back on each other at a vertex, the face between them a sliver.
    fn sliver(&self, a: usize, b: usize) -> bool {
        self.cut_slivers && self.share_a_face(a, b) && self.convexity(a) * self.convexity(b) < 0
    }

    /// The directions an edge leaves `p` in, from each of its ends there (both for a closed edge).
    fn leaving(e: &k::Shape, p: glam::DVec3) -> Vec<glam::DVec3> {
        let Ok(info) = e.edge_info() else { return Vec::new() };
        let at = |t: f64| e.point_at(t).map(|q| (q - p).length()).unwrap_or(f64::MAX);
        let near = at(info.first_param).min(at(info.last_param)) + 1e-9;
        [(info.first_param, 1.0), (info.last_param, -1.0)]
            .into_iter()
            .filter(|&(t, _)| at(t) <= near * (1.0 + 1e-6))
            .filter_map(|(t, s)| {
                // (The tangent, not the curve's derivatives: an offset curve's third derivative can be undefined.)
                let d = e.tangent_at(t).ok()?.normalize_or_zero();
                let step = e.point_at(t + s * 1e-3 * (info.last_param - info.first_param)).ok()? - e.point_at(t).ok()?;
                Some(if d.dot(step) < 0.0 { -d } else { d })
            })
            .collect()
    }

    fn neighbours(&self, ei: usize) -> Vec<usize> {
        // A chain runs on where two edges leave a vertex opposite ways, or fold back on each other, but not over a face
        // thinning to nothing between them (asm-scissor-lift 9cbb0e's Fillet 18: a wall's convex edge and the concave
        // arc of a round tangent to its plate; fed22d's Fillet 2 runs on over its folds).
        let mut out = Vec::new();
        let Some(e) = self.edges.get(ei) else { return out };
        for v in e.vertices() {
            let Some(vi) = self.shape.index_of(&v, ShapeType::Vertex) else { continue };
            let Ok(p) = self.vertices[vi].vertex_point() else { continue };
            let found = out.len();
            for &o in self.vertex_edges.get(vi).map(|x| x.as_slice()).unwrap_or(&[]) {
                let o = o as usize;
                // (A fillet's chain: only edges between two faces, not one a face runs on both sides of.)
                if o != ei
                    && !out.contains(&o)
                    && (self.any_convexity || self.edge_faces.get(o).is_some_and(|f| f.len() >= 2))
                    && (!self.on_a_face || self.share_a_face(ei, o))
                    && let Some(x) = self.edges.get(o)
                    && Self::leaving(e, p).iter().any(|t1| Self::leaving(x, p).iter().any(|t2| t1.dot(*t2) < -0.9998 || (t1.dot(*t2) > 0.9998 && !self.sliver(ei, o))))
                    && (self.any_convexity || self.convexity(ei) * self.convexity(o) >= 0)
                    && !self.within_a_surface(o)
                {
                    out.push(o);
                }
            }
            // (Where an edge of its own kind goes straight on, not into one of the other kind as well: a plate's side
            // touching a boss runs on along the side, never into the boss's foot arc, live hm1226-boss-edges.)
            let c = self.convexity(ei);
            // (A closed edge goes on into itself: the foot circle of a screw's head, never into the groove beginning there.)
            let onward = |o: usize| self.edges.get(o).is_some_and(|x| Self::leaving(e, p).iter().any(|t1| Self::leaving(x, p).iter().any(|t2| t1.dot(*t2) < -0.9998)));
            if !self.into_other_kind && c != 0 && (onward(ei) || out[found..].iter().any(|&o| self.convexity(o) == c && onward(o))) {
                let at = out.split_off(found);
                out.extend(at.into_iter().filter(|&o| self.convexity(o) != -c));
            }
        }
        out
    }

    /// The ends of the convex edge `e` that none of `edges` goes on from: the edges there, the point and the way out.
    fn free_ends(&self, e: usize, edges: &[usize]) -> Vec<(Vec<usize>, (glam::DVec3, glam::DVec3))> {
        let Some(x) = self.edges.get(e).filter(|_| self.convexity(e) > 0) else { return Vec::new() };
        let end = |v: &k::Shape| {
            let at = self.vertex_edges.get(self.shape.index_of(v, ShapeType::Vertex)?)?;
            let p = v.vertex_point().ok()?;
            let at: Vec<usize> = at.iter().map(|&o| o as usize).collect();
            let free = at.iter().all(|o| *o == e || !edges.contains(o));
            let out = -*Self::leaving(x, p).first()?;
            free.then_some((at, (p, out)))
        };
        x.vertices().iter().filter_map(end).collect()
    }

    fn line_or_circle(&self, e: usize) -> bool {
        self.edges[e].edge_info().is_ok_and(|i| matches!(i.curve, k::Curve::Line { .. } | k::Curve::Circle { .. }))
    }

    /// Whether a round of `r` along the convex `edges` ends at a slight corner: it runs straight on past one turned into the
    /// part ([`super::blend_section::slight_corner`]), and at one turned out of it the next side, carried back, cuts it off
    /// ([`super::blend_section::side_carried_back`]; not where that side reaches past the edge into the round's next piece).
    fn ends_at_slight_corner(&self, edges: &[usize], r: f64) -> bool {
        use super::blend_section::{side_carried_back, slight_corner};
        let mut found = false;
        for &e in edges {
            for (at, end) in self.free_ends(e, edges) {
                if let Some((_, reach)) = side_carried_back(&self.edges, &at, &self.faces, &self.edge_faces, e, end, r) {
                    let whole = || edges.len() == 1 || self.edges[e].length().is_ok_and(|l| reach <= l);
                    if !(reach.is_finite() && whole() && edges.iter().all(|&o| self.line_or_circle(o))) {
                        return false;
                    }
                    found = true;
                }
                found |= slight_corner(&self.edges, &at, &self.faces, &self.edge_faces, e, end);
            }
        }
        found
    }
}

/// Without tangent propagation Parasolid runs a straight edge's blend out
/// onto a tangent neighbour, but refuses a curved edge that continues
/// tangentially into an edge left out on one of its faces (Onshape G7: one
/// top arc of a filleted corner, alone or with its straight neighbour). A
/// curved edge whose neighbour lies between other faces runs on (live 2227:
/// cf-surface-pattern's ellipse between its top and its nose), and with `rolls_on` a spline whose neighbour bends
/// into the part from its end (`rolls_on`: not a spline shorter than the round's radius `r` twice, whose round never came out,
/// nor one the round barely reaches past).
fn curved_edge_left_open(shape: &k::Shape, edges: &[usize], rolls_on: Option<f64>) -> bool {
    let Some(mut links) = TangentLinks::new(shape) else { return false };
    links.any_convexity = rolls_on.is_some();
    let rolls = |e: usize| rolls_on.is_some_and(|r| links.edges[e].length().is_ok_and(|l| l >= 2.0 * r) && links.round_clears_edge(e, r));
    edges.iter().any(|&e| {
        let straight = links.edges.get(e).and_then(|x| x.edge_info().ok()).is_some_and(|i| matches!(i.curve, k::Curve::Line { .. }));
        let left = links.neighbours(e).into_iter().filter(|&o| !edges.contains(&o) && links.share_a_face(e, o)).collect::<Vec<_>>();
        // (One such neighbour: the end tested is that one's.)
        !straight && !left.is_empty() && !(left.len() == 1 && rolls(e) && links.free_ends(e, edges).iter().any(|(at, end)| super::blend_section::spline_leaves_side(&links.edges, at, &links.faces, &links.edge_faces, e, *end)))
    })
}

/// Which way chains without tangent propagation end at a concave arc of a flat face (a bracket's side beside its inner
/// round): an arc picked without its neighbours rolls off the part at both ends, a line picked without the arc would run
/// on into the part, an error in live (fillet-l-corner-1224).
#[derive(PartialEq)]
enum AtConcaveArc {
    RollsOff,
    RunsIn,
}

/// The steps of work a round that rolls off at an arc may take (the largest one that came out took 6.5k).
const ROLL_OFF_WORK: u64 = 20_000;

fn at_concave_arc(shape: &k::Shape, edges: &[usize]) -> Option<AtConcaveArc> {
    let links = TangentLinks::new(shape)?;
    let info = |e: usize| links.edges.get(e).and_then(|x| x.edge_info().ok());
    // (Concave: the face lies outside the arc's circle.)
    let concave = |e: usize, o: usize| {
        let Some(i) = info(e) else { return false };
        let k::Curve::Circle { center, .. } = i.curve else { return false };
        let Ok(p) = links.edges[e].point_at(0.5 * (i.first_param + i.last_param)) else { return false };
        let out = p + (p - center) * 1e-3;
        let shared = links.edge_faces[e].iter().filter(|f| links.edge_faces[o].contains(f)).map(|&f| &links.faces[f as usize]);
        shared.into_iter().any(|f| f.is_planar() && f.contains_point(out, 1e-9).unwrap_or(false))
    };
    let line = |e: usize| info(e).is_some_and(|i| matches!(i.curve, k::Curve::Line { .. }));
    // (Rolling off as live's is known between planes and cylinders; along c2-config-parts-screws' cones it only failed.)
    let simple = |f: u32| matches!(links.faces[f as usize].face_surface(), Ok(k::Surface::Plane(_) | k::Surface::Cylinder { .. }));
    let mut found = None;
    for &e in edges.iter().filter(|&&e| links.convexity(e) > 0) {
        for o in links.neighbours(e).into_iter().filter(|o| !edges.contains(o) && links.share_a_face(e, *o)) {
            let end = if concave(e, o) { AtConcaveArc::RollsOff } else if line(e) && links.convexity(o) > 0 && concave(o, e) { AtConcaveArc::RunsIn } else { return None };
            if found.as_ref().is_some_and(|f| *f != end) {
                return None;
            }
            found = Some(end);
        }
    }
    found.filter(|end| *end == AtConcaveArc::RunsIn || edges.iter().all(|&e| links.edge_faces[e].iter().all(|&f| simple(f))))
}

/// The round corners left out between two picked straight edges: live rounds them too without tangent propagation, from
/// edges as from faces (fillet-gap-arc-1224). A half circle between two parallel edges stays out: their rounds run out
/// past it without meeting.
fn corners_between(shape: &k::Shape, edges: &[usize]) -> Vec<usize> {
    let Some(links) = TangentLinks::new(shape) else { return vec![] };
    let info = |e: usize| links.edges.get(e).and_then(|x| x.edge_info().ok());
    let picked_line = |e: usize| edges.contains(&e) && info(e).is_some_and(|i| matches!(i.curve, k::Curve::Line { .. }));
    let corner = |e: usize| {
        let Some(i) = info(e) else { return false };
        if !matches!(i.curve, k::Curve::Circle { .. }) {
            return false;
        }
        (i.last_param - i.first_param).abs() < std::f64::consts::PI - 1e-6
    };
    let left_out = (0..links.edges.len()).filter(|e| !edges.contains(e) && corner(*e));
    left_out.filter(|&e| links.neighbours(e).into_iter().filter(|&n| picked_line(n)).count() == 2).collect()
}

pub(super) fn blend_role(n: &Name) -> Role {
    Role::Blend(n.clone())
}

/// Onshape's message for a failed fillet/chamfer; the kernel reason goes to the log.
fn blend_failed(message: &str, e: impl std::fmt::Display) -> crate::regen::eval::FeatureError {
    log::debug!("{message} ({e})");
    crate::regen::eval::FeatureError::new(message)
}

/// Onshape's message for a failed fillet: one that would roll past the faces
/// it touches has its own (live "kern blend sweep" 2a).
fn fillet_failed(e: k::KernelError) -> crate::regen::eval::FeatureError {
    if e.to_string().contains("unfilleted edge overlapped") {
        return blend_failed("Unfilleted edge overlapped by fillet.", e);
    }
    blend_failed("Failed to fillet selections.", e)
}

/// Onshape's message for a failed chamfer: a chamfer wider than a face it
/// runs over has its own.
fn chamfer_failed(e: k::KernelError) -> crate::regen::eval::FeatureError {
    if e.to_string().contains("chamfer distance too large") {
        return blend_failed("Distance of chamfer on face too large.", e);
    }
    blend_failed("Failed to chamfer selections.", e)
}

/// Whether a fillet of `r` on a straight edge between two planar faces
/// reaches past either face (its setback wider than the face).
fn overflows(shape: &Shape, edges: &[usize], r: f64) -> bool {
    let (Ok(ef), faces, all) = (shape.edge_faces(), shape.faces(), shape.edges()) else { return false };
    edges.iter().any(|&e| {
        let (Some(edge), Some(fs)) = (all.get(e), ef.get(e)) else { return false };
        let Ok(info) = edge.edge_info() else { return false };
        if fs.len() != 2 || !matches!(info.curve, k::Curve::Line { .. }) {
            return false;
        }
        let ff = [&faces[fs[0] as usize], &faces[fs[1] as usize]];
        if !ff.iter().all(|f| matches!(f.face_surface(), Ok(k::Surface::Plane(_)))) {
            return false;
        }
        let d = (info.end - info.start).normalize_or_zero();
        let mid = (info.start + info.end) * 0.5;
        let (Ok(n0), Ok(n1)) = (ff[0].normal_at_point(mid), ff[1].normal_at_point(mid)) else { return false };
        let half = n0.normalize().dot(n1.normalize()).clamp(-1.0, 1.0).acos() / 2.0;
        let setback = r * half.tan();
        let line_dist = |q: DVec3| (q - info.start - d * (q - info.start).dot(d)).length();
        // (An edge's middle too: a half disc's only corners are its straight edge's ends.)
        let middles = |f: &k::Shape| f.edges().iter().filter_map(|e| e.edge_info().and_then(|i| e.point_at(0.5 * (i.first_param + i.last_param))).ok()).collect::<Vec<_>>();
        ff.iter().any(|f| f.vertices().iter().filter_map(|v| v.vertex_point().ok()).chain(middles(f)).map(line_dist).fold(0.0, f64::max) < setback * (1.0 - 1e-9))
    })
}

/// Whether a round of `r` on a circular edge rests on a planar face inside the circle smaller than the round: its contact
/// circle there would shrink past the centre (live ev1214-session-error-recovery: R15 on a 4 mm boss's top edge fails
/// "Radius of fillet on face too large."; a straight edge's overflow onto the next faces builds, R15 / R50 on a 10 mm
/// block edge).
fn round_too_large_on_face(shape: &Shape, edges: &[usize], r: f64) -> bool {
    let (Ok(ef), faces, all) = (shape.edge_faces(), shape.faces(), shape.edges()) else { return false };
    edges.iter().any(|&e| {
        let (Some(edge), Some(fs)) = (all.get(e), ef.get(e)) else { return false };
        let Ok(k::EdgeInfo { curve: k::Curve::Circle { center, radius, .. }, start, .. }) = edge.edge_info() else { return false };
        if r <= radius * (1.0 + 1e-9) {
            return false;
        }
        // The face holds a point just inside the circle (the disc side) and the circle is all its boundary: a boss's
        // top, not a plate whose outline rounds a corner with this arc (the round runs on along the outline there).
        let inside = start + (center - start) * 1e-3;
        let on_circle = |g: usize| {
            matches!(all.get(g).map(|s| s.edge_info()), Some(Ok(k::EdgeInfo { curve: k::Curve::Circle { center: c, radius: q, .. }, .. }))
                if c.distance(center) <= radius * 1e-6 && (q - radius).abs() <= radius * 1e-6)
        };
        fs.iter().any(|&f| {
            faces.get(f as usize).is_some_and(|fc| matches!(fc.face_surface(), Ok(k::Surface::Plane(_))) && fc.contains_point(inside, radius * 1e-6).unwrap_or(false))
                && ef.iter().enumerate().all(|(g, gf)| !gf.contains(&f) || on_circle(g))
        })
    })
}

/// A selected edge's setback on each of its two planar faces: (face, the
/// direction into it across the edge, the setback).
type Setbacks = [(u32, DVec3, f64); 2];

/// Where a round of a multi-edge selection runs past a face (see
/// [`round_overrun`]).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Overrun {
    /// Across the face to another selected edge: "End boundary intersects
    /// unfilleted edge." / "... unchamfered edge.".
    PastSelected,
    /// Past an edge that isn't selected: "Failed to fillet selections." /
    /// "Failed to chamfer selections.".
    PastUnselected,
}

/// Live's chamfer of edges that meet at corners (a face's whole rim, live core q-chamfer-top-face-1120: a 40 mm cube's top
/// face at d 20 builds, its strips meeting mid-face; at 20.5 it fails): two parallel straight selected edges of one
/// planar face whose distance strips overlap on it. (Edges that don't meet may overlap up to the face's width:
/// [`round_overrun`].)
fn meeting_strips_overlap(shape: &Shape, edges: &[usize], d: f64) -> bool {
    let (Ok(ef), Ok(ve), all, faces) = (shape.edge_faces(), shape.vertex_edges(), shape.edges(), shape.faces()) else { return false };
    let picked = |e: u32| edges.contains(&(e as usize));
    if !ve.iter().any(|es| es.iter().filter(|&&e| picked(e)).count() >= 2) {
        return false;
    }
    let line = |e: usize| match all.get(e).map(|s| s.edge_info()) {
        Some(Ok(i)) if matches!(i.curve, k::Curve::Line { .. }) => Some((i.start, i.end)),
        _ => None,
    };
    let lines: Vec<(usize, DVec3, DVec3)> = edges.iter().filter_map(|&e| line(e).map(|(a, z)| (e, a, z))).collect();
    // Two parallel edges of one planar face, side by side (not in line) and facing each other along a stretch, closer
    // than both setbacks.
    lines.iter().enumerate().any(|(i, &(e, a, az))| {
        let u = (az - a).normalize_or_zero();
        lines[i + 1..].iter().any(|&(f, b, bz)| {
            let shared = ef.get(e).zip(ef.get(f)).and_then(|(x, y)| x.iter().find(|g| y.contains(g)).copied());
            let planar = shared.is_some_and(|g| matches!(faces.get(g as usize).map(|f| f.face_surface()), Some(Ok(k::Surface::Plane(_)))));
            let across = ((b - a) - u * (b - a).dot(u)).length();
            let (t0, t1) = ((b - a).dot(u), (bz - a).dot(u));
            let facing = t0.max(t1).min((az - a).length()) - t0.min(t1).max(0.0) > 1e-9;
            planar && u.cross((bz - b).normalize_or_zero()).length() < 1e-9 && across > 1e-9 && facing && across < 2.0 * d - 1e-9
        })
    })
}

/// Equal chamfers OCCT can't build at once, built in pieces split at the picked edges' convex corners: there each
/// chamfer only cuts what the other keeps, so one after the other is the same solid, while a reflex corner's chamfers
/// run on into each other and stay in one piece (live asm-hand-drill-pinslot's Chamfer 1 on a rod's threaded end: the
/// thread's start line with the root arc, then the crest arc). Largest piece first; None if nothing splits or no reflex
/// corner joins two edges.
fn chamfer_by_convex_corners(shape: &Shape, edges: &[usize], d: f64) -> Option<k::OpResult> {
    let (ef, ve, all, faces, vertices) = (shape.edge_faces().ok()?, shape.vertex_edges().ok()?, shape.edges(), shape.faces(), shape.vertices());
    // The unit direction leaving `v` along edge `e`.
    let leaving = |e: usize, v: DVec3| -> Option<DVec3> {
        let (s, i) = (all.get(e)?, all.get(e)?.edge_info().ok()?);
        let (first, last) = (i.first_param, i.last_param);
        let near_first = (s.point_at(first).ok()? - v).length() < (s.point_at(last).ok()? - v).length();
        let step = (last - first) * (d * 0.5 / i.length).min(0.25);
        let q = s.point_at(if near_first { first + step } else { last - step }).ok()?;
        (q - v).try_normalize()
    };
    let convex = |a: usize, b: usize, v: DVec3| -> bool {
        let (Some(fa), Some(fb)) = (ef.get(a), ef.get(b)) else { return false };
        let (Some(ua), Some(ub)) = (leaving(a, v), leaving(b, v)) else { return false };
        let Some(bisector) = (ua + ub).try_normalize().filter(|_| ua.dot(ub) > -0.999) else { return false };
        // Convex where the bisector runs into the face both edges bound.
        fa.iter().copied().filter(|f| fb.contains(f)).any(|f| {
            let Some(face) = faces.get(f as usize) else { return false };
            face.project_point(v + bisector * d * 0.25).is_ok_and(|p| p.distance < d * 0.05 && face.contains_uv(p.u, p.v, 1e-9).unwrap_or(false))
        })
    };
    let mut piece: Vec<usize> = (0..edges.len()).collect();
    fn root(piece: &mut [usize], i: usize) -> usize {
        let mut r = i;
        while piece[r] != r {
            r = piece[r];
        }
        piece[i] = r;
        r
    }
    let mut splits = false;
    for (vi, es) in ve.iter().enumerate() {
        let picked: Vec<usize> = es.iter().filter_map(|&e| edges.iter().position(|&x| x == e as usize)).collect();
        let Some(v) = vertices.get(vi).and_then(|x| x.vertex_point().ok()) else { continue };
        for (n, &i) in picked.iter().enumerate() {
            for &j in &picked[n + 1..] {
                if convex(edges[i], edges[j], v) {
                    splits = true;
                    continue;
                }
                let (ri, rj) = (root(&mut piece, i), root(&mut piece, j));
                piece[ri] = rj;
            }
        }
    }
    if !splits {
        return None;
    }
    let mut pieces: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (i, &e) in edges.iter().enumerate() {
        let r = root(&mut piece, i);
        pieces.entry(r).or_default().push(e);
    }
    // (Only with a piece a reflex corner holds together, as the thread start's: edges that only meet at convex corners
    // OCCT chamfers at once where it can, and one by one they don't build either, 0.23 s for nothing on qa's
    // slow1151-pre.)
    if pieces.len() < 2 || pieces.values().all(|p| p.len() < 2) {
        return None;
    }
    let length = |p: &Vec<usize>| p.iter().filter_map(|&e| all.get(e)?.edge_info().ok()).map(|i| i.length).sum::<f64>();
    let mut pieces: Vec<Vec<usize>> = pieces.into_values().collect();
    pieces.sort_by(|a, b| length(b).total_cmp(&length(a)));
    let mut done: Option<k::OpResult> = None;
    for p in pieces {
        let (now, picks): (&Shape, Vec<u32>) = match &done {
            None => (shape, p.iter().map(|&e| e as u32).collect()),
            Some(r) => (&r.shape, p.iter().flat_map(|&e| r.history.modified(0, ShapeType::Edge, e as u32)).collect()),
        };
        let subs = now.edges();
        let picks: Vec<Shape> = picks.iter().filter_map(|&e| subs.get(e as usize).cloned()).collect();
        if picks.is_empty() {
            return None;
        }
        let next = k::chamfer_checked(now, &picks, k::ChamferSpec::Equal(d), &[]).ok()?;
        done = Some(match done {
            None => next,
            Some(r) => k::OpResult { history: r.history.then(&next.history), shape: next.shape },
        });
    }
    done
}

/// Live's "Overlapping chamfers." (c2-rings-loft's Chamfer 1 after the Ø20.5 -> 21.32 edit, live bool rings-shell-edit-1123:
/// Fillet 1's rounds cut each notch arc in two): two chains of the edges that don't touch but share a face, whose chamfers
/// built together take material neither takes alone. (At Ø20.5 they share a sliver, at Extrude 1 9.6 mm neither: both
/// build.) Rims of a plane and a cylinder and straight edges between planes have live's own rules (`rims`,
/// [`round_overrun`]). `together`: the body chamfered at all of them, with its history.
fn chains_overlap(shape: &Shape, edges: &[usize], shapes: &[Shape], spec: k::ChamferSpec, together: &k::OpResult) -> FResult<bool> {
    if edges.len() < 2 || shapes.len() != edges.len() {
        return Ok(false);
    }
    let (ef, ve) = (shape.edge_faces()?, shape.vertex_edges()?);
    // Chains: the edges that meet at vertices.
    let mut chain: Vec<usize> = (0..edges.len()).collect();
    let root = |chain: &mut Vec<usize>, mut i: usize| {
        while chain[i] != i {
            i = chain[i];
        }
        i
    };
    for es in &ve {
        let here: Vec<usize> = es.iter().filter_map(|&e| edges.iter().position(|&x| x == e as usize)).collect();
        for w in here.windows(2) {
            let (a, b) = (root(&mut chain, w[0]), root(&mut chain, w[1]));
            chain[a] = b;
        }
    }
    let mut chains: Vec<Vec<usize>> = Vec::new();
    let mut of = BTreeMap::new();
    for i in 0..edges.len() {
        let r = root(&mut chain, i);
        let k = *of.entry(r).or_insert_with(|| {
            chains.push(Vec::new());
            chains.len() - 1
        });
        chains[k].push(i);
    }
    if chains.len() < 2 {
        return Ok(false);
    }
    let faces = shape.faces();
    let planar = |f: u32| matches!(faces.get(f as usize).map(|f| f.face_surface()), Some(Ok(k::Surface::Plane(_))));
    let straight = |c: &[usize]| c.iter().all(|&i| matches!(shapes[i].edge_info().map(|x| x.curve), Ok(k::Curve::Line { .. })) && ef.get(edges[i]).is_some_and(|f| f.iter().all(|&g| planar(g))));
    let ruled = |c: &[usize]| straight(c) || super::blend_section::rims(shape, &c.iter().map(|&i| edges[i]).collect::<Vec<_>>()).is_some();
    let on = |c: &[usize]| -> BTreeSet<u32> { c.iter().flat_map(|&i| ef.get(edges[i]).cloned().unwrap_or_default()).collect() };
    // (A chamfer lies within d of its edges but where it ends, along the faces at its chain's ends (c2-rings-loft's
    // notch pieces reach 7 d across Fillet 1's rounds): chains whose boxes of those stand more than 2 d apart can't
    // meet. bracket03-mattie's Chamfer 1 built 18 trial chamfers, 100 -> 600 ms.)
    let k::ChamferSpec::Equal(d) = spec else { return Ok(false) };
    let reach = |c: &[usize]| -> Option<(DVec3, DVec3)> {
        let mine: BTreeSet<usize> = c.iter().map(|&i| edges[i]).collect();
        let along = on(c);
        let ends: BTreeSet<u32> = ve
            .iter()
            .filter(|es| es.iter().filter(|&&e| mine.contains(&(e as usize))).count() == 1)
            .flat_map(|es| es.iter().flat_map(|&e| ef.get(e as usize).cloned().unwrap_or_default()))
            .filter(|f| !along.contains(f))
            .collect();
        let boxes = c.iter().map(|&i| shapes[i].bounding_box(false).ok()).chain(ends.iter().map(|&f| faces.get(f as usize).and_then(|f| f.bounding_box(false).ok())));
        boxes.into_iter().try_fold((DVec3::INFINITY, DVec3::NEG_INFINITY), |(lo, hi), b| b.map(|b| (lo.min(b.min), hi.max(b.max)))).map(|(lo, hi)| (lo - DVec3::splat(d * 1.01), hi + DVec3::splat(d * 1.01)))
    };
    let boxes: Vec<Option<(DVec3, DVec3)>> = chains.iter().map(|c| reach(c)).collect();
    let apart = |a: usize, b: usize| matches!((boxes[a], boxes[b]), (Some((la, ha)), Some((lb, hb))) if la.cmpgt(hb).any() || lb.cmpgt(ha).any());
    // Chamfers that take more together meet there: chains whose faces in `together` neither share an edge nor end
    // within 8 d of each other on a face along neither chain (c2-rings-loft's notch pieces end 3.9-6 d apart across
    // Fillet 1's round) are left alone (bracket03-mattie's Chamfer 1: 12 d apart, 6 trial chamfers, ~40 -> ~90 ms).
    // A chain without faces in its history is tried.
    let made: Vec<BTreeSet<u32>> = chains
        .iter()
        .map(|c| c.iter().flat_map(|&i| together.history.generated(0, ShapeType::Edge, edges[i] as u32)).filter(|&(kind, _)| kind == ShapeType::Face).map(|(_, f)| f).collect())
        .collect();
    let rims_of = together.shape.edge_faces()?;
    let beside = |c: usize| -> BTreeSet<u32> { rims_of.iter().filter(|fs| fs.iter().any(|f| made[c].contains(f))).flatten().copied().collect() };
    let along = |g: u32, a: usize, b: usize| {
        together.history.of_output(ShapeType::Face, g).any(|r| r.input_kind == ShapeType::Face && matches!(r.relation, k::Relation::Modified | k::Relation::Kept) && (on(&chains[a]).contains(&r.input_index) || on(&chains[b]).contains(&r.input_index)))
    };
    let all = together.shape.edges();
    // The box of chain `c`'s chamfer faces' edges on face `g`.
    let ends_on = |c: usize, g: u32| -> Option<(DVec3, DVec3)> {
        let boxes = rims_of.iter().enumerate().filter(|(_, fs)| fs.contains(&g) && fs.iter().any(|f| made[c].contains(f))).map(|(e, _)| all.get(e).and_then(|x| x.bounding_box(false).ok()));
        boxes.into_iter().try_fold((DVec3::INFINITY, DVec3::NEG_INFINITY), |(lo, hi), b| b.map(|b| (lo.min(b.min), hi.max(b.max))))
    };
    let near = |g: u32, a: usize, b: usize| match (ends_on(a, g), ends_on(b, g)) {
        (Some((la, ha)), Some((lb, hb))) => (la - hb).max(lb - ha).max(DVec3::ZERO).length() < 8.0 * d,
        _ => true,
    };
    let meet = |a: usize, b: usize| {
        made[a].is_empty() || made[b].is_empty() || beside(a).intersection(&beside(b)).any(|&g| made[a].contains(&g) || made[b].contains(&g) || (!along(g, a, b) && near(g, a, b)))
    };
    let pairs: Vec<(usize, usize)> = (0..chains.len())
        .flat_map(|a| (a + 1..chains.len()).map(move |b| (a, b)))
        .filter(|&(a, b)| !((ruled(&chains[a]) && ruled(&chains[b])) || on(&chains[a]).is_disjoint(&on(&chains[b])) || apart(a, b) || !meet(a, b)))
        .collect();
    if pairs.is_empty() {
        return Ok(false);
    }
    // (Volumes only now: stef-radijator's chamfers took 25 -> 129 ms on two volumes no pair needed.)
    let v0 = shape.volume()?;
    // The material each chain's chamfer takes alone, and each pair's (with two chains, `together`'s), built in parallel.
    let mut jobs: Vec<Vec<usize>> = pairs.iter().flat_map(|&(a, b)| [a, b]).collect::<BTreeSet<_>>().into_iter().map(|c| chains[c].clone()).collect();
    let singles = jobs.len();
    if chains.len() > 2 {
        jobs.extend(pairs.iter().map(|&(a, b)| [chains[a].clone(), chains[b].clone()].concat()));
    }
    let (legacy, stop) = (k::kernel_legacy(), k::stop_state());
    let removed: Vec<Option<f64>> = {
        use rayon::prelude::*;
        jobs.par_iter()
            .map(|picked| {
                k::with_stop_state(stop, || {
                    k::with_kernel_legacy(legacy.clone(), || {
                        let s: Vec<Shape> = picked.iter().map(|&i| shapes[i].clone()).collect();
                        k::chamfer_checked(shape, &s, spec, &[]).ok().and_then(|r| r.shape.volume().ok()).map(|v| v0 - v)
                    })
                })
            })
            .collect()
    };
    let alone = |c: usize| jobs[..singles].iter().position(|j| *j == chains[c]).and_then(|i| removed[i]);
    for (n, &(a, b)) in pairs.iter().enumerate() {
        let (Some(ra), Some(rb)) = (alone(a), alone(b)) else { continue };
        let both = if chains.len() == 2 { together.shape.volume().ok().map(|t| v0 - t) } else { removed[singles + n] };
        let Some(both) = both else { continue };
        if both - (ra + rb) > (1e-3 * ra.min(rb)).max(1e-12) {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Live's rule for rounds and chamfers of two or more edges (behaviours
/// "spec: kernel FILLET-OVERSIZE-OK chamfer cases and fillet thresholds",
/// request 1516 / 1587): a selected straight edge between planar faces that
/// shares a face with another selected edge may set back on each of its faces
/// at most that face's width (to the parallel edge across it); one step
/// beyond, the feature fails and the part stays as it was. Rounds that only
/// overlap each other are fine; a single edge rolls over any face, and so do
/// edges whose rounds or chamfers stay clear of each other (12 mm on both 40 mm
/// edges of a 60 x 40 x 10 block). `amount(i,
/// t)`: the setback of the selection's edge `i` on a face, `t` the tangent of
/// half the angle between the faces' normals (a fillet's r·t, a chamfer's d).
fn round_overrun(shape: &Shape, edges: &[usize], amount: &dyn Fn(usize, f64) -> f64) -> Option<Overrun> {
    if edges.len() < 2 {
        return None;
    }
    let (Ok(ef), faces, all) = (shape.edge_faces(), shape.faces(), shape.edges()) else { return None };
    // Edges that meet (the 4 top edges R12, live F2) fail otherwise: "Failed
    // to fillet selections.", from the kernel.
    // (By the vertices' edges: comparing every two edges' vertices was 80 k kernel calls for big-plate's 400 edges.)
    let Ok(ve) = shape.vertex_edges() else { return None };
    let mut picks = vec![0usize; all.len()];
    for &e in edges {
        if let Some(n) = picks.get_mut(e) {
            *n += 1;
        }
    }
    let shared = |es: &Vec<u32>| {
        let mut es = es.clone();
        es.sort_unstable();
        es.dedup();
        es.iter().map(|&e| picks.get(e as usize).copied().unwrap_or(0)).sum::<usize>() >= 2
    };
    if ve.iter().any(shared) {
        return None;
    }
    let mut face_edges = vec![Vec::new(); faces.len()];
    for (e, fs) in ef.iter().enumerate() {
        for &f in fs {
            if let Some(l) = face_edges.get_mut(f as usize) {
                l.push(e);
            }
        }
    }
    let line = |e: usize| match all.get(e).map(|s| s.edge_info()) {
        Some(Ok(i)) if matches!(i.curve, k::Curve::Line { .. }) => Some((i.start, i.end)),
        _ => None,
    };
    let plane = |f: u32| matches!(faces.get(f as usize).map(|f| f.face_surface()), Some(Ok(k::Surface::Plane(_))));
    // Convex edges only.
    let setbacks = |i: usize, e: usize| -> Option<Setbacks> {
        let (a, b) = line(e)?;
        let fs = ef.get(e)?;
        if fs.len() != 2 || !plane(fs[0]) || !plane(fs[1]) {
            return None;
        }
        let d = (b - a).normalize_or_zero();
        let mid = (a + b) * 0.5;
        let n = [faces[fs[0] as usize].normal_at_point(mid).ok()?.normalize(), faces[fs[1] as usize].normal_at_point(mid).ok()?.normalize()];
        let setback = amount(i, (n[0].dot(n[1]).clamp(-1.0, 1.0).acos() / 2.0).tan());
        let mut out = [(0, DVec3::ZERO, 0.0); 2];
        for k in 0..2 {
            // Into the face: the side its vertices are on.
            let w = n[k].cross(d).normalize_or_zero();
            let reach = |w: DVec3| faces[fs[k] as usize].vertices().iter().filter_map(|v| v.vertex_point().ok()).map(|p| (p - a).dot(w)).fold(0.0, f64::max);
            let w = if reach(w) >= reach(-w) { w } else { -w };
            // Convex: the face runs away from the other face's outside.
            if w.dot(n[1 - k]) > -1e-9 {
                return None;
            }
            out[k] = (fs[k], w, setback);
        }
        Some(out)
    };
    let selected: Vec<(usize, Setbacks)> = edges.iter().enumerate().filter_map(|(i, &e)| Some((e, setbacks(i, e)?))).collect();
    let largest = selected.iter().flat_map(|(_, s)| s.iter().map(|x| x.2)).fold(0.0, f64::max);
    let tol = 1e-9 * (1.0 + largest);
    // Whether an edge's strips clear those of every other selected edge on its faces.
    let apart = |e: usize, sides: &Setbacks| {
        let (a, _) = line(e).unwrap_or_default();
        sides.iter().all(|&(f, w, setback)| {
            face_edges.get(f as usize).into_iter().flatten().filter(|&&o| o != e && edges.contains(&o)).all(|&o| {
                let Some((_, other)) = selected.iter().find(|(x, _)| *x == o) else { return false };
                let (Some((p, q)), Some(&(_, v, run))) = (line(o), other.iter().find(|s| s.0 == f)) else { return false };
                [p, q, p + v * run, q + v * run].iter().all(|c| (*c - a).dot(w) >= setback - tol)
            })
        })
    };
    let (mut past_selected, mut past_unselected) = (false, false);
    for (e, sides) in &selected {
        // With another selected edge on one of its faces.
        if !sides.iter().any(|&(f, _, _)| face_edges.get(f as usize).is_some_and(|l| l.iter().any(|o| o != e && edges.contains(o)))) {
            continue;
        }
        let (a, b) = line(*e).unwrap_or_default();
        let d = (b - a).normalize_or_zero();
        for &(f, w, setback) in sides {
            for &o in face_edges.get(f as usize).into_iter().flatten() {
                let Some((p, q)) = line(o) else { continue };
                // Parallel, across the face, beside this edge all along it (an L-shaped face's shorter edge across
                // is run past: c2-saw-table-frame-weldment's Chamfer 1, 7.874 mm through a 3.175 mm angle leg).
                let width = (p - a).dot(w);
                let (s0, s1) = ((p - a).dot(d), (q - a).dot(d));
                if o == *e || (q - p).normalize_or_zero().dot(d).abs() < 1.0 - 1e-9 || width <= tol || s0.min(s1) > tol || s0.max(s1) < (b - a).length() - tol {
                    continue;
                }
                if setback > width + tol {
                    if edges.contains(&o) {
                        past_selected = true;
                    } else if !apart(*e, sides) {
                        past_unselected = true;
                    }
                }
            }
        }
    }
    if past_selected {
        Some(Overrun::PastSelected)
    } else if past_unselected {
        Some(Overrun::PastUnselected)
    } else {
        None
    }
}

/// A round of a straight convex edge between planar faces, in its cross-section: the edge's start and direction, its
/// length, the ball centre's offset from the edge, the faces' outward normals and the radius.
struct Round {
    a: DVec3,
    d: DVec3,
    len: f64,
    centre: DVec3,
    n: [DVec3; 2],
    r: f64,
}

impl Round {
    /// The cross-section point `q` (from the ball centre) as `x·n0 + y·n1`.
    fn along_normals(&self, q: DVec3) -> (f64, f64) {
        let g = self.n[0].dot(self.n[1]);
        let (u, v) = (q.dot(self.n[0]), q.dot(self.n[1]));
        ((u - g * v) / (1.0 - g * g), (v - g * u) / (1.0 - g * g))
    }

    /// Whether `p` is cut off by the round, `tol` inside its bounds: beside the edge, between the edge and the ball's
    /// tangent lines and outside the ball.
    fn removes(&self, p: DVec3, tol: f64) -> bool {
        let s = (p - self.a).dot(self.d);
        let q = p - self.a - self.d * s - self.centre;
        let (x, y) = self.along_normals(q);
        s > tol && s < self.len - tol && x > tol && y > tol && q.length() > self.r + tol && self.n.iter().all(|n| (p - self.a).dot(*n) < -tol)
    }

    /// The box of the corner the round cuts off.
    fn bounds(&self) -> (DVec3, DVec3) {
        let section = [DVec3::ZERO, self.centre, self.centre + self.n[0] * self.r, self.centre + self.n[1] * self.r];
        let corners = section.iter().flat_map(|&o| [self.a + o, self.a + self.d * self.len + o]);
        corners.fold((DVec3::splat(f64::MAX), DVec3::splat(f64::MIN)), |(lo, hi), p| (lo.min(p), hi.max(p)))
    }
}

/// Live's FILLET_OVERLAP "Overlapping fillets." (live core mirror-top-pinch-1201: on a 20 mm high plate, R20 on a back
/// bottom edge and a right top edge, which cross at the unfilleted corner between them): rounds of two selected
/// straight edges that aren't parallel, don't meet and aren't joined by a selected edge, cutting into each other.
/// (Parallel rounds that overlap are intersected, behaviours FILLET-OVERSIZE-OK.)
fn crossing_rounds_overlap(shape: &Shape, edges: &[usize], radius_of: &dyn Fn(usize) -> f64) -> bool {
    if edges.len() < 2 {
        return false;
    }
    let (Ok(ef), Ok(ve), faces, all) = (shape.edge_faces(), shape.vertex_edges(), shape.faces(), shape.edges()) else { return false };
    let mut ends = vec![Vec::new(); all.len()];
    for (v, es) in ve.iter().enumerate() {
        for &e in es {
            if let Some(l) = ends.get_mut(e as usize) {
                l.push(v);
            }
        }
    }
    let round = |i: usize, e: usize| -> Option<Round> {
        let info = all.get(e)?.edge_info().ok()?;
        let k::Curve::Line { .. } = info.curve else { return None };
        let fs = ef.get(e)?;
        if fs.len() != 2 || !fs.iter().all(|&f| matches!(faces.get(f as usize).map(|f| f.face_surface()), Some(Ok(k::Surface::Plane(_))))) {
            return None;
        }
        let (a, len) = (info.start, (info.end - info.start).length());
        let d = (info.end - a).normalize_or_zero();
        let mid = a + d * (len / 2.0);
        let n = [faces[fs[0] as usize].normal_at_point(mid).ok()?.normalize(), faces[fs[1] as usize].normal_at_point(mid).ok()?.normalize()];
        let g = n[0].dot(n[1]);
        // Convex: each face runs away from the other face's outside.
        let inward = |k: usize| {
            let w = n[k].cross(d).normalize_or_zero();
            let reach = |w: DVec3| faces[fs[k] as usize].vertices().iter().filter_map(|v| v.vertex_point().ok()).map(|p| (p - a).dot(w)).fold(0.0, f64::max);
            if reach(w) >= reach(-w) { w } else { -w }
        };
        if len < 1e-9 || g.abs() > 1.0 - 1e-9 || (0..2).any(|k| inward(k).dot(n[1 - k]) > -1e-9) {
            return None;
        }
        let r = radius_of(i);
        Some(Round { a, d, len, centre: -(n[0] + n[1]) * (r / (1.0 + g)), n, r })
    };
    let rounds: Vec<(usize, Round)> = edges.iter().enumerate().filter_map(|(i, &e)| Some((e, round(i, e)?))).collect();
    let joined = |e: usize, f: usize| {
        let (ve, vf) = (&ends[e], &ends[f]);
        ve.iter().any(|v| vf.contains(v)) || edges.iter().any(|&g| g != e && g != f && ends[g].iter().any(|v| ve.contains(v)) && ends[g].iter().any(|v| vf.contains(v)))
    };
    rounds.iter().enumerate().any(|(i, (e, ra))| {
        rounds[i + 1..].iter().any(|(f, rb)| {
            if ra.d.dot(rb.d).abs() > 1.0 - 1e-9 || joined(*e, *f) {
                return false;
            }
            let tol = 1e-6 * (ra.r + rb.r);
            let ((alo, ahi), (blo, bhi)) = (ra.bounds(), rb.bounds());
            let (lo, hi) = (alo.max(blo), ahi.min(bhi));
            if (hi - lo).min_element() <= tol {
                return false;
            }
            // Points of A's cut-off corner where the boxes meet (a grid over that stretch and the cross-section), any
            // one cut off by B too.
            let box_s = [lo.x, hi.x].into_iter().flat_map(|x| [lo.y, hi.y].map(|y| (x, y))).flat_map(|(x, y)| [lo.z, hi.z].map(|z| (DVec3::new(x, y, z) - ra.a).dot(ra.d)));
            let (s0, s1) = box_s.fold((f64::MAX, f64::MIN), |(a, b), s| (a.min(s), b.max(s)));
            let (s0, s1) = (s0.max(0.0), s1.min(ra.len));
            const N: usize = 24;
            (0..=N).any(|si| {
                let s = s0 + (s1 - s0) * si as f64 / N as f64;
                (1..N).any(|xi| {
                    (1..N).any(|yi| {
                        let p = ra.a + ra.d * s + ra.centre + ra.n[0] * (ra.r * xi as f64 / N as f64) + ra.n[1] * (ra.r * yi as f64 / N as f64);
                        ra.removes(p, tol) && rb.removes(p, tol)
                    })
                })
            })
        })
    })
}

/// A fillet's partial bounds (std fillet.fs: the end offset is measured from the chain's end), if Partial is on.
fn partial_of(ev: &EvalCtx) -> FResult<Option<super::blend_section::Partial>> {
    use super::blend_section::{Bound, Partial};
    if !ev.bool("isPartial") {
        return Ok(None);
    }
    let bound = |ev: &EvalCtx, ty: &str, frac: &str, off: &str, ent: &str, second: bool| -> FResult<Bound> {
        Ok(match ev.enum_(ty) {
            "OFFSET" if second => Bound::OffsetFromEnd(ev.length(off)?),
            "OFFSET" => Bound::Offset(ev.length(off)?),
            "ENTITY" => {
                let r = ev.query(ent).first().ok_or_else(|| crate::regen::eval::FeatureError::new("Select an entity for the partial fillet end type."))?;
                // A vertex or mate connector's point; a plane (datum or planar face) where the chain crosses it; another
                // face's centroid.
                if let Some(p) = ev.resolve_vertex_point(r) {
                    Bound::Point(p)
                } else if let Some(pl) = ev.resolve_plane(r) {
                    Bound::Plane(pl.origin, pl.normal)
                } else {
                    let p = ev.resolve_faces(std::slice::from_ref(r)).first().and_then(|&(b, f)| ev.ctx.bodies[b].shape.sub_shape(ShapeType::Face, f).ok()?.centroid().ok());
                    Bound::Point(p.ok_or_else(|| crate::regen::eval::FeatureError::new("Select an entity for the partial fillet end type."))?)
                }
            }
            _ => Bound::Fraction(ev.real(frac)?),
        })
    };
    let first = bound(ev, "startPartialType", "partialFirstEdgeTotalParameter", "startPartialOffset", "startPartialEntity", false)?;
    let second = if ev.bool("secondBound") { Some(bound(ev, "endPartialType", "partialSecondEdgeTotalParameter", "endPartialOffset", "endPartialEntity", true)?) } else { None };
    Ok(Some(Partial { first, second, opposite: ev.bool("partialOppositeParameter"), from_edge: None }))
}

/// A kernel's failure reaching the user as Onshape's `message` (qa compat 11-19: c2-surf-workshop-knifehandle's Fillet 2
/// read "Geometry operation failed: invalid input: arc through 3 points failed (collinear points?)").
fn in_onshape_words(r: FResult<()>, message: &str) -> FResult<()> {
    r.map_err(|e| if e.message.starts_with(crate::regen::eval::KERNEL_FAILURE) { blend_failed(message, e.message) } else { e })
}

/// How a try at the fillet goes about its picks.
#[derive(Clone, Copy)]
struct FilletTry {
    /// Bosses may be built apart from the other picks.
    bosses_apart: bool,
    /// Picked faces' edges run on along their tangent edges ([`picked_faces_chain`]).
    faces_run_on: bool,
}

/// What a try did of what it may.
#[derive(Default)]
struct FilletDid {
    bosses_apart: bool,
    faces_run_on: bool,
}

pub fn fillet(ev: &mut EvalCtx) -> FResult<()> {
    ev.flush_aliases();
    let picked = picked_edges(ev);
    let before = ev.ctx.clone();
    let once = |ev: &mut EvalCtx, how: FilletTry| {
        let mut did = FilletDid::default();
        let done = fillet_in(ev, how, &mut did).and_then(|()| closes_up(ev, &before));
        super::blend_section::forget_loop_tools();
        (in_onshape_words(done, "Failed to fillet selections."), did)
    };
    let again = |ev: &mut EvalCtx, how: FilletTry| {
        ev.ctx = before.clone();
        ev.error_refs.clear();
        once(ev, how)
    };
    // (Bosses built apart from the other picks, and those fail: all of them together on the part as it was.)
    let tried = |ev: &mut EvalCtx, faces_run_on: bool, first: bool| {
        let how = FilletTry { bosses_apart: true, faces_run_on };
        let (r, did) = if first { once(ev, how) } else { again(ev, how) };
        if r.is_err() && did.bosses_apart {
            let (r, whole) = again(ev, FilletTry { bosses_apart: false, ..how });
            return (r, whole.faces_run_on);
        }
        (r, did.faces_run_on)
    };
    let (mut r, ran_on) = tried(ev, true, true);
    // Where the edges picked faces run on to can't be rounded, the faces' own edges alone (c2-duct-multipart's face at
    // 1 mm); the first try's error where those fail too.
    if r.is_err() && ran_on {
        let (failed, refs) = (ev.ctx.clone(), ev.error_refs.clone());
        if tried(ev, false, false).0.is_ok() && !picks_left_sharp(ev, &before, &picked) {
            r = Ok(());
        } else {
            (ev.ctx, ev.error_refs) = (failed, refs);
        }
    }
    // Studios saved before ScopeRule 24 test smooth picks alone again after any failure, on the part as the round left it.
    if let Err(e) = &mut r
        && crate::regen::std_route::legacy_smooth_picks()
        && sharp_and_smooth_picks(ev, ev.query("entities")).1
    {
        e.message = "Could not fillet smooth edges.".into();
        e.faulty.clear();
        e.faulty_items.clear();
        ev.error_refs.clear();
        return r;
    }
    if let Err(e) = &mut r
        && e.message == "Failed to fillet selections."
    {
        attempted_round(ev);
        // Its picked edges that fail (live errors-1123 too-big: an edge's entry red, a picked face's not); a blamed
        // edge's field is at fault too (live er391-fail-edit-fix s3; not for a face, feat19-fillet-too-big-face).
        let edges = ev.query("entities").iter().filter(|r| matches!(r, crate::reference::Reference::Edge(_))).cloned().collect();
        ev.error_refs = blamed_at_regen(edges);
        if !ev.error_refs.is_empty() {
            e.faulty = vec!["entities"];
        }
    }
    if r.is_ok() {
        ev.ctx.rounded_edges.extend(picked);
    }
    r
}

/// The size of the fillet's round: its radius, or what stands for it.
fn round_size(ev: &EvalCtx) -> Option<f64> {
    let r = match () {
        _ if ev.is("blendControlType", "WIDTH") => ev.length("width").map(|w| w / std::f64::consts::SQRT_2),
        _ if ev.is("crossSection", "CONIC") || ev.is("crossSection", "CURVATURE") => ev.length("nonCircularRadius"),
        _ => ev.length("radius"),
    };
    r.ok().filter(|&r| r > 0.0)
}

/// Fails where a stretch of the round is missing from a body the fillet changed
/// ([`stretch_missing`](super::blend_section::stretch_missing)).
fn closes_up(ev: &EvalCtx, before: &crate::regen::context::Context) -> FResult<()> {
    let Some(r) = round_size(ev) else { return Ok(()) };
    // (No read of the bodies it leaves alone: a change of theirs doesn't run the fillet again.)
    for body in ev.ctx.bodies.untracked() {
        let was = before.bodies.untracked().iter().find(|b| b.id == body.id).map(|b| &b.shape);
        if was.is_some_and(|w| w.is_same(&body.shape)) {
            continue;
        }
        if super::blend_section::stretch_missing(was, &body.shape, r) {
            return Err(blend_failed("Failed to fillet selections.", "an edge of the round ends short of its corner"));
        }
    }
    Ok(())
}

/// Whether an edge `picked`, turning by 0.1 degrees or more, is still there as it was (a lofted blade's side on its foot:
/// the round of the edge between them, 1.8 degrees, lost in the cut).
fn picks_left_sharp(ev: &EvalCtx, before: &crate::regen::context::Context, picked: &[(crate::reference::FeatureId, Name)]) -> bool {
    before.bodies.untracked().iter().any(|was| {
        let edges: Vec<usize> = (0..was.edges.len()).filter(|&i| picked.iter().any(|(_, n)| *n == was.edges[i])).collect();
        let Some(now) = ev.ctx.bodies.untracked().iter().find(|b| !edges.is_empty() && b.id == was.id) else { return false };
        let Some(links) = TangentLinks::new(&was.shape) else { return false };
        let sharp = edges.into_iter().filter(|&e| links.convexity(e) != 0 && links.turn(e).is_some_and(|t| t >= 0.1f64.to_radians()));
        super::blend_section::left_sharp(&was.shape, &now.shape, &sharp.filter_map(|e| links.edges.get(e).cloned()).collect::<Vec<_>>())
    })
}

/// The edges to round in pick order ([`crate::regen::context::Context::rounded_edges`]).
fn picked_edges(ev: &EvalCtx) -> Vec<(crate::reference::FeatureId, Name)> {
    let of = |r| ev.resolve_edges(std::slice::from_ref(r)).into_iter().filter_map(|(bi, ei)| Some((ev.feature, ev.ctx.bodies.get(bi)?.edges.get(ei)?.clone())));
    ev.query("entities").iter().flat_map(of).collect()
}

/// The picks a failed blend blames at regeneration: a lone pick (live errors-1123 too big: its entry red), none of
/// several (live mistakes-1125: a block's 12 edges at R12, each alone builds). Never a rerun per pick to find the
/// ones that fail alone: regeneration doesn't pay for blame (c2-impeller-loft's failed Fillet took 52 s, not 1.1).
fn blamed_at_regen(picks: Vec<crate::reference::Reference>) -> Vec<crate::reference::Reference> {
    if picks.len() == 1 { picks } else { Vec::new() }
}

/// A fillet that fails shows the round it tried (live errors-1123, too big and a concave corner): each edge's ball strip
/// along its whole length, in lit magenta with magenta edges, among the model.
fn attempted_round(ev: &mut EvalCtx) {
    use glam::DVec2;
    use rayon::prelude::*;
    const MAGENTA: [u8; 3] = [255, 0, 255];
    const ARC: usize = 12;
    let Some(r) = round_size(ev) else { return };
    let refs = ev.query("entities");
    let mut mesh = crate::display::MeshBuffers::default();
    let legacy = k::kernel_legacy();
    for (bi, edges) in by_body(sharp_and_smooth_picks(ev, refs).0) {
        let Some(body) = ev.ctx.bodies.get(bi) else { continue };
        let (Ok(ef), all, faces) = (body.shape.edge_faces(), body.shape.edges(), body.shape.faces()) else { continue };
        let rings_of = |e: usize| -> Option<Vec<Vec<(DVec3, DVec3)>>> {
            let (edge, &[fa, fb]) = (all.get(e)?, ef.get(e)?.as_slice()) else { return None };
            let info = edge.edge_info().ok().filter(|i| !i.degenerated)?;
            let side = if crate::select::edge_convexity(body, e, fa as usize, fb as usize) >= 0 { 1.0 } else { -1.0 };
            let stations = if matches!(info.curve, k::Curve::Line { .. }) { 2 } else { 32 };
            let mut rings: Vec<Vec<(DVec3, DVec3)>> = Vec::new();
            // (Each foot from the one before: a projection onto the face for each took 0.3 s at c2-impeller-loft's Fillet 43.)
            let mut feet = [None::<DVec2>; 2];
            let mut normal = |f: u32, p: DVec3, side: usize| -> Option<DVec3> {
                let face = &faces[f as usize];
                let near = feet[side].and_then(|uv| face.surface_foot_near(p, uv).ok().flatten()).filter(|x| x.distance < 1e-5);
                let foot = near.or_else(|| face.project_point(p).ok())?;
                feet[side] = Some(DVec2::new(foot.u, foot.v));
                Some(face.normal_at_uv(foot.u, foot.v).ok()?.normalize_or_zero())
            };
            for i in 0..stations {
                let t = info.first_param + (info.last_param - info.first_param) * i as f64 / (stations - 1) as f64;
                let Ok(p) = edge.point_at(t) else { continue };
                let (Some(n0), Some(n1)) = (normal(fa, p, 0), normal(fb, p, 1)) else { continue };
                let d = 1.0 + n0.dot(n1);
                if d < 1e-6 {
                    continue;
                }
                // The ball touching both faces' tangent planes: in the material at a convex edge, outside at a concave.
                let c = p - (n0 + n1) * (side * r / d);
                let (v0, v1) = (n0 * side * r, n1 * side * r);
                let turn = (v0.dot(v1) / (r * r)).clamp(-1.0, 1.0).acos();
                if turn < 1e-6 {
                    continue;
                }
                rings.push(
                    (0..=ARC)
                        .map(|k| {
                            let u = k as f64 / ARC as f64;
                            let q = (v0 * ((1.0 - u) * turn).sin() + v1 * (u * turn).sin()) / turn.sin();
                            (c + q, q * (side / r))
                        })
                        .collect(),
                );
            }
            (rings.len() > 1).then_some(rings)
        };
        let rounds: Vec<_> = edges.par_iter().map(|&e| k::with_kernel_legacy(legacy.clone(), || rings_of(e))).collect();
        for rings in rounds.into_iter().flatten() {
            let f32s = |v: DVec3| v.as_vec3().to_array();
            let base = mesh.positions.len() as u32;
            for ring in &rings {
                for &(q, n) in ring {
                    mesh.positions.push(f32s(q));
                    mesh.normals.push(f32s(n));
                }
            }
            let first = mesh.indices.len() as u32;
            let w = (ARC + 1) as u32;
            for i in 0..rings.len() as u32 - 1 {
                for k in 0..ARC as u32 {
                    let (a, b) = (base + i * w + k, base + (i + 1) * w + k);
                    mesh.indices.extend([a, b, b + 1, a, b + 1, a + 1]);
                }
            }
            mesh.face_ranges.push((first, mesh.indices.len() as u32 - first));
            let end = rings.len() - 1;
            mesh.edges.extend([0, end].map(|i| rings[i].iter().map(|&(q, _)| f32s(q)).collect()));
            mesh.edges.extend([0, ARC].map(|k| rings.iter().map(|ring| f32s(ring[k].0)).collect()));
        }
    }
    if !mesh.indices.is_empty() {
        ev.debug.colored.push(crate::display::ColoredDebug::Solid(std::sync::Arc::new(mesh), MAGENTA));
    }
}

fn fillet_in(ev: &mut EvalCtx, how: FilletTry, did: &mut FilletDid) -> FResult<()> {
    if ev.is("filletType", "FULL_ROUND") {
        // A round that fails on its faces blames all three fields (live ev1212-fillet-full-round-undo-redo s80-83: the
        // block's top face to round between its sides turns First side face, Second side face and Faces to round red).
        return full_round(ev).map_err(|e| match e.faulty.is_empty() && !e.warning && !e.message.starts_with("Cannot use faces") {
            true => crate::regen::eval::FeatureError { faulty: vec!["side1Face", "side2Face", "centerFaces"], ..e },
            false => e,
        });
    }
    let refs = ev.query("entities");
    if refs.is_empty() {
        return crate::regen::eval::err_at(&["entities"], "Select edges or faces to fillet.");
    }
    // Smooth edges alone, whatever else is wrong: live hm1215-fillet-a s146, a Fillet on Fillet 1's tangent edge reads
    // "Could not fillet smooth edges." with its field ok. Tested before the round, not after it fails on a part it
    // already changed (cli-suppress-stall Fillet 9: two sharp picks of four read as smooth ones).
    // Studios saved before (ScopeRule 24) test them after the radius, and round smooth picks with sharp ones.
    let legacy = crate::regen::std_route::legacy_smooth_picks();
    let faces_only = refs.iter().all(|r| matches!(r, crate::reference::Reference::Face(_)));
    let (sharp, smooth_only) = sharp_and_smooth_picks(ev, refs);
    if smooth_only && !legacy {
        return Err(crate::regen::eval::FeatureError::new("Could not fillet smooth edges."));
    }
    // Smooth picks among sharp ones are left out up front, not after a failure (live fillet-smooth-mix-1217: a smooth
    // edge with the block's back edge at 25 mm, or with the front edge at 4.5 mm without propagation, builds as the
    // other edge alone; a retry doubled failing fillets' time on c2-impeller-loft).
    let circular = !ev.is("crossSection", "CONIC") && !ev.is("crossSection", "CURVATURE");
    let width = ev.is("blendControlType", "WIDTH");
    let radius = if width {
        ev.length("width")? / std::f64::consts::SQRT_2
    } else if circular {
        ev.length("radius")?
    } else {
        ev.length("nonCircularRadius")?
    };
    if radius <= 0.0 {
        return crate::regen::eval::err_at(&[if width { "width" } else if circular { "radius" } else { "nonCircularRadius" }], "Error regenerating: a parameter is out of range.");
    }
    if ev.bool("isVariable") && !width && variable_fillet(ev, radius)? {
        return Ok(());
    }
    // Sections OCCT can't build (conic, curvature, asymmetric, partial) go to booleans.
    let special = {
        use super::blend_section::{BlendSpec, Section};
        let asym = !width && ev.bool("isAsymmetric");
        let partial = if !width { partial_of(ev)? } else { None };
        if !circular || asym || partial.is_some() {
            let (mut r1, mut r2) = (radius, if asym { ev.length("otherRadius")? } else { radius });
            if asym && ev.bool("flipAsymmetric") {
                std::mem::swap(&mut r1, &mut r2);
            }
            let section = if circular {
                Section::Circular
            } else if ev.is("crossSection", "CURVATURE") {
                Section::Curvature(ev.real("magnitude")?)
            } else {
                Section::Conic(ev.real("rho")?)
            };
            Some(BlendSpec { section, r1, r2, width: width.then_some(radius * std::f64::consts::SQRT_2), partial, run_on: !ev.bool("tangentPropagation"), cliff: false, sides: None, overflow: false, reference: None, over_rounds: false })
        } else {
            None
        }
    };
    if smooth_only && legacy {
        return Err(crate::regen::eval::FeatureError::new("Could not fillet smooth edges."));
    }
    let groups = by_body(sharp);
    // Live (qa5 DER13): edges that are all gone read like an empty field.
    if groups.is_empty() {
        return crate::regen::eval::err_at(&["entities"], "Select edges or faces to fillet.");
    }
    let touched: Vec<usize> = groups.keys().copied().collect();
    // (A surface's round leaves a surface: c2-surf-workshop-mutualtrim's Fillet 1.)
    let sheets: Vec<usize> = touched.iter().copied().filter(|&bi| ev.ctx.bodies.get(bi).is_some_and(|b| b.shape.count(ShapeType::Solid) == 0)).collect();
    // Each part's picks, and whether its chain stops at slivers: where that chain fails, the part again with the chain
    // run on over them (asm-scissor-lift bdddaf's Fillet 5 and fed22d's Fillet 2, as live).
    let mut work: Vec<(usize, Vec<usize>, bool)> = groups.into_iter().map(|(bi, edges)| (bi, edges, true)).collect();
    while let Some((bi, edges, cut_slivers)) = work.pop() {
        let body = ev.ctx.bodies[bi].clone();
        let propagate = ev.bool("tangentPropagation");
        // Picked faces alone run on over their edges' faces only; with edges picked too, everywhere (learning-center-michael's
        // Fillet 2: seven edges and a cap face, as live).
        // A chain that stops where the convexity changes (fillet_chain), the faces round its ends run on to trim the
        // round, where it is a plane's concave arc round a cylinder (asm-isaac-ball's Fillet 2, as live); else the
        // tangent chain as it runs (scissor-lift's fed22d Fillet 2 fails as the shorter one).
        if propagate && !faces_only && !width && special.is_none() && cut_slivers {
            let mut short = fillet_chain(&body.shape, &edges);
            short.extend(edges.iter().filter(|&&e| !short.contains(&e)).copied().collect::<Vec<_>>());
            short.sort_unstable();
            // (Running on over folds: the arc's ends meet the rounds' edges tangent and folded back.)
            if runs_on(&body.shape, &short, false)
                && !curved_edge_left_open(&body.shape, &short, None)
                && super::blend_section::stopped_concave_arc_round(ev, bi, &short, radius).unwrap_or(false)
            {
                continue;
            }
        }
        let picked = edges.clone();
        let biggest = special.as_ref().map_or(radius, |s| s.r1.max(s.r2));
        let mut chain = match (propagate, faces_only) {
            (true, false) => tangent_chain(&body.shape, &edges, cut_slivers),
            (true, true) if how.faces_run_on => {
                let chain = picked_faces_chain(&body.shape, &edges, cut_slivers);
                did.faces_run_on |= chain.iter().any(|e| !edges.contains(e));
                chain
            }
            (true, true) => edges.clone(),
            (false, _) if width || special.as_ref().is_some_and(|s| s.partial.is_some()) => edges.clone(),
            (false, _) => [edges.clone(), corners_between(&body.shape, &edges)].concat(),
        };
        chain.extend(edges.iter().filter(|&&e| !chain.contains(&e)).copied().collect::<Vec<_>>());
        chain.sort_unstable();
        // The selection stops where its edges run on tangentially into edges left out.
        let stops = runs_on(&body.shape, &chain, cut_slivers);
        // Live 1796: Width control takes one unbranched chain of edges per part (open or closed); a corner of three
        // edges, two separate edges or a box's 12 fail.
        if width && !single_chain(&body.shape, &chain) {
            return err("Edges must form single chain per part.");
        }
        let unpropagated = |r: f64| super::blend_section::BlendSpec { section: super::blend_section::Section::Circular, r1: r, r2: r, width: None, partial: None, run_on: true, cliff: false, sides: None, overflow: false, reference: None, over_rounds: false };
        let arc_end = if stops && !propagate && !width && special.is_none() { at_concave_arc(&body.shape, &chain) } else { None };
        match arc_end {
            Some(AtConcaveArc::RollsOff) => {
                let spec = super::blend_section::BlendSpec { over_rounds: true, ..unpropagated(radius) };
                super::blend_section::with_tools_work(ROLL_OFF_WORK, || super::blend_section::section_blend(ev, bi, &chain, &spec))?;
                continue;
            }
            Some(AtConcaveArc::RunsIn) => return err("Failed to fillet selections."),
            None => {}
        }
        if stops && curved_edge_left_open(&body.shape, &chain, Some(biggest)) {
            return err("Adjoining edge not filleted.");
        }
        if round_too_large_on_face(&body.shape, &chain, biggest) {
            return err("Radius of fillet on face too large.");
        }
        if let Some(spec) = &special {
            let partial = spec.partial.map(|p| super::blend_section::Partial { from_edge: edges.first().copied(), ..p });
            let spec = super::blend_section::BlendSpec { partial, ..spec.clone() };
            let edges = chain;
            if let Some(p) = &spec.partial {
                super::blend_section::check_partial(&body.shape, &edges, p)?;
            }
            if spec.partial.is_none() && propagate && !faces_only && concave_first(ev, bi, &edges, &spec, MixedCorners::Picked)? == Some(true) {
                continue;
            }
            super::blend_section::section_blend(ev, bi, &edges, &spec)?;
            continue;
        }
        if !width && faces_only && super::step_under::round_over_steps(ev, bi, &picked, radius).unwrap_or(false) {
            continue;
        }
        // Allow edge overflow off and a ball wider than a straight edge's
        // planar face: it rests on the face's far edge (live oracle_p1 F7).
        if special.is_none() && !width && !ev.bool("allowEdgeOverflow") && overflows(&body.shape, &edges, radius) {
            let spec = super::blend_section::BlendSpec { cliff: true, ..unpropagated(radius) };
            super::blend_section::section_blend(ev, bi, &edges, &spec)?;
            continue;
        }
        // Beside a boss's wall the side is tangent to: the round stops at that wall, where OCCT's runs on into the boss.
        if !width && !super::wall_touch::touched_walls(&body.shape, &chain).is_empty() && super::blend_section::section_blend(ev, bi, &chain, &unpropagated(radius)).is_ok() {
            continue;
        }
        if stops {
            // OCCT always runs a fillet on along tangent edges; Onshape stops at the
            // selection (the blend runs straight on into the tangent neighbour).
            if !width && super::blend_section::run_on_rim_blend(ev, bi, &chain, radius)? {
                continue;
            }
            if !width && super::blend_section::tight_corners_blend(ev, bi, &chain, radius)? {
                continue;
            }
            super::blend_section::section_blend(ev, bi, &chain, &unpropagated(radius))?;
            continue;
        }
        // (OCCT runs on round a slight corner too, where live runs the round straight on, with Tangent propagation as well.)
        // (Not with many rounds: c2-loft-paths-guides' chain of 13 took 11 s more to fail. Along a spline only once OCCT's
        // round is made: its two splines took 1 s more to fail, a circle beside its lofts 0.3 s.)
        let links = TangentLinks::new(&body.shape).filter(|_| !width && chain.len() <= super::blend_section::MANY_LOFTS);
        // (As good as smooth to live at 0.05 degrees, rounded from 0.3 on: before a way of building it that would.)
        if links.as_ref().is_some_and(|l| l.as_good_as_smooth(&chain)) {
            return Err(crate::regen::eval::FeatureError::new("Could not fillet smooth edges."));
        }
        let runs_on = links.as_ref().is_some_and(|l| l.ends_at_slight_corner(&chain, radius));
        let along_spline = runs_on && links.is_some_and(|l| !chain.iter().all(|&e| l.line_or_circle(e) && l.edge_faces[e].iter().all(|&f| super::blend_section::plain_face(&l.faces[f as usize]))));
        if runs_on && !along_spline && super::blend_section::section_blend(ev, bi, &chain, &unpropagated(radius)).is_ok() {
            continue;
        }
        let edges = chain;
        let shapes: Vec<k::Shape> = edges.iter().filter_map(|e| body.shape.sub_shape(ShapeType::Edge, *e).ok()).collect();
        let t0 = std::time::Instant::now();
        // Checked: a valid solid or an error, also where OCCT needs help (blends consuming a face).
        // Width = chord between the tangent points: 2 R sin(φ/2), φ the angle
        // between the faces' normals (R = W / √2 on a square edge).
        let radii: Vec<f64> = if ev.is("blendControlType", "WIDTH") {
            let w = radius * std::f64::consts::SQRT_2;
            let ef = body.shape.edge_faces()?;
            let faces = body.shape.faces();
            edges
                .iter()
                .map(|&e| {
                    let phi = (|| {
                        let edge = body.shape.sub_shape(ShapeType::Edge, e).ok()?;
                        let info = edge.edge_info().ok()?;
                        let m = edge.point_at((info.first_param + info.last_param) / 2.0).ok()?;
                        let fs = ef.get(e)?;
                        let (a, b) = (faces.get(*fs.first()? as usize)?, faces.get(*fs.get(1)? as usize)?);
                        let (na, nb) = (a.normal_at_point(m).ok()?, b.normal_at_point(m).ok()?);
                        Some(na.normalize().dot(nb.normalize()).clamp(-1.0, 1.0).acos())
                    })()
                    .unwrap_or(std::f64::consts::FRAC_PI_2);
                    if phi > 1e-6 { w / (2.0 * (phi / 2.0).sin()) } else { radius }
                })
                .collect()
        } else {
            vec![radius]
        };
        let radius_of = |i: usize| radii.get(i).or(radii.first()).copied().unwrap_or(0.0);
        match round_overrun(&body.shape, &edges, &|i, t| radius_of(i) * t) {
            Some(Overrun::PastSelected) => return err("End boundary intersects unfilleted edge."),
            Some(Overrun::PastUnselected) => return err("Failed to fillet selections."),
            None => {}
        }
        if crossing_rounds_overlap(&body.shape, &edges, &radius_of) {
            return err("Overlapping fillets.");
        }
        // A face's whole rim whose rounds run on past every side, overflow on: the rounds meeting in ridges, as live's.
        let sizes: Vec<f64> = (0..edges.len()).map(radius_of).collect();
        if ev.bool("allowEdgeOverflow") && super::blend_section::face_rim_overflow_blend(ev, bi, &edges, &sizes, super::blend_section::RimBlend::Round).unwrap_or(false) {
            continue;
        }
        // Concave loops whose round runs past a sharp edge of a face, overflow on: trimmed by the face past it, as live's.
        if ev.bool("allowEdgeOverflow") && !width && special.is_none() && radii.len() == 1 && matches!(super::blend_section::foot_overflow_blend(ev, bi, &edges, radius), Ok(true)) {
            continue;
        }
        // One whose round runs past such an edge, overflow off: the ball rolls over that edge, as live's.
        if !ev.bool("allowEdgeOverflow") && !width && special.is_none() && radii.len() == 1 && matches!(super::blend_section::foot_over_edge_blend(ev, bi, &edges, radius), Ok(true)) {
            continue;
        }
        // Boss rims whose wall is shorter than the round, overflow off: the ball rolls over the wall's far edge.
        if !ev.bool("allowEdgeOverflow") && super::blend_section::cliff_rim_blend(ev, bi, &edges, &radii)? {
            continue;
        }
        // Boss bases whose wall is shorter than the round, overflow off: the ball rolls on the plane over the wall's far rim.
        if !ev.bool("allowEdgeOverflow") && !width && matches!(super::blend_section::cliff_boss_blend(ev, bi, &edges, &radii), Ok(true)) {
            continue;
        }
        // (Picked with other edges: those next, on the part with the bosses' rounds.)
        if !ev.bool("allowEdgeOverflow")
            && !width
            && how.bosses_apart
            && let Ok(Some(others)) = super::blend_section::cliff_bosses_first(ev, bi, &edges, radius, |shape, rest| ring_rims(shape, rest, radius))
        {
            did.bosses_apart = true;
            if !others.is_empty() {
                work.push((bi, others, cut_slivers));
            }
            continue;
        }
        // A tube's round whose ball would touch it past its end: over the end's rim, as live's.
        if !ev.bool("allowEdgeOverflow") && !width && super::blend_section::cliff_end_round(ev, bi, &edges, radius)? {
            continue;
        }
        // Whole circles between faces of revolution about them, a torus or sphere among them: exact toroidal rounds.
        use super::blend_section::Coaxial;
        let over_edge = match if width { Coaxial::No } else { super::blend_section::coaxial_round(ev, bi, &edges, radius)? } {
            Coaxial::Built => continue,
            Coaxial::OverEdge => true,
            Coaxial::No => false,
        };
        // Rims whose rounds run off their plane or into each other: each round trimmed by what it meets, as live's.
        use super::blend_section::{RimBlend, ring_blend, rims, rims_overflow};
        let rims = rims(&body.shape, &edges);
        let overflow = rims.as_ref().is_some_and(|r| rims_overflow(r, &body.shape, &radii, RimBlend::Round));
        if overflow && rims.as_ref().is_some_and(|r| ring_blend(ev, bi, r, &edges, &radii, RimBlend::Round).is_ok()) {
            continue;
        }
        // noshape's blend takes some of the edge groups but not all (knob-jason's Fillet 1: arcs it rounds exactly,
        // hole rims on cones it doesn't): those first, OCCT's for the rest on that result, each named in turn.
        if let Some((first, rest)) = rust_groups(&body.shape, &shapes, &radii)
            && let Ok(r1) = k::fillet_checked(&body.shape, &first.0, &first.1)
            && let Some(rest_edges) = rest.0.iter().map(|e| r1.shape.edges().into_iter().find(|x| x.is_same(e))).collect::<Option<Vec<_>>>()
            && let Ok(r2) = k::fillet_checked(&r1.shape, &rest_edges, &rest.1)
        {
            let names1 = ev.name_result(&[&body.shape_names()], &r1.history, &r1.shape, &BTreeMap::new(), Some(&blend_role));
            let names2 = ev.name_result(&[&crate::regen::eval::names_for(&r1.shape, names1)], &r2.history, &r2.shape, &BTreeMap::new(), Some(&blend_role));
            let (shape, names2) = with_canals(r2.shape, names2, width, radius);
            ev.replace_body(bi, shape, names2);
            continue;
        }
        // A V corner's faces built directly where every edge pairs into one (live's 39 faces, no Boolean), before the
        // cliff check (its probes 0.6 of c2-impeller-loft's Fillet 29).
        let v_corner = !width && super::blend_section::v_corner_ahead(&body.shape, &edges);
        if v_corner && super::blend_section::v_corners_blend(ev, bi, &edges, radius).is_ok() {
            continue;
        }
        // Curved edges whose ball is wider than a face, overflow off: the fallbacks below before OCCT, which never
        // makes that round (c2-impeller-loft's Fillet 4: OCCT's failed try 0.4 of its 1.5 s).
        let cliff_first = !width && !ev.bool("allowEdgeOverflow") && (propagate || edges.len() > 1) && super::blend_section::cliff_ahead(&body.shape, &edges, radius);
        if cliff_first {
            if !overflow && rims.as_ref().is_some_and(|r| ring_blend(ev, bi, r, &edges, &radii, RimBlend::Round).is_ok()) {
                continue;
            }
            if super::blend_section::section_blend(ev, bi, &edges, &super::blend_section::BlendSpec { cliff: true, ..unpropagated(radius) }).is_ok() {
                continue;
            }
        }
        // Straight edges with overflow on have sections to fall back on: OCCT tried once without its slower retries
        // first (c2-hunting-knife's Fillet 2: the scaled retry 105 of OCCT's 118 ms, building a bad solid again).
        let lines_overflow = !width && ev.bool("allowEdgeOverflow") && all_lines(&shapes);
        // The third edge of a corner of two rounds: a ball that wide has no place at their mitre.
        if !width && super::third_corner::third_corner_blend(ev, bi, &edges, radius).unwrap_or(false) {
            continue;
        }
        // (Before OCCT, whose round of such a run can be valid and 8% short.)
        if !width && super::blend_section::concave_run_blend(ev, bi, &edges, radius).unwrap_or(false) {
            continue;
        }
        // Concave and convex picks meeting at a square corner whose third edge isn't picked: live's torus, where OCCT leaves
        // a B-spline patch (fillet-l-corner-1224).
        let square_corners = if width || edges.len() < 2 { None } else { concave_first(ev, bi, &edges, &unpropagated(radius), MixedCorners::ThirdUnpickedSquare).unwrap_or(None) };
        if square_corners == Some(true) {
            continue;
        }
        // A V corner OCCT never rounds: rolling balls first, as after its failed try (c2-impeller-loft's Fillet 29: that
        // try 0.5 of its 1.06 s).
        if v_corner && super::blend_section::rolling_ball_blend_any(ev, bi, &edges, radius, None).is_ok() {
            continue;
        }
        // (A round OCCT leaves in several faces is built as rolling balls below: OCCT's as built, not finished.)
        // (On the supports carried on past the chain's free ends where they are B-splines, OCCT's on the body as it is
        // where that fails.)
        let extended = if width { None } else { extended_supports(&body.shape, &edges, radius) };
        let on = |shape: &k::Shape| {
            let shapes: Vec<k::Shape> = edges.iter().filter_map(|e| shape.sub_shape(ShapeType::Edge, *e).ok()).collect();
            if width { k::fillet_checked(shape, &shapes, &radii) } else { k::with_blend_split_raw(|| k::fillet_checked(shape, &shapes, &radii)) }
        };
        let on_extended = std::cell::Cell::new(false);
        // (Its overflow check made only if every fallback below fails too.)
        let occt = || {
            k::with_fillet_overflow_deferred(|| match extended.as_ref().map(on) {
                Some(Ok(r)) => {
                    on_extended.set(true);
                    Ok(r)
                }
                // (Out of work on the supports carried on: on the body's own as well, cli-suppress-segv's Fillet 5.)
                Some(Err(e)) if e.to_string().contains("out of work") => Err(e),
                _ => {
                    on_extended.set(false);
                    on(&body.shape)
                }
            })
        };
        // (A round OCCT may leave in several faces: its rolling balls' tools made meanwhile on another thread, kept only
        // if it does; c2-hunting-knife's Fillet 5 waited 5 ms on OCCT's try first.)
        let ahead = !width && !lines_overflow && !over_edge && edges.len() > 1;
        let (first, mut made) = if ahead {
            let (shape, chain, legacy) = (&body.shape, &edges, k::kernel_legacy());
            let stop = std::sync::atomic::AtomicBool::new(false);
            let mut balls = None;
            // A rayon job, not a thread of its own: the tools use rayon, and a rayon worker waiting on a thread of its
            // own while every worker did so never got them done (macOS CI's 3 cores, assemblies' Part Studios side by
            // side, 11-19); a waiting worker runs the job itself.
            let first = rayon::in_place_scope(|s| {
                let (stop, balls) = (&stop, &mut balls);
                s.spawn(move |_| {
                    let tools = || k::with_kernel_legacy(legacy, || super::blend_section::rolling_ball_tools(shape, chain, radius, stop));
                    *balls = std::panic::catch_unwind(std::panic::AssertUnwindSafe(tools)).ok();
                });
                let first = occt();
                // (Not needed: given up at its next ball or loft.)
                if !first.as_ref().is_ok_and(split_blends) {
                    stop.store(true, std::sync::atomic::Ordering::Relaxed);
                }
                first
            });
            (first, balls)
        } else {
            (if lines_overflow { k::without_blend_retries(occt) } else { occt() }, None)
        };
        // (For the rolling balls below, which hold a round to its faces where overflow is off.)
        let reuse = first.is_err() && ev.bool("allowEdgeOverflow") && made.as_ref().is_some_and(|m| m.done(edges.len()));
        let first = match first {
            Err(_) if lines_overflow && !propagate && edges.len() == 1 && super::blend_section::section_blend(ev, bi, &edges, &unpropagated(radius)).is_ok() => continue,
            Err(_) if lines_overflow && super::blend_section::section_blend(ev, bi, &edges, &super::blend_section::BlendSpec { overflow: true, ..unpropagated(radius) }).is_ok() => continue,
            Err(_) if lines_overflow => occt(),
            other => other,
        };
        let own_kind = || if propagate && !faces_only && !width { concave_part(&body.shape, &picked, &edges) } else { None };
        let concave_only = first.as_ref().err().and_then(|_| own_kind());
        let res = match first {
            Ok(r) => r,
            // Without propagation a single straight edge whose ball fits its faces
            // can still be filleted by booleans (F3: R4 after R2/R3 stopped at their edges).
            Err(_) if !propagate && edges.len() == 1 && super::blend_section::section_blend(ev, bi, &edges, &unpropagated(radius)).is_ok() => continue,
            Err(_) if !cliff_first && !overflow && rims.as_ref().is_some_and(|r| ring_blend(ev, bi, r, &edges, &radii, RimBlend::Round).is_ok()) => continue,
            // Overflow off: a ball wider than a face along a curved edge rests on the face's far edge, as sections (live
            // c2-impeller-loft's Fillet 4: r 5 on a 4 mm flange's curved rim, OCCT's fillet fails).
            Err(_) if !cliff_first && !width && !ev.bool("allowEdgeOverflow") && super::blend_section::section_blend(ev, bi, &edges, &super::blend_section::BlendSpec { cliff: true, ..unpropagated(radius) }).is_ok() => continue,
            // Concave lines whose round runs off their ends over other faces, overflow on: run on, trimmed by those
            // faces extended (c2-hunting-knife's Fillet 2, where OCCT's patch over the grind face leaves a bad solid).
            Err(_) if !width && ev.bool("allowEdgeOverflow") && all_lines(&shapes) && super::blend_section::section_blend(ev, bi, &edges, &super::blend_section::BlendSpec { overflow: true, ..unpropagated(radius) }).is_ok() => continue,
            // Convex edges running smoothly into a boss's concave foot arc: OCCT's round at the part's own scale, its two
            // corner patches (which make it invalid) replaced by live's canals (Infento's 1dc32b Fillet 2).
            Err(_) if !width && foot_canals(ev, bi, &edges, radius).unwrap_or(false) => continue,
            // Concave picks whose chain runs on into convex edges: their own part of it alone.
            Err(e) if concave_only.is_some() => {
                let own = concave_only.as_deref().unwrap_or_default();
                super::blend_section::rolling_ball_blend_any(ev, bi, own, radius, None).map_err(|_| fillet_failed(e))?;
                continue;
            }
            // A chain OCCT can't end where its free ends run into a wall: rolling balls, run on and trimmed by the faces
            // they meet there (asm-welding-config's Fillet 5: a plate's outline whose ends run under a tube's rim). (The
            // tools made beside OCCT's try, where all were done when it failed.) (Not again at a V corner, tried before OCCT:
            // c2-impeller-loft's Fillet Flansch zum Stroemungskanal, 100 ms twice.)
            // A chain turning from convex to concave: the concave edges' balls too, their tools added (asm-scissor-lift's
            // Studio 9cbb0e Fillet 2).
            Err(_) if !width && !v_corner && super::blend_section::rolling_ball_blend_any(ev, bi, &edges, radius, made.take().filter(|_| reuse)).is_ok() => continue,
            // A wall thinning to a zero-angle cusp between a convex and a concave pick: the concave rounds first, on the
            // wall raised past the plate (asm-scissor-lift's Studio 9cbb0e Fillet 18).
            Err(_) if !width && super::cusp_blend::cusp_wall_round(ev, bi, &edges, radius).unwrap_or(false) => continue,
            // Concave and convex picks meeting at a corner whose third edge isn't picked.
            Err(_) if !width && square_corners.is_none() && concave_first(ev, bi, &edges, &unpropagated(radius), MixedCorners::ThirdUnpicked).is_ok_and(|r| r == Some(true)) => continue,
            Err(_) if !width && ev.bool("allowEdgeOverflow") && edges.len() > 1 && rounded_apart(ev, bi, &edges, radius, &unpropagated(radius)).unwrap_or(false) => continue,
            Err(_) if cut_slivers && propagate && !faces_only && tangent_chain(&body.shape, &picked, false) != edges => {
                work.push((bi, picked, false));
                continue;
            }
            Err(_) if k::fillet_deferred_overflows() => return Err(fillet_failed(k::KernelError::OperationFailed("fillet failed: unfilleted edge overlapped by fillet".into()))),
            Err(e) => return Err(fillet_failed(e)),
        };
        if along_spline && super::blend_section::section_blend(ev, bi, &edges, &unpropagated(radius)).is_ok() {
            continue;
        }
        // OCCT's round of an edge in several faces (a tip's pinched at its apex, a corner's split where it runs past the
        // chain's end): rolling balls, one face per edge as live's (c2-hunting-knife's Fillet 3).
        // (Not where a ball rolls over an edge on its way round: several faces in live too.)
        // (Nor one capped at the end of an edge beside a cone where the ball rolls on: live RAIL-EDGE-FILLET-SMALL.)
        // (An arc's round and a line's meeting at a corner in a mitre: OCCT cuts too much there, 0.026 of 19.585 mm3 on a bar
        // with round ends.)
        let split = split_blends(&res) || (!width && mitred_beside_arc(&body.shape, &edges));
        let res = if !width && !over_edge && (split || capped_beside_cone(&body.shape, &edges, &res)) {
            let ahead = made.take();
            let rolled = if split {
                super::blend_section::rolling_ball_blend(ev, bi, &edges, radius, ahead)
            } else if let Some(own) = own_kind() {
                super::blend_section::rolling_ball_blend_any(ev, bi, &own, radius, None)
            } else {
                super::blend_section::rolled_off_blend(ev, bi, &edges, radius)
            };
            match rolled {
                Ok(()) => continue,
                Err(e) => {
                    if std::env::var_os("NOSHAPE_BLEND_DEBUG").is_some() {
                        eprintln!("rolling balls declined: {}", e.message);
                    }
                    // OCCT's then, finished: built again only where it came back as built (a fallback's or a finished
                    // result is already the blend's: pipeflange-steven's Fillet 2 was built twice, 133 -> 510 ms).
                    if !k::blend_raw_returned() {
                        res
                    } else if let Some(x) = extended.as_ref().filter(|_| on_extended.get()) {
                        let es: Vec<k::Shape> = edges.iter().filter_map(|e| x.sub_shape(ShapeType::Edge, *e).ok()).collect();
                        k::fillet_checked(x, &es, &radii).map_err(fillet_failed)?
                    } else {
                        k::fillet_checked(&body.shape, &shapes, &radii).map_err(fillet_failed)?
                    }
                }
            }
        } else {
            res
        };
        // (OCCT leaves out one of two edges in line on different faces; live refuses them. A seam or a smooth edge stays.)
        if !width && super::blend_section::left_sharp(&body.shape, &res.shape, &sharp_edges(&body.shape, &edges)) {
            let shallow = shallow_edges(&body.shape, &edges);
            let others = sharp_edges(&body.shape, &edges.iter().copied().filter(|e| !shallow.iter().any(|(s, _)| s == e)).collect::<Vec<_>>());
            if shallow.is_empty() || super::blend_section::left_sharp(&body.shape, &res.shape, &others) {
                return err("Failed to fillet selections.");
            }
            let turned: Vec<usize> = shallow.iter().map(|(e, _)| *e).collect();
            if let Some(rest) = shallow_first(ev, bi, &edges, &turned, &unpropagated(radius))? {
                work.push((bi, rest, false));
                continue;
            }
            // (A round of a turn this small lies within the kernel's own precision of the edge it takes off. Not where the
            // others' rounds don't meet at it: 0.05 mm3 off at 1 degree and 1 mm, with an Ok.)
            if res.shape.max_edge_tolerance() > 0.01 * radius || shallow.iter().any(|(_, turn)| radius * turn * turn / 8.0 > 1e-7) {
                return err("Failed to fillet selections.");
            }
        }
        // (Through a thin wall into the hollow behind it: cut, so the hollow opens.)
        if super::thin_wall::reaches_through(&body.shape, &res, &edges, sizes.iter().copied().fold(radius, f64::max))? {
            if sizes.iter().any(|r| (r - sizes[0]).abs() > 1e-9) {
                return err("Failed to fillet selections.");
            }
            super::blend_section::section_blend(ev, bi, &edges, &unpropagated(sizes[0])).map_err(|e| blend_failed("Failed to fillet selections.", e.message))?;
            continue;
        }
        let t1 = std::time::Instant::now();
        let names = body.shape_names();
        let face_names = ev.name_result(&[&names], &res.history, &res.shape, &BTreeMap::new(), Some(&blend_role));
        let (shape, face_names) = match merged_blends(&res) {
            Some(un) => {
                let merged = ev.name_result(&[&crate::regen::eval::names_for(&res.shape, face_names)], &un.history, &un.shape, &BTreeMap::new(), None);
                // (The merged blend's edge pieces joined too: isaac-ball 3c5c58's full rounds across a strip, one half
                // cylinder whose edge on the tilted plane stayed two arcs.)
                match joined_edges(&un) {
                    Some(j) => {
                        let named = ev.name_result(&[&crate::regen::eval::names_for(&un.shape, merged)], &j.history, &j.shape, &BTreeMap::new(), None);
                        (j.shape, named)
                    }
                    None => (un.shape, merged),
                }
            }
            None => match joined_edges(&res) {
                Some(j) => {
                    let named = ev.name_result(&[&crate::regen::eval::names_for(&res.shape, face_names)], &j.history, &j.shape, &BTreeMap::new(), None);
                    (j.shape, named)
                }
                None => (res.shape, face_names),
            },
        };
        let (shape, face_names) = with_canals(shape, face_names, width, radius);
        let t2 = std::time::Instant::now();
        ev.replace_body(bi, shape, face_names);
        log::debug!("fillet: kernel {:?}, naming {:?}, body {:?} (history records {})", t1 - t0, t2 - t1, t2.elapsed(), res.history.records.len());
    }
    // Never an empty body: a round far larger than its part can take every face, which live fails.
    if touched.iter().any(|&bi| ev.ctx.bodies.get(bi).is_some_and(|b| (b.shape.count(ShapeType::Solid) == 0 && !sheets.contains(&bi)) || b.shape.count(ShapeType::Face) == 0)) {
        return err("Failed to fillet selections.");
    }
    Ok(())
}

/// A round run into a tube it rounds onto: OCCT's corner patches as live's canals (asm-suspension's Lower Control Arm
/// Fillet 3), where they come out valid.
fn with_canals(shape: Shape, names: Vec<Name>, width: bool, radius: f64) -> (Shape, Vec<Name>) {
    match if width { Ok(None) } else { super::blend_section::canal_corners(&shape, &names, radius) } {
        Ok(Some(spliced)) => spliced,
        _ => (shape, names),
    }
}

/// OCCT's unchecked round of `edges` with [`super::blend_section::canal_corners`] where a convex edge of them runs smoothly
/// into a concave one; false where none does or no valid part comes out.
fn foot_canals(ev: &mut EvalCtx, bi: usize, edges: &[usize], radius: f64) -> FResult<bool> {
    let body = &ev.ctx.bodies[bi];
    let Some(links) = TangentLinks::new(&body.shape) else { return Ok(false) };
    let folded = |a: usize, b: usize| {
        let (Some(a), Some(b)) = (links.edges.get(a), links.edges.get(b)) else { return false };
        let ends = b.vertices();
        a.vertices().iter().filter(|v| ends.iter().any(|w| w.is_same(v))).filter_map(|v| v.vertex_point().ok()).any(|p| TangentLinks::leaving(a, p).iter().any(|t| TangentLinks::leaving(b, p).iter().any(|u| t.dot(*u) > 0.9998)))
    };
    if !edges.iter().any(|&a| links.convexity(a) > 0 && edges.iter().any(|&b| links.convexity(b) < 0 && folded(a, b))) {
        return Ok(false);
    }
    let shapes = edges.iter().map(|&e| body.shape.sub_shape(ShapeType::Edge, e)).collect::<Result<Vec<_>, _>>()?;
    let res = k::fillet(&body.shape, &shapes, radius)?;
    let names = body.shape_names();
    let face_names = ev.name_result(&[&names], &res.history, &res.shape, &BTreeMap::new(), Some(&blend_role));
    let Some((shape, face_names)) = super::blend_section::canal_corners(&res.shape, &face_names, radius)? else { return Ok(false) };
    ev.replace_body(bi, shape, face_names);
    Ok(true)
}

/// `shape` with the B-spline faces a round's chain ends on rebuilt on their surfaces carried on tangentially (G1) past
/// the chain's free ends: live's ball rolls on so extended supports where the chain meets an end face, OCCT's on its
/// own extrapolation (a car's top round at its rear face: x ±33.941 as live, was ±33.142). None where none is a B-spline.
fn extended_supports(shape: &Shape, edges: &[usize], r: f64) -> Option<Shape> {
    let ef = shape.edge_faces().ok()?;
    let faces = shape.faces();
    let ends: Vec<(usize, k::Shape, DVec3, DVec3)> = edges
        .iter()
        .filter_map(|&e| {
            let s = shape.sub_shape(ShapeType::Edge, e).ok()?;
            let i = s.edge_info().ok()?;
            let (a, b) = (s.point_at(i.first_param).ok()?, s.point_at(i.last_param).ok()?);
            Some((e, s, a, b))
        })
        .collect();
    let shared = |p: DVec3, own: usize| ends.iter().any(|(e, _, a, b)| *e != own && ((*a - p).length() < 1e-7 || (*b - p).length() < 1e-7));
    let mut beyond: BTreeMap<u32, Vec<DVec3>> = BTreeMap::new();
    for (e, s, a, b) in &ends {
        let i = s.edge_info().ok()?;
        for (p, t, sign) in [(*a, i.first_param, -1.0), (*b, i.last_param, 1.0)] {
            if (*a - *b).length() < 1e-9 || shared(p, *e) {
                continue;
            }
            let out = s.tangent_at(t).ok()?.normalize_or_zero() * sign;
            for &f in ef.get(*e)? {
                if matches!(faces.get(f as usize)?.face_surface().ok()?, k::Surface::BSpline { .. }) {
                    beyond.entry(f).or_default().push(p + out * r);
                }
            }
        }
    }
    let mut out: Option<Shape> = None;
    for (f, points) in beyond {
        let at = out.as_ref().unwrap_or(shape);
        let Ok(ext) = k::extend_face_over(&at.faces()[f as usize], &points, r) else { continue };
        if let Ok(x) = k::reface_on(at, f as usize, &ext) {
            out = Some(x);
        }
    }
    out
}

/// Whether OCCT's fillet left some edge's round in more than one face.
fn split_blends(res: &k::OpResult) -> bool {
    let mut made: BTreeMap<u32, usize> = BTreeMap::new();
    for r in res.history.records.iter().filter(|r| r.relation == k::Relation::Generated && r.input_kind == ShapeType::Edge && r.output_kind == ShapeType::Face) {
        *made.entry(r.input_index).or_default() += 1;
    }
    made.values().any(|n| *n > 1)
}

/// Whether a picked arc and another picked edge of one planar face, both convex, meet at an angle at a corner whose third
/// edge isn't picked, between planes, cylinders and cones only.
fn mitred_beside_arc(shape: &k::Shape, edges: &[usize]) -> bool {
    let ends: Vec<(usize, bool, [DVec3; 2])> = edges
        .iter()
        .filter_map(|&e| shape.sub_shape(ShapeType::Edge, e).ok()?.edge_info().ok().map(|i| (e, matches!(i.curve, k::Curve::Circle { .. }), [i.start, i.end])))
        .collect();
    let mut corners = Vec::new();
    for (i, a) in ends.iter().enumerate() {
        for b in ends[i + 1..].iter().filter(|b| a.1 || b.1) {
            corners.extend(a.2.iter().filter(|p| b.2.iter().any(|q| (**p - *q).length() < 1e-9)).map(|p| (a.0, b.0, *p)));
        }
    }
    if corners.is_empty() {
        return false;
    }
    let Some(links) = TangentLinks::new(shape) else { return false };
    let simple = |e: usize| {
        links.edge_faces[e].iter().all(|&f| matches!(links.faces[f as usize].face_surface(), Ok(k::Surface::Plane { .. } | k::Surface::Cylinder { .. } | k::Surface::Cone { .. })))
    };
    corners.into_iter().any(|(a, b, p)| {
        let third = links.vertex_edges.iter().any(|at| at.len() == 3 && [a, b].iter().all(|e| at.contains(&(*e as u32))) && at.iter().filter(|&&e| edges.contains(&(e as usize))).count() == 2);
        let flat = links.edge_faces[a].iter().any(|f| links.edge_faces[b].contains(f) && links.faces[*f as usize].is_planar());
        let along = |e: usize| TangentLinks::leaving(&links.edges[e], p);
        let angled = || matches!((along(a).as_slice(), along(b).as_slice()), ([x], [y]) if x.dot(*y).abs() < 0.9998);
        third && flat && simple(a) && simple(b) && links.convexity(a) > 0 && links.convexity(b) > 0 && angled()
    })
}

/// Whether OCCT's fillet ended the round of an edge beside a cone in a face of its own at the edge's free end.
fn capped_beside_cone(shape: &k::Shape, edges: &[usize], res: &k::OpResult) -> bool {
    let made = res.history.records.iter().filter(|r| r.relation == k::Relation::Generated && r.input_kind == ShapeType::Vertex && r.output_kind == ShapeType::Face);
    let caps: Vec<DVec3> = made.filter_map(|r| shape.sub_shape(ShapeType::Vertex, r.input_index as usize).ok()?.vertex_point().ok()).collect();
    if caps.is_empty() {
        return false;
    }
    let (Ok(ef), faces) = (shape.edge_faces(), shape.faces()) else { return false };
    let ends: Vec<(usize, [DVec3; 2])> = edges.iter().filter_map(|&e| shape.sub_shape(ShapeType::Edge, e).ok()?.edge_info().ok().map(|i| (e, [i.start, i.end]))).collect();
    let near = |a: DVec3, b: DVec3| (a - b).length() < 1e-9;
    let beside_cone = |e: usize| ef.get(e).is_some_and(|fs| fs.iter().any(|&f| faces.get(f as usize).is_some_and(|f| matches!(f.face_surface(), Ok(k::Surface::Cone { .. })))));
    caps.iter().any(|&p| {
        let mut at = ends.iter().filter(|(_, q)| near(q[0], p) != near(q[1], p));
        matches!((at.next(), at.next()), (Some(&(e, _)), None) if beside_cone(e))
    })
}

/// Whether every edge is a straight line.
fn all_lines(edges: &[k::Shape]) -> bool {
    edges.iter().all(|e| e.edge_info().is_ok_and(|i| matches!(i.curve, k::Curve::Line { .. })))
}

/// Edges and their radii.
type EdgeSet = (Vec<k::Shape>, Vec<f64>);

/// `edges` as rims whose rounds of radius `r` are cut on their own before OCCT is asked: running off their plane or
/// over a face's far edge.
fn ring_rims(shape: &k::Shape, edges: &[usize], r: f64) -> Option<super::blend_section::Rims> {
    use super::blend_section::{RimBlend, cliff_ahead, rims, rims_overflow};
    let rims = rims(shape, edges)?;
    let shapes: Vec<k::Shape> = edges.iter().filter_map(|&e| shape.sub_shape(ShapeType::Edge, e).ok()).collect();
    let on_their_own = rims_overflow(&rims, shape, &[r], RimBlend::Round) || (edges.len() > 1 && rust_groups(shape, &shapes, &[r]).is_none() && cliff_ahead(shape, edges, r));
    on_their_own.then_some(rims)
}

/// When noshape's blend declines the whole fillet but takes some of its edge groups (edges joined through shared
/// vertices): those groups, and the rest. None when it takes all or none, or there's one group.
fn rust_groups(shape: &k::Shape, edges: &[k::Shape], radii: &[f64]) -> Option<(EdgeSet, EdgeSet)> {
    if edges.len() < 2 {
        return None;
    }
    let radius = |i: usize| radii.get(i).or(radii.first()).copied().unwrap_or(0.0);
    let verts: Vec<Vec<k::Shape>> = edges.iter().map(|e| e.vertices()).collect();
    let mut group: Vec<usize> = (0..edges.len()).collect();
    fn root(g: &mut [usize], mut i: usize) -> usize {
        while g[i] != i {
            g[i] = g[g[i]];
            i = g[i];
        }
        i
    }
    for i in 0..edges.len() {
        for j in i + 1..edges.len() {
            if verts[i].iter().any(|a| verts[j].iter().any(|b| a.is_same(b))) {
                let (a, b) = (root(&mut group, i), root(&mut group, j));
                group[a] = b;
            }
        }
    }
    let roots: Vec<usize> = (0..edges.len()).map(|i| root(&mut group, i)).collect();
    let mut ids: Vec<usize> = roots.clone();
    ids.sort_unstable();
    ids.dedup();
    // (One group: nothing to split, whatever the blend makes of it; its try was 0.15 of c2-impeller-loft's Fillet 29.)
    if ids.len() < 2 || k::fillet_rust_accepts(shape, edges, radii) {
        return None;
    }
    let set = |pick: &dyn Fn(usize) -> bool| -> EdgeSet {
        let idx: Vec<usize> = (0..edges.len()).filter(|&i| pick(i)).collect();
        (idx.iter().map(|&i| edges[i].clone()).collect(), idx.iter().map(|&i| radius(i)).collect())
    };
    let taken: Vec<usize> = ids
        .into_iter()
        .filter(|&g| {
            let (es, rs) = set(&|i| roots[i] == g);
            k::fillet_rust_accepts(shape, &es, &rs)
        })
        .collect();
    let first = set(&|i| taken.contains(&roots[i]));
    let rest = set(&|i| !taken.contains(&roots[i]));
    (!first.0.is_empty() && !rest.0.is_empty() && k::fillet_rust_accepts(shape, &first.0, &first.1)).then_some((first, rest))
}

/// Blends that meet on one surface are one face, as Parasolid's (pulley02: a groove's two rounds, each half its
/// height, meet on one torus): the result unified when only blend faces merge, every other face as it was.
/// A blend's result with the pieces of its loops joined (stef-radijator's chamfered hole: its bottom arcs kept the
/// flats' corners as vertices; live's are whole), where any were.
fn joined_edges(res: &k::OpResult) -> Option<k::OpResult> {
    let j = k::join_edges(&res.shape).ok()?;
    (j.shape.count(k::ShapeType::Edge) < res.shape.count(k::ShapeType::Edge)).then_some(j)
}

fn merged_blends(res: &k::OpResult) -> Option<k::OpResult> {
    let faces = res.shape.faces();
    let blend: Vec<bool> = (0..faces.len())
        .map(|i| res.history.records.iter().any(|r| r.relation == k::Relation::Generated && r.output_kind == k::ShapeType::Face && r.output_index as usize == i))
        .collect();
    let blends: Vec<usize> = (0..faces.len()).filter(|&i| blend[i]).collect();
    // (Not the whole part's unify where no two blend faces could merge: c2-hunting-knife's Fillet 8, 270 of its 500 ms.)
    if blends.len() < 2 || !res.shape.faces_may_share_surface(&blends).unwrap_or(true) {
        return None;
    }
    let un = k::unify_same_domain(&res.shape).ok()?;
    if un.shape.faces().len() >= faces.len() {
        return None;
    }
    // Each result face's faces before (through the unify's history): only blends may share one.
    let mut from: BTreeMap<u32, Vec<usize>> = BTreeMap::new();
    for r in &un.history.records {
        if r.input_kind == k::ShapeType::Face && r.output_kind == k::ShapeType::Face && matches!(r.relation, k::Relation::Modified | k::Relation::Kept) {
            from.entry(r.output_index).or_default().push(r.input_index as usize);
        }
    }
    let merged_only_blends = from.values().filter(|ins| ins.len() > 1).all(|ins| ins.iter().all(|&i| blend.get(i).copied().unwrap_or(false)));
    merged_only_blends.then_some(un)
}

/// Radius law of a variable fillet along one edge: (relative parameter, radius)
/// pairs from the ends and the points between. Smooth transition on: each
/// piece eases between its radii with zero slope at both points (smoothstep;
/// Onshape G3/G6 match). Off: a C1 cubic through the points (Onshape G6): at a
/// point between, the slope is zero where the radius peaks or dips, else the
/// gentler of the two neighbouring chords (that span is then straight); at the
/// ends, the chord's slope, or 1.5 times it next to a peak or dip (Onshape G6,
/// G11: exact Bézier control points of the blend's boundary).
/// OCCT interpolates its law smoothly through the given points (even two), so
/// the pieces are sampled densely.
fn variable_law(ends: (f64, f64), points: &mut Vec<(f64, f64)>, smooth: bool) -> Vec<(f64, f64)> {
    let (knots, slope) = law_hermite(ends, points, smooth);
    let mut law = Vec::new();
    for (i, w) in knots.windows(2).enumerate() {
        let h = w[1].0 - w[0].0;
        let steps = 16;
        for j in 0..steps {
            let f = j as f64 / steps as f64;
            // Cubic Hermite; with zero end slopes this is smoothstep.
            let (h00, h10, h01, h11) = (2.0 * f * f * f - 3.0 * f * f + 1.0, f * f * f - 2.0 * f * f + f, -2.0 * f * f * f + 3.0 * f * f, f * f * f - f * f);
            law.push((w[0].0 + h * f, h00 * w[0].1 + h10 * h * slope[i] + h01 * w[1].1 + h11 * h * slope[i + 1]));
        }
    }
    law.push(*knots.last().expect("two knots"));
    law
}

/// The radius a law of cubic Hermite spans ([`law_hermite`]'s) gives at fraction `u`.
pub(super) fn hermite_at((knots, slope): &super::blend_section::RadiusLaw, u: f64) -> f64 {
    let i = knots.windows(2).position(|w| u <= w[1].0).unwrap_or(knots.len() - 2);
    let (a, b) = (knots[i], knots[i + 1]);
    let h = b.0 - a.0;
    let f = ((u - a.0) / h).clamp(0.0, 1.0);
    let (h00, h10, h01, h11) = (2.0 * f * f * f - 3.0 * f * f + 1.0, f * f * f - 2.0 * f * f + f, -2.0 * f * f * f + 3.0 * f * f, f * f * f - f * f);
    h00 * a.1 + h10 * h * slope[i] + h01 * b.1 + h11 * h * slope[i + 1]
}

/// The variable law as cubic Hermite spans: its points (fraction, radius), from 0 to 1, and the slope at each.
pub(super) fn law_hermite(ends: (f64, f64), points: &mut Vec<(f64, f64)>, smooth: bool) -> super::blend_section::RadiusLaw {
    points.retain(|p| p.0 > 1e-9 && p.0 < 1.0 - 1e-9);
    points.sort_by(|a, b| a.0.total_cmp(&b.0));
    points.dedup_by(|a, b| (a.0 - b.0).abs() < 1e-9);
    let mut knots = vec![(0.0, ends.0)];
    knots.extend(points.iter().copied());
    knots.push((1.0, ends.1));
    let n = knots.len();
    let chord: Vec<f64> = knots.windows(2).map(|w| (w[1].1 - w[0].1) / (w[1].0 - w[0].0)).collect();
    let mut slope = vec![0.0; n];
    if !smooth && n == 2 {
        // Linear from end to end (Onshape F4 without points: 7939.8876 mm³).
        slope = vec![chord[0]; 2];
    } else if !smooth {
        for i in 1..n - 1 {
            slope[i] = flatter(chord[i - 1], chord[i]);
        }
        // At an end: the chord's slope, or 1.5 times it next to a peak or dip
        // (Onshape G6/G11: the boundary is a cubic Bézier per span).
        let end = |c: f64, inner: f64| if inner == 0.0 { 1.5 * c } else { c };
        slope[0] = end(chord[0], slope[1]);
        slope[n - 1] = end(chord[n - 2], slope[n - 2]);
    }
    (knots, slope)
}

/// A closed run's law: its slope where it starts and ends is as at a point within a run.
fn close_law((knots, slope): &mut super::blend_section::RadiusLaw) {
    let chord = |w: &[(f64, f64)]| (w[1].1 - w[0].1) / (w[1].0 - w[0].0);
    let n = knots.len();
    let (a, b) = (chord(&knots[n - 2..]), chord(&knots[..2]));
    slope[0] = flatter(a, b);
    slope[n - 1] = slope[0];
}

/// The slope of a variable law between two chords' (0 at a peak or dip).
fn flatter(a: f64, b: f64) -> f64 {
    if a * b <= 0.0 { 0.0 } else if a.abs() < b.abs() { a } else { b }
}

/// The edge's normalized parameter (0 at its start) at `p` when `p` lies on it (within 1e-6 of its length).
fn param_on_edge(edge: &k::Shape, info: &k::EdgeInfo, p: glam::DVec3) -> Option<f64> {
    // A line's in closed form (the search below took ~400 bridge calls a point: c2-tpd-fillet-variable's Fillet 1,
    // 51320 of them, 12.6 ms).
    if let k::Curve::Line { .. } = info.curve {
        let d = info.end - info.start;
        let len2 = d.length_squared();
        if len2 <= 0.0 {
            return None;
        }
        let f = ((p - info.start).dot(d) / len2).clamp(0.0, 1.0);
        return ((info.start + d * f - p).length() <= 1e-6 * info.length.max(1e-9)).then_some(f);
    }
    let (t0, t1) = (info.first_param, info.last_param);
    let at = |f: f64| edge.point_at(t0 + (t1 - t0) * f).ok().map_or(f64::INFINITY, |q| (q - p).length());
    let n = 256;
    let k = (0..=n).min_by(|a, b| at(*a as f64 / n as f64).total_cmp(&at(*b as f64 / n as f64)))?;
    let (mut lo, mut hi) = (((k as f64) - 1.0).max(0.0) / n as f64, ((k as f64) + 1.0).min(n as f64) / n as f64);
    for _ in 0..80 {
        let (a, b) = (lo + (hi - lo) / 3.0, hi - (hi - lo) / 3.0);
        if at(a) < at(b) { hi = b } else { lo = a }
    }
    let f = 0.5 * (lo + hi);
    (at(f) <= 1e-6 * info.length.max(1e-9)).then_some(f)
}

/// Variable fillet: Onshape's `vertexSettings` (vertex + radius) and
/// `pointOnEdgeSettings` (edge, position, radius); a plain `vertices` query
/// takes the main radius. Edges are filleted one at a time, found again by name.
/// Edges as (body, edge) indices.
type EdgePicks = Vec<(usize, usize)>;

/// The edges a fillet's picks stand for, less those whose faces meet tangentially all along, and whether the picks are
/// edges only, all smooth. A picked face's smooth edges are left as they are (live 2202: cf-surface-pattern's Fillet 1
/// leaves the picked top's 0° edge to Extrude 6's cut face as it is and blends its sharp ones). Only the edges picked are
/// tested, not all of a part's (cli-draft-hang's Fillet 4: 1.1 s became 3.1). Studios saved before ScopeRule 24 keep
/// smooth picked edges, in pick order.
fn sharp_and_smooth_picks(ev: &EvalCtx, refs: &[crate::reference::Reference]) -> (EdgePicks, bool) {
    let edges: Vec<crate::reference::Reference> = refs.iter().filter(|r| !matches!(r, crate::reference::Reference::Face(_))).cloned().collect();
    let picked = ev.resolve_edges(&edges);
    let keep_picked = crate::regen::std_route::legacy_smooth_picks();
    let mut topology: BTreeMap<usize, (Vec<k::Shape>, Vec<Vec<u32>>)> = BTreeMap::new();
    let mut smooth_picked = 0;
    let sharp = ev.resolve_edges(refs).into_iter().filter(|&(bi, ei)| {
        let body = &ev.ctx.bodies[bi];
        let (faces, ef) = topology.entry(bi).or_insert_with(|| (body.shape.faces(), body.shape.edge_faces().unwrap_or_default()));
        if !super::detail_a::smooth_all_along(&body.shape, faces, ef, ei) {
            return true;
        }
        let is_picked = picked.contains(&(bi, ei));
        smooth_picked += usize::from(is_picked);
        keep_picked && is_picked
    });
    let sharp: EdgePicks = sharp.collect();
    let smooth_only = edges.len() == refs.len() && smooth_picked > 0 && sharp.len() == if keep_picked { smooth_picked } else { 0 };
    (sharp, smooth_only)
}

/// An edge (by name, and its ends: two edges can share a name) and its variable law.
type EdgeLaw = (Name, Vec<(f64, f64)>, [DVec3; 2]);

/// The edge named `n` whose ends are `ends`, else the first of that name: two edges can share a name (a bevel gear's
/// tooth root, asm-isaac-ball's GearLab 90f78b: its variable fillet rounded the first one twice).
fn edge_named_at(body: &crate::regen::context::Body, n: &Name, ends: &[DVec3; 2]) -> Option<usize> {
    let candidates = body.find_edges(n);
    let at_ends = |e: usize| body.shape.sub_shape(ShapeType::Edge, e).and_then(|s| s.edge_info()).is_ok_and(|i| [i.start, i.end].iter().all(|p| ends.iter().any(|q| p.distance(*q) < 1e-7)));
    candidates.iter().copied().find(|&e| at_ends(e)).or(candidates.first().copied())
}

/// Whether a run of edges ends where it starts.
fn closed_run(run: &[super::blend_section::RunEdge]) -> bool {
    matches!(run, [first, .., last] if (first.1 - last.2).length() < 1e-9)
}

/// Whether a closed run's edges run on smoothly into each other all the way round (one contour of OCCT's).
fn runs_smoothly(shape: &k::Shape, run: &[super::blend_section::RunEdge]) -> FResult<bool> {
    let ends = |&(e, _, _, _, forward): &super::blend_section::RunEdge| -> FResult<[DVec3; 2]> {
        let edge = shape.sub_shape(ShapeType::Edge, e)?;
        let info = edge.edge_info()?;
        let (first, last) = (edge.tangent_at(info.first_param)?.normalize(), edge.tangent_at(info.last_param)?.normalize());
        Ok(if forward { [first, last] } else { [-last, -first] })
    };
    let ends = run.iter().map(ends).collect::<FResult<Vec<_>>>()?;
    Ok((0..ends.len()).all(|i| ends[i][1].distance(ends[(i + 1) % ends.len()][0]) < 1e-3))
}

/// A variable fillet; false where it comes to the constant fillet (every radius the default: live 2325 A's plain
/// cylinder), left to the caller.
fn variable_fillet(ev: &mut EvalCtx, radius: f64) -> FResult<bool> {
    use crate::params::NumKind;
    let mut at_vertex: Vec<(glam::DVec3, f64)> = Vec::new();
    for item in ev.params.array("vertexSettings") {
        let Some(r) = item.query("vertex").first() else { continue };
        let Some(p) = ev.resolve_vertex_point(r) else { return crate::regen::eval::err_at(&["vertexSettings"], "Select vertices on fillet chain.") };
        at_vertex.push((p, ev.eval_num_in(item, "vertexRadius", NumKind::Length)?));
    }
    let settings = at_vertex.len();
    for r in ev.query("vertices") {
        if let Some(p) = ev.resolve_vertex_point(r) {
            at_vertex.push((p, radius));
        }
    }
    let mut on_edge: Vec<(Name, f64, f64)> = Vec::new();
    for item in ev.params.array("pointOnEdgeSettings") {
        // Live (fv51-variable-point-on-edge s17): a point added with no Edge yet fails the fillet, with no message.
        if item.query("edge").is_empty() {
            return crate::regen::eval::err_at(&[], "");
        }
        let Some(&(bi, ei)) = ev.resolve_edges(item.query("edge")).first() else { continue };
        let name = ev.ctx.bodies[bi].edges[ei].clone();
        on_edge.push((name, ev.eval_num_in(item, "edgeParameter", NumKind::Real)?, ev.eval_num_in(item, "pointOnEdgeRadius", NumKind::Length)?));
    }
    let smooth = ev.bool("smoothTransition");
    let refs = ev.query("entities");
    if refs.is_empty() {
        return crate::regen::eval::err_at(&["entities"], "Select edges or faces to fillet.");
    }
    let groups = by_body(ev.resolve_edges(refs));
    // Live (qa5 DER13): edges that are all gone read like an empty field.
    if groups.is_empty() {
        return crate::regen::eval::err_at(&["entities"], "Select edges or faces to fillet.");
    }
    // Live 2325 A: vertex settings off the chain are dropped (a warning); a closed chain needs two of them, else the
    // whole fillet is the constant one (a warning).
    {
        let mut ends: Vec<(k::Shape, k::EdgeInfo)> = Vec::new();
        let mut closed = false;
        for (bi, edges) in &groups {
            let body = &ev.ctx.bodies[*bi];
            let edges = if ev.bool("tangentPropagation") { propagate_tangent(&body.shape, edges) } else { edges.clone() };
            let mut infos = Vec::new();
            for &e in &edges {
                let edge = body.shape.sub_shape(ShapeType::Edge, e)?;
                let info = edge.edge_info()?;
                infos.push(info.clone());
                ends.push((edge, info));
            }
            let count = |p: glam::DVec3| infos.iter().map(|i| [i.start, i.end].iter().filter(|q| (**q - p).length() < 1e-9).count()).sum::<usize>();
            closed |= !infos.is_empty() && infos.iter().all(|i| count(i.start) == 2 && count(i.end) == 2);
        }
        let on_chain = |p: glam::DVec3| ends.iter().any(|(e, i)| (p - i.start).length() < 1e-9 || (p - i.end).length() < 1e-9 || param_on_edge(e, i, p).is_some());
        let before = at_vertex.len();
        at_vertex.retain(|(p, _)| on_chain(*p));
        if at_vertex.len() < before {
            ev.warnings.push("Some selected vertices are not on an edge chain.".into());
        }
        if closed && settings == 1 {
            ev.warnings.push("At least two vertices need to be selected for variable fillet on closed edge chains.".into());
            at_vertex.clear();
            on_edge.clear();
        }
        let default = |r: f64| (r - radius).abs() <= 1e-12 * radius;
        if at_vertex.iter().all(|v| default(v.1)) && on_edge.iter().all(|p| default(p.2)) {
            return Ok(false);
        }
    }
    let radius_at = |p: glam::DVec3| at_vertex.iter().find(|(q, _)| (*q - p).length() < 1e-9).map(|v| v.1).unwrap_or(radius);
    for (bi, edges) in groups.into_iter().rev() {
        let body = ev.ctx.bodies[bi].clone();
        let edges = if ev.bool("tangentPropagation") { propagate_tangent(&body.shape, &edges) } else { edges };
        // Each edge's law on the part as it is (for the section route, where OCCT's fails).
        let mut laws: Vec<(usize, super::blend_section::RadiusLaw)> = Vec::new();
        for &e in &edges {
            let edge = body.shape.sub_shape(ShapeType::Edge, e)?;
            let info = edge.edge_info()?;
            let name = body.edges[e].clone();
            let key = |p: glam::DVec3| (p.x, p.y, p.z);
            let flip = key(info.end).partial_cmp(&key(info.start)) == Some(std::cmp::Ordering::Less);
            let mut points: Vec<(f64, f64)> = on_edge.iter().filter(|(n, _, _)| *n == name).map(|(_, t, r)| (if flip { 1.0 - *t } else { *t }, *r)).collect();
            for (p, r) in &at_vertex {
                if (*p - info.start).length() > 1e-9 && (*p - info.end).length() > 1e-9
                    && let Some(t) = param_on_edge(&edge, &info, *p)
                {
                    points.push((t, *r));
                }
            }
            laws.push((e, law_hermite((radius_at(info.start), radius_at(info.end)), &mut points, smooth)));
        }
        // Partial: one straight edge's span of its whole law (live 3028: 1 -> 4 mm with 0.25 -> 0.75 runs 1.75 -> 3.25
        // there, flat ends), the exact round.
        if let Some(p) = partial_of(ev)?
            && let [e] = edges.as_slice()
        {
            let (lo, hi, total) = super::blend_section::partial_range(&body.shape, &edges, &p)?;
            let info = body.shape.sub_shape(ShapeType::Edge, *e)?.edge_info()?;
            let key = |p: glam::DVec3| (p.x, p.y, p.z);
            // (The range from the chain's end nearest the origin corner; the law from the edge's start.)
            let from_start = key(info.start).partial_cmp(&key(info.end)) != Some(std::cmp::Ordering::Greater);
            let range = if from_start { (lo, hi) } else { (total - hi, total - lo) };
            super::blend_section::variable_round_in(ev, bi, &laws, Some(range))?;
            continue;
        }
        // A round wider than a face beside it: OCCT's fails there (after ~70 ms), the exact one first.
        if laws.iter().any(|(e, law)| super::blend_section::variable_round_overflows(&body.shape, *e, law)) {
            if super::blend_section::variable_round(ev, bi, &laws).is_ok() {
                continue;
            }
            ev.ctx.bodies[bi] = body.clone();
        }
        // A run of several edges (tangent, one contour of OCCT's, which runs a fillet on along it): every edge's law set in
        // one build (c2-hunting-knife's Fillet 7: edge by edge, the first's fillet took the whole run with only its own
        // law, lopsided, and the other edges were gone).
        let runs = super::blend_section::chain_runs(&body.shape, &edges)?;
        let mut singles: Vec<usize> = Vec::new();
        let mut multi: Vec<Vec<super::blend_section::RunEdge>> = Vec::new();
        for run in runs {
            if run.len() > 1 && (!closed_run(&run) || runs_smoothly(&body.shape, &run)?) {
                multi.push(run);
            } else {
                singles.extend(run.iter().map(|r| r.0));
            }
        }
        // One law along each run (its ends', vertices' and points' radii by length along it, the slopes as one edge's:
        // live 04:16, c2-hunting-knife's Fillet 7, 3 mm to 0.25 mm along a side and 0.25 across the tip: 1.093 mm at the
        // side's middle, not the straight 1.625 of the side alone), each edge's part from its curve's first point to its
        // last, every edge of a run set in one build.
        let mut run_laws: Vec<Vec<EdgeLaw>> = Vec::new();
        for run in &multi {
            let total: f64 = run.iter().map(|r| r.3).sum();
            if total <= 0.0 {
                continue;
            }
            let mut points: Vec<(f64, f64)> = Vec::new();
            let mut at = 0.0;
            let mut spans: Vec<(f64, f64)> = Vec::new();
            for (i, &(e, start, _, len, forward)) in run.iter().enumerate() {
                if i > 0 {
                    points.push((at / total, radius_at(start)));
                }
                let edge = body.shape.sub_shape(ShapeType::Edge, e)?;
                let info = edge.edge_info()?;
                let (p0, p1) = (edge.point_at(info.first_param)?, edge.point_at(info.last_param)?);
                let name = body.edges[e].clone();
                let key = |p: glam::DVec3| (p.x, p.y, p.z);
                // (Onshape's position 0 is the end nearest the origin corner, lowest x, y, z.)
                let low_first = key(p0).partial_cmp(&key(p1)) != Some(std::cmp::Ordering::Greater);
                // Each point's fraction along its curve, then along the run.
                let mut on: Vec<(f64, f64)> = on_edge.iter().filter(|(n, _, _)| *n == name).map(|(_, t, r)| (if low_first { *t } else { 1.0 - *t }, *r)).collect();
                for (p, r) in &at_vertex {
                    if (*p - p0).length() > 1e-9 && (*p - p1).length() > 1e-9
                        && let Some(t) = param_on_edge(&edge, &info, *p)
                    {
                        on.push((t, *r));
                    }
                }
                points.extend(on.into_iter().filter(|p| p.0 > 1e-9 && p.0 < 1.0 - 1e-9).map(|(t, r)| ((at + len * if forward { t } else { 1.0 - t }) / total, r)));
                spans.push((at / total, (at + len) / total));
                at += len;
            }
            let mut law = law_hermite((radius_at(run[0].1), radius_at(run[run.len() - 1].2)), &mut points, smooth);
            if closed_run(run) && !smooth {
                close_law(&mut law);
            }
            let knots = &law.0;
            let eval = |u: f64| hermite_at(&law, u);
            let mut laws_of_run = Vec::new();
            for (&(e, a, b, _, forward), &(u0, u1)) in run.iter().zip(&spans) {
                // Samples 16 a span of the law within the edge, from its curve's first point.
                let mut us: Vec<f64> = vec![u0];
                let mut cuts: Vec<f64> = knots.iter().map(|k| k.0).filter(|&k| k > u0 + 1e-12 && k < u1 - 1e-12).collect();
                cuts.push(u1);
                let mut from = u0;
                for c in cuts {
                    for j in 1..=16 {
                        us.push(from + (c - from) * j as f64 / 16.0);
                    }
                    from = c;
                }
                let mut law: Vec<(f64, f64)> = us.iter().map(|&u| ((u - u0) / (u1 - u0), eval(u))).collect();
                if !forward {
                    law = law.into_iter().rev().map(|(t, r)| (1.0 - t, r)).collect();
                }
                laws_of_run.push((body.edges[e].clone(), law, [a, b]));
            }
            run_laws.push(laws_of_run);
        }
        let names: Vec<Name> = singles.iter().map(|&e| body.edges[e].clone()).collect();
        let occt = (|| -> FResult<()> {
        for laws_of_run in &run_laws {
            let body = ev.ctx.bodies[bi].clone();
            let found: Option<Vec<k::Shape>> = laws_of_run.iter().map(|(n, _, ends)| edge_named_at(&body, n, ends).and_then(|e| body.shape.sub_shape(ShapeType::Edge, e).ok())).collect();
            let Some(shapes) = found else { continue };
            let laws_only: Vec<Vec<(f64, f64)>> = laws_of_run.iter().map(|(_, l, _)| l.clone()).collect();
            let res = k::fillet_variable_edges_checked(&body.shape, &shapes, &laws_only).map_err(|e| blend_failed("Failed to fillet selections.", e))?;
            let names = body.shape_names();
            let face_names = ev.name_result(&[&names], &res.history, &res.shape, &BTreeMap::new(), Some(&blend_role));
            ev.replace_body(bi, res.shape, face_names);
        }
        for name in names {
            let body = ev.ctx.bodies[bi].clone();
            let Some(&e) = body.find_edges(&name).first() else { continue };
            let edge = body.shape.sub_shape(ShapeType::Edge, e)?;
            let info = edge.edge_info()?;
            // Onshape's position 0 is the edge's end nearest the origin corner (lowest x, y, z).
            let key = |p: glam::DVec3| (p.x, p.y, p.z);
            let flip = key(info.end).partial_cmp(&key(info.start)) == Some(std::cmp::Ordering::Less);
            let mut points: Vec<(f64, f64)> = on_edge.iter().filter(|(n, _, _)| *n == name).map(|(_, t, r)| (if flip { 1.0 - *t } else { *t }, *r)).collect();
            // A vertex setting on a point inside the edge (a sketch point on it: c2-tpd-fillet-variable's ten) is a
            // point on the edge there, as live takes it.
            for (p, r) in &at_vertex {
                if (*p - info.start).length() > 1e-9 && (*p - info.end).length() > 1e-9
                    && let Some(t) = param_on_edge(&edge, &info, *p)
                {
                    points.push((t, *r));
                }
            }
            let law = variable_law((radius_at(info.start), radius_at(info.end)), &mut points, smooth);
            let res = k::fillet_variable_checked(&body.shape, &edge, &law).map_err(|e| blend_failed("Failed to fillet selections.", e))?;
            let names = body.shape_names();
            let face_names = ev.name_result(&[&names], &res.history, &res.shape, &BTreeMap::new(), Some(&blend_role));
            ev.replace_body(bi, res.shape, face_names);
        }
        Ok(())
        })();
        // OCCT's failed (a round wider than its walls: c2-tpd-fillet-variable): the part as it was, the rounds as cuts.
        if let Err(e) = occt {
            ev.ctx.bodies[bi] = body.clone();
            super::blend_section::variable_round(ev, bi, &laws).map_err(|_| e)?;
        }
    }
    Ok(true)
}

pub fn chamfer(ev: &mut EvalCtx) -> FResult<()> {
    let picked = picked_edges(ev);
    let res = in_onshape_words(chamfer_in(ev), "Failed to chamfer selections.");
    // Live errors-1123 too-big: its edges drawn red.
    if res.as_ref().is_err_and(|e| e.message == "Failed to chamfer selections.") {
        ev.error_refs = blamed_at_regen(ev.query("entities").to_vec());
    }
    if res.as_ref().is_err_and(|e| e.message == "Distance of chamfer on face too large.") {
        ev.error_refs = too_wide_for_own_face(ev);
    }
    if res.is_ok() {
        ev.ctx.rounded_edges.extend(picked);
    }
    res
}

/// The picks of a too-wide chamfer that one of their own faces can't hold: live reds those only (fp1212-chamfer-blame:
/// a boss's r5 top edge at 6 mm red, beside it a block's front edge not; a block's edge whose chamfer runs into a
/// neighbouring fillet's face at 5 mm, no pick red).
fn too_wide_for_own_face(ev: &EvalCtx) -> Vec<crate::reference::Reference> {
    let width = match ev.enum_("chamferType") {
        "TWO_OFFSETS" => ev.length("width1").ok().zip(ev.length("width2").ok()).map(|(a, b)| a.max(b)),
        "OFFSET_ANGLE" => ev.length("width").ok().zip(ev.angle("angle").ok()).map(|(d, a)| d.max(d * a.tan().abs())),
        _ => ev.length("width").ok(),
    };
    let Some(width) = width else { return Vec::new() };
    let narrow = |bi: usize, ei: usize| -> bool {
        let Some(body) = ev.ctx.bodies.get(bi) else { return false };
        let (Ok(ef), Ok(edge)) = (body.shape.edge_faces(), body.shape.sub_shape(ShapeType::Edge, ei)) else { return false };
        let faces = body.shape.faces();
        ef.get(ei).is_some_and(|fs| fs.iter().filter_map(|&f| faces.get(f as usize)).any(|f| face_reach(f, &edge).is_some_and(|r| r < width * (1.0 - 1e-6))))
    };
    ev.query("entities").iter().filter(|r| ev.resolve_edges(std::slice::from_ref(*r)).iter().any(|&(bi, ei)| narrow(bi, ei))).cloned().collect()
}

/// How far a face reaches from one of its edges: the farthest of a grid of its points from the edge.
fn face_reach(face: &Shape, edge: &Shape) -> Option<f64> {
    const N: usize = 64;
    const G: usize = 12;
    let info = edge.edge_info().ok()?;
    let along: Vec<DVec3> = (0..=N).filter_map(|i| edge.point_at(info.first_param + (info.last_param - info.first_param) * i as f64 / N as f64).ok()).collect();
    let [u0, u1, v0, v1] = face.uv_bounds().ok()?;
    let mut grid = Vec::with_capacity((G + 1) * (G + 1));
    for i in 0..=G {
        for j in 0..=G {
            let (u, v) = (u0 + (u1 - u0) * i as f64 / G as f64, v0 + (v1 - v0) * j as f64 / G as f64);
            let Ok(p) = face.point_at_uv(u, v) else { continue };
            grid.push((along.iter().map(|q| (p - *q).length()).fold(f64::MAX, f64::min), p));
        }
    }
    // (The farthest first: whether a point is on the face costs far more than its distance.)
    grid.sort_by(|a, b| b.0.total_cmp(&a.0));
    grid.into_iter().find(|(_, p)| face.contains_point(*p, 1e-6).unwrap_or(false)).map(|(d, _)| d)
}

fn chamfer_in(ev: &mut EvalCtx) -> FResult<()> {
    let refs = ev.query("entities");
    if refs.is_empty() {
        return crate::regen::eval::err_at(&["entities"], "Select edges or faces to chamfer.");
    }
    let spec = match ev.enum_("chamferType") {
        "TWO_OFFSETS" => k::ChamferSpec::TwoDistances(ev.length("width1")?, ev.length("width2")?),
        "OFFSET_ANGLE" => k::ChamferSpec::DistanceAngle(ev.length("width")?, ev.angle("angle")?),
        _ => k::ChamferSpec::Equal(ev.length("width")?),
    };
    let overrides: BTreeSet<(usize, usize)> = ev.resolve_edges(ev.query("directionOverrides")).into_iter().collect();
    let groups = by_body(ev.resolve_edges(refs));
    // Live (qa5 DER13): edges that are all gone read like an empty field.
    if groups.is_empty() {
        return crate::regen::eval::err_at(&["entities"], "Select edges or faces to chamfer.");
    }
    let touched: Vec<usize> = groups.keys().copied().collect();
    let mut failed = None;
    for (bi, edges) in groups.into_iter().rev() {
        let body = ev.ctx.bodies[bi].clone();
        let propagate = ev.bool("tangentPropagation");
        let stops = !propagate && runs_on(&body.shape, &edges, true);
        let edges = if propagate { propagate_tangent(&body.shape, &edges) } else { edges };
        // A picked cylinder's seam (a solid's edge on one face) is no edge of Onshape's: Parasolid's faces have none.
        let adjacency = body.shape.edge_faces()?;
        let solid = body.shape.count(ShapeType::Solid) > 0;
        let edges: Vec<usize> = edges.into_iter().filter(|&e| !(solid && adjacency.get(e).is_some_and(|f| f.len() < 2 || f[0] == f[1]))).collect();
        let shapes: Vec<k::Shape> = edges.iter().filter_map(|e| body.shape.sub_shape(ShapeType::Edge, *e).ok()).collect();
        let flipped: BTreeSet<usize> = overrides.iter().filter(|(b, _)| *b == bi).map(|&(_, e)| e).collect();
        use super::blend_section::ChamferSides;
        let sides = match (ev.enum_("chamferMethod") == "APEX_RANGE", spec) {
            (true, k::ChamferSpec::Equal(d)) => Some(ChamferSides::Tangent(d, d)),
            (true, k::ChamferSpec::TwoDistances(a, b)) => Some(ChamferSides::Tangent(a, b)),
            (true, k::ChamferSpec::DistanceAngle(d, angle)) => Some(ChamferSides::TangentAngle(d, angle)),
            (false, k::ChamferSpec::DistanceAngle(d, angle)) => Some(ChamferSides::OffsetAngle(d, angle)),
            (false, _) => None,
        };
        let as_offsets = match sides {
            Some(sides) => two_offsets(ev, &body, &edges, sides, &flipped)?,
            None => None,
        };
        let asked = spec;
        let (spec, reference) = match as_offsets {
            Some(offsets) => offsets,
            None if matches!(spec, k::ChamferSpec::Equal(_)) => (spec, Vec::new()),
            None => (spec, distance_one_faces(ev, &body, &edges, refs, &flipped, ev.bool("oppositeDirection"))?),
        };
        if let k::ChamferSpec::Equal(d) = spec
            && meeting_strips_overlap(&body.shape, &edges, d)
        {
            return err("Failed to chamfer selections.");
        }
        // OCCT runs a chamfer on along tangent edges; Onshape stops at the selection and runs the section out onto the
        // neighbour (G7). (Two distances: one edge, its distance 1 on the reference face.)
        let distances = match spec {
            _ if !stops => None,
            k::ChamferSpec::Equal(d) => Some((d, d)),
            k::ChamferSpec::TwoDistances(a, b) if edges.len() == 1 => {
                let first = body.shape.edge_faces()?.get(edges[0]).and_then(|f| f.first().copied()).map(|f| body.shape.sub_shape(ShapeType::Face, f as usize)).transpose()?;
                let on_first = first.is_some_and(|f| reference.first().is_some_and(|r| r.is_same(&f)));
                Some(if on_first { (a, b) } else { (b, a) })
            }
            _ => None,
        };
        // (A boss's foot arc between its plate's sides is one cone, not run out along them.)
        if distances.is_some() && matches!(super::blend_section::arc_chamfer_run_on(ev, bi, &edges, spec, &reference, true), Ok(true)) {
            continue;
        }
        if let Some((r1, r2)) = distances {
            let spec = super::blend_section::BlendSpec { section: super::blend_section::Section::Chamfer, r1, r2, width: None, partial: None, run_on: true, cliff: false, sides: None, overflow: false, reference: None, over_rounds: false };
            super::blend_section::section_blend(ev, bi, &edges, &spec).map_err(|e| blend_failed("Failed to chamfer selections.", e.message))?;
            continue;
        }
        use super::blend_section::{BlendSpec, ChamferRef, Section};
        // (At a slight corner as well, as a round.)
        if let k::ChamferSpec::Equal(d) = spec
            && edges.len() <= super::blend_section::MANY_LOFTS
            && TangentLinks::new(&body.shape).is_some_and(|l| l.ends_at_slight_corner(&edges, d))
        {
            let spec = BlendSpec { section: Section::Chamfer, r1: d, r2: d, width: None, partial: None, run_on: true, cliff: false, sides: None, overflow: false, reference: None, over_rounds: false };
            if super::blend_section::section_blend(ev, bi, &edges, &spec).is_ok() {
                continue;
            }
        }
        let faces = body.shape.faces();
        let refs: Vec<usize> = reference.iter().filter_map(|r| faces.iter().position(|f| f.is_same(r))).collect();
        let (r1, r2, angle) = match spec {
            k::ChamferSpec::Equal(d) => (d, d, None),
            k::ChamferSpec::TwoDistances(a, b) => (a, b, None),
            k::ChamferSpec::DistanceAngle(d, a) => (d, d, Some(a)),
        };
        let sections = BlendSpec { section: Section::Chamfer, r1, r2, width: None, partial: None, run_on: true, cliff: false, sides: None, overflow: false, reference: Some(ChamferRef { faces: refs, angle, offsets: None, stopped: stops }), over_rounds: false };
        // (A distance and angle, or two distances on several edges: each section from its edge's reference face.)
        if stops && !matches!(spec, k::ChamferSpec::Equal(_)) {
            super::blend_section::section_blend(ev, bi, &edges, &sections).map_err(|e| blend_failed("Failed to chamfer selections.", e.message))?;
            continue;
        }
        if let k::ChamferSpec::Equal(d) = spec {
            match round_overrun(&body.shape, &edges, &|_, _| d) {
                Some(Overrun::PastSelected) => return err("End boundary intersects unchamfered edge."),
                Some(Overrun::PastUnselected) => return err("Failed to chamfer selections."),
                None => {}
            }
        }
        // A face's whole rim whose chamfers run on past every side: they meet in ridges, as live's.
        if let k::ChamferSpec::Equal(d) = spec
            && super::blend_section::face_rim_overflow_blend(ev, bi, &edges, &[d], super::blend_section::RimBlend::Chamfer).unwrap_or(false)
        {
            continue;
        }
        // Arcs of slanted rims whose chamfers run off their plane: each chamfer as if alone, trimmed by what it meets; tilted
        // rims' chamfers, the chord of one rolling ball (live 2441).
        use super::blend_section::{RimBlend, ring_blend, rims, rims_overflow, rims_tilted};
        if let k::ChamferSpec::Equal(d) = spec
            && let Some(rims) = rims(&body.shape, &edges)
            && (rims_tilted(&rims) || rims_overflow(&rims, &body.shape, &[d], RimBlend::Chamfer))
            && ring_blend(ev, bi, &rims, &edges, &[d], RimBlend::Chamfer).is_ok()
        {
            continue;
        }
        // Whole rims tilted to their plane, an Offset chamfer of a distance and an angle (or two distances): each rim's
        // chamfer at constant offsets from both faces sized at its own middle (live c2-hunting-knife's Chamfer 2: a hole
        // through sides tilted 0.5°, its rims' chamfers 19.445 and 18.856 mm²), the first distance down the wall.
        let offset = match asked {
            k::ChamferSpec::DistanceAngle(d, a) => Some((d, super::blend_section::OffsetOther::Angle(a))),
            k::ChamferSpec::TwoDistances(d, e) => Some((d, super::blend_section::OffsetOther::Distance(e))),
            k::ChamferSpec::Equal(_) => None,
        };
        if let Some((d, other)) = offset.filter(|_| ev.enum_("chamferMethod") != "APEX_RANGE")
            && let Some(rims) = rims(&body.shape, &edges)
            && super::blend_section::rims_whole(&rims)
            && rims_tilted(&rims)
            && let Some(on_wall) = super::blend_section::rims_measure_on_wall(&rims, |i| rim_flipped(&body.shape, &edges, i, &flipped, ev.bool("oppositeDirection")))
            && ring_blend(ev, bi, &rims, &edges, &[d], RimBlend::Offset { on_wall, other }).is_ok()
        {
            continue;
        }
        // A boss's end arc whose chamfer leaves of the end plane only a disc: OCCT's stops short at the arc's ends (sweep
        // seed 30: two end faces, 0.263176 mm³ where live's cone runs on round to 0.263121). And a boss's foot arc between its plate's sides.
        if matches!(super::blend_section::arc_chamfer_run_on(ev, bi, &edges, spec, &reference, true), Ok(true)) {
            continue;
        }
        // Where OCCT can't build it (c2-hunting-knife's Chamfer 1: an offset and angle along a blade's B-spline grind
        // face): as sections along the edges, each from its reference face. (A distance-and-angle or two-distance
        // chamfer, sections to fall back on: OCCT's invalid result not retried at slightly smaller sizes, 0.2 s there.)
        let quick = !matches!(spec, k::ChamferSpec::Equal(_));
        // (Where OCCT fails from the first edge, its tries from other start edges come after every other build: those
        // built cli-delete-crash's Chamfer 4 in 20 ms, the three starts all failing 80 ms, qa SPEED-CHAMFER4-RETRY.)
        let first = match spec {
            k::ChamferSpec::Equal(d) => k::chamfer_checked_first_start(&body.shape, &shapes, spec, &reference).or_else(|e| chamfer_by_convex_corners(&body.shape, &edges, d).ok_or(e)),
            _ => k::without_blend_retries(|| k::chamfer_checked(&body.shape, &shapes, spec, &reference)),
        };
        let res = match first {
            Ok(r) => r,
            Err(e) => {
                if quick && std::env::var_os("NOSHAPE_BLEND_VERIFY").is_some() && k::chamfer_checked(&body.shape, &shapes, spec, &reference).is_ok() {
                    eprintln!("blend verify: {}: OCCT's retries build the chamfer", ev.name);
                }
                // A plane face's rim whose sides run along its normal (c2-impeller-loft's Chamfer Stevenrohr Halterung:
                // a tube's end, two of its edges 0.31 mm splines OCCT's chamfer fails on): as a cut, before the section
                // blend and OCCT's retries, which fail there (37 of its 170 ms).
                if quick && matches!(super::blend_section::rim_chamfer_cut(ev, bi, &edges, spec, &reference), Ok(true)) {
                    continue;
                }
                // (Within a round's limit where it makes no more lofts than one: cli-shell-gpf's Chamfer 2 took 2 s to fail.)
                let by_sections = |ev: &mut EvalCtx| super::blend_section::section_blend(ev, bi, &edges, &sections);
                let built = match quick || edges.len() > super::blend_section::MANY_LOFTS {
                    true => by_sections(ev),
                    false => super::blend_section::with_tools_work(super::blend_section::ONE_BOOLEAN_WORK, || by_sections(ev)),
                };
                if built.is_ok() {
                    continue;
                }
                // (Its failure isn't the chamfer's: OCCT's error stands, qa's CHAMFER-SAYS-FILLET.)
                if let k::ChamferSpec::Equal(d) = spec
                    && matches!(super::blend_section::planar_chamfer_cut(ev, bi, &edges, d), Ok(true))
                {
                    continue;
                }
                match quick.then(|| k::chamfer_checked(&body.shape, &shapes, spec, &reference)) {
                    Some(Ok(r)) => r,
                    // (An equal-distance one, the same.)
                    _ if !quick && matches!(super::blend_section::rim_chamfer_cut(ev, bi, &edges, spec, &reference), Ok(true)) => continue,
                    // An arch's rim arc (asm-isaac-ball's e54410 Chamfer 1): the section revolved, run on round the axis.
                    _ if matches!(super::blend_section::arc_chamfer_run_on(ev, bi, &edges, spec, &reference, false), Ok(true)) => continue,
                    _ => match (!quick).then(|| k::chamfer_from_other_starts(&body.shape, &shapes, spec, &reference).ok()).flatten() {
                        Some(r) => r,
                        // A body failing for no reason Onshape names waits on the others: one its chamfer is too wide
                        // for says so (cli-draft-hang's Chamfer 3, live "Distance of chamfer on face too large.").
                        None if !e.to_string().contains("chamfer distance too large") => {
                            failed.get_or_insert(chamfer_failed(e));
                            continue;
                        }
                        None => return Err(chamfer_failed(e)),
                    },
                }
            }
        };
        if matches!(spec, k::ChamferSpec::Equal(_)) && chains_overlap(&body.shape, &edges, &shapes, spec, &res)? {
            return err("Overlapping chamfers.");
        }
        // OCCT's chamfer of straight concave edges taking material off (asm-isaac-ball's a2e4a2 Chamfer 2, 568 mm³ where
        // live adds 40.31): the corners filled as live's.
        // (Its own failures leave OCCT's: cli-draft-hang's Chamfer 4, faces it can't orient.)
        if super::blend_section::concave_planar_lines(&body.shape, &edges).unwrap_or(false)
            && res.shape.volume()? < body.shape.volume()?
            && super::blend_section::planar_concave_chamfer(ev, bi, &edges, spec, &reference).unwrap_or(false)
        {
            continue;
        }
        // (Through a thin wall into the hollow behind it: cut, so the hollow opens.)
        if super::thin_wall::reaches_through(&body.shape, &res, &edges, r1.max(r2))? {
            let mut cut = sections.clone();
            if let Some(r) = &mut cut.reference {
                r.stopped = true;
            }
            super::blend_section::section_blend(ev, bi, &edges, &cut).map_err(|e| blend_failed("Failed to chamfer selections.", e.message))?;
            continue;
        }
        let names = body.shape_names();
        let face_names = ev.name_result(&[&names], &res.history, &res.shape, &BTreeMap::new(), Some(&blend_role));
        let (shape, face_names) = match joined_edges(&res) {
            Some(j) => {
                let named = ev.name_result(&[&crate::regen::eval::names_for(&res.shape, face_names)], &j.history, &j.shape, &BTreeMap::new(), None);
                (j.shape, named)
            }
            None => (res.shape, face_names),
        };
        // (Where the edges can't be turned round, or turned they break the body, it stays as built: cf-surface-pattern's
        // Chamfer 2 failed.)
        let shape = blend_edge_senses(&shape, &face_names, ev.feature).ok().flatten().filter(|s| s.is_valid()).unwrap_or(shape);
        ev.replace_body(bi, shape, face_names);
        // (Live's, however slight the turn; what can't be cut stays sharp, as OCCT's.)
        if let k::ChamferSpec::Equal(d) = spec {
            let shallow = shallow_convex_edges(&body.shape, &edges);
            if !shallow.is_empty() && !super::shallow_chamfer::cut_shallow(ev, bi, &body, &edges, &shallow, d).unwrap_or(false) {
                log::debug!("{}: a shallow edge left sharp beside the others", ev.name);
            }
        }
    }
    if let Some(e) = failed {
        return Err(e);
    }
    // Never an empty body: a chamfer far larger than its part can take every face, which live fails.
    if touched.iter().any(|&bi| ev.ctx.bodies.get(bi).is_some_and(|b| b.shape.count(ShapeType::Solid) == 0 || b.shape.count(ShapeType::Face) == 0)) {
        return err("Failed to chamfer selections.");
    }
    Ok(())
}

/// The edges between `feature`'s blend faces and the faces they meet running as those faces' loops run them, against
/// the blend face's (live core infento-chamfer-sense-1121: the chamfer of a hole's rim turns the end face's edge round,
/// a pattern along it goes +y; the hole face's edge keeps its way).
/// None where none needs turning.
fn blend_edge_senses(shape: &Shape, faces: &[Name], feature: crate::reference::FeatureId) -> FResult<Option<Shape>> {
    use crate::reference::TopoName;
    let ours = |f: u32| faces.get(f as usize).is_some_and(|n| matches!(&**n, TopoName::Face { feature: g, role: Role::Blend(_) } if *g == feature));
    let (all, edges) = (shape.faces(), shape.edges());
    let mut flip = Vec::new();
    for (e, fs) in shape.edge_faces()?.iter().enumerate() {
        let &[a, b] = fs.as_slice() else { continue };
        let neighbour = match (ours(a), ours(b)) {
            (true, false) => b,
            (false, true) => a,
            _ => continue,
        };
        if all[neighbour as usize].edge_orientation_in(&edges[e])? == k::Orientation::Reversed {
            flip.push(edges[e].clone());
        }
    }
    if flip.is_empty() {
        return Ok(None);
    }
    Ok(Some(k::reverse_edge_curves(shape, &flip)?))
}

/// A chamfer OCCT reads otherwise than Onshape (see `blend_section::ChamferSides`) as two distances, where its edges' sections are
/// the same along them and all come to the same distances. None where OCCT reads it as Onshape does, or can't be told.
fn two_offsets(ev: &EvalCtx, body: &crate::regen::context::Body, edges: &[usize], sides: super::blend_section::ChamferSides, flipped: &BTreeSet<usize>) -> FResult<Option<(k::ChamferSpec, Vec<k::Shape>)>> {
    let reference = distance_one_faces(ev, body, edges, ev.query("entities"), flipped, ev.bool("oppositeDirection"))?;
    Ok(sides_as_offsets(&body.shape, edges, &reference, sides)?.map(|spec| (spec, reference)))
}

/// A chamfer's sides as Onshape measures them (see `blend_section::ChamferSides`) read as two distances on `reference`
/// (each edge's Distance 1 face) and the other face, where its edges' sections are the same along them and all come to
/// the same distances. None where OCCT reads it as Onshape does, or can't be told.
pub fn sides_as_offsets(shape: &k::Shape, edges: &[usize], reference: &[k::Shape], sides: super::blend_section::ChamferSides) -> FResult<Option<k::ChamferSpec>> {
    if reference.len() != edges.len() {
        return Ok(None);
    }
    let adjacency = shape.edge_faces()?;
    let mut offsets: Option<[f64; 2]> = None;
    for (&e, r) in edges.iter().zip(reference) {
        let Some(&[a, b]) = adjacency.get(e).map(|f| f.as_slice()) else { return Ok(None) };
        let (fa, fb) = (shape.sub_shape(ShapeType::Face, a as usize)?, shape.sub_shape(ShapeType::Face, b as usize)?);
        let other = if fa.is_same(r) { fb } else { fa };
        let d = match super::blend_section::chamfer_offsets(shape, e, [r, &other], sides)? {
            Some(Some(d)) => d,
            // OCCT reads it as Onshape does (a mix of edges: OCCT's reading for now).
            _ => return Ok(None),
        };
        if offsets.is_some_and(|o| (o[0] - d[0]).abs().max((o[1] - d[1]).abs()) > 1e-9 * d[0].max(d[1])) {
            return Ok(None);
        }
        offsets = Some(d);
    }
    Ok(offsets.map(|[d0, d1]| k::ChamferSpec::TwoDistances(d0, d1)))
}

/// Onshape's entity order of faces (its deterministic ids, live G37): faces of
/// earlier features first; within a feature that sweeps profiles, the side of
/// the first profile segment, the start cap, the end cap, then the other sides
/// in profile order (G30's block drawn (0,0)→(40,0)→(40,20)→(0,20): front,
/// bottom, top, right, back, left). Other faces follow in name order.
pub fn face_order(ev: &EvalCtx, body: &crate::regen::context::Body, face: &Name) -> (usize, u8, Name) {
    face_order_in(ev, body, face, None)
}

/// [`face_order`], each profile loop's first side its own (`adjacency`: the body's edge faces; the sides of one loop
/// are those beside the caps this side borders): a feature's several pins each measure from their side (live
/// c2-fan-blade-sweep's connector: four 0.7 mm pins, Chamfer 1's 0.4 mm down each pin's sides).
fn face_order_in(ev: &EvalCtx, body: &crate::regen::context::Body, face: &Name, adjacency: Option<&[Vec<u32>]>) -> (usize, u8, Name) {
    use crate::reference::{Source, TopoName};
    // A custom feature's face: its operation's face inside it (`Generated` of it) ranks as that operation's does (the
    // Spur gear's tip cylinder, its blank extrude's side, before its end cap: asm-hand-drill-pinslot's gear chamfers).
    let op_face = |n: &Name| match n.root() {
        TopoName::Face { feature, role: Role::Generated(inner) } => match &**inner {
            TopoName::Face { feature: op, role } => Some((*feature, *op, role.clone())),
            _ => Some((*feature, *feature, Role::Generated(inner.clone()))),
        },
        TopoName::Face { feature, role } => Some((*feature, *feature, role.clone())),
        _ => None,
    };
    let Some((feature, op, role)) = op_face(face) else { return (usize::MAX, 4, face.clone()) };
    let position = ev.features.iter().position(|f| f.id == feature).unwrap_or(usize::MAX);
    let side_of = |n: &Name| match op_face(n) {
        Some((f, o, Role::Side(src))) if f == feature && o == op => Some(src),
        _ => None,
    };
    let is_cap = |n: &Name| matches!(op_face(n), Some((f, o, Role::CapStart(_) | Role::CapEnd(_))) if f == feature && o == op);
    let first_side = || {
        let loop_sides = adjacency.and_then(|adj| {
            let me = body.faces.iter().position(|n| n == face)?;
            let beside = |f: usize| -> Vec<usize> {
                adj.iter().filter(|fs| fs.contains(&(f as u32))).flat_map(|fs| fs.iter().map(|&g| g as usize)).filter(|&g| g != f).collect()
            };
            let caps: Vec<usize> = beside(me).into_iter().filter(|&g| is_cap(&body.faces[g])).collect();
            caps.iter().flat_map(|&c| beside(c)).filter_map(|g| side_of(&body.faces[g])).min()
        });
        loop_sides.or_else(|| body.faces.iter().filter_map(side_of).min())
    };
    // The first side stays the profile's first segment's: gone from the body it leaves none first, and merged into
    // another face it still is (live2 hm1226-chmerge).
    let is_first = |src: &Source| match src {
        Source::Sketch { sketch, entity, .. } if !body.faces.contains(face) => !older_in_loop(ev, *sketch, *entity),
        Source::Sketch { sketch, entity, .. } => first_side().as_ref() == Some(src) && !older_in_loop(ev, *sketch, *entity),
        _ => first_side().as_ref() == Some(src),
    };
    let class = match &role {
        Role::Side(src) if is_first(src) => 0,
        Role::CapStart(_) => 1,
        Role::CapEnd(_) => 2,
        Role::Side(_) => 3,
        _ => 4,
    };
    (position, class, face.clone())
}

/// Whether the profile loop of sketch curve `entity` has a curve drawn before it (one that bounds a single region: a side
/// between two extruded regions was never made).
fn older_in_loop(ev: &EvalCtx, sketch: crate::reference::FeatureId, entity: u32) -> bool {
    let Some(s) = ev.ctx.sketch_holding(sketch, entity) else { return false };
    let id = noshape_sketch::EntityId(entity);
    let bounds_one = |e| s.regions.iter().filter(|r| r.entities().contains(&e)).count() == 1;
    let loops = s.regions.iter().flat_map(|r| std::iter::once(&r.outer).chain(&r.holes));
    loops.filter(|l| l.sources.iter().any(|x| x.entity == id)).any(|l| l.sources.iter().any(|x| x.entity < id && bounds_one(x.entity)))
}

/// Whether a rim's direction is flipped (its first edge `edges[i]`): an odd number of its edges (those between the same
/// two faces) overridden, or Opposite direction.
fn rim_flipped(shape: &k::Shape, edges: &[usize], i: usize, overrides: &BTreeSet<usize>, opposite: bool) -> bool {
    let ef = shape.edge_faces().unwrap_or_default();
    let pair = |e: usize| ef.get(e).map(|f| {
        let mut f = f.clone();
        f.sort_unstable();
        f
    });
    let mine = pair(edges[i]);
    let flips = edges.iter().filter(|&&e| pair(e) == mine && overrides.contains(&e)).count();
    (flips % 2 == 1) != opposite
}

/// V2211_CHAMFER_IMPROVEMENTS: a chamfer made before measures Distance 1 on the face left of its edge (live2
/// chamfer-side-1226: 40 cells over V1803-V2210, two runs).
const CHAMFER_OLDER_FACE_VERSION: u32 = 2211;

/// Which of an extrusion edge's two `faces` lies on its left, seen from outside along it: a cap's edge runs as its sketch
/// curve is drawn, one between two sides against the extrude's direction. None for other edges (not measured in live).
fn left_face(ev: &EvalCtx, body: &crate::regen::context::Body, edge: usize, faces: [usize; 2]) -> Option<usize> {
    use crate::reference::{Source, TopoName};
    let role = |f: usize| match body.faces[f].root() {
        TopoName::Face { feature, role } => Some((*feature, role)),
        _ => None,
    };
    let is_cap = |r: &Role| matches!(r, Role::CapStart(_) | Role::CapEnd(_));
    let extruded = |id| ev.features.iter().any(|f| f.id == id && f.type_id == "extrude" && matches!(f.params.enum_("operationType"), "NEW" | "ADD" | ""));
    let face = |f: usize| body.shape.sub_shape(ShapeType::Face, f).ok();
    let info = body.shape.sub_shape(ShapeType::Edge, edge).ok()?;
    let ends = info.edge_info().ok()?;
    let t = 0.5 * (ends.first_param + ends.last_param);
    let (p, tangent) = (info.point_at(t).ok()?, info.tangent_at(t).ok()?);
    let ((fa, ra), (fb, rb)) = (role(faces[0])?, role(faces[1])?);
    if fa != fb || !extruded(fa) {
        return None;
    }
    let along = match (ra, rb) {
        (cap, Role::Side(Source::Sketch { sketch, entity, .. })) | (Role::Side(Source::Sketch { sketch, entity, .. }), cap) if is_cap(cap) => {
            let s = ev.ctx.sketch_holding(*sketch, *entity)?;
            let id = noshape_sketch::EntityId(*entity);
            match s.sketch.curve(id)? {
                noshape_sketch::Curve2::Line { a, b } => s.frame.to_world(b) - s.frame.to_world(a),
                noshape_sketch::Curve2::Circle { center, .. } | noshape_sketch::Curve2::Arc { center, .. } => {
                    let around = s.frame.normal.cross(p - s.frame.to_world(center));
                    if s.sketch.entity(id)?.clockwise { -around } else { around }
                }
                _ => return None,
            }
        }
        (Role::Side(_), Role::Side(_)) => (0..body.faces.len()).find_map(|f| match role(f)? {
            (o, r) if o == fa && is_cap(r) => {
                let cap = face(f)?;
                let out = cap.normal_at_point(cap.centroid().ok()?).ok()?;
                Some(if matches!(r, Role::CapStart(_)) { out } else { -out })
            }
            _ => None,
        })?,
        _ => return None,
    };
    let along = if along.dot(tangent) < 0.0 { -tangent } else { tangent }.try_normalize()?;
    let step = 1e-4 * body.shape.bounding_box(false).ok()?.diagonal();
    (0..2).find(|&k| {
        face(faces[k]).is_some_and(|f| {
            f.normal_at_point(p).is_ok_and(|n| f.contains_point(p + n.normalize().cross(along) * step, step * 1e-2).unwrap_or(false))
        })
    })
}

/// The face each edge's Distance 1 (or the distance of Distance and angle) is
/// measured on, as Onshape picks it (live G30/G37): the edge's first face in
/// Onshape's entity order; along a chain of connected edges the one `picked`
/// first decides (live hm1226-chmerge-c) and the others keep to the same side of it; a direction
/// override flips its whole chain, Opposite direction every edge.
pub fn distance_one_faces(ev: &EvalCtx, body: &crate::regen::context::Body, edges: &[usize], picked: &[crate::reference::Reference], overrides: &BTreeSet<usize>, opposite: bool) -> FResult<Vec<k::Shape>> {
    let adjacency = body.shape.edge_faces()?;
    let faces: Vec<[usize; 2]> = edges
        .iter()
        .filter_map(|&e| match adjacency.get(e).map(|f| f.as_slice()) {
            Some(&[a, b]) if a != b => Some([a as usize, b as usize]),
            _ => None,
        })
        .collect();
    if faces.len() != edges.len() {
        // A sheet's boundary edges: the kernel's default.
        return Ok(Vec::new());
    }
    // A face merged of two features' faces counts as the older one's (live hm1226-chmerge).
    let keys: BTreeMap<usize, (usize, u8, Name)> = faces
        .iter()
        .flatten()
        .map(|&f| {
            let own = face_order_in(ev, body, &body.faces[f], Some(&adjacency));
            let merged = ev.ctx.bodies.merged_into(&body.faces[f]);
            (f, merged.iter().map(|n| face_order_in(ev, body, n, Some(&adjacency))).fold(own, Ord::min))
        })
        .collect();
    let key = |f: usize| &keys[&f];
    let ends: Vec<[glam::DVec3; 2]> = edges
        .iter()
        .map(|&e| body.shape.sub_shape(ShapeType::Edge, e).and_then(|s| s.edge_info()).map(|i| [i.start, i.end]))
        .collect::<Result<_, _>>()?;
    let touch = |i: usize, j: usize| ends[i].iter().any(|p| ends[j].iter().any(|q| p.distance(*q) < 1e-7));
    let older = |i: usize| if key(faces[i][0]) <= key(faces[i][1]) { 0 } else { 1 };
    let by_left = super::solid_a::feature_version(ev.params.text("asVersion")).is_some_and(|v| v < CHAMFER_OLDER_FACE_VERSION);
    let left: Vec<Option<usize>> = (0..edges.len()).map(|i| if by_left { left_face(ev, body, edges[i], faces[i]) } else { None }).collect();
    let first = |i: usize| left[i].unwrap_or_else(|| older(i));
    let mut side: Vec<Option<usize>> = vec![None; edges.len()];
    let mut order: Vec<usize> = (0..edges.len()).collect();
    // Edges in Onshape's order, approximated by their faces' order.
    order.sort_by_cached_key(|&i| {
        let (a, b) = (key(faces[i][0]), key(faces[i][1]));
        if a <= b { (a, b) } else { (b, a) }
    });
    let mut pick: BTreeMap<usize, usize> = BTreeMap::new();
    for (n, r) in picked.iter().enumerate() {
        for (_, e) in ev.resolve_edges(std::slice::from_ref(r)).into_iter().filter(|(b, _)| ev.ctx.bodies[*b].id == body.id) {
            pick.entry(e).or_insert(n);
        }
    }
    order.sort_by_key(|&i| (left[i].is_none(), pick.get(&edges[i]).copied().unwrap_or(usize::MAX)));
    for &start in &order {
        if side[start].is_some() {
            continue;
        }
        side[start] = Some(first(start));
        let mut chain = vec![start];
        let mut stack = vec![start];
        while let Some(i) = stack.pop() {
            let mine = faces[i][side[i].unwrap_or(0)];
            for j in 0..edges.len() {
                if side[j].is_some() || !touch(i, j) {
                    continue;
                }
                // Through the face the two edges share: the same side.
                let shared = faces[i].iter().find(|f| faces[j].contains(f));
                side[j] = Some(match shared {
                    Some(&s) => {
                        let on_shared = mine == s;
                        let at = faces[j].iter().position(|&f| f == s).unwrap_or(0);
                        if on_shared { at } else { 1 - at }
                    }
                    None => first(j),
                });
                chain.push(j);
                stack.push(j);
            }
        }
        let flips = chain.iter().filter(|&&i| overrides.contains(&edges[i])).count();
        if flips % 2 == 1 {
            for &i in &chain {
                side[i] = side[i].map(|s| 1 - s);
            }
        }
    }
    (0..edges.len())
        .map(|i| {
            let s = side[i].unwrap_or(0);
            let s = if opposite { 1 - s } else { s };
            Ok(body.shape.sub_shape(ShapeType::Face, faces[i][s])?)
        })
        .collect()
}

/// Whether an inward wall of `t` from a removed planar face overlaps another: the wall below it (the part no deeper than
/// `t`) or two side walls (the part narrower than `2 t` across). Live then lists the faces to remove red and marks the
/// field (mistake-shell-too-thick s6: a 10 mm block's top at 16 mm; mistakes-1125: a 30 mm wide block's bottom at
/// 16 mm; errors-1123), but not for a cylinder's top at its radius, its side or an outward ellipse (qa sh124).
fn walls_overlap(part: &k::Shape, removed: &[k::Shape], t: f64) -> bool {
    let points: Vec<DVec3> = part.vertices().iter().filter_map(|v| v.vertex_point().ok()).collect();
    let Ok(bb) = part.bounding_box(true) else { return false };
    let across = bb.max - bb.min;
    removed.iter().filter_map(|f| f.face_plane().ok().flatten()).any(|pl| {
        let n = pl.unit_normal();
        let depth = points.iter().map(|p| (pl.origin - *p).dot(n)).fold(0.0, f64::max);
        depth <= t * (1.0 + 1e-9) || (0..3).any(|i| n[i].abs() < 0.5 && 2.0 * t > across[i] * (1.0 + 1e-6))
    })
}

/// A convex cylinder face all round its axis: a boss's or a rod's whole side.
fn closed_boss_wall(f: &k::Shape) -> bool {
    let Ok(k::Surface::Cylinder { origin, axis, .. }) = f.face_surface() else { return false };
    let Ok([u0, u1, v0, v1]) = f.uv_bounds() else { return false };
    if u1 - u0 < std::f64::consts::TAU - 1e-9 {
        return false;
    }
    let (u, v) = (0.5 * (u0 + u1), 0.5 * (v0 + v1));
    let (Ok(p), Ok(n)) = (f.point_at_uv(u, v), f.normal_at_uv(u, v)) else { return false };
    let a = axis.normalize();
    let d = p - origin;
    n.dot(d - a * d.dot(a)) > 0.0
}

pub fn shell(ev: &mut EvalCtx) -> FResult<()> {
    let t = ev.length("thickness")?;
    if t <= 0.0 {
        return crate::regen::eval::err_at(&["thickness"], "Error regenerating: a parameter is out of range.");
    }
    let side = if ev.bool("oppositeDirection") { k::ShellSide::Outside } else { k::ShellSide::Inside };
    let mut groups: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    if ev.bool("isHollow") {
        for bi in ev.resolve_bodies(ev.query("parts")) {
            groups.insert(bi, vec![]);
        }
    } else {
        for (bi, fi) in ev.resolve_faces(ev.query("entities")) {
            groups.entry(bi).or_default().push(fi);
        }
    }
    if groups.is_empty() {
        // std shell.fs: SHELL_SELECT_PARTS / SHELL_SELECT_FACES, the field marked.
        return if ev.bool("isHollow") { crate::regen::eval::err_at(&["parts"], "Select parts to hollow.") } else { crate::regen::eval::err_at(&["entities"], "Select faces to remove.") };
    }
    for (bi, faces) in groups.into_iter().rev() {
        let body = ev.ctx.bodies[bi].clone();
        let mut shapes: Vec<k::Shape> = faces.iter().filter_map(|f| body.shape.sub_shape(ShapeType::Face, *f).ok()).collect();
        // A boss's whole wall (two loops) can't open the part without cutting off its cap: removed alone it is an
        // error, with another face removed it stays, unless that face is next to it (live sh124-cyl-side; sweep seed
        // 1223's Shell 2; seed 117's rim, three loops, opens with the top; DECISIONS 12-09).
        // (Live's two loops: ours joins them by the seam into one wire.)
        let boss = |f: &k::Shape| closed_boss_wall(f) && f.wires().len() == 1;
        if side == k::ShellSide::Inside && shapes.iter().any(boss) {
            if shapes.iter().all(boss) {
                ev.error_bodies.push(body.id.clone());
                return Err(crate::regen::eval::FeatureError::new("Could not shell part with selections."));
            }
            let next_to = |f: &k::Shape, g: &k::Shape| !f.is_same(g) && f.edges().iter().any(|e| g.edges().iter().any(|d| d.is_same(e)));
            let kept: Vec<bool> = shapes.iter().map(|f| boss(f) && !shapes.iter().any(|g| next_to(f, g))).collect();
            shapes = shapes.into_iter().zip(kept).filter(|(_, k)| !k).map(|(f, _)| f).collect();
        }
        // A failed shell marks the whole part, highlighted in place (std: the shelled body is the error entity; live
        // feedback-gaps item 5).
        let res = match shell_part(&body.shape, &shapes, t, side) {
            Ok(r) => r,
            Err(mut e) => {
                ev.error_bodies.push(body.id.clone());
                if side == k::ShellSide::Inside && e.message == "Could not shell part with selections." && walls_overlap(&body.shape, &shapes, t) {
                    ev.error_refs = ev.query("entities").to_vec();
                    e.faulty = vec!["entities"];
                }
                return Err(e);
            }
        };
        let names = body.shape_names();
        let offset_role = |n: &Name| Role::Offset(n.clone());
        let face_names = ev.name_result(&[&names], &res.history, &res.shape, &BTreeMap::new(), Some(&offset_role));
        ev.replace_body(bi, res.shape, face_names);
    }
    Ok(())
}

/// Whether edges `es` of `shape` are one chain: connected through their vertices, no vertex on more than two of them.
fn single_chain(shape: &k::Shape, es: &[usize]) -> bool {
    fn root(p: &mut [usize], i: usize) -> usize {
        if p[i] == i {
            i
        } else {
            let r = root(p, p[i]);
            p[i] = r;
            r
        }
    }
    let mut degree: BTreeMap<usize, usize> = BTreeMap::new();
    let mut parent: Vec<usize> = (0..es.len()).collect();
    let mut first: BTreeMap<usize, usize> = BTreeMap::new();
    for (i, &e) in es.iter().enumerate() {
        let Ok(edge) = shape.sub_shape(ShapeType::Edge, e) else { return true };
        let mut vs: Vec<usize> = edge.vertices().iter().filter_map(|v| shape.index_of(v, ShapeType::Vertex)).collect();
        vs.sort_unstable();
        vs.dedup();
        for v in vs {
            *degree.entry(v).or_default() += 1;
            match first.get(&v) {
                Some(&j) => {
                    let (a, b) = (root(&mut parent, i), root(&mut parent, j));
                    parent[a] = b;
                }
                None => {
                    first.insert(v, i);
                }
            }
        }
    }
    degree.values().all(|&d| d <= 2) && (0..es.len()).all(|i| root(&mut parent, i) == root(&mut parent, 0))
}

/// Shell `part` (faces `removed`; none: hollow), as Shell and std's opShell do: offsets extend until they meet,
/// vanishing faces disappear and overlapping walls merge (crates/kernel/cpp/shell.cpp); "Could not shell part with
/// selections." when it fails, breaks the part (live qa5 P1-5: never the slivers) or, inward with faces removed, its
/// walls reach half the part or more and nothing is removed (live 1765: a 40 mm cube at 20 / 20.1 / 25 mm; 19.9 mm
/// leaves a 0.2 mm pocket).
pub fn shell_part(part: &k::Shape, removed: &[k::Shape], t: f64, side: k::ShellSide) -> Result<k::OpResult, crate::regen::eval::FeatureError> {
    let failed = || crate::regen::eval::FeatureError::new("Could not shell part with selections.");
    let res = k::shell_solid(part, removed, t, side, k::ShellMethod::Auto).map_err(|e| blend_failed("Could not shell part with selections.", e))?;
    // (Walls that just touch along a sheet: the part as it is, live shell-walls-touch-1224.)
    if k::last_shell_path() == "touch" {
        return Ok(res);
    }
    if res.shape.count(ShapeType::Solid) > part.count(ShapeType::Solid).max(1) || !shell_is_whole(part, removed, &res.shape, t) {
        return Err(failed());
    }
    // (Opened where a removed face's own point is off the result: no volumes integrated, 80-170 ms each on a swept
    // hose, dx 11-04; they decide only where every removed face still lies on it, as a strip narrower than the wall.)
    let opened = || {
        removed.iter().any(|f| {
            super::helpers_a::inner_point(f).is_some_and(|p| !on_faces(&res.shape, p, t * 1e-3))
        })
    };
    let volume = |s: &k::Shape| k::volume_properties(s).map_or(0.0, |p| p.mass);
    // (Both checks need the result within 1% of the part. The exact volumes integrate every offset B-spline face,
    // 0.75 s of the impeller loft's Shell Gehäuse's 0.9 s on the Mac (live 29 ms); OCCT's plain Gauss estimates, a
    // few ms, tell a result well under the part (under 90%) without them.)
    let estimate = |s: &k::Shape| k::volume_estimate(s).ok().filter(|v| v.is_finite() && *v > 0.0);
    let well_under = || matches!((estimate(&res.shape), estimate(part)), (Some(r), Some(p)) if r < 0.9 * p);
    if side != k::ShellSide::Inside || removed.is_empty() || well_under() {
        return Ok(res);
    }
    if !opened() && volume(&res.shape) >= volume(part) * (1.0 - 1e-9) {
        return Err(failed());
    }
    if volume(&res.shape) > volume(part) * 0.99 && !removes_a_cavity(part, removed, &res.shape, t) {
        return Err(failed());
    }
    Ok(res)
}

/// Whether what an inward shell took away holds a cavity: a piece as far as the wall from every face the shell keeps,
/// as a cavity bounded by the walls' offsets is (live cli-fillet2-segv's Shell 2: a 19.9 mm wall in a 20 mm plate
/// fails; ours shaved 0.1 mm slivers touching the kept faces off it). Only checked where little went (under 1% of the
/// part): one Boolean, at the working scale (qa's cli-suppress-segv Shell 2: in metres OCCT's builder failed after
/// 0.5 s and the Shell passed on that alone; scaled, 0.3 s, its 0.0016 mm³ slivers). A cavity in the cut as it first
/// comes is one, however wrong the rest of it: made right, it took seven more cuts to the same answer
/// (c2-config-parts-links, 1 mm: 2.0 s for 0.9, SHELL-LINKS-SPEED-0112).
fn removes_a_cavity(part: &k::Shape, removed: &[k::Shape], result: &k::Shape, t: f64) -> bool {
    let scaled = k::BooleanOptions { scaled: true, ..Default::default() };
    let (parts, results) = (std::slice::from_ref(part), std::slice::from_ref(result));
    let kept: Vec<k::Shape> = part.faces().into_iter().filter(|f| !removed.iter().any(|r| r.is_same(f))).collect();
    let kept = k::Shape::compound(&kept);
    let cavity = |gone: &k::Shape| gone.solids().iter().any(|s| k::distance(s, &kept).map_or(true, |d| d.distance > t * 0.99));
    if let Ok(gone) = k::boolean(k::BooleanOp::Cut, parts, results, &k::BooleanOptions { unjudged: true, ..scaled }) {
        if cavity(&gone.shape) {
            return true;
        }
        if k::right_cut(parts, results, &gone) {
            return false;
        }
    }
    let Ok(gone) = k::boolean(k::BooleanOp::Cut, parts, results, &scaled).or_else(|_| k::cut(part, result)) else { return true };
    cavity(&gone.shape)
}

/// Whether a shell result is the whole shelled part, not what is left of a
/// broken one (macOS arm64 builds a single 101.7 mm³ sliver for the part of
/// qa_regressions::shell_that_breaks_the_part_fails where Linux fails): no
/// piece is thinner than the wall (its box is at least `t` every way, as a
/// wall of thickness `t` is), and every face the shell keeps still lies on
/// the result (a point inside it, within a thousandth of the wall).
fn shell_is_whole(part: &k::Shape, removed: &[k::Shape], result: &k::Shape, t: f64) -> bool {
    let thin = result.solids().iter().any(|s| {
        s.bounding_box(false).is_ok_and(|b| {
            let d = b.max - b.min;
            d.x.min(d.y).min(d.z) < 0.99 * t
        })
    });
    if thin {
        return false;
    }
    part.faces().iter().filter(|f| !removed.iter().any(|r| r.is_same(f))).all(|f| {
        let Some(p) = super::helpers_a::inner_point(f) else { return true };
        on_faces(result, p, t * 1e-3)
    })
}

/// Whether `p` lies within `tol` of a face of `shape`: the faces whose box holds it, each classified (BRepExtrema's
/// distance to the whole solid took ~25 ms a point on a swept hose: cf-hose-routing's Shell, 128 of its 160 ms).
fn on_faces(shape: &k::Shape, p: glam::DVec3, tol: f64) -> bool {
    shape.faces().iter().any(|f| {
        f.bounding_box(false).is_ok_and(|b| (b.min - glam::DVec3::splat(tol)).cmple(p).all() && p.cmple(b.max + glam::DVec3::splat(tol)).all()) && f.contains_point(p, tol).unwrap_or(false)
    })
}

/// Full round fillet: the center faces between two parallel planar side
/// faces become a half cylinder tangent to both sides (radius = half the
/// distance between them).
fn full_round(ev: &mut EvalCtx) -> FResult<()> {
    use super::sheetmetal_util::plane_of;
    let s1 = ev.resolve_faces(ev.query("side1Face"));
    let s2 = ev.resolve_faces(ev.query("side2Face"));
    let center = ev.resolve_faces(ev.query("centerFaces"));
    // Onshape's opFullRoundFillet messages (FULL_ROUND_SELECT_FACES,
    // FULL_ROUND_COMMON_BODY); shapes it handles but we don't fail as
    // FILLET_FAILED.
    const UNSUPPORTED: &str = "Failed to fillet selections.";
    // (Live marks the first of the three still empty.)
    let empty = [("side1Face", s1.is_empty()), ("side2Face", s2.is_empty()), ("centerFaces", center.is_empty())].into_iter().find(|f| f.1);
    if let Some((param, _)) = empty {
        return crate::regen::eval::err_at(&[param], "Select a first side face, a second side face, and one or more faces to round.");
    }
    let (Some(&(b1, f1)), Some(&(b2, f2))) = (s1.first(), s2.first()) else { return err(UNSUPPORTED) };
    if b1 != b2 || center.iter().any(|c| c.0 != b1) {
        return err("Cannot use faces from more than one part or surface.");
    }
    let bi = b1;
    let body = ev.ctx.bodies[bi].clone();
    let face = |f: usize| body.shape.sub_shape(ShapeType::Face, f);
    let (Some((p1, n1)), Some((p2, n2))) = (plane_of(&face(f1)?), plane_of(&face(f2)?)) else {
        return err(UNSUPPORTED);
    };
    let cf = face(center[0].1)?;
    let tool = match cf.face_surface() {
        // A bore or boss between the sides: a half torus (live motor-mount-jack's Fillet 2).
        Ok(k::Surface::Cylinder { origin, axis, x_dir, radius }) if axis.normalize().cross(n1).length() < 1e-9 => {
            if n1.dot(n2) > -1.0 + 1e-7 {
                return err(UNSUPPORTED);
            }
            let w = (p2 - p1).dot(n1).abs();
            if w < 1e-9 {
                return err(UNSUPPORTED);
            }
            let r = w * 0.5;
            let faces: Vec<Shape> = center.iter().map(|c| face(c.1)).collect::<Result<_, _>>()?;
            let Some((tool, bore)) = coaxial_round_tool(&faces, k::Plane::new(origin, axis.normalize(), x_dir), radius, [p1, p2], r) else { return err(UNSUPPORTED) };
            // (A bore's: its sides and core on the plate's own planes and cylinder, OCCT's cut glued, 64 -> 32 ms. A
            // boss's glued comes out with its outer half torus one face, not OCCT's two: kept as it was.)
            return finish_full_round(ev, bi, &body, center[0].1, tool, bore);
        }
        _ => {
            // Planar sides and center along one direction (a rib, drafted or not): every section the circle tangent to
            // the three lines, a cylinder along the rib; the tool the section between the faces and the arc, extruded.
            let Some((cc, nc)) = plane_of(&cf) else { return err(UNSUPPORTED) };
            let Some(e) = n1.cross(nc).try_normalize() else { return err(UNSUPPORTED) };
            if n2.dot(e).abs() > 1e-9 {
                // A rib tapering along its length (live 2306 E): a cone.
                let faces: Vec<Shape> = center.iter().map(|c| face(c.1)).collect::<Result<_, _>>()?;
                let Some(tool) = tapered_round_tool(&faces, [(p1, n1), (p2, n2), (cc, nc)]) else { return err(UNSUPPORTED) };
                return finish_full_round(ev, bi, &body, center[0].1, tool, false);
            }
            // The section's plane: x along nc, y along e x nc, origin on the center face.
            let (ax, ay) = (nc, e.cross(nc));
            let to2 = |p: DVec3| glam::DVec2::new((p - cc).dot(ax), (p - cc).dot(ay));
            let n2d = |n: DVec3| glam::DVec2::new(n.dot(ax), n.dot(ay));
            // n_i . c + r = n_i . p_i for the three outward normals (the centre r inside each).
            let rows = [(n2d(n1), n2d(n1).dot(to2(p1))), (n2d(n2), n2d(n2).dot(to2(p2))), (n2d(nc), 0.0)];
            let m = glam::DMat3::from_cols(
                DVec3::new(rows[0].0.x, rows[1].0.x, rows[2].0.x),
                DVec3::new(rows[0].0.y, rows[1].0.y, rows[2].0.y),
                DVec3::ONE,
            );
            if m.determinant().abs() < 1e-12 {
                return err(UNSUPPORTED);
            }
            let sol = m.inverse() * DVec3::new(rows[0].1, rows[1].1, rows[2].1);
            let (c2, r) = (glam::DVec2::new(sol.x, sol.y), sol.z);
            if r.is_nan() || r <= 1e-9 {
                return err(UNSUPPORTED);
            }
            let to3 = |q: glam::DVec2| cc + ax * q.x + ay * q.y;
            let c3 = to3(c2);
            // Tangent points, and each side's line r past the center face (into the air: the section's top, so the
            // region doesn't pinch where the arc touches the center face), or half way to where the sides meet when
            // they meet sooner (the ridge's slopes 1.4 mm over its top: crossed, the tool cut the part in 3).
            let (t1, t2, tc) = (c3 + n1 * r, c3 + n2 * r, c3 + nc * r);
            let (a1, a2) = (n2d(n1), n2d(n2));
            let det = a1.x * a2.y - a1.y * a2.x;
            let apex = (det.abs() > 1e-12).then(|| (a1.dot(to2(p1)) * a2.y - a2.dot(to2(p2)) * a1.y) / det).filter(|x| *x > 0.0);
            let h = apex.map_or(r, |x| r.min(x / 2.0));
            let meet = |pi: DVec3, ni: DVec3| -> Option<DVec3> {
                let n = n2d(ni);
                (n.y.abs() > 1e-12).then(|| to3(glam::DVec2::new(h, (n.dot(to2(pi)) - n.x * h) / n.y)))
            };
            let (Some(q1), Some(q2)) = (meet(p1, n1), meet(p2, n2)) else { return err(UNSUPPORTED) };
            // Extent along the rib: the center faces' vertices.
            let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
            for &(_, f) in &center {
                for v in face(f)?.vertices() {
                    let d = (v.vertex_point()? - c3).dot(e);
                    lo = lo.min(d);
                    hi = hi.max(d);
                }
            }
            // The round touches each side on that face, not past its far edge (live ev1212-fillet-full-round s84: a
            // 30 mm wide block 10 mm tall fails, its fields red).
            let mid = e * (0.5 * (lo + hi));
            if !(face(f1)?.contains_point(t1 + mid, 1e-6)? && face(f2)?.contains_point(t2 + mid, 1e-6)?) {
                return err(UNSUPPORTED);
            }
            let margin = r * 1e-3;
            let start = |p: DVec3| p + e * (lo - margin);
            let wire = k::make_wire(&[
                k::make_line(start(t1), start(q1))?,
                k::make_line(start(q1), start(q2))?,
                k::make_line(start(q2), start(t2))?,
                k::make_arc_3pts(start(t2), start(tc), start(t1))?,
            ])?;
            let profile = k::make_face_from_wire(&wire, true)?;
            k::extrude(&profile, e * (hi - lo + 2.0 * margin))?.shape
        }
    };
    finish_full_round(ev, bi, &body, center[0].1, tool, false)
}

/// Cuts a full round's tool from the body, its faces named after the (first) center face; `glued` where the tool's
/// faces lie on the body's or don't cross them (OCCT's glue option).
fn finish_full_round(ev: &mut EvalCtx, bi: usize, body: &crate::regen::context::Body, center: usize, tool: Shape, glued: bool) -> FResult<()> {
    use super::sheetmetal_util::{body_named, tool_named};
    use crate::reference::TopoName;
    use std::sync::Arc;
    let feature = ev.feature;
    let key = body.faces[center].clone();
    let tool = tool_named(tool, |i| Arc::new(TopoName::face(feature, Role::Blend(Arc::new(TopoName::Split { parent: key.clone(), by: feature, ordinal: i as u16 })))));
    let part = body_named(body);
    let glue = if glued { k::Glue::Shift } else { k::Glue::Off };
    let res = k::boolean(k::BooleanOp::Cut, std::slice::from_ref(&part.shape), std::slice::from_ref(&tool.shape), &k::BooleanOptions { glue, ..Default::default() })?;
    let names = ev.name_result(&[&part.names, &tool.names], &res.history, &res.shape, &BTreeMap::new(), None);
    let shape = res.shape;
    let un = k::unify_same_domain(&shape)?;
    let rn = crate::regen::eval::names_for(&shape, names);
    let names = ev.name_result(&[&rn], &un.history, &un.shape, &BTreeMap::new(), None);
    ev.replace_body(bi, un.shape, names);
    Ok(())
}

/// The tool a full round takes off a rib whose planar sides and center don't run along one direction: the spheres
/// touching all three planes have their centres on a line from the planes' common point, so the round is the cone
/// they sweep (live 2306 E: a rib 10 → 6 wide, a CONE). The tool is the region above the plane of the cone's two
/// touch lines, between the sides and up past the center, less the cone; its ends past the center faces' vertices.
fn tapered_round_tool(center: &[Shape], planes: [(DVec3, DVec3); 3]) -> Option<Shape> {
    let m = glam::DMat3::from_cols(planes[0].1, planes[1].1, planes[2].1).transpose();
    if m.determinant().abs() < 1e-12 {
        return None;
    }
    let minv = m.inverse();
    let apex = minv * DVec3::new(planes[0].1.dot(planes[0].0), planes[1].1.dot(planes[1].0), planes[2].1.dot(planes[2].0));
    // n_i . c + r = n_i . p_i: c = apex + r w.
    let w = minv * DVec3::splat(-1.0);
    let [(_, n1), (_, n2), (pc, nc)] = planes;
    let along = (w - nc * w.dot(nc)).try_normalize()?;
    // The r at which each touch line passes each center vertex's station along the rib.
    let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
    for f in center {
        for v in f.vertices() {
            let at = (v.vertex_point().ok()? - apex).dot(along);
            for n in [n1, n2] {
                let per_r = (w + n).dot(along);
                if per_r.abs() < 1e-12 {
                    return None;
                }
                lo = lo.min(at / per_r);
                hi = hi.max(at / per_r);
            }
        }
    }
    if lo <= 0.0 {
        return None;
    }
    let margin = (hi - lo) * 1e-3;
    let (lo, hi) = (lo - margin, hi + margin);
    let touch = |n: DVec3, r: f64| apex + w * r + n * r;
    let up = hi;
    // A point on side i, on the plane `up` above the center, in the end plane through both touch points and nc.
    let corner = |n: DVec3, r: f64| -> Option<DVec3> {
        let (a, b) = (touch(n1, r), touch(n2, r));
        let ne = (b - a).cross(nc).try_normalize()?;
        let side_p = touch(n, r);
        let top_p = pc + nc * up;
        let mm = glam::DMat3::from_cols(n, nc, ne).transpose();
        (mm.determinant().abs() > 1e-12).then(|| mm.inverse() * DVec3::new(n.dot(side_p), nc.dot(top_p), ne.dot(a)))
    };
    let (t1l, t2l, t1h, t2h) = (touch(n1, lo), touch(n2, lo), touch(n1, hi), touch(n2, hi));
    let (q1l, q2l, q1h, q2h) = (corner(n1, lo)?, corner(n2, lo)?, corner(n1, hi)?, corner(n2, hi)?);
    let quad = |p: [DVec3; 4]| -> Option<Shape> { k::make_face_from_wire(&k::make_polyline(&p, true).ok()?, true).ok() };
    let faces = vec![
        quad([t1l, q1l, q2l, t2l])?,
        quad([t1h, t2h, q2h, q1h])?,
        quad([t1l, t1h, q1h, q1l])?,
        quad([t2l, q2l, q2h, t2h])?,
        quad([q1l, q1h, q2h, q2l])?,
        quad([t1l, t2l, t2h, t1h])?,
    ];
    let region = k::sew(&faces, 1e-9, true).ok()?.shape;
    // The cone: half angle from sin = 1 / |w|, apex to past both ends.
    let axis = w.normalize();
    let tan = (1.0 / (w.length_squared() - 1.0).max(1e-300)).sqrt();
    let (s0, s1) = (lo * w.length() * 0.5, hi * w.length() * 1.5 + hi);
    // Its seam toward the center (the other way the round came out in two faces).
    let x = (nc - axis * nc.dot(axis)).try_normalize()?;
    let cone = k::make_cone(&k::Plane::new(apex + axis * s0, axis, x), s0 * tan, s1 * tan, s1 - s0, std::f64::consts::TAU).ok()?;
    k::cut(&region, &cone).ok().map(|o| o.shape)
}

/// The tool a full round of a whole cylinder (`faces`, on `cyl`'s axis, radius `rc`) between two planes through
/// `sides` takes off: the ring from the cylinder to the torus' core circle, less the torus of radius `r`; outside the
/// cylinder for a bore, inside for a boss. `None` where the faces don't go all the way round or the boss is too thin.
fn coaxial_round_tool(faces: &[Shape], cyl: k::Plane, rc: f64, sides: [DVec3; 2], r: f64) -> Option<(Shape, bool)> {
    let turn: f64 = faces.iter().map(|f| f.uv_bounds().map_or(0.0, |b| b[1] - b[0])).sum();
    if turn < std::f64::consts::TAU - 1e-6 {
        return None;
    }
    let p = super::helpers_a::point_on_face(&faces[0])?;
    let (q, n) = super::helpers_a::face_normal_near(&faces[0], p)?;
    let radial = {
        let d = q - cyl.origin;
        d - cyl.normal * d.dot(cyl.normal)
    };
    let bore = n.dot(radial) < 0.0;
    let core = if bore { rc + r } else { rc - r };
    if core <= r * 1e-6 {
        return None;
    }
    let [z1, z2] = sides.map(|s| (s - cyl.origin).dot(cyl.normal));
    let (lo, hi) = (z1.min(z2), z1.max(z2));
    let margin = r * 1e-3;
    // One revolve of its meridian section (the ring's rectangle less the torus' half disc), no Booleans (motor-mount-
    // jack's Fillet 2: two of its three Booleans).
    let at = |rho: f64, z: f64| cyl.origin + cyl.x_dir * rho + cyl.normal * z;
    let mid = 0.5 * (lo + hi);
    let (rect, bulge) = if bore { (rc - margin, core - r) } else { (rc + margin, core + r) };
    let wire = k::make_wire(&[
        k::make_line(at(rect, lo - margin), at(core, lo - margin)).ok()?,
        k::make_line(at(core, lo - margin), at(core, lo)).ok()?,
        k::make_arc_3pts(at(core, lo), at(bulge, mid), at(core, hi)).ok()?,
        k::make_line(at(core, hi), at(core, hi + margin)).ok()?,
        k::make_line(at(core, hi + margin), at(rect, hi + margin)).ok()?,
        k::make_line(at(rect, hi + margin), at(rect, lo - margin)).ok()?,
    ])
    .ok()?;
    let profile = k::make_face_from_wire(&wire, true).ok()?;
    k::revolve(&profile, cyl.origin, cyl.normal, std::f64::consts::TAU).ok().map(|o| (o.shape, bore))
}

#[cfg(test)]
mod tests {
    use crate::display::BodyKind;
    use crate::reference::{BodyId, FeatureId, Role, TopoName};
    use crate::regen::context::Body;
    use noshape_kernel as k;
    use std::sync::Arc;

    /// A kernel's failure reads as Onshape's text; the feature's own messages stay (qa compat 11-19: knifehandle's
    /// Fillet 2 read "Geometry operation failed: invalid input: arc through 3 points failed (collinear points?)").
    #[test]
    fn a_kernel_failure_reads_as_onshape_text() {
        use crate::regen::eval::{FeatureError, KERNEL_FAILURE};
        let raw = FeatureError::new(format!("{KERNEL_FAILURE}invalid input: arc through 3 points failed (collinear points?)"));
        assert_eq!(super::in_onshape_words(Err(raw), "Failed to fillet selections.").unwrap_err().message, "Failed to fillet selections.");
        let own = FeatureError::new("Adjoining edge not filleted.");
        assert_eq!(super::in_onshape_words(Err(own), "Failed to fillet selections.").unwrap_err().message, "Adjoining edge not filleted.");
    }

    /// A channel's wall thinning to nothing where its floor, a round, rises tangent to the plate's top: the wall's top
    /// edge and the floor's arc on it fold back on each other at the tip, so tangent propagation stops there (asm-scissor-
    /// lift 9cbb0e's Fillet 18: live leaves the arcs sharp).
    #[test]
    fn tangent_propagation_stops_where_a_wall_thins_to_a_cusp() {
        use glam::DVec3;
        let plate = k::make_box_corners(DVec3::new(0.0, -0.01, -0.01), DVec3::new(0.03, 0.01, 0.0)).unwrap();
        let slot = k::make_box_corners(DVec3::new(0.005, -0.002, -0.004), DVec3::new(0.015, 0.002, 0.001)).unwrap();
        let round = k::make_cylinder(&k::Plane { origin: DVec3::new(0.015, -0.003, -0.004), x_dir: DVec3::X, normal: DVec3::Y }, 0.004, 0.006, std::f64::consts::TAU).unwrap();
        let opts = k::BooleanOptions::default();
        let tool = k::boolean(k::BooleanOp::Cut, &[slot], &[round], &opts).unwrap().shape;
        let shape = k::boolean(k::BooleanOp::Cut, &[plate], &[tool], &opts).unwrap().shape;
        let mid = |e: &k::Shape| {
            let i = e.edge_info().unwrap();
            e.point_at(0.5 * (i.first_param + i.last_param)).unwrap()
        };
        let edges = shape.edges();
        let find = |f: &dyn Fn(DVec3, &k::Shape) -> bool| edges.iter().position(|e| f(mid(e), e)).unwrap();
        let top = find(&|p, _| (p - DVec3::new(0.01, -0.002, 0.0)).length() < 1e-7);
        let arc = find(&|p, e| (p.y + 0.002).abs() < 1e-9 && p.x > 0.011 && p.z < -1e-4 && matches!(e.edge_curve(), Ok(k::Curve::Circle { .. })));
        let chain = super::propagate_tangent(&shape, &[top]);
        assert!(!chain.contains(&arc), "the floor's arc joined the wall's top edge's chain: {chain:?}");
        assert!(super::propagate_tangent(&shape, &[arc]).iter().all(|&e| e != top));
    }

    /// Two edges of one name (a bevel gear's tooth root): each found by its own ends, not the first one twice.
    #[test]
    fn a_variable_fillets_edge_of_a_shared_name_is_found_by_its_ends() {
        let shape = k::make_box(&k::Plane::xy(), 0.04, 0.02, 0.01).unwrap();
        let feature = FeatureId(1);
        let faces = (0..shape.count(k::ShapeType::Face)).map(|f| Arc::new(TopoName::Face { feature, role: Role::New(f as u32) })).collect();
        let mut body = Body::new(BodyId { feature, index: 0 }, "Part 1".into(), BodyKind::Solid, shape, faces, 0, feature);
        let shared = body.edges[3].clone();
        body.edges[7] = shared.clone();
        for e in [3usize, 7] {
            let info = body.shape.sub_shape(k::ShapeType::Edge, e).unwrap().edge_info().unwrap();
            assert_eq!(super::edge_named_at(&body, &shared, &[info.end, info.start]), Some(e));
        }
    }

    /// Live 04:16 (c2-hunting-knife's Fillet 7): a variable fillet over a tangent run, 3 mm, 0.25 mm, 0.25 mm, 3 mm at
    /// its vertices, smooth off: one law along the run (slope 0 where the flat tip span meets a side, 1.5 x the chord at
    /// the ends), so a side's radius at its fractions as live's (within its measure's ~0.03 mm), not the straight
    /// line of the side alone (1.625 at the middle).
    #[test]
    fn a_variable_runs_law_is_one_along_the_run_as_live() {
        let (side, tip) = (9.4528, 3.7);
        let total = 2.0 * side + tip;
        let law = super::law_hermite((3.0, 3.0), &mut vec![(side / total, 0.25), ((side + tip) / total, 0.25)], false);
        for (f, live) in [(0.1, 2.567), (0.25, 1.973), (0.5, 1.093), (0.75, 0.473), (0.9, 0.285)] {
            let r = super::hermite_at(&law, f * side / total);
            assert!((r - live).abs() < 0.03, "side at {f}: {r} mm, live {live}");
        }
    }

    /// Onshape G6, F4: x=0 → R1, 0.5 → R6, x=40 → R4, smooth off, sampled at x mm.
    #[test]
    fn variable_law_like_onshape() {
        let law = super::variable_law((1.0, 4.0), &mut vec![(0.5, 6.0)], false);
        let at = |law: &[(f64, f64)], t: f64| {
            let i = law.windows(2).position(|w| t <= w[1].0).unwrap_or(law.len() - 2);
            let (a, b) = (law[i], law[i + 1]);
            a.1 + (b.1 - a.1) * (t - a.0) / (b.0 - a.0)
        };
        for (x, r) in [(2.0, 1.7474), (5.0, 2.8353), (10.0, 4.4370), (15.0, 5.5697), (20.0, 5.9996), (25.0, 5.8276), (30.0, 5.3743), (35.0, 4.7338), (38.0, 4.2989)] {
            assert!((at(&law, x / 40.0) - r).abs() < 0.003, "x={x}: {} vs {r}", at(&law, x / 40.0));
        }
        // G6/G3(d): 0.25 → R3, the second span straight.
        let law = super::variable_law((1.0, 4.0), &mut vec![(0.25, 3.0)], false);
        for (x, r) in [(2.0, 1.4537), (5.0, 2.2079), (8.0, 2.8129), (10.0, 2.9997), (12.0, 3.0667), (20.0, 3.3333), (38.0, 3.9333)] {
            assert!((at(&law, x / 40.0) - r).abs() < 0.003, "x={x}: {} vs {r}", at(&law, x / 40.0));
        }
    }
}
