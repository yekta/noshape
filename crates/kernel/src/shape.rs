//! [`Shape`]: the B-rep shape handle, and topology exploration.

use std::fmt;
use std::hash::{Hash, Hasher};
use std::sync::Arc;

use cxx::UniquePtr;
use serde::{Deserialize, Serialize};

use crate::error::{KernelError, Result};
use crate::ffi::ffi;

/// Topological shape type (values match OCCT `TopAbs_ShapeEnum`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[repr(u8)]
pub enum ShapeType {
    /// A group of arbitrary shapes.
    Compound = 0,
    /// A set of solids connected by their faces.
    CompSolid = 1,
    /// A closed volume bounded by shells.
    Solid = 2,
    /// A set of faces connected by their edges.
    Shell = 3,
    /// A bounded piece of a surface.
    Face = 4,
    /// A sequence of connected edges.
    Wire = 5,
    /// A bounded piece of a curve.
    Edge = 6,
    /// A point.
    Vertex = 7,
    /// Null shape / unknown (used for "no output" in history records).
    Unknown = 8,
}

impl ShapeType {
    pub(crate) fn from_u8(v: u8) -> ShapeType {
        match v {
            0 => ShapeType::Compound,
            1 => ShapeType::CompSolid,
            2 => ShapeType::Solid,
            3 => ShapeType::Shell,
            4 => ShapeType::Face,
            5 => ShapeType::Wire,
            6 => ShapeType::Edge,
            7 => ShapeType::Vertex,
            _ => ShapeType::Unknown,
        }
    }
}

/// Orientation of a shape relative to its underlying geometry / parent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum Orientation {
    Forward = 0,
    Reversed = 1,
    Internal = 2,
    External = 3,
}

pub(crate) struct ShapeInner {
    pub(crate) ptr: UniquePtr<ffi::OcShape>,
}

impl Drop for ShapeInner {
    fn drop(&mut self) {
        // Once the thread's regeneration is cancelled ([`crate::with_cancel`]'s flag set), its shapes are freed
        // on a thread of their own: the 45 / 45 knurl's 50 k faces took half a second to free after the cancel.
        if self.ptr.is_null() || !crate::boolean::thread_cancelled() {
            return;
        }
        static FREER: std::sync::OnceLock<Option<std::sync::mpsc::Sender<UniquePtr<ffi::OcShape>>>> = std::sync::OnceLock::new();
        let tx = FREER.get_or_init(|| {
            let (tx, rx) = std::sync::mpsc::channel::<UniquePtr<ffi::OcShape>>();
            std::thread::Builder::new().name("shape-freer".into()).spawn(move || rx.into_iter().for_each(drop)).ok().map(|_| tx)
        });
        if let Some(tx) = tx {
            let _ = tx.send(std::mem::replace(&mut self.ptr, UniquePtr::null()));
        }
    }
}

/// A B-rep shape (wrapper around OCCT `TopoDS_Shape`).
///
/// `Shape` is immutable and cheap to clone (an `Arc` bump). It is `Send` and
/// `Sync`: OCCT shape handles use atomic reference counts and the kernel never
/// mutates a `TopoDS_Shape` after construction. The one place where OCCT
/// writes into shared topology — attaching triangulations during meshing — is
/// serialized by a global lock inside the C++ bridge.
///
/// Equality and hashing use OCCT `IsSame` semantics (same underlying TShape
/// and location, orientation ignored), so a `Shape` can be used directly as a
/// `HashMap` key for sub-shapes.
#[derive(Clone)]
pub struct Shape {
    pub(crate) inner: Arc<ShapeInner>,
}

pub(crate) fn ck<T>(r: std::result::Result<T, cxx::Exception>) -> Result<T> {
    r.map_err(KernelError::from)
}

impl Shape {
    pub(crate) fn from_ptr(ptr: UniquePtr<ffi::OcShape>) -> Shape {
        Shape {
            inner: Arc::new(ShapeInner { ptr }),
        }
    }

