//! A round past a corner tighter than its ball, its ends running out (live fillet-tight-corner-1224: a block's top edges
//! with R4 between them, rounded at 4.5 and 6 mm without tangent propagation). Live rolls a ball of the corner's own
//! radius along the ridge where the two rounds cross. OCCT builds that corner too, but no ends that run out: so it
//! rounds a plain block with the same edges, made longer, and what the round took from the block is cut from the part.
use super::super::sheetmetal_util::{body_named, bool_named_with};
use super::*;

/// The part's flat face beside all of a chain's edges, square walls on its other side, and each edge's direction into it.
struct Rim {
    chain: Vec<ChainEdge>,
    normal: DVec3,
    inward: [DVec3; 2],
}

fn rim(shape: &Shape, edges: &[usize], r: f64) -> FResult<Option<Rim>> {
    let infos = edges.iter().map(|&e| Ok(shape.sub_shape(ShapeType::Edge, e)?.edge_info()?)).collect::<FResult<Vec<_>>>()?;
    let tight = |i: &k::EdgeInfo| matches!(i.curve, k::Curve::Circle { radius, .. } if radius < r * (1.0 - 1e-9));
    if edges.len() < 3 || !infos.iter().any(tight) || !infos.iter().all(|i| matches!(i.curve, k::Curve::Line { .. } | k::Curve::Circle { .. })) {
        return Ok(None);
    }
    let (faces, ef) = (shape.faces(), shape.edge_faces()?);
    let on_all = |f: &u32| edges.iter().all(|&e| ef[e].len() == 2 && ef[e].contains(f));
    let Some(top) = ef[edges[0]].iter().copied().find(|f| faces[*f as usize].is_planar() && on_all(f)) else { return Ok(None) };
    let chain = chain(shape, edges)?;
    let normal = faces[top as usize].normal_at_point(chain[0].start)?.normalize();
    let line = |c: &ChainEdge| matches!(c.shape.edge_info().map(|i| i.curve), Ok(k::Curve::Line { .. }));
    if !line(&chain[0]) || !line(&chain[chain.len() - 1]) {
        return Ok(None);
    }
    // (One smooth chain, turning one way round the face.)
    let mut inward = [DVec3::ZERO; 2];
    let mut turn = 0.0;
    for (i, c) in chain.iter().enumerate() {
        if i > 0 && ((chain[i - 1].end - c.start).length() > 1e-9 || tangent_dir(&chain[i - 1], false)?.dot(tangent_dir(c, true)?) < 1.0 - 1e-8) {
            return Ok(None);
        }
        let k::Curve::Circle { center, .. } = c.shape.edge_info()?.curve else { continue };
        let t = tangent_dir(c, true)?;
        let side = normal.cross(t).dot(center - c.start).signum();
        if turn * side < 0.0 {
            return Ok(None);
        }
        turn = side;
    }
    for (i, (c, start)) in [(&chain[0], true), (&chain[chain.len() - 1], false)].into_iter().enumerate() {
        inward[i] = normal.cross(tangent_dir(c, start)?).normalize() * turn;
    }
    for c in &chain {
        let info = c.shape.edge_info()?;
        let p = c.shape.point_at(0.5 * (info.first_param + info.last_param))?;
        let Some(&wall) = ef[c.index].iter().find(|f| **f != top) else { return Ok(None) };
        let n = faces[wall as usize].normal_at_point(p)?.normalize();
        let along = c.shape.tangent_at(0.5 * (info.first_param + info.last_param))?.normalize();
        let square = n.dot(normal).abs() < 1e-7;
        // (The part inside the turn, below the face.)
        let out = -normal.cross(along * if c.forward { 1.0 } else { -1.0 }) * turn;
        if !square || n.dot(out) < 1.0 - 1e-7 {
            return Ok(None);
        }
    }
    Ok(Some(Rim { chain, normal, inward }))
}

/// How far a round runs past its chain's free end `p` going `out`: off the part, or `None` where the part goes on there.
fn runs_out(shape: &Shape, p: DVec3, out: DVec3, into: DVec3, skip: usize, r: f64) -> FResult<Option<f64>> {
    let far = 2.0 * r;
    if let Some(next) = tangent_next(shape, p, out, skip) {
        return Ok(((next - p - out * (next - p).dot(out)).dot(into) > 1e-9).then_some(far));
    }
    let probe = p + out * r + into * (0.1 * r);
    Ok((shape.classify_point(probe, 1e-9)? == k::PointClass::Outside).then_some(far))
}

