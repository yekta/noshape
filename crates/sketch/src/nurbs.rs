//! Minimal NURBS curve toolkit (evaluation, derivatives, knot insertion,
//! splitting, reversal, global interpolation and conics).

#![allow(clippy::needless_range_loop)]

use glam::{DVec2, DVec3};
use serde::{Deserialize, Serialize};

/// A (possibly rational) B-spline curve in the plane.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Nurbs {
    pub degree: usize,
    /// Knot vector, `ctrl.len() + degree + 1` entries.
    pub knots: Vec<f64>,
    pub ctrl: Vec<DVec2>,
    /// Optional weights (same length as `ctrl`); `None` = non-rational.
    pub weights: Option<Vec<f64>>,
}

/// Removes the interior knot `u` up to `num` times where the curve stays within `tol` (Piegl & Tiller A5.8, on
/// homogeneous points).
fn remove_knot(p: usize, mut knots: Vec<f64>, mut pw: Vec<[f64; 3]>, u: f64, num: usize, tol: f64) -> (Vec<f64>, Vec<[f64; 3]>) {
    let dist = |a: [f64; 3], b: [f64; 3]| ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt();
    let lerp = |a: [f64; 3], b: [f64; 3], t: f64| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t];
    let Some(r) = knots.iter().rposition(|k| *k == u) else { return (knots, pw) };
    let s = knots.iter().filter(|k| **k == u).count();
    let n = pw.len() - 1;
    if r <= p || r > n || s > p {
        return (knots, pw);
    }
    let ord = p + 1;
    let (mut first, mut last) = (r - p, r - s);
    let fout = (2 * r - s - p) / 2;
    let mut t = 0;
    let mut temp = vec![[0.0; 3]; 2 * p + 1];
    while t < num.min(s) {
        let off = first - 1;
        temp[0] = pw[off];
        temp[last + 1 - off] = pw[last + 1];
        let (mut i, mut j, mut ii, mut jj) = (first, last, 1, last - off);
        while j as isize - i as isize > t as isize {
            let ai = (u - knots[i]) / (knots[i + ord + t] - knots[i]);
            let aj = (u - knots[j - t]) / (knots[j + ord] - knots[j - t]);
            temp[ii] = [0, 1, 2].map(|c| (pw[i][c] - (1.0 - ai) * temp[ii - 1][c]) / ai);
            temp[jj] = [0, 1, 2].map(|c| (pw[j][c] - aj * temp[jj + 1][c]) / (1.0 - aj));
            i += 1;
            ii += 1;
            j -= 1;
            jj -= 1;
        }
        let ok = if j < i + t {
            dist(temp[ii - 1], temp[jj + 1]) <= tol
        } else {
            let ai = (u - knots[i]) / (knots[i + ord + t] - knots[i]);
            dist(pw[i], lerp(temp[ii - 1], temp[ii + t + 1], ai)) <= tol
        };
        if !ok {
            break;
        }
        let (mut i, mut j) = (first, last);
        while j as isize - i as isize > t as isize {
            pw[i] = temp[i - off];
            pw[j] = temp[j - off];
            i += 1;
            j -= 1;
        }
        first -= 1;
        last += 1;
        t += 1;
    }
    if t == 0 {
        return (knots, pw);
    }
    knots.drain(r + 1 - t..=r);
    let (mut i, mut j) = (fout, fout);
    for k in 1..t {
        if k % 2 == 1 {
            i += 1;
        } else {
            j -= 1;
        }
    }
    for k in i + 1..=n {
        pw[j] = pw[k];
        j += 1;
    }
    pw.truncate(n + 1 - t);
    (knots, pw)
}

/// Clamped uniform knot vector on `[0, 1]`.
pub fn clamped_uniform_knots(n_ctrl: usize, degree: usize) -> Vec<f64> {
    let p = degree;
    let interior = n_ctrl.saturating_sub(p + 1);
    let mut k = Vec::with_capacity(n_ctrl + p + 1);
    k.extend(std::iter::repeat_n(0.0, p + 1));
    for i in 1..=interior {
        k.push(i as f64 / (interior + 1) as f64);
    }
    k.extend(std::iter::repeat_n(1.0, p + 1));
    k
}

impl Nurbs {
    /// Non-rational clamped uniform B-spline through the given control points.
    pub fn new(degree: usize, ctrl: Vec<DVec2>) -> Self {
        let degree = degree.min(ctrl.len().saturating_sub(1)).max(1);
        let knots = clamped_uniform_knots(ctrl.len(), degree);
        Nurbs { degree, knots, ctrl, weights: None }
    }

    /// Checks structural validity.
    pub fn is_valid(&self) -> bool {
        self.degree >= 1
            && self.ctrl.len() > self.degree
            && self.knots.len() == self.ctrl.len() + self.degree + 1
            && self.knots.windows(2).all(|w| w[1] >= w[0])
            && self.weights.as_ref().is_none_or(|w| w.len() == self.ctrl.len() && w.iter().all(|x| *x > 0.0))
            && self.knots[self.degree] < self.knots[self.ctrl.len()]
    }

    /// Rational quadratic Bézier conic with Onshape-style `rho` (0 < rho < 1).
    /// rho = 0.5 is a parabola, < 0.5 an ellipse, > 0.5 a hyperbola.
    pub fn conic(start: DVec2, control: DVec2, end: DVec2, rho: f64) -> Self {
        let rho = rho.clamp(1e-6, 1.0 - 1e-6);
        let w = rho / (1.0 - rho);
        Nurbs {
            degree: 2,
            knots: vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
            ctrl: vec![start, control, end],
            weights: Some(vec![1.0, w, 1.0]),
        }
    }

    #[inline]
    pub fn weight(&self, i: usize) -> f64 {
        self.weights.as_ref().map_or(1.0, |w| w[i])
    }

    pub fn domain(&self) -> (f64, f64) {
        (self.knots[self.degree], self.knots[self.ctrl.len()])
    }

