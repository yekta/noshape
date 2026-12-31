//! Tessellation into flat GPU-friendly buffers.

use glam::DVec3;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};

use crate::error::{KernelError, Result};
use crate::ffi::ffi;
use crate::shape::{Shape, ck};

/// Index range of one face in a [`Tessellation`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct FaceRange {
    /// First index into [`Tessellation::indices`].
    pub first_index: u32,
    /// Number of indices (3 per triangle).
    pub index_count: u32,
    /// First vertex in `positions` / `normals`.
    pub first_vertex: u32,
    /// Number of vertices of this face.
    pub vertex_count: u32,
}

impl FaceRange {
    /// Number of triangles of the face.
    pub fn triangle_count(&self) -> u32 {
        self.index_count / 3
    }
}

/// Range of one edge polyline in [`Tessellation::edge_points`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct EdgeRange {
    pub first_point: u32,
    pub point_count: u32,
}

/// A triangulated shape as flat buffers.
///
/// Faces, edges and vertices are indexed in `TopExp::MapShapes` order of the
/// tessellated shape (same as [`Shape::faces`] etc.), so `faces[i]` is face
/// `i` and `edges[j]` is edge `j`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Tessellation {
    pub positions: Vec<[f32; 3]>,
    /// Unit normals per vertex, pointing out of the material (face orientation
    /// applied).
    pub normals: Vec<[f32; 3]>,
    /// Triangle indices (counter-clockwise seen from outside).
    pub indices: Vec<u32>,
    pub faces: Vec<FaceRange>,
    /// Polyline points of all edges; edge polylines coincide with the mesh
    /// (Poly_PolygonOnTriangulation) when the edge borders a meshed face.
    pub edge_points: Vec<[f32; 3]>,
    pub edges: Vec<EdgeRange>,
    /// Vertex positions (one per topological vertex).
    pub vertices: Vec<[f32; 3]>,
    /// Planar faces the kernel's triangulation couldn't take (meshed by
    /// BRepMesh's algorithm instead, much slower on big faces).
    #[serde(default)]
    pub planar_fallbacks: usize,
    /// Faces noshape's own mesher meshed (crates/brep `mesh`), not BRepMesh.
    #[serde(default)]
    pub rust_faces: usize,
}

impl Tessellation {
    /// The volume its triangles enclose, about their middle.
    pub fn volume(&self) -> f64 {
        let at = |i: u32| DVec3::from(self.positions[i as usize].map(f64::from));
        self.volume_about(self.indices.iter().map(|&i| at(i)).sum::<DVec3>() / self.indices.len().max(1) as f64)
    }

    /// The volume between its triangles and point `o`: of faces that don't close, only to set against others' about the
    /// same point.
    pub fn volume_about(&self, o: DVec3) -> f64 {
        let at = |i: u32| DVec3::from(self.positions[i as usize].map(f64::from));
        self.indices.as_chunks::<3>().0.iter().map(|t| { let [a, b, c] = t.map(|i| at(i) - o); a.dot(b.cross(c)) }).sum::<f64>() / 6.0
    }

    /// Total number of triangles.
    pub fn triangle_count(&self) -> usize {
        self.indices.len() / 3
    }
    /// Indices of face `i`'s triangles.
    pub fn face_indices(&self, i: usize) -> &[u32] {
        let r = self.faces[i];
        &self.indices[r.first_index as usize..(r.first_index + r.index_count) as usize]
    }
    /// One vertex per distinct position: `(positions, remap)`, `remap[i]`
    /// being vertex `i`'s index in `positions`. Faces carry their own
    /// vertices; welded, a solid's faces join on their edges' shared points
    /// into the closed mesh 3MF needs (qa EXPORT-MESH-SHARED).
    pub fn welded_positions(&self) -> (Vec<[f32; 3]>, Vec<u32>) {
        let mut at: std::collections::HashMap<[u32; 3], u32> = std::collections::HashMap::new();
        let mut positions = Vec::new();
        let noise = self.noise();
        let remap = self
            .positions
            .iter()
            .map(|p| {
                let key = p.map(|c| if c.abs() <= noise { 0 } else { c.to_bits() });
                *at.entry(key).or_insert_with(|| {
                    positions.push(*p);
                    positions.len() as u32 - 1
                })
            })
            .collect();
        (positions, remap)
    }

    /// A coordinate up to this is 0: a round's end comes back at radius * sin(2 pi), beside its start at 0.
    pub(crate) fn noise(&self) -> f32 {
        self.positions.iter().flatten().fold(0f32, |m, c| m.max(c.abs())) * f32::EPSILON
    }

