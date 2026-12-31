//! Raw `cxx` bridge to the C++ OCCT wrapper in `cpp/`.
//!
//! Every C++ function returns `Result`, so cxx wraps it in a try/catch that
//! converts any C++ exception into `Err(cxx::Exception)`. The safe API in the
//! rest of the crate maps those into [`crate::KernelError`].
//!
//! Shape-type codes are `TopAbs_ShapeEnum` values (0 = Compound ... 7 = Vertex).

#[allow(clippy::too_many_arguments, clippy::module_inception)]
#[cxx::bridge(namespace = "noshape")]
pub(crate) mod ffi {
    /// 3D point / vector.
    #[derive(Debug, Clone, Copy, Default, PartialEq)]
    struct P3 {
        x: f64,
        y: f64,
        z: f64,
    }

    /// Plane / axis system: origin, X direction, normal (Z).
    #[derive(Debug, Clone, Copy)]
    struct PlaneF {
        origin: P3,
        xdir: P3,
        normal: P3,
    }

    #[derive(Debug, Clone, Copy)]
    struct PlaneQ {
        found: bool,
        plane: PlaneF,
    }

    /// One history record (see `crate::history`).
    #[derive(Debug, Clone, Copy)]
    struct HistRec {
        arg: u32,
        in_kind: u8,
        in_index: u32,
        relation: u8,
        out_kind: u8,
        out_index: u32,
    }

    struct OpOut {
        shape: UniquePtr<OcShape>,
        history: Vec<HistRec>,
    }

    /// A part with faces merged: each of its faces' index after (the input's face order).
    struct MergedFaces {
        shape: UniquePtr<OcShape>,
        face_map: Vec<u32>,
    }

    /// A shape split into its connected pieces: each input face's piece and index in it (the input's face order), and
    /// each piece's solid (the input's solid order).
    struct ShapePieces {
        shapes: UniquePtr<OcShapeList>,
        face_piece: Vec<u32>,
        face_index: Vec<u32>,
        piece_solid: Vec<u32>,
    }

    /// Surface description. kind: 0 plane, 1 cylinder, 2 cone, 3 sphere,
    /// 4 torus, 5 bezier, 6 bspline, 7 revolution, 8 extrusion, 9 offset, 10 other.
    #[derive(Debug, Clone, Copy)]
    struct SurfaceInfo {
        kind: u8,
        origin: P3,
        axis: P3,
        xdir: P3,
        r1: f64,
        r2: f64,
        angle: f64,
        u_degree: i32,
        v_degree: i32,
        nb_u_poles: i32,
        nb_v_poles: i32,
        u_periodic: bool,
        v_periodic: bool,
        rational: bool,
        reversed: bool,
    }

    /// Curve description. kind: 0 line, 1 circle, 2 ellipse, 3 hyperbola,
    /// 4 parabola, 5 bezier, 6 bspline, 7 offset, 8 other.
    #[derive(Debug, Clone, Copy)]
    struct CurveInfo {
        kind: u8,
        origin: P3,
        axis: P3,
        xdir: P3,
        r1: f64,
        r2: f64,
        degree: i32,
        nb_poles: i32,
        rational: bool,
        periodic: bool,
        closed: bool,
        degenerated: bool,
        first: f64,
        last: f64,
        start: P3,
        end: P3,
        length: f64,
    }

    /// B-spline data of an edge curve (poles flattened xyz; `weights` empty
    /// when non-rational).
    #[derive(Debug, Clone)]
    struct BSplineF {
        poles: Vec<f64>,
        weights: Vec<f64>,
        knots: Vec<f64>,
        mults: Vec<i32>,
        degree: i32,
        periodic: bool,
    }

    /// A B-spline surface as FeatureScript's BSplineSurface gives it: poles
    /// `nu` rows (u) by `nv` columns (v), flattened xyz row by row; `weights`
    /// empty when non-rational; full knot vectors (repeats written out); a
    /// periodic direction with its `degree` overlapping rows/columns.
    #[derive(Debug, Clone)]
    struct BSplineSurfF {
        poles: Vec<f64>,
        weights: Vec<f64>,
        nu: u32,
        nv: u32,
        u_knots: Vec<f64>,
        v_knots: Vec<f64>,
        u_degree: i32,
        v_degree: i32,
        u_periodic: bool,
        v_periodic: bool,
    }

    /// One component of a native assembly (flattened tree; `parent` -1 =
    /// top level), transform row-vector 4x4 as the file stores it.
    #[derive(Debug, Clone)]
    struct AsmNodeF {
        parent: i32,
        name: String,
        file: String,
        configuration: String,
        config_id: i32,
        number: i32,
        transform: Vec<f64>,
        suppressed: bool,
        hidden: bool,
        exclude_bom: bool,
        assembly: bool,
    }

    /// A 2D B-spline curve (FeatureScript's BSplineCurve of dimension 2):
    /// poles flattened xy, `weights` empty when non-rational, full knot
    /// vector, overlapping poles when periodic.
    #[derive(Debug, Clone)]
    struct BSpline2dF {
        poles: Vec<f64>,
        weights: Vec<f64>,
        knots: Vec<f64>,
        degree: i32,
        periodic: bool,
    }

    /// 2D sketch segment. kind: 0 line (p0..p3 = ax ay bx by),
    /// 1 circular arc (cx cy r a0 a1), 2 full circle (cx cy r),
    /// 3 elliptic arc (cx cy rmaj rmin rot a0 a1), 4 full ellipse (cx cy rmaj rmin rot),
    /// 5 bspline (poles/weights/knots/mults/degree/periodic), 6 arc through 3 points
    /// (ax ay mx my bx by), 7 interpolated spline through `poles` points.
    #[derive(Debug, Clone)]
    struct Seg2d {
        kind: u8,
        p: [f64; 8],
        poles: Vec<f64>,
        weights: Vec<f64>,
        knots: Vec<f64>,
        mults: Vec<i32>,
        degree: i32,
        periodic: bool,
    }

    #[derive(Debug, Clone, Copy)]
    struct MeshCounts {
        nodes: usize,
        indices: usize,
        faces: usize,
        edge_points: usize,
        edges: usize,
        vertices: usize,
        /// Planar faces the kernel's triangulation gave to BRepMesh's.
        planar_fallbacks: usize,
        /// Faces noshape's own mesher meshed (crates/brep `mesh`).
        rust_faces: usize,
    }

    #[derive(Debug, Clone, Copy)]
    struct PropsF {
        mass: f64,
        center: P3,
        inertia: [f64; 9],
    }

    #[derive(Debug, Clone, Copy)]
    struct DistanceF {
        distance: f64,
        p1: P3,
        p2: P3,
        count: i32,
    }

    #[derive(Debug, Clone, Copy)]
    struct ProjPoint {
        point: P3,
        u: f64,
        v: f64,
        distance: f64,
    }

    /// Compressed sparse rows: row i = values[offsets[i]..offsets[i+1]].
    struct Csr {
        offsets: Vec<u32>,
        values: Vec<u32>,
    }

    struct HlrEdgeF {
        visible: bool,
        kind: u8,
        source: i32,
        start: u32,
        count: u32,
    }

    struct HlrOut {
        edges: Vec<HlrEdgeF>,
        points: Vec<f64>,
        /// Hidden exactly (not on the triangulation: polygonal asked, or past the exact pass's work bound).
        exact: bool,
    }

    /// A placed part instance of a .pvz product tree: the part (index into
    /// read_pvz_parts), the instance name, the tree's root name, and the
    /// placement (row-major 3x4, metres).
    struct PvzInstance {
        part: u32,
        name: String,
        root: String,
        transform: Vec<f64>,
    }

