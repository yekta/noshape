//! NURBS curves and surfaces (OCCT's B-splines made non-periodic, knots listed with their multiplicities):
//! points and derivatives (Piegl & Tiller, The NURBS Book, A2.3 / A3.2 / A3.6 / A4.2 / A4.4), and a point's
//! parameters (from the nearest sample, then Newton's method).

use glam::{DVec2, DVec3, DVec4};
use std::sync::OnceLock;

/// A curve in 3D (2D ones have z = 0): its degree, knots (each as often as its multiplicity), poles, and weights
/// (empty: polynomial); `spans`: its pieces as polynomials, made when first evaluated (`Default` when making one).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NurbsCurve {
    pub degree: usize,
    pub knots: Vec<f64>,
    pub poles: Vec<DVec3>,
    pub weights: Vec<f64>,
    pub spans: Spans,
}

/// A NURBS curve's non-empty knot spans as Bézier pieces of its homogeneous form (w x, w y, w z, w): (start, end,
/// control points). Evaluated by de Casteljau's algorithm instead of the basis functions each time. Then their
/// control points' boxes, then `param_of`'s samples as runs on one span each (span, first, past the last), then the
/// spans' lengths summed (`length`: the length before each span), then those runs' sample points (each run's when
/// first looked at).
#[derive(Debug, Default)]
pub struct Spans(OnceLock<Vec<(f64, f64, Vec<DVec4>)>>, OnceLock<Vec<(DVec3, DVec3)>>, OnceLock<Vec<(usize, usize, usize)>>, OnceLock<Vec<f64>>, OnceLock<Vec<RunPoints>>);

/// One run's sample points, made when first looked at.
type RunPoints = OnceLock<Vec<DVec3>>;

impl Clone for Spans {
    /// (Empty: a copy's poles may be changed, scaled.)
    fn clone(&self) -> Spans {
        Spans::default()
    }
}

impl PartialEq for Spans {
    /// (A cache: no part of the curve.)
    fn eq(&self, _: &Spans) -> bool {
        true
    }
}

/// A surface: degrees, knots, poles row by row (`poles[i * nv + j]`, i along u), weights likewise (empty:
/// polynomial).
#[derive(Clone, Debug, PartialEq)]
pub struct NurbsSurface {
    pub udegree: usize,
    pub vdegree: usize,
    pub uknots: Vec<f64>,
    pub vknots: Vec<f64>,
    pub nu: usize,
    pub nv: usize,
    pub poles: Vec<DVec3>,
    pub weights: Vec<f64>,
}

/// A box of a surface's parameters: from and to, along u and v.
type Window = ((f64, f64), (f64, f64));

/// A surface's grid of samples, for the searches of many points' parameters ([`NurbsSurface::param_among`]).
#[derive(Default)]
pub struct Samples(OnceLock<Vec<DVec3>>);