    /// Such a coordinate written as 0: what counts as one point is one in a file too.
    fn settle(&mut self) {
        let noise = self.noise();
        self.positions.iter_mut().chain(&mut self.edge_points).chain(&mut self.vertices).flatten().filter(|c| c.abs() <= noise).for_each(|c| *c = 0.0);
    }

    /// The triangles over [`Self::welded_positions`]'s vertices, those that
    /// welding collapses (two corners at one point) left out.
    pub fn welded_triangles(&self, remap: &[u32]) -> Vec<[u32; 3]> {
        self.indices.as_chunks::<3>().0.iter().map(|t| t.map(|i| remap[i as usize])).filter(|t| t[0] != t[1] && t[1] != t[2] && t[0] != t[2]).collect()
    }

    /// Polyline of edge `i` (empty for degenerated edges and seams, which
    /// Onshape has not: see [`Shape::shown_topology`]).
    pub fn edge_polyline(&self, i: usize) -> &[[f32; 3]] {
        let r = self.edges[i];
        &self.edge_points[r.first_point as usize..(r.first_point + r.point_count) as usize]
    }
}

/// Meshing parameters.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct MeshOptions {
    /// Maximum chordal deviation (model units, or relative to edge size if
    /// `relative`).
    pub linear_deflection: f64,
    /// Maximum angle between adjacent segments/normals (radians).
    pub angular_deflection: f64,
    pub relative: bool,
    /// Mesh faces in parallel inside OCCT.
    pub parallel: bool,
    /// BRepMesh alone (exports: [`tessellate_export`]); else noshape's display mesher takes the faces it can.
    #[serde(default)]
    pub exact: bool,
    /// The shortest edge segment (model units; 0: none): an STL's Minimum facet width.
    #[serde(default)]
    pub min_size: f64,
}

impl Default for MeshOptions {
    fn default() -> Self {
        MeshOptions { linear_deflection: 0.1, angular_deflection: 0.5, relative: false, parallel: true, exact: false, min_size: 0.0 }
    }
}

fn as_flat_mut(v: &mut [[f32; 3]]) -> &mut [f32] {
    // SAFETY: [f32; 3] has the layout of three consecutive f32 values.
    unsafe { std::slice::from_raw_parts_mut(v.as_mut_ptr() as *mut f32, v.len() * 3) }
}


/// How many faces' display meshes the mesh cache keeps for [`tessellate`]'s deflections (tests).
pub fn mesh_cache_faces(linear_deflection: f64, angular_deflection: f64) -> usize {
    ffi::mesh_cache_faces(linear_deflection, angular_deflection)
}

/// Tessellate a shape with BRepMesh_IncrementalMesh (existing triangulations
/// that are already fine enough are reused) and copy everything into flat
/// buffers in a single bridge call.
pub fn tessellate(shape: &Shape, linear_deflection: f64, angular_deflection: f64, parallel: bool) -> Result<Tessellation> {
    tessellate_with(
        shape,
        &MeshOptions { linear_deflection, angular_deflection, relative: false, parallel, exact: false, min_size: 0.0 },
    )
}

/// [`tessellate`] with full options.
pub fn tessellate_with(shape: &Shape, o: &MeshOptions) -> Result<Tessellation> {
    let (mut t, _) = mesh_raw(shape, o, false, &[])?;
    tidy_triangles(&mut t);
    Ok(t)
}

/// An export mesh (STL, OBJ, 3MF…): a closed surface, each edge used once in each direction. Not the display's
/// [`tidy_triangles`] (it turns a sliver by its corners' normals, against its neighbours at a crease:
/// lead 11-08 P1, c2-hunting-knife, learning-center-michael); the faces a mesher
/// folded re-triangulated (a pole's pinched triangles dropped first), then a triangle wound against its neighbours turned.
pub fn tessellate_closed(shape: &Shape, linear_deflection: f64, angular_deflection: f64) -> Result<Tessellation> {
    tessellate_closed_by(shape, linear_deflection, angular_deflection, &[]).map(|(t, _)| t)
}