    struct StepImport {
        shapes: UniquePtr<OcShapeList>,
        names: Vec<String>,
        colors: Vec<f32>,
        has_color: Vec<bool>,
        /// Opacity per shape (1 = opaque; may be empty).
        opacity: Vec<f32>,
        /// Face colours: (shape index, face index, sRGB) per entry.
        face_part: Vec<u32>,
        face_index: Vec<u32>,
        face_colors: Vec<f32>,
        /// Names the file gives a shape's solids (STEP's MANIFOLD_SOLID_BREP): (shape index, solid index, name, the
        /// file's body it came from: two solids of one body are its pieces).
        solid_part: Vec<u32>,
        solid_index: Vec<u32>,
        solid_names: Vec<String>,
        solid_body: Vec<u32>,
        /// Colours the file gives a shape's solids (STEP: a MANIFOLD_SOLID_BREP's or its shell's style): (shape
        /// index, solid index, sRGB) per entry; each is its part's colour.
        solid_color_part: Vec<u32>,
        solid_color_index: Vec<u32>,
        solid_colors: Vec<f32>,
    }

    /// A STEP assembly: its distinct parts (own coordinates, OCCT mm) and
    /// the placed leaf instances (`PvzInstance` layout, metres); no
    /// instances when the file's root is not one assembly.
    struct StepTree {
        root: String,
        parts: StepImport,
        instances: Vec<PvzInstance>,
        /// Subassembly definitions' names (live request 1742: each its own
        /// Assembly), and the direct children of the root (`owner` -1) and of
        /// each definition (from its first occurrence).
        sub_names: Vec<String>,
        nest: Vec<StepChild>,
    }

    /// A direct child in a STEP assembly tree: a part (`part` ≥ 0) or a
    /// subassembly (`sub` ≥ 0), placed in its owner (row-major 3 x 4,
    /// metres).
    struct StepChild {
        owner: i32,
        part: i32,
        sub: i32,
        name: String,
        transform: Vec<f64>,
    }

    #[derive(Debug, Clone, Copy)]
    struct BoolOpts {
        fuzzy: f64,
        /// 0 off, 1 shift, 2 full, 3 shift checked by volume (else off)
        glue: u8,
        unify: bool,
        parallel: bool,
        obb: bool,
        /// at the working scale (the kernel's unit, e.g. mm), as op_boolean's cuts by many tools
        scaled: bool,
        /// the tools touch one another on the target: never one tool at a time
        tools_touch: bool,
    }

    #[derive(Debug, Clone, Copy)]
    struct SweepOpts {
        /// 0 corrected frenet, 1 frenet, 2 fixed (trihedron from `dir`/`xdir`),
        /// 3 constant binormal (`dir`), 4 auxiliary spine (aux shape), 5 discrete,
        /// 6 spine support surface (aux shape)
        mode: u8,
        dir: P3,
        xdir: P3,
        make_solid: bool,
        /// 0 modified, 1 transformed, 2 round corner
        transition: u8,
        scale_end: f64,
        with_contact: bool,
        with_correction: bool,
        /// Total twist of the profile about the path (radians, right-handed about
        /// the path direction), spread evenly along its length; 0 = none.
        twist: f64,
    }

    /// Developable surface for wrap / unwrap (see `crate::surfacing`).
    /// kind: 0 plane, 1 cylinder, 2 cone.
    #[derive(Debug, Clone, Copy)]
    struct DevSurf {
        kind: u8,
        origin: P3,
        axis: P3,
        xdir: P3,
        radius: f64,
        half_angle: f64,
        ref_angle: f64,
    }

    /// A body for noshape's own Boolean (crates/brep; `brep_bridge`): flat arrays.
    #[derive(Default)]
    struct BrepBody {
        /// x, y, z per vertex.
        vertices: Vec<f64>,
        /// Per vertex and per edge, its tolerance (an input's; empty in a result).
        vertex_tol: Vec<f64>,
        edge_tol: Vec<f64>,
        /// Per face, its tolerance (an input's; empty in a result).
        face_tol: Vec<f64>,
        /// Edges inside faces (INTERNAL there): (face, edge) pairs.
        face_inner_edges: Vec<u32>,
        /// Start and end vertex per edge.
        edges: Vec<u32>,
        /// Per edge: kind (0 line, 1 circle, 2 none: a cone's apex, 3 an ellipse, 4 a hyperbola: only in a
        /// Boolean's result), centre, normal, x direction, radius (an ellipse's major radius) (11 numbers); kind 5 a
        /// NURBS curve: where it starts in `nurbs`, the edge's start and end parameters.
        curves: Vec<f64>,
        /// Per face: kind (0 plane, 1 cylinder, 2 cone), origin, normal or axis, x direction, radius, a cone's
        /// half-angle (12 numbers); kind 3 a NURBS surface: where it starts in `nurbs`.
        surfaces: Vec<f64>,
        /// Per face: the outward normal is minus the plane's.
        reversed: Vec<bool>,
        /// Per face, its first loop (faces + 1 entries); per loop, its first use (loops + 1).
        face_loops: Vec<u32>,
        loop_uses: Vec<u32>,
        /// Edge × 2 + reversed.
        uses: Vec<u32>,
        /// Per solid, its first shell (solids + 1; the outer one first, then its voids); per shell, its first
        /// face (shells + 1); the shells' faces.
        solid_shells: Vec<u32>,
        shell_faces: Vec<u32>,
        faces_of_shells: Vec<u32>,
        /// The NURBS curves (edge kind 5: where it starts here, the edge's start and end parameters) and surfaces
        /// (face kind 3: where it starts) refer to, back to back: a curve as 0, dimension, degree, knot count, pole
        /// count, rational, knots, poles (x, y, z each), weights; a surface as 1, degrees, knot counts, pole counts,
        /// rational, knots (u, v), poles (row by row, u first), weights.
        nurbs: Vec<f64>,
        /// Per curve of an edge on a NURBS face: face, edge, a seam's other curve (0 / 1), where its NURBS starts,
        /// the edge's start and end parameters on it (6 numbers).
        pcurves: Vec<f64>,
        /// Per edge, an ellipse's minor radius (an argument's ellipse, kind 3; 0 for others; may be empty).
        ellipse_minor: Vec<f64>,
    }

    /// noshape's own Boolean's result: the body, its entities' origins (kind 0 the input itself, 1 a piece
    /// of it, 2 new; arg; index: three per entity), the history (kind, arg, index, relation, output kind,
    /// output: six per record; kinds 0 solid, 1 face, 2 edge, 3 vertex; relations 0 modified, 1 generated,
    /// 2 deleted).
    #[derive(Default)]
    struct BrepResult {
        body: BrepBody,
        vertex_origin: Vec<u32>,
        edge_origin: Vec<u32>,
        face_origin: Vec<u32>,
        solid_origin: Vec<u32>,
        /// Per face on a cylinder, where its angles start (it lies within this and 2π more).
        face_u0: Vec<f64>,
        /// Per edge, an ellipse's minor radius and the arguments' faces it is the section of (arg, face, arg,
        /// face); zeros for other edges.
        ellipse_minor: Vec<f64>,
        ellipse_faces: Vec<u32>,
        /// Per edge, the section (`brep_occt_sections`' id) it is a piece of; u32::MAX: none.
        edge_section: Vec<u32>,
        /// Per face, 1 where its last loop is the edges inside it (OCCT's INTERNAL edges), not a boundary.
        face_inner: Vec<u8>,
        history: Vec<u32>,
    }

    /// OCCT's sections of two faces for noshape's own Boolean (a free-form face's): per curve its id, its
    /// parameter range, where its NURBS and its curves on the two faces (in the order asked) start in `nurbs`, its
    /// tolerance (7 numbers; NURBS as in `BrepBody::nurbs`).
    #[derive(Default)]
    struct BrepSections {
        curves: Vec<f64>,
        nurbs: Vec<f64>,
    }