    pub(crate) fn from_res(r: std::result::Result<UniquePtr<ffi::OcShape>, cxx::Exception>) -> Result<Shape> {
        Ok(Shape::from_ptr(ck(r)?))
    }

    pub(crate) fn raw(&self) -> &ffi::OcShape {
        // The pointer is never null: every constructor wraps a valid OcShape.
        self.inner.ptr.as_ref().expect("OcShape pointer is never null")
    }

    /// The null shape.
    pub fn null() -> Shape {
        Shape::from_ptr(ffi::shape_null().expect("shape_null cannot fail"))
    }

    /// True if this is the null shape.
    pub fn is_null(&self) -> bool {
        ffi::shape_is_null(self.raw()).unwrap_or(true)
    }

    /// Topological type; [`ShapeType::Unknown`] for the null shape.
    pub fn shape_type(&self) -> ShapeType {
        ShapeType::from_u8(ffi::shape_type(self.raw()).unwrap_or(8))
    }

    /// Orientation of the shape.
    pub fn orientation(&self) -> Orientation {
        match ffi::shape_orientation(self.raw()).unwrap_or(0) {
            1 => Orientation::Reversed,
            2 => Orientation::Internal,
            3 => Orientation::External,
            _ => Orientation::Forward,
        }
    }

    /// How this face uses `edge` (its orientation in the face's wires, the face's own composed; the first use of a
    /// seam). [`Shape::edges`] hands every edge out FORWARD.
    pub fn edge_orientation_in(&self, edge: &Shape) -> Result<Orientation> {
        Ok(match ck(ffi::edge_orientation_in(self.raw(), edge.raw()))? {
            1 => Orientation::Reversed,
            2 => Orientation::Internal,
            3 => Orientation::External,
            _ => Orientation::Forward,
        })
    }

    /// The same shape with the given orientation.
    pub fn oriented(&self, o: Orientation) -> Result<Shape> {
        Shape::from_res(ffi::shape_oriented(self.raw(), o as u8))
    }

    /// The same shape with reversed orientation.
    pub fn reversed(&self) -> Result<Shape> {
        let o = match self.orientation() {
            Orientation::Forward => Orientation::Reversed,
            Orientation::Reversed => Orientation::Forward,
            other => other,
        };
        self.oriented(o)
    }

    /// Same TShape and same location (orientation ignored). OCCT `IsSame`.
    pub fn is_same(&self, other: &Shape) -> bool {
        ffi::shape_is_same(self.raw(), other.raw()).unwrap_or(false)
    }

    /// Same TShape, location and orientation. OCCT `IsEqual`.
    pub fn is_equal(&self, other: &Shape) -> bool {
        ffi::shape_is_equal(self.raw(), other.raw()).unwrap_or(false)
    }

    /// Same TShape (location and orientation ignored). OCCT `IsPartner`.
    pub fn is_partner(&self, other: &Shape) -> bool {
        ffi::shape_is_partner(self.raw(), other.raw()).unwrap_or(false)
    }

    /// Hash consistent with [`Shape::is_partner`]: the TShape's identity.
    /// Rigidly moved pattern instances share it with their seed, so one
    /// mesh of [`Shape::unlocated`] serves them all, placed by
    /// [`Shape::location`].
    pub fn partner_hash(&self) -> u64 {
        ffi::shape_partner_hash(self.raw()).unwrap_or(0)
    }

    /// The shape's own location: a rigid 3x4 row-major matrix (identity for
    /// most shapes).
    pub fn location(&self) -> [f64; 12] {
        let m = ffi::shape_location(self.raw()).unwrap_or_default();
        std::array::from_fn(|i| m.get(i).copied().unwrap_or(if i % 5 == 0 { 1.0 } else { 0.0 }))
    }

    /// The same TShape at the identity location.
    pub fn unlocated(&self) -> Result<Shape> {
        Shape::from_res(ffi::shape_unlocated(self.raw()))
    }