    pub fn find_span(&self, u: f64) -> usize {
        let n = self.ctrl.len() - 1;
        let p = self.degree;
        let k = &self.knots;
        if u >= k[n + 1] {
            // last non-empty span
            let mut s = n;
            while s > p && k[s] >= k[n + 1] {
                s -= 1;
            }
            return s;
        }
        if u <= k[p] {
            let mut s = p;
            while s < n && k[s + 1] <= k[p] {
                s += 1;
            }
            return s;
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

    /// Basis functions and derivatives up to `nd` at `u` in span `span`
    /// (The NURBS Book, A2.3). Returns `ders[k][j]`, k in 0..=nd, j in 0..=p.
    pub fn basis_ders(&self, span: usize, u: f64, nd: usize) -> Vec<Vec<f64>> {
        let p = self.degree;
        let kn = &self.knots;
        let mut ndu = vec![vec![0.0; p + 1]; p + 1];
        let mut left = vec![0.0; p + 1];
        let mut right = vec![0.0; p + 1];
        ndu[0][0] = 1.0;
        for j in 1..=p {
            left[j] = u - kn[span + 1 - j];
            right[j] = kn[span + j] - u;
            let mut saved = 0.0;
            for r in 0..j {
                ndu[j][r] = right[r + 1] + left[j - r];
                let temp = if ndu[j][r] != 0.0 { ndu[r][j - 1] / ndu[j][r] } else { 0.0 };
                ndu[r][j] = saved + right[r + 1] * temp;
                saved = left[j - r] * temp;
            }
            ndu[j][j] = saved;
        }
        let mut ders = vec![vec![0.0; p + 1]; nd + 1];
        for j in 0..=p {
            ders[0][j] = ndu[j][p];
        }
        let ndc = nd.min(p);
        let mut a = [vec![0.0; p + 1], vec![0.0; p + 1]];
        for r in 0..=p {
            let (mut s1, mut s2) = (0usize, 1usize);
            a[0][0] = 1.0;
            for k in 1..=ndc {
                let mut d = 0.0;
                let rk = r as isize - k as isize;
                let pk = p - k;
                if r >= k {
                    let den = ndu[pk + 1][rk as usize];
                    a[s2][0] = if den != 0.0 { a[s1][0] / den } else { 0.0 };
                    d = a[s2][0] * ndu[rk as usize][pk];
                }
                let j1: usize = if rk >= -1 { 1 } else { (-rk) as usize };
                let j2: usize = if (r as isize - 1) <= pk as isize { k - 1 } else { p - r };
                let mut j = j1;
                while j <= j2 {
                    let idx = (rk + j as isize) as usize;
                    let den = ndu[pk + 1][idx];
                    a[s2][j] = if den != 0.0 { (a[s1][j] - a[s1][j - 1]) / den } else { 0.0 };
                    d += a[s2][j] * ndu[idx][pk];
                    j += 1;
                }
                if r <= pk {
                    let den = ndu[pk + 1][r];
                    a[s2][k] = if den != 0.0 { -a[s1][k - 1] / den } else { 0.0 };
                    d += a[s2][k] * ndu[r][pk];
                }
                ders[k][r] = d;
                std::mem::swap(&mut s1, &mut s2);
            }
        }
        let mut f = p as f64;
        for (k, row) in ders.iter_mut().enumerate().take(ndc + 1).skip(1) {
            for v in row.iter_mut() {
                *v *= f;
            }
            f *= (p - k) as f64;
        }
        ders
    }

    /// [`Nurbs::basis_ders`] for degree ≤ 3 and `nd` ≤ 2 without allocating.
    pub(crate) fn basis_ders3(&self, span: usize, u: f64, nd: usize) -> [[f64; 4]; 3] {
        let p = self.degree;
        debug_assert!(p <= 3 && nd <= 2);
        let kn = &self.knots;
        let mut ndu = [[0.0; 4]; 4];
        let mut left = [0.0; 4];
        let mut right = [0.0; 4];
        ndu[0][0] = 1.0;
        for j in 1..=p {
            left[j] = u - kn[span + 1 - j];
            right[j] = kn[span + j] - u;
            let mut saved = 0.0;
            for r in 0..j {
                ndu[j][r] = right[r + 1] + left[j - r];
                let temp = if ndu[j][r] != 0.0 { ndu[r][j - 1] / ndu[j][r] } else { 0.0 };
                ndu[r][j] = saved + right[r + 1] * temp;
                saved = left[j - r] * temp;
            }
            ndu[j][j] = saved;
        }
        let mut ders = [[0.0; 4]; 3];
        for j in 0..=p {
            ders[0][j] = ndu[j][p];
        }
        let ndc = nd.min(p);
        let mut a = [[0.0; 4]; 2];
        for r in 0..=p {
            let (mut s1, mut s2) = (0usize, 1usize);
            a[0][0] = 1.0;
            for k in 1..=ndc {
                let mut d = 0.0;
                let rk = r as isize - k as isize;
                let pk = p - k;
                if r >= k {
                    let den = ndu[pk + 1][rk as usize];
                    a[s2][0] = if den != 0.0 { a[s1][0] / den } else { 0.0 };
                    d = a[s2][0] * ndu[rk as usize][pk];
                }
                let j1: usize = if rk >= -1 { 1 } else { (-rk) as usize };
                let j2: usize = if (r as isize - 1) <= pk as isize { k - 1 } else { p - r };
                let mut j = j1;
                while j <= j2 {
                    let idx = (rk + j as isize) as usize;
                    let den = ndu[pk + 1][idx];
                    a[s2][j] = if den != 0.0 { (a[s1][j] - a[s1][j - 1]) / den } else { 0.0 };
                    d += a[s2][j] * ndu[idx][pk];
                    j += 1;
                }
                if r <= pk {
                    let den = ndu[pk + 1][r];
                    a[s2][k] = if den != 0.0 { -a[s1][k - 1] / den } else { 0.0 };
                    d += a[s2][k] * ndu[r][pk];
                }
                ders[k][r] = d;
                std::mem::swap(&mut s1, &mut s2);
            }
        }
        let mut f = p as f64;
        for (k, row) in ders.iter_mut().enumerate().take(ndc + 1).skip(1) {
            for v in row.iter_mut() {
                *v *= f;
            }
            f *= (p - k) as f64;
        }
        ders
    }

    /// Point and first two derivatives at `u`.
    pub fn eval_ders(&self, u: f64) -> [DVec2; 3] {
        let p = self.degree;
        let span = self.find_span(u);
        let mut a = [DVec2::ZERO; 3];
        let mut w = [0.0; 3];
        // Up to cubics (every sketch curve but imported ones) without allocating.
        let (d3, dn) = if p <= 3 { (self.basis_ders3(span, u, 2), Vec::new()) } else { ([[0.0; 4]; 3], self.basis_ders(span, u, 2)) };
        for k in 0..3 {
            for j in 0..=p {
                let i = span - p + j;
                let wi = self.weight(i);
                let dk = if p <= 3 { d3[k][j] } else { dn[k][j] };
                a[k] += self.ctrl[i] * (dk * wi);
                w[k] += dk * wi;
            }
        }
        if self.weights.is_none() {
            return a;
        }
        let c0 = a[0] / w[0];
        let c1 = (a[1] - c0 * w[1]) / w[0];
        let c2 = (a[2] - c1 * (2.0 * w[1]) - c0 * w[2]) / w[0];
        [c0, c1, c2]
    }

    /// Point and first three derivatives at `u` (the Flow constraint's G3).
    pub fn eval_ders3(&self, u: f64) -> [DVec2; 4] {
        let p = self.degree;
        let span = self.find_span(u);
        let d = self.basis_ders(span, u, 3);
        let mut a = [DVec2::ZERO; 4];
        let mut w = [0.0; 4];
        for k in 0..4 {
            for j in 0..=p {
                let i = span - p + j;
                let wi = self.weight(i);
                a[k] += self.ctrl[i] * (d[k][j] * wi);
                w[k] += d[k][j] * wi;
            }
        }
        if self.weights.is_none() {
            return a;
        }
        let c0 = a[0] / w[0];
        let c1 = (a[1] - c0 * w[1]) / w[0];
        let c2 = (a[2] - c1 * (2.0 * w[1]) - c0 * w[2]) / w[0];
        let c3 = (a[3] - c2 * (3.0 * w[1]) - c1 * (3.0 * w[2]) - c0 * w[3]) / w[0];
        [c0, c1, c2, c3]
    }

    pub fn point(&self, u: f64) -> DVec2 {
        let p = self.degree;
        if p > 3 {
            return self.eval_ders(u)[0];
        }
        let span = self.find_span(u);
        let basis = self.basis_ders3(span, u, 0)[0];
        let (mut a, mut w) = (DVec2::ZERO, 0.0);
        for j in 0..=p {
            let i = span - p + j;
            let wi = self.weight(i);
            a += self.ctrl[i] * (basis[j] * wi);
            w += basis[j] * wi;
        }
        if self.weights.is_none() { a } else { a / w }
    }

    /// Returns `(span, basis values N_{span-p..=span}(u), first derivatives)`
    /// of the *rational* basis R_i(u) = N_i w_i / W, used for analytic
    /// Jacobians of point-on-spline constraints.
    pub fn rational_basis(&self, u: f64) -> (usize, Vec<f64>, Vec<f64>) {
        let p = self.degree;
        let span = self.find_span(u);
        let d = self.basis_ders(span, u, 1);
        let mut w0 = 0.0;
        let mut w1 = 0.0;
        for j in 0..=p {
            let wi = self.weight(span - p + j);
            w0 += d[0][j] * wi;
            w1 += d[1][j] * wi;
        }
        let mut r0 = vec![0.0; p + 1];
        let mut r1 = vec![0.0; p + 1];
        for j in 0..=p {
            let wi = self.weight(span - p + j);
            r0[j] = d[0][j] * wi / w0;
            r1[j] = (d[1][j] * wi * w0 - d[0][j] * wi * w1) / (w0 * w0);
        }
        (span, r0, r1)
    }

    fn homog(&self) -> Vec<[f64; 3]> {
        self.ctrl
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let w = self.weight(i);
                [p.x * w, p.y * w, w]
            })
            .collect()
    }

