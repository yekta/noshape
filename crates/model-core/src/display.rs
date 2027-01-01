//! Kernel-free display model of a regenerated Part Studio: everything the UI
//! needs to draw, pick and select, with persistent [`Reference`]s attached to
//! every pickable element. Produced by regeneration; consumed by the app.

use serde::{Deserialize, Serialize};
use crate::partstudio::{AppearanceTarget, FaceAppearance};
use crate::reference::{BodyId, FeatureId, Reference, Role, TopoName};
use std::collections::HashSet;
use glam::DVec3;
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum BodyKind {
    Solid,
    Surface,
    Wire,
    Point,
}

/// A mesh with more triangles than this gets a [`MeshBuffers::proxy`] (asm-xdev-subs: one 10 482-face part is 72 k of
/// the scene's 462 k triangles at Coarse).
pub const PROXY_MIN_TRIANGLES: usize = 4000;
/// [`MeshBuffers::proxy`]'s cells along the bounding-box diagonal: a vertex moves by up to half a cell, 1.5 px on a
/// part 600 px across.
pub const PROXY_DIVISIONS: f32 = 200.0;

/// Triangle mesh of a body; faces occupy contiguous index ranges.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct MeshBuffers {
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub indices: Vec<u32>,
    /// Per face: (first index, index count) into `indices`.
    pub face_ranges: Vec<(u32, u32)>,
    /// Per edge: polyline.
    pub edges: Vec<Vec<[f32; 3]>>,
    pub vertices: Vec<[f32; 3]>,
    /// Mesh faces' triangle sides as segments (pairs of points): Onshape
    /// draws every triangle edge of a mesh part as a thin dark-grey line, at
    /// every zoom (live G35).
    pub mesh_lines: Vec<[f32; 3]>,
    /// [`Self::proxy`], made once.
    #[serde(skip)]
    pub proxy_memo: std::sync::OnceLock<Option<Arc<MeshBuffers>>>,
    /// [`Self::face_boxes`], made once.
    #[serde(skip)]
    pub face_boxes_memo: std::sync::OnceLock<Vec<(DVec3, DVec3)>>,
}

impl MeshBuffers {
    /// Each face's box, in `face_ranges` order (without triangles an inside-out one).
    pub fn face_boxes(&self) -> &[(DVec3, DVec3)] {
        self.face_boxes_memo.get_or_init(|| {
            let point = |&i: &u32| self.positions.get(i as usize).map(|p| glam::Vec3::from(*p).as_dvec3());
            let none = (DVec3::INFINITY, DVec3::NEG_INFINITY);
            self.face_ranges
                .iter()
                .map(|&(first, n)| self.indices.get(first as usize..(first + n) as usize).unwrap_or(&[]).iter().filter_map(point).fold(none, |(lo, hi), p| (lo.min(p), hi.max(p))))
                .collect()
        })
    }