    /// A moved shape as what its partners share (its TShape, unplaced) and an empty shape standing where it stands;
    /// `None` where it stands at the identity. [`Shape::at_place`] puts them together again, exactly.
    pub fn split_place(&self) -> Result<Option<(Shape, Shape)>> {
        if self.is_null() || self.location() == [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0] {
            return Ok(None);
        }
        Ok(Some((Shape::from_res(ffi::shape_unplaced(self.raw()))?, Shape::from_res(ffi::shape_place(self.raw()))?)))
    }

    /// This shape where `place` ([`Shape::split_place`]) stands.
    pub fn at_place(&self, place: &Shape) -> Result<Shape> {
        Shape::from_res(ffi::shape_at_place(self.raw(), place.raw()))
    }

    /// Hash consistent with [`Shape::is_same`] (`std::hash<TopoDS_Shape>`).
    pub fn hash_code(&self) -> u64 {
        ffi::shape_hash(self.raw()).unwrap_or(0)
    }

    /// Number of distinct sub-shapes of `kind` (TopExp::MapShapes).
    pub fn count(&self, kind: ShapeType) -> usize {
        ffi::sub_count(self.raw(), kind as u8).unwrap_or(0) as usize
    }

    /// All distinct sub-shapes of `kind`, in the deterministic order of
    /// `TopExp::MapShapes` (an indexed map). These indices are the ones used
    /// by [`crate::History`], tessellation face ranges and everything else
    /// that refers to sub-shapes by index.
    pub fn sub_shapes(&self, kind: ShapeType) -> Vec<Shape> {
        match ffi::sub_shapes(self.raw(), kind as u8) {
            Ok(l) => list_to_vec(&l),
            Err(_) => Vec::new(),
        }
    }

    /// The `index`-th sub-shape of `kind` (MapShapes order).
    pub fn sub_shape(&self, kind: ShapeType, index: usize) -> Result<Shape> {
        let index = u32::try_from(index).map_err(|_| KernelError::invalid("index out of range"))?;
        Shape::from_res(ffi::sub_shape(self.raw(), kind as u8, index))
    }

    /// Faces in MapShapes order.
    pub fn faces(&self) -> Vec<Shape> {
        self.sub_shapes(ShapeType::Face)
    }
    /// Edges in MapShapes order.
    pub fn edges(&self) -> Vec<Shape> {
        self.sub_shapes(ShapeType::Edge)
    }
    /// Vertices in MapShapes order.
    pub fn vertices(&self) -> Vec<Shape> {
        self.sub_shapes(ShapeType::Vertex)
    }
    /// Solids in MapShapes order.
    pub fn solids(&self) -> Vec<Shape> {
        self.sub_shapes(ShapeType::Solid)
    }
    /// Wires in MapShapes order.
    pub fn wires(&self) -> Vec<Shape> {
        self.sub_shapes(ShapeType::Wire)
    }
    /// Shells in MapShapes order.
    pub fn shells(&self) -> Vec<Shape> {
        self.sub_shapes(ShapeType::Shell)
    }

    /// Index of `sub` among this shape's sub-shapes of `kind` (O(1) after the
    /// first query of that kind: the indexed maps are cached per shape).
    pub fn index_of(&self, sub: &Shape, kind: ShapeType) -> Option<usize> {
        match ffi::index_of(self.raw(), sub.raw(), kind as u8) {
            Ok(i) if i >= 0 => Some(i as usize),
            _ => None,
        }
    }

    /// Full ancestor relation: for every sub-shape of `kind` (by index), the
    /// indices of the sub-shapes of `ancestor_kind` containing it
    /// (e.g. edge → faces, vertex → edges). Uses TopExp::MapShapesAndAncestors.
    pub fn ancestor_map(&self, kind: ShapeType, ancestor_kind: ShapeType) -> Result<AncestorMap> {
        let csr = ck(ffi::ancestor_map(self.raw(), kind as u8, ancestor_kind as u8))?;
        Ok(AncestorMap {
            offsets: csr.offsets,
            values: csr.values,
        })
    }