/// The knot span holding `t` (A2.1): `knots[s] <= t < knots[s + 1]`, the last span at the end.
fn span(knots: &[f64], degree: usize, n: usize, t: f64) -> usize {
    // n poles: spans degree..n-1.
    if t >= knots[n] {
        return n - 1;
    }
    if t <= knots[degree] {
        return degree;
    }
    let (mut lo, mut hi) = (degree, n);
    while hi - lo > 1 {
        let mid = (lo + hi) / 2;
        if t < knots[mid] {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    lo
}

/// Degrees up to this (OCCT's limit is 25).
pub const MAX_DEGREE: usize = 25;
const M: usize = MAX_DEGREE + 1;

/// The non-zero basis functions at `t` and their derivatives up to `nd` (≤ 2) (A2.3): `ders[k][j]` is the k-th
/// derivative of N(s - p + j). On the stack (low degrees on short arrays: less to clear).
fn basis_derivs(knots: &[f64], s: usize, t: f64, p: usize, nd: usize) -> [[f64; M]; 3] {
    if p >= 8 {
        return basis_derivs_n::<M>(knots, s, t, p, nd);
    }
    let short = basis_derivs_n::<8>(knots, s, t, p, nd);
    let mut out = [[0.0; M]; 3];
    for (o, x) in out.iter_mut().zip(short) {
        o[..8].copy_from_slice(&x);
    }
    out
}

/// The non-zero basis functions at `t` alone (A2.2), on the stack.
fn basis(knots: &[f64], s: usize, t: f64, p: usize) -> [f64; M] {
    if p >= 8 {
        return basis_n::<M>(knots, s, t, p);
    }
    let mut out = [0.0; M];
    out[..8].copy_from_slice(&basis_n::<8>(knots, s, t, p));
    out
}

/// [`basis_derivs`] on arrays `N` long (more than the degree).
fn basis_derivs_n<const N: usize>(knots: &[f64], s: usize, t: f64, p: usize, nd: usize) -> [[f64; N]; 3] {
    let mut ndu = [[0.0; N]; N];
    let (mut left, mut right) = ([0.0; N], [0.0; N]);
    ndu[0][0] = 1.0;
    for j in 1..=p {
        left[j] = t - knots[s + 1 - j];
        right[j] = knots[s + j] - t;
        let mut saved = 0.0;
        for r in 0..j {
            ndu[j][r] = right[r + 1] + left[j - r];
            let tmp = ndu[r][j - 1] / ndu[j][r];
            ndu[r][j] = saved + right[r + 1] * tmp;
            saved = left[j - r] * tmp;
        }
        ndu[j][j] = saved;
    }
    let nd = nd.min(p).min(2);
    let mut ders = [[0.0; N]; 3];
    for j in 0..=p {
        ders[0][j] = ndu[j][p];
    }
    let mut a = [[0.0; N]; 2];
    for r in 0..=p {
        let (mut s1, mut s2) = (0usize, 1usize);
        a[0][0] = 1.0;
        for k in 1..=nd {
            let mut d = 0.0;
            let (rk, pk) = (r as isize - k as isize, p - k);
            if r >= k {
                a[s2][0] = a[s1][0] / ndu[pk + 1][rk as usize];
                d = a[s2][0] * ndu[rk as usize][pk];
            }
            let j1 = if rk >= -1 { 1 } else { (-rk) as usize };
            let j2 = if (r as isize - 1) <= pk as isize { k - 1 } else { p - r };
            for j in j1..=j2 {
                let rkj = (rk + j as isize) as usize;
                a[s2][j] = (a[s1][j] - a[s1][j - 1]) / ndu[pk + 1][rkj];
                d += a[s2][j] * ndu[rkj][pk];
            }
            if r <= pk {
                a[s2][k] = -a[s1][k - 1] / ndu[pk + 1][r];
                d += a[s2][k] * ndu[r][pk];
            }
            ders[k][r] = d;
            std::mem::swap(&mut s1, &mut s2);
        }
    }
    // Row k times p! / (p - k)!.
    let mut f = p as f64;
    for (k, row) in ders.iter_mut().enumerate().skip(1).take(nd) {
        for v in row.iter_mut().take(p + 1) {
            *v *= f;
        }
        f *= (p - k) as f64;
    }
    ders
}

/// One direction of a surface for [`FirstDerivs`]: of each knot span what its basis functions divide by (one over the
/// knots' distances, in the order they are used).
struct Along<'a> {
    knots: &'a [f64],
    degree: usize,
    n: usize,
    parts: Vec<f64>,
}

impl<'a> Along<'a> {
    fn new(knots: &'a [f64], degree: usize, n: usize) -> Along<'a> {
        let parts = (degree..n).flat_map(|s| (1..=degree).flat_map(move |j| (0..j).map(move |r| 1.0 / (knots[s + r + 1] - knots[s + r + 1 - j])))).collect();
        Along { knots, degree, n, parts }
    }

    /// The first pole at `t`, and its basis functions with their slopes ([`basis_derivs_n`]'s first two rows, in pairs).
    fn at<const N: usize>(&self, t: f64) -> (usize, [[f64; 2]; N]) {
        // (Lines, quadrics and cubics in a row without loops.)
        match self.degree {
            1 => self.at_degree(1, t),
            2 => self.at_degree(2, t),
            3 => self.at_degree(3, t),
            p => self.at_degree(p, t),
        }
    }

    #[inline(always)]
    fn at_degree<const N: usize>(&self, p: usize, t: f64) -> (usize, [[f64; 2]; N]) {
        let s = span(self.knots, p, self.n, t);
        let each = p * (p + 1) / 2;
        let parts = &self.parts[(s - p) * each..][..each];
        let knots = &self.knots[s + 1 - p..][..2 * p];
        let mut n = [[0.0; 2]; N];
        let (mut left, mut right) = ([0.0; N], [0.0; N]);
        n[0][0] = 1.0;
        let mut k = 0;
        for j in 1..=p {
            left[j] = t - knots[p - j];
            right[j] = knots[p + j - 1] - t;
            let mut saved = 0.0;
            for r in 0..j {
                let part = n[r][0] * parts[k];
                k += 1;
                if j == p {
                    n[r][1] -= p as f64 * part;
                    n[r + 1][1] = p as f64 * part;
                }
                n[r][0] = saved + right[r + 1] * part;
                saved = left[j - r] * part;
            }
            n[j][0] = saved;
        }
        (s - p, n)
    }
}

/// A surface's points and first derivatives, for a mesh, which takes them at every node, side and triangle.
pub struct FirstDerivs<'a> {
    s: &'a NurbsSurface,
    u: Along<'a>,
    v: Along<'a>,
}

impl<'a> FirstDerivs<'a> {
    pub fn new(s: &'a NurbsSurface) -> FirstDerivs<'a> {
        FirstDerivs { s, u: Along::new(&s.uknots, s.udegree, s.nu), v: Along::new(&s.vknots, s.vdegree, s.nv) }
    }

    /// [S, Su, Sv] at (u, v).
    pub fn at(&self, u: f64, v: f64) -> [DVec3; 3] {
        match self.s.udegree.max(self.s.vdegree) {
            0..4 => self.at_n::<4>(u, v),
            4..8 => self.at_n::<8>(u, v),
            8..16 => self.at_n::<16>(u, v),
            _ => self.at_n::<M>(u, v),
        }
    }

    fn at_n<const N: usize>(&self, u: f64, v: f64) -> [DVec3; 3] {
        let (p, q) = (self.s.udegree, self.s.vdegree);
        let ((i, along_u), (j, along_v)) = (self.u.at::<N>(u), self.v.at::<N>(v));
        let (along_u, along_v) = (&along_u[..=p], &along_v[..=q]);
        let first = |a: usize| (i + a) * self.s.nv + j;
        if self.s.weights.is_empty() {
            return sums(along_u, along_v, |a| self.s.poles[first(a)..][..=q].iter().map(|x| x.to_array())).map(DVec3::from_array);
        }
        // The homogeneous ones, then the quotient rule.
        let row = |a: usize| self.s.poles[first(a)..][..=q].iter().zip(&self.s.weights[first(a)..][..=q]).map(|(x, &w)| (*x * w).extend(w).to_array());
        let [a, au, av] = sums(along_u, along_v, row).map(DVec4::from_array);
        let s = a.truncate() / a.w;
        [s, (au.truncate() - s * au.w) / a.w, (av.truncate() - s * av.w) / a.w]
    }
}

/// The sums of the poles (`row`: those of one u, along v) by the basis functions along u and v, by u's slopes and by v's.
fn sums<const D: usize, R: Iterator<Item = [f64; D]>>(u: &[[f64; 2]], v: &[[f64; 2]], row: impl Fn(usize) -> R) -> [[f64; D]; 3] {
    let mut all = [[0.0; D]; 3];
    for (a, &[n, slope]) in u.iter().enumerate() {
        // (Each coordinate's two sums side by side.)
        let mut along = [[0.0; 2]; D];
        for (x, m) in row(a).zip(v) {
            for (sum, x) in along.iter_mut().zip(x) {
                *sum = [sum[0] + x * m[0], sum[1] + x * m[1]];
            }
        }
        for (d, [at, by_v]) in along.into_iter().enumerate() {
            all[0][d] += at * n;
            all[1][d] += at * slope;
            all[2][d] += by_v * n;
        }
    }
    all
}

/// [`basis`] likewise.
fn basis_n<const N: usize>(knots: &[f64], s: usize, t: f64, p: usize) -> [f64; N] {
    let mut n = [0.0; N];
    let (mut left, mut right) = ([0.0; N], [0.0; N]);
    n[0] = 1.0;
    for j in 1..=p {
        left[j] = t - knots[s + 1 - j];
        right[j] = knots[s + j] - t;
        let mut saved = 0.0;
        for r in 0..j {
            let tmp = n[r] / (right[r + 1] + left[j - r]);
            n[r] = saved + right[r + 1] * tmp;
            saved = left[j - r] * tmp;
        }
        n[j] = saved;
    }
    n
}

/// The point and derivatives [S, Su, Sv, Suu, Suv, Svv] from the homogeneous ones (k along u, l along v): the quotient
/// rule (A4.4).
#[inline(always)]
fn quotient(aw: [[DVec3; 3]; 3], w: [[f64; 3]; 3]) -> [DVec3; 6] {
    let mut s = [[DVec3::ZERO; 3]; 3];
    for k in 0..=2 {
        for l in 0..=(2 - k) {
            let mut v = aw[k][l];
            for j in 1..=l {
                v -= s[k][l - j] * (binom(l, j) * w[0][j]);
            }
            for i in 1..=k {
                v -= s[k - i][l] * (binom(k, i) * w[i][0]);
                let mut v2 = DVec3::ZERO;
                for j in 1..=l {
                    v2 += s[k - i][l - j] * (binom(l, j) * w[i][j]);
                }
                v -= v2 * binom(k, i);
            }
            s[k][l] = v / w[0][0];
        }
    }
    [s[0][0], s[1][0], s[0][1], s[2][0], s[1][1], s[0][2]]
}

/// Binomial coefficient.
fn binom(n: usize, k: usize) -> f64 {
    (0..k).fold(1.0, |acc, i| acc * (n - i) as f64 / (i + 1) as f64)
}

/// De Casteljau's point of the Bézier piece with control points `q` at `s` (0..1).
fn casteljau<const N: usize>(q: &[DVec4], s: f64) -> DVec4 {
    let p = q.len() - 1;
    let mut v = [DVec4::ZERO; N];
    v[..=p].copy_from_slice(q);
    for level in 1..=p {
        for i in 0..=p - level {
            v[i] = v[i] * (1.0 - s) + v[i + 1] * s;
        }
    }
    v[0]
}

/// The same with its first and second derivatives (over a span `h` long).
fn casteljau_derivs<const N: usize>(q: &[DVec4], s: f64, h: f64) -> [DVec4; 3] {
    let p = q.len() - 1;
    let mut v = [DVec4::ZERO; N];
    v[..=p].copy_from_slice(q);
    let (mut d1, mut d2) = (DVec4::ZERO, DVec4::ZERO);
    for level in 1..=p {
        if level == p - 1 && p >= 2 {
            // The last three points: the second derivative.
            d2 = (v[2] - v[1] * 2.0 + v[0]) * ((p * (p - 1)) as f64 / (h * h));
        }
        if level == p {
            d1 = (v[1] - v[0]) * (p as f64 / h);
        }
        for i in 0..=p - level {
            v[i] = v[i] * (1.0 - s) + v[i + 1] * s;
        }
    }
    [v[0], d1, d2]
}

impl NurbsCurve {
    /// Its parameter range.
    pub fn range(&self) -> (f64, f64) {
        (self.knots[self.degree], self.knots[self.poles.len()])
    }

    /// The poles its part from `lo` to `hi` lies in the hull of (weights positive).
    pub fn poles_of(&self, lo: f64, hi: f64) -> &[DVec3] {
        let (p, n) = (self.degree, self.poles.len());
        let (a, b) = (span(&self.knots, p, n, lo.min(hi)), span(&self.knots, p, n, lo.max(hi)));
        &self.poles[a - p..=b]
    }

    /// Its spans as Bézier pieces (made once; empty when its knots aren't clamped at both ends).
    /// Boxes holding it: each knot span cut in `n` by de Casteljau, its piece's parameter range and its control
    /// points' box (empty where its weights aren't all positive or it has no spans).
    pub(crate) fn piece_boxes(&self, n: usize) -> Vec<(f64, f64, DVec3, DVec3)> {
        let mut out = Vec::new();
        for (a, b, q) in self.spans() {
            if q.iter().any(|h| h.w <= 0.0) {
                return Vec::new();
            }
            // The rest of the span after each cut, cut again at the next piece's end.
            let mut rest = q.clone();
            for k in 0..n {
                let t = 1.0 / (n - k) as f64;
                let mut left = Vec::with_capacity(rest.len());
                let mut v = rest.clone();
                let m = v.len();
                let mut right = vec![DVec4::ZERO; m];
                for r in 0..m {
                    left.push(v[0]);
                    right[m - 1 - r] = v[m - 1 - r];
                    for i in 0..m - 1 - r {
                        v[i] = v[i] * (1.0 - t) + v[i + 1] * t;
                    }
                }
                let (lo, hi) = left.iter().map(|h| h.truncate() / h.w).fold((DVec3::INFINITY, DVec3::NEG_INFINITY), |(l, h), x| (l.min(x), h.max(x)));
                let (ta, tb) = (a + (b - a) * k as f64 / n as f64, a + (b - a) * (k + 1) as f64 / n as f64);
                out.push((ta, tb, lo, hi));
                rest = right;
            }
        }
        out
    }

    pub(crate) fn spans(&self) -> &[(f64, f64, Vec<DVec4>)] {
        self.spans.0.get_or_init(|| {
            let (p, np) = (self.degree, self.poles.len());
            let u = &self.knots;
            let m = u.len() - 1;
            if p == 0 || u.len() != np + p + 1 || u[..=p].iter().any(|&k| k != u[0]) || u[m - p..].iter().any(|&k| k != u[m]) {
                return Vec::new();
            }
            let pw: Vec<DVec4> = (0..np).map(|i| {
                let w = if self.weights.is_empty() { 1.0 } else { self.weights[i] };
                (self.poles[i] * w).extend(w)
            }).collect();
            // Knot insertion to full multiplicity (A5.6).
            let mut out = Vec::new();
            let (mut a, mut b) = (p, p + 1);
            let mut q: Vec<DVec4> = pw[..=p].to_vec();
            let mut alphas = vec![0.0; p + 1];
            while b < m {
                let i = b;
                while b < m && u[b + 1] == u[b] {
                    b += 1;
                }
                let mult = b - i + 1;
                let mut next = vec![DVec4::ZERO; p + 1];
                if mult < p {
                    let numer = u[b] - u[a];
                    for j in (mult + 1..=p).rev() {
                        alphas[j - mult - 1] = numer / (u[a + j] - u[a]);
                    }
                    let r = p - mult;
                    for j in 1..=r {
                        let save = r - j;
                        let s = mult + j;
                        for k in (s..=p).rev() {
                            let al = alphas[k - s];
                            q[k] = q[k] * al + q[k - 1] * (1.0 - al);
                        }
                        if b < m {
                            next[save] = q[p];
                        }
                    }
                }
                out.push((u[a], u[b], std::mem::take(&mut q)));
                if b < m {
                    for k in p - mult.min(p)..=p {
                        next[k] = pw[b - p + k];
                    }
                    q = next;
                    a = b;
                    b += 1;
                }
            }
            if !q.is_empty() {
                out.push((u[a], u[b.min(m)], q));
            }
            out
        })
    }

    /// Its spans' boxes (by span as `spans`; made once; empty where it has none or a weight isn't positive): each
    /// span's part of the curve lies in its box (its control points').
    pub(crate) fn span_boxes(&self) -> &[(DVec3, DVec3)] {
        self.spans.1.get_or_init(|| {
            let spans = self.spans();
            if spans.iter().any(|x| x.2.iter().any(|h| h.w <= 0.0)) {
                return Vec::new();
            }
            spans.iter().map(|x| x.2.iter().map(|h| h.truncate() / h.w).fold((DVec3::INFINITY, DVec3::NEG_INFINITY), |(l, h), q| (l.min(q), h.max(q)))).collect()
        })
    }

    /// A box its part from `lo` to `hi` lies in: its spans' pieces there cut out by de Casteljau, their control
    /// points' box (None where it has no spans or a weight there isn't positive).
    pub(crate) fn part_box(&self, lo: f64, hi: f64) -> Option<(DVec3, DVec3)> {
        let (lo, hi) = (lo.min(hi), lo.max(hi));
        let mut out = (DVec3::INFINITY, DVec3::NEG_INFINITY);
        for (a, b, q) in self.spans() {
            if *b < lo || *a > hi {
                continue;
            }
            let h = b - a;
            let (u0, u1) = (((lo - a) / h).clamp(0.0, 1.0), ((hi - a) / h).clamp(0.0, 1.0));
            // The piece before u1, then its part after u0 (in its own parameter).
            let mut v = q.clone();
            let m = v.len();
            let mut left = Vec::with_capacity(m);
            for r in 0..m {
                left.push(v[0]);
                for i in 0..m - 1 - r {
                    v[i] = v[i] * (1.0 - u1) + v[i + 1] * u1;
                }
            }
            let s = if u1 > 0.0 { u0 / u1 } else { 0.0 };
            let mut right = vec![DVec4::ZERO; m];
            for r in 0..m {
                right[m - 1 - r] = left[m - 1 - r];
                for i in 0..m - 1 - r {
                    left[i] = left[i] * (1.0 - s) + left[i + 1] * s;
                }
            }
            for h in right {
                if h.w <= 0.0 {
                    return None;
                }
                let x = h.truncate() / h.w;
                out = (out.0.min(x), out.1.max(x));
            }
        }
        (out.0.x <= out.1.x).then_some(out)
    }

    /// A length its part from `lo` to `hi` is no longer than: its spans' pieces there cut out by de Casteljau, their
    /// control polygons' (None for a rational curve).
    pub(crate) fn part_polygon(&self, lo: f64, hi: f64) -> Option<f64> {
        if self.weights.iter().any(|&w| w != self.weights[0]) {
            return None;
        }
        let (lo, hi) = (lo.min(hi), lo.max(hi));
        let mut out = 0.0;
        for (a, b, q) in self.spans() {
            if *b < lo || *a > hi {
                continue;
            }
            let h = b - a;
            let (u0, u1) = (((lo - a) / h).clamp(0.0, 1.0), ((hi - a) / h).clamp(0.0, 1.0));
            let mut v = q.clone();
            let m = v.len();
            let mut left = Vec::with_capacity(m);
            for r in 0..m {
                left.push(v[0]);
                for i in 0..m - 1 - r {
                    v[i] = v[i] * (1.0 - u1) + v[i + 1] * u1;
                }
            }
            let s = if u1 > 0.0 { u0 / u1 } else { 0.0 };
            let mut right = vec![DVec4::ZERO; m];
            for r in 0..m {
                right[m - 1 - r] = left[m - 1 - r];
                for i in 0..m - 1 - r {
                    left[i] = left[i] * (1.0 - s) + left[i + 1] * s;
                }
            }
            out += right.windows(2).map(|w| (w[1].truncate() / w[1].w - w[0].truncate() / w[0].w).length()).sum::<f64>();
        }
        Some(out)
    }

    /// A copy with its poles moved by `f`, a rigid motion: its spans' lengths the same, kept (its pieces made anew).
    pub(crate) fn moved(&self, f: impl Fn(DVec3) -> DVec3) -> NurbsCurve {
        let mut c = self.clone();
        for p in &mut c.poles {
            *p = f(*p);
        }
        if let Some(t) = self.spans.3.get() {
            let _ = c.spans.3.set(t.clone());
        }
        c
    }

    /// Its length from `t0` to `t1` (Gauss–Legendre, 4 points on each of 4 pieces of a knot span; the whole spans
    /// between the ends' from a table made once). None: no spans, or past the knots.
    pub(crate) fn length(&self, t0: f64, t1: f64) -> Option<f64> {
        const G: [(f64, f64); 4] = [
            (0.069_431_844_202_973_71, 0.173_927_422_568_726_9),
            (0.330_009_478_207_571_9, 0.326_072_577_431_273_1),
            (0.669_990_521_792_428_1, 0.326_072_577_431_273_1),
            (0.930_568_155_797_026_3, 0.173_927_422_568_726_9),
        ];
        let gauss = |a: f64, b: f64| {
            let h = (b - a) / 4.0;
            (0..4).map(|k| G.iter().map(|&(x, w)| w * self.derivs(a + h * (k as f64 + x))[1].length()).sum::<f64>() * h.abs()).sum::<f64>()
        };
        let spans = self.spans();
        let (lo, hi) = (t0.min(t1), t0.max(t1));
        let (Some(first), Some(last)) = (spans.first(), spans.last()) else { return None };
        if lo < first.0 || hi > last.1 {
            return None;
        }
        let (i0, i1) = (self.span_of(lo), self.span_of(hi));
        if i0 == i1 {
            return Some(gauss(lo, hi));
        }
        let before = self.spans.3.get_or_init(|| {
            let mut acc = vec![0.0];
            for sp in spans {
                acc.push(acc[acc.len() - 1] + gauss(sp.0, sp.1));
            }
            acc
        });
        Some(gauss(lo, spans[i0].1) + (before[i1] - before[i0 + 1]) + gauss(spans[i1].0, hi))
    }

    /// The span (of `spans`) the point at `t` is found on.
    pub(crate) fn span_of(&self, t: f64) -> usize {
        let spans = self.spans();
        spans.partition_point(|x| x.0 <= t).saturating_sub(1).min(spans.len().max(1) - 1)
    }

    /// The homogeneous point at `t`: de Casteljau on its span's Bézier piece (None: no pieces).
    fn point_h(&self, t: f64) -> Option<DVec4> {
        let spans = self.spans();
        if spans.is_empty() {
            return None;
        }
        let (a, b, ref q) = spans[self.span_of(t)];
        let s = (t - a) / (b - a);
        // (Low degrees on a short array: less to clear.)
        Some(if q.len() <= 8 { casteljau::<8>(q, s) } else { casteljau::<M>(q, s) })
    }

    /// The homogeneous point at `t` and its first and second derivatives: de Casteljau on its span's Bézier
    /// piece (None: no pieces).
    fn homogeneous(&self, t: f64) -> Option<[DVec4; 3]> {
        let spans = self.spans();
        if spans.is_empty() {
            return None;
        }
        let (a, b, ref q) = spans[self.span_of(t)];
        let h = b - a;
        let s = (t - a) / h;
        Some(if q.len() <= 8 { casteljau_derivs::<8>(q, s, h) } else { casteljau_derivs::<M>(q, s, h) })
    }

    /// The point at `t` and its first and second derivatives.
    pub fn derivs(&self, t: f64) -> [DVec3; 3] {
        // Homogeneous derivatives (weighted points and weights), then the rational quotient rule (A4.2).
        let (aw, w) = match self.homogeneous(t) {
            Some(hd) => ([hd[0].truncate(), hd[1].truncate(), hd[2].truncate()], [hd[0].w, hd[1].w, hd[2].w]),
            None => {
                let (p, n) = (self.degree, self.poles.len());
                let s = span(&self.knots, p, n, t);
                let b = basis_derivs(&self.knots, s, t, p, 2);
                let mut aw = [DVec3::ZERO; 3];
                let mut w = [0.0; 3];
                for (k, row) in b.iter().enumerate() {
                    for (j, &nj) in row.iter().enumerate().take(p + 1) {
                        let i = s - p + j;
                        let wi = if self.weights.is_empty() { 1.0 } else { self.weights[i] };
                        aw[k] += self.poles[i] * (nj * wi);
                        w[k] += nj * wi;
                    }
                }
                (aw, w)
            }
        };
        let mut c = [DVec3::ZERO; 3];
        for k in 0..3 {
            let mut v = aw[k];
            for i in 1..=k {
                v -= c[k - i] * (binom(k, i) * w[i]);
            }
            c[k] = v / w[0];
        }
        c
    }

    pub fn at(&self, t: f64) -> DVec3 {
        if let Some(h) = self.point_h(t) {
            return h.truncate() / h.w;
        }
        let (p, n) = (self.degree, self.poles.len());
        let s = span(&self.knots, p, n, t);
        let b = basis(&self.knots, s, t, p);
        let (mut aw, mut w) = (DVec3::ZERO, 0.0);
        for (j, &nj) in b.iter().enumerate().take(p + 1) {
            let i = s - p + j;
            let wi = if self.weights.is_empty() { 1.0 } else { self.weights[i] };
            aw += self.poles[i] * (nj * wi);
            w += nj * wi;
        }
        aw / w
    }

    /// The parameter of the curve's point nearest `p` by Newton's steps from `seed` (a point found for a point near
    /// `p`), and its distance; [`Self::param_of`]'s search where they don't settle or end farther than `seed`'s point.
    pub fn param_from(&self, p: DVec3, seed: f64) -> (f64, f64) {
        let (t0, t1) = self.range();
        let (lo, hi) = (t0.min(t1), t0.max(t1));
        let mut t = seed.clamp(lo, hi);
        let start = (self.at(t) - p).length();
        for _ in 0..20 {
            let [c, d1, d2] = self.derivs(t);
            let q = c - p;
            let gp = d1.length_squared() + q.dot(d2);
            if gp <= 0.0 {
                return self.param_of(p);
            }
            let nt = (t - q.dot(d1) / gp).clamp(lo, hi);
            if (nt - t).abs() <= 1e-15 * (1.0 + t.abs()) {
                let d = (self.at(nt) - p).length();
                return if d <= start { (nt, d) } else { self.param_of(p) };
            }
            t = nt;
        }
        self.param_of(p)
    }

    /// The parameter of the point of it nearest `p` (from 16 samples a span, then Newton's method), and the
    /// distance.
    pub fn param_of(&self, p: DVec3) -> (f64, f64) {
        let (t0, t1) = self.range();
        let n = 16 * (self.poles.len() - self.degree).max(1);
        // The nearest sample, the first of equals: by the spans the samples are found on, the nearest span's box
        // first, none on a span whose box is farther than the nearest yet (rounding allowed for).
        let mut best = (0, f64::INFINITY);
        let look = |k: usize, best: &mut (usize, f64)| {
            let d = (self.at(t0 + (t1 - t0) * k as f64 / n as f64) - p).length_squared();
            if d < best.1 || (d == best.1 && k < best.0) {
                *best = (k, d);
            }
        };
        let boxes = self.span_boxes();
        if boxes.is_empty() {
            for k in 0..=n {
                look(k, &mut best);
            }
        } else {
            // (The samples' spans found once a curve: a section refitted through 129 points has 2049 samples.)
            let on_spans = self.spans.2.get_or_init(|| {
                let mut out = Vec::new();
                let (mut from, mut span) = (0, self.span_of(t0));
                for k in 1..=n + 1 {
                    let next = if k <= n { self.span_of(t0 + (t1 - t0) * k as f64 / n as f64) } else { usize::MAX };
                    if next != span {
                        out.push((span, from, k));
                        from = k;
                        span = next;
                    }
                }
                out
            });
            let mut runs: Vec<(f64, usize)> = on_spans
                .iter()
                .enumerate()
                .map(|(r, &(span, _, _))| {
                    let (lo, hi) = boxes[span];
                    let scale = lo.abs().max(hi.abs()).max(p.abs()).max_element();
                    let away = ((lo - p).max(p - hi).max(DVec3::ZERO).length() - 1e-12 * scale).max(0.0);
                    (away * away, r)
                })
                .collect();
            runs.sort_by(|a, b| a.0.total_cmp(&b.0));
            // (A run's points kept for the next call: a section's curve has hundreds of points found on it.)
            let points = self.spans.4.get_or_init(|| on_spans.iter().map(|_| OnceLock::new()).collect());
            for (away, r) in runs {
                if away > best.1 {
                    break;
                }
                let (_, k0, k1) = on_spans[r];
                let pts = points[r].get_or_init(|| (k0..k1).map(|k| self.at(t0 + (t1 - t0) * k as f64 / n as f64)).collect());
                for (k, q) in (k0..k1).zip(pts) {
                    let d = (*q - p).length_squared();
                    if d < best.1 || (d == best.1 && k < best.0) {
                        best = (k, d);
                    }
                }
            }
        }
        let mut t = t0 + (t1 - t0) * best.0 as f64 / n as f64;
        for _ in 0..50 {
            let [c, d1, d2] = self.derivs(t);
            let q = c - p;
            let g = q.dot(d1);
            let gp = d1.length_squared() + q.dot(d2);
            if gp.abs() < 1e-300 {
                break;
            }
            // (A piece may run either way: its range low to high.)
            let nt = (t - g / gp).clamp(t0.min(t1), t0.max(t1));
            if (nt - t).abs() <= 1e-15 * (1.0 + t.abs()) {
                t = nt;
                break;
            }
            t = nt;
        }
        let d = (self.at(t) - p).length();
        // (Newton's hardly nearer than the sample (a curve slowing towards its end: its step there out of the range):
        // the foot between the sample's neighbours, Newton's steps kept between them, else halving.)
        if d * d < 0.25 * best.1 || t0 >= t1 {
            return (t, d);
        }
        let g_at = |t: f64| {
            let [c, d1, _] = self.derivs(t);
            (c - p).dot(d1)
        };
        let at_k = |k: usize| t0 + (t1 - t0) * k as f64 / n as f64;
        let (mut lo, mut hi) = (at_k(best.0.saturating_sub(1)), at_k((best.0 + 1).min(n)));
        if g_at(lo) >= 0.0 || g_at(hi) <= 0.0 {
            return (t, d);
        }
        let mut u = at_k(best.0);
        for _ in 0..100 {
            let [c, d1, d2] = self.derivs(u);
            let q = c - p;
            let g = q.dot(d1);
            let gp = d1.length_squared() + q.dot(d2);
            if g < 0.0 {
                lo = u;
            } else {
                hi = u;
            }
            let nu = u - g / gp;
            let nu = if gp > 0.0 && nu > lo && nu < hi { nu } else { 0.5 * (lo + hi) };
            if (nu - u).abs() <= 1e-15 * (1.0 + u.abs()) {
                u = nu;
                break;
            }
            u = nu;
        }
        let du = (self.at(u) - p).length();
        if du < d { (u, du) } else { (t, d) }
    }
}

impl NurbsSurface {
    /// Its parameter ranges, u then v.
    pub fn range(&self) -> ((f64, f64), (f64, f64)) {
        ((self.uknots[self.udegree], self.uknots[self.nu]), (self.vknots[self.vdegree], self.vknots[self.nv]))
    }

    /// The point at (u, v) and its derivatives: [S, Su, Sv, Suu, Suv, Svv].
    /// The point at (u, v) and its first derivatives: [S, Su, Sv] (a mesh node's point and normal).
    pub fn d1(&self, u: f64, v: f64) -> [DVec3; 3] {
        let (p, q) = (self.udegree, self.vdegree);
        let (su, sv) = (span(&self.uknots, p, self.nu, u), span(&self.vknots, q, self.nv, v));
        let bu = basis_derivs(&self.uknots, su, u, p, 1);
        let bv = basis_derivs(&self.vknots, sv, v, q, 1);
        // Homogeneous point and derivatives, then the quotient rule.
        let (mut a, mut au, mut av) = (DVec3::ZERO, DVec3::ZERO, DVec3::ZERO);
        let (mut w, mut wu, mut wv) = (0.0, 0.0, 0.0);
        for (ia, (&n0, &n1)) in bu[0].iter().zip(&bu[1]).enumerate().take(p + 1) {
            let i = su - p + ia;
            for (jb, (&m0, &m1)) in bv[0].iter().zip(&bv[1]).enumerate().take(q + 1) {
                let idx = i * self.nv + sv - q + jb;
                let wi = if self.weights.is_empty() { 1.0 } else { self.weights[idx] };
                a += self.poles[idx] * (n0 * m0 * wi);
                au += self.poles[idx] * (n1 * m0 * wi);
                av += self.poles[idx] * (n0 * m1 * wi);
                w += wi * n0 * m0;
                wu += wi * n1 * m0;
                wv += wi * n0 * m1;
            }
        }
        let s = a / w;
        [s, (au - s * wu) / w, (av - s * wv) / w]
    }

    pub fn derivs(&self, u: f64, v: f64) -> [DVec3; 6] {
        let (p, q) = (self.udegree, self.vdegree);
        let (su, sv) = (span(&self.uknots, p, self.nu, u), span(&self.vknots, q, self.nv, v));
        self.derivs_from(su, &basis_derivs(&self.uknots, su, u, p, 2), sv, &basis_derivs(&self.vknots, sv, v, q, 2))
    }

    /// [`NurbsSurface::derivs`] at each (u, v) of a grid, row by row (`us` along each of `vs`): each column's and
    /// row's basis functions once, not at every point.
    pub fn derivs_grid(&self, us: &[f64], vs: &[f64]) -> Vec<[DVec3; 6]> {
        let (p, q) = (self.udegree, self.vdegree);
        let columns: Vec<(usize, [[f64; M]; 3])> = us
            .iter()
            .map(|&u| {
                let su = span(&self.uknots, p, self.nu, u);
                (su, basis_derivs(&self.uknots, su, u, p, 2))
            })
            .collect();
        let mut out = Vec::with_capacity(us.len() * vs.len());
        for &v in vs {
            let sv = span(&self.vknots, q, self.nv, v);
            let bv = basis_derivs(&self.vknots, sv, v, q, 2);
            out.extend(columns.iter().map(|(su, bu)| self.derivs_from(*su, bu, sv, &bv)));
        }
        out
    }

    /// [`NurbsSurface::derivs`] at each (u, v) of a grid, row by row (`us` along each of `vs`): each column's and
    /// row's basis functions once, not at every point, and each row's sums over its own poles once for all columns.
    pub fn derivs_rows(&self, us: &[f64], vs: &[f64]) -> Vec<[DVec3; 6]> {
        let (p, q) = (self.udegree, self.vdegree);
        let columns: Vec<(usize, [[f64; M]; 3])> = us
            .iter()
            .map(|&u| {
                let su = span(&self.uknots, p, self.nu, u);
                (su, basis_derivs(&self.uknots, su, u, p, 2))
            })
            .collect();
        let mut out = Vec::with_capacity(us.len() * vs.len());
        let used = columns.iter().fold((usize::MAX, 0), |(a, b), c| (a.min(c.0 - p), b.max(c.0)));
        if self.weights.is_empty() {
            let mut row = vec![[DVec3::ZERO; 3]; self.nu];
            for &v in vs {
                let sv = span(&self.vknots, q, self.nv, v);
                let bv = basis_derivs(&self.vknots, sv, v, q, 2);
                for (i, sums) in row.iter_mut().enumerate().take(used.1 + 1).skip(used.0) {
                    let poles = &self.poles[i * self.nv + sv - q..][..q + 1];
                    *sums = bv.map(|rv| poles.iter().zip(rv).fold(DVec3::ZERO, |p, (pole, nb)| p + *pole * nb));
                }
                out.extend(columns.iter().map(|(su, [b0, b1, b2])| {
                    let mut d = [DVec3::ZERO; 6];
                    for (a, [r0, r1, r2]) in row[su - p..=*su].iter().enumerate() {
                        for (d, (r, b)) in d.iter_mut().zip([(r0, b0), (r0, b1), (r1, b0), (r0, b2), (r1, b1), (r2, b0)]) {
                            *d += *r * b[a];
                        }
                    }
                    d
                }));
            }
            return out;
        }
        let mut row = vec![[(DVec3::ZERO, 0.0); 3]; self.nu];
        for &v in vs {
            let sv = span(&self.vknots, q, self.nv, v);
            let bv = basis_derivs(&self.vknots, sv, v, q, 2);
            for (i, sums) in row.iter_mut().enumerate().take(used.1 + 1).skip(used.0) {
                let first = i * self.nv + sv - q;
                *sums = bv.map(|rv| {
                    rv.iter().take(q + 1).enumerate().fold((DVec3::ZERO, 0.0), |(p, w), (b, &nb)| {
                        let f = nb * self.weights[first + b];
                        (p + self.poles[first + b] * f, w + f)
                    })
                });
            }
            out.extend(columns.iter().map(|(su, bu)| {
                let (mut aw, mut w) = ([[DVec3::ZERO; 3]; 3], [[0.0; 3]; 3]);
                for (k, ru) in bu.iter().enumerate() {
                    for (&na, sums) in ru.iter().take(p + 1).zip(&row[su - p..]) {
                        for (l, sum) in sums.iter().enumerate().take(3 - k) {
                            aw[k][l] += sum.0 * na;
                            w[k][l] += sum.1 * na;
                        }
                    }
                }
                quotient(aw, w)
            }));
        }
        out
    }

    /// The point and derivatives from the basis functions (and their derivatives) of its knot spans.
    fn derivs_from(&self, su: usize, bu: &[[f64; M]; 3], sv: usize, bv: &[[f64; M]; 3]) -> [DVec3; 6] {
        let (p, q) = (self.udegree, self.vdegree);
        // Homogeneous derivatives SKL (k along u, l along v, k + l <= 2).
        let mut aw = [[DVec3::ZERO; 3]; 3];
        let mut w = [[0.0; 3]; 3];
        for (k, ru) in bu.iter().enumerate() {
            for (l, rv) in bv.iter().enumerate() {
                if k + l > 2 {
                    continue;
                }
                for (a, &na) in ru.iter().enumerate().take(p + 1) {
                    let i = su - p + a;
                    for (b, &nb) in rv.iter().enumerate().take(q + 1) {
                        let j = sv - q + b;
                        let idx = i * self.nv + j;
                        let wi = if self.weights.is_empty() { 1.0 } else { self.weights[idx] };
                        let f = na * nb * wi;
                        aw[k][l] += self.poles[idx] * f;
                        w[k][l] += f;
                    }
                }
            }
        }
        quotient(aw, w)
    }

    /// A box holding it over [u.0, u.1] × [v.0, v.1]: the hull of the control points of the knot spans there (None
    /// where a weight isn't positive).
    pub fn hull_box(&self, u: (f64, f64), v: (f64, f64)) -> Option<(DVec3, DVec3)> {
        if self.weights.iter().any(|&w| w <= 0.0) {
            return None;
        }
        let (p, q) = (self.udegree, self.vdegree);
        let within = |t: (f64, f64), knots: &[f64], d: usize, n: usize| t.0 <= t.1 && t.0 >= knots[d] && t.1 <= knots[n];
        let (i0, i1) = if within(u, &self.uknots, p, self.nu) { (span(&self.uknots, p, self.nu, u.0) - p, span(&self.uknots, p, self.nu, u.1)) } else { (0, self.nu - 1) };
        let (j0, j1) = if within(v, &self.vknots, q, self.nv) { (span(&self.vknots, q, self.nv, v.0) - q, span(&self.vknots, q, self.nv, v.1)) } else { (0, self.nv - 1) };
        let (mut lo, mut hi) = (DVec3::INFINITY, DVec3::NEG_INFINITY);
        for i in i0..=i1 {
            for &x in &self.poles[i * self.nv + j0..=i * self.nv + j1] {
                lo = lo.min(x);
                hi = hi.max(x);
            }
        }
        Some((lo, hi))
    }

    pub fn at(&self, u: f64, v: f64) -> DVec3 {
        let (su, sv) = (span(&self.uknots, self.udegree, self.nu, u), span(&self.vknots, self.vdegree, self.nv, v));
        self.point_of(su, &basis(&self.uknots, su, u, self.udegree), sv, &basis(&self.vknots, sv, v, self.vdegree))
    }

    /// [`Self::at`] at each (u, v) of `us` × `vs`, row by row in u: each v's basis found once, each u's poles summed
    /// once along u (a degree 14 surface's patch boxes: its u basis and sums were most of each point).
    pub fn grid(&self, us: &[f64], vs: &[f64]) -> Vec<DVec3> {
        let (p, q) = (self.udegree, self.vdegree);
        let bvs: Vec<(usize, [f64; M])> = vs.iter().map(|&v| {
            let sv = span(&self.vknots, q, self.nv, v);
            (sv, basis(&self.vknots, sv, v, q))
        }).collect();
        let Some(j0) = bvs.iter().map(|x| x.0 - q).min() else { return Vec::new() };
        let j1 = bvs.iter().map(|x| x.0).max().unwrap_or(j0);
        let mut row = vec![DVec4::ZERO; j1 + 1 - j0];
        let mut out = Vec::with_capacity(us.len() * vs.len());
        for &u in us {
            let su = span(&self.uknots, p, self.nu, u);
            let bu = basis(&self.uknots, su, u, p);
            for (j, r) in row.iter_mut().enumerate() {
                *r = (0..=p).fold(DVec4::ZERO, |acc, a| {
                    let idx = (su - p + a) * self.nv + j0 + j;
                    let w = if self.weights.is_empty() { 1.0 } else { self.weights[idx] };
                    acc + (self.poles[idx] * w).extend(w) * bu[a]
                });
            }
            out.extend(bvs.iter().map(|(sv, bv)| {
                let h = (0..=q).fold(DVec4::ZERO, |acc, b| acc + row[sv - q + b - j0] * bv[b]);
                h.truncate() / h.w
            }));
        }
        out
    }

    /// Its point from the spans' basis functions.
    fn point_of(&self, su: usize, bu: &[f64; M], sv: usize, bv: &[f64; M]) -> DVec3 {
        let (p, q) = (self.udegree, self.vdegree);
        let (mut aw, mut w) = (DVec3::ZERO, 0.0);
        for (a, &na) in bu.iter().enumerate().take(p + 1) {
            let i = su - p + a;
            for (b, &nb) in bv.iter().enumerate().take(q + 1) {
                let idx = i * self.nv + sv - q + b;
                let wi = if self.weights.is_empty() { 1.0 } else { self.weights[idx] };
                aw += self.poles[idx] * (na * nb * wi);
                w += na * nb * wi;
            }
        }
        aw / w
    }

    /// The parameters of the point of it nearest `p` (from a grid of samples, 8 a span each way, or near
    /// `seed`; then Newton's method on the distance's gradient), and the distance.
    pub fn param_of(&self, p: DVec3, seed: Option<DVec2>) -> (DVec2, f64) {
        if let Some(s) = seed {
            return self.refine(p, s);
        }
        // The nearest of a grid of samples, refined: at most 64 a side first (a 512 × 512 pole surface had 16 M), then
        // 8 a span within two coarse cells of that sample when it lands off the surface (the whole grid took a second
        // a node on a displaced top's rim).
        let full = (8 * (self.nu - self.udegree).max(1), 8 * (self.nv - self.vdegree).max(1));
        let coarse = (full.0.min(64), full.1.min(64));
        let c = self.nearest_sample(p, coarse, None);
        let r = self.refine(p, c);
        if r.1 <= 1e-9 * (1.0 + p.abs().max_element()) || coarse == full {
            return r;
        }
        let ((u0, u1), (v0, v1)) = self.range();
        let (cu, cv) = (2.0 * (u1 - u0) / coarse.0 as f64, 2.0 * (v1 - v0) / coarse.1 as f64);
        let near = self.refine(p, self.nearest_sample(p, full, Some(((c.x - cu, c.x + cu), (c.y - cv, c.y + cv)))));
        if near.1 < r.1 { near } else { r }
    }

    /// [`Self::param_of`] without a seed, for many points: the surface's first grid of samples is made once.
    pub fn param_among(&self, p: DVec3, samples: &Samples) -> (DVec2, f64) {
        // The nearest of a grid of samples, refined: at most 64 a side first (a 512 × 512 pole surface had 16 M), then
        // 8 a span within two coarse cells of that sample when it lands off the surface (the whole grid took a second
        // a node on a displaced top's rim).
        let full = (8 * (self.nu - self.udegree).max(1), 8 * (self.nv - self.vdegree).max(1));
        let coarse = (full.0.min(64), full.1.min(64));
        let c = self.nearest_among(p, coarse, Err(samples));
        let r = self.refine(p, c);
        if r.1 <= 1e-9 * (1.0 + p.abs().max_element()) || coarse == full {
            return r;
        }
        let ((u0, u1), (v0, v1)) = self.range();
        let (cu, cv) = (2.0 * (u1 - u0) / coarse.0 as f64, 2.0 * (v1 - v0) / coarse.1 as f64);
        let near = self.refine(p, self.nearest_among(p, full, Ok(((c.x - cu, c.x + cu), (c.y - cv, c.y + cv)))));
        if near.1 < r.1 { near } else { r }
    }

    /// The surface point nearest `p` within `spans` knot spans of `seed` each way (8 samples a span, refined): a
    /// near point the iteration from `seed` missed for a dip beside it, without the whole surface's search.
    pub fn param_near(&self, p: DVec3, seed: DVec2, spans: f64) -> (DVec2, f64) {
        let ((u0, u1), (v0, v1)) = self.range();
        let (su, sv) = ((u1 - u0) / (self.nu - self.udegree).max(1) as f64, (v1 - v0) / (self.nv - self.vdegree).max(1) as f64);
        let full = (8 * (self.nu - self.udegree).max(1), 8 * (self.nv - self.vdegree).max(1));
        let window = ((seed.x - spans * su, seed.x + spans * su), (seed.y - spans * sv, seed.y + spans * sv));
        self.refine(p, self.nearest_sample(p, full, Some(window)))
    }

    /// The nearest of an `mu` × `mv` grid of samples over the surface (or only those within `window`).
    fn nearest_sample(&self, p: DVec3, (mu, mv): (usize, usize), window: Option<((f64, f64), (f64, f64))>) -> DVec2 {
        let ((u0, u1), (v0, v1)) = self.range();
        let mut best = (DVec2::new(u0, v0), f64::INFINITY);
        let index = |t: f64, a: f64, b: f64, m: usize| ((t - a) / (b - a) * m as f64).clamp(0.0, m as f64);
        let (ia, ib, ja, jb) = match window {
            Some(((ua, ub), (va, vb))) => (index(ua, u0, u1, mu).floor() as usize, index(ub, u0, u1, mu).ceil() as usize, index(va, v0, v1, mv).floor() as usize, index(vb, v0, v1, mv).ceil() as usize),
            None => (0, mu, 0, mv),
        };
        for i in ia..=ib {
            let u = u0 + (u1 - u0) * i as f64 / mu as f64;
            for j in ja..=jb {
                let v = v0 + (v1 - v0) * j as f64 / mv as f64;
                let d = (self.at(u, v) - p).length_squared();
                if d < best.1 {
                    best = (DVec2::new(u, v), d);
                }
            }
        }
        best.0
    }

    /// The nearest of an `mu` × `mv` grid of samples over the surface (kept in `samples`), or of those within a window.
    fn nearest_among(&self, p: DVec3, (mu, mv): (usize, usize), within: Result<Window, &Samples>) -> DVec2 {
        let ((u0, u1), (v0, v1)) = self.range();
        let index = |t: f64, a: f64, b: f64, m: usize| ((t - a) / (b - a) * m as f64).clamp(0.0, m as f64);
        let (ia, ib, ja, jb) = match within {
            Ok(((ua, ub), (va, vb))) => (index(ua, u0, u1, mu).floor() as usize, index(ub, u0, u1, mu).ceil() as usize, index(va, v0, v1, mv).floor() as usize, index(vb, v0, v1, mv).ceil() as usize),
            Err(_) => (0, mu, 0, mv),
        };
        let u = |i: usize| u0 + (u1 - u0) * i as f64 / mu as f64;
        let v = |j: usize| v0 + (v1 - v0) * j as f64 / mv as f64;
        let make = || self.grid(&(ia..=ib).map(u).collect::<Vec<_>>(), &(ja..=jb).map(v).collect::<Vec<_>>());
        let made;
        let points = match within {
            Ok(_) => {
                made = make();
                &made
            }
            Err(samples) => samples.0.get_or_init(make),
        };
        let mut best = (0, f64::INFINITY);
        for (k, q) in points.iter().enumerate() {
            let d = (*q - p).length_squared();
            if d < best.1 {
                best = (k, d);
            }
        }
        let across = jb + 1 - ja.min(jb);
        DVec2::new(u(ia + best.0 / across), v(ja + best.0 % across))
    }

    /// Newton's iteration from `uv` towards the surface point nearest `p`, kept in the parameter box.
    fn refine(&self, p: DVec3, mut uv: DVec2) -> (DVec2, f64) {
        let ((u0, u1), (v0, v1)) = self.range();
        for _ in 0..50 {
            let [s, su, sv, suu, suv, svv] = self.derivs(uv.x, uv.y);
            let r = s - p;
            let (f, g) = (r.dot(su), r.dot(sv));
            let (a, b, d) = (su.length_squared() + r.dot(suu), su.dot(sv) + r.dot(suv), sv.length_squared() + r.dot(svv));
            let det = a * d - b * b;
            if det.abs() < 1e-300 {
                break;
            }
            let step = DVec2::new((d * f - b * g) / det, (a * g - b * f) / det);
            // (Round a closed surface's period rather than stopping at its seam: a rim's nodes beside it.)
            let nu = uv.x - step.x;
            let nu = if (nu < u0.min(u1) || nu > u0.max(u1)) && self.closed_in_u() { u0.min(u1) + (nu - u0.min(u1)).rem_euclid((u1 - u0).abs()) } else { nu.clamp(u0.min(u1), u0.max(u1)) };
            let next = DVec2::new(nu, (uv.y - step.y).clamp(v0.min(v1), v0.max(v1)));
            let moved = (next - uv).abs();
            uv = next;
            if moved.x <= 1e-15 * (1.0 + uv.x.abs()) && moved.y <= 1e-15 * (1.0 + uv.y.abs()) {
                break;
            }
        }
        (uv, (self.at(uv.x, uv.y) - p).length())
    }

    /// Whether its u = u0 and u = u1 edges are the same curve (a periodic surface made non-periodic).
    pub fn closed_in_u(&self) -> bool {
        let ((u0, u1), (v0, v1)) = self.range();
        (0..=8).all(|j| {
            let v = v0 + (v1 - v0) * j as f64 / 8.0;
            let (a, b) = (self.at(u0, v), self.at(u1, v));
            (a - b).length() <= 1e-9 * (1.0 + a.abs().max_element())
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::FRAC_1_SQRT_2;

    /// A quarter circle of radius 2 as a rational quadratic.
    fn quarter() -> NurbsCurve {
        NurbsCurve {
            degree: 2,
            knots: vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
            poles: vec![DVec3::new(2.0, 0.0, 0.0), DVec3::new(2.0, 2.0, 0.0), DVec3::new(0.0, 2.0, 0.0)],
            weights: vec![1.0, FRAC_1_SQRT_2, 1.0],
            spans: Default::default(),
        }
    }

    #[test]
    fn spans_evaluate_as_the_basis_functions() {
        // A degree 10 curve of 60 poles, uneven knots, weights: its spans' polynomials against A2.2 / A2.3.
        let (p, n) = (10usize, 60usize);
        let mut knots = vec![0.0; p + 1];
        for k in 1..n - p {
            knots.push(k as f64 + 0.37 * ((k * 7) % 5) as f64);
        }
        let end = knots[knots.len() - 1] + 1.3;
        knots.extend(std::iter::repeat_n(end, p + 1));
        let poles: Vec<DVec3> = (0..n).map(|i| DVec3::new((i as f64 * 0.7).cos(), (i as f64 * 0.7).sin(), 0.05 * i as f64) * 0.01).collect();
        let weights: Vec<f64> = (0..n).map(|i| 1.0 + 0.3 * ((i * 3) % 4) as f64).collect();
        let c = NurbsCurve { degree: p, knots: knots.clone(), poles: poles.clone(), weights: weights.clone(), spans: Default::default() };
        let mut worst = [0.0_f64; 3];
        for k in 0..=2000 {
            let t = end * k as f64 / 2000.0;
            let s = span(&knots, p, n, t);
            let b = basis_derivs(&knots, s, t, p, 2);
            let (mut aw, mut w) = ([DVec3::ZERO; 3], [0.0; 3]);
            for (d, row) in b.iter().enumerate() {
                for (j, &nj) in row.iter().enumerate().take(p + 1) {
                    aw[d] += poles[s - p + j] * (nj * weights[s - p + j]);
                    w[d] += nj * weights[s - p + j];
                }
            }
            let c0 = aw[0] / w[0];
            let c1 = (aw[1] - c0 * w[1]) / w[0];
            let c2 = (aw[2] - c1 * (2.0 * w[1]) - c0 * w[2]) / w[0];
            let got = c.derivs(t);
            for (i, (g, want)) in got.iter().zip([c0, c1, c2]).enumerate() {
                worst[i] = worst[i].max((*g - want).length() / want.length().max(1e-3));
            }
            assert!((c.at(t) - c0).length() <= 1e-16 + 1e-13 * c0.length(), "{t}");
        }
        assert!(worst[0] < 1e-13 && worst[1] < 1e-11 && worst[2] < 1e-9, "{worst:?}");
    }

    #[test]
    fn a_copy_with_other_poles_evaluates_them() {
        let c = quarter();
        let _ = c.at(0.5);
        let mut d = c.clone();
        for p in &mut d.poles {
            *p *= 3.0;
        }
        assert!((d.at(0.5) - c.at(0.5) * 3.0).length() < 1e-12);
    }

    #[test]
    fn piece_boxes_hold_the_curve() {
        let c = quarter();
        let boxes = c.piece_boxes(8);
        assert_eq!(boxes.len(), 8);
        for k in 0..=400 {
            let t = k as f64 / 400.0;
            let p = c.at(t);
            let b = boxes.iter().find(|b| b.0 <= t && t <= b.1).expect("a piece");
            assert!((b.2 - p).max_element() <= 1e-12 && (p - b.3).max_element() <= 1e-12, "{t}: {p} outside {b:?}");
        }
        // (Tighter than the whole curve's poles.)
        assert!(boxes.iter().all(|b| (b.3 - b.2).length() < 1.0));
    }

    #[test]
    fn a_rational_quarter_circle() {
        let c = quarter();
        for k in 0..=10 {
            let t = k as f64 / 10.0;
            let [p, d1, d2] = c.derivs(t);
            assert!((p.length() - 2.0).abs() < 1e-14, "{t}: {p}");
            // Tangent along the circle, second derivative's normal part towards the centre.
            assert!(p.dot(d1).abs() < 1e-12, "{t}");
            let h = 1e-6;
            let fd = (c.at((t + h).min(1.0)) - c.at((t - h).max(0.0))) / ((t + h).min(1.0) - (t - h).max(0.0));
            assert!((fd - d1).length() < 1e-6 * d1.length(), "{t}: {fd} vs {d1}");
            let fd2 = (c.derivs((t + h).min(1.0))[1] - c.derivs((t - h).max(0.0))[1]) / ((t + h).min(1.0) - (t - h).max(0.0));
            assert!((fd2 - d2).length() < 1e-5 * d2.length().max(1.0), "{t}: {fd2} vs {d2}");
        }
        let (t, d) = c.param_of(DVec3::new(3.0, 3.0, 0.0));
        assert!(d - (18f64.sqrt() - 2.0) < 1e-12 && (t - 0.5).abs() < 1e-9, "{t} {d}");
    }

    #[test]
    fn a_rational_quarter_cylinder() {
        // u: the quarter circle of radius 2, v: height 0..3.
        let c = quarter();
        let mut poles = Vec::new();
        let mut weights = Vec::new();
        for i in 0..3 {
            for z in [0.0, 3.0] {
                poles.push(c.poles[i] + DVec3::Z * z);
                weights.push(c.weights[i]);
            }
        }
        let s = NurbsSurface { udegree: 2, vdegree: 1, uknots: c.knots.clone(), vknots: vec![0.0, 0.0, 1.0, 1.0], nu: 3, nv: 2, poles, weights };
        let h = 1e-5;
        for (u, v) in [(0.1, 0.2), (0.5, 0.5), (0.9, 0.95)] {
            let d = s.derivs(u, v);
            assert!((d[0].truncate().length() - 2.0).abs() < 1e-14 && (d[0].z - 3.0 * v).abs() < 1e-14);
            // The point and first derivatives alone, as the full evaluation's.
            for [p, su, sv] in [s.d1(u, v), FirstDerivs::new(&s).at(u, v)] {
                assert!((p - d[0]).length() < 1e-14 && (su - d[1]).length() < 1e-12 && (sv - d[2]).length() < 1e-12, "({u}, {v}): {p} {su} {sv}");
            }
            let fd = |f: &dyn Fn(f64, f64) -> DVec3, du: f64, dv: f64| (f(u + du, v + dv) - f(u - du, v - dv)) / (2.0 * h);
            let at = |a: f64, b: f64| s.at(a, b);
            let su = |a: f64, b: f64| s.derivs(a, b)[1];
            let sv = |a: f64, b: f64| s.derivs(a, b)[2];
            for (got, want) in [(d[1], fd(&at, h, 0.0)), (d[2], fd(&at, 0.0, h)), (d[3], fd(&su, h, 0.0)), (d[4], fd(&su, 0.0, h)), (d[5], fd(&sv, 0.0, h))] {
                assert!((got - want).length() < 1e-5 * want.length().max(1.0), "({u}, {v}): {got} vs {want}");
            }
        }
    }

    #[test]
    fn a_bicubic_patch_and_its_points() {
        // z = x y over [0, 3]², as a bicubic with two spans each way (exact: bilinear raised).
        let knots = vec![0.0, 0.0, 0.0, 0.0, 1.5, 3.0, 3.0, 3.0, 3.0];
        let greville = |i: usize| (knots[i + 1] + knots[i + 2] + knots[i + 3]) / 3.0;
        let n = 5;
        let mut poles = Vec::new();
        for i in 0..n {
            for j in 0..n {
                let (x, y) = (greville(i), greville(j));
                poles.push(DVec3::new(x, y, x * y));
            }
        }
        let s = NurbsSurface { udegree: 3, vdegree: 3, uknots: knots.clone(), vknots: knots, nu: n, nv: n, poles, weights: Vec::new() };
        for (u, v) in [(0.0, 0.0), (0.7, 2.2), (1.5, 1.5), (3.0, 0.4), (2.9, 3.0)] {
            let [p, su, sv, suu, suv, svv] = s.derivs(u, v);
            assert!((p - DVec3::new(u, v, u * v)).length() < 1e-13, "{u} {v}: {p}");
            assert!((su - DVec3::new(1.0, 0.0, v)).length() < 1e-12 && (sv - DVec3::new(0.0, 1.0, u)).length() < 1e-12);
            assert!(suu.length() < 1e-11 && (suv - DVec3::Z).length() < 1e-11 && svv.length() < 1e-11, "{suu} {suv} {svv}");
        }
        let q = DVec3::new(1.2, 0.8, 0.96 + 0.3);
        let (uv, d) = s.param_of(q, None);
        let foot = s.at(uv.x, uv.y);
        let [_, su, sv, ..] = s.derivs(uv.x, uv.y);
        assert!((q - foot).dot(su).abs() < 1e-12 && (q - foot).dot(sv).abs() < 1e-12 && (d - (q - foot).length()).abs() < 1e-15);
    }

    #[test]
    fn first_derivatives_alone_as_with_the_second() {
        let knots = [0.0, 0.0, 0.0, 0.0, 0.3, 1.1, 1.1, 1.9, 2.0, 2.0, 2.0, 2.0];
        for p in 1..=3 {
            let of = &knots[3 - p..knots.len() - (3 - p)];
            let n = of.len() - p - 1;
            for k in 0..=40 {
                let t = k as f64 * 0.05;
                let s = span(of, p, n, t);
                let [all, slopes, _] = basis_derivs_n::<8>(of, s, t, p, 1);
                let (first, got) = Along::new(of, p, n).at::<8>(t);
                let off = got.iter().zip(all.iter().zip(&slopes)).map(|(a, (n, d))| (a[0] - n).abs().max((a[1] - d).abs())).fold(0.0, f64::max);
                assert!(first == s - p && off < 1e-13, "degree {p} at {t}: {off:e}");
            }
        }
    }

    #[test]
    fn points_searched_with_one_grid_of_samples_as_each_alone() {
        // 12 × 10 cubic spans, more than the first grid's 64 samples each way hold at 8 a span; points beside it.
        let knots = |n: usize| (0..n + 4).map(|i| (i as f64 - 3.0).clamp(0.0, n as f64 - 3.0)).collect::<Vec<_>>();
        let poles = (0..15 * 13).map(|k| DVec3::new((k / 13) as f64, (k % 13) as f64, ((k * 7) % 5) as f64 * 0.3)).collect();
        let s = NurbsSurface { udegree: 3, vdegree: 3, uknots: knots(15), vknots: knots(13), nu: 15, nv: 13, poles, weights: Vec::new() };
        let samples = Samples::default();
        for k in 0..12 {
            let uv = DVec2::new(0.9 * k as f64 + 0.31, 0.7 * k as f64 + 0.27);
            let p = s.at(uv.x, uv.y) + DVec3::new(0.0, 0.0, 1e-5 * k as f64);
            let (one, far) = s.param_among(p, &samples);
            let (alone, off) = s.param_of(p, None);
            assert!((one - alone).length() < 1e-9 && (far - off).abs() < 1e-12, "{k}: {one} and {alone}");
            // The search starts at the sample beside the point, over the whole surface or within a window of it.
            let window = (uv - DVec2::splat(0.6), uv + DVec2::splat(0.6));
            for start in [s.nearest_among(p, (64, 64), Err(&samples)), s.nearest_among(p, (96, 80), Ok(((window.0.x, window.1.x), (window.0.y, window.1.y))))] {
                assert!((start - uv).abs().max_element() < 0.2, "{k}: from {start} for {uv}");
            }
            assert!(far <= 1e-5 * k as f64 + 1e-9 && (one - uv).length() < 1e-3, "{k}: {one} for {uv}, {far:e} off");
        }
    }

    #[test]
    fn a_grid_of_points_as_each_point_alone() {
        // A rational quarter cylinder and a bicubic of two spans each way, on grids crossing their knots.
        let c = quarter();
        let (mut poles, mut weights) = (Vec::new(), Vec::new());
        for i in 0..3 {
            for z in [0.0, 3.0] {
                poles.push(c.poles[i] + DVec3::Z * z);
                weights.push(c.weights[i]);
            }
        }
        let cyl = NurbsSurface { udegree: 2, vdegree: 1, uknots: c.knots.clone(), vknots: vec![0.0, 0.0, 1.0, 1.0], nu: 3, nv: 2, poles, weights };
        let knots = vec![0.0, 0.0, 0.0, 0.0, 1.5, 3.0, 3.0, 3.0, 3.0];
        let poles = (0..25).map(|k| DVec3::new((k / 5) as f64, (k % 5) as f64 * 0.7, ((k * 7) % 5) as f64 * 0.3)).collect();
        let bicubic = NurbsSurface { udegree: 3, vdegree: 3, uknots: knots.clone(), vknots: knots, nu: 5, nv: 5, poles, weights: Vec::new() };
        for (s, us, vs) in [(&cyl, vec![0.0, 0.3, 0.5, 1.0], vec![0.0, 0.25, 1.0]), (&bicubic, vec![0.0, 1.0, 1.5, 2.9], vec![0.2, 1.5, 1.6, 3.0]), (&bicubic, vec![0.5, 2.0], vec![1.6, 2.0, 3.0])] {
            let g = s.grid(&us, &vs);
            assert_eq!(g.len(), us.len() * vs.len());
            for (k, p) in g.iter().enumerate() {
                let q = s.at(us[k / vs.len()], vs[k % vs.len()]);
                assert!((*p - q).length() <= 1e-14 * (1.0 + q.length()), "{k}: {p} vs {q}");
            }
            let rows = s.derivs_rows(&us, &vs);
            assert_eq!(rows.len(), us.len() * vs.len());
            for (k, d) in rows.iter().enumerate() {
                let alone = s.derivs(us[k % us.len()], vs[k / us.len()]);
                assert!(d.iter().zip(alone).all(|(p, q)| (*p - q).length() <= 1e-13 * (1.0 + q.length())), "{k}: {d:?} vs {alone:?}");
            }
        }
        assert!(cyl.grid(&[0.5], &[]).is_empty());
    }

    #[test]
    fn a_point_near_the_end_of_a_curve_slowing_down_lies_on_it() {
        // A straight quadratic 99 times slower at its end than at its start (as a knurl's flank-to-flank section): the
        // end the nearest sample, Newton's step there out of the range.
        let c = NurbsCurve { degree: 2, knots: vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], poles: vec![DVec3::ZERO, DVec3::new(0.99, 0.0, 0.0), DVec3::X], weights: vec![1.0; 3], spans: Default::default() };
        let (t, d) = c.param_of(DVec3::new(0.999, 1e-6, 0.0));
        assert!(t < 1.0 && (d - 1e-6).abs() < 1e-12 && (c.at(t).x - 0.999).abs() < 1e-12, "{t} {d}");
    }
}
