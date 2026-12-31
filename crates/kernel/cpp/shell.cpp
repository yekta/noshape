// Robust shell (hollow) of a solid.
//
// The wall is the solid minus a "cavity": the solid offset inward by the
// thickness, with the faces to remove kept in place (outward shells: the solid
// offset outward minus the solid). Three ways to build it, cheapest first,
// each result checked (valid solid, volumes consistent):
//   1. BRepOffset_MakeOffset of the whole solid (intersection joins),
//   2. a boolean construction that doesn't need OCCT's offset topology:
//      the union of every kept face thickened by the wall thickness ("slabs"),
//      plus filler prisms where offsets of neighbouring faces leave a gap
//      (concave edges; edges along removed faces, where the offset of a kept
//      face extends up to the removed face's surface), intersected with the
//      solid. Handles faces whose offsets vanish (a chamfer cone at a fillet
//      corner, thinner than the wall) and walls that merge.
// Both give the same geometry where they succeed (intersection
// semantics: offset faces are extended until they meet) and the same history:
// faces on the original faces are Modified from them, offset faces are
// Generated from their face, faces on a removed face (the rim) are Modified
// from it.

#include "internal.hpp"
#include <utility>
#include <atomic>
#include <exception>
#include <chrono>
#include <BRepGProp_Vinert.hxx>
#include <BRepGProp_Domain.hxx>
#include <ShapeFix_Shape.hxx>
#include <ShapeConstruct_ProjectCurveOnSurface.hxx>
#include <cstring>
#include <cstdio>
#include <cstdlib>
#include <BRepBuilderAPI_MakeEdge.hxx>
#include <GeomAdaptor_Surface.hxx>
#include <Extrema_GenLocateExtPS.hxx>
#include <ShapeFix_Face.hxx>
#include <NCollection_Array2.hxx>
#include <ShapeAnalysis_FreeBounds.hxx>
#include <GeomAPI_PointsToBSplineSurface.hxx>
#include <Geom_BSplineSurface.hxx>
#include <GeomLProp_SLProps.hxx>
#include <GeomAPI_Interpolate.hxx>
#include <BSplCLib.hxx>
#include <math_Crout.hxx>
#include <math_Matrix.hxx>
#include <TColgp_HArray1OfPnt.hxx>
#include <BRepFill.hxx>
#include <BRepOffsetAPI_MakeOffset.hxx>
#include <Geom_BSplineCurve.hxx>
#include <GeomConvert_ApproxCurve.hxx>
#include <Geom_OffsetCurve.hxx>
#include <Geom_Circle.hxx>
#include <BRepAlgo.hxx>
#include <BRepBuilderAPI_Transform.hxx>
#include <BRepAlgoAPI_Splitter.hxx>

#include <BRepAdaptor_Curve.hxx>
#include <BRepAdaptor_Curve2d.hxx>
#include <IntCurvesFace_ShapeIntersector.hxx>
#include <TopTools_IndexedDataMapOfShapeListOfShape.hxx>
#include <BRepAdaptor_Surface.hxx>
#include <BRepAlgoAPI_Common.hxx>
#include <BRepAlgoAPI_Cut.hxx>
#include <BRepAlgoAPI_Fuse.hxx>
#include <BRepAlgoAPI_Section.hxx>
#include <BRepBndLib.hxx>
#include <BRepClass3d.hxx>
#include <BRepBuilderAPI_Copy.hxx>
#include <BRepExtrema_TriangleSet.hxx>
#include <BVH_Tools.hxx>
#include <BRepMesh_IncrementalMesh.hxx>
#include <BRepBuilderAPI_MakeFace.hxx>
#include <BRepBuilderAPI_MakePolygon.hxx>
#include <BRepBuilderAPI_MakeSolid.hxx>
#include <BRepBuilderAPI_Sewing.hxx>
#include <BRepCheck_Analyzer.hxx>
#include <BRepCheck_Result.hxx>
#include <BRepClass3d_SolidClassifier.hxx>
#include <limits>
#include <BRepBuilderAPI_MakeVertex.hxx>
#include <BRepExtrema_DistShapeShape.hxx>
#include <ElCLib.hxx>
#include <BRepClass_FaceClassifier.hxx>
#include <BRepGProp.hxx>
#include <BRepGProp_Face.hxx>
#include <BRepLProp_SLProps.hxx>
#include <BRepLib.hxx>
#include <ShapeAnalysis_Edge.hxx>
#include <ShapeBuild_Edge.hxx>
#include <ShapeFix_ShapeTolerance.hxx>
#include <BRepOffset_MakeSimpleOffset.hxx>
#include <BRepTools_Modifier.hxx>
#include <ShapeCustom_ConvertToBSpline.hxx>
#include <BRepOffsetAPI_MakeOffsetShape.hxx>
#include <BRepOffsetAPI_MakeThickSolid.hxx>
#include <BRepOffsetAPI_ThruSections.hxx>
#include <BRepOffset_MakeOffset.hxx>
#include <BRepPrimAPI_MakeCylinder.hxx>
#include <BRepPrimAPI_MakeTorus.hxx>
#include <BRepBuilderAPI_MakeWire.hxx>
#include <gp_Torus.hxx>
#include <Geom_Conic.hxx>
#include <Geom_TrimmedCurve.hxx>
#include <Geom_BoundedSurface.hxx>
#include <Geom2d_Circle.hxx>
#include <Geom2d_Line.hxx>
#include <GeomLib.hxx>
#include <GC_MakeArcOfCircle.hxx>
#include <BRepPrimAPI_MakeCone.hxx>
#include <gp_Cone.hxx>
#include <BRepPrimAPI_MakeHalfSpace.hxx>
#include <gp_Lin.hxx>
#include <ElSLib.hxx>
#include <BRepOffset_Analyse.hxx>
#include <BRepPrimAPI_MakeBox.hxx>
#include <BRepPrimAPI_MakePrism.hxx>
#include <BRepPrimAPI_MakeRevol.hxx>
#include <Geom2dAdaptor_Curve.hxx>
#include <Geom_Line.hxx>
#include <GeomAPI_ExtremaCurveCurve.hxx>
#include <Geom2d_Curve.hxx>
#include <gp.hxx>
#include <gp_Ax2d.hxx>
#include <gp_Dir2d.hxx>
#include <gp_Pnt2d.hxx>
#include <gp_Trsf2d.hxx>
#include <gp_Vec2d.hxx>
#include <gp_Lin2d.hxx>
#include <BRepTools.hxx>
#include <BRepTools_WireExplorer.hxx>
#include <BRep_TEdge.hxx>
#include <BRep_TFace.hxx>
#include <BRep_TVertex.hxx>
#include <BRep_Tool.hxx>
#include <Bnd_Box.hxx>
#include <GProp_GProps.hxx>
#include <GeomAPI_ProjectPointOnSurf.hxx>
#include <ShapeUpgrade_ShapeDivideClosed.hxx>
#include <ShapeUpgrade_UnifySameDomain.hxx>
#include <Standard_Failure.hxx>
#include <TopExp_Explorer.hxx>
#include <gp_Ax3.hxx>
#include <gp_Circ.hxx>
#include <gp_Elips.hxx>
#include <gp_Pln.hxx>

#include <algorithm>

#include <cmath>
#include <map>
#include <unordered_map>
#include <IntRes2d_IntersectionSegment.hxx>
#include <GC_MakeCircle.hxx>
#include <Geom_OffsetSurface.hxx>
#include <BRepTopAdaptor_FClass2d.hxx>
#include <GeomAPI_PointsToBSpline.hxx>
#include <ShapeAnalysis_Surface.hxx>
#include <Geom_ToroidalSurface.hxx>
#include <Geom_SphericalSurface.hxx>
#include <functional>
#include <numeric>
#include <GeomProjLib.hxx>
#include <GeomAdaptor_Curve.hxx>
#include <Extrema_LocateExtPC.hxx>
#include <BOPTools_AlgoTools3D.hxx>
#include <Geom_RectangularTrimmedSurface.hxx>
#include <Geom2dConvert.hxx>
#include <GeomConvert.hxx>
#include <GeomConvert_CompCurveToBSplineCurve.hxx>
#include <ShapeAnalysis.hxx>
#include <memory>
#include <mutex>
#include <typeinfo>
#include <tuple>
#include <BRepTools_ReShape.hxx>
#include <Geom2d_TrimmedCurve.hxx>
#include <Geom2dAPI_InterCurveCurve.hxx>
#include <Geom2d_BSplineCurve.hxx>
#include <Geom2dAPI_Interpolate.hxx>
#include <TColgp_HArray1OfPnt2d.hxx>
#include <TColStd_HArray1OfReal.hxx>
#include <Geom_Plane.hxx>
#include <GeomAPI_ProjectPointOnCurve.hxx>
#include <BOPDS_IteratorSI.hxx>
#include <IntTools_Context.hxx>
#include <BOPAlgo_CheckerSI.hxx>
#include <BOPDS_DS.hxx>
#include <Geom_ConicalSurface.hxx>
#include <Geom_CylindricalSurface.hxx>
#include <ShapeFix_Edge.hxx>
#include <GCPnts_AbscissaPoint.hxx>
#include <GCPnts_TangentialDeflection.hxx>
#include <GeomAPI_IntSS.hxx>
#include <OSD_Parallel.hxx>
#include <TopAbs.hxx>
#include <Geom_Surface.hxx>
#include <TopoDS_Iterator.hxx>
#include <gp_Mat.hxx>
#include <array>
#include <set>

extern "C" int noshape_should_break();

#include "offset_quad.hpp"
#include "shell_sheets.hpp"
#include "shell_smooth.hpp"

namespace noshape {

// The way this thread's last shell was built ("regions", "offset", "slabs").
thread_local const char* t_shell_path = "";
rust::String             last_shell_path() { return rust::String(t_shell_path); }

rust::Vec<double> shell_wall_distances(const OcShape& face, rust::Slice<const double> points, bool threads)
{
  std::vector<gp_Pnt> at;
  for (size_t i = 0; i + 2 < points.size(); i += 3)
    at.emplace_back(points[i], points[i + 1], points[i + 2]);
  rust::Vec<double> out;
  for (const double d : sheet_distances(as_face(face.shape, "face"), at, threads))
    out.push_back(d);
  return out;
}
// The steps of work this thread's last slab route took (by_slabs_retried).
thread_local uint64_t t_last_slab_work = 0;
uint64_t              last_slab_work() { return t_last_slab_work; }
// The ways op_shell_solid tried, in order, and the steps its offset sheets took.
thread_local std::string t_shell_ways;
rust::String             last_shell_ways() { return rust::String(t_shell_ways); }
thread_local uint64_t    t_last_sheet_work = 0;
uint64_t                 last_sheet_work() { return t_last_sheet_work; }
// Another bound for this thread's OCCT offsets (0: the usual one), for a test.
thread_local uint64_t    t_offset_work = 0;
void                     set_offset_work(uint64_t steps) { t_offset_work = steps; }

namespace quad {
double distance_from_surface(const BRepAdaptor_Surface& s, const gp_XYZ& p);
}

namespace {

// An OCCT Boolean of `a` and `b` built under the thread's cancel / budget
// indicator, so a budget stops it by throwing (its memory freed) rather than
// by the timer's jump (MEM-RUNAWAY-508).
template <class Op>
void build_stoppable(Op& op, const TopoDS_Shape& a, const TopoDS_Shape& b)
{
  TopTools_ListOfShape x, y;
  x.Append(a);
  y.Append(b);
  op.SetArguments(x);
  op.SetTools(y);
  op.Build(new_cancel_indicator()->Start());
}

using HHist = occ::handle<BRepTools_History>;

double volume_of(const TopoDS_Shape& s)
{
  return volume_props(s).Mass();
}

// A volume to 1e-3 (OCCT's adaptive integral at that tolerance), for sanity checks: a hose's walls in 1.6 ms, where
// OCCT's plain integral took 51 and volume_of's segmented one ~90.
double rough_volume_of(const TopoDS_Shape& s)
{
  GProp_GProps g;
  BRepGProp::VolumeProperties(s, g, 1e-3, true);
  return g.Mass();
}

// rough_volume_of with its closed shells' faces integrated on threads of their own, from one origin (as OCCT's, the
// vertices' mean), where one is free-form: an offset loft's wall, 56 ms on one. (Planes, cylinders, cones, spheres
// and tori alone on one: quick, and a loaded machine's pool took longer to wake, c2-bottle-split's 3 -> 6-11 ms.)
double rough_volume_by_faces(const TopoDS_Shape& s)
{
  std::vector<TopoDS_Face> fs;
  bool                     free_form = false;
  for (TopExp_Explorer x(s, TopAbs_SHELL); x.More(); x.Next())
    if (BRep_Tool::IsClosed(x.Current()))
      for (TopExp_Explorer y(x.Current(), TopAbs_FACE); y.More(); y.Next())
        if (y.Current().Orientation() == TopAbs_FORWARD || y.Current().Orientation() == TopAbs_REVERSED)
        {
          fs.push_back(TopoDS::Face(y.Current()));
          const GeomAbs_SurfaceType k = BRepAdaptor_Surface(fs.back(), false).GetType();
          free_form = free_form || !(k == GeomAbs_Plane || k == GeomAbs_Cylinder || k == GeomAbs_Cone || k == GeomAbs_Sphere || k == GeomAbs_Torus);
        }
  if (!free_form)
    return rough_volume_of(s);
  gp_XYZ c(0, 0, 0);
  int    n = 0;
  for (TopExp_Explorer x(s, TopAbs_VERTEX); x.More(); x.Next(), ++n)
    c += BRep_Tool::Pnt(TopoDS::Vertex(x.Current())).XYZ();
  const gp_Pnt        o(n > 0 ? c / n : c);
  std::vector<double> v(fs.size(), 0);
  OSD_Parallel::For(0, static_cast<int>(fs.size()), [&](int i) {
    const TopoDS_Face& f = fs[(size_t)i];
    TopLoc_Location    l;
    if (BRep_Tool::Surface(f, l).IsNull())
      return;
    BRepGProp_Face   bf;
    BRepGProp_Domain bd;
    BRepGProp_Vinert g;
    g.SetLocation(o);
    bf.Load(f);
    if (f.NbChildren() != 0)
      bd.Init(f);
    g.Perform(bf, bd, 1e-3);
    v[(size_t)i] = g.Mass();
  });
  double sum = 0;
  for (const double x : v)
    sum += x;
  return sum;
}

int solid_count(const TopoDS_Shape& s)
{
  int n = 0;
  for (TopExp_Explorer e(s, TopAbs_SOLID); e.More(); e.Next())
    ++n;
  return n;
}

bool valid_solid(const TopoDS_Shape& s)
{
  return !s.IsNull() && solid_count(s) > 0 && BRepCheck_Analyzer(s).IsValid();
}

// Two faces of `s` meeting along an edge on one plane or one cylinder: a unify that left them apart. `refused`: set
// where two such faces lie on the very same surface (unify's own refusal, not their pieces' frames).
bool unmerged_neighbours(const TopoDS_Shape& s, bool* refused = nullptr)
{
  ShapeAncMap e2f;
  TopExp::MapShapesAndAncestors(s, TopAbs_EDGE, TopAbs_FACE, e2f);
  bool found = false;
  for (int i = 1; i <= e2f.Extent(); ++i)
  {
    const TopTools_ListOfShape& fs = e2f(i);
    if (fs.Extent() != 2 || fs.First().IsSame(fs.Last()))
      continue;
    const TopoDS_Face&        fa = TopoDS::Face(fs.First());
    const TopoDS_Face&        fb = TopoDS::Face(fs.Last());
    const BRepAdaptor_Surface a(fa, false), b(fb, false);
    if (a.GetType() != b.GetType())
      continue;
    const bool plane = a.GetType() == GeomAbs_Plane && a.Plane().Axis().IsParallel(b.Plane().Axis(), 1e-10) && a.Plane().Distance(b.Plane().Location()) < 1e-7;
    const bool cylinder = a.GetType() == GeomAbs_Cylinder && std::abs(a.Cylinder().Radius() - b.Cylinder().Radius()) < 1e-7 && a.Cylinder().Axis().IsParallel(b.Cylinder().Axis(), 1e-10) &&
                          gp_Lin(a.Cylinder().Axis()).Distance(b.Cylinder().Location()) < 1e-7;
    if (!plane && !cylinder)
      continue;
    if (!refused)
      return true;
    found = true;
    TopLoc_Location la, lb;
    if (BRep_Tool::Surface(fa, la) == BRep_Tool::Surface(fb, lb) && la.IsEqual(lb))
    {
      *refused = true;
      return true;
    }
  }
  return found;
}

// A compound holding one solid -> that solid.
TopoDS_Shape single_solid(const TopoDS_Shape& s)
{
  if (s.ShapeType() == TopAbs_COMPOUND && solid_count(s) == 1)
    for (TopExp_Explorer e(s, TopAbs_SOLID); e.More(); e.Next())
      return e.Current();
  return s;
}

// `s` without its tiny inside-out solids (under a hundredth of t³) beside the others: a slab construction's leftover
// (live2's weld-fillet part, Shell 3 at 5 mm on Linux: -0.001 mm³ beside the wall), never a piece of a wall.
TopoDS_Shape without_inverted_slivers(const TopoDS_Shape& s, double t)
{
  if (s.IsNull() || s.ShapeType() != TopAbs_COMPOUND || solid_count(s) < 2)
    return s;
  std::vector<TopoDS_Shape> keep;
  for (TopoDS_Iterator it(s); it.More(); it.Next())
  {
    const double v = it.Value().ShapeType() == TopAbs_SOLID ? volume_of(it.Value()) : 0.0;
    if (!(v < 0 && -v < 1e-2 * t * t * t))
      keep.push_back(it.Value());
  }
  if (keep.size() == static_cast<size_t>(s.NbChildren()) || keep.empty())
    return s;
  TopoDS_Compound c;
  BRep_Builder    B;
  B.MakeCompound(c);
  for (const TopoDS_Shape& x : keep)
    B.Add(c, x);
  return single_solid(c);
}

// Shells of an offset result as one outward-oriented solid.
TopoDS_Shape solid_of(const TopoDS_Shape& s)
{
  if (s.IsNull())
    return s;
  for (TopExp_Explorer e(s, TopAbs_SOLID); e.More(); e.Next())
  {
    TopoDS_Solid so = TopoDS::Solid(e.Current());
    BRepLib::OrientClosedSolid(so);
    return so;
  }
  BRepBuilderAPI_MakeSolid ms;
  int                      n = 0;
  for (TopExp_Explorer e(s, TopAbs_SHELL); e.More(); e.Next(), ++n)
    ms.Add(TopoDS::Shell(e.Current()));
  if (n == 0 || !ms.IsDone())
    return TopoDS_Shape();
  TopoDS_Solid so = TopoDS::Solid(ms.Shape());
  BRepLib::OrientClosedSolid(so);
  return so;
}

// The same, each of several solids for itself (a bar too thin to hollow parts the hollow in two), less the crumbs.
TopoDS_Shape solids_of(const TopoDS_Shape& s, const double crumb)
{
  std::vector<TopoDS_Shape> all;
  for (TopExp_Explorer e(s, TopAbs_SOLID); e.More(); e.Next())
    if (const TopoDS_Shape one = solid_of(e.Current()); volume_of(one) > crumb)
      all.push_back(one);
  if (all.size() < 2)
    return solid_of(s);
  const BRep_Builder B;
  TopoDS_Compound    c;
  B.MakeCompound(c);
  for (const TopoDS_Shape& one : all)
    B.Add(c, one);
  return c;
}

// Where faces of the result come from: tool face -> (face of the input, relation).
struct Source
{
  TopoDS_Shape face;
  uint8_t      rel;
};
using SourceMap = NCollection_DataMap<TopoDS_Shape, Source, TopTools_ShapeMapHasher>;

// Images of `s` through a chain of histories (null entries are skipped).
ShapeList images_through(const std::vector<HHist>& chain, const TopoDS_Shape& s)
{
  ShapeList cur;
  cur.Append(s);
  for (const HHist& h : chain)
  {
    if (h.IsNull())
      continue;
    ShapeList next;
    for (ShapeList::Iterator it(cur); it.More(); it.Next())
    {
      const ShapeList imgs = images_of(h, it.Value());
      for (ShapeList::Iterator jt(imgs); jt.More(); jt.Next())
        if (!jt.Value().IsNull())
          next.Append(jt.Value());
    }
    cur = next;
  }
  return cur;
}

// The final history (input solid -> result) from the boolean chain the
// result went through and the provenance of the tool faces.
HHist shell_history(const TopoDS_Shape& solid, const TopoDS_Shape& result,
                    const std::vector<HHist>& solid_chain, const std::vector<HHist>& tool_chain,
                    const SourceMap& sources, const std::vector<TopoDS_Shape>& removed)
{
  HHist     h = new BRepTools_History();
  ShapeIMap out;
  for (TopAbs_ShapeEnum k : {TopAbs_FACE, TopAbs_EDGE, TopAbs_VERTEX})
    TopExp::MapShapes(result, k, out);
  ShapeIMap modified; // result faces already Modified from an input face
  // Tool faces standing for an input face (a drafted face, the offset of a
  // removed face): its images even when the input face itself is cut away.
  NCollection_DataMap<TopoDS_Shape, ShapeList, TopTools_ShapeMapHasher> stand_in;
  for (SourceMap::Iterator it(sources); it.More(); it.Next())
  {
    if (it.Value().rel != REL_MODIFIED)
      continue;
    const ShapeList imgs = images_through(tool_chain, it.Key());
    for (ShapeList::Iterator jt(imgs); jt.More(); jt.Next())
      if (out.Contains(jt.Value()))
      {
        if (!stand_in.IsBound(it.Value().face))
          stand_in.Bind(it.Value().face, ShapeList());
        stand_in.ChangeFind(it.Value().face).Append(jt.Value());
      }
  }
  for (TopAbs_ShapeEnum k : {TopAbs_FACE, TopAbs_EDGE, TopAbs_VERTEX})
  {
    ShapeIMap in;
    TopExp::MapShapes(solid, k, in);
    for (int i = 1; i <= in.Extent(); ++i)
    {
      const TopoDS_Shape& s    = in(i);
      bool                live = false;
      ShapeList           imgs = images_through(solid_chain, s);
      if (const ShapeList* extra = stand_in.Seek(s))
        for (ShapeList::Iterator it(*extra); it.More(); it.Next())
          imgs.Append(it.Value());
      ShapeIMap seen;
      for (ShapeList::Iterator it(imgs); it.More(); it.Next())
      {
        if (!out.Contains(it.Value()) || seen.Contains(it.Value()))
          continue;
        seen.Add(it.Value());
        live = true;
        if (k == TopAbs_FACE)
          modified.Add(it.Value());
        if (!it.Value().IsSame(s))
          h->AddModified(s, it.Value());
      }
      if (!live)
        h->Remove(s);
    }
  }
  for (SourceMap::Iterator it(sources); it.More(); it.Next())
  {
    if (it.Value().rel == REL_MODIFIED)
      continue;
    const ShapeList imgs = images_through(tool_chain, it.Key());
    for (ShapeList::Iterator jt(imgs); jt.More(); jt.Next())
    {
      const TopoDS_Shape& img = jt.Value();
      if (out.Contains(img) && !img.IsSame(it.Value().face) && !modified.Contains(img))
        h->AddGenerated(it.Value().face, img);
    }
  }
  // Faces lying on a removed face (the rim) are Modified from it.
  if (!removed.empty())
  {
    for (TopExp_Explorer e(result, TopAbs_FACE); e.More(); e.Next())
    {
      if (modified.Contains(e.Current()))
        continue;
      const TopoDS_Face&  f = TopoDS::Face(e.Current());
      BRepAdaptor_Surface fs(f);
      // (Only a face on a removed face's kind of surface can lie on it: no area integral of the others, a hose's
      // B-spline walls 29 ms.)
      if (std::none_of(removed.begin(), removed.end(), [&](const TopoDS_Shape& r) { return BRepAdaptor_Surface(TopoDS::Face(r), false).GetType() == fs.GetType(); }))
        continue;
      GProp_GProps g;
      BRepGProp::SurfaceProperties(f, g);
      gp_Pnt c = g.CentreOfMass();
      for (const TopoDS_Shape& r : removed)
      {
        BRepAdaptor_Surface rs(TopoDS::Face(r));
        if (fs.GetType() != rs.GetType())
          continue;
        GeomAPI_ProjectPointOnSurf pr(c, BRep_Tool::Surface(TopoDS::Face(r)));
        if (pr.NbPoints() > 0 && pr.LowerDistance() < 1e-6 * (1.0 + c.XYZ().Modulus()))
        {
          if (!h->IsRemoved(r))
            h->AddModified(r, f);
          modified.Add(f);
          break;
        }
      }
    }
  }
  return h;
}

// ------------------------------------------------------------------ offset

struct Built
{
  TopoDS_Shape result;
  HHist        history;
};

bool inner_point(const TopoDS_Face& f, gp_Pnt& p, gp_Dir& n);
// How far the opened face `f` gets from the faces that stay, at 49 points of it.
static double reach_from_kept(const TopoDS_Face& f, const TopoDS_Shape& solid, const std::vector<TopoDS_Shape>& removed)
{
  BRep_Builder    bb;
  TopoDS_Compound kept;
  bb.MakeCompound(kept);
  for (TopExp_Explorer e(solid, TopAbs_FACE); e.More(); e.Next())
    if (std::none_of(removed.begin(), removed.end(), [&](const TopoDS_Shape& x) { return x.IsSame(e.Current()); }))
      bb.Add(kept, e.Current());
  double u0, u1, v0, v1, most = 0;
  BRepTools::UVBounds(f, u0, u1, v0, v1);
  const BRepAdaptor_Surface s(f);
  for (int k = 0; k < 49; ++k)
  {
    const gp_Pnt2d           uv(u0 + (u1 - u0) * ((k % 7) + 0.5) / 7, v0 + (v1 - v0) * ((k / 7) + 0.5) / 7);
    BRepClass_FaceClassifier in(f, uv, 1e-9);
    if (in.State() != TopAbs_IN)
      continue;
    const BRepExtrema_DistShapeShape d(BRepBuilderAPI_MakeVertex(s.Value(uv.X(), uv.Y())).Vertex(), kept);
    if (d.IsDone())
      most = std::max(most, d.Value());
  }
  return most;
}

// Whether `inner`, a part's inside offset, leaves out a point deeper than the wall under a kept face, further than that
// from every kept face's whole surface (a boss left solid). Only parts whose kept faces are all planes, cylinders, cones,
// spheres and tori are looked at.
static bool left_solid(const TopoDS_Shape& solid, const std::vector<TopoDS_Shape>& removed, const TopoDS_Shape& inner, double t)
{
  std::vector<BRepAdaptor_Surface> on;
  for (TopExp_Explorer e(solid, TopAbs_FACE); e.More(); e.Next())
    if (std::none_of(removed.begin(), removed.end(), [&](const TopoDS_Shape& x) { return x.IsSame(e.Current()); }))
    {
      on.emplace_back(TopoDS::Face(e.Current()));
      if (quad::distance_from_surface(on.back(), gp_XYZ()) < 0)
        return false;
    }
  BRepClass3d_SolidClassifier in_part(solid), in_hollow(inner);
  for (const BRepAdaptor_Surface& s : on)
  {
    const TopoDS_Face&      f = s.Face();
    BRepTopAdaptor_FClass2d in(f, 1e-9);
    double                  u0, u1, v0, v1;
    BRepTools::UVBounds(f, u0, u1, v0, v1);
    for (int k = 0; k < 25; ++k)
    {
      const gp_Pnt2d q(u0 + (u1 - u0) * (k % 5 + 0.5) / 5, v0 + (v1 - v0) * (k / 5 + 0.5) / 5);
      if (in.Perform(q) != TopAbs_IN)
        continue;
      gp_Pnt p;
      gp_Vec du, dv;
      s.D1(q.X(), q.Y(), p, du, dv);
      const gp_Vec n = du.Crossed(dv);
      if (n.Magnitude() < 1e-20)
        continue;
      p.Translate(n.Normalized() * ((f.Orientation() == TopAbs_REVERSED ? 1.05 : -1.05) * t));
      if (std::any_of(on.begin(), on.end(), [&](const BRepAdaptor_Surface& o) { return quad::distance_from_surface(o, p.XYZ()) < 1.01 * t; }))
        continue;
      in_part.Perform(p, 1e-7);
      if (in_part.State() != TopAbs_IN)
        continue;
      in_hollow.Perform(p, 1e-7);
      if (in_hollow.State() == TopAbs_OUT)
        return true;
    }
  }
  return false;
}

// Path 1: offset the whole solid (removed faces stay in place), then
// subtract. `sign` is -1 for an inward wall, +1 outward.
bool by_offset(const TopoDS_Shape& solid, const std::vector<TopoDS_Shape>& removed, double t,
               double sign, Built& out)
{
  const bool dbg = std::getenv("NOSHAPE_SHELL_DEBUG") != nullptr;
  auto       no  = [&](const char* why) {
    if (dbg)
      std::fprintf(stderr, "offset: %s\n", why);
    return false;
  };
  auto t_lap = std::chrono::steady_clock::now();
  auto lap   = [&](const char* what) {
    if (!dbg)
      return;
    const auto now = std::chrono::steady_clock::now();
    std::fprintf(stderr, "offset: %s %.0f ms\n", what, std::chrono::duration<double, std::milli>(now - t_lap).count());
    t_lap = now;
  };
  TopoDS_Shape offset;
  SourceMap    sources;
  try
  {
    BRepOffset_MakeOffset mo;
    mo.Initialize(solid, sign * t, 1e-6, BRepOffset_Skin, false, false, GeomAbs_Intersection);
    for (const TopoDS_Shape& f : removed)
      mo.SetOffsetOnFace(TopoDS::Face(f), 0.0);
    if (t_work != nullptr)
      t_work->between = true;
    mo.MakeOffsetShape(new_cancel_indicator()->Start());
    if (t_work != nullptr)
      t_work->between = false;
    if (!mo.IsDone() || (t_work != nullptr && t_work->hit))
      return no("BRepOffset failed");
    offset = solids_of(mo.Shape(), 1e-2 * t * t * t);
    if (offset.IsNull())
      return no("no solid");
    ShapeIMap rm;
    for (const TopoDS_Shape& f : removed)
      rm.Add(f);
    const BRepAlgo_Image& img = mo.OffsetFacesFromShapes();
    for (TopExp_Explorer e(solid, TopAbs_FACE); e.More(); e.Next())
    {
      const TopoDS_Shape& f = e.Current();
      if (!img.HasImage(f))
        continue;
      ShapeList last;
      img.LastImage(f, last);
      for (ShapeList::Iterator it(last); it.More(); it.Next())
        sources.Bind(it.Value(), Source{f, rm.Contains(f) ? (uint8_t)REL_MODIFIED : (uint8_t)REL_GENERATED});
    }
  }
  catch (const Standard_Failure&)
  {
    return no("BRepOffset threw");
  }
  lap("offset");
  const TopoDS_Shape& outer = sign < 0 ? solid : offset;
  const TopoDS_Shape& inner = sign < 0 ? offset : solid;
  BRepAlgoAPI_Cut     cut;
  build_stoppable(cut, outer, inner);
  if (cut.HasErrors() || !cut.IsDone())
    return no("cut failed");
  TopoDS_Shape r = cut.Shape();
  lap("cut");
  if (!valid_solid(r))
    return no("invalid result");
  lap("valid");
  // A correct offset lies inside the outer solid: the volumes must add up
  // (catches self-intersecting offsets that BRepCheck accepts).
  // (The inner first: an offset that came out empty fails without the others.)
  const double vi = volume_of(inner);
  // (Under a hundredth of a wall's cube, by_slabs' sliver: an offset collapsed to nothing, 3.5e-16 mm3 on shell-hang
  // Shell 5 after our Shell 3.)
  if (!(vi > 1e-2 * t * t * t))
    return no("the offset is empty");
  const double vo = volume_of(outer), vr = volume_of(r);
  lap("volumes");
  if (std::getenv("NOSHAPE_SHELL_DEBUG"))
    std::fprintf(stderr, "offset: outer %.9g inner %.9g result %.9g mm3\n", vo * 1e9, vi * 1e9, vr * 1e9);
  if (!(vi > 0 && vr > 0 && vi < vo && std::abs(vo - vi - vr) <= 1e-6 * vo))
    return no("volumes don't add up");
  // The part's own faces that stay (inward: the outside, outward: the
  // cavity) are all still there: a point inside each lies on the result. An
  // offset that is wrong but adds up loses some of them (live "kern Shell
  // bracket": a chamfer round the top, 1 mm: 12 faces, Parasolid's 34).
  {
    const TopoDS_Shape so = single_solid(r);
    ShapeIMap kept_out;
    for (const TopoDS_Shape& f : removed)
      kept_out.Add(f);
    for (TopExp_Explorer e(solid, TopAbs_FACE); e.More(); e.Next())
    {
      gp_Pnt p;
      gp_Dir n;
      if (kept_out.Contains(e.Current()) || !inner_point(TopoDS::Face(e.Current()), p, n))
        continue;
      // (On the result's boundary: its distance, not the solid classifier,
      // which calls points on a face OUT at times.)
      BRepExtrema_DistShapeShape d(BRepBuilderAPI_MakeVertex(p).Vertex(), so);
      if (!d.IsDone() || d.Value() > 1e-7)
        return no("a kept face is lost");
    }
  }
  // An opened face still there whole, far from every kept face: the offset missed the opening and shut the cavity in (a
  // cone standing out of a block's side, opened: only the block came out hollow).
  if (ShapeIMap there; sign < 0)
  {
    TopExp::MapShapes(r, TopAbs_FACE, there);
    if (std::any_of(removed.begin(), removed.end(), [&](const TopoDS_Shape& f) { return there.Contains(f) && reach_from_kept(TopoDS::Face(f), solid, removed) > 3 * t; }))
      return no("an opened face left closed");
    if (left_solid(solid, removed, inner, t))
      return no("solid deeper than its wall");
  }
  lap("kept faces");
  // Tolerances grown past a tenth of the wall merge the result's corners (bool sweep seed 1479: 1 mm on a 0.8 mm
  // wall, a 0.33 mm slot's corners run together, 4 vertices fewer than the slabs' result).
  for (TopExp_Explorer x(r, TopAbs_VERTEX); x.More(); x.Next())
    if (BRep_Tool::Tolerance(TopoDS::Vertex(x.Current())) > 0.1 * t)
      return no("tolerances past a tenth of the wall");
  // Offsets extended past a face's boundary come out as separate faces on
  // the same surface; merge them so the topology (and the names) match the
  // slab construction's.
  ShapeUpgrade_UnifySameDomain usd(r, true, true, false);
  usd.SetLinearTolerance(1e-7);
  usd.Build();
  HHist hc = cut.History(), hs = usd.History();
  r = single_solid(usd.Shape());
  lap("unify");
  out.result = r;
  // The rim is the cut image of the removed faces: no need to search for it.
  out.history = shell_history(solid, r, {hc, hs}, {hc, hs}, sources, {});
  return true;
}

// Live G50/G51: Parasolid can't shell a box whose two fillets (radius r,
// perpendicular, meeting at a mitre under the removed face) run into a 45°
// chamfer, for walls from t0 up to (not including) r: there the rim triangle
// the inner chamfer cuts off is as wide as the inner fillets (its legs,
// c − 2r + √2 t, reach 2 (r − t)). With d the signed distance from the
// fillets' corner on the removed face to the chamfer's plane (≤ 0: the
// fillets meet before the chamfer), t0 = (2 − √2)(r − d/√2). Live: chamfer
// 5 / 4 / 6 / 5 / 3 with fillet 3 / 3 / 3 / 4 / 2 fail from 2.053 / 2.344 /
// 1.760 / 3.222 / 1.466 mm (last good 2.050 / 2.341 / 1.757 / 3.219 / 1.463);
// chamfer 5 with fillet 2 (no mitre) never fails.
bool in_onshape_mitre_band(const TopoDS_Shape& solid, const std::vector<TopoDS_Shape>& removed, double t)
{
  ShapeAncMap v2f, e2f;
  TopExp::MapShapesAndAncestors(solid, TopAbs_VERTEX, TopAbs_FACE, v2f);
  TopExp::MapShapesAndAncestors(solid, TopAbs_EDGE, TopAbs_FACE, e2f);
  auto shares_edge = [&](const TopoDS_Shape& a, const TopoDS_Shape& b) {
    for (TopExp_Explorer e(a, TopAbs_EDGE); e.More(); e.Next())
      if (const ShapeList* l = e2f.Seek(e.Current()))
        for (ShapeList::Iterator it(*l); it.More(); it.Next())
          if (it.Value().IsSame(b))
            return true;
    return false;
  };
  for (const TopoDS_Shape& rf : removed)
    for (TopExp_Explorer v(rf, TopAbs_VERTEX); v.More(); v.Next())
    {
      const ShapeList* at = v2f.Seek(v.Current());
      if (at == nullptr)
        continue;
      std::vector<TopoDS_Face> cyl;
      for (ShapeList::Iterator it(*at); it.More(); it.Next())
        if (!it.Value().IsSame(rf) && BRepAdaptor_Surface(TopoDS::Face(it.Value()), false).GetType() == GeomAbs_Cylinder)
        {
          bool dup = false;
          for (const TopoDS_Face& c : cyl)
            dup = dup || c.IsSame(it.Value());
          if (!dup)
            cyl.push_back(TopoDS::Face(it.Value()));
        }
      if (cyl.size() != 2 || !shares_edge(cyl[0], cyl[1]))
        continue;
      const gp_Cylinder c1 = BRepAdaptor_Surface(cyl[0], false).Cylinder(), c2 = BRepAdaptor_Surface(cyl[1], false).Cylinder();
      const double      r  = c1.Radius();
      if (std::abs(c2.Radius() - r) > 1e-9 * r || std::abs(c1.Axis().Direction().Dot(c2.Axis().Direction())) > 1e-9)
        continue;
      // The chamfer: a plane next to both fillets, at 45° to both axes.
      for (TopExp_Explorer f(solid, TopAbs_FACE); f.More(); f.Next())
      {
        const TopoDS_Face& F = TopoDS::Face(f.Current());
        BRepAdaptor_Surface a(F, false);
        if (F.IsSame(rf) || a.GetType() != GeomAbs_Plane || !shares_edge(F, cyl[0]) || !shares_edge(F, cyl[1]))
          continue;
        gp_Dir n = a.Plane().Axis().Direction();
        if (!a.Plane().Position().Direct())
          n.Reverse();
        if (F.Orientation() == TopAbs_REVERSED)
          n.Reverse();
        if (std::abs(std::abs(n.Dot(c1.Axis().Direction())) - M_SQRT1_2) > 1e-6 || std::abs(std::abs(n.Dot(c2.Axis().Direction())) - M_SQRT1_2) > 1e-6)
          continue;
        const double d  = gp_Vec(a.Plane().Location(), BRep_Tool::Pnt(TopoDS::Vertex(v.Current()))).Dot(gp_Vec(n));
        if (d > 1e-9 * r)
          continue;
        const double t0 = (2 - M_SQRT2) * (r - d / M_SQRT2);
        if (t > t0 * (1 + 1e-9) && t < r * (1 - 1e-9))
          return true;
      }
    }
  return false;
}

// Whether a blind hole's bottom lies less than 2t above a kept face under
// it: live (behaviours "core (2026-10-27 b)", qa5 P1-5's block, 26 cases)
// fails the shell as soon as the hole's lowest flat level (the shoulder of a
// drilled tip, or a flat bottom) is less than 2t above the outer floor, its
// offset t below the cavity floor; a through hole never. (Live also fails at
// t <= ~1 when the tip cone's offset apex dips under the cavity floor: two
// points only, not ruled here.)
// Whether no removed face opens onto anything: inward, every sampled point of every removed face has the part's other
// side less than a wall's thickness behind it (live 1794: the bottom face of a 0.1 mm slab, Shell 0.5 to 3 mm inward
// all fail; Parasolid's shell has no cavity to open there).
// Whether a removed face has material a wall's depth `t` behind it somewhere (a 7 x 7 sample of the face).
bool face_has_depth(BRepClass3d_SolidClassifier& in, const TopoDS_Face& f, double t, double tol)
{
  double u0, u1, v0, v1;
  BRepTools::UVBounds(f, u0, u1, v0, v1);
  BRepAdaptor_Surface sa(f);
  const int           n = 7;
  for (int a = 0; a < n; ++a)
    for (int b = 0; b < n; ++b)
    {
      const gp_Pnt2d uv(u0 + (u1 - u0) * (a + 0.5) / n, v0 + (v1 - v0) * (b + 0.5) / n);
      if (BRepClass_FaceClassifier(f, uv, tol).State() != TopAbs_IN)
        continue;
      gp_Pnt p;
      gp_Vec du, dv;
      sa.D1(uv.X(), uv.Y(), p, du, dv);
      gp_Vec nrm = du.Crossed(dv);
      if (nrm.Magnitude() < 1e-12)
        continue;
      nrm.Normalize();
      if (f.Orientation() == TopAbs_REVERSED)
        nrm.Reverse();
      // Material all the way to a wall's depth behind it.
      bool deep = true;
      for (int k = 1; k <= 4 && deep; ++k)
      {
        in.Perform(p.Translated(nrm * (-t * k / 4.0)), tol);
        deep = in.State() == TopAbs_IN;
      }
      if (deep)
        return true;
    }
  return false;
}

std::vector<std::vector<double>> outline_crossings(const TopoDS_Face& f, double v0, double v1, int rows, double step);
constexpr double ROW_AT = 0.4731; // (of a row's height: a symmetric face has corners right at the middles)

// Whether a cavity opens at a removed face the sample above found nothing behind: a strip aslant in its (u, v) box passes
// between all 49 points. Looked for between the outlines, a wall behind the face and a wall away from every kept one.
bool opens_between_its_outlines(BRepClass3d_SolidClassifier& in, const TopoDS_Face& f, const std::vector<std::pair<TopoDS_Shape, Bnd_Box>>& kept,
                                double t, double tol)
{
  BRepAdaptor_Surface sa(f);
  double              u0, u1, v0, v1;
  BRepTools::UVBounds(f, u0, u1, v0, v1);
  size_t     last     = kept.size(); // (the kept face whose wall held the point before)
  const auto opens_at = [&](const gp_Pnt2d& uv) {
    gp_Pnt p;
    gp_Vec du, dv;
    sa.D1(uv.X(), uv.Y(), p, du, dv);
    gp_Vec nrm = du.Crossed(dv);
    if (nrm.Magnitude() < 1e-12)
      return false;
    nrm.Normalize();
    if (f.Orientation() == TopAbs_REVERSED)
      nrm.Reverse();
    const gp_Pnt        c = p.Translated(nrm * -t);
    const TopoDS_Vertex v = BRepBuilderAPI_MakeVertex(c).Vertex();
    Bnd_Box             b;
    b.Set(c);
    const auto in_wall_of = [&](size_t i) {
      if (kept[i].second.Distance(b) > t)
        return false;
      const BRepExtrema_DistShapeShape d(v, kept[i].first);
      return !d.IsDone() || d.Value() <= t * (1 + 1e-7); // (walls that just touch leave nothing between them)
    };
    if (last < kept.size() && in_wall_of(last))
      return false;
    for (size_t i = 0; i < kept.size(); ++i)
      if (i != last && in_wall_of(i))
      {
        last = i;
        return false;
      }
    for (int k = 4; k >= 1; --k) // (the dearest question last)
    {
      in.Perform(p.Translated(nrm * (-t * k / 4.0)), tol);
      if (in.State() != TopAbs_IN)
        return false;
    }
    return true;
  };
  const int                              n    = 7;
  const std::vector<std::vector<double>> rows = outline_crossings(f, v0, v1, n, t);
  for (int b = 0; b < n; ++b)
    for (size_t i = 0; rows[b].size() % 2 == 0 && i < rows[b].size(); i += 2)
      for (const double at : {0.5, 0.001, 0.999, 0.2, 0.8, 0.1, 0.9, 0.35, 0.65})
        if (opens_at({rows[b][i] + (rows[b][i + 1] - rows[b][i]) * at, v0 + (v1 - v0) * (b + ROW_AT) / n}))
          return true;
  return false;
}

// The removed faces with nothing a wall's depth behind them. Parasolid fails when none opens (live 1794); beside one
// that opens such a face opens too, the cavity running on to it (shell corpus 1b21da33's lip, live 49 faces).
std::vector<bool> shallow_openings(const TopoDS_Shape& solid, const std::vector<TopoDS_Shape>& removed, double t)
{
  BRepClass3d_SolidClassifier in(solid);
  Bnd_Box                     box;
  BRepBndLib::Add(solid, box);
  const double      tol = 1e-7 * std::sqrt(box.SquareExtent());
  std::vector<bool> shallow;
  for (const TopoDS_Shape& rf : removed)
    shallow.push_back(!face_has_depth(in, TopoDS::Face(rf), t, tol));
  if (std::find(shallow.begin(), shallow.end(), false) != shallow.end())
    return shallow;
  std::vector<std::pair<TopoDS_Shape, Bnd_Box>> kept;
  for (TopExp_Explorer x(solid, TopAbs_FACE); x.More(); x.Next())
  {
    const TopoDS_Shape& k = x.Current();
    if (std::any_of(removed.begin(), removed.end(), [&](const TopoDS_Shape& r) { return r.IsSame(k); }))
      continue;
    kept.push_back({k, {}});
    BRepBndLib::Add(k, kept.back().second);
  }
  for (size_t i = 0; i < removed.size(); ++i)
    shallow[i] = !opens_between_its_outlines(in, TopoDS::Face(removed[i]), kept, t, tol);
  return shallow;
}

// Points of a solid's faces, each with the outward area it stands for (none on an edge), and the nearest of them.
class NearestPoint
{
public:
  struct Sample
  {
    gp_XYZ p, n;
  };
  explicit NearestPoint(std::vector<Sample> s) : pts(std::move(s)), groups(pts.size()) { split(0, pts.size(), 0); }
  // The nearest one's index and its distance, if nearer than `within`.
  std::pair<int, double> at(const gp_XYZ& q, double within) const
  {
    std::pair<int, double> best{-1, within * within};
    look(q, 0, pts.size(), 0, best);
    return {best.first, std::sqrt(best.second)};
  }
  // How much of all directions from a point its faces cover from inside, by their points (all of a solid's: 1 inside, 0 outside).
  double covered(const gp_XYZ& q) const { return cover(q, 0, pts.size()) / (4 * M_PI); }
  size_t size() const { return pts.size(); }
  const gp_XYZ& point(int i) const { return pts[(size_t)i].p; }

private:
  struct Group // (the points either side of a middle one and it)
  {
    gp_XYZ c, n;
    double r = 0;
  };
  std::vector<Sample> pts;
  std::vector<Group>  groups;
  void split(size_t a, size_t b, int axis)
  {
    if (b - a < 9)
      return;
    const size_t m = (a + b) / 2;
    std::nth_element(pts.begin() + a, pts.begin() + m, pts.begin() + b, [&](const Sample& x, const Sample& y) { return x.p.Coord(axis + 1) < y.p.Coord(axis + 1); });
    Group&  g   = groups[m];
    double all = 0;
    for (size_t i = a; i < b; ++i)
    {
      const double w = pts[i].n.Modulus();
      g.c += pts[i].p * w;
      g.n += pts[i].n;
      all += w;
    }
    g.c = all > 0 ? g.c / all : pts[m].p;
    for (size_t i = a; i < b; ++i)
      g.r = std::max(g.r, (pts[i].p - g.c).Modulus());
    split(a, m, (axis + 1) % 3);
    split(m + 1, b, (axis + 1) % 3);
  }
  // (Points far off for their spread as one.)
  double cover(const gp_XYZ& q, size_t a, size_t b) const
  {
    const auto of = [&](const gp_XYZ& p, const gp_XYZ& n) {
      const gp_XYZ d = p - q;
      const double l = d.SquareModulus();
      return l > 0 ? d.Dot(n) / (l * std::sqrt(l)) : 0;
    };
    double w = 0;
    if (b - a < 9)
    {
      for (size_t i = a; i < b; ++i)
        w += of(pts[i].p, pts[i].n);
      return w;
    }
    const size_t m = (a + b) / 2;
    if (const Group& g = groups[m]; (g.c - q).SquareModulus() > 6.25 * g.r * g.r)
      return of(g.c, g.n);
    return cover(q, a, m) + of(pts[m].p, pts[m].n) + cover(q, m + 1, b);
  }
  void look(const gp_XYZ& q, size_t a, size_t b, int axis, std::pair<int, double>& best) const
  {
    const auto one = [&](size_t i) {
      if (const double d = (pts[i].p - q).SquareModulus(); d < best.second)
        best = {(int)i, d};
    };
    if (b - a < 9)
    {
      for (size_t i = a; i < b; ++i)
        one(i);
      return;
    }
    const size_t m = (a + b) / 2;
    const double off = q.Coord(axis + 1) - pts[m].p.Coord(axis + 1);
    one(m);
    look(q, off < 0 ? a : m + 1, off < 0 ? m : b, (axis + 1) % 3, best);
    if (off * off < best.second)
      look(q, off < 0 ? m + 1 : a, off < 0 ? b : m, (axis + 1) % 3, best);
  }
};

// Where each of `rows` rows of face f's (u, v) crosses its outline, in order: between the first and second of them the face is, and so on.
std::vector<std::vector<double>> outline_crossings(const TopoDS_Face& f, double v0, double v1, int rows, double step)
{
  std::vector<std::vector<double>> at(rows);
  const double                     h = (v1 - v0) / rows;
  for (TopExp_Explorer x(f, TopAbs_EDGE); x.More(); x.Next())
  {
    double                     a, b;
    const TopoDS_Edge&         e = TopoDS::Edge(x.Current());
    if (e.Orientation() == TopAbs_INTERNAL || e.Orientation() == TopAbs_EXTERNAL)
      continue;
    const Handle(Geom2d_Curve) c = BRep_Tool::CurveOnSurface(e, f, a, b);
    if (c.IsNull())
      continue;
    const Geom2dAdaptor_Curve g(c, a, b);
    const int                 n = g.GetType() == GeomAbs_Line ? 1 : BRep_Tool::Degenerated(e) ? 1 : 16 + (int)std::min(1000.0, 4 * GCPnts_AbscissaPoint::Length(BRepAdaptor_Curve(e)) / step);
    gp_Pnt2d                  p = g.Value(a);
    for (int k = 1; k <= n; ++k)
    {
      const gp_Pnt2d q  = g.Value(a + (b - a) * k / n);
      const gp_Pnt2d lo = p.Y() < q.Y() ? p : q, hi = p.Y() < q.Y() ? q : p;
      p = q;
      if (!(hi.Y() > lo.Y()))
        continue;
      // (A row through an end counts for the piece above it.)
      for (int i = std::max(0, (int)((lo.Y() - v0) / h - ROW_AT)); i < rows && v0 + h * (i + ROW_AT) < hi.Y(); ++i)
        if (const double v = v0 + h * (i + ROW_AT); v >= lo.Y())
          at[i].push_back(lo.X() + (hi.X() - lo.X()) * (v - lo.Y()) / (hi.Y() - lo.Y()));
    }
  }
  for (std::vector<double>& row : at)
    std::sort(row.begin(), row.end());
  return at;
}

// Points of face f about `step` apart in space (half again where a uv step runs longer than the derivatives sampled) with
// the area each stands for, its edges' too; false where there would be more than `most`.
bool face_samples(const TopoDS_Face& f, double step, size_t most, std::vector<NearestPoint::Sample>& out)
{
  const BRepAdaptor_Surface s(f);
  double                    u0, u1, v0, v1;
  BRepTools::UVBounds(f, u0, u1, v0, v1);
  double lu = 0, lv = 0;
  for (int a = 0; a <= 8; ++a)
    for (int b = 0; b <= 8; ++b)
    {
      gp_Pnt p;
      gp_Vec du, dv;
      s.D1(u0 + (u1 - u0) * a / 8, v0 + (v1 - v0) * b / 8, p, du, dv);
      lu = std::max(lu, du.Magnitude());
      lv = std::max(lv, dv.Magnitude());
    }
  const double nu = std::max(1.0, std::ceil(lu * (u1 - u0) / step)), nv = std::max(1.0, std::ceil(lv * (v1 - v0) / step));
  if (!(nu * nv <= (double)most))
    return false;
  const std::vector<std::vector<double>> rows = outline_crossings(f, v0, v1, (int)nv, step);
  const double                           way  = f.Orientation() == TopAbs_REVERSED ? -1 : 1;
  const double                           part = way * (u1 - u0) / nu * (v1 - v0) / nv;
  for (int b = 0; b < (int)nv; ++b)
  {
    const std::vector<double>& row = rows[b];
    if (row.size() % 2 != 0)
      return false;
    for (int a = 0; a < (int)nu; ++a)
    {
      const double u = u0 + (u1 - u0) * (a + 0.5) / nu;
      if ((std::lower_bound(row.begin(), row.end(), u) - row.begin()) % 2 == 0)
        continue;
      gp_Pnt p;
      gp_Vec du, dv;
      s.D1(u, v0 + (v1 - v0) * (b + ROW_AT) / nv, p, du, dv);
      out.push_back({p.XYZ(), du.XYZ().Crossed(dv.XYZ()) * part});
    }
  }
  for (TopExp_Explorer x(f, TopAbs_EDGE); x.More(); x.Next())
  {
    const TopoDS_Edge& e = TopoDS::Edge(x.Current());
    if (BRep_Tool::Degenerated(e))
      continue;
    const BRepAdaptor_Curve c(e);
    const double            n = std::ceil(GCPnts_AbscissaPoint::Length(c) / step);
    if (!(n >= 0) || n > (double)most)
      return false;
    for (int k = 0; k <= (int)n; ++k)
      out.push_back({c.Value(c.FirstParameter() + (c.LastParameter() - c.FirstParameter()) * k / std::max(n, 1.0)).XYZ(), gp_XYZ()});
  }
  return true;
}

// A solid's faces by their own surfaces, planes, cylinders, cones, spheres and tori: how far a point is from them, and
// whether a box lies all over within a wall of the kept ones (points of them miss that on a large plate).
class ExactFaces
{
public:
  // None where a face is of another kind.
  static std::optional<ExactFaces> of(const TopoDS_Shape& solid, const ShapeIMap& removed, double step)
  {
    ExactFaces all;
    all.step_ = step;
    all.tol_  = 1e-5 * step + 1e-9;
    for (TopExp_Explorer x(solid, TopAbs_FACE); x.More(); x.Next())
    {
      const TopoDS_Face&  f = TopoDS::Face(x.Current());
      BRepAdaptor_Surface s(f);
      if (s.GetType() > GeomAbs_Torus)
        return {};
      Bnd_Box box;
      if (s.GetType() == GeomAbs_Torus)
        BRepBndLib::Add(f, box, false); // (the tightest box of a torus is searched for, 30 ms a face)
      else
        BRepBndLib::AddOptimal(f, box, false, false);
      if (box.IsVoid())
        return {};
      const double gap = box.GetGap();
      Face         face{f, s, {}, {}, {}, box.CornerMin().XYZ() + gp_XYZ(gap, gap, gap), box.CornerMax().XYZ() - gp_XYZ(gap, gap, gap),
                f.Orientation() == TopAbs_REVERSED ? -1.0 : 1.0, !removed.Contains(f)};
      for (TopExp_Explorer y(f, TopAbs_EDGE); y.More(); y.Next())
        if (const TopoDS_Edge& e = TopoDS::Edge(y.Current()); !BRep_Tool::Degenerated(e))
        {
          const BRepAdaptor_Curve c(e);
          face.edges.push_back({c, c.Value(c.FirstParameter()).XYZ(), c.Value(c.LastParameter()).XYZ(), BRep_Tool::IsClosed(e, f)});
        }
      if (s.GetType() == GeomAbs_Plane)
        for (int k = 1; k <= 3; ++k)
          if (std::abs(s.Plane().Axis().Direction().Coord(k)) > 1 - 1e-12)
            all.cuts_[k - 1].push_back(s.Plane().Location().Coord(k));
      all.faces_.push_back(std::move(face));
    }
    for (size_t i = 0; i < all.faces_.size(); ++i)
      if (all.faces_[i].kept)
        all.stack(i);
    return all;
  }
  struct Near
  {
    double kept_most = 1e100, kept_least = 1e100; // (between which its distance from the kept faces is)
    double least = 1e100;                         // (no face is nearer)
    int    way   = 0;                             // (outside 1, inside -1, 0 where it can't tell)
  };
  std::pair<gp_XYZ, gp_XYZ> box() const
  {
    gp_XYZ lo(1e100, 1e100, 1e100), hi(-1e100, -1e100, -1e100);
    for (const Face& f : faces_)
      for (int k = 1; k <= 3; ++k)
      {
        lo.SetCoord(k, std::min(lo.Coord(k), f.lo.Coord(k)));
        hi.SetCoord(k, std::max(hi.Coord(k), f.hi.Coord(k)));
      }
    return {lo, hi};
  }
  // (None where a face's outline is too long for points `step` apart.)
  std::optional<Near> at(const gp_XYZ& c, size_t& work)
  {
    Near                                   n;
    double                                 most = 1e100;
    std::vector<std::pair<double, double>> seen; // (no nearer than, the cosine to the face's outside)
    for (Face& f : faces_)
    {
      gp_XYZ out;
      for (int k = 1; k <= 3; ++k)
        out.SetCoord(k, std::max({f.lo.Coord(k) - c.Coord(k), c.Coord(k) - f.hi.Coord(k), 0.0}));
      const double box = out.Modulus();
      if (box > most && (!f.kept || box > n.kept_most))
        continue;
      work += 60;
      double upto, from;
      gp_XYZ p;
      if (const auto q = foot(f, c))
      {
        p    = f.s.Value(q->X(), q->Y()).XYZ();
        upto = from = (c - p).Modulus();
      }
      // (Off the face's inside: its outline is nearest.)
      else
      {
        if (!f.outline && !draw(f))
          return {};
        const auto [k, d] = f.outline->at(c, 1e50);
        if (k < 0)
          continue;
        p    = f.outline->point(k);
        upto = d;
        from = std::max(0.0, d - 0.51 * step_);
      }
      const gp_XYZ way = outside(f, p);
      seen.push_back({from, upto > 0 ? (c - p).Dot(way) / upto : 0});
      if (way.SquareModulus() < 0.5) // (at a cone's tip: it can't tell)
        seen.back() = {from, 1}, seen.push_back({from, -1});
      if (f.kept)
      {
        n.kept_most  = std::min(n.kept_most, upto);
        n.kept_least = std::min(n.kept_least, from);
      }
      n.least = std::min(n.least, from);
      most    = std::min(most, upto);
    }
    // (Of all faces that may meet in the nearest point: a point in front of every one is outside, one behind every one
    // inside: the areas of the cone they are there, each times its cosine, add up to that side's sign.)
    double lo = 1, hi = -1;
    for (const auto& [from, cosine] : seen)
      if (from <= most)
        lo = std::min(lo, cosine), hi = std::max(hi, cosine);
    n.way = lo > -0.02 && hi > 0.3 ? 1 : hi < 0.02 && lo < -0.3 ? -1 : 0;
    return n;
  }
  // Whether the solid's every point in the box round `c` (`r` half its sides) lies within `t` of a kept face, by parallel
  // planes, or cylinders or spheres round one middle, together. The way straight from a point of the solid to such a face's
  // surface ends on the face or leaves the solid before, through a kept face as near, unless a removed one lies on
  // it; and past the face's outline the surface lies outside where no other face near reaches in front of it.
  bool cover(const gp_XYZ& c, const gp_XYZ& r, double t, size_t& work)
  {
    for (Stack& g : stacks_)
    {
      const bool   flat = g.kind == GeomAbs_Plane, round = g.kind == GeomAbs_Cylinder;
      const gp_XYZ to = c - g.at;
      gp_XYZ       along; // (how much of each axis lies along the way to the surface, at most)
      for (int k = 1; k <= 3; ++k)
        along.SetCoord(k, flat ? std::abs(g.way.Coord(k)) : round ? std::sqrt(std::max(0.0, 1 - g.way.Coord(k) * g.way.Coord(k))) : 1.0);
      const double x = flat ? to.Dot(g.way) : round ? to.Crossed(g.way).Modulus() : to.Modulus();
      const double e = flat ? r.Dot(along) : gp_XYZ(r.X() * along.X(), r.Y() * along.Y(), r.Z() * along.Z()).Modulus();
      if (!flat && x < 1.01 * e)
        continue;
      std::vector<std::pair<double, double>> over;
      for (const auto& [height, i, front] : g.faces)
      {
        const double off = std::abs(height - x) + e;
        if (off >= t + 2 * e)
          continue;
        work += 20 + faces_.size();
        if (!meets(g, faces_[i], c, r))
          continue;
        double deep = t; // (how far behind the face no removed one lies)
        for (size_t j = 0; j < faces_.size() && deep > 0; ++j)
        {
          const Face& o = faces_[j];
          bool        by = j != i;
          for (int k = 1; k <= 3 && by; ++k)
          {
            const double m = r.Coord(k) + off * along.Coord(k) - tol_;
            by = o.lo.Coord(k) < c.Coord(k) + m && o.hi.Coord(k) > c.Coord(k) - m;
          }
          if (!by)
            continue;
          work += 20;
          const auto [low, high] = heights(g, j);
          const double before    = front > 0 ? high - height : height - low; // (in front of the face)
          if (before > tol_)
            deep = 0;
          else if (!o.kept && !sideways(g, o))
            deep = std::min(deep, front > 0 ? height - high : low - height);
        }
        if (deep > 0)
          over.push_back(front > 0 ? std::pair(height - deep, height + t) : std::pair(height - t, height + deep));
      }
      std::sort(over.begin(), over.end());
      double upto = x - e + tol_;
      for (const auto& [a, b] : over)
        if (a <= upto)
          upto = std::max(upto, b);
      if (upto >= x + e - tol_)
        return true;
    }
    return false;
  }
  // Where a box is best cut across its longest side: at a plane face's own place, else in the middle.
  std::pair<int, double> cut(const gp_XYZ& c, const gp_XYZ& r) const
  {
    int k = r.X() >= r.Y() && r.X() >= r.Z() ? 1 : r.Y() >= r.Z() ? 2 : 3;
    double at = c.Coord(k), off = r.Coord(k) * 0.98;
    for (double v : cuts_[k - 1])
      if (std::abs(v - c.Coord(k)) < off)
        at = v, off = std::abs(v - c.Coord(k));
    return {k, at};
  }

private:
  struct Edge
  {
    BRepAdaptor_Curve c;
    gp_XYZ            a, b;
    bool              seam;
  };
  struct Face
  {
    TopoDS_Face                              face;
    BRepAdaptor_Surface                      s;
    std::vector<Edge>                        edges;
    std::unique_ptr<BRepTopAdaptor_FClass2d> in;      // (made when asked for first)
    std::unique_ptr<NearestPoint>            outline; // (this too)
    gp_XYZ                                   lo, hi;
    double                                   side;
    bool                                     kept;
  };
  struct Level
  {
    double height;
    size_t face;
    int    front; // (which way its outside looks)
  };
  struct Stack // (kept faces side by side, by their height along `way`, or their radius)
  {
    GeomAbs_SurfaceType                                   kind;
    gp_XYZ                                                at, way;
    std::vector<Level>                                    faces;
    std::vector<std::optional<std::pair<double, double>>> heights; // (of all faces)
  };
  std::vector<Face>                  faces_;
  std::vector<Stack>                 stacks_;
  std::array<std::vector<double>, 3> cuts_;
  double                             step_ = 0, tol_ = 0;
  size_t                             drawn_ = 0;

  bool draw(Face& f)
  {
    std::vector<NearestPoint::Sample> outline;
    for (const Edge& e : f.edges)
    {
      if (e.seam)
        continue;
      const double p0 = e.c.FirstParameter(), p1 = e.c.LastParameter();
      const size_t from = outline.size();
      // (More where the parameter runs unevenly: none two farther apart than `step`.)
      double apart = 2 * step_;
      for (double n = std::max(1.0, std::ceil(GCPnts_AbscissaPoint::Length(e.c) / step_)); apart > step_ * 1.001; n *= 2)
      {
        if (!(n > 0) || drawn_ + n > 200000)
          return false;
        outline.resize(from);
        apart = 0;
        for (int k = 0; k <= (int)n; ++k)
        {
          outline.push_back({e.c.Value(p0 + (p1 - p0) * k / n).XYZ(), gp_XYZ()});
          if (k > 0)
            apart = std::max(apart, (outline.back().p - outline[outline.size() - 2].p).Modulus());
        }
      }
      drawn_ += outline.size() - from;
    }
    f.outline = std::make_unique<NearestPoint>(std::move(outline));
    return true;
  }
  static gp_Pnt2d along(const Face& f, const gp_XYZ& c)
  {
    double u = 0, v = 0;
    switch (f.s.GetType())
    {
      case GeomAbs_Plane: ElSLib::Parameters(f.s.Plane(), c, u, v); break;
      case GeomAbs_Cylinder: ElSLib::Parameters(f.s.Cylinder(), c, u, v); break;
      case GeomAbs_Cone: ElSLib::Parameters(f.s.Cone(), c, u, v); break;
      case GeomAbs_Sphere: ElSLib::Parameters(f.s.Sphere(), c, u, v); break;
      default: ElSLib::Parameters(f.s.Torus(), c, u, v); break;
    }
    return {u, v};
  }
  static std::optional<gp_Pnt2d> foot(Face& f, const gp_XYZ& c)
  {
    if (!f.in)
      f.in = std::make_unique<BRepTopAdaptor_FClass2d>(f.face, 1e-9);
    const gp_Pnt2d q = along(f, c);
    return f.in->Perform(q) == TopAbs_IN ? std::optional(q) : std::nullopt;
  }
  // The way out of the solid at a face's point (none at a cone's tip).
  static gp_XYZ outside(const Face& f, const gp_XYZ& p)
  {
    const gp_Pnt2d q = along(f, p);
    gp_Pnt         at;
    gp_Vec         du, dv;
    f.s.D1(q.X(), q.Y(), at, du, dv);
    const gp_XYZ n = du.XYZ().Crossed(dv.XYZ()) * f.side;
    return n.Modulus() > 1e-9 * du.Magnitude() * dv.Magnitude() && n.Modulus() > 0 ? n / n.Modulus() : gp_XYZ();
  }
  static double height(const Stack& g, const gp_XYZ& p)
  {
    const gp_XYZ to = p - g.at;
    return g.kind == GeomAbs_Plane ? to.Dot(g.way) : g.kind == GeomAbs_Cylinder ? to.Crossed(g.way).Modulus() : to.Modulus();
  }
  // Whether a point of the face lies straight over or under a point of the box.
  static bool meets(const Stack& g, Face& f, const gp_XYZ& c, const gp_XYZ& r)
  {
    if (foot(f, c))
      return true;
    for (const Edge& e : f.edges)
      for (const gp_XYZ& p : {e.a, e.b})
      {
        gp_XYZ way = g.way;
        if (g.kind != GeomAbs_Plane)
        {
          way = p - g.at;
          if (g.kind == GeomAbs_Cylinder)
            way -= g.way * way.Dot(g.way);
        }
        const double h = height(g, p);
        if (g.kind != GeomAbs_Plane && h < 1e-9)
          continue;
        double from = g.kind == GeomAbs_Plane ? -1e100 : -1, upto = 1e100; // (not past the middle)
        for (int k = 1; k <= 3; ++k)
        {
          const double off = c.Coord(k) - p.Coord(k), w = way.Coord(k);
          if (std::abs(w) < 1e-12)
          {
            if (std::abs(off) > r.Coord(k))
              upto = -1e100;
            continue;
          }
          const double a = (off - r.Coord(k)) / w, b = (off + r.Coord(k)) / w;
          from = std::max(from, std::min(a, b));
          upto = std::min(upto, std::max(a, b));
        }
        if (from <= upto)
          return true;
      }
    return false;
  }
  // Whether the ways straight to the stack's surfaces run along the face, never through it.
  static bool sideways(const Stack& g, const Face& o)
  {
    const GeomAbs_SurfaceType kind = o.s.GetType();
    if (g.kind == GeomAbs_Plane)
      return kind == GeomAbs_Plane      ? std::abs(o.s.Plane().Axis().Direction().XYZ().Dot(g.way)) < 1e-9
             : kind == GeomAbs_Cylinder ? o.s.Cylinder().Axis().Direction().XYZ().Crossed(g.way).Modulus() < 1e-9
                                        : false;
    if (kind != GeomAbs_Plane)
      return false;
    const gp_Pln p       = o.s.Plane();
    const gp_XYZ n       = p.Axis().Direction().XYZ();
    const bool   through = std::abs((g.at - p.Location().XYZ()).Dot(n)) < 1e-7;
    return g.kind == GeomAbs_Sphere ? through : n.Crossed(g.way).Modulus() < 1e-9 || (through && std::abs(n.Dot(g.way)) < 1e-9);
  }
  // Between which heights (or radii) of the stack a face lies, at most.
  std::pair<double, double> heights(Stack& g, size_t j)
  {
    if (g.heights.empty())
      g.heights.resize(faces_.size());
    if (!g.heights[j])
      g.heights[j] = reach(g, faces_[j]);
    return *g.heights[j];
  }
  std::pair<double, double> reach(const Stack& g, Face& o) const
  {
    const std::pair<double, double> any{g.kind == GeomAbs_Plane ? -1e100 : 0.0, 1e100};
    const GeomAbs_SurfaceType       kind = o.s.GetType();
    const auto same_axis = [&](const gp_Ax1& a) {
      return a.Direction().XYZ().Crossed(g.way).Modulus() < 1e-9 && (g.kind == GeomAbs_Plane || height(g, a.Location().XYZ()) < 1e-7);
    };
    double least = 1e100;
    if (g.kind == GeomAbs_Plane)
    {
      if (kind != GeomAbs_Plane && !(kind == GeomAbs_Cylinder && same_axis(o.s.Cylinder().Axis())))
      {
        const gp_XYZ mid = (o.lo + o.hi) / 2 - g.at, r = (o.hi - o.lo) / 2;
        const double e   = r.X() * std::abs(g.way.X()) + r.Y() * std::abs(g.way.Y()) + r.Z() * std::abs(g.way.Z());
        return {mid.Dot(g.way) - e, mid.Dot(g.way) + e};
      }
    }
    else if (kind == GeomAbs_Plane)
    {
      const gp_Pln p = o.s.Plane();
      const gp_XYZ n = p.Axis().Direction().XYZ();
      const double d = (g.at - p.Location().XYZ()).Dot(n);
      if (g.kind == GeomAbs_Sphere || std::abs(n.Dot(g.way)) < 1e-9)
        least = std::abs(d);
      else if (n.Crossed(g.way).Modulus() < 1e-9)
      {
        if (foot(o, g.at - n * d))
          least = 0;
      }
      else
        return any;
    }
    else if (g.kind == GeomAbs_Sphere)
    {
      if (kind != GeomAbs_Sphere || height(g, o.s.Sphere().Location().XYZ()) > 1e-7)
        return any;
      return {o.s.Sphere().Radius(), o.s.Sphere().Radius()};
    }
    else if (!(kind == GeomAbs_Cylinder && same_axis(o.s.Cylinder().Axis())) && !(kind == GeomAbs_Cone && same_axis(o.s.Cone().Axis())))
      return any;
    double lo = 1e100, hi = -1e100;
    for (const Edge& e : o.edges)
    {
      const auto take = [&](double a, double b) { lo = std::min(lo, a), hi = std::max(hi, b); };
      const double a = height(g, e.a), b = height(g, e.b);
      if (e.c.GetType() == GeomAbs_Line)
      {
        double low = std::min(a, b);
        if (const gp_XYZ d = e.b - e.a; g.kind != GeomAbs_Plane && d.SquareModulus() > 0)
        {
          const gp_XYZ flat = g.kind == GeomAbs_Cylinder ? d - g.way * d.Dot(g.way) : d;
          if (flat.SquareModulus() > 1e-18 * d.SquareModulus())
            low = height(g, e.a + d * std::clamp((g.at - e.a).Dot(flat) / flat.SquareModulus(), 0.0, 1.0));
        }
        take(low, std::max(a, b));
      }
      else if (e.c.GetType() == GeomAbs_Circle)
      {
        const gp_Circ c = e.c.Circle();
        const double  m = height(g, c.Location().XYZ()), tilt = c.Axis().Direction().XYZ().Crossed(g.way).Modulus();
        if (g.kind == GeomAbs_Plane)
          take(m - c.Radius() * tilt, m + c.Radius() * tilt);
        else if (g.kind == GeomAbs_Cylinder && tilt > 1e-9)
          take(0, m + c.Radius());
        else
          take(std::abs(m - c.Radius()), m + c.Radius());
      }
      else
        return any;
    }
    return hi < lo ? any : std::pair(std::min(lo, least), hi);
  }
  void stack(size_t i)
  {
    const BRepAdaptor_Surface& s    = faces_[i].s;
    const GeomAbs_SurfaceType  kind = s.GetType();
    if ((kind != GeomAbs_Plane && kind != GeomAbs_Cylinder && kind != GeomAbs_Sphere) || faces_[i].edges.empty())
      return;
    const bool   flat = kind == GeomAbs_Plane, round = kind == GeomAbs_Cylinder;
    const gp_XYZ at   = (flat ? s.Plane().Location() : round ? s.Cylinder().Location() : s.Sphere().Location()).XYZ();
    const gp_XYZ way  = flat ? s.Plane().Axis().Direction().XYZ() : round ? s.Cylinder().Axis().Direction().XYZ() : gp_XYZ(0, 0, 1);
    size_t       n    = 0;
    for (; n < stacks_.size(); ++n)
      if (const Stack& g = stacks_[n]; g.kind == kind && (!(flat || round) || way.Crossed(g.way).Modulus() < 1e-9) && (flat || height(g, at) < 1e-7))
        break;
    if (n == stacks_.size())
      stacks_.push_back({kind, at, way, {}, {}});
    Stack&       g  = stacks_[n];
    const gp_XYZ p  = s.Value((s.FirstUParameter() + s.LastUParameter()) / 2, (s.FirstVParameter() + s.LastVParameter()) / 2).XYZ();
    gp_XYZ       to = flat ? g.way : p - g.at;
    if (round)
      to -= g.way * to.Dot(g.way);
    g.faces.push_back({height(g, p), i, outside(faces_[i], p).Dot(to) > 0 ? 1 : -1});
  }
};

// `walls_fill_part` by the faces' own surfaces; none where it can't tell in `most_work`.
std::optional<bool> exact_walls_fill_part(const TopoDS_Shape& solid, const ShapeIMap& removed, double t, size_t most_work)
{
  std::optional<ExactFaces> faces = ExactFaces::of(solid, removed, t / 6);
  if (!faces)
    return {};
  const auto [lo, hi] = faces->box();
  // (A hair less than a wall, so that walls that only touch don't count.)
  const double wall = t * (1 - 1e-5);
  struct Box
  {
    gp_XYZ c, r; // (its middle, half its sides)
    bool   inside;
  };
  struct Ball // (off all faces, outside or inside as its middle is)
  {
    gp_XYZ c;
    double r   = 0;
    int    way = 0;
  };
  std::array<Ball, 512> told_of;
  size_t                balls = 0, work = 0;
  std::vector<Box>      boxes{{(lo + hi) / 2, (hi - lo) / 2, false}}, next;
  while (!boxes.empty())
  {
    next.clear();
    for (const Box& c : boxes)
    {
      const double half = c.r.Modulus();
      if ((work += 100) > most_work)
        return {};
      if (faces->cover(c.c, c.r, wall, work))
        continue;
      const auto near_ = faces->at(c.c, work);
      if (!near_)
        return {};
      const ExactFaces::Near& d = *near_;
      if (d.kept_most + half < wall)
        continue;
      bool inside = c.inside;
      if (!inside && d.least > 1e-3 * t)
      {
        int way = d.way;
        for (size_t i = 1; i <= std::min(balls, told_of.size()) && way == 0; ++i)
          if (const Ball& b = told_of[(balls - i) % told_of.size()]; (c.c - b.c).SquareModulus() < (b.r + d.least) * (b.r + d.least))
            way = b.way;
        if (way != 0)
          told_of[balls++ % told_of.size()] = {c.c, d.least, way};
        if (way > 0 && d.least > half)
          continue;
        inside = way < 0 && d.least > half;
        if (way < 0 && d.kept_least > t)
          return false;
      }
      else if (inside && d.kept_least > t)
        return false;
      const auto [k, at] = faces->cut(c.c, c.r);
      if (c.r.Coord(k) < 0.02 * t)
        return {};
      const double from = c.c.Coord(k) - c.r.Coord(k), upto = c.c.Coord(k) + c.r.Coord(k);
      for (const auto& [a, b] : {std::pair(from, at), std::pair(at, upto)})
      {
        Box part = c;
        part.c.SetCoord(k, (a + b) / 2);
        part.r.SetCoord(k, (b - a) / 2);
        part.inside = inside;
        next.push_back(part);
      }
    }
    boxes.swap(next);
  }
  return true;
}

// Whether an inward shell's walls fill the part: no point of it is a wall away from every kept face, so nothing is left to
// hollow (live c82c: a tray of 0.5 mm walls at 12 mm, "Could not shell part with selections."; a cube from half its width, live
// 1765; motor-mount-jack at 2 mm took the slabs a minute). Cubes over the part, halved until each is seen to be outside, or within a wall of a kept face's point
// all over; one inside and farther from all of them ends it. False wherever it can't tell.
bool walls_fill_part(const TopoDS_Shape& solid, const std::vector<TopoDS_Shape>& removed, double t, size_t most_work, bool by_surfaces = true)
{
  ShapeIMap rm;
  for (const TopoDS_Shape& f : removed)
    rm.Add(f);
  Bnd_Box box;
  BRepBndLib::Add(solid, box);
  double x0, y0, z0, x1, y1, z1;
  box.Get(x0, y0, z0, x1, y1, z1);
  const double side = std::max({x1 - x0, y1 - y0, z1 - z0});
  // (Points half a wall apart find a part's usual hollow in a few ms; nearer ones see the walls fill it.)
  size_t work = 0;
  // Whether they do as far as points `step` apart tell; none where they don't.
  const auto by_points = [&](double step, size_t most) -> std::optional<bool> {
    std::vector<NearestPoint::Sample> kept, gone;
    for (TopExp_Explorer x(solid, TopAbs_FACE); x.More(); x.Next())
    {
      std::vector<NearestPoint::Sample>& to = rm.Contains(x.Current()) ? gone : kept;
      if (!face_samples(TopoDS::Face(x.Current()), step, most - std::min(most, to.size()), to))
        return {};
    }
    if ((work += 25 * (kept.size() + gone.size())) > most_work)
      return {};
    const NearestPoint near_kept(std::move(kept)), near_gone(std::move(gone));
    struct Cube
    {
      gp_XYZ c;
      double r;              // (half its side)
      bool   inside = false; // (known to be, all over)
      double reach  = 1e100; // (some kept face's point is nearer than this)
    };
    struct Ball // (off all faces: outside, or inside, as its middle is; so are two that overlap)
    {
      gp_XYZ c;
      double r   = 0;
      int    way = 0;
    };
    std::array<Ball, 512> told_of;
    size_t                balls = 0;
    std::vector<Cube>     cubes{{gp_XYZ((x0 + x1) / 2, (y0 + y1) / 2, (z0 + z1) / 2), side / 2 * 1.0001}}, next;
    bool                  told = true;
    while (!cubes.empty() && told)
    {
      next.clear();
      for (const Cube& c : cubes)
      {
        const double half = c.r * std::sqrt(3.0);
        const auto [k, dk] = near_kept.at(c.c, std::min(c.reach, std::max(t, half) + 2 * step));
        if (k >= 0 && dk + half < t)
          continue;
        bool inside = c.inside;
        if (inside && dk - step > t)
          return false;
        // (Off the faces all over: inside or outside as its middle.)
        const double d = inside ? 0 : near_gone.at(c.c, dk).second;
        if (d > step && (d - step > half || dk - step > t))
        {
          int sure = 0;
          for (size_t i = 1; i <= std::min(balls, told_of.size()) && sure == 0; ++i)
            if (const Ball& b = told_of[(balls - i) % told_of.size()]; (c.c - b.c).SquareModulus() < (b.r + d - step) * (b.r + d - step))
              sure = b.way;
          if (sure == 0)
          {
            work += 1000;
            const double w = near_kept.covered(c.c) + near_gone.covered(c.c);
            sure           = w > 0.8 && w < 1.2 ? -1 : std::abs(w) < 0.2 ? 1 : 0;
          }
          if (sure < 0 && dk - step > t)
            return false;
          if (sure != 0)
            told_of[balls++ % told_of.size()] = {c.c, d - step, sure};
          if (sure > 0 && d - step > half)
            continue;
          inside = sure < 0 && d - step > half;
        }
        if (c.r < 0.02 * t || (work += 200) > most_work)
        {
          told = false;
          break;
        }
        for (int i = 0; i < 8; ++i)
          next.push_back({c.c + gp_XYZ(i & 1 ? 1 : -1, i & 2 ? 1 : -1, i & 4 ? 1 : -1) * (c.r / 2), c.r / 2, inside, k >= 0 ? (dk + half / 2) * 1.0001 : 1e100});
      }
      cubes.swap(next);
    }
    return told ? std::optional<bool>(true) : std::nullopt;
  };
  // (The faces' own surfaces decide; a second of them saved where a few points find a hollow at once.)
  const auto coarse = by_points(t / 2, 20000);
  if (coarse == false)
    return false;
  if (const auto told = by_surfaces ? exact_walls_fill_part(solid, rm, t, 1000000) : std::nullopt)
    return *told;
  return coarse == true || by_points(t / 6, 100000) == true;
}

// Whether the surface `t` along `s`'s normal still has an area at `q`: a cylinder's own axis, and a torus's circle, have none.
bool still_wide(const BRepAdaptor_Surface& s, const gp_Pnt2d& q, double t)
{
  gp_Pnt p;
  gp_Vec du, dv, duu, dvv, duv;
  s.D2(q.X(), q.Y(), p, du, dv, duu, dvv, duv);
  const gp_Vec out  = du.Crossed(dv);
  const double size = out.Magnitude();
  const gp_Vec n    = out / size;
  // (How the unit normal turns along u and along v.)
  const auto turns = [&](const gp_Vec& of_out) { return (of_out - n * of_out.Dot(n)) / size; };
  const gp_Vec along_u = du + turns(duu.Crossed(dv) + du.Crossed(duv)) * t;
  const gp_Vec along_v = dv + turns(duv.Crossed(dv) + du.Crossed(dvv)) * t;
  return along_u.Crossed(along_v).Magnitude() > 1e-4 * size;
}

// How far `p` is from a face's whole surface, past the face's own edges too.
std::optional<double> from_whole_surface(const BRepAdaptor_Surface& s, const gp_Pnt& p)
{
  double u, v;
  switch (s.GetType())
  {
    case GeomAbs_Plane: ElSLib::Parameters(s.Plane(), p, u, v); break;
    case GeomAbs_Cylinder: ElSLib::Parameters(s.Cylinder(), p, u, v); break;
    case GeomAbs_Cone: ElSLib::Parameters(s.Cone(), p, u, v); break;
    case GeomAbs_Sphere: ElSLib::Parameters(s.Sphere(), p, u, v); break;
    case GeomAbs_Torus: ElSLib::Parameters(s.Torus(), p, u, v); break;
    default: return {};
  }
  return p.Distance(s.Value(u, v));
}

// Whether a point `t` under a kept face is no nearer to another one, nor past a removed one: walls so thick leave something,
// if only where they touch along a sheet.
bool walls_leave_a_point(const TopoDS_Shape& solid, const std::vector<TopoDS_Shape>& removed, double t)
{
  ShapeIMap       rm;
  TopoDS_Compound opened;
  BRep_Builder    bb;
  bb.MakeCompound(opened);
  for (const TopoDS_Shape& f : removed)
  {
    rm.Add(f);
    bb.Add(opened, f);
  }
  std::vector<std::pair<TopoDS_Face, Bnd_Box>> kept;
  std::vector<NearestPoint::Sample>            points;
  for (TopExp_Explorer x(solid, TopAbs_FACE); x.More(); x.Next())
  {
    if (rm.Contains(x.Current()))
      continue;
    const TopoDS_Face& f = TopoDS::Face(x.Current());
    Bnd_Box            box;
    BRepBndLib::Add(f, box);
    kept.push_back({f, box});
  }
  // (To pass over most points at once: as many of them as there may be, the nearer the more.)
  bool enough = false;
  for (double step = t / 2; !enough && step < 1000 * t; step *= 2)
  {
    points.clear();
    enough = std::all_of(kept.begin(), kept.end(), [&](const auto& g) { return face_samples(g.first, step, 100000 - std::min((size_t)100000, points.size()), points); });
  }
  if (!enough)
    return false;
  const NearestPoint             samples(std::move(points));
  const double                   least = t * (1 - 1e-5);
  IntCurvesFace_ShapeIntersector through;
  through.Load(opened, 1e-7 * t);
  // (Where faces meet in an inner corner, their walls go on till they meet: a mitre, farther from the corner than `t`.)
  struct Corner
  {
    gp_Pnt foot;
    int    faces;
    bool   filled;
  };
  int looked = 0;
  for (const auto& [f, of_f] : kept)
  {
    const BRepAdaptor_Surface s(f);
    BRepTopAdaptor_FClass2d   in(f, 1e-9);
    double                    u0, u1, v0, v1;
    BRepTools::UVBounds(f, u0, u1, v0, v1);
    // (Off the middles, where walls that meet in a line only would seem to touch.)
    constexpr int n = 16;
    for (int k = 0; k < n * n; ++k)
    {
      const gp_Pnt2d q(u0 + (u1 - u0) * (k % n + 0.4731) / n, v0 + (v1 - v0) * (k / n + 0.3819) / n);
      gp_Pnt         p;
      gp_Vec         du, dv;
      s.D1(q.X(), q.Y(), p, du, dv);
      const gp_Vec out = du.Crossed(dv);
      if (!(out.Magnitude() > 1e-12 * du.Magnitude() * dv.Magnitude()) || in.Perform(q) != TopAbs_IN)
        continue;
      const gp_Dir way(f.Orientation() == TopAbs_REVERSED ? out : -out);
      const gp_Pnt at = p.Translated(gp_Vec(way) * t);
      if (samples.at(at.XYZ(), least).first >= 0 || !still_wide(s, q, f.Orientation() == TopAbs_REVERSED ? t : -t))
        continue;
      if (++looked > 1000)
        return false;
      const TopoDS_Vertex v = BRepBuilderAPI_MakeVertex(at);
      std::vector<Corner> corners;
      if (std::any_of(kept.begin(), kept.end(), [&](const auto& g) {
            Bnd_Box wide = g.second;
            wide.Enlarge(2 * t);
            if (wide.IsOut(at))
              return false;
            const BRepExtrema_DistShapeShape d(v, g.first);
            if (!d.IsDone() || d.Value() < least)
              return true;
            const gp_Pnt foot = d.PointOnShape2(1);
            const auto   gap  = from_whole_surface(BRepAdaptor_Surface(g.first, false), at);
            const bool   in_wall = gap && *gap < least;
            const auto   same = std::find_if(corners.begin(), corners.end(), [&](const Corner& c) { return c.foot.Distance(foot) < 1e-6 * t; });
            if (same == corners.end())
              corners.push_back({foot, 1, in_wall});
            else
              *same = {foot, same->faces + 1, same->filled && in_wall};
            return false;
          }))
        continue;
      if (std::any_of(corners.begin(), corners.end(), [](const Corner& c) { return c.faces > 1 && c.filled; }))
        continue;
      through.Perform(gp_Lin(p, way), 1e-5 * t, least);
      if (through.NbPnt() == 0)
        return true;
    }
  }
  return false;
}

// Whether all its faces are planes, cylinders, cones, spheres, tori, or lines and conics extruded or turned.
bool simple_faces(const TopoDS_Shape& solid)
{
  for (TopExp_Explorer x(solid, TopAbs_FACE); x.More(); x.Next())
  {
    const BRepAdaptor_Surface s(TopoDS::Face(x.Current()), false);
    const auto                k = s.GetType();
    if (k == GeomAbs_SurfaceOfExtrusion || k == GeomAbs_SurfaceOfRevolution ? s.BasisCurve()->GetType() > GeomAbs_Parabola : k > GeomAbs_Torus)
      return false;
  }
  return true;
}

gp_Dir normal_at(const TopoDS_Face& f, const gp_Pnt& p);

// Whether a dent less than `t` deep may lie in the kept faces: a cavity may pass it by, its walls thinner there
// (cli-chamfer-hang-pre's Shell 3, recesses 3 mm deep at 5 mm). Kept faces joined over edges that aren't convex, one of them
// hollow; as deep as their edges reach under each face around them. True where it can't tell.
bool may_have_a_shallow_dent(const TopoDS_Shape& solid, const std::vector<TopoDS_Shape>& removed, double t)
{
  ShapeIMap rm, faces;
  for (const TopoDS_Shape& f : removed)
    rm.Add(f);
  TopExp::MapShapes(solid, TopAbs_FACE, faces);
  std::vector<int>  root(faces.Extent() + 1);
  std::vector<bool> hollow(faces.Extent() + 1, false);
  std::iota(root.begin(), root.end(), 0);
  const auto of = [&](int i) {
    while (root[i] != i)
      i = root[i] = root[root[i]];
    return i;
  };
  struct Lip
  {
    int    face, beside;
    gp_Pnt p;
    gp_Dir n; // (of the face beside)
  };
  std::vector<Lip>                 lips;
  std::vector<std::vector<gp_Pnt>> at(faces.Extent() + 1);
  TopTools_IndexedDataMapOfShapeListOfShape around;
  TopExp::MapShapesAndAncestors(solid, TopAbs_EDGE, TopAbs_FACE, around);
  for (int i = 1; i <= faces.Extent(); ++i)
  {
    const TopoDS_Face& f = TopoDS::Face(faces(i));
    if (rm.Contains(f))
      continue;
    const BRepAdaptor_Surface s(f);
    if (s.GetType() != GeomAbs_Plane)
    {
      double u0, u1, v0, v1;
      BRepTools::UVBounds(f, u0, u1, v0, v1);
      const double out = f.Orientation() == TopAbs_REVERSED ? -1 : 1;
      for (int k = 0; k < 9; ++k)
      {
        BRepLProp_SLProps lp(s, u0 + (u1 - u0) * (k % 3 + 1) / 4, v0 + (v1 - v0) * (k / 3 + 1) / 4, 2, 1e-9);
        if (!lp.IsCurvatureDefined())
          return true;
        if (std::max(out * lp.MaxCurvature(), out * lp.MinCurvature()) * t > 1e-6)
          hollow[i] = true;
      }
    }
    for (TopExp_Explorer x(f, TopAbs_EDGE); x.More(); x.Next())
    {
      const TopoDS_Edge& e = TopoDS::Edge(x.Current());
      if (BRep_Tool::Degenerated(e))
        continue;
      int other = 0;
      for (const TopoDS_Shape& g : around.FindFromKey(e))
        if (!g.IsSame(f))
          other = faces.FindIndex(g);
      if (other == 0)
        continue; // (its own seam)
      const BRepAdaptor_Curve c(e);
      const TopoDS_Face&      beside = TopoDS::Face(faces(other));
      bool                    convex = true;
      std::vector<Lip>        here;
      for (int k = 0; k <= 8; ++k)
      {
        gp_Pnt p;
        gp_Vec d;
        c.D1(c.FirstParameter() + (c.LastParameter() - c.FirstParameter()) * k / 8, p, d);
        at[i].push_back(p);
        if (k % 2 == 0 || d.Magnitude() < 1e-12)
          continue;
        const gp_Dir n    = normal_at(beside, p);
        const double turn = gp_Vec(normal_at(f, p)).Crossed(e.Orientation() == TopAbs_REVERSED ? -d : d).Normalized().Dot(gp_Vec(n));
        convex            = convex && turn < -1e-3;
        hollow[i]         = hollow[i] || turn > 1e-3;
        here.push_back({i, other, p, n});
      }
      if (convex)
        lips.insert(lips.end(), here.begin(), here.end());
      else if (!rm.Contains(beside))
        root[of(i)] = of(other);
    }
  }
  std::vector<bool>                     dent(root.size(), false), rimmed(root.size(), false);
  std::map<std::pair<int, int>, double> deep;
  for (size_t i = 1; i < root.size(); ++i)
    if (hollow[i])
      dent[of((int)i)] = true;
  for (const Lip& l : lips)
    if (const int g = of(l.face); dent[g] && g != of(l.beside))
    {
      double& most = deep[{g, l.beside}];
      for (size_t i = 1; i < root.size(); ++i)
        if (of((int)i) == g)
          for (const gp_Pnt& q : at[i])
            most = std::max(most, gp_Vec(q, l.p).Dot(gp_Vec(l.n)));
      rimmed[g] = true;
    }
  for (size_t i = 1; i < root.size(); ++i)
    if (of((int)i) == (int)i && dent[i] && !rimmed[i])
      return true;
  return std::any_of(deep.begin(), deep.end(), [&](const auto& d) { return d.second < 1.001 * t; });
}

// How far apart two parallel surfaces are: planes, or cylinders, cones, spheres and tori round the same axis.
std::optional<double> parallel_gap(const BRepAdaptor_Surface& a, const BRepAdaptor_Surface& b, double within)
{
  if (a.GetType() != b.GetType())
    return {};
  const auto same_axis = [&](const gp_Ax1& x, const gp_Ax1& y) {
    return x.Direction().XYZ().Crossed(y.Direction().XYZ()).Modulus() < 1e-7 && gp_Lin(x).Distance(y.Location()) < within;
  };
  switch (a.GetType())
  {
    case GeomAbs_Plane:
      if (a.Plane().Axis().Direction().XYZ().Crossed(b.Plane().Axis().Direction().XYZ()).Modulus() > 1e-7)
        return {};
      return a.Plane().Distance(b.Plane().Location());
    case GeomAbs_Cylinder:
      if (!same_axis(a.Cylinder().Axis(), b.Cylinder().Axis()))
        return {};
      return std::abs(a.Cylinder().Radius() - b.Cylinder().Radius());
    case GeomAbs_Cone: {
      const gp_Cone p = a.Cone(), q = b.Cone();
      if (!same_axis(p.Axis(), q.Axis()) || std::abs(std::abs(p.SemiAngle()) - std::abs(q.SemiAngle())) > 1e-7)
        return {};
      return p.Apex().Distance(q.Apex()) * std::sin(std::abs(p.SemiAngle()));
    }
    case GeomAbs_Sphere:
      if (a.Sphere().Location().Distance(b.Sphere().Location()) > within)
        return {};
      return std::abs(a.Sphere().Radius() - b.Sphere().Radius());
    case GeomAbs_Torus:
      if (!same_axis(a.Torus().Axis(), b.Torus().Axis()) || a.Torus().Location().Distance(b.Torus().Location()) > within ||
          std::abs(a.Torus().MajorRadius() - b.Torus().MajorRadius()) > within)
        return {};
      return std::abs(a.Torus().MinorRadius() - b.Torus().MinorRadius());
    default: return {};
  }
}

// Whether two faces are as far apart as two walls, or a kept and a removed one as one (walls touch along a sheet nowhere
// else), and no two nearer (thicker walls there than touch) or up to `clear` times as far: a slit would be left there.
bool faces_as_far_as_walls(const TopoDS_Shape& solid, const std::vector<TopoDS_Shape>& removed, double t, double clear)
{
  ShapeIMap rm;
  for (const TopoDS_Shape& f : removed)
    rm.Add(f);
  std::vector<std::pair<BRepAdaptor_Surface, bool>> faces;
  for (TopExp_Explorer x(solid, TopAbs_FACE); x.More(); x.Next())
    faces.push_back({BRepAdaptor_Surface(TopoDS::Face(x.Current()), false), rm.Contains(x.Current())});
  bool any = false;
  for (size_t i = 0; i < faces.size(); ++i)
    for (size_t j = 0; j < i; ++j)
    {
      const auto& [a, a_gone] = faces[i];
      const auto& [b, b_gone] = faces[j];
      if (a_gone && b_gone)
        continue;
      const auto gap = parallel_gap(a, b, 1e-5 * t);
      if (!gap)
        continue;
      const double walls = *gap / (a_gone || b_gone ? t : 2 * t);
      if (walls > 2e-5 && std::abs(walls - 1) >= 2e-5 && walls <= clear)
        return false;
      any = any || std::abs(walls - 1) < 2e-5;
    }
  return any;
}

// Whether an inward shell's walls touch all over what they'd leave: live keeps the part as it is, and fails when they are
// any thicker (a 3 mm plate opened at its front, 1.5 mm and 1.51: shell-walls-fill-1224); a cube or a cylinder at half its
// width, where they meet in a line only, fails too (shell-walls-touch-1224). (Only where it's certain that ones half
// as thick again, or a quarter, leave nothing: the part goes back as it is.)
bool walls_just_touch(const TopoDS_Shape& solid, const std::vector<TopoDS_Shape>& removed, double t, bool prove = true)
{
  if (!faces_as_far_as_walls(solid, removed, t, 1.25))
    return false;
  const double thicker = faces_as_far_as_walls(solid, removed, t, 1.5) ? 1.5 : 1.25;
  return simple_faces(solid) && !walls_leave_a_point(solid, removed, 1.001 * t) && walls_leave_a_point(solid, removed, t) &&
         (!prove || walls_fill_part(solid, removed, thicker * t, 7000000));
}

bool blind_hole_floor_too_thin(const TopoDS_Shape& solid, const std::vector<TopoDS_Shape>& removed, double t)
{
  ShapeIMap rm, removed_edges;
  for (const TopoDS_Shape& f : removed)
  {
    rm.Add(f);
    TopExp::MapShapes(f, TopAbs_EDGE, removed_edges);
  }
  IntCurvesFace_ShapeIntersector hits;
  bool                           loaded = false;
  for (TopExp_Explorer e(solid, TopAbs_FACE); e.More(); e.Next())
  {
    const TopoDS_Face& f = TopoDS::Face(e.Current());
    if (rm.Contains(f))
      continue;
    BRepAdaptor_Surface a(f, false);
    // A hole's wall: concave (the outward normal points at the axis), all round.
    if (a.GetType() != GeomAbs_Cylinder || a.Cylinder().Position().Direct() != (f.Orientation() == TopAbs_REVERSED))
      continue;
    double u0, u1, v0, v1;
    BRepTools::UVBounds(f, u0, u1, v0, v1);
    if (u1 - u0 < 2 * M_PI - 1e-6)
      continue;
    // Drilled from a removed face (qa5 P1-5's holes from the top); not a cavity's own round wall (sweep seed 1223's
    // boss hollowed by a first Shell: live shells it again, its cap 1.5 mm at 0.8467).
    bool drilled = false;
    for (TopExp_Explorer fe(f, TopAbs_EDGE); fe.More() && !drilled; fe.Next())
      drilled = removed_edges.Contains(fe.Current());
    if (!drilled)
      continue;
    if (!loaded)
    {
      hits.Load(solid, 1e-9);
      loaded = true;
    }
    const gp_Cylinder cyl = a.Cylinder();
    const gp_Ax3&     ax  = cyl.Position();
    const double      r = cyl.Radius(), eps = 1e-3 * r;
    for (const auto& [v, sense] : {std::pair{v0, -1.0}, std::pair{v1, 1.0}})
    {
      // From inside the hole near its end, a quarter radius off the axis (a
      // drilled tip's apex sits on it), on along the axis: into the bottom
      // (none at an open end), then out through the face under it.
      const gp_Dir d = sense > 0 ? ax.Direction() : ax.Direction().Reversed();
      const gp_Pnt p = ElSLib::Value(0, v, gp_Cylinder(ax, 0.25 * r)).Translated(gp_Vec(d) * -eps);
      hits.Perform(gp_Lin(p, d), 0, RealLast());
      std::vector<std::pair<double, int>> ws;
      for (int i = 1; i <= hits.NbPnt(); ++i)
        ws.emplace_back(hits.WParameter(i), i);
      std::sort(ws.begin(), ws.end());
      if (ws.size() < 2 || hits.Transition(ws[0].second) != IntCurveSurface_In || hits.Transition(ws[1].second) != IntCurveSurface_Out)
        continue;
      const TopoDS_Face& floor = hits.Face(ws[1].second);
      BRepAdaptor_Surface fa(floor, false);
      if (rm.Contains(floor) || fa.GetType() != GeomAbs_Plane || !fa.Plane().Axis().Direction().IsParallel(d, 1e-9))
        continue;
      if (ws[1].first - eps < 2 * t * (1 - 1e-9))
        return true;
    }
  }
  return false;
}

// How close an inward shell's offset walls come to touching: a kept concave
// cylinder (a hole's wall, offset to r + t) and a kept plane (offset t into
// the material) with the axis parallel to it on its material side at about
// r + 2 t, the line where they'd touch on both faces; the smallest
// |distance - (r + 2 t)|, or infinity. Where they touch exactly the slabs
// build it: live fails "kern (10-23 09:00) Shell bracket" there (the Ø10 hole
// 10 mm from the front at 2.5 mm) but builds USER-FLOW-1's block (lead 12-20).
double offsets_touch_gap(const TopoDS_Shape& solid, const std::vector<TopoDS_Shape>& removed, double t)
{
  double gap = std::numeric_limits<double>::infinity();
  ShapeIMap rm;
  for (const TopoDS_Shape& f : removed)
    rm.Add(f);
  auto inside = [](const TopoDS_Face& f, const gp_Pnt& p) {
    GeomAPI_ProjectPointOnSurf pr(p, BRep_Tool::Surface(f));
    if (pr.NbPoints() == 0 || pr.LowerDistance() > 1e-7)
      return false;
    double u, v;
    pr.LowerDistanceParameters(u, v);
    BRepClass_FaceClassifier fc(f, gp_Pnt2d(u, v), 1e-9);
    return fc.State() == TopAbs_IN;
  };
  std::vector<std::pair<TopoDS_Face, gp_Pln>> planes;
  std::vector<std::pair<TopoDS_Face, gp_Cylinder>> holes;
  for (TopExp_Explorer e(solid, TopAbs_FACE); e.More(); e.Next())
  {
    const TopoDS_Face& f = TopoDS::Face(e.Current());
    if (rm.Contains(f))
      continue;
    BRepAdaptor_Surface a(f, false);
    if (a.GetType() == GeomAbs_Plane)
      planes.emplace_back(f, a.Plane());
    // Concave: the outward normal points at the axis.
    else if (a.GetType() == GeomAbs_Cylinder && (a.Cylinder().Position().Direct() == (f.Orientation() == TopAbs_REVERSED)))
      holes.emplace_back(f, a.Cylinder());
  }
  for (const auto& [cf, cyl] : holes)
  {
    const gp_Dir ax = cyl.Axis().Direction();
    // The hole's middle along its axis (its face's box centre on the axis).
    Bnd_Box bb;
    BRepBndLib::Add(cf, bb, false);
    const gp_Pnt mid((bb.CornerMin().XYZ() + bb.CornerMax().XYZ()) / 2);
    const gp_Pnt c = ElCLib::Value(ElCLib::Parameter(gp_Lin(cyl.Axis()), mid), gp_Lin(cyl.Axis()));
    for (const auto& [pf, pl] : planes)
    {
      gp_Dir n = pl.Axis().Direction();
      if (!pl.Position().Direct())
        n.Reverse();
      if (pf.Orientation() == TopAbs_REVERSED)
        n.Reverse();
      if (std::abs(n.Dot(ax)) > 1e-9)
        continue;
      // Signed: the axis on the material side (inside the plane) is negative.
      const double s = gp_Vec(pl.Location(), c).Dot(gp_Vec(n));
      const double g = std::abs(-s - (cyl.Radius() + 2 * t));
      if (s >= 0 || g >= gap)
        continue;
      const gp_Pnt on_hole = c.Translated(gp_Vec(n) * cyl.Radius());
      const gp_Pnt on_plane = c.Translated(gp_Vec(n) * -s);
      if (inside(cf, on_hole) && inside(pf, on_plane))
        gap = g;
    }
  }
  return gap;
}

// ------------------------------------------------------------------ regions

// The convex polytope {x : (x - o_i).n_i <= 0 for all i} as a solid, built
// without booleans (SHELL-SLOW: a cut per plane cost ~18 ms each): each
// plane's square of half-size `big` clipped by the other half-spaces, the
// faces sewn. `faces[i]` gets plane i's face (null when it bounds nothing, or plane i is an earlier one's again: two
// coplanar faces of the part, cli-chamfer-hang-pre's y 40 split at x ±0.1, sewed into an inside-out solid).
TopoDS_Shape polytope(const std::vector<std::pair<gp_Pnt, gp_Dir>>& hs, double big, std::vector<TopoDS_Shape>& faces)
{
  const double            eps = 1e-12 * big;
  BRepBuilderAPI_Sewing   sew(1e-9 * big);
  std::vector<TopoDS_Face> made(hs.size());
  auto same = [&](size_t i, size_t j) {
    return hs[i].second.IsEqual(hs[j].second, 1e-12) && std::abs(gp_Vec(hs[j].first, hs[i].first).Dot(gp_Vec(hs[j].second))) <= 1e-9 * big;
  };
  for (size_t i = 0; i < hs.size(); ++i)
  {
    bool again = false;
    for (size_t j = 0; j < i && !again; ++j)
      again = same(i, j);
    if (again)
      continue;
    const gp_Ax3        ax(hs[i].first, hs[i].second);
    const gp_Vec        x(ax.XDirection()), y(ax.YDirection());
    std::vector<gp_Pnt> poly{hs[i].first.Translated(x * -big + y * -big), hs[i].first.Translated(x * big + y * -big),
                             hs[i].first.Translated(x * big + y * big), hs[i].first.Translated(x * -big + y * big)};
    for (size_t j = 0; j < hs.size() && poly.size() >= 3; ++j)
    {
      if (j == i || same(i, j))
        continue;
      const gp_Vec        n(hs[j].second);
      auto                side = [&](const gp_Pnt& p) { return gp_Vec(hs[j].first, p).Dot(n); };
      std::vector<gp_Pnt> next;
      for (size_t k = 0; k < poly.size(); ++k)
      {
        const gp_Pnt& a = poly[k];
        const gp_Pnt& b = poly[(k + 1) % poly.size()];
        const double  sa = side(a), sb = side(b);
        if (sa <= eps)
          next.push_back(a);
        if ((sa < -eps && sb > eps) || (sa > eps && sb < -eps))
          next.push_back(a.Translated(gp_Vec(a, b) * (sa / (sa - sb))));
      }
      poly.swap(next);
    }
    std::vector<gp_Pnt> clean;
    for (const gp_Pnt& p : poly)
      if (clean.empty() || clean.back().Distance(p) > 1e-9 * big)
        clean.push_back(p);
    while (clean.size() > 1 && clean.front().Distance(clean.back()) <= 1e-9 * big)
      clean.pop_back();
    if (clean.size() < 3)
      continue;
    BRepBuilderAPI_MakePolygon w;
    for (const gp_Pnt& p : clean)
      w.Add(p);
    w.Close();
    if (!w.IsDone())
      continue;
    BRepBuilderAPI_MakeFace f(gp_Pln(ax), w.Wire(), true);
    if (!f.IsDone())
      continue;
    made[i] = f.Face();
    sew.Add(made[i]);
  }
  sew.Perform();
  TopoDS_Shape so = solid_of(sew.SewedShape());
  faces.assign(hs.size(), TopoDS_Shape());
  for (size_t i = 0; i < hs.size(); ++i)
    if (!made[i].IsNull())
      faces[i] = sew.IsModified(made[i]) ? sew.Modified(made[i]) : TopoDS_Shape(made[i]);
  return so;
}

TopoDS_Face         polygon_face(const std::vector<gp_Pnt>& pts);
std::vector<gp_Pnt> clip_at_axis(const std::vector<gp_Pnt>& in, const gp_Pnt& c, const gp_Vec& radial);

// Path 0, inward walls of convex solids bounded by planes and convex
// cylinders (fillets) or cones with planar faces removed: the cavity is where every
// kept face's offset leaves it, Parasolid's rule of offset faces extended
// until they meet. A plane's offset is a half-space; a fillet's offset
// bounds the angular sector its face spans (the sector beyond the offset
// radius is removed, closed by the sector's sides where a removed face
// is tangent: Onshape's wall strips). OCCT's offset changes the topology
// there (live G50: a chamfer next to fillets under a removed top face makes
// one flat rim triangle in Onshape; BRepOffset gives two sloped faces).
// `grown` (with `grown_sources`): a convex solid's region grown by -t (t < 0: its faces offset out, extended until
// they meet), returned instead of the walls (a pocket's, below).
bool by_regions(const TopoDS_Shape& solid, const std::vector<TopoDS_Shape>& removed, double t, double sign,
                Built& out, TopoDS_Shape* grown = nullptr, SourceMap* grown_sources = nullptr)
{
  const bool dbg = std::getenv("NOSHAPE_SHELL_DEBUG") != nullptr;
  auto       no  = [&](const char* why) {
    if (dbg)
      std::fprintf(stderr, "regions: %s\n", why);
    return false;
  };
  if (sign > 0)
    return false;
  ShapeIMap rm;
  for (const TopoDS_Shape& f : removed)
  {
    if (BRepAdaptor_Surface(TopoDS::Face(f), false).GetType() != GeomAbs_Plane)
      return no("a removed face isn't planar");
    rm.Add(f);
  }
  // Convex: no concave edge (a seam, a hole's, has one face and isn't
  // analysed); else a convex block less convex pockets (below).
  bool concave = false;
  try
  {
    BRepOffset_Analyse                        an(solid, 0.01);
    TopTools_IndexedDataMapOfShapeListOfShape ef;
    TopExp::MapShapesAndUniqueAncestors(solid, TopAbs_EDGE, TopAbs_FACE, ef);
    for (int i = 1; i <= ef.Extent(); ++i)
    {
      if (ef(i).Extent() < 2)
        continue;
      const TopoDS_Edge& e = TopoDS::Edge(ef.FindKey(i));
      for (const BRepOffset_Interval& iv : an.Type(e))
        if (iv.Type() != ChFiDS_Convex && iv.Type() != ChFiDS_Tangential)
        {
          if (dbg)
          {
            BRepAdaptor_Curve ec(e);
            const gp_Pnt      m = ec.Value(0.5 * (ec.FirstParameter() + ec.LastParameter()));
            std::fprintf(stderr, "regions: edge type %d (curve %d) at %g %g %g\n", (int)iv.Type(), (int)ec.GetType(), m.X(), m.Y(), m.Z());
          }
          concave = true;
        }
    }
  }
  catch (const Standard_Failure&)
  {
    return no("edge analysis threw");
  }
  Bnd_Box bb;
  BRepBndLib::Add(solid, bb, false);
  const double margin = 2 * std::abs(t) + 1e-3 * std::sqrt(bb.SquareExtent());
  bb.Enlarge(margin);
  double x0, y0, z0, x1, y1, z1;
  bb.Get(x0, y0, z0, x1, y1, z1);
  const double big = 4 * std::sqrt(bb.SquareExtent());
  SourceMap    sources;
  TopoDS_Shape cavity = BRepPrimAPI_MakeBox(gp_Pnt(x0, y0, z0), gp_Pnt(x1, y1, z1)).Shape();
  // Cuts `tool` from the cavity; `src` gives the tool faces their source.
  auto cut_by = [&](const TopoDS_Shape& tool, const SourceMap& src) {
    const KernelTimer timer("regions.cut_cavity");
    const auto        t0 = std::chrono::steady_clock::now();
    BRepAlgoAPI_Cut c;
    build_stoppable(c, cavity, tool);
    if (dbg)
    {
      int nt = 0, nc = 0;
      for (TopExp_Explorer x(tool, TopAbs_FACE); x.More(); x.Next())
        ++nt;
      for (TopExp_Explorer x(cavity, TopAbs_FACE); x.More(); x.Next())
        ++nc;
      std::fprintf(stderr, "regions: cut %d-face tool from %d-face cavity in %.1f ms\n", nt, nc, std::chrono::duration<double, std::milli>(std::chrono::steady_clock::now() - t0).count());
    }
    if (c.HasErrors() || !c.IsDone())
      return no("a boolean failed");
    const HHist h = c.History();
    SourceMap   next;
    auto        carry = [&](const TopoDS_Shape& f, const Source& s) {
      const ShapeList imgs = images_of(h, f);
      for (ShapeList::Iterator it(imgs); it.More(); it.Next())
        if (!it.Value().IsNull())
          next.Bind(it.Value(), s);
    };
    for (SourceMap::Iterator it(sources); it.More(); it.Next())
      carry(it.Key(), it.Value());
    for (SourceMap::Iterator it(src); it.More(); it.Next())
      carry(it.Key(), it.Value());
    cavity  = c.Shape();
    sources = next;
    return true;
  };
  // How far a fillet's or cone's region runs past its face's end at v
  // (`end`: v0 or v1): the margin (beyond a plane square to the axis is
  // outside the part), none where it meets a cone at an angle (a vertical
  // fillet under a chamfer's cone: run on, its sector would take wall from
  // the cone's where the wall is thinner than the fillet's radius).
  ShapeAncMap ef_all;
  TopExp::MapShapesAndAncestors(solid, TopAbs_EDGE, TopAbs_FACE, ef_all);
  auto run_on = [&](const TopoDS_Face& f, const std::function<double(const gp_Pnt&)>& v_of, double end) {
    const double tol = 1e-7 * (1 + std::abs(end)) + 1e-9;
    for (TopExp_Explorer x(f, TopAbs_EDGE); x.More(); x.Next())
    {
      const TopoDS_Edge& e = TopoDS::Edge(x.Current());
      if (BRep_Tool::Degenerated(e))
        continue;
      BRepAdaptor_Curve c(e);
      const double      a = c.FirstParameter(), b = c.LastParameter();
      if (std::abs(v_of(c.Value(a)) - end) > tol || std::abs(v_of(c.Value(0.5 * (a + b))) - end) > tol || std::abs(v_of(c.Value(b)) - end) > tol)
        continue;
      const ShapeList* fl = ef_all.Seek(e);
      if (fl == nullptr)
        continue;
      for (ShapeList::Iterator it(*fl); it.More(); it.Next())
      {
        if (it.Value().IsSame(f))
          continue;
        if (BRepAdaptor_Surface(TopoDS::Face(it.Value()), false).GetType() == GeomAbs_Cone)
          return 0.0;
      }
    }
    return margin;
  };
  std::vector<std::pair<TopoDS_Face, gp_Cylinder>> cylinders;
  std::vector<std::pair<TopoDS_Face, gp_Torus>>    tori;
  std::vector<std::pair<TopoDS_Face, gp_Cone>>     cones;
  std::vector<TopoDS_Shape>                        tubes;
  SourceMap                                        tube_sources;
  // Concave edges: the part as a convex block (its supporting planes' polytope) less pockets (the block less the
  // part, each piece convex, of planes and cylinders, clear of the removed faces). The block's faces make the cavity
  // as a convex part's; each pocket grown by t (its faces offset out, extended until they meet) is added to the wall
  // as a hole's tube is (SHELL-SLOW: a pocket with floor fillets took ~1.4 s in slabs). A piece that is a hole (one
  // cylinder all round) is left to the hole's tube below.
  ShapeIMap pocket_faces;
  if (concave)
  try
  {
    // (A cone, sphere or torus of the part's never lies on the block's planes: a piece of the block's cut is bounded
    // by it, so a pocket face isn't a plane or cylinder, known without the cut: c2-bottle-split's Shell 1.)
    for (TopExp_Explorer e(solid, TopAbs_FACE); e.More(); e.Next())
    {
      const GeomAbs_SurfaceType k = BRepAdaptor_Surface(TopoDS::Face(e.Current()), false).GetType();
      if (k == GeomAbs_Cone || k == GeomAbs_Sphere || k == GeomAbs_Torus)
        return no("a concave edge (a pocket face isn't a plane or cylinder)");
    }
    const KernelTimer                      timer("regions.pockets");
    std::vector<std::pair<gp_Pnt, gp_Dir>> hs;
    std::vector<gp_Pnt>                    verts;
    for (TopExp_Explorer x(solid, TopAbs_VERTEX); x.More(); x.Next())
      verts.push_back(BRep_Tool::Pnt(TopoDS::Vertex(x.Current())));
    const double tol = 1e-7 * std::sqrt(bb.SquareExtent());
    for (TopExp_Explorer e(solid, TopAbs_FACE); e.More(); e.Next())
    {
      const TopoDS_Face&  f = TopoDS::Face(e.Current());
      BRepAdaptor_Surface a(f, false);
      if (a.GetType() != GeomAbs_Plane)
        continue;
      gp_Dir n = a.Plane().Axis().Direction();
      if (!a.Plane().Position().Direct())
        n.Reverse();
      if (f.Orientation() == TopAbs_REVERSED)
        n.Reverse();
      const gp_Pnt o = a.Plane().Location();
      if (std::all_of(verts.begin(), verts.end(), [&](const gp_Pnt& v) { return gp_Vec(o, v).Dot(gp_Vec(n)) <= tol; }))
        hs.emplace_back(o, n);
    }
    for (const gp_Dir& d : {gp_Dir(1, 0, 0), gp_Dir(-1, 0, 0), gp_Dir(0, 1, 0), gp_Dir(0, -1, 0), gp_Dir(0, 0, 1), gp_Dir(0, 0, -1)})
      hs.emplace_back(gp_Pnt(d.X() > 0 ? x1 : x0, d.Y() > 0 ? y1 : y0, d.Z() > 0 ? z1 : z0), d);
    std::vector<TopoDS_Shape> pf;
    const TopoDS_Shape        block = polytope(hs, big, pf);
    if (block.IsNull() || solid_count(block) != 1)
      return no("a concave edge (no block)");
    BRepAlgoAPI_Cut pc;
    build_stoppable(pc, block, solid);
    if (pc.HasErrors() || !pc.IsDone())
      return no("a concave edge (the block's cut failed)");
    ShapeIMap pieces_faces;
    TopExp::MapShapes(pc.Shape(), TopAbs_FACE, pieces_faces);
    // Each piece face from a face of the part: that face.
    NCollection_DataMap<TopoDS_Shape, TopoDS_Shape, TopTools_ShapeMapHasher> from;
    for (TopExp_Explorer e(solid, TopAbs_FACE); e.More(); e.Next())
    {
      ShapeList imgs = images_of(pc.History(), e.Current());
      if (imgs.IsEmpty())
        imgs.Append(e.Current());
      for (ShapeList::Iterator it(imgs); it.More(); it.Next())
        if (pieces_faces.Contains(it.Value()))
          from.Bind(it.Value(), e.Current());
    }
    for (TopExp_Explorer ps(pc.Shape(), TopAbs_SOLID); ps.More(); ps.Next())
    {
      const TopoDS_Shape& piece = ps.Current();
      std::vector<TopoDS_Shape> own;
      for (TopExp_Explorer e(piece, TopAbs_FACE); e.More(); e.Next())
        if (from.IsBound(e.Current()))
          own.push_back(from.Find(e.Current()));
      bool hole = own.size() == 1 && BRepAdaptor_Surface(TopoDS::Face(own[0]), false).GetType() == GeomAbs_Cylinder;
      if (hole)
        continue;
      for (TopExp_Explorer e(piece, TopAbs_FACE); e.More(); e.Next())
      {
        const GeomAbs_SurfaceType k = BRepAdaptor_Surface(TopoDS::Face(e.Current()), false).GetType();
        if (k != GeomAbs_Plane && k != GeomAbs_Cylinder)
          return no("a concave edge (a pocket face isn't a plane or cylinder)");
      }
      BRepOffset_Analyse pa(piece, 0.01);
      TopTools_IndexedDataMapOfShapeListOfShape pef;
      TopExp::MapShapesAndUniqueAncestors(piece, TopAbs_EDGE, TopAbs_FACE, pef);
      for (int i = 1; i <= pef.Extent(); ++i)
        if (pef(i).Extent() == 2)
          for (const BRepOffset_Interval& iv : pa.Type(TopoDS::Edge(pef.FindKey(i))))
            if (iv.Type() != ChFiDS_Convex && iv.Type() != ChFiDS_Tangential)
              return no("a concave edge (a pocket isn't convex)");
      Bnd_Box pbx;
      BRepBndLib::Add(piece, pbx, false);
      pbx.Enlarge(tol);
      for (const TopoDS_Shape& f : removed)
      {
        Bnd_Box fbx;
        BRepBndLib::Add(f, fbx, false);
        if (!fbx.IsOut(pbx))
          return no("a concave edge (a pocket meets a removed face)");
      }
      Built        unused;
      TopoDS_Shape g;
      SourceMap    gs;
      if (!by_regions(piece, {}, -t, sign, unused, &g, &gs) || solid_count(g) != 1)
        return no("a concave edge (a pocket's offset failed)");
      for (TopExp_Explorer e(piece, TopAbs_FACE); e.More(); e.Next())
        if (from.IsBound(e.Current()))
          pocket_faces.Add(from.Find(e.Current()));
      for (SourceMap::Iterator it(gs); it.More(); it.Next())
        if (from.IsBound(it.Value().face))
          tube_sources.Bind(it.Key(), Source{from.Find(it.Value().face), (uint8_t)REL_GENERATED});
      tubes.push_back(g);
    }
    if (pocket_faces.IsEmpty())
      return no("a concave edge (no pocket)");
  }
  catch (const Standard_Failure&)
  {
    return no("a concave edge (a pocket threw)");
  }
  std::vector<std::pair<gp_Pnt, gp_Dir>>           halfspaces;
  std::vector<TopoDS_Shape>                        halfspace_faces;
  for (TopExp_Explorer e(solid, TopAbs_FACE); e.More(); e.Next())
  {
    const TopoDS_Face& f = TopoDS::Face(e.Current());
    if (rm.Contains(f) || pocket_faces.Contains(f))
      continue;
    BRepAdaptor_Surface a(f, false);
    if (a.GetType() == GeomAbs_Cylinder)
    {
      cylinders.emplace_back(f, a.Cylinder());
      continue;
    }
    if (a.GetType() == GeomAbs_Torus)
    {
      tori.emplace_back(f, a.Torus());
      continue;
    }
    if (a.GetType() == GeomAbs_Cone)
    {
      cones.emplace_back(f, a.Cone());
      continue;
    }
    if (a.GetType() != GeomAbs_Plane)
    {
      if (dbg)
      {
        Bnd_Box fb;
        BRepBndLib::Add(f, fb, false);
        double a0, b0, c0, a1, b1, c1;
        fb.Get(a0, b0, c0, a1, b1, c1);
        std::fprintf(stderr, "regions: face type %d, box %g %g %g .. %g %g %g\n", (int)a.GetType(), a0, b0, c0, a1, b1, c1);
      }
      return no("a face isn't a plane, cylinder, cone or torus");
    }
    // Outward normal (a left-handed plane frame's surface normal is minus its
    // axis); the offset plane t inside; everything beyond it goes.
    gp_Dir n = a.Plane().Axis().Direction();
    if (!a.Plane().Position().Direct())
      n.Reverse();
    if (f.Orientation() == TopAbs_REVERSED)
      n.Reverse();
    // The offset plane, about the solid's centre: the plane's own origin may
    // lie far from the face (an extruded sketch's caps keep the sketch's
    // origin; fs's std_reference shellTop at x = 900 lost its floor when the
    // half-space was centred there, 2220 vs live 2653.5 mm3).
    const gp_Pnt mid(0.5 * (x0 + x1), 0.5 * (y0 + y1), 0.5 * (z0 + z1));
    const gp_Pnt on = a.Plane().Location().Translated(gp_Vec(n) * -t);
    halfspaces.emplace_back(mid.Translated(gp_Vec(n) * gp_Vec(mid, on).Dot(gp_Vec(n))), n);
    halfspace_faces.push_back(f);
  }
  // The planes' cavity: their offsets with the (enlarged) box, one polytope.
  {
    const KernelTimer timer("regions.polytope");
    for (const gp_Dir& d : {gp_Dir(1, 0, 0), gp_Dir(-1, 0, 0), gp_Dir(0, 1, 0), gp_Dir(0, -1, 0), gp_Dir(0, 0, 1), gp_Dir(0, 0, -1)})
    {
      halfspaces.emplace_back(gp_Pnt(d.X() > 0 ? x1 : x0, d.Y() > 0 ? y1 : y0, d.Z() > 0 ? z1 : z0), d);
      halfspace_faces.push_back(TopoDS_Shape());
    }
    std::vector<TopoDS_Shape> pf;
    cavity = polytope(halfspaces, big, pf);
    if (cavity.IsNull() || solid_count(cavity) != 1)
      return no("the planes' polytope failed");
    sources.Clear();
    for (size_t k = 0; k < pf.size(); ++k)
      if (!pf[k].IsNull() && !halfspace_faces[k].IsNull())
        sources.Bind(pf[k], Source{halfspace_faces[k], (uint8_t)REL_GENERATED});
  }
  for (const auto& [f, tor] : tori)
  {
    // A convex fillet all round an axis (a hole's or a boss's rim): the part
    // of its tube farther than R - t from the tube circle is wall.
    double u0, u1, v0, v1;
    BRepTools::UVBounds(f, u0, u1, v0, v1);
    const double R = tor.MinorRadius(), M = tor.MajorRadius();
    if (u1 - u0 < 2 * M_PI - 1e-6 || v1 - v0 >= M_PI - 1e-6 || !(M > R))
      return no("a torus isn't a full rim fillet");
    BRepAdaptor_Surface a(f, true);
    gp_Pnt              p;
    gp_Vec              du, dv;
    a.D1(0.5 * (u0 + u1), 0.5 * (v0 + v1), p, du, dv);
    gp_Vec n = du.Crossed(dv);
    if (f.Orientation() == TopAbs_REVERSED)
      n.Reverse();
    const gp_Ax3& ax = tor.Position();
    // The tube circle's point at p's angle.
    const gp_Vec radial(gp_Lin(ax.Axis()).Normal(p).Direction());
    const gp_Pnt tc = ax.Location().Translated(radial * M);
    if (n.Dot(gp_Vec(tc, p)) <= 0)
      return no("a concave torus");
    // The meridian section at u0: the face's arc between v0 and v1, rays past
    // it (short of the axis), back along the arc at R - t (to the tube
    // centre when the wall is at least as thick as the fillet's radius).
    const gp_Pnt c = ax.Location().Translated((gp_Vec(ax.XDirection()) * std::cos(u0) + gp_Vec(ax.YDirection()) * std::sin(u0)) * M);
    const double L = R + 0.5 * std::min(R, M - R), vm = 0.5 * (v0 + v1), wide = L / std::cos(0.5 * (v1 - v0));
    auto         on = [&](double v, double rad) { return ElSLib::Value(u0, v, gp_Torus(ax, M, rad)); };
    BRepBuilderAPI_MakeWire wire;
    const double            ri = R - t;
    if (ri > 1e-9 * R)
    {
      wire.Add(BRepBuilderAPI_MakeEdge(on(v0, ri), on(v0, L)).Edge());
      wire.Add(BRepBuilderAPI_MakeEdge(on(v0, L), on(vm, wide)).Edge());
      wire.Add(BRepBuilderAPI_MakeEdge(on(vm, wide), on(v1, L)).Edge());
      wire.Add(BRepBuilderAPI_MakeEdge(on(v1, L), on(v1, ri)).Edge());
      wire.Add(BRepBuilderAPI_MakeEdge(GC_MakeArcOfCircle(on(v1, ri), on(vm, ri), on(v0, ri)).Value()).Edge());
    }
    else
    {
      BRepBuilderAPI_MakePolygon poly;
      for (const gp_Pnt& q : {c, on(v0, L), on(vm, wide), on(v1, L)})
        poly.Add(q);
      poly.Close();
      wire.Add(poly.Wire());
    }
    if (!wire.IsDone())
      return no("a rim fillet's section failed");
    TopoDS_Shape region = BRepPrimAPI_MakeRevol(BRepBuilderAPI_MakeFace(wire.Wire(), true).Face(), ax.Axis(), 2 * M_PI).Shape();
    SourceMap src;
    for (TopExp_Explorer x(region, TopAbs_FACE); x.More(); x.Next())
      src.Bind(x.Current(), Source{f, (uint8_t)REL_GENERATED});
    if (!cut_by(region, src))
      return no("a boolean failed");
  }
  for (const auto& fc : cylinders)
  {
    const TopoDS_Face& f   = fc.first;
    const gp_Cylinder& cyl = fc.second;
    // Convex fillet: the outward normal points away from the axis.
    double u0, u1, v0, v1;
    BRepTools::UVBounds(f, u0, u1, v0, v1);
    BRepAdaptor_Surface a(f, true);
    gp_Pnt              p;
    gp_Vec              du, dv;
    a.D1(0.5 * (u0 + u1), 0.5 * (v0 + v1), p, du, dv);
    gp_Vec n = du.Crossed(dv);
    if (f.Orientation() == TopAbs_REVERSED)
      n.Reverse();
    const gp_Ax3& ax  = cyl.Position();
    const gp_Pnt  pin = ElSLib::Value(0.5 * (u0 + u1), 0.5 * (v0 + v1), cyl);
    const gp_Vec  radial(gp_Lin(ax.Axis()).Normal(pin).Direction());
    const double  r = cyl.Radius();
    if (n.Dot(radial) < 0)
    {
      // A through hole's wall (concave, all round; a hole ending inside the
      // part would have a concave edge): its offset, a tube of radius r + t,
      // extended along the axis until it meets the other offsets, as the
      // planes' are (SHELL-SLOW: qa's plates with a hole took ~1 s in slabs,
      // ~90 ms this way, same volumes).
      if (u1 - u0 < 2 * M_PI - 1e-6)
        return no("a concave cylinder isn't all round");
      gp_Ax2       tax(ElSLib::Value(0, v0 - margin, gp_Cylinder(ax, 0)), ax.Direction(), ax.XDirection());
      TopoDS_Shape tube = BRepPrimAPI_MakeCylinder(tax, r + t, v1 - v0 + 2 * margin).Shape();
      // Where it may cross a sloped offset (a chamfer's plane, a cone) the
      // tube is added to the wall at the end (see there): cut from the
      // cavity it came out off. Elsewhere the cut is exact and cheaper.
      bool sloped = !cones.empty();
      for (const auto& [o, n] : halfspaces)
      {
        const double c = std::abs(gp_Vec(n).Dot(gp_Vec(ax.Direction())));
        sloped = sloped || (c > 1e-9 && c < 1 - 1e-9);
      }
      // (A ring grown round a boss is handed back before that end.)
      if (sloped && grown != nullptr)
        return no("a ring's hole beside a slope");
      if (sloped)
      {
        for (TopExp_Explorer x(tube, TopAbs_FACE); x.More(); x.Next())
          tube_sources.Bind(x.Current(), Source{f, (uint8_t)REL_GENERATED});
        tubes.push_back(tube);
        continue;
      }
      SourceMap src;
      for (TopExp_Explorer x(tube, TopAbs_FACE); x.More(); x.Next())
        src.Bind(x.Current(), Source{f, (uint8_t)REL_GENERATED});
      if (!cut_by(tube, src))
        return no("a hole tube's cut failed");
      continue;
    }
    if (u1 - u0 >= M_PI - 1e-6)
      return no("a fillet spans a half turn");
    // The sector [u0, u1] beyond radius r - t, over the face's axial extent
    // and past its ends (`run_on`): a prism of the sector's section (an arc at
    // r - t; the centre when the wall is at least as thick as the fillet's
    // radius: its offset vanishes and the whole sector goes). Out to just past
    // the face: beyond it the sector is outside the part (a reach of `big`
    // cut across the whole cavity, ~30 ms a fillet).
    // (Grown, t < 0: from r - t on out.)
    const double L  = t > 0 ? r + t : r - 2 * t;
    auto         at = [&](double u, double rad, double v) { return ElSLib::Value(u, v, gp_Cylinder(ax, rad)); };
    auto         v_cyl = [&](const gp_Pnt& q) { double qu, qv; ElSLib::Parameters(cyl, q, qu, qv); return qv; };
    const double va = v0 - run_on(f, v_cyl, v0), vb = v1 + run_on(f, v_cyl, v1), um = 0.5 * (u0 + u1),
                 wide = L / std::cos(0.5 * (u1 - u0));
    BRepBuilderAPI_MakeWire wire;
    const double            ri = r - t;
    if (ri > 1e-9 * r)
    {
      wire.Add(BRepBuilderAPI_MakeEdge(at(u0, ri, va), at(u0, L, va)).Edge());
      wire.Add(BRepBuilderAPI_MakeEdge(at(u0, L, va), at(um, wide, va)).Edge());
      wire.Add(BRepBuilderAPI_MakeEdge(at(um, wide, va), at(u1, L, va)).Edge());
      wire.Add(BRepBuilderAPI_MakeEdge(at(u1, L, va), at(u1, ri, va)).Edge());
      wire.Add(BRepBuilderAPI_MakeEdge(GC_MakeArcOfCircle(at(u1, ri, va), at(um, ri, va), at(u0, ri, va)).Value()).Edge());
    }
    else
    {
      BRepBuilderAPI_MakePolygon poly;
      for (const gp_Pnt& q : {at(u0, 0, va), at(u0, L, va), at(um, wide, va), at(u1, L, va)})
        poly.Add(q);
      poly.Close();
      wire.Add(poly.Wire());
    }
    if (!wire.IsDone())
      return no("a fillet's section failed");
    TopoDS_Shape region = BRepPrimAPI_MakePrism(BRepBuilderAPI_MakeFace(wire.Wire(), true).Face(), gp_Vec(ax.Direction()) * (vb - va)).Shape();
    SourceMap src;
    for (TopExp_Explorer x(region, TopAbs_FACE); x.More(); x.Next())
      src.Bind(x.Current(), Source{f, (uint8_t)REL_GENERATED});
    if (!cut_by(region, src))
      return no("a boolean failed");
  }
  for (const auto& fc : cones)
  {
    const TopoDS_Face& f    = fc.first;
    const gp_Cone&     cone = fc.second;
    // A convex cone (a chamfer over a filleted corner, wf-block): the
    // cylinder's sector with a sloped generator. Its meridian section at u0,
    // between the face's line offset t inside and well outside, past its
    // ends as the cylinders' (`run_on`), clipped at the axis, revolved over
    // the face's angle (SHELL-SLOW: wf-block's top face went to slabs, ~3 s).
    double u0, u1, v0, v1;
    BRepTools::UVBounds(f, u0, u1, v0, v1);
    if (u1 - u0 >= M_PI - 1e-6)
      return no("a cone spans a half turn");
    BRepAdaptor_Surface a(f, true);
    gp_Pnt              p;
    gp_Vec              du, dv;
    a.D1(u0, 0.5 * (v0 + v1), p, du, dv);
    gp_Vec n = du.Crossed(dv);
    if (n.Magnitude() < 1e-12)
      return no("a degenerate cone");
    n.Normalize();
    if (f.Orientation() == TopAbs_REVERSED)
      n.Reverse();
    const gp_Ax3& ax = cone.Position();
    const gp_Vec  radial(gp_Lin(ax.Axis()).Normal(p).Direction());
    if (n.Dot(radial) <= 0)
      return no("a concave cone");
    auto         v_cone = [&](const gp_Pnt& q) { double qu, qv; ElSLib::Parameters(cone, q, qu, qv); return qv; };
    const double L = t + margin, va = v0 - run_on(f, v_cone, v0), vb = v1 + run_on(f, v_cone, v1);
    auto         on = [&](double v) { return ElSLib::Value(u0, v, cone); };
    std::vector<gp_Pnt> sec{on(va).Translated(n * -t), on(vb).Translated(n * -t), on(vb).Translated(n * L), on(va).Translated(n * L)};
    sec = clip_at_axis(sec, ax.Location(), radial);
    if (sec.size() < 3)
      return no("a cone's section failed");
    const TopoDS_Face face = polygon_face(sec);
    if (face.IsNull())
      return no("a cone's section failed");
    BRepPrimAPI_MakeRevol mk(face, gp_Ax1(ax.Location(), gp_Dir(ax.XDirection().Crossed(ax.YDirection()))), u1 - u0);
    if (!mk.IsDone())
      return no("a cone's region failed");
    TopoDS_Shape region = mk.Shape();
    SourceMap    src;
    for (TopExp_Explorer x(region, TopAbs_FACE); x.More(); x.Next())
      src.Bind(x.Current(), Source{f, (uint8_t)REL_GENERATED});
    if (!cut_by(region, src))
      return no("a boolean failed");
  }
  if (grown != nullptr)
  {
    *grown = cavity;
    if (grown_sources != nullptr)
      *grown_sources = sources;
    return true;
  }
  std::unique_ptr<KernelTimer> lap = std::make_unique<KernelTimer>("regions.final_cut");
  BRepAlgoAPI_Cut c;
  build_stoppable(c, solid, cavity);
  if (c.HasErrors() || !c.IsDone())
    return no("a boolean failed");
  TopoDS_Shape       walls = c.Shape();
  std::vector<HHist> chain{c.History()};
  if (!tubes.empty())
  {
    // The holes' walls: the part within their offset tubes, added to the
    // cut. Cutting the tubes from the cavity first came out off where a tube
    // crosses a sloped offset plane (OCCT's intersection with the big
    // polytope: a Ø6.35 hole 6 mm from a 1 mm top chamfer, t 1: 3479.08807
    // vs the exact 3479.07658 mm³; this way 3479.07652).
    lap = std::make_unique<KernelTimer>("regions.tubes");
    TopoDS_Compound tc;
    BRep_Builder    bb;
    bb.MakeCompound(tc);
    for (const TopoDS_Shape& x : tubes)
      bb.Add(tc, x);
    // Each tube a tool of its own: they can overlap (close holes), which a
    // compound argument mustn't.
    BRepAlgoAPI_Common   m;
    TopTools_ListOfShape objs, tools;
    objs.Append(solid);
    for (const TopoDS_Shape& x : tubes)
      tools.Append(x);
    m.SetArguments(objs);
    m.SetTools(tools);
    m.Build(new_cancel_indicator()->Start());
    if (m.HasErrors() || !m.IsDone())
      return no("a hole tube's common failed");
    BRepAlgoAPI_Fuse fu;
    build_stoppable(fu, walls, m.Shape());
    if (fu.HasErrors() || !fu.IsDone())
      return no("a hole tube's fuse failed");
    // One history for the cut and the common side by side: each input's
    // images in either.
    const HHist hc = c.History(), hm = m.History();
    HHist       both = new BRepTools_History();
    auto        add = [&](const TopoDS_Shape& x, const ShapeList& imgs) {
      if (imgs.IsEmpty())
        both->Remove(x);
      else if (!(imgs.Extent() == 1 && imgs.First().IsSame(x)))
        for (ShapeList::Iterator it(imgs); it.More(); it.Next())
          both->AddModified(x, it.Value());
    };
    for (const TopAbs_ShapeEnum k : {TopAbs_FACE, TopAbs_EDGE, TopAbs_VERTEX})
    {
      ShapeIMap in, cv, tb;
      TopExp::MapShapes(solid, k, in);
      TopExp::MapShapes(cavity, k, cv);
      TopExp::MapShapes(tc, k, tb);
      for (int i = 1; i <= in.Extent(); ++i)
      {
        ShapeList       imgs = images_of(hc, in(i));
        const ShapeList more = images_of(hm, in(i));
        for (ShapeList::Iterator it(more); it.More(); it.Next())
          if (!imgs.Contains(it.Value()))
            imgs.Append(it.Value());
        add(in(i), imgs);
      }
      for (int i = 1; i <= cv.Extent(); ++i)
        add(cv(i), images_of(hc, cv(i)));
      for (int i = 1; i <= tb.Extent(); ++i)
        add(tb(i), images_of(hm, tb(i)));
    }
    chain = {both, fu.History()};
    walls = fu.Shape();
    for (SourceMap::Iterator it(tube_sources); it.More(); it.Next())
      sources.Bind(it.Key(), it.Value());
  }
  lap = std::make_unique<KernelTimer>("regions.unify");
  // Faces the cut split (a hole's wall tube at its seam, kern's bracket:
  // 21 faces, live 20) merged, as the slabs' are.
  ShapeUpgrade_UnifySameDomain usd(walls, true, true, false);
  usd.SetLinearTolerance(1e-7);
  usd.Build();
  TopoDS_Shape r = single_solid(usd.Shape());
  HHist        hs = usd.History();
  lap            = std::make_unique<KernelTimer>("regions.check");
  // Checked where the cut changed the part (its untouched faces are the
  // input's): the whole-part check cost 20 ms here.
  auto ok = [&](const TopoDS_Shape& x) { return !x.IsNull() && solid_count(x) == 1 && valid_changed(solid, x); };
  if (!ok(r))
  {
    r  = single_solid(walls);
    hs = nullptr;
  }
  if (!ok(r))
    return no("invalid result");
  // (A sanity check: the exact integrals were 50 ms each on c2-rings-loft's lofted ring, Shell 2.)
  const double vo = rough_volume_by_faces(solid), vr = rough_volume_by_faces(r);
  if (!(vr > 0 && vr < vo))
    return no("volume out of range");
  lap = std::make_unique<KernelTimer>("regions.history");
  if (!hs.IsNull())
    chain.push_back(hs);
  out.result  = r;
  out.history = shell_history(solid, r, chain, chain, sources, {});
  return true;
}

// ------------------------------------------------------------------ slabs

// Bumped by each Shell: normal_at's projectors of the one before dropped.
std::atomic<unsigned> projectors_gen{0};

gp_Dir normal_at_uv(const TopoDS_Face& f, double u, double v);

// Outward normal of `f` at the projection of `p` (a thread's projector of a surface made once in a Shell: its search
// grid, as GeomAPI_ProjectPointOnSurf's constructor builds it each time).
gp_Dir normal_at(const TopoDS_Face& f, const gp_Pnt& p)
{
  using Projector = std::pair<occ::handle<Geom_Surface>, std::unique_ptr<GeomAPI_ProjectPointOnSurf>>;
  thread_local std::vector<Projector> projectors;
  thread_local unsigned               gen = 0;
  if (gen != projectors_gen.load(std::memory_order_relaxed))
  {
    projectors.clear();
    gen = projectors_gen.load(std::memory_order_relaxed);
  }
  const occ::handle<Geom_Surface> S  = BRep_Tool::Surface(f);
  GeomAPI_ProjectPointOnSurf*     pr = nullptr;
  for (const Projector& q : projectors)
    if (q.first == S)
      pr = q.second.get();
  if (pr == nullptr)
  {
    if (projectors.size() >= 64)
      projectors.erase(projectors.begin());
    double u0, u1, v0, v1;
    S->Bounds(u0, u1, v0, v1);
    auto made = std::make_unique<GeomAPI_ProjectPointOnSurf>();
    made->Init(S, u0, u1, v0, v1, Precision::Confusion());
    pr = made.get();
    projectors.emplace_back(S, std::move(made));
  }
  pr->Perform(p);
  double u = 0, v = 0;
  if (pr->NbPoints() > 0)
    pr->LowerDistanceParameters(u, v);
  return normal_at_uv(f, u, v);
}

// Outward normal of `f` at (u, v) on its surface.
gp_Dir normal_at_uv(const TopoDS_Face& f, double u, double v)
{
  using Bounds = std::pair<occ::handle<TopoDS_TShape>, std::array<double, 4>>;
  thread_local std::vector<Bounds> bounds;
  thread_local unsigned            gen = 0;
  if (gen != projectors_gen.load(std::memory_order_relaxed))
  {
    bounds.clear();
    gen = projectors_gen.load(std::memory_order_relaxed);
  }
  // (A foot on the face's bound moved a hair inside: on a knot where the surface is only C0 the normal is the face's
  // side's, not whichever span the last bit of u picks.)
  const std::array<double, 4>* b = nullptr;
  for (const Bounds& q : bounds)
    if (q.first == f.TShape())
      b = &q.second;
  if (b == nullptr)
  {
    if (bounds.size() >= 256)
      bounds.clear();
    std::array<double, 4> fb;
    BRepTools::UVBounds(f, fb[0], fb[1], fb[2], fb[3]);
    bounds.emplace_back(f.TShape(), fb);
    b = &bounds.back().second;
  }
  auto inside = [](double& x, double lo, double hi) {
    const double e = 1e-9 * (hi - lo);
    if (std::abs(x - lo) < 1e3 * e)
      x = lo + e;
    else if (std::abs(x - hi) < 1e3 * e)
      x = hi - e;
  };
  const double pu = u, pv = v;
  inside(u, (*b)[0], (*b)[1]);
  inside(v, (*b)[2], (*b)[3]);
  BRepAdaptor_Surface s(f);
  BRepLProp_SLProps   lp(s, pu, pv, 1, 1e-9);
  gp_Dir              n = lp.IsNormalDefined() ? lp.Normal() : gp_Dir(0, 0, 1);
  if (pu != u || pv != v)
  {
    // Only a crease (the other span's normal) takes the inner one: on a smooth face the foot's own stays exact.
    BRepLProp_SLProps in(s, u, v, 1, 1e-9);
    if (in.IsNormalDefined() && (!lp.IsNormalDefined() || in.Normal().Angle(n) > 1e-6))
      n = in.Normal();
  }
  return f.Orientation() == TopAbs_REVERSED ? n.Reversed() : n;
}

// Outward normal of `f` at the foot of `p`, searched from (u, v) near it (no projector's grid over the whole surface,
// 0.2 ms each on c2-impeller-loft's lofted faces). (A search that ends farther off than it started (a cone's vertex
// at u 6.44 past its bound 2 pi, held there 38 mm away: cf-snap-hook's Shell 1) is the whole projection's.)
gp_Dir normal_near(const TopoDS_Face& f, const gp_Pnt& p, double u, double v)
{
  try
  {
    const BRepAdaptor_Surface s(f, false);
    Extrema_GenLocateExtPS    loc(s);
    loc.Perform(p, u, v);
    if (loc.IsDone() && std::sqrt(loc.SquareDistance()) <= s.Value(u, v).Distance(p) + Precision::Confusion())
    {
      double fu, fv;
      loc.Point().Parameter(fu, fv);
      return normal_at_uv(f, fu, fv);
    }
  }
  catch (const Standard_Failure&)
  {
  }
  return normal_at(f, p);
}

// Outward normal of `f` at parameter `w` of its edge `e`: at the edge's place on it, no projection.
gp_Dir normal_on_edge(const TopoDS_Face& f, const TopoDS_Edge& e, double w)
{
  double                          a, b;
  const occ::handle<Geom2d_Curve> pc = BRep_Tool::CurveOnSurface(e, f, a, b);
  if (pc.IsNull())
    return normal_at(f, BRepAdaptor_Curve(e).Value(w));
  const gp_Pnt2d uv = pc->Value(w);
  return normal_at_uv(f, uv.X(), uv.Y());
}

// Outward normal of `f` at the foot of its vertex `v`, searched from the vertex's place on it. (That place itself, a
// tolerance off the vertex's point, tilted c2-rings-loft's corners by 1e-5 rad, enough to lose its Shell.)
gp_Dir normal_at_vertex(const TopoDS_Face& f, const TopoDS_Vertex& v)
{
  const gp_Pnt P = BRep_Tool::Pnt(v);
  try
  {
    const gp_Pnt2d uv = BRep_Tool::Parameters(v, f);
    return normal_near(f, P, uv.X(), uv.Y());
  }
  catch (const Standard_Failure&)
  {
  }
  return normal_at(f, P);
}

// A point inside face `f` and its outward normal.
bool inner_point(const TopoDS_Face& f, gp_Pnt& p, gp_Dir& n)
{
  double u0, u1, v0, v1;
  BRepTools::UVBounds(f, u0, u1, v0, v1);
  BRepAdaptor_Surface s(f);
  for (int k = 0; k < 49; ++k)
  {
    const double fu = k == 0 ? 0.5 : ((k % 7) + 0.5) / 7.0, fv = k == 0 ? 0.5 : ((k / 7) + 0.5) / 7.0;
    gp_Pnt2d     uv(u0 + (u1 - u0) * fu, v0 + (v1 - v0) * fv);
    BRepClass_FaceClassifier fc(f, uv, 1e-9);
    if (fc.State() != TopAbs_IN)
      continue;
    BRepLProp_SLProps lp(s, uv.X(), uv.Y(), 1, 1e-9);
    if (!lp.IsNormalDefined())
      continue;
    n = f.Orientation() == TopAbs_REVERSED ? lp.Normal().Reversed() : lp.Normal();
    p = lp.Value();
    return true;
  }
  return false;
}

// +1 when `e` runs forward in face `f` (the face lies to the left of it,
// seen from the outward normal), -1 otherwise.
double edge_sense(const TopoDS_Edge& e, const TopoDS_Face& f)
{
  for (TopExp_Explorer x(f, TopAbs_EDGE); x.More(); x.Next())
    if (x.Current().IsSame(e))
      return x.Current().Orientation() == TopAbs_REVERSED ? -1.0 : 1.0;
  return 1.0;
}

// The solid swept by face `f` moving `d` along its outward normal (d < 0:
// into the solid). Faces of the slab other than `f` itself are recorded as
// Generated from `src`.
// The centre a point of a convex blend face rounds: on the axis of a
// cylinder or cone, on the tube circle of a torus. False for other faces.
bool blend_centre(const BRepAdaptor_Surface& s, const gp_Pnt& p, gp_Pnt& c)
{
  switch (s.GetType())
  {
    case GeomAbs_Cylinder:
    case GeomAbs_Cone: {
      const gp_Lin ax(s.GetType() == GeomAbs_Cylinder ? s.Cylinder().Axis() : s.Cone().Axis());
      c = ElCLib::Value(ElCLib::Parameter(ax, p), ax);
      return true;
    }
    case GeomAbs_Sphere:
      c = s.Sphere().Location();
      return true;
    case GeomAbs_Torus: {
      const gp_Torus tor = s.Torus();
      const gp_Ax1   ax = tor.Axis();
      const gp_Lin   l(ax);
      const gp_Pnt   foot = ElCLib::Value(ElCLib::Parameter(l, p), l);
      gp_Vec         radial(foot, p);
      const gp_Vec   along(ax.Direction());
      radial -= along * radial.Dot(along);
      if (radial.Magnitude() < 1e-12)
        return false;
      c = tor.Location().Translated(radial.Normalized() * tor.MajorRadius());
      return true;
    }
    default:
      return false;
  }
}

// A convex cylinder, cone or torus face (a fillet, a chamfer's corner cone:
// its outward normal points away from its centre) whose offset by `d`
// (d < 0: inward) reaches or passes its centre everywhere: the face lies
// within |d| of its axis (cylinder, cone) or tube circle (torus).
bool collapsing_blend(const TopoDS_Face& f, double d)
{
  if (!(d < 0))
    return false;
  BRepAdaptor_Surface s(f);
  gp_Pnt              p, c;
  gp_Dir              n;
  const bool          inner = inner_point(f, p, n);
  const bool          centre = inner && blend_centre(s, p, c);
  if (std::getenv("NOSHAPE_SHELL_DEBUG") && s.GetType() == GeomAbs_Cone)
    std::fprintf(stderr, "slabs: cone: inner %d centre %d convex %g\n", (int)inner, (int)centre, centre ? gp_Vec(c, p).Dot(gp_Vec(n)) : 0.0);
  if (!centre || !(gp_Vec(c, p).Dot(gp_Vec(n)) > 0))
    return false;
  if (s.GetType() == GeomAbs_Torus)
    return -d >= s.Torus().MinorRadius() * (1 - 1e-9);
  if (s.GetType() == GeomAbs_Sphere)
    return -d >= s.Sphere().Radius() * (1 - 1e-9);
  // The farthest point from the axis, on the face's edges (its UV box can
  // reach past a cone's apex triangle: P1-16's chamfer corners).
  const gp_Lin ax(s.GetType() == GeomAbs_Cylinder ? s.Cylinder().Axis() : s.Cone().Axis());
  double       rmax = 0;
  for (TopExp_Explorer x(f, TopAbs_EDGE); x.More(); x.Next())
  {
    if (BRep_Tool::Degenerated(TopoDS::Edge(x.Current())))
      continue;
    BRepAdaptor_Curve c(TopoDS::Edge(x.Current()));
    for (int k = 0; k <= 8; ++k)
      rmax = std::max(rmax, ax.Distance(c.Value(c.FirstParameter() + (c.LastParameter() - c.FirstParameter()) * k / 8)));
  }
  if (std::getenv("NOSHAPE_SHELL_DEBUG") && s.GetType() == GeomAbs_Cone)
    std::fprintf(stderr, "slabs: cone rmax %g, wall %g\n", rmax, -d);
  return rmax > 0 && -d >= rmax * (1 - 1e-6);
}

// A kept planar face lower than the wall: square to a kept planar neighbour across one of its edges and all of it
// nearer that neighbour's plane than `t` (Shell 4's 0.1 mm skirt under its front rounds). OCCT's offset can't drop it
// (155 ms for an empty offset there); the quadric path makes it vanish.
bool low_strip(const TopoDS_Shape& solid, const ShapeIMap& removed, double t)
{
  ShapeAncMap ef;
  TopExp::MapShapesAndUniqueAncestors(solid, TopAbs_EDGE, TopAbs_FACE, ef);
  auto plane_of = [](const TopoDS_Face& f, gp_Pln& p) {
    BRepAdaptor_Surface s(f, false);
    if (s.GetType() != GeomAbs_Plane)
      return false;
    p = s.Plane();
    return true;
  };
  for (TopExp_Explorer fx(solid, TopAbs_FACE); fx.More(); fx.Next())
  {
    const TopoDS_Face& c = TopoDS::Face(fx.Current());
    gp_Pln             pc;
    if (removed.Contains(c) || !plane_of(c, pc))
      continue;
    for (TopExp_Explorer ex(c, TopAbs_EDGE); ex.More(); ex.Next())
    {
      const ShapeList* fs = ef.Seek(ex.Current());
      if (fs == nullptr || fs->Extent() != 2)
        continue;
      const TopoDS_Face b = TopoDS::Face(fs->First().IsSame(c) ? fs->Last() : fs->First());
      gp_Pln            pb;
      if (b.IsSame(c) || removed.Contains(b) || !plane_of(b, pb) || std::abs(pc.Axis().Direction().Dot(pb.Axis().Direction())) > 1e-6)
        continue;
      bool low = true;
      for (TopExp_Explorer ce(c, TopAbs_EDGE); ce.More() && low; ce.Next())
      {
        if (BRep_Tool::Degenerated(TopoDS::Edge(ce.Current())))
          continue;
        BRepAdaptor_Curve cc(TopoDS::Edge(ce.Current()));
        for (int k = 0; k <= 8 && low; ++k)
          low = pb.Distance(cc.Value(cc.FirstParameter() + (cc.LastParameter() - cc.FirstParameter()) * k / 8)) < t * (1 - 1e-9);
      }
      if (low)
        return true;
    }
  }
  return false;
}

// The solid sector of a convex blend face: everything between the face and
// its centre over the face's (u, v) box (a cylinder or cone wedge from the
// axis; for a torus its tube's disc sector revolved about the axis). Exact
// primitives: a revolved section with an edge on the axis made the
// booleans fail at a cone's apex (qa5).
TopoDS_Shape blend_sector(const TopoDS_Face& f)
{
  BRepAdaptor_Surface s(f);
  double              u0, u1, v0, v1;
  BRepTools::UVBounds(f, u0, u1, v0, v1);
  if (!(u1 - u0 > 1e-9) || !(v1 - v0 > 1e-12))
    return TopoDS_Shape();
  gp_Ax1 axis;
  if (s.GetType() == GeomAbs_Cylinder)
    axis = s.Cylinder().Axis();
  else if (s.GetType() == GeomAbs_Cone)
    axis = s.Cone().Axis();
  else if (s.GetType() == GeomAbs_Torus)
    axis = s.Torus().Axis();
  else
    return TopoDS_Shape();
  // The surface's angle u runs about its axis in the sense of the frame's
  // z: rotating a point by +du about `axis` lands on u + du when the frame
  // is direct.
  const gp_Ax3 frame = s.GetType() == GeomAbs_Cylinder ? s.Cylinder().Position() : s.GetType() == GeomAbs_Cone ? s.Cone().Position() : s.Torus().Position();
  const gp_Dir z = frame.Direct() ? axis.Direction() : axis.Direction().Reversed();
  const gp_Ax1 turn(axis.Location(), z);
  TopoDS_Shape r;
  if (s.GetType() == GeomAbs_Torus)
  {
    // The tube's disc sector at u0: centre, the arc from v0 to v1.
    const gp_Pnt a = s.Value(u0, v0), m = s.Value(u0, (v0 + v1) / 2), b = s.Value(u0, v1);
    gp_Pnt       c;
    if (!blend_centre(s, m, c))
      return TopoDS_Shape();
    TopoDS_Wire w;
    try
    {
      occ::handle<Geom_TrimmedCurve> arc = GC_MakeArcOfCircle(a, m, b).Value();
      BRepBuilderAPI_MakeWire        mw(BRepBuilderAPI_MakeEdge(c, a).Edge(), BRepBuilderAPI_MakeEdge(arc).Edge(), BRepBuilderAPI_MakeEdge(b, c).Edge());
      if (!mw.IsDone())
        return TopoDS_Shape();
      w = mw.Wire();
    }
    catch (const Standard_Failure&)
    {
      return TopoDS_Shape();
    }
    BRepBuilderAPI_MakeFace mf(w, true);
    if (!mf.IsDone())
      return TopoDS_Shape();
    BRepPrimAPI_MakeRevol mk(mf.Face(), turn, u1 - u0);
    if (!mk.IsDone())
      return TopoDS_Shape();
    r = mk.Shape();
  }
  else
  {
    const gp_Lin ax(axis);
    const gp_Pnt a0 = s.Value(u0, v0), a1 = s.Value(u0, v1);
    double       h0 = ElCLib::Parameter(ax, a0), h1 = ElCLib::Parameter(ax, a1);
    double       r0 = ax.Distance(a0), r1 = ax.Distance(a1);
    if (s.GetType() == GeomAbs_Cone)
    {
      // The axial extent from the face's edges, the radii from the cone
      // (the UV box can reach past an apex triangle's apex: P1-16).
      h0 = 1e300;
      h1 = -1e300;
      for (TopExp_Explorer x(f, TopAbs_EDGE); x.More(); x.Next())
      {
        BRepAdaptor_Curve c(TopoDS::Edge(x.Current()));
        for (int k = 0; k <= 8; ++k)
        {
          const double h = ElCLib::Parameter(ax, c.Value(c.FirstParameter() + (c.LastParameter() - c.FirstParameter()) * k / 8));
          h0 = std::min(h0, h);
          h1 = std::max(h1, h);
        }
      }
      const gp_Cone cone = s.Cone();
      const double  t    = std::tan(cone.SemiAngle());
      const double  hl   = ElCLib::Parameter(ax, cone.Location());
      auto          rad  = [&](double h) {
        const double r = cone.RefRadius() + (h - hl) * t;
        return std::abs(r) < 1e-9 * (1 + cone.RefRadius()) ? 0.0 : std::abs(r);
      };
      r0 = rad(h0);
      r1 = rad(h1);
      if (!(h1 > h0) || (r0 == 0 && r1 == 0))
        return TopoDS_Shape();
    }
    // Base at the lower end along z, x towards the face's u0 side.
    const double hz0 = h0 * axis.Direction().Dot(z), hz1 = h1 * axis.Direction().Dot(z);
    const bool   base0 = hz0 <= hz1;
    const gp_Pnt base = ElCLib::Value(base0 ? h0 : h1, ax);
    // Towards the face's u0 side: the frame's direction at angle u0.
    const gp_Vec xv = gp_Vec(frame.XDirection()) * std::cos(u0) + gp_Vec(frame.YDirection()) * std::sin(u0);
    const double H  = std::abs(h1 - h0);
    if (xv.Magnitude() < 1e-12 || !(H > 1e-12))
      return TopoDS_Shape();
    const gp_Ax2 fr(base, z, gp_Dir(xv));
    // A cone's sector as the cylinder wedge of its larger radius: the
    // common with the solid trims the rest, and a wedge with the cone's apex
    // made the booleans fail (P1-16's chamfer corners).
    r = BRepPrimAPI_MakeCylinder(fr, s.GetType() == GeomAbs_Cylinder ? s.Cylinder().Radius() : std::max(r0, r1), H, u1 - u0).Shape();
  }
  if (r.IsNull() || !BRepCheck_Analyzer(r).IsValid() || !(volume_of(r) > 0))
    return TopoDS_Shape();
  return r;
}

TopoDS_Face polygon_face(const std::vector<gp_Pnt>& pts);

// The slab of a cylinder or cone face bounded by two of its parallels and two
// of its rulings (closed faces are split first; a cone's may end at its apex),
// exact: its section in the plane of the first ruling (a parallelogram: the
// normal is the same along a ruling) revolved about the axis. OCCT's simple
// offset makes a cone's walls along the parallels B-spline surfaces and a
// cylinder's edges B-spline curves, and the slabs' fuse took seconds on them
// (Shell on a chamfered part: 5–13 s). Null when the face is anything else.
TopoDS_Shape revolved_slab(const TopoDS_Face& f, double d)
{
  BRepAdaptor_Surface s(f);
  if (s.GetType() != GeomAbs_Cone && s.GetType() != GeomAbs_Cylinder)
    return TopoDS_Shape();
  double u0, u1, v0, v1;
  BRepTools::UVBounds(f, u0, u1, v0, v1);
  if (!(u1 - u0 > 1e-6) || !(u1 - u0 < 2 * M_PI - 1e-6) || !(v1 - v0 > 1e-9))
    return TopoDS_Shape();
  int wires = 0;
  for (TopExp_Explorer w(f, TopAbs_WIRE); w.More(); w.Next())
    ++wires;
  if (wires != 1)
    return TopoDS_Shape();
  const double tu = 1e-9 * (1 + std::abs(u0) + std::abs(u1)), tv = 1e-9 * (1 + std::abs(v0) + std::abs(v1));
  for (TopExp_Explorer x(f, TopAbs_EDGE); x.More(); x.Next())
  {
    const TopoDS_Edge& e = TopoDS::Edge(x.Current());
    double                     a, b;
    const Handle(Geom2d_Curve) c = BRep_Tool::CurveOnSurface(e, f, a, b);
    if (c.IsNull())
      return TopoDS_Shape();
    Geom2dAdaptor_Curve ac(c, a, b);
    if (ac.GetType() != GeomAbs_Line)
      return TopoDS_Shape();
    const gp_Lin2d l = ac.Line();
    if (std::abs(l.Direction().Y()) < 1e-12)
    {
      const double v = l.Location().Y();
      if (std::abs(v - v0) > tv && std::abs(v - v1) > tv)
        return TopoDS_Shape();
    }
    else if (std::abs(l.Direction().X()) < 1e-12)
    {
      const double u = l.Location().X();
      if (std::abs(u - u0) > tu && std::abs(u - u1) > tu)
        return TopoDS_Shape();
    }
    else
      return TopoDS_Shape();
  }
  gp_Pnt pm;
  gp_Vec du, dv;
  s.D1(u0, (v0 + v1) / 2, pm, du, dv);
  gp_Vec n = du.Crossed(dv);
  if (n.Magnitude() < 1e-12)
    return TopoDS_Shape();
  n.Normalize();
  if (f.Orientation() == TopAbs_REVERSED)
    n.Reverse();
  const gp_Pnt pa = s.Value(u0, v0), pb = s.Value(u0, v1);
  const gp_Ax3 ax3 = s.GetType() == GeomAbs_Cone ? s.Cone().Position() : s.Cylinder().Position();
  const gp_Ax1 axis(ax3.Location(), ax3.Direct() ? ax3.Direction() : ax3.Direction().Reversed());
  // The section stays on one side of the axis (a cone's apex on it).
  const gp_Lin al(axis);
  auto         radial_of = [&](const gp_Pnt& p) { return gp_Vec(ElCLib::Value(ElCLib::Parameter(al, p), al), p); };
  gp_Vec       radial = radial_of(pa).Magnitude() > radial_of(pb).Magnitude() ? radial_of(pa) : radial_of(pb);
  if (radial.Magnitude() < 1e-7)
    return TopoDS_Shape();
  radial.Normalize();
  const std::vector<gp_Pnt> quad = {pa, pb, pb.Translated(n * d), pa.Translated(n * d)};
  int                       on_axis = 0;
  for (const gp_Pnt& q : quad)
  {
    const double side = gp_Vec(axis.Location(), q).Dot(radial);
    if (side < -1e-9)
      return TopoDS_Shape();
    if (side <= 1e-7)
    {
      if (al.Distance(q) > 1e-9)
        return TopoDS_Shape();
      ++on_axis;
    }
  }
  // Only the apex (one of the face's corners) may lie on the axis.
  if (on_axis > 1 || (on_axis == 1 && al.Distance(pa) > 1e-9 && al.Distance(pb) > 1e-9))
    return TopoDS_Shape();
  const TopoDS_Face face = polygon_face(quad);
  if (face.IsNull())
    return TopoDS_Shape();
  BRepPrimAPI_MakeRevol mk(face, axis, u1 - u0);
  if (!mk.IsDone())
    return TopoDS_Shape();
  TopoDS_Shape r = mk.Shape();
  if (r.ShapeType() != TopAbs_SOLID)
    return TopoDS_Shape();
  // Its corners on the face's are the face's to the last bit, and its straight edges run through them
  // (rotation rounds them 1e-16 off: OCCT then grows tolerances where they meet other slabs' edges, and
  // the Rust Boolean declines such meetings).
  std::vector<gp_Pnt> corners;
  for (TopExp_Explorer x(f, TopAbs_VERTEX); x.More(); x.Next())
    corners.push_back(BRep_Tool::Pnt(TopoDS::Vertex(x.Current())));
  BRep_Builder bb;
  ShapeIMap    vs, es;
  TopExp::MapShapes(r, TopAbs_VERTEX, vs);
  TopExp::MapShapes(r, TopAbs_EDGE, es);
  for (int i = 1; i <= vs.Extent(); ++i)
  {
    const TopoDS_Vertex& v = TopoDS::Vertex(vs(i));
    const gp_Pnt         p = BRep_Tool::Pnt(v);
    for (const gp_Pnt& c : corners)
      if (p.Distance(c) < 1e-9 && p.Distance(c) > 0)
      {
        bb.UpdateVertex(v, c, BRep_Tool::Tolerance(v));
        break;
      }
  }
  for (int i = 1; i <= es.Extent(); ++i)
  {
    const TopoDS_Edge& e = TopoDS::Edge(es(i));
    double             a, b;
    TopLoc_Location    loc;
    const Handle(Geom_Curve) c = BRep_Tool::Curve(e, loc, a, b);
    if (c.IsNull() || !loc.IsIdentity() || c->DynamicType() != STANDARD_TYPE(Geom_Line))
      continue;
    TopoDS_Vertex v0, v1;
    TopExp::Vertices(e, v0, v1);
    const gp_Pnt p0 = BRep_Tool::Pnt(v0), p1 = BRep_Tool::Pnt(v1);
    if (v0.Orientation() != TopAbs_FORWARD || p0.Distance(p1) < 1e-9 || std::abs(p0.Distance(p1) - (b - a)) > 1e-9)
      continue;
    const gp_Dir dir(gp_Vec(p0, p1));
    bb.UpdateEdge(e, new Geom_Line(p0.Translated(gp_Vec(dir) * -a), dir), BRep_Tool::Tolerance(e));
  }
  // The second half of a split closed cone (from u0 to its surface's seam): its revolved cones turned back onto the
  // surface's x, their curves shifted to match, so both halves' offsets share a frame. Unify kept whichever half came
  // first, and the second's frame half a turn round put the wall's seam opposite the hole's: its rim circle split in two
  // (fuzz shell 8b2df1c3, live one edge).
  const auto on_seam = [](double u) { return std::abs(std::remainder(u, 2 * M_PI)) < 1e-9 * (1 + std::abs(u)); };
  if (s.GetType() != GeomAbs_Cone || !on_seam(u1) || on_seam(u0) || std::getenv("NOSHAPE_SHELL_NO_CONE_FRAME"))
    return r;
  ShapeIMap fs;
  TopExp::MapShapes(r, TopAbs_FACE, fs);
  for (int i = 1; i <= fs.Extent(); ++i)
  {
    const TopoDS_Face&                     g = TopoDS::Face(fs(i));
    TopLoc_Location                        gl;
    const occ::handle<Geom_Surface>        gs = BRep_Tool::Surface(g, gl);
    const occ::handle<Geom_ConicalSurface> cs = occ::down_cast<Geom_ConicalSurface>(gs);
    if (cs.IsNull() || !gl.IsIdentity())
      continue;
    gp_Cone      c = cs->Cone();
    const gp_Ax3 p = c.Position();
    const gp_Vec z(p.Direction()), xs(ax3.XDirection());
    const gp_Vec x = xs - z * xs.Dot(z);
    bool         closed = false;
    for (TopExp_Explorer e(g, TopAbs_EDGE); e.More() && !closed; e.Next())
      closed = BRep_Tool::IsClosed(TopoDS::Edge(e.Current()), g);
    if (x.Magnitude() < 1e-9 || closed)
      continue;
    gp_Ax3 q(p.Location(), p.Direction(), gp_Dir(x));
    if (!p.Direct())
      q.YReverse();
    c.SetPosition(q);
    double du = 0, dv = 0;
    ElSLib::Parameters(c, ElSLib::Value(0, 0, cs->Cone()), du, dv);
    if (std::abs(dv) > 1e-9)
      continue;
    const occ::handle<Geom_ConicalSurface> ns = new Geom_ConicalSurface(c);
    ShapeIMap                              ges;
    TopExp::MapShapes(g, TopAbs_EDGE, ges);
    for (int k = 1; k <= ges.Extent(); ++k)
    {
      const TopoDS_Edge&               e = TopoDS::Edge(ges(k));
      double                           a, b;
      const occ::handle<Geom2d_Curve> pc = BRep_Tool::CurveOnSurface(e, g, a, b);
      if (pc.IsNull())
        continue;
      const double tol = BRep_Tool::Tolerance(e);
      bb.UpdateEdge(e, occ::down_cast<Geom2d_Curve>(pc->Translated(gp_Vec2d(du, 0))), ns, gl, tol);
      bb.Range(e, ns, gl, a, b);
      bb.UpdateEdge(e, occ::handle<Geom2d_Curve>(), gs, gl, tol);
    }
    bb.UpdateFace(g, ns, gl, BRep_Tool::Tolerance(g));
  }
  return BRepCheck_Analyzer(r).IsValid() ? r : TopoDS_Shape();
}

// Slab `r` without INTERNAL faces (a prism of a face with an internal edge sweeps it into an internal face, which
// the slab fuse then can't take; the caps keep the edge, as INTERNAL edges noshape's Boolean takes); `r` itself if
// it has none.
TopoDS_Shape without_internal_faces(const TopoDS_Shape& r)
{
  bool any = false;
  for (TopExp_Explorer x(r, TopAbs_FACE); x.More() && !any; x.Next())
    any = x.Current().Orientation() == TopAbs_INTERNAL || x.Current().Orientation() == TopAbs_EXTERNAL;
  if (!any || r.ShapeType() != TopAbs_SOLID)
    return r;
  BRep_Builder bb;
  TopoDS_Solid so;
  bb.MakeSolid(so);
  for (TopoDS_Iterator sh(r); sh.More(); sh.Next())
  {
    if (sh.Value().ShapeType() != TopAbs_SHELL)
      continue;
    TopoDS_Shell out;
    bb.MakeShell(out);
    for (TopoDS_Iterator f(sh.Value()); f.More(); f.Next())
      if (f.Value().Orientation() == TopAbs_FORWARD || f.Value().Orientation() == TopAbs_REVERSED)
        bb.Add(out, f.Value());
    if (!TopoDS_Iterator(out).More())
      continue;
    out.Closed(true);
    bb.Add(so, out);
  }
  return BRepCheck_Analyzer(so).IsValid() ? TopoDS_Shape(so) : r;
}

// A planar face's outward normal, with no point of it needed (a ring too thin for inner_point's samples: the 0.07 mm
// sliver of the shell corpus's 40-face part).
bool plane_normal(const TopoDS_Face& f, gp_Dir& n)
{
  BRepAdaptor_Surface s(f, false);
  if (s.GetType() != GeomAbs_Plane)
    return false;
  const gp_Ax3 ax = s.Plane().Position();
  n               = ax.Direct() ? ax.Direction() : ax.Direction().Reversed();
  if (f.Orientation() == TopAbs_REVERSED)
    n.Reverse();
  return true;
}

// The slab route's retry's work bound (by_slabs_retried): 1b21da33's 96 slabs, built again from outside their faces,
// take 1.5 M steps on the Mac.
constexpr uint64_t SLAB_WORK = 4500000;

// The most work, over all threads, a way of building a Shell may take, well over what the most of those it builds take
// (qa's 1,688 Shells): the others went on for up to 30 s of CPU before the same error.
constexpr uint64_t OFFSET_WORK      = 400000;   // OCCT's offset: 0.14 M
constexpr uint64_t OFFSET_EXACT     = 15000;    // its exact searches where an edge meets a face: 1,410 (up to 0.3 ms each)
constexpr uint64_t POCKET_WORK      = 1500000;  // the pocket cut a slab at a time: 0.1 M
constexpr uint64_t POCKET_GROWN     = 250000;   // the pocket grown from the openings: none of them builds so
constexpr uint64_t OUTER_SLABS_WORK = 14000000; // the slabs outward, their fuse and all after it: 9.1 M
constexpr uint64_t SLABS_AFTER_OFFSET = 2000000; // the same once the offset ran out of its steps: none of them builds so

void say_work(const char* what, const ScopedWork& work)
{
  if (std::getenv("NOSHAPE_SHELL_DEBUG") != nullptr)
    std::fprintf(stderr, "%s: work %llu steps%s\n", what, (unsigned long long)work.w.used, work.w.hit ? " (spent)" : "");
}

// The offset sheets' work bound (op_shell_solid_unbudgeted), over all threads: a hose cup's 2.5 mm, the most of those
// that build, takes 2.3 M steps.
constexpr uint64_t SHEET_WORK = 4000000;
// All of a large part's at last, where the ones that may bound the cavity made no body.
constexpr uint64_t LARGE_SHEET_WORK = 150000;
// Theirs before the slabs, for an outward wall past its opening: those that build take up to 253,000 steps (a box with
// filleted edges and holes); a sprocket's teeth, twice this and more, end in no body.
constexpr uint64_t RIM_WORK = 280000;
// Making the sheets alone, before they are joined, outward or for a large part: those that build take up to 5,000 of these
// steps.
constexpr uint64_t SHEETS_MAKING = 15000;

// While one lives a time budget running on this thread waits `more` seconds longer, and what the work took isn't on it.
struct OwnTime
{
  Deadline* const d = t_deadline;
  const double    more, from = d == nullptr ? 0 : deadline_now(*d);
  explicit OwnTime(double seconds) : more(seconds) { shift(more); }
  ~OwnTime() { shift(took() - more); }
  double took() const { return d == nullptr ? 0 : deadline_now(*d) - from; }
  OwnTime(const OwnTime&)            = delete;
  OwnTime& operator=(const OwnTime&) = delete;

private:
  void shift(double by) const
  {
    if (d == nullptr)
      return;
    d->at += by;
#ifdef __linux__
    budget_limit += by;
#endif
  }
};

// Inward slabs of faces OCCT's simple offset thickens, built from a quarter of the wall outside the face (the retry of
// by_slabs_retried), and how many were built.
thread_local bool t_slab_overshoot = false;
thread_local int  t_simple_slabs   = 0;
// by_slabs_retried's plain attempt: whether a free-form face had a simple slab, and the slabs' fuse was done.
thread_local bool t_slab_free_form = false;
thread_local bool t_slab_fused     = false;
// Whether slab() makes the straight edges OCCT leaves as B-splines lines (the slabs' second try), and whether one had any.
thread_local bool t_slab_lines    = false;
thread_local bool t_slab_straight = false;

bool free_form(const TopoDS_Face& f)
{
  const GeomAbs_SurfaceType k = BRepAdaptor_Surface(f, false).GetType();
  return !(k == GeomAbs_Plane || k == GeomAbs_Cylinder || k == GeomAbs_Cone || k == GeomAbs_Sphere || k == GeomAbs_Torus);
}

// Face `f` offset by `e` along its outward normal `n` at its point `p`.
TopoDS_Face offset_out(const TopoDS_Face& f, const gp_Pnt& p, const gp_Dir& n, double e)
{
  for (double sg : {1.0, -1.0})
  {
    BRepOffsetAPI_MakeOffsetShape mo;
    mo.PerformBySimple(f, sg * e);
    if (!mo.IsDone())
      continue;
    TopExp_Explorer x(mo.Shape(), TopAbs_FACE);
    if (!x.More())
      continue;
    const TopoDS_Face        o = TopoDS::Face(x.Current());
    GeomAPI_ProjectPointOnSurf pr(p, BRep_Tool::Surface(o));
    if (pr.NbPoints() > 0 && gp_Vec(p, pr.NearestPoint()).Dot(gp_Vec(n)) > 0)
      return o;
  }
  return TopoDS_Face();
}

// The straight edges OCCT's simple offset leaves as B-splines (degree 1, two poles) made the lines they are, their parameters
// kept: along the seam of a sleeve one wall thick its two faces' slabs have two such, one longer, which no Boolean told to
// overlap, and the slabs' union lost one. Not `change`: only whether there are any.
bool straight_edges_as_lines(const TopoDS_Shape& s, bool change)
{
  bool      any = false;
  ShapeIMap edges;
  TopExp::MapShapes(s, TopAbs_EDGE, edges);
  for (int i = 1; i <= edges.Extent(); ++i)
  {
    const TopoDS_Edge&                   e = TopoDS::Edge(edges(i));
    TopLoc_Location                      loc;
    double                               a = 0, b = 0;
    const occ::handle<Geom_Curve>        c = BRep_Tool::Curve(e, loc, a, b);
    const occ::handle<Geom_BSplineCurve> k = c.IsNull() ? occ::handle<Geom_BSplineCurve>() : occ::down_cast<Geom_BSplineCurve>(c);
    if (k.IsNull() || k->Degree() != 1 || k->NbPoles() != 2 || k->IsRational() || k->IsPeriodic())
      continue;
    const gp_Vec along(k->Pole(1), k->Pole(2));
    const double length = along.Magnitude(), range = k->LastParameter() - k->FirstParameter();
    if (length < 1e-9 || std::abs(length - range) > 1e-9 * range)
      continue;
    any = true;
    if (!change)
      break;
    const gp_Dir       dir(along);
    const BRep_Builder builder;
    builder.UpdateEdge(e, occ::handle<Geom_Curve>(new Geom_Line(k->Pole(1).Translated(gp_Vec(dir) * -k->FirstParameter()), dir)), loc, BRep_Tool::Tolerance(e));
    builder.Range(e, a, b, true);
  }
  return any;
}

TopoDS_Shape slab(const TopoDS_Face& f, double d, const TopoDS_Shape& src, SourceMap& sources)
{
  gp_Pnt p;
  gp_Dir n;
  BRepAdaptor_Surface s(f);
  const bool          sampled = inner_point(f, p, n);
  if (!sampled && !plane_normal(f, n))
    return TopoDS_Shape();
  TopoDS_Shape r;
  if (collapsing_blend(f, d))
  {
    // A convex blend whose inward offset reaches its axis (the wall at
    // least as thick as the fillet radius): every point of its sector is
    // within the wall, so the slab is the whole sector, axis to face
    // (qa5 P1-16: R1 fillets shelled 1 and 2.5 mm; the offset collapses
    // to the axis or vanishes, and the sector was left out of the wall).
    r = blend_sector(f);
    if (std::getenv("NOSHAPE_SHELL_DEBUG"))
      std::fprintf(stderr, "slabs: collapsing blend type %d: sector %s volume %.6g\n", (int)s.GetType(), r.IsNull() ? "failed" : "ok", r.IsNull() ? 0.0 : volume_of(r));
    if (r.IsNull())
      return TopoDS_Shape();
  }
  else if (s.GetType() == GeomAbs_Plane)
  {
    // Inward, a ring too thin to sample has its holes filled (the common with the part cuts them back): the prism of
    // an ellipse on a cylinder touches the cylinder's own slab at two points, and both Booleans failed (1b21da33).
    TopoDS_Face base = f;
    if (!sampled && d < 0 && f.NbChildren() > 1)
    {
      base = TopoDS::Face(f.EmptyCopied());
      BRep_Builder().Add(base, BRepTools::OuterWire(f));
    }
    BRepPrimAPI_MakePrism mk(base, gp_Vec(n) * d);
    if (!mk.IsDone())
      return TopoDS_Shape();
    r = without_internal_faces(mk.Shape());
  }
  else
  {
    // OCCT's simple offset follows the surface normal, not always the face
    // orientation: try both signs and keep the slab on the requested side.
    const gp_Pnt q = p.Translated(gp_Vec(n) * (d * 0.5));
    if (!std::getenv("NOSHAPE_SHELL_OCCT_SLABS"))
    {
      r = revolved_slab(f, d);
      if (!r.IsNull())
      {
        BRepClass3d_SolidClassifier cl(r, q, 1e-7);
        if (cl.State() != TopAbs_IN || !BRepCheck_Analyzer(r).IsValid())
          r.Nullify();
      }
    }
    // (Every simple slab, not the free-form ones only: those alone gave 1b21da33 an empty common.)
    const bool overshoot = r.IsNull() && t_slab_overshoot && d < 0;
    if (r.IsNull())
      ++t_simple_slabs;
    if (r.IsNull() && std::getenv("NOSHAPE_SHELL_DEBUG"))
      std::fprintf(stderr, "slabs: simple offset slab for a face of type %d%s\n", (int)s.GetType(), overshoot ? ", from outside it" : "");
    // (The simple offset sets the tolerances of the face's edges, which the part shares: where it widens one past
    // 10 cm (1.77 m on one of cli-shell-gpf's Shell 3 on the Mac, every later cut of the part wrong) they are put
    // back and a copy offset instead; else the part's own, widened by up to 2.5 mm as 0.4.83 (a copy's slabs:
    // bop-pairs-cli-segv-152's Shell 3 6.8 -> 30 s).)
    std::vector<std::pair<TopoDS_Shape, double>> tols;
    for (TopExp_Explorer e(f, TopAbs_EDGE); e.More(); e.Next())
      tols.emplace_back(e.Current(), BRep_Tool::Tolerance(TopoDS::Edge(e.Current())));
    for (TopExp_Explorer v(f, TopAbs_VERTEX); v.More(); v.Next())
      tols.emplace_back(v.Current(), BRep_Tool::Tolerance(TopoDS::Vertex(v.Current())));
    const auto widened = [&] {
      bool w = false;
      for (const auto& [x, t] : tols)
        w = w || (x.ShapeType() == TopAbs_EDGE ? BRep_Tool::Tolerance(TopoDS::Edge(x)) : BRep_Tool::Tolerance(TopoDS::Vertex(x))) > t + 0.1;
      if (!w)
        return false;
      for (const auto& [x, t] : tols)
      {
        if (x.ShapeType() == TopAbs_EDGE)
          occ::down_cast<BRep_TEdge>(x.TShape())->Tolerance(t);
        else
          occ::down_cast<BRep_TVertex>(x.TShape())->Tolerance(t);
      }
      return true;
    };
    const TopoDS_Shape found = r;
    for (const bool copy : {false, true})
    {
      const TopoDS_Face own   = copy ? TopoDS::Face(BRepBuilderAPI_Copy(f).Shape()) : f;
      TopoDS_Face       base  = own;
      double            depth = d;
      if (overshoot)
      {
        base = offset_out(TopoDS::Face(BRepBuilderAPI_Copy(f).Shape()), p, n, -0.25 * d);
        if (base.IsNull())
          return TopoDS_Shape();
        depth = 1.25 * d;
      }
      r = found;
      for (double sg : {1.0, -1.0})
      {
        if (!r.IsNull())
          break;
        BRepOffsetAPI_MakeThickSolid mk;
        mk.MakeThickSolidBySimple(base, sg * depth);
        if (!mk.IsDone())
          continue;
        TopoDS_Shape c = solid_of(mk.Shape());
        if (c.IsNull())
          continue;
        BRepClass3d_SolidClassifier cl(c, q, 1e-7);
        if (cl.State() == TopAbs_IN)
        {
          // (OCCT's simple offset gives its offset face its 1e-4 working tolerance; the face's real one, so the slab
          // fuse needn't take it as tolerant.)
          BRepLib::UpdateTolerances(c, true);
          r = c;
          break;
        }
      }
      if (copy || !found.IsNull() || !widened())
        break;
    }
    if (r.IsNull() || !BRepCheck_Analyzer(r).IsValid())
      return TopoDS_Shape();
  }
  // Independent copy: booleans mishandle a tool sharing a face with the object.
  BRepBuilderAPI_Copy cp(r);
  r = cp.Shape();
  t_slab_straight = straight_edges_as_lines(r, t_slab_lines) || t_slab_straight;
  for (TopExp_Explorer e(r, TopAbs_FACE); e.More(); e.Next())
    sources.Bind(e.Current(), Source{src, (uint8_t)REL_GENERATED});
  return r;
}

TopoDS_Face polygon_face(const std::vector<gp_Pnt>& pts)
{
  BRepBuilderAPI_MakePolygon poly;
  for (const gp_Pnt& p : pts)
    poly.Add(p);
  poly.Close();
  BRepBuilderAPI_MakeFace mf(poly.Wire(), true);
  return mf.IsDone() ? mf.Face() : TopoDS_Face();
}

// Keep the part of a polygon (in a plane containing `axis`) on the side of
// the axis given by `radial`.
std::vector<gp_Pnt> clip_at_axis(const std::vector<gp_Pnt>& in, const gp_Pnt& c, const gp_Vec& radial)
{
  std::vector<gp_Pnt> r;
  const size_t        n = in.size();
  auto                side = [&](const gp_Pnt& p) { return gp_Vec(c, p).Dot(radial); };
  for (size_t i = 0; i < n; ++i)
  {
    const gp_Pnt &a = in[i], &b = in[(i + 1) % n];
    const double  sa = side(a), sb = side(b);
    if (sa >= 0)
      r.push_back(a);
    if ((sa >= 0) != (sb >= 0))
    {
      const double k = sa / (sa - sb);
      r.push_back(gp_Pnt(a.XYZ() + (b.XYZ() - a.XYZ()) * k));
    }
  }
  return r;
}

double polygon_area(const std::vector<gp_Pnt>& p)
{
  gp_Vec a(0, 0, 0);
  for (size_t i = 1; i + 1 < p.size(); ++i)
    a += gp_Vec(p[0], p[i]).Crossed(gp_Vec(p[0], p[i + 1]));
  return a.Magnitude() / 2;
}

// Sweep a cross-section polygon along edge `e` (section(param) gives it at
// a parameter). Each polygon side's face gets the source given by `owner`.
using Section = std::function<std::vector<gp_Pnt>(double)>;
TopoDS_Shape sweep_section(const TopoDS_Edge& e, const Section& section,
                           const std::vector<TopoDS_Shape>& owner, SourceMap& sources)
{
  BRepAdaptor_Curve c(e);
  const double      a = c.FirstParameter(), b = c.LastParameter();
  const double      scale = std::max(1e-9, c.Value(a).Distance(c.Value(b)));
  auto              ok = [&](const std::vector<gp_Pnt>& p) { return p.size() >= 3 && polygon_area(p) > 1e-10 * scale * scale; };
  TopoDS_Shape      r;
  std::vector<TopoDS_Shape> sides;
  if (c.GetType() == GeomAbs_Line || c.GetType() == GeomAbs_Circle)
  {
    std::vector<gp_Pnt> s0 = section(a);
    if (c.GetType() == GeomAbs_Circle)
    {
      const gp_Circ ci = c.Circle();
      s0 = clip_at_axis(s0, ci.Location(), gp_Vec(ci.Location(), c.Value(a)));
    }
    if (!ok(s0))
      return TopoDS_Shape();
    TopoDS_Face face = polygon_face(s0);
    if (face.IsNull())
      return TopoDS_Shape();
    std::vector<TopoDS_Shape> edges;
    for (BRepTools_WireExplorer w(BRepTools::OuterWire(face)); w.More(); w.Next())
      edges.push_back(w.Current());
    if (c.GetType() == GeomAbs_Line)
    {
      BRepPrimAPI_MakePrism mk(face, gp_Vec(c.Value(a), c.Value(b)));
      if (!mk.IsDone())
        return TopoDS_Shape();
      r = mk.Shape();
      for (const TopoDS_Shape& x : edges)
        sides.push_back(mk.Generated(x).IsEmpty() ? TopoDS_Shape() : mk.Generated(x).First());
    }
    else
    {
      BRepPrimAPI_MakeRevol mk(face, c.Circle().Axis(), b - a);
      if (!mk.IsDone())
        return TopoDS_Shape();
      r = mk.Shape();
      for (const TopoDS_Shape& x : edges)
        sides.push_back(mk.Generated(x).IsEmpty() ? TopoDS_Shape() : mk.Generated(x).First());
    }
    // Polygon sides follow the section points except where clipping
    // inserted some; map by nearest midpoint to the section's sides.
    std::vector<gp_Pnt> s1 = section(a);
    for (size_t i = 0; i < sides.size() && i < edges.size(); ++i)
    {
      if (sides[i].IsNull())
        continue;
      BRepAdaptor_Curve ec(TopoDS::Edge(edges[i]));
      gp_Pnt            m = ec.Value((ec.FirstParameter() + ec.LastParameter()) / 2);
      size_t            best = 0;
      double            bd = 1e300;
      for (size_t j = 0; j < s1.size(); ++j)
      {
        const gp_Pnt &p = s1[j], &q = s1[(j + 1) % s1.size()];
        gp_Vec        pq(p, q);
        double        l2 = pq.SquareMagnitude();
        double        k = l2 > 0 ? std::clamp(gp_Vec(p, m).Dot(pq) / l2, 0.0, 1.0) : 0.0;
        double        dd = m.Distance(gp_Pnt(p.XYZ() + pq.XYZ() * k));
        if (dd < bd)
        {
          bd = dd;
          best = j;
        }
      }
      if (best < owner.size() && !owner[best].IsNull())
        sources.Bind(sides[i], Source{owner[best], (uint8_t)REL_GENERATED});
    }
    return r;
  }
  BRepOffsetAPI_ThruSections ts(true, true);
  const int                  n = 8;
  for (int i = 0; i <= n; ++i)
  {
    std::vector<gp_Pnt> s = section(a + (b - a) * i / n);
    if (!ok(s))
      return TopoDS_Shape();
    BRepBuilderAPI_MakePolygon poly;
    for (const gp_Pnt& p : s)
      poly.Add(p);
    poly.Close();
    ts.AddWire(poly.Wire());
  }
  ts.Build();
  if (!ts.IsDone())
    return TopoDS_Shape();
  r = ts.Shape();
  for (TopExp_Explorer x(r, TopAbs_FACE); x.More(); x.Next())
    if (!owner.empty() && !owner[0].IsNull())
      sources.Bind(x.Current(), Source{owner[0], (uint8_t)REL_GENERATED});
  return r;
}

// The bounded convex polyhedron { p : (p - o).m <= 0 for every (o, m) }, as
// a solid (null when empty or degenerate). `size` sets the tolerances.
TopoDS_Shape convex_polyhedron(const std::vector<std::pair<gp_Pnt, gp_Vec>>& planes, double size)
{
  const double        eps = 1e-9 * std::max(1.0, size);
  const size_t        n   = planes.size();
  std::vector<gp_Vec> m;
  std::vector<double> c;
  for (const auto& [o, v] : planes)
  {
    gp_Vec u = v.Normalized();
    m.push_back(u);
    c.push_back(u.Dot(gp_Vec(o.XYZ())));
  }
  std::vector<gp_Pnt> pts;
  for (size_t i = 0; i < n; ++i)
    for (size_t j = i + 1; j < n; ++j)
      for (size_t k = j + 1; k < n; ++k)
      {
        const double det = m[i].Dot(m[j].Crossed(m[k]));
        if (std::abs(det) < 1e-9)
          continue;
        gp_Vec p = (m[j].Crossed(m[k]) * c[i] + m[k].Crossed(m[i]) * c[j] + m[i].Crossed(m[j]) * c[k]) / det;
        bool   in = true;
        for (size_t q = 0; q < n && in; ++q)
          in = m[q].Dot(p) - c[q] <= eps * 10;
        if (!in)
          continue;
        gp_Pnt pp(p.XYZ());
        bool   dup = false;
        for (const gp_Pnt& x : pts)
          dup = dup || x.Distance(pp) < eps * 100;
        if (!dup)
          pts.push_back(pp);
      }
  if (pts.size() < 4)
    return TopoDS_Shape();
  BRepBuilderAPI_Sewing sew(eps * 1000);
  int                   faces = 0;
  for (size_t q = 0; q < n; ++q)
  {
    std::vector<gp_Pnt> on;
    for (const gp_Pnt& p : pts)
      if (std::abs(m[q].Dot(gp_Vec(p.XYZ())) - c[q]) < eps * 100)
        on.push_back(p);
    if (on.size() < 3)
      continue;
    gp_XYZ ctr(0, 0, 0);
    for (const gp_Pnt& p : on)
      ctr += p.XYZ();
    ctr /= (double)on.size();
    gp_Dir x;
    bool   have_x = false;
    for (const gp_Pnt& p : on)
      if ((p.XYZ() - ctr).Modulus() > eps * 100)
      {
        x      = gp_Dir(p.XYZ() - ctr);
        have_x = true;
        break;
      }
    if (!have_x)
      continue;
    const gp_Vec y = m[q].Crossed(gp_Vec(x));
    std::sort(on.begin(), on.end(), [&](const gp_Pnt& a, const gp_Pnt& b) {
      const gp_Vec va(a.XYZ() - ctr), vb(b.XYZ() - ctr);
      return std::atan2(va.Dot(y), va.Dot(gp_Vec(x))) < std::atan2(vb.Dot(y), vb.Dot(gp_Vec(x)));
    });
    if (polygon_area(on) < eps * eps * 100)
      continue;
    TopoDS_Face f = polygon_face(on);
    if (f.IsNull())
      continue;
    sew.Add(f);
    ++faces;
  }
  if (faces < 4)
    return TopoDS_Shape();
  sew.Perform();
  TopoDS_Shape r = solid_of(sew.SewedShape());
  if (r.IsNull() || !BRepCheck_Analyzer(r).IsValid() || !(volume_of(r) > 0))
    return TopoDS_Shape();
  return r;
}

// Whether two axes lie on one line, whichever way each points (gp_Ax1::IsCoaxial wants them to point alike, which a
// mirrored part's circles and surfaces don't).
bool on_one_axis(const gp_Ax1& a, const gp_Ax1& b, double tol)
{
  return a.IsParallel(b, 1e-9) && gp_Lin(a).Distance(b.Location()) <= tol;
}

// A cone or cylinder band `f` (two arcs about its axis joined by two
// generatrix lines) with one arc on a removed face: its slab plus the filler
// up to the removed face's plane, as one revolved section clipped at the axis.
// Marks `f` and the arc in `done`. Null when `f` isn't such a band.
TopoDS_Shape revolved_band(const TopoDS_Face& f, const ShapeAncMap& ef, const ShapeIMap& rm, double d,
                           SourceMap& sources, ShapeIMap& done)
{
  if (collapsing_blend(f, d))
    return TopoDS_Shape();
  BRepAdaptor_Surface s(f);
  gp_Ax1              axis;
  if (s.GetType() == GeomAbs_Cone)
    axis = s.Cone().Axis();
  else if (s.GetType() == GeomAbs_Cylinder)
    axis = s.Cylinder().Axis();
  else
    return TopoDS_Shape();
  std::vector<TopoDS_Edge> arcs;
  int                      lines   = 0;
  bool                     against = false; // an arc about the axis the other way
  for (TopExp_Explorer x(f, TopAbs_EDGE); x.More(); x.Next())
  {
    const TopoDS_Edge& e = TopoDS::Edge(x.Current());
    if (BRep_Tool::Degenerated(e))
      return TopoDS_Shape();
    BRepAdaptor_Curve c(e);
    if (c.GetType() == GeomAbs_Circle && on_one_axis(c.Circle().Axis(), axis, 1e-9 * (1 + c.Circle().Radius())))
    {
      arcs.push_back(e);
      against = against || !c.Circle().Axis().IsCoaxial(axis, 1e-9, 1e-9 * (1 + c.Circle().Radius()));
    }
    else if (c.GetType() == GeomAbs_Line)
      ++lines;
    else
      return TopoDS_Shape();
  }
  if (arcs.size() != 2 || lines != 2)
    return TopoDS_Shape();
  // The arc on a removed face.
  int         k = -1;
  TopoDS_Face g;
  for (int i = 0; i < 2 && k < 0; ++i)
  {
    const ShapeList* fl = ef.Seek(arcs[i]);
    if (fl == nullptr)
      continue;
    for (ShapeList::Iterator it(*fl); it.More(); it.Next())
      if (!it.Value().IsSame(f) && rm.Contains(it.Value()))
      {
        k = i;
        g = TopoDS::Face(it.Value());
      }
  }
  if (k < 0)
    return TopoDS_Shape();
  const TopoDS_Edge& e = arcs[k];
  BRepAdaptor_Curve  c(e), c2(arcs[1 - k]);
  const double       a = c.FirstParameter(), b = c.LastParameter();
  gp_Pnt             E;
  gp_Vec             T;
  c.D1(a, E, T);
  T.Normalize();
  const gp_Circ ci = c.Circle(), ci2 = c2.Circle();
  const gp_Vec  radial = gp_Vec(ci.Location(), E).Normalized();
  const gp_Pnt  P0 = ci2.Location().Translated(radial * ci2.Radius());
  const gp_Vec  n0(normal_at(f, P0)), n1(normal_at(f, E)), ng(normal_at(g, E));
  const gp_Vec  u = -(n1.Crossed(T * edge_sense(e, f)));
  std::vector<gp_Pnt> poly{P0, E};
  const double        un = u.Dot(ng);
  const gp_Pnt        B = E.Translated(n1 * d);
  double              ext = 0;
  // (Past a concave edge too where the removed face runs straight in the section: a ring's bore opened at its step.)
  const BRepAdaptor_Surface gs(g, false);
  const gp_Ax1 about = ci.Axis();
  const bool straight = (gs.GetType() == GeomAbs_Plane && gs.Plane().Axis().IsParallel(about, 1e-9)) ||
                        (gs.GetType() == GeomAbs_Cone && on_one_axis(gs.Cone().Axis(), about, 1e-9 * (1 + ci.Radius())));
  // (By a hole's rounded rim the whole round slab breaks OCCT's fuse: its halves.)
  if (against && !straight)
    return TopoDS_Shape();
  if (un > 1e-9 || (un < -1e-9 && straight))
    ext = std::min(std::max(0.0, -d * n1.Dot(ng) / un), 20 * std::abs(d));
  // (Outward, back from a convex edge the removed face leans over, while some of the wall is left.)
  if (d > 0 && straight && un > 1e-9 && n1.Dot(ng) > 0 && d * n1.Dot(ng) / un < 0.9 * P0.Distance(E))
    ext = -d * n1.Dot(ng) / un;
  if (std::abs(ext) > 1e-9 * std::abs(d))
    poly.push_back(B.Translated(u * ext));
  else
    poly.push_back(B);
  poly.push_back(P0.Translated(n0 * d));
  poly = clip_at_axis(poly, ci.Location(), radial);
  if (poly.size() < 3 || polygon_area(poly) < 1e-12 * d * d)
    return TopoDS_Shape();
  TopoDS_Face sec = polygon_face(poly);
  if (sec.IsNull())
    return TopoDS_Shape();
  BRepPrimAPI_MakeRevol mk(sec, ci.Axis(), b - a);
  if (!mk.IsDone())
    return TopoDS_Shape();
  TopoDS_Shape r = mk.Shape();
  // (Inside out where the section runs the other way round.)
  if (volume_of(r) < 0)
    r.Reverse();
  if (!BRepCheck_Analyzer(r).IsValid() || !(volume_of(r) > 0))
    return TopoDS_Shape();
  for (TopExp_Explorer x(r, TopAbs_FACE); x.More(); x.Next())
    sources.Bind(x.Current(), Source{f, (uint8_t)REL_GENERATED});
  done.Add(f);
  done.Add(e);
  return r;
}

// Where two lines meet in their common plane (closest point of the first).
bool meet(const gp_Pnt& p, const gp_Vec& a, const gp_Pnt& q, const gp_Vec& b, gp_Pnt& out)
{
  const gp_Vec w(p, q);
  const double aa = a.Dot(a), ab = a.Dot(b), bb = b.Dot(b), aw = a.Dot(w), bw = b.Dot(w);
  const double den = aa * bb - ab * ab;
  if (!(std::abs(den) > 1e-12 * aa * bb))
    return false;
  out = p.Translated(a * ((aw * bb - ab * bw) / den));
  return true;
}

// The walls across a convex cylinder or torus blend whose inward offset
// collapses (|d| at least its radius; live SHELL-WALLS: R2 fillets round a
// plate's top, shelled 2.5 mm with the top removed): Parasolid's offsets
// meet as if the blend weren't there, so a kept neighbour's offset runs on
// to the removed neighbour's surface, or to the other kept neighbour's
// offset. Swept along the blend's spine (its axis, or a torus's tube
// circle), the section at a station is the polygon between the
// neighbours' tangent lines at the blend arc's ends (meeting at the sharp
// corner C) and their offsets. The common with the solid trims it.
TopoDS_Shape collapsed_blend_filler(const TopoDS_Face& f, const ShapeAncMap& ef, const ShapeIMap& rm, double d,
                                    SourceMap& sources)
{
  BRepAdaptor_Surface s(f);
  const bool          torus = s.GetType() == GeomAbs_Torus;
  if (!torus && s.GetType() != GeomAbs_Cylinder)
    return TopoDS_Shape();
  double u0, u1, v0, v1;
  BRepTools::UVBounds(f, u0, u1, v0, v1);
  const gp_Ax3 fr = torus ? s.Torus().Position() : s.Cylinder().Position();
  // The spine edge, parameterised like the surface's spine parameter (v on
  // a cylinder, u on a torus).
  TopoDS_Edge spine;
  if (torus)
  {
    const gp_Dir zd = fr.Direct() ? fr.Direction() : fr.Direction().Reversed();
    spine = BRepBuilderAPI_MakeEdge(gp_Circ(gp_Ax2(fr.Location(), zd, fr.XDirection()), s.Torus().MajorRadius()), u0, u1).Edge();
  }
  else
    spine = BRepBuilderAPI_MakeEdge(gp_Lin(fr.Location(), fr.Direction()), v0, v1).Edge();
  // The arc's ends at a spine parameter: point and direction out of the arc.
  auto ends = [&](double t, gp_Pnt pt[2], gp_Vec dir[2]) {
    gp_Vec du, dv;
    if (torus)
    {
      s.D1(t, v0, pt[0], du, dv);
      dir[0] = -dv;
      s.D1(t, v1, pt[1], du, dv);
      dir[1] = dv;
    }
    else
    {
      s.D1(u0, t, pt[0], du, dv);
      dir[0] = -du;
      s.D1(u1, t, pt[1], du, dv);
      dir[1] = du;
    }
  };
  // The neighbour across the edge through each end (at the mid station).
  const double tm = torus ? (u0 + u1) / 2 : (v0 + v1) / 2;
  gp_Pnt       pm[2];
  gp_Vec       dm[2];
  ends(tm, pm, dm);
  const double tol = 1e-6 * std::abs(d);
  TopoDS_Shape nb[2];
  for (TopExp_Explorer x(f, TopAbs_EDGE); x.More(); x.Next())
  {
    const TopoDS_Edge& e = TopoDS::Edge(x.Current());
    const ShapeList*   fl = ef.Seek(e);
    if (fl == nullptr || BRep_Tool::Degenerated(e) || BRep_Tool::IsClosed(e, f))
      continue;
    for (ShapeList::Iterator it(*fl); it.More(); it.Next())
    {
      if (it.Value().IsSame(f))
        continue;
      for (int k = 0; k < 2; ++k)
      {
        BRepExtrema_DistShapeShape dd(BRepBuilderAPI_MakeVertex(pm[k]).Vertex(), e);
        if (nb[k].IsNull() && dd.IsDone() && dd.Value() < tol)
          nb[k] = it.Value();
      }
    }
  }
  if (nb[0].IsNull() || nb[1].IsNull())
    return TopoDS_Shape();
  const bool kept[2] = {!rm.Contains(nb[0]), !rm.Contains(nb[1])};
  if (!kept[0] && !kept[1])
    return TopoDS_Shape();
  Section section = [&, kept, d](double t) -> std::vector<gp_Pnt> {
    gp_Pnt p[2];
    gp_Vec dir[2];
    ends(t, p, dir);
    gp_Vec n[2];
    for (int k = 0; k < 2; ++k)
      n[k] = gp_Vec(normal_at(f, p[k]));
    gp_Pnt c;
    if (!meet(p[0], dir[0], p[1], dir[1], c))
      return {};
    if (kept[0] && kept[1])
    {
      gp_Pnt m;
      if (!meet(p[0].Translated(n[0] * d), dir[0], p[1].Translated(n[1] * d), dir[1], m))
        return {};
      auto foot = [&](const gp_Pnt& q, const gp_Vec& v) {
        const gp_Vec u = v.Normalized();
        return q.Translated(u * gp_Vec(q, m).Dot(u));
      };
      return {c, foot(p[0], dir[0]), m, foot(p[1], dir[1])};
    }
    const int    k = kept[0] ? 0 : 1;
    const gp_Pnt b = p[k].Translated(n[k] * d);
    gp_Pnt       q;
    if (!meet(b, dir[k], p[1 - k], dir[1 - k], q))
      return {};
    return {c, p[k], b, q};
  };
  std::vector<TopoDS_Shape> owner;
  if (kept[0] && kept[1])
    owner = {nb[0], nb[0], nb[1], nb[1]};
  else
  {
    const int k = kept[0] ? 0 : 1;
    owner = {nb[k], nb[k], nb[k], nb[1 - k]};
  }
  return sweep_section(spine, section, owner, sources);
}

// The wall round a convex sphere corner (a vertex blend where three
// filleted walls meet, live SHELL-FILLETED-BOX) whose inward offset
// collapses: as at a sharp corner, the region between each wall's plane and
// its offset (a removed wall: its plane only, the region reaching past the
// sphere), the convex polyhedron of those half-spaces. The common with the
// solid trims it.
TopoDS_Shape collapsed_corner_filler(const TopoDS_Face& f, const TopoDS_Shape& solid, const ShapeIMap& rm, double d,
                                     SourceMap& sources)
{
  BRepAdaptor_Surface s(f);
  if (s.GetType() != GeomAbs_Sphere)
    return TopoDS_Shape();
  const gp_Pnt        S = s.Sphere().Location();
  const double        R = s.Sphere().Radius();
  std::vector<gp_Dir> ns;
  for (TopExp_Explorer x(f, TopAbs_VERTEX); x.More(); x.Next())
  {
    const gp_Vec v(S, BRep_Tool::Pnt(TopoDS::Vertex(x.Current())));
    if (v.Magnitude() < R * 0.5)
      continue;
    const gp_Dir n(v);
    bool         dup = false;
    for (const gp_Dir& m : ns)
      dup = dup || m.IsEqual(n, 1e-7);
    if (!dup)
      ns.push_back(n);
  }
  if (ns.size() != 3)
    return TopoDS_Shape();
  const double                           tol = 1e-6 * (R + std::abs(d));
  std::vector<std::pair<gp_Pnt, gp_Vec>> hs;
  struct Inner
  {
    gp_Pnt       o;
    gp_Dir       n;
    TopoDS_Shape wall;
  };
  std::vector<Inner> inner; // offset planes and their walls
  for (const gp_Dir& n : ns)
  {
    // The wall: a planar face of the solid in the plane through S + R n.
    const gp_Pnt o = S.Translated(gp_Vec(n) * R);
    TopoDS_Face  wall;
    for (TopExp_Explorer x(solid, TopAbs_FACE); x.More() && wall.IsNull(); x.Next())
    {
      const TopoDS_Face& g = TopoDS::Face(x.Current());
      BRepAdaptor_Surface gs(g);
      if (gs.GetType() != GeomAbs_Plane)
        continue;
      const gp_Pln pl = gs.Plane();
      gp_Dir       gn = pl.Axis().Direction();
      if (g.Orientation() == TopAbs_REVERSED)
        gn.Reverse();
      if (gn.IsEqual(n, 1e-7) && pl.Distance(o) < tol)
        wall = g;
    }
    if (wall.IsNull())
      return TopoDS_Shape();
    hs.push_back({o, gp_Vec(n)});
    if (rm.Contains(wall))
      hs.push_back({o.Translated(gp_Vec(n) * -(std::abs(d) + R)), -gp_Vec(n)});
    else
    {
      const gp_Pnt oi = o.Translated(gp_Vec(n) * d);
      hs.push_back({oi, -gp_Vec(n)});
      inner.push_back({oi, n, wall});
    }
  }
  TopoDS_Shape poly = convex_polyhedron(hs, std::abs(d) + R);
  if (poly.IsNull())
    return TopoDS_Shape();
  for (TopExp_Explorer e(poly, TopAbs_FACE); e.More(); e.Next())
  {
    GProp_GProps g;
    BRepGProp::SurfaceProperties(e.Current(), g);
    for (const Inner& in : inner)
      if (std::abs(gp_Vec(in.o, g.CentreOfMass()).Dot(gp_Vec(in.n))) < tol)
        sources.Bind(e.Current(), Source{in.wall, (uint8_t)REL_GENERATED});
  }
  return poly;
}

// Path 2. `sign` is -1 for an inward wall, +1 outward.
// ------------------------------------------------------------------ planes

// Path 2a (SHELL-SLOW, core 11-01): inward walls of solids bounded by planes only, the slabs' wall built directly.
// Every kept face moves in by t, every removed face stays; at each vertex (three faces) the three planes meet in the
// cavity's corner, each edge's offset joins two corners, parallel to the edge. The wall: the kept faces, each one's
// offset (its wires' edges replaced by their offsets) and, on each removed face, the rim between its wires and their
// offsets: one solid with shared edges, no Boolean. Only where that is the slabs' wall too: no offset edge vanishes
// or turns round, and no new face crosses or touches another one away from the edges they share (thin walls,
// pockets narrower than 2t: the slabs then). Not: curved faces, vertices of more than three faces, two removed faces
// meeting.
namespace planes {
// A planar polygon of the wall (loops of points, each point a vertex id), for the crossing test.
struct Poly
{
  gp_XYZ                        n;      // unit normal
  double                        c = 0;  // n.x = c
  std::vector<std::vector<int>> loops;  // vertex ids
  bool                          fresh;  // an offset or rim face (old faces are tested against these only)
  Bnd_Box                       box;
};

// The intervals of line {o + s d} (in poly's plane) inside poly: crossings of its loops, even-odd.
std::vector<std::pair<double, double>> chords(const Poly& p, const std::vector<gp_XYZ>& pts, const gp_XYZ& o, const gp_XYZ& d)
{
  const gp_XYZ        m = p.n.Crossed(d); // in the plane, across the line
  std::vector<double> s;
  for (const auto& lp : p.loops)
    for (size_t i = 0; i < lp.size(); ++i)
    {
      const gp_XYZ& a  = pts[(size_t)lp[i]];
      const gp_XYZ& b  = pts[(size_t)lp[(i + 1) % lp.size()]];
      const double  sa = (a - o).Dot(m), sb = (b - o).Dot(m);
      if ((sa > 0) == (sb > 0))
        continue;
      const gp_XYZ x = a + (b - a) * (sa / (sa - sb));
      s.push_back((x - o).Dot(d));
    }
  std::sort(s.begin(), s.end());
  std::vector<std::pair<double, double>> out;
  for (size_t i = 0; i + 1 < s.size(); i += 2)
    out.push_back({s[i], s[i + 1]});
  return out;
}

// Whether polys a and b meet anywhere but along the edges they share (`shared`: their common edges as vertex-id
// pairs); touching within `tol` counts.
bool cross(const Poly& a, const Poly& b, const std::vector<gp_XYZ>& pts, const std::vector<std::pair<int, int>>& shared, double tol)
{
  gp_XYZ d = a.n.Crossed(b.n);
  const double sn = d.Modulus();
  if (sn < 1e-9)
    return std::abs(a.c - b.c * (a.n.Dot(b.n) > 0 ? 1.0 : -1.0)) <= tol; // parallel: coplanar ones are taken to meet
  d /= sn;
  // A point on both planes: o = alpha a.n + beta b.n.
  const double k = a.n.Dot(b.n), det = 1 - k * k;
  const gp_XYZ o = a.n * ((a.c - k * b.c) / det) + b.n * ((b.c - k * a.c) / det);
  const auto   ia = chords(a, pts, o, d), ib = chords(b, pts, o, d);
  // The shared edges' spans along the line, not counted.
  std::vector<std::pair<double, double>> skip;
  for (const auto& [u, v] : shared)
  {
    double s0 = (pts[(size_t)u] - o).Dot(d), s1 = (pts[(size_t)v] - o).Dot(d);
    if (s0 > s1)
      std::swap(s0, s1);
    skip.push_back({s0 - tol, s1 + tol});
  }
  for (const auto& [a0, a1] : ia)
    for (const auto& [b0, b1] : ib)
    {
      const double lo = std::max(a0, b0), hi = std::min(a1, b1);
      if (hi - lo < -tol)
        continue;
      // [lo, hi] less the shared spans: anything left meets.
      std::vector<std::pair<double, double>> left{{lo - tol, hi + tol}};
      for (const auto& [s0, s1] : skip)
      {
        std::vector<std::pair<double, double>> next;
        for (const auto& [x0, x1] : left)
        {
          if (s1 <= x0 || s0 >= x1)
          {
            next.push_back({x0, x1});
            continue;
          }
          if (s0 > x0)
            next.push_back({x0, s0});
          if (s1 < x1)
            next.push_back({s1, x1});
        }
        left.swap(next);
      }
      for (const auto& [x0, x1] : left)
        if (x1 - x0 > 2 * tol)
          return true;
    }
  return false;
}
} // namespace planes

namespace planes {
// Whether two segments of a loop cross (in the plane, dropping n's largest axis), adjacent ones aside.
bool self_crossing(const Poly& p, const std::vector<gp_XYZ>& pts, double tol)
{
  int drop = 0;
  for (int k = 1; k < 3; ++k)
    if (std::abs(p.n.Coord(k + 1)) > std::abs(p.n.Coord(drop + 1)))
      drop = k;
  auto xy = [&](int id) {
    const gp_XYZ& q = pts[(size_t)id];
    return drop == 0 ? gp_XY(q.Y(), q.Z()) : drop == 1 ? gp_XY(q.X(), q.Z()) : gp_XY(q.X(), q.Y());
  };
  std::vector<std::pair<int, int>> segs;
  for (const auto& lp : p.loops)
    for (size_t i = 0; i < lp.size(); ++i)
      segs.push_back({lp[i], lp[(i + 1) % lp.size()]});
  auto orient = [](const gp_XY& a, const gp_XY& b, const gp_XY& c) { return (b - a).Crossed(c - a); };
  for (size_t i = 0; i < segs.size(); ++i)
    for (size_t j = i + 1; j < segs.size(); ++j)
    {
      const auto [a, b] = segs[i];
      const auto [c, d] = segs[j];
      if (a == c || a == d || b == c || b == d)
        continue;
      const gp_XY A = xy(a), B = xy(b), C = xy(c), D = xy(d);
      const double ab = (B - A).Modulus(), cd = (D - C).Modulus();
      const double o1 = orient(A, B, C) / ab, o2 = orient(A, B, D) / ab, o3 = orient(C, D, A) / cd, o4 = orient(C, D, B) / cd;
      // Crossing or touching within tol.
      if (std::min(o1, o2) <= tol && std::max(o1, o2) >= -tol && std::min(o3, o4) <= tol && std::max(o3, o4) >= -tol)
      {
        // (Collinear and apart along the line: no.)
        const gp_XY u = (B - A) / ab;
        const double s0 = (C - A).Dot(u), s1 = (D - A).Dot(u);
        if (std::abs(o1) <= tol && std::abs(o2) <= tol && (std::max(s0, s1) < -tol || std::min(s0, s1) > ab + tol))
          continue;
        return true;
      }
    }
  return false;
}
} // namespace planes

bool by_planes_build(const TopoDS_Shape& so, const ShapeIMap& faces, const ShapeIMap& edges, const ShapeIMap& verts,
                     const std::vector<std::array<int, 2>>& efi, const std::vector<char>& kept, const std::vector<gp_XYZ>& fn,
                     const std::vector<double>& fc, const std::vector<gp_XYZ>& pts, int nv, double t, double tol,
                     const std::vector<TopoDS_Shape>& removed, const TopoDS_Shape& solid, Built& out, bool dbg)
{
  auto no = [&](const char* why) {
    if (dbg)
      std::fprintf(stderr, "planes: %s\n", why);
    return false;
  };
  const int nf = faces.Extent(), ne = edges.Extent();
  // The wall's polygons: kept faces (old), their offsets and the rims (fresh).
  std::vector<planes::Poly> polys;
  auto loops_of = [&](const TopoDS_Face& f, int shift) {
    std::vector<std::vector<int>> out_loops;
    const TopoDS_Face             ff = TopoDS::Face(f.Oriented(TopAbs_FORWARD));
    for (TopExp_Explorer w(ff, TopAbs_WIRE); w.More(); w.Next())
    {
      std::vector<int> lp;
      for (BRepTools_WireExplorer x(TopoDS::Wire(w.Current()), ff); x.More(); x.Next())
        lp.push_back(shift + verts.FindIndex(x.CurrentVertex()));
      out_loops.push_back(lp);
    }
    return out_loops;
  };
  auto add_poly = [&](const gp_XYZ& n, double c, std::vector<std::vector<int>> lps, bool fresh) {
    planes::Poly p;
    p.n     = n;
    p.c     = c;
    p.loops = std::move(lps);
    p.fresh = fresh;
    for (const auto& lp : p.loops)
      for (int id : lp)
        p.box.Add(gp_Pnt(pts[(size_t)id]));
    p.box.Enlarge(10 * tol);
    polys.push_back(std::move(p));
  };
  for (int i = 1; i <= nf; ++i)
  {
    const TopoDS_Face& f = TopoDS::Face(faces(i));
    const auto         lps = loops_of(f, 0);
    if (kept[(size_t)i])
    {
      add_poly(fn[(size_t)i], fc[(size_t)i], lps, false);
      add_poly(fn[(size_t)i], fc[(size_t)i] - t, loops_of(f, nv), true);
    }
    else
      for (const auto& lp : lps)
      {
        std::vector<int> off;
        for (int id : lp)
          off.push_back(id + nv);
        add_poly(fn[(size_t)i], fc[(size_t)i], {lp, off}, true);
      }
  }
  for (const planes::Poly& p : polys)
    if (p.fresh && planes::self_crossing(p, pts, tol))
      return no("an offset face crosses itself");
  auto edge_keys = [](const planes::Poly& p) {
    std::set<std::pair<int, int>> s;
    for (const auto& lp : p.loops)
      for (size_t i = 0; i < lp.size(); ++i)
        s.insert(std::minmax(lp[i], lp[(i + 1) % lp.size()]));
    return s;
  };
  std::vector<std::set<std::pair<int, int>>> keys;
  for (const planes::Poly& p : polys)
    keys.push_back(edge_keys(p));
  for (size_t i = 0; i < polys.size(); ++i)
    for (size_t j = i + 1; j < polys.size(); ++j)
    {
      if ((!polys[i].fresh && !polys[j].fresh) || polys[i].box.IsOut(polys[j].box))
        continue;
      std::vector<std::pair<int, int>> shared;
      for (const auto& k : keys[i])
        if (keys[j].count(k) != 0)
          shared.push_back(k);
      if (planes::cross(polys[i], polys[j], pts, shared, 10 * tol))
        return no("an offset face meets another face");
    }
  // The wall: the solid's shell with each removed face replaced by its rims and each kept face's offset added.
  BRep_Builder               bld;
  std::vector<TopoDS_Vertex> vx(nv + 1);
  for (int i = 1; i <= nv; ++i)
    bld.MakeVertex(vx[(size_t)i], gp_Pnt(pts[(size_t)(nv + i)]), Precision::Confusion());
  std::vector<TopoDS_Edge> ex(ne + 1);
  for (int i = 1; i <= ne; ++i)
  {
    TopoDS_Vertex a, b;
    TopExp::Vertices(TopoDS::Edge(edges(i)), a, b);
    const TopoDS_Vertex& va = vx[(size_t)verts.FindIndex(a)];
    const TopoDS_Vertex& vb = vx[(size_t)verts.FindIndex(b)];
    BRepBuilderAPI_MakeEdge mk(va, vb);
    if (!mk.IsDone())
      return no("an offset edge failed");
    ex[(size_t)i] = mk.Edge();
  }
  // A wire's offset: its edges' offsets, each the same way round in it.
  auto offset_wire = [&](const TopoDS_Shape& w) {
    TopoDS_Wire ow;
    bld.MakeWire(ow);
    for (TopoDS_Iterator it(w, false); it.More(); it.Next())
      bld.Add(ow, ex[(size_t)edges.FindIndex(it.Value())].Oriented(it.Value().Orientation()));
    ow.Closed(true);
    return ow;
  };
  SourceMap   sources;
  HHist       h = new BRepTools_History();
  TopoDS_Shell shell;
  bld.MakeShell(shell);
  TopoDS_Shape old_shell;
  for (TopExp_Explorer x(so, TopAbs_SHELL); x.More(); x.Next())
    old_shell = x.Current();
  for (TopoDS_Iterator it(old_shell, false); it.More(); it.Next())
  {
    const TopoDS_Face& f   = TopoDS::Face(it.Value());
    const int          i   = faces.FindIndex(f);
    const TopoDS_Face  ff  = TopoDS::Face(f.Oriented(TopAbs_FORWARD));
    TopLoc_Location    loc;
    const occ::handle<Geom_Surface> surf = BRep_Tool::Surface(ff, loc);
    if (kept[(size_t)i])
    {
      bld.Add(shell, f);
      // The offset: the face's twin moved in by t, facing the other way in the wall.
      const gp_XYZ                    mv = fn[(size_t)i] * -t;
      occ::handle<Geom_Surface>       moved = occ::down_cast<Geom_Surface>(surf->Translated(gp_Vec(mv).Transformed(loc.Transformation().Inverted())));
      TopoDS_Face                     of;
      bld.MakeFace(of, moved, loc, BRep_Tool::Tolerance(ff));
      for (TopoDS_Iterator w(ff, false); w.More(); w.Next())
        bld.Add(of, offset_wire(w.Value()).Oriented(w.Value().Orientation()));
      const TopoDS_Face inner = TopoDS::Face(of.Oriented(TopAbs::Reverse(f.Orientation())));
      bld.Add(shell, inner);
      sources.Bind(inner, Source{f, (uint8_t)REL_GENERATED});
    }
    else
      // Each wire's rim: the wire and its offset (the other way round), on the removed face's surface.
      for (TopoDS_Iterator w(ff, false); w.More(); w.Next())
      {
        TopoDS_Face rim;
        bld.MakeFace(rim, surf, loc, BRep_Tool::Tolerance(ff));
        bld.Add(rim, w.Value());
        bld.Add(rim, offset_wire(w.Value()).Oriented(TopAbs::Reverse(w.Value().Orientation())));
        const TopoDS_Face r = TopoDS::Face(rim.Oriented(f.Orientation()));
        bld.Add(shell, r);
        h->AddModified(f, r);
      }
  }
  shell.Closed(true);
  TopoDS_Solid wall;
  bld.MakeSolid(wall);
  bld.Add(wall, shell.Oriented(old_shell.Orientation()));
  if (!BRepCheck_Analyzer(wall).IsValid())
    return no("the wall is invalid");
  const double vw = volume_of(wall), vs = volume_of(so);
  if (dbg)
    std::fprintf(stderr, "planes: wall volume %.17g solid %.17g\n", vw, vs);
  if (!(vw > 0) || !(vw <= vs * (1 + 1e-9)))
    return no("the wall's volume is off");
  out.result  = wall;
  out.history = shell_history(solid, wall, {h}, {}, sources, removed);
  return true;
}

// NOSHAPE_SHELL_COMPARE: a wall by planes against the slabs' (volume, counts, each input face's images by kind,
// area and centre), printed.
void compare_with_slabs(const TopoDS_Shape& solid, const std::vector<TopoDS_Shape>& removed, double t, double sign, const Built& mine);

bool by_planes(const TopoDS_Shape& solid, const std::vector<TopoDS_Shape>& removed, double t, double sign, Built& out)
{
  const bool dbg = std::getenv("NOSHAPE_SHELL_DEBUG") != nullptr;
  auto       no  = [&](const char* why) {
    if (dbg)
      std::fprintf(stderr, "planes: %s\n", why);
    return false;
  };
  if (sign > 0)
    return no("outward");
  TopoDS_Shape so;
  int          nso = 0, nsh = 0;
  for (TopExp_Explorer x(solid, TopAbs_SOLID); x.More(); x.Next(), ++nso)
    so = x.Current();
  if (nso != 1)
    return no("not one solid");
  for (TopExp_Explorer x(so, TopAbs_SHELL); x.More(); x.Next())
    ++nsh;
  if (nsh != 1)
    return no("not one shell");
  ShapeIMap faces, edges, verts, rm;
  TopExp::MapShapes(so, TopAbs_FACE, faces);
  TopExp::MapShapes(so, TopAbs_EDGE, edges);
  TopExp::MapShapes(so, TopAbs_VERTEX, verts);
  for (const TopoDS_Shape& f : removed)
    rm.Add(f);
  Bnd_Box bb;
  BRepBndLib::Add(so, bb, false);
  const double size = std::sqrt(bb.SquareExtent());
  const double tol  = 1e-9 * size + 1e-12;
  // Each face's plane n.x = c (n outward), and the offset one n.x = c - t for a kept face.
  const int           nf = faces.Extent();
  std::vector<gp_XYZ> fn(nf + 1);
  std::vector<double> fc(nf + 1), oc(nf + 1);
  std::vector<char>   kept(nf + 1);
  for (int i = 1; i <= nf; ++i)
  {
    const TopoDS_Face&  f = TopoDS::Face(faces(i));
    BRepAdaptor_Surface s(f);
    if (s.GetType() != GeomAbs_Plane)
      return no("a face isn't planar");
    const gp_Ax3 ax = s.Plane().Position();
    gp_XYZ       n  = ax.XDirection().XYZ().Crossed(ax.YDirection().XYZ());
    if (f.Orientation() == TopAbs_REVERSED)
      n.Reverse();
    fn[i]   = n;
    fc[i]   = n.Dot(ax.Location().XYZ());
    kept[i] = !rm.Contains(f);
    oc[i]   = kept[i] ? fc[i] - t : fc[i];
  }
  ShapeAncMap ef, vf;
  TopExp::MapShapesAndUniqueAncestors(so, TopAbs_EDGE, TopAbs_FACE, ef);
  TopExp::MapShapesAndUniqueAncestors(so, TopAbs_VERTEX, TopAbs_FACE, vf);
  ShapeAncMap ve;
  TopExp::MapShapesAndUniqueAncestors(so, TopAbs_VERTEX, TopAbs_EDGE, ve);
  // Each edge's two faces.
  const int                        ne = edges.Extent();
  std::vector<std::array<int, 2>>  efi(ne + 1);
  for (int i = 1; i <= ne; ++i)
  {
    const TopoDS_Edge& e = TopoDS::Edge(edges(i));
    if (BRep_Tool::Degenerated(e))
      return no("a degenerate edge");
    const ShapeList& fl = ef.FindFromKey(e);
    if (fl.Extent() != 2)
      return no("an edge not between two faces");
    const int a = faces.FindIndex(fl.First()), b = faces.FindIndex(fl.Last());
    if (a == b || BRep_Tool::IsClosed(e, TopoDS::Face(fl.First())))
      return no("a seam");
    if (!kept[a] && !kept[b])
      return no("two removed faces meet");
    if (std::abs(fn[a].Dot(fn[b])) > 1 - 1e-9)
      return no("two faces of one plane meet");
    if (BRepAdaptor_Curve(e).GetType() != GeomAbs_Line)
      return no("an edge not straight");
    efi[i] = {a, b};
  }
  // Each vertex: three faces, three edges; the cavity's corner where their planes meet.
  const int           nv = verts.Extent();
  std::vector<gp_XYZ> pts(2 * nv + 1); // 1..nv: the solid's vertices, nv + 1..2 nv: their offsets
  for (int i = 1; i <= nv; ++i)
  {
    const TopoDS_Vertex& v  = TopoDS::Vertex(verts(i));
    const ShapeList&     fl = vf.FindFromKey(v);
    if (fl.Extent() != 3 || ve.FindFromKey(v).Extent() != 3)
      return no("a vertex not of three faces");
    int k[3], j = 0;
    for (ShapeList::Iterator it(fl); it.More(); it.Next())
      k[j++] = faces.FindIndex(it.Value());
    gp_Mat m(fn[k[0]], fn[k[1]], fn[k[2]]); // columns; rows wanted
    m.Transpose();
    const double det = m.Determinant();
    if (std::abs(det) < 1e-9)
      return no("a corner's planes nearly meet in a line");
    pts[(size_t)i]      = BRep_Tool::Pnt(v).XYZ();
    pts[(size_t)(nv + i)] = m.Inverted() * gp_XYZ(oc[k[0]], oc[k[1]], oc[k[2]]);
  }
  // Every edge's offset as long as it is and the same way round (within the part's size).
  for (int i = 1; i <= ne; ++i)
  {
    TopoDS_Vertex a, b;
    TopExp::Vertices(TopoDS::Edge(edges(i)), a, b);
    const int    ia = verts.FindIndex(a), ib = verts.FindIndex(b);
    const gp_XYZ D  = pts[(size_t)ib] - pts[(size_t)ia], d = pts[(size_t)(nv + ib)] - pts[(size_t)(nv + ia)];
    const double L2 = D.SquareModulus();
    if (L2 <= tol * tol || d.Dot(D) / L2 < 1e-6)
      return no("an offset edge vanishes or turns round");
  }
  return by_planes_build(so, faces, edges, verts, efi, kept, fn, fc, pts, nv, t, tol, removed, solid, out, dbg);
}

// ------------------------------------------------------------------ quadrics

bool on_plane(const TopoDS_Edge& e, const gp_Pln& plane, double size)
{
  const BRepAdaptor_Curve c(e);
  for (int k = 0; k <= 4; ++k)
    if (plane.Distance(c.Value(c.FirstParameter() + (c.LastParameter() - c.FirstParameter()) * k / 4)) > 1e-9 * size + BRep_Tool::Tolerance(e))
      return false;
  return true;
}

// by_smooth where the offset has to go on past an opening to be cut by it: a sculpted, filleted part.
bool by_smooth_past_openings(const TopoDS_Shape& solid, const TopoDS_Shape& shell, const TopoDS_Shell& open, const ShapeIMap& rm,
                             const std::vector<TopoDS_Shape>& removed, std::vector<SmoothGroup>& groups, double t, bool outward, Built& out)
{
  SmoothWall  made;
  std::string why;
  if (!smooth_wall(shell, open, rm, groups, t, outward, made, why))
  {
    if (std::getenv("NOSHAPE_SHELL_DEBUG") != nullptr)
      std::fprintf(stderr, "smooth: past the openings: %s\n", why.c_str());
    return false;
  }
  SourceMap sources;
  HHist     h = new BRepTools_History();
  for (const auto& [face, kept] : made.inner)
    sources.Bind(face, Source{kept, (uint8_t)REL_GENERATED});
  for (const auto& [face, rim] : made.rims)
    h->AddModified(face, rim);
  out.result  = made.wall;
  out.history = shell_history(solid, made.wall, {h}, {}, sources, removed);
  return true;
}

// Path 3 (PARITY-SPEED, cf-hose-routing): inward walls of solids whose kept faces all meet tangentially, at least one
// of them free-form, the removed faces planar (a swept hose, its end caps removed: OCCT's offset spent its 30 s
// budget intersecting the pipes' offsets; live 0.1 s). OCCT's simple offset of the kept faces (each face's offset
// surface, no intersections), closed by a rim on each removed face's plane. Where the sheet doesn't end at its openings,
// where smooth groups meet at sharp convex edges, and outwards: smooth_wall.
bool by_smooth(const TopoDS_Shape& solid, const std::vector<TopoDS_Shape>& removed, double t, double sign, Built& out)
{
  const bool dbg = std::getenv("NOSHAPE_SHELL_DEBUG") != nullptr;
  auto       no  = [&](const char* why) {
    if (dbg)
      std::fprintf(stderr, "smooth: %s\n", why);
    return false;
  };
  if (removed.empty())
    return no("nothing removed");
  TopoDS_Shape so, old_shell;
  int          nso = 0, nsh = 0;
  for (TopExp_Explorer x(solid, TopAbs_SOLID); x.More(); x.Next(), ++nso)
    so = x.Current();
  if (nso != 1)
    return no("not one solid");
  for (TopExp_Explorer x(so, TopAbs_SHELL); x.More(); x.Next(), ++nsh)
    old_shell = x.Current();
  if (nsh != 1)
    return no("not one shell");
  ShapeIMap rm;
  bool past_openings = false; // (an opening curved, beside another or leaned out of by an offset edge: smooth_wall)
  for (const TopoDS_Shape& f : removed)
  {
    past_openings |= BRepAdaptor_Surface(TopoDS::Face(f)).GetType() != GeomAbs_Plane;
    rm.Add(f);
  }
  bool freeform = false;
  for (TopExp_Explorer x(so, TopAbs_FACE); x.More(); x.Next())
  {
    if (rm.Contains(x.Current()))
      continue;
    const TopoDS_Face&  f = TopoDS::Face(x.Current());
    BRepAdaptor_Surface s(f);
    const GeomAbs_SurfaceType k = s.GetType();
    freeform |= k == GeomAbs_BSplineSurface || k == GeomAbs_BezierSurface || k == GeomAbs_OffsetSurface || k == GeomAbs_OtherSurface;
    // The offset stays clear of the face's centres of curvature.
    for (int i = 1; i < 8; ++i)
      for (int j = 1; j < 8; ++j)
      {
        const double u = s.FirstUParameter() + (s.LastUParameter() - s.FirstUParameter()) * i / 8;
        const double v = s.FirstVParameter() + (s.LastVParameter() - s.FirstVParameter()) * j / 8;
        BRepLProp_SLProps pr(s, u, v, 2, 1e-9);
        if (pr.IsCurvatureDefined() && std::max(std::abs(pr.MinCurvature()), std::abs(pr.MaxCurvature())) * t > 0.9)
          return no("a face curves tighter than the wall");
      }
  }
  if (!freeform)
    return no("no free-form face");
  // The outward normal of f at the edge e's parameter w (its curve on f: the surface may run on past the face and
  // fold back), stepped into the face where it is undefined (a sweep's end, its v derivative nought there).
  auto normal = [](const TopoDS_Edge& e, const TopoDS_Face& f, double w, gp_Dir& n) {
    const gp_Pnt2d      uv = BRepAdaptor_Curve2d(e, f).Value(w);
    BRepAdaptor_Surface s(f);
    const double        uc = 0.5 * (s.FirstUParameter() + s.LastUParameter()), vc = 0.5 * (s.FirstVParameter() + s.LastVParameter());
    for (double step : {0.0, 1e-6, 1e-4})
    {
      BRepLProp_SLProps lp(s, uv.X() + (uc - uv.X()) * step, uv.Y() + (vc - uv.Y()) * step, 1, 1e-9);
      if (lp.IsNormalDefined())
      {
        n = f.Orientation() == TopAbs_REVERSED ? lp.Normal().Reversed() : lp.Normal();
        return true;
      }
    }
    return false;
  };
  // How the second face at an edge of the first turns away from it at parameter w: under 0 where the edge is convex.
  const double shell_way = old_shell.Orientation() == TopAbs_REVERSED ? -1 : 1;
  auto         turn      = [&](const TopoDS_Edge& e, const TopoDS_Face& f, double w, const gp_Dir& n1, const gp_Dir& n2) {
    gp_Pnt p;
    gp_Vec on;
    BRepAdaptor_Curve(TopoDS::Edge(e.Oriented(TopAbs_FORWARD))).D1(w, p, on);
    double way = shell_way;
    for (TopExp_Explorer x(f, TopAbs_EDGE); x.More(); x.Next())
      if (x.Current().IsSame(e))
        way *= x.Current().Orientation() == TopAbs_REVERSED ? -1 : 1;
    return gp_Vec(n1).Crossed(on).Dot(gp_Vec(n2)) * way / std::max(on.Magnitude(), 1e-12);
  };
  ShapeAncMap ef;
  ShapeIMap   sharp; // (the kept faces' convex edges)
  bool        round = false; // (a free-form face runs smoothly into another)
  TopExp::MapShapesAndUniqueAncestors(so, TopAbs_EDGE, TopAbs_FACE, ef);
  for (int i = 1; i <= ef.Extent(); ++i)
  {
    const ShapeList& fl = ef(i);
    if (fl.Extent() != 2)
      continue;
    const bool r1 = rm.Contains(fl.First()), r2 = rm.Contains(fl.Last());
    past_openings |= r1 && r2;
    if (r1 || r2)
      continue;
    const TopoDS_Edge& e      = TopoDS::Edge(ef.FindKey(i));
    int                convex = 0;
    double             w0, w1;
    BRep_Tool::Range(e, w0, w1);
    for (int k = 0; k <= 4; ++k)
    {
      gp_Dir n1, n2;
      if (!normal(e, TopoDS::Face(fl.First()), w0 + (w1 - w0) * k / 4, n1) || !normal(e, TopoDS::Face(fl.Last()), w0 + (w1 - w0) * k / 4, n2))
        return no("no normal at a kept edge");
      // (Tangent to within what opens a gap under OCCT's confusion across the wall: a sweep's joints, 4e-5 rad.)
      if (n1.Angle(n2) * t <= Precision::Confusion() && n1.Angle(n2) <= 1e-3)
        continue;
      if (turn(e, TopoDS::Face(fl.First()), w0 + (w1 - w0) * k / 4, n1, n2) > -0.1)
        return no("kept faces meet at an angle that isn't convex");
      ++convex;
    }
    if (convex == 5)
      sharp.Add(e);
    else if (convex > 0)
      return no("a kept edge is smooth in places");
    else
      for (const TopoDS_Shape& f : fl)
      {
        const GeomAbs_SurfaceType k = BRepAdaptor_Surface(TopoDS::Face(f), false).GetType();
        round |= k == GeomAbs_BSplineSurface || k == GeomAbs_BezierSurface || k == GeomAbs_OffsetSurface || k == GeomAbs_OtherSurface;
      }
  }
  if (!sharp.IsEmpty() && !round)
    return no("kept faces meet at an angle");
  BRep_Builder bld;
  TopoDS_Shell open;
  bld.MakeShell(open);
  for (TopoDS_Iterator it(old_shell, false); it.More(); it.Next())
    if (!rm.Contains(it.Value()))
      bld.Add(open, it.Value());
  // How many kept faces the offset moved in (against their outward normal) and out.
  auto inward = [&](SmoothGroup& g, int& in, int& out_) {
    in = out_ = 0;
    for (TopoDS_Iterator it(g.open, false); it.More(); it.Next())
    {
      const TopoDS_Face& f   = TopoDS::Face(it.Value());
      const TopoDS_Shape img = g.offset.Generated(f.Oriented(TopAbs_FORWARD));
      if (img.IsNull() || img.ShapeType() != TopAbs_FACE)
        continue;
      BRepAdaptor_Surface s(f), o(TopoDS::Face(img));
      const double u = 0.5 * (s.FirstUParameter() + s.LastUParameter()), v = 0.5 * (s.FirstVParameter() + s.LastVParameter());
      BRepLProp_SLProps lp(s, u, v, 1, 1e-9);
      if (!lp.IsNormalDefined())
        continue;
      // (Outward in the solid: the face's orientation in its shell, then the shell's in the solid.)
      const bool   flip = (f.Orientation() == TopAbs_REVERSED) != (old_shell.Orientation() == TopAbs_REVERSED);
      const gp_Dir n    = flip ? lp.Normal().Reversed() : lp.Normal();
      (gp_Vec(s.Value(u, v), o.Value(u, v)).Dot(gp_Vec(n)) < 0 ? in : out_) += 1;
    }
  };
  // (The simple offset follows the faces' orientations in the open shell, not the shell's in the solid.)
  std::vector<SmoothGroup> groups = smooth_groups(open, sharp, (old_shell.Orientation() == TopAbs_REVERSED ? -sign : sign) * t);
  for (SmoothGroup& g : groups)
  {
    if (g.offset.GetError() != BRepOffsetSimple_OK)
      return no("the simple offset failed");
    int n_in = 0, n_out = 0;
    inward(g, n_in, n_out);
    if (sign > 0 ? n_out == 0 || n_in > 0 : n_in == 0 || n_out > 0)
      return no("the offset goes the wrong way");
  }
  // (Kept faces that touch nowhere, a pipe's outside and its bore, move together: each cap's rims lie on both.)
  std::vector<SmoothGroup> whole;
  if (groups.size() > 1 && sharp.IsEmpty())
  {
    whole.emplace_back();
    whole.back().open = open;
    whole.back().offset.Initialize(open, (old_shell.Orientation() == TopAbs_REVERSED ? -sign : sign) * t);
    whole.back().offset.Perform();
    if (whole.back().offset.GetError() != BRepOffsetSimple_OK)
      return no("the simple offset failed");
  }
  BRepOffset_MakeSimpleOffset& mk = (whole.empty() ? groups : whole).front().offset;
  Bnd_Box bb;
  BRepBndLib::Add(so, bb, false);
  const double size = std::sqrt(bb.SquareExtent());
  // (An opening's edge moved off its plane: the kept face beside it doesn't stand upright on it.)
  for (const TopoDS_Shape& f : removed)
    for (TopExp_Explorer e(f, TopAbs_EDGE); e.More() && !past_openings && sharp.IsEmpty(); e.Next())
      if (const TopoDS_Shape img = mk.Generated(e.Current().Oriented(TopAbs_FORWARD)); !img.IsNull() && img.ShapeType() == TopAbs_EDGE)
        past_openings = !on_plane(TopoDS::Edge(img), BRepAdaptor_Surface(TopoDS::Face(f)).Plane(), size);
  if (past_openings || !sharp.IsEmpty() || sign > 0)
    return by_smooth_past_openings(solid, old_shell, open, rm, removed, groups, t, sign > 0, out) || no("no wall past its openings");
  // The offsets as B-splines (an offset surface took BRepMesh 20-30 s a hose, and its boxes seconds).
  occ::handle<ShapeCustom_ConvertToBSpline> conv = new ShapeCustom_ConvertToBSpline();
  conv->SetExtrusionMode(false);
  conv->SetRevolutionMode(false);
  conv->SetOffsetMode(true);
  conv->SetPlaneMode(false);
  BRepTools_Modifier md(mk.GetResultShape(), conv);
  if (!md.IsDone())
    return no("the offsets' conversion failed");
  // x's image as x.Oriented(o) would be (a converted face whose surface runs the other way comes back reversed).
  auto image = [&](const TopoDS_Shape& x, TopAbs_Orientation o) {
    const TopoDS_Shape g = mk.Generated(x.Oriented(TopAbs_FORWARD));
    if (g.IsNull())
      return g;
    const TopoDS_Shape m = md.ModifiedShape(g);
    return m.IsNull() ? m : m.Oriented(m.Orientation() == g.Orientation() ? o : TopAbs::Reverse(o));
  };
  SourceMap    sources;
  HHist        h = new BRepTools_History();
  TopoDS_Shell shell;
  bld.MakeShell(shell);
  for (TopoDS_Iterator it(old_shell, false); it.More(); it.Next())
  {
    const TopoDS_Face& f  = TopoDS::Face(it.Value());
    const TopoDS_Face  ff = TopoDS::Face(f.Oriented(TopAbs_FORWARD));
    if (!rm.Contains(f))
    {
      const TopoDS_Shape img = image(ff, TopAbs::Reverse(f.Orientation()));
      if (img.IsNull() || img.ShapeType() != TopAbs_FACE)
        return no("a face has no offset");
      bld.Add(shell, f);
      const TopoDS_Face inner = TopoDS::Face(img);
      bld.Add(shell, inner);
      sources.Bind(inner, Source{f, (uint8_t)REL_GENERATED});
      continue;
    }
    // Each wire's rim: the wire and its offset (the other way round), on the removed face's plane.
    const gp_Pln    pl = BRepAdaptor_Surface(ff).Plane();
    TopLoc_Location loc;
    const occ::handle<Geom_Surface> surf = BRep_Tool::Surface(ff, loc);
    for (TopoDS_Iterator w(ff, false); w.More(); w.Next())
    {
      TopoDS_Wire ow;
      bld.MakeWire(ow);
      for (TopoDS_Iterator e(w.Value(), false); e.More(); e.Next())
      {
        const TopoDS_Shape img = image(e.Value(), e.Value().Orientation());
        if (img.IsNull() || img.ShapeType() != TopAbs_EDGE)
          return no("a removed face's edge has no offset");
        if (!on_plane(TopoDS::Edge(img), pl, size))
          return no("an offset edge leaves the removed face's plane");
        bld.Add(ow, img);
      }
      ow.Closed(true);
      TopoDS_Face rim;
      bld.MakeFace(rim, surf, loc, BRep_Tool::Tolerance(ff));
      bld.Add(rim, w.Value());
      bld.Add(rim, ow.Oriented(TopAbs::Reverse(w.Value().Orientation())));
      const TopoDS_Face r = TopoDS::Face(rim.Oriented(f.Orientation()));
      bld.Add(shell, r);
      h->AddModified(f, r);
    }
  }
  // (Faces that touch nowhere leave a wall each: a pipe's outside one, its bore another.)
  std::vector<TopoDS_Shape> left, walls, inner;
  for (TopoDS_Iterator it(shell, false); it.More(); it.Next())
    left.push_back(it.Value());
  double vw = 0;
  while (!left.empty())
  {
    TopoDS_Shell    piece;
    TopoDS_Compound offsets;
    ShapeIMap       edges;
    bld.MakeShell(piece);
    bld.MakeCompound(offsets);
    TopExp::MapShapes(left.front(), TopAbs_EDGE, edges);
    for (bool more = true; more;)
    {
      more = false;
      for (size_t k = 0; k < left.size();)
      {
        TopExp_Explorer e(left[k], TopAbs_EDGE);
        while (e.More() && !edges.Contains(e.Current()))
          e.Next();
        if (!e.More())
        {
          ++k;
          continue;
        }
        TopExp::MapShapes(left[k], TopAbs_EDGE, edges);
        bld.Add(piece, left[k]);
        if (sources.IsBound(left[k]))
          bld.Add(offsets, left[k]);
        left.erase(left.begin() + (long)k), more = true;
      }
    }
    piece.Closed(true);
    TopoDS_Solid w;
    bld.MakeSolid(w);
    bld.Add(w, piece.Oriented(old_shell.Orientation()));
    if (!BRepCheck_Analyzer(w).IsValid())
      return no("the wall is invalid");
    // (A sanity check: the exact integrals were 180 of a hose's 235 ms, OCCT's plain ones 51.)
    const double v = rough_volume_of(w);
    if (!(v > 0))
      return no("the wall's volume is off");
    vw += v;
    walls.push_back(w), inner.push_back(offsets);
  }
  const double vs = rough_volume_of(so);
  if (dbg)
    std::fprintf(stderr, "smooth: %zu walls, volume %.17g solid %.17g\n", walls.size(), vw, vs);
  if (walls.empty() || !(vw <= vs * (walls.size() > 1 ? 1 - 1e-3 : 1 + 1e-3)))
    return no("the wall's volume is off");
  for (size_t i = 0; i < walls.size(); ++i)
    for (size_t k = i + 1; k < walls.size(); ++k)
    {
      BRepAlgoAPI_Section crossing(inner[i], inner[k]);
      if (!crossing.IsDone() || crossing.HasErrors() || TopExp_Explorer(crossing.Shape(), TopAbs_VERTEX).More())
        return no("two walls run into each other");
    }
  TopoDS_Shape wall = walls.front();
  if (walls.size() > 1)
  {
    TopoDS_Compound c;
    bld.MakeCompound(c);
    for (const TopoDS_Shape& w : walls)
      bld.Add(c, w);
    wall = c;
  }
  out.result  = wall;
  out.history = shell_history(solid, wall, {h}, {}, sources, removed);
  return true;
}

// Path 2b (SHELL-SLOW step 2, core 11-01): by_planes for solids of planes, cylinders and cones (the removed faces
// planes). Each kept face's offset is its own kind (a cylinder's radius, a cone's reference radius moved by t); each
// vertex's offset where its faces' offsets meet (Newton; two tangent faces: along their offset tangent line; a seam's
// vertex: along the offset seam); each edge's offset the two offsets' intersection through its ends (GeomAPI_IntSS,
// exact for these), tangent faces' edges moved along their normal. The wall as by_planes builds it, then checked:
// valid, free of self-interference (OCCT's checker: the offsets crossing each other or the part), its
// volume inside the part's.
} // namespace

namespace quad {

// The foot of P on `S` near uv (the distance's stationary point, a minimum): Newton on the gradient of |S(u, v) - P|²
// with the surface's second derivatives, from uv; false where it doesn't converge or leaves the surface's bounds
// (`past` set where it would step outward from a bound it stands on).
bool newton_foot(const occ::handle<Geom_Surface>& S, const gp_XYZ& P, gp_Pnt2d& uv, bool* past)
{
  double U0, U1, V0, V1;
  S->Bounds(U0, U1, V0, V1);
  const bool uper = S->IsUPeriodic(), vper = S->IsVPeriodic();
  double     u = uv.X(), v = uv.Y();
  for (int it = 0; it < 40; ++it)
  {
    gp_Pnt Q;
    gp_Vec Su, Sv, Suu, Svv, Suv;
    S->D2(u, v, Q, Su, Sv, Suu, Svv, Suv);
    const gp_Vec r(P, Q.XYZ());
    const double f1 = r.Dot(Su), f2 = r.Dot(Sv);
    double       j11 = Su.Dot(Su) + r.Dot(Suu), j12 = Su.Dot(Sv) + r.Dot(Suv), j22 = Sv.Dot(Sv) + r.Dot(Svv);
    double       det = j11 * j22 - j12 * j12;
    // (Far on a surface's hollow side the distance's Hessian needn't be positive: a Gauss-Newton step there.)
    if (!(det > 0) || !(j11 > 0))
    {
      j11 = Su.Dot(Su), j12 = Su.Dot(Sv), j22 = Sv.Dot(Sv);
      det = j11 * j22 - j12 * j12;
      if (!(det > 0))
        return false;
    }
    // (A step past a bound the surface ends at is cut to half the way there: a foot inside is found from a start far
    // off. From the bound itself, outward: none; OCCT's projection then, which takes the bounds its own way.)
    const double du = -(j22 * f1 - j12 * f2) / det, dv = -(j11 * f2 - j12 * f1) / det;
    double       t  = 1;
    auto         cut = [&](double x, double dx, double lo, double hi) {
      const double b = x + dx < lo ? lo : x + dx > hi ? hi : x + dx;
      if (b == x + dx)
        return true;
      if (std::abs(b - x) < 1e-9 * (hi - lo))
      {
        if (past)
          *past = true;
        return false;
      }
      t = std::min(t, 0.5 * (b - x) / dx);
      return true;
    };
    if ((!uper && !cut(u, du, U0, U1)) || (!vper && !cut(v, dv, V0, V1)))
      return false;
    u += t * du;
    v += t * dv;
    if (t == 1 && std::abs(du) * Su.Magnitude() + std::abs(dv) * Sv.Magnitude() < 1e-13)
    {
      uv = gp_Pnt2d(u, v);
      return true;
    }
  }
  return false;
}

// The foot of P on `S` held to its bounds, near uv: newton_foot, else where it would leave the surface, the foot on
// that bound (Newton along it, the other parameter held), where the distance grows inward from it (a point past the
// surface's end: an edge joining a face past its bound, c2-rings-loft's Shell 1).
bool bounded_foot(const occ::handle<Geom_Surface>& S, const gp_XYZ& P, gp_Pnt2d& uv, bool newton_tried)
{
  if (!newton_tried && newton_foot(S, P, uv))
    return true;
  double U0, U1, V0, V1;
  S->Bounds(U0, U1, V0, V1);
  const bool uper = S->IsUPeriodic(), vper = S->IsVPeriodic();
  // (Held at the bound in `fixed` (0: u, 1: v) at `at`.)
  auto along = [&](int fixed, double at, gp_Pnt2d& out) {
    const double lo = fixed == 0 ? V0 : U0, hi = fixed == 0 ? V1 : U1;
    const bool   per = fixed == 0 ? vper : uper;
    double       w = fixed == 0 ? uv.Y() : uv.X();
    if (!per)
      w = std::clamp(w, lo, hi);
    for (int it = 0; it < 40; ++it)
    {
      const double u = fixed == 0 ? at : w, v = fixed == 0 ? w : at;
      gp_Pnt       Q;
      gp_Vec       Su, Sv, Suu, Svv, Suv;
      S->D2(u, v, Q, Su, Sv, Suu, Svv, Suv);
      const gp_Vec r(P, Q.XYZ());
      const gp_Vec& Sw = fixed == 0 ? Sv : Su;
      const gp_Vec& Sww = fixed == 0 ? Svv : Suu;
      double        j = Sw.Dot(Sw) + r.Dot(Sww);
      if (!(j > 0))
        j = Sw.Dot(Sw);
      if (!(j > 0))
        return false;
      const double dw = -r.Dot(Sw) / j;
      const double w1 = per ? w + dw : std::clamp(w + dw, lo, hi);
      if (std::abs(w1 - w) * Sw.Magnitude() < 1e-13)
      {
        // (A minimum held by the bound: the distance grows into the surface, or the point is on it, to a nanometre.)
        const gp_Vec& Sf = fixed == 0 ? Su : Sv;
        const double  inward = at == (fixed == 0 ? U0 : V0) ? 1 : -1;
        if (r.Magnitude() > 1e-9 && inward * r.Dot(Sf) < -1e-12 * r.Magnitude() * Sf.Magnitude())
          return false;
        out = fixed == 0 ? gp_Pnt2d(at, w1) : gp_Pnt2d(w1, at);
        return true;
      }
      w = w1;
    }
    return false;
  };
  // (Of the bounds the start lies on, the nearer foot.)
  double   best = 1e300;
  gp_Pnt2d got;
  for (int fixed = 0; fixed < 2; ++fixed)
  {
    if (fixed == 0 ? uper : vper)
      continue;
    const double lo = fixed == 0 ? U0 : V0, hi = fixed == 0 ? U1 : V1, at = fixed == 0 ? uv.X() : uv.Y();
    for (const double b : {lo, hi})
    {
      if (std::abs(at - b) > 1e-6 * (hi - lo))
        continue;
      gp_Pnt2d q;
      if (!along(fixed, b, q))
        continue;
      if (const double d = S->Value(q.X(), q.Y()).XYZ().Subtracted(P).Modulus(); d < best)
        best = d, got = q;
    }
  }
  if (!(best < 1e300))
    return false;
  uv = got;
  return true;
}

// A free-form face's surface's foot of x: Newton from the last foot, or from the nearest point of a grid over the face's
// own patch; OCCT's projection where that fails (its global one was a sixth of c2-rings-loft's Shell 1).
gp_Pnt2d foot(const Surf& s, const gp_XYZ& x)
{
  gp_Pnt2d uv = s.hint;
  if (s.has_hint && newton_foot(s.base, x, uv))
    return uv;
  if (s.has_hint)
  {
    // (Newton held to the bound it leaves by (a point past the surface's end), taken within two walls of x: a foot
    // farther off may stand for a nearer one elsewhere, OCCT's global search's. OCCT's for all of them was a fifth of
    // c2-impeller-loft's Shell Gehäuse.)
    gp_Pnt2d b = s.hint;
    if (bounded_foot(s.base, x, b, true) && s.base->Value(b.X(), b.Y()).XYZ().Subtracted(x).Modulus() <= 2 * std::abs(s.d))
      return b;
    return s.sas->NextValueOfUV(s.hint, gp_Pnt(x), 1e-12);
  }
  if (s.own[1] > s.own[0] && s.own[3] > s.own[2])
  {
    if (!s.grid)
    {
      auto      g = std::make_shared<std::vector<std::pair<gp_XYZ, gp_Pnt2d>>>();
      const int n = 24;
      for (int a = 0; a <= n; ++a)
        for (int b = 0; b <= n; ++b)
        {
          const gp_Pnt2d q(s.own[0] + (s.own[1] - s.own[0]) * a / n, s.own[2] + (s.own[3] - s.own[2]) * b / n);
          g->push_back({s.base->Value(q.X(), q.Y()).XYZ(), q});
        }
      s.grid = g;
    }
    double best = 1e300;
    for (const auto& [p, q] : *s.grid)
      if (const double d = (p - x).SquareModulus(); d < best)
        best = d, uv = q;
    if (newton_foot(s.base, x, uv))
      return uv;
  }
  return s.sas->ValueOfUV(gp_Pnt(x), 1e-12);
}

// Signed distance-like value of x from s's offset (zero on it).
double eval(const Surf& s, const gp_XYZ& x)
{
  if (s.kind == GeomAbs_Plane)
    return s.n.Dot(x) - s.c;
  if (s.general)
  {
    // The distance from the foot point on the face's surface along its natural normal, less the offset's.
    const gp_Pnt   P(x);
    // (No maxpreci: x lies a wall off the surface, so a foot is never within one; with it every call also
    // projected onto iso curves, c2-rings-loft's Shell 1 25 % of its time.)
    const gp_Pnt2d uv = foot(s, x);
    s.hint            = uv;
    s.has_hint        = true;
    gp_Pnt S;
    gp_Vec Du, Dv;
    s.base->D1(uv.X(), uv.Y(), S, Du, Dv);
    const gp_Vec N = Du.Crossed(Dv);
    const double m = N.Magnitude();
    if (m < 1e-300)
      return 1e300;
    return gp_Vec(S, P).Dot(N) / m - s.d;
  }
  const gp_XYZ w   = x - s.ax.Location().XYZ();
  const double h   = w.Dot(s.ax.Direction().XYZ());
  const double rho = (w - s.ax.Direction().XYZ() * h).Modulus();
  if (s.kind == GeomAbs_Cylinder)
    return rho - s.r;
  if (s.kind == GeomAbs_Sphere)
    return w.Modulus() - s.r;
  if (s.kind == GeomAbs_Torus) // (ang: the major radius)
    return std::sqrt((rho - s.ang) * (rho - s.ang) + h * h) - s.r;
  return (rho - (s.r + h * std::tan(s.ang))) * std::cos(s.ang);
}

// eval's value and its gradient (the offset's normal there, away from it on the positive side).
double eval_grad(const Surf& s, const gp_XYZ& x, gp_XYZ& g)
{
  if (s.kind == GeomAbs_Plane)
  {
    g = s.n;
    return s.n.Dot(x) - s.c;
  }
  if (s.general)
  {
    const gp_Pnt   P(x);
    const gp_Pnt2d uv = foot(s, x);
    s.hint            = uv;
    s.has_hint        = true;
    gp_Pnt S;
    gp_Vec Du, Dv;
    s.base->D1(uv.X(), uv.Y(), S, Du, Dv);
    const gp_Vec N = Du.Crossed(Dv);
    const double m = N.Magnitude();
    if (m < 1e-300)
      return 1e300;
    g = N.XYZ() / m;
    return gp_Vec(S, P).Dot(N) / m - s.d;
  }
  const gp_XYZ dir = s.ax.Direction().XYZ();
  const gp_XYZ w   = x - s.ax.Location().XYZ();
  const double h   = w.Dot(dir);
  const gp_XYZ rw  = w - dir * h;
  const double rho = rw.Modulus();
  const gp_XYZ e   = rho > 1e-300 ? rw / rho : gp_XYZ(0, 0, 0);
  if (s.kind == GeomAbs_Cylinder)
  {
    g = e;
    return rho - s.r;
  }
  if (s.kind == GeomAbs_Sphere)
  {
    const double m = w.Modulus();
    g              = m > 1e-300 ? w / m : gp_XYZ(0, 0, 0);
    return m - s.r;
  }
  if (s.kind == GeomAbs_Torus)
  {
    const double m = std::sqrt((rho - s.ang) * (rho - s.ang) + h * h);
    g              = m > 1e-300 ? (e * (rho - s.ang) + dir * h) / m : gp_XYZ(0, 0, 0);
    return m - s.r;
  }
  g = (e - dir * std::tan(s.ang)) * std::cos(s.ang);
  return (rho - (s.r + h * std::tan(s.ang))) * std::cos(s.ang);
}

// solve3 with the surfaces' own gradients: one evaluation of each a step (a march's many points on free-form faces).
bool solve3_grad(const Surf* s[3], gp_XYZ& x, double scale)
{
  for (int it = 0; it < 60; ++it)
  {
    gp_XYZ       g[3];
    const gp_XYZ F(eval_grad(*s[0], x, g[0]), eval_grad(*s[1], x, g[1]), eval_grad(*s[2], x, g[2]));
    if (std::max({std::abs(F.X()), std::abs(F.Y()), std::abs(F.Z())}) < 1e-13 * scale)
      return true;
    gp_Mat J;
    for (int r = 1; r <= 3; ++r)
      J.SetRow(r, g[r - 1]);
    if (std::abs(J.Determinant()) < 1e-12)
      return false;
    x -= J.Inverted() * F;
  }
  return false;
}

// A free-form offset's point at (u, v) and its derivatives: the base's point plus d along its natural normal (the
// normal's derivatives from the base's second ones).
bool offset_d1(const Surf& s, double u, double v, gp_XYZ& P, gp_XYZ& Pu, gp_XYZ& Pv)
{
  gp_Pnt S;
  gp_Vec Su, Sv, Suu, Svv, Suv;
  s.base->D2(u, v, S, Su, Sv, Suu, Svv, Suv);
  P  = S.XYZ();
  Pu = Su.XYZ();
  Pv = Sv.XYZ();
  if (s.d == 0)
    return true;
  const gp_Vec N = Su.Crossed(Sv);
  const double m = N.Magnitude();
  if (m < 1e-300)
    return false;
  const gp_XYZ n  = N.XYZ() / m;
  const gp_XYZ Nu = (Suu.Crossed(Sv) + Su.Crossed(Suv)).XYZ(), Nv = (Suv.Crossed(Sv) + Su.Crossed(Svv)).XYZ();
  P += n * s.d;
  Pu += (Nu - n * n.Dot(Nu)) * (s.d / m);
  Pv += (Nv - n * n.Dot(Nv)) * (s.d / m);
  return true;
}

// x solved from A x = b (n unknowns, partial pivoting); false where A is singular.
bool solve_small(int n, double A[4][4], double b[4], double x[4])
{
  for (int c = 0; c < n; ++c)
  {
    int piv = c;
    for (int r = c + 1; r < n; ++r)
      if (std::abs(A[r][c]) > std::abs(A[piv][c]))
        piv = r;
    if (std::abs(A[piv][c]) < 1e-300)
      return false;
    std::swap(A[c], A[piv]);
    std::swap(b[c], b[piv]);
    for (int r = c + 1; r < n; ++r)
    {
      const double f = A[r][c] / A[c][c];
      for (int k = c; k < n; ++k)
        A[r][k] -= f * A[c][k];
      b[r] -= f * b[c];
    }
  }
  for (int r = n - 1; r >= 0; --r)
  {
    double v = b[r];
    for (int k = r + 1; k < n; ++k)
      v -= A[r][k] * x[k];
    x[r] = v / A[r][r];
  }
  return true;
}

// An offset edge between two faces' offsets, one of them free-form at least, marched in the faces' own parameters:
// its 3D curve and its curves on the free-form offsets (none on the other), all at the original edge's parameters
// from `s0` to `s1`. No projection: each point solved by Newton on both offsets in the plane across the edge there.

bool march_offsets(const Surf* S[2], const TopoDS_Edge& e, const TopoDS_Face F[2], const gp_Pnt& A, const gp_Pnt& B, double size, double fit_tol, OffsetRun& out)
{
  if (!S[0]->general && !S[1]->general)
    return false;
  if (!BRep_Tool::SameParameter(e))
    return false;
  double                        c0, c1;
  const occ::handle<Geom_Curve> c3 = BRep_Tool::Curve(e, c0, c1);
  if (c3.IsNull())
    return false;
  occ::handle<Geom2d_Curve> pc[2];
  for (int k = 0; k < 2; ++k)
    if (S[k]->general)
    {
      if (BRep_Tool::IsClosed(e, F[k]))
        return false;
      double f0, f1;
      pc[k] = BRep_Tool::CurveOnSurface(e, F[k], f0, f1);
      if (pc[k].IsNull())
        return false;
    }
  // Each end's parameter: where the plane across the edge passes through it, from the edge's own end (an outward
  // corner's offset lies past it, on the curve run on).
  auto end_param = [&](const gp_Pnt& X, double s, double& out) {
    for (int it = 0; it < 30; ++it)
    {
      gp_Pnt C;
      gp_Vec d1, d2;
      c3->D2(s, C, d1, d2);
      const gp_Vec w(C, X);
      const double g = w.Dot(d1), dg = w.Dot(d2) - d1.SquareMagnitude();
      if (std::abs(dg) < 1e-300)
        return false;
      const double ds = -g / dg;
      s += ds;
      if (std::abs(ds) <= 1e-14 * std::max(1.0, std::abs(s)))
      {
        out = s;
        return std::abs(s - (s < 0.5 * (c0 + c1) ? c0 : c1)) <= 0.5 * (c1 - c0);
      }
    }
    return false;
  };
  double m0 = 0, m1 = 0;
  if (!end_param(A, c0, m0) || !end_param(B, c1, m1) || !(m1 > m0))
    return false;
  const double conv = 1e-3 * fit_tol;
  struct Pt
  {
    double   s;
    gp_XYZ   p;
    gp_Pnt2d uv[2];
  };
  // On each free-form face's own patch: past it, on a B-spline's extension, the offset can turn a corner there, which
  // the edges' corner-aware march below the intersection handles (c2-impeller-loft's inlet seams).
  auto within = [&](const Pt& x) {
    for (int k = 0; k < 2; ++k)
    {
      const Surf& q = *S[k];
      if (!q.general || !(q.own[1] > q.own[0]) || !(q.own[3] > q.own[2]))
        continue;
      const double mu = 1e-6 * (q.own[1] - q.own[0]), mv = 1e-6 * (q.own[3] - q.own[2]);
      double       u = x.uv[k].X();
      if (q.base->IsUPeriodic())
        u += std::round((0.5 * (q.own[0] + q.own[1]) - u) / q.base->UPeriod()) * q.base->UPeriod();
      if (u < q.own[0] - mu || u > q.own[1] + mu || x.uv[k].Y() < q.own[2] - mv || x.uv[k].Y() > q.own[3] + mv)
        return false;
    }
    return true;
  };
  // The point on both offsets in the plane across the edge at s, from the parameters in `x`.
  auto solve = [&](double s, Pt& x) -> bool {
    gp_Pnt C;
    gp_Vec T;
    c3->D1(s, C, T);
    if (T.Magnitude() < 1e-300)
      return false;
    const gp_XYZ n = T.Normalized().XYZ();
    const double c = n.Dot(C.XYZ());
    const bool   both = S[0]->general && S[1]->general;
    const int    g    = S[0]->general ? 0 : 1; // the free-form one where only one is
    auto residual = [&](const Pt& y, double F[4], gp_XYZ P[2], gp_XYZ Pu[2], gp_XYZ Pv[2], gp_XYZ& grad) -> bool {
      if (both)
      {
        for (int k = 0; k < 2; ++k)
          if (!offset_d1(*S[k], y.uv[k].X(), y.uv[k].Y(), P[k], Pu[k], Pv[k]))
            return false;
        const gp_XYZ d = P[0] - P[1];
        F[0] = d.X(), F[1] = d.Y(), F[2] = d.Z(), F[3] = n.Dot(P[0]) - c;
        return true;
      }
      if (!offset_d1(*S[g], y.uv[g].X(), y.uv[g].Y(), P[g], Pu[g], Pv[g]))
        return false;
      F[0] = eval_grad(*S[1 - g], P[g], grad);
      F[1] = n.Dot(P[g]) - c;
      return std::abs(F[0]) < 1e299;
    };
    const int nu = both ? 4 : 2;
    auto      norm = [&](const double F[4]) {
      double m = 0;
      for (int k = 0; k < nu; ++k)
        m = std::max(m, std::abs(F[k]));
      return m;
    };
    double F[4];
    gp_XYZ P[2], Pu[2], Pv[2], grad;
    if (!residual(x, F, P, Pu, Pv, grad))
      return false;
    double r = norm(F);
    for (int it = 0; it < 40; ++it)
    {
      if (r < conv)
      {
        x.s = s;
        x.p = both ? 0.5 * (P[0] + P[1]) : P[g];
        return within(x);
      }
      double J[4][4] = {}, b[4], dx[4];
      if (both)
      {
        const gp_XYZ cols[4] = {Pu[0], Pv[0], Pu[1].Reversed(), Pv[1].Reversed()};
        for (int k = 0; k < 4; ++k)
        {
          J[0][k] = cols[k].X(), J[1][k] = cols[k].Y(), J[2][k] = cols[k].Z();
          J[3][k] = k < 2 ? n.Dot(cols[k]) : 0.0;
        }
      }
      else
      {
        J[0][0] = grad.Dot(Pu[g]), J[0][1] = grad.Dot(Pv[g]);
        J[1][0] = n.Dot(Pu[g]), J[1][1] = n.Dot(Pv[g]);
      }
      for (int k = 0; k < nu; ++k)
        b[k] = -F[k];
      if (!solve_small(nu, J, b, dx))
        return false;
      // (Halved while it doesn't get closer.)
      bool better = false;
      for (double lam = 1; lam > 1e-3 && !better; lam *= 0.5)
      {
        Pt y = x;
        if (both)
        {
          y.uv[0] = gp_Pnt2d(x.uv[0].X() + lam * dx[0], x.uv[0].Y() + lam * dx[1]);
          y.uv[1] = gp_Pnt2d(x.uv[1].X() + lam * dx[2], x.uv[1].Y() + lam * dx[3]);
        }
        else
          y.uv[g] = gp_Pnt2d(x.uv[g].X() + lam * dx[0], x.uv[g].Y() + lam * dx[1]);
        double Fy[4];
        gp_XYZ Py[2], Puy[2], Pvy[2], gy;
        if (!residual(y, Fy, Py, Puy, Pvy, gy))
          continue;
        const double ry = norm(Fy);
        if (ry < r)
        {
          better = true;
          x      = y;
          r      = ry;
          std::copy(Fy, Fy + 4, F);
          for (int k = 0; k < 2; ++k)
            P[k] = Py[k], Pu[k] = Puy[k], Pv[k] = Pvy[k];
          grad = gy;
        }
      }
      if (!better)
        return false;
    }
    return false;
  };
  // The free-form offsets' feet of an end (the corners' offset vertex, on both): Gauss-Newton from the march's.
  auto foot = [&](const gp_XYZ& X, Pt& x) -> bool {
    for (int k = 0; k < 2; ++k)
    {
      if (!S[k]->general)
        continue;
      gp_Pnt2d uv = x.uv[k];
      for (int it = 0; it < 30; ++it)
      {
        gp_XYZ P, Pu, Pv;
        if (!offset_d1(*S[k], uv.X(), uv.Y(), P, Pu, Pv))
          return false;
        const gp_XYZ dlt = X - P;
        if (dlt.Modulus() < conv)
          break;
        const double a = Pu.Dot(Pu), bb = Pu.Dot(Pv), cc = Pv.Dot(Pv), det = a * cc - bb * bb;
        if (std::abs(det) < 1e-300)
          return false;
        const double ru = Pu.Dot(dlt), rv = Pv.Dot(dlt);
        uv = gp_Pnt2d(uv.X() + (cc * ru - bb * rv) / det, uv.Y() + (a * rv - bb * ru) / det);
      }
      gp_XYZ P, Pu, Pv;
      if (!offset_d1(*S[k], uv.X(), uv.Y(), P, Pu, Pv) || (P - X).Modulus() > fit_tol)
        return false;
      x.uv[k] = uv;
    }
    if (!S[0]->general || !S[1]->general)
    {
      gp_XYZ g;
      if (std::abs(eval_grad(*S[S[0]->general ? 1 : 0], X, g)) > fit_tol)
        return false;
    }
    x.p = X;
    return true;
  };
  // A point at s from the edge's own place on the faces (and from `prev`'s where that fails).
  auto at = [&](double s, const Pt* prev, Pt& x) -> bool {
    for (int attempt = 0; attempt < 2; ++attempt)
    {
      if (attempt == 1 && prev == nullptr)
        break;
      for (int k = 0; k < 2; ++k)
        if (S[k]->general)
          x.uv[k] = attempt == 0 ? pc[k]->Value(s) : prev->uv[k];
      if (solve(s, x))
        return true;
    }
    return false;
  };
  std::vector<Pt> pts;
  const int       n0 = 16;
  for (int k = 0; k <= n0; ++k)
  {
    Pt x;
    if (!at(m0 + (m1 - m0) * 0.5 * (1 - std::cos(M_PI * k / n0)), pts.empty() ? nullptr : &pts.back(), x))
      return false;
    pts.push_back(x);
  }
  if (!foot(A.XYZ(), pts.front()) || !foot(B.XYZ(), pts.back()))
    return false;
  pts.front().s = m0, pts.back().s = m1;
  auto fit = [&](OffsetRun& r) -> bool {
    const int                          np = (int)pts.size();
    occ::handle<TColgp_HArray1OfPnt>   h3 = new TColgp_HArray1OfPnt(1, np);
    occ::handle<TColStd_HArray1OfReal> hs = new TColStd_HArray1OfReal(1, np);
    for (int k = 0; k < np; ++k)
      h3->SetValue(k + 1, gp_Pnt(pts[(size_t)k].p)), hs->SetValue(k + 1, pts[(size_t)k].s);
    GeomAPI_Interpolate i3(h3, hs, false, 1e-15);
    i3.Perform();
    if (!i3.IsDone())
      return false;
    r.c3 = i3.Curve();
    for (int g = 0; g < 2; ++g)
    {
      if (!S[g]->general)
        continue;
      occ::handle<TColgp_HArray1OfPnt2d> h2 = new TColgp_HArray1OfPnt2d(1, np);
      for (int k = 0; k < np; ++k)
        h2->SetValue(k + 1, pts[(size_t)k].uv[g]);
      Geom2dAPI_Interpolate i2(h2, hs, false, 1e-15);
      i2.Perform();
      if (!i2.IsDone())
        return false;
      r.pc[g] = i2.Curve();
    }
    return true;
  };
  // Halved where the fitted curves miss the point between two by more than the fit's tolerance (twelve times at most: an edge
  // where two offsets meet at a small angle needed more than eight, c2-rings-loft's Shell 1).
  for (int round = 0; round < 12; ++round)
  {
    if (noshape_should_break() != 0 || !fit(out))
      return false;
    std::vector<Pt> next = {pts.front()};
    bool            added = false;
    for (size_t k = 0; k + 1 < pts.size(); ++k)
    {
      const double sm = 0.5 * (pts[k].s + pts[k + 1].s);
      Pt           x;
      for (int g = 0; g < 2; ++g)
        x.uv[g] = gp_Pnt2d(0.5 * (pts[k].uv[g].XY() + pts[k + 1].uv[g].XY()));
      if (!solve(sm, x) && !at(sm, &pts[k], x))
        return false;
      // (Measured as the edge needs it: its 3D curve on each offset, at its curve on a free-form one's point; not
      // against the point solved there, which two offsets meeting at a small angle place only loosely along their
      // common tangent: c2-rings-loft's 4 such edges stalled at 1e-7 m after eight halvings.)
      const gp_XYZ c = out.c3->Value(sm).XYZ();
      double       err = 0;
      for (int g = 0; g < 2; ++g)
      {
        if (S[g]->general)
        {
          const gp_Pnt2d q = out.pc[g]->Value(sm);
          gp_XYZ         P, Pu, Pv;
          if (!offset_d1(*S[g], q.X(), q.Y(), P, Pu, Pv))
            return false;
          err = std::max(err, (P - c).Modulus());
        }
        else
        {
          gp_XYZ gr;
          err = std::max(err, std::abs(eval_grad(*S[g], c, gr)));
        }
      }
      // (And within 1e-4 of the part's size of the solved point: on the offsets' intersection, not off along it.)
      if ((c - x.p).Modulus() > 1e-4 * size)
        err = std::max(err, 2 * fit_tol);
      if (err > fit_tol)
      {
        next.push_back(x);
        added = true;
      }
      next.push_back(pts[k + 1]);
    }
    if (!added)
    {
      out.s0   = m0;
      out.s1   = m1;
      out.done = true;
      return true;
    }
    if (next.size() > 2000)
      return false;
    pts = std::move(next);
  }
  return false;
}

// eval_grad by a free-form face's nearest foot, square below the point (elsewhere a projection held at the surface's
// end gives a false sheet of zeros, and the last foot's can jump to another sheet of the offset): 1e300 where there's
// none.
double eval_grad_near(const Surf& q, const gp_XYZ& p, gp_XYZ& g, double scale, bool global)
{
  // (From the last foot by Newton's steps only: where they fail, the searches below (eval_grad's own from the last
  // foot is the local one below again, both falling back to a global one: a fifth of c2-rings-loft's Shell 1).)
  bool found = true;
  if (q.general && q.has_hint)
  {
    gp_Pnt2d uv = q.hint;
    if ((found = newton_foot(q.base, p, uv)))
    {
      // (Past a seam the surface runs on, not round, its run a little off the face's other side: the foot there
      // (34128's chamfer, 4 um off a third of its length on, the new edge along it kinked where it came back).)
      if (const double sd2 = q.seam_side.SquareMagnitude(); sd2 > 0)
        if (const double a = std::floor(gp_Vec2d(q.seam_at, uv).Dot(q.seam_side) / sd2); a != 0)
          if (gp_Pnt2d w = uv.Translated(-a * q.seam_side); newton_foot(q.base, p, w))
            uv = w;
      q.hint = uv;
    }
  }
  const double e = found ? eval_grad(q, p, g) : 1e300;
  if (!q.general || (found && std::abs(e) > 1e299))
    return e;
  // At foot (u, v): the value and its gradient, where the foot lies square below the point.
  auto at = [&](double u, double v, double& out) {
    gp_Pnt S;
    gp_Vec du, dv;
    q.base->D1(u, v, S, du, dv);
    const gp_Vec d(S, gp_Pnt(p));
    const double m = d.Magnitude();
    if (m > 1e-9 * scale && (std::abs(d.Dot(du)) > 1e-4 * m * du.Magnitude() || std::abs(d.Dot(dv)) > 1e-4 * m * dv.Magnitude()))
      return false;
    const gp_Vec N = du.Crossed(dv);
    if (N.Magnitude() < 1e-300)
      return false;
    g   = N.XYZ() / N.Magnitude();
    out = d.Dot(N) / N.Magnitude() - q.d;
    return true;
  };
  // (The last one's foot where it lies square on the face's own patch; else the nearest square foot over the whole
  // surface: the last one's can jump to another sheet of the offset, or to the surface's end.)
  const double mu = 0.1 * (q.own[1] - q.own[0]), mv = 0.1 * (q.own[3] - q.own[2]);
  auto         own = [&](double u, double v) { return !(q.own[1] > q.own[0]) || (u >= q.own[0] - mu && u <= q.own[1] + mu && v >= q.own[2] - mv && v <= q.own[3] + mv); };
  double       out0 = e;
  if (own(q.hint.X(), q.hint.Y()) && at(q.hint.X(), q.hint.Y(), out0))
    return out0;
  // (A local search from the last foot before the global one: followed from there, a foot on the surface's run past
  // the face is the offset's own (an inlet face's offset reaching a removed plane past its end, the impeller); only
  // short of the surface's end, where a projection is held.)
  if (q.has_hint)
  {
    gp_Pnt2d w    = q.hint;
    bool     past = false;
    // (Its foot past the surface's end: OCCT's local search would hold it at the bound, no foot square below; the
    // global one then.)
    if (!newton_foot(q.base, p, w, &past) && !past)
      w = q.sas->NextValueOfUV(q.hint, gp_Pnt(p), 1e-9 * scale, 1e-3 * scale);
    double         U0, U1, V0, V1;
    q.base->Bounds(U0, U1, V0, V1);
    const double eu = 1e-6 * (U1 - U0), ev = 1e-6 * (V1 - V0);
    const bool   inside = w.X() > U0 + eu && w.X() < U1 - eu && w.Y() > V0 + ev && w.Y() < V1 - ev;
    if (!past && (own(w.X(), w.Y()) || inside) && at(w.X(), w.Y(), out0))
    {
      q.hint = w;
      return out0;
    }
  }
  if (!global)
    return 1e300;
  if (!q.nearest)
  {
    double u0, u1, v0, v1;
    q.base->Bounds(u0, u1, v0, v1);
    q.nearest = std::make_shared<GeomAPI_ProjectPointOnSurf>();
    q.nearest->Init(q.base, u0, u1, v0, v1);
  }
  q.nearest->Perform(gp_Pnt(p));
  double out = e;
  // (Of the square feet, the nearest on the face's own patch and a little past it: a high degree's continuation
  // curls back near points by the face's end, c2-rings-loft's loft side by its signet.)
  double best = 1e300, bu = 0, bv = 0;
  for (int k = 1; q.nearest->IsDone() && k <= q.nearest->NbPoints(); ++k)
  {
    double u, v, o2;
    q.nearest->Parameters(k, u, v);
    if (!own(u, v))
      continue;
    if (q.nearest->Distance(k) < best && at(u, v, o2))
      best = q.nearest->Distance(k), bu = u, bv = v;
  }
  if (best < 1e300 && at(bu, bv, out))
  {
    q.hint     = gp_Pnt2d(bu, bv);
    q.has_hint = true;
    return out;
  }
  if (at(q.hint.X(), q.hint.Y(), out))
    return out;
  return 1e300;
}

// solve3_grad damped: each step halved until the largest value falls (a free-form offset's foot can jump between
// steps), to 1e-10 of `scale`.
bool solve3_damped(const Surf* s[3], gp_XYZ& x, double scale)
{
  auto one = [&](const Surf& q, const gp_XYZ& p, gp_XYZ& g) { return eval_grad_near(q, p, g, scale); };
  auto F = [&](const gp_XYZ& p, gp_XYZ* g) {
    gp_XYZ dummy[3];
    gp_XYZ* gg = g ? g : dummy;
    return gp_XYZ(one(*s[0], p, gg[0]), one(*s[1], p, gg[1]), one(*s[2], p, gg[2]));
  };
  auto worst = [](const gp_XYZ& f) { return std::max({std::abs(f.X()), std::abs(f.Y()), std::abs(f.Z())}); };
  for (int it = 0; it < 100; ++it)
  {
    gp_XYZ       g[3];
    const gp_XYZ f = F(x, g);
    const double w = worst(f);
    if (w < 1e-10 * scale)
      return true;
    if (w > 1e299)
      return false;
    gp_Mat J;
    for (int r = 1; r <= 3; ++r)
      J.SetRow(r, g[r - 1]);
    if (std::abs(J.Determinant()) < 1e-12)
      return false;
    const gp_XYZ dx = J.Inverted() * f;
    bool         moved = false;
    for (double h = 1; h >= 1.0 / 1024 && !moved; h /= 2)
    {
      const gp_XYZ y = x - dx * h;
      if (worst(F(y, nullptr)) < w)
        x = y, moved = true;
    }
    if (!moved)
      return false;
  }
  return false;
}

// Newton on `fs` (as many unknowns as functions: 3 for a point, 1 along a line).
bool solve3(const Surf* s[3], gp_XYZ& x, double scale)
{
  // (Given up once twelve steps bring it no nearer: a start that wanders off took all sixty, 420 feet on free-form
  // offsets, 90 ms in c2-impeller-loft's Shell Gehäuse.)
  double best = std::numeric_limits<double>::infinity();
  for (int it = 0, since = 0; it < 60 && since < 12; ++it, ++since)
  {
    const gp_XYZ F(eval(*s[0], x), eval(*s[1], x), eval(*s[2], x));
    const double r = std::max({std::abs(F.X()), std::abs(F.Y()), std::abs(F.Z())});
    if (r < 1e-13 * scale)
      return true;
    if (r < best)
      best = r, since = 0;
    gp_Mat       J;
    const double h = 1e-7 * scale;
    for (int c = 1; c <= 3; ++c)
    {
      gp_XYZ a = x, b = x;
      a.SetCoord(c, a.Coord(c) + h);
      b.SetCoord(c, b.Coord(c) - h);
      J.SetCol(c, (gp_XYZ(eval(*s[0], a), eval(*s[1], a), eval(*s[2], a)) - gp_XYZ(eval(*s[0], b), eval(*s[1], b), eval(*s[2], b))) / (2 * h));
    }
    if (std::abs(J.Determinant()) < 1e-12)
      return false;
    x -= J.Inverted() * F;
  }
  return false;
}

// Gauss-Newton over several offsets (a vertex of more than three faces): their common point, if they have one (every
// residual within 1e-12 of the size).
bool solve_all(const std::vector<const Surf*>& s, gp_XYZ& x, double scale)
{
  for (int it = 0; it < 80; ++it)
  {
    gp_Mat       JtJ(0, 0, 0, 0, 0, 0, 0, 0, 0);
    gp_XYZ       Jtf(0, 0, 0);
    double       worst = 0;
    const double h     = 1e-7 * scale;
    for (const Surf* q : s)
    {
      const double f = eval(*q, x);
      worst          = std::max(worst, std::abs(f));
      gp_XYZ g;
      for (int c = 1; c <= 3; ++c)
      {
        gp_XYZ a = x, b = x;
        a.SetCoord(c, a.Coord(c) + h);
        b.SetCoord(c, b.Coord(c) - h);
        g.SetCoord(c, (eval(*q, a) - eval(*q, b)) / (2 * h));
      }
      for (int r = 1; r <= 3; ++r)
        for (int c = 1; c <= 3; ++c)
          JtJ(r, c) += g.Coord(r) * g.Coord(c);
      Jtf += g * f;
    }
    if (worst < 1e-12 * scale)
      return true;
    if (std::abs(JtJ.Determinant()) < 1e-18)
      return false;
    x -= JtJ.Inverted() * Jtf;
  }
  return false;
}

bool solve_line(const Surf& s, const gp_XYZ& o, const gp_XYZ& d, gp_XYZ& x, double scale)
{
  double l = 0;
  for (int it = 0; it < 60; ++it)
  {
    const double f = eval(s, o + d * l);
    if (std::abs(f) < 1e-13 * scale)
    {
      x = o + d * l;
      return true;
    }
    const double h = 1e-7 * scale, df = (eval(s, o + d * (l + h)) - eval(s, o + d * (l - h))) / (2 * h);
    if (std::abs(df) < 1e-12)
      return false;
    l -= f / df;
  }
  return false;
}
} // namespace quad

namespace quad {
// An edge and a face (their TShapes).
using EdgeFace = std::set<std::pair<const void*, const void*>>;

// A meshed face's triangles with their tree built; null without a mesh.
occ::handle<BRepExtrema_TriangleSet> triangle_set(const TopoDS_Face& meshed)
{
  NCollection_DynamicArray<TopoDS_Shape> one;
  one.Append(meshed);
  occ::handle<BRepExtrema_TriangleSet> set = new BRepExtrema_TriangleSet(one);
  if (set->Size() == 0 || set->BVH().IsNull())
    return nullptr;
  return set;
}

// A point's distance from a plane's, cylinder's, cone's (both nappes), sphere's or torus's whole surface (none
// nearer the face): -1 for another surface.
double distance_from_surface(const BRepAdaptor_Surface& s, const gp_XYZ& p)
{
  switch (s.GetType())
  {
    case GeomAbs_Plane:
      return s.Plane().Distance(gp_Pnt(p));
    case GeomAbs_Cylinder:
      return std::abs(gp_Lin(s.Cylinder().Axis()).Distance(gp_Pnt(p)) - s.Cylinder().Radius());
    case GeomAbs_Sphere:
      return std::abs((p - s.Sphere().Location().XYZ()).Modulus() - s.Sphere().Radius());
    case GeomAbs_Cone:
    {
      const gp_Cone& c = s.Cone();
      const gp_XYZ   d = p - c.Location().XYZ();
      const double   z = d.Dot(c.Axis().Direction().XYZ()), rho = (d - c.Axis().Direction().XYZ() * z).Modulus();
      const double   t = std::tan(c.SemiAngle()), k = std::cos(c.SemiAngle());
      return std::min(std::abs(rho - c.RefRadius() - z * t), std::abs(rho + c.RefRadius() + z * t)) * k;
    }
    case GeomAbs_Torus:
    {
      const gp_Torus& c = s.Torus();
      const gp_XYZ    d = p - c.Location().XYZ();
      const double    z = d.Dot(c.Axis().Direction().XYZ()), rho = (d - c.Axis().Direction().XYZ() * z).Modulus();
      return std::abs(std::hypot(rho - c.MajorRadius(), z) - c.MinorRadius());
    }
    default:
      return -1;
  }
}

// A point's distance from the part of a cylinder's, cone's, sphere's or ring torus's surface within the parameter box
// `uv` (u0, u1, v0, v1) its face lies in (never nearer the face): the angle round the axis nearest the point's within
// the box (nearest whatever the height or the angle round the tube, the surface's radius there never negative), then
// the nearest point of the generator's segment or the tube's arc there; -1 for another surface.
double distance_from_patch(const BRepAdaptor_Surface& s, const double uv[4], const gp_XYZ& p)
{
  // (The angle from `a` to the range [lo, hi], by whole turns.)
  auto off = [](double a, double lo, double hi) {
    if (hi - lo >= 2 * M_PI)
      return 0.0;
    const double t = lo + std::fmod(std::fmod(a - lo, 2 * M_PI) + 2 * M_PI, 2 * M_PI);
    return t <= hi ? 0.0 : std::min(t - hi, lo + 2 * M_PI - t);
  };
  if (s.GetType() == GeomAbs_Cylinder)
  {
    const gp_Cylinder& c = s.Cylinder();
    const gp_Ax3&      ax = c.Position();
    const gp_XYZ       d  = p - ax.Location().XYZ();
    const double       x = d.Dot(ax.XDirection().XYZ()), y = d.Dot(ax.YDirection().XYZ()), z = d.Dot(ax.Direction().XYZ());
    const double       rho = std::hypot(x, y), R = c.Radius(), du = off(std::atan2(y, x), uv[0], uv[1]);
    const double       h = z - std::clamp(z, uv[2], uv[3]);
    return std::sqrt(std::max(0.0, rho * rho + R * R - 2 * rho * R * std::cos(du)) + h * h);
  }
  if (s.GetType() == GeomAbs_Cone)
  {
    const gp_Cone& c  = s.Cone();
    const gp_Ax3&  ax = c.Position();
    const double   sa = std::sin(c.SemiAngle()), ca = std::cos(c.SemiAngle()), R0 = c.RefRadius();
    if (!(R0 + uv[2] * sa >= 0) || !(R0 + uv[3] * sa >= 0))
      return -1;
    const gp_XYZ d = p - ax.Location().XYZ();
    const double x = d.Dot(ax.XDirection().XYZ()), y = d.Dot(ax.YDirection().XYZ()), z = d.Dot(ax.Direction().XYZ());
    const double rho = std::hypot(x, y), du = off(std::atan2(y, x), uv[0], uv[1]);
    const double a = rho * std::cos(du), b = rho * std::sin(du);
    // (The generator from v0 to v1 in the plane at that angle: (R0 + v sin, v cos), v its length along it.)
    const double v = std::clamp((a - R0) * sa + z * ca, uv[2], uv[3]);
    return std::hypot(b, std::hypot(a - (R0 + v * sa), z - v * ca));
  }
  if (s.GetType() == GeomAbs_Torus || s.GetType() == GeomAbs_Sphere)
  {
    // (A sphere: a torus of no major radius, its angle round the tube its latitude.)
    const bool    torus = s.GetType() == GeomAbs_Torus;
    const gp_Ax3  ax    = torus ? s.Torus().Position() : s.Sphere().Position();
    const double  R = torus ? s.Torus().MajorRadius() : 0.0, r = torus ? s.Torus().MinorRadius() : s.Sphere().Radius();
    if (!(R >= r) && torus)
      return -1;
    const gp_XYZ d = p - ax.Location().XYZ();
    const double x = d.Dot(ax.XDirection().XYZ()), y = d.Dot(ax.YDirection().XYZ()), z = d.Dot(ax.Direction().XYZ());
    const double rho = std::hypot(x, y), du = off(std::atan2(y, x), uv[0], uv[1]);
    const double a = rho * std::cos(du), b = rho * std::sin(du);
    double       in = 0;
    if (std::hypot(a - R, z) > 0 && off(std::atan2(z, a - R), uv[2], uv[3]) == 0)
      in = std::abs(std::hypot(a - R, z) - r);
    else
      in = std::min(std::hypot(a - R - r * std::cos(uv[2]), z - r * std::sin(uv[2])), std::hypot(a - R - r * std::cos(uv[3]), z - r * std::sin(uv[3])));
    return std::hypot(b, in);
  }
  return -1;
}

// Whether a triangle of `set` (its tree built) comes within sqrt(r2) of p (true when unsure).
bool mesh_within(BRepExtrema_TriangleSet& set, const BVH_Vec3d& p, double r2)
{
  const occ::handle<BVH_Tree<double, 3>>& tree = set.BVH();
  int                                     stack[128];
  int                                     top = 0;
  stack[top++]                                = 0;
  while (top > 0)
  {
    const int n = stack[--top];
    if (BVH_Tools<double, 3>::PointBoxSquareDistance(p, tree->MinPoint(n), tree->MaxPoint(n)) > r2)
      continue;
    if (!tree->IsOuter(n))
    {
      if (top + 2 > 128)
        return true;
      stack[top++] = tree->template Child<0>(n);
      stack[top++] = tree->template Child<1>(n);
      continue;
    }
    for (int t = tree->BegPrimitive(n); t <= tree->EndPrimitive(n); ++t)
    {
      BVH_Vec3d a, b, c;
      set.GetVertices(t, a, b, c);
      if (BVH_Tools<double, 3>::PointTriangleSquareDistance(p, a, b, c) <= r2)
        return true;
    }
  }
  return false;
}

// Box-overlapping pairs of a shape's sub-shapes, less those whose two shapes are both in `old`, and the edge / face
// pairs of `by_distance` found clearly apart (past `apart`, by their distance): an edge of a kept face against that
// face's own offset, the wall away all along it (c2-impeller-loft's Shell Gehäuse: a 120 mm edge 3 mm from the inner
// wall its whole length took OCCT's edge / face intersection 3.7 s to find nothing, the distance 50 ms; other pairs'
// distances cost more than their intersections, c2-rings-loft's 253 B-spline edges against offset faces).
class NewPairsIteratorSI : public BOPDS_IteratorSI
{
public:
  NewPairsIteratorSI(const occ::handle<NCollection_BaseAllocator>& a, const ShapeIMap& old, double apart, const EdgeFace& by_distance, bool serial)
      : BOPDS_IteratorSI(a), old_(old), apart_(apart), by_distance_(by_distance), serial_(serial)
  {
  }

protected:
  void Intersect(const occ::handle<IntTools_Context>& ctx, const bool obb, const double fuzzy) override
  {
    BOPDS_IteratorSI::Intersect(ctx, obb, fuzzy);
    std::vector<char> is_old((size_t)myDS->NbSourceShapes());
    for (int i = 0; i < myDS->NbSourceShapes(); ++i)
      is_old[(size_t)i] = old_.Contains(myDS->Shape(i));
    for (int k = 0; k < myLists.Length(); ++k)
    {
      NCollection_DynamicArray<BOPDS_Pair> kept;
      for (const BOPDS_Pair& p : myLists(k))
      {
        int n1, n2;
        p.Indices(n1, n2);
        if (!is_old[(size_t)n1] || !is_old[(size_t)n2])
          kept.Append(p);
      }
      myLists(k) = std::move(kept);
    }
    drop_far_pairs();
    drop_clear_offset_pairs();
    // (Each edge / face pair's distance on all threads; a pair kept unless it was found clearly apart.)
    struct EF
    {
      int  list, at;
      bool apart = false;
    };
    std::vector<EF> efs;
    for (int k = 0; k < myLists.Length(); ++k)
      for (int i = 0; i < myLists(k).Length(); ++i)
      {
        int n1, n2;
        myLists(k)(i).Indices(n1, n2);
        const TopAbs_ShapeEnum t1 = myDS->ShapeInfo(n1).ShapeType(), t2 = myDS->ShapeInfo(n2).ShapeType();
        if (!((t1 == TopAbs_EDGE && t2 == TopAbs_FACE) || (t1 == TopAbs_FACE && t2 == TopAbs_EDGE)))
          continue;
        const TopoDS_Shape& e = t1 == TopAbs_EDGE ? myDS->Shape(n1) : myDS->Shape(n2);
        const TopoDS_Shape& f = t1 == TopAbs_EDGE ? myDS->Shape(n2) : myDS->Shape(n1);
        if (by_distance_.count({e.TShape().get(), f.TShape().get()}) != 0)
          efs.push_back({k, i});
      }
    if (efs.empty() || !(apart_ > 0))
      return;
    OSD_Parallel::For(0, static_cast<int>(efs.size()), [&](int j) {
      if (noshape_should_break() != 0)
        return;
      int n1, n2;
      myLists(efs[(size_t)j].list)(efs[(size_t)j].at).Indices(n1, n2);
      const TopoDS_Shape& a = myDS->Shape(n1);
      const TopoDS_Shape& b = myDS->Shape(n2);
      const TopoDS_Shape& e = a.ShapeType() == TopAbs_EDGE ? a : b;
      const TopoDS_Shape& f = a.ShapeType() == TopAbs_EDGE ? b : a;
      if (BRep_Tool::Degenerated(TopoDS::Edge(e)))
        return;
      // (Touching at a vertex: never apart; its distance, nothing, can take long to find.)
      for (TopExp_Explorer v(e, TopAbs_VERTEX); v.More(); v.Next())
        for (TopExp_Explorer w(f, TopAbs_VERTEX); w.More(); w.Next())
          if (v.Current().IsSame(w.Current()))
            return;
      try
      {
        BRepExtrema_DistShapeShape d(a, b);
        efs[(size_t)j].apart = d.IsDone() && d.NbSolution() > 0 && d.Value() > apart_;
      }
      catch (const Standard_Failure&)
      {
        efs[(size_t)j].apart = false;
      }
    }, serial_);
    std::vector<std::vector<char>> drop((size_t)myLists.Length());
    for (int k = 0; k < myLists.Length(); ++k)
      drop[(size_t)k].assign((size_t)myLists(k).Length(), 0);
    for (const EF& x : efs)
      drop[(size_t)x.list][(size_t)x.at] = x.apart;
    remove(drop);
  }

private:
  // Edge / face pairs where the face isn't a plane and they share a vertex (an offset edge ending on its neighbour's
  // offset): the edge walked from that vertex, its foot on the offset found in the face's own parameters
  // (Gauss-Newton, each from the last, the first the vertex's own place on the face), the signed distance watched;
  // apart when, inside the face's bounds and past two steps from the vertex, it stays beyond half a step (a tenth of
  // the wall) and never changes sign. Else OCCT's check as before (c2-rings-loft's Shell 1: 164 such pairs, 350 ms of
  // OCCT's edge / face intersections on one thread, one 73 ms; c2-bottle-split's Shell 1: a rim's arcs ending on its
  // rounds, a quarter of the Shell).
  void drop_clear_offset_pairs()
  {
    if (!(apart_ > 0))
      return;
    struct Pair
    {
      int  list, at;
      bool clear = false;
    };
    std::vector<Pair> ps;
    for (int k = 0; k < myLists.Length(); ++k)
      for (int i = 0; i < myLists(k).Length(); ++i)
      {
        int n1, n2;
        myLists(k)(i).Indices(n1, n2);
        const TopAbs_ShapeEnum t1 = myDS->ShapeInfo(n1).ShapeType(), t2 = myDS->ShapeInfo(n2).ShapeType();
        if (!((t1 == TopAbs_EDGE && t2 == TopAbs_FACE) || (t1 == TopAbs_FACE && t2 == TopAbs_EDGE)))
          continue;
        const TopoDS_Face&              f = TopoDS::Face(t1 == TopAbs_FACE ? myDS->Shape(n1) : myDS->Shape(n2));
        TopLoc_Location                 l;
        const occ::handle<Geom_Surface> g = BRep_Tool::Surface(f, l);
        if (g.IsNull() || !l.IsIdentity() || GeomAdaptor_Surface(g).GetType() == GeomAbs_Plane)
          continue;
        ps.push_back({k, i});
      }
    if (ps.empty())
      return;
    // (Each face's classifier made once: made for every pair it was most of the check. One thread a face: a
    // classifier's sequences cache their last node on every read, and two threads reading one tore it, rings-loft's
    // Shell 1 crashing.)
    NCollection_DataMap<const void*, int> face_at;
    std::vector<TopoDS_Face>              fs;
    std::vector<std::vector<size_t>>      of_face;
    for (size_t j = 0; j < ps.size(); ++j)
    {
      int n1, n2;
      myLists(ps[j].list)(ps[j].at).Indices(n1, n2);
      const TopoDS_Shape& f = myDS->ShapeInfo(n1).ShapeType() == TopAbs_FACE ? myDS->Shape(n1) : myDS->Shape(n2);
      if (!face_at.IsBound(f.TShape().get()))
      {
        face_at.Bind(f.TShape().get(), static_cast<int>(fs.size()));
        fs.push_back(TopoDS::Face(f.Oriented(TopAbs_FORWARD)));
        of_face.emplace_back();
      }
      of_face[(size_t)face_at.Find(f.TShape().get())].push_back(j);
    }
    OSD_Parallel::For(0, static_cast<int>(fs.size()), [&](int i) {
      std::unique_ptr<BRepTopAdaptor_FClass2d> c;
      try
      {
        c = std::make_unique<BRepTopAdaptor_FClass2d>(fs[(size_t)i], BRep_Tool::Tolerance(fs[(size_t)i]));
      }
      catch (const Standard_Failure&)
      {
        return;
      }
      for (const size_t j : of_face[(size_t)i])
      {
        if (noshape_should_break() != 0)
          return;
        int n1, n2;
        myLists(ps[j].list)(ps[j].at).Indices(n1, n2);
        const TopoDS_Shape& a = myDS->Shape(n1);
        const TopoDS_Shape& b = myDS->Shape(n2);
        const TopoDS_Shape& f = a.ShapeType() == TopAbs_EDGE ? b : a;
        try
        {
          ps[j].clear = edge_clear_of_offset(TopoDS::Edge(a.ShapeType() == TopAbs_EDGE ? a : b), TopoDS::Face(f), *c, apart_);
        }
        catch (const Standard_Failure&)
        {
          ps[j].clear = false;
        }
      }
    }, serial_);
    std::vector<std::vector<char>> drop((size_t)myLists.Length());
    for (int k = 0; k < myLists.Length(); ++k)
      drop[(size_t)k].assign((size_t)myLists(k).Length(), 0);
    for (const Pair& p : ps)
      drop[(size_t)p.list][(size_t)p.at] = p.clear;
    remove(drop);
  }

  static bool edge_clear_of_offset(const TopoDS_Edge& e, const TopoDS_Face& face, const BRepTopAdaptor_FClass2d& cls, double step)
  {
    if (BRep_Tool::Degenerated(e))
      return false;
    const TopoDS_Face                     f   = TopoDS::Face(face.Oriented(TopAbs_FORWARD));
    const occ::handle<Geom_Surface>       g   = BRep_Tool::Surface(f);
    const occ::handle<Geom_OffsetSurface> off = occ::down_cast<Geom_OffsetSurface>(g);
    const occ::handle<Geom_Surface>       base = off.IsNull() ? g : off->BasisSurface();
    const double                          d    = off.IsNull() ? 0.0 : off->Offset();
    TopoDS_Vertex                         v0, v1;
    TopExp::Vertices(e, v0, v1);
    auto on_face = [&](const TopoDS_Vertex& v) {
      for (TopExp_Explorer w(f, TopAbs_VERTEX); w.More(); w.Next())
        if (w.Current().IsSame(v))
          return true;
      return false;
    };
    const bool at0 = !v0.IsNull() && on_face(v0), at1 = !v1.IsNull() && on_face(v1);
    if (!at0 && !at1)
      return false;
    const TopoDS_Vertex& from = at0 ? v0 : v1;
    gp_Pnt2d             uv   = BRep_Tool::Parameters(from, f);
    // The offset's point and its first derivatives at (u, v): base + d n, n the natural normal.
    auto at = [&](const gp_Pnt2d& q, gp_XYZ& P, gp_XYZ& Pu, gp_XYZ& Pv, gp_XYZ& n) {
      gp_Pnt S;
      gp_Vec Su, Sv, Suu, Svv, Suv;
      base->D2(q.X(), q.Y(), S, Su, Sv, Suu, Svv, Suv);
      const gp_Vec N = Su.Crossed(Sv);
      const double m = N.Magnitude();
      if (m < 1e-300)
        return false;
      n               = N.XYZ() / m;
      const gp_XYZ Nu = (Suu.Crossed(Sv) + Su.Crossed(Suv)).XYZ(), Nv = (Suv.Crossed(Sv) + Su.Crossed(Svv)).XYZ();
      P               = S.XYZ() + n * d;
      Pu              = Su.XYZ() + (Nu - n * n.Dot(Nu)) * (d / m);
      Pv              = Sv.XYZ() + (Nv - n * n.Dot(Nv)) * (d / m);
      return true;
    };
    double U0, U1, V0, V1;
    base->Bounds(U0, U1, V0, V1);
    const bool uper = base->IsUPeriodic(), vper = base->IsVPeriodic();
    // (Gauss-Newton on |O(u, v) - X|: from the last foot; held at a bound the surface ends at, `past` then.)
    bool past = false;
    auto foot = [&](const gp_XYZ& X, gp_Pnt2d& q, double& s) {
      past = false;
      for (int it = 0; it < 40; ++it)
      {
        gp_XYZ P, Pu, Pv, n;
        if (!at(q, P, Pu, Pv, n))
          return false;
        const gp_XYZ dl = X - P;
        const double a = Pu.Dot(Pu), bb = Pu.Dot(Pv), c = Pv.Dot(Pv), det = a * c - bb * bb;
        if (std::abs(det) < 1e-300)
          return false;
        const double ru = Pu.Dot(dl), rv = Pv.Dot(dl);
        const double du = (c * ru - bb * rv) / det, dv = (a * rv - bb * ru) / det;
        q = gp_Pnt2d(q.X() + du, q.Y() + dv);
        if ((!uper && (q.X() < U0 || q.X() > U1)) || (!vper && (q.Y() < V0 || q.Y() > V1)))
        {
          q    = gp_Pnt2d(uper ? q.X() : std::clamp(q.X(), U0, U1), vper ? q.Y() : std::clamp(q.Y(), V0, V1));
          past = true;
          return true;
        }
        if (std::abs(du) * std::sqrt(a) + std::abs(dv) * std::sqrt(c) < 1e-4 * step)
        {
          if (!at(q, P, Pu, Pv, n))
            return false;
          s = (X - P).Dot(n);
          return true;
        }
      }
      return false;
    };
    const BRepAdaptor_Curve c(e);
    const double            t0 = c.FirstParameter(), t1 = c.LastParameter();
    const double            len = GCPnts_AbscissaPoint::Length(c);
    const int               n = std::min(4000, std::max(8, (int)std::ceil(len / step)));
    const gp_XYZ            v = BRep_Tool::Pnt(from).XYZ();
    int                     sign = 0;
    for (int k = 1; k <= n; ++k)
    {
      const double t = at0 ? t0 + (t1 - t0) * k / n : t1 - (t1 - t0) * k / n;
      const gp_XYZ X = c.Value(t).XYZ();
      double       sd = 0;
      if (!foot(X, uv, sd))
        return false;
      if (past || (X - v).Modulus() <= 2 * step)
        continue;
      // (Classified only where it would count: a point clear of the face on the side so far needs no place on it.)
      const int sg = sd > 0 ? 1 : -1;
      if (std::abs(sd) > 0.5 * step && (sign == 0 || sg == sign))
      {
        sign = sg;
        continue;
      }
      if (cls.Perform(uv) != TopAbs_IN)
        continue;
      if (std::abs(sd) <= 0.5 * step)
        return false;
      if (sign != 0 && sg != sign)
        return false;
      sign = sg;
    }
    return true;
  }

  // drop_far_edges over the faces. (A rule on the edge's faces' meshes before it, a face-to-face proximity, cost more
  // than it saved once the edges' own points are tested.)
  void drop_far_pairs()
  {
    if (!(apart_ > 0))
      return;
    NCollection_DataMap<const void*, int> face_at;
    std::vector<TopoDS_Face>              faces;
    for (int n = 0; n < myDS->NbSourceShapes(); ++n)
      if (myDS->ShapeInfo(n).ShapeType() == TopAbs_FACE)
      {
        face_at.Bind(myDS->Shape(n).TShape().get(), static_cast<int>(faces.size()));
        faces.push_back(TopoDS::Face(myDS->Shape(n)));
      }
    if (!faces.empty())
      drop_far_edges(face_at, faces);
  }

  // `faces`' copies meshed at a twentieth of the wall (the wall's thickness is ten times `apart_`); none where one
  // fails.
  std::vector<TopoDS_Face> meshed_copies(const std::vector<TopoDS_Face>& faces) const
  {
    BRep_Builder    bb;
    TopoDS_Compound copies;
    bb.MakeCompound(copies);
    for (const TopoDS_Face& f : faces)
      bb.Add(copies, BRepBuilderAPI_Copy(f, false, false).Shape());
    BRepMesh_IncrementalMesh(copies, 0.5 * apart_, false, 0.5, !serial_);
    std::vector<TopoDS_Face> meshed;
    for (TopoDS_Iterator it(copies); it.More(); it.Next())
    {
      TopLoc_Location l;
      if (BRep_Tool::Triangulation(TopoDS::Face(it.Value()), l).IsNull())
        return {};
      meshed.push_back(TopoDS::Face(it.Value()));
    }
    return meshed;
  }

  // The pairs marked in `drop` (by list and place) taken out.
  void remove(const std::vector<std::vector<char>>& drop)
  {
    for (int k = 0; k < myLists.Length(); ++k)
    {
      NCollection_DynamicArray<BOPDS_Pair> kept;
      for (int i = 0; i < myLists(k).Length(); ++i)
        if (!drop[(size_t)k][(size_t)i])
          kept.Append(myLists(k)(i));
      myLists(k) = std::move(kept);
    }
  }

  // Edge / face pairs left that don't touch, and vertex / face pairs: points along the edge a tenth of the wall apart
  // (the vertex's) against the face's mesh, apart when none comes within 3 tenths of it (c2-rings-loft's Shell 1: 703
  // of 867 such edges, OCCT's exact distance 7 ms each, and 726 vertices).
  void drop_far_edges(const NCollection_DataMap<const void*, int>& face_at, const std::vector<TopoDS_Face>& faces)
  {
    struct Left
    {
      int  list, at, shape, face;
      bool apart = false;
    };
    std::vector<Left>                     left;
    std::vector<TopoDS_Shape>             shapes;
    NCollection_DataMap<const void*, int> shape_at;
    std::vector<int>                      face_set(faces.size(), -1);
    std::vector<int>                      set_face;
    for (int k = 0; k < myLists.Length(); ++k)
      for (int i = 0; i < myLists(k).Length(); ++i)
      {
        int n1, n2;
        myLists(k)(i).Indices(n1, n2);
        const TopAbs_ShapeEnum t1 = myDS->ShapeInfo(n1).ShapeType(), t2 = myDS->ShapeInfo(n2).ShapeType();
        const TopAbs_ShapeEnum other = t1 == TopAbs_FACE ? t2 : t1;
        if ((t1 == TopAbs_FACE) == (t2 == TopAbs_FACE) || (other != TopAbs_EDGE && other != TopAbs_VERTEX))
          continue;
        const TopoDS_Shape& e  = t1 == TopAbs_FACE ? myDS->Shape(n2) : myDS->Shape(n1);
        const TopoDS_Shape& f  = t1 == TopAbs_FACE ? myDS->Shape(n1) : myDS->Shape(n2);
        const int*          fi = face_at.Seek(f.TShape().get());
        if (fi == nullptr || (e.ShapeType() == TopAbs_EDGE && BRep_Tool::Degenerated(TopoDS::Edge(e))))
          continue;
        bool touch = false;
        for (TopExp_Explorer v(e, TopAbs_VERTEX); v.More() && !touch; v.Next())
          for (TopExp_Explorer w(f, TopAbs_VERTEX); w.More() && !touch; w.Next())
            touch = v.Current().IsSame(w.Current());
        if (touch)
          continue;
        if (!shape_at.IsBound(e.TShape().get()))
        {
          shape_at.Bind(e.TShape().get(), static_cast<int>(shapes.size()));
          shapes.push_back(e);
        }
        if (face_set[(size_t)*fi] < 0)
        {
          face_set[(size_t)*fi] = static_cast<int>(set_face.size());
          set_face.push_back(*fi);
        }
        left.push_back({k, i, shape_at.Find(e.TShape().get()), face_set[(size_t)*fi]});
      }
    if (left.empty())
      return;
    // (Empty: not sampled, the pair kept.)
    const double                        step = apart_, defl = 0.5 * apart_;
    std::vector<std::vector<BVH_Vec3d>> points(shapes.size());
    OSD_Parallel::For(0, static_cast<int>(shapes.size()), [&](int j) {
      std::vector<BVH_Vec3d>& out = points[(size_t)j];
      if (shapes[(size_t)j].ShapeType() == TopAbs_VERTEX)
      {
        const gp_Pnt P = BRep_Tool::Pnt(TopoDS::Vertex(shapes[(size_t)j]));
        out.emplace_back(P.X(), P.Y(), P.Z());
        return;
      }
      try
      {
        const BRepAdaptor_Curve     c(TopoDS::Edge(shapes[(size_t)j]));
        GCPnts_TangentialDeflection td(c, 0.5, defl, 2);
        if (td.NbPoints() < 2)
          return;
        // (Each chord within the deflection of its piece of the edge, cut into steps.)
        for (int q = 1; q < td.NbPoints(); ++q)
        {
          const gp_XYZ a = td.Value(q).XYZ(), b = td.Value(q + 1).XYZ();
          const double n = std::ceil((b - a).Modulus() / step);
          if (!(n < 1e5))
          {
            out.clear();
            return;
          }
          for (int i = 0; i < (int)n; ++i)
          {
            const gp_XYZ P = a + (b - a) * (i / n);
            out.emplace_back(P.X(), P.Y(), P.Z());
          }
        }
        const gp_Pnt last = td.Value(td.NbPoints());
        out.emplace_back(last.X(), last.Y(), last.Z());
      }
      catch (const Standard_Failure&)
      {
        out.clear();
      }
    }, serial_);
    // (A plane's, cylinder's, cone's, sphere's or torus's: first against its whole surface, exactly; apart when no point
    // comes within reach of it, no mesh needed.)
    std::vector<BRepAdaptor_Surface>   surface_of;
    std::vector<std::array<double, 4>> box_of;
    for (const int f : set_face)
    {
      surface_of.emplace_back(faces[(size_t)f], false);
      // (Read once here: a moved face's adaptor makes its moved surface on its first read, no lock, and the threads share it.)
      distance_from_surface(surface_of.back(), gp_XYZ());
      std::array<double, 4> b{};
      BRepTools::UVBounds(faces[(size_t)f], b[0], b[1], b[2], b[3]);
      box_of.push_back(b);
    }
    const double exact_reach = apart_ + 0.5 * step + defl;
    OSD_Parallel::For(0, static_cast<int>(left.size()), [&](int j) {
      Left&                         l   = left[(size_t)j];
      const std::vector<BVH_Vec3d>& pts = points[(size_t)l.shape];
      if (pts.empty())
        return;
      for (const BVH_Vec3d& p : pts)
      {
        const gp_XYZ P(p.x(), p.y(), p.z());
        const double d = distance_from_surface(surface_of[(size_t)l.face], P);
        // (Else from the part of it the face lies in: c2-bottle-split's Shell 1, its rounds' edges by the other rounds
        // meshed at a twentieth of the wall, most of its check.)
        if (!(d > exact_reach) && !(distance_from_patch(surface_of[(size_t)l.face], box_of[(size_t)l.face].data(), P) > exact_reach))
          return;
      }
      l.apart = true;
    }, serial_);
    // (A plane's pairs still open by their exact distance, past `apart_` as by_distance's: meshing the plane at a
    // twentieth of the wall cost more, c2-bottle-split's Shell 1: its rim's edges in its bottom's and top's planes, a
    // fifth of the Shell.)
    OSD_Parallel::For(0, static_cast<int>(left.size()), [&](int j) {
      Left& l = left[(size_t)j];
      if (l.apart || surface_of[(size_t)l.face].GetType() != GeomAbs_Plane || noshape_should_break() != 0)
        return;
      try
      {
        BRepExtrema_DistShapeShape d(shapes[(size_t)l.shape], faces[(size_t)set_face[(size_t)l.face]]);
        l.apart = d.IsDone() && d.NbSolution() > 0 && d.Value() > apart_;
      }
      catch (const Standard_Failure&)
      {
      }
    }, serial_);
    // (Only the faces of the pairs still open meshed.)
    std::vector<char> needed(set_face.size(), 0);
    for (const Left& l : left)
      if (!l.apart)
        needed[(size_t)l.face] = 1;
    std::vector<TopoDS_Face> used;
    std::vector<int>         mesh_at(set_face.size(), -1);
    for (size_t f = 0; f < set_face.size(); ++f)
      if (needed[f])
      {
        mesh_at[f] = static_cast<int>(used.size());
        used.push_back(faces[(size_t)set_face[f]]);
      }
    std::vector<occ::handle<BRepExtrema_TriangleSet>> sets(set_face.size());
    const std::vector<TopoDS_Face>                    meshed = used.empty() ? std::vector<TopoDS_Face>() : meshed_copies(used);
    if (!used.empty() && meshed.empty())
      return;
    OSD_Parallel::For(0, static_cast<int>(set_face.size()), [&](int j) {
      if (mesh_at[(size_t)j] >= 0)
        sets[(size_t)j] = triangle_set(meshed[(size_t)mesh_at[(size_t)j]]);
    }, serial_);
    // (A point stands for its chord within half a step, the chord for the edge within its deflection; the mesh lies
    // within its own, half a tenth, of the face: taken twice.)
    const double r2 = std::pow(apart_ + 0.5 * step + defl + 2 * 0.5 * apart_, 2);
    OSD_Parallel::For(0, static_cast<int>(left.size()), [&](int j) {
      Left&                                       l   = left[(size_t)j];
      const occ::handle<BRepExtrema_TriangleSet>& set = sets[(size_t)l.face];
      const std::vector<BVH_Vec3d>&               pts = points[(size_t)l.shape];
      if (l.apart || set.IsNull() || pts.empty())
        return;
      for (const BVH_Vec3d& p : pts)
        if (mesh_within(*set, p, r2))
          return;
      l.apart = true;
    }, serial_);
    std::vector<std::vector<char>> drop((size_t)myLists.Length());
    for (int k = 0; k < myLists.Length(); ++k)
      drop[(size_t)k].assign((size_t)myLists(k).Length(), 0);
    for (const Left& l : left)
      drop[(size_t)l.list][(size_t)l.at] = l.apart;
    remove(drop);
  }

  const ShapeIMap& old_;
  double           apart_;
  const EdgeFace&  by_distance_;
  bool             serial_;
};

// OCCT's self-interference check of a shape, over the pairs where a shape not in `old` takes part.
class NewPairsCheckerSI : public BOPAlgo_CheckerSI
{
public:
  NewPairsCheckerSI(const ShapeIMap& old, double apart, const EdgeFace& by_distance) : old_(old), apart_(apart), by_distance_(by_distance) {}

protected:
  void Init(const Message_ProgressRange&) override
  {
    Clear();
    myDS = new BOPDS_DS(myAllocator);
    myDS->SetArguments(myArguments);
    myDS->Init(myFuzzyValue);
    myContext = new IntTools_Context;
    // (Planes, cylinders, cones, spheres and tori only, not many: one thread. Their pairs are quick, and a loaded
    // machine's pool took longer to wake than the work: cf-lighten's hollows 20-180 ms -> 4-7 ms.)
    bool serial = myDS->NbSourceShapes() < 2000;
    for (int i = 0; serial && i < myDS->NbSourceShapes(); ++i)
      if (myDS->ShapeInfo(i).ShapeType() == TopAbs_FACE)
      {
        const GeomAbs_SurfaceType k = BRepAdaptor_Surface(TopoDS::Face(myDS->Shape(i)), false).GetType();
        serial = k == GeomAbs_Plane || k == GeomAbs_Cylinder || k == GeomAbs_Cone || k == GeomAbs_Sphere || k == GeomAbs_Torus;
      }
    myRunParallel = !serial;
    auto* it      = new NewPairsIteratorSI(myAllocator, old_, apart_, by_distance_, serial);
    it->SetDS(myDS);
    it->Prepare(myContext, myUseOBB, myFuzzyValue);
    it->UpdateByLevelOfCheck(myLevelOfCheck);
    myIterator = it;
  }

private:
  const ShapeIMap& old_;
  double           apart_;
  const EdgeFace&  by_distance_;
};

// A surface's analysis, kept for the next edge on it (per thread): its bound isolines and point grid, made anew for
// every edge, were a quarter of c2-impeller-loft's Shell of two offset faces.
static occ::handle<ShapeAnalysis_Surface> surface_analysis(const occ::handle<Geom_Surface>& s)
{
  thread_local std::vector<std::pair<occ::handle<Geom_Surface>, occ::handle<ShapeAnalysis_Surface>>> kept;
  for (size_t i = 0; i < kept.size(); ++i)
    if (kept[i].first == s)
    {
      std::rotate(kept.begin(), kept.begin() + static_cast<long>(i), kept.begin() + static_cast<long>(i) + 1);
      return kept.front().second;
    }
  const occ::handle<ShapeAnalysis_Surface> a = new ShapeAnalysis_Surface(s);
  kept.insert(kept.begin(), {s, a});
  if (kept.size() > 8)
    kept.pop_back();
  return a;
}

// `R` (a rim on a plane beside another removed face: one loop of its own edges, the offsets' and the pieces between) split
// where the loop crosses itself, in `shell`: the crossed edges in pieces, `R` into one face for each simple loop left, one
// that runs the other way (past a kept face met concavely) facing the other way. False where it can't (`shell` as it was).
bool split_looped_rim(TopoDS_Shell& shell, const TopoDS_Face& R, const HHist& h, double tol)
{
  auto fail = [](const char* why) {
    if (std::getenv("NOSHAPE_SHELL_DEBUG"))
      std::fprintf(stderr, "quadrics: a rim's loop not split: %s\n", why);
    return false;
  };
  const TopoDS_Face Rf = TopoDS::Face(R.Oriented(TopAbs_FORWARD));
  TopoDS_Iterator   wires(Rf);
  if (!wires.More())
    return fail("no loop");
  std::vector<TopoDS_Edge> es;
  for (TopoDS_Iterator x(wires.Value()); x.More(); x.Next())
    es.push_back(TopoDS::Edge(x.Value()));
  wires.Next();
  if (wires.More())
    return fail("more than one loop");
  // (A reversed loop gives its edges last to first.)
  if (es.size() > 1 && !TopExp::LastVertex(es[0], true).IsSame(TopExp::FirstVertex(es[1], true)))
    std::reverse(es.begin(), es.end());
  struct Cut
  {
    double        t;
    TopoDS_Vertex v;
  };
  std::vector<std::vector<Cut>> cuts(es.size());
  BRep_Builder                  bld;
  for (size_t i = 0; i < es.size(); ++i)
    for (size_t j = i + 1; j < es.size(); ++j)
    {
      double                          a0, a1, b0, b1, f3, l3;
      const occ::handle<Geom2d_Curve> ca = BRep_Tool::CurveOnSurface(es[i], Rf, a0, a1), cb = BRep_Tool::CurveOnSurface(es[j], Rf, b0, b1);
      const occ::handle<Geom_Curve>   c3 = BRep_Tool::Curve(es[i], f3, l3);
      if (ca.IsNull() || cb.IsNull() || c3.IsNull())
        return fail("an edge without its curve");
      Geom2dAPI_InterCurveCurve ic(new Geom2d_TrimmedCurve(ca, a0, a1), new Geom2d_TrimmedCurve(cb, b0, b1), tol);
      if (ic.NbSegments() > 0)
        return fail("edges along each other");
      for (int k = 1; k <= ic.NbPoints(); ++k)
      {
        const IntRes2d_IntersectionPoint& ip = ic.Intersector().Point(k);
        const gp_Pnt                      P  = c3->Value(ip.ParamOnFirst());
        // (Through an end of either: right at a corner they share, anywhere else the loop only touches itself.)
        bool at_end = false, shared = false;
        for (TopExp_Explorer v(es[i], TopAbs_VERTEX); v.More(); v.Next())
          for (TopExp_Explorer w(es[j], TopAbs_VERTEX); w.More(); w.Next())
          {
            const bool on_v = BRep_Tool::Pnt(TopoDS::Vertex(v.Current())).Distance(P) <= 10 * tol;
            const bool on_w = BRep_Tool::Pnt(TopoDS::Vertex(w.Current())).Distance(P) <= 10 * tol;
            at_end = at_end || on_v || on_w;
            shared = shared || (on_v && v.Current().IsSame(w.Current()));
          }
        if (shared)
          continue;
        if (at_end)
          return fail("it touches itself at a corner");
        TopoDS_Vertex v;
        bld.MakeVertex(v, P, std::max({tol, BRep_Tool::Tolerance(es[i]), BRep_Tool::Tolerance(es[j])}));
        cuts[i].push_back({ip.ParamOnFirst(), v});
        cuts[j].push_back({ip.ParamOnSecond(), v});
      }
    }
  // The loop's pieces in its order.
  const occ::handle<BRepTools_ReShape> rs = new BRepTools_ReShape();
  std::vector<TopoDS_Edge>             seq;
  for (size_t i = 0; i < es.size(); ++i)
  {
    if (cuts[i].empty())
    {
      seq.push_back(es[i]);
      continue;
    }
    const TopoDS_Edge ef = TopoDS::Edge(es[i].Oriented(TopAbs_FORWARD));
    std::sort(cuts[i].begin(), cuts[i].end(), [](const Cut& x, const Cut& y) { return x.t < y.t; });
    double        f, l;
    TopoDS_Vertex v0, v1;
    BRep_Tool::Range(ef, f, l);
    TopExp::Vertices(ef, v0, v1);
    cuts[i].push_back({l, v1});
    std::vector<TopoDS_Edge> own;
    TopoDS_Compound          c;
    bld.MakeCompound(c);
    double        p  = f;
    TopoDS_Vertex vp = v0;
    for (const Cut& q : cuts[i])
    {
      if (!(q.t > p))
        return fail("two crossings at one point");
      TopoDS_Edge piece = TopoDS::Edge(ef.EmptyCopied());
      bld.Add(piece, vp.Oriented(TopAbs_FORWARD));
      bld.Add(piece, q.v.Oriented(TopAbs_REVERSED));
      bld.Range(piece, p, q.t);
      bld.UpdateVertex(vp, p, piece, BRep_Tool::Tolerance(vp));
      bld.UpdateVertex(q.v, q.t, piece, BRep_Tool::Tolerance(q.v));
      bld.Add(c, piece);
      own.push_back(TopoDS::Edge(piece.Oriented(es[i].Orientation())));
      p  = q.t;
      vp = q.v;
    }
    if (es[i].Orientation() == TopAbs_REVERSED)
      std::reverse(own.begin(), own.end());
    seq.insert(seq.end(), own.begin(), own.end());
    rs->Replace(ef, c);
  }
  // Its simple loops: back at a vertex already passed, the edges since then are one.
  std::vector<std::vector<TopoDS_Edge>> loops;
  std::vector<TopoDS_Edge>              path;
  for (const TopoDS_Edge& e : seq)
  {
    if (!path.empty() && !TopExp::LastVertex(path.back(), true).IsSame(TopExp::FirstVertex(e, true)))
      return fail("its edges aren't in order");
    path.push_back(e);
    const TopoDS_Vertex end = TopExp::LastVertex(e, true);
    for (size_t k = path.size(); k-- > 0;)
      if (TopExp::FirstVertex(path[k], true).IsSame(end))
      {
        loops.emplace_back(path.begin() + (std::ptrdiff_t)k, path.end());
        path.resize(k);
        break;
      }
  }
  if (!path.empty())
    return fail("it doesn't close");
  TopLoc_Location                 loc;
  const occ::handle<Geom_Surface> surf = BRep_Tool::Surface(Rf, loc);
  TopoDS_Compound                 fc;
  bld.MakeCompound(fc);
  std::vector<TopoDS_Face> made;
  std::vector<gp_Pnt2d>    on;
  bool                     turned = false;
  for (const std::vector<TopoDS_Edge>& lp : loops)
  {
    double      area = 0.0;
    gp_Pnt2d    first, last;
    bool        any = false;
    TopoDS_Wire w;
    bld.MakeWire(w);
    for (const TopoDS_Edge& e : lp)
    {
      bld.Add(w, e);
      double                          c0, c1;
      const occ::handle<Geom2d_Curve> c = BRep_Tool::CurveOnSurface(e, Rf, c0, c1);
      if (c.IsNull())
        return fail("a piece without its curve");
      const bool rev = e.Orientation() == TopAbs_REVERSED;
      for (int k = 0; k <= 32; ++k)
      {
        const gp_Pnt2d q = c->Value(rev ? c1 + (c0 - c1) * k / 32 : c0 + (c1 - c0) * k / 32);
        if (any)
          area += 0.5 * (last.X() * q.Y() - q.X() * last.Y());
        else
          first = q;
        any  = true;
        last = q;
      }
      if (on.size() < made.size() + 1)
        on.push_back(c->Value(0.5 * (c0 + c1)));
    }
    area += 0.5 * (last.X() * first.Y() - first.X() * last.Y());
    if (std::abs(area) <= tol * tol)
      return fail("a loop without an area");
    w.Closed(true);
    TopoDS_Face f;
    bld.MakeFace(f, surf, loc, BRep_Tool::Tolerance(Rf));
    bld.Add(f, area > 0 ? TopoDS_Shape(w) : w.Reversed());
    turned = turned || area < 0;
    made.push_back(f);
    bld.Add(fc, f.Oriented(area > 0 ? R.Orientation() : TopAbs::Reverse(R.Orientation())));
  }
  if (loops.size() == 1 && !turned)
    return true;
  for (size_t i = 0; i < made.size(); ++i)
    for (size_t j = 0; j < made.size(); ++j)
      if (i != j && BRepClass_FaceClassifier(made[i], on[j], tol).State() == TopAbs_IN)
        return fail("one loop inside another");
  rs->Replace(R, fc);
  const TopoDS_Shape ns = rs->Apply(shell);
  if (ns.IsNull() || ns.ShapeType() != TopAbs_SHELL)
    return fail("the rim's shell not a shell");
  shell = TopoDS::Shell(ns);
  h->Merge(rs->History());
  return true;
}

// `R` (a rim on a plane: the removed face's own loop, of `edges`, and the offset loop) split where its loops cross, in
// `shell`: the crossed edges in pieces (in every face of `shell`), `R` into the pieces of its face outside the offset
// loop (as `R`) and of the offset loop outside its face (facing the other way); `outward` the loops the other way round.
// False where it can't (`shell` as it was); true also where they don't cross.
bool split_crossed_rim(TopoDS_Shell& shell, const TopoDS_Face& R, const ShapeIMap& edges, const HHist& h, bool outward, double tol)
{
  auto fail = [](const char* why) {
    if (std::getenv("NOSHAPE_SHELL_DEBUG"))
      std::fprintf(stderr, "quadrics: a rim's crossing loops not split: %s\n", why);
    return false;
  };
  const TopoDS_Face Rf = TopoDS::Face(R.Oriented(TopAbs_FORWARD));
  TopoDS_Wire       wo, wi;
  for (TopoDS_Iterator w(Rf); w.More(); w.Next())
  {
    TopoDS_Iterator x(w.Value());
    if (!x.More())
      return fail("an empty loop");
    (edges.Contains(x.Value()) != outward ? wo : wi) = TopoDS::Wire(w.Value());
  }
  if (wo.IsNull() || wi.IsNull())
    return true;
  std::vector<TopoDS_Edge> eo, ei;
  for (TopExp_Explorer x(wo, TopAbs_EDGE); x.More(); x.Next())
    eo.push_back(TopoDS::Edge(x.Current()));
  for (TopExp_Explorer x(wi, TopAbs_EDGE); x.More(); x.Next())
    ei.push_back(TopoDS::Edge(x.Current()));
  // The crossings: each edge's cuts (parameter, vertex), one vertex shared by both edges through it. (Only edges whose
  // boxes meet: a rim of many edges.)
  NCollection_DataMap<TopoDS_Shape, std::vector<std::pair<double, TopoDS_Vertex>>, TopTools_ShapeMapHasher> cuts;
  BRep_Builder bld;
  auto boxes = [&](const std::vector<TopoDS_Edge>& es) {
    std::vector<Bnd_Box> bs(es.size());
    for (size_t k = 0; k < es.size(); ++k)
    {
      BRepBndLib::Add(es[k], bs[k]);
      bs[k].Enlarge(10 * tol);
    }
    return bs;
  };
  const std::vector<Bnd_Box> bo = boxes(eo), bi = boxes(ei);
  struct Overlap
  {
    TopoDS_Edge a, b;   // the own loop's edge, the offset loop's
    double      ra[2], rb[2];
  };
  std::vector<Overlap> overlaps;
  for (size_t ka = 0; ka < eo.size(); ++ka)
    for (size_t kb = 0; kb < ei.size(); ++kb)
    {
      if (bo[ka].IsOut(bi[kb]))
        continue;
      const TopoDS_Edge &a = eo[ka], &b = ei[kb];
      double             a0, a1, b0, b1;
      const occ::handle<Geom2d_Curve> ca = BRep_Tool::CurveOnSurface(a, Rf, a0, a1), cb = BRep_Tool::CurveOnSurface(b, Rf, b0, b1);
      if (ca.IsNull() || cb.IsNull())
        return fail("an edge without its curve on the rim");
      Geom2dAPI_InterCurveCurve ic(new Geom2d_TrimmedCurve(ca, a0, a1), new Geom2d_TrimmedCurve(cb, b0, b1), tol);
      // (Along a stretch: both cut at its ends, at an end's own vertex where it has one; the stretch leaves the rim, the
      // own loop's piece in the offset loop's place: 2ada's round as deep as the wall under the opening, its offset
      // vanishing on the wall's.)
      for (int k = 1; k <= ic.NbSegments(); ++k)
      {
        const IntRes2d_IntersectionSegment& sg = ic.Intersector().Segment(k);
        if (!sg.HasFirstPoint() || !sg.HasLastPoint())
          return fail("loops overlapping without ends");
        double                        f3, l3;
        const occ::handle<Geom_Curve> c3a = BRep_Tool::Curve(a, f3, l3);
        if (c3a.IsNull())
          return fail("an edge without its curve");
        Overlap o{a, b, {sg.FirstPoint().ParamOnFirst(), sg.LastPoint().ParamOnFirst()}, {sg.FirstPoint().ParamOnSecond(), sg.LastPoint().ParamOnSecond()}};
        for (int j = 0; j < 2; ++j)
        {
          const gp_Pnt  P = c3a->Value(o.ra[j]);
          TopoDS_Vertex vx;
          bool          own_a = false, own_b = false;
          for (const auto& [e, own] : {std::pair<const TopoDS_Edge&, bool*>{b, &own_b}, std::pair<const TopoDS_Edge&, bool*>{a, &own_a}})
            for (TopExp_Explorer v(e, TopAbs_VERTEX); v.More() && vx.IsNull(); v.Next())
              if (BRep_Tool::Pnt(TopoDS::Vertex(v.Current())).Distance(P) <= 10 * tol)
              {
                vx   = TopoDS::Vertex(v.Current());
                *own = true;
              }
          if (vx.IsNull())
            bld.MakeVertex(vx, P, std::max({tol, BRep_Tool::Tolerance(a), BRep_Tool::Tolerance(b)}));
          for (const auto& [e, pe, own] : {std::tuple{a, o.ra[j], own_a}, std::tuple{b, o.rb[j], own_b}})
          {
            if (own)
              continue;
            if (!cuts.IsBound(e))
              cuts.Bind(e, {});
            cuts.ChangeFind(e).push_back({pe, vx});
          }
        }
        overlaps.push_back(o);
      }
      for (int k = 1; k <= ic.NbPoints(); ++k)
      {
        const IntRes2d_IntersectionPoint& ip = ic.Intersector().Point(k);
        const double                      pa = ip.ParamOnFirst(), pb = ip.ParamOnSecond();
        double                            f3, l3;
        const occ::handle<Geom_Curve>     c3a = BRep_Tool::Curve(a, f3, l3), c3b = BRep_Tool::Curve(b, f3, l3);
        if (c3a.IsNull() || c3b.IsNull())
          return fail("an edge without its curve");
        const gp_Pnt P = c3a->Value(pa);
        // (Through an end of either: a corner the loops share or touch at, not a crossing.)
        bool at_end = false;
        for (const TopoDS_Edge& e : {a, b})
          for (TopExp_Explorer v(e, TopAbs_VERTEX); v.More(); v.Next())
            at_end = at_end || BRep_Tool::Pnt(TopoDS::Vertex(v.Current())).Distance(P) <= 10 * tol;
        if (at_end)
          continue;
        TopoDS_Vertex vx;
        bld.MakeVertex(vx, gp_Pnt((P.XYZ() + c3b->Value(pb).XYZ()) / 2), std::max({tol, BRep_Tool::Tolerance(a), BRep_Tool::Tolerance(b)}));
        for (const auto& [e, p] : {std::pair{a, pa}, std::pair{b, pb}})
        {
          if (!cuts.IsBound(e))
            cuts.Bind(e, {});
          cuts.ChangeFind(e).push_back({p, vx});
        }
      }
    }
  if (cuts.IsEmpty() && overlaps.empty())
    return true;
  if (outward && !overlaps.empty())
    return fail("loops overlapping outward");
  // Each crossed edge in pieces along its own direction.
  NCollection_DataMap<TopoDS_Shape, std::vector<TopoDS_Edge>, TopTools_ShapeMapHasher> pieces;
  for (NCollection_DataMap<TopoDS_Shape, std::vector<std::pair<double, TopoDS_Vertex>>, TopTools_ShapeMapHasher>::Iterator it(cuts); it.More(); it.Next())
  {
    const TopoDS_Edge ef = TopoDS::Edge(it.Key().Oriented(TopAbs_FORWARD));
    auto              cs = it.Value();
    std::sort(cs.begin(), cs.end(), [](const auto& x, const auto& y) { return x.first < y.first; });
    double        f, l;
    TopoDS_Vertex v0, v1;
    BRep_Tool::Range(ef, f, l);
    TopExp::Vertices(ef, v0, v1);
    std::vector<TopoDS_Edge> out;
    double                   p  = f;
    TopoDS_Vertex            vp = v0;
    for (size_t k = 0; k <= cs.size(); ++k)
    {
      const double        q  = k < cs.size() ? cs[k].first : l;
      const TopoDS_Vertex vq = k < cs.size() ? cs[k].second : v1;
      if (!(q > p))
        return fail("two crossings at one point");
      TopoDS_Edge piece = TopoDS::Edge(ef.EmptyCopied());
      bld.Add(piece, vp.Oriented(TopAbs_FORWARD));
      bld.Add(piece, vq.Oriented(TopAbs_REVERSED));
      bld.Range(piece, p, q);
      bld.UpdateVertex(vp, p, piece, BRep_Tool::Tolerance(vp));
      bld.UpdateVertex(vq, q, piece, BRep_Tool::Tolerance(vq));
      out.push_back(piece);
      p  = q;
      vp = vq;
    }
    pieces.Bind(ef, out);
  }
  // Each loop's region, to sort the pieces by.
  TopLoc_Location                 loc;
  const occ::handle<Geom_Surface> surf = BRep_Tool::Surface(Rf, loc);
  auto                            region = [&](const TopoDS_Wire& w) {
    TopoDS_Face f;
    bld.MakeFace(f, surf, loc, BRep_Tool::Tolerance(Rf));
    bld.Add(f, w);
    return f;
  };
  const TopoDS_Face in_o = region(wo), in_i = region(TopoDS::Wire(wi.Reversed()));
  auto inside = [&](const TopoDS_Edge& e, const TopoDS_Face& f) {
    double                          c0, c1;
    const occ::handle<Geom2d_Curve> c = BRep_Tool::CurveOnSurface(e, Rf, c0, c1);
    BRepClass_FaceClassifier        fc(f, c->Value(0.5 * (c0 + c1)), tol);
    return fc.State() == TopAbs_IN;
  };
  // An overlap's pieces: the own loop's in the offset loop's place, in every face but R (planes: no curve on them to
  // make), neither in R.
  ShapeIMap shared;
  auto      piece_on = [&](const TopoDS_Edge& e, const double r[2]) {
    std::vector<TopoDS_Edge> ps = {TopoDS::Edge(e.Oriented(TopAbs_FORWARD))};
    if (const std::vector<TopoDS_Edge>* pp = pieces.Seek(e.Oriented(TopAbs_FORWARD)))
      ps = *pp;
    for (const TopoDS_Edge& q : ps)
    {
      double q0, q1;
      BRep_Tool::Range(q, q0, q1);
      const double m = 0.5 * (q0 + q1);
      if (m > std::min(r[0], r[1]) && m < std::max(r[0], r[1]))
        return q;
    }
    return TopoDS_Edge();
  };
  for (const Overlap& o : overlaps)
  {
    const TopoDS_Edge po = piece_on(o.a, o.ra), pi = piece_on(o.b, o.rb);
    if (po.IsNull() || pi.IsNull())
      return fail("an overlap's piece not found");
    for (TopExp_Explorer x(shell, TopAbs_FACE); x.More(); x.Next())
      if (!x.Current().IsSame(R))
        for (TopExp_Explorer y(x.Current(), TopAbs_EDGE); y.More(); y.Next())
          if (y.Current().IsSame(o.b) && BRepAdaptor_Surface(TopoDS::Face(x.Current())).GetType() != GeomAbs_Plane)
            return fail("an overlap on a curved face");
    double  pa0, pa1, pb0, pb1;
    gp_Pnt  qa, qb;
    gp_Vec  ta, tb;
    BRep_Tool::Range(po, pa0, pa1);
    BRep_Tool::Range(pi, pb0, pb1);
    BRepAdaptor_Curve(po).D1(0.5 * (pa0 + pa1), qa, ta);
    BRepAdaptor_Curve(pi).D1(0.5 * (pb0 + pb1), qb, tb);
    if (qa.Distance(qb) > 10 * tol + BRep_Tool::Tolerance(o.a) + BRep_Tool::Tolerance(o.b))
      return fail("an overlap's pieces apart");
    const TopoDS_Edge sub = TopoDS::Edge(ta.Dot(tb) > 0 ? TopoDS_Shape(po) : po.Reversed());
    const TopoDS_Edge bf  = TopoDS::Edge(o.b.Oriented(TopAbs_FORWARD));
    if (!pieces.IsBound(bf))
      pieces.Bind(bf, {bf});
    for (TopoDS_Edge& q : pieces.ChangeFind(bf))
      if (q.IsSame(pi))
        q = sub;
    shared.Add(po);
    shared.Add(pi);
  }
  // The face's side (as in R): its own loop outside the offset loop, the offset loop inside its own; the other side:
  // the offset loop outside it, its own loop inside the offset loop. Each piece as it runs in R.
  std::vector<TopoDS_Edge> side[2];
  auto add = [&](const TopoDS_Edge& e, bool own) {
    const TopoDS_Face& other = own ? in_i : in_o;
    std::vector<TopoDS_Edge> ps = {e};
    if (const std::vector<TopoDS_Edge>* pp = pieces.Seek(e.Oriented(TopAbs_FORWARD)))
    {
      ps.clear();
      for (const TopoDS_Edge& q : *pp)
        ps.push_back(TopoDS::Edge(q.Oriented(e.Orientation())));
    }
    for (const TopoDS_Edge& q : ps)
      if (!shared.Contains(q))
        side[inside(q, other) == own ? 0 : 1].push_back(q);
  };
  for (const TopoDS_Edge& e : eo)
    add(e, true);
  for (const TopoDS_Edge& e : ei)
    add(e, false);
  // The loops of each side, chained end to start; their signed areas (in R's parameters) tell outer from hole: the
  // face's side's outers turn as R's own loop, the other side's the other way.
  TopoDS_Compound fc;
  bld.MakeCompound(fc);
  for (int sd = 0; sd < 2; ++sd)
  {
    std::vector<TopoDS_Edge>& es = side[sd];
    std::vector<bool>         used(es.size(), false);
    std::vector<std::pair<TopoDS_Wire, double>> loops;
    for (size_t s0 = 0; s0 < es.size(); ++s0)
    {
      if (used[s0])
        continue;
      TopoDS_Wire w;
      bld.MakeWire(w);
      double  area = 0;
      size_t  cur  = s0;
      const TopoDS_Vertex start = TopExp::FirstVertex(es[s0], true);
      for (size_t guard = 0; guard <= es.size(); ++guard)
      {
        used[cur] = true;
        bld.Add(w, es[cur]);
        double                          c0, c1;
        const occ::handle<Geom2d_Curve> c = BRep_Tool::CurveOnSurface(es[cur], Rf, c0, c1);
        for (int k = 0; k < 16; ++k)
        {
          const double   u0 = c0 + (c1 - c0) * k / 16, u1 = c0 + (c1 - c0) * (k + 1) / 16;
          const gp_Pnt2d p0 = c->Value(u0), p1 = c->Value(u1);
          area += (es[cur].Orientation() == TopAbs_REVERSED ? -1 : 1) * (p0.X() * p1.Y() - p1.X() * p0.Y()) / 2;
        }
        const TopoDS_Vertex last = TopExp::LastVertex(es[cur], true);
        if (last.IsSame(start))
          break;
        size_t next = es.size();
        for (size_t k = 0; k < es.size(); ++k)
          if (!used[k] && TopExp::FirstVertex(es[k], true).IsSame(last))
          {
            next = k;
            break;
          }
        if (next == es.size())
          return fail("a loop not closing");
        cur = next;
      }
      w.Closed(true);
      loops.push_back({w, area});
    }
    // (sd 1, the face's side: outers turn positively; sd 0 negatively.)
    const double             sign = sd == 1 ? 1.0 : -1.0;
    std::vector<TopoDS_Face> outs;
    for (const auto& [w, a] : loops)
      if (a * sign > 0)
      {
        TopoDS_Face f;
        bld.MakeFace(f, surf, loc, BRep_Tool::Tolerance(Rf));
        bld.Add(f, w);
        outs.push_back(f);
      }
    for (const auto& [w, a] : loops)
      if (a * sign <= 0)
      {
        // A hole: in the outer holding a point of it.
        TopoDS_Iterator x(w);
        double          c0, c1;
        const occ::handle<Geom2d_Curve> c = BRep_Tool::CurveOnSurface(TopoDS::Edge(x.Value()), Rf, c0, c1);
        bool placed = false;
        for (TopoDS_Face& f : outs)
          if (!placed && BRepClass_FaceClassifier(f, c->Value(0.5 * (c0 + c1)), tol).State() == TopAbs_IN)
          {
            bld.Add(f, w);
            placed = true;
          }
        if (!placed)
          return fail("a hole in no outer loop");
      }
    for (TopoDS_Face& f : outs)
    {
      // The other side: its loops reversed, the face too (each edge running as in R, the face facing the other way).
      if (sd == 0)
      {
        TopoDS_Face g;
        bld.MakeFace(g, surf, loc, BRep_Tool::Tolerance(Rf));
        for (TopoDS_Iterator x(f); x.More(); x.Next())
          bld.Add(g, x.Value().Reversed());
        f = g;
      }
      bld.Add(fc, f.Oriented(sd == 1 ? R.Orientation() : TopAbs::Reverse(R.Orientation())));
    }
  }
  const occ::handle<BRepTools_ReShape> rs = new BRepTools_ReShape();
  for (NCollection_DataMap<TopoDS_Shape, std::vector<TopoDS_Edge>, TopTools_ShapeMapHasher>::Iterator it(pieces); it.More(); it.Next())
  {
    TopoDS_Compound c;
    bld.MakeCompound(c);
    for (const TopoDS_Edge& q : it.Value())
      bld.Add(c, q);
    rs->Replace(it.Key(), c);
  }
  rs->Replace(R, fc);
  const TopoDS_Shape ns = rs->Apply(shell);
  if (ns.IsNull() || ns.ShapeType() != TopAbs_SHELL)
    return fail("the rim's shell not a shell");
  shell = TopoDS::Shell(ns);
  h->Merge(rs->History());
  return true;
}

// Parameters of `c3` from `a` to `b`: `n` even steps, a B-spline's own spans in `m` steps each.
std::vector<double> own_steps(const occ::handle<Geom_Curve>& c3, double a, double b, int n, int m)
{
  std::vector<double>     at;
  const GeomAdaptor_Curve gc(c3, a, b);
  if (gc.GetType() == GeomAbs_BSplineCurve)
  {
    const occ::handle<Geom_BSplineCurve> bs = gc.BSpline();
    double                               last = a;
    for (int k = 1; k <= bs->NbKnots() + 1; ++k)
    {
      const double next = k <= bs->NbKnots() ? std::min(bs->Knot(k), b) : b;
      if (next - last <= 1e-12 * (b - a))
        continue;
      for (int j = 0; j < m; ++j)
        at.push_back(last + (next - last) * j / m);
      last = next;
    }
    at.push_back(b);
  }
  if ((int)at.size() > n)
    return at;
  at.clear();
  for (int k = 0; k <= n; ++k)
    at.push_back(a + (b - a) * k / n);
  return at;
}

// `c3` from `a` to `b` on the elementary surface `s`: the curve through its points' parameters at its own (64 spans, or
// two in each of its own), u and v kept within half a period of the last point's. Null on another surface.
occ::handle<Geom2d_Curve> interpolated_pcurve(const occ::handle<Geom_Curve>& c3, double a, double b, const occ::handle<Geom_Surface>& s)
{
  const GeomAdaptor_Surface gs(s);
  const std::vector<double> at = own_steps(c3, a, b, 64, 2);
  const int                 n  = (int)at.size() - 1;
  occ::handle<TColgp_HArray1OfPnt2d> uv  = new TColgp_HArray1OfPnt2d(1, n + 1);
  occ::handle<TColStd_HArray1OfReal> par = new TColStd_HArray1OfReal(1, n + 1);
  for (int k = 0; k <= n; ++k)
  {
    const double w = at[(size_t)k];
    const gp_Pnt P = c3->Value(w);
    double       u = 0, v = 0;
    switch (gs.GetType())
    {
      case GeomAbs_Cylinder: ElSLib::Parameters(gs.Cylinder(), P, u, v); break;
      case GeomAbs_Cone: ElSLib::Parameters(gs.Cone(), P, u, v); break;
      case GeomAbs_Sphere: ElSLib::Parameters(gs.Sphere(), P, u, v); break;
      case GeomAbs_Torus: ElSLib::Parameters(gs.Torus(), P, u, v); break;
      default: return nullptr;
    }
    if (k > 0)
    {
      const gp_Pnt2d q = uv->Value(k);
      if (gs.IsUPeriodic())
        u += std::round((q.X() - u) / gs.UPeriod()) * gs.UPeriod();
      if (gs.IsVPeriodic())
        v += std::round((q.Y() - v) / gs.VPeriod()) * gs.VPeriod();
    }
    uv->SetValue(k + 1, gp_Pnt2d(u, v));
    par->SetValue(k + 1, w);
  }
  Geom2dAPI_Interpolate ip(uv, par, false, 1e-12);
  ip.Perform();
  if (!ip.IsDone())
    return nullptr;
  return occ::handle<Geom2d_Curve>(ip.Curve());
}

// Edge `ne`'s curve on face `nf` (an offset of `of`, its surface the offset of `of`'s in the same frame): projected,
// then moved by whole turns in u to start where `oe`'s curve on `of` starts (a seam: both of its curves, in `oe`'s
// order).
bool add_pcurve(const TopoDS_Edge& ne, const TopoDS_Face& nf, const TopoDS_Edge& oe, const TopoDS_Face& of, bool seam_edge, double tol)
{
  double                          a, b;
  const occ::handle<Geom_Curve>   c3 = BRep_Tool::Curve(ne, a, b);
  const occ::handle<Geom_Surface> sn = BRep_Tool::Surface(nf);
  const bool                      per = sn->IsUPeriodic();
  const auto                      ofs = occ::down_cast<Geom_OffsetSurface>(sn);
  const occ::handle<Geom_Surface> own = ofs.IsNull() ? sn : ofs->BasisSurface();
  auto one = [&](TopAbs_Orientation o) -> occ::handle<Geom2d_Curve> {
    double                           f0, f1;
    const occ::handle<Geom2d_Curve>  co = BRep_Tool::CurveOnSurface(TopoDS::Edge(oe.Oriented(o)), of, f0, f1);
    occ::handle<Geom2d_Curve>        cn;
    // A free-form (offset) surface: projected keeping the edge's own parameter (an intersection curve's pcurves
    // from GeomProjLib ran 1.6 µm off it along a vase's sharp edges: no SameParameter at the wall's tolerance).
    const GeomAbs_SurfaceType kind = GeomAdaptor_Surface(sn).GetType();
    // (Also a surface of extrusion or revolution: GeomProjLib's curve on one fell short of the edge's ends,
    // c2-rings-loft's top.)
    // An offset edge traced on the offset of the original's surface keeps the original's curve there (the same
    // parameters on both): taken where it lies closer to the edge than the projection.
    const bool keeps_original = !co.IsNull() && kind == GeomAbs_OffsetSurface && a >= f0 - 1e-9 && b <= f1 + 1e-9;
    auto       worst          = [&](const occ::handle<Geom2d_Curve>& p2) {
      double w = 0;
      for (int k = 0; k <= 16; ++k)
      {
        const double   s  = a + (b - a) * k / 16;
        const gp_Pnt2d uv = p2->Value(s);
        w                 = std::max(w, sn->Value(uv.X(), uv.Y()).Distance(c3->Value(s)));
      }
      return w;
    };
    // (Within the tolerance it is taken whatever the projection: no projection then.)
    if (keeps_original && worst(co) <= tol)
      cn = occ::down_cast<Geom2d_Curve>(co->Copy());
    else if (kind == GeomAbs_BSplineSurface || kind == GeomAbs_OffsetSurface || kind == GeomAbs_SurfaceOfExtrusion || kind == GeomAbs_SurfaceOfRevolution || kind == GeomAbs_BezierSurface)
    {
      const occ::handle<ShapeAnalysis_Surface> sas = surface_analysis(sn);
      ShapeConstruct_ProjectCurveOnSurface     pcs;
      pcs.Init(sas, Precision::Confusion());
      if (!pcs.Perform(c3, a, b, cn))
        cn.Nullify();
      // (Its ends on the edge's: the projection's ran 23 µm off them where the inlet's offset meets the impeller's
      // opening, exact between.)
      // (Not on a closed surface, where an end on the seam can be taken to its other side.)
      if (const occ::handle<Geom2d_BSplineCurve> bc = occ::down_cast<Geom2d_BSplineCurve>(cn); !bc.IsNull() && !bc->IsPeriodic() && !sn->IsUClosed() && !sn->IsVClosed())
      {
        for (const auto [pole, at] : {std::pair{1, a}, std::pair{bc->NbPoles(), b}})
        {
          const gp_Pnt   P  = c3->Value(at);
          const gp_Pnt2d q0 = bc->Value(at);
          const double   d0 = sn->Value(q0.X(), q0.Y()).Distance(P);
          if (d0 <= 10 * Precision::Confusion())
            continue;
          const gp_Pnt2d q = sas->NextValueOfUV(q0, P, Precision::Confusion());
          if (sn->Value(q.X(), q.Y()).Distance(P) < 0.5 * d0)
            bc->SetPole(pole, q);
        }
      }

      if (keeps_original)
      {
        // (On a closed surface the original's (a seam's two each on its own side, an edge to the seam's corner on the
        // side it comes to it from): the projection can put a point of the seam on either.)
        // (And wherever the original's lies on it within the tolerance: an offset surface's extension can come back
        // near its other end, where the projection then wanders, c2-rings-loft's loft side.)
        const bool closed = sn->IsUClosed() || sn->IsVClosed();
        if (cn.IsNull() || worst(co) < worst(cn) || worst(co) <= tol || ((seam_edge || closed) && worst(co) <= std::max(tol, 2 * worst(cn))))
          cn = occ::down_cast<Geom2d_Curve>(co->Copy());
      }
    }
    else
    {
      cn = GeomProjLib::Curve2d(c3, a, b, sn);
      // (An ellipse on a cylinder: GeomProjLib's approximation ran 3 µm off a tilted counterbore step's offset, past
      // the wall's tolerance; its points' parameters interpolated then.)
      // (Looked at between a B-spline's own knots too: motor-mount-jack's marched rim ran off its cylinder where 16
      // even steps saw nothing.)
      const std::vector<double> at  = kind == GeomAbs_Plane ? std::vector<double>() : own_steps(c3, a, b, 16, 3);
      auto                      off = [&](const occ::handle<Geom2d_Curve>& p2) {
        double w = 0;
        for (const double s : at)
        {
          const gp_Pnt2d uv = p2->Value(s);
          w                 = std::max(w, sn->Value(uv.X(), uv.Y()).Distance(c3->Value(s)));
        }
        return w;
      };
      if (kind != GeomAbs_Plane && (cn.IsNull() || off(cn) > tol))
        if (const occ::handle<Geom2d_Curve> ci = interpolated_pcurve(c3, a, b, sn); !ci.IsNull() && (cn.IsNull() || off(ci) < off(cn)))
        {
          if (std::getenv("NOSHAPE_SHELL_DEBUG") != nullptr)
            std::fprintf(stderr, "a projected curve %g off its edge, interpolated %g\n", cn.IsNull() ? -1.0 : off(cn), off(ci));
          cn = ci;
        }
    }
    if (co.IsNull() || cn.IsNull())
      return nullptr;
    // (On a closed surface an end on its seam can come out on the other side, from the projection or the original
    // itself: c2-rings-loft's loft side. That end's pole moved back by the surface's span.)
    if (const occ::handle<Geom2d_BSplineCurve> bc = occ::down_cast<Geom2d_BSplineCurve>(cn); !bc.IsNull() && bc->NbPoles() >= 3 && (sn->IsUClosed() || sn->IsVClosed()))
    {
      double su0, su1, sv0, sv1;
      sn->Bounds(su0, su1, sv0, sv1);
      const double span_u = sn->IsUClosed() && !sn->IsUPeriodic() ? su1 - su0 : 0, span_v = sn->IsVClosed() && !sn->IsVPeriodic() ? sv1 - sv0 : 0;
      for (const auto [end, next] : {std::pair{1, 2}, std::pair{bc->NbPoles(), bc->NbPoles() - 1}})
      {
        gp_Pnt2d       q  = bc->Pole(end);
        const gp_Pnt2d nq = bc->Pole(next);
        if (span_u > 0 && std::abs(q.X() - nq.X()) > 0.5 * span_u)
          q.SetX(q.X() + (nq.X() > q.X() ? span_u : -span_u));
        if (span_v > 0 && std::abs(q.Y() - nq.Y()) > 0.5 * span_v)
          q.SetY(q.Y() + (nq.Y() > q.Y() ? span_v : -span_v));
        if (!q.IsEqual(bc->Pole(end), 0))
          bc->SetPole(end, q);
      }
    }
    if (per || sn->IsVPeriodic())
    {
      // Original start (in oe's own direction) against the new curve's start, by whole periods in u (and v).
      const gp_Pnt2d qo = co->Value(f0), qn = cn->Value(a);
      const double   du = per ? std::round((qo.X() - qn.X()) / sn->UPeriod()) * sn->UPeriod() : 0.0;
      const double   dv = sn->IsVPeriodic() ? std::round((qo.Y() - qn.Y()) / sn->VPeriod()) * sn->VPeriod() : 0.0;
      if (du != 0 || dv != 0)
        cn->Translate(gp_Vec2d(du, dv));
    }
    // (A seam's two curves of a closed surface that isn't periodic, or of its offset, which never says it's closed.)
    else if (seam_edge && (own->IsUClosed() || own->IsVClosed()))
    {
      double su0, su1, sv0, sv1;
      own->Bounds(su0, su1, sv0, sv1);
      const gp_Pnt2d qo = co->Value(f0), qn = cn->Value(a);
      const double   du = own->IsUClosed() ? std::round((qo.X() - qn.X()) / (su1 - su0)) * (su1 - su0) : 0.0;
      const double   dv = own->IsVClosed() ? std::round((qo.Y() - qn.Y()) / (sv1 - sv0)) * (sv1 - sv0) : 0.0;
      if (du != 0 || dv != 0)
        cn->Translate(gp_Vec2d(du, dv));
    }
    return cn;
  };
  BRep_Builder bld;
  if (seam_edge)
  {
    // The seam's two curves: oe FORWARD's and REVERSED's on `of`, each placed at its own u.
    const occ::handle<Geom2d_Curve> c1 = one(TopAbs_FORWARD), c2 = one(TopAbs_REVERSED);
    if (c1.IsNull() || c2.IsNull())
      return false;
    bld.UpdateEdge(ne, c1, c2, nf, tol);
  }
  else
  {
    const occ::handle<Geom2d_Curve> c1 = one(TopAbs_FORWARD);
    if (c1.IsNull())
      return false;
    bld.UpdateEdge(ne, c1, nf, tol);
  }
  bld.Range(ne, nf, a, b);
  return true;
}

// `bs` continued past its start (or end) in u by `len` (measured along the surface), as its end span's polynomial runs
// on (Parasolid's continuation: live 1799, a flaring vase's outward wall). The clamped end knot moves out by δ and the
// p poles next to it become the end span's blossoms at the new knots (homogeneous for rational surfaces); every other
// pole and knot is kept, so the surface on its own domain is unchanged (checked by the caller). Null: not done.
occ::handle<Geom_BSplineSurface> continued_u(const occ::handle<Geom_BSplineSurface>& bs, double len, bool at_end)
{
  const int p  = bs->UDegree();
  const int nk = bs->NbUKnots();
  const int np = bs->NbUPoles();
  if (nk < 2 || bs->UMultiplicity(at_end ? nk : 1) != p + 1)
    return nullptr;
  double a0, a1, b0, b1;
  bs->Bounds(a0, a1, b0, b1);
  // The end knot e and the span's other end o.
  const double e = at_end ? bs->UKnot(nk) : bs->UKnot(1), o = at_end ? bs->UKnot(nk - 1) : bs->UKnot(2);
  double speed = 0;
  for (int k = 0; k <= 8; ++k)
  {
    gp_Pnt P;
    gp_Vec du, dv;
    bs->D1(e, b0 + (b1 - b0) * k / 8, P, du, dv);
    speed = std::max(speed, du.Magnitude());
  }
  if (!(speed > 1e-300))
    return nullptr;
  const double moved = at_end ? e + len / speed : e - len / speed;
  // The end span's Bezier poles: o inserted to multiplicity p in a copy (the span's p + 1 poles at that end).
  auto bez = occ::down_cast<Geom_BSplineSurface>(bs->Copy());
  bez->InsertUKnot(o, p, 1e-12, false);
  const int                         nb   = bez->NbUPoles();
  const NCollection_Array1<double>& flat = bs->UKnotSequence();
  const int                         nf   = flat.Length();
  const int                         nv   = bs->NbVPoles();
  const bool                        rat  = bs->IsURational() || bs->IsVRational();
  NCollection_Array2<gp_Pnt>        poles(1, np, 1, nv);
  NCollection_Array2<double>        weights(1, np, 1, nv);
  bs->Poles(poles);
  if (rat)
    bs->Weights(weights);
  else
    weights.Init(1.0);
  for (int j = 1; j <= nv; ++j)
  {
    // Homogeneous Bezier poles of the end span, from o (k = 0) to e (k = p).
    std::vector<std::array<double, 4>> B(p + 1);
    for (int k = 0; k <= p; ++k)
    {
      const int    idx = at_end ? nb - p + k : p + 1 - k; // (start: e is pole 1, o pole p + 1)
      const gp_Pnt q   = bez->Pole(idx, j);
      const double w   = rat ? bez->Weight(idx, j) : 1.0;
      B[k]             = {q.X() * w, q.Y() * w, q.Z() * w, w};
    }
    // Pole i from the end (i < p): blossom(moved × (p − i), the i knots past the end block, nearest first).
    for (int i = 0; i < p; ++i)
    {
      std::vector<double> args(p - i, moved);
      for (int k = 0; k < i; ++k)
        args.push_back(at_end ? flat(flat.Lower() + nf - p - 2 - k) : flat(flat.Lower() + p + 1 + k));
      std::vector<std::array<double, 4>> c = B;
      for (int r = 1; r <= p; ++r)
      {
        const double t = (args[r - 1] - o) / (e - o);
        for (int k = 0; k + r <= p; ++k)
          for (int d = 0; d < 4; ++d)
            c[k][d] = (1 - t) * c[k][d] + t * c[k + 1][d];
      }
      const double w = c[0][3];
      if (!(w > 0))
        return nullptr;
      const int pi    = at_end ? np - i : i + 1;
      poles(pi, j)   = gp_Pnt(c[0][0] / w, c[0][1] / w, c[0][2] / w);
      weights(pi, j) = w;
    }
  }
  NCollection_Array1<double> uk(1, nk), vk(1, bs->NbVKnots());
  NCollection_Array1<int>    um(1, nk), vm(1, bs->NbVKnots());
  bs->UKnots(uk);
  bs->UMultiplicities(um);
  bs->VKnots(vk);
  bs->VMultiplicities(vm);
  uk(at_end ? nk : 1) = moved;
  try
  {
    return rat ? new Geom_BSplineSurface(poles, weights, uk, vk, um, vm, p, bs->VDegree())
               : new Geom_BSplineSurface(poles, uk, vk, um, vm, p, bs->VDegree());
  }
  catch (const Standard_Failure&)
  {
    return nullptr;
  }
}

// `bs` continued past all four of its sides by `len` (u's ends, then v's with the directions swapped), or, `open_only`,
// past those of its open direction alone; null where a side can't be.
occ::handle<Geom_BSplineSurface> continued(const occ::handle<Geom_BSplineSurface>& bs, double len, bool open_only)
{
  const bool                       closed[2] = {open_only && bs->IsUClosed(), open_only && bs->IsVClosed()};
  occ::handle<Geom_BSplineSurface> s         = occ::down_cast<Geom_BSplineSurface>(bs->Copy());
  for (int side = 0; side < 4 && !s.IsNull(); ++side)
  {
    if (side == 2)
      s->ExchangeUV();
    if (!closed[side / 2])
      s = continued_u(s, len, side % 2 == 1);
    if (!s.IsNull() && side == 3)
      s->ExchangeUV();
  }
  return s;
}

// `bs` (not rational, clamped in u) run on past u's start or end (`at_end`) by `len` along its tangent there, in its own
// parameters: S(u_end, v) + (u - u_end) S_u(u_end, v), the line as a piece of u's degree joined at a knot of that
// multiplicity (its parameters kept). Null where it can't be.
occ::handle<Geom_BSplineSurface> linear_u(const occ::handle<Geom_BSplineSurface>& bs, double len, bool at_end)
{
  if (bs->IsURational() || bs->IsVRational() || bs->IsUPeriodic())
    return nullptr;
  const int                  p = bs->UDegree(), nu = bs->NbUPoles(), nv = bs->NbVPoles();
  NCollection_Array1<double> flat(1, nu + p + 1);
  bs->UKnotSequence(flat);
  const double u0 = flat(1), u1 = flat(nu + p + 1);
  if (flat(p + 1) != u0 || flat(nu + 1) != u1)
    return nullptr;
  NCollection_Array2<gp_Pnt> old(1, nu, 1, nv);
  bs->Poles(old);
  // (The tangent's poles along v: S_u at the end is p / (its last span) times the last two rows' difference.)
  const double        scale = at_end ? p / (u1 - flat(nu)) : p / (flat(p + 2) - u0);
  std::vector<gp_Vec> d(static_cast<size_t>(nv));
  for (int j = 1; j <= nv; ++j)
    d[(size_t)j - 1] = scale * (at_end ? gp_Vec(old(nu - 1, j), old(nu, j)) : gp_Vec(old(1, j), old(2, j)));
  // (In parameters: as long as `len` where the tangent is shortest along the side.)
  double slow = RealLast();
  for (int k = 0; k <= 16; ++k)
  {
    gp_Pnt x;
    gp_Vec su, sv;
    bs->D1(at_end ? u1 : u0, bs->VKnot(1) + (bs->VKnot(bs->NbVKnots()) - bs->VKnot(1)) * k / 16, x, su, sv);
    slow = std::min(slow, su.Magnitude());
  }
  if (!(slow > 1e-12))
    return nullptr;
  const double               L = len / slow;
  NCollection_Array2<gp_Pnt> poles(1, nu + p, 1, nv);
  for (int i = 1; i <= nu + p; ++i)
    for (int j = 1; j <= nv; ++j)
    {
      if (at_end)
        poles(i, j) = i <= nu ? old(i, j) : old(nu, j).Translated(d[(size_t)j - 1] * (L * (i - nu) / p));
      else
        poles(i, j) = i > p ? old(i - p, j) : old(1, j).Translated(d[(size_t)j - 1] * (-L * (p + 1 - i) / p));
    }
  const int                  nk = bs->NbUKnots();
  NCollection_Array1<double> uk(1, nk + 1), vk(1, bs->NbVKnots());
  NCollection_Array1<int>    um(1, nk + 1), vm(1, bs->NbVKnots());
  bs->VKnots(vk);
  bs->VMultiplicities(vm);
  for (int k = 1; k <= nk; ++k)
  {
    uk(at_end ? k : k + 1) = bs->UKnot(k);
    um(at_end ? k : k + 1) = bs->UMultiplicity(k);
  }
  if (at_end)
  {
    um(nk)     = p;
    uk(nk + 1) = u1 + L;
    um(nk + 1) = p + 1;
  }
  else
  {
    um(2) = p;
    uk(1) = u0 - L;
    um(1) = p + 1;
  }
  try
  {
    return new Geom_BSplineSurface(poles, uk, vk, um, vm, p, bs->VDegree());
  }
  catch (const Standard_Failure&)
  {
    return nullptr;
  }
}

// `bs` run on past all four of its sides by `len` along its tangents, in its own parameters (live's: an impeller inlet's
// offset past its face is S(u, 1) + (v - 1) S_v(u, 1) to 2e-14 m, live 2482); null where a side can't be.
occ::handle<Geom_BSplineSurface> linear_extension(const occ::handle<Geom_BSplineSurface>& bs, double len)
{
  occ::handle<Geom_BSplineSurface> s = occ::down_cast<Geom_BSplineSurface>(bs->Copy());
  for (int side = 0; side < 4 && !s.IsNull(); ++side)
  {
    if (side == 2)
      s->ExchangeUV();
    s = linear_u(s, len, side % 2 == 1);
    if (!s.IsNull() && side == 3)
      s->ExchangeUV();
  }
  return s;
}

// A closed cylinder or cone face whose seam runs through one of its holes (an opening grown past it by the wall: motor-
// mount-jack 2 mm outward, its opened bore 45 degrees from the tube's seam): the seam and the two rim circles it ends on
// turned to the middle of the widest gap between the holes. `out` is `in` with such faces made again, `hh` what became
// what. False where there is none, or one that can't be turned.
bool clear_seams(const TopoDS_Shape& in, TopoDS_Shape& out, HHist& hh)
{
  BRep_Builder bld;
  ShapeAncMap  ve, ef;
  TopExp::MapShapesAndUniqueAncestors(in, TopAbs_VERTEX, TopAbs_EDGE, ve);
  TopExp::MapShapesAndUniqueAncestors(in, TopAbs_EDGE, TopAbs_FACE, ef);
  BRepTools_ReShape re;
  bool              any = false;
  const double      turn = 2 * M_PI;
  for (TopExp_Explorer fx(in, TopAbs_FACE); fx.More(); fx.Next())
  {
    const TopoDS_Face         F = TopoDS::Face(fx.Current().Oriented(TopAbs_FORWARD));
    const BRepAdaptor_Surface as(F);
    if (as.GetType() != GeomAbs_Cylinder && as.GetType() != GeomAbs_Cone)
      continue;
    TopoDS_Edge              seam;
    std::vector<TopoDS_Edge> rims;
    std::vector<TopoDS_Wire> holes;
    bool                     plain = true;
    for (TopoDS_Iterator w(F, false); w.More() && plain; w.Next())
    {
      if (w.Value().ShapeType() != TopAbs_WIRE)
        continue;
      bool outer = false;
      for (TopoDS_Iterator e(w.Value(), false); e.More() && !outer; e.Next())
        outer = BRep_Tool::IsClosed(TopoDS::Edge(e.Value()), F);
      if (!outer)
      {
        holes.push_back(TopoDS::Wire(w.Value()));
        continue;
      }
      plain = seam.IsNull();
      for (TopoDS_Iterator e(w.Value(), false); e.More() && plain; e.Next())
      {
        const TopoDS_Edge E = TopoDS::Edge(e.Value().Oriented(TopAbs_FORWARD));
        if (!BRep_Tool::IsClosed(E, F))
          rims.push_back(E);
        else if (seam.IsNull())
          seam = E;
        else
          plain = seam.IsSame(E);
      }
    }
    if (!plain || seam.IsNull() || rims.size() != 2 || holes.empty())
      continue;
    double                          s0, s1, r0, r1;
    const occ::handle<Geom2d_Curve> cf = BRep_Tool::CurveOnSurface(seam, F, s0, s1);
    const occ::handle<Geom2d_Curve> cr = BRep_Tool::CurveOnSurface(TopoDS::Edge(seam.Reversed()), F, r0, r1);
    if (cf.IsNull() || cr.IsNull() || std::abs(cf->Value(s0).X() - cf->Value(s1).X()) > 1e-9 || std::abs(std::abs(cf->Value(s0).X() - cr->Value(s0).X()) - turn) > 1e-9)
      continue;
    const double u0 = std::min(cf->Value(s0).X(), cr->Value(s0).X());

    // The holes' spans in u, from the seam.
    std::vector<std::array<double, 2>> spans;
    bool                               crossed = false;
    for (const TopoDS_Wire& w : holes)
    {
      double lo = 1e300, hi = -1e300;
      for (TopoDS_Iterator e(w, false); e.More() && plain; e.Next())
      {
        double                          a, b;
        const occ::handle<Geom2d_Curve> c = BRep_Tool::CurveOnSurface(TopoDS::Edge(e.Value()), F, a, b);
        if ((plain = !c.IsNull()))
          for (int k = 0; k <= 128; ++k)
          {
            const double u = c->Value(a + (b - a) * k / 128).X() - u0;
            lo = std::min(lo, u), hi = std::max(hi, u);
          }
      }
      if (!plain || hi - lo >= turn)
      {
        plain = false;
        break;
      }
      const double m = std::floor(lo / turn) * turn;
      crossed        = crossed || hi - m > turn;
      spans.push_back({lo - m, hi - m});
      if (hi - m > turn)
        spans.push_back({0, hi - m - turn});
    }
    if (!plain || !crossed)
      continue;
    std::sort(spans.begin(), spans.end());
    double best = 0, by = 0, end = spans[0][1];
    for (size_t k = 1; k <= spans.size(); ++k)
    {
      const double next = k < spans.size() ? spans[k][0] : spans[0][0] + turn;
      if (next - end > best)
        best = next - end, by = 0.5 * (next + end);
      if (k < spans.size())
        end = std::max(end, spans[k][1]);
    }
    if (best < 1e-3)
      continue;
    by = std::fmod(by, turn);

    // The rim circles from their new corners: the same curves on both their faces, another part of them.
    struct Turned
    {
      TopoDS_Edge   e;
      TopoDS_Vertex was, now;
    };
    std::vector<Turned> made;
    for (const TopoDS_Edge& C : rims)
    {
      double                          a, b, f0, f1;
      const TopoDS_Vertex             V  = TopExp::FirstVertex(C);
      const occ::handle<Geom_Curve>   c3 = BRep_Tool::Curve(C, a, b);
      const occ::handle<Geom2d_Curve> c2 = BRep_Tool::CurveOnSurface(C, F, f0, f1);
      if (V.IsNull() || !V.IsSame(TopExp::LastVertex(C)) || !ve.Contains(V) || ve.FindFromKey(V).Extent() != 2 || ef.FindFromKey(C).Extent() != 2 || c3.IsNull()
          || occ::down_cast<Geom_Circle>(c3).IsNull() || occ::down_cast<Geom2d_Line>(c2).IsNull() || std::abs(b - a - turn) > 1e-9 || std::abs(f0 - a) + std::abs(f1 - b) > 1e-9)
        break;
      const gp_Dir2d way = occ::down_cast<Geom2d_Line>(c2)->Direction();
      if (std::abs(way.Y()) > 1e-9)
        break;
      const TopoDS_Face G = TopoDS::Face(ef.FindFromKey(C).First().IsSame(F) ? ef.FindFromKey(C).Last() : ef.FindFromKey(C).First());
      double            g0, g1;
      const occ::handle<Geom2d_Curve> cg = BRep_Tool::CurveOnSurface(C, G, g0, g1);
      if (BRepAdaptor_Surface(G).GetType() != GeomAbs_Plane || (!cg.IsNull() && occ::down_cast<Geom2d_Circle>(cg).IsNull()))
        break;
      const double  t = a + (way.X() > 0 ? by : turn - by);
      Turned        n;
      n.was = V;
      bld.MakeVertex(n.now, c3->Value(t), BRep_Tool::Tolerance(V));
      n.e = TopoDS::Edge(C.EmptyCopied());
      bld.Add(n.e, n.now.Oriented(TopAbs_FORWARD));
      bld.Add(n.e, n.now.Oriented(TopAbs_REVERSED));
      bld.Range(n.e, t, t + turn);
      made.push_back(n);
    }
    if (made.size() != 2)
      continue;
    const TopoDS_Vertex va = TopExp::FirstVertex(seam), vb = TopExp::LastVertex(seam);
    const int           ia = made[0].was.IsSame(va) ? 0 : 1;
    if (!made[(size_t)ia].was.IsSame(va) || !made[(size_t)(1 - ia)].was.IsSame(vb) || va.IsSame(vb))
      continue;
    double                        l0, l1;
    const gp_Ax3                  ax = as.GetType() == GeomAbs_Cylinder ? as.Cylinder().Position() : as.Cone().Position();
    const occ::handle<Geom_Curve> l3 = BRep_Tool::Curve(seam, l0, l1);
    if (l3.IsNull())
      continue;
    TopoDS_Edge ns;
    bld.MakeEdge(ns, occ::down_cast<Geom_Curve>(l3->Rotated(ax.Axis(), ax.Direct() ? by : -by)), BRep_Tool::Tolerance(seam));
    const gp_Vec2d side(by, 0);
    bld.UpdateEdge(ns, occ::down_cast<Geom2d_Curve>(cf->Translated(side)), occ::down_cast<Geom2d_Curve>(cr->Translated(side)), F, BRep_Tool::Tolerance(seam));
    bld.Range(ns, l0, l1);
    bld.Add(ns, made[(size_t)ia].now.Oriented(TopAbs_FORWARD));
    bld.Add(ns, made[(size_t)(1 - ia)].now.Oriented(TopAbs_REVERSED));

    // Each hole by whole turns between the seam's two sides.
    for (const TopoDS_Wire& w : holes)
    {
      double lo = 1e300;
      for (TopoDS_Iterator e(w, false); e.More(); e.Next())
      {
        double                          a, b;
        const occ::handle<Geom2d_Curve> c = BRep_Tool::CurveOnSurface(TopoDS::Edge(e.Value()), F, a, b);
        for (int k = 0; k <= 128; ++k)
          lo = std::min(lo, c->Value(a + (b - a) * k / 128).X());
      }
      const double m = std::floor((lo - u0 - by) / turn) * turn;
      for (TopoDS_Iterator e(w, false); e.More() && m != 0; e.Next())
      {
        double            a, b;
        const TopoDS_Edge E = TopoDS::Edge(e.Value().Oriented(TopAbs_FORWARD));
        bld.UpdateEdge(E, occ::down_cast<Geom2d_Curve>(BRep_Tool::CurveOnSurface(E, F, a, b)->Translated(gp_Vec2d(-m, 0))), F, BRep_Tool::Tolerance(E));
        bld.Range(E, F, a, b);
      }
    }
    re.Replace(seam, ns);
    for (size_t k = 0; k < 2; ++k)
      re.Replace(rims[k], made[k].e);
    any = true;
    if (std::getenv("NOSHAPE_SHELL_DEBUG") != nullptr)
      std::fprintf(stderr, "quadrics: a seam in a hole turned by %.4f, the gap there %.4f\n", by, best);
  }
  if (!any)
    return false;
  out = re.Apply(in);
  hh  = re.History();
  return !out.IsNull() && out.ShapeType() == TopAbs_SOLID;
}

} // namespace quad

namespace {

// The tangent-extension try's stop (by_quadrics: the first try's result is the one, or none is wanted): checked at its
// stages' ends.
thread_local const std::atomic<bool>* t_quad_stop = nullptr;
NOSHAPE_THREAD_SCOPE(t_quad_stop);
struct QuadStopped
{
};

// The triangulations of a polygon of vertices `poly` (a corner's faces in their order round it), each its triangles.
std::vector<std::vector<std::array<int, 3>>> triangulations(const std::vector<int>& poly)
{
  const size_t n = poly.size();
  if (n < 3)
    return {{}};
  std::vector<std::vector<std::array<int, 3>>> out;
  for (size_t i = 1; i + 1 < n; ++i)
    for (const auto& l : triangulations(std::vector<int>(poly.begin(), poly.begin() + (long)i + 1)))
      for (const auto& r : triangulations(std::vector<int>(poly.begin() + (long)i, poly.end())))
      {
        std::vector<std::array<int, 3>> t = l;
        t.insert(t.end(), r.begin(), r.end());
        t.push_back({poly[0], poly[i], poly[n - 1]});
        out.push_back(t);
      }
  return out;
}

// Set while by_closed_wall asks by_quadrics for a part's whole wall outwards.
static thread_local bool t_closed_outward = false;

// `tangent_ext`: free-form faces' offsets extended past their edges along their tangents, not by their own polynomials;
// `continued_any` set where a face's polynomials were, `why` to the reason it failed.
bool by_quadrics_with(const TopoDS_Shape& solid, const std::vector<TopoDS_Shape>& removed, double thickness, double sign, Built& out,
                      bool tangent_ext, bool& continued_any, const char*& why)
{
  const bool dbg = std::getenv("NOSHAPE_SHELL_DEBUG") != nullptr;
  auto       no  = [&](const char* w) {
    why = w;
    if (dbg)
      std::fprintf(stderr, "quadrics: %s\n", w);
    return false;
  };
  // The offset distance against the outward normal: outward walls are the same construction at -t, the part's faces
  // their inside and the offsets their outside.
  const bool   outward = sign > 0;
  const double t       = outward ? -thickness : thickness;
  auto         t_lap   = std::chrono::steady_clock::now();
  const auto   stop    = t_quad_stop; // (for the traces' workers too)
  auto         lap     = [&](const char* what) {
    if (t_quad_stop != nullptr && t_quad_stop->load(std::memory_order_relaxed))
      throw QuadStopped{};
    if (!dbg)
      return;
    const auto now = std::chrono::steady_clock::now();
    std::fprintf(stderr, "quadrics: %s %.0f ms\n", what, std::chrono::duration<double, std::milli>(now - t_lap).count());
    t_lap = now;
  };
  TopoDS_Shape so, old_shell;
  int          nso = 0, nsh = 0;
  for (TopExp_Explorer x(solid, TopAbs_SOLID); x.More(); x.Next(), ++nso)
    so = x.Current();
  if (nso != 1)
    return no("not one solid");
  // Its shell (a solid with a void fails before: live refuses it, 1757).
  for (TopoDS_Iterator x(so, false); x.More(); x.Next(), ++nsh)
    if (x.Value().ShapeType() == TopAbs_SHELL)
      old_shell = x.Value();
    else
      return no("a solid holding more than shells");
  if (nsh != 1)
    return no("not one shell");
  ShapeIMap faces, edges, verts, rm;
  TopExp::MapShapes(so, TopAbs_FACE, faces);
  TopExp::MapShapes(so, TopAbs_EDGE, edges);
  TopExp::MapShapes(so, TopAbs_VERTEX, verts);
  for (const TopoDS_Shape& f : removed)
    rm.Add(f);
  // (No face removed, inward: a hollow, the part's own shell and its offsets' as a void's.)
  const bool hollow = rm.IsEmpty();
  if (hollow && outward && !t_closed_outward)
    return no("no face removed, outward");
  Bnd_Box bb;
  BRepBndLib::Add(so, bb, false);
  const double size = std::sqrt(bb.SquareExtent());
  const double tol  = 1e-9 * size + 1e-12;
  const int    nf = faces.Extent(), ne = edges.Extent(), nv = verts.Extent();
  // The faces' offsets.
  std::vector<quad::Surf> sf(nf + 1);
  std::vector<char>       kept(nf + 1), collapse(nf + 1), ran_on(nf + 1);
  bool                    curved = false;
  ShapeAncMap             edge_faces;
  TopExp::MapShapesAndUniqueAncestors(so, TopAbs_EDGE, TopAbs_FACE, edge_faces);
  // How far past its edges with removed faces a kept face's offset meets those faces: t / sin of the angle between
  // the two there (live's impeller inlet: 12.6 degrees from the top plane, its wall's rim 13 mm past the edge).
  auto reach = [&](const TopoDS_Face& f) {
    double r = 0;
    for (TopExp_Explorer x(f, TopAbs_EDGE); x.More(); x.Next())
    {
      const TopoDS_Edge& e = TopoDS::Edge(x.Current());
      if (BRep_Tool::Degenerated(e) || !edge_faces.Contains(e))
        continue;
      for (ShapeList::Iterator it(edge_faces.FindFromKey(e)); it.More(); it.Next())
      {
        const TopoDS_Face& g = TopoDS::Face(it.Value());
        if (g.IsSame(f) || !rm.Contains(g))
          continue;
        BRepAdaptor_Curve c(e);
        for (int k = 0; k <= 8; ++k)
        {
          const double w  = c.FirstParameter() + (c.LastParameter() - c.FirstParameter()) * k / 8;
          const double sn = gp_Vec(normal_on_edge(f, e, w)).Crossed(gp_Vec(normal_on_edge(g, e, w))).Magnitude();
          r               = std::max(r, std::abs(t) / std::max(sn, 0.05));
        }
      }
    }
    return r;
  };
  for (int i = 1; i <= nf; ++i)
  {
    const TopoDS_Face&  f = TopoDS::Face(faces(i));
    BRepAdaptor_Surface s(f);
    kept[(size_t)i] = !rm.Contains(f);
    const double d  = kept[(size_t)i] ? (f.Orientation() == TopAbs_REVERSED ? t : -t) : 0.0; // along the natural normal
    quad::Surf&  q  = sf[(size_t)i];
    q.kind          = s.GetType();
    if (q.kind == GeomAbs_Plane)
    {
      const gp_Ax3 ax = s.Plane().Position();
      gp_XYZ       n  = ax.XDirection().XYZ().Crossed(ax.YDirection().XYZ());
      q.off           = new Geom_Plane(gp_Pln(ax).Translated(gp_Vec(n * d)));
      if (f.Orientation() == TopAbs_REVERSED)
        n.Reverse();
      q.n = n;
      q.c = n.Dot(ax.Location().XYZ()) - (kept[(size_t)i] ? t : 0.0);
      continue;
    }
    curved = true;
    if (q.kind == GeomAbs_Sphere || q.kind == GeomAbs_Torus)
    {
      // A sphere's or torus's offset: its radius (the minor one) moved along the natural normal; the frame kept.
      q.ax = q.kind == GeomAbs_Sphere ? s.Sphere().Position() : s.Torus().Position();
      const double r0 = q.kind == GeomAbs_Sphere ? s.Sphere().Radius() : s.Torus().MinorRadius();
      q.ang           = q.kind == GeomAbs_Torus ? s.Torus().MajorRadius() : 0.0;
      if (!kept[(size_t)i])
      {
        q.r   = r0;
        q.off = BRep_Tool::Surface(f);
        continue;
      }
      // The natural normal's way against the radius: at (0, 0), the point moved along it, nearer or farther from
      // the centre (the tube's circle).
      gp_Pnt P;
      gp_Vec Du, Dv;
      s.D1(0.3, 0.3, P, Du, Dv);
      gp_Vec N = Du.Crossed(Dv);
      if (N.Magnitude() < 1e-12)
        return no("a face's normal undefined");
      N.Normalize();
      quad::Surf probe = q;
      probe.r          = r0;
      const double out = quad::eval(probe, P.XYZ() + N.XYZ() * (1e-3 * r0)) > 0 ? 1.0 : -1.0;
      q.r              = r0 + out * d;
      if (q.r <= 10 * tol)
        return no("a sphere's or torus's offset collapses");
      if (q.kind == GeomAbs_Sphere)
        q.off = new Geom_SphericalSurface(q.ax, q.r);
      else
      {
        // (A tube past its axis, a spindle torus: only its outer part is the wall's; the checks below decide.)
        q.off = new Geom_ToroidalSurface(q.ax, q.ang, q.r);
      }
      continue;
    }
    if (q.kind != GeomAbs_Cylinder && q.kind != GeomAbs_Cone)
    {
      // A free-form face: its exact offset (Geom_OffsetSurface), where the face is smooth and nowhere curved
      // tighter than the wall (there the offset would fold).
      q.general = true;
      q.base    = BRep_Tool::Surface(f);
      // (A periodic B-spline as the closed one it is over its period, its parameters kept: an import makes the
      // STEP's closed surface periodic (34128ac8's round trip), and its seam's offset then ran 19.8 mm off.)
      if (auto bs = occ::down_cast<Geom_BSplineSurface>(q.base); !bs.IsNull() && (bs->IsUPeriodic() || bs->IsVPeriodic()))
      {
        occ::handle<Geom_BSplineSurface> np = occ::down_cast<Geom_BSplineSurface>(bs->Copy());
        if (np->IsUPeriodic())
          np->SetUNotPeriodic();
        if (np->IsVPeriodic())
          np->SetVNotPeriodic();
        q.base = np;
      }
      q.sas = new ShapeAnalysis_Surface(q.base);
      double u0, u1, v0, v1;
      BRepTools::UVBounds(f, u0, u1, v0, v1);
      const auto extend = [&](const occ::handle<Geom_BoundedSurface>& ext) {
        bool same = !ext.IsNull();
        for (int a = 0; a <= 4 && same; ++a)
          for (int b = 0; b <= 4 && same; ++b)
          {
            const double pu = u0 + (u1 - u0) * a / 4, pv = v0 + (v1 - v0) * b / 4;
            same = ext->Value(pu, pv).Distance(q.base->Value(pu, pv)) <= tol;
          }
        if (same)
        {
          q.base = ext;
          q.sas  = new ShapeAnalysis_Surface(q.base);
        }
        else if (dbg)
          std::fprintf(stderr, "quadrics: a B-spline's extension moved its parameters\n");
        return same;
      };
      if (!kept[(size_t)i])
      {
        // (A wall closed around goes on past its two ends: its rim does, an imported slot's outward.)
        if (auto bs = occ::down_cast<Geom_BSplineSurface>(q.base); outward && !bs.IsNull() && bs->IsUClosed() != bs->IsVClosed())
          ran_on[(size_t)i] = extend(quad::continued(bs, std::min(std::max(3 * thickness, 1.25 * reach(f)), 0.5 * size), true));
        q.off = q.base;
        continue;
      }
      if (!q.base->IsCNu(1) || !q.base->IsCNv(1))
        return no("a free-form face not smooth");
      q.own[0] = u0, q.own[1] = u1, q.own[2] = v0, q.own[3] = v1;
      if (!q.base->IsUPeriodic() && !q.base->IsVPeriodic())
        for (TopExp_Explorer x(f, TopAbs_EDGE); x.More(); x.Next())
        {
          const TopoDS_Edge& e = TopoDS::Edge(x.Current());
          if (!BRep_Tool::IsClosed(e, f))
            continue;
          double                          e0, e1, r0, r1;
          const occ::handle<Geom2d_Curve> cf = BRep_Tool::CurveOnSurface(TopoDS::Edge(e.Oriented(TopAbs_FORWARD)), f, e0, e1);
          const occ::handle<Geom2d_Curve> cr = BRep_Tool::CurveOnSurface(TopoDS::Edge(e.Oriented(TopAbs_REVERSED)), f, r0, r1);
          if (!cf.IsNull() && !cr.IsNull())
            q.seam_at = cf->Value(e0), q.seam_side = gp_Vec2d(q.seam_at, cr->Value(e0));
          break;
        }
      // (The face's own surface, for the fold check: an extension's curvature on the bounds is the extension's.)
      const occ::handle<Geom_Surface> own = q.base;
      // A B-spline extended past its bounds (tangentially, its own parameters kept): an outward wall's corner and
      // edges lie past the face where it flares (a vase's foot), the offsets must meet there.
      if (auto bs = occ::down_cast<Geom_BSplineSurface>(q.base); !bs.IsNull() && !bs->IsUPeriodic() && !bs->IsVPeriodic())
      {
        const double len = std::min(std::max(3 * thickness, 1.25 * reach(f)), 0.5 * size);
        try
        {
          // Its own polynomials run on (live 1799); GeomLib's tangent extension where that can't be done.
          occ::handle<Geom_BoundedSurface> ext = tangent_ext ? nullptr : quad::continued(bs, len);
          continued_any                         = continued_any || !ext.IsNull();
          if (ext.IsNull())
            ext = quad::linear_extension(bs, len);
          if (ext.IsNull())
          {
            ext = occ::down_cast<Geom_BoundedSurface>(bs->Copy());
            for (const bool in_u : {true, false})
              for (const bool after : {true, false})
                GeomLib::ExtendSurfByLength(ext, len, 1, in_u, after);
          }
          extend(ext);
        }
        catch (const Standard_Failure& e)
        {
          if (dbg)
            std::fprintf(stderr, "quadrics: a B-spline not extended: %s\n", e.what());
          // A wall closed around (an imported slot's) can't go on past its seam: past its two ends alone.
          if (bs->IsUClosed() != bs->IsVClosed())
            extend(quad::continued(bs, len, true));
        }
      }
      const int n = 12;
      int       folds = 0, past = 0;
      for (int a = 0; a <= n; ++a)
        for (int b = 0; b <= n; ++b)
        {
          GeomLProp_SLProps lp(own, u0 + (u1 - u0) * a / n, v0 + (v1 - v0) * b / n, 2, 1e-12);
          if (!lp.IsNormalDefined())
            return no("a free-form face's normal undefined");
          // (It folds only offset towards a centre of curvature, as far as it: d·k ≥ 1 along the surface's normal; a
          // ramp's edge curling away from the wall stays clear, bop-pairs-gpf-5267's Shell 4.)
          const double kd = lp.IsCurvatureDefined() ? std::max(lp.MaxCurvature() * d, lp.MinCurvature() * d) : 0.0;
          folds += kd > 0.9;
          past += kd >= 1 - 1e-6;
          if (kd > 0.9 && dbg && folds == 1)
            std::fprintf(stderr, "quadrics: fold at (%d, %d): k %g %g /mm, d %g mm, reversed %d\n", a, b, lp.MaxCurvature() / 1e3, lp.MinCurvature() / 1e3, d * 1e3, (int)(f.Orientation() == TopAbs_REVERSED));
        }
      // (Past its centres of curvature everywhere: a round no thicker than the wall, its offset vanishing as a
      // cylinder's, below; 2ada's 1 mm round of a hole's rim at 5 mm, live 21 faces.)
      if (kept[(size_t)i] && past == (n + 1) * (n + 1))
      {
        collapse[(size_t)i] = 1;
        continue;
      }
      if (folds)
        return no("a free-form face's offset folds");
      q.d   = d;
      q.off = new Geom_OffsetSurface(q.base, d);
      continue;
    }
    if (!kept[(size_t)i])
    {
      // A removed cylinder or cone stays: the rim lies on it.
      q.ax  = q.kind == GeomAbs_Cylinder ? s.Cylinder().Position() : s.Cone().Position();
      q.ang = q.kind == GeomAbs_Cone ? s.Cone().SemiAngle() : 0.0;
      q.r   = q.kind == GeomAbs_Cylinder ? s.Cylinder().Radius() : s.Cone().RefRadius();
      q.off = BRep_Tool::Surface(f);
      continue;
    }
    // The point at (0, 0) moved along the natural normal; the offset's reference radius where its generator crosses
    // the frame's plane.
    gp_Pnt P;
    gp_Vec Du, Dv;
    s.D1(0, 0, P, Du, Dv);
    const gp_Vec N = Du.Crossed(Dv);
    if (N.Magnitude() < 1e-12)
      return no("a face's normal undefined at its frame");
    q.ax            = q.kind == GeomAbs_Cylinder ? s.Cylinder().Position() : s.Cone().Position();
    q.ang           = q.kind == GeomAbs_Cone ? s.Cone().SemiAngle() : 0.0;
    const gp_XYZ O  = q.ax.Location().XYZ(), Z = q.ax.Direction().XYZ(), X = q.ax.XDirection().XYZ();
    const gp_XYZ P1 = P.XYZ() + N.Normalized().XYZ() * d;
    const gp_XYZ G  = Dv.Normalized().XYZ();
    const double gz = G.Dot(Z);
    if (std::abs(gz) < 1e-9)
      return no("a cone's generator square to its axis");
    const gp_XYZ at0 = P1 - G * ((P1 - O).Dot(Z) / gz);
    q.r              = (at0 - O).Dot(X);
    if (q.r <= 10 * tol)
    {
      // A fillet no thicker than the wall: its offset vanishes, its neighbours' offsets meet (below).
      if (q.kind != GeomAbs_Cylinder)
        return no("a cone's offset collapses");
      collapse[(size_t)i] = 1;
      continue;
    }
    if (q.kind == GeomAbs_Cylinder)
      q.off = new Geom_CylindricalSurface(q.ax, q.r);
    else
      q.off = new Geom_ConicalSurface(q.ax, q.ang, q.r);
  }
  lap("offsets");
  (void)curved; // (planes too: those by_planes declines, e.g. a corner of four faces)
  ShapeAncMap ef, vf, ve;
  TopExp::MapShapesAndUniqueAncestors(so, TopAbs_EDGE, TopAbs_FACE, ef);
  TopExp::MapShapesAndUniqueAncestors(so, TopAbs_VERTEX, TopAbs_FACE, vf);
  TopExp::MapShapesAndUniqueAncestors(so, TopAbs_VERTEX, TopAbs_EDGE, ve);
  // Edges: their faces (a seam: the same twice), whether tangent there.
  std::vector<std::array<int, 2>> efi(ne + 1);
  std::vector<char>               seam(ne + 1), tangent(ne + 1), degen(ne + 1);
  // A curved seam (a closed loft's or swept face's): its offset is the seam's points moved along the face's normal,
  // as a curve where two faces are tangent (c2-rings-loft's ring).
  std::vector<char> cseam(ne + 1);
  std::vector<double> slack(ne + 1); // a nearly tangent edge: how far its faces' offsets part along it
  // A kept face's line tangent to a removed face: its wall ends there in a flat rim normal to it (below).
  std::vector<char> rimt(ne + 1);
  // An edge between two removed faces: a piece of it stays at each end that has a kept face, up to that face's offset
  // (the two rims' common edge there); the rest goes (a box opened on its top and front).
  std::vector<char> rr(ne + 1);
  for (int i = 1; i <= ne; ++i)
  {
    const TopoDS_Edge& e = TopoDS::Edge(edges(i));
    if (BRep_Tool::Degenerated(e))
    {
      // A sphere's pole: a degenerate edge again, at its vertex's offset.
      const ShapeList& fl = ef.FindFromKey(e);
      const int        a  = faces.FindIndex(fl.First());
      // (A ring's pieces pinched to a point between them: a ring's end, below; 2ada's round where its hole's rim
      // meets the tilted floor.)
      if (fl.Extent() == 2 && collapse[(size_t)a] && collapse[(size_t)faces.FindIndex(fl.Last())])
      {
        efi[(size_t)i]   = {a, faces.FindIndex(fl.Last())};
        degen[(size_t)i] = 1;
        continue;
      }
      // (A pointed cone's tip too, met by no other face: on its offset's own tip.)
      const bool tip = fl.Extent() == 1 && kept[(size_t)a] && !collapse[(size_t)a] && sf[(size_t)a].kind == GeomAbs_Cone
                    && vf.FindFromKey(TopExp::FirstVertex(e)).Extent() == 1;
      if (fl.Extent() != 1 || !kept[(size_t)a] || (sf[(size_t)a].kind != GeomAbs_Sphere && !tip))
      {
        if (dbg)
        {
          const gp_Pnt q = BRep_Tool::Pnt(TopExp::FirstVertex(e));
          std::fprintf(stderr, "quadrics: degenerate edge on %d face(s), face %d kind %d kept %d at %.3f %.3f %.3f\n", fl.Extent(), a, (int)sf[(size_t)a].kind, (int)kept[(size_t)a], q.X() * 1e3, q.Y() * 1e3, q.Z() * 1e3);
        }
        return no("a degenerate edge neither a kept sphere's pole nor a cone's tip");
      }
      efi[(size_t)i]   = {a, a};
      degen[(size_t)i] = 1;
      continue;
    }
    const ShapeList& fl = ef.FindFromKey(e);
    if (fl.Extent() == 1 && BRep_Tool::IsClosed(e, TopoDS::Face(fl.First())))
    {
      const int a     = faces.FindIndex(fl.First());
      efi[(size_t)i]  = {a, a};
      seam[(size_t)i] = 1;
      if (BRepAdaptor_Curve(e).GetType() != GeomAbs_Line)
      {
        if (!kept[(size_t)a] || collapse[(size_t)a])
          return no("a seam not a generator");
        cseam[(size_t)i] = 1;
      }
      continue;
    }
    if (fl.Extent() != 2)
      return no("an edge not between two faces");
    const int a = faces.FindIndex(fl.First()), b = faces.FindIndex(fl.Last());
    efi[(size_t)i] = {a, b};
    BRepAdaptor_Curve c(e);
    const double      wm = 0.5 * (c.FirstParameter() + c.LastParameter());
    const gp_Dir      na = normal_on_edge(TopoDS::Face(faces(a)), e, wm), nb = normal_on_edge(TopoDS::Face(faces(b)), e, wm);
    if (!kept[(size_t)a] && !kept[(size_t)b])
    {
      if (na.Dot(nb) > 1 - 1e-9 || BRep_Tool::Surface(TopoDS::Face(faces(a))) == BRep_Tool::Surface(TopoDS::Face(faces(b))))
        return no("two removed faces meet");
      rr[(size_t)i] = 1;
      continue;
    }
    // A kept face tangent to a removed one (a removed fillet): Parasolid cuts the kept wall off along the line of
    // tangency with a flat rim normal to it, the removed face left only in the other walls' skins (live 1752:
    // 2175.27 mm³, 16 faces; 2045). Its corners as a tangent edge's, each end split (below).
    if (na.Dot(nb) > 1 - 1e-9 && (!kept[(size_t)a] || !kept[(size_t)b]))
    {
      if (outward || c.GetType() != GeomAbs_Line)
        return no("a kept face tangent to a removed one");
      rimt[(size_t)i] = 1;
    }
    if (na.Dot(nb) > 1 - 1e-9)
    {
      tangent[(size_t)i] = 1;
    }
    else if (kept[(size_t)a] && kept[(size_t)b] && !outward)
    {
      // (Two kept faces nearly tangent all along, their offsets t apart parting by less than the edge's own tolerance
      // (t θ): tangent as far as the offset can tell (c2-rings-loft's loft sides and its cylinder, 0.04-0.09°: their
      // offsets' crossing has no well-defined place).)
      const double et = std::max(BRep_Tool::Tolerance(e), 10 * tol);
      bool         parallel = true;
      for (double w : {0.0, 0.25, 0.5, 0.75, 1.0})
      {
        const double wq = c.FirstParameter() + w * (c.LastParameter() - c.FirstParameter());
        parallel        = parallel && normal_on_edge(TopoDS::Face(faces(a)), e, wq).Angle(normal_on_edge(TopoDS::Face(faces(b)), e, wq)) * thickness <= et;
      }
      if (parallel)
        tangent[(size_t)i] = 1, slack[(size_t)i] = et;
    }
  }
  // Collapsing fillets: a strip between two tangent faces a and b and two caps. In the wall's inside the strip is
  // the edge where a's and b's offsets meet, its end arcs points (their two corners one).
  std::vector<std::array<int, 2>> across(nf + 1, {0, 0}); // a collapsing face's two tangent neighbours
  std::vector<int>                group(ne + 1, 0);       // a tangent edge of a collapsing face: that face
  std::vector<char>               gone(ne + 1);           // an end arc of a collapsing face
  std::vector<int>                ring_ends;              // (those between two collapsing faces)
  std::vector<int>                vrep(nv + 1);
  for (int i = 1; i <= nv; ++i)
    vrep[(size_t)i] = i;
  std::function<int(int)> find = [&](int i) { return vrep[(size_t)i] == i ? i : vrep[(size_t)i] = find(vrep[(size_t)i]); };
  for (int c = 1; c <= nf; ++c)
  {
    if (!collapse[(size_t)c])
      continue;
    std::vector<int> es;
    ShapeIMap        seen;
    for (TopExp_Explorer x(faces(c), TopAbs_EDGE); x.More(); x.Next())
      if (!seen.Contains(x.Current()))
      {
        seen.Add(x.Current());
        es.push_back(edges.FindIndex(x.Current()));
      }
    // (Its ends: arcs to caps, or to the next piece of a ring of them, round a hole's rim (2ada's round in two halves).)
    auto other = [&](int e) { return efi[(size_t)e][0] == c ? efi[(size_t)e][1] : efi[(size_t)e][0]; };
    // (Tangent to 1e-6 will do: its edges are its neighbours' mitre, not its own offset; 2ada's round meets its hole's
    // wall at 0.015°.)
    const auto near_tangent = [&](int e) {
      if (tangent[(size_t)e])
        return true;
      if (degen[(size_t)e] || seam[(size_t)e])
        return false;
      const TopoDS_Edge& ed = TopoDS::Edge(edges(e));
      BRepAdaptor_Curve  ec(ed);
      for (const double s : {0.1, 0.5, 0.9})
      {
        const double w = ec.FirstParameter() + s * (ec.LastParameter() - ec.FirstParameter());
        if (normal_on_edge(TopoDS::Face(faces(c)), ed, w).Dot(normal_on_edge(TopoDS::Face(faces(other(e))), ed, w)) < 1 - 1e-6)
          return false;
      }
      return true;
    };
    std::vector<int> tan, ends;
    for (int e : es)
      (near_tangent(e) && !collapse[(size_t)other(e)] ? tan : ends).push_back(e);
    if (es.size() != 4 || tan.size() != 2 || ends.size() != 2)
      return no("a collapsing fillet not a strip");
    const int a = other(tan[0]);
    const int b = other(tan[1]);
    // (One may be removed, as 2ada's 5 mm round under the opening at 5 mm: its offset vanishes on the kept one's.)
    if (a == b || collapse[(size_t)a] || collapse[(size_t)b] || (!kept[(size_t)a] && !kept[(size_t)b]))
      return no("a collapsing fillet's neighbours");
    for (int e : ends)
    {
      const int cap = other(e);
      if (cap == a || cap == b || cap == c)
        return no("a collapsing fillet's caps");
      if (collapse[(size_t)cap])
        ring_ends.push_back(e);
      // (A ring's arc between two pieces: one end of both, its corners made one once.)
      if (gone[(size_t)e])
        continue;
      gone[(size_t)e] = 1;
      TopoDS_Vertex v0, v1;
      TopExp::Vertices(TopoDS::Edge(edges(e)), v0, v1);
      const int r0 = find(verts.FindIndex(v0)), r1 = find(verts.FindIndex(v1));
      if (r0 == r1 && degen[(size_t)e])
        continue;
      if (r0 == r1)
        return no("a collapsing fillet's end arc closed");
      vrep[(size_t)r1] = r0;
    }
    across[(size_t)c] = {a, b};
    group[(size_t)tan[0]] = group[(size_t)tan[1]] = c;
  }
  // (A collapsing face's line of tangency to a removed one: the mitre of the kept one's offset and that face, no rim.)
  for (int e = 1; e <= ne; ++e)
    if (group[(size_t)e] != 0)
      rimt[(size_t)e] = 0;
  // A ring's pieces between the same two faces.
  for (const int e : ring_ends)
  {
    const auto& p = across[(size_t)efi[(size_t)e][0]];
    const auto& q = across[(size_t)efi[(size_t)e][1]];
    if (!((p[0] == q[0] && p[1] == q[1]) || (p[0] == q[1] && p[1] == q[0])))
      return no("a collapsing fillet's caps");
  }
  // Strips lower than the wall: a planar face square to a planar neighbour b across one sharp base edge, every point
  // of it nearer b than t, its edges across from the base tangent to their faces and its two other edges short ends
  // (Shell 4's 0.1 mm skirt under its front rounds). In the wall's inside it vanishes: the rounds' offsets meet b's,
  // its top edges are edges between them and b, its base and ends go, each end's two corners one.
  std::vector<char>                     strip(nf + 1);
  std::vector<std::vector<TopoDS_Edge>> base_by(ne + 1); // a strip's base edge: its top edges, in order
  std::vector<std::vector<int>>         v_faces(nv + 1), v_edges(nv + 1);
  for (int c = 1; c <= nf; ++c)
  {
    if (!kept[(size_t)c] || collapse[(size_t)c] || sf[(size_t)c].kind != GeomAbs_Plane)
      continue;
    const TopoDS_Face fc = TopoDS::Face(faces(c));
    int               nw = 0;
    for (TopExp_Explorer x(fc, TopAbs_WIRE); x.More(); x.Next())
      ++nw;
    if (nw != 1)
      continue;
    std::vector<TopoDS_Edge> uses;
    for (BRepTools_WireExplorer x(BRepTools::OuterWire(fc), fc); x.More(); x.Next())
      uses.push_back(x.Current());
    // The base: a sharp edge to a kept plane square to c, every vertex of c within t of that plane.
    int base = -1, b = -1;
    for (size_t p = 0; p < uses.size() && base < 0; ++p)
    {
      const int e = edges.FindIndex(uses[p]), o = efi[(size_t)e][0] == c ? efi[(size_t)e][1] : efi[(size_t)e][0];
      if (tangent[(size_t)e] || seam[(size_t)e] || !kept[(size_t)o] || collapse[(size_t)o] || sf[(size_t)o].kind != GeomAbs_Plane
          || std::abs(sf[(size_t)o].n.Dot(sf[(size_t)c].n)) > 1e-9 * sf[(size_t)o].n.Modulus() * sf[(size_t)c].n.Modulus())
        continue;
      const gp_Pln pb = BRepAdaptor_Surface(TopoDS::Face(faces(o))).Plane();
      bool         low = true;
      for (TopExp_Explorer x(fc, TopAbs_VERTEX); x.More() && low; x.Next())
        low = pb.Distance(BRep_Tool::Pnt(TopoDS::Vertex(x.Current()))) < 0.9 * t;
      if (low)
      {
        base = (int)p;
        b    = o;
      }
    }
    if (base < 0)
      continue;
    // From the base round: an end, the top edges (tangent), the other end.
    const size_t n = uses.size();
    if (n < 4)
      continue;
    const int e_end1 = edges.FindIndex(uses[(base + 1) % n]), e_end2 = edges.FindIndex(uses[(base + n - 1) % n]);
    std::vector<TopoDS_Edge> top;
    bool                     ok = true;
    for (size_t p = 2; p + 1 < n && ok; ++p)
    {
      const int e = edges.FindIndex(uses[(base + p) % n]), o = efi[(size_t)e][0] == c ? efi[(size_t)e][1] : efi[(size_t)e][0];
      ok = tangent[(size_t)e] && !seam[(size_t)e] && kept[(size_t)o] && !collapse[(size_t)o] && o != b;
      top.push_back(uses[(base + p) % n]);
    }
    for (const int e : {e_end1, e_end2})
    {
      const int o = efi[(size_t)e][0] == c ? efi[(size_t)e][1] : efi[(size_t)e][0];
      ok        = ok && !tangent[(size_t)e] && !seam[(size_t)e] && kept[(size_t)o] && BRepAdaptor_Curve(TopoDS::Edge(edges(e))).GetType() == GeomAbs_Line;
    }
    if (!ok || top.empty() || e_end1 == e_end2)
      continue;
    strip[(size_t)c]                                      = 1;
    const int eb                                          = edges.FindIndex(uses[base]);
    gone[(size_t)eb] = gone[(size_t)e_end1] = gone[(size_t)e_end2] = 1;
    // (Its top edges in order; b's wire takes them from the base's start, either way round: below.)
    base_by[(size_t)eb] = top;
    for (const TopoDS_Edge& e : top)
    {
      const int k = edges.FindIndex(e);
      (efi[(size_t)k][0] == c ? efi[(size_t)k][0] : efi[(size_t)k][1]) = b;
      tangent[(size_t)k] = 0;
    }
    for (const int e : {e_end1, e_end2})
    {
      TopoDS_Vertex v0, v1;
      TopExp::Vertices(TopoDS::Edge(edges(e)), v0, v1);
      const int r0 = find(verts.FindIndex(v0)), r1 = find(verts.FindIndex(v1));
      if (r0 != r1)
        vrep[(size_t)r1] = r0;
    }
  }
  // The faces and edges at each of the strips' vertices: b for the strip, and both corners' where they're one.
  if (std::any_of(strip.begin(), strip.end(), [](char x) { return x != 0; }))
    for (int i = 1; i <= nv; ++i)
    {
      const int r = find(i);
      for (int j = 1; j <= nv; ++j)
      {
        if (find(j) != r)
          continue;
        const TopoDS_Vertex& vj = TopoDS::Vertex(verts(j));
        for (ShapeList::Iterator it(vf.FindFromKey(vj)); it.More(); it.Next())
          v_faces[(size_t)i].push_back(faces.FindIndex(it.Value()));
        for (ShapeList::Iterator it(ve.FindFromKey(vj)); it.More(); it.Next())
          if (!gone[(size_t)edges.FindIndex(it.Value())])
            v_edges[(size_t)i].push_back(edges.FindIndex(it.Value()));
      }
      bool on_strip = false;
      for (int f : v_faces[(size_t)i])
        on_strip = on_strip || strip[(size_t)f];
      if (!on_strip)
      {
        v_faces[(size_t)i].clear();
        v_edges[(size_t)i].clear();
        continue;
      }
      // The strip's faces out, the base's in (where the strip was).
      std::vector<int> fs2;
      for (int f : v_faces[(size_t)i])
        if (!strip[(size_t)f] && std::find(fs2.begin(), fs2.end(), f) == fs2.end())
          fs2.push_back(f);
      for (int e : v_edges[(size_t)i])
        for (int f : efi[(size_t)e])
          if (std::find(fs2.begin(), fs2.end(), f) == fs2.end())
            fs2.push_back(f);
      v_faces[(size_t)i] = fs2;
      std::sort(v_edges[(size_t)i].begin(), v_edges[(size_t)i].end());
      v_edges[(size_t)i].erase(std::unique(v_edges[(size_t)i].begin(), v_edges[(size_t)i].end()), v_edges[(size_t)i].end());
    }
  // Vertices: three faces (two tangent: along their offset tangent line), or a closed face's seam and one face.
  std::vector<gp_XYZ> pts(nv + 1);
  std::vector<int>    run_corners; // (corners within a run of edges between two faces)
  // Vertices whose offsets are two corners and an edge between them (four faces, two tangent edges on one): the
  // second corner, for the tangent edge e2 and the edge w2 across; pts holds the first, for e1 and w1.
  struct SplitCorner
  {
    int           v, hinge, wall, e1, e2, w1, w2;
    gp_XYZ        pb;
    TopoDS_Vertex vb;
    TopoDS_Edge   bridge;
    // A flat rim's end: the first corner on the rim's plane, the second on the line of tangency itself (where the
    // wall's offset crosses it), the bridge on the wall's offset (hinge and e1 / e2 unused, -1).
    bool rim = false;
    // (Both flat rims' ends at a vertex where every face is tangent to the removed one (a round's corner touching it at
    // a point): the second corner the vertex itself, the bridge straight down to the offsets' corner, both rims'.)
    bool at_vertex = false;
    // (A fan's corner: one of a vertex's where more planes' offsets don't meet in a point, its bridge from corner
    // `from` (-1: the vertex's first) and `ends` the edges ending at it; e1 / w1 the hinge's / wall's edge on the from
    // side of its corners, e2 / w2 its other.)
    bool fan     = false;
    int  from    = -1;
    int  ends[2] = {-1, -1};
  };
  std::vector<SplitCorner> splits;
  std::vector<int>         vsplit(nv + 1, -1);
  std::vector<int>         vsplit2(nv + 1, -1); // (a flat rim's end that is a one-tangent corner too: that split)
  for (int i = 1; i <= nv; ++i)
  {
    const TopoDS_Vertex& v  = TopoDS::Vertex(verts(i));
    const gp_Pnt         V  = BRep_Tool::Pnt(v);
    const ShapeList&     fl = vf.FindFromKey(v);
    std::vector<int>     fs = v_faces[(size_t)i];
    if (fs.empty())
      for (ShapeList::Iterator it(fl); it.More(); it.Next())
        fs.push_back(faces.FindIndex(it.Value()));
    std::vector<int> es = v_edges[(size_t)i];
    if (es.empty())
      for (ShapeList::Iterator it(ve.FindFromKey(v)); it.More(); it.Next())
        es.push_back(edges.FindIndex(it.Value()));
    // (An end of an edge between two removed faces: a corner of three faces, the kept one's offset meeting both.)
    if (std::any_of(es.begin(), es.end(), [&](int e) { return rr[(size_t)e] != 0; })
        && (fs.size() != 3 || es.size() != 3 || find(i) != i || !v_faces[(size_t)i].empty()
            || std::any_of(es.begin(), es.end(), [&](int e) { return tangent[(size_t)e] || seam[(size_t)e] || degen[(size_t)e] || group[(size_t)e] != 0 || gone[(size_t)e]; })
            || std::any_of(fs.begin(), fs.end(), [&](int f) { return collapse[(size_t)f] || strip[(size_t)f]; })))
      return no("two removed faces meet at a corner of more faces");
    auto n_at = [&](int f) { return gp_Vec(normal_at_vertex(TopoDS::Face(faces(f)), v)).XYZ(); };
    // The corner on tangent edge `tp` (between `a` and another face) where its offset meets face `third`'s; the reason
    // where it isn't found.
    auto tangent_corner = [&](int tp, int a, int third, gp_XYZ& x) -> const char* {
      BRepAdaptor_Curve c(TopoDS::Edge(edges(tp)));
      if (c.GetType() == GeomAbs_Circle)
      {
        // Faces tangent along a circle: their offsets meet along the circle moved along the normals, in its plane.
        const gp_Circ     ci = c.Circle();
        quad::Surf        pl;
        pl.kind               = GeomAbs_Plane;
        pl.n                  = ci.Axis().Direction().XYZ();
        pl.c                  = pl.n.Dot(ci.Location().XYZ());
        const quad::Surf* s3[3] = {&sf[(size_t)a], &sf[(size_t)third], &pl};
        const gp_XYZ x0 = V.XYZ() - n_at(a) * t - n_at(third) * (third >= 0 && kept[(size_t)third] ? t : 0.0);
        x               = x0;
        if (third < 0)
          return "a tangent circle's corner not found";
        if (!quad::solve3(s3, x, size))
        {
          // (The third face tangent to the circle at the vertex: the offset circle crosses its offset to either side,
          // √(2 r t) along the edge from a start that is singular; 26e0's wall touching a round's top circle.)
          gp_Pnt     p;
          gp_Vec     d;
          const bool at0 = c.Value(c.FirstParameter()).Distance(V) <= c.Value(c.LastParameter()).Distance(V);
          c.D1(at0 ? c.FirstParameter() : c.LastParameter(), p, d);
          if (d.Magnitude() < 1e-12)
            return "a tangent circle's corner not found";
          x = x0 + d.Normalized().XYZ() * ((at0 ? 1.0 : -1.0) * std::sqrt(2.0 * ci.Radius() * t));
          if (!quad::solve3(s3, x, size))
            return "a tangent circle's corner not found";
        }
      }
      else if (c.GetType() == GeomAbs_Line)
      {
        gp_Pnt p0;
        gp_Vec d0;
        c.D1(c.FirstParameter(), p0, d0);
        const gp_XYZ o = V.XYZ() - n_at(a) * t;
        if (third < 0 || !quad::solve_line(sf[(size_t)third], o, d0.Normalized().XYZ(), x, size))
          return "a tangent line's corner not found";
      }
      else
      {
        // Tangent along another curve: on the curve moved along the faces' common normal (as its offset edge, below),
        // where it meets the third face's offset (Newton in the curve's parameter, from the vertex's end).
        if (third < 0)
          return "a tangent curve's corner not found";
        const double s0 = c.FirstParameter(), s1 = c.LastParameter();
        double       s  = c.Value(s0).Distance(V) <= c.Value(s1).Distance(V) ? s0 : s1;
        const TopoDS_Face fa = TopoDS::Face(faces(a));
        // (On a free-form face: its curve there traced on the offset, exact and on past the face.)
        double                          g0, g1;
        const occ::handle<Geom2d_Curve> pc = sf[(size_t)a].general && kept[(size_t)a] ? BRep_Tool::CurveOnSurface(TopoDS::Edge(edges(tp)), fa, g0, g1) : nullptr;
        auto q = [&](double u) {
          if (!pc.IsNull())
          {
            const gp_Pnt2d uv = pc->Value(u);
            return sf[(size_t)a].off->Value(uv.X(), uv.Y()).XYZ();
          }
          const gp_Pnt p = c.Value(u);
          return p.XYZ() - gp_Vec(normal_at(fa, p)).XYZ() * t;
        };
        bool found = false;
        {
          // The root nearest the vertex first: the first sign change from its end (samples closer near it), bisected
          // (Newton from the end can jump to another crossing: Shell 4's ramp edge, 38 mm off).
          const double end = s == s0 ? s1 : s0;
          double       pa = s, fa0 = quad::eval(sf[(size_t)third], q(s));
          for (int k = 1; k <= 64 && !found; ++k)
          {
            const double pb = s + (end - s) * (k / 64.0) * (k / 64.0), fb = quad::eval(sf[(size_t)third], q(pb));
            if ((fa0 < 0) == (fb < 0))
            {
              pa  = pb;
              fa0 = fb;
              continue;
            }
            double lo = pa, hi = pb, flo = fa0;
            for (int it = 0; it < 100 && std::abs(hi - lo) > 1e-15 * std::abs(s1 - s0); ++it)
            {
              const double m = 0.5 * (lo + hi), fm = quad::eval(sf[(size_t)third], q(m));
              if ((fm < 0) == (flo < 0))
              {
                lo  = m;
                flo = fm;
              }
              else
                hi = m;
            }
            s     = 0.5 * (lo + hi);
            x     = q(s);
            found = true;
          }
        }
        for (int it = 0; it < 60 && !found; ++it)
        {
          const double f = quad::eval(sf[(size_t)third], q(s));
          if (std::abs(f) < 1e-13 * size)
          {
            x     = q(s);
            found = true;
            break;
          }
          const double h  = 1e-7 * (s1 - s0);
          const double df = (quad::eval(sf[(size_t)third], q(s + h)) - quad::eval(sf[(size_t)third], q(s - h))) / (2 * h);
          if (std::abs(df) < 1e-300)
            break;
          s -= f / df;
        }
        if (!found)
          return "a tangent curve's corner not found";
      }
      return nullptr;
    };
    gp_XYZ      x;
    SplitCorner sp_one{};
    const auto  col = std::find_if(fs.begin(), fs.end(), [&](int f) { return collapse[(size_t)f] != 0; });
    // Every face tangent there (a sphere's pole on a plane, a corner sphere's point on two fillets and a side): each
    // offset passes V moved in along the common normal.
    bool all_tangent = fs.size() >= 2 && col == fs.end();
    for (size_t p = 0; p < fs.size() && all_tangent; ++p)
      all_tangent = kept[(size_t)fs[p]] && (n_at(fs[p]).Dot(n_at(fs[0])) > 1 - 1e-9 || (!outward && gp_Dir(n_at(fs[p])).Angle(gp_Dir(n_at(fs[0]))) * thickness <= std::max(BRep_Tool::Tolerance(v), 10 * tol)));
    // (Every face tangent there, one of them a removed plane whose two edges there are flat rims' lines: cf-snap-hook's
    // Shell 1, a round's corner torus touching the removed top where its cylinder's and cone's rims meet.)
    bool rim_point = !outward && !all_tangent && col == fs.end() && find(i) == i
                  && std::count_if(fs.begin(), fs.end(), [&](int f) { return !kept[(size_t)f]; }) == 1
                  && std::count_if(es.begin(), es.end(), [&](int e) { return rimt[(size_t)e] != 0; }) == 2
                  && std::all_of(es.begin(), es.end(), [&](int e) { return tangent[(size_t)e] != 0 && seam[(size_t)e] == 0 && group[(size_t)e] == 0; });
    for (size_t p = 0; p < fs.size() && rim_point; ++p)
      rim_point = n_at(fs[p]).Dot(n_at(fs[0])) > 1 - 1e-9 && (kept[(size_t)fs[p]] || BRepAdaptor_Surface(TopoDS::Face(faces(fs[p]))).GetType() == GeomAbs_Plane);
    if (all_tangent)
      x = V.XYZ() - n_at(fs[0]) * t;
    else if (rim_point)
    {
      if (dbg)
        std::fprintf(stderr, "quadrics: two flat rims meet at %.4f %.4f %.4f mm\n", V.X() * 1e3, V.Y() * 1e3, V.Z() * 1e3);
      x = V.XYZ() - n_at(fs[0]) * t;
      SplitCorner sp{};
      sp.v     = i;
      sp.hinge = sp.e1 = sp.e2 = sp.wall = sp.w1 = sp.w2 = -1;
      sp.rim = sp.at_vertex = true;
      sp.pb    = V.XYZ();
      vsplit[(size_t)i] = (int)splits.size();
      splits.push_back(sp);
    }
    else if (col != fs.end())
    {
      // A corner of a collapsing fillet: where its neighbours' offsets meet the cap's.
      const int c = *col;
      const int nc = (int)std::count_if(fs.begin(), fs.end(), [&](int f) { return collapse[(size_t)f] != 0; });
      // (Between two pieces of a ring: on the neighbours' offsets in the plane of the arc between the pieces.)
      const auto ring_arc = std::find_if(ring_ends.begin(), ring_ends.end(), [&](int e) {
        TopoDS_Vertex v0, v1;
        TopExp::Vertices(TopoDS::Edge(edges(e)), v0, v1);
        return find(verts.FindIndex(v0)) == find(i);
      });
      const bool pinch = ring_arc != ring_ends.end() && degen[(size_t)*ring_arc];
      if (nc == 2 && ring_arc != ring_ends.end() && fs.size() == (pinch ? 4u : 3u))
      {
        const int         a  = across[(size_t)c][0], b = across[(size_t)c][1];
        BRepAdaptor_Curve rc(TopoDS::Edge(edges(*ring_arc)));
        const gp_Pnt      r0 = pinch ? V : rc.Value(rc.FirstParameter()), r1 = pinch ? V : rc.Value(rc.LastParameter());
        const gp_Pnt      rm = pinch ? V : rc.Value(0.5 * (rc.FirstParameter() + rc.LastParameter()));
        // (A pinched one's plane holds both neighbours' normals, as an arc's does.)
        const gp_Vec pn = pinch ? gp_Vec(normal_at(TopoDS::Face(faces(a)), V)).Crossed(gp_Vec(normal_at(TopoDS::Face(faces(b)), V)))
                                : gp_Vec(r0, r1).Crossed(gp_Vec(r0, rm));
        if (pn.Magnitude() < 1e-9)
          return no("a ring's arc straight");
        quad::Surf pl;
        pl.kind                 = GeomAbs_Plane;
        pl.n                    = pn.Normalized().XYZ();
        pl.c                    = pl.n.Dot(r0.XYZ());
        const quad::Surf* s3[3] = {&sf[(size_t)a], &sf[(size_t)b], &pl};
        // (From the arc's middle, moved in along both neighbours' normals.)
        x = rm.XYZ() - (gp_Vec(normal_at(TopoDS::Face(faces(a)), rm)).XYZ() + gp_Vec(normal_at(TopoDS::Face(faces(b)), rm)).XYZ()) * t;
        if (!quad::solve3(s3, x, size))
          return no("a ring's corner not found");
      }
      else if (fs.size() != 3 || nc != 1)
        return no("a collapsing fillet's corner not of three faces");
      else
      {
      int cap = 0;
      for (int f : fs)
        if (f != c && f != across[(size_t)c][0] && f != across[(size_t)c][1])
          cap = f;
      const int         a = across[(size_t)c][0], b = across[(size_t)c][1];
      const quad::Surf* s3[3] = {&sf[(size_t)a], &sf[(size_t)b], &sf[(size_t)cap]};
      x = V.XYZ() - n_at(a) * (kept[(size_t)a] ? t : 0.0) - n_at(b) * (kept[(size_t)b] ? t : 0.0) - n_at(cap) * (kept[(size_t)cap] ? t : 0.0);
      if (cap == 0 || !quad::solve3(s3, x, size))
        return no("a collapsing fillet's corner not found");
      }
    }
    else if (fs.size() == 3 && es.size() == 3)
    {
      int tp = -1;
      for (int e : es)
        if (tangent[(size_t)e])
          tp = tp < 0 ? e : -2;
      if (tp == -2)
        return no("a corner of two tangent edges");
      if (tp > 0)
      {
        const int a = efi[(size_t)tp][0], b = efi[(size_t)tp][1];
        int       third = -1;
        for (int f : fs)
          if (f != a && f != b)
            third = f;
        if (const char* why = tangent_corner(tp, a, third, x))
          return no(why);
        if (rimt[(size_t)tp])
        {
          // A flat rim's end: the first corner (x) where the line's offset meets the third face's, on the rim's plane;
          // the second where the line itself does, the removed face's offset edge across starting there.
          const int k = kept[(size_t)a] ? a : b, r = k == a ? b : a;
          if (third < 0 || !kept[(size_t)third] || find(i) != i)
            return no("a flat rim's end not on a kept face");
          SplitCorner sp{};
          sp.v     = i;
          sp.hinge = sp.e1 = sp.e2 = -1;
          sp.wall  = third;
          sp.rim   = true;
          sp.w1 = sp.w2 = -1;
          for (int e : es)
          {
            const int p = efi[(size_t)e][0], q = efi[(size_t)e][1];
            if ((p == k && q == third) || (q == k && p == third))
              sp.w1 = e;
            if ((p == r && q == third) || (q == r && p == third))
              sp.w2 = e;
          }
          BRepAdaptor_Curve c(TopoDS::Edge(edges(tp)));
          gp_Pnt            p0;
          gp_Vec            d0;
          c.D1(c.FirstParameter(), p0, d0);
          gp_XYZ y;
          if (sp.w1 < 0 || sp.w2 < 0 || !quad::solve_line(sf[(size_t)third], V.XYZ(), d0.Normalized().XYZ(), y, size))
            return no("a flat rim's end not found");
          // (Within the line: the wall's offset crosses it.)
          const double along = (y - V.XYZ()).Dot(d0.Normalized().XYZ()), len = c.Value(c.FirstParameter()).Distance(c.Value(c.LastParameter()));
          if (std::abs(along) <= 10 * tol || std::abs(along) >= len - 10 * tol)
            return no("a flat rim's end off its line");
          sp.pb             = y;
          vsplit[(size_t)i] = (int)splits.size();
          splits.push_back(sp);
        }
      }
      else
      {
        const quad::Surf* s3[3] = {&sf[(size_t)fs[0]], &sf[(size_t)fs[1]], &sf[(size_t)fs[2]]};
        const gp_XYZ      x0 = V.XYZ() - (n_at(fs[0]) * (kept[(size_t)fs[0]] ? t : 0.0) + n_at(fs[1]) * (kept[(size_t)fs[1]] ? t : 0.0) + n_at(fs[2]) * (kept[(size_t)fs[2]] ? t : 0.0));
        x = x0;
        // (Each start's feet found afresh, not from the last corner's: a foot from there landed on the far side of
        // c2-impeller-loft's Gehäuse loft on macOS 26, and the solve circled.)
        auto fresh = [&] {
          for (const quad::Surf* q : s3)
            q->has_hint = false;
        };
        fresh();
        if (!quad::solve3(s3, x, size))
        {
          // (A start on a removed face's line of tangency is a saddle: start again a wall's thickness along each of
          // the vertex's edges, both ways; the solution nearest the corner.)
          bool   found = false;
          double best  = 0;
          for (int e : es)
          {
            BRepAdaptor_Curve c(TopoDS::Edge(edges(e)));
            const double      u = std::abs(c.Value(c.FirstParameter()).Distance(V)) < std::abs(c.Value(c.LastParameter()).Distance(V)) ? c.FirstParameter() : c.LastParameter();
            gp_Pnt            p0;
            gp_Vec            d0;
            c.D1(u, p0, d0);
            if (d0.Magnitude() < 1e-12)
              continue;
            for (double sg : {1.0, -1.0})
            {
              gp_XYZ y = x0 + d0.Normalized().XYZ() * (sg * t);
              fresh();
              if (!quad::solve3(s3, y, size))
                continue;
              // On a removed face: within its patch (the other root of a removed cylinder lies off it).
              bool on = true;
              for (int f : fs)
                if (!kept[(size_t)f] && sf[(size_t)f].kind != GeomAbs_Plane)
                {
                  const TopoDS_Face&         rf = TopoDS::Face(faces(f));
                  GeomAPI_ProjectPointOnSurf pr(gp_Pnt(y), BRep_Tool::Surface(rf));
                  double                     u0, u1, v0, v1, pu, pv;
                  BRepTools::UVBounds(rf, u0, u1, v0, v1);
                  if (pr.NbPoints() == 0)
                  {
                    on = false;
                    continue;
                  }
                  pr.LowerDistanceParameters(pu, pv);
                  const double eu = 1e-6 * (u1 - u0) + 1e-9, ev = 1e-6 * (v1 - v0) + 1e-9;
                  on = on && pu >= u0 - eu && pu <= u1 + eu && pv >= v0 - ev && pv <= v1 + ev;
                }
              if (on && (!found || (y - V.XYZ()).Modulus() < best))
              {
                found = true;
                best  = (y - V.XYZ()).Modulus();
                x     = y;
              }
            }
          }
          if (!found)
          {
            if (dbg)
            {
              std::fprintf(stderr, "quadrics: corner at %g %g %g, faces", V.X() * 1e3, V.Y() * 1e3, V.Z() * 1e3);
              for (int f : fs)
                std::fprintf(stderr, " %d (kind %d kept %d general %d)", f, (int)sf[(size_t)f].kind, (int)kept[(size_t)f], (int)sf[(size_t)f].general);
              for (int a1 = 0; a1 < 3; ++a1)
                for (int b1 = a1 + 1; b1 < 3; ++b1)
                  std::fprintf(stderr, " angle %d-%d %.4g deg", fs[(size_t)a1], fs[(size_t)b1], std::acos(std::min(1.0, n_at(fs[(size_t)a1]).Dot(n_at(fs[(size_t)b1])))) * 180 / M_PI);
              std::fprintf(stderr, "\n");
            }
            return no("a corner's offsets don't meet");
          }
        }
      }
    }
    else if (fs.size() == 4 && es.size() == 4 && std::count_if(es.begin(), es.end(), [&](int e) { return tangent[(size_t)e] != 0; }) == 2
             && std::none_of(es.begin(), es.end(), [&](int e) { return seam[(size_t)e] != 0 || group[(size_t)e] != 0; })
             && std::count_if(fs.begin(), fs.end(), [&](int f) { return kept[(size_t)f] == 0; }) <= 1)
    {
      // Two tangent edges on one face (the hinge) and a wall across (Shell 4: a ramp tangent to a fillet tangent to
      // the top, ending on a round wall): the offsets meet in two corners, each tangent edge's where it meets the
      // wall's offset, and the cavity has an edge between them on the hinge's and the wall's offsets (Parasolid's).
      // (A removed wall alike, its offset itself: c2-rings-loft's Shell 1 with Extrude 1 at 9.6 mm, its fillet's
      // tangent edges ending on the removed face.)
      SplitCorner sp{};
      sp.v = i;
      sp.e1 = sp.e2 = sp.w1 = sp.w2 = -1;
      for (int e : es)
        if (tangent[(size_t)e])
          (sp.e1 < 0 ? sp.e1 : sp.e2) = e;
      const int a1 = efi[(size_t)sp.e1][0], b1 = efi[(size_t)sp.e1][1], a2 = efi[(size_t)sp.e2][0], b2 = efi[(size_t)sp.e2][1];
      sp.hinge = (a1 == a2 || a1 == b2) ? a1 : (b1 == a2 || b1 == b2) ? b1 : -1;
      if (sp.hinge < 0)
      {
        // Two tangent edges across (two smooth sheets meeting along a crease through the vertex; c2-rings-loft's
        // Shell 1 after the ring's Ø20.5 edit): along the crease's offset one sheet's face changes where its tangent
        // edge's offset crosses, then the other's, and between the two corners runs an edge on two faces that don't
        // meet in the solid (the first's second face and the other's first). Of the two pairings, the one whose
        // corners come in that order along the crease.
        int sh[2] = {-1, -1};
        for (int e : es)
          if (!tangent[(size_t)e])
            (sh[0] < 0 ? sh[0] : sh[1]) = e;
        auto away = [&](int e) {
          BRepAdaptor_Curve c(TopoDS::Edge(edges(e)));
          const bool        first = c.Value(c.FirstParameter()).Distance(V) <= c.Value(c.LastParameter()).Distance(V);
          gp_Pnt            p;
          gp_Vec            d;
          c.D1(first ? c.FirstParameter() : c.LastParameter(), p, d);
          return d.Magnitude() < 1e-12 ? gp_XYZ() : (first ? d : -d).Normalized().XYZ();
        };
        auto in = [&](int f, int e) { return efi[(size_t)e][0] == f || efi[(size_t)e][1] == f; };
        auto side = [&](int e, int sharp) { return in(efi[(size_t)e][0], sharp) ? efi[(size_t)e][0] : efi[(size_t)e][1]; };
        int found = 0;
        for (int k = 0; k < 2 && sh[1] >= 0; ++k)
        {
          const int s1 = sh[k], s2 = sh[1 - k];
          if (!in(side(sp.e1, s1), s1) || !in(side(sp.e2, s1), s1) || !in(side(sp.e1, s2), s2) || !in(side(sp.e2, s2), s2))
            continue;
          SplitCorner c = sp;
          c.hinge = side(sp.e1, s2);
          c.wall  = side(sp.e2, s1);
          c.w1    = s1;
          c.w2    = sp.e2;
          c.e2    = s2;
          gp_XYZ c1;
          if (tangent_corner(sp.e1, side(sp.e1, s1), c.wall, c1) || tangent_corner(sp.e2, side(sp.e2, s2), c.hinge, c.pb))
            continue;
          // (One corner both ways, as where two rounds of one radius meet: no order to ask for.)
          if ((c.pb - c1).Modulus() <= 10 * tol)
          {
            found = 1;
            x     = c1;
            sp    = c;
            break;
          }
          const gp_XYZ along = away(s2) - away(s1);
          if (along.Modulus() < 1e-9 || (c1 - V.XYZ()).Dot(along) > (c.pb - V.XYZ()).Dot(along))
            continue;
          if (++found > 1)
            break;
          x  = c1;
          sp = c;
        }
        if (dbg)
          std::fprintf(stderr, "quadrics: tangent edges across at %.4f %.4f %.4f mm: %d pairings in order (sharp %d %d, root %d)\n", V.X() * 1e3, V.Y() * 1e3, V.Z() * 1e3, found, sh[0], sh[1], (int)(find(i) == i));
        if (found != 1 || find(i) != i || std::any_of(fs.begin(), fs.end(), [&](int f) { return !kept[(size_t)f]; }))
          return no("a corner of two tangent edges on no common face");
        if ((sp.pb - x).Modulus() > 10 * tol)
        {
          vsplit[(size_t)i] = (int)splits.size();
          splits.push_back(sp);
        }
      }
      else
      {
        const int x1 = a1 == sp.hinge ? b1 : a1, x2 = a2 == sp.hinge ? b2 : a2;
        sp.wall = -1;
        for (int f : fs)
          if (f != sp.hinge && f != x1 && f != x2)
            sp.wall = f;
        for (int e : es)
        {
          const int p = efi[(size_t)e][0], q = efi[(size_t)e][1];
          if ((p == x1 && q == sp.wall) || (q == x1 && p == sp.wall))
            sp.w1 = e;
          if ((p == x2 && q == sp.wall) || (q == x2 && p == sp.wall))
            sp.w2 = e;
        }
        if (sp.wall < 0 || sp.w1 < 0 || sp.w2 < 0 || find(i) != i)
          return no("a corner of four faces not two tangent edges and a wall");
        if (!kept[(size_t)sp.hinge] || !kept[(size_t)x1] || !kept[(size_t)x2])
          return no("a corner of two tangent edges on a removed face");
        if (const char* why = tangent_corner(sp.e1, efi[(size_t)sp.e1][0], sp.wall, x))
          return no(why);
        if (const char* why = tangent_corner(sp.e2, efi[(size_t)sp.e2][0], sp.wall, sp.pb))
          return no(why);
        if ((sp.pb - x).Modulus() > 10 * tol)
        {
          vsplit[(size_t)i] = (int)splits.size();
          splits.push_back(sp);
        }
      }
    }
    else if (fs.size() == 4 && es.size() == 4 && std::count_if(es.begin(), es.end(), [&](int e) { return tangent[(size_t)e] != 0; }) == 1
             && std::any_of(es.begin(), es.end(), [&](int e) { return rimt[(size_t)e] != 0; })
             && std::none_of(es.begin(), es.end(), [&](int e) { return seam[(size_t)e] != 0 || group[(size_t)e] != 0; }) && find(i) == i)
    {
      // A flat rim's end with two faces across, n1 by the removed face r and n2 by the kept wall k (c2 shell-hang
      // Shell 3's Part 2: a quarter round tangent to the removed floor, a chamfer under its end and a step beside it):
      // the rim's corners on n1's offset (the line's offset's, the line's own) and, as a one-tangent corner, where
      // k's, n2's and n1's offsets meet, an edge on k's and n1's from the first.
      const int et = *std::find_if(es.begin(), es.end(), [&](int e) { return rimt[(size_t)e] != 0; });
      const int k  = kept[(size_t)efi[(size_t)et][0]] ? efi[(size_t)et][0] : efi[(size_t)et][1], r = k == efi[(size_t)et][0] ? efi[(size_t)et][1] : efi[(size_t)et][0];
      auto      edge_of = [&](int p, int q) {
        for (int e : es)
          if ((efi[(size_t)e][0] == p && efi[(size_t)e][1] == q) || (efi[(size_t)e][0] == q && efi[(size_t)e][1] == p))
            return e;
        return -1;
      };
      int n1 = -1, n2 = -1;
      for (int f : fs)
        if (f != k && f != r)
          (edge_of(r, f) >= 0 ? n1 : n2) = f;
      if (n1 < 0 || n2 < 0 || !kept[(size_t)n1] || !kept[(size_t)n2] || sf[(size_t)n1].kind != GeomAbs_Plane || edge_of(k, n2) < 0 || edge_of(n1, n2) < 0)
        return no("a flat rim's end of four faces not as a chamfer and a step");
      if (const char* why = tangent_corner(et, k, n1, x))
        return no(why);
      BRepAdaptor_Curve c(TopoDS::Edge(edges(et)));
      gp_Pnt            p0;
      gp_Vec            d0;
      c.D1(c.FirstParameter(), p0, d0);
      SplitCorner rs{};
      rs.v     = i;
      rs.hinge = rs.e1 = rs.e2 = -1;
      rs.wall  = n1;
      rs.rim   = true;
      rs.w1    = edge_of(n1, n2); // (its edge from the first corner in n1's wire: the other split's)
      rs.w2    = edge_of(r, n1);
      if (!quad::solve_line(sf[(size_t)n1], V.XYZ(), d0.Normalized().XYZ(), rs.pb, size))
        return no("a flat rim's end not found");
      const double along = (rs.pb - V.XYZ()).Dot(d0.Normalized().XYZ()), len = c.Value(c.FirstParameter()).Distance(c.Value(c.LastParameter()));
      if (std::abs(along) <= 10 * tol || std::abs(along) >= len - 10 * tol)
        return no("a flat rim's end off its line");
      SplitCorner ts{};
      ts.v     = i;
      ts.hinge = k;
      ts.wall  = n1;
      ts.e1    = et;
      ts.e2    = edge_of(k, n2);
      ts.w1    = edge_of(n1, r);
      ts.w2    = edge_of(n1, n2);
      const quad::Surf* s3[3] = {&sf[(size_t)k], &sf[(size_t)n2], &sf[(size_t)n1]};
      // (From a wall along n1's and n2's edge: at the vertex the round's offset lies square to the other two.)
      gp_XYZ step;
      {
        BRepAdaptor_Curve ce(TopoDS::Edge(edges(ts.w2)));
        const bool        first = ce.Value(ce.FirstParameter()).Distance(V) <= ce.Value(ce.LastParameter()).Distance(V);
        gp_Pnt            q0;
        gp_Vec            dq;
        ce.D1(first ? ce.FirstParameter() : ce.LastParameter(), q0, dq);
        if (dq.Magnitude() > 1e-300)
          step = (first ? dq : -dq).Normalized().XYZ();
      }
      const gp_XYZ x0 = V.XYZ() - (n_at(k) + n_at(n2) + n_at(n1)) * t + step * t;
      ts.pb           = x0;
      const bool ok = quad::solve3(s3, ts.pb, size) || (ts.pb = x0, quad::solve3_damped(s3, ts.pb, size));
      if (!ok || (ts.pb - V.XYZ()).Modulus() > 1e3 * thickness + 1e3 * tol || (ts.pb - x).Modulus() <= 10 * tol)
        return no("a flat rim's end's corner across not found");
      if (dbg)
        std::fprintf(stderr, "quadrics: a flat rim's end at %.4f %.4f %.4f mm with a step: corners %.4f %.4f %.4f, %.4f %.4f %.4f, %.4f %.4f %.4f\n", V.X() * 1e3, V.Y() * 1e3, V.Z() * 1e3, rs.pb.X() * 1e3, rs.pb.Y() * 1e3, rs.pb.Z() * 1e3, x.X() * 1e3, x.Y() * 1e3, x.Z() * 1e3, ts.pb.X() * 1e3, ts.pb.Y() * 1e3, ts.pb.Z() * 1e3);
      vsplit[(size_t)i] = (int)splits.size();
      splits.push_back(rs);
      vsplit2[(size_t)i] = (int)splits.size();
      splits.push_back(ts);
    }
    else if (fs.size() == 4 && es.size() == 4 && std::count_if(es.begin(), es.end(), [&](int e) { return tangent[(size_t)e] != 0; }) == 1
             && std::none_of(es.begin(), es.end(), [&](int e) { return seam[(size_t)e] != 0 || group[(size_t)e] != 0 || rimt[(size_t)e] != 0; })
             && std::all_of(fs.begin(), fs.end(), [&](int f) { return kept[(size_t)f] != 0; }) && find(i) == i)
    {
      // One tangent edge (between t1 and t2) and two sharp faces across, n1 by t1 and n2 by t2, meeting each other
      // (c2 shell-hang's Shell 5: a round tangent to the floor ending on a step, a groove's slope under both): t1's
      // and t2's offsets touch along the edge's, which meets n1's in the first corner; t2's, n2's and n1's meet in the
      // second, and between the two runs an edge on t2's and n1's offsets. Of the two ways round, the one whose
      // corners are found.
      const int et = *std::find_if(es.begin(), es.end(), [&](int e) { return tangent[(size_t)e] != 0; });
      auto      edge_of = [&](int p, int q) {
        for (int e : es)
          if ((efi[(size_t)e][0] == p && efi[(size_t)e][1] == q) || (efi[(size_t)e][0] == q && efi[(size_t)e][1] == p))
            return e;
        return -1;
      };
      int found = 0;
      for (int k = 0; k < 2; ++k)
      {
        const int t1 = efi[(size_t)et][k], t2 = efi[(size_t)et][1 - k];
        int       n1 = -1, n2 = -1;
        for (int f : fs)
          if (f != t1 && f != t2)
            (edge_of(t1, f) >= 0 ? n1 : n2) = f;
        if (n1 < 0 || n2 < 0 || edge_of(t2, n2) < 0 || edge_of(n1, n2) < 0)
          continue;
        SplitCorner c{};
        c.v     = i;
        c.hinge = t2;
        c.wall  = n1;
        c.e1    = et;
        c.e2    = edge_of(t2, n2);
        c.w1    = edge_of(n1, t1);
        c.w2    = edge_of(n1, n2);
        gp_XYZ c1;
        if (tangent_corner(et, t1, n1, c1))
          continue;
        const quad::Surf* s3[3] = {&sf[(size_t)t2], &sf[(size_t)n2], &sf[(size_t)n1]};
        // (From a wall along n1's and n2's edge: at the vertex itself a round's offset can lie square to the other
        // two, the solve singular.)
        gp_XYZ along;
        {
          BRepAdaptor_Curve ce(TopoDS::Edge(edges(c.w2)));
          const bool        first = ce.Value(ce.FirstParameter()).Distance(V) <= ce.Value(ce.LastParameter()).Distance(V);
          gp_Pnt            p0;
          gp_Vec            d0;
          ce.D1(first ? ce.FirstParameter() : ce.LastParameter(), p0, d0);
          if (d0.Magnitude() > 1e-300)
            along = (first ? d0 : -d0).Normalized().XYZ();
        }
        const gp_XYZ x0 = V.XYZ() - (n_at(t2) + n_at(n2) + n_at(n1)) * t + along * t;
        c.pb            = x0;
        if (!quad::solve3(s3, c.pb, size) && !(c.pb = x0, quad::solve3_damped(s3, c.pb, size)))
          continue;
        if ((c.pb - V.XYZ()).Modulus() > 1e3 * thickness + 1e3 * tol)
          continue;
        if (++found > 1)
          break;
        x      = c1;
        sp_one = c;
      }
      if (dbg)
        std::fprintf(stderr, "quadrics: one tangent edge at %.4f %.4f %.4f mm: %d ways round\n", V.X() * 1e3, V.Y() * 1e3, V.Z() * 1e3, found);
      if (found != 1)
        return no("a corner of four faces with one tangent edge");
      if ((sp_one.pb - x).Modulus() > 10 * tol)
      {
        vsplit[(size_t)i] = (int)splits.size();
        splits.push_back(sp_one);
      }
    }
    else if (fs.size() > 3 && es.size() == fs.size() && std::none_of(es.begin(), es.end(), [&](int e) { return tangent[(size_t)e] != 0 || seam[(size_t)e] != 0; }))
    {
      // More faces: one corner only where all their offsets meet in a point (a pyramid's apex); else the cavity
      // would need an edge or a face there.
      std::vector<const quad::Surf*> all;
      x = V.XYZ();
      for (int f : fs)
      {
        all.push_back(&sf[(size_t)f]);
        x -= n_at(f) * (kept[(size_t)f] ? t / (double)fs.size() * 3.0 : 0.0);
      }
      if (!quad::solve_all(all, x, size))
      {
        // Planes: corners where three offsets meet, a fan of triangles over the faces round the vertex, joined by
        // edges where two not round it meet (ae90's groove reaching a chamfer under its top: three corners on the
        // top's offset). The one fan whose faces' outlines turn as their own do round the vertex, none else.
        const int k = (int)fs.size();
        if (find(i) != i || k > 6 || std::any_of(fs.begin(), fs.end(), [&](int f) { return !kept[(size_t)f] || sf[(size_t)f].kind != GeomAbs_Plane; })
            || std::any_of(es.begin(), es.end(), [&](int e) { return degen[(size_t)e] || gone[(size_t)e] || group[(size_t)e] != 0 || rimt[(size_t)e]; }))
          return no("a corner of more faces whose offsets don't meet in a point");
        // The faces in their order round the vertex: cf[j] and cf[j + 1] across edge ce[j], d[j] its way from it.
        std::vector<int> cf{efi[(size_t)es[0]][0]}, ce;
        for (int at = es[0]; (int)ce.size() < k;)
        {
          ce.push_back(at);
          const int nf = efi[(size_t)at][0] == cf.back() ? efi[(size_t)at][1] : efi[(size_t)at][0];
          if (nf == cf[0])
            break;
          cf.push_back(nf);
          const auto nx = std::find_if(es.begin(), es.end(), [&](int e) { return e != at && (efi[(size_t)e][0] == nf || efi[(size_t)e][1] == nf); });
          if (nx == es.end())
            break;
          at = *nx;
        }
        if ((int)cf.size() != k || (int)ce.size() != k)
          return no("a corner of more faces not in a ring");
        std::vector<gp_XYZ> d, n;
        for (int j = 0; j < k; ++j)
        {
          BRepAdaptor_Curve ec(TopoDS::Edge(edges(ce[(size_t)j])));
          gp_Pnt            p0;
          gp_Vec            d0;
          const bool        at0 = ec.Value(ec.FirstParameter()).Distance(V) <= ec.Value(ec.LastParameter()).Distance(V);
          ec.D1(at0 ? ec.FirstParameter() : ec.LastParameter(), p0, d0);
          if (d0.Magnitude() < 1e-12)
            return no("a corner of more faces whose offsets don't meet in a point");
          d.push_back((at0 ? d0 : -d0).Normalized().XYZ());
          n.push_back(gp_Vec(n_at(cf[(size_t)j])).Normalized().XYZ());
        }
        std::vector<int> poly(k);
        std::iota(poly.begin(), poly.end(), 0);
        const auto all_t = triangulations(poly);
        // A face's triangles in order from its edge before to its edge after.
        auto chain = [&](const std::vector<std::array<int, 3>>& tr, int j) {
          const int        fp = (j + k - 1) % k, fn = (j + 1) % k;
          std::vector<int> out;
          auto has = [&](int m, int q) { return tr[(size_t)m][0] == q || tr[(size_t)m][1] == q || tr[(size_t)m][2] == q; };
          for (int m = 0; m < (int)tr.size() && out.empty(); ++m)
            if (has(m, j) && has(m, fp))
              out.push_back(m);
          for (int prev = fp; !out.empty() && !has(out.back(), fn);)
          {
            const auto& c  = tr[(size_t)out.back()];
            const int   nx = c[0] != j && c[0] != prev ? c[0] : c[1] != j && c[1] != prev ? c[1] : c[2];
            int         m  = 0;
            while (m < (int)tr.size() && (m == out.back() || !has(m, j) || !has(m, nx)))
              ++m;
            if (m == (int)tr.size() || out.size() > tr.size())
              return std::vector<int>{};
            prev = nx;
            out.push_back(m);
          }
          return out;
        };
        // The turning along an outline in a face of normal `nf`; false where it doubles back or a side vanishes.
        auto turning = [&](const std::vector<gp_XYZ>& P, const gp_XYZ& nf, double& sum) {
          sum = 0;
          for (size_t m = 1; m + 1 < P.size(); ++m)
          {
            const gp_XYZ a = P[m] - P[m - 1], b = P[m + 1] - P[m];
            if (a.Modulus() <= 10 * tol || b.Modulus() <= 10 * tol)
              return false;
            const double ang = std::atan2(nf.Dot(a.Crossed(b)), a.Dot(b));
            if (std::abs(ang) > M_PI - 1e-3)
              return false;
            sum += ang;
          }
          return true;
        };
        const double                    arm = 1e3 * t;
        int                             found = 0;
        std::vector<std::array<int, 3>> fan;
        std::vector<gp_XYZ>             fc;
        for (const auto& tr : all_t)
        {
          std::vector<gp_XYZ> cs;
          bool                ok = true;
          for (const auto& c : tr)
          {
            gp_XYZ y = V.XYZ() - (n[(size_t)c[0]] + n[(size_t)c[1]] + n[(size_t)c[2]]) * t;
            const quad::Surf* s3[3] = {&sf[(size_t)cf[(size_t)c[0]]], &sf[(size_t)cf[(size_t)c[1]]], &sf[(size_t)cf[(size_t)c[2]]]};
            ok = ok && std::abs(n[(size_t)c[0]].Dot(n[(size_t)c[1]].Crossed(n[(size_t)c[2]]))) > 1e-6 && quad::solve3(s3, y, size);
            cs.push_back(y);
          }
          for (int j = 0; ok && j < k; ++j)
          {
            const std::vector<int> ch = chain(tr, j);
            if (ch.empty())
            {
              ok = false;
              break;
            }
            const gp_XYZ&          din = d[(size_t)((j + k - 1) % k)];
            const gp_XYZ&          dout = d[(size_t)j];
            std::vector<gp_XYZ>    P{cs[(size_t)ch.front()] + din * arm};
            for (int m : ch)
              P.push_back(cs[(size_t)m]);
            P.push_back(cs[(size_t)ch.back()] + dout * arm);
            double s0 = 0, s1 = 0;
            ok = turning({V.XYZ() + din * arm, V.XYZ(), V.XYZ() + dout * arm}, n[(size_t)j], s0) && turning(P, n[(size_t)j], s1)
                 && std::abs(s1 - s0) < 1e-3;
          }
          if (!ok)
            continue;
          if (++found > 1)
            break;
          fan = tr;
          fc  = cs;
        }
        if (found != 1)
          return no("a corner of more faces whose offsets don't meet in a point");
        // The first triangle's corner the vertex's; the others split from it across the fan's inner edges.
        x = fc[0];
        std::vector<int> split_of(fan.size(), -1);
        std::vector<int> todo{0};
        vsplit[(size_t)i] = (int)splits.size();
        for (size_t q = 0; q < todo.size(); ++q)
        {
          const int p = todo[q];
          for (int m = 0; m < (int)fan.size(); ++m)
          {
            if (m == 0 || split_of[(size_t)m] >= 0)
              continue;
            std::vector<int> both;
            for (int a : fan[(size_t)p])
              if (a == fan[(size_t)m][0] || a == fan[(size_t)m][1] || a == fan[(size_t)m][2])
                both.push_back(a);
            if (both.size() != 2)
              continue;
            SplitCorner sp;
            sp.v     = i;
            sp.fan   = true;
            sp.from  = p == 0 ? -1 : split_of[(size_t)p];
            sp.hinge = cf[(size_t)both[0]];
            sp.wall  = cf[(size_t)both[1]];
            sp.pb    = fc[(size_t)m];
            int nends  = 0;
            for (int j = 0; j < k; ++j)
            {
              const auto& c   = fan[(size_t)m];
              auto        has = [&](int q2) { return c[0] == q2 || c[1] == q2 || c[2] == q2; };
              if (has(j) && has((j + 1) % k) && nends < 2)
                sp.ends[nends++] = ce[(size_t)j];
            }
            for (const int side : {0, 1})
            {
              const int              j  = both[(size_t)side];
              const std::vector<int> ch = chain(fan, j);
              const auto             ip = std::find(ch.begin(), ch.end(), p), im = std::find(ch.begin(), ch.end(), m);
              const bool             fw = ip < im;
              (side ? sp.w1 : sp.e1) = fw ? ce[(size_t)((j + k - 1) % k)] : ce[(size_t)j];
              (side ? sp.w2 : sp.e2) = fw ? ce[(size_t)j] : ce[(size_t)((j + k - 1) % k)];
            }
            split_of[(size_t)m] = (int)splits.size();
            splits.push_back(sp);
            todo.push_back(m);
          }
        }
        if (dbg)
          std::fprintf(stderr, "quadrics: a fan of %d corners at %.4f %.4f %.4f mm\n", (int)fan.size(), V.X() * 1e3, V.Y() * 1e3, V.Z() * 1e3);
      }
    }
    else if (fs.size() == 2 && std::any_of(es.begin(), es.end(), [&](int e) { return seam[(size_t)e] != 0; }))
    {
      const int sm = *std::find_if(es.begin(), es.end(), [&](int e) { return seam[(size_t)e] != 0; });
      const int a  = efi[(size_t)sm][0], b = fs[0] == a ? fs[1] : fs[0];
      const TopoDS_Edge& se = TopoDS::Edge(edges(sm));
      BRepAdaptor_Curve  c(se);
      gp_Pnt             p0;
      gp_Vec             d0;
      // (Along the seam's direction here: a curved seam's turns.)
      const double sv = BRep_Tool::Parameter(v, se);
      c.D1(sv, p0, d0);
      if (!quad::solve_line(sf[(size_t)b], V.XYZ() - n_at(a) * (kept[(size_t)a] ? t : 0.0), d0.Normalized().XYZ(), x, size))
        return no("a seam's corner not found");
      if (cseam[(size_t)sm])
      {
        // On the offset seam itself (its point at s moved along a's normal): a secant on s from the vertex's, its
        // second guess the seam point the line's corner lies off.
        const TopoDS_Face& fa = TopoDS::Face(faces(a));
        auto off_at = [&](double sp) {
          const gp_Pnt q = c.Value(sp);
          return q.XYZ() - gp_Vec(normal_at(fa, q)).XYZ() * t;
        };
        const double lo = c.FirstParameter(), hi = c.LastParameter();
        double       s0 = sv, s1 = sv;
        double c0 = 0, c1 = 0;
        const occ::handle<Geom_Curve> c3 = BRep_Tool::Curve(se, c0, c1);
        if (!c3.IsNull())
        {
          GeomAPI_ProjectPointOnCurve pr(gp_Pnt(x + n_at(a) * t), c3, c0, c1);
          if (pr.NbPoints() > 0)
            s1 = pr.LowerDistanceParameter();
        }
        if (std::abs(s1 - s0) < 1e-12 * (1 + std::abs(s0)))
          s1 = s0 + 1e-6 * (hi - lo);
        double h0 = quad::eval(sf[(size_t)b], off_at(s0)), h1 = quad::eval(sf[(size_t)b], off_at(s1));
        bool   ok = std::abs(h1) <= 1e-9 * size;
        for (int k = 0; k < 40 && !ok; ++k)
        {
          if (std::abs(h1 - h0) < 1e-300)
            break;
          const double s2 = std::min(hi, std::max(lo, s1 - h1 * (s1 - s0) / (h1 - h0)));
          s0 = s1, h0 = h1;
          s1 = s2, h1 = quad::eval(sf[(size_t)b], off_at(s1));
          ok = std::abs(h1) <= 1e-9 * size;
        }
        if (!ok)
          return no("a curved seam's corner not found");
        x = off_at(s1);
      }
    }
    else if (fs.size() == 2 && es.size() == 2 && std::none_of(es.begin(), es.end(), [&](int e) { return seam[(size_t)e] != 0 || tangent[(size_t)e] != 0 || group[(size_t)e] != 0; }))
    {
      // A vertex within a run of edges between two faces (live's loft: its circle in arcs, its D's lines and curve):
      // on both offsets, in the plane across the edges there.
      // (Each edge's direction away from the vertex; the run's through it from the second to the first.)
      gp_XYZ away[2];
      for (int k = 0; k < 2; ++k)
      {
        BRepAdaptor_Curve c(TopoDS::Edge(edges(es[(size_t)k])));
        const bool        at0 = c.Value(c.FirstParameter()).Distance(V) <= c.Value(c.LastParameter()).Distance(V);
        gp_Pnt            p0;
        gp_Vec            d0;
        c.D1(at0 ? c.FirstParameter() : c.LastParameter(), p0, d0);
        if (d0.Magnitude() < 1e-300)
          return no("a vertex within an edge run without its direction");
        away[k] = d0.Normalized().XYZ() * (at0 ? 1.0 : -1.0);
      }
      // (Across the faces' normals where they cross well: an edge's end can turn in a defect, c2 shell-hang Part 3's
      // 16 um B-spline on from a line between two planes.)
      gp_XYZ       dir = away[0] - away[1];
      const gp_XYZ nx  = n_at(fs[0]).Crossed(n_at(fs[1]));
      if (nx.Modulus() > 1e-3)
        dir = nx * (nx.Dot(dir) < 0 ? -1.0 : 1.0);
      if (dir.Modulus() < 1e-6)
        return no("a vertex within an edge run turning back");
      quad::Surf pl;
      pl.kind               = GeomAbs_Plane;
      pl.n                  = dir.Normalized();
      pl.c                  = pl.n.Dot(V.XYZ());
      const quad::Surf* s3[3] = {&sf[(size_t)fs[0]], &sf[(size_t)fs[1]], &pl};
      x = V.XYZ() - n_at(fs[0]) * (kept[(size_t)fs[0]] ? t : 0.0) - n_at(fs[1]) * (kept[(size_t)fs[1]] ? t : 0.0);
      if (!quad::solve3(s3, x, size) && !(x = V.XYZ() - n_at(fs[0]) * (kept[(size_t)fs[0]] ? t : 0.0) - n_at(fs[1]) * (kept[(size_t)fs[1]] ? t : 0.0), quad::solve3_damped(s3, x, size)))
        return no("a vertex within an edge run: its offset not found");
      run_corners.push_back(i);
    }
    else if (fs.size() == 1 && sf[(size_t)fs[0]].kind == GeomAbs_Cone && std::any_of(es.begin(), es.end(), [&](int e) { return degen[(size_t)e] != 0; }))
    {
      const quad::Surf& c = sf[(size_t)fs[0]];
      x                   = c.ax.Location().XYZ() - c.ax.Direction().XYZ() * (c.r / std::tan(c.ang));
    }
    else
    {
      if (dbg)
      {
        std::fprintf(stderr, "quadrics: vertex %d at %.4f %.4f %.4f mm: %zu faces, %zu edges:", i, V.X() * 1e3, V.Y() * 1e3, V.Z() * 1e3, fs.size(), es.size());
        for (const int e : es)
          std::fprintf(stderr, " e%d(t%d s%d g%d)", e, (int)tangent[(size_t)e], (int)seam[(size_t)e], (int)group[(size_t)e]);
        for (const int g : fs)
          std::fprintf(stderr, " f%d(%d k%d)", g, (int)sf[(size_t)g].kind, (int)kept[(size_t)g]);
        std::fprintf(stderr, "\n");
      }
      return no("a vertex not of three faces (or a seam and one)");
    }
    if ((x - V.XYZ()).Modulus() > 1e3 * thickness + 1e3 * tol) // (a narrow corner moves t / sin(half its angle))
    {
      if (dbg)
        std::fprintf(stderr, "quadrics: vertex %d at %g %g %g (%zu faces, %zu edges) offset to %g %g %g\n", i, V.X(), V.Y(), V.Z(), fs.size(), es.size(), x.X(), x.Y(), x.Z());
      return no("a corner's offset far from it");
    }
    pts[(size_t)i] = x;
  }
  lap("corners");
  // A tangent edge whose two corners are one: its offset is a point there (c2-rings-loft's Shell 1 at Extrude 1 9.6 mm,
  // the loft's inner edge ending a wall's thickness above the removed base: its wall's offset touches the base there,
  // live one edge fewer). It goes, its corners one vertex.
  for (int i = 1; i <= ne; ++i)
  {
    if (!tangent[(size_t)i] || gone[(size_t)i] || seam[(size_t)i] || cseam[(size_t)i] || group[(size_t)i] != 0 || degen[(size_t)i])
      continue;
    TopoDS_Vertex a, b;
    TopExp::Vertices(TopoDS::Edge(edges(i)), a, b);
    const int ia = find(verts.FindIndex(a)), ib = find(verts.FindIndex(b));
    if (ia == ib || vsplit[(size_t)ia] >= 0 || vsplit[(size_t)ib] >= 0 || gp_Pnt(pts[(size_t)ia]).Distance(gp_Pnt(pts[(size_t)ib])) > 1e3 * tol)
      continue;
    gone[(size_t)i]   = 1;
    vrep[(size_t)ib] = ia;
  }
  // The edges' offsets.
  BRep_Builder               bld;
  std::vector<TopoDS_Vertex> vx(nv + 1);
  for (int i = 1; i <= nv; ++i)
    if (find(i) == i)
      bld.MakeVertex(vx[(size_t)i], gp_Pnt(pts[(size_t)i]), 1e3 * tol);
  for (SplitCorner& sp : splits)
    if (sp.at_vertex)
      sp.vb = TopoDS::Vertex(verts(sp.v).Oriented(TopAbs_FORWARD));
    else
      bld.MakeVertex(sp.vb, gp_Pnt(sp.pb), 1e3 * tol);
  // An edge's end at vertex v (by its index): the second corner of a split one for its e2 and w2.
  auto second = [&](int e, int v) {
    for (const int k : {vsplit[(size_t)v], vsplit2[(size_t)v]})
      if (k >= 0 && !splits[(size_t)k].fan && (e == splits[(size_t)k].e2 || e == splits[(size_t)k].w2))
        return k;
    for (int k = vsplit[(size_t)v]; k >= 0 && k < (int)splits.size() && splits[(size_t)k].fan && splits[(size_t)k].v == v; ++k)
      if (e == splits[(size_t)k].ends[0] || e == splits[(size_t)k].ends[1])
        return k;
    return -1;
  };
  for (int i = 1; i <= nv; ++i)
    if (find(i) != i)
    {
      if (gp_Pnt(pts[(size_t)i]).Distance(gp_Pnt(pts[(size_t)find(i)])) > 1e3 * tol)
        return no("a collapsing fillet's end corners apart");
      vx[(size_t)i] = vx[(size_t)find(i)];
    }
  std::vector<TopoDS_Edge> ex(ne + 1);
  std::vector<char>        flip(ne + 1);
  std::vector<int>         group_edge(nf + 1, 0); // a collapsing face's edge (the first of its tangent edges)
  // A marched edge's points by parameter, and the indices of those where it turns a corner (below).
  struct Marched
  {
    std::vector<double> pr;
    std::vector<gp_Pnt> pts;
    std::vector<size_t> corners;
    std::vector<int>    corner_faces; // the faces whose own bounds it crosses there
    std::vector<std::pair<int, gp_Pnt2d>> corner_uv; // each corner's face and its place on it (exact, on the bound)
  };
  std::map<int, Marched> marched_at;
  // Edges marched in their faces' parameters (quad::march_offsets): their curves on the free-form offsets, made there.
  std::map<int, quad::OffsetRun> exact_at;
  const double                   fit_tol = 100 * tol;
  // (A free-form offset only round the edge, its curve's box on the face and two walls more: the offsets keep
  // their faces' parameters; OCCT's intersection of whole B-spline offsets was most of c2-rings-loft's edges.)
  auto near_edge = [&](const TopoDS_Edge& e, int f) -> occ::handle<Geom_Surface> {
    const occ::handle<Geom_Surface>& g = sf[(size_t)f].off;
    if (!sf[(size_t)f].general || g->IsUPeriodic() || g->IsVPeriodic())
      return g;
    double                          e0, e1;
    const occ::handle<Geom2d_Curve> pc = BRep_Tool::CurveOnSurface(e, TopoDS::Face(faces(f)), e0, e1);
    if (pc.IsNull())
      return g;
    double u0 = 1e300, u1 = -1e300, v0 = 1e300, v1 = -1e300;
    for (int k = 0; k <= 16; ++k)
    {
      const gp_Pnt2d q = pc->Value(e0 + (e1 - e0) * k / 16);
      u0 = std::min(u0, q.X()), u1 = std::max(u1, q.X()), v0 = std::min(v0, q.Y()), v1 = std::max(v1, q.Y());
    }
    gp_Pnt P;
    gp_Vec du, dv;
    g->D1(0.5 * (u0 + u1), 0.5 * (v0 + v1), P, du, dv);
    if (du.Magnitude() < 1e-12 || dv.Magnitude() < 1e-12)
      return g;
    const double mu = 2 * thickness / du.Magnitude(), mv = 2 * thickness / dv.Magnitude();
    double       U0, U1, V0, V1;
    g->Bounds(U0, U1, V0, V1);
    u0 = std::max(U0, u0 - mu), u1 = std::min(U1, u1 + mu), v0 = std::max(V0, v0 - mv), v1 = std::min(V1, v1 + mv);
    if (!(u1 > u0) || !(v1 > v0))
      return g;
    return new Geom_RectangularTrimmedSurface(g, u0, u1, v0, v1);
  };
  // (Tangent at one place and creased at another (c2-impeller-loft's loft seams: their normals 1e-14 to 2 rad apart):
  // the offsets' intersection has no well-defined place toward the tangent end (OCCT's came in 4-5 pieces, 0.11 mm off
  // there): marched below instead. By the edge's curves on its faces, nine points.)
  auto partly_tangent = [&](const TopoDS_Edge& e, int fa, int fb) {
    double a0, a1, b0, b1;
    const TopoDS_Face&              Fa = TopoDS::Face(faces(fa));
    const TopoDS_Face&              Fb = TopoDS::Face(faces(fb));
    const occ::handle<Geom2d_Curve> pa = BRep_Tool::CurveOnSurface(e, Fa, a0, a1), pb = BRep_Tool::CurveOnSurface(e, Fb, b0, b1);
    if (pa.IsNull() || pb.IsNull() || fa == fb)
      return false;
    const occ::handle<Geom_Surface> sa = BRep_Tool::Surface(Fa), sb = BRep_Tool::Surface(Fb);
    double                          amin = 10, amax = 0;
    for (int w = 0; w <= 8; ++w)
    {
      const gp_Pnt2d qa = pa->Value(a0 + (a1 - a0) * w / 8), qb = pb->Value(b0 + (b1 - b0) * w / 8);
      gp_Pnt         P;
      gp_Vec         ua, va, ub, vb;
      sa->D1(qa.X(), qa.Y(), P, ua, va);
      sb->D1(qb.X(), qb.Y(), P, ub, vb);
      const gp_Vec na = ua.Crossed(va), nb = ub.Crossed(vb);
      if (na.Magnitude() < 1e-300 || nb.Magnitude() < 1e-300)
        return false;
      // (Each face's way out: its orientation on the solid.)
      const double an = (Fa.Orientation() == TopAbs_REVERSED ? na.Reversed() : na).Angle(Fb.Orientation() == TopAbs_REVERSED ? nb.Reversed() : nb);
      amin = std::min(amin, an), amax = std::max(amax, an);
    }
    return amin < 1e-3 && amax > 1e-2;
  };
  // (The offsets' intersections the loop below asks OCCT for (an edge neither tangent, a seam nor between two planes,
  // a face of it free-form), made ahead on all threads: c2-rings-loft's 8 B-spline pairs took 35-100 ms each, one
  // after another. One not made here (it threw or failed, or the budget stopped it) is made in the loop, as before.)
  struct AheadSS
  {
    bool                                 done = false;
    std::vector<occ::handle<Geom_Curve>> lines;
    quad::OffsetRun                      run;
  };
  // An edge's offset marched in its faces' parameters (from the corners' offset vertices at its ends).
  auto march_edge = [&](int i, quad::OffsetRun& run) {
    const TopoDS_Edge e = TopoDS::Edge(edges(i).Oriented(TopAbs_FORWARD));
    TopoDS_Vertex     a, b;
    TopExp::Vertices(e, a, b);
    const int         ia = find(verts.FindIndex(a)), ib = find(verts.FindIndex(b));
    const int         sa = second(i, ia), sb = second(i, ib);
    const gp_Pnt      A = gp_Pnt(sa >= 0 ? splits[(size_t)sa].pb : pts[(size_t)ia]), B = gp_Pnt(sb >= 0 ? splits[(size_t)sb].pb : pts[(size_t)ib]);
    const int         fa = efi[(size_t)i][0], fb = efi[(size_t)i][1];
    const quad::Surf  own[2] = {sf[(size_t)fa].for_thread(), sf[(size_t)fb].for_thread()};
    const quad::Surf* S2[2]  = {&own[0], &own[1]};
    const TopoDS_Face F2[2]  = {TopoDS::Face(faces(fa).Oriented(TopAbs_FORWARD)), TopoDS::Face(faces(fb).Oriented(TopAbs_FORWARD))};
    try
    {
      const bool ok = quad::march_offsets(S2, e, F2, A, B, size, fit_tol, run);
      if (dbg)
        std::fprintf(stderr, "quadrics: edge %d %s in its faces' parameters (%d poles)\n", i, ok ? "marched" : "not marched", ok ? run.c3->NbPoles() : 0);
      return ok;
    }
    catch (const Standard_Failure&)
    {
      run = quad::OffsetRun();
      return false;
    }
  };
  std::vector<AheadSS> ahead_ss((size_t)ne + 1);
  {
    std::vector<int> jobs;
    for (int i = 1; i <= ne; ++i)
    {
      const int fa = efi[(size_t)i][0], fb = efi[(size_t)i][1];
      if (gone[(size_t)i] || rr[(size_t)i] || degen[(size_t)i] || seam[(size_t)i] || tangent[(size_t)i] || cseam[(size_t)i] || group[(size_t)i] != 0
          || (!sf[(size_t)fa].general && !sf[(size_t)fb].general) || partly_tangent(TopoDS::Edge(edges(i).Oriented(TopAbs_FORWARD)), fa, fb))
        continue;
      jobs.push_back(i);
    }
    if (jobs.size() >= 2)
      OSD_Parallel::For(0, static_cast<int>(jobs.size()), [&](int k) {
        if (noshape_should_break() != 0)
          return;
        const int i = jobs[(size_t)k];
        if (march_edge(i, ahead_ss[(size_t)i].run))
          return;
        try
        {
          const TopoDS_Edge e = TopoDS::Edge(edges(i).Oriented(TopAbs_FORWARD));
          GeomAPI_IntSS     is(near_edge(e, efi[(size_t)i][0]), near_edge(e, efi[(size_t)i][1]), 1e-9 * size);
          if (!is.IsDone())
            return;
          for (int m = 1; m <= is.NbLines(); ++m)
            ahead_ss[(size_t)i].lines.push_back(is.Line(m));
          ahead_ss[(size_t)i].done = true;
        }
        catch (const Standard_Failure&)
        {
          ahead_ss[(size_t)i].lines.clear();
        }
      });
  }
  for (int i = 1; i <= ne; ++i)
  {
    // (A removed face's seam has no offset: its rim bands get their own, below.)
    if (gone[(size_t)i] || rr[(size_t)i] || (seam[(size_t)i] && !kept[(size_t)efi[(size_t)i][0]]))
      continue;
    if (degen[(size_t)i])
    {
      // A pole: degenerate at its vertex's offset (its curve on the face added with the face, below).
      TopoDS_Vertex a, b;
      TopExp::Vertices(TopoDS::Edge(edges(i).Oriented(TopAbs_FORWARD)), a, b);
      TopoDS_Edge d;
      bld.MakeEdge(d);
      bld.Degenerated(d, true);
      const TopoDS_Vertex& v = vx[(size_t)find(verts.FindIndex(a))];
      bld.Add(d, v.Oriented(TopAbs_FORWARD));
      bld.Add(d, v.Oriented(TopAbs_REVERSED));
      ex[(size_t)i] = d;
      continue;
    }
    const TopoDS_Edge e = TopoDS::Edge(edges(i).Oriented(TopAbs_FORWARD));
    TopoDS_Vertex     a, b;
    TopExp::Vertices(e, a, b);
    const int         ia = find(verts.FindIndex(a)), ib = find(verts.FindIndex(b));
    if (const int c = group[(size_t)i]; c != 0 && group_edge[(size_t)c] != 0)
    {
      // The collapsing face's other tangent edge: the same mitre edge, maybe the other way round.
      const int    k  = group_edge[(size_t)c];
      TopoDS_Vertex ka, kb;
      TopExp::Vertices(TopoDS::Edge(edges(k).Oriented(TopAbs_FORWARD)), ka, kb);
      ex[(size_t)i]   = ex[(size_t)k];
      flip[(size_t)i] = find(verts.FindIndex(ka)) != ia;
      continue;
    }
    const int         sa = second(i, ia), sb = second(i, ib);
    const gp_Pnt      A = gp_Pnt(sa >= 0 ? splits[(size_t)sa].pb : pts[(size_t)ia]), B = gp_Pnt(sb >= 0 ? splits[(size_t)sb].pb : pts[(size_t)ib]);
    BRepAdaptor_Curve oc(e);
    gp_Pnt            o0;
    gp_Vec            t0;
    oc.D1(oc.FirstParameter(), o0, t0);
    occ::handle<Geom_Curve> c;
    double                  p0 = 0, p1 = 0;
    // (A collapsing face's tangent edge: the mitre of its two neighbours' offsets.)
    const int fa = group[(size_t)i] != 0 ? across[(size_t)group[(size_t)i]][0] : efi[(size_t)i][0];
    const int fb = group[(size_t)i] != 0 ? across[(size_t)group[(size_t)i]][1] : efi[(size_t)i][1];
    const bool along = (tangent[(size_t)i] || cseam[(size_t)i]) && group[(size_t)i] == 0;
    const bool tangent_circle = along && oc.GetType() == GeomAbs_Circle;
    // (Tangent along another curve, or a curved seam: its points moved along the faces' common normal, fitted.)
    const bool tangent_free = along && oc.GetType() != GeomAbs_Circle && oc.GetType() != GeomAbs_Line;
    if (!tangent_circle && !tangent_free && (seam[(size_t)i] || (tangent[(size_t)i] && group[(size_t)i] == 0) || (sf[(size_t)fa].kind == GeomAbs_Plane && sf[(size_t)fb].kind == GeomAbs_Plane)))
    {
      if (A.Distance(B) <= 10 * tol || (gp_Vec(A, B).Dot(t0) <= 0 && outward))
      {
        if (dbg)
        {
          const gp_Pnt m = oc.Value(0.5 * (oc.FirstParameter() + oc.LastParameter()));
          std::fprintf(stderr, "quadrics: edge %d (faces %d kind %d, %d kind %d) at %g %g %g, length %g, offset %g\n", i, fa, (int)sf[(size_t)fa].kind, fb, (int)sf[(size_t)fb].kind, m.X(), m.Y(), m.Z(), oc.LastParameter() - oc.FirstParameter(), gp_Vec(A, B).Dot(t0.Normalized()));
        }
        return no("an offset edge vanishes or turns round");
      }
      // (Turned round: built as it lies, the line from A to B back along the edge; its faces' loops then cross, and
      // the repair below drops what lies inside the wall.)
      c  = new Geom_Line(A, gp_Dir(gp_Vec(A, B)));
      p1 = A.Distance(B);
    }
    else
    {
      std::vector<occ::handle<Geom_Curve>> cands;
      if (tangent_circle)
      {
        // The circle moved along the faces' common normal (three of its points): its offset, in its plane.
        const double a0 = oc.FirstParameter(), a1 = oc.LastParameter();
        gp_Pnt       q3[3];
        for (int k = 0; k < 3; ++k)
        {
          const gp_Pnt q = oc.Value(a0 + (a1 - a0) * (0.1 + 0.4 * k));
          q3[k]          = q.Translated(gp_Vec(normal_at(TopoDS::Face(faces(fa)), q)) * -t);
        }
        GC_MakeCircle mc(q3[0], q3[1], q3[2]);
        if (!mc.IsDone())
          return no("a tangent circle's offset failed");
        cands.push_back(mc.Value());
      }
      else if (const int fg = !tangent_free                                                                       ? 0
                              : sf[(size_t)fa].general && kept[(size_t)fa] && !sf[(size_t)fa].off.IsNull() ? fa
                              : sf[(size_t)fb].general && kept[(size_t)fb] && !sf[(size_t)fb].off.IsNull() ? fb
                                                                                                           : 0;
               fg != 0)
      {
        // On a free-form face (either), the edge's own curve there (the offset keeps the surface's parameters) traced
        // on the offset: exact (a fit through its points ran off both offsets by more than the wall's tolerance on a
        // twisted vase's rounded corners).
        double                    f0, f1;
        occ::handle<Geom2d_Curve> pc = BRep_Tool::CurveOnSurface(e, TopoDS::Face(faces(fg)), f0, f1);
        if (pc.IsNull())
          return no("a tangent curve's offset failed");
        // (On a face round a seam, a curve swinging across it near an end (c2-rings-loft's loft side, its bore edge
        // ending on the seam): made again from the edge's points, each foot on the side of the last.)
        if (!pc->IsPeriodic())
        {
          const TopoDS_Face& gf = TopoDS::Face(faces(fg));
          double             span_u = 0, span_v = 0;
          for (TopExp_Explorer x(gf, TopAbs_EDGE); x.More(); x.Next())
          {
            const TopoDS_Edge& se = TopoDS::Edge(x.Current());
            if (!BRep_Tool::IsClosed(se, gf))
              continue;
            double                          s0, s1, r0, r1;
            const occ::handle<Geom2d_Curve> k1 = BRep_Tool::CurveOnSurface(TopoDS::Edge(se.Oriented(TopAbs_FORWARD)), gf, s0, s1);
            const occ::handle<Geom2d_Curve> k2 = BRep_Tool::CurveOnSurface(TopoDS::Edge(se.Oriented(TopAbs_REVERSED)), gf, r0, r1);
            if (k1.IsNull() || k2.IsNull())
              continue;
            span_u = std::max(span_u, std::abs(k2->Value(s0).X() - k1->Value(s0).X()));
            span_v = std::max(span_v, std::abs(k2->Value(s0).Y() - k1->Value(s0).Y()));
          }
          bool jumps = false;
          for (int k = 1; k <= 64 && !jumps && (span_u > 0 || span_v > 0); ++k)
          {
            const gp_Pnt2d p0 = pc->Value(f0 + (f1 - f0) * (k - 1) / 64), p1 = pc->Value(f0 + (f1 - f0) * k / 64);
            jumps             = (span_u > 0 && std::abs(p1.X() - p0.X()) > 0.25 * span_u) || (span_v > 0 && std::abs(p1.Y() - p0.Y()) > 0.25 * span_v);
          }
          double                        c0, c1;
          const occ::handle<Geom_Curve> c3e = BRep_Tool::Curve(e, c0, c1);
          if (jumps && !c3e.IsNull() && sf[(size_t)fg].general)
          {
            const int                    n = 64;
            NCollection_Array1<gp_Pnt2d> uv(1, n + 1);
            NCollection_Array1<double>   pp(1, n + 1);
            const occ::handle<ShapeAnalysis_Surface> sas = new ShapeAnalysis_Surface(BRep_Tool::Surface(gf));
            for (int k = 0; k <= n; ++k)
            {
              const double w = f0 + (f1 - f0) * k / n;
              gp_Pnt2d     q = k == 0 ? pc->Value(f0) : sas->NextValueOfUV(uv(k), c3e->Value(c0 + (c1 - c0) * k / n), 1e-9 * size);
              if (k > 0)
              {
                if (span_u > 0)
                  q.SetX(q.X() + std::round((uv(k).X() - q.X()) / span_u) * span_u);
                if (span_v > 0)
                  q.SetY(q.Y() + std::round((uv(k).Y() - q.Y()) / span_v) * span_v);
              }
              uv(k + 1) = q;
              pp(k + 1) = w;
            }
            occ::handle<TColgp_HArray1OfPnt2d> huv = new TColgp_HArray1OfPnt2d(uv);
            occ::handle<TColStd_HArray1OfReal> hpp = new TColStd_HArray1OfReal(pp);
            Geom2dAPI_Interpolate              fit2(huv, hpp, false, 1e-12);
            fit2.Perform();
            if (fit2.IsDone())
              pc = fit2.Curve();
            if (dbg)
              std::fprintf(stderr, "quadrics: edge %d's curve on %d swung across its seam: made again\n", i, fg);
          }
        }
        // (Past the edge's ends as far as the surface was extended: an outward wall's offset edge runs on past them.)
        if (occ::down_cast<Geom2d_Line>(pc))
        {
          const double ext = (f1 - f0) * std::min(3 * thickness, 0.5 * size) / std::max(GCPnts_AbscissaPoint::Length(oc), tol);
          f0 -= ext;
          f1 += ext;
        }
        BRepBuilderAPI_MakeEdge tmp(pc, sf[(size_t)fg].off, f0, f1);
        if (!tmp.IsDone() || !BRepLib::BuildCurve3d(tmp.Edge(), 1e-9 * size, GeomAbs_C2, 14, 0))
          return no("a tangent curve's offset failed");
        double                        g0, g1;
        const occ::handle<Geom_Curve> c3 = BRep_Tool::Curve(tmp.Edge(), g0, g1);
        if (c3.IsNull())
          return no("a tangent curve's offset failed");
        cands.push_back(new Geom_TrimmedCurve(c3, g0, g1));
      }
      else if (tangent_free)
      {
        // (Between where its ends' corners lie along it: a split corner can lie well along the edge.)
        double a0 = oc.FirstParameter(), a1 = oc.LastParameter();
        {
          double                        c0, c1;
          const occ::handle<Geom_Curve> c3 = BRep_Tool::Curve(e, c0, c1);
          if (!c3.IsNull())
          {
            GeomAPI_ProjectPointOnCurve pa(A, c3, c0, c1), pb(B, c3, c0, c1);
            if (pa.NbPoints() > 0 && pb.NbPoints() > 0 && pb.LowerDistanceParameter() > pa.LowerDistanceParameter())
            {
              a0 = pa.LowerDistanceParameter();
              a1 = pb.LowerDistanceParameter();
            }
          }
        }
        const int                  n  = 32;
        NCollection_Array1<gp_Pnt> q(1, n + 1);
        for (int k = 0; k <= n; ++k)
        {
          const gp_Pnt p = oc.Value(a0 + (a1 - a0) * k / n);
          q(k + 1)       = p.Translated(gp_Vec(normal_at(TopoDS::Face(faces(fa)), p)) * -t);
        }
        q(1)     = A;
        q(n + 1) = B;
        GeomAPI_PointsToBSpline fit(q, 3, 8, GeomAbs_C2, 1e-7 * size);
        if (!fit.IsDone())
          return no("a tangent curve's offset failed");
        cands.push_back(fit.Curve());
      }
      else if (!((sf[(size_t)fa].general || sf[(size_t)fb].general) && partly_tangent(e, fa, fb)))
      {
        quad::OffsetRun& run = ahead_ss[(size_t)i].run;
        if (group[(size_t)i] == 0 && (sf[(size_t)fa].general || sf[(size_t)fb].general) && (run.done || (!ahead_ss[(size_t)i].done && march_edge(i, run))))
        {
          c             = run.c3;
          p0            = run.s0;
          p1            = run.s1;
          exact_at[i]   = run;
        }
        else if (group[(size_t)i] == 0 && ahead_ss[(size_t)i].done)
          cands = ahead_ss[(size_t)i].lines;
        else
        {
          GeomAPI_IntSS is(near_edge(e, fa), near_edge(e, fb), 1e-9 * size);
          if (!is.IsDone())
            return no("two offsets don't intersect");
          for (int k = 1; k <= is.NbLines(); ++k)
            cands.push_back(is.Line(k));
        }
      }
      // A point's parameter on a candidate: its foot, or an end the point lies just past (an intersection of free-form
      // offsets stops at their bounds, which a corner between tangent faces lies on).
      auto on = [&](const gp_Pnt& p, const occ::handle<Geom_Curve>& cand, double& u) {
        GeomAPI_ProjectPointOnCurve pr(p, cand);
        double best = 1e300;
        if (pr.NbPoints() > 0)
          best = pr.LowerDistance(), u = pr.LowerDistanceParameter();
        if (!cand->IsPeriodic())
          for (const double e : {cand->FirstParameter(), cand->LastParameter()})
            if (!Precision::IsInfinite(e) && cand->Value(e).Distance(p) < best)
              best = cand->Value(e).Distance(p), u = e;
        return best <= 1e3 * tol + slack[(size_t)i];
      };
      // (A circle or ellipse cut in two at the surfaces' seams: whole, after its pieces. An edge can run over a seam, or
      // round from a corner beside one: motor-mount-jack's cylinder on its cone.)
      for (size_t k = 0, n = cands.size(); k < n; ++k)
      {
        const auto piece = occ::down_cast<Geom_TrimmedCurve>(cands[k]);
        if (!piece.IsNull() && !occ::down_cast<Geom_Conic>(piece->BasisCurve()).IsNull() && piece->BasisCurve()->IsPeriodic())
          cands.push_back(piece->BasisCurve());
      }
      for (size_t k = 0; k < cands.size() && c.IsNull(); ++k)
      {
        occ::handle<Geom_Curve> cand = cands[k];
        double                  u0 = 0, u1 = 0;
        if (!on(A, cand, u0) || !on(B, cand, u1))
          continue;
        gp_Pnt  q;
        gp_Vec  d;
        cand->D1(u0, q, d);
        bool back = d.Dot(t0) < 0;
        // (A closed curve between two corners: the way round whose middle is the edge's, not its first tangent's: c2
        // shell-hang Shell 3's quarter round, a B-spline hooked back at its start, its offset arcs three quarters.)
        if (cand->IsPeriodic() && !a.IsSame(b))
        {
          const double per = cand->Period();
          double       v1  = u1;
          while (v1 <= u0 + 1e-12)
            v1 += per;
          const gp_Pnt m = oc.Value(0.5 * (oc.FirstParameter() + oc.LastParameter()));
          back           = cand->Value(0.5 * (u0 + v1) - 0.5 * per).Distance(m) < cand->Value(0.5 * (u0 + v1)).Distance(m);
        }
        if (back)
        {
          cand = cand->Reversed();
          u0   = cand->ReversedParameter(u0);
          u1   = cand->ReversedParameter(u1);
        }
        if (cand->IsPeriodic())
        {
          const double per = cand->Period();
          while (u1 <= u0 + 1e-12)
            u1 += per;
          if (!(a.IsSame(b)) && u1 - u0 >= per - 1e-9)
            u1 -= per;
        }
        if (!(u1 > u0))
          continue;
        c  = cand;
        p0 = u0;
        p1 = u1;
      }
      if (c.IsNull() && !tangent[(size_t)i] && (sf[(size_t)fa].general || sf[(size_t)fb].general))
      {
        // No one piece of the offsets' intersection runs from end to end (a free-form offset's intersection comes in
        // pieces with gaps at its patches: Shell 4's ramp round the half cylinder; or stops short of an end where the
        // faces turn tangent: c2-rings-loft's loft sides): marched along the edge instead, each point on both offsets
        // in the plane across the edge there, fitted.
        double                        c0, c1;
        const occ::handle<Geom_Curve> c3 = BRep_Tool::Curve(e, c0, c1);
        double                        m0 = oc.FirstParameter(), m1 = oc.LastParameter();
        if (!c3.IsNull())
        {
          GeomAPI_ProjectPointOnCurve pa(A, c3, c0, c1), pb(B, c3, c0, c1);
          if (pa.NbPoints() > 0 && pb.NbPoints() > 0 && pb.LowerDistanceParameter() > pa.LowerDistanceParameter())
          {
            m0 = pa.LowerDistanceParameter();
            m1 = pb.LowerDistanceParameter();
          }
        }
        // (64 steps: 32 left the curves on a free-form offset 30 µm apart between the points.)
        const int                  n = 64;
        NCollection_Array1<gp_Pnt> q(1, n + 1);
        bool                       marched = true;
        // The faces' normals by the foot of each step's point, found from the last step's (a projection from scratch
        // each time was 3 ms a step on Shell 4's ramp).
        struct Foot
        {
          TopoDS_Face                        f;
          occ::handle<ShapeAnalysis_Surface> sas;
          BRepAdaptor_Surface                s;
          gp_Pnt2d                           uv;
          bool                               has = false;
          gp_XYZ normal(const gp_Pnt& p, double tol)
          {
            uv  = has ? sas->NextValueOfUV(uv, p, 1e-12, tol) : sas->ValueOfUV(p, 1e-12);
            has = true;
            BRepLProp_SLProps lp(s, uv.X(), uv.Y(), 1, 1e-9);
            const gp_Dir      d = lp.IsNormalDefined() ? lp.Normal() : gp_Dir(0, 0, 1);
            return (f.Orientation() == TopAbs_REVERSED ? d.Reversed() : d).XYZ();
          }
        };
        Foot foot[2];
        for (int k = 0; k < 2; ++k)
        {
          foot[k].f   = TopoDS::Face(faces(k == 0 ? fa : fb));
          foot[k].sas = new ShapeAnalysis_Surface(BRep_Tool::Surface(foot[k].f));
          foot[k].s.Initialize(foot[k].f);
        }
        // One step: the point on both offsets in the plane across the edge at its parameter w (from its own guess).
        auto step_at = [&](double w, gp_XYZ& y, int k) -> bool {
          gp_Pnt p;
          gp_Vec d;
          oc.D1(w, p, d);
          if (d.Magnitude() < 1e-12)
            return false;
          quad::Surf pl;
          pl.kind                 = GeomAbs_Plane;
          pl.n                    = d.Normalized().XYZ();
          pl.c                    = pl.n.Dot(p.XYZ());
          const quad::Surf* s3[3] = {&sf[(size_t)fa], &sf[(size_t)fb], &pl};
          // (The point t off both faces' tangent planes: (na + nb) t / (1 + na·nb), right for tangent faces too.)
          const gp_XYZ      na    = foot[0].normal(p, 1e-6 * size), nb = foot[1].normal(p, 1e-6 * size);
          y                       = p.XYZ() - (na + nb) * (t / std::max(1 + na.Dot(nb), 1e-3));
          // (One face removed: t off the kept one's tangent plane, on the removed one's; one wall in where the two
          // are all but parallel.)
          if (kept[(size_t)fa] != kept[(size_t)fb])
          {
            const gp_XYZ nk = kept[(size_t)fa] ? na : nb, nr = kept[(size_t)fa] ? nb : na;
            const double cc = nk.Dot(nr), den = 1 - cc * cc;
            y               = den > 1e-3 ? p.XYZ() + nk * (-t / den) + nr * (t * cc / den) : p.XYZ() - nk * t;
          }
          // (Where the faces are tangent the point t along the common normal is on both offsets (to t θ²); the solve
          // has no crossing to find there.)
          if (kept[(size_t)fa] && kept[(size_t)fb] && na.Dot(nb) > std::cos(1e-4))
            return true;
          const gp_XYZ y0m = y;
          // (Near its first guess, on both offsets: a solve can end on a false zero where a free-form offset's foot is
          // held at its extension's end, 3 mm off (c2-rings-loft's band after the ring's Ø20.5 edit).)
          auto fits = [&]() {
            if ((y - p.XYZ()).Modulus() >= 10 * thickness || (y - y0m).Modulus() > 3 * std::max((y0m - p.XYZ()).Modulus(), t))
              return false;
            for (const int f : {fa, fb})
            {
              gp_XYZ g;
              if (sf[(size_t)f].general && !(std::abs(quad::eval_grad_near(sf[(size_t)f], y, g, size)) < 1e-6 * size))
                return false;
            }
            return true;
          };
          bool ok = quad::solve3_grad(s3, y, size) && fits();
          if (!ok)
            ok = (y = y0m, quad::solve3_damped(s3, y, size)) && fits();
          if (!ok && dbg)
          {
            gp_XYZ g0, g1;
            const double e0 = quad::eval_grad_near(sf[(size_t)fa], y0m, g0, size), e1 = quad::eval_grad_near(sf[(size_t)fb], y0m, g1, size);
            std::fprintf(stderr, "quadrics: edge %d's march step %d from %.4f %.4f %.4f failed (values there %g %g; to %.4f %.4f %.4f); ends %.4f %.4f %.4f / %.4f %.4f %.4f\n", i, k, y0m.X() * 1e3, y0m.Y() * 1e3, y0m.Z() * 1e3, e0, e1, y.X() * 1e3, y.Y() * 1e3, y.Z() * 1e3, A.X() * 1e3, A.Y() * 1e3, A.Z() * 1e3, B.X() * 1e3, B.Y() * 1e3, B.Z() * 1e3);
            for (const int f : {fa, fb})
              if (sf[(size_t)f].general)
              {
                double U0, U1, V0, V1;
                sf[(size_t)f].base->Bounds(U0, U1, V0, V1);
                std::fprintf(stderr, "quadrics:   face %d own [%g, %g] x [%g, %g], surface [%g, %g] x [%g, %g], hint (%g, %g)\n", f, sf[(size_t)f].own[0], sf[(size_t)f].own[1], sf[(size_t)f].own[2], sf[(size_t)f].own[3], U0, U1, V0, V1, sf[(size_t)f].hint.X(), sf[(size_t)f].hint.Y());
              }
          }
          return ok;
        };
        // (Closer at the ends: a corner can sit by a curl, where a free-form offset's parameters run fast.)
        std::vector<double> ws(n + 1, 0.0);
        for (int k = 1; k < n && marched; ++k)
        {
          ws[(size_t)k] = m0 + (m1 - m0) * 0.5 * (1 - std::cos(M_PI * k / n));
          gp_XYZ y;
          marched  = step_at(ws[(size_t)k], y, k);
          q(k + 1) = gp_Pnt(y);
        }
        q(1)     = A;
        q(n + 1) = B;
        // (Where it crosses a face's own bounds into GeomLib's tangent extension (on the face's tangent plane there,
        // its curvature not), the offset turns a corner and the points' curve with it: the crossing found by halving
        // the edge's parameter, each try a step, and the curve fitted in pieces meeting there (c2-impeller-loft's
        // inlet seams: one smooth curve through it ran 0.27 mm off the inlet's offset).)
        std::vector<gp_Pnt> qv(q.begin(), q.end());
        std::vector<size_t> corners;
        std::vector<int>    corner_faces;
        std::vector<std::pair<int, gp_Pnt2d>> corner_uv;
        if (marched && tangent_ext)
        {
          struct Side
          {
            int                                f;
            occ::handle<ShapeAnalysis_Surface> sas;
            gp_Pnt2d                           at;
            bool                               has = false;
          };
          std::vector<Side> sides;
          for (const int f : {fa, fb})
            if (sf[(size_t)f].general && kept[(size_t)f] && !sf[(size_t)f].base.IsNull())
              sides.push_back({f, new ShapeAnalysis_Surface(sf[(size_t)f].base)});
          auto side_of = [&](Side& sd, const gp_Pnt& x) {
            const double* own = sf[(size_t)sd.f].own;
            sd.at             = sd.has ? sd.sas->NextValueOfUV(sd.at, x, 1e3 * tol) : sd.sas->ValueOfUV(x, 1e3 * tol);
            sd.has            = true;
            const double eu = 1e-9 * std::max(1.0, own[1] - own[0]), ev = 1e-9 * std::max(1.0, own[3] - own[2]);
            return (int)(sd.at.X() < own[0] - eu) | (int)(sd.at.X() > own[1] + eu) << 1 | (int)(sd.at.Y() < own[2] - ev) << 2 | (int)(sd.at.Y() > own[3] + ev) << 3;
          };
          for (Side& sd : sides)
          {
            std::vector<int> sv(qv.size());
            for (size_t k = 1; k + 1 < qv.size(); ++k)
              sv[k] = side_of(sd, qv[k]);
            for (size_t k = 1; k + 2 < qv.size() && marched; ++k)
            {
              if (sv[k] == sv[k + 1])
                continue;
              // (On the crossed bound's iso-line of the face's own surface, the point its offset has there that is on
              // the other face's offset too: a root of the other's value along it, between the two points' places
              // (Illinois). Their sides by projection are only good to a micrometre by the corner, the base's
              // curvature changing there.)
              const int     bit = sv[k] ^ sv[k + 1];
              const double* own = sf[(size_t)sd.f].own;
              const bool    along_u = (bit & 12) != 0; // a v bound crossed: the iso-line runs along u
              const double  fixed = (bit & 1) ? own[0] : (bit & 2) ? own[1] : (bit & 4) ? own[2] : own[3];
              const int     other = sd.f == fa ? fb : fa;
              const quad::Surf& Sf  = sf[(size_t)sd.f];
              auto on_iso = [&](double sp) {
                gp_Pnt P;
                gp_Vec du, dv;
                Sf.base->D1(along_u ? sp : fixed, along_u ? fixed : sp, P, du, dv);
                gp_Vec N = du.Crossed(dv);
                if (N.Magnitude() < 1e-300)
                  return gp_XYZ(1e300, 1e300, 1e300);
                N.Normalize();
                return P.XYZ() + N.XYZ() * Sf.d;
              };
              side_of(sd, qv[k]);
              double lo = along_u ? sd.at.X() : sd.at.Y();
              side_of(sd, qv[k + 1]);
              double hi = along_u ? sd.at.X() : sd.at.Y();
              double flo = quad::eval(sf[(size_t)other], on_iso(lo)), fhi = quad::eval(sf[(size_t)other], on_iso(hi));
              gp_XYZ y   = qv[k + 1].XYZ();
              if (!(flo * fhi < 0) || std::abs(flo) > 1e299 || std::abs(fhi) > 1e299)
                continue;
              int last = 0;
              for (int it = 0; it < 60 && std::abs(hi - lo) > 1e-14 * std::max(1.0, std::abs(hi)); ++it)
              {
                const double mid = (lo * fhi - hi * flo) / (fhi - flo);
                const double fm  = quad::eval(sf[(size_t)other], on_iso(mid));
                if (std::abs(fm) < 1e-13 * size || std::abs(fm) > 1e299)
                {
                  lo = hi = mid;
                  break;
                }
                if ((fm < 0) == (flo < 0))
                {
                  lo = mid, flo = fm;
                  if (last == -1)
                    fhi *= 0.5;
                  last = -1;
                }
                else
                {
                  hi = mid, fhi = fm;
                  if (last == 1)
                    flo *= 0.5;
                  last = 1;
                }
              }
              const double s_corner = 0.5 * (lo + hi);
              y                     = on_iso(s_corner);
              if (std::abs(y.X()) > 1e299)
                continue;
              // (Its parameter on the edge: between the two points', by where it lies between them.)
              const double fr = std::clamp((y - qv[k].XYZ()).Dot(qv[k + 1].XYZ() - qv[k].XYZ()) / std::max((qv[k + 1].XYZ() - qv[k].XYZ()).SquareModulus(), 1e-300), 1e-6, 1 - 1e-6);
              hi              = ws[k] + (ws[k + 1] - ws[k]) * fr;
              corners.push_back(k);
              corner_uv.push_back({sd.f, gp_Pnt2d(along_u ? s_corner : fixed, along_u ? fixed : s_corner)});
              if (std::find(corner_faces.begin(), corner_faces.end(), sd.f) == corner_faces.end())
                corner_faces.push_back(sd.f);
              qv.insert(qv.begin() + (std::ptrdiff_t)k + 1, gp_Pnt(y));
              ws.insert(ws.begin() + (std::ptrdiff_t)k + 1, hi);
              sv.insert(sv.begin() + (std::ptrdiff_t)k + 1, sv[k + 1]);
              for (size_t& c2 : corners)
                if (c2 > k)
                  ++c2;
              corners.back() = k + 1;
              if (dbg)
                std::fprintf(stderr, "quadrics: edge %d turns a corner at %.4f %.4f %.4f mm (face %d's own bounds)\n", i, y.X() * 1e3, y.Y() * 1e3, y.Z() * 1e3, sd.f);
              ++k;
            }
          }
          // (Sorted with their places.)
          std::vector<size_t> order(corners.size());
          for (size_t c2 = 0; c2 < order.size(); ++c2)
            order[c2] = c2;
          std::sort(order.begin(), order.end(), [&](size_t x, size_t y2) { return corners[x] < corners[y2]; });
          std::vector<size_t>                   sc;
          std::vector<std::pair<int, gp_Pnt2d>> su;
          for (const size_t o : order)
            sc.push_back(corners[o]), su.push_back(corner_uv[o]);
          corners   = sc;
          corner_uv = su;
        }
        if (marched)
        {
          // By chord length; its curves on the faces fitted through the same points at the same parameters (below).
          std::vector<double> pr(qv.size(), 0.0);
          for (size_t k = 1; k < qv.size(); ++k)
            pr[k] = pr[k - 1] + qv[k].Distance(qv[k - 1]);
          // (Each piece fitted, then joined knot to knot: C0 at the corners, the poles there the corner.)
          std::vector<size_t> ends = {0};
          ends.insert(ends.end(), corners.begin(), corners.end());
          ends.push_back(qv.size() - 1);
          occ::handle<Geom_BSplineCurve> joined;
          for (size_t cpos = 0; cpos + 1 < ends.size() && marched; ++cpos)
          {
            const int                  np3 = (int)(ends[cpos + 1] - ends[cpos] + 1);
            NCollection_Array1<gp_Pnt> qq(1, np3);
            NCollection_Array1<double> pp3(1, np3);
            for (int k = 0; k < np3; ++k)
              qq(k + 1) = qv[ends[cpos] + (size_t)k], pp3(k + 1) = pr[ends[cpos] + (size_t)k];
            occ::handle<Geom_BSplineCurve> piece;
            if (np3 >= 3)
            {
              GeomAPI_PointsToBSpline fit(qq, pp3, 3, 8, GeomAbs_C2, 1e-7 * size);
              if (fit.IsDone())
                piece = fit.Curve();
            }
            else
            {
              NCollection_Array1<double> kn(1, 2);
              NCollection_Array1<int>    mu(1, 2);
              kn(1) = pp3(1), kn(2) = pp3(np3), mu(1) = mu(2) = 2;
              piece = new Geom_BSplineCurve(qq, kn, mu, 1);
            }
            if (piece.IsNull())
            {
              marched = false;
              break;
            }
            if (joined.IsNull())
            {
              joined = piece;
              continue;
            }
            const int deg = std::max(joined->Degree(), piece->Degree());
            joined->IncreaseDegree(deg);
            piece->IncreaseDegree(deg);
            const int                  n1 = joined->NbPoles(), n2 = piece->NbPoles(), k1 = joined->NbKnots(), k2 = piece->NbKnots();
            NCollection_Array1<gp_Pnt> poles(1, n1 + n2 - 1);
            NCollection_Array1<double> knots(1, k1 + k2 - 1);
            NCollection_Array1<int>    mults(1, k1 + k2 - 1);
            for (int p = 1; p <= n1; ++p)
              poles(p) = joined->Pole(p);
            for (int p = 2; p <= n2; ++p)
              poles(n1 + p - 1) = piece->Pole(p);
            poles(n1) = qv[ends[cpos]];
            for (int p = 1; p <= k1; ++p)
              knots(p) = joined->Knot(p), mults(p) = joined->Multiplicity(p);
            mults(k1) = deg;
            for (int p = 2; p <= k2; ++p)
              knots(k1 + p - 1) = piece->Knot(p), mults(k1 + p - 1) = piece->Multiplicity(p);
            joined = new Geom_BSplineCurve(poles, knots, mults, deg);
          }
          if (marched && !joined.IsNull())
          {
            c  = joined;
            p0 = c->FirstParameter();
            p1 = c->LastParameter();
            marched_at[i] = {pr, qv, corners, corner_faces, corner_uv};
          }
        }
      }
      if (c.IsNull())
      {
        if (dbg)
        {
          const gp_Pnt m = oc.Value(0.5 * (oc.FirstParameter() + oc.LastParameter()));
          std::fprintf(stderr, "quadrics: edge %d (faces %d kind %d, %d kind %d, tangent %d) at %g %g %g, %zu candidates\n", i, fa, (int)sf[(size_t)fa].kind, fb, (int)sf[(size_t)fb].kind, (int)tangent[(size_t)i], m.X(), m.Y(), m.Z(), cands.size());
          for (const auto& cand : cands)
          {
            GeomAPI_ProjectPointOnCurve pa(A, cand), pb(B, cand);
            const gp_Pnt e0 = cand->Value(cand->FirstParameter()), e1 = cand->Value(cand->LastParameter());
            std::fprintf(stderr, "  candidate: A %g B %g; A %g %g %g, B %g %g %g, ends %g %g %g / %g %g %g, tol %g\n", pa.NbPoints() ? pa.LowerDistance() : -1.0, pb.NbPoints() ? pb.LowerDistance() : -1.0, A.X(), A.Y(), A.Z(), B.X(), B.Y(), B.Z(), e0.X(), e0.Y(), e0.Z(), e1.X(), e1.Y(), e1.Z(), tol);
          }
        }
        return no("no intersection of two offsets through an edge's ends");
      }
    }
    const TopoDS_Vertex& v0 = sa >= 0 ? splits[(size_t)sa].vb : vx[(size_t)ia];
    const TopoDS_Vertex& v1 = sb >= 0 ? splits[(size_t)sb].vb : vx[(size_t)ib];
    // (A nearly tangent edge lies on one face's offset, the other's up to its slack away.)
    if (slack[(size_t)i] > 0)
      for (const auto& [v, u] : {std::pair{v0, p0}, std::pair{v1, p1}})
      {
        const double d = std::max(BRep_Tool::Pnt(v).Distance(c->Value(u)), slack[(size_t)i]);
        if (d > BRep_Tool::Tolerance(v))
          BRep_Builder().UpdateVertex(v, 1.01 * d);
      }
    BRepBuilderAPI_MakeEdge mk(c, v0, v1, p0, p1);
    if (!mk.IsDone())
      return no("an offset edge failed");
    ex[(size_t)i] = mk.Edge();
    if (slack[(size_t)i] > BRep_Tool::Tolerance(ex[(size_t)i]))
      BRep_Builder().UpdateEdge(ex[(size_t)i], slack[(size_t)i]);
    if (group[(size_t)i] != 0)
      group_edge[(size_t)group[(size_t)i]] = i;
  }
  // The split corners' edges: on the hinge's and the wall's offsets, from the first corner to the second.
  for (SplitCorner& sp : splits)
  {
    const gp_Pnt         A  = gp_Pnt(sp.from >= 0 ? splits[(size_t)sp.from].pb : pts[(size_t)sp.v]), B = gp_Pnt(sp.pb);
    const TopoDS_Vertex& va = sp.from >= 0 ? splits[(size_t)sp.from].vb : vx[(size_t)sp.v];
    if (sp.rim)
    {
      // A flat rim's end: across the wall's offset along the rim's plane, straight (a planar wall's).
      if (A.Distance(B) <= 10 * tol || (!sp.at_vertex && std::abs(quad::eval(sf[(size_t)sp.wall], 0.5 * (A.XYZ() + B.XYZ()))) > 1e3 * tol))
        return no("a flat rim's end edge not straight");
      BRepBuilderAPI_MakeEdge mk(new Geom_Line(A, gp_Dir(gp_Vec(A, B))), vx[(size_t)sp.v], sp.vb, 0.0, A.Distance(B));
      if (!mk.IsDone())
        return no("a flat rim's end edge failed");
      sp.bridge = mk.Edge();
      continue;
    }
    GeomAPI_IntSS           is(sf[(size_t)sp.hinge].off, sf[(size_t)sp.wall].off, 1e-9 * size);
    occ::handle<Geom_Curve> c;
    double                  u0 = 0, u1 = 0, off = 0;
    // (Within OCCT's confusion: the intersection's fit 9e-8 off a 55 µm bridge's end, c2-rings-loft's Shell 1.)
    const double within = std::max(1e3 * tol, Precision::Confusion());
    for (int k = 1; is.IsDone() && k <= is.NbLines() && c.IsNull(); ++k)
    {
      occ::handle<Geom_Curve>     cand = is.Line(k);
      GeomAPI_ProjectPointOnCurve pa(A, cand), pb(B, cand);
      if (pa.NbPoints() == 0 || pb.NbPoints() == 0 || pa.LowerDistance() > within || pb.LowerDistance() > within)
        continue;
      off = std::max(pa.LowerDistance(), pb.LowerDistance());
      u0  = pa.LowerDistanceParameter();
      u1 = pb.LowerDistanceParameter();
      if (cand->IsPeriodic())
      {
        // The short way round.
        const double per = cand->Period();
        u1 = u0 + std::remainder(u1 - u0, per);
      }
      if (u1 < u0)
      {
        cand = cand->Reversed();
        u0   = cand->ReversedParameter(u0);
        u1   = cand->ReversedParameter(u1);
      }
      c = cand;
    }
    if (c.IsNull() && A.Distance(B) > 10 * tol)
    {
      // A short bridge the intersection splits between two curves (Shell 1 at 10.4 mm, 10 µm): straight, where that
      // lies on both offsets.
      bool on = true;
      for (const double w : {0.25, 0.5, 0.75})
      {
        const gp_XYZ p = A.XYZ() + (B.XYZ() - A.XYZ()) * w;
        on = on && std::abs(quad::eval(sf[(size_t)sp.hinge], p)) <= within && std::abs(quad::eval(sf[(size_t)sp.wall], p)) <= within;
      }
      if (on)
      {
        c  = new Geom_Line(A, gp_Dir(gp_Vec(A, B)));
        u0 = 0;
        u1 = A.Distance(B);
      }
    }
    if (c.IsNull())
      return no("a split corner's edge not found");
    if (off > 1e3 * tol)
    {
      bld.UpdateVertex(va, 1.05 * off);
      bld.UpdateVertex(sp.vb, 1.05 * off);
    }
    BRepBuilderAPI_MakeEdge mk(c, va, sp.vb, u0, u1);
    if (!mk.IsDone())
      return no("a split corner's edge failed");
    sp.bridge = mk.Edge();
  }
  // A flat rim's line of tangency in three: the removed face's skin at each end, the rim between its ends' second
  // corners (the line's own curve, as the line's way).
  std::map<int, std::array<TopoDS_Edge, 3>>          pieces;
  std::vector<std::pair<TopoDS_Shape, TopoDS_Edge>> h_rim_edges; // (the line, a piece)
  for (int i = 1; i <= ne; ++i)
  {
    if (!rimt[(size_t)i])
      continue;
    const TopoDS_Edge e = TopoDS::Edge(edges(i).Oriented(TopAbs_FORWARD));
    TopoDS_Vertex     a, b;
    TopExp::Vertices(e, a, b);
    const int ka = vsplit[(size_t)verts.FindIndex(a)], kb = vsplit[(size_t)verts.FindIndex(b)];
    if (ka < 0 || kb < 0 || !splits[(size_t)ka].rim || !splits[(size_t)kb].rim || BRep_Tool::IsClosed(e, TopoDS::Face(ef.FindFromKey(e).First())))
      return no("a flat rim's line without both ends");
    double                        f0, f1;
    const occ::handle<Geom_Curve> c3 = BRep_Tool::Curve(e, f0, f1);
    GeomAPI_ProjectPointOnCurve   pa(gp_Pnt(splits[(size_t)ka].pb), c3), pb(gp_Pnt(splits[(size_t)kb].pb), c3);
    if (c3.IsNull() || pa.NbPoints() == 0 || pb.NbPoints() == 0)
      return no("a flat rim's line without both ends");
    // (A rim's end at the line's own vertex: no skin there.)
    const bool   at_a = splits[(size_t)ka].at_vertex, at_b = splits[(size_t)kb].at_vertex;
    const double ua = at_a ? f0 : pa.LowerDistanceParameter(), ub = at_b ? f1 : pb.LowerDistanceParameter();
    if (!((at_a || f0 < ua) && ua < ub && (at_b || ub < f1)))
      return no("a flat rim's ends cross");
    auto piece = [&](const TopoDS_Vertex& v0, const TopoDS_Vertex& v1, double u0, double u1) {
      TopoDS_Edge pe;
      bld.MakeEdge(pe, c3, BRep_Tool::Tolerance(e));
      bld.Add(pe, v0.Oriented(TopAbs_FORWARD));
      bld.Add(pe, v1.Oriented(TopAbs_REVERSED));
      bld.Range(pe, u0, u1);
      return pe;
    };
    pieces[i] = {at_a ? TopoDS_Edge() : piece(a, splits[(size_t)ka].vb, f0, ua), piece(splits[(size_t)ka].vb, splits[(size_t)kb].vb, ua, ub), at_b ? TopoDS_Edge() : piece(splits[(size_t)kb].vb, b, ub, f1)};
    for (const TopoDS_Edge& pe : pieces[i])
      if (!pe.IsNull())
        h_rim_edges.emplace_back(edges(i), pe);
  }
  // An opened wall closed around whose rim goes past its own surface's end (an imported slot's, outward): on the longer
  // surface, the part's circles there as copies (the part's own edges stay as they are).
  std::vector<char> longer(sf.size());
  for (size_t i = 1; i < sf.size(); ++i)
  {
    if (!ran_on[i])
      continue;
    const occ::handle<Geom_Surface> was = BRep_Tool::Surface(TopoDS::Face(faces((int)i)));
    double                          b[4];
    was->Bounds(b[0], b[1], b[2], b[3]);
    bool             past = false, alone = true;
    std::vector<int> round;
    for (TopExp_Explorer x(faces((int)i), TopAbs_EDGE); x.More(); x.Next())
    {
      const int k = edges.FindIndex(x.Current());
      if (seam[(size_t)k])
        continue;
      const int o = efi[(size_t)k][0] == (int)i ? efi[(size_t)k][1] : efi[(size_t)k][0];
      alone       = alone && !ex[(size_t)k].IsNull() && kept[(size_t)o] && !collapse[(size_t)o] && !strip[(size_t)o] && pieces.count(k) == 0;
      if (!alone)
        break;
      round.push_back(k);
      const gp_Pnt   P  = BRep_Tool::Pnt(TopExp::FirstVertex(ex[(size_t)k]));
      const gp_Pnt2d uv = sf[i].sas->ValueOfUV(P, tol);
      past              = past || sf[i].base->Value(std::clamp(uv.X(), b[0], b[1]), std::clamp(uv.Y(), b[2], b[3])).Distance(P) > tol;
    }
    if (!alone || !past)
      continue;
    longer[i] = 1;
    for (const int k : round)
    {
      const TopoDS_Edge e  = TopoDS::Edge(edges(k).Oriented(TopAbs_FORWARD));
      TopoDS_Edge       pe = TopoDS::Edge(e.EmptyCopied());
      for (TopoDS_Iterator v(e); v.More(); v.Next())
        bld.Add(pe, v.Value());
      pieces[k] = {TopoDS_Edge(), pe, TopoDS_Edge()};
      h_rim_edges.emplace_back(edges(k), pe);
    }
  }
  // A split corner's edge on a face (surface g): projected, a whole number of periods on to start where its first
  // corner's edge `by` ends on the face. (Not projected, a short bridge on a free-form offset (c2-rings-loft's Shell 1
  // at 9.6 mm, 55 µm): straight between its ends' feet, the edge as tolerant as that is off it.)
  auto bridge_curve = [&](const SplitCorner& sp, const TopoDS_Face& face, const occ::handle<Geom_Surface>& g, const TopoDS_Edge& by) {
    double                          f0, f1, b0, b1;
    const occ::handle<Geom2d_Curve> pby = BRep_Tool::CurveOnSurface(by, face, f0, f1);
    const occ::handle<Geom_Curve>   c3  = BRep_Tool::Curve(sp.bridge, b0, b1);
    if (pby.IsNull() || c3.IsNull())
      return false;
    occ::handle<Geom2d_Curve> pc   = GeomProjLib::Curve2d(c3, b0, b1, g);
    double                    wide = 1e3 * tol;
    if (pc.IsNull())
    {
      ShapeAnalysis_Surface        sas(g);
      const gp_Pnt2d               q0 = sas.ValueOfUV(c3->Value(b0), 1e3 * tol), q1 = sas.NextValueOfUV(q0, c3->Value(b1), 1e3 * tol);
      NCollection_Array1<gp_Pnt2d> poles(1, 2);
      NCollection_Array1<double>   knots(1, 2);
      NCollection_Array1<int>      mults(1, 2);
      poles(1) = q0, poles(2) = q1, knots(1) = b0, knots(2) = b1, mults(1) = mults(2) = 2;
      pc = new Geom2d_BSplineCurve(poles, knots, mults, 1);
      for (int p = 0; p <= 8; ++p)
      {
        const double   u  = b0 + (b1 - b0) * p / 8;
        const gp_Pnt2d uv = pc->Value(u);
        wide              = std::max(wide, 1.5 * g->Value(uv.X(), uv.Y()).Distance(c3->Value(u)));
      }
      if (wide > 0.1 * c3->Value(b0).Distance(c3->Value(b1)))
        return false;
    }
    const gp_Pnt2d at = pby->Value(TopExp::FirstVertex(by).IsSame(vx[(size_t)sp.v]) ? f0 : f1), p = pc->Value(b0);
    const double   du = g->IsUPeriodic() ? std::round((at.X() - p.X()) / g->UPeriod()) * g->UPeriod() : 0;
    const double   dv = g->IsVPeriodic() ? std::round((at.Y() - p.Y()) / g->VPeriod()) * g->VPeriod() : 0;
    if (du != 0 || dv != 0)
      pc = occ::down_cast<Geom2d_Curve>(pc->Translated(gp_Vec2d(du, dv)));
    bld.UpdateEdge(sp.bridge, pc, face, wide);
    bld.Range(sp.bridge, face, b0, b1);
    if (wide > 1e3 * tol)
      for (TopExp_Explorer x(sp.bridge, TopAbs_VERTEX); x.More(); x.Next())
        bld.UpdateVertex(TopoDS::Vertex(x.Current()), std::max(BRep_Tool::Tolerance(TopoDS::Vertex(x.Current())), wide));
    return true;
  };
  // An edge between two removed faces: its piece from each end that has a kept face up to the corner there, the kept
  // face's offset meeting the edge (its own curves, cut); [0] from its first vertex, [1] to its last.
  std::map<int, std::array<TopoDS_Edge, 2>> rr_pieces;
  for (int i = 1; i <= ne; ++i)
  {
    if (!rr[(size_t)i])
      continue;
    const TopoDS_Edge e = TopoDS::Edge(edges(i).Oriented(TopAbs_FORWARD));
    TopoDS_Vertex     a, b;
    TopExp::Vertices(e, a, b);
    double                          p0, p1;
    const occ::handle<Geom_Curve>   c  = BRep_Tool::Curve(e, p0, p1);
    const TopoDS_Face&              fa = TopoDS::Face(faces(efi[(size_t)i][0]));
    const TopoDS_Face&              fb = TopoDS::Face(faces(efi[(size_t)i][1]));
    double                          a0, a1, b0, b1;
    const occ::handle<Geom2d_Curve> ca = BRep_Tool::CurveOnSurface(e, fa, a0, a1), cb = BRep_Tool::CurveOnSurface(e, fb, b0, b1);
    if (c.IsNull() || ca.IsNull() || cb.IsNull() || a.IsNull() || b.IsNull() || a.IsSame(b) || !BRep_Tool::SameParameter(e) || a0 != p0 || a1 != p1 || b0 != p0 || b1 != p1)
      return no("two removed faces' edge without its curves");
    const double et = std::max(BRep_Tool::Tolerance(e), 1e3 * tol);
    // (Where the corner at each end lies on the edge: the end itself where no face there is kept.)
    // (Past the end, on the edge's own line, where the kept face there meets the removed ones concavely: a step's riser.)
    double     at[2] = {p0, p1};
    bool       has[2] = {false, false}, past[2] = {false, false};
    const bool flat = sf[(size_t)efi[(size_t)i][0]].kind == GeomAbs_Plane && sf[(size_t)efi[(size_t)i][1]].kind == GeomAbs_Plane;
    for (int k = 0; k < 2; ++k)
    {
      const int iv = verts.FindIndex(k == 0 ? a : b);
      bool      any_kept = false;
      for (ShapeList::Iterator it(vf.FindFromKey(verts(iv))); it.More(); it.Next())
        any_kept = any_kept || kept[(size_t)faces.FindIndex(it.Value())];
      if (!any_kept)
        continue;
      GeomAPI_ProjectPointOnCurve pr{gp_Pnt(pts[(size_t)iv]), c, p0, p1};
      if (flat && (pr.NbPoints() == 0 || pr.LowerDistance() > et))
      {
        const BRepAdaptor_Curve ac(e);
        if (ac.GetType() == GeomAbs_Line)
        {
          const double u = ElCLib::Parameter(ac.Line(), gp_Pnt(pts[(size_t)iv]));
          if ((k == 0 ? u < p0 : u > p1) && ElCLib::Value(u, ac.Line()).Distance(gp_Pnt(pts[(size_t)iv])) <= et)
          {
            at[k]   = u;
            has[k]  = true;
            past[k] = true;
            continue;
          }
        }
      }
      if (pr.NbPoints() == 0 || pr.LowerDistance() > et)
      {
        if (dbg)
        {
          const gp_Pnt V = BRep_Tool::Pnt(TopoDS::Vertex(verts(iv)));
          std::fprintf(stderr, "quadrics: edge %d (faces %d %d) end %d at %.4f %.4f %.4f mm, corner %.4f %.4f %.4f mm, faces", i, efi[(size_t)i][0], efi[(size_t)i][1], k, V.X() * 1e3, V.Y() * 1e3, V.Z() * 1e3, pts[(size_t)iv].X() * 1e3, pts[(size_t)iv].Y() * 1e3, pts[(size_t)iv].Z() * 1e3);
          for (ShapeList::Iterator it(vf.FindFromKey(verts(iv))); it.More(); it.Next())
            std::fprintf(stderr, " %d", faces.FindIndex(it.Value()));
          std::fprintf(stderr, "\n");
        }
        return no("a corner off the edge between two removed faces");
      }
      at[k]  = pr.LowerDistanceParameter();
      has[k] = true;
    }
    // (The kept walls' offsets cross before they reach it: the opening's edge isn't there.)
    if (!(at[1] - at[0] > 1e-9 * (p1 - p0)) || (has[0] && !past[0] && !(at[0] > p0)) || (has[1] && !past[1] && !(at[1] < p1)))
      return no("an edge between two removed faces shorter than the walls at its ends");
    std::array<TopoDS_Edge, 2> two;
    for (int k = 0; k < 2; ++k)
    {
      if (!has[k])
        continue;
      const TopoDS_Shape end = (k == 0 ? a : b).Oriented(k == 0 ? TopAbs_FORWARD : TopAbs_REVERSED);
      const TopoDS_Shape cv  = vx[(size_t)verts.FindIndex(k == 0 ? a : b)].Oriented(k == 0 ? TopAbs_REVERSED : TopAbs_FORWARD);
      const double         u0 = k == 0 ? p0 : at[1], u1 = k == 0 ? at[0] : p1;
      TopoDS_Edge          pe;
      if (past[k])
      {
        // (Past the end it runs against the edge: made along it and turned round.)
        bld.MakeEdge(pe, new Geom_Line(BRepAdaptor_Curve(e).Line()), et);
        bld.Add(pe, (k == 0 ? cv : end).Oriented(TopAbs_FORWARD));
        bld.Add(pe, (k == 0 ? end : cv).Oriented(TopAbs_REVERSED));
        bld.Range(pe, u1, u0);
        two[(size_t)k] = TopoDS::Edge(pe.Reversed());
        continue;
      }
      bld.MakeEdge(pe, c, et);
      bld.Add(pe, k == 0 ? end : cv);
      bld.Add(pe, k == 0 ? cv : end);
      bld.UpdateEdge(pe, ca, fa, et);
      bld.UpdateEdge(pe, cb, fb, et);
      bld.Range(pe, u0, u1);
      bld.SameParameter(pe, true);
      bld.SameRange(pe, true);
      two[(size_t)k] = pe;
    }
    rr_pieces[i] = two;
  }
  lap("edges");
  bool ok_wires = true;
  auto offset_wire = [&](const TopoDS_Shape& w) {
    TopoDS_Wire ow;
    bld.MakeWire(ow);
    for (TopoDS_Iterator it(w, false); it.More(); it.Next())
    {
      const int k = edges.FindIndex(it.Value());
      if (gone[(size_t)k] && !base_by[(size_t)k].empty())
      {
        // A strip's base: the strip's top edges' offsets, from where the base starts (its corner and the top's one).
        std::vector<TopoDS_Edge> chain = base_by[(size_t)k];
        const int start = find(verts.FindIndex(TopExp::FirstVertex(TopoDS::Edge(it.Value()), true)));
        if (find(verts.FindIndex(TopExp::FirstVertex(chain.front(), true))) != start)
        {
          std::reverse(chain.begin(), chain.end());
          for (TopoDS_Edge& te : chain)
            te.Reverse();
        }
        for (const TopoDS_Edge& te : chain)
        {
          const int j = edges.FindIndex(te);
          if (ex[(size_t)j].IsNull())
          {
            ok_wires = false;
            continue;
          }
          bld.Add(ow, ex[(size_t)j].Oriented(flip[(size_t)j] ? TopAbs::Reverse(te.Orientation()) : te.Orientation()));
        }
        continue;
      }
      if (gone[(size_t)k] || rr[(size_t)k])
        continue;
      if (ex[(size_t)k].IsNull())
      {
        if (dbg)
        {
          BRepAdaptor_Curve oc(TopoDS::Edge(it.Value()));
          const gp_Pnt      m = oc.Value(0.5 * (oc.FirstParameter() + oc.LastParameter()));
          std::fprintf(stderr, "quadrics: no offset for edge %d (faces %d %d, tangent %d, group %d) at %g %g %g\n", k, efi[(size_t)k][0], efi[(size_t)k][1], (int)tangent[(size_t)k], group[(size_t)k], m.X(), m.Y(), m.Z());
        }
        ok_wires = false;
        continue;
      }
      bld.Add(ow, ex[(size_t)k].Oriented(flip[(size_t)k] ? TopAbs::Reverse(it.Value().Orientation()) : it.Value().Orientation()));
    }
    // A split corner's edge in the hinge's wire (it has both tangent edges) and the wall's (both edges across): from
    // the first corner where the wire comes into the vertex by the first's edge.
    for (const SplitCorner& sp : splits)
    {
      for (const auto [first, other] : {std::pair{sp.e1, sp.e2}, std::pair{sp.w1, sp.w2}})
      {
        if (first < 0 || other < 0)
          continue;
        TopoDS_Edge in_first;
        bool        has_other = false;
        for (TopoDS_Iterator it(w, false); it.More(); it.Next())
        {
          if (it.Value().IsSame(edges(first)))
            in_first = TopoDS::Edge(it.Value());
          has_other = has_other || it.Value().IsSame(edges(other));
        }
        if (in_first.IsNull() || !has_other)
          continue;
        const bool into = TopExp::LastVertex(in_first, true).IsSame(verts(sp.v));
        bld.Add(ow, into ? sp.bridge : TopoDS::Edge(sp.bridge.Reversed()));
      }
    }
    ow.Closed(true);
    return ow;
  };
  SourceMap    sources;
  HHist        h = new BRepTools_History();
  std::vector<TopoDS_Face> plane_rims; // removed planes' rims: their loops may cross (split_crossed_rim)
  std::vector<TopoDS_Face> loop_rims;  // such rims beside another removed face, one loop each (split_looped_rim)
  for (const auto& [line, pe] : h_rim_edges)
    h->AddModified(line, pe);
  // A piece's curve on face `face` (built on `ff`'s surface): the line's on `ff`.
  auto piece_curve = [&](int line, const TopoDS_Edge& pe, const TopoDS_Face& ff, const TopoDS_Face& face) {
    double                          c0, c1, u0, u1;
    const occ::handle<Geom2d_Curve> c2 = BRep_Tool::CurveOnSurface(TopoDS::Edge(edges(line).Oriented(TopAbs_FORWARD)), ff, c0, c1);
    if (c2.IsNull())
      return false;
    BRep_Tool::Range(pe, u0, u1);
    bld.UpdateEdge(pe, c2, face, BRep_Tool::Tolerance(pe));
    bld.Range(pe, face, u0, u1);
    return true;
  };
  // A kept face whose line of tangency a flat rim cuts: the same face with the line's pieces in its place (null when
  // it has none; `ok` false when a piece's curve on it failed).
  auto with_pieces = [&](const TopoDS_Face& ff, bool& ok) {
    TopoDS_Face nf;
    bool        any = false;
    for (TopExp_Explorer x(ff, TopAbs_EDGE); x.More() && !any; x.Next())
      any = pieces.count(edges.FindIndex(x.Current())) > 0;
    if (!any)
      return nf;
    TopLoc_Location                 loc;
    const occ::handle<Geom_Surface> surf = BRep_Tool::Surface(ff, loc);
    bld.MakeFace(nf, surf, loc, BRep_Tool::Tolerance(ff));
    for (TopoDS_Iterator w(ff, false); w.More(); w.Next())
    {
      TopoDS_Wire nw;
      bld.MakeWire(nw);
      for (TopoDS_Iterator x(w.Value(), false); x.More(); x.Next())
      {
        const int  k  = edges.FindIndex(x.Value());
        const auto pc = pieces.find(k);
        if (pc == pieces.end())
        {
          bld.Add(nw, x.Value());
          continue;
        }
        const bool fwd = x.Value().Orientation() == TopAbs_FORWARD;
        for (int j = 0; j < 3; ++j)
        {
          const TopoDS_Edge& pe = pc->second[(size_t)(fwd ? j : 2 - j)];
          if (pe.IsNull())
            continue;
          if (!piece_curve(k, pe, ff, nf))
          {
            ok = false;
            return TopoDS_Face();
          }
          bld.Add(nw, pe.Oriented(fwd ? TopAbs_FORWARD : TopAbs_REVERSED));
        }
      }
      nw.Closed(true);
      bld.Add(nf, nw.Oriented(w.Value().Orientation()));
    }
    return nf;
  };
  TopoDS_Shell shell, void_shell;
  bld.MakeShell(shell);
  bld.MakeShell(void_shell);
  for (TopoDS_Iterator it(old_shell, false); it.More(); it.Next())
  {
    const TopoDS_Face& f  = TopoDS::Face(it.Value());
    const int          i  = faces.FindIndex(f);
    const TopoDS_Face  ff = TopoDS::Face(f.Oriented(TopAbs_FORWARD));
    if (hollow && (collapse[(size_t)i] || strip[(size_t)i]))
      return no("a hollow whose offsets change its faces");
    if (collapse[(size_t)i] || strip[(size_t)i])
      bld.Add(shell, outward ? TopoDS_Shape(f.Reversed()) : TopoDS_Shape(f)); // (no offset: the neighbours' offsets meet where it was)
    else if (kept[(size_t)i])
    {
      bool              pieces_ok = true;
      const TopoDS_Face nk        = with_pieces(ff, pieces_ok);
      if (!pieces_ok)
        return no("a line's piece without its curve");
      if (!nk.IsNull())
      {
        const TopoDS_Face o = TopoDS::Face(nk.Oriented(outward ? TopAbs::Reverse(f.Orientation()) : f.Orientation()));
        bld.Add(shell, o);
        h->AddModified(f, o);
      }
      else
        bld.Add(shell, outward ? TopoDS_Shape(f.Reversed()) : TopoDS_Shape(f));
      TopoDS_Face of;
      bld.MakeFace(of, sf[(size_t)i].off, 1e3 * tol);
      for (TopoDS_Iterator w(ff, false); w.More(); w.Next())
        bld.Add(of, offset_wire(w.Value()).Oriented(w.Value().Orientation()));
      if (sf[(size_t)i].kind != GeomAbs_Plane)
      {
        ShapeIMap done;
        for (TopExp_Explorer x(ff, TopAbs_EDGE); x.More(); x.Next())
        {
          const int k = edges.FindIndex(x.Current());
          if (done.Contains(edges(k)) || gone[(size_t)k])
            continue;
          done.Add(edges(k));
          if (degen[(size_t)k])
          {
            // The pole's curve on the offset sphere: the original's (the frame is kept).
            double                          c0, c1;
            const occ::handle<Geom2d_Curve> pc = BRep_Tool::CurveOnSurface(TopoDS::Edge(edges(k).Oriented(TopAbs_FORWARD)), ff, c0, c1);
            if (pc.IsNull())
              return no("a pole without its curve");
            const occ::handle<Geom2d_Curve> pn = occ::down_cast<Geom2d_Curve>(pc->Copy());
            // (A cone's tip: at the offset's own height there.)
            if (sf[(size_t)i].kind == GeomAbs_Cone)
              pn->Translate(gp_Vec2d(0, -sf[(size_t)i].r / std::sin(sf[(size_t)i].ang) - pc->Value(c0).Y()));
            bld.UpdateEdge(ex[(size_t)k], pn, of, 1e3 * tol);
            bld.Range(ex[(size_t)k], of, c0, c1);
            continue;
          }
          if (const auto xr = exact_at.find(k); xr != exact_at.end())
          {
            const int g = efi[(size_t)k][0] == i ? 0 : efi[(size_t)k][1] == i ? 1 : -1;
            if (g >= 0 && !xr->second.pc[g].IsNull())
            {
              bld.UpdateEdge(ex[(size_t)k], occ::down_cast<Geom2d_Curve>(xr->second.pc[g]->Copy()), of, 1e3 * tol);
              bld.Range(ex[(size_t)k], of, xr->second.s0, xr->second.s1);
              continue;
            }
          }
          if (const auto mp = marched_at.find(k); mp != marched_at.end())
          {
            // A marched edge: its points' places on the offset, at the 3D curve's parameters, fitted (continuous in a
            // periodic u, then a whole number of turns to the original's start).
            const occ::handle<Geom_Surface>& g = sf[(size_t)i].off;
            const auto& pr                     = mp->second.pr;
            const auto& pts3                   = mp->second.pts;
            NCollection_Array1<gp_Pnt2d> uv(1, (int)pts3.size());
            NCollection_Array1<double>   pp(1, (int)pr.size());
            bool                         on = true;
            // (Each from the last one's place: a free-form offset can fold near a curl, its two sheets through one
            // point.)
            const occ::handle<ShapeAnalysis_Surface> sas = new ShapeAnalysis_Surface(g);
            occ::handle<ShapeAnalysis_Surface>       base_sas;
            // (A foot on the last one's side of the face's seam: 34128's chamfer, periodic in v, its offset extended
            // past the seam and not, the feet of its seam's and its closed rim's points on both sides; the face's own
            // surface's span then.)
            const occ::handle<Geom_Surface> s0 = BRep_Tool::Surface(ff);
            double                          fu0, fu1, fv0, fv1;
            s0->Bounds(fu0, fu1, fv0, fv1);
            const double su = s0->IsUPeriodic() ? s0->UPeriod() : s0->IsUClosed() ? fu1 - fu0 : 0;
            const double sv = s0->IsVPeriodic() ? s0->VPeriod() : s0->IsVClosed() ? fv1 - fv0 : 0;
            auto beside = [&](const gp_Pnt2d& from, gp_Pnt2d w) {
              if (g->IsUPeriodic())
                w.SetX(w.X() + std::round((from.X() - w.X()) / g->UPeriod()) * g->UPeriod());
              else if (su > 0 && std::abs(from.X() - w.X()) > 0.5 * su)
                w.SetX(w.X() + std::round((from.X() - w.X()) / su) * su);
              if (!g->IsVPeriodic() && sv > 0 && std::abs(from.Y() - w.Y()) > 0.5 * sv)
                w.SetY(w.Y() + std::round((from.Y() - w.Y()) / sv) * sv);
              return w;
            };
            for (size_t p = 0; p < pts3.size() && on; ++p)
            {
              gp_Pnt2d w2 = p == 0 ? sas->ValueOfUV(pts3[p], 1e3 * tol) : sas->NextValueOfUV(uv((int)p), pts3[p], 1e3 * tol);
              if (p > 0 && g->Value(w2.X(), w2.Y()).Distance(pts3[p]) >= 1e3 * tol)
                w2 = sas->ValueOfUV(pts3[p], 1e3 * tol);
              // (Off by more than the tolerance (a foot on the offset found loosely, 6 um off by the impeller's inlet
              // seam's corner, its curve on the face then 0.25 mm off between the points): the foot on the face's own
              // surface instead where nearer (the offset keeps its parameters).)
              if (sf[(size_t)i].general && !sf[(size_t)i].base.IsNull() && g->Value(w2.X(), w2.Y()).Distance(pts3[p]) > 1e3 * tol)
              {
                if (base_sas.IsNull())
                  base_sas = new ShapeAnalysis_Surface(sf[(size_t)i].base);
                const gp_Pnt2d wb = base_sas->NextValueOfUV(w2, pts3[p], 1e-12);
                if (g->Value(wb.X(), wb.Y()).Distance(pts3[p]) < g->Value(w2.X(), w2.Y()).Distance(pts3[p]))
                  w2 = wb;
              }
              // (A free-form face's offset keeps its parameters: the nearest foot on the face's own patch, where the
              // projections land on another sheet of the offset.)
              if (sf[(size_t)i].general && g->Value(w2.X(), w2.Y()).Distance(pts3[p]) >= std::max(1e3 * tol, 1e-3 * size))
              {
                gp_XYZ gg;
                if (std::abs(quad::eval_grad_near(sf[(size_t)i], pts3[p].XYZ(), gg, size)) < 1e299)
                  w2 = sf[(size_t)i].hint;
              }
              // (A free-form offset's points by a curl of its surface sit where its parametric offset folds, up to
              // ~50 µm off it: Shell 4's ramp ends; the edge's tolerance says so.)
              on = g->Value(w2.X(), w2.Y()).Distance(pts3[p]) < std::max(1e3 * tol, 1e-3 * size);
              if (!on)
              {
                if (dbg)
                  std::fprintf(stderr, "quadrics: edge %d's marched point %zu of %zu %g off face %d (size %g, tol %g)\n", k, p, pts3.size(), g->Value(w2.X(), w2.Y()).Distance(pts3[p]), i, size, tol);
                break;
              }
              uv((int)p + 1) = p > 1 ? beside(uv((int)p), w2) : w2;
              pp((int)p + 1) = pr[p];
            }
            if (!on)
              return no("a marched edge's curve on its face failed");
            // (The first one by the second, then all by whole spans into the face's own bounds: a closed rim starting on
            // the seam's far side, run on past it.)
            if (uv.Length() > 1)
              uv(1) = beside(uv(2), uv(1));
            for (const auto [span, lo, hi, in_u] : {std::tuple{g->IsUPeriodic() ? 0.0 : su, fu0, fu1, true}, std::tuple{g->IsVPeriodic() ? 0.0 : sv, fv0, fv1, false}})
            {
              if (span <= 0)
                continue;
              double best = 0, least = 1e300;
              for (const double m : {0.0, -1.0, 1.0})
              {
                double out = 0;
                for (const gp_Pnt2d& q : uv)
                {
                  const double x = (in_u ? q.X() : q.Y()) + m * span;
                  out += std::max({0.0, lo - x, x - hi});
                }
                if (out < least - 1e-12)
                  least = out, best = m;
              }
              if (best != 0)
                for (gp_Pnt2d& q : uv)
                  q.Translate(gp_Vec2d(in_u ? best * span : 0, in_u ? 0 : best * span));
            }
            // (Interpolated: PointsToBSpline's 2D fit at given parameters ran 2 radians off its own points.) In pieces
            // meeting at the 3D curve's corners: the parameters turn one there too (GeomLib's tangent extension runs at
            // its own speed: c2-impeller-loft's inlet seams, v past 1 thirty times slower), which one smooth curve
            // through them overshoots (0.48 mm).
            std::vector<gp_Pnt2d> uvs(uv.begin(), uv.end());
            std::vector<double>   pps(pp.begin(), pp.end());
            std::vector<size_t>   corners;
            if (std::find(mp->second.corner_faces.begin(), mp->second.corner_faces.end(), i) != mp->second.corner_faces.end())
            {
              // (Turning a corner: its curve on the face from the 3D curve, four points a step, each projected from
              // the last, the corners where they cross the face's own bounds found by halving the 3D curve's
              // parameter with the same projection.)
              double                        a0, a1;
              const occ::handle<Geom_Curve> c3 = BRep_Tool::Curve(ex[(size_t)k], a0, a1);
              auto foot = [&](const gp_Pnt2d& from, const gp_Pnt& x) {
                gp_Pnt2d w = sas->NextValueOfUV(from, x, 1e3 * tol);
                if (!base_sas.IsNull() || !sf[(size_t)i].base.IsNull())
                {
                  if (base_sas.IsNull())
                    base_sas = new ShapeAnalysis_Surface(sf[(size_t)i].base);
                  if (g->Value(w.X(), w.Y()).Distance(x) > 1e3 * tol)
                  {
                    const gp_Pnt2d wb = base_sas->NextValueOfUV(w, x, 1e-12);
                    if (g->Value(wb.X(), wb.Y()).Distance(x) < g->Value(w.X(), w.Y()).Distance(x))
                      w = wb;
                  }
                }
                return beside(from, w);
              };
              std::vector<gp_Pnt2d> nu = {uvs.front()};
              std::vector<double>   np = {pps.front()};
              for (size_t p = 1; p < uvs.size() && !c3.IsNull(); ++p)
              {
                for (int sub = 1; sub <= 4; ++sub)
                {
                  const double tp = sub == 4 ? pps[p] : pps[p - 1] + (pps[p] - pps[p - 1]) * sub / 4;
                  gp_Pnt2d     w  = sub == 4 ? uvs[p] : foot(nu.back(), c3->Value(tp));
                  if (sub == 4)
                    for (size_t c2 = 0; c2 < mp->second.corners.size(); ++c2)
                      if (mp->second.corners[c2] == p && mp->second.corner_uv[c2].first == i)
                      {
                        // (A corner on this face: its exact place, on the bound.)
                        w = mp->second.corner_uv[c2].second;
                        if (g->IsUPeriodic())
                          w.SetX(w.X() + std::round((nu.back().X() - w.X()) / g->UPeriod()) * g->UPeriod());
                        corners.push_back(nu.size());
                      }
                  nu.push_back(w);
                  np.push_back(tp);
                }
              }
              if (!c3.IsNull())
              {
                uvs = std::move(nu);
                pps = std::move(np);
              }
            }
            // Each piece interpolated, then joined knot to knot (C0 at the corners, the 3D curve's parameters kept).
            std::vector<size_t> ends = {0};
            ends.insert(ends.end(), corners.begin(), corners.end());
            ends.push_back(uvs.size() - 1);
            occ::handle<Geom2d_BSplineCurve> joined;
            for (size_t c = 0; c + 1 < ends.size(); ++c)
            {
              const int                          np2 = (int)(ends[c + 1] - ends[c] + 1);
              occ::handle<TColgp_HArray1OfPnt2d> huv = new TColgp_HArray1OfPnt2d(1, np2);
              occ::handle<TColStd_HArray1OfReal> hpp = new TColStd_HArray1OfReal(1, np2);
              for (int p = 0; p < np2; ++p)
              {
                huv->SetValue(p + 1, uvs[ends[c] + (size_t)p]);
                hpp->SetValue(p + 1, pps[ends[c] + (size_t)p]);
              }
              Geom2dAPI_Interpolate fit2(huv, hpp, false, 1e-12);
              fit2.Perform();
              if (!fit2.IsDone())
                return no("a marched edge's curve on its face failed");
              occ::handle<Geom2d_BSplineCurve> piece = fit2.Curve();
              if (piece->Degree() < 3)
                piece->IncreaseDegree(3);
              if (joined.IsNull())
              {
                joined = piece;
                continue;
              }
              // (Poles end to end, the shared one once; knots likewise, the joint's multiplicity the degree.)
              const int                    n1 = joined->NbPoles(), n2 = piece->NbPoles(), k1 = joined->NbKnots(), k2 = piece->NbKnots();
              NCollection_Array1<gp_Pnt2d> poles(1, n1 + n2 - 1);
              NCollection_Array1<double>   knots(1, k1 + k2 - 1);
              NCollection_Array1<int>      mults(1, k1 + k2 - 1);
              for (int p = 1; p <= n1; ++p)
                poles(p) = joined->Pole(p);
              for (int p = 2; p <= n2; ++p)
                poles(n1 + p - 1) = piece->Pole(p);
              for (int p = 1; p <= k1; ++p)
                knots(p) = joined->Knot(p), mults(p) = joined->Multiplicity(p);
              mults(k1) = 3;
              for (int p = 2; p <= k2; ++p)
                knots(k1 + p - 1) = piece->Knot(p), mults(k1 + p - 1) = piece->Multiplicity(p);
              joined = new Geom2d_BSplineCurve(poles, knots, mults, 3);
            }
            occ::handle<Geom2d_Curve> c2(joined);
            double                    o0, o1;
            if (const occ::handle<Geom2d_Curve> co = BRep_Tool::CurveOnSurface(TopoDS::Edge(edges(k).Oriented(TopAbs_FORWARD)), ff, o0, o1); !co.IsNull() && g->IsUPeriodic())
            {
              const double du = std::round((co->Value(o0).X() - c2->Value(c2->FirstParameter()).X()) / g->UPeriod()) * g->UPeriod();
              if (du != 0)
                c2->Translate(gp_Vec2d(du, 0));
            }
            // (A curved seam: its two curves on the face, the original's two sides apart; 34128's chamfer, its offset's
            // seam on one side only before, its tolerance 1e11.)
            double r0, r1;
            occ::handle<Geom2d_Curve> cf, cr;
            if (seam[(size_t)k])
            {
              cf = BRep_Tool::CurveOnSurface(TopoDS::Edge(edges(k).Oriented(TopAbs_FORWARD)), ff, o0, o1);
              cr = BRep_Tool::CurveOnSurface(TopoDS::Edge(edges(k).Oriented(TopAbs_REVERSED)), ff, r0, r1);
            }
            if (!cf.IsNull() && !cr.IsNull())
            {
              const gp_Vec2d side(cf->Value(o0), cr->Value(o0));
              if (side.Magnitude() <= 1e-9)
                return no("a seam's two curves on its face at one place");
              // (The fitted curve to the FORWARD one's side, by whole sides.)
              const double turns = std::round(gp_Vec2d(c2->Value(c2->FirstParameter()), cf->Value(o0)).Dot(side) / side.SquareMagnitude());
              if (turns != 0)
                c2->Translate(side * turns);
              const occ::handle<Geom2d_Curve> c2r = occ::down_cast<Geom2d_Curve>(c2->Translated(side));
              bld.UpdateEdge(ex[(size_t)k], c2, c2r, of, 1e3 * tol);
            }
            else
              bld.UpdateEdge(ex[(size_t)k], c2, of, 1e3 * tol);
            bld.Range(ex[(size_t)k], of, pr.front(), pr.back());
            // Its tolerance what the curves are apart between the points (an intersection's approximation).
            {
              double                        a0, a1, w = 0;
              const occ::handle<Geom_Curve> c3 = BRep_Tool::Curve(ex[(size_t)k], a0, a1);
              const int ns = 4 * (int)pr.size();
              for (int p = 0; p <= ns; ++p)
              {
                const double   sp = pr.front() + (pr.back() - pr.front()) * p / ns;
                const gp_Pnt2d u2 = c2->Value(sp);
                w                 = std::max(w, g->Value(u2.X(), u2.Y()).Distance(c3->Value(sp)));
              }
              if (1.5 * w > BRep_Tool::Tolerance(ex[(size_t)k]))
              {
                bld.UpdateEdge(ex[(size_t)k], 1.5 * w);
                for (TopExp_Explorer vx2(ex[(size_t)k], TopAbs_VERTEX); vx2.More(); vx2.Next())
                  bld.UpdateVertex(TopoDS::Vertex(vx2.Current()), std::max(BRep_Tool::Tolerance(TopoDS::Vertex(vx2.Current())), 1.5 * w));
              }
            }
            continue;
          }
          if (!quad::add_pcurve(ex[(size_t)k], of, TopoDS::Edge(edges(k).Oriented(TopAbs_FORWARD)), ff, seam[(size_t)k] != 0, 1e3 * tol))
            return no("an offset edge's curve on its face failed");
        }
        for (const SplitCorner& sp : splits)
        {
          if (sp.hinge != i && sp.wall != i)
            continue;
          if (!bridge_curve(sp, of, sf[(size_t)i].off, ex[(size_t)(sp.hinge == i ? sp.e1 : sp.w1)]))
            return no("a split corner's edge's curve on its face failed");
        }
      }
      const TopoDS_Face inner = TopoDS::Face(of.Oriented(outward ? f.Orientation() : TopAbs::Reverse(f.Orientation())));
      bld.Add(hollow ? void_shell : shell, inner);
      sources.Bind(inner, Source{f, (uint8_t)REL_GENERATED});
    }
    else
    {
      TopLoc_Location                 loc;
      const occ::handle<Geom_Surface> surf = BRep_Tool::Surface(ff, loc);
      bool                            closed = false;
      for (TopExp_Explorer x(ff, TopAbs_EDGE); x.More() && !closed; x.Next())
        closed = seam[(size_t)edges.FindIndex(x.Current())] != 0;
      for (TopExp_Explorer x(ff, TopAbs_EDGE); x.More() && closed; x.Next())
        if (rr[(size_t)edges.FindIndex(x.Current())])
          return no("a closed removed face next to another");
      if (closed)
      {
        // A closed removed face (a hole's wall): its wire is circle, seam, circle, seam; one band per circle, between
        // it and its offset, closed by its own piece of the seam (the circle's corner to its offset's, along the
        // seam's line and the seam's way). Outward, the offset lies past the face: the circle the other way round.
        TopoDS_Wire w0;
        int         nw = 0;
        for (TopExp_Explorer x(ff, TopAbs_WIRE); x.More(); x.Next(), ++nw)
          w0 = TopoDS::Wire(x.Current());
        std::vector<TopoDS_Edge> seq;
        for (BRepTools_WireExplorer x(w0, ff); x.More(); x.Next())
          seq.push_back(x.Current());
        if (nw != 1 || seq.size() != 4)
          return no("a closed removed face not between two circles");
        for (size_t p = 0; p < 4; ++p)
        {
          const int k = edges.FindIndex(seq[p]);
          if (seam[(size_t)k])
            continue;
          const TopoDS_Edge& sn = seq[(p + 1) % 4]; // the seam as it follows the circle
          const int          ks = edges.FindIndex(sn);
          if (!seam[(size_t)ks] || ex[(size_t)k].IsNull() || !BRep_Tool::IsClosed(seq[p]))
            return no("a closed removed face not between two circles");
          // The circle's corner and its offset's. The seam's two curves on the face sit at two u (its two uses); the
          // band's piece goes up from the circle on the curve at the u where the circle ends: with that use's
          // orientation, run so that this use starts at the circle.
          const TopoDS_Edge    circle = TopoDS::Edge(outward ? seq[p].Reversed() : TopoDS_Shape(seq[p]));
          const TopoDS_Vertex  vc = TopExp::FirstVertex(seq[p]);
          const int            iv = verts.FindIndex(vc);
          const TopoDS_Vertex& vo = vx[(size_t)find(iv)];
          const gp_Pnt         pc = BRep_Tool::Pnt(vc), po = BRep_Tool::Pnt(vo);
          if (pc.Distance(po) <= 10 * tol)
            return no("a band's seam vanishes");
          auto uv_on = [&](const TopoDS_Edge& e, const TopoDS_Face& face, bool start) {
            double                          c0, c1;
            const occ::handle<Geom2d_Curve> pcv = BRep_Tool::CurveOnSurface(e, face, c0, c1);
            const bool                      rev = e.Orientation() == TopAbs_REVERSED;
            return pcv.IsNull() ? gp_Pnt2d(1e300, 1e300) : pcv->Value((start != rev) ? c0 : c1);
          };
          const gp_Pnt2d end = uv_on(circle, ff, false);
          const TopoDS_Edge so = TopoDS::Edge(edges(ks).Oriented(TopAbs_FORWARD));
          const double uF = uv_on(so, ff, true).X(), uR = uv_on(TopoDS::Edge(so.Reversed()), ff, true).X();
          const TopAbs_Orientation way = std::abs(end.X() - uF) <= std::abs(end.X() - uR) ? TopAbs_FORWARD : TopAbs_REVERSED;
          // FORWARD use going up: the piece runs circle → offset; REVERSED use going up: offset → circle.
          const gp_Pnt  a = way == TopAbs_FORWARD ? pc : po, b = way == TopAbs_FORWARD ? po : pc;
          BRepBuilderAPI_MakeEdge mk(new Geom_Line(a, gp_Dir(gp_Vec(a, b))), way == TopAbs_FORWARD ? vc : vo, way == TopAbs_FORWARD ? vo : vc, 0.0, a.Distance(b));
          if (!mk.IsDone())
            return no("a band's seam failed");
          const TopoDS_Edge piece = mk.Edge();
          TopoDS_Face       rim;
          if (longer[(size_t)i])
            bld.MakeFace(rim, sf[(size_t)i].base, BRep_Tool::Tolerance(ff));
          else
            bld.MakeFace(rim, surf, loc, BRep_Tool::Tolerance(ff));
          const TopoDS_Edge own = longer[(size_t)i] ? pieces.at(k)[1] : TopoDS_Edge();
          if (!own.IsNull() && !piece_curve(k, own, ff, rim))
            return no("a longer band's circle without its curve");
          // (The piece's two curves: its FORWARD use on the seam's FORWARD curve's u, REVERSED on the other.)
          if (!quad::add_pcurve(ex[(size_t)k], rim, TopoDS::Edge(edges(k).Oriented(TopAbs_FORWARD)), ff, false, 1e3 * tol) ||
              !quad::add_pcurve(piece, rim, so, ff, true, 1e3 * tol))
            return no("a band's edge curves failed");
          TopoDS_Wire bw;
          bld.MakeWire(bw);
          // circle, the seam piece up, the offset circle back, the seam piece down.
          bld.Add(bw, own.IsNull() ? circle : TopoDS::Edge(own.Oriented(circle.Orientation())));
          bld.Add(bw, piece.Oriented(way));
          bld.Add(bw, ex[(size_t)k].Oriented(TopAbs::Reverse(circle.Orientation())));
          bld.Add(bw, piece.Oriented(TopAbs::Reverse(way)));
          bw.Closed(true);
          bld.Add(rim, bw);
          BRepLib::SameParameter(piece, 1e3 * tol);
          const TopoDS_Face band = TopoDS::Face(rim.Oriented(f.Orientation()));
          bld.Add(shell, band);
          h->AddModified(f, band);
        }
        continue;
      }
      for (TopoDS_Iterator w(ff, false); w.More(); w.Next())
      {
        std::vector<TopoDS_Edge> seq;
        for (BRepTools_WireExplorer x(TopoDS::Wire(w.Value()), ff); x.More(); x.Next())
          seq.push_back(x.Current());
        if (std::any_of(seq.begin(), seq.end(), [&](const TopoDS_Edge& x) { return rr[(size_t)edges.FindIndex(x)] != 0; }))
        {
          // Edges with other removed faces: the rim runs on along each such edge's pieces, round the offsets and back,
          // one loop (or more: an L where three faces are removed, two strips where opposite ones are) of the wire's
          // other edges, its offsets' reversed and the pieces.
          if (std::any_of(seq.begin(), seq.end(), [&](const TopoDS_Edge& x) { const int k = edges.FindIndex(x); return rimt[(size_t)k] || gone[(size_t)k] || seam[(size_t)k]; })
              || seq.size() != (size_t)w.Value().NbChildren())
            return no("a rim beside another removed face along a line of tangency");
          std::vector<TopoDS_Edge> pool;
          for (TopoDS_Iterator x(w.Value()); x.More(); x.Next())
          {
            const int k = edges.FindIndex(x.Value());
            if (!rr[(size_t)k])
            {
              pool.push_back(TopoDS::Edge(x.Value()));
              continue;
            }
            for (const TopoDS_Edge& pe : rr_pieces.at(k))
              if (!pe.IsNull())
                pool.push_back(TopoDS::Edge(x.Value().Orientation() == TopAbs_REVERSED ? pe.Reversed() : TopoDS_Shape(pe)));
          }
          const TopoDS_Shape inner = offset_wire(w.Value()).Oriented(TopAbs::Reverse(w.Value().Orientation()));
          for (TopoDS_Iterator x(inner); x.More(); x.Next())
            pool.push_back(TopoDS::Edge(x.Value()));
          if (!ok_wires)
            return no("a rim's offset edge missing");
          std::vector<char> used(pool.size());
          for (size_t s0 = 0; s0 < pool.size(); ++s0)
          {
            if (used[s0])
              continue;
            TopoDS_Wire lw;
            bld.MakeWire(lw);
            const TopoDS_Vertex start = TopExp::FirstVertex(pool[s0], true);
            for (size_t at = s0;;)
            {
              used[at] = 1;
              bld.Add(lw, pool[at]);
              const TopoDS_Vertex end = TopExp::LastVertex(pool[at], true);
              if (end.IsSame(start))
                break;
              size_t nx = pool.size();
              for (size_t q = 0; q < pool.size(); ++q)
                if (!used[q] && TopExp::FirstVertex(pool[q], true).IsSame(end))
                {
                  if (nx != pool.size())
                    return no("a rim's loop beside another removed face forks");
                  nx = q;
                }
              if (nx == pool.size())
                return no("a rim's loop beside another removed face doesn't close");
              at = nx;
            }
            lw.Closed(true);
            TopoDS_Face rim;
            bld.MakeFace(rim, surf, loc, BRep_Tool::Tolerance(ff));
            // (Outward the wall's end lies round the face, not in it.)
            bld.Add(rim, outward ? lw.Reversed() : TopoDS_Shape(lw));
            // (The offset edges' curves on the removed face's own surface, once for all its loops; a piece has its own.)
            if (sf[(size_t)i].kind != GeomAbs_Plane && s0 == 0)
            {
              for (const TopoDS_Edge& x : seq)
              {
                const int k = edges.FindIndex(x);
                if (!rr[(size_t)k] && !quad::add_pcurve(ex[(size_t)k], rim, TopoDS::Edge(edges(k).Oriented(TopAbs_FORWARD)), ff, false, 1e3 * tol))
                  return no("an offset edge's curve on a removed face failed");
              }
              for (const SplitCorner& sp : splits)
                if (!sp.rim && sp.wall == i && !bridge_curve(sp, rim, BRep_Tool::Surface(ff), ex[(size_t)sp.w1]))
                  return no("a split corner's edge's curve on a removed face failed");
            }
            const TopoDS_Face r = TopoDS::Face(rim.Oriented(f.Orientation()));
            bld.Add(shell, r);
            h->AddModified(f, r);
            if (sf[(size_t)i].kind == GeomAbs_Plane)
              loop_rims.push_back(r);
          }
          continue;
        }
        if (std::any_of(seq.begin(), seq.end(), [&](const TopoDS_Edge& x) { return rimt[(size_t)edges.FindIndex(x)] != 0; }))
        {
          // Lines of tangency on it: the walls there end in flat rims, and what is left of it is a skin at each run of
          // its other edges between them (live 1752, 2045: a corner round's skins in the floor and the top).
          if (w.Value().Orientation() != TopAbs_FORWARD || seq.size() != (size_t)w.Value().NbChildren())
            return no("a flat rim's face not one forward wire");
          const size_t n = seq.size();
          size_t       s0 = 0;
          while (s0 < n && !rimt[(size_t)edges.FindIndex(seq[s0])])
            ++s0;
          // From a line of tangency: the runs after each.
          for (size_t q = 0; q < n; ++q)
          {
            const size_t at = (s0 + q) % n, nx = (at + 1) % n;
            const int    lk = edges.FindIndex(seq[at]);
            if (!rimt[(size_t)lk])
              continue;
            if (rimt[(size_t)edges.FindIndex(seq[nx])])
            {
              // (Two rims ending at their shared vertex: no skin between them.)
              const int sv = vsplit[(size_t)verts.FindIndex(TopExp::LastVertex(seq[at], true))];
              if (sv < 0 || !splits[(size_t)sv].at_vertex)
                return no("two lines of tangency meet");
              continue;
            }
            std::vector<TopoDS_Edge> run;
            size_t                   end = nx;
            while (!rimt[(size_t)edges.FindIndex(seq[end])])
            {
              run.push_back(seq[end]);
              end = (end + 1) % n;
            }
            const int    nk = edges.FindIndex(seq[end]);
            const auto&  pp = pieces.at(lk);
            const auto&  pn = pieces.at(nk);
            const TopoDS_Vertex vs = TopExp::FirstVertex(run.front(), true), ve = TopExp::LastVertex(run.back(), true);
            // A line's piece at vertex v: the first (the line's start) or the last, and whether it leaves v.
            auto end_piece = [&](const std::array<TopoDS_Edge, 3>& p3, const TopoDS_Vertex& v, bool leaving) {
              const TopoDS_Edge& pe = !p3[0].IsNull() && TopExp::FirstVertex(p3[0]).IsSame(v) ? p3[0] : p3[2];
              if (pe.IsNull())
                return TopoDS_Edge();
              const bool         starts = TopExp::FirstVertex(pe).IsSame(v);
              return TopoDS::Edge(pe.Oriented(starts == leaving ? TopAbs_FORWARD : TopAbs_REVERSED));
            };
            TopoDS_Face skin;
            bld.MakeFace(skin, surf, loc, BRep_Tool::Tolerance(ff));
            TopoDS_Wire sw;
            bld.MakeWire(sw);
            for (const TopoDS_Edge& x : run)
              bld.Add(sw, x);
            const TopoDS_Edge out_piece = end_piece(pn, ve, true), in_piece = end_piece(pp, vs, false);
            if (out_piece.IsNull() || in_piece.IsNull())
              return no("a skin's end at two rims' vertex");
            bld.Add(sw, out_piece);
            for (auto r = run.rbegin(); r != run.rend(); ++r)
            {
              const int k = edges.FindIndex(*r);
              if (ex[(size_t)k].IsNull())
                return no("a skin's edge without its offset");
              bld.Add(sw, ex[(size_t)k].Oriented(flip[(size_t)k] ? r->Orientation() : TopAbs::Reverse(r->Orientation())));
              if (sf[(size_t)i].kind != GeomAbs_Plane && !quad::add_pcurve(ex[(size_t)k], skin, TopoDS::Edge(edges(k).Oriented(TopAbs_FORWARD)), ff, false, 1e3 * tol))
                return no("an offset edge's curve on a skin failed");
            }
            bld.Add(sw, in_piece);
            sw.Closed(true);
            bld.Add(skin, sw);
            if (!piece_curve(nk, out_piece, ff, skin) || !piece_curve(lk, in_piece, ff, skin))
              return no("a skin's piece without its curve");
            const TopoDS_Face sk = TopoDS::Face(skin.Oriented(f.Orientation()));
            bld.Add(shell, sk);
            h->AddModified(f, sk);
          }
          // The flat rims: on the plane through each line square to its wall, between the line's middle piece, its
          // ends' bridges and the line's offset; facing away from the wall (towards the removed face).
          for (const TopoDS_Edge& x : seq)
          {
            const int k = edges.FindIndex(x);
            if (!rimt[(size_t)k])
              continue;
            const TopoDS_Edge e = TopoDS::Edge(edges(k).Oriented(TopAbs_FORWARD));
            TopoDS_Vertex     a, b;
            TopExp::Vertices(e, a, b);
            const SplitCorner& sa = splits[(size_t)vsplit[(size_t)verts.FindIndex(a)]];
            const SplitCorner& sb = splits[(size_t)vsplit[(size_t)verts.FindIndex(b)]];
            const int          wf = kept[(size_t)efi[(size_t)k][0]] ? efi[(size_t)k][0] : efi[(size_t)k][1];
            BRepAdaptor_Curve  c(e);
            const gp_Pnt       m = c.Value(0.5 * (c.FirstParameter() + c.LastParameter()));
            gp_Vec             d = c.DN(0.5 * (c.FirstParameter() + c.LastParameter()), 1);
            const gp_Vec       nw(normal_at(TopoDS::Face(faces(wf)), m));
            gp_Vec             out = nw.Crossed(d);
            if (out.Magnitude() < 1e-12)
              return no("a flat rim's plane undefined");
            out.Normalize();
            // (Towards the removed face: a point of it inside, off the line.)
            {
              BRepAdaptor_Surface rs(ff);
              const gp_Pnt        q = rs.Value(0.5 * (rs.FirstUParameter() + rs.LastUParameter()), 0.5 * (rs.FirstVParameter() + rs.LastVParameter()));
              if (gp_Vec(m, q).Dot(out) < 0)
                out.Reverse();
            }
            const gp_Pnt na = BRep_Tool::Pnt(sa.vb), nb = BRep_Tool::Pnt(sb.vb), ca = gp_Pnt(pts[(size_t)sa.v]), cb = gp_Pnt(pts[(size_t)sb.v]);
            const gp_XYZ loop[4] = {na.XYZ(), nb.XYZ(), cb.XYZ(), ca.XYZ()};
            gp_XYZ       newell(0, 0, 0);
            for (int j = 0; j < 4; ++j)
              newell += loop[j].Crossed(loop[(j + 1) % 4]);
            TopoDS_Wire fw;
            bld.MakeWire(fw);
            bld.Add(fw, pieces.at(k)[1]);                                // na -> nb
            bld.Add(fw, TopoDS::Edge(sb.bridge.Reversed()));            // nb -> cb
            bld.Add(fw, TopoDS::Edge(ex[(size_t)k].Reversed()));        // cb -> ca
            bld.Add(fw, sa.bridge);                                      // ca -> na
            fw.Closed(true);
            if (newell.Dot(out.XYZ()) < 0)
              fw.Reverse();
            TopoDS_Face flat;
            bld.MakeFace(flat, new Geom_Plane(gp_Pln(m, gp_Dir(out))), 1e3 * tol);
            bld.Add(flat, fw);
            const TopoDS_Face fl = TopoDS::Face(flat.Oriented(old_shell.Orientation() == TopAbs_REVERSED ? TopAbs_REVERSED : TopAbs_FORWARD));
            bld.Add(shell, fl);
            h->AddModified(f, fl);
          }
          continue;
        }
        TopoDS_Face rim;
        bld.MakeFace(rim, surf, loc, BRep_Tool::Tolerance(ff));
        // (Outward the offset is the rim's outside, the part's edges its inside.)
        bld.Add(rim, outward ? w.Value().Reversed() : w.Value());
        bld.Add(rim, offset_wire(w.Value()).Oriented(outward ? w.Value().Orientation() : TopAbs::Reverse(w.Value().Orientation())));
        if (sf[(size_t)i].kind != GeomAbs_Plane)
          for (TopoDS_Iterator x(w.Value(), false); x.More(); x.Next())
          {
            // The offset edges on the removed face's own surface (its edges have their curves there already).
            const int k = edges.FindIndex(x.Value());
            if (gone[(size_t)k])
              continue;
            if (!quad::add_pcurve(ex[(size_t)k], rim, TopoDS::Edge(edges(k).Oriented(TopAbs_FORWARD)), ff, false, 1e3 * tol))
              return no("an offset edge's curve on a removed face failed");
          }
        // (A removed wall's split corners: their edges on it too.)
        if (sf[(size_t)i].kind != GeomAbs_Plane)
          for (const SplitCorner& sp : splits)
            if (!sp.rim && sp.wall == i && !bridge_curve(sp, rim, BRep_Tool::Surface(ff), ex[(size_t)sp.w1]))
              return no("a split corner's edge's curve on a removed face failed");
        const TopoDS_Face r = TopoDS::Face(rim.Oriented(f.Orientation()));
        bld.Add(shell, r);
        h->AddModified(f, r);
        if (sf[(size_t)i].kind == GeomAbs_Plane)
          plane_rims.push_back(r);
      }
    }
  }
  lap("faces");
  for (int i = 1; i <= ne; ++i)
    if (!ex[(size_t)i].IsNull() && !degen[(size_t)i])
      BRepLib::SameParameter(ex[(size_t)i], 1e3 * tol);
  lap("same parameter");
  if (!ok_wires)
    return no("an edge without its offset");
  // Offsets that change the part's topology (c2-rings-loft's Shell 1: a crease's offset and its sides' leave through
  // the removed band where the ring is thinner than the wall; a narrow strip's offset vanishes between its
  // neighbours'): a face's offset edges cross on it. Each crossing is a point on three offsets (or removed faces); the
  // edges through it are split there, the pieces nearer the part's kept faces than the wall (or outside the part)
  // dropped, two faces whose offsets now meet joined by a new edge between their two such points, and the faces' loops
  // made again from what is left. False where it can't (the shell as it was).
  auto repair = [&](const TopoDS_Shell& in, TopoDS_Shell& fixed, HHist& h2) -> bool {
    auto fail = [&](const char* why) {
      if (dbg)
        std::fprintf(stderr, "quadrics: repair: %s\n", why);
      return false;
    };
    auto r_lap = std::chrono::steady_clock::now();
    auto rlap  = [&](const char* what) {
      if (!dbg)
        return;
      const auto now = std::chrono::steady_clock::now();
      std::fprintf(stderr, "quadrics: repair: %s %.0f ms\n", what, std::chrono::duration<double, std::milli>(now - r_lap).count());
      r_lap = now;
    };

    // Each shell face's owner: the part's face whose offset it lies on, or the removed face whose surface (0: a kept
    // face of the part, a flat rim).
    NCollection_DataMap<TopoDS_Shape, int, TopTools_ShapeMapHasher> owner;
    std::vector<std::vector<TopoDS_Face>>                           of_owner(nf + 1);
    for (TopoDS_Iterator it(in, false); it.More(); it.Next())
    {
      const TopoDS_Face& F = TopoDS::Face(it.Value());
      int                o = 0;
      if (const Source* s = sources.Seek(F))
        o = faces.FindIndex(s->face);
      else
        for (int i = 1; i <= nf && o == 0; ++i)
          if (!kept[(size_t)i] && BRep_Tool::Surface(F) == BRep_Tool::Surface(TopoDS::Face(faces(i))))
            o = i;
      // (Or on a removed face's plane: a flat rim's end made on its own plane, c2 shell-hang Shell 3's Part 2.)
      if (o == 0 && faces.FindIndex(F) == 0)
        if (BRepAdaptor_Surface s(F, false); s.GetType() == GeomAbs_Plane)
        {
          const gp_Pln pl = s.Plane();
          for (int i = 1; i <= nf && o == 0; ++i)
            if (!kept[(size_t)i] && sf[(size_t)i].kind == GeomAbs_Plane && pl.Axis().Direction().XYZ().Crossed(sf[(size_t)i].n).Modulus() < 1e-9
                && std::abs(sf[(size_t)i].n.Dot(pl.Location().XYZ()) - sf[(size_t)i].c) <= 1e-6 * size)
              o = i;
        }
      owner.Bind(F, o);
      if (o > 0)
        of_owner[(size_t)o].push_back(F);
    }
    ShapeAncMap ef2;
    TopExp::MapShapesAndUniqueAncestors(in, TopAbs_EDGE, TopAbs_FACE, ef2);
    std::set<std::pair<int, int>> adj, smooth; // faces next to each other in the part; those nearly tangent there
    for (int k = 1; k <= ne; ++k)
    {
      const std::pair<int, int> pr2{std::min(efi[(size_t)k][0], efi[(size_t)k][1]), std::max(efi[(size_t)k][0], efi[(size_t)k][1])};
      adj.insert(pr2);
      if (slack[(size_t)k] > 0 || tangent[(size_t)k])
        smooth.insert(pr2);
    }
    auto other_face = [&](const TopoDS_Shape& e, const TopoDS_Shape& F) -> TopoDS_Shape {
      const int k = ef2.FindIndex(e);
      if (k == 0 || ef2(k).Extent() != 2)
        return TopoDS_Shape();
      return ef2(k).First().IsSame(F) ? ef2(k).Last() : ef2(k).First();
    };
    // A face's offset's value at a point, where it means something: a free-form face's foot square below the point
    // (not held at the end of the surface it runs on as: 1e300).
    // (On the surfaces `S`: the wall's, or a trace's own copies of them.)
    auto value_in = [&](const std::vector<quad::Surf>& S, int j, const gp_XYZ& p) {
      gp_XYZ g;
      return quad::eval_grad_near(S[(size_t)j], p, g, size);
    };
    auto value = [&](int j, const gp_XYZ& p) { return value_in(sf, j, p); };
    // (Without the global projection: 1e300 where the last foot and a local search from it find none.)
    auto quick_value_in = [&](const std::vector<quad::Surf>& S, int j, const gp_XYZ& p) {
      gp_XYZ g;
      return quad::eval_grad_near(S[(size_t)j], p, g, size, false);
    };
    // The crossings: points on three surfaces.
    struct Triple
    {
      gp_XYZ        p;
      int           f[3];
      TopoDS_Vertex v;
      bool          old  = false; // (a corner of the wall already: its edges there all made)
      int           gone = 0;     // (and that one's: the face whose offset the new edge came past, its edges there off)
    };
    std::vector<Triple> tps;
    auto has = [](const Triple& t, int a) { return t.f[0] == a || t.f[1] == a || t.f[2] == a; };
    // (A removed face's pieces of the wall's end, as one: their edges cross each other's, c2 shell-hang Shell 3's Part 2,
    // a groove slope's offset strip on the removed floor through the rings round two holes.)
    // (Not where some face the other way: a lip past a face it meets concavely, split_looped_rim's.)
    auto as_one = [&](int o) {
      if (o <= 0 || kept[(size_t)o] || of_owner[(size_t)o].size() < 2)
        return false;
      const std::vector<TopoDS_Face>& g = of_owner[(size_t)o];
      return std::all_of(g.begin(), g.end(), [&](const TopoDS_Face& f) { return f.Orientation() == g[0].Orientation(); });
    };
    std::set<int> seen_one;
    for (TopoDS_Iterator it(in, false); it.More(); it.Next())
    {
      const TopoDS_Face F = TopoDS::Face(it.Value().Oriented(TopAbs_FORWARD));
      const int         a = owner.Find(F);
      if (a == 0)
        continue;
      std::vector<TopoDS_Face> grp{F};
      if (as_one(a))
      {
        if (!seen_one.insert(a).second)
          continue;
        grp.clear();
        for (const TopoDS_Face& g : of_owner[(size_t)a])
          grp.push_back(TopoDS::Face(g.Oriented(TopAbs_FORWARD)));
      }
      std::vector<TopoDS_Edge> es;
      std::vector<TopoDS_Face> efs; // (each one's face)
      for (const TopoDS_Face& g : grp)
        for (TopExp_Explorer x(g, TopAbs_EDGE); x.More(); x.Next())
          es.push_back(TopoDS::Edge(x.Current())), efs.push_back(g);
      const occ::handle<Geom_Surface> S = BRep_Tool::Surface(F);
      for (size_t i = 0; i < es.size(); ++i)
        for (size_t j = i + 1; j < es.size(); ++j)
        {
          if (es[i].IsSame(es[j]) || BRep_Tool::Degenerated(es[i]) || BRep_Tool::Degenerated(es[j]))
            continue;
          double                          a0, a1, b0, b1;
          const occ::handle<Geom2d_Curve> ci = BRep_Tool::CurveOnSurface(es[i], efs[i], a0, a1);
          const occ::handle<Geom2d_Curve> cj = BRep_Tool::CurveOnSurface(es[j], efs[j], b0, b1);
          if (ci.IsNull() || cj.IsNull())
            return fail("an edge without its curve on its face");
          if (!ci->IsPeriodic())
            a0 = std::max(a0, ci->FirstParameter()), a1 = std::min(a1, ci->LastParameter());
          if (!cj->IsPeriodic())
            b0 = std::max(b0, cj->FirstParameter()), b1 = std::min(b1, cj->LastParameter());
          if (!(a1 > a0) || !(b1 > b0))
            continue;
          Geom2dAPI_InterCurveCurve ic(new Geom2d_TrimmedCurve(ci, a0, a1), new Geom2d_TrimmedCurve(cj, b0, b1), 1e-9);
          for (int k = 1; k <= ic.NbPoints(); ++k)
          {
            const gp_Pnt2d uv = ic.Point(k);
            const gp_Pnt   P  = S->Value(uv.X(), uv.Y());
            // (Not at either's end: edges meeting at a corner; near their common corner (a twentieth of the wall), two
            // edges meeting there at a narrow angle.)
            bool at_end = false;
            for (const TopoDS_Edge& e : {es[i], es[j]})
              for (TopExp_Explorer vx2(e, TopAbs_VERTEX); vx2.More(); vx2.Next())
              {
                const TopoDS_Vertex& V      = TopoDS::Vertex(vx2.Current());
                bool                 common = false;
                for (TopExp_Explorer vx3(e.IsSame(es[i]) ? es[j] : es[i], TopAbs_VERTEX); vx3.More(); vx3.Next())
                  common = common || vx3.Current().IsSame(V);
                at_end = at_end || P.Distance(BRep_Tool::Pnt(V)) <= std::max(common ? 0.05 * thickness : 10 * BRep_Tool::Tolerance(V), 1e-6 * size);
              }
            if (at_end)
              continue;
            // (A seam bounds the face's parameters: no crossing.)
            if (BRep_Tool::IsClosed(es[i], efs[i]) || BRep_Tool::IsClosed(es[j], efs[j]))
              continue;
            const TopoDS_Shape gi = other_face(es[i], efs[i]), gj = other_face(es[j], efs[j]);
            if (gi.IsNull() || gj.IsNull())
              return fail("a crossing edge not between two faces");
            const int b = owner.Find(gi), c = owner.Find(gj);
            if (b == 0 || c == 0)
            {
              // (A flat rim's edge along the part's face: the rim's own corner there, no offset crossing.)
              if (sources.Seek(efs[i]) == nullptr && sources.Seek(efs[j]) == nullptr)
                continue;
              return fail("a crossing by an edge on a face of the part");
            }
            // (Two edges to the same face lie on one curve: where they touch is no crossing.)
            if (b == c)
              continue;
            if (b == a || c == a)
              return fail("a crossing of two edges with the same faces");
            Triple t{P.XYZ(), {a, b, c}, TopoDS_Vertex()};
            std::sort(t.f, t.f + 3);
            const quad::Surf* s3[3] = {&sf[(size_t)t.f[0]], &sf[(size_t)t.f[1]], &sf[(size_t)t.f[2]]};
            for (const quad::Surf* q : s3)
              q->has_hint = false;
            gp_XYZ y = t.p;
            if (!quad::solve3_grad(s3, y, size) || (y - t.p).Modulus() > 1e-2 * thickness)
            {
              // (Newton off to another root: the crossing itself where it lies on all three.)
              double r = 0;
              for (int k = 0; k < 3; ++k)
                r = std::max(r, std::abs(value(t.f[k], t.p)));
              // (Not on all three: two edges running close by each other near their corner, no crossing.)
              if (r > 1e-3 * thickness)
                continue;
              y = t.p;
            }
            t.p = y;
            // (A corner of the face's found a little off it: no crossing.)
            bool corner = false;
            for (const TopoDS_Face& g : grp)
              for (TopExp_Explorer vx2(g, TopAbs_VERTEX); vx2.More() && !corner; vx2.Next())
              {
                const TopoDS_Vertex& V = TopoDS::Vertex(vx2.Current());
                corner                 = (BRep_Tool::Pnt(V).XYZ() - y).Modulus() <= std::max(10 * BRep_Tool::Tolerance(V), 1e-6 * size);
              }
            if (corner)
              continue;
            bool known = false;
            for (const Triple& u : tps)
              known = known || (std::equal(u.f, u.f + 3, t.f) && (u.p - t.p).Modulus() <= 1e-6 * size);
            if (!known)
              tps.push_back(t);
          }
        }
    }
    if (tps.empty())
      return fail("no crossing found");
    if (dbg)
      for (const Triple& t : tps)
        std::fprintf(stderr, "quadrics: repair: faces %d %d %d meet at %.4f %.4f %.4f\n", t.f[0], t.f[1], t.f[2], t.p.X() * 1e3, t.p.Y() * 1e3, t.p.Z() * 1e3);
    rlap("crossings");
    for (Triple& t : tps)
    {
      t.v = BRepBuilderAPI_MakeVertex(gp_Pnt(t.p));
      bld.UpdateVertex(t.v, 1e3 * tol);
    }
    // Whether a point of a new edge lies on the wall's inside: in the part, no nearer its kept faces than the wall.
    std::vector<Bnd_Box> kb(nf + 1), kb_all(nf + 1);
    for (int j = 1; j <= nf; ++j)
    {
      BRepBndLib::Add(faces(j), kb_all[(size_t)j], false);
      if (kept[(size_t)j])
        kb[(size_t)j] = kb_all[(size_t)j];
    }
    BRepClass3d_SolidClassifier inside(so);
    // The kept faces' meshes (a twentieth of the wall), each made when first asked.
    const double                                      kept_defl = 0.05 * thickness;
    std::vector<occ::handle<BRepExtrema_TriangleSet>> kept_mesh((size_t)nf + 1);
    std::unique_ptr<std::once_flag[]>                 kept_once(new std::once_flag[(size_t)nf + 1]);
    auto mesh_of = [&](int j) -> BRepExtrema_TriangleSet* {
      std::call_once(kept_once[(size_t)j], [&] {
        const TopoDS_Face copy = TopoDS::Face(BRepBuilderAPI_Copy(faces(j), false, false).Shape());
        BRepMesh_IncrementalMesh(copy, kept_defl, false, 0.5, false);
        kept_mesh[(size_t)j] = quad::triangle_set(copy);
      });
      return kept_mesh[(size_t)j].get();
    };
    auto on_wall_in = [&](const std::vector<quad::Surf>& S, BRepClass3d_SolidClassifier& in, const gp_Pnt& p, double eps) {
      // In the part: only across a removed face's surface can a point by the wall leave it (the classifier there).
      bool past_removed = false;
      for (int j = 1; j <= nf && !past_removed; ++j)
      {
        if (kept[(size_t)j])
          continue;
        Bnd_Box b = kb_all[(size_t)j];
        b.Enlarge(thickness);
        if (b.IsOut(p))
          continue;
        const double e = quick_value_in(S, j, p.XYZ());
        past_removed   = std::abs(e) > 1e299 || e * (faces(j).Orientation() == TopAbs_REVERSED ? -1 : 1) > -eps;
      }
      if (past_removed)
      {
        in.Perform(p, std::max(eps, 1e3 * tol));
        if (in.State() == TopAbs_OUT)
          return false;
      }
      // No nearer a kept face than the wall: exactly only where its surface is that near (a point on its offset or
      // a wall past it is no nearer the face than the wall).
      TopoDS_Vertex v;
      for (int j = 1; j <= nf; ++j)
      {
        if (!kept[(size_t)j])
          continue;
        Bnd_Box b = kb[(size_t)j];
        b.Enlarge(thickness);
        if (b.IsOut(p))
          continue;
        const double e = std::abs(quick_value_in(S, j, p.XYZ()));
        if (e <= eps || (e < 1e299 && e >= 2 * thickness - eps))
          continue;
        // (No nearer than the wall when no triangle comes within it and the mesh's error twice; nearer when one comes
        // within it less that.)
        if (BRepExtrema_TriangleSet* m = mesh_of(j); m != nullptr)
        {
          const BVH_Vec3d q(p.X(), p.Y(), p.Z());
          const double    wall = thickness - eps, beyond = wall + 2 * kept_defl, within = wall - 2 * kept_defl;
          if (!quad::mesh_within(*m, q, beyond * beyond))
            continue;
          if (within > 0 && quad::mesh_within(*m, q, within * within))
            return false;
        }
        if (v.IsNull())
          v = BRepBuilderAPI_MakeVertex(p);
        BRepExtrema_DistShapeShape d(v, faces(j));
        if (d.IsDone() && d.NbSolution() > 0 && d.Value() < thickness - eps)
          return false;
      }
      return true;
    };
    auto on_wall = [&](const gp_Pnt& p, double eps) { return on_wall_in(sf, inside, p, eps); };
    // (The kept faces' meshes made at once on all threads: one by one as first asked, they were a third of the
    // first split's checks, c2-rings-loft's Shell 1.)
    {
      std::vector<int> ks;
      for (int j = 1; j <= nf; ++j)
        if (kept[(size_t)j])
          ks.push_back(j);
      OSD_Parallel::For(0, static_cast<int>(ks.size()), [&](int k) { mesh_of(ks[(size_t)k]); });
    }
    // The edges split at the points on them, their pieces on the wall kept (an edge by no point: kept or dropped);
    // `ends`: the faces and the point of each kept piece's and new edge's ends.
    NCollection_DataMap<TopoDS_Shape, std::vector<TopoDS_Edge>, TopTools_ShapeMapHasher> pieces_of;
    ShapeIMap                                                                          touched; // faces to make again
    std::set<std::tuple<int, int, const void*>>                                        ends;
    struct Made
    {
      int         b, c;
      TopoDS_Edge e;
    };
    std::vector<Made> made;
    auto end_key = [](int b, int c, const TopoDS_Shape& v) { return std::tuple<int, int, const void*>{std::min(b, c), std::max(b, c), v.TShape().get()}; };
    std::map<std::tuple<const void*, double, double>, bool> wall_cache; // an edge's piece (by its range): on the wall
    // The way x's and y's offsets' intersection leaves the wall at a crossing: the side off it a fifth of a wall out, or
    // further where both are on it (offsets meeting at a grazing angle); false where neither or both stay.
    auto off_way_in = [&](const std::vector<quad::Surf>& S, BRepClass3d_SolidClassifier& in, const gp_XYZ& at, int x, int y, gp_XYZ& way) {
      const quad::Surf* p2[2] = {&S[(size_t)x], &S[(size_t)y]};
      gp_XYZ            gx, gy;
      if (std::abs(quad::eval_grad_near(*p2[0], at, gx, size)) > 1e299 || std::abs(quad::eval_grad_near(*p2[1], at, gy, size)) > 1e299)
        return false;
      gp_XYZ d = gx.Crossed(gy);
      if (d.Modulus() < 1e-9)
        return false;
      d.Normalize();
      for (double h = 0.2 * thickness; h <= 4 * thickness; h *= 2)
      {
        bool   on[2];
        gp_XYZ y2[2];
        for (int sd = 0; sd < 2; ++sd)
        {
          const gp_XYZ dd = sd ? d.Reversed() : d;
          quad::Surf   pl;
          pl.kind                 = GeomAbs_Plane;
          pl.n                    = dd;
          y2[sd]                  = at + dd * h;
          pl.c                    = dd.Dot(y2[sd]);
          const quad::Surf* s3[3] = {p2[0], p2[1], &pl};
          on[sd] = quad::solve3_damped(s3, y2[sd], size) && (y2[sd] - at).Modulus() < 2 * h && on_wall_in(S, in, gp_Pnt(y2[sd]), 1e-3 * thickness);
        }
        if (on[0] == on[1])
          continue;
        way = (on[0] ? y2[1] : y2[0]) - at;
        return way.Modulus() > 0;
      }
      return false;
    };
    auto off_way = [&](const gp_XYZ& at, int x, int y, gp_XYZ& way) { return off_way_in(sf, inside, at, x, y, way); };
    auto split_all = [&]() -> bool {
      pieces_of.Clear();
      touched.Clear();
      ends.clear();
      for (int k = 1; k <= ef2.Extent(); ++k)
      {
        const TopoDS_Edge E = TopoDS::Edge(ef2.FindKey(k).Oriented(TopAbs_FORWARD));
        if (ef2(k).Extent() != 2)
          continue;
        const TopoDS_Shape& F1 = ef2(k).First();
        const TopoDS_Shape& F2 = ef2(k).Last();
        const int           o1 = owner.Find(F1), o2 = owner.Find(F2);
        if (o1 == 0 || o2 == 0 || o1 == o2)
          continue;
        double                        c0, c1;
        const occ::handle<Geom_Curve> c3 = BRep_Tool::Curve(E, c0, c1);
        if (c3.IsNull())
          return fail("an edge without its curve");
        const double                                  et = BRep_Tool::Tolerance(E);
        std::vector<std::pair<double, TopoDS_Vertex>> cuts;
        for (const Triple& t : tps)
        {
          if (!has(t, o1) || !has(t, o2))
            continue;
          GeomAPI_ProjectPointOnCurve pr(gp_Pnt(t.p), c3, c0, c1);
          if (pr.NbPoints() == 0 || pr.LowerDistance() > std::max(10 * et, 1e-6 * size))
            continue;
          cuts.push_back({pr.LowerDistanceParameter(), t.v});
        }
        const double eps = std::max(1e-3 * thickness, 4 * et);
        // (Between two removed faces it runs through the wall's end, from the part's corner to the offset's.)
        if (cuts.empty() && !kept[(size_t)o1] && !kept[(size_t)o2])
          continue;
        if (cuts.empty())
        {
          const auto key = std::tuple<const void*, double, double>{E.TShape().get(), c0, c1};
          auto       hit = wall_cache.find(key);
          if (hit == wall_cache.end())
            hit = wall_cache.emplace(key, on_wall(c3->Value(0.5 * (c0 + c1)), eps)).first;
          if (hit->second)
            continue;
          pieces_of.Bind(E, {});
          touched.Add(F1);
          touched.Add(F2);
          continue;
        }
        std::sort(cuts.begin(), cuts.end(), [](const auto& x, const auto& y) { return x.first < y.first; });
        TopoDS_Vertex v0, v1;
        TopExp::Vertices(E, v0, v1);
        std::vector<std::pair<double, TopoDS_Vertex>> at = {{c0, v0}};
        at.insert(at.end(), cuts.begin(), cuts.end());
        at.push_back({c1, v1});
        std::vector<TopoDS_Edge> kept_pieces;
        for (size_t p = 0; p + 1 < at.size(); ++p)
        {
          if (at[p + 1].first - at[p].first <= 1e-12 * (std::abs(c1 - c0) + 1))
            continue;
          // (On the face a new edge came past at a corner of the wall, from that corner: off the wall.)
          if (std::any_of(tps.begin(), tps.end(), [&](const Triple& t) { return t.old && (t.gone == o1 || t.gone == o2) && (at[p].second.IsSame(t.v) || at[p + 1].second.IsSame(t.v)); }))
            continue;
          {
            const auto key = std::tuple<const void*, double, double>{E.TShape().get(), at[p].first, at[p + 1].first};
            auto       hit = wall_cache.find(key);
            if (hit == wall_cache.end())
              hit = wall_cache.emplace(key, on_wall(c3->Value(0.5 * (at[p].first + at[p + 1].first)), eps)).first;
            if (!hit->second)
              continue;
          }
          // (On the wall but between two crossings with one third face, leaving both the way its curve leaves the wall
          // there: that face's strip gone between them, the piece on the face beyond, its offset meeting the other there.)
          {
            const Triple* t0 = nullptr;
            const Triple* t1 = nullptr;
            for (const Triple& t : tps)
            {
              if (at[p].second.IsSame(t.v))
                t0 = &t;
              if (at[p + 1].second.IsSame(t.v))
                t1 = &t;
            }
            auto third = [&](const Triple& t) {
              for (const int f : t.f)
                if (f != o1 && f != o2)
                  return f;
              return -1;
            };
            if (t0 != nullptr && t1 != nullptr && t0 != t1 && third(*t0) == third(*t1))
            {
              gp_Pnt  q0, q1;
              gp_Vec  d0, d1;
              gp_XYZ  w0, w1;
              c3->D1(at[p].first, q0, d0);
              c3->D1(at[p + 1].first, q1, d1);
              // (The way off the wall by the crossing's other curves: this one's own both ways on it there.)
              auto vanish = [&](const Triple& t, gp_XYZ& v) {
                v = gp_XYZ(0, 0, 0);
                for (const auto [x, y] : {std::pair{0, 1}, std::pair{0, 2}, std::pair{1, 2}})
                {
                  gp_XYZ w;
                  if (std::min(t.f[x], t.f[y]) == std::min(o1, o2) && std::max(t.f[x], t.f[y]) == std::max(o1, o2))
                    continue;
                  if (off_way(t.p, t.f[x], t.f[y], w))
                    v += w.Normalized();
                }
                return v.Modulus() > 1e-9;
              };
              // (Not where its own curve leaves the wall the other way: the crossing's curves all but parallel there,
              // their ways summing to nothing (34128's chamfer's offset grazing the bore's at 1.2 degrees).)
              auto own_stays = [&](const Triple& t, const gp_Vec& d, double sgn) {
                gp_XYZ w;
                return off_way(t.p, o1, o2, w) && sgn * w.Dot(d.XYZ()) < 0;
              };
              if (vanish(*t0, w0) && vanish(*t1, w1) && w0.Dot(d0.XYZ()) > 0 && w1.Dot(d1.XYZ()) < 0 && !own_stays(*t0, d0, 1) && !own_stays(*t1, d1, -1))
              {
                if (dbg)
                  std::fprintf(stderr, "quadrics: repair: %d-%d between two crossings off the wall\n", o1, o2);
                continue;
              }
            }
          }
          for (const size_t q2 : {p, p + 1})
          {
            const double d = BRep_Tool::Pnt(at[q2].second).Distance(c3->Value(at[q2].first));
            if (1.01 * d > BRep_Tool::Tolerance(at[q2].second))
              bld.UpdateVertex(at[q2].second, 1.01 * d);
          }
          BRepBuilderAPI_MakeEdge mk(c3, TopoDS::Vertex(at[p].second.Oriented(TopAbs_FORWARD)), TopoDS::Vertex(at[p + 1].second.Oriented(TopAbs_REVERSED)), at[p].first, at[p + 1].first);
          if (!mk.IsDone())
            return fail("an edge's piece failed");
          TopoDS_Edge pe = mk.Edge();
          for (const TopoDS_Shape& Fs : {F1, F2})
          {
            const TopoDS_Face Ff = TopoDS::Face(Fs.Oriented(TopAbs_FORWARD));
            double            f0, f1;
            const occ::handle<Geom2d_Curve> pa = BRep_Tool::CurveOnSurface(E, Ff, f0, f1);
            if (pa.IsNull())
              return fail("an edge without its curve on its face");
            if (BRep_Tool::IsClosed(E, Ff))
              bld.UpdateEdge(pe, pa, BRep_Tool::CurveOnSurface(TopoDS::Edge(E.Reversed()), Ff, f0, f1), Ff, et);
            else
              bld.UpdateEdge(pe, pa, Ff, et);
            bld.Range(pe, Ff, at[p].first, at[p + 1].first);
          }
          bld.UpdateEdge(pe, et);
          bld.SameParameter(pe, false);
          bld.SameRange(pe, false);
          BRepLib::SameParameter(pe, std::max(et, 1e3 * tol));
          kept_pieces.push_back(pe);
          ends.insert(end_key(o1, o2, at[p].second));
          ends.insert(end_key(o1, o2, at[p + 1].second));
        }
        pieces_of.Bind(E, kept_pieces);
        touched.Add(F1);
        touched.Add(F2);
      }
      for (const Made& m : made)
      {
        ends.insert(end_key(m.b, m.c, TopExp::FirstVertex(m.e)));
        ends.insert(end_key(m.b, m.c, TopExp::LastVertex(m.e)));
        touched.Add(of_owner[(size_t)m.b][0]);
        touched.Add(of_owner[(size_t)m.c][0]);
      }
      return true;
    };
    // A point on three surfaces, the one known there or a new one.
    auto add_triple = [&](const gp_XYZ& p, int a, int b, int c) -> size_t {
      Triple t{p, {a, b, c}, TopoDS_Vertex()};
      std::sort(t.f, t.f + 3);
      for (size_t k = 0; k < tps.size(); ++k)
        if (std::equal(tps[k].f, tps[k].f + 3, t.f) && (tps[k].p - p).Modulus() <= 1e-5 * size)
          return k;
      t.v = BRepBuilderAPI_MakeVertex(gp_Pnt(p));
      bld.UpdateVertex(t.v, 1e3 * tol);
      tps.push_back(t);
      if (dbg)
        std::fprintf(stderr, "quadrics: repair: faces %d %d %d meet at %.4f %.4f %.4f (traced)\n", t.f[0], t.f[1], t.f[2], p.X() * 1e3, p.Y() * 1e3, p.Z() * 1e3);
      return tps.size() - 1;
    };
    // A corner of the wall a new edge ends at: a point of three surfaces whose edges there are the wall's own.
    auto add_old = [&](const TopoDS_Vertex& v, int a, int b, int c) -> size_t {
      for (size_t k = 0; k < tps.size(); ++k)
        if (tps[k].v.IsSame(v))
          return k;
      Triple t{BRep_Tool::Pnt(v).XYZ(), {a, b, c}, v, true, c};
      std::sort(t.f, t.f + 3);
      tps.push_back(t);
      if (dbg)
        std::fprintf(stderr, "quadrics: repair: a new edge ends at the wall's corner %.4f %.4f %.4f (faces %d %d %d)\n", t.p.X() * 1e3, t.p.Y() * 1e3, t.p.Z() * 1e3, t.f[0], t.f[1], t.f[2]);
      return tps.size() - 1;
    };
    // An edge made from points through them, with its curves on its two faces.
    auto make_edge = [&](int b, int c, std::vector<gp_Pnt> pts, const TopoDS_Vertex& va, const TopoDS_Vertex& vb) -> bool {
      if (of_owner[(size_t)b].size() != 1 || of_owner[(size_t)c].size() != 1)
        return fail("a new edge on a face in more than one piece");
      if (pts.size() < 2)
        return fail("a new edge of one point");
      // (At least eight points: halves of the steps put on both offsets, square to the step.)
      while (pts.size() < 8)
      {
        std::vector<gp_Pnt> more = {pts[0]};
        for (size_t k = 1; k < pts.size(); ++k)
        {
          gp_XYZ           m = 0.5 * (pts[k - 1].XYZ() + pts[k].XYZ());
          const gp_XYZ     d = (pts[k].XYZ() - pts[k - 1].XYZ());
          if (d.Modulus() < 1e-12)
            return fail("a new edge's points on each other");
          quad::Surf pl;
          pl.kind                 = GeomAbs_Plane;
          pl.n                    = d.Normalized();
          pl.c                    = pl.n.Dot(m);
          const quad::Surf* s3[3] = {&sf[(size_t)b], &sf[(size_t)c], &pl};
          const gp_XYZ      m0    = m;
          if (!quad::solve3_damped(s3, m, size) || (m - m0).Modulus() > d.Modulus())
            return fail("a new edge's middle point not found");
          more.push_back(gp_Pnt(m));
          more.push_back(pts[k]);
        }
        pts = more;
      }
      // (At most 200 of a long trace's points, evenly: 34128's 1432 gave its curves on the faces as many poles, the wall's
      // volume and its checks 4x slower; every 8th fits within 9 nm of all of them, as all do.)
      if (pts.size() > 200)
      {
        const size_t        m = (pts.size() + 199) / 200;
        std::vector<gp_Pnt> th;
        for (size_t k = 0; k + 1 < pts.size(); k += m)
          th.push_back(pts[k]);
        th.push_back(pts.back());
        pts = th;
      }
      NCollection_Array1<gp_Pnt> q(1, (int)pts.size());
      NCollection_Array1<double> pr(1, (int)pts.size());
      pr(1) = 0;
      for (int k = 1; k <= (int)pts.size(); ++k)
      {
        q(k) = pts[(size_t)k - 1];
        if (k > 1)
          pr(k) = pr(k - 1) + q(k).Distance(q(k - 1));
      }
      GeomAPI_PointsToBSpline fit(q, pr, 3, 8, GeomAbs_C2, 1e-7 * size);
      if (!fit.IsDone())
        return fail("a new edge's curve failed");
      const occ::handle<Geom_BSplineCurve> nc = fit.Curve();
      const double                         n0 = nc->FirstParameter(), n1 = nc->LastParameter();
      BRepBuilderAPI_MakeEdge              mk(nc, va, vb, n0, n1);
      if (!mk.IsDone())
        return fail("a new edge failed");
      TopoDS_Edge ne = mk.Edge();
      for (const int o : {b, c})
      {
        const TopoDS_Face               Ff = TopoDS::Face(of_owner[(size_t)o][0].Oriented(TopAbs_FORWARD));
        TopLoc_Location                 floc;
        const occ::handle<Geom_Surface> S  = BRep_Tool::Surface(Ff, floc);
        if (!floc.IsIdentity())
          return fail("a new edge on a located face");
        // Its points' places on the face (each from the last's), interpolated at the curve's parameters.
        const occ::handle<ShapeAnalysis_Surface> sas = new ShapeAnalysis_Surface(S);
        // (A face closed by a seam on a surface that isn't periodic: its two curves apart as its period, the run
        // across it split there later, 34128's chamfer.)
        gp_Vec2d side(0, 0);
        gp_Pnt2d s0;
        if (!S->IsUPeriodic() && !S->IsVPeriodic())
          for (TopExp_Explorer x(Ff, TopAbs_EDGE); x.More(); x.Next())
          {
            const TopoDS_Edge& e = TopoDS::Edge(x.Current());
            if (!BRep_Tool::IsClosed(e, Ff))
              continue;
            double                          e0, e1, r0, r1;
            const occ::handle<Geom2d_Curve> cf = BRep_Tool::CurveOnSurface(TopoDS::Edge(e.Oriented(TopAbs_FORWARD)), Ff, e0, e1);
            const occ::handle<Geom2d_Curve> cr = BRep_Tool::CurveOnSurface(TopoDS::Edge(e.Oriented(TopAbs_REVERSED)), Ff, r0, r1);
            if (!cf.IsNull() && !cr.IsNull())
              s0 = cf->Value(e0), side = gp_Vec2d(s0, cr->Value(e0));
            break;
          }
        const double sd2 = side.SquareMagnitude();
        // (A point past either seam line back between them, for the surface's value.)
        auto in_span = [&](gp_Pnt2d p) {
          if (sd2 > 0)
            p.Translate(-std::floor(gp_Vec2d(s0, p).Dot(side) / sd2) * side);
          return p;
        };
        NCollection_Array1<gp_Pnt2d>              uv(1, (int)pts.size());
        for (int k = 1; k <= (int)pts.size(); ++k)
        {
          // (A free-form face's offset keeps its parameters: the nearest foot on the face's own patch; else the point's
          // projection, from the last one's.)
          gp_Pnt2d w;
          bool     foot = false;
          if (const quad::Surf& q = sf[(size_t)o]; q.general && kept[(size_t)o])
          {
            gp_XYZ g;
            if ((foot = std::abs(quad::eval_grad_near(q, pts[(size_t)k - 1].XYZ(), g, size)) < 1e299))
              w = q.hint;
          }
          if (!foot)
            w = k == 1 ? sas->ValueOfUV(pts[0], 1e3 * tol) : sas->NextValueOfUV(uv(k - 1), pts[(size_t)k - 1], 1e3 * tol);
          const double off_by = std::max({1e3 * tol, 1e-5 * size, 1e-2 * thickness});
          if (S->Value(w.X(), w.Y()).Distance(pts[(size_t)k - 1]) > off_by)
          {
            const gp_Pnt2d w2 = sas->ValueOfUV(pts[(size_t)k - 1], 1e3 * tol);
            if (S->Value(w2.X(), w2.Y()).Distance(pts[(size_t)k - 1]) > off_by)
              return fail("a new edge's point off its face");
            w = w2;
          }
          if (k > 1 && S->IsUPeriodic())
            w.SetX(w.X() + std::round((uv(k - 1).X() - w.X()) / S->UPeriod()) * S->UPeriod());
          if (k > 1 && S->IsVPeriodic())
            w.SetY(w.Y() + std::round((uv(k - 1).Y() - w.Y()) / S->VPeriod()) * S->VPeriod());
          if (k > 1 && sd2 > 0)
            w.Translate(std::round(gp_Vec2d(w, uv(k - 1)).Dot(side) / sd2) * side);
          uv(k) = w;
        }
        occ::handle<TColgp_HArray1OfPnt2d> huv = new TColgp_HArray1OfPnt2d(uv);
        occ::handle<TColStd_HArray1OfReal> hpp = new TColStd_HArray1OfReal(pr);
        Geom2dAPI_Interpolate              fit2(huv, hpp, false, 1e-12);
        fit2.Perform();
        if (!fit2.IsDone())
          return fail("a new edge's curve on its face failed");
        occ::handle<Geom2d_Curve> pc(fit2.Curve());
        // (A whole number of periods to where its first end lies on the face's other edges there.)
        if (S->IsUPeriodic() || S->IsVPeriodic())
        {
          const gp_Pnt2d p0 = pc->Value(pc->FirstParameter());
          for (TopExp_Explorer x(Ff, TopAbs_EDGE); x.More(); x.Next())
          {
            double                          e0, e1;
            const occ::handle<Geom2d_Curve> ce = BRep_Tool::CurveOnSurface(TopoDS::Edge(x.Current()), Ff, e0, e1);
            if (ce.IsNull())
              continue;
            const gp_Pnt2d w  = ce->Value(e0).Distance(p0) < ce->Value(e1).Distance(p0) ? ce->Value(e0) : ce->Value(e1);
            const double   du = S->IsUPeriodic() ? std::round((w.X() - p0.X()) / S->UPeriod()) * S->UPeriod() : 0;
            const double   dv = S->IsVPeriodic() ? std::round((w.Y() - p0.Y()) / S->VPeriod()) * S->VPeriod() : 0;
            if (du != 0 || dv != 0)
              pc = occ::down_cast<Geom2d_Curve>(pc->Translated(gp_Vec2d(du, dv)));
            break;
          }
        }
        bld.UpdateEdge(ne, pc, Ff, 1e3 * tol);
        bld.Range(ne, Ff, n0, n1);
        // (Its tolerance what the curves are apart: fitted through the same points at the same parameters.)
        double w = 0;
        for (int k = 0; k <= 64; ++k)
        {
          const double   sp = n0 + (n1 - n0) * k / 64;
          const gp_Pnt2d q2 = in_span(pc->Value(sp));
          w                 = std::max(w, S->Value(q2.X(), q2.Y()).Distance(nc->Value(sp)));
        }
        if (1.5 * w > BRep_Tool::Tolerance(ne))
          bld.UpdateEdge(ne, 1.5 * w);
      }
      bld.SameParameter(ne, true);
      bld.SameRange(ne, true);
      for (TopExp_Explorer vx2(ne, TopAbs_VERTEX); vx2.More(); vx2.Next())
        if (BRep_Tool::Tolerance(TopoDS::Vertex(vx2.Current())) < BRep_Tool::Tolerance(ne))
          bld.UpdateVertex(TopoDS::Vertex(vx2.Current()), BRep_Tool::Tolerance(ne));
      made.push_back({b, c, ne});
      return true;
    };
    // The march's last point: its end (in place of a point all but on it).
    auto finish = [&](std::vector<gp_Pnt>& pts, const gp_XYZ& p) {
      while (pts.size() > 1 && pts.back().XYZ().IsEqual(p, 1e-4 * thickness))
        pts.pop_back();
      pts.push_back(gp_Pnt(p));
    };
    struct Polyline
    {
      std::vector<gp_XYZ>             pts;
      double                          sag = 0;
      occ::handle<GeomAdaptor_Curve> ad;
    };
    std::map<const void*, Polyline> polylines; // an edge's points (by its TShape), for the march's crossing test
    // The distance between segments pq and rs.
    auto segments_apart = [](const gp_XYZ& p, const gp_XYZ& q, const gp_XYZ& r, const gp_XYZ& s2) {
      const gp_XYZ d1 = q - p, d2 = s2 - r, w = p - r;
      const double a = d1.Dot(d1), b = d1.Dot(d2), c = d2.Dot(d2), d = d1.Dot(w), e = d2.Dot(w);
      const double den = a * c - b * b;
      double       sc = den > 1e-30 ? std::clamp((b * e - c * d) / den, 0.0, 1.0) : 0.0;
      double       tc = c > 1e-30 ? std::clamp((b * sc + e) / c, 0.0, 1.0) : 0.0;
      sc              = a > 1e-30 ? std::clamp((b * tc - d) / a, 0.0, 1.0) : 0.0;
      return (w + d1 * sc - d2 * tc).Modulus();
    };
    // From a point where faces b and c meet without an edge of theirs: along their offsets' intersection, the way
    // that stays on the wall, until it comes to another such point of theirs or to a third surface (a new point).
    // A trace's surfaces (its own copies when traced alongside others: each from the same start whatever ran before),
    // classifier and polylines; how a dry one ends: its points, then a point already there or a new one (where, the
    // third face).
    struct TraceEnv
    {
      std::vector<quad::Surf>&         S;
      BRepClass3d_SolidClassifier&     in;
      std::map<const void*, Polyline>& lines;
    };
    struct TraceEnd
    {
      bool                ok = false, run = false;
      std::vector<gp_Pnt> pts;
      long                k = -1;
      gp_XYZ              p3;
      int                 third = 0;
      TopoDS_Vertex       old; // (or at a corner of the wall)
      // (The surfaces' last feet when it ended, for the wall's surfaces to carry on from, as one traced in place.)
      std::vector<std::pair<int, gp_Pnt2d>> feet;
    };
    auto trace = [&](size_t ti, int b, int c, TraceEnv& env, TraceEnd* dry) -> bool {
      auto& S = env.S;
      const quad::Surf* s2[2] = {&S[(size_t)b], &S[(size_t)c]};
      s2[0]->has_hint = s2[1]->has_hint = false;
      const double eps  = 1e-3 * thickness;
      const double step = 0.25 * thickness;
      auto         on_curve = [&](const gp_XYZ& from, const gp_XYZ& tg, double h, gp_XYZ& y) {
        for (double hh = h; hh >= h / 64; hh /= 2)
        {
          quad::Surf pl;
          pl.kind                 = GeomAbs_Plane;
          pl.n                    = tg;
          y                       = from + tg * hh;
          pl.c                    = tg.Dot(y);
          const quad::Surf* s3[3] = {s2[0], s2[1], &pl};
          if (quad::solve3_damped(s3, y, size) && (y - from).Modulus() < 2 * hh)
            return true;
        }
        return false;
      };
      auto tangent = [&](const gp_XYZ& x, gp_XYZ& tg) {
        gp_XYZ g0, g1;
        if (std::abs(quad::eval_grad_near(*s2[0], x, g0, size)) > 1e299 || std::abs(quad::eval_grad_near(*s2[1], x, g1, size)) > 1e299)
          return false;
        tg = g0.Crossed(g1);
        if (tg.Modulus() < 1e-9)
          return false;
        tg.Normalize();
        return true;
      };
      const gp_XYZ start = tps[ti].p;
      gp_XYZ       tg;
      if (!tangent(start, tg))
        return fail("a new edge along tangent offsets");
      // (The way on the wall: a fifth of a wall along each.)
      gp_XYZ ya, yb;
      bool wa = on_curve(start, tg, 0.2 * thickness, ya) && on_wall_in(S, env.in, gp_Pnt(ya), eps);
      bool wb = on_curve(start, tg.Reversed(), 0.2 * thickness, yb) && on_wall_in(S, env.in, gp_Pnt(yb), eps);
      // (Both ways on the wall: the way nearer both faces themselves, not only their offsets' surfaces, by how far past
      // the wall the farther is. c2 shell-hang Shell 3's Part 2: a groove floor's offset runs on past its slope's along
      // the round's, on the wall there but the floor itself 0.9 mm further than the wall (the right way 0.2); then along
      // the step's, whose own face lies past the round's reflex edge, 1.7 mm against 2.4.)
      auto past = [&](const gp_XYZ& y) {
        double worst = 0;
        for (const int j : {b, c})
        {
          if (!kept[(size_t)j])
            continue;
          BRepExtrema_TriangleSet* m = mesh_of(j);
          if (m == nullptr)
            return 1e300;
          const BVH_Vec3d q(y.X(), y.Y(), y.Z());
          double          lo = 0, hi = 3 * thickness;
          if (!quad::mesh_within(*m, q, hi * hi))
            return 1e300;
          for (int k = 0; k < 24; ++k)
          {
            const double mid = 0.5 * (lo + hi);
            (quad::mesh_within(*m, q, mid * mid) ? hi : lo) = mid;
          }
          worst = std::max(worst, hi - thickness);
        }
        return worst;
      };
      if (wa && wb)
      {
        const double pa = past(ya), pb = past(yb);
        if (std::abs(pa - pb) > 0.05 * thickness)
        {
          if (dbg)
            std::fprintf(stderr, "quadrics: repair: a new edge's way by its faces themselves at %.4f %.4f %.4f mm (%.3f, %.3f mm past)\n", start.X() * 1e3, start.Y() * 1e3, start.Z() * 1e3, pa * 1e3, pb * 1e3);
          wa = pa < pb, wb = !wa;
        }
      }
      // (Both ways on the wall: the third face's strip vanishing at a grazing angle, its offset's edges with b's and
      // c's crossing there (1b21da33's hole (20, -20), a tilted ring a micrometre wide between the bore and a near
      // coaxial cone, the cone's offset meeting the bore's on either side). The way their pieces off the wall go.)
      if (wa && wb)
      {
        const int a = tps[ti].f[0] != b && tps[ti].f[0] != c ? tps[ti].f[0] : tps[ti].f[1] != b && tps[ti].f[1] != c ? tps[ti].f[1] : tps[ti].f[2];
        gp_XYZ    gone(0, 0, 0);
        int       sides = 0;
        for (const int o : {b, c})
          if (gp_XYZ w; off_way_in(S, env.in, start, a, o, w))
            gone += w, ++sides;
        if (sides > 0 && std::abs(gone.Dot(tg)) > 1e-3 * gone.Modulus())
        {
          wa = gone.Dot(tg) > 0, wb = !wa;
          if (dbg)
            std::fprintf(stderr, "quadrics: repair: a new edge's way by %d's offset's edges off the wall at %.4f %.4f %.4f mm\n", a, start.X() * 1e3, start.Y() * 1e3, start.Z() * 1e3);
        }
      }
      if (wa == wb)
      {
        return fail("a new edge's way not found");
      }
      if (wb)
        tg.Reverse();
      std::vector<gp_Pnt> pts = {gp_Pnt(start)};
      // (Its end: a point already there, or a new one with its third face; a dry trace only notes it.)
      auto end_at = [&](size_t k) {
        if (dry != nullptr)
        {
          dry->ok = true, dry->pts = pts, dry->k = (long)k;
          return true;
        }
        finish(pts, tps[k].p);
        return make_edge(b, c, pts, tps[ti].v, tps[k].v);
      };
      auto end_new = [&](const gp_XYZ& p3, int third) {
        if (dry != nullptr)
        {
          dry->ok = true, dry->pts = pts, dry->p3 = p3, dry->third = third;
          return true;
        }
        const size_t k = add_triple(p3, b, c, third);
        finish(pts, tps[k].p);
        return make_edge(b, c, pts, tps[ti].v, tps[k].v);
      };
      auto end_old = [&](const TopoDS_Vertex& v, int third) {
        if (dry != nullptr)
        {
          dry->ok = true, dry->pts = pts, dry->old = v, dry->third = third;
          return true;
        }
        const size_t k = add_old(v, b, c, third);
        finish(pts, tps[k].p);
        return make_edge(b, c, pts, tps[ti].v, tps[k].v);
      };
      gp_XYZ              x = start;
      // The neighbours' offsets' values at the last two points (a nearly tangent one touches the curve: its value
      // dips to nothing without changing sign).
      std::vector<int> nbs;
      for (int j = 1; j <= nf; ++j)
        if (!has(tps[ti], j) && kept[(size_t)j] && !collapse[(size_t)j] && (adj.count({std::min(j, b), std::max(j, b)}) || adj.count({std::min(j, c), std::max(j, c)})) &&
            !smooth.count({std::min(j, b), std::max(j, b)}) && !smooth.count({std::min(j, c), std::max(j, c)}))
          nbs.push_back(j);
      std::vector<std::array<double, 2>> hist(nbs.size(), {1e300, 1e300});
      // (Each face's value at the last two points asked: a step's end is the next one's start.)
      std::map<int, std::array<std::pair<gp_XYZ, double>, 2>> memo;
      auto val = [&](int j, const gp_XYZ& q) {
        auto& m = memo[j];
        for (const auto& [mp, mv] : m)
          if (mp.IsEqual(q, 0.0) && mv != -1.0)
            return mv;
        const double v = value_in(S, j, q);
        m[1]           = m[0];
        m[0]           = {q, v};
        return v;
      };
      for (size_t q2 = 0; q2 < nbs.size(); ++q2)
        hist[q2][1] = std::abs(val(nbs[q2], x));
      // How near the march comes to an edge of b's or c's to cross it (an edge to a tangent neighbour lies where two
      // nearly tangent offsets meet: a little apart across it); those through its start.
      auto reach_of = [&](const TopoDS_Edge& E, int o, int oj) {
        const bool tangent_to = smooth.count({std::min(o, oj), std::max(o, oj)}) > 0;
        return std::max(10 * BRep_Tool::Tolerance(E), (tangent_to ? 1e-2 : 1e-3) * thickness);
      };
      std::set<const void*> leaving;
      for (const int o : {b, c})
        for (const TopoDS_Face& Fo : of_owner[(size_t)o])
          for (TopExp_Explorer ex2(Fo, TopAbs_EDGE); ex2.More(); ex2.Next())
          {
            const TopoDS_Edge& E  = TopoDS::Edge(ex2.Current());
            const TopoDS_Shape G  = other_face(E, Fo);
            const int          oj = G.IsNull() ? 0 : owner.Find(G);
            double             c0, c1;
            if (oj == 0 || oj == b || oj == c)
              continue;
            const occ::handle<Geom_Curve> c3 = BRep_Tool::Curve(E, c0, c1);
            if (c3.IsNull())
              continue;
            if (GeomAPI_ProjectPointOnCurve pr(gp_Pnt(start), c3, c0, c1); pr.NbPoints() > 0 && pr.LowerDistance() <= reach_of(E, o, oj))
              leaving.insert(E.TShape().get());
          }
      int  unchecked = 0;     // steps taken since the last on the wall
      bool dense     = false; // every step tested from here
      // (At least 400 steps, or twice round the part: a thin wall's new edge along a whole face, 34128's at 0.1 mm.)
      const int steps = std::max(400, (int)(2 * size / step));
      for (int it = 0; it < steps; ++it)
      {
        if ((it & 31) == 0 && stop != nullptr && stop->load(std::memory_order_relaxed))
          return false;
        gp_XYZ t2;
        if (!tangent(x, t2))
          return fail("a new edge along tangent offsets");
        if (t2.Dot(tg) < 0)
          t2.Reverse();
        tg = t2;
        gp_XYZ y;
        if (!on_curve(x, tg, step, y))
          return fail("a new edge's point not found");
        // Another point of b's and c's within the step: the edge ends there.
        for (size_t k = 0; k < tps.size(); ++k)
        {
          if (k == ti || !has(tps[k], b) || !has(tps[k], c))
            continue;
          const gp_XYZ d = tps[k].p - x;
          if (d.Modulus() <= (y - x).Modulus() * 1.01 && d.Dot(tg) > 0)
          {
            return end_at(k);
          }
        }
        // A corner of the wall on both offsets within the step, of one face more: the edge ends there, past that
        // face's offset (c2 shell-hang Shell 3's Part 2: the round's and the step's offsets meet where the step's
        // touches the slope's, inside the cavity past the groove's floor).
        {
          const double L = (y - x).Modulus();
          for (const int o : {b, c})
            for (const TopoDS_Face& Fo : of_owner[(size_t)o])
              for (TopExp_Explorer vx(Fo, TopAbs_VERTEX); vx.More(); vx.Next())
              {
                const TopoDS_Vertex& wv = TopoDS::Vertex(vx.Current());
                const gp_XYZ         pv = BRep_Tool::Pnt(wv).XYZ();
                const gp_XYZ         d  = pv - x;
                if (d.Modulus() > L * 1.01 || d.Dot(tg) <= 0 || (pv - start).Modulus() <= 1e-2 * thickness || (d - tg * d.Dot(tg)).Modulus() > 0.25 * L)
                  continue;
                if (std::abs(value_in(S, b, pv)) > 1e-3 * thickness || std::abs(value_in(S, c, pv)) > 1e-3 * thickness)
                  continue;
                int third = 0;
                bool one = true;
                for (TopExp_Explorer ex2(Fo, TopAbs_EDGE); ex2.More(); ex2.Next())
                {
                  const TopoDS_Edge& E = TopoDS::Edge(ex2.Current());
                  if (!TopExp::FirstVertex(E).IsSame(wv) && !TopExp::LastVertex(E).IsSame(wv))
                    continue;
                  const TopoDS_Shape G  = other_face(E, Fo);
                  const int          oj = G.IsNull() ? 0 : owner.Find(G);
                  if (oj == 0 || oj == b || oj == c)
                    continue;
                  one   = one && (third == 0 || third == oj);
                  third = oj;
                }
                if (third == 0 || !one)
                  continue;
                if (dbg)
                  std::fprintf(stderr, "quadrics: repair: %d-%d runs through the wall's corner %.4f %.4f %.4f past %d\n", b, c, pv.X() * 1e3, pv.Y() * 1e3, pv.Z() * 1e3, third);
                return end_old(wv, third);
              }
        }
        // Across an edge of b's or c's (on its offset, so within its tolerance of the curve): it ends where it
        // crosses it (nearly tangent faces' offsets cross in no well-defined place, the edge between them does:
        // c2-rings-loft's cylinder offset meeting the bore's and the loft side's at their tangent edge).
        {
          double         es = 2;
          gp_Pnt         ep;
          int            ej = 0;
          TopoDS_Edge    eE;
          const double   L  = (y - x).Modulus();
          for (const int o : {b, c})
            for (const TopoDS_Face& Fo : of_owner[(size_t)o])
              for (TopExp_Explorer ex2(Fo, TopAbs_EDGE); ex2.More(); ex2.Next())
              {
                const TopoDS_Edge&  E  = TopoDS::Edge(ex2.Current());
                const TopoDS_Shape  G  = other_face(E, Fo);
                const int           oj = G.IsNull() ? 0 : owner.Find(G);
                if (oj == 0 || oj == b || oj == c)
                  continue;
                double                        c0, c1;
                const occ::handle<Geom_Curve> c3 = BRep_Tool::Curve(E, c0, c1);
                if (c3.IsNull())
                  continue;
                // (First against the edge's polyline, its points cached with how far it strays from the curve.)
                auto pl = env.lines.find(E.TShape().get());
                if (pl == env.lines.end())
                {
                  Polyline P;
                  for (int k = 0; k <= 64; ++k)
                    P.pts.push_back(c3->Value(c0 + (c1 - c0) * k / 64).XYZ());
                  for (int k = 0; k < 64; ++k)
                    P.sag = std::max(P.sag, (c3->Value(c0 + (c1 - c0) * (k + 0.5) / 64).XYZ() - 0.5 * (P.pts[(size_t)k] + P.pts[(size_t)k + 1])).Modulus());
                  pl = env.lines.emplace(E.TShape().get(), std::move(P)).first;
                }
                const double reach = reach_of(E, o, oj);
                // (Not while it runs on within reach of an edge through its start: crossing it there at a grazing angle.)
                if (const auto lv = leaving.find(E.TShape().get()); lv != leaving.end())
                {
                  if (GeomAPI_ProjectPointOnCurve pr(gp_Pnt(y), c3, c0, c1); pr.NbPoints() > 0 && pr.LowerDistance() > reach)
                    leaving.erase(lv);
                  continue;
                }
                double       dmin  = 1e300;
                size_t       kmin  = 0;
                for (size_t k = 0; k + 1 < pl->second.pts.size(); ++k)
                  if (const double d = segments_apart(x, y, pl->second.pts[k], pl->second.pts[k + 1]); d < dmin)
                    dmin = d, kmin = k;
                if (dmin > reach + 2 * pl->second.sag)
                  continue;
                // (Refined from the polyline's nearest piece: the step's nearest point to the curve's, the curve's
                // nearest to that, a few times.)
                if (pl->second.ad.IsNull())
                  pl->second.ad = new GeomAdaptor_Curve(c3, c0, c1);
                double u = c0 + (c1 - c0) * (kmin + 0.5) / 64, sa = 0, dist = 1e300;
                for (int it2 = 0; it2 < 6; ++it2)
                {
                  const gp_XYZ C  = c3->Value(u).XYZ();
                  const gp_XYZ d1 = y - x;
                  sa              = std::clamp((C - x).Dot(d1) / std::max(d1.SquareModulus(), 1e-300), 0.0, 1.0);
                  const gp_XYZ Q  = x + d1 * sa;
                  Extrema_LocateExtPC lx(gp_Pnt(Q), *pl->second.ad, u, 1e-12);
                  if (lx.IsDone())
                    u = lx.Point().Parameter();
                  dist = (c3->Value(u).XYZ() - Q).Modulus();
                }
                sa *= L;
                // (Not where it starts: the edges through its first point.)
                if (dist > reach || (pts.size() == 1 && sa < 1e-2 * thickness))
                  continue;
                if (sa / L < es)
                  es = sa / L, ep = c3->Value(u), ej = oj, eE = E;
              }
          if (ej != 0)
          {
            // (Near a point already there of b's, c's and that edge's face, ahead: it ends there (the edge within reach a
            // little before it at a grazing angle, 34128's new edge coming to the other crossing).)
            for (size_t k = 0; k < tps.size(); ++k)
              if (k != ti && has(tps[k], b) && has(tps[k], c) && has(tps[k], ej) && (tps[k].p - ep.XYZ()).Modulus() <= 2 * step && (tps[k].p - x).Dot(tg) > 0)
                return end_at(k);
            // (At the edge's end, a corner of the wall on both offsets: the edge ends there (c2 shell-hang Shell 3's Part
            // 2: the round's and the step's offsets meet where the step's touches the slope's, inside the wall's cavity
            // past the groove's floor; its edges there go as off the wall).)
            for (const TopoDS_Vertex& ev : {TopExp::FirstVertex(eE), TopExp::LastVertex(eE)})
            {
              const gp_Pnt pv = BRep_Tool::Pnt(ev);
              if (pv.Distance(ep) < 2e-2 * thickness && std::abs(value_in(S, b, pv.XYZ())) <= 1e-3 * thickness && std::abs(value_in(S, c, pv.XYZ())) <= 1e-3 * thickness)
              {
                if (dbg)
                  std::fprintf(stderr, "quadrics: repair: %d-%d crosses an edge to %d at its end %.4f %.4f %.4f\n", b, c, ej, pv.X() * 1e3, pv.Y() * 1e3, pv.Z() * 1e3);
                return end_old(ev, ej);
              }
            }
            // (On both offsets by it, square to the step: the edge lies within its tolerance of it.)
            gp_XYZ     p3 = ep.XYZ();
            quad::Surf pl;
            pl.kind                 = GeomAbs_Plane;
            pl.n                    = (y - x).Normalized();
            pl.c                    = pl.n.Dot(p3);
            const quad::Surf* s3[3] = {s2[0], s2[1], &pl};
            if (!quad::solve3_grad(s3, p3, size) || (p3 - ep.XYZ()).Modulus() > 1e-2 * thickness)
              p3 = ep.XYZ();
            if (dbg)
              std::fprintf(stderr, "quadrics: repair: %d-%d crosses an edge to %d at %.4f %.4f %.4f\n", b, c, ej, p3.X() * 1e3, p3.Y() * 1e3, p3.Z() * 1e3);
            return end_new(p3, ej);
          }
        }
        // Touching a neighbour's offset at the last point (its value least there, all but nothing): it ends there.
        auto near_face = [&](int j, const gp_XYZ& q) {
          Bnd_Box b = kb_all[(size_t)j];
          b.Enlarge(2 * thickness);
          return !b.IsOut(gp_Pnt(q));
        };
        for (size_t q2 = 0; q2 < nbs.size(); ++q2)
        {
          // (A neighbour whose face is more than two walls away: no touch.)
          if (!near_face(nbs[q2], y))
          {
            hist[q2] = {1e300, 1e300};
            continue;
          }
          const double ey = std::abs(val(nbs[q2], y));
          const bool   dip             = pts.size() >= 2 && hist[q2][1] < 0.1 * thickness && hist[q2][1] < hist[q2][0] && hist[q2][1] < ey;
          hist[q2]                     = {hist[q2][1], ey};
          if (!dip)
            continue;
          // (Its least along the curve between the points before and after, by thirds.)
          const gp_XYZ a0 = pts[pts.size() - 2].XYZ();
          double       lo = 0, hi = 1;
          auto         at = [&](double w) {
            gp_XYZ z = a0 + (y - a0) * w, zz;
            const gp_XYZ dir = (y - a0).Normalized();
            quad::Surf pl;
            pl.kind                 = GeomAbs_Plane;
            pl.n                    = dir;
            pl.c                    = dir.Dot(z);
            const quad::Surf* s3[3] = {s2[0], s2[1], &pl};
            zz                      = z;
            if (!quad::solve3_grad(s3, zz, size))
              zz = z;
            return zz;
          };
          for (int k = 0; k < 40; ++k)
          {
            const double m1 = lo + (hi - lo) / 3, m2 = hi - (hi - lo) / 3;
            const double f1 = std::abs(value_in(S, nbs[q2], at(m1)));
            const double f2 = std::abs(value_in(S, nbs[q2], at(m2)));
            (f1 < f2 ? hi : lo) = f1 < f2 ? m2 : m1;
          }
          const gp_XYZ p3 = at(0.5 * (lo + hi));
          // (A touch only where its least is within a hundredth of the wall: c2-rings-loft's two loft halves nearly
          // tangent at the top of their crease, their offsets 0.1-3 um apart there.)
          if (std::abs(value_in(S, nbs[q2], p3)) > 1e-2 * thickness)
            continue;
          if (dbg)
            std::fprintf(stderr, "quadrics: repair: %d-%d touches %d's offset at %.4f %.4f %.4f\n", b, c, nbs[q2], p3.X() * 1e3, p3.Y() * 1e3, p3.Z() * 1e3);
          return end_new(p3, nbs[q2]);
        }
        // Across the offset of a face next to b or c in the part (their offsets meet, run on past the faces): it
        // ends there.
        {
          int    nb = 0;
          double ns = 2;
          for (int j = 1; j <= nf; ++j)
          {
            if (has(tps[ti], j) || !kept[(size_t)j] || collapse[(size_t)j] || !(adj.count({std::min(j, b), std::max(j, b)}) || adj.count({std::min(j, c), std::max(j, c)})) ||
                smooth.count({std::min(j, b), std::max(j, b)}) || smooth.count({std::min(j, c), std::max(j, c)}))
              continue;
            if (!near_face(j, y))
              continue;
            // (One on b's or c's offset: two faces of one plane or surface.)
            if (std::abs(val(j, x)) < 1e-6 * thickness && std::abs(val(j, y)) < 1e-6 * thickness)
              continue;
            const double e0 = val(j, x);
            const double e1 = val(j, y);
            if (e0 * e1 > 0 || std::abs(e0) > 1e299 || std::abs(e1) > 1e299)
              continue;
            double lo = 0, hi = 1;
            for (int k = 0; k < 40; ++k)
            {
              const double mid = 0.5 * (lo + hi);
              ((value_in(S, j, x + (y - x) * mid) > 0) == (e0 > 0) ? lo : hi) = mid;
            }
            if (hi < ns)
              ns = hi, nb = j;
          }
          if (nb != 0 && on_wall_in(S, env.in, gp_Pnt(x + (y - x) * ns), eps))
          {
            gp_XYZ            p3    = x + (y - x) * ns;
            const quad::Surf* s3[3] = {s2[0], s2[1], &S[(size_t)nb]};
            s2[0]->has_hint = s2[1]->has_hint = S[(size_t)nb].has_hint = false;
            if (!quad::solve3_grad(s3, p3, size) || (p3 - x).Modulus() > 2 * step)
              return fail("a new edge's end not found");
            if (dbg)
              std::fprintf(stderr, "quadrics: repair: %d-%d crosses %d's offset at %.4f %.4f %.4f\n", b, c, nb, p3.X() * 1e3, p3.Y() * 1e3, p3.Z() * 1e3);
            return end_new(p3, nb);
          }
        }
        // (On the wall tested every fourth step; where a test fails, back to the last point tested and on step by
        // step from there.)
        if (unchecked < 3 && !dense)
        {
          ++unchecked;
          pts.push_back(gp_Pnt(y));
          x = y;
          continue;
        }
        if (on_wall_in(S, env.in, gp_Pnt(y), eps))
        {
          unchecked = 0;
          pts.push_back(gp_Pnt(y));
          x = y;
          continue;
        }
        if (unchecked > 0)
        {
          pts.resize(pts.size() - (size_t)unchecked);
          x         = pts.back().XYZ();
          unchecked = 0;
          dense     = true;
          for (size_t q2 = 0; q2 < nbs.size(); ++q2)
            hist[q2] = {1e300, std::abs(val(nbs[q2], x))};
          continue;
        }
        // Off the wall: where (bisected), and by which face: one nearer than the wall, or the removed face it leaves
        // the part through.
        double lo = 0, hi = 1;
        for (int k = 0; k < 30; ++k)
        {
          const double mid = 0.5 * (lo + hi);
          (on_wall_in(S, env.in, gp_Pnt(x + (y - x) * mid), eps) ? lo : hi) = mid;
        }
        const double bs  = hi;
        const gp_Pnt beyond(x + (y - x) * std::min(1.0, hi + 0.05));
        int          best = 0;
        double       bd   = 1e300;
        env.in.Perform(beyond, 1e3 * tol);
        const bool out = env.in.State() == TopAbs_OUT;
        {
          const TopoDS_Vertex v = BRepBuilderAPI_MakeVertex(beyond);
          for (int j = 1; j <= nf; ++j)
          {
            if (j == b || j == c || collapse[(size_t)j] || (out == (bool)kept[(size_t)j]))
              continue;
            BRepExtrema_DistShapeShape d(v, faces(j));
            if (!d.IsDone() || d.NbSolution() == 0)
              continue;
            const double dj = out ? d.Value() : d.Value() - thickness;
            if (dj < bd)
              bd = dj, best = j;
          }
        }
        if (dbg)
          std::fprintf(stderr, "quadrics: repair: %d-%d leaves the wall at %.4f %.4f %.4f (%s) by %d, %g mm\n", b, c, beyond.X() * 1e3, beyond.Y() * 1e3, beyond.Z() * 1e3, out ? "out" : "in", best, bd * 1e3);
        if (best == 0)
          return fail("a new edge leaves the wall by no surface");
        gp_XYZ            p3      = x + (y - x) * bs;
        const quad::Surf* s3[3]   = {s2[0], s2[1], &S[(size_t)best]};
        s2[0]->has_hint = s2[1]->has_hint = S[(size_t)best].has_hint = false;
        if (!quad::solve3_grad(s3, p3, size) || (p3 - x).Modulus() > 2 * step)
          return fail("a new edge's end not found");
        return end_new(p3, best);
      }
      return fail("a new edge's march didn't end");
    };
    for (int round = 0;; ++round)
    {
      if (round > 32 || tps.size() > 64)
        return fail("too many new points");
      if (!split_all())
        return false;
      rlap("split");
      std::vector<std::tuple<size_t, int, int>> open;
      for (size_t ti = 0; ti < tps.size(); ++ti)
        for (const auto [x, y] : {std::pair{0, 1}, std::pair{0, 2}, std::pair{1, 2}})
          if (!tps[ti].old && !ends.count(end_key(tps[ti].f[x], tps[ti].f[y], tps[ti].v)))
            open.push_back({ti, tps[ti].f[x], tps[ti].f[y]});
      if (open.empty())
        break;
      // (All of this round's: an edge traced from one point can end at another, closing its end too.)
      auto closed_now = [&](size_t ti, int b, int c) {
        bool closed = false;
        for (const Made& m : made)
          closed = closed || (std::min(m.b, m.c) == std::min(b, c) && std::max(m.b, m.c) == std::max(b, c) && (TopExp::FirstVertex(m.e).IsSame(tps[ti].v) || TopExp::LastVertex(m.e).IsSame(tps[ti].v)));
        return closed;
      };
      // (Each on its own copies of the surfaces (a free-form one's projector and last foot its own), a classifier and
      // polylines, so the same from any start and on any thread: traced dry on all threads, then taken in order as
      // one after another: one closed by an earlier one skipped, a new point within reach of one made this round
      // taken as that one (add_triple), one not traced dry (it threw, or the budget stopped it) traced here.)
      auto own_surfaces = [&]() {
        std::vector<quad::Surf> S;
        S.reserve(sf.size());
        for (const quad::Surf& q : sf)
          S.push_back(q.for_thread());
        return S;
      };
      std::vector<TraceEnd> dry(open.size());
      std::vector<char>     dry_closed(open.size());
      for (size_t k = 0; k < open.size(); ++k)
        dry_closed[k] = closed_now(std::get<0>(open[k]), std::get<1>(open[k]), std::get<2>(open[k]));
      OSD_Parallel::For(
        0,
        static_cast<int>(open.size()),
        [&](int k) {
          if (dry_closed[(size_t)k] || noshape_should_break() != 0)
            return;
          const auto [ti, b, c] = open[(size_t)k];
          try
          {
            std::vector<quad::Surf>         S = own_surfaces();
            BRepClass3d_SolidClassifier     in(so);
            std::map<const void*, Polyline> lines;
            TraceEnv                        env{S, in, lines};
            trace(ti, b, c, env, &dry[(size_t)k]);
            for (size_t j = 0; j < S.size(); ++j)
              if (S[j].has_hint)
                dry[(size_t)k].feet.push_back({(int)j, S[j].hint});
            dry[(size_t)k].run = true;
          }
          catch (const Standard_Failure&)
          {
            dry[(size_t)k] = TraceEnd();
          }
        },
        open.size() < 2);
      for (size_t k = 0; k < open.size(); ++k)
      {
        const auto [ti, b, c] = open[k];
        if (closed_now(ti, b, c))
          continue;
        TraceEnd& d = dry[k];
        if (!d.run)
        {
          std::vector<quad::Surf>         S = own_surfaces();
          BRepClass3d_SolidClassifier     in(so);
          std::map<const void*, Polyline> lines;
          TraceEnv                        env{S, in, lines};
          if (!trace(ti, b, c, env, nullptr))
            return false;
          for (size_t j = 0; j < S.size(); ++j)
            if (S[j].has_hint)
              sf[j].hint = S[j].hint, sf[j].has_hint = true;
          continue;
        }
        if (!d.ok)
          return false;
        for (const auto& [j, uv] : d.feet)
        {
          sf[(size_t)j].hint     = uv;
          sf[(size_t)j].has_hint = true;
        }
        const size_t e = d.k >= 0 ? (size_t)d.k : !d.old.IsNull() ? add_old(d.old, b, c, d.third) : add_triple(d.p3, b, c, d.third);
        finish(d.pts, tps[e].p);
        if (!make_edge(b, c, d.pts, tps[ti].v, tps[e].v))
          return false;
      }

      rlap("traces");
    }
    // A seam whose one end no edge of its face's comes to any more (that corner off the wall): run along its line to
    // where it meets a new edge of the face, split there (34128's chamfer and bore, their seams' corners on the plane's
    // offset's edges, gone where the plane's offset strip is).
    for (int o = 1; o <= nf; ++o)
    {
      if (!kept[(size_t)o] || of_owner[(size_t)o].size() != 1)
        continue;
      const TopoDS_Face Ff = TopoDS::Face(of_owner[(size_t)o][0].Oriented(TopAbs_FORWARD));
      std::set<const void*> at; // (the face's edges' ends but its seams')
      std::vector<TopoDS_Edge> seams;
      for (TopExp_Explorer x(Ff, TopAbs_EDGE); x.More(); x.Next())
      {
        const TopoDS_Edge& e = TopoDS::Edge(x.Current());
        if (BRep_Tool::IsClosed(e, Ff))
        {
          if (std::none_of(seams.begin(), seams.end(), [&](const TopoDS_Edge& s2) { return s2.IsSame(e); }))
            seams.push_back(TopoDS::Edge(e.Oriented(TopAbs_FORWARD)));
          continue;
        }
        const std::vector<TopoDS_Edge>* ps = pieces_of.Seek(e);
        for (const TopoDS_Edge& pe : ps != nullptr ? *ps : std::vector<TopoDS_Edge>{e})
          for (TopExp_Explorer vx(pe, TopAbs_VERTEX); vx.More(); vx.Next())
            at.insert(vx.Current().TShape().get());
      }
      for (const Made& m : made)
        if (m.b == o || m.c == o)
          for (TopExp_Explorer vx(m.e, TopAbs_VERTEX); vx.More(); vx.Next())
            at.insert(vx.Current().TShape().get());
      for (const TopoDS_Edge& E : seams)
      {
        TopoDS_Vertex v0, v1;
        TopExp::Vertices(E, v0, v1);
        const bool g0 = !at.count(v0.TShape().get()), g1 = !at.count(v1.TShape().get());
        if (g0 == g1)
          continue;
        double                          e0, e1, r0, r1;
        const occ::handle<Geom2d_Curve> cf = BRep_Tool::CurveOnSurface(E, Ff, e0, e1);
        const occ::handle<Geom2d_Curve> cr = BRep_Tool::CurveOnSurface(TopoDS::Edge(E.Reversed()), Ff, r0, r1);
        if (cf.IsNull() || cr.IsNull())
          return fail("a seam without its two curves on its face");
        // (Its two lines, from the end still met towards the other.)
        const gp_Pnt2d pa = cf->Value(g0 ? e1 : e0), pd = cf->Value(g0 ? e0 : e1);
        if (pa.Distance(pd) < 1e-12)
          return fail("a seam of no length");
        const gp_Vec2d side(cf->Value(e0), cr->Value(e0));
        // (Along one of the face's parameters, within a thousandth of its length: a marched seam's curve fitted.)
        const bool in_u = std::abs(pd.X() - pa.X()) < std::abs(pd.Y() - pa.Y());
        if (dbg)
          std::fprintf(stderr, "quadrics: repair: %d's seam from %g %g to %g %g\n", o, pa.X(), pa.Y(), pd.X(), pd.Y());
        if ((in_u ? std::abs(pd.X() - pa.X()) : std::abs(pd.Y() - pa.Y())) > 1e-3 * pa.Distance(pd))
          return fail("a seam off its face's parameter lines");
        // The nearest crossing of a new edge's curve on the face with either line, past the end still met.
        size_t mi = 0;
        double best = 1e300, tm = 0;
        gp_Pnt2d q;
        for (size_t k = 0; k < made.size(); ++k)
        {
          if (made[k].b != o && made[k].c != o)
            continue;
          double                          n0, n1;
          const occ::handle<Geom2d_Curve> pc = BRep_Tool::CurveOnSurface(made[k].e, Ff, n0, n1);
          if (pc.IsNull())
            return fail("a new edge without its curve on its face");
          // (Also a period over: a new edge's curve on a face whose seam runs the other way round (34128ac8's bore,
          // reversed in an import) lies there.)
          const occ::handle<Geom_Surface> fs = BRep_Tool::Surface(Ff);
          const double per = in_u ? (fs->IsUPeriodic() ? fs->UPeriod() : 0.0) : (fs->IsVPeriodic() ? fs->VPeriod() : 0.0);
          const gp_Vec2d step = in_u ? gp_Vec2d(per, 0) : gp_Vec2d(0, per);
          std::vector<gp_Vec2d> bys{gp_Vec2d(0, 0), side};
          if (per > 0)
            bys.insert(bys.end(), {step, step.Reversed(), side + step, side - step});
          for (const gp_Vec2d& by : bys)
          {
            const occ::handle<Geom2d_Curve> ln(new Geom2d_Line(pa.Translated(by), in_u ? gp_Dir2d(0, 1) : gp_Dir2d(1, 0)));
            Geom2dAPI_InterCurveCurve ic(new Geom2d_TrimmedCurve(pc, n0, n1), new Geom2d_TrimmedCurve(ln, -1e6, 1e6), 1e-9);
            for (int j = 1; j <= ic.NbPoints(); ++j)
            {
              const gp_Pnt2d w = ic.Point(j).Translated(by.Reversed());
              const double   d = gp_Vec2d(pa, w).Dot(gp_Vec2d(pa, pd).Normalized());
              if (d > 0 && d < best)
                best = d, mi = k, tm = ic.Intersector().Point(j).ParamOnFirst(), q = w;
            }
          }
        }
        if (best == 1e300)
          return fail("a seam meeting no new edge");
        // The new edge split there: its two pieces with its curves on both faces.
        const Made                     m = made[mi];
        double                         n0, n1;
        const occ::handle<Geom_Curve>  c3 = BRep_Tool::Curve(m.e, n0, n1);
        const TopoDS_Vertex            vs = BRepBuilderAPI_MakeVertex(c3->Value(tm));
        const double                   et = BRep_Tool::Tolerance(m.e);
        bld.UpdateVertex(vs, et);
        std::vector<Made> halves;
        for (const auto [a0, a1] : {std::pair{n0, tm}, std::pair{tm, n1}})
        {
          BRepBuilderAPI_MakeEdge mk(c3, a0 == n0 ? TopExp::FirstVertex(m.e) : vs, a0 == n0 ? vs : TopExp::LastVertex(m.e), a0, a1);
          if (!mk.IsDone())
            return fail("a new edge's piece at a seam failed");
          TopoDS_Edge pe = mk.Edge();
          double      pt = et;
          for (const int f : {m.b, m.c})
          {
            const TopoDS_Face         Fg = TopoDS::Face(of_owner[(size_t)f][0].Oriented(TopAbs_FORWARD));
            double                    h0, h1;
            occ::handle<Geom2d_Curve> pg = BRep_Tool::CurveOnSurface(m.e, Fg, h0, h1);
            // (The piece past either seam line, its curve having run across it: brought back between the two.)
            if (f == o)
            {
              const gp_Pnt2d w  = pg->Value(0.5 * (a0 + a1));
              const double   at = in_u ? (w.X() - pa.X()) / side.X() : (w.Y() - pa.Y()) / side.Y();
              if (at < 0 || at > 1)
                pg = occ::down_cast<Geom2d_Curve>(pg->Translated(at < 0 ? side : side.Reversed()));
              if (dbg)
                std::fprintf(stderr, "quadrics: repair: %d's seam splits %d-%d at %g, a piece at %g of its side\n", o, m.b, m.c, tm, at);
            }
            bld.UpdateEdge(pe, pg, Fg, et);
            bld.Range(pe, Fg, a0, a1);
            // (Its tolerance what the curves are apart over the piece.)
            const occ::handle<Geom_Surface> Sg = BRep_Tool::Surface(Fg);
            for (int j = 0; j <= 16; ++j)
            {
              const double   t  = a0 + (a1 - a0) * j / 16;
              const gp_Pnt2d w2 = pg->Value(t);
              pt                = std::max(pt, 1.5 * c3->Value(t).Distance(Sg->Value(w2.X(), w2.Y())));
            }
          }
          bld.UpdateEdge(pe, pt);
          for (TopExp_Explorer vx(pe, TopAbs_VERTEX); vx.More(); vx.Next())
            if (BRep_Tool::Tolerance(TopoDS::Vertex(vx.Current())) < pt)
              bld.UpdateVertex(TopoDS::Vertex(vx.Current()), pt);
          bld.SameParameter(pe, true);
          bld.SameRange(pe, true);
          halves.push_back({m.b, m.c, pe});
        }
        made.erase(made.begin() + (long)mi);
        made.insert(made.end(), halves.begin(), halves.end());
        // The seam from its end still met to there, along the face's parameter line.
        const occ::handle<Geom_Surface> S0 = BRep_Tool::Surface(Ff);
        const double                    s0 = in_u ? pa.Y() : pa.X(), s1 = in_u ? q.Y() : q.X();
        const occ::handle<Geom_Curve>   iso = in_u ? S0->UIso(pa.X()) : S0->VIso(pa.Y());
        const TopoDS_Vertex             va = g0 ? v1 : v0;
        BRepBuilderAPI_MakeEdge mk(iso, s0 < s1 ? va : vs, s0 < s1 ? vs : va, std::min(s0, s1), std::max(s0, s1));
        if (!mk.IsDone())
          return fail("a seam run on to a new edge failed");
        TopoDS_Edge ns = mk.Edge();
        const occ::handle<Geom2d_Curve> lf(new Geom2d_Line(in_u ? gp_Pnt2d(pa.X(), 0) : gp_Pnt2d(0, pa.Y()), in_u ? gp_Dir2d(0, 1) : gp_Dir2d(1, 0)));
        const occ::handle<Geom2d_Curve> lr = occ::down_cast<Geom2d_Curve>(lf->Translated(side));
        // (Its curve on the side it ran up before first, for its two ways round its loops as before.)
        if ((s1 > s0) == g1)
          bld.UpdateEdge(ns, lf, lr, Ff, BRep_Tool::Tolerance(E));
        else
          bld.UpdateEdge(ns, lr, lf, Ff, BRep_Tool::Tolerance(E));
        bld.Range(ns, Ff, std::min(s0, s1), std::max(s0, s1));
        bld.SameParameter(ns, true);
        bld.SameRange(ns, true);
        pieces_of.Bind(E, {ns});
        touched.Add(of_owner[(size_t)o][0]);
        if (dbg)
          std::fprintf(stderr, "quadrics: repair: %d's seam run on to a new edge at %.4f %.4f %.4f\n", o, c3->Value(tm).X() * 1e3, c3->Value(tm).Y() * 1e3, c3->Value(tm).Z() * 1e3);
      }
    }
    // The touched faces made again: their edges (pieces in place of split ones, new ones), in loops.
    BRepTools_ReShape        re;
    std::vector<TopoDS_Edge> dropped;
    h2 = new BRepTools_History();
    // (A removed face's pieces made again as one, by the first.)
    for (int fi = 1; fi <= touched.Extent(); ++fi)
      if (const int o = owner.Find(touched(fi)); as_one(o))
        touched.Add(of_owner[(size_t)o][0]);
    for (int fi = 1; fi <= touched.Extent(); ++fi)
    {
      const TopoDS_Face F  = TopoDS::Face(touched(fi));
      const TopoDS_Face Ff = TopoDS::Face(F.Oriented(TopAbs_FORWARD));
      const int         o  = owner.Find(F);
      std::vector<TopoDS_Face> grp{F};
      if (as_one(o))
      {
        if (!of_owner[(size_t)o][0].IsSame(F))
          continue;
        grp = of_owner[(size_t)o];
        for (const TopoDS_Face& g : grp)
          if (g.Orientation() != F.Orientation())
            return fail("a removed face's pieces of the wall's end turned apart");
      }
      std::vector<TopoDS_Edge> use;
      for (const TopoDS_Face& g : grp)
        for (TopExp_Explorer x(TopoDS::Face(g.Oriented(TopAbs_FORWARD)), TopAbs_EDGE); x.More(); x.Next())
        {
          const TopoDS_Edge& e = TopoDS::Edge(x.Current());
          if (const std::vector<TopoDS_Edge>* ps = pieces_of.Seek(e))
          {
            for (const TopoDS_Edge& pe : *ps)
              use.push_back(TopoDS::Edge(pe.Oriented(e.Orientation())));
            continue;
          }
          use.push_back(e);
        }
      // (On a face round a seam, an edge's curve that jumps across it (SameParameter's re-projection, an input's own
      // curve ending on the seam's other side): made again from its points' feet, each kept on the side of the
      // last.)
      if (sf[(size_t)o].general && kept[(size_t)o])
      {
        double span_u = 0, span_v = 0;
        for (const TopoDS_Edge& e : use)
        {
          if (!BRep_Tool::IsClosed(e, Ff))
            continue;
          double                          e0, e1, g0, g1;
          const occ::handle<Geom2d_Curve> c1 = BRep_Tool::CurveOnSurface(TopoDS::Edge(e.Oriented(TopAbs_FORWARD)), Ff, e0, e1);
          const occ::handle<Geom2d_Curve> c2 = BRep_Tool::CurveOnSurface(TopoDS::Edge(e.Oriented(TopAbs_REVERSED)), Ff, g0, g1);
          if (c1.IsNull() || c2.IsNull())
            continue;
          const gp_Pnt2d d = gp_Pnt2d(c2->Value(e0).XY() - c1->Value(e0).XY());
          span_u           = std::max(span_u, std::abs(d.X()));
          span_v           = std::max(span_v, std::abs(d.Y()));
        }
        for (const TopoDS_Edge& e : use)
        {
          if ((span_u <= 0 && span_v <= 0) || BRep_Tool::IsClosed(e, Ff))
            continue;
          const TopoDS_Edge               ef = TopoDS::Edge(e.Oriented(TopAbs_FORWARD));
          double                          e0, e1, c0, c1;
          const occ::handle<Geom2d_Curve> ce = BRep_Tool::CurveOnSurface(ef, Ff, e0, e1);
          const occ::handle<Geom_Curve>   c3 = BRep_Tool::Curve(ef, c0, c1);
          if (ce.IsNull() || c3.IsNull())
            continue;
          bool jumps = false;
          for (int k = 1; k <= 32 && !jumps; ++k)
          {
            const gp_Pnt2d p0 = ce->Value(e0 + (e1 - e0) * (k - 1) / 32), p1 = ce->Value(e0 + (e1 - e0) * k / 32);
            jumps             = (span_u > 0 && std::abs(p1.X() - p0.X()) > 0.5 * span_u) || (span_v > 0 && std::abs(p1.Y() - p0.Y()) > 0.5 * span_v);
          }
          if (!jumps)
            continue;
          const int                                n = 32;
          NCollection_Array1<gp_Pnt2d>             uv(1, n + 1);
          NCollection_Array1<double>               pp(1, n + 1);
          const occ::handle<ShapeAnalysis_Surface> sas2 = new ShapeAnalysis_Surface(BRep_Tool::Surface(Ff));
          // (Along the curve from its middle, each foot from the last, both ways: the nearest foot by the face's edge
          // can lie on the surface's extension past it, and the end on the seam is the jump itself, its side a sign
          // at 1e-17: c2-rings-loft's ring built directly, in memory, against the same ring read back.)
          auto foot = [&](int k, const gp_Pnt2d& from) {
            const double w = c0 + (c1 - c0) * k / n;
            gp_Pnt2d     q = sas2->NextValueOfUV(from, c3->Value(w), 1e3 * tol);
            if (span_u > 0)
              q.SetX(q.X() + std::round((from.X() - q.X()) / span_u) * span_u);
            if (span_v > 0)
              q.SetY(q.Y() + std::round((from.Y() - q.Y()) / span_v) * span_v);
            uv(k + 1) = q;
            pp(k + 1) = w;
          };
          foot(n / 2, ce->Value(e0 + (e1 - e0) * 0.5));
          for (int k = n / 2 + 1; k <= n; ++k)
            foot(k, uv(k));
          for (int k = n / 2 - 1; k >= 0; --k)
            foot(k, uv(k + 2));
          occ::handle<TColgp_HArray1OfPnt2d> huv = new TColgp_HArray1OfPnt2d(uv);
          occ::handle<TColStd_HArray1OfReal> hpp = new TColStd_HArray1OfReal(pp);
          Geom2dAPI_Interpolate              fit2(huv, hpp, false, 1e-12);
          fit2.Perform();
          if (!fit2.IsDone())
            return fail("an edge's curve across a seam not made again");
          const occ::handle<Geom2d_Curve> nc2(fit2.Curve());
          bld.UpdateEdge(ef, nc2, Ff, BRep_Tool::Tolerance(e));
          bld.Range(ef, Ff, c0, c1);
          const occ::handle<Geom_Surface> Sx = BRep_Tool::Surface(Ff);
          double                          dev = 0;
          for (int k = 0; k <= 4 * n; ++k)
          {
            const double   w  = c0 + (c1 - c0) * k / (4 * n);
            const gp_Pnt2d q2 = nc2->Value(w);
            dev               = std::max(dev, Sx->Value(q2.X(), q2.Y()).Distance(c3->Value(w)));
          }
          if (1.5 * dev > BRep_Tool::Tolerance(e))
          {
            bld.UpdateEdge(ef, 1.5 * dev);
            for (TopExp_Explorer vx2(ef, TopAbs_VERTEX); vx2.More(); vx2.Next())
              if (BRep_Tool::Tolerance(TopoDS::Vertex(vx2.Current())) < 1.5 * dev)
                bld.UpdateVertex(TopoDS::Vertex(vx2.Current()), 1.5 * dev);
          }
          if (dbg)
            std::fprintf(stderr, "quadrics: repair: an edge's curve on %d made again across its seam (%g off)\n", o, dev);
        }
      }
      std::vector<TopoDS_Edge> fresh;
      for (const Made& m : made)
        if ((m.b == o || m.c == o) && of_owner[(size_t)o][0].IsSame(F))
          fresh.push_back(m.e);
      if (use.empty())
      {
        // (Nothing of it left: its offset lies inside the wall.)
        if (dbg)
          std::fprintf(stderr, "quadrics: repair: face of %d gone\n", o);
        TopoDS_Compound none;
        bld.MakeCompound(none);
        h2->Remove(F);
        re.Replace(F, none);
        continue;
      }
      // The new edges' way: out of the point where more edges come in than go out.
      auto start = [&](const TopoDS_Edge& e) { return TopExp::FirstVertex(e, true); };
      auto end   = [&](const TopoDS_Edge& e) { return TopExp::LastVertex(e, true); };
      // (Those meeting the edges already there first, at either end: a chain of new ones from where it leaves the old,
      // c2 shell-hang Shell 3's Part 2: three new edges on the step's offset from the round's to the end of its own.)
      {
        auto bal_at = [&](const TopoDS_Vertex& v) {
          int bal = 0;
          for (const TopoDS_Edge& e : use)
            bal += (end(e).IsSame(v) ? 1 : 0) - (start(e).IsSame(v) ? 1 : 0);
          return bal;
        };
        std::vector<char> done(fresh.size());
        for (size_t left = fresh.size(); left > 0;)
        {
          bool took = false;
          for (size_t k = 0; k < fresh.size(); ++k)
          {
            if (done[k])
              continue;
            const TopoDS_Edge& ne = fresh[k];
            const int          b0 = bal_at(TopExp::FirstVertex(ne)), b1 = bal_at(TopExp::LastVertex(ne));
            if (b0 == 0 && b1 == 0)
              continue;
            use.push_back(TopoDS::Edge(ne.Oriented(b0 > 0 || (b0 == 0 && b1 < 0) ? TopAbs_FORWARD : TopAbs_REVERSED)));
            done[k] = 1, --left, took = true;
          }
          if (took)
            continue;
          // (Meeting none: the way it was made.)
          for (size_t k = 0; k < fresh.size(); ++k)
            if (!done[k])
            {
              use.push_back(TopoDS::Edge(fresh[k].Oriented(TopAbs_REVERSED)));
              done[k] = 1, --left;
              break;
            }
        }
      }
      // Loops: each edge on to one starting where it ends.
      const occ::handle<Geom_Surface>       Sf0 = BRep_Tool::Surface(Ff);
      // (On a face closed round a seam but not periodic (an extended offset), back at the start a seam's two curves
      // apart: not round yet (34128's chamfer, its seam run on to a new edge, its rim still to come).)
      double seam_side = 0;
      for (const TopoDS_Edge& e : use)
        if (BRep_Tool::IsClosed(e, Ff))
        {
          double                          e0, e1;
          const occ::handle<Geom2d_Curve> c1 = BRep_Tool::CurveOnSurface(TopoDS::Edge(e.Oriented(TopAbs_FORWARD)), Ff, e0, e1);
          const occ::handle<Geom2d_Curve> c2 = BRep_Tool::CurveOnSurface(TopoDS::Edge(e.Oriented(TopAbs_REVERSED)), Ff, e0, e1);
          if (!c1.IsNull() && !c2.IsNull())
            seam_side = std::max(seam_side, c1->Value(e0).Distance(c2->Value(e0)));
        }
      std::vector<char>                     used(use.size());
      std::vector<std::vector<TopoDS_Edge>> loops;
      for (size_t s0 = 0; s0 < use.size(); ++s0)
      {
        if (used[s0])
          continue;
        std::vector<TopoDS_Edge> lp;
        size_t                   cur = s0;
        used[cur]                    = 1;
        lp.push_back(use[cur]);
        auto uv_at = [&](const TopoDS_Edge& e, bool at_start) {
          double                          e0, e1;
          const occ::handle<Geom2d_Curve> ce = BRep_Tool::CurveOnSurface(e, Ff, e0, e1);
          const bool                      rv = e.Orientation() == TopAbs_REVERSED;
          return ce.IsNull() ? gp_Pnt2d(1e300, 1e300) : ce->Value((at_start != rv) ? e0 : e1);
        };
        for (;;)
        {
          const TopoDS_Vertex v = end(use[cur]);
          // (Back at the start on the face too, on a periodic one: c2 shell-hang Shell 3's countersink cone, its rim
          // from the seam's vertex round to it a period on, the seam and the base still to come.)
          if (v.IsSame(start(lp.front())))
          {
            const gp_Pnt2d a = uv_at(use[cur], false), z = uv_at(lp.front(), true);
            const bool     off = (Sf0->IsUPeriodic() && std::abs(a.X() - z.X()) > 0.5 * Sf0->UPeriod()) || (Sf0->IsVPeriodic() && std::abs(a.Y() - z.Y()) > 0.5 * Sf0->VPeriod()) ||
                             (seam_side > 0 && a.Distance(z) > 0.5 * seam_side);
            if (!off || std::none_of(use.begin(), use.end(), [&](const TopoDS_Edge& e) { const size_t k = (size_t)(&e - use.data()); return !used[k] && start(e).IsSame(v); }))
              break;
          }
          // (Of the edges starting there, the one starting where this one ends on the face: a seam's two ways.)
          // (Never back down the seam just come up while another edge leaves there: c2 shell-hang Shell 3's countersink
          // cone, its rim's pieces starting a period off, traced as the seam both ways, the rim and the base apart.)
          const gp_Pnt2d here = uv_at(use[cur], false);
          size_t         nx   = use.size();
          double         best = 1e300;
          for (const bool back : {false, true})
          {
            for (size_t k = 0; k < use.size(); ++k)
              if (!used[k] && start(use[k]).IsSame(v) && back == use[k].IsSame(use[cur]) && uv_at(use[k], true).Distance(here) < best)
                nx = k, best = uv_at(use[k], true).Distance(here);
            if (nx < use.size())
              break;
          }
          if (nx == use.size())
          {
            // (A run of the face's own edges closing nowhere: what's left of it past a crossing, outside the wall, c2
            // shell-hang Part 3's wall on a removed chamfer its cavity doesn't reach. Not one of the new edges.)
            const bool old = std::none_of(lp.begin(), lp.end(), [&](const TopoDS_Edge& e) { return std::any_of(fresh.begin(), fresh.end(), [&](const TopoDS_Edge& f) { return f.IsSame(e); }); });
            if (!old)
              return fail("a face's loop doesn't close");
            if (dbg)
              std::fprintf(stderr, "quadrics: repair: a run of %zu edges on %d closing nowhere dropped\n", lp.size(), o);
            dropped.insert(dropped.end(), lp.begin(), lp.end());
            lp.clear();
            break;
          }
          used[nx] = 1;
          lp.push_back(use[nx]);
          cur = nx;
        }
        if (!lp.empty())
          loops.push_back(lp);
      }
      if (loops.empty())
        return fail("a face's loop doesn't close");
      // A free-form face's offset closed round a seam but not periodic (an extension runs on past its ends), its pieces
      // now on both sides of the seam: built on the face's own surface made periodic there, offset alike (the same
      // parameters, so the edges' curves carry over).
      TopoDS_Face      Fb = Ff;
      std::set<size_t> on_fb; // loops (by index) merged onto Fb
      {
        bool split_at_seam = false;
        for (size_t la = 0; la < loops.size() && !split_at_seam; ++la)
          for (const TopoDS_Edge& e : loops[la])
            if (BRep_Tool::IsClosed(e, Ff))
              for (size_t lb = la + 1; lb < loops.size() && !split_at_seam; ++lb)
                for (const TopoDS_Edge& e2 : loops[lb])
                  split_at_seam = split_at_seam || e2.IsSame(e);
        const occ::handle<Geom_Surface> S0 = BRep_Tool::Surface(Ff);
        occ::handle<Geom_BSplineSurface> own = occ::down_cast<Geom_BSplineSurface>(BRep_Tool::Surface(TopoDS::Face(faces(o))));
        if (split_at_seam && !S0->IsUPeriodic() && !S0->IsVPeriodic() && sf[(size_t)o].general && kept[(size_t)o] && !own.IsNull())
        {
          try
          {
            own = occ::down_cast<Geom_BSplineSurface>(own->Copy());
            // (Closed within a hair (its seam's first and last poles that far apart, c2-rings-loft's loft side): the
            // two rows made one, the edges' tolerances take the hair.)
            const double hair = 1e-5 * size;
            for (const bool in_u : {true, false})
            {
              if (in_u ? own->IsUClosed() : own->IsVClosed())
                continue;
              const int    n1 = in_u ? own->NbUPoles() : own->NbVPoles(), n2 = in_u ? own->NbVPoles() : own->NbUPoles();
              double       gap = 0;
              for (int k = 1; k <= n2; ++k)
                gap = std::max(gap, (in_u ? own->Pole(1, k) : own->Pole(k, 1)).Distance(in_u ? own->Pole(n1, k) : own->Pole(k, n1)));
              if (gap > hair)
                continue;
              // (Its weights too, for a rational surface: OCCT calls it closed only with both rows' alike.)
              bool alike = true;
              for (int k = 1; k <= n2 && own->IsURational() + own->IsVRational() > 0; ++k)
              {
                const double w1 = in_u ? own->Weight(1, k) : own->Weight(k, 1), w2 = in_u ? own->Weight(n1, k) : own->Weight(k, n1);
                alike           = alike && std::abs(w1 - w2) <= 1e-6 * std::max(std::abs(w1), std::abs(w2));
              }
              if (!alike)
                continue;
              for (int k = 1; k <= n2; ++k)
              {
                const gp_Pnt m((in_u ? own->Pole(1, k) : own->Pole(k, 1)).XYZ() * 0.5 + (in_u ? own->Pole(n1, k) : own->Pole(k, n1)).XYZ() * 0.5);
                const double w = own->IsURational() || own->IsVRational() ? 0.5 * ((in_u ? own->Weight(1, k) : own->Weight(k, 1)) + (in_u ? own->Weight(n1, k) : own->Weight(k, n1))) : 1.0;
                if (in_u)
                  own->SetPole(1, k, m, w), own->SetPole(n1, k, m, w);
                else
                  own->SetPole(k, 1, m, w), own->SetPole(k, n1, m, w);
              }
            }
            if (own->IsUClosed())
              own->SetUPeriodic();
            if (own->IsVClosed())
              own->SetVPeriodic();
            if (own->IsUPeriodic() || own->IsVPeriodic())
              bld.MakeFace(Fb, new Geom_OffsetSurface(own, sf[(size_t)o].d), BRep_Tool::Tolerance(Ff));
          }
          catch (const Standard_Failure&)
          {
            Fb = Ff;
          }
        }
      }
      // Two loops through one seam the two ways: the piece no longer goes round; one loop without the seam, the second
      // one's curves on the face a period on, to follow on from the first's.
      {
        const occ::handle<Geom_Surface> Sf = BRep_Tool::Surface(Fb);
        // (Closed but not periodic: the two pieces stay two faces, the seam between them.)
        for (bool merged = Sf->IsUPeriodic() || Sf->IsVPeriodic(); merged;)
        {
          merged = false;
          for (size_t la = 0; la < loops.size() && !merged; ++la)
            for (size_t ia = 0; ia < loops[la].size() && !merged; ++ia)
            {
              if (!BRep_Tool::IsClosed(loops[la][ia], Ff))
                continue;
              for (size_t lb = 0; lb < loops.size() && !merged; ++lb)
              {
                if (lb == la)
                  continue;
                for (size_t ib = 0; ib < loops[lb].size() && !merged; ++ib)
                {
                  if (!loops[lb][ib].IsSame(loops[la][ia]) || loops[lb][ib].Orientation() == loops[la][ia].Orientation())
                    continue;
                  // (The two loops' edges' curves onto the periodic surface, where it isn't the face's own.)
                  if (!Fb.IsSame(Ff))
                  {
                    for (const size_t l : {la, lb})
                      for (const TopoDS_Edge& e : loops[l])
                      {
                        const TopoDS_Edge               ef = TopoDS::Edge(e.Oriented(TopAbs_FORWARD));
                        double                          e0, e1;
                        const occ::handle<Geom2d_Curve> c1 = BRep_Tool::CurveOnSurface(ef, Ff, e0, e1);
                        if (c1.IsNull())
                          return fail("a loop's edge without its curve on the face");
                        if (BRep_Tool::IsClosed(ef, Ff))
                          bld.UpdateEdge(ef, c1, BRep_Tool::CurveOnSurface(TopoDS::Edge(ef.Reversed()), Ff, e0, e1), Fb, BRep_Tool::Tolerance(ef));
                        else
                          bld.UpdateEdge(ef, c1, Fb, BRep_Tool::Tolerance(ef));
                        bld.Range(ef, Fb, e0, e1);
                        // (Just past the face's own end the periodic surface isn't the extension the offset ran on:
                        // the edge's tolerance takes the difference.)
                        const occ::handle<Geom_Surface> s1 = BRep_Tool::Surface(Ff), s2b = BRep_Tool::Surface(Fb);
                        double                          w  = 0;
                        for (int k = 0; k <= 32; ++k)
                        {
                          const gp_Pnt2d q2 = c1->Value(e0 + (e1 - e0) * k / 32);
                          w                 = std::max(w, s1->Value(q2.X(), q2.Y()).Distance(s2b->Value(q2.X(), q2.Y())));
                        }
                        if (w > 0.1 * thickness)
                          return fail("a face's own surface far from its offset's extension");
                        if (BRep_Tool::Tolerance(ef) < BRep_Tool::Tolerance(ef) + 1.5 * w && w > 0)
                        {
                          bld.UpdateEdge(ef, BRep_Tool::Tolerance(ef) + 1.5 * w);
                          for (TopExp_Explorer vx2(ef, TopAbs_VERTEX); vx2.More(); vx2.Next())
                            if (BRep_Tool::Tolerance(TopoDS::Vertex(vx2.Current())) < BRep_Tool::Tolerance(ef))
                              bld.UpdateVertex(TopoDS::Vertex(vx2.Current()), BRep_Tool::Tolerance(ef));
                        }
                      }
                    on_fb.insert(la);
                  }
                  std::vector<TopoDS_Edge> A, B;
                  for (size_t k = 1; k < loops[la].size(); ++k)
                    A.push_back(loops[la][(ia + k) % loops[la].size()]);
                  for (size_t k = 1; k < loops[lb].size(); ++k)
                    B.push_back(loops[lb][(ib + k) % loops[lb].size()]);
                  if (A.empty() || B.empty())
                    return fail("a seam's loop of nothing else");
                  // (A's last end and B's first start in the face's parameters: B's curves moved by whole periods.)
                  auto uv_end = [&](const TopoDS_Edge& e, bool at_start) {
                    double                          e0, e1;
                    const occ::handle<Geom2d_Curve> ce = BRep_Tool::CurveOnSurface(e, Fb, e0, e1);
                    const bool                      rev = e.Orientation() == TopAbs_REVERSED;
                    return ce->Value((at_start != rev) ? e0 : e1);
                  };
                  const gp_Pnt2d qa = uv_end(A.back(), false), qb = uv_end(B.front(), true);
                  const double   du = Sf->IsUPeriodic() ? std::round((qa.X() - qb.X()) / Sf->UPeriod()) * Sf->UPeriod() : 0;
                  const double   dv = Sf->IsVPeriodic() ? std::round((qa.Y() - qb.Y()) / Sf->VPeriod()) * Sf->VPeriod() : 0;
                  if (du != 0 || dv != 0)
                    for (const TopoDS_Edge& e : B)
                    {
                      double                          e0, e1;
                      const occ::handle<Geom2d_Curve> ce = BRep_Tool::CurveOnSurface(TopoDS::Edge(e.Oriented(TopAbs_FORWARD)), Fb, e0, e1);
                      if (ce.IsNull() || BRep_Tool::IsClosed(e, Fb))
                        return fail("a seam's loop with a seam of its own");
                      const occ::handle<Geom2d_Curve> moved = occ::down_cast<Geom2d_Curve>(ce->Translated(gp_Vec2d(du, dv)));
                      bld.UpdateEdge(TopoDS::Edge(e.Oriented(TopAbs_FORWARD)), moved, Fb, BRep_Tool::Tolerance(e));
                      bld.Range(TopoDS::Edge(e.Oriented(TopAbs_FORWARD)), Fb, e0, e1);
                    }
                  A.insert(A.end(), B.begin(), B.end());
                  loops[la] = A;
                  loops.erase(loops.begin() + (long)lb);
                  {
                    std::set<size_t> moved;
                    for (const size_t l : on_fb)
                      if (l != lb)
                        moved.insert(l > lb ? l - 1 : l);
                    moved.insert(la > lb ? la - 1 : la);
                    on_fb = moved;
                  }
                  merged = true;
                }
              }
            }
        }
      }
      // On a periodic surface each loop's curves a whole period on where they don't follow on from the one before (new
      // edges' curves fall either side of where the parameter wraps: c2-rings-loft's bore band at 9.6 mm).
      for (size_t li = 0; li < loops.size(); ++li)
      {
        const TopoDS_Face&              Fl = on_fb.count(li) ? Fb : Ff;
        const occ::handle<Geom_Surface> Sl = BRep_Tool::Surface(Fl);
        if (!Sl->IsUPeriodic() && !Sl->IsVPeriodic())
          continue;
        auto ends = [&](const TopoDS_Edge& e, gp_Pnt2d& a, gp_Pnt2d& z) {
          double                          e0, e1;
          const occ::handle<Geom2d_Curve> ce = BRep_Tool::CurveOnSurface(e, Fl, e0, e1);
          if (ce.IsNull())
            return false;
          const bool rev = e.Orientation() == TopAbs_REVERSED;
          a = ce->Value(rev ? e1 : e0), z = ce->Value(rev ? e0 : e1);
          return true;
        };
        gp_Pnt2d a, z, last;
        if (loops[li].empty() || !ends(loops[li][0], a, last))
          continue;
        for (size_t k = 1; k < loops[li].size(); ++k)
        {
          const TopoDS_Edge& e = loops[li][k];
          if (!ends(e, a, z))
            break;
          const double du = Sl->IsUPeriodic() ? std::round((last.X() - a.X()) / Sl->UPeriod()) * Sl->UPeriod() : 0;
          const double dv = Sl->IsVPeriodic() ? std::round((last.Y() - a.Y()) / Sl->VPeriod()) * Sl->VPeriod() : 0;
          last = gp_Pnt2d(z.X() + du, z.Y() + dv);
          if ((du == 0 && dv == 0) || BRep_Tool::IsClosed(e, Fl))
            continue;
          const TopoDS_Edge               ef = TopoDS::Edge(e.Oriented(TopAbs_FORWARD));
          double                          e0, e1;
          const occ::handle<Geom2d_Curve> ce = BRep_Tool::CurveOnSurface(ef, Fl, e0, e1);
          bld.UpdateEdge(ef, occ::down_cast<Geom2d_Curve>(ce->Translated(gp_Vec2d(du, dv))), Fl, BRep_Tool::Tolerance(ef));
          bld.Range(ef, Fl, e0, e1);
        }
      }
      // Outer loops (going round anticlockwise in the face's parameters) and the holes inside them.
      struct Loop
      {
        std::vector<gp_Pnt2d> poly;
        double                area;
        TopoDS_Wire           w;
        bool                  on_fb = false;
      };
      std::vector<Loop> ls;
      for (size_t li = 0; li < loops.size(); ++li)
      {
        const auto&        lp = loops[li];
        const TopoDS_Face& Fl = on_fb.count(li) ? Fb : Ff;
        Loop               L;
        L.on_fb               = on_fb.count(li) > 0;
        bld.MakeWire(L.w);
        for (const TopoDS_Edge& e : lp)
        {
          bld.Add(L.w, e);
          double                          e0, e1;
          const occ::handle<Geom2d_Curve> ce = BRep_Tool::CurveOnSurface(e, Fl, e0, e1);
          if (ce.IsNull())
            return fail("a loop's edge without its curve on the face");
          const bool rev = e.Orientation() == TopAbs_REVERSED;
          for (int k = 0; k < 16; ++k)
            L.poly.push_back(ce->Value(rev ? e1 - (e1 - e0) * k / 16 : e0 + (e1 - e0) * k / 16));
        }
        L.w.Closed(true);
        L.area = 0;
        for (size_t k = 0; k < L.poly.size(); ++k)
        {
          const gp_Pnt2d& a = L.poly[k];
          const gp_Pnt2d& b = L.poly[(k + 1) % L.poly.size()];
          L.area += 0.5 * (a.X() * b.Y() - b.X() * a.Y());
        }
        // (Outer or a hole by whether the loop alone bounds a face holding no far point: the area in the parameters
        // misleads across a periodic surface's seam.)
        {
          TopLoc_Location                 lloc;
          const occ::handle<Geom_Surface> lS = BRep_Tool::Surface(Fl, lloc);
          TopoDS_Face                     one;
          bld.MakeFace(one, lS, lloc, BRep_Tool::Tolerance(Fl));
          bld.Add(one, L.w);
          L.area = std::abs(L.area) * (ShapeAnalysis::IsOuterBound(one) ? 1 : -1);
        }
        ls.push_back(L);
      }
      auto inside2d = [](const std::vector<gp_Pnt2d>& poly, const gp_Pnt2d& p) {
        bool c = false;
        for (size_t i = 0, j = poly.size() - 1; i < poly.size(); j = i++)
          if (((poly[i].Y() > p.Y()) != (poly[j].Y() > p.Y())) && p.X() < (poly[j].X() - poly[i].X()) * (p.Y() - poly[i].Y()) / (poly[j].Y() - poly[i].Y()) + poly[i].X())
            c = !c;
        return c;
      };
      std::vector<size_t> outers;
      for (size_t k = 0; k < ls.size(); ++k)
        if (ls[k].area > 0)
          outers.push_back(k);
      if (outers.empty())
        return fail("a face made again without an outer loop");
      std::vector<TopoDS_Face> nfs(outers.size());
      for (size_t k = 0; k < outers.size(); ++k)
      {
        TopLoc_Location                 kloc;
        const occ::handle<Geom_Surface> kS = BRep_Tool::Surface(ls[outers[k]].on_fb ? Fb : Ff, kloc);
        bld.MakeFace(nfs[k], kS, kloc, BRep_Tool::Tolerance(Ff));
        bld.Add(nfs[k], ls[outers[k]].w);
      }
      for (size_t k = 0; k < ls.size(); ++k)
      {
        if (ls[k].area > 0)
          continue;
        size_t best = outers.size();
        for (size_t m = 0; m < outers.size(); ++m)
          if (ls[outers[m]].on_fb == ls[k].on_fb && inside2d(ls[outers[m]].poly, ls[k].poly[0]) && (best == outers.size() || ls[outers[m]].area < ls[outers[best]].area))
            best = m;
        if (best == outers.size())
          return fail("a hole in no outer loop");
        bld.Add(nfs[best], ls[k].w);
      }
      TopoDS_Compound cf;
      bld.MakeCompound(cf);
      for (TopoDS_Face& nf2 : nfs)
      {
        const TopoDS_Face of2 = TopoDS::Face(nf2.Oriented(F.Orientation()));
        bld.Add(cf, of2);
        for (const TopoDS_Face& g : grp)
          h2->AddModified(g, of2);
        if (const Source* s = sources.Seek(F))
          sources.Bind(of2, *s);
      }
      if (dbg)
        std::fprintf(stderr, "quadrics: repair: face of %d in %zu pieces from %zu loops (%zu as one)\n", o, nfs.size(), ls.size(), grp.size());
      re.Replace(F, cf);
      for (size_t k = 1; k < grp.size(); ++k)
      {
        TopoDS_Compound none;
        bld.MakeCompound(none);
        re.Replace(grp[k], none);
      }
    }
    // An untouched face's inner loop made of edges dropped from the faces beside it: gone with them (c2 shell-hang Part 3,
    // the opening on a removed chamfer its cavity doesn't reach).
    if (!dropped.empty())
    {
      auto gone = [&](const TopoDS_Edge& e) {
        auto in_dropped = [&](const TopoDS_Edge& x) { return std::any_of(dropped.begin(), dropped.end(), [&](const TopoDS_Edge& d) { return d.IsSame(x); }); };
        if (in_dropped(e))
          return true;
        const std::vector<TopoDS_Edge>* ps = pieces_of.Seek(e);
        return ps && !ps->empty() && std::all_of(ps->begin(), ps->end(), in_dropped);
      };
      for (TopoDS_Iterator it(in, false); it.More(); it.Next())
      {
        const TopoDS_Face F = TopoDS::Face(it.Value());
        if (touched.Contains(F))
          continue;
        const TopoDS_Face Ff = TopoDS::Face(F.Oriented(TopAbs_FORWARD));
        const TopoDS_Wire ow = BRepTools::OuterWire(Ff);
        std::vector<TopoDS_Wire> keep;
        bool                     cut = false;
        for (TopoDS_Iterator wi(Ff, false); wi.More(); wi.Next())
        {
          const TopoDS_Wire w   = TopoDS::Wire(wi.Value());
          bool              all = !w.IsSame(ow);
          for (TopExp_Explorer x(w, TopAbs_EDGE); x.More() && all; x.Next())
            all = gone(TopoDS::Edge(x.Current()));
          if (all)
            cut = true;
          else
            keep.push_back(w);
        }
        if (!cut)
          continue;
        TopLoc_Location                 kloc;
        const occ::handle<Geom_Surface> kS = BRep_Tool::Surface(Ff, kloc);
        TopoDS_Face                     nf3;
        bld.MakeFace(nf3, kS, kloc, BRep_Tool::Tolerance(Ff));
        for (const TopoDS_Wire& w : keep)
          bld.Add(nf3, w);
        const TopoDS_Face of3 = TopoDS::Face(nf3.Oriented(F.Orientation()));
        h2->AddModified(F, of3);
        if (const Source* s = sources.Seek(F))
          sources.Bind(of3, *s);
        if (dbg)
          std::fprintf(stderr, "quadrics: repair: an inner loop of %d gone with the edges dropped beside it\n", owner.Find(F));
        re.Replace(F, of3);
      }
    }
    rlap("faces");
    TopoDS_Shape r = re.Apply(in);
    // Two edges meeting at a vertex of theirs alone, between the same two faces (a seam's end, once the pieces on its
    // two sides are one face): one edge, their curves joined.
    {
      ShapeAncMap ve3, ef3;
      TopExp::MapShapesAndUniqueAncestors(r, TopAbs_VERTEX, TopAbs_EDGE, ve3);
      TopExp::MapShapesAndUniqueAncestors(r, TopAbs_EDGE, TopAbs_FACE, ef3);
      BRepTools_ReShape re2;
      ShapeIMap         used;
      for (int k = 1; k <= ve3.Extent(); ++k)
      {
        if (ve3(k).Extent() != 2)
          continue;
        const TopoDS_Vertex& V  = TopoDS::Vertex(ve3.FindKey(k));
        const TopoDS_Edge    e1 = TopoDS::Edge(ve3(k).First().Oriented(TopAbs_FORWARD)), e2 = TopoDS::Edge(ve3(k).Last().Oriented(TopAbs_FORWARD));
        if (e1.IsSame(e2) || used.Contains(e1) || used.Contains(e2) || BRep_Tool::Degenerated(e1) || BRep_Tool::Degenerated(e2))
          continue;
        const ShapeList& f1 = ef3.FindFromKey(e1);
        const ShapeList& f2 = ef3.FindFromKey(e2);
        if (f1.Extent() != 2 || f2.Extent() != 2 || !((f1.First().IsSame(f2.First()) && f1.Last().IsSame(f2.Last())) || (f1.First().IsSame(f2.Last()) && f1.Last().IsSame(f2.First()))))
          continue;
        // (Each way round so that the first ends at V and the second starts there.)
        const bool r1 = !TopExp::LastVertex(e1).IsSame(V), r2 = !TopExp::FirstVertex(e2).IsSame(V);
        double     a1, b1, a2, b2;
        const occ::handle<Geom_Curve> g1 = BRep_Tool::Curve(e1, a1, b1), g2 = BRep_Tool::Curve(e2, a2, b2);
        if (g1.IsNull() || g2.IsNull())
          continue;
        auto bs3 = [](const occ::handle<Geom_Curve>& g, double a, double b, bool rev) {
          occ::handle<Geom_BSplineCurve> c = GeomConvert::CurveToBSplineCurve(new Geom_TrimmedCurve(g, a, b));
          if (rev)
            c->Reverse();
          return c;
        };
        GeomConvert_CompCurveToBSplineCurve j3(bs3(g1, a1, b1, r1));
        const double                        tj = std::max({BRep_Tool::Tolerance(e1), BRep_Tool::Tolerance(e2), BRep_Tool::Tolerance(V)});
        if (!j3.Add(bs3(g2, a2, b2, r2), 2 * tj))
          continue;
        const occ::handle<Geom_BSplineCurve> c3 = j3.BSplineCurve();
        const TopoDS_Vertex v0 = r1 ? TopExp::LastVertex(e1) : TopExp::FirstVertex(e1), v1 = r2 ? TopExp::FirstVertex(e2) : TopExp::LastVertex(e2);
        BRepBuilderAPI_MakeEdge mk(c3, v0, v1, c3->FirstParameter(), c3->LastParameter());
        if (!mk.IsDone())
          continue;
        TopoDS_Edge ne = mk.Edge();
        bool        ok = true;
        for (const TopoDS_Shape& Fs : {f1.First(), f1.Last()})
        {
          const TopoDS_Face Fj = TopoDS::Face(Fs.Oriented(TopAbs_FORWARD));
          double            p0, p1, q0, q1;
          const occ::handle<Geom2d_Curve> h1 = BRep_Tool::CurveOnSurface(e1, Fj, p0, p1), h2c = BRep_Tool::CurveOnSurface(e2, Fj, q0, q1);
          if (h1.IsNull() || h2c.IsNull() || BRep_Tool::IsClosed(e1, Fj) || BRep_Tool::IsClosed(e2, Fj))
          {
            ok = false;
            break;
          }
          // (Its points' places on the face, each from the last from the first edge's start, interpolated at the
          // joined curve's parameters.)
          TopLoc_Location                          jl;
          const occ::handle<Geom_Surface>          Sj  = BRep_Tool::Surface(Fj, jl);
          const occ::handle<ShapeAnalysis_Surface> saj = new ShapeAnalysis_Surface(Sj);
          const int                                n   = 48;
          NCollection_Array1<gp_Pnt2d>             uvj(1, n + 1);
          NCollection_Array1<double>               ppj(1, n + 1);
          const double                             j0 = c3->FirstParameter(), j1 = c3->LastParameter();
          for (int k = 0; k <= n; ++k)
          {
            const double w = j0 + (j1 - j0) * k / n;
            gp_Pnt2d q = k == 0 ? h1->Value(r1 ? p1 : p0) : uvj(k);
            if (k > 0 && !quad::bounded_foot(Sj, c3->Value(w).XYZ(), q))
              q = saj->NextValueOfUV(uvj(k), c3->Value(w), 1e3 * tol);
            // (Continuous through a period.)
            if (k > 0 && Sj->IsUPeriodic())
              q.SetX(q.X() + std::round((uvj(k).X() - q.X()) / Sj->UPeriod()) * Sj->UPeriod());
            if (k > 0 && Sj->IsVPeriodic())
              q.SetY(q.Y() + std::round((uvj(k).Y() - q.Y()) / Sj->VPeriod()) * Sj->VPeriod());
            uvj(k + 1) = q;
            ppj(k + 1) = w;
          }
          Geom2dAPI_Interpolate fj(new TColgp_HArray1OfPnt2d(uvj), new TColStd_HArray1OfReal(ppj), false, 1e-12);
          fj.Perform();
          if (!fj.IsDone() || !jl.IsIdentity())
          {
            ok = false;
            break;
          }
          const occ::handle<Geom2d_Curve> pj(fj.Curve());
          double                          dev = 0;
          for (int k = 0; k <= 4 * n; ++k)
          {
            const double   w = j0 + (j1 - j0) * k / (4 * n);
            const gp_Pnt2d q = pj->Value(w);
            dev              = std::max(dev, Sj->Value(q.X(), q.Y()).Distance(c3->Value(w)));
          }
          if (dev > 1e-2 * thickness)
          {
            ok = false;
            break;
          }
          bld.UpdateEdge(ne, pj, Fj, std::max(tj, 1.5 * dev));
          bld.Range(ne, Fj, j0, j1);
          if (1.5 * dev > BRep_Tool::Tolerance(ne))
            bld.UpdateEdge(ne, 1.5 * dev);
        }
        if (!ok)
          continue;
        bld.SameParameter(ne, true);
        bld.SameRange(ne, true);
        for (TopExp_Explorer vx2(ne, TopAbs_VERTEX); vx2.More(); vx2.Next())
          if (BRep_Tool::Tolerance(TopoDS::Vertex(vx2.Current())) < BRep_Tool::Tolerance(ne))
            bld.UpdateVertex(TopoDS::Vertex(vx2.Current()), BRep_Tool::Tolerance(ne));
        // (In place of the first the way it ran; the second gone.)
        re2.Replace(e1, r1 ? TopoDS::Edge(ne.Reversed()) : ne);
        re2.Remove(e2);
        used.Add(e1);
        used.Add(e2);
        if (dbg)
        {
          const gp_Pnt q = BRep_Tool::Pnt(V);
          std::fprintf(stderr, "quadrics: repair: two edges joined at %.4f %.4f %.4f\n", q.X() * 1e3, q.Y() * 1e3, q.Z() * 1e3);
        }
      }
      if (used.Extent() > 0)
      {
        r = re2.Apply(r);
        h2->Merge(re2.History());
        SourceMap moved;
        for (SourceMap::Iterator it(sources); it.More(); it.Next())
        {
          const TopoDS_Shape nw = re2.Value(it.Key());
          if (!nw.IsNull() && !nw.IsSame(it.Key()))
            moved.Bind(nw, it.Value());
        }
        for (SourceMap::Iterator it(moved); it.More(); it.Next())
          sources.Bind(it.Key(), it.Value());
      }
    }
    rlap("joins");
    bld.MakeShell(fixed);
    for (TopExp_Explorer x(r, TopAbs_FACE); x.More(); x.Next())
      bld.Add(fixed, x.Current());
    fixed.Closed(true);
    return true;
  };
  // A removed plane's rim whose offset loop crosses its own: a kept face meets it concavely, its offset landing past the
  // removed face's end (1b21da33's strip, a step's lower top). Split where the loops cross: the rim is the face less the
  // offset loop; the offset loop less the face a face of its own, facing the cavity (the kept face's wall's end).
  for (const TopoDS_Face& R : plane_rims)
    quad::split_crossed_rim(shell, R, edges, h, outward, 10 * tol);
  for (const TopoDS_Face& R : loop_rims)
    quad::split_looped_rim(shell, R, h, 10 * tol);
  shell.Closed(true);
  TopoDS_Solid outer_wall;
  bld.MakeSolid(outer_wall);
  bld.Add(outer_wall, shell.Oriented(old_shell.Orientation()));
  if (hollow)
  {
    void_shell.Closed(true);
    bld.Add(outer_wall, void_shell.Oriented(old_shell.Orientation()));
  }
  TopoDS_Shape wall = outer_wall;
  HHist        h2;
  // (Checked once, again only when repaired: the wall checked twice was a tenth of cf-snap-hook's Shell 1.)
  const auto checked = [](const TopoDS_Shape& s) {
    int n = 0;
    for (TopExp_Explorer x(s, TopAbs_FACE); x.More() && n <= 16; x.Next())
      ++n;
    return std::make_unique<BRepCheck_Analyzer>(s, true, n > 16);
  };
  std::unique_ptr<BRepCheck_Analyzer> wan = checked(wall);
  if (!wan->IsValid() && !outward && !hollow)
  {
    TopoDS_Shell fixed;
    bool         ok = false;
    try
    {
      ok = repair(shell, fixed, h2);
    }
    catch (const Standard_Failure& e)
    {
      if (dbg)
        std::fprintf(stderr, "quadrics: repair: %s %s\n", typeid(e).name(), e.GetMessageString());
    }
    if (ok)
    {
      // (In as many shells as its faces fall into: crossing walls can close the cavity off from an opening too small
      // for it, a void inside the wall (c2 shell-hang Shell 3 Part 3's 46 mm² chamfer, live 183072.29 mm³).)
      TopoDS_Solid sol;
      bld.MakeSolid(sol);
      {
        ShapeAncMap ef4;
        TopExp::MapShapesAndUniqueAncestors(fixed, TopAbs_EDGE, TopAbs_FACE, ef4);
        ShapeIMap fs4;
        TopExp::MapShapes(fixed, TopAbs_FACE, fs4);
        std::vector<int> part(static_cast<size_t>(fs4.Extent()) + 1, 0);
        int              np = 0;
        for (int k = 1; k <= fs4.Extent(); ++k)
        {
          if (part[(size_t)k] != 0)
            continue;
          part[(size_t)k] = ++np;
          std::vector<int> todo{k};
          while (!todo.empty())
          {
            const int f = todo.back();
            todo.pop_back();
            for (TopExp_Explorer x(fs4(f), TopAbs_EDGE); x.More(); x.Next())
              for (ShapeList::Iterator it(ef4.FindFromKey(x.Current())); it.More(); it.Next())
              {
                const int g = fs4.FindIndex(it.Value());
                if (g > 0 && part[(size_t)g] == 0)
                  part[(size_t)g] = np, todo.push_back(g);
              }
          }
        }
        if (dbg && np > 1)
          std::fprintf(stderr, "quadrics: repair: the wall in %d shells\n", np);
        for (int q = 1; q <= np; ++q)
        {
          TopoDS_Shell sh;
          bld.MakeShell(sh);
          for (TopExp_Explorer x(fixed, TopAbs_FACE); x.More(); x.Next())
            if (part[(size_t)fs4.FindIndex(x.Current())] == q)
              bld.Add(sh, x.Current());
          sh.Closed(true);
          bld.Add(sol, sh.Oriented(old_shell.Orientation()));
        }
      }
      wall = sol;
      wan  = checked(wall);
      lap("repair");
    }
  }
  HHist h3;
  if (!wan->IsValid() && h2.IsNull())
  {
    TopoDS_Shape clear;
    if (quad::clear_seams(wall, clear, h3))
    {
      wall = clear;
      wan  = checked(wall);
      SourceMap moved;
      for (SourceMap::Iterator it(sources); it.More(); it.Next())
        for (ShapeList::Iterator m(h3->Modified(it.Key())); m.More(); m.Next())
          moved.Bind(m.Value(), it.Value());
      for (SourceMap::Iterator it(moved); it.More(); it.Next())
        sources.Bind(it.Key(), it.Value());
    }
    else
      h3.Nullify();
  }
  if (!wan->IsValid())
  {
    if (const char* dir = std::getenv("NOSHAPE_SHELL_DUMP"))
      BRepTools::Write(wall, (std::string(dir) + "/quadrics-invalid.brep").c_str());
    if (dbg)
      for (const TopAbs_ShapeEnum k : {TopAbs_VERTEX, TopAbs_EDGE, TopAbs_WIRE, TopAbs_FACE, TopAbs_SHELL})
        for (TopExp_Explorer x(wall, k); x.More(); x.Next())
        {
          const occ::handle<BRepCheck_Result> r = wan->Result(x.Current());
          if (r.IsNull())
            continue;
          Bnd_Box bb;
          BRepBndLib::Add(x.Current(), bb);
          const gp_Pnt c = bb.IsVoid() ? gp_Pnt() : gp_Pnt((bb.CornerMin().XYZ() + bb.CornerMax().XYZ()) / 2);
          for (const BRepCheck_Status st : r->Status())
            if (st != BRepCheck_NoError)
              std::fprintf(stderr, "quadrics: kind %d status %d at %g %g %g\n", (int)k, (int)st, c.X(), c.Y(), c.Z());
          for (r->InitContextIterator(); r->MoreShapeInContext(); r->NextShapeInContext())
            for (const BRepCheck_Status st : r->StatusOnShape())
              if (st != BRepCheck_NoError)
              {
                Bnd_Box cb;
                BRepBndLib::Add(r->ContextualShape(), cb);
                const gp_Pnt cc = cb.IsVoid() ? gp_Pnt() : gp_Pnt((cb.CornerMin().XYZ() + cb.CornerMax().XYZ()) / 2);
                const int    surf = r->ContextualShape().ShapeType() == TopAbs_FACE ? (int)BRepAdaptor_Surface(TopoDS::Face(r->ContextualShape())).GetType() : -1;
                std::fprintf(stderr, "quadrics: kind %d status %d in context (%d, surface %d at %.3f %.3f %.3f mm) at %g %g %g\n", (int)k, (int)st, (int)r->ContextualShape().ShapeType(), surf, cc.X() * 1e3, cc.Y() * 1e3, cc.Z() * 1e3, c.X(), c.Y(), c.Z());
              }
        }
    return no("the wall is invalid");
  }
  lap("check");
  // The offsets' crossings checked beside the wall's volume, its thin check and its runs' edges joined, which only read
  // the wall (the check was 35-49 of c2-impeller-loft's Shell Gehaeuse's ~120 ms, the others ~25); their verdicts then
  // in that order, the joined wall taken past them.
  bool               crossing = false, thin = false;
  double             vw = 0, vs = 0;
  TopoDS_Shape       joined_wall;
  HHist              hu;
  SourceMap          moved;
  int                reached = 0; // the steps beside the check begun: 1 volumes, 2 thin check, 3 runs
  std::exception_ptr failed[2];
  OSD_Parallel::For(0, 2, [&](int part) {
    try
    {
      if (part == 0)
      {
        {
          // Only where an offset takes part: the part's own shapes can touch within their tolerances (Shell 4's two
          // vertices 0.1 mm apart, one 0.1 mm loose), and checking them took Shell 4 0.5 s.
          ShapeIMap in;
          TopExp::MapShapes(so, in);
          // (A kept face's long edges (past 20 walls) against its own offset, measured: farther apart than a tenth of the
          // wall, no crossing. A short edge's intersection is quicker than its distance.)
          quad::EdgeFace own_offset;
          for (TopExp_Explorer xf(wall, TopAbs_FACE); xf.More(); xf.Next())
            if (const Source* src = sources.Seek(xf.Current()); src != nullptr && !src->face.IsNull())
              for (TopExp_Explorer xe(src->face, TopAbs_EDGE); xe.More(); xe.Next())
              {
                const TopoDS_Edge& E = TopoDS::Edge(xe.Current());
                if (BRep_Tool::Degenerated(E))
                  continue;
                BRepAdaptor_Curve c(E);
                if (GCPnts_AbscissaPoint::Length(c) > 20 * thickness)
                  own_offset.insert({E.TShape().get(), xf.Current().TShape().get()});
              }
          quad::NewPairsCheckerSI checker(in, 0.1 * thickness, own_offset);
          // (The wall's shells, not its solid: no solid takes part up to edges against faces, and boxing one classified
          // a point in it, a fifth of the check's setup.)
          NCollection_List<TopoDS_Shape> args;
          BRep_Builder                   bb;
          TopoDS_Compound                shells;
          bb.MakeCompound(shells);
          for (TopExp_Explorer xs(wall, TopAbs_SHELL); xs.More(); xs.Next())
            bb.Add(shells, xs.Current());
          args.Append(shells);
          checker.SetArguments(args);
          checker.SetNonDestructive(true);
          checker.SetRunParallel(true);
          // (Up to edges against faces: an offset crossing another shows as the one's edge through the other; the faces'
          // own intersections, B-spline offsets', were most of the check: c2-rings-loft's 0.7 s.)
          checker.SetLevelOfCheck(4);
          checker.Perform();
          const BOPDS_DS& ds       = *checker.PDS();
          for (NCollection_Map<BOPDS_Pair>::Iterator it(ds.Interferences()); it.More(); it.Next())
          {
            int n1, n2;
            it.Value().Indices(n1, n2);
            if (ds.IsNewShape(n1) || ds.IsNewShape(n2) || (in.Contains(ds.Shape(n1)) && in.Contains(ds.Shape(n2))))
              continue;
            crossing = true;
            if (dbg)
              for (const int n : {n1, n2})
              {
                Bnd_Box bb;
                BRepBndLib::Add(ds.Shape(n), bb);
                const gp_Pnt c = bb.IsVoid() ? gp_Pnt() : gp_Pnt((bb.CornerMin().XYZ() + bb.CornerMax().XYZ()) / 2);
                std::fprintf(stderr, "quadrics: interference [type %d at %.3f %.3f %.3f]\n", (int)ds.Shape(n).ShapeType(), c.X() * 1e3, c.Y() * 1e3, c.Z() * 1e3);
              }
          }
        }
        return;
      }
      reached = 1;
      vw = rough_volume_by_faces(wall);
      vs = rough_volume_by_faces(so);
      if (!(vw > 0) || !(outward || vw <= vs * (1 + 1e-3)))
        return;
      reached = 2;
      // A repaired wall no thinner than it should be: a point half a wall in from each kept face, where it is in the part,
      // is in the wall (core's review: a piece the repair dropped wrongly leaves a valid wall too small).
      if (!h2.IsNull())
      {
        BRepClass3d_SolidClassifier in_part(so), in_wall(wall);
        for (int i = 1; i <= nf; ++i)
        {
          if (!kept[(size_t)i])
            continue;
          const TopoDS_Face& f = TopoDS::Face(faces(i));
          gp_Pnt             q;
          gp_Pnt2d           uv;
          if (BOPTools_AlgoTools3D::PointInFace(f, q, uv, new IntTools_Context()) != 0)
            continue;
          // (The wall first: a point outside it is rare, the part's classifier then; each ~0.5 ms on 34128's B-splines.)
          const gp_XYZ p = q.XYZ() - normal_at(f, q).XYZ() * (0.5 * thickness);
          in_wall.Perform(gp_Pnt(p), 1e3 * tol);
          if (in_wall.State() != TopAbs_OUT)
            continue;
          in_part.Perform(gp_Pnt(p), 1e3 * tol);
          if (in_part.State() == TopAbs_IN)
          {
            if (dbg)
              std::fprintf(stderr, "quadrics: half a wall in from face %d, at %.4f %.4f %.4f, not in the wall\n", i, p.X() * 1e3, p.Y() * 1e3, p.Z() * 1e3);
            thin = true;
            break;
          }
        }
      }
      if (thin)
        return;
      reached = 3;
      // (One edge for each run of offset edges between the same two faces, as live (the impeller loft's offset circle
      // and D: live's JKN and JKB): the run's curves joined end to end, its curves on the two faces projected again.)
      if (!run_corners.empty())
      {
        ShapeAncMap vedges, efaces;
        TopExp::MapShapesAndUniqueAncestors(wall, TopAbs_VERTEX, TopAbs_EDGE, vedges);
        TopExp::MapShapesAndUniqueAncestors(wall, TopAbs_EDGE, TopAbs_FACE, efaces);
        ShapeIMap inner;
        for (const int i : run_corners)
          if (vedges.Contains(vx[(size_t)i]) && vedges.FindFromKey(vx[(size_t)i]).Extent() == 2)
            inner.Add(vx[(size_t)i]);
        const occ::handle<BRepTools_ReShape> rs = new BRepTools_ReShape();
        ShapeIMap                            done;
        bool                                 joined = false;
        for (int k = 1; k <= vedges.Extent(); ++k)
        {
          // From each end of a run (a vertex not within one, an edge to a corner within one) to its other end.
          const TopoDS_Vertex& v0 = TopoDS::Vertex(vedges.FindKey(k));
          if (inner.Contains(v0))
            continue;
          for (ShapeList::Iterator it(vedges(k)); it.More(); it.Next())
          {
            TopoDS_Edge e = TopoDS::Edge(it.Value());
            if (done.Contains(e) || (!inner.Contains(TopExp::FirstVertex(e)) && !inner.Contains(TopExp::LastVertex(e))))
              continue;
            std::vector<TopoDS_Edge> run;
            std::vector<bool>        fwd;
            TopoDS_Vertex            at = v0;
            while (true)
            {
              run.push_back(e);
              fwd.push_back(TopExp::FirstVertex(e).IsSame(at));
              done.Add(e);
              at = fwd.back() ? TopExp::LastVertex(e) : TopExp::FirstVertex(e);
              if (!inner.Contains(at))
                break;
              const ShapeList& two = vedges.FindFromKey(at);
              e                    = TopoDS::Edge(two.First().IsSame(e) ? two.Last() : two.First());
              if (done.Contains(e))
                break;
            }
            const ShapeList& fs = efaces.FindFromKey(run[0]);
            bool             ok = run.size() >= 2 && fs.Extent() == 2 && !at.IsSame(v0);
            for (size_t j = 1; j < run.size() && ok; ++j)
            {
              const ShapeList& fj = efaces.FindFromKey(run[j]);
              ok = fj.Extent() == 2 && ((fj.First().IsSame(fs.First()) && fj.Last().IsSame(fs.Last())) || (fj.First().IsSame(fs.Last()) && fj.Last().IsSame(fs.First())));
            }
            if (!ok)
              continue;
            GeomConvert_CompCurveToBSplineCurve cat;
            double                              etol = 0;
            for (size_t j = 0; j < run.size() && ok; ++j)
            {
              double                        f0, f1;
              const occ::handle<Geom_Curve> c = BRep_Tool::Curve(run[j], f0, f1);
              if (c.IsNull())
              {
                ok = false;
                break;
              }
              occ::handle<Geom_BSplineCurve> b = GeomConvert::CurveToBSplineCurve(new Geom_TrimmedCurve(c, f0, f1));
              if (!fwd[j])
                b->Reverse();
              ok   = j == 0 ? cat.Add(b, 1e3 * tol) : cat.Add(b, 1e3 * tol, true);
              etol = std::max(etol, BRep_Tool::Tolerance(run[j]));
            }
            if (!ok)
              continue;
            const occ::handle<Geom_BSplineCurve> jc = cat.BSplineCurve();
            BRepBuilderAPI_MakeEdge              mk(jc, v0, at, jc->FirstParameter(), jc->LastParameter());
            if (!mk.IsDone())
              continue;
            const TopoDS_Edge ne = mk.Edge();
            BRep_Builder().UpdateEdge(ne, etol);
            for (ShapeList::Iterator ft(fs); ft.More() && ok; ft.Next())
              ok = quad::add_pcurve(ne, TopoDS::Face(ft.Value()), run[0], TopoDS::Face(ft.Value()), false, 1e3 * tol);
            if (!ok)
              continue;
            BRep_Builder().SameParameter(ne, false);
            BRepLib::SameParameter(ne, 1e3 * tol);
            rs->Replace(run[0].Oriented(TopAbs_FORWARD), fwd[0] ? ne : TopoDS::Edge(ne.Reversed()));
            for (size_t j = 1; j < run.size(); ++j)
              rs->Remove(run[j]);
            joined = true;
          }
        }
        if (joined)
        {
          const TopoDS_Shape w2 = rs->Apply(wall);
          if (BRepCheck_Analyzer(w2).IsValid())
          {
            hu = rs->History();
            for (SourceMap::Iterator it(sources); it.More(); it.Next())
              for (const TopoDS_Shape& m : images_of(hu, it.Key()))
                moved.Bind(m, it.Value());
            joined_wall = w2;
          }
          else if (dbg)
            std::fprintf(stderr, "quadrics: a run's offset edges joined made the wall invalid\n");
        }
      }
    }
    catch (...)
    {
      failed[part] = std::current_exception();
    }
  });
  if (failed[0])
    std::rethrow_exception(failed[0]);
  if (crossing)
    return no("the offsets cross each other or the part");
  lap("self-interference");
  if (failed[1] && reached == 1)
    std::rethrow_exception(failed[1]);
  lap("volumes");
  if (dbg)
    std::fprintf(stderr, "quadrics: wall volume %.17g solid %.17g\n", vw, vs);
  if (!(vw > 0) || !(outward || vw <= vs * (1 + 1e-3)))
    return no("the wall's volume is off");
  if (failed[1] && reached == 2)
    std::rethrow_exception(failed[1]);
  if (thin)
    return no("a repaired wall thinner than the wall");
  lap("thin check");
  if (failed[1])
    std::rethrow_exception(failed[1]);
  if (!joined_wall.IsNull())
  {
    sources = moved;
    wall    = joined_wall;
  }
  if (!run_corners.empty())
    lap("runs");
  out.result  = wall;
  out.history = shell_history(solid, wall, {h, h2, h3, hu}, {}, sources, removed);
  lap("history");
  return true;
}

// Path 2b: by_quadrics_with, again with tangent extensions where a free-form face's own polynomials curled short of
// a removed face (live's impeller loft: the inlet's offset never reaches the opening's plane in the middle).
// A kept face a B-spline open both ways: the first try may continue its polynomials past its edges, and fall short.
static bool may_continue(const TopoDS_Shape& solid, const std::vector<TopoDS_Shape>& removed)
{
  for (TopExp_Explorer x(solid, TopAbs_FACE); x.More(); x.Next())
  {
    if (std::any_of(removed.begin(), removed.end(), [&](const TopoDS_Shape& r) { return r.IsSame(x.Current()); }))
      continue;
    occ::handle<Geom_Surface> g = BRep_Tool::Surface(TopoDS::Face(x.Current()));
    while (const occ::handle<Geom_RectangularTrimmedSurface> t = occ::down_cast<Geom_RectangularTrimmedSurface>(g))
      g = t->BasisSurface();
    const occ::handle<Geom_BSplineSurface> bs = occ::down_cast<Geom_BSplineSurface>(g);
    if (!bs.IsNull() && !bs->IsUPeriodic() && !bs->IsVPeriodic())
      return true;
  }
  return false;
}

static bool by_quadrics_tried(const TopoDS_Shape& solid, const std::vector<TopoDS_Shape>& removed, double thickness, double sign,
                              Built& out);

// An exception inside it (an OCCT call on a shape it made) is a failure: the next way (OCCT's offset) runs.
bool by_quadrics(const TopoDS_Shape& solid, const std::vector<TopoDS_Shape>& removed, double thickness, double sign, Built& out)
{
  try
  {
    return by_quadrics_tried(solid, removed, thickness, sign, out);
  }
  catch (const Standard_Failure&)
  {
    out = Built();
    return false;
  }
}

static bool by_quadrics_tried(const TopoDS_Shape& solid, const std::vector<TopoDS_Shape>& removed, double thickness, double sign,
                              Built& out)
{
  bool        continued_any = false;
  const char* why           = "";
  auto        short_of      = [](const char* w) {
    return std::strcmp(w, "no intersection of two offsets through an edge's ends") == 0 || std::strcmp(w, "a marched edge's curve on its face failed") == 0;
  };
  if (!may_continue(solid, removed))
  {
    if (by_quadrics_with(solid, removed, thickness, sign, out, false, continued_any, why))
      return true;
    return continued_any && short_of(why) && by_quadrics_with(solid, removed, thickness, sign, out, true, continued_any, why);
  }
  // (Both tries at once, the tangent extensions' kept only where the first falls short as it would have alone: the
  // first's failing third of c2-impeller-loft's Shell Gehäuse no longer before the second. Neither changes the input.)
  Built              second;
  bool               ok1 = false, ok2 = false, cont2 = false;
  const char*        why2 = "";
  std::atomic<bool>  stop{false};
  std::exception_ptr err1, err2;
  OSD_Parallel::For(0, 2, [&](int i) {
    if (i == 0)
    {
      try
      {
        ok1 = by_quadrics_with(solid, removed, thickness, sign, out, false, continued_any, why);
      }
      catch (...)
      {
        err1 = std::current_exception();
      }
      if (err1 || ok1 || !continued_any || !short_of(why))
        stop = true;
      return;
    }
    const std::atomic<bool>* outer = t_quad_stop;
    t_quad_stop                    = &stop;
    try
    {
      ok2 = !stop.load() && by_quadrics_with(solid, removed, thickness, sign, second, true, cont2, why2);
    }
    catch (const QuadStopped&)
    {
      ok2 = false;
    }
    catch (...)
    {
      err2 = std::current_exception();
    }
    t_quad_stop = outer;
  });
  if (err1)
    std::rethrow_exception(err1);
  if (ok1)
    return true;
  if (!continued_any || !short_of(why))
    return false;
  if (err2)
    std::rethrow_exception(err2);
  if (ok2)
    out = second;
  return ok2;
}

void pass_sources(const TopoDS_Shape& from, BRepAlgoAPI_BooleanOperation& op, SourceMap& sources);

// Face `f`'s surface (a plane or a cylinder) over its parameter box grown by `m` (a cylinder's at most all round),
// thickened by `d` as its slab: where its offset runs on past its edges.
TopoDS_Shape extended_slab(const TopoDS_Face& f, double d, double m, SourceMap& sources)
{
  const BRepAdaptor_Surface s(f, false);
  double                    u0, u1, v0, v1;
  BRepTools::UVBounds(f, u0, u1, v0, v1);
  // A cylinder's offset toward its axis and past it: the solid sector, axis to face (seed 117's r 1.54 mm hole by a
  // 2.5 mm Shell: no slab, so its fillers and corners kept their polygons).
  const auto slab_of = [&](const TopoDS_Face& g) {
    gp_Pnt p;
    gp_Dir n;
    if (s.GetType() != GeomAbs_Cylinder || std::abs(d) < s.Cylinder().Radius() * (1 - 1e-9) || !inner_point(g, p, n))
      return slab(g, d, f, sources);
    const gp_Ax1 ax = s.Cylinder().Axis();
    const gp_Vec op(ax.Location(), p), a(ax.Direction());
    if (gp_Vec(n).Dot(op - a * op.Dot(a)) * d >= 0)
      return slab(g, d, f, sources);
    TopoDS_Shape r = blend_sector(g);
    if (r.IsNull())
      return r;
    for (TopExp_Explorer e(r, TopAbs_FACE); e.More(); e.Next())
      sources.Bind(e.Current(), Source{f, (uint8_t)REL_GENERATED});
    return r;
  };
  TopoDS_Face big;
  if (s.GetType() == GeomAbs_Plane)
    big = BRepBuilderAPI_MakeFace(s.Plane(), u0 - m, u1 + m, v0 - m, v1 + m).Face();
  else if (s.GetType() == GeomAbs_Cylinder)
  {
    const double r = s.Cylinder().Radius(), uc = (u0 + u1) / 2, du = (u1 - u0) / 2 + m / r;
    if (du >= M_PI)
    {
      // All round: two halves' slabs fused (one face across its seam gives no slab: seed 1223's boss, its concave
      // fillers left on the tangent planes).
      TopoDS_Shape halves[2];
      for (int k = 0; k < 2; ++k)
      {
        TopoDS_Face h = BRepBuilderAPI_MakeFace(s.Cylinder(), u0 + k * M_PI, u0 + (k + 1) * M_PI, v0 - m, v1 + m).Face();
        h.Orientation(f.Orientation());
        halves[k] = slab_of(h);
        if (halves[k].IsNull())
          return TopoDS_Shape();
      }
      BRepAlgoAPI_Fuse fu(halves[0], halves[1]);
      if (!fu.IsDone() || solid_count(fu.Shape()) != 1)
        return TopoDS_Shape();
      pass_sources(halves[0], fu, sources);
      pass_sources(halves[1], fu, sources);
      return single_solid(fu.Shape());
    }
    big = BRepBuilderAPI_MakeFace(s.Cylinder(), uc - du, uc + du, v0 - m, v1 + m).Face();
  }
  else
    return TopoDS_Shape();
  big.Orientation(f.Orientation());
  return slab_of(big);
}

// `op`'s images of `from`'s faces take their sources.
void pass_sources(const TopoDS_Shape& from, BRepAlgoAPI_BooleanOperation& op, SourceMap& sources)
{
  for (TopExp_Explorer y(from, TopAbs_FACE); y.More(); y.Next())
    if (const Source* src = sources.Seek(y.Current()))
    {
      const Source keep = *src;
      for (ShapeList::Iterator it(op.Modified(y.Current())); it.More(); it.Next())
        sources.Bind(it.Value(), keep);
    }
}

// All that lies within a rod's offset by `d` (cylinder `f`, its material inside), past its ends by `m`: the thicker rod.
TopoDS_Shape thicker_rod(const TopoDS_Face& f, double d, double m, SourceMap& sources)
{
  const BRepAdaptor_Surface s(f, false);
  gp_Pnt                    p;
  gp_Dir                    n;
  if (s.GetType() != GeomAbs_Cylinder || !inner_point(f, p, n))
    return TopoDS_Shape();
  const gp_Cylinder cy = s.Cylinder();
  const gp_Dir      a(cy.Axis().Direction());
  const gp_Vec      op(cy.Location(), p), out = op - gp_Vec(a) * op.Dot(gp_Vec(a));
  if (gp_Vec(n).Dot(out) <= 0 || cy.Radius() + d <= 0)
    return TopoDS_Shape();
  double u0, u1, v0, v1;
  BRepTools::UVBounds(f, u0, u1, v0, v1);
  // (Its seam behind.)
  const gp_Ax2 at(cy.Location().Translated(gp_Vec(a) * (v0 - m)), a, gp_Dir(-out));
  const TopoDS_Shape rod = BRepPrimAPI_MakeCylinder(at, cy.Radius() + d, v1 - v0 + 2 * m).Shape();
  for (TopExp_Explorer e(rod, TopAbs_FACE); e.More(); e.Next())
    sources.Bind(e.Current(), Source{f, (uint8_t)REL_GENERATED});
  return single_solid(rod);
}

// All that lies within a bent rod's offset by `d` (torus `f`, its material in the tube): the thicker bent rod; and round a
// bent groove (its material outside the tube) all from its offset to as far outside. All round both ways, the seams behind.
TopoDS_Shape bent_rod(const TopoDS_Face& f, double d, SourceMap& sources)
{
  const BRepAdaptor_Surface s(f, false);
  gp_Pnt                    p;
  gp_Dir                    n;
  if (s.GetType() != GeomAbs_Torus || !inner_point(f, p, n))
    return TopoDS_Shape();
  const gp_Torus to = s.Torus();
  const gp_Pnt   o  = to.Location();
  const gp_Vec   a(to.Axis().Direction()), op(o, p), away = op - a * op.Dot(a);
  if (away.Magnitude() < 1e-9)
    return TopoDS_Shape();
  const gp_Dir out(away);
  const gp_Vec tube(o.Translated(gp_Vec(out) * to.MajorRadius()), p);
  const bool   rod   = gp_Vec(n).Dot(tube) > 0;
  const double outer = to.MinorRadius() + (rod ? d : std::abs(d)), inner = rod ? 0 : to.MinorRadius() - d;
  if (outer <= 1e-9 || inner < 0 || (!rod && inner < 1e-9) || outer > to.MajorRadius() * (1 - 1e-6) || tube.Magnitude() < 1e-12)
    return TopoDS_Shape();
  const gp_Dir across(gp_Vec(out).Crossed(a));
  const gp_Ax2 at(o.Translated(gp_Vec(out) * -to.MajorRadius()), across, gp_Dir(gp_Vec(out) * tube.Dot(gp_Vec(out)) - a * tube.Dot(a)));
  BRepBuilderAPI_MakeFace disc(BRepBuilderAPI_MakeWire(BRepBuilderAPI_MakeEdge(gp_Circ(at, outer)).Edge()).Wire(), true);
  if (!disc.IsDone())
    return TopoDS_Shape();
  if (!rod)
    disc.Add(TopoDS::Wire(BRepBuilderAPI_MakeWire(BRepBuilderAPI_MakeEdge(gp_Circ(at, inner)).Edge()).Wire().Reversed()));
  const TopoDS_Shape ring = BRepPrimAPI_MakeRevol(disc.Face(), gp_Ax1(o, gp_Dir(a))).Shape();
  if (ring.IsNull() || solid_count(ring) != 1 || !BRepCheck_Analyzer(ring).IsValid())
    return TopoDS_Shape();
  for (TopExp_Explorer e(ring, TopAbs_FACE); e.More(); e.Next())
    sources.Bind(e.Current(), Source{f, (uint8_t)REL_GENERATED});
  return single_solid(ring);
}

// What lies no deeper than face `f`'s offset by `d`, near it and past its edges by `m`: its run-on's slab and one as
// thick outside it.
TopoDS_Shape under_offset(const TopoDS_Face& f, double d, double m, SourceMap& sources)
{
  const TopoDS_Shape in = extended_slab(f, d, m, sources), out = extended_slab(f, -d, m, sources);
  if (in.IsNull() || out.IsNull())
    return TopoDS_Shape();
  BRepAlgoAPI_Fuse fu(in, out);
  if (!fu.IsDone() || solid_count(fu.Shape()) != 1)
    return TopoDS_Shape();
  pass_sources(in, fu, sources);
  pass_sources(out, fu, sources);
  return single_solid(fu.Shape());
}

// Filler `wide` (swept on past where the faces' offsets meet) within the offsets of `faces` run
// on (the tangent planes' mitre runs off a curved face's offset: weld-fillet part 3's R20 round across its
// 45-degree faces left wall out and its facets in the cavity); its faces keep their sources. Null where that fails.
// The direction from `e` (oriented as its face's boundary runs) into the face at `v`: the face's outward normal `n`
// crossed with the edge's tangent, the face on the boundary's left.
gp_Vec into_face(const TopoDS_Edge& e, const TopoDS_Vertex& v, const gp_Vec& n)
{
  BRepAdaptor_Curve c(e);
  gp_Pnt            p;
  gp_Vec            t;
  c.D1(BRep_Tool::Parameter(v, e), p, t);
  if (e.Orientation() == TopAbs_REVERSED)
    t.Reverse();
  const gp_Vec in = n.Crossed(t);
  return in.Magnitude() < 1e-12 ? in : in.Normalized();
}

TopoDS_Shape within_offsets(const TopoDS_Shape& wide, const std::vector<TopoDS_Face>& faces, double d, double m, SourceMap& sources, bool rods = false)
{
  TopoDS_Shape r = wide;
  for (const TopoDS_Face& f : faces)
  {
    if (r.IsNull())
      return TopoDS_Shape();
    TopoDS_Shape x = BRepAdaptor_Surface(f, false).GetType() == GeomAbs_Torus ? bent_rod(f, d, sources)
                     : rods                                                    ? thicker_rod(f, d, m, sources)
                                                                               : TopoDS_Shape();
    if (x.IsNull())
      x = under_offset(f, d, m, sources);
    if (x.IsNull())
      return TopoDS_Shape();
    BRepAlgoAPI_Common cm(r, x);
    if (!cm.IsDone() || solid_count(cm.Shape()) != 1)
      return TopoDS_Shape();
    pass_sources(r, cm, sources);
    pass_sources(x, cm, sources);
    r = single_solid(cm.Shape());
  }
  return !r.IsNull() && BRepCheck_Analyzer(r).IsValid() ? r : TopoDS_Shape();
}

// A planar face's outward normal (a left-handed plane frame's surface normal is minus its axis).
gp_Dir outward_of_plane(const TopoDS_Face& g, const gp_Pln& pl)
{
  gp_Dir n = pl.Axis().Direction();
  if (!pl.Position().Direct())
    n.Reverse();
  if (g.Orientation() == TopAbs_REVERSED)
    n.Reverse();
  return n;
}

// A removed face a filler is trimmed by: its plane, or its cylinder seen along `n` at `p` on it.
struct Opening
{
  bool        round;
  gp_Pln      pl;
  gp_Cylinder cy;
  gp_Pnt      p;
  gp_Dir      n;
};

// `e`, run on by `l` past each end lying on a removed planar or cylindrical face that `mid` (the edge's middle) lies in
// front of; those faces go into `trim_by`. `e` itself when no end runs on (or a closed curve would overlap).
TopoDS_Edge run_on_past_openings(const TopoDS_Edge& e, const gp_Pnt& mid, double l, const ShapeAncMap& vfaces, const ShapeIMap& rm,
                                 std::vector<Opening>& trim_by)
{
  std::vector<TopoDS_Shape> seen;
  const auto at_opening = [&](const TopoDS_Vertex& vx) {
    const int vi = vx.IsNull() ? 0 : vfaces.FindIndex(vx);
    bool      any = false;
    if (vi == 0)
      return any;
    for (ShapeList::Iterator it(vfaces(vi)); it.More(); it.Next())
    {
      if (!rm.Contains(it.Value()))
        continue;
      const TopoDS_Face   g = TopoDS::Face(it.Value());
      BRepAdaptor_Surface ga(g, false);
      const bool          round = ga.GetType() == GeomAbs_Cylinder;
      if (ga.GetType() != GeomAbs_Plane && !round)
        continue;
      // (A cylinder too: sweep seed 897's filler under the block's side, live's runs on to the hole's wall.)
      const gp_Pnt p = round ? BRep_Tool::Pnt(vx) : ga.Plane().Location();
      const gp_Dir n = round ? normal_at(g, p) : outward_of_plane(g, ga.Plane());
      if (gp_Vec(p, mid).Dot(gp_Vec(n)) <= 1e-9)
        continue;
      any = true;
      if (std::none_of(seen.begin(), seen.end(), [&](const TopoDS_Shape& q) { return q.IsSame(g); }))
      {
        seen.push_back(g);
        trim_by.push_back({round, round ? gp_Pln() : ga.Plane(), round ? ga.Cylinder() : gp_Cylinder(), p, n});
      }
    }
    return any;
  };
  double                          a0, a1;
  const occ::handle<Geom_Curve> gc = BRep_Tool::Curve(e, a0, a1);
  if (gc.IsNull())
    return e;
  const TopoDS_Vertex v0 = TopExp::FirstVertex(e, true), v1 = TopExp::LastVertex(e, true);
  const bool          x0 = at_opening(v0), x1 = at_opening(v1);
  // (The curve's parameters may run against the edge's vertices.)
  const bool swapped = !v0.IsNull() && gc->Value(a0).Distance(BRep_Tool::Pnt(v0)) > gc->Value(a1).Distance(BRep_Tool::Pnt(v0));
  const bool e0 = swapped ? x1 : x0, e1 = swapped ? x0 : x1;
  if (!e0 && !e1)
    return e;
  gp_Pnt P;
  gp_Vec V0, V1;
  gc->D1(a0, P, V0);
  gc->D1(a1, P, V1);
  double b0 = a0 - (e0 && V0.Magnitude() > 1e-12 ? l / V0.Magnitude() : 0);
  double b1 = a1 + (e1 && V1.Magnitude() > 1e-12 ? l / V1.Magnitude() : 0);
  if (gc->IsPeriodic() && b1 - b0 > gc->Period() * 0.95)
    return e;
  if (b0 >= a0 && b1 <= a1)
    return e;
  try
  {
    BRepBuilderAPI_MakeEdge mk(gc, b0, b1);
    if (mk.IsDone())
      return mk.Edge();
  }
  catch (const Standard_Failure&)
  {
  }
  return e;
}

// `s` less what lies behind the plane `pl` (outward `n`), when that leaves one solid; its faces keep their sources.
TopoDS_Shape in_front_of(const TopoDS_Shape& s, const gp_Pln& pl, const gp_Dir& n, SourceMap& sources)
{
  BRepAlgoAPI_Common cm(s, BRepPrimAPI_MakeHalfSpace(BRepBuilderAPI_MakeFace(pl).Face(), pl.Location().Translated(gp_Vec(n))).Solid());
  if (!cm.IsDone() || solid_count(cm.Shape()) != 1)
    return s;
  pass_sources(s, cm, sources);
  return single_solid(cm.Shape());
}

// Inward by `d` (< 0): what the walls under two rounds `f1` and `f2` of one radius leave open where they meet in their mitre
// `e` at a corner that turns in: all in front of both rounds' axes, off both thinner rods. Null for anything else.
TopoDS_Shape between_thinner_rods(const TopoDS_Edge& e, const TopoDS_Face& f1, const TopoDS_Face& f2, double d, SourceMap& sources)
{
  const TopoDS_Face faces[2] = {f1, f2};
  gp_Cylinder       cy[2];
  for (int i = 0; i < 2; ++i)
  {
    const BRepAdaptor_Surface s(faces[i], false);
    gp_Pnt                    p;
    gp_Dir                    n;
    if (s.GetType() != GeomAbs_Cylinder || !inner_point(faces[i], p, n))
      return TopoDS_Shape();
    cy[i] = s.Cylinder();
    const gp_Lin axis(cy[i].Axis());
    if (gp_Vec(ElCLib::Value(ElCLib::Parameter(axis, p), axis), p).Dot(gp_Vec(n)) <= 0)
      return TopoDS_Shape();
  }
  const double r = cy[0].Radius(), core = r + d;
  const gp_Lin l0(cy[0].Axis()), l1(cy[1].Axis());
  if (core < 1e-6 || std::abs(cy[1].Radius() - r) > 1e-9 || l0.Direction().IsParallel(l1.Direction(), 1e-3) || l0.Distance(l1) > 1e-8)
    return TopoDS_Shape();
  const gp_Vec a[2] = {gp_Vec(l0.Direction()), gp_Vec(l1.Direction())};
  gp_Vec       up   = a[0].Crossed(a[1]).Normalized();
  // Where the axes cross: along the first, up to the plane through the second that stands on both.
  const gp_Vec over = a[1].Crossed(up);
  const gp_Pnt A    = l0.Location().Translated(a[0] * (gp_Vec(l0.Location(), l1.Location()).Dot(over) / a[0].Dot(over)));

  const BRepAdaptor_Curve c(e);
  const gp_Vec            mid(A, c.Value(0.5 * (c.FirstParameter() + c.LastParameter())));
  if (mid.Dot(up) < 0)
    up.Reverse();
  gp_Vec out[2];
  for (int i = 0; i < 2; ++i)
  {
    out[i] = a[i].Crossed(up);
    if (out[i].Dot(mid) < 0)
      out[i].Reverse();
  }
  const gp_Vec step[2] = {a[1] / a[1].Dot(out[0]), a[0] / a[0].Dot(out[1])};
  // (A corner that turns in: either round runs on out past the other.)
  for (int i = 0; i < 2; ++i)
  {
    gp_Pnt p;
    gp_Dir n;
    if (!inner_point(faces[i], p, n) || gp_Vec(A, p).Dot(out[1 - i]) <= mid.Dot(out[1 - i]) - 1e-9)
      return TopoDS_Shape();
  }
  const double m    = r - 0.5 * d;
  gp_Pnt       foot = c.Value(c.FirstParameter());
  if (gp_Vec(A, c.Value(c.LastParameter())).Dot(up) < gp_Vec(A, foot).Dot(up))
    foot = c.Value(c.LastParameter());
  const double low = std::min(0.0, 2 * gp_Vec(A, foot).Dot(up));

  BRepBuilderAPI_MakePolygon poly;
  for (const auto& [x, y] : {std::pair<double, double>{0, 0}, {m, 0}, {m, m}, {0, m}})
    poly.Add(A.Translated(step[0] * x + step[1] * y + up * low));
  poly.Close();
  TopoDS_Shape fill = BRepPrimAPI_MakePrism(BRepBuilderAPI_MakeFace(poly.Wire(), true).Face(), up * (m - low)).Shape();
  const double along = 2 * (step[0].Magnitude() + step[1].Magnitude()) * m;
  for (int i = 0; i < 2; ++i)
  {
    // (No lower than the round goes: under its foot another face's wall begins.)
    const gp_Vec to = gp_Vec(A, foot) - a[i] * gp_Vec(A, foot).Dot(a[i]);
    const gp_Vec front = up - to * (up.Dot(to) / to.SquareMagnitude());
    if (front.Magnitude() < 1e-6)
      return TopoDS_Shape();
    if (std::abs(gp_Vec(A, foot).Dot(up)) > 1e-9)
      fill = in_front_of(fill, gp_Pln(A, gp_Dir(front)), gp_Dir(front), sources);
    const TopoDS_Shape rod = BRepPrimAPI_MakeCylinder(gp_Ax2(A.Translated(a[i] * -along), gp_Dir(a[i]), gp_Dir(-out[i])), core, 2 * along).Shape();
    for (TopExp_Explorer x(rod, TopAbs_FACE); x.More(); x.Next())
      sources.Bind(x.Current(), Source{faces[i], (uint8_t)REL_GENERATED});
    BRepAlgoAPI_Cut cut(fill, rod);
    if (!cut.IsDone() || solid_count(cut.Shape()) != 1)
      return TopoDS_Shape();
    pass_sources(fill, cut, sources);
    pass_sources(rod, cut, sources);
    fill = single_solid(cut.Shape());
  }
  return !fill.IsNull() && BRepCheck_Analyzer(fill).IsValid() && volume_of(fill) > 0 ? fill : TopoDS_Shape();
}

// `s` less what lies behind cylinder `cy` seen along `n` at `p` on it, as in_front_of.
TopoDS_Shape in_front_of(const TopoDS_Shape& s, const gp_Cylinder& cy, const gp_Pnt& p, const gp_Dir& n, SourceMap& sources)
{
  Bnd_Box b;
  BRepBndLib::Add(s, b);
  if (b.IsVoid())
    return s;
  const gp_Ax1 ax = cy.Axis();
  const double l = 2 * (b.CornerMin().Distance(b.CornerMax()) + ax.Location().Distance(b.CornerMin()));
  const TopoDS_Shape core = BRepPrimAPI_MakeCylinder(gp_Ax2(ax.Location().Translated(gp_Vec(ax.Direction()) * -l), ax.Direction()), cy.Radius(), 2 * l).Shape();
  const gp_Vec op(ax.Location(), p), a(ax.Direction());
  const auto done = [&](BRepAlgoAPI_BooleanOperation& bo) {
    if (!bo.IsDone() || solid_count(bo.Shape()) != 1)
      return s;
    pass_sources(s, bo, sources);
    return single_solid(bo.Shape());
  };
  if (gp_Vec(n).Dot(op - a * op.Dot(a)) > 0)
  {
    BRepAlgoAPI_Cut cu(s, core);
    return done(cu);
  }
  BRepAlgoAPI_Common cm(s, core);
  return done(cm);
}

// `s` less what lies behind cone `co` seen along `n` at `p` on it, as in_front_of; none where it can't be trimmed.
TopoDS_Shape in_front_of(const TopoDS_Shape& s, const gp_Cone& co, const gp_Pnt& p, const gp_Dir& n, SourceMap& sources)
{
  Bnd_Box b;
  BRepBndLib::Add(s, b);
  if (b.IsVoid())
    return {};
  const gp_Pnt apex = co.Apex();
  gp_Dir       a    = co.Axis().Direction();
  if (gp_Vec(apex, p).Dot(gp_Vec(a)) < 0)
    a.Reverse();
  const gp_Vec op(apex, p);
  const double l    = 2 * (b.CornerMin().Distance(b.CornerMax()) + apex.Distance(b.CornerMin()));
  const TopoDS_Shape core = BRepPrimAPI_MakeCone(gp_Ax2(apex, a), 0, l * std::tan(std::abs(co.SemiAngle())), l).Shape();
  const bool   out  = gp_Vec(n).Dot(op - gp_Vec(a) * op.Dot(gp_Vec(a))) > 0;
  BRepAlgoAPI_Cut    cu;
  BRepAlgoAPI_Common cm;
  BRepAlgoAPI_BooleanOperation& bo = out ? (BRepAlgoAPI_BooleanOperation&)cu : (BRepAlgoAPI_BooleanOperation&)cm;
  ShapeList args, tool;
  args.Append(s);
  tool.Append(core);
  bo.SetArguments(args);
  bo.SetTools(tool);
  bo.Build();
  if (!bo.IsDone() || solid_count(bo.Shape()) != 1)
    return {};
  pass_sources(s, bo, sources);
  return single_solid(bo.Shape());
}

// Filler `wide` less what lies over the offset by `d` of cone face `f` (outward normal `n` at `p` on it): a cone's offset
// is the cone moved along its axis. None where it can't be trimmed.
TopoDS_Shape within_cone_offset(const TopoDS_Shape& wide, const TopoDS_Face& f, double d, const gp_Pnt& p, const gp_Dir& n, SourceMap& sources)
{
  const gp_Cone co = BRepAdaptor_Surface(f, false).Cone();
  const gp_Vec  op(co.Apex(), p), a(co.Axis().Direction());
  const double  out = gp_Vec(n).Dot(op - a * op.Dot(a)) > 0 ? 1 : -1;
  const gp_Cone over = co.Translated(a * (-out * d / std::sin(co.SemiAngle())));
  const TopoDS_Shape r = in_front_of(wide, over, p.Translated(gp_Vec(n) * d), d > 0 ? n.Reversed() : n, sources);
  if (r.IsNull() || !BRepCheck_Analyzer(r).IsValid())
    return {};
  for (TopExp_Explorer y(r, TopAbs_FACE); y.More(); y.Next())
    if (!sources.IsBound(y.Current()) && BRepAdaptor_Surface(TopoDS::Face(y.Current()), false).GetType() == GeomAbs_Cone)
      sources.Bind(y.Current(), Source{f, (uint8_t)REL_GENERATED});
  return r;
}

// A kept cylinder `f` meeting removed plane `g` along convex edge `e`, a line of its axis, inward: the wall runs on
// round the cylinder up to that plane (live 2732: the inner wall one face up to the opening), not along the tangent
// (a filler's flat strip, 4.27 mm2 there). The angle past `e` to run on by, toward `side` (+1: increasing u); none
// where that isn't the case.
std::optional<std::pair<double, double>> round_run_on(const TopoDS_Edge& e, const TopoDS_Face& f, const TopoDS_Face& g, double d)
{
  if (d >= 0)
    return std::nullopt;
  const BRepAdaptor_Surface fs(f, false), gs(g, false);
  const BRepAdaptor_Curve   c(e);
  if (fs.GetType() != GeomAbs_Cylinder || gs.GetType() != GeomAbs_Plane || c.GetType() != GeomAbs_Line)
    return std::nullopt;
  const gp_Cylinder cy = fs.Cylinder();
  if (!c.Line().Direction().IsParallel(cy.Axis().Direction(), 1e-9))
    return std::nullopt;
  gp_Pnt E;
  gp_Vec T;
  c.D1(0.5 * (c.FirstParameter() + c.LastParameter()), E, T);
  if (T.Magnitude() < 1e-12)
    return std::nullopt;
  const gp_Vec nf(normal_at(f, E)), ng(normal_at(g, E));
  const gp_Vec u  = -(nf.Crossed(T.Normalized() * edge_sense(e, f)));
  const double un = u.Dot(ng);
  if (un < 1e-6)
    return std::nullopt;
  const double a  = -d * nf.Dot(ng) / un;
  const double r  = cy.Radius();
  const double rb = gp_Lin(cy.Axis()).Distance(E.Translated(nf * d));
  if (a < 0 || rb < 1e-9)
    return std::nullopt;
  double ue, ve, u2, v2;
  ElSLib::Parameters(cy, E, ue, ve);
  ElSLib::Parameters(cy, E.Translated(u * (1e-3 * r)), u2, v2);
  return std::make_pair(std::remainder(u2 - ue, 2 * M_PI) > 0 ? 1.0 : -1.0, std::min(M_PI / 2, 3 * (a + std::abs(d)) / std::min(r, rb)));
}

// Piece `p` of kept cylinder `f` (slab `s`) whose edges on removed faces are all on curved ones and lie, along its
// axis, wholly past its kept edges (a hole or boss through a round opening): its slab run on along the axis past that
// end, so the wall reaches the opening's own surface, as live's (seed 117's r 1.54 hole through the rim: its slab's
// ruled end left a B-spline and the wall short of the rim). `s` itself otherwise.
TopoDS_Shape run_on_past_curved_opening(const TopoDS_Face& p, const TopoDS_Face& f, const TopoDS_Shape& s, double d, const ShapeAncMap& ef,
                                        const ShapeIMap& rm, SourceMap& sources)
{
  const BRepAdaptor_Surface ps(p, false);
  if (ps.GetType() != GeomAbs_Cylinder)
    return s;
  const gp_Cylinder cy = ps.Cylinder();
  const gp_Vec      z(cy.Axis().Direction());
  const auto        v_of = [&](const gp_Pnt& q) { return gp_Vec(cy.Location(), q).Dot(z); };
  // (The edges of `f`, less its seam: a split closed face's pieces have new ones.)
  double u0, u1, v0, v1;
  BRepTools::UVBounds(p, u0, u1, v0, v1);
  double rlo = 1e300, rhi = -1e300, klo = 1e300, khi = -1e300;
  std::vector<std::pair<TopoDS_Face, gp_Pnt>> openings;
  for (TopExp_Explorer x(f, TopAbs_EDGE); x.More(); x.Next())
  {
    const TopoDS_Edge& e  = TopoDS::Edge(x.Current());
    const int          ei = ef.FindIndex(e);
    if (ei == 0 || BRep_Tool::Degenerated(e) || BRep_Tool::IsClosed(e, f))
      continue;
    bool removed = false;
    for (ShapeList::Iterator it(ef(ei)); it.More(); it.Next())
      if (!it.Value().IsSame(f) && rm.Contains(it.Value()))
      {
        if (BRepAdaptor_Surface(TopoDS::Face(it.Value()), false).GetType() != GeomAbs_Cylinder)
          return s;
        removed = true;
        BRepAdaptor_Curve m(e);
        openings.emplace_back(TopoDS::Face(it.Value()), m.Value((m.FirstParameter() + m.LastParameter()) / 2));
      }
    BRepAdaptor_Curve c(e);
    for (int k = 0; k <= 8; ++k)
    {
      const double v  = v_of(c.Value(c.FirstParameter() + (c.LastParameter() - c.FirstParameter()) * k / 8));
      double&      lo = removed ? rlo : klo;
      double&      hi = removed ? rhi : khi;
      lo = std::min(lo, v);
      hi = std::max(hi, v);
    }
  }
  const bool open0 = rlo <= rhi && rhi < klo, open1 = rlo <= rhi && rlo > khi;
  if (open0 == open1)
    return s;
  // (A band of the surface past the opening only, up to midway to the kept edges: `p` can have windows nearer them.)
  const double m = 4 * std::abs(d);
  TopoDS_Face  band = BRepBuilderAPI_MakeFace(cy, u0, u1, open0 ? std::min(v0, rlo) - m : (khi + rlo) / 2, open1 ? std::max(v1, rhi) + m : (rhi + klo) / 2).Face();
  band.Orientation(p.Orientation());
  TopoDS_Shape r = slab(band, d, f, sources);
  // (Less what lies past each opening's surface: the run on stops at it.)
  for (const auto& [g, q] : openings)
    if (!r.IsNull())
      r = in_front_of(r, BRepAdaptor_Surface(g, false).Cylinder(), q, normal_at(g, q).Reversed(), sources);
  if (!r.IsNull())
  {
    BRepAlgoAPI_Fuse fu(s, r);
    if (!fu.IsDone() || solid_count(fu.Shape()) != 1)
      return s;
    pass_sources(s, fu, sources);
    pass_sources(r, fu, sources);
    r = single_solid(fu.Shape());
  }
  if (std::getenv("NOSHAPE_SHELL_DEBUG"))
    std::fprintf(stderr, "slabs: run on past a round opening: %s\n", r.IsNull() ? "failed" : "ok");
  return r.IsNull() ? s : r;
}

// Piece `p` of kept plane `f` (slab `s`) meeting a removed cylinder at a slant (a hole through a sloped wall): its
// slab leans off the hole along the plane's normal and leaves a wedge of the wall out; the slab of the hole's own
// section of the plane, less what lies inside the hole, fills it, so the rim is the hole's cylinder, as live's
// (fuzz shell f815832c: 7 faces and 0.64 mm³ short of live's one band). `s` itself otherwise.
TopoDS_Shape run_on_under_slanted_hole(const TopoDS_Face& p, const TopoDS_Face& f, const TopoDS_Shape& s, double d, const ShapeAncMap& ef,
                                       const ShapeIMap& rm, SourceMap& sources)
{
  const BRepAdaptor_Surface ps(p, false);
  if (ps.GetType() != GeomAbs_Plane)
    return s;
  const gp_Pln pl = ps.Plane();
  gp_Dir       n  = pl.Axis().Direction();
  if (p.Orientation() == TopAbs_REVERSED)
    n.Reverse();
  // The piece and each slanted hole's section of its plane, one face; then its slab, less what lies in each hole.
  TopoDS_Shape                                joined = p;
  std::vector<std::pair<gp_Cylinder, gp_Pnt>> holes;
  std::vector<gp_Dir>                         outs;
  ShapeIMap                                   seen;
  for (TopExp_Explorer x(p, TopAbs_EDGE); x.More(); x.Next())
  {
    const int ei = ef.FindIndex(x.Current());
    if (ei == 0)
      continue;
    for (ShapeList::Iterator it(ef(ei)); it.More(); it.Next())
    {
      if (it.Value().IsSame(f) || !rm.Contains(it.Value()) || seen.Contains(it.Value()))
        continue;
      seen.Add(it.Value());
      const TopoDS_Face&        g = TopoDS::Face(it.Value());
      const BRepAdaptor_Surface gs(g, false);
      if (gs.GetType() != GeomAbs_Cylinder)
        continue;
      const gp_Cylinder cy = gs.Cylinder();
      const gp_Dir      a  = cy.Axis().Direction();
      const double      c  = std::abs(a.Dot(n));
      if (c > 1 - 1e-9 || c < 0.05)
        continue;
      const gp_Vec lo(cy.Location(), pl.Location());
      const gp_Pnt O = cy.Location().Translated(gp_Vec(a) * (lo.Dot(gp_Vec(n)) / a.Dot(n)));
      const gp_Dir major(gp_Vec(a) - gp_Vec(n) * a.Dot(n));
      const double rr = cy.Radius() + 0.1 * std::abs(d);
      const TopoDS_Edge el   = BRepBuilderAPI_MakeEdge(gp_Elips(gp_Ax2(O, n, major), rr / c, rr)).Edge();
      const TopoDS_Face disk = BRepBuilderAPI_MakeFace(gp_Pln(O, n), BRepBuilderAPI_MakeWire(el).Wire(), true).Face();
      BRepAlgoAPI_Fuse  fu(joined, disk);
      if (!fu.IsDone())
        return s;
      ShapeUpgrade_UnifySameDomain un(fu.Shape(), true, true, false);
      un.Build();
      TopoDS_Shape one;
      int          faces = 0;
      for (TopExp_Explorer y(un.Shape(), TopAbs_FACE); y.More(); y.Next(), ++faces)
        one = y.Current();
      if (faces != 1)
        return s;
      joined = one;
      BRepAdaptor_Curve m(TopoDS::Edge(x.Current()));
      const gp_Pnt      q = m.Value((m.FirstParameter() + m.LastParameter()) / 2);
      holes.emplace_back(cy, q);
      outs.push_back(normal_at(g, q).Reversed());
    }
  }
  if (holes.empty())
    return s;
  TopoDS_Face jf = TopoDS::Face(joined);
  {
    gp_Pnt ip;
    gp_Dir jn;
    if (!inner_point(jf, ip, jn))
      return s;
    if (gp_Vec(jn).Dot(gp_Vec(n)) < 0)
      jf.Reverse();
  }
  TopoDS_Shape r = slab(jf, d, f, sources);
  for (size_t k = 0; k < holes.size() && !r.IsNull(); ++k)
    r = in_front_of(r, holes[k].first, holes[k].second, outs[k], sources);
  if (r.IsNull() || !valid_solid(r))
    return s;
  if (std::getenv("NOSHAPE_SHELL_DEBUG"))
    std::fprintf(stderr, "slabs: run on under a slanted hole (%.6g -> %.6g)\n", volume_of(s), volume_of(r));
  return r;
}

// Piece `p` of kept cylinder `f` (slab `s`) run on round past its edges along removed planes (`round_run_on`): the
// slab of `p` grown by that angle there, less what lies past each such plane in the grown part; one surface, so the
// wall stays one face. `s` itself where nothing runs on or that doesn't come out one solid.
TopoDS_Shape run_on_round(const TopoDS_Face& p, const TopoDS_Face& f, const TopoDS_Shape& s, double d, const ShapeAncMap& ef,
                          const ShapeIMap& rm, double size, SourceMap& sources, ShapeIMap& ran)
{
  if (d >= 0 || BRepAdaptor_Surface(p, false).GetType() != GeomAbs_Cylinder)
    return s;
  const gp_Cylinder cy = BRepAdaptor_Surface(p, false).Cylinder();
  double            u0, u1, v0, v1;
  BRepTools::UVBounds(p, u0, u1, v0, v1);
  double lo = u0, hi = u1;
  std::vector<std::tuple<double, double, gp_Pln, gp_Dir>> cuts; // (from, to, plane, outward)
  std::vector<TopoDS_Shape>                               edges;
  for (TopExp_Explorer x(f, TopAbs_EDGE); x.More(); x.Next())
  {
    const int k = ef.FindIndex(x.Current());
    if (k == 0 || ef(k).Extent() != 2)
      continue;
    const TopoDS_Edge& e = TopoDS::Edge(x.Current());
    for (ShapeList::Iterator it(ef(k)); it.More(); it.Next())
    {
      if (!rm.Contains(it.Value()))
        continue;
      const TopoDS_Face g   = TopoDS::Face(it.Value());
      const auto        run = round_run_on(e, f, g, d);
      if (!run)
        continue;
      // (On this piece's boundary: the edge's middle on its end ruling.)
      BRepAdaptor_Curve c(e);
      double            ue, ve;
      ElSLib::Parameters(cy, c.Value(0.5 * (c.FirstParameter() + c.LastParameter())), ue, ve);
      const double at = run->first > 0 ? u1 : u0;
      if (std::abs(std::remainder(ue - at, 2 * M_PI)) * cy.Radius() > 1e-7 * (1 + size))
        continue;
      const gp_Pln pl = BRepAdaptor_Surface(g, false).Plane();
      if (run->first > 0)
      {
        cuts.emplace_back(u1, u1 + run->second, pl, outward_of_plane(g, pl));
        hi = u1 + run->second;
      }
      else
      {
        cuts.emplace_back(u0 - run->second, u0, pl, outward_of_plane(g, pl));
        lo = u0 - run->second;
      }
      edges.push_back(e);
    }
  }
  if (cuts.empty() || hi - lo >= 2 * M_PI - 1e-6)
    return s;
  TopLoc_Location                  loc;
  const occ::handle<Geom_Surface>& gs = BRep_Tool::Surface(p, loc);
  TopoDS_Face                      grown = BRepBuilderAPI_MakeFace(gs, lo, hi, v0, v1, Precision::Confusion()).Face();
  grown.Location(loc);
  grown.Orientation(p.Orientation());
  TopoDS_Shape r = slab(grown, d, f, sources);
  if (r.IsNull())
    return s;
  const gp_Ax3 ax3 = cy.Position();
  const gp_Dir up  = ax3.Direct() ? ax3.Direction() : ax3.Direction().Reversed();
  for (const auto& [from, to, pl, out] : cuts)
  {
    // The grown part's wedge (from the axis out past the wall), past the plane.
    const gp_Pnt base = ElSLib::Value(from, v0, cy);
    gp_Pnt foot = cy.Location().Translated(gp_Vec(cy.Axis().Direction()) * gp_Vec(cy.Location(), base).Dot(gp_Vec(cy.Axis().Direction())));
    const gp_Dir xd(gp_Vec(foot, base));
    const double h = std::abs(v1 - v0) + 2 * std::abs(d);
    foot.Translate(gp_Vec(up) * -(std::abs(d) + (up.Dot(cy.Axis().Direction()) > 0 ? 0.0 : std::abs(v1 - v0))));
    TopoDS_Shape wedge = BRepPrimAPI_MakeCylinder(gp_Ax2(foot, up, xd), cy.Radius() + 2 * std::abs(d), h, to - from).Shape();
    BRepAlgoAPI_Common past(wedge, BRepPrimAPI_MakeHalfSpace(BRepBuilderAPI_MakeFace(pl).Face(), pl.Location().Translated(gp_Vec(out))).Solid());
    if (!past.IsDone())
      return s;
    BRepAlgoAPI_Cut cut(r, past.Shape());
    if (!cut.IsDone() || solid_count(cut.Shape()) != 1)
      return s;
    pass_sources(r, cut, sources);
    r = single_solid(cut.Shape());
  }
  if (std::getenv("NOSHAPE_SHELL_DEBUG"))
    std::fprintf(stderr, "slabs: a cylinder's slab run on round to a removed plane (%.6g -> %.6g)\n", volume_of(s), volume_of(r));
  for (const TopoDS_Shape& e : edges)
    ran.Add(e);
  return r;
}

// Whether face `f`, just inside its edges shared with face `rf`, lies in front of the plane through `p` with normal `n`
// (a concave edge between them); nullopt without a shared edge to look along. A face's centroid is no guide where the
// face wraps round: sweep seed 2115's whole cylinder has its centroid on its axis, in front of a notch's wall it meets
// along a convex edge, and live keeps the cylinder's wall behind that wall.
std::optional<bool> in_front_along(const TopoDS_Face& f, const TopoDS_Face& rf, const gp_Pnt& p, const gp_Dir& n)
{
  BRepAdaptor_Surface s(f);
  const double        du = s.LastUParameter() - s.FirstUParameter(), dv = s.LastVParameter() - s.FirstVParameter();
  if (!(du > 0) || !(dv > 0))
    return std::nullopt;
  std::optional<bool> front;
  for (TopExp_Explorer e(f, TopAbs_EDGE); e.More(); e.Next())
  {
    const TopoDS_Edge& ed     = TopoDS::Edge(e.Current());
    bool               shared = false;
    for (TopExp_Explorer re(rf, TopAbs_EDGE); re.More() && !shared; re.Next())
      shared = re.Current().IsSame(ed);
    if (!shared || BRep_Tool::Degenerated(ed))
      continue;
    double                          a, b;
    const occ::handle<Geom2d_Curve> c2 = BRep_Tool::CurveOnSurface(ed, f, a, b);
    if (c2.IsNull())
      continue;
    for (const double q : {0.25, 0.5, 0.75})
    {
      gp_Pnt2d uv;
      gp_Vec2d d;
      c2->D1(a + (b - a) * q, uv, d);
      // Across the edge in the face's parameters, a thousandth of its range.
      gp_Vec2d     side(-d.Y() * du, d.X() * dv);
      const double len = std::hypot(side.X() / du, side.Y() / dv);
      if (!(len > 1e-12))
        continue;
      side *= 1e-3 / len;
      for (const double sign : {1.0, -1.0})
      {
        const gp_Pnt2d in(uv.X() + sign * side.X(), uv.Y() + sign * side.Y());
        if (BRepClass_FaceClassifier(f, in, 1e-9).State() != TopAbs_IN)
          continue;
        const gp_Pnt on = s.Value(uv.X(), uv.Y()), at = s.Value(in.X(), in.Y());
        const double step = on.Distance(at), ahead = gp_Vec(p, at).Dot(gp_Vec(n)) - gp_Vec(p, on).Dot(gp_Vec(n));
        if (!(step > 0))
          continue;
        if (ahead > 0.05 * step)
          return true;
        front = false;
        break;
      }
    }
  }
  return front;
}

// Parasolid bounds an opening's cavity by the removed face's own plane, extended past its edges: a kept face meeting a
// removed planar face along a concave edge keeps no wall behind that plane (live shell-hang Shell 5: the pocket
// behind its 45° opening runs on over the face beside it, up to the top's wall, and a wall's thickness past the
// opening's end). The kept face's slab, less what lies behind each such opening within a wall of its outline; the
// slab's faces keep their sources.
TopoDS_Shape clip_behind_openings(const TopoDS_Shape& slab, const TopoDS_Face& f, const ShapeAncMap& ef, const ShapeIMap& rm,
                                  double t, double size, SourceMap& sources, const gp_Pnt* front = nullptr)
{
  TopoDS_Shape r = slab;
  GProp_GProps g;
  BRepGProp::SurfaceProperties(f, g);
  const gp_Pnt c = g.CentreOfMass();
  ShapeIMap    seen;
  for (TopExp_Explorer x(f, TopAbs_EDGE); x.More(); x.Next())
  {
    const int k = ef.FindIndex(x.Current());
    if (k == 0)
      continue;
    for (ShapeList::Iterator it(ef(k)); it.More(); it.Next())
    {
      if (!rm.Contains(it.Value()) || seen.Contains(it.Value()))
        continue;
      seen.Add(it.Value());
      const TopoDS_Face& rf = TopoDS::Face(it.Value());
      BRepAdaptor_Surface a(rf, false);
      if (a.GetType() != GeomAbs_Plane)
        continue;
      gp_Pln pl = a.Plane();
      gp_Dir n  = pl.Axis().Direction();
      if (rf.Orientation() == TopAbs_REVERSED)
        n.Reverse();
      // Concave: the kept face lies in front of the removed face's plane, along their edge (else its centroid does).
      const std::optional<bool> along = in_front_along(f, rf, pl.Location(), n);
      if (along ? !*along : gp_Vec(pl.Location(), c).Dot(gp_Vec(n)) <= 1e-7 * size)
        continue;
      // A filler whose edge lies behind the opening's plane keeps what lies there.
      if (front && gp_Vec(pl.Location(), *front).Dot(gp_Vec(n)) < -1e-7 * size)
        continue;
      // A wall deep behind the opening (its box in its plane), and a wall past its edges shared with this face only
      // (live keeps Shell 5's corner past its opening's other edge).
      gp_Ax3 ax(pl.Location(), n);
      // Nothing of a slab in front of the plane lies behind it (26e07a19's torus slab touching it: OCCT's cut took
      // 20 s and left it as it was).
      {
        gp_Trsf to;
        to.SetTransformation(ax);
        Bnd_Box b;
        BRepBndLib::AddOptimal(r.Moved(TopLoc_Location(to)), b, false, false);
        if (!b.IsVoid() && b.CornerMin().Z() > -1e-6 * (1 + size))
          continue;
      }
      auto   box2 = [&](const TopoDS_Shape& sh) {
        std::array<double, 4> b{1e300, -1e300, 1e300, -1e300};
        for (TopExp_Explorer ee(sh, TopAbs_EDGE); ee.More(); ee.Next())
        {
          BRepAdaptor_Curve ec(TopoDS::Edge(ee.Current()));
          for (int q = 0; q <= 16; ++q)
          {
            const gp_Pnt pt = ec.Value(ec.FirstParameter() + (ec.LastParameter() - ec.FirstParameter()) * q / 16.0);
            const gp_Vec rel(ax.Location(), pt);
            const double u = rel.Dot(gp_Vec(ax.XDirection())), v = rel.Dot(gp_Vec(ax.YDirection()));
            b = {std::min(b[0], u), std::max(b[1], u), std::min(b[2], v), std::max(b[3], v)};
          }
        }
        return b;
      };
      const std::array<double, 4> rb = box2(rf);
      TopoDS_Compound             common_edges;
      BRep_Builder().MakeCompound(common_edges);
      for (TopExp_Explorer fe(f, TopAbs_EDGE); fe.More(); fe.Next())
        for (TopExp_Explorer re(rf, TopAbs_EDGE); re.More(); re.Next())
          if (fe.Current().IsSame(re.Current()))
            BRep_Builder().Add(common_edges, fe.Current());
      const std::array<double, 4> eb  = box2(common_edges);
      // (Past an edge running along the opening's side; past one ending at it only where this face doesn't run on past
      // the opening's outline: sweep seed 1223's boss over the block's edge keeps its wall below the opening there, as
      // live, shell-hang Shell 5's top loses its wall past the 45° opening's edge, as live.)
      const std::array<double, 4> fb  = box2(f);
      const double                tol = 1e-6 * (1 + size);
      const double u0 = rb[0] - (eb[0] < rb[0] + tol && (eb[1] < rb[0] + tol || fb[0] > rb[0] - tol) ? t : 0),
                   u1 = rb[1] + (eb[1] > rb[1] - tol && (eb[0] > rb[1] - tol || fb[1] < rb[1] + tol) ? t : 0);
      const double v0 = rb[2] - (eb[2] < rb[2] + tol && (eb[3] < rb[2] + tol || fb[2] > rb[2] - tol) ? t : 0),
                   v1 = rb[3] + (eb[3] > rb[3] - tol && (eb[2] > rb[3] - tol || fb[3] < rb[3] + tol) ? t : 0);
      // (The opening's outer outline where nothing grows past it: seed 1223's notch round the boss is not behind it,
      // a boss rising through the opening is.)
      const bool        grown = u0 < rb[0] || u1 > rb[1] || v0 < rb[2] || v1 > rb[3];
      const TopoDS_Face fw    = TopoDS::Face(rf.Oriented(TopAbs_FORWARD));
      TopoDS_Face       mouth = grown ? BRepBuilderAPI_MakeFace(gp_Pln(ax), u0, u1, v0, v1).Face()
                                      : BRepBuilderAPI_MakeFace(BRep_Tool::Surface(fw), BRepTools::OuterWire(fw), true).Face();
      if (!grown)
        mouth.Orientation(rf.Orientation());
      TopoDS_Shape behind = BRepPrimAPI_MakePrism(mouth, gp_Vec(n) * -t).Shape();
      BRepAlgoAPI_Cut cm(r, behind);
      if (!cm.IsDone() || solid_count(cm.Shape()) != 1)
        continue;
      const TopoDS_Shape clipped = single_solid(cm.Shape());
      for (TopExp_Explorer y(r, TopAbs_FACE); y.More(); y.Next())
      {
        const Source* src = sources.Seek(y.Current());
        if (!src)
          continue;
        for (ShapeList::Iterator m(cm.Modified(y.Current())); m.More(); m.Next())
          sources.Bind(m.Value(), *src);
      }
      if (std::getenv("NOSHAPE_SHELL_DEBUG"))
        std::fprintf(stderr, "slabs: a slab clipped at a removed face's plane (%.6g -> %.6g)\n", volume_of(r), volume_of(clipped));
      r = clipped;
    }
  }
  return r;
}

// An outward slab of the flat face `f`, `t` thick, by a flat opening it meets at an obtuse edge (a chamfer): what stands
// past the opening's plane goes, where the part itself runs on past that plane at the edge's end (trimmed_past_openings
// keeps such a slab whole). The walls of the faces that run on stay.
TopoDS_Shape clip_past_openings(const TopoDS_Shape& slab, const TopoDS_Face& f, const ShapeAncMap& ef, const ShapeIMap& rm, double t,
                                SourceMap& sources)
{
  TopoDS_Shape r = slab;
  gp_Pnt       c;
  gp_Dir       nf;
  if (BRepAdaptor_Surface(f, false).GetType() != GeomAbs_Plane || !inner_point(f, c, nf))
    return r;
  for (TopExp_Explorer x(f, TopAbs_EDGE); x.More(); x.Next())
  {
    const TopoDS_Edge& e = TopoDS::Edge(x.Current());
    const int          k = ef.FindIndex(e);
    if (k == 0 || BRep_Tool::Degenerated(e) || BRepAdaptor_Curve(e).GetType() != GeomAbs_Line)
      continue;
    const auto open = std::find_if(ef(k).begin(), ef(k).end(), [&](const TopoDS_Shape& g) { return rm.Contains(g); });
    gp_Pnt     p;
    gp_Dir     n;
    if (open == ef(k).end() || BRepAdaptor_Surface(TopoDS::Face(*open), false).GetType() != GeomAbs_Plane ||
        !inner_point(TopoDS::Face(*open), p, n))
      continue;
    const TopoDS_Vertex ends[2] = {TopExp::FirstVertex(e), TopExp::LastVertex(e)};
    const gp_Pnt        a = BRep_Tool::Pnt(ends[0]), b = BRep_Tool::Pnt(ends[1]);
    gp_Vec              in = gp_Vec(nf).Crossed(gp_Vec(a, b)).Normalized();
    if (in.Dot(gp_Vec(n)) > 0)
      in.Reverse();
    const double lean = nf.Dot(n), down = -in.Dot(gp_Vec(n));
    if (lean < 1e-6 || down < 1e-6 || in_front_along(f, TopoDS::Face(*open), p, n).value_or(true))
      continue;
    // The kept faces at each end of the edge that reach past the plane.
    std::vector<gp_Pln> on[2];
    bool                flat = true;
    for (int i = 1; i <= ef.Extent(); ++i)
    {
      const TopoDS_Edge& o = TopoDS::Edge(ef.FindKey(i));
      const int          at = TopExp::FirstVertex(o).IsSame(ends[0]) || TopExp::LastVertex(o).IsSame(ends[0])   ? 0
                              : TopExp::FirstVertex(o).IsSame(ends[1]) || TopExp::LastVertex(o).IsSame(ends[1]) ? 1
                                                                                                                : -1;
      if (at < 0)
        continue;
      for (const TopoDS_Shape& g : ef(i))
      {
        if (g.IsSame(f) || rm.Contains(g))
          continue;
        bool past = false;
        for (TopExp_Explorer v(g, TopAbs_VERTEX); v.More() && !past; v.Next())
          past = gp_Vec(p, BRep_Tool::Pnt(TopoDS::Vertex(v.Current()))).Dot(gp_Vec(n)) > 1e-6;
        gp_Pnt q;
        gp_Dir m;
        if (!past)
          continue;
        flat = flat && BRepAdaptor_Surface(TopoDS::Face(g), false).GetType() == GeomAbs_Plane && inner_point(TopoDS::Face(g), q, m);
        if (flat)
          on[at].push_back(gp_Pln(q.Translated(gp_Vec(m) * t), m));
      }
    }
    if ((on[0].empty() && on[1].empty()) || !flat)
      continue;
    const gp_Vec along = gp_Vec(a, b).Normalized() * (2 * t), up = gp_Vec(nf) * (2 * t), back = in * -t;
    const gp_Pnt s = a.Translated(-along);
    std::vector<TopoDS_Shape> off{
        BRepPrimAPI_MakePrism(BRepBuilderAPI_MakeFace(BRepBuilderAPI_MakePolygon(s, s.Translated(up + in * (2 * t * lean / down)),
                                                                                 s.Translated(up + back), s.Translated(back), true)
                                                          .Wire())
                                  .Face(),
                              gp_Vec(a, b) + along * 2)
            .Shape()};
    // Less the walls that run on at each end: what lies behind all of their planes there.
    for (const std::vector<gp_Pln>& walls : on)
    {
      if (walls.empty())
        continue;
      std::vector<TopoDS_Shape> left;
      for (TopoDS_Shape part : off)
        for (const gp_Pln& pl : walls)
        {
          const TopoDS_Face  wall = BRepBuilderAPI_MakeFace(pl).Face();
          const gp_Vec       w(pl.Axis().Direction());
          BRepAlgoAPI_Common beyond(part, BRepPrimAPI_MakeHalfSpace(wall, pl.Location().Translated(w)).Solid());
          BRepAlgoAPI_Common behind(part, BRepPrimAPI_MakeHalfSpace(wall, pl.Location().Translated(-w)).Solid());
          if (!beyond.IsDone() || !behind.IsDone())
            return slab;
          if (solid_count(beyond.Shape()) > 0)
            left.push_back(beyond.Shape());
          part = behind.Shape();
          if (solid_count(part) == 0)
            break;
        }
      off = left;
    }
    for (const TopoDS_Shape& o : off)
    {
      BRepAlgoAPI_Cut cut(r, o);
      if (!cut.IsDone() || solid_count(cut.Shape()) != 1)
        return slab;
      pass_sources(r, cut, sources);
      r = single_solid(cut.Shape());
    }
  }
  return r;
}

// Faces of `s` on one cylinder with opposite axis directions (our Boolean's slab pieces, sweep seed 195).
bool opposite_axis_cylinders(const TopoDS_Shape& s)
{
  std::vector<gp_Cylinder> cs;
  for (TopExp_Explorer x(s, TopAbs_FACE); x.More(); x.Next())
  {
    BRepAdaptor_Surface a(TopoDS::Face(x.Current()), false);
    if (a.GetType() != GeomAbs_Cylinder)
      continue;
    const gp_Cylinder c = a.Cylinder();
    for (const gp_Cylinder& o : cs)
      if (std::abs(o.Radius() - c.Radius()) < 1e-7 && o.Axis().Direction().Dot(c.Axis().Direction()) < -1 + 1e-9
          && gp_Lin(o.Axis()).Distance(c.Location()) < 1e-7)
        return true;
    cs.push_back(c);
  }
  return false;
}

// Cylinder faces of `s` on one axis line and radius, each put on the frame and the turn of the largest: unify then
// merges them into one face (seed 1223's boss: its inner wall's pieces on two frames, one left-handed, stayed five
// faces; its outer wall's pieces a turn apart made one face wound 1.5 turns, unorientable). Each face's edges get their
// curves on the new frame (a turn, mirror or shift of the old ones). `s` itself, `h` untouched, where nothing moves.
TopoDS_Shape cylinders_on_one_frame(const TopoDS_Shape& s, const TopoDS_Shape& in, HHist& h)
{
  struct Cyl
  {
    TopoDS_Face face;
    gp_Cylinder cy;
    double      area;
    gp_Pnt      mid;
    double      u0, v0;
  };
  std::vector<Cyl> cyls;
  for (TopExp_Explorer x(s, TopAbs_FACE); x.More(); x.Next())
  {
    const TopoDS_Face&  f = TopoDS::Face(x.Current());
    BRepAdaptor_Surface a(f, false);
    if (a.GetType() != GeomAbs_Cylinder || std::any_of(cyls.begin(), cyls.end(), [&](const Cyl& c) { return c.face.IsSame(f); }))
      continue;
    GProp_GProps g;
    BRepGProp::SurfaceProperties(f, g);
    double u0, u1, v0, v1;
    BRepTools::UVBounds(f, u0, u1, v0, v1);
    cyls.push_back({f, a.Cylinder(), g.Mass(), g.CentreOfMass(), u0, v0});
  }
  const auto same_line = [](const gp_Cylinder& a, const gp_Cylinder& b) {
    const double tol = 1e-7 * (1 + a.Radius());
    return std::abs(a.Radius() - b.Radius()) < tol && a.Axis().IsParallel(b.Axis(), 1e-9) &&
           gp_Lin(a.Axis()).Distance(b.Location()) < tol;
  };
  const auto same_frame = [](const gp_Cylinder& a, const gp_Cylinder& b) {
    const gp_Ax3 &p = a.Position(), &q = b.Position();
    return p.Location().Distance(q.Location()) < 1e-12 && p.Direction().IsEqual(q.Direction(), 1e-12) &&
           p.XDirection().IsEqual(q.XDirection(), 1e-12) && p.Direct() == q.Direct();
  };
  // The largest; between pieces of one area (a hole's wall cut in equal pieces, their areas apart only in the last
  // bits, which x86 and aarch64 round apart) the one starting lowest in u, then v, then the lowest centre. (OCCT's
  // pieces of 8eebe1e2's hole wall on one surface: put on the frame of its u pi..2pi piece, as x86 chose, unify left
  // them six faces.)
  const auto larger = [](const Cyl& a, const Cyl& b) {
    if (std::abs(a.area - b.area) > 1e-9 * std::max(a.area, b.area))
      return a.area > b.area;
    if (std::abs(a.u0 - b.u0) > 1e-9)
      return a.u0 < b.u0;
    if (std::abs(a.v0 - b.v0) > 1e-12)
      return a.v0 < b.v0;
    const double tol = 1e-9 * (1 + a.mid.Distance(gp::Origin()));
    for (int i = 1; i <= 3; ++i)
      if (std::abs(a.mid.Coord(i) - b.mid.Coord(i)) > tol)
        return a.mid.Coord(i) < b.mid.Coord(i);
    return false;
  };
  // Each face's target, and its (u, v) on the target's frame: (su * u + cu, sv * v + cv), a mirror when one frame is
  // left-handed (the target's normal is on the other side, the face and its wires turn over).
  struct Onto
  {
    size_t    to;
    bool      same, mirror;
    gp_Trsf2d tr;
    double    lo, hi;
  };
  std::vector<Onto> onto;
  for (const Cyl& c : cyls)
  {
    size_t to = &c - cyls.data();
    for (size_t o = 0; o < cyls.size(); ++o)
      if (same_line(c.cy, cyls[o].cy) && larger(cyls[o], cyls[to]))
        to = o;
    const bool same = same_frame(c.cy, cyls[to].cy);
    double     u0 = 0, v0 = 0, uu = 0.5, vu = 0, uv = 0, vv = 1;
    if (!same)
    {
      ElSLib::Parameters(cyls[to].cy, ElSLib::Value(0, 0, c.cy), u0, v0);
      ElSLib::Parameters(cyls[to].cy, ElSLib::Value(0.5, 0, c.cy), uu, vu);
      ElSLib::Parameters(cyls[to].cy, ElSLib::Value(0, 1, c.cy), uv, vv);
    }
    const double su = std::remainder(uu - u0, 2 * M_PI) > 0 ? 1.0 : -1.0, sv = vv - v0 > 0 ? 1.0 : -1.0;
    const bool   mirror = su != sv;
    gp_Trsf2d    tr;
    if (mirror)
      tr.SetMirror(gp_Ax2d(gp::Origin2d(), su < 0 ? gp_Dir2d(0, 1) : gp_Dir2d(1, 0)));
    else if (su < 0)
      tr.SetRotation(gp::Origin2d(), M_PI);
    gp_Trsf2d sh;
    sh.SetTranslation(gp_Vec2d(u0, v0));
    tr.PreMultiply(sh);
    double a0, a1, b0, b1;
    BRepTools::UVBounds(c.face, a0, a1, b0, b1);
    const double x0 = gp_Pnt2d(a0, b0).Transformed(tr).X(), x1 = gp_Pnt2d(a1, b0).Transformed(tr).X();
    onto.push_back({to, same, mirror, tr, std::min(x0, x1), std::max(x0, x1)});
  }
  // And onto one period: the first of the target's and its pieces' starts from which every piece fits within a turn (a
  // piece a turn off the rest gave unify a face wound 1.5 turns; sweep seed 897's hole wall, a full ring at its foot from
  // u 2.35 and pieces from 5.50, 8.64 and 7.72, stayed five faces on the target's period from 5.50). None fits: each
  // piece's middle within a turn of the target's start.
  const double eps = 1e-7;
  const auto   turns_to = [&](const Onto& o, double w) { return std::ceil((w - o.lo - eps) / (2 * M_PI)); };
  // Starts at one of the input's vertices first, then at a vertex unify keeps (an edge on none of the pieces ends there): a
  // ring's seam on it (dcede135's r 6 wall, its seam where the pieces only met, split both rims at a vertex the input
  // and another wall's edge keep; 2756e521's, between two such vertices, on the input's seam as OCCT's unify left it;
  // a0c44ecb's on the input's vertex, not where another wall's edge ends).
  TopTools_IndexedDataMapOfShapeListOfShape vedges, efaces;
  TopExp::MapShapesAndUniqueAncestors(s, TopAbs_VERTEX, TopAbs_EDGE, vedges);
  TopExp::MapShapesAndAncestors(s, TopAbs_EDGE, TopAbs_FACE, efaces);
  ShapeIMap inv;
  TopExp::MapShapes(in, TopAbs_VERTEX, inv);
  const auto rank = [&](size_t t, double w) {
    int at = 0;
    const auto piece = [&](const TopoDS_Shape& f) {
      return std::any_of(cyls.begin(), cyls.end(), [&](const Cyl& c) { return onto[&c - cyls.data()].to == t && c.face.IsSame(f); });
    };
    for (const Cyl& c : cyls)
    {
      if (onto[&c - cyls.data()].to != t)
        continue;
      for (TopExp_Explorer v(c.face, TopAbs_VERTEX); v.More(); v.Next())
      {
        double u, vv;
        ElSLib::Parameters(cyls[t].cy, BRep_Tool::Pnt(TopoDS::Vertex(v.Current())), u, vv);
        if (std::abs(std::remainder(u - w, 2 * M_PI)) > 1e-7)
          continue;
        const gp_Pnt p = BRep_Tool::Pnt(TopoDS::Vertex(v.Current()));
        for (int k = 1; k <= inv.Extent() && !(at & 2); ++k)
          if (BRep_Tool::Pnt(TopoDS::Vertex(inv(k))).Distance(p) < 1e-7)
            at |= 2;
        for (TopTools_ListIteratorOfListOfShape e(vedges.FindFromKey(v.Current())); e.More(); e.Next())
        {
          const TopTools_ListOfShape& fs = efaces.FindFromKey(e.Value());
          if (std::none_of(fs.begin(), fs.end(), piece))
            at |= 1;
        }
      }
    }
    return at;
  };
  std::vector<double> window(cyls.size(), 0);
  std::vector<bool>   fits(cyls.size(), false);
  for (size_t t = 0; t < cyls.size(); ++t)
  {
    if (onto[t].to != t)
      continue;
    window[t] = onto[t].lo;
    std::vector<size_t> starts{t};
    for (size_t i = 0; i < cyls.size(); ++i)
      if (i != t && onto[i].to == t)
        starts.push_back(i);
    std::vector<int> ranks(cyls.size(), 0);
    for (const size_t i : starts)
      ranks[i] = rank(t, onto[i].lo);
    std::stable_sort(starts.begin(), starts.end(), [&](size_t i, size_t j) { return ranks[i] > ranks[j]; });
    for (const size_t i : starts)
    {
      const double w = onto[i].lo;
      if (!std::all_of(onto.begin(), onto.end(), [&](const Onto& o) { return o.to != t || o.hi + 2 * M_PI * turns_to(o, w) <= w + 2 * M_PI + eps; }))
        continue;
      window[t] = w;
      fits[t]   = true;
      break;
    }
  }
  occ::handle<BRepTools_ReShape> rs = new BRepTools_ReShape;
  bool                           moved = false;
  BRep_Builder                   bb;
  for (const Cyl& c : cyls)
  {
    const Onto& o = onto[&c - cyls.data()];
    const Cyl*  to = &cyls[o.to];
    const bool  same = o.same, mirror = o.mirror;
    gp_Trsf2d   tr = o.tr;
    double      a0, a1, b0, b1;
    BRepTools::UVBounds(c.face, a0, a1, b0, b1);
    const double turns = fits[o.to] ? turns_to(o, window[o.to])
                                    : (to == &c ? 0.0 : -std::floor((gp_Pnt2d((a0 + a1) / 2, (b0 + b1) / 2).Transformed(tr).X() - to->u0) / (2 * M_PI)));
    if (same && turns == 0)
      continue;
    if (turns != 0)
    {
      gp_Trsf2d per;
      per.SetTranslation(gp_Vec2d(2 * M_PI * turns, 0));
      tr.PreMultiply(per);
    }
    TopLoc_Location                   loc;
    BRep_Tool::Surface(c.face, loc);
    occ::handle<Geom_Surface>         ns  = new Geom_CylindricalSurface(to->cy);
    if (!loc.IsIdentity())
      ns = occ::down_cast<Geom_Surface>(ns->Transformed(loc.Transformation().Inverted()));
    const TopoDS_Face fw = TopoDS::Face(c.face.Oriented(TopAbs_FORWARD));
    TopoDS_Face       nf;
    bb.MakeFace(nf, ns, loc, BRep_Tool::Tolerance(fw));
    for (TopoDS_Iterator w(fw); w.More(); w.Next())
    {
      for (TopExp_Explorer e(w.Value(), TopAbs_EDGE); e.More(); e.Next())
      {
        const TopoDS_Edge& ed = TopoDS::Edge(e.Current());
        double             f1, l1;
        const occ::handle<Geom2d_Curve> c1 = BRep_Tool::CurveOnSurface(TopoDS::Edge(ed.Oriented(TopAbs_FORWARD)), fw, f1, l1);
        if (c1.IsNull())
          return s;
        const occ::handle<Geom2d_Curve> n1 = occ::down_cast<Geom2d_Curve>(c1->Transformed(tr));
        if (BRep_Tool::IsClosed(ed, fw))
        {
          if (mirror)
            return s;
          double f2, l2;
          const occ::handle<Geom2d_Curve> c2 = BRep_Tool::CurveOnSurface(TopoDS::Edge(ed.Oriented(TopAbs_REVERSED)), fw, f2, l2);
          if (c2.IsNull())
            return s;
          bb.UpdateEdge(TopoDS::Edge(ed.Oriented(TopAbs_FORWARD)), n1, occ::down_cast<Geom2d_Curve>(c2->Transformed(tr)), ns, loc, BRep_Tool::Tolerance(ed));
        }
        else
          bb.UpdateEdge(ed, n1, ns, loc, BRep_Tool::Tolerance(ed));
      }
      bb.Add(nf, mirror ? w.Value().Reversed() : w.Value());
    }
    rs->Replace(fw, mirror ? nf.Reversed() : nf);
    moved = true;
  }
  if (!moved)
    return s;
  const TopoDS_Shape r = rs->Apply(s);
  if (std::getenv("NOSHAPE_SHELL_DEBUG"))
    std::fprintf(stderr, "slabs: cylinder faces put on one frame (valid %d)\n", (int)BRepCheck_Analyzer(r).IsValid());
  h = rs->History();
  return r;
}

// A vertex OCCT's fuse merged keeps the tolerance of the merge after the common leaves only edges ending on it (0.38 mm
// on sweep seed 1223's first Shell, its edges at 0); the next Shell's slabs inherit it and their fuse fails. Narrowed to
// what its edges need, on vertices the part doesn't share.
static void narrow_new_vertices(const TopoDS_Shape& r, const TopoDS_Shape& part)
{
  ShapeIMap shared;
  TopExp::MapShapes(part, TopAbs_VERTEX, shared);
  TopTools_IndexedDataMapOfShapeListOfShape edges, faces;
  TopExp::MapShapesAndAncestors(r, TopAbs_VERTEX, TopAbs_EDGE, edges);
  TopExp::MapShapesAndAncestors(r, TopAbs_EDGE, TopAbs_FACE, faces);
  ShapeAnalysis_Edge sae;
  for (int i = 1; i <= edges.Extent(); ++i)
  {
    const TopoDS_Vertex v = TopoDS::Vertex(edges.FindKey(i));
    if (shared.Contains(v))
      continue;
    double need = Precision::Confusion();
    for (TopTools_ListIteratorOfListOfShape it(edges.FindFromIndex(i)); it.More(); it.Next())
    {
      const TopoDS_Edge e = TopoDS::Edge(it.Value());
      const bool first = v.IsSame(TopExp::FirstVertex(e)), last = v.IsSame(TopExp::LastVertex(e));
      const auto at = [&](double t1, double t2) {
        need = std::max(need, std::max(first ? t1 : 0.0, last ? t2 : 0.0));
      };
      need = std::max(need, BRep_Tool::Tolerance(e));
      double t1 = 0, t2 = 0;
      sae.CheckVertexTolerance(e, t1, t2);
      at(t1, t2);
      if (const int k = faces.FindIndex(e))
        for (TopTools_ListIteratorOfListOfShape f(faces.FindFromIndex(k)); f.More(); f.Next())
        {
          t1 = t2 = 0;
          sae.CheckVertexTolerance(e, TopoDS::Face(f.Value()), t1, t2);
          at(t1, t2);
        }
    }
    if (BRep_Tool::Tolerance(v) > 10 * need)
      ShapeFix_ShapeTolerance().SetTolerance(v, need, TopAbs_VERTEX);
  }
}

// The result's own edges (none of `solid`'s) whose curve on a face strays past 1e-6 of the edge (a unified ellipse on a
// hole's cylinder, 63 um off: OCCT's area and volume integrals follow those curves, fuzz shell f815832c's band
// 25.406 mm2 for its 25.282 and the part 0.2 mm3 short) get that curve projected again; their tolerance follows.
// Put back as they were when the result isn't a valid solid after it (seed 599's slabs).
void refit_loose_pcurves(const TopoDS_Shape& r, const TopoDS_Shape& solid)
{
  struct Was
  {
    TopoDS_Edge e;
    double tol;
    bool same_parameter, same_range;
    std::vector<std::tuple<TopoDS_Face, occ::handle<Geom2d_Curve>, double, double>> pcurves;
    std::vector<std::pair<TopoDS_Shape, double>> vertices;
  };
  std::vector<Was> was;
  ShapeIMap own;
  TopExp::MapShapes(solid, TopAbs_EDGE, own);
  ShapeAncMap ef;
  TopExp::MapShapesAndAncestors(r, TopAbs_EDGE, TopAbs_FACE, ef);
  for (int i = 1; i <= ef.Extent(); ++i)
  {
    const TopoDS_Edge& e = TopoDS::Edge(ef.FindKey(i));
    if (own.Contains(e) || BRep_Tool::Degenerated(e) || BRep_Tool::Tolerance(e) < 1e-6)
      continue;
    std::vector<TopoDS_Face> loose;
    bool closed = false;
    for (ShapeList::Iterator it(ef(i)); it.More(); it.Next())
    {
      const TopoDS_Face& f = TopoDS::Face(it.Value());
      closed = closed || BRep_Tool::IsClosed(e, f);
      double dev = 0;
      ShapeAnalysis_Edge().CheckSameParameter(e, f, dev);
      if (dev >= 1e-6)
        loose.push_back(f);
    }
    if (closed || loose.empty())
      continue;
    Was w{e, BRep_Tool::Tolerance(e), BRep_Tool::SameParameter(e), BRep_Tool::SameRange(e), {}, {}};
    for (ShapeList::Iterator it(ef(i)); it.More(); it.Next())
    {
      const TopoDS_Face& f = TopoDS::Face(it.Value());
      double a = 0, b = 0;
      const occ::handle<Geom2d_Curve> c = BRep_Tool::CurveOnSurface(e, f, a, b);
      w.pcurves.emplace_back(f, c, a, b);
    }
    for (TopExp_Explorer v(e, TopAbs_VERTEX); v.More(); v.Next())
      w.vertices.emplace_back(v.Current(), BRep_Tool::Tolerance(TopoDS::Vertex(v.Current())));
    was.push_back(w);
    for (const TopoDS_Face& f : loose)
    {
      // (Taken off first: ShapeFix's own removal keeps a curve that lies within the edge's tolerance.)
      BRep_Builder().UpdateEdge(e, occ::handle<Geom2d_Curve>(), f, BRep_Tool::Tolerance(e));
      ShapeFix_Edge().FixAddPCurve(e, f, false, 1e-7);
    }
    BRep_Builder().SameParameter(e, false);
    ShapeFix_Edge().FixSameParameter(e);
  }
  if (was.empty() || valid_solid(r))
    return;
  BRep_Builder bb;
  for (const Was& w : was)
  {
    for (const auto& [f, c, a, b] : w.pcurves)
    {
      bb.UpdateEdge(w.e, c, f, w.tol);
      bb.Range(w.e, f, a, b);
    }
    occ::down_cast<BRep_TEdge>(w.e.TShape())->Tolerance(w.tol);
    bb.SameParameter(w.e, w.same_parameter);
    bb.SameRange(w.e, w.same_range);
    for (const auto& [v, t] : w.vertices)
      occ::down_cast<BRep_TVertex>(v.TShape())->Tolerance(t);
  }
}

thread_local uint32_t t_slab_redos = 0;

// Whether each of `faces` has a slab of another's just behind it (d < 0: inside the part, else outside).
bool all_covered(const std::vector<TopoDS_Face>& faces, const ShapeList& slabs, double d)
{
  for (const TopoDS_Face& f : faces)
  {
    gp_Pnt p;
    gp_Dir n;
    if (!inner_point(f, p, n))
      continue;
    const gp_Pnt q  = p.Translated(gp_Vec(n) * (d * 1e-2));
    bool         in = false;
    for (ShapeList::Iterator it(slabs); it.More() && !in; it.Next())
    {
      Bnd_Box box;
      BRepBndLib::Add(it.Value(), box);
      in = !box.IsOut(q) && BRepClass3d_SolidClassifier(it.Value(), q, 1e-7).State() != TopAbs_OUT;
    }
    if (!in)
      return false;
  }
  return true;
}

// `s` without the edges and vertices inside its faces, `hist` the faces changed; `s` itself (`hist` null) where none.
static TopoDS_Shape without_internal(const TopoDS_Shape& s, HHist& hist)
{
  occ::handle<BRepTools_ReShape> rs  = new BRepTools_ReShape;
  bool                           any = false;
  ShapeIMap                      faces;
  TopExp::MapShapes(s, TopAbs_FACE, faces);
  for (int i = 1; i <= faces.Extent(); ++i)
    if (const TopoDS_Shape nf = without_inner_edges(faces(i)); !nf.IsNull())
      rs->Replace(faces(i), nf), any = true;
  if (!any)
    return s;
  const TopoDS_Shape out = rs->Apply(s);
  if (out.IsNull())
    return s;
  hist = rs->History();
  return out;
}

// A body's solids, loaded once, to ask of many points whether one lies in or on it.
struct InSolids
{
  std::vector<std::pair<Bnd_Box, std::unique_ptr<BRepClass3d_SolidClassifier>>> of;
  explicit InSolids(const TopoDS_Shape& s)
  {
    for (TopExp_Explorer x(s, TopAbs_SOLID); x.More(); x.Next())
    {
      Bnd_Box b;
      BRepBndLib::Add(x.Current(), b);
      b.Enlarge(1e-6);
      of.emplace_back(b, std::make_unique<BRepClass3d_SolidClassifier>(x.Current()));
    }
  }
  bool operator()(const gp_Pnt& q)
  {
    return std::any_of(of.begin(), of.end(), [&](auto& c) {
      if (c.first.IsOut(q))
        return false;
      c.second->Perform(q, 1e-7);
      return c.second->State() != TopAbs_OUT;
    });
  }
};

// A shape's faces, to ask of many points whether one lies on them: only those it may lie on by their boxes and planes.
struct OnFaces
{
  struct One
  {
    TopoDS_Face           f;
    Bnd_Box               box;
    std::optional<gp_Pln> plane;
  };
  std::vector<One> of;
  void add(const TopoDS_Face& f)
  {
    One o{f, {}, {}};
    BRepBndLib::Add(f, o.box);
    o.box.Enlarge(1e-6);
    if (const BRepAdaptor_Surface on(f, false); on.GetType() == GeomAbs_Plane)
      o.plane = on.Plane();
    of.push_back(o);
  }
  bool operator()(const gp_Pnt& q) const
  {
    return std::any_of(of.begin(), of.end(), [&](const One& o) {
      if (o.box.IsOut(q) || (o.plane && o.plane->Distance(q) > 1e-6))
        return false;
      const BRepExtrema_DistShapeShape d(BRepBuilderAPI_MakeVertex(q).Vertex(), o.f);
      return d.IsDone() && d.Value() < 1e-6;
    });
  }
};

// `gap`, a piece of the wall of the kept face `f`, joined to that face's slab among `tools` where the two make one solid.
void join_to_slab(TopoDS_Shape gap, const TopoDS_Face& f, double t, ShapeList& tools, SourceMap& sources)
{
  gp_Pnt p;
  gp_Dir n;
  if (inner_point(f, p, n))
    for (ShapeList::Iterator y(tools); y.More(); y.Next())
    {
      BRepClass3d_SolidClassifier in(y.Value());
      in.Perform(p.Translated(gp_Vec(n) * (t / 2)), Precision::Confusion());
      if (in.State() != TopAbs_IN)
        continue;
      BRepAlgoAPI_Fuse both(y.Value(), gap);
      if (!both.IsDone() || solid_count(both.Shape()) != 1)
        continue;
      both.SimplifyResult();
      pass_sources(y.Value(), both, sources);
      pass_sources(gap, both, sources);
      gap = single_solid(both.Shape());
      tools.Remove(y);
      break;
    }
  tools.Append(gap);
}

// Where the outward wall of the flat face `f` (normal `n`) ends by its straight edges within `reach` of its corner `V`
// that aren't at that corner: planes, each with the side the wall is on. By a flat face it ends at that face's wall's
// outside, by one it runs smoothly into at the edge, by an opening at its plane; by a face that turns in nowhere.
std::vector<std::pair<gp_Pnt, gp_Dir>> wall_ends(const TopoDS_Face& f, const gp_Dir& n, const gp_Pnt& V, double reach,
                                                 const ShapeAncMap& ef, const ShapeIMap& rm, double t)
{
  std::vector<std::pair<gp_Pnt, gp_Dir>> ends;
  const TopoDS_Vertex at = BRepBuilderAPI_MakeVertex(V).Vertex();
  for (TopExp_Explorer x(f, TopAbs_EDGE); x.More(); x.Next())
  {
    const TopoDS_Edge& e = TopoDS::Edge(x.Current());
    if (!ef.Contains(e) || BRep_Tool::Degenerated(e))
      continue;
    const BRepAdaptor_Curve c(e);
    if (c.GetType() != GeomAbs_Line)
      continue;
    const BRepExtrema_DistShapeShape d(at, e);
    if (!d.IsDone() || d.Value() < 1e-6 || d.Value() > reach)
      continue;
    const gp_Pnt mid = c.Value((c.FirstParameter() + c.LastParameter()) / 2);
    gp_Dir       away = gp_Vec(c.Line().Direction()).Crossed(gp_Vec(n));
    if (e.Orientation() == TopAbs_REVERSED)
      away.Reverse();
    for (const TopoDS_Shape& g : ef.FindFromKey(e))
    {
      gp_Pnt p;
      gp_Dir m;
      if (g.IsSame(f) || !inner_point(TopoDS::Face(g), p, m))
        continue;
      const bool flat = BRepAdaptor_Surface(TopoDS::Face(g), false).GetType() == GeomAbs_Plane;
      if (!flat)
        m = normal_at(TopoDS::Face(g), mid);
      const double turn = m.Dot(away);
      if (rm.Contains(g) && turn > 1e-6)
        ends.emplace_back(mid, flat ? m.Reversed() : away.Reversed());
      else if (m.IsEqual(n, 1e-6))
        ends.emplace_back(mid, away.Reversed());
      else if (flat && turn > 1e-6)
        ends.emplace_back(mid.Translated(gp_Vec(m) * t), m.Reversed());
    }
  }
  ends.erase(std::remove_if(ends.begin(), ends.end(), [&](const auto& y) { return gp_Vec(y.first, V).Dot(gp_Vec(y.second)) < 1e-7; }), ends.end());
  return ends;
}

// Outward: what the walls of the flat faces `on` that run on past a flat opening's plane at its corner `vx` leave open
// there: each slab ends square to its edge with the next kept face, short of the plane where the corner is obtuse.
// That gap, for each such edge, joined to the slab; the walls beside it mitred.
void walls_to_openings(const TopoDS_Shape& part, const ShapeAncMap& ef, const ShapeAncMap& vfaces, const ShapeIMap& rm,
                       const std::vector<TopoDS_Shape>& ended, double t, ShapeList& tools, SourceMap& sources)
{
  struct Wall
  {
    TopoDS_Face f;
    gp_Pnt      p;
    gp_Dir      n;
    bool        past;
  };
  ShapeAncMap ve;
  TopExp::MapShapesAndAncestors(part, TopAbs_VERTEX, TopAbs_EDGE, ve);
  for (int i = 1; i <= vfaces.Extent(); ++i)
  {
    const TopoDS_Vertex vx = TopoDS::Vertex(vfaces.FindKey(i));
    const gp_Pnt        V  = BRep_Tool::Pnt(vx);
    ShapeIMap           at;
    for (const TopoDS_Shape& g : vfaces(i))
      at.Add(g);
    TopoDS_Shape      open;
    std::vector<Wall> walls;
    bool              flat = at.Extent() > 2;
    for (int k = 1; k <= at.Extent() && flat; ++k)
    {
      Wall w{TopoDS::Face(at(k)), gp_Pnt(), gp_Dir(), false};
      flat = BRepAdaptor_Surface(w.f, false).GetType() == GeomAbs_Plane && inner_point(w.f, w.p, w.n) && !(rm.Contains(w.f) && !open.IsNull());
      if (!rm.Contains(w.f))
        walls.push_back(w);
      else
        open = w.f;
    }
    if (!flat || open.IsNull() || std::none_of(ended.begin(), ended.end(), [&](const TopoDS_Shape& x) { return x.IsSame(open); }))
      continue;
    gp_Pnt o;
    gp_Dir n;
    inner_point(TopoDS::Face(open), o, n);
    // (The edges at the corner tell where each face goes from there.)
    const auto along = [&](const TopoDS_Edge& e) {
      gp_Vec a(V, BRep_Tool::Pnt(TopExp::FirstVertex(e))), b(V, BRep_Tool::Pnt(TopExp::LastVertex(e)));
      return (a.Magnitude() > b.Magnitude() ? a : b).Normalized();
    };
    ShapeIMap es;
    for (const TopoDS_Shape& e : ve.FindFromKey(vx))
      es.Add(e);
    for (const TopoDS_Shape& e : es)
      for (Wall& w : walls)
        if (ef.Contains(e) && std::any_of(ef.FindFromKey(e).begin(), ef.FindFromKey(e).end(), [&](const TopoDS_Shape& g) { return g.IsSame(w.f); }))
          w.past = w.past || along(TopoDS::Edge(e)).Dot(gp_Vec(n)) > 1e-6;
    for (const Wall& w : walls)
    {
      if (!w.past || std::abs(w.n.Dot(n)) > 1 - 1e-9)
        continue;
      for (const TopoDS_Shape& x : es)
      {
        const TopoDS_Edge& e = TopoDS::Edge(x);
        if (!ef.Contains(e) || BRepAdaptor_Curve(e).GetType() != GeomAbs_Line)
          continue;
        const ShapeList& two = ef.FindFromKey(e);
        const auto beside = std::find_if(walls.begin(), walls.end(), [&](const Wall& y) {
          return !y.f.IsSame(w.f) && std::any_of(two.begin(), two.end(), [&](const TopoDS_Shape& g) { return g.IsSame(y.f); });
        });
        if (beside == walls.end() || std::none_of(two.begin(), two.end(), [&](const TopoDS_Shape& g) { return g.IsSame(w.f); }))
          continue;
        const gp_Vec a = along(e);
        gp_Vec       off = gp_Vec(w.n).Crossed(a); // away from the face, in its plane
        if (off.Dot(gp_Vec(V, w.p)) > 0)
          off.Reverse();
        const double far_off = 2 * t + 2 * t / std::sqrt(1 - std::pow(w.n.Dot(n), 2));
        const double l       = std::min(far_off, 50 * t);
        const gp_Pnt s       = V.Translated(a * -l);
        const gp_Pnt u       = beside->past ? V : V.Translated(a * l);
        TopoDS_Shape gap = BRepPrimAPI_MakePrism(BRepBuilderAPI_MakeFace(BRepBuilderAPI_MakePolygon(s, u, u.Translated(off * l),
                                                                                                     s.Translated(off * l), true)
                                                                             .Wire())
                                                     .Face(),
                                                 gp_Vec(w.n) * t)
                               .Shape();
        for (TopExp_Explorer y(gap, TopAbs_FACE); y.More(); y.Next())
          sources.Bind(y.Current(), Source{w.f, (uint8_t)REL_GENERATED});
        const auto keep = [&](const gp_Pnt& q, const gp_Dir& side) {
          BRepAlgoAPI_Common cm(gap, BRepPrimAPI_MakeHalfSpace(BRepBuilderAPI_MakeFace(gp_Pln(q, side)).Face(), q.Translated(gp_Vec(side) * t)).Solid());
          if (!cm.IsDone() || solid_count(cm.Shape()) != 1)
            return false;
          pass_sources(gap, cm, sources);
          gap = single_solid(cm.Shape());
          return true;
        };
        bool some = keep(o, n);
        for (const Wall& y : walls)
          some = some && (!y.past || y.f.IsSame(w.f) || keep(y.p.Translated(gp_Vec(y.n) * t), y.n.Reversed()));
        for (const auto& [q, side] : wall_ends(w.f, w.n, V, 2 * l, ef, rm, t))
          some = some && keep(q, side);
        if (!some || !BRepCheck_Analyzer(gap).IsValid() || volume_of(gap) < 1e-6 * t * t * t)
          continue;
        if (std::getenv("NOSHAPE_SHELL_DEBUG"))
          std::fprintf(stderr, "slabs: a wall run on to an opening's plane at (%.4f %.4f %.4f) mm: %.6g\n", V.X() * 1e3, V.Y() * 1e3, V.Z() * 1e3, volume_of(gap));
        join_to_slab(gap, w.f, t, tools, sources);
      }
    }
  }
}

// Those of an outward Shell's slabs and fillers that stand on the part past the plane at `o` with normal `n` (a point of
// their edges there lies on the part), or on another kept face in that plane (two blocks side by side on a web). None
// where the part ends at the opening.
ShapeList walls_past(const ShapeList& tools, const TopoDS_Shape& solid, const std::vector<TopoDS_Shape>& removed, const gp_Pnt& o,
                     const gp_Dir& n)
{
  OnFaces beside, part;
  for (TopExp_Explorer x(solid, TopAbs_FACE); x.More(); x.Next())
  {
    part.add(TopoDS::Face(x.Current()));
    gp_Pnt p;
    gp_Dir m;
    if (!part.of.back().plane || !inner_point(TopoDS::Face(x.Current()), p, m)
        || !m.IsEqual(n, 1e-6) || std::abs(gp_Vec(o, p).Dot(gp_Vec(n))) > 1e-6
        || std::any_of(removed.begin(), removed.end(), [&](const TopoDS_Shape& g) { return g.IsSame(x.Current()); }))
      continue;
    beside.add(TopoDS::Face(x.Current()));
  }
  // The points of a shape's edges past the plane, or in it.
  const auto over = [&](const TopoDS_Shape& s, bool in) {
    std::vector<gp_Pnt> at;
    ShapeIMap           es;
    TopExp::MapShapes(s, TopAbs_EDGE, es);
    for (int i = 1; i <= es.Extent(); ++i)
    {
      const TopoDS_Edge& e = TopoDS::Edge(es(i));
      if (BRep_Tool::Degenerated(e))
        continue;
      const BRepAdaptor_Curve c(e);
      for (int k = 0; k <= 8; ++k)
      {
        const gp_Pnt q = c.Value(c.FirstParameter() + (c.LastParameter() - c.FirstParameter()) * k / 8);
        const double h = gp_Vec(o, q).Dot(gp_Vec(n));
        if (in ? std::abs(h) <= 1e-6 : h > 1e-6)
          at.push_back(q);
      }
    }
    return at;
  };
  ShapeList  out;
  const bool past = !over(solid, false).empty();
  if (!past && beside.of.empty())
    return out;
  std::optional<InSolids> within;
  if (past)
    within.emplace(solid);
  const auto on_part = [&](const gp_Pnt& q) { return part(q) || (*within)(q); };
  // The part's own points past the plane, and those of its other faces in it: a corner's filler starts a little inside the
  // part, none of its edges on the part's (a slot's mitre over a slot opened further down was cut off, a notch to the hollow).
  std::vector<gp_Pnt> stands = over(solid, false);
  for (const OnFaces::One& b : beside.of)
    for (const gp_Pnt& q : over(b.f, true))
      stands.push_back(q);
  // Its corners in the plane, away from the openings, that it runs on past: all the walls over one stay (a duct's
  // corner level with an opening across it lost its pieces past the plane).
  ShapeIMap at_openings;
  for (const TopoDS_Shape& g : removed)
    TopExp::MapShapes(g, TopAbs_VERTEX, at_openings);
  ShapeAncMap ve;
  TopExp::MapShapesAndAncestors(solid, TopAbs_VERTEX, TopAbs_EDGE, ve);
  for (int i = 1; past && i <= ve.Extent(); ++i)
  {
    const gp_Pnt v = BRep_Tool::Pnt(TopoDS::Vertex(ve.FindKey(i)));
    if (std::abs(gp_Vec(o, v).Dot(gp_Vec(n))) <= 1e-6 && !at_openings.Contains(ve.FindKey(i)) &&
        std::any_of(ve(i).begin(), ve(i).end(), [&](const TopoDS_Shape& e) { return !over(e, false).empty(); }))
      stands.push_back(v);
  }
  for (const TopoDS_Shape& x : tools)
  {
    std::vector<gp_Pnt> at = past ? over(x, false) : std::vector<gp_Pnt>();
    bool                on = std::any_of(at.begin(), at.end(), on_part);
    if (!on && !beside.of.empty())
      at = over(x, true), on = std::any_of(at.begin(), at.end(), [&](const gp_Pnt& q) { return beside(q); });
    if (!on)
    {
      Bnd_Box b;
      BRepBndLib::Add(x, b);
      std::optional<InSolids> in;
      for (size_t k = 0; k < stands.size() && !on; ++k)
        if (!b.IsOut(stands[k]))
        {
          if (!in)
            in.emplace(x);
          on = (*in)(stands[k]);
        }
    }
    if (on)
      out.Append(x);
  }
  return out;
}

// Whether `r` is in more pieces than `part`.
bool more_solids(const TopoDS_Shape& r, const TopoDS_Shape& part)
{
  const auto count = [](const TopoDS_Shape& s) {
    int n = 0;
    for (TopExp_Explorer x(s, TopAbs_SOLID); x.More(); x.Next())
      ++n;
    return n;
  };
  return count(r) > std::max(1, count(part));
}

// An outward Shell's slabs `tools` that don't stand on the part past a flat opening's plane (walls_past) cut off there,
// where some do; those openings in `ended`. The ones far from the opening stay whole: they only cross its plane (a tablet
// stand's top edge beside the plane of an opening at its foot). False where a slab can't be cut.
bool trimmed_past_openings(ShapeList& tools, const TopoDS_Shape& solid, const std::vector<TopoDS_Shape>& removed, double t,
                           std::vector<TopoDS_Shape>& ended, SourceMap& sources)
{
  struct End
  {
    TopoDS_Shape opening;
    gp_Pnt       p;
    gp_Dir       n;
    ShapeList    kept;
  };
  std::vector<End> ends;
  for (const TopoDS_Shape& g : removed)
  {
    End e;
    if (BRepAdaptor_Surface(TopoDS::Face(g)).GetType() != GeomAbs_Plane || !inner_point(TopoDS::Face(g), e.p, e.n))
      continue;
    e.kept = walls_past(tools, solid, removed, e.p, e.n);
    if (e.kept.IsEmpty())
      continue;
    e.opening = g;
    ends.push_back(e);
    ended.push_back(g);
  }
  if (ends.empty())
    return true;
  ShapeList out;
  for (const TopoDS_Shape& x : tools)
  {
    std::vector<TopoDS_Shape> pieces{x};
    for (const End& e : ends)
    {
      if (std::any_of(e.kept.begin(), e.kept.end(), [&](const TopoDS_Shape& k) { return k.IsSame(x); }))
        continue;
      std::vector<TopoDS_Shape> before;
      for (const TopoDS_Shape& y : pieces)
      {
        Bnd_Box b;
        BRepBndLib::AddOptimal(y, b, false, false);
        if (b.IsVoid())
          continue;
        double lo = 1e100, hi = -1e100;
        for (const double u : {b.CornerMin().X(), b.CornerMax().X()})
          for (const double v : {b.CornerMin().Y(), b.CornerMax().Y()})
            for (const double w : {b.CornerMin().Z(), b.CornerMax().Z()})
            {
              const double h = gp_Vec(e.p, gp_Pnt(u, v, w)).Dot(gp_Vec(e.n));
              lo = std::min(lo, h), hi = std::max(hi, h);
            }
        const bool stays = hi < 1e-7 || [&] {
          const BRepExtrema_DistShapeShape d(y, e.opening);
          return d.IsDone() && d.Value() > 3.0 * t;
        }();
        if (stays)
          before.push_back(y);
        if (stays || lo > -1e-7)
          continue;
        BRepAlgoAPI_Common cm(y, BRepPrimAPI_MakeHalfSpace(BRepBuilderAPI_MakeFace(gp_Pln(e.p, e.n)).Face(), e.p.Translated(gp_Vec(e.n) * -1.0)).Solid());
        if (!cm.IsDone() || cm.HasErrors())
          return false;
        pass_sources(y, cm, sources);
        for (TopExp_Explorer z(cm.Shape(), TopAbs_SOLID); z.More(); z.Next())
          before.push_back(z.Current());
      }
      pieces = before;
    }
    for (const TopoDS_Shape& y : pieces)
      out.Append(y);
  }
  if (std::getenv("NOSHAPE_SHELL_DEBUG"))
    std::fprintf(stderr, "slabs: %d walls kept past an opening's plane, %d slabs for %d\n", ends[0].kept.Extent(), out.Extent(), tools.Extent());
  tools = out;
  return !tools.IsEmpty();
}

// Outward, past a flat opening's plane: a filler of a corner of flat faces before it that reaches past it, held within
// the walls of those of the corner's faces that go on there (the others' walls end at the plane).
bool fillers_within_walls(ShapeList& tools, const ShapeAncMap& vfaces, const std::vector<TopoDS_Shape>& ended, double t, SourceMap& sources)
{
  struct Wall
  {
    gp_Pnt p;
    gp_Dir n;
  };
  for (const TopoDS_Shape& open : ended)
  {
    gp_Pnt o;
    gp_Dir n;
    if (!inner_point(TopoDS::Face(open), o, n))
      continue;
    const auto over = [&](const gp_Pnt& q) { return gp_Vec(o, q).Dot(gp_Vec(n)); };
    for (int i = 1; i <= vfaces.Extent(); ++i)
    {
      const gp_Pnt V = BRep_Tool::Pnt(TopoDS::Vertex(vfaces.FindKey(i)));
      if (over(V) > -1e-7 || over(V) < -3 * t)
        continue;
      ShapeIMap at;
      for (const TopoDS_Shape& g : vfaces(i))
        at.Add(g);
      std::vector<Wall> on;
      bool              flat = true, ends = false;
      for (const TopoDS_Shape& g : at)
      {
        Wall w;
        flat = flat && BRepAdaptor_Surface(TopoDS::Face(g), false).GetType() == GeomAbs_Plane && inner_point(TopoDS::Face(g), w.p, w.n);
        double hi = -1e100;
        for (TopExp_Explorer x(g, TopAbs_VERTEX); x.More(); x.Next())
          hi = std::max(hi, over(BRep_Tool::Pnt(TopoDS::Vertex(x.Current()))));
        if (hi > 1e-7)
          on.push_back(w);
        else
          ends = true;
      }
      const bool in = flat && std::all_of(on.begin(), on.end(), [&](const Wall& a) {
        return std::all_of(on.begin(), on.end(), [&](const Wall& b) { return gp_Vec(a.p, b.p).Dot(gp_Vec(a.n)) < 1e-7; });
      });
      if (!in || !ends || on.empty())
        continue;
      ShapeList out;
      for (const TopoDS_Shape& x : tools)
      {
        double lo = 1e100, hi = -1e100, off = 0;
        ShapeIMap vs;
        TopExp::MapShapes(x, TopAbs_VERTEX, vs);
        std::vector<const Wall*> beyond;
        for (const TopoDS_Shape& v : vs)
        {
          const gp_Pnt q = BRep_Tool::Pnt(TopoDS::Vertex(v));
          lo = std::min(lo, over(q)), hi = std::max(hi, over(q)), off = std::max(off, q.Distance(V));
          for (const Wall& w : on)
            if (over(q) > 1e-7 && gp_Vec(w.p, q).Dot(gp_Vec(w.n)) > t + 1e-7 && std::find(beyond.begin(), beyond.end(), &w) == beyond.end())
              beyond.push_back(&w);
        }
        if (hi < 1e-7 || beyond.empty() || off > 5 * t)
        {
          out.Append(x);
          continue;
        }
        const auto cut = [&](const TopoDS_Shape& y, const gp_Pnt& q, const gp_Dir& side) {
          BRepAlgoAPI_Common cm(y, BRepPrimAPI_MakeHalfSpace(BRepBuilderAPI_MakeFace(gp_Pln(q, side)).Face(), q.Translated(gp_Vec(side) * t)).Solid());
          if (!cm.IsDone() || cm.HasErrors())
            return TopoDS_Shape();
          pass_sources(y, cm, sources);
          return cm.Shape();
        };
        TopoDS_Shape past = lo > -1e-7 ? x : cut(x, o, n);
        const TopoDS_Shape before = lo > -1e-7 ? TopoDS_Shape() : cut(x, o, n.Reversed());
        for (const Wall* w : beyond)
          past = past.IsNull() ? past : cut(past, w->p.Translated(gp_Vec(w->n) * t), w->n.Reversed());
        if (past.IsNull() || (before.IsNull() && lo < -1e-7))
          return false;
        for (const TopoDS_Shape& y : {past, before})
          for (TopExp_Explorer z(y, TopAbs_SOLID); z.More(); z.Next())
            out.Append(z.Current());
        if (std::getenv("NOSHAPE_SHELL_DEBUG"))
          std::fprintf(stderr, "slabs: a filler at (%.4f %.4f %.4f) mm held within the walls past an opening\n", V.X() * 1e3, V.Y() * 1e3, V.Z() * 1e3);
      }
      tools = out;
    }
  }
  return true;
}

// Whether an outward Shell's cut `c` of its slabs' union left out the wall over a kept face: the point half a wall over
// the face, in the union, outside the solid and before the openings' planes `ends`.
bool cut_lost_wall(const TopoDS_Shape& c, const TopoDS_Shape& all, const TopoDS_Shape& solid, const std::vector<TopoDS_Shape>& removed,
                   const std::vector<std::pair<gp_Pnt, gp_Dir>>& ends, double t, gp_Pnt* where = nullptr)
{
  const double left = volume_of(c), whole = volume_of(all);
  // (More than there was: the cut took the space round a piece for the piece.)
  if (left > 1.001 * whole)
    return true;
  if (left > 0.999 * whole)
    return false;
  InSolids                in_cut(c);
  std::optional<InSolids> in_all, in_part; // (loaded where a point isn't in the cut)
  for (TopExp_Explorer x(solid, TopAbs_FACE); x.More(); x.Next())
  {
    gp_Pnt p;
    gp_Dir n;
    if (std::any_of(removed.begin(), removed.end(), [&](const TopoDS_Shape& g) { return g.IsSame(x.Current()); })
        || !inner_point(TopoDS::Face(x.Current()), p, n))
      continue;
    const gp_Pnt q = p.Translated(gp_Vec(n) * (0.5 * t));
    if (std::any_of(ends.begin(), ends.end(), [&](const auto& e) {
          const gp_Vec m(e.second);
          return gp_Vec(e.first, q).Dot(m) > -1e-7 && gp_Vec(e.first, p).Dot(m) < -1e-7;
        }))
      continue;
    if (in_cut(q))
      continue;
    if (!in_all)
      in_all.emplace(all), in_part.emplace(solid);
    if ((*in_all)(q) && !(*in_part)(q))
    {
      if (where != nullptr)
        *where = q;
      return true;
    }
  }
  return false;
}

// The wall's corner over a vertex of flat kept faces `fs` (normals `n`), all its edges outer ones but one, or all inner
// ones but one: the part's corner with each face moved out to its offset, in a box about the vertex reaching a little past
// where the walls meet. Its convex pieces; none for any other corner, nor where an edge is shorter than the box.
std::vector<TopoDS_Shape> mixed_corner(const TopoDS_Shape& part, const std::vector<TopoDS_Face>& fs, const std::vector<gp_Vec>& n, const TopoDS_Vertex& vx,
                                       const ShapeAncMap& ve, double d, double loose)
{
  const gp_Pnt V = BRep_Tool::Pnt(vx);
  struct Pair
  {
    int a, b;
  };
  std::vector<Pair> outer, inner;
  double            shortest = 1e100;
  ShapeIMap         seen;
  for (ShapeList::Iterator it(ve.FindFromKey(vx)); it.More(); it.Next())
  {
    const TopoDS_Edge& e = TopoDS::Edge(it.Value());
    if (BRep_Tool::Degenerated(e) || seen.Contains(e))
      continue;
    seen.Add(e);
    int         a = -1, b = -1;
    TopoDS_Edge eb;
    for (int k = 0; k < (int)fs.size(); ++k)
      for (TopExp_Explorer q(fs[(size_t)k], TopAbs_EDGE); q.More(); q.Next())
        if (q.Current().IsSame(e))
        {
          (a < 0 ? a : b) = k;
          eb = TopoDS::Edge(q.Current());
          break;
        }
    const BRepAdaptor_Curve c(e);
    if (a < 0 || b < 0 || a == b || c.GetType() != GeomAbs_Line)
      return {};
    shortest = std::min(shortest, c.Value(c.FirstParameter()).Distance(c.Value(c.LastParameter())));
    (into_face(eb, vx, n[(size_t)b]).Dot(n[(size_t)a]) < -1e-9 ? outer : inner).push_back({a, b});
  }
  if (outer.size() + inner.size() != fs.size() || (outer.size() != 1 && inner.size() != 1))
    return {};
  // One inner edge: behind all the other faces and behind either of its own. One outer edge: behind both of its own, or
  // behind any of the others.
  const bool                    cut = inner.size() == 1;
  const Pair                    own = cut ? inner[0] : outer[0];
  std::vector<std::vector<int>> pieces;
  if (cut)
    pieces = {{own.a}, {own.b}};
  else
    pieces = {{own.a, own.b}};
  for (int k = 0; k < (int)fs.size(); ++k)
    if (k != own.a && k != own.b)
    {
      if (!cut)
        pieces.push_back({k});
      else
        for (std::vector<int>& x : pieces)
          x.push_back(k);
    }
  // (More than three faces may stand otherwise.)
  if (fs.size() > 3)
  {
    const double                step = 1e-2 * std::min(d, shortest);
    BRepClass3d_SolidClassifier in(part);
    for (int k = 1; k <= 60; ++k)
    {
      const double z = 1 - (2 * k - 1) / 60.0, a = 2.399963229728653 * k, w = std::sqrt(1 - z * z);
      const gp_Vec x(w * std::cos(a), w * std::sin(a), z);
      if (std::any_of(n.begin(), n.end(), [&](const gp_Vec& m) { return std::abs(m.Dot(x)) < 0.02; }))
        continue;
      const bool behind = std::any_of(pieces.begin(), pieces.end(), [&](const std::vector<int>& q) { return std::all_of(q.begin(), q.end(), [&](int f) { return n[(size_t)f].Dot(x) < 0; }); });
      in.Perform(V.Translated(x * step), 1e-3 * step);
      if (behind != (in.State() == TopAbs_IN))
        return {};
    }
  }
  // The box that holds the corner: the faces' own offsets of the vertex, where two walls meet over an edge, and where
  // three do.
  Bnd_Box      box(V, V);
  const auto   hold = [&](const gp_Vec& x) { box.Add(V.Translated(x)); };
  for (const gp_Vec& m : n)
    hold(m * d);
  for (const std::vector<Pair>* q : {&outer, &inner})
    for (const Pair& x : *q)
      hold((n[(size_t)x.a] + n[(size_t)x.b]) * (d / (1 + n[(size_t)x.a].Dot(n[(size_t)x.b]))));
  for (size_t i = 0; i < fs.size(); ++i)
    for (size_t j = i + 1; j < fs.size(); ++j)
      for (size_t k = j + 1; k < fs.size(); ++k)
        if (const double det = n[i].Dot(n[j].Crossed(n[k])); std::abs(det) > 1e-3)
          hold((n[j].Crossed(n[k]) + n[k].Crossed(n[i]) + n[i].Crossed(n[j])) * (d / det));
  box.Enlarge(0.05 * d);
  double lo[3], hi[3];
  box.Get(lo[0], lo[1], lo[2], hi[0], hi[1], hi[2]);
  // (Its own corners stay clear of the part's, and of the slabs' tolerance there: the fuse would make one of them.)
  const double clear = std::max({0.05 * d, std::min(0.5 * d, 0.5 * shortest), 2 * loose});
  for (int a = 0; a < 3; ++a)
  {
    lo[a] = std::min(lo[a], V.Coord(a + 1) - clear);
    hi[a] = std::max(hi[a], V.Coord(a + 1) + clear);
  }
  box = Bnd_Box(gp_Pnt(lo[0], lo[1], lo[2]), gp_Pnt(hi[0], hi[1], hi[2]));
  if (std::sqrt(box.SquareExtent()) > 16 * d)
    return {};
  // (No other edge of its faces may run through the box: past it the part goes on otherwise.)
  for (const TopoDS_Face& f : fs)
    for (TopExp_Explorer q(f, TopAbs_EDGE); q.More(); q.Next())
    {
      const TopoDS_Edge& e = TopoDS::Edge(q.Current());
      if (seen.Contains(e) || BRep_Tool::Degenerated(e))
        continue;
      const BRepAdaptor_Curve c(e);
      for (int k = 0; k <= 32; ++k)
        if (!box.IsOut(c.Value(c.FirstParameter() + (c.LastParameter() - c.FirstParameter()) * k / 32)))
          return {};
    }
  std::vector<TopoDS_Shape> out;
  for (const std::vector<int>& q : pieces)
  {
    std::vector<std::pair<gp_Pnt, gp_Vec>> hs;
    for (const int f : q)
      hs.push_back({V.Translated(n[(size_t)f] * d), n[(size_t)f]});
    for (int a = 0; a < 3; ++a)
    {
      const gp_Vec x(a == 0, a == 1, a == 2);
      hs.push_back({gp_Pnt(hi[0], hi[1], hi[2]), x});
      hs.push_back({gp_Pnt(lo[0], lo[1], lo[2]), -x});
    }
    if (const TopoDS_Shape x = convex_polyhedron(hs, d); !x.IsNull())
      out.push_back(x);
  }
  return out;
}

// Whether pieces reach where neither the part nor a tool is: asked at points close to their corners and their edges'
// middles, nearer and nearer (a gap at a corner narrows to its tip).
bool reaches_past(const std::vector<TopoDS_Shape>& pieces, const TopoDS_Shape& part, const ShapeList& tools, double d)
{
  Bnd_Box all;
  for (const TopoDS_Shape& x : pieces)
    BRepBndLib::Add(x, all);
  std::vector<std::unique_ptr<BRepClass3d_SolidClassifier>> in;
  in.push_back(std::make_unique<BRepClass3d_SolidClassifier>(part));
  for (ShapeList::Iterator it(tools); it.More(); it.Next())
  {
    Bnd_Box b;
    BRepBndLib::Add(it.Value(), b);
    if (!b.IsVoid() && !b.IsOut(all))
      in.push_back(std::make_unique<BRepClass3d_SolidClassifier>(it.Value()));
  }
  for (const TopoDS_Shape& x : pieces)
  {
    std::vector<gp_Pnt> ps;
    gp_XYZ              mid(0, 0, 0);
    for (TopExp_Explorer e(x, TopAbs_EDGE); e.More(); e.Next())
    {
      const gp_Pnt a = BRep_Tool::Pnt(TopExp::FirstVertex(TopoDS::Edge(e.Current()))), b = BRep_Tool::Pnt(TopExp::LastVertex(TopoDS::Edge(e.Current())));
      ps.insert(ps.end(), {a, b, gp_Pnt((a.XYZ() + b.XYZ()) / 2)});
      mid += (a.XYZ() + b.XYZ()) / 2;
    }
    if (ps.empty())
      return true;
    mid /= (double)ps.size() / 3;
    for (const gp_Pnt& p : ps)
      for (const double w : {0.01, 0.05, 0.2})
      {
        const gp_Pnt q(p.XYZ() + (mid - p.XYZ()) * w);
        if (std::none_of(in.begin(), in.end(), [&](const std::unique_ptr<BRepClass3d_SolidClassifier>& c) {
              c->Perform(q, 1e-4 * d);
              return c->State() == TopAbs_IN || c->State() == TopAbs_ON;
            }))
          return true;
      }
  }
  return false;
}

bool by_slabs(const TopoDS_Shape& solid, const std::vector<TopoDS_Shape>& removed, double t,
              double sign, Built& out)
{
  const bool dbg = std::getenv("NOSHAPE_SHELL_DEBUG") != nullptr;
  auto       t_last = std::chrono::steady_clock::now();
  auto       lap = [&](const char* what) {
    if (!dbg)
      return;
    const auto now = std::chrono::steady_clock::now();
    std::fprintf(stderr, "slabs: %s %.0f ms\n", what, std::chrono::duration<double, std::milli>(now - t_last).count());
    t_last = now;
  };
  ShapeIMap rm;
  for (const TopoDS_Shape& f : removed)
    rm.Add(f);
  SourceMap   sources;
  ShapeList   tools;
  const double d = sign * t;
  ShapeAncMap ef;
  TopExp::MapShapesAndAncestors(solid, TopAbs_EDGE, TopAbs_FACE, ef);
  Bnd_Box whole;
  BRepBndLib::Add(solid, whole);
  const double size = std::sqrt(whole.SquareExtent()) * 2 + 10 * t;
  // Cone and cylinder bands (chamfers and fillets round an arc) meeting a
  // removed face along an arc about their axis: slab and filler as one
  // revolved section, so the offset face stays one cone (like the offset
  // path's) and the section can be clipped where it crosses the axis.
  ShapeIMap revolved; // faces and edges handled here
  ShapeIMap ran_round; // edges a kept cylinder's slab runs on round past (run_on_round): no filler
  std::vector<TopoDS_Face> bare; // kept free-form faces (or pieces of closed ones) without a slab of their own
  for (TopExp_Explorer x(solid, TopAbs_FACE); x.More(); x.Next())
  {
    const TopoDS_Face& f = TopoDS::Face(x.Current());
    if (rm.Contains(f))
      continue;
    try
    {
      TopoDS_Shape r = revolved_band(f, ef, rm, d, sources, revolved);
      if (!r.IsNull())
        tools.Append(r);
    }
    catch (const Standard_Failure&)
    {
    }
  }
  for (TopExp_Explorer x(solid, TopAbs_FACE); x.More(); x.Next())
  {
    const TopoDS_Face& f = TopoDS::Face(x.Current());
    if (rm.Contains(f) || revolved.Contains(f))
      continue;
    // Closed faces (full cylinders, ...) are split first: thickening a face
    // across its seam gives a slab the booleans can't use.
    std::vector<TopoDS_Face> pieces;
    bool                     closed = false;
    for (TopExp_Explorer ex(f, TopAbs_EDGE); ex.More() && !closed; ex.Next())
      closed = BRep_Tool::IsClosed(TopoDS::Edge(ex.Current()), f);
    if (closed)
    {
      ShapeUpgrade_ShapeDivideClosed dc(f);
      dc.SetNbSplitPoints(1);
      dc.Perform();
      for (TopExp_Explorer y(dc.Result(), TopAbs_FACE); y.More(); y.Next())
      {
        TopoDS_Face p = TopoDS::Face(y.Current());
        pieces.push_back(f.Orientation() == p.Orientation() ? p : TopoDS::Face(p.Reversed()));
      }
    }
    else
      pieces.push_back(f);
    for (const TopoDS_Face& p : pieces)
    {
      // (Checked before the slab: its simple offset widens the piece's edges' tolerances, and the invalid piece of
      // sweep seed 599's cylinder then passed as valid, left unfixed and its wall out.)
      const bool invalid = closed && !BRepCheck_Analyzer(p).IsValid();
      const int    simple  = t_simple_slabs;
      TopoDS_Shape s;
      try
      {
        s = slab(p, d, f, sources);
      }
      catch (const Standard_Failure&)
      {
      }
      // A piece of a split closed face can come out invalid (82ac: a sunk boss's half, its split edge's curve out
      // of range: OCCT's simple offset throws), and then had no slab, the wall left out (live keeps it): fixed, again.
      if (s.IsNull() && invalid && !std::getenv("NOSHAPE_SHELL_NO_PIECE_FIX"))
      {
        if (std::getenv("NOSHAPE_SHELL_DEBUG"))
          std::fprintf(stderr, "slabs: an invalid piece of a closed face fixed\n");
        // First its edges' parameters and tolerances only, on a copy: ShapeFix_Shape rebuilds the edges as 1e-5
        // approximations (sweep seed 599: its cylinder's rim half a degree-6 B-spline, the wall 0.25 mm³ off live's).
        try
        {
          TopoDS_Shape c = BRepBuilderAPI_Copy(p).Shape();
          BRepLib::SameParameter(c, 1e-7, true);
          BRepLib::UpdateTolerances(c);
          if (BRepCheck_Analyzer(c).IsValid())
            s = slab(TopoDS::Face(c), d, f, sources);
        }
        catch (const Standard_Failure&)
        {
        }
        if (s.IsNull())
          try
          {
            ShapeFix_Shape fx(p);
            fx.Perform();
            if (fx.Shape().ShapeType() == TopAbs_FACE && BRepCheck_Analyzer(fx.Shape()).IsValid())
              s = slab(TopoDS::Face(fx.Shape()), d, f, sources);
          }
          catch (const Standard_Failure&)
          {
          }
      }
      if (!s.IsNull() && sign < 0)
        try
        {
          s = run_on_past_curved_opening(p, f, s, d, ef, rm, sources);
          if (!std::getenv("NOSHAPE_SHELL_NO_SLANT_RUN"))
            s = run_on_under_slanted_hole(p, f, s, d, ef, rm, sources);
          s = run_on_round(p, f, s, d, ef, rm, size, sources, ran_round);
        }
        catch (const Standard_Failure&)
        {
        }
      if (!s.IsNull() && sign > 0)
        s = clip_past_openings(s, f, ef, rm, std::abs(d), sources);
      if (!s.IsNull() && sign < 0 && !std::getenv("NOSHAPE_SHELL_NO_OPENING_CLIP"))
      {
        try
        {
          s = clip_behind_openings(s, f, ef, rm, t, size, sources);
        }
        catch (const Standard_Failure&)
        {
        }
      }
      if (!s.IsNull() && t_simple_slabs > simple && free_form(f))
        t_slab_free_form = true;
      // A slab that can't be built otherwise is a convex blend thinner than the wall: its neighbours' slabs cover it.
      if (!s.IsNull())
        tools.Append(s);
      else if (free_form(f))
        bare.push_back(p);
      if (s.IsNull() && dbg)
      {
        std::fprintf(stderr, "slabs: no slab for a face of type %d (area %.6g)\n", (int)BRepAdaptor_Surface(p).GetType(), [&] { GProp_GProps g; BRepGProp::SurfaceProperties(p, g); return g.Mass(); }());
        if (const char* dir = std::getenv("NOSHAPE_SHELL_DUMP_TOOLS"))
        {
          static std::atomic<int> nf{0};
          BRepTools::Write(p, (std::string(dir) + "/noslab" + std::to_string(nf++) + ".brep").c_str());
        }
      }
    }
    if (collapsing_blend(f, d))
    {
      TopoDS_Shape fill;
      try
      {
        fill = BRepAdaptor_Surface(f).GetType() == GeomAbs_Sphere ? collapsed_corner_filler(f, solid, rm, d, sources)
                                                                  : collapsed_blend_filler(f, ef, rm, d, sources);
      }
      catch (const Standard_Failure&)
      {
      }
      if (std::getenv("NOSHAPE_SHELL_DEBUG"))
        std::fprintf(stderr, "slabs: collapsed blend filler %s volume %.6g\n", fill.IsNull() ? "none" : "ok", fill.IsNull() ? 0.0 : volume_of(fill));
      if (!fill.IsNull())
        tools.Append(fill);
    }
  }
  ShapeAncMap vfaces, vedges;
  TopExp::MapShapesAndAncestors(solid, TopAbs_VERTEX, TopAbs_FACE, vfaces);
  TopExp::MapShapesAndAncestors(solid, TopAbs_VERTEX, TopAbs_EDGE, vedges);
  // Whether kept faces `a` and `b` meeting at vertex `vx` open a gap there: along an edge they share, as the fillers
  // tell it (a large face's centroid says nothing about the edge: weld-fillet part 3's bottom); else b's centroid in
  // front of a's plane, inward.
  auto opens = [d, &ef, &vedges](const TopoDS_Face& a, const TopoDS_Face& b, const TopoDS_Vertex& vx) {
    const gp_Pnt V = BRep_Tool::Pnt(vx);
    if (vedges.Contains(vx))
      for (ShapeList::Iterator it(vedges.FindFromKey(vx)); it.More(); it.Next())
      {
        const TopoDS_Edge& e = TopoDS::Edge(it.Value());
        if (BRep_Tool::Degenerated(e) || !ef.Contains(e) || ef.FindFromKey(e).Extent() != 2)
          continue;
        const TopoDS_Shape &g1 = ef.FindFromKey(e).First(), &g2 = ef.FindFromKey(e).Last();
        if (!((g1.IsSame(a) && g2.IsSame(b)) || (g1.IsSame(b) && g2.IsSame(a))))
          continue;
        BRepAdaptor_Curve c(e);
        gp_Pnt            P;
        gp_Vec            T;
        c.D1(BRep_Tool::Parameter(vx, e), P, T);
        if (T.Magnitude() < 1e-12)
          break;
        T.Normalize();
        const gp_Vec u = gp_Vec(normal_at(a, V)).Crossed(T * edge_sense(e, a));
        return u.Dot(gp_Vec(normal_at(b, V))) * (d < 0 ? 1.0 : -1.0) >= 1e-3;
      }
    GProp_GProps g;
    BRepGProp::SurfaceProperties(b, g);
    const double behind = gp_Vec(V, g.CentreOfMass()).Dot(gp_Vec(normal_at(a, V)));
    return d > 0 ? behind < -1e-9 : behind > 1e-9;
  };
  // Each edge's fillers on their own, in parallel (one at a time, 1.5 s of shell-hang Shell 5's 5 s), taken in order.
  std::vector<std::vector<TopoDS_Shape>> edge_tools((size_t)ef.Extent());
  std::vector<SourceMap>                 edge_sources((size_t)ef.Extent());
  std::vector<std::exception_ptr>        edge_failures((size_t)ef.Extent());
  const auto                             edge_fillers = [&](int i, std::vector<TopoDS_Shape>& out, SourceMap& src) {
    const TopoDS_Edge& e = TopoDS::Edge(ef.FindKey(i));
    if (BRep_Tool::Degenerated(e) || ef(i).Extent() != 2 || revolved.Contains(e))
      return;
    const TopoDS_Face f1 = TopoDS::Face(ef(i).First()), f2 = TopoDS::Face(ef(i).Last());
    if (f1.IsSame(f2) || BRep_Tool::IsClosed(e, f1))
      return;
    const bool r1 = rm.Contains(f1), r2 = rm.Contains(f2);
    if (r1 && r2)
      return;
    BRepAdaptor_Curve   c(e);
    TopoDS_Shape        fill;
    std::vector<TopoDS_Shape> owner;
    Section             section;
    // (A kept cylinder's slab runs on round to a removed plane itself: no filler.)
    if ((r1 || r2) && ran_round.Contains(e))
      return;
    if (r1 || r2)
    {
      // Along a removed face: the offset of the kept face `f` extends up to
      // the removed face's surface (cross-section: edge point, its offset,
      // and the offset line's hit with the removed face's tangent plane).
      const TopoDS_Face f = r1 ? f2 : f1, g = r1 ? f1 : f2;
      const double      sense = edge_sense(e, f);
      owner = {f, f, g};
      section = [&c, f, g, sense, d](double prm) -> std::vector<gp_Pnt> {
        gp_Pnt E;
        gp_Vec T;
        c.D1(prm, E, T);
        if (T.Magnitude() < 1e-12)
          return {};
        T.Normalize();
        const gp_Vec nf(normal_at(f, E)), ng(normal_at(g, E));
        const gp_Vec u = -(nf.Crossed(T * sense)); // out of f, across the edge
        const double un = u.Dot(ng);
        if (std::abs(un) < 1e-9)
          return {};
        const double a = -d * nf.Dot(ng) / un;
        if (a <= 1e-9 * std::abs(d))
          return {};
        if (un < 0)
        {
          // A concave edge (a boss rising off the opening): past the removed face's plane and wide, trimmed by
          // that plane after the sweep.
          const gp_Vec s = nf * d, back = u * (-0.25 * std::abs(d));
          const double l = std::min(2 * a + 2 * std::abs(d), 20 * std::abs(d));
          return {E.Translated(back - s * 0.25), E.Translated(back + s * 1.5), E.Translated(u * l + s * 1.5), E.Translated(u * l - s * 0.25)};
        }
        const gp_Pnt B = E.Translated(nf * d);
        return {E, B, B.Translated(u * std::min(a, 20 * std::abs(d)))};
      };
    }
    else
    {
      // Between two kept faces whose offsets move apart (concave edges for an
      // inward wall, convex ones outward): extend both offsets until they meet.
      const double sense = edge_sense(e, f1);
      owner = {f1, f1, f2, f2};
      section = [&c, f1, f2, sense, d](double prm) -> std::vector<gp_Pnt> {
        gp_Pnt E;
        gp_Vec T;
        c.D1(prm, E, T);
        if (T.Magnitude() < 1e-12)
          return {};
        T.Normalize();
        const gp_Vec n1(normal_at(f1, E)), n2(normal_at(f2, E));
        const gp_Vec u1 = n1.Crossed(T * sense); // into f1
        const double gap = u1.Dot(n2) * (d < 0 ? 1.0 : -1.0);
        const double c12 = n1.Dot(n2);
        if (gap < 1e-3 || c12 < -1 + 1e-6)
          return {};
        return {E, E.Translated(n1 * d), E.Translated((n1 + n2) * (d / (1 + c12))), E.Translated(n2 * d)};
      };
    }
    // A filler whose edge ends on a removed plane it lies in front of runs on past that end and is trimmed by the
    // plane: its wall reaches the opening's plane, as live's do (shell-hang Shell 5's bosses).
    const gp_Pnt mid = c.Value(0.5 * (c.FirstParameter() + c.LastParameter()));
    std::vector<Opening> trim_by;
    const TopoDS_Edge se = run_on_past_openings(e, mid, 2 * std::abs(d), vfaces, rm, trim_by);
    try
    {
      fill = sweep_section(se, section, owner, src);
      if (!fill.IsNull() && (r1 || r2))
      {
        const TopoDS_Face g = r1 ? f1 : f2, kf = r1 ? f2 : f1;
        BRepAdaptor_Surface ga(g, false);
        gp_Pnt E;
        gp_Vec T;
        c.D1(0.5 * (c.FirstParameter() + c.LastParameter()), E, T);
        if ((ga.GetType() == GeomAbs_Plane || ga.GetType() == GeomAbs_Cylinder || ga.GetType() == GeomAbs_Cone) && T.Magnitude() > 1e-12 &&
            gp_Vec(normal_at(kf, E)).Crossed(T.Normalized() * edge_sense(e, kf)).Dot(gp_Vec(normal_at(g, E))) > 0)
        {
          // (Within the kept face's offset where that works: not on Shell 5's.)
          if (const TopoDS_Shape w = within_offsets(fill, {kf}, d, 8 * std::abs(d), src); !w.IsNull())
            fill = w;
          else if (BRepAdaptor_Surface(kf, false).GetType() == GeomAbs_Cone)
          {
            if (const TopoDS_Shape c = within_cone_offset(fill, kf, d, E, normal_at(kf, E), src); !c.IsNull())
              fill = c;
          }
          // (A removed cylinder trims it too: sweep seed 897's hole along the block's side, live's wall up to it.)
          // (A removed cone too: untrimmed, the filler closed a bore's opened step, cone-ring's face 6 outward.)
          fill = ga.GetType() == GeomAbs_Plane  ? in_front_of(fill, ga.Plane(), outward_of_plane(g, ga.Plane()), src)
                 : ga.GetType() == GeomAbs_Cone ? in_front_of(fill, ga.Cone(), E, normal_at(g, E), src)
                                                : in_front_of(fill, ga.Cylinder(), E, normal_at(g, E), src);
        }
      }
    }
    catch (const Standard_Failure&)
    {
    }
    const GeomAbs_SurfaceType k1 = BRepAdaptor_Surface(f1).GetType(), k2 = BRepAdaptor_Surface(f2).GetType();
    const auto                flat_or_round = [](GeomAbs_SurfaceType k) { return k == GeomAbs_Plane || k == GeomAbs_Cylinder; };
    // (A bent rounding too, outward: a thin lip's rounded rim at a corner, its sharp edge's tangent mitre stood 0.7 mm out.)
    const bool bent       = d > 0 && (k1 == GeomAbs_Torus || k2 == GeomAbs_Torus);
    const auto has_run_on = [&](GeomAbs_SurfaceType k) { return flat_or_round(k) || (bent && k == GeomAbs_Torus); };
    if (!fill.IsNull() && !r1 && !r2 && (k1 != GeomAbs_Plane || k2 != GeomAbs_Plane) && has_run_on(k1) && has_run_on(k2) &&
        !std::getenv("NOSHAPE_SHELL_TANGENT_MITRE"))
    {
      const Section base = section;
      const Section wide = [&base](double prm) -> std::vector<gp_Pnt> {
        std::vector<gp_Pnt> q = base(prm);
        if (q.size() != 4)
          return {};
        const gp_Pnt E = q[0];
        const gp_Vec a1(E, q[1]), a2(E, q[3]), am(E, q[2]);
        const double l1 = a1.Magnitude(), l2 = a2.Magnitude();
        if (l1 < 1e-12 || l2 < 1e-12)
          return {};
        // Each side turned away from the other by 0.05 rad, all 2.5 times as long.
        const gp_Vec w1 = a1 / l1, w2 = a2 / l2;
        gp_Vec       o1 = w1 - w2 * w1.Dot(w2), o2 = w2 - w1 * w1.Dot(w2);
        if (o1.Magnitude() < 1e-9 || o2.Magnitude() < 1e-9)
          return {};
        o1.Normalize();
        o2.Normalize();
        // (From behind the edge, in the void the solid's common takes off: over the slabs' ends along it too.)
        gp_Vec back = w1 + w2;
        if (back.Magnitude() < 1e-9)
          return {};
        back.Normalize();
        return {E.Translated(back * (-0.25 * std::min(l1, l2))), E.Translated((w1 + o1 * 0.05) * (2.5 * l1)), E.Translated(am * 2.5), E.Translated((w2 + o2 * 0.05) * (2.5 * l2))};
      };
      TopoDS_Shape exact;
      try
      {
        exact = within_offsets(sweep_section(se, wide, owner, src), {f1, f2}, d, 8 * std::abs(d), src, bent);
      }
      catch (const Standard_Failure&)
      {
      }
      if (std::getenv("NOSHAPE_SHELL_DEBUG"))
        std::fprintf(stderr, "slabs: concave filler on the offsets: %s (%.6g -> %.6g)\n", exact.IsNull() ? "failed" : "ok", volume_of(fill), exact.IsNull() ? 0.0 : volume_of(exact));
      if (!exact.IsNull())
        fill = exact;
    }
    // Two rounds' mitre that ends where they run smooth into each other (a tray's rim fillets under its flat rim): no gap
    // there, so no cross-section and no sweep above; a wedge a little wider than the gap, cut by both offsets.
    if (d > 0 && fill.IsNull() && !r1 && !r2 && c.GetType() != GeomAbs_Line && c.GetType() != GeomAbs_Circle && flat_or_round(k1) && flat_or_round(k2))
    {
      const double  sense1 = edge_sense(e, f1), sense2 = edge_sense(e, f2);
      const double  mean   = 0.5 * (c.FirstParameter() + c.LastParameter());
      const Section wedge  = [&c, f1, f2, sense1, sense2, d](double prm) -> std::vector<gp_Pnt> {
        gp_Pnt E;
        gp_Vec T;
        c.D1(prm, E, T);
        if (T.Magnitude() < 1e-12)
          return {};
        T.Normalize();
        const gp_Vec n1(normal_at(f1, E)), n2(normal_at(f2, E));
        const gp_Vec u1 = n1.Crossed(T * sense1), u2 = n2.Crossed(T * sense2); // into f1, into f2
        const double c12 = n1.Dot(n2);
        if (u1.Dot(n2) > 1e-6 || c12 < -1 + 1e-6)
          return {};
        const double l = 2.5 * d;
        return {E.Translated((n1 + n2) * (-0.125 * d)), E.Translated(n1 * (2.5 * d) + u1 * (0.05 * l)), E.Translated((n1 + n2) * (2.5 * d / (1 + c12))),
                E.Translated(n2 * (2.5 * d) + u2 * (0.05 * l))};
      };
      try
      {
        if (section(mean).size() == 4)
          fill = within_offsets(sweep_section(se, wedge, owner, src), {f1, f2}, d, 8 * std::abs(d), src, true);
        if (std::getenv("NOSHAPE_SHELL_DEBUG") && section(mean).size() == 4)
          std::fprintf(stderr, "slabs: mitre with a smooth end: %s\n", fill.IsNull() ? "failed" : "ok");
      }
      catch (const Standard_Failure&)
      {
      }
    }
    if (d < 0 && fill.IsNull() && !r1 && !r2)
    {
      try
      {
        fill = between_thinner_rods(e, f1, f2, d, src);
      }
      catch (const Standard_Failure&)
      {
      }
      if (std::getenv("NOSHAPE_SHELL_DEBUG") && !fill.IsNull())
        std::fprintf(stderr, "slabs: between two thinner rods: %.6g\n", volume_of(fill));
    }
    if (!fill.IsNull() && !se.IsSame(e))
      for (const Opening& o : trim_by)
        fill = o.round ? in_front_of(fill, o.cy, o.p, o.n, src) : in_front_of(fill, o.pl, o.n, src);
    // Inward, nothing behind an opening's plane the filler's edge lies in front of.
    if (!fill.IsNull() && sign < 0)
      for (const TopoDS_Face& kf : {f1, f2})
        if (!rm.Contains(kf))
          try
          {
            fill = clip_behind_openings(fill, kf, ef, rm, t, size, src, &mid);
          }
          catch (const Standard_Failure&)
          {
          }
    if (!fill.IsNull())
      out.push_back(fill);
    // A concave edge between planes ending where the other faces there, planes too, meet both of its own along convex
    // edges (a groove's pointed end at the part's bottom, weld-fillet part 3): no corner fills on past its end, where
    // the two offsets run on to meet that face's own; the filler swept on past it, on that face's side of its plane.
    if (fill.IsNull() || r1 || r2 || d > 0 || k1 != GeomAbs_Plane || k2 != GeomAbs_Plane || std::getenv("NOSHAPE_SHELL_NO_FILLER_RUN_ON"))
      return;
    for (const bool at_end : {false, true})
    {
      const TopoDS_Vertex vx = at_end ? TopExp::LastVertex(e, true) : TopExp::FirstVertex(e, true);
      const int           vi = vx.IsNull() ? 0 : vfaces.FindIndex(vx);
      if (vi == 0)
        continue;
      ShapeIMap others;
      bool      convex = true;
      for (ShapeList::Iterator it(vfaces(vi)); it.More() && convex; it.Next())
      {
        const TopoDS_Face g = TopoDS::Face(it.Value());
        if (g.IsSame(f1) || g.IsSame(f2) || others.Contains(g))
          continue;
        others.Add(g);
        convex = !rm.Contains(g) && BRepAdaptor_Surface(g).GetType() == GeomAbs_Plane && !opens(f1, g, vx) && !opens(f2, g, vx);
      }
      double                        a0, a1;
      const occ::handle<Geom_Curve> gc = BRep_Tool::Curve(e, a0, a1);
      if (others.Extent() != 1 || !convex || gc.IsNull())
        continue;
      const double l    = 4 * std::abs(d);
      const bool   last = gc->Value(a1).Distance(BRep_Tool::Pnt(vx)) < gc->Value(a0).Distance(BRep_Tool::Pnt(vx));
      TopoDS_Shape run;
      try
      {
        const TopoDS_Shape past = sweep_section(BRepBuilderAPI_MakeEdge(gc, last ? a1 : a0 - l, last ? a1 + l : a0).Edge(), section, owner, src);
        // (Not the solid's trim alone: it may go on past that face, 82ac's pockets ending on a step.)
        const gp_Pnt       P = BRep_Tool::Pnt(vx);
        const gp_Vec       n(normal_at(TopoDS::Face(others(1)), P));
        if (!past.IsNull())
        {
          BRepAlgoAPI_Common cm(past, BRepPrimAPI_MakeHalfSpace(BRepBuilderAPI_MakeFace(gp_Pln(P, gp_Dir(n))).Face(), P.Translated(-n * l)).Solid());
          if (cm.IsDone() && solid_count(cm.Shape()) == 1)
          {
            pass_sources(past, cm, src);
            run = single_solid(cm.Shape());
          }
        }
      }
      catch (const Standard_Failure&)
      {
      }
      if (std::getenv("NOSHAPE_SHELL_DEBUG"))
        std::fprintf(stderr, "slabs: a concave filler run on past its end: %s\n", run.IsNull() ? "none" : "ok");
      if (!run.IsNull())
        out.push_back(run);
    }
  };
  OSD_Parallel::For(1, ef.Extent() + 1, [&](int i) {
    try
    {
      edge_fillers(i, edge_tools[(size_t)i - 1], edge_sources[(size_t)i - 1]);
    }
    catch (...)
    {
      edge_failures[(size_t)i - 1] = std::current_exception();
    }
  });
  for (size_t i = 0; i < edge_tools.size(); ++i)
  {
    if (edge_failures[i])
      std::rethrow_exception(edge_failures[i]);
    for (const TopoDS_Shape& x : edge_tools[i])
      tools.Append(x);
    for (SourceMap::Iterator it(edge_sources[i]); it.More(); it.Next())
      sources.Bind(it.Key(), it.Value());
  }
  // Corners where every edge between the kept faces opens a gap (box
  // corners for an outward wall, pocket corners inward): fill the vertex's
  // normal cone up to the offset planes.
  ShapeAncMap vf, ve;
  TopExp::MapShapesAndAncestors(solid, TopAbs_VERTEX, TopAbs_FACE, vf);
  TopExp::MapShapesAndAncestors(solid, TopAbs_VERTEX, TopAbs_EDGE, ve);
  // The largest tolerance the tools so far have at a point.
  const auto loose_at = [&](const gp_Pnt& p) {
    double most = 0;
    for (ShapeList::Iterator it(tools); it.More(); it.Next())
      for (TopExp_Explorer x(it.Value(), TopAbs_VERTEX); x.More(); x.Next())
      {
        const TopoDS_Vertex& v = TopoDS::Vertex(x.Current());
        if (const double w = BRep_Tool::Tolerance(v); w > most && BRep_Tool::Pnt(v).Distance(p) <= w + d)
          most = w;
      }
    return most;
  };
  for (int i = 1; i <= vf.Extent(); ++i)
  {
    std::vector<TopoDS_Face> fs;
    ShapeIMap                seen;
    bool                     skip = false;
    for (ShapeList::Iterator it(vf(i)); it.More(); it.Next())
      if (!seen.Contains(it.Value()))
      {
        seen.Add(it.Value());
        fs.push_back(TopoDS::Face(it.Value()));
        skip = skip || rm.Contains(it.Value());
      }
    if (skip || fs.size() < 3)
      continue;
    const TopoDS_Vertex& vx = TopoDS::Vertex(vf.FindKey(i));
    const gp_Pnt         V  = BRep_Tool::Pnt(vx);
    std::vector<gp_Vec>  n;
    gp_Vec               mean(0, 0, 0);
    for (const TopoDS_Face& f : fs)
    {
      n.push_back(gp_Vec(normal_at(f, V)));
      mean += n.back();
    }
    // Every edge at the vertex must open a gap.
    bool all_gaps = true;
    std::vector<std::pair<int, int>> pairs;
    ShapeIMap                        seen_edges;
    for (ShapeList::Iterator it(ve.FindFromKey(vx)); it.More() && all_gaps; it.Next())
    {
      const TopoDS_Edge& e = TopoDS::Edge(it.Value());
      if (BRep_Tool::Degenerated(e) || seen_edges.Contains(e))
        continue;
      seen_edges.Add(e);
      int         a = -1, b = -1;
      TopoDS_Edge eb;
      for (int k = 0; k < (int)fs.size(); ++k)
        for (TopExp_Explorer x(fs[k], TopAbs_EDGE); x.More(); x.Next())
          if (x.Current().IsSame(e))
          {
            (a < 0 ? a : b) = k;
            eb = TopoDS::Edge(x.Current());
            break;
          }
      if (a < 0 || b < 0 || a == b)
      {
        all_gaps = false;
        break;
      }
      // Convex pair when face b turns away behind face a's tangent plane at the vertex. Not b's area centroid: a
      // cylinder's lies anywhere, the answer hanging on which face comes first (sweep seed 117: a cut disc's corners
      // left out on our Boolean's part only).
      const double behind = into_face(eb, vx, n[b]).Dot(n[a]);
      all_gaps = d > 0 ? behind < -1e-9 : behind > 1e-9;
      pairs.push_back({a, b});
    }
    if (!all_gaps || pairs.size() != fs.size())
    {
      // Outward, a corner of flat faces with one inner edge among outer ones, or one outer among inner ones: the
      // outer edges' fillers end square to them, short of where the third face's wall meets theirs. The corner itself moved
      // out to where the three walls' planes meet, near the vertex.
      if (d > 0 && fs.size() >= 3 && std::all_of(fs.begin(), fs.end(), [](const TopoDS_Face& f) { return BRepAdaptor_Surface(f).GetType() == GeomAbs_Plane; }))
        if (const std::vector<TopoDS_Shape> more = mixed_corner(solid, fs, n, vx, ve, d, loose_at(V)); !more.empty() && reaches_past(more, solid, tools, d))
          for (const TopoDS_Shape& x : more)
            tools.Append(x);
      continue;
    }
    // Half-spaces (p - o).m <= 0: the offset planes, and the cone's sides
    // (planes through V spanned by the normals of faces sharing an edge).
    const double        sg = d > 0 ? 1.0 : -1.0;
    // (A cylinder's offset by its own surface, not its tangent plane: the corner reaching past it, within it after;
    // weld-fillet part 3's round's corners at its groove's top.)
    std::vector<TopoDS_Face> curved;
    bool                     flat_or_round = true;
    for (const TopoDS_Face& f : fs)
    {
      const GeomAbs_SurfaceType k = BRepAdaptor_Surface(f).GetType();
      flat_or_round = flat_or_round && (k == GeomAbs_Plane || k == GeomAbs_Cylinder);
      if (k == GeomAbs_Cylinder)
        curved.push_back(f);
    }
    if (!flat_or_round || std::getenv("NOSHAPE_SHELL_TANGENT_MITRE"))
      curved.clear();
    auto is_curved = [&](const TopoDS_Face& f) { return std::any_of(curved.begin(), curved.end(), [&](const TopoDS_Face& c) { return c.IsSame(f); }); };
    std::vector<std::pair<gp_Pnt, gp_Vec>> hs, wide;
    for (size_t k = 0; k < n.size(); ++k)
    {
      hs.push_back({V.Translated(n[k] * d), n[k] * sg});
      wide.push_back({V.Translated(n[k] * (is_curved(fs[k]) ? 2.5 * d : d)), n[k] * sg});
    }
    for (auto [a, b] : pairs)
    {
      gp_Vec m = n[a].Crossed(n[b]);
      if (m.Magnitude() < 1e-9)
        continue;
      // The cone round the normals the wall grows along: outward round their mean, inward round its opposite (the
      // mean's is the void's: a pocket's floor corners were left out, the wall thinning to a point; live 1747
      // mitres them, 13472 mm³).
      if (m.Dot(mean) * sg > 0)
        m.Reverse();
      hs.push_back({V, m});
      wide.push_back({V, m});
    }
    TopoDS_Shape poly;
    try
    {
      poly = convex_polyhedron(hs, std::abs(d));
    }
    catch (const Standard_Failure&)
    {
    }
    if (poly.IsNull())
      continue;
    for (TopExp_Explorer e(poly, TopAbs_FACE); e.More(); e.Next())
    {
      GProp_GProps g;
      BRepGProp::SurfaceProperties(e.Current(), g);
      for (size_t k = 0; k < n.size(); ++k)
        if (std::abs(gp_Vec(V, g.CentreOfMass()).Dot(n[k]) - d) < 1e-7 * (1 + std::abs(d)))
          sources.Bind(e.Current(), Source{fs[k], (uint8_t)REL_GENERATED});
    }
    if (!curved.empty())
    {
      TopoDS_Shape exact;
      try
      {
        const TopoDS_Shape reach = convex_polyhedron(wide, std::abs(d));
        if (!reach.IsNull())
        {
          for (TopExp_Explorer e(reach, TopAbs_FACE); e.More(); e.Next())
          {
            GProp_GProps g;
            BRepGProp::SurfaceProperties(e.Current(), g);
            for (size_t k = 0; k < n.size(); ++k)
              if (std::abs(gp_Vec(V, g.CentreOfMass()).Dot(n[k]) - d) < 1e-7 * (1 + std::abs(d)))
                sources.Bind(e.Current(), Source{fs[k], (uint8_t)REL_GENERATED});
          }
          exact = within_offsets(reach, curved, d, 8 * std::abs(d), sources);
        }
      }
      catch (const Standard_Failure&)
      {
      }
      if (std::getenv("NOSHAPE_SHELL_DEBUG"))
        std::fprintf(stderr, "slabs: a corner on the offsets: %s\n", exact.IsNull() ? "failed" : "ok");
      if (!exact.IsNull())
        poly = exact;
    }
    tools.Append(poly);
  }
  lap("tools");
  if (tools.IsEmpty())
    return false;
  // A bare face none of the slabs covers has no wall in their union either: said before the fuse, which such a part's
  // slabs took 25 s and more to fail in (the flanks of a screw's thread, outward). Not asked inward: three Shells of
  // c2-config-parts-sprockets have such a face and still build.
  if (d > 0 && !all_covered(bare, tools, d))
  {
    lap("bare face");
    t_slab_fused = true; // (inward, the retry builds the free-form faces' slabs another way)
    return false;
  }
  // Each on a copy of its own, sharing nothing with the part or each other (the provenance of its faces with it):
  // the shell corpus's 211 shells as before (outcomes and volumes to 1e-9), 15 % faster in all, the slowest fuses
  // 1.5-1.8x (SHELL-SLOW).
  {
    ShapeList copies;
    SourceMap moved;
    for (ShapeList::Iterator it(tools); it.More(); it.Next())
    {
      BRepBuilderAPI_Copy cp(it.Value(), true, false);
      ShapeIMap           faces;
      TopExp::MapShapes(it.Value(), TopAbs_FACE, faces);
      for (int k = 1; k <= faces.Extent(); ++k)
        if (const Source* src = sources.Seek(faces(k)))
          moved.Bind(cp.ModifiedShape(faces(k)), *src);
      copies.Append(cp.Shape());
    }
    for (SourceMap::Iterator it(sources); it.More(); it.Next())
      if (!moved.IsBound(it.Key()))
        moved.Bind(it.Key(), it.Value());
    tools   = copies;
    sources = moved;
  }
  // Each tool's tolerances its real ones (OCCT's constructions leave nominal ones: faces at 1e-5 to 1e-4 whose
  // real deviation is 1e-7, which made the fuse "a tolerant input" for noshape's Boolean and widened OCCT's), where
  // it shares nothing with the part (no tolerance of the part changes).
  {
    ShapeIMap part;
    TopExp::MapShapes(solid, TopAbs_VERTEX, part);
    for (ShapeList::Iterator it(tools); it.More(); it.Next())
    {
      bool shared = false;
      for (TopExp_Explorer v(it.Value(), TopAbs_VERTEX); v.More() && !shared; v.Next())
        shared = part.Contains(v.Current());
      if (!shared)
        BRepLib::UpdateTolerances(it.Value(), true);
    }
  }
  if (dbg)
  {
    // Each tool's validity and signed volume (a tool turned inside out spoils the fuse).
    int k = 0;
    for (ShapeList::Iterator it(tools); it.More(); it.Next(), ++k)
    {
      const bool   ok = BRepCheck_Analyzer(it.Value()).IsValid();
      const double v  = volume_of(it.Value());
      if (std::getenv("NOSHAPE_SHELL_DUMP_TOOLS"))
        BRepTools::Write(it.Value(), (std::string(std::getenv("NOSHAPE_SHELL_DUMP_TOOLS")) + "/tool" + std::to_string(k) + ".brep").c_str());
      if (!ok || v <= 0)
      {
        std::fprintf(stderr, "slabs: tool %d valid %d volume %.6g\n", k, ok, v);
        if (const char* dir = std::getenv("NOSHAPE_SHELL_DUMP"))
          BRepTools::Write(it.Value(), (std::string(dir) + "/tool" + std::to_string(k) + "-" + std::to_string(tools.Extent()) + ".brep").c_str());
      }
    }
  }
  TopoDS_Shape union_;
  HHist        hu;
  TopoDS_Shape r;
  HHist        hb;
  HHist        hc; // the pocket's cut (the fused slabs' faces -> the pocket's), when the pocket is cut out
  // Very many slabs, inward: the cavity grown from the openings, the slabs meeting it fused, what lies beyond them and
  // touches a removed face, again with the slabs meeting that, until none is new; then cut out of the solid (with
  // every slab in, the regions reaching no opening too: voids). A part thinner than two walls away from its openings
  // (shell-hang Shell 5: live hollows a 2890 mm³ pocket behind its opening, every other face as it was) never fuses
  // the far slabs (all 128 of Shell 5's took 22 s and gave an invalid common). A deep region far from every opening
  // that no slab near the cavity reaches stays solid.
  // (Only past 112 slabs: 82ac's 102, its cavity most of the part, fuse at once in 7 s; grown, 10.5 s.)
  const bool pocket = sign < 0 && tools.Extent() > 112 && !std::getenv("NOSHAPE_SHELL_NO_POCKET");
  std::vector<Bnd_Box> removed_boxes(removed.size());
  for (size_t k = 0; k < removed.size(); ++k)
  {
    BRepBndLib::Add(removed[k], removed_boxes[k]);
    removed_boxes[k].Enlarge(1e-6 * (1 + t));
  }
  // Open: a piece of a removed face bounds the region (a point inside one of its faces lies on one); a region meeting
  // a removed face only along an edge or at a vertex stays solid (shell-hang Shell 5's 18 mm³ corner, live).
  const auto reaches_opening = [&](const TopoDS_Shape& region) {
    for (TopExp_Explorer ff(region, TopAbs_FACE); ff.More(); ff.Next())
    {
      gp_Pnt p;
      gp_Dir n;
      if (!inner_point(TopoDS::Face(ff.Current()), p, n))
        continue;
      const TopoDS_Vertex v = BRepBuilderAPI_MakeVertex(p).Vertex();
      for (size_t k = 0; k < removed.size(); ++k)
      {
        if (removed_boxes[k].IsOut(p))
          continue;
        BRepExtrema_DistShapeShape dd(v, removed[k]);
        if (dd.IsDone() && dd.Value() < 1e-7 * (1 + t))
          return true;
      }
    }
    return false;
  };
  // The cavity first as the solid less each slab in turn, biggest first, keeping the pieces that open (slivers
  // between slabs, a hundredth of a wall's cube, are none), then cut out of the solid: live's part exactly on
  // shell-hang Shell 5, whose cavity grown below fuses 128 slabs in 22 s into an invalid solid.
  if (pocket)
  {
    const ScopedWork                             work(POCKET_WORK, true);
    std::vector<std::pair<double, TopoDS_Shape>> by_volume;
    for (ShapeList::Iterator it(tools); it.More(); it.Next())
      by_volume.push_back({0.0, it.Value()});
    OSD_Parallel::For(0, (int)by_volume.size(), [&](int k) { by_volume[(size_t)k].first = volume_of(by_volume[(size_t)k].second); });
    // (Slabs with a free-form face last: our Boolean declines most of them, OCCT's took 0.9 s of shell-hang Shell 5's
    // cuts on the whole cavity; by then it is small, or out of their reach.)
    std::vector<bool> free_form(by_volume.size(), false);
    for (size_t k = 0; k < by_volume.size(); ++k)
      for (TopExp_Explorer fe(by_volume[k].second, TopAbs_FACE); fe.More() && !free_form[k]; fe.Next())
      {
        const GeomAbs_SurfaceType ty = BRepAdaptor_Surface(TopoDS::Face(fe.Current()), false).GetType();
        free_form[k] = !(ty == GeomAbs_Plane || ty == GeomAbs_Cylinder || ty == GeomAbs_Cone || ty == GeomAbs_Sphere || ty == GeomAbs_Torus);
      }
    std::vector<size_t> order(by_volume.size());
    for (size_t k = 0; k < order.size(); ++k)
      order[k] = k;
    std::stable_sort(order.begin(), order.end(), [&](size_t x, size_t y) {
      return free_form[x] != free_form[y] ? free_form[y] : by_volume[x].first > by_volume[y].first;
    });
    {
      std::vector<std::pair<double, TopoDS_Shape>> sorted;
      for (size_t k : order)
        sorted.push_back(by_volume[k]);
      by_volume = sorted;
    }
    std::vector<Bnd_Box> boxes(by_volume.size());
    for (size_t k = 0; k < by_volume.size(); ++k)
      BRepBndLib::Add(by_volume[k].second, boxes[k]);
    HHist ch = new BRepTools_History();
    // The removed faces' pieces on the cavity, followed through each cut's history: a piece opens where one bounds
    // it (as reaches_opening tells it, without a distance per face: 1.2 s of shell-hang Shell 5's pocket).
    ShapeIMap open_faces;
    for (const TopoDS_Shape& f : removed)
      open_faces.Add(f);
    bool followed = true;
    // The cavity's pieces, each cut on its own by the slabs that reach its box: pieces that touch along an edge make
    // one input non-manifold, which our Boolean declines (69 of shell-hang Shell 5's cuts after our Shell 3, 8.7 s
    // in OCCT's). Each with a lower bound of its volume; slivers between slabs, a hundredth of a wall's cube, are no
    // pocket.
    struct Piece
    {
      TopoDS_Shape shape;
      Bnd_Box      box;
      double       low;
    };
    const double       sliver = 1e-2 * t * t * t;
    std::vector<Piece> cavity(1, Piece{solid, Bnd_Box(), rough_volume_of(solid) * (1 - 1e-2)});
    BRepBndLib::Add(solid, cavity[0].box);
    bool ok = true, shut = false;
    // A slab whose cut ours declines as non-manifold (the cavity left touching itself along an edge, which every
    // later cut then shares: 69 of shell-hang Shell 5's cuts after our Shell 3, 7.5 s in OCCT's) waits for a later
    // round, the slabs after it cutting that edge away; OCCT's cuts what is left once a round frees none (three
    // rounds at most). Ours cuts every piece the slab reaches before any is kept, so that it waits whole (30 of
    // cli-shell-gpf's Shell 3 cuts reached two pieces, 3.2 s in OCCT's).
    std::vector<size_t> pending(by_volume.size());
    for (size_t k = 0; k < pending.size(); ++k)
      pending[k] = k;
    struct Cut
    {
      TopoDS_Shape out;
      HHist        oh;
      bool         done = false;
    };
    // Consecutive slabs whose boxes are apart are cut in one Boolean (up to 32; 0.45 s of shell-hang Shell 5's
    // pocket); a batch ours declines is cut a slab at a time.
    std::vector<bool> curved(by_volume.size()), single(by_volume.size(), false);
    for (size_t k = 0; k < order.size(); ++k)
      curved[k] = free_form[order[k]];
    for (int round = 0; ok && !pending.empty(); ++round)
    {
      const bool          last = round >= 3;
      std::vector<size_t> waiting;
      std::vector<bool>   taken(by_volume.size(), false);
      for (size_t at = 0; ok && at < pending.size();)
      {
        const size_t k = pending[at];
        if (taken[k])
        {
          ++at;
          continue;
        }
        std::vector<size_t> batch{k};
        for (size_t j = at + 1; !last && !single[k] && !curved[k] && j < pending.size() && batch.size() < 32; ++j)
        {
          const size_t kj = pending[j];
          if (taken[kj])
            continue;
          if (single[kj] || curved[kj] || !std::all_of(batch.begin(), batch.end(), [&](size_t b) { return boxes[b].IsOut(boxes[kj]); }))
            break;
          batch.push_back(kj);
        }
        double gone = 0;
        for (size_t b : batch)
          gone += by_volume[b].first;
        const auto touches = [&](const Bnd_Box& box) {
          return std::any_of(batch.begin(), batch.end(), [&](size_t b) { return !boxes[b].IsOut(box); });
        };
        const auto cut_args = [&](const Piece& pc, ShapeList& a1, ShapeList& a2) {
          a1.Append(pc.shape);
          for (size_t b : batch)
            if (batch.size() == 1 || !boxes[b].IsOut(pc.box))
              a2.Append(by_volume[b].second);
        };
        std::vector<Cut> cuts(cavity.size());
        bool             wait = false, split = false;
        for (size_t q = 0; !last && !wait && !split && q < cavity.size(); ++q)
        {
          if (!touches(cavity[q].box))
            continue;
          ShapeList a1, a2;
          cut_args(cavity[q], a1, a2);
          cuts[q].done = quick_boolean(1, a1, a2, false, cuts[q].out, cuts[q].oh, false, QuickWhich::Ours);
          split        = !cuts[q].done && batch.size() > 1;
          wait         = !cuts[q].done && !split && rust_last_decline() == "a non-manifold result";
          // (So does one OCCT's fails to cut: cli-shell-gpf's Shell 3 on the merged cylinder, cut after the rest.)
          if (!cuts[q].done && !wait && !split)
            wait = !(cuts[q].done = quick_boolean(1, a1, a2, false, cuts[q].out, cuts[q].oh, false, QuickWhich::Occt));
        }
        if (split)
        {
          for (size_t b : batch)
            single[b] = true;
          continue;
        }
        for (size_t b : batch)
          taken[b] = true;
        if (wait)
        {
          waiting.push_back(k);
          continue;
        }
        std::vector<Piece> next;
        for (size_t q = 0; q < cavity.size(); ++q)
        {
          Piece& pc = cavity[q];
          if (!ok || !touches(pc.box))
          {
            next.push_back(std::move(pc));
            continue;
          }
          TopoDS_Shape out = cuts[q].out;
          HHist        oh  = cuts[q].oh;
          if (!cuts[q].done)
          {
            ShapeList a1, a2;
            cut_args(pc, a1, a2);
            ok = quick_boolean(1, a1, a2, false, out, oh, false, last ? QuickWhich::Either : QuickWhich::Occt);
          }
          if (!ok)
            break;
          followed = followed && !oh.IsNull();
          ShapeIMap next_open;
          for (int i = 1; followed && i <= open_faces.Extent(); ++i)
          {
            if (oh->IsRemoved(open_faces(i)))
              continue;
            const ShapeList& m = oh->Modified(open_faces(i));
            if (m.IsEmpty())
              next_open.Add(open_faces(i));
            for (ShapeList::Iterator mi(m); mi.More(); mi.Next())
              next_open.Add(mi.Value());
          }
          const auto opens_now = [&](const TopoDS_Shape& piece) {
            if (!followed)
              return reaches_opening(piece);
            for (TopExp_Explorer ff(piece, TopAbs_FACE); ff.More(); ff.Next())
              if (next_open.Contains(ff.Current()))
                return true;
            return false;
          };
          int pieces = 0;
          for (TopExp_Explorer e(out, TopAbs_SOLID); e.More(); e.Next())
            ++pieces;
          // (One piece left holds at least its volume less the slab's: integrated only when that may be a sliver,
          // 0.7 s of shell-hang Shell 5's pocket.)
          const auto low_of = [&](const TopoDS_Shape& piece) {
            if (pieces == 1 && pc.low - gone >= sliver)
              return pc.low - gone;
            // (OCCT's adaptive integral gave 0 for 12540 mm³ of cli-shell-gpf's Shell 3 cavity: a sliver only by the
            // exact volume.)
            if (const double rough = rough_volume_of(piece) * (1 - 1e-2); rough >= sliver)
              return rough;
            return volume_of(piece) * (1 - 1e-2);
          };
          const auto keep = [&](const TopoDS_Shape& piece, double low) {
            Piece kept{piece, Bnd_Box(), low};
            BRepBndLib::Add(piece, kept.box);
            next.push_back(std::move(kept));
          };
          size_t had = next.size();
          for (TopExp_Explorer e(out, TopAbs_SOLID); e.More(); e.Next())
            if (opens_now(e.Current()))
              if (const double low = low_of(e.Current()); low >= sliver * (1 - 1e-2))
                keep(e.Current(), low);
          if (next.size() == had && followed)
            for (TopExp_Explorer e(out, TopAbs_SOLID); e.More(); e.Next())
              if (reaches_opening(e.Current()))
                if (const double low = low_of(e.Current()); low >= sliver * (1 - 1e-2))
                  keep(e.Current(), low), followed = false;
          open_faces = next_open;
          if (!oh.IsNull())
            ch->Merge(oh);
        }
        cavity = std::move(next);
        shut   = ok && cavity.empty();
        ok     = ok && !shut;
      }
      // (None freed: the rest in OCCT's.)
      if (waiting.size() == pending.size())
        round = 2;
      pending = std::move(waiting);
    }
    lap("pocket one by one");
    say_work("pocket", work);
    // A piece thinner than a hundredth of the wall (twice its volume over its area) is no pocket either: a film between
    // a slab and a face it nearly follows, left by the order the cuts came in (cli-shell-gpf's Shell 3: 0.16 mm³ over
    // 104 mm² behind a drafted face, a 22-face groove in the floor OCCT's order never made).
    const auto film = [&](const Piece& pc) {
      if (pc.low >= t * t * t)
        return false;
      GProp_GProps g;
      BRepGProp::SurfaceProperties(pc.shape, g);
      return 2 * volume_of(pc.shape) < 1e-2 * t * g.Mass();
    };
    cavity.erase(std::remove_if(cavity.begin(), cavity.end(), film), cavity.end());
    ok = ok && !cavity.empty();
    ShapeList a1, a2;
    a1.Append(solid);
    for (size_t i = 0; ok && i < cavity.size(); ++i)
      a2.Append(cavity[i].shape);
    TopoDS_Shape cut;
    HHist        h;
    bool         cut_ok = ok && quick_boolean(1, a1, a2, false, cut, h);
    // A piece the solid can't lose on its own (left between two slabs cut in another order, its faces on theirs:
    // cli-shell-gpf's Shell 3, 1.4 mm³ whose cut alone leaves an inside-out solid and empties the cut of both) is no
    // pocket.
    if (ok && cavity.size() > 1 && !(cut_ok && valid_solid(cut)))
    {
      ShapeList kept;
      for (const Piece& pc : cavity)
      {
        ShapeList b1, b2;
        b1.Append(solid);
        b2.Append(pc.shape);
        TopoDS_Shape one;
        HHist        oh;
        if (quick_boolean(1, b1, b2, false, one, oh) && valid_solid(one))
          kept.Append(pc.shape);
      }
      if (!kept.IsEmpty() && kept.Extent() < (int)cavity.size())
        cut_ok = quick_boolean(1, a1, kept, false, cut, h);
    }
    if (cut_ok)
    {
      r  = cut;
      hb = h;
      hu = ch;
    }
    if (dbg)
      std::fprintf(stderr, "slabs: pocket one slab at a time: %s\n", shut ? "nothing left open" : r.IsNull() ? "failed" : "ok");
    // (More slabs leave no more open: the pocket grown from the openings took half of cli-delete-crash's refusal.)
    if (shut)
      return false;
  }
  // A slab turned inside out (a wall thinner than the shell, its offset folded through: crash957's Shell 2, 20 mm on
  // 0.5 mm walls, a -254 mm³ slab among 85) spoils their fuse: OCCT's took 30 s to fail. Failed at once.
  if (r.IsNull() && tools.Extent() > 1)
    for (ShapeList::Iterator it(tools); it.More(); it.Next())
      if (rough_volume_of(it.Value()) < -1e-3 * std::abs(t * t * t))
        return false;
  if (pocket && r.IsNull())
  {
    const ScopedWork          work(POCKET_GROWN, true);
    std::vector<TopoDS_Shape> all;
    std::vector<Bnd_Box>      boxes;
    for (ShapeList::Iterator it(tools); it.More(); it.Next())
    {
      all.push_back(it.Value());
      Bnd_Box b;
      BRepBndLib::Add(it.Value(), b);
      boxes.push_back(b);
    }
    std::vector<bool> used(all.size(), false);
    Bnd_Box           reach;
    for (const TopoDS_Shape& g : removed)
      BRepBndLib::Add(g, reach);
    reach.Enlarge(t);
    ShapeList open;
    for (int round = 0; round < 20; ++round)
    {
      bool grew = false;
      for (size_t k = 0; k < all.size(); ++k)
        if (!used[k] && !boxes[k].IsOut(reach))
          used[k] = grew = true;
      if (!grew && round > 0)
        break;
      ShapeList sel;
      for (size_t k = 0; k < all.size(); ++k)
        if (used[k])
          sel.Append(all[k]);
      if (sel.IsEmpty())
        return false;
      TopoDS_Shape u = sel.First();
      HHist        uh;
      if (sel.Extent() > 1)
      {
        ShapeList first, rest = sel;
        first.Append(rest.First());
        rest.RemoveFirst();
        if (!quick_boolean(0, first, rest, bop_parallel(), u, uh, true))
          return false;
      }
      lap("pocket fuse");
      if (dbg)
      {
        say_work("pocket grown", work);
        std::fprintf(stderr, "slabs: pocket union %.6g, %d solids, valid %d\n", volume_of(u), solid_count(u), (int)BRepCheck_Analyzer(u).IsValid());
      }
      ShapeList a1, a2;
      a1.Append(solid);
      a2.Append(u);
      TopoDS_Shape deep;
      HHist        dh;
      if (!quick_boolean(1, a1, a2, bop_parallel(), deep, dh))
        return false;
      lap("pocket cut");
      open.Clear();
      Bnd_Box    next;
      const bool every = std::all_of(used.begin(), used.end(), [](bool b) { return b; });
      for (TopExp_Explorer e(deep, TopAbs_SOLID); e.More(); e.Next())
      {
        // With every slab in, the regions that reach no opening are voids, as Parasolid makes them (82ac: three
        // shells).
        // (Slivers between slabs, a hundredth of a wall's cube, are no regions: 0.06 mm³ ones on Shell 5 at 3 mm.)
        if (volume_of(e.Current()) < 1e-2 * t * t * t)
          continue;
        const bool touches = every || reaches_opening(e.Current());
        if (dbg)
          std::fprintf(stderr, "slabs: pocket region %.6g, %s\n", volume_of(e.Current()), touches ? "open" : "closed");
        if (touches)
        {
          open.Append(e.Current());
          BRepBndLib::Add(e.Current(), next);
        }
      }
      if (dbg)
        std::fprintf(stderr, "slabs: pocket round %d: %d of %d slabs, %d open regions\n", round, sel.Extent(), tools.Extent(), open.Extent());
      union_ = u;
      hu = uh;
      hc = dh;
      if (open.IsEmpty())
        return false;
      next.Enlarge(1e-6 * (1 + t));
      reach = next;
    }
    lap("pocket regions");
    ShapeList a1;
    a1.Append(solid);
    TopoDS_Shape cut;
    HHist        ch;
    if (!quick_boolean(1, a1, open, bop_parallel(), cut, ch))
      return false;
    r  = cut;
    hb = ch;
    lap("pocket out");
  }
  // Outward: where the part itself runs on past an opening's plane, or has another face in it, its walls stay there, and
  // the others end at the plane. (Cut before the fuse, a slab at a time: all of a union by the space past the plane
  // less the walls kept there took OCCT two thirds of a minute and lost walls.)
  std::vector<TopoDS_Shape> ended;
  if (!pocket && sign > 0 && !trimmed_past_openings(tools, solid, removed, std::abs(t), ended, sources))
    return false;
  if (!ended.empty())
  {
    if (!fillers_within_walls(tools, vfaces, ended, std::abs(t), sources))
      return false;
    walls_to_openings(solid, ef, vfaces, rm, ended, std::abs(t), tools, sources);
  }
  if (dbg && !ended.empty())
    lap("walls kept past an opening's plane");
  // (Unify can turn our Boolean's slab pieces inside out: pieces of one cylinder on two surfaces of opposite axes
  // meeting along one's u = 0 line (sweep seed 195: OCCT's TransformPCurves makes those edges seams in place, the
  // merge fails, a face is left as its cylinder's complement). Then OCCT's Boolean again, whose pieces unify.)
  HHist        hs;
  TopoDS_Shape split;
  // Our Boolean's valid result whose pieces unify left apart: kept where OCCT's then fails (sweep seed 1223's first
  // Shell, OCCT's common empty).
  struct Kept
  {
    TopoDS_Shape r, split, union_;
    HHist        hb, hu, hs;
  };
  std::optional<Kept> kept;
  // OCCT's Boolean after ours, its unify broken but its pieces valid: healed below first, ours only where that fails.
  bool heal_before_kept = false;
  const auto          back_to_kept = [&] {
    if (!kept)
      return false;
    r      = kept->r;
    split  = kept->split;
    union_ = kept->union_;
    hb     = kept->hb;
    hu     = kept->hu;
    hs     = kept->hs;
    if (dbg)
      std::fprintf(stderr, "slabs: OCCT's Boolean failed: our Boolean's result kept\n");
    return true;
  };
  // `r`, broken by unify, healed and unified again: taken where that is valid with the volume there was before (unify
  // can break the common's own edges in place, so `split` no longer tells it: a copy does).
  TopoDS_Shape before_unify;
  const auto   healed_again = [&] {
    if (hs.IsNull())
      return false;
    ShapeFix_Shape fix(r);
    fix.Perform();
    ShapeUpgrade_UnifySameDomain again(fix.Shape(), true, true, false);
    again.SetLinearTolerance(1e-7);
    again.SetAngularTolerance(1e-10);
    again.Build();
    const TopoDS_Shape healed = single_solid(again.Shape());
    const double       v0     = volume_of(before_unify);
    if (!valid_solid(healed) || std::abs(volume_of(healed) - v0) > 1e-5 * std::abs(v0))
      return false;
    if (!fix.Context().IsNull() && !fix.Context()->History().IsNull())
      hs->Merge(fix.Context()->History());
    hs->Merge(again.History());
    r = healed;
    return true;
  };
  // (The union's tolerances before a widened vertex was put back: restored where the common needs them.)
  std::vector<std::pair<TopoDS_Shape, double>> put_back;
  // (OCCT's union in the first round serves the second too, unless the first one's unify broke it in place:
  // motor-mount-jack at 1 mm fused its 30 twice, 13 s each, and ran into the time limit on a busy Mac.)
  std::optional<std::pair<TopoDS_Shape, HHist>> occts;
  for (const QuickWhich which : {QuickWhich::Either, QuickWhich::Occt})
  {
    bool our_union = false;
    if (occts && valid_solid(occts->first))
    {
      union_ = occts->first;
      hu     = occts->second;
      if (dbg)
        std::fprintf(stderr, "slabs: the first round's union again\n");
    }
    else if (!pocket && tools.Extent() == 1)
      union_ = tools.First();
    else if (!pocket)
    {
      ShapeList first, rest = tools;
      first.Append(rest.First());
      rest.RemoveFirst();
      TopoDS_Shape fu_out;
      HHist        fu_hist;
      // Very many slabs, free-form faces' among them: OCCT's two at a time, pairs in parallel (1b21da33's 96: OCCT's
      // one fuse serial, failing after 12-19 s on x86, two at a time 4.5-7 s; ours marches their offset surfaces for
      // 1.3 s before declining). Else one fuse (21497e46's 93 slabs of planes and cylinders: OCCT's 8 s, two at a time
      // 23-31 s and short of a slab). Fewer with free-form ones: OCCT's at once (ours declined each such fuse of the
      // shell corpus, after up to 5.3 s: abf39e20's 40 slabs).
      const bool       many = tools.Extent() >= 64 && t_slab_free_form;
      const QuickWhich own  = t_slab_free_form && which == QuickWhich::Either ? QuickWhich::Occt : which;
      const bool       one  = !many && quick_boolean(0, first, rest, bop_parallel(), fu_out, fu_hist, true, own);
      // (Fewer, OCCT's one fuse failing: no fuse two at a time, which failed too on each such Shell of qa's
      // cli-draft-hang at 2-4x the time: 93095f96e9.)
      if (!one && !many)
      {
        if (back_to_kept())
          break;
        return false;
      }
      if (!one)
      {
        // OCCT's one fuse failing where two at a time works (1b21da33's 96 slabs).
        lap("not ours");
        std::vector<TopoDS_Shape> all;
        for (const TopoDS_Shape& x : tools)
          all.push_back(x);
        const bool tree = fuse_tree_scaled(all, bop_parallel(), fu_out, fu_hist);
        if (dbg)
          std::fprintf(stderr, "slabs: the fuse failed; two at a time: %s\n", tree ? "done" : "failed");
        if (!tree)
        {
          if (back_to_kept())
            break;
          return false;
        }
      }
      // OCCT's fuse checked (ours is exact, bool's gate judging it against OCCT's; the checks ask every slab, 0.1 s of
      // Shell 7's 30 slabs, qa's cli-suppress-stall): each slab's volume, centre, box and classifier once, when asked.
      std::vector<GProp_GProps>                                 tool_props;
      std::vector<Bnd_Box>                                      tool_boxes;
      std::vector<std::unique_ptr<BRepClass3d_SolidClassifier>> tool_in;
      double                                                    biggest = 0;
      const auto                                                slab_props = [&] {
        if (!tool_props.empty())
          return;
        for (const TopoDS_Shape& x : tools)
        {
          tool_props.push_back(volume_props(x));
          biggest = std::max(biggest, tool_props.back().Mass());
          tool_boxes.emplace_back();
          BRepBndLib::Add(x, tool_boxes.back());
          tool_in.push_back(std::make_unique<BRepClass3d_SolidClassifier>(x));
        }
      };
      const auto in_tool = [&](size_t k, const gp_Pnt& p) {
        tool_in[k]->Perform(p, 1e-7);
        return tool_in[k]->State() == TopAbs_IN;
      };
      // (Or without a slab: on OCCT's copy of sweep seed 2115's part the fuse dropped a concave filler, a hole in
      // the wall. A slab's centre, inside it, must be inside the union.)
      std::vector<std::optional<gp_Pnt>> tool_at;
      const auto                         dropped_slabs = [&](const TopoDS_Shape& u) {
        if (tool_at.empty())
        {
          BRepClass3d_SolidClassifier part(solid);
          int                         k = 0;
          for (const TopoDS_Shape& x : tools)
          {
            std::optional<gp_Pnt> at = tool_props[(size_t)k].CentreOfMass();
            // (A half ring's centre isn't in it: a point just inside one of its faces, in the part.)
            if (!in_tool((size_t)k, *at))
            {
              at.reset();
              for (TopExp_Explorer e(x, TopAbs_FACE); e.More() && !at; e.Next())
              {
                gp_Pnt p;
                gp_Dir n;
                if (!inner_point(TopoDS::Face(e.Current()), p, n))
                  continue;
                p.Translate(gp_Vec(n) * -1e-2 * t);
                part.Perform(p, 1e-7);
                if (in_tool((size_t)k, p) && (sign > 0 || part.State() == TopAbs_IN))
                  at = p;
              }
            }
            tool_at.push_back(at);
            ++k;
          }
        }
        std::vector<size_t>         out;
        BRepClass3d_SolidClassifier in_union(u);
        for (size_t k = 0; k < tool_at.size(); ++k)
        {
          if (!tool_at[k])
            continue;
          in_union.Perform(*tool_at[k], 1e-7);
          if (in_union.State() == TopAbs_OUT)
            out.push_back(k);
        }
        return out;
      };
      // (Or without a piece of one: on Linux's fuse of sweep seed 1663's 34 slabs, a sliver of a slab by the input's
      // tiny steps, its cavity 0.04 mm from the part where the macOS build's fuse, its slabs differing in the last
      // bits, kept it. Just past a face of the union, out of it, must be out of every slab.)
      std::optional<BRepClass3d_SolidClassifier> in_part;
      const auto uncovers_a_slab = [&](const TopoDS_Shape& u) {
        slab_props();
        BRepClass3d_SolidClassifier in_union(u);
        for (TopExp_Explorer e(u, TopAbs_FACE); e.More(); e.Next())
        {
          gp_Pnt p;
          gp_Dir n;
          if (!inner_point(TopoDS::Face(e.Current()), p, n))
            continue;
          const gp_Pnt q       = p.Translated(gp_Vec(n) * 1e-2 * t);
          bool         in_slab = false;
          for (size_t k = 0; k < tool_boxes.size() && !in_slab; ++k)
            in_slab = !tool_boxes[k].IsOut(q) && in_tool(k, q);
          if (!in_slab)
            continue;
          in_union.Perform(q, 1e-7);
          if (in_union.State() != TopAbs_OUT)
            continue;
          // Inward, the result is the part's common with the union: a slab left uncovered outside the part can't
          // change it (bop-pairs-gpf-5267's Shell 4: a slab past the part flagged, its redo of 17 came back broken).
          if (sign < 0)
          {
            if (!in_part)
              in_part.emplace(solid);
            in_part->Perform(q, 1e-7);
            if (in_part->State() == TopAbs_OUT)
              continue;
          }
          return true;
        }
        return false;
      };
      // (Empty or turned inside out, smaller than its biggest slab (sweep seed 1223's second Shell, 64 slabs); two at
      // a time, as op_boolean's tree, gave the union.)
      const auto broken = [&](const TopoDS_Shape& u) {
        slab_props();
        return solid_count(u) == 0 || volume_of(u) < biggest * (1 - 1e-6) || !dropped_slabs(u).empty();
      };
      const bool ours       = quick_boolean_ours();
      const bool one_broken = !ours && broken(fu_out);
      our_union             = one && ours;
      std::vector<TopoDS_Shape> all;
      for (const TopoDS_Shape& x : tools)
        all.push_back(x);
      // Inward, the part less a fuse short of pieces of slabs, each piece wholly inside a slab, fused back (none: the
      // part already inside). The redo can only grow the union, so it covers the part as well and the common is the
      // same part (cli-fillet2-segv's Shell 2, walls filling the part: 1.4 s of redo on vibe2; SLAB-PAIRS).
      const auto patched = [&] {
        ShapeList    a1, a2, pieces;
        TopoDS_Shape gone, pu;
        HHist        gh, ph;
        a1.Append(solid);
        a2.Append(fu_out);
        if (!quick_boolean(1, a1, a2, bop_parallel(), gone, gh, false, which))
          return false;
        for (TopExp_Explorer e(gone, TopAbs_SOLID); e.More(); e.Next())
        {
          const double vp = volume_of(e.Current());
          Bnd_Box      pb;
          BRepBndLib::Add(e.Current(), pb);
          bool inside = false;
          for (size_t k = 0; k < all.size() && !inside; ++k)
          {
            if (tool_boxes[k].IsOut(pb))
              continue;
            ShapeList    p1, p2;
            TopoDS_Shape left;
            HHist        lh;
            p1.Append(e.Current());
            p2.Append(all[k]);
            inside = quick_boolean(1, p1, p2, false, left, lh, false, which) && volume_of(left) <= vp * 1e-6;
          }
          if (!inside)
            return false;
          pieces.Append(e.Current());
        }
        if (pieces.IsEmpty())
          return true;
        a2.Clear();
        a2.Append(fu_out);
        if (!quick_boolean(0, a2, pieces, bop_parallel(), pu, ph, false, which) || broken(pu))
          return false;
        if (!fu_hist.IsNull() && !ph.IsNull())
          fu_hist->Merge(ph);
        fu_out = pu;
        return true;
      };
      const bool short_of_some = !one_broken && !ours && uncovers_a_slab(fu_out);
      if (short_of_some && sign < 0 && patched())
      {
        if (dbg)
          std::fprintf(stderr, "slabs: the fuse came back without pieces of slabs, each inside one: fused back\n");
      }
      else if (one_broken || short_of_some)
      {
        ++t_slab_redos;
        TopoDS_Shape tr_out;
        HHist        tr_hist;
        // (Not again where the fuse was two at a time already: the same slabs, the same union.)
        const bool   tree = one && fuse_tree_scaled(all, bop_parallel(), tr_out, tr_hist);
        // (Two at a time can drop slabs too, a sleeve one wall thick whose two faces' slabs are the same: fused back. Not
        // beside a free-form face's slab: a loft's came back with its rim twice, and the retry from outside builds it.)
        if (tree && !t_slab_free_form)
          if (const std::vector<size_t> gone = dropped_slabs(tr_out); !gone.empty())
          {
            ShapeList    a1, a2;
            TopoDS_Shape with;
            HHist        wh;
            a1.Append(tr_out);
            for (const size_t k : gone)
              a2.Append(all[k]);
            const bool back = quick_boolean(0, a1, a2, bop_parallel(), with, wh, true) && dropped_slabs(with).size() < gone.size();
            if (dbg)
              std::fprintf(stderr, "slabs: %zu slabs dropped two at a time, fused back: %s\n", gone.size(), back ? "yes" : "no");
            if (back)
            {
              tr_out = with;
              if (!tr_hist.IsNull() && !wh.IsNull())
                tr_hist->Merge(wh);
            }
          }
        // (A fuse short only of a piece of a slab is kept unless the one two at a time is whole: on qa's
        // bop-pairs-gpf-5267's Shell 4 the one fuse was flagged and the 17 slabs two at a time came back as one, its
        // Shell failed.)
        // (Smaller than its biggest slab, it isn't their union: a made-up neck's outward Shell was left with two slivers.)
        const bool sound  = tree && solid_count(tr_out) > 0 && volume_of(tr_out) >= biggest * (1 - 1e-6);
        const bool better = sound && (one_broken || (!broken(tr_out) && !uncovers_a_slab(tr_out)));
        if (dbg)
          std::fprintf(stderr, "slabs: the fuse came back empty, too small or without (a piece of) a slab; two at a time: %s%s\n",
                       !tree ? "failed" : sound ? "done" : "smaller than its biggest slab", better ? "" : one_broken ? "" : " (not whole: the one fuse kept)");
        if (better)
        {
          fu_out    = tr_out;
          fu_hist   = tr_hist;
          our_union = false;
        }
        else if (one_broken)
        {
          if (back_to_kept())
            break;
          return false;
        }
      }
      union_ = fu_out;
      hu = fu_hist;
      // (OCCT's fuse can widen a vertex where slabs meet past anything a slab needs (0.38 mm on sweep seed 1223's
      // 1.5 mm Shell, its slabs 1e-5): the part kept it and its next Shell failed. Put back to what its edges need,
      // where the union shares nothing with the part.)
      const auto widest = [](const TopoDS_Shape& x) {
        double m = 0;
        for (TopExp_Explorer v(x, TopAbs_VERTEX); v.More(); v.Next())
          m = std::max(m, BRep_Tool::Tolerance(TopoDS::Vertex(v.Current())));
        return m;
      };
      double slabs_tol = 0;
      for (const TopoDS_Shape& x : tools)
        slabs_tol = std::max(slabs_tol, widest(x));
      const double wide = widest(union_);
      if (wide > 10 * slabs_tol)
      {
        ShapeIMap part;
        TopExp::MapShapes(solid, TopAbs_VERTEX, part);
        bool shared = false;
        for (TopExp_Explorer v(union_, TopAbs_VERTEX); v.More() && !shared; v.Next())
          shared = part.Contains(v.Current());
        // (Its tolerances kept: where the common then comes back empty, they go back (bdf2d677 on its STEP's tighter
        // tolerances: a vertex the fuse widened to 0.073 mm, put back to 1.4e-4 mm, and the common was empty).)
        if (!shared)
        {
          put_back.clear();
          for (const TopAbs_ShapeEnum k : {TopAbs_VERTEX, TopAbs_EDGE, TopAbs_FACE})
          {
            ShapeIMap m;
            TopExp::MapShapes(union_, k, m);
            for (int j = 1; j <= m.Extent(); ++j)
              put_back.emplace_back(m(j), k == TopAbs_VERTEX ? BRep_Tool::Tolerance(TopoDS::Vertex(m(j))) : k == TopAbs_EDGE ? BRep_Tool::Tolerance(TopoDS::Edge(m(j))) : BRep_Tool::Tolerance(TopoDS::Face(m(j))));
          }
          BRepLib::UpdateTolerances(union_, true);
        }
        if (dbg)
          std::fprintf(stderr, "slabs: the fuse widened a vertex (%g mm, the slabs' %g): %s\n", wide * 1e3, slabs_tol * 1e3, shared ? "shared, kept" : "put back");
      }
    }
    lap("fuse");
    t_slab_fused = !pocket;
    if (!pocket && !our_union && tools.Extent() > 1)
      occts = {union_, hu};
    if (dbg)
      std::fprintf(stderr, "slabs: %d tools, union volume %.6g\n", tools.Extent(), volume_of(union_));
    if (!pocket && sign < 0)
    {
      ShapeList a1, a2;
      a1.Append(solid);
      a2.Append(union_);
      TopoDS_Shape co_out;
      HHist        co_hist;
      // (OCCT's in parallel: a quarter faster on qa's shell matrix, SHELL-SLOW.)
      if (!quick_boolean(2, a1, a2, bop_parallel(), co_out, co_hist, false, which))
      {
        if (dbg)
          std::fprintf(stderr, "slabs: common failed\n");
        if (back_to_kept())
          break;
        return false;
      }
      r = co_out;
      hb = co_hist;
      if (!put_back.empty() && !(volume_of(r) > 0 && valid_solid(r)))
      {
        for (const auto& [x, tl] : put_back)
          if (x.ShapeType() == TopAbs_VERTEX)
            occ::down_cast<BRep_TVertex>(x.TShape())->Tolerance(tl);
          else if (x.ShapeType() == TopAbs_EDGE)
            occ::down_cast<BRep_TEdge>(x.TShape())->Tolerance(tl);
          else
            occ::down_cast<BRep_TFace>(x.TShape())->Tolerance(tl);
        put_back.clear();
        const bool again = quick_boolean(2, a1, a2, bop_parallel(), co_out, co_hist, false, which);
        if (dbg)
          std::fprintf(stderr, "slabs: the common empty on the put-back union; on the fuse's tolerances: %s\n", again ? "done" : "failed");
        if (again)
        {
          r  = co_out;
          hb = co_hist;
        }
      }
    }
    else if (!pocket)
    {
      // Outward: the wall is outside the solid, and stops at the planes of the
      // removed faces.
      ShapeList objs, tls;
      objs.Append(union_);
      tls.Append(solid);
      Bnd_Box box;
      BRepBndLib::Add(union_, box);
      std::vector<std::pair<gp_Pnt, gp_Dir>> ends;
      for (const TopoDS_Shape& g : removed)
      {
        gp_Pnt p;
        gp_Dir n;
        if (BRepAdaptor_Surface(TopoDS::Face(g)).GetType() != GeomAbs_Plane || !inner_point(TopoDS::Face(g), p, n))
          continue;
        ends.emplace_back(p, n);
        if (std::any_of(ended.begin(), ended.end(), [&](const TopoDS_Shape& x) { return x.IsSame(g); }))
          continue;
        // A prism of a large rectangle on the removed face's plane, outward.
        const double size = std::sqrt(box.SquareExtent()) * 2 + 10 * t;
        TopoDS_Face  big  = BRepBuilderAPI_MakeFace(gp_Pln(gp_Ax3(p, n)), -size, size, -size, size).Face();
        tls.Append(BRepPrimAPI_MakePrism(big, gp_Vec(n) * size).Shape());
      }
      TopoDS_Shape cu_out;
      HHist        cu_hist;
      bool         cut = quick_boolean(1, objs, tls, false, cu_out, cu_hist, false, which);
      // (OCCT can take the wall's shell for a hollow where a ray of its passes a cone's tip, and drop it: a box with a cone
      // on its side, opened there, 2 mm outward, kept the disc over the cone's top alone, 226 of 8,784 mm3. A turned
      // frame's rays pass it.)
      // (Where the wall lies in what is cut off no turn brings it back.)
      gp_Pnt lost(1e10, 0, 0);
      if (cut && cut_lost_wall(cu_out, union_, solid, removed, ends, t, &lost))
      {
        const bool cut_off = std::any_of(tls.begin(), tls.end(), [&](const TopoDS_Shape& x) { return !x.IsSame(solid) && InSolids(x)(lost); });
        if (dbg)
          std::fprintf(stderr, "slabs: the cut lost a wall%s\n", cut_off ? " behind an opening's plane" : ": again in a turned frame");
        cut = false;
        // (A small turn first: the faces' boxes stay thin. A body that isn't valid is taken where no other frame's is.)
        // (Nor where nothing is left of the wall, or less: that union is broken in every frame.)
        const double                                  left = volume_of(cu_out);
        std::optional<std::pair<TopoDS_Shape, HHist>> spare;
        for (const double turn : {0.01, 0.1, 0.2})
        {
          if (cut_off || left <= 0)
            break;
          ScaledInputs turned(1);
          turned.S.SetRotation(gp_Ax1(gp_Pnt(0, 0, 0), gp_Dir(1, 2, 3)), turn);
          turned.Sinv = turned.S.Inverted();
          ShapeList o, w;
          o.Append(turned.scale(union_));
          for (const TopoDS_Shape& x : tls)
            w.Append(turned.scale(x));
          BRepAlgoAPI_Cut again;
          again.SetArguments(o);
          again.SetTools(w);
          again.Build(new_cancel_indicator()->Start());
          if (!again.IsDone() || again.HasErrors())
            continue;
          cu_hist = again.History();
          cu_out  = turned.unscale(again.Shape(), cu_hist);
          turned.hist->Merge(cu_hist);
          cu_hist = turned.hist;
          cut     = !cut_lost_wall(cu_out, union_, solid, removed, ends, t);
          if (dbg)
            std::fprintf(stderr, "slabs: turned by %g: %.4f mm3, before %.4f%s\n", turn, volume_of(cu_out) * 1e9, left * 1e9, cut ? "" : ", a wall lost");
          if (cut && !valid_solid(cu_out))
          {
            if (!spare)
              spare.emplace(cu_out, cu_hist);
            cut = false;
            continue;
          }
          if (cut)
            break;
        }
        if (!cut && spare)
          std::tie(cu_out, cu_hist) = *spare, cut = true;
      }
      if (!cut)
      {
        if (back_to_kept())
          break;
        return false;
      }
      r = cu_out;
      hb = cu_hist;
      // (A face OCCT's cut leaves loose inside the wall: unify would make it a cone with no edges.)
      if (r.ShapeType() == TopAbs_COMPOUND)
      {
        BRep_Builder    bb;
        TopoDS_Compound all;
        bb.MakeCompound(all);
        bool any = false;
        for (TopoDS_Iterator x(r); x.More(); x.Next())
        {
          const TopoDS_Shape y = without_internal_faces(x.Value());
          any                  = any || !y.IsSame(x.Value());
          bb.Add(all, y);
        }
        if (any)
          r = all;
      }
    }
    lap("common");
    if (dbg)
      std::fprintf(stderr, "slabs: common volume %.6g valid %d\n", volume_of(r), (int)valid_solid(r));
    // (Outward and in more pieces than the part: the feature refuses that body, so its faces needn't be merged.)
    if (!pocket && sign > 0 && more_solids(r, solid) && valid_solid(r))
    {
      out.result  = r;
      out.history = shell_history(solid, r, {hb}, {hu, hb}, sources, removed);
      return true;
    }
    // Merge the faces split up by the slab construction. (Planes 1e-10 rad apart too: pieces of one wall our Boolean
    // left 4.5e-12 apart stayed two faces at OCCT's 1e-12, shell-hang Shell 5's after our Shell 3.)
    // (Before unify, which can turn the common's own edges into seams in place: `split` is checked after it.)
    const bool opposite =
      which == QuickWhich::Either && !pocket && rust_boolean_on() && opposite_axis_cylinders(r) && valid_solid(r);
    HHist framed;
    const TopoDS_Shape unframed = r;
    before_unify = r.IsNull() ? r : BRepBuilderAPI_Copy(r, false).Shape();
    r = cylinders_on_one_frame(r, solid, framed);
    ShapeUpgrade_UnifySameDomain usd(r, true, true, false);
    usd.SetLinearTolerance(1e-7);
    usd.SetAngularTolerance(1e-10);
    bool unframe = false, threw = false;
    try
    {
      usd.Build();
      // (Or broke the solid: sweep seed 2294's thin D-shaped plate shelled hollow kept its 53 split faces, where
      // unframed unify gives OCCT's 8.)
      unframe = !framed.IsNull() && !valid_solid(single_solid(usd.Shape()));
      if (dbg && unframe)
        std::fprintf(stderr, "slabs: unify broke the framed cylinders: unframed\n");
    }
    catch (const Standard_Failure& e)
    {
      // (Unify threw on the cylinders put on one frame: sweep seed 1420's two fused cylinders, shelled hollow.)
      if (framed.IsNull())
        throw;
      if (dbg)
        std::fprintf(stderr, "slabs: unify threw on the framed cylinders (%s): unframed\n", e.GetMessageString());
      unframe = threw = true;
    }
    if (unframe)
    {
      const TopoDS_Shape on_frames = r;
      // (A copy of the framed result: the unframed unify breaks the edges they share in place.)
      TopoDS_Shape first;
      HHist        first_history;
      if (!threw && which == QuickWhich::Either && !pocket && rust_boolean_on())
      {
        BRepBuilderAPI_Copy copy(usd.Shape(), false);
        NCollection_List<TopoDS_Shape> from;
        from.Append(usd.Shape());
        first         = copy.Shape();
        first_history = new BRepTools_History();
        first_history->Merge(framed);
        first_history->Merge(usd.History());
        first_history->Merge(new BRepTools_History(from, copy));
      }
      usd.Initialize(unframed, true, true, false);
      try
      {
        usd.Build();
      }
      catch (const Standard_Failure& e)
      {
        // (It threw on both: OCCT's Boolean next, where ours made these pieces; compat-pattern shelled outward.)
        if (which == QuickWhich::Occt || pocket || !rust_boolean_on())
          throw;
        if (dbg)
          std::fprintf(stderr, "slabs: unify threw on the unframed cylinders too (%s): OCCT's Boolean\n", e.GetMessageString());
        continue;
      }
      // Unframed where that keeps the solid; where it breaks it too, the framed one (healed below): the disc with a
      // boss and a block shelled on OCCT's Boolean, whose pieces' last bits differ on macOS and Windows, unify framed
      // into 33 faces, an edge on three, and unframed into 45, a shell left open: unframed and healed, 44 faces, framed
      // and healed, Linux's 28 (main CI 48974458624).
      if (!threw && !valid_solid(single_solid(usd.Shape())))
      {
        if (dbg)
          std::fprintf(stderr, "slabs: unify broke the unframed cylinders too: framed\n");
        // (Healed first: OCCT's Boolean takes several times as long, SHELL-COMPAT-PATTERN-SLOWER.)
        if (!first.IsNull())
        {
          r  = first;
          hs = first_history;
          if (healed_again() && !unmerged_neighbours(r))
          {
            split = r;
            if (dbg)
              std::fprintf(stderr, "slabs: the framed one healed and unified again\n");
            break;
          }
          r = on_frames;
        }
        usd.Initialize(on_frames, true, true, false);
        usd.Build();
      }
      else
      {
        framed = HHist();
        r      = unframed;
      }
    }
    hs = usd.History();
    if (!framed.IsNull())
    {
      framed->Merge(hs);
      hs = framed;
    }
    lap("unify");
    split = single_solid(r);
    r = single_solid(usd.Shape());
    // OCCT's Boolean where unify broke valid pieces, ours on one cylinder on two opposite axes among them (an invalid
    // common stays invalid there and its fuse took ~0.5 s, cli-draft-segv Shell 7, ~2.5 s in cli-fillet-hang), or left
    // pieces of one wall apart: sweep seed 2732's outer cylinder, our Boolean's pieces on three frames of it (the slabs'
    // and two planar slabs' sides), 15 faces after unify where OCCT's union gave one. Not where unify left two faces on
    // one surface apart: it refuses that itself, and OCCT's pieces stay apart too (qa's cli-delete-crash Shell 2: ours
    // 77 faces in 0.4 s, OCCT's 79 in 3.2 s more).
    const bool valid = valid_solid(r);
    // (Healed first where its pieces are valid: Windows' unify of the disc with a boss and a block on OCCT's pieces
    // broke both framings, and our 43 faces, left apart, came back where the healed one is Linux's and live's 28.)
    heal_before_kept = which == QuickWhich::Occt && !valid && kept && valid_solid(split);
    if (which == QuickWhich::Occt && !valid && !heal_before_kept)
      back_to_kept();
    bool refused = false;
    if (pocket || which == QuickWhich::Occt || !rust_boolean_on() || (valid ? !unmerged_neighbours(r, &refused) || refused : !(valid_solid(split) || opposite)))
      break;
    if (valid)
      kept = Kept{r, split, union_, hb, hu, hs};
    if (dbg)
      std::fprintf(stderr, "slabs: unify broke or left apart our Boolean's pieces: OCCT's Boolean\n");
  }
  // Unify can break a valid result (qa5 P1-16 at 1 mm): healed and unified again where that keeps the volume (the
  // macOS and Windows builds' unify left a seam edge in three faces, SHELL-DISC-BOSS-CI-MAC-WIN), else the split one.
  if (!valid_solid(r) && valid_solid(split))
  {
    if (!healed_again())
    {
      r  = split;
      hs = HHist();
    }
    if (dbg)
      std::fprintf(stderr, "slabs: unify broke the result: %s\n", r == split ? "the split one" : "healed and unified again");
    if (heal_before_kept && r.IsSame(split))
      back_to_kept();
  }
  // Still invalid (P1-16's chamfer corners: the volume is live's, the
  // check fails): healed, when that keeps the volume.
  if (!valid_solid(r) && !r.IsNull())
  {
    ShapeFix_Shape fix(r);
    fix.Perform();
    const TopoDS_Shape fixed = single_solid(fix.Shape());
    const double       v0    = volume_of(r);
    if (valid_solid(fixed) && std::abs(volume_of(fixed) - v0) <= 1e-6 * std::abs(v0))
    {
      const HHist fh = fix.Context().IsNull() ? HHist() : fix.Context()->History();
      if (!fh.IsNull())
      {
        if (hs.IsNull())
          hs = fh;
        else
          hs->Merge(fh);
      }
      r = fixed;
    }
  }
  // (Edges left inside its faces bound nothing: a countersunk block's, 8b2df1c3, had two as long as the wall.)
  {
    HHist              ih;
    const TopoDS_Shape c = without_internal(r, ih);
    if (!ih.IsNull() && valid_solid(c))
    {
      if (hs.IsNull())
        hs = ih;
      else
        hs->Merge(ih);
      r = c;
    }
  }
  // Faces on one plane or cylinder still meeting along an edge (OCCT's unify left a hole's wall in two pieces, after
  // either Boolean: bool sweep seed 3020): the kernel's unify, kept where valid with the volume.
  if (valid_solid(r) && unmerged_neighbours(r))
  {
    HHist              uh;
    const TopoDS_Shape u  = single_solid(unify_shape(r, uh));
    const double       v0 = volume_of(r);
    if (!u.IsSame(r) && valid_solid(u) && std::abs(volume_of(u) - v0) <= 1e-9 * std::abs(v0))
    {
      if (!uh.IsNull())
      {
        if (hs.IsNull())
          hs = uh;
        else
          hs->Merge(uh);
      }
      r = u;
    }
  }
  if (std::getenv("NOSHAPE_SHELL_DEBUG"))
    std::fprintf(stderr, "slabs: result valid %d volume %.6g (solid %.6g)\n", (int)valid_solid(r), r.IsNull() ? 0.0 : volume_of(r), volume_of(solid));
  if (!r.IsNull())
    narrow_new_vertices(r, solid);
  if (!std::getenv("NOSHAPE_SHELL_NO_PCURVE_REFIT"))
    try
    {
      refit_loose_pcurves(r, solid);
    }
    catch (const Standard_Failure&)
    {
    }
  if (!valid_solid(r))
    return false;
  const double vr = volume_of(r), vs = volume_of(solid);
  if (std::getenv("NOSHAPE_SHELL_DEBUG"))
    std::fprintf(stderr, "slabs: result volume %.17g solid %.17g\n", vr, vs);
  // (Inward: not more than the solid. Equal within rounding (walls covering a thin part whole: the part as it was) is
  // not more: OCCT's and noshape's Booleans round that 1e-16 either way, and a Shell failed or not by it
  // (RUST-SHELL-2AFC).)
  if (!(vr > 0) || (sign < 0 && !(vr <= vs * (1 + 1e-9))))
    return false;
  // Inward, every kept face stays whole: the result's area is at least theirs (82ac's sibling ca43c447: only four
  // pieces of tube walls came out of the fuse, 258 mm³ of a 0.1 mm skin over 32000 mm²).
  if (sign < 0)
  {
    auto area = [](const TopoDS_Shape& x) {
      GProp_GProps g;
      BRepGProp::SurfaceProperties(x, g);
      return g.Mass();
    };
    double kept = area(solid);
    for (const TopoDS_Shape& f : removed)
      kept -= area(f);
    if (area(r) < kept * (1 - 1e-6))
    {
      if (std::getenv("NOSHAPE_SHELL_DEBUG"))
        std::fprintf(stderr, "slabs: result area %.9g under the kept faces' %.9g\n", area(r), kept);
      return false;
    }
  }
  out.result = r;
  out.history = hc.IsNull() ? shell_history(solid, r, {hb, hs}, {hu, hb, hs}, sources, removed) : shell_history(solid, r, {hb, hs}, {hu, hc, hb, hs}, sources, removed);
  return true;
}

// Whether an outward Shell's `result` has a notch in its walls: a point of an edge nearer the kept faces than the wall
// but not on them, away from the openings and off their surfaces, where a wall may end aslant.
bool leaves_a_notch(const TopoDS_Shape& part, const std::vector<TopoDS_Shape>& removed, const TopoDS_Shape& result, double t)
{
  struct Side
  {
    TopoDS_Face face;
    Bnd_Box     box;
  };
  std::vector<Side> kept, opened;
  for (TopExp_Explorer x(part, TopAbs_FACE); x.More(); x.Next())
  {
    Side s{TopoDS::Face(x.Current()), Bnd_Box()};
    BRepBndLib::Add(s.face, s.box);
    (std::any_of(removed.begin(), removed.end(), [&](const TopoDS_Shape& r) { return r.IsSame(s.face); }) ? opened : kept).push_back(s);
  }
  // How far `q` is from the nearest of `sides`, no further than `most`.
  const auto from = [](const gp_Pnt& q, const std::vector<Side>& sides, double most) {
    const TopoDS_Vertex v  = BRepBuilderAPI_MakeVertex(q).Vertex();
    const Bnd_Box       at(q, q);
    for (const Side& s : sides)
      if (at.Distance(s.box) < most)
        if (const BRepExtrema_DistShapeShape dd(v, s.face); dd.IsDone() && dd.NbSolution() > 0)
          most = std::min(most, dd.Value());
    return most;
  };
  const auto on_opening = [&](const gp_Pnt& q) {
    return std::any_of(opened.begin(), opened.end(), [&](const Side& s) {
      const BRepAdaptor_Surface on(s.face, false);
      if (on.GetType() == GeomAbs_Plane)
        return on.Plane().Distance(q) < 1e-3 * t;
      const GeomAPI_ProjectPointOnSurf pr(q, BRep_Tool::Surface(s.face));
      return pr.NbPoints() > 0 && pr.LowerDistance() < 1e-3 * t;
    });
  };
  ShapeIMap edges;
  TopExp::MapShapes(result, TopAbs_EDGE, edges);
  std::atomic<int> notches{0};
  OSD_Parallel::For(0, edges.Extent(), [&](int i) {
    const TopoDS_Edge& e = TopoDS::Edge(edges.FindKey(i + 1));
    if (notches > 0 || BRep_Tool::Degenerated(e))
      return;
    const BRepAdaptor_Curve c(e);
    for (const double k : {0.03, 0.25, 0.5, 0.75, 0.97})
    {
      const gp_Pnt q = c.Value(c.FirstParameter() + (c.LastParameter() - c.FirstParameter()) * k);
      const double d = from(q, kept, 0.9 * t);
      if (d > 0.02 * t && d < 0.9 * t && from(q, opened, 1.6 * t) >= 1.6 * t && !on_opening(q))
      {
        // (Measured again a hair beside it: OCCT finds a face further off than it is from a point in line with one of its edges.)
        const gp_Vec by(7e-4 * t, -5e-4 * t, 4e-4 * t);
        if (std::min(from(q.Translated(by), kept, d), from(q.Translated(-by), kept, d)) < 0.9 * d - 1e-3 * t)
          continue;
        if (++notches == 1 && std::getenv("NOSHAPE_SHELL_DEBUG"))
          std::fprintf(stderr, "slabs: a notch at (%.4f %.4f %.4f) mm, %.3f of the wall\n", q.X() * 1e3, q.Y() * 1e3, q.Z() * 1e3, d / t);
        return;
      }
    }
  });
  return notches > 0;
}

// How face `b` leaves face `a` at their edge `e` (as it runs in `a`): 1 falling away (an outer edge), -1 rising (an
// inner one), 0 tangent.
static int edge_turn(const TopoDS_Face& a, const TopoDS_Edge& e, const TopoDS_Face& b, double w)
{
  BRepAdaptor_Curve c(e);
  gp_Pnt            p;
  gp_Vec            along;
  c.D1(w, p, along);
  if (e.Orientation() == TopAbs_REVERSED)
    along.Reverse();
  const gp_Vec into = gp_Vec(normal_on_edge(a, e, w)).Crossed(along.Normalized());
  const double d    = into.Dot(gp_Vec(normal_on_edge(b, e, w)));
  return std::abs(d) < 1e-6 ? 0 : d < 0 ? 1 : -1;
}

// The faces round an edge or a vertex, each once.
static std::vector<TopoDS_Face> faces_round(const ShapeAncMap& m, const TopoDS_Shape& s)
{
  std::vector<TopoDS_Face> r;
  if (m.Contains(s))
    for (ShapeList::Iterator it(m.FindFromKey(s)); it.More(); it.Next())
      if (std::none_of(r.begin(), r.end(), [&](const TopoDS_Face& f) { return f.IsSame(it.Value()); }))
        r.push_back(TopoDS::Face(it.Value()));
  return r;
}

// Across a direction: behind lines (`c + m * dist`, `m` outward), some of them meeting in an arc about `c`.
struct WallProfile
{
  struct Line
  {
    gp_XY  c, m;
    double dist;
  };
  std::vector<Line>                   lines;
  std::vector<std::pair<size_t, size_t>> arcs; // pairs of `lines` about one centre
};

// The profile's prism along `ax`'s direction, `size` each way (null: the profile isn't a simple one).
static TopoDS_Shape profile_prism(const WallProfile& w, const gp_Ax3& ax, double size)
{
  std::vector<gp_XY> poly = {{-size, -size}, {size, -size}, {size, size}, {-size, size}};
  for (size_t k = 0; k < w.lines.size(); ++k)
  {
    // (A line there twice, a flat wall's and its round's end: once.)
    const WallProfile::Line& l = w.lines[k];
    if (std::any_of(w.lines.begin(), w.lines.begin() + (std::ptrdiff_t)k, [&](const WallProfile::Line& o) {
          return (l.m - o.m).Modulus() < 1e-6 && std::abs((l.c - o.c) * o.m + l.dist - o.dist) < 1e-9 * size;
        }))
      continue;
    std::vector<gp_XY> next;
    const auto         out = [&](const gp_XY& p) { return (p - l.c) * l.m - l.dist; };
    for (size_t i = 0; i < poly.size(); ++i)
    {
      const gp_XY &a = poly[i], &b = poly[(i + 1) % poly.size()];
      const double da = out(a), db = out(b);
      if (da <= 0)
        next.push_back(a);
      if ((da < 0) != (db < 0) && da != 0 && db != 0)
        next.push_back(a + (b - a) * (da / (da - db)));
    }
    poly.clear();
    for (const gp_XY& p : next)
      if (poly.empty() || (p - poly.back()).Modulus() > 1e-9 * size)
        poly.push_back(p);
    if (poly.size() > 1 && (poly.front() - poly.back()).Modulus() < 1e-9 * size)
      poly.pop_back();
    if (poly.size() < 3)
      return TopoDS_Shape();
  }
  const auto at = [&](const gp_XY& p) {
    return gp_Pnt(ax.Location().XYZ() + ax.XDirection().XYZ() * p.X() + ax.YDirection().XYZ() * p.Y() - ax.Direction().XYZ() * size);
  };
  std::vector<std::optional<std::pair<gp_XY, gp_XY>>> round(poly.size()); // a corner's arc: its ends
  std::vector<gp_XY>                                  mid(poly.size());
  for (const auto& [i, j] : w.arcs)
  {
    const WallProfile::Line &a = w.lines[i], &b = w.lines[j];
    const double             cross = a.m ^ b.m;
    if (std::abs(cross) < 1e-9)
      return TopoDS_Shape();
    const gp_XY q     = a.c + (a.m + b.m) * (a.dist / (1 + a.m * b.m));
    size_t      found = poly.size();
    for (size_t k = 0; k < poly.size(); ++k)
      if ((poly[k] - q).Modulus() < 1e-7 * size)
        found = k;
    if (found == poly.size())
      return TopoDS_Shape();
    const gp_XY pa = a.c + a.m * a.dist, pb = b.c + b.m * b.dist;
    const gp_XY before = poly[(found + poly.size() - 1) % poly.size()];
    const bool  a_first = std::abs((before - a.c) * a.m - a.dist) < std::abs((before - b.c) * b.m - b.dist);
    round[found]        = a_first ? std::make_pair(pa, pb) : std::make_pair(pb, pa);
    gp_XY m             = a.m + b.m;
    mid[found]          = a.c + m * (a.dist / m.Modulus());
  }
  BRepBuilderAPI_MakeWire wire;
  const size_t            n = poly.size();
  for (size_t k = 0; k < n; ++k)
  {
    const size_t l = (k + 1) % n;
    if (round[k])
    {
      const GC_MakeArcOfCircle arc(at(round[k]->first), at(mid[k]), at(round[k]->second));
      if (!arc.IsDone())
        return TopoDS_Shape();
      wire.Add(BRepBuilderAPI_MakeEdge(arc.Value()).Edge());
    }
    const gp_XY from = round[k] ? round[k]->second : poly[k], to = round[l] ? round[l]->first : poly[l];
    if ((to - from) * (poly[l] - poly[k]) < -1e-12 * size * size)
      return TopoDS_Shape();
    if ((to - from).Modulus() > 1e-9 * size)
      wire.Add(BRepBuilderAPI_MakeEdge(at(from), at(to)).Edge());
  }
  if (!wire.IsDone())
    return TopoDS_Shape();
  const BRepBuilderAPI_MakeFace face(wire.Wire(), true);
  return face.IsDone() ? BRepPrimAPI_MakePrism(face.Face(), gp_Vec(ax.Direction()) * (2 * size)).Shape() : TopoDS_Shape();
}

// A kept face's place in a profile across `ax`: behind its offset (false: not along that direction, or of another kind).
static bool add_to_profile(const TopoDS_Face& f, const gp_Ax3& ax, double t, WallProfile& w)
{
  const BRepAdaptor_Surface s(f);
  const gp_Vec              d(ax.Direction()), x(ax.XDirection()), y(ax.YDirection());
  const auto                flat = [&](const gp_Vec& v) { return gp_XY(v.Dot(x), v.Dot(y)); };
  if (s.GetType() == GeomAbs_Plane)
  {
    gp_Pnt p;
    gp_Dir n;
    if (!inner_point(f, p, n) || std::abs(d.Dot(gp_Vec(n))) > 1e-7)
      return false;
    w.lines.push_back({flat(gp_Vec(ax.Location(), p)), flat(gp_Vec(n)), t});
    return true;
  }
  if (s.GetType() != GeomAbs_Cylinder || std::abs(std::abs(d.Dot(gp_Vec(s.Cylinder().Axis().Direction()))) - 1) > 1e-10)
    return false;
  double u0, u1, v0, v1;
  BRepTools::UVBounds(f, u0, u1, v0, v1);
  if (u1 - u0 > 0.95 * M_PI)
    return false;
  const gp_Vec n0(normal_at_uv(f, u0, 0.5 * (v0 + v1))), n1(normal_at_uv(f, u1, 0.5 * (v0 + v1)));
  const gp_Pnt c = s.Cylinder().Axis().Location(), p = s.Value(u0, 0.5 * (v0 + v1));
  if (gp_Vec(c, p).Dot(n0) <= 0) // (a hollow one)
    return false;
  const double r = s.Cylinder().Radius() + t;
  w.arcs.emplace_back(w.lines.size(), w.lines.size() + 1);
  w.lines.push_back({flat(gp_Vec(ax.Location(), c)), flat(n0), r});
  w.lines.push_back({flat(gp_Vec(ax.Location(), c)), flat(n1), r});
  return true;
}

// What of a part's whole wall outwards (`t` thick) stands in front of its opened face `f`: a flat one, all that is in
// front of its plane, or a round, the turn it makes, on past its ends; less the walls of the faces that rise from it at
// an inner edge, which run on across it. Tangent faces' walls run on to where they leave `f`.
static TopoDS_Shape in_front_of_opening(const TopoDS_Shape& part, const TopoDS_Face& f, const ShapeAncMap& ef, const ShapeAncMap& vf, double t,
                                        const char*& why)
{
  const auto no = [&](const char* w) {
    why = w;
    return TopoDS_Shape();
  };
  const BRepAdaptor_Surface s(f);
  const bool                flat = s.GetType() == GeomAbs_Plane;
  if (!flat && s.GetType() != GeomAbs_Cylinder)
    return no("an opening neither flat nor a cylinder");
  struct Side
  {
    TopoDS_Edge   e;
    TopoDS_Face   m;
    int           turn;
    TopoDS_Vertex a, b;
    double        grown; // how far the wall beside it gets past it, over the wall
  };
  std::vector<Side> sides;
  double            grown = 0; // how far the walls beside it get past its edges, over the wall
  double u0 = 0, u1 = 0, v0 = 0, v1 = 0;
  BRepTools::UVBounds(f, u0, u1, v0, v1);
  const gp_Vec axis = flat ? gp_Vec(normal_at_uv(f, 0.5 * (u0 + u1), 0.5 * (v0 + v1))) : gp_Vec(s.Cylinder().Axis().Direction());
  bool         all_tangent = true;
  for (TopExp_Explorer x(f, TopAbs_EDGE); x.More(); x.Next())
  {
    const TopoDS_Edge e = TopoDS::Edge(x.Current());
    const std::vector<TopoDS_Face> fs = faces_round(ef, e);
    if (fs.size() != 2 || BRep_Tool::Degenerated(e))
      return no("an opening with a seam or a pole");
    Side                    side{e, fs[0].IsSame(f) ? fs[1] : fs[0], 0, {}, {}, 0};
    const BRepAdaptor_Curve c(e);
    int                     turns[3];
    for (int k = 0; k < 3; ++k)
    {
      const double w = c.FirstParameter() + (0.1 + 0.4 * k) * (c.LastParameter() - c.FirstParameter());
      turns[k]       = edge_turn(f, e, side.m, w);
      const double q = gp_Vec(normal_on_edge(side.m, e, w)).Dot(axis);
      if (flat && turns[k] != 0)
        side.grown = std::max(side.grown, (1 + 1.5 * std::max(0.0, -q)) / std::sqrt(std::max(1e-12, 1 - q * q)));
      if (!flat && turns[k] != 0 && k == 1)
        side.grown = std::max(side.grown, 2 / std::max(1e-6, std::abs(q)));
    }
    grown = std::max(grown, side.grown);
    if (turns[0] != turns[1] || turns[1] != turns[2])
      return no("an edge that turns both ways");
    side.turn = turns[0];
    TopExp::Vertices(e, side.a, side.b);
    const bool across = !flat && c.GetType() == GeomAbs_Circle && c.Circle().Axis().Direction().IsParallel(s.Cylinder().Axis().Direction(), 1e-9);
    if (!flat && side.turn == 0 && c.GetType() != GeomAbs_Line && !across)
      return no("a round that runs on into another");
    if (!flat && side.turn != 0 && c.GetType() == GeomAbs_Line)
      return no("a round with a sharp side");
    all_tangent = all_tangent && side.turn == 0;
    if (side.turn != 0 && grown > 8)
      return no("a face nearly in line with it");
    sides.push_back(side);
  }
  // (The corner of two of its sides gets further than either.)
  double corner = 1;
  if (flat)
    for (const Side& a : sides)
      for (const Side& b : sides)
        for (const TopoDS_Vertex* v : {&a.a, &a.b})
          if (!a.e.IsSame(b.e) && (v->IsSame(b.a) || v->IsSame(b.b)))
          {
            const auto away = [&](const TopoDS_Edge& e, const TopoDS_Vertex& at) {
              const BRepAdaptor_Curve c(e);
              const double            w = BRep_Tool::Parameter(at, e);
              gp_Pnt                  p;
              gp_Vec                  d;
              c.D1(w, p, d);
              return std::abs(w - c.FirstParameter()) < std::abs(w - c.LastParameter()) ? d.Normalized() : -d.Normalized();
            };
            const double half = 0.5 * away(a.e, *v).Angle(away(b.e, *v));
            corner            = std::max(corner, 1 / std::max(1e-6, std::sin(half)));
          }
  // (Straight sides that all turn one way, and no other face at its corners: each wall stays behind its own line.)
  const bool within_sides = flat && std::all_of(sides.begin(), sides.end(), [&](const Side& e) {
    const BRepAdaptor_Curve c(e.e);
    if (c.GetType() != GeomAbs_Line)
      return false;
    gp_Pnt p;
    gp_Vec along;
    c.D1(c.FirstParameter(), p, along);
    const gp_Vec out = (e.e.Orientation() == TopAbs_REVERSED ? -along : along).Normalized().Crossed(axis);
    for (const Side& o : sides)
      if (gp_Vec(p, BRep_Tool::Pnt(o.a)).Dot(out) > 1e-6 * t || gp_Vec(p, BRep_Tool::Pnt(o.b)).Dot(out) > 1e-6 * t)
        return false;
    for (const TopoDS_Vertex* v : {&e.a, &e.b})
      if (faces_round(vf, *v).size() > 3)
        return false;
    return true;
  });
  const double margin = (grown * (within_sides ? 1 : corner) + 0.5) * t;
  if (margin > 30 * t)
    return no("a corner too sharp");
  const double height = 1.25 * t;
  Bnd_Box      box;
  BRepBndLib::Add(f, box, false);
  const double size = 4 * (std::sqrt(box.SquareExtent()) + 2 * margin + height);

  // What stands in front.
  TopoDS_Shape                       front;
  std::function<bool(const gp_Pnt&)> within;
  const double                       eps = 1e-6 * t;
  if (flat && all_tangent)
  {
    front  = BRepPrimAPI_MakePrism(f, axis * height).Shape();
    within = [=](const gp_Pnt& p) {
      BRepClass3d_SolidClassifier in(front, p, eps);
      return in.State() == TopAbs_IN;
    };
  }
  else if (flat)
  {
    gp_Pnt p0;
    gp_Dir n;
    if (!inner_point(f, p0, n))
      return no("no point in it");
    const gp_Ax3 ax(p0, gp_Dir(axis), [&] {
      for (const Side& e : sides)
        if (const BRepAdaptor_Curve c(e.e); c.GetType() == GeomAbs_Line)
          return c.Line().Direction();
      return gp_Ax2(p0, gp_Dir(axis)).XDirection();
    }());
    const auto   flat_at = [&](const gp_Pnt& p) { return gp_XY(gp_Vec(p0, p).Dot(gp_Vec(ax.XDirection())), gp_Vec(p0, p).Dot(gp_Vec(ax.YDirection()))); };
    double       lo[2] = {1e100, 1e100}, hi[2] = {-1e100, -1e100};
    std::vector<gp_XY> rim;
    for (const Side& e : sides)
    {
      const BRepAdaptor_Curve c(e.e);
      for (int k = 0; k <= 16; ++k)
      {
        const gp_XY q = flat_at(c.Value(c.FirstParameter() + k / 16.0 * (c.LastParameter() - c.FirstParameter())));
        rim.push_back(q);
        for (int i = 0; i < 2; ++i)
          lo[i] = std::min(lo[i], q.Coord(i + 1)), hi[i] = std::max(hi[i], q.Coord(i + 1));
      }
    }
    WallProfile w;
    w.lines = {{{hi[0], 0}, {1, 0}, margin}, {{lo[0], 0}, {-1, 0}, margin}, {{0, hi[1]}, {0, 1}, margin}, {{0, lo[1]}, {0, -1}, margin}};
    if (within_sides)
      w.lines.clear();
    for (const Side& e : sides)
    {
      if (e.turn != 0 && !within_sides)
        continue;
      const BRepAdaptor_Curve c(e.e);
      if (c.GetType() != GeomAbs_Line)
        return no("a curved tangent edge among sharp ones");
      const double w0 = 0.5 * (c.FirstParameter() + c.LastParameter());
      gp_Pnt       p;
      gp_Vec       along;
      c.D1(w0, p, along);
      if (e.e.Orientation() == TopAbs_REVERSED)
        along.Reverse();
      const gp_Vec out = along.Normalized().Crossed(axis);
      const gp_XY  m(out.Dot(gp_Vec(ax.XDirection())), out.Dot(gp_Vec(ax.YDirection())));
      w.lines.push_back({flat_at(p), m, e.turn == 0 ? 0 : (e.grown + 0.1) * t});
      for (const gp_XY& q : rim)
        if ((q - flat_at(p)) * m > 1e-6 * t)
          return no("a tangent edge with the opening on both its sides");
    }
    TopoDS_Shape far_back = profile_prism(w, ax, size);
    if (far_back.IsNull())
      return no("no outline");
    // (Of the prism only what is in front: its face `size` behind moved up.)
    gp_Trsf up;
    up.SetTranslation(axis * size);
    TopoDS_Face base;
    for (TopExp_Explorer x(far_back, TopAbs_FACE); x.More(); x.Next())
    {
      gp_Pnt q;
      gp_Dir m;
      if (inner_point(TopoDS::Face(x.Current()), q, m) && gp_Vec(m).Dot(axis) < -0.5)
        base = TopoDS::Face(x.Current());
    }
    if (base.IsNull())
      return no("no outline");
    front  = BRepPrimAPI_MakePrism(BRepBuilderAPI_Transform(base, up, true).Shape(), axis * height).Shape();
    within = [=](const gp_Pnt& p) {
      const double h = gp_Vec(p0, p).Dot(axis);
      return h > eps && h < height && std::all_of(w.lines.begin(), w.lines.end(), [&](const WallProfile::Line& l) {
        return (flat_at(p) - l.c) * l.m < l.dist - eps;
      });
    };
  }
  else
  {
    const double r = s.Cylinder().Radius(), vm = 0.5 * (v0 + v1);
    const gp_Vec n0(normal_at_uv(f, u0, vm)), n1(normal_at_uv(f, u1, vm));
    const gp_Pnt c0 = s.Cylinder().Axis().Location();
    if (u1 - u0 > 0.95 * M_PI || gp_Vec(c0, s.Value(u0, vm)).Dot(n0) <= 0)
      return no("a hollow round or a tube");
    double lo = 1e100, hi = -1e100;
    for (TopExp_Explorer x(f, TopAbs_VERTEX); x.More(); x.Next())
    {
      const double h = gp_Vec(c0, BRep_Tool::Pnt(TopoDS::Vertex(x.Current()))).Dot(axis);
      lo = std::min(lo, h), hi = std::max(hi, h);
    }
    const double first = lo, last = hi;
    lo -= margin, hi += margin;
    for (const Side& e : sides)
    {
      const BRepAdaptor_Curve c(e.e);
      if (e.turn != 0 || c.GetType() != GeomAbs_Circle)
        continue;
      const double h = gp_Vec(c0, c.Circle().Location()).Dot(axis);
      if (std::abs(h - first) > 1e-6 * t && std::abs(h - last) > 1e-6 * t)
        return no("a round that ends at more than one place");
      (std::abs(h - first) <= 1e-6 * t ? lo : hi) = h;
    }
    const gp_Vec m  = (n0 + n1).Normalized();
    const double ro = r + height;
    const auto   at = [&](const gp_Vec& n, double q) { return c0.Translated(axis * lo + n * q); };
    BRepBuilderAPI_MakeWire wire;
    wire.Add(BRepBuilderAPI_MakeEdge(GC_MakeArcOfCircle(at(n0, r), at(m, r), at(n1, r)).Value()).Edge());
    wire.Add(BRepBuilderAPI_MakeEdge(at(n1, r), at(n1, ro)).Edge());
    wire.Add(BRepBuilderAPI_MakeEdge(GC_MakeArcOfCircle(at(n1, ro), at(m, ro), at(n0, ro)).Value()).Edge());
    wire.Add(BRepBuilderAPI_MakeEdge(at(n0, ro), at(n0, r)).Edge());
    if (!wire.IsDone())
      return no("no outline");
    front             = BRepPrimAPI_MakePrism(BRepBuilderAPI_MakeFace(wire.Wire(), true).Face(), axis * (hi - lo)).Shape();
    const double open = std::cos(0.5 * n0.Angle(n1));
    within            = [=](const gp_Pnt& p) {
      const double h = gp_Vec(c0, p).Dot(axis);
      const gp_Vec q = gp_Vec(c0, p) - axis * h;
      const double d = q.Magnitude();
      return h > lo + eps && h < hi - eps && d > r + eps && d < ro && q.Dot(m) > d * open + eps;
    };
  }

  // Less the walls that run on across it.
  const TopoDS_Shape all = front;
  ShapeList run_on;
  const auto same = [](const TopoDS_Face& a, const TopoDS_Face& b) { return a.IsSame(b); };
  for (size_t i = 0; i < sides.size(); ++i)
  {
    const Side& e = sides[i];
    if (e.turn != -1)
      continue;
    if (e.a.IsSame(e.b))
    {
      const BRepAdaptor_Surface ms(e.m);
      if (!flat || (ms.GetType() != GeomAbs_Cylinder && ms.GetType() != GeomAbs_Cone))
        return no("a post standing on it");
      const gp_Ax1 mid_line = ms.GetType() == GeomAbs_Cone ? ms.Cone().Axis() : ms.Cylinder().Axis();
      if (!mid_line.Direction().IsParallel(gp_Dir(axis), 1e-9))
        return no("a post standing on it");
      const gp_Pnt on = BRep_Tool::Pnt(e.a), mid = ElCLib::Value(ElCLib::Parameter(mid_line, on), mid_line);
      const gp_Vec n(normal_on_edge(e.m, e.e, BRepAdaptor_Curve(e.e).FirstParameter())), away = gp_Vec(mid, on).Normalized();
      if (n.Dot(away) < 1e-3)
        return no("a wall round it");
      const double slope = -n.Dot(axis) / n.Dot(away), r = mid.Distance(on) + t / n.Dot(away), h0 = -height, h1 = 2 * height;
      const gp_Ax2 foot(mid.Translated(axis * h0), gp_Dir(axis));
      if (std::min(r + slope * h0, r + slope * h1) < 1e-3 * t)
        return no("a post that comes to a point");
      run_on.Append(std::abs(slope) < 1e-9 ? BRepPrimAPI_MakeCylinder(foot, r, h1 - h0).Shape()
                                           : BRepPrimAPI_MakeCone(foot, r + slope * h0, r + slope * h1, h1 - h0).Shape());
      continue;
    }
    std::vector<TopoDS_Face> chain = {e.m};
    for (const TopoDS_Vertex* v : {&e.a, &e.b})
    {
      for (const Side& o : sides)
        if (!o.e.IsSame(e.e) && (o.a.IsSame(*v) || o.b.IsSame(*v)))
          for (TopExp_Explorer x(e.m, TopAbs_EDGE); o.turn == -1 && x.More(); x.Next())
          {
            const std::vector<TopoDS_Face> fs = faces_round(ef, x.Current());
            const BRepAdaptor_Curve        c(TopoDS::Edge(x.Current()));
            if (fs.size() == 2 && (same(fs[0], o.m) || same(fs[1], o.m)) &&
                edge_turn(e.m, TopoDS::Edge(x.Current()), o.m, 0.5 * (c.FirstParameter() + c.LastParameter())) != -1)
              return no("a post's corner standing on it");
          }
      for (const TopoDS_Face& k : faces_round(vf, *v))
      {
        if (same(k, f) || same(k, e.m) || std::any_of(sides.begin(), sides.end(), [&](const Side& o) { return same(o.m, k) && (o.a.IsSame(*v) || o.b.IsSame(*v)); }))
          continue;
        for (TopExp_Explorer x(e.m, TopAbs_EDGE); x.More(); x.Next())
        {
          const std::vector<TopoDS_Face> fs = faces_round(ef, x.Current());
          if (fs.size() != 2 || !(same(fs[0], k) || same(fs[1], k)))
            continue;
          const BRepAdaptor_Curve c(TopoDS::Edge(x.Current()));
          if (edge_turn(e.m, TopoDS::Edge(x.Current()), k, 0.5 * (c.FirstParameter() + c.LastParameter())) == -1)
            return no("an inner edge between two walls that run on");
          chain.push_back(k);
          break;
        }
      }
    }
    // (The direction they run in.)
    const BRepAdaptor_Surface ms(e.m);
    std::optional<gp_Dir>     dir;
    const gp_Vec              n(normal_on_edge(e.m, e.e, BRepAdaptor_Curve(e.e).FirstParameter()));
    if (ms.GetType() == GeomAbs_Cylinder)
      dir = ms.Cylinder().Axis().Direction();
    for (size_t k = 1; k < chain.size() && !dir; ++k)
    {
      const BRepAdaptor_Surface ks(chain[k]);
      gp_Pnt                    p;
      gp_Dir                    kn;
      if (ks.GetType() == GeomAbs_Cylinder)
        dir = ks.Cylinder().Axis().Direction();
      else if (ks.GetType() == GeomAbs_Plane && inner_point(chain[k], p, kn) && n.Crossed(gp_Vec(kn)).Magnitude() > 1e-6)
        dir = gp_Dir(n.Crossed(gp_Vec(kn)));
    }
    if (!dir)
    {
      const gp_Vec d = n.Crossed(flat ? axis : gp_Vec(normal_on_edge(f, e.e, BRepAdaptor_Curve(e.e).FirstParameter())));
      if (d.Magnitude() < 1e-6)
        return no("no direction for a wall that runs on");
      dir = gp_Dir(d);
    }
    const gp_Ax3 ax(BRep_Tool::Pnt(e.a), *dir);
    WallProfile  w;
    for (const TopoDS_Face& k : chain)
      if (!add_to_profile(k, ax, t, w))
        return no("a wall that runs on neither flat nor along one direction");
    const TopoDS_Shape prism = profile_prism(w, ax, size);
    if (prism.IsNull())
      return no("no outline of a wall that runs on");
    run_on.Append(prism);
  }
  if (!run_on.IsEmpty())
  {
    HHist        h;
    TopoDS_Shape rest;
    ShapeList    args;
    args.Append(front);
    if (!quick_boolean(1, args, run_on, false, rest, h) || rest.IsNull())
      return no("the walls that run on not cut out");
    front = rest;
    if (solid_count(front) == 0)
      return no("nothing in front of it");
  }

  // Nothing of it as near a kept face as its wall, but beside the opening.
  const auto beside = [&](const TopoDS_Face& k) {
    return std::any_of(sides.begin(), sides.end(), [&](const Side& e) { return e.turn >= 0 && e.m.IsSame(k); });
  };
  Bnd_Box fb;
  BRepBndLib::Add(front, fb, false);
  fb.Enlarge(t);
  for (TopExp_Explorer x(part, TopAbs_FACE); x.More(); x.Next())
  {
    const TopoDS_Face k = TopoDS::Face(x.Current());
    if (same(k, f) || beside(k))
      continue;
    Bnd_Box kb;
    BRepBndLib::Add(k, kb, false);
    if (fb.IsOut(kb))
      continue;
    // (Joined at an outer edge to one beside it: its wall ends there too, but for what of it is ahead of the opening.)
    bool joined = false, ahead = false;
    for (TopExp_Explorer y(k, TopAbs_EDGE); y.More(); y.Next())
    {
      const TopoDS_Edge              ke = TopoDS::Edge(y.Current());
      const std::vector<TopoDS_Face> fs = faces_round(ef, ke);
      const BRepAdaptor_Curve        c(ke);
      for (int i = 0; i <= 8; ++i)
        ahead = ahead || within(c.Value(c.FirstParameter() + i / 8.0 * (c.LastParameter() - c.FirstParameter())));
      if (fs.size() == 2)
        if (const TopoDS_Face& o = fs[0].IsSame(k) ? fs[1] : fs[0]; beside(o) && edge_turn(k, ke, o, 0.5 * (c.FirstParameter() + c.LastParameter())) != -1)
          joined = true;
    }
    TopoDS_Shape of = k;
    if (joined)
    {
      HHist     h;
      ShapeList args, tools;
      args.Append(k);
      tools.Append(all);
      if (ahead && (!quick_boolean(2, args, tools, false, of, h) || of.IsNull()))
        return no("a face ahead of it not cut out");
      if (!ahead || !TopExp_Explorer(of, TopAbs_FACE).More())
        continue;
    }
    BRepExtrema_DistShapeShape d(front, of);
    if (!d.IsDone() || d.Value() < t * (1 - 1e-4))
      return no("another face's wall in front of it");
  }
  return front;
}

// Outward walls as the part's whole wall (by_quadrics', no face removed) less what of it stands in front of the
// opened faces.
bool by_closed_wall(const TopoDS_Shape& solid, const std::vector<TopoDS_Shape>& removed, double t, Built& out)
{
  const bool dbg = std::getenv("NOSHAPE_SHELL_DEBUG") != nullptr;
  const auto no  = [&](const char* why) {
    if (dbg)
      std::fprintf(stderr, "closed wall: %s\n", why);
    return false;
  };
  if (removed.empty() || removed.size() > 8)
    return no("nothing opened, or much");
  ShapeAncMap ef, vf;
  TopExp::MapShapesAndAncestors(solid, TopAbs_EDGE, TopAbs_FACE, ef);
  TopExp::MapShapesAndAncestors(solid, TopAbs_VERTEX, TopAbs_FACE, vf);
  ShapeIMap touched;
  for (const TopoDS_Shape& f : removed)
  {
    ShapeIMap own;
    TopExp::MapShapes(f, TopAbs_VERTEX, own);
    for (int i = 1; i <= own.Extent(); ++i)
      if (touched.Contains(own(i)))
        return no("opened faces that touch");
    for (int i = 1; i <= own.Extent(); ++i)
      touched.Add(own(i));
  }
  try
  {
    ShapeList tools;
    for (const TopoDS_Shape& f : removed)
    {
      const char*        why  = "";
      const TopoDS_Shape tool = in_front_of_opening(solid, TopoDS::Face(f), ef, vf, t, why);
      if (tool.IsNull())
        return no(why);
      tools.Append(tool);
    }
    struct Outward
    {
      Outward() { t_closed_outward = true; }
      ~Outward() { t_closed_outward = false; }
    };
    Built whole;
    bool  ok = false;
    {
      const Outward set;
      ok = by_quadrics(solid, {}, t, 1, whole);
    }
    if (!ok || whole.result.IsNull() || whole.history.IsNull())
      return no("no whole wall");
    HHist        cut;
    TopoDS_Shape wall;
    ShapeList    args;
    args.Append(whole.result);
    if (!quick_boolean(1, args, tools, false, wall, cut) || wall.IsNull())
      return no("the opening not cut");
    wall = single_solid(wall);
    if (wall.IsNull() || !valid_solid(wall))
      return no("not one sound solid");
    SourceMap sources;
    ShapeIMap known;
    const auto note = [&](const TopoDS_Shape& from) {
      const ShapeList now = images_of(cut, from);
      for (ShapeList::Iterator it(now); it.More(); it.Next())
        known.Add(it.Value());
      return !now.IsEmpty();
    };
    ShapeIMap rm;
    for (const TopoDS_Shape& f : removed)
      rm.Add(f);
    for (TopExp_Explorer x(solid, TopAbs_FACE); x.More(); x.Next())
    {
      note(x.Current());
      const ShapeList walls = whole.history->Generated(x.Current());
      for (ShapeList::Iterator it(walls); it.More(); it.Next())
      {
        if (it.Value().ShapeType() != TopAbs_FACE)
          continue;
        const ShapeList now = images_of(cut, it.Value());
        for (ShapeList::Iterator jt(now); jt.More(); jt.Next())
        {
          known.Add(jt.Value());
          sources.Bind(jt.Value(), Source{x.Current(), (uint8_t)REL_GENERATED});
          if (rm.Contains(x.Current()))
          {
            ShapeIMap left;
            TopExp::MapShapes(wall, TopAbs_FACE, left);
            if (left.Contains(jt.Value()))
              return no("an opened face still walled");
          }
        }
      }
    }
    // (The rims: the opened face they lie at.)
    for (TopExp_Explorer x(wall, TopAbs_FACE); x.More(); x.Next())
    {
      if (known.Contains(x.Current()))
        continue;
      size_t best = 0;
      double near_by = 1e100;
      for (size_t i = 0; i < removed.size() && removed.size() > 1; ++i)
      {
        const BRepExtrema_DistShapeShape d(x.Current(), removed[i]);
        if (d.IsDone() && d.Value() < near_by)
          near_by = d.Value(), best = i;
      }
      sources.Bind(x.Current(), Source{removed[best], (uint8_t)REL_MODIFIED});
    }
    // (Its faces the tool cut along a wall that runs on, in one again.)
    std::vector<HHist> chain = {whole.history, cut}, after;
    HHist              merged;
    if (const TopoDS_Shape u = single_solid(unify_shape(wall, merged));
        !u.IsNull() && !merged.IsNull() && valid_solid(u) && std::abs(volume_of(u) - volume_of(wall)) < 1e-7 * volume_of(wall))
    {
      wall = u;
      chain.push_back(merged);
      after.push_back(merged);
    }
    out.result  = wall;
    out.history = shell_history(solid, wall, chain, after, sources, removed);
    return true;
  }
  catch (const Standard_Failure& e)
  {
    return no(e.GetMessageString());
  }
}

// OCCT's Booleans mishandle a slab lying on its own free-form face (1b21da33: its B-spline cap's slab, the common of
// the slabs' union with the part failing): inward, there, the slabs OCCT's simple offset thickens are built again from
// outside their faces. Only then: where a kept face meets the free-form one at a concave edge, that slab's outer part
// reaches into the part and changes the wall (2286404a: a B-spline sliver where live has a plane). That retry under a
// work bound, refused past it the same way on any machine at any load (not by the CPU budget alone: a busy x86 host
// ran out of it where the Mac did not); the plain attempt without one, since a bound runs OCCT's pair intersections
// serially (every slab Shell up to 2x slower on the Mac: cli-draft-segv's Shell 7).
bool by_slabs_retried(const TopoDS_Shape& solid, const std::vector<TopoDS_Shape>& removed, double t, double sign, Built& out)
{
  const auto attempt = [&](bool overshoot) {
    t_simple_slabs   = 0;
    t_slab_free_form = false;
    t_slab_fused     = false;
    t_slab_overshoot = overshoot;
    bool ok          = false;
    try
    {
      ok = by_slabs(solid, removed, t, sign, out);
    }
    catch (...)
    {
      t_slab_overshoot = false;
      throw;
    }
    t_slab_overshoot = false;
    return ok;
  };
  t_last_slab_work = 0;
  if (attempt(false))
    return sign < 0 || !leaves_a_notch(solid, removed, out.result, t);
  if (!(sign < 0 && t_slab_free_form && t_slab_fused))
    return false;
  const bool       dbg = std::getenv("NOSHAPE_SHELL_DEBUG") != nullptr;
  const ScopedWork work(SLAB_WORK);
  if (dbg)
    std::fprintf(stderr, "slabs: again, %d slabs from outside their faces\n", t_simple_slabs);
  const bool ok    = attempt(true);
  t_last_slab_work = work.w.used;
  if (dbg)
  {
    const Deadline* const dl = t_deadline;
    std::fprintf(stderr, "slabs: work %llu steps%s, budget left %.1f s\n", (unsigned long long)work.w.used, work.w.hit ? " (spent)" : "", dl == nullptr ? -1.0 : dl->at - deadline_now(*dl));
  }
  return ok && !work.w.hit;
}

void compare_with_slabs(const TopoDS_Shape& solid, const std::vector<TopoDS_Shape>& removed, double t, double sign, const Built& mine)
{
  Built slabs;
  if (!by_slabs(solid, removed, t, sign, slabs))
  {
    std::fprintf(stderr, "shell-compare: slabs failed, ours built\n");
    return;
  }
  auto counts = [](const TopoDS_Shape& s) {
    int n[3] = {0, 0, 0};
    const TopAbs_ShapeEnum k[3] = {TopAbs_FACE, TopAbs_EDGE, TopAbs_VERTEX};
    for (int i = 0; i < 3; ++i)
    {
      ShapeIMap m;
      TopExp::MapShapes(s, k[i], m);
      n[i] = m.Extent();
    }
    return std::array<int, 3>{n[0], n[1], n[2]};
  };
  auto sig = [&](const Built& b) {
    std::vector<std::string> v;
    ShapeIMap in;
    TopExp::MapShapes(solid, TopAbs_FACE, in);
    for (int i = 1; i <= in.Extent(); ++i)
    {
      const TopoDS_Shape& f = in(i);
      auto one = [&](const char* rel, const ShapeList& l) {
        for (ShapeList::Iterator it(l); it.More(); it.Next())
        {
          GProp_GProps g;
          BRepGProp::SurfaceProperties(it.Value(), g);
          const gp_Pnt c = g.CentreOfMass();
          char buf[200];
          // (Rounded at 1e-12 of the part: 6.5e-34 against 0.)
          auto r = [&](double x) { return std::abs(x) < 1e-12 ? 0.0 : x; };
          std::snprintf(buf, sizeof buf, "f%d %s a%.6e c(%.6e %.6e %.6e)", i, rel, g.Mass(), r(c.X()), r(c.Y()), r(c.Z()));
          v.push_back(buf);
        }
      };
      if (b.history->IsRemoved(f))
        v.push_back("f" + std::to_string(i) + " removed");
      one("mod", b.history->Modified(f));
      one("gen", b.history->Generated(f));
      bool same = false;
      for (TopExp_Explorer x(b.result, TopAbs_FACE); x.More() && !same; x.Next())
        same = x.Current().IsSame(f);
      if (same)
      {
        ShapeList self;
        self.Append(f);
        one("mod", self);
      }
    }
    // (A face listed twice among one face's images is one image.)
    std::sort(v.begin(), v.end());
    v.erase(std::unique(v.begin(), v.end()), v.end());
    return v;
  };
  if (const char* dir = std::getenv("NOSHAPE_SHELL_DUMP"))
  {
    BRepTools::Write(mine.result, (std::string(dir) + "/compare-ours.brep").c_str());
    BRepTools::Write(slabs.result, (std::string(dir) + "/compare-slabs.brep").c_str());
  }
  const double va = volume_of(mine.result), vb = volume_of(slabs.result);
  const auto   ca = counts(mine.result), cb = counts(slabs.result);
  auto         sa = sig(mine), sb = sig(slabs);
  const bool vol_ok = std::abs(va - vb) <= 1e-9 * std::abs(vb);
  std::fprintf(stderr, "shell-compare: %s volume %.17g / %.17g counts %d %d %d / %d %d %d history %s\n", vol_ok && ca == cb ? "same" : "DIFFERENT", va, vb, ca[0], ca[1], ca[2], cb[0], cb[1], cb[2], sa == sb ? "same" : "differs");
  if (sa != sb && std::getenv("NOSHAPE_SHELL_COMPARE_HISTORY"))
  {
    for (const std::string& x : sa)
      std::fprintf(stderr, "  planes %s\n", x.c_str());
    for (const std::string& x : sb)
      std::fprintf(stderr, "  slabs  %s\n", x.c_str());
  }
}

// A hollow (no face removed) inward past the part's half (live 1765: a 40 mm cube hollowed 25 mm leaves 63000 mm³,
// a 10 mm void): Parasolid offsets every face and the offset body comes back turned inside out, every edge reversed;
// that inverted polytope is taken out as a void. Planar parts with every vertex of three faces, the inversion complete
// (every offset edge reversed); else not this case.
bool by_inversion(const TopoDS_Shape& solid, double t, Built& out)
{
  ShapeIMap faces, verts, edges;
  TopExp::MapShapes(solid, TopAbs_FACE, faces);
  TopExp::MapShapes(solid, TopAbs_VERTEX, verts);
  TopExp::MapShapes(solid, TopAbs_EDGE, edges);
  std::vector<gp_Pln> off(faces.Extent() + 1);
  for (int i = 1; i <= faces.Extent(); ++i)
  {
    const TopoDS_Face& f = TopoDS::Face(faces(i));
    BRepAdaptor_Surface s(f);
    if (s.GetType() != GeomAbs_Plane)
      return false;
    int wires = 0;
    for (TopoDS_Iterator w(f); w.More(); w.Next())
      ++wires;
    if (wires != 1)
      return false;
    gp_Pln pl = s.Plane();
    gp_Dir n  = pl.Axis().Direction();
    if (f.Orientation() == TopAbs_REVERSED)
      n.Reverse();
    off[(size_t)i] = gp_Pln(pl.Location().Translated(gp_Vec(n) * -t), n);
  }
  ShapeAncMap vf;
  TopExp::MapShapesAndUniqueAncestors(solid, TopAbs_VERTEX, TopAbs_FACE, vf);
  std::vector<gp_Pnt> p(verts.Extent() + 1);
  for (int i = 1; i <= verts.Extent(); ++i)
  {
    const ShapeList& fl = vf.FindFromKey(verts(i));
    if (fl.Extent() != 3)
      return false;
    gp_Mat m;
    gp_XYZ rhs;
    int    r = 1;
    for (ShapeList::Iterator it(fl); it.More(); it.Next(), ++r)
    {
      const gp_Pln& q = off[(size_t)faces.FindIndex(it.Value())];
      const gp_XYZ  n = q.Axis().Direction().XYZ();
      m.SetRow(r, n);
      rhs.SetCoord(r, n.Dot(q.Location().XYZ()));
    }
    if (std::abs(m.Determinant()) < 1e-12)
      return false;
    p[(size_t)i] = gp_Pnt(m.Inverted() * rhs);
  }
  for (int i = 1; i <= edges.Extent(); ++i)
  {
    TopoDS_Vertex a, b;
    TopExp::Vertices(TopoDS::Edge(edges(i)), a, b);
    const gp_Vec d0(BRep_Tool::Pnt(a), BRep_Tool::Pnt(b)), d1(p[(size_t)verts.FindIndex(a)], p[(size_t)verts.FindIndex(b)]);
    if (!(d0.Dot(d1) < 0) || d1.Magnitude() < 1e-9)
      return false;
  }
  // The inverted polytope: each face's polygon on its offset plane, sewn.
  BRepBuilderAPI_Sewing sew(1e-7);
  for (int i = 1; i <= faces.Extent(); ++i)
  {
    BRepBuilderAPI_MakePolygon poly;
    for (BRepTools_WireExplorer w(BRepTools::OuterWire(TopoDS::Face(faces(i))), TopoDS::Face(faces(i))); w.More(); w.Next())
      poly.Add(p[(size_t)verts.FindIndex(w.CurrentVertex())]);
    poly.Close();
    if (!poly.IsDone())
      return false;
    BRepBuilderAPI_MakeFace mf(off[(size_t)i], poly.Wire(), true);
    if (!mf.IsDone())
      return false;
    sew.Add(mf.Face());
  }
  sew.Perform();
  TopoDS_Shell sh;
  for (TopExp_Explorer x(sew.SewedShape(), TopAbs_SHELL); x.More(); x.Next())
    sh = TopoDS::Shell(x.Current());
  if (sh.IsNull() || !BRep_Tool::IsClosed(sh))
    return false;
  TopoDS_Solid inv = BRepBuilderAPI_MakeSolid(sh).Solid();
  BRepLib::OrientClosedSolid(inv);
  if (!BRepCheck_Analyzer(inv).IsValid() || !(volume_of(inv) > 0))
    return false;
  BRepAlgoAPI_Cut cut(solid, inv);
  if (!cut.IsDone() || cut.HasErrors())
    return false;
  const TopoDS_Shape r = cut.Shape();
  if (std::abs(volume_of(r) - (volume_of(solid) - volume_of(inv))) > 1e-9 * volume_of(solid) || !BRepCheck_Analyzer(r).IsValid())
    return false;
  out.result  = r;
  out.history = cut.History();
  return true;
}

// Faces on one plane meeting only at vertices where their loops touch (an import's pieces of one face whose outer loop
// touches a hole's at a point: 34128ac8's 2.855 mm2 strip, two faces in live's and core's import): the walls built on
// the face they were, its touching loops apart (the outer one on a vertex of its own there), and the pieces put back on
// the result (pinches_back). `faces`: each face changed for the walls, and what it was (the pieces, a compound).
struct Pinches
{
  std::vector<std::pair<TopoDS_Shape, TopoDS_Shape>> faces;
};

static TopoDS_Shape joined_pinches(const TopoDS_Shape& s, const std::vector<TopoDS_Shape>& removed, HHist& hist, Pinches& out)
{
  ShapeAncMap v2f, e2f;
  TopExp::MapShapesAndUniqueAncestors(s, TopAbs_VERTEX, TopAbs_FACE, v2f);
  TopExp::MapShapesAndUniqueAncestors(s, TopAbs_EDGE, TopAbs_FACE, e2f);
  ShapeIMap faces;
  TopExp::MapShapes(s, TopAbs_FACE, faces);
  std::vector<int> up((size_t)faces.Extent() + 1);
  for (size_t i = 0; i < up.size(); ++i)
    up[i] = (int)i;
  auto root = [&](int i) {
    while (up[(size_t)i] != i)
      i = up[(size_t)i] = up[(size_t)up[(size_t)i]];
    return i;
  };
  auto plane_of = [&](const TopoDS_Shape& f, gp_Pln& pl) {
    BRepAdaptor_Surface a(TopoDS::Face(f), false);
    if (a.GetType() != GeomAbs_Plane)
      return false;
    pl = a.Plane();
    return true;
  };
  auto ends = [](const TopoDS_Shape& e, TopoDS_Vertex& a, TopoDS_Vertex& b) { TopExp::Vertices(TopoDS::Edge(e.Oriented(TopAbs_FORWARD)), a, b); };
  auto edges_at = [&](const TopoDS_Shape& f, const TopoDS_Shape& v) {
    std::vector<TopoDS_Shape> r;
    for (TopExp_Explorer x(f, TopAbs_EDGE); x.More(); x.Next())
    {
      TopoDS_Vertex a, b;
      ends(x.Current(), a, b);
      if ((a.IsSame(v) || b.IsSame(v)) && std::none_of(r.begin(), r.end(), [&](const TopoDS_Shape& y) { return y.IsSame(x.Current()); }))
        r.push_back(x.Current());
    }
    return r;
  };
  auto across = [&](const TopoDS_Shape& e, const TopoDS_Shape& f) {
    for (ShapeList::Iterator it(e2f.FindFromKey(e)); it.More(); it.Next())
      if (!it.Value().IsSame(f))
        return it.Value();
    return TopoDS_Shape();
  };
  auto seam_at = [&](const TopoDS_Shape& f, const TopoDS_Shape& v) {
    for (const TopoDS_Shape& e : edges_at(f, v))
      if (BRep_Tool::IsClosed(TopoDS::Edge(e), TopoDS::Face(f)))
        return true;
    return false;
  };
  auto is_removed = [&](const TopoDS_Shape& f) { return std::any_of(removed.begin(), removed.end(), [&](const TopoDS_Shape& r) { return r.IsSame(f); }); };
  // Each pinch: its vertex, and the two edges (one of each face) that go to a vertex of their own.
  struct Pinch
  {
    TopoDS_Shape v, a, b;
  };
  std::vector<Pinch> pinches;
  for (int iv = 1; iv <= v2f.Extent(); ++iv)
  {
    const TopoDS_Shape&       V = v2f.FindKey(iv);
    std::vector<TopoDS_Shape> planes;
    for (ShapeList::Iterator it(v2f(iv)); it.More(); it.Next())
    {
      gp_Pln pl;
      if (plane_of(it.Value(), pl) && !is_removed(it.Value()))
        planes.push_back(it.Value());
    }
    for (size_t i = 0; i < planes.size(); ++i)
      for (size_t j = i + 1; j < planes.size(); ++j)
      {
        const TopoDS_Shape &fa = planes[i], &fb = planes[j];
        gp_Pln              pa, pb;
        plane_of(fa, pa);
        plane_of(fb, pb);
        const double tol = std::max({BRep_Tool::Tolerance(TopoDS::Face(fa)), BRep_Tool::Tolerance(TopoDS::Face(fb)), 1e-7});
        if (fa.Orientation() != fb.Orientation() || pa.Axis().Direction().Dot(pb.Axis().Direction()) < 1 - 1e-12 || pa.Distance(pb.Location()) > tol)
          continue;
        const std::vector<TopoDS_Shape> ea = edges_at(fa, V), eb = edges_at(fb, V);
        if (ea.size() != 2 || eb.size() != 2)
          continue;
        bool shared = false;
        for (TopExp_Explorer x(fa, TopAbs_EDGE); x.More() && !shared; x.Next())
          for (TopExp_Explorer y(fb, TopAbs_EDGE); y.More() && !shared; y.Next())
            shared = x.Current().IsSame(y.Current());
        if (shared)
          continue;
        // (The loops' touch: each neighbour there has an edge with both faces.)
        TopoDS_Shape na[2] = {across(ea[0], fa), across(ea[1], fa)}, nb[2] = {across(eb[0], fb), across(eb[1], fb)};
        if (na[0].IsNull() || na[1].IsNull() || nb[0].IsNull() || nb[1].IsNull() || na[0].IsSame(na[1]))
          continue;
        const int m = nb[0].IsSame(na[0]) && nb[1].IsSame(na[1]) ? 0 : nb[0].IsSame(na[1]) && nb[1].IsSame(na[0]) ? 1 : -1;
        if (m < 0)
          continue;
        // (The vertex stays with a neighbour's seam there: a hole's.)
        const int k = seam_at(na[0], V) ? 1 : 0;
        pinches.push_back({V, ea[(size_t)k], eb[(size_t)(m == 0 ? k : 1 - k)]});
        up[(size_t)root(faces.FindIndex(fb))] = root(faces.FindIndex(fa));
      }
  }
  if (pinches.empty())
    return s;
  // The edges on the new vertices.
  occ::handle<BRepTools_ReShape>                     rs = new BRepTools_ReShape;
  BRep_Builder                                       bb;
  std::vector<std::pair<TopoDS_Shape, TopoDS_Edge>>  moved;
  std::vector<std::array<TopoDS_Vertex, 2>>          to;
  std::vector<TopoDS_Vertex>                         v1s;
  for (const Pinch& p : pinches)
  {
    TopoDS_Vertex v1;
    bb.MakeVertex(v1, BRep_Tool::Pnt(TopoDS::Vertex(p.v)), BRep_Tool::Tolerance(TopoDS::Vertex(p.v)));
    v1s.push_back(v1);
    for (const TopoDS_Shape& e : {p.a, p.b})
    {
      auto it = std::find_if(moved.begin(), moved.end(), [&](const auto& m) { return m.first.IsSame(e); });
      if (it == moved.end())
      {
        moved.push_back({e, TopoDS_Edge()});
        to.push_back({TopoDS_Vertex(), TopoDS_Vertex()});
        it = moved.end() - 1;
      }
      TopoDS_Vertex a, b;
      ends(e, a, b);
      if (a.IsSame(b))
        return s;
      to[(size_t)(it - moved.begin())][a.IsSame(p.v) ? 0 : 1] = v1;
    }
  }
  ShapeBuild_Edge sbe;
  for (size_t i = 0; i < moved.size(); ++i)
  {
    moved[i].second = sbe.CopyReplaceVertices(TopoDS::Edge(moved[i].first.Oriented(TopAbs_FORWARD)), to[i][0], to[i][1]);
    rs->Replace(moved[i].first.Oriented(TopAbs_FORWARD), moved[i].second);
  }
  auto now = [&](const TopoDS_Shape& e) {
    for (const auto& m : moved)
      if (m.first.IsSame(e))
        return TopoDS_Shape(m.second.Oriented(e.Orientation()));
    return e;
  };
  // Each group's face: its pieces' edges, as each runs on the plane, in loops.
  std::vector<char> joined((size_t)faces.Extent() + 1, 0);
  for (int g = 1; g <= faces.Extent(); ++g)
  {
    if (root(g) != g)
      continue;
    std::vector<int> members;
    for (int i = 1; i <= faces.Extent(); ++i)
      if (root(i) == g)
        members.push_back(i);
    if (members.size() < 2)
      continue;
    const TopoDS_Face&               fa = TopoDS::Face(faces(members[0]));
    TopLoc_Location                  loc;
    const occ::handle<Geom_Surface>& S = BRep_Tool::Surface(fa, loc);
    std::vector<TopoDS_Shape>        es;
    for (const int i : members)
      for (TopExp_Explorer x(faces(i).Oriented(TopAbs_FORWARD), TopAbs_EDGE); x.More(); x.Next())
        es.push_back(now(x.Current()));
    std::vector<char> used(es.size(), 0);
    TopoDS_Face       F;
    bb.MakeFace(F, S, loc, BRep_Tool::Tolerance(fa));
    for (size_t i0 = 0; i0 < es.size(); ++i0)
    {
      if (used[i0])
        continue;
      TopoDS_Wire w;
      bb.MakeWire(w);
      size_t                i = i0;
      const TopoDS_Vertex   start = TopExp::FirstVertex(TopoDS::Edge(es[i0]), true);
      for (size_t n = 0; n <= es.size(); ++n)
      {
        used[i] = 1;
        bb.Add(w, es[i]);
        const TopoDS_Vertex end = TopExp::LastVertex(TopoDS::Edge(es[i]), true);
        if (end.IsSame(start))
          break;
        size_t next = es.size(), count = 0;
        for (size_t j = 0; j < es.size(); ++j)
          if (TopExp::FirstVertex(TopoDS::Edge(es[j]), true).IsSame(end))
            next = used[j] ? next : j, ++count;
        if (count != 1 || next == es.size())
          return s;
        i = next;
      }
      if (!TopExp::LastVertex(TopoDS::Edge(es[i]), true).IsSame(start))
        return s;
      w.Closed(true);
      bb.Add(F, w);
    }
    F.Orientation(fa.Orientation());
    for (const int i : members)
    {
      TopLoc_Location li;
      if (BRep_Tool::Surface(TopoDS::Face(faces(i)), li) == S && li == loc)
        continue;
      for (TopExp_Explorer x(faces(i), TopAbs_EDGE); x.More(); x.Next())
        BRepLib::BuildPCurveForEdgeOnPlane(TopoDS::Edge(now(x.Current())), F);
    }
    TopoDS_Compound pieces;
    bb.MakeCompound(pieces);
    for (const int i : members)
    {
      bb.Add(pieces, faces(i));
      joined[(size_t)i] = 1;
      if (i == members[0])
        rs->Replace(faces(i), F);
      else
        rs->Remove(faces(i));
    }
    out.faces.push_back({F, pieces});
  }
  const TopoDS_Shape r0 = rs->Apply(s);
  if (r0.IsNull())
  {
    out.faces.clear();
    return s;
  }
  // (The edges on a new vertex one again, as before the import split them there: only those vertices go.)
  ShapeUpgrade_UnifySameDomain usd(r0, true, false, true);
  for (TopExp_Explorer x(r0, TopAbs_VERTEX); x.More(); x.Next())
    if (std::none_of(v1s.begin(), v1s.end(), [&](const TopoDS_Vertex& v) { return v.IsSame(x.Current()); }))
      usd.KeepShape(x.Current());
  usd.Build();
  const TopoDS_Shape r = usd.Shape();
  if (r.IsNull() || !valid_solid(r))
  {
    out.faces.clear();
    return s;
  }
  hist = rs->History();
  hist->Merge(usd.History());
  std::vector<std::pair<TopoDS_Shape, TopoDS_Shape>> pieces_of = std::move(out.faces);
  out.faces.clear();
  for (int i = 1; i <= faces.Extent(); ++i)
  {
    const TopoDS_Shape& f = faces(i);
    if (hist->IsRemoved(f) || hist->Modified(f).IsEmpty())
      continue;
    const TopoDS_Shape now = hist->Modified(f).First();
    if (!joined[(size_t)i])
    {
      out.faces.push_back({now, f});
      continue;
    }
    for (const auto& [F, pieces] : pieces_of)
      if (rs->Value(f).IsSame(F))
        out.faces.push_back({now, pieces});
  }
  if (std::getenv("NOSHAPE_SHELL_DEBUG"))
    std::fprintf(stderr, "shell: %zu pinches: their faces joined for the walls\n", pinches.size());
  return r;
}

// The result with the pinches' pieces back (each face changed for the walls, where it is in the result as it was); the
// result itself where one isn't, or the pieces would leave it invalid.
static TopoDS_Shape pinches_back(const TopoDS_Shape& r, const Pinches& p)
{
  if (p.faces.empty() || r.IsNull())
    return r;
  ShapeIMap rf;
  TopExp::MapShapes(r, TopAbs_FACE, rf);
  occ::handle<BRepTools_ReShape> rs = new BRepTools_ReShape;
  for (const auto& [now, was] : p.faces)
  {
    if (!rf.Contains(now))
      return r;
    rs->Replace(now, was);
  }
  const TopoDS_Shape out = rs->Apply(r);
  if (out.IsNull() || !valid_solid(out))
    return r;
  return out;
}

// Where walls' offsets touch exactly, the cavity pieces the touch lines cut off a bigger one stay solid (live, lead
// 12-21: USER-FLOW-1's block at 2.5 mm, its corner beyond the Ø10 hole's offset solid, 20 faces).
void fill_touch_pockets(const TopoDS_Shape& solid, Built& b)
{
  const bool dbg = std::getenv("NOSHAPE_SHELL_DEBUG") != nullptr;
  BRepAlgoAPI_Cut cut;
  // (Of a copy: what the walls share with the solid leaves the wall itself among the pieces.)
  build_stoppable(cut, solid, BRepBuilderAPI_Copy(b.result).Shape());
  if (cut.HasErrors() || !cut.IsDone())
    return;
  std::vector<std::pair<double, TopoDS_Shape>> pieces;
  double                                       left = volume_of(solid) - volume_of(b.result);
  for (TopExp_Explorer x(cut.Shape(), TopAbs_SOLID); x.More(); x.Next())
    pieces.emplace_back(volume_of(x.Current()), x.Current()), left -= pieces.back().first;
  if (dbg)
    std::fprintf(stderr, "shell: touch: %d cavity pieces\n", (int)pieces.size());
  if (pieces.size() < 2 || std::abs(left) > 1e-6 * volume_of(solid))
    return;
  std::sort(pieces.begin(), pieces.end(), [](const auto& a, const auto& c) { return a.first > c.first; });
  ShapeIMap big_edges;
  TopExp::MapShapes(pieces[0].second, TopAbs_EDGE, big_edges);
  ShapeList tools;
  double    filled = 0;
  for (size_t i = 1; i < pieces.size(); ++i)
  {
    bool touches = false;
    for (TopExp_Explorer e(pieces[i].second, TopAbs_EDGE); e.More() && !touches; e.Next())
      touches = big_edges.Contains(e.Current());
    if (dbg)
      std::fprintf(stderr, "shell: touch: piece %.9g mm3, touches the cavity %d\n", pieces[i].first, (int)touches);
    if (!touches)
      continue;
    tools.Append(pieces[i].second);
    filled += pieces[i].first;
  }
  if (tools.IsEmpty())
    return;
  ShapeList args;
  args.Append(b.result);
  BRepAlgoAPI_Fuse fu;
  fu.SetArguments(args);
  fu.SetTools(tools);
  fu.Build(new_cancel_indicator()->Start());
  if (fu.HasErrors() || !fu.IsDone())
    return;
  HHist              uh;
  const TopoDS_Shape r  = single_solid(unify_shape(fu.Shape(), uh));
  const double       v0 = volume_of(b.result) + filled;
  if (!valid_solid(r) || std::abs(volume_of(r) - v0) > 1e-9 * std::abs(v0))
    return;
  HHist h = fu.History();
  if (!uh.IsNull())
    h->Merge(uh);
  if (b.history.IsNull())
    b.history = h;
  else
    b.history->Merge(h);
  b.result = r;
}

// A shape's tolerances as they are now: OCCT widens its arguments' in place (a sleeve's corner to 0.94 mm by a way that
// then failed, and our Boolean took the wall's corner for the same one).
struct Tolerances
{
  std::vector<std::pair<TopoDS_Shape, double>> were;

  void note(const TopoDS_Shape& s)
  {
    if (s.IsNull())
      return;
    ShapeIMap parts;
    for (const TopAbs_ShapeEnum k : {TopAbs_VERTEX, TopAbs_EDGE, TopAbs_FACE})
      TopExp::MapShapes(s, k, parts);
    for (int i = 1; i <= parts.Extent(); ++i)
      were.emplace_back(parts(i), of(parts(i)));
  }

  static double of(const TopoDS_Shape& x)
  {
    return x.ShapeType() == TopAbs_VERTEX ? BRep_Tool::Tolerance(TopoDS::Vertex(x)) : x.ShapeType() == TopAbs_EDGE ? BRep_Tool::Tolerance(TopoDS::Edge(x)) : BRep_Tool::Tolerance(TopoDS::Face(x));
  }

  // How many had changed.
  int put_back() const
  {
    int n = 0;
    for (const auto& [x, t] : were)
    {
      if (of(x) == t)
        continue;
      ++n;
      if (x.ShapeType() == TopAbs_VERTEX)
        occ::down_cast<BRep_TVertex>(x.TShape())->Tolerance(t);
      else if (x.ShapeType() == TopAbs_EDGE)
        occ::down_cast<BRep_TEdge>(x.TShape())->Tolerance(t);
      else
        occ::down_cast<BRep_TFace>(x.TShape())->Tolerance(t);
    }
    return n;
  }
};

// More rays from a point leaving the shape through an even number of faces (above zero: it is outside) than through an
// odd one (below: inside). (Rays through an edge tell nothing; none left: zero.)
int votes_outside(IntCurvesFace_ShapeIntersector& faces, const gp_Pnt& p)
{
  int votes = 0;
  for (const gp_Dir& d : {gp_Dir(1, 0.1, 0.2), gp_Dir(-1, 0.13, 0.27), gp_Dir(0.11, 1, -0.3), gp_Dir(0.2, -1, 0.17), gp_Dir(0.13, 0.21, 1), gp_Dir(-0.17, 0.1, -1)})
  {
    faces.Perform(gp_Lin(p, d), 0, RealLast());
    bool clean = faces.IsDone();
    for (int i = 1; clean && i <= faces.NbPnt(); ++i)
      clean = faces.State(i) == TopAbs_IN;
    if (clean)
      votes += faces.NbPnt() % 2 == 0 ? 1 : -1;
  }
  return votes;
}

bool outside_by_rays(IntCurvesFace_ShapeIntersector& faces, const gp_Pnt& p) { return votes_outside(faces, p) > 0; }

// Whether an inward shell opened at a removed face: somewhere right behind one the part has material and the result none.
// Looked at on a grid of each, and on both sides of the result's edges on it (an opening of any width has edges there).
// Most often a planar removed face just isn't there any more, which needs no rays.
bool opens_somewhere(const TopoDS_Shape& solid, const ShapeIMap& removed, const TopoDS_Shape& result, double t)
{
  constexpr int N         = 9;
  const auto    each_spot = [&](const TopoDS_Face& f, auto&& look) {
    BRepTopAdaptor_FClass2d in(f, 1e-9);
    double                  u0, u1, v0, v1;
    BRepTools::UVBounds(f, u0, u1, v0, v1);
    for (int k = 0; k < N * N; ++k)
    {
      // (The middle one first: an opening is most often there.)
      const int      m = (k + N * N / 2) % (N * N);
      const gp_Pnt2d q(u0 + (u1 - u0) * (m % N + 0.5) / N, v0 + (v1 - v0) * (m / N + 0.5) / N);
      if (in.Perform(q) == TopAbs_IN && look(q))
        return true;
    }
    return false;
  };
  struct Left
  {
    BRepAdaptor_Surface                    on;
    std::optional<Bnd_Box>                 box; // (free-form)
    std::optional<BRepTopAdaptor_FClass2d> in;
  };
  std::vector<std::unique_ptr<Left>> left;
  for (TopExp_Explorer x(result, TopAbs_FACE); x.More(); x.Next())
  {
    auto l = std::make_unique<Left>();
    l->on.Initialize(TopoDS::Face(x.Current()), false);
    left.push_back(std::move(l));
  }
  for (int i = 1; i <= removed.Extent(); ++i)
  {
    const TopoDS_Face&        f = TopoDS::Face(removed(i));
    const BRepAdaptor_Surface on(f, false);
    if (on.GetType() != GeomAbs_Plane)
      continue;
    const auto facing = [](const BRepAdaptor_Surface& a) {
      const gp_Pln pl = a.Plane();
      return gp_Vec(pl.Axis().Direction()) * ((pl.Direct() ? 1.0 : -1.0) * (a.Face().Orientation() == TopAbs_REVERSED ? -1.0 : 1.0));
    };
    const gp_Vec n = facing(on);
    if (each_spot(f, [&](const gp_Pnt2d& q) {
          const gp_Pnt p = on.Value(q.X(), q.Y());
          for (const std::unique_ptr<Left>& l : left)
            switch (l->on.GetType())
            {
              case GeomAbs_Cylinder:
              case GeomAbs_Cone:
              case GeomAbs_Sphere:
              case GeomAbs_Torus: break;
              case GeomAbs_Plane: {
                if (l->on.Plane().Distance(p) > 1e-6 || facing(l->on).Dot(n) < 0.99)
                  break;
                double u, v;
                ElSLib::Parameters(l->on.Plane(), p, u, v);
                if (!l->in)
                  l->in.emplace(l->on.Face(), 1e-9);
                if (l->in->Perform(gp_Pnt2d(u, v)) != TopAbs_OUT)
                  return false;
                break;
              }
              default:
                if (!l->box)
                {
                  BRepBndLib::Add(l->on.Face(), l->box.emplace());
                  l->box->Enlarge(1e-6);
                }
                if (!l->box->IsOut(p))
                  return false;
            }
          return true;
        }))
      return true;
  }
  IntCurvesFace_ShapeIntersector             through_result, through_solid;
  std::optional<BRepClass3d_SolidClassifier> in_result;
  through_result.Load(result, 1e-9);
  through_solid.Load(solid, 1e-9);
  const auto open_behind = [&](const BRepAdaptor_Surface& on, const gp_Pnt2d& q, double depth) {
    gp_Pnt p;
    gp_Vec du, dv;
    on.D1(q.X(), q.Y(), p, du, dv);
    const gp_Vec n = du.Crossed(dv);
    if (n.Magnitude() < 1e-20)
      return false;
    p.Translate(n.Normalized() * ((on.Face().Orientation() == TopAbs_REVERSED ? 1 : -1) * depth));
    if (votes_outside(through_solid, p) >= 0)
      return false;
    const int votes = votes_outside(through_result, p);
    if (votes != 0)
      return votes > 0;
    if (!in_result)
      in_result.emplace(result);
    in_result->Perform(p, 1e-9);
    return in_result->State() == TopAbs_OUT;
  };
  ShapeIMap edges;
  TopExp::MapShapes(result, TopAbs_EDGE, edges);
  for (int i = 1; i <= removed.Extent(); ++i)
  {
    const TopoDS_Face&        f = TopoDS::Face(removed(i));
    const BRepAdaptor_Surface on(f);
    BRepTopAdaptor_FClass2d   in(f, 1e-9);
    if (each_spot(f, [&](const gp_Pnt2d& q) { return open_behind(on, q, 1e-2 * t); }))
      return true;
    double u0, u1, v0, v1;
    BRepTools::UVBounds(f, u0, u1, v0, v1);
    Bnd_Box box;
    BRepBndLib::Add(f, box);
    GeomAPI_ProjectPointOnSurf onto;
    const Handle(Geom_Surface) surface = BRep_Tool::Surface(f);
    for (int e = 1; e <= edges.Extent(); ++e)
    {
      const TopoDS_Edge& edge = TopoDS::Edge(edges(e));
      if (BRep_Tool::Degenerated(edge))
        continue;
      const BRepAdaptor_Curve c(edge);
      gp_Pnt                  p;
      gp_Vec                  along;
      c.D1(0.5 * (c.FirstParameter() + c.LastParameter()), p, along);
      if (box.IsOut(p) || along.Magnitude() < 1e-20)
        continue;
      onto.Init(p, surface, u0, u1, v0, v1);
      if (onto.NbPoints() < 1 || onto.LowerDistance() > 1e-2 * t)
        continue;
      double u, v;
      onto.LowerDistanceParameters(u, v);
      gp_Pnt x;
      gp_Vec du, dv;
      on.D1(u, v, x, du, dv);
      const gp_Vec n = du.Crossed(dv);
      if (n.Magnitude() < 1e-20 || along.Crossed(n).Magnitude() < 1e-20)
        continue;
      const gp_Vec across = along.Crossed(n).Normalized();
      // (`across` in the surface's parameters.)
      const double e11 = du.Dot(du), e12 = du.Dot(dv), e22 = dv.Dot(dv), a = across.Dot(du), b = across.Dot(dv), det = e11 * e22 - e12 * e12;
      if (det < 1e-30 * e11 * e22)
        continue;
      const gp_Vec2d step((a * e22 - b * e12) / det, (b * e11 - a * e12) / det);
      for (const double off : {1e-1 * t, 1e-2 * t, 1e-3 * t})
        for (const double side : {off, -off})
        {
          const gp_Pnt2d q(u + side * step.X(), v + side * step.Y());
          if (in.Perform(q) == TopAbs_IN && open_behind(on, q, 0.1 * off))
            return true;
        }
    }
  }
  return false;
}

// Whether the result has material under every kept face, half a wall deep (a point the part has too thin a wall for is in
// it or not by the part itself). Where the result still has the kept face, whole or that part of it, facing the same way,
// it bounds material there: only the other points are looked at, a solid's classifier being slow. A point it finds outside
// is asked about again by rays: it took the middle of a loft's wall for outside (loftmir-loft).
bool keeps_its_wall(const TopoDS_Shape& solid, const ShapeIMap& removed, const TopoDS_Shape& result, double t, double sign)
{
  ShapeIMap whole;
  TopExp::MapShapes(result, TopAbs_FACE, whole);
  std::vector<TopoDS_Face> kept;
  for (TopExp_Explorer e(solid, TopAbs_FACE); e.More(); e.Next())
    if (!removed.Contains(e.Current()) && !whole.Contains(e.Current()))
      kept.push_back(TopoDS::Face(e.Current()));
  if (kept.empty())
    return true;
  std::vector<BRepAdaptor_Surface> faces;
  for (int i = 1; i <= whole.Extent(); ++i)
  {
    faces.emplace_back(TopoDS::Face(whole(i)), false);
    // (Read once here: a moved face's adaptor makes its moved surface on its first read, no lock, and the threads share it.)
    quad::distance_from_surface(faces.back(), gp_XYZ());
  }
  // Where a point of a kept face is on a result's face's surface, if it is and the material is on the wall's side there.
  // (Shared by the threads: a B-spline's adaptor isn't evaluated, it keeps a cache.)
  const auto still_on = [&](const BRepAdaptor_Surface& on, const gp_Pnt2d& q, const gp_Pnt& p, const gp_Vec& n, const gp_Vec& wall, const BRepAdaptor_Surface& r) -> std::optional<gp_Pnt2d> {
    if (r.GetType() != on.GetType())
      return std::nullopt;
    const double side = r.Face().Orientation() == TopAbs_REVERSED ? -1 : 1;
    double       u = 0, v = 0;
    switch (r.GetType())
    {
      case GeomAbs_Plane: ElSLib::Parameters(r.Plane(), p, u, v); break;
      case GeomAbs_Cylinder: ElSLib::Parameters(r.Cylinder(), p, u, v); break;
      case GeomAbs_Cone: ElSLib::Parameters(r.Cone(), p, u, v); break;
      case GeomAbs_Sphere: ElSLib::Parameters(r.Sphere(), p, u, v); break;
      case GeomAbs_Torus: ElSLib::Parameters(r.Torus(), p, u, v); break;
      default: {
        TopLoc_Location a, b;
        const bool      same = BRep_Tool::Surface(on.Face(), a) == BRep_Tool::Surface(r.Face(), b) && a.IsEqual(b);
        return same && n.Dot(wall) * side < 0 ? std::optional(q) : std::nullopt;
      }
    }
    gp_Pnt x;
    gp_Vec du, dv;
    r.D1(u, v, x, du, dv);
    return x.Distance(p) <= 1e-6 && du.Crossed(dv).Dot(wall) * side < 0 ? std::optional(gp_Pnt2d(u, v)) : std::nullopt;
  };
  constexpr int     N       = 5;
  std::atomic<int>  looked  = 0, inside_after_all = 0;
  std::atomic<bool> missing = false;
  const int         parts   = std::min(16, (int)kept.size());
  OSD_Parallel::For(0, parts, [&](int part) {
    std::optional<BRepClass3d_SolidClassifier>    in_solid, in_result;
    std::optional<IntCurvesFace_ShapeIntersector> through_result;
    for (size_t i = (size_t)part; i < kept.size() && !missing; i += (size_t)parts)
    {
      const TopoDS_Face&        f = kept[i];
      const BRepAdaptor_Surface on(f);
      BRepTopAdaptor_FClass2d   in(f, 1e-9);
      double                    u0, u1, v0, v1;
      BRepTools::UVBounds(f, u0, u1, v0, v1);
      std::map<size_t, BRepTopAdaptor_FClass2d> in_face;
      for (int k = 0; k < N * N && !missing; ++k)
      {
        const gp_Pnt2d q(u0 + (u1 - u0) * (k % N + 0.5) / N, v0 + (v1 - v0) * (k / N + 0.5) / N);
        if (in.Perform(q) != TopAbs_IN)
          continue;
        gp_Pnt p;
        gp_Vec du, dv;
        on.D1(q.X(), q.Y(), p, du, dv);
        const gp_Vec n = du.Crossed(dv);
        if (n.Magnitude() < 1e-20)
          continue;
        const gp_Vec wall = n.Normalized() * ((f.Orientation() == TopAbs_REVERSED ? -1 : 1) * sign * 0.5 * t);
        bool         kept_here = false;
        for (size_t r = 0; r < faces.size() && !kept_here; ++r)
          if (const std::optional<gp_Pnt2d> at = still_on(on, q, p, n, wall, faces[r]))
            kept_here = in_face.try_emplace(r, faces[r].Face(), 1e-9).first->second.Perform(*at) == TopAbs_IN;
        if (kept_here)
          continue;
        ++looked;
        p.Translate(wall);
        if (!in_result)
          in_result.emplace(result);
        in_result->Perform(p, 1e-7);
        if (in_result->State() != TopAbs_OUT)
          continue;
        if (!in_solid)
          in_solid.emplace(solid);
        in_solid->Perform(p, 1e-7);
        if (in_solid->State() != (sign > 0 ? TopAbs_OUT : TopAbs_IN))
          continue;
        if (!through_result)
          through_result.emplace().Load(result, 1e-7);
        if (outside_by_rays(*through_result, p))
          missing = true;
        else
          ++inside_after_all;
      }
    }
  });
  if (std::getenv("NOSHAPE_SHELL_DEBUG"))
    std::fprintf(stderr, "shell: %zu kept faces to look under, %d points inside the result of %d faces, %d of them only by rays\n", kept.size(), looked.load(), whole.Extent(), inside_after_all.load());
  return !missing;
}

// Whether the result has a closed hollow, and each a wall's thickness from every kept face all over: right though no removed
// face opened (live hollows a block under a sleeve one wall thick, opened at the sleeve's rim: sleeve-shell-1223).
// (A kept face's wall ends where a removed one begins: a ledge there is nearer to their edge, live shell-gate-1210 8b2df1c3.)
bool hollow_a_wall_deep(const TopoDS_Shape& solid, const ShapeIMap& removed, const TopoDS_Shape& result, double t)
{
  const auto on_removed = [&](const gp_Pnt& p) {
    const TopoDS_Vertex v = BRepBuilderAPI_MakeVertex(p);
    for (int i = 1; i <= removed.Extent(); ++i)
      if (const BRepExtrema_DistShapeShape d(v, removed(i)); d.IsDone() && d.Value() < 1e-3 * t)
        return true;
    return false;
  };
  bool any = false;
  for (TopExp_Explorer s(result, TopAbs_SOLID); s.More(); s.Next())
  {
    const TopoDS_Shell outer = BRepClass3d::OuterShell(TopoDS::Solid(s.Current()));
    for (TopoDS_Iterator v(s.Current()); v.More(); v.Next())
    {
      if (v.Value().ShapeType() != TopAbs_SHELL || v.Value().IsSame(outer))
        continue;
      any = true;
      for (TopExp_Explorer x(v.Value(), TopAbs_FACE); x.More(); x.Next())
      {
        const TopoDS_Face&        f = TopoDS::Face(x.Current());
        const BRepAdaptor_Surface on(f);
        BRepTopAdaptor_FClass2d   in(f, 1e-9);
        double                    u0, u1, v0, v1;
        BRepTools::UVBounds(f, u0, u1, v0, v1);
        for (int k = 0; k < 9; ++k)
        {
          const gp_Pnt2d q(u0 + (u1 - u0) * (k % 3 + 0.5) / 3, v0 + (v1 - v0) * (k / 3 + 0.5) / 3);
          if (in.Perform(q) != TopAbs_IN)
            continue;
          const gp_Pnt        p  = on.Value(q.X(), q.Y());
          const TopoDS_Vertex at = BRepBuilderAPI_MakeVertex(p);
          for (TopExp_Explorer e(solid, TopAbs_FACE); e.More(); e.Next())
          {
            if (removed.Contains(e.Current()))
              continue;
            Bnd_Box box;
            BRepBndLib::Add(e.Current(), box);
            box.Enlarge(t);
            if (box.IsOut(p))
              continue;
            const BRepExtrema_DistShapeShape d(at, e.Current());
            if (!d.IsDone() || !(d.Value() < 0.99 * t))
              continue;
            for (int i = 1; i <= d.NbSolution(); ++i)
              if (!on_removed(d.PointOnShape2(i)))
                return false;
          }
        }
      }
    }
  }
  return any;
}

// The space around a part within a box well clear of a wall of `t` round it: its walls inward from the part's faces are
// the part's walls outward. The box's own faces join `removed`.
TopoDS_Shape space_around(const TopoDS_Shape& part, double t, std::vector<TopoDS_Shape>& removed)
{
  Bnd_Box b;
  BRepBndLib::Add(part, b, false);
  int shells = 0;
  for (TopExp_Explorer x(part, TopAbs_SHELL); x.More(); x.Next())
    ++shells;
  if (b.IsVoid() || shells != 1)
    return TopoDS_Shape();
  const gp_Pnt lo = b.CornerMin(), hi = b.CornerMax();
  // A slanted face's sheet is a rectangle in its own axes, whose corners reach past the part by up to its size.
  const double clear = 12 * t + lo.Distance(hi);
  const gp_XYZ out(clear, clear, clear);
  const TopoDS_Solid box = BRepPrimAPI_MakeBox(gp_Pnt(lo.XYZ() - out), gp_Pnt(hi.XYZ() + out)).Solid();
  const BRep_Builder bld;
  TopoDS_Solid       r;
  bld.MakeSolid(r);
  bld.Add(r, BRepClass3d::OuterShell(box));
  for (TopExp_Explorer x(box, TopAbs_FACE); x.More(); x.Next())
    removed.push_back(x.Current());
  bld.Add(r, TopExp_Explorer(part, TopAbs_SHELL).Current().Reversed());
  return r;
}

OpOut op_shell_solid_unbudgeted(const OcShape& solid, const OcShapeList& faces, double thickness, bool outward,
                                uint8_t method)
{
  require_non_null(solid.shape, "solid");
  ++projectors_gen;
  if (std::getenv("NOSHAPE_DUMP_OPS"))
  {
    std::ostringstream p;
    p.precision(17);
    p << "shell thickness " << thickness << " outward " << outward << " method " << (int)method;
    dump_op("shell", solid.shape, faces.items, p.str());
  }
  if (!(thickness > 1e-9))
    fail_invalid("shell thickness must be positive");
  for (const TopoDS_Shape& f : faces.items)
    as_face(f, "face to remove");
  // Faces to remove, oriented as in the solid.
  ShapeIMap all;
  TopExp::MapShapes(solid.shape, TopAbs_FACE, all);
  std::vector<TopoDS_Shape> removed;
  for (const TopoDS_Shape& f : faces.items)
  {
    const int i = all.FindIndex(f);
    if (i <= 0)
      fail_invalid("face to remove is not a face of the solid");
    removed.push_back(all(i));
  }
  // (Edges and vertices inside a face (INTERNAL: an imprint, c2 shell-hang's Shell 5 input) bound no wall: the
  // walls built without them, each face kept in the history.)
  HHist        pre;
  TopoDS_Shape base    = without_internal(solid.shape, pre);
  auto         through = [&](const HHist& h) {
    if (!h.IsNull())
      for (TopoDS_Shape& f : removed)
        if (h->IsSupportedType(f) && !h->Modified(f).IsEmpty())
          f = h->Modified(f).First();
  };
  through(pre);
  // (The slabs take the part as it came: on the joined faces they fail (shell corpus 1b21da33 and bf37be35 through
  // STEP), and they build the split faces' walls as they are.)
  const TopoDS_Shape              unjoined         = base;
  const std::vector<TopoDS_Shape> removed_unjoined = removed;
  HHist                           joined;
  Pinches                         pinches;
  base = joined_pinches(base, removed, joined, pinches);
  through(joined);
  bool from_unjoined = false;
  const double sign = outward ? 1.0 : -1.0;
  if (!outward && in_onshape_mitre_band(base, removed, thickness))
    fail_op("shell failed (Parasolid can't build this wall: live G51)");
  // Parasolid refuses to shell a solid with a void ("Could not shell part with selections."), a plain block with a
  // box or cylinder void too, a face removed or none (live 1753 / 1757).
  if (!outward)
    for (TopExp_Explorer x(base, TopAbs_SOLID); x.More(); x.Next())
    {
      int shells = 0;
      for (TopoDS_Iterator it(x.Current(), false); it.More(); it.Next())
        shells += it.Value().ShapeType() == TopAbs_SHELL;
      if (shells > 1)
        fail_op("shell failed (Parasolid can't shell a solid with a void: live 1757)");
    }
  const auto the_part = [&] {
    t_shell_ways = t_shell_path = "touch";
    return make_result({solid.shape}, solid.shape, nullptr);
  };
  // (The faces with a wall's depth behind them: the walls fill the part when they leave nothing behind those, the
  // shallow ones taken as walls (shell corpus 50484ee4, 25 mm on a 20 mm plate: no cavity, not the part unchanged).)
  std::vector<TopoDS_Shape> deep;
  if (!outward && !removed.empty())
  {
    const std::vector<bool> shallow = shallow_openings(base, removed, thickness);
    if (std::all_of(shallow.begin(), shallow.end(), [](bool b) { return b; }))
    {
      // (As thick as the part is deep: live keeps it as it is, a 3 mm plate opened at its top at 3 mm.)
      if (method == 0 && walls_just_touch(base, removed, thickness, false))
        return the_part();
      fail_op("shell failed (Parasolid has no cavity to open behind the removed faces: live 1794)");
    }
    for (size_t i = 0; i < removed.size(); ++i)
      if (!shallow[i])
        deep.push_back(removed[i]);
  }
  // (Certain only on a simple part without shallow dents; on others about half a wall, as ever: the finished body decides. A little more than half: a
  // wire one wall thick has its axis just there. A quick look here, a long one before the slabs, and before OCCT's offset on what isn't simple (a short
  // coil's ran six minutes on a Mac), by steps: 500,000 take about 5 ms, motor-mount-jack 5.5 million, a spring up to 1.7, so more here where not simple.)
  const bool simple       = !outward && !deep.empty() && simple_faces(base) && !may_have_a_shallow_dent(base, deep, thickness);
  size_t     looked       = 0; // (the steps of the longest look so far)
  const auto nothing_left = [&](size_t steps) {
    if (outward || deep.empty() || steps <= looked)
      return false;
    const bool first  = std::exchange(looked, steps) == 0; // (the faces' surfaces tell no more the second time)
    const auto from   = std::chrono::steady_clock::now();
    const bool filled = walls_fill_part(base, deep, simple ? thickness : 0.6 * thickness, steps, first);
    if (std::getenv("NOSHAPE_SHELL_DEBUG"))
      std::fprintf(stderr, "shell: whether the walls fill the part asked in %.1f ms\n", std::chrono::duration<double, std::milli>(std::chrono::steady_clock::now() - from).count());
    if (filled)
      fail_op("shell failed (the walls fill the part: nothing left to hollow)");
    return false;
  };
  nothing_left(simple ? 500000 : 2000000);
  if (method == 0 && !outward && !deep.empty() && walls_just_touch(base, deep, thickness))
    return the_part();
  if (!outward && blind_hole_floor_too_thin(base, removed, thickness))
    fail_op("shell failed (Parasolid can't offset a blind hole's bottom past the cavity floor: live 'core (2026-10-27 b)')");
  const double gap = outward ? std::numeric_limits<double>::infinity() : offsets_touch_gap(base, removed, thickness);
  // Walls that touch or nearly touch (within ten times OCCT's offset tolerance) merge
  // or part by less than it sees: its offset keeps both faces whole and
  // overlapping (2.501 mm: 0.003 mm³ off). The slab construction trims them.
  // OCCT's offset drops the sector of a fillet whose offset collapses or
  // vanishes (16 mm³ short on qa5 P1-16's block at 2.5 mm): slabs then.
  bool collapses = false;
  {
    ShapeIMap rmset;
    for (const TopoDS_Shape& f : removed)
      rmset.Add(f);
    for (TopExp_Explorer e(base, TopAbs_FACE); e.More() && !collapses; e.Next())
      collapses = !rmset.Contains(e.Current()) && collapsing_blend(TopoDS::Face(e.Current()), sign * thickness);
  }
  ShapeIMap removed_set;
  for (const TopoDS_Shape& f : removed)
    removed_set.Add(f);
  const bool offset_ok = gap > 1e-5 && !collapses && !low_strip(base, removed_set, thickness);
  Built      b;
  t_shell_path = "";
  t_shell_ways.clear();
  t_last_sheet_work = 0;
  // method: 0 = automatic, 1 = offset only, 2 = slabs only, 3 = planes only, 4 = quadrics only, 5 = sheets only (tests).
  Tolerances tolerances;
  tolerances.note(base);
  tolerances.note(unjoined);
  const bool dbg = std::getenv("NOSHAPE_SHELL_DEBUG") != nullptr;
  bool       no_wall = false;
  auto       timed = [&](const char* what, auto&& run) {
    // (Also when it starts: a path the budget stops never reports its end.)
    if (dbg)
      std::fprintf(stderr, "shell: %s ...\n", what);
    t_shell_ways += t_shell_ways.empty() ? what : std::string(" ") + what;
    const auto t0 = std::chrono::steady_clock::now();
    bool       ok = run();
    const auto t1 = std::chrono::steady_clock::now();
    if (const int widened = ok ? 0 : tolerances.put_back(); dbg && widened > 0)
      std::fprintf(stderr, "shell: %s widened %d of the part's tolerances: put back\n", what, widened);
    // (Outwards not asked: a fillet round the opening rightly has no wall past it, and a right body was refused.)
    if (ok && !outward && !keeps_its_wall(base, removed_set, b.result, thickness, sign))
    {
      if (dbg)
        std::fprintf(stderr, "shell: %s left a kept face without its wall\n", what);
      ok = from_unjoined = false;
      no_wall                          = true;
      b                                = Built();
      tolerances.put_back();
    }
    // (A sheet run on past its neighbours' offsets: today's ways instead.)
    if (ok && outward && std::strcmp(what, "sheets") == 0 && sticks_out(base, removed, b.result, thickness))
    {
      if (dbg)
        std::fprintf(stderr, "shell: %s left a wall that sticks out\n", what);
      ok = from_unjoined = false;
      b                                = Built();
      tolerances.put_back();
    }
    // (Nothing hollowed: the part back whole, or less a sliver elsewhere, motor-mount-jack at 2 mm, its walls thinner than two of the Shell's.
    // Never where 0.1% of it went: cli-chamfer-hang-pre's Shell 3 is closed in live too, its walls thinner behind shallow recesses.)
    if (ok && !outward && !removed.empty() && !opens_somewhere(base, removed_set, b.result, thickness) && volume_of(b.result) > 0.999 * volume_of(base) &&
        !hollow_a_wall_deep(base, removed_set, b.result, thickness))
    {
      if (dbg)
        std::fprintf(stderr, "shell: %s opened none of the removed faces and hollowed nothing\n", what);
      ok = from_unjoined = false;
      b                                = Built();
      tolerances.put_back();
      // (By the slabs of a simple part, exact there: no other way finds more, rust-mirror-min's 0.1 mm walls at 1 mm.)
      if (simple && std::strcmp(what, "slabs") == 0)
        fail_op("shell failed (the walls fill the part: nothing left to hollow)");
    }
    if (ok)
      t_shell_path = what;
    if (dbg)
      std::fprintf(stderr, "shell: %s %s in %.0f ms, its walls checked in %.1f ms\n", what, ok ? "done" : "failed",
                   std::chrono::duration<double, std::milli>(t1 - t0).count(), std::chrono::duration<double, std::milli>(std::chrono::steady_clock::now() - t1).count());
    return ok;
  };
  bool       quadrics_tried = false; // (its second place in the order: not again once failed)
  // (The faces' offset sheets: where an offset folds or a tube is free-form before the ways that lose
  // such a face, else after them all; without the sheets that bound no cavity as soon as that may help.)
  SheetTries sheets_left;
  bool offset_spent = false;
  // (Outward only by a face its neighbour runs into smoothly, a filleted edge's: the wall ends in a flat rim from that edge
  // out, past the opening (live: a box's bottom edges filleted, 7001.2182 mm3), where the slabs cut it off. Before them,
  // and once: where the sheets can't, the slabs' body stays.)
  bool       rims_tried   = false;
  const bool past_opening = outward && method == 0 && !removed.empty() && opens_smoothly(base, removed);
  // (And by a sharp corner where a hollow wall runs on bent: a waisted turned block's lacked 42 of 1137 mm3 by the slabs.)
  const bool bent_corner = outward && method == 0 && !removed.empty() && !past_opening && corner_runs_on_bent(base, removed, thickness);
  const auto by_sheets = [&](SheetTry which) {
    if (outward && method != 5 && (!(past_opening || bent_corner) || which != SheetTry::Late || std::exchange(rims_tried, true)))
      return false;
    std::vector<std::pair<TopoDS_Shape, TopoDS_Shape>> from;
    std::string                                        why;
    // (Bounded by its steps, the same on any machine: a free-form tube's Shell takes 11 s on a Mac, over the budget's 30
    // on a slow one, main's CI on Windows; its time is its own, 300 s only a hang guard.)
    const ScopedWork work(outward && method != 5 ? RIM_WORK : sheets_left.large ? LARGE_SHEET_WORK : SHEET_WORK);
    if ((outward && method != 5) || sheets_left.large)
      sheets_left.making = SHEETS_MAKING;
    const OwnTime    own(300);
    // (Outward the walls inward of the space around the part.)
    std::vector<TopoDS_Shape> open = removed;
    const TopoDS_Shape        in   = outward && !removed.empty() ? space_around(base, thickness, open) : base;
    const bool                ok   = !removed.empty() && !in.IsNull() && shell_by_sheets(in, open, thickness, b.result, b.history, from, why, which, sheets_left);
    if (outward)
      sheets_left = {}; // (what comes after them is as without them)
    else if (work.w.hit)
      sheets_left = {false, false, {}};
    t_last_sheet_work += work.w.used;
    if (dbg)
      std::fprintf(stderr, "sheets: work %llu steps%s, %.1f s\n", (unsigned long long)work.w.used, work.w.hit ? " (spent)" : "", own.took());
    if (!ok || work.w.hit)
    {
      if (dbg)
        std::fprintf(stderr, "sheets: %s\n", why.c_str());
      if (!work.w.hit && sheets_left.nothing)
        fail_op("shell failed (the walls fill the part: nothing left to hollow)");
      return false;
    }
    from_unjoined = false;
    return true;
  };
  const auto closed_wall = [&] { return by_closed_wall(base, removed, thickness, b); };
  const bool done = (method == 0 && removed.empty() && !outward && timed("inversion", [&] { return by_inversion(base, thickness, b); })) ||
                    (method == 0 && timed("regions", [&] { return by_regions(base, removed, thickness, sign, b); })) ||
                    (method == 0 && !outward && !std::getenv("NOSHAPE_SHELL_NO_SMOOTH") && timed("smooth", [&] { return by_smooth(base, removed, thickness, sign, b); })) ||
                    // (The direct construction before OCCT's offset: where both build, the same walls quicker (the model
                    // suite on a quiet host: cf-snap-hook 81 ms against 745, c2-bottle-split 19 / 48, cf-part-draft 8 / 17;
                    // free-form sharp edges, a twisted hexagon vase, 1.4-2.4 s against 3.7); where it can't, it says so in
                    // 0-7 ms.)
                    (method == 0 && !std::getenv("NOSHAPE_SHELL_NO_QUADRICS") && timed("quadrics", [&] { return quadrics_tried = true, by_quadrics(base, removed, thickness, sign, b); })) ||
                    (method == 0 && simple && !opens_smoothly(base, deep, true) && nothing_left(7000000)) || // (before the sheets' fuse; it ends at the first point a wall away)
                    (method == 0 && timed("sheets", [&] { return by_sheets(SheetTry::Folding); })) ||
                    // (Before the sheets, which can lose a wall and split an edge live has whole.)
                    (past_opening && timed("closed wall", closed_wall)) ||
                    (past_opening && timed("sheets", [&] { return by_sheets(SheetTry::Late); })) ||
                    (!simple && nothing_left(3500000)) ||
                    ((method == 0 || method == 1) && (offset_ok || method == 1) && timed("offset", [&] {
                       ScopedWork work(t_offset_work > 0 ? t_offset_work : OFFSET_WORK, true);
                       work.w.exact_limit = OFFSET_EXACT;
                       const bool       ok = by_offset(base, removed, thickness, sign, b);
                       say_work("offset", work);
                       offset_spent = work.w.hit;
                       return ok && !work.w.hit;
                     })) ||
                    ((method == 0 || method == 3) && !std::getenv("NOSHAPE_SHELL_NO_PLANES") && timed("planes", [&] {
                       const bool ok = by_planes(base, removed, thickness, sign, b);
                       if (ok && std::getenv("NOSHAPE_SHELL_COMPARE"))
                         compare_with_slabs(base, removed, thickness, sign, b);
                       return ok;
                     })) ||
                    ((method == 0 || method == 4) && !quadrics_tried && !std::getenv("NOSHAPE_SHELL_NO_QUADRICS") && timed("quadrics", [&] {
                       const bool ok = by_quadrics(base, removed, thickness, sign, b);
                       if (ok && std::getenv("NOSHAPE_SHELL_COMPARE"))
                         compare_with_slabs(base, removed, thickness, sign, b);
                       return ok;
                     })) ||
                    nothing_left(simple ? 7000000 : 3500000) ||
                    (method == 0 && outward && !std::getenv("NOSHAPE_SHELL_NO_SMOOTH") && timed("smooth", [&] { return by_smooth(base, removed, thickness, sign, b); })) ||
                    ((method == 0 || method == 6) && outward && !past_opening && timed("closed wall", closed_wall)) ||
                    (bent_corner && timed("sheets", [&] { return by_sheets(SheetTry::Late); })) ||
                    ((method == 0 || method == 2) && timed("slabs", [&] {
                       t_slab_lines = t_slab_straight = no_wall = false;
                       from_unjoined = !joined.IsNull();
                       std::optional<ScopedWork> work;
                       if (outward)
                         work.emplace(offset_spent ? SLABS_AFTER_OFFSET : OUTER_SLABS_WORK, true);
                       const bool ok = by_slabs_retried(from_unjoined ? unjoined : base, from_unjoined ? removed_unjoined : removed, thickness, sign, b);
                       if (work)
                         say_work("slabs", *work);
                       return ok && !(work && work->w.hit);
                     })) ||
                    // (Their straight edges lines where a kept face was left without its wall: a sleeve one wall thick. Not where
                    // the slabs' fuse failed: with lines OCCT's fuse of 176 slabs ran without end.)
                    ((method == 0 || method == 2) && no_wall && t_slab_straight && timed("slabs", [&] {
                       t_slab_lines = true;
                       from_unjoined = !joined.IsNull();
                       return by_slabs_retried(from_unjoined ? unjoined : base, from_unjoined ? removed_unjoined : removed, thickness, sign, b);
                     })) ||
                    ((method == 0 || method == 5) && (sheets_left.all || sheets_left.fewer) && timed("sheets", [&] { return by_sheets(SheetTry::Late); }));
  t_slab_lines = false;
  if (!done)
    fail_op("shell failed");
  if (gap <= 1e-8)
    fill_touch_pockets(from_unjoined ? unjoined : base, b);
  if (!joined.IsNull() && !from_unjoined)
  {
    if (pre.IsNull())
      pre = joined;
    else
      pre->Merge(joined);
  }
  if (!pre.IsNull() && !b.history.IsNull())
    pre->Merge(b.history);
  const TopoDS_Shape r = without_inverted_slivers(b.result, thickness);
  TopoDS_Shape walls = from_unjoined ? r : pinches_back(r, pinches);
  HHist        history = pre.IsNull() ? b.history : pre, joints;
  if (const TopoDS_Shape one = new_pieces_joined(walls, solid.shape, joints); !one.IsSame(walls) && valid_solid(one))
  {
    walls = one;
    if (history.IsNull())
      history = joints;
    else if (!joints.IsNull())
      history->Merge(joints);
  }
  return make_result({solid.shape}, walls, history.get());
}

} // namespace

uint32_t shell_slab_redos() { return t_slab_redos; }

bool shell_keeps_its_wall(const OcShape& solid, const OcShapeList& removed, const OcShape& result, double thickness, bool outward)
{
  ShapeIMap gone;
  for (const TopoDS_Shape& f : removed.items)
    gone.Add(f);
  return keeps_its_wall(solid.shape, gone, result.shape, thickness, outward ? 1 : -1);
}

bool shell_opens_somewhere(const OcShape& solid, const OcShapeList& removed, const OcShape& result, double thickness)
{
  ShapeIMap gone;
  for (const TopoDS_Shape& f : removed.items)
    gone.Add(f);
  return opens_somewhere(solid.shape, gone, result.shape, thickness);
}

// On the blends' CPU budget (a failing shell spent 2 min in slab booleans on
// qa's delete-crash document, live fails or builds in milliseconds); booleans
// run serial unless NOSHAPE_BOP_PARALLEL, so the calling thread's clock sees
// all the work.
OpOut op_shell_solid(const OcShape& solid, const OcShapeList& faces, double thickness, bool outward,
                     uint8_t method)
{
  // On its own copy: OCCT's offset and Booleans here change their input.
  const OwnCopy     own(solid);
  const OcShapeList removed = own.subs(faces);
  OpOut             out;
  const int r = run_budgeted(blend_budget_seconds(), [&] { out = op_shell_solid_unbudgeted(own.shape(), removed, thickness, outward, method); });
  if (r == 1)
    fail_op("shell took too long");
  if (r == 2)
    fail_op("cancelled");
  return out;
}


// ------------------------------------------------------------------ draft

namespace {

// A box on the positive side of the plane (o, n), `size` on each side.
TopoDS_Shape half_box(const gp_Pnt& o, const gp_Dir& n, double size)
{
  gp_Ax2 ax(o, n);
  gp_Pnt c = o.Translated(gp_Vec(ax.XDirection()) * -size + gp_Vec(ax.YDirection()) * -size);
  return BRepPrimAPI_MakeBox(gp_Ax2(c, n, ax.XDirection()), 2 * size, 2 * size, size).Shape();
}

TopoDS_Shape common_of(const TopoDS_Shape& a, const TopoDS_Shape& b)
{
  ShapeList    ca, cb;
  TopoDS_Shape r;
  HHist        h;
  ca.Append(a);
  cb.Append(b);
  if (!quick_boolean(2, ca, cb, false, r, h))
    return TopoDS_Shape();
  return solid_count(r) > 0 ? r : TopoDS_Shape();
}

// Bind every face of `w`: on the plane (o, n) -> Modified from `f`, else Generated.
void bind_wedge(const TopoDS_Shape& w, const TopoDS_Face& f, const gp_Pnt& o, const gp_Dir& n, double tol,
                SourceMap& sources)
{
  for (TopExp_Explorer e(w, TopAbs_FACE); e.More(); e.Next())
  {
    GProp_GProps g;
    BRepGProp::SurfaceProperties(e.Current(), g);
    const bool on = BRepAdaptor_Surface(TopoDS::Face(e.Current())).GetType() == GeomAbs_Plane &&
                    std::abs(gp_Vec(o, g.CentreOfMass()).Dot(gp_Vec(n))) < tol;
    sources.Bind(e.Current(), Source{f, on ? (uint8_t)REL_MODIFIED : (uint8_t)REL_GENERATED});
  }
}

// `c` between `f` and `l` as a polynomial B-spline on the same parameter, within `tol`.
occ::handle<Geom_BSplineCurve> bspline_on_own_parameter(const occ::handle<Geom_Curve>& c, double f, double l, double tol)
{
  GeomConvert_ApproxCurve approx(occ::handle<Geom_Curve>(new Geom_TrimmedCurve(c, f, l)), tol, GeomAbs_C2, 64, 9);
  return approx.HasResult() ? approx.Curve() : occ::handle<Geom_BSplineCurve>();
}

// The edge `e` on the neutral plane offset in its plane by `d` and raised by `H` along `P`, between the ends of `approx`
// (OCCT's offset of it, running as `e` runs): the exact offset curve, on `e`'s own parameter, so a ruled face from `e`
// to it pairs each point with its own offset. Null where `approx`'s ends aren't on it within `tol` or run past `e`.
TopoDS_Edge exact_offset_edge(const TopoDS_Edge& e, const TopoDS_Edge& approx, const gp_Dir& P, double H, double d,
                              double tol)
{
  double                         f, l;
  const occ::handle<Geom_Curve> c = BRep_Tool::Curve(e, f, l);
  if (c.IsNull() || l - f < Precision::PConfusion())
    return TopoDS_Edge();
  BRepAdaptor_Curve ac(approx);
  const gp_Pnt      approx_mid = ac.Value((ac.FirstParameter() + ac.LastParameter()) / 2);
  gp_Pnt            a = BRep_Tool::Pnt(TopExp::FirstVertex(approx, true)), b = BRep_Tool::Pnt(TopExp::LastVertex(approx, true));
  if (e.Orientation() == TopAbs_REVERSED)
    std::swap(a, b);
  occ::handle<Geom_Curve> best;
  double                  best_off = RealLast();
  for (const double side : {1.0, -1.0})
  {
    occ::handle<Geom_Curve> oc(new Geom_OffsetCurve(occ::handle<Geom_Curve>(new Geom_TrimmedCurve(c, f, l)), side * d, P));
    oc->Translate(gp_Vec(P) * H);
    GeomAPI_ProjectPointOnCurve pm(approx_mid, oc);
    if (pm.NbPoints() > 0 && pm.LowerDistance() < best_off)
    {
      best_off = pm.LowerDistance();
      best     = oc;
    }
  }
  if (best.IsNull())
    return TopoDS_Edge();
  GeomAPI_ProjectPointOnCurve pa(a, best), pb(b, best);
  if (pa.NbPoints() == 0 || pb.NbPoints() == 0 || pa.LowerDistance() > tol || pb.LowerDistance() > tol)
    return TopoDS_Edge();
  const double ta = pa.LowerDistanceParameter(), tb = pb.LowerDistanceParameter();
  if (!(ta < tb) || ta < f - Precision::PConfusion() || tb > l + Precision::PConfusion())
    return TopoDS_Edge();
  const occ::handle<Geom_BSplineCurve> top = bspline_on_own_parameter(best, ta, tb, tol / 10);
  if (top.IsNull())
    return TopoDS_Edge();
  const occ::handle<Geom_Curve> as_curve(top);
  BRepBuilderAPI_MakeEdge        mk(as_curve);
  if (!mk.IsDone())
    return TopoDS_Edge();
  TopoDS_Edge r = mk.Edge();
  if (e.Orientation() == TopAbs_REVERSED)
    r.Reverse();
  return r;
}

// `e` for a ruled face to its exact offset: a B-spline on its own parameter (OCCT's ruled face converts an ellipse
// to a rational B-spline on another parameter, so its points would pair with other points' offsets).
TopoDS_Edge ruling_base(const TopoDS_Edge& e, double tol)
{
  double                        f, l;
  const occ::handle<Geom_Curve> c = BRep_Tool::Curve(e, f, l);
  if (c.IsNull())
    return TopoDS_Edge();
  if (c->IsKind(STANDARD_TYPE(Geom_BSplineCurve)))
    return e;
  const occ::handle<Geom_BSplineCurve> b = bspline_on_own_parameter(c, f, l, tol / 10);
  if (b.IsNull())
    return TopoDS_Edge();
  const occ::handle<Geom_Curve> as_curve(b);
  BRepBuilderAPI_MakeEdge        mk(as_curve);
  if (!mk.IsDone())
    return TopoDS_Edge();
  TopoDS_Edge r = mk.Edge();
  if (e.Orientation() == TopAbs_REVERSED)
    r.Reverse();
  return r;
}

// Where curves `a` and `b` (in one plane) cross, from `u` on `a` and `v` on `b` (Gauss-Newton on a(u) - b(v)):
// false when it doesn't close within `tol`.
bool crossing(const occ::handle<Geom_Curve>& a, const occ::handle<Geom_Curve>& b, double& u, double& v, double tol)
{
  for (int it = 0; it < 30; ++it)
  {
    gp_Pnt pa, pb;
    gp_Vec da, db;
    a->D1(u, pa, da);
    b->D1(v, pb, db);
    const gp_Vec f(pb, pa);
    if (f.Magnitude() < tol * 1e-3)
      return true;
    // [da, -db] (du, dv) = -f, least squares.
    const double m11 = da.Dot(da), m12 = -da.Dot(db), m22 = db.Dot(db);
    const double r1 = -da.Dot(f), r2 = db.Dot(f);
    const double det = m11 * m22 - m12 * m12;
    if (std::abs(det) < 1e-30)
      return false;
    u += (r1 * m22 - r2 * m12) / det;
    v += (m11 * r2 - m12 * r1) / det;
  }
  gp_Pnt pa = a->Value(u), pb = b->Value(v);
  return pa.Distance(pb) < tol;
}

// A side of a drafted prism: its edge on the neutral plane, that edge as the ruled face starts from it, and its offset
// raised to the far cap, running as the edge runs.
struct DraftSide
{
  TopoDS_Edge base, rule_from, top;
};

// The sides from each edge's own exact offset in the neutral plane (by `inward`, into the face; negative: out of it),
// trimmed where neighbours' offsets cross at a sharp corner: lines and arcs as lines and arcs on their own parameter,
// other curves (an involute) as B-splines on theirs. Milliseconds where OCCT's offset of a gear's face takes 0.9 s.
// Empty where a corner opens up (a gap OCCT's offset would fill with an arc or by extending) or an offset vanishes.
std::vector<DraftSide> own_offset_sides(const TopoDS_Face& bottom, const gp_Dir& P, double H, double inward, double tol)
{
  BRepAdaptor_Surface bs(bottom);
  if (bs.GetType() != GeomAbs_Plane)
    return {};
  // The face's normal as it faces (a plane's axis isn't its normal on a left-handed frame).
  gp_Pnt o;
  gp_Vec du, dv;
  bs.D1(bs.FirstUParameter(), bs.FirstVParameter(), o, du, dv);
  gp_Dir n(du.Crossed(dv));
  if (bottom.Orientation() == TopAbs_REVERSED)
    n.Reverse();
  const gp_Vec rise = gp_Vec(P) * H;
  std::vector<DraftSide> sides;
  for (TopoDS_Iterator wi(bottom); wi.More(); wi.Next())
  {
    if (wi.Value().ShapeType() != TopAbs_WIRE)
      return {};
    struct Piece
    {
      TopoDS_Edge             e;
      occ::handle<Geom_Curve> c, oc; // the edge's curve, its offset
      double                  f, l;  // its range
      double                  ts, te; // the offset's ends, in the edge's direction
    };
    std::vector<Piece> loop;
    for (BRepTools_WireExplorer wx(TopoDS::Wire(wi.Value()), bottom); wx.More(); wx.Next())
    {
      fail_if_cancelled();
      Piece p;
      p.e = wx.Current();
      p.c = BRep_Tool::Curve(p.e, p.f, p.l);
      if (p.c.IsNull())
        return {};
      const bool reversed = p.e.Orientation() == TopAbs_REVERSED;
      // Into the face: to the left of the edge as it runs, seen from the face's normal.
      gp_Pnt m;
      gp_Vec d;
      p.c->D1((p.f + p.l) / 2, m, d);
      if (d.Magnitude() < Precision::Confusion())
        return {};
      const gp_Vec into  = gp_Vec(n).Crossed(reversed ? -d : d);
      const double along = d.Crossed(gp_Vec(P)).Dot(into) > 0 ? 1.0 : -1.0;
      BRepAdaptor_Curve ac(p.e);
      if (ac.GetType() == GeomAbs_Line)
        p.oc = new Geom_Line(gp_Lin(ac.Line().Location().Translated(into.Normalized() * inward), ac.Line().Direction()));
      else if (ac.GetType() == GeomAbs_Circle)
      {
        const gp_Circ ci = ac.Circle();
        const double  r  = ci.Radius() - inward * (gp_Vec(m, ci.Location()).Dot(into) > 0 ? 1.0 : -1.0);
        if (r < tol)
          return {};
        p.oc = new Geom_Circle(ci.Position(), r);
      }
      else
        p.oc = new Geom_OffsetCurve(occ::handle<Geom_Curve>(new Geom_TrimmedCurve(p.c, p.f, p.l)), along * inward, P);
      p.ts = reversed ? p.l : p.f;
      p.te = reversed ? p.f : p.l;
      loop.push_back(p);
    }
    if (loop.empty())
      return {};
    // A bore: one closed circle.
    const bool closed_one = loop.size() == 1 && BRep_Tool::IsClosed(loop[0].e);
    for (size_t i = 0; !closed_one && i < loop.size(); ++i)
    {
      Piece&       a = loop[i];
      Piece&       b = loop[(i + 1) % loop.size()];
      const gp_Pnt pa = a.oc->Value(a.te), pb = b.oc->Value(b.ts);
      if (pa.Distance(pb) < tol)
        continue;
      // A sharp corner: the offsets cross near it when it closes up.
      const gp_Pnt corner = a.c->Value(a.te);
      double ua = a.te, ub = b.ts;
      if (!crossing(a.oc, b.oc, ua, ub, tol) || ua < std::min(a.f, a.l) || ua > std::max(a.f, a.l) || ub < std::min(b.f, b.l) || ub > std::max(b.f, b.l) || a.oc->Value(ua).Distance(corner) > 100 * std::abs(gp_Vec(pa, pb).Magnitude()))
        return {};
      a.te = ua;
      b.ts = ub;
    }
    for (const Piece& p : loop)
    {
      fail_if_cancelled();
      const bool   reversed = p.e.Orientation() == TopAbs_REVERSED;
      const double lo = std::min(p.ts, p.te), hi = std::max(p.ts, p.te);
      // Each offset runs the edge's way (a crossing past its other end: its offset vanished).
      if (hi - lo < Precision::PConfusion() || (p.ts < p.te) == reversed)
        return {};
      TopoDS_Edge rule_from = TopoDS::Edge(p.e.Oriented(TopAbs_FORWARD)), top;
      const GeomAbs_CurveType kind = BRepAdaptor_Curve(p.e).GetType();
      if (kind == GeomAbs_Line || kind == GeomAbs_Circle)
      {
        occ::handle<Geom_Curve> raised = occ::down_cast<Geom_Curve>(p.oc->Translated(rise));
        BRepBuilderAPI_MakeEdge mk(raised, lo, hi);
        if (!mk.IsDone())
          return {};
        top = mk.Edge();
      }
      else
      {
        occ::handle<Geom_BSplineCurve> b = bspline_on_own_parameter(p.oc, lo, hi, tol / 10);
        if (b.IsNull())
          return {};
        b->Translate(rise);
        const occ::handle<Geom_Curve> as_curve(b);
        BRepBuilderAPI_MakeEdge        mk(as_curve);
        if (!mk.IsDone())
          return {};
        top       = mk.Edge();
        rule_from = ruling_base(TopoDS::Edge(p.e.Oriented(TopAbs_FORWARD)), tol);
        if (rule_from.IsNull())
          return {};
      }
      if (reversed)
      {
        top.Reverse();
        rule_from.Reverse();
      }
      sides.push_back({p.e, rule_from, top});
    }
  }
  return sides;
}

// The sides from OCCT's offset of the neutral face (the slow route, where a corner of the face opens up).
std::vector<DraftSide> occt_offset_sides(const TopoDS_Face& bottom, const gp_Dir& P, double H, double inward, double tol)
{
  // The neutral face offset inward by H·tan(angle). OCCT's intersection join fails slowly on involute B-splines (3 s
  // on a gear's face); its arc join builds the same loops where no corner opens up, i.e. where every offset edge comes
  // from a base edge. Which sign shrinks the face depends on its orientation: the one whose outer loop encloses less.
  const TopoDS_Face base       = TopoDS::Face(bottom.Oriented(TopAbs_FORWARD));
  ShapeIMap         base_edges;
  TopExp::MapShapes(bottom, TopAbs_EDGE, base_edges);
  const gp_Pln      base_plane = BRepAdaptor_Surface(base).Plane();
  auto              loop_area  = [&](const TopoDS_Shape& w) {
    BRepBuilderAPI_MakeFace lf(base_plane, TopoDS::Wire(w), true);
    GProp_GProps            g;
    if (lf.IsDone())
      BRepGProp::SurfaceProperties(lf.Face(), g);
    return std::abs(g.Mass());
  };
  const double base_outer = loop_area(BRepTools::OuterWire(base));
  auto         offset     = [&](GeomAbs_JoinType join) -> std::unique_ptr<BRepOffsetAPI_MakeOffset> {
    for (const double by : {-inward, inward})
    {
      fail_if_cancelled();
      auto m = std::make_unique<BRepOffsetAPI_MakeOffset>(base, join);
      m->Perform(by);
      if (!m->IsDone())
        return nullptr;
      double largest = 0;
      for (TopExp_Explorer w(m->Shape(), TopAbs_WIRE); w.More(); w.Next())
        largest = std::max(largest, loop_area(w.Current()));
      if ((largest < base_outer) != (inward > 0))
        continue;
      ShapeIMap offset_edges, generated;
      TopExp::MapShapes(m->Shape(), TopAbs_EDGE, offset_edges);
      for (int i = 1; i <= base_edges.Extent(); ++i)
        for (ShapeList::Iterator it(m->Generated(base_edges(i))); it.More(); it.Next())
          generated.Add(it.Value());
      return generated.Extent() == offset_edges.Extent() ? std::move(m) : nullptr;
    }
    return nullptr;
  };
  std::unique_ptr<BRepOffsetAPI_MakeOffset> made = offset(GeomAbs_Arc);
  if (!made)
    made = offset(GeomAbs_Intersection);
  if (!made)
    return {};
  BRepOffsetAPI_MakeOffset& mo = *made;
  gp_Trsf up;
  up.SetTranslation(gp_Vec(P) * H);
  BRepBuilderAPI_Transform moved(mo.Shape(), up, true);
  if (!moved.IsDone())
    return {};
  std::vector<DraftSide> sides;
  for (int i = 1; i <= base_edges.Extent(); ++i)
  {
    fail_if_cancelled();
    const TopoDS_Edge& e   = TopoDS::Edge(base_edges(i));
    const ShapeList&   gen = mo.Generated(e);
    if (gen.IsEmpty())
      return {};
    // A B-spline's offset comes back in pieces: one edge again.
    TopoDS_Edge top_edge;
    if (gen.Extent() == 1)
      top_edge = TopoDS::Edge(moved.ModifiedShape(gen.First()));
    else
    {
      BRepBuilderAPI_MakeWire pieces;
      ShapeList               moved_pieces;
      for (ShapeList::Iterator it(gen); it.More(); it.Next())
        moved_pieces.Append(moved.ModifiedShape(it.Value()));
      pieces.Add(moved_pieces);
      if (!pieces.IsDone())
        return {};
      top_edge = BRepAlgo::ConcatenateWireC0(pieces.Wire());
      if (top_edge.IsNull())
        return {};
    }
    // Running as its base edge runs (the ruled face pairs their starts). A closed circle (a bore): its offset
    // circle on the base circle's own frame, so the ruled face doesn't twist.
    if (BRep_Tool::IsClosed(e))
    {
      BRepAdaptor_Curve bc(e), tc(top_edge);
      if (bc.GetType() != GeomAbs_Circle || tc.GetType() != GeomAbs_Circle)
        return {};
      gp_Ax2 frame = bc.Circle().Position();
      frame.Translate(gp_Vec(P) * H);
      top_edge = BRepBuilderAPI_MakeEdge(gp_Circ(frame, tc.Circle().Radius()), bc.FirstParameter(), bc.LastParameter());
      if (e.Orientation() == TopAbs_REVERSED)
        top_edge.Reverse();
    }
    const gp_Pnt e0 = BRep_Tool::Pnt(TopExp::FirstVertex(e, true));
    if (e0.Distance(BRep_Tool::Pnt(TopExp::LastVertex(top_edge, true))) < e0.Distance(BRep_Tool::Pnt(TopExp::FirstVertex(top_edge, true))))
      top_edge.Reverse();
    // Lines and arcs offset exactly; other curves (an involute) from their exact offsets.
    TopoDS_Edge  rule_from = e;
    const auto   kind      = BRepAdaptor_Curve(e).GetType();
    if (!BRep_Tool::IsClosed(e) && kind != GeomAbs_Line && kind != GeomAbs_Circle)
    {
      const TopoDS_Edge exact = exact_offset_edge(e, top_edge, P, H, std::abs(inward), tol * 10);
      const TopoDS_Edge from  = exact.IsNull() ? TopoDS_Edge() : ruling_base(e, tol * 10);
      if (!from.IsNull())
      {
        top_edge  = exact;
        rule_from = from;
      }
    }
    sides.push_back({e, rule_from, top_edge});
  }
  return sides;
}

// A right prism standing on the neutral plane with every side face drafted (an extruded gear's half, its involute
// flanks B-splines OCCT's draft doesn't take): built directly. Its far cap is the neutral face offset inward by
// H·tan(angle) with sharp corners kept (Parasolid's drafted faces run on until they meet), each side face the ruled
// surface from its edge on the neutral plane to that edge's offset. Null when `solid` isn't such a prism.
TopoDS_Shape tapered_prism(const TopoDS_Shape& solid, const ShapeIMap& drafted, const gp_Dir& P, const gp_Pnt& O,
                           double ta, double tol, SourceMap& sources)
{
  TopoDS_Face bottom, top;
  double      H     = 0;
  int         sides = 0;
  for (TopExp_Explorer e(solid, TopAbs_FACE); e.More(); e.Next())
  {
    const TopoDS_Face   f = TopoDS::Face(e.Current());
    BRepAdaptor_Surface s(f, false);
    if (s.GetType() == GeomAbs_Plane && s.Plane().Axis().Direction().IsParallel(P, 1e-9))
    {
      const double h = gp_Vec(O, s.Plane().Location()).Dot(gp_Vec(P));
      const bool   on_neutral = std::abs(h) < tol;
      if (!(on_neutral ? bottom : top).IsNull())
        return TopoDS_Shape();
      (on_neutral ? bottom : top) = f;
      if (!on_neutral)
        H = h;
      continue;
    }
    if (!drafted.Contains(f))
      return TopoDS_Shape();
    ++sides;
  }
  if (bottom.IsNull() || top.IsNull())
    return TopoDS_Shape();
  ShapeIMap base_edges;
  TopExp::MapShapes(bottom, TopAbs_EDGE, base_edges);
  if (base_edges.Extent() != sides)
    return TopoDS_Shape();
  // A right prism: its caps alike, its sides square to them (OCCT's volume of a spline prism is 1e-4 out).
  GProp_GProps gb, gt;
  BRepGProp::SurfaceProperties(bottom, gb);
  BRepGProp::SurfaceProperties(top, gt);
  const double A = gb.Mass();
  if (std::abs(gt.Mass() - A) > 1e-5 * A)
    return TopoDS_Shape();
  for (TopExp_Explorer e(solid, TopAbs_FACE); e.More(); e.Next())
  {
    const TopoDS_Face f = TopoDS::Face(e.Current());
    if (f.IsSame(bottom) || f.IsSame(top))
      continue;
    double u0, u1, v0, v1;
    BRepTools::UVBounds(f, u0, u1, v0, v1);
    BRepGProp_Face gf(f);
    for (const double k : {0.1, 0.5, 0.9})
    {
      gp_Pnt p;
      gp_Vec nv;
      gf.Normal(u0 + (u1 - u0) * k, v0 + (v1 - v0) * (1 - k), p, nv);
      if (nv.Magnitude() > 1e-12 && std::abs(nv.Normalized().Dot(gp_Vec(P))) > 1e-9)
        return TopoDS_Shape();
    }
  }
  const double inward = H * ta;
  // The solid from its walls: each ruled from its base edge to its top, the far cap inside the tops.
  auto build = [&](const std::vector<DraftSide>& walls, SourceMap& out) -> TopoDS_Shape {
    ShapeAncMap edge_faces;
    TopExp::MapShapesAndUniqueAncestors(solid, TopAbs_EDGE, TopAbs_FACE, edge_faces);
    BRepBuilderAPI_Sewing sew(tol * 10);
    occ::handle<NCollection_HSequence<TopoDS_Shape>> top_edges(new NCollection_HSequence<TopoDS_Shape>());
    for (const DraftSide& side : walls)
    {
      fail_if_cancelled();
      const TopoDS_Edge& e = side.base;
      top_edges->Append(side.top);
      const TopoDS_Face rf = BRepFill::Face(side.rule_from, side.top);
      if (rf.IsNull())
        return TopoDS_Shape();
      const ShapeList* fs = edge_faces.Seek(e);
      if (!fs)
        return TopoDS_Shape();
      for (ShapeList::Iterator it(*fs); it.More(); it.Next())
        if (!it.Value().IsSame(bottom))
          out.Bind(rf, Source{it.Value(), (uint8_t)REL_MODIFIED});
      sew.Add(rf);
    }
    // The cap: the offset's largest loop, the others holes in it.
    const gp_Pln             cap_plane(gp_Pnt(O.XYZ() + gp_Vec(P).XYZ() * H), P);
    std::vector<TopoDS_Wire> loops;
    std::vector<double>      signed_areas;
    int                      outer = -1;
    double                   outer_area = 0;
    const occ::handle<NCollection_HSequence<TopoDS_Shape>> top_wires = ShapeAnalysis_FreeBounds::ConnectEdgesToWires(top_edges, tol * 10, false);
    for (int w = 1; !top_wires.IsNull() && w <= top_wires->Length(); ++w)
    {
      fail_if_cancelled();
      loops.push_back(TopoDS::Wire(top_wires->Value(w)));
      BRepBuilderAPI_MakeFace lf(cap_plane, loops.back(), true);
      if (!lf.IsDone())
        return TopoDS_Shape();
      GProp_GProps lg;
      BRepGProp::SurfaceProperties(lf.Face(), lg);
      signed_areas.push_back(lg.Mass());
      if (std::abs(lg.Mass()) > outer_area)
      {
        outer_area = std::abs(lg.Mass());
        outer      = (int)loops.size() - 1;
      }
    }
    if (outer < 0)
      return TopoDS_Shape();
    // The outer loop runs counter-clockwise about the cap's normal, the holes clockwise.
    auto oriented = [&](int i) {
      const bool reverse = (i == outer) == (signed_areas[i] < 0);
      return reverse ? TopoDS::Wire(loops[i].Reversed()) : loops[i];
    };
    BRepBuilderAPI_MakeFace cap(cap_plane, oriented(outer), true);
    for (int i = 0; i < (int)loops.size(); ++i)
      if (i != outer)
        cap.Add(oriented(i));
    if (!cap.IsDone())
      return TopoDS_Shape();
    ShapeFix_Face fix(cap.Face());
    fix.FixOrientation();
    fix.Perform();
    out.Bind(fix.Face(), Source{top, (uint8_t)REL_MODIFIED});
    out.Bind(bottom, Source{bottom, (uint8_t)REL_MODIFIED});
    sew.Add(bottom);
    sew.Add(fix.Face());
    sew.Perform();
    // The faces as sewn stand for the ones bound above.
    SourceMap sewn;
    for (SourceMap::Iterator it(out); it.More(); it.Next())
      sewn.Bind(sew.IsModified(it.Key()) ? sew.Modified(it.Key()) : it.Key(), it.Value());
    const TopoDS_Shape r = solid_of(sew.SewedShape());
    if (!valid_solid(r) || solid_count(r) != 1)
      return TopoDS_Shape();
    out = sewn;
    return r;
  };
  // Each edge offset on its own first; OCCT's offset of the face where that fails.
  SourceMap              built;
  TopoDS_Shape           r;
  std::vector<DraftSide> walls;
  try
  {
    walls = own_offset_sides(TopoDS::Face(bottom), P, H, inward, tol * 10);
  }
  catch (const Standard_Failure&)
  {
    walls.clear();
  }
  if ((int)walls.size() == base_edges.Extent())
    r = build(walls, built);
  if (r.IsNull())
  {
    built.Clear();
    walls = occt_offset_sides(TopoDS::Face(bottom), P, H, inward, tol);
    if ((int)walls.size() == base_edges.Extent())
      r = build(walls, built);
  }
  if (r.IsNull())
    return TopoDS_Shape();
  sources = built;
  return r;
}

} // namespace

TopoDS_Shape draft_prism_directly(const TopoDS_Shape& prism, const ShapeIMap& sides, const gp_Dir& pull,
                                  const gp_Pnt& origin, double angle, HHist& history)
{
  Bnd_Box box;
  BRepBndLib::Add(prism, box);
  const double tol = 1e-7 * (std::sqrt(box.SquareExtent()) * 4 + 1);
  SourceMap    sources;
  const TopoDS_Shape r = tapered_prism(prism, sides, pull, origin, std::tan(angle), tol, sources);
  if (!r.IsNull())
    history = shell_history(prism, r, {}, {}, sources, {});
  return r;
}

// Draft by booleans, for when BRepOffsetAPI_DraftAngle fails or builds an
// invalid solid (faces whose drafted surface vanishes: an R3 fillet drafted
// 30° over 10 mm becomes a cone that ends below the top). Parasolid's
// semantics, verified on Onshape's volumes: each face parallel to the pull
// direction moves inward by h·tan(angle) (h = height above the neutral plane),
// faces that vanish disappear and their neighbours meet. Per face, the wedge
// between it and its drafted surface is cut away (or added below the neutral
// plane). Planar faces and cylinder bands (fillets) parallel to the pull.
OpOut op_draft_wedges(const OcShape& solid_in, const OcShapeList& faces_in, P3 pull, const PlaneF& neutral,
                      double angle)
{
  // On its own copy: its Booleans change their input (GUARD-SEGV-MALLOC-DEADLOCK).
  const OwnCopy     own(solid_in);
  const OcShape&    solid = own.shape();
  const OcShapeList faces = own.subs(faces_in);
  require_non_null(solid.shape, "solid");
  if (!(std::abs(angle) < M_PI / 2.0))
    fail_invalid("draft angle must be less than 90 degrees");
  const gp_Dir P = to_dir(pull, "pull direction");
  const gp_Pnt O = to_pln(neutral).Location();
  ShapeIMap    all;
  TopExp::MapShapes(solid.shape, TopAbs_FACE, all);
  Bnd_Box box;
  BRepBndLib::Add(solid.shape, box);
  const double size = std::sqrt(box.SquareExtent()) * 4 + 1;
  const double tol  = 1e-7 * size;
  const double ta = std::tan(angle), ca = std::cos(angle), sa = std::sin(angle);
  auto         height = [&](const gp_Pnt& p) { return gp_Vec(O, p).Dot(gp_Vec(P)); };
  ShapeList    removal, addition;
  SourceMap    sources;
  {
    ShapeIMap drafted;
    for (const TopoDS_Shape& fx : faces.items)
    {
      const int i = all.FindIndex(fx);
      if (i <= 0)
        fail_invalid("face to draft is not a face of the solid");
      drafted.Add(all(i));
    }
    const TopoDS_Shape r = tapered_prism(solid.shape, drafted, P, O, ta, tol, sources);
    if (!r.IsNull())
    {
      HHist h = shell_history(solid.shape, r, {}, {}, sources, {});
      return make_result({solid.shape}, r, h.get());
    }
    sources.Clear();
  }
  for (const TopoDS_Shape& fx : faces.items)
  {
    fail_if_cancelled();
    const int i = all.FindIndex(fx);
    if (i <= 0)
      fail_invalid("face to draft is not a face of the solid");
    const TopoDS_Face f = TopoDS::Face(all(i));
    double            hmin = 1e300, hmax = -1e300;
    for (TopExp_Explorer v(f, TopAbs_VERTEX); v.More(); v.Next())
    {
      const double h = height(BRep_Tool::Pnt(TopoDS::Vertex(v.Current())));
      hmin = std::min(hmin, h);
      hmax = std::max(hmax, h);
    }
    BRepAdaptor_Surface s(f);
    if (s.GetType() == GeomAbs_Plane)
    {
      gp_Pnt q;
      gp_Dir n;
      if (!inner_point(f, q, n) || std::abs(n.Dot(P)) > 1e-7)
        fail_op("draft fallback: a face is not parallel to the pull direction");
      const double D = std::max(std::abs(hmin), std::abs(hmax)) * std::abs(ta) * 1.001 + tol;
      const gp_Pnt Q0 = q.Translated(gp_Vec(P) * -height(q));
      const gp_Dir n2(gp_Vec(n) * ca + gp_Vec(P) * sa);
      // A face bounded by lines: the prisms of a clean polygon through its vertices, on its plane (a 0.1 mm wide
      // chamfer face with 0.1 mm vertex tolerances made OCCT's common of its prism lose or double the wedge,
      // cli-draft-die).
      TopoDS_Shape base = f;
      {
        std::vector<gp_Pnt> pts;
        int                 wires = 0;
        bool                lines = true;
        for (TopExp_Explorer w(f, TopAbs_WIRE); w.More(); w.Next())
          ++wires;
        for (TopExp_Explorer x(f, TopAbs_EDGE); x.More() && lines; x.Next())
          lines = BRepAdaptor_Curve(TopoDS::Edge(x.Current())).GetType() == GeomAbs_Line;
        if (wires == 1 && lines)
          for (BRepTools_WireExplorer wx(BRepTools::OuterWire(f), f); wx.More(); wx.Next())
          {
            const gp_Pnt v = BRep_Tool::Pnt(wx.CurrentVertex());
            pts.push_back(v.Translated(gp_Vec(n) * -gp_Vec(q, v).Dot(gp_Vec(n))));
          }
        const TopoDS_Face poly = pts.size() >= 3 ? polygon_face(pts) : TopoDS_Face();
        if (!poly.IsNull())
          base = poly;
      }
      TopoDS_Shape in  = BRepPrimAPI_MakePrism(base, gp_Vec(n) * -D).Shape();
      TopoDS_Shape out = BRepPrimAPI_MakePrism(base, gp_Vec(n) * D).Shape();
      // The drafted plane's half-space as a box just big enough for the prisms (one the part's size and more
      // left a small face's wedge out: its common with a sliver's prism came back without a solid, cli-draft-die).
      Bnd_Box pb;
      BRepBndLib::Add(in, pb);
      BRepBndLib::Add(out, pb);
      double reach = 0;
      if (!pb.IsVoid())
      {
        double x0, y0, z0, x1, y1, z1;
        pb.Get(x0, y0, z0, x1, y1, z1);
        for (const double x : {x0, x1})
          for (const double y : {y0, y1})
            for (const double z : {z0, z1})
              reach = std::max(reach, Q0.Distance(gp_Pnt(x, y, z)));
      }
      const double hs = 2 * reach + tol;
      TopoDS_Shape wr = common_of(in, half_box(Q0, n2, hs));
      TopoDS_Shape wa = common_of(out, half_box(Q0, n2.Reversed(), hs));
      for (auto [w, list] : {std::pair{wr, &removal}, std::pair{wa, &addition}})
        if (!w.IsNull() && volume_of(w) > tol * tol * tol)
        {
          bind_wedge(w, f, Q0, n2, tol * 10, sources);
          list->Append(w);
        }
      continue;
    }
    if (s.GetType() != GeomAbs_Cylinder || !s.Cylinder().Axis().Direction().IsParallel(P, 1e-7))
      fail_op("draft fallback: unsupported face");
    // A cylinder band: two arcs about the axis joined by two lines.
    std::vector<TopoDS_Edge> arcs;
    int                      lines = 0;
    for (TopExp_Explorer x(f, TopAbs_EDGE); x.More(); x.Next())
    {
      BRepAdaptor_Curve c(TopoDS::Edge(x.Current()));
      if (c.GetType() == GeomAbs_Circle)
        arcs.push_back(TopoDS::Edge(x.Current()));
      else if (c.GetType() == GeomAbs_Line)
        ++lines;
    }
    const double R = s.Cylinder().Radius();
    // The band's circle, start and sweep: its first arc's, or (its rim notched, as by a hole's counterbore through it:
    // asm-infento-subs' 1dc32b Draft 1) the cylinder's over the face's angle range; the wedge over a notch lies in its
    // void.
    gp_Circ ci;
    gp_Pnt  E;
    double  sweep = 0;
    if (arcs.size() == 2 && lines == 2)
    {
      BRepAdaptor_Curve c(arcs[0]);
      ci    = c.Circle();
      E     = c.Value(c.FirstParameter());
      sweep = c.LastParameter() - c.FirstParameter();
    }
    else
    {
      double u0, u1, v0, v1;
      BRepTools::UVBounds(f, u0, u1, v0, v1);
      if (!(u1 - u0 < 2 * M_PI - 1e-9) || !(u1 > u0))
        fail_op("draft fallback: unsupported cylinder face");
      const gp_Cylinder cy = s.Cylinder();
      ci    = gp_Circ(cy.Position().Ax2(), R);
      E     = ElSLib::Value(u0, 0.0, cy);
      sweep = u1 - u0;
    }
    const gp_Vec rho = gp_Vec(ci.Location(), E).Normalized();
    gp_Pnt            q;
    gp_Dir            n;
    if (!inner_point(f, q, n))
      fail_op("draft fallback: degenerate face");
    const gp_Pnt axis_q = ci.Location().Translated(gp_Vec(P) * gp_Vec(ci.Location(), q).Dot(gp_Vec(P)));
    const double sgn    = gp_Vec(n).Dot(gp_Vec(axis_q, q)) > 0 ? 1.0 : -1.0; // convex: material at r < R
    // (r, h) in the half-plane through the arc start -> 3D.
    const double h_c = height(ci.Location());
    auto pt = [&](double r, double h) { return ci.Location().Translated(gp_Vec(P) * (h - h_c) + rho * r); };
    auto rd = [&](double h) { return R - sgn * h * ta; };
    std::vector<std::vector<std::pair<double, double>>> pieces;
    const double d0 = rd(hmin) - R, d1 = rd(hmax) - R;
    if (d0 * d1 >= 0)
      pieces.push_back({{R, hmin}, {R, hmax}, {rd(hmax), hmax}, {rd(hmin), hmin}});
    else
    {
      const double h0 = 0;
      pieces.push_back({{R, hmin}, {R, h0}, {rd(hmin), hmin}});
      pieces.push_back({{R, h0}, {R, hmax}, {rd(hmax), hmax}});
    }
    for (const auto& pc : pieces)
    {
      fail_if_cancelled();
      double rmid = 0;
      for (const auto& [r, h] : pc)
        rmid += r;
      rmid /= (double)pc.size();
      const bool removes = sgn * (rmid - R) < 0; // on the material side
      std::vector<gp_Pnt> poly;
      for (const auto& [r, h] : pc)
        poly.push_back(pt(r, h));
      poly = clip_at_axis(poly, ci.Location(), rho);
      if (poly.size() < 3 || polygon_area(poly) < tol * tol)
        continue;
      TopoDS_Face sec = polygon_face(poly);
      if (sec.IsNull())
        continue;
      BRepPrimAPI_MakeRevol mk(sec, ci.Axis(), sweep);
      if (!mk.IsDone())
        fail_op("draft fallback: revolve failed");
      TopoDS_Shape w = mk.Shape();
      // The face on the drafted cone stands for `f`.
      for (TopExp_Explorer x(w, TopAbs_FACE); x.More(); x.Next())
      {
        const bool cone = BRepAdaptor_Surface(TopoDS::Face(x.Current())).GetType() == GeomAbs_Cone;
        sources.Bind(x.Current(), Source{f, cone ? (uint8_t)REL_MODIFIED : (uint8_t)REL_GENERATED});
      }
      (removes ? removal : addition).Append(w);
    }
  }
  fail_if_cancelled();
  TopoDS_Shape       r = solid.shape;
  std::vector<HHist> chain;
  if (!removal.IsEmpty())
  {
    ShapeList args;
    args.Append(r);
    TopoDS_Shape cu_out;
    HHist        cu_hist;
    if (!quick_boolean(1, args, removal, bop_parallel(), cu_out, cu_hist))
      fail_op("draft fallback: cut failed");
    r = cu_out;
    chain.push_back(cu_hist);
  }
  if (!addition.IsEmpty())
  {
    ShapeList args;
    args.Append(r);
    TopoDS_Shape fu_out;
    HHist        fu_hist;
    if (!quick_boolean(0, args, addition, bop_parallel(), fu_out, fu_hist))
      fail_op("draft fallback: fuse failed");
    r = fu_out;
    chain.push_back(fu_hist);
  }
  fail_if_cancelled();
  ShapeUpgrade_UnifySameDomain usd(r, true, true, false);
  usd.SetLinearTolerance(1e-7);
  usd.Build();
  chain.push_back(usd.History());
  r = single_solid(usd.Shape());
  if (!valid_solid(r))
    fail_op("draft fallback gave an invalid solid");
  HHist h = shell_history(solid.shape, r, chain, chain, sources, {});
  return make_result({solid.shape}, r, h.get());
}


// The clamped cubic with `n` equal spans through the first and last of `pts` (leaving and arriving along `tangent`, if
// given), least squares over them all at the parameters `at`.
static occ::handle<Geom_BSplineCurve> fitted_cubic(const NCollection_Array1<gp_Pnt>& pts, const NCollection_Array1<double>& at, int n,
                                                   const gp_Vec* tangent)
{
  const int                  np = n + 3, last = pts.Upper();
  const double               lo = at.First(), span = (at.Last() - lo) / n;
  NCollection_Array1<double> knots(1, n + 1), flat(1, n + 7);
  NCollection_Array1<int>    mults(1, n + 1);
  for (int k = 0; k <= n; ++k)
    knots.SetValue(k + 1, k == n ? at.Last() : lo + span * k), mults.SetValue(k + 1, k == 0 || k == n ? 4 : 1);
  for (int k = 1; k <= n + 7; ++k)
    flat.SetValue(k, knots.Value(std::clamp(k - 3, 1, n + 1)));
  NCollection_Array1<gp_Pnt> poles(1, np);
  poles.SetValue(1, pts.First()), poles.SetValue(np, pts.Last());
  if (tangent != nullptr)
    poles.SetValue(2, pts.First().Translated(*tangent * (span / 3))), poles.SetValue(np - 1, pts.Last().Translated(*tangent * (-span / 3)));
  // The normal equations of the poles left nf.
  const int   from = tangent != nullptr ? 3 : 2, nf = np - 2 * (from - 1);
  if (nf < 1)
    return {};
  math_Matrix m(1, nf, 1, nf, 0.0), r(1, 3, 1, nf, 0.0), w(1, 1, 1, 4);
  for (int k = pts.Lower(); k <= last; ++k)
  {
    int first = 0;
    if (BSplCLib::EvalBsplineBasis(0, 4, flat, at.Value(k), first, w) != 0)
      return {};
    const auto is_free = [&](int i) { return i >= from && i < from + nf; };
    gp_XYZ     v       = pts.Value(k).XYZ();
    for (int i = 0; i < 4; ++i)
      if (!is_free(first + i))
        v -= poles.Value(first + i).XYZ() * w(1, i + 1);
    for (int i = 0; i < 4; ++i)
    {
      if (!is_free(first + i))
        continue;
      const int row = first + i - from + 1;
      for (int d = 1; d <= 3; ++d)
        r(d, row) += v.Coord(d) * w(1, i + 1);
      for (int j = 0; j < 4; ++j)
        if (is_free(first + j))
          m(row, first + j - from + 1) += w(1, i + 1) * w(1, j + 1);
    }
  }
  const math_Crout solver(m);
  if (!solver.IsDone())
    return {};
  math_Vector rhs(1, nf), x(1, nf);
  for (int d = 1; d <= 3; ++d)
  {
    for (int i = 1; i <= nf; ++i)
      rhs(i) = r(d, i);
    solver.Solve(rhs, x);
    for (int i = 1; i <= nf; ++i)
      poles.ChangeValue(from + i - 1).SetCoord(d, x(i));
  }
  return new Geom_BSplineCurve(poles, knots, mults, 3);
}

// Parting-line draft about curved parting edges (Parasolid's taper about a
// parting line, which OCCT's BRepOffsetAPI_DraftAngle can't do: the drafted
// face isn't a cone). Each face in `faces` is replaced by the ruled surface
// leaving its parting edges (those of `edges` it has) on the face's side,
// each ruling at `angle` to the pull in the plane of the pull and the face
// normal; positive angles lean into the material. The material between the
// face and the ruled surface is cut away (or added): a slab of the face is
// split by the ruled sheet and the pieces touching the face are the change.
OpOut op_draft_parting_curve(const OcShape& solid_in, const OcShapeList& faces_in, const OcShapeList& edges_in, P3 pull,
                             rust::Slice<const double> angles)
{
  // On its own copy: its Booleans change their input (GUARD-SEGV-MALLOC-DEADLOCK).
  const OwnCopy     own(solid_in);
  const OcShape&    solid = own.shape();
  const OcShapeList faces = own.subs(faces_in);
  const OcShapeList edges = own.subs(edges_in);
  require_non_null(solid.shape, "solid");
  if (angles.size() != faces.items.size())
    fail_invalid("one draft angle per face");
  for (double angle : angles)
    if (!(std::abs(angle) < M_PI / 2.0))
      fail_invalid("draft angle must be less than 90 degrees");
  const gp_Dir P = to_dir(pull, "pull direction");
  ShapeIMap    all;
  TopExp::MapShapes(solid.shape, TopAbs_FACE, all);
  Bnd_Box box;
  BRepBndLib::Add(solid.shape, box);
  const double size = std::sqrt(box.SquareExtent()) + 1e-3;
  const double tol  = 1e-7 * (size + 1);
  ShapeList    removal, addition;
  SourceMap    sources;
  std::vector<HHist> tool_chain;
  size_t fi = 0;
  for (const TopoDS_Shape& fx : faces.items)
  {
    const double angle = angles[fi++];
    const double ca = std::cos(angle), sa = std::sin(angle);
    const int i = all.FindIndex(fx);
    if (i <= 0)
      fail_invalid("face to draft is not a face of the solid");
    const TopoDS_Face f = TopoDS::Face(all(i));
    gp_Pnt q;
    gp_Dir qn;
    if (!inner_point(f, q, qn))
      fail_op("draft: degenerate face");
    const occ::handle<Geom_Surface> gs = BRep_Tool::Surface(f);
    // The face's reach along the pull from its parting edges: how long the
    // rulings and how thick the slab must be.
    double hmin = 1e300, hmax = -1e300;
    for (TopExp_Explorer v(f, TopAbs_VERTEX); v.More(); v.Next())
    {
      const double h = gp_Vec(gp::Origin(), BRep_Tool::Pnt(TopoDS::Vertex(v.Current()))).Dot(gp_Vec(P));
      hmin = std::min(hmin, h);
      hmax = std::max(hmax, h);
    }
    // A ruling must leave the face's far side; longer ones make a long thin
    // surface OCCT's point projection then misses. The face's extent along
    // the pull from its (tight) box.
    Bnd_Box fb;
    BRepBndLib::AddOptimal(f, fb, false, false);
    double x0, y0, z0, x1, y1, z1;
    fb.Get(x0, y0, z0, x1, y1, z1);
    for (double bx : {x0, x1})
      for (double by : {y0, y1})
        for (double bz : {z0, z1})
        {
          const double h = gp_Vec(bx, by, bz).Dot(gp_Vec(P));
          hmin = std::min(hmin, h);
          hmax = std::max(hmax, h);
        }
    const double len = (hmax - hmin) / std::max(ca, 1e-3) * 1.1 + size * 0.05 + 10 * tol;
    BRepBuilderAPI_Sewing sew(1e-6);
    int n_sheets = 0;
    for (TopExp_Explorer x(f, TopAbs_EDGE); x.More(); x.Next())
    {
      const TopoDS_Edge e = TopoDS::Edge(x.Current());
      bool parting = false;
      for (const TopoDS_Shape& pe : edges.items)
        parting |= pe.IsSame(e);
      if (!parting || BRep_Tool::Degenerated(e))
        continue;
      double a, b;
      const occ::handle<Geom_Curve> c = BRep_Tool::Curve(e, a, b);
      if (c.IsNull())
        fail_op("draft: parting edge without a curve");
      // The face's side of the edge along the pull: the face lies left of
      // the edge seen from its outward normal.
      double side;
      {
        gp_Pnt pm;
        gp_Vec tm;
        c->D1((a + b) / 2, pm, tm);
        GeomAPI_ProjectPointOnSurf pr(pm, gs);
        if (!pr.IsDone() || pr.NbPoints() == 0)
          fail_op("draft: parting edge off its face");
        double u, v;
        pr.LowerDistanceParameters(u, v);
        GeomLProp_SLProps lp(gs, u, v, 1, 1e-9);
        if (!lp.IsNormalDefined())
          fail_op("draft: no face normal on the parting edge");
        gp_Vec nm = lp.Normal();
        if (f.Orientation() == TopAbs_REVERSED)
          nm.Reverse();
        const gp_Vec into = nm.Crossed(tm) * edge_sense(e, f);
        side = into.Dot(gp_Vec(P)) >= 0 ? 1.0 : -1.0;
      }
      const bool   closed = c->IsPeriodic() && std::abs((b - a) - c->Period()) < 1e-9;
      // The draft surface's normal along the curve: perpendicular to the
      // curve, at the draft angle to the plane perpendicular to the pull
      // (live: every normal of the drafted face is), the one nearest the
      // face normal.
      const double target = side * sa;
      auto normal_at = [&](double t, gp_Vec& T) -> gp_Vec {
        gp_Pnt p;
        c->D1(t, p, T);
        if (T.Magnitude() < 1e-12)
          fail_op("draft: degenerate parting edge");
        T.Normalize();
        GeomAPI_ProjectPointOnSurf pr(p, gs);
        if (!pr.IsDone() || pr.NbPoints() == 0)
          fail_op("draft: parting edge off its face");
        double u, v;
        pr.LowerDistanceParameters(u, v);
        GeomLProp_SLProps lp(gs, u, v, 1, 1e-9);
        if (!lp.IsNormalDefined())
          fail_op("draft: no face normal on the parting edge");
        gp_Vec n = lp.Normal();
        if (f.Orientation() == TopAbs_REVERSED)
          n.Reverse();
        gp_Vec e1 = n - T * n.Dot(T);
        if (e1.Magnitude() < 1e-12)
          fail_op("draft: degenerate face normal");
        e1.Normalize();
        const gp_Vec e2 = T.Crossed(e1);
        const double pa = e1.Dot(gp_Vec(P)), pb = e2.Dot(gp_Vec(P)), rr = std::hypot(pa, pb);
        if (rr < std::abs(target) - 1e-12)
          fail_op("draft: the parting edge is too steep for the draft angle");
        const double base = std::atan2(pb, pa), dphi = std::acos(std::clamp(target / std::max(rr, 1e-300), -1.0, 1.0));
        double best = -2, phi = 0;
        for (double cand : {base + dphi, base - dphi})
          if (std::cos(cand) > best)
            best = std::cos(cand), phi = cand;
        return e1 * std::cos(phi) + e2 * std::sin(phi);
      };
      const double eps = (b - a) * 1e-4;
      // The ruling's far end at `t`: where the neighbouring tangent planes
      // meet (N × N'), leaving the curve on the face's side along the pull.
      auto far_at = [&](double t) -> gp_Pnt {
        gp_Vec       T, Tq;
        const gp_Vec Nt = normal_at(t, T);
        const double t0 = closed ? t - eps : std::max(a, t - eps), t1 = closed ? t + eps : std::min(b, t + eps);
        const gp_Vec dN = normal_at(t1, Tq) - normal_at(t0, Tq);
        gp_Vec       d  = Nt.Crossed(dN);
        if (d.Magnitude() < 1e-9 * dN.Magnitude() + 1e-15)
          d = Nt.Crossed(T); // a plane: any line in it across the curve
        d.Normalize();
        if (d.Dot(gp_Vec(P)) * side < 0)
          d.Reverse();
        return c->Value(t).Translated(d * len);
      };
      // Not periodic, even around a closed curve (OCCT's point projection
      // misses points on periodic B-spline faces); a closed curve's ends meet
      // with the same tangent.
      const int N = 128;
      occ::handle<NCollection_HArray1<gp_Pnt>> pts = new NCollection_HArray1<gp_Pnt>(1, N + 1), near_pts = new NCollection_HArray1<gp_Pnt>(1, N + 1);
      occ::handle<NCollection_HArray1<double>> prm = new NCollection_HArray1<double>(1, N + 1);
      // An open curve's sheet runs on a tenth past its ends, so that it crosses the slab: ending on the faces its ends
      // lie on (the slab's sides too) or short of them where the rulings lean, it split nothing and the whole slab went
      // (c2-parting-line-draft-parting-line's Draft 1: 154234 mm³ off, live 45232). Where the face's surface can't take
      // the curve on, its ends as they are.
      auto sample = [&](double lo, double hi) {
        for (int k = 0; k <= N; ++k)
        {
          const double t = k == N ? hi : lo + (hi - lo) * k / N;
          const double tt = closed && k == N ? lo : t; // the same point
          near_pts->SetValue(k + 1, c->Value(tt));
          pts->SetValue(k + 1, far_at(tt));
          prm->SetValue(k + 1, t);
        }
      };
      // Only at an end no other parting edge goes on from: two pieces of one closed curve (a saddle's) run on into each
      // other and the sewn sheet folds.
      auto free_end = [&](const TopoDS_Vertex& v) {
        for (TopExp_Explorer y(f, TopAbs_EDGE); y.More(); y.Next())
        {
          if (y.Current().IsSame(e))
            continue;
          bool other = false;
          for (const TopoDS_Shape& pe : edges.items)
            other |= pe.IsSame(y.Current());
          if (!other)
            continue;
          for (TopExp_Explorer w(y.Current(), TopAbs_VERTEX); w.More(); w.Next())
            if (w.Current().IsSame(v))
              return false;
        }
        return true;
      };
      TopoDS_Vertex vf, vl;
      TopExp::Vertices(TopoDS::Edge(e.Oriented(TopAbs_FORWARD)), vf, vl);
      const bool   ring = !vf.IsNull() && vf.IsSame(vl);
      const double ext  = closed || ring || c->IsPeriodic() ? 0.0 : 0.1 * (b - a);
      double       lo = vf.IsNull() || free_end(vf) ? a - ext : a, hi = vl.IsNull() || free_end(vl) ? b + ext : b;
      try
      {
        sample(lo, hi);
      }
      catch (const std::exception&)
      {
        lo = a, hi = b;
        sample(lo, hi);
      }
      // Both ends interpolated on the same parameters (the same knots), so
      // the rulings join C(t) to its far end: a degree 3 × 1 B-spline (live:
      // SPLINE, degrees 1 and 3).
      gp_Vec tn, tf;
      if (closed)
      {
        const double h = (b - a) * 1e-4;
        tn = c->DN(a, 1);
        tf = gp_Vec(far_at(a - h), far_at(a + h)) / (2 * h);
      }
      // A smooth curve: the fewest equal spans whose least-squares cubics keep within 1e-8 m of every sample.
      occ::handle<Geom_Curve> start, far_curve;
      double                  least = 1.0; // how far the last of them is off
      for (int n = 1; n <= N / 2 && start.IsNull(); n += std::min(n, 8))
      {
        const occ::handle<Geom_BSplineCurve> s0 = fitted_cubic(near_pts->Array1(), prm->Array1(), n, closed ? &tn : nullptr),
                                             s1 = fitted_cubic(pts->Array1(), prm->Array1(), n, closed ? &tf : nullptr);
        const bool both = !s0.IsNull() && !s1.IsNull();
        double     off  = both ? 0.0 : 1.0;
        for (int k = 1; both && k <= N + 1 && (off < 1e-8 || n + 8 > N / 2); ++k)
          off = std::max({off, s0->Value(prm->Value(k)).Distance(near_pts->Value(k)), s1->Value(prm->Value(k)).Distance(pts->Value(k))});
        least = off;
        if (off < 1e-8)
          start = s0, far_curve = s1;
      }
      // One of several pieces bends at their joints (a spline's rulings turn there): through every sample, without the
      // knots it doesn't need (each curve within 1e-7 m of itself at every parameter; 5e-8 for a curve that is smooth but
      // for its samples' noise, live's saddle): 128 samples left 129, and
      // c2-parting-line-draft-parting-line's Split 3 intersected each drafted face in ~48 pieces (0.8 s -> 0.3 s).
      if (start.IsNull())
      {
        GeomAPI_Interpolate ip(pts, prm, false, 1e-9), in(near_pts, prm, false, 1e-9);
        if (closed)
          in.Load(tn, tn, false), ip.Load(tf, tf, false);
        ip.Perform();
        in.Perform();
        if (!ip.IsDone() || !in.IsDone())
          fail_op("draft: ruling end curve failed");
        const auto fewer_knots = [&](const occ::handle<Geom_BSplineCurve>& cv) -> occ::handle<Geom_Curve> {
          const occ::handle<Geom_BSplineCurve> bs = occ::down_cast<Geom_BSplineCurve>(cv->Copy());
          for (int i = bs->NbKnots() - 1; i >= 2; --i)
            bs->RemoveKnot(i, 0, least < 1e-6 ? 5e-8 : 1e-7);
          return occ::handle<Geom_Curve>(bs);
        };
        far_curve = fewer_knots(ip.Curve()), start = fewer_knots(in.Curve());
      }
      TopoDS_Edge e0 = BRepBuilderAPI_MakeEdge(start, lo, hi).Edge();
      TopoDS_Edge e1 = BRepBuilderAPI_MakeEdge(far_curve, lo, hi).Edge();
      TopoDS_Face rf = BRepFill::Face(e0, e1);
      if (rf.IsNull())
        fail_op("draft: ruled face failed");
      sew.Add(rf);
      ++n_sheets;
    }
    if (n_sheets == 0)
      fail_invalid("a drafted face has no parting edge");
    sew.Perform();
    const TopoDS_Shape sheet = sew.SewedShape();
    // The slab on the side the ruled surface goes, split by the sheet.
    const double       thick = len * std::abs(sa) * 1.01 + 10 * tol;
    const TopoDS_Shape sl    = slab(f, angle > 0 ? -thick : thick, f, sources);
    if (sl.IsNull())
      fail_op("draft: slab failed");
    BRepAlgoAPI_Splitter sp;
    ShapeList sp_args, sp_tools;
    sp_args.Append(sl);
    sp_tools.Append(sheet);
    sp.SetArguments(sp_args);
    sp.SetTools(sp_tools);
    sp.SetRunParallel(bop_parallel());
    sp.Build(new_cancel_indicator()->Start());
    if (sp.HasErrors())
      fail_op("draft: split failed");
    const TopoDS_Shape pieces = sp.Shape();
    tool_chain.push_back(sp.History());
    // Pieces touching the face (a face of theirs on its surface).
    for (TopExp_Explorer z(pieces, TopAbs_SOLID); z.More(); z.Next())
    {
      const TopoDS_Shape w = z.Current();
      bool touches = false;
      for (TopExp_Explorer y(w, TopAbs_FACE); y.More() && !touches; y.Next())
      {
        gp_Pnt yp;
        gp_Dir yn;
        if (!inner_point(TopoDS::Face(y.Current()), yp, yn))
          continue;
        GeomAPI_ProjectPointOnSurf pr(yp, gs);
        touches = pr.IsDone() && pr.NbPoints() > 0 && pr.LowerDistance() < 10 * tol;
        if (touches)
        {
          BRepClass_FaceClassifier fc(f, yp, 10 * tol);
          touches = fc.State() == TopAbs_IN || fc.State() == TopAbs_ON;
        }
      }
      if (!touches || volume_of(w) < tol * tol * tol)
        continue;
      // Its faces on the ruled sheet stand for `f`.
      for (TopExp_Explorer y(w, TopAbs_FACE); y.More(); y.Next())
      {
        gp_Pnt yp;
        gp_Dir yn;
        if (!inner_point(TopoDS::Face(y.Current()), yp, yn))
          continue;
        BRepExtrema_DistShapeShape dd(BRepBuilderAPI_MakeVertex(yp).Vertex(), sheet);
        const bool on_sheet = dd.IsDone() && dd.Value() < 10 * tol;
        sources.Bind(y.Current(), Source{f, on_sheet ? (uint8_t)REL_MODIFIED : (uint8_t)REL_GENERATED});
      }
      (angle > 0 ? removal : addition).Append(w);
    }
  }
  TopoDS_Shape       r = solid.shape;
  std::vector<HHist> chain;
  if (!removal.IsEmpty())
  {
    ShapeList args;
    args.Append(r);
    TopoDS_Shape cu_out;
    HHist        cu_hist;
    if (!quick_boolean(1, args, removal, bop_parallel(), cu_out, cu_hist))
      fail_op("draft: cut failed");
    r = cu_out;
    chain.push_back(cu_hist);
  }
  if (!addition.IsEmpty())
  {
    ShapeList args;
    args.Append(r);
    TopoDS_Shape fu_out;
    HHist        fu_hist;
    if (!quick_boolean(0, args, addition, bop_parallel(), fu_out, fu_hist))
      fail_op("draft: fuse failed");
    r = fu_out;
    chain.push_back(fu_hist);
  }
  ShapeUpgrade_UnifySameDomain usd(r, true, true, false);
  usd.SetLinearTolerance(1e-7);
  // Only what the draft made merges: edges away from the drafted faces stay (a Split's line on a face the draft didn't
  // touch, c2-parting-line-draft-parting-line's y = 25 side: live 8 faces).
  {
    ShapeIMap drafted;
    for (const TopoDS_Shape& fx : faces.items)
      TopExp::MapShapes(fx, TopAbs_EDGE, drafted);
    for (TopExp_Explorer x(solid.shape, TopAbs_EDGE); x.More(); x.Next())
      if (!drafted.Contains(x.Current()))
        usd.KeepShape(x.Current());
  }
  usd.Build();
  chain.push_back(usd.History());
  r = single_solid(usd.Shape());
  if (!valid_solid(r))
    fail_op("draft about a curved parting line gave an invalid solid");
  HHist h = shell_history(solid.shape, r, chain, chain, sources, {});
  return make_result({solid.shape}, r, h.get());
}



namespace {
// A loft face: s in [0, 1] along its profiles (the way the faces go round), w along the loft (0 on the first
// profile, 1 on the last; past them the end spans continued). Two profiles: cubic x linear, ruled; more: cubic x
// cubic.
struct RuledFace
{
  TopoDS_Face                      face;
  occ::handle<Geom_BSplineSurface> s;
  bool                             ruling_in_v = true;
  double                           p0 = 0, p1 = 1; // profile-direction parameters
  double                           r0 = 0, r1 = 1; // ruling-direction parameters (r0 on the first profile)
  bool                             flip_s = false;
  double                           out = 1; // makes the normal outward
  bool                             tangent_past = false; // past its profile ends along their end tangents
};

void ruled_d1(const RuledFace& f, double s, double w, gp_Pnt& P, gp_Vec& Ds, gp_Vec& Dw)
{
  const double ss  = f.flip_s ? 1 - s : s;
  const double prm = f.p0 + (f.p1 - f.p0) * ss;
  const double r   = f.r0 + (f.r1 - f.r0) * w;
  // Past the face's ends: with Trim ends the end spans' polynomials continued (along the end tangents live (a) came
  // out 0.046 mm³ over, against 0.021 under); without, along the end tangents, as live's walls (b) and
  // c2-cov2-transform's Loft thin midplane, its outer faces within 0.0007 mm (the polynomials: 0.095 mm² short each).
  gp_Vec       Dp, Dr;
  const double plo = std::min(f.p0, f.p1), phi = std::max(f.p0, f.p1);
  if (f.tangent_past && (prm < plo || prm > phi))
  {
    const double pe = prm < plo ? plo : phi, dl = prm - pe;
    gp_Pnt       Pe;
    gp_Vec       Pu, Pv, Puu, Pvv, Puv;
    if (f.ruling_in_v)
      f.s->D2(pe, r, Pe, Pu, Pv, Puu, Pvv, Puv);
    else
      f.s->D2(r, pe, Pe, Pu, Pv, Puu, Pvv, Puv);
    const gp_Vec Pp = f.ruling_in_v ? Pu : Pv, Pr = f.ruling_in_v ? Pv : Pu;
    P  = Pe.Translated(Pp * dl);
    Dp = Pp;
    Dr = Pr + Puv * dl;
  }
  else if (f.ruling_in_v)
    f.s->D1(prm, r, P, Dp, Dr);
  else
    f.s->D1(r, prm, P, Dr, Dp);
  Ds = Dp * ((f.p1 - f.p0) * (f.flip_s ? -1.0 : 1.0));
  Dw = Dr * (f.r1 - f.r0);
}

gp_Pnt ruled_point(const RuledFace& f, double s, double w)
{
  gp_Pnt P;
  gp_Vec Ds, Dw;
  ruled_d1(f, s, w, P, Ds, Dw);
  return P;
}

bool ruled_normal(const RuledFace& f, double s, double w, gp_Vec& n)
{
  gp_Pnt P;
  gp_Vec Ds, Dw;
  ruled_d1(f, s, w, P, Ds, Dw);
  n = Ds.Crossed(Dw);
  if (n.Magnitude() < 1e-12)
    return false;
  n.Normalize();
  n *= f.out;
  return true;
}
} // namespace

// A thin loft's wall grown `t` outward along the loft sheet's normals, the faces' offsets mitred where they crease
// and trimmed to the two profile planes (Onshape's Thin loft with Trim ends, live "skasm (2026-10-31, P2
// feature-sweep Loft 8)" (a): 10 faces, the outer faces meeting along their intersections; the profiles' in-plane
// offsets lofted were 0.15 % over). Built directly (OCCT's Booleans of the offset faces took 6 s): each ruled loft
// face's offset, continued past its rulings in its tangent plane to the mitre with its neighbour's (exact for
// planes), as a B-spline through rows of its points past both planes (neighbours share their mitre columns), cut by
// the planes; the planar rings and the loft's faces close it. Without Trim ends (live (b): 16 faces) the offsets
// end at the profiles' rulings and each end is a cap ruled from the profile edge to its offset row (the wall's end
// normal to it, the top past its plane). Two-profile ruled lofts whose faces turn outward about the profiles' axis
// only; an error otherwise.
// A loft's flat side (made a plane, live 1784) as the ruled B-spline between its straight edges in `pl0` and `pl1`
// (c2-opt-loft-periodic-trim-thin's Loft 4: a square lofted to a smaller one, thin without Trim ends); null when its
// edges in the planes aren't one line each.
static occ::handle<Geom_BSplineSurface> flat_as_ruled(const TopoDS_Face& face, const gp_Pln& pl0, const gp_Pln& pl1, double tol)
{
  std::vector<std::pair<gp_Pnt, gp_Pnt>> on[2];
  for (TopExp_Explorer x(face, TopAbs_EDGE); x.More(); x.Next())
  {
    TopoDS_Vertex a, b;
    TopExp::Vertices(TopoDS::Edge(x.Current()), a, b);
    if (a.IsNull() || b.IsNull())
      return nullptr;
    const BRepAdaptor_Curve c(TopoDS::Edge(x.Current()));
    const gp_Pnt            pa = BRep_Tool::Pnt(a), pb = BRep_Tool::Pnt(b), mid = c.Value(0.5 * (c.FirstParameter() + c.LastParameter()));
    for (int k = 0; k < 2; ++k)
      if ((k ? pl1 : pl0).Distance(pa) < tol && (k ? pl1 : pl0).Distance(pb) < tol)
      {
        if (gp_Lin(pa, gp_Dir(gp_Vec(pa, pb))).Distance(mid) > tol)
          return nullptr;
        on[k].emplace_back(pa, pb);
      }
  }
  if (on[0].size() != 1 || on[1].size() != 1)
    return nullptr;
  auto [b0, b1] = on[0][0];
  auto [t0, t1] = on[1][0];
  if (b0.Distance(t0) + b1.Distance(t1) > b0.Distance(t1) + b1.Distance(t0))
    std::swap(t0, t1);
  NCollection_Array2<gp_Pnt> poles(1, 2, 1, 2);
  poles(1, 1) = b0, poles(2, 1) = b1, poles(1, 2) = t0, poles(2, 2) = t1;
  NCollection_Array1<double> knots(1, 2);
  NCollection_Array1<int>    mults(1, 2);
  knots(1) = 0, knots(2) = 1, mults(1) = mults(2) = 2;
  return new Geom_BSplineSurface(poles, knots, knots, mults, mults, 1, 1);
}

// `r`'s edges lying on `profile_edges` (within `tol`) put back on those edges' lines and circles, their faces'
// p-curves refitted: a sewn cap's iso row stood in for them. `r` unchanged when nothing moves or the result isn't valid.
static TopoDS_Shape onto_profile_curves(const TopoDS_Shape& r, const ShapeList& profile_edges, double tol)
{
  NCollection_IndexedDataMap<TopoDS_Shape, NCollection_List<TopoDS_Shape>, TopTools_ShapeMapHasher> ef;
  TopExp::MapShapesAndUniqueAncestors(r, TopAbs_EDGE, TopAbs_FACE, ef);
  occ::handle<BRepTools_ReShape> rs(new BRepTools_ReShape);
  bool                           any = false;
  for (int i = 1; i <= ef.Extent(); ++i)
  {
    const TopoDS_Edge e = TopoDS::Edge(ef.FindKey(i).Oriented(TopAbs_FORWARD));
    BRepAdaptor_Curve c(e);
    if (BRep_Tool::Degenerated(e) || c.GetType() == GeomAbs_Line || c.GetType() == GeomAbs_Circle)
      continue;
    TopoDS_Vertex v0, v1;
    TopExp::Vertices(e, v0, v1);
    if (v0.IsNull() || v1.IsNull() || v0.IsSame(v1))
      continue;
    const gp_Pnt p0 = BRep_Tool::Pnt(v0), p1 = BRep_Tool::Pnt(v1), pm = c.Value((c.FirstParameter() + c.LastParameter()) / 2);
    for (const TopoDS_Shape& g : profile_edges)
    {
      BRepAdaptor_Curve gc(TopoDS::Edge(g));
      if (gc.GetType() != GeomAbs_Line && gc.GetType() != GeomAbs_Circle)
        continue;
      const gp_Pnt g0 = gc.Value(gc.FirstParameter()), g1 = gc.Value(gc.LastParameter());
      const gp_Pnt gm = gc.Value((gc.FirstParameter() + gc.LastParameter()) / 2);
      if (!((g0.Distance(p0) < tol && g1.Distance(p1) < tol) || (g0.Distance(p1) < tol && g1.Distance(p0) < tol)) || gm.Distance(pm) > tol)
        continue;
      BRepBuilderAPI_MakeEdge mk = gc.GetType() == GeomAbs_Line
                                     ? BRepBuilderAPI_MakeEdge(TopoDS::Vertex(v0.Oriented(TopAbs_FORWARD)), TopoDS::Vertex(v1.Oriented(TopAbs_FORWARD)))
                                     : BRepBuilderAPI_MakeEdge(GC_MakeArcOfCircle(p0, gm, p1).Value(), TopoDS::Vertex(v0.Oriented(TopAbs_FORWARD)),
                                                               TopoDS::Vertex(v1.Oriented(TopAbs_FORWARD)));
      if (!mk.IsDone())
        break;
      TopoDS_Edge  ne  = mk.Edge();
      const double dev = std::max(tol, BRep_Tool::Tolerance(e));
      for (NCollection_List<TopoDS_Shape>::Iterator f(ef(i)); f.More(); f.Next())
        ShapeFix_Edge().FixAddPCurve(ne, TopoDS::Face(f.Value()), false, dev);
      BRep_Builder().UpdateEdge(ne, dev);
      rs->Replace(e, ne);
      any = true;
      break;
    }
  }
  if (!any)
    return r;
  const TopoDS_Shape out = rs->Apply(r);
  return BRepCheck_Analyzer(out).IsValid() ? out : r;
}

OpOut op_thicken_loft_out(const OcShape& sheet_in, double t_in, double t_inner_in, const PlaneF& p0, const PlaneF& p1, bool trim_ends)
{
  require_non_null(sheet_in.shape, "sheet");
  if (!(t_in >= 0 && t_inner_in >= 0 && t_in + t_inner_in > 0))
    fail_invalid("thicken loft: the wall needs a thickness");
  if (t_inner_in > 0 && trim_ends)
    fail_invalid("thicken loft: an inner offset only without Trim ends");
  const bool dbg    = std::getenv("NOSHAPE_SHELL_DEBUG") != nullptr;
  auto       t_last = std::chrono::steady_clock::now();
  auto       lap    = [&](const char* what) {
    const auto now = std::chrono::steady_clock::now();
    if (dbg)
      std::fprintf(stderr, "thicken loft: %s %.1f ms\n", what, std::chrono::duration<double, std::milli>(now - t_last).count());
    t_last = now;
  };
  // At the working scale (mm), as the other shell constructions.
  const double k = working_scale();
  ScaledInputs sc(k);
  const TopoDS_Shape sheet = sc.scale(sheet_in.shape);
  const double       t     = t_in * k, t_inner = t_inner_in * k;
  gp_Pln             pl0 = to_pln(p0), pl1 = to_pln(p1);
  pl0.SetLocation(gp_Pnt(pl0.Location().XYZ() * k));
  pl1.SetLocation(gp_Pnt(pl1.Location().XYZ() * k));
  const double tol = 1e-6;
  // The sheet's free edges (its profiles) and their middles: the axis between them.
  ShapeList free_edges;
  {
    ShapeAncMap ef;
    TopExp::MapShapesAndAncestors(sheet, TopAbs_EDGE, TopAbs_FACE, ef);
    for (int i = 1; i <= ef.Extent(); ++i)
      if (ef(i).Extent() == 1)
        free_edges.Append(ef.FindKey(i));
  }
  auto middle = [&](const gp_Pln& pl) {
    gp_XYZ sum(0, 0, 0);
    int    n = 0;
    for (const TopoDS_Shape& e : free_edges)
    {
      BRepAdaptor_Curve c(TopoDS::Edge(e));
      for (int i = 0; i < 16; ++i)
      {
        const gp_Pnt p = c.Value(c.FirstParameter() + (c.LastParameter() - c.FirstParameter()) * (i + 0.5) / 16);
        if (pl.Distance(p) < 1e-5)
        {
          sum += p.XYZ();
          ++n;
        }
      }
    }
    return n > 0 ? gp_Pnt(sum / n) : pl.Location();
  };
  const gp_Pnt c0 = middle(pl0), c1 = middle(pl1);
  if (c0.Distance(c1) < 1e-6)
    fail_invalid("thicken loft: the profiles' planes coincide");
  const gp_Lin axis(c0, gp_Dir(gp_Vec(c0, c1)));
  // The faces, ruled, with their first profile on pl0 (flat ones, without Trim ends, too: their walls planes).
  std::vector<RuledFace> fs;
  bool                   flat = false;
  for (TopExp_Explorer x(sheet, TopAbs_FACE); x.More(); x.Next())
  {
    RuledFace f;
    f.face         = TopoDS::Face(x.Current());
    f.tangent_past = !trim_ends;
    f.s    = occ::down_cast<Geom_BSplineSurface>(BRep_Tool::Surface(f.face));
    if (f.s.IsNull() && !trim_ends && BRep_Tool::Surface(f.face)->IsKind(STANDARD_TYPE(Geom_Plane)))
    {
      f.s  = flat_as_ruled(f.face, pl0, pl1, tol);
      flat = true;
    }
    if (f.s.IsNull())
      fail_op("thicken loft: a face not a ruled B-spline");
    double u0, u1, v0, v1;
    f.s->Bounds(u0, u1, v0, v1);
    // The loft's direction: the one whose ends lie in the two planes (a ruled face's linear one).
    auto spans = [&](bool in_v) {
      for (const double q : {0.25, 0.5, 0.75})
      {
        const gp_Pnt a = in_v ? f.s->Value(u0 + (u1 - u0) * q, v0) : f.s->Value(u0, v0 + (v1 - v0) * q);
        const gp_Pnt b = in_v ? f.s->Value(u0 + (u1 - u0) * q, v1) : f.s->Value(u1, v0 + (v1 - v0) * q);
        if (!((pl0.Distance(a) < tol && pl1.Distance(b) < tol) || (pl1.Distance(a) < tol && pl0.Distance(b) < tol)))
          return false;
      }
      return true;
    };
    if (spans(true))
    {
      f.ruling_in_v = true;
      f.p0 = u0, f.p1 = u1, f.r0 = v0, f.r1 = v1;
    }
    else if (spans(false))
    {
      f.ruling_in_v = false;
      f.p0 = v0, f.p1 = v1, f.r0 = u0, f.r1 = u1;
    }
    else
      fail_op("thicken loft: a face not from one profile plane to the other");
    // The first profile on pl0.
    const gp_Pnt a = ruled_point(f, 0.5, 0), b = ruled_point(f, 0.5, 1);
    if (pl0.Distance(a) > pl0.Distance(b))
      std::swap(f.r0, f.r1);
    if (pl0.Distance(ruled_point(f, 0.5, 0)) > tol || pl1.Distance(ruled_point(f, 0.5, 1)) > tol)
      fail_op("thicken loft: a face not between the profile planes");
    // Outward: away from the axis.
    gp_Vec n;
    if (!ruled_normal(f, 0.5, 0.5, n))
      fail_op("thicken loft: a degenerate face");
    const gp_Pnt m = ruled_point(f, 0.5, 0.5);
    gp_Vec       away(axis.Location().Translated(gp_Vec(axis.Direction()) * gp_Vec(axis.Location(), m).Dot(gp_Vec(axis.Direction()))), m);
    if (away.Magnitude() < 1e-9)
      fail_op("thicken loft: a face on the axis");
    if (n.Dot(away) < 0)
      f.out = -1;
    fs.push_back(f);
  }
  const int nf = (int)fs.size();
  if (nf == 0)
    fail_op("thicken loft: no faces");
  // Round order: each face's s = 1 ruling is the next one's s = 0.
  auto ruling = [&](const RuledFace& f, double s) { return std::pair{ruled_point(f, s, 0), ruled_point(f, s, 1)}; };
  auto same   = [&](const std::pair<gp_Pnt, gp_Pnt>& a, const std::pair<gp_Pnt, gp_Pnt>& b) { return a.first.Distance(b.first) < 1e-4 && a.second.Distance(b.second) < 1e-4; };
  std::vector<int>  order{0};
  std::vector<bool> used(nf, false);
  used[0] = true;
  while ((int)order.size() < nf)
  {
    const auto end  = ruling(fs[order.back()], 1);
    int        next = -1;
    for (int j = 0; j < nf && next < 0; ++j)
    {
      if (used[j])
        continue;
      if (same(ruling(fs[j], 0), end))
        next = j;
      else if (same(ruling(fs[j], 1), end))
      {
        fs[j].flip_s = true;
        next         = j;
      }
    }
    if (next < 0)
      fail_op("thicken loft: the faces don't go round");
    used[next] = true;
    order.push_back(next);
  }
  if (!same(ruling(fs[order.back()], 1), ruling(fs[order[0]], 0)))
    fail_op("thicken loft: the faces don't close round");
  // Every face's normals within a half-turn of each other along its profile, outward.
  for (const RuledFace& f : fs)
    for (int i = 0; i <= 8; ++i)
      for (const double w : {0.0, 0.5, 1.0})
      {
        gp_Vec n, n0;
        if (!ruled_normal(f, i / 8.0, w, n) || !ruled_normal(f, 0.5, w, n0) || n.Dot(n0) < 0.05)
          fail_op("thicken loft: a face not convex about the axis");
      }
  // The mitre between face a (its s = 1) and face b (its s = 0) at w: on both tangent planes, t off each.
  auto mitre = [&](const RuledFace& a, const RuledFace& b, double w, gp_Pnt& m) {
    gp_Vec na, nb;
    if (!ruled_normal(a, 1, w, na) || !ruled_normal(b, 0, w, nb))
      return false;
    const double c = na.Dot(nb);
    if (c < -0.9)
      return false;
    // Convex (or tangent) creases only between the profiles: b's side goes back from a's tangent plane. (Past
    // them, cut away by the planes, a tangent end's crease continued may turn a little the other way.)
    gp_Pnt P;
    gp_Vec Ds, Dw;
    ruled_d1(b, 0, w, P, Ds, Dw);
    if (w >= 0 && w <= 1 && Ds.Dot(na) > 1e-6 * Ds.Magnitude())
      return false;
    m = ruled_point(a, 1, w).Translated((na + nb) * (t / (1 + c)));
    return true;
  };
  lap("faces");
  // Rows past both planes: the plane's distance along the rulings, plus a margin.
  // Rows along the rulings, points along each row (by length: dense samples 6 times as many, evenly spaced
  // points keep the iso-parametric interpolation from waving; the fit is checked below).
  const int J = 24, N = 40, K = 6 * N;
  const double margin = 2 * t / c0.Distance(c1) + 0.02;
  const double wlo = trim_ends ? -margin : 0.0, whi = trim_ends ? 1 + margin : 1.0;
  // Where the faces' offsets, continued past their rulings (the profile curves' end spans continued), meet: for
  // face `f`'s row w, its s there and the other face's (s, w) (Newton from the tangent planes' mitre); faces
  // tangent at the crease meet on its offset.
  // The offset being built: `d` along the normals (the inside's, Thickness 2: negative; the creases concave
  // there, the offsets meet before them).
  double d         = t;
  auto   offset_pt = [&](const RuledFace& f, double s, double w) {
    gp_Vec n;
    ruled_normal(f, s, w, n);
    return ruled_point(f, s, w).Translated(n * d);
  };
  // `f_end`: f's side at the crease (1: its s = 1 end), the other face's the opposite.
  auto meet = [&](const RuledFace& f, double f_end, const RuledFace& o, double w, double& sf) {
    gp_Vec nf, no;
    if (!ruled_normal(f, f_end, w, nf) || !ruled_normal(o, 1 - f_end, w, no))
      return false;
    const double c = nf.Dot(no);
    if (c > 1 - 1e-12)
    {
      sf = f_end;
      return true;
    }
    if (c < -0.9)
      return false;
    // Start: the tangent planes' mitre, its distance along each face's profile direction.
    const gp_Pnt Q  = ruled_point(f, f_end, w);
    const gp_Pnt M0 = Q.Translated((nf + no) * (d / (1 + c)));
    gp_Pnt       P;
    gp_Vec       Dsf, Dwf, Dso, Dwo;
    ruled_d1(f, f_end, w, P, Dsf, Dwf);
    ruled_d1(o, 1 - f_end, w, P, Dso, Dwo);
    double x[3] = {f_end + gp_Vec(Q, M0).Dot(Dsf) / Dsf.SquareMagnitude(), (1 - f_end) + gp_Vec(Q, M0).Dot(Dso) / Dso.SquareMagnitude(), w};
    auto   G    = [&](const double* y) { return gp_Vec(offset_pt(o, y[1], y[2]), offset_pt(f, y[0], w)); };
    for (int it = 0; it < 50; ++it)
    {
      const gp_Vec g = G(x);
      if (g.Magnitude() < 1e-10)
      {
        sf = x[0];
        return true;
      }
      gp_Mat J;
      for (int c2 = 0; c2 < 3; ++c2)
      {
        double       a[3] = {x[0], x[1], x[2]}, b[3] = {x[0], x[1], x[2]};
        const double h    = 1e-6;
        a[c2] += h;
        b[c2] -= h;
        const gp_Vec d = (G(a) - G(b)) / (2 * h);
        J.SetCol(c2 + 1, d.XYZ());
      }
      if (std::abs(J.Determinant()) < 1e-300)
        return false;
      const gp_XYZ dx = J.Inverted() * g.XYZ();
      x[0] -= dx.X();
      x[1] -= dx.Y();
      x[2] -= dx.Z();
    }
    return false;
  };
  // Face by face (in `order`), the offset `dist` between its mitres with its neighbours'.
  auto offsets = [&](double dist) {
    d = dist;
    std::vector<std::vector<double>> s_lo(nf, std::vector<double>(J + 1)), s_hi(nf, std::vector<double>(J + 1));
    for (int i = 0; i < nf; ++i)
      for (int j = 0; j <= J; ++j)
      {
        const double w = wlo + (whi - wlo) * j / J;
        gp_Pnt       m;
        if (w >= 0 && w <= 1 && !mitre(fs[order[i]], fs[order[(i + 1) % nf]], w, m))
          fail_op("thicken loft: a crease not convex");
        if (!meet(fs[order[i]], 1, fs[order[(i + 1) % nf]], w, s_hi[i][j]) || !meet(fs[order[i]], 0, fs[order[(i + nf - 1) % nf]], w, s_lo[i][j]))
          fail_op("thicken loft: the offsets' mitre not found");
      }
    std::vector<TopoDS_Face> faces;
    for (int i = 0; i < nf; ++i)
    {
      const RuledFace&           f = fs[order[i]];
      NCollection_Array2<gp_Pnt> grid(1, N + 1, 1, J + 1);
      for (int j = 0; j <= J; ++j)
      {
        const double w = wlo + (whi - wlo) * j / J;
        // The row: the face's offset from one mitre to the other, by length along it.
        const double        a = s_lo[i][j], b = s_hi[i][j];
        std::vector<gp_Pnt> dense;
        for (int q = 0; q <= K; ++q)
          dense.push_back(offset_pt(f, a + (b - a) * q / K, w));
        std::vector<double> len(dense.size(), 0.0);
        for (size_t q = 1; q < dense.size(); ++q)
          len[q] = len[q - 1] + dense[q - 1].Distance(dense[q]);
        for (int c = 0; c <= N; ++c)
        {
          const double L = len.back() * c / N;
          size_t       q = 1;
          while (q + 1 < len.size() && len[q] < L)
            ++q;
          const double u = len[q] - len[q - 1] > 0 ? (L - len[q - 1]) / (len[q] - len[q - 1]) : 0.0;
          grid(c + 1, j + 1) = offset_pt(f, a + (b - a) * (q - 1 + u) / K, w);
        }
      }
      GeomAPI_PointsToBSplineSurface fit;
      fit.Interpolate(grid, Approx_IsoParametric);
      if (!fit.IsDone())
        fail_op("thicken loft: an outer face not fitted");
      {
        // The fit against exact offset points half-way between the data rows (every third), along each.
        double                     worst = 0;
        double                     fu0, fu1, fv0, fv1;
        fit.Surface()->Bounds(fu0, fu1, fv0, fv1);
        // (A local search from the point's place in the iso-parametric grid: a global projector's set-up cost
        // 100 ms a face.)
        const GeomAdaptor_Surface ad(fit.Surface());
        Extrema_GenLocateExtPS     loc(ad);
        for (int j = 1; j < J; j += 3)
        {
          const double w = wlo + (whi - wlo) * (j + 0.5) / J;
          const double a = 0.5 * (s_lo[i][j] + s_lo[i][j + 1]), b = 0.5 * (s_hi[i][j] + s_hi[i][j + 1]);
          for (int q = 1; q < 8; ++q)
          {
            loc.Perform(offset_pt(f, a + (b - a) * q / 8.0, w), fu0 + (fu1 - fu0) * q / 8.0, fv0 + (fv1 - fv0) * (j + 0.5) / J);
            worst = std::max(worst, loc.IsDone() ? std::sqrt(loc.SquareDistance()) : 1.0);
          }
        }
        if (dbg)
          std::fprintf(stderr, "thicken loft: face %d fit within %g\n", i, worst);
        if (worst > 1e-5)
          fail_op("thicken loft: an outer face not fitted closely");
      }
      faces.push_back(BRepBuilderAPI_MakeFace(fit.Surface(), tol).Face());
    }
    return faces;
  };
  const std::vector<TopoDS_Face> outer = t > 0 ? offsets(t) : std::vector<TopoDS_Face>();
  const std::vector<TopoDS_Face> inner = t_inner > 0 ? offsets(-t_inner) : std::vector<TopoDS_Face>();
  lap("outer faces");
  if (!trim_ends)
  {
    // The ends: per face and profile, ruled from the inside's row there (the profile edge, or the inner offset's
    // row) to the outside's (the outer offset's row, or the profile edge when the wall is all inside: flipped),
    // their starts matched; neighbouring caps meet on the line between the two sides' mitre points.
    BRepBuilderAPI_Sewing sew(1e-5);
    for (int i = 0; i < nf; ++i)
    {
      const RuledFace& f = fs[order[i]];
      sew.Add(inner.empty() ? f.face : inner[(size_t)i]);
      sew.Add(outer.empty() ? f.face : outer[(size_t)i]);
      // Side `faces`' row at the first (`first`) or last profile.
      auto end_row = [&](const std::vector<TopoDS_Face>& faces, bool first) -> occ::handle<Geom_Curve> {
        if (faces.empty())
        {
          // The profile edge: the face's iso at the profile's ruling parameter (the edges' own curves carry the
          // working scale in their location, which OCCT applies to the curve but not to its parameters).
          const double r = first ? f.r0 : f.r1;
          return new Geom_TrimmedCurve(f.ruling_in_v ? f.s->VIso(r) : f.s->UIso(r), f.p0, f.p1);
        }
        const occ::handle<Geom_Surface> os = BRep_Tool::Surface(faces[(size_t)i]);
        double                          u0, u1, v0, v1;
        os->Bounds(u0, u1, v0, v1);
        return new Geom_TrimmedCurve(os->VIso(first ? v0 : v1), u0, u1);
      };
      for (const bool first : {true, false})
      {
        occ::handle<Geom_Curve> in = end_row(inner, first), out = end_row(outer, first);
        const gp_Pnt            o0 = out->Value(out->FirstParameter());
        if (in->Value(in->FirstParameter()).Distance(o0) > in->Value(in->LastParameter()).Distance(o0))
          in = in->Reversed();
        const TopoDS_Face cap = BRepFill::Face(BRepBuilderAPI_MakeEdge(in).Edge(), BRepBuilderAPI_MakeEdge(out).Edge());
        if (cap.IsNull())
          fail_op("thicken loft: an end cap failed");
        sew.Add(cap);
      }
    }
    sew.Perform();
    lap("sewn");
    TopoDS_Shell shell;
    int          shells = 0;
    for (TopExp_Explorer x(sew.SewedShape(), TopAbs_SHELL); x.More(); x.Next(), ++shells)
      shell = TopoDS::Shell(x.Current());
    if (dbg)
      std::fprintf(stderr, "thicken loft: %d shells, closed %d, free edges %d\n", shells, shells == 1 && BRep_Tool::IsClosed(shell), sew.NbFreeEdges());
    if (shells != 1 || !BRep_Tool::IsClosed(shell))
      fail_op("thicken loft: the wall not closed");
    BRepBuilderAPI_MakeSolid ms(shell);
    TopoDS_Solid             r = TopoDS::Solid(ms.Shape());
    BRepLib::OrientClosedSolid(r);
    if (dbg)
    {
      BRepCheck_Analyzer an(r);
      std::fprintf(stderr, "thicken loft: valid %d, volume %g\n", an.IsValid(), volume_of(r));
      for (TopExp_Explorer x(r, TopAbs_FACE); x.More(); x.Next())
      {
        GProp_GProps g;
        BRepGProp::SurfaceProperties(x.Current(), g);
        Bnd_Box bb;
        BRepBndLib::AddOptimal(x.Current(), bb, false, false);
        double x0, y0, z0, x1, y1, z1;
        bb.Get(x0, y0, z0, x1, y1, z1);
        std::fprintf(stderr, "  face area %.7f box (%.6f %.6f %.6f)-(%.6f %.6f %.6f)\n", g.Mass(), x0, y0, z0, x1, y1, z1);
      }
    }
    if (!BRepCheck_Analyzer(r).IsValid())
      fail_op("thicken loft: the wall came out invalid");
    lap("solid");
    // (All inside, flipped: the loft's faces are the outside, its profile edges lines and arcs, as live's 4 circle and
    // 8 line edges of c2-cov2-transform-curvepattern-split-moveface-draft-loft's Loft thin flip wall.)
    TopoDS_Shape out = outer.empty() ? onto_profile_curves(r, free_edges, 1e-5) : TopoDS_Shape(r);
    r = TopoDS::Solid(out);
    HHist        planes;
    if (flat && !planar_sides(r, out, planes))
      out = r;
    HHist h;
    return make_result({sheet_in.shape}, sc.unscale(out, h), nullptr);
  }
  // The outer faces cut by the planes: the pieces between.
  BRepBuilderAPI_Sewing tube_sew(1e-5);
  for (const TopoDS_Face& f : outer)
    tube_sew.Add(f);
  tube_sew.Perform();
  const TopoDS_Shape tube = tube_sew.SewedShape();
  Bnd_Box            box;
  BRepBndLib::Add(tube, box);
  const double       big  = std::sqrt(box.SquareExtent()) * 2;
  const TopoDS_Face  f0   = BRepBuilderAPI_MakeFace(pl0, -big, big, -big, big).Face();
  const TopoDS_Face  f1   = BRepBuilderAPI_MakeFace(pl1, -big, big, -big, big).Face();
  BRepAlgoAPI_Splitter sp;
  ShapeList          args, tools;
  args.Append(tube);
  tools.Append(f0);
  tools.Append(f1);
  sp.SetArguments(args);
  sp.SetTools(tools);
  sp.Build();
  if (sp.HasErrors())
    fail_op("thicken loft: the outer faces not cut");
  const gp_Vec up0(gp_Vec(c0, c1)), up1(gp_Vec(c1, c0));
  auto         between = [&](const gp_Pnt& p) { return gp_Vec(c0, p).Dot(up0) > 0 && gp_Vec(c1, p).Dot(up1) > 0; };
  BRepBuilderAPI_Sewing     sew(1e-5);
  std::vector<TopoDS_Shape> kept;
  for (TopExp_Explorer x(sp.Shape(), TopAbs_FACE); x.More(); x.Next())
  {
    gp_Pnt p;
    gp_Dir n;
    if (inner_point(TopoDS::Face(x.Current()), p, n) && between(p))
    {
      sew.Add(x.Current());
      kept.push_back(x.Current());
    }
  }
  if ((int)kept.size() != nf)
    fail_op("thicken loft: the outer faces cut wrong");
  lap("cut by the planes");
  // The rings: each plane's section of the outer faces less the profile there.
  for (const gp_Pln& pl : {pl0, pl1})
  {
    // The pieces' edges on the plane (shared with them), round the profile's.
    occ::handle<NCollection_HSequence<TopoDS_Shape>> es = new NCollection_HSequence<TopoDS_Shape>(), ws, ps = new NCollection_HSequence<TopoDS_Shape>(), pws;
    for (const TopoDS_Shape& piece : kept)
      for (TopExp_Explorer x(piece, TopAbs_EDGE); x.More(); x.Next())
      {
        BRepAdaptor_Curve c(TopoDS::Edge(x.Current()));
        const double      a = c.FirstParameter(), b = c.LastParameter();
        if (pl.Distance(c.Value(a)) < 1e-5 && pl.Distance(c.Value(0.5 * (a + b))) < 1e-5 && pl.Distance(c.Value(b)) < 1e-5)
        {
          es->Append(x.Current());
          if (dbg && c.GetType() == GeomAbs_BSplineCurve)
            std::fprintf(stderr, "thicken loft: a ring edge of %d poles\n", c.NbPoles());
        }
      }
    ShapeAnalysis_FreeBounds::ConnectEdgesToWires(es, 1e-5, true, ws);
    for (const TopoDS_Shape& e : free_edges)
    {
      BRepAdaptor_Curve c(TopoDS::Edge(e));
      if (pl.Distance(c.Value(0.5 * (c.FirstParameter() + c.LastParameter()))) < tol)
        ps->Append(e);
    }
    ShapeAnalysis_FreeBounds::ConnectEdgesToWires(ps, 1e-5, true, pws);
    if (ws->Length() != 1 || pws->Length() != 1)
      fail_op("thicken loft: a plane's ring not one loop round one profile");
    BRepBuilderAPI_MakeFace mf(pl, TopoDS::Wire(ws->Value(1)), true);
    mf.Add(TopoDS::Wire(pws->Value(1)));
    if (!mf.IsDone())
      fail_op("thicken loft: a ring failed");
    ShapeFix_Face fix(mf.Face());
    fix.FixOrientation();
    fix.Perform();
    sew.Add(fix.Face());
    lap("ring");
  }
  for (const RuledFace& f : fs)
    sew.Add(f.face);
  sew.Perform();
  lap("sewn");
  TopoDS_Shell shell;
  int          shells = 0;
  for (TopExp_Explorer x(sew.SewedShape(), TopAbs_SHELL); x.More(); x.Next(), ++shells)
    shell = TopoDS::Shell(x.Current());
  if (shells != 1)
    fail_op("thicken loft: the wall not closed");
  BRepBuilderAPI_MakeSolid ms(shell);
  TopoDS_Solid             r = TopoDS::Solid(ms.Shape());
  BRepLib::OrientClosedSolid(r);
  lap("oriented");
  const bool valid = BRepCheck_Analyzer(r).IsValid();
  lap("checked");
  if (!valid)
    fail_op("thicken loft: the wall came out invalid");
  lap("solid");
  TopoDS_Shape out = r;
  HHist        planes;
  if (flat && !planar_sides(r, out, planes))
    out = r;
  HHist h;
  return make_result({sheet_in.shape}, sc.unscale(out, h), nullptr);
}

} // namespace noshape