/// [`tessellate_closed`] with how many of its sides are open, or an error at once where noshape's mesher declines one of the
/// faces `ours`.
pub fn tessellate_closed_by(shape: &Shape, linear_deflection: f64, angular_deflection: f64, ours: &[u32]) -> Result<(Tessellation, usize)> {
    let o = MeshOptions { linear_deflection, angular_deflection, relative: false, parallel: true, exact: false, min_size: 0.0 };
    let (mut t, _) = mesh_raw(shape, &o, true, ours)?;
    t.settle();
    let weld = crate::mesh_repair::weld(&t);
    crate::mesh_repair::drop_pinched_triangles(&mut t, &weld);
    crate::mesh_repair::drop_pairs_by(&mut t, &weld);
    let mut sides = crate::mesh_repair::sides_met(&t.indices, &weld);
    // (Without one twice the same way no face is folded, none turned.)
    if sides.twice {
        crate::mesh_repair::repair_folded_by(shape, &mut t, &weld);
        crate::mesh_repair::orient_by(&mut t, &weld);
        sides = crate::mesh_repair::sides_met(&t.indices, &weld);
    }
    Ok((t, sides.open))
}

/// A part with no more faces than this is meshed whole to see whether one of them is wrong.
const FEW_FACES: usize = 100;

/// An export mesh at Onshape's facet tolerances (the STL presets, live 2319: deflections under a micrometre in a file
/// in metres): as [`tessellate_closed`], by BRepMesh on a copy 1000× up (OCCT's precision and the shape's own
/// tolerances sit at 1e-7 m), then back to size. `min_size`: the shortest edge segment (an STL's Minimum facet width).
pub fn tessellate_export(shape: &Shape, linear_deflection: f64, angular_deflection: f64, min_size: f64) -> Result<Tessellation> {
    const UP: f64 = 1000.0;
    let big = shape.transformed(&crate::Transform::Scale { center: glam::DVec3::ZERO, factor: UP })?;
    let (mut t, mesh) = mesh_raw(&big, &MeshOptions { linear_deflection: linear_deflection * UP, angular_deflection, relative: false, parallel: true, exact: true, min_size: min_size * UP }, true, &[])?;
    // (`linear_deflection` is twice the chord tolerance asked for.)
    // (Whether any was cut: the nodes are others then.)
    let within = |shape: &Shape, t: &mut Tessellation, up: f64, these: Option<&[usize]>| crate::mesh_repair::cut_strays(shape, t, linear_deflection / 2.0 * up, these) > 0;
    t.settle();
    let mut weld = crate::mesh_repair::weld(&t);
    crate::mesh_repair::drop_pinched_triangles(&mut t, &weld);
    // (Before the pairs: over a thin round's end a triangle lies on the next face's, and without both the end is flat.)
    if within(&big, &mut t, UP, None) {
        weld = crate::mesh_repair::weld(&t);
    }
    // (Where two faces touch, both lose what they share: as they should be if their areas were right.)
    let mut touching = Vec::new();
    let (mut touched, mut folded) = (Vec::new(), Vec::new());
    if let Some((indices, ranges)) = crate::mesh_repair::drop_pairs_by(&mut t, &weld) {
        touching = (0..ranges.len()).filter(|&fi| ranges[fi].index_count != t.faces[fi].index_count).collect();
        touched.clone_from(&touching);
        let after = (std::mem::replace(&mut t.indices, indices), std::mem::replace(&mut t.faces, ranges));
        let off = crate::mesh_repair::areas_off(shape, &t, UP, linear_deflection / 2.0, &touching, |_| false);
        (t.indices, t.faces) = after;
        touching.retain(|fi| !off.contains(fi));
    }
    let mut sides = crate::mesh_repair::sides_met(&t.indices, &weld);
    if sides.twice {
        folded = crate::mesh_repair::repair_folded_by(&big, &mut t, &weld);
        if within(&big, &mut t, UP, Some(&folded)) {
            weld = crate::mesh_repair::weld(&t);
        }
        crate::mesh_repair::orient_by(&mut t, &weld);
        sides = crate::mesh_repair::sides_met(&t.indices, &weld);
    }
    // BRepMesh leaves a face it can't triangulate out, or part of it (a closed B-spline wall, a slit narrower than its
    // steps), or cuts a narrow one short (a fillet's end, a seventh of it): by the display's mesher then.
    let open = sides.open;
    let (mut wrong, mut all) = (Vec::new(), None);
    let by_ours = |gaps: &[u32]| second(tessellate_closed_by(shape, linear_deflection, angular_deflection, gaps));
    if open == 0 {
        // (Its own area may be what is off, trims that leave the surface: so the face meshed alone tells.)
        let faces = shape.faces();
        let others: Vec<usize> = (0..faces.len()).filter(|fi| !touching.contains(fi)).collect();
        // (As BRepMesh left it, every part of its outline covered.)
        let whole = |fi: usize| !touched.contains(&fi) && !folded.contains(&fi) && covers(&mesh, fi).is_some_and(|share| (share - 1.0).abs() < crate::mesh_repair::MISSED);
        let off = crate::mesh_repair::areas_off(shape, &t, UP, linear_deflection / 2.0, &others, whole);
        // (All of a small part is soon meshed, and is what comes of it if one is wrong.)
        if !off.is_empty() && faces.len() <= FEW_FACES {
            all = by_ours(&[])?.filter(|(ours, _)| ours.rust_faces == faces.len());
        }
        let alone = |&fi: &usize| Ok(second(tessellate_closed(&faces[fi], linear_deflection, angular_deflection))?.map(|alone| (fi, alone)));
        let alone = if all.is_none() { off.par_iter().map(alone).collect::<Result<Vec<_>>>()? } else { Vec::new() };
        let own = |fi: usize| match &all {
            Some((ours, _)) => Some((ours, fi)),
            None => alone.iter().flatten().find(|(of, alone)| *of == fi && alone.rust_faces == 1).map(|(_, alone)| (alone, 0)),
        };
        let differs = |t: &Tessellation, fi: usize| own(fi).is_some_and(|own| crate::mesh_repair::area_differs((t, fi), UP * UP, own));
        wrong = off.iter().copied().filter(|fi| differs(&t, *fi)).collect();
        // (A sliver's triangles folded over: again from its own nodes, the rest of the part as it is.)
        let redone = crate::mesh_repair::redo_faces(&big, &mut t, &wrong, &weld);
        if !redone.is_empty() {
            if within(&big, &mut t, UP, Some(&redone)) {
                weld = crate::mesh_repair::weld(&t);
            }
            crate::mesh_repair::orient_by(&mut t, &weld);
            wrong.retain(|fi| differs(&t, *fi));
        }
    }
    let again = if open > 0 || !wrong.is_empty() {
        // (An open face BRepMesh would mesh again is open again.)
        let gaps = if open > 0 { crate::mesh_repair::open_faces(&t, &weld) } else { Vec::new() };
        if all.is_some() { all } else { by_ours(&gaps)? }
    } else {
        None
    };
    if let Some((mut ours, ours_open)) = again {
        let short = || ours.rust_faces == ours.faces.len() && crate::mesh_repair::areas_differ(&t, UP * UP, &ours);
        if ours_open < open || (ours_open == open && short()) {
            within(shape, &mut ours, 1.0, None);
            return Ok(ours);
        }
    }
    // (Divided in f64: the f32 a mesh at size would have, 20.0 → 0.02 exactly as written.)
    for p in t.positions.iter_mut().chain(t.edge_points.iter_mut()).chain(t.vertices.iter_mut()) {
        for c in p.iter_mut() {
            *c = (*c as f64 / UP) as f32;
        }
    }
    Ok(t)
}