    /// Fill [`Self::mesh_lines`] from the mesh faces of `shape` (the shape
    /// this mesh tessellates; its faces in `face_ranges` order).
    pub fn with_mesh_lines(mut self, shape: &noshape_kernel::Shape) -> Self {
        use noshape_kernel::ShapeType;
        self.mesh_lines.clear();
        if !shape.is_mesh() {
            return self;
        }
        let q = |p: [f32; 3]| p.map(|v| (v as f64 * 1e7).round() as i64);
        let mut seen = std::collections::HashSet::new();
        for (fi, &(first, count)) in self.face_ranges.iter().enumerate() {
            if !shape.sub_shape(ShapeType::Face, fi).is_ok_and(|f| f.is_mesh()) {
                continue;
            }
            let Some(tris) = self.indices.get(first as usize..(first + count) as usize) else { continue };
            for t in tris.as_chunks::<3>().0 {
                for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                    let (Some(&pa), Some(&pb)) = (self.positions.get(a as usize), self.positions.get(b as usize)) else { continue };
                    let (ka, kb) = (q(pa), q(pb));
                    if seen.insert(if ka <= kb { (ka, kb) } else { (kb, ka) }) {
                        self.mesh_lines.push(pa);
                        self.mesh_lines.push(pb);
                    }
                }
            }
        }
        self
    }

    /// The software rasteriser's stand-in for a dense mesh (more than [`PROXY_MIN_TRIANGLES`]): [`Self::clustered`] on
    /// [`PROXY_DIVISIONS`] cells, when that at least halves its triangles; made once (an assembly's evaluation makes
    /// it off the UI thread, [`Self::warm_proxy`]).
    pub fn proxy(&self) -> Option<Arc<MeshBuffers>> {
        self.proxy_memo
            .get_or_init(|| {
                let n = self.indices.len() / 3;
                if n <= PROXY_MIN_TRIANGLES {
                    return None;
                }
                let c = self.clustered(PROXY_DIVISIONS);
                (c.indices.len() / 3 * 2 <= n).then(|| Arc::new(c))
            })
            .clone()
    }

    /// Makes [`Self::proxy`] now (a background thread's job before the scene is built).
    pub fn warm_proxy(&self) {
        let _ = self.proxy();
    }

    /// The mesh with its vertices merged on a grid of `divisions` cells along the bounding-box diagonal (vertex
    /// clustering): a body with many small faces (asm-xdev-subs' 10 482-face part, 72 k triangles at Coarse) drawn
    /// for a software rasteriser. Each face keeps its own range (picks stay), its triangles over the merged vertices
    /// (each a cell's mean, so faces still meet) less those that collapse, with normals averaged per face; each edge
    /// keeps its place (picks stay), its points merged likewise; the B-rep vertices stay.
    pub fn clustered(&self, divisions: f32) -> MeshBuffers {
        use std::collections::HashMap;
        let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
        for p in &self.positions {
            for (i, v) in p.iter().enumerate() {
                lo[i] = lo[i].min(*v);
                hi[i] = hi[i].max(*v);
            }
        }
        let diag = (0..3).map(|i| (hi[i] - lo[i]).max(0.0).powi(2)).sum::<f32>().sqrt();
        if self.positions.is_empty() || diag <= 0.0 || divisions <= 0.0 {
            return self.clone();
        }
        let cell = diag / divisions;
        let key = |p: [f32; 3]| [0, 1, 2].map(|i| ((p[i] - lo[i]) / cell).floor() as i32);
        // Each cell's id and the mean of its points (mesh vertices and edge points alike, so edges stay on faces).
        let mut cells: HashMap<[i32; 3], u32> = HashMap::new();
        let mut sums: Vec<([f64; 3], u32)> = Vec::new();
        let cell_of = |p: [f32; 3], cells: &mut HashMap<[i32; 3], u32>, sums: &mut Vec<([f64; 3], u32)>| {
            let id = *cells.entry(key(p)).or_insert_with(|| {
                sums.push(([0.0; 3], 0));
                sums.len() as u32 - 1
            });
            let s = &mut sums[id as usize];
            for (sum, v) in s.0.iter_mut().zip(p) {
                *sum += f64::from(v);
            }
            s.1 += 1;
            id
        };
        let vertex_cells: Vec<u32> = self.positions.iter().map(|p| cell_of(*p, &mut cells, &mut sums)).collect();
        let edge_cells: Vec<Vec<u32>> = self.edges.iter().map(|e| e.iter().map(|p| cell_of(*p, &mut cells, &mut sums)).collect()).collect();
        let mean = |c: u32| {
            let (s, n) = sums[c as usize];
            [0, 1, 2].map(|i| (s[i] / f64::from(n.max(1))) as f32)
        };
        let mut out = MeshBuffers { vertices: self.vertices.clone(), ..Default::default() };
        let mut normal_sums: Vec<glam::Vec3> = Vec::new();
        for &(first, count) in &self.face_ranges {
            let start = out.indices.len() as u32;
            // This face's vertex for each cell, and the triangles kept.
            let mut own: HashMap<u32, u32> = HashMap::new();
            let mut seen = std::collections::HashSet::new();
            let tris = self.indices.get(first as usize..(first + count) as usize).unwrap_or(&[]);
            for t in tris.as_chunks::<3>().0 {
                let c = t.map(|v| vertex_cells.get(v as usize).copied().unwrap_or(0));
                if c[0] == c[1] || c[1] == c[2] || c[0] == c[2] {
                    continue;
                }
                let mut sorted = c;
                sorted.sort_unstable();
                if !seen.insert(sorted) {
                    continue;
                }
                for (k, &v) in t.iter().enumerate() {
                    let ix = *own.entry(c[k]).or_insert_with(|| {
                        out.positions.push(mean(c[k]));
                        normal_sums.push(glam::Vec3::ZERO);
                        out.positions.len() as u32 - 1
                    });
                    normal_sums[ix as usize] += glam::Vec3::from(self.normals.get(v as usize).copied().unwrap_or([0.0, 0.0, 1.0]));
                    out.indices.push(ix);
                }
            }
            out.face_ranges.push((start, out.indices.len() as u32 - start));
        }
        out.normals = normal_sums.iter().map(|n| n.try_normalize().unwrap_or(glam::Vec3::Z).to_array()).collect();
        out.edges = edge_cells
            .iter()
            .map(|cs| {
                let mut pl: Vec<[f32; 3]> = Vec::new();
                let mut last = None;
                for &c in cs {
                    if last != Some(c) {
                        pl.push(mean(c));
                        last = Some(c);
                    }
                }
                if pl.len() < 2 { Vec::new() } else { pl }
            })
            .collect();
        out
    }

    /// Per edge: whether its two faces meet tangentially (Onshape's
    /// "tangent edges", e.g. a fillet's boundary). Found from the mesh: a
    /// triangle side lying on the edge in two faces whose normals agree.
    pub fn smooth_edges(&self) -> Vec<bool> {
        use std::collections::HashMap;
        let q = |p: [f32; 3]| [(p[0] as f64 * 1e6).round() as i64, (p[1] as f64 * 1e6).round() as i64, (p[2] as f64 * 1e6).round() as i64];
        let key = |a: [i64; 3], b: [i64; 3]| if a <= b { (a, b) } else { (b, a) };
        // Triangle sides: (face, normal at the side's midpoint).
        type Side = ([i64; 3], [i64; 3]);
        let mut sides: HashMap<Side, Vec<(usize, glam::Vec3)>> = HashMap::new();
        for (f, &(first, count)) in self.face_ranges.iter().enumerate() {
            let tris = self.indices.get(first as usize..(first + count) as usize).unwrap_or(&[]);
            for t in tris.as_chunks::<3>().0 {
                for (i, j) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                    let (Some(pa), Some(pb), Some(na), Some(nb)) = (self.positions.get(i as usize), self.positions.get(j as usize), self.normals.get(i as usize), self.normals.get(j as usize)) else { continue };
                    let n = (glam::Vec3::from(*na) + glam::Vec3::from(*nb)).normalize_or_zero();
                    let e = sides.entry(key(q(*pa), q(*pb))).or_default();
                    if !e.iter().any(|(g, _)| *g == f) {
                        e.push((f, n));
                    }
                }
            }
        }
        self.edges
            .iter()
            .map(|pl| {
                let mut seen = false;
                for w in pl.windows(2) {
                    if let Some(fs) = sides.get(&key(q(w[0]), q(w[1])))
                        && fs.len() == 2
                    {
                        seen = true;
                        if fs[0].1.dot(fs[1].1) < 0.999 {
                            return false;
                        }
                    }
                }
                seen
            })
            .collect()
    }

    /// Edges bounding face `face` (a triangle side of the face lies on them).
    pub fn face_edges(&self, face: usize) -> Vec<usize> {
        use std::collections::HashSet;
        let q = |p: [f32; 3]| [(p[0] as f64 * 1e6).round() as i64, (p[1] as f64 * 1e6).round() as i64, (p[2] as f64 * 1e6).round() as i64];
        let key = |a: [i64; 3], b: [i64; 3]| if a <= b { (a, b) } else { (b, a) };
        let Some(&(first, count)) = self.face_ranges.get(face) else { return Vec::new() };
        let tris = self.indices.get(first as usize..(first + count) as usize).unwrap_or(&[]);
        let mut sides = HashSet::new();
        for t in tris.as_chunks::<3>().0 {
            for (i, j) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                if let (Some(a), Some(b)) = (self.positions.get(i as usize), self.positions.get(j as usize)) {
                    sides.insert(key(q(*a), q(*b)));
                }
            }
        }
        self.edges.iter().enumerate().filter(|(_, pl)| pl.windows(2).any(|w| sides.contains(&key(q(w[0]), q(w[1]))))).map(|(i, _)| i).collect()
    }
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct BodyDisplay {
    pub id: BodyId,
    pub name: String,
    pub kind: BodyKind,
    /// Linear RGBA.
    pub color: [f32; 4],
    pub hidden: bool,
    /// The finest display level the body gets (its Tessellation quality,
    /// Auto = Fine; Very fine viewing in high quality).
    pub mesh: Arc<MeshBuffers>,
    /// Its coarser display levels, coarsest first (`TessQuality::LEVELS`
    /// from [`BodyDisplay::levels_from`]): only viewing in high quality,
    /// where the viewport refines a body once its chordal error on screen
    /// is large enough (Onshape); empty otherwise.
    pub coarser: Vec<Arc<MeshBuffers>>,
    /// The index in `TessQuality::LEVELS` of its coarsest level.
    pub levels_from: u8,
    pub face_refs: Vec<Reference>,
    pub edge_refs: Vec<Reference>,
    pub vertex_refs: Vec<Reference>,
    pub bounds: Option<(DVec3, DVec3)>,
    /// A Composite part: its members and whether it is closed.
    pub composite: Option<CompositeInfo>,
    /// A mesh part (imported STL, OBJ, PVZ, …): parts-list mesh icon, faceted.
    pub is_mesh: bool,
    /// Colours features gave single faces (an import's), by face index,
    /// linear RGBA; empty when none. Face appearances set in the Part
    /// Studio draw over them.
    pub face_colors: Vec<Option<[f32; 4]>>,
}