    /// Indices of the `ancestor_kind` sub-shapes containing sub-shape
    /// `index` of `kind`. Builds the whole map; prefer [`Shape::ancestor_map`]
    /// for many queries.
    pub fn ancestors(&self, kind: ShapeType, index: usize, ancestor_kind: ShapeType) -> Result<Vec<usize>> {
        let m = self.ancestor_map(kind, ancestor_kind)?;
        if index >= m.len() {
            return Err(KernelError::invalid("sub-shape index out of range"));
        }
        Ok(m.get(index).iter().map(|&v| v as usize).collect())
    }

    /// Edge → faces adjacency: `result[e]` = indices of the faces containing
    /// edge `e` (MapShapes order on both sides).
    pub fn edge_faces(&self) -> Result<Vec<Vec<u32>>> {
        Ok(self.ancestor_map(ShapeType::Edge, ShapeType::Face)?.to_vecs())
    }

    /// Vertex → faces adjacency (MapShapes order).
    pub fn vertex_faces(&self) -> Result<Vec<Vec<u32>>> {
        Ok(self.ancestor_map(ShapeType::Vertex, ShapeType::Face)?.to_vecs())
    }

    /// Vertex → edges adjacency (MapShapes order).
    pub fn vertex_edges(&self) -> Result<Vec<Vec<u32>>> {
        Ok(self.ancestor_map(ShapeType::Vertex, ShapeType::Edge)?.to_vecs())
    }

    /// Which edges and vertices Onshape's (Parasolid's) topology has, in
    /// MapShapes order: OCCT's seams and degenerated edges aren't edges there,
    /// and a vertex is one only if it ends a shown open edge, has no edge, or
    /// is a cone's or a B-spline face's apex (a cylinder has 3 faces, 2 edges and no vertex).
    /// Whether any solid of the shape is inside out (its faces' normals pointing in: a negative volume).
    pub fn has_inside_out_solid(&self) -> bool {
        ffi::shape_inside_out(self.raw()).unwrap_or(false)
    }

    /// How many edges of its solids' shells bound one face only (seams and degenerated edges aside): holes in them.
    pub fn open_edges(&self) -> Result<usize> {
        ck(ffi::shape_open_edges(self.raw()))
    }

    pub fn shown_topology(&self) -> Result<ShownTopology> {
        let flags = ck(ffi::shown_topology(self.raw()))?;
        let joined = ck(ffi::edge_joins(self.raw()))?.into_iter().map(|j| j as usize).collect();
        let faces_joined = ck(ffi::face_joins(self.raw()))?.into_iter().map(|j| j as usize).collect();
        let ne = self.count(ShapeType::Edge);
        Ok(ShownTopology { edges: flags[..ne].iter().map(|&f| f != 0).collect(), vertices: flags[ne..].iter().map(|&f| f != 0).collect(), joined, faces_joined })
    }

    /// Faces sharing at least one edge with face `face_index`.
    /// Whether two of `faces` sharing an edge could lie on one surface (the same surface, or coinciding planes,
    /// cylinders, cones, spheres or tori): whether a unify could merge two of them.
    pub fn faces_may_share_surface(&self, faces: &[usize]) -> Result<bool> {
        let faces: Vec<u32> = faces.iter().filter_map(|&f| u32::try_from(f).ok()).collect();
        ck(ffi::faces_may_share_surface(self.raw(), &faces))
    }

    pub fn adjacent_faces(&self, face_index: usize) -> Result<Vec<usize>> {
        let i = u32::try_from(face_index).map_err(|_| KernelError::invalid("index out of range"))?;
        Ok(ck(ffi::adjacent_faces(self.raw(), i))?
            .into_iter()
            .map(|v| v as usize)
            .collect())
    }

    /// Direct children (TopoDS_Iterator), e.g. the members of a compound.
    pub fn children(&self) -> Vec<Shape> {
        match ffi::children(self.raw()) {
            Ok(l) => list_to_vec(&l),
            Err(_) => Vec::new(),
        }
    }

    /// Build a compound containing `shapes`.
    /// A shell of these faces as they are (shared edges stay shared; nothing is sewn).
    pub fn shell(faces: &[Shape]) -> Result<Shape> {
        let l = vec_to_list(faces);
        Shape::from_res(ffi::make_shell(&l))
    }