    fn from_homog(degree: usize, knots: Vec<f64>, pw: Vec<[f64; 3]>, rational: bool) -> Self {
        let ctrl = pw.iter().map(|q| DVec2::new(q[0] / q[2], q[1] / q[2])).collect();
        let weights = rational.then(|| pw.iter().map(|q| q[2]).collect());
        Nurbs { degree, knots, ctrl, weights }
    }

    /// The same curve on its domain with clamped ends (its first and last control points on it), from any knot vector
    /// (an unrolled periodic B-spline's).
    pub fn clamped(&self) -> Nurbs {
        let p = self.degree;
        let (a, b) = self.domain();
        let mut c = self.clone();
        let mult = |c: &Nurbs, u: f64| c.knots.iter().filter(|k| **k == u).count();
        while mult(&c, a) < p {
            c = c.insert_knot(a);
        }
        while mult(&c, b) < p {
            c = c.insert_knot(b);
        }
        // With `a` p times from knot i0, C(a) is control point i0 - 1; with `b` p times up to knot i1, C(b) is i1 - p.
        let (Some(i0), Some(i1)) = (c.knots.iter().position(|k| *k == a), c.knots.iter().rposition(|k| *k == b)) else { return c };
        if i0 == 0 || i1 + 1 == c.knots.len() || i1 < p + i0 {
            return c;
        }
        let knots = std::iter::once(a).chain(c.knots[i0..=i1].iter().copied()).chain(std::iter::once(b)).collect();
        let ctrl = c.ctrl[i0 - 1..=i1 - p].to_vec();
        let weights = c.weights.as_ref().map(|w| w[i0 - 1..=i1 - p].to_vec());
        Nurbs { degree: p, knots, ctrl, weights }
    }

    /// Inserts knot `u` once (Boehm's algorithm).
    pub fn insert_knot(&self, u: f64) -> Nurbs {
        let p = self.degree;
        let k = self.find_span(u);
        let pw = self.homog();
        let n = pw.len();
        let mut q = Vec::with_capacity(n + 1);
        for (i, pi) in pw.iter().enumerate().take(k - p + 1) {
            let _ = i;
            q.push(*pi);
        }
        for i in (k - p + 1)..=k {
            let den = self.knots[i + p] - self.knots[i];
            let a = if den > 0.0 { (u - self.knots[i]) / den } else { 0.0 };
            let (p0, p1) = (pw[i - 1], pw[i]);
            q.push([
                (1.0 - a) * p0[0] + a * p1[0],
                (1.0 - a) * p0[1] + a * p1[1],
                (1.0 - a) * p0[2] + a * p1[2],
            ]);
        }
        for pi in pw.iter().skip(k) {
            q.push(*pi);
        }
        let mut knots = self.knots.clone();
        knots.insert(k + 1, u);
        Nurbs::from_homog(p, knots, q, self.weights.is_some())
    }

    fn multiplicity(&self, u: f64) -> usize {
        self.knots.iter().filter(|k| (**k - u).abs() <= 1e-14 * (1.0 + u.abs())).count()
    }

    /// Splits at parameter `u` (strictly inside the domain).
    pub fn split(&self, u: f64) -> Option<(Nurbs, Nurbs)> {
        let (a, b) = self.domain();
        let eps = 1e-12 * (b - a);
        if u <= a + eps || u >= b - eps {
            return None;
        }
        let p = self.degree;
        let mut c = self.clone();
        // snap u to an existing knot if extremely close
        let u = c.knots.iter().copied().find(|k| (k - u).abs() <= eps).unwrap_or(u);
        while c.multiplicity(u) < p {
            c = c.insert_knot(u);
        }
        let i0 = c.knots.iter().position(|k| (*k - u).abs() <= 1e-14 * (1.0 + u.abs()))?;
        let pw = c.homog();
        let rational = c.weights.is_some();
        let mut lk: Vec<f64> = c.knots[..i0].to_vec();
        lk.extend(std::iter::repeat_n(u, p + 1));
        let lc = pw[..i0].to_vec();
        let mut rk: Vec<f64> = vec![u; p + 1];
        rk.extend_from_slice(&c.knots[i0 + p..]);
        let rc = pw[i0 - 1..].to_vec();
        Some((Nurbs::from_homog(p, lk, lc, rational), Nurbs::from_homog(p, rk, rc, rational)))
    }

