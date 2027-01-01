// Internal helpers shared by the bridge implementation files (not seen by cxx).
#pragma once

#include <Message_ProgressIndicator.hxx>
#include "noshape-kernel/cpp/noshape_occt.hpp"
#include "noshape-kernel/src/ffi.rs.h"

#include <BRepTools_History.hxx>
#include <ShapeUpgrade_UnifySameDomain.hxx>
#include <functional>
#include <NCollection_DataMap.hxx>
#include <TopTools_ShapeMapHasher.hxx>
#include <Bnd_Box.hxx>
#include <IntCurvesFace_Intersector.hxx>
#include <TopAbs_State.hxx>
#include <memory>
#include <optional>
#include <Geom2d_Curve.hxx>
#include <TopLoc_Location.hxx>
#include <vector>
#include <GProp_GProps.hxx>
#include <BRepTools_ReShape.hxx>
#include <Geom_BSplineSurface.hxx>
#include <Geom_Curve.hxx>
#include <Geom_Surface.hxx>
#include <TopExp.hxx>
#include <gp_Trsf.hxx>
#include <TopoDS.hxx>
#include <TopoDS_Compound.hxx>
#include <TopoDS_Edge.hxx>
#include <TopoDS_Face.hxx>
#include <TopoDS_Shell.hxx>
#include <TopoDS_Solid.hxx>
#include <TopoDS_Vertex.hxx>
#include <TopoDS_Wire.hxx>
#include <gp_Ax2.hxx>
#include <gp_Ax3.hxx>
#include <gp_Dir.hxx>
#include <gp_Pln.hxx>
#include <gp_Pnt.hxx>
#include <gp_Vec.hxx>
#include <gp_Trsf.hxx>
#include <gp_GTrsf.hxx>

#include <array>
#include <Poly_Triangulation.hxx>
#include <map>
#include <functional>
#include <string>
#include <sstream>

#include <NCollection_Array1.hxx>
#include <algorithm>

