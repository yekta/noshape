//! Degree-of-freedom analysis via rank-revealing (column pivoted) QR.
//!
//! For a component with Jacobian `J` (m equations x n unknowns) we factor
//! `J^T P = Q R`. The rank `r` is the number of significant diagonal entries
//! of `R`; the first `r` columns of `Q` span the row space of `J`, so an
//! unknown `i` has a component in the null space of `J` (i.e. it can still
//! move) iff `1 - sum_k<r Q[i,k]^2` is not negligible. Equations pivoted
//! after position `r` are linearly dependent on the others (redundant).

use nalgebra::DMatrix;
use smallvec::SmallVec;

pub(crate) struct ComponentAnalysis {
    pub rank: usize,
    /// Per unknown: can it move without violating constraints (to first order)?
    pub free: Vec<bool>,
    /// Indices of equations that are linearly dependent on the others.
    pub redundant_rows: Vec<usize>,
    /// Per query (a combination of unknowns, [`analyze_component_with`]): can it change?
    pub query_free: Vec<bool>,
}

pub(crate) type SparseRow = SmallVec<[(u32, f64); 8]>;

const RANK_TOL: f64 = 1e-8;
const FREE_TOL: f64 = 1e-6;
/// A row the sparse pass has reduced below this is dependent: without column pivoting its rotations leave ~1e-7 of
/// a dependent row (two 43-pole slot sides on a spline), while an independent row keeps a remainder near 1.
const SPARSE_RESIDUAL_TOL: f64 = 1e-6;

/// Components with more unknowns than this use the sparse analysis.
const DENSE_LIMIT: usize = 150;

pub(crate) fn analyze_component(rows: &[SparseRow], n: usize) -> ComponentAnalysis {
    analyze_component_with(rows, n, &[])
}

/// [`analyze_component`], also telling for each of `queries` (a combination of the unknowns, e.g. a line end's
/// motion across its line) whether it can change: whether it has a component in the null space of `J`.
pub(crate) fn analyze_component_with(rows: &[SparseRow], n: usize, queries: &[SparseRow]) -> ComponentAnalysis {
    if n > DENSE_LIMIT {
        return analyze_sparse(rows, n, queries);
    }
    analyze_dense(rows, n, queries)
}

/// A query scaled to unit length (None when it is zero).
fn unit(q: &SparseRow) -> Option<SparseRow> {
    let norm = q.iter().map(|(_, v)| v * v).sum::<f64>().sqrt();
    (norm > 1e-14).then(|| q.iter().map(|&(c, v)| (c, v / norm)).collect())
}