    /// Sub-curve on `[u0, u1]` (u0 < u1).
    pub fn sub_curve(&self, u0: f64, u1: f64) -> Nurbs {
        let (a, b) = self.domain();
        let mut c = self.clone();
        if u0 > a
            && let Some((_, r)) = c.split(u0) {
                c = r;
            }
        if u1 < b
            && let Some((l, _)) = c.split(u1) {
                c = l;
            }
        c
    }

    /// This curve followed by `next` (which starts where this ends, same degree) as one curve, the joint's knot removed
    /// as often as the two allow within `tol` (two pieces of one curve give that curve back).
    pub fn joined(&self, next: &Nurbs, tol: f64) -> Option<Nurbs> {
        let p = self.degree;
        if next.degree != p || self.weights.is_some() != next.weights.is_some() {
            return None;
        }
        let (u, b0) = (self.domain().1, next.domain().0);
        let w = self.weight(self.ctrl.len() - 1) / next.weight(0);
        let mut knots = self.knots[..self.knots.len() - 1].to_vec();
        knots.extend(next.knots[p + 1..].iter().map(|k| k - b0 + u));
        let mut pw = self.homog();
        pw.extend(next.homog()[1..].iter().map(|q| [q[0] * w, q[1] * w, q[2] * w]));
        let (knots, pw) = remove_knot(p, knots, pw, u, p, tol);
        Some(Nurbs::from_homog(p, knots, pw, self.weights.is_some()))
    }

    /// Same curve with reversed direction; parameter `u` maps to `a + b - u`.
    pub fn reversed(&self) -> Nurbs {
        let (a, b) = (self.knots[0], *self.knots.last().unwrap());
        let knots = self.knots.iter().rev().map(|k| a + b - k).collect();
        let mut ctrl = self.ctrl.clone();
        ctrl.reverse();
        let weights = self.weights.as_ref().map(|w| w.iter().rev().copied().collect());
        Nurbs { degree: self.degree, knots, ctrl, weights }
    }

    /// The cubic through `pts` with its knots at their centripetal
    /// parameters and natural ends ([`FitSystem`]).
    pub fn interpolate(pts: &[DVec2]) -> Option<Nurbs> {
        if pts.len() < 2 {
            return None;
        }
        FitSystem::new(&fit_params(pts).0, pts, None).solve()
    }

    /// The periodic cubic through `pts`, whose last point is the first (live
    /// 1836: a closed fit spline); else [`Nurbs::interpolate`].
    pub fn interpolate_periodic(pts: &[DVec2]) -> Option<Nurbs> {
        match Self::periodic_end_derivative(pts) {
            Some(d) => Self::interpolate_with_ends(pts, d, d),
            None => Self::interpolate(pts),
        }
    }

    /// Interpolation through `pts` with tangent handles `h0` (start) and
    /// `h1` (end): like Bezier control points, a handle at a third of the
    /// first / last segment gives the natural-looking end tangent.
    pub fn interpolate_with_handles(pts: &[DVec2], h0: DVec2, h1: DVec2) -> Option<Nurbs> {
        if pts.len() < 2 {
            return None;
        }
        let (d0, d1) = handle_ends(pts, h0, h1);
        Self::interpolate_with_ends(pts, d0, d1)
    }

    /// The seam derivative (centripetal parameter on [0, 1]) of the
    /// periodic cubic spline through `pts`, whose last point repeats the
    /// first: [`Nurbs::interpolate_with_ends`] with it at both ends closes
    /// the curve smoothly (Onshape's closed fit splines are periodic).
    pub fn periodic_end_derivative(pts: &[DVec2]) -> Option<DVec2> {
        let n = pts.len().checked_sub(1)?;
        if n < 3 || (pts[n] - pts[0]).length() > 1e-12 * (1.0 + pts[0].length()) {
            return None;
        }
        Seam::new(pts).map(|s| s.d)
    }

    /// Handle positions giving the natural end tangents of [`Nurbs::interpolate`].
    pub fn natural_handles(pts: &[DVec2]) -> Option<(DVec2, DVec2)> {
        let n = pts.len();
        let c = Nurbs::interpolate(pts)?;
        let (a, b) = c.domain();
        let (ub, _) = fit_params(pts);
        Some((pts[0] + c.eval_ders(a)[1] * (ub[1] / 3.0), pts[n - 1] - c.eval_ders(b)[1] * ((1.0 - ub[n - 2]) / 3.0)))
    }

    /// Interpolation through `pts` with prescribed end derivatives `d0`,
    /// `d1` (with respect to the centripetal parameter on [0, 1]); cubic
    /// with `n + 2` control points (The NURBS Book, section 9.2.2).
    pub fn interpolate_with_ends(pts: &[DVec2], d0: DVec2, d1: DVec2) -> Option<Nurbs> {
        if pts.len() < 2 {
            return None;
        }
        FitSystem::new(&fit_params(pts).0, pts, Some((d0, d1))).solve()
    }