/// A Composite part's members (Help PartStudio__composite_part). An open
/// composite keeps them as parts of their own (its body is not drawn: the
/// members are); a closed one consumed them.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct CompositeInfo {
    pub members: Vec<BodyId>,
    pub closed: bool,
    /// The members' part names (a closed composite consumed them; its picks are still theirs: live rc56-cp-then-fillet
    /// s16, an edge's owner "Part 1").
    #[serde(default)]
    pub member_names: Vec<String>,
    /// The member (index in `members`) each face, edge and vertex of the composite's shape came from.
    #[serde(default)]
    pub face_members: Vec<u32>,
    #[serde(default)]
    pub edge_members: Vec<u32>,
    #[serde(default)]
    pub vertex_members: Vec<u32>,
}

impl BodyDisplay {
    /// The name of the composite member a face, edge or vertex of this composite part came from.
    pub fn composite_member_name(&self, r: &Reference) -> Option<&str> {
        let c = self.composite.as_ref()?;
        let (refs, members) = match r {
            Reference::Face(_) => (&self.face_refs, &c.face_members),
            Reference::Edge(_) => (&self.edge_refs, &c.edge_members),
            Reference::Vertex(_) => (&self.vertex_refs, &c.vertex_members),
            _ => return None,
        };
        let i = refs.iter().position(|x| x == r)?;
        c.member_names.get(*members.get(i)? as usize).map(String::as_str)
    }
}