    pub fn compound(shapes: &[Shape]) -> Shape {
        let l = vec_to_list(shapes);
        Shape::from_res(ffi::make_compound(&l)).unwrap_or_else(|_| Shape::null())
    }

    /// A mesh body (or holds one): faces with a triangulation and no surface,
    /// edges or vertices, as Onshape's mesh parts (imported STL, OBJ, PVZ, …).
    pub fn is_mesh(&self) -> bool {
        ffi::is_mesh(self.raw())
    }

    /// A mesh body offset by `d` (outward when positive), convex edges rounded, as a mesh body again.
    pub fn offset_mesh(&self, d: f64) -> Result<Shape> {
        Shape::from_res(ffi::offset_mesh(self.raw(), d))
    }

    /// Its mesh faces as planar triangle faces sharing their edges (a B-rep the CAD writers take); other faces kept.
    pub fn faceted(&self) -> Result<Shape> {
        Shape::from_res(ffi::faceted_mesh(self.raw()))
    }

    /// Whether a B-rep face carries a stored triangulation (display meshing
    /// leaves none behind; mesh bodies' faces don't count).
    pub fn has_triangulation(&self) -> bool {
        ffi::has_triangulation(self.raw())
    }

    /// The largest tolerance of its edges (metres): how far an edge's curve may lie off its faces.
    pub fn max_edge_tolerance(&self) -> f64 {
        ffi::max_edge_tolerance(self.raw()).unwrap_or(0.0)
    }

    /// BRepCheck_Analyzer validity (mesh faces: a triangulation with triangles).
    pub fn is_valid(&self) -> bool {
        ffi::is_valid(self.raw()).unwrap_or(false)
    }

    /// [`Shape::is_valid`] with the faces checked on OCCT's thread pool, as the features check their results.
    pub fn is_valid_on_pool(&self) -> bool {
        ffi::is_valid_on_pool(self.raw()).unwrap_or(false)
    }

    /// [`Shape::is_valid`] of the faces at `faces` (indices) and those sharing an edge with them only: what a local
    /// modification (a draft, a moved face) can have broken, without checking the rest of the part again.
    pub fn faces_valid(&self, faces: &[u32]) -> bool {
        ffi::faces_valid(self.raw(), faces).unwrap_or(false)
    }

    /// How far an edge's curve ends from its vertex, at most (metres). A Boolean can merge far apart vertices into one
    /// whose tolerance spans the stretch between them: [`Shape::is_valid`] and [`Shape::open_edges`] let that by.
    pub fn largest_end_gap(&self) -> f64 {
        ffi::largest_end_gap(self.raw()).unwrap_or(0.0)
    }

    /// Whether faces of the shape intersect each other (BOPAlgo_ArgumentAnalyzer
    /// self-interference check; BRepCheck doesn't see this, e.g. a sweep whose
    /// bend is tighter than its profile). ~10 ms on small parts.
    pub fn self_intersects(&self) -> bool {
        ffi::self_intersects(self.raw()).unwrap_or(false)
    }

    /// Heal the shape with ShapeFix_Shape (`tolerance <= 0`: default precision).
    pub fn fixed(&self, tolerance: f64) -> Result<Shape> {
        Shape::from_res(ffi::fix_shape(self.raw(), tolerance))
    }

    /// A copy with its tolerances set to `tolerance` (metres), raised only where its geometry needs more: undoes a
    /// Boolean's tolerance growth on exact geometry.
    pub fn tightened(&self, tolerance: f64) -> Result<Shape> {
        Shape::from_res(ffi::tighten_tolerances(self.raw(), tolerance))
    }

    /// Its swept faces (surfaces of linear extrusion, of revolution) that are planes, cylinders, cones, spheres or tori
    /// as those: a face swept from a neighbour's edge then unifies with it.
    pub fn with_elementary_surfaces(&self) -> Result<Shape> {
        Shape::from_res(ffi::elementary_surfaces(self.raw()))
    }