    /// Least-squares cubic B-spline with `n_ctrl` control points (clamped
    /// uniform knots) approximating `pts` (ordered samples), interpolating
    /// the first and last sample. Parameters start chord-length and are
    /// refined by projecting the samples onto the fit a few times.
    pub fn fit_least_squares(pts: &[DVec2], n_ctrl: usize) -> Option<Nurbs> {
        let m = pts.len();
        let p = 3usize;
        if n_ctrl < p + 1 || m < n_ctrl + 2 {
            return None;
        }
        let mut total = 0.0;
        let mut ub = vec![0.0; m];
        for k in 1..m {
            total += (pts[k] - pts[k - 1]).length();
            ub[k] = total;
        }
        if total <= 1e-300 {
            return None;
        }
        ub.iter_mut().for_each(|u| *u /= total);
        ub[m - 1] = 1.0;
        // Knots spread evenly over a blend of arc length and turning angle, so
        // spans concentrate where the curve bends.
        let mut g = vec![0.0; m];
        let mut turn_total = 0.0;
        let mut turns = vec![0.0; m];
        for k in 1..m - 1 {
            let (d0, d1) = (pts[k] - pts[k - 1], pts[k + 1] - pts[k]);
            turns[k] = d0.perp_dot(d1).atan2(d0.dot(d1)).abs();
            turn_total += turns[k];
        }
        for k in 1..m {
            let lf = (ub[k] - ub[k - 1]).max(0.0);
            let tf = if turn_total > 1e-12 { 0.5 * (turns[k - 1] + turns[k]) / turn_total } else { lf };
            g[k] = g[k - 1] + 0.5 * lf + 0.5 * tf;
        }
        let gt = g[m - 1].max(1e-300);
        let interior = n_ctrl - p - 1;
        let mut knots = vec![0.0; p + 1];
        for i in 1..=interior {
            let target = gt * i as f64 / (interior + 1) as f64;
            let k = g.partition_point(|x| *x < target).clamp(1, m - 1);
            let f = if g[k] > g[k - 1] { (target - g[k - 1]) / (g[k] - g[k - 1]) } else { 0.0 };
            knots.push(ub[k - 1] + (ub[k] - ub[k - 1]) * f);
        }
        knots.extend(std::iter::repeat_n(1.0, p + 1));
        if knots.windows(2).any(|w| w[1] < w[0]) {
            knots = clamped_uniform_knots(n_ctrl, p);
        }
        let mut fit = Nurbs { degree: p, knots: knots.clone(), ctrl: vec![DVec2::ZERO; n_ctrl], weights: None };
        let (p0, pn) = (pts[0], pts[m - 1]);
        for iter in 0..4 {
            // Normal equations for the interior control points.
            let ni = n_ctrl - 2;
            let mut ata = nalgebra::DMatrix::<f64>::zeros(ni, ni);
            let mut atb = nalgebra::DMatrix::<f64>::zeros(ni, 2);
            for (k, &u) in ub.iter().enumerate().take(m - 1).skip(1) {
                let span = fit.find_span(u);
                let d = fit.basis_ders(span, u, 0);
                let mut row = vec![0.0; n_ctrl];
                for j in 0..=p {
                    row[span - p + j] = d[0][j];
                }
                let r = pts[k] - p0 * row[0] - pn * row[n_ctrl - 1];
                for a in 0..ni {
                    let ra = row[a + 1];
                    if ra == 0.0 {
                        continue;
                    }
                    atb[(a, 0)] += ra * r.x;
                    atb[(a, 1)] += ra * r.y;
                    for b in 0..ni {
                        ata[(a, b)] += ra * row[b + 1];
                    }
                }
            }
            let sol = ata.lu().solve(&atb)?;
            fit.ctrl[0] = p0;
            fit.ctrl[n_ctrl - 1] = pn;
            for a in 0..ni {
                fit.ctrl[a + 1] = DVec2::new(sol[(a, 0)], sol[(a, 1)]);
            }
            if iter == 3 {
                break;
            }
            // Parameter correction (Newton step of the foot point).
            for (k, u) in ub.iter_mut().enumerate().take(m - 1).skip(1) {
                let [c, d1, d2] = fit.eval_ders(*u);
                let r = c - pts[k];
                let den = d1.dot(d1) + r.dot(d2);
                if den.abs() > 1e-300 {
                    *u = (*u - r.dot(d1) / den).clamp(0.0, 1.0);
                }
            }
        }
        Some(fit)
    }

    /// Derivatives of an end of a clamped curve expressed through the first
    /// three control points (P0 at the end, P1, P2 inward):
    /// `C'(end) = alpha (P1-P0)`, `C''(end) = b1 (P2-P1) - b0 (P1-P0)`,
    /// where derivatives are taken in the direction pointing *away* from the end.
    pub fn end_coeffs(&self, at_end: bool) -> (f64, f64, f64) {
        let c = if at_end { self.reversed() } else { self.clone() };
        let p = c.degree as f64;
        let u = &c.knots;
        let pd = c.degree;
        let alpha = p / (u[pd + 1] - u[1]);
        if pd < 2 || c.ctrl.len() < 3 {
            return (alpha, 0.0, 0.0);
        }
        // Q0 = alpha (P1-P0), Q1 = p (P2-P1)/(u[p+2]-u[2]); C'' = (p-1)(Q1-Q0)/(u[p+1]-u[2])
        let q1 = p / (u[pd + 2] - u[2]);
        let f = (p - 1.0) / (u[pd + 1] - u[2]);
        (alpha, f * q1, f * alpha)
    }
}

/// The end derivatives (centripetal parameter on [0, 1]) of handles `h0`,
/// `h1` on the fit spline through `pts` (at least 2 points): the handles are
/// the cubic's second and second-last control points (live 1777:
/// 3 (P1 − P0) / u1).
pub(crate) fn handle_ends(pts: &[DVec2], h0: DVec2, h1: DVec2) -> (DVec2, DVec2) {
    let n = pts.len();
    let total: f64 = pts.windows(2).map(|w| span_weight(w[1] - w[0])).sum::<f64>().max(1e-300);
    let first = span_weight(pts[1] - pts[0]).max(total * 1e-9);
    let last = span_weight(pts[n - 1] - pts[n - 2]).max(total * 1e-9);
    ((h0 - pts[0]) * (3.0 * total / first), (pts[n - 1] - h1) * (3.0 * total / last))
}

/// The handles giving the fit spline through `pts` the end derivatives
/// `d0`, `d1` (per unit of its 0–1 centripetal parameter: Onshape's
/// `startDerivative` / `endDerivative`, live 1777); [`handle_ends`] reversed.
pub(crate) fn handles_for_ends(pts: &[DVec2], d0: DVec2, d1: DVec2) -> (DVec2, DVec2) {
    let n = pts.len();
    let total: f64 = pts.windows(2).map(|w| span_weight(w[1] - w[0])).sum::<f64>().max(1e-300);
    let first = span_weight(pts[1] - pts[0]).max(total * 1e-9);
    let last = span_weight(pts[n - 1] - pts[n - 2]).max(total * 1e-9);
    (pts[0] + d0 * (first / (3.0 * total)), pts[n - 1] - d1 * (last / (3.0 * total)))
}

/// The end derivatives handles `hp0`, `hp1` stand for ([`handles_for_ends`]' inverse).
pub(crate) fn ends_for_handles(pts: &[DVec2], hp0: DVec2, hp1: DVec2) -> (DVec2, DVec2) {
    let n = pts.len();
    let total: f64 = pts.windows(2).map(|w| span_weight(w[1] - w[0])).sum::<f64>().max(1e-300);
    let first = span_weight(pts[1] - pts[0]).max(total * 1e-9);
    let last = span_weight(pts[n - 1] - pts[n - 2]).max(total * 1e-9);
    ((hp0 - pts[0]) * (3.0 * total / first), (pts[n - 1] - hp1) * (3.0 * total / last))
}

/// The periodic cubic's seam through `pts` (the last point standing for the
/// first; each copy its own input, so a gradient may move them apart): its
/// second derivatives M_k (M_n = M_0) from the cyclic system
/// h[k-1] M[k-1] + 2 (h[k-1] + h[k]) M[k] + h[k] M[k+1] = r[k], solved in
/// O(n) (Sherman–Morrison), and the seam derivative.
pub(crate) struct Seam {
    pts: Vec<DVec2>,
    w: Vec<f64>,
    total: f64,
    h: Vec<f64>,
    m: Vec<DVec2>,
    pub(crate) d: DVec2,
}