namespace noshape {

// openNURBS' one-time set-up (rhino.cpp; openNURBS builds only), for the Rhino writer and reader.
void opennurbs_begin();

inline gp_Pnt to_pnt(const P3& p) { return gp_Pnt(p.x, p.y, p.z); }
inline gp_Vec to_vec(const P3& p) { return gp_Vec(p.x, p.y, p.z); }
gp_Dir        to_dir(const P3& p, const char* what);
inline P3     from_xyz(const gp_XYZ& p) { return P3{p.X(), p.Y(), p.Z()}; }
inline P3     from_pnt(const gp_Pnt& p) { return P3{p.X(), p.Y(), p.Z()}; }
inline P3     from_vec(const gp_Vec& p) { return P3{p.X(), p.Y(), p.Z()}; }
inline P3     from_dir(const gp_Dir& p) { return P3{p.X(), p.Y(), p.Z()}; }

// Edges whose range runs past their (non-periodic) 3D curve's ends, a
// healed import's within its tolerance, get the curve's range (in place:
// call it on a copy). NURBS conversion throws on them (io.cpp).
void clamp_edge_ranges(const TopoDS_Shape& s);

// Right-handed axis system from a PlaneF (origin, normal = Z, xdir = X).
gp_Ax3 to_ax3(const PlaneF& p);
gp_Ax2 to_ax2(const PlaneF& p);
gp_Pln to_pln(const PlaneF& p);
PlaneF from_ax3(const gp_Ax3& a);

TopAbs_ShapeEnum to_kind(uint8_t k);
void             require_non_null(const TopoDS_Shape& s, const char* what);
const TopoDS_Face&   as_face(const TopoDS_Shape& s, const char* what);
const TopoDS_Edge&   as_edge(const TopoDS_Shape& s, const char* what);
const TopoDS_Vertex& as_vertex(const TopoDS_Shape& s, const char* what);
TopoDS_Wire          as_wire(const TopoDS_Shape& s, const char* what); // edge -> wire allowed
// An exact helix round `ax`'s Z (build.cpp): a sweep's stand-in for Onshape's helix curve.
TopoDS_Edge helix_on_surface(const gp_Ax3& ax, double radius, double pitch, double height, bool left_handed, double taper_angle);

std::vector<TopoDS_Shape> to_vec(const OcShapeList& l);
ShapeList                 to_list(const std::vector<TopoDS_Shape>& v);
TopoDS_Shape              compound_of(const std::vector<TopoDS_Shape>& v);
// If the shape is a compound with a single child, return the child.
TopoDS_Shape simplify_compound(const TopoDS_Shape& s);

// Relation codes (must match crate::history::Relation).
enum Relation : uint8_t
{
  REL_MODIFIED  = 0,
  REL_GENERATED = 1,
  REL_DELETED   = 2,
  REL_KEPT      = 3,
  REL_FIRST     = 4,
  REL_LAST      = 5,
};

// Collects history records mapping sub-shapes of the input arguments to
// sub-shapes of the final output, using TopExp::MapShapes indices on both
// sides.
// Writes an op's input for a kernel test when NOSHAPE_DUMP_OPS is set (common.cpp).
void dump_op(const char* name, const TopoDS_Shape& s, const std::vector<TopoDS_Shape>& subs, const std::string& params);
// Edge `e` (forward, its faces `faces`) rebuilt on curve `g`, which it lies on within `tol` (boolean.cpp).
bool edge_on_curve(const TopoDS_Edge& e, occ::handle<Geom_Curve> g, const ShapeList& faces, const occ::handle<BRepTools_ReShape>& rs, double tol);

// Whether OCCT's booleans may run in parallel: only with NOSHAPE_BOP_PARALLEL=1
// (qa BOOL-THREAD-CRASH, common.cpp).
bool bop_parallel();
// `r` valid where it differs from `input`: its faces not the input's in full,
// the whole shape for closure and orientation (features.cpp).
bool valid_changed(const TopoDS_Shape& input, const TopoDS_Shape& r);
// The flat B-spline faces of `loft` as planes, their edges kept (features.cpp); false when none or not valid.
bool planar_sides(const TopoDS_Shape& loft, TopoDS_Shape& result, occ::handle<BRepTools_History>& hist);
// Planar face `f`, its edges lines and arcs, valid as BRepCheck's wire and face checks have it; false where it can't
// tell (rust_boolean.cpp).
bool planar_valid(const TopoDS_Face& f);
// The face, edge and vertex maps of `s` in one walk, as three
// TopExp::MapShapes make them (each first occurrence, depth first; a
// sub-shape met again isn't walked again) (common.cpp).
void map_fev(const TopoDS_Shape& s, ShapeIMap& f, ShapeIMap& e, ShapeIMap& v);
// TopExp::MapShapesAndUniqueAncestors, quicker (common.cpp).
void unique_ancestors(const TopoDS_Shape& s, TopAbs_ShapeEnum kind, TopAbs_ShapeEnum ancestor_kind, ShapeAncMap& m);
// A face's box: a planar face bounded by straight edges only, its corners'
// (with their tolerances; the face lies in their hull), any other face
// BRepBndLib's without triangulation (common.cpp). OcShape::face_boxes's.
void face_box(const TopoDS_Shape& f, Bnd_Box& b);
// `out`'s face boxes from `from`'s for the faces they share (common.cpp).
void inherit_face_boxes(const OcShape& from, OcShape& out);
// The OcShape's ancestor map (CSR offsets, values; ancestor_map's), made
// once and kept (common.cpp).
const std::pair<std::vector<uint32_t>, std::vector<uint32_t>>& ancestors_cached(const OcShape& s, TopAbs_ShapeEnum kind, TopAbs_ShapeEnum ancestor_kind);
// Every edge used twice, once each way (features.cpp).
bool closed_and_oriented(const TopoDS_Shape& r);

// Edges a feature split a face along on purpose (a thread's Split face, the Split feature, opSplitFace, an imprint):
// every unify keeps the faces on their two sides apart, as Parasolid does (c2-fan-blade-sweep's thread band). The
// mark is a curve representation of the edge's own (a flag lookup): an edge rebuilt or copied loses it unless carried
// over (carry_kept_marks).
bool kept_edge(const TopoDS_Shape& e);
void mark_kept_edge(const TopoDS_Shape& e);
// Edges whose ends are vertices however smoothly the next edge goes on (a loft's profile split where a guide meets it:
// live keeps those vertices): no unify merges two of them at their common vertex. Carried with the kept marks.
bool kept_ends(const TopoDS_Shape& e);
void mark_kept_ends(const TopoDS_Shape& e);
// Marks in `to` the images (by `image`) of `from`'s marked edges.
void carry_kept_marks(const TopoDS_Shape& from, const std::function<std::vector<TopoDS_Shape>(const TopoDS_Shape&)>& image);
// Every marked edge of `s`, and every vertex between two kept_ends edges, as a shape `u` keeps.
void keep_marked_edges(ShapeUpgrade_UnifySameDomain& u, const TopoDS_Shape& s);
// Vertices this thread's unify keeps (keep_marked_edges, merge_planar's lines), when set (unify_keeping_inputs).
extern thread_local const ShapeIMap* t_unify_keep;
// A fault raised inside unify_keeping, its keep map set (tests: crash_inside_kernel's kind 19).
void fault_inside_unify_keeping();
// A fault raised inside noshape's Boolean's OCCT section, guarded: the decline's reason (tests: kind 20).
std::string fault_inside_occt_section();
// After `u` ran on `in`: its result's edges made from marked ones marked (USD rebuilds the edges it keeps).
void carry_kept_marks(const TopoDS_Shape& in, const ShapeUpgrade_UnifySameDomain& u);

// Where in a shape the unify can find something to merge, when the shape
// is a local Boolean's result on a target that had nothing (a candidate
// pair of faces has a face the Boolean made, a candidate vertex is one whose
// edges or their faces it changed): `faces`, the new faces, the faces across
// the edges of the pieces kept, and every face at a `seeds` vertex, in the
// shape's own order and orientations; `seeds`, the vertices of the edges made
// or removed and of the pieces' edges (boolean.cpp). The unify of the
// 1600-face fin plate after each fin walked the whole part three times.
struct UnifyScope
{
  TopoDS_Compound faces;
  ShapeIMap       seeds;
};

// A point against a solid by the parity of a ray's crossings, each ray
// intersected only with the faces whose box it passes (OCCT's solid
// classifier traces every face of a 1600-face part for each point, ~60 ms)
// (geom.cpp). IN / OUT from a ray that crosses face interiors only; ON when
// a crossing is within `tol` of the point; UNKNOWN when no ray was clean (a
// crossing within `band` of the point, through an edge, or tangent): the
// caller asks OCCT's classifier.
class RayClassifier
{
public:
  RayClassifier(const TopoDS_Shape& solid, double tol, double band);
  // With the solid's faces and their boxes (as BRepBndLib makes them) at hand.
  RayClassifier(const ShapeIMap& faces, std::vector<Bnd_Box> boxes, double tol, double band);
  ~RayClassifier();
  TopAbs_State Perform(const gp_Pnt& p);

private:
  ShapeIMap                                               myFaces;
  std::vector<Bnd_Box>                                    myBoxes;
  std::vector<std::unique_ptr<IntCurvesFace_Intersector>> myRays;
  std::vector<int8_t>                                     myKinds; // -1 not looked at, 1 planar, 0 not
  std::vector<gp_Pln>                                     myPlanes;
  double                                                  myTol, myBand;
};

// noshape's own Boolean (crates/brep; rust_boolean.cpp), off with NOSHAPE_BOOL_RUST=0: the Boolean `op` of
// `args` (the object first) when it takes them (with `touching_only`, only when they merely touch), OCCT's
// fuzzy value `fuzzy` added to every tolerance. `srcs`
// gets an OcShape for each argument (made in `own` where it has none), `out` the result, `hist` its history.
bool rust_boolean_on();
// Whether this thread's OCCT fuses of many tools run at once, not as a tree (set_boolean_no_tree: a replay's).
bool boolean_no_tree();
// noshape's own display mesher (mesh_rust.cpp): on unless NOSHAPE_MESH_RUST=0 (or set_rust_mesh(false) on this thread).
bool rust_mesh_on();
// A face noshape's mesher meshed: its nodes [n0, n1) and triangles [t0, t1) of `out` (global coordinates, the
// surface's orientation, triangles face-local), moved by `to` when `moved` (a pattern instance's face, meshed
// as the first one). No Poly_Triangulation: mesh_fill copies them straight into the display's buffers.
struct RustFace
{
  std::shared_ptr<const MeshOut> out;
  uint32_t                       n0 = 0, n1 = 0, t0 = 0, t1 = 0;
  bool                           moved = false;
  gp_Trsf                        to;
  // A moved instance's nodes on edges whose polyline another face gives (local node, its place there): the same
  // points bit for bit, not the first face's moved (a prism's bottom cap, its top's moved, next to an extruded wall
  // meshed on the bottom edge's own nodes: 1e-18 apart at z 0).
  std::shared_ptr<std::vector<std::pair<uint32_t, gp_XYZ>>> pins;
};
// An edge's nodes (the FORWARD edge's way) as noshape's mesher made them for the faces it took.
struct EdgeNodes
{
  std::vector<gp_Pnt> points;
  std::vector<double> params;
};
// Of an edge (its index), empty where no face took it.
using EdgeNodesOf = std::function<EdgeNodes(int)>;
// Meshes the `fresh` faces it takes (analytic ones): each is marked in `taken` with its mesh in `meshes` (per
// face index), and their edges' polylines go to `polys` (per edge index, the FORWARD edge's way). Returns how
// many. `unlocked(true)` before the meshing itself (on its own copies of the faces' geometry) and
// `unlocked(false)` after, when given: the caller's lock released meanwhile.
int rust_mesh_faces(const ShapeIMap& faces, const ShapeIMap& edges, const ShapeIMap& vertices, const std::vector<char>& fresh, double lin, double ang,
                    bool parallel, std::vector<char>& taken, std::vector<RustFace>& meshes, std::vector<std::vector<std::array<float, 3>>>& polys,
                    const std::function<void(bool)>& unlocked = {});
// The same for an export (crates/brep `export_mesh`). `nodes_of`: their edges' nodes, for the faces beside them it didn't
// take; `ours`: the faces it has to take.
int rust_mesh_faces_closed(const ShapeIMap& faces, const ShapeIMap& edges, const ShapeIMap& vertices, const std::vector<char>& fresh, double lin, double ang,
                    bool parallel, std::vector<char>& taken, std::vector<RustFace>& meshes, std::vector<std::vector<std::array<float, 3>>>& polys,
                    EdgeNodesOf& nodes_of, const std::function<void(bool)>& unlocked = {}, rust::Slice<const uint32_t> ours = {});
// Notes why it wasn't tried (false; the replay's strict mode fails).
bool rust_decline(const char* why);
// While one lives, this thread's declines of noshape's Boolean return instead of failing in the replay's strict
// mode (a caller trying it one way before another); rust_last_decline says why the last one declined.
struct RustLenient
{
  RustLenient();
  ~RustLenient();
  RustLenient(const RustLenient&)            = delete;
  RustLenient& operator=(const RustLenient&) = delete;
};
std::string rust_last_decline();
// Whether this thread's last Boolean of ours that took its arguments checked its whole result valid.
bool rust_last_checked();
// A B-spline, Bezier, extruded or revolved surface of face `f` that is a plane (within 1e-7) as that plane, its
// normal the same way (an imported box's faces; a revolution only where `f` has no seam), else `s`.
occ::handle<Geom_Surface> as_plane(const occ::handle<Geom_Surface>& s, const TopoDS_Face& f);
// A B-spline face lying on a cylinder: that cylinder (rust_boolean.cpp); else `s`.
occ::handle<Geom_Surface> as_cylinder(const occ::handle<Geom_Surface>& s, const TopoDS_Face& f);
// A face on a circle turned about an axis closer to its centre than its radius (a spindle torus, which OCCT leaves a
// revolution: cf-snap-hook's hole rounds) as that torus; its curves map over exactly: u as it was, v turned by the
// circle's start (`phi`), or run backwards (`mirror`: the torus' normal the other way). boolean.cpp.
struct SpindleTorus
{
  occ::handle<Geom_Surface> torus;
  TopLoc_Location           loc;
  double                    phi;
  bool                      mirror;
};
std::optional<SpindleTorus> spindle_torus(const TopoDS_Face& F);
occ::handle<Geom2d_Curve>   spindle_pcurve(const SpindleTorus& sp, const occ::handle<Geom2d_Curve>& c);
bool rust_boolean(uint8_t op, const std::vector<TopoDS_Shape>& args, std::vector<const OcShape*>& srcs,
                  std::vector<std::unique_ptr<OcShape>>& own, TopoDS_Shape& out, occ::handle<BRepTools_History>& hist,
                  double fuzzy = 0, bool touching_only = false, bool scaled_inputs = false, bool or_plain = false);
// While one lives, this thread's noshape Booleans take their first argument as already checked (a cut one tool at a
// time, past its first step: the step before's result): only the faces they make or take from the others are.
struct RustTargetChecked
{
  RustTargetChecked();
  ~RustTargetChecked();
  RustTargetChecked(const RustTargetChecked&)            = delete;
  RustTargetChecked& operator=(const RustTargetChecked&) = delete;
  const bool outer;
};
// While one lives, this thread's noshape Booleans of the same arguments share OCCT's sections of their faces (a split's
// common and cut).
struct RustSectionsShared
{
  RustSectionsShared();
  ~RustSectionsShared();
  RustSectionsShared(const RustSectionsShared&)            = delete;
  RustSectionsShared& operator=(const RustSectionsShared&) = delete;
  struct Kept;
  std::unique_ptr<Kept>     kept;
  RustSectionsShared* const outer;
};
// Whether `s`'s shells and solids check clean (BRepCheck_Shell's, BRepCheck_Solid's), its faces taken as they are.
bool shells_valid(const TopoDS_Shape& s);
// `s` as a flat body (its maps' indices the body's), from its cache; why not, or null.
const char* brep_body_cached(const OcShape& s, BrepBody& b, double& max_tol);
// noshape's own fillet / chamfer (rust_blend.cpp, NOSHAPE_BLEND_RUST=1): `es` with per edge (kind 0 fillet / 1
// chamfer, d1 (the radius), d2) and a chamfer's reference face (`refs`, may be null); false when it declines.
bool rust_blend(const OcShape& s, const std::vector<TopoDS_Edge>& es, const std::vector<std::array<double, 3>>& spec,
                const std::vector<TopoDS_Shape>& refs, TopoDS_Shape& result, occ::handle<BRepTools_History>& hist);
// Keeps this thread's last result's flat body on `out` (its OcShape), for the next Boolean on it.
void rust_boolean_keep(const OcShape& out);
// Where in this thread's last result a unify has to look, its target (`target`) having had nothing to merge
// (as the local Boolean's UnifyScope); call before rust_boolean_keep.
std::shared_ptr<const UnifyScope> rust_unify_scope(const OcShape& target);
// The kernel's own Booleans outside op_boolean (Shell, slabs): `op` (0 fuse, 1 cut, 2 common) of `args` by
// `tools`, noshape's where it takes them, else OCCT's (in parallel with `parallel`); recorded with
// NOSHAPE_RECORD_BOOLEANS (`slab_union`: a Shell's union of its slabs, whose history only its faces' records are read
// of, recorded as such for the replay). False when OCCT's fails; with `which` Ours, false where noshape's declines
// (the reason in rust_last_decline), OCCT's not tried; with Occt, OCCT's alone (after noshape's declined).
enum class QuickWhich : uint8_t
{
  Either,
  Ours,
  Occt
};
bool quick_boolean(uint8_t op, const ShapeList& args, const ShapeList& tools, bool parallel, TopoDS_Shape& out,
                   occ::handle<BRepTools_History>& hist, bool slab_union = false, QuickWhich which = QuickWhich::Either);
// Whether this thread's last quick_boolean was ours (noshape's Boolean), not OCCT's.
bool quick_boolean_ours();
// The union of `all` two at a time, a balanced tree of OCCT fuses at the working scale (boolean.cpp fuse_tree).
bool fuse_tree_scaled(const std::vector<TopoDS_Shape>& all, bool parallel, TopoDS_Shape& out, occ::handle<BRepTools_History>& hist);
// The kernel's unify of a whole shape (op_unify's; boolean.cpp).
TopoDS_Shape unify_shape(const TopoDS_Shape& s, occ::handle<BRepTools_History>& hist);
// A hole's cylinder between two rounded rims: the three seams at a vertex both tori's outer loops share, the pieces
// the old seams split joined (boolean.cpp rim_chain_seams).
TopoDS_Shape rim_chain_seams_joined(const TopoDS_Shape& s, occ::handle<BRepTools_History>& hist);

class HistoryBuilder
{
public:
  // `sources[i]`, when given and holding args[i], lends its maps (the
  // caller's OcShapes: their maps are made already).
  // `out_maps`: the output's face, edge and vertex maps, made already (taken).
  HistoryBuilder(const std::vector<TopoDS_Shape>& args, const TopoDS_Shape& output, const std::vector<const OcShape*>* sources = nullptr, std::array<ShapeIMap, 3>* out_maps = nullptr);