    /// The faces as shells whose faces agree in orientation with their neighbours (ShapeFix_Shell), one shell per
    /// connected piece; which side each shell faces is left to the caller.
    pub fn faces_oriented_consistently(&self) -> Result<Shape> {
        Shape::from_res(ffi::orient_faces_consistently(self.raw()))
    }

    /// Human-readable dump of the topology (BRepTools::Dump), for debugging.
    pub fn dump(&self) -> String {
        ffi::dump_shape(self.raw()).unwrap_or_default()
    }
}

/// [`Shape::shown_topology`]: per edge and per vertex (MapShapes order),
/// whether Onshape's topology has it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ShownTopology {
    pub edges: Vec<bool>,
    pub vertices: Vec<bool>,
    /// Per edge, the first of the pieces shown as one edge with it (OCCT split them only for a cylinder's seam; live
    /// shows one edge and no vertex there), itself if none.
    pub joined: Vec<usize>,
    /// Per face, the first of the faces shown as one face with it (pieces of one periodic surface OCCT split only at its
    /// seam: a cut's helical strip round a cylinder; live has one face), itself if none.
    pub faces_joined: Vec<usize>,
}

impl ShownTopology {
    /// The faces Onshape shows: each group of joined pieces once.
    pub fn face_count(&self) -> usize {
        self.faces_joined.iter().enumerate().filter(|&(i, &r)| r == i).count()
    }

    /// The edges Onshape shows: each run of joined pieces once.
    pub fn edge_count(&self) -> usize {
        self.edges.iter().enumerate().filter(|&(i, &e)| e && self.joined.get(i).is_none_or(|&r| r == i)).count()
    }

    /// The vertices Onshape shows.
    pub fn vertex_count(&self) -> usize {
        self.vertices.iter().filter(|&&v| v).count()
    }
}

impl Default for Shape {
    fn default() -> Self {
        Shape::null()
    }
}

impl PartialEq for Shape {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.inner, &other.inner) || self.is_same(other)
    }
}
impl Eq for Shape {}

impl Hash for Shape {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.hash_code().hash(state)
    }
}

impl fmt::Debug for Shape {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.is_null() {
            return write!(f, "Shape(null)");
        }
        write!(
            f,
            "Shape({:?}, faces={}, edges={}, vertices={})",
            self.shape_type(),
            self.count(ShapeType::Face),
            self.count(ShapeType::Edge),
            self.count(ShapeType::Vertex)
        )
    }
}

/// Compressed ancestor relation returned by [`Shape::ancestor_map`].
#[derive(Debug, Clone, Default)]
pub struct AncestorMap {
    offsets: Vec<u32>,
    values: Vec<u32>,
}

impl AncestorMap {
    /// Number of rows (sub-shapes of the queried kind).
    pub fn len(&self) -> usize {
        self.offsets.len().saturating_sub(1)
    }
    /// True if there are no rows.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    /// Expand into one `Vec` per row.
    pub fn to_vecs(&self) -> Vec<Vec<u32>> {
        (0..self.len()).map(|i| self.get(i).to_vec()).collect()
    }
    /// Ancestor indices of row `i` (sorted, unique). Empty if out of range.
    pub fn get(&self, i: usize) -> &[u32] {
        if i + 1 >= self.offsets.len() {
            return &[];
        }
        &self.values[self.offsets[i] as usize..self.offsets[i + 1] as usize]
    }
}

pub(crate) fn list_to_vec(l: &ffi::OcShapeList) -> Vec<Shape> {
    let n = ffi::list_len(l).unwrap_or(0);
    let mut v = Vec::with_capacity(n);
    for i in 0..n {
        if let Ok(p) = ffi::list_get(l, i) {
            v.push(Shape::from_ptr(p));
        }
    }
    v
}

pub(crate) fn vec_to_list(shapes: &[Shape]) -> UniquePtr<ffi::OcShapeList> {
    let mut l = ffi::list_new().expect("list_new cannot fail");
    for s in shapes {
        ffi::list_push(l.pin_mut(), s.raw()).expect("list_push cannot fail");
    }
    l
}