impl Seam {
    pub(crate) fn new(pts: &[DVec2]) -> Option<Seam> {
        Self::with_weights(pts, pts.windows(2).map(|q| span_weight(q[1] - q[0])).collect())
    }

    /// [`Seam::new`] with the spans' weights given (a 3D curve's, for one or two of its coordinates).
    fn with_weights(pts: &[DVec2], w: Vec<f64>) -> Option<Seam> {
        let n = pts.len().checked_sub(1)?;
        if n < 3 || w.len() != n {
            return None;
        }
        let total: f64 = w.iter().sum();
        if total <= 1e-300 || w.iter().any(|x| *x <= 1e-300 * total) {
            return None;
        }
        let h: Vec<f64> = w.iter().map(|x| x / total).collect();
        let mut seam = Seam { pts: pts.to_vec(), w, total, h, m: Vec::new(), d: DVec2::ZERO };
        let r: Vec<DVec2> = (0..n).map(|k| (seam.slope(k) - seam.slope((k + n - 1) % n)) * 6.0).collect();
        seam.m = seam.solve(&r)?;
        seam.d = seam.slope(0) - (seam.m[0] * 2.0 + seam.m[1 % n]) * (seam.h[0] / 6.0);
        Some(seam)
    }

    fn slope(&self, k: usize) -> DVec2 {
        (self.pts[k + 1] - self.pts[k]) / self.h[k]
    }

    /// The cyclic system's solution for `rhs` (it is symmetric: also its
    /// adjoint).
    fn solve(&self, rhs: &[DVec2]) -> Option<Vec<DVec2>> {
        let (h, n) = (&self.h, self.h.len());
        let sub = |k: usize| h[(k + n - 1) % n];
        let diag = |k: usize| 2.0 * (h[(k + n - 1) % n] + h[k]);
        let (alpha, beta) = (h[n - 1], h[n - 1]);
        let gamma = -diag(0);
        let mut b: Vec<f64> = (0..n).map(diag).collect();
        b[0] -= gamma;
        b[n - 1] -= alpha * beta / gamma;
        let tri = |rhs: &[DVec2]| -> Option<Vec<DVec2>> {
            let mut c = vec![0.0; n];
            let mut d = vec![DVec2::ZERO; n];
            c[0] = h[0] / b[0];
            d[0] = rhs[0] / b[0];
            for k in 1..n {
                let m = b[k] - sub(k) * c[k - 1];
                if m.abs() <= 1e-300 {
                    return None;
                }
                c[k] = if k + 1 < n { h[k] / m } else { 0.0 };
                d[k] = (rhs[k] - d[k - 1] * sub(k)) / m;
            }
            for k in (0..n - 1).rev() {
                d[k] = d[k] - d[k + 1] * c[k];
            }
            Some(d)
        };
        let x = tri(rhs)?;
        let mut u = vec![DVec2::ZERO; n];
        u[0] = DVec2::splat(gamma);
        u[n - 1] = DVec2::splat(alpha);
        let z = tri(&u)?;
        let den = DVec2::ONE + z[0] + z[n - 1] * (beta / gamma);
        let f = (x[0] + x[n - 1] * (beta / gamma)) / den;
        Some((0..n).map(|k| x[k] - z[k] * f).collect())
    }

    /// The handles giving the seam derivative at both ends (the cubic's
    /// second and second-last control points).
    pub(crate) fn handles(&self) -> (DVec2, DVec2) {
        let n = self.h.len();
        (self.pts[0] + self.d * (self.h[0] / 3.0), self.pts[n] - self.d * (self.h[n - 1] / 3.0))
    }

    /// A value's gradient with respect to the points, from its gradients
    /// `g0`, `g1` with respect to the two handles (the system's adjoint: one
    /// more solve).
    pub(crate) fn handles_grad(&self, g0: DVec2, g1: DVec2) -> Option<Vec<DVec2>> {
        let n = self.h.len();
        let (h, m, d) = (&self.h, &self.m, self.d);
        let mut gp = vec![DVec2::ZERO; n + 1];
        let mut gh = vec![0.0; n];
        let mut gs = vec![DVec2::ZERO; n];
        let mut gm = vec![DVec2::ZERO; n];
        // h0 = P0 + d h[0] / 3, h1 = Pn - d h[n-1] / 3.
        gp[0] += g0;
        gp[n] += g1;
        let gd = g0 * (h[0] / 3.0) - g1 * (h[n - 1] / 3.0);
        gh[0] += g0.dot(d) / 3.0;
        gh[n - 1] -= g1.dot(d) / 3.0;
        // d = slope0 - (2 M0 + M1) h[0] / 6.
        gs[0] += gd;
        gh[0] -= gd.dot(m[0] * 2.0 + m[1 % n]) / 6.0;
        gm[0] -= gd * (2.0 * h[0] / 6.0);
        gm[1 % n] -= gd * (h[0] / 6.0);
        // M = A⁻¹ r: λ = A⁻ᵀ gm; dr = λ, dA = -λ Mᵀ.
        let lam = self.solve(&gm)?;
        for k in 0..n {
            let (km, kp) = ((k + n - 1) % n, (k + 1) % n);
            // Row k: h[km] M[km] + 2 (h[km] + h[k]) M[k] + h[k] M[kp].
            gh[km] -= lam[k].dot(m[km]) + 2.0 * lam[k].dot(m[k]);
            gh[k] -= lam[k].dot(m[kp]) + 2.0 * lam[k].dot(m[k]);
            // r[k] = 6 (slope k - slope km).
            gs[k] += lam[k] * 6.0;
            gs[km] -= lam[k] * 6.0;
        }
        // slope k = (P[k+1] - P[k]) / h[k].
        for k in 0..n {
            let q = self.pts[k + 1] - self.pts[k];
            gp[k + 1] += gs[k] / h[k];
            gp[k] -= gs[k] / h[k];
            gh[k] -= gs[k].dot(q) / (h[k] * h[k]);
        }
        // h k = w k / W, w k = |P[k+1] - P[k]|^(1/2).
        let sum: f64 = (0..n).map(|k| gh[k] * self.w[k]).sum::<f64>() / (self.total * self.total);
        for k in 0..n {
            let gw = gh[k] / self.total - sum;
            let q = self.pts[k + 1] - self.pts[k];
            let l = q.length();
            let dq = q * (gw * 0.5 / (l * l.sqrt()));
            gp[k + 1] += dq;
            gp[k] -= dq;
        }
        Some(gp)
    }
}

/// A fit span's share of the parameter before normalising: the square root
/// of its chord (Onshape's fit splines are centripetal: live 1777, std
/// fitSpline.fs).
pub(crate) fn span_weight(d: DVec2) -> f64 {
    d.length().sqrt()
}

