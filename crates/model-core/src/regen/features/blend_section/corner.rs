//! A V corner's two concave rounds as faces built directly (live's JhC and JhG at c2-impeller-loft's Fillet 29): each
//! round's surface through its ball sections, its face bounded in that surface's parameters by its contact curves, the
//! crease where the rounds cross, the third face's surface and its far end.
use super::*;
use glam::DVec4;

/// A V corner: its edges `[a, b]` and their far ends (see [`v_corners_body`]).
pub type Corner = ([usize; 2], [FarEnd; 2]);

/// How a round ends away from the corner.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FarEnd {
    /// It runs on past its edge's far vertex until it is off the part, cut there by the wall face at that vertex.
    Wall,
    /// The next edge of the chain carries on tangent: the section square to the edge at its far vertex.
    Section,
    /// The next edge of the chain carries on at an angle: the section in the plane through the far vertex across this
    /// normal, halfway between the two edges (live's JhV at c2-impeller-loft's Fillet 29: the mirror plane).
    Mitre(DVec3),
}

/// A ball: its centre and its contacts on the common face (0) and on the round's other face (1).
#[derive(Clone, Copy, Debug)]
struct Ball {
    c: DVec3,
    p: [DVec3; 2],
}

impl Ball {
    fn of(e: &BallEdge, s: usize, c: DVec3) -> FResult<Ball> {
        Ok(Ball { c, p: [e.sup[s].foot(c)?.0, e.sup[1 - s].foot(c)?.0] })
    }

    fn angle(&self) -> f64 {
        (self.p[0] - self.c).normalize().dot((self.p[1] - self.c).normalize()).clamp(-1.0, 1.0).acos()
    }

    /// The point at angle `th` from contact 0 toward contact 1.
    fn at(&self, r: f64, th: f64) -> DVec3 {
        let u = (self.p[0] - self.c).normalize();
        let w = self.p[1] - self.c;
        let v = (w - u * w.dot(u)).normalize();
        self.c + (u * th.cos() + v * th.sin()) * r
    }

    /// The angle from contact 0 of a point on the arc.
    fn angle_of(&self, q: DVec3) -> f64 {
        (self.p[0] - self.c).normalize().dot((q - self.c).normalize()).clamp(-1.0, 1.0).acos()
    }

    /// The section arc's homogeneous poles: a rational quadratic from contact 0 to contact 1.
    fn poles(&self, r: f64) -> [DVec4; 3] {
        let w = (0.5 * self.angle()).cos();
        let mid = self.c + ((self.p[0] + self.p[1]) * 0.5 - self.c).normalize() * (r / w);
        [self.p[0].extend(1.0), (mid * w).extend(w), self.p[1].extend(1.0)]
    }

    /// The arc's parameter at angle `th` from contact 0.
    fn v_at(&self, r: f64, th: f64) -> f64 {
        let [a, b, c] = self.poles(r);
        let angle = |t: f64| {
            let h = a * ((1.0 - t) * (1.0 - t)) + b * (2.0 * t * (1.0 - t)) + c * (t * t);
            self.angle_of(h.truncate() / h.w)
        };
        let (mut lo, mut hi) = (0.0, 1.0);
        for _ in 0..60 {
            let m = 0.5 * (lo + hi);
            if angle(m) < th {
                lo = m;
            } else {
                hi = m;
            }
        }
        0.5 * (lo + hi)
    }
}

fn spine(e: &BallEdge, c: DVec3) -> FResult<DVec3> {
    Ok(e.sup[0].foot(c)?.1.cross(e.sup[1].foot(c)?.1).normalize())
}

/// The ball in the plane through `origin` square to `t`.
fn ball_at(e: &BallEdge, s: usize, origin: DVec3, t: DVec3, r: f64, guess: DVec3) -> FResult<Ball> {
    let (c, f) = rolling_ball(origin, t, &e.sup, [r; 2], guess)?;
    Ok(Ball { c, p: [f[s], f[1 - s]] })
}

/// The next ball a step `h` on from `b` along the spine, heading along `d` (updated).
fn step(e: &BallEdge, s: usize, b: &Ball, d: &mut DVec3, h: f64, r: f64) -> FResult<Ball> {
    let mut t = spine(e, b.c)?;
    if t.dot(*d) < 0.0 {
        t = -t;
    }
    *d = t;
    ball_at(e, s, b.c + t * h, t, r, b.c)
}

/// The ball between `x` and `y` where `g` changes sign (its sign at `x` given).
fn crossing(e: &BallEdge, s: usize, (x, y): (&Ball, &Ball), r: f64, g: &dyn Fn(&Ball) -> FResult<f64>) -> FResult<Ball> {
    let (mut lo, mut hi) = (*x, *y);
    let below = g(x)? < 0.0;
    for _ in 0..60 {
        let t = (hi.c - lo.c).normalize();
        let m = ball_at(e, s, (lo.c + hi.c) * 0.5, t, r, lo.c)?;
        if (g(&m)? < 0.0) == below {
            lo = m;
        } else {
            hi = m;
        }
        if lo.c.distance(hi.c) < r * 1e-11 {
            break;
        }
    }
    Ok(lo)
}

/// The ball between `x` and `z` (through `y`) where `g` is largest: where a contact meets a wall its face runs into
/// tangentially (live's JhI on c2-impeller-loft's Fillet 29: the contact on the common face touching the wall face).
fn touching(e: &BallEdge, s: usize, (x, z): (&Ball, &Ball), r: f64, g: &dyn Fn(&Ball) -> FResult<f64>) -> FResult<Ball> {
    let t = (z.c - x.c).normalize();
    let at = |f: f64| ball_at(e, s, x.c.lerp(z.c, f), t, r, x.c.lerp(z.c, f));
    let (mut lo, mut hi) = (0.0, 1.0);
    let k = 0.5 * (5f64.sqrt() - 1.0);
    for _ in 0..60 {
        let (m1, m2) = (hi - k * (hi - lo), lo + k * (hi - lo));
        if g(&at(m1)?)? < g(&at(m2)?)? {
            lo = m1;
        } else {
            hi = m2;
        }
    }
    at(0.5 * (lo + hi))
}

/// The angle on `b`'s arc where `g` (of a point) changes sign, scanning from contact 0.
fn arc_root(b: &Ball, r: f64, g: &dyn Fn(DVec3) -> FResult<f64>) -> FResult<Option<f64>> {
    const N: usize = 32;
    let a = b.angle();
    let mut prev = (0.0, g(b.at(r, 0.0))?);
    for i in 1..=N {
        let th = a * i as f64 / N as f64;
        let gx = g(b.at(r, th))?;
        if gx.signum() != prev.1.signum() {
            let (mut lo, mut hi, glo) = (prev.0, th, prev.1);
            for _ in 0..60 {
                let m = 0.5 * (lo + hi);
                if g(b.at(r, m))?.signum() == glo.signum() {
                    lo = m;
                } else {
                    hi = m;
                }
            }
            return Ok(Some(0.5 * (lo + hi)));
        }
        prev = (th, gx);
    }
    Ok(None)
}