    /// noshape's display mesher's result: per face meshed (`face_ok`) its nodes, normals and triangles (from
    /// `face_nodes` / `face_tris`, faces + 1 entries; nodes face-local in `tris`); per use of a meshed face (in
    /// order) its node count and nodes from the edge's start; per edge (edges + 1) its first node parameter.
    #[derive(Default)]
    struct MeshOut {
        face_ok: Vec<u8>,
        face_nodes: Vec<u32>,
        face_tris: Vec<u32>,
        nodes: Vec<f64>,
        normals: Vec<f64>,
        tris: Vec<u32>,
        use_nodes: Vec<u32>,
        edge_params: Vec<u32>,
        params: Vec<f64>,
    }

    extern "Rust" {
        /// noshape's own display mesher (crates/brep `mesh`) on the faces it takes: false when the input is
        /// malformed. The body's faces in flat arrays (cpp/mesh_rust.cpp): x, y, z per vertex; start and end vertex per
        /// edge; per edge kind (0 line, 1 circle, 2 a degenerate one (an apex), else not meshed here), centre, normal, x direction, radius,
        /// its start and end parameters (13 numbers); per face kind (0 plane, 1 cylinder, 2 cone, 3 torus, 4 sphere, else not
        /// meshed here) and its geometry (13 numbers); per face its first loop (faces + 1), per loop its first
        /// use (loops + 1), edge × 2 + reversed per use; per use its curve on a B-spline face (its place in `nurbs`,
        /// negative: none); the display's deflections.
        #[allow(clippy::too_many_arguments)]
        fn brep_mesh(vertices: &[f64], edges: &[u32], curves: &[f64], surfaces: &[f64], nurbs: &[f64], face_loops: &[u32], loop_uses: &[u32], uses: &[u32], pcurves: &[f64], linear: f64, angular: f64, out: &mut MeshOut) -> bool;
        /// The same for an export (`rust_mesh_faces_closed`): `edges` three numbers each (with the first edge of its shape),
        /// `must` the faces it has to take.
        #[allow(clippy::too_many_arguments)]
        fn brep_mesh_closed(vertices: &[f64], edges: &[u32], curves: &[f64], surfaces: &[f64], nurbs: &[f64], face_loops: &[u32], loop_uses: &[u32], uses: &[u32], pcurves: &[f64], linear: f64, angular: f64, must: &[u32], out: &mut MeshOut) -> bool;
        /// Whether this thread meshes with it (`set_rust_mesh`).
        fn brep_mesh_on() -> bool;
        /// noshape's own Boolean (op 0 fuse, 1 cut, 2 common) of `args` (the object first): false when it
        /// declines (`last_rust_decline` says why).
        /// `touching_only`: declines unless the arguments only touch (a pattern's checked glue).
        /// `scaled_inputs`: OCCT's path would cut scaled copies (its history: the object's entities all Modified).
        /// `flags`: 1 touching only, 2 scaled inputs, 4 one band, 8 touching only or else plain (going on as the plain
        /// Boolean where they overlap), 16 keep its own sections for the next Boolean of the same arguments, 32 take
        /// those of the last. `shared`: (kind, argument, index, the first argument's argument, index).
        fn brep_boolean(op: u8, args: &[BrepBody], shared: &[u32], tol: f64, fuzzy: f64, flags: u8, out: &mut BrepResult) -> bool;
        /// Notes why the C++ side declined (for `last_rust_decline`).
        fn brep_blend(body: &BrepBody, spec: &[f64], tol: f64, out: &mut BrepResult) -> bool;
        fn brep_blend_enabled() -> bool;
        /// [`crate::legacy_topology`].
        fn legacy_topology() -> bool;
        /// [`crate::legacy_blend_finish`].
        fn legacy_blend_finish() -> bool;
        /// [`crate::legacy_rim_seams`].
        fn legacy_rim_seams() -> bool;
        /// [`crate::legacy_blend_pairs`].
        fn legacy_blend_pairs() -> bool;
        /// [`crate::legacy_import_analytic`].
        fn legacy_import_analytic() -> bool;
        /// [`crate::legacy_loft_path_seams`].
        fn legacy_loft_path_seams() -> bool;
        fn brep_decline(reason: &str);
        /// Why this thread's last call of noshape's own Boolean declined ("" when it didn't).
        fn brep_last_decline() -> String;
        /// Whether op_boolean tries it ([`crate::set_rust_boolean`], else on unless NOSHAPE_BOOL_RUST=0).
        fn brep_enabled() -> bool;
        /// This thread's Boolean and blend switches and Part Studio settings, packed (brep_bridge's), for OCCT's pool's
        /// workers (boolean.cpp's noshape_pool_capture).
        fn brep_thread_settings() -> u32;
        /// Sets them on a worker; returns its own before.
        fn set_brep_thread_settings(s: u32) -> u32;
        /// Whether a decline fails the Boolean ([`crate::set_rust_boolean_only`]).
        fn brep_strict() -> bool;
        /// Whether this thread's Booleans are a Shell's slab Boolean's ([`crate::set_boolean_slab`]).
        fn brep_slab() -> bool;
        /// Whether this thread's OCCT fuses run at once, not as a tree ([`crate::set_boolean_no_tree`]).
        fn brep_no_tree() -> bool;
        /// Whether a decline fails the Boolean for the whole process, OCCT's Boolean never run after it
        /// (NOSHAPE_BOOL_FALLBACK=0; the end state once noshape's takes every case).
        fn brep_no_fallback() -> bool;
        /// Whether Booleans are recorded (NOSHAPE_RECORD_BOOLEANS).
        fn brep_recording() -> bool;
        /// Records a Boolean the kernel made outside op_boolean (quick_boolean, rust_boolean.cpp).
        fn brep_record_direct(op: u8, objects: &OcShapeList, tools: &OcShapeList, out: OpOut, parallel: bool, ms: f64, path: &str);
    }