/// How much of a face's outline BRepMesh's triangles cover, where they are its.
fn covers(mesh: &cxx::UniquePtr<ffi::OcMesh>, face: usize) -> Option<f64> {
    ck(ffi::mesh_covers(mesh.as_ref()?, face as u32)).ok().filter(|share| *share >= 0.0)
}

/// `closed`: an export's, by its own mesher; `ours`: the faces that one has to take.
fn mesh_raw(shape: &Shape, o: &MeshOptions, closed: bool, ours: &[u32]) -> Result<(Tessellation, cxx::UniquePtr<ffi::OcMesh>)> {
    if shape.is_null() {
        return Err(KernelError::invalid("cannot tessellate a null shape"));
    }
    let m = ck(ffi::mesh_prepare(shape.raw(), o.linear_deflection, o.angular_deflection, o.relative, o.parallel, o.exact, o.min_size, closed, ours))?;
    let mr = m.as_ref().ok_or_else(|| KernelError::Occt("mesh_prepare returned null".into()))?;
    let c = ck(ffi::mesh_counts(mr))?;
    let mut t = Tessellation {
        positions: vec![[0.0; 3]; c.nodes],
        normals: vec![[0.0; 3]; c.nodes],
        indices: vec![0; c.indices],
        faces: Vec::new(),
        edge_points: vec![[0.0; 3]; c.edge_points],
        edges: Vec::new(),
        vertices: vec![[0.0; 3]; c.vertices],
        planar_fallbacks: c.planar_fallbacks,
        rust_faces: c.rust_faces,
    };
    let mut face_ranges = vec![0u32; c.faces * 4];
    let mut edge_ranges = vec![0u32; c.edges * 2];
    ck(ffi::mesh_fill(
        mr,
        as_flat_mut(&mut t.positions),
        as_flat_mut(&mut t.normals),
        &mut t.indices,
        &mut face_ranges,
        as_flat_mut(&mut t.edge_points),
        &mut edge_ranges,
        as_flat_mut(&mut t.vertices),
    ))?;
    t.faces = face_ranges
        .as_chunks::<4>()
        .0
        .iter()
        .map(|r| FaceRange { first_index: r[0], index_count: r[1], first_vertex: r[2], vertex_count: r[3] })
        .collect();
    t.edges = edge_ranges
        .as_chunks::<2>()
        .0
        .iter()
        .map(|r| EdgeRange { first_point: r[0], point_count: r[1] })
        .collect();
    Ok((t, m))
}