fn find_span(n: usize, p: usize, u: f64, k: &[f64]) -> usize {
    if u >= k[n + 1] {
        return n;
    }
    let (mut lo, mut hi) = (p, n + 1);
    let mut mid = (lo + hi) / 2;
    while u < k[mid] || u >= k[mid + 1] {
        if u < k[mid] {
            hi = mid;
        } else {
            lo = mid;
        }
        mid = (lo + hi) / 2;
    }
    mid
}

fn basis(span: usize, u: f64, p: usize, k: &[f64]) -> Vec<f64> {
    let mut n = vec![0.0; p + 1];
    let (mut left, mut right) = (vec![0.0; p + 1], vec![0.0; p + 1]);
    n[0] = 1.0;
    for j in 1..=p {
        left[j] = u - k[span + 1 - j];
        right[j] = k[span + j] - u;
        let mut saved = 0.0;
        for r in 0..j {
            let t = n[r] / (right[r + 1] + left[j - r]);
            n[r] = saved + right[r + 1] * t;
            saved = left[j - r] * t;
        }
        n[j] = saved;
    }
    n
}

/// The cubic B-spline through `rows` at `params` (each row a section's homogeneous poles): its poles and full knots.
pub(super) fn interpolate(params: &[f64], rows: &[[DVec4; 3]]) -> FResult<(Vec<[DVec4; 3]>, Vec<f64>)> {
    const P: usize = 3;
    let count = rows.len();
    if count < P + 1 {
        return Err(fail("too few sections for a round"));
    }
    let n = count - 1;
    let mut knots = vec![0.0; P + 1];
    for j in 1..=n - P {
        knots.push(params[j..j + P].iter().sum::<f64>() / P as f64);
    }
    knots.extend([1.0; P + 1]);
    let mut a = vec![vec![0.0; count]; count];
    for (row, &u) in a.iter_mut().zip(params) {
        let span = find_span(n, P, u, &knots);
        for (i, v) in basis(span, u, P, &knots).into_iter().enumerate() {
            row[span - P + i] = v;
        }
    }
    // (Banded, P on each side of the diagonal: a B-spline collocation matrix is totally positive, so no pivoting.)
    let mut x: Vec<[DVec4; 3]> = rows.to_vec();
    for col in 0..count {
        if a[col][col].abs() < 1e-14 {
            return Err(fail("a round's sections don't interpolate"));
        }
        for i in col + 1..(col + P + 1).min(count) {
            if a[i][col] == 0.0 {
                continue;
            }
            let f = a[i][col] / a[col][col];
            let end = (col + P + 1).min(count);
            let (top, rest) = a.split_at_mut(i);
            for (aij, acj) in rest[0][col..end].iter_mut().zip(&top[col][col..end]) {
                *aij -= f * acj;
            }
            let xc = x[col];
            for (xi, c) in x[i].iter_mut().zip(xc) {
                *xi -= c * f;
            }
        }
    }
    for i in (0..count).rev() {
        let mut xi = x[i];
        for j in i + 1..(i + P + 1).min(count) {
            for (v, c) in xi.iter_mut().zip(x[j]) {
                *v -= c * a[i][j];
            }
        }
        for v in xi.iter_mut() {
            *v /= a[i][i];
        }
        x[i] = xi;
    }
    Ok((x, knots))
}

/// A round's surface through `balls` (in order): u each ball's place along the centres (0 to 1), v along its arc (0
/// at contact 0, 1 at contact 1).
struct RoundSurface {
    poles: Vec<[DVec4; 3]>,
    knots: Vec<f64>,
    params: Vec<f64>,
}

impl RoundSurface {
    fn new(balls: &[Ball], params: &[f64], r: f64) -> FResult<RoundSurface> {
        if params.windows(2).any(|w| w[1] - w[0] < 1e-9) {
            return Err(fail("a round's sections coincide"));
        }
        let rows: Vec<[DVec4; 3]> = balls.iter().map(|b| b.poles(r)).collect();
        let (poles, knots) = interpolate(params, &rows)?;
        Ok(RoundSurface { poles, knots, params: params.to_vec() })
    }

    fn at(&self, u: f64, v: f64) -> DVec3 {
        let n = self.poles.len() - 1;
        let u = u.clamp(0.0, 1.0);
        let span = find_span(n, 3, u, &self.knots);
        let (b0, b1, b2) = ((1.0 - v) * (1.0 - v), 2.0 * v * (1.0 - v), v * v);
        let h: DVec4 = basis(span, u, 3, &self.knots).iter().enumerate().map(|(i, w)| {
            let [p0, p1, p2] = self.poles[span - 3 + i];
            (p0 * b0 + p1 * b1 + p2 * b2) * *w
        }).sum();
        h.truncate() / h.w
    }

    /// The (u, v) of `q` on it, by Gauss-Newton from `guess`.
    fn uv_of(&self, q: DVec3, guess: DVec2) -> DVec2 {
        let mut uv = guess;
        const D: f64 = 1e-7;
        for _ in 0..20 {
            let s = self.at(uv.x, uv.y);
            let su = (self.at(uv.x + D, uv.y) - self.at(uv.x - D, uv.y)) / (2.0 * D);
            let sv = (self.at(uv.x, uv.y + D) - self.at(uv.x, uv.y - D)) / (2.0 * D);
            let d = s - q;
            let (a, b, c) = (su.dot(su), su.dot(sv), sv.dot(sv));
            let det = a * c - b * b;
            if det.abs() < 1e-300 {
                break;
            }
            let (f, g) = (su.dot(d), sv.dot(d));
            let step = DVec2::new((c * f - b * g) / det, (a * g - b * f) / det);
            uv -= step;
            if step.abs().max_element() < 1e-14 {
                break;
            }
        }
        uv
    }

    /// The whole surface as a face.
    fn sheet(&self) -> FResult<Shape> {
        let surface = k::BSplineSurfaceData {
            poles: self.poles.iter().flat_map(|row| row.iter().map(|h| h.truncate() / h.w)).collect(),
            nu: self.poles.len(),
            nv: 3,
            weights: Some(self.poles.iter().flat_map(|row| row.iter().map(|h| h.w)).collect()),
            u_knots: self.knots.clone(),
            v_knots: vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
            u_degree: 3,
            v_degree: 2,
            u_periodic: false,
            v_periodic: false,
        };
        k::make_bspline_surface(&surface, &[], false)?.faces().into_iter().next().ok_or_else(|| fail("a round's surface didn't build"))
    }