  // Add Modified/Generated/Deleted records from a (composed) history plus
  // Kept records for input sub-shapes present unchanged in the output.
  void add_history(const BRepTools_History* h);
  // Add Kept records only (for input sub-shapes present in the output).
  void add_kept();
  // For each sub-shape (vertex/edge/face) of argument `arg`, call `fn` and
  // record (relation) every non-null result found in the output.
  void add_mapped(uint32_t arg, uint8_t relation,
                  const std::function<ShapeList(const TopoDS_Shape&)>& fn);
  // Record every face (and the shape itself if a face) of `cap` as
  // (relation) of the first face/wire of argument `arg`.
  void add_cap(uint32_t arg, uint8_t relation, const TopoDS_Shape& cap);

  OpOut finish();

  const TopoDS_Shape& output() const { return myOut->shape; }
  // The result's OcShape (finish() hands it on, with the maps made here).
  OcShape& out() { return *myOut; }

private:
  void push(uint32_t arg, uint8_t in_kind, uint32_t in_index, uint8_t rel,
            const TopoDS_Shape& out);

  std::vector<TopoDS_Shape>             myArgs;
  std::vector<std::unique_ptr<OcShape>> myOwnArgMaps;
  std::vector<const OcShape*>           myArgMaps;
  std::unique_ptr<OcShape>              myOut;
  rust::Vec<HistRec>                    myRecs;
};

// Images of `s` through a (possibly null) history: Modified images, or `s`
// itself when unmodified; empty when removed.
ShapeList images_of(const occ::handle<BRepTools_History>& h, const TopoDS_Shape& s);
// features.cpp: section edges between a plane and a surface of revolution about its normal made circles.
void circles_on_revolutions(const TopoDS_Shape& s, const ShapeIMap& keep);

// `prism` (standing on the plane through `origin` square to `pull`) with its `sides` drafted by `angle` about its base,
// built directly (shell.cpp; for profiles OCCT's draft fails on: involutes, splines). Null when it isn't such a prism.
TopoDS_Shape draft_prism_directly(const TopoDS_Shape& prism, const ShapeIMap& sides, const gp_Dir& pull,
                                  const gp_Pnt& origin, double angle, occ::handle<BRepTools_History>& history);
// The same where the walls meet before the far end: a ridge, and no cap there. Null when it can't be built.
TopoDS_Shape draft_prism_to_its_ridge(const TopoDS_Shape& prism, const ShapeIMap& sides, const gp_Dir& pull,
                                      const gp_Pnt& origin, double angle, occ::handle<BRepTools_History>& history);
// Whether a drafted prism is a valid solid whose far `caps` haven't shrunk to a line or a point.
bool drafted_prism_holds(const TopoDS_Shape& drafted, const ShapeList& caps);

// Message of a failed BRepAlgoAPI / BOPAlgo algorithm (DumpErrors).
template <class Algo>
std::string algo_errors(const Algo& a)
{
  std::ostringstream os;
  a.DumpErrors(os);
  std::string s = os.str();
  while (!s.empty() && (s.back() == '\n' || s.back() == ' '))
    s.pop_back();
  return s;
}

// Factor applied to model lengths before fragile OCCT algorithms (blends):
// they are tuned for millimetre-sized parts. 1 = none (set_working_scale).
double working_scale();
// set_blend_retries's switch for this thread.
bool blend_retries();
// set_chamfer_starts's mode for this thread.
uint8_t chamfer_starts();
// set_blend_split_raw's switch for this thread: a blend whose round of an edge came out in several faces returned as
// OCCT built it, not finished (its caller builds it otherwise).
bool blend_split_raw();
// That such a blend was returned so (since set_blend_split_raw).
void note_blend_raw_returned();

// Corner faces of a fillet over smaller corner fillets rebuilt as Parasolid's
// rolling-ball vertex blends (vertex_blend.cpp); `s` unchanged (and the
// history null) when there are none or the result wouldn't be valid.
TopoDS_Shape exact_vertex_blends(const TopoDS_Shape& s, occ::handle<BRepTools_History>& history);

// Mesh import (mesh_io.cpp): nodes closer than `weld` merged (0: STL's grid
// merge), degenerate triangles dropped, T-junctions split (weld > 0); `pts`
// the merged nodes, `tris` renumbered.
void mesh_weld(const std::vector<gp_Pnt>& nodes, std::vector<std::array<int, 3>>& tris, double weld, std::vector<gp_Pnt>& pts);

// A triangulated face's normals at its nodes, on the surface's own side (mesh.cpp).
void face_normals(const TopoDS_Face& f, const occ::handle<Poly_Triangulation>& tri);

// Mesh bodies (mesh_body.cpp): faces with a triangulation and no surface.
bool is_mesh_face(const TopoDS_Face& f);
bool has_mesh_faces(const TopoDS_Shape& s);
bool mesh_valid(const TopoDS_Shape& s);

// The gaps in a face's boundary, each from the end (u, v) of one edge to the start of the next.
std::vector<std::pair<gp_Pnt2d, gp_Pnt2d>> uv_gaps(const TopoDS_Face& face);
TopoDS_Shape transform_mesh(const TopoDS_Shape& s, const gp_Trsf& t, BRepTools_History& h);
TopoDS_Shape gtransform_mesh(const TopoDS_Shape& s, const gp_GTrsf& g, BRepTools_History& h);
// Booleans and splits with mesh bodies (mesh_body.cpp): mesh faces as planar
// facets for OCCT (`source`: each facet's plane -> its mesh face;
// `to_facets`: mesh faces -> facets), then the result's facets back as one
// mesh face per shell (`h`: that step's history).
struct MeshFacets
{
  std::map<const Geom_Surface*, TopoDS_Face> source;
  occ::handle<BRepTools_History>             to_facets = new BRepTools_History;
};
TopoDS_Shape facet_mesh(const TopoDS_Shape& s, MeshFacets& m);
TopoDS_Shape unfacet_mesh(const TopoDS_Shape& s, const MeshFacets& m, occ::handle<BRepTools_History>& h);
// One mesh face per connected piece of the welded triangles, and whether
// the piece is closed (every edge used equally often each way).
struct MeshPiece
{
  TopoDS_Face face;
  bool        closed = false;
};
std::vector<MeshPiece> mesh_bodies(const std::vector<gp_Pnt>& nodes, std::vector<std::array<int, 3>> tris, double weld);
// A body per closed piece (the closed pieces inside it its cavities) and per
// open piece (a shell); returned as a compound of them.
TopoDS_Shape mesh_compound(const std::vector<MeshPiece>& pieces);
// Separate meshes of one file (3MF objects, OBJ groups): a part each, never joined nor hollowing another (mesh_body.cpp).
std::vector<TopoDS_Shape> mesh_group_parts(const std::vector<std::vector<MeshPiece>>& groups);
// A shape of mesh faces only (a STEP file's tessellated shell) as the mesh import makes it, a solid per closed piece;
// any other shape as it is.
TopoDS_Shape mesh_rebodied(const TopoDS_Shape& s);
// 3MF / glTF / GLB triangles of every placed object, in millimetres
// (mesh_formats.cpp); false for other files.
bool read_mesh_format(const std::string& path, std::vector<gp_Pnt>& nodes, std::vector<std::array<int, 3>>& tris);

// Parasolid import (xt_read.cpp): every part of a transmit file (assembly
// instances placed), metres, with its SDL/TYSA name and colour.
struct XtPart
{
  TopoDS_Shape          shape;
  std::string           name;
  std::array<double, 3> colour{0, 0, 0};
  bool                  has_colour = false;
  double                opacity    = 1; // 1 - the file's transparency
  // Colours of single faces: (index in TopExp::MapShapes order, sRGB).
  std::vector<std::pair<int, std::array<double, 3>>> face_colours;
};
std::vector<XtPart> read_xt_parts(const std::string& path);
// The same from a transmit file's bytes (or a bare binary stream "PS\0\0…").
std::vector<XtPart> read_xt_data(std::string data);
// A transmit file's assembly: the top assembly's name, its distinct bodies
// (healed, in their own coordinates) and every placed body instance (index
// into `parts`, placement in metres, the body's name), in file order. No
// instances without an assembly.
// A direct child of an assembly in a Parasolid file: a body (`part`, its index
// in XtTree::parts) or a subassembly (`sub`), placed in its owner (`owner`: a
// `subs` index, -1 the top assembly).
struct XtChild
{
  int         owner = -1;
  long long   body  = 0;
  int         part  = -1;
  int         sub   = -1;
  std::string name;
  gp_Trsf     local;
};
struct XtTree
{
  std::string                          root;
  std::vector<XtPart>                  parts;
  std::vector<std::pair<int, gp_Trsf>> instances;
  std::vector<std::string>             names;
  // The subassemblies' names and every assembly's direct children.
  std::vector<std::string>             subs;
  std::vector<XtChild>                 nest;
};
XtTree read_xt_tree(const std::string& path);
// Pcurves, tolerances, seams and apexes for an imported body (xt_read.cpp),
// shared by the Parasolid and ACIS readers.
TopoDS_Shape heal_import(TopoDS_Shape shape, double tol);
// B-spline edges more than `over` off their two faces refitted onto both (xt_read.cpp).
void refit_loose_edges(const TopoDS_Shape& shape, double over);
// ACIS import (sat_read.cpp): every body of a .sat/.sab file (or a
// ShapeManager stream), metres, with its name and colour.
std::vector<XtPart> read_sat_parts(const std::string& path);
std::vector<XtPart> read_sat_data(std::string data);
// JT import (jt_read.cpp): the parts of its XT B-rep segments (unplaced).
std::vector<XtPart> read_jt_parts(const std::string& path);
// Native CAD import (native.cpp): the Parasolid geometry a SolidWorks (OLE2),
// Solid Edge or NX part file embeds, read as above.
// A SOLIDWORKS assembly's components (native.cpp): the active configuration's
// tree, flattened; `parent` indexes the list (-1 = top level). Transforms are
// row-vector 4x4 matrices as the file stores them (p' = p M, metres).
struct AsmNode
{
  int                    parent = -1;
  std::string            name, file, configuration;
  int                    config_id = -1, number = 1;
  std::array<double, 16> m{1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1};
  bool                   suppressed = false, hidden = false, exclude_bom = false, assembly = false;
};
std::vector<AsmNode> read_sldasm_tree(const std::string& path);
// An Inventor assembly's occurrence tree; `file`: the referenced document,
// relative to `search_dir` (where the assembly and its documents are).
std::vector<AsmNode> read_iam_tree(const std::string& path, const std::string& search_dir);
// A Solid Edge assembly's occurrence tree (`file`: the document's name).
std::vector<AsmNode> read_se_tree(const std::string& path, const std::string& search_dir);
// Any native assembly: SOLIDWORKS, Inventor or Solid Edge, by extension.
std::vector<AsmNode> read_native_tree(const std::string& path, const std::string& search_dir);
// Extract a zip's top-level files into `dir` (folders are listed, not
// extracted); returns every entry name.
std::vector<std::string> extract_zip(const std::string& zip, const std::string& dir);
// `config`: a SOLIDWORKS configuration id (an assembly's reference), -1 = the default.
std::vector<XtPart> read_native_parts(const std::string& path, int config = -1);
// Rhino import (rhino_read.cpp, openNURBS): every object, placed, metres.
std::vector<XtPart> read_rhino_parts(const std::string& path);

// Volume properties that survive OCCT's integrator weaknesses (see common.cpp).
// The faces' share of a volume (the divergence theorem's integral over them, about `o`), by volume_props's segmented
// integrals (OCCT's GProp is loose on faces bounded by B-spline curves: c2-impeller-loft's chamfer 26, mm³ off).
double faces_volume_precise(const std::vector<TopoDS_Shape>& fs, const gp_XYZ& o);
GProp_GProps volume_props(const TopoDS_Shape& s);
TopoDS_Shape band_seam_at(const TopoDS_Shape& s, const TopoDS_Face& face, double alpha, occ::handle<BRepTools_History>& hist);
// boolean.cpp: a progress indicator stopping an OCCT build at the thread's
// cancel flag, the memory budget or a budget's deadline off Linux; pass
// `->Start()` as the build's range.
occ::handle<Message_ProgressIndicator> new_cancel_indicator();

// The inputs of a Boolean at another scale (the blends' working scale: the
// model's metres in mm; OCCT's absolute tolerances made a fuzz shell's slab
// common take 30 s in metres, 0.8 s in mm, and a diamond knurl's subtract
// 1.8 times the memory: KNURL-MEMORY, SHELL-SLOW). Each TShape is scaled once
// and its instances keep their locations (scaled), so a pattern's instances
// still share one TShape (OCCT patch 0001's congruent pairs); `hist` takes
// every input's solids, faces, edges and vertices to their images (boolean.cpp).
struct ScaledInputs
{
  struct Entry
  {
    TopoDS_Shape              copy;
    ShapeIMap                 subs;
    std::vector<TopoDS_Shape> images;
  };
  gp_Trsf                                                        S, Sinv;
  NCollection_DataMap<TopoDS_Shape, int, TopTools_ShapeMapHasher> index;
  std::vector<Entry>                                             entries;
  occ::handle<BRepTools_History>                                 hist = new BRepTools_History();