/// The rounds of `r` along `edges`, each of their chains with a corner tighter than `r`; whether there were any to make.
pub fn tight_corners_blend(ev: &mut EvalCtx, bi: usize, edges: &[usize], r: f64) -> FResult<bool> {
    let body = body_named(&ev.ctx.bodies[bi].clone());
    let mut tools = Vec::new();
    for run in chain_runs(&body.shape, edges)? {
        let run: Vec<usize> = run.iter().map(|e| e.0).collect();
        let Some(tool) = tight_tool(ev, bi, &run, r)? else { return Ok(false) };
        tools.push(tool);
    }
    let (after, names) = tools_boolean(|| bool_named_with(ev, k::BooleanOp::Cut, &body, &tools, &k::BooleanOptions::default()))?;
    if !after.is_valid() || after.count(ShapeType::Solid) != body.shape.count(ShapeType::Solid) {
        return Err(fail("the tight corners' cut is not one valid solid"));
    }
    ev.replace_body(bi, after, names);
    Ok(true)
}

/// What the round of `r` along one chain takes from the part, or `None` where the chain isn't one for this.
fn tight_tool(ev: &EvalCtx, bi: usize, edges: &[usize], r: f64) -> FResult<Option<NamedShape>> {
    let body = &ev.ctx.bodies[bi];
    let shape = &body.shape;
    let Some(Rim { chain, normal, inward }) = rim(shape, edges, r)? else { return Ok(None) };
    let last = &chain[chain.len() - 1];
    let ends = [(chain[0].start, -tangent_dir(&chain[0], true)?, chain[0].index), (last.end, tangent_dir(last, false)?, last.index)];
    let mut far = [DVec3::ZERO; 2];
    for (i, (p, out, index)) in ends.into_iter().enumerate() {
        let Some(run) = runs_out(shape, p, out, inward[i] - normal, index, r)? else { return Ok(None) };
        far[i] = p + out * run;
    }
    // The block: the face's outline along the chain, closed 1.5 radii behind its ends, as deep.
    let deep = 1.5 * r;
    let plane = k::Plane::new(chain[0].start, normal, tangent_dir(&chain[0], true)?);
    let flat = |p: DVec3| plane.to_local(p);
    let line = |a: DVec3, b: DVec3| k::Segment2d::Line { a: flat(a), b: flat(b) };
    let mut outline = Vec::new();
    let mut middles = Vec::new();
    for (i, c) in chain.iter().enumerate() {
        let (a, b) = (if i == 0 { far[0] } else { c.start }, if i + 1 == chain.len() { far[1] } else { c.end });
        let info = c.shape.edge_info()?;
        let mid = match info.curve {
            k::Curve::Circle { .. } => c.shape.point_at(0.5 * (info.first_param + info.last_param))?,
            _ => 0.5 * (a + b),
        };
        outline.push(match info.curve {
            k::Curve::Circle { .. } => k::Segment2d::Arc3 { a: flat(a), mid: flat(mid), b: flat(b) },
            _ => line(a, b),
        });
        middles.push(mid);
    }
    let behind = [far[0] + inward[0] * deep, far[1] + inward[1] * deep];
    outline.extend([line(far[1], behind[1]), line(behind[1], behind[0]), line(behind[0], far[0])]);
    let block = k::extrude(&k::make_face_2d(&plane, &outline, &[])?, -normal * deep)?.shape;
    let at = |p: DVec3| {
        let near = |e: &Shape| e.edge_info().and_then(|i| e.point_at(0.5 * (i.first_param + i.last_param))).is_ok_and(|q| (q - p).length() < 1e-8);
        block.edges().iter().position(near).ok_or_else(|| fail("the block lacks an edge of the chain"))
    };
    let picked = middles.into_iter().map(at).collect::<FResult<Vec<_>>>()?;
    let shapes = picked.iter().map(|&e| Ok(block.sub_shape(ShapeType::Edge, e)?)).collect::<FResult<Vec<_>>>()?;
    let rounded = k::fillet_checked(&block, &shapes, &[r])?;
    let taken = k::boolean(k::BooleanOp::Cut, std::slice::from_ref(&block), std::slice::from_ref(&rounded.shape), &k::BooleanOptions::default())?;
    if taken.shape.count(ShapeType::Solid) != 1 || !taken.shape.is_valid() {
        return Err(fail("the tight corner's tool is not one solid"));
    }
    let feature = ev.feature;
    let side = Arc::new(TopoName::face(feature, Role::Generated(body.edges[chain[0].index].clone())));
    let mut names: Vec<_> = std::iter::repeat_n(side, taken.shape.count(ShapeType::Face)).collect();
    for (c, &e) in chain.iter().zip(&picked) {
        let blend = Arc::new(TopoName::face(feature, Role::Blend(body.edges[c.index].clone())));
        for (_, f) in rounded.history.generated(0, ShapeType::Edge, e as u32).into_iter().filter(|g| g.0 == ShapeType::Face) {
            for made in taken.history.modified(1, ShapeType::Face, f) {
                names[made as usize] = blend.clone();
            }
        }
    }
    Ok(Some(NamedShape::new(taken.shape, names)))
}