    /// `boundary`'s sides, each a run of (u, v) on it: a side along a row's direction through each row between its
    /// ends (its curve on the round then fits its 3D curve), another straight one through 8 steps.
    fn sides(&self, boundary: &[Vec<DVec2>]) -> Vec<Vec<DVec2>> {
        boundary
            .iter()
            .map(|c| match c[..] {
                [a, b] if a.y == b.y => {
                    let (lo, hi) = (a.x.min(b.x), a.x.max(b.x));
                    let mut inner: Vec<f64> = self.params.iter().copied().filter(|&u| u > lo + 1e-9 && u < hi - 1e-9).collect();
                    if a.x > b.x {
                        inner.reverse();
                    }
                    std::iter::once(a).chain(inner.into_iter().map(|u| DVec2::new(u, a.y))).chain(std::iter::once(b)).collect()
                }
                [a, b] => (0..=8).map(|i| a.lerp(b, i as f64 / 8.0)).collect(),
                _ => c.clone(),
            })
            .collect()
    }
}

/// Each ball's place along the centres, 0 to 1.
fn places(balls: &[Ball]) -> Vec<f64> {
    let mut s = vec![0.0];
    for w in balls.windows(2) {
        s.push(s[s.len() - 1] + w[0].c.distance(w[1].c));
    }
    let total = s[s.len() - 1].max(1e-300);
    s.iter().map(|x| x / total).collect()
}

/// A round's end as a wall: the signed distance from it, negative on the corner's side.
type Wall = Box<dyn Fn(DVec3) -> FResult<f64>>;

/// The balls on from `from` (excluded) toward the far vertex `far` of an edge whose round is `e`, up to its far end: the
/// section square to the edge through `far`, or past the wall `wall` (its signed distance, negative on the corner's
/// side) with the balls where each contact crosses it put in. With the indices of those crossings (contact 0, 1).
fn run_to_far(e: &BallEdge, s: usize, from: &Ball, far: DVec3, end: FarEnd, wall: Option<&dyn Fn(DVec3) -> FResult<f64>>, r: f64) -> FResult<(Vec<Ball>, [usize; 2])> {
    let h = 0.02 * r;
    let mut d = (far - from.c).normalize();
    let mut out: Vec<Ball> = Vec::new();
    let mut last = *from;
    let mut before: Option<Ball> = None;
    let mut hit = [usize::MAX; 2];
    for _ in 0..2000 {
        let next = step(e, s, &last, &mut d, h, r)?;
        match end {
            FarEnd::Section => {
                if (next.c - far).dot(d) >= 0.0 {
                    let mut t = d;
                    let mut b = last;
                    for _ in 0..8 {
                        b = ball_at(e, s, far, t, r, b.c)?;
                        t = spine(e, b.c)?;
                        if t.dot(d) < 0.0 {
                            t = -t;
                        }
                    }
                    if out.last().is_some_and(|x: &Ball| x.c.distance(b.c) < 0.3 * h) {
                        out.pop();
                    }
                    out.push(b);
                    return Ok((out, hit));
                }
                out.push(next);
            }
            FarEnd::Wall | FarEnd::Mitre(_) => {
                let Some(g) = wall else { return Err(fail("a wall end without its wall")) };
                let mut found: Vec<(usize, Ball)> = Vec::new();
                for (j, &hj) in hit.iter().enumerate() {
                    if hj != usize::MAX {
                        continue;
                    }
                    let gj = |b: &Ball| g(b.p[j]);
                    if gj(&next)? >= 0.0 {
                        found.push((j, crossing(e, s, (&last, &next), r, &gj)?));
                    } else if let Some(b0) = before
                        && gj(&next)? < gj(&last)?
                        && gj(&last)? > gj(&b0)?
                        && gj(&last)? > -0.02 * r
                    {
                        found.push((j, touching(e, s, (&b0, &next), r, &gj)?));
                    }
                }
                // (A touch can lie before `last`, already run: put in before it.)
                let along = |b: &Ball| (b.c - last.c).dot(d);
                found.sort_by(|x, y| along(&x.1).total_cmp(&along(&y.1)));
                for (j, x) in found {
                    let i = if along(&x) < 0.0 && !out.is_empty() { out.len() - 1 } else { out.len() };
                    for k in hit.iter_mut().filter(|k| **k != usize::MAX && **k >= i) {
                        *k += 1;
                    }
                    hit[j] = i;
                    out.insert(i, x);
                }
                out.push(next);
                if hit.iter().all(|&i| i != usize::MAX) {
                    return Ok((out, hit));
                }
            }
        }
        before = Some(last);
        last = next;
    }
    Err(fail("a round's run didn't reach its end"))
}

/// A V corner's two rounds of radius `r` of concave edges `a` and `b` meeting there (see [`rounds_crease`]): `a`'s from
/// the crease along its own edge to its far end, `b`'s likewise, cut also by `a`'s other face. Each round's surface
/// with its face's sides in its (u, v), and the curves bounding them, each a run of points: on the
/// common face, `a`'s contact 0 from the crease to its far end and `b`'s from the crease to its far end; `a`'s contact 1
/// on its other face from the crease's end (split where it crosses `b`'s other face), `b`'s contact 1 on its other
/// face from where it meets `a`'s other face to its far end, `b`'s cut by `a`'s other face from there to the crease's
/// end, and each far end's cut from contact 0 to contact 1.
struct VCorner {
    sheets: [Shape; 2],
    sides: [Vec<Vec<DVec2>>; 2],
    common: usize,
    a_other: usize,
    b_other: usize,
    wall: Option<usize>,
    far_a: DVec3,
    a_c0: Vec<DVec3>,
    a_c1: Vec<DVec3>,
    a_c1_split: Option<usize>,
    a_end: Vec<DVec3>,
    b_c0: Vec<DVec3>,
    b_c1: Vec<DVec3>,
    b_cut: Vec<DVec3>,
}