/// Each triangle wound counter-clockwise about its corners' normals (the outward side), and none without area. The
/// viewport culls a closed solid's back faces, as live does, so a triangle a mesher wound the other way (BRepMesh's,
/// or a sliver of ours turned over on its grid) left a hole there showing the solid's inside, dark (P0 11-07: dark
/// wedges on a flat face). Returns how many were turned and how many dropped.
pub fn tidy_triangles(t: &mut Tessellation) -> (usize, usize) {
    let v = |a: &[[f32; 3]], i: u32| a.get(i as usize).map_or(glam::DVec3::ZERO, |p| glam::DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64));
    // The faces' ranges in order, covering the indices: kept triangles packed and the ranges moved with them.
    let mut at = 0;
    let packed = t.faces.iter().all(|f| {
        let ok = f.first_index == at && f.index_count % 3 == 0;
        at += f.index_count;
        ok
    }) && at as usize == t.indices.len();
    let (mut turned, mut dropped) = (0, 0);
    let mut keep = |tri: &mut [u32; 3]| {
        let (a, b, c) = (v(&t.positions, tri[0]), v(&t.positions, tri[1]), v(&t.positions, tri[2]));
        let cross = (b - a).cross(c - a);
        let longest = (b - a).length_squared().max((c - b).length_squared()).max((a - c).length_squared());
        if !(cross.length() > 1e-9 * longest) {
            dropped += 1;
            return false;
        }
        if cross.dot(v(&t.normals, tri[0]) + v(&t.normals, tri[1]) + v(&t.normals, tri[2])) < 0.0 {
            tri.swap(1, 2);
            turned += 1;
        }
        true
    };
    if !packed {
        for tri in t.indices.as_chunks_mut::<3>().0 {
            keep(tri);
        }
        return (turned, 0);
    }
    let mut out: Vec<u32> = Vec::with_capacity(t.indices.len());
    for f in &mut t.faces {
        let start = out.len();
        for tri in t.indices[f.first_index as usize..(f.first_index + f.index_count) as usize].as_chunks::<3>().0 {
            let mut tri = *tri;
            if keep(&mut tri) {
                out.extend(tri);
            }
        }
        (f.first_index, f.index_count) = (start as u32, (out.len() - start) as u32);
    }
    t.indices = out;
    (turned, dropped)
}

/// A second mesh, made to do better than one there is: none when it failed or took too long, unless it was cancelled.
fn second<T>(mesh: Result<T>) -> Result<Option<T>> {
    match mesh {
        Err(KernelError::OperationFailed(why)) if why.contains("cancelled") => Err(KernelError::OperationFailed(why)),
        mesh => Ok(mesh.ok()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_edges_points_settle_with_the_surfaces() {
        let points = vec![[1.0, 0.0, 0.0], [1.0, 1e-8, -1e-8]];
        let mut t = Tessellation { positions: points.clone(), edge_points: points.clone(), vertices: points, ..Default::default() };
        t.settle();
        assert_eq!(t.positions, [[1.0, 0.0, 0.0]; 2]);
        assert!(t.edge_points == t.positions && t.vertices == t.positions, "a rim's points are its face's");
    }

    #[test]
    fn a_second_mesh_that_fails_leaves_the_first() {
        let failed = |why: &str| second::<Tessellation>(Err(KernelError::OperationFailed(why.into())));
        assert!(matches!(failed("the display mesh took too long"), Ok(None)));
        assert!(matches!(second(Ok(Tessellation::default())), Ok(Some(_))));
        assert!(failed("cancelled").is_err(), "a cancelled export stops");
    }
}
