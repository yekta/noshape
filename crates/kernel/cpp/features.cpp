// Feature operations: prism, revolve, sweep, loft, thicken, shell, fillet,
// chamfer, draft, defeaturing, offsets, sewing, filling, rib.
#include "internal.hpp"
#include <map>
#include <array>
#include <cstring>
#include <optional>
#include <tuple>
#include <gp_Cylinder.hxx>
#include <gp_Lin.hxx>
#include <gp_Quaternion.hxx>
#include <GeomLib_IsPlanarSurface.hxx>
#include <NCollection_Array2.hxx>
#include <BRepBuilderAPI_MakeFace.hxx>
#include <BRepBuilderAPI_MakePolygon.hxx>
#include <BRepClass3d_SolidClassifier.hxx>
#include <BRepClass_FaceClassifier.hxx>
#include <Precision.hxx>
#include <ShapeFix_Edge.hxx>
#include <BRepBuilderAPI_Copy.hxx>
#include <Geom_SurfaceOfLinearExtrusion.hxx>
#include <ShapeUpgrade_ShapeDivideClosed.hxx>

#include <BRepAdaptor_Surface.hxx>
#include <BRepLProp_SLProps.hxx>
#include <BRepGProp.hxx>
#include <GProp_GProps.hxx>
#include <BRepAlgoAPI_Cut.hxx>
#include <BRepAlgoAPI_Common.hxx>
#include <BRepAlgoAPI_Defeaturing.hxx>
#include <BOPAlgo_Alerts.hxx>
#include <ShapeFix_Shell.hxx>
#include <BRepAlgoAPI_Splitter.hxx>
#include <BRepBndLib.hxx>
#include <NCollection_HArray1.hxx>
#include <BRepBuilderAPI_MakeEdge.hxx>
#include <GeomAPI_Interpolate.hxx>
#include <Geom2dAPI_Interpolate.hxx>
#include <GCPnts_AbscissaPoint.hxx>
#include <BRepAdaptor_CompCurve.hxx>
#include <BRepBuilderAPI_MakeSolid.hxx>
#include <BRepBuilderAPI_MakeWire.hxx>
#include <BRepBuilderAPI_Sewing.hxx>
#include <BRepBuilderAPI_Transform.hxx>
#include <BRepFeat_MakeLinearForm.hxx>
#include <BRepFilletAPI_MakeChamfer.hxx>
#include <BRepFilletAPI_MakeFillet.hxx>
#include <ChFi3d.hxx>
#include <algorithm>
#include <limits>
#include <GeomAPI_ProjectPointOnSurf.hxx>
#include <ElCLib.hxx>
#include <ElSLib.hxx>
#include <gp_Circ2d.hxx>
#include <ShapeBuild_ReShape.hxx>
#include <GeomAPI_PointsToBSpline.hxx>
#include <Geom_SphericalSurface.hxx>
#include <Geom_Circle.hxx>
#include <gp_Torus.hxx>
#include <BRepPrimAPI_MakeBox.hxx>
#include <BRepPrimAPI_MakeSphere.hxx>
#include <GC_MakeArcOfCircle.hxx>
#include <GeomAPI_ProjectPointOnCurve.hxx>
#include <BRepLib.hxx>
#include <math_Vector.hxx>
#include <math_Matrix.hxx>
#include <math_Jacobi.hxx>
#include <math_Gauss.hxx>
#include <BSplCLib.hxx>
#include <GeomConvert_CurveToAnaCurve.hxx>
#include <GeomConvert_SurfToAnaSurf.hxx>
#include <GeomProjLib.hxx>
#include <Geom2dAPI_PointsToBSpline.hxx>
#include <ShapeAnalysis_Edge.hxx>
#include <TopAbs.hxx>
#include <BRepLib_FindSurface.hxx>
#include <BRepOffsetAPI_DraftAngle.hxx>
#include <BRepOffsetAPI_MakeFilling.hxx>
#include <GeomAdaptor_Surface.hxx>
#include <Geom2dAdaptor_Curve.hxx>
#include <Adaptor3d_CurveOnSurface.hxx>
#include <GeomFill_BoundWithSurf.hxx>
#include <GeomFill_ConstrainedFilling.hxx>
#include <GeomAPI_PointsToBSplineSurface.hxx>
#include <BRepOffsetAPI_MakeOffsetShape.hxx>
#include <BRepOffsetAPI_MakePipe.hxx>
#include <BRepOffsetAPI_MakePipeShell.hxx>
#include <gp_Pln.hxx>
#include <TopTools_HSequenceOfShape.hxx>
#include <ShapeAnalysis_FreeBounds.hxx>
#include <ShapeFix_Face.hxx>
#include <ShapeAnalysis.hxx>
#include <BRepAlgoAPI_Section.hxx>
#include <BRepOffsetAPI_MakeThickSolid.hxx>
#include <BRepOffsetAPI_ThruSections.hxx>
#include <ShapeFix_ShapeTolerance.hxx>
#include <ShapeBuild_Edge.hxx>
#include <BRepBuilderAPI_MakeVertex.hxx>
#include <BRepExtrema_DistShapeShape.hxx>
#include <OSD_Parallel.hxx>
#include <Geom2d_Circle.hxx>
#include <Geom2d_Line.hxx>
#include <Geom_ConicalSurface.hxx>
#include <Geom_CylindricalSurface.hxx>
#include <Geom_ToroidalSurface.hxx>
#include <GeomLProp_SLProps.hxx>
#include <GeomConvert_ApproxCurve.hxx>
#include <GeomFill_Generator.hxx>
#include <Geom_BSplineCurve.hxx>
#include <Geom_BezierCurve.hxx>
#include <Geom_BSplineSurface.hxx>
#include <BRepOffset_MakeOffset.hxx>
#include <BRepPrimAPI_MakeCylinder.hxx>
#include <memory>
#include <BRepAlgoAPI_Fuse.hxx>
#include <ShapeUpgrade_UnifySameDomain.hxx>
#include <BRepFeat_SplitShape.hxx>
#include <Geom_RectangularTrimmedSurface.hxx>
#include <ShapeAnalysis_Curve.hxx>
#include <GeomAdaptor_Curve.hxx>
#include <BRepPrimAPI_MakeCone.hxx>
#include <BRepPrimAPI_MakePrism.hxx>
#include <BRepOffsetAPI_MakeOffset.hxx>
#include <BRepPrimAPI_MakeRevol.hxx>
#include <BRepTools.hxx>
#include <gp_Mat.hxx>
#include <GeomAPI_IntCS.hxx>
#include <Geom_Line.hxx>
#include <BRepTopAdaptor_FClass2d.hxx>
#include <BRepTools_ReShape.hxx>
#include <TopoDS_Iterator.hxx>
#include <BRepTools_WireExplorer.hxx>
#include <BRep_Builder.hxx>
#include <BRep_TFace.hxx>
#include <BRep_CurveRepresentation.hxx>
#include <BRep_TEdge.hxx>
#include <BRep_TVertex.hxx>
#include <BRep_Tool.hxx>
#include <Bnd_Box.hxx>
#include <Geom_Plane.hxx>
#include <Law_Linear.hxx>
#include <NCollection_Array1.hxx>
#include <ShapeFix_FixSmallFace.hxx>
#include <ShapeFix_Solid.hxx>
#include <ShapeFix_Shape.hxx>
#include <BRepCheck_Analyzer.hxx>
#include <BRepTools_Modification.hxx>
#include <BRepTools_Modifier.hxx>
#include <Geom_OffsetSurface.hxx>
#include <GeomAPI_IntSS.hxx>
#include <Extrema_ExtCC.hxx>
#include <Extrema_POnCurv.hxx>
#include <Adaptor3d_Curve.hxx>
#include <BRepAdaptor_Curve.hxx>
#include <GCPnts_UniformAbscissa.hxx>
#include <gp_Ax3.hxx>
#include <TColgp_Array1OfPnt.hxx>
#include <Geom2d_TrimmedCurve.hxx>
#include <Geom2d_BSplineCurve.hxx>
#include <Geom2dConvert.hxx>
#include <GeomConvert.hxx>
#include <GeomConvert_CompCurveToBSplineCurve.hxx>
#include <Geom_TrimmedCurve.hxx>
#include <GeomAdaptor_Curve.hxx>
#include <TopExp_Explorer.hxx>
#include <TopoDS_Compound.hxx>
#include <TopoDS_Shell.hxx>
#include <TopoDS_Solid.hxx>
#include <gp_Ax1.hxx>
#include <gp_Pnt2d.hxx>
#include <gp_Trsf2d.hxx>
#include <Geom2d_Curve.hxx>
#include <gp_Trsf.hxx>

namespace noshape {

namespace {

using HHist = occ::handle<BRepTools_History>;

template <class Algo>
HHist history_of(const std::vector<TopoDS_Shape>& args, Algo& algo)
{
  return new BRepTools_History(to_list(args), algo);
}

// Merge `next` into `acc` (acc may be null -> becomes next).
void merge_into(HHist& acc, const HHist& next)
{
  if (acc.IsNull())
    acc = next;
  else
    acc->Merge(next);
}

void check_sweepable(const TopoDS_Shape& s)
{
  require_non_null(s, "profile");
  switch (s.ShapeType())
  {
    case TopAbs_FACE:
    case TopAbs_WIRE:
    case TopAbs_EDGE:
    case TopAbs_VERTEX:
    case TopAbs_SHELL:
    case TopAbs_COMPOUND:
      return;
    default:
      fail_invalid("profile must be a face, shell, wire, edge, vertex or compound of those");
  }
}

// Planar profile plane (for draft neutral plane etc.).
bool profile_plane(const TopoDS_Shape& s, gp_Pln& out)
{
  BRepLib_FindSurface fs(s, 1e-6, true);
  if (!fs.Found())
    return false;
  occ::handle<Geom_Plane> pl = occ::down_cast<Geom_Plane>(fs.Surface());
  if (pl.IsNull())
    return false;
  out = pl->Pln();
  if (!fs.Location().IsIdentity())
    out.Transform(fs.Location().Transformation());
  return true;
}

double bbox_diag(const std::vector<TopoDS_Shape>& shapes)
{
  Bnd_Box b;
  for (const auto& s : shapes)
    if (!s.IsNull())
      BRepBndLib::Add(s, b, false);
  if (b.IsVoid())
    return 1.0;
  return std::sqrt(b.SquareExtent());
}

TopoDS_Edge first_adjacent_face_edge_check(const TopoDS_Shape& s, const TopoDS_Shape& e,
                                           const char* what)
{
  const TopoDS_Edge& edge = as_edge(e, what);
  ShapeIMap          m;
  TopExp::MapShapes(s, TopAbs_EDGE, m);
  if (!m.Contains(edge))
    fail_invalid(std::string(what) + " does not belong to the shape");
  return edge;
}

void check_faces_in(const TopoDS_Shape& s, const std::vector<TopoDS_Shape>& faces)
{
  ShapeIMap m;
  TopExp::MapShapes(s, TopAbs_FACE, m);
  for (const auto& f : faces)
  {
    as_face(f, "face");
    if (!m.Contains(f))
      fail_invalid("face does not belong to the shape");
  }
}

TopoDS_Wire outer_or_wire(const TopoDS_Shape& s, const char* what)
{
  require_non_null(s, what);
  if (s.ShapeType() == TopAbs_FACE)
    return BRepTools::OuterWire(TopoDS::Face(s));
  return as_wire(s, what);
}

int count_wires(const TopoDS_Shape& f)
{
  int n = 0;
  for (TopExp_Explorer e(f, TopAbs_WIRE); e.More(); e.Next())
    ++n;
  return n;
}

// Rebuild a closed wire so that it starts at the vertex closest to `p`.
TopoDS_Wire rotate_wire_start(const TopoDS_Wire& w, const gp_Pnt& p)
{
  std::vector<TopoDS_Edge>   edges;
  std::vector<TopoDS_Vertex> starts;
  for (BRepTools_WireExplorer ex(w); ex.More(); ex.Next())
  {
    edges.push_back(ex.Current());
    starts.push_back(ex.CurrentVertex());
  }
  if (edges.size() < 2)
    return w;
  size_t best = 0;
  double bd   = 1e300;
  for (size_t i = 0; i < starts.size(); ++i)
  {
    double d = BRep_Tool::Pnt(starts[i]).Distance(p);
    if (d < bd)
    {
      bd   = d;
      best = i;
    }
  }
  if (best == 0)
    return w;
  BRepBuilderAPI_MakeWire mk;
  for (size_t k = 0; k < edges.size(); ++k)
    mk.Add(edges[(best + k) % edges.size()]);
  if (!mk.IsDone())
    return w;
  TopoDS_Wire r = mk.Wire();
  r.Orientation(w.Orientation() == TopAbs_REVERSED ? TopAbs_FORWARD : TopAbs_FORWARD);
  return r;
}

std::vector<TopoDS_Shape> images_vec(const HHist& h, const TopoDS_Shape& s)
{
  std::vector<TopoDS_Shape> v;
  ShapeList                 l = images_of(h, s);
  for (ShapeList::Iterator it(l); it.More(); it.Next())
    v.push_back(it.Value());
  return v;
}

// History of a BRepTools_Modifier-based algorithm (DraftAngle, GTransform):
// every input sub-shape maps to ModifiedShape(s).
template <class Algo>
HHist modifier_history(const TopoDS_Shape& input, Algo& algo)
{
  HHist h = new BRepTools_History();
  for (TopAbs_ShapeEnum k : {TopAbs_SOLID, TopAbs_FACE, TopAbs_EDGE, TopAbs_VERTEX})
  {
    ShapeIMap m;
    TopExp::MapShapes(input, k, m);
    for (int i = 1; i <= m.Extent(); ++i)
    {
      TopoDS_Shape r;
      try
      {
        r = algo.ModifiedShape(m(i));
      }
      catch (const Standard_Failure&)
      {
        continue;
      }
      if (!r.IsNull() && !r.IsSame(m(i)) && r.ShapeType() == k)
        h->AddModified(m(i), r);
    }
  }
  return h;
}

ShapeList single(const TopoDS_Shape& s)
{
  ShapeList l;
  if (!s.IsNull())
    l.Append(s);
  return l;
}

// The full circles of a profile restarted at gp_Ax2's default x for `z_new` (the frame frame_cylinders_toward_sketch
// gives their cylinders): the swept seam then sits at the new frame's u = 0, as an OCCT primitive's (a seam left at
// u = pi made the booleans of a part with its mirror image wrong). Each keeps its own (the sketch circle's) frame and
// sense, trimmed to [a, a + 2pi] from there (live: the cap edges keep the sketch circle's frame, t = 0 at its x;
// OCCT's blends take them re-seated, reseat_closed_circles); the old edges and vertices are recorded in `rs`.
TopoDS_Shape seat_circles(const TopoDS_Shape& base, const gp_Dir& z_new, occ::handle<BRepTools_ReShape>& rs)
{
  const gp_Dir x_new = gp_Ax2(gp_Pnt(0, 0, 0), z_new).XDirection();
  ShapeIMap    edges;
  TopExp::MapShapes(base, TopAbs_EDGE, edges);
  bool any = false;
  for (int i = 1; i <= edges.Extent(); ++i)
  {
    const TopoDS_Edge e = TopoDS::Edge(edges(i).Oriented(TopAbs_FORWARD));
    TopoDS_Vertex     v0, v1;
    TopExp::Vertices(e, v0, v1);
    if (v0.IsNull() || !v0.IsSame(v1) || BRep_Tool::Degenerated(e))
      continue;
    BRepAdaptor_Curve c(e);
    if (c.GetType() != GeomAbs_Circle || std::abs(c.LastParameter() - c.FirstParameter() - 2 * M_PI) > 1e-9)
      continue;
    const gp_Circ ci = c.Circle();
    if (!ci.Axis().Direction().IsParallel(z_new, 1e-9))
      continue;
    // Already starting there.
    if (gp_Vec(ci.Location(), BRep_Tool::Pnt(v0)).Normalized().IsEqual(gp_Vec(x_new), 1e-12, 1e-12))
      continue;
    const double            a = ElCLib::Parameter(ci, ci.Location().Translated(gp_Vec(x_new) * ci.Radius()));
    BRepBuilderAPI_MakeEdge mk(ci, a, a + 2 * M_PI);
    if (!mk.IsDone())
      continue;
    TopoDS_Edge ne = mk.Edge();
    BRep_Builder().UpdateEdge(ne, std::max(BRep_Tool::Tolerance(e), Precision::Confusion()));
    rs->Replace(e, ne);
    rs->Replace(v0.Oriented(TopAbs_FORWARD), TopExp::FirstVertex(ne).Oriented(TopAbs_FORWARD));
    any = true;
  }
  return any ? rs->Apply(base) : base;
}

// `p` run on by `a`: q(t) = p(t + a) (a line or circle; null for others).
static occ::handle<Geom2d_Curve> shift_pcurve(const occ::handle<Geom2d_Curve>& p, double a)
{
  occ::handle<Geom2d_Curve> b = p;
  if (auto t = occ::down_cast<Geom2d_TrimmedCurve>(b); !t.IsNull())
    b = t->BasisCurve();
  if (auto l = occ::down_cast<Geom2d_Line>(b); !l.IsNull())
    return new Geom2d_Line(l->Value(a), l->Direction());
  if (auto c = occ::down_cast<Geom2d_Circle>(b); !c.IsNull())
  {
    gp_Circ2d ci = c->Circ2d();
    ci.Rotate(ci.Location(), ci.IsDirect() ? a : -a);
    return new Geom2d_Circle(ci);
  }
  return {};
}

// `shape` with its closed circle edges among `blended` that run [a, a + 2pi] off their frame (seat_circles') made over
// as [0, 2pi] from a frame turned by a (the same points, vertex and sense; their line or circle pcurves run on by a):
// OCCT's fillet failed on such a circle at its seam (qa's rust-zero-solid-f197 Fillet 1). `blended` mapped to the new
// edges. The shape's sub-shape maps keep their order (one edge for one), so a history on the result is the input's.
static TopoDS_Shape reseat_closed_circles(const TopoDS_Shape& shape, std::vector<TopoDS_Shape>& blended)
{
  ShapeAncMap faces_of;
  TopExp::MapShapesAndAncestors(shape, TopAbs_EDGE, TopAbs_FACE, faces_of);
  occ::handle<BRepTools_ReShape> rs = new BRepTools_ReShape;
  bool                           any = false;
  for (const TopoDS_Shape& b : blended)
  {
    // Built in the edge's own frame (a located copy's too), then placed as it was.
    const TopoDS_Edge     e  = TopoDS::Edge(b.Oriented(TopAbs_FORWARD));
    const TopLoc_Location el = e.Location();
    const TopoDS_Edge     e0 = TopoDS::Edge(e.Located(TopLoc_Location()));
    TopoDS_Vertex         v0, v1;
    TopExp::Vertices(e0, v0, v1);
    if (v0.IsNull() || !v0.IsSame(v1) || BRep_Tool::Degenerated(e) || !faces_of.Contains(e) || rs->IsRecorded(e))
      continue;
    TopLoc_Location               loc;
    double                        f, l;
    const occ::handle<Geom_Curve> c3   = BRep_Tool::Curve(e0, loc, f, l);
    occ::handle<Geom_Curve>       base = c3;
    if (auto t = occ::down_cast<Geom_TrimmedCurve>(base); !t.IsNull())
      base = t->BasisCurve();
    const occ::handle<Geom_Circle> circ = occ::down_cast<Geom_Circle>(base);
    if (circ.IsNull() || std::abs(l - f - 2 * M_PI) > 1e-9 || std::abs(std::remainder(f, 2 * M_PI)) < 1e-12)
      continue;
    gp_Ax2 ax = circ->Position();
    ax.Rotate(ax.Axis(), f);
    const double tol = BRep_Tool::Tolerance(e);
    BRep_Builder bb;
    TopoDS_Edge  ne;
    bb.MakeEdge(ne, new Geom_Circle(ax, circ->Radius()), loc, tol);
    bool ok = true;
    for (ShapeList::Iterator it(faces_of.FindFromKey(e)); ok && it.More(); it.Next())
    {
      const TopoDS_Face&              face = TopoDS::Face(it.Value());
      TopLoc_Location                 sl;
      const occ::handle<Geom_Surface> surface = BRep_Tool::Surface(face, sl);
      double                          pf, pl;
      const occ::handle<Geom2d_Curve> p = BRep_Tool::IsClosed(e, face) ? nullptr : BRep_Tool::CurveOnSurface(e, face, pf, pl);
      const occ::handle<Geom2d_Curve> q = p.IsNull() || std::abs(pf - f) > 1e-9 ? nullptr : shift_pcurve(p, f);
      ok = !q.IsNull();
      if (ok)
        bb.UpdateEdge(ne, q, surface, sl.Predivided(el), tol);
    }
    if (!ok)
      continue;
    bb.Range(ne, 0, 2 * M_PI);
    bb.Add(ne, v0.Oriented(TopAbs_FORWARD));
    bb.Add(ne, v0.Oriented(TopAbs_REVERSED));
    bb.SameRange(ne, true);
    bb.SameParameter(ne, true);
    ne.Closed(true);
    rs->Replace(e, ne.Located(el));
    any = true;
  }
  if (!any)
    return shape;
  const TopoDS_Shape out = rs->Apply(shape);
  for (TopoDS_Shape& b : blended)
    if (const TopoDS_Shape v = rs->Value(b); !v.IsNull())
      b = v;
  return out;
}

// Parasolid's frame of an extruded cylinder (live "fs (10-26 b)"): on the
// axis at the far end, z back toward the sketch, x gp_Ax2's default for that
// z (live (a) z -z x -x, (b) z +z x +x, (e) z +y x +z). OCCT's prism takes
// the profile circle's frame, z along the sketch normal. Faces whose axis
// points along `away` (OCCT's: -sweep, and the prism is swept back) are
// re-framed in place with the same handedness: with z reversed a point's
// angle u becomes a - u (a = the old x's angle in the new frame) and v
// becomes -v, a half turn of the (u, v) plane, so each pcurve turns by pi
// and the face keeps its orientation.
// Re-frames cylinder face `f` in place to Parasolid's frame: z = `z_world`
// (the old axis or its reverse), x gp_Ax2's default for that z, origin
// `origin_world` (on the axis), the old frame's handedness kept (so the
// normal is). A point's (u, v) maps to (u + a, v + h) when z stays, to
// (a - u, h - v) when it flips (a half turn of the (u, v) plane): the pcurves
// are moved accordingly, the u range made to start in [0, 2 pi). False when
// `f` isn't such a cylinder.
bool reframe_cylinder(const TopoDS_Face& f, const gp_Dir& z_world, const gp_Pnt& origin_world)
{
  BRep_Builder                          B;
  TopLoc_Location                       loc;
  occ::handle<Geom_CylindricalSurface> cyl = occ::down_cast<Geom_CylindricalSurface>(BRep_Tool::Surface(f, loc));
  if (cyl.IsNull())
    return false;
  const gp_Ax3  old      = cyl->Position();
  const gp_Trsf to_world = loc.Transformation();
  const gp_Trsf to_local = to_world.Inverted();
  const double  s        = old.Direction().Transformed(to_world).Dot(z_world);
  if (std::abs(std::abs(s) - 1) > 1e-9)
    return false;
  const bool    flip  = s < 0;
  const gp_Dir  x_new = gp_Ax2(gp_Pnt(0, 0, 0), z_world).XDirection();
  const gp_Pnt  o_new = origin_world.Transformed(to_local);
  gp_Ax3        nw(o_new, z_world.Transformed(to_local), x_new.Transformed(to_local));
  if (!old.Direct())
    nw.YReverse();
  const gp_Dir xo = old.XDirection();
  const double a  = std::atan2(xo.Dot(nw.YDirection()), xo.Dot(nw.XDirection()));
  // The old origin's height on the new axis.
  const double h = gp_Vec(o_new, old.Location()).Dot(gp_Vec(nw.Direction()));
  double       u0, u1, v0, v1;
  BRepTools::UVBounds(f, u0, u1, v0, v1);
  const double two_pi = 2 * M_PI;
  gp_Trsf2d    t;
  if (flip)
  {
    // u' = a - u: the new range [a - u1, a - u0] starts in [0, 2 pi).
    const double ap = u1 + std::fmod(std::fmod(a - u1, two_pi) + two_pi, two_pi);
    t.SetRotation(gp_Pnt2d(ap / 2, h / 2), M_PI);
  }
  else
  {
    // u' = u + a: the new range [u0 + a, u1 + a] starts in [0, 2 pi).
    const double ap = std::fmod(std::fmod(u0 + a, two_pi) + two_pi, two_pi) - u0;
    t.SetTranslation(gp_Vec2d(ap, h));
  }
  occ::handle<Geom_CylindricalSurface> ns = new Geom_CylindricalSurface(nw, cyl->Radius());
  ShapeIMap                            done;
  // Pcurves as stored (a reversed face swaps a seam's two).
  const TopoDS_Face                    ff = TopoDS::Face(f.Oriented(TopAbs_FORWARD));
  for (TopExp_Explorer e(f, TopAbs_EDGE); e.More(); e.Next())
  {
    if (done.Contains(e.Current()))
      continue;
    done.Add(e.Current());
    const TopoDS_Edge          fwd = TopoDS::Edge(e.Current().Oriented(TopAbs_FORWARD));
    double                     a1, b1;
    occ::handle<Geom2d_Curve> c1 = BRep_Tool::CurveOnSurface(fwd, ff, a1, b1);
    if (c1.IsNull())
      fail_op("cylinder face without a pcurve");
    occ::handle<Geom2d_Curve> n1  = occ::down_cast<Geom2d_Curve>(c1->Transformed(t));
    const double               tol = BRep_Tool::Tolerance(fwd);
    if (BRep_Tool::IsClosed(fwd, f))
    {
      double                     a2, b2;
      occ::handle<Geom2d_Curve> c2 = BRep_Tool::CurveOnSurface(TopoDS::Edge(fwd.Reversed()), ff, a2, b2);
      occ::handle<Geom2d_Curve> n2 = occ::down_cast<Geom2d_Curve>(c2->Transformed(t));
      B.UpdateEdge(fwd, n1, n2, ns, loc, tol);
    }
    else
      B.UpdateEdge(fwd, n1, ns, loc, tol);
    B.Range(fwd, ns, loc, a1, b1);
  }
  B.UpdateFace(f, ns, loc, BRep_Tool::Tolerance(f));
  return true;
}

void frame_cylinders_toward_sketch(const TopoDS_Shape& shape, const gp_Dir& away)
{
  ShapeIMap faces;
  TopExp::MapShapes(shape, TopAbs_FACE, faces);
  for (int i = 1; i <= faces.Extent(); ++i)
  {
    const TopoDS_Face&                    f = TopoDS::Face(faces(i));
    TopLoc_Location                       loc;
    occ::handle<Geom_CylindricalSurface> cyl = occ::down_cast<Geom_CylindricalSurface>(BRep_Tool::Surface(f, loc));
    // OCCT's frame points along the sweep: z = -sweep, indirect when the
    // circle's axis opposes it. Its origin (the profile circle's centre at
    // the far end) stays.
    if (cyl.IsNull() || !(cyl->Position().Direction().Transformed(loc.Transformation()).Dot(away) > 1 - 1e-9))
      continue;
    reframe_cylinder(f, away.Reversed(), cyl->Position().Location().Transformed(loc.Transformation()));
  }
}

// The axial extent [lo, hi] of face `f` along `ax` (from its edges).
std::pair<double, double> axial_extent(const TopoDS_Face& f, const gp_Ax1& ax)
{
  double lo = 1e300, hi = -1e300;
  for (TopExp_Explorer x(f, TopAbs_EDGE); x.More(); x.Next())
  {
    if (BRep_Tool::Degenerated(TopoDS::Edge(x.Current())))
      continue;
    BRepAdaptor_Curve c(TopoDS::Edge(x.Current()));
    for (int k = 0; k <= 8; ++k)
    {
      const double h = gp_Vec(ax.Location(), c.Value(c.FirstParameter() + (c.LastParameter() - c.FirstParameter()) * k / 8)).Dot(gp_Vec(ax.Direction()));
      lo = std::min(lo, h);
      hi = std::max(hi, h);
    }
  }
  return {lo, hi};
}

} // namespace

// ---------------------------------------------------------------- prism

OpOut op_prism(const OcShape& profile, P3 start, P3 end, double draft_angle)
{
  check_sweepable(profile.shape);
  gp_Vec vs = to_vec(start), ve = to_vec(end);
  gp_Vec d  = ve - vs;
  if (d.Magnitude() < 1e-9)
    fail_invalid("extrude length must be non-zero");
  std::vector<TopoDS_Shape> args{profile.shape};
  HHist                     hist;
  TopoDS_Shape              base = profile.shape;
  std::unique_ptr<BRepBuilderAPI_Transform> tr;
  // Parasolid sweeps an extrude from its far end back toward the sketch
  // (live "fs (10-26 b)"): the side edges run toward the sketch (a block's
  // vertical edges −z) and a cylinder's frame sits at the far end cap, z
  // toward the sketch, which std's patterns about an edge and tangent planes
  // follow (oracle CP2, P6). So the profile goes to the far end and is swept
  // back (a draft keeps the sketch end: its neutral plane).
  const bool   back  = std::abs(draft_angle) <= 1e-12;
  const bool   sheet = !TopExp_Explorer(profile.shape, TopAbs_FACE).More();
  const gp_Vec from  = back ? ve : vs;
  // Swept back, the cylinders are re-framed in place (frame_cylinders_
  // toward_sketch adds pcurves to their edges): the prism must not share
  // edges with the caller's profile (a sketch region other threads read:
  // qa BOOL-THREAD-CRASH), so the profile is copied.
  if (from.Magnitude() > 1e-12 || back)
  {
    gp_Trsf t;
    t.SetTranslation(from);
    tr = std::make_unique<BRepBuilderAPI_Transform>(base, t, back);
    if (!tr->IsDone())
      fail_op("could not translate profile");
    base = tr->Shape();
    merge_into(hist, history_of(args, *tr));
  }
  occ::handle<BRepTools_ReShape> seat;
  if (back)
  {
    seat = new BRepTools_ReShape;
    base = seat_circles(base, sheet ? gp_Dir(d) : gp_Dir(-d), seat);
    merge_into(hist, seat->History());
  }
  BRepPrimAPI_MakePrism prism(base, back ? -d : d, false, true);
  if (!prism.IsDone())
    fail_op("extrude failed");
  TopoDS_Shape result = prism.Shape();
  merge_into(hist, history_of({base}, prism));
  // A sheet's cylinders keep the sweep's frame: origin at the sketch, z along the extrude (live core/q-cylframe: a
  // surface extrude's face z +1, a solid's -1 from the far cap; dx's c2-loft-guide-curves-driven-pattern's Linear
  // pattern about one steps +z).
  if (back && sheet)
    for (TopExp_Explorer x(result, TopAbs_FACE); x.More(); x.Next())
    {
      TopLoc_Location                       loc;
      occ::handle<Geom_CylindricalSurface> cyl = occ::down_cast<Geom_CylindricalSurface>(BRep_Tool::Surface(TopoDS::Face(x.Current()), loc));
      if (!cyl.IsNull())
        reframe_cylinder(TopoDS::Face(x.Current()), gp_Dir(d), cyl->Position().Location().Transformed(loc.Transformation()).Translated(-d));
    }
  else if (back)
    frame_cylinders_toward_sketch(result, gp_Dir(d));

  HHist post; // history after the prism (draft)
  if (std::abs(draft_angle) > 1e-12)
  {
    if (std::abs(draft_angle) >= M_PI / 2.0)
      fail_invalid("draft angle must be less than 90 degrees");
    gp_Pln pln;
    if (!profile_plane(base, pln))
      fail_invalid("draft extrude requires a planar profile");
    gp_Dir                   pull(d);
    BRepOffsetAPI_DraftAngle draft(result);
    ShapeIMap                sides;
    for (TopExp_Explorer e(base, TopAbs_EDGE); e.More(); e.Next())
      for (ShapeList::Iterator it(prism.Generated(e.Current())); it.More(); it.Next())
        if (it.Value().ShapeType() == TopAbs_FACE)
          sides.Add(it.Value());
    if (sides.Extent() == 0)
      fail_invalid("draft extrude requires a face or closed wire profile");
    bool added = true;
    for (int i = 1; i <= sides.Extent() && added; ++i)
    {
      // Positive angle narrows the profile along the extrude direction.
      draft.Add(TopoDS::Face(sides(i)), pull, draft_angle, pln, true);
      added = draft.AddDone();
    }
    if (added)
      draft.Build();
    if (added && draft.IsDone())
    {
      post = modifier_history(result, draft);
      merge_into(hist, post);
      result = draft.Shape();
    }
    else
    {
      // OCCT's draft fails on curved sides (an involute gear, a spline): the drafted prism built directly.
      const TopoDS_Shape drafted = draft_prism_directly(result, sides, pull, pln.Location(), draft_angle, post);
      if (drafted.IsNull())
        fail_op(added ? "draft extrude failed" : "draft could not be applied to a side face");
      merge_into(hist, post);
      result = drafted;
    }
  }

  HistoryBuilder hb(args, result);
  hb.add_history(hist.get());
  auto moved = [&](const TopoDS_Shape& s) -> TopoDS_Shape {
    const TopoDS_Shape m = tr ? tr->ModifiedShape(s) : s;
    return seat.IsNull() ? m : seat->Value(m);
  };
  // The start cap is at the sketch end (the prism's last when swept back).
  hb.add_mapped(0, REL_FIRST, [&](const TopoDS_Shape& s) {
    return images_of(post, back ? prism.LastShape(moved(s)) : prism.FirstShape(moved(s)));
  });
  hb.add_mapped(0, REL_LAST, [&](const TopoDS_Shape& s) {
    return images_of(post, back ? prism.FirstShape(moved(s)) : prism.LastShape(moved(s)));
  });
  return hb.finish();
}

// A sheet's free edges split only where the up-to target's seam crossed them (Parasolid's periodic faces have
// none): each such pair one edge again, its curves (3D and on the face) concatenated exactly. `sheet` when there are
// none or the result isn't valid. With `tangent_lines`, any two pieces both on one face of the target that meet
// tangentially join, a straight one too, seam or not (OCCT splits an intersection where the target surface's
// parameter wraps, and where a sheet's plane through a cylinder's axis meets it along a line: Parasolid's is one
// curve).
// Edges `a` and `b` (both ending at `v`) run on through it in one direction: their tangents there are parallel.
static bool tangent_at(const TopoDS_Edge& a, const TopoDS_Edge& b, const TopoDS_Vertex& v)
{
  const gp_Pnt p = BRep_Tool::Pnt(v);
  auto dir = [&](const TopoDS_Edge& e, gp_Vec& d) {
    BRepAdaptor_Curve c(e);
    const double      t = c.Value(c.FirstParameter()).Distance(p) < c.Value(c.LastParameter()).Distance(p) ? c.FirstParameter() : c.LastParameter();
    gp_Pnt            q;
    c.D1(t, q, d);
    return d.Magnitude() > 1e-12;
  };
  gp_Vec da, db;
  // 1e-3: a section's B-spline halves meet slightly apart (manualblend's Split 1 by its swept tube: 1.4e-4 rad).
  return dir(a, da) && dir(b, db) && da.IsParallel(db, 1e-3);
}

static TopoDS_Shape join_target_seam_splits(const TopoDS_Shape& sheet, const TopoDS_Shape& target, HHist& hist, bool tangent_lines)
{
  std::vector<TopoDS_Edge> seams;
  for (TopExp_Explorer f(target, TopAbs_FACE); f.More(); f.Next())
    for (TopExp_Explorer e(f.Current(), TopAbs_EDGE); e.More(); e.Next())
      if (BRep_Tool::IsClosed(TopoDS::Edge(e.Current()), TopoDS::Face(f.Current())))
        seams.push_back(TopoDS::Edge(e.Current()));
  if (seams.empty() && !tangent_lines)
    return sheet;
  // The target's faces with their boxes (most are far from a given edge: no distance computed for them).
  std::vector<std::pair<TopoDS_Face, Bnd_Box>> faces;
  if (tangent_lines)
    for (TopExp_Explorer f(target, TopAbs_FACE); f.More(); f.Next())
    {
      Bnd_Box b;
      BRepBndLib::Add(f.Current(), b);
      b.Enlarge(1e-6);
      faces.emplace_back(TopoDS::Face(f.Current()), b);
    }
  // Edge `e` lies on target face `f`: its middle does.
  auto on_face = [](const TopoDS_Edge& e, const std::pair<TopoDS_Face, Bnd_Box>& f) {
    BRepAdaptor_Curve c(e);
    const gp_Pnt      m = c.Value(0.5 * (c.FirstParameter() + c.LastParameter()));
    if (f.second.IsOut(m))
      return false;
    BRepExtrema_DistShapeShape d(BRepBuilderAPI_MakeVertex(m).Vertex(), f.first);
    return d.IsDone() && d.Value() <= std::max(BRep_Tool::Tolerance(e), 1e-7);
  };
  TopoDS_Shape out = sheet;
  for (int round = 0; round < 64; ++round)
  {
    ShapeAncMap ve, ef;
    TopExp::MapShapesAndUniqueAncestors(out, TopAbs_VERTEX, TopAbs_EDGE, ve);
    TopExp::MapShapesAndUniqueAncestors(out, TopAbs_EDGE, TopAbs_FACE, ef);
    TopoDS_Edge a, b;
    TopoDS_Face F;
    for (int i = 1; i <= ve.Extent() && a.IsNull(); ++i)
    {
      if (ve(i).Extent() != 2)
        continue;
      const TopoDS_Edge x = TopoDS::Edge(ve(i).First()), y = TopoDS::Edge(ve(i).Last());
      const ShapeList *fx = ef.Seek(x), *fy = ef.Seek(y);
      if (x.IsSame(y) || fx == nullptr || fy == nullptr || fx->Extent() != 1 || fy->Extent() != 1 || !fx->First().IsSame(fy->First()))
        continue;
      const TopoDS_Vertex v = TopoDS::Vertex(ve.FindKey(i));
      if (tangent_lines)
      {
        if (!tangent_at(x, y, v) || std::none_of(faces.begin(), faces.end(), [&](const std::pair<TopoDS_Face, Bnd_Box>& f) { return on_face(x, f) && on_face(y, f); }))
          continue;
      }
      else
      {
        if (BRepAdaptor_Curve(x).GetType() == GeomAbs_Line || BRepAdaptor_Curve(y).GetType() == GeomAbs_Line)
          continue;
        const double tol     = std::max(BRep_Tool::Tolerance(v), 1e-7);
        bool         on_seam = false;
        for (const TopoDS_Edge& s : seams)
        {
          BRepExtrema_DistShapeShape d(v, s);
          on_seam = on_seam || (d.IsDone() && d.Value() <= tol);
        }
        if (!on_seam)
          continue;
      }
      // a runs into v, b out of it.
      a = TopoDS::Edge(x.Oriented(TopAbs_FORWARD));
      b = TopoDS::Edge(y.Oriented(TopAbs_FORWARD));
      if (!TopExp::LastVertex(a).IsSame(v))
        a.Reverse();
      if (!TopExp::FirstVertex(b, true).IsSame(v))
        b.Reverse();
      F = TopoDS::Face(fx->First());
    }
    if (a.IsNull())
      break;
    occ::handle<Geom_BSplineCurve>   c3;
    occ::handle<Geom2d_BSplineCurve> c2;
    bool                             ok  = true;
    double                           tol = 0;
    for (const TopoDS_Edge& e : {a, b})
    {
      tol = std::max(tol, BRep_Tool::Tolerance(e));
      const TopoDS_Edge             fwd = TopoDS::Edge(e.Oriented(TopAbs_FORWARD));
      double                        f0, l0, f2, l2;
      TopLoc_Location               loc;
      const occ::handle<Geom_Curve> c = BRep_Tool::Curve(fwd, loc, f0, l0);
      const occ::handle<Geom2d_Curve> p = BRep_Tool::CurveOnSurface(fwd, F, f2, l2);
      if (c.IsNull() || p.IsNull() || std::abs(f2 - f0) > 1e-9 || std::abs(l2 - l0) > 1e-9)
      {
        ok = false;
        break;
      }
      occ::handle<Geom_BSplineCurve>   bs = GeomConvert::CurveToBSplineCurve(new Geom_TrimmedCurve(occ::down_cast<Geom_Curve>(c->Transformed(loc.Transformation())), f0, l0));
      occ::handle<Geom2d_BSplineCurve> b2 = Geom2dConvert::CurveToBSplineCurve(new Geom2d_TrimmedCurve(p, f2, l2));
      if (e.Orientation() == TopAbs_REVERSED)
      {
        bs->Reverse();
        b2->Reverse();
      }
      if (!c3.IsNull() && (bs->StartPoint().Distance(c3->EndPoint()) > tol + Precision::Confusion() || b2->StartPoint().Distance(c2->EndPoint()) > 1e-7))
      {
        ok = false;
        break;
      }
      c3 = c3.IsNull() ? bs : concat_shifted<Geom_BSplineCurve, gp_Pnt, NCollection_Array1<gp_Pnt>>(c3, bs);
      c2 = c2.IsNull() ? b2 : concat_shifted<Geom2d_BSplineCurve, gp_Pnt2d, NCollection_Array1<gp_Pnt2d>>(c2, b2);
    }
    if (!ok)
      break;
    BRep_Builder B;
    TopoDS_Edge  E;
    B.MakeEdge(E, c3, tol);
    B.Add(E, TopExp::FirstVertex(a, true).Oriented(TopAbs_FORWARD));
    B.Add(E, TopExp::LastVertex(b, true).Oriented(TopAbs_REVERSED));
    B.Range(E, c3->FirstParameter(), c3->LastParameter());
    B.UpdateEdge(E, c2, F, tol);
    B.Range(E, F, c3->FirstParameter(), c3->LastParameter());
    B.SameRange(E, true);
    B.SameParameter(E, true);
    occ::handle<BRepTools_ReShape> rs = new BRepTools_ReShape();
    rs->Replace(a.Oriented(TopAbs_FORWARD), a.Orientation() == TopAbs_REVERSED ? TopoDS::Edge(E.Reversed()) : E);
    rs->Remove(b.Oriented(TopAbs_FORWARD));
    const TopoDS_Shape next = rs->Apply(out);
    if (next.IsNull() || !BRepCheck_Analyzer(next).IsValid())
      break;
    HHist h = rs->History();
    if (h.IsNull())
      h = new BRepTools_History();
    h->AddModified(b.Oriented(TopAbs_FORWARD), E);
    if (hist.IsNull())
      hist = new BRepTools_History();
    hist->Merge(h);
    out = next;
  }
  return out;
}

// An edge between a plane and a surface of revolution about the plane's normal is a circle about that axis (live's
// c2-valve-config Extrude 3: a text's flat side up to Revolve 1's face, two 0.039 / 0.899 mm CIRCLE edges, where
// OCCT's section is a B-spline): its curve made that circle in place (the same edge: history and names stay),
// where every point of it lies on the circle within its tolerance; its curves on the two faces made again. Not the
// edges in `keep` (an input's own, shared with it); nothing where no face is a surface of revolution.
void circles_on_revolutions(const TopoDS_Shape& s, const ShapeIMap& keep)
{
  bool any = false;
  for (TopExp_Explorer x(s, TopAbs_FACE); x.More() && !any; x.Next())
    any = BRepAdaptor_Surface(TopoDS::Face(x.Current()), false).GetType() == GeomAbs_SurfaceOfRevolution;
  if (!any)
    return;
  ShapeAncMap ef;
  TopExp::MapShapesAndUniqueAncestors(s, TopAbs_EDGE, TopAbs_FACE, ef);
  BRep_Builder b;
  for (int i = 1; i <= ef.Extent(); ++i)
  {
    const TopoDS_Edge& e = TopoDS::Edge(ef.FindKey(i));
    if (ef(i).Extent() != 2 || BRep_Tool::Degenerated(e) || !e.Location().IsIdentity() || keep.Contains(e))
      continue;
    BRepAdaptor_Curve c(e);
    if (c.GetType() != GeomAbs_BSplineCurve && c.GetType() != GeomAbs_BezierCurve && c.GetType() != GeomAbs_OtherCurve)
      continue;
    const TopoDS_Face f0 = TopoDS::Face(ef(i).First()), f1 = TopoDS::Face(ef(i).Last());
    BRepAdaptor_Surface s0(f0), s1(f1);
    const bool          rev0 = s0.GetType() == GeomAbs_SurfaceOfRevolution;
    const BRepAdaptor_Surface& pl = rev0 ? s1 : s0;
    const BRepAdaptor_Surface& rv = rev0 ? s0 : s1;
    if (pl.GetType() != GeomAbs_Plane || rv.GetType() != GeomAbs_SurfaceOfRevolution)
      continue;
    const gp_Ax1 ax = rv.AxeOfRevolution();
    const gp_Pln p  = pl.Plane();
    if (!p.Axis().Direction().IsParallel(ax.Direction(), 1e-9))
      continue;
    // The circle: the axis where it crosses the plane, through the edge's middle.
    const double a0 = c.FirstParameter(), a1 = c.LastParameter();
    const gp_Pnt mid = c.Value(0.5 * (a0 + a1));
    const gp_Pnt o   = ax.Location().Translated(gp_Vec(ax.Direction()) * gp_Vec(ax.Location(), p.Location()).Dot(gp_Vec(ax.Direction())));
    const double r   = gp_Vec(o, mid).Crossed(gp_Vec(ax.Direction())).Magnitude();
    const double tol = BRep_Tool::Tolerance(e);
    if (r < 1e3 * tol)
      continue;
    gp_Ax2 frame(o, ax.Direction(), gp_Vec(o, mid).Normalized());
    occ::handle<Geom_Circle> circle = new Geom_Circle(frame, r);
    bool on = true;
    for (int k = 0; k <= 8 && on; ++k)
      on = GeomAPI_ProjectPointOnCurve(c.Value(a0 + (a1 - a0) * k / 8), circle).LowerDistance() <= tol;
    if (!on)
      continue;
    // Its ends' angles, the arc through the middle (angle 0): the axis turned over where it runs the other way.
    double t0 = ElCLib::Parameter(circle->Circ(), c.Value(a0)), t1 = ElCLib::Parameter(circle->Circ(), c.Value(a1));
    t0 = t0 > M_PI ? t0 - 2 * M_PI : t0;
    t1 = t1 > M_PI ? t1 - 2 * M_PI : t1;
    if (t0 > t1)
    {
      frame  = gp_Ax2(o, ax.Direction().Reversed(), gp_Vec(o, mid).Normalized());
      circle = new Geom_Circle(frame, r);
      t0     = -t0;
      t1     = -t1;
    }
    if (!(t0 < 0 && t1 > 0))
      continue;
    // On the plane its projection; on the surface of revolution the circle is the iso-line through the middle's v
    // (its angle u turning with t, either way round the axis): a line in (u, v), not an approximation.
    const TopoDS_Face&             frv  = rev0 ? f0 : f1;
    const occ::handle<Geom_Surface> srv = BRep_Tool::Surface(frv);
    GeomAPI_ProjectPointOnSurf      onrv(mid, srv);
    if (!onrv.IsDone() || onrv.NbPoints() == 0 || onrv.LowerDistance() > tol)
      continue;
    double um, vm, umin, umax, vmin, vmax;
    onrv.LowerDistanceParameters(um, vm);
    BRepTools::UVBounds(frv, umin, umax, vmin, vmax);
    while (um < umin - 1e-9)
      um += 2 * M_PI;
    while (um > umax + 1e-9)
      um -= 2 * M_PI;
    const double                    turn = frame.Direction().Dot(ax.Direction()) > 0 ? 1.0 : -1.0;
    const occ::handle<Geom2d_Curve> iso  = new Geom2d_Line(gp_Pnt2d(um, vm), gp_Dir2d(turn, 0));
    if (srv->Value(um + turn * t0, vm).Distance(c.Value(a0)) > tol || srv->Value(um + turn * t1, vm).Distance(c.Value(a1)) > tol)
      continue;
    const occ::handle<Geom2d_Curve> flat = GeomProjLib::Curve2d(circle, t0, t1, BRep_Tool::Surface(rev0 ? f1 : f0));
    if (flat.IsNull())
      continue;
    const occ::handle<Geom2d_Curve> c0 = rev0 ? iso : flat, c1 = rev0 ? flat : iso;
    b.UpdateEdge(e, circle, tol);
    b.Range(e, t0, t1);
    b.UpdateEdge(e, c0, f0, tol);
    b.UpdateEdge(e, c1, f1, tol);
    b.Range(e, f0, t0, t1);
    b.Range(e, f1, t0, t1);
    b.SameParameter(e, false);
    BRepLib::SameParameter(e, tol);
  }
}

namespace {
// Kept pieces sharing a face (the target cut one region's prism in two that still touch): one solid each, the shared
// faces gone and the faces they split whole again, as Onshape's one body per region (asm-bjr-config studio 5d8bc1's
// Extrude 55: compounds of two solids made our Boolean decline). Their history merged into `hist`.
std::vector<TopoDS_Shape> joined_pieces(const std::vector<TopoDS_Shape>& keep, HHist& hist)
{
  const size_t        n = keep.size();
  std::vector<size_t> root(n);
  for (size_t i = 0; i < n; ++i)
    root[i] = i;
  auto find = [&](size_t x) {
    while (root[x] != x)
      x = root[x] = root[root[x]];
    return x;
  };
  std::vector<ShapeIMap> faces(n);
  for (size_t i = 0; i < n; ++i)
    TopExp::MapShapes(keep[i], TopAbs_FACE, faces[i]);
  for (size_t i = 0; i < n; ++i)
    for (size_t j = i + 1; j < n; ++j)
      for (int k = 1; k <= faces[i].Extent(); ++k)
        if (faces[j].Contains(faces[i](k)))
        {
          root[find(j)] = find(i);
          break;
        }
  std::vector<TopoDS_Shape> out;
  for (size_t i = 0; i < n; ++i)
  {
    if (find(i) != i)
      continue;
    std::vector<TopoDS_Shape> group;
    for (size_t j = 0; j < n; ++j)
      if (find(j) == i)
        group.push_back(keep[j]);
    if (group.size() == 1)
    {
      out.push_back(group[0]);
      continue;
    }
    BRepAlgoAPI_Fuse fu;
    fu.SetArguments(single(group[0]));
    fu.SetTools(to_list(std::vector<TopoDS_Shape>(group.begin() + 1, group.end())));
    fu.Build();
    if (fu.HasErrors())
    {
      out.insert(out.end(), group.begin(), group.end());
      continue;
    }
    merge_into(hist, history_of(group, fu));
    ShapeUpgrade_UnifySameDomain u(fu.Shape(), true, true, false);
    u.Build();
    merge_into(hist, u.History());
    for (TopExp_Explorer x(u.Shape(), TopAbs_SOLID); x.More(); x.Next())
      out.push_back(x.Current());
  }
  return out;
}
// The patch of face `f`'s surface that `base` swept along `dir` meets: a face on the (u, v) box of the hits of rays from
// `base`'s outline along `dir`, with a margin; null where a ray misses `f`, or the box isn't wholly inside `f` (a
// boundary of `f` passes through it).
TopoDS_Face footprint_patch(const TopoDS_Face& f, const TopoDS_Shape& base, const gp_Dir& dir, double size)
{
  const occ::handle<Geom_Surface> S = BRep_Tool::Surface(f);
  if (S.IsNull())
    return {};
  std::vector<gp_Pnt> pts;
  for (TopExp_Explorer x(base, TopAbs_EDGE); x.More(); x.Next())
  {
    if (BRep_Tool::Degenerated(TopoDS::Edge(x.Current())))
      continue;
    BRepAdaptor_Curve c(TopoDS::Edge(x.Current()));
    for (int k = 0; k <= 16; ++k)
      pts.push_back(c.Value(c.FirstParameter() + (c.LastParameter() - c.FirstParameter()) * k / 16));
  }
  if (pts.empty() || pts.size() > 2000)
    return {};
  const double             tol = BRep_Tool::Tolerance(f);
  BRepClass_FaceClassifier in;
  double                   u0 = 1e300, u1 = -1e300, v0 = 1e300, v1 = -1e300;
  // The first ray's nearest hit ahead (the surface can wrap round behind the profile too), the others by Newton from
  // the last one's.
  double u = 0, v = 0, t = 0;
  {
    GeomAPI_IntCS ic(new Geom_Line(pts[0], dir), S);
    if (!ic.IsDone())
      return {};
    double best = 1e300;
    for (int k = 1; k <= ic.NbPoints(); ++k)
    {
      double pu, pv, pt;
      ic.Parameters(k, pu, pv, pt);
      if (pt > -1e-9 * size && pt < best)
        best = pt, u = pu, v = pv, t = pt;
    }
    if (best == 1e300)
      return {};
  }
  for (size_t k = 0; k < pts.size(); ++k)
  {
    // The ray p + t dir on the surface: S(u, v) - p - t dir = 0.
    const gp_Pnt& p   = pts[k];
    bool          hit = false;
    for (int it = 0; it < 30 && !hit; ++it)
    {
      gp_Pnt P;
      gp_Vec Su, Sv;
      S->D1(u, v, P, Su, Sv);
      const gp_XYZ G = P.XYZ() - p.XYZ() - dir.XYZ() * t;
      if (G.Modulus() < 1e-10 * size)
      {
        hit = true;
        break;
      }
      gp_Mat J(Su.XYZ(), Sv.XYZ(), dir.XYZ().Reversed());
      if (std::abs(J.Determinant()) < 1e-300)
        return {};
      const gp_XYZ d = J.Inverted() * G;
      u -= d.X(), v -= d.Y(), t -= d.Z();
    }
    if (!hit || t < -1e-9 * size)
      return {};
    // (Not classified one by one: the box is checked inside the face below, and every hit lies in it.)
    u0 = std::min(u0, u), u1 = std::max(u1, u), v0 = std::min(v0, v), v1 = std::max(v1, v);
  }
  double fu0, fu1, fv0, fv1;
  BRepTools::UVBounds(f, fu0, fu1, fv0, fv1);
  const double mu = 0.25 * (u1 - u0) + 1e-3 * (fu1 - fu0), mv = 0.25 * (v1 - v0) + 1e-3 * (fv1 - fv0);
  u0 -= mu, u1 += mu, v0 -= mv, v1 += mv;
  if ((S->IsUPeriodic() && u1 - u0 > 0.5 * S->UPeriod()) || (S->IsVPeriodic() && v1 - v0 > 0.5 * S->VPeriod()))
    return {};
  // (No point of `f`'s boundary inside the box, its middle inside `f`: the box is.)
  for (TopExp_Explorer x(f, TopAbs_EDGE); x.More(); x.Next())
  {
    double                          e0, e1;
    const occ::handle<Geom2d_Curve> pc = BRep_Tool::CurveOnSurface(TopoDS::Edge(x.Current()), f, e0, e1);
    if (pc.IsNull())
      return {};
    for (int k = 0; k <= 64; ++k)
    {
      const gp_Pnt2d q = pc->Value(e0 + (e1 - e0) * k / 64);
      if (q.X() > u0 && q.X() < u1 && q.Y() > v0 && q.Y() < v1)
        return {};
    }
  }
  in.Perform(f, gp_Pnt2d(0.5 * (u0 + u1), 0.5 * (v0 + v1)), tol);
  if (in.State() != TopAbs_IN)
    return {};
  BRepBuilderAPI_MakeFace mf(S, u0, u1, v0, v1, Precision::Confusion());
  if (!mf.IsDone())
    return {};
  return TopoDS::Face(mf.Face().Oriented(f.Orientation()));
}
} // namespace

OpOut op_prism_until(const OcShape& profile, P3 dirp, const OcShape& until, double start_offset)
{
  check_sweepable(profile.shape);
  require_non_null(until.shape, "up-to target");
  gp_Dir                    dir  = to_dir(dirp, "extrude direction");
  if (std::getenv("NOSHAPE_DUMP_OPS"))
  {
    std::ostringstream p;
    p.precision(17);
    p << "prism_until dir " << dir.X() << " " << dir.Y() << " " << dir.Z() << " start_offset " << start_offset << " (the profile, then the target)";
    dump_op("prism_until", compound_of({profile.shape, until.shape}), {}, p.str());
  }
  std::vector<TopoDS_Shape> args{profile.shape, until.shape};
  // A mesh target as planar facets (OCCT splits by surfaces), merged back into one mesh face on the result: live
  // extrudes up to a mesh face, its part MIXED (qa mistakes-1125 batch 3).
  MeshFacets         facets;
  const TopoDS_Shape target = facet_mesh(until.shape, facets);
  HHist                     hist;
  TopoDS_Shape              base = profile.shape;
  std::unique_ptr<BRepBuilderAPI_Transform> tr;
  // Copied: its cylinders are re-framed in place below (see op_prism).
  {
    gp_Trsf t;
    t.SetTranslation(gp_Vec(dir) * start_offset);
    tr = std::make_unique<BRepBuilderAPI_Transform>(base, t, true);
    base = tr->Shape();
    merge_into(hist, history_of({profile.shape}, *tr));
  }
  // The profile's circles keep their start (no seat_circles as in op_prism):
  // seated, a boss up to a cylinder lying along x put its seam on the
  // cylinder's seam line and the fuse lost 0.035 mm³ of it (kernel_robustness
  // patterns_match_onshape M3).
  // Long enough to pass the target: from the profile's nearest point to the target's farthest along the direction
  // (a prism 20 times longer made the split's intersections cost: c2-valve-config's Extrude 3, a 3 mm logo run onto
  // a 110 mm dome, 1.3 m).
  double len = 0;
  {
    Bnd_Box bb, bt;
    BRepBndLib::Add(base, bb, false);
    BRepBndLib::Add(target, bt, false);
    auto along = [&](const Bnd_Box& b, bool top) {
      double x0, y0, z0, x1, y1, z1;
      b.Get(x0, y0, z0, x1, y1, z1);
      double best = top ? -1e300 : 1e300;
      for (const double x : {x0, x1})
        for (const double y : {y0, y1})
          for (const double z : {z0, z1})
          {
            const double d = gp_XYZ(x, y, z).Dot(dir.XYZ());
            best           = top ? std::max(best, d) : std::min(best, d);
          }
      return best;
    };
    const double reach = bb.IsVoid() || bt.IsVoid() ? 0 : along(bt, true) - along(bb, false);
    const double diag  = bbox_diag({base, target});
    len                = reach > 0 ? reach + 0.05 * diag + 1e-6 : 1.1 * diag + 1e-6;
  }
  BRepPrimAPI_MakePrism prism(base, gp_Vec(dir) * len, false, true);
  if (!prism.IsDone())
    fail_op("extrude failed");
  const TopoDS_Shape longPrism = prism.Shape();
  merge_into(hist, history_of({base}, prism));

  // Split the long prism by the target and keep the pieces touching the start cap. Only the target's faces over the
  // profile's footprint can cut it: a part as the target (Up to next / part) gives those alone (c2-fan-blade-sweep's
  // Extrude 8, up to the next of a fan's blades: 106 ms of split by every face).
  TopoDS_Shape tool = target;
  // The faces over the footprint not wholly behind the profile, by where they start along the direction (their
  // geometry's box: a B-spline's poles only bring one sooner).
  std::vector<std::pair<double, TopoDS_Shape>> ahead;
  {
    ShapeIMap tf;
    TopExp::MapShapes(target, TopAbs_FACE, tf);
    if (tf.Extent() > 8)
    {
      // Across the direction (a frame with z along it): the profile's footprint, and each face box's corners there.
      gp_Trsf to;
      to.SetTransformation(gp_Ax3(gp::Origin(), dir));
      auto across = [&](const Bnd_Box& b, double& x0, double& y0, double& x1, double& y1) {
        double a0, b0, c0, a1, b1, c1;
        b.Get(a0, b0, c0, a1, b1, c1);
        x0 = y0 = 1e300;
        x1 = y1 = -1e300;
        for (const double x : {a0, a1})
          for (const double y : {b0, b1})
            for (const double z : {c0, c1})
            {
              const gp_Pnt q = gp_Pnt(x, y, z).Transformed(to);
              x0 = std::min(x0, q.X());
              y0 = std::min(y0, q.Y());
              x1 = std::max(x1, q.X());
              y1 = std::max(y1, q.Y());
            }
      };
      Bnd_Box pb;
      BRepBndLib::Add(base, pb, true);
      double px0, py0, px1, py1;
      across(pb, px0, py0, px1, py1);
      auto along_range = [&](const Bnd_Box& b, double& z0, double& z1) {
        double a0, b0, c0, a1, b1, c1;
        b.Get(a0, b0, c0, a1, b1, c1);
        z0 = 1e300;
        z1 = -1e300;
        for (const double x : {a0, a1})
          for (const double y : {b0, b1})
            for (const double z : {c0, c1})
            {
              const double d = gp_XYZ(x, y, z).Dot(dir.XYZ());
              z0             = std::min(z0, d);
              z1             = std::max(z1, d);
            }
      };
      double pz0, pz1;
      along_range(pb, pz0, pz1);
      std::vector<TopoDS_Shape> meeting;
      for (int i = 1; i <= tf.Extent(); ++i)
      {
        // (Its mesh's box where it has one: a B-spline's poles reach far past it.)
        Bnd_Box fb;
        BRepBndLib::Add(tf(i), fb, true);
        fb.Enlarge(Precision::Confusion());
        double fx0, fy0, fx1, fy1;
        across(fb, fx0, fy0, fx1, fy1);
        if (!(fx1 >= px0 && fx0 <= px1 && fy1 >= py0 && fy0 <= py1))
          continue;
        meeting.push_back(tf(i));
        Bnd_Box gb;
        BRepBndLib::Add(tf(i), gb, false);
        gb.Enlarge(Precision::Confusion());
        double z0, z1;
        along_range(gb, z0, z1);
        if (z1 >= pz0)
          ahead.emplace_back(z0, tf(i));
      }
      if (!meeting.empty() && (int)meeting.size() < tf.Extent())
        tool = compound_of(meeting);
      std::stable_sort(ahead.begin(), ahead.end(), [](const auto& a, const auto& b) { return a.first < b.first; });
    }
  }
  // One target face much larger than the prism's footprint: split by the patch of its surface the prism meets (the same
  // surface, the face's piece of it): c2-hunting-knife's Extrude 10, a Ø3 mm pin up to the handle's 7645 mm² B-spline
  // side, 48 ms a split by the whole face.
  const bool  sheet_profile = !TopExp_Explorer(profile.shape, TopAbs_FACE).More();
  TopoDS_Face patched;
  if (!sheet_profile && !std::getenv("NOSHAPE_PRISM_NO_PATCH"))
  {
    ShapeIMap tf;
    TopExp::MapShapes(tool, TopAbs_FACE, tf);
    if (tf.Extent() == 1)
    {
      const TopoDS_Face patch = footprint_patch(TopoDS::Face(tf(1)), base, dir, bbox_diag({base, tool}));
      if (!patch.IsNull())
      {
        patched = TopoDS::Face(tf(1));
        tool    = patch;
      }
    }
  }
  auto split_by = [&](const TopoDS_Shape& t) {
    auto s = std::make_unique<BRepAlgoAPI_Splitter>();
    s->SetArguments(single(longPrism));
    s->SetTools(single(t));
    s->SetRunParallel(bop_parallel());
    s->SetNonDestructive(true);
    const noshape::KernelTimer timer("prism_until.split");
    s->Build(new_cancel_indicator()->Start());
    if (s->HasErrors())
      fail_op("up-to extrude: split failed: " + algo_errors(*s));
    return s;
  };
  std::unique_ptr<BRepAlgoAPI_Splitter> spp;
  // Through a row of parts: split by the nearest faces first, more only while the kept pieces reach the end or a face
  // left out could meet them (c2-fan-blade-sweep's Extrude 8, a 7.5 mm pin before 9 parts' 41 faces: 137 -> 5 ms).
  if (patched.IsNull() && !sheet_profile && ahead.size() > 8)
  {
    size_t n = 8;
    for (;;)
    {
      std::vector<TopoDS_Shape> nearest;
      for (size_t i = 0; i < n; ++i)
        nearest.push_back(ahead[i].second);
      const TopoDS_Shape t = compound_of(nearest);
      spp                  = split_by(t);
      ShapeIMap start, end;
      auto      images = [&](const TopoDS_Shape& cap, ShapeIMap& into) {
        for (TopExp_Explorer e(cap, TopAbs_FACE); e.More(); e.Next())
        {
          const auto& m = spp->Modified(e.Current());
          if (!m.IsEmpty())
            for (const TopoDS_Shape& x : m)
              into.Add(x);
          else if (!spp->IsDeleted(e.Current()))
            into.Add(e.Current());
        }
      };
      images(prism.FirstShape(), start);
      images(prism.LastShape(), end);
      bool   toEnd = false;
      double reach = -1e300;
      for (TopExp_Explorer e(spp->Shape(), TopAbs_SOLID); e.More(); e.Next())
      {
        bool touchesStart = false;
        for (TopExp_Explorer f(e.Current(), TopAbs_FACE); f.More() && !touchesStart; f.Next())
          touchesStart = start.Contains(f.Current());
        if (!touchesStart)
          continue;
        for (TopExp_Explorer f(e.Current(), TopAbs_FACE); f.More(); f.Next())
          toEnd = toEnd || end.Contains(f.Current());
        Bnd_Box kb;
        BRepBndLib::Add(e.Current(), kb, false);
        double a0, b0, c0, a1, b1, c1;
        kb.Get(a0, b0, c0, a1, b1, c1);
        for (const double x : {a0, a1})
          for (const double y : {b0, b1})
            for (const double z : {c0, c1})
              reach = std::max(reach, gp_XYZ(x, y, z).Dot(dir.XYZ()));
      }
      size_t need = n;
      while (need < ahead.size() && ahead[need].first <= reach + Precision::Confusion())
        ++need;
      if ((!toEnd && need == n) || n == ahead.size())
      {
        tool = t;
        break;
      }
      n = std::max(need, std::min(ahead.size(), 2 * n));
    }
  }
  else
    spp = split_by(tool);
  BRepAlgoAPI_Splitter& sp = *spp;
  HHist spH = history_of({longPrism, patched.IsNull() ? target : tool}, sp);
  merge_into(hist, spH);
  // (The patch's pieces as the target face's.)
  if (!patched.IsNull())
    for (const TopoDS_Shape& img : images_vec(spH, tool))
      hist->AddModified(patched, img);

  ShapeIMap startFaces, endFaces, targetFaces;
  for (TopExp_Explorer e(prism.FirstShape(), TopAbs_FACE); e.More(); e.Next())
    for (const TopoDS_Shape& img : images_vec(spH, e.Current()))
      startFaces.Add(img);
  for (TopExp_Explorer e(prism.LastShape(), TopAbs_FACE); e.More(); e.Next())
    for (const TopoDS_Shape& img : images_vec(spH, e.Current()))
      endFaces.Add(img);
  for (TopExp_Explorer e(patched.IsNull() ? target : tool, TopAbs_FACE); e.More(); e.Next())
    for (const TopoDS_Shape& img : images_vec(spH, e.Current()))
      targetFaces.Add(img);

  std::vector<TopoDS_Shape> keep;
  bool                      reachesEnd = false;
  // Curves (no face) extrude to a sheet: its pieces along the start curves are kept, as a solid's along the start cap.
  const bool sheet = !TopExp_Explorer(profile.shape, TopAbs_FACE).More();
  if (sheet)
  {
    ShapeIMap startEdges, endEdges;
    for (TopExp_Explorer e(prism.FirstShape(), TopAbs_EDGE); e.More(); e.Next())
      for (const TopoDS_Shape& img : images_vec(spH, e.Current()))
        startEdges.Add(img);
    for (TopExp_Explorer e(prism.LastShape(), TopAbs_EDGE); e.More(); e.Next())
      for (const TopoDS_Shape& img : images_vec(spH, e.Current()))
        endEdges.Add(img);
    for (TopExp_Explorer f(sp.Shape(), TopAbs_FACE); f.More(); f.Next())
    {
      bool touchesStart = false, touchesEnd = false;
      for (TopExp_Explorer e(f.Current(), TopAbs_EDGE); e.More(); e.Next())
      {
        touchesStart = touchesStart || startEdges.Contains(e.Current());
        touchesEnd   = touchesEnd || endEdges.Contains(e.Current());
      }
      if (touchesStart && !targetFaces.Contains(f.Current()))
      {
        keep.push_back(f.Current());
        reachesEnd = reachesEnd || touchesEnd;
      }
    }
  }
  for (TopExp_Explorer e(sp.Shape(), TopAbs_SOLID); e.More() && !sheet; e.Next())
  {
    bool touchesStart = false, touchesEnd = false;
    for (TopExp_Explorer f(e.Current(), TopAbs_FACE); f.More(); f.Next())
    {
      if (startFaces.Contains(f.Current()))
        touchesStart = true;
      if (endFaces.Contains(f.Current()))
        touchesEnd = true;
    }
    // A piece running past the target is left out while another stops at it (live 11-27: a block's top face up to a
    // part standing in some of it makes only the part's run through the face; with a gap under the part it fails).
    if (touchesStart && touchesEnd)
      reachesEnd = true;
    else if (touchesStart)
      keep.push_back(e.Current());
  }
  if (keep.empty() && reachesEnd)
    fail_op("up-to target does not fully bound the extruded profile");
  if (keep.empty())
    fail_op("up-to extrude produced no solid (is the profile a face?)");
  if (sheet && reachesEnd)
    fail_op("up-to target does not fully bound the extruded profile");
  if (!sheet && keep.size() > 1)
    keep = joined_pieces(keep, hist);
  TopoDS_Shape result = keep.size() == 1 ? keep[0] : compound_of(keep);
  if (sheet && keep.size() > 1)
  {
    BRep_Builder bb;
    TopoDS_Shell sh;
    bb.MakeShell(sh);
    for (const TopoDS_Shape& f : keep)
      bb.Add(sh, f);
    result = sh;
  }
  if (sheet)
    result = join_target_seam_splits(result, target, hist, false);
  if (!facets.source.empty())
  {
    occ::handle<BRepTools_History> back;
    result = unfacet_mesh(result, facets, back);
    facets.to_facets->Merge(hist);
    if (!back.IsNull())
      facets.to_facets->Merge(back);
    hist = facets.to_facets;
  }
  // Parasolid's frame of the extruded cylinders (live "core (2026-10-26)"
  // (3)): z back toward the sketch, x gp_Ax2's default, origin on the axis
  // 0.002 mm past the face's far end (Onshape extrudes blind to the target's
  // extent over the profile plus 2 um, then trims).
  {
    ShapeIMap faces;
    TopExp::MapShapes(result, TopAbs_FACE, faces);
    for (int i = 1; i <= faces.Extent(); ++i)
    {
      const TopoDS_Face&  f = TopoDS::Face(faces(i));
      BRepAdaptor_Surface fs(f, false);
      if (fs.GetType() != GeomAbs_Cylinder || !fs.Cylinder().Axis().Direction().IsParallel(dir, 1e-9))
        continue;
      const gp_Ax1 cax(fs.Cylinder().Location(), dir);
      const auto [lo, hi] = axial_extent(f, cax);
      reframe_cylinder(f, dir.Reversed(), cax.Location().Translated(gp_Vec(dir) * (hi + 2e-6)));
    }
  }

  const noshape::KernelTimer timer("prism_until.naming");
  {
    ShapeIMap inputs;
    TopExp::MapShapes(target, TopAbs_EDGE, inputs);
    TopExp::MapShapes(profile.shape, TopAbs_EDGE, inputs);
    const noshape::KernelTimer t2("prism_until.circles");
    circles_on_revolutions(result, inputs);
  }
  HistoryBuilder hb(args, result);
  hb.add_history(hist.get());
  auto moved = [&](const TopoDS_Shape& s) -> TopoDS_Shape {
    return tr ? tr->ModifiedShape(s) : s;
  };
  hb.add_mapped(0, REL_FIRST, [&](const TopoDS_Shape& s) {
    return images_of(spH, prism.FirstShape(moved(s)));
  });
  // End cap(s): result faces that come from the target only (a start cap or side lying on a target face is the
  // prism's own: cf-mortise-and-tenon's tenon starts on the mortise and runs along its top and bottom).
  ShapeIMap prismFaces;
  for (TopExp_Explorer e(longPrism, TopAbs_FACE); e.More(); e.Next())
    for (const TopoDS_Shape& img : images_vec(spH, e.Current()))
      prismFaces.Add(img);
  std::vector<TopoDS_Shape> caps;
  for (TopExp_Explorer f(result, TopAbs_FACE); f.More(); f.Next())
    if ((targetFaces.Contains(f.Current()) && !prismFaces.Contains(f.Current())) || is_mesh_face(TopoDS::Face(f.Current())))
      caps.push_back(f.Current());
  hb.add_cap(0, REL_LAST, compound_of(caps));
  const noshape::KernelTimer t3("prism_until.finish");
  return hb.finish();
}

// ---------------------------------------------------------------- revolve

namespace {
OpOut revol(const OcShape& profile, P3 origin, P3 axis, double a0, double a1, double full_start);
} // namespace

OpOut op_revol(const OcShape& profile, P3 origin, P3 axis, double a0, double a1)
{
  return revol(profile, origin, axis, a0, a1, 0.0);
}

// A full turn starting half round from the profile: its seams (Parasolid's surfaces have none) on the far side, away
// from what the profile was drawn on (c2-hunting-knife's Revolve 1: the handle's ring crossed its torus's twice, two
// edges for live's one).
OpOut op_revol_turned(const OcShape& profile, P3 origin, P3 axis)
{
  return revol(profile, origin, axis, 0.0, 2.0 * M_PI, M_PI);
}

namespace {
OpOut revol(const OcShape& profile, P3 origin, P3 axis, double a0, double a1, double full_start)
{
  check_sweepable(profile.shape);
  gp_Ax1 ax(to_pnt(origin), to_dir(axis, "revolve axis"));
  double sweep = a1 - a0;
  if (!(std::abs(sweep) > 1e-9))
    fail_invalid("revolve angle must be non-zero");
  const bool full = std::abs(sweep) >= 2.0 * M_PI - 1e-9;
  std::vector<TopoDS_Shape> args{profile.shape};
  HHist                     hist;
  TopoDS_Shape              base = profile.shape;
  std::unique_ptr<BRepBuilderAPI_Transform> tr;
  // Parasolid's revolved cylinders (live "core (2026-10-26)" (5), "fs (10-26
  // b)" (f)): z against the axis as drawn, x gp_Ax2's default, origin at
  // mid-height (re-framed below). A full turn keeps the profile where it is:
  // turning it to that x moved the seams other features are aligned with
  // (the tapping screws' crown sphere against its recess).
  const gp_Dir z_new = ax.Direction().Reversed();
  const double start = full ? full_start : a0;
  // Copied: its cylinders are re-framed in place below (see op_prism).
  {
    gp_Trsf t;
    t.SetRotation(ax, start);
    tr   = std::make_unique<BRepBuilderAPI_Transform>(base, t, true);
    base = tr->Shape();
    merge_into(hist, history_of(args, *tr));
  }
  std::unique_ptr<BRepPrimAPI_MakeRevol> rv;
  if (full)
    rv = std::make_unique<BRepPrimAPI_MakeRevol>(base, ax, false);
  else
    rv = std::make_unique<BRepPrimAPI_MakeRevol>(base, ax, sweep, false);
  if (!rv->IsDone())
    fail_op("revolve failed (does the profile cross the axis?)");
  TopoDS_Shape result = rv->Shape();
  merge_into(hist, history_of({base}, *rv));
  {
    ShapeIMap faces;
    TopExp::MapShapes(result, TopAbs_FACE, faces);
    const gp_Lin axis_line(ax);
    for (int i = 1; i <= faces.Extent(); ++i)
    {
      const TopoDS_Face&  f = TopoDS::Face(faces(i));
      BRepAdaptor_Surface fs(f, false);
      if (fs.GetType() != GeomAbs_Cylinder || !fs.Cylinder().Axis().IsParallel(ax, 1e-9)
          || axis_line.Distance(fs.Cylinder().Location()) > 1e-9 * (1 + fs.Cylinder().Radius()))
        continue;
      const auto [lo, hi] = axial_extent(f, ax);
      reframe_cylinder(f, z_new, ax.Location().Translated(gp_Vec(ax.Direction()) * ((lo + hi) / 2)));
    }
  }
  HistoryBuilder hb(args, result);
  hb.add_history(hist.get());
  if (!full)
  {
    auto moved = [&](const TopoDS_Shape& s) -> TopoDS_Shape {
      return tr ? tr->ModifiedShape(s) : s;
    };
    hb.add_mapped(0, REL_FIRST,
                  [&](const TopoDS_Shape& s) { return single(rv->FirstShape(moved(s))); });
    hb.add_mapped(0, REL_LAST,
                  [&](const TopoDS_Shape& s) { return single(rv->LastShape(moved(s))); });
  }
  return hb.finish();
}
} // namespace

// A copy of `s` whose cylinders coaxial with (`origin`, `axis`) take
// Parasolid's frame with z = `axis` and their origin at `origin` (a Hole's
// cylinders: at its start, z along the drill, live "fs (10-26 b)" (g)).
std::unique_ptr<OcShape> op_frame_cylinders_at(const OcShape& s, P3 origin, P3 axis)
{
  require_non_null(s.shape, "shape");
  const gp_Pnt o = to_pnt(origin);
  const gp_Dir z = to_dir(axis, "axis");
  BRepBuilderAPI_Copy cp(s.shape);
  const TopoDS_Shape  r = cp.Shape();
  const gp_Lin        line(o, z);
  ShapeIMap           faces;
  TopExp::MapShapes(r, TopAbs_FACE, faces);
  for (int i = 1; i <= faces.Extent(); ++i)
  {
    const TopoDS_Face&  f = TopoDS::Face(faces(i));
    BRepAdaptor_Surface fs(f, false);
    if (fs.GetType() != GeomAbs_Cylinder || !fs.Cylinder().Axis().IsParallel(gp_Ax1(o, z), 1e-9)
        || line.Distance(fs.Cylinder().Location()) > 1e-9 * (1 + fs.Cylinder().Radius()))
      continue;
    reframe_cylinder(f, z, o);
  }
  return wrap(r);
}

// The shape with its closed (periodic) faces split once across their seams,
// with the history of the split. A boolean against a tool lying close
// along one whole periodic face can fail where it works on the halves (an
// elliptic boss's face blend); the halves share the face's surface, so a
// unify merges them back.
OpOut op_divide_closed(const OcShape& s)
{
  require_non_null(s.shape, "shape");
  ShapeUpgrade_ShapeDivideClosed d(s.shape);
  d.SetNbSplitPoints(1);
  d.Perform();
  HHist h;
  if (!d.GetContext().IsNull())
    h = d.GetContext()->History();
  return make_result({s.shape}, d.Result(), h.get());
}

// ---------------------------------------------------------------- sweep

// A planar profile swept along a path of straight segments with mitred corners: a prism per segment, cut at the
// planes halving its two corners (an open path's ends square to it), the pieces fused and their faces on one surface
// merged. On an open path a segment whose two cuts cross inside the profile fails, as live's sweep (sw210-reverse-
// chain: a 40 mm profile turned round a 20 mm segment), and one meeting just at its edge holds (sw93-chain). For a profile OCCT's
// pipe can't take round the corners: one reaching the polygon's centre, where every corner's halving plane meets
// (asm-bjr-config's Sweep 1: a hexagonal cover swept from its centre to its rim; live 14 faces). History as the
// sweep's: the profile's edges generate the side faces (args: profile, path).
OpOut op_sweep_mitred_lines(const OcShape& profile, const OcShape& path)
{
  require_non_null(profile.shape, "profile");
  require_non_null(path.shape, "sweep path");
  ShapeIMap pfaces;
  TopExp::MapShapes(profile.shape, TopAbs_FACE, pfaces);
  if (pfaces.Extent() != 1)
    fail_invalid("a mitred sweep takes one profile face");
  const TopoDS_Face   face = TopoDS::Face(pfaces(1));
  BRepAdaptor_Surface fs(face, false);
  if (fs.GetType() != GeomAbs_Plane)
    fail_op("a mitred sweep takes a planar profile");
  const gp_Dir      np = fs.Plane().Axis().Direction();
  const TopoDS_Wire sw = as_wire(path.shape, "sweep path");
  const bool          closed = BRep_Tool::IsClosed(sw);
  std::vector<gp_Pnt> pts;
  TopoDS_Vertex       last;
  for (BRepTools_WireExplorer x(sw); x.More(); x.Next())
  {
    if (BRepAdaptor_Curve(x.Current()).GetType() != GeomAbs_Line)
      fail_op("a mitred sweep takes a path of straight segments");
    pts.push_back(BRep_Tool::Pnt(x.CurrentVertex()));
    TopoDS_Vertex a, b;
    TopExp::Vertices(x.Current(), a, b, true);
    last = b;
  }
  const int n = (int)pts.size();
  if (!closed && !last.IsNull())
    pts.push_back(BRep_Tool::Pnt(last));
  const int npts = (int)pts.size();
  if (n < (closed ? 3 : 2))
    fail_op("a mitred sweep takes three segments or more");
  // The path's plane (Newell's normal, an open path closed by its chord); every corner on it.
  gp_XYZ nz(0, 0, 0);
  for (int i = 0; i < npts; ++i)
    nz += pts[i].XYZ() ^ pts[(i + 1) % npts].XYZ();
  if (nz.Modulus() < 1e-12)
    fail_op("a mitred sweep takes a planar path");
  const gp_Dir        nrm(nz);
  std::vector<gp_Dir> t(n);
  std::vector<double> len(n);
  double              span = 0;
  for (int i = 0; i < n; ++i)
  {
    const gp_Vec v(pts[i], pts[(i + 1) % npts]);
    len[i] = v.Magnitude();
    if (len[i] < Precision::Confusion() || std::abs(gp_Vec(pts[0], pts[i]).Dot(gp_Vec(nrm))) > 1e-7)
      fail_op("a mitred sweep takes a planar path of segments");
    t[i] = gp_Dir(v);
    span = std::max(span, len[i]);
  }
  if (std::abs(gp_Vec(pts[0], pts[npts - 1]).Dot(gp_Vec(nrm))) > 1e-7)
    fail_op("a mitred sweep takes a planar path of segments");
  // The segment the profile stands on, square to it.
  int    k   = -1;
  gp_Pnt foot;
  for (int i = 0; i < n && k < 0; ++i)
  {
    const double c = t[i].Dot(np);
    if (std::abs(c) < 1 - 1e-9)
      continue;
    const double s = gp_Vec(pts[i], fs.Plane().Location()).Dot(gp_Vec(np)) / c;
    if (s >= -1e-9 && s <= len[i] + 1e-9)
    {
      k    = i;
      foot = pts[i].Translated(gp_Vec(t[i]) * s);
    }
  }
  if (k < 0)
    fail_op("the profile isn't square to the path");
  Bnd_Box pb;
  BRepBndLib::Add(face, pb, false);
  const double size = std::sqrt(pb.SquareExtent()) + foot.Distance(gp_Pnt((pb.CornerMin().XYZ() + pb.CornerMax().XYZ()) / 2));
  // Each corner's turn below 150 degrees (its halving plane within reach of the prisms).
  for (int i = closed ? 0 : 1; i < n; ++i)
    if (t[(i + n - 1) % n].Angle(t[i]) > 150.0 * M_PI / 180.0)
      fail_op("a path corner too sharp for a mitred sweep");
  const double ext = 4.0 * size;
  const double big = 10.0 * (size + span);
  // Everything on one side of the plane through `p` with normal `m` (a box `big` across).
  auto beyond = [&](const gp_Pnt& p, const gp_Dir& m) {
    const gp_Ax2 ax(p, m);
    const gp_Pnt o = p.Translated(gp_Vec(ax.XDirection()) * (-big / 2) + gp_Vec(ax.YDirection()) * (-big / 2));
    return BRepPrimAPI_MakeBox(gp_Ax2(o, m, ax.XDirection()), big, big, big).Shape();
  };
  std::vector<TopoDS_Shape>                                  pieces;
  std::vector<std::vector<std::pair<TopoDS_Shape, TopoDS_Shape>>> made;  // per piece: (profile edge, its side face)
  ShapeIMap                                                  pedges;
  TopExp::MapShapes(face, TopAbs_EDGE, pedges);
  const gp_Ax3 from(foot, t[k], nrm);
  for (int i = 0; i < n; ++i)
  {
    gp_Trsf place;
    place.SetDisplacement(from, gp_Ax3(pts[i].Translated(gp_Vec(t[i]) * -ext), t[i], nrm));
    BRepBuilderAPI_Transform copy(face, place, true);
    BRepPrimAPI_MakePrism    prism(copy.Shape(), gp_Vec(t[i]) * (len[i] + 2 * ext), false, true);
    if (!prism.IsDone())
      fail_op("mitred sweep: a segment's prism failed");
    const gp_Dir ms = !closed && i == 0 ? t[i] : gp_Dir(gp_Vec(t[(i + n - 1) % n]) + gp_Vec(t[i]));
    const gp_Dir me = !closed && i == n - 1 ? t[i] : gp_Dir(gp_Vec(t[i]) + gp_Vec(t[(i + 1) % n]));
    if (!closed)
    {
      // Along the segment, each profile point's start cut before its end cut.
      for (TopExp_Explorer ex(copy.Shape(), TopAbs_EDGE); ex.More(); ex.Next())
      {
        BRepAdaptor_Curve c(TopoDS::Edge(ex.Current()));
        for (int j = 0; j <= 16; ++j)
        {
          const gp_Pnt q  = c.Value(c.FirstParameter() + (c.LastParameter() - c.FirstParameter()) * j / 16.0);
          const double s0 = gp_Vec(q, pts[i]).Dot(gp_Vec(ms)) / t[i].Dot(ms);
          const double s1 = gp_Vec(q, pts[i + 1]).Dot(gp_Vec(me)) / t[i].Dot(me);
          if (s1 < s0 - 1e-7 * (1 + size))
            fail_op("mitred sweep: the profile reaches past a segment's corners");
        }
      }
    }
    BRepAlgoAPI_Cut  cut;
    cut.SetArguments(single(prism.Shape()));
    cut.SetTools(to_list({beyond(pts[i], ms.Reversed()), beyond(pts[(i + 1) % npts], me)}));
    cut.Build();
    if (cut.HasErrors())
      fail_op("mitred sweep: a segment's mitre cut failed");
    HHist ch = history_of({prism.Shape()}, cut);
    std::vector<std::pair<TopoDS_Shape, TopoDS_Shape>> sides;
    for (int e = 1; e <= pedges.Extent(); ++e)
      for (const TopoDS_Shape& g : prism.Generated(copy.ModifiedShape(pedges(e))))
        for (const TopoDS_Shape& img : images_vec(ch, g))
          sides.emplace_back(pedges(e), img);
    pieces.push_back(cut.Shape());
    made.push_back(std::move(sides));
  }
  BRepAlgoAPI_Fuse fu;
  fu.SetArguments(single(pieces[0]));
  fu.SetTools(to_list(std::vector<TopoDS_Shape>(pieces.begin() + 1, pieces.end())));
  fu.Build();
  if (fu.HasErrors())
    fail_op("mitred sweep: fusing the segments failed");
  HHist fh = history_of(pieces, fu);
  ShapeUpgrade_UnifySameDomain u(fu.Shape(), true, true, false);
  u.Build();
  const HHist         uh = u.History();
  const TopoDS_Shape& r  = u.Shape();
  HHist               h  = new BRepTools_History();
  for (const auto& sides : made)
    for (const auto& [e, f] : sides)
      for (const TopoDS_Shape& a : images_vec(fh, f))
        for (const TopoDS_Shape& b : images_vec(uh, a))
          if (b.ShapeType() == TopAbs_FACE)
            h->AddGenerated(e, b);
  std::vector<TopoDS_Shape> args{profile.shape, sw};
  return make_result(args, r, h.get());
}

// A piece of a sweep path: its start, the direction it leaves it in, and how far it runs: `len` along a line, or an
// angle about `axis` round an arc.
struct PathPiece
{
  gp_Pnt start;
  gp_Dir dir;
  bool   arc = false;
  double len = 0, angle = 0;
  gp_Ax1 axis;

  gp_Trsf along(double part) const
  {
    gp_Trsf m;
    if (arc)
      m.SetRotation(axis, angle * part);
    else
      m.SetTranslation(gp_Vec(dir) * (len * part));
    return m;
  }
};

static std::vector<PathPiece> line_and_arc_pieces(const TopoDS_Wire& w)
{
  std::vector<PathPiece> out;
  for (BRepTools_WireExplorer x(w); x.More(); x.Next())
  {
    const BRepAdaptor_Curve c(x.Current());
    const bool   back = x.Current().Orientation() == TopAbs_REVERSED;
    const double a = c.FirstParameter(), b = c.LastParameter();
    gp_Pnt       p;
    gp_Vec       d;
    c.D1(back ? b : a, p, d);
    if (d.Magnitude() < gp::Resolution())
      fail_op("sweep path: a piece without a direction");
    PathPiece s;
    s.start = p;
    s.dir   = gp_Dir(back ? d.Reversed() : d);
    if (c.GetType() == GeomAbs_Line)
      s.len = b - a;
    else if (c.GetType() == GeomAbs_Circle)
    {
      s.arc   = true;
      s.axis  = c.Circle().Axis();
      if (back)
        s.axis.Reverse();
      s.angle = b - a;
    }
    else
      fail_op("a sweep in pieces takes a path of lines and arcs");
    out.push_back(s);
  }
  return out;
}

// The part of a planar face on the side of the line (`p`, `along`) that `side` points to, null where there is none.
// `h` gathers what became of its edges.
static TopoDS_Shape face_beside(const TopoDS_Face& f, const gp_Pnt& p, const gp_Dir& side, double reach, HHist& h)
{
  const gp_Ax2       ax(p, side);
  const gp_Pnt       o = p.Translated((gp_Vec(ax.XDirection()) + gp_Vec(ax.YDirection())) * -reach);
  BRepPrimAPI_MakeBox box(gp_Ax2(o, side, ax.XDirection()), 2 * reach, 2 * reach, 2 * reach);
  BRepAlgoAPI_Common  half(f, box.Shape());
  if (half.HasErrors())
    fail_op("sweep in pieces: splitting the profile failed");
  h = history_of({f}, half);
  return half.Shape();
}

// A point of the inside of a planar face.
static std::optional<gp_Pnt> point_in(const TopoDS_Face& f)
{
  const BRepAdaptor_Surface s(f);
  constexpr int             N = 23;
  for (int i = 1; i < N; ++i)
    for (int j = 1; j < N; ++j)
    {
      const gp_Pnt2d uv(s.FirstUParameter() + (s.LastUParameter() - s.FirstUParameter()) * i / N,
                        s.FirstVParameter() + (s.LastVParameter() - s.FirstVParameter()) * j / N);
      if (BRepClass_FaceClassifier(f, uv, Precision::Confusion()).State() == TopAbs_IN)
        return s.Value(uv.X(), uv.Y());
    }
  return std::nullopt;
}

// Everything a planar profile passes through along a smooth path of lines and arcs, for a path that bends tighter
// than the profile reaches or comes back beside itself: a prism along each line; round each arc the profile's parts
// on either side of the arc's axis, each turned on its own; all fused and the faces on one surface merged. The path
// leaves the profile's plane square to it, its pieces tangent to each other within what the kernel's tolerance hides.
// History as the sweep's: the profile's edges generate the side faces, an open path's ends are the caps (args:
// profile, path).
OpOut op_sweep_through_itself(const OcShape& profile, const OcShape& path)
{
  require_non_null(profile.shape, "profile");
  require_non_null(path.shape, "sweep path");
  ShapeIMap pfaces, pedges;
  TopExp::MapShapes(profile.shape, TopAbs_FACE, pfaces);
  if (pfaces.Extent() != 1)
    fail_invalid("a sweep in pieces takes one profile face");
  const TopoDS_Face         face = TopoDS::Face(pfaces(1));
  const BRepAdaptor_Surface fs(face, false);
  if (fs.GetType() != GeomAbs_Plane)
    fail_op("a sweep in pieces takes a planar profile");
  TopExp::MapShapes(face, TopAbs_EDGE, pedges);
  const gp_Dir                 np     = fs.Plane().Axis().Direction();
  const TopoDS_Wire            sw     = as_wire(path.shape, "sweep path");
  const bool                   closed = BRep_Tool::IsClosed(sw);
  const std::vector<PathPiece> run    = line_and_arc_pieces(sw);
  const int                    n      = (int)run.size();
  Bnd_Box                      pb;
  BRepBndLib::Add(face, pb, false);
  const gp_Pnt middle((pb.CornerMin().XYZ() + pb.CornerMax().XYZ()) / 2);

  // Where the path crosses the profile's plane square to it, nearest the profile.
  int    k = -1;
  double part = 0, nearest = std::numeric_limits<double>::max();
  gp_Pnt foot;
  auto   crossing = [&](int i, double t) {
    if (t < -1e-9 || t > 1 + 1e-9)
      return;
    const gp_Pnt p = run[i].start.Transformed(run[i].along(t));
    if (std::abs(gp_Vec(p, fs.Plane().Location()).Dot(gp_Vec(np))) > Precision::Confusion())
      return;
    if (const double d = p.Distance(middle); d < nearest - Precision::Confusion())
    {
      nearest = d;
      k       = i;
      part    = t;
      foot    = p;
    }
  };
  for (int i = 0; i < n; ++i)
  {
    const PathPiece& s = run[i];
    if (!s.arc)
    {
      if (const double c = s.dir.Dot(np); std::abs(c) > 1 - 1e-9)
        crossing(i, gp_Vec(s.start, fs.Plane().Location()).Dot(gp_Vec(np)) / c / s.len);
      continue;
    }
    if (std::abs(s.axis.Direction().Dot(np)) > 1e-6)
      continue;
    for (const gp_Dir& d : {np, np.Reversed()})
    {
      double a = s.dir.AngleWithRef(d, s.axis.Direction());
      if (a < -1e-6)
        a += 2 * M_PI;
      crossing(i, a / s.angle);
    }
  }
  if (k < 0)
    fail_op("the profile isn't square to the path");
  const double size = std::sqrt(pb.SquareExtent()) + foot.Distance(middle);

  // How the profile is turned at each piece's start.
  auto kink = [&](const gp_Dir& from, const gp_Dir& to) {
    if (from.Angle(to) * size > 0.5 * Precision::Confusion())
      fail_op("a sweep in pieces takes a smooth path");
    gp_Trsf t;
    t.SetRotation(gp_Quaternion(gp_Vec(from), gp_Vec(to)));
    return t;
  };
  auto turning = [&](int i, double t) {
    gp_Trsf r;
    if (run[i].arc)
      r.SetRotation(gp_Ax1(gp_Pnt(0, 0, 0), run[i].axis.Direction()), run[i].angle * t);
    return r;
  };
  auto leaving = [&](int i) { return run[i].dir.Transformed(turning(i, 1)); };
  std::vector<gp_Trsf> turn(n);
  const gp_Dir         tf = run[k].dir.Transformed(turning(k, part));
  turn[k]                 = turning(k, -part) * kink(tf.Dot(np) > 0 ? np : np.Reversed(), tf);
  for (int j = 1; j < (closed ? n : n - k); ++j)
  {
    const int a = (k + j - 1) % n, b = (k + j) % n;
    turn[b] = kink(leaving(a), run[b].dir) * turning(a, 1) * turn[a];
  }
  for (int i = k - 1; !closed && i >= 0; --i)
    turn[i] = turning(i, -1) * kink(run[i + 1].dir, leaving(i)) * turn[i + 1];
  if (closed)
  {
    const int     a     = (k + n - 1) % n;
    const gp_Trsf round = turn[k].Inverted() * kink(leaving(a), run[k].dir) * turning(a, 1) * turn[a];
    gp_Vec        axis;
    double        angle = 0;
    round.GetRotation().GetVectorAndAngle(axis, angle);
    if (std::min(std::abs(angle), std::abs(2 * M_PI - std::abs(angle))) * size > Precision::Confusion())
      fail_op("a sweep in pieces: the profile comes round turned");
  }

  std::vector<TopoDS_Shape>                          pieces, first, last;
  std::vector<std::pair<TopoDS_Shape, TopoDS_Shape>> sides;  // (profile edge, its side face)
  std::vector<gp_Pnt>                                within;
  double                                             total = 0, largest = 0;
  gp_Trsf                                            back;
  back.SetTranslation(gp_Vec(foot, gp_Pnt(0, 0, 0)));
  for (int i = 0; i < n; ++i)
  {
    const PathPiece& s = run[i];
    gp_Trsf          place;
    place.SetTranslation(gp_Vec(gp_Pnt(0, 0, 0), s.start));
    BRepBuilderAPI_Transform copy(face, place * turn[i] * back, true);
    const TopoDS_Face        at = TopoDS::Face(copy.Shape());
    auto add = [&](auto& mk, const TopoDS_Shape& base, const HHist& h) {
      if (!mk.IsDone())
        fail_op("a sweep in pieces: a piece failed");
      GProp_GProps g;
      BRepGProp::VolumeProperties(mk.Shape(), g);
      total += std::abs(g.Mass());
      largest = std::max(largest, std::abs(g.Mass()));
      pieces.push_back(mk.Shape());
      if (const auto p = point_in(TopoDS::Face(base)))
        for (const double t : {0.1, 0.3, 0.5, 0.7, 0.9})
          within.push_back(p->Transformed(s.along(t)));
      for (int e = 1; e <= pedges.Extent(); ++e)
        for (const TopoDS_Shape& part_of : h.IsNull() ? std::vector<TopoDS_Shape>{copy.ModifiedShape(pedges(e))} : images_vec(h, copy.ModifiedShape(pedges(e))))
          for (const TopoDS_Shape& g2 : mk.Generated(part_of))
            sides.emplace_back(pedges(e), g2);
      if (!closed && i == 0)
        first.push_back(mk.FirstShape());
      if (!closed && i == n - 1)
        last.push_back(mk.LastShape());
    };
    if (!s.arc)
    {
      BRepPrimAPI_MakePrism prism(at, gp_Vec(s.dir) * s.len);
      add(prism, at, HHist());
      continue;
    }
    gp_Vec out(s.axis.Location(), s.start);
    out -= gp_Vec(s.axis.Direction()) * out.Dot(gp_Vec(s.axis.Direction()));
    for (const gp_Vec& side : {out, out.Reversed()})
    {
      HHist              h;
      const TopoDS_Shape half = face_beside(at, s.axis.Location().Translated(gp_Vec(s.axis.Direction()) * gp_Vec(s.axis.Location(), s.start).Dot(gp_Vec(s.axis.Direction()))), gp_Dir(side), 4 * (size + out.Magnitude()), h);
      for (TopExp_Explorer x(half, TopAbs_FACE); x.More(); x.Next())
      {
        BRepPrimAPI_MakeRevol revol = s.angle > 2 * M_PI - 1e-9 ? BRepPrimAPI_MakeRevol(x.Current(), s.axis) : BRepPrimAPI_MakeRevol(x.Current(), s.axis, s.angle);
        add(revol, x.Current(), h);
      }
    }
  }
  TopoDS_Shape all = pieces.at(0);
  HHist        fh;
  if (pieces.size() > 1)
  {
    BRepAlgoAPI_Fuse fu;
    fu.SetArguments(single(pieces[0]));
    fu.SetTools(to_list(std::vector<TopoDS_Shape>(pieces.begin() + 1, pieces.end())));
    fu.Build();
    if (fu.HasErrors())
      fail_op("a sweep in pieces: fusing the pieces failed");
    fh  = history_of(pieces, fu);
    all = fu.Shape();
  }
  ShapeUpgrade_UnifySameDomain u(all, true, true, false);
  u.Build();
  const HHist         uh = u.History();
  const TopoDS_Shape& r  = u.Shape();

  // One body, no smaller than its largest piece and no larger than all of them, with every piece's middle inside.
  ShapeIMap solids;
  TopExp::MapShapes(r, TopAbs_SOLID, solids);
  if (solids.Extent() != 1)
    fail_op("a sweep in pieces: the pieces don't make one body");
  GProp_GProps g;
  BRepGProp::VolumeProperties(r, g);
  if (g.Mass() < largest * (1 - 1e-4) || g.Mass() > total * (1 + 1e-4))
    fail_op("a sweep in pieces: the body misses a piece");
  BRepClass3d_SolidClassifier in(solids(1));
  for (const gp_Pnt& p : within)
  {
    in.Perform(p, Precision::Confusion());
    if (in.State() != TopAbs_IN)
      fail_op("a sweep in pieces: the body misses a piece");
  }

  auto became = [&](const TopoDS_Shape& f) {
    std::vector<TopoDS_Shape> out;
    for (const TopoDS_Shape& a : fh.IsNull() ? std::vector<TopoDS_Shape>{f} : images_vec(fh, f))
      for (const TopoDS_Shape& b : images_vec(uh, a))
        if (b.ShapeType() == TopAbs_FACE)
          out.push_back(b);
    return out;
  };
  HHist h = new BRepTools_History();
  for (const auto& [e, f] : sides)
    for (const TopoDS_Shape& b : became(f))
      h->AddGenerated(e, b);
  HistoryBuilder hb({profile.shape, sw}, r);
  hb.add_history(h.get());
  auto caps = [&](uint8_t relation, const std::vector<TopoDS_Shape>& ends) {
    ShapeIMap seen;
    for (const TopoDS_Shape& c : ends)
      for (TopExp_Explorer x(c, TopAbs_FACE); x.More(); x.Next())
        for (const TopoDS_Shape& b : became(x.Current()))
          if (!seen.Contains(b))
          {
            seen.Add(b);
            hb.add_cap(0, relation, b);
          }
  };
  caps(REL_FIRST, first);
  caps(REL_LAST, last);
  return hb.finish();
}

OpOut op_pipe(const OcShape& profile, const OcShape& spine)
{
  check_sweepable(profile.shape);
  TopoDS_Wire            sw = as_wire(spine.shape, "sweep path");
  BRepOffsetAPI_MakePipe mk(sw, profile.shape, GeomFill_IsCorrectedFrenet, false);
  mk.Build();
  if (!mk.IsDone())
    fail_op("sweep failed");
  std::vector<TopoDS_Shape> args{profile.shape, sw};
  HHist                     h = history_of(args, mk);
  HistoryBuilder            hb(args, mk.Shape());
  hb.add_history(h.get());
  hb.add_cap(0, REL_FIRST, mk.FirstShape());
  hb.add_cap(0, REL_LAST, mk.LastShape());
  return hb.finish();
}

// Onshape's helix curve by its form (make_helix's): degree 2, rational, double knots between its 9° arcs, weights 1
// at the arcs' ends and one weight below 1 in their middles. A helix too short to fit (a helical gear's tooth: a
// small part of a turn, one arc) is known by it.
static bool helix_arcs(const TopoDS_Edge& e)
{
  double                          f, l;
  const occ::handle<Geom_Curve>   c = BRep_Tool::Curve(e, f, l);
  occ::handle<Geom_BSplineCurve>  b = occ::down_cast<Geom_BSplineCurve>(c);
  if (b.IsNull())
    if (auto t = occ::down_cast<Geom_TrimmedCurve>(c))
      b = occ::down_cast<Geom_BSplineCurve>(t->BasisCurve());
  if (b.IsNull() || b->Degree() != 2 || !b->IsRational() || b->NbPoles() != 2 * b->NbKnots() - 1)
    return false;
  for (int k = 2; k < b->NbKnots(); ++k)
    if (b->Multiplicity(k) != 2)
      return false;
  const double w = b->Weight(2);
  if (!(w < 1.0 - 1e-12))
    return false;
  for (int i = 1; i <= b->NbPoles(); ++i)
    if (std::abs(b->Weight(i) - (i % 2 == 1 ? 1.0 : w)) > 1e-12)
      return false;
  return true;
}

// A curve that winds round one axis at one radius, rising evenly with the angle: a helix in 3D (Onshape's,
// Parasolid's 9° rational arcs as make_helix builds a cylindrical one: 8 nm off the exact helix in height, its
// tangent's slope varying 2.6e-4 within an arc). Its start, axis frame (Z the way it rises), radius, pitch, height
// and turning sense, or nothing.
struct HelixFit
{
  gp_Ax3 ax;
  double radius = 0, pitch = 0, height = 0;
  bool   left = false;
};

static std::optional<HelixFit> helix_like_edge(const TopoDS_Edge& e)
{
  double f, l;
  if (BRep_Tool::Curve(e, f, l).IsNull())
    return std::nullopt;
  BRepAdaptor_Curve c(e);
  // Sampled at a B-spline's knots when it has enough or is Onshape's helix (the arcs' ends, where the tangent's
  // slope is the helix's).
  std::vector<double> at;
  if (c.GetType() == GeomAbs_BSplineCurve)
  {
    const occ::handle<Geom_BSplineCurve> b  = c.BSpline();
    const int                            nk = b->NbKnots();
    // (Every knot, up to 4000 spans: 9° apart, never half a turn, as the turned angle is unwrapped.)
    if (nk >= 25 || (nk >= 3 && helix_arcs(e)))
    {
      const int m = std::min(nk - 1, 4000);
      for (int i = 0; i <= m; ++i)
        at.push_back(b->Knot(1 + (int)std::lround((double)(nk - 1) * i / m)));
    }
  }
  if (at.empty())
    for (int i = 0; i <= 96; ++i)
      at.push_back(f + (l - f) * i / 96);
  const int           n = (int)at.size() - 1;
  std::vector<gp_Pnt> p(n + 1);
  std::vector<gp_Vec> t(n + 1);
  for (int i = 0; i <= n; ++i)
  {
    c.D1(at[(size_t)i], p[i], t[i]);
    if (t[i].Magnitude() < 1e-12)
      return std::nullopt;
    t[i].Normalize();
  }
  // The axis: the tangents make one angle with it (three of them, apart).
  if (n < 2)
    return std::nullopt;
  int    i1 = std::max(1, n / 3), i2 = std::max(i1 + 1, 2 * n / 3);
  gp_Vec axis = (t[i1] - t[0]).Crossed(t[i2] - t[0]);
  // (Else the pair turned furthest apart: a third and two thirds of a 3-turn helix's knots are whole turns, one
  // tangent.)
  const int step = std::max(1, n / 16);
  for (int a = 1; a < n && axis.Magnitude() < 1e-6; a += step)
    for (int b = a + 1; b <= n; b += step)
    {
      const gp_Vec v = (t[a] - t[0]).Crossed(t[b] - t[0]);
      if (v.SquareMagnitude() > axis.SquareMagnitude())
        axis = v, i1 = a, i2 = b;
    }
  if (axis.Magnitude() < 1e-12)
    return std::nullopt;
  axis.Normalize();
  const double c0 = t[0].Dot(axis);
  if (std::abs(c0) < 1e-9 || std::abs(c0) > 1 - 1e-9)
    return std::nullopt;
  for (const gp_Vec& v : t)
    if (std::abs(v.Dot(axis) - c0) > 1e-3)
      return std::nullopt;
  // The centre: the points' projections across the axis lie on one circle.
  auto flat = [&](const gp_Pnt& q) { return gp_Vec(q.XYZ()) - axis * gp_Vec(q.XYZ()).Dot(axis); };
  const gp_Vec a = flat(p[0]), b = flat(p[i1]), cc = flat(p[i2]);
  const gp_Vec ab = b - a, ac = cc - a, wv = ab.Crossed(ac);
  if (wv.SquareMagnitude() < 1e-30)
    return std::nullopt;
  const gp_Vec centre = a + (wv.Crossed(ab) * ac.SquareMagnitude() + ac.Crossed(wv) * ab.SquareMagnitude()) / (2 * wv.SquareMagnitude());
  const double r = (a - centre).Magnitude();
  for (const gp_Pnt& q : p)
    if (std::abs((flat(q) - centre).Magnitude() - r) > 1e-6 * std::max(r, 1e-3))
      return std::nullopt;
  // Height linear in the turned angle.
  const gp_Vec e1 = (a - centre) / r, e2 = axis.Crossed(e1);
  auto angle = [&](const gp_Pnt& q) {
    const gp_Vec d = flat(q) - centre;
    return std::atan2(d.Dot(e2), d.Dot(e1));
  };
  std::vector<double> phi{0.0};
  for (int i = 1; i <= n; ++i)
  {
    double d = angle(p[i]) - angle(p[i - 1]);
    d -= std::round(d / (2 * M_PI)) * 2 * M_PI;
    phi.push_back(phi.back() + d);
  }
  if (std::abs(phi.back()) < 1e-9)
    return std::nullopt;
  const double h0 = gp_Vec(p[0].XYZ()).Dot(axis), rise = (gp_Vec(p[n].XYZ()).Dot(axis) - h0) / phi.back();
  const double tol = 1e-6 * std::max(r, 1e-3) + 1e-5 * std::abs(rise) * 2 * M_PI;
  for (int i = 0; i <= n; ++i)
    if (std::abs(gp_Vec(p[i].XYZ()).Dot(axis) - h0 - rise * phi[i]) > tol)
      return std::nullopt;
  if (std::abs(rise) < 1e-12)
    return std::nullopt;
  // Z the way it rises; turning about it left (clockwise seen from its tip) or right.
  const bool   up = rise * phi.back() > 0;
  const gp_Dir Z(up ? axis : -axis);
  const gp_Pnt o(centre.XYZ() + axis.XYZ() * h0);
  HelixFit h;
  h.ax     = gp_Ax3(o, Z, gp_Dir(e1));
  h.radius = r;
  h.pitch  = std::abs(rise) * 2 * M_PI;
  h.height = std::abs(rise * phi.back());
  h.left   = (up ? phi.back() : -phi.back()) < 0;
  return h;
}

// [`helix_like_edge`] for Rust: start (on the axis), Z, X, radius, pitch, height, left (1 / 0); empty for no helix.
rust::Vec<double> edge_helix_fit(const OcShape& es)
{
  rust::Vec<double> r;
  const auto        h = helix_like_edge(as_edge(es.shape, "shape"));
  if (!h)
    return r;
  for (const gp_XYZ& x : {h->ax.Location().XYZ(), h->ax.Direction().XYZ(), h->ax.XDirection().XYZ()})
  {
    r.push_back(x.X());
    r.push_back(x.Y());
    r.push_back(x.Z());
  }
  for (double v : {h->radius, h->pitch, h->height, h->left ? 1.0 : 0.0})
    r.push_back(v);
  return r;
}

// Whether every edge of the path is a helix: a straight, sloped line on a
// cylindrical or conical surface (as make_helix builds a conical one), or a helix in 3D (a cylindrical one).
static bool is_helix_path(const TopoDS_Wire& w)
{
  bool any = false;
  for (TopExp_Explorer e(w, TopAbs_EDGE); e.More(); e.Next())
  {
    occ::handle<Geom2d_Curve> pc;
    occ::handle<Geom_Surface> sf;
    TopLoc_Location           loc;
    double                    f, l;
    BRep_Tool::CurveOnSurface(TopoDS::Edge(e.Current()), pc, sf, loc, f, l);
    if ((pc.IsNull() || sf.IsNull()) && (helix_arcs(TopoDS::Edge(e.Current())) || helix_like_edge(TopoDS::Edge(e.Current()))))
    {
      any = true;
      continue;
    }
    if (pc.IsNull() || sf.IsNull())
      return false;
    occ::handle<Geom2d_Line> line = occ::down_cast<Geom2d_Line>(pc);
    if (line.IsNull() || (occ::down_cast<Geom_CylindricalSurface>(sf).IsNull() && occ::down_cast<Geom_ConicalSurface>(sf).IsNull()))
      return false;
    const gp_Dir2d d = line->Direction();
    if (std::abs(d.X()) < 1e-9 || std::abs(d.Y()) < 1e-9)
      return false;
    any = true;
  }
  return any;
}

// The axis of a helical sweep path (one edge whose curve lies on a cylinder, or a helix in 3D), or nothing.
static std::optional<gp_Ax1> helix_path_axis(const TopoDS_Wire& w)
{
  TopExp_Explorer one(w, TopAbs_EDGE);
  if (!one.More())
    return std::nullopt;
  const TopoDS_Edge e = TopoDS::Edge(one.Current());
  one.Next();
  if (one.More())
    return std::nullopt;
  occ::handle<Geom2d_Curve> pc;
  occ::handle<Geom_Surface> sf;
  TopLoc_Location           l;
  double                    f, t;
  BRep_Tool::CurveOnSurface(e, pc, sf, l, f, t);
  if (const occ::handle<Geom_CylindricalSurface> cy = occ::down_cast<Geom_CylindricalSurface>(sf); !pc.IsNull() && !cy.IsNull())
    return cy->Axis().Transformed(l.Transformation());
  if (const auto h = helix_like_edge(e))
    return h->ax.Axis();
  return std::nullopt;
}

// Curves on `cyl` for the edges of `face` (one wire, already on it), each from its 3D curve with its angle unwrapped
// along it, each edge's turn joined to the one before round the wire: a strip round more than a turn (a thread's flat
// crest, nuts Sweep 1), whose curves projection wraps into one period. False when the face doesn't then check valid.
static bool unwrapped_cylinder_pcurves(const TopoDS_Face& face, const occ::handle<Geom_CylindricalSurface>& cyl, double tol)
{
  int wires = 0;
  for (TopExp_Explorer w(face, TopAbs_WIRE); w.More(); w.Next())
    ++wires;
  if (wires != 1)
    return false;
  const gp_Ax3 pos = cyl->Position();
  BRep_Builder bb;
  std::vector<TopoDS_Edge> seen;
  std::optional<gp_Pnt2d>  first, end;
  for (BRepTools_WireExplorer we(BRepTools::OuterWire(face), face); we.More(); we.Next())
  {
    const TopoDS_Edge e = we.Current();
    if (BRep_Tool::Degenerated(e) || std::any_of(seen.begin(), seen.end(), [&](const TopoDS_Edge& x) { return x.IsSame(e); }))
      return false;
    seen.push_back(e);
    const BRepAdaptor_Curve ac(e);
    const double            a = ac.FirstParameter(), b = ac.LastParameter();
    const int               m = 256;
    occ::handle<NCollection_HArray1<gp_Pnt2d>> pts = new NCollection_HArray1<gp_Pnt2d>(1, m + 1);
    occ::handle<NCollection_HArray1<double>>   ts  = new NCollection_HArray1<double>(1, m + 1);
    double                                     prev = 0;
    for (int j = 0; j <= m; ++j)
    {
      const double t = a + (b - a) * j / m;
      double       u, v;
      ElSLib::CylinderParameters(pos, cyl->Radius(), ac.Value(t), u, v);
      if (j > 0)
        u += 2 * M_PI * std::round((prev - u) / (2 * M_PI));
      prev = u;
      ts->SetValue(j + 1, t);
      pts->SetValue(j + 1, gp_Pnt2d(u, v));
    }
    const bool   forward = e.Orientation() != TopAbs_REVERSED;
    const double start   = (forward ? pts->Value(1) : pts->Value(m + 1)).X();
    const double shift   = end ? 2 * M_PI * std::round((end->X() - start) / (2 * M_PI)) : 0;
    for (int j = 1; j <= m + 1; ++j)
      pts->ChangeValue(j).SetX(pts->Value(j).X() + shift);
    if (!first)
      first = forward ? pts->Value(1) : pts->Value(m + 1);
    end = forward ? pts->Value(m + 1) : pts->Value(1);
    Geom2dAPI_Interpolate gi(pts, ts, false, 1e-12);
    gi.Perform();
    if (!gi.IsDone())
      return false;
    bb.UpdateEdge(e, gi.Curve(), cyl, TopLoc_Location(), BRep_Tool::Tolerance(e));
  }
  if (!first || std::abs(first->X() - end->X()) * cyl->Radius() > 1e3 * tol || std::abs(first->Y() - end->Y()) > 1e3 * tol)
    return false;
  BRepLib::SameParameter(face, tol, true);
  return BRepCheck_Analyzer(face).IsValid();
}

// Along a helix, a profile arc round the helix's axis sweeps a piece of that axis's cylinder: OCCT's swept surface is a
// B-spline within its tolerance of it, and a Boolean with the cylinder itself (a helical gear's addendum on its blank)
// left nanometre slivers, a non-manifold result (scissor-lift's herringbone gear). Each such face on the exact
// cylinder, its edges' curves on it made again; a face that doesn't check valid then stays as it was.
static void exact_helical_cylinders(BRepOffsetAPI_MakePipeShell& mk, const std::vector<TopoDS_Shape>& profiles, const gp_Ax1& axis, double tol)
{
  const gp_Lin line(axis);
  for (const TopoDS_Shape& p : profiles)
    for (TopExp_Explorer pe(p, TopAbs_EDGE); pe.More(); pe.Next())
    {
      // (A profile line parallel to the axis sweeps one too: a thread's flat crest or root, nuts Sweep 1.)
      const BRepAdaptor_Curve pc(TopoDS::Edge(pe.Current()));
      double                  radius = 0;
      if (pc.GetType() == GeomAbs_Circle)
      {
        const gp_Circ ci = pc.Circle();
        if (std::abs(std::abs(ci.Axis().Direction().Dot(axis.Direction())) - 1) > 1e-9 || line.Distance(ci.Location()) > tol)
          continue;
        radius = ci.Radius();
      }
      else if (pc.GetType() == GeomAbs_Line)
      {
        const gp_Lin pl = pc.Line();
        if (std::abs(std::abs(pl.Direction().Dot(axis.Direction())) - 1) > 1e-9)
          continue;
        radius = line.Distance(pl.Location());
      }
      if (radius <= tol)
        continue;
      for (const TopoDS_Shape& g : mk.Generated(pe.Current()))
      {
        if (g.ShapeType() != TopAbs_FACE)
          continue;
        const TopoDS_Face               face = TopoDS::Face(g);
        TopLoc_Location                 fl;
        const occ::handle<Geom_Surface> old = BRep_Tool::Surface(face, fl);
        if (old.IsNull() || !occ::down_cast<Geom_CylindricalSurface>(old).IsNull())
          continue;
        double u0, u1, v0, v1;
        BRepTools::UVBounds(face, u0, u1, v0, v1);
        const gp_Trsf ft = fl.Transformation();
        bool          on = true;
        gp_XYZ        mid;
        for (int i = 0; i <= 6 && on; ++i)
          for (int j = 0; j <= 6 && on; ++j)
          {
            const gp_Pnt q = old->Value(u0 + (u1 - u0) * i / 6, v0 + (v1 - v0) * j / 6).Transformed(ft);
            on = std::abs(line.Distance(q) - radius) <= std::max(tol, 1e-6); // (OCCT's fit: 0.34 um off at r 10 mm)
            if (i == 3 && j == 3)
              mid = q.XYZ();
          }
        if (!on)
          continue;
        // (The surface's normal at the middle against the radial direction: an indirect frame where it points in. Its
        // X opposite the middle, so the face lies round u = pi, clear of the seam.)
        const gp_XYZ radial = mid - line.Location().XYZ() - axis.Direction().XYZ() * (mid - line.Location().XYZ()).Dot(axis.Direction().XYZ());
        if (radial.Modulus() < tol)
          continue;
        GeomLProp_SLProps props(old, (u0 + u1) / 2, (v0 + v1) / 2, 1, 1e-9);
        if (!props.IsNormalDefined())
          continue;
        gp_Ax3 frame(line.Location(), axis.Direction(), gp_Dir(radial.Reversed()));
        if (props.Normal().Transformed(ft).XYZ().Dot(radial) < 0)
          frame.YReverse();
        const occ::handle<Geom_CylindricalSurface> cyl = new Geom_CylindricalSurface(frame, radius);
        std::vector<std::tuple<TopoDS_Edge, occ::handle<Geom2d_Curve>, double, double>> saved;
        for (TopExp_Explorer fe(face, TopAbs_EDGE); fe.More(); fe.Next())
        {
          const TopoDS_Edge e = TopoDS::Edge(fe.Current());
          double            a, b;
          saved.emplace_back(e, BRep_Tool::CurveOnSurface(e, face, a, b), a, b);
        }
        const double ftol = BRep_Tool::Tolerance(face);
        BRep_Builder bb;
        bb.UpdateFace(face, cyl, TopLoc_Location(), ftol);
        bool done = true;
        for (const auto& [e, c2, a, b] : saved)
        {
          bb.UpdateEdge(e, occ::handle<Geom2d_Curve>(), old, fl, 0.0);
          ShapeFix_Edge sfe;
          sfe.FixAddPCurve(e, face, false, tol);
          double x, y;
          done = done && !BRep_Tool::CurveOnSurface(e, face, x, y).IsNull();
        }
        if (done)
        {
          BRepLib::SameParameter(face, tol, true);
          done = BRepCheck_Analyzer(face).IsValid();
        }
        if (!done)
          done = unwrapped_cylinder_pcurves(face, cyl, tol);
        if (done)
          continue;
        for (const auto& [e, c2, a, b] : saved)
        {
          bb.UpdateEdge(e, occ::handle<Geom2d_Curve>(), cyl, TopLoc_Location(), 0.0);
          bb.UpdateEdge(e, c2, old, fl, BRep_Tool::Tolerance(e));
          bb.Range(e, old, fl, a, b);
        }
        bb.UpdateFace(face, old, fl, ftol);
      }
    }
}

// The exact sweep of a profile curve along a planar path, the frame turning with the path's tangent in its plane (profile
// control None): S(u, v) = C(v) + R(v) (P(u) - C(v0)), u and v each curve's own parameter. S, Su, Sv and Suv.
struct PlanarSweep
{
  const BRepAdaptor_Curve& prof;
  const BRepAdaptor_Curve& path;
  gp_XYZ                   n, c0, e10, e20;
  void frame(double v, gp_XYZ& C, gp_XYZ& dC, gp_XYZ& e1, gp_XYZ& e2, gp_XYZ& de1, gp_XYZ& de2) const
  {
    gp_Pnt p;
    gp_Vec d1, d2;
    path.D2(v, p, d1, d2);
    const double l = d1.Magnitude();
    e1             = d1.XYZ() / l;
    de1            = (d2.XYZ() - e1 * e1.Dot(d2.XYZ())) / l;
    e2             = n.Crossed(e1);
    de2            = n.Crossed(de1);
    C              = p.XYZ();
    dC             = d1.XYZ();
  }
  void eval(double u, double v, gp_XYZ out[4]) const
  {
    gp_Pnt p;
    gp_Vec dp;
    prof.D1(u, p, dp);
    gp_XYZ C, dC, e1, e2, de1, de2;
    frame(v, C, dC, e1, e2, de1, de2);
    const gp_XYZ w = p.XYZ() - c0, q = dp.XYZ();
    const double w1 = w.Dot(e10), w2 = w.Dot(e20), w3 = w.Dot(n), q1 = q.Dot(e10), q2 = q.Dot(e20), q3 = q.Dot(n);
    out[0] = C + e1 * w1 + e2 * w2 + n * w3;
    out[1] = e1 * q1 + e2 * q2 + n * q3;
    out[2] = dC + de1 * w1 + de2 * w2;
    out[3] = de1 * q1 + de2 * q2;
  }
};

// The cubic Bezier of a Hermite span (ends and derivatives, span length h) at s in [0, 1].
static gp_XYZ hermite_at(const gp_XYZ& p0, const gp_XYZ& d0, const gp_XYZ& p3, const gp_XYZ& d3, double h, double s)
{
  const double b0 = (1 - s) * (1 - s) * (1 - s), b1 = 3 * s * (1 - s) * (1 - s), b2 = 3 * s * s * (1 - s), b3 = s * s * s;
  return p0 * b0 + (p0 + d0 * (h / 3)) * b1 + (p3 - d3 * (h / 3)) * b2 + p3 * b3;
}

// Live's end derivative scale: the least-squares length of the end derivative over the end span's 9 samples, the
// span's other three poles fixed.
static double end_derivative_scale(const std::function<void(double, gp_XYZ&, gp_XYZ&)>& f, double t0, double t1, bool start)
{
  gp_XYZ p0, d0, p3, d3;
  f(t0, p0, d0);
  f(t1, p3, d3);
  const double h = t1 - t0;
  double       num = 0, den = 0;
  for (int k = 0; k <= 8; ++k)
  {
    const double s = k / 8.0, b0 = (1 - s) * (1 - s) * (1 - s), b1 = 3 * s * (1 - s) * (1 - s), b2 = 3 * s * s * (1 - s),
                 b3 = s * s * s;
    const gp_XYZ base = p0 * (b0 + b1) + p3 * (b2 + b3) + (start ? d3 * (-b2 * h / 3) : d0 * (b1 * h / 3));
    const gp_XYZ g    = start ? d0 * (b1 * h / 3) : d3 * (-b2 * h / 3);
    gp_XYZ       e, de;
    f(t0 + s * h, e, de);
    num += g.Dot(e - base);
    den += g.SquareModulus();
  }
  return den > 0 ? num / den : 1.0;
}

static bool spline_type(const BRepAdaptor_Curve& c)
{
  return c.GetType() == GeomAbs_BSplineCurve || c.GetType() == GeomAbs_BezierCurve;
}

// The plane of a spline curve's poles (its unit normal), when they all lie in one.
static std::optional<gp_XYZ> spline_plane(const BRepAdaptor_Curve& c)
{
  std::vector<gp_XYZ> p;
  if (c.GetType() == GeomAbs_BSplineCurve)
  {
    const occ::handle<Geom_BSplineCurve> s = c.BSpline();
    for (int i = 1; i <= s->NbPoles(); ++i)
      p.push_back(s->Pole(i).XYZ());
  }
  else
  {
    const occ::handle<Geom_BezierCurve> s = c.Bezier();
    for (int i = 1; i <= s->NbPoles(); ++i)
      p.push_back(s->Pole(i).XYZ());
  }
  gp_XYZ n;
  double size = 0;
  for (size_t i = 1; i < p.size(); ++i)
  {
    size = std::max(size, (p[i] - p[0]).Modulus());
    for (size_t j = i + 1; j < p.size(); ++j)
    {
      const gp_XYZ c2 = (p[i] - p[0]).Crossed(p[j] - p[0]);
      if (c2.Modulus() > n.Modulus())
        n = c2;
    }
  }
  if (!(n.Modulus() > 1e-6 * size * size))
    return std::nullopt;
  n.Normalize();
  for (const gp_XYZ& q : p)
    if (std::abs((q - p[0]).Dot(n)) > 1e-9 * std::max(size, 1e-3))
      return std::nullopt;
  return n;
}

// A spline profile edge swept along one planar spline path (profile control None): live's surface is a C1 bicubic
// Hermite fit of the exact sweep, nodes uniform in each curve's own parameter, the spans of each direction doubled until
// within 10 um; inner nodes exact (point, both derivatives, twist), the end derivatives scaled by their span's
// least-squares fit (live manualblend-sweep1-surface-1206: poles within 0.01 um). The pipe shell's face takes it, its
// edges the surface's isos; where anything doesn't hold the face stays as it was.
static void hermite_sweep_face(BRepOffsetAPI_MakePipeShell& mk, const TopoDS_Wire& profile, const TopoDS_Wire& path)
{
  std::vector<TopoDS_Edge> pe, se;
  for (TopExp_Explorer x(profile, TopAbs_EDGE); x.More(); x.Next())
    pe.push_back(TopoDS::Edge(x.Current()));
  for (TopExp_Explorer x(path, TopAbs_EDGE); x.More(); x.Next())
    se.push_back(TopoDS::Edge(x.Current()));
  if (pe.size() != 1 || se.size() != 1 || BRep_Tool::IsClosed(profile))
    return;
  const BRepAdaptor_Curve prof(pe[0]), sp(se[0]);
  if (!spline_type(prof) || !spline_type(sp))
    return;
  const std::optional<gp_XYZ> n = spline_plane(sp);
  if (!n)
    return;
  std::vector<TopoDS_Face> faces;
  for (const TopoDS_Shape& g : mk.Generated(pe[0]))
    if (g.ShapeType() == TopAbs_FACE)
      faces.push_back(TopoDS::Face(g));
  if (faces.size() != 1)
    return;
  const TopoDS_Face face = faces[0];
  const double      a = prof.FirstParameter(), b = prof.LastParameter(), c = sp.FirstParameter(), d = sp.LastParameter();
  const double      v0 = se[0].Orientation() == TopAbs_REVERSED ? d : c;
  PlanarSweep       S{prof, sp, *n, {}, {}, {}};
  {
    gp_XYZ dC, de1, de2;
    S.frame(v0, S.c0, dC, S.e10, S.e20, de1, de2);
  }
  auto at = [&](double u, double v) {
    std::array<gp_XYZ, 4> r;
    S.eval(u, v, r.data());
    return r;
  };
  // (The exact sweep where the pipe shell's face is: a frame or placement of its own leaves it as it is.)
  TopLoc_Location                 fl;
  const occ::handle<Geom_Surface> old = BRep_Tool::Surface(face, fl);
  if (old.IsNull())
    return;
  const occ::handle<Geom_Surface> oldw = BRep_Tool::Surface(face);
  for (int i = 0; i <= 4; ++i)
    for (int j = 0; j <= 4; ++j)
    {
      GeomAPI_ProjectPointOnSurf pr(gp_Pnt(at(a + (b - a) * i / 4, c + (d - c) * j / 4)[0]), oldw);
      if (!pr.IsDone() || pr.NbPoints() == 0 || pr.LowerDistance() > 1e-5)
        return;
    }
  {
    const auto                 m = at((a + b) / 2, (c + d) / 2);
    GeomAPI_ProjectPointOnSurf pr(gp_Pnt(m[0]), oldw);
    double                     uo, vo;
    pr.LowerDistanceParameters(uo, vo);
    gp_Pnt q;
    gp_Vec du, dv;
    oldw->D1(uo, vo, q, du, dv);
    if (du.Crossed(dv).XYZ().Dot(m[1].Crossed(m[2])) <= 0)
      return;
  }
  auto spans = [&](bool alongU) {
    for (int k = 1; k <= 64; k *= 2)
    {
      double worst = 0;
      for (int o = 0; o <= 8; ++o)
        for (int i = 0; i < k; ++i)
        {
          const double t0 = alongU ? a + (b - a) * i / k : c + (d - c) * i / k, t1 = alongU ? a + (b - a) * (i + 1) / k : c + (d - c) * (i + 1) / k;
          const double w = alongU ? c + (d - c) * o / 8 : a + (b - a) * o / 8;
          const auto   s0 = alongU ? at(t0, w) : at(w, t0), s1 = alongU ? at(t1, w) : at(w, t1);
          const int    dd = alongU ? 1 : 2;
          for (int m = 1; m < 8; ++m)
          {
            const gp_XYZ h = hermite_at(s0[0], s0[dd], s1[0], s1[dd], t1 - t0, m / 8.0);
            worst = std::max(worst, (h - (alongU ? at(t0 + (t1 - t0) * m / 8, w) : at(w, t0 + (t1 - t0) * m / 8))[0]).Modulus());
          }
        }
      if (worst <= 1e-5)
        return k;
    }
    return 0;
  };
  const int nu = spans(true), nv = spans(false);
  if (nu == 0 || nv == 0)
    return;
  const double hu = (b - a) / nu, hv = (d - c) / nv;
  // The end derivative scales: along u in row v, along v in column u.
  auto alpha_u = [&](double v, bool end) {
    return end_derivative_scale([&](double t, gp_XYZ& p, gp_XYZ& dp) { const auto r = at(t, v); p = r[0]; dp = r[1]; }, end ? b - hu : a, end ? b : a + hu, !end);
  };
  auto alpha_v = [&](double u, bool end) {
    return end_derivative_scale([&](double t, gp_XYZ& p, gp_XYZ& dp) { const auto r = at(u, t); p = r[0]; dp = r[2]; }, end ? d - hv : c, end ? d : c + hv, !end);
  };
  const double               eu = 1e-5 * (b - a), ev = 1e-5 * (d - c);
  NCollection_Array2<gp_Pnt> poles(1, 2 * nu + 2, 1, 2 * nv + 2);
  // (Pole k of a direction: node k / 2, after it for odd k, before it for even; the ends on their nodes.)
  auto                       index = [](int k, int n) { return k == 0 ? std::pair{0, 0} : k == 2 * n + 1 ? std::pair{n, 0} : std::pair{k / 2, k % 2 == 1 ? 1 : -1}; };
  for (int I = 0; I < 2 * nu + 2; ++I)
    for (int J = 0; J < 2 * nv + 2; ++J)
    {
      const auto [i, si] = index(I, nu);
      const auto [j, sj] = index(J, nv);
      const double u = i == nu ? b : a + hu * i, v = j == nv ? d : c + hv * j;
      const bool   endu = i == 0 || i == nu, endv = j == 0 || j == nv;
      const auto   r = at(u, v);
      gp_XYZ       su = r[1], sv = r[2], tw = r[3];
      if (endu)
        su = r[1] * alpha_u(v, i == nu);
      if (endv)
        sv = r[2] * alpha_v(u, j == nv);
      // (The twist at an end of v: d/du of the scaled Sv, one-sided at the corners and scaled along u there too.)
      if (endv && !endu)
        tw = r[2] * ((alpha_v(u + eu, j == nv) - alpha_v(u - eu, j == nv)) / (2 * eu)) + r[3] * alpha_v(u, j == nv);
      else if (endv)
      {
        const double g = i == 0 ? eu : -eu, av = alpha_v(u, j == nv);
        const double dav = (-3 * av + 4 * alpha_v(u + g, j == nv) - alpha_v(u + 2 * g, j == nv)) / (2 * g);
        tw = (r[2] * dav + r[3] * av) * alpha_u(v, i == nu);
      }
      else if (endu)
        tw = r[1] * ((alpha_u(v + ev, i == nu) - alpha_u(v - ev, i == nu)) / (2 * ev)) + r[3] * alpha_u(v, i == nu);
      poles(I + 1, J + 1) = gp_Pnt(r[0] + su * (si * hu / 3) + sv * (sj * hv / 3) + tw * (si * sj * hu * hv / 9));
    }
  NCollection_Array1<double> uk(1, nu + 1), vk(1, nv + 1);
  NCollection_Array1<int>    um(1, nu + 1), vm(1, nv + 1);
  for (int i = 0; i <= nu; ++i)
  {
    uk(i + 1) = i == nu ? b : a + hu * i;
    um(i + 1) = i == 0 || i == nu ? 4 : 2;
  }
  for (int j = 0; j <= nv; ++j)
  {
    vk(j + 1) = j == nv ? d : c + hv * j;
    vm(j + 1) = j == 0 || j == nv ? 4 : 2;
  }
  const occ::handle<Geom_BSplineSurface> ns = new Geom_BSplineSurface(poles, uk, vk, um, vm, 3, 3);
  // Its edges: the profile's at both ends (v = c, d) and the paths of the profile's ends (u = a, b), each the iso.
  const gp_XYZ corner[4] = {at(a, c)[0], at(b, c)[0], at(a, d)[0], at(b, d)[0]};
  auto         which   = [&](const TopoDS_Vertex& x) {
    const gp_XYZ p = BRep_Tool::Pnt(x).XYZ();
    for (int k = 0; k < 4; ++k)
      if ((p - corner[k]).Modulus() <= 1e-5)
        return k;
    return -1;
  };
  struct Edge
  {
    TopoDS_Edge               e;
    occ::handle<Geom_Curve>   c3;
    TopLoc_Location           l3;
    double                    f3, l3p;
    occ::handle<Geom2d_Curve> c2;
    double                    f2, l2;
    int                       from, to;
  };
  std::vector<Edge> edges;
  for (TopExp_Explorer x(face, TopAbs_EDGE); x.More(); x.Next())
  {
    Edge E;
    E.e = TopoDS::Edge(x.Current());
    if (E.e.IsSame(pe[0]) || E.e.IsSame(se[0]))
      return;
    TopoDS_Vertex v1, v2;
    TopExp::Vertices(E.e, v1, v2);
    E.from = which(v1);
    E.to   = which(v2);
    const int lo = std::min(E.from, E.to), hi = std::max(E.from, E.to);
    if (lo < 0 || !((lo == 0 && hi == 1) || (lo == 2 && hi == 3) || (lo == 0 && hi == 2) || (lo == 1 && hi == 3)))
      return;
    E.c3 = BRep_Tool::Curve(E.e, E.l3, E.f3, E.l3p);
    E.c2 = BRep_Tool::CurveOnSurface(E.e, face, E.f2, E.l2);
    edges.push_back(E);
  }
  if (edges.size() != 4)
    return;
  BRep_Builder bb;
  const double ftol = BRep_Tool::Tolerance(face);
  bb.UpdateFace(face, ns, TopLoc_Location(), ftol);
  for (const Edge& E : edges)
  {
    const int    lo = std::min(E.from, E.to), hi = std::max(E.from, E.to);
    const bool   alongU = hi - lo == 1, rev = E.from > E.to;
    const double fix = alongU ? (lo == 0 ? c : d) : (lo == 0 ? a : b), p0 = alongU ? a : c, p1 = alongU ? b : d;
    occ::handle<Geom_Curve> iso = alongU ? ns->VIso(fix) : ns->UIso(fix);
    if (rev)
      iso = iso->Reversed();
    const gp_Pnt2d o   = alongU ? gp_Pnt2d(rev ? p0 + p1 : 0, fix) : gp_Pnt2d(fix, rev ? p0 + p1 : 0);
    const gp_Dir2d dir = alongU ? gp_Dir2d(rev ? -1 : 1, 0) : gp_Dir2d(0, rev ? -1 : 1);
    const double   tol = BRep_Tool::Tolerance(E.e);
    bb.UpdateEdge(E.e, iso, TopLoc_Location(), tol);
    bb.UpdateEdge(E.e, occ::handle<Geom2d_Curve>(), old, fl, 0.0);
    bb.UpdateEdge(E.e, new Geom2d_Line(o, dir), face, tol);
    bb.Range(E.e, p0, p1);
    bb.SameRange(E.e, true);
    bb.SameParameter(E.e, true);
  }
  if (BRepCheck_Analyzer(face).IsValid())
    return;
  bb.UpdateFace(face, old, fl, ftol);
  for (const Edge& E : edges)
  {
    const double tol = BRep_Tool::Tolerance(E.e);
    bb.UpdateEdge(E.e, E.c3, E.l3, tol);
    bb.UpdateEdge(E.e, occ::handle<Geom2d_Curve>(), ns, TopLoc_Location(), 0.0);
    bb.UpdateEdge(E.e, E.c2, face, tol);
    bb.Range(E.e, E.f3, E.l3p);
  }
  BRepLib::SameParameter(face, 1e-7, true);
}

OpOut op_pipe_shell(const OcShapeList& profiles, const OcShape& spine, const SweepOpts& o,
                    const OcShape& aux)
{
  if (profiles.items.empty())
    fail_invalid("sweep needs at least one profile");
  TopoDS_Wire sw = as_wire(spine.shape, "sweep path");
  // Along a helix the minimal-twist frame is the Frenet frame: the profile
  // keeps its angle to the axis and ends as it started (a knurl's grooves end
  // flush with the part, live 224 faces). OCCT's corrected Frenet tilts it.
  const int mode = o.mode == 0 && is_helix_path(sw) ? 1 : o.mode;
  // Along Onshape's helix (make_helix's 380-odd 9° arcs), the exact helix it lies 8 nm from: OCCT's sweep along
  // the arcs built a far heavier surface and its thread's Boolean failed (kernel thread tests: 6 s -> 40 s, no solid).
  // The names come from the profile's history and the caps, not the path's.
  if (TopExp_Explorer one(sw, TopAbs_EDGE); one.More())
  {
    const TopoDS_Edge e0 = TopoDS::Edge(one.Current());
    one.Next();
    occ::handle<Geom2d_Curve> pc;
    occ::handle<Geom_Surface> sf;
    TopLoc_Location           ploc;
    double                    pf, pl;
    BRep_Tool::CurveOnSurface(e0, pc, sf, ploc, pf, pl);
    if (!one.More() && pc.IsNull())
      if (const auto h = helix_like_edge(e0))
      {
        // (Travelled as the path's edge is: reversed in its wire, from its end.)
        TopoDS_Edge ex = helix_on_surface(h->ax, h->radius, h->pitch, h->height, h->left, 0.0);
        ex.Orientation(e0.Orientation());
        BRep_Builder b;
        TopoDS_Wire  w;
        b.MakeWire(w);
        b.Add(w, ex);
        sw = w;
      }
  }

  // A single face profile with holes: use BRepOffsetAPI_MakePipe (supports faces).
  if (profiles.items.size() == 1 && profiles.items[0].ShapeType() == TopAbs_FACE &&
      count_wires(profiles.items[0]) > 1)
  {
    if (std::abs(o.scale_end - 1.0) > 1e-12)
      fail_unsupported("scaled sweep of a face with holes");
    GeomFill_Trihedron tri;
    switch (mode)
    {
      case 0:
        tri = GeomFill_IsCorrectedFrenet;
        break;
      case 1:
        tri = GeomFill_IsFrenet;
        break;
      case 5:
        tri = GeomFill_IsDiscreteTrihedron;
        break;
      default:
        fail_unsupported("this sweep orientation mode with a face that has holes");
    }
    BRepOffsetAPI_MakePipe mk(sw, profiles.items[0], tri, false);
    mk.Build();
    if (!mk.IsDone())
      fail_op("sweep failed");
    std::vector<TopoDS_Shape> args{profiles.items[0], sw};
    HHist                     h = history_of(args, mk);
    HistoryBuilder            hb(args, mk.Shape());
    hb.add_history(h.get());
    hb.add_cap(0, REL_FIRST, mk.FirstShape());
    hb.add_cap(0, REL_LAST, mk.LastShape());
    return hb.finish();
  }

  if (mode == 6)
  {
    // Lock profile faces: the trihedron's binormal follows the faces' normal
    // (BRepFill_EdgeOnSurfLaw), so each path edge needs its curve on one of
    // them; added on a copy (same sub-shape order, so the history still maps).
    require_non_null(aux.shape, "faces to lock");
    sw = TopoDS::Wire(BRepBuilderAPI_Copy(sw).Shape());
    Bnd_Box sb;
    BRepBndLib::Add(sw, sb);
    const double tol = std::max(Precision::Confusion(), (sb.IsVoid() ? 1.0 : std::sqrt(sb.SquareExtent())) * 1e-6);
    for (TopExp_Explorer ee(sw, TopAbs_EDGE); ee.More(); ee.Next())
    {
      const TopoDS_Edge& e  = TopoDS::Edge(ee.Current());
      bool               on = false;
      for (TopExp_Explorer ef(aux.shape, TopAbs_FACE); ef.More() && !on; ef.Next())
      {
        const TopoDS_Face& f = TopoDS::Face(ef.Current());
        double             a, b;
        if (BRep_Tool::Curve(e, a, b).IsNull())
          continue;
        BRepAdaptor_Curve c(e);
        on = true;
        for (int i = 0; i <= 8 && on; ++i)
        {
          BRepExtrema_DistShapeShape d(BRepBuilderAPI_MakeVertex(c.Value(a + (b - a) * i / 8)).Vertex(), f);
          on = d.IsDone() && d.Value() <= tol;
        }
        if (on)
        {
          ShapeFix_Edge sfe;
          sfe.FixAddPCurve(e, f, false, tol);
          on = !BRep_Tool::CurveOnSurface(e, f, a, b).IsNull();
        }
      }
      if (!on)
        fail_invalid("the sweep path must lie on the faces to lock");
    }
  }
  if (std::getenv("NOSHAPE_DUMP_OPS") != nullptr)
  {
    // The profiles, then the path, in one compound.
    TopoDS_Compound c;
    BRep_Builder    cb;
    cb.MakeCompound(c);
    for (const auto& pr : profiles.items)
      cb.Add(c, pr);
    cb.Add(c, sw);
    std::ostringstream p;
    p << "sweep mode " << mode << " profiles " << profiles.items.size();
    dump_op("sweep", c, {}, p.str());
  }
  bool                      anyClosed = false;
  std::vector<TopoDS_Shape> args;
  std::vector<TopoDS_Shape> used;
  for (const auto& p : profiles.items)
  {
    require_non_null(p, "profile");
    TopoDS_Shape prof;
    if (p.ShapeType() == TopAbs_VERTEX)
      prof = p;
    else
      prof = outer_or_wire(p, "profile");
    if (prof.ShapeType() == TopAbs_WIRE && BRep_Tool::IsClosed(prof))
      anyClosed = true;
    args.push_back(p);
    used.push_back(prof);
  }
  const bool twisted = std::abs(o.twist) > 1e-12;
  // OCCT's defaults (1e-4 absolute) are tuned for millimetre parts: in metres that's 0.1 mm of approximation error on
  // the swept surfaces, so the path's size sets it; where that fails, looser (c2-loft-guide-curves-driven-pattern's
  // Sweep 1: a 0.001 in wire coiled on a 40 mm routing curve builds from 1e-5).
  double tol0 = 1e-4;
  {
    Bnd_Box sb;
    BRepBndLib::Add(sw, sb);
    const double size = sb.IsVoid() ? 1.0 : std::sqrt(sb.SquareExtent());
    // (A twist: ten times tighter; c2-opt-sweep-twist-scale's 90° twist of a 10 x 6 mm box along 60 mm was 0.0014 mm³ over.)
    tol0 = std::min(1e-4, std::max(1e-9, size * (twisted ? 1e-7 : 1e-6)));
  }
  std::unique_ptr<BRepOffsetAPI_MakePipeShell> pipe;
  for (const double tol : {tol0, 1e-7, 1e-6, 1e-5})
  {
    if (pipe && tol <= tol0)
      continue;
    pipe = std::make_unique<BRepOffsetAPI_MakePipeShell>(sw);
    BRepOffsetAPI_MakePipeShell& mk = *pipe;
    mk.SetTolerance(tol, tol, 1e-2);
    if (twisted)
    {
      // The profile's X direction follows an auxiliary curve winding round the
      // path: a rotation-minimizing frame (double reflection) turned by the
      // twist in proportion to arc length, at a distance of the profile's size.
      Bnd_Box pb;
      for (const auto& p : profiles.items)
        BRepBndLib::Add(p, pb);
      BRepAdaptor_CompCurve cc(sw);
      const double          L = GCPnts_AbscissaPoint::Length(cc);
      if (!(L > 1e-12))
        fail_invalid("sweep path has no length");
      const double delta = std::max(pb.IsVoid() ? 0.0 : std::sqrt(pb.SquareExtent()), L * 1e-2);
      const int    n     = std::max(32, (int)std::ceil(std::abs(o.twist) / (M_PI / 16.0)) + 16);
      NCollection_Array1<gp_Pnt> pts(1, n + 1);
      gp_Pnt                     P;
      gp_Vec                     T;
      cc.D1(cc.FirstParameter(), P, T);
      gp_Vec R = std::abs(T.Normalized().Z()) < 0.9 ? T.Crossed(gp_Vec(0, 0, 1)) : T.Crossed(gp_Vec(1, 0, 0));
      R.Normalize();
      gp_Pnt prevP = P;
      gp_Vec prevT = T.Normalized();
      for (int i = 0; i <= n; ++i)
      {
        const double s = L * i / n;
        GCPnts_AbscissaPoint ap(cc, s, cc.FirstParameter());
        const double         u = i == 0 ? cc.FirstParameter() : (i == n ? cc.LastParameter() : ap.Parameter());
        cc.D1(u, P, T);
        T.Normalize();
        if (i > 0)
        {
          // Double reflection (Wang et al. 2008).
          gp_Vec v1 = gp_Vec(prevP, P);
          double c1 = v1.SquareMagnitude();
          if (c1 > 1e-30)
          {
            gp_Vec rL = R - v1 * (2.0 / c1 * v1.Dot(R));
            gp_Vec tL = prevT - v1 * (2.0 / c1 * v1.Dot(prevT));
            gp_Vec v2 = T - tL;
            double c2 = v2.SquareMagnitude();
            R = c2 > 1e-30 ? rL - v2 * (2.0 / c2 * v2.Dot(rL)) : rL;
          }
          R = (R - T * R.Dot(T)).Normalized();
        }
        prevP = P;
        prevT = T;
        const double th = o.twist * s / L;
        const gp_Vec B  = T.Crossed(R);
        pts(i + 1) = P.Translated((R * std::cos(th) + B * std::sin(th)) * delta);
      }
      occ::handle<NCollection_HArray1<gp_Pnt>> hp = new NCollection_HArray1<gp_Pnt>(1, n + 1);
      for (int i = 1; i <= n + 1; ++i)
        hp->SetValue(i, pts(i));
      GeomAPI_Interpolate interp(hp, false, 1e-9);
      interp.Perform();
      if (!interp.IsDone())
        fail_op("sweep twist: auxiliary curve failed");
      TopoDS_Wire aw = BRepBuilderAPI_MakeWire(BRepBuilderAPI_MakeEdge(interp.Curve()).Edge()).Wire();
      mk.SetMode(aw, false, BRepFill_NoContact);
    }
    else
    switch (mode)
    {
      case 0:
        mk.SetMode(false);
        break;
      case 1:
        mk.SetMode(true);
        break;
      case 2:
        mk.SetMode(gp_Ax2(gp_Pnt(0, 0, 0), to_dir(o.dir, "fixed direction"),
                          to_dir(o.xdir, "fixed x direction")));
        break;
      case 3:
        mk.SetMode(to_dir(o.dir, "binormal direction"));
        break;
      case 4: {
        TopoDS_Wire aw = as_wire(aux.shape, "auxiliary spine");
        mk.SetMode(aw, true, o.with_contact ? BRepFill_Contact : BRepFill_NoContact);
        break;
      }
      case 5:
        mk.SetDiscreteMode();
        break;
      case 6:
        require_non_null(aux.shape, "spine support");
        if (!mk.SetMode(aux.shape))
          fail_invalid("invalid spine support surface");
        break;
      default:
        fail_invalid("unknown sweep mode");
    }
    switch (o.transition)
    {
      case 1:
        mk.SetTransitionMode(BRepBuilderAPI_Transformed);
        break;
      case 2:
        mk.SetTransitionMode(BRepBuilderAPI_RoundCorner);
        break;
      case 3:
        mk.SetTransitionMode(BRepBuilderAPI_RightCorner);
        break;
      default:
        mk.SetTransitionMode(BRepBuilderAPI_Transformed);
        break;
    }
    if (std::abs(o.scale_end - 1.0) > 1e-12)
    {
      if (used.size() != 1)
        fail_unsupported("scale law with multiple sweep sections");
      if (!(o.scale_end > 0))
        fail_invalid("sweep end scale must be positive");
      occ::handle<Law_Linear> law = new Law_Linear();
      law->Set(0.0, 1.0, 1.0, o.scale_end);
      mk.SetLaw(used[0], law, o.with_contact, o.with_correction);
    }
    else
    {
      for (const auto& p : used)
        mk.Add(p, o.with_contact, o.with_correction);
    }
    if (!mk.IsReady())
      fail_invalid("sweep is not ready (invalid profiles)");
    mk.Build();
    if (mk.IsDone())
      break;
  }
  BRepOffsetAPI_MakePipeShell& mk = *pipe;
  if (!mk.IsDone())
    fail_op("sweep failed (status " + std::to_string((int)mk.GetStatus()) + ")");
  if (mode == 0 && !twisted && std::abs(o.scale_end - 1.0) <= 1e-12 && used.size() == 1 && used[0].ShapeType() == TopAbs_WIRE)
    hermite_sweep_face(mk, TopoDS::Wire(used[0]), sw);
  if (o.make_solid && anyClosed)
  {
    if (!mk.MakeSolid())
      fail_op("sweep: could not make a solid");
    // The start cap on the planar profile's own plane: the first section as the sweep placed it lies a hair off it
    // (asm-isaac-ball's GearLab helical gear: 7e-12 m), and the cap then merged with nothing coplanar (live: one face
    // with the gear's end, 283 faces; ours 363).
    gp_Pln pp;
    if (used.size() == 1 && used[0].ShapeType() == TopAbs_WIRE && profile_plane(used[0], pp))
      for (TopExp_Explorer f(mk.Shape(), TopAbs_FACE); f.More(); f.Next())
      {
        const TopoDS_Face             face = TopoDS::Face(f.Current());
        TopLoc_Location               l;
        const occ::handle<Geom_Plane> cp = occ::down_cast<Geom_Plane>(BRep_Tool::Surface(face, l));
        if (cp.IsNull())
          continue;
        gp_Pln c = cp->Pln();
        if (!l.IsIdentity())
          c.Transform(l.Transformation());
        const gp_Dir cn = c.Axis().Direction(), pn = pp.Axis().Direction();
        bool   on = std::abs(std::abs(cn.Dot(pn)) - 1) <= 1e-12;
        double off = 0;
        for (TopExp_Explorer v(face, TopAbs_VERTEX); v.More(); v.Next())
          off = std::max(off, pp.Distance(BRep_Tool::Pnt(TopoDS::Vertex(v.Current()))));
        on = on && off <= 1e-7;
        if (!on)
          continue;
        // (Facing the cap's way, right-handed: a reversed Z alone made it left-handed, the cap's wire then running the
        // wrong way round (scissor-lift's herringbone gear, its teeth's start caps).)
        const gp_Ax3 ax(pp.Location(), cn.Dot(pn) < 0 ? pn.Reversed() : pn, pp.XAxis().Direction());
        BRep_Builder().UpdateFace(face, new Geom_Plane(ax), TopLoc_Location(), BRep_Tool::Tolerance(face));
        // Its edges' curves on the old plane go: on a plane OCCT finds them from the 3D curves.
        for (TopExp_Explorer e(face, TopAbs_EDGE); e.More(); e.Next())
          BRep_Builder().UpdateEdge(TopoDS::Edge(e.Current()), occ::handle<Geom2d_Curve>(), cp, l, 0.0);
        BRepLib::SameParameter(face, 1e-7, true);
        break;
      }
  }
  if (!twisted && std::abs(o.scale_end - 1.0) <= 1e-12 && mode == 1)
    if (const std::optional<gp_Ax1> axis = helix_path_axis(sw))
    {
      Bnd_Box sb;
      BRepBndLib::Add(sw, sb);
      exact_helical_cylinders(mk, used, *axis, std::max(1e-7, (sb.IsVoid() ? 1.0 : std::sqrt(sb.SquareExtent())) * 1e-5));
    }
  // History is keyed on the wires actually swept; map faces of face profiles
  // through their outer wires (the wires are sub-shapes of the faces).
  std::vector<TopoDS_Shape> hargs = args;
  hargs.push_back(sw);
  HHist          h = history_of(hargs, mk);
  HistoryBuilder hb(hargs, mk.Shape());
  hb.add_history(h.get());
  hb.add_cap(0, REL_FIRST, mk.FirstShape());
  hb.add_cap((uint32_t)args.size() - 1, REL_LAST, mk.LastShape());
  return hb.finish();
}

// ---------------------------------------------------------------- loft

// Loft end conditions at the start and at the end (loft.fs
// createProfileConditions): kind 0 free, 1 along the vector, 2 in the plane
// normal to it, 3 Match tangent, 4 Match curvature to the faces; the magnitude; the vector (null: the
// profile's plane normal).
struct LoftEnds
{
  int    start     = 0;
  double start_mag = 0;
  gp_Vec start_dir;
  int    end       = 0;
  double end_mag   = 0;
  gp_Vec end_dir;
  // A loft made before Onshape's rule change (its FeatureScript version): the start step per pole column is
  // (0.9 (c·n)² + 0.1 |c|²) / |c| (live 2228 / 2317: c2-impeller-loft's Loft Gehäuse at V255), not 0.9 (c·n) + 0.1 |c|.
  bool squared_rule = false;
  // The Loft feature's Make periodic (LoftOptions::periodic).
  bool periodic = false;
  // Match tangent / curvature: the faces the start / end profile meets.
  TopoDS_Shape start_faces, end_faces;
};

// Match tangent at a section point: square to the section's tangent `t`, in the tangent plane of the face nearest the
// point (within `tol`), pointing along the loft (`along`); null if none is near. `normal` and `curvature`: the face's
// unit normal there and its normal curvature along the direction (signed along `normal`).
static gp_Vec match_tangent_dir(const TopoDS_Shape& faces, const gp_Pnt& p, const gp_Vec& t, const gp_Vec& along, double tol,
                                gp_Vec& normal, double& curvature)
{
  double best = tol;
  gp_Vec out;
  for (TopExp_Explorer ex(faces, TopAbs_FACE); ex.More(); ex.Next())
  {
    const TopoDS_Face& f = TopoDS::Face(ex.Current());
    Bnd_Box            box;
    BRepBndLib::Add(f, box);
    box.Enlarge(tol);
    if (box.IsOut(p))
      continue;
    occ::handle<Geom_Surface>  surf = BRep_Tool::Surface(f);
    GeomAPI_ProjectPointOnSurf proj(p, surf);
    if (!proj.IsDone() || proj.NbPoints() == 0 || proj.LowerDistance() > best)
      continue;
    double u, v;
    proj.LowerDistanceParameters(u, v);
    GeomLProp_SLProps props(surf, u, v, 2, 1e-9);
    if (!props.IsNormalDefined())
      continue;
    gp_Vec d = gp_Vec(props.Normal()).Crossed(t);
    if (d.Magnitude() < 1e-12)
      continue;
    d.Normalize();
    if (d.Dot(along) < 0)
      d.Reverse();
    best = proj.LowerDistance(), out = d, normal = gp_Vec(props.Normal()), curvature = 0;
    if (props.IsCurvatureDefined() && !props.IsUmbilic())
    {
      gp_Dir      dmax, dmin;
      props.CurvatureDirections(dmax, dmin);
      const double c = d.Dot(gp_Vec(dmax));
      curvature = props.MaxCurvature() * c * c + props.MinCurvature() * (1 - c * c);
    }
    else if (props.IsCurvatureDefined())
      curvature = props.MeanCurvature();
  }
  return out;
}

// Natural cubic spline through rows R[k] (each `dim` doubles) at parameters
// t[k], as piecewise Bezier poles: 3 (n - 1) + 1 of them. A non-empty `d0` /
// `dn` clamps the derivative at the start / end instead.
static std::vector<std::vector<double>> natural_bezier(const std::vector<std::vector<double>>& R,
                                                       const std::vector<double>&              t,
                                                       const std::vector<double>&              d0 = {},
                                                       const std::vector<double>&              dn = {})
{
  const size_t n = R.size(), dim = R[0].size();
  std::vector<double> h(n - 1);
  for (size_t k = 0; k + 1 < n; ++k)
    h[k] = t[k + 1] - t[k];
  // Tridiagonal system for the derivatives D[k], zero second derivative at the ends.
  std::vector<double> a(n, 0), b(n, 0), c(n, 0);
  std::vector<std::vector<double>> d(n, std::vector<double>(dim, 0));
  for (size_t k = 0; k < n; ++k)
  {
    if (k == 0 && !d0.empty())
    {
      b[k] = 1, c[k] = 0;
      d[k] = d0;
    }
    else if (k == 0)
    {
      b[k] = 2, c[k] = 1;
      for (size_t i = 0; i < dim; ++i)
        d[k][i] = 3 * (R[1][i] - R[0][i]) / h[0];
    }
    else if (k == n - 1 && !dn.empty())
    {
      a[k] = 0, b[k] = 1;
      d[k] = dn;
    }
    else if (k == n - 1)
    {
      a[k] = 1, b[k] = 2;
      for (size_t i = 0; i < dim; ++i)
        d[k][i] = 3 * (R[k][i] - R[k - 1][i]) / h[k - 1];
    }
    else
    {
      a[k] = 1 / h[k - 1], b[k] = 2 * (1 / h[k - 1] + 1 / h[k]), c[k] = 1 / h[k];
      for (size_t i = 0; i < dim; ++i)
        d[k][i] = 3 * ((R[k][i] - R[k - 1][i]) / (h[k - 1] * h[k - 1]) + (R[k + 1][i] - R[k][i]) / (h[k] * h[k]));
    }
  }
  for (size_t k = 1; k < n; ++k)
  {
    const double m = a[k] / b[k - 1];
    b[k] -= m * c[k - 1];
    for (size_t i = 0; i < dim; ++i)
      d[k][i] -= m * d[k - 1][i];
  }
  std::vector<std::vector<double>> D(n, std::vector<double>(dim));
  for (size_t k = n; k-- > 0;)
    for (size_t i = 0; i < dim; ++i)
      D[k][i] = (d[k][i] - (k + 1 < n ? c[k] * D[k + 1][i] : 0)) / b[k];
  std::vector<std::vector<double>> out;
  for (size_t k = 0; k + 1 < n; ++k)
  {
    std::vector<double> b1(dim), b2(dim);
    for (size_t i = 0; i < dim; ++i)
    {
      b1[i] = R[k][i] + h[k] * D[k][i] / 3;
      b2[i] = R[k + 1][i] - h[k] * D[k + 1][i] / 3;
    }
    out.push_back(R[k]);
    out.push_back(b1);
    out.push_back(b2);
  }
  out.push_back(R[n - 1]);
  return out;
}

// The derivative at the seam of a periodic cubic spline through rows R[k] at t[k] (the last row the first again, one
// period on): natural_bezier clamped to it at both ends closes C2 round the seam (live's ring lofts:
// c2-loft-guide-curves-wave-washer's 4 faces periodic through their sections).
static std::vector<double> periodic_seam_derivative(const std::vector<std::vector<double>>& R, const std::vector<double>& t)
{
  const size_t N = R.size() - 1, dim = R[0].size();
  std::vector<std::vector<double>> A(N, std::vector<double>(N + dim, 0.0));
  for (size_t k = 0; k < N; ++k)
  {
    const size_t p = (k + N - 1) % N, q = (k + 1) % N;
    const double h0 = k == 0 ? t[N] - t[N - 1] : t[k] - t[k - 1], h1 = t[k + 1] - t[k];
    A[k][p] += 1 / h0, A[k][k] += 2 * (1 / h0 + 1 / h1), A[k][q] += 1 / h1;
    for (size_t i = 0; i < dim; ++i)
      A[k][N + i] = 3 * ((R[k][i] - R[k == 0 ? N - 1 : k - 1][i]) / (h0 * h0) + (R[k + 1][i] - R[k][i]) / (h1 * h1));
  }
  for (size_t c = 0; c < N; ++c)
  {
    size_t piv = c;
    for (size_t r = c + 1; r < N; ++r)
      if (std::abs(A[r][c]) > std::abs(A[piv][c]))
        piv = r;
    std::swap(A[c], A[piv]);
    for (size_t r = 0; r < N; ++r)
      if (r != c && A[r][c] != 0)
      {
        const double f = A[r][c] / A[c][c];
        for (size_t j = c; j < N + dim; ++j)
          A[r][j] -= f * A[c][j];
      }
  }
  std::vector<double> d(dim);
  for (size_t i = 0; i < dim; ++i)
    d[i] = A[0][N + i] / A[0][0];
  return d;
}

// A side face of a loft: its sections as compatible rows over [u0, u1].
struct LoftSide
{
  TopoDS_Face                                 face;
  double                                      u0, u1, v0, v1;
  std::vector<occ::handle<Geom_BSplineCurve>> rows;
};

// Live 2228 (c2-impeller-loft's Loft Gehäuse, a circle split in three arcs lofted to a line, a spline and a line):
// Parasolid pairs the sections' points along a chain of side faces meeting smoothly by one parameter u. Each segment's
// vertices sit at the mean of the sections' length fractions along the chain; on each segment a section's own
// parameter is a cubic in u, at the chain's ends at its own speed and at a smooth vertex at the geometric mean of the
// two segments' speeds there (|C'| per u, each segment's own parameter over [0, 1]). With the start rule at every u
// (natural_loft's `steps`) ours lies within 0.3 µm of live's face. The rows are rebuilt so (false: unchanged).
static bool pair_as_parasolid(std::vector<LoftSide>& sides, const std::vector<TopoDS_Wire>& wires, double size)
{
  const size_t n = wires.size(), m = sides.size();
  if (m < 2 || n < 2)
    return false;
  for (const auto& sd : sides)
    if (sd.rows.size() != n)
      return false;
  const double meet = 1e-6 * size;
  // Each row's section edge, with its direction along the row.
  struct Piece
  {
    BRepAdaptor_Curve c;
    double            f = 0, l = 0;
    bool              rev = false;
    gp_Pnt at(double s) const { return c.Value(rev ? l - (l - f) * s : f + (l - f) * s); }
    gp_Vec d(double s) const
    {
      gp_Pnt p;
      gp_Vec v;
      c.D1(rev ? l - (l - f) * s : f + (l - f) * s, p, v);
      return v * (rev ? -(l - f) : (l - f));
    }
  };
  std::vector<std::vector<Piece>> piece(m, std::vector<Piece>(n));
  for (size_t s = 0; s < m; ++s)
    for (size_t k = 0; k < n; ++k)
    {
      const auto&  row = sides[s].rows[k];
      const gp_Pnt a = row->Value(sides[s].u0), b = row->Value(sides[s].u1);
      const gp_Pnt mid = row->Value(0.5 * (sides[s].u0 + sides[s].u1));
      bool         found = false;
      for (TopExp_Explorer e(wires[k], TopAbs_EDGE); e.More() && !found; e.Next())
      {
        const TopoDS_Edge& edge = TopoDS::Edge(e.Current());
        if (BRep_Tool::Degenerated(edge))
          continue;
        Piece pc{BRepAdaptor_Curve(edge)};
        pc.f = pc.c.FirstParameter(), pc.l = pc.c.LastParameter();
        const gp_Pnt pf = pc.c.Value(pc.f), pl = pc.c.Value(pc.l);
        const bool   fwd = a.Distance(pf) < meet && b.Distance(pl) < meet, bwd = a.Distance(pl) < meet && b.Distance(pf) < meet;
        if (!fwd && !bwd)
          continue;
        // (A closed edge either way round: by the row's direction at its start.)
        gp_Pnt p;
        gp_Vec t;
        row->D1(sides[s].u0, p, t);
        pc.rev = fwd && bwd ? t.Dot(pc.d(0)) < 0 : bwd;
        double                        cf, cl;
        const occ::handle<Geom_Curve> gc = BRep_Tool::Curve(edge, cf, cl);
        if (gc.IsNull())
          continue;
        GeomAPI_ProjectPointOnCurve proj(mid, gc, cf, cl);
        if (proj.NbPoints() == 0 || proj.LowerDistance() > 1e-4 * size)
          continue;
        piece[s][k] = pc;
        found       = true;
      }
      if (!found)
        return false;
    }
  // The sides in order round the sections (by section 0's points), each with its direction along the chain.
  std::vector<size_t> order{0};
  std::vector<bool>   dir{true}, used(m, false);
  used[0] = true;
  auto end_of = [&](size_t s, bool forward, bool last) {
    const auto& sd = sides[s];
    return sd.rows[0]->Value(forward == last ? sd.u1 : sd.u0);
  };
  bool closed = false;
  while (true)
  {
    const gp_Pnt tip = end_of(order.back(), dir.back(), true);
    bool         next = false;
    for (size_t t = 0; t < m && !next; ++t)
    {
      if (used[t])
        continue;
      for (bool f : {true, false})
        if (end_of(t, f, false).Distance(tip) < meet)
        {
          order.push_back(t), dir.push_back(f), used[t] = true, next = true;
          break;
        }
    }
    if (!next)
    {
      closed = tip.Distance(end_of(order.front(), dir.front(), false)) < meet;
      break;
    }
  }
  // An open run of sides found from the middle: start again from its first.
  if (!closed)
  {
    while (true)
    {
      const gp_Pnt tip = end_of(order.front(), dir.front(), false);
      bool         prev = false;
      for (size_t t = 0; t < m && !prev; ++t)
      {
        if (used[t])
          continue;
        for (bool f : {true, false})
          if (end_of(t, f, true).Distance(tip) < meet)
          {
            order.insert(order.begin(), t), dir.insert(dir.begin(), f), used[t] = true, prev = true;
            break;
          }
      }
      if (!prev)
        break;
    }
  }
  if (order.size() != m)
    return false;
  // A piece along the chain: s in [0, 1] from the chain's side.
  auto along = [&](size_t i, size_t k) {
    Piece p = piece[order[i]][k];
    if (!dir[i])
      p.rev = !p.rev;
    return p;
  };
  // Smooth where every section is: chains break at any section's corner.
  auto smooth = [&](size_t i, size_t j) {
    for (size_t k = 0; k < n; ++k)
    {
      const gp_Vec a = along(i, k).d(1), b = along(j, k).d(0);
      if (a.Magnitude() < 1e-12 || b.Magnitude() < 1e-12 || !a.IsParallel(b, 1e-6) || a.Dot(b) < 0)
        return false;
    }
    return true;
  };
  std::vector<std::vector<size_t>> chains;
  size_t                           first = 0;
  bool                             loop  = false;
  if (closed)
  {
    // Start the chains after a corner, if there is one.
    first = m;
    for (size_t i = 0; i < m && first == m; ++i)
      if (!smooth((i + m - 1) % m, i))
        first = i;
    loop = first == m;
    if (loop)
      first = 0;
  }
  for (size_t c = 0; c < m; ++c)
  {
    const size_t i = (first + c) % m;
    if (c == 0 || !smooth((i + m - 1) % m, i))
      chains.emplace_back();
    chains.back().push_back(i);
  }
  // All or nothing: the new rows by side.
  std::vector<std::pair<size_t, std::vector<occ::handle<Geom_BSplineCurve>>>> fresh_rows;
  for (const auto& chain : chains)
  {
    const size_t q = chain.size();
    // A lone segment: its own parameters already; rebuilt from the edges' curves where one is curved (ThruSections'
    // approximations of an arc came out degree 6 or 9 by how the sketch drew it, and the impeller's degree 6 one
    // failed its Shell; live's is cubic).
    bool curved = false;
    for (size_t k = 0; k < n && q == 1; ++k)
      curved = curved || piece[order[chain[0]]][k].c.GetType() != GeomAbs_Line;
    if (q < 2 && !curved)
      continue;
    const bool wrap = loop && chains.size() == 1;
    // Vertices at the mean length fraction.
    std::vector<double> U(q + 1, 0.0);
    for (size_t k = 0; k < n; ++k)
    {
      std::vector<double> len(q);
      double              total = 0;
      for (size_t c = 0; c < q; ++c)
      {
        const Piece& p = piece[order[chain[c]]][k];
        len[c] = GCPnts_AbscissaPoint::Length(p.c, p.f, p.l, 1e-9 * size);
        total += len[c];
      }
      if (!(total > 0))
        return false;
      double run = 0;
      for (size_t c = 0; c < q; ++c)
        U[c + 1] += (run += len[c]) / total / n;
    }
    U[q] = 1;
    std::vector<double> h(q);
    for (size_t c = 0; c < q; ++c)
      if (!((h[c] = U[c + 1] - U[c]) > 0))
        return false;
    for (size_t c = 0; c < q; ++c)
    {
      const size_t i    = chain[c];
      const LoftSide& sd = sides[order[i]];
      // Each section's piece and its own parameter's slopes at the segment's ends: 1 at the chain's open ends, else
      // the mean speed's.
      std::vector<Piece>                     pieces;
      std::vector<std::pair<double, double>> slopes;
      for (size_t k = 0; k < n; ++k)
      {
        const Piece  p  = along(i, k);
        const double es = p.d(0).Magnitude() / h[c], ee = p.d(1).Magnitude() / h[c];
        double       a = 1, b = 1;
        if (c > 0 || wrap)
        {
          const size_t pc = c > 0 ? c - 1 : q - 1;
          a = std::sqrt(along(chain[pc], k).d(1).Magnitude() / h[pc] / es);
        }
        if (c + 1 < q || wrap)
        {
          const size_t nc = c + 1 < q ? c + 1 : 0;
          b = std::sqrt(along(chain[nc], k).d(0).Magnitude() / h[nc] / ee);
        }
        if (!(a > 0 && a <= 3 && b > 0 && b <= 3))
          return false;
        pieces.push_back(p);
        slopes.emplace_back(a, b);
      }
      // Section k's point at x along the chain, and its derivative in x.
      auto tau = [&](size_t k, double x) {
        const auto [a, b] = slopes[k];
        return (-2 * x + 3) * x * x + a * x * (1 - x) * (1 - x) + b * x * x * (x - 1);
      };
      auto exact = [&](size_t k, double x) { return pieces[k].at(tau(k, x)); };
      auto slope = [&](size_t k, double x) {
        const auto [a, b] = slopes[k];
        return pieces[k].d(tau(k, x)) * (6 * x * (1 - x) + a * (1 - x) * (1 - 3 * x) + b * x * (3 * x - 2));
      };
      // In the face's own direction and parameter: every row interpolated (C2 cubic: the Shell's offsets took C1
      // or higher-degree fits badly) at common points, those between which a row strays over 1e-7 of the size halved.
      const double                                span = sd.u1 - sd.u0;
      auto                                        u_of = [&](double x) { return dir[i] ? sd.u0 + span * x : sd.u1 - span * x; };
      std::vector<double>                         xs;
      std::vector<occ::handle<Geom_BSplineCurve>> fresh;
      for (int j = 0; j <= 16; ++j)
        xs.push_back(j / 16.0);
      while (fresh.empty())
      {
        if (xs.size() > 1000)
          return false;
        // The points in the face's u order.
        std::vector<double> in_u = xs;
        if (!dir[i])
        {
          std::reverse(in_u.begin(), in_u.end());
          for (auto& x : in_u)
            x = 1 - x;
        }
        const int                                np     = (int)in_u.size();
        occ::handle<NCollection_HArray1<double>> params = new NCollection_HArray1<double>(1, np);
        for (int j = 0; j < np; ++j)
          params->SetValue(j + 1, sd.u0 + span * in_u[(size_t)j]);
        std::vector<bool> split(xs.size() - 1, false);
        for (size_t k = 0; k < n; ++k)
        {
          occ::handle<NCollection_HArray1<gp_Pnt>> P = new NCollection_HArray1<gp_Pnt>(1, np);
          for (int j = 0; j < np; ++j)
            P->SetValue(j + 1, exact(k, dir[i] ? in_u[(size_t)j] : 1 - in_u[(size_t)j]));
          gp_Vec t0 = slope(k, dir[i] ? 0.0 : 1.0) / span, t1 = slope(k, dir[i] ? 1.0 : 0.0) / span;
          if (!dir[i])
            t0.Reverse(), t1.Reverse();
          GeomAPI_Interpolate gi(P, params, false, 1e-12);
          gi.Load(t0, t1, false);
          gi.Perform();
          if (!gi.IsDone())
            return false;
          for (size_t j = 0; j + 1 < xs.size(); ++j)
          {
            const double x = 0.5 * (xs[j] + xs[j + 1]);
            split[j] = split[j] || gi.Curve()->Value(u_of(x)).Distance(exact(k, x)) > 1e-7 * size;
          }
          fresh.push_back(gi.Curve());
        }
        if (std::find(split.begin(), split.end(), true) == split.end())
          break;
        fresh.clear();
        std::vector<double> more;
        for (size_t j = 0; j + 1 < xs.size(); ++j)
        {
          more.push_back(xs[j]);
          if (split[j])
            more.push_back(0.5 * (xs[j] + xs[j + 1]));
        }
        more.push_back(1.0);
        xs = more;
      }
      if (std::getenv("NOSHAPE_LOFT_DEBUG"))
        std::fprintf(stderr, "pair_as_parasolid: side %zu, %d poles\n", order[i], fresh[0]->NbPoles());
      fresh_rows.emplace_back(order[i], fresh);
    }
  }
  for (auto& [i, rows] : fresh_rows)
    sides[i].rows = rows;
  return !fresh_rows.empty();
}

// A loft from a profile to a point with Tangent to profile at the point (`kind` 2, the point's sketch plane normal
// `n`): each lateral face's columns are cubics arriving at the apex within that plane, the pole before it m / 3 of
// the chord's part in the plane back, natural at the profile (live c2-loft-paths-guides Loft 1: a dome, not the
// cone ThruSections makes). The faces' surfaces are swapped in place (u and the v range kept, so the pcurves hold;
// the side edges take the new columns). False (shape untouched) if anything doesn't fit.
static bool apex_tangent_loft(const TopoDS_Shape& loft, const gp_Pnt& P, const gp_Vec& n_in, double m)
{
  if (n_in.Magnitude() < 1e-12)
    return false;
  const gp_Vec n = n_in.Normalized();
  Bnd_Box      box;
  BRepBndLib::Add(loft, box);
  const double size = box.IsVoid() ? 1.0 : std::sqrt(box.SquareExtent());
  const double tol  = 1e-7 * size;
  struct Update
  {
    TopoDS_Face                      face;
    occ::handle<Geom_BSplineSurface> surface;
  };
  std::vector<Update>                                          faces;
  std::vector<std::pair<TopoDS_Edge, occ::handle<Geom_Curve>>> sides;
  for (TopExp_Explorer ex(loft, TopAbs_FACE); ex.More(); ex.Next())
  {
    const TopoDS_Face&        f = TopoDS::Face(ex.Current());
    TopLoc_Location           loc;
    occ::handle<Geom_Surface> gs = BRep_Tool::Surface(f, loc);
    auto                      bs = occ::down_cast<Geom_BSplineSurface>(gs);
    if (bs.IsNull())
      continue; // the profile's cap
    if (!loc.IsIdentity() || bs->IsUPeriodic() || bs->IsVPeriodic())
      return false;
    double u0, u1, v0, v1;
    bs->Bounds(u0, u1, v0, v1);
    const double um = 0.5 * (u0 + u1);
    const bool   apex_last = bs->Value(um, v1).Distance(P) < 1e-6 * size;
    if (!apex_last && bs->Value(um, v0).Distance(P) > 1e-6 * size)
      return false;
    auto row = occ::down_cast<Geom_BSplineCurve>(bs->VIso(apex_last ? v0 : v1));
    if (row.IsNull())
      return false;
    const int                        nu = row->NbPoles();
    NCollection_Array2<gp_Pnt>       poles(1, nu, 1, 4);
    NCollection_Array2<double>       weights(1, nu, 1, 4);
    for (int j = 1; j <= nu; ++j)
    {
      const gp_Pnt Q   = row->Pole(j);
      gp_Vec       c(Q, P);
      c -= n * c.Dot(n);
      const gp_Pnt B2 = P.Translated(-c * (m / 3.0));
      const gp_Pnt B1((Q.XYZ() + B2.XYZ()) * 0.5);
      const gp_Pnt col[4] = {Q, B1, B2, P};
      for (int k = 0; k < 4; ++k)
      {
        poles(j, apex_last ? k + 1 : 4 - k) = col[k];
        weights(j, apex_last ? k + 1 : 4 - k) = row->Weight(j);
      }
    }
    NCollection_Array1<double> uk(1, row->NbKnots()), vk(1, 2);
    NCollection_Array1<int>    um_(1, row->NbKnots()), vm(1, 2);
    row->Knots(uk);
    row->Multiplicities(um_);
    vk(1) = v0, vk(2) = v1, vm(1) = 4, vm(2) = 4;
    occ::handle<Geom_BSplineSurface> ns = new Geom_BSplineSurface(poles, weights, uk, vk, um_, vm, row->Degree(), 3);
    faces.push_back({f, ns});
    for (TopExp_Explorer ee(f, TopAbs_EDGE); ee.More(); ee.Next())
    {
      const TopoDS_Edge& e = TopoDS::Edge(ee.Current());
      if (BRep_Tool::Degenerated(e))
        continue;
      double                    pf, pl;
      occ::handle<Geom2d_Curve> pc   = BRep_Tool::CurveOnSurface(e, f, pf, pl);
      occ::handle<Geom2d_Line>  line = occ::down_cast<Geom2d_Line>(pc);
      if (line.IsNull())
        return false;
      if (std::abs(line->Direction().X()) > 1e-12)
        continue; // the profile edge: v = const, unchanged
      if (!e.Location().IsIdentity())
        return false;
      sides.emplace_back(e, ns->UIso(line->Location().X()));
    }
  }
  if (faces.empty())
    return false;
  struct PCurve
  {
    TopoDS_Edge               edge;
    TopoDS_Face               face;
    occ::handle<Geom2d_Curve> forward, reversed;
    double                    first, last;
  };
  std::vector<PCurve> pcurves;
  for (const auto& u : faces)
  {
    const TopoDS_Face face = TopoDS::Face(u.face.Oriented(TopAbs_FORWARD)); // (UpdateEdge ignores a face's orientation)
    ShapeIMap         edges;
    TopExp::MapShapes(face, TopAbs_EDGE, edges);
    for (int i = 1; i <= edges.Extent(); ++i)
    {
      TopoDS_Edge e = TopoDS::Edge(edges(i));
      double      pf, pl;
      e.Orientation(TopAbs_FORWARD);
      PCurve p{e, face, BRep_Tool::CurveOnSurface(e, face, pf, pl), {}, pf, pl};
      if (BRep_Tool::IsClosed(e, face))
        p.reversed = BRep_Tool::CurveOnSurface(TopoDS::Edge(e.Reversed()), face, pf, pl);
      pcurves.push_back(p);
    }
  }
  BRep_Builder                           B;
  std::vector<occ::handle<Geom_Surface>> old_surfaces;
  for (const auto& u : faces)
    old_surfaces.push_back(BRep_Tool::Surface(u.face));
  for (const auto& u : faces)
    B.UpdateFace(u.face, u.surface, TopLoc_Location(), BRep_Tool::Tolerance(u.face));
  for (const auto& p : pcurves)
    if (p.reversed.IsNull())
      B.UpdateEdge(p.edge, p.forward, p.face, BRep_Tool::Tolerance(p.edge));
    else
      B.UpdateEdge(p.edge, p.forward, p.reversed, p.face, BRep_Tool::Tolerance(p.edge));
  for (const auto& p : pcurves)
    if (BRep_Tool::Degenerated(p.edge))
      B.Range(p.edge, p.face, p.first, p.last); // (UpdateEdge gives a degenerate edge's new curve [0, 1])
  for (const auto& [e, c] : sides)
    B.UpdateEdge(e, c, BRep_Tool::Tolerance(e));
  for (const auto& p : pcurves)
    for (const auto& old : old_surfaces)
      ShapeBuild_Edge().RemovePCurve(p.edge, old, TopLoc_Location());
  ShapeFix_ShapeTolerance().SetTolerance(loft, Precision::Confusion(), TopAbs_SHAPE);
  for (TopExp_Explorer x(loft, TopAbs_EDGE); x.More(); x.Next())
  {
    const TopoDS_Edge& e = TopoDS::Edge(x.Current());
    if (BRep_Tool::Degenerated(e))
      continue;
    B.SameParameter(e, false);
    BRepLib::SameParameter(e, tol);
  }
  BRepLib::UpdateTolerances(loft, false);
  return true;
}

// Lofts through three or more sections: Parasolid interpolates between the
// sections with a natural cubic spline at chord-length parameters (Onshape G10: Ø20 → square 12 → Ø20,
// 6125.607 mm³), OCCT with one polynomial (a parabola through three,
// 5917.6). Each lateral face of the loft spans every section; its surface is
// rebuilt in place from the section rows, so topology and history stay.
// Rows with differing weights (a circle and a square) are interpolated
// pointwise, as Parasolid does, through polynomial approximations (1e-8 of
// the part's size). False (shape untouched) if anything doesn't fit.
//
// End conditions clamp the columns' end derivatives. Live "psb (10-24 b)
// loft end derivative follow-up": with Normal to profile the first inner
// pole of a face's corner column sits m (0.9 h + 0.1 c) / 3 along the profile
// normal (h the column's spacing along it, c its chord), exact at every
// corner; between its two corners a face blends those values with a
// smoothstep (flat at the corners, as live's interior columns within 1e-3).
// With Tangent to profile the pole sits m / 3 times the chord's part in the
// profile plane away. A free end stays natural.
//
// `drop` (>= 0): a section that is only there to make ThruSections smooth
// (it lofts two sections ruled); the columns skip it.
static bool natural_loft(const TopoDS_Shape& loft, std::vector<TopoDS_Wire> wires, const LoftEnds& ends = {}, int drop = -1,
                         bool periodic = false)
{
  // The surface's sections, and the ones the columns go through.
  const std::vector<TopoDS_Wire> all = wires;
  const int                      nts = (int)all.size();
  if (drop >= 0)
    wires.erase(wires.begin() + drop);
  const int n = (int)wires.size();
  Bnd_Box   box;
  BRepBndLib::Add(loft, box);
  const double size = box.IsVoid() ? 1.0 : std::sqrt(box.SquareExtent());
  const double tol = 1e-7 * size;
  // The end profiles' plane normals, pointing along the loft.
  auto centre = [](const TopoDS_Shape& w) {
    GProp_GProps g;
    BRepGProp::LinearProperties(w, g);
    return g.CentreOfMass();
  };
  auto normal_of = [&](int k, int toward, const gp_Vec& given, gp_Vec& out) {
    if (given.Magnitude() > 1e-12)
      out = given.Normalized();
    else
    {
      BRepLib_FindSurface fs(wires[k], 1e-6 * size, true);
      if (!fs.Found())
        return false;
      occ::handle<Geom_Plane> pl = occ::down_cast<Geom_Plane>(fs.Surface());
      if (pl.IsNull())
        return false;
      out = gp_Vec(pl->Position().Direction());
    }
    const gp_Vec along(centre(wires[k]), centre(wires[toward]));
    if (out.Dot(along) * (toward > k ? 1 : -1) < 0)
      out.Reverse();
    return true;
  };
  gp_Vec n0, n1;
  if ((ends.start == 1 || ends.start == 2) && !normal_of(0, 1, ends.start_dir, n0))
    return false;
  if ((ends.end == 1 || ends.end == 2) && !normal_of(n - 1, n - 2, ends.end_dir, n1))
    return false;
  // A direction given off the profile's plane normal (Tangent / Normal to direction, leaning).
  auto leans = [&](int k, int toward, const gp_Vec& d) {
    gp_Vec pn;
    return d.Magnitude() > 1e-12 && normal_of(k, toward, gp_Vec(0, 0, 0), pn) && std::abs(pn.Dot(d.Normalized())) < 1 - 1e-9;
  };
  const bool lean0 = (ends.start == 1 || ends.start == 2) && leans(0, 1, ends.start_dir);
  const bool lean1 = (ends.end == 1 || ends.end == 2) && leans(n - 1, n - 2, ends.end_dir);
  struct Update
  {
    TopoDS_Face                      face;
    occ::handle<Geom_BSplineSurface> surface;
  };
  std::vector<Update>                                     faces;
  std::vector<std::pair<TopoDS_Edge, occ::handle<Geom_Curve>>> seams;
  // Each side face's sections as compatible rows (first pass), then one set of chord-length parameters for all of
  // them (second pass): parameters per face made the columns of neighbouring faces differ, so a rounded section's
  // line and arc faces met in different curves (gaps, and no tangency for a Shell's offset).
  using Side = LoftSide;
  std::vector<Side> sides;
  for (TopExp_Explorer ex(loft, TopAbs_FACE); ex.More(); ex.Next())
  {
    const TopoDS_Face&        f = TopoDS::Face(ex.Current());
    TopLoc_Location           loc;
    occ::handle<Geom_Surface> gs = BRep_Tool::Surface(f, loc);
    auto                      bs = occ::down_cast<Geom_BSplineSurface>(gs);
    if (bs.IsNull())
      continue; // a cap
    if (!loc.IsIdentity() || bs->IsUPeriodic() || bs->IsVPeriodic())
      return false;
    double u0, u1, v0, v1;
    bs->Bounds(u0, u1, v0, v1);
    // ThruSections (iso-parametric) puts section k at v0 + k/(n-1) (v1 - v0).
    std::vector<occ::handle<Geom_BSplineCurve>> rows;
    for (int k = 0; k < nts; ++k)
    {
      auto row = occ::down_cast<Geom_BSplineCurve>(bs->VIso(v0 + (v1 - v0) * k / (nts - 1)));
      if (row.IsNull())
        return false;
      // (Loosely: ThruSections carries circles as polynomial approximations.)
      for (double s : {0.25, 0.5, 0.75})
      {
        BRepExtrema_DistShapeShape dist(BRepBuilderAPI_MakeVertex(row->Value(u0 + (u1 - u0) * s)).Vertex(), all[k]);
        if (!dist.IsDone() || dist.Value() > 1e-4 * size)
          return false;
      }
      rows.push_back(row);
    }
    if (drop >= 0)
      rows.erase(rows.begin() + drop);
    bool rational = false, same_weights = true;
    for (const auto& r : rows)
      rational = rational || r->IsRational();
    for (int k = 1; k < n && rational; ++k)
      for (int j = 1; j <= rows[0]->NbPoles(); ++j)
        if (std::abs(rows[k]->Weight(j) - rows[0]->Weight(j)) > 1e-12)
          same_weights = false;
    if (rational && !same_weights)
    {
      int degree = 0;
      for (auto& r : rows)
      {
        GeomConvert_ApproxCurve approx(r, 1e-8 * size, GeomAbs_C2, 200, 9);
        if (!approx.IsDone() || !approx.HasResult())
          return false;
        r      = approx.Curve();
        degree = std::max(degree, r->Degree());
      }
      for (auto& r : rows)
        r->IncreaseDegree(degree);
      occ::handle<Geom_BSplineCurve> all = occ::down_cast<Geom_BSplineCurve>(rows[0]->Copy());
      for (const auto& r : rows)
        all->InsertKnots(r->Knots(), r->Multiplicities(), Precision::PConfusion(), false);
      for (auto& r : rows)
        r->InsertKnots(all->Knots(), all->Multiplicities(), Precision::PConfusion(), false);
      for (const auto& r : rows)
        if (r->NbPoles() != all->NbPoles() || r->IsRational())
          return false;
    }
    // A Normal condition's smoothstep needs cubic rows (polygon sides are
    // lines).
    if ((ends.start == 1 || ends.end == 1 || ends.start >= 3 || ends.end >= 3) && rows[0]->Degree() < 3)
      for (auto& r : rows)
        r->IncreaseDegree(3);
    sides.push_back({f, u0, u1, v0, v1, rows});
  }
  // Rows retimed: the section edges' pcurves follow (below).
  const bool retimed = !std::getenv("NOSHAPE_LOFT_OWN_PAIRING") && pair_as_parasolid(sides, wires, size);
  // Chord-length parameters: the mean distance between neighbouring
  // sections (live L2: square 40 -> Ø40 -> square 20 turned 45°, 45412.22
  // in Onshape's band; uniform ones give 45554), over every side face.
  std::vector<double> len(n, 0);
  for (int k = 1; k < n; ++k)
  {
    double    sum = 0;
    int       count = 0;
    const int ns  = 64;
    for (const auto& sd : sides)
      for (int i = 0; i <= ns; ++i, ++count)
      {
        const double u = sd.u0 + (sd.u1 - sd.u0) * i / ns;
        sum += sd.rows[k]->Value(u).Distance(sd.rows[k - 1]->Value(u));
      }
    len[k] = len[k - 1] + (count > 0 ? sum / count : 0.0);
  }
  // Faces whose sections meet tangentially (a sketch fillet's arc and the line it rounds) stay tangent between the
  // sections only if, along the shared edge, the two faces' cross derivatives keep one ratio in every section: the
  // columns are linear in the poles. A line face's rows are reparametrized for it (its poles next to the edge moved
  // along the line), the arc kept exact. (Else the faces met at up to 1.8° in a twisted vase with R5 corners and
  // its inward Shells failed.)
  {
    auto straight = [&](const Side& sd) {
      for (const auto& r : sd.rows)
      {
        const gp_Pnt a = r->Pole(1), b = r->Pole(r->NbPoles());
        if (a.Distance(b) < tol || r->IsRational())
          return false;
        const gp_Lin l(a, gp_Vec(a, b));
        for (int j = 2; j < r->NbPoles(); ++j)
          if (l.Distance(r->Pole(j)) > tol)
            return false;
      }
      return true;
    };
    for (auto& sd : sides)
      if (straight(sd) && sd.rows[0]->NbPoles() < 4)
        for (auto& r : sd.rows)
          r->IncreaseDegree(3);
    for (size_t a = 0; a < sides.size(); ++a)
    {
      Side& A = sides[a];
      if (!straight(A))
        continue;
      for (int ea = 0; ea < 2; ++ea)
      {
        const double ua = ea ? A.u1 : A.u0;
        for (size_t b = 0; b < sides.size(); ++b)
        {
          const Side& B = sides[b];
          if (b == a || straight(B))
            continue;
          for (int eb = 0; eb < 2; ++eb)
          {
            const double ub = eb ? B.u1 : B.u0;
            // The same edge in every section, tangent there: the end derivatives (pointing away from the faces' ends:
            // opposite for a tangent joint).
            std::vector<gp_Vec> da(n), dbv(n);
            bool                ok = true;
            for (int k = 0; k < n && ok; ++k)
            {
              gp_Pnt pa, pb;
              A.rows[k]->D1(ua, pa, da[k]);
              B.rows[k]->D1(ub, pb, dbv[k]);
              if (ea)
                da[k].Reverse();
              if (eb)
                dbv[k].Reverse();
              ok = pa.Distance(pb) < 10 * tol && da[k].Magnitude() > 1e-12 && dbv[k].Magnitude() > 1e-12 &&
                   da[k].IsOpposite(dbv[k], 1e-7);
            }
            if (!ok)
              continue;
            double c = 0;
            for (int k = 0; k < n; ++k)
              c += da[k].Magnitude() / dbv[k].Magnitude() / n;
            std::vector<occ::handle<Geom_BSplineCurve>> moved;
            for (int k = 0; k < n && ok; ++k)
            {
              occ::handle<Geom_BSplineCurve> r = occ::down_cast<Geom_BSplineCurve>(A.rows[k]->Copy());
              const int                      np = r->NbPoles(), end = ea ? np : 1, next = ea ? np - 1 : 2;
              // The pole next to the end moves in proportion to the derivative.
              const double f = da[k].Magnitude() / r->Pole(end).Distance(r->Pole(next));
              const gp_Vec d = da[k].Normalized() * (c * dbv[k].Magnitude() / f);
              r->SetPole(next, r->Pole(end).Translated(d));
              // Still the line, run once from end to end.
              const gp_Vec along(r->Pole(1), r->Pole(np));
              for (int j = 2; j <= np && ok; ++j)
                ok = gp_Vec(r->Pole(j - 1), r->Pole(j)).Dot(along) > 1e-9 * along.SquareMagnitude();
              moved.push_back(r);
            }
            if (ok)
              A.rows = moved;
          }
        }
      }
    }
  }
  for (auto& sd : sides)
  {
    const TopoDS_Face& f = sd.face;
    const double       u0 = sd.u0, u1 = sd.u1, v0 = sd.v0, v1 = sd.v1;
    auto&              rows = sd.rows;
    auto straight = [&](const occ::handle<Geom_BSplineCurve>& c) {
      const gp_Pnt a = c->Pole(1), b = c->Pole(c->NbPoles());
      const gp_Lin line(a, gp_Vec(a, b).Magnitude() > 0 ? gp_Dir(gp_Vec(a, b)) : gp_Dir(0, 0, 1));
      for (int i = 2; i < c->NbPoles(); ++i)
        if (line.Distance(c->Pole(i)) > 1e-9 * (1 + a.Distance(b)))
          return false;
      return true;
    };
    // Normal to direction from a straight section: its field (`thirds` below) is a spline with knots at the thirds,
    // which the rows take, as live's faces do.
    // From a curved one too, through the section's own normals in the plane square to the direction (`thirds`).
    const bool cubic   = !periodic && !rows[0]->IsRational() && rows[0]->Degree() == 3;
    const bool thirds0 = ends.start == 2 && cubic, thirds1 = ends.end == 2 && cubic;
    if (thirds0 || thirds1)
    {
      NCollection_Array1<double> k(1, 2);
      NCollection_Array1<int>    m(1, 2);
      k(1) = u0 + (u1 - u0) / 3, k(2) = u0 + 2 * (u1 - u0) / 3, m(1) = m(2) = 1;
      for (auto& r : rows)
        r->InsertKnots(k, m, Precision::PConfusion(), false);
    }
    auto corner = [&](int a, int b, const gp_Vec& nrm, double u) {
      const gp_Vec d(rows[a]->Value(u), rows[b]->Value(u));
      return 0.9 * std::abs(d.Dot(nrm)) + 0.1 * d.Magnitude();
    };
    // Smoothstep 3s² − 2s³ in the rows' polar form at pole j's knots.
    const NCollection_Array1<double>& flat = rows[0]->KnotSequence();
    const int                         deg  = rows[0]->Degree();
    auto                              step = [&](int j) {
      double e1 = 0, e2 = 0, e3 = 0;
      for (int i = 1; i <= deg; ++i)
      {
        const double x = (flat(flat.Lower() + j - 1 + i) - u0) / (u1 - u0);
        e3 += e2 * x;
        e2 += e1 * x;
        e1 += x;
      }
      const double c2 = deg * (deg - 1) / 2.0, c3 = deg * (deg - 1) * (deg - 2) / 6.0;
      return 3 * e2 / c2 - 2 * e3 / c3;
    };
    // Pole j's Greville parameter: the mean of its degree's knots.
    auto greville = [&](int j) {
      double g = 0;
      for (int i = 1; i <= deg; ++i)
        g += flat(flat.Lower() + j - 1 + i);
      return g / deg;
    };
    // Match tangent: the faces' direction per pole column; one direction along the whole side (a plane square to it)
    // is a Normal condition along it.
    int                 ks = ends.start, ke = ends.end;
    gp_Vec              nrm0 = n0, nrm1 = n1;
    std::vector<gp_Vec> dir0, dir1;
    // Match curvature: per pole column the face's normal and its curvature along the column.
    std::vector<std::pair<gp_Vec, double>> bend0, bend1;
    auto match = [&](int a, int b, const TopoDS_Shape& adjacent, int& kind, gp_Vec& nrm, std::vector<gp_Vec>& dirs,
                     std::vector<std::pair<gp_Vec, double>>& bend) {
      if (kind < 3)
        return true;
      for (int j = 1; j <= rows[a]->NbPoles(); ++j)
      {
        gp_Pnt       p;
        gp_Vec       dt, nf;
        double       kf = 0;
        rows[a]->D1(greville(j), p, dt);
        // Along the loft's parameter at both ends, as the Normal conditions' vectors.
        const gp_Vec along = gp_Vec(p, rows[b]->Value(greville(j))) * (b > a ? 1.0 : -1.0);
        const gp_Vec d     = match_tangent_dir(adjacent, p, dt, along, 1e-4 * size, nf, kf);
        if (d.Magnitude() == 0)
          return false;
        dirs.push_back(d);
        if (kind == 4)
          bend.emplace_back(nf, kf);
      }
      kind = 1, nrm = dirs[0];
      for (const gp_Vec& d : dirs)
        if (d.Angle(dirs[0]) > 1e-9)
          kind = 3;
      return true;
    };
    if (!match(0, 1, ends.start_faces, ks, nrm0, dir0, bend0) || !match(n - 1, n - 2, ends.end_faces, ke, nrm1, dir1, bend1))
      return false;
    double ra0 = 0, ra1 = 0, rb0 = 0, rb1 = 0;
    if (ks == 1)
      ra0 = corner(0, 1, nrm0, u0), ra1 = corner(0, 1, nrm0, u1);
    if (ke == 1)
      rb0 = corner(n - 1, n - 2, nrm1, u0), rb1 = corner(n - 1, n - 2, nrm1, u1);
    // The condition's own section straight (a square's side): the corner rule above, as live's faces of degree 1 along
    // it (10-24, 2276 (A)); curved: per pole column (2276 (G), and 2318's impeller face from a curved section to a
    // straight one, each row to 1e-3 mm).
    // Column by column: (x, y, z) or homogeneous (w x, w y, w z, w) with equal weights.
    const int  nu = rows[0]->NbPoles();
    const bool homogeneous = rows[0]->IsRational();
    // The rule along the face: 0.9 (c·n) + 0.1 |c| of the chord c between the sections at each u (live 2228's face to
    // 1e-5 at every u, not only at its poles), as the poles of a curve on the rows' knots through it at their Greville
    // parameters. Rational rows: the rule's value per pole.
    auto steps = [&](int a, int b, const gp_Vec& n_all, const std::vector<gp_Vec>& dirs) {
      std::vector<double> f((size_t)nu);
      for (int j = 1; j <= nu; ++j)
      {
        const gp_Vec& nrm = dirs.empty() ? n_all : dirs[(size_t)j - 1];
        const gp_Vec  on(rows[a]->Value(greville(j)), rows[b]->Value(greville(j)));
        const double along = std::abs(on.Dot(nrm)), len = on.Magnitude();
        f[(size_t)j - 1] = ends.squared_rule && len > 0 ? (0.9 * along * along + 0.1 * len * len) / len : 0.9 * along + 0.1 * len;
      }
      if (homogeneous || !dirs.empty() || std::getenv("NOSHAPE_LOFT_STEP_PER_POLE"))
        return f;
      NCollection_Array1<double> g(1, nu);
      NCollection_Array1<int>    contact(1, nu);
      for (int j = 1; j <= nu; ++j)
        g(j) = greville(j), contact(j) = 0;
      std::vector<double> poles = f;
      int                 bad   = 0;
      BSplCLib::Interpolate(deg, flat, g, contact, 1, poles[0], bad);
      return bad ? f : poles;
    };
    // Normal to direction from a straight section: live's field along it is a natural cubic spline in u through its
    // values at the ends and the thirds, each the projected chord's length along the corners' unit directions blended
    // by the smoothstep (c2-opt-loft-continuity Loft 3: every face to 2e-6 mm; the projected chord was up to 4.9 mm
    // off mid-face). From a curved section the directions are its own normals in the plane square to the direction
    // (c2-cov2-transform-curvepattern-split-moveface-draft-loft's "Loft tangent to profile normal direction", a square
    // to a circle: 2.236496 mid-face as live's 2.236495, the projected chord 2.0). Its poles on the rows' knots,
    // through it at their Greville parameters.
    auto thirds = [&](int a, int b, const gp_Vec& nrm) {
      std::vector<gp_Vec> out;
      auto                pc = [&](double u) {
        const gp_Vec c(rows[a]->Value(u), rows[b]->Value(u));
        return c - nrm * c.Dot(nrm);
      };
      const gp_Vec c0 = pc(u0), c1 = pc(u1);
      if (c0.Magnitude() < 1e-12 || c1.Magnitude() < 1e-12)
        return out;
      const bool   line = straight(rows[a]);
      const gp_Vec e0 = c0.Normalized(), e1 = c1.Normalized();
      gp_Vec       V[4];
      for (int k = 0; k < 4; ++k)
      {
        const double x = k / 3.0, h = x * x * (3 - 2 * x), u = u0 + (u1 - u0) * x;
        const gp_Vec c = pc(u);
        gp_Vec       d = e0 * (1 - h) + e1 * h;
        if (!line)
        {
          gp_Pnt p;
          gp_Vec t;
          rows[a]->D1(u, p, t);
          d = nrm.Crossed(t);
          if (d.Dot(c) < 0)
            d.Reverse();
        }
        if (d.Magnitude() < 1e-9)
          return out;
        V[k] = d.Normalized() * c.Magnitude();
      }
      // Natural ends: the second derivatives (times the span squared) at the thirds, the end slopes (times the span).
      const gp_Vec A = (V[0] - V[1] * 2 + V[2]) * 6, B = (V[1] - V[2] * 2 + V[3]) * 6;
      const gp_Vec m1 = (A * 4 - B) / 15, m2 = (B * 4 - A) / 15;
      const gp_Vec s0 = V[1] - V[0] - m1 / 6, s3 = V[3] - V[2] + m2 / 6;
      const gp_Vec P[6] = {V[0], V[0] + s0 / 3, V[0] + s0, V[3] - s3, V[3] - s3 / 3, V[3]};
      NCollection_Array1<gp_Pnt> cp(1, 6);
      for (int i = 0; i < 6; ++i)
        cp(i + 1) = gp_Pnt(P[i].XYZ());
      NCollection_Array1<double> ck(1, 4);
      NCollection_Array1<int>    cm(1, 4);
      ck(1) = u0, ck(2) = u0 + (u1 - u0) / 3, ck(3) = u0 + 2 * (u1 - u0) / 3, ck(4) = u1;
      cm(1) = cm(4) = 4, cm(2) = cm(3) = 1;
      const Geom_BSplineCurve field(cp, ck, cm, 3);
      std::vector<double>        poles((size_t)(3 * nu));
      NCollection_Array1<double> g(1, nu);
      NCollection_Array1<int>    contact(1, nu);
      for (int j = 1; j <= nu; ++j)
      {
        g(j) = greville(j), contact(j) = 0;
        const gp_Pnt p = field.Value(g(j));
        poles[(size_t)(3 * j - 3)] = p.X(), poles[(size_t)(3 * j - 2)] = p.Y(), poles[(size_t)(3 * j - 1)] = p.Z();
      }
      int bad = 0;
      BSplCLib::Interpolate(deg, flat, g, contact, 3, poles[0], bad);
      if (bad)
        return out;
      for (int j = 0; j < nu; ++j)
        out.emplace_back(poles[(size_t)(3 * j)], poles[(size_t)(3 * j + 1)], poles[(size_t)(3 * j + 2)]);
      return out;
    };
    const std::vector<gp_Vec> across0 = thirds0 ? thirds(0, 1, nrm0) : std::vector<gp_Vec>();
    const std::vector<gp_Vec> across1 = thirds1 ? thirds(n - 1, n - 2, nrm1) : std::vector<gp_Vec>();
    const std::vector<double> step0 = ks == 1 || ks == 3 ? steps(0, 1, nrm0, dir0) : std::vector<double>();
    const std::vector<double> step1 = ke == 1 || ke == 3 ? steps(n - 1, n - 2, nrm1, dir1) : std::vector<double>();
    std::vector<double> t(n);
    for (int k = 0; k < n; ++k)
      t[k] = v0 + (v1 - v0) * (len[n - 1] > 0 ? len[k] / len[n - 1] : double(k) / (n - 1));
    for (int k = 1; k < n; ++k)
      if (!(t[k] > t[k - 1]))
        return false;
    const int                  nv = 3 * (n - 1) + 1;
    NCollection_Array2<gp_Pnt> poles(1, nu, 1, nv);
    NCollection_Array2<double> weights(1, nu, 1, nv);
    for (int j = 1; j <= nu; ++j)
    {
      std::vector<std::vector<double>> R;
      for (const auto& r : rows)
      {
        const gp_Pnt p = r->Pole(j);
        const double w = homogeneous ? r->Weight(j) : 1.0;
        R.push_back({p.X() * w, p.Y() * w, p.Z() * w, w});
      }
      // Clamped ends: derivatives along t (the first / last span standing
      // for a two-profile loft's whole parameter range).
      auto clamp = [&](int kind, double mag, const gp_Vec& nrm, double r0, double r1, int a, int b) {
        std::vector<double> d;
        if (kind == 0)
          return d;
        gp_Vec v;
        if (kind == 3)
          v = (a == 0 ? dir0 : dir1)[(size_t)j - 1] * (mag * (a == 0 ? step0 : step1)[(size_t)j - 1]);
        else if (kind == 1 && (!straight(rows[a]) || (a == 0 ? lean0 : lean1)))
        {
          // Live's per pole column (2276 (G): a circle lofted to one on a perpendicular plane, the start step changing
          // round it): 0.9 (c·n) + 0.1 |c| for the chord c between the sections' points at the pole's Greville
          // parameter (a rational circle's poles sit off it).
          v = nrm * (mag * (a == 0 ? step0 : step1)[(size_t)j - 1]);
        }
        else if (kind == 1)
          v = nrm * (mag * (r0 + (r1 - r0) * step(j)));
        else if (const auto& across = a == 0 ? across0 : across1; !across.empty())
          v = across[(size_t)j - 1] * (mag * (a < b ? 1 : -1));
        else
        {
          const double wa = R[a][3], wb = R[b][3];
          const gp_Vec chord(gp_Pnt(R[a][0] / wa, R[a][1] / wa, R[a][2] / wa), gp_Pnt(R[b][0] / wb, R[b][1] / wb, R[b][2] / wb));
          v = (chord - nrm * chord.Dot(nrm)) * (mag * (a < b ? 1 : -1));
        }
        v /= std::abs(t[b] - t[a]);
        const double w = R[a][3];
        d = {v.X() * w, v.Y() * w, v.Z() * w, 0.0};
        return d;
      };
      const auto seam = periodic ? periodic_seam_derivative(R, t) : std::vector<double>();
      const auto col  = periodic ? natural_bezier(R, t, seam, seam)
                                 : natural_bezier(R, t, clamp(ks, ends.start_mag, nrm0, ra0, ra1, 0, 1),
                                                  clamp(ke, ends.end_mag, nrm1, rb0, rb1, n - 1, n - 2));
      for (int i = 0; i < nv; ++i)
      {
        const double w = col[i][3];
        if (!(w > 0))
          return false;
        poles(j, i + 1)   = gp_Pnt(col[i][0] / w, col[i][1] / w, col[i][2] / w);
        weights(j, i + 1) = w;
      }
    }
    NCollection_Array1<double> vknots(1, n);
    NCollection_Array1<int>    vmults(1, n);
    for (int k = 0; k < n; ++k)
    {
      vknots(k + 1) = t[k];
      vmults(k + 1) = (k == 0 || k == n - 1) ? 4 : 3;
    }
    occ::handle<Geom_BSplineSurface> ns =
      homogeneous ? new Geom_BSplineSurface(poles, weights, rows[0]->Knots(), vknots, rows[0]->Multiplicities(), vmults,
                                            rows[0]->Degree(), 3)
                  : new Geom_BSplineSurface(poles, rows[0]->Knots(), vknots, rows[0]->Multiplicities(), vmults,
                                            rows[0]->Degree(), 3);
    // The spline is C2 through the sections; built as Bezier pieces, its knots there are triple (C0 to OCCT: offsets,
    // shells and the free-form checks refused it). Reduced to simple knots: the same surface (within 1e-9 of the size).
    for (int k = 2; k < n; ++k)
      if (!ns->RemoveVKnot(k, 1, 1e-9 * size))
        ns->RemoveVKnot(k, 2, 1e-9 * size);
    // Match curvature between two profiles (live c2-opt-loft-continuity Loft 1, every pole to 1e-6 mm): the cubic raised
    // to degree 5, then the pole next but one to the end set for the face's normal curvature along the column:
    // P3 = 2 P4 - P5 + 5/4 k |P5 - P4|^2 N (C'' = k |C'|^2 N; collinear and evenly spaced at a plane).
    if (n == 2 && !homogeneous && (!bend0.empty() || !bend1.empty()))
    {
      ns->IncreaseDegree(ns->UDegree(), 5);
      const int last = ns->NbVPoles();
      auto      bend = [&](const std::vector<std::pair<gp_Vec, double>>& b, int e, int s) {
        for (int j = 1; j <= (int)b.size() && j <= ns->NbUPoles(); ++j)
        {
          const gp_XYZ p5 = ns->Pole(j, e).XYZ(), p4 = ns->Pole(j, e + s).XYZ();
          const double q  = (p5 - p4).SquareModulus();
          ns->SetPole(j, e + 2 * s, gp_Pnt(2 * p4 - p5 + b[(size_t)j - 1].first.XYZ() * (1.25 * b[(size_t)j - 1].second * q)));
        }
      };
      bend(bend0, 1, 1);
      bend(bend1, last, -1);
    }
    faces.push_back({f, ns});
    // Seams (u = const, parameter v): their curves become the new surface's iso-lines.
    for (TopExp_Explorer ee(f, TopAbs_EDGE); ee.More(); ee.Next())
    {
      const TopoDS_Edge&          e = TopoDS::Edge(ee.Current());
      double                      pf, pl;
      occ::handle<Geom2d_Curve>   pc   = BRep_Tool::CurveOnSurface(e, f, pf, pl);
      occ::handle<Geom2d_Line>    line = occ::down_cast<Geom2d_Line>(pc);
      if (line.IsNull() || BRep_Tool::Degenerated(e))
        return false;
      const gp_Dir2d dir = line->Direction();
      if (std::abs(dir.X()) > 1e-12)
        continue; // a section edge: v = const, unchanged
      if (dir.Y() < 0 || std::abs(line->Location().Y()) > 1e-12 || !e.Location().IsIdentity())
        return false;
      seams.emplace_back(e, ns->UIso(line->Location().X()));
    }
  }
  if (faces.empty())
    return false;
  // Pcurves belong to the (old) surface: carry them over to the new one.
  // (A seam of a face closed on itself has two.)
  struct PCurve
  {
    TopoDS_Edge               edge;
    TopoDS_Face               face;
    occ::handle<Geom2d_Curve> forward, reversed;
  };
  std::vector<PCurve> pcurves;
  for (const auto& u : faces)
  {
    ShapeIMap edges;
    TopExp::MapShapes(u.face, TopAbs_EDGE, edges);
    for (int i = 1; i <= edges.Extent(); ++i)
    {
      TopoDS_Edge e = TopoDS::Edge(edges(i));
      double      pf, pl;
      e.Orientation(TopAbs_FORWARD);
      // (Read on the face taken forward: CurveOnSurface swaps a closed edge's two curves on a reversed face, UpdateEdge
      // doesn't: a ring's faces lost their seam, c2-loft-guide-curves-wave-washer.)
      const TopoDS_Face fwd = TopoDS::Face(u.face.Oriented(TopAbs_FORWARD));
      PCurve p{e, u.face, BRep_Tool::CurveOnSurface(e, fwd, pf, pl), {}};
      // Retimed rows: a section edge (v = const) at the u where the new surface's row meets each of its points.
      occ::handle<Geom2d_Line> line = occ::down_cast<Geom2d_Line>(p.forward);
      if (retimed && !line.IsNull() && std::abs(line->Direction().Y()) < 1e-12 && !BRep_Tool::IsClosed(e, u.face))
      {
        const occ::handle<Geom_Curve> row = u.surface->VIso(line->Location().Y());
        double                        cf, cl;
        const occ::handle<Geom_Curve> c3 = BRep_Tool::Curve(e, cf, cl);
        const int                     m  = 32;
        occ::handle<NCollection_HArray1<gp_Pnt2d>> pts = new NCollection_HArray1<gp_Pnt2d>(1, m + 1);
        occ::handle<NCollection_HArray1<double>>   ts  = new NCollection_HArray1<double>(1, m + 1);
        bool                                       ok  = !c3.IsNull();
        for (int j = 0; j <= m && ok; ++j)
        {
          const double                t = pf + (pl - pf) * j / m;
          GeomAPI_ProjectPointOnCurve on(c3->Value(t), row);
          ok = on.NbPoints() > 0 && on.LowerDistance() < 1e-4 * size;
          if (ok)
            ts->SetValue(j + 1, t), pts->SetValue(j + 1, gp_Pnt2d(on.LowerDistanceParameter(), line->Location().Y()));
        }
        if (ok)
        {
          Geom2dAPI_Interpolate gi(pts, ts, false, 1e-12);
          gi.Perform();
          if (gi.IsDone())
            p.forward = gi.Curve();
        }
      }
      if (BRep_Tool::IsClosed(e, u.face))
        p.reversed = BRep_Tool::CurveOnSurface(TopoDS::Edge(e.Reversed()), fwd, pf, pl);
      pcurves.push_back(p);
    }
  }
  BRep_Builder B;
  // (The old surfaces: the edges' curves on them go once the new ones are on, or SameParameter measures the new
  // edge curves against them: a twisted loft's side edges got 3.1 mm tolerances.)
  std::vector<occ::handle<Geom_Surface>> old_surfaces;
  for (const auto& u : faces)
    old_surfaces.push_back(BRep_Tool::Surface(u.face));
  for (const auto& u : faces)
    B.UpdateFace(u.face, u.surface, TopLoc_Location(), BRep_Tool::Tolerance(u.face));
  for (const auto& p : pcurves)
    if (p.reversed.IsNull())
      B.UpdateEdge(p.edge, p.forward, p.face, BRep_Tool::Tolerance(p.edge));
    else
      B.UpdateEdge(p.edge, p.forward, p.reversed, p.face, BRep_Tool::Tolerance(p.edge));
  for (const auto& [e, c] : seams)
    B.UpdateEdge(e, c, BRep_Tool::Tolerance(e));
  for (const auto& p : pcurves)
    for (const auto& old : old_surfaces)
      ShapeBuild_Edge().RemovePCurve(p.edge, old, TopLoc_Location());
  // ThruSections' tolerances were for its own surfaces (a twisted loft's side edges 3.1 mm off them): from the
  // smallest again, raised only where the new surfaces need it.
  auto maxtol = [&] {
    double m = 0;
    for (TopExp_Explorer x(loft, TopAbs_EDGE); x.More(); x.Next())
      m = std::max(m, BRep_Tool::Tolerance(TopoDS::Edge(x.Current())));
    return m;
  };
  const bool dbg = std::getenv("NOSHAPE_LOFT_DEBUG") != nullptr;
  if (dbg)
    std::fprintf(stderr, "natural_loft: edge tolerance %g before\n", maxtol());
  ShapeFix_ShapeTolerance().SetTolerance(loft, Precision::Confusion(), TopAbs_SHAPE);
  if (dbg)
    std::fprintf(stderr, "natural_loft: %g after the reset\n", maxtol());
  BRepLib::SameParameter(loft, tol, true);
  if (dbg)
    std::fprintf(stderr, "natural_loft: %g after SameParameter (tol %g)\n", maxtol(), tol);
  BRepLib::UpdateTolerances(loft, false);
  if (dbg)
    std::fprintf(stderr, "natural_loft: %g at the end\n", maxtol());
  return true;
}

namespace {
HHist compose(const TopoDS_Shape& input, const HHist& h12, const HHist& h23);
} // namespace

static bool open_wire(const TopoDS_Wire& w)
{
  TopoDS_Vertex a, b;
  TopExp::Vertices(w, a, b);
  return !w.Closed() && !a.IsNull() && !b.IsNull() && !a.IsSame(b);
}

// Polygon-like sections with different vertex counts (a triangle to a
// square): like Parasolid (Onshape G12), each section with fewer vertices
// gets vertices at the reference section's arc-length positions that none of
// its own vertices is nearest to, so the sections match vertex to vertex and
// the loft's faces stay ruled between them (triangle -> square: the top edge
// is split at its middle, 3920 mm³). OCCT's polar matching twists them.
// Returns false (nothing changed) when it doesn't apply; `hist` records the
// split edges (Modified).
static bool match_vertex_counts(std::vector<TopoDS_Wire>& wires, HHist& hist)
{
  struct Seq
  {
    std::vector<TopoDS_Edge>   edges; // in wire order, oriented
    std::vector<TopoDS_Vertex> starts;
    std::vector<double>        len;
    double                     total = 0;
  };
  auto seq_of = [](const TopoDS_Wire& w) {
    Seq q;
    for (BRepTools_WireExplorer ex(w); ex.More(); ex.Next())
    {
      q.edges.push_back(ex.Current());
      q.starts.push_back(ex.CurrentVertex());
      BRepAdaptor_Curve c(ex.Current());
      q.len.push_back(GCPnts_AbscissaPoint::Length(c));
      q.total += q.len.back();
    }
    return q;
  };
  // Open sections (live c2-genesis-trunk-hanger Loft 1: a line to an arc, a line and an arc, the line cut in thirds) are
  // matched end to end, each run the way of the one before it (as OCCT's SearchOrigin).
  const size_t open = std::count_if(wires.begin(), wires.end(), open_wire);
  if (open != 0 && open != wires.size())
    return false;
  auto count = [](const TopoDS_Wire& w) {
    size_t n = 0;
    for (BRepTools_WireExplorer ex(w); ex.More(); ex.Next())
      ++n;
    return n;
  };
  if (std::all_of(wires.begin(), wires.end(), [&](const TopoDS_Wire& w) { return count(w) == count(wires[0]); }))
    return false;
  if (open != 0)
    for (size_t i = 1; i < wires.size(); ++i)
    {
      const auto ends = [&](size_t j) {
        Seq q = seq_of(wires[j]);
        return std::make_pair(BRep_Tool::Pnt(q.starts.front()), BRep_Tool::Pnt(TopExp::LastVertex(q.edges.back(), true)));
      };
      const auto [p0, p1] = ends(i - 1);
      const auto [q0, q1] = ends(i);
      if (q0.Distance(p0) + q1.Distance(p1) <= q0.Distance(p1) + q1.Distance(p0))
        continue;
      std::vector<TopoDS_Edge> es;
      for (BRepTools_WireExplorer ex(wires[i]); ex.More(); ex.Next())
        es.push_back(TopoDS::Edge(ex.Current().Reversed()));
      BRepBuilderAPI_MakeWire mk;
      for (auto e = es.rbegin(); e != es.rend(); ++e)
        mk.Add(*e);
      if (!mk.IsDone())
        return false;
      wires[i] = mk.Wire();
    }
  std::vector<Seq> seqs;
  size_t           m = 0;
  for (const auto& w : wires)
  {
    seqs.push_back(seq_of(w));
    if ((open == 0 && seqs.back().edges.size() < 2) || seqs.back().total <= 0)
      return false; // a circle or a single closed curve: OCCT's polar matching is Onshape's
    m = std::max(m, seqs.back().edges.size());
  }
  auto params = [](const Seq& q) {
    std::vector<double> t{0};
    for (size_t k = 0; k + 1 < q.len.size(); ++k)
      t.push_back(t.back() + q.len[k] / q.total);
    return t;
  };
  // Point at normalized arc length t along a sequence.
  auto point_at = [](const Seq& q, double t) {
    double d = t * q.total;
    for (size_t k = 0; k < q.edges.size(); ++k)
    {
      if (d <= q.len[k] || k + 1 == q.edges.size())
      {
        BRepAdaptor_Curve c(q.edges[k]);
        const bool        fwd = q.edges[k].Orientation() != TopAbs_REVERSED;
        GCPnts_AbscissaPoint ap(c, fwd ? d : -d, fwd ? c.FirstParameter() : c.LastParameter());
        return std::make_pair(k, ap.Parameter());
      }
      d -= q.len[k];
    }
    return std::make_pair(q.edges.size() - 1, 0.0);
  };
  hist = new BRepTools_History();
  for (size_t si = 0; si < wires.size(); ++si)
  {
    const Seq& q = seqs[si];
    if (q.edges.size() == m)
      continue;
    // Reference: the nearest section with the most vertices.
    size_t ref = 0, best_gap = SIZE_MAX;
    for (size_t r = 0; r < seqs.size(); ++r)
      if (seqs[r].edges.size() == m && (r > si ? r - si : si - r) < best_gap)
        ref = r, best_gap = r > si ? r - si : si - r;
    const Seq&                R  = seqs[ref];
    const std::vector<double> sw = params(q);
    const size_t              k  = q.edges.size();
    // For each rotation of the reference: monotone assignment of our vertices
    // (ours[0] -> its rotated vertex 0) minimizing the arc-length offsets; the
    // other reference vertices become insertions. Keep the rotation whose
    // matched points are closest in space.
    double                 best_cost = 1e300;
    std::vector<double>    best_t; // normalized params on W of the m points, in reference order from rot
    size_t                 best_rot = 0;
    for (size_t rot = 0; rot < (open != 0 ? 1 : m); ++rot)
    {
      std::vector<double> tr(m);
      const std::vector<double> t0 = params(R);
      for (size_t j = 0; j < m; ++j)
        tr[j] = std::fmod(t0[(rot + j) % m] - t0[rot] + 1.0, 1.0);
      // dp[i][j]: our vertex i at reference vertex j (j increasing), cost of |s - t|.
      std::vector<std::vector<double>> dp(k, std::vector<double>(m, 1e300));
      std::vector<std::vector<int>>    from(k, std::vector<int>(m, -1));
      dp[0][0] = 0;
      for (size_t i = 1; i < k; ++i)
        for (size_t j = i; j < m; ++j)
          for (size_t p = i - 1; p < j; ++p)
            if (dp[i - 1][p] < 1e300)
            {
              const double c = dp[i - 1][p] + std::abs(sw[i] - tr[j]);
              if (c < dp[i][j])
                dp[i][j] = c, from[i][j] = (int)p;
            }
      size_t jl = k - 1;
      for (size_t j = k - 1; j < m; ++j)
        if (dp[k - 1][j] < dp[k - 1][jl])
          jl = j;
      std::vector<int> at(k);
      at[k - 1] = (int)jl;
      for (size_t i = k - 1; i > 0; --i)
        at[i - 1] = from[i][at[i]];
      std::vector<double> tw(m, -1);
      for (size_t i = 0; i < k; ++i)
        tw[at[i]] = sw[i];
      for (size_t j = 0; j < m; ++j)
        if (tw[j] < 0)
          tw[j] = tr[j];
      double cost = 0;
      for (size_t j = 0; j < m; ++j)
      {
        const auto [e, prm] = point_at(q, tw[j]);
        cost += BRepAdaptor_Curve(q.edges[e]).Value(prm).Distance(BRep_Tool::Pnt(R.starts[(rot + j) % m]));
      }
      if (cost < best_cost - 1e-12)
        best_cost = cost, best_t = tw, best_rot = rot;
    }
    // Split our edges at the inserted points (params not at our vertices), an edge's at even steps of its parameter
    // (live 2162: c2-impeller-loft's circle, two arcs, gets the D's two other corners as its long arc's thirds, 3 x
    // 92.88 deg; G12's triangle the square's fourth corner at its edge's middle; c2-surf-workshop-loft's quintic
    // Bezier 25.48 / 19.52 / 23.05 mm). `best_t` follows them (the start below).
    std::vector<TopoDS_Edge> out;
    std::vector<double>      cuts;
    for (double t : best_t)
      if (std::none_of(sw.begin(), sw.end(), [&](double s) { return std::abs(s - t) < 1e-12; }))
        cuts.push_back(t);
    std::sort(cuts.begin(), cuts.end());
    {
      std::vector<double> even = cuts;
      for (size_t e = 0; e < k; ++e)
      {
        std::vector<size_t> on;
        for (size_t c = 0; c < cuts.size(); ++c)
          if (point_at(q, cuts[c]).first == e)
            on.push_back(c);
        if (on.empty())
          continue;
        // (A line's or a circle's parameter runs with its length: its even lengths, the same cuts to the last bit.)
        BRepAdaptor_Curve cv(q.edges[e]);
        const bool        uniform = cv.GetType() == GeomAbs_Line || cv.GetType() == GeomAbs_Circle;
        const bool        fwd     = q.edges[e].Orientation() != TopAbs_REVERSED;
        const double      f = cv.FirstParameter(), l = cv.LastParameter();
        for (size_t j = 0; j < on.size(); ++j)
        {
          const double p = f + (l - f) * double(fwd ? j + 1 : on.size() - j) / double(on.size() + 1);
          even[on[j]]    = uniform ? sw[e] + q.len[e] / q.total * double(j + 1) / double(on.size() + 1)
                                   : sw[e] + (fwd ? GCPnts_AbscissaPoint::Length(cv, f, p) : GCPnts_AbscissaPoint::Length(cv, p, l)) / q.total;
        }
      }
      for (double& t : best_t)
        for (size_t c = 0; c < cuts.size(); ++c)
          if (std::abs(t - cuts[c]) < 1e-12)
          {
            t = even[c];
            break;
          }
      cuts = even;
    }
    for (size_t e = 0; e < k; ++e)
    {
      std::vector<double> mine;
      for (double t : cuts)
        if (point_at(q, t).first == e)
          mine.push_back(point_at(q, t).second);
      if (mine.empty())
      {
        out.push_back(q.edges[e]);
        continue;
      }
      const TopoDS_Edge&      E   = q.edges[e];
      const bool              fwd = E.Orientation() != TopAbs_REVERSED;
      double                  f, l;
      occ::handle<Geom_Curve> c = BRep_Tool::Curve(E, f, l);
      std::vector<double>     prm{fwd ? f : l};
      prm.insert(prm.end(), mine.begin(), mine.end());
      prm.push_back(fwd ? l : f);
      std::vector<TopoDS_Vertex> vs{TopExp::FirstVertex(E, true)};
      for (size_t i = 0; i < mine.size(); ++i)
        vs.push_back(BRepBuilderAPI_MakeVertex(c->Value(mine[i])));
      vs.push_back(TopExp::LastVertex(E, true));
      for (size_t i = 0; i + 1 < prm.size(); ++i)
      {
        TopoDS_Edge piece = fwd ? BRepBuilderAPI_MakeEdge(c, vs[i], vs[i + 1], prm[i], prm[i + 1]).Edge()
                                : TopoDS::Edge(BRepBuilderAPI_MakeEdge(c, vs[i + 1], vs[i], prm[i + 1], prm[i]).Edge().Reversed());
        TopoDS_Edge key = E;
        key.Orientation(TopAbs_FORWARD);
        hist->AddModified(key, piece);
        out.push_back(piece);
      }
    }
    // Start where the reference starts.
    const double t_start = best_t[(m - best_rot) % m];
    size_t       start   = 0;
    double       acc     = 0;
    for (size_t i = 0; i < out.size(); ++i)
    {
      if (std::abs(acc - t_start) < 1e-9)
        start = i;
      BRepAdaptor_Curve c(out[i]);
      acc += GCPnts_AbscissaPoint::Length(c) / q.total;
    }
    BRepBuilderAPI_MakeWire mk;
    for (size_t i = 0; i < out.size(); ++i)
      mk.Add(out[(start + i) % out.size()]);
    if (!mk.IsDone())
      return false;
    wires[si] = mk.Wire();
  }
  return true;
}

// Each later single-circle section re-made as one circle edge starting in the direction the first section starts (from
// its own centre), so the ruled loft's side edge is a line on the cone (OCCT's KPart wants the seams in line). Live's
// coaxial loft with the second sketch's x axis turned 90° is the same cone (loft-coaxial-1206 seam). `hist` records the
// new edges (Modified). False when nothing changed.
static bool seat_coaxial_circles(std::vector<TopoDS_Wire>& wires, HHist& hist)
{
  auto circle_of = [](const TopoDS_Wire& w, TopoDS_Edge& e) -> occ::handle<Geom_Circle> {
    int count = 0;
    for (BRepTools_WireExplorer ex(w); ex.More(); ex.Next(), ++count)
      e = ex.Current();
    if (count != 1 || !BRep_Tool::IsClosed(e))
      return nullptr;
    double                  f, l;
    occ::handle<Geom_Curve> c = BRep_Tool::Curve(e, f, l);
    if (auto t = occ::down_cast<Geom_TrimmedCurve>(c); !t.IsNull())
      c = t->BasisCurve();
    return occ::down_cast<Geom_Circle>(c);
  };
  if (wires.size() < 2)
    return false;
  TopoDS_Edge                    e0;
  const occ::handle<Geom_Circle> c0 = circle_of(wires[0], e0);
  if (c0.IsNull())
    return false;
  TopoDS_Vertex v0, v1;
  TopExp::Vertices(e0, v0, v1);
  const gp_Vec dir(c0->Location(), BRep_Tool::Pnt(v0));
  // Each wire run the first one's way round (unseated, ThruSections' compatibility check turns them so).
  auto sense = [&](const occ::handle<Geom_Circle>& c, const TopoDS_Edge& e) {
    return (c->Axis().Direction().Dot(c0->Axis().Direction()) > 0) == (e.Orientation() == TopAbs_FORWARD);
  };
  const bool   way = sense(c0, e0);
  bool         any = false;
  for (size_t i = 1; i < wires.size(); ++i)
  {
    TopoDS_Edge                    e;
    const occ::handle<Geom_Circle> c = circle_of(wires[i], e);
    if (c.IsNull())
      return any;
    const gp_Ax1 ax = c->Axis();
    gp_Vec       d  = dir - gp_Vec(ax.Direction()) * dir.Dot(gp_Vec(ax.Direction()));
    if (d.Magnitude() < Precision::Confusion())
      return any;
    const double t = ElCLib::Parameter(c->Circ(), c->Location().Translated(d.Normalized() * c->Radius()));
    double       f, l;
    BRep_Tool::Range(e, f, l);
    if (std::abs(std::remainder(t - f, 2 * M_PI)) < 1e-12)
      continue;
    const TopoDS_Vertex v  = BRepBuilderAPI_MakeVertex(c->Value(t)).Vertex();
    TopoDS_Edge         ne = BRepBuilderAPI_MakeEdge(c, v, v, t, t + 2 * M_PI).Edge();
    ne.Orientation(sense(c, e) == way ? e.Orientation() : TopAbs::Reverse(e.Orientation()));
    wires[i] = BRepBuilderAPI_MakeWire(ne).Wire();
    if (hist.IsNull())
      hist = new BRepTools_History();
    hist->AddModified(e.Oriented(TopAbs_FORWARD), ne.Oriented(TopAbs_FORWARD));
    any = true;
  }
  return any;
}

// A closed single-curve section (a circle) lofted to polygons: Parasolid
// splits it where the nearest polygon's corners point from its centre (live
// L1: square 40 -> circle Ø30 split at 45°, each corner straight to the circle
// point on its diagonal, 6 faces; OCCT also splits at the circle's own seam,
// 7). Sections of equal vertex counts then pair start to start, each
// polygon's start the corner nearest in angle to the previous section's,
// clockwise about the loft's direction on a tie (live L2 bodydetails: square
// 40 -> circle Ø40 -> square 20 turned 45°: the side edges run from each
// corner to the top corner 45° clockwise, 6 faces); a circle and the polygon
// it was split from pair start to start in a two-section loft (live loft-continuity Loft 3: a circle
// to a square 10 mm off its axis). `hist` records the circles' pieces (Modified). False when there's
// no such section (nothing changed).
static bool split_closed_sections(std::vector<TopoDS_Wire>& wires, HHist& hist)
{
  auto edges_of = [](const TopoDS_Wire& w) {
    std::vector<TopoDS_Edge> es;
    for (BRepTools_WireExplorer ex(w); ex.More(); ex.Next())
      es.push_back(ex.Current());
    return es;
  };
  auto starts_of = [](const TopoDS_Wire& w) {
    std::vector<gp_Pnt> ps;
    for (BRepTools_WireExplorer ex(w); ex.More(); ex.Next())
      ps.push_back(BRep_Tool::Pnt(ex.CurrentVertex()));
    return ps;
  };
  auto centre = [](const TopoDS_Shape& w) {
    GProp_GProps g;
    BRepGProp::LinearProperties(w, g);
    return g.CentreOfMass();
  };
  const std::vector<TopoDS_Wire> before = wires;
  bool                           split  = false;
  std::vector<size_t>            split_from(wires.size(), SIZE_MAX);
  for (size_t si = 0; si < wires.size(); ++si)
  {
    const std::vector<TopoDS_Edge> own = edges_of(before[si]);
    if (own.size() != 1 || own[0].Orientation() == TopAbs_REVERSED)
      continue;
    double                  f = 0, l = 0;
    occ::handle<Geom_Curve> c = BRep_Tool::Curve(own[0], f, l);
    if (c.IsNull() || !c->IsPeriodic() || !BRep_Tool::IsClosed(own[0]))
      continue;
    size_t ref = SIZE_MAX, gap = SIZE_MAX;
    for (size_t r = 0; r < wires.size(); ++r)
      if (r != si && edges_of(before[r]).size() >= 2 && (r > si ? r - si : si - r) < gap)
        ref = r, gap = r > si ? r - si : si - r;
    if (ref == SIZE_MAX)
      continue;
    const gp_Pnt        cr = centre(before[ref]), cs = centre(before[si]);
    const double        period = l - f;
    std::vector<double> ts;
    for (const gp_Pnt& v : starts_of(before[ref]))
    {
      GeomAPI_ProjectPointOnCurve pr(cs.Translated(gp_Vec(cr, v)), c, f, l);
      if (pr.NbPoints() == 0)
        return false;
      ts.push_back(pr.LowerDistanceParameter());
    }
    // From the first corner's point on, increasing along the curve.
    const double t0 = ts[0];
    for (double& t : ts)
      t = t0 + std::fmod(std::fmod(t - t0, period) + period, period);
    std::sort(ts.begin() + 1, ts.end());
    // A circle in equal arcs from there (live 1788: a rounded rectangle's 8 segments to a Ø30 circle split it every
    // 45° from the direction of the first corner, not at each corner's direction), the first corner's direction
    // taken about the circle's own centre (live 2162: a 60 x 30 rectangle centred 20 mm off a Ø65 circle's axis cuts
    // it at -123.69°, its first corner's angle about the circle's centre, not -153.4° about its own).
    if (GeomAdaptor_Curve(c).GetType() == GeomAbs_Circle)
    {
      GeomAPI_ProjectPointOnCurve pr(starts_of(before[ref])[0], c, f, l);
      if (pr.NbPoints() == 0)
        return false;
      ts[0] = pr.LowerDistanceParameter();
      for (size_t k = 1; k < ts.size(); ++k)
        ts[k] = ts[0] + period * (double)k / (double)ts.size();
    }
    ts.push_back(ts[0] + period);
    BRepBuilderAPI_MakeWire mk;
    TopoDS_Edge             key = own[0];
    key.Orientation(TopAbs_FORWARD);
    TopoDS_Vertex first, prev;
    for (size_t k = 0; k + 1 < ts.size(); ++k)
    {
      if (!(ts[k + 1] - ts[k] > 1e-9))
        return false;
      TopoDS_Vertex v0 = k == 0 ? BRepBuilderAPI_MakeVertex(c->Value(ts[0])).Vertex() : prev;
      if (k == 0)
        first = v0;
      TopoDS_Vertex v1 = k + 2 == ts.size() ? first : BRepBuilderAPI_MakeVertex(c->Value(ts[k + 1])).Vertex();
      TopoDS_Edge   e  = BRepBuilderAPI_MakeEdge(c, v0, v1, ts[k], ts[k + 1]).Edge();
      prev             = v1;
      mk.Add(e);
      if (hist.IsNull())
        hist = new BRepTools_History();
      hist->AddModified(key, e);
    }
    if (!mk.IsDone())
      return false;
    wires[si] = mk.Wire();
    // (Two sections only: circle -> square -> another, live surf-intro Loft 1, still turns to the nearest corner.)
    if (wires.size() == 2)
      split_from[si] = ref;
    split = true;
  }
  if (!split)
    return false;
  // Pair the starts when the counts now agree.
  const size_t m = edges_of(wires[0]).size();
  for (const auto& w : wires)
    if (edges_of(w).size() != m)
      return true;
  for (size_t i = 1; i < wires.size(); ++i)
  {
    if (split_from[i - 1] == i || split_from[i] == i - 1)
      continue;
    const std::vector<gp_Pnt> prev = starts_of(wires[i - 1]), mine = starts_of(wires[i]);
    const gp_Pnt              cp = centre(wires[i - 1]), cm = centre(wires[i]);
    const gp_Vec              axis(cp, cm);
    if (axis.Magnitude() < Precision::Confusion())
      continue;
    const gp_Dir z(axis);
    const gp_Vec a(cp, prev[0]);
    size_t       best = 0;
    double       bd   = 1e300;
    for (size_t k = 0; k < mine.size(); ++k)
    {
      const gp_Vec b(cm, mine[k]);
      // Signed angle from a to b about z, in (-pi, pi]; a tie goes clockwise.
      const double ang = a.AngleWithRef(b, gp_Vec(z));
      const double d   = std::abs(ang) - (ang < 0 ? 1e-9 : 0);
      if (d < bd)
        bd = d, best = k;
    }
    if (best != 0)
      wires[i] = rotate_wire_start(wires[i], mine[best]);
  }
  return true;
}

// Loft connections (Onshape's Match connections): `conns[c][w]` is
// connection c's point on section wire w. Each wire is split at its points,
// turned to run like the first wire (by its normal), started at the first
// connection, and the edges between consecutive connections are evened out
// (the longest split at its middle) so that ThruSections pairs connection
// with connection. `hist` records the split edges (Modified). False when a
// point is off its wire or the connections come in different orders.
static bool connect_sections(std::vector<TopoDS_Wire>& wires, const std::vector<std::vector<gp_Pnt>>& conns,
                             double tol, HHist& hist)
{
  const size_t k = conns.size(), nw = wires.size();
  auto edges_of = [](const TopoDS_Wire& w) {
    std::vector<TopoDS_Edge> es;
    for (BRepTools_WireExplorer ex(w); ex.More(); ex.Next())
      es.push_back(ex.Current());
    return es;
  };
  auto key_of = [](const TopoDS_Edge& e) {
    TopoDS_Edge key = e;
    key.Orientation(TopAbs_FORWARD);
    return key;
  };
  // Each piece made here and the original edge it came from.
  std::vector<std::pair<TopoDS_Edge, TopoDS_Edge>> origin;
  auto root = [&](const TopoDS_Edge& e) {
    for (const auto& [piece, orig] : origin)
      if (piece.IsSame(e))
        return orig;
    return key_of(e);
  };
  // Pieces of `E` split at curve parameters `cuts`, in wire order.
  auto split = [&](const TopoDS_Edge& E, std::vector<double> cuts) {
    std::vector<TopoDS_Edge> out;
    const bool              fwd = E.Orientation() != TopAbs_REVERSED;
    double                  f, l;
    occ::handle<Geom_Curve> c = BRep_Tool::Curve(E, f, l);
    std::sort(cuts.begin(), cuts.end());
    if (!fwd)
      std::reverse(cuts.begin(), cuts.end());
    std::vector<double> prm{fwd ? f : l};
    prm.insert(prm.end(), cuts.begin(), cuts.end());
    prm.push_back(fwd ? l : f);
    std::vector<TopoDS_Vertex> vs{TopExp::FirstVertex(E, true)};
    for (double t : cuts)
      vs.push_back(BRepBuilderAPI_MakeVertex(c->Value(t)));
    vs.push_back(TopExp::LastVertex(E, true));
    for (size_t i = 0; i + 1 < prm.size(); ++i)
    {
      TopoDS_Edge piece = fwd ? BRepBuilderAPI_MakeEdge(c, vs[i], vs[i + 1], prm[i], prm[i + 1]).Edge()
                              : TopoDS::Edge(BRepBuilderAPI_MakeEdge(c, vs[i + 1], vs[i], prm[i + 1], prm[i]).Edge().Reversed());
      origin.emplace_back(piece, root(E));
      out.push_back(piece);
    }
    return out;
  };
  auto normal_of = [](const std::vector<TopoDS_Edge>& es) {
    gp_Vec nrm;
    std::vector<gp_Pnt> pts;
    for (const auto& e : es)
    {
      BRepAdaptor_Curve c(e);
      for (int i = 0; i < 8; ++i)
      {
        const double t = e.Orientation() != TopAbs_REVERSED ? c.FirstParameter() + (c.LastParameter() - c.FirstParameter()) * i / 8
                                                            : c.LastParameter() - (c.LastParameter() - c.FirstParameter()) * i / 8;
        pts.push_back(c.Value(t));
      }
    }
    for (size_t i = 0; i < pts.size(); ++i)
      nrm += gp_Vec(pts[i].XYZ()).Crossed(gp_Vec(pts[(i + 1) % pts.size()].XYZ()));
    return nrm;
  };
  std::vector<std::vector<TopoDS_Edge>> all(nw);
  std::vector<std::vector<size_t>>      at(nw, std::vector<size_t>(k));
  gp_Vec                                n0;
  // A section of one closed curve (a circle): with one connection it is cut into equal arcs from its connection point,
  // its own seam dropped (live asm-suspension 995636's Loft 1: a Ø24 circle to a 15 x 24 tab, 4 arcs of 90° from the
  // point, the tab's corner on it).
  std::vector<TopoDS_Edge> whole(nw);
  for (size_t w = 0; w < nw; ++w)
  {
    std::vector<TopoDS_Edge> es = edges_of(wires[w]);
    if (es.empty())
      return false;
    // Run like the first wire.
    const gp_Vec nrm = normal_of(es);
    if (w == 0)
      n0 = nrm;
    else if (nrm.Dot(n0) < 0)
    {
      std::reverse(es.begin(), es.end());
      for (auto& e : es)
        e = TopoDS::Edge(e.Reversed());
    }
    if (k == 1 && es.size() == 1 && BRep_Tool::IsClosed(es[0]))
    {
      double                  f, l;
      occ::handle<Geom_Curve> cv = BRep_Tool::Curve(es[0], f, l);
      if (!cv.IsNull() && cv->IsPeriodic() && std::abs((l - f) - cv->Period()) < 1e-9)
        whole[w] = es[0];
    }
    // Each point: its edge and parameter (or the vertex starting an edge).
    std::vector<std::vector<double>> cuts(es.size());
    std::vector<std::pair<size_t, double>> where(k);
    for (size_t c = 0; c < k; ++c)
    {
      double best = 1e300;
      for (size_t i = 0; i < es.size(); ++i)
      {
        double                  f, l;
        occ::handle<Geom_Curve> cv = BRep_Tool::Curve(es[i], f, l);
        if (cv.IsNull())
          return false;
        GeomAPI_ProjectPointOnCurve pr(conns[c][w], cv, f, l);
        for (int j = 1; j <= pr.NbPoints(); ++j)
          if (pr.Distance(j) < best)
            best = pr.Distance(j), where[c] = {i, pr.Parameter(j)};
        for (double t : {f, l})
          if (cv->Value(t).Distance(conns[c][w]) < best)
            best = cv->Value(t).Distance(conns[c][w]), where[c] = {i, t};
      }
      if (best > tol)
        return false;
      double f, l;
      BRep_Tool::Range(es[where[c].first], f, l);
      if (std::abs(where[c].second - f) > 1e-9 && std::abs(where[c].second - l) > 1e-9)
        cuts[where[c].first].push_back(where[c].second);
    }
    // Split, and find the edge each connection starts.
    std::vector<TopoDS_Edge> out;
    for (size_t i = 0; i < es.size(); ++i)
      if (cuts[i].empty())
        out.push_back(es[i]);
      else
        for (const auto& piece : split(es[i], cuts[i]))
          out.push_back(piece);
    for (size_t c = 0; c < k; ++c)
    {
      size_t best = 0;
      double bd   = 1e300;
      for (size_t i = 0; i < out.size(); ++i)
      {
        const double d = BRep_Tool::Pnt(TopExp::FirstVertex(out[i], true)).Distance(conns[c][w]);
        if (d < bd)
          bd = d, best = i;
      }
      if (bd > tol)
        return false;
      at[w][c] = best;
    }
    // Start at the first connection.
    const size_t s0 = at[w][0];
    std::rotate(out.begin(), out.begin() + (long)s0, out.end());
    for (auto& a : at[w])
      a = (a + out.size() - s0) % out.size();
    all[w] = out;
  }
  // The connections in the same order round every wire.
  auto order = [&](size_t w) {
    std::vector<size_t> o(k);
    for (size_t c = 0; c < k; ++c)
      o[c] = c;
    std::sort(o.begin(), o.end(), [&](size_t a, size_t b) { return at[w][a] < at[w][b]; });
    return o;
  };
  const std::vector<size_t> o0 = order(0);
  for (size_t w = 0; w < nw; ++w)
  {
    if (order(w) != o0)
      return false;
    for (size_t c = 1; c < k; ++c)
      if (at[w][o0[c]] == at[w][o0[c - 1]])
        return false; // two connections at one point
  }
  if (k == 1)
  {
    size_t target = 0;
    for (size_t w = 0; w < nw; ++w)
      target = std::max(target, all[w].size());
    for (size_t w = 0; w < nw; ++w)
    {
      if (whole[w].IsNull() || target < 2)
        continue;
      double                  f, l;
      occ::handle<Geom_Curve> cv = BRep_Tool::Curve(whole[w], f, l);
      GeomAPI_ProjectPointOnCurve pr(conns[0][w], cv, f, l);
      if (pr.NbPoints() == 0)
        return false;
      const double  t0  = pr.LowerDistanceParameter(), period = l - f;
      const bool    fwd = whole[w].Orientation() != TopAbs_REVERSED;
      std::vector<TopoDS_Vertex> vs;
      for (size_t i = 0; i < target; ++i)
        vs.push_back(BRepBuilderAPI_MakeVertex(cv->Value(t0 + (fwd ? 1.0 : -1.0) * period * (double)i / (double)target)));
      std::vector<TopoDS_Edge> out;
      for (size_t i = 0; i < target; ++i)
      {
        const TopoDS_Vertex& a = vs[i];
        const TopoDS_Vertex& b = vs[(i + 1) % target];
        const double         p0 = t0 + period * (double)i / (double)target, p1 = t0 + period * (double)(i + 1) / (double)target;
        // (Backward along the curve: each arc made forward from its far end, then turned.)
        TopoDS_Edge piece = fwd ? BRepBuilderAPI_MakeEdge(cv, a, b, p0, p1).Edge()
                                : TopoDS::Edge(BRepBuilderAPI_MakeEdge(cv, b, a, 2 * t0 - p1, 2 * t0 - p0).Edge().Reversed());
        origin.emplace_back(piece, key_of(whole[w]));
        out.push_back(piece);
      }
      all[w]   = out;
      at[w][0] = 0;
    }
  }
  // Even out the edges between consecutive connections.
  for (size_t j = 0; j < k; ++j)
  {
    auto span = [&](size_t w) {
      const size_t a = at[w][o0[j]], b = j + 1 < k ? at[w][o0[j + 1]] : all[w].size();
      return std::make_pair(a, b);
    };
    size_t target = 0;
    for (size_t w = 0; w < nw; ++w)
      target = std::max(target, span(w).second - span(w).first);
    for (size_t w = 0; w < nw; ++w)
      while (span(w).second - span(w).first < target)
      {
        const auto [a, b] = span(w);
        size_t     longest = a;
        double     len     = -1;
        for (size_t i = a; i < b; ++i)
        {
          BRepAdaptor_Curve c(all[w][i]);
          const double      li = GCPnts_AbscissaPoint::Length(c);
          if (li > len)
            len = li, longest = i;
        }
        BRepAdaptor_Curve    c(all[w][longest]);
        GCPnts_AbscissaPoint mid(c, len / 2, c.FirstParameter());
        if (!mid.IsDone())
          return false;
        const auto pieces = split(all[w][longest], {mid.Parameter()});
        all[w].erase(all[w].begin() + (long)longest);
        all[w].insert(all[w].begin() + (long)longest, pieces.begin(), pieces.end());
        for (size_t c2 = 0; c2 < k; ++c2)
          if (at[w][c2] > longest)
            at[w][c2] += 1;
      }
  }
  for (size_t w = 0; w < nw; ++w)
  {
    BRepBuilderAPI_MakeWire mk;
    for (const auto& e : all[w])
    {
      mk.Add(e);
      const TopoDS_Edge orig = root(e);
      if (!orig.IsSame(e))
      {
        if (hist.IsNull())
          hist = new BRepTools_History();
        hist->AddModified(orig, e);
      }
    }
    if (!mk.IsDone())
      return false;
    wires[w] = mk.Wire();
  }
  return true;
}

// A straight path square to both of two profiles adds nothing to the loft: its sections are the plain loft's (live
// c2-loft-paths-guides' Loft 2, a line along the axis beyond both profiles: 7/13/9, the plain loft's volume).
static bool straight_path_square_to(const TopoDS_Shape& path, const std::vector<TopoDS_Wire>& wires)
{
  if (wires.size() != 2)
    return false;
  ShapeIMap edges;
  TopExp::MapShapes(path, TopAbs_EDGE, edges);
  if (edges.Extent() != 1)
    return false;
  const BRepAdaptor_Curve c(TopoDS::Edge(edges(1)));
  if (c.GetType() != GeomAbs_Line)
    return false;
  for (const TopoDS_Wire& w : wires)
  {
    BRepLib_FindSurface fs(w, Precision::Confusion(), true);
    const auto          pl = fs.Found() ? occ::down_cast<Geom_Plane>(fs.Surface()) : occ::handle<Geom_Plane>();
    if (pl.IsNull() || !pl->Axis().Direction().IsParallel(c.Line().Direction(), 1e-9))
      return false;
  }
  return true;
}

// Loft along a path (Onshape's Path): the matched section wires carried
// along `spine` (MakePipeShell), and `count` sections cut from that at even
// steps of the path between the first and last profile, so the loft runs
// through them all (live "psb (10-24 f)": a □20 along a quarter arc gives
// 25100.80 with 5 sections, 25128.64 with 10, the exact sweep 25132.74).
// False when the sections can't be made (the wires are left as they were).
// A profile's place on a path: the arc length of the path point nearest its centre (sampled, then narrowed).
static double place_on_path(const TopoDS_Wire& path, const TopoDS_Wire& w)
{
  BRepAdaptor_CompCurve cc(path);
  GProp_GProps          g;
  BRepGProp::LinearProperties(w, g);
  const gp_Pnt c  = g.CentreOfMass();
  const double u0 = cc.FirstParameter(), u1 = cc.LastParameter();
  const int    N  = 2000;
  int          bi = 0;
  for (int i = 1; i <= N; ++i)
    if (cc.Value(u0 + (u1 - u0) * i / N).Distance(c) < cc.Value(u0 + (u1 - u0) * bi / N).Distance(c))
      bi = i;
  double lo = u0 + (u1 - u0) * std::max(0, bi - 1) / N, hi = u0 + (u1 - u0) * std::min(N, bi + 1) / N;
  for (int i = 0; i < 80; ++i)
  {
    const double a = lo + (hi - lo) / 3, b = hi - (hi - lo) / 3;
    if (cc.Value(a).Distance(c) < cc.Value(b).Distance(c))
      hi = b;
    else
      lo = a;
  }
  return GCPnts_AbscissaPoint::Length(cc, u0, 0.5 * (lo + hi));
}

// A closed path's edges run the other way round.
static TopoDS_Wire wire_reversed(const TopoDS_Wire& w)
{
  std::vector<TopoDS_Edge> es;
  for (BRepTools_WireExplorer ex(w); ex.More(); ex.Next())
    es.push_back(ex.Current());
  BRepBuilderAPI_MakeWire mw;
  for (auto e = es.rbegin(); e != es.rend(); ++e)
    mw.Add(TopoDS::Edge(e->Reversed()));
  return mw.IsDone() ? mw.Wire() : TopoDS_Wire();
}

// A closed path opened at arc length s instead: from there round to there again.
static TopoDS_Wire wire_from_arc(const TopoDS_Wire& w, double s)
{
  BRepAdaptor_CompCurve cc(w);
  GCPnts_AbscissaPoint  ap(cc, s, cc.FirstParameter());
  if (!ap.IsDone())
    return TopoDS_Wire();
  TopoDS_Edge at;
  double      u;
  cc.Edge(ap.Parameter(), at, u);
  std::vector<TopoDS_Edge> es;
  for (BRepTools_WireExplorer ex(w); ex.More(); ex.Next())
    es.push_back(ex.Current());
  const auto k = std::find_if(es.begin(), es.end(), [&](const TopoDS_Edge& e) { return e.IsSame(at); });
  if (k == es.end())
    return TopoDS_Wire();
  double                  a, b;
  occ::handle<Geom_Curve> c = BRep_Tool::Curve(*k, a, b);
  if (c.IsNull())
    return TopoDS_Wire();
  const bool   rev  = k->Orientation() == TopAbs_REVERSED;
  const double tiny = 1e-9 * (1 + b - a);
  BRepBuilderAPI_MakeWire mw;
  auto piece = [&](double lo, double hi) {
    if (hi - lo <= tiny)
      return;
    const TopoDS_Edge e = BRepBuilderAPI_MakeEdge(c, lo, hi).Edge();
    mw.Add(rev ? TopoDS::Edge(e.Reversed()) : e);
  };
  rev ? piece(a, u) : piece(u, b);
  for (auto e = k + 1; e != es.end(); ++e)
    mw.Add(*e);
  for (auto e = es.begin(); e != k; ++e)
    mw.Add(*e);
  rev ? piece(u, b) : piece(a, u);
  return mw.IsDone() ? mw.Wire() : TopoDS_Wire();
}

// The weights of a natural cubic spline through values at `ts` (one per value) at x: the spline of a 1 at k, 0 elsewhere.
static std::vector<double> natural_spline_weights(const std::vector<double>& ts, double x)
{
  const size_t        m = ts.size();
  std::vector<double> out(m, 0.0);
  size_t              i = 0;
  while (i + 2 < m && x > ts[i + 1])
    ++i;
  for (size_t k = 0; k < m; ++k)
  {
    // Second derivatives M (M0 = M[m-1] = 0): tridiagonal, solved by elimination.
    std::vector<double> a(m, 0.0), b(m, 1.0), c(m, 0.0), r(m, 0.0), M(m, 0.0);
    auto                y = [&](size_t j) { return j == k ? 1.0 : 0.0; };
    for (size_t j = 1; j + 1 < m; ++j)
    {
      const double h0 = ts[j] - ts[j - 1], h1 = ts[j + 1] - ts[j];
      a[j] = h0, b[j] = 2 * (h0 + h1), c[j] = h1;
      r[j] = 6 * ((y(j + 1) - y(j)) / h1 - (y(j) - y(j - 1)) / h0);
    }
    for (size_t j = 1; j < m; ++j)
    {
      const double f = a[j] / b[j - 1];
      b[j] -= f * c[j - 1];
      r[j] -= f * r[j - 1];
    }
    for (size_t j = m; j-- > 0;)
      M[j] = (r[j] - (j + 1 < m ? c[j] * M[j + 1] : 0.0)) / b[j];
    const double h = ts[i + 1] - ts[i], p = ts[i + 1] - x, q = x - ts[i];
    out[k] = M[i] * p * p * p / (6 * h) + M[i + 1] * q * q * q / (6 * h) + (y(i) / h - M[i] * h / 6) * p +
             (y(i + 1) / h - M[i + 1] * h / 6) * q;
  }
  return out;
}

// Wires of matching edges (each started and run alike) mixed point by point with weights: lines stay lines, other
// edges are fitted through their mixed points.
static TopoDS_Wire wires_mixed(const std::vector<TopoDS_Wire>& ws, const std::vector<double>& w)
{
  std::vector<std::vector<TopoDS_Edge>> es(ws.size());
  for (size_t k = 0; k < ws.size(); ++k)
    for (BRepTools_WireExplorer ex(ws[k]); ex.More(); ex.Next())
      es[k].push_back(ex.Current());
  const size_t n = es[0].size();
  for (const auto& e : es)
    if (e.size() != n)
      return TopoDS_Wire();
  auto mix = [&](auto at) {
    gp_XYZ p(0, 0, 0);
    for (size_t k = 0; k < ws.size(); ++k)
      p += w[k] * at(k).XYZ();
    return gp_Pnt(p);
  };
  std::vector<TopoDS_Vertex> vs;
  for (size_t j = 0; j < n; ++j)
    vs.push_back(BRepBuilderAPI_MakeVertex(mix([&](size_t k) { return BRep_Tool::Pnt(TopExp::FirstVertex(es[k][j], true)); })));
  const bool              closed = BRep_Tool::IsClosed(ws[0]);
  BRepBuilderAPI_MakeWire mw;
  for (size_t j = 0; j < n; ++j)
  {
    const TopoDS_Vertex a = vs[j];
    const TopoDS_Vertex b = j + 1 < n ? vs[j + 1]
                            : closed ? vs[0]
                                     : BRepBuilderAPI_MakeVertex(mix([&](size_t k) { return BRep_Tool::Pnt(TopExp::LastVertex(es[k][j], true)); })).Vertex();
    bool lines = true;
    for (size_t k = 0; k < ws.size() && lines; ++k)
      lines = BRepAdaptor_Curve(es[k][j]).GetType() == GeomAbs_Line;
    if (lines)
    {
      mw.Add(BRepBuilderAPI_MakeEdge(a, b).Edge());
      continue;
    }
    const int          m = 64;
    TColgp_Array1OfPnt pts(1, m + 1);
    for (int i = 0; i <= m; ++i)
      pts(i + 1) = i == 0 ? BRep_Tool::Pnt(a) : i == m ? BRep_Tool::Pnt(b) : mix([&](size_t k) {
        BRepAdaptor_Curve c(es[k][j]);
        const double      t = (double)i / m;
        const bool        rev = es[k][j].Orientation() == TopAbs_REVERSED;
        return c.Value(rev ? c.LastParameter() + (c.FirstParameter() - c.LastParameter()) * t : c.FirstParameter() + (c.LastParameter() - c.FirstParameter()) * t);
      });
    GeomAPI_PointsToBSpline fit(pts, 3, 8, GeomAbs_C2, 1e-9);
    if (!fit.IsDone())
      return TopoDS_Wire();
    mw.Add(BRepBuilderAPI_MakeEdge(fit.Curve(), a, b).Edge());
  }
  return mw.IsDone() ? mw.Wire() : TopoDS_Wire();
}

// A loft along a closed path round three or more profiles closes into a ring (live c2-loft-guide-curves-wave-washer's
// Loft 1, live2 q-wave-washer-sections-1119): the path opened at the first profile, run the way the others come; `count`
// sections at even steps round it, one landing on a profile dropped. Each is every profile carried along the path in a
// rotation-minimising frame and mixed by a natural cubic spline through them at their places (the first profile again
// at the end): live's sections to 0.06 mm. The wires: the profiles and sections in path order, the first not repeated.
static bool ring_sections_built(std::vector<TopoDS_Wire>& wires, TopoDS_Wire spine, int count)
{
  const size_t m = wires.size();
  std::vector<double> at;
  for (const auto& w : wires)
    at.push_back(place_on_path(spine, w));
  const double total0 = GCPnts_AbscissaPoint::Length(BRepAdaptor_CompCurve(spine));
  auto rising = [&](double dir) {
    double last = 0;
    for (size_t k = 1; k < m; ++k)
    {
      const double a = std::fmod(dir * (at[k] - at[0]) + 2 * total0, total0);
      if (a <= last + 1e-6 * total0 || a >= total0 * (1 - 1e-6))
        return false;
      last = a;
    }
    return true;
  };
  if (!rising(1.0))
  {
    if (!rising(-1.0))
      return false;
    spine = wire_reversed(spine);
  }
  if (spine.IsNull() || (spine = wire_from_arc(spine, place_on_path(spine, wires[0]))).IsNull())
    return false;
  BRepAdaptor_CompCurve cc(spine);
  const double          total = GCPnts_AbscissaPoint::Length(cc);
  std::vector<double>   ts{0.0};
  for (size_t k = 1; k < m; ++k)
    ts.push_back(place_on_path(spine, wires[k]));
  ts.push_back(total);
  for (size_t k = 1; k < ts.size(); ++k)
    if (ts[k] <= ts[k - 1])
      return false;
  const double        gap = 1e-6 * (1 + total);
  std::vector<double> stations;
  for (int i = 1; i <= count; ++i)
  {
    const double s = total * i / (count + 1);
    if (std::none_of(ts.begin(), ts.end(), [&](double t) { return std::abs(t - s) < gap; }))
      stations.push_back(s);
  }
  // The frame carried along the path by double reflection (Wang et al.), at the profiles, the stations and a fine run.
  std::vector<double> run(ts.begin(), ts.end());
  run.insert(run.end(), stations.begin(), stations.end());
  const int fine = 4000;
  for (int i = 1; i < fine; ++i)
    run.push_back(total * i / fine);
  std::sort(run.begin(), run.end());
  std::vector<gp_Ax3> frames;
  {
    gp_Pnt p0;
    gp_Vec t0;
    std::optional<gp_Vec> r0;
    std::map<double, gp_Ax3> got;
    double                   u = cc.FirstParameter(), was = 0;
    for (double s : run)
    {
      // (Step by step: from the start each time the length integrals ran over the whole path 4000 times.)
      if (s > was)
      {
        GCPnts_AbscissaPoint ap(cc, s - was, u, u);
        if (!ap.IsDone())
          return false;
        u = ap.Parameter(), was = s;
      }
      gp_Pnt p;
      gp_Vec t;
      cc.D1(u, p, t);
      if (t.Magnitude() < 1e-15)
        return false;
      t.Normalize();
      gp_Vec r;
      if (!r0)
      {
        r = std::abs(t.Z()) < 0.9 ? t.Crossed(gp_Vec(0, 0, 1)) : t.Crossed(gp_Vec(1, 0, 0));
        r.Normalize();
      }
      else
      {
        const gp_Vec v1(p0, p);
        const double c1 = v1.SquareMagnitude();
        if (c1 < 1e-30)
          r = *r0;
        else
        {
          const gp_Vec rl = *r0 - v1 * (2 * v1.Dot(*r0) / c1), tl = t0 - v1 * (2 * v1.Dot(t0) / c1);
          const gp_Vec v2 = t - tl;
          const double c2 = v2.SquareMagnitude();
          r = c2 < 1e-30 ? rl : rl - v2 * (2 * v2.Dot(rl) / c2);
        }
        r -= t * t.Dot(r);
        if (r.Magnitude() < 1e-12)
          return false;
        r.Normalize();
      }
      got.emplace(s, gp_Ax3(p, gp_Dir(t), gp_Dir(r)));
      p0 = p, t0 = t, r0 = r;
    }
    auto frame = [&](double s) { return got.lower_bound(s - 1e-15)->second; };
    for (double s : ts)
      frames.push_back(frame(s));
    for (double s : stations)
      frames.push_back(frame(s));
  }
  // The profiles in their own frames, each started like the first and run the same way.
  std::vector<TopoDS_Wire> local;
  for (size_t k = 0; k <= m; ++k)
  {
    gp_Trsf to;
    to.SetTransformation(frames[k]);
    local.push_back(TopoDS::Wire(BRepBuilderAPI_Transform(wires[k % m], to, true).Shape()));
  }
  auto normal_of = [](const TopoDS_Wire& w) {
    BRepAdaptor_CompCurve c(w);
    gp_Vec                nrm;
    const int             n = 64;
    for (int k = 0; k < n; ++k)
      nrm += gp_Vec(c.Value(c.FirstParameter() + (c.LastParameter() - c.FirstParameter()) * k / n).XYZ())
               .Crossed(gp_Vec(c.Value(c.FirstParameter() + (c.LastParameter() - c.FirstParameter()) * (k + 1) / n).XYZ()));
    return nrm;
  };
  // (The profiles themselves keep their edges, only turned and started alike: their history stays.)
  const gp_Vec n0    = normal_of(local[0]);
  const gp_Pnt start = BRep_Tool::Pnt(BRepTools_WireExplorer(local[0]).CurrentVertex());
  std::vector<std::pair<double, TopoDS_Wire>> out{{0.0, wires[0]}};
  for (size_t k = 1; k <= m; ++k)
  {
    const bool rev = normal_of(local[k]).Dot(n0) < 0;
    if (rev)
      local[k] = TopoDS::Wire(local[k].Reversed());
    local[k] = rotate_wire_start(local[k], start);
    if (k == m)
      continue;
    gp_Trsf to;
    to.SetTransformation(frames[k]);
    const gp_Pnt first = BRep_Tool::Pnt(BRepTools_WireExplorer(local[k]).CurrentVertex()).Transformed(to.Inverted());
    out.emplace_back(ts[k], rotate_wire_start(rev ? TopoDS::Wire(wires[k].Reversed()) : wires[k], first));
  }
  auto back = [&](const TopoDS_Wire& w, const gp_Ax3& f) {
    gp_Trsf to;
    to.SetTransformation(f);
    return TopoDS::Wire(BRepBuilderAPI_Transform(w, to.Inverted(), true).Shape());
  };
  for (size_t i = 0; i < stations.size(); ++i)
  {
    const TopoDS_Wire w = wires_mixed(local, natural_spline_weights(ts, stations[i]));
    if (w.IsNull())
      return false;
    out.emplace_back(stations[i], back(w, frames[m + 1 + i]));
  }
  std::sort(out.begin(), out.end(), [](const auto& a, const auto& b) { return a.first < b.first; });
  wires.clear();
  for (const auto& o : out)
    wires.push_back(o.second);
  return true;
}

static int edge_count(const TopoDS_Wire& w);
// A closed section's edges joined into one B-spline edge (null where they don't join): a plane across a pipe carried
// round single-edge profiles cuts its seam too (c2-surf-workshop-pipe's Loft 2: two edges against the circles' one).
static TopoDS_Wire one_edge_wire(const TopoDS_Wire& w)
{
  std::vector<occ::handle<Geom_BSplineCurve>> cs;
  for (BRepTools_WireExplorer ex(w); ex.More(); ex.Next())
  {
    double                  a, b;
    occ::handle<Geom_Curve> c = BRep_Tool::Curve(ex.Current(), a, b);
    if (c.IsNull())
      return TopoDS_Wire();
    const occ::handle<Geom_TrimmedCurve> trimmed = new Geom_TrimmedCurve(c, a, b);
    occ::handle<Geom_BSplineCurve>       bs = GeomConvert::CurveToBSplineCurve(trimmed);
    if (bs.IsNull())
      return TopoDS_Wire();
    if (ex.Current().Orientation() == TopAbs_REVERSED)
      bs->Reverse();
    cs.push_back(bs);
  }
  if (cs.empty())
    return TopoDS_Wire();
  GeomConvert_CompCurveToBSplineCurve join(cs[0]);
  for (size_t i = 1; i < cs.size(); ++i)
    if (!join.Add(cs[i], 1e-6))
      return TopoDS_Wire();
  BRepBuilderAPI_MakeEdge e(join.BSplineCurve());
  if (!e.IsDone())
    return TopoDS_Wire();
  BRepBuilderAPI_MakeWire one(e.Edge());
  return one.IsDone() && BRep_Tool::IsClosed(one.Wire()) ? one.Wire() : TopoDS_Wire();
}

static bool path_sections_built(std::vector<TopoDS_Wire>& wires, const TopoDS_Wire& spine, int count, bool& against)
{
  against = false;
  if (wires.size() < 2 || count < 1)
    return false;
  if (wires.size() > 2 && BRep_Tool::IsClosed(spine))
    return ring_sections_built(wires, spine, count);
  BRepOffsetAPI_MakePipeShell ps(spine);
  for (const auto& w : wires)
    ps.Add(w, false, false);
  ps.Build();
  if (!ps.IsDone())
    return false;
  const TopoDS_Shape    carried = ps.Shape();
  BRepAdaptor_CompCurve cc(spine);
  const double          total = GCPnts_AbscissaPoint::Length(cc);
  auto place = [&](const TopoDS_Wire& w) { return place_on_path(spine, w); };
  const double s0 = place(wires.front()), s1 = place(wires.back());
  if (std::abs(s1 - s0) < 1e-9 * (1 + total))
    return false;
  against = s1 < s0;
  // Profiles in between (c2-loft-guide-curves-wave-washer): at their places on the path, among the cut sections, in
  // the path's order from the first profile to the last.
  std::vector<std::pair<double, TopoDS_Wire>> middle;
  double last = s0;
  for (size_t k = 1; k + 1 < wires.size(); ++k)
  {
    const double sk = place(wires[k]);
    if ((sk - last) * (s1 - s0) <= 0 || (s1 - sk) * (s1 - s0) <= 0)
      return false;
    middle.emplace_back(sk, wires[k]);
    last = sk;
  }
  size_t next = 0;
  std::vector<TopoDS_Wire> out{wires.front()};
  // Each section runs like the one before and starts where it does.
  auto normal_of = [](const TopoDS_Wire& w) {
    BRepAdaptor_CompCurve c(w);
    gp_Vec                nrm;
    const int             m = 64;
    for (int k = 0; k < m; ++k)
    {
      const gp_Pnt a = c.Value(c.FirstParameter() + (c.LastParameter() - c.FirstParameter()) * k / m);
      const gp_Pnt b = c.Value(c.FirstParameter() + (c.LastParameter() - c.FirstParameter()) * (k + 1) / m);
      nrm += gp_Vec(a.XYZ()).Crossed(gp_Vec(b.XYZ()));
    }
    return nrm;
  };
  auto align = [&](TopoDS_Wire w) {
    const TopoDS_Wire& prev = out.back();
    if (normal_of(w).Dot(normal_of(prev)) < 0)
      w = TopoDS::Wire(w.Reversed());
    BRepTools_WireExplorer first(prev);
    return rotate_wire_start(w, BRep_Tool::Pnt(first.CurrentVertex()));
  };
  const double gap = 1e-6 * (1 + total);
  // Each section's loop (the one nearest its path point), cut in parallel: the pipe shared, left as it is.
  std::vector<TopoDS_Wire>       cut((size_t)count + 1);
  const std::atomic<bool>*       flag = thread_cancel_flag();
  OSD_Parallel::For(1, count + 1, [&](int i) {
    if (flag != nullptr && flag->load(std::memory_order_relaxed))
      return;
    try
    {
      const double         s = s0 + (s1 - s0) * i / (count + 1);
      // (Its own adaptor: a composite curve's keeps the edge it last evaluated, not to be shared between threads.)
      BRepAdaptor_CompCurve own(spine);
      GCPnts_AbscissaPoint ap(own, s, own.FirstParameter());
      if (!ap.IsDone())
        return;
      gp_Pnt P;
      gp_Vec T;
      own.D1(ap.Parameter(), P, T);
      if (T.Magnitude() < 1e-12)
        return;
      BRepAlgoAPI_Section sec(carried, gp_Pln(P, gp_Dir(T)), false);
      sec.Approximation(true);
      sec.SetNonDestructive(true);
      sec.Build();
      if (!sec.IsDone())
        return;
      occ::handle<TopTools_HSequenceOfShape> edges = new TopTools_HSequenceOfShape;
      for (TopExp_Explorer ex(sec.Shape(), TopAbs_EDGE); ex.More(); ex.Next())
        edges->Append(ex.Current());
      occ::handle<TopTools_HSequenceOfShape> found;
      ShapeAnalysis_FreeBounds::ConnectEdgesToWires(edges, 1e-6, false, found);
      if (found.IsNull() || found->Length() == 0)
        return;
      double bd = 1e300;
      for (int k = 1; k <= found->Length(); ++k)
      {
        BRepExtrema_DistShapeShape d(BRepBuilderAPI_MakeVertex(P).Vertex(), found->Value(k));
        if (d.IsDone() && d.Value() < bd)
          bd = d.Value(), cut[(size_t)i] = TopoDS::Wire(found->Value(k));
      }
    }
    catch (const Standard_Failure&)
    {
      cut[(size_t)i] = TopoDS_Wire();
    }
  });
  if (flag != nullptr && flag->load(std::memory_order_relaxed))
    fail_op("cancelled");
  // Profiles far from square to a path that runs from one to the other (c2-loft-paths-guides' Loft 4: two slots along
  // an arc from one's tip to the other's): a plane square to the path cuts a carried profile apart; then the profiles
  // as carried at even steps.
  const auto touches = [&](const TopoDS_Vertex& v, const TopoDS_Wire& w) {
    BRepExtrema_DistShapeShape d(v, w);
    return d.IsDone() && d.Value() < gap;
  };
  TopoDS_Vertex e0, e1;
  TopExp::Vertices(spine, e0, e1);
  const int  edges = edge_count(wires.front());
  if (edges == 1 && !legacy_loft_path_seams())
    for (int i = 1; i <= count; ++i)
      if (!cut[(size_t)i].IsNull() && edge_count(cut[(size_t)i]) > 1)
      {
        const TopoDS_Wire one = one_edge_wire(cut[(size_t)i]);
        if (!one.IsNull())
          cut[(size_t)i] = one;
      }
  const bool apart = middle.empty() && std::any_of(cut.begin() + 1, cut.end(), [&](const TopoDS_Wire& w) { return w.IsNull() || edge_count(w) != edges; });
  if (apart && !e0.IsNull() && !e1.IsNull() &&
      ((touches(e0, wires.front()) && touches(e1, wires.back())) || (touches(e1, wires.front()) && touches(e0, wires.back()))))
  {
    NCollection_List<TopoDS_Shape> carried_at;
    ps.Simulate(count + 2, carried_at);
    std::vector<TopoDS_Wire> sw;
    for (const TopoDS_Shape& x : carried_at)
      if (x.ShapeType() == TopAbs_WIRE)
        sw.push_back(TopoDS::Wire(x));
    if ((int)sw.size() != count + 2)
      return false;
    if (touches(e1, wires.front()))
      std::reverse(sw.begin(), sw.end());
    for (int i = 1; i <= count; ++i)
      cut[(size_t)i] = sw[(size_t)i];
  }
  for (int i = 1; i <= count; ++i)
  {
    const double s = s0 + (s1 - s0) * i / (count + 1);
    while (next < middle.size() && (s - middle[next].first) * (s1 - s0) >= -gap)
    {
      const bool at = std::abs(s - middle[next].first) < gap;
      out.push_back(align(middle[next++].second));
      if (at)
        break;
    }
    if (!out.empty() && next > 0 && std::abs(s - middle[next - 1].first) < gap)
      continue;
    if (cut[(size_t)i].IsNull())
      return false;
    out.push_back(align(cut[(size_t)i]));
  }
  while (next < middle.size())
    out.push_back(align(middle[next++].second));
  // The end profile too (same edges, so its history is untouched).
  out.push_back(align(wires.back()));
  wires = out;
  return true;
}

// path_sections_built, remembered for the last call on this thread (loft_impl builds again without its smooth ends
// when they fail: the same sections, c2-loft-paths-guides' Loft 3 cut twice).
static bool path_sections(std::vector<TopoDS_Wire>& wires, const TopoDS_Wire& spine, int count, bool& against)
{
  struct Last
  {
    TopoDS_Shape              spine;
    std::vector<TopoDS_Wire>  in, out;
    int                       count = 0;
    bool                      ok    = false, against = false, legacy = false;
  };
  thread_local Last last;
  const bool        legacy = legacy_loft_path_seams();
  const bool same = last.count == count && last.legacy == legacy && last.spine.IsEqual(spine) && last.in.size() == wires.size() &&
                    std::equal(wires.begin(), wires.end(), last.in.begin(), [](const TopoDS_Wire& a, const TopoDS_Wire& b) { return a.IsEqual(b); });
  if (!same)
  {
    // (Kept only once built: a cancelled build throws.)
    std::vector<TopoDS_Wire> out = wires;
    bool                     ag  = false;
    const bool               ok  = path_sections_built(out, spine, count, ag);
    last                         = Last{spine, wires, out, count, ok, ag, legacy};
  }
  if (last.ok)
    wires = last.out;
  against = last.ok && last.against;
  return last.ok;
}

// Side faces that meet tangentially in every section made one face (live 1782 / 1784: a loft through three or more
// sections, or sections of different topology, has one B-spline side face where its sections are smooth; their
// edges stay split per segment). A chain of faces (in u order, each starting where the one before ends) becomes one
// surface: degrees raised to the highest, v knots made common, rational if one is, each face's u span scaled so the
// derivatives across a joint match, the joint knots then removed where the surface stays the same. The section edges
// keep their curves; the side edges between merged faces go, a closed chain keeps one as its seam. `hist`: each
// merged face Modified to the new one, the inner side edges removed. False: nothing merged (or it didn't work out).
static bool merge_tangent_sides(const TopoDS_Shape& loft, TopoDS_Shape& result, HHist& hist, bool inner_sections)
{
  Bnd_Box box;
  BRepBndLib::Add(loft, box);
  if (box.IsVoid())
    return false;
  const double size = std::sqrt(box.SquareExtent()), tol = 1e-7 * size;
  ShapeIMap    faces;
  TopExp::MapShapes(loft, TopAbs_FACE, faces);
  ShapeAncMap ef;
  TopExp::MapShapesAndUniqueAncestors(loft, TopAbs_EDGE, TopAbs_FACE, ef);
  struct Side
  {
    TopoDS_Face                      f;
    occ::handle<Geom_BSplineSurface> s;
    double                           u0, u1, v0, v1;
  };
  std::vector<Side> sides(faces.Extent() + 1);
  for (int i = 1; i <= faces.Extent(); ++i)
  {
    const TopoDS_Face f = TopoDS::Face(faces(i));
    TopLoc_Location   loc;
    auto              bs = occ::down_cast<Geom_BSplineSurface>(BRep_Tool::Surface(f, loc));
    if (bs.IsNull() || !loc.IsIdentity() || bs->IsUPeriodic() || bs->IsVPeriodic())
      continue;
    Side& sd = sides[(size_t)i];
    sd.f     = f;
    sd.s     = bs;
    BRepTools::UVBounds(f, sd.u0, sd.u1, sd.v0, sd.v1);
  }
  // Joints: a side edge (u = const on both faces) where face a ends (u1) and face b starts (u0), the faces' normals
  // the same at both its ends (the sections' joints).
  std::vector<int>         next(faces.Extent() + 1, 0), prev(faces.Extent() + 1, 0);
  std::vector<TopoDS_Edge> joint(faces.Extent() + 1); // joint[a]: the edge between a and next[a]
  for (int k = 1; k <= ef.Extent(); ++k)
  {
    const TopoDS_Edge e = TopoDS::Edge(ef.FindKey(k));
    const ShapeList&  fl = ef(k);
    if (fl.Extent() != 2 || BRep_Tool::Degenerated(e))
      continue;
    int a = faces.FindIndex(fl.First()), b = faces.FindIndex(fl.Last());
    if (a == b || sides[(size_t)a].s.IsNull() || sides[(size_t)b].s.IsNull() || sides[(size_t)a].f.Orientation() != sides[(size_t)b].f.Orientation())
      continue;
    auto u_on = [&](int i, double& u) {
      double                          f0, f1;
      const occ::handle<Geom2d_Curve> pc = BRep_Tool::CurveOnSurface(e, sides[(size_t)i].f, f0, f1);
      if (pc.IsNull() || BRep_Tool::IsClosed(e, sides[(size_t)i].f))
        return false;
      const gp_Pnt2d p = pc->Value(f0), q = pc->Value(f1);
      u = p.X();
      return std::abs(p.X() - q.X()) < 1e-9 * (sides[(size_t)i].u1 - sides[(size_t)i].u0);
    };
    double ua, ub;
    if (!u_on(a, ua) || !u_on(b, ub))
      continue;
    const Side &A0 = sides[(size_t)a], &B0 = sides[(size_t)b];
    const double ea = 1e-9 * (A0.u1 - A0.u0), eb = 1e-9 * (B0.u1 - B0.u0);
    if (std::abs(ua - A0.u0) < ea && std::abs(ub - B0.u1) < eb)
      std::swap(a, b), std::swap(ua, ub);
    const Side &A = sides[(size_t)a], &B = sides[(size_t)b];
    if (!(std::abs(ua - A.u1) < 1e-9 * (A.u1 - A.u0) && std::abs(ub - B.u0) < 1e-9 * (B.u1 - B.u0)))
      continue;
    if (std::abs(A.v0 - B.v0) > 1e-12 || std::abs(A.v1 - B.v1) > 1e-12)
      continue;
    // At the inner sections too, the v knots between without a path (along one they are the fit's): live
    // c2-surf-intro-simple's Loft 1, a circle -> rectangle -> ellipse, keeps a face per segment, creased at the corners.
    std::vector<double> at = {A.v0, A.v1};
    for (int k = 1; inner_sections && k <= A.s->NbVKnots(); ++k)
      if (const double v = A.s->VKnot(k); v > A.v0 + 1e-9 * (A.v1 - A.v0) && v < A.v1 - 1e-9 * (A.v1 - A.v0))
        at.push_back(v);
    // The sections smooth there too (their tangents along u the same): live's c2-cov2-transform...draft-loft Part 43, a
    // square Tangent to profile to a circle, has the same normals either side of each corner at the square but keeps a
    // side per edge (6/12/8).
    bool smooth = true;
    for (size_t i = 0; i < at.size(); ++i)
    {
      GeomLProp_SLProps pa(A.s, A.u1, at[i], 1, 1e-12), pb(B.s, B.u0, at[i], 1, 1e-12);
      smooth = smooth && pa.IsNormalDefined() && pb.IsNormalDefined() && pa.Normal().Angle(pb.Normal()) < 1e-6;
      const gp_Vec ta = pa.D1U(), tb = pb.D1U();
      smooth = smooth && (i >= 2 || (ta.Magnitude() > 1e-12 && tb.Magnitude() > 1e-12 && ta.Angle(tb) < 1e-6));
    }
    if (!smooth || next[(size_t)a] != 0 || prev[(size_t)b] != 0)
      continue;
    next[(size_t)a]  = b;
    prev[(size_t)b]  = a;
    joint[(size_t)a] = e;
  }
  BRepTools_ReShape rs;
  hist        = new BRepTools_History();
  bool merged = false;
  std::vector<char> done(faces.Extent() + 1, 0);
  for (int start = 1; start <= faces.Extent(); ++start)
  {
    if (done[(size_t)start] || next[(size_t)start] == 0)
      continue;
    // The chain's first face: one with no face before it, or (a closed chain) this one.
    int first = start;
    while (prev[(size_t)first] != 0 && prev[(size_t)first] != start)
      first = prev[(size_t)first];
    std::vector<int> chain;
    for (int i = first; i != 0 && !done[(size_t)i]; i = next[(size_t)i])
    {
      chain.push_back(i);
      done[(size_t)i] = 1;
    }
    const bool closed = next[(size_t)chain.back()] == chain.front();
    if (chain.size() < 2)
      continue;
    // Common degrees, v knots and weights.
    int udeg = 0, vdeg = 0;
    bool rational = false;
    std::vector<occ::handle<Geom_BSplineSurface>> S;
    for (int i : chain)
    {
      const Side& sd = sides[(size_t)i];
      auto        c  = occ::down_cast<Geom_BSplineSurface>(sd.s->Copy());
      double      a0, a1, b0, b1;
      c->Bounds(a0, a1, b0, b1);
      if (std::abs(a0 - sd.u0) > 1e-12 || std::abs(a1 - sd.u1) > 1e-12 || std::abs(b0 - sd.v0) > 1e-12 || std::abs(b1 - sd.v1) > 1e-12)
        c->Segment(sd.u0, sd.u1, sd.v0, sd.v1);
      udeg     = std::max(udeg, c->UDegree());
      vdeg     = std::max(vdeg, c->VDegree());
      rational = rational || c->IsURational() || c->IsVRational();
      S.push_back(c);
    }
    for (auto& c : S)
      c->IncreaseDegree(udeg, vdeg);
    for (auto& c : S)
      for (auto& d : S)
        d->InsertVKnots(c->VKnots(), c->VMultiplicities(), 1e-12, false);
    const int nv = S[0]->NbVPoles();
    for (const auto& c : S)
      if (c->NbVPoles() != nv)
        return false;
    // Spans: each face's scaled so the u derivatives across a joint match (at the middle of v).
    const double vm = 0.5 * (sides[(size_t)chain[0]].v0 + sides[(size_t)chain[0]].v1);
    std::vector<double> lo(S.size()), len(S.size());
    lo[0]  = 0;
    len[0] = sides[(size_t)chain[0]].u1 - sides[(size_t)chain[0]].u0;
    for (size_t k = 1; k < S.size(); ++k)
    {
      const Side &P = sides[(size_t)chain[k - 1]], &Q = sides[(size_t)chain[k]];
      gp_Pnt      p;
      gp_Vec      du_p, dv_p, du_q, dv_q;
      S[k - 1]->D1(P.u1, vm, p, du_p, dv_p);
      S[k]->D1(Q.u0, vm, p, du_q, dv_q);
      const double dp = du_p.Magnitude() * (P.u1 - P.u0) / len[k - 1], dq = du_q.Magnitude() * (Q.u1 - Q.u0);
      if (!(dp > 1e-300) || !(dq > 1e-300))
        return false;
      lo[k]  = lo[k - 1] + len[k - 1];
      len[k] = dq / dp;
    }
    // Concatenated poles, weights and u knots.
    std::vector<std::vector<gp_Pnt>> cols;
    std::vector<std::vector<double>> wts;
    std::vector<double>              uk;
    std::vector<int>                 um;
    for (size_t k = 0; k < S.size(); ++k)
    {
      const auto&  c  = S[k];
      const Side&  sd = sides[(size_t)chain[k]];
      const double sc = len[k] / (sd.u1 - sd.u0);
      for (int j = (k == 0 ? 1 : 2); j <= c->NbUPoles(); ++j)
      {
        std::vector<gp_Pnt> col;
        std::vector<double> w;
        for (int l = 1; l <= nv; ++l)
        {
          col.push_back(c->Pole(j, l));
          w.push_back(c->Weight(j, l));
        }
        if (k > 0 && j == 2)
        {
          // (The joint column, shared: the same poles and weights on both sides.)
          const auto& last = cols.back();
          for (int l = 0; l < nv; ++l)
            if (last[(size_t)l].Distance(c->Pole(1, l + 1)) > tol || std::abs(wts.back()[(size_t)l] - c->Weight(1, l + 1)) > 1e-12)
              return false;
        }
        cols.push_back(col);
        wts.push_back(w);
      }
      for (int j = (k == 0 ? 1 : 2); j <= c->NbUKnots(); ++j)
      {
        uk.push_back(lo[k] + (c->UKnot(j) - sd.u0) * sc);
        um.push_back(j == c->NbUKnots() ? (k + 1 == S.size() ? udeg + 1 : udeg) : c->UMultiplicity(j));
      }
    }
    NCollection_Array2<gp_Pnt> poles(1, (int)cols.size(), 1, nv);
    NCollection_Array2<double> weights(1, (int)cols.size(), 1, nv);
    for (size_t j = 0; j < cols.size(); ++j)
      for (int l = 0; l < nv; ++l)
      {
        poles((int)j + 1, l + 1)   = cols[j][(size_t)l];
        weights((int)j + 1, l + 1) = wts[j][(size_t)l];
      }
    NCollection_Array1<double> UK(1, (int)uk.size()), VK(1, S[0]->NbVKnots());
    NCollection_Array1<int>    UM(1, (int)um.size()), VM(1, S[0]->NbVKnots());
    for (size_t j = 0; j < uk.size(); ++j)
      UK((int)j + 1) = uk[j], UM((int)j + 1) = um[j];
    for (int j = 1; j <= S[0]->NbVKnots(); ++j)
      VK(j) = S[0]->VKnot(j), VM(j) = S[0]->VMultiplicity(j);
    int sum = 0;
    for (int m : um)
      sum += m;
    if (sum - udeg - 1 != (int)cols.size())
      return false;
    occ::handle<Geom_BSplineSurface> ms;
    try
    {
      ms = rational ? new Geom_BSplineSurface(poles, weights, UK, VK, UM, VM, udeg, vdeg)
                    : new Geom_BSplineSurface(poles, UK, VK, UM, VM, udeg, vdeg);
    }
    catch (const Standard_Failure&)
    {
      return false;
    }
    // Smooth at the joints where the surface allows it.
    for (size_t k = 1; k < S.size(); ++k)
      for (int j = 1; j <= ms->NbUKnots(); ++j)
        if (std::abs(ms->UKnot(j) - lo[k]) < 1e-12 * (lo.back() + len.back()))
        {
          ms->RemoveUKnot(j, udeg - 1, tol);
          break;
        }
    // The new face: the section edges and the chain's end side edges (a closed chain's seam on both sides).
    auto mapped = [&](size_t k, const TopoDS_Edge& e) -> occ::handle<Geom2d_Curve> {
      const Side&                     sd = sides[(size_t)chain[k]];
      double                          f0, f1;
      const occ::handle<Geom2d_Curve> pc = BRep_Tool::CurveOnSurface(e, sd.f, f0, f1);
      if (pc.IsNull())
        return nullptr;
      occ::handle<Geom2d_BSplineCurve> b = Geom2dConvert::CurveToBSplineCurve(new Geom2d_TrimmedCurve(pc, f0, f1));
      const double                     sc = len[k] / (sd.u1 - sd.u0);
      for (int j = 1; j <= b->NbPoles(); ++j)
      {
        const gp_Pnt2d q = b->Pole(j);
        b->SetPole(j, gp_Pnt2d(lo[k] + (q.X() - sd.u0) * sc, q.Y()));
      }
      return b;
    };
    const double vlo = sides[(size_t)chain[0]].v0, vhi = sides[(size_t)chain[0]].v1;
    std::vector<std::pair<TopoDS_Edge, occ::handle<Geom2d_Curve>>> low, high;
    TopoDS_Edge                                                    s_start, s_end;
    occ::handle<Geom2d_Curve>                                      c_start, c_end;
    ShapeIMap                                                      inner;
    for (size_t k = 0; k + 1 < chain.size(); ++k)
      inner.Add(joint[(size_t)chain[k]]);
    for (size_t k = 0; k < chain.size(); ++k)
    {
      const TopoDS_Face fwd = TopoDS::Face(sides[(size_t)chain[k]].f.Oriented(TopAbs_FORWARD));
      for (TopExp_Explorer x(fwd, TopAbs_EDGE); x.More(); x.Next())
      {
        const TopoDS_Edge e = TopoDS::Edge(x.Current());
        if (inner.Contains(e))
          continue;
        const occ::handle<Geom2d_Curve> c = mapped(k, e);
        if (c.IsNull())
          return false;
        const gp_Pnt2d m = c->Value(0.5 * (c->FirstParameter() + c->LastParameter()));
        if (std::abs(m.Y() - vlo) < 1e-9)
          low.emplace_back(e, c);
        else if (std::abs(m.Y() - vhi) < 1e-9)
          high.emplace_back(e, c);
        else if (k == 0 && std::abs(m.X() - lo[0]) < 1e-9 * len[0])
          s_start = e, c_start = c;
        else if (k + 1 == chain.size() && std::abs(m.X() - (lo[k] + len[k])) < 1e-9 * len[k])
          s_end = e, c_end = c;
        else
          return false;
      }
    }
    if (s_start.IsNull() || s_end.IsNull() || (closed != s_start.IsSame(s_end)))
      return false;
    auto umid = [](const occ::handle<Geom2d_Curve>& c) { return c->Value(0.5 * (c->FirstParameter() + c->LastParameter())).X(); };
    std::sort(low.begin(), low.end(), [&](const auto& x, const auto& y) { return umid(x.second) < umid(y.second); });
    std::sort(high.begin(), high.end(), [&](const auto& x, const auto& y) { return umid(x.second) > umid(y.second); });
    BRep_Builder bld;
    TopoDS_Face  nf;
    bld.MakeFace(nf, ms, tol);
    TopoDS_Wire w;
    bld.MakeWire(w);
    for (const auto& [e, c] : low)
    {
      bld.UpdateEdge(TopoDS::Edge(e.Oriented(TopAbs_FORWARD)), c, nf, BRep_Tool::Tolerance(e));
      bld.Add(w, e);
    }
    if (closed)
    {
      // The seam: FORWARD's curve at the end side if the last face uses it FORWARD there.
      const bool fwd_end = s_end.Orientation() == TopAbs_FORWARD;
      bld.UpdateEdge(TopoDS::Edge(s_end.Oriented(TopAbs_FORWARD)), fwd_end ? c_end : c_start, fwd_end ? c_start : c_end, nf, BRep_Tool::Tolerance(s_end));
    }
    else
    {
      bld.UpdateEdge(TopoDS::Edge(s_end.Oriented(TopAbs_FORWARD)), c_end, nf, BRep_Tool::Tolerance(s_end));
      bld.UpdateEdge(TopoDS::Edge(s_start.Oriented(TopAbs_FORWARD)), c_start, nf, BRep_Tool::Tolerance(s_start));
    }
    bld.Add(w, s_end);
    for (const auto& [e, c] : high)
    {
      bld.UpdateEdge(TopoDS::Edge(e.Oriented(TopAbs_FORWARD)), c, nf, BRep_Tool::Tolerance(e));
      bld.Add(w, e);
    }
    bld.Add(w, s_start);
    w.Closed(true);
    bld.Add(nf, w);
    const TopoDS_Face placed = TopoDS::Face(nf.Oriented(sides[(size_t)chain[0]].f.Orientation()));
    for (size_t k = 0; k < chain.size(); ++k)
    {
      const TopoDS_Face& f = sides[(size_t)chain[k]].f;
      if (k == 0)
        rs.Replace(f, placed);
      else
        rs.Remove(f);
      hist->AddModified(f, placed);
    }
    for (int i = 1; i <= inner.Extent(); ++i)
      hist->Remove(inner(i));
    merged = true;
  }
  if (!merged)
    return false;
  TopoDS_Shape r = rs.Apply(loft);
  BRepLib::SameParameter(r, tol, true);
  BRepLib::UpdateTolerances(r, false);
  if (!BRepCheck_Analyzer(r).IsValid())
  {
    if (std::getenv("NOSHAPE_LOFT_DEBUG"))
      std::fprintf(stderr, "loft: the merged side faces are invalid\n");
    return false;
  }
  result = r;
  return true;
}

// Loft faces lying in a plane made planes (live 1784: two rounded rectangles lofted, each pair of straight segments a
// PLANE face; ours were the ruled surface's B-spline). `hist`: each such face Modified to its plane face.
bool planar_sides(const TopoDS_Shape& loft, TopoDS_Shape& result, HHist& hist)
{
  Bnd_Box box;
  BRepBndLib::Add(loft, box);
  if (box.IsVoid())
    return false;
  const double      tol = 1e-7 * std::sqrt(box.SquareExtent());
  BRepTools_ReShape rs;
  bool              any = false;
  hist                  = new BRepTools_History();
  for (TopExp_Explorer x(loft, TopAbs_FACE); x.More(); x.Next())
  {
    const TopoDS_Face f = TopoDS::Face(x.Current());
    if (BRepAdaptor_Surface(f).GetType() == GeomAbs_Plane)
      continue;
    BRepLib_FindSurface fs(f, tol, true, false);
    if (!fs.Found() || fs.ToleranceReached() > tol)
      continue;
    occ::handle<Geom_Plane> pl = occ::down_cast<Geom_Plane>(fs.Surface());
    if (pl.IsNull() || !fs.Location().IsIdentity())
      continue;
    // The plane's normal the face's own (its natural normal, before the face's orientation).
    BRepAdaptor_Surface sa(TopoDS::Face(f.Oriented(TopAbs_FORWARD)));
    gp_Pnt              p;
    gp_Vec              du, dv;
    sa.D1(0.5 * (sa.FirstUParameter() + sa.LastUParameter()), 0.5 * (sa.FirstVParameter() + sa.LastVParameter()), p, du, dv);
    gp_Pln pln = pl->Pln();
    if (gp_Vec(pln.Axis().Direction()).Dot(du.Crossed(dv)) < 0)
      pln.SetAxis(pln.Axis().Reversed());
    BRep_Builder bld;
    TopoDS_Face  nf;
    bld.MakeFace(nf, new Geom_Plane(pln), BRep_Tool::Tolerance(f));
    for (TopoDS_Iterator w(TopoDS::Face(f.Oriented(TopAbs_FORWARD)), false); w.More(); w.Next())
      bld.Add(nf, w.Value());
    const TopoDS_Face placed = TopoDS::Face(nf.Oriented(f.Orientation()));
    rs.Replace(f, placed);
    hist->AddModified(f, placed);
    any = true;
  }
  if (!any)
    return false;
  TopoDS_Shape r = rs.Apply(loft);
  BRepLib::SameParameter(r, tol, true);
  if (!BRepCheck_Analyzer(r).IsValid())
    return false;
  result = r;
  return true;
}

// A ring's planar faces closed across a seam (both its sides in the face's one wire): each loop a wire of its own, as
// Parasolid's (c2-opt-loft-periodic-trim-thin's Loft 1: an annulus top and bottom, 4 faces, 4 edges, no vertices).
static bool planar_seams_out(const TopoDS_Shape& loft, TopoDS_Shape& result, HHist& hist)
{
  BRepTools_ReShape rs;
  bool              any = false;
  hist                  = new BRepTools_History();
  for (TopExp_Explorer x(loft, TopAbs_FACE); x.More(); x.Next())
  {
    const TopoDS_Face f = TopoDS::Face(x.Current());
    if (BRepAdaptor_Surface(f).GetType() != GeomAbs_Plane)
      continue;
    const TopoDS_Face           fwd = TopoDS::Face(f.Oriented(TopAbs_FORWARD));
    std::vector<TopoDS_Edge>    edges;
    ShapeIMap                   seen, twice;
    for (TopExp_Explorer e(fwd, TopAbs_EDGE); e.More(); e.Next())
    {
      edges.push_back(TopoDS::Edge(e.Current()));
      if (seen.Contains(e.Current()))
        twice.Add(e.Current());
      seen.Add(e.Current());
    }
    if (twice.IsEmpty())
      continue;
    BRep_Builder bld;
    TopoDS_Face  nf;
    TopLoc_Location loc;
    bld.MakeFace(nf, BRep_Tool::Surface(fwd, loc), loc, BRep_Tool::Tolerance(f));
    bool loops = true;
    for (const TopoDS_Edge& e : edges)
    {
      if (twice.Contains(e))
        continue;
      TopoDS_Vertex a, b;
      TopExp::Vertices(e, a, b);
      loops = loops && a.IsSame(b);
      TopoDS_Wire w;
      bld.MakeWire(w);
      bld.Add(w, e);
      w.Closed(true);
      bld.Add(nf, w);
    }
    if (!loops)
      continue;
    const TopoDS_Face placed = TopoDS::Face(nf.Oriented(f.Orientation()));
    rs.Replace(f, placed);
    hist->AddModified(f, placed);
    any = true;
  }
  if (!any)
    return false;
  TopoDS_Shape r = rs.Apply(loft);
  if (!BRepCheck_Analyzer(r).IsValid())
    return false;
  result = r;
  return true;
}

// The loft's edges that are pieces of its sections (its ends' rims) on the sections' own curves (lines, circles, the
// sketch's splines), as Parasolid keeps them; ThruSections leaves its own B-spline copies (c2-impeller-loft's ten
// edges all splines, live's 4 circles, 3 lines, 3 splines). Each edge whose ends and middle are a piece's takes its
// curve, its curves on its faces fitted to it again. On a copy first: the shape changed only if that comes out valid
// with its volume.
static void restore_section_curves(TopoDS_Shape& out, const std::vector<TopoDS_Wire>& wires, bool light = false)
{
  struct Piece
  {
    occ::handle<Geom_Curve> c;
    double                  f, l;
    gp_Pnt                  a, b, m;
  };
  std::vector<Piece> pieces;
  for (const TopoDS_Wire& w : wires)
    for (TopExp_Explorer x(w, TopAbs_EDGE); x.More(); x.Next())
    {
      const TopoDS_Edge& e = TopoDS::Edge(x.Current());
      TopLoc_Location    loc;
      double             f, l;
      occ::handle<Geom_Curve> c = BRep_Tool::Curve(e, loc, f, l);
      if (c.IsNull() || BRep_Tool::Degenerated(e))
        continue;
      if (!loc.IsIdentity())
        c = occ::down_cast<Geom_Curve>(c->Transformed(loc.Transformation()));
      pieces.push_back({c, f, l, c->Value(f), c->Value(l), c->Value(0.5 * (f + l))});
    }
  // Per edge of `s`: the piece it is (its curve, reversed when it runs the other way), if any.
  auto matches = [&](const TopoDS_Shape& s) {
    std::vector<std::tuple<TopoDS_Edge, occ::handle<Geom_Curve>, double, double>> found;
    ShapeIMap                                                                      edges;
    TopExp::MapShapes(s, TopAbs_EDGE, edges);
    for (int i = 1; i <= edges.Extent(); ++i)
    {
      const TopoDS_Edge& e = TopoDS::Edge(edges(i));
      double             f, l;
      TopLoc_Location    loc;
      const occ::handle<Geom_Curve> c = BRep_Tool::Curve(e, loc, f, l);
      if (c.IsNull() || BRep_Tool::Degenerated(e) || occ::down_cast<Geom_BSplineCurve>(c).IsNull())
        continue;
      const gp_Pnt a = BRep_Tool::Pnt(TopExp::FirstVertex(e)), b = BRep_Tool::Pnt(TopExp::LastVertex(e));
      const gp_Pnt m = BRepAdaptor_Curve(e).Value(0.5 * (f + l));
      const double tol = std::max(BRep_Tool::Tolerance(e), 1e-7);
      for (const Piece& p : pieces)
      {
        const bool same = a.Distance(p.a) <= tol && b.Distance(p.b) <= tol, back = a.Distance(p.b) <= tol && b.Distance(p.a) <= tol;
        if ((!same && !back) || m.Distance(p.m) > 10 * tol)
          continue;
        if (same)
          found.emplace_back(e, p.c, p.f, p.l);
        else
        {
          occ::handle<Geom_Curve> r = p.c->Reversed();
          found.emplace_back(e, r, p.c->ReversedParameter(p.l), p.c->ReversedParameter(p.f));
        }
        break;
      }
    }
    return found;
  };
  auto apply = [](const std::vector<std::tuple<TopoDS_Edge, occ::handle<Geom_Curve>, double, double>>& found) {
    BRep_Builder B;
    bool         same = true;
    for (const auto& [e, c, f, l] : found)
    {
      TopoDS_Edge E = e;
      B.UpdateEdge(E, c, BRep_Tool::Tolerance(E));
      B.Range(E, f, l, true);
      B.SameRange(E, false);
      B.SameParameter(E, false);
      BRepLib::SameParameter(E, BRep_Tool::Tolerance(E));
      same = same && BRep_Tool::SameParameter(E);
    }
    return same;
  };
  if (pieces.empty())
    return;
  BRepBuilderAPI_Copy cp(out, true, false);
  const auto          trial = matches(cp.Shape());
  if (trial.empty())
    return;
  // (Light: each edge's curves on its faces fitted to it within its tolerance is enough.)
  if (apply(trial) && light)
  {
    out = cp.Shape();
    return;
  }
  if (light)
    return;
  GProp_GProps g0, g1;
  BRepGProp::VolumeProperties(out, g0);
  BRepGProp::VolumeProperties(cp.Shape(), g1);
  if (!BRepCheck_Analyzer(cp.Shape()).IsValid() || std::abs(g1.Mass() - g0.Mass()) > 1e-6 * std::abs(g0.Mass()))
    return;
  apply(matches(out));
}

// The edges of `out` ending at a vertex of `after` that `before` hadn't (the loft's vertex count matching), marked
// kept_ends.
static void keep_vertices_added(const TopoDS_Shape& out, const std::vector<TopoDS_Wire>& before, const std::vector<TopoDS_Wire>& after)
{
  std::vector<gp_Pnt> had, added;
  for (const TopoDS_Wire& w : before)
    for (TopExp_Explorer x(w, TopAbs_VERTEX); x.More(); x.Next())
      had.push_back(BRep_Tool::Pnt(TopoDS::Vertex(x.Current())));
  for (const TopoDS_Wire& w : after)
    for (TopExp_Explorer x(w, TopAbs_VERTEX); x.More(); x.Next())
    {
      const gp_Pnt p   = BRep_Tool::Pnt(TopoDS::Vertex(x.Current()));
      const double tol = 10 * std::max(BRep_Tool::Tolerance(TopoDS::Vertex(x.Current())), Precision::Confusion());
      if (std::none_of(had.begin(), had.end(), [&](const gp_Pnt& q) { return q.Distance(p) <= tol; }))
        added.push_back(p);
    }
  if (added.empty())
    return;
  ShapeIMap edges;
  TopExp::MapShapes(out, TopAbs_EDGE, edges);
  for (int i = 1; i <= edges.Extent(); ++i)
    for (TopExp_Explorer v(edges(i), TopAbs_VERTEX); v.More(); v.Next())
    {
      const TopoDS_Vertex& x   = TopoDS::Vertex(v.Current());
      const gp_Pnt         p   = BRep_Tool::Pnt(x);
      const double         tol = 10 * std::max(BRep_Tool::Tolerance(x), Precision::Confusion());
      if (std::any_of(added.begin(), added.end(), [&](const gp_Pnt& q) { return q.Distance(p) <= tol; }))
      {
        mark_kept_ends(edges(i));
        break;
      }
    }
}

// Whether a closed solid's faces face into it: at the middle of a face, a point just off it along its normal is in the
// solid and one just off it the other way is not. By rays (noshape's classifier: parity, no orientation), two faces
// agreeing; none when no two clean ones do (a solid thinner than the step: both points out).
// (Its signed volume told it before: ~40% of a lofted chamfer's tool, c2-hunting-knife's Chamfer 1.)
static std::optional<bool> faces_face_in(const TopoDS_Shape& solid)
{
  Bnd_Box box;
  BRepBndLib::Add(solid, box);
  if (box.IsVoid())
    return std::nullopt;
  const double  size = std::sqrt(box.SquareExtent());
  RayClassifier rays(solid, 1e-7 * size, 1e-6 * size);
  int           in = 0, out = 0;
  for (TopExp_Explorer x(solid, TopAbs_FACE); x.More() && in + out < 2; x.Next())
  {
    const TopoDS_Face f = TopoDS::Face(x.Current());
    double            u0, u1, v0, v1;
    BRepTools::UVBounds(f, u0, u1, v0, v1);
    const gp_Pnt2d uv(0.5 * (u0 + u1), 0.5 * (v0 + v1));
    if (BRepTopAdaptor_FClass2d(f, 1e-9).Perform(uv, false) != TopAbs_IN)
      continue;
    gp_Pnt q;
    gp_Vec du, dv;
    BRepAdaptor_Surface(f, false).D1(uv.X(), uv.Y(), q, du, dv);
    gp_Vec n = du.Crossed(dv);
    if (n.Magnitude() < 1e-300)
      continue;
    n.Normalize();
    if (f.Orientation() == TopAbs_REVERSED)
      n.Reverse();
    const TopAbs_State ahead = rays.Perform(q.Translated(n * (1e-5 * size))), behind = rays.Perform(q.Translated(n * (-1e-5 * size)));
    if (ahead == TopAbs_IN && behind == TopAbs_OUT)
      ++in;
    else if (ahead == TopAbs_OUT && behind == TopAbs_IN)
      ++out;
  }
  if (in + out < 2 || (in > 0 && out > 0))
    return std::nullopt;
  return in > 0;
}

static int edge_count(const TopoDS_Wire& w)
{
  int n = 0;
  for (BRepTools_WireExplorer ex(w); ex.More(); ex.Next())
    ++n;
  return n;
}

// Make periodic without a path: each section turned to run round the ring and started at the vertex nearest the first
// section's start angle about the ring's direction. OCCT's pairing by nearest vertices twisted a ring whose sketches
// wind opposite ways (c2-opt-loft-periodic-trim-thin's Loft 1: two squares each on Front and Right). False if the
// sections' edge counts differ (left to OCCT).
static bool orient_ring(std::vector<TopoDS_Wire>& wires)
{
  const size_t n = wires.size();
  if (n < 3)
    return false;
  std::vector<gp_Pnt> c(n);
  gp_XYZ              mid(0, 0, 0);
  for (size_t i = 0; i < n; ++i)
  {
    if (edge_count(wires[i]) != edge_count(wires[0]))
      return false;
    GProp_GProps g;
    BRepGProp::LinearProperties(wires[i], g);
    c[i] = g.CentreOfMass();
    mid += c[i].XYZ() / (double)n;
  }
  auto points = [](const TopoDS_Wire& w) {
    std::vector<gp_Pnt> p;
    for (BRepTools_WireExplorer ex(w); ex.More(); ex.Next())
    {
      BRepAdaptor_Curve a(ex.Current());
      const bool        fwd = ex.Current().Orientation() != TopAbs_REVERSED;
      for (int k = 0; k < 8; ++k)
      {
        const double s = (double)k / 8;
        p.push_back(a.Value(fwd ? a.FirstParameter() + s * (a.LastParameter() - a.FirstParameter())
                                : a.LastParameter() - s * (a.LastParameter() - a.FirstParameter())));
      }
    }
    return p;
  };
  // A section's start angle about the ring's tangent there, from the direction out of the ring's middle.
  auto angle = [&](size_t i, const gp_Vec& t, const gp_Pnt& v) {
    gp_Vec r(gp_Pnt(mid), c[i]);
    r -= t * r.Dot(t);
    const gp_Vec b(c[i], v);
    return r.Magnitude() < 1e-12 ? 0.0 : r.AngleWithRef(b, t);
  };
  double a0 = 0;
  for (size_t i = 0; i < n; ++i)
  {
    gp_Vec t(c[(i + n - 1) % n], c[(i + 1) % n]);
    if (t.Magnitude() < 1e-12)
      return false;
    t.Normalize();
    const std::vector<gp_Pnt> p = points(wires[i]);
    gp_Vec                    area(0, 0, 0);
    for (size_t k = 0; k < p.size(); ++k)
      area += gp_Vec(c[i], p[k]).Crossed(gp_Vec(c[i], p[(k + 1) % p.size()]));
    if (area.Dot(t) < 0)
      wires[i] = TopoDS::Wire(wires[i].Reversed());
    std::vector<gp_Pnt> starts;
    for (BRepTools_WireExplorer ex(wires[i]); ex.More(); ex.Next())
      starts.push_back(BRep_Tool::Pnt(ex.CurrentVertex()));
    if (i == 0)
    {
      a0 = angle(0, t, starts[0]);
      continue;
    }
    size_t best = 0;
    double bd   = 1e300;
    for (size_t k = 0; k < starts.size(); ++k)
    {
      const double d = std::abs(std::remainder(angle(i, t, starts[k]) - a0, 2 * M_PI));
      if (d < bd - 1e-9)
        bd = d, best = k;
    }
    wires[i] = rotate_wire_start(wires[i], starts[best]);
  }
  return true;
}

// Two open profiles of matching segments are paired as pair_as_parasolid pairs a natural loft's sections (live 2228):
// along each chain of segments meeting smoothly on both profiles, one parameter u, each vertex at the mean of its length
// fractions on the two, each profile's own parameter a cubic in u, at the chain's ends at its own speed and at a vertex
// between at the geometric mean of the two segments' speeds; a ruling joins the two profiles' points at one u
// (c2-genesis-trunk-hanger Loft 4, an arc, a line and an arc lofted to a line in thirds: 218.7430 mm² as live; each
// segment at its own fractions 218.7276). Each face of such a chain that isn't flat is rebuilt in place as live's:
// cubic in u through C1 spans (8 a quarter turn of a circle), linear across. Not closed profiles: c2-impeller-loft's
// Loft Gehäuse, rebuilt so, left Fillet 3 an edge short of live's.
static void chain_rulings(const TopoDS_Shape& loft, const std::vector<TopoDS_Wire>& wires)
{
  if (wires.size() != 2)
    return;
  struct Piece
  {
    TopoDS_Edge       edge;
    BRepAdaptor_Curve c;
    double            f = 0, l = 0, len = 0;
    bool              rev = false;
    void at(double s, gp_Pnt& p, gp_Vec& d) const
    {
      c.D1(rev ? l - (l - f) * s : f + (l - f) * s, p, d);
      d *= rev ? -(l - f) : (l - f);
    }
    gp_Vec d(double s) const
    {
      gp_Pnt p;
      gp_Vec v;
      at(s, p, v);
      return v;
    }
  };
  std::vector<Piece> pieces[2];
  for (int i = 0; i < 2; ++i)
    for (BRepTools_WireExplorer ex(wires[i]); ex.More(); ex.Next())
    {
      Piece p{ex.Current(), BRepAdaptor_Curve(ex.Current())};
      p.f = p.c.FirstParameter(), p.l = p.c.LastParameter(), p.rev = ex.Current().Orientation() == TopAbs_REVERSED;
      p.len = GCPnts_AbscissaPoint::Length(p.c);
      pieces[i].push_back(p);
    }
  const size_t m = pieces[0].size();
  if (m < 2 || pieces[1].size() != m || !open_wire(wires[0]) || !open_wire(wires[1]))
    return;
  // Smooth on both profiles where piece j - 1 meets piece j.
  auto smooth = [&](size_t j) {
    for (int i = 0; i < 2; ++i)
    {
      const gp_Vec a = pieces[i][j - 1].d(1), b = pieces[i][j].d(0);
      if (a.Magnitude() < 1e-12 || b.Magnitude() < 1e-12 || !a.IsParallel(b, 1e-6) || a.Dot(b) < 0)
        return false;
    }
    return true;
  };
  std::vector<std::vector<size_t>> chains;
  for (size_t j = 0; j < m; ++j)
  {
    if (j == 0 || !smooth(j))
      chains.emplace_back();
    chains.back().push_back(j);
  }
  ShapeAncMap ef;
  TopExp::MapShapesAndUniqueAncestors(loft, TopAbs_EDGE, TopAbs_FACE, ef);
  for (const auto& chain : chains)
  {
    const size_t q = chain.size();
    if (q < 2)
      continue;
    std::vector<double> U(q + 1, 0.0), F[2];
    for (int i = 0; i < 2; ++i)
    {
      double total = 0, run = 0;
      for (size_t j : chain)
        total += pieces[i][j].len;
      if (!(total > 0))
        return;
      F[i].push_back(0);
      for (size_t j : chain)
        F[i].push_back((run += pieces[i][j].len) / total);
      for (size_t c = 0; c <= q; ++c)
        U[c] += F[i][c] / 2;
    }
    U[q] = 1;
    // (The same fractions on both: each segment at its own already.)
    bool                same = true;
    std::vector<double> h(q);
    for (size_t c = 0; c < q; ++c)
    {
      if (!((h[c] = U[c + 1] - U[c]) > 0))
        return;
      same = same && std::abs(F[0][c + 1] - F[1][c + 1]) < 1e-9;
    }
    if (same)
      continue;
    for (size_t c = 0; c < q; ++c)
    {
      const size_t j = chain[c];
      // Each profile's slopes at the segment's ends: 1 at the chain's open ends, else the mean speed's.
      double a[2], b[2];
      for (int i = 0; i < 2; ++i)
      {
        const double es = pieces[i][j].d(0).Magnitude() / h[c], ee = pieces[i][j].d(1).Magnitude() / h[c];
        a[i] = b[i] = 1;
        if (c > 0)
          a[i] = std::sqrt(pieces[i][chain[c - 1]].d(1).Magnitude() / h[c - 1] / es);
        if (c + 1 < q)
          b[i] = std::sqrt(pieces[i][chain[c + 1]].d(0).Magnitude() / h[c + 1] / ee);
        if (!(a[i] > 0 && a[i] <= 3 && b[i] > 0 && b[i] <= 3))
          return;
      }
      // Profile i's point at x along the segment and its derivative in u.
      auto at = [&](int i, double x, gp_Pnt& p, gp_Vec& d) {
        const double tau = (-2 * x + 3) * x * x + a[i] * x * (1 - x) * (1 - x) + b[i] * x * x * (x - 1);
        const double dt  = 6 * x * (1 - x) + a[i] * (1 - x) * (1 - 3 * x) + b[i] * x * (3 * x - 2);
        pieces[i][j].at(tau, p, d);
        d *= dt / h[c];
      };
      const TopoDS_Edge &e0 = pieces[0][j].edge, &e1 = pieces[1][j].edge;
      const int          i0 = ef.FindIndex(e0);
      if (i0 == 0)
        return;
      TopoDS_Face face;
      for (const TopoDS_Shape& f : ef(i0))
        for (TopExp_Explorer x(f, TopAbs_EDGE); x.More() && face.IsNull(); x.Next())
          if (x.Current().IsSame(e1))
            face = TopoDS::Face(f);
      if (face.IsNull())
        return;
      TopLoc_Location                 fl;
      const occ::handle<Geom_Surface> old = BRep_Tool::Surface(face, fl);
      if (old.IsNull() || GeomLib_IsPlanarSurface(old, 1e-9).IsPlanar())
        continue;
      // The two segments' starts must be a ruling's ends (the profiles run the same way).
      gp_Pnt s0, s1;
      gp_Vec ds;
      at(0, 0, s0, ds), at(1, 0, s1, ds);
      const double meet  = 1e-6 * (pieces[0][j].len + pieces[1][j].len);
      bool         ruled = false;
      for (TopExp_Explorer x(face, TopAbs_EDGE); x.More() && !ruled; x.Next())
      {
        TopoDS_Vertex v0, v1;
        TopExp::Vertices(TopoDS::Edge(x.Current()), v0, v1);
        if (x.Current().IsSame(e0) || x.Current().IsSame(e1) || v0.IsNull() || v1.IsNull())
          continue;
        const gp_Pnt p0 = BRep_Tool::Pnt(v0), p1 = BRep_Tool::Pnt(v1);
        ruled = (p0.Distance(s0) < meet && p1.Distance(s1) < meet) || (p0.Distance(s1) < meet && p1.Distance(s0) < meet);
      }
      if (!ruled)
        return;
      auto span_count = [](const Piece& s) {
        if (s.c.GetType() == GeomAbs_Line)
          return 1;
        if (s.c.GetType() == GeomAbs_Circle)
          return std::max(1, (int)std::ceil(s.len / s.c.Circle().Radius() / (M_PI / 16) - 1e-9));
        return 16;
      };
      const int                  n = std::max(span_count(pieces[0][j]), span_count(pieces[1][j]));
      NCollection_Array2<gp_Pnt> poles(1, 2 * n + 2, 1, 2);
      NCollection_Array1<double> uk(1, n + 1), vk(1, 2);
      NCollection_Array1<int>    um(1, n + 1), vm(1, 2);
      const double               hs = h[c] / n;
      for (int i = 0; i < 2; ++i)
        for (int s = 0; s <= n; ++s)
        {
          gp_Pnt p;
          gp_Vec dp;
          at(i, (double)s / n, p, dp);
          if (s == 0)
            poles(1, i + 1) = p;
          if (s == n)
            poles(2 * n + 2, i + 1) = p;
          if (s > 0)
            poles(2 * s + 1, i + 1) = p.Translated(-dp * (hs / 3));
          if (s < n)
            poles(2 * s + 2, i + 1) = p.Translated(dp * (hs / 3));
        }
      for (int s = 0; s <= n; ++s)
        uk(s + 1) = s == n ? U[c + 1] : U[c] + hs * s, um(s + 1) = s == 0 || s == n ? 4 : 2;
      vk(1) = 0, vk(2) = 1, vm(1) = vm(2) = 2;
      occ::handle<Geom_BSplineSurface> ns = new Geom_BSplineSurface(poles, uk, vk, um, vm, 3, 1);
      // Facing as the face's surface did.
      double fu0, fu1, fv0, fv1;
      BRepTools::UVBounds(face, fu0, fu1, fv0, fv1);
      GeomLProp_SLProps po(old, (fu0 + fu1) / 2, (fv0 + fv1) / 2, 1, 1e-9), pn(ns, (U[c] + U[c + 1]) / 2, 0.5, 1, 1e-9);
      if (!po.IsNormalDefined() || !pn.IsNormalDefined())
        continue;
      if (po.Normal().Transformed(fl.Transformation()).Dot(pn.Normal()) < 0)
        ns->UReverse();
      std::vector<std::tuple<TopoDS_Edge, occ::handle<Geom2d_Curve>, occ::handle<Geom2d_Curve>, double, double>> saved;
      const TopoDS_Face fwd = TopoDS::Face(face.Oriented(TopAbs_FORWARD));
      for (TopExp_Explorer fe(fwd, TopAbs_EDGE); fe.More(); fe.Next())
      {
        TopoDS_Edge e = TopoDS::Edge(fe.Current());
        e.Orientation(TopAbs_FORWARD);
        if (std::any_of(saved.begin(), saved.end(), [&](const auto& s) { return std::get<0>(s).IsSame(e); }))
          continue;
        double                    pa, pb;
        occ::handle<Geom2d_Curve> c2 = BRep_Tool::CurveOnSurface(e, fwd, pa, pb), r2;
        if (BRep_Tool::IsClosed(e, fwd))
          r2 = BRep_Tool::CurveOnSurface(TopoDS::Edge(e.Reversed()), fwd, pa, pb);
        saved.emplace_back(e, c2, r2, pa, pb);
      }
      const double tol  = Precision::Confusion();
      const double ftol = BRep_Tool::Tolerance(face);
      BRep_Builder bb;
      bb.UpdateFace(face, ns, TopLoc_Location(), ftol);
      bool done = true;
      for (const auto& s : saved)
      {
        const TopoDS_Edge& e = std::get<0>(s);
        bb.UpdateEdge(e, occ::handle<Geom2d_Curve>(), old, fl, 0.0);
        ShapeFix_Edge().FixAddPCurve(e, fwd, false, tol);
        double x, y;
        done = done && !BRep_Tool::CurveOnSurface(e, fwd, x, y).IsNull();
      }
      if (done)
      {
        BRepLib::SameParameter(face, tol, true);
        done = BRepCheck_Analyzer(face).IsValid();
      }
      if (done)
        continue;
      for (const auto& [e, c2, r2, pa, pb] : saved)
      {
        bb.UpdateEdge(e, occ::handle<Geom2d_Curve>(), ns, TopLoc_Location(), 0.0);
        if (r2.IsNull())
          bb.UpdateEdge(e, c2, old, fl, BRep_Tool::Tolerance(e));
        else
          bb.UpdateEdge(e, c2, r2, old, fl, BRep_Tool::Tolerance(e));
        bb.Range(e, old, fl, pa, pb);
      }
      bb.UpdateFace(face, old, fl, ftol);
    }
  }
}

static OpOut loft_impl(const OcShapeList& sections, bool solid, bool ruled, bool closed,
                       rust::Slice<const double> start_points, const LoftEnds& ends, bool allow_natural,
                       const TopoDS_Shape& path = TopoDS_Shape(), int path_count = 0, bool bare = false,
                       bool seat_circles = false)
{
  const size_t n = sections.items.size();
  if (n < 2)
    fail_invalid("loft needs at least 2 sections");
  // One point per section, or several connections (k points per section,
  // connection by connection).
  if (!start_points.empty() && start_points.size() % (3 * n) != 0)
    fail_invalid("loft start points must be one (x, y, z) per section");
  const size_t connections = start_points.size() / (3 * n);
  // One connection with a point profile, or at a vertex of every section (a section blend's corners): each wire
  // started at the vertex nearest its point (the matching below needs wires only).
  auto at_vertices = [&]() {
    for (size_t i = 0; i < n; ++i)
    {
      const TopoDS_Shape& s = sections.items[i];
      if (s.IsNull() || s.ShapeType() == TopAbs_VERTEX || !std::isfinite(start_points[3 * i]))
        continue;
      const gp_Pnt p(start_points[3 * i], start_points[3 * i + 1], start_points[3 * i + 2]);
      bool on = false;
      for (TopExp_Explorer e(s, TopAbs_VERTEX); e.More() && !on; e.Next())
        on = BRep_Tool::Pnt(TopoDS::Vertex(e.Current())).Distance(p) < Precision::Confusion();
      if (!on)
        return false;
    }
    return true;
  };
  const bool snap_one = connections == 1
                        && (std::any_of(sections.items.begin(), sections.items.end(), [](const TopoDS_Shape& x) { return !x.IsNull() && x.ShapeType() == TopAbs_VERTEX; })
                            || at_vertices() || std::getenv("NOSHAPE_LOFT_SNAP_CONNECTION"));
  const bool conditions = ends.start != 0 || ends.end != 0;
  bool       natural    = allow_natural && !ruled && !closed && (n >= 3 || conditions);
  for (const auto& s : sections.items)
    natural = natural && !s.IsNull() && s.ShapeType() != TopAbs_VERTEX;
  BRepOffsetAPI_ThruSections ts(solid, ruled, 1e-6);
  if (natural)
    ts.SetParType(Approx_IsoParametric);
  std::vector<TopoDS_Shape> args;
  std::vector<TopoDS_Wire>  wires;
  bool                      points = false;
  for (size_t i = 0; i < n; ++i)
  {
    const TopoDS_Shape& s = sections.items[i];
    require_non_null(s, "loft section");
    args.push_back(s);
    if (s.ShapeType() == TopAbs_VERTEX)
    {
      if (i != 0 && i != n - 1)
        fail_invalid("only the first and last loft sections can be points");
      points = true;
      continue;
    }
    TopoDS_Wire w = outer_or_wire(s, "loft section");
    if (connections == 1 && std::isfinite(start_points[3 * i]) && snap_one)
      w = rotate_wire_start(
        w, gp_Pnt(start_points[3 * i], start_points[3 * i + 1], start_points[3 * i + 2]));
    wires.push_back(w);
  }
  // Vertex counts matched like Parasolid; then OCCT must keep that matching.
  HHist split;
  bool  connected = false;
  // One connection too (live 1810: a point partway along an edge is matched as it is, no vertex snapped to).
  if (connections >= 2 || (connections == 1 && !snap_one))
  {
    if (points)
      fail_invalid("loft connections need wire sections");
    std::vector<std::vector<gp_Pnt>> conns(connections);
    for (size_t c = 0; c < connections; ++c)
      for (size_t i = 0; i < n; ++i)
      {
        const double* q = &start_points[3 * (c * n + i)];
        if (!std::isfinite(q[0]))
          fail_invalid("every loft connection needs a point on each section");
        conns[c].push_back(gp_Pnt(q[0], q[1], q[2]));
      }
    Bnd_Box box;
    for (const auto& w : wires)
      BRepBndLib::Add(w, box);
    const double tol = 1e-6 * (box.IsVoid() ? 1.0 : std::sqrt(box.SquareExtent()));
    if (!connect_sections(wires, conns, tol, split))
      fail_op("the loft connections don't match the sections");
    connected = true;
  }
  const bool circles = !points && start_points.empty()
                       && (split_closed_sections(wires, split) || (seat_circles && seat_coaxial_circles(wires, split)));
  HHist      more;
  const std::vector<TopoDS_Wire> unmatched = wires;
  const bool counts  = !points && start_points.empty() && match_vertex_counts(wires, more);
  if (counts)
    split = split.IsNull() ? more : compose(compound_of(args), split, more);
  // Along a path: the sections cut from the profiles carried along it.
  bool along = false, against = false;
  if (!path.IsNull() && !points && !straight_path_square_to(path, wires))
  {
    if (!path_sections(wires, as_wire(path, "loft path"), path_count, against))
      fail_op("the loft can't follow the path");
    along   = true;
    natural = allow_natural && !ruled && !closed;
    // natural_loft rebuilds the surface through the sections, which it finds at even steps of v (iso-parametric); the
    // approximation it replaced ran 0.7 mm past c2-loft-paths-guides' Loft 3's end profile, into the slot it ends on (37
    // edges, live 33). Centripetal when it stays: by section spacing the side ran back behind the first profile.
    ts.SetParType(natural ? Approx_IsoParametric : Approx_Centripetal);
    // Round a ring the unsmoothed surface overshoots between its sections (four rectangles round a circle: 14 % over
    // the swept volume): smoothed, unless natural_loft rebuilds it below (its sections at even steps of v).
    if (closed && allow_natural && !ruled)
      ts.SetParType(Approx_IsoParametric);
    else
      ts.SetSmoothing(closed);
  }
  // A ring without a path (Make periodic) is rebuilt periodic below, through sections it finds at even steps of v.
  const bool periodic = closed && allow_natural && !ruled && !points && (along || ends.periodic);
  const bool ringed = periodic && !along && start_points.empty() && !circles && !counts && !connected && orient_ring(wires);
  if (periodic && !along)
    ts.SetParType(Approx_IsoParametric);
  const bool matched = circles || counts || connected || along || ringed;
  ts.CheckCompatibility(!matched);
  // Unchecked, OCCT takes every section to have the first one's edges: one with more crashed it (a section cut where the
  // profiles carried along a path fold over a tight bend or cross: c2-loft-guide-curves-wave-washer's ring, 10 against 4).
  if (matched)
    for (const auto& w : wires)
      if (edge_count(w) != edge_count(wires.front()))
        fail_op("the loft's sections don't match");
  TopoDS_Wire firstWire = wires.empty() ? TopoDS_Wire() : wires.front();
  // OCCT lofts two sections ruled; an end condition needs the smooth
  // surface: a section halfway (the first moved there), dropped again by
  // natural_loft, makes ThruSections smooth it.
  std::vector<TopoDS_Wire> smooth = wires;
  int                      drop   = -1;
  if (natural && wires.size() == 2) // (a path's sections are more already)
  {
    GProp_GProps g0, g1;
    BRepGProp::LinearProperties(wires[0], g0);
    BRepGProp::LinearProperties(wires[1], g1);
    gp_Trsf half;
    half.SetTranslation(gp_Vec(g0.CentreOfMass(), g1.CentreOfMass()) * 0.5);
    smooth.insert(smooth.begin() + 1, TopoDS::Wire(BRepBuilderAPI_Transform(wires[0], half, true).Shape()));
    drop = 1;
  }
  if (along)
    for (const auto& w : wires)
      ts.AddWire(w);
  else
    for (size_t i = 0, w = 0; i < n; ++i)
      if (sections.items[i].ShapeType() == TopAbs_VERTEX)
        ts.AddVertex(TopoDS::Vertex(sections.items[i]));
      else
      {
        ts.AddWire(wires[w++]);
        if (drop >= 0 && i == 0)
          ts.AddWire(smooth[1]);
      }
  if (closed)
  {
    if (firstWire.IsNull())
      fail_invalid("closed loft requires wire sections");
    ts.AddWire(firstWire);
  }
  ts.Build();
  if (!ts.IsDone())
    fail_op("loft failed (incompatible sections?)");
  if (natural && (!natural_loft(ts.Shape(), smooth, ends, drop) || !BRepCheck_Analyzer(ts.Shape()).IsValid()))
    return loft_impl(sections, solid, ruled, closed, start_points, ends, false, path, path_count, bare);
  // Round a ring: periodic C2 through its sections at chord-length parameters, as live's (OCCT's smoothed surface ran
  // 2.8 mm off live's between c2-loft-guide-curves-wave-washer's sections; with no path, Make periodic through the
  // profiles: c2-opt-loft-periodic-trim-thin's Loft 1 was open at its first profile).
  if (periodic)
  {
    std::vector<TopoDS_Wire> ring = wires;
    ring.push_back(wires.front());
    if (!natural_loft(ts.Shape(), ring, {}, -1, true) || !BRepCheck_Analyzer(ts.Shape()).IsValid())
      return loft_impl(sections, solid, ruled, closed, start_points, ends, false, path, path_count);
  }
  if (allow_natural && !natural && !periodic && !along && !points && !closed && n == 2 && !circles && !connected)
    chain_rulings(ts.Shape(), wires);
  // A profile to a point, Tangent to profile at the point and the profile's end free.
  if (allow_natural && points && n == 2 && !ruled && !closed && path.IsNull())
  {
    const bool apex_last = sections.items[1].ShapeType() == TopAbs_VERTEX && sections.items[0].ShapeType() != TopAbs_VERTEX;
    const bool apex_first = sections.items[0].ShapeType() == TopAbs_VERTEX && sections.items[1].ShapeType() != TopAbs_VERTEX;
    const int  at = apex_last ? ends.end : apex_first ? ends.start : 0, other = apex_last ? ends.start : ends.end;
    if (at == 2 && other == 0)
    {
      const gp_Pnt P = BRep_Tool::Pnt(TopoDS::Vertex(sections.items[apex_last ? 1 : 0]));
      const bool done = apex_tangent_loft(ts.Shape(), P, apex_last ? ends.end_dir : ends.start_dir, apex_last ? ends.end_mag : ends.start_mag);
      if (!done || !BRepCheck_Analyzer(ts.Shape()).IsValid())
        return loft_impl(sections, solid, ruled, closed, start_points, ends, false, path, path_count);
    }
  }
  // A bare loft (a blend's tool): its shape only, as ThruSections makes it, its sides' planes and its ends' curves.
  if (bare)
  {
    TopoDS_Shape out = ts.Shape(), m;
    HHist        mh;
    if (planar_sides(out, m, mh))
      out = m;
    if (!closed && !wires.empty())
      restore_section_curves(out, {wires.front(), wires.back()}, true);
    return HistoryBuilder({}, out).finish();
  }
  HHist h = history_of(args, ts);
  if (matched)
  {
    // Section edges -> their pieces -> loft faces.
    std::vector<TopoDS_Shape> wargs(wires.begin(), wires.end());
    h = compose(compound_of(args), split, history_of(wargs, ts));
  }
  // Live 1784: through three or more sections (a path's too: c2-loft-paths-guides' Loft 3, two slots along an arc, one
  // side face), or between closed sections of different topology, faces meeting smoothly are one side face (two
  // matching sections, or two open ones, a face per segment: c2-genesis-trunk-hanger's Loft 1, 3 faces).
  TopoDS_Shape out = ts.Shape();
  // natural_loft's surfaces between sections on perpendicular planes with a start condition (live 2276's G: a circle
  // on Top to one on x = 15) came out with every face facing in: the solid turned the right way out. So may a closed
  // loft (c2-loft-guide-curves-wave-washer's ring).
  if ((natural || closed) && solid)
  {
    std::optional<bool> in = faces_face_in(out);
    if (!in)
    {
      GProp_GProps g;
      BRepGProp::VolumeProperties(out, g);
      in = g.Mass() < 0;
    }
    if (*in)
      out.Reverse();
  }
  {
    size_t real = 0;
    for (const auto& s : sections.items)
      real += s.ShapeType() != TopAbs_VERTEX;
    HHist        mh;
    TopoDS_Shape m;
    if (!ruled && !closed && !points && (real >= 3 || circles || (counts && !open_wire(wires.front())) || connected || along) && !std::getenv("NOSHAPE_LOFT_NO_MERGE") && merge_tangent_sides(out, m, mh, !along))
    {
      h   = compose(compound_of(args), h, mh);
      out = m;
    }
    if (!std::getenv("NOSHAPE_LOFT_NO_PLANES") && planar_sides(out, m, mh))
    {
      h   = compose(compound_of(args), h, mh);
      out = m;
    }
    if (ringed && planar_seams_out(out, m, mh))
    {
      h   = compose(compound_of(args), h, mh);
      out = m;
    }
    // Live 1810: connections add no vertex or edge; the profile edges split at them are whole again.
    if (connected)
    {
      ShapeUpgrade_UnifySameDomain usd(out, true, false, false);
      usd.Build();
      if (BRepCheck_Analyzer(usd.Shape()).IsValid())
      {
        h   = compose(compound_of(args), h, usd.History());
        out = usd.Shape();
      }
    }
  }
  if (!std::getenv("NOSHAPE_LOFT_SPLINE_EDGES"))
    restore_section_curves(out, wires);
  // Live keeps the vertices the matching split the profiles at (c2-impeller-loft's housing circle, its long arc in three,
  // q2985): no later unify joins the edges either side of one.
  if (counts)
    keep_vertices_added(out, unmatched, wires);
  HistoryBuilder hb(args, out);
  hb.add_history(h.get());
  if (!closed)
  {
    // Along a path the loft starts where the path does (live c2-loft-paths-guides' Loft 4: its path runs from the last
    // profile to the first, Loft 5 takes the last profile's cap as the start cap).
    hb.add_cap(against ? (uint32_t)n - 1 : 0, REL_FIRST, against ? ts.LastShape() : ts.FirstShape());
    hb.add_cap(against ? 0 : (uint32_t)n - 1, REL_LAST, against ? ts.FirstShape() : ts.LastShape());
  }
  return hb.finish();
}

// The loft's own straight edges (B-splines whose poles lie on one line, in order) as lines, in place: live's edges
// between two profiles' ends are LINEs (c2-surfaces-lofts-projected's Loft 1: 2 lines, 2 splines; ours were 4 splines).
// The sections' edges are left as they are.
static void straight_edges_as_lines(const TopoDS_Shape& result, const OcShapeList& sections)
{
  ShapeIMap given;
  for (const TopoDS_Shape& x : sections.items)
    if (!x.IsNull())
      TopExp::MapShapes(x, TopAbs_EDGE, given);
  ShapeAncMap ef;
  TopExp::MapShapesAndUniqueAncestors(result, TopAbs_EDGE, TopAbs_FACE, ef);
  BRep_Builder bb;
  for (int i = 1; i <= ef.Extent(); ++i)
  {
    const TopoDS_Edge& e = TopoDS::Edge(ef.FindKey(i));
    if (given.Contains(e) || BRep_Tool::Degenerated(e))
      continue;
    if (std::any_of(ef(i).begin(), ef(i).end(), [&](const TopoDS_Shape& f) { return BRep_Tool::IsClosed(e, TopoDS::Face(f)); }))
      continue;
    // (In the result's frame: the edge's location applied.)
    double                        t0 = 0, t1 = 0;
    const occ::handle<Geom_Curve> c  = BRep_Tool::Curve(e, t0, t1);
    if (c.IsNull())
      continue;
    occ::handle<Geom_Curve> basis = c;
    if (const auto tc = occ::down_cast<Geom_TrimmedCurve>(c); !tc.IsNull())
      basis = tc->BasisCurve();
    const auto bs = occ::down_cast<Geom_BSplineCurve>(basis);
    if (bs.IsNull())
      continue;
    const gp_Pnt a = c->Value(t0), b = c->Value(t1);
    const double len = a.Distance(b);
    if (!(len > 1e-7))
      continue;
    const gp_Dir dir(gp_Vec(a, b));
    const gp_Lin line(a, dir);
    bool         straight = true;
    double       last     = -1e300;
    for (int k = 1; k <= bs->NbPoles() && straight; ++k)
    {
      const gp_Pnt q = bs->Pole(k);
      const double s = gp_Vec(a, q).Dot(gp_Vec(dir));
      straight = line.Distance(q) <= 1e-9 * (1 + len) && s >= last - 1e-12;
      last     = s;
    }
    if (!straight)
      continue;
    const occ::handle<Geom_Curve> lc = new Geom_Line(line);
    std::vector<std::pair<TopoDS_Face, occ::handle<Geom2d_Curve>>> on;
    for (const TopoDS_Shape& f : ef(i))
      on.emplace_back(TopoDS::Face(f), GeomProjLib::Curve2d(lc, 0, len, BRep_Tool::Surface(TopoDS::Face(f))));
    if (std::any_of(on.begin(), on.end(), [](const auto& p) { return p.second.IsNull(); }))
      continue;
    const double tol = BRep_Tool::Tolerance(e);
    TopoDS_Vertex v0, v1;
    TopExp::Vertices(e, v0, v1);
    // (A natural loft's planes replaced its B-spline faces: their p-curves are still on the edge, and re-ranged they
    // would grow its tolerance to the edge's length.)
    NCollection_List<occ::handle<BRep_CurveRepresentation>>& reps = occ::down_cast<BRep_TEdge>(e.TShape())->ChangeCurves();
    for (NCollection_List<occ::handle<BRep_CurveRepresentation>>::Iterator r(reps); r.More();)
    {
      const occ::handle<BRep_CurveRepresentation>& rep = r.Value();
      const bool                                   own = !rep->IsCurveOnSurface() || std::any_of(on.begin(), on.end(), [&](const auto& p) {
        TopLoc_Location fl;
        const occ::handle<Geom_Surface>& fs = BRep_Tool::Surface(p.first, fl);
        return rep->IsCurveOnSurface(fs, fl.Predivided(e.Location()));
      });
      if (own)
        r.Next();
      else
        reps.Remove(r);
    }
    bb.UpdateEdge(e, lc, TopLoc_Location(), tol);
    bb.Range(e, 0, len);
    for (const auto& [f, pc] : on)
    {
      bb.UpdateEdge(e, pc, f, tol);
      bb.Range(e, f, 0, len);
    }
    if (!v0.IsNull()) bb.UpdateVertex(v0, 0, e, BRep_Tool::Tolerance(v0));
    if (!v1.IsNull()) bb.UpdateVertex(v1, len, e, BRep_Tool::Tolerance(v1));
    bb.SameParameter(e, false);
    BRepLib::SameParameter(e, tol);
  }
}

// Coaxial circles whose radii change linearly along the axis: the loft is the cylinder or cone through them, one face
// from the first to the last (live loft-coaxial-1206: cyl2/cyl3 a CYLINDER, cone2/cone3/seam one CONE; L3 at dx 0 has
// the exact cylinder's volume). The ruled loft of the end circles, their seams put in line, builds that face
// (BRepFill_Generator's KPart); a smooth loft through such sections is that surface anyway.
static bool coaxial_cone_sections(const OcShapeList& sections)
{
  const size_t n = sections.items.size();
  if (n < 2)
    return false;
  std::vector<gp_Circ> c(n);
  std::vector<gp_Pnt>  start(n);
  for (size_t i = 0; i < n; ++i)
  {
    TopoDS_Edge e;
    int         count = 0;
    for (TopExp_Explorer ex(sections.items[i], TopAbs_EDGE); ex.More(); ex.Next(), ++count)
      e = TopoDS::Edge(ex.Current());
    if (count != 1)
      return false;
    TopoDS_Vertex      v0, v1;
    TopExp::Vertices(e, v0, v1);
    BRepAdaptor_Curve a(e);
    if (a.GetType() != GeomAbs_Circle || v0.IsNull() || !v0.IsSame(v1))
      return false;
    c[i]     = a.Circle();
    start[i] = BRep_Tool::Pnt(v0);
  }
  const gp_Ax1  ax = c[0].Axis();
  const gp_XYZ  nz = ax.Direction().XYZ(), o = c[0].Location().XYZ();
  const gp_Lin  line(ax);
  const double  h1 = (c[n - 1].Location().XYZ() - o).Dot(nz);
  if (std::abs(h1) < Precision::Confusion())
    return false;
  gp_Vec r0 = gp_Vec(c[0].Location(), start[0]);
  r0 -= gp_Vec(nz * r0.Dot(gp_Vec(nz)));
  double last = 0;
  for (size_t i = 1; i < n; ++i)
  {
    if (!ax.IsParallel(c[i].Axis(), Precision::Angular()) || line.Distance(c[i].Location()) > Precision::Confusion())
      return false;
    const double h = (c[i].Location().XYZ() - o).Dot(nz);
    if ((h - last) * h1 <= Precision::Confusion() * std::abs(h1))
      return false;
    last = h;
    const double r = c[0].Radius() + (c[n - 1].Radius() - c[0].Radius()) * h / h1;
    if (std::abs(c[i].Radius() - r) > Precision::Confusion())
      return false;
  }
  return r0.Magnitude() > Precision::Confusion();
}

// Every face of `s` that isn't planar is a cylinder or a cone.
static bool sides_are_cylinders_or_cones(const TopoDS_Shape& s)
{
  bool any = false;
  for (TopExp_Explorer ex(s, TopAbs_FACE); ex.More(); ex.Next())
  {
    const GeomAbs_SurfaceType t = BRepAdaptor_Surface(TopoDS::Face(ex.Current())).GetType();
    if (t == GeomAbs_Plane)
      continue;
    if (t != GeomAbs_Cylinder && t != GeomAbs_Cone)
      return false;
    any = true;
  }
  return any;
}

OpOut op_loft(const OcShapeList& sections, bool solid, bool ruled, bool closed,
              rust::Slice<const double> start_points, rust::Slice<const double> conditions, const OcShape& path,
              int32_t path_count, const OcShapeList& start_faces, const OcShapeList& end_faces)
{
  LoftEnds ends;
  if (conditions.size() >= 10)
  {
    const auto& c = conditions;
    ends = {(int)c[0], c[1], gp_Vec(c[2], c[3], c[4]), (int)c[5], c[6], gp_Vec(c[7], c[8], c[9]), conditions.size() > 10 && c[10] != 0};
    ends.periodic = conditions.size() > 11 && c[11] != 0;
  }
  auto compound = [](const OcShapeList& l) {
    TopoDS_Compound c;
    BRep_Builder    b;
    b.MakeCompound(c);
    for (const auto& s : l.items)
      if (!s.IsNull())
        b.Add(c, s);
    return c;
  };
  ends.start_faces = compound(start_faces), ends.end_faces = compound(end_faces);
  if (!ruled && !closed && start_points.empty() && path.shape.IsNull() && ends.start == 0 && ends.end == 0 &&
      coaxial_cone_sections(sections))
  {
    OcShapeList ends_only;
    ends_only.items   = {sections.items.front(), sections.items.back()};
    if (sections.sources.size() == sections.items.size())
      ends_only.sources = {sections.sources.front(), sections.sources.back()};
    OpOut out = loft_impl(ends_only, solid, true, false, start_points, ends, true, path.shape, path_count, false, true);
    if (sides_are_cylinders_or_cones(out.shape->shape))
      return out; // (its side edge is a line already)
  }
  OpOut out = loft_impl(sections, solid, ruled, closed, start_points, ends, true, path.shape, path_count);
  if (std::getenv("NOSHAPE_LOFT_SPLINE_EDGES") == nullptr)
    straight_edges_as_lines(out.shape->shape, sections);
  return out;
}

// A blend's tool through sections built alike, each begun at its own point: edge to edge as they are, where OCCT's
// matching of them fails (c2-impeller-loft's #43: a mitre's 17 sections from 0.04 mm at its tip to 0.8 mm).
static OpOut loft_as_built(const OcShapeList& sections, rust::Slice<const double> start_points)
{
  const size_t n = sections.items.size();
  if (n < 2 || start_points.size() != 3 * n)
    fail_op("loft failed (incompatible sections?)");
  BRepOffsetAPI_ThruSections ts(true, false, 1e-6);
  std::vector<TopoDS_Wire>   wires;
  for (size_t i = 0; i < n; ++i)
  {
    const TopoDS_Shape& s = sections.items[i];
    if (s.ShapeType() == TopAbs_VERTEX)
    {
      ts.AddVertex(TopoDS::Vertex(s));
      continue;
    }
    const gp_Pnt at(start_points[3 * i], start_points[3 * i + 1], start_points[3 * i + 2]);
    wires.push_back(rotate_wire_start(outer_or_wire(s, "loft section"), at));
    if (edge_count(wires.back()) != edge_count(wires.front()))
      fail_op("loft failed (incompatible sections?)");
    ts.AddWire(wires.back());
  }
  ts.CheckCompatibility(false);
  ts.Build();
  if (!ts.IsDone() || wires.empty())
    fail_op("loft failed (incompatible sections?)");
  TopoDS_Shape out = ts.Shape(), flat;
  HHist        h;
  if (planar_sides(out, flat, h))
    out = flat;
  restore_section_curves(out, {wires.front(), wires.back()}, true);
  return HistoryBuilder({}, out).finish();
}

OpOut op_loft_tool(const OcShapeList& sections, bool closed, rust::Slice<const double> start_points, bool splined)
{
  try
  {
    return loft_impl(sections, true, false, closed, start_points, LoftEnds{}, splined, TopoDS_Shape(), 0, true);
  }
  catch (const std::runtime_error&)
  {
    if (closed)
      throw;
  }
  return loft_as_built(sections, start_points);
}

// ---------------------------------------------------------------- thicken / shell

static int solid_count_of(const TopoDS_Shape& s)
{
  int n = 0;
  for (TopExp_Explorer e(s, TopAbs_SOLID); e.More(); e.Next())
    ++n;
  return n;
}

// Reverse solids whose signed volume is negative (inside-out results).
static TopoDS_Shape orient_solids_outward(const TopoDS_Shape& s, double* volume = nullptr)
{
  auto signed_volume = [](const TopoDS_Shape& x) {
    GProp_GProps g;
    BRepGProp::VolumeProperties(x, g);
    return g.Mass();
  };
  double total = 0;
  auto   out   = [&](const TopoDS_Shape& r) {
    if (volume != nullptr)
      *volume = total;
    return r;
  };
  if (s.IsNull())
    return out(s);
  if (s.ShapeType() == TopAbs_SOLID)
  {
    const double v = signed_volume(s);
    total          = std::abs(v);
    return out(v < 0 ? s.Reversed() : s);
  }
  std::vector<TopoDS_Shape> parts;
  bool                      any_negative = false;
  for (TopExp_Explorer e(s, TopAbs_SOLID); e.More(); e.Next())
  {
    const double v = signed_volume(e.Current());
    total += std::abs(v);
    any_negative = any_negative || v < 0;
    parts.push_back(v < 0 ? e.Current().Reversed() : e.Current());
  }
  if (!any_negative)
    return out(s);
  return out(parts.size() == 1 ? parts[0] : compound_of(parts));
}

// A free-form face pinched to a point (a degenerated edge): Parasolid fails its thicken, the normal there with no one
// limit (a loft run to a point between guides leaving it at an angle) or its curvature growing past any thickness
// toward it (c2-surf-workshop-singularities' "Loft with bad singularity": 1.7 /mm 0.005 mm from the point, "Failed to
// thicken all selections." at 5 mm). Its offset is undefined there: OCCT's osculating surface crashed on both.
static bool pinched_free_form(const TopoDS_Face& f)
{
  const GeomAbs_SurfaceType t = BRepAdaptor_Surface(f, false).GetType();
  if (t != GeomAbs_BSplineSurface && t != GeomAbs_BezierSurface && t != GeomAbs_OtherSurface)
    return false;
  bool pinched = false;
  for (TopExp_Explorer x(f, TopAbs_EDGE); x.More() && !pinched; x.Next())
    pinched = BRep_Tool::Degenerated(TopoDS::Edge(x.Current()));
  // (A flat fan to a point thickens: its normal is one everywhere.)
  return pinched && !GeomLib_IsPlanarSurface(BRep_Tool::Surface(f), 1e-7).IsPlanar();
}

// A sheet with an inner edge where its two faces meet at an angle, not smoothly.
// Whether an inner edge of `sheet` is a crease fading out along it: sharp at some of its points, its faces tangent at
// others (c2-surf-workshop-singularities' Thicken - Successful: creases of 1-8 deg fading to 0 at their ends).
static bool has_fading_crease(const TopoDS_Shape& sheet)
{
  ShapeAncMap ef;
  TopExp::MapShapesAndUniqueAncestors(sheet, TopAbs_EDGE, TopAbs_FACE, ef);
  for (int i = 1; i <= ef.Extent(); ++i)
  {
    const TopoDS_Edge e = TopoDS::Edge(ef.FindKey(i));
    if (ef(i).Extent() != 2 || BRep_Tool::Degenerated(e))
      continue;
    const TopoDS_Face f = TopoDS::Face(ef(i).First()), g = TopoDS::Face(ef(i).Last());
    double            a, b, c, d;
    const occ::handle<Geom2d_Curve> pf = BRep_Tool::CurveOnSurface(e, f, a, b), pg = BRep_Tool::CurveOnSurface(e, g, c, d);
    if (pf.IsNull() || pg.IsNull())
      continue;
    const BRepAdaptor_Surface sf(f), sg(g);
    auto normal = [](const BRepAdaptor_Surface& su, const TopoDS_Face& x, const gp_Pnt2d& uv, gp_Vec& n) {
      gp_Pnt p;
      gp_Vec du, dv;
      su.D1(uv.X(), uv.Y(), p, du, dv);
      n = du.Crossed(dv);
      if (n.Magnitude() < 1e-12)
        return false;
      if (x.Orientation() == TopAbs_REVERSED)
        n.Reverse();
      return true;
    };
    bool sharp = false, tangent = false;
    for (int k = 0; k <= 8; ++k)
    {
      const double q = k / 8.0;
      gp_Vec       nf, ng;
      if (!normal(sf, f, pf->Value(a + q * (b - a)), nf) || !normal(sg, g, pg->Value(c + q * (d - c)), ng))
        continue;
      (nf.Angle(ng) > 0.01 ? sharp : tangent) = true;
    }
    if (sharp && tangent)
      return true;
  }
  return false;
}

static bool has_sharp_inner_edge(const TopoDS_Shape& sheet)
{
  ShapeAncMap ef;
  TopExp::MapShapesAndUniqueAncestors(sheet, TopAbs_EDGE, TopAbs_FACE, ef);
  auto normal = [](const TopoDS_Edge& e, const TopoDS_Face& f, gp_Dir& n) {
    double                    a, b;
    occ::handle<Geom2d_Curve> pc = BRep_Tool::CurveOnSurface(e, f, a, b);
    if (pc.IsNull())
      return false;
    const gp_Pnt2d      uv = pc->Value(0.5 * (a + b));
    BRepAdaptor_Surface su(f);
    gp_Pnt              p;
    gp_Vec              du, dv;
    su.D1(uv.X(), uv.Y(), p, du, dv);
    const gp_Vec m = du.Crossed(dv);
    if (m.Magnitude() < 1e-12)
      return false;
    n = gp_Dir(f.Orientation() == TopAbs_REVERSED ? -m : m);
    return true;
  };
  for (int i = 1; i <= ef.Extent(); ++i)
  {
    if (ef(i).Extent() != 2 || BRep_Tool::Degenerated(TopoDS::Edge(ef.FindKey(i))))
      continue;
    const TopoDS_Edge e = TopoDS::Edge(ef.FindKey(i));
    gp_Dir            n1, n2;
    if (normal(e, TopoDS::Face(ef(i).First()), n1) && normal(e, TopoDS::Face(ef(i).Last()), n2) && n1.Angle(n2) > 0.01)
      return true;
  }
  return false;
}

namespace {
static double accurate(const TopoDS_Shape& part);
static void   analytic_blend_edges(const TopoDS_Shape& input, TopoDS_Shape& r, HHist& h, double tol, bool any_surface = false);
static void   analytic_blend_faces(const TopoDS_Shape& input, TopoDS_Shape& r, HHist& h);
} // namespace

namespace {
// Offset surfaces that are planes or cylinders as those (OCCT's simple offset leaves Geom_OffsetSurface; Parasolid's
// offset of a plane or cylinder is one), parameters kept: each face's pcurves stay.
class OffsetsToElementary : public BRepTools_Modification
{
public:
  NCollection_DataMap<TopoDS_Shape, occ::handle<Geom_Surface>, TopTools_ShapeMapHasher> made;

  void prepare(const TopoDS_Shape& shape)
  {
    for (TopExp_Explorer x(shape, TopAbs_FACE); x.More(); x.Next())
    {
      const TopoDS_Face&                    f   = TopoDS::Face(x.Current());
      TopLoc_Location                       l;
      const occ::handle<Geom_OffsetSurface> off = occ::down_cast<Geom_OffsetSurface>(BRep_Tool::Surface(f, l));
      if (off.IsNull() || made.IsBound(f.Oriented(TopAbs_FORWARD)))
        continue;
      const occ::handle<Geom_Surface> eq = off->Surface();
      if (eq.IsNull() || !(eq->IsKind(STANDARD_TYPE(Geom_Plane)) || eq->IsKind(STANDARD_TYPE(Geom_CylindricalSurface))))
        continue;
      // (The same parameters: the pcurves carried over.)
      double u0, u1, v0, v1;
      BRepTools::UVBounds(f, u0, u1, v0, v1);
      bool same = true;
      for (const double a : {0.0, 0.5, 1.0})
        for (const double b : {0.0, 0.5, 1.0})
        {
          const double u = u0 + (u1 - u0) * a, v = v0 + (v1 - v0) * b;
          same = same && eq->Value(u, v).Distance(off->Value(u, v)) < 1e-9;
        }
      if (same)
        made.Bind(f.Oriented(TopAbs_FORWARD), eq);
    }
  }

  bool NewSurface(const TopoDS_Face& F, occ::handle<Geom_Surface>& S, TopLoc_Location& L, double& Tol, bool& RevWires, bool& RevFace) override
  {
    const TopoDS_Shape k = F.Oriented(TopAbs_FORWARD);
    if (!made.IsBound(k))
      return false;
    TopLoc_Location l;
    (void)BRep_Tool::Surface(F, l);
    S        = made(k);
    L        = l;
    Tol      = BRep_Tool::Tolerance(F);
    RevWires = false;
    RevFace  = false;
    return true;
  }
  bool NewCurve(const TopoDS_Edge&, occ::handle<Geom_Curve>&, TopLoc_Location&, double&) override { return false; }
  bool NewPoint(const TopoDS_Vertex&, gp_Pnt&, double&) override { return false; }
  bool NewCurve2d(const TopoDS_Edge& E, const TopoDS_Face& F, const TopoDS_Edge&, const TopoDS_Face&, occ::handle<Geom2d_Curve>& C, double& Tol) override
  {
    if (!made.IsBound(F.Oriented(TopAbs_FORWARD)))
      return false;
    double f = 0, l = 0;
    C = BRep_Tool::CurveOnSurface(E, F, f, l);
    if (C.IsNull())
      return false;
    Tol = BRep_Tool::Tolerance(E);
    return true;
  }
  bool NewParameter(const TopoDS_Vertex&, const TopoDS_Edge&, double&, double&) override { return false; }
  GeomAbs_Shape Continuity(const TopoDS_Edge& E, const TopoDS_Face& F1, const TopoDS_Face& F2, const TopoDS_Edge&, const TopoDS_Face&, const TopoDS_Face&) override
  {
    return BRep_Tool::Continuity(E, F1, F2);
  }
};

// `r`'s offset planes and cylinders made those, recorded in `h`; unchanged where that isn't valid.
static void elementary_offsets(TopoDS_Shape& r, HHist& h)
{
  occ::handle<OffsetsToElementary> m = new OffsetsToElementary();
  m->prepare(r);
  if (m->made.IsEmpty())
    return;
  BRepTools_Modifier mod(r, m);
  if (!mod.IsDone() || !BRepCheck_Analyzer(mod.ModifiedShape(r)).IsValid())
    return;
  const TopoDS_Shape out = mod.ModifiedShape(r);
  occ::handle<BRepTools_History> mh = new BRepTools_History();
  for (const TopAbs_ShapeEnum t : {TopAbs_FACE, TopAbs_EDGE, TopAbs_VERTEX})
    for (TopExp_Explorer x(r, t); x.More(); x.Next())
      if (!mod.ModifiedShape(x.Current()).IsSame(x.Current()))
        mh->AddModified(x.Current(), mod.ModifiedShape(x.Current()));
  if (h.IsNull())
    h = new BRepTools_History();
  h->Merge(mh);
  r = out;
}
} // namespace

bool thicken_direct(const TopoDS_Shape& sheet, double d, TopoDS_Shape& out, HHist& hist);

static OpOut thicken(const OcShape& s, double t1, double t2, bool exact_step)
{
  for (TopExp_Explorer x(s.shape, TopAbs_FACE); x.More(); x.Next())
    if (pinched_free_form(TopoDS::Face(x.Current())))
      fail_op("thicken: a face pinched to a point has no normal there");
  require_non_null(s.shape, "shape");
  // Parasolid refuses a side reaching a centre of curvature of a quadric or torus face (live errors-1123 th-cyl-in: an
  // r 4 boss thickened 6 mm in, "Failed to thicken all selections."); OCCT's offset turns it inside out.
  for (TopExp_Explorer x(s.shape, TopAbs_FACE); x.More(); x.Next())
  {
    const TopoDS_Face&        f = TopoDS::Face(x.Current());
    BRepAdaptor_Surface       a(f);
    const GeomAbs_SurfaceType k = a.GetType();
    if (k != GeomAbs_Cylinder && k != GeomAbs_Cone && k != GeomAbs_Sphere && k != GeomAbs_Torus)
      continue;
    const double rho = f.Orientation() == TopAbs_REVERSED ? -1.0 : 1.0;
    double       u0, u1, v0, v1;
    BRepTools::UVBounds(f, u0, u1, v0, v1);
    for (int i = 0; i <= 4; ++i)
      for (int j = 0; j <= 4; ++j)
      {
        BRepLProp_SLProps lp(a, u0 + (u1 - u0) * i / 4, v0 + (v1 - v0) * j / 4, 2, 1e-9);
        if (!lp.IsCurvatureDefined())
          continue;
        for (const double kappa : {lp.MinCurvature(), lp.MaxCurvature()})
          if (std::max(t1 * rho * kappa, -t2 * rho * kappa) >= 1 - 1e-9)
            fail_op("thicken: a side reaches a face's centre of curvature");
      }
  }
  if (std::getenv("NOSHAPE_DUMP_OPS"))
  {
    std::ostringstream p;
    p.precision(17);
    p << "thicken " << t1 << " " << t2 << (exact_step ? " exact" : " plain");
    dump_op("thicken", s.shape, {}, p.str());
  }
  const double total = t1 + t2;
  if (!(std::abs(total) > 1e-9))
    fail_invalid("thicken: total thickness must be non-zero");
  std::vector<TopoDS_Shape> args{s.shape};
  HHist                     hist;
  TopoDS_Shape              base = s.shape;
  // A closed surface (no free edges, e.g. a whole sphere) thickens into a
  // hollow solid: the outer and inner offsets bound it. The simple thicken
  // can't do that (it needs open boundaries for the side walls).
  {
    ShapeAncMap ef;
    TopExp::MapShapesAndAncestors(base, TopAbs_EDGE, TopAbs_FACE, ef);
    bool closed = ef.Extent() > 0 && solid_count_of(base) == 0;
    for (int i = 1; i <= ef.Extent() && closed; ++i)
      closed = BRep_Tool::Degenerated(TopoDS::Edge(ef.FindKey(i))) || ef(i).Extent() == 2 ||
               (ef(i).Extent() == 1 && BRep_Tool::IsClosed(TopoDS::Edge(ef.FindKey(i)), TopoDS::Face(ef(i).First())));
    if (closed)
    {
      auto offset = [&](double d, HHist& h) -> TopoDS_Shape {
        if (std::abs(d) < 1e-12)
          return base;
        BRepOffsetAPI_MakeOffsetShape off;
        off.PerformByJoin(base, d, 1e-7, BRepOffset_Skin, false, false, GeomAbs_Arc);
        if (!off.IsDone())
          fail_op("thicken failed (thickness too large for the surface's curvature?)");
        merge_into(h, history_of({base}, off));
        return off.Shape();
      };
      HHist        h;
      TopoDS_Shape a = offset(t1, h), b = offset(-t2, h);
      auto solid_from = [](const TopoDS_Shape& x) -> TopoDS_Shape {
        BRepBuilderAPI_MakeSolid ms;
        int                      shells = 0;
        for (TopExp_Explorer e(x, TopAbs_SHELL); e.More(); e.Next(), ++shells)
          ms.Add(TopoDS::Shell(e.Current()));
        if (shells == 0)
        {
          // Bare faces (the input surface itself): one shell of them.
          BRep_Builder bb;
          TopoDS_Shell sh;
          bb.MakeShell(sh);
          for (TopExp_Explorer e(x, TopAbs_FACE); e.More(); e.Next())
            bb.Add(sh, e.Current());
          ms.Add(sh);
        }
        if (!ms.IsDone())
          return TopoDS_Shape();
        TopoDS_Solid so = TopoDS::Solid(ms.Shape());
        BRepLib::OrientClosedSolid(so);
        return so;
      };
      TopoDS_Shape sa = solid_from(a), sb = solid_from(b);
      if (sa.IsNull() || sb.IsNull())
        fail_op("thicken failed");
      if (volume_props(sa).Mass() < volume_props(sb).Mass())
        std::swap(sa, sb);
      ShapeList    ca, cb;
      TopoDS_Shape r;
      HHist        ch;
      ca.Append(sa);
      cb.Append(sb);
      if (!quick_boolean(1, ca, cb, false, r, ch))
        fail_op("thicken failed");
      merge_into(h, ch);
      if (!BRepCheck_Analyzer(r).IsValid() || !(volume_props(r).Mass() > 0))
        fail_op("thicken failed");
      return make_result(args, r, h.get());
    }
  }
  // Faces meeting at an angle, thickened to one side (c2-surf-workshop-split's Thicken 1: a sheet with walls standing
  // round its hole): live's offsets meet where they cross; the simple offset keeps each face's whole, overlapping
  // (16022 mm3 against live's 14590). On its own copy: OCCT's offset changes its input.
  if ((std::abs(t1) < 1e-12 || std::abs(t2) < 1e-12) && has_sharp_inner_edge(base))
  {
    const OwnCopy  own(s);
    const OcShape& c = own.shape();
    TopoDS_Shape direct;
    HHist        direct_hist;
    if (thicken_direct(c.shape, std::abs(t1) > 1e-12 ? t1 : -t2, direct, direct_hist))
      return make_result({c.shape}, direct, direct_hist.get());
    // Not past a crease fading out along its edge: the offsets have nowhere to meet where its faces turn tangent, and
    // OCCT's intersection join ran 3.4 s to fail on c2-surf-workshop-singularities' Thicken - Successful (live 350 ms);
    // the simple thicken below makes it at once.
    if (!has_fading_crease(c.shape))
    {
      try
      {
        BRepOffset_MakeOffset mo;
        mo.Initialize(c.shape, std::abs(t1) > 1e-12 ? t1 : -t2, 1e-7, BRepOffset_Skin, false, false, GeomAbs_Intersection, true);
        mo.MakeOffsetShape();
        if (mo.IsDone() && solid_count_of(mo.Shape()) > 0 && BRepCheck_Analyzer(mo.Shape()).IsValid())
        {
          // (Its volume from the orienting: a second pass over a free-form solid cost 11 ms of c2-surf-workshop-split's
          // Thicken 1.)
          double             volume = 0;
          const TopoDS_Shape r      = orient_solids_outward(mo.Shape(), &volume);
          if (volume > 0)
            return make_result({c.shape}, r, history_of({c.shape}, mo).get());
        }
      }
      catch (const Standard_Failure&)
      {
      }
    }
  }
  // Both sides of a sheet whose faces meet at an angle (live sw405-thin-mid: a thin Sweep's 40 x 10 tube, Mid plane 5 mm,
  // 15000 mm3): each side built joined and the two fused, where the simple offsets overlap face by face (9486).
  if (std::abs(t1) > 1e-12 && std::abs(t2) > 1e-12 && has_sharp_inner_edge(base))
  {
    const OwnCopy  own(s);
    const OcShape& c = own.shape();
    TopoDS_Shape   out;
    HHist          h;
    auto           joined = [&]() {
      TopoDS_Shape a, b, fused;
      HHist        ha, hb, hf, hu;
      if (!thicken_direct(c.shape, t1, a, ha) || !thicken_direct(c.shape, -t2, b, hb))
        return false;
      ShapeList la, lb;
      la.Append(a);
      lb.Append(b);
      if (!quick_boolean(0, la, lb, false, fused, hf) || solid_count_of(fused) != 1)
        return false;
      h = new BRepTools_History;
      ShapeIMap subs;
      TopExp::MapShapes(c.shape, subs);
      for (int i = 1; i <= subs.Extent(); ++i)
        for (const HHist* side : {&ha, &hb})
        {
          if (side->IsNull())
            continue;
          for (const TopoDS_Shape& g : (*side)->Generated(subs(i)))
            h->AddGenerated(subs(i), g);
          for (const TopoDS_Shape& m : (*side)->Modified(subs(i)))
            h->AddModified(subs(i), m);
        }
      merge_into(h, hf);
      const TopoDS_Shape r = unify_shape(fused, hu);
      merge_into(h, hu);
      double volume = 0;
      out           = orient_solids_outward(r, &volume);
      return volume > 0 && BRepCheck_Analyzer(out).IsValid();
    };
    if (joined())
      return make_result({c.shape}, out, h.get());
  }
  if (std::abs(t2) > 1e-12)
  {
    BRepOffsetAPI_MakeOffsetShape off;
    off.PerformBySimple(base, -t2);
    if (!off.IsDone())
      fail_op("thicken: offset of the second side failed");
    merge_into(hist, history_of({base}, off));
    base = off.Shape();
  }
  BRepOffsetAPI_MakeThickSolid mk;
  mk.MakeThickSolidBySimple(base, total);
  if (!mk.IsDone())
    fail_op("thicken failed");
  merge_into(hist, history_of({base}, mk));
  // BRepOffsetAPI_MakeThickSolid may return an inside-out solid (negative
  // volume) depending on the face orientation and the offset sign: orient
  // every solid outward. Only orientations change, so sub-shape identities
  // (and therefore the history) stay valid.
  TopoDS_Shape r = orient_solids_outward(mk.Shape());
  // (Its offset edges approximated: lines and circles where they are, as live's (c2-surfaces-lofts-projected's
  // Thicken 1 of two cylinder strips); kept only if the solid stays as it was, outward and its volume. Only for a
  // sheet of planes and cylinders: on free-form ones the checks' accurate volumes are slow (thin_sweep_as_live). Not
  // for opThicken or sheet metal: the rebuilt edges' vertices have no history (c2-sm-tablet-stand's Sketch 3 lost
  // two vertices of the part).)
  bool elementary = true;
  for (TopExp_Explorer x(s.shape, TopAbs_FACE); x.More() && elementary; x.Next())
  {
    const GeomAbs_SurfaceType t = BRepAdaptor_Surface(TopoDS::Face(x.Current()), false).GetType();
    elementary = t == GeomAbs_Plane || t == GeomAbs_Cylinder;
  }
  TopoDS_Shape exact = r;
  HHist        exact_hist;
  if (elementary && exact_step)
  {
    elementary_offsets(exact, exact_hist);
    analytic_blend_faces(base, exact, exact_hist);
    analytic_blend_edges(base, exact, exact_hist, accurate(base), true);
  }
  if (!exact_hist.IsNull())
  {
    exact = orient_solids_outward(exact);
    GProp_GProps a, b;
    BRepGProp::VolumeProperties(r, a, 1e-9);
    BRepGProp::VolumeProperties(exact, b, 1e-9);
    if (BRepCheck_Analyzer(exact).IsValid() && a.Mass() > 0 && std::abs(a.Mass() - b.Mass()) <= 1e-5 * a.Mass())
    {
      merge_into(hist, exact_hist);
      r = exact;
    }
  }
  return make_result(args, r, hist.get());
}

OpOut op_thicken(const OcShape& s, double t1, double t2)
{
  return thicken(s, t1, t2, true);
}

OpOut op_thicken_plain(const OcShape& s, double t1, double t2)
{
  return thicken(s, t1, t2, false);
}

OpOut op_shell(const OcShape& solid_in, const OcShapeList& faces_in, double thickness, uint8_t join)
{
  // On its own copy: OCCT's offset changes its input (GUARD-SEGV-MALLOC-DEADLOCK).
  const OwnCopy     own(solid_in);
  const OcShape&    solid = own.shape();
  const OcShapeList faces = own.subs(faces_in);
  require_non_null(solid.shape, "solid");
  if (!(std::abs(thickness) > 1e-9))
    fail_invalid("shell thickness must be non-zero");
  check_faces_in(solid.shape, faces.items);
  const GeomAbs_JoinType    jt = join == 1 ? GeomAbs_Intersection : GeomAbs_Arc;
  std::vector<TopoDS_Shape> args{solid.shape};
  if (faces.items.empty())
  {
    // Closed hollow solid: offset the whole boundary, then subtract.
    BRepOffsetAPI_MakeOffsetShape off;
    off.PerformByJoin(solid.shape, thickness, 1e-6, BRepOffset_Skin, false, false, jt);
    if (!off.IsDone())
      fail_op("shell failed (thickness too large?)");
    TopoDS_Shape offs = off.Shape();
    for (TopExp_Explorer e(offs, TopAbs_SOLID); e.More(); e.Next())
    {
      TopoDS_Solid so = TopoDS::Solid(e.Current());
      BRepLib::OrientClosedSolid(so);
      offs = so;
      break;
    }
    HHist                hist = history_of(args, off);
    const TopoDS_Shape&  outer = thickness < 0 ? solid.shape : offs;
    const TopoDS_Shape&  inner = thickness < 0 ? offs : solid.shape;
    ShapeList            co, ci;
    TopoDS_Shape         r;
    HHist                ch;
    co.Append(outer);
    ci.Append(inner);
    if (!quick_boolean(1, co, ci, false, r, ch))
      fail_op("shell failed: the cut of the offset failed");
    hist->Merge(ch);
    return make_result(args, r, hist.get());
  }
  BRepOffsetAPI_MakeThickSolid mk;
  mk.MakeThickSolidByJoin(solid.shape, to_list(faces.items), thickness, 1e-6, BRepOffset_Skin,
                          false, false, jt);
  if (!mk.IsDone())
    fail_op("shell failed (thickness too large?)");
  HHist h = history_of(args, mk);
  return make_result(args, mk.Shape(), h.get());
}

// ---------------------------------------------------------------- fillet / chamfer
//
// `checked` blends must give a valid solid (Onshape never returns a broken
// part). OCCT fails, or returns an invalid solid, when a blend consumes a
// face exactly (radius = the face's width, e.g. R5 on every edge of a 10 mm
// block, or a chamfer as wide as the corner fillet it runs round); a blend a
// hair smaller (1e-7..1e-5 relative) succeeds, and the sliver faces it leaves
// are then removed. An input that is invalid already keeps OCCT's result.

// Closed and oriented: every edge bounds faces twice, once each way (a
// seam twice in its face). BRepCheck's topology-only pass cost 6 ms on live's
// 30-feature part.
bool closed_and_oriented(const TopoDS_Shape& r)
{
  NCollection_DataMap<TopoDS_Shape, std::pair<int, int>, TopTools_ShapeMapHasher> uses;
  for (TopExp_Explorer f(r, TopAbs_FACE); f.More(); f.Next())
    for (TopExp_Explorer e(f.Current(), TopAbs_EDGE); e.More(); e.Next())
    {
      if (BRep_Tool::Degenerated(TopoDS::Edge(e.Current())))
        continue;
      if (!uses.IsBound(e.Current()))
        uses.Bind(e.Current(), {0, 0});
      std::pair<int, int>& u = uses.ChangeFind(e.Current());
      ++u.first;
      u.second += e.Current().Orientation() == TopAbs_FORWARD ? 1 : e.Current().Orientation() == TopAbs_REVERSED ? -1 : 2;
    }
  for (decltype(uses)::Iterator it(uses); it.More(); it.Next())
    if (it.Value().first != 2 || it.Value().second != 0)
      return false;
  return true;
}

// An op's result checked where the op changed it (a blend's, a shell's) (REGEN-SPEED: the
// whole-part check cost more than the blend, 7.6 vs 5.9 ms a fillet on live's
// 30-feature part): its faces that aren't the input's in full (geometry,
// wires, edges, vertices: 3-5 of ~30 there), the whole shape only for
// closure and orientation. An input face kept as it is was the input's.
bool valid_changed(const TopoDS_Shape& input, const TopoDS_Shape& r)
{
  // (No face left: a round larger than the part took them all, live's "Failed to fillet selections.".)
  if (r.IsNull() || !TopExp_Explorer(r, TopAbs_FACE).More())
    return false;
  ShapeIMap old;
  TopExp::MapShapes(input, TopAbs_FACE, old);
  TopoDS_Compound changed;
  BRep_Builder    B;
  B.MakeCompound(changed);
  int n = 0;
  for (TopExp_Explorer e(r, TopAbs_FACE); e.More(); e.Next())
    if (!old.Contains(e.Current()))
    {
      B.Add(changed, e.Current());
      ++n;
    }
  if (!closed_and_oriented(r))
    return false;
  // In parallel for many faces (the pool's workers use this frame).
  BudgetHold hold;
  return n == 0 || BRepCheck_Analyzer(changed, true, n > 16).IsValid();
}


namespace {

// Builds one blend at `scale` x the requested sizes into (out, h); false if
// OCCT fails.
using BlendBuild = std::function<bool(double scale, TopoDS_Shape& out, HHist& h)>;

// Whether the last fillet built on this thread ran out of its bound of work (build_fillet_bounded).
static thread_local bool t_fillet_spent = false;

bool valid_shape(const TopoDS_Shape& s)
{
  if (s.IsNull() || !TopExp_Explorer(s, TopAbs_FACE).More())
    return false;
  // An edge or vertex as loose as a hundredth of the part is a blend gone wrong, not one to check: BRepCheck's
  // classification of its face segfaults on the pool's threads (CRASH-3388: a 4.8 mm edge on a 60 mm part).
  Bnd_Box box;
  BRepBndLib::Add(s, box);
  const double loose = box.IsVoid() ? 0 : 1e-2 * std::sqrt(box.SquareExtent());
  for (TopExp_Explorer x(s, TopAbs_EDGE); x.More() && loose > 0; x.Next())
    if (BRep_Tool::Tolerance(TopoDS::Edge(x.Current())) > loose)
      return false;
  for (TopExp_Explorer x(s, TopAbs_VERTEX); x.More() && loose > 0; x.Next())
    if (BRep_Tool::Tolerance(TopoDS::Vertex(x.Current())) > loose)
      return false;
  // In parallel: the check of a whole part after each blend cost more than
  // the blend (live's 30-feature part, REGEN-SPEED). Not left by a budget
  // mid-check (the pool's workers use this frame).
  BudgetHold hold;
  return BRepCheck_Analyzer(s, true, true).IsValid();
}

// valid_shape of `s` back at the part's own scale (a blend runs at the working scale, where a tolerance is a thousandth
// of the part's).
bool valid_unscaled(const TopoDS_Shape& s)
{
  const double k = working_scale();
  if (k == 1.0)
    return valid_shape(s);
  gp_Trsf t;
  t.SetScale(gp_Pnt(0, 0, 0), 1.0 / k);
  return valid_shape(BRepBuilderAPI_Transform(s, t, true).Shape());
}

// A planar face pinched to a strip narrower than `width` between two parallel line edges of its loops (a blend made a
// hair smaller than a face it consumes leaves one: c2-fan-blade-sweep's Fillet 3, the bottom bar's last 2e-10 m): the
// strip cut out of the face and the faces sewn again (the strip's two sides one edge), so the face is its pieces, as
// live's. The shape as it was where there is none or the repair doesn't come out a valid solid.
TopoDS_Shape without_necks(const TopoDS_Shape& s, double width, HHist& h)
{
  // (A blend's result is often a compound of its one solid.)
  TopoDS_Shape one;
  for (TopExp_Explorer e(s, TopAbs_SOLID); e.More(); e.Next())
  {
    if (!one.IsNull())
      return s;
    one = e.Current();
  }
  if (one.IsNull())
    return s;
  ShapeIMap faces;
  TopExp::MapShapes(one, TopAbs_FACE, faces);
  std::vector<TopoDS_Shape> pieces;
  HHist                     cutH;
  bool                      changed = false;
  for (int i = 1; i <= faces.Extent(); ++i)
  {
    const TopoDS_Face& f = TopoDS::Face(faces(i));
    BRepAdaptor_Surface fs(f, false);
    if (fs.GetType() != GeomAbs_Plane)
    {
      pieces.push_back(f);
      continue;
    }
    std::vector<std::pair<gp_Pnt, gp_Pnt>> lines;
    for (TopExp_Explorer e(f, TopAbs_EDGE); e.More(); e.Next())
    {
      BRepAdaptor_Curve c(TopoDS::Edge(e.Current()));
      if (c.GetType() == GeomAbs_Line)
        lines.push_back({c.Value(c.FirstParameter()), c.Value(c.LastParameter())});
    }
    TopoDS_Shape cutter;
    for (size_t a = 0; a < lines.size() && cutter.IsNull(); ++a)
      for (size_t b = a + 1; b < lines.size() && cutter.IsNull(); ++b)
      {
        const gp_Vec da(lines[a].first, lines[a].second), db(lines[b].first, lines[b].second);
        if (da.Magnitude() < 100 * width || db.Magnitude() < 100 * width || !da.IsParallel(db, 1e-9))
          continue;
        const gp_Dir d(da);
        const gp_Vec off = gp_Vec(lines[a].first, lines[b].first) - gp_Vec(d) * gp_Vec(lines[a].first, lines[b].first).Dot(gp_Vec(d));
        if (off.Magnitude() > width || off.Magnitude() < Precision::Confusion() * 1e-6)
          continue;
        auto along = [&](const gp_Pnt& p) { return gp_Vec(lines[a].first, p).Dot(gp_Vec(d)); };
        const double lo = std::max(std::min(along(lines[a].first), along(lines[a].second)), std::min(along(lines[b].first), along(lines[b].second)));
        const double hi = std::min(std::max(along(lines[a].first), along(lines[a].second)), std::max(along(lines[b].first), along(lines[b].second)));
        if (hi - lo < 100 * width)
          continue;
        // A neck leaves faces on either side; a face that is all strip is a sliver (without_slivers').
        GProp_GProps fp;
        BRepGProp::SurfaceProperties(f, fp);
        if (fp.Mass() < (hi - lo) * off.Magnitude() * 2 + 100 * width * width)
          continue;
        // The strip's rectangle, a little wider than it across (both its sides inside), exactly its length along.
        const gp_Dir across(off);
        const double pad = 2 * width;
        auto at = [&](double t, double u) { return lines[a].first.Translated(gp_Vec(d) * t + gp_Vec(across) * u); };
        BRepBuilderAPI_MakePolygon poly(at(lo, -pad), at(hi, -pad), at(hi, off.Magnitude() + pad), at(lo, off.Magnitude() + pad), true);
        BRepBuilderAPI_MakeFace rf(poly.Wire(), true);
        if (rf.IsDone())
          cutter = rf.Face();
      }
    if (cutter.IsNull())
    {
      pieces.push_back(f);
      continue;
    }
    BRepAlgoAPI_Cut cut(f, cutter);
    if (!cut.IsDone() || cut.HasErrors())
    {
      pieces.push_back(f);
      continue;
    }
    int n = 0;
    for (TopExp_Explorer e(cut.Shape(), TopAbs_FACE); e.More(); e.Next(), ++n)
      pieces.push_back(e.Current());
    merge_into(cutH, history_of({f, cutter}, cut));
    changed = changed || n > 0;
  }
  if (!changed)
    return s;
  BRepBuilderAPI_Sewing sew(std::max(10 * width, 1e-7));
  for (const TopoDS_Shape& f : pieces)
    sew.Add(f);
  sew.Perform();
  TopoDS_Shape shell;
  for (TopExp_Explorer e(sew.SewedShape(), TopAbs_SHELL); e.More(); e.Next())
  {
    if (!shell.IsNull())
      return s;
    shell = e.Current();
  }
  if (shell.IsNull() || !BRep_Tool::IsClosed(shell))
    return s;
  BRepBuilderAPI_MakeSolid ms(TopoDS::Shell(shell));
  if (!ms.IsDone())
    return s;
  TopoDS_Solid solid = ms.Solid();
  BRepLib::OrientClosedSolid(solid);
  // The new edges' curves stored on their plane pieces (computed on the fly otherwise, which a scaled copy lost:
  // isaac-ball 3c5c58's Fillet 1, a piece without its curves once scaled back).
  ShapeIMap old_edges;
  TopExp::MapShapes(s, TopAbs_EDGE, old_edges);
  for (TopExp_Explorer x(solid, TopAbs_FACE); x.More(); x.Next())
  {
    const TopoDS_Face& f = TopoDS::Face(x.Current());
    if (BRepAdaptor_Surface(f, false).GetType() != GeomAbs_Plane)
      continue;
    for (TopExp_Explorer e(f, TopAbs_EDGE); e.More(); e.Next())
      if (!old_edges.Contains(e.Current()))
      {
        BRepLib::BuildCurve3d(TopoDS::Edge(e.Current()));
        BRepLib::BuildPCurveForEdgeOnPlane(TopoDS::Edge(e.Current()), f);
      }
  }
  // (The strip's end edges, its width long, sewn to nothing: dropped. isaac-ball 3c5c58's Fillet 1, a full round across
  // a 9 mm face 1e-5 R narrower.)
  HHist dropH;
  if (!valid_shape(solid))
  {
    occ::handle<BRepTools_ReShape> rs = new BRepTools_ReShape;
    bool                           dropped = false;
    NCollection_IndexedDataMap<TopoDS_Shape, NCollection_List<TopoDS_Shape>, TopTools_ShapeMapHasher> ef;
    TopExp::MapShapesAndUniqueAncestors(solid, TopAbs_EDGE, TopAbs_FACE, ef);
    for (int i = 1; i <= ef.Extent(); ++i)
    {
      const TopoDS_Edge& e = TopoDS::Edge(ef.FindKey(i));
      if (!BRep_Tool::Degenerated(e))
        continue;
      bool on_planes = true;
      for (NCollection_List<TopoDS_Shape>::Iterator f(ef(i)); f.More(); f.Next())
        on_planes = on_planes && BRepAdaptor_Surface(TopoDS::Face(f.Value()), false).GetType() == GeomAbs_Plane;
      TopoDS_Vertex v0, v1;
      TopExp::Vertices(e, v0, v1);
      if (!on_planes || !v0.IsSame(v1))
        continue;
      rs->Remove(e);
      dropped = true;
    }
    if (dropped)
    {
      const TopoDS_Shape fixed = rs->Apply(solid);
      for (TopExp_Explorer x(fixed, TopAbs_SOLID); x.More(); x.Next())
      {
        solid = TopoDS::Solid(x.Current());
        dropH = rs->History();
        break;
      }
    }
  }
  if (!valid_shape(solid))
    return s;
  HHist sewH = new BRepTools_History();
  for (const TopoDS_Shape& f : pieces)
    for (TopAbs_ShapeEnum k : {TopAbs_FACE, TopAbs_EDGE, TopAbs_VERTEX})
    {
      ShapeIMap m;
      TopExp::MapShapes(f, k, m);
      for (int i = 1; i <= m.Extent(); ++i)
        if (sew.IsModifiedSubShape(m(i)))
        {
          const TopoDS_Shape r = sew.ModifiedSubShape(m(i));
          if (!r.IsNull() && !r.IsSame(m(i)) && BRepTools_History::IsSupportedType(r))
            sewH->AddModified(m(i), r);
        }
    }
  merge_into(h, cutH);
  merge_into(h, sewH);
  if (!dropH.IsNull())
    merge_into(h, dropH);
  return s.ShapeType() == TopAbs_SOLID ? TopoDS_Shape(solid) : compound_of({solid});
}

// `s` with every neck cut out (without_necks, again while one is found), its history merged into `h`; `s` itself
// where there is none.
static TopoDS_Shape without_all_necks(const TopoDS_Shape& s, double width, HHist& h)
{
  TopoDS_Shape cur = s;
  for (int i = 0; i < 8; ++i)
  {
    HHist              step;
    const TopoDS_Shape next = without_necks(cur, width, step);
    if (next.IsSame(cur))
      break;
    merge_into(h, step);
    cur = next;
  }
  return cur;
}

void merge_full_rounds(const TopoDS_Shape& input, TopoDS_Shape& r, HHist& h);

// A hair-smaller blend's result `r` (valid here) with its necks cut out, valid at the part's own scale; null where
// there is no neck or no such cut. Cut here first, else at the part's own scale and brought back (a plane piece of
// isaac-ball 3c5c58's Fillet 1, cut here, came out unorientable once scaled back).
static TopoDS_Shape necks_cut(const TopoDS_Shape& input, const TopoDS_Shape& r, double width, HHist& h)
{
  HHist              here;
  const TopoDS_Shape c = without_all_necks(r, width, here);
  if (c.IsSame(r))
    return {};
  if (valid_unscaled(c))
  {
    h = compose(input, h, here);
    return c;
  }
  const double k = working_scale();
  if (k == 1.0)
    return {};
  auto by = [](const TopoDS_Shape& x, double f) {
    gp_Trsf t;
    t.SetScale(gp_Pnt(0, 0, 0), f);
    BRepBuilderAPI_Transform tr(x, t, true);
    return std::make_pair(tr.Shape(), HHist(new BRepTools_History(to_list({x}), tr)));
  };
  const auto         down = by(r, 1.0 / k);
  HHist              own;
  const TopoDS_Shape u = without_all_necks(down.first, width / k, own);
  if (u.IsSame(down.first) || !valid_shape(u))
    return {};
  const auto up = by(u, k);
  if (!valid_unscaled(up.first))
    return {};
  h = compose(input, compose(input, compose(input, h, down.second), own), up.second);
  return up.first;
}

// Remove faces narrower than `width` (slivers left by a blend that almost
// consumes a face), composing the history (from `input`).
// On a copy: the fix widens the tolerances of edges and vertices the blend shares with its input, and the next retry
// ran on an invalid part (c2-impeller-loft's Fillet Flansch zum Stroemungskanal, then kept as OCCT's invalid round).
TopoDS_Shape without_slivers(const TopoDS_Shape& input, const TopoDS_Shape& s, double width, HHist& h)
{
  BRepBuilderAPI_Copy cp(s, true, false);
  carry_kept_marks(s, [&](const TopoDS_Shape& x) { return std::vector<TopoDS_Shape>{cp.ModifiedShape(x)}; });
  HHist               step = new BRepTools_History(to_list(std::vector<TopoDS_Shape>{s}), cp);
  ShapeFix_FixSmallFace fx;
  fx.Init(cp.Shape());
  fx.SetPrecision(width);
  fx.SetMaxTolerance(width * 10);
  fx.Perform();
  TopoDS_Shape r = fx.FixShape();
  if (!fx.Context().IsNull())
  {
    HHist rh = fx.Context()->History();
    if (!rh.IsNull())
      step->Merge(rh);
  }
  h = h.IsNull() ? step : compose(input, h, step);
  return r;
}

// `r` (one solid, its faces as built) repaired by OCCT's shape fix, `h` carried through its replacements: OCCT's fillet
// of a tangent chain through a vertex comes out inside out with a face's curves off its surface (c2-surf-intro's car
// Fillet 1, live's faces). Null where the fix doesn't give one valid solid of those faces.
static TopoDS_Shape repaired(const TopoDS_Shape& input, const TopoDS_Shape& r, HHist& h)
{
  ShapeIMap faces;
  TopExp::MapShapes(r, TopAbs_FACE, faces);
  Bnd_Box box;
  BRepBndLib::Add(r, box);
  if (box.IsVoid())
    return {};
  // (On a copy, as without_slivers: the fix changes edges and vertices `r` shares with `input`.)
  BRepBuilderAPI_Copy             cp(r, true, false);
  carry_kept_marks(r, [&](const TopoDS_Shape& x) { return std::vector<TopoDS_Shape>{cp.ModifiedShape(x)}; });
  occ::handle<ShapeFix_Shape>     fix = new ShapeFix_Shape(cp.Shape());
  occ::handle<ShapeBuild_ReShape> ctx = new ShapeBuild_ReShape;
  fix->SetContext(ctx);
  fix->SetMaxTolerance(1e-4 * std::sqrt(box.SquareExtent()));
  fix->Perform();
  const TopoDS_Shape s = fix->Shape();
  ShapeIMap          solids, fixed_faces;
  TopExp::MapShapes(s, TopAbs_SOLID, solids);
  TopExp::MapShapes(s, TopAbs_FACE, fixed_faces);
  if (solids.Extent() != 1 || fixed_faces.Extent() != faces.Extent())
    return {};
  GProp_GProps p;
  BRepGProp::VolumeProperties(s, p);
  if (p.Mass() <= 0 || !valid_shape(s))
    return {};
  HHist step = new BRepTools_History(to_list(std::vector<TopoDS_Shape>{r}), cp);
  step->Merge(ctx->History());
  h = h.IsNull() ? step : compose(input, h, step);
  return s;
}

// Runs `build` (see BlendBuild) with the fallbacks of checked blends; returns
// the result and its history relative to `input`.
std::pair<TopoDS_Shape, HHist> checked_blend(const TopoDS_Shape& input, const BlendBuild& build,
                                             bool checked, double size, const char* what, bool failed_already = false,
                                             const std::function<bool(bool)>& hopeless = {})
{
  TopoDS_Shape r;
  HHist        h;
  bool         ok = false, retry_built = false;
  try
  {
    const KernelTimer timer("blend.checked.first");
    // (Already built as it is and failed, at this very scale: OCCT would fail the same, the retries next.)
    t_fillet_spent = false;
    ok = !failed_already && build(1.0, r, h);
  }
  catch (const Standard_Failure&)
  {
    if (!checked)
      throw;
  }
  if (!checked)
  {
    if (!ok)
      fail_op(std::string(what) + " failed (radius too large or unsupported edge configuration)");
    return {r, h};
  }
  {
    const KernelTimer timer("blend.checked.valid");
    if (ok && valid_shape(r))
      return {r, h};
  }
  // A fillet that ran out of its work runs out again at the retries' scales (cli-suppress-segv's Fillet 5: 1.7 s of them).
  if (!ok && t_fillet_spent)
    fail_op(std::string(what) + " failed: out of work");
  // A round overlapping an unfilleted edge fails at the retries' scales too (c2-impeller-loft's flange fillets on its
  // tube's arcs: 1.0 s of them).
  if (!ok && hopeless && hopeless(false))
    fail_op(std::string(what) + " failed");
  if (!blend_retries())
    fail_op(std::string(what) + (ok ? " gave an invalid solid" : " failed"));
  // Inside out: the retries come out so too (c2-surf-intro's car Fillet 1: three of them, 300 ms), the repair first.
  if (const TopExp_Explorer solid(r, TopAbs_SOLID); ok && solid.More() && solid_inside_out(solid.Current()))
  {
    HHist hr = h;
    if (const TopoDS_Shape fixed = repaired(input, r, hr); !fixed.IsNull())
      return {fixed, hr};
  }
  // Smallest step that works (an L bracket's 5 mm walls filleted R2.5 all
  // round need 1e-5; volume error ~1e-6 relative).
  for (const double eps : {1e-7, 1e-6, 1e-5})
  {
    // (Built but invalid and overlapping an unfilleted edge: the first step alone, which can make it (CRASH-3151's
    // corner); the others didn't (c2-impeller-loft's Fillet Flansch zum Stroemungskanal: 212 ms).)
    if (eps > 1e-7 && hopeless && hopeless(!ok && !retry_built))
      fail_op(std::string(what) + " failed");
    const KernelTimer timer("blend.checked.retry");
    try
    {
      TopoDS_Shape r2;
      HHist        h2;
      if (build(1.0 - eps, r2, h2))
      {
        retry_built        = true;
        const double width = std::max(size * eps * 50, 1e-9);
        HHist        h3    = h2;
        TopoDS_Shape r3    = without_slivers(input, r2, width, h3);
        // A face this retry pinched to a neck: cut out, so the face is its pieces as live's, where that comes out valid
        // at the part's own scale (c2-fan-blade-sweep's 2e-10 m bridge, a self-overlapping face once scaled back). A
        // retry valid at the part's scale too is kept as it is, unless the cut lets a full round's two halves across a
        // strip merge (isaac-ball 3c5c58's Fillet 1, live two faces): cut anyway, rust-zero-solid-f197's Fillet 3 came
        // out with another B-rep and its Mirror 3 in four slivers.
        if (valid_shape(r3))
        {
          const bool         as_is = valid_unscaled(r3);
          HHist              hc    = h3;
          const TopoDS_Shape r4    = necks_cut(input, r3, width, hc);
          // (Nothing to cut and invalid at the part's scale: a retry's hair of an edge, below the part's tolerance,
          // crossing its wire (isaac's Fillet 4, a 1e-10 m edge): the next step.)
          if (r4.IsNull() && !as_is)
            continue;
          if (r4.IsNull())
            return {r3, h3};
          if (as_is)
          {
            TopoDS_Shape merged = r4;
            HHist        hm     = hc;
            merge_full_rounds(input, merged, hm);
            if (merged.IsSame(r4))
              return {r3, h3};
          }
          return {r4, hc};
        }
        const TopoDS_Shape r4 = without_necks(r3, width, h3);
        if (!r4.IsSame(r3))
          return {r4, h3};
        if (valid_shape(r2))
          return {r2, h2};
      }
    }
    catch (const Standard_Failure&)
    {
    }
  }
  if (ok)
  {
    HHist hr = h;
    if (const TopoDS_Shape fixed = repaired(input, r, hr); !fixed.IsNull())
      return {fixed, hr};
  }
  if (ok && !valid_shape(input))
    return {r, h};
  fail_op(std::string(what) + (ok ? " gave an invalid solid" : " failed"));
}

// History input -> output of two steps (BRepTools_History::Merge loses shapes
// Generated from shapes the first step Modified, e.g. a fillet face generated
// by an edge of a scaled copy).
HHist compose(const TopoDS_Shape& input, const HHist& h12, const HHist& h23)
{
  if (h23.IsNull())
    return h12;
  HHist r = new BRepTools_History();
  // Records the images of `y` (an image of `x` after step 1) after step 2;
  // false when `y` is removed.
  auto step2 = [&](const TopoDS_Shape& x, const TopoDS_Shape& y, bool generated) {
    // A removed shape (a filleted edge) can still have generated images.
    const ShapeList g = h23->Generated(y);
    for (ShapeList::Iterator it(g); it.More(); it.Next())
      r->AddGenerated(x, it.Value());
    if (h23->IsRemoved(y))
      return false;
    const ShapeList& m = h23->Modified(y);
    if (m.IsEmpty())
    {
      if (!y.IsSame(x))
        generated ? r->AddGenerated(x, y) : r->AddModified(x, y);
    }
    else
      for (ShapeList::Iterator it(m); it.More(); it.Next())
        generated ? r->AddGenerated(x, it.Value()) : r->AddModified(x, it.Value());
    return true;
  };
  for (TopAbs_ShapeEnum k : {TopAbs_FACE, TopAbs_EDGE, TopAbs_VERTEX})
  {
    ShapeIMap in;
    TopExp::MapShapes(input, k, in);
    for (int i = 1; i <= in.Extent(); ++i)
    {
      const TopoDS_Shape& x = in(i);
      if (!h12.IsNull() && h12->IsRemoved(x))
      {
        // Removed in step 1 (a filleted edge) but with generated images.
        const ShapeList g = h12->Generated(x);
        for (ShapeList::Iterator it(g); it.More(); it.Next())
          step2(x, it.Value(), true);
        r->Remove(x);
        continue;
      }
      const ShapeList m    = h12.IsNull() ? ShapeList() : h12->Modified(x);
      bool            live = false;
      if (m.IsEmpty())
        live = step2(x, x, false);
      else
        for (ShapeList::Iterator it(m); it.More(); it.Next())
          live = step2(x, it.Value(), false) || live;
      if (!h12.IsNull())
      {
        const ShapeList g = h12->Generated(x);
        for (ShapeList::Iterator it(g); it.More(); it.Next())
          step2(x, it.Value(), true);
      }
      if (!live && r->Modified(x).IsEmpty() && r->Generated(x).IsEmpty())
        r->Remove(x);
    }
  }
  return r;
}

// The input of a blend at the working scale (see set_working_scale): OCCT's
// blend algorithms use absolute approximation tolerances tuned for
// millimetre-sized parts and fail on the same part modelled in metres.
struct Scaled
{
  Scaled(const TopoDS_Shape& s, double k)
      : factor(k), input(s)
  {
    if (k == 1.0)
    {
      shape = s;
      return;
    }
    gp_Trsf t;
    t.SetScale(gp_Pnt(0, 0, 0), k);
    BRepBuilderAPI_Transform tr(s, t, true);
    shape = tr.Shape();
    to    = new BRepTools_History(to_list({s}), tr);
    carry_kept_marks(s, [&](const TopoDS_Shape& x) { return std::vector<TopoDS_Shape>{tr.ModifiedShape(x)}; });
  }
  // Image of a sub-shape of the input in the scaled shape.
  TopoDS_Shape image(const TopoDS_Shape& x) const
  {
    if (to.IsNull())
      return x;
    const ShapeList& m = to->Modified(x);
    return m.IsEmpty() ? x : m.First();
  }
  // Result of the scaled operation, back at the input's scale, with the
  // history from the input.
  OpOut finish(const TopoDS_Shape& r, const HHist& h) const
  {
    if (to.IsNull())
      return make_result({input}, r, h.get());
    auto [out, all] = unscaled(r, h);
    return make_result({input}, out, all.get());
  }
  // The same as a shape and history (`h` non-null).
  std::pair<TopoDS_Shape, HHist> unscaled(const TopoDS_Shape& r, const HHist& h) const
  {
    if (to.IsNull())
      return {r, h};
    gp_Trsf t;
    t.SetScale(gp_Pnt(0, 0, 0), 1.0 / factor);
    BRepBuilderAPI_Transform tr(r, t, true);
    carry_kept_marks(r, [&](const TopoDS_Shape& x) { return std::vector<TopoDS_Shape>{tr.ModifiedShape(x)}; });
    HHist back = new BRepTools_History(to_list({r}), tr);
    return {tr.Shape(), compose(input, compose(input, to, h), back)};
  }
  double       factor;
  TopoDS_Shape input, shape;
  HHist        to;
};

// A checked blend tries the input as it is first (the common case: no
// copies, results identical to an unchecked blend); only when OCCT fails or
// gives an invalid solid does it run at the working scale with the fallbacks.
// `make(sc)` returns the BlendBuild for the input scaled by `sc`.
using MakeBuild = std::function<BlendBuild(const Scaled& sc)>;


// The faces of `s` whose surfaces are of `type` (as BRepAdaptor_Surface reads them, without its parameter bounds: an
// adaptor for each edge's two faces, the finishing passes' old way, took 0.3-0.8 s a blend on a user's parts).
static ShapeIMap faces_of_type(const TopoDS_Shape& s, GeomAbs_SurfaceType type)
{
  ShapeIMap out;
  for (TopExp_Explorer x(s, TopAbs_FACE); x.More(); x.Next())
  {
    const occ::handle<Geom_Surface> g = BRep_Tool::Surface(TopoDS::Face(x.Current()));
    if (!g.IsNull() && GeomAdaptor_Surface(g).GetType() == type)
      out.Add(x.Current());
  }
  return out;
}

// Round blends that met across the face between them (live W1: R2 on both top edges of a 4 mm rib "consumes the
// rib top": one half-cylinder, 10 faces): OCCT's (made a hair smaller, the face between removed) are two cylinders
// whose axes are 1e-7 apart; such neighbours, one radius on one axis, merged into one face. Only the edges between
// them go: every other edge is kept, and so is an intentional split (`kept_edge`: c2-fan-blade-sweep's thread band
// on a boss, which Chamfer 2 lost).
void merge_full_rounds(const TopoDS_Shape& input, TopoDS_Shape& r, HHist& h)
{
  const KernelTimer timer("blend.full_rounds");
  ShapeIMap         rounds = faces_of_type(r, GeomAbs_Cylinder);
  const ShapeIMap   tori   = faces_of_type(r, GeomAbs_Torus);
  for (int i = 1; i <= tori.Extent(); ++i)
    rounds.Add(tori(i));
  if (rounds.Extent() < 2)
    return;
  // One radius (two for a torus) on one axis, either way along it: one surface.
  auto same_round = [](const BRepAdaptor_Surface& a, const BRepAdaptor_Surface& b) {
    if (a.GetType() == GeomAbs_Cylinder && b.GetType() == GeomAbs_Cylinder)
    {
      // (Axes up to 5e-5 R apart: a round made 1e-5 smaller across a strip leaves its two halves 2e-5 R apart,
      // isaac-ball 3c5c58's Fillet 1.)
      const gp_Cylinder ca = a.Cylinder(), cb = b.Cylinder();
      const double      ra = ca.Radius();
      return std::abs(ra - cb.Radius()) <= 1e-6 * ra && ca.Axis().IsParallel(cb.Axis(), 1e-9) && gp_Lin(ca.Axis()).Distance(cb.Location()) <= 5e-5 * ra;
    }
    if (a.GetType() == GeomAbs_Torus && b.GetType() == GeomAbs_Torus)
    {
      // (Either way along it: a rounded end's two halves, one from each side, their centres 1e-9 apart; skasm's
      // asm-config-assembly Arm Cover, live one face.)
      const gp_Torus ta = a.Torus(), tb = b.Torus();
      const double   ra = ta.MinorRadius();
      return std::abs(ra - tb.MinorRadius()) <= 1e-6 * ra && std::abs(ta.MajorRadius() - tb.MajorRadius()) <= 1e-6 * ra && ta.Axis().IsParallel(tb.Axis(), 1e-9) &&
             ta.Location().Distance(tb.Location()) <= 1e-6 * ra;
    }
    return false;
  };
  ShapeAncMap ef;
  TopExp::MapShapesAndAncestors(r, TopAbs_EDGE, TopAbs_FACE, ef);
  occ::handle<BRepTools_ReShape> rs = new BRepTools_ReShape();
  ShapeIMap                      done;
  for (int i = 1; i <= ef.Extent(); ++i)
  {
    const ShapeList& fs = ef(i);
    if (fs.Extent() != 2 || fs.First().IsSame(fs.Last()) || done.Contains(fs.First()) || done.Contains(fs.Last()) || !rounds.Contains(fs.First()) || !rounds.Contains(fs.Last()) || kept_edge(ef.FindKey(i)))
      continue;
    const TopoDS_Face   fa = TopoDS::Face(fs.First()), fb = TopoDS::Face(fs.Last());
    BRepAdaptor_Surface a(fa), b(fb);
    if (!same_round(a, b))
      continue;
    const double ra = a.GetType() == GeomAbs_Torus ? a.Torus().MinorRadius() : a.Cylinder().Radius();
    // Two tori only where they meet along a circle about their axis, as two halves of a full round do (a round's
    // pieces OCCT split across the tube, pipeflange-steven's, are true_ball_over_rims's).
    if (a.GetType() == GeomAbs_Torus)
    {
      const gp_Ax1      ax = a.Torus().Axis();
      BRepAdaptor_Curve c(TopoDS::Edge(ef.FindKey(i)));
      bool              parallel = true;
      double            h0 = 0, r0 = 0;
      for (int k = 0; k <= 4 && parallel; ++k)
      {
        const gp_Vec d(ax.Location(), c.Value(c.FirstParameter() + (c.LastParameter() - c.FirstParameter()) * k / 4));
        const double h = d.Dot(gp_Vec(ax.Direction())), rr = (d - gp_Vec(ax.Direction()) * h).Magnitude();
        if (k == 0)
        {
          h0 = h;
          r0 = rr;
        }
        parallel = std::abs(h - h0) <= 1e-6 * ra && std::abs(rr - r0) <= 1e-6 * ra;
      }
      if (!parallel)
        continue;
    }
    // One face on a's cylinder bounded by both faces' other edges.
    occ::handle<NCollection_HSequence<TopoDS_Shape>> es = new NCollection_HSequence<TopoDS_Shape>(), ws;
    for (const TopoDS_Face& f : {fa, fb})
      for (TopExp_Explorer x(f, TopAbs_EDGE); x.More(); x.Next())
        if (!x.Current().IsSame(ef.FindKey(i)))
          es->Append(x.Current());
    ShapeAnalysis_FreeBounds::ConnectEdgesToWires(es, 1e-6 * ra, false, ws);
    if (ws->Length() != 1)
      continue;
    // On a's surface, else b's (a torus's loop can come out reversed on one: an invalid face).
    auto on = [&](const TopoDS_Face& f) -> TopoDS_Face {
      BRepBuilderAPI_MakeFace mf(BRep_Tool::Surface(f), TopoDS::Wire(ws->Value(1)), true);
      if (!mf.IsDone())
        return {};
      ShapeFix_Face fix(mf.Face());
      fix.FixOrientation();
      fix.Perform();
      TopoDS_Face m = fix.Face();
      m.Orientation(f.Orientation());
      return BRepCheck_Analyzer(m).IsValid() ? m : TopoDS_Face();
    };
    TopoDS_Face merged = on(fa);
    if (merged.IsNull())
      merged = on(fb);
    if (merged.IsNull())
      continue;
    rs->Replace(fa, merged);
    rs->Remove(fb);
    done.Add(fa);
    done.Add(fb);
  }
  if (done.IsEmpty())
    return;
  const TopoDS_Shape out = rs->Apply(r);
  if (!valid_shape(out))
    return;
  HHist step = rs->History();
  // (Each removed face lives on in the merged one.)
  for (int i = 1; i <= done.Extent(); i += 2)
    step->AddModified(done(i + 1), rs->Value(done(i)));
  r = out;
  h = compose(input, h, step);
}

// A corner's two vertex blends of one sphere (R on every edge of a block as high as 2R: live 1830's Fillet Everything
// has one face a corner; OCCT's are two, their centres 1e-9 apart, each with a pole edge): one face on a's sphere,
// built in its parameters (the other edges' curves on it, a new pole edge wherever the boundary passes a pole), so
// the edges it shares with other faces keep their curves there. Kept when the solid stays valid, its volume the same.
static void merge_corner_spheres(const TopoDS_Shape& input, TopoDS_Shape& r, HHist& h)
{
  if (legacy_topology())
    return;
  const KernelTimer timer("blend.corner_spheres");
  // The sphere faces, by their surfaces (an adaptor per edge's faces took 0.3-0.8 s on a user's chamfered parts, which
  // have none).
  const ShapeIMap spheres = faces_of_type(r, GeomAbs_Sphere);
  if (spheres.Extent() < 2)
    return;
  ShapeAncMap ef;
  TopExp::MapShapesAndAncestors(r, TopAbs_EDGE, TopAbs_FACE, ef);
  occ::handle<BRepTools_ReShape> rs = new BRepTools_ReShape();
  ShapeIMap                      done;
  BRep_Builder                   bb;
  for (int i = 1; i <= ef.Extent(); ++i)
  {
    const ShapeList& fs = ef(i);
    if (fs.Extent() != 2 || fs.First().IsSame(fs.Last()) || done.Contains(fs.First()) || done.Contains(fs.Last()) || !spheres.Contains(fs.First()) || !spheres.Contains(fs.Last()))
      continue;
    const TopoDS_Face   fa = TopoDS::Face(fs.First()), fb = TopoDS::Face(fs.Last());
    BRepAdaptor_Surface a(fa), b(fb);
    if (a.GetType() != GeomAbs_Sphere || b.GetType() != GeomAbs_Sphere)
      continue;
    const gp_Sphere sa = a.Sphere(), sb = b.Sphere();
    const double    ra = sa.Radius();
    if (std::abs(ra - sb.Radius()) > 1e-6 * ra || sa.Location().Distance(sb.Location()) > 1e-6 * ra)
      continue;
    occ::handle<NCollection_HSequence<TopoDS_Shape>> es = new NCollection_HSequence<TopoDS_Shape>();
    for (const TopoDS_Face& f : {fa, fb})
      for (TopExp_Explorer x(f, TopAbs_EDGE); x.More(); x.Next())
        if (!x.Current().IsSame(ef.FindKey(i)) && !BRep_Tool::Degenerated(TopoDS::Edge(x.Current())))
          es->Append(x.Current());
    // The edges in a loop, each from where the one before ends.
    std::vector<TopoDS_Edge> loop;
    {
      std::vector<TopoDS_Edge> left;
      for (int k = 1; k <= es->Length(); ++k)
        left.push_back(TopoDS::Edge(es->Value(k)));
      TopoDS_Vertex at;
      while (!left.empty())
      {
        size_t k = 0;
        if (!at.IsNull())
          while (k < left.size() && !TopExp::FirstVertex(left[k]).IsSame(at) && !TopExp::LastVertex(left[k]).IsSame(at))
            ++k;
        if (k == left.size())
          break;
        TopoDS_Edge e = TopoDS::Edge(left[k].Oriented(TopAbs_FORWARD));
        if (!at.IsNull() && !TopExp::FirstVertex(e).IsSame(at))
          e.Reverse();
        at = TopExp::LastVertex(e, true);
        loop.push_back(e);
        left.erase(left.begin() + k);
      }
      if (loop.size() != (size_t)es->Length() || !TopExp::FirstVertex(loop.front(), true).IsSame(at))
        continue;
    }
    TopLoc_Location                 loc;
    const occ::handle<Geom_Surface> surf = BRep_Tool::Surface(fa, loc);
    const double                    tol  = std::max(1e-7 * ra, Precision::Confusion());
    TopoDS_Face                     nf;
    bb.MakeFace(nf, surf, loc, BRep_Tool::Tolerance(fa));
    // Each edge's curve on the sphere, in the wire's order, moved by whole turns onto the one before.
    struct Piece
    {
      TopoDS_Edge               e;
      occ::handle<Geom2d_Curve> c;
      double                    a, b;
      gp_Pnt2d                  p0, p1;
      TopoDS_Vertex             v1;
    };
    std::vector<Piece> pieces;
    bool               ok = true;
    for (const TopoDS_Edge& e : loop)
    {
      Piece                         p;
      p.e                           = e;
      TopLoc_Location               el;
      const occ::handle<Geom_Curve> c = BRep_Tool::Curve(p.e, el, p.a, p.b);
      if (c.IsNull())
      {
        ok = false;
        break;
      }
      const occ::handle<Geom_Curve> cl = occ::down_cast<Geom_Curve>(c->Transformed(loc.Transformation().Inverted().Multiplied(el.Transformation())));
      double                        reached = tol;
      p.c                                   = GeomProjLib::Curve2d(cl, p.a, p.b, surf, reached);
      if (p.c.IsNull())
      {
        ok = false;
        break;
      }
      const bool rev = p.e.Orientation() == TopAbs_REVERSED;
      p.p0           = p.c->Value(rev ? p.b : p.a);
      p.p1           = p.c->Value(rev ? p.a : p.b);
      p.v1           = TopExp::LastVertex(p.e, true);
      if (!pieces.empty())
      {
        const double k = std::round((pieces.back().p1.X() - p.p0.X()) / (2 * M_PI));
        if (k != 0)
        {
          p.c  = occ::down_cast<Geom2d_Curve>(p.c->Translated(gp_Vec2d(2 * M_PI * k, 0)));
          p.p0 = p.c->Value(rev ? p.b : p.a);
          p.p1 = p.c->Value(rev ? p.a : p.b);
        }
      }
      pieces.push_back(p);
    }
    if (!ok || pieces.size() < 2)
      continue;
    // (The last end and the first start may be a turn apart too: then the first pieces come round once more.)
    TopoDS_Wire w;
    bb.MakeWire(w);
    for (size_t k = 0; k < pieces.size() && ok; ++k)
    {
      Piece& p = pieces[k];
      bb.UpdateEdge(p.e, p.c, nf, std::max(BRep_Tool::Tolerance(p.e), tol));
      bb.Add(w, p.e);
      const gp_Pnt2d next = pieces[(k + 1) % pieces.size()].p0;
      // (In radians: 1e-6 of the radius.)
      if (p.p1.Distance(next) <= 1e-6)
        continue;
      // Only at a pole (v = ±π/2) may the boundary jump: there a pole edge runs between the two.
      if (std::abs(std::abs(p.p1.Y()) - M_PI / 2) > 1e-6 || std::abs(next.Y() - p.p1.Y()) > 1e-6)
      {
        ok = false;
        break;
      }
      TopoDS_Edge pole;
      bb.MakeEdge(pole);
      bb.Degenerated(pole, true);
      const double              du = next.X() - p.p1.X();
      occ::handle<Geom2d_Line> l  = new Geom2d_Line(p.p1, gp_Dir2d(du > 0 ? 1 : -1, 0));
      bb.UpdateEdge(pole, l, nf, tol);
      bb.Range(pole, 0, std::abs(du));
      TopoDS_Vertex v = p.v1;
      bb.Add(pole, v.Oriented(TopAbs_FORWARD));
      bb.Add(pole, v.Oriented(TopAbs_REVERSED));
      bb.Add(w, pole);
    }
    if (!ok)
      continue;
    w.Closed(true);
    bb.Add(nf, w);
    // Material on the wire's left: a negative area means the other way round.
    GProp_GProps gp;
    BRepGProp::SurfaceProperties(nf, gp);
    if (gp.Mass() < 0)
    {
      TopoDS_Face again;
      bb.MakeFace(again, surf, loc, BRep_Tool::Tolerance(fa));
      bb.Add(again, w.Reversed());
      nf = again;
    }
    // Facing as a did.
    BRepAdaptor_Surface na(nf);
    gp_Pnt              pa, pn;
    gp_Vec              ua, va, un, vn;
    a.D1(0.5 * (a.FirstUParameter() + a.LastUParameter()), 0.5 * (a.FirstVParameter() + a.LastVParameter()), pa, ua, va);
    const gp_Vec out_a = ua.Crossed(va) * (fa.Orientation() == TopAbs_REVERSED ? -1.0 : 1.0);
    const gp_Vec out_n = gp_Vec(sa.Location(), pa) * (na.Sphere().Direct() ? 1.0 : -1.0);
    TopoDS_Face  merged = nf;
    merged.Orientation(out_a.Dot(out_n) >= 0 ? TopAbs_FORWARD : TopAbs_REVERSED);
    rs->Replace(fa, merged);
    rs->Remove(fb);
    done.Add(fa);
    done.Add(fb);
  }
  if (done.IsEmpty())
    return;
  const TopoDS_Shape out = rs->Apply(r);
  if (!BRepCheck_Analyzer(out).IsValid())
    return;
  GProp_GProps g0, g1;
  BRepGProp::VolumeProperties(r, g0);
  BRepGProp::VolumeProperties(out, g1);
  // (Half of each corner now on the other's sphere, 1e-9 of a metre off: 3e-8 of the volume. A face turned
  // inside out would change it by much more.)
  if (std::abs(g0.Mass() - g1.Mass()) > 1e-6 * std::abs(g0.Mass()))
    return;
  HHist step = rs->History();
  for (int i = 1; i <= done.Extent(); i += 2)
    step->AddModified(done(i + 1), rs->Value(done(i)));
  r = out;
  h = compose(input, h, step);
}

// A blend's edges split where nothing ends (a vertex of only two lines, one line, between the same two faces: the
// chamfered groove of dx's bracket03-mattie, live 58/136/80 to OCCT's 58/144/88) joined into one edge. Not at a
// vertex made to stay: live keeps a loft profile's line halves (c2-hunting-knife's Fillet 8, 15/37/25).
static void join_split_lines(const TopoDS_Shape& input, TopoDS_Shape& r, HHist& h)
{
  if (legacy_topology())
    return;
  const KernelTimer timer("blend.join_lines");
  ShapeAncMap       ve, ef;
  TopExp::MapShapesAndUniqueAncestors(r, TopAbs_VERTEX, TopAbs_EDGE, ve);
  TopExp::MapShapesAndUniqueAncestors(r, TopAbs_EDGE, TopAbs_FACE, ef);
  auto kept = [&](const ShapeList& es) {
    for (const TopoDS_Shape& e : es)
      if (!kept_ends(e))
        return false;
    return true;
  };
  bool any = false;
  for (int i = 1; i <= ve.Extent() && !any; ++i)
  {
    const ShapeList& es = ve(i);
    if (es.Extent() != 2 || kept(es))
      continue;
    const TopoDS_Edge a = TopoDS::Edge(es.First()), b = TopoDS::Edge(es.Last());
    BRepAdaptor_Curve ca(a), cb(b);
    if (ca.GetType() != GeomAbs_Line || cb.GetType() != GeomAbs_Line || !ca.Line().Direction().IsParallel(cb.Line().Direction(), 1e-9) ||
        ca.Line().Distance(cb.Line().Location()) > Precision::Confusion())
      continue;
    const ShapeList *fa = ef.Seek(a), *fb = ef.Seek(b);
    any = fa != nullptr && fb != nullptr && fa->Extent() == 2 && fb->Extent() == 2 &&
          ((fa->First().IsSame(fb->First()) && fa->Last().IsSame(fb->Last())) || (fa->First().IsSame(fb->Last()) && fa->Last().IsSame(fb->First())));
  }
  if (!any)
    return;
  // (On a copy: UnifySameDomain changes its input's shared edges.)
  BRepBuilderAPI_Copy          cp(r, true, false);
  carry_kept_marks(r, [&](const TopoDS_Shape& x) { return std::vector<TopoDS_Shape>{cp.ModifiedShape(x)}; });
  ShapeUpgrade_UnifySameDomain u(cp.Shape(), true, false, false);
  keep_marked_edges(u, cp.Shape());
  u.Build();
  if (u.Shape().IsSame(cp.Shape()) || !BRepCheck_Analyzer(u.Shape()).IsValid())
    return;
  carry_kept_marks(cp.Shape(), u);
  HHist step = new BRepTools_History(to_list(std::vector<TopoDS_Shape>{r}), cp);
  step->Merge(u.History());
  r = u.Shape();
  h = compose(input, h, step);
}

// A sub-shape's tolerance set (BRep_Builder's updates only raise it).
static void set_tolerance(const TopoDS_Shape& x, double t)
{
  if (x.ShapeType() == TopAbs_VERTEX)
    occ::down_cast<BRep_TVertex>(x.TShape())->Tolerance(t);
  else if (x.ShapeType() == TopAbs_EDGE)
    occ::down_cast<BRep_TEdge>(x.TShape())->Tolerance(t);
  else if (x.ShapeType() == TopAbs_FACE)
    occ::down_cast<BRep_TFace>(x.TShape())->Tolerance(t);
}

// OCCT's blend in metres leaves its approximation tolerance (1e-4: 0.1 mm) on the edges, vertices and faces it makes;
// they get what they need instead (shell-hang: Chamfer 4's 0.1 mm vertices made every later Shell's slab fuse come
// out broken). Returns the largest tolerance a new vertex needs (its distance to the curves ending at it, on the
// edges and on the faces). The input's own sub-shapes, shared with it, never change. Where a new vertex needs more than
// `limit` (OCCT's corners really that far off: tighter edges there change later operations, qa's askew head bolt) or a
// vertex of the input's would: the result as it was, and infinity.
// 1e-5 of a part's size: how far a blend's corner may be from where it should be for its tolerances to be tightened.
static double accurate(const TopoDS_Shape& part)
{
  Bnd_Box box;
  BRepBndLib::Add(part, box);
  return box.IsVoid() ? 0 : 1e-5 * std::sqrt(box.SquareExtent());
}

static double tighten_new_tolerances(const TopoDS_Shape& input, const TopoDS_Shape& r, double limit)
{
  ShapeIMap old;
  for (TopAbs_ShapeEnum k : {TopAbs_FACE, TopAbs_EDGE, TopAbs_VERTEX})
    TopExp::MapShapes(input, k, old);
  std::vector<std::pair<TopoDS_Shape, double>> was;
  auto keep = [&](const TopoDS_Shape& x, double t) { was.emplace_back(x, t); };
  ShapeAnalysis_Edge sae;
  for (TopExp_Explorer x(r, TopAbs_FACE); x.More(); x.Next())
    if (!old.Contains(x.Current()) && std::none_of(was.begin(), was.end(), [&](const auto& w) { return w.first.IsSame(x.Current()); }))
    {
      keep(x.Current(), BRep_Tool::Tolerance(TopoDS::Face(x.Current())));
      set_tolerance(x.Current(), Precision::Confusion());
    }
  ShapeIMap edges;
  TopExp::MapShapes(r, TopAbs_EDGE, edges);
  for (int i = 1; i <= edges.Extent(); ++i)
  {
    const TopoDS_Edge& e = TopoDS::Edge(edges(i));
    if (old.Contains(e))
      continue;
    keep(e, BRep_Tool::Tolerance(e));
    double dev = 0;
    if (!BRep_Tool::Degenerated(e))
      sae.CheckSameParameter(e, dev);
    set_tolerance(e, std::max(dev, Precision::Confusion()));
  }
  // Each vertex at a new edge: its distance to that edge's ends (3D curve and pcurves), the edge's tolerance.
  ShapeAncMap vef, eff;
  TopExp::MapShapesAndUniqueAncestors(r, TopAbs_VERTEX, TopAbs_EDGE, vef);
  TopExp::MapShapesAndUniqueAncestors(r, TopAbs_EDGE, TopAbs_FACE, eff);
  double worst = 0;
  bool   past_old = false;
  for (int i = 1; i <= vef.Extent(); ++i)
  {
    const TopoDS_Vertex& v = TopoDS::Vertex(vef.FindKey(i));
    const gp_Pnt         p = BRep_Tool::Pnt(v);
    double               need = Precision::Confusion();
    bool                 touched = !old.Contains(v);
    for (ShapeList::Iterator it(vef(i)); it.More(); it.Next())
    {
      const TopoDS_Edge& e = TopoDS::Edge(it.Value());
      if (old.Contains(e))
      {
        need = std::max(need, BRep_Tool::Tolerance(e));
        continue;
      }
      touched = true;
      need    = std::max(need, BRep_Tool::Tolerance(e));
      if (BRep_Tool::Degenerated(e))
        continue;
      const double t = BRep_Tool::Parameter(v, e);
      double       f, l;
      if (const occ::handle<Geom_Curve> c = BRep_Tool::Curve(e, f, l); !c.IsNull())
        need = std::max(need, c->Value(t).Distance(p));
      if (const int k = eff.FindIndex(e); k > 0)
        for (ShapeList::Iterator ft(eff(k)); ft.More(); ft.Next())
        {
          const TopoDS_Face&               face = TopoDS::Face(ft.Value());
          const occ::handle<Geom2d_Curve>  pc   = BRep_Tool::CurveOnSurface(e, face, f, l);
          const occ::handle<Geom_Surface>  surf = BRep_Tool::Surface(face);
          if (!pc.IsNull() && !surf.IsNull())
          {
            const gp_Pnt2d uv = pc->Value(BRep_Tool::Parameter(v, e, face));
            need              = std::max(need, surf->Value(uv.X(), uv.Y()).Distance(p));
          }
        }
    }
    if (!touched)
      continue;
    if (old.Contains(v))
    {
      past_old = past_old || need > BRep_Tool::Tolerance(v) * (1 + 1e-9);
      continue;
    }
    keep(v, BRep_Tool::Tolerance(v));
    set_tolerance(v, need);
    worst = std::max(worst, need);
  }
  if (!past_old && worst <= limit && valid_changed(input, r))
    return worst;
  for (const auto& [x, t] : was)
    set_tolerance(x, t);
  return std::numeric_limits<double>::infinity();
}

// A blend's edges between faces made analytic (OCCT's approximations kept from the B-spline faces) that are lines or
// circles within `tol`: rebuilt exact, as Parasolid's (asm-suspension's Joint 805e29 Fillet 1: r 40 between parallel
// cylinders, live's lines along them and circles on the end planes). Kept only when the solid stays valid and its volume
// the same.
static void analytic_blend_edges(const TopoDS_Shape& input, TopoDS_Shape& r, HHist& h, double tol, bool any_surface)
{
  ShapeIMap old;
  TopExp::MapShapes(input, TopAbs_EDGE, old);
  ShapeAncMap ef;
  TopExp::MapShapesAndAncestors(r, TopAbs_EDGE, TopAbs_FACE, ef);
  occ::handle<BRepTools_ReShape> rs  = new BRepTools_ReShape();
  bool                           any = false;
  for (int i = 1; i <= ef.Extent(); ++i)
  {
    const TopoDS_Edge e = TopoDS::Edge(ef.FindKey(i).Oriented(TopAbs_FORWARD));
    if (old.Contains(e) || BRep_Tool::Degenerated(e) || ef(i).Extent() != 2)
      continue;
    const GeomAbs_CurveType type = BRepAdaptor_Curve(e).GetType();
    // (Thicken's offset edges may be offset curves: fitted first.)
    const bool fit = any_surface && (type == GeomAbs_OffsetCurve || type == GeomAbs_OtherCurve);
    if (type != GeomAbs_BSplineCurve && type != GeomAbs_BezierCurve && !fit)
      continue;
    // (Thicken's offset faces may be offset or extrusion surfaces: `any_surface`.)
    bool elementary = true;
    for (const TopoDS_Shape& f : ef(i))
    {
      const GeomAbs_SurfaceType t = BRepAdaptor_Surface(TopoDS::Face(f), false).GetType();
      elementary = elementary && (any_surface || t == GeomAbs_Plane || t == GeomAbs_Cylinder || t == GeomAbs_Cone || t == GeomAbs_Sphere || t == GeomAbs_Torus);
    }
    if (!elementary)
      continue;
    double                  f = 0, l = 0;
    TopLoc_Location         loc;
    occ::handle<Geom_Curve> c = BRep_Tool::Curve(e, loc, f, l);
    if (c.IsNull())
      continue;
    if (!loc.IsIdentity())
      c = occ::down_cast<Geom_Curve>(c->Transformed(loc.Transformation()));
    if (fit)
    {
      GeomConvert_ApproxCurve approx(new Geom_TrimmedCurve(c, f, l), 0.1 * tol, GeomAbs_C2, 50, 9);
      if (!approx.HasResult())
        continue;
      c = approx.Curve();
      f = c->FirstParameter();
      l = c->LastParameter();
    }
    GeomConvert_CurveToAnaCurve conv(c);
    occ::handle<Geom_Curve>     ana;
    double                      nf = 0, nl = 0;
    const bool                  ok = conv.ConvertToAnalytical(tol, ana, f, l, nf, nl) && !ana.IsNull() && conv.Gap() <= tol;
    if (!ok || (!ana->IsKind(STANDARD_TYPE(Geom_Line)) && !ana->IsKind(STANDARD_TYPE(Geom_Circle))))
      continue;
    any = edge_on_curve(e, ana, ef(i), rs, tol) || any;
  }
  if (!any)
    return;
  const TopoDS_Shape out = rs->Apply(r);
  if (out.IsNull() || !BRepCheck_Analyzer(out).IsValid())
    return;
  GProp_GProps a, b;
  // (Thicken's offsets were approximations within ~5e-6 of the volume: the exact curves' differs that much.)
  if (any_surface)
  {
    BRepGProp::VolumeProperties(r, a, 1e-9);
    BRepGProp::VolumeProperties(out, b, 1e-9);
  }
  else
  {
    BRepGProp::VolumeProperties(r, a);
    BRepGProp::VolumeProperties(out, b);
  }
  if (std::abs(a.Mass() - b.Mass()) > (any_surface ? 1e-5 : 1e-8) * std::abs(a.Mass()))
    return;
  if (h.IsNull())
    h = new BRepTools_History();
  h->Merge(rs->History());
  r = out;
}

// A blend's new faces that OCCT approximated (B-splines) but that are planes, cylinders, cones, spheres or tori within
// `accurate` of the part: rebuilt on that surface, as Parasolid makes them (the Spur Gear's root fillets between its
// root cylinder and an extruded involute are cylinders in live: FILLET-PRISMATIC-CYLINDER). Kept only when the
// solid stays valid and its volume the same.
static void analytic_blend_faces(const TopoDS_Shape& input, TopoDS_Shape& r, HHist& h)
{
  if (legacy_topology())
    return;
  const KernelTimer timer("blend.analytic");
  ShapeIMap old;
  TopExp::MapShapes(input, TopAbs_FACE, old);
  const double                   tol = accurate(input);
  // (Its edges fitted to it no finer than OCCT's precision, which 1e-5 of a part in metres is under.)
  const double                   fit = std::max(tol, 10 * Precision::Confusion());
  occ::handle<BRepTools_ReShape> rs  = new BRepTools_ReShape();
  BRep_Builder                   bb;
  bool                           any = false;
  for (TopExp_Explorer x(r, TopAbs_FACE); x.More(); x.Next())
  {
    const TopoDS_Face f = TopoDS::Face(x.Current().Oriented(TopAbs_FORWARD));
    if (old.Contains(f))
      continue;
    TopLoc_Location                 loc;
    const occ::handle<Geom_Surface> s = BRep_Tool::Surface(f, loc);
    if (s.IsNull() || !s->IsKind(STANDARD_TYPE(Geom_BSplineSurface)))
      continue;
    GeomConvert_SurfToAnaSurf       conv(s);
    const occ::handle<Geom_Surface> ana = conv.ConvertToAnalytical(tol);
    if (ana.IsNull() || conv.Gap() > tol)
      continue;
    // Whether the analytic surface runs the other way (its normal, and so its parameters' sense, flipped): then the
    // new face is reversed, its wires too.
    BRepAdaptor_Surface sa(f);
    gp_Pnt              p;
    gp_Vec              du, dv;
    sa.D1(0.5 * (sa.FirstUParameter() + sa.LastUParameter()), 0.5 * (sa.FirstVParameter() + sa.LastVParameter()), p, du, dv);
    GeomAPI_ProjectPointOnSurf pr(p.Transformed(loc.Transformation().Inverted()), ana);
    if (pr.NbPoints() == 0)
      continue;
    double pu = 0, pv = 0;
    pr.LowerDistanceParameters(pu, pv);
    GeomLProp_SLProps lp(ana, pu, pv, 1, 1e-9);
    if (!lp.IsNormalDefined())
      continue;
    const bool  flip = lp.Normal().Transformed(loc.Transformation()).Dot(du.Crossed(dv)) < 0;
    TopoDS_Face nf;
    bb.MakeFace(nf, ana, loc, BRep_Tool::Tolerance(f));
    bool ok = true;
    for (TopoDS_Iterator w(f); w.More() && ok; w.Next())
    {
      for (TopExp_Explorer ex(w.Value(), TopAbs_EDGE); ex.More() && ok; ex.Next())
      {
        const TopoDS_Edge&            e = TopoDS::Edge(ex.Current());
        double                        a = 0, b = 0;
        TopLoc_Location               el;
        const occ::handle<Geom_Curve> c = BRep_Tool::Curve(e, el, a, b);
        if (c.IsNull())
        {
          ok = false;
          break;
        }
        // (In the surface's frame: it is placed by `loc`.)
        const occ::handle<Geom_Curve>   cl = occ::down_cast<Geom_Curve>(c->Transformed(loc.Transformation().Inverted().Multiplied(el.Transformation())));
        double                          reached = fit;
        const occ::handle<Geom2d_Curve> pc      = GeomProjLib::Curve2d(cl, a, b, ana, reached);
        if (pc.IsNull())
          ok = false;
        else
          bb.UpdateEdge(e, pc, nf, std::max(BRep_Tool::Tolerance(e), reached));
      }
      bb.Add(nf, flip ? w.Value().Reversed() : w.Value());
    }
    if (!ok)
      continue;
    // (Each edge projected alone: on a periodic surface their pieces may lie a period apart; each moved onto the
    // end of the one before.)
    const double per_u = ana->IsUPeriodic() ? ana->UPeriod() : 0, per_v = ana->IsVPeriodic() ? ana->VPeriod() : 0;
    for (TopoDS_Iterator w(nf); w.More() && (per_u > 0 || per_v > 0); w.Next())
    {
      bool     first = true;
      gp_Pnt2d last;
      for (BRepTools_WireExplorer we(TopoDS::Wire(w.Value()), nf); we.More(); we.Next())
      {
        const TopoDS_Edge&        e  = we.Current();
        double                    a2 = 0, b2 = 0;
        occ::handle<Geom2d_Curve> c2 = BRep_Tool::CurveOnSurface(e, nf, a2, b2);
        if (c2.IsNull())
          break;
        const bool rev = e.Orientation() == TopAbs_REVERSED;
        gp_Pnt2d   p0 = c2->Value(rev ? b2 : a2);
        if (!first)
        {
          const double ku = per_u > 0 ? std::round((last.X() - p0.X()) / per_u) : 0, kv = per_v > 0 ? std::round((last.Y() - p0.Y()) / per_v) : 0;
          if (ku != 0 || kv != 0)
          {
            c2 = occ::down_cast<Geom2d_Curve>(c2->Translated(gp_Vec2d(ku * per_u, kv * per_v)));
            bb.UpdateEdge(e, c2, nf, BRep_Tool::Tolerance(e));
          }
        }
        last  = c2->Value(rev ? a2 : b2);
        first = false;
      }
    }
    // (Forced: the edges were same-parameter on their old faces and their new pcurves aren't yet; unforced, the
    // face failed BRepCheck and stayed a B-spline: cf-spur-gear's THIRD root fillets, cylinders in live.)
    BRepLib::SameParameter(nf, fit, !legacy_blend_finish());
    rs->Replace(f, flip ? nf.Reversed() : nf);
    any = true;
  }
  // (Faces OCCT already made analytic keep its approximated edges otherwise: asm-suspension's Joint 805e29 Fillet 1.)
  if (!any)
  {
    analytic_blend_edges(input, r, h, tol);
    return;
  }
  const TopoDS_Shape out = rs->Apply(r);
  if (!BRepCheck_Analyzer(out).IsValid())
    return;
  GProp_GProps a, b;
  BRepGProp::VolumeProperties(r, a);
  BRepGProp::VolumeProperties(out, b);
  if (std::abs(a.Mass() - b.Mass()) > 1e-9 * std::abs(a.Mass()))
    return;
  if (h.IsNull())
    h = new BRepTools_History();
  h->Merge(rs->History());
  r = out;
  analytic_blend_edges(input, r, h, tol);
}

// A hole's seams where they split a rim the blend trimmed (pipeflange-steven's countersinks: the cone's seam ended
// mid-way on the top face's arc), moved to one of the rim's vertices with the hole's cylinder's.
static void rim_seams_off_joints(const TopoDS_Shape& input, TopoDS_Shape& r, HHist& h)
{
  if (legacy_rim_seams())
    return;
  HHist              mh;
  const TopoDS_Shape m = rim_chain_seams_joined(r, mh);
  if (m.IsSame(r))
    return;
  h = h.IsNull() ? mh : compose(input, h, mh);
  r = m;
}

} // namespace

// set_fillet_work's (tests): this thread's bound instead (0: FILLET_WORK).
thread_local uint64_t t_fillet_work = 0;
// The work of this thread's last bounded fillet build.
thread_local uint64_t t_fillet_used = 0;

uint64_t set_fillet_work(uint64_t steps)
{
  const uint64_t was = t_fillet_work;
  t_fillet_work      = steps;
  return was;
}

std::optional<TopoDS_Face> fair_g1_fill(const std::vector<TopoDS_Edge>& edges, const std::vector<TopoDS_Face>& supports, bool share,
                                        const std::vector<bool>& curvature = {});
namespace {

// (u, v) of p on an elementary surface; nothing on others.
std::optional<gp_Pnt2d> elementary_uv_of(const BRepAdaptor_Surface& s, const gp_Pnt& p)
{
  double u = 0, v = 0;
  switch (s.GetType())
  {
  case GeomAbs_Plane: ElSLib::Parameters(s.Plane(), p, u, v); break;
  case GeomAbs_Cylinder: ElSLib::Parameters(s.Cylinder(), p, u, v); break;
  case GeomAbs_Cone: ElSLib::Parameters(s.Cone(), p, u, v); break;
  case GeomAbs_Sphere: ElSLib::Parameters(s.Sphere(), p, u, v); break;
  case GeomAbs_Torus: ElSLib::Parameters(s.Torus(), p, u, v); break;
  default: return std::nullopt;
  }
  return gp_Pnt2d(u, v);
}

// An edge along points p[i] at parameters t[i] from va to vb, with its curve on face f (an elementary surface) going
// on from `from` (the face's (u, v) at va, whole turns kept). `on`: its curve, t its parameters (falling: the edge
// runs against it, reversed).
std::optional<TopoDS_Edge> edge_through(const std::vector<gp_Pnt>& p, const std::vector<double>& t, const TopoDS_Vertex& va,
                                        const TopoDS_Vertex& vb, const TopoDS_Face& f, const gp_Pnt2d& from, double tol,
                                        const occ::handle<Geom_Curve>& on = nullptr)
{
  const BRepAdaptor_Surface s(f, false);
  const int                 n = (int)p.size();
  NCollection_Array1<gp_Pnt>   q(1, n);
  NCollection_Array1<gp_Pnt2d> w(1, n);
  NCollection_Array1<double>   prm(1, n);
  double                       uprev = from.X();
  for (int i = 0; i < n; ++i)
  {
    q(i + 1)                         = p[(size_t)i];
    prm(i + 1)                       = t[(size_t)i];
    const std::optional<gp_Pnt2d> uv = elementary_uv_of(s, p[(size_t)i]);
    if (!uv)
      return std::nullopt;
    double u = uv->X();
    if (s.IsUPeriodic())
      u += s.UPeriod() * std::round((uprev - u) / s.UPeriod());
    w(i + 1) = gp_Pnt2d(u, uv->Y());
    uprev    = u;
  }
  if (w(1).Distance(from) > 1e-6 * std::max(1.0, std::abs(from.X()) + std::abs(from.Y())))
    return std::nullopt;
  const bool falling = t.back() < t.front();
  if (falling)
    for (int i = 1; i <= n / 2; ++i)
    {
      std::swap(q(i), q(n + 1 - i));
      std::swap(w(i), w(n + 1 - i));
      std::swap(prm(i), prm(n + 1 - i));
    }
  occ::handle<Geom_Curve>          c3 = on;
  occ::handle<Geom2d_BSplineCurve> c2;
  try
  {
    // (The fits come back on [0, 1]: their knots moved onto the parameters.)
    const auto onto = [&](NCollection_Array1<double>& k) {
      const double k0 = k(k.Lower()), k1 = k(k.Upper());
      for (int i = k.Lower(); i <= k.Upper(); ++i)
        k(i) = prm(1) + (k(i) - k0) / (k1 - k0) * (prm(n) - prm(1));
    };
    if (c3.IsNull())
    {
      GeomAPI_PointsToBSpline f3(q, prm, 3, 8, GeomAbs_C2, tol);
      if (!f3.IsDone())
        return std::nullopt;
      const occ::handle<Geom_BSplineCurve> b = f3.Curve();
      NCollection_Array1<double>           k(1, b->NbKnots());
      b->Knots(k);
      onto(k);
      b->SetKnots(k);
      c3 = b;
    }
    Geom2dAPI_PointsToBSpline f2(w, prm, 3, 8, GeomAbs_C2, 1e-9);
    if (!f2.IsDone())
      return std::nullopt;
    c2 = f2.Curve();
    NCollection_Array1<double> k(1, c2->NbKnots());
    c2->Knots(k);
    onto(k);
    c2->SetKnots(k);
  }
  catch (const Standard_Failure&)
  {
    return std::nullopt;
  }
  if (c3.IsNull() || c2.IsNull())
    return std::nullopt;
  BRep_Builder bb;
  TopoDS_Edge  e;
  bb.MakeEdge(e, c3, tol);
  bb.Add(e, (falling ? vb : va).Oriented(TopAbs_FORWARD));
  bb.Add(e, (falling ? va : vb).Oriented(TopAbs_REVERSED));
  bb.Range(e, prm(1), prm(n));
  bb.UpdateEdge(e, c2, f, tol);
  bb.Range(e, f, prm(1), prm(n));
  BRepLib::SameParameter(e, tol);
  return falling ? TopoDS::Edge(e.Reversed()) : e;
}

// Curve c over [a, b] as a B-spline on the same parameters (live's blend corners have no circles: their sections and
// the rim's arcs are B-splines).
occ::handle<Geom_BSplineCurve> spline_of(const occ::handle<Geom_Curve>& c, double a, double b, double tol)
{
  const int                  n = 32;
  NCollection_Array1<gp_Pnt> q(1, n + 1);
  NCollection_Array1<double> prm(1, n + 1);
  for (int i = 0; i <= n; ++i)
  {
    prm(i + 1) = a + (b - a) * i / n;
    q(i + 1)   = c->Value(prm(i + 1));
  }
  try
  {
    GeomAPI_PointsToBSpline f(q, prm, 3, 8, GeomAbs_C2, tol);
    if (!f.IsDone())
      return nullptr;
    const occ::handle<Geom_BSplineCurve> s = f.Curve();
    NCollection_Array1<double>           k(1, s->NbKnots());
    s->Knots(k);
    const double k0 = k(1), k1 = k(k.Upper());
    for (int i = 1; i <= k.Upper(); ++i)
      k(i) = a + (k(i) - k0) / (k1 - k0) * (b - a);
    s->SetKnots(k);
    return s;
  }
  catch (const Standard_Failure&)
  {
    return nullptr;
  }
}

// (u, v) on f where edge e (one of f's) reaches vertex v.
std::optional<gp_Pnt2d> uv_at(const TopoDS_Edge& e, const TopoDS_Face& f, const TopoDS_Vertex& v)
{
  double                          a, b;
  const occ::handle<Geom2d_Curve> c = BRep_Tool::CurveOnSurface(e, f, a, b);
  if (c.IsNull() || (!TopExp::FirstVertex(e).IsSame(v) && !TopExp::LastVertex(e).IsSame(v)))
    return std::nullopt;
  return c->Value(TopExp::FirstVertex(e).IsSame(v) ? a : b);
}

// Face f with each run of edges `runs[i].first` in its wires swapped for `runs[i].second` (edges each from where the
// one before ends): each stretch of a run that the wire passes in one go (a seam may cut a run in two) by the chain's
// edges between the same vertices; nothing when the stretches don't use the chain once.
using Run = std::pair<ShapeIMap, std::vector<TopoDS_Edge>>;
std::optional<TopoDS_Face> spliced(const TopoDS_Face& f, const std::vector<Run>& runs)
{
  const TopoDS_Face             ff = TopoDS::Face(f.Oriented(TopAbs_FORWARD));
  TopoDS_Face                   nf = TopoDS::Face(ff.EmptyCopied());
  BRep_Builder                  bb;
  std::vector<std::vector<int>> used(runs.size());
  for (size_t j = 0; j < runs.size(); ++j)
    used[j].assign(runs[j].second.size(), 0);
  const auto run_of = [&](const TopoDS_Shape& e) {
    for (size_t j = 0; j < runs.size(); ++j)
      if (runs[j].first.Contains(e))
        return (int)j;
    return -1;
  };
  for (TopoDS_Iterator it(ff); it.More(); it.Next())
  {
    const TopoDS_Wire        w = TopoDS::Wire(it.Value());
    std::vector<TopoDS_Edge> seq;
    for (BRepTools_WireExplorer x(w, ff); x.More(); x.Next())
      seq.push_back(TopoDS::Edge(x.Current()));
    int nw = 0, olds = 0;
    for (TopExp_Explorer x(w, TopAbs_EDGE); x.More(); x.Next())
      (++nw, olds += run_of(x.Current()) >= 0);
    if (olds == 0)
    {
      bb.Add(nf, w);
      continue;
    }
    size_t start = 0;
    while (start < seq.size() && run_of(seq[start]) >= 0)
      ++start;
    if ((int)seq.size() != nw || start == seq.size())
      return std::nullopt;
    TopoDS_Wire nw2;
    bb.MakeWire(nw2);
    for (size_t k = start; k < start + seq.size();)
    {
      const TopoDS_Edge& e = seq[k % seq.size()];
      const int          j = run_of(e);
      if (j < 0)
      {
        bb.Add(nw2, e);
        ++k;
        continue;
      }
      const TopoDS_Vertex from = TopExp::FirstVertex(e, true);
      while (k < start + seq.size() && run_of(seq[k % seq.size()]) == j)
        ++k;
      const TopoDS_Vertex to = TopExp::LastVertex(seq[(k - 1) % seq.size()], true);
      // The chain's vertices in order; its edges from `from` to `to`, turned when it runs the other way.
      const std::vector<TopoDS_Edge>& c = runs[(size_t)j].second;
      std::vector<TopoDS_Vertex>      vs{TopExp::FirstVertex(c.front(), true)};
      for (const TopoDS_Edge& x : c)
        vs.push_back(TopExp::LastVertex(x, true));
      const auto at = [&](const TopoDS_Vertex& v) {
        for (size_t i = 0; i < vs.size(); ++i)
          if (vs[i].IsSame(v))
            return (int)i;
        return -1;
      };
      const int ia = at(from), ib = at(to);
      if (ia < 0 || ib < 0 || ia == ib)
        return std::nullopt;
      if (ia < ib)
        for (int i = ia; i < ib; ++i)
          (bb.Add(nw2, c[(size_t)i]), ++used[(size_t)j][(size_t)i]);
      else
        for (int i = ia - 1; i >= ib; --i)
          (bb.Add(nw2, c[(size_t)i].Reversed()), ++used[(size_t)j][(size_t)i]);
    }
    nw2.Closed(true);
    bb.Add(nf, nw2);
  }
  for (const std::vector<int>& u : used)
    if (std::any_of(u.begin(), u.end(), [](int d) { return d != 1; }))
      return std::nullopt;
  nf.Orientation(f.Orientation());
  return nf;
}

// e's orientation in f, as f's material sees it.
TopAbs_Orientation orientation_in(const TopoDS_Face& f, const TopoDS_Shape& e)
{
  for (TopExp_Explorer x(f, TopAbs_EDGE); x.More(); x.Next())
    if (x.Current().IsSame(e))
      return x.Current().Orientation();
  return TopAbs_EXTERNAL;
}

// Edge e's curve on face f (an elementary surface) going on from `from` (f's (u, v) where e's curve starts).
static bool add_curve_on(const TopoDS_Edge& e, const TopoDS_Face& f, const gp_Pnt2d& from, double tol)
{
  const BRepAdaptor_Curve   c(e);
  const BRepAdaptor_Surface s(f, false);
  const int                 n = 24;
  NCollection_Array1<gp_Pnt2d> w(1, n + 1);
  NCollection_Array1<double>   prm(1, n + 1);
  double                       uprev = from.X();
  for (int i = 0; i <= n; ++i)
  {
    prm(i + 1)                       = c.FirstParameter() + (c.LastParameter() - c.FirstParameter()) * i / n;
    const std::optional<gp_Pnt2d> uv = elementary_uv_of(s, c.Value(prm(i + 1)));
    if (!uv)
      return false;
    double u = uv->X();
    if (s.IsUPeriodic())
      u += s.UPeriod() * std::round((uprev - u) / s.UPeriod());
    w(i + 1) = gp_Pnt2d(u, uv->Y());
    uprev    = u;
  }
  if (w(1).Distance(from) > 1e-6 * std::max(1.0, std::abs(from.X()) + std::abs(from.Y())))
    return false;
  try
  {
    Geom2dAPI_PointsToBSpline f2(w, prm, 3, 8, GeomAbs_C2, 1e-9);
    if (!f2.IsDone())
      return false;
    const occ::handle<Geom2d_BSplineCurve> c2 = f2.Curve();
    NCollection_Array1<double>             k(1, c2->NbKnots());
    c2->Knots(k);
    const double k0 = k(1), k1 = k(k.Upper());
    for (int i = 1; i <= k.Upper(); ++i)
      k(i) = prm(1) + (k(i) - k0) / (k1 - k0) * (prm(n + 1) - prm(1));
    c2->SetKnots(k);
    BRep_Builder bb;
    bb.UpdateEdge(e, c2, f, tol);
    bb.Range(e, f, prm(1), prm(n + 1));
  }
  catch (const Standard_Failure&)
  {
    return false;
  }
  return true;
}

// The rolling round's torus between two rebuilt corners in two faces (OCCT's blend split where the boss's circle had a
// vertex), one face as live's: two faces of `tori` on one torus made one across the section between them, and the
// floor's two arcs meeting there one arc (at the boss, a seam runs to the vertex: kept, shown as no vertex).
static void merge_split_tori(const TopoDS_Shape& input, const ShapeIMap& tori, TopoDS_Shape& r, HHist& h)
{
  ShapeAncMap ef, ve;
  TopExp::MapShapesAndAncestors(r, TopAbs_EDGE, TopAbs_FACE, ef);
  TopExp::MapShapesAndAncestors(r, TopAbs_VERTEX, TopAbs_EDGE, ve);
  const auto same_torus = [](const TopoDS_Face& a, const TopoDS_Face& b) {
    const BRepAdaptor_Surface sa(a, false), sb(b, false);
    if (sa.GetType() != GeomAbs_Torus || sb.GetType() != GeomAbs_Torus)
      return false;
    const gp_Torus ta = sa.Torus(), tb = sb.Torus();
    const double   tol = 1e-7 * ta.MajorRadius();
    return ta.Location().Distance(tb.Location()) < tol && ta.Axis().Direction().IsEqual(tb.Axis().Direction(), 1e-9) &&
           ta.Position().Direct() == tb.Position().Direct() && std::abs(ta.MajorRadius() - tb.MajorRadius()) < tol &&
           std::abs(ta.MinorRadius() - tb.MinorRadius()) < tol;
  };
  const auto seam_at = [&](const TopoDS_Vertex& v) {
    for (const TopoDS_Shape& e : ve.FindFromKey(v))
    {
      const ShapeList& fs = ef.FindFromKey(e);
      if (fs.Extent() == 2 && fs.First().IsSame(fs.Last()))
        return true;
    }
    return false;
  };
  const auto loop_of = [](const TopoDS_Face& f) -> std::optional<std::vector<TopoDS_Edge>> {
    const TopoDS_Face        ff = TopoDS::Face(f.Oriented(TopAbs_FORWARD));
    std::vector<TopoDS_Edge> seq;
    int                      wires = 0;
    for (TopoDS_Iterator it(ff); it.More(); it.Next(), ++wires)
      for (BRepTools_WireExplorer x(TopoDS::Wire(it.Value()), ff); x.More(); x.Next())
        seq.push_back(TopoDS::Edge(x.Current()));
    if (wires != 1)
      return std::nullopt;
    return seq;
  };
  occ::handle<BRepTools_ReShape>                        rs = new BRepTools_ReShape();
  occ::handle<BRepTools_History>                        mh = new BRepTools_History();
  std::vector<std::pair<TopoDS_Face, std::vector<Run>>> splices;
  ShapeIMap                                             used;
  std::vector<TopoDS_Shape>                             rebuilt;
  BRep_Builder                                          bb;
  for (int i = 1; i <= ef.Extent(); ++i)
  {
    const ShapeList& fs = ef(i);
    if (fs.Extent() != 2 || fs.First().IsSame(fs.Last()) || !tori.Contains(fs.First()) || !tori.Contains(fs.Last()) ||
        used.Contains(fs.First()) || used.Contains(fs.Last()) || fs.First().Orientation() != fs.Last().Orientation())
      continue;
    const TopoDS_Face A = TopoDS::Face(fs.First()), B = TopoDS::Face(fs.Last());
    const TopoDS_Edge E = TopoDS::Edge(ef.FindKey(i));
    if (!same_torus(A, B))
      continue;
    std::optional<std::vector<TopoDS_Edge>> la = loop_of(A), lb = loop_of(B);
    if (!la || !lb)
      continue;
    // Each loop from after the section round to before it: A's from its end to its start, B's back.
    const auto others = [&](std::vector<TopoDS_Edge> l) -> std::optional<std::vector<TopoDS_Edge>> {
      const auto at = std::find_if(l.begin(), l.end(), [&](const TopoDS_Edge& e) { return e.IsSame(E); });
      if (at == l.end() || std::count_if(l.begin(), l.end(), [&](const TopoDS_Edge& e) { return e.IsSame(E); }) != 1)
        return std::nullopt;
      std::rotate(l.begin(), at + 1, l.end());
      l.pop_back();
      return l;
    };
    std::optional<std::vector<TopoDS_Edge>> oa = others(*la), ob = others(*lb);
    if (!oa || !ob || oa->empty() || ob->empty())
      continue;
    const TopoDS_Vertex v1 = TopExp::LastVertex(oa->back(), true), v2 = TopExp::LastVertex(ob->back(), true);
    if (!v1.IsSame(TopExp::FirstVertex(ob->front(), true)) || !v2.IsSame(TopExp::FirstVertex(oa->front(), true)))
      continue;
    // B's curves on A's surface: shifted by what takes B's parameters at v1 to A's.
    const TopoDS_Face        NF = TopoDS::Face(A.Oriented(TopAbs_FORWARD).EmptyCopied());
    const std::optional<gp_Pnt2d> ua = uv_at(oa->back(), A, v1), ub = uv_at(ob->front(), B, v1);
    const std::optional<gp_Pnt2d> ua2 = uv_at(oa->front(), A, v2), ub2 = uv_at(ob->back(), B, v2);
    if (!ua || !ub || !ua2 || !ub2)
      continue;
    const gp_Vec2d shift(*ub, *ua);
    if (ub2->Translated(shift).Distance(*ua2) > 1e-7)
      continue;
    const double tol = BRep_Tool::Tolerance(E);
    bool         ok  = true;
    for (const TopoDS_Edge& e : *ob)
    {
      double                          f2, l2;
      const occ::handle<Geom2d_Curve> c = BRep_Tool::CurveOnSurface(e, B, f2, l2);
      if (c.IsNull())
      {
        ok = false;
        break;
      }
      bb.UpdateEdge(e, occ::down_cast<Geom2d_Curve>(c->Translated(shift)), NF, BRep_Tool::Tolerance(e));
      bb.Range(e, NF, f2, l2);
    }
    if (!ok)
      continue;
    // The loop, the floor's two arcs at a vertex no seam runs to made one.
    std::vector<TopoDS_Edge> loop = *oa;
    loop.insert(loop.end(), ob->begin(), ob->end());
    for (const TopoDS_Vertex& v : {v1, v2})
    {
      if (seam_at(v))
        continue;
      const size_t k = v.IsSame(v1) ? oa->size() - 1 : loop.size() - 1;
      const TopoDS_Edge e1 = loop[k], e2 = loop[(k + 1) % loop.size()];
      const BRepAdaptor_Curve c1(e1), c2(e2);
      if (c1.GetType() != GeomAbs_Circle || c2.GetType() != GeomAbs_Circle)
        continue;
      const gp_Circ k1 = c1.Circle(), k2 = c2.Circle();
      if (k1.Location().Distance(k2.Location()) > tol || std::abs(k1.Radius() - k2.Radius()) > tol || !k1.Axis().Direction().IsParallel(k2.Axis().Direction(), 1e-9))
        continue;
      const ShapeList& f1 = ef.FindFromKey(e1);
      const ShapeList& f2 = ef.FindFromKey(e2);
      const TopoDS_Face P = TopoDS::Face(f1.First().IsSame(A) ? f1.Last() : f1.First());
      if (!(f2.First().IsSame(P) || f2.Last().IsSame(P)) || P.IsSame(A) || P.IsSame(B))
        continue;
      // One arc of the circle from e1's start through v to e2's end.
      const TopoDS_Vertex a0 = TopExp::FirstVertex(e1, true), a1 = TopExp::LastVertex(e2, true);
      const double        p0 = ElCLib::Parameter(k1, BRep_Tool::Pnt(a0)), pv0 = ElCLib::Parameter(k1, BRep_Tool::Pnt(v));
      double              p1 = ElCLib::Parameter(k1, BRep_Tool::Pnt(a1)), pv = pv0;
      p1 = p0 + std::fmod(p1 - p0 + 4 * M_PI, 2 * M_PI);
      pv = p0 + std::fmod(pv - p0 + 4 * M_PI, 2 * M_PI);
      if (pv > p1)
        p1 -= 2 * M_PI;
      std::vector<gp_Pnt> q;
      std::vector<double> t;
      for (int j = 0; j <= 24; ++j)
      {
        t.push_back(p0 + (p1 - p0) * j / 24);
        q.push_back(ElCLib::Value(t.back(), k1));
      }
      const std::optional<gp_Pnt2d> fa = uv_at(e1, v.IsSame(v1) ? A : B, a0);
      if (!fa)
        continue;
      const gp_Pnt2d from = v.IsSame(v1) ? *fa : fa->Translated(shift);
      std::optional<TopoDS_Edge> m = edge_through(q, t, a0, a1, NF, from, tol, new Geom_Circle(k1));
      if (!m)
        continue;
      // (On the floor too, from e1's curve there.)
      const TopoDS_Edge mf = TopoDS::Edge(m->Oriented(TopAbs_FORWARD));
      const TopoDS_Vertex start = TopExp::FirstVertex(mf);
      const std::optional<gp_Pnt2d> fp = uv_at(e1, P, start.IsSame(a0) ? a0 : a1);
      if (!fp || (!start.IsSame(a0) && !uv_at(e2, P, a1)))
        continue;
      if (!add_curve_on(mf, P, start.IsSame(a0) ? *fp : *uv_at(e2, P, a1), tol))
        continue;
      ShapeIMap old;
      old.Add(e1);
      old.Add(e2);
      size_t at = 0;
      while (at < splices.size() && !splices[at].first.IsSame(P))
        ++at;
      if (at == splices.size())
        splices.push_back({P, {}});
      splices[at].second.push_back({old, {*m}});
      mh->AddModified(e1, *m);
      mh->AddModified(e2, *m);
      loop[k] = *m;
      loop.erase(loop.begin() + (long)((k + 1) % loop.size()));
    }
    TopoDS_Wire w;
    bb.MakeWire(w);
    for (const TopoDS_Edge& e : loop)
      bb.Add(w, e);
    w.Closed(true);
    TopoDS_Face nf = NF;
    bb.Add(nf, w);
    nf.Orientation(A.Orientation());
    used.Add(A);
    used.Add(B);
    rs->Replace(A, nf);
    rs->Remove(B);
    rebuilt.push_back(A);
    mh->AddModified(A, nf);
    mh->AddModified(B, nf);
    mh->Remove(E);
  }
  if (used.IsEmpty())
    return;
  for (const auto& [f, runs] : splices)
  {
    const std::optional<TopoDS_Face> nf = spliced(f, runs);
    if (!nf)
      return;
    rs->Replace(f, *nf);
    mh->AddModified(f, *nf);
    rebuilt.push_back(f);
  }
  // (Only the rebuilt faces checked: the rest of the part is as it was, its edges' uses unchanged.)
  const TopoDS_Shape out = rs->Apply(r);
  for (const TopoDS_Shape& f : rebuilt)
    if (!BRepCheck_Analyzer(rs->Value(f)).IsValid())
      return;
  if (h.IsNull())
    h = new BRepTools_History();
  h->Merge(mh);
  r = out;
}

// A round between a boss and a floor running over a hole's rim in the floor (pipeflange-steven's Fillet 2 over its
// countersinks): live's ball rolls on, touching the boss and the rim, and the corner is two faces filled G1 between
// the true ball's curves (its contact on the boss, the rim's arcs, its arc where it dips lowest, live 2104 B); OCCT's
// rolls the ball's sections in planes through the boss's axis, its corner lower on the boss and one face. Each such
// corner rebuilt as live's.
static void true_ball_over_rims(const TopoDS_Shape& input, TopoDS_Shape& r, HHist& h)
{
  if (legacy_rim_seams())
    return;
  const KernelTimer timer("blend.ball_over_rims");
  ShapeIMap         in_faces;
  TopExp::MapShapes(input, TopAbs_FACE, in_faces);
  // The corners: connected new faces that aren't elementary, between new tori.
  ShapeIMap cands;
  bool      tori = false;
  for (TopExp_Explorer x(r, TopAbs_FACE); x.More(); x.Next())
  {
    if (in_faces.Contains(x.Current()))
      continue;
    const GeomAbs_SurfaceType t = BRepAdaptor_Surface(TopoDS::Face(x.Current()), false).GetType();
    tori |= t == GeomAbs_Torus;
    if (t == GeomAbs_BSplineSurface || t == GeomAbs_BezierSurface || t == GeomAbs_OtherSurface || t == GeomAbs_OffsetSurface)
      cands.Add(x.Current());
  }
  if (cands.IsEmpty() || !tori)
    return;
  ShapeAncMap ef;
  TopExp::MapShapesAndAncestors(r, TopAbs_EDGE, TopAbs_FACE, ef);
  std::vector<TopoDS_Face> cand;
  for (int i = 1; i <= cands.Extent(); ++i)
    cand.push_back(TopoDS::Face(cands(i)));
  std::vector<int> group(cand.size());
  for (size_t i = 0; i < cand.size(); ++i)
    group[i] = (int)i;
  const auto top = [&](int i) { while (group[(size_t)i] != i) i = group[(size_t)i]; return i; };
  const auto index_of = [&](const TopoDS_Shape& f) { return cands.FindIndex(f) - 1; };
  for (int i = 1; i <= ef.Extent(); ++i)
  {
    const ShapeList& fs = ef(i);
    if (fs.Extent() != 2)
      continue;
    const int a = index_of(fs.First()), b = index_of(fs.Last());
    if (a >= 0 && b >= 0)
      group[(size_t)top(a)] = top(b);
  }
  occ::handle<ShapeBuild_ReShape>                       rs = new ShapeBuild_ReShape();
  occ::handle<BRepTools_History>                        mh = new BRepTools_History();
  std::vector<std::pair<TopoDS_Face, std::vector<Run>>> splices; // the boss's and the rims' faces, their runs
  ShapeIMap                                             end_tori;
  for (size_t g = 0; g < cand.size(); ++g)
  {
    if (top((int)g) != (int)g)
      continue;
    std::vector<TopoDS_Face> region;
    for (size_t i = 0; i < cand.size(); ++i)
      if (top((int)i) == (int)g)
        region.push_back(cand[i]);
    // Its boundary: two ends on tori, the rest on the boss's cylinder and on the rim's face.
    std::vector<std::pair<TopoDS_Edge, TopoDS_Face>> ends, along;
    ShapeIMap                                        seen;
    bool                                             ok = true;
    for (const TopoDS_Face& f : region)
      for (TopExp_Explorer x(f, TopAbs_EDGE); x.More() && ok; x.Next())
      {
        const TopoDS_Edge e = TopoDS::Edge(x.Current());
        if (BRep_Tool::Degenerated(e) || seen.Contains(e))
          continue;
        seen.Add(e);
        const ShapeList& fs = ef.FindFromKey(e);
        if (fs.Extent() != 2 || fs.First().IsSame(fs.Last()))
        {
          ok = false;
          break;
        }
        const TopoDS_Face other = TopoDS::Face(index_of(fs.First()) >= 0 ? fs.Last() : fs.First());
        if (index_of(other) >= 0)
          continue;
        const GeomAbs_SurfaceType t = BRepAdaptor_Surface(other, false).GetType();
        if (t == GeomAbs_Torus)
          ends.push_back({e, other});
        else if (t == GeomAbs_Cylinder || t == GeomAbs_Cone)
          along.push_back({e, other});
        else
          ok = false;
      }
    if (!ok || ends.size() != 2)
      continue;
    const BRepAdaptor_Surface ts(ends[0].second, false);
    const gp_Torus            tor = ts.Torus();
    const gp_Ax3              ax  = tor.Position();
    const gp_Pnt              O   = ax.Location();
    const gp_Dir              Z = ax.Direction(), X = ax.XDirection(), Y = ax.YDirection();
    const double              R = tor.MajorRadius(), rho = tor.MinorRadius(), tol = 1e-6 * rho;
    {
      const gp_Torus t2 = BRepAdaptor_Surface(ends[1].second, false).Torus();
      if (t2.Location().Distance(O) > tol || !t2.Axis().Direction().IsParallel(Z, 1e-9) || std::abs(t2.MajorRadius() - R) > tol ||
          std::abs(t2.MinorRadius() - rho) > tol)
        continue;
    }
    // The boss: a cylinder round the torus's axis, its radius R -/+ rho; the rim's face the other.
    TopoDS_Face boss, hole;
    double      sgn = 0;
    for (const auto& [e, f] : along)
    {
      const BRepAdaptor_Surface s(f, false);
      bool                      is_boss = false;
      if (s.GetType() == GeomAbs_Cylinder)
      {
        const gp_Cylinder c = s.Cylinder();
        if (c.Axis().Direction().IsParallel(Z, 1e-9) && gp_Lin(ax.Axis()).Distance(c.Location()) < tol)
        {
          if (std::abs(c.Radius() - (R - rho)) < tol)
            (is_boss = true, sgn = -1);
          else if (std::abs(c.Radius() - (R + rho)) < tol)
            (is_boss = true, sgn = 1);
        }
      }
      TopoDS_Face& slot = is_boss ? boss : hole;
      if (!slot.IsNull() && !slot.IsSame(f))
        ok = false;
      slot = f;
    }
    if (!ok || boss.IsNull() || hole.IsNull())
      continue;
    // The rim: the hole's circle in the floor (the plane rho from the torus's centre plane), round an axis along Z.
    gp_Circ rim;
    bool    found = false;
    for (TopExp_Explorer x(hole, TopAbs_EDGE); x.More() && !found; x.Next())
    {
      const BRepAdaptor_Curve c(TopoDS::Edge(x.Current()));
      if (c.GetType() != GeomAbs_Circle)
        continue;
      const gp_Circ cc = c.Circle();
      if (cc.Axis().Direction().IsParallel(Z, 1e-9) && std::abs(std::abs(gp_Vec(O, cc.Location()).Dot(gp_Vec(Z))) - rho) < tol)
        (rim = cc, found = true);
    }
    if (!found)
      continue;
    const gp_Pnt hc = rim.Location();
    const double a = rim.Radius();
    const gp_Vec up = gp_Vec(Z) * (gp_Vec(O, hc).Dot(gp_Vec(Z)) < 0 ? 1.0 : -1.0); // floor to the balls' centres
    const auto dir = [&](double th) { return gp_Vec(X) * std::cos(th) + gp_Vec(Y) * std::sin(th); };
    const auto planar = [&](const gp_Vec& v) { return v - gp_Vec(Z) * v.Dot(gp_Vec(Z)); };
    // The ball's centre at angle th: on the boss's offset, rho from the rim (below the torus's centre circle).
    const auto centre = [&](double th, gp_Pnt& c) {
      const gp_Pnt p = O.Translated(dir(th) * R);
      const double d = planar(gp_Vec(hc, p)).Magnitude();
      if (std::abs(d - a) > rho)
        return false;
      c = p.Translated(up * (std::sqrt(rho * rho - (d - a) * (d - a)) - rho));
      return d <= a + tol;
    };
    const auto rim_point = [&](const gp_Pnt& c) {
      gp_Vec v = planar(gp_Vec(hc, c));
      return hc.Translated(v.Normalized() * a);
    };
    double th[2];
    for (int k = 0; k < 2; ++k)
    {
      // (A section of the torus: its angle from its middle, every point rho from the centre circle there.)
      const BRepAdaptor_Curve c(ends[(size_t)k].first);
      const gp_Vec            v = gp_Vec(O, c.Value(0.5 * (c.FirstParameter() + c.LastParameter())));
      th[k]                     = std::atan2(v.Dot(gp_Vec(Y)), v.Dot(gp_Vec(X)));
      const gp_Pnt cc           = O.Translated(dir(th[k]) * R);
      for (int i = 0; i <= 8 && ok; ++i)
        if (std::abs(c.Value(c.FirstParameter() + (c.LastParameter() - c.FirstParameter()) * i / 8).Distance(cc) - rho) > 1e-4 * rho)
          ok = false;
      if (!ok)
        break;
    }
    if (!ok)
      continue;
    double span = th[1] - th[0];
    span -= 2 * M_PI * std::round(span / (2 * M_PI));
    gp_Pnt cm;
    if (std::abs(span) < 1e-6 || !centre(th[0] + span / 2, cm))
      continue;
    // The ends' vertices on the boss and on the rim.
    TopoDS_Vertex vb[2], vr[2];
    for (int k = 0; k < 2; ++k)
    {
      const TopoDS_Edge& e = ends[(size_t)k].first;
      for (const TopoDS_Vertex& v : {TopExp::FirstVertex(e), TopExp::LastVertex(e)})
      {
        const gp_Pnt p = BRep_Tool::Pnt(v);
        gp_Pnt       c;
        centre(th[k], c);
        if (p.Distance(c.Translated(dir(th[k]) * (sgn * rho))) < 1e-4 * rho)
          vb[k] = v;
        else if (p.Distance(rim_point(c)) < 1e-4 * rho)
          vr[k] = v;
      }
      if (vb[k].IsNull() || vr[k].IsNull())
        ok = false;
    }
    if (!ok)
      continue;
    // (The ends as live's, B-splines on the circles' parameters.)
    for (const auto& [e, f] : ends)
    {
      double                        a, b;
      const occ::handle<Geom_Curve> c = BRep_Tool::Curve(e, a, b);
      if (c.IsNull() || BRepAdaptor_Curve(e).GetType() != GeomAbs_Circle)
        continue;
      const occ::handle<Geom_BSplineCurve> sp = spline_of(c, a, b, 1e-7 * rho);
      if (sp.IsNull())
        continue;
      BRep_Builder bb;
      bb.UpdateEdge(e, sp, BRep_Tool::Tolerance(e));
      bb.Range(e, a, b);
    }
    // The seam where the ball dips lowest, between its contacts there.
    gp_Pnt cs;
    const double ths = th[0] + span / 2;
    centre(ths, cs);
    const gp_Pnt        bs = cs.Translated(dir(ths) * (sgn * rho)), rs_ = rim_point(cs);
    const TopoDS_Vertex vbs = BRepBuilderAPI_MakeVertex(bs), vrs = BRepBuilderAPI_MakeVertex(rs_);
    const double        etol = std::max(Precision::Confusion(), 1e-7 * rho);
    TopoDS_Edge         seam;
    {
      const gp_Vec x0(cs, bs), x1(cs, rs_);
      const gp_Vec nn = x0.Crossed(x1);
      if (nn.Magnitude() < 1e-9 * rho * rho)
        continue;
      const occ::handle<Geom_BSplineCurve> gc = spline_of(new Geom_Circle(gp_Ax2(cs, gp_Dir(nn), gp_Dir(x0)), rho), 0, x0.Angle(x1), etol);
      if (gc.IsNull())
        continue;
      BRep_Builder bb;
      bb.MakeEdge(seam, gc, etol);
      bb.Add(seam, vbs.Oriented(TopAbs_FORWARD));
      bb.Add(seam, vrs.Oriented(TopAbs_REVERSED));
      bb.Range(seam, 0, x0.Angle(x1));
    }
    // The boss's and the rim's curves, each in two from the ends to the seam.
    const auto first_uv = [&](const std::vector<std::pair<TopoDS_Edge, TopoDS_Face>>& es, const TopoDS_Face& f,
                              const TopoDS_Vertex& v) -> std::optional<gp_Pnt2d> {
      for (const auto& [e, ff] : es)
        if (ff.IsSame(f) && (TopExp::FirstVertex(e).IsSame(v) || TopExp::LastVertex(e).IsSame(v)))
          return uv_at(e, f, v);
      return std::nullopt;
    };
    std::vector<TopoDS_Edge>              on_boss;
    std::vector<std::vector<TopoDS_Edge>> on_rim;
    const int                             n = 24;
    // Where another edge of the hole's face meets the rim inside the corner (its seam): kept as a vertex.
    std::vector<TopoDS_Vertex> pins;
    {
      ShapeIMap old_rim;
      for (const auto& [e, f] : along)
        if (f.IsSame(hole))
          old_rim.Add(e);
      ShapeAncMap ve;
      TopExp::MapShapesAndAncestors(hole, TopAbs_VERTEX, TopAbs_EDGE, ve);
      for (int i = 1; i <= old_rim.Extent(); ++i)
        for (const TopoDS_Vertex& v : {TopExp::FirstVertex(TopoDS::Edge(old_rim(i))), TopExp::LastVertex(TopoDS::Edge(old_rim(i)))})
        {
          if (v.IsSame(vr[0]) || v.IsSame(vr[1]) || std::any_of(pins.begin(), pins.end(), [&](const TopoDS_Vertex& x) { return x.IsSame(v); }))
            continue;
          const ShapeList& es = ve.FindFromKey(v);
          if (std::any_of(es.begin(), es.end(), [&](const TopoDS_Shape& e) { return !old_rim.Contains(e); }))
            pins.push_back(v);
        }
    }
    for (int k = 0; k < 2 && ok; ++k)
    {
      // th from the end k to the middle.
      std::vector<gp_Pnt> pb, pr;
      std::vector<double> t;
      for (int i = 0; i <= n; ++i)
      {
        const double s  = (double)i / n;
        const double tt = k == 0 ? th[0] + (ths - th[0]) * s : th[1] + (ths - th[1]) * s;
        gp_Pnt       c;
        centre(tt, c);
        pb.push_back(c.Translated(dir(tt) * (sgn * rho)));
        pr.push_back(rim_point(c));
        t.push_back(s);
      }
      pb.front() = BRep_Tool::Pnt(vb[k]);
      pb.back()  = bs;
      const std::optional<gp_Pnt2d> fb = first_uv(along, boss, vb[k]);
      const std::optional<TopoDS_Edge> eb = fb ? edge_through(pb, t, vb[k], vbs, boss, *fb, etol) : std::nullopt;
      // On the rim, along its circle the way that passes the corner, through the pins on the way.
      const double p0 = ElCLib::Parameter(rim, BRep_Tool::Pnt(vr[k]));
      double       p1 = ElCLib::Parameter(rim, rs_), pm = ElCLib::Parameter(rim, pr[(size_t)n / 2]);
      p1 = p0 + std::fmod(p1 - p0 + 4 * M_PI, 2 * M_PI);
      pm = p0 + std::fmod(pm - p0 + 4 * M_PI, 2 * M_PI);
      if (pm > p1)
        p1 -= 2 * M_PI;
      std::vector<std::pair<double, TopoDS_Vertex>> stops{{p0, vr[k]}, {p1, vrs}};
      for (const TopoDS_Vertex& v : pins)
      {
        double pp = ElCLib::Parameter(rim, BRep_Tool::Pnt(v));
        pp        = p0 + std::fmod(pp - p0 + (p1 > p0 ? 4 * M_PI : -4 * M_PI), (p1 > p0 ? 2 * M_PI : -2 * M_PI));
        if ((pp - p0) * (p1 - pp) > 0)
          stops.insert(stops.end() - 1, {pp, v});
      }
      std::sort(stops.begin(), stops.end(), [&](const auto& x, const auto& y) { return (x.first - y.first) * (p1 - p0) < 0; });
      // (One curve for the arc, its pieces on either side of a seam shown as one.)
      const occ::handle<Geom_Curve> rim_curve = spline_of(new Geom_Circle(rim), std::min(p0, p1), std::max(p0, p1), etol);
      if (rim_curve.IsNull())
      {
        ok = false;
        break;
      }
      std::vector<TopoDS_Edge>      pieces;
      for (size_t i = 0; i + 1 < stops.size() && ok; ++i)
      {
        const auto& [a0, va] = stops[i];
        const auto& [a1, vb] = stops[i + 1];
        std::vector<gp_Pnt> q;
        std::vector<double> tq;
        for (int j = 0; j <= n; ++j)
        {
          tq.push_back(a0 + (a1 - a0) * j / n);
          q.push_back(ElCLib::Value(tq.back(), rim));
        }
        // (Its curve on the hole's face from the old one's at va, on this side of a seam there.)
        const gp_Pnt mid = ElCLib::Value(0.5 * (a0 + a1), rim);
        std::optional<gp_Pnt2d> from;
        double                  best = 1e300;
        for (const auto& [e, f] : along)
          if (f.IsSame(hole) && (TopExp::FirstVertex(e).IsSame(va) || TopExp::LastVertex(e).IsSame(va)))
          {
            const BRepAdaptor_Curve ce(e);
            const double            d = ce.Value(0.5 * (ce.FirstParameter() + ce.LastParameter())).Distance(mid);
            if (d < best)
              (best = d, from = uv_at(e, hole, va));
          }
        const std::optional<TopoDS_Edge> er = from ? edge_through(q, tq, va, vb, hole, *from, etol, rim_curve) : std::nullopt;
        if (!er)
          ok = false;
        else
          pieces.push_back(*er);
      }
      if (!eb || !ok)
        ok = false;
      else
      {
        on_boss.push_back(*eb);
        on_rim.push_back(pieces);
      }
    }
    if (!ok)
      continue;
    // The two faces, tangent to the tori at the ends, the boss, and the ball along the seam; through the rim.
    const TopoDS_Face ball = BRepBuilderAPI_MakeFace(occ::handle<Geom_Surface>(new Geom_SphericalSurface(gp_Ax3(cs, Z), rho)), Precision::Confusion());
    std::vector<TopoDS_Face> made;
    for (int k = 0; k < 2 && ok; ++k)
    {
      std::vector<TopoDS_Edge> es{ends[(size_t)k].first, on_boss[(size_t)k], seam};
      std::vector<TopoDS_Face> fs{ends[(size_t)k].second, boss, ball};
      for (const TopoDS_Edge& e : on_rim[(size_t)k])
        (es.push_back(e), fs.push_back(TopoDS_Face()));
      const std::optional<TopoDS_Face> f = fair_g1_fill(es, fs, true);
      if (!f)
      {
        ok = false;
        break;
      }
      const TopAbs_Orientation o = orientation_in(ends[(size_t)k].second, ends[(size_t)k].first);
      made.push_back(orientation_in(*f, ends[(size_t)k].first) == o ? TopoDS::Face(f->Reversed()) : *f);
    }
    if (!ok)
      continue;
    ShapeIMap old_boss, old_rim;
    for (const auto& [e, f] : along)
      (f.IsSame(boss) ? old_boss : old_rim).Add(e);
    // (Each pair as one run: the first to the seam, the second back from it.)
    const auto chain = [](const std::vector<TopoDS_Edge>& a, const std::vector<TopoDS_Edge>& b) {
      std::vector<TopoDS_Edge> c = a;
      for (auto x = b.rbegin(); x != b.rend(); ++x)
        c.push_back(TopoDS::Edge(x->Reversed()));
      return c;
    };
    for (auto [f, old, two] : {std::make_tuple(boss, old_boss, chain({on_boss[0]}, {on_boss[1]})), std::make_tuple(hole, old_rim, chain(on_rim[0], on_rim[1]))})
    {
      size_t at = 0;
      while (at < splices.size() && !splices[at].first.IsSame(f))
        ++at;
      if (at == splices.size())
        splices.push_back({f, {}});
      splices[at].second.push_back({old, two});
      for (int i = 1; i <= old.Extent(); ++i)
        for (const TopoDS_Edge& e : two)
          mh->AddModified(old(i), e);
    }
    TopoDS_Compound pair;
    BRep_Builder    bb;
    bb.MakeCompound(pair);
    for (const TopoDS_Face& f : made)
      bb.Add(pair, f);
    rs->Replace(region.front(), pair);
    for (size_t i = 1; i < region.size(); ++i)
      rs->Remove(region[i]);
    for (const TopoDS_Face& f : region)
      for (const TopoDS_Face& m : made)
        mh->AddModified(f, m);
    for (const auto& [e, f] : ends)
      end_tori.Add(f);
  }
  if (splices.empty())
    return;
  for (const auto& [f, runs] : splices)
  {
    const std::optional<TopoDS_Face> nf = spliced(f, runs);
    if (!nf)
      return;
    rs->Replace(f, *nf);
    mh->AddModified(f, *nf);
  }
  const TopoDS_Shape out = rs->Apply(r);
  if (!BRepCheck_Analyzer(out).IsValid())
    return;
  if (h.IsNull())
    h = new BRepTools_History();
  h->Merge(mh);
  r = out;
  merge_split_tori(input, end_tori, r, h);
}

// Whether a new vertex's tolerance ball reaches another vertex of `r` (what makes a body with OCCT's far-off blend
// corners self-intersect).
static bool loose_vertices_overlap(const TopoDS_Shape& input, const TopoDS_Shape& r)
{
  ShapeIMap old, all;
  TopExp::MapShapes(input, TopAbs_VERTEX, old);
  TopExp::MapShapes(r, TopAbs_VERTEX, all);
  const double loose = 10 * Precision::Confusion();
  for (int i = 1; i <= all.Extent(); ++i)
  {
    const TopoDS_Vertex& v = TopoDS::Vertex(all(i));
    const double         t = BRep_Tool::Tolerance(v);
    if (old.Contains(v) || t <= loose)
      continue;
    const gp_Pnt p = BRep_Tool::Pnt(v);
    for (int j = 1; j <= all.Extent(); ++j)
    {
      const TopoDS_Vertex& w = TopoDS::Vertex(all(j));
      if (j != i && p.Distance(BRep_Tool::Pnt(w)) < t + BRep_Tool::Tolerance(w))
        return true;
    }
  }
  return false;
}

// The loosest vertex `r` has that `input` hasn't.
static double new_vertex_tolerance(const TopoDS_Shape& input, const TopoDS_Shape& r)
{
  ShapeIMap old, all;
  TopExp::MapShapes(input, TopAbs_VERTEX, old);
  TopExp::MapShapes(r, TopAbs_VERTEX, all);
  double worst = 0;
  for (int i = 1; i <= all.Extent(); ++i)
    if (!old.Contains(all(i)))
      worst = std::max(worst, BRep_Tool::Tolerance(TopoDS::Vertex(all(i))));
  return worst;
}

// A blend's new faces finished: approximated ones made analytic, then a full round's two faces on one cylinder one
// face (B-spline blends of a full round too: the analytic step first), a corner's two sphere patches one. A studio
// saved before (legacy_blend_finish) keeps the old order: the merges first.
static void finish_blend_faces(const TopoDS_Shape& input, TopoDS_Shape& r, HHist& h)
{
  if (legacy_blend_finish())
  {
    merge_full_rounds(input, r, h);
    merge_corner_spheres(input, r, h);
    analytic_blend_faces(input, r, h);
    return;
  }
  analytic_blend_faces(input, r, h);
  merge_full_rounds(input, r, h);
  merge_corner_spheres(input, r, h);
  true_ball_over_rims(input, r, h);
  rim_seams_off_joints(input, r, h);
}

// Whether an edge left out, under a quarter of the round's radius long, meets the end of one rounded edge, or the far
// end of a left-out edge under 1.25 r from it with no rounded edge there: a step the as-is round's corners overshoot (a
// user's dock: R 0.38 over a 0.08 mm step, 0.41 mm on from Rib Round Dizi's groove rims), so the working scale's is
// built. Not where two rounded edges meet beside it (the dock's Halka Round, whose as-is round is kept).
static bool short_step_beside(const TopoDS_Shape& input, const std::vector<TopoDS_Edge>& edges, double r)
{
  ShapeIMap chosen;
  for (const TopoDS_Edge& e : edges)
    chosen.Add(e);
  ShapeAncMap ve;
  TopExp::MapShapesAndUniqueAncestors(input, TopAbs_VERTEX, TopAbs_EDGE, ve);
  const auto rounded_at = [&](const TopoDS_Shape& v) {
    int n = 0;
    if (const ShapeList* es = ve.Seek(v))
      for (ShapeList::Iterator it(*es); it.More(); it.Next())
        n += chosen.Contains(it.Value()) ? 1 : 0;
    return n;
  };
  const auto short_left_out = [&](const TopoDS_Shape& v, const TopoDS_Shape& from) {
    if (const ShapeList* es = ve.Seek(v))
      for (ShapeList::Iterator it(*es); it.More(); it.Next())
      {
        const TopoDS_Edge& x = TopoDS::Edge(it.Value());
        if (chosen.Contains(x) || x.IsSame(from) || BRep_Tool::Degenerated(x))
          continue;
        if (GCPnts_AbscissaPoint::Length(BRepAdaptor_Curve(x)) < 0.25 * r)
          return true;
      }
    return false;
  };
  for (const TopoDS_Edge& e : edges)
    for (TopExp_Explorer v(e, TopAbs_VERTEX); v.More(); v.Next())
    {
      const ShapeList* es = ve.Seek(v.Current());
      if (es == nullptr || rounded_at(v.Current()) != 1)
        continue;
      if (short_left_out(v.Current(), TopoDS_Shape()))
        return true;
      const gp_Pnt p = BRep_Tool::Pnt(TopoDS::Vertex(v.Current()));
      for (ShapeList::Iterator it(*es); it.More(); it.Next())
      {
        const TopoDS_Edge& x = TopoDS::Edge(it.Value());
        if (chosen.Contains(x) || BRep_Tool::Degenerated(x))
          continue;
        TopoDS_Vertex a, b;
        TopExp::Vertices(x, a, b);
        const TopoDS_Vertex& w = a.IsSame(v.Current()) ? b : a;
        if (w.IsNull() || w.IsSame(v.Current()) || p.Distance(BRep_Tool::Pnt(w)) >= 1.25 * r || rounded_at(w) != 0)
          continue;
        if (short_left_out(w, x))
          return true;
      }
    }
  return false;
}

// OCCT's fillet built within a bound of work (its math solves, patch 0030's break hook): false where it fails or runs
// out (isaac-ball 850efe's Fillet 3: one B-spline edge's round, its approximation inserting points without end).
// The kernel and model tests' fillets take 5410 at most; 850efe's took 203k, then ran 30 s. NOSHAPE_WORK_TRACE=1
// prints each build's work.
constexpr uint64_t FILLET_WORK = 50000;
static bool build_fillet_bounded(BRepFilletAPI_MakeFillet& mk)
{
  const ScopedWork work(t_fillet_work != 0 ? t_fillet_work : FILLET_WORK);
  t_fillet_spent = false;
  try
  {
    mk.Build();
  }
  catch (const Standard_Failure&)
  {
    if (!work.w.hit)
      throw;
  }
  t_fillet_spent = work.w.hit;
  t_fillet_used  = work.w.used;
  if (std::getenv("NOSHAPE_WORK_TRACE"))
    std::fprintf(stderr, "work: fillet %llu steps%s\n", (unsigned long long)work.w.used, work.w.hit ? " (spent)" : "");
  return !work.w.hit && mk.IsDone();
}

// The loosest edge or vertex `r` has that `input` hasn't.
static double new_tolerance(const TopoDS_Shape& input, const TopoDS_Shape& r)
{
  ShapeIMap old, all;
  TopExp::MapShapes(input, TopAbs_EDGE, old);
  TopExp::MapShapes(r, TopAbs_EDGE, all);
  double worst = new_vertex_tolerance(input, r);
  for (int i = 1; i <= all.Extent(); ++i)
    if (!old.Contains(all(i)))
      worst = std::max(worst, BRep_Tool::Tolerance(TopoDS::Edge(all(i))));
  return worst;
}

// Whether a round of this size with new edges and corners this loose may have slits between its faces, which BRepCheck
// takes as closed (an Infento pedal's R 1.5 mm built in metres: corners 0.6 mm apart, 5.1 mm³ off).
static bool too_loose(double tolerance, double size)
{
  return tolerance > std::max(1e-2 * size, 10 * Precision::Confusion());
}

// Whether a round this loose is built again: of 68 of the parity documents' rounds loose by a hundredth to a tenth of
// their size, 60 came out the same again, or no tighter.
static bool worth_building_again(double tolerance, double size)
{
  return tolerance > std::max(1e-1 * size, 10 * Precision::Confusion());
}

// Whether corners this loose are lost: OCCT makes one of two up to a round's strip apart (a lofted shell's rim, R 1.2 mm: the
// strip cut across at four corners 1 mm wide), and every later Boolean takes what lies that near for one point.
static bool corners_lost(double tolerance, double size)
{
  return tolerance > 0.25 * size;
}

// Its faces, and how many of them are exact (planes, cylinders, cones, spheres, tori).
static std::pair<int, int> face_kinds(const TopoDS_Shape& s)
{
  std::pair<int, int> n{0, 0};
  for (TopExp_Explorer x(s, TopAbs_FACE); x.More(); x.Next())
  {
    ++n.first;
    n.second += BRepAdaptor_Surface(TopoDS::Face(x.Current()), false).GetType() < GeomAbs_BezierSurface ? 1 : 0;
  }
  return n;
}

// Whether the round `b` may replace the loose `a`: a mitre walked anew can leave a sliver beside a seam, or a patch
// where `a` has the ball's sphere.
static bool as_clean(const TopoDS_Shape& a, const TopoDS_Shape& b)
{
  const auto [faces, exact] = face_kinds(a);
  const auto [others, others_exact] = face_kinds(b);
  return others <= faces && others_exact >= exact;
}

// valid_changed of a finished blend `r` of `sc.shape` as it will be back at the part's own scale: only its new faces are
// scaled back and checked.
static bool valid_finished(const Scaled& sc, const TopoDS_Shape& r)
{
  const KernelTimer timer("blend.final_check");
  if (sc.to.IsNull())
    return valid_changed(sc.shape, r);
  // (An edge the part came in with on one face only isn't the blend's: asm-isaac-ball's a2e4a2.)
  if (r.IsNull() || (!closed_and_oriented(r) && closed_and_oriented(sc.shape)))
    return false;
  ShapeIMap old;
  TopExp::MapShapes(sc.shape, TopAbs_FACE, old);
  TopoDS_Compound changed;
  BRep_Builder    B;
  B.MakeCompound(changed);
  int n = 0;
  for (TopExp_Explorer e(r, TopAbs_FACE); e.More(); e.Next())
    if (!old.Contains(e.Current()))
    {
      B.Add(changed, e.Current());
      ++n;
    }
  if (n == 0)
    return true;
  gp_Trsf t;
  t.SetScale(gp_Pnt(0, 0, 0), 1.0 / sc.factor);
  const TopoDS_Shape back = BRepBuilderAPI_Transform(changed, t, true).Shape();
  BudgetHold hold;
  return BRepCheck_Analyzer(back, true, n > 16).IsValid();
}

static void note_invalid_blend(const char* what, const char* where)
{
  if (std::getenv("NOSHAPE_BLEND_DEBUG"))
    std::fprintf(stderr, "invalid %s %s\n", what, where);
}

// The blend built on `input` scaled by `factor`, back at the input's scale.
static std::pair<TopoDS_Shape, HHist> blend_at(double factor, const TopoDS_Shape& input, bool checked, double size, const char* what,
                                               const MakeBuild& make, bool failed_already, const std::function<bool(bool)>& hopeless)
{
  const KernelTimer timer("blend.scaled");
  const Scaled sc(input, factor);
  auto [r, h] = checked_blend(sc.shape, make(sc), checked, size * sc.factor, what, failed_already && sc.factor == 1.0, hopeless);
  if (checked)
  {
    const TopoDS_Shape built   = r;
    const HHist        built_h = h;
    {
      const KernelTimer timer("blend.scaled.finish");
      finish_blend_faces(sc.shape, r, h);
      join_split_lines(sc.shape, r, h);
    }
    // (Its checks are at the working scale, before the finish: a boss's foot arc's round left a wall crossing itself,
    // FILLET-FOOT-ONE-SIDE. An invalid part's blend stays as it is.)
    if (!valid_finished(sc, r) && valid_shape(input))
    {
      note_invalid_blend(what, "finished at the working scale");
      if (!valid_finished(sc, built))
      {
        note_invalid_blend(what, "as built too");
        fail_op(std::string(what) + " failed");
      }
      r = built;
      h = built_h;
    }
  }
  return sc.unscaled(r, h);
}

// `make`, its first build stopped where it is tight but has more faces than the round it would replace.
struct UncleanBlend
{
};
static MakeBuild stopped_unclean(const MakeBuild& make, const TopoDS_Shape& loose, const char* what, double size)
{
  return [&make, faces = face_kinds(loose).first, what, size](const Scaled& sc) -> BlendBuild {
    return [&sc, build = make(sc), faces, what, size](double scale, TopoDS_Shape& r, HHist& h) {
      if (!build(scale, r, h))
        return false;
      if (scale != 1.0 || face_kinds(r).first <= faces)
        return true;
      TopoDS_Shape done = r;
      HHist        hd   = h;
      finish_blend_faces(sc.shape, done, hd);
      join_split_lines(sc.shape, done, hd);
      if (face_kinds(done).first <= faces || too_loose(new_tolerance(sc.shape, done), size * sc.factor))
        return true;
      if (std::getenv("NOSHAPE_BLEND_DEBUG"))
        std::fprintf(stderr, "loose %s: tight with %d faces for %d\n", what, face_kinds(done).first, faces);
      throw UncleanBlend();
    };
  };
}

// checked_blend's retries off in here where `off`.
struct RetriesOff
{
  const bool was = blend_retries();
  explicit RetriesOff(bool off) { set_blend_retries(was && !off); }
  ~RetriesOff() { set_blend_retries(was); }
  RetriesOff(const RetriesOff&) = delete;
  RetriesOff& operator=(const RetriesOff&) = delete;
};

// A loose round's new try costs about what the round did, its walk being the same: twice its work, or it won't come out
// (c2-opt-loft-continuity's edge spent the whole bound, eight times the round's, half of the fillet's time).
constexpr uint64_t LEAST_RETRY_WORK = 4000;
struct RetryWork
{
  const uint64_t was = t_fillet_work;
  explicit RetryWork(uint64_t used)
  {
    if (used != 0)
      t_fillet_work = std::min(was != 0 ? was : FILLET_WORK, std::max(2 * used, LEAST_RETRY_WORK));
  }
  ~RetryWork() { t_fillet_work = was; }
  RetryWork(const RetryWork&) = delete;
  RetryWork& operator=(const RetryWork&) = delete;
};

// The same where it comes out valid and tight, and may replace the loose round `loose` (`unclean`: tight, but it may not).
static std::optional<std::pair<TopoDS_Shape, HHist>> tight_blend_at(double factor, const TopoDS_Shape& input, double size, const char* what,
                                                                    const MakeBuild& make, const std::function<bool(bool)>& hopeless,
                                                                    const TopoDS_Shape& loose = {}, bool* unclean = nullptr)
{
  try
  {
    // (One build each: c2-surf-workshop-split's 1 mm round took 3.5 s of retries for nothing.)
    const RetriesOff once(true);
    auto b = blend_at(factor, input, true, size, what, loose.IsNull() ? make : stopped_unclean(make, loose, what, size), false,
                      loose.IsNull() ? hopeless : std::function<bool(bool)>());
    if (too_loose(new_tolerance(input, b.first), size))
      return std::nullopt;
    if (!loose.IsNull() && !as_clean(loose, b.first))
    {
      if (unclean != nullptr)
        *unclean = true;
      return std::nullopt;
    }
    if (valid_shape(b.first))
      return b;
  }
  catch (const UncleanBlend&)
  {
    if (unclean != nullptr)
      *unclean = true;
  }
  catch (const std::exception& x)
  {
    if (std::strstr(x.what(), "cancelled") != nullptr)
      throw;
  }
  return std::nullopt;
}

// OCCT's walk along a mitre can fail at one scale only: the scale tried where the working one doesn't do.
static double other_scale()
{
  return working_scale() / 10;
}

// How far a loose round's faces may be from closing, of the volume it changes, for it to stay as built: a second build
// moved those below this by 3e-4 of the round at most.
static constexpr double LOOSE_ROUND_CLOSES = 1e-3;

OpOut scaled_blend(const TopoDS_Shape& input, bool checked, double size, const char* what,
                   const MakeBuild& make, bool step_beside = false, const std::function<bool(bool)>& hopeless = {})
{
  bool as_is_failed = false;
  std::optional<std::pair<TopoDS_Shape, HHist>> loose;
  uint64_t loose_work = 0;
  t_fillet_used       = 0;
  // (Where the as-is round wouldn't be kept, its build is skipped: the working scale's is the result either way.)
  const bool scale_first = step_beside && working_scale() != 1.0;
  if (checked && !scale_first)
  {
    const Scaled as_is(input, 1.0);
    TopoDS_Shape r;
    HHist        h;
    bool         ok = false;
    try
    {
      const KernelTimer timer("blend.as_is");
      ok = make(as_is)(1.0, r, h);
    }
    catch (const Standard_Failure&)
    {
    }
    as_is_failed        = !ok;
    const uint64_t used = t_fillet_used;
    bool           valid = false;
    {
      const KernelTimer timer("blend.as_is_check");
      valid = ok && valid_changed(input, r);
    }
    // Kept (documents regenerate as before: a blend at the working scale may have other faces, and later features'
    // references would move, qa BLEND-TOL-REGEN-CHANGES), its new tolerances what they need.
    // A round of an edge in several faces, its caller building it otherwise: as built.
    if (valid && blend_split_raw() && !h.IsNull())
    {
      bool split = false;
      for (TopExp_Explorer x(input, TopAbs_EDGE); x.More() && !split; x.Next())
      {
        int faces = 0;
        for (ShapeList::Iterator it(h->Generated(x.Current())); it.More(); it.Next())
          faces += it.Value().ShapeType() == TopAbs_FACE ? 1 : 0;
        split = faces > 1;
      }
      if (split)
      {
        if (working_scale() != 1.0 && corners_lost(new_vertex_tolerance(input, r), size))
        {
          const auto b = tight_blend_at(working_scale(), input, size, what, make, hopeless);
          if (b && as_clean(r, b->first))
            return make_result({input}, b->first, b->second.get());
        }
        note_blend_raw_returned();
        return as_is.finish(r, h);
      }
    }
    if (valid)
    {
      const KernelTimer timer("blend.finish");
      finish_blend_faces(input, r, h);
      join_split_lines(input, r, h);
      // OCCT's corners far off whose loose vertices take in others (a user's dock: R 0.8 over a 0.1 mm step, corners
      // 0.5 mm off, a self-intersecting body): the working scale's blend instead.
      // Nor where a corner is looser than the round is big (c2-impeller-loft's Fillet Flansch zum Stroemungskanal,
      // 0.8 mm: corners 0.4 mm off the floor they end on, 1.14 mm tolerance, which every later Boolean of ours declines).
      if ((std::isfinite(tighten_new_tolerances(input, r, accurate(input))) || !loose_vertices_overlap(input, r)) &&
          new_vertex_tolerance(input, r) <= size)
      {
        if (valid_finished(as_is, r) || !valid_shape(input))
        {
          // (A chamfer has no mitre to walk: as built, rings-loft's overlapping ones are refused from it.)
          if (working_scale() == 1.0 || std::strcmp(what, "chamfer") == 0 || !worth_building_again(new_tolerance(input, r), size))
            return as_is.finish(r, h);
          loose      = {r, h};
          loose_work = used;
        }
        else
          note_invalid_blend(what, "as it is, finished");
      }
    }
  }
  const auto result = [&](const std::pair<TopoDS_Shape, HHist>& b) { return make_result({input}, b.first, b.second.get()); };
  if (!loose)
    return result(blend_at(checked ? working_scale() : 1.0, input, checked, size, what, make, checked && as_is_failed, hopeless));
  const bool    debug = std::getenv("NOSHAPE_BLEND_DEBUG") != nullptr;
  const auto    all   = std::numeric_limits<size_t>::max();
  const OcShape was(input), old(loose->first);
  const auto    about = volume_change_within(was, old, 0, all);
  // (Loose by its tolerance only, its faces close: nothing to build again for, motor-mount-jack's 1 mm rims.)
  // (Measured finer where the quick measure leaves it open: not where it says open by more than the round itself.)
  const auto closes = [&] {
    const double round = std::abs(about[0]), open = closing_error(was, old, 1);
    return open <= LOOSE_ROUND_CLOSES * round || (open < round && closing_error(was, old, 4) <= LOOSE_ROUND_CLOSES * round);
  };
  if (!about.empty() && closes())
  {
    if (debug)
      std::fprintf(stderr, "loose %s closes: %.3g mm for a size of %.3g mm\n", what, new_tolerance(input, loose->first) * 1e3, size * 1e3);
    return result(*loose);
  }
  if (debug)
    std::fprintf(stderr, "loose %s built again: %.3g mm for a size of %.3g mm\n", what, new_tolerance(input, loose->first) * 1e3, size * 1e3);
  // (Tight with more faces at the working scale: the other scale's has them too, a user's dock's 0.5 mm round.)
  const RetryWork bound(loose_work);
  bool            unclean = false;
  auto            b       = tight_blend_at(working_scale(), input, size, what, make, hopeless, loose->first, &unclean);
  if (!b && !unclean)
    b = tight_blend_at(other_scale(), input, size, what, make, hopeless, loose->first);
  if (!b)
  {
    if (debug)
      std::fprintf(stderr, "loose %s kept: %.3g mm for a size of %.3g mm\n", what, new_tolerance(input, loose->first) * 1e3, size * 1e3);
    return result(*loose);
  }
  // (The same volume: the loose one stays, a document's references hold.)
  // (A loose one that lost its corners goes in any case.)
  if (corners_lost(new_vertex_tolerance(input, loose->first), size))
    return result(*b);
  // (By the faces they don't share, quick measures first: three whole parts' volumes took half of motor-mount-jack's
  // 0.1 s. Both quick ones alike: a loose corner's folded face counts in both, or its round looks unchanged.)
  const OcShape now(b->first);
  const auto    moved = volume_change_within(old, now, 0, all);
  if (!about.empty() && !moved.empty() && std::abs(moved[0]) - moved[1] > 1e-4 * (std::abs(about[0]) + about[1]))
    return result(*b);
  const double apart = std::abs(volume_change(old, now));
  const bool   told  = !about.empty() && std::abs(apart - 1e-4 * std::abs(about[0])) > 1e-3 * about[1];
  const double kept  = std::abs(told ? about[0] : volume_change(was, old));
  if (debug)
    std::fprintf(stderr, "loose %s: %.6g mm3 apart, the round %.6g mm3 (quick %.6g)\n", what, apart * 1e9, kept * 1e9, about.empty() ? 0.0 : about[0] * 1e9);
  return result(apart > 1e-4 * kept ? *b : *loose);
}

// Images of `x` through `h` (null: unchanged), or nothing when removed.
void add_images(const HHist& h, const TopoDS_Shape& x, const TopoDS_Shape& from, const HHist& r)
{
  if (h.IsNull())
  {
    r->AddModified(from, x);
    return;
  }
  const ShapeList g = h->Generated(x);
  for (ShapeList::Iterator it(g); it.More(); it.Next())
    r->AddGenerated(from, it.Value());
  if (h->IsRemoved(x))
    return;
  const ShapeList& m = h->Modified(x);
  if (m.IsEmpty())
    r->AddModified(from, x);
  for (ShapeList::Iterator it(m); it.More(); it.Next())
    r->AddModified(from, it.Value());
}

// A fillet whose edges end against a face they don't bound (live G46: a
// fillet after a chamfer ends on the chamfer face) where OCCT can't run the
// fillet out: built on the part without those faces (removed, their
// neighbours extended back), then trimmed back to the part. That is the
// solid Parasolid makes (G46: 44487.2158 mm³, 9/21/14 faces/edges/vertices
// against Onshape's 44487.2085, 9/21/14). Null when it doesn't apply.
// Its face removal's work bound (break-hook and progress checks): ~0.5 s of it on vibe5 (~4 us a step), 55 times the
// blend corpus' cases where it works (2,727 steps; NOSHAPE_WORK_TRACE=1 prints them).
constexpr uint64_t PAST_END_DEFEATURE_WORK = 150000;
std::optional<std::pair<TopoDS_Shape, HHist>> fillet_past_end_faces(const TopoDS_Shape& input, const std::vector<TopoDS_Edge>& es,
                                                                   const std::vector<double>& rs)
{
  ShapeAncMap e2f, v2f;
  TopExp::MapShapesAndAncestors(input, TopAbs_EDGE, TopAbs_FACE, e2f);
  TopExp::MapShapesAndAncestors(input, TopAbs_VERTEX, TopAbs_FACE, v2f);
  ShapeIMap ends;
  for (const TopoDS_Edge& e : es)
  {
    const ShapeList* own = e2f.Seek(e);
    BRepAdaptor_Curve c(e);
    for (TopExp_Explorer v(e, TopAbs_VERTEX); v.More(); v.Next())
    {
      const ShapeList* at = v2f.Seek(v.Current());
      if (at == nullptr)
        continue;
      gp_Pnt p;
      gp_Vec t;
      c.D1(BRep_Tool::Parameter(TopoDS::Vertex(v.Current()), e), p, t);
      for (ShapeList::Iterator it(*at); it.More(); it.Next())
      {
        bool mine = false;
        if (own != nullptr)
          for (ShapeList::Iterator o(*own); o.More(); o.Next())
            mine = mine || o.Value().IsSame(it.Value());
        BRepAdaptor_Surface a(TopoDS::Face(it.Value()), false);
        if (mine || a.GetType() != GeomAbs_Plane)
          continue;
        // An end face square to the edge is where OCCT runs a fillet out
        // itself; removing it can't help, and some sets of them (a block's
        // two sides) make the removal return a sliver, depending on the
        // order of the faces.
        if (t.Magnitude() > 1e-12 && t.Normalized().IsParallel(a.Plane().Axis().Direction(), 1e-9))
          continue;
        ends.Add(it.Value());
      }
    }
  }
  if (ends.IsEmpty())
    return std::nullopt;
  for (int i = 1; i <= ends.Extent(); ++i)
    for (const TopoDS_Edge& e : es)
      for (TopExp_Explorer x(ends(i), TopAbs_EDGE); x.More(); x.Next())
        if (x.Current().IsSame(e))
          return std::nullopt;
  try
  {
    BRepAlgoAPI_Defeaturing df;
    df.SetShape(input);
    ShapeList faces;
    for (int i = 1; i <= ends.Extent(); ++i)
      faces.Append(ends(i));
    df.AddFacesToRemove(faces);
    df.SetToFillHistory(true);
    {
      // (Bounded by work, not time, so the fallback applies alike on any machine: removing two faces of a knob's grip
      // took 68 s and gave nothing, dx's FILLET-31S-FAIL; where it works, 9-13 ms in the blend corpus.)
      const KernelTimer timer("blend.past_end.defeature");
      const ScopedWork  step(PAST_END_DEFEATURE_WORK);
      try
      {
        df.Build(new_cancel_indicator()->Start());
      }
      catch (const Standard_Failure&)
      {
        return std::nullopt;
      }
      if (std::getenv("NOSHAPE_WORK_TRACE"))
        std::fprintf(stderr, "work: blend.past_end.defeature %llu steps%s\n", (unsigned long long)step.w.used, step.w.hit ? " (spent)" : "");
      if (step.w.hit)
        return std::nullopt;
    }
    if (!df.IsDone() || df.HasErrors())
      return std::nullopt;
    const TopoDS_Shape full = df.Shape();
    if (!BRepCheck_Analyzer(full).IsValid())
      return std::nullopt;
    HHist              h1   = history_of({input}, df);
    BRepFilletAPI_MakeFillet mk(full);
    for (size_t i = 0; i < es.size(); ++i)
    {
      const ShapeList im = images_of(h1, es[i]);
      if (im.Extent() != 1)
        return std::nullopt;
      mk.Add(rs[i], TopoDS::Edge(im.First()));
    }
    // OCCT's fillet can crash on the extended part (qa FILLET-SEGV:
    // ChFi3d_Builder::PerformIntersectionAtEnd): then this doesn't apply.
    bool built = false;
    if (!run_guarded([&] { built = build_fillet_bounded(mk); }) || !built)
      return std::nullopt;
    HHist        h2      = history_of({full}, mk);
    TopoDS_Shape rounded = mk.Shape();
    HHist        corners;
    rounded = exact_vertex_blends(rounded, corners);
    if (!corners.IsNull())
      h2 = compose(full, h2, corners);
    BRepAlgoAPI_Common cm; // (not the two-shape constructor: it builds at once)
    ShapeList          cm_args, cm_tools;
    cm_args.Append(rounded);
    cm_tools.Append(input);
    cm.SetArguments(cm_args);
    cm.SetTools(cm_tools);
    cm.SetToFillHistory(true);
    cm.Build(new_cancel_indicator()->Start());
    if (!cm.IsDone() || cm.HasErrors())
      return std::nullopt;
    TopoDS_Shape out = cm.Shape();
    int solids = 0;
    for (TopExp_Explorer x(out, TopAbs_SOLID); x.More(); x.Next())
      ++solids;
    if (!valid_shape(out) || solids != 1)
      return std::nullopt;
    HHist h3 = history_of({rounded, input}, cm);
    // Every input shape's images: through the rounded part, and as an
    // argument of the trim itself; removed only when both lose it.
    HHist through = compose(input, compose(input, h1, h2), h3);
    HHist r       = new BRepTools_History();
    for (TopAbs_ShapeEnum k : {TopAbs_FACE, TopAbs_EDGE, TopAbs_VERTEX})
    {
      ShapeIMap in;
      TopExp::MapShapes(input, k, in);
      for (int i = 1; i <= in.Extent(); ++i)
      {
        const TopoDS_Shape& x = in(i);
        HHist               one = new BRepTools_History();
        add_images(through, x, x, one);
        add_images(h3, x, x, one);
        const ShapeList m = one->Modified(x);
        const ShapeList g = one->Generated(x);
        ShapeIMap       seen;
        bool            any = false;
        for (ShapeList::Iterator it(m); it.More(); it.Next())
        {
          if (seen.Contains(it.Value()))
            continue;
          seen.Add(it.Value());
          any = true;
          if (!it.Value().IsSame(x))
            r->AddModified(x, it.Value());
        }
        for (ShapeList::Iterator it(g); it.More(); it.Next())
        {
          r->AddGenerated(x, it.Value());
          any = true;
        }
        if (!any)
          r->Remove(x);
      }
    }
    return std::make_pair(out, r);
  }
  catch (const Standard_Failure&)
  {
    return std::nullopt;
  }
}

// Every input shape's images through either history (both from `input`): removed only when both lose it.
HHist either_path(const TopoDS_Shape& input, const HHist& a, const HHist& b)
{
  HHist r = new BRepTools_History();
  for (TopAbs_ShapeEnum k : {TopAbs_FACE, TopAbs_EDGE, TopAbs_VERTEX})
  {
    ShapeIMap in;
    TopExp::MapShapes(input, k, in);
    for (int i = 1; i <= in.Extent(); ++i)
    {
      const TopoDS_Shape& x   = in(i);
      HHist               one = new BRepTools_History();
      add_images(a, x, x, one);
      add_images(b, x, x, one);
      ShapeIMap seen;
      bool      any = false;
      const ShapeList m = one->Modified(x);
      for (ShapeList::Iterator it(m); it.More(); it.Next())
      {
        if (seen.Contains(it.Value()))
          continue;
        seen.Add(it.Value());
        any = true;
        if (!it.Value().IsSame(x))
          r->AddModified(x, it.Value());
      }
      const ShapeList g = one->Generated(x);
      for (ShapeList::Iterator it(g); it.More(); it.Next())
      {
        r->AddGenerated(x, it.Value());
        any = true;
      }
      if (!any)
        r->Remove(x);
    }
  }
  return r;
}

// Rounds of edge groups that share no vertex but overlap (a gear's two root edges 1.24 mm apart at R0.72,
// cf-spur-gear: the root face goes, OCCT can't trim one round by the other): each group rounded on its own, the part
// their common, as Parasolid's overlapping rounds are (each round only takes material off by its own edges: convex
// rounds only). Null when it doesn't apply.
std::optional<std::pair<TopoDS_Shape, HHist>> fillet_by_groups(const TopoDS_Shape& input, const std::vector<TopoDS_Edge>& es,
                                                              const std::vector<double>& rs)
{
  const size_t        n = es.size();
  std::vector<size_t> root(n);
  for (size_t i = 0; i < n; ++i)
    root[i] = i;
  auto find = [&](size_t i) {
    while (root[i] != i)
      i = root[i] = root[root[i]];
    return i;
  };
  for (size_t i = 0; i < n; ++i)
    for (size_t j = i + 1; j < n; ++j)
    {
      bool shared = false;
      for (TopExp_Explorer a(es[i], TopAbs_VERTEX); a.More() && !shared; a.Next())
        for (TopExp_Explorer b(es[j], TopAbs_VERTEX); b.More() && !shared; b.Next())
          shared = a.Current().IsSame(b.Current());
      if (shared)
        root[find(i)] = find(j);
    }
  std::vector<std::vector<size_t>> groups;
  {
    std::vector<int> slot(n, -1);
    for (size_t i = 0; i < n; ++i)
    {
      const size_t g = find(i);
      if (slot[g] < 0)
      {
        slot[g] = (int)groups.size();
        groups.emplace_back();
      }
      groups[(size_t)slot[g]].push_back(i);
    }
  }
  if (groups.size() < 2)
    return std::nullopt;
  // Groups whose rounds can't meet (their edges' boxes apart by more than two of the largest radius) rounded together,
  // in one layer: a Common per layer, not per group (isaac-ball 00f1d4's Fillet 6: 16 slot edges, the 16 Commons
  // 5.0 s). A layer OCCT can't round as one goes group by group.
  double rmax = 0;
  for (double r : rs)
    rmax = std::max(rmax, r);
  std::vector<Bnd_Box> boxes(groups.size());
  for (size_t g = 0; g < groups.size(); ++g)
  {
    for (size_t i : groups[g])
      BRepBndLib::Add(es[i], boxes[g]);
    boxes[g].Enlarge(rmax + Precision::Confusion());
  }
  std::vector<std::vector<size_t>> layers;
  for (size_t g = 0; g < groups.size(); ++g)
  {
    auto apart = [&](const std::vector<size_t>& layer) {
      return std::all_of(layer.begin(), layer.end(), [&](size_t o) { return boxes[g].IsOut(boxes[o]); });
    };
    auto it = std::find_if(layers.begin(), layers.end(), apart);
    if (it == layers.end())
      layers.push_back({g});
    else
      it->push_back(g);
  }
  try
  {
    ShapeIMap input_faces;
    TopExp::MapShapes(input, TopAbs_FACE, input_faces);
    // The input rounded at the edges `idx`, checked; null where OCCT can't.
    auto rounded_at = [&](const std::vector<size_t>& idx) -> std::optional<std::pair<TopoDS_Shape, HHist>> {
      BRepFilletAPI_MakeFillet mk(input);
      for (size_t i : idx)
        mk.Add(rs.size() == es.size() ? rs[i] : rs[0], es[i]);
      bool built = false;
      if (!run_guarded([&] { built = build_fillet_bounded(mk); }) || !built)
        return std::nullopt;
      HHist        h       = history_of({input}, mk);
      TopoDS_Shape rounded = mk.Shape();
      HHist        corners;
      rounded = exact_vertex_blends(rounded, corners);
      if (!corners.IsNull())
        h = compose(input, h, corners);
      if (!valid_shape(rounded))
        return std::nullopt;
      // Material off: by the faces the round changed alone (the whole part's volume, before and after, was 8.5 s of
      // c2-impeller-loft's Fillet Flansch zum Stroemungskanal, its next group then failing in 0.2 s).
      ShapeIMap rounded_faces;
      TopExp::MapShapes(rounded, TopAbs_FACE, rounded_faces);
      std::vector<TopoDS_Shape> changed;
      Bnd_Box                   box;
      for (TopExp_Explorer x(rounded, TopAbs_FACE); x.More(); x.Next())
        if (!input_faces.Contains(x.Current()))
        {
          changed.push_back(x.Current());
          BRepBndLib::Add(x.Current(), box);
        }
      for (TopExp_Explorer x(input, TopAbs_FACE); x.More(); x.Next())
        if (!rounded_faces.Contains(x.Current()))
        {
          changed.push_back(x.Current().Reversed());
          BRepBndLib::Add(x.Current(), box);
        }
      if (changed.empty())
        return std::nullopt;
      double a0, b0, c0, a1, b1, c1;
      box.Get(a0, b0, c0, a1, b1, c1);
      if (!(faces_volume_precise(changed, gp_XYZ((a0 + a1) / 2, (b0 + b1) / 2, (c0 + c1) / 2)) < 0))
        return std::nullopt;
      return std::make_pair(rounded, h);
    };
    std::vector<std::pair<TopoDS_Shape, HHist>> rounds;
    for (const std::vector<size_t>& layer : layers)
    {
      std::vector<size_t> idx;
      for (size_t g : layer)
        idx.insert(idx.end(), groups[g].begin(), groups[g].end());
      if (layer.size() > 1 && layers.size() > 1)
        if (auto r = rounded_at(idx))
        {
          rounds.push_back(std::move(*r));
          continue;
        }
      for (size_t g : layer)
      {
        auto r = rounded_at(groups[g]);
        if (!r)
          return std::nullopt;
        rounds.push_back(std::move(*r));
      }
    }
    if (rounds.size() < 2)
      return std::nullopt;
    TopoDS_Shape cur   = rounds[0].first;
    HHist        cur_h = rounds[0].second;
    for (size_t k = 1; k < rounds.size(); ++k)
    {
      const auto& [rounded, h] = rounds[k];
      BRepAlgoAPI_Common cm; // (not the two-shape constructor: it builds at once)
      ShapeList          args, tools;
      args.Append(cur);
      tools.Append(rounded);
      cm.SetArguments(args);
      cm.SetTools(tools);
      cm.SetToFillHistory(true);
      cm.Build(new_cancel_indicator()->Start());
      if (!cm.IsDone() || cm.HasErrors())
        return std::nullopt;
      HHist hc = history_of({cur, rounded}, cm);
      cur_h    = either_path(input, compose(input, cur_h, hc), compose(input, h, hc));
      cur      = cm.Shape();
    }
    int solids = 0;
    for (TopExp_Explorer x(cur, TopAbs_SOLID); x.More(); x.Next())
      ++solids;
    if (!valid_shape(cur) || solids != 1)
      return std::nullopt;
    return std::make_pair(cur, cur_h);
  }
  catch (const Standard_Failure&)
  {
    return std::nullopt;
  }
}

} // namespace

// A fillet wider than the faces it rolls on, which OCCT can't build (live
// "fail preview 2": 50 mm on a top edge of a 40 x 30 x 20 mm block). Onshape
// regenerates it as the part cut by the ball's sweep: the section between the
// edge, its tangent points on the two planes and the ball's centre, less the
// ball, along the edge (24000 -> 7458.6158 mm3, matched exactly; where OCCT
// can build the fillet, the same solid as OCCT's). Only straight convex edges
// between two planes, each end closed by a plane square to the edge, no two
// edges sharing a vertex. Null when it doesn't apply.
std::optional<std::pair<TopoDS_Shape, HHist>> fillet_as_cut(const TopoDS_Shape& input, const std::vector<TopoDS_Edge>& es,
                                                            const std::vector<double>& rs, bool pieces_only)
{
  ShapeAncMap e2f, v2f;
  TopExp::MapShapesAndAncestors(input, TopAbs_EDGE, TopAbs_FACE, e2f);
  TopExp::MapShapesAndAncestors(input, TopAbs_VERTEX, TopAbs_FACE, v2f);
  // A planar face's outward normal.
  auto outward = [](const TopoDS_Face& f, gp_Vec& n) {
    BRepAdaptor_Surface a(f, false);
    if (a.GetType() != GeomAbs_Plane)
      return false;
    gp_Dir d = a.Plane().Axis().Direction();
    if (!a.Plane().Position().Direct())
      d.Reverse();
    if (f.Orientation() == TopAbs_REVERSED)
      d.Reverse();
    n = gp_Vec(d);
    return true;
  };
  // Each edge: its ends (as face 1 runs it), the two faces' normals, the radius.
  struct Piece
  {
    TopoDS_Vertex va, vb;
    gp_Pnt        a, b;
    gp_Vec        n1, n2;
    double        r;
  };
  ShapeIMap          used;
  std::vector<Piece> ps;
  for (size_t i = 0; i < es.size(); ++i)
  {
    const TopoDS_Edge& E = es[i];
    Piece              p;
    p.r = rs.size() == 1 ? rs[0] : rs[i];
    BRepAdaptor_Curve c(E);
    const ShapeList*  fl = e2f.Seek(E);
    if (c.GetType() != GeomAbs_Line || fl == nullptr || fl->Extent() != 2)
      return std::nullopt;
    const TopoDS_Face f1 = TopoDS::Face(fl->First()), f2 = TopoDS::Face(fl->Last());
    if (f1.IsSame(f2) || !outward(f1, p.n1) || !outward(f2, p.n2))
      return std::nullopt;
    // Convex: (n1 x n2) . t > 0, t the edge's direction as face 1 runs it.
    TopoDS_Edge in1;
    for (TopExp_Explorer x(f1, TopAbs_EDGE); x.More(); x.Next())
      if (x.Current().IsSame(E))
        in1 = TopoDS::Edge(x.Current());
    if (in1.IsNull())
      return std::nullopt;
    TopExp::Vertices(in1, p.va, p.vb, true);
    if (p.va.IsNull() || p.vb.IsNull() || p.va.IsSame(p.vb) || used.Contains(p.va) || used.Contains(p.vb))
      return std::nullopt;
    used.Add(p.va);
    used.Add(p.vb);
    p.a = BRep_Tool::Pnt(p.va);
    p.b = BRep_Tool::Pnt(p.vb);
    const gp_Vec t(p.a, p.b);
    if (t.Magnitude() < Precision::Confusion() || p.n1.Crossed(p.n2).Dot(t) <= 1e-9 * t.Magnitude())
      return std::nullopt;
    ps.push_back(p);
  }
  // Pieces of one line between the same two planes (a groove cut across the edge: live's fillet runs on through the
  // gap, one face over both, rounding off what material the gap leaves in the corner; dx's bracket03-mattie) are one
  // span, from the first piece's start to the last's end.
  std::vector<std::vector<size_t>> spans;
  std::vector<bool>                grouped(ps.size(), false);
  for (size_t i = 0; i < ps.size(); ++i)
  {
    if (grouped[i])
      continue;
    std::vector<size_t> g{i};
    grouped[i]      = true;
    const gp_Lin l(ps[i].a, gp_Dir(gp_Vec(ps[i].a, ps[i].b)));
    const double tol = 1e-9 * (1 + ps[i].a.Distance(ps[i].b));
    for (size_t j = i + 1; j < ps.size(); ++j)
      if (!grouped[j] && std::abs(ps[j].r - ps[i].r) <= 1e-9 * ps[i].r && l.Distance(ps[j].a) <= tol && l.Distance(ps[j].b) <= tol && gp_Vec(ps[j].a, ps[j].b).Dot(l.Direction()) > 0 &&
          ps[j].n1.IsEqual(ps[i].n1, 1e-9, 1e-9) && ps[j].n2.IsEqual(ps[i].n2, 1e-9, 1e-9))
      {
        g.push_back(j);
        grouped[j] = true;
      }
    const gp_Dir d = l.Direction();
    std::sort(g.begin(), g.end(), [&](size_t x, size_t y) { return gp_Vec(ps[i].a, ps[x].a).Dot(d) < gp_Vec(ps[i].a, ps[y].a).Dot(d); });
    spans.push_back(g);
  }
  if (pieces_only && std::none_of(spans.begin(), spans.end(), [](const std::vector<size_t>& g) { return g.size() > 1; }))
    return std::nullopt;
  ShapeList                              tools;
  std::vector<std::pair<gp_Ax1, double>> balls;
  for (const std::vector<size_t>& g : spans)
  {
    const Piece& first = ps[g.front()];
    const Piece& last  = ps[g.back()];
    const gp_Pnt a = first.a, b = last.b;
    const gp_Vec t(a, b);
    const double L = t.Magnitude();
    const gp_Vec u = t / L;
    const gp_Vec n1 = first.n1, n2 = first.n2;
    const double r  = first.r;
    // Each end of the span: three faces, the third a plane square to the edge.
    for (const TopoDS_Vertex& v : {first.va, last.vb})
    {
      const ShapeList* at = v2f.Seek(v);
      ShapeIMap        faces;
      if (at != nullptr)
        for (ShapeList::Iterator it(*at); it.More(); it.Next())
          faces.Add(it.Value());
      if (faces.Extent() != 3)
        return std::nullopt;
      bool capped = false;
      for (int k = 1; k <= 3; ++k)
      {
        gp_Vec     n;
        const bool own = faces(k).IsSame(e2f.Seek(es[g.front()])->First()) || faces(k).IsSame(e2f.Seek(es[g.front()])->Last()) ||
                         faces(k).IsSame(e2f.Seek(es[g.back()])->First()) || faces(k).IsSame(e2f.Seek(es[g.back()])->Last());
        capped = capped || (!own && outward(TopoDS::Face(faces(k)), n) && std::abs(std::abs(n.Dot(u)) - 1) < 1e-9);
      }
      if (!capped)
        return std::nullopt;
    }
    // The section: edge point, tangent point on face 1, ball centre, on face 2.
    const double half = std::acos(std::max(-1.0, std::min(1.0, n1.Dot(n2)))) / 2;
    const gp_Vec bis  = (n1 + n2).Normalized();
    const gp_Pnt C    = a.Translated(-bis * (r / std::cos(half)));
    BRepBuilderAPI_MakePolygon sec(a, C.Translated(n1 * r), C, C.Translated(n2 * r), true);
    if (!sec.IsDone())
      return std::nullopt;
    const TopoDS_Shape wedge = BRepPrimAPI_MakePrism(BRepBuilderAPI_MakeFace(sec.Wire(), true).Face(), t).Shape();
    const TopoDS_Shape ball  = BRepPrimAPI_MakeCylinder(gp_Ax2(C, gp_Dir(u)), r, L).Shape();
    BRepAlgoAPI_Cut    tool(wedge, ball);
    if (!tool.IsDone() || tool.HasErrors())
      return std::nullopt;
    tools.Append(tool.Shape());
    balls.emplace_back(gp_Ax1(C, gp_Dir(u)), r);
  }
  BRepAlgoAPI_Cut      cut;
  ShapeList            args;
  args.Append(input);
  cut.SetArguments(args);
  cut.SetTools(tools);
  cut.Build(new_cancel_indicator()->Start());
  if (!cut.IsDone() || cut.HasErrors() || !valid_shape(cut.Shape()))
    return std::nullopt;
  HHist h = history_of({input}, cut);
  // The faces the cut made: from the ball they belong to, generated by its edges.
  ShapeIMap old;
  for (TopExp_Explorer f(input, TopAbs_FACE); f.More(); f.Next())
  {
    const ShapeList& m = h->Modified(f.Current());
    for (ShapeList::Iterator it(m); it.More(); it.Next())
      old.Add(it.Value());
    if (m.IsEmpty() && !h->IsRemoved(f.Current()))
      old.Add(f.Current());
  }
  for (TopExp_Explorer f(cut.Shape(), TopAbs_FACE); f.More(); f.Next())
  {
    if (old.Contains(f.Current()))
      continue;
    BRepAdaptor_Surface a(TopoDS::Face(f.Current()), false);
    if (a.GetType() != GeomAbs_Cylinder)
      continue;
    for (size_t k = 0; k < balls.size(); ++k)
      if (std::abs(a.Cylinder().Radius() - balls[k].second) < 1e-9 * balls[k].second && gp_Lin(balls[k].first).Distance(a.Cylinder().Location()) < 1e-9 * balls[k].second)
        for (size_t i : spans[k])
          h->AddGenerated(es[i], f.Current());
  }
  return std::make_pair(cut.Shape(), h);
}

// A round on a hole's or boss's rim (a circle between a plane square to its axis and the coaxial cylinder, convex)
// whose tangent circle on the plane leaves that face: Parasolid cuts the part by the corner's revolution, the torus
// running through the faces beyond (live F5, request 2124: R6 round a Ø10 hole 5 mm from the sides, 9 faces, the top
// split in two, 6907.071682 mm³; OCCT's three torus pieces and two B-spline patches, 13 faces, 3 mm³ more). The
// section between the rim, its tangent points and the arc, padded past the two faces so the tool shares none of
// theirs, revolved about the axis and cut away; its torus face generated by the edge. Null when it doesn't apply.
static std::optional<std::pair<TopoDS_Shape, HHist>> fillet_rim_as_cut(const TopoDS_Shape& input, const TopoDS_Edge& E, double r)
{
  BRepAdaptor_Curve c(E);
  if (c.GetType() != GeomAbs_Circle)
    return std::nullopt;
  const gp_Circ circ = c.Circle();
  ShapeAncMap   e2f;
  TopExp::MapShapesAndAncestors(input, TopAbs_EDGE, TopAbs_FACE, e2f);
  const ShapeList* fl = e2f.Seek(E);
  if (fl == nullptr || fl->Extent() != 2)
    return std::nullopt;
  TopoDS_Face P, C;
  for (ShapeList::Iterator it(*fl); it.More(); it.Next())
  {
    const TopoDS_Face   f = TopoDS::Face(it.Value());
    BRepAdaptor_Surface a(f, false);
    if (a.GetType() == GeomAbs_Plane)
      P = f;
    else if (a.GetType() == GeomAbs_Cylinder)
      C = f;
  }
  if (P.IsNull() || C.IsNull())
    return std::nullopt;
  const double rho = circ.Radius();
  const gp_Pnt O   = circ.Location();
  const gp_Dir A   = circ.Axis().Direction();
  {
    const gp_Pln      pl = BRepAdaptor_Surface(P, false).Plane();
    const gp_Cylinder cy = BRepAdaptor_Surface(C, false).Cylinder();
    if (!pl.Axis().Direction().IsParallel(A, 1e-9) || !cy.Axis().Direction().IsParallel(A, 1e-9) || gp_Lin(cy.Axis()).Distance(O) > 1e-9 * rho ||
        std::abs(cy.Radius() - rho) > 1e-9 * rho)
      return std::nullopt;
  }
  // The plane's outward normal; the side of the rim the material is on (s: +1 outside the circle, a hole's; -1 inside,
  // a boss's): a point just inside the corner's quadrant is in the part, the two beside it aren't (convex).
  gp_Vec np(BRepAdaptor_Surface(P, false).Plane().Axis().Direction());
  if (!BRepAdaptor_Surface(P, false).Plane().Position().Direct())
    np.Reverse();
  if (P.Orientation() == TopAbs_REVERSED)
    np.Reverse();
  const gp_Pnt Q  = c.Value(c.FirstParameter());
  const gp_Vec er = gp_Vec(O, Q).Normalized();
  const double eps = 1e-3 * std::min(r, rho);
  BRepClass3d_SolidClassifier cls(input);
  auto inside = [&](const gp_Vec& d) {
    cls.Perform(Q.Translated(d * eps), 1e-9);
    return cls.State() == TopAbs_IN;
  };
  double s = 0;
  for (double k : {1.0, -1.0})
    if (inside(er * k - np) && !inside(-er * k - np) && !inside(er * k + np))
      s = k;
  if (s == 0 || (s < 0 && r >= rho))
    return std::nullopt;
  // Only where the round leaves the plane face: its tangent circle there not all on the face (else OCCT's is it).
  {
    BRepClass_FaceClassifier fc;
    bool                     out = false;
    for (int k = 0; k < 64 && !out; ++k)
    {
      const double t = 2 * M_PI * k / 64;
      const gp_Vec rad = (gp_Vec(circ.XAxis().Direction()) * std::cos(t) + gp_Vec(circ.YAxis().Direction()) * std::sin(t));
      fc.Perform(P, O.Translated(rad * (rho + s * r)), 1e-7);
      out = fc.State() == TopAbs_OUT;
    }
    if (!out)
      return std::nullopt;
  }
  // The section in the half-plane through Q (radius along er from the axis, height along np from the plane).
  const double pad = 0.5 * (s > 0 ? std::min(r, rho) : r);
  auto at = [&](double rad, double h) { return O.Translated(er * rad + np * h); };
  const gp_Pnt e0 = at(rho - s * pad, pad), e1 = at(rho + s * r, pad), t1 = at(rho + s * r, 0), t2 = at(rho, -r), e2 = at(rho - s * pad, -r);
  const gp_Pnt cc  = at(rho + s * r, -r);
  const gp_Pnt mid = cc.Translated(gp_Vec(cc, Q).Normalized() * r);
  const occ::handle<Geom_TrimmedCurve> arc = GC_MakeArcOfCircle(t1, mid, t2).Value();
  BRepBuilderAPI_MakeWire w;
  w.Add(BRepBuilderAPI_MakeEdge(e0, e1).Edge());
  w.Add(BRepBuilderAPI_MakeEdge(e1, t1).Edge());
  w.Add(BRepBuilderAPI_MakeEdge(arc).Edge());
  w.Add(BRepBuilderAPI_MakeEdge(t2, e2).Edge());
  w.Add(BRepBuilderAPI_MakeEdge(e2, e0).Edge());
  if (!w.IsDone())
    return std::nullopt;
  BRepBuilderAPI_MakeFace sec(w.Wire(), true);
  if (!sec.IsDone())
    return std::nullopt;
  BRepPrimAPI_MakeRevol rev(sec.Face(), gp_Ax1(O, A), 2 * M_PI);
  if (!rev.IsDone())
    return std::nullopt;
  BRepAlgoAPI_Cut cut;
  ShapeList       args, tools;
  args.Append(input);
  tools.Append(rev.Shape());
  cut.SetArguments(args);
  cut.SetTools(tools);
  cut.Build(new_cancel_indicator()->Start());
  if (!cut.IsDone() || cut.HasErrors() || !valid_shape(cut.Shape()))
    return std::nullopt;
  HHist     h = history_of({input}, cut);
  ShapeIMap old;
  for (TopExp_Explorer f(input, TopAbs_FACE); f.More(); f.Next())
  {
    const ShapeList& m = h->Modified(f.Current());
    for (ShapeList::Iterator it(m); it.More(); it.Next())
      old.Add(it.Value());
    if (m.IsEmpty() && !h->IsRemoved(f.Current()))
      old.Add(f.Current());
  }
  bool torus = false;
  for (TopExp_Explorer f(cut.Shape(), TopAbs_FACE); f.More(); f.Next())
  {
    if (old.Contains(f.Current()))
      continue;
    if (BRepAdaptor_Surface(TopoDS::Face(f.Current()), false).GetType() != GeomAbs_Torus)
      return std::nullopt;
    h->AddGenerated(E, f.Current());
    torus = true;
  }
  if (!torus)
    return std::nullopt;
  return std::make_pair(cut.Shape(), h);
}

namespace {

// A face's surface with its projector, made once for all its points (OCCT keeps a B-spline's sample grid between
// them: the impeller's Fillet Ansaugflansch zum Gehaeuse made it at each of ~2,500 Newton steps, 500 ms).
struct BallSide
{
  TopoDS_Face                f;
  occ::handle<Geom_Surface>  sf;
  GeomAPI_ProjectPointOnSurf pr;
  explicit BallSide(const TopoDS_Face& face) : f(face), sf(BRep_Tool::Surface(face))
  {
    double u0, u1, v0, v1;
    sf->Bounds(u0, u1, v0, v1);
    pr.Init(sf, u0, u1, v0, v1, Precision::Confusion());
  }
  // Signed distance into the material from the face's surface, its foot and gradient.
  double dist(const gp_Pnt& c, gp_Pnt2d& uv, gp_Vec& grad)
  {
    pr.Perform(c);
    if (pr.NbPoints() == 0)
      return std::numeric_limits<double>::quiet_NaN();
    double u, v;
    pr.LowerDistanceParameters(u, v);
    uv = gp_Pnt2d(u, v);
    gp_Pnt p;
    gp_Vec du, dv;
    sf->D1(u, v, p, du, dv);
    gp_Vec n = du.Crossed(dv);
    if (n.Magnitude() < 1e-12)
      return std::numeric_limits<double>::quiet_NaN();
    n.Normalize();
    if (f.Orientation() == TopAbs_REVERSED)
      n.Reverse();
    grad = -n; // into the material
    return gp_Vec(c, p).Dot(n);
  }
};

// The centre of a ball of radius r touching both faces' surfaces (extended past the faces) across a convex edge at P
// (tangent t), by Newton in the plane across the edge; uv1 / uv2 its feet on them. Null where there is none.
std::optional<gp_Pnt> ball_centre(BallSide& f1, BallSide& f2, const gp_Pnt& P, const gp_Vec& t, double r, gp_Pnt2d& uv1,
                                  gp_Pnt2d& uv2)
{
  gp_Vec g1, g2;
  if (t.Magnitude() < 1e-12 || std::isnan(f1.dist(P, uv1, g1)) || std::isnan(f2.dist(P, uv2, g2)))
    return std::nullopt;
  // Convex edges only (the ball inside the material, between the faces).
  const gp_Vec bis = g1 + g2;
  if (bis.Magnitude() < 1e-9)
    return std::nullopt;
  gp_Pnt       C = P.Translated(bis.Normalized() * r);
  const gp_Vec u = (g1 - t.Normalized() * g1.Dot(t.Normalized())).Normalized();
  const gp_Vec v = t.Normalized().Crossed(u);
  for (int it = 0; it < 40; ++it)
  {
    const double d1 = f1.dist(C, uv1, g1), d2 = f2.dist(C, uv2, g2);
    if (std::isnan(d1) || std::isnan(d2))
      return std::nullopt;
    const double e1 = d1 - r, e2 = d2 - r;
    if (std::abs(e1) < 1e-9 * (1 + r) && std::abs(e2) < 1e-9 * (1 + r))
      return C;
    const double a = g1.Dot(u), b = g1.Dot(v), cc = g2.Dot(u), d = g2.Dot(v), det = a * d - b * cc;
    if (std::abs(det) < 1e-12)
      return std::nullopt;
    const double su = (-e1 * d + e2 * b) / det, sv = (-a * e2 + cc * e1) / det;
    C.Translate(u * su + v * sv);
    if (C.Distance(P) > 100 * r)
      return std::nullopt;
  }
  return std::nullopt;
}

// Whether `f` is a round of radius r: a ball that wide stands still inside it, on its axis.
bool round_of(const TopoDS_Face& f, double r)
{
  const BRepAdaptor_Surface s(f, false);
  double                    own = 0;
  switch (s.GetType())
  {
    case GeomAbs_Cylinder: own = s.Cylinder().Radius(); break;
    case GeomAbs_Sphere: own = s.Sphere().Radius(); break;
    case GeomAbs_Torus: own = s.Torus().MinorRadius(); break;
    default: return false;
  }
  return std::abs(own - r) < 1e-6 * r;
}
} // namespace

// Whether a fillet that failed would have to roll past the faces it touches
// (Parasolid's "Unfilleted edge overlapped by fillet."; live "kern blend
// sweep" 2a: R1 round a Ø6 hole whose rim lies on an R8 fillet, where the
// rim meets that fillet at 29° the ball can't sit). Along each edge, the ball
// centre at distance r from both surfaces: where there is none, the fillet can't stay on its faces.
bool fillet_overflows(const TopoDS_Shape& input, const std::vector<TopoDS_Edge>& es, const std::vector<double>& rs)
{
  ShapeAncMap e2f;
  TopExp::MapShapesAndAncestors(input, TopAbs_EDGE, TopAbs_FACE, e2f);
  for (size_t i = 0; i < es.size(); ++i)
  {
    const double     r  = rs.size() == 1 ? rs[0] : rs[i];
    const ShapeList* fl = e2f.Seek(es[i]);
    if (fl == nullptr || fl->Extent() != 2)
      continue;
    // (Nor on the seam of two rounds of this radius, where the ball stands still: Infento f0eedd's Fillet 2.)
    if (round_of(TopoDS::Face(fl->First()), r) && round_of(TopoDS::Face(fl->Last()), r))
      continue;
    BallSide          f1(TopoDS::Face(fl->First())), f2(TopoDS::Face(fl->Last()));
    BRepAdaptor_Curve c(es[i]);
    for (int k = 0; k < 16; ++k)
    {
      const double par = c.FirstParameter() + (c.LastParameter() - c.FirstParameter()) * (k + 0.5) / 16;
      gp_Pnt       P;
      gp_Vec       t;
      c.D1(par, P, t);
      gp_Pnt2d uv1, uv2;
      gp_Vec   g1, g2;
      if (t.Magnitude() < 1e-12 || std::isnan(f1.dist(P, uv1, g1)) || std::isnan(f2.dist(P, uv2, g2))
          || (g1 + g2).Magnitude() < 1e-9)
        continue;
      // (A contact beyond its face isn't it: Parasolid lets the fillet run
      // over onto the next face, and fails otherwise with its general
      // message, live F2: R12 on a 10 mm block's top edges.)
      if (!ball_centre(f1, f2, P, t, r, uv1, uv2))
        return true;
    }
  }
  return false;
}

// A fillet of one radius as Parasolid makes it where its rounds overflow their faces or meet earlier rounds of the
// same radius (live learning-center-michael's Fillet 2, matched to 0.0087 mm³ and its 44 faces): the part less each
// round's own removal, the spandrel between the edge, its two tangent points and the ball (a line's along it, an arc's
// or a hole rim's round its axis, overflowing past the walls); where an edge is the mitre of two earlier rounds of the
// radius whose axes cross, the ball's octant (its sphere); at a concave corner between two rounds, what both take
// extended past it. Lines between planes, arcs between a plane and the cylinder they bound; tangent edges take nothing.
// Only fillets with such a mitre (OCCT can't roll a ball that stands still).
// Null when it doesn't apply or doesn't come out valid.
std::optional<std::pair<TopoDS_Shape, HHist>> fillet_by_tools(const TopoDS_Shape& input, const std::vector<TopoDS_Edge>& es,
                                                              const std::vector<double>& rs, int mode = 0)
{
  // mode 0: only with a mitre's ball; 1: OCCT's round had slivers (a tangent chain's); 2: before OCCT, a tangent chain
  // whose arcs change support (OCCT's round of it has slivers there); 3: OCCT failed outright, mitres as mode 0's
  // with or without a ball.
  // 4: as 1, but only where the direct build makes them (before OCCT's retries: a Boolean could cost more than those).
  const bool need_ball = mode == 0 || mode == 3;
  const double r = rs.front();
  for (double x : rs)
    if (std::abs(x - r) > 1e-9 * r)
      return std::nullopt;
  try
  {
    ShapeAncMap e2f, v2e;
    TopExp::MapShapesAndUniqueAncestors(input, TopAbs_EDGE, TopAbs_FACE, e2f);
    TopExp::MapShapesAndUniqueAncestors(input, TopAbs_VERTEX, TopAbs_EDGE, v2e);
    // Face f's outward normal at P (on it or near it).
    auto normal_at = [](const TopoDS_Face& f, const gp_Pnt& P, gp_Vec& n) {
      const occ::handle<Geom_Surface> sf = BRep_Tool::Surface(f);
      GeomAPI_ProjectPointOnSurf      pr(P, sf);
      if (pr.NbPoints() == 0)
        return false;
      double u, v;
      pr.LowerDistanceParameters(u, v);
      gp_Pnt q;
      gp_Vec du, dv;
      sf->D1(u, v, q, du, dv);
      n = du.Crossed(dv);
      if (n.Magnitude() < 1e-12)
        return false;
      n.Normalize();
      if (f.Orientation() == TopAbs_REVERSED)
        n.Reverse();
      return true;
    };
    // Edge e's two faces and their normals at P; its tangent at P as face 1 runs it.
    auto across = [&](const TopoDS_Edge& e, const gp_Pnt& P, double par, TopoDS_Face& f1, TopoDS_Face& f2, gp_Vec& n1, gp_Vec& n2, gp_Vec& t) {
      const ShapeList* fl = e2f.Seek(e);
      if (fl == nullptr || fl->Extent() != 2)
        return false;
      f1 = TopoDS::Face(fl->First());
      f2 = TopoDS::Face(fl->Last());
      if (!normal_at(f1, P, n1) || !normal_at(f2, P, n2))
        return false;
      BRepAdaptor_Curve c(e);
      gp_Pnt            q;
      c.D1(par, q, t);
      if (t.Magnitude() < 1e-12)
        return false;
      t.Normalize();
      for (TopExp_Explorer x(f1, TopAbs_EDGE); x.More(); x.Next())
        if (x.Current().IsSame(e))
        {
          if (x.Current().Orientation() == TopAbs_REVERSED)
            t.Reverse();
          break;
        }
      return true;
    };
    // The spandrel at E between faces of outward normals n1, n2: E, the tangent points, the ball's arc (the ball in
    // the material for a convex edge, in the air for a concave one: `side` -1 / +1).
    double side     = -1;
    bool   sided    = false;
    auto   spandrel = [r, &side](const gp_Pnt& E, const gp_Vec& n1, const gp_Vec& n2, gp_Pnt& C) -> TopoDS_Face {
      const double half = std::acos(std::max(-1.0, std::min(1.0, n1.Dot(n2)))) / 2;
      const gp_Vec bis  = (n1 + n2).Normalized();
      C                 = E.Translated(bis * (side * r / std::cos(half)));
      const gp_Pnt t1 = C.Translated(n1 * (-side * r)), t2 = C.Translated(n2 * (-side * r));
      const gp_Pnt mid = C.Translated(gp_Vec(C, E).Normalized() * r);
      GC_MakeArcOfCircle arc(t1, mid, t2);
      if (!arc.IsDone())
        return TopoDS_Face();
      BRepBuilderAPI_MakeWire w(BRepBuilderAPI_MakeEdge(E, t1).Edge(), BRepBuilderAPI_MakeEdge(arc.Value()).Edge(), BRepBuilderAPI_MakeEdge(t2, E).Edge());
      if (!w.IsDone())
        return TopoDS_Face();
      BRepBuilderAPI_MakeFace f(w.Wire(), true);
      return f.IsDone() ? f.Face() : TopoDS_Face();
    };
    enum Kind { Skip, Line, Arc, Ball };
    struct Tool
    {
      Kind         kind{};   // Skip (MSVC finds no local enum's enumerator in a local struct's member initializer, C2065)
      TopoDS_Face  w1, w2;   // the edge's faces
      gp_Pnt       a, b;     // a line's ends as face 1 runs it
      gp_Vec       n1, n2;   // at a
      gp_Ax1       axis;     // a line's ball axis (from a); an arc's circle axis; a ball's centre
      double       sweep = 0;
      gp_Pnt       C;        // the ball's centre (a line's at a, an arc's at its start, a mitre's)
      TopoDS_Shape shape;
    };
    std::vector<Tool> ts(es.size());
    ShapeList         tools;
    for (size_t i = 0; i < es.size(); ++i)
    {
      const TopoDS_Edge& e = es[i];
      Tool&              T = ts[i];
      BRepAdaptor_Curve  c(e);
      const double       p0 = c.FirstParameter(), p1 = c.LastParameter(), pm = 0.5 * (p0 + p1);
      gp_Vec             nm1, nm2, tm;
      if (!across(e, c.Value(pm), pm, T.w1, T.w2, nm1, nm2, tm))
        return std::nullopt;
      // Smooth: nothing to take.
      if (nm1.Dot(nm2) > 1 - 1e-9)
        continue;
      // All convex; or all concave (their rounds added), without a mitre's ball.
      const double turn = nm1.Crossed(nm2).Dot(tm);
      if (std::abs(turn) <= 1e-9 || (turn < 0 && need_ball))
        return std::nullopt;
      if (sided && (turn > 0) != (side < 0))
        return std::nullopt;
      side  = turn > 0 ? -1 : 1;
      sided = true;
      BRepAdaptor_Surface s1(T.w1, false), s2(T.w2, false);
      if (c.GetType() == GeomAbs_Line && s1.GetType() == GeomAbs_Plane && s2.GetType() == GeomAbs_Plane)
      {
        TopoDS_Vertex va, vb;
        TopExp::Vertices(e, va, vb, true);
        if (va.IsNull() || vb.IsNull())
          return std::nullopt;
        T.kind = Line;
        T.a    = BRep_Tool::Pnt(va);
        T.b    = BRep_Tool::Pnt(vb);
        double pa = BRep_Tool::Parameter(va, e);
        if (gp_Vec(T.a, T.b).Dot(tm) < 0)
        {
          std::swap(T.a, T.b);
          pa = BRep_Tool::Parameter(vb, e);
        }
        gp_Vec t;
        if (!across(e, T.a, pa, T.w1, T.w2, T.n1, T.n2, t))
          return std::nullopt;
        continue;
      }
      if (c.GetType() == GeomAbs_Circle)
      {
        // Faces of revolution about the circle's axis (a plane square to it, a cylinder or cone about it): the
        // spandrel is the same all round.
        const gp_Circ circ    = c.Circle();
        auto          coaxial = [&](const BRepAdaptor_Surface& sf) {
          const double tol = 1e-9 * circ.Radius();
          switch (sf.GetType())
          {
            case GeomAbs_Plane:
              return sf.Plane().Axis().IsParallel(circ.Axis(), 1e-9);
            case GeomAbs_Cylinder:
              return sf.Cylinder().Axis().IsParallel(circ.Axis(), 1e-9) && gp_Lin(sf.Cylinder().Axis()).Distance(circ.Location()) < tol;
            case GeomAbs_Cone:
              return sf.Cone().Axis().IsParallel(circ.Axis(), 1e-9) && gp_Lin(sf.Cone().Axis()).Distance(circ.Location()) < tol;
            default:
              return false;
          }
        };
        if (!coaxial(s1) || !coaxial(s2) || (s1.GetType() == GeomAbs_Plane && s2.GetType() == GeomAbs_Plane))
          return std::nullopt;
        T.kind  = Arc;
        T.a     = c.Value(p0);
        T.axis  = circ.Axis();
        T.sweep = p1 - p0;
        gp_Vec t;
        if (!across(e, T.a, p0, T.w1, T.w2, T.n1, T.n2, t))
          return std::nullopt;
        continue;
      }
      // The mitre of two earlier rounds of this radius whose axes cross square: the ball there.
      if (s1.GetType() == GeomAbs_Cylinder && s2.GetType() == GeomAbs_Cylinder && side < 0)
      {
        const gp_Cylinder c1 = s1.Cylinder(), c2 = s2.Cylinder();
        const gp_Dir      a1 = c1.Axis().Direction(), a2 = c2.Axis().Direction();
        if (std::abs(c1.Radius() - r) > Precision::Confusion() || std::abs(c2.Radius() - r) > Precision::Confusion() || std::abs(a1.Dot(a2)) > 1e-9)
          return std::nullopt;
        // Where the axes come closest.
        const gp_Vec w0(c2.Location(), c1.Location());
        const double b  = gp_Vec(a1).Dot(gp_Vec(a2)), d = gp_Vec(a1).Dot(w0), ee = gp_Vec(a2).Dot(w0);
        const double den = 1 - b * b;
        const double s = (b * ee - d) / den, u = (ee - b * d) / den;
        const gp_Pnt q1 = c1.Location().Translated(gp_Vec(a1) * s), q2 = c2.Location().Translated(gp_Vec(a2) * u);
        if (q1.Distance(q2) > 1e-7 * (1 + r))
          return std::nullopt;
        T.kind = Ball;
        T.C    = q1;
        const gp_Vec m(T.C, c.Value(pm));
        const gp_Dir a3 = gp_Dir(gp_Vec(a1).Crossed(gp_Vec(a2)));
        double       sg[3];
        const gp_Dir ax[3] = {a1, a2, a3};
        for (int k = 0; k < 3; ++k)
        {
          const double dk = m.Dot(gp_Vec(ax[k]));
          if (std::abs(dk) < 1e-6 * r)
            return std::nullopt;
          sg[k] = dk > 0 ? 1 : -1;
        }
        const gp_Dir X = sg[0] > 0 ? a1 : a1.Reversed(), Y = sg[1] > 0 ? a2 : a2.Reversed(), Z = sg[2] > 0 ? a3 : a3.Reversed();
        const double L = r * (1 + 1e-3);
        const gp_Ax2 fr = gp_Vec(X).Crossed(gp_Vec(Y)).Dot(gp_Vec(Z)) > 0 ? gp_Ax2(T.C, Z, X) : gp_Ax2(T.C, Z, Y);
        const TopoDS_Shape box = BRepPrimAPI_MakeBox(fr, L, L, L).Shape();
        BRepAlgoAPI_Cut    cut(box, BRepPrimAPI_MakeSphere(T.C, r).Shape());
        if (!cut.IsDone() || cut.HasErrors())
          return std::nullopt;
        T.shape = cut.Shape();
        continue;
      }
      return std::nullopt;
    }
    // Only with a ball OCCT can't roll (elsewhere a round past an edge it doesn't take fails in live: "End boundary
    // intersects unfilleted edge.", and OCCT's blends and the other fallbacks are live's).
    if (mode == 0 && std::none_of(ts.begin(), ts.end(), [](const Tool& T) { return T.kind == Ball; }))
      return std::nullopt;
    // (Mode 3: only rounds that stay on their faces, the ball's touch points on both along each edge, or within its
    // radius of another selected edge, where that one's round takes them (a 0.02 mm step's beside a notch: asm-hand-
    // drill-pinslot's Spring Shim); one rolling past a face fails in live: 4 top edges R12 of a 10 mm tall block.)
    auto near_other = [&](const gp_Pnt& q, size_t k) {
      for (size_t m = 0; m < es.size(); ++m)
      {
        if (m == k)
          continue;
        double                      a, b;
        const occ::handle<Geom_Curve> g = BRep_Tool::Curve(es[m], a, b);
        if (g.IsNull())
          continue;
        GeomAPI_ProjectPointOnCurve pc(q, g, a, b);
        double d = pc.NbPoints() > 0 ? pc.LowerDistance() : 1e300;
        for (const gp_Pnt& end : {g->Value(a), g->Value(b)})
          d = std::min(d, q.Distance(end));
        if (d <= r * (1 + 1e-6))
          return true;
      }
      return false;
    };
    if (mode == 3)
      for (size_t k = 0; k < ts.size(); ++k)
      {
        if (ts[k].kind != Line && ts[k].kind != Arc)
          continue;
        BRepAdaptor_Curve c(es[k]);
        const double      f = c.FirstParameter(), l = c.LastParameter();
        for (const double w : {1e-3, 0.25, 0.5, 0.75, 1 - 1e-3})
        {
          const double par = f + (l - f) * w;
          TopoDS_Face  g1, g2;
          gp_Vec       n1, n2, t;
          const gp_Pnt P = c.Value(par);
          if (!across(es[k], P, par, g1, g2, n1, n2, t))
            return std::nullopt;
          const double half = std::acos(std::max(-1.0, std::min(1.0, n1.Dot(n2)))) / 2;
          const gp_Pnt C    = P.Translated((n1 + n2).Normalized() * (side * r / std::cos(half)));
          for (const auto& [g, n] : {std::pair{g1, n1}, std::pair{g2, n2}})
          {
            // (The 3D point classified: a periodic face's parameters may come a period off.)
            const gp_Pnt       q  = C.Translated(n * (-side * r));
            const TopAbs_State st = BRepClass_FaceClassifier(g, q, std::max(1e-6 * r, BRep_Tool::Tolerance(g))).State();
            if (st != TopAbs_IN && st != TopAbs_ON && !near_other(q, k))
              return std::nullopt;
          }
        }
      }
    // A line's or arc's tool, extended at its start / end by `e0` / `e1` (lengths; an arc's by the angle at its
    // ball's path).
    auto build = [&](Tool& T, double e0, double e1) -> TopoDS_Shape {
      gp_Pnt C;
      if (T.kind == Line)
      {
        const gp_Vec u = gp_Vec(T.a, T.b).Normalized();
        const gp_Pnt s = T.a.Translated(-u * e0);
        const TopoDS_Face f = spandrel(s, T.n1, T.n2, C);
        if (f.IsNull())
          return TopoDS_Shape();
        T.C    = C.Translated(u * e0);
        T.axis = gp_Ax1(T.C, gp_Dir(u));
        BRepPrimAPI_MakePrism mk(f, u * (T.a.Distance(T.b) + e0 + e1));
        return mk.IsDone() ? mk.Shape() : TopoDS_Shape();
      }
      const TopoDS_Face f = spandrel(T.a, T.n1, T.n2, C);
      if (f.IsNull())
        return TopoDS_Shape();
      T.C = C;
      const double rc = gp_Lin(T.axis).Distance(C);
      const double a0 = rc > 0 ? e0 / rc : 0, a1 = rc > 0 ? e1 / rc : 0;
      const double sweep = std::min(T.sweep + a0 + a1, 2 * M_PI);
      const double start = -std::min(a0, 2 * M_PI - T.sweep);
      gp_Trsf rot;
      rot.SetRotation(T.axis, start);
      const TopoDS_Shape f0 = BRepBuilderAPI_Transform(f, rot, true).Shape();
      BRepPrimAPI_MakeRevol mk(f0, T.axis, sweep);
      return mk.IsDone() ? mk.Shape() : TopoDS_Shape();
    };
    for (Tool& T : ts)
      if (T.kind == Line || T.kind == Arc)
      {
        T.shape = build(T, 0, 0);
        if (T.shape.IsNull())
          return std::nullopt;
      }
    std::vector<TopoDS_Shape> tool_list, tool_edges;
    for (size_t k = 0; k < ts.size(); ++k)
      if (!ts[k].shape.IsNull())
      {
        tools.Append(ts[k].shape);
        tool_list.push_back(ts[k].shape);
        tool_edges.push_back(es[k]);
      }
    bool switched = false;
    // Concave corners: two lines meeting where their walls meet in a concave edge.
    for (int i = 1; i <= v2e.Extent(); ++i)
    {
      std::vector<size_t> at;
      for (ShapeList::Iterator it(v2e(i)); it.More(); it.Next())
        for (size_t k = 0; k < es.size(); ++k)
          if (it.Value().IsSame(es[k]) && ts[k].kind != Skip)
            at.push_back(k);
      if (at.size() < 2)
        continue;
      if (at.size() > 2)
        return std::nullopt;
      Tool &A = ts[at[0]], &B = ts[at[1]];
      if (A.kind == Ball || B.kind == Ball)
        continue;
      const gp_Pnt V = BRep_Tool::Pnt(TopoDS::Vertex(v2e.FindKey(i)));
      // Tangent there: one round on.
      const TopoDS_Vertex Vx = TopoDS::Vertex(v2e.FindKey(i));
      auto dir_at = [&](const Tool&, size_t k) {
        BRepAdaptor_Curve cc(es[k]);
        gp_Pnt            q;
        gp_Vec            d;
        cc.D1(BRep_Tool::Parameter(Vx, es[k]), q, d);
        return d;
      };
      if (dir_at(A, at[0]).Crossed(dir_at(B, at[1])).Magnitude() <= 1e-9 * dir_at(A, at[0]).Magnitude() * dir_at(B, at[1]).Magnitude())
      {
        // (Two arcs changing support: OCCT leaves a sliver where they meet, cf-snap-hook's Fillet 6.)
        const bool same = (A.w1.IsSame(B.w1) && A.w2.IsSame(B.w2)) || (A.w1.IsSame(B.w2) && A.w2.IsSame(B.w1));
        switched        = switched || (A.kind == Arc && B.kind == Arc && !same);
        continue;
      }
      // (Without a ball: tangent chains only.)
      if (!need_ball)
        return std::nullopt;
      // (Mode 3 takes an arc's mitre too, below.)
      if (mode != 3 && (A.kind != Line || B.kind != Line))
        return std::nullopt;
      // The face they share, and the edge at V between their other faces.
      const TopoDS_Face P  = A.w1.IsSame(B.w1) || A.w1.IsSame(B.w2) ? A.w1 : A.w2.IsSame(B.w1) || A.w2.IsSame(B.w2) ? A.w2 : TopoDS_Face();
      if (P.IsNull())
        return std::nullopt;
      const TopoDS_Face WA = A.w1.IsSame(P) ? A.w2 : A.w1, WB = B.w1.IsSame(P) ? B.w2 : B.w1;
      TopoDS_Edge       third;
      for (ShapeList::Iterator it(v2e(i)); it.More() && third.IsNull(); it.Next())
      {
        const ShapeList* fl = e2f.Seek(it.Value());
        if (fl != nullptr && fl->Extent() == 2 && ((fl->First().IsSame(WA) && fl->Last().IsSame(WB)) || (fl->First().IsSame(WB) && fl->Last().IsSame(WA))))
          third = TopoDS::Edge(it.Value());
      }
      if (third.IsNull())
        return std::nullopt;
      TopoDS_Face g1, g2;
      gp_Vec      m1, m2, t3;
      if (!across(third, V, BRep_Tool::Parameter(Vx, third), g1, g2, m1, m2, t3))
        return std::nullopt;
      if (m1.Crossed(m2).Dot(t3) > 0)
        continue; // convex: the two rounds meet in a mitre already
      // (Extended past V: lines only.)
      if (A.kind != Line || B.kind != Line)
        return std::nullopt;
      // Both extended past V; what both take there.
      Tool         a2 = A, b2 = B;
      const bool   a_end = A.b.Distance(V) < A.a.Distance(V), b_end = B.b.Distance(V) < B.a.Distance(V);
      const double ext   = 2 * r;
      const TopoDS_Shape xa = build(a2, a_end ? 0 : ext, a_end ? ext : 0), xb = build(b2, b_end ? 0 : ext, b_end ? ext : 0);
      if (xa.IsNull() || xb.IsNull())
        return std::nullopt;
      BRepAlgoAPI_Common both(xa, xb);
      if (!both.IsDone() || both.HasErrors())
        return std::nullopt;
      tools.Append(both.Shape());
    }
    if (tools.IsEmpty() || (mode == 2 && !switched))
      return std::nullopt;
    // The lines' (planes and cylinders: noshape's Boolean takes them) first, then the rings and balls.
    ShapeList first, second;
    for (ShapeList::Iterator it(tools); it.More(); it.Next())
    {
      bool curved = false;
      for (TopExp_Explorer x(it.Value(), TopAbs_FACE); x.More() && !curved; x.Next())
      {
        const GeomAbs_SurfaceType k = BRepAdaptor_Surface(TopoDS::Face(x.Current()), false).GetType();
        curved = k != GeomAbs_Plane && k != GeomAbs_Cylinder;
      }
      (curved ? second : first).Append(it.Value());
    }
    TopoDS_Shape cut = input;
    HHist        h;
    // A chain's rounds without a mitre's ball (a G1 loop's: each tool meets the part only on its faces): built directly
    // (the tools' faces on the part's put on them in 2D), else one Boolean, glued.
    bool direct = false;
    if (!need_ball)
      try
      {
        // (Checked here, once: the build's own check is the same.)
        auto [d, hd] = blend_direct(input, tool_list, tool_edges, true);
        if (valid_shape(d))
        {
          cut    = d;
          h      = hd;
          direct = true;
          first.Clear();
          second.Clear();
        }
      }
      catch (const std::exception&)
      {
        // (OCCT's failures too: Standard_Failure is one.)
      }
    if (mode == 4 && !direct)
      return std::nullopt;
    if (!need_ball && !direct)
    {
      const KernelTimer                             t_glued("blend.by_tools.glued");
      std::unique_ptr<BRepAlgoAPI_BooleanOperation> b;
      if (side < 0)
        b = std::make_unique<BRepAlgoAPI_Cut>();
      else
        b = std::make_unique<BRepAlgoAPI_Fuse>();
      // (The tools one ring first: the part's Boolean then meets one tool, not each tool and each other.)
      ShapeList ring = tools;
      if (tools.Extent() > 1)
      {
        const KernelTimer t_ring("blend.by_tools.ring");
        BRepAlgoAPI_Fuse  rf;
        ShapeList         a1, t1;
        a1.Append(tools.First());
        for (ShapeList::Iterator it(tools); it.More(); it.Next())
          if (!it.Value().IsSame(tools.First()))
            t1.Append(it.Value());
        rf.SetArguments(a1);
        rf.SetTools(t1);
        rf.SetGlue(BOPAlgo_GlueShift);
        rf.SetRunParallel(bop_parallel());
        rf.Build();
        if (rf.HasErrors() || !rf.IsDone())
          return std::nullopt;
        ring.Clear();
        ring.Append(rf.Shape());
      }
      ShapeList args;
      args.Append(input);
      b->SetArguments(args);
      b->SetTools(ring);
      b->SetGlue(BOPAlgo_GlueShift);
      b->SetNonDestructive(true);
      b->SetRunParallel(bop_parallel());
      b->Build();
      if (b->HasErrors() || !b->IsDone() || !valid_shape(b->Shape()))
        return std::nullopt;
      h   = b->History();
      cut = b->Shape();
      first.Clear();
      second.Clear();
    }
    for (const ShapeList* part : {&first, &second})
    {
      if (part->IsEmpty())
        continue;
      ShapeList args;
      args.Append(cut);
      TopoDS_Shape step;
      HHist        hs;
      // (The balls' and rings' tools, spheres and tori, too: noshape's own Boolean takes learning-center-michael's
      // Fillet 2 cut (143 ms, OCCT's 406 in one run).)
      const bool ok = quick_boolean(side < 0 ? 1 : 0, args, *part, bop_parallel(), step, hs);
      if (!ok || !valid_shape(step))
        return std::nullopt;
      h   = h.IsNull() ? hs : compose(input, h, hs);
      cut = step;
    }
    HHist              uh;
    const TopoDS_Shape unified = unify_shape(cut, uh);
    TopoDS_Shape       out;
    {
      const KernelTimer timer("blend.by_tools.seams");
      out = legacy_rim_seams() ? unified : rim_chain_seams_joined(unified, uh);
    }
    if (!uh.IsNull())
      h = compose(input, h, uh);
    int solids = 0;
    for (TopExp_Explorer x(out, TopAbs_SOLID); x.More(); x.Next())
      ++solids;
    // (A direct build the unify and the seams left as it was is checked already.)
    if (solids != 1 || (!(direct && out.IsSame(cut)) && !valid_shape(out)))
      return std::nullopt;
    // The faces the tools made, generated by their edges: a line's cylinder on its ball's axis, an arc's torus about
    // its axis, a mitre's sphere about its ball.
    ShapeIMap old;
    for (TopExp_Explorer f(input, TopAbs_FACE); f.More(); f.Next())
    {
      const ShapeList& m = h->Modified(f.Current());
      for (ShapeList::Iterator it(m); it.More(); it.Next())
        old.Add(it.Value());
      if (m.IsEmpty() && !h->IsRemoved(f.Current()))
        old.Add(f.Current());
    }
    for (TopExp_Explorer f(out, TopAbs_FACE); f.More(); f.Next())
    {
      if (old.Contains(f.Current()))
        continue;
      BRepAdaptor_Surface a(TopoDS::Face(f.Current()), false);
      for (size_t k = 0; k < es.size(); ++k)
      {
        const Tool& T  = ts[k];
        bool        is = false;
        if (T.kind == Line && a.GetType() == GeomAbs_Cylinder)
          is = std::abs(a.Cylinder().Radius() - r) < Precision::Confusion() && a.Cylinder().Axis().IsParallel(T.axis, 1e-9) && gp_Lin(T.axis).Distance(a.Cylinder().Location()) < 1e-7 * (1 + r);
        else if (T.kind == Arc && a.GetType() == GeomAbs_Torus)
          is = std::abs(a.Torus().MinorRadius() - r) < Precision::Confusion() && a.Torus().Axis().IsParallel(T.axis, 1e-9) && gp_Lin(T.axis).Distance(a.Torus().Location()) < 1e-7 * (1 + r)
               && std::abs(a.Torus().MajorRadius() - gp_Lin(T.axis).Distance(T.C)) < 1e-7 * (1 + r) && std::abs(gp_Vec(a.Torus().Location(), T.C).Dot(gp_Vec(T.axis.Direction()))) < 1e-7 * (1 + r);
        else if (T.kind == Ball && a.GetType() == GeomAbs_Sphere)
          is = std::abs(a.Sphere().Radius() - r) < Precision::Confusion() && a.Sphere().Location().Distance(T.C) < 1e-7 * (1 + r);
        if (is)
          h->AddGenerated(es[k], f.Current());
      }
    }
    return std::make_pair(out, h);
  }
  catch (const Standard_Failure&)
  {
    return std::nullopt;
  }
}

// A non-rational B-spline curve run on past both ends along its end tangents by `len` (each line one Bezier span
// whose speed is the end's: the curve's own parameters stay), or null.
static occ::handle<Geom_BSplineCurve> tangent_extended(const occ::handle<Geom_BSplineCurve>& c, double len)
{
  if (c.IsNull() || c->IsRational() || c->IsPeriodic() || c->IsClosed())
    return nullptr;
  const int p = c->Degree(), n = c->NbPoles(), nk = c->NbKnots();
  if (c->Multiplicity(1) != p + 1 || c->Multiplicity(nk) != p + 1)
    return nullptr;
  const double u0 = c->FirstParameter(), u1 = c->LastParameter();
  gp_Pnt       a, b;
  gp_Vec       da, db;
  c->D1(u0, a, da);
  c->D1(u1, b, db);
  if (da.Magnitude() < 1e-12 || db.Magnitude() < 1e-12)
    return nullptr;
  NCollection_Array1<gp_Pnt> poles(1, n + 2 * p);
  for (int i = 0; i < p; ++i)
    poles(i + 1) = a.Translated(-da.Normalized() * len * double(p - i) / p);
  for (int i = 1; i <= n; ++i)
    poles(p + i) = c->Pole(i);
  for (int i = 1; i <= p; ++i)
    poles(p + n + i) = b.Translated(db.Normalized() * len * double(i) / p);
  NCollection_Array1<double> knots(1, nk + 2);
  NCollection_Array1<int>    mults(1, nk + 2);
  knots(1)      = u0 - len / da.Magnitude();
  mults(1)      = p + 1;
  knots(nk + 2) = u1 + len / db.Magnitude();
  mults(nk + 2) = p + 1;
  for (int i = 1; i <= nk; ++i)
  {
    knots(i + 1) = c->Knot(i);
    mults(i + 1) = i == 1 || i == nk ? p : c->Multiplicity(i);
  }
  return new Geom_BSplineCurve(poles, knots, mults, p);
}

// A copy of a shape whose extrusions of B-spline curves run on along their curves' end tangents, and those curves.
struct ExtendedSupports
{
  TopoDS_Shape                                                                         copy;
  HHist                                                                                hist;
  std::vector<std::pair<occ::handle<Geom_SurfaceOfLinearExtrusion>, occ::handle<Geom_Curve>>> swapped;
  // Each surface's own curve back (the blend done).
  void restore() const
  {
    for (const auto& [x, c] : swapped)
      x->SetBasisCurve(c);
  }
};

// The copy of `s` whose faces beside `es` that extrude a B-spline run on by `len` past its ends (live, spline-fillet-asm:
// an R2 round on a fit spline's top edge ends where the spline's tangent line puts it, its face and the top's areas an
// exact rolling ball's; OCCT's walk past the face's end continues the curve's end span instead, the end 6 um off and
// the round 0.010 mm2 short). False when there are none.
static bool extend_supports(const TopoDS_Shape& s, const std::vector<TopoDS_Shape>& es, double len, ExtendedSupports& out)
{
  ShapeAncMap ef;
  TopExp::MapShapesAndUniqueAncestors(s, TopAbs_EDGE, TopAbs_FACE, ef);
  auto basis = [](const TopoDS_Face& f) -> occ::handle<Geom_BSplineCurve> {
    TopLoc_Location l;
    const auto      x = occ::down_cast<Geom_SurfaceOfLinearExtrusion>(BRep_Tool::Surface(f, l));
    return x.IsNull() ? nullptr : occ::down_cast<Geom_BSplineCurve>(x->BasisCurve());
  };
  std::vector<TopoDS_Face> faces;
  for (const TopoDS_Shape& e : es)
    if (const int i = ef.FindIndex(e); i > 0)
      for (ShapeList::Iterator it(ef(i)); it.More(); it.Next())
        if (!tangent_extended(basis(TopoDS::Face(it.Value())), len).IsNull())
          faces.push_back(TopoDS::Face(it.Value()));
  if (faces.empty())
    return false;
  BRepBuilderAPI_Copy cp(s, true, false);
  out.copy = cp.Shape();
  out.hist = history_of({s}, cp);
  for (const TopoDS_Face& f : faces)
  {
    TopLoc_Location l;
    const auto      x = occ::down_cast<Geom_SurfaceOfLinearExtrusion>(BRep_Tool::Surface(TopoDS::Face(cp.ModifiedShape(f)), l));
    if (x.IsNull() || std::any_of(out.swapped.begin(), out.swapped.end(), [&](const auto& w) { return w.first == x; }))
      continue;
    out.swapped.emplace_back(x, x->BasisCurve());
    x->SetBasisCurve(tangent_extended(occ::down_cast<Geom_BSplineCurve>(x->BasisCurve()), len));
  }
  return true;
}

// BRepFilletAPI_MakeFillet on `es` (radii `rs`) of the input scaled by `sc`.
static BlendBuild fillet_build(const Scaled& sc, const std::vector<TopoDS_Edge>& es,
                               const std::vector<double>& rs)
{
  return [&sc, &es, &rs](double scale, TopoDS_Shape& out, HHist& h) {
    std::vector<TopoDS_Shape> images;
    double                    rmax = 0;
    for (size_t i = 0; i < es.size(); ++i)
    {
      images.push_back(sc.image(es[i]));
      rmax = std::max(rmax, rs[i] * scale * sc.factor);
    }
    ExtendedSupports ext;
    const bool       extended = extend_supports(sc.shape, images, 10 * rmax, ext);
    const TopoDS_Shape& base  = extended ? ext.copy : sc.shape;
    auto img = [&](const TopoDS_Shape& e) { const TopoDS_Shape x = sc.image(e); return extended ? ext.hist->Modified(x).First() : x; };
    auto build = [&](BRepFilletAPI_MakeFillet& mk) {
      for (size_t i = 0; i < es.size(); ++i)
        mk.Add(rs[i] * scale * sc.factor, TopoDS::Edge(img(es[i])));
      // (OCCT's fillet can crash checking two rounds' rims against each other (ChFi3d_StripeEdgeInter, impeller's
      // Fillet Stevenrohr zum Halter): a failed build, so the fallbacks after it still run.)
      bool built = false;
      return run_guarded([&] { built = build_fillet_bounded(mk); }) && built;
    };
    // One lone edge's blend in several faces (ChFi3d's walk restarted part way at its default tolerances: the
    // Planetary Gears' root fillets, 0.5 + 4.6 mm of a 5.1 mm edge; Parasolid's is one face): again with tolerances
    // ten times tighter. (Not edges meeting other filleted edges: their corners are rebuilt from OCCT's own patches.)
    auto lone = [&](const TopoDS_Edge& e) {
      for (TopExp_Explorer v(e, TopAbs_VERTEX); v.More(); v.Next())
        for (const TopoDS_Edge& o : es)
          if (!o.IsSame(e))
            for (TopExp_Explorer w(o, TopAbs_VERTEX); w.More(); w.Next())
              if (w.Current().IsSame(v.Current()))
                return false;
      return true;
    };
    auto split = [&](BRepFilletAPI_MakeFillet& mk) {
      for (const TopoDS_Edge& e : es)
      {
        if (!lone(e))
          continue;
        int n = 0;
        for (const TopoDS_Shape& f : mk.Generated(img(e)))
          n += f.ShapeType() == TopAbs_FACE;
        if (n > 1)
          return true;
      }
      return false;
    };
    BRepFilletAPI_MakeFillet mk0(base);
    if (!build(mk0))
    {
      ext.restore();
      return false;
    }
    BRepFilletAPI_MakeFillet  mk1(base);
    BRepFilletAPI_MakeFillet* mkp = &mk0;
    if (split(mk0))
    {
      mk1.SetParams(1.0e-2, 1.0e-5, 1.0e-6, 1.0e-5, 1.0e-6, 1.0e-3);
      if (build(mk1) && BRepCheck_Analyzer(mk1.Shape()).IsValid())
        mkp = &mk1;
    }
    BRepFilletAPI_MakeFillet& mk = *mkp;
    out = mk.Shape();
    h   = extended ? compose(sc.shape, ext.hist, history_of({base}, mk)) : history_of({sc.shape}, mk);
    ext.restore();
    // OCCT's patch where the loop runs over smaller corner fillets -> Parasolid's.
    HHist corners;
    out = exact_vertex_blends(out, corners);
    if (!corners.IsNull())
      h = compose(sc.shape, h, corners);
    return true;
  };
}

namespace {
// The radius of a round blend face (a cylinder's, a torus's minor), or 0.
double blend_radius(const TopoDS_Face& f)
{
  TopLoc_Location                 l;
  const occ::handle<Geom_Surface> g = BRep_Tool::Surface(f, l);
  if (const auto c = occ::down_cast<Geom_CylindricalSurface>(g))
    return c->Radius();
  if (const auto t = occ::down_cast<Geom_ToroidalSurface>(g))
    return t->MinorRadius();
  return 0;
}

// Whether faces `f` and `g` are tangent across their edge `e` (at its middle).
bool tangent_across(const TopoDS_Edge& e, const TopoDS_Face& f, const TopoDS_Face& g)
{
  auto normal = [&](const TopoDS_Face& x, gp_Dir& n) {
    double                           a, b;
    const occ::handle<Geom2d_Curve> c = BRep_Tool::CurveOnSurface(e, x, a, b);
    if (c.IsNull())
      return false;
    const gp_Pnt2d    uv = c->Value(0.5 * (a + b));
    GeomLProp_SLProps pr(BRep_Tool::Surface(x), uv.X(), uv.Y(), 1, 1e-9);
    if (!pr.IsNormalDefined())
      return false;
    n = pr.Normal();
    return true;
  };
  gp_Dir nf, ng;
  return normal(f, nf) && normal(g, ng) && std::abs(nf.Dot(ng)) > 1 - 1e-6;
}
} // namespace

// A fillet of edges that end at smaller round blends (live 1686 (b): R4 on a block's vertical edges after an R2
// round its top; live's corner is the torus it makes with the R4 first, in either order; OCCT's fails): those
// blends taken off (Defeaturing puts the edges they rounded back), the edges filleted, then the blends made again
// on their edges. Each blend face taken off is Modified to the blend faces made again on its edge. Null when no
// smaller blend meets the edges' ends or a step fails.
static std::optional<std::pair<TopoDS_Shape, HHist>> fillet_over_smaller_blends(
    const TopoDS_Shape& input, const std::vector<TopoDS_Edge>& es, const std::vector<double>& rs)
{
  const double rmin = *std::min_element(rs.begin(), rs.end());
  ShapeAncMap  vf, ef;
  TopExp::MapShapesAndAncestors(input, TopAbs_VERTEX, TopAbs_FACE, vf);
  TopExp::MapShapesAndAncestors(input, TopAbs_EDGE, TopAbs_FACE, ef);
  ShapeIMap blends; // the round blend faces at the edges' ends and the round faces of their radius they touch
  double    r = 0;
  for (const TopoDS_Edge& e : es)
    for (const TopoDS_Vertex& v : {TopExp::FirstVertex(e), TopExp::LastVertex(e)})
    {
      if (v.IsNull() || !vf.Contains(v))
        continue;
      for (const TopoDS_Shape& f : vf.FindFromKey(v))
      {
        const double fr = blend_radius(TopoDS::Face(f));
        bool         on = false;
        for (const TopoDS_Shape& g : ef.FindFromKey(e))
          on = on || g.IsSame(f);
        if (on || !(fr > 0) || fr > rmin * (1 - 1e-6) || (r > 0 && std::abs(fr - r) > 1e-9 * r))
          continue;
        r = fr;
        blends.Add(f);
      }
    }
  if (blends.IsEmpty())
    return std::nullopt;
  // The blends they touch through edges, of the same radius (a chain round a face's loop, its corners).
  for (int i = 1; i <= blends.Extent(); ++i)
    for (TopExp_Explorer x(blends(i), TopAbs_EDGE); x.More(); x.Next())
      for (const TopoDS_Shape& g : ef.FindFromKey(x.Current()))
        if (!blends.Contains(g) && std::abs(blend_radius(TopoDS::Face(g)) - r) < 1e-9 * r)
          blends.Add(g);
  // Each blend's two faces it is tangent to (the faces its edge was between).
  std::vector<std::pair<TopoDS_Shape, TopoDS_Shape>> sides;
  for (int i = 1; i <= blends.Extent(); ++i)
  {
    const TopoDS_Face   f = TopoDS::Face(blends(i));
    std::vector<TopoDS_Shape> t;
    for (TopExp_Explorer x(f, TopAbs_EDGE); x.More(); x.Next())
      for (const TopoDS_Shape& g : ef.FindFromKey(x.Current()))
        if (!g.IsSame(f) && !blends.Contains(g) && tangent_across(TopoDS::Edge(x.Current()), f, TopoDS::Face(g))
            && std::none_of(t.begin(), t.end(), [&](const TopoDS_Shape& y) { return y.IsSame(g); }))
          t.push_back(g);
    if (t.size() != 2)
      return std::nullopt;
    sides.emplace_back(t[0], t[1]);
  }
  BRepAlgoAPI_Defeaturing df;
  df.SetShape(input);
  std::vector<TopoDS_Shape> off;
  for (int i = 1; i <= blends.Extent(); ++i)
    off.push_back(blends(i));
  df.AddFacesToRemove(to_list(off));
  df.SetRunParallel(false);
  df.SetToFillHistory(true);
  df.Build(new_cancel_indicator()->Start());
  if (!df.IsDone() || df.HasErrors() || !valid_shape(df.Shape()))
    return std::nullopt;
  const TopoDS_Shape s0 = df.Shape();
  const HHist        h0 = history_of({input}, df);
  // One image of `x` after the steps of `h` (itself when unchanged), or null.
  auto image = [](const HHist& h, const TopoDS_Shape& x) {
    if (h->IsRemoved(x))
      return TopoDS_Shape();
    const ShapeList& m = h->Modified(x);
    return m.IsEmpty() ? x : (m.Extent() == 1 ? m.First() : TopoDS_Shape());
  };
  BRepFilletAPI_MakeFillet big(s0);
  for (size_t i = 0; i < es.size(); ++i)
  {
    const TopoDS_Shape e = image(h0, es[i]);
    if (e.IsNull())
      return std::nullopt;
    big.Add(rs[i], TopoDS::Edge(e));
  }
  if (!build_fillet_bounded(big) || !valid_shape(big.Shape()))
    return std::nullopt;
  const TopoDS_Shape s1  = big.Shape();
  const HHist        h01 = compose(input, h0, history_of({s0}, big));
  // The blends' edges: where their two faces' images meet.
  ShapeAncMap ef1;
  TopExp::MapShapesAndAncestors(s1, TopAbs_EDGE, TopAbs_FACE, ef1);
  auto images = [&](const TopoDS_Shape& x) {
    ShapeIMap m;
    const ShapeList& l = h01->Modified(x);
    if (l.IsEmpty() && !h01->IsRemoved(x))
      m.Add(x);
    for (const TopoDS_Shape& y : l)
      m.Add(y);
    return m;
  };
  BRepFilletAPI_MakeFillet           small(s1);
  std::vector<std::vector<TopoDS_Shape>> edges_of(sides.size());
  ShapeIMap                          added;
  for (size_t i = 0; i < sides.size(); ++i)
  {
    const ShapeIMap a = images(sides[i].first), b = images(sides[i].second);
    for (int k = 1; k <= ef1.Extent(); ++k)
    {
      const ShapeList& fs = ef1(k);
      if (fs.Extent() != 2)
        continue;
      if ((a.Contains(fs.First()) && b.Contains(fs.Last())) || (b.Contains(fs.First()) && a.Contains(fs.Last())))
      {
        edges_of[i].push_back(ef1.FindKey(k));
        if (!added.Contains(ef1.FindKey(k)))
        {
          added.Add(ef1.FindKey(k));
          small.Add(r, TopoDS::Edge(ef1.FindKey(k)));
        }
      }
    }
    if (edges_of[i].empty())
      return std::nullopt;
  }
  if (!build_fillet_bounded(small) || !valid_shape(small.Shape()))
    return std::nullopt;
  const HHist h2 = history_of({s1}, small);
  HHist       h  = compose(input, h01, h2);
  for (int i = 1; i <= blends.Extent(); ++i)
    for (const TopoDS_Shape& e : edges_of[(size_t)i - 1])
      for (const TopoDS_Shape& g : h2->Generated(e))
        if (g.ShapeType() == TopAbs_FACE)
          h->AddModified(blends(i), g);
  return std::make_pair(small.Shape(), h);
}

// A round whose ball runs off one of its faces over that face's tangent edge on its far side (asm-scissor-lift
// 9cbb0e's Fillet 17: r 8 on a nose whose 3.8 mm face runs on tangent into an r 9 hollow): Parasolid's ball rolls on
// the kept face's plane and the next face, its round cut off where it leaves the part (live -154.8 mm³, -72.6 mm²);
// OCCT extends the overrun face past that edge into the material (-250.7 mm³, three faces more), and won't roll on
// once the kept face is gone from under the ball. Lines between faces running along them, ended by walls across them:
// the corner the ball leaves, cut away as a prism, its round face Generated from the edge. Null when no face is overrun
// so (the ball's feet: out of it beyond that edge, in the next face and on the kept face's side away from it), the
// prism's other sides aren't in the air, or the cut fails.
static std::optional<std::pair<TopoDS_Shape, HHist>> fillet_over_smooth_faces(
    const TopoDS_Shape& input, const std::vector<TopoDS_Edge>& es, const std::vector<double>& rs)
{
  ShapeAncMap ef;
  TopExp::MapShapesAndUniqueAncestors(input, TopAbs_EDGE, TopAbs_FACE, ef);
  auto other = [&](const TopoDS_Edge& e, const TopoDS_Shape& f) {
    const ShapeList* l = ef.Seek(e);
    if (l == nullptr || l->Extent() != 2)
      return TopoDS_Face();
    return TopoDS::Face(l->First().IsSame(f) ? l->Last() : l->First());
  };
  auto line_along = [](const TopoDS_Edge& e, const gp_Dir& d) {
    const BRepAdaptor_Curve c(e);
    return c.GetType() == GeomAbs_Line && c.Line().Direction().IsParallel(d, 1e-9);
  };
  // A face's surface runs along d: a plane holding it, a cylinder round an axis along it.
  auto along = [](const TopoDS_Face& f, const gp_Dir& d) {
    const BRepAdaptor_Surface a(f, false);
    if (a.GetType() == GeomAbs_Plane)
      return a.Plane().Axis().Direction().IsNormal(d, 1e-9);
    return a.GetType() == GeomAbs_Cylinder && a.Cylinder().Axis().Direction().IsParallel(d, 1e-9);
  };
  // Per edge: the face it keeps and the face its ball rolls on to (null when it overruns none), and the fill.
  std::vector<std::pair<TopoDS_Face, TopoDS_Face>> onto(es.size());
  std::vector<TopoDS_Shape>                        tools, rounds;
  ShapeIMap                                        off, kept;
  for (size_t i = 0; i < es.size(); ++i)
  {
    const ShapeList* fl = ef.Seek(es[i]);
    const BRepAdaptor_Curve ce(es[i]);
    if (fl == nullptr || fl->Extent() != 2 || ce.GetType() != GeomAbs_Line)
      return std::nullopt;
    const double  r = rs.size() == 1 ? rs[0] : rs[i];
    TopoDS_Vertex a, b;
    TopExp::Vertices(es[i], a, b);
    const gp_Pnt A = BRep_Tool::Pnt(a), B = BRep_Tool::Pnt(b);
    if (A.Distance(B) < Precision::Confusion())
      return std::nullopt;
    const gp_Dir d(gp_Vec(A, B));
    for (const bool first : {true, false})
    {
      const TopoDS_Face f = TopoDS::Face(first ? fl->First() : fl->Last());
      const TopoDS_Face o = TopoDS::Face(first ? fl->Last() : fl->First());
      const BRepAdaptor_Surface sf_(f, false), so_(o, false);
      if (sf_.GetType() != GeomAbs_Plane || so_.GetType() != GeomAbs_Plane || !along(f, d) || !along(o, d))
        continue;
      // f's edges: this one, a line along it tangent to the next face, and two across it on walls square to it.
      TopoDS_Edge rim;
      TopoDS_Face next;
      int         n = 0, walls = 0, edges = 0;
      for (TopExp_Explorer x(f, TopAbs_EDGE); x.More(); x.Next(), ++edges)
      {
        const TopoDS_Edge e = TopoDS::Edge(x.Current());
        const TopoDS_Face g = other(e, f);
        if (e.IsSame(es[i]) || g.IsNull())
          continue;
        TopoDS_Vertex c, dv;
        TopExp::Vertices(e, c, dv);
        const BRepAdaptor_Surface sg(g, false);
        if (sg.GetType() == GeomAbs_Plane && sg.Plane().Axis().Direction().IsParallel(d, 1e-9)
            && std::abs(gp_Vec(BRep_Tool::Pnt(c), BRep_Tool::Pnt(dv)).Dot(gp_Vec(d))) < Precision::Confusion())
          ++walls;
        else if (!g.IsSame(o) && line_along(e, d) && along(g, d) && tangent_across(e, f, g))
        {
          rim  = e;
          next = g;
          ++n;
        }
      }
      if (n != 1 || walls != 2 || edges != 4)
        continue;
      // The fill's section where the edge starts: the edge, where the kept face's plane meets the next face's surface
      // (nearest, on f's outer side), and the rim.
      gp_Pnt        p0;
      gp_Vec        du, dv;
      sf_.D1(0, 0, p0, du, dv);
      gp_Vec nf = du.Crossed(dv);
      if (f.Orientation() == TopAbs_REVERSED)
        nf.Reverse();
      const gp_Lin  rl  = BRepAdaptor_Curve(rim).Line();
      const gp_Pnt  D0  = rl.Location().Translated(gp_Vec(d) * gp_Vec(rl.Location(), A).Dot(gp_Vec(d)));
      const gp_Dir  wo  = gp_Dir(gp_Vec(d).Crossed(gp_Vec(so_.Plane().Axis().Direction())));
      const BRepAdaptor_Surface sn_(next, false);
      std::vector<double> ss; // V' = A + s wo
      if (sn_.GetType() == GeomAbs_Plane)
      {
        const gp_Vec nn(sn_.Plane().Axis().Direction());
        const double den = gp_Vec(wo).Dot(nn);
        if (std::abs(den) > 1e-9)
          ss.push_back(gp_Vec(A, D0).Dot(nn) / den);
      }
      else
      {
        const gp_Cylinder cy = sn_.Cylinder();
        const gp_Pnt      c0 = cy.Location().Translated(gp_Vec(d) * gp_Vec(cy.Location(), A).Dot(gp_Vec(d)));
        const gp_Vec      q(c0, A);
        const double      bq = q.Dot(gp_Vec(wo)), cq = q.SquareMagnitude() - cy.Radius() * cy.Radius(), disc = bq * bq - cq;
        if (disc > 0)
          for (const double sg : {-1.0, 1.0})
            ss.push_back(-bq + sg * std::sqrt(disc));
      }
      std::optional<gp_Pnt> V;
      for (const double sv : ss)
      {
        const gp_Pnt p = A.Translated(gp_Vec(wo) * sv);
        if (gp_Vec(A, p).Dot(nf) > Precision::Confusion() && (!V || A.Distance(p) < A.Distance(*V)))
          V = p;
      }
      if (!V || D0.Distance(*V) < Precision::Confusion() || A.Distance(D0) < Precision::Confusion())
        continue;
      BallSide                sf(f), so(o), sn(next);
      BRepTopAdaptor_FClass2d in_f(f, BRep_Tool::Tolerance(f)), in_next(next, BRep_Tool::Tolerance(next));
      bool                    all = true;
      for (double w : {0.25, 0.5, 0.75})
      {
        gp_Pnt P;
        gp_Vec t;
        ce.D1(ce.FirstParameter() + (ce.LastParameter() - ce.FirstParameter()) * w, P, t);
        gp_Pnt2d uf, uo, un;
        if (!ball_centre(sf, so, P, t, r, uf, uo) || in_f.Perform(uf) != TopAbs_OUT)
        {
          all = false;
          break;
        }
        // Beyond the rim: across it from the edge.
        const gp_Pnt foot = sf.sf->Value(uf.X(), uf.Y());
        if (P.Distance(foot) < Precision::Confusion())
        {
          all = false;
          break;
        }
        const BRepExtrema_DistShapeShape across(rim, BRepBuilderAPI_MakeEdge(P, foot).Edge());
        // Rolling on: its foot in the next face, and on the kept face's side away from the fill (all of it taken).
        if (!across.IsDone() || across.Value() > 0.05 * r || !ball_centre(sn, so, P, t, r, un, uo) || in_next.Perform(un) != TopAbs_IN
            || gp_Vec(P, so.sf->Value(uo.X(), uo.Y())).Dot(gp_Vec(A, *V)) > 0)
        {
          all = false;
          break;
        }
      }
      if (!all)
        continue;
      // The corner the ball leaves where the edge starts: its feet on the kept and the next face and the arc between,
      // closed a little out in the air (checked) over the edge.
      gp_Pnt2d                    uo, un;
      const std::optional<gp_Pnt> C = ball_centre(sn, so, A, gp_Vec(d), r, un, uo);
      if (!C)
        continue;
      const gp_Pnt To = so.sf->Value(uo.X(), uo.Y()), Tn = sn.sf->Value(un.X(), un.Y());
      const gp_Vec vo(*C, To), vn(*C, Tn), vm = vo + vn;
      if (vm.Magnitude() < 0.1 * r || vo.Angle(vn) > M_PI - 0.1 || nf.Magnitude() < 1e-12)
        continue;
      const double  air = 0.25 * r;
      const gp_Vec  m   = nf.Normalized() + vo.Normalized();
      if (m.Magnitude() < 1e-6)
        continue;
      const gp_Pnt Q1 = Tn.Translated(vn.Normalized() * air), Q2 = A.Translated(m.Normalized() * air),
                   Q3 = To.Translated(vo.Normalized() * air);
      BRepClass3d_SolidClassifier cls(input);
      bool                        clear = true;
      const std::array<std::pair<gp_Pnt, gp_Pnt>, 4> legs{{{Tn, Q1}, {Q1, Q2}, {Q2, Q3}, {Q3, To}}};
      for (const auto& [p, q] : legs)
        for (int k = 1; k < 8 && clear; ++k)
        {
          cls.Perform(p.Translated(gp_Vec(p, q) * (k / 8.0) + gp_Vec(A, B) * 0.5), Precision::Confusion());
          clear = cls.State() == TopAbs_OUT;
        }
      if (!clear)
        continue;
      const occ::handle<Geom_Curve> arc(GC_MakeArcOfCircle(To, C->Translated(vm.Normalized() * r), Tn).Value());
      BRepBuilderAPI_MakeWire       wire;
      const TopoDS_Edge             swept = BRepBuilderAPI_MakeEdge(arc).Edge();
      wire.Add(swept);
      for (const auto& [p, q] : legs)
        wire.Add(BRepBuilderAPI_MakeEdge(p, q).Edge());
      if (!wire.IsDone())
        continue;
      BRepBuilderAPI_MakeFace sec(gp_Pln(A, d), wire.Wire());
      if (!sec.IsDone())
        continue;
      BRepPrimAPI_MakePrism prism(sec.Face(), gp_Vec(A, B));
      if (!prism.IsDone())
        continue;
      tools.push_back(prism.Shape());
      rounds.push_back(prism.Generated(swept).First());
      off.Add(f);
      kept.Add(o);
      onto[i] = {o, next};
      break;
    }
    if (onto[i].first.IsNull())
      return std::nullopt;
  }
  // A face cut away that another round keeps: not this.
  for (int k = 1; k <= off.Extent(); ++k)
    if (kept.Contains(off(k)))
      return std::nullopt;
  BRepAlgoAPI_Cut cut;
  cut.SetArguments(single(input));
  cut.SetTools(to_list(tools));
  cut.SetRunParallel(false);
  cut.Build(new_cancel_indicator()->Start());
  if (cut.HasErrors() || !valid_shape(cut.Shape()))
    return std::nullopt;
  std::vector<TopoDS_Shape> args{input};
  args.insert(args.end(), tools.begin(), tools.end());
  const HHist hc = history_of(args, cut);
  // Faces the cut split or made merge with their like neighbours (the walls' new pieces), no others.
  ShapeIMap touched;
  for (const TopoDS_Shape& a : args)
    for (TopExp_Explorer x(a, TopAbs_FACE); x.More(); x.Next())
      for (const TopoDS_Shape& y : hc->Modified(x.Current()))
        touched.Add(y);
  ShapeAncMap cef, cvf;
  TopExp::MapShapesAndUniqueAncestors(cut.Shape(), TopAbs_EDGE, TopAbs_FACE, cef);
  TopExp::MapShapesAndUniqueAncestors(cut.Shape(), TopAbs_VERTEX, TopAbs_FACE, cvf);
  ShapeUpgrade_UnifySameDomain u(cut.Shape(), true, true, false);
  for (int k = 1; k <= cef.Extent(); ++k)
    if (std::any_of(cef(k).begin(), cef(k).end(), [&](const TopoDS_Shape& x) { return !touched.Contains(x); }))
      u.KeepShape(cef.FindKey(k));
  for (int k = 1; k <= cvf.Extent(); ++k)
    if (std::any_of(cvf(k).begin(), cvf(k).end(), [&](const TopoDS_Shape& x) { return !touched.Contains(x); }))
      u.KeepShape(cvf.FindKey(k));
  u.Build();
  if (!valid_shape(u.Shape()))
    return std::nullopt;
  const HHist h = compose(input, hc, u.History());
  for (size_t i = 0; i < es.size(); ++i)
  {
    ShapeList cutr = hc->Modified(rounds[i]);
    if (cutr.IsEmpty() && !hc->IsRemoved(rounds[i]))
      cutr.Append(rounds[i]);
    ShapeIMap made;
    for (const TopoDS_Shape& g : cutr)
    {
      const ShapeList& m = u.History()->Modified(g);
      if (m.IsEmpty() && !u.History()->IsRemoved(g))
        made.Add(g);
      for (const TopoDS_Shape& x : m)
        made.Add(x);
    }
    if (made.IsEmpty())
      return std::nullopt;
    for (const TopoDS_Shape& g : made)
      h->AddGenerated(es[i], g);
  }
  return std::make_pair(u.Shape(), h);
}

// A fillet along a closed edge that OCCT can't take all the way round (skb:
// the 0.002 in mouth of the #8 flat countersunk Type VI recess, a closed
// B-spline with its seam vertex on a lobe): the same fillet with the edge
// split in two at the middle of its range, which OCCT builds as one face,
// Parasolid's (live: 14 faces, the fillet one B-spline face). Null when no
// edge is closed or that fails too.
static std::optional<std::pair<TopoDS_Shape, HHist>> fillet_split_closed(
    const TopoDS_Shape& input, const std::vector<TopoDS_Edge>& es, const std::vector<double>& rs,
    double rmax)
{
  ShapeAncMap e2f;
  TopExp::MapShapesAndAncestors(input, TopAbs_EDGE, TopAbs_FACE, e2f);
  occ::handle<BRepTools_ReShape>    reshape = new BRepTools_ReShape;
  BRep_Builder                      B;
  std::vector<TopoDS_Edge>          es2;
  std::vector<double>               rs2;
  std::vector<std::pair<TopoDS_Edge, std::vector<TopoDS_Edge>>> split;
  for (size_t i = 0; i < es.size(); ++i)
  {
    const TopoDS_Edge fe = TopoDS::Edge(es[i].Oriented(TopAbs_FORWARD));
    TopoDS_Vertex     v0, v1;
    TopExp::Vertices(fe, v0, v1);
    double                    f = 0, l = 0;
    occ::handle<Geom_Curve>   c  = BRep_Tool::Curve(fe, f, l);
    const ShapeList*          fl = e2f.Seek(fe);
    bool                      ok = !c.IsNull() && !v0.IsNull() && v0.IsSame(v1) && fl != nullptr;
    if (ok)
      for (ShapeList::Iterator it(*fl); it.More(); it.Next())
        ok = ok && !BRep_Tool::IsClosed(fe, TopoDS::Face(it.Value()));
    if (!ok)
    {
      es2.push_back(es[i]);
      rs2.push_back(rs[i]);
      continue;
    }
    const double  tol = BRep_Tool::Tolerance(fe), m = 0.5 * (f + l);
    TopoDS_Vertex vm;
    B.MakeVertex(vm, c->Value(m), tol);
    auto piece = [&](double a, double b, const TopoDS_Vertex& va, const TopoDS_Vertex& vb) {
      TopoDS_Edge n;
      B.MakeEdge(n, c, tol);
      B.Add(n, va.Oriented(TopAbs_FORWARD));
      B.Add(n, vb.Oriented(TopAbs_REVERSED));
      B.Range(n, a, b);
      for (ShapeList::Iterator it(*fl); it.More(); it.Next())
      {
        const TopoDS_Face&        F = TopoDS::Face(it.Value());
        double                    pf, pl;
        occ::handle<Geom2d_Curve> pc = BRep_Tool::CurveOnSurface(fe, F, pf, pl);
        B.UpdateEdge(n, pc, F, tol);
        B.Range(n, F, a, b);
      }
      B.SameRange(n, BRep_Tool::SameRange(fe));
      B.SameParameter(n, BRep_Tool::SameParameter(fe));
      return n;
    };
    const std::vector<TopoDS_Edge> two = {piece(f, m, v0, vm), piece(m, l, vm, v0)};
    TopoDS_Compound                cc;
    B.MakeCompound(cc);
    for (const TopoDS_Edge& n : two)
    {
      B.Add(cc, n);
      es2.push_back(n);
      rs2.push_back(rs[i]);
    }
    reshape->Replace(fe, cc);
    split.emplace_back(fe, two);
  }
  if (split.empty())
    return std::nullopt;
  try
  {
    const TopoDS_Shape cut = reshape->Apply(input);
    if (!valid_shape(cut))
      return std::nullopt;
    // Input -> split: the closed edges to their halves, the rest as rebuilt.
    HHist       rh = reshape->History();
    HHist       h1 = new BRepTools_History();
    for (TopAbs_ShapeEnum k : {TopAbs_FACE, TopAbs_EDGE, TopAbs_VERTEX})
    {
      ShapeIMap in;
      TopExp::MapShapes(input, k, in);
      for (int i = 1; i <= in.Extent(); ++i)
      {
        const TopoDS_Shape& x    = in(i);
        bool                done = false;
        for (const auto& [e, two] : split)
          if (e.IsSame(x))
          {
            for (const TopoDS_Edge& n : two)
              h1->AddModified(x, n);
            done = true;
          }
        if (done || rh.IsNull())
          continue;
        const ShapeList& m = rh->Modified(x);
        for (ShapeList::Iterator it(m); it.More(); it.Next())
          h1->AddModified(x, it.Value());
        if (rh->IsRemoved(x))
          h1->Remove(x);
      }
    }
    const Scaled sc(cut, working_scale());
    auto [r, h] = checked_blend(sc.shape, fillet_build(sc, es2, rs2), true, rmax * sc.factor, "fillet");
    auto [out, h2] = sc.unscaled(r, h.IsNull() ? HHist(new BRepTools_History()) : h);
    return std::make_pair(out, compose(input, h1, h2));
  }
  catch (const Standard_Failure&)
  {
    return std::nullopt;
  }
  catch (const std::runtime_error&)
  {
    return std::nullopt;
  }
}

// A fillet whose picks end where a cylinder's seam does (a plate's side running smoothly into a boss, the boss's seam
// on the touching line): OCCT draws its corner there the long way round the cylinder, a body crossing itself. The same
// fillet with the seam in the middle of the longest unpicked arc of that rim. Null where no cylinder is like that or
// the seam's other end isn't on a whole unpicked circle.
static std::optional<std::pair<TopoDS_Shape, HHist>> fillet_seam_moved(
    const TopoDS_Shape& input, const std::vector<TopoDS_Edge>& es, const std::vector<double>& rs, double rmax)
{
  // (On a copy: the edges get curves on the new face.)
  BRepBuilderAPI_Copy      copier(input, true, false);
  const TopoDS_Shape       base = copier.Shape();
  std::vector<TopoDS_Edge> es2;
  ShapeIMap                picked, picked_ends;
  for (const TopoDS_Edge& e : es)
  {
    es2.push_back(TopoDS::Edge(copier.ModifiedShape(e)));
    picked.Add(es2.back());
    TopExp::MapShapes(es2.back(), TopAbs_VERTEX, picked_ends);
  }
  ShapeAncMap e2f;
  TopExp::MapShapesAndAncestors(base, TopAbs_EDGE, TopAbs_FACE, e2f);
  occ::handle<BRepTools_ReShape>                                  reshape = new BRepTools_ReShape;
  BRep_Builder                                                    B;
  std::vector<std::pair<TopoDS_Shape, std::vector<TopoDS_Shape>>> made;
  ShapeIMap                                                       busy;
  for (TopExp_Explorer fx(base, TopAbs_FACE); fx.More(); fx.Next())
  {
    const TopoDS_Face                    a = TopoDS::Face(fx.Current().Oriented(TopAbs_FORWARD));
    TopLoc_Location                      la;
    occ::handle<Geom_CylindricalSurface> cs = occ::down_cast<Geom_CylindricalSurface>(BRep_Tool::Surface(a, la));
    if (cs.IsNull() || a.NbChildren() != 1)
      continue;
    // Its seam, the whole circle at one end of it and the edges round its other end, as its wire uses them.
    TopoDS_Edge              seam, ring;
    std::vector<TopoDS_Edge> uses;
    bool                     ok = true;
    for (TopExp_Explorer x(a, TopAbs_EDGE); x.More() && ok; x.Next())
    {
      const TopoDS_Edge& e = TopoDS::Edge(x.Current());
      TopoDS_Vertex      v0, v1;
      TopExp::Vertices(e, v0, v1);
      if (v0.IsNull() || v1.IsNull() || busy.Contains(e))
        ok = false;
      else if (BRep_Tool::IsClosed(e, a))
      {
        ok   = seam.IsNull() || seam.IsSame(e);
        seam = e;
      }
      else if (v0.IsSame(v1))
      {
        ok   = ring.IsNull() && !picked.Contains(e) && BRepAdaptor_Curve(e).GetType() == GeomAbs_Circle;
        ring = e;
      }
      else
        uses.push_back(e);
    }
    if (!ok || seam.IsNull() || ring.IsNull() || uses.empty())
      continue;
    TopoDS_Vertex s0, s1;
    TopExp::Vertices(seam, s0, s1);
    const TopoDS_Vertex rv = TopExp::FirstVertex(ring);
    if (!(s0.IsSame(rv) && picked_ends.Contains(s1)) && !(s1.IsSame(rv) && picked_ends.Contains(s0)))
      continue;
    // The arc to open: unpicked, at one height.
    size_t arc  = uses.size();
    double turn = 0;
    for (size_t i = 0; i < uses.size(); ++i)
    {
      double                          f2, l2;
      const occ::handle<Geom2d_Curve> pc = BRep_Tool::CurveOnSurface(uses[i], a, f2, l2);
      if (pc.IsNull() || picked.Contains(uses[i]) || BRepAdaptor_Curve(uses[i]).GetType() != GeomAbs_Circle)
        continue;
      const gp_Vec2d d(pc->Value(f2), pc->Value(l2));
      if (std::abs(d.Y()) <= Precision::Confusion() && std::abs(d.X()) > turn)
      {
        turn = std::abs(d.X());
        arc  = i;
      }
    }
    if (arc == uses.size())
      continue;
    const TopoDS_Edge                 open = TopoDS::Edge(uses[arc].Oriented(TopAbs_FORWARD));
    double                            f, l, f2, l2;
    const occ::handle<Geom_Curve>     c     = BRep_Tool::Curve(open, f, l);
    const occ::handle<Geom2d_Curve>   on_a  = BRep_Tool::CurveOnSurface(open, a, f2, l2);
    const double                      m     = 0.5 * (f + l);
    const gp_Pnt2d                    mid   = on_a->Value(m);
    const double                      alpha = mid.X(), v_arc = mid.Y();
    const gp_Cylinder                 ca    = cs->Cylinder().Transformed(la.Transformation());
    const double                      tol   = std::max({BRep_Tool::Tolerance(a), BRep_Tool::Tolerance(open), BRep_Tool::Tolerance(ring)});
    // Its halves, on both its faces.
    TopoDS_Vertex vm, o0, o1;
    B.MakeVertex(vm, c->Value(m), tol);
    TopExp::Vertices(open, o0, o1);
    const auto half = [&](double from, double to, const TopoDS_Vertex& va, const TopoDS_Vertex& vb) {
      TopoDS_Edge n;
      B.MakeEdge(n, c, BRep_Tool::Tolerance(open));
      B.Add(n, va.Oriented(TopAbs_FORWARD));
      B.Add(n, vb.Oriented(TopAbs_REVERSED));
      B.Range(n, from, to);
      for (const TopoDS_Shape& x : e2f.FindFromKey(open))
      {
        double                          p0, p1;
        const occ::handle<Geom2d_Curve> pc = BRep_Tool::CurveOnSurface(open, TopoDS::Face(x), p0, p1);
        if (pc.IsNull())
          continue;
        B.UpdateEdge(n, pc, TopoDS::Face(x), BRep_Tool::Tolerance(open));
        B.Range(n, TopoDS::Face(x), from, to);
      }
      B.SameRange(n, BRep_Tool::SameRange(open));
      B.SameParameter(n, BRep_Tool::SameParameter(open));
      return n;
    };
    const std::vector<TopoDS_Shape> halves = {half(f, m, o0, vm), half(m, l, vm, o1)};
    // The whole circle again, its vertex at the same angle, its parameter the cylinder's u. (On a plane its curve
    // there needs no writing.)
    bool flat = true;
    for (const TopoDS_Shape& x : e2f.FindFromKey(ring))
      flat = flat && (x.IsSame(a) || BRepAdaptor_Surface(TopoDS::Face(x)).GetType() == GeomAbs_Plane);
    if (!flat)
      continue;
    const gp_Ax3&             A = ca.Position();
    const gp_Dir              n = gp_Dir(gp_Vec(A.XDirection()).Crossed(gp_Vec(A.YDirection())));
    const BRepAdaptor_Curve   rc(ring);
    double                    ru, v_ring;
    ElSLib::Parameters(ca, rc.Value(rc.FirstParameter()), ru, v_ring);
    TopoDS_Vertex vr;
    B.MakeVertex(vr, ElSLib::Value(alpha, v_ring, ca), tol);
    TopoDS_Edge circle;
    B.MakeEdge(circle, new Geom_Circle(gp_Ax2(A.Location().Translated(gp_Vec(A.Direction()) * v_ring), n, A.XDirection()), ca.Radius()), tol);
    B.Add(circle, vr.Oriented(TopAbs_FORWARD));
    B.Add(circle, vr.Oriented(TopAbs_REVERSED));
    B.Range(circle, alpha, alpha + 2 * M_PI);
    // The new seam, up the axis.
    const bool    up = v_ring < v_arc;
    const double  lo = std::min(v_ring, v_arc), hi = std::max(v_ring, v_arc);
    TopoDS_Edge   line;
    B.MakeEdge(line, new Geom_Line(ElSLib::Value(alpha, lo, ca), A.Direction()), tol);
    B.Add(line, (up ? vr : vm).Oriented(TopAbs_FORWARD));
    B.Add(line, (up ? vm : vr).Oriented(TopAbs_REVERSED));
    B.Range(line, 0, hi - lo);
    TopoDS_Face F;
    B.MakeFace(F, occ::down_cast<Geom_Surface>(cs->Copy()), la, BRep_Tool::Tolerance(a));
    B.UpdateEdge(circle, new Geom2d_Line(gp_Pnt2d(0, v_ring), gp_Dir2d(1, 0)), F, tol);
    B.Range(circle, F, alpha, alpha + 2 * M_PI);
    B.UpdateEdge(line, new Geom2d_Line(gp_Pnt2d(alpha + 2 * M_PI, lo), gp_Dir2d(0, 1)), new Geom2d_Line(gp_Pnt2d(alpha, lo), gp_Dir2d(0, 1)), F, tol);
    B.Range(line, F, 0, hi - lo);
    // The other edges' curves a whole number of turns into (alpha, alpha + 2 pi).
    const auto carried = [&](const TopoDS_Edge& e) {
      double                    p0, p1;
      occ::handle<Geom2d_Curve> pc = BRep_Tool::CurveOnSurface(e, a, p0, p1);
      const double              k  = std::floor((alpha + 2 * M_PI - pc->Value(0.5 * (p0 + p1)).X()) / (2 * M_PI));
      if (k != 0)
        pc = occ::down_cast<Geom2d_Curve>(pc->Translated(gp_Vec2d(2 * M_PI * k, 0)));
      B.UpdateEdge(e, pc, F, BRep_Tool::Tolerance(e));
      B.Range(e, F, p0, p1);
    };
    TopoDS_Wire W;
    B.MakeWire(W);
    // (A face's outline runs anticlockwise on its surface: the lower end forwards, the seam up, the upper end back.)
    const auto add_ring = [&] { B.Add(W, circle.Oriented(up ? TopAbs_FORWARD : TopAbs_REVERSED)); };
    const auto add_rest = [&] {
      std::vector<TopoDS_Edge> left;
      for (size_t i = 0; i < uses.size(); ++i)
        if (i != arc)
          left.push_back(uses[i]);
      const bool        fwd   = uses[arc].Orientation() == TopAbs_FORWARD;
      const TopoDS_Edge first = TopoDS::Edge(halves[fwd ? 1 : 0].Oriented(uses[arc].Orientation()));
      const TopoDS_Edge last  = TopoDS::Edge(halves[fwd ? 0 : 1].Oriented(uses[arc].Orientation()));
      B.Add(W, first);
      TopoDS_Vertex at = TopExp::LastVertex(first, true);
      while (!left.empty())
      {
        const auto next = std::find_if(left.begin(), left.end(), [&](const TopoDS_Edge& e) { return TopExp::FirstVertex(e, true).IsSame(at); });
        if (next == left.end())
          return false;
        at = TopExp::LastVertex(*next, true);
        B.Add(W, *next);
        left.erase(next);
      }
      B.Add(W, last);
      return at.IsSame(TopExp::FirstVertex(last, true));
    };
    for (size_t i = 0; i < uses.size(); ++i)
      if (i != arc)
        carried(uses[i]);
    for (const TopoDS_Shape& h : halves)
      carried(TopoDS::Edge(h));
    if (up)
      add_ring();
    else
      ok = add_rest();
    B.Add(W, line.Oriented(TopAbs_FORWARD));
    if (up)
      ok = add_rest();
    else
      add_ring();
    B.Add(W, line.Oriented(TopAbs_REVERSED));
    W.Closed(true);
    B.Add(F, W);
    if (!ok || !BRepCheck_Analyzer(F).IsValid())
      continue;
    TopoDS_Compound two;
    B.MakeCompound(two);
    for (const TopoDS_Shape& h : halves)
      B.Add(two, h);
    const bool same = rc.Circle().Axis().Direction().Dot(n) > 0;
    reshape->Replace(open, two);
    reshape->Replace(ring.Oriented(TopAbs_FORWARD), circle.Oriented(same ? TopAbs_FORWARD : TopAbs_REVERSED));
    reshape->Replace(a, F);
    made.push_back({open, halves});
    made.push_back({ring, {circle}});
    made.push_back({seam, {line}});
    TopExp::MapShapes(a, TopAbs_EDGE, busy);
  }
  if (made.empty())
    return std::nullopt;
  try
  {
    const TopoDS_Shape cut = reshape->Apply(base);
    if (!valid_shape(cut))
      return std::nullopt;
    const HHist rh = reshape->History();
    HHist       h1 = new BRepTools_History();
    for (TopAbs_ShapeEnum k : {TopAbs_FACE, TopAbs_EDGE, TopAbs_VERTEX})
    {
      ShapeIMap in;
      TopExp::MapShapes(input, k, in);
      for (int i = 1; i <= in.Extent(); ++i)
      {
        const TopoDS_Shape x    = copier.ModifiedShape(in(i));
        const auto         mine = std::find_if(made.begin(), made.end(), [&](const auto& w) { return w.first.IsSame(x); });
        if (mine != made.end())
        {
          for (const TopoDS_Shape& y : mine->second)
            h1->AddModified(in(i), y);
          continue;
        }
        const bool gone = !rh.IsNull() && rh->IsRemoved(x);
        if (gone)
          h1->Remove(in(i));
        else if (rh.IsNull() || rh->Modified(x).IsEmpty())
          h1->AddModified(in(i), x);
        else
          for (const TopoDS_Shape& y : rh->Modified(x))
            h1->AddModified(in(i), y);
      }
    }
    const Scaled sc(cut, working_scale());
    auto [r, h]    = checked_blend(sc.shape, fillet_build(sc, es2, rs), true, rmax * sc.factor, "fillet");
    auto [out, h2] = sc.unscaled(r, h.IsNull() ? HHist(new BRepTools_History()) : h);
    return std::make_pair(out, compose(input, h1, h2));
  }
  catch (const Standard_Failure&)
  {
    return std::nullopt;
  }
  catch (const std::runtime_error&)
  {
    return std::nullopt;
  }
}

// CPU seconds a fillet, chamfer, draft or face deletion may take (qa
// FILLET-HANG: > 1 h in OCCT's blend approximation; DRAFT-HANG: > 20 min in
// its defeaturing); NOSHAPE_BLEND_BUDGET overrides (tests).
namespace
{
// set_blend_budget's: this thread's budget for the blends (0: the default).
thread_local double t_blend_budget = 0;
} // namespace

double set_blend_budget(double seconds)
{
  const double was = t_blend_budget;
  t_blend_budget   = seconds > 0 ? seconds : 0;
  return was;
}

double blend_budget_seconds()
{
  if (t_blend_budget > 0)
    return t_blend_budget;
  const char* v = std::getenv("NOSHAPE_BLEND_BUDGET");
  return v != nullptr ? std::atof(v) : 30.0;
}

// A fillet of one straight edge between two planar faces whose ends meet
// planar caps through straight edges square to it (a box's or a plate's
// corner edge), built directly: the two faces trimmed back to the tangent
// lines, each cap's corner rounded, the cylinder between (REGEN-SPEED:
// OCCT's fillet and its check took ~10 ms each on live's 30-feature part).
// False when it doesn't apply; the caller fillets as usual.
static bool fillet_square_corner(const TopoDS_Shape& s, const TopoDS_Edge& e, double R, TopoDS_Shape& out, HHist& hist)
{
  auto no = [](int why) {
    if (std::getenv("NOSHAPE_BLEND_DEBUG"))
      std::fprintf(stderr, "square corner: no (%d)\n", why);
    return false;
  };
  auto only = [](const TopoDS_Shape& x, TopAbs_ShapeEnum k, TopoDS_Shape& one) {
    int n = 0;
    for (TopExp_Explorer it(x, k); it.More(); it.Next(), ++n)
      one = it.Current();
    return n == 1;
  };
  TopoDS_Shape solid, shell;
  if (!only(s, TopAbs_SOLID, solid) || !only(solid, TopAbs_SHELL, shell))
    return no(1);
  if (BRepAdaptor_Curve(e).GetType() != GeomAbs_Line)
    return no(2);
  Bnd_Box all;
  BRepBndLib::Add(solid, all, false);
  const double tol = 1e-7 * std::max(1.0, std::sqrt(all.SquareExtent()));
  ShapeAncMap ef, ve;
  TopExp::MapShapesAndUniqueAncestors(solid, TopAbs_EDGE, TopAbs_FACE, ef);
  TopExp::MapShapesAndUniqueAncestors(solid, TopAbs_VERTEX, TopAbs_EDGE, ve);
  const ShapeList* fl = ef.Seek(e);
  if (fl == nullptr || fl->Extent() != 2)
    return no(3);
  const TopoDS_Face F1 = TopoDS::Face(fl->First()), F2 = TopoDS::Face(fl->Last());
  auto normal = [](const TopoDS_Face& f, gp_Dir& n) {
    BRepAdaptor_Surface a(f, false);
    if (a.GetType() != GeomAbs_Plane)
      return false;
    const gp_Pln pl = a.Plane();
    n               = pl.Position().Direct() ? pl.Axis().Direction() : pl.Axis().Direction().Reversed();
    if (f.Orientation() == TopAbs_REVERSED)
      n.Reverse();
    return true;
  };
  gp_Dir n1, n2;
  if (!normal(F1, n1) || !normal(F2, n2))
    return no(4);
  TopoDS_Vertex V[2];
  TopExp::Vertices(TopoDS::Edge(e.Oriented(TopAbs_FORWARD)), V[0], V[1]);
  if (V[0].IsNull() || V[1].IsNull() || V[0].IsSame(V[1]))
    return no(5);
  const gp_Pnt P[2] = {BRep_Tool::Pnt(V[0]), BRep_Tool::Pnt(V[1])};
  const double L    = P[0].Distance(P[1]);
  if (L <= 100 * tol)
    return no(6);
  const gp_Dir D(gp_Vec(P[0], P[1]));
  // Per end: the edge on F1 (a), on F2 (b), the cap (C), their far vertices.
  TopoDS_Edge   a[2], b[2];
  TopoDS_Face   C[2];
  TopoDS_Vertex fa[2], fb[2];
  gp_Dir        u1, u2;
  auto          on = [&](const TopoDS_Shape& x, const TopoDS_Face& f) {
    const ShapeList* l = ef.Seek(x);
    if (l == nullptr)
      return false;
    for (ShapeList::Iterator it(*l); it.More(); it.Next())
      if (it.Value().IsSame(f))
        return true;
    return false;
  };
  for (int i = 0; i < 2; ++i)
  {
    const ShapeList* el = ve.Seek(V[i]);
    if (el == nullptr || el->Extent() != 3)
      return no(7);
    for (ShapeList::Iterator it(*el); it.More(); it.Next())
    {
      const TopoDS_Edge x = TopoDS::Edge(it.Value());
      if (x.IsSame(e))
        continue;
      if (BRepAdaptor_Curve(x).GetType() != GeomAbs_Line)
        return no(8);
      TopoDS_Vertex x0, x1;
      TopExp::Vertices(TopoDS::Edge(x.Oriented(TopAbs_FORWARD)), x0, x1);
      const TopoDS_Vertex far_v = x0.IsSame(V[i]) ? x1 : x0;
      if (on(x, F1))
      {
        a[i]  = x;
        fa[i] = far_v;
      }
      else if (on(x, F2))
      {
        b[i]  = x;
        fb[i] = far_v;
      }
    }
    if (a[i].IsNull() || b[i].IsNull())
      return no(9);
    // The cap: the other face of a, the same as b's.
    const ShapeList* al = ef.Seek(a[i]);
    const ShapeList* bl = ef.Seek(b[i]);
    if (al == nullptr || bl == nullptr || al->Extent() != 2 || bl->Extent() != 2)
      return no(10);
    const TopoDS_Face ca = TopoDS::Face(al->First().IsSame(F1) ? al->Last() : al->First());
    const TopoDS_Face cb = TopoDS::Face(bl->First().IsSame(F2) ? bl->Last() : bl->First());
    gp_Dir            nc;
    if (!ca.IsSame(cb) || ca.IsSame(F1) || ca.IsSame(F2) || !normal(ca, nc) || !nc.IsParallel(D, 1e-12))
      return no(11);
    C[i]               = ca;
    const gp_Dir da(gp_Vec(P[i], BRep_Tool::Pnt(fa[i]))), db(gp_Vec(P[i], BRep_Tool::Pnt(fb[i])));
    if (i == 0)
    {
      u1 = da;
      u2 = db;
    }
    else if (!da.IsEqual(u1, 1e-12) || !db.IsEqual(u2, 1e-12))
      return no(12);
  }
  if (C[0].IsSame(C[1]) || std::abs(u1.Dot(D)) > 1e-12 || std::abs(u2.Dot(D)) > 1e-12 || std::abs(u1.Dot(n1)) > 1e-12 || std::abs(u2.Dot(n2)) > 1e-12)
    return no(13);
  // Convex: each face lies behind the other's plane.
  if (!(gp_Vec(u1).Dot(gp_Vec(n2)) < -1e-9 && gp_Vec(u2).Dot(gp_Vec(n1)) < -1e-9))
    return no(14);
  const double alpha = u1.Angle(u2);
  const double d     = R / std::tan(alpha / 2);
  for (int i = 0; i < 2; ++i)
    if (P[i].Distance(BRep_Tool::Pnt(fa[i])) <= d + 100 * tol || P[i].Distance(BRep_Tool::Pnt(fb[i])) <= d + 100 * tol)
      return no(15);
  // Nothing else of F1, F2 or the caps in the region the fillet takes.
  {
    const TopoDS_Shape keep[] = {e, a[0], a[1], b[0], b[1]};
    for (const TopoDS_Face& f : {F1, F2, C[0], C[1]})
      for (TopExp_Explorer x(f, TopAbs_EDGE); x.More(); x.Next())
      {
        bool known = false;
        for (const TopoDS_Shape& k : keep)
          known = known || x.Current().IsSame(k);
        if (known)
          continue;
        BRepExtrema_DistShapeShape dist(e, x.Current());
        if (!dist.IsDone() || dist.Value() <= d * M_SQRT2 + 100 * tol)
          return no(16);
      }
  }
  // The fillet's cylinder: axis on the bisector, R from both faces.
  const gp_Dir bis(gp_Vec(u1) + gp_Vec(u2));
  const double off = R / std::sin(alpha / 2);
  const gp_Pnt A0  = P[0].Translated(gp_Vec(bis) * off);
  const gp_Pnt W1 = P[0].Translated(gp_Vec(u1) * d), W2 = P[0].Translated(gp_Vec(u2) * d);
  // As OCCT frames its fillet cylinders: x towards the first face's tangent
  // line, u from 0 to the blend's angle (y turned when that is clockwise).
  const gp_Dir X(gp_Vec(A0, W1));
  gp_Ax3       ax(A0, D, X);
  const gp_Vec r2(A0, W2);
  if (r2.Dot(gp_Vec(ax.YDirection())) < 0)
    ax.YReverse();
  const double beta = std::atan2(r2.Dot(gp_Vec(ax.YDirection())), r2.Dot(gp_Vec(X)));
  occ::handle<Geom_CylindricalSurface> cyl = new Geom_CylindricalSurface(ax, R);
  BRepBuilderAPI_MakeFace              mf(cyl, 0, beta, 0, L, tol);
  if (!mf.IsDone())
    return no(17);
  TopoDS_Face blend = mf.Face();
  {
    BRepAdaptor_Surface bs(blend);
    gp_Pnt              p;
    gp_Vec              du, dv;
    bs.D1(0.5 * beta, 0.5 * L, p, du, dv);
    gp_Vec nn = du.Crossed(dv);
    if (blend.Orientation() == TopAbs_REVERSED)
      nn.Reverse();
    const gp_Lin axis(A0, D);
    if (nn.Dot(gp_Vec(ElCLib::Value(ElCLib::Parameter(axis, p), axis), p)) < 0)
      blend.Reverse();
  }
  // Its edges: the tangent lines on F1 / F2, the arcs on the caps.
  TopoDS_Edge t1, t2, arc[2];
  for (TopExp_Explorer x(blend, TopAbs_EDGE); x.More(); x.Next())
  {
    const TopoDS_Edge ed = TopoDS::Edge(x.Current());
    BRepAdaptor_Curve c(ed);
    const gp_Pnt      m = c.Value(0.5 * (c.FirstParameter() + c.LastParameter()));
    if (c.GetType() == GeomAbs_Line)
      (gp_Lin(W1, D).Distance(m) < gp_Lin(W2, D).Distance(m) ? t1 : t2) = ed;
    else
      arc[gp_Vec(P[0], m).Dot(gp_Vec(D)) < 0.5 * L ? 0 : 1] = ed;
  }
  if (t1.IsNull() || t2.IsNull() || arc[0].IsNull() || arc[1].IsNull())
    return no(18);
  // The fillet face's vertices, by position: the nearest (a corner edge shorter than the search distance, a 0.05 mm
  // plate's, has both ends' vertices within it).
  auto vertex_at = [&](const gp_Pnt& p) {
    TopoDS_Vertex best;
    double        nearest = 1000 * tol;
    for (TopExp_Explorer x(blend, TopAbs_VERTEX); x.More(); x.Next())
      if (const double dist = BRep_Tool::Pnt(TopoDS::Vertex(x.Current())).Distance(p); dist < nearest)
      {
        nearest = dist;
        best    = TopoDS::Vertex(x.Current());
      }
    return best;
  };
  TopoDS_Edge na[2], nb[2];
  for (int i = 0; i < 2; ++i)
  {
    const gp_Pnt  Pi = P[i];
    TopoDS_Vertex w1 = vertex_at(Pi.Translated(gp_Vec(u1) * d)), w2 = vertex_at(Pi.Translated(gp_Vec(u2) * d));
    if (w1.IsNull() || w2.IsNull())
      return no(19);
    // a, b shortened to the tangent points, in their own direction.
    auto shortened = [&](const TopoDS_Edge& x, const TopoDS_Vertex& w, const TopoDS_Vertex& far_v) {
      TopoDS_Vertex x0, x1;
      TopExp::Vertices(TopoDS::Edge(x.Oriented(TopAbs_FORWARD)), x0, x1);
      return x0.IsSame(V[i]) ? BRepBuilderAPI_MakeEdge(w, far_v).Edge() : BRepBuilderAPI_MakeEdge(far_v, w).Edge();
    };
    na[i] = shortened(a[i], w1, fa[i]);
    nb[i] = shortened(b[i], w2, fb[i]);
  }
  // Orientation of a new edge in a face: against the fillet face's use.
  auto against = [&](const TopoDS_Edge& x, const TopoDS_Face& f) {
    TopAbs_Orientation in_blend = TopAbs_FORWARD;
    for (TopExp_Explorer it(blend, TopAbs_EDGE); it.More(); it.Next())
      if (it.Current().IsSame(x))
        in_blend = it.Current().Orientation();
    const TopAbs_Orientation r = TopAbs::Reverse(in_blend);
    return f.Orientation() == TopAbs_REVERSED ? TopAbs::Reverse(r) : r;
  };
  BRep_Builder B;
  // `f` with edges replaced (`subst`: old -> new, same direction) and
  // `extra` added after the edge it follows.
  auto rebuilt = [&](const TopoDS_Face& f, const std::vector<std::pair<TopoDS_Shape, TopoDS_Shape>>& subst, const TopoDS_Shape& after, const TopoDS_Shape& extra) {
    const TopoDS_Face fwd = TopoDS::Face(f.Oriented(TopAbs_FORWARD));
    TopoDS_Face       nf  = TopoDS::Face(fwd.EmptyCopied());
    for (TopoDS_Iterator w(fwd); w.More(); w.Next())
    {
      TopoDS_Wire nw;
      B.MakeWire(nw);
      for (TopoDS_Iterator x(w.Value()); x.More(); x.Next())
      {
        TopoDS_Shape put = x.Value();
        for (const auto& [o, n] : subst)
          if (x.Value().IsSame(o))
            put = n.ShapeType() == TopAbs_EDGE && !o.IsSame(e) ? n.Oriented(x.Value().Orientation()) : n;
        B.Add(nw, put);
        if (!after.IsNull() && x.Value().IsSame(after))
          B.Add(nw, extra);
      }
      nw.Closed(true);
      B.Add(nf, nw);
    }
    for (TopExp_Explorer x(nf, TopAbs_EDGE); x.More(); x.Next())
      for (const auto& [o, n] : subst)
        if (x.Current().IsSame(n))
          BRepLib::BuildPCurveForEdgeOnPlane(TopoDS::Edge(x.Current()), nf);
    if (!extra.IsNull())
      BRepLib::BuildPCurveForEdgeOnPlane(TopoDS::Edge(extra), nf);
    nf.Orientation(f.Orientation());
    return nf;
  };
  const TopoDS_Face nF1 = rebuilt(F1, {{e, t1.Oriented(against(t1, F1))}, {a[0], na[0]}, {a[1], na[1]}}, TopoDS_Shape(), TopoDS_Shape());
  const TopoDS_Face nF2 = rebuilt(F2, {{e, t2.Oriented(against(t2, F2))}, {b[0], nb[0]}, {b[1], nb[1]}}, TopoDS_Shape(), TopoDS_Shape());
  TopoDS_Face       nC[2];
  for (int i = 0; i < 2; ++i)
    nC[i] = rebuilt(C[i], {{a[i], na[i]}, {b[i], nb[i]}}, a[i], arc[i].Oriented(against(arc[i], C[i])));
  TopoDS_Shell ns;
  B.MakeShell(ns);
  for (TopoDS_Iterator it(shell); it.More(); it.Next())
  {
    const TopoDS_Shape& f = it.Value();
    const TopoDS_Shape* r = f.IsSame(F1) ? &nF1 : f.IsSame(F2) ? &nF2 : f.IsSame(C[0]) ? &nC[0] : f.IsSame(C[1]) ? &nC[1] : nullptr;
    B.Add(ns, r != nullptr ? r->Oriented(f.Orientation()) : f);
  }
  B.Add(ns, blend);
  ns.Closed(true);
  TopoDS_Solid so;
  B.MakeSolid(so);
  B.Add(so, ns); // (the faces as the shell's iterator gives them: already in the solid's orientation)
  if (!closed_and_oriented(so))
    return no(20);
  HHist h = new BRepTools_History();
  h->AddModified(F1, nF1);
  h->AddModified(F2, nF2);
  for (int i = 0; i < 2; ++i)
  {
    h->AddModified(C[i], nC[i]);
    h->AddModified(a[i], na[i]);
    h->AddModified(b[i], nb[i]);
  }
  h->AddGenerated(e, blend);
  out  = so;
  hist = h;
  return true;
}

// Whether a blend's result has a sliver: a new face narrower than a twentieth of the radius across its size. (Each area
// to 1% first, exact only near the limit: a free-form face's exact area took ~5 ms, c2-hunting-knife's Fillet 6 15 of its
// 20 ms.)
static bool blend_slivers(const TopoDS_Shape& input, const TopoDS_Shape& r, double radius)
{
  ShapeIMap old;
  TopExp::MapShapes(input, TopAbs_FACE, old);
  for (TopExp_Explorer x(r, TopAbs_FACE); x.More(); x.Next())
  {
    if (old.Contains(x.Current()))
      continue;
    Bnd_Box b;
    BRepBndLib::Add(x.Current(), b);
    const double limit = 0.05 * radius * std::sqrt(b.SquareExtent());
    GProp_GProps rough;
    BRepGProp::SurfaceProperties(x.Current(), rough, 1e-2);
    if (rough.Mass() > 1.1 * limit)
      continue;
    if (rough.Mass() < 0.9 * limit)
      return true;
    GProp_GProps g;
    BRepGProp::SurfaceProperties(x.Current(), g);
    if (g.Mass() < limit)
      return true;
  }
  return false;
}

// A failed fillet's overflow error put off (set_fillet_overflow_deferred): whether the last fillet on this thread that
// failed past its fallbacks overflowed, for fillet_deferred_overflows.
static thread_local bool t_overflow_deferred = false;
static thread_local bool t_overflow_pending  = false;

void set_fillet_overflow_deferred(bool on) { t_overflow_deferred = on; }

bool fillet_deferred_overflows() { return std::exchange(t_overflow_pending, false); }

// The edges' chains run smoothly and end only on flat faces square to them: a round ending on anything else, or beside
// an edge running on, has more to it than its tool.
static bool chains_end_square(const ShapeAncMap& ef, const TopoDS_Shape& in, const std::vector<TopoDS_Edge>& es)
{
  ShapeIMap picked, corners;
  for (const TopoDS_Edge& e : es)
  {
    picked.Add(e);
    TopExp::MapShapes(e, TopAbs_VERTEX, corners);
  }
  ShapeAncMap ve, vf;
  TopExp::MapShapesAndUniqueAncestors(in, TopAbs_VERTEX, TopAbs_EDGE, ve);
  TopExp::MapShapesAndUniqueAncestors(in, TopAbs_VERTEX, TopAbs_FACE, vf);
  const auto inward = [](const TopoDS_Edge& e, const TopoDS_Vertex& v) {
    const BRepAdaptor_Curve c(e);
    const double            t = BRep_Tool::Parameter(v, e);
    gp_Pnt                  p;
    gp_Vec                  d;
    c.D1(t, p, d);
    return t > (c.FirstParameter() + c.LastParameter()) / 2 ? d.Reversed() : d;
  };
  for (int i = 1; i <= corners.Extent(); ++i)
  {
    const TopoDS_Vertex      v = TopoDS::Vertex(corners(i));
    std::vector<TopoDS_Edge> at;
    for (ShapeList::Iterator it(ve.FindFromKey(v)); it.More(); it.Next())
      if (picked.Contains(it.Value()))
        at.push_back(TopoDS::Edge(it.Value()));
    if (at.empty() || at.size() > 2)
      return false;
    if (at.size() == 1 && TopExp::FirstVertex(at[0]).IsSame(TopExp::LastVertex(at[0])))
      continue;
    const gp_Vec d = inward(at[0], v);
    if (d.Magnitude() < gp::Resolution())
      return false;
    if (at.size() == 2)
    {
      if (!d.IsOpposite(inward(at[1], v), 1e-4))
        return false;
      continue;
    }
    const ShapeList& own = ef.FindFromKey(at[0]);
    for (ShapeList::Iterator f(vf.FindFromKey(v)); f.More(); f.Next())
    {
      if (std::any_of(own.cbegin(), own.cend(), [&f](const TopoDS_Shape& o) { return o.IsSame(f.Value()); }))
        continue;
      const BRepAdaptor_Surface a(TopoDS::Face(f.Value()), false);
      if (a.GetType() != GeomAbs_Plane || !gp_Vec(a.Plane().Axis().Direction()).IsParallel(d, 1e-6))
        return false;
    }
  }
  return true;
}

// Whether flat face `f` is no narrower than the rounds of radii `r` on its edges take of it: straight across it from
// each of them, both sides' setbacks fit before the next edge.
static bool rounds_fit(const TopoDS_Face& f, const ShapeAncMap& ef, const std::function<double(const TopoDS_Shape&)>& r)
{
  if (BRepAdaptor_Surface(f, false).GetType() != GeomAbs_Plane)
    return false;
  const auto outward = [](const TopoDS_Edge& e, const TopoDS_Face& g, double t) {
    double                          a, b;
    const occ::handle<Geom2d_Curve> c = BRep_Tool::CurveOnSurface(e, g, a, b);
    if (c.IsNull())
      return gp_Vec();
    const gp_Pnt2d uv = c->Value(t);
    gp_Pnt         p;
    gp_Vec         u, v;
    BRepAdaptor_Surface(g, false).D1(uv.X(), uv.Y(), p, u, v);
    return g.Orientation() == TopAbs_REVERSED ? v.Crossed(u) : u.Crossed(v);
  };
  // What the round on `e` takes of `f`; no number where it can't tell.
  const auto setback = [&](const TopoDS_Edge& e, double t) {
    const double radius = r(e);
    if (radius == 0)
      return 0.0;
    for (ShapeList::Iterator g(ef.FindFromKey(e)); g.More(); g.Next())
    {
      if (g.Value().IsSame(f))
        continue;
      const gp_Vec n = outward(e, f, t), m = outward(e, TopoDS::Face(g.Value()), t);
      if (n.Magnitude() > gp::Resolution() && m.Magnitude() > gp::Resolution())
        return radius * std::tan(n.Angle(m) / 2);
    }
    return std::numeric_limits<double>::quiet_NaN();
  };
  Bnd_Box box;
  BRepBndLib::Add(f, box);
  const double size = std::sqrt(box.SquareExtent());
  bool         any  = false;
  for (TopExp_Explorer x(f, TopAbs_EDGE); x.More(); x.Next())
  {
    const TopoDS_Edge& e = TopoDS::Edge(x.Current());
    const double       radius = r(e);
    if (radius == 0)
      continue;
    const BRepAdaptor_Curve c(e);
    for (const double s : {0.05, 0.5, 0.95})
    {
      const double t = c.FirstParameter() + s * (c.LastParameter() - c.FirstParameter());
      gp_Pnt       p;
      gp_Vec       d;
      c.D1(t, p, d);
      gp_Vec in = outward(e, f, t).Crossed(e.Orientation() == TopAbs_REVERSED ? d.Reversed() : d);
      if (in.Magnitude() < gp::Resolution())
        return false;
      in.Normalize();
      const TopoDS_Edge ray = BRepBuilderAPI_MakeEdge(p.Translated(in * (1e-3 * radius)), p.Translated(in * (size + radius))).Edge();
      double            width = std::numeric_limits<double>::infinity(), across = 0;
      for (TopExp_Explorer y(f, TopAbs_EDGE); y.More(); y.Next())
      {
        const TopoDS_Edge&         o = TopoDS::Edge(y.Current());
        BRepExtrema_DistShapeShape hit(ray, o);
        if (!hit.IsDone() || hit.NbSolution() == 0 || hit.Value() > Precision::Confusion())
          continue;
        const double at = hit.PointOnShape1(1).Distance(p);
        if (at >= width)
          continue;
        double u = BRepAdaptor_Curve(o).FirstParameter();
        if (hit.SupportTypeShape2(1) == BRepExtrema_IsOnEdge)
          hit.ParOnEdgeS2(1, u);
        else if (hit.SupportTypeShape2(1) == BRepExtrema_IsVertex)
          u = BRep_Tool::Parameter(TopoDS::Vertex(hit.SupportOnShape2(1)), o);
        width  = at;
        across = setback(o, u);
      }
      const double own = setback(e, t);
      if (!std::isfinite(width) || !(own + across <= width + 1e-5 * radius))
        return false;
      any = any || own > 1e-5 * radius;
    }
  }
  return any;
}

// Every face of the part that is gone in `r` was taken up by its own rounds, no wider than it (wider or crossing rounds: OCCT's own retries tell).
static bool lost_faces_fit(const TopoDS_Shape& in, const ShapeAncMap& ef, const std::vector<TopoDS_Edge>& es, const std::vector<double>& rs,
                             const std::pair<TopoDS_Shape, HHist>& r)
{
  const auto radius = [&](const TopoDS_Shape& e) {
    const auto k = std::find_if(es.begin(), es.end(), [&e](const TopoDS_Edge& p) { return p.IsSame(e); });
    return k == es.end() ? 0.0 : rs[k - es.begin()];
  };
  ShapeIMap out;
  TopExp::MapShapes(r.first, TopAbs_FACE, out);
  for (TopExp_Explorer f(in, TopAbs_FACE); f.More(); f.Next())
    if (!out.Contains(f.Current()) && r.second->Modified(f.Current()).IsEmpty() && !rounds_fit(TopoDS::Face(f.Current()), ef, radius))
      return false;
  return true;
}

static OpOut op_fillet_unbudgeted(const OcShape& s, const OcShapeList& edges, rust::Slice<const double> radii,
                bool checked)
{
  require_non_null(s.shape, "shape");
  if (std::getenv("NOSHAPE_DUMP_OPS"))
  {
    std::ostringstream p;
    p.precision(17);
    p << "fillet checked " << checked << " radii";
    for (double r : radii)
      p << " " << r;
    dump_op("fillet", s.shape, edges.items, p.str());
  }
  if (edges.items.empty())
    fail_invalid("fillet needs at least one edge");
  if (radii.size() != 1 && radii.size() != edges.items.size())
    fail_invalid("fillet radii must be one value or one per edge");
  std::vector<TopoDS_Edge> es;
  std::vector<double>      rs;
  double                   rmax = 0;
  for (size_t i = 0; i < edges.items.size(); ++i)
  {
    const double r = radii.size() == 1 ? radii[0] : radii[i];
    if (!(r > 1e-9))
      fail_invalid("fillet radius must be positive");
    es.push_back(first_adjacent_face_edge_check(s.shape, edges.items[i], "fillet edge"));
    rs.push_back(r);
    rmax = std::max(rmax, r);
  }
  // Pieces of one line, a gap between them: one fillet over the whole line, as live (OCCT stops each at the gap).
  if (checked && es.size() > 1 && !legacy_topology())
  {
    std::optional<std::pair<TopoDS_Shape, HHist>> spans;
    {
      const KernelTimer timer("blend.spans");
      spans = fillet_as_cut(s.shape, es, rs, true);
    }
    if (spans)
      return make_result({s.shape}, spans->first, spans->second.get());
  }
  // A rim's round past the face around it: the part less the revolved corner (live F5's R6).
  if (checked && es.size() == 1 && !legacy_blend_pairs())
  {
    std::optional<std::pair<TopoDS_Shape, HHist>> rim;
    {
      const KernelTimer timer("blend.rim_cut");
      rim = fillet_rim_as_cut(s.shape, es[0], rs[0]);
    }
    if (rim)
      return make_result({s.shape}, rim->first, rim->second.get());
  }
  // One square corner edge: built directly.
  if (checked && es.size() == 1)
  {
    TopoDS_Shape r;
    HHist        h;
    bool         done = false;
    {
      const KernelTimer timer("blend.square_corner");
      done = fillet_square_corner(s.shape, es[0], rs[0], r, h);
    }
    if (done)
      return make_result({s.shape}, r, h.get());
  }
  // noshape's own (NOSHAPE_BLEND_RUST=1), where it builds the blend exactly (after the square corner, which
  // takes its single edges with a history of its own).
  {
    std::vector<std::array<double, 3>> sp;
    for (double r : rs)
      sp.push_back({0, r, r});
    TopoDS_Shape r;
    HHist        h;
    if (rust_blend(s, es, sp, {}, r, h))
      return make_result({s.shape}, r, h.get());
  }
  // OCCT's blends can change their input in place when they fail (qa CRASH-2045: ChFi3d's "TopoDS_UnCompatibleShapes"
  // left the cached body invalid, and a later operation read freed topology): from here on they run on a copy (the
  // same sub-shapes in the same order: the history's indices are the input's).
  BRepBuilderAPI_Copy copy(s.shape, true, false);
  const TopoDS_Shape  in = copy.Shape();
  // (The copy's edges are new: intentional splits stay marked, as through a Boolean's copies.)
  carry_kept_marks(s.shape, [&](const TopoDS_Shape& x) { return std::vector<TopoDS_Shape>{copy.ModifiedShape(x)}; });
  for (TopoDS_Edge& e : es)
    e = TopoDS::Edge(copy.ModifiedShape(e));
  // Rounds that run into earlier rounds of their radius at a stationary ball (OCCT fails them, slowly): the part less
  // each round's removal first.
  if (checked && !legacy_blend_finish())
  {
    std::optional<std::pair<TopoDS_Shape, HHist>> by;
    {
      const KernelTimer timer("blend.over_smooth_faces");
      by = fillet_over_smooth_faces(in, es, rs);
    }
    if (by)
    {
      tighten_new_tolerances(in, by->first, accurate(in));
      return make_result({in}, by->first, by->second.get());
    }
    {
      const KernelTimer timer("blend.by_tools");
      by = fillet_by_tools(in, es, rs);
    }
    if (by)
    {
      tighten_new_tolerances(in, by->first, accurate(in));
      return make_result({in}, by->first, by->second.get());
    }
    // A tangent chain whose arcs change support: OCCT's round of it has slivers (cf-snap-hook's Fillet 6): exact first.
    {
      const KernelTimer timer("blend.by_tools.first");
      by = fillet_by_tools(in, es, rs, 2);
    }
    if (by)
    {
      tighten_new_tolerances(in, by->first, accurate(in));
      return make_result({in}, by->first, by->second.get());
    }
  }
  if (checked)
  {
    const SlabBlend blend = [&](const TopoDS_Shape& slab, const std::vector<int>& idx,
                                const std::function<TopoDS_Shape(const TopoDS_Shape&)>& image, TopoDS_Shape& r, HHist& rh) {
      BRepFilletAPI_MakeFillet mk(slab);
      for (int i : idx)
        mk.Add(rs[(size_t)i], TopoDS::Edge(image(es[(size_t)i])));
      if (!build_fillet_bounded(mk))
        return false;
      r  = mk.Shape();
      rh = history_of({slab}, mk);
      HHist corners;
      r = exact_vertex_blends(r, corners);
      if (!corners.IsNull())
        rh = compose(slab, rh, corners);
      return valid_shape(r);
    };
    TopoDS_Shape out;
    HHist        h;
    if (blend_in_slabs(in, es, 2 * rmax, blend, out, h))
    {
      tighten_new_tolerances(in, out, accurate(in));
      return make_result({in}, out, h.get());
    }
  }
  std::optional<bool> overflow_verdict;
  const auto overflows_once = [&] {
    if (!overflow_verdict)
    {
      const KernelTimer timer("blend.overflows");
      overflow_verdict = fillet_overflows(in, es, rs);
    }
    return *overflow_verdict;
  };
  // OCCT's round of a tangent chain crossing from one support to the next with a sliver face at the joint (cf-snap-hook's
  // Fillet 6: six 0.1 mm slivers where its lip's arcs meet; live 84 faces): the chain's rounds built exact instead.
  // (Only where fillet_by_tools could build the rounds: lines and arcs, or edges between two cylinders (a mitre's
  // ball); each new face's area took 77 ms of c2-hunting-knife's fillets on its free-form edges.)
  ShapeAncMap ef;
  const auto tools_take = [&] {
    TopExp::MapShapesAndUniqueAncestors(in, TopAbs_EDGE, TopAbs_FACE, ef);
    return std::all_of(es.begin(), es.end(), [&ef](const TopoDS_Edge& e) {
      const GeomAbs_CurveType t = BRepAdaptor_Curve(e).GetType();
      if (t == GeomAbs_Line || t == GeomAbs_Circle)
        return true;
      const ShapeList* fs = ef.Seek(e);
      if (fs == nullptr || fs->Extent() != 2)
        return true;
      for (ShapeList::Iterator it(*fs); it.More(); it.Next())
        if (BRepAdaptor_Surface(TopoDS::Face(it.Value()), false).GetType() != GeomAbs_Cylinder)
          return false;
      return true;
    });
  };
  const bool as_tools = checked && !legacy_blend_finish() && tools_take();
  // The same rounds where OCCT and its first retry (`failed_twice`) build none, before its other retries (1.4 s of a
  // user's ribs' 54 edges, whose slivers then had the rounds built exact all the same).
  std::optional<std::pair<TopoDS_Shape, HHist>> exact;
  bool exact_tried = false;
  const auto retries_hopeless = [&](bool failed_twice) {
    if (overflows_once())
      return true;
    if (failed_twice && as_tools && !exact_tried)
    {
      const KernelTimer timer("blend.exact_first");
      exact_tried = true;
      if (chains_end_square(ef, in, es))
        exact = fillet_by_tools(in, es, rs, 4);
      if (exact && !lost_faces_fit(in, ef, es, rs, *exact))
        exact.reset();
    }
    return exact.has_value();
  };
  const MakeBuild make = [&](const Scaled& sc) { return fillet_build(sc, es, rs); };
  try
  {
    OpOut out = scaled_blend(in, checked, rmax, "fillet", make, checked && short_step_beside(in, es, rmax), retries_hopeless);
    if (as_tools && blend_slivers(in, out.shape->shape, rmax))
    {
      const KernelTimer timer("blend.slivers.by_tools");
      if (std::optional<std::pair<TopoDS_Shape, HHist>> by = fillet_by_tools(in, es, rs, 1))
      {
        tighten_new_tolerances(in, by->first, accurate(in));
        return make_result({in}, by->first, by->second.get());
      }
    }
    return out;
  }
  catch (const std::runtime_error&)
  {
    if (!checked)
      throw;
    if (exact)
    {
      tighten_new_tolerances(in, exact->first, accurate(in));
      return make_result({in}, exact->first, exact->second.get());
    }
    const bool spent = t_fillet_spent;
    // Blends overflowing an unfilleted edge: no fallback ever made such a fillet (none of 43 across the corpus; the
    // impeller's flange spent 1.6 s in them), so it fails at once.
    const bool overflows = overflows_once();
    std::optional<std::pair<TopoDS_Shape, HHist>> past;
    // (Its body checked like the round's own: a hole's rim split in two let the wrong one through.)
    const auto sound = [&](std::optional<std::pair<TopoDS_Shape, HHist>> x) {
      if (x && !valid_finished(Scaled(in, 1.0), x->first) && valid_shape(in))
      {
        note_invalid_blend("fillet", "by a fallback");
        x.reset();
      }
      return x;
    };
    if (!overflows)
    {
      const KernelTimer timer("blend.fallback.split_closed");
      past = sound(fillet_split_closed(in, es, rs, rmax));
    }
    if (!past && !overflows)
    {
      const KernelTimer timer("blend.fallback.over_smaller");
      past = sound(fillet_over_smaller_blends(in, es, rs));
    }
    if (!past && !overflows)
    {
      const KernelTimer timer("blend.fallback.past_end_faces");
      past = sound(fillet_past_end_faces(in, es, rs));
    }
    if (!past && !overflows)
    {
      const KernelTimer timer("blend.fallback.by_groups");
      past = sound(fillet_by_groups(in, es, rs));
    }
    if (!past && !overflows)
    {
      const KernelTimer timer("blend.fallback.as_cut");
      past = sound(fillet_as_cut(in, es, rs, false));
    }
    if (!past && !overflows)
    {
      const KernelTimer timer("blend.fallback.chains");
      past = sound(fillet_by_tools(in, es, rs, 3));
    }
    if (!past && !overflows)
    {
      const KernelTimer timer("blend.fallback.seam_moved");
      past = sound(fillet_seam_moved(in, es, rs, rmax));
    }
    if (!past && t_overflow_deferred)
      t_overflow_pending = overflows;
    else if (!past && overflows)
      fail_op("fillet failed: unfilleted edge overlapped by fillet");
    // (Last: what a fallback builds stays as it is.)
    if (!past && !overflows && !spent && working_scale() != 1.0)
      if (const auto b = tight_blend_at(other_scale(), in, rmax, "fillet", make, retries_hopeless))
        return make_result({in}, b->first, b->second.get());
    if (!past)
      throw;
    // A fallback's blends finish as the others do: approximated faces made analytic, then a full round's two faces
    // (one radius on one axis) one face (cf-spur-gear's FULL root fillet, OCCT failing on the exact full round).
    if (!legacy_blend_finish())
    {
      analytic_blend_faces(in, past->first, past->second);
      merge_full_rounds(in, past->first, past->second);
      true_ball_over_rims(in, past->first, past->second);
      rim_seams_off_joints(in, past->first, past->second);
    }
    tighten_new_tolerances(in, past->first, accurate(in));
    return make_result({in}, past->first, past->second.get());
  }
}

// Whether noshape's own blend makes this fillet (nothing kept: a caller deciding how to split it).
bool fillet_rust_accepts(const OcShape& s, const OcShapeList& edges, rust::Slice<const double> radii)
{
  if (s.shape.IsNull() || edges.items.empty() || (radii.size() != 1 && radii.size() != edges.items.size()))
    return false;
  try
  {
    std::vector<TopoDS_Edge>            es;
    std::vector<std::array<double, 3>> sp;
    for (size_t i = 0; i < edges.items.size(); ++i)
    {
      if (edges.items[i].IsNull() || edges.items[i].ShapeType() != TopAbs_EDGE)
        return false;
      es.push_back(TopoDS::Edge(edges.items[i]));
      const double r = radii.size() == 1 ? radii[0] : radii[i];
      sp.push_back({0, r, r});
    }
    TopoDS_Shape r;
    HHist        h;
    return rust_blend(s, es, sp, {}, r, h);
  }
  catch (const Standard_Failure&)
  {
    return false;
  }
}

// The circles re-seated for a blend (`before`'s i-th as `after`'s) put back on their own frames in its result `out`, found
// by geometry (the result is a new shape): OCCT's later offsets are slower on them (bop-pairs-gpf-5267's Shell 3 failed
// in 5.5 s, 3.7 s without). One edge for one, so the history stands.
static void restore_circles(OpOut& out, const ShapeIMap& before, const std::vector<TopoDS_Shape>& after)
{
  if (!out.shape || out.shape->shape.IsNull())
    return;
  struct Seat
  {
    gp_Ax2 ax;
    double r, a;
  };
  std::vector<Seat> seats;
  for (int i = 1; i <= before.Extent() && i <= static_cast<int>(after.size()); ++i)
  {
    if (after[i - 1].IsSame(before(i)))
      continue;
    double                        f, l, f0, l0;
    const occ::handle<Geom_Curve> c  = BRep_Tool::Curve(TopoDS::Edge(after[i - 1]), f, l);
    const occ::handle<Geom_Curve> c0 = BRep_Tool::Curve(TopoDS::Edge(before(i)), f0, l0);
    if (const auto circ = occ::down_cast<Geom_Circle>(c); !circ.IsNull() && !c0.IsNull())
      seats.push_back({circ->Position(), circ->Radius(), f0});
  }
  if (seats.empty())
    return;
  ShapeAncMap faces_of;
  TopExp::MapShapesAndAncestors(out.shape->shape, TopAbs_EDGE, TopAbs_FACE, faces_of);
  occ::handle<BRepTools_ReShape> rs  = new BRepTools_ReShape;
  bool                           any = false;
  for (int k = 1; k <= faces_of.Extent(); ++k)
  {
    const TopoDS_Edge e = TopoDS::Edge(faces_of.FindKey(k).Oriented(TopAbs_FORWARD));
    double            wf, wl;
    const auto        world = occ::down_cast<Geom_Circle>(BRep_Tool::Curve(e, wf, wl));
    if (world.IsNull() || std::abs(wf) > 1e-12 || std::abs(wl - 2 * M_PI) > 1e-9 || BRep_Tool::Degenerated(e))
      continue;
    const gp_Ax2 wa  = world->Position();
    const double tol = BRep_Tool::Tolerance(e);
    const Seat*  seat = nullptr;
    for (const Seat& s : seats)
      if (std::abs(s.r - world->Radius()) < tol * 1e-3 && s.ax.Location().Distance(wa.Location()) < tol * 1e-3
          && s.ax.Direction().Dot(wa.Direction()) > 1 - 1e-12 && s.ax.XDirection().Dot(wa.XDirection()) > 1 - 1e-12)
        seat = &s;
    if (!seat)
      continue;
    const TopLoc_Location el = e.Location();
    const TopoDS_Edge     e0 = TopoDS::Edge(e.Located(TopLoc_Location()));
    TopoDS_Vertex         v0, v1;
    TopExp::Vertices(e0, v0, v1);
    TopLoc_Location               loc;
    double                        f, l;
    const auto                    circ = occ::down_cast<Geom_Circle>(BRep_Tool::Curve(e0, loc, f, l));
    if (circ.IsNull() || v0.IsNull() || !v0.IsSame(v1))
      continue;
    gp_Ax2 ax = circ->Position();
    ax.Rotate(ax.Axis(), -seat->a);
    BRep_Builder bb;
    TopoDS_Edge  ne;
    bb.MakeEdge(ne, new Geom_Circle(ax, circ->Radius()), loc, tol);
    bool ok = true;
    for (ShapeList::Iterator it(faces_of.FindFromKey(e)); ok && it.More(); it.Next())
    {
      const TopoDS_Face&              face = TopoDS::Face(it.Value());
      TopLoc_Location                 sl;
      const occ::handle<Geom_Surface> surface = BRep_Tool::Surface(face, sl);
      double                          pf, pl;
      const occ::handle<Geom2d_Curve> p = BRep_Tool::IsClosed(e, face) ? nullptr : BRep_Tool::CurveOnSurface(e, face, pf, pl);
      const occ::handle<Geom2d_Curve> q = p.IsNull() || std::abs(pf) > 1e-9 ? nullptr : shift_pcurve(p, -seat->a);
      ok = !q.IsNull();
      if (ok)
        bb.UpdateEdge(ne, q, surface, sl.Predivided(el), tol);
    }
    if (!ok)
      continue;
    bb.Range(ne, seat->a, seat->a + 2 * M_PI);
    bb.Add(ne, v0.Oriented(TopAbs_FORWARD));
    bb.Add(ne, v0.Oriented(TopAbs_REVERSED));
    bb.SameRange(ne, true);
    bb.SameParameter(ne, true);
    ne.Closed(true);
    rs->Replace(e, ne.Located(el));
    any = true;
  }
  if (any)
    out.shape = wrap(rs->Apply(out.shape->shape));
}

// `run` on `s` and `edges` with all the shape's closed circles re-seated, not only the blended ones (reseat_closed_circles;
// the history's indices are the input's): the circles next to f197's Fillet 1 left off their frame changed its result.
template <class F>
static OpOut with_reseated_circles(const OcShape& s, const OcShapeList& edges, F run)
{
  std::vector<TopoDS_Shape> es = edges.items;
  ShapeIMap                 all;
  TopExp::MapShapes(s.shape, TopAbs_EDGE, all);
  for (int i = 1; i <= all.Extent(); ++i)
    es.push_back(all(i));
  const TopoDS_Shape re = reseat_closed_circles(s.shape, es);
  if (re.IsEqual(s.shape))
    return run(s, edges);
  const std::vector<TopoDS_Shape> reseated(es.begin() + edges.items.size(), es.end());
  es.resize(edges.items.size());
  const OcShape s2(re);
  OcShapeList   e2;
  e2.items = es;
  e2.sources.assign(es.size(), nullptr);
  OpOut out = run(s2, e2);
  restore_circles(out, all, reseated);
  return out;
}

// (as with_reseated_circles') `faces` too, each the re-seated shape's face at its index.
template <class F>
static OpOut with_reseated_circles(const OcShape& s, const OcShapeList& edges, const OcShapeList& faces, F run)
{
  return with_reseated_circles(s, edges, [&](const OcShape& sa, const OcShapeList& ea) {
    if (sa.shape.IsEqual(s.shape))
      return run(sa, ea, faces);
    ShapeIMap before, after;
    TopExp::MapShapes(s.shape, TopAbs_FACE, before);
    TopExp::MapShapes(sa.shape, TopAbs_FACE, after);
    OcShapeList fa;
    for (const TopoDS_Shape& f : faces.items)
    {
      const int i = before.FindIndex(f);
      fa.items.push_back(i > 0 && i <= after.Extent() ? after(i).Oriented(f.Orientation()) : f);
    }
    fa.sources.assign(fa.items.size(), nullptr);
    return run(sa, ea, fa);
  });
}

// `s` with its B-spline edges between planes and cylinders that are circles (within 1e-9 of a metre: a Shell's
// degree-elevated rational quarter circles) rebuilt exact (edge_on_curve), each in its place so the history's indices
// stay the input's; `edges` (the input's) the same way. Null when there are none or the shape doesn't stay valid.
static TopoDS_Shape with_exact_arcs(const TopoDS_Shape& s, const OcShapeList& edges, OcShapeList& exact_edges)
{
  ShapeAncMap ef;
  TopExp::MapShapesAndAncestors(s, TopAbs_EDGE, TopAbs_FACE, ef);
  occ::handle<BRepTools_ReShape> rs  = new BRepTools_ReShape();
  bool                           any = false;
  for (int i = 1; i <= ef.Extent(); ++i)
  {
    const TopoDS_Edge e = TopoDS::Edge(ef.FindKey(i).Oriented(TopAbs_FORWARD));
    if (BRep_Tool::Degenerated(e) || ef(i).Extent() != 2 || BRepAdaptor_Curve(e).GetType() != GeomAbs_BSplineCurve)
      continue;
    bool elementary = true;
    for (const TopoDS_Shape& f : ef(i))
    {
      const GeomAbs_SurfaceType t = BRepAdaptor_Surface(TopoDS::Face(f), false).GetType();
      elementary = elementary && (t == GeomAbs_Plane || t == GeomAbs_Cylinder);
    }
    if (!elementary)
      continue;
    double                  f = 0, l = 0;
    TopLoc_Location         loc;
    occ::handle<Geom_Curve> c = BRep_Tool::Curve(e, loc, f, l);
    if (c.IsNull())
      continue;
    if (!loc.IsIdentity())
      c = occ::down_cast<Geom_Curve>(c->Transformed(loc.Transformation()));
    GeomConvert_CurveToAnaCurve conv(c);
    occ::handle<Geom_Curve>     ana;
    double                      nf = 0, nl = 0;
    const double                tol = 1e-9;
    if (!conv.ConvertToAnalytical(tol, ana, f, l, nf, nl) || ana.IsNull() || conv.Gap() > tol || !ana->IsKind(STANDARD_TYPE(Geom_Circle)))
      continue;
    any = edge_on_curve(e, ana, ef(i), rs, tol) || any;
  }
  if (!any)
    return {};
  const TopoDS_Shape out = rs->Apply(s);
  if (out.IsNull() || !BRepCheck_Analyzer(out).IsValid())
    return {};
  ShapeIMap before, after;
  TopExp::MapShapes(s, TopAbs_EDGE, before);
  TopExp::MapShapes(out, TopAbs_EDGE, after);
  if (before.Extent() != after.Extent())
    return {};
  exact_edges.items.clear();
  for (const TopoDS_Shape& e : edges.items)
  {
    const int i = before.FindIndex(e);
    exact_edges.items.push_back(i > 0 ? after(i).Oriented(e.Orientation()) : e);
  }
  exact_edges.sources.assign(exact_edges.items.size(), nullptr);
  return out;
}

OpOut op_fillet(const OcShape& s, const OcShapeList& edges, rust::Slice<const double> radii,
                bool checked)
{
  OpOut out;
  if (t_overflow_deferred)
    t_overflow_pending = false;
  // Each face's tangency sample count made once for the whole fillet, not on every Add's extremity check (patch 0029's
  // scope; robot-relations a4e419's Fillet 1 spent a third of its time remaking it). Out here: the budget's jump skips
  // destructors.
  const ChFi3d::SamplesScope samples;
  int  r   = 0;
  auto run = [&](const OcShape& in, const OcShapeList& in_edges) {
    return with_reseated_circles(in, in_edges, [&](const OcShape& sa, const OcShapeList& ea) {
      OpOut o;
      r = run_budgeted(blend_budget_seconds(), [&] { o = op_fillet_unbudgeted(sa, ea, radii, checked); });
      return o;
    });
  };
  // On the part's approximated arcs made exact first, as live's are (tickets/cli-fillet-hang's Fillet 2: along a
  // Shell's rational quarter circles the blend came out invalid, 18 mm edges, where on exact ones it is valid, live's
  // 14 faces); on the part as it is when that fails.
  OcShapeList exact_edges;
  if (const TopoDS_Shape exact = checked ? with_exact_arcs(s.shape, edges, exact_edges) : TopoDS_Shape(); !exact.IsNull())
  {
    try
    {
      out = run(OcShape(exact), exact_edges);
      if (r == 0)
        return out;
    }
    catch (const std::runtime_error& e)
    {
      if (std::strncmp(e.what(), "failed: ", 8) != 0)
        throw;
    }
    if (r == 2)
      fail_op("cancelled");
    r = 0;
  }
  out = run(s, edges);
  if (r == 1)
    fail_op("fillet took too long");
  if (r == 2)
    fail_op("cancelled");
  return out;
}

static OpOut op_fillet_variable_unbudgeted(const OcShape& s, const OcShape& edge, rust::Slice<const double> params,
                         rust::Slice<const double> radii, bool checked)
{
  require_non_null(s.shape, "shape");
  if (params.size() != radii.size() || params.size() < 2)
    fail_invalid("variable fillet needs >= 2 (parameter, radius) pairs");
  double rmax = 0;
  for (size_t i = 0; i < params.size(); ++i)
  {
    if (!(radii[i] > 1e-9))
      fail_invalid("fillet radius must be positive");
    if (params[i] < 0 || params[i] > 1)
      fail_invalid("variable fillet parameters must be in [0, 1]");
    if (i > 0 && !(params[i] > params[i - 1]))
      fail_invalid("variable fillet parameters must be increasing");
    rmax = std::max(rmax, radii[i]);
  }
  // (OCCT's blend on a copy, as op_fillet's.)
  BRepBuilderAPI_Copy copy(s.shape, true, false);
  const TopoDS_Shape  in = copy.Shape();
  // (The copy's edges are new: intentional splits stay marked, as through a Boolean's copies.)
  carry_kept_marks(s.shape, [&](const TopoDS_Shape& x) { return std::vector<TopoDS_Shape>{copy.ModifiedShape(x)}; });
  const TopoDS_Edge   e  = TopoDS::Edge(copy.ModifiedShape(first_adjacent_face_edge_check(s.shape, edge.shape, "fillet edge")));
  std::vector<double> ps(params.begin(), params.end()), rs(radii.begin(), radii.end());
  return scaled_blend(in, checked, rmax, "variable fillet", [&](const Scaled& sc) -> BlendBuild {
    return [&sc, &ps, &rs, e](double scale, TopoDS_Shape& out, HHist& h) {
      NCollection_Array1<gp_Pnt2d> ur(1, (int)ps.size());
      for (size_t i = 0; i < ps.size(); ++i)
        ur((int)i + 1) = gp_Pnt2d(ps[i], rs[i] * scale * sc.factor);
      BRepFilletAPI_MakeFillet mk(sc.shape);
      mk.Add(ur, TopoDS::Edge(sc.image(e)));
      if (!build_fillet_bounded(mk))
        return false;
      out = mk.Shape();
      h   = history_of({sc.shape}, mk);
      return true;
    };
  });
}

OpOut op_fillet_variable(const OcShape& s, const OcShape& edge, rust::Slice<const double> params,
                         rust::Slice<const double> radii, bool checked)
{
  OpOut out;
  OcShapeList one;
  one.items   = {edge.shape};
  one.sources = {&edge};
  int r = 0;
  out   = with_reseated_circles(s, one, [&](const OcShape& sa, const OcShapeList& ea) {
    OpOut         o;
    const OcShape e(ea.items[0]);
    r = run_budgeted(blend_budget_seconds(), [&] { o = op_fillet_variable_unbudgeted(sa, e, params, radii, checked); });
    return o;
  });
  if (r == 1)
    fail_op("fillet variable took too long");
  if (r == 2)
    fail_op("cancelled");
  return out;
}

// A variable fillet of several edges in one build, each with its own law (parameters from the edge's curve's first to
// last, in [0, 1]): each set on its edge of OCCT's contour, turned round where the contour runs the edge backwards. The
// edges of a tangent chain are one contour (OCCT runs a fillet on along tangent edges): edge by edge, the later ones
// were gone and the first's law the whole fillet's (c2-hunting-knife's Fillet 7).
static OpOut op_fillet_variable_edges_seated(const OcShape& s, const OcShapeList& edges_in, rust::Slice<const uint32_t> counts,
                                            rust::Slice<const double> params, rust::Slice<const double> radii, bool checked);

OpOut op_fillet_variable_edges(const OcShape& s, const OcShapeList& edges_in, rust::Slice<const uint32_t> counts,
                               rust::Slice<const double> params, rust::Slice<const double> radii, bool checked)
{
  return with_reseated_circles(s, edges_in, [&](const OcShape& sa, const OcShapeList& ea) {
    return op_fillet_variable_edges_seated(sa, ea, counts, params, radii, checked);
  });
}

static OpOut op_fillet_variable_edges_seated(const OcShape& s, const OcShapeList& edges_in, rust::Slice<const uint32_t> counts,
                                            rust::Slice<const double> params, rust::Slice<const double> radii, bool checked)
{
  require_non_null(s.shape, "shape");
  const std::vector<TopoDS_Shape> edges = to_vec(edges_in);
  if (edges.empty() || counts.size() != edges.size() || params.size() != radii.size())
    fail_invalid("one law per edge");
  if (std::getenv("NOSHAPE_DUMP_OPS"))
  {
    std::ostringstream p;
    p.precision(17);
    p << "fillet-variable checked " << checked << " counts";
    for (uint32_t n : counts)
      p << " " << n;
    p << " params";
    for (double x : params)
      p << " " << x;
    p << " radii";
    for (double x : radii)
      p << " " << x;
    dump_op("fillet-variable", s.shape, edges, p.str());
  }
  std::vector<std::vector<std::pair<double, double>>> laws;
  size_t at = 0;
  double rmax = 0;
  for (const uint32_t n : counts)
  {
    if (n < 2 || at + n > params.size())
      fail_invalid("variable fillet needs >= 2 (parameter, radius) pairs an edge");
    std::vector<std::pair<double, double>> law;
    for (size_t i = at; i < at + n; ++i)
    {
      if (!(radii[i] > 1e-9))
        fail_invalid("fillet radius must be positive");
      law.emplace_back(params[i], radii[i]);
      rmax = std::max(rmax, radii[i]);
    }
    laws.push_back(law);
    at += n;
  }
  BRepBuilderAPI_Copy copy(s.shape, true, false);
  const TopoDS_Shape  in = copy.Shape();
  carry_kept_marks(s.shape, [&](const TopoDS_Shape& x) { return std::vector<TopoDS_Shape>{copy.ModifiedShape(x)}; });
  std::vector<TopoDS_Edge> es;
  for (const TopoDS_Shape& e : edges)
    es.push_back(TopoDS::Edge(copy.ModifiedShape(first_adjacent_face_edge_check(s.shape, e, "fillet edge"))));
  OpOut     out;
  const int r = run_budgeted(blend_budget_seconds(), [&] {
    out = scaled_blend(in, checked, rmax, "variable fillet", [&](const Scaled& sc) -> BlendBuild {
      return [&sc, &es, &laws](double scale, TopoDS_Shape& res, HHist& h) {
        BRepFilletAPI_MakeFillet mk(sc.shape);
        for (size_t i = 0; i < es.size(); ++i)
        {
          const TopoDS_Edge e = TopoDS::Edge(sc.image(es[i]));
          if (mk.Contour(e) == 0)
            mk.Add(e);
          const int ic = mk.Contour(e);
          int       j  = 0;
          for (int k = 1; ic > 0 && k <= mk.NbEdges(ic); ++k)
            if (mk.Edge(ic, k).IsSame(e))
              j = k;
          if (ic == 0 || j == 0)
            return false;
          const bool                   back = mk.Edge(ic, j).Orientation() == TopAbs_REVERSED;
          const auto&                  law  = laws[i];
          const int                    n    = (int)law.size();
          NCollection_Array1<gp_Pnt2d> ur(1, n);
          for (int k = 0; k < n; ++k)
          {
            const auto& [u, rr] = law[(size_t)(back ? n - 1 - k : k)];
            ur(k + 1)           = gp_Pnt2d(back ? 1.0 - u : u, rr * scale * sc.factor);
          }
          mk.SetRadius(ur, ic, j);
        }
        if (!build_fillet_bounded(mk))
          return false;
        res = mk.Shape();
        h   = history_of({sc.shape}, mk);
        // The corners a varying round runs over (a box's top with smaller upright rounds): OCCT's patch sags there.
        HHist corners;
        res = exact_vertex_blends(res, corners, true);
        if (!corners.IsNull())
          h = compose(sc.shape, h, corners);
        return true;
      };
    });
  });
  if (r == 1)
    fail_op("fillet variable took too long");
  if (r == 2)
    fail_op("cancelled");
  return out;
}


namespace {

// A rational quadratic arc: poles and weights.
struct Arc3
{
  gp_Pnt p[3];
  double w[3];
};

// The section of a fillet cylinder by the plane through A and P (both on it)
// that contains `t`, from A to P: an ellipse arc, exact as a rational
// quadratic (the circle arc's poles moved along the axis onto the plane).
std::optional<Arc3> fillet_section(const gp_Cylinder& cyl, const gp_Pnt& A, const gp_Pnt& P, const gp_Dir& t)
{
  const gp_Ax1 ax = cyl.Axis();
  const double R  = cyl.Radius();
  const gp_Vec at(ax.Direction());
  auto         on_axis = [&](const gp_Pnt& x) { return ax.Location().Translated(at * gp_Vec(ax.Location(), x).Dot(at)); };
  const gp_Pnt OA = on_axis(A);
  gp_Vec       ea(OA, A), eb(on_axis(P), P);
  if (std::abs(ea.Magnitude() - R) > 1e-6 * R || std::abs(eb.Magnitude() - R) > 1e-6 * R)
    return std::nullopt;
  ea.Normalize();
  eb.Normalize();
  const double th = ea.Angle(eb);
  if (th < 1e-3 || th > M_PI - 1e-3)
    return std::nullopt;
  const gp_Vec ep = (eb - ea * eb.Dot(ea)).Normalized();
  gp_Vec       n  = gp_Vec(A, P).Crossed(gp_Vec(t));
  if (n.Magnitude() < 1e-12 * R)
    return std::nullopt;
  n.Normalize();
  const double nt = n.Dot(at);
  if (std::abs(nt) < 1e-9)
    return std::nullopt;
  const double ab[3][2] = {{1, 0}, {1, std::tan(th / 2)}, {std::cos(th), std::sin(th)}};
  Arc3         r;
  for (int i = 0; i < 3; ++i)
  {
    const gp_Pnt q = OA.Translated(ea * (R * ab[i][0]) + ep * (R * ab[i][1]));
    r.p[i]         = q.Translated(at * (n.Dot(gp_Vec(q, A)) / nt));
    r.w[i]         = i == 1 ? std::cos(th / 2) : 1.0;
  }
  if (r.p[2].Distance(P) > 1e-6 * R)
    return std::nullopt;
  return r;
}

occ::handle<Geom_BSplineCurve> arc_curve(const Arc3& a)
{
  NCollection_Array1<gp_Pnt> p(1, 3);
  NCollection_Array1<double> w(1, 3), k(1, 2);
  NCollection_Array1<int>    m(1, 2);
  for (int i = 0; i < 3; ++i)
  {
    p(i + 1) = a.p[i];
    w(i + 1) = a.w[i];
  }
  k(1) = 0;
  k(2) = 1;
  m(1) = m(2) = 3;
  return new Geom_BSplineCurve(p, w, k, m, 2);
}

TopoDS_Face polygon_face(const std::vector<gp_Pnt>& pts)
{
  BRepBuilderAPI_MakePolygon mp;
  for (const gp_Pnt& p : pts)
    mp.Add(p);
  mp.Close();
  return BRepBuilderAPI_MakeFace(mp.Wire(), true).Face();
}

// Outward normal of a planar face.
gp_Dir face_normal(const TopoDS_Face& f)
{
  BRepAdaptor_Surface a(f, false);
  gp_Dir              n = a.Plane().Axis().Direction();
  // A left-handed frame's surface normal is minus its axis.
  if (!a.Plane().Position().Direct())
    n.Reverse();
  return f.Orientation() == TopAbs_REVERSED ? n.Reversed() : n;
}

// Equal-distance chamfers of straight edges between two planes that end, at
// one vertex, where two fillets on those planes meet (live G46 / G49: a box
// with R3 fillets on two top edges, the vertical edge between them
// chamfered). Parasolid runs the chamfer face up to the fillets' tangent
// lines and closes the corner with a blend patch: ruled between the
// fillets' sections by the planes through the chamfer's top corners and the
// point where the fillets meet (on the top face), along the chamfered edge's
// direction; rulings join equal angles on the two fillets. Built here as the
// part minus a tool bounded by the chamfer plane, those section planes and
// the patch. Onshape's patch is a cubic approximation of that surface
// (faces, edges and areas match to 0.007 mm²; volume 44790.075 against
// 44789.973 read from Onshape's own Parasolid file). Null when it doesn't apply.
std::optional<std::pair<TopoDS_Shape, HHist>> chamfer_into_fillet_corners(const TopoDS_Shape& input, const std::vector<TopoDS_Edge>& es, double d)
{
  ShapeAncMap e2f, v2f, v2e;
  TopExp::MapShapesAndAncestors(input, TopAbs_EDGE, TopAbs_FACE, e2f);
  TopExp::MapShapesAndAncestors(input, TopAbs_VERTEX, TopAbs_FACE, v2f);
  TopExp::MapShapesAndAncestors(input, TopAbs_VERTEX, TopAbs_EDGE, v2e);
  auto faces_of = [](const ShapeAncMap& m, const TopoDS_Shape& x) {
    std::vector<TopoDS_Face> out;
    if (const ShapeList* l = m.Seek(x))
      for (ShapeList::Iterator it(*l); it.More(); it.Next())
      {
        bool seen = false;
        for (const TopoDS_Face& f : out)
          seen = seen || f.IsSame(it.Value());
        if (!seen)
          out.push_back(TopoDS::Face(it.Value()));
      }
    return out;
  };
  auto is_plane = [](const TopoDS_Face& f) { return BRepAdaptor_Surface(f, false).GetType() == GeomAbs_Plane; };
  // The edge at `v` between faces a and b, if any.
  auto edge_between = [&](const TopoDS_Shape& v, const TopoDS_Face& a, const TopoDS_Face& b) -> TopoDS_Edge {
    if (const ShapeList* l = v2e.Seek(v))
      for (ShapeList::Iterator it(*l); it.More(); it.Next())
      {
        const auto fs = faces_of(e2f, it.Value());
        bool       ha = false, hb = false;
        for (const TopoDS_Face& f : fs)
        {
          ha = ha || f.IsSame(a);
          hb = hb || f.IsSame(b);
        }
        if (ha && hb && fs.size() == 2)
          return TopoDS::Edge(it.Value());
      }
    return TopoDS_Edge();
  };
  ShapeList                tools;
  std::vector<TopoDS_Face> chamfer_faces, patches;
  // Per straight edge: the edge and the fillets' mitre edge at its corner
  // (tangent to it there, so tangent propagation selects it too; the patch
  // is the chamfer running on along it).
  std::vector<std::pair<TopoDS_Edge, TopoDS_Edge>> made;
  for (const TopoDS_Edge& e : es)
  {
    BRepAdaptor_Curve c(e);
    if (c.GetType() != GeomAbs_Line)
      continue;
    const auto ef = faces_of(e2f, e);
    if (ef.size() != 2 || !is_plane(ef[0]) || !is_plane(ef[1]))
      return std::nullopt;
    TopoDS_Vertex va, vb;
    TopExp::Vertices(e, va, vb);
    // Which end is the fillets' corner: faces F1, F2 and two cylinders.
    struct Corner
    {
      TopoDS_Vertex v;
      gp_Cylinder   cyl[2];
      gp_Pnt        P;
      TopoDS_Edge   mitre;
    };
    std::optional<Corner> corner;
    TopoDS_Vertex         base;
    for (const TopoDS_Vertex& v : {va, vb})
    {
      const auto vf = faces_of(v2f, v);
      std::vector<TopoDS_Face> others;
      for (const TopoDS_Face& f : vf)
        if (!f.IsSame(ef[0]) && !f.IsSame(ef[1]))
          others.push_back(f);
      if (others.size() == 1 && is_plane(others[0]))
      {
        if (!base.IsNull())
          return std::nullopt;
        base = v;
        continue;
      }
      if (others.size() != 2 || corner)
        return std::nullopt;
      Corner k;
      k.v = v;
      for (int i = 0; i < 2; ++i)
      {
        // The cylinder next to F_i along an edge through v.
        int found = -1;
        for (int j = 0; j < 2; ++j)
        {
          BRepAdaptor_Surface a(others[(size_t)j], false);
          if (a.GetType() == GeomAbs_Cylinder && !edge_between(v, ef[(size_t)i], others[(size_t)j]).IsNull())
          {
            found      = j;
            k.cyl[i]   = a.Cylinder();
          }
        }
        if (found < 0)
          return std::nullopt;
      }
      const TopoDS_Edge m = edge_between(v, others[0], others[1]);
      if (m.IsNull())
        return std::nullopt;
      TopoDS_Vertex m0, m1;
      TopExp::Vertices(m, m0, m1);
      k.P     = BRep_Tool::Pnt(m0.IsSame(v) ? m1 : m0);
      k.mitre = m;
      corner  = k;
    }
    if (!corner || base.IsNull())
      return std::nullopt;
    const gp_Pnt V0 = BRep_Tool::Pnt(base), V1 = BRep_Tool::Pnt(corner->v);
    const double L  = V0.Distance(V1);
    if (L < 1e-9)
      return std::nullopt;
    const gp_Dir t(gp_Vec(V0, V1));
    // In-face directions away from the edge.
    gp_Vec w[2];
    for (int i = 0; i < 2; ++i)
    {
      w[i] = gp_Vec(t).Crossed(gp_Vec(face_normal(ef[(size_t)i])));
      const gp_Pnt mid = V0.Translated(gp_Vec(t) * (L / 2) + w[i] * (d * 1e-3));
      BRepClass_FaceClassifier fc(ef[(size_t)i], mid, Precision::Confusion());
      if (fc.State() != TopAbs_IN)
        w[i].Reverse();
    }
    const gp_Pnt A[2] = {V1.Translated(w[0] * d), V1.Translated(w[1] * d)};
    // The chamfer's top corners on the fillets' tangent lines.
    for (int i = 0; i < 2; ++i)
      if (std::abs(gp_Lin(corner->cyl[i].Axis()).Distance(A[i]) - corner->cyl[i].Radius()) > 1e-6 * corner->cyl[i].Radius())
        return std::nullopt;
    std::optional<Arc3> sec[2];
    for (int i = 0; i < 2; ++i)
      if (!(sec[i] = fillet_section(corner->cyl[i], A[i], corner->P, t)))
        return std::nullopt;
    // Wider than a fillet: Onshape's "Distance of chamfer on face too large."
    if (d >= std::min(corner->cyl[0].Radius(), corner->cyl[1].Radius()) * (1 - 1e-9))
      return std::nullopt;
    const double R  = std::max(corner->cyl[0].Radius(), corner->cyl[1].Radius());
    const double mg = 2 * (d + R);
    auto         h  = [&](const gp_Pnt& x) { return gp_Vec(V0, x).Dot(gp_Vec(t)); };
    auto         at = [&](const gp_Pnt& x, double z) { return x.Translated(gp_Vec(t) * (z - h(x))); };
    const double lo = -mg, hi = h(corner->P) + mg;
    gp_Vec       along(A[0], A[1]);
    along.Normalize();
    const gp_Pnt Q1 = A[0].Translated(along * -mg), Q2 = A[1].Translated(along * mg);
    const gp_Pnt K  = V0.Translated((w[0] + w[1]).Normalized() * -mg);
    const gp_Pnt P  = corner->P;
    std::vector<TopoDS_Shape> faces;
    const TopoDS_Face cf = polygon_face({at(Q1, lo), at(Q2, lo), at(Q2, hi), at(A[1], hi), A[1], A[0], at(A[0], hi), at(Q1, hi)});
    faces.push_back(cf);
    faces.push_back(polygon_face({at(Q1, lo), at(K, lo), at(K, hi), at(Q1, hi)}));
    faces.push_back(polygon_face({at(K, lo), at(Q2, lo), at(Q2, hi), at(K, hi)}));
    faces.push_back(polygon_face({at(Q1, lo), at(Q2, lo), at(K, lo)}));
    faces.push_back(polygon_face({at(Q1, hi), at(K, hi), at(Q2, hi), at(A[1], hi), at(P, hi), at(A[0], hi)}));
    occ::handle<Geom_BSplineCurve> cv[2];
    for (int i = 0; i < 2; ++i)
    {
      cv[i] = arc_curve(*sec[i]);
      BRepBuilderAPI_MakeWire mw;
      mw.Add(BRepBuilderAPI_MakeEdge(cv[i]).Edge());
      mw.Add(BRepBuilderAPI_MakeEdge(P, at(P, hi)).Edge());
      mw.Add(BRepBuilderAPI_MakeEdge(at(P, hi), at(A[i], hi)).Edge());
      mw.Add(BRepBuilderAPI_MakeEdge(at(A[i], hi), A[i]).Edge());
      if (!mw.IsDone())
        return std::nullopt;
      BRepBuilderAPI_MakeFace mf(mw.Wire(), true);
      if (!mf.IsDone())
        return std::nullopt;
      faces.push_back(mf.Face());
    }
    // The patch: rows the two sections (u), quadratic along them (v).
    NCollection_Array2<gp_Pnt> sp(1, 2, 1, 3);
    NCollection_Array2<double> sw(1, 2, 1, 3);
    for (int i = 0; i < 2; ++i)
      for (int j = 0; j < 3; ++j)
      {
        sp(i + 1, j + 1) = sec[i]->p[j];
        sw(i + 1, j + 1) = sec[i]->w[j];
      }
    NCollection_Array1<double> uk(1, 2), vk(1, 2);
    NCollection_Array1<int>    um(1, 2), vm(1, 2);
    uk(1) = vk(1) = 0;
    uk(2) = vk(2) = 1;
    um(1) = um(2) = 2;
    vm(1) = vm(2) = 3;
    occ::handle<Geom_BSplineSurface> S  = new Geom_BSplineSurface(sp, sw, uk, vk, um, vm, 1, 2);
    const TopoDS_Face                pf = BRepBuilderAPI_MakeFace(S, 0, 1, 0, 1, Precision::Confusion()).Face();
    faces.push_back(pf);
    BRepBuilderAPI_Sewing sew(10 * Precision::Confusion());
    for (const TopoDS_Shape& f : faces)
      sew.Add(f);
    sew.Perform();
    TopoDS_Shell shell;
    int          shells = 0;
    for (TopExp_Explorer x(sew.SewedShape(), TopAbs_SHELL); x.More(); x.Next(), ++shells)
      shell = TopoDS::Shell(x.Current());
    if (shells != 1 || !BRep_Tool::IsClosed(shell))
      return std::nullopt;
    ShapeFix_Solid fx(BRepBuilderAPI_MakeSolid(shell).Solid());
    fx.Perform();
    const TopoDS_Shape T = fx.Solid();
    if (!valid_shape(T))
      return std::nullopt;
    tools.Append(T);
    // The tool's chamfer and patch faces (sewing may replace them).
    chamfer_faces.push_back(TopoDS::Face(sew.Modified(cf)));
    patches.push_back(TopoDS::Face(sew.Modified(pf)));
    made.emplace_back(e, corner->mitre);
  }
  // Every selected edge is one of those straight edges or their mitres.
  if (made.empty())
    return std::nullopt;
  for (const TopoDS_Edge& e : es)
  {
    bool ours = false;
    for (const auto& [line, mitre] : made)
      ours = ours || e.IsSame(line) || e.IsSame(mitre);
    if (!ours)
      return std::nullopt;
  }
  ShapeList    args;
  TopoDS_Shape out;
  HHist        hc;
  args.Append(input);
  if (!quick_boolean(1, args, tools, false, out, hc))
    return std::nullopt;
  int solids = 0;
  for (TopExp_Explorer x(out, TopAbs_SOLID); x.More(); x.Next())
    ++solids;
  if (solids != 1 || !valid_shape(out))
    return std::nullopt;
  // The chamfer and patch faces are generated by their edge.
  HHist g = new BRepTools_History();
  for (size_t i = 0; i < made.size(); ++i)
  {
    const auto& [line, mitre] = made[i];
    bool mitre_selected = false;
    for (const TopoDS_Edge& e : es)
      mitre_selected = mitre_selected || e.IsSame(mitre);
    g->AddGenerated(line, chamfer_faces[i]);
    g->AddGenerated(mitre_selected ? mitre : line, patches[i]);
  }
  return std::make_pair(out, compose(input, g, hc));
}

} // namespace

// A chamfer wider than a face it runs over, which OCCT can't build (qa4 r5
// CHAMFER-OVERFLOW: 25 mm on a top edge of a 60 x 40 x 20 mm block; live OK,
// 30000 mm3). Onshape cuts the part by the chamfer's plane: the triangle
// between the edge and its offset lines on the two planes, along the edge,
// clipped by whatever the plane runs past. Only straight convex edges
// between two planes, each end closed by a plane square to the edge, no two
// edges sharing a vertex (as fillet_as_cut). Null when it doesn't apply.
static std::optional<std::pair<TopoDS_Shape, HHist>> chamfer_as_cut(const TopoDS_Shape& input, const std::vector<TopoDS_Edge>& es,
                                                                    const std::vector<TopoDS_Face>& fs, uint8_t mode, double d1, double d2)
{
  ShapeAncMap e2f, v2f;
  TopExp::MapShapesAndAncestors(input, TopAbs_EDGE, TopAbs_FACE, e2f);
  TopExp::MapShapesAndAncestors(input, TopAbs_VERTEX, TopAbs_FACE, v2f);
  auto outward = [](const TopoDS_Face& f, gp_Vec& n) {
    BRepAdaptor_Surface a(f, false);
    if (a.GetType() != GeomAbs_Plane)
      return false;
    gp_Dir d = a.Plane().Axis().Direction();
    if (!a.Plane().Position().Direct())
      d.Reverse();
    if (f.Orientation() == TopAbs_REVERSED)
      d.Reverse();
    n = gp_Vec(d);
    return true;
  };
  ShapeIMap used;
  ShapeList tools;
  // Per edge: two points on its chamfer plane (the offset lines).
  std::vector<std::pair<gp_Pnt, gp_Pnt>> planes;
  for (size_t i = 0; i < es.size(); ++i)
  {
    const TopoDS_Edge& E = es[i];
    BRepAdaptor_Curve  c(E);
    const ShapeList*   fl = e2f.Seek(E);
    if (c.GetType() != GeomAbs_Line || fl == nullptr || fl->Extent() != 2)
      return std::nullopt;
    TopoDS_Face f1 = TopoDS::Face(fl->First()), f2 = TopoDS::Face(fl->Last());
    // Face 1 carries the first distance (the reference face, two distances
    // or distance and angle).
    if (mode != 0 && !fs[i].IsNull() && fs[i].IsSame(f2))
      std::swap(f1, f2);
    gp_Vec n1, n2;
    if (f1.IsSame(f2) || !outward(f1, n1) || !outward(f2, n2))
      return std::nullopt;
    TopoDS_Edge in1;
    for (TopExp_Explorer x(f1, TopAbs_EDGE); x.More(); x.Next())
      if (x.Current().IsSame(E))
        in1 = TopoDS::Edge(x.Current());
    if (in1.IsNull())
      return std::nullopt;
    TopoDS_Vertex va, vb;
    TopExp::Vertices(in1, va, vb, true);
    if (va.IsNull() || vb.IsNull() || va.IsSame(vb) || used.Contains(va) || used.Contains(vb))
      return std::nullopt;
    used.Add(va);
    used.Add(vb);
    const gp_Pnt a = BRep_Tool::Pnt(va), b = BRep_Tool::Pnt(vb);
    const gp_Vec t(a, b);
    const double L = t.Magnitude();
    // Convex: (n1 x n2) . t > 0, t the edge's direction as face 1 runs it.
    if (L < Precision::Confusion() || n1.Crossed(n2).Dot(t) <= 1e-9 * L)
      return std::nullopt;
    const gp_Vec u = t / L;
    for (const TopoDS_Vertex& v : {va, vb})
    {
      const ShapeList* at = v2f.Seek(v);
      ShapeIMap        faces;
      if (at != nullptr)
        for (ShapeList::Iterator it(*at); it.More(); it.Next())
          faces.Add(it.Value());
      if (faces.Extent() != 3)
        return std::nullopt;
      bool capped = false;
      for (int k = 1; k <= 3; ++k)
      {
        gp_Vec n;
        capped = capped || (!faces(k).IsSame(f1) && !faces(k).IsSame(f2) && outward(TopoDS::Face(faces(k)), n) && std::abs(std::abs(n.Dot(u)) - 1) < 1e-9);
      }
      if (!capped)
        return std::nullopt;
    }
    // Across the (convex) edge, each face's direction away from it.
    const gp_Vec w1 = (-n2 + n1 * n2.Dot(n1)).Normalized(), w2 = (-n1 + n2 * n1.Dot(n2)).Normalized();
    double s1 = d1, s2 = mode == 1 ? d2 : d1;
    if (mode == 2)
    {
      // Distance d1 on face 1, the chamfer at angle d2 to it: the triangle's
      // third side by the law of sines (d1 tan d2 on a square edge).
      const double theta = std::acos(std::max(-1.0, std::min(1.0, w1.Dot(w2))));
      const double far_angle   = M_PI - theta - d2;
      if (far_angle <= 1e-9)
        return std::nullopt;
      s2 = d1 * std::sin(d2) / std::sin(far_angle);
    }
    const gp_Pnt p1 = a.Translated(w1 * s1), p2 = a.Translated(w2 * s2);
    BRepBuilderAPI_MakePolygon sec(a, p1, p2, true);
    if (!sec.IsDone())
      return std::nullopt;
    tools.Append(BRepPrimAPI_MakePrism(BRepBuilderAPI_MakeFace(sec.Wire(), true).Face(), t).Shape());
    planes.emplace_back(p1, p2);
  }
  ShapeList    args;
  TopoDS_Shape cut_out;
  HHist        h;
  args.Append(input);
  if (!quick_boolean(1, args, tools, false, cut_out, h) || !valid_shape(cut_out))
    return std::nullopt;
  // The faces the cut made: from the chamfer plane they lie on, generated by
  // its edge (the chamfer's face).
  ShapeIMap old;
  for (TopExp_Explorer f(input, TopAbs_FACE); f.More(); f.Next())
  {
    const ShapeList& m = h->Modified(f.Current());
    for (ShapeList::Iterator it(m); it.More(); it.Next())
      old.Add(it.Value());
    if (m.IsEmpty() && !h->IsRemoved(f.Current()))
      old.Add(f.Current());
  }
  for (TopExp_Explorer f(cut_out, TopAbs_FACE); f.More(); f.Next())
  {
    if (old.Contains(f.Current()))
      continue;
    BRepAdaptor_Surface a(TopoDS::Face(f.Current()), false);
    if (a.GetType() != GeomAbs_Plane)
      continue;
    for (size_t i = 0; i < planes.size(); ++i)
    {
      const double tol = 1e-9 * (1 + planes[i].first.Distance(planes[i].second));
      if (a.Plane().Distance(planes[i].first) < tol && a.Plane().Distance(planes[i].second) < tol)
        h->AddGenerated(es[i], f.Current());
    }
  }
  return std::make_pair(cut_out, h);
}

// A chamfer on a concave circle where a cylinder meets a plane square to its axis (a counterbore's floor, a boss's
// foot), wider than a face it runs over, which OCCT can't build (scissor-lift Studio 2d82a0's Chamfer 2: 2 mm on a
// counterbore's step 1.3 mm wide; live OK). The part fused with the ring the chamfer fills: the triangle between the
// edge and its offsets on the two faces, turned about the axis, less what lies past the faces' other neighbours within
// its reach (their outer side: the through hole under the step). Null when it doesn't apply.
static std::optional<std::pair<TopoDS_Shape, HHist>> chamfer_ring_fill(const TopoDS_Shape& input, const std::vector<TopoDS_Edge>& es,
                                                                       const std::vector<TopoDS_Face>& fs, uint8_t mode, double d1, double d2)
{
  ShapeAncMap e2f;
  TopExp::MapShapesAndAncestors(input, TopAbs_EDGE, TopAbs_FACE, e2f);
  // A face's outward normal at `p` (on it).
  auto normal_at = [](const TopoDS_Face& f, const gp_Pnt& p, gp_Vec& n) {
    BRepAdaptor_Surface a(f, false);
    GeomAPI_ProjectPointOnSurf pr(p, BRep_Tool::Surface(f));
    if (pr.NbPoints() == 0)
      return false;
    double u, v;
    pr.LowerDistanceParameters(u, v);
    gp_Pnt q;
    gp_Vec du, dv;
    a.D1(u, v, q, du, dv);
    n = du.Crossed(dv);
    if (n.Magnitude() < 1e-12)
      return false;
    n.Normalize();
    if (f.Orientation() == TopAbs_REVERSED)
      n.Reverse();
    return true;
  };
  auto on_face = [](const TopoDS_Face& f, const gp_Pnt& p) {
    BRepClass_FaceClassifier fc(f, p, 1e-7);
    return fc.State() == TopAbs_IN;
  };
  BRepClass3d_SolidClassifier inside(input);
  ShapeList fills;
  std::vector<gp_Ax1> axes;
  for (size_t i = 0; i < es.size(); ++i)
  {
    const TopoDS_Edge& E = es[i];
    BRepAdaptor_Curve  c(E);
    const ShapeList*   fl = e2f.Seek(E);
    if (c.GetType() != GeomAbs_Circle || !BRep_Tool::IsClosed(E) || fl == nullptr)
      return std::nullopt;
    TopoDS_Face plane, cyl;
    for (ShapeList::Iterator it(*fl); it.More(); it.Next())
    {
      const TopoDS_Face   f = TopoDS::Face(it.Value());
      BRepAdaptor_Surface a(f, false);
      if (a.GetType() == GeomAbs_Plane && plane.IsNull())
        plane = f;
      else if (a.GetType() == GeomAbs_Cylinder && cyl.IsNull())
        cyl = f;
      else
        return std::nullopt;
    }
    if (plane.IsNull() || cyl.IsNull())
      return std::nullopt;
    const gp_Circ  circ = c.Circle();
    const gp_Cylinder cy = BRepAdaptor_Surface(cyl, false).Cylinder();
    const gp_Dir   ax   = cy.Axis().Direction();
    const double   r    = circ.Radius();
    if (!ax.IsParallel(BRepAdaptor_Surface(plane, false).Plane().Axis().Direction(), 1e-9) || !ax.IsParallel(circ.Axis().Direction(), 1e-9) ||
        std::abs(cy.Radius() - r) > 1e-7 || gp_Lin(cy.Axis()).Distance(circ.Location()) > 1e-7)
      return std::nullopt;
    const gp_Pnt p  = c.Value(0.5 * (c.FirstParameter() + c.LastParameter()));
    const gp_Vec ur = gp_Vec(circ.Location(), p).Normalized();
    const gp_Vec ua(ax);
    // Each face's direction away from the edge, and the edge concave (the corner between them empty).
    const double eps = 0.02 * std::min(r, d1);
    const gp_Vec uf = on_face(plane, p.Translated(ur * eps)) ? ur : -ur;
    const gp_Vec uw = on_face(cyl, p.Translated(ua * eps)) ? ua : -ua;
    if (!on_face(plane, p.Translated(uf * eps)) || !on_face(cyl, p.Translated(uw * eps)))
      return std::nullopt;
    inside.Perform(p.Translated((uf + uw) * eps), 1e-9);
    if (inside.State() != TopAbs_OUT)
      return std::nullopt;
    // Face 1 (the reference face) carries the first distance; the faces are square.
    const bool  plane_first = mode == 0 || fs[i].IsNull() || fs[i].IsSame(plane);
    const double s1 = d1, s2 = mode == 1 ? d2 : mode == 2 ? d1 * std::tan(d2) : d1;
    const double sf = plane_first ? s1 : s2, sw = plane_first ? s2 : s1;
    if (uf.Dot(ur) < 0 && sf >= r * (1 - 1e-9))
      return std::nullopt;
    BRepBuilderAPI_MakePolygon tri(p, p.Translated(uw * sw), p.Translated(uf * sf), true);
    if (!tri.IsDone())
      return std::nullopt;
    const gp_Ax1 axis(circ.Location(), ax);
    BRepPrimAPI_MakeRevol ring(BRepBuilderAPI_MakeFace(tri.Wire(), true).Face(), axis, 2 * M_PI);
    if (!ring.IsDone())
      return std::nullopt;
    // What lies past the two faces' other neighbours that the ring reaches: a plane's outer half (a box), a coaxial
    // hole's inside (a cylinder).
    const double L = 4 * (r + sf + sw);
    ShapeList    clips;
    for (const TopoDS_Face& F : {plane, cyl})
      for (TopExp_Explorer x(F, TopAbs_EDGE); x.More(); x.Next())
      {
        const ShapeList* nb = x.Current().IsSame(E) ? nullptr : e2f.Seek(x.Current());
        if (nb == nullptr)
          continue;
        for (ShapeList::Iterator it(*nb); it.More(); it.Next())
        {
          const TopoDS_Face N = TopoDS::Face(it.Value());
          if (N.IsSame(plane) || N.IsSame(cyl))
            continue;
          BRepExtrema_DistShapeShape dist(ring.Shape(), N);
          if (!dist.IsDone() || dist.Value() > 1e-7)
            continue;
          BRepAdaptor_Surface a(N, false);
          gp_Vec n;
          if (!normal_at(N, dist.PointOnShape2(1), n))
            return std::nullopt;
          if (a.GetType() == GeomAbs_Plane)
          {
            // The box on the plane's outer side, centred on the axis's foot on it.
            const gp_Dir zd(n);
            const gp_Pnt cl = circ.Location();
            const gp_Pnt q  = cl.Translated(gp_Vec(zd) * -gp_Vec(a.Plane().Location(), cl).Dot(gp_Vec(zd)));
            const gp_Ax2 frame(q, zd);
            const gp_Pnt o = q.Translated((gp_Vec(frame.XDirection()) + gp_Vec(frame.YDirection())) * (-L / 2));
            clips.Append(BRepPrimAPI_MakeBox(gp_Ax2(o, zd, frame.XDirection()), L, L, L).Shape());
          }
          else if (a.GetType() == GeomAbs_Cylinder && a.Cylinder().Axis().Direction().IsParallel(ax, 1e-9) &&
                   gp_Lin(a.Cylinder().Axis()).Distance(circ.Location()) < 1e-7)
          {
            // Only a hole: its outer side is its inside (the normal toward the axis).
            const gp_Pnt o    = a.Cylinder().Location();
            const gp_Pnt pt   = dist.PointOnShape2(1);
            const gp_Vec toward(pt, o.Translated(gp_Vec(ax) * gp_Vec(o, pt).Dot(gp_Vec(ax))));
            if (toward.Magnitude() < 1e-12 || n.Dot(toward) <= 0)
              return std::nullopt;
            const gp_Pnt base = o.Translated(gp_Vec(ax) * (gp_Vec(o, circ.Location()).Dot(gp_Vec(ax)) - L / 2));
            clips.Append(BRepPrimAPI_MakeCylinder(gp_Ax2(base, ax), a.Cylinder().Radius(), L).Shape());
          }
          else
            return std::nullopt;
        }
      }
    TopoDS_Shape fill = ring.Shape();
    if (!clips.IsEmpty())
    {
      ShapeList one;
      one.Append(fill);
      HHist ch;
      if (!quick_boolean(1, one, clips, false, fill, ch))
        return std::nullopt;
    }
    fills.Append(fill);
    axes.push_back(axis);
  }
  ShapeList    args;
  TopoDS_Shape fused;
  HHist        h;
  args.Append(input);
  if (!quick_boolean(0, args, fills, false, fused, h) || !valid_shape(fused))
    return std::nullopt;
  HHist              uh;
  const TopoDS_Shape out = unify_shape(fused, uh);
  if (!uh.IsNull())
    h = compose(input, h, uh);
  int solids = 0;
  for (TopExp_Explorer x(out, TopAbs_SOLID); x.More(); x.Next())
    ++solids;
  GProp_GProps before, after;
  BRepGProp::VolumeProperties(input, before);
  BRepGProp::VolumeProperties(out, after);
  if (solids != 1 || !valid_shape(out) || after.Mass() <= before.Mass())
    return std::nullopt;
  // The cones the fill made: generated by their edge (the chamfer's face).
  ShapeIMap old;
  for (TopExp_Explorer f(input, TopAbs_FACE); f.More(); f.Next())
  {
    const ShapeList& m = h->Modified(f.Current());
    for (ShapeList::Iterator it(m); it.More(); it.Next())
      old.Add(it.Value());
    if (m.IsEmpty() && !h->IsRemoved(f.Current()))
      old.Add(f.Current());
  }
  for (TopExp_Explorer f(out, TopAbs_FACE); f.More(); f.Next())
  {
    if (old.Contains(f.Current()))
      continue;
    BRepAdaptor_Surface a(TopoDS::Face(f.Current()), false);
    if (a.GetType() != GeomAbs_Cone)
      continue;
    for (size_t i = 0; i < axes.size(); ++i)
      if (a.Cone().Axis().IsParallel(axes[i], 1e-9) && gp_Lin(a.Cone().Axis()).Distance(axes[i].Location()) < 1e-7)
        h->AddGenerated(es[i], f.Current());
  }
  return std::make_pair(out, h);
}

static OpOut op_chamfer_unbudgeted(const OcShape& s, const OcShapeList& edges, const OcShapeList& faces,
                 uint8_t mode, double d1, double d2, bool checked)
{
  require_non_null(s.shape, "shape");
  if (std::getenv("NOSHAPE_DUMP_OPS"))
  {
    std::ostringstream p;
    p.precision(17);
    p << "chamfer checked " << checked << " mode " << (int)mode << " d1 " << d1 << " d2 " << d2;
    std::vector<TopoDS_Shape> subs = edges.items;
    subs.insert(subs.end(), faces.items.begin(), faces.items.end());
    dump_op("chamfer", s.shape, subs, p.str());
  }
  if (edges.items.empty())
    fail_invalid("chamfer needs at least one edge");
  if (!(d1 > 1e-9))
    fail_invalid("chamfer distance must be positive");
  if (mode == 1 && !(d2 > 1e-9))
    fail_invalid("chamfer second distance must be positive");
  if (mode == 2 && !(d2 > 1e-9 && d2 < M_PI / 2.0))
    fail_invalid("chamfer angle must be in (0, 90) degrees");
  if (mode > 2)
    fail_invalid("unknown chamfer mode");
  ShapeAncMap anc;
  TopExp::MapShapesAndAncestors(s.shape, TopAbs_EDGE, TopAbs_FACE, anc);
  std::vector<TopoDS_Edge> es;
  std::vector<TopoDS_Face> fs;
  for (size_t i = 0; i < edges.items.size(); ++i)
  {
    es.push_back(first_adjacent_face_edge_check(s.shape, edges.items[i], "chamfer edge"));
    TopoDS_Face f;
    if (mode != 0)
    {
      if (i < faces.items.size() && !faces.items[i].IsNull())
        f = as_face(faces.items[i], "chamfer reference face");
      else
      {
        const ShapeList* l = anc.Seek(es.back());
        if (l == nullptr || l->IsEmpty())
          fail_invalid("chamfer edge has no adjacent face");
        f = TopoDS::Face(l->First());
      }
    }
    fs.push_back(f);
  }
  const double size = mode == 1 ? std::max(d1, d2) : d1;
  auto         make = [&](const Scaled& sc) -> BlendBuild {
    return [&sc, &es, &fs, mode, d1, d2](double scale, TopoDS_Shape& out, HHist& h) {
      const double              k = sc.factor;
      BRepFilletAPI_MakeChamfer mk(sc.shape);
      for (size_t i = 0; i < es.size(); ++i)
      {
        const TopoDS_Edge e = TopoDS::Edge(sc.image(es[i]));
        const TopoDS_Face f = fs[i].IsNull() ? fs[i] : TopoDS::Face(sc.image(fs[i]));
        if (mode == 0)
          mk.Add(d1 * scale * k, e);
        else if (mode == 1)
          mk.Add(d1 * scale * k, d2 * scale * k, e, f);
        else
          mk.AddDA(d1 * scale * k, d2, e, f);
      }
      mk.Build();
      if (!mk.IsDone())
        return false;
      out = mk.Shape();
      h   = history_of({sc.shape}, mk);
      return true;
    };
  };
  // noshape's own (NOSHAPE_BLEND_RUST=1), where it builds the blend exactly (kind 1: two distances, 2: a
  // distance and an angle).
  {
    std::vector<std::array<double, 3>> sp;
    std::vector<TopoDS_Shape>          refs;
    for (size_t i = 0; i < es.size(); ++i)
    {
      sp.push_back({mode == 2 ? 2.0 : 1.0, d1, mode == 0 ? d1 : d2});
      refs.push_back(fs[i]);
    }
    TopoDS_Shape r;
    HHist        h;
    if (rust_blend(s, es, sp, refs, r, h))
      return make_result({s.shape}, r, h.get());
  }
  // OCCT's blends can change their input in place when they fail (qa CRASH-2045: ChFi3d's "TopoDS_UnCompatibleShapes"
  // left the cached body invalid, and a later operation read freed topology): from here on they run on a copy (the
  // same sub-shapes in the same order: the history's indices are the input's).
  BRepBuilderAPI_Copy copy(s.shape, true, false);
  const TopoDS_Shape  in = copy.Shape();
  // (The copy's edges are new: intentional splits stay marked, as through a Boolean's copies.)
  carry_kept_marks(s.shape, [&](const TopoDS_Shape& x) { return std::vector<TopoDS_Shape>{copy.ModifiedShape(x)}; });
  for (TopoDS_Edge& e : es)
    e = TopoDS::Edge(copy.ModifiedShape(e));
  for (TopoDS_Face& f : fs)
    if (!f.IsNull())
      f = TopoDS::Face(copy.ModifiedShape(f));
  // Onshape reports a chamfer wider than a face it runs over (or than the radius of an arc it follows) separately. Also
  // a chamfer wider than a fillet its edge ends on (live G46: 5 mm on the edge between two R3 fillets).
  auto too_wide = [&] {
    ShapeAncMap v2f;
    TopExp::MapShapesAndAncestors(in, TopAbs_VERTEX, TopAbs_FACE, v2f);
    for (const TopoDS_Edge& e : es)
    {
      BRepAdaptor_Curve c(e);
      if (c.GetType() == GeomAbs_Circle && c.Circle().Radius() < size * (1 - 1e-9))
        return true;
      for (TopExp_Explorer v(e, TopAbs_VERTEX); v.More(); v.Next())
        if (const ShapeList* at = v2f.Seek(v.Current()))
          for (ShapeList::Iterator it(*at); it.More(); it.Next())
          {
            BRepAdaptor_Surface a(TopoDS::Face(it.Value()), false);
            if (a.GetType() == GeomAbs_Cylinder && a.Cylinder().Radius() < size * (1 - 1e-9))
              return true;
          }
      const ShapeList* l = anc.Seek(e);
      if (l == nullptr)
        continue;
      gp_Pnt m = c.Value((c.FirstParameter() + c.LastParameter()) / 2);
      for (ShapeList::Iterator it(*l); it.More(); it.Next())
      {
        double width = 0;
        for (TopExp_Explorer v(it.Value(), TopAbs_VERTEX); v.More(); v.Next())
          width = std::max(width, BRep_Tool::Pnt(TopoDS::Vertex(v.Current())).Distance(m));
        if (width < size * (1 - 1e-9))
          return true;
      }
    }
    return false;
  };
  // OCCT's chamfer can fail or not by the edge it starts from (bool's sweep 3473: five edges round a boss, failing
  // from either of two of its lines, built from its ellipse or the other lines): again from other starts, curved edges
  // first, up to four. Each start tried once, without the retries at slightly smaller sizes: those cost the most
  // (features_b's threaded rod end: 1.4 s of its 1.75 s, three sizes for each of three starts).
  // (Not where it is too wide for its faces anyway: no start makes it fit, and each try costs a full build: qa
  // SPEED-0498-REGEN, cli-suppress-segv's 20 mm Chamfer 6 1.95 -> 5.37 s with them.)
  auto from_other_starts = [&]() -> std::optional<OpOut> {
    const RetriesOff no_retries(true);
    std::vector<size_t> starts;
    for (int pass = 0; pass < 2; ++pass)
      for (size_t i = 1; i < es.size(); ++i)
        if ((BRepAdaptor_Curve(es[i]).GetType() != GeomAbs_Line) == (pass == 0))
          starts.push_back(i);
    starts.resize(std::min<size_t>(starts.size(), 4));
    const std::vector<TopoDS_Edge> es0 = es;
    const std::vector<TopoDS_Face> fs0 = fs;
    for (size_t k : starts)
    {
      std::rotate_copy(es0.begin(), es0.begin() + (long)k, es0.end(), es.begin());
      std::rotate_copy(fs0.begin(), fs0.begin() + (long)k, fs0.end(), fs.begin());
      try
      {
        auto o = scaled_blend(in, checked, size, "chamfer", make);
        es = es0;
        fs = fs0;
        return std::optional<OpOut>(std::move(o));
      }
      catch (const std::runtime_error&)
      {
      }
    }
    es = es0;
    fs = fs0;
    return std::nullopt;
  };
  // Only those starts, where the caller has tried its own builds after the first (set_chamfer_starts).
  if (chamfer_starts() == 2)
  {
    if (checked && es.size() > 1 && !too_wide())
      if (auto o = from_other_starts())
        return std::move(*o);
    fail_op("chamfer failed from every start edge");
  }
  // A chamfer into the corner where two fillets meet: Parasolid's blend
  // patch (OCCT's retries "succeed" there with a different solid).
  if (checked && mode == 0)
    if (auto corner = chamfer_into_fillet_corners(in, es, d1))
    {
      tighten_new_tolerances(in, corner->first, accurate(in));
      return make_result({in}, corner->first, corner->second.get());
    }
  if (checked)
  {
    const SlabBlend blend = [&](const TopoDS_Shape& slab, const std::vector<int>& idx,
                                const std::function<TopoDS_Shape(const TopoDS_Shape&)>& image, TopoDS_Shape& r, HHist& rh) {
      BRepFilletAPI_MakeChamfer mk(slab);
      for (int i : idx)
      {
        const TopoDS_Edge e = TopoDS::Edge(image(es[(size_t)i]));
        if (mode == 0)
          mk.Add(d1, e);
        else
        {
          const TopoDS_Shape f = image(fs[(size_t)i]);
          if (f.IsNull())
            return false;
          if (mode == 1)
            mk.Add(d1, d2, e, TopoDS::Face(f));
          else
            mk.AddDA(d1, d2, e, TopoDS::Face(f));
        }
      }
      mk.Build();
      if (!mk.IsDone())
        return false;
      r  = mk.Shape();
      rh = history_of({slab}, mk);
      return valid_shape(r);
    };
    TopoDS_Shape out;
    HHist        h;
    if (blend_in_slabs(in, es, 2 * size, blend, out, h))
    {
      tighten_new_tolerances(in, out, accurate(in));
      return make_result({in}, out, h.get());
    }
  }
  try
  {
    return scaled_blend(in, checked, size, "chamfer", make);
  }
  catch (const std::runtime_error&)
  {
    if (chamfer_starts() == 0 && checked && es.size() > 1 && !too_wide())
      if (auto o = from_other_starts())
        return std::move(*o);
    // Over the faces of a plain edge: the part cut by the chamfer's plane.
    if (checked)
      if (auto past = chamfer_as_cut(in, es, fs, mode, d1, d2))
        return make_result({in}, past->first, past->second.get());
    if (checked)
      if (auto fill = chamfer_ring_fill(in, es, fs, mode, d1, d2))
        return make_result({in}, fill->first, fill->second.get());
    if (too_wide())
      fail_op("chamfer distance too large");
    throw;
  }
}

OpOut op_chamfer(const OcShape& s, const OcShapeList& edges, const OcShapeList& faces,
                 uint8_t mode, double d1, double d2, bool checked)
{
  OpOut out;
  const ChFi3d::SamplesScope samples; // (as op_fillet's)
  int r = 0;
  out   = with_reseated_circles(s, edges, faces, [&](const OcShape& sa, const OcShapeList& ea, const OcShapeList& fa) {
    OpOut o;
    r = run_budgeted(blend_budget_seconds(), [&] { o = op_chamfer_unbudgeted(sa, ea, fa, mode, d1, d2, checked); });
    return o;
  });
  if (r == 1)
    fail_op("chamfer took too long");
  if (r == 2)
    fail_op("cancelled");
  return out;
}

// ---------------------------------------------------------------- draft

// The one solid of `s` (null when there are none or several).
static TopoDS_Shape only_solid(const TopoDS_Shape& s)
{
  TopoDS_Shape one;
  int          n = 0;
  for (TopExp_Explorer x(s, TopAbs_SOLID); x.More(); x.Next(), ++n)
    one = x.Current();
  return n == 1 ? one : TopoDS_Shape();
}

// A box filling the half space behind the plane through `o` with normal `n`.
static TopoDS_Shape half_space_box(const gp_Pnt& o, const gp_Dir& n, double size)
{
  gp_Ax3 ax(o, n);
  TopoDS_Face f = BRepBuilderAPI_MakeFace(gp_Pln(ax), -size, size, -size, size).Face();
  return BRepPrimAPI_MakePrism(f, gp_Vec(n) * -2 * size).Shape();
}

// One sloped plane drafted (live N3: the face of a 45° chamfer, 5°): Parasolid
// turns it about its line on the neutral plane; where it no longer bounds the
// part its neighbours run on and meet (N3: the turned plane lies outside, the
// chamfer vanishes, 48000 mm³). A draft that would turn the face over against
// the pull fails (N3 the other way). The part without the face, its
// neighbours extended, behind the turned plane. Null when it doesn't apply.
static std::optional<std::pair<TopoDS_Shape, HHist>> draft_sloped_plane(const TopoDS_Shape& input, const TopoDS_Face& f,
                                                                       const gp_Dir& P, const gp_Pln& neutral, double angle)
{
  BRepAdaptor_Surface a(f, false);
  if (a.GetType() != GeomAbs_Plane)
    return std::nullopt;
  gp_Dir n = a.Plane().Axis().Direction();
  if (!a.Plane().Position().Direct())
    n.Reverse();
  if (f.Orientation() == TopAbs_REVERSED)
    n.Reverse();
  const double np = n.Dot(P);
  if (std::abs(np) < 1e-7 || std::abs(np) > 1 - 1e-7)
    return std::nullopt;
  const gp_Vec nh = gp_Vec(n) - gp_Vec(P) * np;
  const gp_Dir n2(gp_Vec(gp_Dir(nh)) * std::cos(angle) + gp_Vec(P) * std::sin(angle));
  if (np * n2.Dot(P) < 0)
    fail_op("draft would turn the face over");
  // A point of the face's plane on the neutral plane: up the plane's slope.
  GProp_GProps g;
  BRepGProp::SurfaceProperties(f, g);
  const gp_Pnt q = g.CentreOfMass();
  const gp_Vec u = gp_Vec(P) - gp_Vec(n) * np;
  const double h = gp_Vec(neutral.Location(), q).Dot(gp_Vec(neutral.Axis().Direction())) / neutral.Axis().Direction().Dot(P);
  const gp_Pnt Q0 = q.Translated(u * (-h / u.Dot(gp_Vec(P))));
  Bnd_Box box;
  BRepBndLib::Add(input, box);
  const double size = std::sqrt(box.SquareExtent()) * 4 + 1 + gp_Vec(Q0, q).Magnitude();
  BRepAlgoAPI_Defeaturing df;
  df.SetShape(input);
  ShapeList fl;
  fl.Append(f);
  df.AddFacesToRemove(fl);
  df.SetToFillHistory(true);
  df.Build(new_cancel_indicator()->Start());
  if (!df.IsDone() || df.HasErrors())
    return std::nullopt;
  const TopoDS_Shape healed = df.Shape();
  HHist              h1     = history_of({input}, df);
  ShapeList    cm_a, cm_t;
  TopoDS_Shape cm_out;
  HHist        h2;
  cm_a.Append(healed);
  cm_t.Append(half_space_box(Q0, n2, size));
  if (!quick_boolean(2, cm_a, cm_t, false, cm_out, h2))
    return std::nullopt;
  const TopoDS_Shape out = only_solid(cm_out);
  if (out.IsNull() || !valid_shape(out))
    return std::nullopt;
  return std::make_pair(out, compose(input, h1, h2));
}

// A drafted cylinder that closes inside the part (live S3: a Ø10 hole through
// 20 mm narrowing upward 30°): OCCT's cone runs on through its apex into a
// second nappe; Parasolid's face ends at the apex (a conical pocket, solid
// above it). Built again from the input: the hole filled and the cone up to
// its apex cut (a boss: the cylinder cut and the cone added); fusing the far
// nappe back onto OCCT's result leaves two solids on the shared cone. One
// drafted face only; the cone face is the drafted face's image.
static TopoDS_Shape end_cone_at_apex(const TopoDS_Shape& input, const TopoDS_Face& drafted, const TopoDS_Shape& r0,
                                     const gp_Pln& neutral, HHist& h)
{
  Bnd_Box box;
  BRepBndLib::Add(r0, box);
  const double tol = 1e-7 * std::sqrt(box.SquareExtent());
  BRepAdaptor_Surface cyl(drafted, false);
  if (cyl.GetType() != GeomAbs_Cylinder)
    return r0;
  const ShapeList& images = h->Modified(drafted);
  if (images.Extent() != 1 || images.First().ShapeType() != TopAbs_FACE)
    return r0;
  const TopoDS_Face   f = TopoDS::Face(images.First());
  BRepAdaptor_Surface s(f);
  if (s.GetType() != GeomAbs_Cone)
    return r0;
  const gp_Cone cone = s.Cone();
  const gp_Pnt  apex = cone.Apex();
  const gp_Dir  ax   = cone.Axis().Direction();
  double        lo = 1e300, hi = -1e300;
  for (TopExp_Explorer v(f, TopAbs_VERTEX); v.More(); v.Next())
  {
    const double t = gp_Vec(apex, BRep_Tool::Pnt(TopoDS::Vertex(v.Current()))).Dot(gp_Vec(ax));
    lo = std::min(lo, t), hi = std::max(hi, t);
  }
  if (!(lo < -tol && hi > tol))
    return r0;
  const double an = ax.Dot(neutral.Axis().Direction());
  if (std::abs(an) < 1e-9)
    return r0;
  const double tn   = gp_Vec(apex, neutral.Location()).Dot(gp_Vec(neutral.Axis().Direction())) / an;
  const double near_z = tn > 0 ? hi : lo;
  const double rn   = std::abs(near_z) * std::tan(std::abs(cone.SemiAngle()));
  // Material side of the original face: a hole's face looks at its axis.
  double u0, u1, v0, v1;
  BRepTools::UVBounds(drafted, u0, u1, v0, v1);
  gp_Pnt p;
  gp_Vec du, dv;
  cyl.D1(0.5 * (u0 + u1), 0.5 * (v0 + v1), p, du, dv);
  gp_Vec nf = du.Crossed(dv);
  if (drafted.Orientation() == TopAbs_REVERSED)
    nf.Reverse();
  const gp_Ax1 cax  = cyl.Cylinder().Axis();
  const gp_Pnt foot = cax.Location().Translated(gp_Vec(cax.Direction()) * gp_Vec(cax.Location(), p).Dot(gp_Vec(cax.Direction())));
  const bool   hole = nf.Dot(gp_Vec(foot, p)) < 0;
  // The original cylinder's solid over the face's extent along its axis.
  double c0 = 1e300, c1 = -1e300;
  for (TopExp_Explorer v(drafted, TopAbs_VERTEX); v.More(); v.Next())
  {
    const double t = gp_Vec(cax.Location(), BRep_Tool::Pnt(TopoDS::Vertex(v.Current()))).Dot(gp_Vec(cax.Direction()));
    c0 = std::min(c0, t), c1 = std::max(c1, t);
  }
  if (!(c1 - c0 > tol))
    return r0;
  const TopoDS_Shape body = BRepPrimAPI_MakeCylinder(gp_Ax2(cax.Location().Translated(gp_Vec(cax.Direction()) * c0), cax.Direction()),
                                                     cyl.Cylinder().Radius(), c1 - c0).Shape();
  const gp_Pnt       base = apex.Translated(gp_Vec(ax) * near_z);
  const TopoDS_Shape tip  = BRepPrimAPI_MakeCone(gp_Ax2(base, near_z > 0 ? ax.Reversed() : ax), rn, 0, std::abs(near_z)).Shape();
  try
  {
    std::unique_ptr<BRepAlgoAPI_BooleanOperation> first, second;
    if (hole)
      first = std::make_unique<BRepAlgoAPI_Fuse>(input, body);
    else
      first = std::make_unique<BRepAlgoAPI_Cut>(input, body);
    if (!first->IsDone() || first->HasErrors())
      return r0;
    const TopoDS_Shape mid = first->Shape();
    if (hole)
      second = std::make_unique<BRepAlgoAPI_Cut>(mid, tip);
    else
      second = std::make_unique<BRepAlgoAPI_Fuse>(mid, tip);
    if (!second->IsDone() || second->HasErrors())
      return r0;
    ShapeUpgrade_UnifySameDomain usd(second->Shape(), true, true, false);
    usd.Build();
    const TopoDS_Shape out = only_solid(usd.Shape());
    if (out.IsNull() || !valid_shape(out))
      return r0;
    HHist all = compose(input, compose(input, history_of({input}, *first), history_of({mid}, *second)), usd.History());
    // The new cone face stands for the drafted face.
    HHist r = new BRepTools_History();
    for (TopAbs_ShapeEnum k : {TopAbs_FACE, TopAbs_EDGE, TopAbs_VERTEX})
    {
      ShapeIMap in;
      TopExp::MapShapes(input, k, in);
      for (int i = 1; i <= in.Extent(); ++i)
      {
        const TopoDS_Shape& x = in(i);
        if (x.IsSame(drafted))
          continue;
        add_images(all, x, x, r);
        if (all->IsRemoved(x) && r->Modified(x).IsEmpty() && r->Generated(x).IsEmpty())
          r->Remove(x);
      }
    }
    for (TopExp_Explorer x(out, TopAbs_FACE); x.More(); x.Next())
      if (BRepAdaptor_Surface(TopoDS::Face(x.Current()), false).GetType() == GeomAbs_Cone)
        r->AddModified(drafted, x.Current());
    h = r;
    return out;
  }
  catch (const Standard_Failure&)
  {
    return r0;
  }
}

// OCCT's draft's bound by work (break hook checks, the same on any machine and load), so a draft OCCT can't end fails
// before the time budget and the wedge draft runs: the model suite's drafts take 152 at most; 1dc32b's Draft 1 (a
// cone's tangent interval sampled at billions of nodes, patch 0030) passes 250k in 30 s. NOSHAPE_WORK_TRACE=1 prints
// each draft's work.
constexpr uint64_t DRAFT_WORK = 20000;
// set_draft_work's (tests): this thread's bound instead (0: DRAFT_WORK).
thread_local uint64_t t_draft_work = 0;

uint64_t set_draft_work(uint64_t steps)
{
  const uint64_t was = t_draft_work;
  t_draft_work       = steps;
  return was;
}

static OpOut op_draft_unbudgeted(const OcShape& s, const OcShapeList& faces, P3 dir, const PlaneF& neutral,
               double angle)
{
  require_non_null(s.shape, "shape");
  if (std::getenv("NOSHAPE_DUMP_OPS"))
  {
    std::ostringstream p;
    p.precision(17);
    p << "draft pull " << dir.x << " " << dir.y << " " << dir.z << " origin " << neutral.origin.x << " " << neutral.origin.y << " "
      << neutral.origin.z << " xdir " << neutral.xdir.x << " " << neutral.xdir.y << " " << neutral.xdir.z << " normal "
      << neutral.normal.x << " " << neutral.normal.y << " " << neutral.normal.z << " angle " << angle;
    dump_op("draft", s.shape, faces.items, p.str());
  }
  if (faces.items.empty())
    fail_invalid("draft needs at least one face");
  if (!(std::abs(angle) < M_PI / 2.0))
    fail_invalid("draft angle must be less than 90 degrees");
  check_faces_in(s.shape, faces.items);
  gp_Dir                   pull = to_dir(dir, "pull direction");
  gp_Pln                   pln  = to_pln(neutral);
  std::vector<TopoDS_Shape> args{s.shape};
  auto sloped = [&]() -> OpOut {
    if (faces.items.size() == 1)
      if (auto r = draft_sloped_plane(s.shape, TopoDS::Face(faces.items[0]), pull, pln, angle))
        return make_result(args, r->first, r->second.get());
    fail_op("draft failed");
  };
  BRepOffsetAPI_DraftAngle mk(s.shape);
  for (const auto& f : faces.items)
  {
    mk.Add(TopoDS::Face(f), pull, angle, pln, true);
    if (!mk.AddDone())
      return sloped();
  }
  {
    const ScopedWork work(t_draft_work != 0 ? t_draft_work : DRAFT_WORK);
    try
    {
      mk.Build();
    }
    catch (const Standard_Failure&)
    {
      if (!work.w.hit)
        throw;
    }
    if (std::getenv("NOSHAPE_WORK_TRACE"))
      std::fprintf(stderr, "work: draft %llu steps%s\n", (unsigned long long)work.w.used, work.w.hit ? " (spent)" : "");
    if (work.w.hit)
      fail_op("draft took too long");
  }
  if (!mk.IsDone())
    return sloped();
  HHist        h = modifier_history(s.shape, mk);
  TopoDS_Shape r = mk.Shape();
  // A vertex or edge left with a tolerance past a hundredth of the part's size (OCCT's draft gave one 1.3e154 on a
  // valid part, its result still "valid"; every later Boolean's classification on it ground for minutes and an
  // extrude failed: RUST-EXTRUDE-SCOPE-SLOW): failed, so the caller's fallback (the wedge draft) builds it.
  {
    Bnd_Box box;
    BRepBndLib::Add(s.shape, box);
    const double size = box.IsVoid() ? 0.0 : std::sqrt(box.SquareExtent());
    for (const TopAbs_ShapeEnum t : {TopAbs_VERTEX, TopAbs_EDGE})
      for (TopExp_Explorer x(r, t); x.More(); x.Next())
      {
        const double tol = t == TopAbs_VERTEX ? BRep_Tool::Tolerance(TopoDS::Vertex(x.Current())) : BRep_Tool::Tolerance(TopoDS::Edge(x.Current()));
        if (!(tol <= 0.01 * size))
          fail_op("draft left a tolerance past a hundredth of the part");
      }
  }
  if (faces.items.size() == 1)
    r = end_cone_at_apex(s.shape, TopoDS::Face(faces.items[0]), r, pln, h);
  return make_result(args, r, h.get());
}

OpOut op_draft(const OcShape& s, const OcShapeList& faces, P3 dir, const PlaneF& neutral,
               double angle)
{
  // On its own copy: OCCT's draft changes its input.
  const OwnCopy     own(s);
  const OcShapeList df = own.subs(faces);
  OpOut             out;
  const int r = run_budgeted(blend_budget_seconds(), [&] { out = op_draft_unbudgeted(own.shape(), df, dir, neutral, angle); });
  if (r == 1)
    fail_op("draft took too long");
  if (r == 2)
    fail_op("cancelled");
  return out;
}

// ---------------------------------------------------------------- defeature / offsets

// Faces deleted where OCCT's defeaturing can't remove them (BOPAlgo_AlertUnableToRemoveTheFeature: c2-impeller-loft's
// Delete face 1, a tube's outer cylinder and end cap standing out of a lofted wall; live removes it, 23,456 mm³): the
// region they enclose with the holes they leave in the faces around them, each hole filled on its own face's
// surface, taken away (a boss: the region is material) or filled in (a pocket: it is empty), then unified (the
// patches back into their faces). Null where a hole doesn't lie in one face, the region doesn't close, or the
// result isn't one valid solid without the faces.
static std::optional<std::pair<TopoDS_Shape, HHist>> defeature_by_region(const TopoDS_Shape& body, const std::vector<TopoDS_Shape>& del)
{
  ShapeIMap gone;
  for (const TopoDS_Shape& f : del)
    gone.Add(f);
  NCollection_IndexedDataMap<TopoDS_Shape, NCollection_List<TopoDS_Shape>, TopTools_ShapeMapHasher> e2f;
  TopExp::MapShapesAndAncestors(body, TopAbs_EDGE, TopAbs_FACE, e2f);
  // The kept faces' wires made only of edges they share with deleted faces: the holes.
  BRep_Builder    B;
  TopoDS_Shell    shell;
  B.MakeShell(shell);
  for (const TopoDS_Shape& f : del)
    B.Add(shell, f);
  ShapeIMap kept_done;
  int       patches = 0;
  for (const TopoDS_Shape& f : del)
    for (TopExp_Explorer e(f, TopAbs_EDGE); e.More(); e.Next())
      for (const TopoDS_Shape& g : e2f.FindFromKey(e.Current()))
      {
        if (gone.Contains(g) || kept_done.Contains(g))
          continue;
        kept_done.Add(g);
        const TopoDS_Face& F = TopoDS::Face(g);
        for (TopExp_Explorer w(F, TopAbs_WIRE); w.More(); w.Next())
        {
          bool all = true, any = false;
          for (TopExp_Explorer we(w.Current(), TopAbs_EDGE); we.More() && all; we.Next())
          {
            bool shared = false;
            for (const TopoDS_Shape& h : e2f.FindFromKey(we.Current()))
              shared = shared || gone.Contains(h);
            all = all && shared;
            any = any || shared;
          }
          if (!any)
            continue;
          if (!all)
            return std::nullopt;
          // The hole's patch: the face's surface inside the wire.
          TopoDS_Face patch = TopoDS::Face(F.EmptyCopied());
          B.Add(patch, w.Current().Reversed());
          B.Add(shell, patch);
          ++patches;
        }
      }
  if (patches == 0)
    return std::nullopt;
  // Closed: every edge of the region in two of its faces.
  {
    NCollection_IndexedDataMap<TopoDS_Shape, NCollection_List<TopoDS_Shape>, TopTools_ShapeMapHasher> se;
    TopExp::MapShapesAndAncestors(shell, TopAbs_EDGE, TopAbs_FACE, se);
    for (int i = 1; i <= se.Extent(); ++i)
      if (!BRep_Tool::Degenerated(TopoDS::Edge(se.FindKey(i))) && se(i).Extent() != 2)
        return std::nullopt;
  }
  shell.Closed(true);
  ShapeFix_Shell fs(shell);
  fs.Perform();
  TopoDS_Solid region;
  B.MakeSolid(region);
  B.Add(region, fs.Shell());
  BRepLib::OrientClosedSolid(region);
  if (!BRepCheck_Analyzer(region).IsValid())
    return std::nullopt;
  // Material or void: a point just inside the part behind a deleted face.
  const TopoDS_Face&  f0 = TopoDS::Face(del.front());
  BRepAdaptor_Surface a(f0);
  double              u0, u1, v0, v1;
  BRepTools::UVBounds(f0, u0, u1, v0, v1);
  gp_Pnt2d uv(0.5 * (u0 + u1), 0.5 * (v0 + v1));
  {
    // (A point of the face itself: its middle, else the first inner point of a small grid.)
    bool in = BRepClass_FaceClassifier(f0, uv, 1e-9).State() == TopAbs_IN;
    for (int i = 1; i < 8 && !in; ++i)
      for (int j = 1; j < 8 && !in; ++j)
      {
        uv = gp_Pnt2d(u0 + (u1 - u0) * i / 8, v0 + (v1 - v0) * j / 8);
        in = BRepClass_FaceClassifier(f0, uv, 1e-9).State() == TopAbs_IN;
      }
    if (!in)
      return std::nullopt;
  }
  gp_Pnt p;
  gp_Vec du, dv;
  a.D1(uv.X(), uv.Y(), p, du, dv);
  gp_Vec n = du.Crossed(dv);
  if (n.Magnitude() < 1e-15)
    return std::nullopt;
  n.Normalize();
  if (f0.Orientation() == TopAbs_REVERSED)
    n.Reverse();
  Bnd_Box box;
  BRepBndLib::Add(body, box);
  const double eps = 1e-6 * std::sqrt(box.SquareExtent());
  BRepClass3d_SolidClassifier in_region(region, p.Translated(-n * eps), 1e-9);
  const bool boss = in_region.State() == TopAbs_IN;
  // The Boolean, then the unify (the patches back into their faces).
  std::unique_ptr<BRepAlgoAPI_BooleanOperation> op;
  if (boss)
    op = std::make_unique<BRepAlgoAPI_Cut>();
  else
    op = std::make_unique<BRepAlgoAPI_Fuse>();
  ShapeList args, tools;
  args.Append(body);
  tools.Append(region);
  op->SetArguments(args);
  op->SetTools(tools);
  op->Build(new_cancel_indicator()->Start());
  if (!op->IsDone() || op->HasErrors())
    return std::nullopt;
  HHist        h = history_of({body}, *op);
  HHist        uh;
  TopoDS_Shape r = unify_shape(op->Shape(), uh);
  if (!uh.IsNull())
    h = compose(body, h, uh);
  int solids = 0;
  for (TopExp_Explorer x(r, TopAbs_SOLID); x.More(); x.Next())
    ++solids;
  if (solids != 1 || !valid_shape(r))
    return std::nullopt;
  for (const TopoDS_Shape& f : del)
    if (!h->IsRemoved(f) && !h->Modified(f).IsEmpty())
      return std::nullopt;
  return std::make_pair(r, h);
}

// A prism's rounds deleted: two plane caps square to one direction, the other faces planes along it or cylinders
// about axes along it, each deleted one a cylinder whose two neighbours (lines or arcs in the caps) run on to where
// they meet, edited in place (cf-lighten's Lighten rounds its tools again: OCCT's Defeaturing took 35-70 ms per tool);
// false where the shape isn't such a prism or a neighbour would be cut back.
// Faces whose every edge with the rest of the solid lies on inner loops of the kept faces, each loop all theirs (a boss,
// a pocket, a hole through a wall): they go, and each such loop is dropped from its face, which goes on across it on its
// own surface, as OCCT's defeaturing heals them, without its intersections of the whole solid (c2-impeller-loft's
// Delete face 1, a tube's boss on a shelled loft's offset wall: 2 s). False when an edge to a kept face is on an outer
// wire or on a wire with other edges (the faces next to it must be extended: OCCT's).
static bool delete_inner_loops(const TopoDS_Shape& solid, const std::vector<TopoDS_Shape>& del, TopoDS_Shape& out, HHist& hist)
{
  if (solid.ShapeType() != TopAbs_SOLID || del.empty())
    return false;
  int shells = 0;
  for (TopExp_Explorer x(solid, TopAbs_SHELL); x.More(); x.Next())
    ++shells;
  if (shells != 1)
    return false;
  ShapeIMap fm, dm;
  TopExp::MapShapes(solid, TopAbs_FACE, fm);
  for (const TopoDS_Shape& f : del)
    dm.Add(f);
  if (dm.Extent() >= fm.Extent())
    return false;
  ShapeAncMap ef;
  TopExp::MapShapesAndUniqueAncestors(solid, TopAbs_EDGE, TopAbs_FACE, ef);
  // The edges between a deleted face and a kept one, and the kept faces along them.
  ShapeIMap bnd, kept;
  for (int i = 1; i <= dm.Extent(); ++i)
    for (TopExp_Explorer x(dm(i), TopAbs_EDGE); x.More(); x.Next())
    {
      const int k = ef.FindIndex(x.Current());
      if (k == 0)
        return false;
      for (const TopoDS_Shape& f : ef(k))
        if (!dm.Contains(f))
        {
          bnd.Add(x.Current());
          kept.Add(f);
        }
    }
  if (bnd.IsEmpty())
    return false;
  BRepTools_ReShape rs;
  ShapeIMap         dropped;
  std::vector<TopoDS_Face> rebuilt;
  for (int i = 1; i <= kept.Extent(); ++i)
  {
    // (Its wires as stored, the face's location applied to compare them with the solid's edges.)
    const TopoDS_Face k     = TopoDS::Face(kept(i).Oriented(TopAbs_FORWARD));
    const TopoDS_Wire outer = BRepTools::OuterWire(k);
    TopoDS_Face       nk    = TopoDS::Face(k.EmptyCopied());
    BRep_Builder      bb;
    for (TopoDS_Iterator w(k, false, false); w.More(); w.Next())
    {
      const TopoDS_Shape placed = w.Value().Moved(k.Location());
      int                ours = 0, other = 0;
      for (TopExp_Explorer x(placed, TopAbs_EDGE); x.More(); x.Next())
        (bnd.Contains(x.Current()) && !BRep_Tool::IsClosed(TopoDS::Edge(x.Current()), k) ? ours : other)++;
      if (ours > 0 && (other > 0 || placed.IsSame(outer)))
        return false;
      if (ours > 0)
        for (TopExp_Explorer x(placed, TopAbs_EDGE); x.More(); x.Next())
          dropped.Add(x.Current());
      else
        bb.Add(nk, w.Value());
    }
    rs.Replace(k, nk);
    rebuilt.push_back(nk);
  }
  if (dropped.Extent() != bnd.Extent())
    return false;
  for (int i = 1; i <= dm.Extent(); ++i)
    rs.Remove(dm(i));
  const TopoDS_Shape result = rs.Apply(solid);
  if (result.IsNull())
    return false;
  ShapeIMap rf;
  TopExp::MapShapes(result, TopAbs_FACE, rf);
  if (rf.Extent() != fm.Extent() - dm.Extent())
    return false;
  // Closed: every edge used twice, by two faces or as one face's seam (a seam's second pcurve may be missing, which
  // BRep_Tool::IsClosed asks for: the shelled loft's offset wall), save degenerate ones and a face's internal ones.
  NCollection_DataMap<TopoDS_Shape, int, TopTools_ShapeMapHasher> uses;
  for (TopExp_Explorer x(result, TopAbs_EDGE); x.More(); x.Next())
    if (!BRep_Tool::Degenerated(TopoDS::Edge(x.Current())) && x.Current().Orientation() != TopAbs_INTERNAL &&
        x.Current().Orientation() != TopAbs_EXTERNAL)
    {
      int* n = uses.ChangeSeek(x.Current());
      n ? ++*n : (uses.Bind(x.Current(), 1), 0);
    }
  for (NCollection_DataMap<TopoDS_Shape, int, TopTools_ShapeMapHasher>::Iterator it(uses); it.More(); it.Next())
    if (it.Value() != 2)
      return false;
  for (const TopoDS_Face& f : rebuilt)
    if (!BRepCheck_Analyzer(f).IsValid())
      return false;
  hist = new BRepTools_History();
  ShapeIMap em, vm;
  TopExp::MapShapes(solid, TopAbs_EDGE, em);
  TopExp::MapShapes(solid, TopAbs_VERTEX, vm);
  ShapeIMap re, rv;
  TopExp::MapShapes(result, TopAbs_EDGE, re);
  TopExp::MapShapes(result, TopAbs_VERTEX, rv);
  for (int i = 1; i <= fm.Extent(); ++i)
  {
    const TopoDS_Shape v = rs.Value(fm(i));
    if (v.IsNull() || dm.Contains(fm(i)))
      hist->Remove(fm(i));
    else if (!v.IsSame(fm(i)))
      hist->AddModified(fm(i), v);
  }
  for (int i = 1; i <= em.Extent(); ++i)
    if (!re.Contains(em(i)))
      hist->Remove(em(i));
  for (int i = 1; i <= vm.Extent(); ++i)
    if (!rv.Contains(vm(i)))
      hist->Remove(vm(i));
  out = result;
  return true;
}

static bool delete_prism_rounds(const TopoDS_Shape& solid, const std::vector<TopoDS_Shape>& del, TopoDS_Shape& out, HHist& hist)
{
  if (solid.ShapeType() != TopAbs_SOLID || del.empty())
    return false;
  auto gone = [&](const TopoDS_Shape& f) { return std::any_of(del.begin(), del.end(), [&](const TopoDS_Shape& d) { return d.IsSame(f); }); };
  BRepAdaptor_Surface first(TopoDS::Face(del[0]));
  if (first.GetType() != GeomAbs_Cylinder)
    return false;
  const gp_Dir dir = first.Cylinder().Axis().Direction();
  ShapeIMap fm;
  TopExp::MapShapes(solid, TopAbs_FACE, fm);
  std::vector<TopoDS_Face> caps, extra;
  int                      dels = 0;
  for (int i = 1; i <= fm.Extent(); ++i)
  {
    const TopoDS_Face   f = TopoDS::Face(fm(i));
    BRepAdaptor_Surface a(f);
    const bool          d = gone(f);
    dels += d;
    if (a.GetType() == GeomAbs_Plane && a.Plane().Axis().Direction().IsParallel(dir, 1e-9) && !d)
      caps.push_back(f);
    else if (a.GetType() == GeomAbs_Plane && std::abs(a.Plane().Axis().Direction().Dot(dir)) < 1e-9 && !d)
      continue;
    else if (a.GetType() == GeomAbs_Cylinder && a.Cylinder().Axis().Direction().IsParallel(dir, 1e-9))
      continue;
    else if (d)
      return false;
    else
      extra.push_back(f);
  }
  if (caps.size() != 2 || dels != (int)del.size())
    return false;
  for (const TopoDS_Face& c : caps)
  {
    int wires = 0;
    for (TopExp_Explorer w(c, TopAbs_WIRE); w.More(); w.Next())
      ++wires;
    if (wires != 1)
      return false;
  }
  const gp_Pln p0 = BRepAdaptor_Surface(caps[0]).Plane(), p1 = BRepAdaptor_Surface(caps[1]).Plane();
  ShapeAncMap ef;
  TopExp::MapShapesAndAncestors(solid, TopAbs_EDGE, TopAbs_FACE, ef);
  // Other faces (a hole through a side wall) stay as they are: clear of the caps, the rounds and the corners they leave.
  std::vector<Bnd_Box> extra_box;
  for (const TopoDS_Face& f : extra)
  {
    for (TopExp_Explorer x(f, TopAbs_EDGE); x.More(); x.Next())
      for (const TopoDS_Shape& g : ef.FindFromKey(x.Current()))
        if (gone(g) || g.IsSame(caps[0]) || g.IsSame(caps[1]))
          return false;
    extra_box.emplace_back();
    BRepBndLib::Add(f, extra_box.back(), false);
  }
  // The outline: cap 0's edges in order, each with the side face along it, in the cap's plane coordinates.
  struct Seg
  {
    TopoDS_Edge e;
    TopoDS_Face side;
    bool        gone;
    gp_Pnt2d    a, b, m;
    bool        line;
    gp_Circ2d   circ;
    bool        ccw;
  };
  auto flat = [&](const gp_Pnt& p) {
    double x, y;
    ElSLib::Parameters(p0, p, x, y);
    return gp_Pnt2d(x, y);
  };
  const double two_pi = 2 * M_PI;
  auto turn = [&](const Seg& s, const gp_Pnt2d& from, const gp_Pnt2d& to) {
    const double t0 = ElCLib::Parameter(s.circ, from), t1 = ElCLib::Parameter(s.circ, to);
    return std::fmod((s.ccw ? t1 - t0 : t0 - t1) + 2 * two_pi, two_pi);
  };
  std::vector<Seg> segs;
  for (BRepTools_WireExplorer ex(BRepTools::OuterWire(caps[0]), caps[0]); ex.More(); ex.Next())
  {
    const TopoDS_Edge& e = ex.Current();
    const int          k = ef.FindIndex(e);
    if (k == 0 || ef(k).Extent() != 2)
      return false;
    Seg sg;
    sg.e = e;
    for (const TopoDS_Shape& f : ef(k))
      if (!f.IsSame(caps[0]))
        sg.side = TopoDS::Face(f);
    sg.gone = gone(sg.side);
    TopoDS_Vertex va, vb;
    TopExp::Vertices(e, va, vb, true);
    sg.a = flat(BRep_Tool::Pnt(va));
    sg.b = flat(BRep_Tool::Pnt(vb));
    BRepAdaptor_Curve c(e);
    sg.m    = flat(c.Value(0.5 * (c.FirstParameter() + c.LastParameter())));
    sg.line = c.GetType() == GeomAbs_Line;
    sg.ccw  = true;
    if (!sg.line)
    {
      if (c.GetType() != GeomAbs_Circle)
        return false;
      const gp_Circ cc = c.Circle();
      sg.circ          = gp_Circ2d(gp_Ax2d(flat(cc.Location()), gp_Dir2d(1, 0)), cc.Radius());
      const double ab = turn(sg, sg.a, sg.b), am = turn(sg, sg.a, sg.m);
      sg.ccw          = am < ab;
    }
    segs.push_back(sg);
  }
  const int n = (int)segs.size();
  if (n != fm.Extent() - 2 - (int)extra.size() || n - dels < 3)
    return false;
  for (int i = 0; i < n; ++i)
    for (int j = i + 1; j < n; ++j)
      if (segs[i].side.IsSame(segs[j].side))
        return false;
  // Where two neighbours run on meet: of their crossings, the one nearest the round between them.
  auto meet = [&](const Seg& p, const Seg& q, const gp_Pnt2d& by, gp_Pnt2d& x) {
    std::vector<gp_Pnt2d> xs;
    auto on_line = [](const Seg& s, std::vector<gp_Pnt2d>& out, const Seg& c) {
      const gp_Vec2d u(s.a, s.b);
      const gp_Vec2d w(c.circ.Location(), s.a);
      const double   A = u.SquareMagnitude(), B = 2 * u.Dot(w), C = w.SquareMagnitude() - c.circ.Radius() * c.circ.Radius();
      const double   D = B * B - 4 * A * C;
      if (A <= 0 || D < 0)
        return;
      for (int sgn : {-1, 1})
        out.push_back(s.a.Translated(u * ((-B + sgn * std::sqrt(D)) / (2 * A))));
    };
    if (p.line && q.line)
    {
      const gp_Vec2d u(p.a, p.b), v(q.a, q.b), w(p.a, q.a);
      const double   c = u.Crossed(v);
      if (std::abs(c) < 1e-9 * u.Magnitude() * v.Magnitude())
        return false;
      xs.push_back(p.a.Translated(u * (w.Crossed(v) / c)));
    }
    else if (p.line || q.line)
      on_line(p.line ? p : q, xs, p.line ? q : p);
    else
    {
      const gp_Pnt2d c0 = p.circ.Location(), c1 = q.circ.Location();
      const double   r0 = p.circ.Radius(), r1 = q.circ.Radius(), d = c0.Distance(c1);
      if (d < 1e-12)
        return false;
      const double a = (d * d + r0 * r0 - r1 * r1) / (2 * d), h2 = r0 * r0 - a * a;
      if (h2 < 0)
        return false;
      const gp_Vec2d e(c0, c1);
      const gp_Pnt2d mid = c0.Translated(e * (a / d));
      const gp_Vec2d perp(-e.Y() / d, e.X() / d);
      for (int sgn : {-1, 1})
        xs.push_back(mid.Translated(perp * (sgn * std::sqrt(h2))));
    }
    if (xs.empty())
      return false;
    x = *std::min_element(xs.begin(), xs.end(), [&](const gp_Pnt2d& a, const gp_Pnt2d& b) { return a.Distance(by) < b.Distance(by); });
    return true;
  };
  // A neighbour only grows: a line past its end, an arc turning further.
  const double tol = 1e-7;
  auto grows = [&](const Seg& s, const gp_Pnt2d& from, const gp_Pnt2d& to) {
    if (s.line)
    {
      const gp_Vec2d u(s.a, s.b);
      return gp_Vec2d(s.a, to).Dot(u) >= u.SquareMagnitude() - tol * u.Magnitude() &&
             gp_Vec2d(s.a, from).Dot(u) <= tol * u.Magnitude();
    }
    const double was = turn(s, s.a, s.b), now = turn(s, from, to);
    return now >= was - tol / s.circ.Radius() && now < two_pi - 1e-6;
  };
  std::vector<gp_Pnt2d> start(n), end(n);
  for (int i = 0; i < n; ++i)
    start[i] = segs[i].a, end[i] = segs[i].b;
  for (int i = 0; i < n; ++i)
  {
    if (!segs[i].gone)
      continue;
    const int ip = (i + n - 1) % n, iq = (i + 1) % n;
    if (segs[ip].gone || segs[iq].gone)
      return false;
    gp_Pnt2d x;
    if (!meet(segs[ip], segs[iq], segs[i].m, x))
      return false;
    end[ip]   = x;
    start[iq] = x;
  }
  for (int i = 0; i < n; ++i)
    if (!segs[i].gone && !grows(segs[i], start[i], end[i]))
      return false;
  // In place, as OCCT's Defeaturing: each round and its cap edges go, its neighbours' cap edges run on along their own
  // curves to the corner, and the two edges it shared with them become one there; every other face, edge and surface
  // is the same as before (a face's plane, an edge's direction are read off them: a mid plane's normal).
  auto lift   = [&](const gp_Pnt2d& q) { return ElSLib::Value(q.X(), q.Y(), p0); };
  auto shared = [](const TopoDS_Shape& a, const TopoDS_Shape& b) {
    for (TopExp_Explorer x(a, TopAbs_EDGE); x.More(); x.Next())
      for (TopExp_Explorer y(b, TopAbs_EDGE); y.More(); y.Next())
        if (x.Current().IsSame(y.Current()))
          return TopoDS::Edge(x.Current().Oriented(TopAbs_FORWARD));
    return TopoDS_Edge();
  };
  const gp_Vec                                         n1(p1.Axis().Direction());
  const double                                         den = gp_Vec(dir).Dot(n1);
  BRepTools_ReShape                                    rs;
  std::vector<TopoDS_Edge>                             fresh;
  std::vector<std::pair<TopoDS_Vertex, TopoDS_Vertex>> moved;
  if (std::abs(den) < 1e-12)
    return false;
  for (int i = 0; i < n; ++i)
  {
    if (!segs[i].gone)
      continue;
    const Seg &r = segs[i], &p = segs[(i + n - 1) % n], &q = segs[(i + 1) % n];
    const gp_Pnt        x0 = lift(end[(i + n - 1) % n]);
    const gp_Pnt        x1 = x0.Translated(gp_Vec(dir) * (gp_Vec(x0, p1.Location()).Dot(n1) / den));
    const TopoDS_Vertex vx[2] = {BRepBuilderAPI_MakeVertex(x0).Vertex(), BRepBuilderAPI_MakeVertex(x1).Vertex()};
    const TopoDS_Edge   pr = shared(p.side, r.side), rq = shared(r.side, q.side);
    if (pr.IsNull() || rq.IsNull())
      return false;
    Bnd_Box wedge;
    BRepBndLib::Add(r.side, wedge, false);
    wedge.Add(x0);
    wedge.Add(x1);
    wedge.Enlarge(tol);
    if (std::any_of(extra_box.begin(), extra_box.end(), [&](const Bnd_Box& b) { return !wedge.IsOut(b); }))
      return false;
    // The corner edge runs as the round's edge with its first neighbour did.
    auto from0 = [&](const TopoDS_Edge& e) {
      const gp_Pnt a = BRep_Tool::Pnt(TopExp::FirstVertex(e));
      return p0.Distance(a) < p1.Distance(a);
    };
    const TopoDS_Edge corner = from0(pr) ? BRepBuilderAPI_MakeEdge(vx[0], vx[1]).Edge() : BRepBuilderAPI_MakeEdge(vx[1], vx[0]).Edge();
    rs.Replace(pr, corner);
    rs.Replace(rq, from0(rq) == from0(pr) ? corner : TopoDS::Edge(corner.Reversed()));
    fresh.push_back(corner);
    for (int c = 0; c < 2; ++c)
    {
      const TopoDS_Edge re = shared(r.side, caps[c]);
      if (re.IsNull())
        return false;
      moved.emplace_back(TopExp::FirstVertex(re), vx[c]);
      moved.emplace_back(TopExp::LastVertex(re), vx[c]);
      rs.Remove(re);
    }
    rs.Remove(r.side);
  }
  // The neighbours' cap edges: their ends at a round moved to its corner, on their own curves.
  auto to = [&](const TopoDS_Vertex& v) {
    for (const auto& [from, x] : moved)
      if (from.IsSame(v))
        return x;
    return TopoDS_Vertex();
  };
  for (int k = 0; k < n; ++k)
  {
    if (segs[k].gone || (!segs[(k + n - 1) % n].gone && !segs[(k + 1) % n].gone))
      continue;
    for (const TopoDS_Face& cap : caps)
    {
      const TopoDS_Edge e = shared(segs[k].side, cap);
      if (e.IsNull())
        return false;
      TopoDS_Vertex a, b;
      TopExp::Vertices(e, a, b);
      const TopoDS_Vertex na = to(a), nb = to(b);
      if (na.IsNull() && nb.IsNull())
        continue;
      double                        f, l;
      const occ::handle<Geom_Curve> crv = BRep_Tool::Curve(e, f, l);
      if (crv.IsNull())
        return false;
      auto at = [&](const TopoDS_Vertex& v, double near_to, int way) {
        GeomAPI_ProjectPointOnCurve pr(BRep_Tool::Pnt(v), crv);
        if (pr.NbPoints() == 0 || pr.LowerDistance() > tol)
          return std::nan("");
        double u = pr.LowerDistanceParameter();
        if (crv->IsPeriodic())
        {
          const double per = crv->Period();
          while (way > 0 && u < near_to - 1e-9)
            u += per;
          while (way < 0 && u > near_to + 1e-9)
            u -= per;
        }
        return u;
      };
      const double nf = na.IsNull() ? f : at(na, f, -1), nl = nb.IsNull() ? l : at(nb, l, 1);
      if (!(nf <= f + 1e-9 && nl >= l - 1e-9 && nl > nf))
        return false;
      BRepBuilderAPI_MakeEdge me(crv, na.IsNull() ? a : na, nb.IsNull() ? b : nb, nf, nl);
      if (!me.IsDone())
        return false;
      rs.Replace(e, me.Edge());
      fresh.push_back(me.Edge());
    }
  }
  TopoDS_Shape result = rs.Apply(solid);
  ShapeFix_Edge fix;
  for (TopExp_Explorer fx(result, TopAbs_FACE); fx.More(); fx.Next())
    for (TopExp_Explorer ex(fx.Current(), TopAbs_EDGE); ex.More(); ex.Next())
    {
      const TopoDS_Edge& e = TopoDS::Edge(ex.Current());
      if (std::none_of(fresh.begin(), fresh.end(), [&](const TopoDS_Edge& g) { return g.IsSame(e); }))
        continue;
      double f, l;
      if (BRep_Tool::CurveOnSurface(e, TopoDS::Face(fx.Current()), f, l).IsNull())
      {
        fix.FixAddPCurve(e, TopoDS::Face(fx.Current()), false, tol);
        if (fix.Status(ShapeExtend_FAIL))
          return false;
      }
    }
  for (const TopoDS_Edge& e : fresh)
    fix.FixSameParameter(e);
  ShapeIMap rm;
  TopExp::MapShapes(result, TopAbs_FACE, rm);
  GProp_GProps g;
  BRepGProp::VolumeProperties(result, g);
  if (result.IsNull() || rm.Extent() != fm.Extent() - dels || g.Mass() <= 0 || !BRepCheck_Analyzer(result).IsValid())
    return false;
  hist = new BRepTools_History();
  ShapeIMap em;
  TopExp::MapShapes(solid, TopAbs_EDGE, em);
  for (const ShapeIMap* m : {&fm, &em})
    for (int i = 1; i <= m->Extent(); ++i)
    {
      const TopoDS_Shape v = rs.Value((*m)(i));
      if (v.IsNull())
        hist->Remove((*m)(i));
      else if (!v.IsSame((*m)(i)))
        hist->AddModified((*m)(i), v);
    }
  out = result;
  return true;
}

// OCCT's defeature of one feature bounded by work (its break hook's and progress checks): a feature it can only
// remove past it (none in the model suites) is kept, as OCCT keeps one it can't remove (c2-impeller-loft's Delete face
// 2 on stand-in faces: 1.55 M steps, 9 s, trimming a chamfer's corner patches run on far past themselves, then not
// removed; the other face's removal 274 K).
constexpr uint64_t DEFEATURE_WORK = 300000;
thread_local uint64_t t_defeature_work = 0;

// The faces to delete in OCCT's features (faces joined by edges), one group each where no two share a neighbour (each
// removed on its own, bounded, as OCCT removes them one by one); else all in one.
static std::vector<std::vector<TopoDS_Shape>> defeature_groups(const TopoDS_Shape& body, const std::vector<TopoDS_Shape>& del)
{
  ShapeAncMap ef;
  TopExp::MapShapesAndAncestors(body, TopAbs_EDGE, TopAbs_FACE, ef);
  std::vector<int> group(del.size(), -1);
  int              n = 0;
  auto             touch = [&](const TopoDS_Shape& a, const TopoDS_Shape& b) {
    for (TopExp_Explorer x(a, TopAbs_EDGE); x.More(); x.Next())
      for (const TopoDS_Shape& f : ef.FindFromKey(x.Current()))
        if (f.IsSame(b))
          return true;
    return false;
  };
  for (size_t i = 0; i < del.size(); ++i)
  {
    if (group[i] >= 0)
      continue;
    std::vector<size_t> todo{i};
    group[i] = n;
    while (!todo.empty())
    {
      const size_t k = todo.back();
      todo.pop_back();
      for (size_t j = 0; j < del.size(); ++j)
        if (group[j] < 0 && touch(del[k], del[j]))
        {
          group[j] = n;
          todo.push_back(j);
        }
    }
    ++n;
  }
  std::vector<std::vector<TopoDS_Shape>> out((size_t)n);
  for (size_t i = 0; i < del.size(); ++i)
    out[(size_t)group[i]].push_back(del[i]);
  // Each group's faces and their neighbours: apart, or all in one.
  std::vector<ShapeIMap> around(out.size());
  for (size_t g = 0; g < out.size(); ++g)
    for (const TopoDS_Shape& f : out[g])
    {
      around[g].Add(f);
      for (TopExp_Explorer x(f, TopAbs_EDGE); x.More(); x.Next())
        for (const TopoDS_Shape& o : ef.FindFromKey(x.Current()))
          around[g].Add(o);
    }
  for (size_t g = 0; g < out.size(); ++g)
    for (size_t h = g + 1; h < out.size(); ++h)
      for (int i = 1; i <= around[g].Extent(); ++i)
        if (around[h].Contains(around[g](i)))
          return {del};
  return out;
}

// Faces deleted from the edge between two planes, the only faces they meet (a boss or a notch on a part's edge:
// c2-impeller-loft's Delete face 2, a D-shaped tab on a flange's edge, 140-190 ms in OCCT's defeature): each plane's
// run of edges with them, between the same two vertices on the planes' line, becomes one straight edge, taking in the
// planes' edges on that line at a vertex left with no other, as OCCT's defeature heals it. False where any other face
// comes near the deleted ones.
static bool delete_edge_feature(const TopoDS_Shape& solid, const std::vector<TopoDS_Shape>& del, TopoDS_Shape& out, HHist& hist)
{
  if (solid.ShapeType() != TopAbs_SOLID || del.empty() || !solid.Location().IsIdentity())
    return false;
  int shells = 0;
  for (TopExp_Explorer x(solid, TopAbs_SHELL); x.More(); x.Next())
    ++shells;
  if (shells != 1)
    return false;
  ShapeIMap fm, dm;
  TopExp::MapShapes(solid, TopAbs_FACE, fm);
  for (const TopoDS_Shape& f : del)
    dm.Add(f);
  if (dm.Extent() >= fm.Extent())
    return false;
  ShapeAncMap ef, ve;
  TopExp::MapShapesAndUniqueAncestors(solid, TopAbs_EDGE, TopAbs_FACE, ef);
  TopExp::MapShapesAndUniqueAncestors(solid, TopAbs_VERTEX, TopAbs_EDGE, ve);
  ShapeIMap bnd, kept, inner;
  for (int i = 1; i <= dm.Extent(); ++i)
    for (TopExp_Explorer x(dm(i), TopAbs_EDGE); x.More(); x.Next())
    {
      inner.Add(x.Current());
      const int k = ef.FindIndex(x.Current());
      if (k == 0)
        return false;
      for (const TopoDS_Shape& f : ef(k))
        if (!dm.Contains(f))
        {
          bnd.Add(x.Current());
          kept.Add(f);
        }
    }
  if (kept.Extent() != 2)
    return false;
  const TopoDS_Face fa = TopoDS::Face(kept(1).Oriented(TopAbs_FORWARD)), fb = TopoDS::Face(kept(2).Oriented(TopAbs_FORWARD));
  {
    BRepAdaptor_Surface sa(fa, false), sb(fb, false);
    if (sa.GetType() != GeomAbs_Plane || sb.GetType() != GeomAbs_Plane)
      return false;
    if (sa.Plane().Axis().Direction().IsParallel(sb.Plane().Axis().Direction(), 1e-6))
      return false;
  }
  // Each face's one wire with marked edges, in order, the marked ones one run: its first edge's index, its length and
  // the vertices it starts and ends at.
  struct Run
  {
    TopoDS_Wire                    wire;
    std::vector<TopoDS_Edge>       edges;
    std::vector<TopoDS_Vertex>     starts;
    size_t                         first = 0, n = 0;
    TopoDS_Vertex                  from, to;
  };
  auto run_of = [&](const TopoDS_Face& f, const ShapeIMap& marked, Run& r) {
    r = Run{};
    for (TopExp_Explorer w(f, TopAbs_WIRE); w.More(); w.Next())
    {
      int total = 0, ours = 0;
      for (TopExp_Explorer x(w.Current(), TopAbs_EDGE); x.More(); x.Next())
        (marked.Contains(x.Current()) ? ours : total)++;
      if (ours == 0)
        continue;
      if (!r.wire.IsNull())
        return false;
      r.wire = TopoDS::Wire(w.Current());
      for (BRepTools_WireExplorer x(r.wire, f); x.More(); x.Next())
      {
        r.edges.push_back(x.Current());
        r.starts.push_back(x.CurrentVertex());
      }
      if ((int)r.edges.size() != total + ours)
        return false;
    }
    const size_t m = r.edges.size();
    if (m == 0)
      return false;
    int heads = 0;
    for (size_t i = 0; i < m; ++i)
      if (marked.Contains(r.edges[i]) && !marked.Contains(r.edges[(i + m - 1) % m]))
      {
        ++heads;
        r.first = i;
      }
    if (heads != 1)
      return false;
    while (r.n < m && marked.Contains(r.edges[(r.first + r.n) % m]))
      ++r.n;
    if (r.n == m)
      return false;
    r.from = r.starts[r.first];
    r.to   = r.starts[(r.first + r.n) % m];
    return !r.from.IsSame(r.to);
  };
  Run  ra, rb;
  auto ends_meet = [&] { return (ra.from.IsSame(rb.to) && ra.to.IsSame(rb.from)) || (ra.from.IsSame(rb.from) && ra.to.IsSame(rb.to)); };
  if (!run_of(fa, bnd, ra) || !run_of(fb, bnd, rb) || !ends_meet())
    return false;
  // A vertex at a run's end left with one edge, a line between the two planes, goes, the line taken in.
  ShapeIMap gone = bnd;
  for (const TopoDS_Vertex& v : {ra.from, ra.to})
  {
    TopoDS_Shape other;
    int          others = 0;
    for (const TopoDS_Shape& e : ve.FindFromKey(v))
      if (!inner.Contains(e))
      {
        other = e;
        ++others;
      }
    if (others != 1 || gone.Contains(other) || BRepAdaptor_Curve(TopoDS::Edge(other)).GetType() != GeomAbs_Line)
      continue;
    const NCollection_List<TopoDS_Shape>& on = ef.FindFromKey(other);
    if (on.Extent() == 2 && kept.Contains(on.First()) && kept.Contains(on.Last()) && !on.First().IsSame(on.Last()))
      gone.Add(other);
  }
  if (gone.Extent() != bnd.Extent() && (!run_of(fa, gone, ra) || !run_of(fb, gone, rb) || !ends_meet()))
    return false;
  // Nothing else within the deleted faces' box, which holds what they and the new edge enclose.
  {
    Bnd_Box db;
    for (int i = 1; i <= dm.Extent(); ++i)
      BRepBndLib::Add(dm(i), db, false);
    double x0, y0, z0, x1, y1, z1;
    db.Get(x0, y0, z0, x1, y1, z1);
    const double e = 1e-5;
    if (x1 - x0 <= 2 * e || y1 - y0 <= 2 * e || z1 - z0 <= 2 * e)
      return false;
    Bnd_Box in;
    in.Update(x0 + e, y0 + e, z0 + e, x1 - e, y1 - e, z1 - e);
    for (int i = 1; i <= fm.Extent(); ++i)
    {
      if (dm.Contains(fm(i)) || kept.Contains(fm(i)))
        continue;
      Bnd_Box b;
      BRepBndLib::Add(fm(i), b, false);
      if (b.IsOut(in))
        continue;
      // (The coarse box takes in a free-form face's poles.)
      Bnd_Box t;
      BRepBndLib::AddOptimal(fm(i), t, false, false);
      if (!t.IsOut(in))
        return false;
    }
  }
  const gp_Pnt pc = BRep_Tool::Pnt(ra.from), pd = BRep_Tool::Pnt(ra.to);
  const double len = pc.Distance(pd);
  if (len < 1e-6)
    return false;
  BRep_Builder bb;
  TopoDS_Edge  ne;
  bb.MakeEdge(ne, new Geom_Line(pc, gp_Dir(gp_Vec(pc, pd))), std::max({BRep_Tool::Tolerance(ra.from), BRep_Tool::Tolerance(ra.to), 1e-7}));
  bb.Add(ne, ra.from.Oriented(TopAbs_FORWARD));
  bb.Add(ne, ra.to.Oriented(TopAbs_REVERSED));
  bb.Range(ne, 0.0, len);
  BRepTools_ReShape        rs;
  std::vector<TopoDS_Face> rebuilt;
  const std::pair<const TopoDS_Face*, const Run*> sides[] = {{&fa, &ra}, {&fb, &rb}};
  for (const auto& [kp, rp] : sides)
  {
    const TopoDS_Face& k = *kp;
    const Run&         r = *rp;
    TopoDS_Wire nw;
    bb.MakeWire(nw);
    bb.Add(nw, r.from.IsSame(ra.from) ? ne : TopoDS::Edge(ne.Reversed()));
    const size_t m = r.edges.size();
    for (size_t i = 0; i + r.n < m; ++i)
      bb.Add(nw, r.edges[(r.first + r.n + i) % m]);
    nw.Closed(true);
    TopoDS_Face nk = TopoDS::Face(k.EmptyCopied());
    for (TopoDS_Iterator w(k, false, false); w.More(); w.Next())
      bb.Add(nk, w.Value().Moved(k.Location()).IsSame(r.wire) ? nw.Moved(k.Location().Inverted()) : w.Value());
    BRepLib::BuildPCurveForEdgeOnPlane(ne, nk);
    rs.Replace(k, nk);
    rebuilt.push_back(nk);
  }
  for (int i = 1; i <= dm.Extent(); ++i)
    rs.Remove(dm(i));
  const TopoDS_Shape result = rs.Apply(solid);
  if (result.IsNull())
    return false;
  ShapeIMap rf;
  TopExp::MapShapes(result, TopAbs_FACE, rf);
  if (rf.Extent() != fm.Extent() - dm.Extent())
    return false;
  NCollection_DataMap<TopoDS_Shape, int, TopTools_ShapeMapHasher> uses;
  for (TopExp_Explorer x(result, TopAbs_EDGE); x.More(); x.Next())
    if (!BRep_Tool::Degenerated(TopoDS::Edge(x.Current())) && x.Current().Orientation() != TopAbs_INTERNAL &&
        x.Current().Orientation() != TopAbs_EXTERNAL)
    {
      int* n = uses.ChangeSeek(x.Current());
      n ? ++*n : (uses.Bind(x.Current(), 1), 0);
    }
  for (NCollection_DataMap<TopoDS_Shape, int, TopTools_ShapeMapHasher>::Iterator it(uses); it.More(); it.Next())
    if (it.Value() != 2)
      return false;
  for (const TopoDS_Face& f : rebuilt)
    if (!BRepCheck_Analyzer(f).IsValid())
      return false;
  hist = new BRepTools_History();
  ShapeIMap em, vm, re, rv;
  TopExp::MapShapes(solid, TopAbs_EDGE, em);
  TopExp::MapShapes(solid, TopAbs_VERTEX, vm);
  TopExp::MapShapes(result, TopAbs_EDGE, re);
  TopExp::MapShapes(result, TopAbs_VERTEX, rv);
  for (int i = 1; i <= fm.Extent(); ++i)
  {
    const TopoDS_Shape v = rs.Value(fm(i));
    if (v.IsNull() || dm.Contains(fm(i)))
      hist->Remove(fm(i));
    else if (!v.IsSame(fm(i)))
      hist->AddModified(fm(i), v);
  }
  for (int i = 1; i <= em.Extent(); ++i)
  {
    if (re.Contains(em(i)))
      continue;
    if (gone.Contains(em(i)) && !bnd.Contains(em(i)))
      hist->AddModified(em(i), ne);
    else
      hist->Remove(em(i));
  }
  for (int i = 1; i <= vm.Extent(); ++i)
    if (!rv.Contains(vm(i)))
      hist->Remove(vm(i));
  out = result;
  return true;
}

bool delete_onto_neighbours(const TopoDS_Shape& solid, const std::vector<TopoDS_Shape>& del, TopoDS_Shape& out, HHist& hist,
                            std::vector<TopoDS_Shape>& rest);

static OpOut op_defeature_unbudgeted(const OcShape& s, const OcShapeList& faces)
{
  require_non_null(s.shape, "shape");
  if (faces.items.empty())
    fail_invalid("delete face needs at least one face");
  check_faces_in(s.shape, faces.items);
  dump_op("defeature", s.shape, faces.items, "defeature");
  {
    TopoDS_Shape prism;
    HHist        ph;
    if (!std::getenv("NOSHAPE_DEFEATURE_OCCT") &&
        (delete_inner_loops(s.shape, faces.items, prism, ph) || delete_prism_rounds(s.shape, faces.items, prism, ph) ||
         delete_edge_feature(s.shape, faces.items, prism, ph)))
    {
      std::vector<TopoDS_Shape> args{s.shape};
      return make_result(args, prism, ph.get());
    }
  }
  // On a copy: OCCT's Defeaturing raises its input's tolerances in place, and the input is the part as an earlier
  // feature left it (c2-impeller-loft's Delete face 2, run twice on one input: valid, then invalid).
  BRepBuilderAPI_Copy       cp(s.shape, true, false);
  HHist                     ch = history_of({s.shape}, cp);
  const TopoDS_Shape        in = cp.Shape();
  std::vector<TopoDS_Shape> del;
  for (const TopoDS_Shape& f : faces.items)
    del.push_back(cp.ModifiedShape(f));
  std::vector<TopoDS_Shape> args{s.shape};
  // Each feature removed on its own, its faces' images in the shape so far.
  TopoDS_Shape cur    = in;
  HHist        steps;
  bool         unable = false;
  // Faces deleted onto a neighbour first; the others by OCCT.
  std::vector<TopoDS_Shape> left = del;
  {
    TopoDS_Shape              onto;
    HHist                     oh;
    std::vector<TopoDS_Shape> rest;
    if (delete_onto_neighbours(in, del, onto, oh, rest))
    {
      if (rest.empty())
      {
        merge_into(ch, oh);
        return make_result(args, onto, ch.get());
      }
      cur   = onto;
      steps = oh;
      left  = rest;
    }
  }
  for (const std::vector<TopoDS_Shape>& group : defeature_groups(in, left))
  {
    ShapeIMap now;
    TopExp::MapShapes(cur, TopAbs_FACE, now);
    std::vector<TopoDS_Shape> faces_now;
    for (const TopoDS_Shape& f : group)
    {
      if (now.Contains(f))
        faces_now.push_back(f);
      else if (!steps.IsNull())
        for (const TopoDS_Shape& m : steps->Modified(f))
          faces_now.push_back(m);
    }
    BRepAlgoAPI_Defeaturing mk;
    mk.SetShape(cur);
    mk.AddFacesToRemove(to_list(faces_now));
    // On this thread, so its CPU budget (run_budgeted) and work bound count the work: in parallel the caller only
    // waits and its budget never ran out (qa DRAFT-HANG: 623 s in one call).
    mk.SetRunParallel(false);
    mk.SetToFillHistory(true);
    bool spent = false;
    {
      const double     t0 = steady_seconds();
      const ScopedWork work(t_defeature_work != 0 ? t_defeature_work : DEFEATURE_WORK);
      try
      {
        mk.Build(new_cancel_indicator()->Start());
      }
      catch (const Standard_Failure&)
      {
        if (!work.w.hit)
          throw;
      }
      if (std::getenv("NOSHAPE_WORK_TRACE"))
        std::fprintf(stderr, "work: defeature %llu steps in %.0f ms%s\n", (unsigned long long)work.w.used, 1e3 * (steady_seconds() - t0), work.w.hit ? " (spent)" : "");
      spent = work.w.hit;
    }
    if (std::getenv("NOSHAPE_DEFEATURE_DEBUG"))
    {
      std::fprintf(stderr, "defeature: done %d errors %d warnings %d\n", (int)mk.IsDone(), (int)mk.HasErrors(), (int)mk.HasWarnings());
      mk.DumpWarnings(std::cerr);
      mk.DumpErrors(std::cerr);
    }
    if (spent)
    {
      unable = true;
      continue;
    }
    if (!mk.IsDone() || mk.HasErrors())
      fail_op("delete face failed: " + algo_errors(mk));
    unable = unable || mk.HasWarning(STANDARD_TYPE(BOPAlgo_AlertUnableToRemoveTheFeature));
    merge_into(steps, history_of({cur}, mk));
    cur = mk.Shape();
  }
  // Not removed: the region the faces enclose, taken away or filled in.
  if (unable)
    if (auto by = defeature_by_region(in, del))
    {
      merge_into(ch, by->second);
      return make_result(args, by->first, ch.get());
    }
  if (!steps.IsNull())
    merge_into(ch, steps);
  return make_result(args, cur, ch.get());
}

OpOut op_defeature(const OcShape& s, const OcShapeList& faces)
{
  OpOut out;
  // A blend's budget: a third of it (10 s) decided a Draft's fallback by the machine's speed (DRAFT-NONDETERMINISTIC:
  // qa's cli-draft-hang2 deletes three faces in 4.5 s on vibe5, 12 s on a Skylake or under load).
  const int r = run_budgeted(blend_budget_seconds(), [&] { out = op_defeature_unbudgeted(s, faces); });
  if (r == 1)
    fail_op("delete faces took too long");
  if (r == 2)
    fail_op("cancelled");
  return out;
}

// A prism's side faces offset by one distance: two plane caps square to one direction, kept, every other face (a
// plane along it, a cylinder about an axis along it) offset. The cap's outline offset in its plane (lines and arcs
// stay lines and arcs, tangent ones tangent), extruded to the other cap; each face Modified to its offset. OCCT's
// MakeOffset puts a vertex where two tangent faces meet a kept one at its tangent offsets' ill-conditioned
// crossing, and a short face between tangent rounds lost its ends there (cf-lighten's tool: a 0.79 mm strip
// between two rounds, live's 0.8 mm edges); false where the shape isn't such a prism.
static bool offset_prism_sides(const TopoDS_Shape& solid, const std::vector<TopoDS_Shape>& offset, double d, TopoDS_Shape& out,
                               HHist& hist)
{
  ShapeIMap fm;
  TopExp::MapShapes(solid, TopAbs_FACE, fm);
  std::vector<TopoDS_Face> caps;
  for (int i = 1; i <= fm.Extent(); ++i)
  {
    const bool moved = std::any_of(offset.begin(), offset.end(), [&](const TopoDS_Shape& f) { return f.IsSame(fm(i)); });
    if (!moved)
      caps.push_back(TopoDS::Face(fm(i)));
  }
  if (caps.size() != 2 || (int)offset.size() + 2 != fm.Extent())
    return false;
  BRepAdaptor_Surface c0(caps[0]), c1(caps[1]);
  if (c0.GetType() != GeomAbs_Plane || c1.GetType() != GeomAbs_Plane)
    return false;
  const gp_Pln p0 = c0.Plane(), p1 = c1.Plane();
  const gp_Dir dir = p0.Axis().Direction();
  if (!dir.IsParallel(p1.Axis().Direction(), 1e-9))
    return false;
  // The sides: planes along the direction, cylinders about axes along it.
  for (const TopoDS_Shape& f : offset)
  {
    BRepAdaptor_Surface a(TopoDS::Face(f));
    if (a.GetType() == GeomAbs_Plane && std::abs(a.Plane().Axis().Direction().Dot(dir)) < 1e-9)
      continue;
    if (a.GetType() == GeomAbs_Cylinder && a.Cylinder().Axis().Direction().IsParallel(dir, 1e-9))
      continue;
    return false;
  }
  // One outline (no holes in the cap).
  int wires = 0;
  for (TopExp_Explorer w(caps[0], TopAbs_WIRE); w.More(); w.Next())
    ++wires;
  if (wires != 1)
    return false;
  GProp_GProps g0;
  BRepGProp::SurfaceProperties(caps[0], g0);
  BRepOffsetAPI_MakeOffset mo(caps[0], GeomAbs_Intersection);
  mo.Perform(d);
  if (!mo.IsDone())
    return false;
  TopoDS_Wire wire;
  int n = 0;
  for (TopExp_Explorer w(mo.Shape(), TopAbs_WIRE); w.More(); w.Next(), ++n)
    wire = TopoDS::Wire(w.Current());
  if (n != 1)
    return false;
  BRepBuilderAPI_MakeFace mf(p0, wire, true);
  if (!mf.IsDone())
    return false;
  TopoDS_Face base = mf.Face();
  // (The outline grows outwards for a positive offset: the face's area says which way it went.)
  GProp_GProps g;
  BRepGProp::SurfaceProperties(base, g);
  if ((g.Mass() - g0.Mass()) * d < 0)
    return false;
  const gp_Vec along(dir.XYZ() * (gp_Vec(p0.Location(), p1.Location()).Dot(gp_Vec(dir))));
  BRepPrimAPI_MakePrism prism(base, along);
  if (!prism.IsDone())
    return false;
  TopoDS_Shape result = prism.Shape();
  ShapeIMap rm;
  TopExp::MapShapes(result, TopAbs_FACE, rm);
  if (rm.Extent() != fm.Extent() || !BRepCheck_Analyzer(result).IsValid())
    return false;
  // Each face to its image: a cap to the face on its plane, a side to the face on its offset surface.
  const double tol = 1e-7 + 1e-9 * std::abs(d);
  auto image = [&](const TopoDS_Face& f) -> TopoDS_Shape {
    BRepAdaptor_Surface a(f);
    const bool cap = f.IsSame(caps[0]) || f.IsSame(caps[1]);
    for (int i = 1; i <= rm.Extent(); ++i)
    {
      BRepAdaptor_Surface b(TopoDS::Face(rm(i)));
      if (a.GetType() != b.GetType())
        continue;
      if (a.GetType() == GeomAbs_Plane)
      {
        const gp_Pln pa = a.Plane(), pb = b.Plane();
        if (!pa.Axis().Direction().IsParallel(pb.Axis().Direction(), 1e-9))
          continue;
        const double gap = std::abs(pa.Distance(pb.Location()));
        if (std::abs(gap - (cap ? 0.0 : std::abs(d))) <= tol)
        {
          // (A side's image lies on its outward side for a positive offset: two parallel sides d apart are told
          // apart by the cap-plane point of the image.)
          if (!cap)
          {
            gp_Dir nf = pa.Axis().Direction();
            if (f.Orientation() == TopAbs_REVERSED)
              nf.Reverse();
            if (gp_Vec(pa.Location(), pb.Location()).Dot(gp_Vec(nf)) * d < 0)
              continue;
          }
          return rm(i);
        }
      }
      else if (a.GetType() == GeomAbs_Cylinder)
      {
        const gp_Cylinder ca = a.Cylinder(), cb = b.Cylinder();
        if (gp_Lin(ca.Axis()).Distance(cb.Location()) <= tol && std::abs(std::abs(cb.Radius() - ca.Radius()) - std::abs(d)) <= tol)
          return rm(i);
      }
    }
    return TopoDS_Shape();
  };
  hist = new BRepTools_History();
  for (int i = 1; i <= fm.Extent(); ++i)
  {
    TopoDS_Shape img = image(TopoDS::Face(fm(i)));
    if (img.IsNull())
      return false;
    hist->AddModified(fm(i), img);
  }
  out = result;
  return true;
}

// A variable round's tool along a straight edge between two planes, exact: the round S(s, t) = a + d s + r(s) Q(t),
// Q the unit section (the rational quadratic from tan(half) u0 round the corner to tan(half) u1, middle weight
// cos(half)) and r(s) the law's cubic B-spline (`knots` / `mults` distinct, `radii` its poles, `along` their Greville
// places in s), so its poles are a + d s_i + r_i Q_j; with the two faces' bands from the edge to it and the two end
// sections, sewn into a solid.
OpOut op_round_tool(P3 a, P3 d, P3 u0, P3 u1, double half, rust::Slice<const double> knots, rust::Slice<const int32_t> mults,
                    rust::Slice<const double> radii, rust::Slice<const double> along)
{
  const int n = (int)radii.size();
  if (n < 4 || along.size() != radii.size() || knots.size() != mults.size() || knots.size() < 2 || !(half > 1e-6 && half < M_PI / 2 - 1e-6))
    fail_invalid("round tool: bad law");
  const gp_XYZ A(a.x, a.y, a.z), D(d.x, d.y, d.z), U0(u0.x, u0.y, u0.z), U1(u1.x, u1.y, u1.z);
  const gp_XYZ Q[3] = {U0 * std::tan(half), gp_XYZ(0, 0, 0), U1 * std::tan(half)};
  NCollection_Array2<gp_Pnt> poles(1, n, 1, 3);
  NCollection_Array2<double> weights(1, n, 1, 3);
  for (int i = 1; i <= n; ++i)
    for (int j = 1; j <= 3; ++j)
    {
      poles(i, j)   = gp_Pnt(A + D * along[(size_t)i - 1] + Q[j - 1] * radii[(size_t)i - 1]);
      weights(i, j) = j == 2 ? std::cos(half) : 1.0;
    }
  NCollection_Array1<double> uk(1, (int)knots.size());
  NCollection_Array1<int>    um(1, (int)knots.size());
  for (int i = 1; i <= (int)knots.size(); ++i)
  {
    uk(i) = knots[(size_t)i - 1];
    um(i) = mults[(size_t)i - 1];
  }
  NCollection_Array1<double> vk(1, 2);
  NCollection_Array1<int>    vm(1, 2);
  vk(1) = 0;
  vk(2) = 1;
  vm(1) = vm(2) = 3;
  occ::handle<Geom_BSplineSurface> surf = new Geom_BSplineSurface(poles, weights, uk, vk, um, vm, 3, 2);
  const double s0 = uk(1), s1 = uk(uk.Length());
  double       size = 0;
  for (int i = 1; i <= n; ++i)
    size = std::max(size, poles(i, 1).Distance(poles(i, 3)) + std::abs(along[(size_t)i - 1]));
  const double tol = 1e-9 * std::max(size, 1e-3);
  BRepBuilderAPI_MakeFace round(surf, s0, s1, 0, 1, tol);
  if (!round.IsDone())
    fail_op("round tool: no round face");
  const gp_Pnt c0(A + D * s0), c1(A + D * s1);
  const occ::handle<Geom_Curve> side0 = surf->VIso(0), side1 = surf->VIso(1);
  auto seg = [](const gp_Pnt& p, const gp_Pnt& q) { return BRepBuilderAPI_MakeEdge(p, q).Edge(); };
  // A face's band: from the edge out to the round's side on it.
  auto band = [&](const occ::handle<Geom_Curve>& side) {
    const gp_Pnt e0 = side->Value(s0), e1 = side->Value(s1);
    BRepBuilderAPI_MakeWire w;
    w.Add(seg(c0, c1));
    w.Add(seg(c1, e1));
    w.Add(BRepBuilderAPI_MakeEdge(side, s1, s0).Edge());
    w.Add(seg(e0, c0));
    return BRepBuilderAPI_MakeFace(w.Wire(), true).Face();
  };
  // An end: the round's section there, closed by the two faces' lines to the edge.
  auto cap = [&](double s, const gp_Pnt& c) {
    const occ::handle<Geom_Curve> arc = surf->UIso(s);
    BRepBuilderAPI_MakeWire       w;
    w.Add(seg(c, arc->Value(0)));
    w.Add(BRepBuilderAPI_MakeEdge(arc, 0, 1).Edge());
    w.Add(seg(arc->Value(1), c));
    return BRepBuilderAPI_MakeFace(w.Wire(), true).Face();
  };
  BRepBuilderAPI_Sewing sew(1e3 * tol);
  sew.Add(round.Face());
  sew.Add(band(side0));
  sew.Add(band(side1));
  sew.Add(cap(s0, c0));
  sew.Add(cap(s1, c1));
  sew.Perform();
  TopoDS_Shell shell;
  int          shells = 0;
  for (TopExp_Explorer x(sew.SewedShape(), TopAbs_SHELL); x.More(); x.Next(), ++shells)
    shell = TopoDS::Shell(x.Current());
  if (shells != 1 || !BRep_Tool::IsClosed(shell))
    fail_op("round tool: not closed");
  BRepBuilderAPI_MakeSolid ms(shell);
  if (!ms.IsDone())
    fail_op("round tool: no solid");
  TopoDS_Solid solid = ms.Solid();
  BRepLib::OrientClosedSolid(solid);
  std::vector<TopoDS_Shape> args;
  return make_result(args, solid, nullptr);
}

// Moved faces whose neighbours run along their normal (planes square to it, cylinders about axes along it) offset as
// the slab between each and its offset, cut from the solid (inwards) or fused to it (outwards): a plane's prism along
// its normal, a whole cylinder's ring between its two end planes. OCCT's MakeOffset works over the whole part
// (scissor-lift's Move faces: 1 s on 185 faces, some results broken). False where a face isn't such a face, two moved
// faces meet where their slabs leave a corner open (a concave edge cut, a convex one fused), or a slab isn't wholly
// inside the solid (a cut) or outside it (a fuse).
static bool offset_by_slabs(const TopoDS_Shape& solid, const std::vector<TopoDS_Shape>& faces, const std::vector<double>& offs,
                            TopoDS_Shape& out, HHist& hist)
{
  if (solid_count_of(solid) != 1)
    return false;
  ShapeAncMap ef;
  TopExp::MapShapesAndAncestors(solid, TopAbs_EDGE, TopAbs_FACE, ef);
  auto moved = [&](const TopoDS_Shape& f) -> int {
    for (size_t i = 0; i < faces.size(); ++i)
      if (faces[i].IsSame(f))
        return (int)i;
    return -1;
  };
  auto outward = [](const TopoDS_Face& f, const gp_Pln& p) {
    gp_Dir n = p.Position().XDirection().Crossed(p.Position().YDirection());
    return f.Orientation() == TopAbs_REVERSED ? n.Reversed() : n;
  };
  std::vector<TopoDS_Shape> cuts, fuses, tops(faces.size());
  // A moved face's edges and vertices and their copies on its slab's far face.
  std::vector<std::pair<TopoDS_Shape, TopoDS_Shape>> alias;
  for (size_t i = 0; i < faces.size(); ++i)
  {
    const TopoDS_Face f = TopoDS::Face(faces[i]);
    const double      d = offs[i];
    if (std::abs(d) < 1e-12)
      return false;
    BRepAdaptor_Surface a(f);
    if (a.GetType() == GeomAbs_Plane)
    {
      const gp_Dir n = outward(f, a.Plane());
      for (TopExp_Explorer x(f, TopAbs_EDGE); x.More(); x.Next())
      {
        if (BRep_Tool::Degenerated(TopoDS::Edge(x.Current())))
          continue;
        for (const TopoDS_Shape& g : ef.FindFromKey(x.Current()))
        {
          if (g.IsSame(f))
            continue;
          BRepAdaptor_Surface b(TopoDS::Face(g));
          const int j = moved(g);
          if (j >= 0)
          {
            // A moved neighbour: the same offset, a plane, on the side of this one's plane that closes the corner.
            if (offs[j] != d || b.GetType() != GeomAbs_Plane)
              return false;
            GProp_GProps gp;
            BRepGProp::SurfaceProperties(g, gp);
            const double s = gp_Vec(a.Plane().Location(), gp.CentreOfMass()).Dot(gp_Vec(n));
            if (s * d >= 0 || std::abs(s) < 1e-9)
              return false;
            continue;
          }
          if (b.GetType() == GeomAbs_Plane && std::abs(b.Plane().Axis().Direction().Dot(n)) < 1e-9)
            continue;
          if (b.GetType() == GeomAbs_Cylinder && b.Cylinder().Axis().Direction().IsParallel(n, 1e-9))
            continue;
          return false;
        }
      }
      BRepPrimAPI_MakePrism pr(f, gp_Vec(n) * d);
      if (!pr.IsDone())
        return false;
      tops[i] = pr.LastShape();
      for (TopAbs_ShapeEnum k : {TopAbs_EDGE, TopAbs_VERTEX})
        for (TopExp_Explorer x(f, k); x.More(); x.Next())
          alias.emplace_back(x.Current(), pr.LastShape(x.Current()));
      (d < 0 ? cuts : fuses).push_back(pr.Shape());
      continue;
    }
    if (a.GetType() != GeomAbs_Cylinder)
      return false;
    // A whole cylinder between two end planes square to its axis, no other face moved next to it.
    const gp_Cylinder  cy = a.Cylinder();
    const gp_Dir       ax = cy.Axis().Direction();
    std::vector<gp_Circ> ends;
    for (TopExp_Explorer x(f, TopAbs_EDGE); x.More(); x.Next())
    {
      const TopoDS_Edge e = TopoDS::Edge(x.Current());
      if (BRep_Tool::IsClosed(e, f))
        continue;
      BRepAdaptor_Curve c(e);
      if (c.GetType() != GeomAbs_Circle || !BRep_Tool::IsClosed(e))
        return false;
      for (const TopoDS_Shape& g : ef.FindFromKey(e))
      {
        if (g.IsSame(f))
          continue;
        BRepAdaptor_Surface b(TopoDS::Face(g));
        if (moved(g) >= 0 || b.GetType() != GeomAbs_Plane || !b.Plane().Axis().Direction().IsParallel(ax, 1e-9))
          return false;
      }
      ends.push_back(c.Circle());
    }
    if (ends.size() != 2)
      return false;
    const bool   away = cy.Position().Direct() != (f.Orientation() == TopAbs_REVERSED);
    const double r = cy.Radius(), r2 = r + (away ? d : -d);
    if (r2 < 1e-7)
      return false;
    const gp_Vec h(ends[0].Location(), ends[1].Location());
    if (std::abs(h.Dot(gp_Vec(ax))) < 1e-9 || h.Crossed(gp_Vec(ax)).Magnitude() > 1e-9)
      return false;
    const gp_Ax2      base(ends[0].Location(), ax);
    const TopoDS_Edge old_c = BRepBuilderAPI_MakeEdge(gp_Circ(base, r)).Edge();
    const TopoDS_Edge new_c = BRepBuilderAPI_MakeEdge(gp_Circ(base, r2)).Edge();
    const bool        new_out = r2 > r;
    BRepBuilderAPI_MakeFace mf(gp_Pln(base), BRepBuilderAPI_MakeWire(new_out ? new_c : old_c).Wire(), true);
    mf.Add(TopoDS::Wire(BRepBuilderAPI_MakeWire(new_out ? old_c : new_c).Wire().Reversed()));
    if (!mf.IsDone())
      return false;
    BRepPrimAPI_MakePrism pr(mf.Face(), h);
    if (!pr.IsDone())
      return false;
    // (The face's own edge copy in the ring: its generated wall is the offset cylinder.)
    TopoDS_Shape ring_new;
    for (TopExp_Explorer x(mf.Face(), TopAbs_EDGE); x.More(); x.Next())
      if (std::abs(BRepAdaptor_Curve(TopoDS::Edge(x.Current())).Circle().Radius() - r2) < 1e-9 && !pr.Generated(x.Current()).IsEmpty())
        ring_new = pr.Generated(x.Current()).First();
    if (ring_new.IsNull())
      return false;
    tops[i] = ring_new;
    (d < 0 ? cuts : fuses).push_back(pr.Shape());
  }
  auto volume = [](const TopoDS_Shape& s) {
    GProp_GProps g;
    BRepGProp::VolumeProperties(s, g);
    return g.Mass();
  };
  // The slabs' own volume (overlapping ones at a corner fused first).
  auto slabs = [&](const std::vector<TopoDS_Shape>& t) -> double {
    if (t.size() == 1)
      return volume(t[0]);
    BRepAlgoAPI_Fuse fu;
    fu.SetArguments(single(t[0]));
    fu.SetTools(to_list(std::vector<TopoDS_Shape>(t.begin() + 1, t.end())));
    fu.Build();
    return fu.HasErrors() ? -1.0 : volume(fu.Shape());
  };
  TopoDS_Shape              cur = solid;
  HHist                     h;
  std::vector<TopoDS_Shape> inputs{solid};
  for (int pass = 0; pass < 2; ++pass)
  {
    const std::vector<TopoDS_Shape>& t = pass == 0 ? cuts : fuses;
    if (t.empty())
      continue;
    const double want = slabs(t);
    if (want <= 0)
      return false;
    std::vector<TopoDS_Shape> args{cur};
    args.insert(args.end(), t.begin(), t.end());
    std::unique_ptr<BRepAlgoAPI_BooleanOperation> op;
    if (pass == 0)
      op.reset(new BRepAlgoAPI_Cut());
    else
      op.reset(new BRepAlgoAPI_Fuse());
    op->SetArguments(single(cur));
    op->SetTools(to_list(t));
    op->Build();
    if (op->HasErrors())
      return false;
    const double v0 = volume(cur), v1 = volume(op->Shape());
    if (std::abs(std::abs(v1 - v0) - want) > 1e-6 * want)
      return false;
    merge_into(h, history_of(args, *op));
    inputs.insert(inputs.end(), t.begin(), t.end());
    cur = op->Shape();
  }
  // On a copy: UnifySameDomain changes its input's edges, which the result shares with `solid` (its OCCT fallback
  // then came back null).
  BRepBuilderAPI_Copy cp(cur, true, false);
  HHist               step = new BRepTools_History(to_list(std::vector<TopoDS_Shape>{cur}), cp);
  ShapeUpgrade_UnifySameDomain u(cp.Shape(), true, true, false);
  u.Build();
  step->Merge(u.History());
  h   = compose(compound_of(inputs), h, step);
  cur = u.Shape();
  if (solid_count_of(cur) != 1 || !BRepCheck_Analyzer(cur).IsValid())
    return false;
  // Each face to its images (a moved face to its slab's far face's): every face of the result one face's image.
  ShapeIMap fm, rm;
  TopExp::MapShapes(solid, TopAbs_FACE, fm);
  TopExp::MapShapes(cur, TopAbs_FACE, rm);
  std::vector<int> owners(rm.Extent() + 1, 0);
  for (int i = 1; i <= fm.Extent(); ++i)
  {
    const int          j   = moved(fm(i));
    const TopoDS_Shape src = j >= 0 ? tops[j] : fm(i);
    ShapeList imgs = h->Modified(src);
    if (imgs.IsEmpty())
    {
      if (h->IsRemoved(src))
        return false;
      imgs.Append(src);
    }
    for (const TopoDS_Shape& img : imgs)
    {
      const int k = rm.FindIndex(img);
      if (k == 0 || ++owners[k] > 1)
        return false;
    }
  }
  if (std::any_of(owners.begin() + 1, owners.end(), [](int o) { return o != 1; }))
    return false;
  // The whole history (edges and vertices too), each moved face, edge and vertex taking its far copy's images.
  for (int i = 1; i <= fm.Extent(); ++i)
    if (moved(fm(i)) >= 0)
      alias.emplace_back(fm(i), tops[moved(fm(i))]);
  for (const auto& [old_s, copy] : alias)
  {
    ShapeList imgs = h->Modified(copy);
    if (imgs.IsEmpty() && !h->IsRemoved(copy))
      imgs.Append(copy);
    bool first = true;
    for (const TopoDS_Shape& img : imgs)
    {
      if (first)
        h->ReplaceModified(old_s, img);
      else
        h->AddModified(old_s, img);
      first = false;
    }
  }
  // Each face's images generated from it, as OCCT's offset reports them (named "Offset of" each face:
  // asm-scissor-lift Studio 665cf3's Extrude 1 ends on one).
  for (int i = 1; i <= fm.Extent(); ++i)
  {
    const ShapeList imgs = h->Modified(fm(i));
    for (const TopoDS_Shape& img : imgs)
      h->ReplaceGenerated(fm(i), img);
  }
  // The part itself: compose keeps faces, edges and vertices only (without it the part lost its identity).
  for (TopExp_Explorer x(cur, TopAbs_SOLID); x.More(); x.Next())
    for (TopExp_Explorer y(solid, TopAbs_SOLID); y.More(); y.Next())
      h->ReplaceModified(y.Current(), x.Current());
  out  = cur;
  hist = h;
  return true;
}

// Throws once this thread's CPU budget is over (run_budgeted's caller names the step).
static void stop_past_budget()
{
  if (t_deadline == nullptr || deadline_now(*t_deadline) <= t_deadline->at)
    return;
  t_deadline->hit.store(true);
  fail_op("over the CPU budget");
}

static OpOut op_offset_faces_unbudgeted(const OcShape& s, const OcShapeList& faces, rust::Slice<const double> offsets)
{
  require_non_null(s.shape, "shape");
  if (faces.items.empty())
    fail_invalid("offset face needs at least one face");
  if (offsets.size() != 1 && offsets.size() != faces.items.size())
    fail_invalid("offsets must be one value or one per face");
  check_faces_in(s.shape, faces.items);
  if (std::getenv("NOSHAPE_DUMP_OPS"))
    dump_op("offsetfaces", s.shape, faces.items, "offset " + std::to_string(offsets.empty() ? 0.0 : offsets[0]));
  BRepOffset_MakeOffset mo;
  mo.Initialize(s.shape, 0.0, 1e-6, BRepOffset_Skin, false, false, GeomAbs_Intersection);
  bool any = false;
  for (size_t i = 0; i < faces.items.size(); ++i)
  {
    double off = offsets.size() == 1 ? offsets[0] : offsets[i];
    if (std::abs(off) > 1e-12)
      any = true;
    mo.SetOffsetOnFace(TopoDS::Face(faces.items[i]), off);
  }
  std::vector<TopoDS_Shape> args{s.shape};
  if (!any)
    return make_result(args, s.shape, nullptr);
  stop_past_budget();
  // A prism's sides all moved by one distance: its cap's outline offset and extruded again, before OCCT's offset
  // (cf-lighten's Lighten: 4 such offsets, ~10 ms each in MakeOffset).
  const bool same = std::all_of(offsets.begin(), offsets.end(), [&](double o) { return o == offsets[0]; });
  TopoDS_Shape prism;
  HHist        ph;
  if (same && offset_prism_sides(s.shape, faces.items, offsets[0], prism, ph))
    return make_result(args, prism, ph.get());
  std::vector<double> offs;
  for (size_t i = 0; i < faces.items.size(); ++i)
    offs.push_back(offsets.size() == 1 ? offsets[0] : offsets[i]);
  if (offset_by_slabs(s.shape, faces.items, offs, prism, ph))
    return make_result(args, prism, ph.get());
  mo.MakeOffsetShape();
  if (!mo.IsDone())
    fail_op("offset face failed (error " + std::to_string((int)mo.Error()) + ")");
  // An empty result: again in millimetres (OCCT's offset in metres came back empty on asm-bjr-config 5d8bc1's Kerf
  // Compensation 1: a 1.5 mm plate's three sides and three countersunk holes, +0.09 mm).
  auto usable = [](const TopoDS_Shape& r) { return !r.IsNull() && TopExp_Explorer(r, TopAbs_FACE).More() && BRepCheck_Analyzer(r).IsValid(); };
  if (mo.Shape().IsNull() || !TopExp_Explorer(mo.Shape(), TopAbs_FACE).More())
  {
    gp_Trsf up, down;
    up.SetScale(gp_Pnt(0, 0, 0), 1000.0);
    down.SetScale(gp_Pnt(0, 0, 0), 1e-3);
    BRepBuilderAPI_Transform big(s.shape, up, true);
    BRepOffset_MakeOffset    mm;
    mm.Initialize(big.Shape(), 0.0, 1e-6 * 1000.0, BRepOffset_Skin, false, false, GeomAbs_Intersection);
    for (size_t i = 0; i < faces.items.size(); ++i)
      mm.SetOffsetOnFace(TopoDS::Face(big.ModifiedShape(faces.items[i])), 1000.0 * (offsets.size() == 1 ? offsets[0] : offsets[i]));
    mm.MakeOffsetShape();
    if (mm.IsDone() && usable(mm.Shape()))
    {
      BRepBuilderAPI_Transform back(mm.Shape(), down, true);
      if (back.IsDone() && usable(back.Shape()))
      {
        HHist h = history_of(args, big);
        merge_into(h, history_of({big.Shape()}, mm));
        merge_into(h, history_of({mm.Shape()}, back));
        return make_result(args, back.Shape(), h.get());
      }
    }
  }
  HHist h = history_of(args, mo);
  return make_result(args, mo.Shape(), h.get());
}

OpOut op_offset_faces(const OcShape& s, const OcShapeList& faces, rust::Slice<const double> offsets)
{
  OpOut     out;
  const int r = run_budgeted(blend_budget_seconds(), [&] { out = op_offset_faces_unbudgeted(s, faces, offsets); });
  if (r == 1)
    fail_op("offset face took too long");
  if (r == 2)
    fail_op("cancelled");
  return out;
}

OpOut op_offset_shape(const OcShape& s, double offset, uint8_t join)
{
  require_non_null(s.shape, "shape");
  if (!(std::abs(offset) > 1e-12))
    fail_invalid("offset must be non-zero");
  std::vector<TopoDS_Shape>     args{s.shape};
  BRepOffsetAPI_MakeOffsetShape mk;
  bool                          ok = false;
  try
  {
    mk.PerformByJoin(s.shape, offset, 1e-6, BRepOffset_Skin, false, false,
                     join == 1 ? GeomAbs_Intersection : GeomAbs_Arc);
    ok = mk.IsDone();
  }
  catch (const Standard_Failure&)
  {
    ok = false;
  }
  if (ok)
  {
    HHist h = history_of(args, mk);
    return make_result(args, mk.Shape(), h.get());
  }
  // Again in millimetres before the faces are offset each on its own (c2-sm-hem-plus Offset surface 1: a hem's 9
  // faces, whose joined offset failed in metres; live extends them to meet).
  if (join == 1)
  {
    gp_Trsf up, down;
    up.SetScale(gp_Pnt(0, 0, 0), 1000.0);
    down.SetScale(gp_Pnt(0, 0, 0), 1e-3);
    BRepBuilderAPI_Transform      big(s.shape, up, true);
    BRepOffsetAPI_MakeOffsetShape mm;
    bool                          mm_ok = false;
    try
    {
      mm.PerformByJoin(big.Shape(), 1000.0 * offset, 1e-3, BRepOffset_Skin, false, false, GeomAbs_Intersection);
      mm_ok = mm.IsDone() && !mm.Shape().IsNull() && TopExp_Explorer(mm.Shape(), TopAbs_FACE).More();
    }
    catch (const Standard_Failure&)
    {
      mm_ok = false;
    }
    if (mm_ok)
    {
      BRepBuilderAPI_Transform back(mm.Shape(), down, true);
      if (back.IsDone())
      {
        HHist h = history_of(args, big);
        merge_into(h, history_of({big.Shape()}, mm));
        merge_into(h, history_of({mm.Shape()}, back));
        return make_result(args, back.Shape(), h.get());
      }
    }
  }
  BRepOffsetAPI_MakeOffsetShape simple;
  simple.PerformBySimple(s.shape, offset);
  if (!simple.IsDone())
    fail_op("offset surface failed");
  HHist h = history_of(args, simple);
  return make_result(args, simple.Shape(), h.get());
}

// ---------------------------------------------------------------- sew / fill / rib

namespace
{
// `make_solid`: 0 the sewn shells, 1 a solid of each (failing where one isn't closed), 2 solids where every shell
// closes, else the sewn shells as they are (one sew where callers sewed twice).
OpOut sew_shapes(const OcShapeList& shapes, double tol, int make_solid)
{
  if (shapes.items.empty())
    fail_invalid("sew needs at least one shape");
  BRepBuilderAPI_Sewing sew(tol > 0 ? tol : 1e-6);
  for (const auto& s : shapes.items)
  {
    require_non_null(s, "shape");
    sew.Add(s);
  }
  sew.Perform();
  TopoDS_Shape result = sew.SewedShape();
  if (result.IsNull())
    fail_op("sewing produced no shape");
  occ::handle<BRepTools_History> h = new BRepTools_History();
  for (const auto& a : shapes.items)
  {
    for (TopAbs_ShapeEnum k : {TopAbs_FACE, TopAbs_EDGE, TopAbs_VERTEX})
    {
      ShapeIMap m;
      TopExp::MapShapes(a, k, m);
      for (int i = 1; i <= m.Extent(); ++i)
      {
        if (sew.IsModifiedSubShape(m(i)))
        {
          TopoDS_Shape r = sew.ModifiedSubShape(m(i));
          if (!r.IsNull() && !r.IsSame(m(i)) && BRepTools_History::IsSupportedType(r))
            h->AddModified(m(i), r);
        }
      }
    }
  }
  bool all_closed = true;
  for (TopExp_Explorer e(result, TopAbs_SHELL); e.More() && make_solid == 2; e.Next())
    all_closed = all_closed && BRep_Tool::IsClosed(TopoDS::Shell(e.Current()));
  if (make_solid == 1 || (make_solid == 2 && all_closed))
  {
    std::vector<TopoDS_Shape> solids;
    for (TopExp_Explorer e(result, TopAbs_SHELL); e.More(); e.Next())
    {
      const TopoDS_Shell& sh = TopoDS::Shell(e.Current());
      if (!BRep_Tool::IsClosed(sh))
        fail_op("sewn shell is not closed; cannot make a solid");
      BRepBuilderAPI_MakeSolid ms(sh);
      if (!ms.IsDone())
        fail_op("could not make a solid from the sewn shell");
      TopoDS_Solid so = ms.Solid();
      BRepLib::OrientClosedSolid(so);
      solids.push_back(so);
    }
    if (solids.empty())
      fail_op("sewing produced no shell");
    result = solids.size() == 1 ? solids[0] : compound_of(solids);
  }
  return make_result(shapes.items, result, h.get());
}
} // namespace

OpOut op_sew(const OcShapeList& shapes, double tol, bool make_solid) { return sew_shapes(shapes, tol, make_solid ? 1 : 0); }

OpOut op_sew_closing(const OcShapeList& shapes, double tol) { return sew_shapes(shapes, tol, 2); }

namespace
{
// One side of a four-sided G1 fill: a boundary edge walked from one corner to the next on [0, 1], with the direction
// that continues its support across it (in the support's tangent plane, square to the edge, away from the support's
// material).
struct FillSide
{
  BRepAdaptor_Curve           c;
  double                      a = 0, b = 1;
  bool                        rev = false;
  occ::handle<Geom2d_Curve>   pc;
  occ::handle<Geom_Surface>   s;
  double                      sign = 1;  // edge orientation in the support x support orientation
  gp_Pnt                      at(double t) const { return c.Value(rev ? b - t * (b - a) : a + t * (b - a)); }
  gp_Vec                      d1(double t) const
  {
    gp_Pnt p;
    gp_Vec v;
    c.D1(rev ? b - t * (b - a) : a + t * (b - a), p, v);
    return v * (rev ? -(b - a) : (b - a));
  }
  gp_Vec across(double t) const
  {
    const double   w = rev ? b - t * (b - a) : a + t * (b - a);
    const gp_Pnt2d q = pc->Value(w);
    gp_Pnt         p;
    gp_Vec         su, sv, tg;
    s->D1(q.X(), q.Y(), p, su, sv);
    c.D1(w, p, tg);
    gp_Vec n = su.Crossed(sv);
    if (n.Magnitude() < 1e-12 || tg.Magnitude() < 1e-12)
      return gp_Vec();
    // The support's material lies to the left of its oriented edge seen from its normal: n x T points into it.
    gp_Vec d = tg.Crossed(n) * sign;
    return d.Normalized();
  }
};

// A four-sided fill tangent to its supports along the middles of its edges, as Parasolid's (live 1805, FI2: a 60 x 40
// box shelled 2 mm, Fill G1 to the four outer walls: a dome 22.6 mm high, vertical along the edges' middles, the
// tangency giving way near the corners where two walls meet): a bicubically blended Coons patch whose cross-boundary
// derivatives continue each support, their length a fraction of the distance across the patch tapering to the
// corners, turning near each corner into the adjacent edge's tangent so that the corners stay compatible.
occ::handle<Geom_BSplineSurface> g1_coons_fill(const OcShapeList& edges, const OcShapeList& supports)
{
  const size_t n = edges.items.size();
  // Chain the edges into a loop: corners 00 -> 10 -> 11 -> 01.
  std::vector<int>  order{0};
  std::vector<bool> rev{false};
  std::vector<bool> used(n, false);
  used[0]         = true;
  auto ends       = [&](size_t i, bool r) {
    TopoDS_Vertex v0, v1;
    TopExp::Vertices(TopoDS::Edge(edges.items[i]), v0, v1, true);
    gp_Pnt p0 = BRep_Tool::Pnt(v0), p1 = BRep_Tool::Pnt(v1);
    return r ? std::make_pair(p1, p0) : std::make_pair(p0, p1);
  };
  Bnd_Box box;
  for (const auto& e : edges.items)
    BRepBndLib::Add(e, box);
  const double size = box.IsVoid() ? 1.0 : std::sqrt(box.SquareExtent());
  const double tol  = 1e-4 * size;
  for (size_t k = 1; k < n; ++k)
  {
    const gp_Pnt tail = ends((size_t)order.back(), rev.back()).second;
    bool         found = false;
    for (size_t i = 0; i < n && !found; ++i)
    {
      if (used[i])
        continue;
      for (bool r : {false, true})
        if (ends(i, r).first.Distance(tail) < tol)
        {
          order.push_back((int)i);
          rev.push_back(r);
          used[i] = true;
          found   = true;
          break;
        }
    }
    if (!found)
      return nullptr;
  }
  if (ends((size_t)order.back(), rev.back()).second.Distance(ends(0, false).first) > tol)
    return nullptr;
  FillSide side[4];
  for (int k = 0; k < 4; ++k)
  {
    const TopoDS_Edge& e = TopoDS::Edge(edges.items[(size_t)order[(size_t)k]]);
    const TopoDS_Face& f = TopoDS::Face(supports.items[(size_t)order[(size_t)k]]);
    FillSide&          sd = side[k];
    sd.c.Initialize(e);
    sd.a   = sd.c.FirstParameter();
    sd.b   = sd.c.LastParameter();
    sd.rev = rev[(size_t)k] != (e.Orientation() == TopAbs_REVERSED);
    double pa, pb;
    sd.pc = BRep_Tool::CurveOnSurface(e, f, pa, pb);
    sd.s  = BRep_Tool::Surface(f);
    if (sd.pc.IsNull() || sd.s.IsNull())
      return nullptr;
    // The edge's orientation in its support, which the cross-boundary direction depends on.
    bool found = false;
    for (TopExp_Explorer x(f, TopAbs_EDGE); x.More() && !found; x.Next())
      if (x.Current().IsSame(e))
      {
        // BRepAdaptor_Curve walks the edge's curve forward whatever its orientation; the face's material is to the
        // left of the edge as the face uses it.
        sd.sign = (x.Current().Orientation() == TopAbs_REVERSED) ? -1 : 1;
        found   = true;
      }
    if (!found)
      return nullptr;
    if (f.Orientation() == TopAbs_REVERSED)
      sd.sign = -sd.sign;
  }
  // The patch's sides on [0, 1]: C1 (v = 0) 00 -> 10, C2 (u = 1) 10 -> 11, C3 (v = 1) 01 -> 11, C4 (u = 0) 00 -> 01.
  auto C1 = [&](double u) { return side[0].at(u); };
  auto C2 = [&](double v) { return side[1].at(v); };
  auto C3 = [&](double u) { return side[2].at(1 - u); };
  auto C4 = [&](double v) { return side[3].at(1 - v); };
  auto T1 = [&](double u) { return side[0].d1(u); };
  auto T2 = [&](double v) { return side[1].d1(v); };
  auto T3 = [&](double u) { return -side[2].d1(1 - u); };
  auto T4 = [&](double v) { return -side[3].d1(1 - v); };
  // Fitted to live 1805's dome (centre 42.615 mm, rms 0.9 mm from the mean of live's slightly lopsided dome).
  const double c = 0.9046, ramp = 0.15, taper = 1.0, flat = 2.0;
  auto         w = [&](double t) {
    const double x = std::min(t, 1 - t) / ramp;
    return x >= 1 ? 1.0 : x * x * (3 - 2 * x);
  };
  auto phi = [&](double t) { return std::pow(std::max(0.0, 1 - std::pow(std::abs(2 * t - 1), flat)), taper); };
  auto mix = [&](const gp_Vec& corner, const gp_Vec& across, double t, double m) {
    return corner * (1 - w(t)) + across * (w(t) * m * phi(t));
  };
  // dS/du along u = 0 and u = 1, dS/dv along v = 0 and v = 1.
  auto D4 = [&](double v) {
    const double m = gp_Vec(C4(v), C2(v)).Magnitude() * c;
    return mix(T1(0) * (1 - v) + T3(0) * v, side[3].across(1 - v), v, m);
  };
  auto D2 = [&](double v) {
    const double m = gp_Vec(C4(v), C2(v)).Magnitude() * c;
    return mix(T1(1) * (1 - v) + T3(1) * v, -side[1].across(v), v, m);
  };
  auto E1 = [&](double u) {
    const double m = gp_Vec(C1(u), C3(u)).Magnitude() * c;
    return mix(T4(0) * (1 - u) + T2(0) * u, side[0].across(u), u, m);
  };
  auto E3 = [&](double u) {
    const double m = gp_Vec(C1(u), C3(u)).Magnitude() * c;
    return mix(T4(1) * (1 - u) + T2(1) * u, -side[2].across(1 - u), u, m);
  };
  auto h0 = [](double t) { return 1 - 3 * t * t + 2 * t * t * t; };
  auto h1 = [](double t) { return 3 * t * t - 2 * t * t * t; };
  auto g0 = [](double t) { return t - 2 * t * t + t * t * t; };
  auto g1 = [](double t) { return t * t * t - t * t; };
  const gp_XYZ P00 = C1(0).XYZ(), P10 = C1(1).XYZ(), P01 = C3(0).XYZ(), P11 = C3(1).XYZ();
  // Corner twists: the mean of what the two sides' cross derivatives ask for.
  const gp_XYZ X00 = ((T3(0) - T1(0)) + (T2(0) - T4(0))).XYZ() * 0.5;
  const gp_XYZ X10 = ((T3(1) - T1(1)) + (T2(0) - T4(0))).XYZ() * 0.5;
  const gp_XYZ X01 = ((T3(0) - T1(0)) + (T2(1) - T4(1))).XYZ() * 0.5;
  const gp_XYZ X11 = ((T3(1) - T1(1)) + (T2(1) - T4(1))).XYZ() * 0.5;
  const gp_XYZ M[4][4] = {{P00, P01, T4(0).XYZ(), T4(1).XYZ()},
                          {P10, P11, T2(0).XYZ(), T2(1).XYZ()},
                          {T1(0).XYZ(), T3(0).XYZ(), X00, X01},
                          {T1(1).XYZ(), T3(1).XYZ(), X10, X11}};
  auto S = [&](double u, double v) {
    const double hu[4] = {h0(u), h1(u), g0(u), g1(u)}, hv[4] = {h0(v), h1(v), g0(v), g1(v)};
    gp_XYZ       r = C4(v).XYZ() * hu[0] + C2(v).XYZ() * hu[1] + D4(v).XYZ() * hu[2] + D2(v).XYZ() * hu[3];
    r += C1(u).XYZ() * hv[0] + C3(u).XYZ() * hv[1] + E1(u).XYZ() * hv[2] + E3(u).XYZ() * hv[3];
    for (int i = 0; i < 4; ++i)
      for (int j = 0; j < 4; ++j)
        r -= M[i][j] * (hu[i] * hv[j]);
    return gp_Pnt(r);
  };
  const int               k = 41;
  NCollection_Array2<gp_Pnt> grid(1, k, 1, k);
  for (int i = 0; i < k; ++i)
    for (int j = 0; j < k; ++j)
      grid(i + 1, j + 1) = S((double)i / (k - 1), (double)j / (k - 1));
  GeomAPI_PointsToBSplineSurface fit;
  fit.Interpolate(grid, Approx_IsoParametric);
  if (!fit.IsDone())
    return nullptr;
  return fit.Surface();
}
} // namespace

namespace {
// One cubic B-spline basis on [a, b] in `spans` equal spans (flat knots for BSplCLib).
struct CubicBasis
{
  double                    a, b;
  int                       spans, n;
  NCollection_Array1<double> flat;
  CubicBasis(double a_, double b_, int s) : a(a_), b(b_), spans(s), n(s + 3), flat(1, s + 7)
  {
    for (int i = 1; i <= 4; ++i)
    {
      flat(i)         = a;
      flat(s + 3 + i) = b;
    }
    for (int i = 1; i < s; ++i)
      flat(4 + i) = a + (b - a) * i / s;
  }
  // The four functions not zero at t (from the returned first index, 0-based) and their derivatives up to d.
  int eval(double t, int d, double (*out)[4]) const
  {
    math_Matrix M(1, d + 1, 1, 4);
    int         first = 0;
    BSplCLib::EvalBsplineBasis(d, 4, flat, std::min(std::max(t, a), b), first, M);
    for (int k = 0; k <= d; ++k)
      for (int j = 0; j < 4; ++j)
        out[k][j] = M(k + 1, j + 1);
    return first - 1;
  }
};

bool inside_polygon(const std::vector<gp_Pnt2d>& poly, double x, double y)
{
  bool in = false;
  for (size_t i = 0, j = poly.size() - 1; i < poly.size(); j = i++)
    if ((poly[i].Y() > y) != (poly[j].Y() > y) && x < (poly[j].X() - poly[i].X()) * (y - poly[i].Y()) / (poly[j].Y() - poly[i].Y()) + poly[i].X())
      in = !in;
  return in;
}
} // namespace

namespace {
// How far the points reach along a direction.
double extent(const std::vector<gp_Pnt>& P, const gp_Dir& d)
{
  double lo = 1e300, hi = -1e300;
  for (const gp_Pnt& p : P)
  {
    const double x = p.XYZ().Dot(d.XYZ());
    lo = std::min(lo, x);
    hi = std::max(hi, x);
  }
  return hi - lo;
}

// How far the points' projection along `nz` is from a conic, its box 2 across both ways: the least quadratic's rms there.
double off_conic(const std::vector<gp_Pnt>& P, const gp_XYZ& cen, const gp_Dir& ex, const gp_Dir& nz)
{
  const gp_Dir ey = nz.Crossed(ex);
  double       x0 = 1e300, x1 = -1e300, y0 = 1e300, y1 = -1e300;
  for (const gp_Pnt& p : P)
  {
    const gp_XYZ d = p.XYZ() - cen;
    x0 = std::min(x0, d.Dot(ex.XYZ()));
    x1 = std::max(x1, d.Dot(ex.XYZ()));
    y0 = std::min(y0, d.Dot(ey.XYZ()));
    y1 = std::max(y1, d.Dot(ey.XYZ()));
  }
  if (x1 - x0 < 1e-12 || y1 - y0 < 1e-12)
    return 0;
  math_Matrix M(1, 6, 1, 6, 0.0);
  for (const gp_Pnt& p : P)
  {
    const gp_XYZ d = p.XYZ() - cen;
    const double x = 2 * (d.Dot(ex.XYZ()) - x0) / (x1 - x0) - 1, y = 2 * (d.Dot(ey.XYZ()) - y0) / (y1 - y0) - 1;
    const double q[6] = {x * x, x * y, y * y, x, y, 1};
    for (int a = 0; a < 6; ++a)
      for (int b = 0; b < 6; ++b)
        M(a + 1, b + 1) += q[a] * q[b] / (double)P.size();
  }
  math_Jacobi J(M);
  if (!J.IsDone())
    return 0;
  double least = 1e300;
  for (int a = 1; a <= 6; ++a)
    least = std::min(least, J.Value(a));
  return std::sqrt(std::max(0.0, least));
}

// Whether a fill only passes through its boundary (points P with the edges' tangents T there) and that is flat enough over its
// plane for live's bending over the plane's own coordinates. (Live lays a steeper one out otherwise, FILL-G0-LAYOUT.) Not round a
// near conic: a bowl through it costs that bending next to nothing, so its height isn't settled (an octagon's moves by 0.3 mm
// per 100 with the mesh, live fill-algo-1210's closed spline's by 5).
bool free_fill_bends_as_live(const std::vector<gp_Pnt>& P, const std::vector<gp_Vec>& T, const std::vector<bool>& tangent, const gp_XYZ& cen,
                             const gp_Dir& ex, const gp_Dir& nz)
{
  if (std::any_of(tangent.begin(), tangent.end(), [](bool t) { return t; }))
    return false;
  double rise = 0, reach = 0;
  for (size_t k = 0; k < P.size(); ++k)
  {
    const gp_XYZ d = P[k].XYZ() - cen;
    rise  = std::max(rise, std::abs(d.Dot(nz.XYZ())));
    reach = std::max(reach, d.Modulus());
    if (std::abs(T[k].Dot(gp_Vec(nz))) > std::sqrt(0.5) * T[k].Magnitude())
      return false;
  }
  return rise > 1e-6 * reach && off_conic(P, cen, ex, nz) > 0.04;
}
} // namespace

// Parasolid's fill where blends meet (live 2104: Onshape's G1 fill of a setback corner, cf-setback-fillet's three
// patches; pipeflange's corner faces): a cubic B-spline over the plane that best fits the boundary, its parameters the
// plane's coordinates, through the boundary and tangent to each support face along its edge, the least bending inside
// the boundary (outside it barely counts), trimmed by the boundary. With live's own boundaries it gives live's areas
// (setback 26.05 / 26.91 / 35.1 mm², live 26.07 / 26.98 / 34.46; pipeflange 28.7413 / 31.3202, live 28.7417 /
// 31.3199), where OCCT's plate, the least bending over the whole plane, overshoots (26.93 / 27.85 / 38.00).
// `supports[i]` null: edge i only passed through. Null where it doesn't come out a valid face. `share`: on the edges
// themselves (a face of a part being rebuilt), not copies.
std::optional<TopoDS_Face> fair_g1_fill(const std::vector<TopoDS_Edge>& edges, const std::vector<TopoDS_Face>& supports, bool share,
                                        const std::vector<bool>& curvature)
{
  if (edges.size() < 2 || supports.size() != edges.size())
    return std::nullopt;
  // The boundary as one wire, on copies of the edges (their curves on the new face are added to them).
  TopoDS_Compound c0;
  BRep_Builder    B;
  B.MakeCompound(c0);
  for (const TopoDS_Edge& e : edges)
    B.Add(c0, e);
  BRepBuilderAPI_Copy cp(c0, false, false);
  occ::handle<NCollection_HSequence<TopoDS_Shape>> seq = new NCollection_HSequence<TopoDS_Shape>();
  std::vector<std::pair<TopoDS_Edge, int>> copies; // copy, input index
  for (size_t i = 0; i < edges.size(); ++i)
  {
    const TopoDS_Edge e = share ? edges[i] : TopoDS::Edge(cp.ModifiedShape(edges[i]));
    seq->Append(e);
    copies.push_back({e, (int)i});
  }
  occ::handle<NCollection_HSequence<TopoDS_Shape>> wires;
  ShapeAnalysis_FreeBounds::ConnectEdgesToWires(seq, Precision::Confusion(), share, wires);
  if (wires.IsNull() || wires->Length() != 1)
    return std::nullopt;
  const TopoDS_Wire W = TopoDS::Wire(wires->Value(1));
  std::unique_ptr<KernelTimer> lap = std::make_unique<KernelTimer>("fill.fair.samples");
  // Samples: points, and the support's normal where the edge is tangent.
  std::vector<gp_Pnt> P;
  std::vector<gp_Dir> N;
  std::vector<bool>   tangent;
  std::vector<gp_Pnt> loop;
  // Where the fill's curvature across the edge is the support's too (G2): the support, its (u, v), the edge's tangent.
  std::vector<int>      g2_face;
  std::vector<gp_Pnt2d> g2_uv;
  std::vector<gp_Vec>   g2_tangent;
  for (BRepTools_WireExplorer x(W); x.More(); x.Next())
  {
    const TopoDS_Edge& e = x.Current();
    int                at = -1;
    for (const auto& [ce, i] : copies)
      if (ce.IsSame(e))
        at = i;
    // (Edges whose ends aren't shared come back rebuilt on new vertices: the same curve over the same range.)
    double f0, l0;
    const occ::handle<Geom_Curve> g = at < 0 ? BRep_Tool::Curve(e, f0, l0) : occ::handle<Geom_Curve>();
    for (const auto& [ce, i] : copies)
    {
      double f1, l1;
      if (!g.IsNull() && BRep_Tool::Curve(ce, f1, l1) == g && std::abs(f1 - f0) < 1e-12 && std::abs(l1 - l0) < 1e-12)
        at = i;
    }
    // (Or rebuilt on another curve: the copy with the same ends and middle. c2-surf-intro-fill's Fill 1 next to a held
    // Boundary surface.)
    if (at < 0)
    {
      const BRepAdaptor_Curve r(e);
      const gp_Pnt            ra = r.Value(r.FirstParameter()), rb = r.Value(r.LastParameter());
      const gp_Pnt            rm = r.Value((r.FirstParameter() + r.LastParameter()) / 2);
      for (const auto& [ce, i] : copies)
      {
        const BRepAdaptor_Curve q(ce);
        const gp_Pnt            qa = q.Value(q.FirstParameter()), qb = q.Value(q.LastParameter());
        const double            tol = 1e-6;
        if (!(ra.Distance(qa) < tol && rb.Distance(qb) < tol) && !(ra.Distance(qb) < tol && rb.Distance(qa) < tol))
          continue;
        double                        f1, l1;
        const occ::handle<Geom_Curve> gc = BRep_Tool::Curve(ce, f1, l1);
        if (gc.IsNull())
          continue;
        GeomAPI_ProjectPointOnCurve on(rm, gc, f1, l1);
        if (on.NbPoints() > 0 && on.LowerDistance() < tol)
          at = i;
      }
    }
    if (at < 0)
      return std::nullopt;
    const BRepAdaptor_Curve c(e);
    const int               k = 16;
    const TopoDS_Face&      sf = supports[(size_t)at];
    double                  f2 = 0, l2 = 0;
    occ::handle<Geom2d_Curve> pc;
    std::optional<BRepAdaptor_Surface> sa;
    if (!sf.IsNull())
    {
      pc = BRep_Tool::CurveOnSurface(edges[(size_t)at], sf, f2, l2);
      sa.emplace(sf);
    }
    for (int j = 0; j <= k; ++j)
    {
      const double t = c.FirstParameter() + (c.LastParameter() - c.FirstParameter()) * j / k;
      const gp_Pnt p = c.Value(t);
      P.push_back(p);
      // (The loop as the wire runs: a reversed edge from its last point.)
      if (j < k)
        loop.push_back(c.Value(c.FirstParameter() + (c.LastParameter() - c.FirstParameter()) * (e.Orientation() == TopAbs_REVERSED ? k - j : j) / k));
      bool     ok = false;
      gp_Pnt2d uv;
      if (sa)
      {
        if (!pc.IsNull())
          uv = pc->Value(t);
        else
        {
          GeomAPI_ProjectPointOnSurf pr(p, BRep_Tool::Surface(sf));
          if (pr.NbPoints() == 0)
            return std::nullopt;
          double u, v;
          pr.LowerDistanceParameters(u, v);
          uv = gp_Pnt2d(u, v);
        }
        gp_Pnt q;
        gp_Vec du, dv;
        sa->D1(uv.X(), uv.Y(), q, du, dv);
        const gp_Vec n = du.Crossed(dv);
        if (n.Magnitude() > 1e-12)
        {
          N.push_back(gp_Dir(n));
          ok = true;
        }
      }
      if (!ok)
        N.push_back(gp_Dir(0, 0, 1));
      tangent.push_back(ok);
      gp_Pnt pt;
      gp_Vec tv;
      c.D1(t, pt, tv);
      g2_face.push_back(ok && (size_t)at < curvature.size() && curvature[(size_t)at] ? at : -1);
      g2_uv.push_back(uv);
      g2_tangent.push_back(tv);
    }
  }
  // The plane through them (least squares), its coordinates scaled so the boundary's diagonal is 8.
  gp_XYZ cen(0, 0, 0);
  for (const gp_Pnt& p : P)
    cen += p.XYZ();
  cen /= (double)P.size();
  math_Matrix C(1, 3, 1, 3, 0.0);
  for (const gp_Pnt& p : P)
  {
    const gp_XYZ d = p.XYZ() - cen;
    for (int r = 1; r <= 3; ++r)
      for (int q = 1; q <= 3; ++q)
        C(r, q) += d.Coord(r) * d.Coord(q);
  }
  math_Jacobi J(C);
  if (!J.IsDone())
    return std::nullopt;
  int lo = 1, hi = 1;
  for (int r = 2; r <= 3; ++r)
  {
    if (J.Value(r) < J.Value(lo))
      lo = r;
    if (J.Value(r) > J.Value(hi))
      hi = r;
  }
  const int   mid = 6 - lo - hi;
  math_Vector ev(1, 3);
  J.Vector(hi, ev);
  gp_Dir e1(ev(1), ev(2), ev(3));
  J.Vector(mid, ev);
  gp_Dir       e2(ev(1), ev(2), ev(3));
  const gp_Dir nz = e1.Crossed(e2);
  e2              = nz.Crossed(e1);
  // Only passed through, no steeper than 45 degrees and not flat: live's own bending (below), its rectangle along the edge's
  // chord that makes it smallest (live fill-uv-one-1224).
  const bool gentle = free_fill_bends_as_live(P, g2_tangent, tangent, cen, e1, nz);
  if (gentle)
  {
    double least = 1e300;
    for (size_t k = 0; k + 16 < P.size(); k += 17)
    {
      const gp_Vec chord(P[k], P[k + 16]);
      const gp_Vec flat = chord - gp_Vec(nz) * chord.Dot(gp_Vec(nz));
      if (flat.Magnitude() < 1e-9)
        continue;
      const gp_Dir a(flat), b = nz.Crossed(a);
      const double area = extent(P, a) * extent(P, b);
      if (area < least * (1 - 1e-3))
        (least = area, e1 = a, e2 = b);
    }
  }
  double umin = 1e300, umax = -1e300, vmin = 1e300, vmax = -1e300, diag = 0;
  for (const gp_Pnt& p : P)
  {
    const gp_XYZ d = p.XYZ() - cen;
    umin = std::min(umin, d.Dot(e1.XYZ()));
    umax = std::max(umax, d.Dot(e1.XYZ()));
    vmin = std::min(vmin, d.Dot(e2.XYZ()));
    vmax = std::max(vmax, d.Dot(e2.XYZ()));
  }
  diag = std::hypot(umax - umin, vmax - vmin);
  if (diag < 1e-12)
    return std::nullopt;
  const double s = 8.0 / diag;
  auto to_uv = [&](const gp_Pnt& p) { const gp_XYZ d = p.XYZ() - cen; return gp_Pnt2d(d.Dot(e1.XYZ()) * s, d.Dot(e2.XYZ()) * s); };
  const double ue = (umax - umin) * s, ve = (vmax - vmin) * s, h = std::max(ue, ve) / 16;
  const CubicBasis bu(umin * s, umax * s, std::max(1, (int)std::lround(ue / h))), bv(vmin * s, vmax * s, std::max(1, (int)std::lround(ve / h)));
  const int nu = bu.n, nv = bv.n, n = nu * nv, m = 3 * n;
  std::vector<gp_Pnt2d> poly;
  for (const gp_Pnt& p : loop)
    poly.push_back(to_uv(p));
  // Normal equations: positions and tangency (weighted), plus the bending inside the boundary.
  lap = std::make_unique<KernelTimer>("fill.fair.solve");
  auto solve = [&](const math_Vector* prev, math_Vector& X, bool thirds = false) -> bool {
    // Banded: pole (i, j) couples with poles up to (i + 3, j + 3), its three coordinates interleaved.
    const int           bw = 3 * (3 * nv + 3) + 2;
    std::vector<double> band((size_t)m * (bw + 1), 0.0); // (r, c), c >= r, at (r - 1) * (bw + 1) + c - r
    auto                at = [&](int r, int c) -> double& { return band[(size_t)(r - 1) * (bw + 1) + (c - r)]; };
    auto                add = [&](int r, int c, double v) {
      if (c >= r)
        at(r, c) += v;
    };
    math_Vector R(1, m, 0.0);
    // (Weighted as live's fill comes out: within 1e-4 mm of the boundary, 0.1 degree of tangent.)
    const double wpos = thirds ? 1e8 : 1e6, wg1 = 1e4;
    for (size_t k = 0; k < P.size(); ++k)
    {
      const gp_Pnt2d uv = to_uv(P[k]);
      double         fu[3][4], fv[3][4];
      const int      iu = bu.eval(uv.X(), 1, fu), iv = bv.eval(uv.Y(), 1, fv);
      const gp_XYZ   target = (P[k].XYZ() - cen) * s;
      int            idx[16];
      double         b0[16], bdu[16], bdv[16];
      for (int a = 0; a < 4; ++a)
        for (int q = 0; q < 4; ++q)
        {
          idx[a * 4 + q] = (iu + a) * nv + (iv + q);
          b0[a * 4 + q]  = fu[0][a] * fv[0][q];
          bdu[a * 4 + q] = fu[1][a] * fv[0][q];
          bdv[a * 4 + q] = fu[0][a] * fv[1][q];
        }
      for (int d = 0; d < 3; ++d)
        for (int x = 0; x < 16; ++x)
        {
          R(1 + 3 * idx[x] + d) += wpos * b0[x] * target.Coord(d + 1);
          for (int y = 0; y < 16; ++y)
            add(1 + 3 * idx[x] + d, 1 + 3 * idx[y] + d, wpos * b0[x] * b0[y]);
        }
      if (!tangent[k])
        continue;
      for (const double* g : {bdu, bdv})
        for (int d = 0; d < 3; ++d)
          for (int x = 0; x < 16; ++x)
            for (int e = 0; e < 3; ++e)
              for (int y = 0; y < 16; ++y)
                add(1 + 3 * idx[x] + d, 1 + 3 * idx[y] + e, wg1 * N[k].Coord(d + 1) * g[x] * N[k].Coord(e + 1) * g[y]);
    }
    // (G2: the curvature across the edge as the support's along the last solution's cross direction, N . S_dd = k |S_d|^2.)
    const double wg2 = 1e3;
    if (prev)
      for (size_t k = 0; k < P.size(); ++k)
      {
        if (g2_face[k] < 0)
          continue;
        const gp_Pnt2d uv = to_uv(P[k]);
        double         fu[3][4], fv[3][4];
        const int      iu = bu.eval(uv.X(), 2, fu), iv = bv.eval(uv.Y(), 2, fv);
        const gp_Vec   tg = g2_tangent[k];
        gp_Vec2d       t2(tg.XYZ().Dot(e1.XYZ()), tg.XYZ().Dot(e2.XYZ()));
        if (t2.Magnitude() < 1e-12)
          continue;
        t2.Normalize();
        const double dx = -t2.Y(), dy = t2.X();
        int          idx[16];
        double       cd[16];
        gp_XYZ       Sd(0, 0, 0);
        for (int a = 0; a < 4; ++a)
          for (int q = 0; q < 4; ++q)
          {
            const int x = a * 4 + q;
            idx[x]      = (iu + a) * nv + (iv + q);
            cd[x]       = dx * dx * fu[2][a] * fv[0][q] + 2 * dx * dy * fu[1][a] * fv[1][q] + dy * dy * fu[0][a] * fv[2][q];
            const gp_XYZ pole((*prev)(1 + 3 * idx[x]), (*prev)(2 + 3 * idx[x]), (*prev)(3 + 3 * idx[x]));
            Sd += pole * (dx * fu[1][a] * fv[0][q] + dy * fu[0][a] * fv[1][q]);
          }
        if (Sd.Modulus() < 1e-12)
          continue;
        // The support's normal curvature along S_d (its tangent plane's direction nearest).
        const BRepAdaptor_Surface sup(supports[(size_t)g2_face[k]]);
        gp_Pnt                    q;
        gp_Vec                    su, sv, suu, svv, suv;
        sup.D2(g2_uv[k].X(), g2_uv[k].Y(), q, su, sv, suu, svv, suv);
        const gp_XYZ T  = Sd / Sd.Modulus();
        const double E = su.Dot(su), F = su.Dot(sv), G = sv.Dot(sv), det = E * G - F * F;
        if (std::abs(det) < 1e-24)
          continue;
        const double tu = T.Dot(su.XYZ()), tv = T.Dot(sv.XYZ());
        const double ca = (G * tu - F * tv) / det, cb = (E * tv - F * tu) / det;
        const gp_Vec w = su * ca + sv * cb;
        if (w.SquareMagnitude() < 1e-24)
          continue;
        const gp_XYZ nk     = N[k].XYZ();
        const double kappa  = nk.Dot((suu * (ca * ca) + suv * (2 * ca * cb) + svv * (cb * cb)).XYZ()) / w.SquareMagnitude();
        const double target = kappa / s * Sd.SquareModulus();
        for (int d = 0; d < 3; ++d)
          for (int x = 0; x < 16; ++x)
          {
            R(1 + 3 * idx[x] + d) += wg2 * nk.Coord(d + 1) * cd[x] * target;
            for (int e = 0; e < 3; ++e)
              for (int y = 0; y < 16; ++y)
                add(1 + 3 * idx[x] + d, 1 + 3 * idx[y] + e, wg2 * nk.Coord(d + 1) * cd[x] * nk.Coord(e + 1) * cd[y]);
          }
      }
    const double gx[4] = {-0.8611363115940526, -0.3399810435848563, 0.3399810435848563, 0.8611363115940526};
    const double gw[4] = {0.3478548451374538, 0.6521451548625461, 0.6521451548625461, 0.3478548451374538};
    const double du_ = (bu.b - bu.a) / bu.spans, dv_ = (bv.b - bv.a) / bv.spans;
    for (int cu = 0; cu < bu.spans; ++cu)
      for (int cv = 0; cv < bv.spans; ++cv)
        for (int a = 0; a < 4; ++a)
          for (int q = 0; q < 4; ++q)
          {
            const double u = bu.a + du_ * (cu + 0.5 + 0.5 * gx[a]), v = bv.a + dv_ * (cv + 0.5 + 0.5 * gx[q]);
            // (`thirds`: live's own, over the whole rectangle: the third derivatives and the second ones over its area.)
            const double w0 = gw[a] * gw[q] * 0.25 * du_ * dv_;
            const double w  = w0 * (thirds ? 1 / ((bu.b - bu.a) * (bv.b - bv.a)) : inside_polygon(poly, u, v) ? 1.0 : 1e-3);
            double       fu[4][4], fv[4][4];
            const int    order = thirds ? 3 : 2, iu = bu.eval(u, order, fu), iv = bv.eval(v, order, fv);
            int          idx[16];
            double       suu[16], suv[16], svv[16], third[4][16] = {};
            for (int x = 0; x < 4; ++x)
              for (int y = 0; y < 4; ++y)
              {
                idx[x * 4 + y] = (iu + x) * nv + (iv + y);
                suu[x * 4 + y] = fu[2][x] * fv[0][y];
                suv[x * 4 + y] = fu[1][x] * fv[1][y];
                svv[x * 4 + y] = fu[0][x] * fv[2][y];
                for (int t = 0; thirds && t < 4; ++t)
                  third[t][x * 4 + y] = fu[3 - t][x] * fv[t][y];
              }
            for (int x = 0; x < 16; ++x)
              for (int y = 0; y < 16; ++y)
              {
                double val = w * (suu[x] * suu[y] + 2 * suv[x] * suv[y] + svv[x] * svv[y]);
                if (thirds)
                  val += w0 * (third[0][x] * third[0][y] + 3 * third[1][x] * third[1][y] + 3 * third[2][x] * third[2][y] + third[3][x] * third[3][y]);
                for (int d = 0; d < 3; ++d)
                  add(1 + 3 * idx[x] + d, 1 + 3 * idx[y] + d, val);
              }
          }
    // Cholesky of the band (positive definite: the bending plus the weighted conditions), then the two solves.
    for (int r = 1; r <= m; ++r)
    {
      for (int q = std::max(1, r - bw); q < r; ++q)
      {
        const double lqr = at(q, r);
        if (lqr == 0)
          continue;
        for (int c = r; c <= std::min(m, q + bw); ++c)
          at(r, c) -= lqr * at(q, c);
      }
      if (!(at(r, r) > 0))
        return false;
      const double dg = std::sqrt(at(r, r));
      for (int c = r; c <= std::min(m, r + bw); ++c)
        at(r, c) /= dg;
    }
    for (int r = 1; r <= m; ++r)
    {
      double v = R(r);
      for (int q = std::max(1, r - bw); q < r; ++q)
        v -= at(q, r) * X(q);
      X(r) = v / at(r, r);
    }
    for (int r = m; r >= 1; --r)
    {
      double v = X(r);
      for (int c = r + 1; c <= std::min(m, r + bw); ++c)
        v -= at(r, c) * X(c);
      X(r) = v / at(r, r);
    }
    return true;
  };
  // How far the solution leaves the boundary at most, for a boundary 8 across.
  auto off = [&](const math_Vector& X) {
    double worst = 0;
    for (const gp_Pnt& p : P)
    {
      const gp_Pnt2d uv = to_uv(p);
      double         fu[1][4], fv[1][4];
      const int      iu = bu.eval(uv.X(), 0, fu), iv = bv.eval(uv.Y(), 0, fv);
      gp_XYZ         q(0, 0, 0);
      for (int a = 0; a < 4; ++a)
        for (int b = 0; b < 4; ++b)
          for (int d = 1; d <= 3; ++d)
            q.SetCoord(d, q.Coord(d) + fu[0][a] * fv[0][b] * X(3 * ((iu + a) * nv + iv + b) + d));
      worst = std::max(worst, (q - (p.XYZ() - cen) * s).Modulus());
    }
    return worst;
  };
  math_Vector X(1, m);
  // (A boundary with a crease on the way it can't follow: the least bending inside it, as with supports.)
  if (!(gentle && solve(nullptr, X, true) && off(X) < 1e-4) && !solve(nullptr, X))
    return std::nullopt;
  if (std::any_of(g2_face.begin(), g2_face.end(), [](int f) { return f >= 0; }))
    for (int pass = 0; pass < 3; ++pass)
    {
      const math_Vector prev = X;
      if (!solve(&prev, X))
        return std::nullopt;
    }
  // The surface in the part's units: its parameters the plane's coordinates.
  NCollection_Array2<gp_Pnt> poles(1, nu, 1, nv);
  for (int i = 0; i < nu; ++i)
    for (int j = 0; j < nv; ++j)
      poles(i + 1, j + 1) = gp_Pnt(cen + gp_XYZ(X(1 + 3 * (i * nv + j)), X(2 + 3 * (i * nv + j)), X(3 + 3 * (i * nv + j))) / s);
  auto knots = [&](const CubicBasis& b, NCollection_Array1<double>& k, NCollection_Array1<int>& mlt) {
    for (int i = 0; i <= b.spans; ++i)
    {
      k(i + 1)   = (b.a + (b.b - b.a) * i / b.spans) / s;
      mlt(i + 1) = (i == 0 || i == b.spans) ? 4 : 1;
    }
  };
  NCollection_Array1<double> uk(1, bu.spans + 1), vk(1, bv.spans + 1);
  NCollection_Array1<int>    um(1, bu.spans + 1), vm(1, bv.spans + 1);
  knots(bu, uk, um);
  knots(bv, vk, vm);
  occ::handle<Geom_BSplineSurface> S;
  try
  {
    S = new Geom_BSplineSurface(poles, uk, vk, um, vm, 3, 3);
  }
  catch (const Standard_Failure&)
  {
    return std::nullopt;
  }
  // Tangent where it must be (live's fill: within 0.1 degree); not, where the supports can't all be met (G1 to a box's
  // four walls, live 1739 FI2): the caller's fill then builds it with live's warning.
  for (size_t k = 0; k < P.size(); ++k)
  {
    if (!tangent[k])
      continue;
    const gp_Pnt2d uv = to_uv(P[k]);
    gp_Pnt         q;
    gp_Vec         du, dv;
    S->D1(uv.X() / s, uv.Y() / s, q, du, dv);
    const gp_Vec nn = du.Crossed(dv);
    if (nn.Magnitude() < 1e-15 || std::abs(gp_Dir(nn).Dot(N[k])) < std::cos(M_PI / 180))
      return std::nullopt;
  }
  double tol = Precision::Confusion();
  for (const TopoDS_Edge& e : edges)
    tol = std::max(tol, BRep_Tool::Tolerance(e));
  lap = std::make_unique<KernelTimer>("fill.fair.pcurves");
  TopoDS_Face F;
  B.MakeFace(F, S, tol);
  for (TopExp_Explorer x(W, TopAbs_EDGE); x.More(); x.Next())
  {
    const TopoDS_Edge& e = TopoDS::Edge(x.Current());
    double             f3, l3;
    const occ::handle<Geom_Curve> c3 = BRep_Tool::Curve(e, f3, l3);
    if (c3.IsNull())
      return std::nullopt;
    // Its curve on the face: the surface's parameters are the plane's coordinates, and it passes through the
    // boundary, so the edge projected on the plane, fitted over the edge's own parameter (OCCT's projection onto the
    // surface took up to 1.4 s a fill).
    const int                   kk = 32;
    NCollection_Array1<gp_Pnt2d> q(1, kk + 1);
    NCollection_Array1<double>   prm(1, kk + 1);
    for (int jj = 0; jj <= kk; ++jj)
    {
      prm(jj + 1)      = f3 + (l3 - f3) * jj / kk;
      const gp_Pnt2d w = to_uv(BRepAdaptor_Curve(e).Value(prm(jj + 1)));
      q(jj + 1)        = gp_Pnt2d(w.X() / s, w.Y() / s);
    }
    occ::handle<Geom2d_Curve> pc;
    try
    {
      Geom2dAPI_PointsToBSpline fit2(q, prm, 3, 8, GeomAbs_C2, 1e-9 * diag);
      // (Its knots on the edge's own range: the fit comes back on [0, 1].)
      if (fit2.IsDone())
        if (const occ::handle<Geom2d_BSplineCurve> b = fit2.Curve(); !b.IsNull())
        {
          NCollection_Array1<double> kn(1, b->NbKnots());
          b->Knots(kn);
          const double k0 = kn(kn.Lower()), k1 = kn(kn.Upper());
          for (int ii = kn.Lower(); ii <= kn.Upper(); ++ii)
            kn(ii) = f3 + (kn(ii) - k0) / (k1 - k0) * (l3 - f3);
          NCollection_Array1<gp_Pnt2d> pp(1, b->NbPoles());
          b->Poles(pp);
          NCollection_Array1<int> mm(1, b->NbKnots());
          b->Multiplicities(mm);
          pc = new Geom2d_BSplineCurve(pp, kn, mm, b->Degree());
        }
    }
    catch (const Standard_Failure&)
    {
    }
      B.UpdateEdge(e, pc, F, tol);
    B.Range(e, F, f3, l3);
  }
  lap = std::make_unique<KernelTimer>("fill.fair.face");
  try
  {
  B.Add(F, W);
  // (The boundary round the face's material: the wire turned where it runs the other way in the plane's coordinates.)
  if (!ShapeAnalysis::IsOuterBound(F))
  {
    TopoDS_Face G;
    B.MakeFace(G, S, tol);
    B.Add(G, W.Reversed());
    F = G;
  }
  BRepLib::SameParameter(F, tol, true);
  ShapeFix_Face fix(F);
  fix.Perform();
  const TopoDS_Face out = TopoDS::Face(fix.Face());
  if (!BRepCheck_Analyzer(out).IsValid())
    return std::nullopt;
  if (share)
    for (TopExp_Explorer x(out, TopAbs_EDGE); x.More(); x.Next())
      if (std::none_of(edges.begin(), edges.end(), [&](const TopoDS_Edge& e) { return e.IsSame(x.Current()); }))
        return std::nullopt;
  return out;
  }
  catch (const Standard_Failure& x)
  {
      return std::nullopt;
  }
}

// A four-sided G0 fill with two opposite straight sides: the ruled surface between the other two, each in its own
// parameter, which is its Coons patch (live's FILL-ALGO A, four lines: bilinear; B, an arc opposite a line: d3 x 1, the
// arc a C1 cubic of 16 spans). Null for any other boundary (live's plate: a curved quad, c2-surf-intro-examples' Fill 1).
static occ::handle<Geom_BSplineSurface> ruled_g0_fill(const OcShapeList& edges)
{
  if (edges.items.size() != 4)
    return nullptr;
  Bnd_Box box;
  for (const auto& e : edges.items)
    BRepBndLib::Add(e, box);
  const double size = box.IsVoid() ? 1.0 : std::sqrt(box.SquareExtent());
  const double tol  = 1e-7 * size;
  // The loop: edge order[k], reversed or not, running from corner k to corner k + 1.
  std::vector<TopoDS_Edge> es;
  for (const auto& e : edges.items)
    es.push_back(as_edge(e, "fill boundary edge"));
  auto ends = [&](size_t i, bool r) {
    BRepAdaptor_Curve c(es[i]);
    const gp_Pnt a = c.Value(c.FirstParameter()), b = c.Value(c.LastParameter());
    return r ? std::make_pair(b, a) : std::make_pair(a, b);
  };
  std::vector<size_t> order{0};
  std::vector<bool>   rev{false};
  std::vector<bool>   used{true, false, false, false};
  for (int k = 1; k < 4; ++k)
  {
    const gp_Pnt tail = ends(order.back(), rev.back()).second;
    bool         found = false;
    for (size_t i = 0; i < 4 && !found; ++i)
      for (const bool r : {false, true})
        if (!found && !used[i] && ends(i, r).first.Distance(tail) < 1e3 * tol)
          order.push_back(i), rev.push_back(r), used[i] = true, found = true;
    if (!found)
      return nullptr;
  }
  if (ends(order.back(), rev.back()).second.Distance(ends(0, false).first) > 1e3 * tol)
    return nullptr;
  auto straight = [&](size_t k) {
    BRepAdaptor_Curve c(es[order[k]]);
    const gp_Pnt      a = c.Value(c.FirstParameter()), b = c.Value(c.LastParameter());
    if (a.Distance(b) < 1e3 * tol)
      return false;
    const gp_Lin l(a, gp_Dir(gp_Vec(a, b)));
    for (int i = 1; i < 32; ++i)
      if (l.Distance(c.Value(c.FirstParameter() + (c.LastParameter() - c.FirstParameter()) * i / 32.0)) > tol)
        return false;
    return true;
  };
  // The rails: sides 0 and 2 (between straight sides 1 and 3), or 1 and 3; both run from the same straight side.
  const size_t r0 = straight(1) && straight(3) ? 0 : (straight(0) && straight(2) ? 1 : 4);
  if (r0 == 4)
    return nullptr;
  auto rail = [&](size_t k, bool backward) -> occ::handle<Geom_BSplineCurve> {
    const TopoDS_Edge& e = es[order[k]];
    occ::handle<Geom_BSplineCurve> bs;
    if (straight(k))
    {
      const auto [a, b] = ends(order[k], false);
      NCollection_Array1<gp_Pnt> poles(1, 2);
      NCollection_Array1<double> knots(1, 2);
      NCollection_Array1<int>    mults(1, 2);
      poles(1) = a, poles(2) = b, knots(1) = 0, knots(2) = 1, mults(1) = mults(2) = 2;
      bs = new Geom_BSplineCurve(poles, knots, mults, 1);
    }
    else
    {
      double                        a, b;
      TopLoc_Location               loc;
      const occ::handle<Geom_Curve> c = BRep_Tool::Curve(e, loc, a, b);
      if (c.IsNull())
        return nullptr;
      occ::handle<Geom_Curve> t = new Geom_TrimmedCurve(occ::down_cast<Geom_Curve>(c->Transformed(loc.Transformation())), a, b);
      bs = GeomConvert::CurveToBSplineCurve(t);
      if (bs.IsNull() || bs->IsRational())
      {
        // In the curve's own parameter (an arc's angle), as live's 16-span C1 cubic: Hermite through 17 even steps.
        const BRepAdaptor_Curve    ad(e);
        const int                  spans = 16;
        const double               t0 = ad.FirstParameter(), dt = (ad.LastParameter() - t0) / spans;
        NCollection_Array1<gp_Pnt> poles(1, 2 * spans + 2);
        NCollection_Array1<double> knots(1, spans + 1);
        NCollection_Array1<int>    mults(1, spans + 1);
        for (int i = 0; i <= spans; ++i)
        {
          gp_Pnt p;
          gp_Vec d;
          ad.D1(t0 + i * dt, p, d);
          d *= dt / 3;
          poles(2 * i + 1) = i == 0 ? p : p.Translated(-d);
          poles(2 * i + 2) = i == spans ? p : p.Translated(d);
          knots(i + 1) = double(i) / spans;
          mults(i + 1) = i == 0 || i == spans ? 4 : 2;
        }
        bs = new Geom_BSplineCurve(poles, knots, mults, 3);
      }
    }
    if (rev[k] != backward)
      bs->Reverse();
    return bs;
  };
  const occ::handle<Geom_BSplineCurve> c0 = rail(r0, false), c1 = rail(r0 + 2, true);
  if (c0.IsNull() || c1.IsNull())
    return nullptr;
  try
  {
    GeomFill_Generator gen;
    gen.AddCurve(c0);
    gen.AddCurve(c1);
    gen.Perform(Precision::PConfusion());
    return occ::down_cast<Geom_BSplineSurface>(gen.Surface());
  }
  catch (const Standard_Failure&)
  {
    return nullptr;
  }
}

// A boundary off any plane whose edges all lie on one cylinder (an arc's, or a tangent support's): that cylinder inside
// it, as live (fill-algo 12-10: a 60° × 40 mm hole in a cylinder R 50, and a 6-sided L-shaped one, are filled by the
// exact cylinder at G0 and G1 alike). Null where none fits.
static std::optional<TopoDS_Face> cylinder_fill(const OcShapeList& edges, const OcShapeList& supports,
                                                rust::Slice<const int32_t> orders)
{
  std::vector<TopoDS_Edge> es;
  Bnd_Box                  box;
  for (const auto& e : edges.items)
  {
    es.push_back(as_edge(e, "fill boundary edge"));
    BRepBndLib::Add(e, box);
  }
  const double size = box.IsVoid() ? 1.0 : std::sqrt(box.SquareExtent());
  const double tol  = 1e-7 * size;
  // In any order (the list form joins them as they connect).
  BRepBuilderAPI_MakeWire        mw;
  NCollection_List<TopoDS_Shape> all;
  for (const TopoDS_Edge& e : es)
    all.Append(e);
  mw.Add(all);
  if (!mw.IsDone() || !mw.Wire().Closed() || BRepLib_FindSurface(mw.Wire(), tol, true).Found())
    return std::nullopt;
  std::vector<gp_Cylinder> cands;
  for (const TopoDS_Edge& e : es)
    if (const BRepAdaptor_Curve c(e); c.GetType() == GeomAbs_Circle)
      cands.emplace_back(gp_Ax3(c.Circle().Position()), c.Circle().Radius());
  for (const auto& f : supports.items)
    if (!f.IsNull())
      if (const BRepAdaptor_Surface s(TopoDS::Face(f), false); s.GetType() == GeomAbs_Cylinder)
        cands.push_back(s.Cylinder());
  auto on = [&](const gp_Cylinder& cy, const gp_Pnt& p) { return std::abs(gp_Lin(cy.Axis()).Distance(p) - cy.Radius()) < tol; };
  for (const gp_Cylinder& cy : cands)
  {
    bool fits = true;
    for (const TopoDS_Edge& e : es)
    {
      const BRepAdaptor_Curve c(e);
      for (int k = 0; k <= 8 && fits; ++k)
        fits = on(cy, c.Value(c.FirstParameter() + (c.LastParameter() - c.FirstParameter()) * k / 8));
    }
    // A tangent or curvature edge only beside the same cylinder.
    for (size_t i = 0; i < es.size() && fits; ++i)
      if (i < orders.size() && orders[i] != 0)
      {
        if (i >= supports.items.size() || supports.items[i].IsNull())
          fits = false;
        else if (const BRepAdaptor_Surface s(TopoDS::Face(supports.items[i]), false); s.GetType() != GeomAbs_Cylinder)
          fits = false;
        else
          fits = s.Cylinder().Axis().IsParallel(cy.Axis(), 1e-9) && std::abs(s.Cylinder().Radius() - cy.Radius()) < tol
                 && gp_Lin(cy.Axis()).Distance(s.Cylinder().Location()) < tol;
      }
    if (!fits)
      continue;
    // The seam opposite the boundary's middle.
    gp_XYZ mid(0, 0, 0);
    int    n = 0;
    for (const TopoDS_Edge& e : es)
    {
      const BRepAdaptor_Curve c(e);
      mid += c.Value(0.5 * (c.FirstParameter() + c.LastParameter())).XYZ();
      ++n;
    }
    const gp_Ax1 ax  = cy.Axis();
    gp_Vec       off = gp_Vec(ax.Location(), gp_Pnt(mid / n));
    off -= gp_Vec(ax.Direction()) * off.Dot(gp_Vec(ax.Direction()));
    if (off.Magnitude() < tol)
      continue;
    const occ::handle<Geom_CylindricalSurface> surf =
        new Geom_CylindricalSurface(gp_Ax3(ax.Location(), ax.Direction(), gp_Dir(off.Reversed())), cy.Radius());
    // Inside the boundary, not the rest of the cylinder: less than half its band (the wire either way round).
    double z0 = 1e300, z1 = -1e300;
    for (const TopoDS_Edge& e : es)
    {
      const BRepAdaptor_Curve c(e);
      for (int k = 0; k <= 8; ++k)
      {
        const double z = gp_Vec(ax.Location(), c.Value(c.FirstParameter() + (c.LastParameter() - c.FirstParameter()) * k / 8)).Dot(gp_Vec(ax.Direction()));
        z0 = std::min(z0, z), z1 = std::max(z1, z);
      }
    }
    for (const TopoDS_Wire& w : {mw.Wire(), TopoDS::Wire(mw.Wire().Reversed())})
    {
      BRepBuilderAPI_MakeFace mf(surf, w, true);
      if (!mf.IsDone())
        continue;
      ShapeFix_Face fix(mf.Face());
      fix.FixOrientationMode() = 0;
      fix.Perform();
      const TopoDS_Face face = fix.Face();
      GProp_GProps      g;
      BRepGProp::SurfaceProperties(face, g);
      if (g.Mass() > 0 && g.Mass() < M_PI * cy.Radius() * (z1 - z0) && BRepCheck_Analyzer(face).IsValid())
        return face;
    }
  }
  return std::nullopt;
}

OpOut op_fill(const OcShapeList& edges, const OcShapeList& supports,
              rust::Slice<const int32_t> orders, rust::Slice<const double> points,
              const OcShapeList& guides)
{
  if (edges.items.empty())
    fail_invalid("fill needs boundary edges");
  if (points.size() % 3 != 0)
    fail_invalid("fill points must be (x, y, z) triples");
  if (std::getenv("NOSHAPE_DUMP_OPS"))
  {
    TopoDS_Compound c;
    BRep_Builder    bb;
    bb.MakeCompound(c);
    for (const auto& f : supports.items)
      if (!f.IsNull())
        bb.Add(c, f);
    for (const auto& e : edges.items)
      bb.Add(c, e);
    std::ostringstream p;
    p << "fill orders";
    for (const int32_t o : orders)
      p << " " << o;
    dump_op("fill", c, edges.items, p.str());
  }
  if (guides.items.empty() && points.empty())
    if (const std::optional<TopoDS_Face> f = cylinder_fill(edges, supports, orders))
    {
      std::vector<TopoDS_Shape> args(edges.items.begin(), edges.items.end());
      return make_result(args, *f, nullptr);
    }
  // Tangent as far as the corners allow (order 3 on every edge, 3 or 4 of them): a Coons patch tangent to each support
  // (GeomFill_ConstrainedFilling), for the fills OCCT's plate can't build: the plate is a displacement over a plane
  // fitted to the boundary, so it can't leave a boundary square to it (G1 to a box's four walls, live 1739 FI2).
  if (!orders.empty() && std::all_of(orders.begin(), orders.end(), [](int32_t o) { return o == 3; }))
  {
    const size_t n = edges.items.size();
    if ((n != 3 && n != 4) || supports.items.size() != n)
      fail_op("fill: tangency to the supports needs three or four boundary edges");
    std::vector<occ::handle<GeomFill_Boundary>> bounds;
    for (size_t i = 0; i < n; ++i)
    {
      const TopoDS_Edge& e = as_edge(edges.items[i], "fill boundary edge");
      const TopoDS_Face& f = as_face(supports.items[i], "fill support face");
      double             a, b;
      const occ::handle<Geom2d_Curve> pc = BRep_Tool::CurveOnSurface(e, f, a, b);
      if (pc.IsNull())
        fail_op("fill: a boundary edge isn't on its support face");
      occ::handle<Geom2dAdaptor_Curve> c2 = new Geom2dAdaptor_Curve(pc, a, b);
      occ::handle<GeomAdaptor_Surface> sf = new GeomAdaptor_Surface(BRep_Tool::Surface(f));
      bounds.push_back(new GeomFill_BoundWithSurf(Adaptor3d_CurveOnSurface(c2, sf), 1e-4, 1e-2));
    }
    occ::handle<Geom_BSplineSurface> surf;
    if (n == 4 && !std::getenv("NOSHAPE_FILL_CONSTRAINED"))
      surf = g1_coons_fill(edges, supports);
    if (surf.IsNull())
    {
      GeomFill_ConstrainedFilling cf(8, 2);
      if (n == 3)
        cf.Init(bounds[0], bounds[1], bounds[2], true);
      else
        cf.Init(bounds[0], bounds[1], bounds[2], bounds[3], true);
      surf = cf.Surface();
    }
    if (surf.IsNull())
      fail_op("fill surface failed");
    BRepBuilderAPI_MakeFace mf(surf, Precision::Confusion());
    if (!mf.IsDone())
      fail_op("fill surface failed");
    std::vector<TopoDS_Shape> args(edges.items.begin(), edges.items.end());
    return make_result(args, mf.Face(), nullptr);
  }
  if (guides.items.empty() && points.empty() && std::all_of(orders.begin(), orders.end(), [](int32_t o) { return o == 0; }))
    if (const occ::handle<Geom_BSplineSurface> surf = ruled_g0_fill(edges); !surf.IsNull())
    {
      BRepBuilderAPI_MakeFace mf(surf, Precision::Confusion());
      if (mf.IsDone())
      {
        std::vector<TopoDS_Shape> args(edges.items.begin(), edges.items.end());
        return make_result(args, mf.Face(), nullptr);
      }
    }
  // Through, tangent or curvature continuous on every edge, nothing else (Onshape's G1 fill of a setback corner, its G2
  // fill of c2-body-draft-naming's corner): Parasolid's fill.
  if (guides.items.empty() && points.empty() && supports.items.size() == edges.items.size() && !legacy_rim_seams()
      && std::all_of(orders.begin(), orders.end(), [](int32_t o) { return o >= 0 && o <= 2; }))
  {
    std::vector<TopoDS_Edge> es;
    std::vector<TopoDS_Face> fs;
    std::vector<bool>        g2;
    for (size_t i = 0; i < edges.items.size(); ++i)
    {
      es.push_back(as_edge(edges.items[i], "fill boundary edge"));
      fs.push_back(i < orders.size() && orders[i] >= 1 && !supports.items[i].IsNull() ? as_face(supports.items[i], "fill support face") : TopoDS_Face());
      g2.push_back(i < orders.size() && orders[i] == 2);
    }
    if (const std::optional<TopoDS_Face> f = fair_g1_fill(es, fs, false, g2))
    {
      std::vector<TopoDS_Shape> args(edges.items.begin(), edges.items.end());
      return make_result(args, *f, nullptr);
    }
  }
  // Guide curves are met to modelling tolerance (live "psb (10-24 d)":
  // within 1e-4 mm): more points on them, more iterations, a finer surface.
  const bool guided = !guides.items.empty();
  Bnd_Box    box;
  for (const auto& e : edges.items)
    BRepBndLib::Add(e, box);
  const double              size = box.IsVoid() ? 1.0 : std::sqrt(box.SquareExtent());
  BRepOffsetAPI_MakeFilling mk(3, guided ? 40 : 15, guided ? 6 : 2, false, 1e-5, guided ? 2e-6 * size : 1e-4, 1e-2, 1e-1,
                               guided ? 10 : 8, guided ? 30 : 9);
  for (size_t i = 0; i < edges.items.size(); ++i)
  {
    const TopoDS_Edge& e   = as_edge(edges.items[i], "fill boundary edge");
    int                ord = i < orders.size() ? orders[i] : 0;
    GeomAbs_Shape      c   = ord >= 2 ? GeomAbs_G2 : (ord == 1 ? GeomAbs_G1 : GeomAbs_C0);
    if (i < supports.items.size() && !supports.items[i].IsNull())
      mk.Add(e, as_face(supports.items[i], "fill support face"), c, true);
    else
    {
      if (c != GeomAbs_C0)
        fail_invalid("tangent/curvature fill continuity requires a support face");
      mk.Add(e, c, true);
    }
  }
  for (size_t i = 0; i + 2 < points.size(); i += 3)
    mk.Add(gp_Pnt(points[i], points[i + 1], points[i + 2]));
  // Guide curves the surface passes through (free, not boundary).
  for (const auto& g : guides.items)
    mk.Add(as_edge(g, "fill guide edge"), GeomAbs_C0, false);
  mk.Build();
  if (!mk.IsDone())
    fail_op("fill surface failed (boundary not closed?)");
  std::vector<TopoDS_Shape> args;
  for (const auto& e : edges.items)
    args.push_back(e);
  HHist h = history_of(args, mk);
  return make_result(args, mk.Shape(), h.get());
}

// One non-rational B-spline along a chain of edges, its parameter 0..1; null where the chain doesn't join. A rational
// edge (an arc) is fitted on its own parameter, as live's boundary surface takes an arc (its angle; live bsurf-g1-second-
// derivative-1201: a cubic of 7 poles within 0.24 um of R 50, the patch the bilinear Coons patch of those sides).
static occ::handle<Geom_BSplineCurve> coons_side(const std::vector<TopoDS_Edge>& es)
{
  std::vector<occ::handle<Geom_BSplineCurve>> cs;
  for (const TopoDS_Edge& e : es)
  {
    double                  a, b;
    occ::handle<Geom_Curve> c = BRep_Tool::Curve(e, a, b);
    if (c.IsNull())
      return nullptr;
    const occ::handle<Geom_TrimmedCurve> trimmed = new Geom_TrimmedCurve(c, a, b);
    occ::handle<Geom_BSplineCurve>       bs = GeomConvert::CurveToBSplineCurve(trimmed);
    if (!bs.IsNull() && bs->IsRational())
    {
      GeomConvert_ApproxCurve approx(trimmed, 1e-9, GeomAbs_C2, 100, 5);
      bs = approx.HasResult() ? approx.Curve() : nullptr;
    }
    if (bs.IsNull() || bs->IsRational())
      return nullptr;
    if (e.Orientation() == TopAbs_REVERSED)
      bs->Reverse();
    cs.push_back(bs);
  }
  if (cs.empty())
    return nullptr;
  GeomConvert_CompCurveToBSplineCurve join(cs[0]);
  std::vector<bool>                   used(cs.size(), false);
  used[0] = true;
  for (size_t pass = 1; pass < cs.size(); ++pass)
    for (size_t i = 1; i < cs.size(); ++i)
      if (!used[i] && join.Add(cs[i], 1e-6))
        used[i] = true;
  if (std::find(used.begin(), used.end(), false) != used.end())
    return nullptr;
  const occ::handle<Geom_BSplineCurve> c = join.BSplineCurve();
  if (c->IsRational())
    return nullptr;
  NCollection_Array1<double> knots = c->Knots();
  BSplCLib::Reparametrize(0.0, 1.0, knots);
  return new Geom_BSplineCurve(c->Poles(), knots, c->Multiplicities(), c->Degree());
}

// The two opposite sides of a patch on one degree and one knot vector.
static void coons_match(const occ::handle<Geom_BSplineCurve>& a, const occ::handle<Geom_BSplineCurve>& b)
{
  const int d = std::max(a->Degree(), b->Degree());
  a->IncreaseDegree(d);
  b->IncreaseDegree(d);
  for (const auto& [x, y] : {std::pair{a, b}, std::pair{b, a}})
    for (int i = 1; i <= y->NbKnots(); ++i)
      x->InsertKnot(y->Knot(i), y->Multiplicity(i), 1e-9, false);
}

// The Greville abscissae of a curve's knots (where its control points sit along 0..1): a linear function's
// coefficients in its basis.
static std::vector<double> coons_greville(const occ::handle<Geom_BSplineCurve>& c)
{
  const NCollection_Array1<double> t = c->KnotSequence();
  const int                        p = c->Degree();
  std::vector<double>              g(c->NbPoles());
  for (int i = 0; i < c->NbPoles(); ++i)
  {
    double s = 0.0;
    for (int k = 1; k <= p; ++k)
      s += t(t.Lower() + i + k);
    g[i] = s / p;
  }
  return g;
}

OpOut op_coons(const OcShapeList& edges, rust::Slice<const uint32_t> counts)
{
  // Live's Boundary surface of two U and two V profiles is the bilinearly blended Coons patch of the four
  // (c2-surf-workshop-boundary: four cubic Béziers, one bicubic patch 4 x 4 poles, 3762.61 mm2; its grid is the Coons
  // formula's). Sides in the order u0, u1 (opposite), v0, v1.
  if (counts.size() != 4)
    fail_invalid("a Coons patch needs four sides");
  std::vector<occ::handle<Geom_BSplineCurve>> side;
  size_t                                      at = 0;
  for (const uint32_t n : counts)
  {
    std::vector<TopoDS_Edge> es;
    for (uint32_t i = 0; i < n; ++i, ++at)
    {
      if (at >= edges.items.size())
        fail_invalid("Coons side counts exceed the edges");
      es.push_back(as_edge(edges.items[at], "Coons side edge"));
    }
    side.push_back(n == 0 ? nullptr : coons_side(es));
    if (n > 0 && side.back().IsNull())
      fail_op("Coons patch: a side isn't one non-rational curve");
  }
  // A side of no edges is the point where its two neighbours meet (a three-sided patch: c2-surfaces-lofts-projected's
  // Boundary surface 1 of two U profiles meeting at a point and one V profile).
  for (size_t k = 0; k < 4; ++k)
  {
    if (!side[k].IsNull())
      continue;
    const occ::handle<Geom_BSplineCurve>& a = side[k < 2 ? 2 : 0];
    const occ::handle<Geom_BSplineCurve>& b = side[k < 2 ? 3 : 1];
    if (a.IsNull() || b.IsNull())
      fail_invalid("a Coons patch has at most one point side");
    std::optional<gp_Pnt> corner;
    for (const gp_Pnt& p : {a->StartPoint(), a->EndPoint()})
      if (p.Distance(b->StartPoint()) < 1e-6 || p.Distance(b->EndPoint()) < 1e-6)
        corner = p;
    if (!corner)
      fail_op("Coons patch: the sides don't meet at four corners");
    NCollection_Array1<gp_Pnt> poles(1, 2);
    poles.Init(*corner);
    NCollection_Array1<double> knots(1, 2);
    knots(1) = 0.0;
    knots(2) = 1.0;
    NCollection_Array1<int> mults(1, 2);
    mults.Init(2);
    side[k] = new Geom_BSplineCurve(poles, knots, mults, 1);
  }
  occ::handle<Geom_BSplineCurve>& u0 = side[0];
  occ::handle<Geom_BSplineCurve>& u1 = side[1];
  occ::handle<Geom_BSplineCurve>& v0 = side[2];
  occ::handle<Geom_BSplineCurve>& v1 = side[3];
  const double tol = 1e-6;
  auto meets = [&](const gp_Pnt& a, const gp_Pnt& b) { return a.Distance(b) < tol; };
  if (!meets(u0->StartPoint(), v0->StartPoint()) && !meets(u0->StartPoint(), v0->EndPoint()))
    std::swap(v0, v1);
  if (meets(u0->StartPoint(), v0->EndPoint()))
    v0->Reverse();
  if (meets(u0->EndPoint(), v1->EndPoint()))
    v1->Reverse();
  if (meets(v0->EndPoint(), u1->EndPoint()))
    u1->Reverse();
  if (!meets(u0->StartPoint(), v0->StartPoint()) || !meets(u0->EndPoint(), v1->StartPoint())
      || !meets(u1->StartPoint(), v0->EndPoint()) || !meets(u1->EndPoint(), v1->EndPoint()))
    fail_op("Coons patch: the sides don't meet at four corners");
  coons_match(u0, u1);
  coons_match(v0, v1);
  const std::vector<double> gu = coons_greville(u0), gv = coons_greville(v0);
  const int                 nu = u0->NbPoles(), nv = v0->NbPoles();
  const gp_XYZ c00 = u0->StartPoint().XYZ(), c10 = u0->EndPoint().XYZ(), c01 = u1->StartPoint().XYZ(),
               c11 = u1->EndPoint().XYZ();
  NCollection_Array2<gp_Pnt> poles(1, nu, 1, nv);
  for (int i = 1; i <= nu; ++i)
    for (int j = 1; j <= nv; ++j)
    {
      const double s = gu[i - 1], t = gv[j - 1];
      const gp_XYZ p = (1 - t) * u0->Pole(i).XYZ() + t * u1->Pole(i).XYZ() + (1 - s) * v0->Pole(j).XYZ()
                       + s * v1->Pole(j).XYZ()
                       - ((1 - s) * (1 - t) * c00 + s * (1 - t) * c10 + (1 - s) * t * c01 + s * t * c11);
      poles(i, j) = gp_Pnt(p);
    }
  occ::handle<Geom_BSplineSurface> surf = new Geom_BSplineSurface(
    poles, u0->Knots(), v0->Knots(), u0->Multiplicities(), v0->Multiplicities(), u0->Degree(), v0->Degree());
  BRepBuilderAPI_MakeFace mf(surf, Precision::Confusion());
  if (!mf.IsDone())
    fail_op("Coons patch: no face");
  std::vector<TopoDS_Shape> args(edges.items.begin(), edges.items.end());
  return make_result(args, mf.Face(), nullptr);
}

namespace
{
// One side of a held Coons patch: a chain of edges on t in [0, 1] by arc length, and per edge the face it is held to
// (null: not held).
struct HeldSide
{
  std::vector<BRepAdaptor_Curve> cs;
  std::vector<bool>              rev;
  std::vector<double>            len;
  std::vector<double>            t0;  // where each edge starts in t; one more entry, 1
  std::vector<TopoDS_Face>       sup;
  std::vector<double>            sign;  // +1 where T x N runs away from the support's material
  std::vector<bool>              arc;   // runs by arc length, not by its curve's own parameter
  std::vector<double>            span;  // a smoothed edge's first span (smooth_side), 0 for its own knots'
  bool                           flip = false;
  bool                           held = false;
  bool                           g2   = false;  // held in curvature
  // across and d1 by (flip, t): the patch asks for the same parameters many times, each a projection onto the support.
  mutable std::map<std::pair<bool, double>, gp_Vec> across_memo, d1_memo;
  // A projector onto each support within its bounds, its sample grid built once (c2-surf-workshop-singularities'
  // Boundary surface: 393 ms with a projector made afresh per point, 113 with these).
  mutable std::vector<std::unique_ptr<GeomAPI_ProjectPointOnSurf>> proj_memo;
  mutable std::vector<std::array<double, 4>>       uv_memo;

  void uv_bounds(size_t i, double& u0, double& u1, double& v0, double& v1) const
  {
    if (uv_memo.size() != sup.size())
      uv_memo.assign(sup.size(), {1, 0, 0, 0});
    std::array<double, 4>& b = uv_memo[i];
    if (b[0] > b[1])
      BRepTools::UVBounds(sup[i], b[0], b[1], b[2], b[3]);
    u0 = b[0], u1 = b[1], v0 = b[2], v1 = b[3];
  }
  // The support's parameters of the point on it nearest p, within its bounds, else anywhere on its surface.
  bool project(size_t i, const gp_Pnt& p, double& a, double& b) const
  {
    const occ::handle<Geom_Surface> s = BRep_Tool::Surface(sup[i]);
    if (proj_memo.size() != sup.size())
      proj_memo.resize(sup.size());
    if (!proj_memo[i])
    {
      double u0, u1, v0, v1;
      uv_bounds(i, u0, u1, v0, v1);
      proj_memo[i] = std::make_unique<GeomAPI_ProjectPointOnSurf>();
      proj_memo[i]->Init(s, u0, u1, v0, v1);
    }
    GeomAPI_ProjectPointOnSurf& proj = *proj_memo[i];
    proj.Perform(p);
    if (proj.NbPoints() > 0)
    {
      proj.LowerDistanceParameters(a, b);
      return true;
    }
    GeomAPI_ProjectPointOnSurf all(p, s);
    if (all.NbPoints() == 0)
      return false;
    all.LowerDistanceParameters(a, b);
    return true;
  }
  size_t locate(double t, double& w) const
  {
    t        = flip ? 1 - t : t;
    size_t i = 0;
    while (i + 1 < cs.size() && t > t0[i + 1])
      ++i;
    const double x = (t - t0[i]) / (t0[i + 1] - t0[i]), a = cs[i].FirstParameter(), b = cs[i].LastParameter();
    w              = rev[i] ? b - x * (b - a) : a + x * (b - a);
    if (!arc[i])
      return i;
    GCPnts_AbscissaPoint ap(cs[i], (rev[i] ? -x : x) * len[i], rev[i] ? b : a);
    if (ap.IsDone())
      w = ap.Parameter();
    return i;
  }
  gp_Pnt at(double t) const
  {
    double       w;
    const size_t i = locate(t, w);
    return cs[i].Value(w);
  }
  gp_Vec d1(double t) const
  {
    const auto key = std::make_pair(flip, t);
    if (const auto it = d1_memo.find(key); it != d1_memo.end())
      return it->second;
    double       w;
    const size_t i = locate(t, w);
    gp_Pnt       p;
    gp_Vec       v;
    cs[i].D1(w, p, v);
    const double span = (arc[i] ? len[i] / std::max(1e-12, v.Magnitude()) : cs[i].LastParameter() - cs[i].FirstParameter()) / (t0[i + 1] - t0[i]);
    return d1_memo[key] = v * ((rev[i] != flip) ? -span : span);
  }
  bool straight() const
  {
    return std::all_of(cs.begin(), cs.end(), [](const BRepAdaptor_Curve& c) { return c.GetType() == GeomAbs_Line; });
  }
  int degree() const
  {
    int d = 1;
    for (const BRepAdaptor_Curve& c : cs)
      if (c.GetType() == GeomAbs_BSplineCurve || c.GetType() == GeomAbs_BezierCurve)
        d = std::max(d, c.Degree());
    return d;
  }
  // The equal spans of the quintic spline a circle's arc runs as in live: one at 53 degrees, two at 90.
  int arc_spans() const
  {
    if (cs.size() != 1 || cs[0].GetType() != GeomAbs_Circle)
      return 1;
    return (int)std::ceil((cs[0].LastParameter() - cs[0].FirstParameter()) / (M_PI / 3) - 1e-9);
  }
  // The length in t of the side's first span, or its last, by the knots where the curve changes by over 0.01 mm: a curve
  // interpolated through many points (a side of an earlier held patch) has a knot at each.
  double first_span(bool last) const
  {
    const bool               tail = last != flip;
    const size_t             i    = tail ? cs.size() - 1 : 0;
    const BRepAdaptor_Curve& c    = cs[i];
    const double             all  = t0[i + 1] - t0[i];
    if (c.GetType() != GeomAbs_BSplineCurve)
      return all;
    if (span[i] > 0)
      return all * span[i];
    const double                      c0 = c.FirstParameter(), c1 = c.LastParameter();
    const occ::handle<Geom_BSplineCurve> b = occ::down_cast<Geom_BSplineCurve>(c.BSpline()->Copy());
    if (b->IsPeriodic())
      b->SetNotPeriodic();
    b->Segment(c0, c1);
    const bool end = tail != rev[i];
    while (b->NbKnots() > 2 && b->RemoveKnot(end ? b->NbKnots() - 1 : 2, 0, 1e-5))
    {
    }
    const double from = end ? b->Knot(b->NbKnots() - 1) : c0, to = end ? c1 : b->Knot(2);
    return all * (arc[i] ? GCPnts_AbscissaPoint::Length(c, from, to) / len[i] : (to - from) / (c1 - c0));
  }
  // keep with its part along the support's normal at t replaced by the normal acceleration of a curve on the support
  // leaving with velocity d (its normal curvature that way times |d|^2); keep as it is where the normal isn't defined
  // (pinched supports from a little way inside the edge).
  gp_Vec bend(double t, const gp_Vec& d, const gp_Vec& keep) const
  {
    double       w0;
    const size_t i   = locate(t, w0);
    const double mid = 0.5 * (cs[i].FirstParameter() + cs[i].LastParameter());
    const occ::handle<Geom_Surface> s = BRep_Tool::Surface(sup[i]);
    for (const double f : {0.0, 1e-6, 1e-5, 1e-4, 1e-3})
    {
      double a, b;
      if (!project(i, cs[i].Value(w0 + (mid - w0) * f), a, b))
        continue;
      gp_Pnt q;
      gp_Vec su, sv, suu, svv, suv;
      s->D2(a, b, q, su, sv, suu, svv, suv);
      gp_Vec n = su.Crossed(sv);
      if (n.Magnitude() < 1e-12)
        continue;
      n.Normalize();
      const double g11 = su.Dot(su), g12 = su.Dot(sv), g22 = sv.Dot(sv), det = g11 * g22 - g12 * g12;
      if (std::abs(det) < 1e-24)
        continue;
      const double x = (d.Dot(su) * g22 - d.Dot(sv) * g12) / det, y = (d.Dot(sv) * g11 - d.Dot(su) * g12) / det;
      return keep - n * n.Dot(keep) + n * n.Dot(suu * (x * x) + suv * (2 * x * y) + svv * (y * y));
    }
    return keep;
  }
  // How far the side's second derivative at an end is off its own support: next to nothing for a curve on it, more for
  // an edge an earlier Split fitted in pieces that meet in their tangents only.
  double off_support(double t) const
  {
    const double h = t < 0.5 ? 1e-4 : -1e-4;
    const gp_Vec d = d1(t), dd = (d1(t + h) * 4 - d * 3 - d1(t + 2 * h)) / (2 * h);
    return (bend(t, d, dd) - dd).Magnitude();
  }
  // T x N at edge i's parameter w, or a null vector where the support's normal isn't defined there.
  gp_Vec across_at(size_t i, double w, gp_Pnt& p) const
  {
    gp_Vec tg;
    cs[i].D1(w, p, tg);
    if (rev[i])
      tg.Reverse();
    const occ::handle<Geom_Surface> s = BRep_Tool::Surface(sup[i]);
    double                          a, b;
    if (!project(i, p, a, b))
      return gp_Vec();
    gp_Pnt q;
    gp_Vec su, sv;
    s->D1(a, b, q, su, sv);
    const gp_Vec d = tg.Crossed(su.Crossed(sv));
    return d.Magnitude() < 1e-12 ? gp_Vec() : d.Normalized();
  }
  // The same, where the support is pinched to a point (c2-surf-workshop-pipe's Boundary surface - Bottom): its limit from
  // a little way inside the edge.
  gp_Vec raw_across(size_t i, double w, gp_Pnt& p) const
  {
    const double mid = 0.5 * (cs[i].FirstParameter() + cs[i].LastParameter());
    for (const double f : {0.0, 1e-6, 1e-5, 1e-4, 1e-3})
    {
      const gp_Vec d = across_at(i, w + (mid - w) * f, p);
      if (d.Magnitude() > 0.5)
        return d;
    }
    return gp_Vec();
  }
  // Which way T x N leaves each support's material, tried a little way off each edge's middle.
  bool find_signs()
  {
    sign.assign(cs.size(), 0.0);
    for (size_t i = 0; i < cs.size(); ++i)
    {
      const double w   = 0.5 * (cs[i].FirstParameter() + cs[i].LastParameter());
      const double eps = std::max(1e-6, 1e-3 * len[i]);
      gp_Pnt       p;
      const gp_Vec d = raw_across(i, w, p);
      if (d.Magnitude() < 0.5)
        return false;
      const occ::handle<Geom_Surface> s = BRep_Tool::Surface(sup[i]);
      for (const double side : {1.0, -1.0})
      {
        GeomAPI_ProjectPointOnSurf proj(p.Translated(d * (side * eps)), s);
        if (proj.NbPoints() == 0)
          continue;
        double a, b;
        proj.LowerDistanceParameters(a, b);
        if (BRepClass_FaceClassifier(sup[i], gp_Pnt2d(a, b), 1e-9).State() == TopAbs_IN)
        {
          sign[i] = -side;
          break;
        }
      }
      if (sign[i] == 0.0)
        return false;
    }
    return true;
  }
  // The unit direction continuing the support beyond the side at t, square to it in the support's tangent plane.
  gp_Vec across(double t) const
  {
    const auto key = std::make_pair(flip, t);
    if (const auto it = across_memo.find(key); it != across_memo.end())
      return it->second;
    double       w;
    const size_t i = locate(t, w);
    gp_Pnt       p;
    return across_memo[key] = raw_across(i, w, p) * sign[i];
  }
};

// Whether a side runs along e by arc length, as live: a conic, or a curve where two faces cut each other (one that is no
// isoline of the face it is held to). Lines and circles run the same either way, a spline by its own parameter.
bool by_arc_length(const TopoDS_Edge& e, const TopoDS_Face& f)
{
  const GeomAbs_CurveType type = BRepAdaptor_Curve(e).GetType();
  if (type == GeomAbs_Line || type == GeomAbs_Circle)
    return false;
  if (type != GeomAbs_BSplineCurve && type != GeomAbs_BezierCurve)
    return true;
  if (f.IsNull())
    return false;
  double                         a, b;
  bool                           stored = false;
  const occ::handle<Geom2d_Curve> pc = BRep_Tool::CurveOnSurface(e, f, a, b, &stored);
  if (pc.IsNull() || !stored)
    return false;
  double u0, u1, v0, v1;
  BRepTools::UVBounds(f, u0, u1, v0, v1);
  const gp_Pnt2d p = pc->Value(a);
  double         du = 0, dv = 0;
  for (int k = 1; k <= 8; ++k)
  {
    const gp_Pnt2d q = pc->Value(a + (b - a) * k / 8);
    du               = std::max(du, std::abs(q.X() - p.X()));
    dv               = std::max(dv, std::abs(q.Y() - p.Y()));
  }
  return du > 1e-4 * (u1 - u0) && dv > 1e-4 * (v1 - v0);
}

// A held side's edge whose pieces meet in their tangents only, as an earlier Split's do, as one smooth spline of degree 7 (by
// arc length where the side runs so), at most 0.001 mm off: the blend reads third derivatives (c2-surf-workshop-singularities:
// 968 mm2, smooth 965, live 964).
// span: the length of the coarsest such spline's spans that stays within 0.01 mm (of the edge's 1), 0 for an edge left as it is.
BRepAdaptor_Curve smooth_side(const TopoDS_Edge& e, bool arc, double len, double& span)
{
  span = 0;
  BRepAdaptor_Curve c(e);
  if (c.GetType() != GeomAbs_BSplineCurve || c.IsPeriodic())
    return c;
  const occ::handle<Geom_BSplineCurve> b = c.BSpline();
  bool                                 smooth = true;
  for (int i = b->FirstUKnotIndex() + 1; i < b->LastUKnotIndex(); ++i)
    smooth = smooth && b->Multiplicity(i) <= b->Degree() - 2;
  if (smooth)
    return c;
  const int           deg = 7, m = 200;
  const double        a = c.FirstParameter(), z = c.LastParameter();
  std::vector<gp_XYZ> pts;
  for (int k = 0; k <= m; ++k)
  {
    double w = a + (z - a) * k / m;
    if (arc && k > 0 && k < m)
    {
      GCPnts_AbscissaPoint ap(c, len * k / m, a);
      if (!ap.IsDone())
        return c;
      w = ap.Parameter();
    }
    pts.push_back(c.Value(w).XYZ());
  }
  std::vector<std::pair<double, occ::handle<Geom_BSplineCurve>>> fits;
  for (int spans : {1, 2, 3, 4, 6, 8, 12, 16, 24})
  {
    const int                  np = spans + deg;
    NCollection_Array1<double> knots(1, spans + 1), flat(1, np + deg + 1);
    NCollection_Array1<int>    mults(1, spans + 1);
    for (int i = 0; i <= spans; ++i)
    {
      knots(i + 1) = (double)i / spans;
      mults(i + 1) = i == 0 || i == spans ? deg + 1 : 1;
    }
    BSplCLib::KnotSequence(knots, mults, flat);
    // Least squares with both ends kept.
    math_Matrix M(1, np - 2, 1, np - 2, 0.0), rhs(1, np - 2, 1, 3, 0.0), basis(1, 1, 1, deg + 1);
    for (int k = 1; k < m; ++k)
    {
      int first = 0;
      BSplCLib::EvalBsplineBasis(0, deg + 1, flat, (double)k / m, first, basis);
      gp_XYZ r = pts[(size_t)k];
      for (int q = 0; q <= deg; ++q)
        if (first + q == 1 || first + q == np)
          r -= (first + q == 1 ? pts.front() : pts.back()) * basis(1, q + 1);
      for (int p = 0; p <= deg; ++p)
      {
        const int row = first + p - 1;
        if (row < 1 || row > np - 2)
          continue;
        for (int x = 1; x <= 3; ++x)
          rhs(row, x) += basis(1, p + 1) * r.Coord(x);
        for (int q = 0; q <= deg; ++q)
          if (const int col = first + q - 1; col >= 1 && col <= np - 2)
            M(row, col) += basis(1, p + 1) * basis(1, q + 1);
      }
    }
    math_Gauss g(M);
    if (!g.IsDone())
      return c;
    NCollection_Array1<gp_Pnt> poles(1, np);
    poles(1) = gp_Pnt(pts.front());
    poles(np) = gp_Pnt(pts.back());
    math_Vector y(1, np - 2), s(1, np - 2);
    for (int x = 1; x <= 3; ++x)
    {
      for (int i = 1; i <= np - 2; ++i)
        y(i) = rhs(i, x);
      g.Solve(y, s);
      for (int i = 1; i <= np - 2; ++i)
      {
        gp_Pnt& p = poles.ChangeValue(i + 1);
        p.SetCoord(x, s(i));
      }
    }
    const occ::handle<Geom_BSplineCurve> f = new Geom_BSplineCurve(poles, knots, mults, deg);
    double                               off = 0;
    for (int k = 1; k < m; ++k)
      off = std::max(off, f->Value((double)k / m).XYZ().Subtracted(pts[(size_t)k]).Modulus());
    if (off < 1e-5 && span == 0)
      span = 1.0 / spans;
    fits.emplace_back(off, f);
    if (off < 1e-8)
      break;
  }
  // The coarsest about as near as the finest: more spans only follow the edge's own error.
  if (fits.back().first < 1e-6)
    for (const auto& [off, f] : fits)
      if (off < 1e-8 || off < 1.5 * fits.back().first)
        return BRepAdaptor_Curve(BRepBuilderAPI_MakeEdge(f).Edge());
  span = 0;
  return c;
}

// The edges as one chain from an end, or false where they don't chain.
bool held_side(const std::vector<TopoDS_Edge>& es, const std::vector<TopoDS_Face>& fs, const std::vector<bool>& g2, bool old_blend, HeldSide& out)
{
  const double tol  = 1e-6;
  auto         ends = [&](size_t i) {
    BRepAdaptor_Curve c(es[i]);
    return std::make_pair(c.Value(c.FirstParameter()), c.Value(c.LastParameter()));
  };
  auto shared = [&](const gp_Pnt& p, size_t not_i) {
    for (size_t j = 0; j < es.size(); ++j)
      if (j != not_i && (ends(j).first.Distance(p) < tol || ends(j).second.Distance(p) < tol))
        return true;
    return false;
  };
  size_t first     = 0;
  bool   first_rev = false;
  for (size_t i = 0; i < es.size(); ++i)
  {
    const auto [a, b] = ends(i);
    if (!shared(a, i))
    {
      first     = i;
      first_rev = false;
      break;
    }
    if (!shared(b, i))
    {
      first     = i;
      first_rev = true;
      break;
    }
  }
  std::vector<bool> used(es.size(), false);
  size_t            i = first;
  bool              r = first_rev;
  for (size_t k = 0; k < es.size(); ++k)
  {
    used[i] = true;
    out.cs.emplace_back(es[i]);
    out.rev.push_back(r);
    out.sup.push_back(fs[i]);
    out.arc.push_back(by_arc_length(es[i], fs[i]));
    out.g2 = (k == 0 || out.g2) && g2[i];
    out.len.push_back(GCPnts_AbscissaPoint::Length(out.cs.back()));
    out.span.push_back(0);
    if (!old_blend && !fs[i].IsNull())
      out.cs.back() = smooth_side(es[i], out.arc.back(), out.len.back(), out.span.back());
    const gp_Pnt tail = r ? ends(i).first : ends(i).second;
    if (k + 1 == es.size())
      break;
    bool found = false;
    for (size_t j = 0; j < es.size() && !found; ++j)
    {
      if (used[j])
        continue;
      const auto [a, b] = ends(j);
      if (a.Distance(tail) < tol || b.Distance(tail) < tol)
      {
        i     = j;
        r     = b.Distance(tail) < tol;
        found = true;
      }
    }
    if (!found)
      return false;
  }
  if (old_blend)
    out.arc.assign(es.size(), out.g2);
  double total = 0;
  for (double l : out.len)
    total += l;
  if (total < 1e-9)
    return false;
  out.t0.push_back(0);
  for (double l : out.len)
    out.t0.push_back(out.t0.back() + l / total);
  out.t0.back() = 1;
  out.held      = std::all_of(out.sup.begin(), out.sup.end(), [](const TopoDS_Face& f) { return !f.IsNull(); });
  return !out.held || out.find_signs();
}
} // namespace

OpOut op_coons_held(const OcShapeList& edges, rust::Slice<const uint32_t> counts, const OcShapeList& supports,
                    rust::Slice<const double> magnitudes, rust::Slice<const uint8_t> curvature, bool old_blend)
{
  // Boundary surface of two U and two V profiles with sides held to faces: Coons' patch, its blend across a direction
  // the polynomial of what holds there (live): linear between free sides, quadratic with one side held, cubic with both.
  // A held side's cross derivative is the plain patch's put in the support's tangent plane, times its magnitude. Each
  // edge of a side runs by its own parameter or by arc length (by_arc_length). The
  // twists are Gregory's, so both held sides at a corner keep their cross derivatives (live holds G1 to 0.05 deg).
  // old_blend: v0.4.110's patch to the last digit, for studios saved with the older revolve edges: cubic across a
  // direction where either side is held, the magnitude on the part across the side only, a side held in curvature run by
  // arc length and bent in the fitted surface's third pole row.
  if (counts.size() != 4 || magnitudes.size() != 4 || supports.items.size() != edges.items.size() ||
      curvature.size() != edges.items.size())
    fail_invalid("a held Coons patch needs four sides, their supports and magnitudes");
  HeldSide side[4];
  size_t   at = 0;
  for (size_t k = 0; k < 4; ++k)
  {
    std::vector<TopoDS_Edge> es;
    std::vector<TopoDS_Face> fs;
    std::vector<bool>        g2;
    for (uint32_t i = 0; i < counts[k]; ++i, ++at)
    {
      if (at >= edges.items.size())
        fail_invalid("Coons side counts exceed the edges");
      es.push_back(as_edge(edges.items[at], "Coons side edge"));
      fs.push_back(supports.items[at].IsNull() ? TopoDS_Face() : TopoDS::Face(supports.items[at]));
      g2.push_back(curvature[at] != 0 && !fs.back().IsNull());
    }
    if (es.empty() || !held_side(es, fs, g2, old_blend, side[k]))
      fail_op("held Coons patch: a side isn't one chain of edges with its supports");
  }
  HeldSide &c0 = side[0], &c1 = side[1], &g0 = side[2], &g1 = side[3];
  const double tol   = 1e-6;
  auto         meets = [&](const gp_Pnt& a, const gp_Pnt& b) { return a.Distance(b) < tol; };
  if (!meets(c0.at(0), g0.at(0)) && !meets(c0.at(0), g0.at(1)))
    std::swap(g0, g1);
  if (meets(c0.at(0), g0.at(1)))
    g0.flip = true;
  if (meets(c0.at(1), g1.at(1)))
    g1.flip = true;
  if (meets(g0.at(1), c1.at(1)))
    c1.flip = true;
  if (!meets(c0.at(0), g0.at(0)) || !meets(c0.at(1), g1.at(0)) || !meets(c1.at(0), g0.at(1)) || !meets(c1.at(1), g1.at(1)))
    fail_op("held Coons patch: the sides don't meet at four corners");
  const bool hv = c0.held || c1.held, hu = g0.held || g1.held;
  // Cross derivatives of the held sides: dS/dv along v = 0, 1 (E) and dS/du along u = 0, 1 (F). It leans along the side
  // as the plain patch's does (live's pipe Bottom up to 47 deg off square). A magnitude m multiplies it by
  // 1 + (m - 1) (2 y - y^2 / 2), y = x (1 - x), without the square between straight sides: the sides across keep theirs
  // at the corners (fitted to live's bsurf-mag-1207: exact between straight sides, else within 0.06 mm).
  auto in_plane = [&](const HeldSide& s, double x, const gp_Vec& d, double mag) {
    const gp_Vec a = s.across(x), t = s.d1(x);
    const gp_Vec l = t.Magnitude() > 1e-12 ? t.Normalized() : t;
    if (old_blend)
      return a * (mag * d.Dot(a)) + l * d.Dot(l);
    const size_t mate = &s - side < 2 ? 0 : 2;
    const double y    = x * (1 - x);
    return (a * d.Dot(a) + l * d.Dot(l)) * (1 + (mag - 1) * (2 * y - (side[mate].straight() && side[mate + 1].straight() ? 0 : 0.5 * y * y)));
  };
  auto E = [&](int j, double u) {
    const HeldSide& s = j == 0 ? c0 : c1;
    const gp_Vec    chord(c0.at(u), c1.at(u));
    if (!s.held)
      return old_blend ? chord : gp_Vec();
    const gp_Vec d = chord + g0.d1(j) * (1 - u) + g1.d1(j) * u - gp_Vec(g0.at(0), g0.at(1)) * (1 - u) - gp_Vec(g1.at(0), g1.at(1)) * u;
    return in_plane(s, u, d, magnitudes[(size_t)j]);
  };
  auto F = [&](int i, double v) {
    const HeldSide& s = i == 0 ? g0 : g1;
    const gp_Vec    chord(g0.at(v), g1.at(v));
    if (!s.held)
      return old_blend ? chord : gp_Vec();
    const gp_Vec d = chord + c0.d1(i) * (1 - v) + c1.d1(i) * v - gp_Vec(c0.at(0), c0.at(1)) * (1 - v) - gp_Vec(c1.at(0), c1.at(1)) * v;
    return in_plane(s, v, d, magnitudes[2 + (size_t)i]);
  };
  // The u data meet the U sides' own derivatives at the corners (else the patch would leave those sides there), and the
  // v data the V sides' where both directions are Hermite: the differences faded linearly along the side, on a held
  // side in its (across, along) frame so the derivative stays in the support's tangent plane.
  const gp_Vec e00 = E(0, 0), e01 = E(0, 1), e10 = E(1, 0), e11 = E(1, 1);
  const gp_Vec f00 = F(0, 0), f01 = F(0, 1), f10 = F(1, 0), f11 = F(1, 1);
  auto         fade = [&](const HeldSide& s, double x, const gp_Vec& at0, const gp_Vec& at1) {
    if (!s.held)
      return at0 * (1 - x) + at1 * x;
    auto along = [&](double y) {
      const gp_Vec d = s.d1(y);
      return d.Magnitude() > 1e-12 ? d.Normalized() : d;
    };
    const gp_Vec a0 = s.across(0), a1 = s.across(1), l0 = along(0), l1 = along(1);
    return s.across(x) * (at0.Dot(a0) * (1 - x) + at1.Dot(a1) * x) + along(x) * (at0.Dot(l0) * (1 - x) + at1.Dot(l1) * x);
  };
  auto Ec = [&](int j, double u) {
    const gp_Vec e = E(j, u);
    if (!hu)
      return e;
    return e + fade(j == 0 ? c0 : c1, u, g0.d1(j) - (j == 0 ? e00 : e10), g1.d1(j) - (j == 0 ? e01 : e11));
  };
  auto Fc = [&](int i, double v) {
    const gp_Vec f = F(i, v);
    return f + fade(i == 0 ? g0 : g1, v, c0.d1(i) - (i == 0 ? f00 : f10), c1.d1(i) - (i == 0 ? f01 : f11));
  };
  const int           n = 41;
  std::vector<double> t(n);
  for (int i = 0; i < n; ++i)
    t[(size_t)i] = (double)i / (n - 1);
  // The data along each direction at the grid's parameters: values at 0, 1, then cross derivatives at 0, 1.
  std::vector<std::array<gp_XYZ, 4>> du(n), dv(n);
  for (int k = 0; k < n; ++k)
  {
    const double x = t[(size_t)k];
    du[(size_t)k]  = {g0.at(x).XYZ(), g1.at(x).XYZ(), hu ? Fc(0, x).XYZ() : gp_XYZ(), hu ? Fc(1, x).XYZ() : gp_XYZ()};
    dv[(size_t)k]  = {c0.at(x).XYZ(), c1.at(x).XYZ(), hv ? Ec(0, x).XYZ() : gp_XYZ(), hv ? Ec(1, x).XYZ() : gp_XYZ()};
  }
  const double h  = 1e-4;
  auto         d1 = [&](auto&& f, double x) {
    const double s = x < 0.5 ? 1 : -1;
    return (f(x + s * h) * 4 - f(x) * 3 - f(x + 2 * s * h)) * (s / (2 * h));
  };
  // M[a][b]: the a-th u datum (value at 0, at 1, d/du at 0, at 1) of the b-th v datum. The twists d(dS/dv)/du (Tu) and
  // d(dS/du)/dv (Tv) differ where the corners disagree: Gregory's blend takes Tu on the side u = a, Tv on v = b.
  auto vdata = [&](int b, double u) {
    return b == 0 ? gp_Vec(c0.at(u).XYZ()) : b == 1 ? gp_Vec(c1.at(u).XYZ()) : hv ? Ec(b - 2, u) : gp_Vec();
  };
  auto udata = [&](int a, double v) {
    return a == 0 ? gp_Vec(g0.at(v).XYZ()) : a == 1 ? gp_Vec(g1.at(v).XYZ()) : hu ? Fc(a - 2, v) : gp_Vec();
  };
  gp_XYZ M[4][4], Tu[2][2], Tv[2][2];
  for (int b = 0; b < 4; ++b)
    for (int a = 0; a < 4; ++a)
    {
      const double x  = a % 2;
      auto         fv = [&](double u) { return vdata(b, u); };
      auto         fu = [&](double v) { return udata(a, v); };
      gp_Vec       m  = a < 2 ? fv(x) : b < 2 ? (b == 0 ? c0 : c1).d1(x) : (d1(fv, x) + d1(fu, b % 2)) * 0.5;
      M[a][b]         = m.XYZ();
      if (a >= 2 && b >= 2)
      {
        Tu[a - 2][b - 2] = d1(fv, x).XYZ();
        Tv[a - 2][b - 2] = d1(fu, b % 2).XYZ();
      }
    }
  auto basis = [&](const HeldSide& at0, const HeldSide& at1, double x, double out[4]) {
    const double x2 = x * x, x3 = x2 * x, y = 1 - x;
    out[0] = y;
    out[1] = x;
    out[2] = out[3] = 0;
    if ((at0.held && at1.held) || (old_blend && (at0.held || at1.held)))
    {
      out[0] = 1 - 3 * x2 + 2 * x3;
      out[1] = 3 * x2 - 2 * x3;
      out[2] = x - 2 * x2 + x3;
      out[3] = x3 - x2;
    }
    else if (at0.held)
    {
      out[0] = 1 - x2;
      out[1] = x2;
      out[2] = x * y;
    }
    else if (at1.held)
    {
      out[0] = y * y;
      out[1] = 1 - y * y;
      out[3] = -x * y;
    }
  };
  // The patch at (u, v) from the u data at v and the v data at u.
  auto blend = [&](const std::array<gp_XYZ, 4>& ud, const std::array<gp_XYZ, 4>& vd, double u, double v) {
    double bu[4], bv[4];
    basis(g0, g1, u, bu);
    basis(c0, c1, v, bv);
    gp_XYZ r;
    for (int a = 0; a < 4; ++a)
      r += ud[(size_t)a] * bu[a] + vd[(size_t)a] * bv[a];
    for (int a = 0; a < 4; ++a)
      for (int b = 0; b < 4; ++b)
        if (bu[a] != 0 && bv[b] != 0)
        {
          gp_XYZ       m  = M[a][b];
          const double gu = std::abs(u - (a - 2)), gv = std::abs(v - (b - 2));
          if (a >= 2 && b >= 2 && gu + gv > 1e-12)
            m = (Tv[a - 2][b - 2] * gu + Tu[a - 2][b - 2] * gv) / (gu + gv);
          r -= m * (bu[a] * bv[b]);
        }
    return r;
  };
  // A side held in curvature adds its second cross derivative to the blend across it, as live: the patch's own there,
  // its part along the support's normal the support's (N kn |D|^2). bends[k]: that change along side k (c0, c1, g0, g1).
  auto                bent = [&](size_t k) { return side[k].g2 && !old_blend; };
  const double        hb   = 3e-3;
  std::vector<gp_XYZ> bends[4];
  gp_XYZ              ends[4][2][3];  // its value, slope and second derivative along the side at both ends
  for (size_t k = 0; k < 4; ++k)
  {
    if (!bent(k))
      continue;
    const bool            along_u = k < 2;
    const int             w       = (int)(k % 2);
    const double          in      = w == 0 ? hb : -hb;
    std::array<gp_XYZ, 4> inward[4];  // the data across the side, at the side and three steps in
    for (int q = 0; q < 4; ++q)
      for (int a = 0; a < 4; ++a)
        inward[q][(size_t)a] = (along_u ? udata(a, w + q * in) : vdata(a, w + q * in)).XYZ();
    auto change = [&](double x, const std::array<gp_XYZ, 4>& along) {
      gp_XYZ c[4];
      for (int q = 0; q < 4; ++q)
        c[q] = along_u ? blend(inward[q], along, x, w + q * in) : blend(along, inward[q], w + q * in, x);
      const gp_Vec d2((c[0] * 2 - c[1] * 5 + c[2] * 4 - c[3]) / (hb * hb));
      return (side[k].bend(x, along[(size_t)(2 + w)], d2) - d2).XYZ();
    };
    for (int i = 0; i < n; ++i)
      bends[k].push_back(change(t[(size_t)i], (along_u ? dv : du)[(size_t)i]));
    for (int e = 0; e < 2; ++e)
    {
      gp_XYZ       f[4];
      const double step = e == 0 ? hb : -hb;
      for (int q = 0; q < 4; ++q)
      {
        std::array<gp_XYZ, 4> along;
        for (int a = 0; a < 4; ++a)
          along[(size_t)a] = (along_u ? vdata(a, e + q * step) : udata(a, e + q * step)).XYZ();
        f[q] = change(e + q * step, along);
      }
      ends[k][e][0] = f[0];
      ends[k][e][1] = (f[1] * 4 - f[0] * 3 - f[2]) / (2 * step);
      ends[k][e][2] = (f[0] * 2 - f[1] * 5 + f[2] * 4 - f[3]) / (step * step);
    }
  }
  // The patch's degree along the sides of a direction (0: c0, c1).
  auto degree = [&](size_t mate) { return std::max(5, std::max(side[mate].degree(), side[mate + 1].degree())); };
  // Where a corner's other side bends otherwise the change gives way in the end pole over the first knot span of the
  // sides along it (live's (1 - u / u1)^5), and where that side is held also in the next, so its derivative across
  // stays. The blend takes the change less its cubic Hermite along the side (left[k]), which only the side's own pole
  // row has.
  std::vector<gp_XYZ> left[4];
  for (size_t k = 0; k < 4; ++k)
  {
    if (!bent(k))
      continue;
    const size_t mate = k < 2 ? 0 : 2;
    const int    deg  = degree(mate);
    left[k].resize((size_t)n);
    for (size_t e = 0; e < 2; ++e)
    {
      gp_XYZ*      f     = ends[k][e];
      const bool   other = side[2 - mate + e].held;
      // (A change its own curve's error explains is no other bend: it gives way over the whole side. Over a short span it
      // would be blown up, c2-surf-workshop-singularities' 986 mm2 for live's 964.)
      const bool   same  = other && f[0].Modulus() < 2 * side[2 - mate + e].off_support((double)(k % 2));
      const double span  = same ? 1 : std::min(side[mate].first_span(e == 1), side[mate + 1].first_span(e == 1));
      const double s     = e == 0 ? span : -span;
      const gp_XYZ p0 = f[0], p1 = other ? p0 + f[1] * (s / deg) : gp_XYZ();
      f[1] -= (p1 - p0) * (deg / s);
      f[2] -= (p0 - p1 * 2) * (deg * (deg - 1) / (s * s));
      for (int i = 0; i < n; ++i)
      {
        const double x = e == 0 ? t[(size_t)i] : 1 - t[(size_t)i], y = x / span, z = 1 - y;
        if (z > 0)
          bends[k][(size_t)i] -= (p0 * z + p1 * (deg * y)) * std::pow(z, deg - 1);
        left[k][(size_t)i] += f[1] * ((e == 0 ? 1 : -1) * x * (1 - x) * (1 - x));
      }
    }
    for (int i = 0; i < n; ++i)
      bends[k][(size_t)i] -= left[k][(size_t)i];
    const gp_XYZ s0 = ends[k][0][1], s1 = ends[k][1][1];
    ends[k][0][2] += s0 * 4 + s1 * 2;
    ends[k][1][2] -= s0 * 2 + s1 * 4;
  }
  gp_XYZ corner[2][2];
  for (size_t a = 0; a < 2; ++a)
    for (size_t b = 0; b < 2; ++b)
      if (bent(2 + a) && bent(b))
        corner[a][b] = (ends[b][a][2] + ends[2 + a][b][2]) * 0.5;
  // The third pole's basis function of the splines along a direction, x from one of its ends: a second derivative 1 there,
  // gone after the first span, or running on over the simple knots of an arc's quintic.
  auto third_pole = [&](size_t mate, bool last, double x) {
    const int deg = degree(mate), spans = std::max(side[mate].arc_spans(), side[mate + 1].arc_spans());
    if (spans > 1 && deg == 5)
    {
      std::array<double, 7> knot{};
      for (int i = 1; i <= 3; ++i)
        knot[(size_t)i + 3] = std::min(1.0, (double)i / spans);
      std::array<double, 6> b{};
      for (size_t i = 0; i < 6; ++i)
        b[i] = x >= knot[i] && x < knot[i + 1] ? 1 : 0;
      auto part = [](double a, double len) { return len > 0 ? a / len : 0; };
      for (size_t d = 1; d <= 5; ++d)
        for (size_t i = 0; i + d < 6; ++i)
          b[i] = part(x - knot[i], knot[i + d] - knot[i]) * b[i] + part(knot[i + d + 1] - x, knot[i + d + 1] - knot[i + 1]) * b[i + 1];
      return b[0] * knot[4] * knot[5] / 20;
    }
    const double span = std::min(side[mate].first_span(last), side[mate + 1].first_span(last)), y = x / span, z = 1 - y;
    return z > 0 ? 0.5 * span * span * y * y * std::pow(z, deg - 2) : 0.0;
  };
  // The own pole row of a side across the patch.
  std::vector<double> own[4];
  for (size_t k = 0; k < 4; ++k)
  {
    if (!bent(k))
      continue;
    const size_t mate = k < 2 ? 2 : 0;
    const bool   last = k % 2 == 1;
    for (double x : t)
      own[k].push_back(third_pole(mate, last, last ? 1 - x : x));
  }
  // The blend of a second derivative at end w of a direction: value and slope 0 at both ends, and at the other end the
  // second derivative too where that one is held in curvature.
  auto bend_basis = [](bool other, int w, double x) {
    const double y = w == 0 ? x : 1 - x, z = 1 - y;
    return other ? 0.5 * y * y * z * z * z : 0.5 * y * y * z * z;
  };
  NCollection_Array2<gp_Pnt> grid(1, n, 1, n);
  for (int i = 0; i < n; ++i)
    for (int j = 0; j < n; ++j)
    {
      const double u = t[(size_t)i], v = t[(size_t)j];
      gp_XYZ       r = blend(du[(size_t)j], dv[(size_t)i], u, v);
      double       ku[2], kv[2];
      for (size_t a = 0; a < 2; ++a)
      {
        ku[a] = bent(2 + a) ? bend_basis(bent(3 - a), (int)a, u) : 0;
        kv[a] = bent(a) ? bend_basis(bent(1 - a), (int)a, v) : 0;
        if (bent(2 + a))
          r += bends[2 + a][(size_t)j] * ku[a] + left[2 + a][(size_t)j] * own[2 + a][(size_t)i];
        if (bent(a))
          r += bends[a][(size_t)i] * kv[a] + left[a][(size_t)i] * own[a][(size_t)j];
      }
      for (size_t a = 0; a < 2; ++a)
        for (size_t b = 0; b < 2; ++b)
          r -= corner[a][b] * (ku[a] * kv[b]);
      grid(i + 1, j + 1) = gp_Pnt(r);
    }
  GeomAPI_PointsToBSplineSurface fit;
  fit.Interpolate(grid, Approx_IsoParametric);
  if (!fit.IsDone())
    fail_op("held Coons patch: no surface through its grid");
  occ::handle<Geom_BSplineSurface> surf = fit.Surface();
  // (old_blend) A side held in curvature: per pole row across it, the pole next but one to the side moved along the support's normal
  // so the row bends across as the support does there (C'' = k |C'|^2 N, as the loft matches curvature); the patch
  // stays as fitted beyond the first spans. Rows at the corners lie on the adjacent sides.
  auto bend = [&](const HeldSide& s, bool along_v, bool last) {
    if (!old_blend || !s.g2 || surf->UDegree() != 3 || surf->VDegree() != 3)
      return;
    const NCollection_Array1<double>& ka = along_v ? surf->UKnotSequence() : surf->VKnotSequence();
    const NCollection_Array1<double>& kb = along_v ? surf->VKnotSequence() : surf->UKnotSequence();
    const int    na = along_v ? surf->NbUPoles() : surf->NbVPoles(), nb = along_v ? surf->NbVPoles() : surf->NbUPoles();
    auto         ua = [&](int j) { return ka(ka.Lower() + j); };
    auto         ub = [&](int j) { return kb(kb.Lower() + j); };
    const double a = last ? ua(na + 2) - ua(na - 1) : ua(4) - ua(1), b = last ? ua(na + 1) - ua(na - 2) : ua(5) - ua(2);
    const double b0 = ub(0), b1 = ub(nb + 3);
    for (int q = 2; q < nb; ++q)
    {
      auto pole = [&](int k) {
        const int r = last ? na + 1 - k : k;
        return along_v ? surf->Pole(r, q).XYZ() : surf->Pole(q, r).XYZ();
      };
      const gp_XYZ p0 = pole(1), p1 = pole(2), p2 = pole(3);
      const gp_Vec d1((p1 - p0) * (3 / a)), d2(((p2 - p1) * (3 / b) - (p1 - p0) * (3 / a)) * (2 / a));
      const double g = (ub(q) + ub(q + 1) + ub(q + 2)) / 3;
      const gp_Pnt p(p2 + (s.bend((g - b0) / (b1 - b0), d1, d2) - d2).XYZ() * (a * b / 6));
      const int    r = last ? na - 2 : 3;
      if (along_v)
        surf->SetPole(r, q, p);
      else
        surf->SetPole(q, r, p);
    }
  };
  bend(c0, false, false);
  bend(c1, false, true);
  bend(g0, true, false);
  bend(g1, true, true);
  BRepBuilderAPI_MakeFace mf(surf, Precision::Confusion());
  if (!mf.IsDone())
    fail_op("held Coons patch: no face");
  std::vector<TopoDS_Shape> args(edges.items.begin(), edges.items.end());
  return make_result(args, mf.Face(), nullptr);
}

OpOut op_rib(const OcShape& base, const OcShape& wire, const PlaneF& plane, P3 d1, P3 d2,
             bool fuse)
{
  require_non_null(base.shape, "rib base");
  TopoDS_Wire             w  = as_wire(wire.shape, "rib profile");
  occ::handle<Geom_Plane> gp = new Geom_Plane(to_pln(plane));
  BRepFeat_MakeLinearForm form;
  form.Init(base.shape, w, gp, to_vec(d1), to_vec(d2), fuse ? 1 : 0, true);
  form.Perform();
  if (!form.IsDone())
    fail_op("rib failed (profile must touch the base on both ends)");
  std::vector<TopoDS_Shape> args{base.shape, w};
  HHist                     h = history_of(args, form);
  return make_result(args, form.Shape(), h.get());
}

OpOut op_join_target_seam_splits(const OcShape& sheet, const OcShape& target)
{
  require_non_null(sheet.shape, "sheet");
  require_non_null(target.shape, "target");
  HHist              hist;
  const TopoDS_Shape res = join_target_seam_splits(sheet.shape, target.shape, hist, true);
  return make_result({sheet.shape}, res, hist.get());
}

// Where two curves meet nearest to `near_to` (halfway between them where they only pass by each other). Searched from
// there, never over the whole curves: OCCT's global search over two of them didn't end (asm-scissor-lift 404ddb's Move
// face 2).
static bool meet_near(const occ::handle<Geom_Curve>& a, const occ::handle<Geom_Curve>& b, const gp_Pnt& near_to, gp_Pnt& out)
{
  const occ::handle<Geom_Curve> c[2] = {a, b};
  auto within = [&](int k, double u) {
    return c[k]->IsPeriodic() ? u : std::min(std::max(u, c[k]->FirstParameter()), c[k]->LastParameter());
  };
  double best_gap = 1e300, best_far = 1e300;
  auto from = [&](double u, double v) {
    double x[2] = {u, v};
    double gap  = c[0]->Value(u).Distance(c[1]->Value(v));
    for (int step = 0; step < 60; ++step)
    {
      gp_Pnt p, q;
      gp_Vec du, dv;
      c[0]->D1(x[0], p, du);
      c[1]->D1(x[1], q, dv);
      const gp_Vec r(q, p);
      const double uu = du.SquareMagnitude(), vv = dv.SquareMagnitude(), uv = du.Dot(dv), det = uu * vv - uv * uv;
      if (uu <= 0 || vv <= 0)
        break;
      double s[2];
      if (det > 1e-12 * uu * vv)
      {
        s[0] = (uv * dv.Dot(r) - vv * du.Dot(r)) / det;
        s[1] = (uu * dv.Dot(r) - uv * du.Dot(r)) / det;
      }
      else
      {
        s[0] = -du.Dot(r) / uu;
        s[1] = 0;
      }
      bool   closer = false;
      double f      = 1;
      for (int halved = 0; halved < 30 && !closer; ++halved, f /= 2)
      {
        const double y0 = within(0, x[0] + f * s[0]), y1 = within(1, x[1] + f * s[1]);
        const double g  = c[0]->Value(y0).Distance(c[1]->Value(y1));
        if (g < gap)
        {
          closer = true;
          x[0]   = y0;
          x[1]   = y1;
          gap    = g;
        }
      }
      if (!closer || gap < 1e-13)
        break;
    }
    const gp_Pnt m((c[0]->Value(x[0]).XYZ() + c[1]->Value(x[1]).XYZ()) / 2);
    const double away = m.Distance(near_to);
    const bool   meets = gap <= 1e-7, met = best_gap <= 1e-7;
    if (meets && met ? away < best_far : gap < best_gap)
    {
      best_gap = gap;
      best_far = away;
      out      = m;
    }
  };
  GeomAPI_ProjectPointOnCurve pa(near_to, a), pb(near_to, b);
  const double                u0 = pa.NbPoints() > 0 ? pa.LowerDistanceParameter() : within(0, 0);
  const double                v0 = pb.NbPoints() > 0 ? pb.LowerDistanceParameter() : within(1, 0);
  from(u0, v0);
  if (best_gap <= 1e-7)
    return true;
  // From starts spread along each curve's whole length (an unbounded one's within a few times the way to the other).
  const double reach = 4 * (c[0]->Value(u0).Distance(c[1]->Value(v0)) + near_to.Distance(c[0]->Value(u0)));
  auto starts = [&](int k, double at) {
    double lo = c[k]->FirstParameter(), hi = c[k]->LastParameter();
    if (Precision::IsInfinite(lo) || Precision::IsInfinite(hi))
    {
      gp_Pnt p;
      gp_Vec d;
      c[k]->D1(at, p, d);
      const double w = reach / std::max(d.Magnitude(), 1e-12);
      lo             = std::max(lo, at - w);
      hi             = std::min(hi, at + w);
    }
    std::vector<double> us;
    for (int i = 0; i <= 32; ++i)
      us.push_back(lo + (hi - lo) * i / 32);
    return us;
  };
  const std::vector<double> us = starts(0, u0), vs = starts(1, v0);
  std::vector<gp_Pnt>       q;
  for (double v : vs)
    q.push_back(c[1]->Value(v));
  for (double u : us)
  {
    const gp_Pnt p      = c[0]->Value(u);
    size_t       near_v = 0;
    for (size_t j = 1; j < q.size(); ++j)
      if (p.SquareDistance(q[j]) < p.SquareDistance(q[near_v]))
        near_v = j;
    from(u, vs[near_v]);
  }
  return best_gap < 1e300;
}

// A curve that counts its points: past `most` of them, by both curves of a pair, an error.
class CountedCurve : public Adaptor3d_Curve
{
public:
  CountedCurve(const occ::handle<Geom_Curve>& of, int& points, int most) : c(of), n(points), limit(most) {}
  double FirstParameter() const override { return c.FirstParameter(); }
  double LastParameter() const override { return c.LastParameter(); }
  GeomAbs_Shape Continuity() const override { return c.Continuity(); }
  int NbIntervals(const GeomAbs_Shape s) const override { return c.NbIntervals(s); }
  void Intervals(NCollection_Array1<double>& to, const GeomAbs_Shape s) const override { c.Intervals(to, s); }
  occ::handle<Adaptor3d_Curve> Trim(const double a, const double b, const double tol) const override { return c.Trim(a, b, tol); }
  bool IsClosed() const override { return c.IsClosed(); }
  bool IsPeriodic() const override { return c.IsPeriodic(); }
  double Period() const override { return c.Period(); }
  double Resolution(const double r) const override { return c.Resolution(r); }
  GeomAbs_CurveType GetType() const override { return c.GetType(); }
  gp_Lin Line() const override { return c.Line(); }
  gp_Circ Circle() const override { return c.Circle(); }
  gp_Elips Ellipse() const override { return c.Ellipse(); }
  gp_Hypr Hyperbola() const override { return c.Hyperbola(); }
  gp_Parab Parabola() const override { return c.Parabola(); }
  int Degree() const override { return c.Degree(); }
  bool IsRational() const override { return c.IsRational(); }
  int NbPoles() const override { return c.NbPoles(); }
  int NbKnots() const override { return c.NbKnots(); }
  occ::handle<Geom_BezierCurve> Bezier() const override { return c.Bezier(); }
  occ::handle<Geom_BSplineCurve> BSpline() const override { return c.BSpline(); }
  occ::handle<Geom_OffsetCurve> OffsetCurve() const override { return c.OffsetCurve(); }
  gp_Pnt EvalD0(const double u) const override { return count(), c.EvalD0(u); }
  Geom_Curve::ResD1 EvalD1(const double u) const override { return count(), c.EvalD1(u); }
  Geom_Curve::ResD2 EvalD2(const double u) const override { return count(), c.EvalD2(u); }
  Geom_Curve::ResD3 EvalD3(const double u) const override { return count(), c.EvalD3(u); }
  gp_Vec EvalDN(const double u, const int k) const override { return count(), c.EvalDN(u, k); }

private:
  void count() const
  {
    if (++n > limit)
      fail_op("two curves' search took too long");
  }
  GeomAdaptor_Curve c;
  int&              n;
  int               limit;
};

// Halfway between two curves where they are nearest, searched over the whole of both. The search doesn't end on some
// pairs (asm-scissor-lift 404ddb's Move face 2): an error past a count of points.
static bool meet_anywhere(const occ::handle<Geom_Curve>& a, const occ::handle<Geom_Curve>& b, gp_Pnt& out)
{
  int                points = 0;
  const CountedCurve ca(a, points, 200'000), cb(b, points, 200'000);
  Extrema_ExtCC      x(ca, cb, Precision::PConfusion(), Precision::PConfusion());
  if (!x.IsDone() || x.NbExt() == 0)
    return false;
  int best = 1;
  for (int i = 2; i <= x.NbExt(); ++i)
    if (x.SquareDistance(i) < x.SquareDistance(best))
      best = i;
  Extrema_POnCurv p, q;
  x.Points(best, p, q);
  out = gp_Pnt((p.Value().XYZ() + q.Value().XYZ()) / 2);
  return true;
}

// Faces turned or moved rigidly in place (Move face's tweak): each moved face gets its surface's image, an edge between
// a moved and a staying face their surfaces' intersection, a vertex on a staying edge that edge's crossing with the
// moved surface (else where the new edges meet); a bounded B-spline beside a moved face runs on by `ext` so the moved
// face still meets it. No new topology: fails where the faces would need it.
class FaceTweak : public BRepTools_Modification
{
public:
  ShapeIMap  moved;
  gp_Trsf    t;
  bool       ok  = true;
  // As before v0.4.117: a corner searched over its curves' whole length, its edges' ranges and turns left as they come.
  bool       anywhere = false;
  std::string why;
  ShapeAncMap ef, vf;
  NCollection_DataMap<TopoDS_Shape, occ::handle<Geom_Curve>, TopTools_ShapeMapHasher>   curves;
  NCollection_DataMap<TopoDS_Shape, gp_Pnt, TopTools_ShapeMapHasher>                    points;
  NCollection_DataMap<TopoDS_Shape, occ::handle<Geom_Surface>, TopTools_ShapeMapHasher> made;

  bool is_moved(const TopoDS_Shape& f) const { return moved.Contains(f.Oriented(TopAbs_FORWARD)); }
  // A face put onto a neighbour's own surface (a deleted face's gap closed by that neighbour): their shared edges stay,
  // and so do the vertices on that neighbour.
  NCollection_DataMap<TopoDS_Shape, TopoDS_Shape, TopTools_ShapeMapHasher> onto;
  bool                                                                     rev_wires = false;
  void move_onto(const TopoDS_Face& f, const TopoDS_Face& to, const occ::handle<Geom_Surface>& s)
  {
    moved.Add(f.Oriented(TopAbs_FORWARD));
    onto.Bind(f.Oriented(TopAbs_FORWARD), to);
    made.Bind(f.Oriented(TopAbs_FORWARD), s);
  }
  // A face given a larger surface it lies on (its parameters kept): its edges and vertices stay.
  ShapeIMap in_place;
  void      extend(const TopoDS_Face& f, const occ::handle<Geom_Surface>& s)
  {
    moved.Add(f.Oriented(TopAbs_FORWARD));
    in_place.Add(f.Oriented(TopAbs_FORWARD));
    made.Bind(f.Oriented(TopAbs_FORWARD), s);
  }
  bool onto_neighbour(const TopoDS_Shape& f, const TopoDS_Shape& n) const
  {
    const TopoDS_Shape k = f.Oriented(TopAbs_FORWARD);
    return onto.IsBound(k) && onto(k).IsSame(n);
  }
  occ::handle<Geom_Surface> new_surface(const TopoDS_Face& f)
  {
    const TopoDS_Shape key = f.Oriented(TopAbs_FORWARD);
    if (made.IsBound(key))
      return made(key);
    TopLoc_Location           l;
    occ::handle<Geom_Surface> s = occ::down_cast<Geom_Surface>(BRep_Tool::Surface(f, l)->Copy());
    if (!l.IsIdentity())
      s->Transform(l.Transformation());
    if (is_moved(f))
      s->Transform(t);
    made.Bind(key, s);
    return s;
  }
  // The range of an edge on a closed new curve that runs over the curve's seam or all the way round (a hole's rim): its
  // ends' nearest parameters alone ran backwards or not at all (asm-scissor-lift 404ddb's Move face 2).
  NCollection_DataMap<TopoDS_Shape, gp_XY, TopTools_ShapeMapHasher> spans;
  void round_the_seam(const TopoDS_Edge& e, occ::handle<Geom_Curve> c, double u1, double u2, bool whole)
  {
    if (!whole && u2 > u1)
      return;
    if (const auto tc = occ::down_cast<Geom_TrimmedCurve>(c); !tc.IsNull() && tc->BasisCurve()->IsPeriodic()
        && tc->LastParameter() - tc->FirstParameter() > tc->BasisCurve()->Period() - 1e-9)
      c = occ::down_cast<Geom_Curve>(tc->BasisCurve()->Copy());
    if (!c->IsPeriodic())
    {
      const double first = c->FirstParameter(), last = c->LastParameter(), near_end = 1e-9 * (last - first);
      if (Precision::IsInfinite(first) || Precision::IsInfinite(last) || c->Value(first).Distance(c->Value(last)) > 1e-7)
        return;
      if (u2 - first <= near_end)
        u2 = last;
      if (last - u1 <= near_end)
        u1 = first;
      if (u2 > u1 && (!whole || u2 - u1 >= last - first - 2 * near_end))
      {
        spans.Bind(e, gp_XY(u1, u2));
        return;
      }
      const auto b = occ::down_cast<Geom_BSplineCurve>(c->Copy());
      if (b.IsNull())
        return;
      b->SetPeriodic();
      c = b;
    }
    u2 = whole ? u1 + c->Period() : u2 + c->Period() * std::ceil((u1 - u2) / c->Period());
    if (u2 <= u1)
      u2 += c->Period();
    curves.Bind(e, new Geom_TrimmedCurve(c, u1, u2));
    spans.Bind(e, gp_XY(u1, u2));
  }
  void prepare(const TopoDS_Shape& shape)
  {
    whole = shape;
    TopExp::MapShapesAndAncestors(shape, TopAbs_EDGE, TopAbs_FACE, ef);
    TopExp::MapShapesAndAncestors(shape, TopAbs_VERTEX, TopAbs_FACE, vf);
    for (int i = 1; i <= ef.Extent(); ++i)
    {
      const TopoDS_Edge& e  = TopoDS::Edge(ef.FindKey(i));
      const auto&        fs = ef(i);
      int                nm = 0;
      for (const TopoDS_Shape& f : fs)
        nm += is_moved(f) ? 1 : 0;
      if (nm == 0 || nm == fs.Extent())
        continue;
      stop_past_budget();
      if (fs.Extent() != 2 || BRep_Tool::Degenerated(e))
        return fail("an edge of a moved face isn't between two faces");
      const TopoDS_Face a = TopoDS::Face(fs.First()), b = TopoDS::Face(fs.Last());
      const TopoDS_Face m = is_moved(a) ? a : b, s = is_moved(a) ? b : a;
      if (onto_neighbour(m, s) || in_place.Contains(m.Oriented(TopAbs_FORWARD)))
        continue;
      GeomAPI_IntSS ss(new_surface(m), new_surface(s), 1e-7);
      if (!ss.IsDone() || ss.NbLines() == 0)
        return fail("a moved face no longer meets its neighbour");
      BRepAdaptor_Curve c(e);
      gp_Pnt            mid;
      gp_Vec            along;
      c.D1((c.FirstParameter() + c.LastParameter()) / 2, mid, along);
      mid.Transform(t);
      along.Transform(t);
      double            best = 1e300;
      occ::handle<Geom_Curve> pick;
      for (int k = 1; k <= ss.NbLines(); ++k)
      {
        GeomAPI_ProjectPointOnCurve pp(mid, ss.Line(k));
        if (pp.NbPoints() > 0 && pp.LowerDistance() < best)
        {
          best = pp.LowerDistance();
          pick = ss.Line(k);
        }
      }
      if (pick.IsNull())
        return fail("no intersection near an edge");
      // Running as the edge's curve did (its vertices' parameters keep their order).
      {
        GeomAPI_ProjectPointOnCurve pp(mid, pick);
        gp_Pnt                      q;
        gp_Vec                      d;
        pick->D1(pp.LowerDistanceParameter(), q, d);
        if (d.Dot(along) < 0)
          pick = pick->Reversed();
      }
      curves.Bind(e, pick);
    }
    for (int i = 1; i <= vf.Extent(); ++i)
    {
      const TopoDS_Vertex& v   = TopoDS::Vertex(vf.FindKey(i));
      int                  nm = 0;
      for (const TopoDS_Shape& f : vf(i))
        nm += is_moved(f) ? 1 : 0;
      if (nm == 0 || nm == vf(i).Extent())
        continue;
      bool on_neighbour = false;
      for (const TopoDS_Shape& f : vf(i))
        for (const TopoDS_Shape& g : vf(i))
          on_neighbour = on_neighbour || onto_neighbour(f, g);
      bool stays = true;
      for (const TopoDS_Shape& f : vf(i))
        stays = stays && (!is_moved(f) || in_place.Contains(f.Oriented(TopAbs_FORWARD)));
      if (on_neighbour || stays)
        continue;
      const gp_Pnt p0 = BRep_Tool::Pnt(v);
      bool         done = false;
      for (int j = 1; j <= ef.Extent() && !done; ++j)
      {
        const TopoDS_Edge& e = TopoDS::Edge(ef.FindKey(j));
        if (BRep_Tool::Degenerated(e) || (!TopExp::FirstVertex(e).IsSame(v) && !TopExp::LastVertex(e).IsSame(v)))
          continue;
        bool stays = true;
        for (const TopoDS_Shape& f : ef(j))
          stays = stays && !is_moved(f);
        if (!stays)
          continue;
        TopLoc_Location         l;
        double                  f0, l0;
        occ::handle<Geom_Curve> c = BRep_Tool::Curve(e, l, f0, l0);
        if (c.IsNull())
          continue;
        if (!l.IsIdentity())
          c = occ::down_cast<Geom_Curve>(c->Transformed(l.Transformation()));
        double best = 1e300;
        for (const TopoDS_Shape& mf : vf(i))
        {
          if (!is_moved(mf))
            continue;
          GeomAPI_IntCS cs(c, new_surface(TopoDS::Face(mf)));
          for (int k = 1; cs.IsDone() && k <= cs.NbPoints(); ++k)
            if (cs.Point(k).Distance(p0) < best)
            {
              best = cs.Point(k).Distance(p0);
              points.Bind(v, cs.Point(k));
              done = true;
            }
        }
      }
      if (done)
        continue;
      std::vector<occ::handle<Geom_Curve>> cs;
      for (int j = 1; j <= ef.Extent(); ++j)
      {
        const TopoDS_Edge& e = TopoDS::Edge(ef.FindKey(j));
        if ((TopExp::FirstVertex(e).IsSame(v) || TopExp::LastVertex(e).IsSame(v)) && curves.IsBound(e))
          cs.push_back(curves(e));
      }
      if (cs.size() < 2)
        return fail("a moved vertex has no place");
      stop_past_budget();
      gp_Pnt q;
      if (!(anywhere ? meet_anywhere(cs[0], cs[1], q) : meet_near(cs[0], cs[1], p0.Transformed(t), q)))
        return fail("the new edges at a vertex don't meet");
      points.Bind(v, q);
    }
    // A staying edge whose end moves, on a stretch of an unbounded or periodic curve (an earlier tweak's new edge): the
    // whole curve, trimmed again below (a block's side moved after its top: the top's edges stopped short of it).
    for (int i = 1; i <= ef.Extent(); ++i)
    {
      const TopoDS_Edge& e = TopoDS::Edge(ef.FindKey(i));
      TopoDS_Vertex      v1, v2;
      TopExp::Vertices(e, v1, v2);
      if (curves.IsBound(e) || BRep_Tool::Degenerated(e) || v1.IsNull() || v2.IsNull() || (!points.IsBound(v1) && !points.IsBound(v2)))
        continue;
      TopLoc_Location                      l;
      double                               f0, l0;
      const occ::handle<Geom_TrimmedCurve> tc = occ::down_cast<Geom_TrimmedCurve>(BRep_Tool::Curve(e, l, f0, l0));
      if (tc.IsNull())
        continue;
      occ::handle<Geom_Curve> c = occ::down_cast<Geom_Curve>(tc->BasisCurve()->Copy());
      if (!Precision::IsInfinite(c->FirstParameter()) && !Precision::IsInfinite(c->LastParameter()) && !c->IsPeriodic())
        continue;
      if (!l.IsIdentity())
        c->Transform(l.Transformation());
      curves.Bind(e, c);
    }
    // An unbounded new curve (a plane's line across a cylinder) or an open stretch of a periodic one (a circle) trimmed
    // to its edge's new ends: its curves on the faces are projected over its range.
    for (int i = 1; i <= ef.Extent(); ++i)
    {
      const TopoDS_Edge& e = TopoDS::Edge(ef.FindKey(i));
      if (!curves.IsBound(e))
        continue;
      const occ::handle<Geom_Curve> c = curves(e);
      TopoDS_Vertex                 v1, v2;
      TopExp::Vertices(e, v1, v2);
      if (v1.IsNull() || v2.IsNull())
        continue;
      auto at = [&](const TopoDS_Vertex& v) { return points.IsBound(v) ? points(v) : BRep_Tool::Pnt(v); };
      GeomAPI_ProjectPointOnCurve p1(at(v1), c), p2(at(v2), c);
      const bool                  found     = p1.NbPoints() > 0 && p2.NbPoints() > 0;
      const bool                  unbounded = Precision::IsInfinite(c->FirstParameter()) || Precision::IsInfinite(c->LastParameter());
      // (On a face put onto a neighbour, an intersection's B-spline too: it runs on past the neighbour's surface.)
      bool on_onto = false;
      for (const TopoDS_Shape& f : ef(i))
        on_onto = on_onto || onto.IsBound(f.Oriented(TopAbs_FORWARD));
      if (v1.IsSame(v2) || (!unbounded && !c->IsPeriodic() && !on_onto))
      {
        if (found && !anywhere)
          round_the_seam(e, c, p1.LowerDistanceParameter(), p2.LowerDistanceParameter(), v1.IsSame(v2));
        continue;
      }
      if (!found)
        return fail("a new edge's ends are off its curve");
      double u1 = p1.LowerDistanceParameter(), u2 = p2.LowerDistanceParameter();
      if (c->IsPeriodic())
      {
        while (u2 <= u1)
          u2 += c->Period();
        curves.Bind(e, new Geom_TrimmedCurve(c, u1, u2));
        continue;
      }
      const double lo = std::min(u1, u2), hi = std::max(u1, u2), m = 0.1 * (hi - lo) + 1e-6;
      curves.Bind(e, new Geom_TrimmedCurve(c, std::max(lo - m, c->FirstParameter()), std::min(hi + m, c->LastParameter())));
    }
    // A corner that would have to part in two (a plane moved off the corner where four faces meet: a drive bar's round end)
    // can't go along the edges that stay.
    for (int i = 1; !anywhere && i <= ef.Extent(); ++i)
    {
      const TopoDS_Edge& e = TopoDS::Edge(ef.FindKey(i));
      if (curves.IsBound(e) || BRep_Tool::Degenerated(e)
          || std::all_of(ef(i).begin(), ef(i).end(), [&](const TopoDS_Shape& f) { return is_moved(f); }))
        continue;
      double                        f0, l0;
      const occ::handle<Geom_Curve> c = BRep_Tool::Curve(e, f0, l0);
      if (c.IsNull())
        continue;
      for (const TopoDS_Vertex& v : {TopExp::FirstVertex(e), TopExp::LastVertex(e)})
      {
        if (v.IsNull() || !points.IsBound(v))
          continue;
        const gp_Pnt                q = points(v);
        GeomAPI_ProjectPointOnCurve pp(q, c);
        const double off = pp.NbPoints() > 0 ? pp.LowerDistance() : std::min(q.Distance(c->Value(f0)), q.Distance(c->Value(l0)));
        if (off > std::max(1e-7, 2 * std::max(BRep_Tool::Tolerance(v), BRep_Tool::Tolerance(e))))
          return fail("a corner leaves an edge that stays");
      }
    }
  }
  void fail(const char* w)
  {
    ok  = false;
    why = w;
  }
  bool NewSurface(const TopoDS_Face& F, occ::handle<Geom_Surface>& S, TopLoc_Location& L, double& Tol, bool& RevWires, bool& RevFace) override
  {
    if (!is_moved(F))
      return false;
    S        = new_surface(F);
    L        = TopLoc_Location();
    Tol      = BRep_Tool::Tolerance(F);
    RevWires = RevFace = false;
    // (Onto a neighbour: oriented as that neighbour, to be one face with it.)
    const TopoDS_Shape k = F.Oriented(TopAbs_FORWARD);
    if (onto.IsBound(k))
    {
      RevFace  = F.Orientation() != onto(k).Orientation();
      RevWires = RevFace && rev_wires;
    }
    return true;
  }
  bool NewCurve(const TopoDS_Edge& E, occ::handle<Geom_Curve>& C, TopLoc_Location& L, double& Tol) override
  {
    L   = TopLoc_Location();
    Tol = BRep_Tool::Tolerance(E);
    if (curves.IsBound(E))
    {
      C = curves(E);
      return true;
    }
    if (!ef.Contains(E) || BRep_Tool::Degenerated(E))
      return false;
    for (const TopoDS_Shape& f : ef.FindFromKey(E))
      if (!is_moved(f))
        return false;
    TopLoc_Location l;
    double          f0, l0;
    const occ::handle<Geom_Curve> c = BRep_Tool::Curve(E, l, f0, l0);
    if (c.IsNull())
      return false;
    C = occ::down_cast<Geom_Curve>(c->Copy());
    C->Transform(t * l.Transformation());
    return true;
  }
  bool NewPoint(const TopoDS_Vertex& V, gp_Pnt& P, double& Tol) override
  {
    Tol = BRep_Tool::Tolerance(V);
    if (points.IsBound(V))
    {
      P = points(V);
      return true;
    }
    if (!vf.Contains(V))
      return false;
    for (const TopoDS_Shape& f : vf.FindFromKey(V))
      if (!is_moved(f))
        return false;
    P = BRep_Tool::Pnt(V).Transformed(t);
    return true;
  }
  bool NewCurve2d(const TopoDS_Edge& E, const TopoDS_Face& F, const TopoDS_Edge& NewE, const TopoDS_Face& NewF, occ::handle<Geom2d_Curve>& C, double& Tol) override
  {
    Tol = BRep_Tool::Tolerance(E);
    // On a moved face (its surface's image keeps the parameters) an edge that only moved with it keeps its pcurve.
    if (!curves.IsBound(E))
    {
      if (!is_moved(F))
        return false;
      double f0, l0;
      // An edge shared with the neighbour a face went onto: its curve on that neighbour.
      if (onto.IsBound(F.Oriented(TopAbs_FORWARD)))
      {
        C = BRep_Tool::CurveOnSurface(E, TopoDS::Face(onto(F.Oriented(TopAbs_FORWARD))), f0, l0);
        if (C.IsNull())
          return false;
        C = occ::down_cast<Geom2d_Curve>(C->Copy());
        return true;
      }
      C = BRep_Tool::CurveOnSurface(E, F, f0, l0);
      if (C.IsNull())
        return false;
      C = occ::down_cast<Geom2d_Curve>(C->Copy());
      return true;
    }
    double f, l;
    const occ::handle<Geom_Curve> c3 = BRep_Tool::Curve(NewE, f, l);
    if (c3.IsNull())
      return false;
    const occ::handle<Geom_Surface> s = NewF.IsNull() ? new_surface(F) : BRep_Tool::Surface(NewF);
    double tol = Tol;
    C          = GeomProjLib::Curve2d(c3, c3->FirstParameter(), c3->LastParameter(), s, tol);
    Tol        = std::max(Tol, tol);
    if (C.IsNull())
      return false;
    if (anywhere)
      return true;
    // On a round face the turn its old curve was in, as the face's other edges are.
    double                          f0, l0;
    const occ::handle<Geom2d_Curve> was = BRep_Tool::CurveOnSurface(E, F, f0, l0);
    if (!was.IsNull() && !onto.IsBound(F.Oriented(TopAbs_FORWARD)) && (s->IsUPeriodic() || s->IsVPeriodic()))
    {
      const gp_Pnt2d p = was->Value((f0 + l0) / 2), q = C->Value((f + l) / 2);
      const double   u = s->IsUPeriodic() ? s->UPeriod() * std::round((p.X() - q.X()) / s->UPeriod()) : 0;
      const double   v = s->IsVPeriodic() ? s->VPeriod() * std::round((p.Y() - q.Y()) / s->VPeriod()) : 0;
      if (u != 0 || v != 0)
      {
        C = occ::down_cast<Geom2d_Curve>(C->Copy());
        C->Translate(gp_Vec2d(u, v));
      }
    }
    return true;
  }
  bool NewParameter(const TopoDS_Vertex& V, const TopoDS_Edge& E, double& P, double& Tol) override
  {
    Tol = BRep_Tool::Tolerance(V);
    bool edge_moves = curves.IsBound(E);
    if (!edge_moves && ef.Contains(E) && !BRep_Tool::Degenerated(E))
    {
      edge_moves = true;
      for (const TopoDS_Shape& f : ef.FindFromKey(E))
        edge_moves = edge_moves && is_moved(f);
      if (edge_moves)
        return false; // moved rigidly: same parameters
    }
    if (!edge_moves && !points.IsBound(V))
      return false;
    const bool last = (V.Orientation() == TopAbs_REVERSED) != (E.Orientation() == TopAbs_REVERSED);
    if (spans.IsBound(E))
    {
      P = last ? spans(E).Y() : spans(E).X();
      return true;
    }
    const gp_Pnt            q = points.IsBound(V) ? points(V) : BRep_Tool::Pnt(V);
    occ::handle<Geom_Curve> c;
    if (curves.IsBound(E))
      c = curves(E);
    else
    {
      TopLoc_Location l;
      double          f0, l0;
      c = BRep_Tool::Curve(E, l, f0, l0);
      if (c.IsNull())
        return false;
      if (!l.IsIdentity())
        c = occ::down_cast<Geom_Curve>(c->Transformed(l.Transformation()));
    }
    GeomAPI_ProjectPointOnCurve pp(q, c);
    if (pp.NbPoints() == 0)
      return false;
    P = pp.LowerDistanceParameter();
    // (A staying circle's end: the turn its old one was in.)
    if (!anywhere && !curves.IsBound(E) && c->IsPeriodic())
    {
      double f0, l0;
      BRep_Tool::Range(E, f0, l0);
      P += c->Period() * std::round(((last ? l0 : f0) - P) / c->Period());
    }
    return true;
  }
  // The edges of no length at a cone's tip that a corner left (a plane through a drilled hole's axis moved beside it: the
  // hole's end is cut past its tip), taken out of their faces.
  TopoDS_Shape                   whole;
  occ::handle<BRepTools_ReShape> tips;
  void drop_left_tips(BRepTools_Modifier& md)
  {
    for (int i = 1; i <= ef.Extent(); ++i)
    {
      const TopoDS_Edge&  e = TopoDS::Edge(ef.FindKey(i));
      const TopoDS_Vertex v = TopExp::FirstVertex(e);
      if (!BRep_Tool::Degenerated(e) || v.IsNull() || !points.IsBound(v))
        continue;
      const gp_Pnt tip = is_moved(ef(i).First()) ? BRep_Tool::Pnt(v).Transformed(t) : BRep_Tool::Pnt(v);
      if (points(v).Distance(tip) <= std::max(1e-7, BRep_Tool::Tolerance(v)))
        continue;
      if (tips.IsNull())
        tips = new BRepTools_ReShape;
      tips->Remove(md.ModifiedShape(e));
    }
    if (!tips.IsNull())
      tips->Apply(md.ModifiedShape(whole));
  }
  TopoDS_Shape image(BRepTools_Modifier& md, const TopoDS_Shape& x) const
  {
    const TopoDS_Shape r = md.ModifiedShape(x);
    return tips.IsNull() || r.IsNull() ? r : tips->Apply(r);
  }
  GeomAbs_Shape Continuity(const TopoDS_Edge& E, const TopoDS_Face& F1, const TopoDS_Face& F2, const TopoDS_Edge&, const TopoDS_Face&, const TopoDS_Face&) override
  {
    return curves.IsBound(E) ? GeomAbs_C0 : BRep_Tool::Continuity(E, F1, F2);
  }
};

// The edges `r` doesn't share with the shape it was made from brought within their tolerances: their curves on their faces
// agree, a vertex reaches its edges. What it shares with `from` is never written to: an earlier feature's part holds it
// too, and a later feature built on that part came out otherwise than in a fresh session. (OCCT's forced SameParameter does
// every edge over, in place.) A shared vertex or edge that needs a larger tolerance is replaced, in `rs`; nothing else is, so
// the faces the feature left alone keep their display meshes (OCCT's own reshaping calls replace every plane's edges).
static TopoDS_Shape fit_new_edges(const TopoDS_Shape& from, const TopoDS_Shape& r, BRepTools_ReShape& rs)
{
  ShapeIMap old, faces, parts;
  TopExp::MapShapes(from, old);
  TopExp::MapShapes(r, TopAbs_FACE, faces);
  BRep_Builder    bb;
  TopoDS_Compound changed;
  bb.MakeCompound(changed);
  for (int i = 1; i <= faces.Extent(); ++i)
    if (!old.Contains(faces(i)))
      bb.Add(changed, faces(i));
  TopExp::MapShapes(changed, TopAbs_EDGE, parts);
  for (int i = 1; i <= parts.Extent(); ++i)
  {
    if (old.Contains(parts(i)))
      continue;
    const TopoDS_Edge& e = TopoDS::Edge(parts(i));
    bb.SameRange(e, false);
    bb.SameParameter(e, false);
    double reach = 0; // (its vertices may be shared ones: below)
    BRepLib::SameParameter(e, 1e-7, reach, true);
  }
  TopExp::MapShapes(changed, TopAbs_VERTEX, parts);
  // The tolerances they need, found on a copy.
  BRepBuilderAPI_Copy copy(changed, false);
  BRepLib::SameParameter(copy.Shape(), 1e-7, false);
  BRepLib::UpdateTolerances(copy.Shape(), false);
  for (int i = 1; i <= parts.Extent(); ++i)
  {
    const TopoDS_Shape& x      = parts(i);
    const TopoDS_Shape  y      = copy.ModifiedShape(x);
    const bool          vertex = x.ShapeType() == TopAbs_VERTEX;
    const double        had    = vertex ? BRep_Tool::Tolerance(TopoDS::Vertex(x)) : BRep_Tool::Tolerance(TopoDS::Edge(x));
    const double        needs  = vertex ? BRep_Tool::Tolerance(TopoDS::Vertex(y)) : BRep_Tool::Tolerance(TopoDS::Edge(y));
    if (needs <= had * (1 + 1e-9))
      continue;
    TopoDS_Shape to = x;
    if (old.Contains(x))
    {
      to = x.EmptyCopied();
      for (TopoDS_Iterator it(x); it.More(); it.Next())
        bb.Add(to, it.Value());
      to.Closed(x.Closed());
    }
    if (vertex)
      bb.UpdateVertex(TopoDS::Vertex(to), needs);
    else
      bb.UpdateEdge(TopoDS::Edge(to), needs);
    if (!to.IsSame(x))
      rs.Replace(x, to);
  }
  return rs.Apply(r);
}

// The images of a modifier's input after fit_new_edges.
struct FittedImages
{
  BRepTools_Modifier& md;
  FaceTweak&          tw;
  BRepTools_ReShape&  rs;
  TopoDS_Shape        ModifiedShape(const TopoDS_Shape& x)
  {
    const TopoDS_Shape r = tw.image(md, x);
    return r.IsNull() ? r : rs.Apply(r);
  }
};

// A face put onto its neighbour T's surface whose new edge with a face N runs on along T's own edge with N from their
// shared vertex (the neighbour bulges past the deleted face: c2-impeller-loft's housing under the flange's end): the two
// edges become one from the new corner to the far end of T's, the shared vertex goes, and the face and T are built as
// one face on T's surface from their edges less those between them and the overlapped ones. 0 where no edges overlap
// (the faces then unified), 1 built (`out`, its history in `h`), -1 where it couldn't be.
static int onto_overlaps(const TopoDS_Shape& from, const TopoDS_Shape& r, FittedImages& md, const std::vector<std::pair<TopoDS_Face, TopoDS_Face>>& pairs,
                         const std::vector<occ::handle<Geom_Surface>>& surf, TopoDS_Shape& out, HHist& h)
{
  auto bad = [](const char* w) {
    if (std::getenv("NOSHAPE_DEFEATURE_DEBUG"))
      std::fprintf(stderr, "onto overlaps: %s\n", w);
    return -1;
  };
  ShapeAncMap ef;
  TopExp::MapShapesAndAncestors(r, TopAbs_EDGE, TopAbs_FACE, ef);
  // The direction an edge leaves its vertex v in.
  auto leaving = [](const TopoDS_Edge& e, const TopoDS_Vertex& v) {
    BRepAdaptor_Curve c(e);
    const double      t = BRep_Tool::Parameter(v, e);
    gp_Pnt            p;
    gp_Vec            d;
    c.D1(t, p, d);
    const bool at_first = std::abs(t - c.FirstParameter()) < std::abs(t - c.LastParameter());
    return at_first ? d : d.Reversed();
  };
  auto other_face = [&](const TopoDS_Shape& e, const TopoDS_Shape& f) {
    TopoDS_Shape o;
    for (const TopoDS_Shape& g : ef.FindFromKey(e))
      if (!g.IsSame(f))
        o = g;
    return o;
  };
  ShapeIMap                                                             gone;   // edges replaced
  NCollection_DataMap<TopoDS_Shape, TopoDS_Shape, TopTools_ShapeMapHasher> by;  // their replacement
  ShapeIMap                                                             changed; // faces to rebuild
  ShapeIMap                                                             fresh;   // the new edges
  ShapeIMap                                                             against; // replaced edges running against theirs
  std::vector<TopoDS_Face>                                              merged_from;
  std::vector<occ::handle<Geom_Surface>>                                merged_on;
  for (size_t k = 0; k < pairs.size(); ++k)
  {
    const TopoDS_Face fn = TopoDS::Face(md.ModifiedShape(pairs[k].first)), tn = TopoDS::Face(md.ModifiedShape(pairs[k].second));
    bool              any = false;
    for (TopExp_Explorer x(fn, TopAbs_EDGE); x.More(); x.Next())
    {
      const TopoDS_Edge  e = TopoDS::Edge(x.Current());
      const TopoDS_Shape n = other_face(e, fn);
      if (n.IsNull() || n.IsSame(tn) || gone.Contains(e))
        continue;
      for (TopExp_Explorer y(tn, TopAbs_EDGE); y.More(); y.Next())
      {
        const TopoDS_Edge g = TopoDS::Edge(y.Current());
        if (!other_face(g, tn).IsSame(n) || gone.Contains(g))
          continue;
        TopoDS_Vertex e1, e2, g1, g2;
        TopExp::Vertices(e, e1, e2);
        TopExp::Vertices(g, g1, g2);
        TopoDS_Vertex v = e1.IsSame(g1) || e1.IsSame(g2) ? e1 : (e2.IsSame(g1) || e2.IsSame(g2) ? e2 : TopoDS_Vertex());
        if (v.IsNull() || leaving(e, v).Dot(leaving(g, v)) <= 0)
          continue;
        const TopoDS_Vertex p = v.IsSame(e1) ? e2 : e1, w = v.IsSame(g1) ? g2 : g1;
        // The far end of T's edge on the new edge, between its ends.
        double                  f0, l0;
        occ::handle<Geom_Curve> c = BRep_Tool::Curve(e, f0, l0);
        if (c.IsNull())
          return bad("no curve");
        GeomAPI_ProjectPointOnCurve pw(BRep_Tool::Pnt(w), c, f0, l0);
        if (pw.NbPoints() == 0 || pw.LowerDistance() > 1e-6)
        {
          if (std::getenv("NOSHAPE_DEFEATURE_DEBUG"))
            std::fprintf(stderr, "onto overlaps: far end %.3g mm off the new edge\n", pw.NbPoints() ? pw.LowerDistance() * 1e3 : -1.0);
          return -1;
        }
        double tp = BRep_Tool::Parameter(p, e), tw = pw.LowerDistanceParameter();
        TopoDS_Vertex a = p, b = w;
        if (tp > tw)
        {
          std::swap(tp, tw);
          std::swap(a, b);
        }
        BRepBuilderAPI_MakeEdge mk(c, a, b, tp, tw);
        if (!mk.IsDone())
          return bad("edge not made");
        // (T's edge runs along the new one's curve or against it: its uses take the new edge turned to match.)
        auto at_first = [&](const TopoDS_Edge& x) {
          double a0, a1;
          BRep_Tool::Range(x, a0, a1);
          const double t = BRep_Tool::Parameter(v, x);
          return std::abs(t - a0) < std::abs(t - a1);
        };
        if (at_first(e) != at_first(g))
          against.Add(g);
        gone.Add(e);
        gone.Add(g);
        fresh.Add(mk.Edge());
        by.Bind(e, mk.Edge());
        by.Bind(g, mk.Edge());
        changed.Add(n);
        any = true;
        break;
      }
    }
    if (any)
    {
      merged_from.push_back(fn);
      merged_from.push_back(tn);
      merged_on.push_back(surf[k]);
    }
  }
  if (gone.IsEmpty())
    return 0;
  BRep_Builder bb;
  ShapeIMap    used;
  // A face on `surf` (null: the one face's own) oriented `o`, bounded by `faces`' edges, the replaced ones swapped for
  // their replacement (once) and those between the faces left out, chained end to start into wires. The last face's
  // edges keep their sense; new edges and the others' are turned where only that chains (the tweak can leave a face
  // moved onto its neighbour's surface turned against it). Edges without a curve on `surf` get one. Null where they
  // don't chain.
  auto wires_of = [&](const std::vector<TopoDS_Face>& faces, const occ::handle<Geom_Surface>& surf, TopAbs_Orientation o) -> TopoDS_Face {
    ShapeIMap inside, added;
    for (const TopoDS_Face& f : faces)
      for (TopExp_Explorer x(f, TopAbs_EDGE); x.More(); x.Next())
      {
        bool all = true;
        for (const TopoDS_Shape& g : ef.FindFromKey(x.Current()))
          all = all && std::any_of(faces.begin(), faces.end(), [&](const TopoDS_Face& q) { return q.IsSame(g); });
        if (all && faces.size() > 1)
          inside.Add(x.Current());
      }
    std::vector<TopoDS_Shape> edges;
    std::vector<bool>         turnable;
    for (size_t fi = 0; fi < faces.size(); ++fi)
      for (TopExp_Explorer x(faces[fi].Oriented(TopAbs_FORWARD), TopAbs_EDGE); x.More(); x.Next())
      {
        TopoDS_Shape e = x.Current();
        if (inside.Contains(e))
          continue;
        if (gone.Contains(e))
          e = by.Find(e).Oriented(against.Contains(e) ? TopAbs::Reverse(e.Orientation()) : e.Orientation());
        if (added.Contains(e))
          continue;
        added.Add(e);
        edges.push_back(e);
        turnable.push_back(fi + 1 < faces.size() || fresh.Contains(e));
      }
    // Chained from edges of known sense; an edge of unknown sense (new, or of a face turned against the last) is
    // turned where only its end meets the chain.
    std::vector<size_t> order;
    for (int pass = 0; pass < 2; ++pass)
      for (size_t k = 0; k < edges.size(); ++k)
        if ((bool)turnable[k] == (pass == 1))
          order.push_back(k);
    std::vector<bool>        done(edges.size(), false);
    std::vector<TopoDS_Wire> wires;
    for (const size_t s0 : order)
    {
      if (done[s0])
        continue;
      TopoDS_Wire w;
      bb.MakeWire(w);
      size_t cur = s0;
      for (;;)
      {
        done[cur] = true;
        bb.Add(w, edges[cur]);
        const TopoDS_Vertex end = TopExp::LastVertex(TopoDS::Edge(edges[cur]), true);
        if (end.IsSame(TopExp::FirstVertex(TopoDS::Edge(edges[s0]), true)))
          break;
        size_t next = edges.size();
        for (size_t k = 0; k < edges.size() && next == edges.size(); ++k)
          if (!done[k] && TopExp::FirstVertex(TopoDS::Edge(edges[k]), true).IsSame(end))
            next = k;
        for (size_t k = 0; k < edges.size() && next == edges.size(); ++k)
          if (!done[k] && turnable[k] && TopExp::LastVertex(TopoDS::Edge(edges[k]), true).IsSame(end))
          {
            edges[k].Reverse();
            next = k;
          }
        if (next == edges.size())
        {
          if (std::getenv("NOSHAPE_DEFEATURE_DEBUG"))
            for (const TopoDS_Shape& e : edges)
            {
              const TopoDS_Edge ed = TopoDS::Edge(e);
              const gp_Pnt      p0 = BRep_Tool::Pnt(TopExp::FirstVertex(ed, true)), p1 = BRep_Tool::Pnt(TopExp::LastVertex(ed, true));
              std::fprintf(stderr, "onto overlaps: unchained edge %s%s %.3f %.3f %.3f -> %.3f %.3f %.3f\n", fresh.Contains(e) ? "new " : "", e.Orientation() == TopAbs_REVERSED ? "R" : "F", p0.X() * 1e3, p0.Y() * 1e3, p0.Z() * 1e3, p1.X() * 1e3, p1.Y() * 1e3, p1.Z() * 1e3);
            }
          return {};
        }
        cur = next;
      }
      w.Closed(true);
      wires.push_back(w);
    }
    TopoDS_Face nf;
    if (surf.IsNull())
      nf = TopoDS::Face(faces.back().Oriented(TopAbs_FORWARD).EmptyCopied());
    else
      bb.MakeFace(nf, surf, Precision::Confusion());
    for (const TopoDS_Wire& w : wires)
      bb.Add(nf, w);
    for (const TopoDS_Shape& e : edges)
      ShapeFix_Edge().FixAddPCurve(TopoDS::Edge(e), nf, false, 1e-7);
    return TopoDS::Face(nf.Oriented(o));
  };
  std::vector<std::pair<std::vector<TopoDS_Shape>, TopoDS_Shape>> repl;  // old faces -> new face
  for (size_t k = 0; k < merged_on.size(); ++k)
  {
    const TopoDS_Face fn = merged_from[2 * k], tn = merged_from[2 * k + 1];
    const TopoDS_Face m  = wires_of({fn, tn}, merged_on[k], tn.Orientation());
    if (m.IsNull())
      return bad("merged face not made");
    repl.push_back({{fn, tn}, m});
    used.Add(fn);
    used.Add(tn);
  }
  for (int i = 1; i <= changed.Extent(); ++i)
  {
    const TopoDS_Face n  = TopoDS::Face(changed(i));
    const TopoDS_Face nn = wires_of({n}, {}, n.Orientation());
    if (nn.IsNull())
      return bad("neighbour not made");
    repl.push_back({{n}, nn});
    used.Add(n);
  }
  TopoDS_Shell sh;
  bb.MakeShell(sh);
  for (TopExp_Explorer x(r, TopAbs_FACE); x.More(); x.Next())
    if (!used.Contains(x.Current()))
      bb.Add(sh, x.Current());
  for (const auto& [olds, nf] : repl)
    bb.Add(sh, nf);
  TopoDS_Solid so;
  bb.MakeSolid(so);
  bb.Add(so, sh);
  BRepTools_ReShape rs;
  out = fit_new_edges(from, so, rs);
  h = new BRepTools_History();
  for (const auto& [olds, nf] : repl)
    for (const TopoDS_Shape& o : olds)
      h->AddModified(o, rs.Apply(nf));
  for (int i = 1; i <= gone.Extent(); ++i)
    h->AddModified(gone(i), rs.Apply(by.Find(gone(i))));
  return 1;
}

// Planar faces deleted onto their one neighbour across them: every other neighbour a plane or a cylinder along the
// face's normal (it runs on through the gap), the face put onto that neighbour's surface (its edges with the others
// their intersections with it) and made one face with it (c2-impeller-loft's Delete face 2: a flange's end onto the
// housing's B-spline, 5 s in OCCT's defeature, ~0.2 s here). The faces this can't delete are left in `rest`; false where it
// deletes none or the result isn't valid.
bool delete_onto_neighbours(const TopoDS_Shape& solid, const std::vector<TopoDS_Shape>& del, TopoDS_Shape& out, HHist& hist,
                            std::vector<TopoDS_Shape>& rest)
{
  const bool dbg = std::getenv("NOSHAPE_DEFEATURE_DEBUG") != nullptr;
  auto       no  = [&](const char* w) {
    if (dbg)
      std::fprintf(stderr, "delete onto: %s\n", w);
    return false;
  };
  if (solid.ShapeType() != TopAbs_SOLID || std::getenv("NOSHAPE_DELETE_ONTO_OFF"))
    return no("not a solid");
  ShapeAncMap ef;
  TopExp::MapShapesAndAncestors(solid, TopAbs_EDGE, TopAbs_FACE, ef);
  ShapeIMap dm;
  for (const TopoDS_Shape& f : del)
    dm.Add(f);
  std::vector<std::pair<TopoDS_Face, TopoDS_Face>> pairs;
  for (const TopoDS_Shape& x : del)
  {
    const TopoDS_Face f = TopoDS::Face(x);
    BRepAdaptor_Surface fs(f, false);
    if (fs.GetType() != GeomAbs_Plane)
    {
      rest.push_back(x);
      continue;
    }
    const gp_Dir n = fs.Plane().Axis().Direction();
    ShapeIMap    nb;
    bool         ok = true;
    for (TopExp_Explorer e(f, TopAbs_EDGE); e.More() && ok; e.Next())
    {
      const auto& fs2 = ef.FindFromKey(e.Current());
      ok = fs2.Extent() == 2 && !BRep_Tool::Degenerated(TopoDS::Edge(e.Current()));
      for (const TopoDS_Shape& g : fs2)
        if (!g.IsSame(f))
          nb.Add(g);
    }
    TopoDS_Face across;
    for (int i = 1; i <= nb.Extent() && ok; ++i)
    {
      const TopoDS_Face   g = TopoDS::Face(nb(i));
      BRepAdaptor_Surface gs(g, false);
      const bool along = (gs.GetType() == GeomAbs_Plane && std::abs(gs.Plane().Axis().Direction().Dot(n)) < 1e-9) ||
                         (gs.GetType() == GeomAbs_Cylinder && gs.Cylinder().Axis().Direction().IsParallel(n, 1e-9));
      if (dm.Contains(g) || (!along && !across.IsNull()))
        ok = false;
      else if (!along)
        across = g;
    }
    if (!ok || across.IsNull())
    {
      if (dbg)
        std::fprintf(stderr, "delete onto: face left (ok %d, across %d, neighbours %d)\n", (int)ok, (int)!across.IsNull(), nb.Extent());
      rest.push_back(x);
      continue;
    }
    TopLoc_Location l;
    BRep_Tool::Surface(across, l);
    if (!l.IsIdentity())
    {
      rest.push_back(x);
      continue;
    }
    pairs.emplace_back(f, across);
  }
  if (pairs.empty())
    return no("no face");
  // (Two faces onto one neighbour, or one's neighbour another's: left to OCCT.)
  for (size_t i = 0; i < pairs.size(); ++i)
    for (size_t j = i + 1; j < pairs.size(); ++j)
      if (pairs[i].second.IsSame(pairs[j].second))
        return false;
  // The neighbour's surface run on past its edges as OCCT's defeature runs it (BRepLib::ExtendFace by the deleted face's
  // box diagonal: a B-spline's ends short of where the others meet it, the housing's side planes), both faces on it.
  std::vector<occ::handle<Geom_Surface>> surf;
  for (const auto& [f, to] : pairs)
  {
    occ::handle<Geom_Surface> sf = BRep_Tool::Surface(to);
    if (!occ::down_cast<Geom_BSplineSurface>(sf).IsNull())
    {
      Bnd_Box box;
      BRepBndLib::Add(f, box);
      TopoDS_Face ext;
      BRepLib::ExtendFace(to, std::sqrt(box.SquareExtent()), true, true, true, true, ext);
      if (ext.IsNull())
        return no("no extension");
      sf = BRep_Tool::Surface(ext);
    }
    surf.push_back(sf);
  }
  for (const bool rw : {false, true})
  {
    occ::handle<FaceTweak> tw = new FaceTweak;
    tw->rev_wires = rw;
    tw->anywhere = true;
    for (size_t i = 0; i < pairs.size(); ++i)
    {
      tw->move_onto(pairs[i].first, pairs[i].second, surf[i]);
      if (surf[i] != BRep_Tool::Surface(pairs[i].second))
        tw->extend(pairs[i].second, surf[i]);
    }
    tw->prepare(solid);
    if (!tw->ok)
      return no(tw->why.c_str());
    BRepTools_Modifier md(solid, tw);
    if (!md.IsDone())
      return no("modifier failed");
    BRepTools_ReShape  rs;
    const TopoDS_Shape r = fit_new_edges(solid, md.ModifiedShape(solid), rs);
    FittedImages       images{md, *tw, rs};
    // One face with the neighbour: only their edges may go (every other face and edge as it was).
    ShapeIMap mine;
    for (const auto& [f, to] : pairs)
      for (const TopoDS_Shape& g : {images.ModifiedShape(f), images.ModifiedShape(to)})
        TopExp::MapShapes(g, TopAbs_EDGE, mine);
    ShapeIMap all;
    TopExp::MapShapes(r, TopAbs_EDGE, all);
    NCollection_Map<TopoDS_Shape, TopTools_ShapeMapHasher> keep;
    for (int i = 1; i <= all.Extent(); ++i)
      if (!mine.Contains(all(i)))
        keep.Add(all(i));
    TopoDS_Shape res;
    HHist        uh;
    const int    over = onto_overlaps(solid, r, images, pairs, surf, res, uh);
    if (over < 0)
      return no("overlapping edges not merged");
    if (over == 0)
    {
      ShapeUpgrade_UnifySameDomain u(r, true, true, false);
      u.KeepShapes(keep);
      u.Build();
      res = u.Shape();
      uh  = u.History();
    }
    ShapeIMap before, after;
    TopExp::MapShapes(solid, TopAbs_FACE, before);
    TopExp::MapShapes(res, TopAbs_FACE, after);
    if (after.Extent() != before.Extent() - (int)pairs.size() || !BRepCheck_Analyzer(res).IsValid())
    {
      if (dbg)
        std::fprintf(stderr, "delete onto: rev_wires %d: faces %d -> %d, valid %d (modified valid %d)\n", (int)rw, before.Extent(), after.Extent(), (int)BRepCheck_Analyzer(res).IsValid(), (int)BRepCheck_Analyzer(r).IsValid());
      if (dbg)
        BRepTools::Write(r, (std::string(std::getenv("NOSHAPE_DEFEATURE_DEBUG")) + "-" + std::to_string((int)rw) + ".brep").c_str());
      if (dbg)
        BRepTools::Write(res, (std::string(std::getenv("NOSHAPE_DEFEATURE_DEBUG")) + "-res" + std::to_string((int)rw) + ".brep").c_str());
      continue;
    }
    // The deleted faces removed (not merged into their neighbours), as OCCT's defeature has them; those left for OCCT
    // (`rest`) stay.
    ShapeIMap gone;
    for (const auto& [f, to] : pairs)
      gone.Add(f);
    HHist m = modifier_history(solid, images);
    merge_into(m, uh);
    HHist h = new BRepTools_History();
    for (TopAbs_ShapeEnum k : {TopAbs_SOLID, TopAbs_FACE, TopAbs_EDGE, TopAbs_VERTEX})
    {
      ShapeIMap xs;
      TopExp::MapShapes(solid, k, xs);
      for (int i = 1; i <= xs.Extent(); ++i)
      {
        if ((k == TopAbs_FACE && gone.Contains(xs(i))) || m->IsRemoved(xs(i)))
        {
          h->Remove(xs(i));
          continue;
        }
        for (const TopoDS_Shape& y : m->Modified(xs(i)))
          if (!y.IsSame(xs(i)) && y.ShapeType() == k)
            h->AddModified(xs(i), y);
      }
    }
    out  = res;
    hist = h;
    return true;
  }
  return no("no valid result");
}

static OpOut op_tweak_faces_unbudgeted(const OcShape& s, const OcShapeList& faces, rust::Slice<const double> m, bool anywhere)
{
  require_non_null(s.shape, "shape");
  if (faces.items.empty())
    fail_invalid("tweak needs at least one face");
  if (m.size() != 12)
    fail_invalid("transform matrix must have 12 values (3x4 row-major)");
  check_faces_in(s.shape, faces.items);
  dump_op("tweak", s.shape, faces.items, "tweak");
  occ::handle<FaceTweak> tw = new FaceTweak;
  tw->t.SetValues(m[0], m[1], m[2], m[3], m[4], m[5], m[6], m[7], m[8], m[9], m[10], m[11]);
  for (const TopoDS_Shape& f : faces.items)
    tw->moved.Add(f.Oriented(TopAbs_FORWARD));
  tw->anywhere = anywhere;
  tw->prepare(s.shape);
  if (!tw->ok)
    fail_op("tweak: " + tw->why);
  BRepTools_Modifier md(s.shape, tw);
  if (!md.IsDone())
    fail_op("tweak: the modifier failed");
  if (!anywhere)
    tw->drop_left_tips(md);
  BRepTools_ReShape  rs;
  const TopoDS_Shape r = fit_new_edges(s.shape, tw->image(md, s.shape), rs);
  FittedImages       images{md, *tw, rs};
  HHist h = modifier_history(s.shape, images);
  return make_result({s.shape}, r, h.get());
}

// On the blends' CPU budget, as Shell.
OpOut op_tweak_faces(const OcShape& s, const OcShapeList& faces, rust::Slice<const double> m, bool anywhere)
{
  OpOut     out;
  const int r = run_budgeted(blend_budget_seconds(), [&] { out = op_tweak_faces_unbudgeted(s, faces, m, anywhere); });
  if (r == 1)
    fail_op("move face took too long");
  if (r == 2)
    fail_op("cancelled");
  return out;
}

// `shape`'s faces split along `edges`, each inside its face `hosts[i]` (an index into the shape's faces) with its own curve
// there (make_edge_on's), ending on the face's boundary or on another of them: a V corner's contact curves, no host
// searched and no crossing found (op_split_on's search took 2/3 of c2-impeller-loft's Fillet 29).
OpOut op_split_faces_along(const OcShape& shape, rust::Slice<const uint32_t> hosts, const OcShapeList& edges, double tol)
{
  require_non_null(shape.shape, "shape");
  if (edges.items.empty() || hosts.size() != edges.items.size())
    fail_invalid("each edge needs its face");
  ShapeIMap faces;
  TopExp::MapShapes(shape.shape, TopAbs_FACE, faces);
  BRepFeat_SplitShape        sp(shape.shape);
  BRep_Builder               b;
  std::vector<TopoDS_Vertex> ends;
  // A vertex at `p`: the one already there (cuts meeting share it).
  auto vertex_at = [&](const gp_Pnt& p, double vtol) {
    for (const TopoDS_Vertex& w : ends)
      if (BRep_Tool::Pnt(w).Distance(p) <= tol)
        return w;
    TopoDS_Vertex v;
    b.MakeVertex(v, p, std::max(vtol, tol));
    ends.push_back(v);
    return v;
  };
  for (size_t i = 0; i < hosts.size(); ++i)
  {
    if (hosts[i] >= (uint32_t)faces.Extent())
      fail_invalid("no such face");
    const TopoDS_Face face = TopoDS::Face(faces((int)hosts[i] + 1));
    const TopoDS_Edge e    = TopoDS::Edge(edges.items[i]);
    double            f, l, cf, cl;
    const occ::handle<Geom_Curve>   c3 = BRep_Tool::Curve(e, f, l);
    const occ::handle<Geom2d_Curve> c2 = BRep_Tool::CurveOnSurface(e, face, cf, cl);
    const occ::handle<Geom_Surface> surf = BRep_Tool::Surface(face);
    if (c3.IsNull() || c2.IsNull() || std::abs(cf - f) > 1e-12 || std::abs(cl - l) > 1e-12 || surf->IsUPeriodic() || surf->IsVPeriodic())
      fail_op("an edge without its own curve on its face");
    const double  etol = std::max(BRep_Tool::Tolerance(e), tol * 0.1);
    TopoDS_Edge   piece;
    b.MakeEdge(piece, c3, etol);
    const TopoDS_Vertex a = vertex_at(c3->Value(f), etol), z = vertex_at(c3->Value(l), etol);
    b.Add(piece, a.Oriented(TopAbs_FORWARD));
    b.Add(piece, z.Oriented(TopAbs_REVERSED));
    b.Range(piece, f, l);
    b.UpdateEdge(piece, c2, face, etol);
    b.Range(piece, face, f, l);
    b.UpdateVertex(a, f, piece, etol);
    b.UpdateVertex(TopoDS::Vertex(z.Oriented(TopAbs_REVERSED)), l, piece, etol);
    sp.Add(piece, face);
  }
  sp.Build();
  if (!sp.IsDone())
    fail_op("split along edges failed");
  HHist hist = new BRepTools_History(to_list({shape.shape}), sp);
  return make_result({shape.shape}, sp.Shape(), hist.get());
}

// `shape` with the faces on each of `ons`' surfaces merged where they meet, in one unify and unchecked: the caller checks
// the result once (a V corner's four merge_faces_on each checked the whole body: 1/6 of c2-impeller-loft's Fillet 29).
std::unique_ptr<OcShape> merge_faces_on_all(const OcShape& in, const OcShapeList& ons)
{
  require_non_null(in.shape, "shape");
  const TopoDS_Shape& s = in.shape;
  std::vector<std::pair<occ::handle<Geom_Surface>, TopLoc_Location>> gs;
  for (const TopoDS_Shape& on : ons.items)
  {
    TopLoc_Location l;
    const occ::handle<Geom_Surface> g = BRep_Tool::Surface(TopoDS::Face(on), l);
    gs.emplace_back(g, l);
  }
  // The faces on them; every other edge kept as it is, and the marked ones (keep_marked_edges).
  int       n = 0;
  ShapeIMap mine;
  for (TopExp_Explorer fx(s, TopAbs_FACE); fx.More(); fx.Next())
  {
    TopLoc_Location                 l;
    const occ::handle<Geom_Surface> g = BRep_Tool::Surface(TopoDS::Face(fx.Current()), l);
    if (std::any_of(gs.begin(), gs.end(), [&](const auto& x) { return x.first == g && x.second.IsEqual(l); }))
    {
      ++n;
      TopExp::MapShapes(fx.Current(), TopAbs_EDGE, mine);
    }
  }
  if (n < 2)
    return wrap(s);
  ShapeIMap all;
  TopExp::MapShapes(s, TopAbs_EDGE, all);
  ShapeUpgrade_UnifySameDomain u(s, true, true, false);
  for (int i = 1; i <= all.Extent(); ++i)
    if (!mine.Contains(all(i)))
      u.KeepShape(all(i));
  keep_marked_edges(u, s);
  u.Build();
  if (u.Shape().IsNull())
    fail_op("the faces could not be merged");
  return wrap(u.Shape());
}

// An edge on `on`'s surface along the curve through `uv` (its parameters, in pairs, in order): make_edge_on where the
// points' parameters are known, no projection (a round's sides: c2-impeller-loft's Fillet 29's projections onto its
// rounds took a fifth of it).
std::unique_ptr<OcShape> make_edge_on_uv(const OcShape& on, rust::Slice<const double> uv)
{
  const TopoDS_Face& face = as_face(on.shape, "face");
  if (uv.size() < 4 || uv.size() % 2 != 0)
    fail_invalid("an edge on a face needs at least 2 points");
  const int n = (int)uv.size() / 2;
  occ::handle<NCollection_HArray1<gp_Pnt2d>> pts = new NCollection_HArray1<gp_Pnt2d>(1, n);
  for (int i = 0; i < n; ++i)
    pts->SetValue(i + 1, gp_Pnt2d(uv[2 * i], uv[2 * i + 1]));
  Geom2dAPI_Interpolate ip(pts, false, 1e-12);
  ip.Perform();
  if (!ip.IsDone())
    fail_op("could not interpolate the points on the face");
  BRepBuilderAPI_MakeEdge mk(ip.Curve(), BRep_Tool::Surface(face));
  if (!mk.IsDone())
    fail_op("could not build an edge on the face");
  TopoDS_Edge e = mk.Edge();
  BRepLib::BuildCurves3d(e, 1e-9, GeomAbs_C2, 14, 64);
  BRepLib::SameParameter(e, 1e-7);
  return wrap(e);
}

// A copy of `edge` with its curve on `on`'s surface through `uv` (points of the edge by their parameters there, in order
// along it, either way): no projection onto the surface (a round's sides at c2-impeller-loft's Fillet 29, which the face
// fix projected: a fifth of its time).
std::unique_ptr<OcShape> edge_with_curve_on_uv(const OcShape& edge, const OcShape& on, rust::Slice<const double> uv)
{
  const TopoDS_Edge& e = as_edge(edge.shape, "edge");
  const TopoDS_Face& f = as_face(on.shape, "face");
  if (uv.size() < 4 || uv.size() % 2 != 0)
    fail_invalid("a curve on a face needs at least 2 points");
  double                        a, b;
  const occ::handle<Geom_Curve> c3 = BRep_Tool::Curve(e, a, b);
  if (c3.IsNull())
    fail_invalid("an edge without a curve");
  TopLoc_Location                 loc;
  const occ::handle<Geom_Surface> surf = BRep_Tool::Surface(f, loc);
  const int                       n    = (int)uv.size() / 2;
  // (Each point's parameter on the edge: its foot on the curve.)
  GeomAdaptor_Curve     gc(c3, a, b);
  ShapeAnalysis_Curve   sac;
  std::vector<gp_Pnt2d> ps;
  std::vector<double>   ts;
  for (int i = 0; i < n; ++i)
  {
    const gp_Pnt p = surf->Value(uv[2 * i], uv[2 * i + 1]).Transformed(loc.Transformation());
    gp_Pnt       foot;
    double       t;
    if (sac.Project(gc, p, 1e-9, foot, t, false) > 1e-6)
      fail_op("a point off the edge");
    ps.emplace_back(uv[2 * i], uv[2 * i + 1]);
    ts.push_back(t);
  }
  if (ts.front() > ts.back())
  {
    std::reverse(ps.begin(), ps.end());
    std::reverse(ts.begin(), ts.end());
  }
  ts.front() = a;
  ts.back()  = b;
  occ::handle<NCollection_HArray1<gp_Pnt2d>> hp = new NCollection_HArray1<gp_Pnt2d>(1, n);
  occ::handle<NCollection_HArray1<double>>   ht = new NCollection_HArray1<double>(1, n);
  for (int i = 0; i < n; ++i)
  {
    if (i > 0 && !(ts[i] > ts[i - 1]))
      fail_op("the points don't run along the edge");
    hp->SetValue(i + 1, ps[i]);
    ht->SetValue(i + 1, ts[i]);
  }
  Geom2dAPI_Interpolate ip(hp, ht, false, 1e-12);
  ip.Perform();
  if (!ip.IsDone())
    fail_op("could not interpolate the points on the face");
  const TopoDS_Edge copy = TopoDS::Edge(BRepBuilderAPI_Copy(e, false).Shape());
  BRep_Builder      B;
  B.UpdateEdge(copy, ip.Curve(), surf, loc, BRep_Tool::Tolerance(copy));
  B.Range(copy, surf, loc, a, b);
  BRepLib::SameParameter(copy, 1e-7);
  return wrap(copy);
}

// make_face_on keeping the edges' curves on `on`'s surface (edge_with_curve_on_uv's): none projected again. Each edge copied
// with all its curves, its vertices shared (a copy of the wire alone drops its edges' curves on surfaces: no face holds them).
std::unique_ptr<OcShape> make_face_on_own_curves(const OcShape& on, const OcShape& wire)
{
  const TopoDS_Face& base = as_face(on.shape, "face");
  BRep_Builder       B;
  TopoDS_Wire        w;
  B.MakeWire(w);
  for (TopoDS_Iterator it(as_wire(wire.shape, "wire")); it.More(); it.Next())
  {
    const TopoDS_Edge e    = TopoDS::Edge(it.Value());
    TopoDS_Edge       copy = TopoDS::Edge(e.Oriented(TopAbs_FORWARD).EmptyCopied());
    for (TopoDS_Iterator vx(e.Oriented(TopAbs_FORWARD), false, false); vx.More(); vx.Next())
      B.Add(copy, vx.Value());
    B.Add(w, copy.Oriented(e.Orientation()));
  }
  w.Closed(BRep_Tool::IsClosed(wire.shape));
  BRepBuilderAPI_MakeFace mk(BRep_Tool::Surface(base), w, true);
  if (!mk.IsDone())
    fail_op("could not build a face on the surface from the wire");
  ShapeFix_Face fix(mk.Face());
  fix.FixOrientation();
  fix.Perform();
  return wrap(fix.Face());
}

// Every face whose wires run the wrong way round its surface (as sewing may leave one) turned with its wires.
std::unique_ptr<OcShape> faces_wound_right(const OcShape& in)
{
  require_non_null(in.shape, "shape");
  BRep_Builder    B;
  TopoDS_Compound out;
  B.MakeCompound(out);
  TopoDS_Shape last;
  for (TopExp_Explorer so(in.shape, TopAbs_SOLID); so.More(); so.Next())
  {
    TopoDS_Solid solid;
    B.MakeSolid(solid);
    for (TopExp_Explorer sh(so.Current(), TopAbs_SHELL); sh.More(); sh.Next())
    {
      TopoDS_Shell shell;
      B.MakeShell(shell);
      for (TopExp_Explorer x(sh.Current(), TopAbs_FACE); x.More(); x.Next())
      {
        TopoDS_Face  f = TopoDS::Face(x.Current());
        GProp_GProps g;
        BRepGProp::SurfaceProperties(f, g, 1e-6);
        if (g.Mass() < 0)
        {
          const TopAbs_Orientation turned = TopAbs::Reverse(f.Orientation());
          TopoDS_Face              n      = TopoDS::Face(f.EmptyCopied().Oriented(TopAbs_FORWARD));
          for (TopoDS_Iterator w(f.Oriented(TopAbs_FORWARD)); w.More(); w.Next())
            B.Add(n, w.Value().Reversed());
          f = TopoDS::Face(n.Oriented(turned));
        }
        B.Add(shell, f);
      }
      shell.Closed(BRep_Tool::IsClosed(shell));
      B.Add(solid, shell);
    }
    B.Add(out, solid);
    last = solid;
  }
  return wrap(out.NbChildren() == 1 ? last : TopoDS_Shape(out));
}

// OCCT tells a hole by the middle of its wire's first edge: where the hole touches the outline just there (a slot's
// round and a boss's foot round meeting at a point) it takes a good face for a bad one. Such wires start elsewhere.
std::unique_ptr<OcShape> hole_wires_restarted(const OcShape& in)
{
  require_non_null(in.shape, "shape");
  BRep_Builder                  B;
  occ::handle<BRepTools_ReShape> changed = new BRepTools_ReShape;
  for (TopExp_Explorer x(in.shape, TopAbs_FACE); x.More(); x.Next())
  {
    const TopoDS_Shape f = x.Current().Oriented(TopAbs_FORWARD);
    if (f.NbChildren() < 2 || BRepCheck_Analyzer(f).IsValid())
      continue;
    int most = 0;
    for (TopoDS_Iterator w(f); w.More(); w.Next())
      most = std::max(most, w.Value().NbChildren());
    for (int by = 1; by < most; ++by)
    {
      TopoDS_Shape n = f.EmptyCopied();
      for (TopoDS_Iterator w(f); w.More(); w.Next())
      {
        const TopoDS_Shape        wire = w.Value().Oriented(TopAbs_FORWARD);
        std::vector<TopoDS_Shape> edges;
        for (TopoDS_Iterator e(wire); e.More(); e.Next())
          edges.push_back(e.Value());
        TopoDS_Shape turned = wire.EmptyCopied();
        for (size_t i = 0; i < edges.size(); ++i)
          B.Add(turned, edges[(i + by) % edges.size()]);
        turned.Closed(wire.Closed());
        B.Add(n, turned.Oriented(w.Value().Orientation()));
      }
      if (!BRepCheck_Analyzer(n).IsValid())
        continue;
      changed->Replace(f, n);
      break;
    }
  }
  return wrap(changed->Apply(in.shape));
}

// reface_on (build.cpp) unchecked, a copy: the caller checks the shape it goes on to make (a V corner's body,
// c2-impeller-loft's Fillet 29: each check of the whole part took a tenth of it).
std::unique_ptr<OcShape> reface_on_unchecked(const OcShape& in, uint32_t index, const OcShape& on)
{
  BRepBuilderAPI_Copy cp(in.shape, true, false);
  const TopoDS_Shape  s = cp.Shape();
  ShapeIMap           faces;
  TopExp::MapShapes(s, TopAbs_FACE, faces);
  if (index >= (uint32_t)faces.Extent())
    fail_invalid("no such face");
  const TopoDS_Face               f = TopoDS::Face(faces((int)index + 1));
  TopLoc_Location                 loc;
  const occ::handle<Geom_Surface> surf = BRep_Tool::Surface(as_face(on.shape, "face"), loc);
  const double                    tol  = BRep_Tool::Tolerance(f);
  BRep_Builder                    B;
  TopoDS_Face                     g;
  B.MakeFace(g, surf, loc, tol);
  for (TopoDS_Iterator it(f.Oriented(TopAbs_FORWARD)); it.More(); it.Next())
    B.Add(g, it.Value());
  // (The surface's own orientation: the face keeps the side it had when the new surface's normal agrees.)
  g.Orientation(f.Orientation());
  // (The face's own surface, only its bounds extended: its edges' curves on it hold as they are. Projected again they
  // took 0.5 s of c2-impeller-loft's Fillet 3, ComputeBoundIsos approximating an offset surface's isos.)
  ShapeIMap ofaces;
  TopExp::MapShapes(in.shape, TopAbs_FACE, ofaces);
  TopLoc_Location           floc;
  occ::handle<Geom_Surface> own = BRep_Tool::Surface(TopoDS::Face(ofaces((int)index + 1)), floc);
  if (const auto t = occ::down_cast<Geom_RectangularTrimmedSurface>(own); !t.IsNull())
    own = t->BasisSurface();
  const bool same = own == surf && floc.IsEqual(loc);
  // (Or its surface extended at its bounds only: an edge's curve on it holds where the new surface passes through the old
  // one's points along it. Projected again, c2-surf-workshop-knifehandle's Fillet 2 bevel's ridge strayed 8 um and the
  // face's wire crossed itself.)
  const auto holds = [&](const TopoDS_Edge& e) {
    double     a, b;
    const auto c = BRep_Tool::CurveOnSurface(e, f, a, b);
    if (c.IsNull())
      return false;
    for (int k = 0; k <= 16; ++k)
    {
      const gp_Pnt2d uv = c->Value(a + (b - a) * k / 16.0);
      const gp_Pnt   p  = own->Value(uv.X(), uv.Y()).Transformed(floc.Transformation());
      if (p.Distance(surf->Value(uv.X(), uv.Y()).Transformed(loc.Transformation())) > 0.1 * tol)
        return false;
    }
    return true;
  };
  for (TopExp_Explorer ex(g, TopAbs_EDGE); ex.More(); ex.Next())
  {
    const TopoDS_Edge& e = TopoDS::Edge(ex.Current());
    double             a, b;
    if ((same || holds(e)) && !BRep_Tool::IsClosed(e, f) && !BRep_Tool::CurveOnSurface(e, f, a, b).IsNull())
    {
      B.UpdateEdge(e, BRep_Tool::CurveOnSurface(e, f, a, b), g, BRep_Tool::Tolerance(e));
      B.Range(e, g, a, b);
      continue;
    }
    ShapeFix_Edge sfe;
    sfe.FixAddPCurve(e, g, BRep_Tool::IsClosed(e, f), tol);
  }
  BRepLib::SameParameter(g, tol, true);
  occ::handle<BRepTools_ReShape> rs = new BRepTools_ReShape;
  rs->Replace(f, g);
  return wrap(rs->Apply(s));
}

} // namespace noshape