fn v_corner(shape: &Shape, [a, b]: [usize; 2], r: f64, far: [FarEnd; 2]) -> FResult<Option<VCorner>> {
    with_concave_balls(|| {
        let scale = shape.bounding_box(false).map(|x| x.diagonal()).unwrap_or(1.0).max(1e-9);
        let ef = shape.edge_faces()?;
        let faces = shape.faces();
        let edges = shape.edges();
        let ball = |e: usize| -> FResult<(BallEdge, DVec3, DVec3)> {
            let info = edges[e].edge_info()?;
            let c = ChainEdge { index: e, shape: edges[e].clone(), start: info.start, end: info.end, length: info.length, forward: true };
            let [f0, f1] = ef[e][..] else { return Err(fail("an edge not between two faces")) };
            Ok((ball_edge(&c, [f0 as usize, f1 as usize], [&faces[f0 as usize], &faces[f1 as usize]], scale)?, info.start, info.end))
        };
        let (ea, a0, a1) = ball(a)?;
        let (eb, b0, b1) = ball(b)?;
        let close = |x: DVec3, y: DVec3| x.distance(y) < scale * 1e-9;
        let (q, far_a) = if close(a0, b0) || close(a0, b1) { (a0, a1) } else if close(a1, b0) || close(a1, b1) { (a1, a0) } else { return Ok(None) };
        let far_b = if close(b0, q) { b1 } else { b0 };
        let Some(crease) = rounds_crease([&ea, &eb], q, far_a, r, scale)? else { return Ok(None) };
        let natural = |e: &BallEdge| BallEdge { faces: e.faces, sup: [e.sup[0].natural(), e.sup[1].natural()], inward: e.inward, straight: e.straight, convex: e.convex, first: e.first };
        let (ea, eb) = (natural(&ea), natural(&eb));
        let Some(sa) = ea.faces.iter().position(|f| eb.faces.contains(f)) else { return Ok(None) };
        let Some(sb) = eb.faces.iter().position(|f| ea.faces.contains(f)) else { return Ok(None) };
        let h = 0.02 * r;
        // The face at a free end's vertex beside the round's own two.
        let wall_face = |far: DVec3, own: &BallEdge| -> Option<usize> {
            let at = faces.iter().enumerate().filter(|(i, f)| !own.faces.contains(i) && f.vertices().iter().any(|v| v.vertex_point().is_ok_and(|p| close(p, far)))).map(|(i, _)| i).collect::<Vec<_>>();
            match at[..] {
                [w] => Some(w),
                _ => None,
            }
        };
        let wall_of = |far: DVec3, own: &BallEdge, corner: DVec3| -> FResult<Option<Wall>> {
            let Some(w) = wall_face(far, own).map(|i| &faces[i]) else { return Ok(None) };
            let w = k::extend_face(w, 4.0 * r)?;
            // (Each foot by Newton's method from the last one's (u, v): a projection from nothing builds OCCT's grid.)
            let last = std::cell::Cell::new(None);
            let raw = move |p: DVec3| -> FResult<f64> {
                let pr = match last.get() {
                    Some(uv) => w.surface_foot_near(p, uv).transpose().unwrap_or_else(|| w.project_point(p))?,
                    None => w.project_point(p)?,
                };
                last.set(Some(DVec2::new(pr.u, pr.v)));
                Ok((p - pr.point).dot(w.normal_at_uv(pr.u, pr.v)?))
            };
            let sign = if raw(corner)? < 0.0 { 1.0 } else { -1.0 };
            Ok(Some(Box::new(move |p| Ok(sign * raw(p)?))))
        };
        // A round's end as a wall: the face there, or the mitre's plane (negative on the corner's side); None at a section.
        let end_wall = |end: FarEnd, far: DVec3, own: &BallEdge, corner: DVec3| -> FResult<Option<Wall>> {
            match end {
                FarEnd::Wall => wall_of(far, own, corner),
                FarEnd::Mitre(n) => {
                    let n = if (corner - far).dot(n) > 0.0 { -n } else { n };
                    Ok(Some(Box::new(move |p: DVec3| Ok((p - far).dot(n)))))
                }
                FarEnd::Section => Ok(None),
            }
        };
        // The wall's cut across a round, from contact 0's crossing (ball `i0`) to contact 1's (`i1`), in its (u, v).
        let wall_cut = |balls: &[Ball], us: &[f64], (i0, i1): (usize, usize), g: &dyn Fn(DVec3) -> FResult<f64>| -> FResult<Option<(Vec<DVec2>, Vec<DVec3>)>> {
            let mut w = vec![DVec2::new(us[i0], 0.0)];
            let mut pts = vec![balls[i0].p[0]];
            let range: Vec<usize> = if i0 < i1 { (i0 + 1..i1).collect() } else { (i1 + 1..i0).rev().collect() };
            for i in range {
                let Some(th) = arc_root(&balls[i], r, g)? else { return Ok(None) };
                w.push(DVec2::new(us[i], balls[i].v_at(r, th)));
                pts.push(balls[i].at(r, th));
            }
            w.push(DVec2::new(us[i1], 1.0));
            pts.push(balls[i1].p[1]);
            Ok(Some((w, pts)))
        };
        // The signed distance to `b`'s other face (its plane at c2-impeller-loft: x = 5 mm).
        let gb_other = |p: DVec3| -> FResult<f64> {
            let (f, n) = eb.sup[1 - sb].foot(p)?;
            Ok((p - f).dot(n))
        };

        // `a`'s round: the crease's balls from the three-face ball, then on to its far end.
        let mut ra: Vec<Ball> = crease.iter().map(|x| Ball::of(&ea, sa, x[1])).collect::<FResult<_>>()?;
        let ka = ra.len() - 1;
        let wall_a = end_wall(far[0], far_a, &ea, ra[ka].p[0])?;
        if far[0] != FarEnd::Section && wall_a.is_none() {
            return Ok(None);
        }
        let (more, hit) = run_to_far(&ea, sa, &ra[ka], far_a, far[0], wall_a.as_deref(), r)?;
        ra.extend(more);
        // Contact 0 ends where it crosses the common face's edge with the wall face (live's JhI on c2-impeller-loft's
        // Fillet 29's tube edge, x 0.7036: the faces meet tangent there, so their surfaces' crossing is ill-placed).
        if far[0] == FarEnd::Wall
            && let i0 = ka + 1 + hit[0]
            && let Some(wf) = wall_face(far_a, &ea)
            && let Some(edge) = ef.iter().position(|fs| fs.contains(&(ea.faces[sa] as u32)) && fs.contains(&(wf as u32))).map(|i| edges[i].clone())
        {
            let off = |b: &Ball| -> FResult<f64> { Ok(-k::distance(&k::make_vertex(b.p[0])?, &edge)?.distance) };
            let (lo, hi) = (i0.saturating_sub(4).max(ka + 1), (i0 + 4).min(ra.len() - 1));
            ra[i0] = touching(&ea, sa, (&ra[lo], &ra[hi]), r, &off)?;
        }
        let mut ends_a = match wall_a {
            Some(_) => [ka + 1 + hit[0], ka + 1 + hit[1]],
            None => [ra.len() - 1; 2],
        };
        // Where contact 1 crosses `b`'s other face (live's Jhw): the face past it is that face's extension.
        let mut iw = None;
        if let Some(j) = (ka..ends_a[1]).find(|&i| match (gb_other(ra[i].p[1]), gb_other(ra[i + 1].p[1])) {
            (Ok(x), Ok(y)) => x.signum() != y.signum(),
            _ => false,
        }) {
            let gw = |b: &Ball| gb_other(b.p[1]);
            let w = crossing(&ea, sa, (&ra[j], &ra[j + 1]), r, &gw)?;
            let i = if w.c.distance(ra[j].c) < 0.2 * h {
                ra[j] = w;
                j
            } else if w.c.distance(ra[j + 1].c) < 0.2 * h {
                ra[j + 1] = w;
                j + 1
            } else {
                ra.insert(j + 1, w);
                for e in ends_a.iter_mut().filter(|e| **e > j) {
                    *e += 1;
                }
                j + 1
            };
            iw = Some(i);
        }
        let ua = places(&ra);
        let mut a_end: Vec<DVec3> = Vec::new();
        let mut loop_a: Vec<Vec<DVec2>> = Vec::new();
        let mut crease_uv: Vec<DVec2> = (0..=ka).rev().map(|i| DVec2::new(ua[i], ra[i].v_at(r, ra[i].angle_of(crease[i][0])))).collect();
        crease_uv[0].y = 1.0;
        crease_uv[ka].y = 0.0;
        let [i0, i1] = ends_a;
        match wall_a.as_deref() {
            Some(g) => {
                let Some((w, pts)) = wall_cut(&ra, &ua, (i0, i1), g)? else { return Ok(None) };
                a_end = pts;
                loop_a.push(vec![DVec2::new(0.0, 0.0), DVec2::new(ua[i0], 0.0)]);
                loop_a.push(w);
                match iw {
                    Some(w) => {
                        loop_a.push(vec![DVec2::new(ua[i1], 1.0), DVec2::new(ua[w], 1.0)]);
                        loop_a.push(vec![DVec2::new(ua[w], 1.0), DVec2::new(ua[ka], 1.0)]);
                    }
                    None => loop_a.push(vec![DVec2::new(ua[i1], 1.0), DVec2::new(ua[ka], 1.0)]),
                }
            }
            None => {
                loop_a.push(vec![DVec2::new(0.0, 0.0), DVec2::new(1.0, 0.0)]);
                loop_a.push(vec![DVec2::new(1.0, 0.0), DVec2::new(1.0, 1.0)]);
                loop_a.push(vec![DVec2::new(1.0, 1.0), DVec2::new(ua[ka], 1.0)]);
            }
        }
        loop_a.push(crease_uv);
        let surf_a = RoundSurface::new(&ra, &ua, r)?;

        // `b`'s round: from the three-face ball to its far end, under the crease (from contact 0 there to where it
        // meets `a`'s other face), cut by that face from the crease's end to where its contact 1 crosses it.
        let ga = |p: DVec3| -> FResult<f64> {
            let (f, n) = ea.sup[1 - sa].foot(p)?;
            Ok((p - f).dot(n))
        };
        let c3 = Ball::of(&eb, sb, crease[0][2])?;
        let wall_b = end_wall(far[1], far_b, &eb, c3.p[0])?;
        if far[1] != FarEnd::Section && wall_b.is_none() {
            return Ok(None);
        }
        let (tail, hit) = run_to_far(&eb, sb, &c3, far_b, far[1], wall_b.as_deref(), r)?;
        let mut rb: Vec<Ball> = std::iter::once(c3).chain(tail).collect();
        // (Where each contact leaves the round: its wall crossing, or the last ball at a section.)
        let mut ends = match wall_b {
            Some(_) => [hit[0] + 1, hit[1] + 1],
            None => [rb.len() - 1; 2],
        };
        // The kept side of `a`'s other face: the far end's; contact 1 crosses into it at JhY, scanning back from there.
        let kept = ga(rb[ends[1]].p[1])?.signum();
        let Some(j) = (0..ends[1]).rev().find(|&i| ga(rb[i].p[1]).is_ok_and(|g| g.signum() != kept)) else {
            return Ok(None);
        };
        if j + 1 >= rb.len() {
            return Ok(None);
        }
        let gb = |b: &Ball| ga(b.p[1]);
        let y = crossing(&eb, sb, (&rb[j], &rb[j + 1]), r, &gb)?;
        let iy = if y.c.distance(rb[j].c) < 0.2 * h {
            rb[j] = y;
            j
        } else if y.c.distance(rb[j + 1].c) < 0.2 * h {
            rb[j + 1] = y;
            j + 1
        } else {
            rb.insert(j + 1, y);
            for e in ends.iter_mut().filter(|e| **e > j) {
                *e += 1;
            }
            j + 1
        };
        let ub = places(&rb);
        // A ball's u: its centre's place along the rows' centres.
        // A ball's u between rows: its centre's place along the rows' centres.
        let u_of = |c: DVec3| -> f64 {
            let mut best = (f64::MAX, 0.0);
            for i in 0..rb.len() - 1 {
                let (p0, p1) = (rb[i].c, rb[i + 1].c);
                let t = ((c - p0).dot(p1 - p0) / (p1 - p0).length_squared()).clamp(0.0, 1.0);
                let d = c.distance(p0.lerp(p1, t));
                if d < best.0 {
                    best = (d, ub[i] + t * (ub[i + 1] - ub[i]));
                }
            }
            best.1
        };
        let surf_b = RoundSurface::new(&rb, &ub, r)?;
        // (Each crease point found on the round itself: between rows a ball's place along the centres is microns off.)
        let mut crease_uv: Vec<DVec2> = crease
            .iter()
            .map(|x| -> FResult<DVec2> {
                let bx = Ball::of(&eb, sb, x[2])?;
                Ok(surf_b.uv_of(x[0], DVec2::new(u_of(bx.c), bx.v_at(r, bx.angle_of(x[0])))))
            })
            .collect::<FResult<_>>()?;
        crease_uv[0] = DVec2::ZERO;
        let e_uv = crease_uv[crease_uv.len() - 1];
        // (From JhY to the crease's end, either way along.)
        let between: Vec<usize> = if e_uv.x < ub[iy] { (0..iy).rev().filter(|&i| ub[i] > e_uv.x).collect() } else { (iy + 1..rb.len()).filter(|&i| ub[i] < e_uv.x).collect() };
        // (Eight balls a row's step between rows: three points across 0.3 mm left the two edges along it 0.5 um apart.)
        let end_ball = Ball::of(&eb, sb, crease[crease.len() - 1][2])?;
        let centres: Vec<DVec3> = std::iter::once(rb[iy].c).chain(between.iter().map(|&i| rb[i].c)).chain(std::iter::once(end_ball.c)).collect();
        let mut cut = vec![DVec2::new(ub[iy], 1.0)];
        let mut b_cut = vec![rb[iy].p[1]];
        for (wi, w) in centres.windows(2).enumerate() {
            const K: usize = 8;
            for k in 1..=K {
                if wi + 2 == centres.len() && k == K {
                    break;
                }
                let bx = if k == K { rb[between[wi]] } else { ball_at(&eb, sb, w[0].lerp(w[1], k as f64 / K as f64), (w[1] - w[0]).normalize(), r, w[0].lerp(w[1], k as f64 / K as f64))? };
                let Some(th) = arc_root(&bx, r, &ga)? else {
                    return Ok(None);
                };
                let p = bx.at(r, th);
                let guess = cut[cut.len() - 1];
                cut.push(surf_b.uv_of(p, guess));
                b_cut.push(p);
            }
        }
        cut.push(e_uv);
        b_cut.push(crease[crease.len() - 1][0]);
        crease_uv.reverse();
        let mut loop_b: Vec<Vec<DVec2>> = Vec::new();
        match wall_b.as_deref() {
            Some(g) => {
                let Some((w, _)) = wall_cut(&rb, &ub, (ends[0], ends[1]), g)? else { return Ok(None) };
                loop_b.push(vec![DVec2::new(0.0, 0.0), DVec2::new(ub[ends[0]], 0.0)]);
                loop_b.push(w);
                loop_b.push(vec![DVec2::new(ub[ends[1]], 1.0), DVec2::new(ub[iy], 1.0)]);
            }
            None => {
                loop_b.push(vec![DVec2::new(0.0, 0.0), DVec2::new(1.0, 0.0)]);
                loop_b.push(vec![DVec2::new(1.0, 0.0), DVec2::new(1.0, 1.0)]);
                loop_b.push(vec![DVec2::new(1.0, 1.0), DVec2::new(ub[iy], 1.0)]);
            }
        }
        loop_b.push(cut);
        loop_b.push(crease_uv);
        Ok(Some(VCorner {
            sheets: [surf_a.sheet()?, surf_b.sheet()?],
            sides: [surf_a.sides(&loop_a), surf_b.sides(&loop_b)],
            common: ea.faces[sa],
            a_other: ea.faces[1 - sa],
            b_other: eb.faces[1 - sb],
            wall: if far[0] == FarEnd::Wall { wall_face(far_a, &ea) } else { None },
            far_a,
            a_c0: ra[..=i0].iter().map(|b| b.p[0]).collect(),
            a_c1: ra[ka..=i1].iter().map(|b| b.p[1]).collect(),
            a_c1_split: iw.map(|w| w - ka),
            a_end,
            b_c0: rb[..=ends[0]].iter().map(|b| b.p[0]).collect(),
            b_c1: rb[iy..=ends[1]].iter().map(|b| b.p[1]).collect(),
            b_cut,
        }))
    })
}