/// Sparse rank analysis: row-sequential Givens QR with threshold pivoting on
/// an RCM-ordered column set (R stays banded), then null-space vectors by
/// back substitution for every non-pivot column.
pub(crate) fn analyze_sparse(rows: &[SparseRow], n: usize, queries: &[SparseRow]) -> ComponentAnalysis {
    let m = rows.len();
    // column ordering (RCM over the variable adjacency graph)
    let mut edges = Vec::new();
    for row in rows {
        for a in 0..row.len() {
            for b in 0..a {
                edges.push((row[a].0 as usize, row[b].0 as usize));
            }
        }
    }
    let order = crate::linalg::rcm_order(n, &edges); // new -> old
    let mut newcol = vec![0usize; n];
    for (nw, &old) in order.iter().enumerate() {
        newcol[old] = nw;
    }
    // R rows indexed by pivot column: (start, values) dense segment
    let mut r: Vec<Option<(usize, Vec<f64>)>> = vec![None; n];
    let mut redundant_rows = Vec::new();
    let mut a: Vec<f64> = Vec::new();
    for (ri, row) in rows.iter().enumerate() {
        let norm: f64 = row.iter().map(|(_, v)| v * v).sum::<f64>().sqrt();
        if norm < 1e-14 || row.is_empty() {
            redundant_rows.push(ri);
            continue;
        }
        let lo = row.iter().map(|e| newcol[e.0 as usize]).min().unwrap();
        let hi = row.iter().map(|e| newcol[e.0 as usize]).max().unwrap();
        let mut a_start = lo;
        a.clear();
        a.resize(hi - lo + 1, 0.0);
        for &(c, v) in row {
            a[newcol[c as usize] - lo] += v / norm;
        }
        let mut j = a_start;
        let mut placed = false;
        while j < a_start + a.len() {
            let aj = a[j - a_start];
            if aj.abs() <= RANK_TOL {
                a[j - a_start] = 0.0;
                j += 1;
                continue;
            }
            match &mut r[j] {
                None => {
                    let off = j - a_start;
                    if a[off..].iter().map(|v| v * v).sum::<f64>() < SPARSE_RESIDUAL_TOL * SPARSE_RESIDUAL_TOL {
                        break;
                    }
                    // trim leading zeros and store
                    let seg: Vec<f64> = a[off..].to_vec();
                    r[j] = Some((j, seg));
                    placed = true;
                    break;
                }
                Some((rs, rv)) => {
                    debug_assert_eq!(*rs, j);
                    // bring both to the same range [j, end]
                    let end = (*rs + rv.len()).max(a_start + a.len());
                    rv.resize(end - *rs, 0.0);
                    if a_start + a.len() < end {
                        a.resize(end - a_start, 0.0);
                    }
                    let rjj = rv[0];
                    let rho = rjj.hypot(aj);
                    let (c, s) = (rjj / rho, aj / rho);
                    for k in j..end {
                        let x = rv[k - j];
                        let y = a[k - a_start];
                        rv[k - j] = c * x + s * y;
                        a[k - a_start] = -s * x + c * y;
                    }
                    a[j - a_start] = 0.0;
                    // drop the leading part of `a`
                    let off = j + 1 - a_start;
                    a.drain(..off);
                    a_start = j + 1;
                    j = a_start;
                }
            }
        }
        if !placed {
            redundant_rows.push(ri);
        }
    }
    let rank = r.iter().filter(|x| x.is_some()).count();
    let mut free_new = vec![false; n];
    let mut x = vec![0.0; n];
    let queries: Vec<Option<SparseRow>> = queries.iter().map(unit).collect();
    let mut query_free = vec![false; queries.len()];
    for f in 0..n {
        if r[f].is_some() {
            continue;
        }
        free_new[f] = true;
        x.iter_mut().for_each(|v| *v = 0.0);
        x[f] = 1.0;
        for j in (0..f).rev() {
            if let Some((_, rv)) = &r[j] {
                let mut s = 0.0;
                for (k, v) in rv.iter().enumerate().skip(1) {
                    s += v * x[j + k];
                }
                x[j] = -s / rv[0];
            }
        }
        let mx = x.iter().fold(0.0f64, |m, v| m.max(v.abs()));
        for (k, v) in x.iter().enumerate().take(f) {
            if v.abs() > 1e-8 * mx {
                free_new[k] = true;
            }
        }
        // (x is a null-space vector in the new column order: a query moves along it unless orthogonal to it.)
        let norm = x.iter().map(|v| v * v).sum::<f64>().sqrt();
        for (qf, q) in query_free.iter_mut().zip(&queries) {
            if let Some(q) = q
                && !*qf
            {
                let dot: f64 = q.iter().map(|&(c, v)| v * x[newcol[c as usize]]).sum();
                *qf = dot.abs() > 1e-8 * norm;
            }
        }
    }
    let free = (0..n).map(|old| free_new[newcol[old]]).collect();
    let _ = m;
    ComponentAnalysis { rank, free, redundant_rows, query_free }
}