/// Centripetal parameters of `pts` on [0, 1] (uniform when all points
/// coincide) and the sum of the span weights.
pub(crate) fn fit_params(pts: &[DVec2]) -> (Vec<f64>, f64) {
    let n = pts.len();
    let total: f64 = pts.windows(2).map(|w| span_weight(w[1] - w[0])).sum();
    let mut ub = vec![0.0; n];
    for k in 1..n {
        ub[k] = if total <= 1e-300 { k as f64 / (n - 1) as f64 } else { ub[k - 1] + span_weight(pts[k] - pts[k - 1]) / total };
    }
    ub[n - 1] = 1.0;
    (ub, total)
}

/// The closed cubic through 3D `pts` (the last point the first) as Onshape's closed opFitSpline: periodic, at the
/// centripetal parameters, as a closed sketch spline (live 1836): [`fit_3d`] with the seam's derivative at both ends.
pub fn fit_3d_closed(pts: &[DVec3]) -> Option<(Vec<f64>, Vec<DVec3>)> {
    let n = pts.len().checked_sub(1)?;
    if n < 3 || (pts[n] - pts[0]).length() > 1e-12 * (1.0 + pts[0].length()) {
        return None;
    }
    let w: Vec<f64> = pts.windows(2).map(|q| (q[1] - q[0]).length().sqrt()).collect();
    let xy: Vec<DVec2> = pts.iter().map(|p| DVec2::new(p.x, p.y)).collect();
    let z: Vec<DVec2> = pts.iter().map(|p| DVec2::new(p.z, 0.0)).collect();
    let (a, b) = (Seam::with_weights(&xy, w.clone())?, Seam::with_weights(&z, w)?);
    let d = DVec3::new(a.d.x, a.d.y, b.d.x);
    fit_3d(pts, Some((d, d)))
}

/// The cubic through 3D `pts` as Onshape's opFitSpline (live 2052): knots at the centripetal parameters on [0, 1],
/// natural ends, or the end derivatives `ends` (with respect to that parameter). The full knot vector and the
/// control points; `None` for fewer than two points or a singular system.
pub fn fit_3d(pts: &[DVec3], ends: Option<(DVec3, DVec3)>) -> Option<(Vec<f64>, Vec<DVec3>)> {
    let (start, end) = ends.unzip();
    fit_3d_ends(pts, start, end)
}

/// [`fit_3d`] with each end's derivative on its own: an end without one is natural (std's opFitSpline with only an
/// end derivative, c2-surf-intro-examples' 3D fit spline 2: 171.648 mm as live's).
pub fn fit_3d_ends(pts: &[DVec3], start: Option<DVec3>, end: Option<DVec3>) -> Option<(Vec<f64>, Vec<DVec3>)> {
    let n = pts.len();
    if n < 2 {
        return None;
    }
    let total: f64 = pts.windows(2).map(|w| (w[1] - w[0]).length().sqrt()).sum();
    let mut ub = vec![0.0; n];
    for k in 1..n {
        ub[k] = if total <= 1e-300 { k as f64 / (n - 1) as f64 } else { ub[k - 1] + (pts[k] - pts[k - 1]).length().sqrt() / total };
    }
    ub[n - 1] = 1.0;
    let xy: Vec<DVec2> = pts.iter().map(|p| DVec2::new(p.x, p.y)).collect();
    let z: Vec<DVec2> = pts.iter().map(|p| DVec2::new(p.z, 0.0)).collect();
    let xy_of = |d: Option<DVec3>| d.map(|d| DVec2::new(d.x, d.y));
    let z_of = |d: Option<DVec3>| d.map(|d| DVec2::new(d.z, 0.0));
    let a = FitSystem::with_ends(&ub, &xy, xy_of(start), xy_of(end));
    let b = FitSystem::with_ends(&ub, &z, z_of(start), z_of(end));
    let lu = a.factor()?;
    let (c, d) = (a.solve_with(&lu), b.solve_with(&lu));
    Some((c.knots, c.ctrl.iter().zip(&d.ctrl).map(|(p, q)| DVec3::new(p.x, p.y, q.x)).collect()))
}

/// The linear system of a fit spline: a cubic through `pts` at the
/// parameters `ub` with its knots there (live 1777), `n + 2` control
/// points; the ends take the derivatives `ends`, else a zero second
/// derivative (natural: the Spur Gear's root fillet as live's, 0.378848 mm).
/// Nonzero only in a band, so it factors in O(n).
pub(crate) struct FitSystem {
    pub degree: usize,
    pub knots: Vec<f64>,
    /// One row per control point: parameter, derivative order, right-hand side.
    pub rows: Vec<(f64, usize, DVec2)>,
}

impl FitSystem {
    pub(crate) fn new(ub: &[f64], pts: &[DVec2], ends: Option<(DVec2, DVec2)>) -> Self {
        let (d0, d1) = ends.unzip();
        Self::with_ends(ub, pts, d0, d1)
    }

    /// [`FitSystem::new`] with each end's derivative on its own (natural where none).
    pub(crate) fn with_ends(ub: &[f64], pts: &[DVec2], start: Option<DVec2>, end: Option<DVec2>) -> Self {
        let n = pts.len();
        let degree = 3;
        let nc = n + 2;
        let mut knots = vec![0.0; nc + degree + 1];
        for k in knots.iter_mut().skip(nc) {
            *k = 1.0;
        }
        Self::set_knots(ub, degree, &mut knots);
        // Rows: position at 0, the start condition, interior positions, the end condition, position at 1.
        let condition = |d: Option<DVec2>| d.map_or((2, DVec2::ZERO), |d| (1, d));
        let ((o0, d0), (o1, d1)) = (condition(start), condition(end));
        let mut rows: Vec<(f64, usize, DVec2)> = vec![(0.0, 0, pts[0]), (0.0, o0, d0)];
        rows.extend((1..n - 1).map(|k| (ub[k], 0, pts[k])));
        rows.extend([(1.0, o1, d1), (1.0, 0, pts[n - 1])]);
        FitSystem { degree, knots, rows }
    }

    /// The internal knots: the interior parameters.
    pub(crate) fn set_knots(ub: &[f64], p: usize, knots: &mut [f64]) {
        for j in 0..ub.len().saturating_sub(2) {
            knots[p + 1 + j] = ub[j + 1];
        }
    }

    /// The interior parameter index row `r` sits at (`None`: an end row).
    pub(crate) fn row_param(&self, r: usize) -> Option<usize> {
        (r >= 2 && r + 2 < self.rows.len()).then(|| r - 1)
    }

    /// A curve with this system's knots (control points zero) for basis evaluations.
    pub(crate) fn frame(&self) -> Nurbs {
        Nurbs { degree: self.degree, knots: self.knots.clone(), ctrl: vec![DVec2::ZERO; self.rows.len()], weights: None }
    }