/// `shape` with V corners' rounds of radius `r` built in face by face (live's 39 faces at c2-impeller-loft's Fillet
/// 29): each corner's edges `[a, b]` and far ends as [`v_corner_pairs`] gives. The common face, `a`'s other face
/// and `b`'s other face split along the rounds' contacts and the strips under the rounds dropped; `a`'s other face
/// carried on past `b`'s other face up to `b`'s round, `a`'s far wall grown under its round's end; sewn, the pieces of a
/// face merged, with each face's origin. None where a corner isn't one or the result doesn't come out one valid solid.
pub fn v_corners_body(shape: &Shape, corners: &[Corner], r: f64) -> FResult<Option<(Shape, Vec<FaceFrom>)>> {
    let scale = shape.bounding_box(false).map(|x| x.diagonal()).unwrap_or(1.0).max(1e-9);
    let tol = scale * 1e-7;
    let mut vs = Vec::new();
    for &(ab, far) in corners {
        let Some(v) = v_corner(shape, ab, r, far)? else { return Ok(None) };
        if v.sides.iter().any(|x| x.len() != 5) || v.a_c1_split.is_none() || v.wall.is_none() || v.a_end.len() < 2 || v.b_cut.len() < 2 {
            return Ok(None);
        }
        vs.push(v);
    }
    let old_edges = shape.edges();
    // (`checked`: each new face checked and fixed where it is invalid, not only the result.)
    let build = |checked: bool| -> Result<Option<(Shape, Vec<FaceFrom>)>, k::KernelError> {
        // `a`'s other face on its surface carried on past `b`'s other face, over `b`'s cut across its round.
        let mut base = shape.clone();
        for v in &vs {
            let w = v.a_c1_split.unwrap_or(0);
            let pts: Vec<DVec3> = v.a_c1[..=w].iter().chain(&v.b_cut).copied().collect();
            let e = k::extend_face_over(&shape.faces()[v.a_other], &pts, 0.05 * r)?;
            base = k::reface_on_unchecked(&base, v.a_other, &e)?;
        }
        // (Each its face's surface in the last copy: a reface copies the whole shape's geometry.)
        let faces = base.faces();
        let ext: Vec<Shape> = vs.iter().map(|v| faces[v.a_other].clone()).collect();
        let mut cuts = Vec::new();
        for (v, x) in vs.iter().zip(&ext) {
            let w = v.a_c1_split.unwrap_or(0);
            cuts.push(k::make_edge_on(&faces[v.common], &v.a_c0)?);
            cuts.push(k::make_edge_on(&faces[v.common], &v.b_c0)?);
            cuts.push(k::make_edge_on(x, &v.a_c1[w..])?);
            cuts.push(k::make_edge_on(&faces[v.b_other], &v.b_c1)?);
        }
        // (Each cut inside its face: `split_on`'s search for it took 2/3 of the corners' time.)
        let hosts = vs.iter().flat_map(|v| [v.common, v.common, v.a_other, v.b_other]);
        let along: Vec<(usize, Shape)> = hosts.zip(cuts.iter().cloned()).collect();
        let split_res = match k::split_faces_along(&base, &along, tol) {
            Ok(x) => x,
            Err(_) => k::split_on(&base, &cuts, tol)?,
        };
        let split = split_res.shape;
        let sf = split.faces();
        // (Each piece's face before: its history's, or the face itself where it is untouched.)
        let base_faces = base.faces();
        let mut split_from: Vec<Option<usize>> = sf.iter().map(|f| base_faces.iter().position(|b| b.is_same(f))).collect();
        for r in &split_res.history.records {
            if r.input_kind == ShapeType::Face && r.output_kind == ShapeType::Face && r.relation == k::Relation::Modified && (r.output_index as usize) < sf.len() {
                split_from[r.output_index as usize] = Some(r.input_index as usize);
            }
        }
        let ef = split.edge_faces()?;
        let edges = split.edges();
        // The strips: each face along a piece of a rounded edge.
        let rounded: Vec<Shape> = corners.iter().flat_map(|(ab, _)| ab.iter().map(|&e| old_edges[e].clone())).collect();
        let mid = |e: &Shape| -> Result<DVec3, k::KernelError> {
            let i = e.edge_info()?;
            e.point_at(0.5 * (i.first_param + i.last_param))
        };
        let rounded_boxes: Vec<k::BoundingBox> = rounded.iter().map(|e| e.bounding_box(false)).collect::<Result<_, _>>()?;
        let pad = DVec3::splat(tol * 100.0);
        let mut dropped = vec![false; sf.len()];
        for (e, fs) in edges.iter().zip(&ef) {
            let p = mid(e)?;
            let near_one = |i: usize| (rounded_boxes[i].min - pad).cmple(p).all() && p.cmple(rounded_boxes[i].max + pad).all();
            if !(0..rounded.len()).any(near_one) {
                continue;
            }
            let m = k::make_vertex(p)?;
            let on = (0..rounded.len()).filter(|&i| near_one(i)).map(|i| k::distance(&m, &rounded[i]).map(|d| d.distance < tol * 10.0)).collect::<Result<Vec<_>, _>>()?;
            if on.into_iter().any(|x| x) {
                for &f in fs {
                    dropped[f as usize] = true;
                }
            }
        }
        let near = |p: DVec3, q: DVec3| p.distance(q) < tol * 100.0;
        // The split's edge between two points.
        let edge_between = |p: DVec3, q: DVec3| -> Result<Option<Shape>, k::KernelError> {
            for e in &edges {
                let i = e.edge_info()?;
                if (near(i.start, p) && near(i.end, q)) || (near(i.start, q) && near(i.end, p)) {
                    return Ok(Some(e.clone()));
                }
            }
            Ok(None)
        };
        let mut parts: Vec<Shape> = Vec::new();
        let mut part_from: Vec<FaceFrom> = Vec::new();
        for (i, f) in sf.iter().enumerate().filter(|(i, _)| !dropped[*i]) {
            let Some(o) = split_from[i] else {
                return Ok(None);
            };
            parts.push(f.clone());
            part_from.push(FaceFrom::Old(o));
        }
        // A face on `on` bounded by `edges` (each given its curve on `on` where it lies there), checked.
        let face_of = |on: &Shape, edges: &[&Shape]| -> Result<Shape, k::KernelError> {
            let es: Vec<Shape> = edges.iter().map(|e| (*e).clone()).collect();
            let f = k::make_face_on_own_curves(on, &k::make_wire(&es)?)?;
            if !checked || f.is_valid() { Ok(f) } else { f.fixed(tol) }
        };
        for (ci, (v, x)) in vs.iter().zip(&ext).enumerate() {
            let w = v.a_c1_split.unwrap_or(0);
            let c1a_on = k::make_edge_on(x, &v.a_c1[..=w])?;
            let cut_b = k::make_edge_on(x, &v.b_cut)?;
            let Some(wall) = v.wall else { return Ok(None) };
            let wall_a = k::make_edge_on(&faces[wall], &v.a_end)?;
            // The rounds: each edge given its curve on the round from its (u, v) there.
            let ([sa, sb], [la, lb]) = (&v.sheets, &v.sides);
            let [c0a, c0b, c1a, c1b] = [&cuts[4 * ci], &cuts[4 * ci + 1], &cuts[4 * ci + 2], &cuts[4 * ci + 3]];
            let on = k::edge_with_curve_on_uv;
            let crease = k::make_edge_on_uv(sa, &la[4])?;
            let mitre = k::make_edge_on_uv(sb, &lb[1])?;
            let round_a = face_of(sa, &[&on(c0a, sa, &la[0])?, &on(&wall_a, sa, &la[1])?, &on(c1a, sa, &la[2])?, &on(&c1a_on, sa, &la[3])?, &crease])?;
            let round_b = face_of(sb, &[&on(c0b, sb, &lb[0])?, &mitre, &on(c1b, sb, &lb[2])?, &on(&cut_b, sb, &lb[3])?, &on(&crease, sb, &lb[4])?])?;
            parts.push(round_a);
            parts.push(round_b);
            part_from.push(FaceFrom::Round(corners[ci].0[0]));
            part_from.push(FaceFrom::Round(corners[ci].0[1]));
            // `a`'s other face on past `b`'s: up to `b`'s cut across its round.
            let (jw, jy) = (v.a_c1[w], v.b_cut[0]);
            let Some(along) = edge_between(jw, jy)? else {
                return Ok(None);
            };
            let sliver = face_of(x, &[&c1a_on, &along, &cut_b])?;
            parts.push(sliver);
            part_from.push(FaceFrom::Old(v.a_other));
            // `a`'s far wall under its round's end.
            let (ji, jm) = (v.a_end[0], v.a_end[v.a_end.len() - 1]);
            let (Some(e2), Some(e3)) = (edge_between(v.far_a, ji)?, edge_between(v.far_a, jm)?) else {
                return Ok(None);
            };
            let under = face_of(&faces[wall], &[&wall_a, &e3, &e2])?;
            parts.push(under);
            part_from.push(FaceFrom::Old(wall));
        }
        let mut out = None;
        for f in [10.0, 100.0] {
            let res = k::sew_closing(&parts, tol * f)?;
            let sewn = res.shape;
            let (solids, open) = (sewn.count(ShapeType::Solid), sewn.open_edges()?);
            if solids == 1 && open == 0 {
                // (Each sewn face's part: its history's, or the part itself where sewing left it.)
                let faces_out = sewn.faces();
                let mut from: Vec<Option<FaceFrom>> = faces_out.iter().map(|f| parts.iter().position(|p| p.is_same(f)).map(|i| part_from[i])).collect();
                for r in &res.history.records {
                    if r.input_kind == ShapeType::Face && r.output_kind == ShapeType::Face && (r.output_index as usize) < from.len() && (r.arg as usize) < part_from.len() {
                        from[r.output_index as usize] = Some(part_from[r.arg as usize]);
                    }
                }
                out = Some((sewn, from));
                break;
            }
        }
        let Some((sewn, sewn_from)) = out else { return Ok(None) };
        let Some(sewn_from) = sewn_from.into_iter().collect::<Option<Vec<FaceFrom>>>() else {
            return Ok(None);
        };
        let ons: Vec<Shape> = vs.iter().zip(&ext).flat_map(|(v, x)| std::iter::once(x.clone()).chain(v.wall.map(|w| faces[w].clone()))).collect();
        // (The edges the corners left as they were keep their ends: the merge joined the three arcs round
        // c2-impeller-loft's front face in its Fillet 29, live's three.)
        let span = |e: &Shape| e.edge_info().ok().map(|i| (i.start, i.end, i.length));
        let old: Vec<(DVec3, DVec3, f64)> = old_edges.iter().filter_map(span).collect();
        let same = |(a, b, l): (DVec3, DVec3, f64)| old.iter().any(|&(x, y, m)| (l - m).abs() < tol && ((a.distance(x) < tol && b.distance(y) < tol) || (a.distance(y) < tol && b.distance(x) < tol)));
        let whole: Vec<Shape> = sewn.edges().into_iter().filter(|e| span(e).is_some_and(same)).collect();
        if !whole.is_empty() {
            k::mark_kept_ends(&sewn, &whole)?;
        }
        let body = k::merge_faces_on_all(&sewn, &ons)?;
        // (Each face after the merges: the sewn face of the same box, or for a merged one the largest inside its box.)
        let before: Vec<k::BoundingBox> = sewn.faces().iter().map(|f| f.bounding_box(false)).collect::<Result<_, _>>()?;
        let eps = tol * 10.0;
        let mut from = Vec::new();
        for f in body.faces() {
            let b = f.bounding_box(false)?;
            let same = before.iter().position(|x| (x.min - b.min).abs().max_element() < eps && (x.max - b.max).abs().max_element() < eps);
            let inside = || (0..before.len()).filter(|&i| (b.min - DVec3::splat(eps)).cmple(before[i].min).all() && before[i].max.cmple(b.max + DVec3::splat(eps)).all()).max_by(|&i, &j| before[i].diagonal().total_cmp(&before[j].diagonal()));
            let Some(i) = same.or_else(inside) else {
                return Ok(None);
            };
            from.push(sewn_from[i]);
        }
        Ok(Some((body, from)))
    };
    // The result checked where the corners changed it: their faces and those sharing an edge with them (the whole
    // body's check was 0.13 of c2-impeller-loft's Fillet 29, most of it on faces the corners leave as they were).
    let changed: Vec<usize> = vs.iter().flat_map(|v| [v.common, v.a_other, v.b_other].into_iter().chain(v.wall)).collect();
    let valid = |(body, from): &(Shape, Vec<FaceFrom>)| {
        let near: Vec<u32> = (0..from.len()).filter(|&i| !matches!(from[i], FaceFrom::Old(o) if !changed.contains(&o))).map(|i| i as u32).collect();
        body.faces_valid(&near)
    };
    let made = match build(false) {
        Ok(Some(x)) if !valid(&x) => build(true).map(|x| x.filter(|x| valid(x))),
        m => m,
    };
    // (A kernel step that fails: not these corners.)
    Ok(made.unwrap_or(None))
}