  explicit ScaledInputs(double k);
  TopoDS_Shape scale(const TopoDS_Shape& x);
  // `r` (at the scaled size) back at the inputs', `h` extended to it.
  TopoDS_Shape unscale(const TopoDS_Shape& r, occ::handle<BRepTools_History>& h) const;
};
GProp_GProps volume_props_precise(const TopoDS_Shape& s);
// Area properties likewise (faces wrapping a periodic surface more than once).
GProp_GProps surface_props(const TopoDS_Shape& s);

// B-rep exchange writers (xt.cpp): a shape with elementary surfaces where it
// can, B-splines for swept/offset ones (revolved ones too unless `keep_spun`)
// and closed B-spline faces split (unless `round` writes them round);
// whether a face lies on a cylinder/cone/sphere/torus (or a kept
// surface of revolution); a face's B-surface made periodic where the face goes
// round it (null if it doesn't); a face's boundary as oriented edge cycles
// without seams of such surfaces and without degenerate edges.
// How a face going round a closed B-surface is written: split at its seam, periodic as Parasolid's (the seam knot
// removed, so only where that is exact) or as ACIS's (its clamped knots and the "periodic" form; a tangent seam).
enum class RoundSplines
{
  Split,
  Parasolid,
  Acis,
};
TopoDS_Shape                          exchange_prepared(const TopoDS_Shape& s, bool keep_spun, RoundSplines round = RoundSplines::Split);
bool                                  exchange_periodic_analytic(const TopoDS_Face& f);
occ::handle<Geom_BSplineSurface>      exchange_periodic_bsurface(const TopoDS_Face& f, RoundSplines round, bool& up, bool& vp);
// Exchange readers (xt_read.cpp): a B-surface the file calls periodic in u and / or v made a periodic OCCT surface where
// it closes there and evaluates the same (its faces get their seams in the healing); s otherwise.
occ::handle<Geom_Surface>             bsurface_as_periodic(const occ::handle<Geom_BSplineSurface>& s, bool up, bool vp);
std::vector<std::vector<TopoDS_Edge>> exchange_loops(const TopoDS_Face& f, RoundSplines round = RoundSplines::Split);

// Mesh import (mesh_io.cpp): a shell (solid when closed) of planar triangle
// faces; nodes closer than `weld` are one vertex and T-junctions are split
// (`weld` 0: STL's grid merge). Meshes with at most `merge_limit` triangles
// get coplanar neighbours merged.
TopoDS_Shape mesh_shape(const std::vector<gp_Pnt>& nodes, const std::vector<std::array<int, 3>>& tris, uint32_t merge_limit, double weld);
// One prepared shape as a Parasolid neutral-binary transmit body (from "PS\0\0",
// no text header: what JT embeds), and its faces in XT order (node ids).
std::string parasolid_binary_body(const TopoDS_Shape& prepared, std::vector<TopoDS_Face>& faces);

// A blend of some of a slab's edges for blend_in_slabs (`edges`: indices into
// the edges given to it; `image` maps the part's sub-shapes into the slab):
// the result and its history from the slab; false if it fails.
using SlabBlend = std::function<bool(const TopoDS_Shape& slab, const std::vector<int>& edges,
                                     const std::function<TopoDS_Shape(const TopoDS_Shape&)>& image,
                                     TopoDS_Shape& out, occ::handle<BRepTools_History>& hist)>;
// Blends of many edges far apart, slab by slab in parallel (boolean.cpp);
// `reach` bounds how far a blend changes the part from its edge. False when
// it doesn't apply or a slab fails.
bool blend_in_slabs(const TopoDS_Shape& target, const std::vector<TopoDS_Edge>& edges, double reach, const SlabBlend& blend,
                    TopoDS_Shape& out, occ::handle<BRepTools_History>& hist);

// An OCCT seam: closes every face it bounds (`faces`, its ancestors) on
// itself; Parasolid has no such edge (common.cpp shown_topology).
bool is_seam(const TopoDS_Edge& e, const NCollection_List<TopoDS_Shape>* faces);

// Convenience: build OpOut from args + output + optional history.
// Blends built with no cut (blend_direct.cpp): `P` less `tools` (each the region between an edge of P, `rim`, and its
// blend; faces lying on P's faces), on P itself (a copy: its vertices get parameters on new edges). Throws when it can't;
// an invalid result too, unless `checked_after` (the caller checks it). `mitred`: the tools run on past shared corners.
// `adding`: they add to P.
std::pair<TopoDS_Shape, occ::handle<BRepTools_History>> blend_direct(const TopoDS_Shape& P, const std::vector<TopoDS_Shape>& tools,
                                                                     const std::vector<TopoDS_Shape>& rim, bool checked_after = false, bool mitred = false, bool adding = false);

OpOut make_result(const std::vector<TopoDS_Shape>& args, const TopoDS_Shape& out,
                  const BRepTools_History* h, const std::vector<const OcShape*>* sources = nullptr,
                  std::array<ShapeIMap, 3>* out_maps = nullptr);

// An op's own copy of its input (qa GUARD-SEGV-MALLOC-DEADLOCK): OCCT's
// offset, its Booleans without NonDestructive and its draft change their
// input in place (tolerances, curves on faces added to its edges). The input
// is a body the model keeps (cached results, later features), and a budget or
// guard jump halfway left it damaged: the next ops faulted on it, then the
// heap. Such ops work on a copy with its own topology (geometry shared) and
// the same sub-shape order (TopExp maps), so a history made against the copy
// indexes as against the input. `shape` is the input itself when the copy's
// maps don't match.
struct OwnCopy
{
  explicit OwnCopy(const OcShape& in);
  // `l`'s items as the copy's sub-shapes (same orientation).
  OcShapeList subs(const OcShapeList& l) const;
  const OcShape& shape() const { return copy ? *copy : in; }

private:
  const OcShape&           in;
  std::unique_ptr<OcShape> copy;
};

// Two B-splines end to end (the second starting where the first ends), exactly: the same degree (raised), the second's
// knots shifted onto the first's end (no rescaling, unlike OCCT's CompCurve in 2D), joined C0, its weights scaled to
// meet. For 3D (Geom) and 2D (Geom2d) curves alike, so curves of one edge keep one parameter.
template <class Curve, class Pnt, class Arr>
occ::handle<Curve> concat_shifted(const occ::handle<Curve>& a0, const occ::handle<Curve>& b0)
{
  occ::handle<Curve> a = occ::down_cast<Curve>(a0->Copy()), b = occ::down_cast<Curve>(b0->Copy());
  const int          d = std::max(a->Degree(), b->Degree());
  a->IncreaseDegree(d);
  b->IncreaseDegree(d);
  const double shift = a->LastParameter() - b->FirstParameter();
  const int    na = a->NbPoles(), nb = b->NbPoles();
  const int    ka = a->NbKnots(), kb = b->NbKnots();
  const bool   rational = a->IsRational() || b->IsRational();
  const double ratio = a->Weight(na) / b->Weight(1);
  Arr                         poles(1, na + nb - 1);
  NCollection_Array1<double>  weights(1, na + nb - 1);
  for (int i = 1; i <= na; ++i)
  {
    poles(i)   = a->Pole(i);
    weights(i) = a->Weight(i);
  }
  for (int i = 2; i <= nb; ++i)
  {
    poles(na + i - 1)   = b->Pole(i);
    weights(na + i - 1) = ratio * b->Weight(i);
  }
  NCollection_Array1<double> knots(1, ka + kb - 1);
  NCollection_Array1<int>    mults(1, ka + kb - 1);
  for (int i = 1; i <= ka; ++i)
  {
    knots(i) = a->Knot(i);
    mults(i) = a->Multiplicity(i);
  }
  mults(ka) = d;
  for (int i = 2; i <= kb; ++i)
  {
    knots(ka + i - 1) = b->Knot(i) + shift;
    mults(ka + i - 1) = b->Multiplicity(i);
  }
  return rational ? new Curve(poles, weights, knots, mults, d) : new Curve(poles, knots, mults, d);
}

} // namespace noshape