    unsafe extern "C++" {
        include!("noshape-kernel/cpp/noshape_occt.hpp");

        type OcShape;
        type OcShapeList;
        type OcMesh;

        // ---- shapes & lists
        fn shape_null() -> Result<UniquePtr<OcShape>>;
        fn shape_clone(s: &OcShape) -> Result<UniquePtr<OcShape>>;
        fn shape_type(s: &OcShape) -> Result<u8>;
        fn shape_is_null(s: &OcShape) -> Result<bool>;
        fn shape_orientation(s: &OcShape) -> Result<u8>;
        fn edge_orientation_in(face: &OcShape, edge: &OcShape) -> Result<u8>;
        fn shape_oriented(s: &OcShape, orientation: u8) -> Result<UniquePtr<OcShape>>;
        fn shape_hash(s: &OcShape) -> Result<u64>;
        fn shape_is_same(a: &OcShape, b: &OcShape) -> Result<bool>;
        fn shape_inside_out(s: &OcShape) -> Result<bool>;
        fn shape_open_edges(s: &OcShape) -> Result<usize>;
        fn solid_has_open_edge(s: &OcShape) -> Result<bool>;
        fn shape_is_equal(a: &OcShape, b: &OcShape) -> Result<bool>;
        fn shape_is_partner(a: &OcShape, b: &OcShape) -> Result<bool>;
        fn shape_partner_hash(s: &OcShape) -> Result<u64>;
        fn shape_location(s: &OcShape) -> Result<Vec<f64>>;
        fn shape_unlocated(s: &OcShape) -> Result<UniquePtr<OcShape>>;
        fn shape_place(s: &OcShape) -> Result<UniquePtr<OcShape>>;
        fn shape_at_place(s: &OcShape, place: &OcShape) -> Result<UniquePtr<OcShape>>;
        fn shape_unplaced(s: &OcShape) -> Result<UniquePtr<OcShape>>;
        fn op_frame_cylinders_at(s: &OcShape, origin: P3, axis: P3) -> Result<UniquePtr<OcShape>>;
        fn op_divide_closed(s: &OcShape) -> Result<OpOut>;
        fn sub_count(s: &OcShape, kind: u8) -> Result<u32>;
        fn mark_kept_edges(s: &OcShape, along: &OcShapeList, tol: f64, edge: bool, ends: bool) -> Result<u32>;
        fn sub_shape(s: &OcShape, kind: u8, index: u32) -> Result<UniquePtr<OcShape>>;
        fn sub_shapes(s: &OcShape, kind: u8) -> Result<UniquePtr<OcShapeList>>;
        fn index_of(s: &OcShape, sub: &OcShape, kind: u8) -> Result<i64>;
        fn ancestor_map(s: &OcShape, kind: u8, ancestor_kind: u8) -> Result<Csr>;
        fn adjacent_faces(s: &OcShape, face_index: u32) -> Result<Vec<u32>>;
        fn faces_may_share_surface(s: &OcShape, faces: &[u32]) -> Result<bool>;
        fn shown_topology(s: &OcShape) -> Result<Vec<u8>>;
        fn edge_joins(s: &OcShape) -> Result<Vec<u32>>;
        fn face_joins(s: &OcShape) -> Result<Vec<u32>>;
        fn children(s: &OcShape) -> Result<UniquePtr<OcShapeList>>;
        fn make_compound(l: &OcShapeList) -> Result<UniquePtr<OcShape>>;
        fn make_shell(l: &OcShapeList) -> Result<UniquePtr<OcShape>>;
        fn list_new() -> Result<UniquePtr<OcShapeList>>;
        fn list_push(l: Pin<&mut OcShapeList>, s: &OcShape) -> Result<()>;
        fn list_len(l: &OcShapeList) -> Result<usize>;
        fn list_get(l: &OcShapeList, i: usize) -> Result<UniquePtr<OcShape>>;
        fn is_valid(s: &OcShape) -> Result<bool>;
        fn is_valid_on_pool(s: &OcShape) -> Result<bool>;
        fn faces_valid(s: &OcShape, faces: &[u32]) -> Result<bool>;
        fn self_intersects(s: &OcShape) -> Result<bool>;
        fn fix_shape(s: &OcShape, tolerance: f64) -> Result<UniquePtr<OcShape>>;
        fn tighten_tolerances(s: &OcShape, tolerance: f64) -> Result<UniquePtr<OcShape>>;
        fn elementary_surfaces(s: &OcShape) -> Result<UniquePtr<OcShape>>;
        fn shape_seam_pieces_joined(s: &OcShape) -> Result<UniquePtr<OcShape>>;
        fn orient_faces_consistently(s: &OcShape) -> Result<UniquePtr<OcShape>>;
        fn connected_pieces(s: &OcShape) -> Result<ShapePieces>;
        fn dump_shape(s: &OcShape) -> Result<String>;

        // ---- geometry
        fn surface_info(face: &OcShape) -> Result<SurfaceInfo>;
        fn curve_info(edge: &OcShape) -> Result<CurveInfo>;
        fn edge_bspline(edge: &OcShape) -> Result<BSplineF>;
        fn face_bspline(face: &OcShape) -> Result<BSplineSurfF>;
        fn face_normal_at_uv(face: &OcShape, u: f64, v: f64) -> Result<P3>;
        fn face_normal_at_point(face: &OcShape, p: P3) -> Result<P3>;
        fn face_point_at_uv(face: &OcShape, u: f64, v: f64) -> Result<P3>;
        fn face_project_point(face: &OcShape, p: P3) -> Result<ProjPoint>;
        fn face_project_point_near(face: &OcShape, p: P3, u0: f64, v0: f64) -> Result<ProjPoint>;
        fn face_foot_walked(face: &OcShape, p: P3, u0: f64, v0: f64, inside: bool) -> Result<ProjPoint>;
        fn face_foot_stepped(face: &OcShape, p: P3, u0: f64, v0: f64) -> Result<ProjPoint>;
        fn face_surface_foot_near(face: &OcShape, p: P3, u0: f64, v0: f64) -> Result<ProjPoint>;
        /// Whether `p` lies on the bounded face within `tol`.
        fn face_contains_point(face: &OcShape, p: P3, tol: f64) -> Result<bool>;
        fn face_contains_uv(face: &OcShape, u: f64, v: f64, tol: f64) -> Result<bool>;
        fn face_uv_bounds(face: &OcShape) -> Result<Vec<f64>>;
        fn face_iso_edge(face: &OcShape, along_u: bool, at: f64, a: f64, b: f64) -> Result<UniquePtr<OcShape>>;
        fn face_frames_at_uvs(face: &OcShape, uvs: &[f64]) -> Result<Vec<f64>>;
        fn face_d2_at_uvs(face: &OcShape, uvs: &[f64]) -> Result<Vec<f64>>;
        fn edge_point_at(edge: &OcShape, t: f64) -> Result<P3>;
        fn edge_tangent_at(edge: &OcShape, t: f64) -> Result<P3>;
        fn edge_derivatives_at(edge: &OcShape, t: f64) -> Result<Vec<f64>>;
        fn edge_helix_fit(edge: &OcShape) -> Result<Vec<f64>>;
        fn vertex_point(v: &OcShape) -> Result<P3>;
        fn bounding_box(s: &OcShape, optimal: bool) -> Result<Vec<f64>>;
        fn find_plane(s: &OcShape, tolerance: f64) -> Result<PlaneQ>;
        fn props_volume(s: &OcShape) -> Result<PropsF>;
        fn props_volume_precise(s: &OcShape) -> Result<PropsF>;
        fn props_volume_centre_estimate(s: &OcShape) -> Result<P3>;
        fn props_volume_estimate(s: &OcShape) -> Result<f64>;
        fn props_area_estimate(s: &OcShape) -> Result<f64>;
        fn props_area_centre_estimate(s: &OcShape) -> Result<P3>;
        fn faces_volume_about(s: &OcShape, x: f64, y: f64, z: f64) -> Result<f64>;
        fn volume_change(a: &OcShape, b: &OcShape) -> Result<f64>;
        fn volume_change_estimate(a: &OcShape, b: &OcShape) -> Result<f64>;
        fn volume_change_within(a: &OcShape, b: &OcShape, eps: f64, most: usize) -> Result<Vec<f64>>;
        fn closing_error(a: &OcShape, b: &OcShape, fine: i32) -> Result<f64>;
        fn max_edge_tolerance(s: &OcShape) -> Result<f64>;
        fn largest_end_gap(s: &OcShape) -> Result<f64>;
        fn vertex_tolerance_growth(out: &OcShape, inputs: &OcShapeList) -> Result<f64>;
        fn props_surface(s: &OcShape) -> Result<PropsF>;
        fn area_fast(s: &OcShape) -> Result<f64>;
        fn area_estimate(s: &OcShape) -> Result<f64>;
        fn props_linear(s: &OcShape) -> Result<PropsF>;
        fn props_bounds(s: &OcShape, kind: u8) -> Result<PropsF>;
        fn min_distance(a: &OcShape, b: &OcShape) -> Result<DistanceF>;
        fn point_distances(s: &OcShape, xyz: &[f64]) -> Result<Vec<f64>>;
        fn face_lies_on(f: &OcShape, on: &OcShape, tol: f64) -> Result<bool>;
        fn part_distance(a: &OcShape, b: &OcShape) -> Result<DistanceF>;
        fn shapes_touch(a: &OcShape, b: &OcShape, tol: f64) -> Result<bool>;
        fn touch_mesh(s: &OcShape, defl: f64) -> Result<UniquePtr<OcShape>>;
        fn shapes_touch_meshed(meshed: &OcShape, defl: f64, b: &OcShape, tol: f64) -> Result<bool>;
        fn angle_between(a: &OcShape, b: &OcShape) -> Result<f64>;
        fn classify_point(solid: &OcShape, p: P3, tol: f64) -> Result<i8>;
        fn line_crossings(s: &OcShape, p: P3, dir: P3, len: f64) -> Result<Vec<f64>>;
        fn line_meets(s: &OcShape, p: P3, dir: P3, len: f64) -> Result<bool>;

        // ---- construction
        fn make_vertex(p: P3) -> Result<UniquePtr<OcShape>>;
        fn make_edge_2d(plane: &PlaneF, seg: &Seg2d) -> Result<UniquePtr<OcShape>>;
        fn make_wire_2d(plane: &PlaneF, segs: &[Seg2d]) -> Result<UniquePtr<OcShape>>;
        fn make_wire(edges: &OcShapeList) -> Result<UniquePtr<OcShape>>;
        fn wire_with_edge_order(wire: &OcShape, order: &[u32]) -> Result<UniquePtr<OcShape>>;
        fn make_face_on_plane(
            plane: &PlaneF,
            outer: &OcShape,
            holes: &OcShapeList,
        ) -> Result<UniquePtr<OcShape>>;
        fn make_face_from_wire(wire: &OcShape, only_plane: bool) -> Result<UniquePtr<OcShape>>;
        fn make_face_on(on: &OcShape, wire: &OcShape) -> Result<UniquePtr<OcShape>>;
        fn edge_on_face(edge: &OcShape, face: &OcShape) -> Result<UniquePtr<OcShape>>;
        fn make_edge_on(on: &OcShape, pts: &[f64]) -> Result<UniquePtr<OcShape>>;
        fn face_with_edge_replaced(on: &OcShape, old: &OcShape, edges: &OcShapeList) -> Result<UniquePtr<OcShape>>;
        fn extend_face(on: &OcShape, len: f64) -> Result<UniquePtr<OcShape>>;
        fn extend_face_at(on: &OcShape, edges: &OcShapeList, len: f64) -> Result<UniquePtr<OcShape>>;
        fn extend_face_over(on: &OcShape, pts: &[f64], margin: f64, own_part: bool) -> Result<UniquePtr<OcShape>>;
        fn reface_on(shape: &OcShape, index: u32, on: &OcShape) -> Result<UniquePtr<OcShape>>;
        fn reface_on_unchecked(shape: &OcShape, index: u32, on: &OcShape) -> Result<UniquePtr<OcShape>>;
        fn drop_open_wires(shape: &OcShape) -> Result<UniquePtr<OcShape>>;
        fn reverse_edge_curves(shape: &OcShape, edges: &OcShapeList) -> Result<UniquePtr<OcShape>>;
        fn face_patches(face: &OcShape, spans: u32) -> Result<UniquePtr<OcShape>>;
        fn merge_faces_on(shape: &OcShape, on: &OcShape) -> Result<UniquePtr<OcShape>>;
        fn merge_faces_on_all(shape: &OcShape, ons: &OcShapeList) -> Result<UniquePtr<OcShape>>;
        fn make_edge_on_uv(on: &OcShape, uv: &[f64]) -> Result<UniquePtr<OcShape>>;
        fn make_face_on_own_curves(on: &OcShape, wire: &OcShape) -> Result<UniquePtr<OcShape>>;
        fn edge_with_curve_on_uv(edge: &OcShape, on: &OcShape, uv: &[f64]) -> Result<UniquePtr<OcShape>>;
        fn replace_face_mapped(solid: &OcShape, face: &OcShape, tmpl: &OcShape) -> Result<UniquePtr<OcShape>>;
        fn extend_neighbours_over(shape: &OcShape, sides: &OcShapeList, mx: f64, my: f64, mz: f64) -> Result<UniquePtr<OcShape>>;
        fn mapped_template_sense(face: &OcShape, tmpl: &OcShape) -> Result<i32>;
        fn stitch_face_copies(solid: &OcShape, faces: &OcShapeList, m: &[f64], codes: &mut Vec<i64>) -> Result<UniquePtr<OcShape>>;
        fn make_plane_face(
            plane: &PlaneF,
            umin: f64,
            umax: f64,
            vmin: f64,
            vmax: f64,
        ) -> Result<UniquePtr<OcShape>>;
        fn make_polyline(pts: &[f64], closed: bool) -> Result<UniquePtr<OcShape>>;
        fn make_line(a: P3, b: P3) -> Result<UniquePtr<OcShape>>;
        fn make_circle(
            c: P3,
            axis: P3,
            xdir: P3,
            r: f64,
            a0: f64,
            a1: f64,
            full: bool,
        ) -> Result<UniquePtr<OcShape>>;
        fn make_arc_3pts(a: P3, m: P3, b: P3) -> Result<UniquePtr<OcShape>>;
        fn make_interpolated(
            pts: &[f64],
            tangents: &[f64],
            periodic: bool,
        ) -> Result<UniquePtr<OcShape>>;
        fn make_bspline_3d(
            poles: &[f64],
            weights: &[f64],
            knots: &[f64],
            mults: &[i32],
            degree: i32,
            periodic: bool,
        ) -> Result<UniquePtr<OcShape>>;
        fn make_helix(
            frame: &PlaneF,
            radius: f64,
            pitch: f64,
            height: f64,
            left_handed: bool,
            taper_angle: f64,
        ) -> Result<UniquePtr<OcShape>>;
        fn offset_curves_as_bsplines(s: &OcShape) -> Result<UniquePtr<OcShape>>;
        fn offset_wire_2d(
            wire_or_face: &OcShape,
            distance: f64,
            join: u8,
            open_result: bool,
        ) -> Result<UniquePtr<OcShape>>;
        fn make_box(frame: &PlaneF, dx: f64, dy: f64, dz: f64) -> Result<UniquePtr<OcShape>>;
        fn make_cylinder(frame: &PlaneF, r: f64, h: f64, angle: f64)
        -> Result<UniquePtr<OcShape>>;
        fn make_cone(
            frame: &PlaneF,
            r1: f64,
            r2: f64,
            h: f64,
            angle: f64,
        ) -> Result<UniquePtr<OcShape>>;
        fn make_sphere(frame: &PlaneF, r: f64, angle: f64) -> Result<UniquePtr<OcShape>>;
        fn make_torus(frame: &PlaneF, r1: f64, r2: f64, angle: f64) -> Result<UniquePtr<OcShape>>;
        fn make_wedge(
            frame: &PlaneF,
            dx: f64,
            dy: f64,
            dz: f64,
            ltx: f64,
        ) -> Result<UniquePtr<OcShape>>;
        fn edges_to_wires(s: &OcShape, tol: f64) -> Result<UniquePtr<OcShapeList>>;

        // ---- features
        fn op_prism(profile: &OcShape, start: P3, end: P3, draft_angle: f64) -> Result<OpOut>;
        fn op_prism_until(
            profile: &OcShape,
            dir: P3,
            until: &OcShape,
            start_offset: f64,
        ) -> Result<OpOut>;
        fn op_revol(profile: &OcShape, origin: P3, axis: P3, a0: f64, a1: f64) -> Result<OpOut>;
        fn op_revol_turned(profile: &OcShape, origin: P3, axis: P3) -> Result<OpOut>;
        fn op_pipe(profile: &OcShape, spine: &OcShape) -> Result<OpOut>;
        fn op_sweep_mitred_lines(profile: &OcShape, path: &OcShape) -> Result<OpOut>;
        fn op_sweep_through_itself(profile: &OcShape, path: &OcShape) -> Result<OpOut>;
        fn op_pipe_shell(
            profiles: &OcShapeList,
            spine: &OcShape,
            opts: &SweepOpts,
            aux: &OcShape,
        ) -> Result<OpOut>;
        fn op_loft(
            sections: &OcShapeList,
            solid: bool,
            ruled: bool,
            closed: bool,
            start_points: &[f64],
            conditions: &[f64],
            path: &OcShape,
            path_count: i32,
            start_faces: &OcShapeList,
            end_faces: &OcShapeList,
        ) -> Result<OpOut>;
        fn op_loft_tool(sections: &OcShapeList, closed: bool, start_points: &[f64], splined: bool) -> Result<OpOut>;
        fn set_working_scale(k: f64) -> Result<()>;
        fn working_scale() -> f64;
        fn set_blend_retries(on: bool);
        fn set_chamfer_starts(mode: u8);
        fn set_blend_split_raw(on: bool);
        fn set_fillet_overflow_deferred(on: bool);
        fn fillet_deferred_overflows() -> Result<bool>;
        fn blend_raw_returned() -> bool;
        fn shell_slab_redos() -> u32;
        fn crash_inside_kernel(kind: u8) -> Result<()>;
        fn op_thicken(s: &OcShape, t1: f64, t2: f64) -> Result<OpOut>;
        fn op_thicken_plain(s: &OcShape, t1: f64, t2: f64) -> Result<OpOut>;
        fn op_shell(solid: &OcShape, faces: &OcShapeList, thickness: f64, join: u8)
        -> Result<OpOut>;
        fn op_shell_solid(solid: &OcShape, faces: &OcShapeList, thickness: f64, outward: bool, method: u8) -> Result<OpOut>;
        fn op_fillet(s: &OcShape, edges: &OcShapeList, radii: &[f64], checked: bool) -> Result<OpOut>;
        /// Blends built with no cut: the part, each blend's tool (the region between its edge and its blend) and the edge.
        fn op_blend_direct(part: &OcShape, tools: &OcShapeList, rims: &OcShapeList, mitred: bool, adding: bool) -> Result<OpOut>;
        /// A concave round along a plane and five walls (faces: the plane, the walls in order, those beside), built whole.
        fn op_concave_run(part: &OcShape, faces: &OcShapeList, r: f64, back: f64) -> Result<OpOut>;
        fn fillet_rust_accepts(s: &OcShape, edges: &OcShapeList, radii: &[f64]) -> bool;
        fn op_fillet_variable(
            s: &OcShape,
            edge: &OcShape,
            params: &[f64],
            radii: &[f64],
            checked: bool,
        ) -> Result<OpOut>;
        fn op_fillet_variable_edges(s: &OcShape, edges: &OcShapeList, counts: &[u32], params: &[f64], radii: &[f64], checked: bool) -> Result<OpOut>;
        fn op_chamfer(
            s: &OcShape,
            edges: &OcShapeList,
            faces: &OcShapeList,
            mode: u8,
            d1: f64,
            d2: f64,
            checked: bool,
        ) -> Result<OpOut>;
        fn op_draft_wedges(solid: &OcShape, faces: &OcShapeList, pull: P3, neutral: &PlaneF, angle: f64) -> Result<OpOut>;
        fn op_thicken_loft_out(sheet: &OcShape, t: f64, t_inner: f64, p0: &PlaneF, p1: &PlaneF, trim_ends: bool) -> Result<OpOut>;
        fn loft_guided_curved(profile_a: &OcShape, profile_b: &OcShape, guides: &OcShapeList, make_solid: bool) -> Result<UniquePtr<OcShape>>;
        fn loft_guided_open(profiles: &OcShapeList, guides: &OcShapeList, trim_guides: bool, trim_profiles: bool) -> Result<UniquePtr<OcShape>>;
        fn loft_guided_multi(profiles: &OcShapeList, guides: &OcShapeList) -> Result<UniquePtr<OcShape>>;
        fn loft_to_point(profile: &OcShape, apex: P3, guides: &OcShapeList, start_normal: P3, curvature: bool, start_faces: &OcShapeList, guide_conditions: &[bool]) -> Result<UniquePtr<OcShape>>;
        fn op_draft_parting_curve(solid: &OcShape, faces: &OcShapeList, edges: &OcShapeList, pull: P3, angles: &[f64]) -> Result<OpOut>;
        fn op_draft(
            s: &OcShape,
            faces: &OcShapeList,
            dir: P3,
            neutral: &PlaneF,
            angle: f64,
        ) -> Result<OpOut>;
        fn op_defeature(s: &OcShape, faces: &OcShapeList) -> Result<OpOut>;
        fn op_tweak_faces(s: &OcShape, faces: &OcShapeList, m: &[f64], anywhere: bool) -> Result<OpOut>;
        fn op_offset_faces(s: &OcShape, faces: &OcShapeList, offsets: &[f64]) -> Result<OpOut>;
        fn op_offset_solid(s: &OcShape, faces: &OcShapeList, distances: &[f64], face_budget: u32) -> Result<OpOut>;
        /// Each face's distance and reached tolerance from this thread's last op_offset_solid, or where it failed.
        fn last_offset_report() -> String;
        fn op_round_tool(a: P3, d: P3, u0: P3, u1: P3, half: f64, knots: &[f64], mults: &[i32], radii: &[f64], along: &[f64]) -> Result<OpOut>;
        fn op_offset_shape(s: &OcShape, offset: f64, join: u8) -> Result<OpOut>;
        fn op_sew(shapes: &OcShapeList, tol: f64, make_solid: bool) -> Result<OpOut>;
        fn op_sew_closing(shapes: &OcShapeList, tol: f64) -> Result<OpOut>;
        fn op_fill(
            edges: &OcShapeList,
            supports: &OcShapeList,
            orders: &[i32],
            points: &[f64],
            guides: &OcShapeList,
        ) -> Result<OpOut>;
        fn op_coons(edges: &OcShapeList, counts: &[u32]) -> Result<OpOut>;
        fn op_coons_held(edges: &OcShapeList, counts: &[u32], supports: &OcShapeList, magnitudes: &[f64], curvature: &[u8], old_blend: bool) -> Result<OpOut>;
        fn op_rib(
            base: &OcShape,
            wire: &OcShape,
            plane: &PlaneF,
            d1: P3,
            d2: P3,
            fuse: bool,
        ) -> Result<OpOut>;

        // ---- booleans etc.
        fn set_memory_budget_mb(mb: u64);
        /// The CPU seconds a section may take on this thread (0: no limit); returns the previous.
        fn set_call_budget(seconds: f64) -> f64;
        /// The steps of work a section may take on this thread (0: no limit; serial, the same on every machine);
        /// returns the previous.
        fn set_section_work(steps: u64) -> u64;
        /// The steps the last section under a work bound took on this thread.
        fn last_section_work() -> u64;
        /// A work bound on this thread until the matching `work_end` (`k::with_work`).
        fn work_begin(steps: u64);
        /// The steps taken since the matching `work_begin`.
        fn work_end() -> u64;
        /// The CPU seconds a blend, draft, shell or face deletion may take on this thread (0: the default 30 /
        /// NOSHAPE_BLEND_BUDGET); returns the previous.
        fn set_blend_budget(seconds: f64) -> f64;
        fn set_bop_parallel(on: bool);
        /// OCCT patch 0004's pair intersections on the thread pool.
        fn set_bop_pairs_parallel(on: bool);
        fn set_budget_scope(flag: usize) -> usize;
        /// Which way this thread's last op_boolean went (BOOLEAN-SPEEDUP corpus).
        fn last_boolean_path() -> String;
        /// Which way this thread's last op_unify went: "known", "scoped", "whole".
        fn last_unify_path() -> String;
        /// Which way this thread's last op_shell_solid built its shell: "regions", "offset", "slabs".
        fn last_shell_path() -> String;
        fn shell_wall_distances(face: &OcShape, points: &[f64], threads: bool) -> Result<Vec<f64>>;
        /// The steps of work this thread's last slab route took (its bound: shell.cpp SLAB_WORK).
        fn last_slab_work() -> u64;
        /// Whether `result` has a wall under every face of `solid` but the removed ones (a Shell's own check).
        fn shell_keeps_its_wall(solid: &OcShape, removed: &OcShapeList, result: &OcShape, thickness: f64, outward: bool) -> Result<bool>;
        /// The ways this thread's last op_shell_solid tried, in order, and the steps its offset sheets took.
        fn last_shell_ways() -> String;
        fn last_sheet_work() -> u64;
        /// Whether `result` is open right behind one of the removed faces of `solid` (a Shell's own check).
        fn shell_opens_somewhere(solid: &OcShape, removed: &OcShapeList, result: &OcShape, thickness: f64) -> Result<bool>;
        fn op_unify_whole(s: &OcShape) -> Result<OpOut>;
        fn op_unify_precise(s: &OcShape) -> Result<OpOut>;
        /// NOSHAPE_KERNEL_PROFILE: prints the calls since the last mark under `label` and starts again (an empty
        /// label: only starts again).
        fn kernel_profile_mark(label: &str);
        /// The kernel profile on or off from now on (NOSHAPE_KERNEL_PROFILE's switch; its clock stays the env's).
        fn set_kernel_profile(on: bool);
        /// Ends the process with `code`: the kernel profile printed, C stdio flushed, no exit handlers or static
        /// destructors.
        fn exit_now(code: i32);
        /// With the kernel profile on: `ms` of the step `name` (a step timed on the Rust side, e.g. the mesher's).
        fn kernel_profile_note(name: &str, ms: f64);
        /// OCCT's thread pool size (once, before any parallel work).
        fn set_occt_threads(n: i32);
        fn op_boolean(
            op: u8,
            args: &OcShapeList,
            tools: &OcShapeList,
            opts: &BoolOpts,
        ) -> Result<OpOut>;
        fn op_split(args: &OcShapeList, tools: &OcShapeList, opts: &BoolOpts) -> Result<OpOut>;
        fn op_split_on(shape: &OcShape, edges: &OcShapeList, tol: f64) -> Result<OpOut>;
        fn op_split_faces_along(shape: &OcShape, hosts: &[u32], edges: &OcShapeList, tol: f64) -> Result<OpOut>;
        /// Cancel flag of this thread's booleans (an `AtomicBool` address, 0 = none).
        fn set_thread_cancel(flag: usize);
        fn op_unify(s: &OcShape) -> Result<OpOut>;
        /// An imported part's faces on one plane (with `periodic` also one cylinder, cone, sphere or torus) merged, no
        /// history; the part itself when no neighbours share one.
        fn merge_same_surface_faces(s: &OcShape, periodic: bool, styled_faces: &[u32]) -> Result<MergedFaces>;
        fn op_join_edges(s: &OcShape) -> Result<OpOut>;
        fn op_unify_edges(s: &OcShape) -> Result<OpOut>;
        fn op_remove_strip_faces(s: &OcShape, width: f64) -> Result<OpOut>;
        fn op_join_edges_at(s: &OcShape, pts: &[f64], tol: f64, max_turn: f64) -> Result<OpOut>;
        fn op_merge_on_surfaces(s: &OcShape, ons: &OcShapeList, tol: f64) -> Result<OpOut>;
        fn op_join_across_closure(s: &OcShape, face: &OcShape) -> Result<OpOut>;
        fn op_merge_coincident_revolutions(s: &OcShape) -> Result<OpOut>;
        fn op_collapse_short_edges(s: &OcShape, pts: &[f64], len: f64) -> Result<OpOut>;
        fn op_canonical_edges(s: &OcShape, pts: &[f64], conics: &[f64], tol: f64) -> Result<OpOut>;
        fn op_join_target_seam_splits(sheet: &OcShape, target: &OcShape) -> Result<OpOut>;
        /// The flat body noshape's own Boolean would get for `s` (tests): "" or why it can't.
        fn brep_body_of(s: &OcShape, out: &mut BrepBody) -> String;
        /// During noshape's own Boolean: OCCT's sections of face `a_face` of argument `a_arg` and face `b_face`
        /// of `b_arg`: "" or why it can't give them. `ends` (x y z each, else empty): where the faces' boundaries
        /// meet; the sections walked from between them.
        fn brep_occt_sections(a_arg: u32, a_face: u32, b_arg: u32, b_face: u32, ends: &[f64], out: &mut BrepSections) -> String;
        /// Sections `ids` (of the pair `moved` names first) moved onto faces `a`, `b` (`moved`: that pair, then the
        /// motion's matrix by rows and translation): their ids (built when an edge takes one); empty if not.
        fn brep_occt_moved(ids: &[u32], a_arg: u32, a_face: u32, b_arg: u32, b_face: u32, moved: &[f64]) -> Vec<u32>;
        /// Makes OCCT's sections of these pairs (a_arg, a_face, b_arg, b_face each) ahead, on all threads, for
        /// `brep_occt_sections` to give.
        fn brep_occt_ahead(pairs: &[u32]);
        /// During noshape's own Boolean: noshape's own section of face `a_face` of `a_arg` and `b_face` of `b_arg`
        /// (`data`: its range and accuracy, then its curve and its curves on the two faces as push_curve lays them
        /// out) kept as OCCT's are: its id and tolerance; empty if its curves on the faces aren't on them.
        fn brep_own_section(a_arg: u32, a_face: u32, b_arg: u32, b_face: u32, data: &[f64]) -> Vec<f64>;
        fn op_enclose(shapes: &OcShapeList) -> Result<OpOut>;
        fn op_transform(s: &OcShape, m: &[f64], copy: bool) -> Result<OpOut>;
        fn op_gtransform(s: &OcShape, m: &[f64]) -> Result<OpOut>;
        fn op_section(a: &OcShape, b: &OcShape) -> Result<OpOut>;
        fn section_plane(s: &OcShape, plane: &PlaneF) -> Result<UniquePtr<OcShape>>;
        fn face_pair_sections(a: &OcShape, b: &OcShape) -> Result<UniquePtr<OcShape>>;
        fn section_caps(s: &OcShape, plane: &PlaneF) -> Result<UniquePtr<OcShape>>;
        fn project_along(curves: &OcShape, target: &OcShape, dir: P3)
        -> Result<UniquePtr<OcShape>>;
        fn project_normal(curves: &OcShape, target: &OcShape) -> Result<UniquePtr<OcShape>>;

        // ---- tessellation
        fn mesh_prepare(
            s: &OcShape,
            lin: f64,
            ang: f64,
            relative: bool,
            parallel: bool,
            exact: bool,
            min_size: f64,
            closed: bool,
            ours: &[u32],
        ) -> Result<UniquePtr<OcMesh>>;
        fn mesh_counts(m: &OcMesh) -> Result<MeshCounts>;
        fn mesh_covers(m: &OcMesh, face: u32) -> Result<f64>;
        fn mesh_cache_faces(lin: f64, ang: f64) -> usize;
        fn mesh_fill(
            m: &OcMesh,
            positions: &mut [f32],
            normals: &mut [f32],
            indices: &mut [u32],
            face_ranges: &mut [u32],
            edge_points: &mut [f32],
            edge_ranges: &mut [u32],
            vertices: &mut [f32],
        ) -> Result<()>;

        // ---- I/O
        fn write_brep_file(s: &OcShape, path: &str) -> Result<()>;
        fn read_brep_file(path: &str) -> Result<UniquePtr<OcShape>>;
        fn brep_to_bytes(s: &OcShape) -> Result<Vec<u8>>;
        fn brep_from_bytes(bytes: &[u8]) -> Result<UniquePtr<OcShape>>;
        fn bin_to_bytes(s: &OcShape, with_triangles: bool) -> Result<Vec<u8>>;
        fn bin_from_bytes(bytes: &[u8]) -> Result<UniquePtr<OcShape>>;
        fn read_step(path: &str) -> Result<StepImport>;
        /// A part's faces whose loops touch split into the areas they bound (the part as it was when none does).
        fn op_split_touching_loops(s: &OcShape) -> Result<OpOut>;
        fn read_step_tree(path: &str) -> Result<StepTree>;
        fn read_iges_tree(path: &str) -> Result<StepTree>;
        fn read_parasolid_tree(path: &str) -> Result<StepTree>;
        fn write_step(
            shapes: &OcShapeList,
            names: &[String],
            colors: &[f32],
            has_color: &[bool],
            path: &str,
            schema: u8,
            file_unit: u8,
            all_bsurfaces: bool,
        ) -> Result<()>;
        /// [`write_step`] of one part with its MBD as AP242 semantic PMI.
        /// A STEP file's semantic PMI as OCCT's XDE reads it: one line per
        /// datum ("datum A faces 1") and dimension ("dim <type> <value> tol
        /// <lower> <upper> faces <n>+<m>").
        fn read_step_pmi(path: &str) -> Result<Vec<String>>;
        fn read_iges(path: &str) -> Result<UniquePtr<OcShape>>;
        fn straighten_edges(s: &OcShape, tol: f64) -> Result<UniquePtr<OcShape>>;
        fn concat_edges(edges: &OcShapeList) -> Result<UniquePtr<OcShape>>;
        fn exact_edges(s: &OcShape) -> Result<UniquePtr<OcShape>>;
        fn read_mesh(path: &str, merge_limit: u32) -> Result<UniquePtr<OcShape>>;
        fn write_iges(shapes: &OcShapeList, names: &[String], colours: &[f64], path: &str, system: &str, version: &str, trimmed: bool) -> Result<()>;
        fn write_iges_assembly(shapes: &OcShapeList, names: &[String], colours: &[f64], part: &[u32], tf: &[f64], path: &str, system: &str, version: &str) -> Result<()>;
        fn write_parasolid(shapes: &OcShapeList, names: &[String], colours: &[f64], path: &str, binary: bool, version: &str, application: &str) -> Result<()>;
        fn write_parasolid_bare(shapes: &OcShapeList, path: &str, version: &str, application: &str) -> Result<()>;
        fn write_parasolid_assembly(
            parts: &OcShapeList,
            names: &[String],
            colours: &[f64],
            root_name: &str,
            inst_part: &[u32],
            transforms: &[f64],
            path: &str,
            version: &str,
            application: &str,
        ) -> Result<()>;
        fn read_parasolid(path: &str) -> Result<UniquePtr<OcShape>>;
        fn read_parasolid_parts(path: &str) -> Result<StepImport>;
        fn read_rhino_parts_ffi(path: &str) -> Result<StepImport>;
        fn read_native_parts_ffi(path: &str) -> Result<StepImport>;
        fn read_native_parts_config_ffi(path: &str, config: i32) -> Result<StepImport>;
        fn read_native_tree_ffi(path: &str, dir: &str) -> Result<Vec<AsmNodeF>>;
        fn extract_zip_ffi(zip: &str, dir: &str) -> Result<Vec<String>>;
        fn read_sat_parts_ffi(path: &str) -> Result<StepImport>;
        fn read_jt_parts_ffi(path: &str) -> Result<StepImport>;
        fn write_acis(shapes: &OcShapeList, path: &str) -> Result<()>;
        fn write_rhino(shapes: &OcShapeList, names: &[String], path: &str, version: u32) -> Result<()>;
        fn rhino_valid_breps(path: &str) -> Result<u32>;
        fn write_jt(shapes: &OcShapeList, names: &[String], path: &str) -> Result<()>;
        fn write_pvz(shapes: &OcShapeList, names: &[String], path: &str) -> Result<()>;
        fn read_pvz(path: &str) -> Result<UniquePtr<OcShape>>;
        fn read_pvz_parts(path: &str) -> Result<StepImport>;
        fn read_3mf_parts(path: &str) -> Result<StepImport>;
        fn mesh_group_parts_of(parts: &OcShapeList) -> Result<UniquePtr<OcShapeList>>;
        fn read_pvz_instances(path: &str) -> Result<Vec<PvzInstance>>;
        fn read_mesh_bodies(path: &str) -> Result<UniquePtr<OcShape>>;
        fn is_mesh(s: &OcShape) -> bool;
        fn faceted_mesh(s: &OcShape) -> Result<UniquePtr<OcShape>>;
        fn offset_mesh(s: &OcShape, d: f64) -> Result<UniquePtr<OcShape>>;
        fn has_triangulation(s: &OcShape) -> bool;

        // ---- surfacing (wrap, isocline, surface fitting)
        fn op_wrap_faces(faces: &OcShapeList, src: &DevSurf, dst: &DevSurf, xf: &[f64], tol: f64) -> Result<OpOut>;
        fn isocline_edges(face: &OcShape, dir: P3, angle: f64, extend: bool) -> Result<UniquePtr<OcShapeList>>;
        fn bspline_surface_face(surface: &BSplineSurfF, boundary: &[BSpline2dF], make_solid: bool) -> Result<UniquePtr<OcShape>>;
        fn bspline_grid_face(
            frame: &PlaneF,
            x0: f64,
            dx: f64,
            y0: f64,
            dy: f64,
            z: &[f64],
            nx: u32,
            ny: u32,
            deg_max: i32,
            tol: f64,
            bounds: &[f64],
        ) -> Result<UniquePtr<OcShape>>;
        fn bspline_grid_face3(xyz: &[f64], nx: u32, ny: u32, bounds: &[f64]) -> Result<UniquePtr<OcShape>>;
        fn face_max_deviation(face: &OcShape, pts: &[f64]) -> Result<f64>;

        // ---- HLR
        fn project_hlr(s: &OcShape, dir: P3, up: P3, exact: bool, deflection: f64)
        -> Result<HlrOut>;
        /// The work an exact HLR may take on this thread before it is redone on the triangulation (0: the default
        /// bound); returns the previous.
        fn set_hlr_exact_work(steps: u64) -> u64;
        /// The work OCCT's draft may take on this thread before it fails (0: the default bound); returns the previous.
        fn set_draft_work(steps: u64) -> u64;
        /// The work each OCCT fillet build may take on this thread before it fails (0: the default bound); returns
        /// the previous.
        fn set_fillet_work(steps: u64) -> u64;
    }
}

use crate::mesh_bridge::{brep_mesh, brep_mesh_on};
use crate::mesh_bridge_closed::brep_mesh_closed;
use crate::ops::{legacy_blend_finish, legacy_blend_pairs, legacy_import_analytic, legacy_loft_path_seams, legacy_rim_seams, legacy_topology};
use crate::brep_bridge::{brep_blend, brep_blend_enabled, brep_boolean, brep_decline, brep_enabled, brep_thread_settings, set_brep_thread_settings, brep_last_decline, brep_no_fallback, brep_record_direct, brep_recording, brep_slab, brep_no_tree, brep_strict};

// SAFETY: OcShape wraps an immutable TopoDS_Shape (handles with atomic
// reference counts); its lazily-built maps are guarded by std::call_once.
// OcShapeList/OcMesh are plain owned C++ containers that are not shared.
unsafe impl Send for ffi::OcShape {}
unsafe impl Sync for ffi::OcShape {}
unsafe impl Send for ffi::OcShapeList {}
unsafe impl Send for ffi::OcMesh {}
unsafe impl Sync for ffi::OcMesh {}