/// Where a face of [`v_corners_body`]'s result comes from: an input face (index), or the round of an edge (index).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FaceFrom {
    Old(usize),
    Round(usize),
}

/// `edges` of `shape` paired into V corners (see [`v_corners_body`]), each `[a, b]` with `a`'s other face curved and
/// `b`'s a plane, with their far ends: a wall where no other edge goes on, the mitre with the edge going on from `b`'s
/// (its section where that one carries on tangent). None unless every edge is in a corner.
pub fn v_corner_pairs(shape: &Shape, edges: &[usize]) -> FResult<Option<Vec<Corner>>> {
    let (ef, faces, all) = (shape.edge_faces()?, shape.faces(), shape.edges());
    let scale = shape.bounding_box(false).map(|x| x.diagonal()).unwrap_or(1.0).max(1e-9);
    let near = |a: DVec3, b: DVec3| a.distance(b) < scale * 1e-9;
    let info = edges.iter().map(|&e| all[e].edge_info()).collect::<Result<Vec<_>, _>>()?;
    let plane = |f: usize| matches!(faces[f].face_surface(), Ok(k::Surface::Plane(_)));
    let ends = |i: usize| [info[i].start, info[i].end];
    let touches = |i: usize, p: DVec3| ends(i).iter().any(|&x| near(x, p));
    // (The way edge `i` runs into its end at `p`.)
    let toward = |i: usize, p: DVec3| -> FResult<DVec3> {
        let (a, b) = (info[i].first_param, info[i].last_param);
        let at_last = all[edges[i]].point_at(b).is_ok_and(|x| near(x, p));
        let inner = all[edges[i]].point_at(if at_last { b - 1e-3 * (b - a) } else { a + 1e-3 * (b - a) })?;
        Ok((p - inner).normalize())
    };
    let mut used = vec![false; edges.len()];
    let mut out = Vec::new();
    for i in 0..edges.len() {
        for j in 0..edges.len() {
            if i == j || used[i] || used[j] {
                continue;
            }
            let (Some(fi), Some(fj)) = (ef.get(edges[i]), ef.get(edges[j])) else { continue };
            let (&[i0, i1], &[j0, j1]) = (&fi[..], &fj[..]) else { continue };
            let common: Vec<u32> = [i0, i1].into_iter().filter(|f| [j0, j1].contains(f)).collect();
            let [c] = common[..] else { continue };
            let oi = if i0 == c { i1 } else { i0 } as usize;
            let oj = if j0 == c { j1 } else { j0 } as usize;
            if plane(oi) || !plane(oj) {
                continue;
            }
            let Some(q) = ends(i).into_iter().find(|&x| touches(j, x)) else { continue };
            let far_i = if near(info[i].start, q) { info[i].end } else { info[i].start };
            let far_j = if near(info[j].start, q) { info[j].end } else { info[j].start };
            let others = |p: DVec3| (0..edges.len()).filter(|&k| k != i && k != j && touches(k, p)).collect::<Vec<_>>();
            if !others(far_i).is_empty() {
                return Ok(None);
            }
            let end_b = match others(far_j)[..] {
                [] => FarEnd::Wall,
                [k] => {
                    let (ta, tb) = (toward(j, far_j)?, -toward(k, far_j)?);
                    if ta.dot(tb) > 1.0 - 1e-6 { FarEnd::Section } else { FarEnd::Mitre((ta + tb).normalize()) }
                }
                _ => return Ok(None),
            };
            used[i] = true;
            used[j] = true;
            out.push(([edges[i], edges[j]], [FarEnd::Wall, end_b]));
        }
    }
    Ok((!out.is_empty() && used.iter().all(|u| *u)).then_some(out))
}

/// Fillet `edges` of body `bi` at radius `r` where they pair into V corners: [`v_corners_body`], each face named after
/// the face it lies on, each round after its edge.
pub fn v_corners_blend(ev: &mut EvalCtx, bi: usize, edges: &[usize], r: f64) -> FResult<()> {
    let body = ev.ctx.bodies[bi].clone();
    let Some(corners) = v_corner_pairs(&body.shape, edges)? else { return Err(fail("the edges aren't V corners")) };
    let Some((shape, from)) = v_corners_body(&body.shape, &corners, r)? else { return Err(fail("the V corners' faces didn't build")) };
    let feature = ev.feature;
    let names = from
        .iter()
        .map(|f| match *f {
            FaceFrom::Old(i) => body.faces[i].clone(),
            FaceFrom::Round(e) => Arc::new(TopoName::face(feature, Role::Blend(body.edges[e].clone()))),
        })
        .collect();
    ev.replace_body(bi, shape, names);
    Ok(())
}