    /// The `der`-th derivative basis at `u`: the first control point index and the p + 1 coefficients.
    /// Entries past the degree are zero.
    pub(crate) fn basis_row(frame: &Nurbs, u: f64, der: usize) -> (usize, [f64; 4]) {
        let span = frame.find_span(u);
        (span - frame.degree, frame.basis_ders3(span, u, der)[der])
    }

    pub(crate) fn factor(&self) -> Option<crate::linalg::BandLu> {
        let nc = self.rows.len();
        let frame = self.frame();
        let mut a = vec![0.0; nc * nc];
        let (mut kl, mut ku) = (0usize, 0usize);
        for (r, &(u, der, _)) in self.rows.iter().enumerate() {
            let (first, c) = Self::basis_row(&frame, u, der);
            for (j, v) in c[..=self.degree].iter().enumerate() {
                let col = first + j;
                a[r * nc + col] = *v;
                if *v != 0.0 {
                    kl = kl.max(r.saturating_sub(col));
                    ku = ku.max(col.saturating_sub(r));
                }
            }
        }
        crate::linalg::BandLu::factor(a, nc, kl, ku)
    }

    /// The interpolating curve, `None` if the system is singular.
    pub(crate) fn solve(&self) -> Option<Nurbs> {
        Some(self.solve_with(&self.factor()?))
    }

    pub(crate) fn solve_with(&self, lu: &crate::linalg::BandLu) -> Nurbs {
        let mut x: Vec<f64> = self.rows.iter().map(|r| r.2.x).collect();
        let mut y: Vec<f64> = self.rows.iter().map(|r| r.2.y).collect();
        lu.solve(&mut x);
        lu.solve(&mut y);
        let ctrl = x.into_iter().zip(y).map(|(x, y)| DVec2::new(x, y)).collect();
        Nurbs { degree: self.degree, knots: self.knots.clone(), ctrl, weights: None }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Nurbs {
        Nurbs::new(
            3,
            vec![
                DVec2::new(0.0, 0.0),
                DVec2::new(1.0, 2.0),
                DVec2::new(3.0, 3.0),
                DVec2::new(4.0, 0.0),
                DVec2::new(6.0, 1.0),
            ],
        )
    }

    #[test]
    fn endpoints_and_derivs() {
        let c = sample();
        assert!((c.point(0.0) - DVec2::ZERO).length() < 1e-12);
        assert!((c.point(1.0) - DVec2::new(6.0, 1.0)).length() < 1e-12);
        let h = 1e-6;
        for &u in &[0.1, 0.37, 0.5, 0.81] {
            let d = c.eval_ders(u);
            let fd = (c.point(u + h) - c.point(u - h)) / (2.0 * h);
            assert!((d[1] - fd).length() < 1e-6, "{u}");
            let fd2 = (c.eval_ders(u + h)[1] - c.eval_ders(u - h)[1]) / (2.0 * h);
            assert!((d[2] - fd2).length() < 1e-4);
        }
        let (alpha, b1, b0) = c.end_coeffs(false);
        let d = c.eval_ders(0.0);
        let p = &c.ctrl;
        assert!((d[1] - (p[1] - p[0]) * alpha).length() < 1e-9);
        assert!((d[2] - ((p[2] - p[1]) * b1 - (p[1] - p[0]) * b0)).length() < 1e-9);
    }

    #[test]
    fn split_and_reverse() {
        let c = sample();
        let (l, r) = c.split(0.4).unwrap();
        for i in 0..=10 {
            let u = 0.4 * i as f64 / 10.0;
            assert!((l.point(u) - c.point(u)).length() < 1e-10);
            let u2 = 0.4 + 0.6 * i as f64 / 10.0;
            assert!((r.point(u2) - c.point(u2)).length() < 1e-10);
        }
        let rv = c.reversed();
        assert!((rv.point(0.3) - c.point(0.7)).length() < 1e-10);
        let conic = Nurbs::conic(DVec2::new(1.0, 0.0), DVec2::new(1.0, 1.0), DVec2::new(0.0, 1.0), std::f64::consts::FRAC_1_SQRT_2 / (1.0 + std::f64::consts::FRAC_1_SQRT_2));
        // weight = cos(45deg) -> exact quarter circle
        for i in 0..=8 {
            let p = conic.point(i as f64 / 8.0);
            assert!((p.length() - 1.0).abs() < 1e-9);
        }
        let (a, b) = conic.split(0.3).unwrap();
        assert!((a.point(0.2) - conic.point(0.2)).length() < 1e-10);
        assert!((b.point(0.9) - conic.point(0.9)).length() < 1e-10);
    }

    #[test]
    fn split_pieces_join_back_into_the_curve() {
        let conic = Nurbs::conic(DVec2::new(1.0, 0.0), DVec2::new(1.0, 1.0), DVec2::new(0.0, 1.0), 0.4);
        for c in [sample(), conic] {
            let (l, r) = c.split(0.4).unwrap();
            let j = l.joined(&r, 1e-12).unwrap();
            assert_eq!((j.ctrl.len(), j.knots.len()), (c.ctrl.len(), c.knots.len()));
            for i in 0..=10 {
                let u = i as f64 / 10.0;
                assert!((j.point(u) - c.point(u)).length() < 1e-12);
            }
            // Reversed pieces (a loop running against the curve) join into the reversed curve.
            let j = r.reversed().joined(&l.reversed(), 1e-12).unwrap();
            assert_eq!(j.ctrl.len(), c.ctrl.len());
            assert!((j.point(j.domain().0 + 0.25) - c.point(0.75)).length() < 1e-12);
        }
        // Pieces of different curves meeting at a corner stay apart at the joint.
        let a = Nurbs::new(2, vec![DVec2::ZERO, DVec2::new(1.0, 1.0), DVec2::new(2.0, 0.0)]);
        let b = Nurbs::new(2, vec![DVec2::new(2.0, 0.0), DVec2::new(3.0, 1.0), DVec2::new(4.0, 0.0)]);
        assert_eq!(a.joined(&b, 1e-12).unwrap().ctrl.len(), 5);
    }

    #[test]
    fn interpolation_passes_through_points() {
        let pts = vec![DVec2::new(0.0, 0.0), DVec2::new(1.0, 1.0), DVec2::new(2.0, 0.5), DVec2::new(3.0, 2.0), DVec2::new(4.0, 0.0)];
        let c = Nurbs::interpolate(&pts).unwrap();
        assert!(c.is_valid());
        // every fit point must lie on the curve
        for q in &pts {
            let mut best = f64::MAX;
            for i in 0..=4000 {
                best = best.min((c.point(i as f64 / 4000.0) - *q).length());
            }
            assert!(best < 1e-3, "{best}");
        }
        assert!((c.point(0.0) - pts[0]).length() < 1e-12);
        assert!((c.point(1.0) - pts[4]).length() < 1e-12);
    }
}