/// Constraint state of a sketch entity (drives color).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum SketchEntityState {
    Under,
    Full,
    Over,
    /// Inactive sketch (not being edited).
    Inactive,
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct SketchCurveDisplay {
    pub entity: u32,
    pub points: Vec<[f32; 3]>,
    pub construction: bool,
    pub external: bool,
    pub state: SketchEntityState,
    /// A spline's handle arm (drawn as Onshape's thin grey handle line).
    pub handle: bool,
    /// What `points` were taken from (sketch coordinates; none for a line): drawn finer than them where the view is
    /// closer.
    #[serde(skip)]
    pub curve: Option<noshape_sketch::Curve2>,
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct SketchPointDisplay {
    pub entity: u32,
    pub position: [f32; 3],
    pub state: SketchEntityState,
    /// Endpoints of curves vs. standalone sketch points.
    pub standalone: bool,
    /// Interior control point of a spline (drawn smaller).
    pub handle: bool,
    /// A fit spline's end handle tip (drawn as Onshape's handle).
    pub tip: bool,
    /// A circle's, arc's or ellipse's centre (lit, its colour shows less through the highlight).
    #[serde(default)]
    pub center: bool,
    /// Projected outside geometry (the origin a point was inferred from,
    /// Use): not one of the sketch's own vertices.
    pub external: bool,
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct SketchRegionDisplay {
    pub key: Vec<u32>,
    /// Triangulated region in world space.
    pub positions: Vec<[f32; 3]>,
    pub indices: Vec<u32>,
    pub area: f64,
    /// A piece of the sketch plane's face outside the sketch's own loops (a sketch face, not one of the sketch's
    /// regions when the whole sketch is picked).
    pub imprinted: bool,
    /// An inner loop ([`crate::regen::features::sketch::inner_regions`]; the Ø12 disc in a plate's hole): the whole
    /// sketch picked leaves it out, as Onshape's qSketchRegion with filterInnerLoops (live sketch-used-*: Extrude of
    /// the Sketch 1 row, 1 face).
    #[serde(default)]
    pub inner: bool,
    /// What the triangles were made from (none if it has straight sides only).
    #[serde(skip)]
    pub shape: Option<Arc<noshape_sketch::Region>>,
}

/// Coordinate frame of a sketch plane (world space).
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PlaneFrame {
    pub origin: DVec3,
    pub x: DVec3,
    pub y: DVec3,
    pub normal: DVec3,
}

impl PlaneFrame {
    pub fn to_world(&self, p: glam::DVec2) -> DVec3 {
        self.origin + self.x * p.x + self.y * p.y
    }
    pub fn to_local(&self, p: DVec3) -> glam::DVec2 {
        let d = p - self.origin;
        glam::DVec2::new(d.dot(self.x), d.dot(self.y))
    }
    /// Intersect a ray with the plane.
    pub fn intersect_ray(&self, origin: DVec3, dir: DVec3) -> Option<DVec3> {
        let denom = dir.dot(self.normal);
        if denom.abs() < 1e-12 {
            return None;
        }
        let t = (self.origin - origin).dot(self.normal) / denom;
        Some(origin + dir * t)
    }
    /// Onshape's x for a planar face of normal `n` (evPlane, live 2256): by n's largest component (X on a tie, Z on a
    /// tie of Y and Z), a reference axis projected into the plane: +X facing mostly ±Z, else Z × that signed axis (+Y facing
    /// +X, -Y facing -X, -X facing +Y, +X facing -Y).
    pub fn face_x(n: DVec3) -> DVec3 {
        let a = n.abs();
        let axis = if a.x >= a.y && a.x >= a.z {
            DVec3::X * n.x.signum()
        } else if a.z >= a.y {
            DVec3::Z
        } else {
            DVec3::Y * n.y.signum()
        };
        let reference = if axis == DVec3::Z { DVec3::X } else { DVec3::Z.cross(axis) };
        let x = reference - n * reference.dot(n);
        if x.length() < 1e-9 { Self::face_x_1897(n) } else { x.normalize() }
    }
    /// The face x of studios saved before ScopeRule 15 (live 1897): +X on a face facing ±Z, else the world's +Z
    /// projected into the plane is y and x = y × n.
    pub fn face_x_1897(n: DVec3) -> DVec3 {
        let y = DVec3::Z - n * DVec3::Z.dot(n);
        if y.length() < 1e-9 { DVec3::X } else { y.normalize().cross(n) }
    }
    pub const TOP: PlaneFrame = PlaneFrame { origin: DVec3::ZERO, x: DVec3::X, y: DVec3::Y, normal: DVec3::Z };
    pub const FRONT: PlaneFrame = PlaneFrame { origin: DVec3::ZERO, x: DVec3::X, y: DVec3::Z, normal: DVec3::NEG_Y };
    pub const RIGHT: PlaneFrame = PlaneFrame { origin: DVec3::ZERO, x: DVec3::Y, y: DVec3::Z, normal: DVec3::X };
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct DimensionDisplay {
    pub constraint: u32,
    /// Anchor position for the label (world).
    pub label_pos: [f32; 3],
    pub text: String,
    /// Leader/extension line segments (world).
    pub lines: Vec<[[f32; 3]; 2]>,
    pub driven: bool,
    pub state: SketchEntityState,
}

#[derive(Clone, Debug)]
pub struct ConstraintGlyph {
    pub constraint: u32,
    pub kind: &'static str,
    pub position: [f32; 3],
    pub conflicting: bool,
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct SketchDisplay {
    pub feature: FeatureId,
    pub name: String,
    pub frame: PlaneFrame,
    /// How far its curves' points may leave them (m).
    #[serde(skip)]
    pub tolerance: f64,
    pub curves: Vec<SketchCurveDisplay>,
    pub points: Vec<SketchPointDisplay>,
    pub regions: Vec<SketchRegionDisplay>,
    pub dimensions: Vec<DimensionDisplay>,
    #[serde(skip)]
    pub glyphs: Vec<ConstraintGlyph>,
    pub hidden: bool,
    /// Its plane is a face of a sheet metal flat (live 2468): drawn in the flat view, not the main one.
    pub on_flat: bool,
    /// Its plane is a part's face (live behaviours "psui exited sketch dots and fill": at rest its regions unfilled).
    #[serde(default)]
    pub on_face: bool,
    /// Remaining degrees of freedom (0 = fully defined).
    pub dof: usize,
    /// Custom sketch appearance (linear RGBA) when not being edited.
    pub color: Option<[f32; 4]>,
    /// Inserted images in their boxes (world corners: lower-left,
    /// lower-right, upper-right, upper-left).
    pub images: Vec<SketchImageDisplay>,
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct SketchImageDisplay {
    pub id: u32,
    pub corners: [[f32; 3]; 4],
    /// PNG / JPEG / GIF / BMP bytes, base64 encoded.
    pub data_base64: std::sync::Arc<str>,
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct PlaneDisplay {
    pub reference: Reference,
    pub name: String,
    pub frame: PlaneFrame,
    pub half_width: f64,
    pub half_height: f64,
    /// The rectangle's centre in the frame (moved by dragging a corner).
    pub center: glam::DVec2,
    pub hidden: bool,
}

impl PlaneDisplay {
    /// A point of the shown rectangle: `u`, `v` in -1..1 across it.
    pub fn corner(&self, u: f64, v: f64) -> DVec3 {
        let f = &self.frame;
        f.origin + f.x * (self.center.x + u * self.half_width) + f.y * (self.center.y + v * self.half_height)
    }
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct ConnectorDisplay {
    pub reference: Reference,
    pub name: String,
    pub origin: DVec3,
    pub x: DVec3,
    pub z: DVec3,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum FeatureStatus {
    Ok,
    Info,
    Warning,
    Error,
    Suppressed,
    /// Below the rollback bar.
    RolledBack,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FeatureState {
    pub id: FeatureId,
    pub status: FeatureStatus,
    pub message: Option<String>,
    /// Sketch under-defined (blue in the list).
    pub underdefined: bool,
    /// Milliseconds spent regenerating this feature.
    pub time_ms: f32,
    /// Parameters at fault when it failed.
    pub faulty: Vec<String>,
    /// It failed on inputs refused before any operation ran (no input drawn as failing).
    #[serde(default)]
    pub invalid_input: bool,
    /// The list draws it failed though its status is a warning (live sm-rip-1118: a sheet metal model that can't be
    /// unfolded is a WARNING on the server, its geometry kept, but its row is red with the header's failures icon).
    #[serde(default)]
    pub drawn_failed: bool,
    /// Selections that no longer resolve (live: the row's tooltip adds
    /// "1 missing selection").
    pub missing: usize,
    /// Of them, the query fields' references (live: their chips read "Missing …", Clear missing references).
    #[serde(default)]
    pub missing_refs: Vec<Reference>,
    /// Values the feature computed for its read-only parameters (Onshape's
    /// `setFeatureComputedParameter`, e.g. a Hole's Up to next depth).
    pub computed: Vec<(String, ComputedValue)>,
    /// A Variable feature's name and the value it assigned: a later
    /// feature's dialog shows the value in scope at that feature
    /// (DIALOG-EXPR-SCOPE), not the end of the list's.
    pub variable: Option<(String, noshape_units::Quantity)>,
    /// Parts an Add / Remove / Intersect tool touched while its merge scope
    /// was empty: the dialog's default scope (live part-studio/234, qa5 BOOL4).
    pub touched: Vec<BodyId>,
    /// A failed feature's error geometry, drawn while its dialog is open:
    /// a Feature pattern's instances that couldn't be made (user's live
    /// shot 2026-10-23: red edges, dark red faces).
    pub error_mesh: Option<Arc<MeshBuffers>>,
    /// A failed feature's error entities that are parts of the result (a failed Shell's part): live highlights them in
    /// place (their own shading tinted error red, edges red), not as ghosts.
    #[serde(default)]
    pub error_parts: Vec<BodyId>,
    /// The inputs a failed feature blames (std's error entities): drawn error red while its dialog is open, its other
    /// selections orange (live errors-1123 extrude depth0, thicken th-cyl-in, chamfer too-big).
    #[serde(default)]
    pub error_refs: Vec<Reference>,
    /// Hole: parts behind its locations (against the hole direction), for
    /// the dialog's flip heuristic (hole.fs holeScopeFlipHeuristics).
    pub touched_behind: Vec<BodyId>,
    /// A feature's debug geometry (FeatureScript `addDebugEntities`), drawn
    /// while its dialog is open: Helix's start and end profiles.
    pub debug: DebugGeometry,
    /// A pattern's instance points while Skip instances is on (FeatureScript
    /// `TOGGLE_POINTS` manipulator): clicked to skip or keep an instance.
    pub toggle_points: Vec<TogglePoint>,
    /// The manipulators FeatureScript's `addManipulators` added (std's
    /// sheet metal features, custom features), by key: drawn while the
    /// feature is edited, a drag runs its "Manipulator Change Function".
    pub manipulators: Vec<(String, FeatureManipulator)>,
}

/// A manipulator of FeatureScript's `addManipulators` (std manipulator.fs),
/// lengths in metres, angles in radians.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum FeatureManipulator {
    /// `linearManipulator`: dragged along `direction` from `base`.
    /// `tangential`: std's TANGENTIAL style, a point on an edge (a ring with an arrowhead each way).
    Linear {
        base: DVec3,
        direction: DVec3,
        offset: f64,
        min: f64,
        max: f64,
        secondary: bool,
        #[serde(default)]
        tangential: bool,
        primary: Option<String>,
    },
    /// `angularManipulator`: turned about the axis from `rotation_origin`.
    Angular { axis_origin: DVec3, axis_direction: DVec3, rotation_origin: DVec3, angle: f64, min: f64, max: f64, secondary: bool, primary: Option<String> },
    /// `flipManipulator`: an arrow along `direction` (flipped: the other
    /// way, or `other_direction`), a click flips it.
    Flip { base: DVec3, direction: DVec3, flipped: bool, other_direction: Option<DVec3>, secondary: bool },
    /// `pointsManipulator`: points, one of them selected or none (std's -1).
    Points { points: Vec<DVec3>, index: Option<usize> },
    /// `togglePointsManipulator`: points, a click selects one or takes it out again.
    TogglePoints { points: Vec<DVec3>, selected: Vec<usize> },
    /// `triadManipulator` (LINEAR_3D): a triad at `base + offset`, dragged freely in 3D (Edit curve's control point).
    Triad { base: DVec3, offset: DVec3 },
}

/// One point of a `TOGGLE_POINTS` manipulator.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TogglePoint {
    pub pos: [f64; 3],
    /// The instance's indices along the first and second directions.
    pub index: (i64, i64),
    /// The seed's point: drawn, never toggled.
    pub seed: bool,
    /// Skipped.
    pub selected: bool,
}

/// Polylines and points in world coordinates (see [`FeatureState::debug`]).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DebugGeometry {
    pub lines: Vec<Vec<[f32; 3]>>,
    pub points: Vec<[f32; 3]>,
    /// FeatureScript debug entities in their `DebugColor` (sRGB): faces,
    /// edges and vertices.
    pub colored: Vec<ColoredDebug>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum ColoredDebug {
    Faces(Arc<MeshBuffers>, [u8; 3]),
    /// A failed feature's attempt (a Fillet's rounds that didn't fit, live errors-1123): lit, opaque faces among the
    /// model's, their edges in the same colour.
    Solid(Arc<MeshBuffers>, [u8; 3]),
    Line(Vec<[f32; 3]>, [u8; 3]),
    Point([f32; 3], [u8; 3]),
}

impl PartialEq for ColoredDebug {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Faces(a, ca), Self::Faces(b, cb)) | (Self::Solid(a, ca), Self::Solid(b, cb)) => Arc::ptr_eq(a, b) && ca == cb,
            (Self::Line(a, ca), Self::Line(b, cb)) => a == b && ca == cb,
            (Self::Point(a, ca), Self::Point(b, cb)) => a == b && ca == cb,
            _ => false,
        }
    }
}

/// A computed parameter value: a length (meters) or text such as "Multiple".
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum ComputedValue {
    Length(f64),
    Text(String),
}

impl FeatureState {
    /// The status the feature list draws.
    pub fn shown_status(&self) -> FeatureStatus {
        if self.drawn_failed { FeatureStatus::Error } else { self.status }
    }

    pub fn computed(&self, id: &str) -> Option<&ComputedValue> {
        self.computed.iter().find(|(k, _)| k == id).map(|(_, v)| v)
    }
}

#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct StudioDisplay {
    pub bodies: Vec<BodyDisplay>,
    /// The pieces cut off parts, each with the part it is of (it shows that part's name and appearance until it has its
    /// own).
    #[serde(default)]
    pub pieces: Vec<(BodyId, BodyId)>,
    pub sketches: Vec<SketchDisplay>,
    /// Sketches whose visibility follows their consumers, shown or hidden otherwise in the shown configuration than
    /// their stored state says (a consumer suppressed only in it): (sketch, hidden).
    #[serde(default)]
    pub configured_sketch_hidden: Vec<(FeatureId, bool)>,
    /// Sketches Derived features brought in: (the Derived feature, the
    /// sketch's feature id); the feature list shows them under the Derived row.
    pub derived_sketches: Vec<(FeatureId, FeatureId)>,
    pub planes: Vec<PlaneDisplay>,
    pub connectors: Vec<ConnectorDisplay>,
    /// Decals: images on faces (drawn by the scene).
    #[serde(skip)]
    pub decals: Vec<crate::regen::context::DecalRecord>,
    #[serde(skip)]
    pub features: Vec<FeatureState>,
    /// Origin visible.
    pub show_origin: bool,
    /// Total regeneration time.
    pub regen_ms: f32,
    /// Variables defined by the evaluated features (for expression entry).
    #[serde(skip)]
    pub variables: std::collections::BTreeMap<String, noshape_units::Quantity>,
    /// The shown Assembly context's bodies (translucent, pickable for
    /// references; not parts of this Part Studio, see `crate::in_context`).
    #[serde(skip)]
    pub context_bodies: Vec<BodyDisplay>,
    /// Their kernel bodies, for tools that take context geometry outside a
    /// feature's regeneration (sketch Use on a context face, qa5 CTX-USE).
    #[serde(skip)]
    pub context_shapes: Vec<Arc<crate::regen::context::Body>>,
    /// Bodies that are rigidly moved copies of one shape (pattern instances
    /// sharing a TShape, `Shape::partner_hash`): the renderer uploads the
    /// shared mesh once and draws each copy placed by its transform.
    #[serde(with = "in_order")]
    pub shared_meshes: std::collections::HashMap<BodyId, SharedMesh>,
    /// (a face's name, a feature that merged another face into it): its history besides its creator (live
    /// rv565-set-block s21: Extrude 2's face merged into Extrude 1's front face lights both).
    #[serde(default)]
    pub merged_faces: Vec<(crate::reference::TopoName, FeatureId)>,
    /// (a part, a later feature that changed it): lit with the part (live USER-FLOW-3 s286: Part 1 lights Boolean 1,
    /// the Union that added no face of its own).
    #[serde(default)]
    pub modified_bodies: Vec<(BodyId, FeatureId)>,
    /// (a face's name, a later feature that gave it another surface): lit with the face (live USER-FLOW-3 s387: a
    /// drafted face of Extrude 1 lights Draft 1 too).
    #[serde(default)]
    pub reshaped_faces: Vec<(crate::reference::TopoName, FeatureId)>,
}

/// The shared meshes written by their bodies' order, so the same display is always the same bytes.
mod in_order {
    use super::{BodyId, SharedMesh};
    use serde::{Deserialize as _, Deserializer, Serializer};
    use std::collections::HashMap;

    pub fn serialize<S: Serializer>(map: &HashMap<BodyId, SharedMesh>, s: S) -> Result<S::Ok, S::Error> {
        let mut pairs: Vec<_> = map.iter().collect();
        pairs.sort_unstable_by_key(|(id, _)| *id);
        s.collect_seq(pairs)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<HashMap<BodyId, SharedMesh>, D::Error> {
        Ok(Vec::<(BodyId, SharedMesh)>::deserialize(d)?.into_iter().collect())
    }
}

/// A body's mesh as a placed copy of one its pattern partners share.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct SharedMesh {
    /// The shape's mesh at its identity location (`Shape::unlocated`).
    pub mesh: Arc<MeshBuffers>,
    /// Its coarser levels ([`BodyDisplay::coarser`]), also unlocated.
    pub coarser: Vec<Arc<MeshBuffers>>,
    /// Placement: rigid 3x4 row-major matrix (`Shape::location`).
    pub transform: [f64; 12],
    /// The body's world mesh this stands for ([`BodyDisplay::mesh`]); a
    /// body whose mesh was replaced since is drawn from its own mesh.
    #[serde(skip)]
    pub world: Arc<MeshBuffers>,
}

impl SharedMesh {
    /// The shared mesh's stand-in for `body`, if it still is one.
    pub fn of<'a>(display: &'a StudioDisplay, body: &BodyDisplay) -> Option<&'a SharedMesh> {
        display.shared_meshes.get(&body.id).filter(|s| Arc::ptr_eq(&s.world, &body.mesh))
    }
}

impl MeshBuffers {
    /// This mesh placed by a rigid 3x4 row-major `transform`.
    pub fn transformed(&self, transform: &[f64; 12]) -> MeshBuffers {
        let m = transform;
        let point = |p: &[f32; 3]| -> [f32; 3] {
            let (x, y, z) = (p[0] as f64, p[1] as f64, p[2] as f64);
            std::array::from_fn(|r| (m[r * 4] * x + m[r * 4 + 1] * y + m[r * 4 + 2] * z + m[r * 4 + 3]) as f32)
        };
        let normal = |n: &[f32; 3]| -> [f32; 3] {
            let (x, y, z) = (n[0] as f64, n[1] as f64, n[2] as f64);
            std::array::from_fn(|r| (m[r * 4] * x + m[r * 4 + 1] * y + m[r * 4 + 2] * z) as f32)
        };
        MeshBuffers {
            positions: self.positions.iter().map(point).collect(),
            normals: self.normals.iter().map(normal).collect(),
            indices: self.indices.clone(),
            face_ranges: self.face_ranges.clone(),
            edges: self.edges.iter().map(|pl| pl.iter().map(point).collect()).collect(),
            vertices: self.vertices.iter().map(point).collect(),
            mesh_lines: self.mesh_lines.iter().map(point).collect(),
            proxy_memo: Default::default(),
            face_boxes_memo: Default::default(),
        }
    }
}

impl StudioDisplay {
    /// Display of an empty Part Studio: origin and the three default planes,
    /// 150 × 150 mm squares centred on the origin (Onshape, live "Zoom to fit
    /// (perf 10-23 22:40)"; a new Part Studio frames them at 0.615 of the
    /// viewport height, as measured live).
    pub fn defaults() -> Self {
        let half = 0.075;
        let mk = |p: crate::reference::DatumPlane, name: &str, frame| PlaneDisplay {
            reference: Reference::Plane(p),
            name: name.into(),
            frame,
            half_width: half,
            half_height: half,
            center: glam::DVec2::ZERO,
            hidden: false,
        };
        StudioDisplay {
            planes: vec![
                mk(crate::reference::DatumPlane::Top, "Top", PlaneFrame::TOP),
                mk(crate::reference::DatumPlane::Front, "Front", PlaneFrame::FRONT),
                mk(crate::reference::DatumPlane::Right, "Right", PlaneFrame::RIGHT),
            ],
            show_origin: true,
            ..Default::default()
        }
    }

    pub fn feature_state(&self, id: FeatureId) -> Option<&FeatureState> {
        self.features.iter().find(|f| f.id == id)
    }

    pub fn body(&self, id: &BodyId) -> Option<&BodyDisplay> {
        self.bodies.iter().find(|b| &b.id == id)
    }

    pub fn bounds(&self) -> Option<(DVec3, DVec3)> {
        let mut acc: Option<(DVec3, DVec3)> = None;
        for b in self.bodies.iter().filter(|b| !b.hidden) {
            if let Some((lo, hi)) = b.bounds {
                acc = Some(match acc {
                    None => (lo, hi),
                    Some((a, c)) => (a.min(lo), c.max(hi)),
                });
            }
        }
        acc
    }
}

/// Linear 0..1 to sRGB 0..255.
pub fn lin_to_srgb(c: f32) -> u8 {
    let c = c.clamp(0.0, 1.0);
    let s = if c <= 0.0031308 { c * 12.92 } else { 1.055 * c.powf(1.0 / 2.4) - 0.055 };
    (s * 255.0).round() as u8
}

/// Each face's own colour (linear RGBA, by face index): its face or feature appearance, else the colour a feature
/// gave it (an import's); none: the part's colour. `own` lists the studio's features: a feature's appearance also
/// covers the faces of the bodies it made that came from elsewhere (a Derived's, named after their source).
pub fn face_appearance_colors(body: &BodyDisplay, appearances: &[FaceAppearance], own: &HashSet<FeatureId>) -> Vec<Option<[f32; 4]>> {
    let mut out: Vec<Option<[f32; 4]>> = (0..body.face_refs.len().max(body.face_colors.len())).map(|fi| body.face_colors.get(fi).copied().flatten()).collect();
    for (fi, k) in face_appearances_of(body, appearances, own).into_iter().enumerate() {
        if let Some(a) = k.and_then(|k| appearances.get(k)) {
            out[fi] = Some(a.color);
        }
    }
    out
}

/// Per-vertex sRGB colours of `mesh` from its faces' own colours ([`face_appearance_colors`]), alpha 0 where the
/// part's colour shows; none when no face has one.
pub fn vertex_colors_of(mesh: &MeshBuffers, faces: &[Option<[f32; 4]>]) -> Option<Vec<[u8; 4]>> {
    let mut colors: Option<Vec<[u8; 4]>> = None;
    for (c, &(first, count)) in faces.iter().zip(&mesh.face_ranges) {
        let Some(c) = c else { continue };
        let c = [lin_to_srgb(c[0]), lin_to_srgb(c[1]), lin_to_srgb(c[2]), 255];
        let v = colors.get_or_insert_with(|| vec![[0; 4]; mesh.positions.len()]);
        for &i in mesh.indices.get(first as usize..(first + count) as usize).unwrap_or_default() {
            if let Some(slot) = v.get_mut(i as usize) {
                *slot = c;
            }
        }
    }
    colors
}

/// The face / feature appearance (index in `all`) each face of `body` shows (by face index): the last one covering
/// it; suppressed ones leave the part's colour (live 2292). `own` as for [`face_appearance_colors`].
pub fn face_appearances_of(body: &BodyDisplay, all: &[FaceAppearance], own: &HashSet<FeatureId>) -> Vec<Option<usize>> {
    let mut out = vec![None; body.face_refs.len()];
    for (k, a) in all.iter().enumerate().filter(|(_, a)| !a.suppressed) {
        for (fi, r) in body.face_refs.iter().enumerate() {
            let from = match r {
                Reference::Face(n) => lineage(n),
                _ => Vec::new(),
            };
            let of_feature = |f: FeatureId| r.depends_on() == Some(f) || from.iter().any(|m| m.creator() == Some(f)) || (body.id.feature == f && r.depends_on().is_none_or(|d| !own.contains(&d)));
            // A face appearance's "Faces or features" may hold features: their faces (live ap467-feature-colour).
            let hit = match &a.target {
                AppearanceTarget::Faces(faces) => {
                    faces.contains(r) || faces.iter().any(|f| match f {
                        Reference::Face(m) => from.contains(&m),
                        Reference::Feature(f) => of_feature(*f),
                        _ => false,
                    })
                }
                AppearanceTarget::Feature(f) => of_feature(*f),
            };
            if hit {
                out[fi] = Some(k);
            }
        }
    }
    out
}

/// The faces a face stands for: the faces it was split from and those a pattern, mirror or transform copied it from
/// (live appearance-1123 Q5: split pieces and copies keep their source's face and feature appearances).
fn lineage(n: &TopoName) -> Vec<&TopoName> {
    let mut out = Vec::new();
    let mut todo = vec![n];
    while let Some(n) = todo.pop() {
        out.push(n);
        match n {
            TopoName::Split { parent, .. } => todo.push(parent),
            TopoName::Face { role: Role::Copy { of, .. }, .. } => todo.push(of),
            _ => {}
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The same display is the same bytes, whatever order its map of shared meshes happens to hold them in: what an
    /// update kept is taken only if it reads back as it was written.
    #[test]
    fn a_display_with_shared_meshes_is_always_written_alike() {
        let feature = crate::reference::FeatureId(7);
        let display = || StudioDisplay {
            shared_meshes: (0..60)
                .map(|index| {
                    let transform = [f64::from(index); 12];
                    (BodyId { feature, index }, SharedMesh { mesh: Arc::default(), coarser: Vec::new(), transform, world: Arc::default() })
                })
                .collect(),
            ..Default::default()
        };
        let written = serde_json::to_string(&display()).unwrap();
        for _ in 0..5 {
            assert_eq!(serde_json::to_string(&display()).unwrap(), written);
        }
        let read: StudioDisplay = serde_json::from_str(&written).unwrap();
        assert_eq!(read.shared_meshes.len(), 60);
        assert!(read.shared_meshes.iter().all(|(id, shared)| shared.transform[0] == f64::from(id.index)));
    }

    /// A 10 × 10 plate's top as 100 × 100 squares (20 000 triangles) and its x = 0 side as one quad, the shared
    /// edge in 100 segments: clustered on 20 cells along the diagonal, the top keeps its area and normal in far fewer
    /// triangles, the side its two, and both faces and the edge keep their places.
    #[test]
    fn a_dense_face_clusters_to_few_triangles_and_keeps_its_place() {
        let n = 100usize;
        let mut m = MeshBuffers::default();
        for j in 0..=n {
            for i in 0..=n {
                m.positions.push([i as f32 * 0.1, j as f32 * 0.1, 0.0]);
                m.normals.push([0.0, 0.0, 1.0]);
            }
        }
        let at = |i: usize, j: usize| (j * (n + 1) + i) as u32;
        for j in 0..n {
            for i in 0..n {
                m.indices.extend([at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j), at(i + 1, j + 1), at(i, j + 1)]);
            }
        }
        m.face_ranges.push((0, m.indices.len() as u32));
        let base = m.positions.len() as u32;
        m.positions.extend([[0.0, 0.0, 0.0], [0.0, 10.0, 0.0], [0.0, 10.0, -1.0], [0.0, 0.0, -1.0]]);
        m.normals.extend([[-1.0, 0.0, 0.0]; 4]);
        let start = m.indices.len() as u32;
        m.indices.extend([base, base + 1, base + 2, base, base + 2, base + 3]);
        m.face_ranges.push((start, 6));
        m.edges.push((0..=n).map(|j| [0.0, j as f32 * 0.1, 0.0]).collect());
        m.vertices = vec![[0.0, 0.0, 0.0], [0.0, 10.0, 0.0]];
        let c = m.clustered(20.0);
        let tris = |f: usize| c.face_ranges[f].1 / 3;
        assert_eq!(c.face_ranges.len(), 2, "both faces keep their place");
        assert!(tris(0) > 0 && tris(0) < 2_000, "the top in {} triangles", tris(0));
        assert_eq!(tris(1), 2, "the side keeps its quad");
        let area: f32 = c.indices[..c.face_ranges[0].1 as usize]
            .chunks(3)
            .map(|t| {
                let p = |k: usize| glam::Vec3::from(c.positions[t[k] as usize]);
                (p(1) - p(0)).cross(p(2) - p(0)).length() * 0.5
            })
            .sum();
        // (Its rim moves in by up to half a cell, 0.35 here: cells' means lie inside.)
        assert!(area > 85.0 && area <= 100.0 + 1e-3, "the top's area {area}");
        let top: Vec<u32> = c.indices[..c.face_ranges[0].1 as usize].to_vec();
        assert!(top.iter().all(|&v| c.normals[v as usize][2] > 0.999), "the top still faces +z");
        assert_eq!(c.edges.len(), 1);
        assert!(c.edges[0].len() >= 2 && c.edges[0].len() < 40, "the edge in {} points", c.edges[0].len());
        assert_eq!(c.vertices, m.vertices);
        // On 200 cells its 0.1 squares are larger than a cell: no proxy. A 400 × 400 grid's (0.025 squares) has one.
        assert!(m.proxy().is_none(), "no proxy where clustering halves nothing");
        let mut dense = MeshBuffers::default();
        let k = 400usize;
        for j in 0..=k {
            for i in 0..=k {
                dense.positions.push([i as f32 * 0.025, j as f32 * 0.025, 0.0]);
                dense.normals.push([0.0, 0.0, 1.0]);
            }
        }
        let at = |i: usize, j: usize| (j * (k + 1) + i) as u32;
        for j in 0..k {
            for i in 0..k {
                dense.indices.extend([at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j), at(i + 1, j + 1), at(i, j + 1)]);
            }
        }
        dense.face_ranges.push((0, dense.indices.len() as u32));
        let p = dense.proxy().expect("a 320 000-triangle grid has a proxy");
        assert!(p.indices.len() * 2 <= dense.indices.len() && Arc::ptr_eq(&p, &dense.proxy().unwrap()), "{} of {}", p.indices.len() / 3, dense.indices.len() / 3);
    }

    /// Two quads sharing the edge x = 0: flat (tangent) or folded (sharp).
    fn two_faces(fold: bool) -> MeshBuffers {
        let n2: [f32; 3] = if fold { [1.0, 0.0, 0.0] } else { [0.0, 0.0, 1.0] };
        let p2 = |y: f32| if fold { [0.0, y, -1.0] } else { [1.0, y, 0.0] };
        MeshBuffers {
            positions: vec![[-1.0, 0.0, 0.0], [0.0, 0.0, 0.0], [0.0, 1.0, 0.0], [-1.0, 1.0, 0.0], [0.0, 0.0, 0.0], p2(0.0), p2(1.0), [0.0, 1.0, 0.0]],
            normals: vec![[0.0, 0.0, 1.0], [0.0, 0.0, 1.0], [0.0, 0.0, 1.0], [0.0, 0.0, 1.0], n2, n2, n2, n2],
            indices: vec![0, 1, 2, 0, 2, 3, 4, 5, 6, 4, 6, 7],
            face_ranges: vec![(0, 6), (6, 6)],
            edges: vec![vec![[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]], vec![[-1.0, 0.0, 0.0], [-1.0, 1.0, 0.0]]],
            vertices: vec![],
            mesh_lines: vec![],
            proxy_memo: Default::default(),
            face_boxes_memo: Default::default(),
        }
    }

    #[test]
    fn a_box_for_each_face() {
        let mut m = two_faces(true);
        m.face_ranges.push((12, 0));
        let boxes = m.face_boxes();
        assert_eq!(boxes[0], (DVec3::new(-1.0, 0.0, 0.0), DVec3::new(0.0, 1.0, 0.0)));
        assert_eq!(boxes[1], (DVec3::new(0.0, 0.0, -1.0), DVec3::new(0.0, 1.0, 0.0)));
        assert!(boxes.len() == 3 && boxes[2].0.x > boxes[2].1.x, "the face without triangles: {:?}", boxes[2]);
    }

    #[test]
    fn tangent_edges_from_the_mesh() {
        assert_eq!(two_faces(false).smooth_edges(), vec![true, false]);
        assert_eq!(two_faces(true).smooth_edges(), vec![false, false]);
    }

    #[test]
    fn edges_of_a_face() {
        let m = two_faces(false);
        assert_eq!(m.face_edges(0), vec![0, 1]);
        assert_eq!(m.face_edges(1), vec![0]);
        assert!(m.face_edges(5).is_empty());
    }
}