pub(crate) fn analyze_dense(rows: &[SparseRow], n: usize, queries: &[SparseRow]) -> ComponentAnalysis {
    let m = rows.len();
    let queries: Vec<Option<SparseRow>> = queries.iter().map(unit).collect();
    if n == 0 {
        return ComponentAnalysis { rank: 0, free: Vec::new(), redundant_rows: (0..m).collect(), query_free: vec![false; queries.len()] };
    }
    if m == 0 {
        return ComponentAnalysis { rank: 0, free: vec![true; n], redundant_rows: Vec::new(), query_free: queries.iter().map(Option::is_some).collect() };
    }
    // J^T, rows normalized (row scaling preserves rank and null space).
    let mut jt = DMatrix::<f64>::zeros(n, m);
    let mut zero_rows = Vec::new();
    for (i, row) in rows.iter().enumerate() {
        let norm: f64 = row.iter().map(|(_, v)| v * v).sum::<f64>().sqrt();
        if norm < 1e-14 {
            zero_rows.push(i);
            continue;
        }
        for &(c, v) in row {
            jt[(c as usize, i)] += v / norm;
        }
    }
    let qr = jt.col_piv_qr();
    let r = qr.r();
    let q = qr.q();
    let k = n.min(m);
    let r00 = r[(0, 0)].abs().max(1e-300);
    let mut rank = 0;
    for d in 0..k {
        if r[(d, d)].abs() > RANK_TOL * r00.max(1.0) {
            rank += 1;
        } else {
            break;
        }
    }
    let mut free = vec![false; n];
    for (i, f) in free.iter_mut().enumerate() {
        let mut s = 0.0;
        for c in 0..rank {
            s += q[(i, c)] * q[(i, c)];
        }
        *f = 1.0 - s > FREE_TOL;
    }
    // A unit query lies in the row space (can't change) iff its projection onto it keeps its whole length.
    let query_free = queries
        .iter()
        .map(|u| {
            let Some(u) = u else { return false };
            let s: f64 = (0..rank).map(|c| u.iter().map(|&(i, v)| v * q[(i as usize, c)]).sum::<f64>().powi(2)).sum();
            1.0 - s > FREE_TOL
        })
        .collect();
    // pivot order of equations
    let mut idx = DMatrix::<f64>::from_fn(1, m, |_, j| j as f64);
    qr.p().permute_columns(&mut idx);
    let mut redundant_rows: Vec<usize> = (rank..m).map(|p| idx[(0, p)] as usize).collect();
    for z in zero_rows {
        if !redundant_rows.contains(&z) {
            redundant_rows.push(z);
        }
    }
    redundant_rows.sort_unstable();
    ComponentAnalysis { rank, free, redundant_rows, query_free }
}

#[cfg(test)]
mod tests {
    use super::*;
    use smallvec::smallvec;

    #[test]
    fn rank_and_null_space() {
        // x0 - x1 = 0, x1 - x2 = 0, x0 - x2 = 0 (redundant), unknowns x0..x3
        let rows: Vec<SparseRow> = vec![
            smallvec![(0, 1.0), (1, -1.0)],
            smallvec![(1, 1.0), (2, -1.0)],
            smallvec![(0, 1.0), (2, -1.0)],
        ];
        let a = analyze_component(&rows, 4);
        assert_eq!(a.rank, 2);
        assert!(a.free.iter().all(|f| *f));
        assert_eq!(a.redundant_rows.len(), 1);
        // fix x0 and x3: everything determined
        let mut rows2 = rows.clone();
        rows2.push(smallvec![(0, 1.0)]);
        rows2.push(smallvec![(3, 2.0)]);
        let b = analyze_component(&rows2, 4);
        assert_eq!(b.rank, 4);
        assert!(b.free.iter().all(|f| !*f));
        assert_eq!(b.redundant_rows.len(), 1);
    }

    #[test]
    fn permutation_semantics() {
        // A permuted QR must reproduce J^T P. Verify the pivot index mapping by
        // checking that the redundant row is the dependent duplicate.
        let rows: Vec<SparseRow> = vec![smallvec![(0, 1.0)], smallvec![(1, 5.0)], smallvec![(0, 3.0)]];
        let a = analyze_component(&rows, 2);
        assert_eq!(a.rank, 2);
        assert_eq!(a.redundant_rows.len(), 1);
        assert!(a.redundant_rows[0] == 0 || a.redundant_rows[0] == 2);
    }

    #[test]
    fn sparse_matches_dense() {
        let rows: Vec<SparseRow> = vec![
            smallvec![(0, 1.0), (1, -1.0)],
            smallvec![(1, 1.0), (2, -1.0)],
            smallvec![(0, 1.0), (2, -1.0)],
            smallvec![(3, 1.0), (4, 2.0)],
            smallvec![(0, 1.0)],
        ];
        for n in [5, 6] {
            let d = analyze_dense(&rows, n, &[]);
            let s = analyze_sparse(&rows, n, &[]);
            assert_eq!(d.rank, s.rank);
            assert_eq!(d.free, s.free);
            assert_eq!(d.redundant_rows.len(), s.redundant_rows.len());
        }
    }
}
