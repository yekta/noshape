// A Shell's wall from its faces' offset sheets: each kept face's offset surface, run on past the face, and the removed
// planes split space into cells; those whose points lie further than the wall from every kept face are the cavity. No
// sheet lies on a face of the part (slabs' outer sides do, which OCCT's Booleans cut wrongly on free-form faces), and
// corners may appear and vanish, which by_quadrics' one-to-one corners can't.
#include "shell_sheets.hpp"

#include <chrono>
#include <cmath>
#include <cstring>
#include <cstdio>
#include <cstdlib>
#include <functional>
#include <algorithm>
#include <iterator>
#include <array>
#include <list>
#include <map>
#include <optional>
#include <unordered_map>
#include <memory>
#include <mutex>
#include <numeric>
#include <set>
#include <vector>

#include <BOPAlgo_Builder.hxx>
#include <BOPAlgo_MakerVolume.hxx>
#include <BOPAlgo_PaveFiller.hxx>
#include <BOPAlgo_Splitter.hxx>
#include <BOPDS_DS.hxx>
#include <BOPTools_AlgoTools2D.hxx>
#include <BRepBuilderAPI_MakeEdge.hxx>
#include <BRepBuilderAPI_MakePolygon.hxx>
#include <BRepBuilderAPI_MakeWire.hxx>
#include <Bnd_Box.hxx>
#include <Bnd_Box2d.hxx>
#include <GCPnts_AbscissaPoint.hxx>
#include <math.hxx>
#include <math_Gauss.hxx>
#include <math_Matrix.hxx>
#include <gp_Lin.hxx>
#include <gp_Mat.hxx>
#include <gp_Pln.hxx>
#include <BRepAdaptor_Curve.hxx>
#include <BRepAdaptor_Surface.hxx>
#include <BRepAlgoAPI_Cut.hxx>
#include <BRepAlgoAPI_Section.hxx>
#include <BRepBndLib.hxx>
#include <BRepBuilderAPI_Copy.hxx>
#include <BRepBuilderAPI_MakeFace.hxx>
#include <BRepBuilderAPI_MakeVertex.hxx>
#include <BRepCheck_Analyzer.hxx>
#include <BRepCheck_Result.hxx>
#include <BRepClass3d_SolidClassifier.hxx>
#include <BRepLib.hxx>
#include <BRepClass_FaceClassifier.hxx>
#include <BRepExtrema_DistShapeShape.hxx>
#include <IntCurvesFace_Intersector.hxx>
#include <gp_Lin.hxx>
#include <gp.hxx>
#include <Extrema_ExtCC.hxx>
#include <Extrema_GenLocateExtPS.hxx>
#include <Extrema_POnCurv.hxx>
#include <BRepGProp.hxx>
#include <BRepOffset.hxx>
#include <BRepMesh_IncrementalMesh.hxx>
#include <BRepTools.hxx>
#include <Poly_Triangulation.hxx>
#include <BRepTopAdaptor_FClass2d.hxx>
#include <BRep_Builder.hxx>
#include <Geom_ConicalSurface.hxx>
#include <BRep_Tool.hxx>
#include <ElSLib.hxx>
#include <GProp_GProps.hxx>
#include <Geom2dAdaptor_Curve.hxx>
#include <BSplCLib.hxx>
#include <Geom2dAPI_Interpolate.hxx>
#include <NCollection_Array1.hxx>
#include <OSD_Parallel.hxx>
#include <NCollection_Array2.hxx>
#include <Geom2d_Line.hxx>
#include <GeomAPI.hxx>
#include <GeomAPI_Interpolate.hxx>
#include <Geom2dConvert.hxx>
#include <Geom2d_BSplineCurve.hxx>
#include <Geom2d_TrimmedCurve.hxx>
#include <GeomLProp_SLProps.hxx>
#include <GeomAPI_ProjectPointOnSurf.hxx>
#include <Geom_ConicalSurface.hxx>
#include <Geom_CylindricalSurface.hxx>
#include <Geom_BSplineSurface.hxx>
#include <GeomLib.hxx>
#include <ElCLib.hxx>
#include <Geom_BoundedCurve.hxx>
#include <Geom_OffsetSurface.hxx>
#include <Geom_Plane.hxx>
#include <Geom_RectangularTrimmedSurface.hxx>
#include <Geom_BSplineCurve.hxx>
#include <Geom_SurfaceOfLinearExtrusion.hxx>
#include <Geom_SurfaceOfRevolution.hxx>
#include <Geom_TrimmedCurve.hxx>
#include <ShapeUpgrade_UnifySameDomain.hxx>
#include <Standard_Failure.hxx>
#include <TColStd_HArray1OfReal.hxx>
#include <TColgp_HArray1OfPnt.hxx>
#include <TColgp_HArray1OfPnt2d.hxx>
#include <TopExp.hxx>
#include <TopExp_Explorer.hxx>
#include <TopTools_IndexedDataMapOfShapeListOfShape.hxx>
#include <TopoDS.hxx>
#include <TopoDS_Compound.hxx>
#include <TopoDS_Iterator.hxx>
#include <TopoDS_Shell.hxx>
#include <TopoDS_Solid.hxx>
#include <TopoDS_Wire.hxx>
#include <math_Matrix.hxx>
#include <math_SVD.hxx>
#include <math_Vector.hxx>

#include "noshape_occt.hpp"
#include "offset_quad.hpp"

namespace noshape
{
double faces_volume_precise(const std::vector<TopoDS_Shape>& fs, const gp_XYZ& o);
GProp_GProps volume_props(const TopoDS_Shape& s);
namespace
{
using ShapeIMap = NCollection_IndexedMap<TopoDS_Shape, TopTools_ShapeMapHasher>;

struct Sheet
{
  TopoDS_Face face;
  TopoDS_Face source;      // (null: a removed plane)
  int         outward = 0; // the way its own normal points out of the part (0: either)
  bool        beyond  = false; // not its face's offset, but what goes on from it
  // (Half of a closed face's: the surface both halves lie on.)
  occ::handle<Geom_Surface> round = {};
  bool                      rim   = false; // where a wall ends beside a removed face it runs into smoothly
};

// The most a B-spline surface's normal turns over one of its knots where it is only C0.
double knots_bend(const Geom_BSplineSurface& s)
{
  double most = 0;
  for (int w = 0; w < 2; ++w)
  {
    const int first = (w == 0 ? s.FirstUKnotIndex() : s.FirstVKnotIndex()) + 1, last = (w == 0 ? s.LastUKnotIndex() : s.LastVKnotIndex()) - 1;
    const int over  = w == 0 ? s.FirstVKnotIndex() : s.FirstUKnotIndex(), end = w == 0 ? s.LastVKnotIndex() : s.LastUKnotIndex();
    for (int k = first; k <= last; ++k)
    {
      if ((w == 0 ? s.UMultiplicity(k) : s.VMultiplicity(k)) < (w == 0 ? s.UDegree() : s.VDegree()))
        continue;
      const double at = w == 0 ? s.UKnot(k) : s.VKnot(k);
      for (int j = over; j < end; ++j)
      {
        const double o = w == 0 ? 0.5 * (s.VKnot(j) + s.VKnot(j + 1)) : 0.5 * (s.UKnot(j) + s.UKnot(j + 1));
        gp_Pnt       q;
        gp_Vec       du, dv, n[2];
        for (int side = 0; side < 2; ++side)
        {
          if (w == 0)
            s.LocalD1(at, o, k - 1 + side, k + side, j, j + 1, q, du, dv);
          else
            s.LocalD1(o, at, j, j + 1, k - 1 + side, k + side, q, du, dv);
          n[side] = du.Crossed(dv);
        }
        if (n[0].Magnitude() > 1e-14 && n[1].Magnitude() > 1e-14)
          most = std::max(most, n[0].Angle(n[1]));
      }
    }
  }
  return most;
}

// OCCT's own, which offsets a cone in a left-handed frame (a mirrored part's) to the wrong side, and throws at a B-spline
// surface's C0 knots that bend by any 1e-12. It throws only where the offset would part there, and that ends the Shell: no way builds
// a crease's wall.
occ::handle<Geom_Surface> offset_of(const occ::handle<Geom_Surface>& on, const double by, BRepOffset_Status& st)
{
  const auto cone = occ::down_cast<Geom_ConicalSurface>(on);
  const auto free = occ::down_cast<Geom_BSplineSurface>(on);
  const bool kinks = !free.IsNull() && free->Continuity() == GeomAbs_C0;
  st               = BRepOffset_Unknown;
  if (kinks && knots_bend(*free) * std::abs(by) > Precision::Confusion())
    throw Standard_ConstructionError("Offset with no C1 Surface");
  try
  {
    return BRepOffset::Surface(on, !cone.IsNull() && !cone->Position().Direct() ? -by : by, st, kinks);
  }
  catch (const Standard_Failure&)
  {
    return {};
  }
}

// An edge that a face has twice. (Where two faces lie on one closed surface, an edge between them can be that surface's seam.)
bool seam_in(const TopoDS_Edge& e, const TopoDS_Face& f)
{
  if (!BRep_Tool::IsClosed(e, f))
    return false;
  int n = 0;
  for (TopExp_Explorer x(f, TopAbs_EDGE); x.More(); x.Next())
    n += x.Current().IsSame(e) ? 1 : 0;
  return n != 1;
}

// An edge's curve on a face: on such a seam the face's own of the two.
occ::handle<Geom2d_Curve> curve_in(const TopoDS_Edge& e, const TopoDS_Face& f, double& a, double& b)
{
  if (BRep_Tool::IsClosed(e, f) && !seam_in(e, f))
    for (TopExp_Explorer x(f, TopAbs_EDGE); x.More(); x.Next())
      if (x.Current().IsSame(e))
        return BRep_Tool::CurveOnSurface(TopoDS::Edge(x.Current()), f, a, b);
  return BRep_Tool::CurveOnSurface(e, f, a, b);
}

// A sheet on a surface closed round on itself where another sheet's edge lies too, on a copy of its own: the fuse takes
// that edge as it runs there, a whole turn off this sheet, and its pieces come out turned. So too the two sheets a fold
// parts: the edge they cross at has one curve on a surface, the one's or the other's.
void own_surfaces(std::vector<Sheet>& sheets)
{
  ShapeIMap edges;
  for (const Sheet& s : sheets)
    TopExp::MapShapes(s.face, TopAbs_EDGE, edges);
  for (Sheet& s : sheets)
  {
    TopLoc_Location                 at;
    const occ::handle<Geom_Surface> on = BRep_Tool::Surface(s.face, at);
    if (on.IsNull())
      continue;
    ShapeIMap mine;
    TopExp::MapShapes(s.face, TopAbs_EDGE, mine);
    bool shared = std::any_of(sheets.begin(), sheets.end(), [&](const Sheet& x) {
      TopExp_Explorer e(x.face, TopAbs_EDGE);
      while (e.More() && !mine.Contains(e.Current()))
        e.Next();
      return &x != &s && BRep_Tool::Surface(x.face) == on && !e.More();
    });
    if (!shared && !on->IsUPeriodic() && !on->IsVPeriodic())
      continue;
    double a, b;
    for (int i = 1; i <= edges.Extent() && !shared; ++i)
      shared = !mine.Contains(edges(i)) && !BRep_Tool::CurveOnSurface(TopoDS::Edge(edges(i)), on, at, a, b).IsNull();
    if (!shared)
      continue;
    const occ::handle<Geom_Surface> own = occ::down_cast<Geom_Surface>(on->Copy());
    const BRep_Builder              bld;
    TopoDS_Face                     f;
    bld.MakeFace(f, own, at, BRep_Tool::Tolerance(s.face));
    for (int i = 1; i <= mine.Extent(); ++i)
    {
      const TopoDS_Edge               e  = TopoDS::Edge(mine(i).Oriented(TopAbs_FORWARD));
      const occ::handle<Geom2d_Curve> c1 = BRep_Tool::CurveOnSurface(e, on, at, a, b);
      if (BRep_Tool::IsClosed(e, on, at))
        bld.UpdateEdge(e, c1, BRep_Tool::CurveOnSurface(TopoDS::Edge(e.Reversed()), on, at, a, b), own, at, BRep_Tool::Tolerance(e));
      else
        bld.UpdateEdge(e, c1, own, at, BRep_Tool::Tolerance(e));
    }
    for (TopoDS_Iterator w(s.face.Oriented(TopAbs_FORWARD)); w.More(); w.Next())
      bld.Add(f, w.Value());
    s.face = TopoDS::Face(f.Oriented(s.face.Orientation()));
  }
}

double volume_of(const TopoDS_Shape& s)
{
  // (OCCT's own integral is off by a quarter on a long face closed round its seam.)
  std::vector<TopoDS_Shape> fs;
  for (TopExp_Explorer x(s, TopAbs_FACE); x.More(); x.Next())
    fs.push_back(x.Current());
  Bnd_Box b;
  BRepBndLib::AddClose(s, b);
  return fs.empty() || b.IsVoid() ? 0.0 : faces_volume_precise(fs, 0.5 * (b.CornerMin().XYZ() + b.CornerMax().XYZ()));
}

// The wall's offset surfaces no further than its faces: a sheet's runs on past them, its B-spline's control points then
// so far off (150 m on a 1.4 mm wall) that the part's box is wrong. In place, so the edges' curves on them stay.
void ends_with_its_faces(const TopoDS_Shape& wall, const std::vector<std::pair<TopoDS_Shape, TopoDS_Shape>>& faces)
{
  std::set<occ::handle<Geom_Surface>> ours;
  for (const auto& [f, source] : faces)
    ours.insert(BRep_Tool::Surface(TopoDS::Face(f)));
  std::map<occ::handle<Geom_Surface>, std::array<double, 4>> used;
  for (TopExp_Explorer x(wall, TopAbs_FACE); x.More(); x.Next())
  {
    const TopoDS_Face&              f = TopoDS::Face(x.Current());
    const occ::handle<Geom_Surface> s = BRep_Tool::Surface(f);
    if (!ours.count(s))
      continue;
    double b[4];
    BRepTools::UVBounds(f, b[0], b[1], b[2], b[3]);
    const auto [u, first] = used.try_emplace(s, std::array<double, 4>{b[0], b[1], b[2], b[3]});
    for (size_t k = 0; k < 4 && !first; ++k)
      u->second[k] = k % 2 == 0 ? std::min(u->second[k], b[k]) : std::max(u->second[k], b[k]);
  }
  for (const auto& [s, u] : used)
  {
    const occ::handle<Geom_OffsetSurface>  off = occ::down_cast<Geom_OffsetSurface>(s);
    const occ::handle<Geom_BSplineSurface> was = occ::down_cast<Geom_BSplineSurface>(off.IsNull() ? s : off->BasisSurface());
    if (was.IsNull() || was->IsUPeriodic() || was->IsVPeriodic())
      continue;
    double b[4];
    was->Bounds(b[0], b[1], b[2], b[3]);
    for (size_t k = 0; k < 4; k += 2)
    {
      const double more = 1e-3 * (u[k + 1] - u[k]);
      b[k] = std::max(b[k], u[k] - more), b[k + 1] = std::min(b[k + 1], u[k + 1] + more);
    }
    const occ::handle<Geom_BSplineSurface> now = off.IsNull() ? was : occ::down_cast<Geom_BSplineSurface>(was->Copy());
    now->Segment(b[0], b[1], b[2], b[3]);
    if (!off.IsNull())
      off->SetBasisSurface(now, true);
  }
}

constexpr const char* SPENT = "more work than a Shell may take";

bool   point_in(const TopoDS_Face& f, gp_Pnt& p, gp_Dir& n);
double turn_at(const TopoDS_Edge& e, const TopoDS_Face& A, const TopoDS_Face& B, double part);

// (Outward.) The solid's edges: those two kept faces run on over smoothly, and each one's faces.
struct Beside
{
  ShapeIMap                                        smooth;
  const TopTools_IndexedDataMapOfShapeListOfShape* faces = nullptr;
};

// Whether a face's edge is a corner of the solid's (less than half round) that a way off it leaves past the edge's other
// face: what lies there is behind that one, not the first one's wall.
bool past_its_neighbour(const TopoDS_Edge& e, const TopoDS_Face& f, double at, const gp_Vec& w, const Beside& beside)
{
  if (!beside.faces->Contains(e) || beside.faces->FindFromKey(e).Extent() != 2)
    return false;
  const TopoDS_Face &a = TopoDS::Face(beside.faces->FindFromKey(e).First()), &b = TopoDS::Face(beside.faces->FindFromKey(e).Last()), &g = a.IsSame(f) ? b : a;
  double                          s0, s1;
  const occ::handle<Geom2d_Curve> c = curve_in(e, g, s0, s1);
  if (c.IsNull() || turn_at(e, f, g, (at - s0) / (s1 - s0)) > -1e-2)
    return false;
  gp_Pnt         p;
  gp_Vec         du, dv;
  const gp_Pnt2d q = c->Value(at);
  BRep_Tool::Surface(g)->D1(q.X(), q.Y(), p, du, dv);
  const gp_Vec n = g.Orientation() == TopAbs_REVERSED ? dv.Crossed(du) : du.Crossed(dv);
  return w.Dot(n) > 2e-2 * w.Magnitude() * n.Magnitude();
}

// Whether a point is on the solid's side of a face where it is nearest: a wall never reaches through what is on the
// face's other side (a thin plate, open on one side). (Where it runs on over a smooth edge `beside` it only straight off
// it: past that line it is the next face's wall or none.)
bool on_its_side(const BRepExtrema_DistShapeShape& d, const TopoDS_Face& f, const gp_Pnt& p, const Beside* beside)
{
  const BRepAdaptor_Surface on(f, false);
  for (int i = 1; i <= d.NbSolution(); ++i)
  {
    const gp_Vec w(d.PointOnShape2(i), p);
    gp_Pnt2d     at;
    double       u = 0, v = 0;
    switch (d.SupportTypeShape2(i))
    {
      case BRepExtrema_IsInFace:
        d.ParOnFaceS2(i, u, v);
        at = gp_Pnt2d(u, v);
        break;
      case BRepExtrema_IsOnEdge: {
        double                          a, b;
        const occ::handle<Geom2d_Curve> c = curve_in(TopoDS::Edge(d.SupportOnShape2(i)), f, a, b);
        if (c.IsNull())
          return true;
        d.ParOnEdgeS2(i, u);
        at = c->Value(u);
        break;
      }
      default:
        at = BRep_Tool::Parameters(TopoDS::Vertex(d.SupportOnShape2(i)), f);
    }
    gp_Pnt q;
    gp_Vec du, dv;
    on.D1(at.X(), at.Y(), q, du, dv);
    const gp_Vec n = f.Orientation() == TopAbs_REVERSED ? dv.Crossed(du) : du.Crossed(dv);
    const bool   edge = beside != nullptr && d.SupportTypeShape2(i) == BRepExtrema_IsOnEdge, over = edge && beside->smooth.Contains(d.SupportOnShape2(i));
    if (edge && !over && past_its_neighbour(TopoDS::Edge(d.SupportOnShape2(i)), f, u, w, *beside))
      continue;
    if (n.Magnitude() < 1e-20 || w.Dot(n) <= 2e-2 * w.Magnitude() * n.Magnitude())
    {
      if (!over || w.Dot(n) <= -0.998 * w.Magnitude() * n.Magnitude())
        return true;
    }
  }
  return d.NbSolution() == 0;
}

// Whether the straight way between two points leads through the part from out of an opened face (a thin web, opened on
// one side): no wall off a kept face reaches past it. (Through a kept face, that one is nearer.)
struct Webs
{
  BRepClass3d_SolidClassifier& walls;  // in the space around the part
  std::vector<Bnd_Box>         opened; // (none inward)

  bool between(const gp_Pnt& a, const gp_Pnt& b) const
  {
    Bnd_Box way(a, a);
    way.Add(b);
    if (std::all_of(opened.begin(), opened.end(), [&](const Bnd_Box& o) { return o.IsOut(way); }))
      return false;
    for (int k = 1; k < 10; ++k)
    {
      walls.Perform(a.Translated(gp_Vec(a, b) * (0.1 * k)), 1e-9);
      if (walls.State() == TopAbs_OUT)
        return true;
    }
    return false;
  }
  bool between(const BRepExtrema_DistShapeShape& d, const gp_Pnt& p) const
  {
    for (int i = 1; i <= d.NbSolution(); ++i)
      if (!between(d.PointOnShape2(i), p))
        return false;
    return d.NbSolution() > 0;
  }
};

// A point inside a face, off its edges.
bool point_in(const TopoDS_Face& f, gp_Pnt& p, gp_Dir& n)
{
  double u0, u1, v0, v1;
  BRepTools::UVBounds(f, u0, u1, v0, v1);
  BRepAdaptor_Surface     s(f, false);
  BRepClass_FaceClassifier cl;
  for (int m = 2; m <= 32; m *= 2)
    for (int i = 1; i < m; ++i)
      for (int j = 1; j < m; ++j)
      {
        if (m > 2 && i % 2 == 0 && j % 2 == 0)
          continue;
        const gp_Pnt2d uv(u0 + (u1 - u0) * i / m, v0 + (v1 - v0) * j / m);
        cl.Perform(f, uv, 1e-9);
        if (cl.State() != TopAbs_IN)
          continue;
        gp_Vec du, dv;
        s.D1(uv.X(), uv.Y(), p, du, dv);
        const gp_Vec c = du.Crossed(dv);
        if (c.Magnitude() < 1e-20)
          continue;
        n = gp_Dir(f.Orientation() == TopAbs_REVERSED ? -c : c);
        return true;
      }
  return false;
}

// A kept face: its offset surface, the face's own parameters and those run on, the ways it closes.
struct Kept
{
  const Beside*             beside = nullptr;
  TopoDS_Face               face;
  occ::handle<Geom_Surface> base, off;
  double                    d;
  double                    own[4], box[4];
  bool                      closed[2] = {false, false};
  bool                      folds     = false;
  bool                      curls     = false; // (its offset folds over itself)
  bool                      tipped    = false; // (a cone's, its sheet ended at the tip)
  bool                      all_round = false; // (part of a cone's, its tipped sheet run on all the way round: a slit would open the tip)
  bool                      dead      = false; // (its offset nowhere a cavity's side)
  bool                      gone      = false; // (a blend as tight as the wall: its offset a line or a point, where its neighbours' meet)
  // (A closed way opened at a fold, `from` on: the face's own parameters below it stand a `period` on.)
  int                       opened = -1;
  double                    from = 0, period = 0;

  // Whether the box's two sides across c are one place.
  bool meets_itself(int c) const
  {
    return (c == 0 && all_round) || (opened == c && box[2 * c + 1] - box[2 * c] > period * (1 - 1e-6));
  }
  gp_Pnt2d on(gp_Pnt2d q) const
  {
    if (opened >= 0 && q.Coord(opened + 1) < from)
      q.SetCoord(opened + 1, q.Coord(opened + 1) + period);
    return q;
  }
  gp_Pnt2d own_of(gp_Pnt2d q) const
  {
    if (opened >= 0 && q.Coord(opened + 1) > first + period)
      q.SetCoord(opened + 1, q.Coord(opened + 1) - period);
    return q;
  }
  double first = 0; // (its own start)
  // (Where the two halves of the sheet of one closed one way part.)
  double parted = 1e300;
  double middle() const
  {
    const int c = closed[0] ? 0 : 1;
    return parted < 1e299 ? parted : 0.5 * (own[2 * c] + own[2 * c + 1]);
  }
};

// The greatest length a parameter of U goes at one end, over V from v0 to v1.
double speed_at(const occ::handle<Geom_BSplineSurface>& s, bool at_end, double v0, double v1)
{
  double a0, a1, b0, b1, most = 0;
  s->Bounds(a0, a1, b0, b1);
  for (int i = 0; i <= 8; ++i)
  {
    gp_Pnt p;
    gp_Vec du, dv;
    s->D1(at_end ? a1 : a0, v0 + (v1 - v0) * i / 8, p, du, dv);
    most = std::max(most, du.Magnitude());
  }
  return most;
}

// A swept surface's open free-form curve run on straight past both its ends, by `length(end, way)` each (0: not there), at
// the same parameters; null where it doesn't.
template <class Length>
occ::handle<Geom_Curve> longer_curve(const occ::handle<Geom_SweptSurface>& s, Length length)
{
  occ::handle<Geom_Curve> c = s->BasisCurve();
  while (c->IsKind(STANDARD_TYPE(Geom_TrimmedCurve)))
    c = occ::down_cast<Geom_TrimmedCurve>(c)->BasisCurve();
  const auto own = occ::down_cast<Geom_BSplineCurve>(c);
  if (own.IsNull() || own->IsPeriodic() || own->IsClosed())
    return {};
  occ::handle<Geom_BoundedCurve> on = occ::down_cast<Geom_BoundedCurve>(own->Copy());
  for (const bool after : {false, true})
  {
    gp_Pnt p;
    gp_Vec way;
    own->D1(after ? own->LastParameter() : own->FirstParameter(), p, way);
    if (way.Magnitude() < 1e-12)
      continue;
    way = way.Normalized() * (after ? 1 : -1);
    if (const double l = length(p, way); l > 0)
      GeomLib::ExtendCurveToPoint(on, p.Translated(way * l), 1, after);
  }
  for (int i = 0; i <= 16; ++i)
    if (const double x = own->FirstParameter() + (own->LastParameter() - own->FirstParameter()) * i / 16; on->Value(x).Distance(own->Value(x)) > 1e-9)
      return {};
  return on;
}

// Whether a surface's part shrinks to a curve when offset: a rounding whose radius is the wall's thickness.
bool offset_is_a_curve(const occ::handle<Geom_Surface>& g, double d, const double own[4])
{
  constexpr int    N      = 8;
  constexpr double NARROW = 5e-6;
  const double     long_u = own[1] - own[0], long_v = own[3] - own[2];
  const auto       off    = [&](double u, double v, gp_Pnt& p) {
    gp_Vec du, dv;
    g->D1(u, v, p, du, dv);
    const gp_Vec n = du.Crossed(dv);
    if (n.Magnitude() == 0 || n.Magnitude() < 1e-12 * std::max(du.SquareMagnitude(), dv.SquareMagnitude()))
      return false;
    p.Translate(n * (d / n.Magnitude()));
    return true;
  };
  const auto at = [&](int w, double along, double across, gp_Pnt& p) {
    return off(own[0] + long_u * (w == 0 ? across : along), own[2] + long_v * (w == 0 ? along : across), p);
  };
  for (int w = 0; w < 2; ++w) // (across the way `w`; its sections may slide a little along the curve)
  {
    bool   thin = true;
    gp_Pnt first, half, p, q;
    if (!at(w, 0, 0, first) || !at(w, 0.5, 0, half))
      return false;
    for (int j = 0; j <= N && thin; ++j)
    {
      const double s = double(j) / N;
      if (!at(w, std::max(0.0, s - 1e-4), 0, p) || !at(w, std::min(1.0, s + 1e-4), 0, q))
        return false;
      const gp_Vec t(p, q);
      if (t.Magnitude() < 1e-9)
        return false;
      gp_Pnt on;
      if (!at(w, s, 0, on))
        return false;
      for (int i = 1; i <= N && thin; ++i)
      {
        if (!at(w, s, double(i) / N, p))
          return false;
        const gp_Vec to(on, p);
        thin = to.Magnitude() < 20 * NARROW && to.Crossed(t).Magnitude() <= NARROW * t.Magnitude();
      }
    }
    if (thin && first.Distance(half) > 100 * NARROW)
      return true;
  }
  return false;
}

// A surface of revolution whose free-form meridian runs on straight by `run` past both its ends (not to its axis), or an
// extrusion whose free-form curve does (as live's); null where it doesn't.
occ::handle<Geom_Surface> longer_sweep(const occ::handle<Geom_SweptSurface>& s, double run)
{
  const auto                    rev = occ::down_cast<Geom_SurfaceOfRevolution>(s);
  const occ::handle<Geom_Curve> on  = longer_curve(s, [&](const gp_Pnt& p, const gp_Vec& way) {
    if (rev.IsNull())
      return run;
    const gp_Lin axis(rev->Axis());
    if (axis.Distance(p) < 1e-7)
      return 0.0;
    const gp_Vec to_axis(p, ElCLib::Value(ElCLib::Parameter(axis, p), axis));
    const double nearing = way.Dot(to_axis.Normalized());
    return nearing > 0 ? std::min(run, 0.9 * to_axis.Magnitude() / nearing) : run;
  });
  if (on.IsNull())
    return {};
  const occ::handle<Geom_Surface> out = occ::down_cast<Geom_Surface>(s->Copy());
  if (!rev.IsNull())
    occ::down_cast<Geom_SurfaceOfRevolution>(out)->SetBasisCurve(on);
  else
    occ::down_cast<Geom_SurfaceOfLinearExtrusion>(out)->SetBasisCurve(on);
  return out;
}

// A cone's sheet run on past the tip of the cone it lies on ends there: past it is the other half, which no wall has.
void end_at_the_tip(const occ::handle<Geom_Surface>& base, Kept& k)
{
  const GeomAdaptor_Surface from(base), to(k.off);
  if (from.GetType() != GeomAbs_Cone || to.GetType() != GeomAbs_Cone)
    return;
  const auto   tip_at = [](const gp_Cone& c) { return -c.RefRadius() / std::sin(c.SemiAngle()); };
  const double was = tip_at(from.Cone()), tip = tip_at(to.Cone()), least = 1e-6 * (k.own[3] - k.own[2]);
  if (k.own[2] >= was - least)
  {
    if (k.own[3] > tip + least && k.box[2] < tip)
      k.box[2] = tip, k.tipped = true;
  }
  else if (k.own[3] <= was + least && k.own[2] < tip - least && k.box[3] > tip)
    k.box[3] = tip, k.tipped = true;
}

bool kept_of(const TopoDS_Face& f, double t, double run, Kept& k, std::string& why)
{
  k.face                      = f;
  const double              d = f.Orientation() == TopAbs_REVERSED ? t : -t;
  occ::handle<Geom_Surface> g = BRep_Tool::Surface(f);
  while (g->IsKind(STANDARD_TYPE(Geom_RectangularTrimmedSurface)))
    g = occ::down_cast<Geom_RectangularTrimmedSurface>(g)->BasisSurface();
  BRepTools::UVBounds(f, k.own[0], k.own[1], k.own[2], k.own[3]);
  for (TopExp_Explorer x(f, TopAbs_EDGE); x.More(); x.Next())
  {
    const TopoDS_Edge& e = TopoDS::Edge(x.Current());
    if (!seam_in(e, f))
      continue;
    double                          a, b;
    const occ::handle<Geom2d_Curve> c = curve_in(e, f, a, b);
    k.closed[std::abs(c->Value(a).X() - c->Value(b).X()) < std::abs(c->Value(a).Y() - c->Value(b).Y()) ? 0 : 1] = true;
  }
  if (auto bs = occ::down_cast<Geom_BSplineSurface>(g); !bs.IsNull())
  {
    occ::handle<Geom_BSplineSurface> np = occ::down_cast<Geom_BSplineSurface>(bs->Copy());
    if (np->IsUPeriodic())
      np->SetUNotPeriodic();
    if (np->IsVPeriodic())
      np->SetVNotPeriodic();
    double first[4];
    np->Bounds(first[0], first[1], first[2], first[3]);
    // (Each open side by its end span's polynomial, else along its tangents, else not; as far as the surface's own
    // side goes, which a side run on before may be far from.)
    for (int side = 0; side < 4; ++side)
    {
      if (k.closed[side / 2])
        continue;
      occ::handle<Geom_BSplineSurface> from = occ::down_cast<Geom_BSplineSurface>(np->Copy());
      if (side > 1)
        from->ExchangeUV();
      const double *across = side > 1 ? first : first + 2;
      double        a0, a1, b0, b1;
      from->Bounds(a0, a1, b0, b1);
      const double                     len = run * speed_at(from, side % 2 == 1, b0, b1) / std::max(1e-12, speed_at(from, side % 2 == 1, across[0], across[1]));
      occ::handle<Geom_BSplineSurface> ext = quad::continued_u(from, len, side % 2 == 1);
      if (ext.IsNull())
        ext = quad::linear_u(from, run, side % 2 == 1);
      if (ext.IsNull())
      {
        if (std::getenv("NOSHAPE_SHELL_DEBUG"))
          std::fprintf(stderr, "sheets:   side %d of a B-spline face not run on (rational %d)\n", side, (int)(np->IsURational() || np->IsVRational()));
        continue;
      }
      if (side > 1)
        ext->ExchangeUV();
      np = ext;
    }
    g = np;
  }
  else if (auto swept = occ::down_cast<Geom_SweptSurface>(g); !swept.IsNull() && !k.closed[swept->IsKind(STANDARD_TYPE(Geom_SurfaceOfRevolution)) ? 1 : 0])
    if (const occ::handle<Geom_Surface> on = longer_sweep(swept, run); !on.IsNull())
      g = on;
  // (The face's parameters run on by the length, within the surface's own; a closed way whole.)
  double B[4];
  g->Bounds(B[0], B[1], B[2], B[3]);
  gp_Pnt p;
  gp_Vec du, dv;
  g->D1(0.5 * (k.own[0] + k.own[1]), 0.5 * (k.own[2] + k.own[3]), p, du, dv);
  if (du.Magnitude() < 1e-12 || dv.Magnitude() < 1e-12)
    return why = "a face's middle singular", false;
  for (int w = 0; w < 2; ++w)
  {
    const double on = k.closed[w] ? 0 : run / (w == 0 ? du : dv).Magnitude();
    k.box[2 * w] = k.own[2 * w], k.box[2 * w + 1] = k.own[2 * w + 1];
    // (A way that goes round never ends, but not on into itself.)
    if (const bool round = w == 0 ? g->IsUPeriodic() : g->IsVPeriodic(); round && !k.closed[w])
    {
      const double period = w == 0 ? g->UPeriod() : g->VPeriod(), more = std::min(on, 0.45 * (period - (k.own[2 * w + 1] - k.own[2 * w])));
      k.box[2 * w] -= more, k.box[2 * w + 1] += more;
    }
    else if (!k.closed[w])
      k.box[2 * w] = std::max(B[2 * w], k.own[2 * w] - on), k.box[2 * w + 1] = std::min(B[2 * w + 1], k.own[2 * w + 1] + on);
  }
  BRepOffset_Status st;
  k.base = g, k.d = d;
  k.off = offset_of(g, d, st);
  const GeomAbs_SurfaceType kind = BRepAdaptor_Surface(f, false).GetType();
  if (st == BRepOffset_Degenerated && (kind == GeomAbs_Cylinder || kind == GeomAbs_Sphere || kind == GeomAbs_Torus))
    return k.gone = k.dead = true;
  // (A whole dimple narrower than the wall: its offset, past the ball's centre, is nearer than the wall to the dimple everywhere.)
  if (kind == GeomAbs_Sphere && (k.closed[0] || k.closed[1]))
  {
    const gp_Sphere ball = GeomAdaptor_Surface(g).Sphere();
    if (ball.Radius() + (du.Crossed(dv).Dot(gp_Vec(ball.Location(), p)) > 0 ? d : -d) < 0)
      return k.gone = k.dead = true;
  }
  if (k.off.IsNull() || st == BRepOffset_Degenerated)
    return why = "a face's offset degenerate", false;
  if (!occ::down_cast<Geom_BSplineSurface>(g).IsNull() && offset_is_a_curve(g, d, k.own))
    return k.gone = k.dead = true;
  if (kind == GeomAbs_Cone)
    end_at_the_tip(g, k);
  if (k.tipped && !k.closed[0] && k.box[1] - k.box[0] + 1e-9 >= 0.9 * 2 * M_PI)
  {
    const double middle = 0.5 * (k.own[0] + k.own[1]);
    k.box[0] = middle - M_PI, k.box[1] = middle + M_PI, k.all_round = true;
  }
  return true;
}

// Where two kept faces run on into each other nearly smoothly somewhere along an edge, their offsets past it touch or
// cross at next to no angle, which no intersection finds: the offsets' own common edge, solved from the edge's points,
// which both sheets end on.
struct Weld
{
  TopoDS_Edge               from;
  int                       side[2];
  occ::handle<Geom_Curve>   c3;
  occ::handle<Geom2d_Curve> pc[2];
  double                    s0 = 0, s1 = 0, gap = 0;
  std::vector<double>       cuts;
  std::vector<TopoDS_Edge>  parts;
  std::vector<TopoDS_Vertex> ends;
};

// The least step x of A x = b (4 by 4), its weak directions left out.
void least_step(const double A[4][4], const double b[4], double x[4])
{
  math_Matrix M(1, 4, 1, 4);
  math_Vector B(1, 4), X(1, 4);
  for (int i = 0; i < 4; ++i)
  {
    B(i + 1) = b[i];
    for (int j = 0; j < 4; ++j)
      M(i + 1, j + 1) = A[i][j];
  }
  math_SVD svd(M);
  svd.Solve(B, X, 1e-6);
  for (int i = 0; i < 4; ++i)
    x[i] = X(i + 1);
}

// A point of a weld: on both offsets.
struct Pt
{
  double   s;
  gp_Pnt   p;
  gp_Pnt2d uv[2];
  double   gap = 0;
};

// A weld's curves through as many of its points as they need.
bool fitted(Weld& w, const Kept* const K[2], const std::function<bool(double, Pt&)>& at, double fit, std::string& why)
{
  std::vector<Pt> pts;
  for (int i = 0; i <= 32; ++i)
  {
    Pt x;
    if (!at(w.s0 + (w.s1 - w.s0) * i / 32, x))
      return why = "an offsets' common line not found", false;
    pts.push_back(x);
  }
  for (int round = 0; round < 10; ++round)
  {
    if (work_steps(2 * pts.size()))
      return why = SPENT, false;
    if (std::getenv("NOSHAPE_SHELL_DEBUG"))
      std::fprintf(stderr, "sheets:   weld round %d: %zu points\n", round, pts.size());
    const int                          n  = (int)pts.size();
    occ::handle<TColgp_HArray1OfPnt>   h3 = new TColgp_HArray1OfPnt(1, n);
    occ::handle<TColStd_HArray1OfReal> hs = new TColStd_HArray1OfReal(1, n);
    for (int i = 0; i < n; ++i)
      h3->SetValue(i + 1, pts[(size_t)i].p), hs->SetValue(i + 1, pts[(size_t)i].s);
    GeomAPI_Interpolate i3(h3, hs, false, 1e-15);
    i3.Perform();
    if (!i3.IsDone())
      return why = "an offsets' common line not fitted", false;
    w.c3 = i3.Curve();
    for (int k = 0; k < 2; ++k)
    {
      occ::handle<TColgp_HArray1OfPnt2d> h2 = new TColgp_HArray1OfPnt2d(1, n);
      for (int i = 0; i < n; ++i)
        h2->SetValue(i + 1, pts[(size_t)i].uv[k]);
      Geom2dAPI_Interpolate i2(h2, hs, false, 1e-15);
      i2.Perform();
      if (!i2.IsDone())
        return why = "an offsets' common line not fitted", false;
      w.pc[k] = i2.Curve();
    }
    std::vector<Pt> next = {pts.front()};
    double          worst = 0;
    for (size_t i = 0; i + 1 < pts.size(); ++i)
    {
      const double s   = 0.5 * (pts[i].s + pts[i + 1].s);
      double       err = 0;
      for (int k = 0; k < 2; ++k)
      {
        const gp_Pnt2d q = w.pc[k]->Value(s);
        err              = std::max(err, K[k]->off->Value(q.X(), q.Y()).Distance(w.c3->Value(s)));
      }
      if (err > worst)
        worst = err;
      Pt x;
      // (Later on those near it too: a closer stretch beside a wide one of a circle pushes that over it, one after another.)
      if (err > (round < 4 ? 1.0 : 0.3) * fit + 0.6 * std::max(pts[i].gap, pts[i + 1].gap))
      {
        if (!at(s, x))
          return why = "an offsets' common line not found", false;
        next.push_back(x);
      }
      next.push_back(pts[i + 1]);
    }
    if (next.size() == pts.size())
    {
      for (const Pt& x : pts)
        w.gap = std::max(w.gap, x.gap);
      return true;
    }
    pts = std::move(next);
  }
  return why = "an offsets' common line not fitted", false;
}

// (`part`: from its first to its second parameter alone, which may run on past the edge's end into its start.)
bool weld_of(const TopoDS_Edge& e, const Kept& A, const Kept& B, Weld& w, std::string& why, const double* part = nullptr)
{
  w.from                           = e;
  const Kept*                   K[2] = {&A, &B};
  occ::handle<Geom2d_Curve>     from[2];
  const occ::handle<Geom_Curve> c = BRep_Tool::Curve(e, w.s0, w.s1);
  for (int k = 0; k < 2; ++k)
  {
    double a, b;
    from[k] = curve_in(e, K[k]->face, a, b);
    if (from[k].IsNull() || c.IsNull())
      return why = "a smooth edge without its curves", false;
  }
  const double end = w.s1, whole = w.s1 - w.s0;
  const bool   ring = TopExp::FirstVertex(e).IsSame(TopExp::LastVertex(e));
  if (part != nullptr)
    w.s0 = part[0], w.s1 = part[1];
  auto at_once = [&](double s, Pt& x) {
    gp_Pnt C;
    gp_Vec T;
    const double at_edge = ring && s > end ? s - whole : s;
    c->D1(at_edge, C, T);
    if (T.Magnitude() < 1e-300)
      return false;
    T.Normalize();
    x.s = s;
    for (int k = 0; k < 2; ++k)
      x.uv[k] = K[k]->on(from[k]->Value(at_edge));
    for (int it = 0; it < 30; ++it)
    {
      gp_Pnt P[2];
      gp_Vec du[2], dv[2];
      for (int k = 0; k < 2; ++k)
        K[k]->off->D1(x.uv[k].X(), x.uv[k].Y(), P[k], du[k], dv[k]);
      const gp_Vec d(P[1], P[0]);
      const double off = gp_Vec(C, P[0]).Dot(T);
      x.p              = gp_Pnt(0.5 * (P[0].XYZ() + P[1].XYZ()));
      if (d.Magnitude() < 1e-11 && std::abs(off) < 1e-11)
        return true;
      // (Unit columns: the parameters' scales differ.)
      const gp_Vec col[4] = {du[0], dv[0], -du[1], -dv[1]};
      double       M[4][4], b[4] = {-d.X(), -d.Y(), -d.Z(), -off}, y[4];
      for (int j = 0; j < 4; ++j)
      {
        const double m = col[j].Magnitude();
        if (m < 1e-12)
          return false;
        M[0][j] = col[j].X() / m, M[1][j] = col[j].Y() / m, M[2][j] = col[j].Z() / m, M[3][j] = j < 2 ? col[j].Dot(T) / m : 0.0;
      }
      least_step(M, b, y);
      // (Near a fold a small way on the offset is a long one on the face: never past a tenth of the face at once.)
      double d_uv[4], part_of = 1;
      for (int j = 0; j < 4; ++j)
      {
        const double wide = K[j / 2]->own[2 * (j % 2) + 1] - K[j / 2]->own[2 * (j % 2)];
        d_uv[j]           = y[j] / col[j].Magnitude();
        part_of           = std::min(part_of, 0.1 * wide / std::max(1e-300, std::abs(d_uv[j])));
      }
      for (int k = 0; k < 2; ++k)
        x.uv[k].SetCoord(x.uv[k].X() + part_of * d_uv[2 * k], x.uv[k].Y() + part_of * d_uv[2 * k + 1]);
    }
    return false;
  };
  const double MEETS = std::max(1e-5, 0.01 * std::abs(A.d));
  auto nearest = [&](double s, Pt& x) {
    gp_Pnt C;
    gp_Vec T;
    const double at_edge = ring && s > end ? s - whole : s;
    c->D1(at_edge, C, T);
    if (T.Magnitude() < 1e-300)
      return false;
    T.Normalize();
    x.s = s;
    for (int k = 0; k < 2; ++k)
      x.uv[k] = K[k]->on(from[k]->Value(at_edge));
    // (Damped, less as it gains.)
    double damp = 1e-3, miss = 1e300;
    for (int it = 0; it < 200 && damp < 1e6; ++it)
    {
      gp_Pnt P[2];
      gp_Vec du[2], dv[2];
      for (int k = 0; k < 2; ++k)
        K[k]->off->D1(x.uv[k].X(), x.uv[k].Y(), P[k], du[k], dv[k]);
      const gp_Vec d(P[1], P[0]);
      const double off    = gp_Vec(C, P[0]).Dot(T), b[4] = {-d.X(), -d.Y(), -d.Z(), -off};
      const gp_Vec col[4] = {du[0], dv[0], -du[1], -dv[1]};
      x.p                 = gp_Pnt(0.5 * (P[0].XYZ() + P[1].XYZ()));
      x.gap               = d.Magnitude();
      miss                = std::sqrt(d.SquareMagnitude() + off * off);
      if (miss < 1e-11)
        return true;
      double M[4][4];
      for (int j = 0; j < 4; ++j)
      {
        const double m = col[j].Magnitude();
        if (m < 1e-12)
          return false;
        M[0][j] = col[j].X() / m, M[1][j] = col[j].Y() / m, M[2][j] = col[j].Z() / m, M[3][j] = j < 2 ? col[j].Dot(T) / m : 0.0;
      }
      bool gained = false;
      for (; !gained && damp < 1e6; damp *= 10)
      {
        math_Matrix N(1, 4, 1, 4, 0.0);
        math_Vector g(1, 4, 0.0), y(1, 4);
        for (int j = 0; j < 4; ++j)
          for (int r = 0; r < 4; ++r)
          {
            g(j + 1) += M[r][j] * b[r];
            for (int l = 0; l < 4; ++l)
              N(j + 1, l + 1) += M[r][j] * M[r][l];
          }
        for (int j = 1; j <= 4; ++j)
          N(j, j) += damp;
        math_Gauss solve(N);
        if (!solve.IsDone())
          continue;
        solve.Solve(g, y);
        gp_Pnt2d to[2];
        for (int k = 0; k < 2; ++k)
          to[k].SetCoord(x.uv[k].X() + y(2 * k + 1) / col[2 * k].Magnitude(), x.uv[k].Y() + y(2 * k + 2) / col[2 * k + 1].Magnitude());
        gp_Pnt now[2];
        try
        {
          for (int k = 0; k < 2; ++k)
            now[k] = K[k]->off->Value(to[k].X(), to[k].Y());
        }
        catch (const Standard_Failure&)
        {
          continue;
        }
        const double off1 = gp_Vec(C, now[0]).Dot(T), miss1 = std::sqrt(now[0].SquareDistance(now[1]) + off1 * off1);
        if (miss1 >= miss * (1 - 1e-9))
          continue;
        x.uv[0] = to[0], x.uv[1] = to[1];
        gained  = true;
        damp    = std::max(1e-12, damp / 100); // (times 10 by the loop)
      }
      if (!gained)
        break;
    }
    return true;
  };
  auto at = [&](double s, Pt& x) {
    try
    {
      if (at_once(s, x))
        return true;
    }
    catch (const Standard_Failure&) // (off the surface, where its offset throws)
    {
    }
    // (Two offsets side by side need never cross: where they come nearest, if that is as good as meeting.)
    try
    {
      if (nearest(s, x) && x.gap < MEETS)
        return true;
    }
    catch (const Standard_Failure&)
    {
    }
    if (std::getenv("NOSHAPE_SHELL_DEBUG"))
      std::fprintf(stderr, "sheets:   nearest at s %.6f of %.6f..%.6f: gap %.2e at %.3f %.3f %.3f\n", s, w.s0, w.s1, x.gap, x.p.X() * 1e3, x.p.Y() * 1e3, x.p.Z() * 1e3);
    return false;
  };
  if (fitted(w, K, at, 2e-8, why))
    return true;
  // (Offsets that touch along the edge without ending on it cross to either side of it in turns: then its own line.)
  auto own_line = [&](double s, Pt& x) {
    const double at_edge = ring && s > end ? s - whole : s;
    gp_Pnt       P[2];
    x.s = s;
    for (int k = 0; k < 2; ++k)
      x.uv[k] = K[k]->on(from[k]->Value(at_edge)), P[k] = K[k]->off->Value(x.uv[k].X(), x.uv[k].Y());
    x.p   = gp_Pnt(0.5 * (P[0].XYZ() + P[1].XYZ()));
    x.gap = P[0].Distance(P[1]);
    return x.gap < std::max(1e-6, 0.005 * std::abs(A.d)); // (0.3 degrees between the faces there)
  };
  w.gap = 0;
  std::string own_why;
  if (why == SPENT || !fitted(w, K, own_line, 2e-8, own_why))
    return false;
  if (std::getenv("NOSHAPE_SHELL_DEBUG"))
    std::fprintf(stderr, "sheets:   along the edge itself, gap %.2e\n", w.gap);
  return true;
}

// The line two folding faces' offsets meet on, from one common vertex of their sheets to the other: followed by the
// first one's way across its fold, as along the corner's own edge it doubles back.
bool corner_of(const Kept& A, const Kept& B, const TopoDS_Face sheets[2], const TopoDS_Vertex v[2], Weld& w, std::string& why)
{
  const Kept*                          K[2] = {&A, &B};
  std::map<double, std::array<double, 4>> known;
  for (int e = 0; e < 2; ++e)
  {
    std::array<double, 4>& x = known[e];
    for (int k = 0; k < 2; ++k)
    {
      const gp_Pnt2d q = BRep_Tool::Parameters(v[e], sheets[k]);
      x[2 * (size_t)k] = q.X(), x[2 * (size_t)k + 1] = q.Y();
    }
  }
  const std::array<double, 4> x0 = known[0], x1 = known[1];
  auto part = [&](int j) { return std::abs(x1[(size_t)j] - x0[(size_t)j]) / (A.own[2 * j + 1] - A.own[2 * j]); };
  const int by = part(0) >= part(1) ? 0 : 1;
  auto at = [&](double s, Pt& x) {
    auto hi = known.lower_bound(s), lo = hi;
    if (hi == known.end())
      return false;
    if (hi->first > s)
      --lo;
    const double          f = hi == lo ? 0 : (s - lo->first) / (hi->first - lo->first);
    std::array<double, 4> q;
    for (size_t j = 0; j < 4; ++j)
      q[j] = lo->second[j] + f * (hi->second[j] - lo->second[j]);
    q[(size_t)by] = x0[(size_t)by] + s * (x1[(size_t)by] - x0[(size_t)by]);
    x.s           = s;
    for (int it = 0; it < 40; ++it)
    {
      gp_Pnt P[2];
      gp_Vec D[4];
      for (int k = 0; k < 2; ++k)
        K[k]->off->D1(q[2 * (size_t)k], q[2 * (size_t)k + 1], P[k], D[2 * k], D[2 * k + 1]);
      const gp_Vec d(P[0], P[1]);
      if (d.Magnitude() < 1e-11)
      {
        x.p = gp_Pnt(0.5 * (P[0].XYZ() + P[1].XYZ()));
        for (int k = 0; k < 2; ++k)
          x.uv[k].SetCoord(q[2 * (size_t)k], q[2 * (size_t)k + 1]);
        known[s] = q;
        return true;
      }
      const int    j[3]   = {1 - by, 2, 3};
      const gp_Vec col[3] = {D[1 - by], -D[2], -D[3]};
      double       m[3], y[3], part_of = 1;
      for (int i = 0; i < 3; ++i)
        if ((m[i] = col[i].Magnitude()) < 1e-12)
          return false;
      const gp_Vec a = col[0] / m[0], b = col[1] / m[1], c = col[2] / m[2];
      const double det = a.Dot(b.Crossed(c));
      if (std::abs(det) < 1e-9)
        return false;
      y[0] = d.Dot(b.Crossed(c)) / det, y[1] = a.Dot(d.Crossed(c)) / det, y[2] = a.Dot(b.Crossed(d)) / det;
      for (int i = 0; i < 3; ++i)
      {
        const Kept& k = *K[j[i] / 2];
        y[i] /= m[i];
        part_of = std::min(part_of, 0.02 * (k.own[2 * (j[i] % 2) + 1] - k.own[2 * (j[i] % 2)]) / std::max(1e-300, std::abs(y[i])));
      }
      for (int i = 0; i < 3; ++i)
        q[(size_t)j[i]] += part_of * y[i];
    }
    return false;
  };
  w.s0 = 0, w.s1 = 1;
  return fitted(w, K, at, 2e-7, why);
}

// A weld in parts from side line to side line of the faces it goes round (of one that doesn't close: a loop on it).
bool cut_weld(Weld& w, const Kept& A, const Kept& B)
{
  const Kept* K[2] = {&A, &B};
  w.cuts           = {w.s0, w.s1};
  for (int k = 0; k < 2; ++k)
  {
    if (!K[k]->closed[0] && !K[k]->closed[1])
      continue;
    const int    c   = K[k]->closed[0] ? 0 : 1;
    const double mid = K[k]->middle();
    double       lo = w.s0, hi = w.s1;
    auto         f = [&](double s) { return w.pc[k]->Value(s).Coord(c + 1) - mid; };
    if (f(lo) * f(hi) >= 0)
      return false;
    const double sign = f(lo) < 0 ? 1 : -1;
    for (int i = 0; i < 80; ++i)
      (sign * f(0.5 * (lo + hi)) < 0 ? lo : hi) = 0.5 * (lo + hi);
    w.cuts.push_back(0.5 * (lo + hi));
  }
  std::sort(w.cuts.begin(), w.cuts.end());
  double merged = 0;
  w.cuts.erase(std::unique(w.cuts.begin(), w.cuts.end(), [&](double a, double b) {
    if (b - a >= 1e-2 * (w.s1 - w.s0))
      return false;
    const double apart = w.c3->Value(a).Distance(w.c3->Value(b));
    if (b - a >= 1e-6 * (w.s1 - w.s0) && apart >= 5e-7)
      return false;
    merged = std::max(merged, apart);
    return true;
  }), w.cuts.end());
  BRep_Builder bld;
  for (size_t i = 0; i < w.cuts.size(); ++i)
  {
    TopoDS_Vertex v;
    bld.MakeVertex(v, w.c3->Value(w.cuts[i]), 1e-7 + merged);
    w.ends.push_back(i + 1 == w.cuts.size() ? w.ends.front() : v);
  }
  for (size_t i = 0; i + 1 < w.cuts.size(); ++i)
  {
    TopoDS_Edge e;
    bld.MakeEdge(e, w.c3, 1e-7);
    bld.Range(e, w.cuts[i], w.cuts[i + 1]);
    bld.Add(e, w.ends[i].Oriented(TopAbs_FORWARD));
    bld.Add(e, w.ends[i + 1].Oriented(TopAbs_REVERSED));
    w.parts.push_back(e);
  }
  return true;
}

// A line of `s`'s parameters (`uv` at its own) from a to b as a curve in space, within 1e-8 (null: none).
occ::handle<Geom_Curve> line_on(const occ::handle<Geom_Surface>& s, const std::function<gp_Pnt2d(double)>& uv, double a, double b)
{
  auto on = [&](double t) { const gp_Pnt2d q = uv(t); return s->Value(q.X(), q.Y()); };
  std::vector<double> at;
  for (int i = 0; i <= 16; ++i)
    at.push_back(a + (b - a) * i / 16);
  for (int round = 0; round < 12; ++round)
  {
    const int                          n  = (int)at.size();
    occ::handle<TColgp_HArray1OfPnt>   h3 = new TColgp_HArray1OfPnt(1, n);
    occ::handle<TColStd_HArray1OfReal> hs = new TColStd_HArray1OfReal(1, n);
    for (int i = 0; i < n; ++i)
      h3->SetValue(i + 1, on(at[(size_t)i])), hs->SetValue(i + 1, at[(size_t)i]);
    GeomAPI_Interpolate ip(h3, hs, false, 1e-15);
    ip.Perform();
    if (!ip.IsDone())
      return nullptr;
    std::vector<double> next = {at.front()};
    for (size_t i = 0; i + 1 < at.size(); ++i)
    {
      const double m = 0.5 * (at[i] + at[i + 1]);
      if (ip.Curve()->Value(m).Distance(on(m)) > (round < 8 ? 5e-8 : 9e-8))
        next.push_back(m);
      next.push_back(at[i + 1]);
    }
    if (next.size() == at.size())
      return occ::handle<Geom_Curve>(ip.Curve());
    if (next.size() > 2000)
      return nullptr;
    at = std::move(next);
  }
  return nullptr;
}

// The same line in `s`'s parameters, within 5e-8 of itself in space.
occ::handle<Geom2d_Curve> line_in(const occ::handle<Geom_Surface>& s, const std::function<gp_Pnt2d(double)>& uv, double a, double b)
{
  std::vector<double> at;
  for (int i = 0; i <= 16; ++i)
    at.push_back(a + (b - a) * i / 16);
  for (int round = 0; round < 12; ++round)
  {
    const int                            n  = (int)at.size();
    occ::handle<TColgp_HArray1OfPnt2d>   h2 = new TColgp_HArray1OfPnt2d(1, n);
    occ::handle<TColStd_HArray1OfReal>   hs = new TColStd_HArray1OfReal(1, n);
    for (int i = 0; i < n; ++i)
      h2->SetValue(i + 1, uv(at[(size_t)i])), hs->SetValue(i + 1, at[(size_t)i]);
    Geom2dAPI_Interpolate ip(h2, hs, false, 1e-15);
    ip.Perform();
    if (!ip.IsDone())
      return nullptr;
    std::vector<double> next = {at.front()};
    for (size_t i = 0; i + 1 < at.size(); ++i)
    {
      const double   m = 0.5 * (at[i] + at[i + 1]);
      const gp_Pnt2d p = ip.Curve()->Value(m), q = uv(m);
      if (s->Value(p.X(), p.Y()).Distance(s->Value(q.X(), q.Y())) > 5e-8)
        next.push_back(m);
      next.push_back(at[i + 1]);
    }
    if (next.size() == at.size())
      return occ::handle<Geom2d_Curve>(ip.Curve());
    if (next.size() > 2000)
      return nullptr;
    at = std::move(next);
  }
  return nullptr;
}

// The two halves of a face closed one way, each end at a weld or run on: `rim[0]`, `rim[1]` the welds at its low and
// high ends (null: none) and which side of theirs it is. The halves share their side lines.
bool halves_of(const Kept& K, const Weld* rim[2], const int side[2], std::vector<Sheet>& out, std::string& why)
{
  const int    c = K.closed[0] ? 0 : 1, o = 1 - c; // (the closed way, the other)
  const double lo = K.own[2 * c], hi = K.own[2 * c + 1], mid = K.middle(), on[3] = {lo, mid, hi};
  BRep_Builder bld;
  auto         uv = [&](double along, double across) { return c == 0 ? gp_Pnt2d(along, across) : gp_Pnt2d(across, along); };
  // Each end's vertices on the side lines (lo, mid) and its edges from one to the next, in order along `c`.
  struct Bit
  {
    TopoDS_Edge e;
    bool        forward;
  };
  TopoDS_Vertex    at[2][2];
  double           h[2][3];
  std::vector<Bit> bits[2][2];
  for (int r = 0; r < 2; ++r)
  {
    if (rim[r] == nullptr)
    {
      const double v = K.box[2 * o + r];
      h[r][0] = h[r][1] = h[r][2] = v;
      const occ::handle<Geom_Curve> iso = line_on(K.off, [&](double x) { return uv(x, v); }, lo, hi);
      if (iso.IsNull())
        return why = "an offset's end line not fitted", false;
      for (int i = 0; i < 2; ++i)
        bld.MakeVertex(at[r][i], iso->Value(on[i]), 1e-7);
      for (int i = 0; i < 2; ++i)
      {
        TopoDS_Edge e;
        bld.MakeEdge(e, iso, 1e-7);
        bld.Range(e, on[i], on[i + 1]);
        bld.Add(e, at[r][i].Oriented(TopAbs_FORWARD));
        bld.Add(e, at[r][1 - i].Oriented(TopAbs_REVERSED));
        bits[r][i].push_back({e, true});
      }
      continue;
    }
    const Weld&               w  = *rim[r];
    const occ::handle<Geom2d_Curve>& pc = w.pc[side[r]];
    const bool                up = pc->Value(w.s0).Coord(c + 1) < pc->Value(w.s1).Coord(c + 1);
    h[r][0] = pc->Value(up ? w.s0 : w.s1).Coord(o + 1), h[r][2] = pc->Value(up ? w.s1 : w.s0).Coord(o + 1);
    at[r][0] = w.ends.front();
    for (size_t i = 0; i < w.cuts.size(); ++i)
      if (const gp_Pnt2d q = pc->Value(w.cuts[i]); std::abs(q.Coord(c + 1) - mid) < 1e-5 * (hi - lo))
        at[r][1] = w.ends[i], h[r][1] = q.Coord(o + 1);
    if (at[r][1].IsNull())
      return why = "a smooth edge misses its face's side line", false;
    const int n = (int)w.parts.size();
    for (int j = 0; j < n; ++j)
    {
      const int    i = up ? j : n - 1 - j;
      const double m = pc->Value(0.5 * (w.cuts[(size_t)i] + w.cuts[(size_t)i + 1])).Coord(c + 1);
      bits[r][m < mid ? 0 : 1].push_back({w.parts[(size_t)i], up});
    }
  }
  TopoDS_Edge lines[2];
  for (int i = 0; i < 2; ++i)
  {
    const occ::handle<Geom_Curve> iso = line_on(K.off, [&](double x) { return uv(on[i], x); }, h[0][i], h[1][i]);
    if (iso.IsNull())
      return why = "an offset's side line not fitted", false;
    bld.MakeEdge(lines[i], iso, 1e-7);
    bld.Range(lines[i], h[0][i], h[1][i]);
    bld.Add(lines[i], at[0][i].Oriented(TopAbs_FORWARD));
    bld.Add(lines[i], at[1][i].Oriented(TopAbs_REVERSED));
  }
  for (int half = 0; half < 2; ++half)
  {
    TopoDS_Face f;
    // (The second half on a copy of the surface: the seam's line has one place on each then.)
    const occ::handle<Geom_Surface> own = half == 0 ? K.off : occ::down_cast<Geom_Surface>(K.off->Copy());
    bld.MakeFace(f, own, 1e-7);
    TopoDS_Wire wire;
    bld.MakeWire(wire);
    auto side_line = [&](int i, double where, bool forward) {
      bld.UpdateEdge(lines[i], new Geom2d_Line(uv(where, 0), c == 0 ? gp_Dir2d(0, 1) : gp_Dir2d(1, 0)), own, TopLoc_Location(), 1e-7);
      bld.Add(wire, lines[i].Oriented(forward ? TopAbs_FORWARD : TopAbs_REVERSED));
    };
    for (int r = 0; r < 2; ++r)
      for (const Bit& b : bits[r][half])
        bld.UpdateEdge(b.e, rim[r] != nullptr ? rim[r]->pc[side[r]] : occ::handle<Geom2d_Curve>(new Geom2d_Line(uv(0, h[r][0]), c == 0 ? gp_Dir2d(1, 0) : gp_Dir2d(0, 1))), own, TopLoc_Location(), 1e-7);
    // (Round the half in its parameters, counter-clockwise where `c` is U, clockwise else.)
    for (const Bit& b : bits[0][half])
      bld.Add(wire, b.e.Oriented(b.forward ? TopAbs_FORWARD : TopAbs_REVERSED));
    side_line(half == 0 ? 1 : 0, on[half + 1], true);
    for (const Bit& b : bits[1][half])
      bld.Add(wire, b.e.Oriented(b.forward ? TopAbs_REVERSED : TopAbs_FORWARD));
    side_line(half, on[half], false);
    wire.Closed(true);
    bld.Add(f, c == 0 ? wire : wire.Reversed());
    out.push_back({f, K.face, K.face.Orientation() == TopAbs_REVERSED ? -1 : 1, false, K.off});
  }
  return true;
}

// How much of a length on the face its offset keeps at (u, v), the way it keeps least (0 at a fold, below past it), and
// whether that way is U's (0) or V's (1).
double kept_length(const Kept& K, double u, double v, int* way = nullptr)
{
  GeomLProp_SLProps p(K.base, u, v, 2, 1e-12);
  if (!p.IsCurvatureDefined())
    return 1;
  const double a = 1 - p.MaxCurvature() * K.d, b = 1 - p.MinCurvature() * K.d;
  if (way != nullptr)
  {
    *way = 0;
    if (!p.IsUmbilic())
    {
      gp_Dir hi, lo;
      p.CurvatureDirections(hi, lo);
      const gp_Dir& w = a < b ? hi : lo;
      *way = std::abs(gp_Vec(w).Dot(p.D1U().Normalized())) >= std::abs(gp_Vec(w).Dot(p.D1V().Normalized())) ? 0 : 1;
    }
  }
  return std::min(a, b);
}

// The part of a face, `across` one of its ways, whose offset doesn't fold: from lo to hi at each of `along`; `fold`,
// where an end is a fold's edge, `last` where nothing regular follows past it to the face's own side.
struct Strip
{
  std::vector<double> lo, hi;
  bool                fold[2] = {false, false}, last[2] = {false, false};
};

// A fold over a part of a face alone: its two sides (across), from where it begins along the face to where it ends.
struct Island
{
  occ::handle<Geom2d_Curve> side[2]; // (from 0 to 1, both from its first end to its last)
  double                    w0, w1;
  double                    x0 = 1e300, x1 = -1e300; // (as far across as it, or the sheet's crossing itself round it, goes)
};

struct Folds
{
  bool                any = false;
  std::vector<Island> islands;
  int                 across = 0;
  std::vector<double> along;
  std::vector<Strip>  strips;
};

constexpr double REGULAR = 1e-3;
// (Where a sheet that folds ends: live's end 0.9 um of the offset's own length short of the fold, and the straight one
// leaves there; never nearer than a hundredth of the length kept, as at the fold itself the parameters are no measure.)
constexpr double ENDS  = 1e-2;
constexpr double SHORT = 0.9e-6;

// Where a sheet crosses itself round an island: at each way along between the crossing's own ends two places across it at
// one point. Their middle, their distance (its square, which falls evenly to an end) and how far apart along are smooth.
struct Crossing
{
  struct At
  {
    double w, m, h2, k;
  };
  occ::handle<Geom_Surface> s;
  int                       c = 0;
  double                    w0 = 0, w1 = 0;
  std::vector<At>           table;

  gp_Pnt2d uv(const At& x, int side) const
  {
    const double h = (side == 0 ? -1 : 1) * std::sqrt(std::max(0.0, x.h2)), y = x.m + h, w = x.w + h * x.k;
    return c == 0 ? gp_Pnt2d(y, w) : gp_Pnt2d(w, y);
  }
  // `x` onto the crossing at its own way along, or (`by_h`) at its own distance.
  bool solve(At& x, bool by_h) const
  {
    for (int i = 0; i < 30; ++i)
    {
      const double h = std::sqrt(x.h2);
      if (!(h > 0))
        return false;
      gp_Pnt p[2];
      gp_Vec dx[2], dw[2];
      for (int j = 0; j < 2; ++j)
      {
        const gp_Pnt2d q = uv(x, j);
        c == 0 ? s->D1(q.X(), q.Y(), p[j], dx[j], dw[j]) : s->D1(q.X(), q.Y(), p[j], dw[j], dx[j]);
      }
      const gp_Vec D = gp_Vec(p[0], p[1]) / (2 * h);
      const gp_Vec dm = (dx[1] - dx[0]) / (2 * h), dk = (dw[0] + dw[1]) / 2;
      const gp_Vec last = by_h ? (dw[1] - dw[0]) / (2 * h) : ((dx[0] + dx[1] + dk * 2 * x.k) / (2 * h) - D / h) / (2 * h);
      const gp_Mat J(dm.X(), last.X(), dk.X(), dm.Y(), last.Y(), dk.Y(), dm.Z(), last.Z(), dk.Z());
      const double size = dm.Magnitude() * last.Magnitude() * dk.Magnitude();
      if (!(std::abs(J.Determinant()) > 1e-9 * size))
        return false;
      gp_XYZ d = J.Inverted() * D.XYZ();
      double cut = 1;
      if (!by_h && d.Y() > 0.5 * x.h2)
        cut = 0.5 * x.h2 / d.Y();
      x.m -= cut * d.X(), x.k -= cut * d.Z(), (by_h ? x.w : x.h2) -= cut * d.Y();
      if (p[0].Distance(p[1]) < 1e-11 && cut == 1 && D.Magnitude() * 2 * h < 1e-11)
        return true;
    }
    return false;
  }
  At guess(double w) const
  {
    size_t i = 1;
    while (i + 1 < table.size() && table[i].w < w)
      ++i;
    const At &a = table[i - 1], &b = table[i];
    const double t = (w - a.w) / (b.w - a.w);
    return {w, a.m + (b.m - a.m) * t, std::max(1e-6 * std::max(a.h2, b.h2), a.h2 + (b.h2 - a.h2) * t), a.k + (b.k - a.k) * t};
  }
  // From 0 at one end to 1 at the other.
  gp_Pnt2d at(double q, int side) const
  {
    if (q <= 0 || q >= 1)
      return uv(q <= 0 ? table.front() : table.back(), side);
    At x = guess(w0 + (w1 - w0) * 0.5 * (1 - std::cos(M_PI * q)));
    solve(x, false);
    return uv(x, side);
  }
};

// (From its widest, where a fold's two sides are 1 to sqrt 3 of the crossing's from the middle.)
bool crossing_of(const Kept& K, int c, const Island& is, Crossing& X)
{
  X.s = K.off, X.c = c;
  const gp_Pnt2d a = is.side[0]->Value(0.5), b = is.side[1]->Value(0.5);
  const double   lo = a.Coord(c + 1), hi = b.Coord(c + 1), w = 0.5 * (a.Coord(2 - c) + b.Coord(2 - c));
  Crossing::At   mid{w, 0.5 * (lo + hi), 0.75 * (hi - lo) * (hi - lo), 0};
  if (!X.solve(mid, false))
    return false;
  std::vector<Crossing::At> half[2];
  for (int e = 0; e < 2; ++e)
  {
    std::vector<Crossing::At>& t = half[e];
    t = {mid};
    const double step = ((e == 0 ? is.w0 : is.w1) - w) / 48;
    for (int i = 1; i < 60; ++i)
    {
      const Crossing::At &p = t.back(), &q = t[t.size() > 1 ? t.size() - 2 : 0];
      const double        f = t.size() > 1 ? step / (p.w - q.w) : 0;
      Crossing::At        x{p.w + step, p.m + (p.m - q.m) * f, p.h2 + (p.h2 - q.h2) * f, p.k + (p.k - q.k) * f};
      if (x.h2 < 0.02 * mid.h2)
        break;
      const double was = x.h2;
      if (!X.solve(x, false) || std::abs(x.h2 - was) > 0.5 * was + 0.05 * mid.h2)
        break;
      t.push_back(x);
    }
    // (Its end: where the two places come together.)
    for (const double part : {0.3, 0.1, 0.03, 0.01, 1e-3, 1e-4, 1e-6})
    {
      const Crossing::At &p = t.back(), &q = t[t.size() > 1 ? t.size() - 2 : 0];
      const double        h2 = part * mid.h2, f = t.size() > 1 && p.h2 != q.h2 ? (h2 - p.h2) / (p.h2 - q.h2) : 0;
      if (h2 >= p.h2)
        continue;
      Crossing::At x{p.w + (p.w - q.w) * f, p.m + (p.m - q.m) * f, h2, p.k + (p.k - q.k) * f};
      if (!X.solve(x, true))
        return false;
      t.push_back(x);
    }
    if (t.size() < 6 || t.back().h2 > 1e-5 * mid.h2)
      return false;
    const Crossing::At &p = t.back(), &q = t[t.size() - 2];
    const double        f = p.h2 / (q.h2 - p.h2);
    t.push_back({p.w + (p.w - q.w) * f, p.m + (p.m - q.m) * f, 0, p.k + (p.k - q.k) * f});
  }
  X.table.assign(half[0].rbegin(), half[0].rend());
  X.table.insert(X.table.end(), half[1].begin() + 1, half[1].end());
  if (X.table.front().w > X.table.back().w)
    return false;
  for (size_t i = 0; i + 1 < X.table.size(); ++i)
    if (X.table[i].w >= X.table[i + 1].w)
      return false;
  X.w0 = X.table.front().w, X.w1 = X.table.back().w;
  return true;
}

bool before_fold(const Kept& K, double u, double v)
{
  int          c    = 0;
  const double kept = kept_length(K, u, v, &c);
  if (kept < ENDS)
    return false;
  if (kept > 0.5)
    return true;
  // (What is kept falls evenly towards the fold: half of it times the way left is the offset's length left.)
  const double h  = 1e-4 * (K.own[2 * c + 1] - K.own[2 * c]);
  const double k0 = c == 0 ? kept_length(K, u - h, v) : kept_length(K, u, v - h), k1 = c == 0 ? kept_length(K, u + h, v) : kept_length(K, u, v + h);
  gp_Pnt       p;
  gp_Vec       du, dv;
  K.base->D1(u, v, p, du, dv);
  const double falls = std::abs(k1 - k0) / (2 * h * (c == 0 ? du : dv).Magnitude());
  return kept * kept >= 2 * SHORT * falls;
}

// The folds of a face that folds over part of its way.
bool islands_of(const Kept& K, Folds& F, std::string& why)
{
  const int     c = F.across, o = 1 - c;
  const double  c0 = K.own[2 * c], c1 = K.own[2 * c + 1];
  auto          regular = [&](double w, double x) { return c == 0 ? before_fold(K, x, w) : before_fold(K, w, x); };
  constexpr int M = 96, ROWS = 192;
  struct Gap
  {
    double w, lo, hi;
  };
  // The folded stretches of a line across the face, within x0..x1.
  auto gaps_at = [&](double w, double x0, double x1) {
    std::vector<Gap> g;
    auto             edge = [&](double in, double out) {
      for (int k = 0; k < 50; ++k)
        (regular(w, 0.5 * (in + out)) ? in : out) = 0.5 * (in + out);
      return in;
    };
    bool   was  = true;
    double prev = x0;
    for (int j = 0; j <= M; ++j)
    {
      const double x  = x0 + (x1 - x0) * j / M;
      const bool   is = regular(w, x);
      if (!is && was)
        g.push_back({w, j == 0 ? x0 : edge(prev, x), x1});
      else if (is && !was)
        g.back().hi = edge(x, prev);
      was = is, prev = x;
    }
    return g;
  };
  std::vector<std::vector<Gap>> found, done;
  const double                  b0 = K.box[2 * o], b1 = K.box[2 * o + 1], step = (b1 - b0) / ROWS;
  for (int i = 0; i <= ROWS; ++i)
  {
    const double                  w = b0 + step * i;
    std::vector<std::vector<Gap>> next;
    if (work_steps(10))
      return why = SPENT, false;
    for (const Gap& g : gaps_at(w, c0, c1))
    {
      int of = -1;
      for (size_t k = 0; k < found.size(); ++k)
        if (!found[k].empty() && g.lo < found[k].back().hi && g.hi > found[k].back().lo)
          of = (int)k;
      if (of < 0)
        next.push_back({g});
      else
        next.push_back(found[(size_t)of]), next.back().push_back(g), found[(size_t)of].clear();
    }
    for (std::vector<Gap>& f : found)
      if (!f.empty())
        done.push_back(std::move(f));
    found = std::move(next);
  }
  for (std::vector<Gap>& f : found)
    done.push_back(std::move(f));
  for (std::vector<Gap>& f : done)
  {
    if (f.back().w < K.own[2 * o] || f.front().w > K.own[2 * o + 1])
      continue; // (past the face)
    if (f.front().w <= b0 + 0.5 * step || f.back().w >= b1 - 0.5 * step)
      return why = "a face's offset folds over part of its way, to its end", false;
    // (A fold about as short as the rows are apart gets rows of its own.)
    double apart = step;
    for (int k = 0; k < 3 && f.size() < 8; ++k)
    {
      constexpr int    ROW = 16;
      const double     w0 = f.front().w - apart, w1 = f.back().w + apart;
      const Gap        near_to = *std::max_element(f.begin(), f.end(), [](const Gap& a, const Gap& b) { return a.hi - a.lo < b.hi - b.lo; });
      const double     wide = near_to.hi - near_to.lo;
      std::vector<Gap> finer;
      if (work_steps(10))
        return why = SPENT, false;
      for (int i = 1; i < ROW; ++i)
      {
        const double w = w0 + (w1 - w0) * i / ROW;
        const auto   g = gaps_at(w, std::max(c0, near_to.lo - wide), std::min(c1, near_to.hi + wide));
        if (!g.empty())
          finer.push_back({w, g.front().lo, g.back().hi});
      }
      if (finer.size() < f.size())
        break;
      f = std::move(finer), apart = (w1 - w0) / ROW;
    }
    if (f.size() < 3)
      return why = "a fold too short to follow", false;
    // (Its ends: its width falls as the square root of the way left.)
    double tip[2], mid[2];
    for (int e = 0; e < 2; ++e)
    {
      Gap    in  = e == 0 ? f.front() : f.back();
      double out = in.w + (e == 0 ? -apart : apart);
      Gap    before = in;
      for (int k = 0; k < 40 && in.hi - in.lo > 1e-3 * (c1 - c0); ++k)
      {
        const double wide = in.hi - in.lo, w = 0.5 * (in.w + out);
        const auto   g    = gaps_at(w, in.lo - 0.05 * wide, in.hi + 0.05 * wide);
        if (g.empty())
          out = w;
        else
          before = in, in = {w, g.front().lo, g.back().hi};
      }
      const double a = std::pow(before.hi - before.lo, 2), b = std::pow(in.hi - in.lo, 2);
      tip[e] = a > b * (1 + 1e-6) ? in.w + (in.w - before.w) * b / (a - b) : in.w;
      if ((tip[e] - out) * (e == 0 ? 1 : -1) < 0)
        tip[e] = out;
      mid[e] = 0.5 * (in.lo + in.hi);
    }
    if (std::getenv("NOSHAPE_SHELL_DEBUG"))
      std::fprintf(stderr, "sheets:   island along %.5f..%.5f across %.5f, %.5f, widest %.5f..%.5f\n", tip[0], tip[1], mid[0], mid[1], f[f.size() / 2].lo, f[f.size() / 2].hi);
    constexpr int                      N = 48;
    occ::handle<TColgp_HArray1OfPnt2d> h[2] = {new TColgp_HArray1OfPnt2d(1, N + 1), new TColgp_HArray1OfPnt2d(1, N + 1)};
    occ::handle<TColStd_HArray1OfReal> hs = new TColStd_HArray1OfReal(1, N + 1);
    auto                               uv = [&](double w, double x) { return c == 0 ? gp_Pnt2d(x, w) : gp_Pnt2d(w, x); };
    for (int i = 0; i <= N; ++i)
    {
      const double q = (double)i / N, w = tip[0] + (tip[1] - tip[0]) * 0.5 * (1 - std::cos(M_PI * q));
      double       x[2] = {mid[i == 0 ? 0 : 1], mid[i == 0 ? 0 : 1]};
      if (i > 0 && i < N)
      {
        const size_t k = std::min(f.size() - 1, (size_t)(std::lower_bound(f.begin(), f.end(), w, [](const Gap& g, double y) { return g.w < y; }) - f.begin()));
        const Gap &  A = f[k == 0 ? 0 : k - 1], &B = f[k];
        const double lo = std::min(A.lo, B.lo), hi = std::max(A.hi, B.hi), pad = 0.05 * (hi - lo);
        const auto   g  = gaps_at(w, std::max(c0, lo - pad), std::min(c1, hi + pad));
        if (g.empty())
          return why = "a fold's sides not followed", false;
        x[0] = g.front().lo, x[1] = g.back().hi;
      }
      hs->SetValue(i + 1, q);
      for (int j = 0; j < 2; ++j)
        h[j]->SetValue(i + 1, uv(w, x[j]));
    }
    Island is;
    is.w0 = tip[0], is.w1 = tip[1];
    for (int j = 0; j < 2; ++j)
    {
      Geom2dAPI_Interpolate ip(h[j], hs, false, 1e-15);
      ip.Perform();
      if (!ip.IsDone())
        return why = "a fold's side not fitted", false;
      is.side[j] = ip.Curve();
    }
    Crossing   X;
    const bool crosses = crossing_of(K, c, is, X);
    for (int i = 0; i <= 64; ++i)
      for (int j = 0; j < 2; ++j)
      {
        const double x = (crosses ? X.at(i / 64.0, j) : is.side[j]->Value(i / 64.0)).Coord(c + 1);
        is.x0 = std::min(is.x0, x), is.x1 = std::max(is.x1, x);
      }
    F.islands.push_back(is);
  }
  if (F.islands.empty())
    F.any = false;
  F.strips.assign(1, Strip());
  F.along.clear();
  for (int i = 0; i <= 32; ++i)
    F.along.push_back(b0 + (b1 - b0) * i / 32), F.strips[0].lo.push_back(c0), F.strips[0].hi.push_back(c1);
  return true;
}

// Where the offset keeps least of a length between evenly spaced places `x` across it (`kept` there), one that may fold
// between two of them.
std::vector<double> least_kept(const std::vector<double>& x, const std::vector<double>& kept, const std::function<double(double)>& at)
{
  std::vector<double> out;
  for (size_t i = 0; i < x.size(); ++i)
  {
    if (kept[i] >= 0.75 || (i > 0 && kept[i - 1] < kept[i]) || (i + 1 < x.size() && kept[i + 1] <= kept[i]))
      continue;
    double           lo = x[i > 0 ? i - 1 : i], hi = x[i + 1 < x.size() ? i + 1 : i];
    constexpr double G = 0.6180339887498949;
    double           m = hi - G * (hi - lo), n = lo + G * (hi - lo), fm = at(m), fn = at(n);
    for (int k = 0; k < 16 && std::min(fm, fn) >= REGULAR; ++k)
      if (fm < fn)
        hi = n, n = m, fn = fm, m = hi - G * (hi - lo), fm = at(m);
      else
        lo = m, m = n, fm = fn, n = lo + G * (hi - lo), fn = at(n);
    out.push_back(fm < fn ? m : n);
  }
  return out;
}

bool folds_of(const Kept& K, Folds& F, std::string& why)
{
  if (K.tipped)
    return true;
  int                 votes[2] = {0, 0};
  constexpr int       N        = 24;
  std::vector<double> to[2], kept((N + 1) * (N + 1)), line(N + 1);
  for (int c = 0; c < 2; ++c)
    for (int i = 0; i <= N; ++i)
      to[c].push_back(K.own[2 * c] + (K.own[2 * c + 1] - K.own[2 * c]) * i / N);
  for (int i = 0; i <= N; ++i)
    for (int j = 0; j <= N; ++j)
    {
      int w;
      if ((kept[i * (N + 1) + j] = kept_length(K, to[0][i], to[1][j], &w)) < REGULAR)
        ++votes[w];
    }
  // (A fold narrower than the grid.)
  for (int c = 0; c < 2 && votes[0] + votes[1] == 0; ++c)
    for (int i = 0; i <= N; ++i)
    {
      for (int j = 0; j <= N; ++j)
        line[j] = c == 0 ? kept[j * (N + 1) + i] : kept[i * (N + 1) + j];
      const auto at = [&](double x, int* w = nullptr) { return c == 0 ? kept_length(K, x, to[1][i], w) : kept_length(K, to[0][i], x, w); };
      for (const double x : least_kept(to[c], line, [&](double y) { return at(y); }))
        if (int w; at(x, &w) < REGULAR)
          ++votes[w];
    }
  F.any = votes[0] + votes[1] > 0;
  if (!F.any)
    return true;
  F.across            = votes[0] >= votes[1] ? 0 : 1;
  const int    c = F.across, o = 1 - c;
  const double c0 = K.own[2 * c], c1 = K.own[2 * c + 1];
  auto         regular = [&](double w, double x) { return c == 0 ? before_fold(K, x, w) : before_fold(K, w, x); };
  int          count = -1;
  bool         partly = false;
  for (int i = 0; i <= 32; ++i)
  {
    const double w = K.box[2 * o] + (K.box[2 * o + 1] - K.box[2 * o]) * i / 32;
    struct Span
    {
      double lo, hi;
      bool   f0, f1;
    };
    std::vector<Span> spans;
    auto              edge = [&](double in, double out) {
      for (int k = 0; k < 60; ++k)
        (regular(w, 0.5 * (in + out)) ? in : out) = 0.5 * (in + out);
      return in;
    };
    constexpr int       M    = 48;
    bool                was  = false;
    double              prev = c0;
    std::vector<double> places, there;
    const auto          at = [&](double x) { return c == 0 ? kept_length(K, x, w) : kept_length(K, w, x); };
    for (int j = 0; j <= M; ++j)
      places.push_back(c0 + (c1 - c0) * j / M), there.push_back(at(places.back()));
    const std::vector<double> least = least_kept(places, there, at);
    places.insert(places.end(), least.begin(), least.end());
    std::sort(places.begin(), places.end());
    for (const double x : places)
    {
      const bool is = regular(w, x);
      if (is && !was)
        spans.push_back({x == c0 ? c0 : edge(x, prev), c1, x != c0, false});
      else if (!is && was)
        spans.back().hi = edge(prev, x), spans.back().f1 = true;
      was = is, prev = x;
    }
    // (A sliver by the face's side: none.)
    spans.erase(std::remove_if(spans.begin(), spans.end(), [&](const Span& q) { return q.hi - q.lo < 1e-4 * (c1 - c0); }), spans.end());
    const bool own = w >= K.own[2 * o] - 1e-12 && w <= K.own[2 * o + 1] + 1e-12;
    if (std::getenv("NOSHAPE_SHELL_DEBUG"))
    {
      std::fprintf(stderr, "sheets: row %c %.4f own %d of %.4f..%.4f closed %d:", o == 0 ? 'u' : 'v', w, (int)own, c0, c1, (int)K.closed[c]);
      for (const Span& q : spans)
        std::fprintf(stderr, " %.4f..%.4f", q.lo, q.hi);
      std::fprintf(stderr, "\n");
    }
    if (count < 0 || (int)spans.size() == count)
    {
      count = (int)spans.size();
      F.strips.resize(spans.size());
      F.along.push_back(w);
      for (size_t k = 0; k < spans.size(); ++k)
      {
        Strip& q = F.strips[k];
        q.lo.push_back(spans[k].lo), q.hi.push_back(spans[k].hi);
        q.fold[0] = q.fold[0] || spans[k].f0, q.fold[1] = q.fold[1] || spans[k].f1;
        q.last[0] = k == 0, q.last[1] = k + 1 == spans.size();
      }
    }
    else if (own)
      partly = true;
  }
  return !partly || islands_of(K, F, why);
}

// A closed curve run from `at` on instead, open there (null: not one that can).
occ::handle<Geom_BSplineCurve> opened_at(const occ::handle<Geom_Curve>& curve, double at)
{
  occ::handle<Geom_Curve> c = curve;
  while (c->IsKind(STANDARD_TYPE(Geom_TrimmedCurve)))
    c = occ::down_cast<Geom_TrimmedCurve>(c)->BasisCurve();
  auto b = occ::down_cast<Geom_BSplineCurve>(c);
  if (b.IsNull() || !b->IsClosed())
    return nullptr;
  b = occ::down_cast<Geom_BSplineCurve>(b->Copy());
  if (!b->IsPeriodic())
    b->SetPeriodic();
  b->InsertKnot(at, 1, 1e-9);
  int i, j;
  b->LocateU(at, 1e-9, i, j);
  b->SetOrigin(i);
  b->SetNotPeriodic();
  return b;
}

// The breaks of one way (its inner knots of full multiplicity: a closed face's old side line) made C2, else C1, where
// that moves nothing by 0.1 um.
void smooth_knots(const occ::handle<Geom_BSplineSurface>& s, int way)
{
  const int p = way == 0 ? s->UDegree() : s->VDegree();
  for (int k = (way == 0 ? s->NbUKnots() : s->NbVKnots()) - 1; k > 1; --k)
  {
    auto many = [&] { return way == 0 ? s->UMultiplicity(k) : s->VMultiplicity(k); };
    if (many() < p)
      continue;
    for (const double tol : {1e-9, 1e-8, 1e-7, 1e-6, 1e-5})
    {
      for (int m = std::max(1, p - 2); m < p && many() >= p; ++m)
        way == 0 ? s->RemoveUKnot(k, m, tol) : s->RemoveVKnot(k, m, tol);
      if (many() < p)
      {
        if (std::getenv("NOSHAPE_SHELL_DEBUG"))
          std::fprintf(stderr, "sheets:   side line's knot to %d of %d within %.0e\n", many(), p, tol);
        break;
      }
    }
  }
}

bool open_at(Kept& K, int c, double at, std::string& why);

// A closed face whose offset folds along it, opened in the middle of its widest fold; one that folds over a part of its way
// alone, where it is furthest from any (`parts`; left closed without).
// (`clear`: how far a place across it is from what others joined to it need, if asked.)
bool open_at_fold(Kept& K, std::string& why, bool parts = false, const std::function<double(double)>& clear = {})
{
  Folds F;
  if (!folds_of(K, F, why))
    return false;
  if (!F.any || F.strips.empty() || parts != !F.islands.empty())
    return true;
  const int c = F.across;
  if (!K.closed[c])
    return why = "a closed face folds round its way", false;
  const double period = K.own[2 * c + 1] - K.own[2 * c];
  double       lo = 0, hi = 0;
  for (size_t j = 0; j < F.strips.size(); ++j)
  {
    const Strip &a = F.strips[j], &b = F.strips[(j + 1) % F.strips.size()];
    if (!a.fold[1] || !b.fold[0])
      continue;
    const double x0 = *std::max_element(a.hi.begin(), a.hi.end()), x1 = *std::min_element(b.lo.begin(), b.lo.end()) + (j + 1 == F.strips.size() ? period : 0);
    if (x1 - x0 > hi - lo)
      lo = x0, hi = x1;
  }
  if (!F.islands.empty())
  {
    // (Round the way as marks taken: the longest stretch without.)
    std::vector<std::pair<double, double>> taken;
    for (const Island& is : F.islands)
    {
      taken.emplace_back(is.x0, is.x1);
    }
    std::sort(taken.begin(), taken.end());
    double end = taken.front().second;
    for (size_t j = 1; j <= taken.size(); ++j)
    {
      const double to = j < taken.size() ? taken[j].first : taken.front().first + period;
      if (to - end > hi - lo)
        lo = end, hi = to;
      if (j < taken.size())
        end = std::max(end, taken[j].second);
    }
  }
  if (hi - lo < 1e-6 * period)
    return why = "a closed face's fold not along it", false;
  double at = 0.5 * (lo + hi);
  if (clear)
  {
    // (The middle where that will do.)
    double best = -1e300;
    for (int i = 0; i <= 16; ++i)
    {
      const double x = lo + (hi - lo) * (0.5 + (i % 2 == 0 ? 1 : -1) * 0.055 * ((i + 1) / 2)), y = std::min(clear(x), 0.05 * period);
      if (y > best + 1e-9 * period)
        best = y, at = x;
    }
    if (std::getenv("NOSHAPE_SHELL_DEBUG"))
      std::fprintf(stderr, "sheets:   opened in %.4f..%.4f at %.4f, %.4f clear\n", lo, hi, at, best);
  }
  return open_at(K, c, at, why);
}

// A face closed one way (`c`) opened at `at` there.
bool open_at(Kept& K, int c, double at, std::string& why)
{
  const bool   round  = c == 0 ? K.base->IsUPeriodic() : K.base->IsVPeriodic(); // (it runs on by itself)
  // (Its own turn: the face's edges can be drawn a hair past it, and a sheet as wide would be that hair.)
  const double period = !round ? K.own[2 * c + 1] - K.own[2 * c] : c == 0 ? K.base->UPeriod() : K.base->VPeriod();
  while (at >= K.own[2 * c + 1])
    at -= period;
  while (at < K.own[2 * c])
    at += period;
  // (On its own side line: nothing to move.)
  const bool there = std::min(at - K.own[2 * c], K.own[2 * c + 1] - at) < 1e-6 * period;
  if (there)
    at = K.own[2 * c];
  occ::handle<Geom_Surface> g;
  if (round || there)
    g = K.base;
  else if (auto b = occ::down_cast<Geom_BSplineSurface>(K.base); !b.IsNull())
  {
    b = occ::down_cast<Geom_BSplineSurface>(b->Copy());
    int i, j;
    if (c == 0)
      b->SetUPeriodic(), b->InsertUKnot(at, 1, 1e-9), b->LocateU(at, 1e-9, i, j), b->SetUOrigin(i), b->SetUNotPeriodic(), smooth_knots(b, 0);
    else
      b->SetVPeriodic(), b->InsertVKnot(at, 1, 1e-9), b->LocateV(at, 1e-9, i, j), b->SetVOrigin(i), b->SetVNotPeriodic(), smooth_knots(b, 1);
    g = b;
  }
  else if (auto w = occ::down_cast<Geom_SweptSurface>(K.base); !w.IsNull() && c == (w->IsKind(STANDARD_TYPE(Geom_SurfaceOfRevolution)) ? 1 : 0))
  {
    const occ::handle<Geom_BSplineCurve> b = opened_at(w->BasisCurve(), at);
    if (b.IsNull())
      return why = "a closed face can't be opened", false;
    g = occ::down_cast<Geom_Surface>(K.base->Copy());
    if (auto rev = occ::down_cast<Geom_SurfaceOfRevolution>(g); !rev.IsNull())
      rev->SetBasisCurve(b);
    else
      occ::down_cast<Geom_SurfaceOfLinearExtrusion>(g)->SetBasisCurve(b);
  }
  else
    return why = "a closed face can't be opened", false;
  double B[4];
  g->Bounds(B[0], B[1], B[2], B[3]);
  if (round)
    B[2 * c] = at, B[2 * c + 1] = at + period;
  if (std::abs(B[2 * c + 1] - B[2 * c] - period) > 1e-9 * period || std::abs(B[2 * c] - at) > 1e-9 * period)
    return why = "a closed face opened elsewhere", false;
  K.opened = c, K.from = at, K.period = period, K.first = K.own[2 * c], K.closed[c] = false;
  K.own[2 * c] = K.box[2 * c] = B[2 * c], K.own[2 * c + 1] = K.box[2 * c + 1] = B[2 * c + 1];
  BRepOffset_Status st;
  K.base = g, K.off = offset_of(g, K.d, st);
  return !K.off.IsNull() || (why = "a face's offset degenerate", false);
}

// A curve in a sheet's parameters to end it on, from a to b.
struct Cut2d
{
  std::function<gp_Pnt2d(double)> at;
  double                          a, b;
  double                          gap = 0; // how far off the other sheet's end it is
  // (Where both its sheets end on one edge: that, from `s0` to `s1`, and its curve on this one; run on past an end or not.)
  TopoDS_Edge                     one    = {};
  occ::handle<Geom2d_Curve>       on_one = {};
  double                          s0 = 0, s1 = 0;
  bool                            past[2] = {true, true};
  // (Its face goes on across it past that end: the sheet isn't ended there, the line only drawn as far as the other's goes.)
  bool                            open[2] = {false, false};
  double                          drawn[2] = {0, 0};
  // (Where this sheet comes back to itself on that edge: its curve on its way on, then on its way back.)
  occ::handle<Geom2d_Curve> twice[2];
  // (Ends the sheet on both sides of a strip: a point of each piece that stays.)
  std::vector<gp_Pnt2d> stay = {};
};

// Whether a face lies on both sides of its own edge's line `off` past the end of it (`way`: on from `end`).
bool goes_on_across(const Kept& K, const std::function<gp_Pnt2d(double)>& on, double end, double way, double off)
{
  const gp_Pnt2d           q = on(end), n = on(end + 1e-4 * way);
  gp_Pnt                   p;
  gp_Vec                   du, dv;
  BRepClass_FaceClassifier in;
  K.base->D1(q.X(), q.Y(), p, du, dv);
  const gp_Vec along = du * (n.X() - q.X()) + dv * (n.Y() - q.Y()), across = du.Crossed(dv).Crossed(along);
  const double uu = du.SquareMagnitude(), vv = dv.SquareMagnitude(), uw = du.Dot(dv), det = uu * vv - uw * uw;
  if (along.Magnitude() < 1e-30 || across.Magnitude() < 1e-30 || det < 1e-30)
    return false;
  for (const int side : {-1, 1})
  {
    const gp_Vec w = along * (off / along.Magnitude()) + across * (side * off / across.Magnitude());
    in.Perform(K.face, K.own_of(gp_Pnt2d(q.X() + (w.Dot(du) * vv - w.Dot(dv) * uw) / det, q.Y() + (w.Dot(dv) * uu - w.Dot(du) * uw) / det)), 1e-9);
    if (in.State() != TopAbs_IN)
      return false;
  }
  return true;
}

// `on` past `end`, turned aside as little as keeps it off its own face for `reach` (straight on through the face it cut a
// strip off it: a lug's underside, running smoothly into the ring's beside its slanting side).
std::function<gp_Pnt2d(double)> run_beside(const Kept& K, const std::function<gp_Pnt2d(double)>& on, double end, double way, double reach, double t)
{
  const gp_Pnt2d           q = on(end), n = on(end + way);
  gp_Pnt                   p;
  gp_Vec                   du, dv;
  BRepClass_FaceClassifier in;
  K.base->D1(q.X(), q.Y(), p, du, dv);
  const gp_Vec along = du * (n.X() - q.X()) + dv * (n.Y() - q.Y()), up = du.Crossed(dv);
  const double uu = du.SquareMagnitude(), vv = dv.SquareMagnitude(), uw = du.Dot(dv), det = uu * vv - uw * uw, pace = along.Magnitude();
  if (pace < 1e-30 || det < 1e-30)
    return on;
  auto line = [&](double turn) {
    const gp_Vec   w = along * std::cos(turn) + up.Normalized().Crossed(along) * std::sin(turn);
    const gp_Vec2d d((w.Dot(du) * vv - w.Dot(dv) * uw) / det, (w.Dot(dv) * uu - w.Dot(du) * uw) / det);
    return d;
  };
  auto inside = [&](const gp_Vec2d& d, double from, double to) {
    for (int i = 0; i <= 32; ++i)
    {
      in.Perform(K.face, K.own_of(q.Translated(d * ((from + (to - from) * i / 32) / pace))), 1e-9);
      if (in.State() == TopAbs_IN)
        return true;
    }
    return false;
  };
  if (!inside(line(0), 0.5 * t, 2 * t))
    return on;
  for (int i = 1; i <= 30; ++i)
    for (const int side : {-1, 1})
      if (const gp_Vec2d d = line(side * i * M_PI / 90); !inside(d, 1e-3 * t, reach))
        return [=](double s) { return (s - end) * way > 0 ? q.Translated(d * ((s - end) / way)) : on(s); };
  return on;
}

// Beside a flat opening a face runs into smoothly along an edge, its curve `on` from `s0` to `s1`, and goes on across that
// edge's line past an end: what lies past the line is the face's again from where its offset is back behind the opening's
// plane. That line, and a point of the sheet on either side of the two.
bool back_behind(const Kept& K, const std::function<gp_Pnt2d(double)>& on, double s0, double s1, const TopoDS_Face& opening, double t, Cut2d& line)
{
  const BRepAdaptor_Surface flat(opening);
  const int                 end = goes_on_across(K, on, s0, s0 - s1, 0.05 * t) ? 0 : goes_on_across(K, on, s1, s1 - s0, 0.05 * t) ? 1 : -1;
  if (end < 0 || flat.GetType() != GeomAbs_Plane)
    return false;
  // (`d` off the line, square to it on the face.)
  const Kept* const k   = &K;
  const double      h   = 1e-4 * (s1 - s0);
  const auto        off = [k, on, h](double s, double d) {
    const gp_Pnt2d q = on(s), n = on(s + h);
    gp_Pnt         p;
    gp_Vec         du, dv;
    k->base->D1(q.X(), q.Y(), p, du, dv);
    const gp_Vec along = du * (n.X() - q.X()) + dv * (n.Y() - q.Y()), across = du.Crossed(dv).Crossed(along);
    const double uu = du.SquareMagnitude(), vv = dv.SquareMagnitude(), uw = du.Dot(dv), det = uu * vv - uw * uw;
    if (across.Magnitude() < 1e-30 || det < 1e-30)
      return q;
    const gp_Vec w = across * (d / across.Magnitude());
    return gp_Pnt2d(q.X() + (w.Dot(du) * vv - w.Dot(dv) * uw) / det, q.Y() + (w.Dot(dv) * uu - w.Dot(du) * uw) / det);
  };
  const double             mid = 0.5 * (s0 + s1);
  BRepClass_FaceClassifier in;
  in.Perform(K.face, K.own_of(off(mid, 0.05 * t)), 1e-9);
  const double side = in.State() == TopAbs_IN ? -1 : 1; // (the opening's)
  const gp_Pln plane = flat.Plane();
  const auto   high  = [k, off, plane](double s, double d) {
    const gp_Pnt2d x = off(s, d);
    return gp_Vec(plane.Location(), k->off->Value(x.X(), x.Y())).Dot(plane.Axis().Direction());
  };
  const double up    = high(mid, 0) > 0 ? 1 : -1;
  const auto   meets = [high, side, up, t](double s) { // (a hair before the plane, so that it crosses it; below 0: nowhere near)
    double lo = 0, hi = 0.05 * t;
    for (; up * high(s, side * hi) > 0.01 * t; hi *= 1.3)
      if (lo = hi; hi > 100 * t)
        return -1.0;
    for (int i = 0; i < 50; ++i)
      (up * high(s, side * 0.5 * (lo + hi)) > 0.01 * t ? lo : hi) = 0.5 * (lo + hi);
    return hi;
  };
  const double past = end == 0 ? s0 - 0.05 * (s1 - s0) : s1 + 0.05 * (s1 - s0);
  for (const double s : {s0, mid, s1, past})
    if (meets(s) < 0)
      return false;
  const gp_Pnt2d there = off(past, side * (meets(past) + 0.05 * t));
  if (there.X() <= K.box[0] || there.X() >= K.box[1] || there.Y() <= K.box[2] || there.Y() >= K.box[3])
    return false;
  line.at   = [off, meets, side](double s) { return off(s, side * meets(s)); };
  line.stay = {off(mid, -side * 0.05 * t), there};
  return true;
}

// Whether two faces lie on one surface (their offsets then too).
bool one_surface(const Kept& a, const Kept& b)
{
  for (int i = 0; i < 9; ++i)
  {
    const gp_Pnt p = a.off->Value(a.own[0] + (a.own[1] - a.own[0]) * (i % 3) / 2, a.own[2] + (a.own[3] - a.own[2]) * (i / 3) / 2);
    if (const GeomAPI_ProjectPointOnSurf on(p, b.off); on.NbPoints() < 1 || on.LowerDistance() > 1e-7)
      return false;
  }
  return true;
}

// Whether two cone faces are pieces of one cone, on one side of its tip.
bool one_cone(const Kept& a, const Kept& b)
{
  const GeomAdaptor_Surface A(a.base), B(b.base);
  if (A.GetType() != GeomAbs_Cone || B.GetType() != GeomAbs_Cone)
    return false;
  const gp_Cone one = A.Cone(), two = B.Cone();
  const gp_Dir  axis = one.Axis().Direction();
  auto          side = [&](const Kept& k) { return gp_Vec(one.Apex(), k.base->Value(0.5 * (k.own[0] + k.own[1]), 0.5 * (k.own[2] + k.own[3]))).Dot(gp_Vec(axis)) > 0; };
  return one.Apex().Distance(two.Apex()) < 1e-7 && axis.IsParallel(two.Axis().Direction(), 1e-6) &&
         std::abs(std::abs(one.SemiAngle()) - std::abs(two.SemiAngle())) < 1e-6 && side(a) == side(b);
}

// A sheet of lines from `on(w)` along `way(w)`, from x0 to x1 along them, w from a to b (a plane where they lie in one).
// (`kinks`: where its lines may turn at once, in between a and b in order.)
bool lines_sheet(const std::function<bool(double, gp_Pnt&, gp_Vec&)>& on, double a, double b, double x0, double x1, TopoDS_Face& out, const std::vector<double>& kinks = {})
{
  std::vector<double> ends = {a};
  ends.insert(ends.end(), kinks.begin(), kinks.end()), ends.push_back(b);
  std::vector<double> at = {a};
  for (size_t k = 0; k + 1 < ends.size(); ++k)
    for (int i = 1; i <= 8; ++i)
      at.push_back(i == 8 ? ends[k + 1] : ends[k] + (ends[k + 1] - ends[k]) * i / 8);
  for (int round = 0; round < 9; ++round)
  {
    const int                          n  = (int)at.size();
    occ::handle<TColgp_HArray1OfPnt>   h[2] = {new TColgp_HArray1OfPnt(1, n), new TColgp_HArray1OfPnt(1, n)};
    occ::handle<TColStd_HArray1OfReal> hs = new TColStd_HArray1OfReal(1, n);
    for (int i = 0; i < n; ++i)
    {
      gp_Pnt p;
      gp_Vec v;
      if (!on(at[(size_t)i], p, v))
        return false;
      h[0]->SetValue(i + 1, p.Translated(v * x0)), h[1]->SetValue(i + 1, p.Translated(v * x1)), hs->SetValue(i + 1, at[(size_t)i]);
    }
    // (All in one plane.)
    gp_Pnt p0 = h[0]->Value(1), p1 = h[1]->Value(1), p2 = h[0]->Value(n);
    if (const gp_Vec m = gp_Vec(p0, p1).Crossed(gp_Vec(p0, p2)); m.Magnitude() > 1e-14)
    {
      const gp_Pln pl(p0, gp_Dir(m));
      bool         flat = true;
      double       u0 = 1e300, u1 = -1e300, v0 = 1e300, v1 = -1e300;
      for (int k = 0; k < 2; ++k)
        for (int i = 1; i <= n && flat; ++i)
        {
          double u, v;
          flat = pl.Distance(h[k]->Value(i)) < 1e-9;
          ElSLib::Parameters(pl, h[k]->Value(i), u, v);
          u0 = std::min(u0, u), u1 = std::max(u1, u), v0 = std::min(v0, v), v1 = std::max(v1, v);
        }
      // (Straight both ways: a parallelogram.)
      if (flat)
      {
        BRepBuilderAPI_MakePolygon w(p0, h[0]->Value(n), h[1]->Value(n), p1, true);
        bool                       straight = true;
        for (int k = 0; k < 2; ++k)
          for (int i = 2; i < n; ++i)
            straight = straight && gp_Lin(h[k]->Value(1), gp_Dir(gp_Vec(h[k]->Value(1), h[k]->Value(n)))).Distance(h[k]->Value(i)) < 1e-9;
        if (straight)
        {
          BRepBuilderAPI_MakeFace mf(new Geom_Plane(pl), w.Wire());
          if (!mf.IsDone())
            return false;
          out = mf.Face();
          return true;
        }
      }
    }
    // (From kink to kink a curve of its own, joined into one.)
    const auto through = [&](const occ::handle<TColgp_HArray1OfPnt>& q) -> occ::handle<Geom_BSplineCurve> {
      std::vector<gp_Pnt> poles;
      std::vector<double> knots;
      std::vector<int>    mults;
      int                 first = 1;
      for (size_t k = 1; k < ends.size(); ++k)
      {
        int last = first + 1;
        while (last < n && at[(size_t)last - 1] < ends[k])
          ++last;
        occ::handle<TColgp_HArray1OfPnt>   qs = new TColgp_HArray1OfPnt(1, last - first + 1);
        occ::handle<TColStd_HArray1OfReal> ks = new TColStd_HArray1OfReal(1, last - first + 1);
        for (int m = first; m <= last; ++m)
          qs->SetValue(m - first + 1, q->Value(m)), ks->SetValue(m - first + 1, at[(size_t)m - 1]);
        GeomAPI_Interpolate f(qs, ks, false, 1e-15);
        f.Perform();
        if (!f.IsDone() || f.Curve()->Degree() != 3)
          return {};
        const occ::handle<Geom_BSplineCurve> c = f.Curve();
        for (int m = poles.empty() ? 1 : 2; m <= c->NbPoles(); ++m)
          poles.push_back(c->Pole(m));
        for (int m = knots.empty() ? 1 : 2; m <= c->NbKnots(); ++m)
          knots.push_back(c->Knot(m)), mults.push_back(m == c->NbKnots() && k + 1 < ends.size() ? 3 : c->Multiplicity(m));
        first = last;
      }
      NCollection_Array1<gp_Pnt> P(1, (int)poles.size());
      NCollection_Array1<double> U(1, (int)knots.size());
      NCollection_Array1<int>    M(1, (int)mults.size());
      for (size_t m = 0; m < poles.size(); ++m)
        P((int)m + 1) = poles[m];
      for (size_t m = 0; m < knots.size(); ++m)
        U((int)m + 1) = knots[m], M((int)m + 1) = mults[m];
      return new Geom_BSplineCurve(P, U, M, 3);
    };
    const occ::handle<Geom_BSplineCurve> c0 = through(h[0]), c1 = through(h[1]);
    if (c0.IsNull() || c1.IsNull())
      return false;
    std::vector<double>                  next = {at.front()};
    for (size_t i = 0; i + 1 < at.size(); ++i)
    {
      const double m = 0.5 * (at[i] + at[i + 1]);
      gp_Pnt       p;
      gp_Vec       v;
      if (!on(m, p, v))
        return false;
      if (std::max(c0->Value(m).Distance(p.Translated(v * x0)), c1->Value(m).Distance(p.Translated(v * x1))) > 3e-8)
        next.push_back(m);
      next.push_back(at[i + 1]);
    }
    if (next.size() > at.size())
    {
      at = std::move(next);
      continue;
    }
    if (c0->NbPoles() != c1->NbPoles() || c0->Degree() != c1->Degree())
      return false;
    NCollection_Array2<gp_Pnt> poles(1, c0->NbPoles(), 1, 2);
    for (int i = 1; i <= c0->NbPoles(); ++i)
      poles(i, 1) = c0->Pole(i), poles(i, 2) = c1->Pole(i);
    NCollection_Array1<double> uk(1, c0->NbKnots()), vk(1, 2);
    NCollection_Array1<int>    um(1, c0->NbKnots()), vm(1, 2);
    c0->Knots(uk), c0->Multiplicities(um);
    vk(1) = x0, vk(2) = x1, vm(1) = vm(2) = 2;
    BRepBuilderAPI_MakeFace mf(new Geom_BSplineSurface(poles, uk, vk, um, vm, c0->Degree(), 1), 1e-7);
    if (!mf.IsDone())
      return false;
    out = mf.Face();
    return true;
  }
  return false;
}

// A surface's box in its parameters as a face; false where none is made. (OCCT's iso-lines of an offset surface end with
// its own turn: a box that starts within it gets its sides from the surface itself.)
bool box_face(const occ::handle<Geom_Surface>& on, double u0, double u1, double v0, double v1, TopoDS_Face& f)
{
  double a0, a1, b0, b1;
  on->Bounds(a0, a1, b0, b1);
  const bool past = (on->IsUPeriodic() && (u0 < a0 - 1e-9 || u1 > a1 + 1e-9)) || (on->IsVPeriodic() && (v0 < b0 - 1e-9 || v1 > b1 + 1e-9));
  if (!past || !on->IsKind(STANDARD_TYPE(Geom_OffsetSurface)))
  {
    BRepBuilderAPI_MakeFace mf(on, u0, u1, v0, v1, 1e-9);
    if (mf.IsDone())
      f = mf.Face();
    return mf.IsDone();
  }
  BRep_Builder   bld;
  const gp_Pnt2d corner[4] = {{u0, v0}, {u1, v0}, {u1, v1}, {u0, v1}};
  TopoDS_Vertex  v[4];
  TopoDS_Wire    w;
  for (int i = 0; i < 4; ++i)
    bld.MakeVertex(v[i], on->Value(corner[i].X(), corner[i].Y()), 1e-7);
  bld.MakeFace(f, on, 1e-7);
  bld.MakeWire(w);
  for (int i = 0; i < 4; ++i)
  {
    const gp_Vec2d way(corner[i], corner[(i + 1) % 4]);
    TopoDS_Edge    e;
    bld.MakeEdge(e);
    bld.UpdateEdge(e, new Geom2d_Line(corner[i], gp_Dir2d(way)), f, 1e-7);
    bld.Range(e, 0, way.Magnitude());
    bld.Add(e, v[i].Oriented(TopAbs_FORWARD)), bld.Add(e, v[(i + 1) % 4].Oriented(TopAbs_REVERSED));
    if (!BRepLib::BuildCurve3d(e, 1e-7, GeomAbs_C1, 14, 1000))
      return false;
    bld.Add(w, e);
  }
  w.Closed(true);
  bld.Add(f, w);
  return true;
}

// A curve that runs on along its end tangents past [a, b].
// A sheet of lines from its first side on (`lines_sheet`), that side the edge `e`, which it lies on at the same parameters.
bool sheet_from_edge(TopoDS_Face& f, const TopoDS_Edge& e, const gp_Pnt& far0, const gp_Pnt& far1)
{
  BRep_Builder  bld;
  TopoDS_Vertex p0, p1, q0, q1;
  TopExp::Vertices(e, p0, p1);
  if (p0.IsNull() || p1.IsNull())
    return false;
  bld.MakeVertex(q0, far0, 1e-7), bld.MakeVertex(q1, far1, 1e-7);
  const occ::handle<Geom_Surface> S = BRep_Tool::Surface(f);
  if (S->IsKind(STANDARD_TYPE(Geom_Plane)))
  {
    BRepBuilderAPI_MakeEdge b(p1, q1), tip(q1, q0), a(q0, p0);
    if (!b.IsDone() || !tip.IsDone() || !a.IsDone())
      return false;
    BRepBuilderAPI_MakeWire w(TopoDS::Edge(e.Oriented(TopAbs_FORWARD)), b.Edge(), tip.Edge(), a.Edge());
    if (!w.IsDone())
      return false;
    BRepBuilderAPI_MakeFace mf(S, w.Wire());
    if (!mf.IsDone())
      return false;
    f = mf.Face();
    return true;
  }
  const occ::handle<Geom_BSplineSurface> B = occ::down_cast<Geom_BSplineSurface>(S);
  if (B.IsNull())
    return false;
  double u0, u1, v0, v1;
  B->Bounds(u0, u1, v0, v1);
  // (From side to side of the edge itself, which may stop short of the lines' first or last.)
  BRep_Tool::Range(e, u0, u1);
  bld.MakeVertex(q0, B->Value(u0, v1), 1e-7), bld.MakeVertex(q1, B->Value(u1, v1), 1e-7);
  TopLoc_Location none;
  bld.MakeFace(f, B, 1e-7);
  bld.UpdateEdge(e, new Geom2d_Line(gp_Pnt2d(0, v0), gp_Dir2d(1, 0)), B, none, 1e-7);
  auto line = [&](const occ::handle<Geom_Curve>& c, const gp_Pnt2d& o, const gp_Dir2d& d, double a, double b, const TopoDS_Vertex& x, const TopoDS_Vertex& y) {
    TopoDS_Edge q;
    bld.MakeEdge(q, c, 1e-7);
    bld.UpdateEdge(q, new Geom2d_Line(o, d), B, none, 1e-7);
    bld.Range(q, a, b);
    bld.Add(q, x.Oriented(TopAbs_FORWARD)), bld.Add(q, y.Oriented(TopAbs_REVERSED));
    return q;
  };
  TopoDS_Wire w;
  bld.MakeWire(w);
  bld.Add(w, e.Oriented(TopAbs_FORWARD));
  bld.Add(w, line(B->UIso(u1), gp_Pnt2d(u1, 0), gp_Dir2d(0, 1), v0, v1, p1, q1));
  bld.Add(w, line(B->VIso(v1), gp_Pnt2d(0, v1), gp_Dir2d(1, 0), u0, u1, q0, q1).Reversed());
  bld.Add(w, line(B->UIso(u0), gp_Pnt2d(u0, 0), gp_Dir2d(0, 1), v0, v1, p0, q0).Reversed());
  w.Closed(true);
  bld.Add(f, w);
  return true;
}

std::function<gp_Pnt2d(double)> run_on(const occ::handle<Geom2d_Curve>& c, double a, double b)
{
  return [=](double s) {
    if (s >= a && s <= b)
      return c->Value(s);
    gp_Pnt2d p;
    gp_Vec2d v;
    const double e = s < a ? a : b;
    c->D1(e, p, v);
    return p.Translated(v * (s - e));
  };
}

// A line of a sheet split in its parameters: one of `cuts` (its own edge, or what runs on past that), or a side of its box.
struct Flat
{
  size_t                          cut; // (past the last: a side)
  std::function<gp_Pnt2d(double)> at;
  double                          a, b, tol = 1e-7;
  occ::handle<Geom_Curve>         c3 = {};
  occ::handle<Geom2d_Curve>       c2 = {};
  TopoDS_Edge                     one = {}, flat = {};
};

// A sheet over its box split by `cuts` as a flat square of its parameters: by a fold lines that cross there touch in space,
// where they can't be told apart. For each group of `asked` the piece most of it lies in, and each cut's own edges along
// them, in order.
bool pieces_of(const Kept& K, const std::vector<Cut2d>& cuts, const std::vector<std::vector<gp_Pnt2d>>& asked, std::vector<TopoDS_Face>& out,
              std::vector<std::vector<TopoDS_Edge>>& along, std::string& why)
{
  BRep_Builder    bld;
  TopLoc_Location none;
  const double    W = K.box[1] - K.box[0], H = K.box[3] - K.box[2];
  auto            flat = [&](const gp_Pnt2d& q) { return gp_Pnt((q.X() - K.box[0]) / W, (q.Y() - K.box[2]) / H, 0); };
  auto            back = [&](const gp_Pnt& p) { return gp_Pnt2d(K.box[0] + p.X() * W, K.box[2] + p.Y() * H); };
  auto            within = [&](const gp_Pnt2d& x) { const gp_Pnt p = flat(x); return p.X() >= -1e-6 && p.X() <= 1 + 1e-6 && p.Y() >= -1e-6 && p.Y() <= 1 + 1e-6; };
  std::vector<Flat> lines;
  // The box's sides.
  TopoDS_Vertex corner[4];
  TopoDS_Wire   round;
  bld.MakeWire(round);
  const gp_Pnt2d at[4] = {{K.box[0], K.box[2]}, {K.box[1], K.box[2]}, {K.box[1], K.box[3]}, {K.box[0], K.box[3]}};
  for (int i = 0; i < 4; ++i)
    bld.MakeVertex(corner[i], flat(at[i]), 1e-9);
  for (int i = 0; i < 4; ++i)
  {
    const gp_Pnt2d p = at[i], q = at[(i + 1) % 4];
    Flat           l{cuts.size(), [p, q](double s) { return gp_Pnt2d(p.XY() * (1 - s) + q.XY() * s); }, 0, 1};
    bld.MakeEdge(l.flat, new Geom_Line(flat(p), gp_Dir(gp_Vec(flat(p), flat(q)))), 1e-9);
    bld.Range(l.flat, 0, 1);
    bld.Add(l.flat, corner[i].Oriented(TopAbs_FORWARD)), bld.Add(l.flat, corner[(i + 1) % 4].Oriented(TopAbs_REVERSED));
    bld.Add(round, l.flat);
    lines.push_back(l);
  }
  round.Closed(true);
  BRepBuilderAPI_MakeFace square(gp_Pln(gp::XOY()), round, true);
  if (!square.IsDone())
    return why = "a sheet's square failed", false;
  BOPAlgo_Splitter sp;
  sp.AddArgument(square.Face());
  auto add = [&](Flat l, TopoDS_Vertex v0, TopoDS_Vertex v1) {
    if (l.c2.IsNull())
    {
      l.c3 = line_on(K.off, l.at, l.a, l.b), l.c2 = line_in(K.off, l.at, l.a, l.b);
      if (l.c3.IsNull() || l.c2.IsNull())
        return why = "a sheet's end not fitted", false;
    }
    occ::handle<Geom2d_BSplineCurve> b = Geom2dConvert::CurveToBSplineCurve(new Geom2d_TrimmedCurve(l.c2, l.a, l.b));
    b                                  = occ::down_cast<Geom2d_BSplineCurve>(b->Copy());
    for (int i = 1; i <= b->NbPoles(); ++i)
    {
      const gp_Pnt p = flat(b->Pole(i));
      b->SetPole(i, gp_Pnt2d(p.X(), p.Y()));
    }
    const occ::handle<Geom_Curve> c = GeomAPI::To3d(b, gp_Pln(gp::XOY()));
    if (v0.IsNull())
      bld.MakeVertex(v0, c->Value(l.a), 1e-9);
    if (v1.IsNull())
      bld.MakeVertex(v1, c->Value(l.b), 1e-9);
    bld.MakeEdge(l.flat, c, 1e-9);
    bld.Range(l.flat, l.a, l.b);
    bld.Add(l.flat, v0.Oriented(TopAbs_FORWARD)), bld.Add(l.flat, v1.Oriented(TopAbs_REVERSED));
    sp.AddTool(l.flat);
    lines.push_back(l);
    return true;
  };
  for (size_t k = 0; k < cuts.size(); ++k)
  {
    const Cut2d& cut = cuts[k];
    const double mid = 0.5 * (cut.a + cut.b);
    // (No further than the sheet: past its surface's own bounds it is anywhere.)
    auto last_within = [&](double in, double past) {
      if (within(cut.at(past)) || !within(cut.at(in)))
        return past;
      for (int i = 0; i < 60; ++i)
        (within(cut.at(0.5 * (in + past))) ? in : past) = 0.5 * (in + past);
      return in;
    };
    const double a = cut.open[0] ? cut.drawn[0] : last_within(mid, cut.a), b = cut.open[1] ? cut.drawn[1] : last_within(mid, cut.b), tol = std::max(1e-7, cut.gap);
    if (cut.one.IsNull())
    {
      if (!add({k, cut.at, a, b, tol}, TopoDS_Vertex(), TopoDS_Vertex()))
        return false;
      continue;
    }
    double                        s0, s1;
    const occ::handle<Geom_Curve> c3 = BRep_Tool::Curve(cut.one, s0, s1);
    if (!add({k, cut.at, cut.s0, cut.s1, tol, c3, cut.on_one, cut.one}, TopoDS_Vertex(), TopoDS_Vertex()))
      return false;
    const TopoDS_Edge own   = lines.back().flat;
    const double      least = 1e-6 * (cut.s1 - cut.s0);
    if (cut.past[0] && cut.s0 - a > least && !add({k, cut.at, a, cut.s0, tol}, TopoDS_Vertex(), TopExp::FirstVertex(own)))
      return false;
    if (cut.past[1] && b - cut.s1 > least && !add({k, cut.at, cut.s1, b, tol}, TopExp::LastVertex(own), TopoDS_Vertex()))
      return false;
  }
  sp.Perform();
  if (sp.HasErrors())
    return why = "a sheet not ended", false;
  ShapeIMap pieces;
  TopExp::MapShapes(sp.Shape(), TopAbs_FACE, pieces);
  std::vector<TopoDS_Face> own;
  for (const std::vector<gp_Pnt2d>& group : asked)
  {
    std::vector<int>         votes((size_t)pieces.Extent() + 1, 0);
    BRepClass_FaceClassifier in;
    for (const gp_Pnt2d& x : group)
      for (int k = 1; k <= pieces.Extent(); ++k)
      {
        const gp_Pnt p = flat(x);
        in.Perform(TopoDS::Face(pieces(k)), gp_Pnt2d(p.X(), p.Y()), 1e-9);
        if (in.State() == TopAbs_IN)
          ++votes[(size_t)k];
      }
    const int best = (int)(std::max_element(votes.begin(), votes.end()) - votes.begin());
    if (std::getenv("NOSHAPE_SHELL_DEBUG"))
      std::fprintf(stderr, "sheets:   flat: ended by %zu, %d pieces, votes %d of %zu\n", cuts.size(), pieces.Extent(), votes[(size_t)best], group.size());
    if (best == 0 || votes[(size_t)best] == 0)
      return why = "a sheet's own piece not found", false;
    own.push_back(TopoDS::Face(pieces(best).Oriented(TopAbs_FORWARD)));
  }

  // Back on the sheet: each edge from its line, a shared one itself.
  ShapeIMap           flats, ends;
  std::vector<size_t> line_of;
  for (size_t i = 0; i < lines.size(); ++i)
  {
    NCollection_List<TopoDS_Shape> parts = sp.Modified(lines[i].flat);
    if (parts.IsEmpty())
      parts.Append(lines[i].flat);
    for (const TopoDS_Shape& x : parts)
      if (flats.Add(x) > (int)line_of.size())
        line_of.push_back(i);
  }
  std::vector<TopoDS_Edge>   real((size_t)flats.Extent());
  std::vector<TopoDS_Vertex> tops;
  auto                       top = [&](const TopoDS_Vertex& v, double tol, const TopoDS_Vertex& is) {
    const int i = ends.Add(v);
    if (i > (int)tops.size())
    {
      const gp_Pnt2d q = back(BRep_Tool::Pnt(v));
      tops.push_back(is);
      if (is.IsNull())
        bld.MakeVertex(tops.back(), K.off->Value(q.X(), q.Y()), tol);
    }
    bld.UpdateVertex(tops[(size_t)i - 1], tol);
    return tops[(size_t)i - 1];
  };
  along.assign(cuts.size(), {});
  TopoDS_Compound owned;
  bld.MakeCompound(owned);
  for (const TopoDS_Face& f : own)
    bld.Add(owned, f);
  for (const bool shared : {true, false})
    for (TopExp_Explorer x(owned, TopAbs_EDGE); x.More(); x.Next())
    {
      const int i = flats.FindIndex(x.Current());
      if (i == 0)
        return why = "a sheet's edge without its line", false;
      if (!real[(size_t)i - 1].IsNull())
        continue;
      Flat&             l = lines[line_of[(size_t)i - 1]];
      const TopoDS_Edge q = TopoDS::Edge(x.Current().Oriented(TopAbs_FORWARD));
      double            a, b;
      BRep_Tool::Range(q, a, b);
      const bool whole = !l.one.IsNull() && std::abs(a - l.a) + std::abs(b - l.b) < 1e-9 * (l.b - l.a);
      if (whole != shared)
        continue;
      if (whole)
      {
        if (l.cut < cuts.size() && !cuts[l.cut].twice[0].IsNull())
          bld.UpdateEdge(l.one, cuts[l.cut].twice[0], cuts[l.cut].twice[1], K.off, none, l.tol);
        else
          bld.UpdateEdge(l.one, l.c2, K.off, none, l.tol);
        top(TopExp::FirstVertex(q), l.tol, TopExp::FirstVertex(l.one)), top(TopExp::LastVertex(q), l.tol, TopExp::LastVertex(l.one));
        real[(size_t)i - 1] = l.one;
      }
      else
      {
        // (A side only as far as the piece goes: past a fold it may be anywhere.)
        occ::handle<Geom_Curve>   c3 = l.c3;
        occ::handle<Geom2d_Curve> c2 = l.c2;
        if (c2.IsNull())
          c3 = line_on(K.off, l.at, a, b), c2 = line_in(K.off, l.at, a, b);
        if (c3.IsNull() || c2.IsNull())
          return why = "a sheet's side not fitted", false;
        TopoDS_Edge e;
        bld.MakeEdge(e, c3, l.tol);
        bld.UpdateEdge(e, c2, K.off, none, l.tol);
        bld.Range(e, a, b);
        const double off = 1e-9;
        const TopoDS_Vertex v0 = top(TopExp::FirstVertex(q), l.tol, TopoDS_Vertex()), v1 = top(TopExp::LastVertex(q), l.tol, TopoDS_Vertex());
        bld.UpdateVertex(v0, off + BRep_Tool::Pnt(v0).Distance(c3->Value(a))), bld.UpdateVertex(v1, off + BRep_Tool::Pnt(v1).Distance(c3->Value(b)));
        bld.Add(e, v0.Oriented(TopAbs_FORWARD)), bld.Add(e, v1.Oriented(TopAbs_REVERSED));
        real[(size_t)i - 1] = e;
      }
      if (l.cut < cuts.size())
        along[l.cut].push_back(real[(size_t)i - 1]);
    }
  for (const TopoDS_Face& piece : own)
  {
    out.emplace_back();
    bld.MakeFace(out.back(), K.off, 1e-7);
    for (TopoDS_Iterator w(piece); w.More(); w.Next())
    {
      if (w.Value().ShapeType() != TopAbs_WIRE)
        continue;
      TopoDS_Wire n;
      bld.MakeWire(n);
      for (TopoDS_Iterator e(w.Value()); e.More(); e.Next())
        bld.Add(n, real[(size_t)flats.FindIndex(e.Value()) - 1].Oriented(e.Value().Orientation()));
      n.Closed(true);
      bld.Add(out.back(), n);
    }
  }
  for (std::vector<TopoDS_Edge>& v : along)
    std::sort(v.begin(), v.end(), [](const TopoDS_Edge& x, const TopoDS_Edge& y) {
      double a, b, c, d;
      BRep_Tool::Range(x, a, b), BRep_Tool::Range(y, c, d);
      return a < c;
    });
  return true;
}

// A kept face's offset sheets: its own run on past it, less its folds, ended on `cuts`; past a fold by the face's side,
// what is left runs on along its tangents.
bool sheets_of(Kept& K, const std::vector<Cut2d>& cuts, double run, std::vector<Sheet>& out, std::string& why)
{
  const int outward = K.face.Orientation() == TopAbs_REVERSED ? -1 : 1;
  Folds     F;
  if (!folds_of(K, F, why))
    return false;
  if (F.any && std::getenv("NOSHAPE_SHELL_DEBUG"))
  {
    std::fprintf(stderr, "sheets:   folds across %c, %zu strips", F.across == 0 ? 'u' : 'v', F.strips.size());
    for (const Strip& q : F.strips)
      std::fprintf(stderr, " %.5f..%.5f (folds %d %d)", q.lo[q.lo.size() / 2], q.hi[q.hi.size() / 2], (int)q.fold[0], (int)q.fold[1]);
    std::fprintf(stderr, " of %.5f..%.5f, %zu rows\n", K.own[2 * F.across], K.own[2 * F.across + 1], F.along.size());
  }
  if (F.any && F.strips.empty())
    return true;
  if ((K.closed[0] || K.closed[1]) && (F.any || !cuts.empty()))
    return why = "a closed face folds or ends smoothly", false;
  if (!F.any && cuts.empty())
  {
    // (Open on a line all round, its two sides are one place, where the splitter loses its way: in two halves too.)
    const auto parts = [&](int c) { return K.closed[c] || K.meets_itself(c) ? 2 : 1; };
    const int  nu = parts(0), nv = parts(1);
    for (int i = 0; i < nu; ++i)
      for (int j = 0; j < nv; ++j)
      {
        const double du = (K.box[1] - K.box[0]) / nu, dv = (K.box[3] - K.box[2]) / nv;
        TopoDS_Face  f;
        if (!box_face(K.off, K.box[0] + du * i, K.box[0] + du * (i + 1), K.box[2] + dv * j, K.box[2] + dv * (j + 1), f))
          return why = "an offset sheet failed", false;
        out.push_back({f, K.face, outward});
      }
    return true;
  }
  if (!F.any)
    F.strips.emplace_back();
  const int                c = F.across, o = 1 - c;
  auto                     uv = [&](double along, double across) { return c == 0 ? gp_Pnt2d(across, along) : gp_Pnt2d(along, across); };
  BRepTopAdaptor_FClass2d  outline(K.face, 1e-9); // (the exact test of each point took most of a sheet's time)
  for (const Strip& q : F.strips)
  {
    std::vector<Cut2d> all;
    struct Ext
    {
      Sheet  sheet;
      size_t cut;
      gp_Pnt tip[2];
    };
    std::vector<Ext> exts;
    for (const Cut2d& k : cuts)
    {
      // (Of several strips each ends on its own.)
      const gp_Pnt2d x    = k.at(0.5 * (k.a + k.b));
      const size_t   row  = std::min((size_t)(std::lower_bound(F.along.begin(), F.along.end(), x.Coord(o + 1)) - F.along.begin()), F.along.empty() ? 0 : F.along.size() - 1);
      const double   side = 1e-6 * (K.own[2 * c + 1] - K.own[2 * c]); // (a cut on the face's own side is its last strip's)
      if (F.strips.size() < 2 || (x.Coord(c + 1) > q.lo[std::min(row, q.lo.size() - 1)] - (q.last[0] ? side : 0) &&
                                  x.Coord(c + 1) < q.hi[std::min(row, q.hi.size() - 1)] + (q.last[1] ? side : 0)))
        all.push_back(k);
    }
    // (The straight sheet past the last fold line of `all`, from s0 to s1 on it, across the face one way or the other.)
    auto run_past = [&](const occ::handle<Geom2d_Curve>& pc, double s0, double s1, bool down, const std::vector<double>& kinks, double run) {
      Sheet      ext{TopoDS_Face(), K.face, 0, true};
      const auto lines = [&](double s, gp_Pnt& p, gp_Vec& w) {
        const gp_Pnt2d x = pc->Value(s);
        gp_Pnt         y;
        gp_Vec         du, dv;
        K.base->D1(x.X(), x.Y(), y, du, dv);
        w = c == 0 ? du : dv;
        if (w.Magnitude() < 1e-12)
          return false;
        w.Normalize();
        if (down)
          w.Reverse();
        p = K.off->Value(x.X(), x.Y());
        return true;
      };
      gp_Pnt tip[2];
      gp_Vec way[2];
      if (!lines_sheet(lines, s0, s1, 0, run, ext.face, kinks) || !lines(s0, tip[0], way[0]) || !lines(s1, tip[1], way[1]))
        return why = "a folded face not run on", false;
      for (int k = 0; k < 2; ++k)
        tip[k].Translate(way[k] * run);
      // (Its way out: the face's normal at the fold.)
      const gp_Pnt2d x = pc->Value(0.5 * (s0 + s1));
      gp_Pnt         y;
      gp_Vec         du, dv, eu, ev;
      K.base->D1(x.X(), x.Y(), y, du, dv);
      const gp_Vec        n = du.Crossed(dv) * outward;
      BRepAdaptor_Surface e(ext.face, false);
      double              a0, a1, b0, b1;
      BRepTools::UVBounds(ext.face, a0, a1, b0, b1);
      e.D1(0.5 * (a0 + a1), 0.5 * (b0 + b1), y, eu, ev);
      ext.outward = eu.Crossed(ev).Dot(n) > 0 ? 1 : -1;
      exts.push_back({ext, all.size() - 1, {tip[0], tip[1]}});
      return true;
    };
    // (Where the face's knots are along it its offset may turn.)
    std::vector<double> knots;
    if (const occ::handle<Geom_BSplineSurface> bs = occ::down_cast<Geom_BSplineSurface>(K.base); !bs.IsNull())
      for (int i = 2; i < (o == 0 ? bs->NbUKnots() : bs->NbVKnots()); ++i)
        knots.push_back(o == 0 ? bs->UKnot(i) : bs->VKnot(i));
    for (const Island& is : F.islands)
    {
      // (The sheet ends where it crosses itself, on one edge; else straight on from the fold's sides.)
      if (Crossing X; crossing_of(K, c, is, X))
      {
        const std::function<gp_Pnt2d(double)> on[2] = {[X](double s) { return X.at(s, 0); }, [X](double s) { return X.at(s, 1); }};
        const occ::handle<Geom_Curve>         c3    = line_on(K.off, on[0], 0, 1);
        const occ::handle<Geom2d_Curve>       c2[2] = {line_in(K.off, on[0], 0, 1), line_in(K.off, on[1], 0, 1)};
        double                                off   = 0;
        for (int i = 0; i <= 200 && !c3.IsNull() && !c2[1].IsNull(); ++i)
        {
          const gp_Pnt2d x = c2[1]->Value(i / 200.0);
          off              = std::max(off, c3->Value(i / 200.0).Distance(K.off->Value(x.X(), x.Y())));
        }
        if (std::getenv("NOSHAPE_SHELL_DEBUG"))
          std::fprintf(stderr, "sheets:   crosses itself along %.5f..%.5f (its fold %.5f..%.5f), fitted %d %d %d, off %.1e\n", X.w0, X.w1, is.w0, is.w1, (int)!c3.IsNull(), (int)!c2[0].IsNull(), (int)!c2[1].IsNull(), off);
        if (!c3.IsNull() && !c2[0].IsNull() && !c2[1].IsNull() && off < 5e-7)
        {
          BRep_Builder  bld;
          TopoDS_Edge   e;
          TopoDS_Vertex v[2];
          bld.MakeEdge(e, c3, 2e-7);
          bld.Range(e, 0, 1);
          for (int k = 0; k < 2; ++k)
            bld.MakeVertex(v[k], c3->Value(k), 5e-7), bld.Add(e, v[k].Oriented(k == 0 ? TopAbs_FORWARD : TopAbs_REVERSED));
          // (The sheet is on the left of the edge going on.)
          const int first = c == 0 ? 0 : 1;
          for (int r = 0; r < 2; ++r)
          {
            const occ::handle<Geom2d_Curve> pc = c2[r];
            Cut2d                           cut{[pc](double s) { return pc->Value(s); }, 0, 1, std::max(2e-7, off)};
            cut.one = e, cut.on_one = pc, cut.s0 = 0, cut.s1 = 1, cut.past[0] = cut.past[1] = false;
            cut.twice[0] = c2[first], cut.twice[1] = c2[1 - first];
            all.push_back(cut);
          }
          continue;
        }
      }
      else if (std::getenv("NOSHAPE_SHELL_DEBUG"))
        std::fprintf(stderr, "sheets:   doesn't cross itself round a fold along %.5f..%.5f\n", is.w0, is.w1);
      std::vector<double> kinks;
      for (const double w : knots)
        if (w > is.w0 + 1e-6 * (is.w1 - is.w0) && w < is.w1 - 1e-6 * (is.w1 - is.w0))
          kinks.push_back(std::acos(1 - 2 * (w - is.w0) / (is.w1 - is.w0)) / M_PI);
      // (Its two sides' lines meet between them: no longer than that takes.)
      double over = 0;
      for (int i = 0; i <= 32; ++i)
      {
        const gp_Pnt2d a = is.side[0]->Value(i / 32.0), b = is.side[1]->Value(i / 32.0);
        over             = std::max(over, 1.5 * K.off->Value(a.X(), a.Y()).Distance(K.off->Value(b.X(), b.Y())));
      }
      if (std::getenv("NOSHAPE_SHELL_DEBUG"))
        std::fprintf(stderr, "sheets:   island's lines %.4f mm\n", over * 1e3);
      for (int r = 0; r < 2; ++r)
      {
        const occ::handle<Geom2d_Curve> pc = is.side[r];
        all.push_back({[pc](double s) { return pc->Value(s); }, 0, 1});
        if (!run_past(pc, 0, 1, r == 1, kinks, over))
          return false;
      }
    }
    for (int r = 0; r < 2; ++r)
    {
      if (!q.fold[r])
        continue;
      const std::vector<double>&         v = r == 0 ? q.lo : q.hi;
      const int                          n = (int)v.size();
      if (n < 2)
        return why = "a fold's edge too short", false;
      occ::handle<TColgp_HArray1OfPnt2d> h2 = new TColgp_HArray1OfPnt2d(1, n);
      occ::handle<TColStd_HArray1OfReal> hs = new TColStd_HArray1OfReal(1, n);
      for (int i = 0; i < n; ++i)
        h2->SetValue(i + 1, uv(F.along[(size_t)i], v[(size_t)i])), hs->SetValue(i + 1, F.along[(size_t)i]);
      Geom2dAPI_Interpolate i2(h2, hs, false, 1e-15);
      i2.Perform();
      if (!i2.IsDone())
        return why = "a fold's edge not fitted", false;
      const occ::handle<Geom2d_Curve> pc(i2.Curve());
      all.push_back({[pc](double s) { return pc->Value(s); }, F.along.front(), F.along.back()});
      if (!q.last[r])
        continue;
      std::vector<double> kinks;
      for (const double x : knots)
        if (const double e = 1e-6 * (F.along.back() - F.along.front()); x > F.along.front() + e && x < F.along.back() - e)
          kinks.push_back(x);
      if (!run_past(pc, F.along.front(), F.along.back(), r == 0, kinks, run))
        return false;
    }
    // The face's own points in this strip. (Closer together where none hits it: a narrow rim round a pocket.)
    std::vector<gp_Pnt2d> asked;
    for (int n = 8; n <= 256 && asked.empty(); n *= 2)
      for (int i = 1; i < n; ++i)
        for (int j = 1; j < n; ++j)
        {
          double w = K.own[2 * o] + (K.own[2 * o + 1] - K.own[2 * o]) * i / n, lo = K.own[2 * c], hi = K.own[2 * c + 1];
          if (F.any)
          {
            const size_t k = (size_t)(std::lower_bound(F.along.begin(), F.along.end(), w) - F.along.begin());
            w = F.along[std::min(k, F.along.size() - 1)], lo = q.lo[std::min(k, q.lo.size() - 1)], hi = q.hi[std::min(k, q.hi.size() - 1)];
          }
          const gp_Pnt2d x = uv(w, lo + (hi - lo) * j / n);
          if (outline.Perform(K.own_of(x)) == TopAbs_IN)
            asked.push_back(x);
        }
    if (F.any)
    {
      std::vector<std::vector<TopoDS_Edge>> along;
      std::vector<TopoDS_Face>              own;
      std::vector<std::vector<gp_Pnt2d>>    groups = {asked};
      // (Open on a line where it doesn't fold it comes back to itself there: in two halves, parted where it folds as little.)
      if (!F.islands.empty() && K.opened >= 0)
      {
        std::vector<std::pair<double, double>> taken = {{K.own[2 * c], K.own[2 * c]}, {K.own[2 * c + 1], K.own[2 * c + 1]}};
        for (const Island& is : F.islands)
        {
          taken.emplace_back(is.x0, is.x1);
        }
        std::sort(taken.begin(), taken.end());
        // (Of the free stretches the middle nearest to the face's own; by its side a fifth of the way in.)
        double at = 0, off = 1e300, end = taken.front().second;
        const double middle = 0.5 * (K.own[2 * c] + K.own[2 * c + 1]);
        for (size_t j = 1; j < taken.size(); ++j)
        {
          if (const double x = 0.5 * (end + taken[j].first); taken[j].first - end > 0.02 * K.period && std::abs(x - middle) < off)
            at = x, off = std::abs(x - middle);
          end = std::max(end, taken[j].second);
        }
        if (off > 1e299)
          return why = "a face folds all round", false;
        const double b0 = K.box[2 * o], b1 = K.box[2 * o + 1];
        all.push_back({[=](double s) { return uv(s, at); }, b0, b1});
        groups.assign(2, {});
        for (const gp_Pnt2d& x : asked)
          groups[x.Coord(c + 1) < at ? 0 : 1].push_back(x);
      }
      if (!pieces_of(K, all, groups, own, along, why))
        return false;
      for (const TopoDS_Face& f : own)
        out.push_back({f, K.face, outward, false, groups.size() > 1 ? K.off : occ::handle<Geom_Surface>()});
      // (What runs on past a fold from the very edge this ends on there: over its stretches, one after another.)
      BRep_Builder bld;
      for (Ext& x : exts)
      {
        const std::vector<TopoDS_Edge>& on = along[x.cut];
        if (on.empty())
          return why = "a fold's edge not on its sheet", false;
        TopoDS_Edge whole = on.front();
        if (on.size() > 1)
        {
          double u0, u1, a, b;
          BRep_Tool::Range(on.front(), u0, u1);
          for (size_t i = 1; i < on.size(); ++i)
          {
            BRep_Tool::Range(on[i], a, b);
            if (!TopExp::FirstVertex(on[i]).IsSame(TopExp::LastVertex(on[i - 1])))
              return why = "a fold's edge in parts", false;
            u1 = b;
          }
          bld.MakeEdge(whole, BRep_Tool::Curve(on.front(), a, b), BRep_Tool::Tolerance(on.front()));
          bld.Range(whole, u0, u1);
          bld.Add(whole, TopExp::FirstVertex(on.front()).Oriented(TopAbs_FORWARD)), bld.Add(whole, TopExp::LastVertex(on.back()).Oriented(TopAbs_REVERSED));
        }
        if (!sheet_from_edge(x.sheet.face, whole, x.tip[0], x.tip[1]))
          return why = "no sheet from a fold's edge", false;
        out.push_back(x.sheet);
      }
      continue;
    }
    // (Open on a line all round, its two sides are one place, where the splitter loses its way: in two halves.)
    std::vector<std::array<double, 4>> halves = {{K.box[0], K.box[1], K.box[2], K.box[3]}};
    if (const int w = K.meets_itself(0) ? 0 : 1; K.meets_itself(w))
    {
      halves.push_back(halves[0]);
      halves[0][(size_t)(2 * w + 1)] = halves[1][(size_t)(2 * w)] = 0.5 * (K.box[2 * w] + K.box[2 * w + 1]);
    }
    const size_t had = out.size();
    for (size_t h = 0; h < halves.size(); ++h)
    {
      const auto& to = halves[h];
      TopoDS_Face box;
      if (!box_face(K.off, to[0], to[1], to[2], to[3], box))
        return why = "an offset sheet failed", false;
      BOPAlgo_Splitter sp;
      sp.AddArgument(box);
      BRep_Builder                                bld;
      std::vector<std::pair<TopoDS_Edge, double>> ends;
      for (const Cut2d& cut : all)
      {
        const double mid    = 0.5 * (cut.a + cut.b);
        auto         within = [&](double s) {
          const gp_Pnt2d x = cut.at(s);
          const double   du = 1e-6 * (K.box[1] - K.box[0]), dv = 1e-6 * (K.box[3] - K.box[2]);
          return x.X() >= K.box[0] - du && x.X() <= K.box[1] + du && x.Y() >= K.box[2] - dv && x.Y() <= K.box[3] + dv;
        };
        // (No further than the sheet: past its surface's own bounds it is anywhere.)
        auto last_within = [&](double in, double past) {
          if (within(past) || !within(in))
            return past;
          for (int i = 0; i < 60; ++i)
            (within(0.5 * (in + past)) ? in : past) = 0.5 * (in + past);
          return in;
        };
        auto add = [&](double a, double b, TopoDS_Vertex v0, TopoDS_Vertex v1) {
          const occ::handle<Geom_Curve>   l  = line_on(K.off, cut.at, a, b);
          const occ::handle<Geom2d_Curve> l2 = line_in(K.off, cut.at, a, b);
          if (l.IsNull() || l2.IsNull())
            return why = "a sheet's end not fitted", false;
          TopoDS_Edge e;
          if (v0.IsNull())
            bld.MakeVertex(v0, l->Value(a), 1e-7);
          if (v1.IsNull())
            bld.MakeVertex(v1, l->Value(b), 1e-7);
          bld.MakeEdge(e, l, 1e-7);
          bld.UpdateEdge(e, l2, K.off, TopLoc_Location(), 1e-7);
          bld.Range(e, a, b);
          bld.Add(e, v0.Oriented(TopAbs_FORWARD)), bld.Add(e, v1.Oriented(TopAbs_REVERSED));
          sp.AddTool(e);
          if (cut.gap > 1e-7)
            ends.emplace_back(e, cut.gap);
          return true;
        };
        const double a = cut.open[0] ? cut.drawn[0] : last_within(mid, cut.a), b = cut.open[1] ? cut.drawn[1] : last_within(mid, cut.b);
        if (cut.one.IsNull())
        {
          if (!add(a, b, TopoDS_Vertex(), TopoDS_Vertex()))
            return false;
          continue;
        }
        bld.UpdateEdge(cut.one, cut.on_one, K.off, TopLoc_Location(), cut.gap);
        sp.AddTool(cut.one);
        const double least = 1e-6 * (cut.s1 - cut.s0);
        if (cut.past[0] && cut.s0 - a > least && !add(a, cut.s0, TopoDS_Vertex(), TopExp::FirstVertex(cut.one)))
          return false;
        if (cut.past[1] && b - cut.s1 > least && !add(cut.s1, b, TopExp::LastVertex(cut.one), TopoDS_Vertex()))
          return false;
      }
      if (std::getenv("NOSHAPE_SHELL_DEBUG"))
      {
        std::fprintf(stderr, "sheets:   ending a sheet on %zu, box %.5f..%.5f %.5f..%.5f, along %.5f..%.5f\n", all.size(), K.box[0], K.box[1], K.box[2], K.box[3], F.along.empty() ? 0 : F.along.front(), F.along.empty() ? 0 : F.along.back());
        for (const Cut2d& k : all)
        {
          const gp_Pnt2d A = k.at(k.a), M = k.at(0.5 * (k.a + k.b)), B = k.at(k.b);
          std::fprintf(stderr, "sheets:   cut %.5f %.5f, %.5f %.5f, %.5f %.5f one %d past %d %d\n", A.X(), A.Y(), M.X(), M.Y(), B.X(), B.Y(), (int)!k.one.IsNull(), (int)k.past[0], (int)k.past[1]);
        }
      }
      sp.Perform();
      if (sp.HasErrors())
        return why = "a sheet not ended", false;
      for (const auto& [e, gap] : ends)
      {
        NCollection_List<TopoDS_Shape> parts = sp.Modified(e);
        if (parts.IsEmpty())
          parts.Append(e);
        for (const TopoDS_Shape& x : parts)
        {
          bld.UpdateEdge(TopoDS::Edge(x), gap);
          for (TopExp_Explorer v(x, TopAbs_VERTEX); v.More(); v.Next())
            bld.UpdateVertex(TopoDS::Vertex(v.Current()), gap);
        }
      }
      // The piece round the face's own points.
      ShapeIMap        pieces;
      TopExp::MapShapes(sp.Shape(), TopAbs_FACE, pieces);
      std::vector<int> votes((size_t)pieces.Extent() + 1, 0);
      // (The splitter may turn them all by a whole period.)
      const double turn[2] = {K.off->IsUPeriodic() ? K.off->UPeriod() : 0, K.off->IsVPeriodic() ? K.off->VPeriod() : 0};
      std::vector<std::array<double, 4>>                    bounds((size_t)pieces.Extent() + 1);
      std::vector<std::unique_ptr<BRepTopAdaptor_FClass2d>> outlines(1);
      for (int k = 1; k <= pieces.Extent(); ++k)
        outlines.push_back(std::make_unique<BRepTopAdaptor_FClass2d>(TopoDS::Face(pieces(k)), 1e-9));
      for (int k = 1; k <= pieces.Extent(); ++k)
        BRepTools::UVBounds(TopoDS::Face(pieces(k)), bounds[(size_t)k][0], bounds[(size_t)k][1], bounds[(size_t)k][2], bounds[(size_t)k][3]);
      const auto inside = [&](int k, const gp_Pnt2d& x) {
        const auto& [u0, u1, v0, v1] = bounds[(size_t)k];
        const auto near_to = [](double y, double mid, double per) { return per > 0 ? y + per * std::round((mid - y) / per) : y; };
        return outlines[(size_t)k]->Perform(gp_Pnt2d(near_to(x.X(), 0.5 * (u0 + u1), turn[0]), near_to(x.Y(), 0.5 * (v0 + v1), turn[1]))) == TopAbs_IN;
      };
      for (int k = 1; k <= pieces.Extent(); ++k)
        for (const gp_Pnt2d& x : asked)
          votes[(size_t)k] += inside(k, x);
      std::vector<gp_Pnt2d> stay;
      for (const Cut2d& cut : all)
        stay.insert(stay.end(), cut.stay.begin(), cut.stay.end());
      const int best = (int)(std::max_element(votes.begin(), votes.end()) - votes.begin());
      if (best == 0 || votes[(size_t)best] == 0)
      {
        if (h + 1 < halves.size() || out.size() > had)
          continue;
        return why = "a sheet's own piece not found", false;
      }
      if (std::getenv("NOSHAPE_SHELL_DEBUG"))
        std::fprintf(stderr, "sheets:   ended by %zu, %d pieces, votes %d of %d\n", all.size(), pieces.Extent(), votes[(size_t)best], std::accumulate(votes.begin(), votes.end(), 0));
      // (As the sheet itself is, not as the splitter turned it: a whole period off, the fuse would mix the two.)
      // (Of a half all that is the face's: a cut may part it there.)
      for (int k = 1; k <= pieces.Extent(); ++k)
      {
        if (stay.empty() ? halves.size() == 1 ? k != best : votes[(size_t)k] * 20 <= votes[(size_t)best] : std::none_of(stay.begin(), stay.end(), [&](const gp_Pnt2d& x) { return inside(k, x); }))
          continue;
        const TopoDS_Face own = TopoDS::Face(pieces(k).Oriented(TopAbs_FORWARD));
        double u0, u1, v0, v1;
        BRepTools::UVBounds(own, u0, u1, v0, v1);
        const auto     off = [](double lo, double hi, double from, double to, double per) { return per > 0 ? per * std::round((0.5 * (from + to) - 0.5 * (lo + hi)) / per) : 0.0; };
        const gp_Vec2d by(off(u0, u1, to[0], to[1], turn[0]), off(v0, v1, to[2], to[3], turn[1]));
        ShapeIMap      es;
        TopExp::MapShapes(own, TopAbs_EDGE, es);
        for (int i = 1; i <= es.Extent() && by.Magnitude() > 0; ++i)
        {
          double                          a, b;
          const TopoDS_Edge&              e = TopoDS::Edge(es(i));
          const occ::handle<Geom2d_Curve> c = curve_in(e, own, a, b);
          if (!c.IsNull())
            bld.UpdateEdge(e, occ::down_cast<Geom2d_Curve>(c->Translated(by)), own, BRep_Tool::Tolerance(e));
        }
        out.push_back({own, K.face, outward});
      }
    }
  }
  return true;
}

// A face's normal at a parameter of its edge, out of the part (its length is the surface's own there).
gp_Vec outward_at(const TopoDS_Edge& e, const TopoDS_Face& f, double at)
{
  double a, b;
  const occ::handle<Geom2d_Curve> c = curve_in(e, f, a, b);
  const gp_Pnt2d q = c->Value(at);
  gp_Pnt p;
  gp_Vec du, dv;
  BRep_Tool::Surface(f)->D1(q.X(), q.Y(), p, du, dv);
  return f.Orientation() == TopAbs_REVERSED ? dv.Crossed(du) : du.Crossed(dv);
}

// The least and the greatest angle (degrees) between two faces' normals along their edge.
void normals_apart(const TopoDS_Edge& e, const TopoDS_Face& A, const TopoDS_Face& B, double& lo, double& hi)
{
  lo = 400, hi = -400;
  double a, b;
  BRep_Tool::Range(e, a, b);
  for (int k = 1; k < 8; ++k)
  {
    const double at = a + (b - a) * k / 8;
    const double g  = outward_at(e, A, at).Angle(outward_at(e, B, at)) * 180 / M_PI;
    lo = std::min(lo, g), hi = std::max(hi, g);
  }
}

// Whether A and B leave a crack of no width by their edge, the part all round its tip.
bool crack_between(const TopoDS_Edge& e, const TopoDS_Face& A, const TopoDS_Face& B, const TopoDS_Shape& solid, double t)
{
  double lo, hi;
  normals_apart(e, A, B, lo, hi);
  if (lo < 179.9)
    return false;
  for (TopExp_Explorer x(A, TopAbs_EDGE); x.More(); x.Next())
    if (x.Current().IsSame(e))
    {
      double a, b;
      BRep_Tool::Range(e, a, b);
      const BRepAdaptor_Curve c(e);
      gp_Pnt                  p;
      gp_Vec                  along;
      c.D1(0.5 * (a + b), p, along);
      if (along.Magnitude() < 1e-20)
        return false;
      const gp_Vec into = gp_Vec(outward_at(e, A, 0.5 * (a + b))).Crossed(along.Normalized()) * (x.Current().Orientation() == TopAbs_REVERSED ? -1 : 1);
      return BRepClass3d_SolidClassifier(solid, p.Translated(into * (-0.1 * t)), 1e-7).State() == TopAbs_IN;
    }
  return false;
}

bool smooth_somewhere(const TopoDS_Edge& e, const TopoDS_Face& A, const TopoDS_Face& B, double within)
{
  double lo, hi;
  normals_apart(e, A, B, lo, hi);
  return lo < within;
}

// A face with an edge in the parts it is cut into.
TopoDS_Face with_parts(const TopoDS_Face& f, const TopoDS_Edge& e, const std::vector<TopoDS_Edge>& parts)
{
  BRep_Builder bld;
  TopoDS_Shape out = f.Oriented(TopAbs_FORWARD).EmptyCopied();
  for (TopoDS_Iterator w(f.Oriented(TopAbs_FORWARD)); w.More(); w.Next())
  {
    TopoDS_Shape wire = w.Value().Oriented(TopAbs_FORWARD).EmptyCopied();
    for (TopoDS_Iterator x(w.Value().Oriented(TopAbs_FORWARD)); x.More(); x.Next())
    {
      if (!x.Value().IsSame(e))
      {
        bld.Add(wire, x.Value());
        continue;
      }
      const bool   back = x.Value().Orientation() == TopAbs_REVERSED;
      const size_t n    = parts.size();
      for (size_t i = 0; i < n; ++i)
        bld.Add(wire, parts[back ? n - 1 - i : i].Oriented(x.Value().Orientation()));
    }
    wire.Closed(w.Value().Closed());
    bld.Add(out, wire.Oriented(w.Value().Orientation()));
  }
  return TopoDS::Face(out.Oriented(f.Orientation()));
}

// Edges two sheets end on together that pass another two's by a hair (the folds of two fillets beside each other, a few
// um apart in height) meet it in one vertex: what would run between them is too short for an intersection to find.
void meet_at_corners(std::vector<Sheet>& sheets, double within)
{
  TopTools_IndexedDataMapOfShapeListOfShape of;
  for (const Sheet& q : sheets)
    TopExp::MapShapesAndUniqueAncestors(q.face, TopAbs_EDGE, TopAbs_FACE, of);
  struct Joint
  {
    TopoDS_Edge                                   e;
    std::vector<std::pair<double, TopoDS_Vertex>> at;
  };
  std::vector<Joint> joints;
  for (int i = 1; i <= of.Extent(); ++i)
    if (of.FindFromIndex(i).Extent() == 2 && !BRep_Tool::Degenerated(TopoDS::Edge(of.FindKey(i))))
      joints.push_back({TopoDS::Edge(of.FindKey(i).Oriented(TopAbs_FORWARD)), {}});
  std::vector<Bnd_Box> boxes(joints.size());
  for (size_t i = 0; i < joints.size(); ++i)
    BRepBndLib::Add(joints[i].e, boxes[i], false), boxes[i].Enlarge(within);
  BRep_Builder bld;
  for (size_t i = 0; i < joints.size(); ++i)
    for (size_t j = i + 1; j < joints.size(); ++j)
    {
      if (boxes[i].IsOut(boxes[j]))
        continue;
      Joint &     a = joints[i], &b = joints[j];
      const auto &fa = of.FindFromKey(a.e), &fb = of.FindFromKey(b.e);
      if (fa.First().IsSame(fb.First()) || fa.First().IsSame(fb.Last()) || fa.Last().IsSame(fb.First()) || fa.Last().IsSame(fb.Last()))
        continue;
      const BRepExtrema_DistShapeShape dd(a.e, b.e);
      if (!dd.IsDone() || dd.NbSolution() < 1 || dd.Value() > within || dd.SupportTypeShape1(1) != BRepExtrema_IsOnEdge || dd.SupportTypeShape2(1) != BRepExtrema_IsOnEdge)
        continue;
      // (Where each goes through the other's sheets, which their intersection ends on.)
      auto through = [&](const TopoDS_Edge& e, const NCollection_List<TopoDS_Shape>& others, const gp_Pnt& by, double& at, gp_Pnt& p) {
        double best = within;
        for (const TopoDS_Shape& f : others)
        {
          const BRepExtrema_DistShapeShape d2(e, f);
          for (int k = 1; d2.IsDone() && d2.Value() < 1e-6 && k <= d2.NbSolution(); ++k)
            if (const double away = d2.PointOnShape1(k).Distance(by); d2.SupportTypeShape1(k) == BRepExtrema_IsOnEdge && away < best)
              best = away, p = d2.PointOnShape1(k), d2.ParOnEdgeS1(k, at);
        }
        return best < within;
      };
      double sa, sb;
      gp_Pnt pa = dd.PointOnShape1(1), pb = dd.PointOnShape2(1);
      dd.ParOnEdgeS1(1, sa), dd.ParOnEdgeS2(1, sb);
      if (double qa, qb; dd.Value() > 1e-7)
        if (gp_Pnt x, y; through(a.e, fb, pa, qa, x) && through(b.e, fa, pb, qb, y))
          sa = qa, sb = qb, pa = x, pb = y;
      TopoDS_Vertex v;
      bld.MakeVertex(v, gp_Pnt(0.5 * (pa.XYZ() + pb.XYZ())), 0.55 * pa.Distance(pb) + std::max(BRep_Tool::Tolerance(a.e), BRep_Tool::Tolerance(b.e)) + 1e-7);
      a.at.emplace_back(sa, v), b.at.emplace_back(sb, v);
      if (std::getenv("NOSHAPE_SHELL_DEBUG"))
        std::fprintf(stderr, "sheets:   two ends %.2e m apart meet at %.4f %.4f %.4f and %.4f %.4f %.4f\n", dd.Value(), pa.X() * 1e3, pa.Y() * 1e3, pa.Z() * 1e3, pb.X() * 1e3, pb.Y() * 1e3, pb.Z() * 1e3);
    }
  for (Joint& q : joints)
  {
    if (q.at.empty())
      continue;
    std::sort(q.at.begin(), q.at.end(), [](const auto& x, const auto& y) { return x.first < y.first; });
    double s0, s1;
    BRep_Tool::Range(q.e, s0, s1);
    std::vector<TopoDS_Edge> parts;
    TopoDS_Vertex            from = TopExp::FirstVertex(q.e);
    q.at.emplace_back(s1, TopExp::LastVertex(q.e));
    for (const auto& [s, v] : q.at)
    {
      TopoDS_Edge x = TopoDS::Edge(q.e.EmptyCopied());
      bld.Range(x, s0, s);
      bld.Add(x, from.Oriented(TopAbs_FORWARD)), bld.Add(x, v.Oriented(TopAbs_REVERSED));
      parts.push_back(x);
      s0 = s, from = v;
    }
    for (Sheet& h : sheets)
    {
      bool has = false;
      for (TopExp_Explorer x(h.face, TopAbs_EDGE); x.More() && !has; x.Next())
        has = x.Current().IsSame(q.e);
      if (has)
        h.face = with_parts(h.face, q.e, parts);
    }
  }
}

// Two folding faces' sheets that meet along a corner end on one line from its one common vertex to the other, solved
// from the corner's own edge: by a fold an intersection stops short of it.
bool end_at_mitres(std::vector<Sheet>& sheets, const std::vector<Kept>& kept, std::string& why)
{
  auto of = [&](const Sheet& q) -> const Kept* {
    for (const Kept& K : kept)
      if (!q.beyond && K.folds && K.face.IsSame(q.source))
        return &K;
    return nullptr;
  };
  BRep_Builder                          bld;
  std::vector<std::vector<TopoDS_Edge>> ends(sheets.size());
  for (size_t i = 0; i < sheets.size(); ++i)
    for (size_t j = i + 1; j < sheets.size(); ++j)
    {
      const Kept *A = of(sheets[i]), *B = of(sheets[j]);
      if (A == nullptr || B == nullptr || A == B)
        continue;
      ShapeIMap va, vb, ea, eb;
      TopExp::MapShapes(sheets[i].face, TopAbs_VERTEX, va), TopExp::MapShapes(sheets[j].face, TopAbs_VERTEX, vb);
      TopExp::MapShapes(A->face, TopAbs_EDGE, ea), TopExp::MapShapes(B->face, TopAbs_EDGE, eb);
      std::vector<TopoDS_Vertex> v;
      for (int k = 1; k <= va.Extent(); ++k)
        if (vb.Contains(va(k)))
          v.push_back(TopoDS::Vertex(va(k)));
      TopoDS_Edge e;
      int         n = 0;
      for (int k = 1; k <= ea.Extent(); ++k)
        if (eb.Contains(ea(k)))
          e = TopoDS::Edge(ea(k)), ++n;
      if (v.size() != 2 || n != 1)
        continue;
      const TopoDS_Face   both[2] = {sheets[i].face, sheets[j].face};
      Weld                w;
      if (!corner_of(*A, *B, both, v.data(), w, why))
        return false;
      TopoDS_Edge  m;
      const double tol = 1.5 * w.gap + 2e-7;
      bld.MakeEdge(m, w.c3, tol);
      bld.UpdateEdge(m, w.pc[0], A->off, TopLoc_Location(), tol), bld.UpdateEdge(m, w.pc[1], B->off, TopLoc_Location(), tol);
      bld.Range(m, w.s0, w.s1);
      for (int k = 0; k < 2; ++k)
      {
        const double away = w.c3->Value(k == 0 ? w.s0 : w.s1).Distance(BRep_Tool::Pnt(v[(size_t)k]));
        if (std::getenv("NOSHAPE_SHELL_DEBUG"))
          std::fprintf(stderr, "sheets:   a corner between folds ends %.2e m off its vertex (%.1e)\n", away, BRep_Tool::Tolerance(v[(size_t)k]));
        if (std::getenv("NOSHAPE_SHELL_DEBUG"))
        {
          const gp_Pnt q = w.c3->Value(k == 0 ? w.s0 : w.s1), o = BRep_Tool::Pnt(v[(size_t)k]);
          const gp_Pnt2d a = w.pc[0]->Value(k == 0 ? w.s0 : w.s1), b = w.pc[1]->Value(k == 0 ? w.s0 : w.s1);
          std::fprintf(stderr, "sheets:     s %.6f at %.4f %.4f %.4f vertex %.4f %.4f %.4f folds %.4f %.4f sheets %zu %zu gap %.1e\n", k == 0 ? w.s0 : w.s1, q.X() * 1e3, q.Y() * 1e3, q.Z() * 1e3, o.X() * 1e3, o.Y() * 1e3, o.Z() * 1e3, kept_length(*A, a.X(), a.Y()), kept_length(*B, b.X(), b.Y()), i, j, w.gap);
        }
        bld.UpdateVertex(v[(size_t)k], away + tol);
        bld.Add(m, v[(size_t)k].Oriented(k == 0 ? TopAbs_FORWARD : TopAbs_REVERSED));
      }
      ends[i].push_back(m), ends[j].push_back(m);
    }
  for (size_t i = 0; i < sheets.size(); ++i)
  {
    if (ends[i].empty())
      continue;
    BOPAlgo_Splitter sp;
    sp.AddArgument(sheets[i].face);
    for (const TopoDS_Edge& e : ends[i])
      sp.AddTool(e);
    sp.Perform();
    if (sp.HasErrors())
      return why = "a sheet not ended at its corner", false;
    // (The part most of the face's own points are on.)
    const Kept&              K = *of(sheets[i]);
    BRepTopAdaptor_FClass2d  own(K.face, 1e-9);
    ShapeIMap                parts;
    TopExp::MapShapes(sp.Shape(), TopAbs_FACE, parts);
    double u0, u1, v0, v1;
    BRepTools::UVBounds(sheets[i].face, u0, u1, v0, v1);
    int best = 0, most = 0;
    for (int k = 1; k <= parts.Extent(); ++k)
    {
      BRepTopAdaptor_FClass2d in(TopoDS::Face(parts(k)), 1e-9);
      int                     n = 0;
      for (int a = 0; a < 16; ++a)
        for (int b = 0; b < 16; ++b)
        {
          const gp_Pnt2d x(u0 + (u1 - u0) * (a + 0.5) / 16, v0 + (v1 - v0) * (b + 0.5) / 16);
          n += own.Perform(K.own_of(x)) == TopAbs_IN && in.Perform(x) == TopAbs_IN;
        }
      if (n > most)
        most = n, best = k;
    }
    if (std::getenv("NOSHAPE_SHELL_DEBUG"))
      std::fprintf(stderr, "sheets:   sheet %zu ended at %zu corners: %d parts\n", i, ends[i].size(), parts.Extent());
    if (best == 0)
      return why = "a sheet's own part at its corners not found", false;
    sheets[i].face = TopoDS::Face(parts(best).Oriented(TopAbs_FORWARD));
  }
  return true;
}

// The fuse leaves a ball's piece the whole line of its pole, cut in parts: those past the piece's own sides go.
void without_stray_poles(const TopoDS_Face& f)
{
  std::vector<std::pair<TopoDS_Shape, TopoDS_Shape>> poles; // (wire, edge)
  Bnd_Box2d                                          sides;
  for (TopoDS_Iterator w(f, false); w.More(); w.Next())
    for (TopoDS_Iterator x(w.Value(), false); x.More(); x.Next())
    {
      if (x.Value().ShapeType() != TopAbs_EDGE)
        continue;
      const TopoDS_Edge& e = TopoDS::Edge(x.Value());
      if (BRep_Tool::Degenerated(e))
      {
        poles.emplace_back(w.Value(), e);
        continue;
      }
      double                          a, b;
      const occ::handle<Geom2d_Curve> c = curve_in(e, f, a, b);
      for (int i = 0; i <= 16 && !c.IsNull(); ++i)
        sides.Add(c->Value(a + (b - a) * i / 16));
    }
  if (poles.size() < 2 || sides.IsVoid())
    return;
  sides.Enlarge(1e-6);
  for (auto& [w, e] : poles)
  {
    double                          a, b;
    const occ::handle<Geom2d_Curve> c = curve_in(TopoDS::Edge(e), f, a, b);
    if (c.IsNull() || !sides.IsOut(c->Value(0.5 * (a + b))))
      continue;
    const bool free = w.Free();
    w.Free(true);
    BRep_Builder().Remove(w, e);
    w.Free(free);
  }
}

// How far the part turns at an edge between two faces, `part` of the way along it: the turn's sine, above 0 where it
// turns inward (more than half round).
double turn_at(const TopoDS_Edge& e, const TopoDS_Face& A, const TopoDS_Face& B, double part)
{
  if (BRep_Tool::Degenerated(e) || A.IsSame(B))
    return 0;
  gp_Vec n[2], T;
  int    w = 0;
  for (const TopoDS_Face& f : {A, B})
  {
    double a, b;
    const occ::handle<Geom2d_Curve> c = curve_in(e, f, a, b);
    if (c.IsNull())
      return 0;
    gp_Pnt2d q;
    gp_Vec2d d;
    c->D1(a + (b - a) * part, q, d);
    gp_Pnt p;
    gp_Vec du, dv;
    BRep_Tool::Surface(f)->D1(q.X(), q.Y(), p, du, dv);
    n[w] = du.Crossed(dv);
    if (n[w].Magnitude() < 1e-20)
      return 0;
    n[w].Normalize();
    if (f.Orientation() == TopAbs_REVERSED)
      n[w].Reverse();
    if (w++ == 0)
    {
      T = du * d.X() + dv * d.Y();
      for (TopExp_Explorer x(f, TopAbs_EDGE); x.More(); x.Next())
        if (x.Current().IsSame(e) && x.Current().Orientation() == TopAbs_REVERSED)
        {
          T.Reverse();
          break;
        }
    }
  }
  if (T.Magnitude() < 1e-20)
    return 0;
  return n[0].Crossed(T.Normalized()).Dot(n[1]);
}

constexpr double A_DEGREE = 0.017;

bool inward_edge(const TopoDS_Edge& e, const TopoDS_Face& A, const TopoDS_Face& B)
{
  return turn_at(e, A, B, 0.5) > A_DEGREE;
}

bool outward_edge(const TopoDS_Edge& e, const TopoDS_Face& A, const TopoDS_Face& B)
{
  for (const double at : {0.02, 0.25, 0.5, 0.75, 0.98})
    if (turn_at(e, A, B, at) > -A_DEGREE)
      return false;
  return true;
}

// A sheet runs on past its face only by an edge its offset doesn't end before: an outward corner's always does, on its
// neighbour's (`next` gives an edge's other face, null where that is taken out or folds).
void end_at_corners(Kept& K, double run, const std::function<TopoDS_Face(const TopoDS_Edge&)>& next)
{
  if (K.folds || K.opened >= 0)
    return;
  double box[4] = {K.own[0], K.own[1], K.own[2], K.own[3]};
  for (TopExp_Explorer x(K.face, TopAbs_EDGE); x.More(); x.Next())
  {
    const TopoDS_Edge& e = TopoDS::Edge(x.Current());
    const TopoDS_Face  f = next(e);
    if (!f.IsNull() && outward_edge(e, K.face, f))
      continue;
    double                          a, b;
    const occ::handle<Geom2d_Curve> c = curve_in(e, K.face, a, b);
    if (c.IsNull())
      return;
    for (int i = 0; i <= 16; ++i)
    {
      gp_Pnt2d q;
      gp_Vec2d d;
      gp_Pnt   p;
      gp_Vec   du, dv;
      c->D1(a + (b - a) * i / 16, q, d);
      K.base->D1(q.X(), q.Y(), p, du, dv);
      const gp_Vec T = (du * d.X() + dv * d.Y()) * (e.Orientation() == TopAbs_REVERSED ? -1 : 1), n = du.Crossed(dv) * (K.face.Orientation() == TopAbs_REVERSED ? -1 : 1);
      const gp_Vec out = T.Crossed(n);
      const double uu = du.SquareMagnitude(), vv = dv.SquareMagnitude(), uw = du.Dot(dv), det = uu * vv - uw * uw;
      if (out.Magnitude() < 1e-30 || det < 1e-30)
        return;
      const gp_Vec   w = out * (run / out.Magnitude());
      const double   on[2] = {(w.Dot(du) * vv - w.Dot(dv) * uw) / det, (w.Dot(dv) * uu - w.Dot(du) * uw) / det};
      const double   size[2] = {std::sqrt(uu), std::sqrt(vv)};
      for (int side = 0; side < 4; ++side)
      {
        const double to = q.Coord(side / 2 + 1) + on[side / 2], past = side % 2 == 0 ? K.own[side] - to : to - K.own[side];
        // (An edge square to the side but for a hair ends there.)
        if (past * size[side / 2] > 0.02 * run)
          box[side] = side % 2 == 0 ? std::min(box[side], to) : std::max(box[side], to);
      }
    }
  }
  for (int side = 0; side < 4; ++side)
    if (!K.closed[side / 2] && !(K.all_round && side < 2))
      K.box[side] = side % 2 == 0 ? std::max(K.box[side], box[side]) : std::min(K.box[side], box[side]);
}

} // namespace

// Where two sheets' edges pass each other closer than NEARLY without touching (faces that end at a smooth edge, at a
// corner: each at its own height), the line between is too short for the fuse to find: a vertex each, over all of it.
std::vector<TopoDS_Vertex> corners_nearly_met(const std::vector<Sheet>& sheets, const TopoDS_Shape& solid, bool dbg)
{
  constexpr double NEARLY = 2e-5;
  struct Side
  {
    TopoDS_Edge e;
    Bnd_Box     box;
    size_t      of;
  };
  std::vector<Side>           sides;
  BRepClass3d_SolidClassifier part(solid);
  // (Only the edges two sheets share: elsewhere they're only where a sheet stops, out of the way.)
  NCollection_IndexedDataMap<TopoDS_Shape, NCollection_List<TopoDS_Shape>, TopTools_ShapeMapHasher> by;
  for (const Sheet& q : sheets)
    TopExp::MapShapesAndAncestors(q.face, TopAbs_EDGE, TopAbs_FACE, by);
  for (size_t k = 0; k < sheets.size(); ++k)
  {
    ShapeIMap es;
    TopExp::MapShapes(sheets[k].face, TopAbs_EDGE, es);
    for (int i = 1; i <= es.Extent(); ++i)
    {
      const TopoDS_Edge& e = TopoDS::Edge(es.FindKey(i));
      const NCollection_List<TopoDS_Shape>& in = by.FindFromKey(e);
      if (BRep_Tool::Degenerated(e) || std::all_of(in.begin(), in.end(), [&](const TopoDS_Shape& f) { return f.IsSame(sheets[k].face); }))
        continue;
      sides.push_back({e, Bnd_Box(), k});
      BRepBndLib::Add(e, sides.back().box);
      sides.back().box.Enlarge(NEARLY / 2);
    }
  }
  struct Spot
  {
    std::vector<gp_Pnt> p;
    bool                apart = false;
  };
  std::vector<Spot> spots;
  for (size_t i = 0; i < sides.size(); ++i)
    for (size_t j = i + 1; j < sides.size(); ++j)
    {
      if (sides[i].of == sides[j].of || sides[i].e.IsSame(sides[j].e) || sides[i].box.IsOut(sides[j].box))
        continue;
      const BRepAdaptor_Curve a(sides[i].e), b(sides[j].e);
      const Extrema_ExtCC     ext(a, b);
      if (!ext.IsDone() || ext.IsParallel())
        continue;
      for (int n = 1; n <= ext.NbExt(); ++n)
      {
        const double d = std::sqrt(ext.SquareDistance(n));
        if (d > NEARLY)
          continue;
        Extrema_POnCurv x, y;
        ext.Points(n, x, y);
        auto at = std::find_if(spots.begin(), spots.end(), [&](const Spot& q) {
          return std::any_of(q.p.begin(), q.p.end(), [&](const gp_Pnt& z) { return z.Distance(x.Value()) < NEARLY || z.Distance(y.Value()) < NEARLY; });
        });
        if (at == spots.end())
          at = spots.insert(spots.end(), Spot());
        at->p.push_back(x.Value());
        at->p.push_back(y.Value());
        at->apart = at->apart || d > BRep_Tool::Tolerance(sides[i].e) + BRep_Tool::Tolerance(sides[j].e);
      }
    }
  std::vector<TopoDS_Vertex> out;
  for (const Spot& q : spots)
  {
    if (!q.apart)
      continue;
    Bnd_Box all;
    for (const gp_Pnt& p : q.p)
      all.Add(p);
    const gp_Pnt mid = all.CornerMin().Translated(gp_Vec(all.CornerMin(), all.CornerMax()) * 0.5);
    double       reach = 0;
    for (const gp_Pnt& p : q.p)
      reach = std::max(reach, p.Distance(mid));
    part.Perform(mid, 1e-9);
    if (reach > 2 * NEARLY || part.State() != TopAbs_IN)
      continue;
    if (dbg)
      std::fprintf(stderr, "sheets:   a corner nearly met at %.4f %.4f %.4f, %.1e round\n", mid.X() * 1e3, mid.Y() * 1e3, mid.Z() * 1e3, reach);
    TopoDS_Vertex v;
    BRep_Builder().MakeVertex(v, mid, reach + 1e-7);
    out.push_back(v);
  }
  return out;
}

// Sheets of one opened face, each on its own copy of the surface: both sides of the line it is opened on are one edge to
// the fuse, which keeps one curve of it on a surface.
void on_their_own(std::vector<Sheet>& sheets, const std::vector<Kept>& kept)
{
  BRep_Builder    bld;
  TopLoc_Location none;
  for (const Kept& K : kept)
  {
    if (K.opened < 0)
      continue;
    std::vector<TopoDS_Face> on;
    for (const Sheet& s : sheets)
      if (BRep_Tool::Surface(s.face) == K.off)
        on.push_back(TopoDS::Face(s.face.Oriented(TopAbs_FORWARD)));
    for (size_t k = 0; on.size() > 1 && k < on.size(); ++k)
    {
      const occ::handle<Geom_Surface> g = occ::down_cast<Geom_Surface>(K.off->Copy());
      ShapeIMap                       seen, twice;
      for (TopExp_Explorer x(on[k], TopAbs_EDGE); x.More(); x.Next())
        if (const int n = seen.Extent(); seen.Add(x.Current()) <= n)
          twice.Add(x.Current());
      for (int i = 1; i <= seen.Extent(); ++i)
      {
        const TopoDS_Edge               e = TopoDS::Edge(seen(i)), f = TopoDS::Edge(e.Oriented(TopAbs_FORWARD));
        double                          a, b;
        const occ::handle<Geom2d_Curve> c = curve_in(e, on[k], a, b);
        if (twice.Contains(e))
          bld.UpdateEdge(f, curve_in(f, on[k], a, b), curve_in(TopoDS::Edge(e.Oriented(TopAbs_REVERSED)), on[k], a, b), g, none, BRep_Tool::Tolerance(e));
        else
          bld.UpdateEdge(f, c, g, none, BRep_Tool::Tolerance(e));
      }
      bld.UpdateFace(on[k], g, none, BRep_Tool::Tolerance(on[k]));
    }
  }
}

// Where a closed edge of a face closed one way (`c`) crosses its line at `from` there.
bool crosses_at(const TopoDS_Edge& e, const Kept& K, int c, double from, double period, double& at)
{
  double                          s0, s1;
  const occ::handle<Geom2d_Curve> pc = curve_in(e, K.face, s0, s1);
  if (pc.IsNull())
    return false;
  auto side = [&](double s) { return std::remainder(pc->Value(s).Coord(c + 1) - from, period); };
  constexpr int N = 96;
  for (int i = 0; i < N; ++i)
  {
    double       a = s0 + (s1 - s0) * i / N, b = s0 + (s1 - s0) * (i + 1) / N;
    const double x = side(a), y = side(b);
    if (std::min(std::abs(x), std::abs(y)) < 1e-9 * period) // (at the edge's own ends rounding hides it)
      return at = std::abs(x) <= std::abs(y) ? a : b, true;
    if (x * y > 0 || std::abs(x - y) > 0.25 * period)
      continue;
    for (int k = 0; k < 60; ++k)
    {
      const double m = 0.5 * (a + b);
      (side(m) * x > 0 ? a : b) = m;
    }
    at = 0.5 * (a + b);
    return true;
  }
  return false;
}

// Where a closed edge of an opened face crosses the line it is opened on.
bool opened_on(const TopoDS_Edge& e, const Kept& K, double& at)
{
  return K.opened >= 0 && crosses_at(e, K, K.opened, K.from, K.period, at);
}

// Which end of a closed face a ring round it is, by the side of it the face lies on (a ring in a curved face may run far
// from end to end, so not by where one of its points is): 0 the lower, 1 the upper.
int end_at(const TopoDS_Edge& e, const Kept& K)
{
  const int         c = K.closed[0] ? 0 : 1;
  const TopoDS_Face f = TopoDS::Face(K.face.Oriented(TopAbs_FORWARD));
  double            a, b;
  const occ::handle<Geom2d_Curve> pc = curve_in(e, f, a, b);
  bool                            up = pc->Value(a).Coord(c + 1) < pc->Value(b).Coord(c + 1);
  for (TopExp_Explorer x(f, TopAbs_EDGE); x.More(); x.Next())
    if (x.Current().IsSame(e))
    {
      up = up == (x.Current().Orientation() == TopAbs_FORWARD);
      break;
    }
  // (A face lies to the left of its edges.)
  return up == (c == 0) ? 0 : 1;
}

// Two closed faces' sheets part into halves half-way round each, on their ring sometimes a hair apart (a blend's
// parameter isn't quite the cylinder's): the next one is parted where the first is.
void part_alike(std::vector<Kept>& faces, const TopTools_IndexedDataMapOfShapeListOfShape& ef)
{
  const auto        round = [](const Kept& K) { return !K.dead && K.opened < 0 && K.closed[0] != K.closed[1]; };
  std::vector<bool> done(faces.size(), false);
  for (size_t first = 0; first < faces.size(); ++first)
  {
    std::vector<size_t> next;
    if (!done[first] && round(faces[first]))
      done[first] = true, next.push_back(first);
    while (!next.empty())
    {
      const Kept& A = faces[next.back()];
      next.pop_back();
      const int ca = A.closed[0] ? 0 : 1;
      for (TopExp_Explorer x(A.face, TopAbs_EDGE); x.More(); x.Next())
      {
        const TopoDS_Edge& e = TopoDS::Edge(x.Current());
        double             at, s0, s1;
        if (BRep_Tool::Degenerated(e) || !TopExp::FirstVertex(e).IsSame(TopExp::LastVertex(e)) || ef.FindFromKey(e).Extent() != 2)
          continue;
        const TopoDS_Shape& other = ef.FindFromKey(e).First().IsSame(A.face) ? ef.FindFromKey(e).Last() : ef.FindFromKey(e).First();
        for (size_t k = 0; k < faces.size(); ++k)
        {
          Kept& B = faces[k];
          if (done[k] || !round(B) || !B.face.IsSame(other) || !smooth_somewhere(e, A.face, B.face, 8)
              || !crosses_at(e, A, ca, A.middle(), A.own[2 * ca + 1] - A.own[2 * ca], at))
            continue;
          done[k] = true, next.push_back(k);
          const gp_Pnt2d             a = curve_in(e, A.face, s0, s1)->Value(at);
          GeomAPI_ProjectPointOnSurf to(A.off->Value(a.X(), a.Y()), B.base);
          if (to.NbPoints() == 0)
            continue;
          const int c = B.closed[0] ? 0 : 1;
          double    q[2], m[2];
          to.LowerDistanceParameters(q[0], q[1]);
          m[c] = B.middle(), m[1 - c] = q[1 - c];
          const double apart = B.off->Value(m[0], m[1]).Distance(B.off->Value(q[0], q[1]));
          if (std::getenv("NOSHAPE_SHELL_DEBUG"))
            std::fprintf(stderr, "sheets:   two closed faces' halves part %.3g m apart on their ring\n", apart);
          if (apart < 1e-4 && std::abs(q[c] - m[c]) < 0.1 * (B.own[2 * c + 1] - B.own[2 * c]))
            B.parted = q[c];
        }
      }
    }
  }
}

// A sheet's pieces from the edges the fuse split it by, traced in its parameters as a flat unit square: by a fold or
// where sheets touch, the fuse's own faces lack a hole or a part. (No face where an edge has no curve on the sheet.)
bool traced(const TopoDS_Face& sheet, BOPAlgo_Builder& gf, NCollection_List<TopoDS_Shape>& out)
{
  struct Line
  {
    TopoDS_Edge           e;
    std::vector<gp_Pnt2d> p;
    int                   node[2];
    int                   side = 0; // (the sheet's own end, its inside on the left going on (1) or back (-1))
    bool                  gone = false;
  };
  double u0, u1, v0, v1;
  BRepTools::UVBounds(sheet, u0, u1, v0, v1);
  const TopoDS_Face own  = TopoDS::Face(sheet.Oriented(TopAbs_FORWARD));
  auto              path = [&](const TopoDS_Edge& e, std::vector<gp_Pnt2d>& p, bool back = false) {
    double                    a, b;
    occ::handle<Geom2d_Curve> c = curve_in(TopoDS::Edge(e.Oriented(back ? TopAbs_REVERSED : TopAbs_FORWARD)), own, a, b);
    if (c.IsNull())
    {
      double tol;
      BOPTools_AlgoTools2D::CurveOnSurface(TopoDS::Edge(e.Oriented(TopAbs_FORWARD)), own, c, a, b, tol);
    }
    if (c.IsNull())
      return false;
    constexpr int N = 96;
    for (int i = 0; i <= N; ++i)
    {
      const gp_Pnt2d q = c->Value(a + (b - a) * i / N);
      p.emplace_back((q.X() - u0) / (u1 - u0), (q.Y() - v0) / (v1 - v0));
    }
    return true;
  };
  std::vector<Line> lines;
  ShapeIMap         once;
  auto              add = [&](const TopoDS_Shape& s) {
    const TopoDS_Edge e = TopoDS::Edge(s.Oriented(TopAbs_FORWARD));
    if (once.Contains(e))
      return true;
    once.Add(e);
    if (BRep_Tool::Degenerated(e) || seam_in(e, own))
      return false;
    lines.push_back({e, {}, {-1, -1}});
    return path(e, lines.back().p);
  };
  // A part of the outline whose curve the fuse left a whole turn off, on half a surface that comes round on itself: turned
  // back. (By its points: OCCT calls an offset surface open whose ends meet.)
  auto turned_back = [&](Line& l, const std::vector<gp_Pnt2d>& all) {
    const gp_Pnt2d mid = l.p[l.p.size() / 2];
    auto           off = [&](const gp_Vec2d& turn) {
      double d = 1e300;
      for (const gp_Pnt2d& y : all)
        d = std::min(d, y.Distance(mid.Translated(turn)));
      return d;
    };
    const double here = off({0, 0});
    if (here < 0.1)
      return;
    TopLoc_Location                 at_l;
    const occ::handle<Geom_Surface> s = BRep_Tool::Surface(own, at_l);
    double                          a[2], b[2];
    s->Bounds(a[0], b[0], a[1], b[1]);
    auto point = [&](const gp_Pnt2d& q) { return s->Value(u0 + (u1 - u0) * q.X(), v0 + (v1 - v0) * q.Y()); };
    for (const int way : {0, 1})
      for (const int sign : {-1, 1})
      {
        if (b[way] - a[way] > 1e10)
          continue;
        const gp_Vec2d by   = way == 0 ? gp_Vec2d(sign * (b[0] - a[0]), 0) : gp_Vec2d(0, sign * (b[1] - a[1]));
        const gp_Vec2d turn = gp_Vec2d(by.X() / (u1 - u0), by.Y() / (v1 - v0));
        double         c0, c1;
        if (off(turn) > 0.1 * here || point(mid).Distance(point(mid.Translated(turn))) > 1e-6)
          continue;
        const occ::handle<Geom2d_Curve> c = curve_in(l.e, own, c0, c1);
        if (!c.IsNull())
          BRep_Builder().UpdateEdge(l.e, occ::down_cast<Geom2d_Curve>(c->Translated(by)), own, BRep_Tool::Tolerance(l.e));
        for (gp_Pnt2d& p : l.p)
          p.Translate(turn);
        return;
      }
  };
  for (TopExp_Explorer x(own, TopAbs_EDGE); x.More(); x.Next())
  {
    std::vector<gp_Pnt2d> all;
    const bool            back = x.Current().Orientation() == TopAbs_REVERSED;
    if (BRep_Tool::Degenerated(TopoDS::Edge(x.Current())) || !path(TopoDS::Edge(x.Current()), all, back))
      return false;
    // (All the edge came to: what the fuse's faces lost of it, its history leaves out.)
    NCollection_List<TopoDS_Shape> parts = gf.Modified(x.Current());
    if (const NCollection_List<TopoDS_Shape>* const im = gf.Images().Seek(x.Current()); im != nullptr && im->Extent() > parts.Extent())
      parts = *im;
    if (parts.IsEmpty())
      parts.Append(x.Current());
    for (const TopoDS_Shape& s : parts)
    {
      const size_t n = lines.size();
      // (Where the sheet comes back to itself on it: each way its own line.)
      if (seam_in(TopoDS::Edge(s), own))
      {
        once.Add(s.Oriented(TopAbs_FORWARD));
        std::vector<gp_Pnt2d> p[2];
        if (!path(TopoDS::Edge(s), p[0]) || !path(TopoDS::Edge(s), p[1], true))
          return false;
        double off[2] = {1e300, 1e300};
        for (int w = 0; w < 2; ++w)
          for (const gp_Pnt2d& y : all)
            off[w] = std::min(off[w], y.Distance(p[w][p[w].size() / 2]));
        lines.push_back({TopoDS::Edge(s.Oriented(TopAbs_FORWARD)), p[off[0] < off[1] ? 0 : 1], {-1, -1}});
      }
      else if (!add(s))
        return false;
      if (lines.size() == n)
        continue;
      if (!seam_in(TopoDS::Edge(s), own))
        turned_back(lines.back(), all);
      Line&          l = lines.back();
      const gp_Pnt2d q = l.p[l.p.size() / 2];
      size_t         k = 0;
      for (size_t i = 0; i < all.size(); ++i)
        if (all[i].SquareDistance(q) < all[k].SquareDistance(q))
          k = i;
      const gp_Vec2d along(all[k > 0 ? k - 1 : 0], all[std::min(k + 1, all.size() - 1)]), mine(l.p[l.p.size() / 2 - 1], l.p[l.p.size() / 2 + 1]);
      l.side = (along.Dot(mine) > 0) == (x.Current().Orientation() == TopAbs_FORWARD) ? 1 : -1;
    }
  }
  BOPDS_DS& ds = *gf.PDS();
  const int at = ds.Index(sheet);
  if (at < 0 || !ds.HasFaceInfo(at))
    return false;
  const BOPDS_FaceInfo& info = ds.FaceInfo(at);
  for (const auto* m : {&info.PaveBlocksIn(), &info.PaveBlocksSc()})
    for (int i = 1; i <= m->Extent(); ++i)
      if (const int e = (*m)(i)->Edge(); e >= 0 && !add(ds.Shape(e)))
        return false;
  // Where they meet: at one vertex, in one place on the sheet.
  struct Node
  {
    int      v;
    gp_Pnt2d p;
  };
  std::vector<Node> nodes;
  ShapeIMap         tops;
  for (Line& l : lines)
    for (int w = 0; w < 2; ++w)
    {
      const int      v = tops.Add(w == 0 ? TopExp::FirstVertex(l.e) : TopExp::LastVertex(l.e));
      const gp_Pnt2d p = w == 0 ? l.p.front() : l.p.back();
      double         best = 2e-2;
      for (size_t n = 0; n < nodes.size(); ++n)
        if (nodes[n].v == v && nodes[n].p.Distance(p) < best)
          best = nodes[n].p.Distance(p), l.node[w] = (int)n;
      if (l.node[w] < 0)
        l.node[w] = (int)nodes.size(), nodes.push_back({v, p});
    }
  struct Loop
  {
    std::vector<int> halves; // (2 k: line k on, 2 k + 1: back)
    double           area = 0;
  };
  std::vector<Loop> loops;
  auto              point = [&](int h, size_t i) -> const gp_Pnt2d& { return lines[(size_t)h / 2].p[h % 2 == 0 ? i : lines[(size_t)h / 2].p.size() - 1 - i]; };
  for (bool again = true; again;)
  {
    again = false;
    // (What ends in the sheet's middle bounds nothing.)
    std::vector<std::vector<int>> from(nodes.size());
    for (bool more = true; more;)
    {
      more = false;
      for (std::vector<int>& f : from)
        f.clear();
      for (size_t k = 0; k < lines.size(); ++k)
        if (!lines[k].gone)
          from[(size_t)lines[k].node[0]].push_back(2 * (int)k), from[(size_t)lines[k].node[1]].push_back(2 * (int)k + 1);
      for (const std::vector<int>& f : from)
        if (f.size() == 1)
        {
          const Line& l = lines[(size_t)f[0] / 2];
          if (l.side != 0 && std::getenv("NOSHAPE_SHELL_DEBUG"))
          {
            const Node&  n = nodes[(size_t)l.node[f[0] % 2]];
            const gp_Pnt q = BRep_Tool::Pnt(TopoDS::Vertex(tops(n.v)));
            std::fprintf(stderr, "sheets:     outline open at %.5f %.5f (vertex %d tol %.1e, %.4f %.4f %.4f), its line from %.5f %.5f, length %.2e;", n.p.X(), n.p.Y(), n.v, BRep_Tool::Tolerance(TopoDS::Vertex(tops(n.v))), q.X() * 1e3, q.Y() * 1e3, q.Z() * 1e3, l.p[f[0] % 2 == 0 ? l.p.size() - 1 : 0].X(), l.p[f[0] % 2 == 0 ? l.p.size() - 1 : 0].Y(), BRep_Tool::Pnt(TopExp::FirstVertex(l.e)).Distance(BRep_Tool::Pnt(TopExp::LastVertex(l.e))));
            for (const Node& o : nodes)
              if (&o != &n && (o.v == n.v || o.p.Distance(n.p) < 5e-3))
                std::fprintf(stderr, " also %.5f %.5f v%d d %.1e", o.p.X(), o.p.Y(), o.v, BRep_Tool::Pnt(TopoDS::Vertex(tops(o.v))).Distance(q));
            std::fprintf(stderr, "\n");
          }
          lines[(size_t)f[0] / 2].gone = more = true;
        }
    }
    // The lines round each node by where they cross a circle all of them reach.
    std::vector<int> next(2 * lines.size(), -1);
    for (const std::vector<int>& f : from)
    {
      double r = 1e300;
      for (const int h : f)
      {
        double far_off = 0;
        for (size_t i = 1; i < lines[(size_t)h / 2].p.size(); ++i)
          far_off = std::max(far_off, point(h, 0).Distance(point(h, i)));
        r = std::min(r, 0.4 * far_off);
      }
      std::vector<std::pair<double, int>> round;
      for (const int h : f)
      {
        size_t i = 1;
        while (i + 1 < lines[(size_t)h / 2].p.size() && point(h, 0).Distance(point(h, i)) < r)
          ++i;
        const gp_Pnt2d &o = point(h, 0), &p = point(h, i - 1), &q = point(h, i);
        const double    a = o.Distance(p), b = o.Distance(q), s = b > a ? std::clamp((r - a) / (b - a), 0.0, 1.0) : 1;
        round.push_back({std::atan2(p.Y() + (q.Y() - p.Y()) * s - o.Y(), p.X() + (q.X() - p.X()) * s - o.X()), h});
      }
      std::sort(round.begin(), round.end());
      for (size_t i = 0; i < round.size(); ++i)
        next[(size_t)(round[i].second ^ 1)] = round[(i + round.size() - 1) % round.size()].second;
    }
    loops.clear();
    std::vector<int> loop_of(next.size(), -1);
    for (size_t h = 0; h < next.size(); ++h)
    {
      if (next[h] < 0 || loop_of[h] >= 0)
        continue;
      Loop l;
      for (int g = (int)h; loop_of[(size_t)g] < 0; g = next[(size_t)g])
      {
        loop_of[(size_t)g] = (int)loops.size(), l.halves.push_back(g);
        for (size_t i = 0; i + 1 < lines[(size_t)g / 2].p.size(); ++i)
          l.area += 0.5 * (point(g, i).X() * point(g, i + 1).Y() - point(g, i + 1).X() * point(g, i).Y());
      }
      loops.push_back(l);
    }
    // (A line with one piece on both its sides bounds nothing either.)
    for (size_t k = 0; k < lines.size(); ++k)
      if (!lines[k].gone && loop_of[2 * k] == loop_of[2 * k + 1])
        lines[k].gone = again = true;
  }
  auto holds = [&](const Loop& l, const gp_Pnt2d& q) {
    bool in = false;
    for (const int h : l.halves)
      for (size_t i = 0; i + 1 < lines[(size_t)h / 2].p.size(); ++i)
      {
        const gp_Pnt2d &a = point(h, i), &b = point(h, i + 1);
        if ((a.Y() > q.Y()) != (b.Y() > q.Y()) && q.X() < a.X() + (b.X() - a.X()) * (q.Y() - a.Y()) / (b.Y() - a.Y()))
          in = !in;
      }
    return in;
  };
  // Each loop to the left of its lines a piece, less the loops inside it that others are joined by.
  std::vector<std::vector<size_t>> of(loops.size());
  for (size_t k = 0; k < loops.size(); ++k)
  {
    if (loops[k].area >= 0)
      continue;
    size_t in = loops.size();
    for (size_t j = 0; j < loops.size(); ++j)
      if (loops[j].area > -loops[k].area && (in == loops.size() || loops[j].area < loops[in].area) && holds(loops[j], point(loops[k].halves[0], lines[0].p.size() / 2)))
        in = j;
    if (in < loops.size())
      of[in].push_back(k);
  }
  BRep_Builder    bld;
  TopLoc_Location at_l;
  const auto      on = BRep_Tool::Surface(own, at_l);
  for (size_t k = 0; k < loops.size(); ++k)
  {
    if (loops[k].area <= 0 || std::any_of(loops[k].halves.begin(), loops[k].halves.end(), [&](int h) { return lines[(size_t)h / 2].side == (h % 2 == 0 ? -1 : 1); }))
      continue;
    TopoDS_Face f;
    bld.MakeFace(f, on, at_l, BRep_Tool::Tolerance(own));
    std::vector<size_t> wires = of[k];
    wires.insert(wires.begin(), k);
    for (const size_t j : wires)
    {
      TopoDS_Wire w;
      bld.MakeWire(w);
      for (const int h : loops[j].halves)
        bld.Add(w, lines[(size_t)h / 2].e.Oriented(h % 2 == 0 ? TopAbs_FORWARD : TopAbs_REVERSED));
      w.Closed(true);
      bld.Add(f, w);
    }
    out.Append(f.Oriented(sheet.Orientation()));
  }
  return !out.IsEmpty();
}

// Whether points lie on a face, asked by several threads at once: OCCT's own test keeps the outline it last read, so each takes one.
class OnFace
{
public:
  explicit OnFace(const TopoDS_Face& f)
      : face(f)
  {
    idle.push_back(std::make_unique<BRepTopAdaptor_FClass2d>(f, 1e-9));
  }

  TopAbs_State Perform(const gp_Pnt2d& q) const
  {
    std::unique_ptr<BRepTopAdaptor_FClass2d> one;
    {
      const std::lock_guard<std::mutex> hold(lock);
      if (!idle.empty())
        one = std::move(idle.back()), idle.pop_back();
    }
    if (!one)
      one = std::make_unique<BRepTopAdaptor_FClass2d>(face, 1e-9);
    const TopAbs_State                at = one->Perform(q);
    const std::lock_guard<std::mutex> hold(lock);
    idle.push_back(std::move(one));
    return at;
  }

private:
  TopoDS_Face                                                   face;
  mutable std::mutex                                            lock;
  mutable std::vector<std::unique_ptr<BRepTopAdaptor_FClass2d>> idle;
};

// Points all over a freeform face: where a distance to it starts from (OCCT's own search passes over the nearest spot).
struct Spread
{
  TopoDS_Face                              face;
  BRepAdaptor_Surface                      on;
  std::unique_ptr<OnFace>                  in;
  std::vector<std::pair<gp_Pnt, gp_Pnt2d>> at;
  std::vector<std::pair<gp_XYZ, gp_XYZ>>   rim;     // (the outline in chords of any but a free-form face)
  double                                   sag = 0; // (how far it leaves them at most)

  explicit Spread(const TopoDS_Face& f)
      : face(f)
  {
    on.Initialize(f);
    if (on.GetType() <= GeomAbs_Sphere || (on.GetType() == GeomAbs_Torus && on.Torus().MinorRadius() < on.Torus().MajorRadius()))
      outline();
    at_least(gp_Pnt()); // (a moved face's adaptor makes its moved surface on its first read, no lock: before the threads share it)
    if (on.GetType() != GeomAbs_BSplineSurface && on.GetType() != GeomAbs_BezierSurface && on.GetType() != GeomAbs_OffsetSurface && on.GetType() != GeomAbs_OtherSurface
        && on.GetType() != GeomAbs_SurfaceOfExtrusion && on.GetType() != GeomAbs_SurfaceOfRevolution)
      return;
    in = std::make_unique<OnFace>(f);
    double u0, u1, v0, v1;
    BRepTools::UVBounds(f, u0, u1, v0, v1);
    constexpr int N = 48;
    for (int i = 0; i < N * N; ++i)
    {
      const gp_Pnt2d q(u0 + (u1 - u0) * (i % N + 0.5) / N, v0 + (v1 - v0) * (i / N + 0.5) / N);
      if (in->Perform(q) != TopAbs_OUT)
        at.emplace_back(on.Value(q.X(), q.Y()), q);
    }
  }

  void outline()
  {
    for (TopExp_Explorer x(face, TopAbs_EDGE); x.More(); x.Next())
    {
      const TopoDS_Edge& e = TopoDS::Edge(x.Current());
      if (BRep_Tool::Degenerated(e))
        continue;
      const BRepAdaptor_Curve c(e);
      const int               n = c.GetType() == GeomAbs_Line ? 1 : 32;
      const double            a = c.FirstParameter(), d = (c.LastParameter() - a) / n;
      double                  off = 0;
      for (int i = 0; i < n; ++i)
      {
        const gp_XYZ p = c.Value(a + d * i).XYZ(), q = c.Value(a + d * (i + 1)).XYZ();
        rim.emplace_back(p, q);
        for (int k = 1; k < 4 && n > 1; ++k)
          off = std::max(off, std::sqrt(chord2(c.Value(a + d * (i + 0.25 * k)).XYZ(), p, q)));
      }
      sag = std::max(sag, 2 * off + BRep_Tool::Tolerance(e));
    }
    in = std::make_unique<OnFace>(face);
  }

  static double chord2(const gp_XYZ& p, const gp_XYZ& a, const gp_XYZ& b)
  {
    const gp_XYZ d = b - a, w = p - a;
    const double l = d.SquareModulus(), s = l > 0 ? std::clamp(w.Dot(d) / l, 0.0, 1.0) : 0;
    return (w - d * s).SquareModulus();
  }

  bool rim_within(const gp_Pnt& p, double d) const
  {
    return std::any_of(rim.begin(), rim.end(), [&](const auto& c) { return chord2(p.XYZ(), c.first, c.second) <= (d + sag) * (d + sag); });
  }

  // The foot straight below a point on the whole surface (a cone's on its other half too): nowhere else can it be nearest but on
  // the outline. None on an axis or in the middle of a ball or tube, where all round is.
  int feet(const gp_Pnt& p, gp_Pnt2d (&at_)[2]) const
  {
    double u, v;
    if (on.GetType() == GeomAbs_Plane)
      return ElSLib::Parameters(on.Plane(), p, u, v), at_[0] = {u, v}, 1;
    if (on.GetType() == GeomAbs_Sphere)
    {
      if (gp_Lin(on.Sphere().Position().Axis()).Distance(p) < 1e-7)
        return 0;
      return ElSLib::Parameters(on.Sphere(), p, u, v), at_[0] = {u, v}, 1;
    }
    if (on.GetType() == GeomAbs_Torus)
    {
      const auto [z, r] = across(on.Torus().Position(), p);
      if (r < 1e-7 || std::hypot(r - on.Torus().MajorRadius(), z) < 1e-7)
        return 0;
      return ElSLib::Parameters(on.Torus(), p, u, v), at_[0] = {u, v}, 1;
    }
    if (gp_Lin(on.GetType() == GeomAbs_Cylinder ? on.Cylinder().Axis() : on.Cone().Axis()).Distance(p) < 1e-7)
      return 0;
    if (on.GetType() == GeomAbs_Cylinder)
      return ElSLib::Parameters(on.Cylinder(), p, u, v), at_[0] = {u, v}, 1;
    const gp_Cone  c = on.Cone();
    const gp_Vec   w(c.Location(), p);
    const double   x = w.Dot(gp_Vec(c.XAxis().Direction())), y = w.Dot(gp_Vec(c.YAxis().Direction())), z = w.Dot(gp_Vec(c.Axis().Direction())), a = std::atan2(y, x);
    const double   cs = std::cos(c.SemiAngle()), sn = std::sin(c.SemiAngle()), away = std::hypot(x, y);
    at_[0] = {a, (away - c.RefRadius()) * sn + z * cs}, at_[1] = {a + M_PI, (-away - c.RefRadius()) * sn + z * cs};
    return 2;
  }

  // Whether the face is surely further from a point than `enough`: its whole surface is, or the foot there lies off the face and
  // its outline is. (OCCT's distance between shapes takes some 100 times as long.)
  bool further(const gp_Pnt& p, double enough) const
  {
    if (at_least(p) > enough)
      return true;
    gp_Pnt2d  foot[2];
    const int n = rim.empty() ? 0 : feet(p, foot);
    return n > 0 && std::all_of(foot, foot + n, [&](const gp_Pnt2d& q) { return in->Perform(q) == TopAbs_OUT; }) && !rim_within(p, enough);
  }

  // How far a point is that the face lies straight below, well off its outline, and whether on the face's outer side; none where it
  // doesn't, or where the point is all but on it. (No cone, which may have two such.)
  std::optional<std::pair<double, bool>> straight(const gp_Pnt& p, double t) const
  {
    gp_Pnt2d     foot[2];
    const double d = at_least(p);
    if (d <= 1e-3 * t || rim.empty() || on.GetType() == GeomAbs_Cone || feet(p, foot) != 1 || in->Perform(foot[0]) != TopAbs_IN)
      return {};
    gp_Pnt q;
    gp_Vec du, dv;
    on.D1(foot[0].X(), foot[0].Y(), q, du, dv);
    if (rim_within(q, 1e-6))
      return {};
    return std::make_pair(d, (face.Orientation() == TopAbs_REVERSED ? dv.Crossed(du) : du.Crossed(dv)).Dot(gp_Vec(q, p)) > 0);
  }

  // The point of its whole surface that the face has straight below one (`straight`).
  gp_Pnt below(const gp_Pnt& p) const
  {
    gp_Pnt2d foot[2];
    return feet(p, foot) > 0 ? on.Value(foot[0].X(), foot[0].Y()) : p;
  }

  // Whether a point is on a plane's or cylinder's outer side by all of the face within `enough` of it: never `on_its_side`.
  bool behind(const gp_Pnt& p, double enough) const
  {
    const bool back = face.Orientation() == TopAbs_REVERSED;
    if (on.GetType() == GeomAbs_Plane)
    {
      const gp_Ax3 a = on.Plane().Position();
      const double  h = gp_Vec(a.Location(), p).Dot(gp_Vec(a.Direction()));
      return (back == a.Direct() ? -h : h) > 0.02 * enough;
    }
    if (on.GetType() != GeomAbs_Cylinder)
      return false;
    const double R = on.Cylinder().Radius(), r = gp_Lin(on.Cylinder().Axis()).Distance(p);
    return (back == on.Cylinder().Position().Direct() ? R - r : (r * r - R * R - enough * enough) / (2 * R)) > 0.02 * enough;
  }

  // How far along an axis a point is, and from it.
  static std::pair<double, double> across(const gp_Ax3& a, const gp_Pnt& p) { return {gp_Vec(a.Location(), p).Dot(gp_Vec(a.Direction())), gp_Lin(a.Axis()).Distance(p)}; }

  // No less than this far from the face: from its whole plane, cylinder, cone, sphere or torus.
  double at_least(const gp_Pnt& p) const
  {
    switch (on.GetType())
    {
      case GeomAbs_Plane:
        return on.Plane().Distance(p);
      case GeomAbs_Cylinder:
        return std::abs(across(on.Cylinder().Position(), p).second - on.Cylinder().Radius());
      case GeomAbs_Cone: {
        const auto [z, r] = across(on.Cone().Position(), p);
        const double R = on.Cone().RefRadius(), c = std::cos(on.Cone().SemiAngle()), s = std::sin(on.Cone().SemiAngle());
        return std::min(std::abs((r - R) * c - z * s), std::abs((r + R) * c + z * s));
      }
      case GeomAbs_Sphere:
        return std::abs(on.Sphere().Location().Distance(p) - on.Sphere().Radius());
      case GeomAbs_Torus: {
        const auto [z, r] = across(on.Torus().Position(), p);
        return std::abs(std::hypot(r - on.Torus().MajorRadius(), z) - on.Torus().MinorRadius());
      }
      default:
        return 0;
    }
  }

  // (With `facing`, only where the point is on the face's inner side.)
  double from(const gp_Pnt& p, bool facing = false) const
  {
    const auto by = std::min_element(at.begin(), at.end(), [&](const auto& a, const auto& b) { return a.first.SquareDistance(p) < b.first.SquareDistance(p); });
    if (by == at.end())
      return 1e300;
    double least = by->first.Distance(p);
    // (Its own adaptor: a free-form one keeps the span it last read, which the threads would overwrite for one another.)
    const BRepAdaptor_Surface own(face);
    if (facing)
    {
      gp_Pnt q;
      gp_Vec du, dv;
      own.D1(by->second.X(), by->second.Y(), q, du, dv);
      if ((face.Orientation() == TopAbs_REVERSED ? dv.Crossed(du) : du.Crossed(dv)).Dot(gp_Vec(q, p)) > 0)
        return 1e300;
    }
    Extrema_GenLocateExtPS    foot(own);
    foot.Perform(p, by->second.X(), by->second.Y(), true);
    if (!foot.IsDone())
      return least;
    double u, v;
    foot.Point().Parameter(u, v);
    return in->Perform(gp_Pnt2d(u, v)) != TopAbs_OUT ? std::min(least, std::sqrt(foot.SquareDistance())) : least;
  }
};

using Spreads = std::vector<std::unique_ptr<Spread>>;

// Points by where they are, in cubes.
struct Cloud
{
  struct Mix
  {
    size_t operator()(const std::array<int, 3>& c) const { return ((size_t)c[0] * 73856093u) ^ ((size_t)c[1] * 19349663u) ^ ((size_t)c[2] * 83492791u); }
  };
  struct Cube
  {
    std::array<int, 3>                  at;
    std::vector<std::pair<gp_XYZ, int>> in;          // (the points beside their numbers: read in a row)
    std::array<int, 27>                 around = {}; // (the cubes beside it, own first, -1 none; once `looked`)
    bool                                looked = false;
  };
  double                                       size;
  std::unordered_map<std::array<int, 3>, int, Mix> which; // (a cube's place in `cubes`)
  std::vector<Cube>                            cubes;
  std::vector<gp_Pnt>                          at;
  std::vector<gp_XYZ>                          ways; // (which side of each point counts; none: both)
  std::vector<int>                             grid; // (`which` as a plain box of places from `low` on, once settled)
  std::array<int, 3>                           low = {}, wide = {};

  explicit Cloud(double s)
      : size(s)
  {
  }

  std::array<int, 3> cube(const gp_Pnt& p) const { return {(int)std::floor(p.X() / size), (int)std::floor(p.Y() / size), (int)std::floor(p.Z() / size)}; }
  int                find(const std::array<int, 3>& c) const
  {
    if (!grid.empty())
    {
      const int i = c[0] - low[0], j = c[1] - low[1], k = c[2] - low[2];
      return i < 0 || j < 0 || k < 0 || i >= wide[0] || j >= wide[1] || k >= wide[2] ? -1 : grid[((size_t)k * (size_t)wide[1] + (size_t)j) * (size_t)wide[0] + (size_t)i];
    }
    const auto x = which.find(c);
    return x == which.end() ? -1 : x->second;
  }
  void add(const gp_Pnt& p)
  {
    const auto [x, fresh] = which.try_emplace(cube(p), (int)cubes.size());
    if (fresh)
      cubes.push_back({x->first, {}});
    cubes[(size_t)x->second].in.emplace_back(p.XYZ(), (int)at.size()), at.push_back(p);
  }
  // No more points come: a cube is found by its place alone, a fifth of the time a slow Shell's walls took (not where the
  // box round them holds millions).
  void settle()
  {
    if (cubes.empty())
      return;
    std::array<int, 3> high = low = cubes[0].at;
    for (const Cube& c : cubes)
      for (size_t k = 0; k < 3; ++k)
        low[k] = std::min(low[k], c.at[k]), high[k] = std::max(high[k], c.at[k]);
    double room = 1;
    for (size_t k = 0; k < 3; ++k)
      wide[k] = high[k] - low[k] + 1, room *= wide[k];
    if (room > 4e6)
      return;
    std::vector<int> places((size_t)room, -1);
    for (size_t n = 0; n < cubes.size(); ++n)
    {
      const std::array<int, 3>& c = cubes[n].at;
      places[((size_t)(c[2] - low[2]) * (size_t)wide[1] + (size_t)(c[1] - low[1])) * (size_t)wide[0] + (size_t)(c[0] - low[0])] = (int)n;
    }
    grid = std::move(places);
  }
  // The way to a cube's i-th neighbour (0..26, itself first).
  static std::array<int, 3> way(int i) { return i = (i + 13) % 27, std::array<int, 3>{i % 3 - 1, i / 3 % 3 - 1, i / 9 - 1}; }
  // Whether any of the cube that way from p's, c, is within a cube's size of p.
  bool reaches(const gp_Pnt& p, const std::array<int, 3>& c, const std::array<int, 3>& d) const
  {
    double off = 0;
    for (int k = 0; k < 3; ++k)
      if (const double in = p.Coord(k + 1) - c[(size_t)k] * size; d[(size_t)k] != 0)
        off += d[(size_t)k] < 0 ? in * in : (size - in) * (size - in);
    return off < size * size;
  }
  // Whether a point lies within a cube's size of p.
  bool any(const gp_Pnt& p) const
  {
    // (First the one that was there for the point asked about before, mostly beside this one.)
    static thread_local size_t last = 0;
    if (last < at.size())
      if (const gp_XYZ w = p.XYZ() - at[last].XYZ(); w.SquareModulus() < size * size && (ways.empty() || w.Dot(ways[last]) > -0.1 * size))
        return true;
    const std::array<int, 3> c = cube(p);
    for (int i = 0; i < 27; ++i)
      if (const std::array<int, 3> d = way(i); reaches(p, c, d))
        if (const int k = find({c[0] + d[0], c[1] + d[1], c[2] + d[2]}); k >= 0)
          for (const auto& x : cubes[(size_t)k].in)
            if (const gp_XYZ w = p.XYZ() - x.first; w.SquareModulus() < size * size && (ways.empty() || w.Dot(ways[(size_t)x.second]) > -0.1 * size))
              return last = (size_t)x.second, true;
    return false;
  }
  // Takes the points within a cube's size of point i out of the cubes, into `out`.
  void move_near(int i, std::vector<int>& out)
  {
    const gp_Pnt p    = at[(size_t)i];
    Cube&        mine = cubes[(size_t)find(cube(p))];
    for (int k = 0; k < 27 && !mine.looked; ++k)
      if (const std::array<int, 3> d = way(k); true)
        mine.around[(size_t)k] = find({mine.at[0] + d[0], mine.at[1] + d[1], mine.at[2] + d[2]});
    mine.looked = true;
    for (int k = 0; k < 27; ++k)
    {
      if (mine.around[(size_t)k] < 0)
        continue;
      std::vector<std::pair<gp_XYZ, int>>& in = cubes[(size_t)mine.around[(size_t)k]].in;
      if (in.empty() || !reaches(p, mine.at, way(k)))
        continue;
      for (size_t j = 0; j < in.size();)
      {
        if ((in[j].first - p.XYZ()).SquareModulus() >= size * size)
        {
          ++j;
          continue;
        }
        out.push_back(in[j].second);
        in[j] = in.back();
        in.pop_back();
      }
    }
  }
};

// Which of a face's nu x nv cells lie by its edges.
std::vector<char> cells_by_edges(const TopoDS_Face& f, int nu, int nv)
{
  double u0, u1, v0, v1;
  BRepTools::UVBounds(f, u0, u1, v0, v1);
  const double      du = (u1 - u0) / nu, dv = (v1 - v0) / nv;
  std::vector<char> by_edge((size_t)(nu * nv), 0);
  const auto        mark = [&](const gp_Pnt2d& q) {
    const int i = (int)std::floor((q.X() - u0) / du), j = (int)std::floor((q.Y() - v0) / dv);
    for (int y = std::max(0, j - 1); y <= std::min(nv - 1, j + 1); ++y)
      for (int x = std::max(0, i - 1); x <= std::min(nu - 1, i + 1); ++x)
        by_edge[(size_t)(y * nu + x)] = 1;
  };
  for (TopExp_Explorer x(f, TopAbs_EDGE); x.More(); x.Next())
  {
    double                          a, b;
    const occ::handle<Geom2d_Curve> c = curve_in(TopoDS::Edge(x.Current()), f, a, b);
    if (c.IsNull())
      return std::vector<char>((size_t)(nu * nv), 1);
    // (Steps under a cell, halved where the curve goes quicker.)
    std::vector<std::pair<double, gp_Pnt2d>> ahead;
    double                                   w = a;
    gp_Pnt2d                                 q = c->Value(a);
    mark(q);
    for (int k = 16; k > 0; --k)
      ahead.emplace_back(a + (b - a) * k / 16, c->Value(a + (b - a) * k / 16));
    while (!ahead.empty())
    {
      const auto [w1, q1] = ahead.back();
      if ((std::abs(q1.X() - q.X()) > du || std::abs(q1.Y() - q.Y()) > dv) && w1 - w > 1e-9 * (b - a))
      {
        ahead.emplace_back(0.5 * (w + w1), c->Value(0.5 * (w + w1)));
        continue;
      }
      ahead.pop_back(), w = w1, q = q1;
      mark(q);
    }
  }
  return by_edge;
}

// The middles of the cells of rows j0..j1 that lie in the face. (Only by its edges is each one asked for: between them a
// row's neighbours are in it or not alike, a tenth of the time.)
std::vector<std::pair<gp_Pnt2d, bool>> net_in(const TopoDS_Face& f, int nu, int nv, const std::vector<char>& by_edge, int j0, int j1)
{
  double u0, u1, v0, v1;
  BRepTools::UVBounds(f, u0, u1, v0, v1);
  const double            du = (u1 - u0) / nu, dv = (v1 - v0) / nv;
  BRepTopAdaptor_FClass2d in(f, 1e-9);
  std::vector<std::pair<gp_Pnt2d, bool>> out;
  for (int j = j0; j < j1; ++j)
  {
    int was = -1; // (the last one's away from the edges)
    for (int i = 0; i < nu; ++i)
    {
      const gp_Pnt2d q(u0 + du * (i + 0.5), v0 + dv * (j + 0.5));
      const bool     asked = by_edge[(size_t)(j * nu + i)];
      if (asked || was < 0)
        was = in.Perform(q) != TopAbs_OUT;
      if (was)
        out.emplace_back(q, i % 2 == 0 && j % 2 == 0);
      if (asked)
        was = -1;
    }
  }
  return out;
}

// Leaves out of the wall each solid with no piece of a kept face: every point of a wall reaches its face through the wall.
static void drop_loose(TopoDS_Shape& wall, const std::vector<Kept>& kept, const occ::handle<BRepTools_History>& history)
{
  ShapeIMap held;
  for (const Kept& K : kept)
  {
    held.Add(K.face);
    for (const TopoDS_Shape& f : history->Modified(K.face))
      held.Add(f);
  }
  std::vector<TopoDS_Shape> stay;
  int                       solids = 0;
  for (TopExp_Explorer s(wall, TopAbs_SOLID); s.More(); s.Next(), ++solids)
    for (TopExp_Explorer f(s.Current(), TopAbs_FACE); f.More(); f.Next())
      if (held.Contains(f.Current()))
      {
        stay.push_back(s.Current());
        break;
      }
  if (stay.empty() || (int)stay.size() == solids)
    return;
  if (stay.size() == 1)
  {
    wall = stay[0];
    return;
  }
  TopoDS_Compound all;
  BRep_Builder    b;
  b.MakeCompound(all);
  for (const TopoDS_Shape& s : stay)
    b.Add(all, s);
  wall = all;
}

// Whether the solid is the space around a part, for an outward Shell: a removed face of a box far from every kept one.
bool space_around_walls(const std::vector<Kept>& kept, const std::vector<TopoDS_Shape>& removed, double t)
{
  Bnd_Box hull;
  for (const Kept& K : kept)
    BRepBndLib::Add(K.face, hull, false);
  return !hull.IsVoid() && std::any_of(removed.begin(), removed.end(), [&](const TopoDS_Shape& f) {
    Bnd_Box b;
    BRepBndLib::Add(f, b, false);
    return !b.IsVoid() && b.Distance(hull) > 6 * t;
  });
}

// Marks the kept faces whose offset bounds no hollow: it lies nearer than the wall to some kept face, or in a sliver sealed
// off from the removed faces, which stays solid. (On points a tenth of the wall apart.)
void mark_dead(std::vector<Kept>& kept, const std::vector<TopoDS_Shape>& removed, double t)
{
  const bool dbg  = std::getenv("NOSHAPE_SHELL_DEBUG") != nullptr;
  auto       from = std::chrono::steady_clock::now();
  const auto lap  = [&](const char* what) {
    const auto now = std::chrono::steady_clock::now();
    if (dbg)
      std::fprintf(stderr, "sheets:   dead: %s %.1f ms\n", what, std::chrono::duration<double, std::milli>(now - from).count());
    from = now;
  };
  // (Each face's points on all threads, its steps counted first.)
  struct Point
  {
    gp_Pnt p;
    gp_Vec n;
    bool   first; // (one in four, evenly)
  };
  const auto net = [t](const std::vector<TopoDS_Face>& of) {
    std::vector<std::vector<Point>> out(of.size());
    std::vector<std::array<int, 2>> by(of.size(), {0, 0});
    for (size_t k = 0; k < of.size(); ++k)
    {
      const BRepAdaptor_Surface on(of[k]);
      double                    u0, u1, v0, v1, du = 0, dv = 0;
      gp_Pnt                    p;
      gp_Vec                    a, b;
      BRepTools::UVBounds(of[k], u0, u1, v0, v1);
      for (int i = 0; i < 81; ++i)
        on.D1(u0 + (u1 - u0) * (i % 9) / 8.0, v0 + (v1 - v0) * (i / 9) / 8.0, p, a, b), du = std::max(du, a.Magnitude()), dv = std::max(dv, b.Magnitude());
      const int nu = (int)std::clamp(du * (u1 - u0) / (0.1 * t), 8.0, 250.0), nv = (int)std::clamp(dv * (v1 - v0) / (0.1 * t), 8.0, 250.0);
      if (!work_steps((uint64_t)(nu * nv / 30)))
        by[k] = {nu, nv};
    }
    std::vector<std::vector<char>> by_edges(of.size());
    OSD_Parallel::For(0, (int)of.size(), [&](int k) {
      if (const auto [nu, nv] = by[(size_t)k]; nu > 0)
        by_edges[(size_t)k] = cells_by_edges(of[(size_t)k], nu, nv);
    });
    // (A face's rows in runs of a few hundred cells to ask for: one large face holds half of them all.)
    struct Run
    {
      size_t             face;
      int                from, to;
      std::vector<Point> at;
    };
    std::vector<Run> runs;
    for (size_t k = 0; k < of.size(); ++k)
      for (int j = 0, from = 0, ask = 0; j < by[k][1]; ++j)
      {
        const auto row = by_edges[k].begin() + (std::ptrdiff_t)j * by[k][0];
        ask += (int)std::count(row, row + by[k][0], (char)1);
        if (ask >= 200 || j + 1 == by[k][1])
          runs.push_back({k, from, j + 1, {}}), from = j + 1, ask = 0;
      }
    OSD_Parallel::For(0, (int)runs.size(), [&](int i) {
      Run&                      r = runs[(size_t)i];
      const TopoDS_Face&        f = of[r.face];
      const BRepAdaptor_Surface on(f);
      gp_Pnt                    p;
      gp_Vec                    a, b;
      for (const auto& [q, first] : net_in(f, by[r.face][0], by[r.face][1], by_edges[r.face], r.from, r.to))
      {
        on.D1(q.X(), q.Y(), p, a, b);
        if (const gp_Vec n = a.Crossed(b); n.Magnitude() > 1e-20)
          r.at.push_back({p, n.Normalized() * (f.Orientation() == TopAbs_REVERSED ? 1 : -1), first});
      }
    });
    for (const Run& r : runs)
      out[r.face].insert(out[r.face].end(), r.at.begin(), r.at.end());
    return out;
  };
  Cloud                    faces(0.999 * t), open(t);
  std::vector<TopoDS_Face> walls, away;
  for (const Kept& K : kept)
    walls.push_back(K.face);
  Bnd_Box hull;
  for (const TopoDS_Face& f : walls)
    BRepBndLib::Add(f, hull, false);
  // (None further off than two walls: it is asked about from the walls' offsets, a wall away. A box round the part.)
  for (const TopoDS_Shape& f : removed)
  {
    Bnd_Box b;
    BRepBndLib::Add(f, b, false);
    if (b.IsVoid() || hull.IsVoid() || b.Distance(hull) < 2.1 * t)
      away.push_back(TopoDS::Face(f));
  }
  const bool around = space_around_walls(kept, removed, t);
  const auto on_walls = net(walls);
  lap("net");
  struct Off
  {
    size_t face;
    gp_Pnt p, behind;
  };
  std::vector<Off> asked[2]; // (the first quarter, the rest)
  for (size_t k = 0; k < kept.size(); ++k)
    for (const Point& x : on_walls[k])
      faces.add(x.p), asked[x.first ? 0 : 1].push_back({k, x.p.Translated(x.n * t), x.p.Translated(x.n * 1.25 * t)});
  // (A wall counts on its own side only in the space around a part: past the far side of a hose thinner than its wall lies no hollow.)
  if (around)
    for (const std::vector<Point>& ps : on_walls)
      for (const Point& x : ps)
        faces.ways.push_back(x.n.XYZ());
  faces.settle();
  // Whether a point sees out of the part along an axis.
  const auto sees_out = [&](const gp_Pnt& from) {
    const gp_XYZ lo = hull.CornerMin().XYZ(), hi = hull.CornerMax().XYZ();
    for (int way = 0; way < 6; ++way)
    {
      gp_XYZ       p = from.XYZ();
      const int    c = way / 2 + 1;
      const double d = way % 2 ? t : -t;
      while (p.Coord(c) > lo.Coord(c) - t && p.Coord(c) < hi.Coord(c) + t && !faces.any(gp_Pnt(p)))
        p.SetCoord(c, p.Coord(c) + d);
      if (p.Coord(c) <= lo.Coord(c) - t || p.Coord(c) >= hi.Coord(c) + t)
        return true;
    }
    return false;
  };
  // (In the space around a part mostly every face's offset does, by one of 40 points: none is dead, nothing more to ask.)
  if (around && std::all_of(on_walls.begin(), on_walls.end(), [&](const std::vector<Point>& ps) {
        for (size_t m = 0, n = std::min<size_t>(40, ps.size()); m < n; ++m)
          if (const Point& x = ps[ps.size() * m / n]; !faces.any(x.p.Translated(x.n * t)) && sees_out(x.p.Translated(x.n * t)))
            return true;
        return false;
      }))
  {
    for (Kept& K : kept)
      K.dead = false;
    lap("every face sees out");
    return;
  }
  for (const auto& ps : net(away))
    for (const Point& x : ps)
      open.add(x.p);
  open.settle();
  lap("cubes");
  // (Between two faces' offsets by an inward edge the cavity goes round it, in the end by their mitre: points of that way too.)
  TopTools_IndexedDataMapOfShapeListOfShape by_edge;
  for (const Kept& K : kept)
    TopExp::MapShapesAndAncestors(K.face, TopAbs_EDGE, TopAbs_FACE, by_edge);
  struct Side
  {
    double                    a = 0, b = 0;
    const TopoDS_Face         f;
    const BRepAdaptor_Surface on;
    occ::handle<Geom2d_Curve> pc;
    Side(const TopoDS_Edge& e, const TopoDS_Face& f_) : f(f_), on(f_, false), pc(curve_in(e, f_, a, b)) {}
    bool into(double w, gp_Vec& n) const
    {
      if (pc.IsNull())
        return false;
      const gp_Pnt2d q = pc->Value(a + (b - a) * w);
      gp_Pnt         p;
      gp_Vec         du, dv;
      on.D1(q.X(), q.Y(), p, du, dv);
      n = du.Crossed(dv);
      if (n.Magnitude() < 1e-20)
        return false;
      n = n.Normalized() * (f.Orientation() == TopAbs_REVERSED ? 1 : -1);
      return true;
    }
  };
  std::vector<std::vector<gp_Pnt>> mitres((size_t)by_edge.Extent());
  OSD_Parallel::For(0, by_edge.Extent(), [&](int i) {
    const TopoDS_Edge& e = TopoDS::Edge(by_edge.FindKey(i + 1));
    if (by_edge.FindFromIndex(i + 1).Extent() != 2 || BRep_Tool::Degenerated(e))
      return;
    const Side              fa(e, TopoDS::Face(by_edge.FindFromIndex(i + 1).First())), fb(e, TopoDS::Face(by_edge.FindFromIndex(i + 1).Last()));
    const BRepAdaptor_Curve c(e);
    const double            first = c.FirstParameter(), last = c.LastParameter();
    const int               n = (int)std::clamp(GCPnts_AbscissaPoint::Length(c) / (0.2 * t), 2.0, 500.0);
    for (int k = 0; k < n; ++k)
    {
      const double w = (k + 0.5) / n;
      gp_Vec       na, nb;
      if (!fa.into(w, na) || !fb.into(w, nb) || na.Dot(nb) < -0.99)
        continue;
      const gp_Pnt p = c.Value(first + (last - first) * w);
      for (int m = 1; m <= 7; ++m)
        if (const gp_Pnt r = p.Translated((na * (8 - m) + nb * m).Normalized() * t); !faces.any(r))
          mitres[(size_t)i].push_back(r);
    }
  });
  // (Both faces of a mitre the cavity goes round bound it there, run on: one no higher than the wall has no other point.
  // Not a free-form one: past its edge its offset may fold, and a sheet that can't be made ends the try.)
  std::vector<std::array<size_t, 2>> beside_mitre((size_t)by_edge.Extent());
  for (int i = 1; i <= by_edge.Extent(); ++i)
  {
    const auto at = [&](const TopoDS_Shape& f) { return (size_t)(std::find_if(kept.begin(), kept.end(), [&](const Kept& K) { return K.face.IsSame(f); }) - kept.begin()); };
    beside_mitre[(size_t)i - 1] = {at(by_edge.FindFromIndex(i).First()), at(by_edge.FindFromIndex(i).Last())};
    for (size_t& k : beside_mitre[(size_t)i - 1])
      if (k < kept.size() && BRepAdaptor_Surface(kept[k].face, false).GetType() > GeomAbs_Torus)
        k = kept.size();
  }
  std::vector<Off> clear; // (the points in no wall; a mitre's after the faces)
  for (size_t i = 0; i < mitres.size(); ++i)
    for (const gp_Pnt& p : mitres[i])
      clear.push_back({kept.size() + 1 + i, p, p});
  lap("mitres");
  // (From the opening on, over sides near one another: by a fold the cavity's side is a straight piece no face's offset is.
  // Where a quarter of the points reaches every face, the others can't unreach one.)
  size_t dead = kept.size();
  for (const std::vector<Off>& more : asked)
  {
    // (Each point apart, not each face: one large one holds a third of them.)
    std::vector<char> inside(more.size(), 0);
    OSD_Parallel::For(0, (int)more.size(), [&](int i) { inside[(size_t)i] = faces.any(more[(size_t)i].p); });
    for (size_t i = 0; i < more.size(); ++i)
      if (!inside[i])
        clear.push_back(more[i]);
    lap("inside");
    Cloud sides(0.5 * t);
    for (const Off& x : clear)
      sides.add(x.p);
    std::vector<char> starts(clear.size(), 0);
    std::vector<int>  next;
    OSD_Parallel::For(0, (int)clear.size(), [&](int i) {
      const Off& x      = clear[(size_t)i];
      starts[(size_t)i] = open.any(x.p) || (x.face < kept.size() && !faces.any(x.behind));
    });
    for (size_t i = 0; i < clear.size(); ++i)
      if (starts[i])
        next.push_back((int)i);
    const bool none = next.empty();
    dead = kept.size();
    for (Kept& K : kept)
      K.dead = true;
    lap("starts");
    // (A point reached leaves its cube: none is asked about twice; done once every face is reached.)
    const auto flood = [&] {
      while (!next.empty() && dead > 0)
      {
        const size_t i = (size_t)next.back();
        next.pop_back();
        const size_t k = clear[i].face;
        for (const size_t f : k < kept.size() ? std::array<size_t, 2>{k, k} : beside_mitre[k - kept.size() - 1])
          if (f < kept.size() && kept[f].dead)
            kept[f].dead = false, --dead;
        sides.move_near((int)i, next);
      }
    };
    flood();
    // (In the space around a part, or where every wall runs tangent into the opening, a wall's offset is nowhere near it: a
    // point that sees out along an axis is open too, 40 of each face's asked.)
    if ((around || none) && dead > 0)
    {
      std::vector<std::vector<int>> of(kept.size());
      for (size_t i = 0; i < clear.size(); ++i)
        if (clear[i].face < kept.size())
          of[clear[i].face].push_back((int)i);
      for (size_t k = 0; k < kept.size() && dead > 0; ++k)
        for (size_t m = 0; m < 40 && m < of[k].size() && kept[k].dead; ++m)
          if (const int i = of[k][of[k].size() * m / std::min<size_t>(40, of[k].size())]; sees_out(clear[(size_t)i].p))
            next.push_back(i), flood();
    }
    lap("reached");
    if (dead == 0 || &more != &asked[0])
      break;
    // (The faces not reached: dead for good where the walls cover their other points too, whatever the other faces' do.)
    if (std::any_of(clear.begin(), clear.end(), [&](const Off& x) { return x.face < kept.size() && kept[x.face].dead; }))
      continue;
    std::vector<int> unsure;
    for (size_t i = 0; i < asked[1].size(); ++i)
      if (kept[asked[1][i].face].dead)
        unsure.push_back((int)i);
    std::atomic<bool> covered{true};
    OSD_Parallel::For(0, (int)unsure.size(), [&](int i) {
      if (covered && !faces.any(asked[1][(size_t)unsure[(size_t)i]].p))
        covered = false;
    });
    lap("covered");
    if (covered)
      break;
  }
  if (dbg)
    std::fprintf(stderr, "sheets:   dead: %zu of %zu faces, %zu points, %zu sides, %zu cubes\n", dead, kept.size(), asked[0].size() + asked[1].size(), clear.size(), faces.cubes.size());
}

// Whether a removed face none of the `openings` lies on has a point further than the wall from every kept face (but by an
// inward edge, where walls meet in a mitre): the hollow should open there. (One nearer all over, a thin rim, stays closed.)
bool left_closed(const std::vector<TopoDS_Shape>& removed, const std::vector<TopoDS_Face>& openings, const std::vector<Kept>& kept, const ShapeIMap& inward, const ShapeIMap& open_parts, double t)
{
  const auto far_off = [&](const gp_Pnt& p) {
    const TopoDS_Shape v     = BRepBuilderAPI_MakeVertex(p).Vertex();
    double             least = 1e300;
    bool               mitre = false;
    for (const Kept& K : kept)
    {
      work_steps(10);
      BRepExtrema_DistShapeShape d(v, K.face);
      if (!d.IsDone() || d.NbSolution() < 1 || d.Value() >= least || !on_its_side(d, K.face, p, K.beside))
        continue;
      least = d.Value();
      mitre = inward.Contains(d.SupportOnShape2(1)) && !open_parts.Contains(d.SupportOnShape2(1));
    }
    return least > 1.02 * t && !mitre;
  };
  // (Either's point on the other: an opening goes on over a hole of the face that the wall fills.)
  const auto has_one_on = [](const TopoDS_Face& a, const TopoDS_Face& b) {
    gp_Pnt p;
    gp_Dir n;
    if (!point_in(a, p, n))
      return false;
    const BRepExtrema_DistShapeShape d(BRepBuilderAPI_MakeVertex(p).Vertex(), b);
    return d.IsDone() && d.Value() < 1e-6;
  };
  for (const TopoDS_Shape& r : removed)
  {
    const TopoDS_Face& f = TopoDS::Face(r);
    gp_Pnt             p;
    gp_Dir             n;
    if (std::any_of(openings.begin(), openings.end(), [&](const TopoDS_Face& o) { return has_one_on(o, f) || has_one_on(f, o); }))
      continue;
    if (point_in(f, p, n) && far_off(p))
      return true;
    double u0, u1, v0, v1;
    BRepTools::UVBounds(f, u0, u1, v0, v1);
    BRepTopAdaptor_FClass2d   in(f, 1e-9);
    const BRepAdaptor_Surface on(f, false);
    for (int i = 0; i < 64; ++i)
      if (const gp_Pnt2d q(u0 + (u1 - u0) * (i % 8 + 0.5) / 8, v0 + (v1 - v0) * (i / 8 + 0.5) / 8); in.Perform(q) == TopAbs_IN && far_off(on.Value(q.X(), q.Y())))
        return true;
  }
  return false;
}

// A fillet all round a bar's foot, whose offset would cross the bar's axis: the bar is thinner than two walls there, and the
// hollow's side by the foot is the plain face's beside it (as in live).
bool foot_of_solid_bar(const TopoDS_Face& f, double t)
{
  const BRepAdaptor_Surface on(f, false);
  if (on.GetType() != GeomAbs_Torus)
    return false;
  double u0, u1, v0, v1;
  BRepTools::UVBounds(f, u0, u1, v0, v1);
  const gp_Torus r    = on.Torus();
  const double   ring = r.MajorRadius(), tube = r.MinorRadius() + t;
  if (u1 - u0 < 2 * M_PI - 1e-6 || tube <= ring)
    return false;
  bool past = false;
  for (int i = 0; i <= 32 && !past; ++i)
    past = ring + tube * std::cos(v0 + (v1 - v0) * i / 32) < 0;
  gp_Pnt p;
  gp_Vec du, dv;
  on.D1(u0, 0.5 * (v0 + v1), p, du, dv);
  const gp_Vec in  = du.Crossed(dv) * (f.Orientation() == TopAbs_REVERSED ? 1 : -1);
  const gp_Pnt mid = r.Location().Translated(gp_Vec(r.XAxis().Direction()) * (ring * std::cos(u0)) + gp_Vec(r.YAxis().Direction()) * (ring * std::sin(u0)));
  return past && in.Dot(gp_Vec(mid, p)) > 0;
}

// The edges along which the space the cells fill touches itself: more than two of its outer faces meet there.
ShapeIMap pinched_edges(const std::vector<TopoDS_Shape>& cells)
{
  ShapeIMap        faces, edges, pinched;
  std::vector<int> of_face(1), of_edge(1);
  for (const TopoDS_Shape& c : cells)
    for (TopExp_Explorer x(c, TopAbs_FACE); x.More(); x.Next())
    {
      const size_t i = (size_t)faces.Add(x.Current());
      if (of_face.size() <= i)
        of_face.resize(i + 1);
      ++of_face[i];
    }
  for (int f = 1; f <= faces.Extent(); ++f)
    for (TopExp_Explorer x(faces(f), TopAbs_EDGE); x.More() && of_face[(size_t)f] == 1; x.Next())
    {
      const size_t i = (size_t)edges.Add(x.Current());
      if (of_edge.size() <= i)
        of_edge.resize(i + 1);
      ++of_edge[i];
    }
  for (int e = 1; e <= edges.Extent(); ++e)
    if (of_edge[(size_t)e] > 2)
      pinched.Add(edges(e));
  return pinched;
}

// Whether a hollow has room: a point a quarter of the wall behind its sides, as far from every kept face.
bool has_room(const TopoDS_Shape& cell, const std::vector<Kept>& kept, double t)
{
  std::vector<Bnd_Box> boxes(kept.size());
  for (size_t k = 0; k < kept.size(); ++k)
    BRepBndLib::Add(kept[k].face, boxes[k]);
  BRepClass3d_SolidClassifier in(cell);
  for (TopExp_Explorer x(cell, TopAbs_FACE); x.More(); x.Next())
  {
    const TopoDS_Face&        f = TopoDS::Face(x.Current());
    const BRepAdaptor_Surface on(f, false);
    BRepTopAdaptor_FClass2d   inside(f, 1e-9);
    double                    u0, u1, v0, v1;
    BRepTools::UVBounds(f, u0, u1, v0, v1);
    for (int i = 0; i < 64; ++i)
    {
      const gp_Pnt2d q(u0 + (u1 - u0) * (i % 8 + 0.5) / 8, v0 + (v1 - v0) * (i / 8 + 0.5) / 8);
      gp_Pnt         p;
      gp_Vec         a, b;
      if (inside.Perform(q) != TopAbs_IN)
        continue;
      on.D1(q.X(), q.Y(), p, a, b);
      const gp_Vec n = a.Crossed(b);
      if (n.Magnitude() < 1e-20)
        continue;
      for (const double way : {-0.25 * t, 0.25 * t})
      {
        const gp_Pnt r = p.Translated(n.Normalized() * way);
        if (work_steps(20))
          return false;
        in.Perform(r, 1e-9);
        if (in.State() != TopAbs_IN)
          continue;
        const TopoDS_Shape v = BRepBuilderAPI_MakeVertex(r).Vertex();
        bool               clear = true;
        for (size_t k = 0; clear && k < kept.size(); ++k)
          if (Bnd_Box(r, r).Distance(boxes[k]) < 1.2 * t)
          {
            BRepExtrema_DistShapeShape d(v, kept[k].face);
            clear = d.IsDone() && d.NbSolution() > 0 && d.Value() > 1.2 * t;
          }
        if (clear)
          return true;
      }
    }
  }
  return false;
}

// How high a point is over a plane, cylinder, cone, sphere or ring run on past its face, under it less than 0; 1e300 for
// another surface.
double over_run_on(const TopoDS_Face& f, const gp_Pnt& q)
{
  const BRepAdaptor_Surface on(f, false);
  double u, v;
  if (on.GetType() == GeomAbs_Plane)
    ElSLib::Parameters(on.Plane(), q, u, v);
  else if (on.GetType() == GeomAbs_Cylinder)
    ElSLib::Parameters(on.Cylinder(), q, u, v);
  else if (on.GetType() == GeomAbs_Cone)
    ElSLib::Parameters(on.Cone(), q, u, v);
  else if (on.GetType() == GeomAbs_Sphere)
    ElSLib::Parameters(on.Sphere(), q, u, v);
  else if (on.GetType() == GeomAbs_Torus && on.Torus().MajorRadius() > on.Torus().MinorRadius())
    ElSLib::Parameters(on.Torus(), q, u, v);
  else
    return 1e300;
  gp_Pnt p;
  gp_Vec du, dv;
  on.D1(u, v, p, du, dv);
  const gp_Vec out = f.Orientation() == TopAbs_REVERSED ? dv.Crossed(du) : du.Crossed(dv);
  return out.Magnitude() < 1e-20 ? 1e300 : gp_Vec(p, q).Dot(out) > 0 ? p.Distance(q) : -p.Distance(q);
}

// Whether some of the part outside the cavity lies further than the wall from every kept face (but by an inward edge,
// where walls meet in a mitre, and by the opening's edges): a sheet of the cavity's was lost, or a cell read wrong.
bool too_thick(const std::vector<TopoDS_Shape>& cavity, const TopoDS_Shape& solid, const std::vector<Kept>& kept, const Spreads& spread, const ShapeIMap& inward, const ShapeIMap& open_parts, bool outside, double t, const Webs& webs)
{
  // (Outward, three walls at a corner meet up to 1.73 t from it.)
  const double         enough = (outside ? 1.8 : 1.5) * t;
  std::vector<Bnd_Box> boxes(kept.size()); // (no face further off tells)
  for (size_t k = 0; k < kept.size(); ++k)
    BRepBndLib::Add(kept[k].face, boxes[k]);
  std::vector<std::pair<double, size_t>> by(kept.size());
  // (An even grid of points; those on one line are in a solid between where the line goes in and comes out.)
  std::vector<std::vector<std::unique_ptr<IntCurvesFace_Intersector>>> through(cavity.size() + 1);
  std::vector<std::vector<double>>                                     ends(cavity.size() + 1);
  for (size_t s = 0; s < ends.size(); ++s)
  {
    // (By the faces' bounds alone: with their tolerances OCCT reads a face anew for each line that passes it by.)
    for (TopExp_Explorer f(s == 0 ? solid : cavity[s - 1], TopAbs_FACE); f.More(); f.Next())
      through[s].push_back(std::make_unique<IntCurvesFace_Intersector>(TopoDS::Face(f.Current()), 1e-9)), through[s].back()->SetUseBoundToler(false);
  }
  Bnd_Box b;
  double  x0, y0, z0, x1, y1, z1;
  BRepBndLib::Add(solid, b, false);
  b.Get(x0, y0, z0, x1, y1, z1);
  double       hollow = 0;
  const double from   = x0, to = x1; // (each line all through the solid, so that what goes in also comes out)
  if (outside) // (the points in the wall round the part, not in all the space about it)
  {
    b.SetVoid();
    for (const Bnd_Box& f : boxes)
      b.Add(f);
    b.Enlarge(1.1 * t);
    double a0, b0, c0, a1, b1, c1;
    b.Get(a0, b0, c0, a1, b1, c1);
    x0 = std::max(x0, a0), y0 = std::max(y0, b0), z0 = std::max(z0, c0), x1 = std::min(x1, a1), y1 = std::min(y1, b1), z1 = std::min(z1, c1);
    for (const TopoDS_Shape& c : cavity)
      hollow += volume_of(c);
  }
  const double step = std::cbrt(std::max(volume_of(solid) - hollow, 1e-3 * t * t * t) / (!outside ? 2000 : cavity.empty() ? 60 : 300));
  // (Outward the step is wider than the wall: each line a little aside, or an even grid passes flat walls by.)
  const auto aside = [&](int i) { return outside ? std::fmod(0.5 + i * 0.6180339887, 1.) : 0.5; };
  int        wall = 0, off = 0;
  for (int row = 0; z0 + row * step < z1; ++row)
    for (int line = 0; y0 + line * step < y1; ++line)
    {
      const double z = z0 + (row + aside(line)) * step, y = y0 + (line + aside(row)) * step;
      if (z >= z1 || y >= y1)
        continue;
      for (size_t s = 0; s < ends.size(); ++s)
      {
        ends[s].clear();
        if (s > 0 && ends[0].empty())
          continue;
        for (const auto& f : through[s])
        {
          f->Perform(gp_Lin(gp_Pnt(from, y, z), gp::DX()), -step, to - from + step);
          for (int k = 1; f->IsDone() && k <= f->NbPnt(); ++k)
            ends[s].push_back(f->WParameter(k));
        }
        std::sort(ends[s].begin(), ends[s].end());
        ends[s].erase(std::unique(ends[s].begin(), ends[s].end(), [](double a, double b) { return b - a < 1e-8; }), ends[s].end());
      }
      if (std::any_of(ends.begin(), ends.end(), [](const std::vector<double>& e) { return e.size() % 2 != 0; }))
        continue; // (along a face or through an edge)
      long asked = -1; // (the piece of the line asked last, and whether it is in the wall)
      bool in_wall = true;
      for (double x = x0 - from + aside(line + 2 * row) * step; x < x1 - from; x += step)
      {
        const auto within = [&](const std::vector<double>& e) { return (std::upper_bound(e.begin(), e.end(), x) - e.begin()) % 2 != 0; };
        if (!within(ends[0]) || std::any_of(ends.begin() + 1, ends.end(), within))
          continue;
        const gp_Pnt q(from + x, y, z);
        // (A cell asked by itself may lie in the part too, between sheets that run on into it: no wall there.)
        if (outside && cavity.empty())
        {
          webs.walls.Perform(q, 1e-7);
          if (webs.walls.State() != TopAbs_IN)
            continue;
        }
        ++wall;
        if (work_steps(20))
          return true;
        const TopoDS_Shape v     = BRepBuilderAPI_MakeVertex(q).Vertex();
        double             least = 1e300;
        double             most  = 1.02 * t;
        TopoDS_Shape       mitred; // (the inward edge or corner it is nearest to)
        const Bnd_Box      here(q, q);
        for (size_t k = 0; k < kept.size(); ++k)
          by[k] = {here.Distance(boxes[k]), k};
        std::sort(by.begin(), by.end());
        // (Past what a wall may reach, what it is nearest to still tells a long mitre from a lost sheet.)
        for (const double reach : {enough, 1e200})
        {
          if (least <= enough)
            break;
          for (const auto& [away, k] : by)
            if (away <= std::min(least, reach) && least > 1.02 * t)
              least = std::min(least, spread[k]->from(q, outside));
          for (const auto& [away, k] : by)
          {
            if (away > std::min(least, reach) || least <= 1.02 * t)
              break;
            if (spread[k]->further(q, std::min(least, reach)))
              continue;
            if (const auto below = spread[k]->straight(q, t))
            {
              if (!below->second && below->first < least && !webs.between(spread[k]->below(q), q))
                least = below->first, most = 1.02 * t, mitred.Nullify();
              continue;
            }
            BRepExtrema_DistShapeShape dd(v, kept[k].face);
            if (!dd.IsDone() || dd.NbSolution() < 1 || dd.Value() >= least || !on_its_side(dd, kept[k].face, q, kept[k].beside) || webs.between(dd, q))
              continue;
            const TopoDS_Shape at = dd.SupportOnShape2(1);
            least = dd.Value(), most = !inward.Contains(at) && !open_parts.Contains(at) ? 1.02 * t : outside && at.ShapeType() == TopAbs_VERTEX ? 1.77 * t : 1.5 * t;
            mitred = inward.Contains(at) ? at : TopoDS_Shape();
          }
        }
        if (least <= most)
          continue;
        // (Two walls that meet at a sharp edge run on to where their offsets meet, however far that is.)
        if (!mitred.IsNull() && std::none_of(kept.begin(), kept.end(), [&](const Kept& K) {
              ShapeIMap has;
              TopExp::MapShapes(K.face, has);
              return has.Contains(mitred) && over_run_on(K.face, q) > 1.02 * t;
            }))
          continue;
        // (A line close along a face can miss where it goes in and out: a far point is asked for by itself.)
        long piece = 0;
        for (const std::vector<double>& e : ends)
          piece += std::upper_bound(e.begin(), e.end(), x) - e.begin();
        if (piece != asked)
        {
          asked   = piece;
          const auto in = [&](const TopoDS_Shape& s) { return BRepClass3d_SolidClassifier(s, q, 1e-7).State() == TopAbs_IN; };
          in_wall = in(solid) && std::none_of(cavity.begin(), cavity.end(), in);
        }
        wall -= !in_wall;
        off += in_wall;
        // (Decided long before the grid's 2,000 points are asked, on a free-form part 20 ms each.)
        if (!outside && off > 2 * 2e-2 * 2000)
          return true;
      }
    }
  if (std::getenv("NOSHAPE_SHELL_DEBUG"))
    std::fprintf(stderr, "sheets: %d of %d points of the wall further than it is thick\n", off, wall);
  return off > 2e-2 * wall; // (some of it hollows sealed off, solid in the end)
}

// The opened face at each edge of an opening, and whether the kept face there lies on the part's side of that face's own
// surface (an outer corner: a chamfer's) or in front of it (an inner one: a tray's floor at its wall's opened inside).
struct OpenedFace
{
  TopoDS_Shape face;
  bool         outer = false;
};
using OpenedAt = NCollection_DataMap<TopoDS_Shape, OpenedFace, TopTools_ShapeMapHasher>;

// Whether two faces meet at an edge in a corner that turns out, away from the part.
bool outer_corner(const TopoDS_Edge& e, const TopoDS_Face& a, const TopoDS_Face& b)
{
  for (TopExp_Explorer x(a, TopAbs_EDGE); x.More(); x.Next())
    if (x.Current().IsSame(e))
    {
      double from, to;
      BRep_Tool::Range(e, from, to);
      const double at = 0.5 * (from + to);
      gp_Pnt       p;
      gp_Vec       along;
      BRepAdaptor_Curve(e).D1(at, p, along);
      const gp_Vec into = gp_Vec(outward_at(e, a, at)).Crossed(along) * (x.Current().Orientation() == TopAbs_REVERSED ? -1 : 1);
      return into.Dot(gp_Vec(outward_at(e, b, at))) < 0;
    }
  return false;
}

// Whether the cavity comes nearer than the wall to a kept face anywhere on its sides or at their corners (but nearest
// of all to the opening's edge, where the wall ends: at an `angled` one, with its opened face, not under the kept face
// run on, as far as that opened face's own surface, on the side of it where the kept face lies). By one point a cell
// first: its others only where a face can come near them, never for the face the side itself is the offset of. (Not on
// `ending`, the sides where walls end, nor `within` the cavity.)
bool too_thin(const std::vector<TopoDS_Shape>& cavity, const std::vector<Kept>& kept, const Spreads& spread, const ShapeIMap& open_parts, const OpenedAt& angled, const ShapeIMap& ending, const ShapeIMap& within, double t)
{
  std::vector<Bnd_Box> boxes(kept.size());
  for (size_t k = 0; k < kept.size(); ++k)
    BRepBndLib::Add(kept[k].face, boxes[k]);
  const double least = 0.98 * t;
  // Whether a point under a kept face is in the opening's mouth: behind the opened face run on into the part from an
  // inner corner of the two, as far in as the wall is thick there.
  const auto in_mouth = [&](const gp_Pnt& q, const TopoDS_Face& f) {
    for (TopExp_Explorer x(f, TopAbs_EDGE); x.More(); x.Next())
    {
      const OpenedFace* const opened = angled.Seek(x.Current());
      if (opened == nullptr || opened->outer || over_run_on(TopoDS::Face(opened->face), q) > 1e-3 * t)
        continue;
      const TopoDS_Edge& e = TopoDS::Edge(x.Current());
      double             first, last;
      BRep_Tool::Range(e, first, last);
      const double at    = 0.5 * (first + last);
      const double slant = gp_Vec(outward_at(e, f, at)).Crossed(gp_Vec(outward_at(e, TopoDS::Face(opened->face), at))).Magnitude();
      if (BRepExtrema_DistShapeShape to(BRepBuilderAPI_MakeVertex(q).Vertex(), e); to.IsDone() && to.Value() < 1.5 * t / std::max(slant, 0.2))
        return true;
    }
    return false;
  };
  // How far a point is from a face (but no further than `enough`, then 1e300), and whether from the opening's edge.
  const auto from = [&](const gp_Pnt& q, size_t k, double enough) -> std::pair<double, bool> {
    if (Bnd_Box(q, q).Distance(boxes[k]) > enough || spread[k]->further(q, enough) || (!spread[k]->at.empty() && spread[k]->from(q) > enough))
      return {1e300, false};
    if (const auto below = spread[k]->straight(q, t))
      return {below->first < least && below->second ? 1e300 : below->first, below->first < least && in_mouth(q, kept[k].face)};
    BRepExtrema_DistShapeShape dd(BRepBuilderAPI_MakeVertex(q).Vertex(), kept[k].face);
    if (!dd.IsDone() || dd.NbSolution() == 0 || (dd.Value() < least && !on_its_side(dd, kept[k].face, q, kept[k].beside)))
      return {1e300, false};
    TopoDS_Shape on = dd.SupportOnShape2(1);
    // (A hair off that edge it is on it, though nearest to the face beside it.)
    if (dd.Value() < 1e-3 * t && !open_parts.Contains(on))
      for (TopExp_Explorer x(kept[k].face, TopAbs_EDGE); x.More(); x.Next())
        if (open_parts.Contains(x.Current()))
          if (BRepExtrema_DistShapeShape to(BRepBuilderAPI_MakeVertex(q).Vertex(), x.Current()); to.IsDone() && to.Value() < 1e-3 * t)
          {
            on = x.Current();
            break;
          }
    const OpenedFace* const opened = dd.Value() < least ? angled.Seek(on) : nullptr;
    const double over  = opened != nullptr ? over_run_on(TopoDS::Face(opened->face), q) : 0;
    const double under = over > 1e200 || (opened != nullptr && opened->outer ? -over : over) > 1e-3 * t ? -over_run_on(kept[k].face, q) : 0;
    return {dd.Value(), open_parts.Contains(on) ? !(under > 0.02 * t && under < least) : dd.Value() < least && in_mouth(q, kept[k].face)};
  };
  const auto thin = [&](const gp_Pnt& q, const std::vector<size_t>& of) {
    double wall = least, end = t;
    for (const size_t k : of)
    {
      if (spread[k]->behind(q, least))
        continue;
      const auto [d, open] = from(q, k, least);
      (open ? end : wall)  = std::min(open ? end : wall, d);
    }
    return wall < least && wall <= end;
  };
  ShapeIMap faces, corners;
  for (const TopoDS_Shape& c : cavity)
  {
    for (TopExp_Explorer x(c, TopAbs_FACE); x.More(); x.Next())
    {
      if (within.Contains(x.Current()))
        continue;
      faces.Add(x.Current());
      for (TopExp_Explorer v(x.Current(), TopAbs_VERTEX); v.More(); v.Next())
        if (!ending.Contains(v.Current()))
          corners.Add(v.Current());
    }
  }
  std::vector<size_t> all(kept.size());
  std::iota(all.begin(), all.end(), (size_t)0);
  std::atomic<int> off{0}, fine{0};
  if (work_steps(20 * (uint64_t)faces.Extent() + (uint64_t)corners.Extent()))
    return true;
  OSD_Parallel::For(0, corners.Extent(), [&](int i) { off += thin(BRep_Tool::Pnt(TopoDS::Vertex(corners.FindKey(i + 1))), all); });
  OSD_Parallel::For(0, faces.Extent(), [&](int i) {
    constexpr int                    N = 16, CELL = 4, CELLS = (N / CELL) * (N / CELL);
    const TopoDS_Face&               f = TopoDS::Face(faces.FindKey(i + 1));
    if (ending.Contains(f))
      return;
    const BRepAdaptor_Surface        on(f);
    BRepTopAdaptor_FClass2d          in(f, 1e-9);
    std::vector<std::vector<gp_Pnt>> cells(CELLS);
    double                           u0, u1, v0, v1;
    BRepTools::UVBounds(f, u0, u1, v0, v1);
    for (int k = 0; k < N * N; ++k)
      if (const gp_Pnt2d q(u0 + (u1 - u0) * (k % N + 0.5) / N, v0 + (v1 - v0) * (k / N + 0.5) / N); in.Perform(q) == TopAbs_IN)
        cells[(size_t)(k % N / CELL + k / N / CELL * (N / CELL))].push_back(on.Value(q.X(), q.Y()));
    std::vector<std::vector<size_t>> near_to(CELLS);
    std::vector<char>                its_own(kept.size(), 1);
    for (size_t c = 0; c < cells.size(); ++c)
    {
      if (cells[c].empty())
        continue;
      const gp_Pnt mid = cells[c][cells[c].size() / 2];
      double       r   = 0;
      for (const gp_Pnt& q : cells[c])
        r = std::max(r, q.Distance(mid));
      for (size_t k = 0; k < kept.size(); ++k)
      {
        const double d = from(mid, k, std::max(least + r, 1.001 * t)).first;
        its_own[k]     = its_own[k] && std::abs(d - t) < 1e-3 * t;
        if (d <= least + r)
          near_to[c].push_back(k);
      }
    }
    for (size_t c = 0; c < cells.size(); ++c)
    {
      std::vector<size_t>& of = near_to[c];
      of.erase(std::remove_if(of.begin(), of.end(), [&](size_t k) { return its_own[k] != 0; }), of.end());
      if (of.empty())
        continue;
      fine += (int)cells[c].size();
      for (const gp_Pnt& q : cells[c])
        off += thin(q, of);
    }
  });
  if (std::getenv("NOSHAPE_SHELL_DEBUG"))
    std::fprintf(stderr, "sheets: %d points of the cavity's sides nearer than the wall is thick (%d corners, %d faces, %d points told one by one)\n", off.load(), corners.Extent(), faces.Extent(), fine.load());
  return off > 0;
}

// An edge as a face's side: its curve on the face's surface, its ends the way it runs there.
struct Side
{
  TopoDS_Edge               e;
  occ::handle<Geom2d_Curve> pc;
  TopoDS_Vertex             from, to;
  gp_Pnt2d                  p, q;
  bool                      done;
};

// A face (forward) on `own` from its sides, each with its curve there (`same`: how near two ends in the parameters are one). Null where
// they don't close, or not round one outer loop.
TopoDS_Face face_round(const occ::handle<Geom_Surface>& own, std::vector<Side>& ring, double same)
{
  BRep_Builder bld;
  TopoDS_Face  f;
  bld.MakeFace(f, own, 1e-7);
  // Round each loop, at a corner on to the edge that starts nearest in the surface's own parameters (the seam's two sides
  // share their corners). The outer one runs counter-clockwise.
  int outer = 0;
  for (Side& s : ring)
  {
    if (s.done)
      continue;
    TopoDS_Wire w;
    bld.MakeWire(w);
    double area = 0.0;
    for (Side* at = &s; at != nullptr;)
    {
      at->done = true;
      bld.Add(w, at->e);
      double a, b;
      BRep_Tool::Range(at->e, a, b);
      const bool up = at->e.Orientation() == TopAbs_FORWARD;
      gp_Pnt2d   p  = at->p;
      for (int i = 1; i <= 24; ++i)
      {
        const gp_Pnt2d q = at->pc->Value(up ? a + (b - a) * i / 24.0 : b - (b - a) * i / 24.0);
        area += 0.5 * (p.X() + q.X()) * (q.Y() - p.Y()), p = q;
      }
      Side*   next = nullptr;
      double best = at->to.IsSame(s.from) ? at->q.Distance(s.p) : 1e300;
      for (Side& n : ring)
        if (!n.done && n.from.IsSame(at->to) && at->q.Distance(n.p) < best)
          best = at->q.Distance(n.p), next = &n;
      // (By a fold a hair's breadth is far in the parameters.)
      const Side& on = next != nullptr ? *next : s;
      if (best > same && (best > 1e299 || own->Value(at->q.X(), at->q.Y()).Distance(own->Value(on.p.X(), on.p.Y())) > 1e-7 + 2 * BRep_Tool::Tolerance(at->to)))
        return {};
      at = next;
    }
    w.Closed(true);
    bld.Add(f, w);
    outer += area > 0.0;
  }
  return outer == 1 ? f : TopoDS_Face();
}

// The faces of a hollow that lie on one closed face's two half sheets (`half`, one after another), as one face again: its
// side line at the middle gone, the one at its start a seam. Null where they aren't one face.
TopoDS_Face whole_of(const std::vector<TopoDS_Face>& half, const occ::handle<Geom_Surface>& on)
{
  const occ::handle<Geom_Surface> own = occ::down_cast<Geom_Surface>(on->Copy());
  double                          B[4];
  own->Bounds(B[0], B[1], B[2], B[3]);
  const double same = 1e-6 * std::min(B[1] - B[0], B[3] - B[2]);
  BRep_Builder bld;
  std::vector<std::vector<Side>> uses;
  ShapeIMap                     edges;
  for (const TopoDS_Face& h : half)
  {
    if (h.Orientation() != half.front().Orientation())
      return {};
    for (TopExp_Explorer x(h.Oriented(TopAbs_FORWARD), TopAbs_EDGE); x.More(); x.Next())
    {
      const TopoDS_Edge& e = TopoDS::Edge(x.Current());
      if (e.Orientation() == TopAbs_INTERNAL)
        continue;
      double                          a, b;
      const occ::handle<Geom2d_Curve> pc = curve_in(e, h, a, b);
      if (pc.IsNull())
        return {};
      const size_t i  = (size_t)edges.Add(e);
      const bool   up = e.Orientation() == TopAbs_FORWARD;
      uses.resize(std::max(uses.size(), i));
      uses[i - 1].push_back({e, pc, TopExp::FirstVertex(e, true), TopExp::LastVertex(e, true), pc->Value(up ? a : b), pc->Value(up ? b : a), false});
    }
  }
  std::vector<Side>                       ring;
  std::vector<std::pair<size_t, size_t>> seams;
  for (const std::vector<Side>& u : uses)
  {
    const double g = BRep_Tool::Tolerance(u[0].e);
    if (u.size() == 1)
    {
      bld.UpdateEdge(u[0].e, u[0].pc, own, TopLoc_Location(), g);
      ring.push_back(u[0]);
      continue;
    }
    if (u.size() != 2 || u[0].e.Orientation() == u[1].e.Orientation())
      return {};
    if (u[0].p.Distance(u[1].q) < same && u[0].q.Distance(u[1].p) < same)
      continue;
    const size_t first = u[0].e.Orientation() == TopAbs_FORWARD ? 0 : 1;
    seams.push_back({ring.size() + first, ring.size() + 1 - first});
    ring.insert(ring.end(), u.begin(), u.end());
  }
  // (A seam's two lines end where the edges they meet do, to the last digit: OCCT follows a wire no other way.)
  for (const auto& [fore, back] : seams)
  {
    for (Side* s : {&ring[fore], &ring[back]})
    {
      for (const Side& n : ring)
      {
        if (n.to.IsSame(s->from) && n.q.Distance(s->p) < 1e3 * same && !n.e.IsSame(s->e))
          s->p = n.q;
        if (n.from.IsSame(s->to) && n.p.Distance(s->q) < 1e3 * same && !n.e.IsSame(s->e))
          s->q = n.p;
      }
      NCollection_Array1<gp_Pnt2d> ends(1, 2);
      NCollection_Array1<double>   at(1, 2);
      NCollection_Array1<int>      times(1, 2);
      BRep_Tool::Range(s->e, at(1), at(2));
      times.Init(2);
      ends(1) = s == &ring[fore] ? s->p : s->q, ends(2) = s == &ring[fore] ? s->q : s->p;
      s->pc = new Geom2d_BSplineCurve(ends, at, times, 1);
    }
    bld.UpdateEdge(ring[fore].e, ring[fore].pc, ring[back].pc, own, TopLoc_Location(), BRep_Tool::Tolerance(ring[fore].e));
  }
  const TopoDS_Face f = face_round(own, ring, 1e3 * same);
  return f.IsNull() ? f : TopoDS::Face(f.Oriented(half.front().Orientation()));
}

// A folding face's offset (`offs`: its pieces) and the straight sheet that runs on from its fold (`lines`) as one face, on one
// B-spline surface through both: along the fold as the straight sheet has it, across it the offset, then the lines. Null where
// they aren't one face or it doesn't fit.
TopoDS_Face past_its_fold(const std::vector<TopoDS_Face>& offs, const std::vector<TopoDS_Face>& lines, std::string& why)
{
  const occ::handle<Geom_Surface> sa = BRep_Tool::Surface(offs[0]);
  occ::handle<Geom_BSplineSurface> sb = occ::down_cast<Geom_BSplineSurface>(BRep_Tool::Surface(lines[0]));
  if (sb.IsNull() || sb->VDegree() != 1 || sb->NbVPoles() != 2 || sb->IsURational() || sb->IsVRational())
    return why = "no straight sheet", TopoDS_Face();
  double b0, b1, v0, v1;
  sb->Bounds(b0, b1, v0, v1);
  // The fold's line on the offset, (along, across), along as on the straight sheet.
  ShapeIMap mine;
  for (const TopoDS_Face& f : lines)
    TopExp::MapShapes(f, TopAbs_EDGE, mine);
  occ::handle<Geom2d_Curve> fold;
  int                       o = -1;
  ShapeIMap                 shared;
  for (const TopoDS_Face& f : offs)
    for (TopExp_Explorer x(f, TopAbs_EDGE); x.More(); x.Next())
    {
      const TopoDS_Edge& e = TopoDS::Edge(x.Current());
      if (!mine.Contains(e) || e.Orientation() == TopAbs_INTERNAL)
        continue;
      double                          a, b, a2, b2;
      const occ::handle<Geom2d_Curve> on_a = curve_in(e, f, a, b);
      occ::handle<Geom2d_Curve>       on_b;
      for (const TopoDS_Face& l : lines)
        if (on_b.IsNull())
          on_b = curve_in(e, l, a2, b2);
      if (on_a.IsNull() || on_b.IsNull())
        return why = "no curve on a sheet", TopoDS_Face();
      const double m = 0.5 * (a + b), alike = 1e-5 * (b1 - b0);
      if (std::abs(on_b->Value(m).Y() - v0) > 1e-6 * (v1 - v0))
        continue;
      const int i = std::abs(on_a->Value(m).X() - on_b->Value(m).X()) < alike ? 0 : std::abs(on_a->Value(m).Y() - on_b->Value(m).X()) < alike ? 1 : -1;
      if (i < 0 || (o >= 0 && o != i))
        return why = "another way along", TopoDS_Face();
      o = i, shared.Add(e);
      occ::handle<Geom2d_Curve> whole = on_a;
      if (const auto t = occ::down_cast<Geom2d_TrimmedCurve>(whole); !t.IsNull())
        whole = t->BasisCurve();
      if (fold.IsNull())
        fold = whole;
    }
  if (fold.IsNull())
    return why = "no edge between them", TopoDS_Face();
  const int c = 1 - o; // (across)
  const double f0 = fold->FirstParameter(), f1 = fold->LastParameter();
  for (int i = 0; i <= 16; ++i)
    if (const double w = std::clamp(b0 + (b1 - b0) * i / 16, f0, f1); std::abs(fold->Value(w).Coord(o + 1) - w) > 1e-7 * (b1 - b0))
      return why = "the fold's line not by its length", TopoDS_Face();
  auto at_fold = [&](double w) { return fold->Value(std::clamp(w, f0, f1)).Coord(c + 1); };
  BRep_Builder bld;
  // How away the offset's pieces reach from the fold.
  double lo = 1e300, hi = -1e300, w0 = 1e300, w1 = -1e300;
  for (const TopoDS_Face& f : offs)
  {
    double u[4];
    BRepTools::UVBounds(f, u[0], u[1], u[2], u[3]);
    lo = std::min(lo, u[2 * c]), hi = std::max(hi, u[2 * c + 1]), w0 = std::min(w0, u[2 * o]), w1 = std::max(w1, u[2 * o + 1]);
  }
  if (w0 < b0 - 1e-6 * (b1 - b0) || w1 > b1 + 1e-6 * (b1 - b0))
    return why = "the offset longer than its straight sheet", TopoDS_Face();
  const double mid = at_fold(0.5 * (b0 + b1)), away = std::abs(lo - mid) > std::abs(hi - mid) ? lo - 1e-3 * (hi - lo) : hi + 1e-3 * (hi - lo);
  auto offset_at = [&](double w, double a) {
    const double x = away + (at_fold(w) - away) * a;
    return o == 0 ? sa->Value(w, x) : sa->Value(x, w);
  };
  // The offset's part fitted: quintic across in `n` spans, along on the straight sheet's own knots (more of them where it needs).
  occ::handle<Geom_BSplineSurface> all;
  sb = occ::down_cast<Geom_BSplineSurface>(sb->Copy());
  int  n    = 2;
  auto flat = [](const std::vector<double>& knots, const std::vector<int>& mults) {
    std::vector<double> k;
    for (size_t i = 0; i < knots.size(); ++i)
      k.insert(k.end(), (size_t)mults[i], knots[i]);
    return k;
  };
  auto solved = [](int deg, const std::vector<double>& k, NCollection_Array1<gp_Pnt>& p) { // (points at the Greville places to poles)
    NCollection_Array1<double> K(1, (int)k.size()), at(1, p.Length());
    NCollection_Array1<int>    order(1, p.Length());
    order.Init(0);
    for (size_t i = 0; i < k.size(); ++i)
      K((int)i + 1) = k[i];
    BSplCLib::BuildSchoenbergPoints(deg, K, at);
    int bad = 0;
    BSplCLib::Interpolate(deg, K, at, order, p, bad);
    return bad == 0;
  };
  for (int round = 0;; ++round)
  {
    if (round == 8)
      return why = "not fitted", TopoDS_Face();
    const int           p = sb->UDegree(), np = sb->NbUPoles(), nq = 5 + n; // (C4 inside)
    std::vector<double> ku, kv;
    std::vector<int>    mu, mv;
    for (int i = 1; i <= sb->NbUKnots(); ++i)
      ku.push_back(sb->UKnot(i)), mu.push_back(sb->UMultiplicity(i));
    for (int i = 0; i <= n; ++i)
      kv.push_back((double)i / n), mv.push_back(i == 0 || i == n ? 6 : 1);
    const std::vector<double>  fu = flat(ku, mu), fv = flat(kv, mv);
    NCollection_Array2<gp_Pnt> P(1, np, 1, nq + 5);
    NCollection_Array1<double> FU(1, (int)fu.size()), FV(1, (int)fv.size()), gu(1, np), gv(1, nq);
    for (size_t i = 0; i < fu.size(); ++i)
      FU((int)i + 1) = fu[i];
    for (size_t i = 0; i < fv.size(); ++i)
      FV((int)i + 1) = fv[i];
    BSplCLib::BuildSchoenbergPoints(p, FU, gu), BSplCLib::BuildSchoenbergPoints(5, FV, gv);
    NCollection_Array1<gp_Pnt> col(1, np), row(1, nq);
    for (int j = 1; j <= nq; ++j)
    {
      for (int i = 1; i <= np; ++i)
        col(i) = offset_at(gu(i), gv(j));
      if (!solved(p, fu, col))
        return why = "not solved", TopoDS_Face();
      for (int i = 1; i <= np; ++i)
        P(i, j) = col(i);
    }
    for (int i = 1; i <= np; ++i)
    {
      for (int j = 1; j <= nq; ++j)
        row(j) = P(i, j);
      if (!solved(5, fv, row))
        return why = "not solved", TopoDS_Face();
      for (int j = 1; j < nq; ++j)
        P(i, j) = row(j);
      const gp_XYZ a = sb->Pole(i, 1).XYZ(), b = sb->Pole(i, 2).XYZ();
      for (int j = 0; j <= 5; ++j)
        P(i, nq + j) = gp_Pnt(a + (b - a) * (j / 5.0));
    }
    NCollection_Array1<double> uk(1, (int)ku.size()), vk(1, n + 2);
    NCollection_Array1<int>    um(1, (int)ku.size()), vm(1, n + 2);
    for (size_t i = 0; i < ku.size(); ++i)
      uk((int)i + 1) = ku[i], um((int)i + 1) = mu[i];
    for (int i = 0; i <= n; ++i)
      vk(i + 1) = kv[(size_t)i], vm(i + 1) = i == 0 ? 6 : i == n ? 5 : 1;
    vk(n + 2) = 2, vm(n + 2) = 6;
    all = new Geom_BSplineSurface(P, uk, vk, um, vm, p, 5);
    // (Between its knots: along, across.)
    std::vector<double> more;
    double              worst[2] = {0, 0};
    for (size_t i = 0; i + 1 < ku.size(); ++i)
    {
      double off = 0;
      if (ku[i + 1] < w0 || ku[i] > w1) // (no offset there, only its surface run on)
        continue;
      for (const double s : {0.17, 0.5, 0.83})
        for (int j = 0; j <= 4 * n; ++j)
        {
          const double w = ku[i] + (ku[i + 1] - ku[i]) * s, a = std::min(1.0, (j + 0.37) / (4 * n));
          off = std::max(off, all->Value(w, a).Distance(offset_at(w, a)));
        }
      worst[0] = std::max(worst[0], off);
      if (off > 5e-8)
        more.push_back(0.5 * (ku[i] + ku[i + 1]));
    }
    for (int i = 1; i <= np; i += std::max(1, np / 24)) // (at the places it was solved along: what is off there is across)
      for (int j = 0; j <= 8 * n && gu(i) >= w0 && gu(i) <= w1; ++j)
        worst[1] = std::max(worst[1], all->Value(gu(i), std::min(1.0, (j + 0.37) / (8 * n))).Distance(offset_at(gu(i), std::min(1.0, (j + 0.37) / (8 * n)))));
    if (worst[0] < 5e-8 && worst[1] < 5e-8)
      break;
    if (worst[1] > 2.5e-8)
      n *= 2;
    else
      for (const double w : more)
        sb->InsertUKnot(w, 1, 1e-12 * (b1 - b0), false);
    if (n > 32 || sb->NbUPoles() > 2000)
      return why = "too fine a fit", TopoDS_Face();
  }
  // Each side's curve carried over; the way each piece faces told by its normal there.
  std::vector<Side>                              ring;
  std::vector<std::function<gp_Pnt2d(double)>>   goes;
  int                                            facing = 0;
  auto                                           carry  = [&](const TopoDS_Face& f, bool line) {
    auto to = [&, line](const gp_Pnt2d& x) {
      if (line)
        return gp_Pnt2d(x.X(), 1 + (x.Y() - v0) / (v1 - v0));
      const double w = x.Coord(o + 1);
      return gp_Pnt2d(w, (x.Coord(c + 1) - away) / (at_fold(w) - away));
    };
    // (dw x da against its own dU x dV: for the lines the same; else by which way is along, and which way the fold is.)
    const bool turned = !line && ((o == 1) != (mid < away));
    const int  side   = (f.Orientation() == TopAbs_REVERSED) != turned ? -1 : 1;
    if (facing != 0 && facing != side)
      return false;
    facing = side;
    for (TopExp_Explorer x(f.Oriented(turned ? TopAbs_REVERSED : TopAbs_FORWARD), TopAbs_EDGE); x.More(); x.Next())
    {
      const TopoDS_Edge& e = TopoDS::Edge(x.Current());
      if (e.Orientation() == TopAbs_INTERNAL || shared.Contains(e))
        continue;
      double                          a, b;
      const occ::handle<Geom2d_Curve> pc = curve_in(e, f, a, b);
      if (pc.IsNull())
        return false;
      const bool up = e.Orientation() == TopAbs_FORWARD;
      goes.push_back([to, pc](double s) { return to(pc->Value(s)); });
      ring.push_back({e, {}, TopExp::FirstVertex(e, true), TopExp::LastVertex(e, true), goes.back()(up ? a : b), goes.back()(up ? b : a), false});
    }
    return true;
  };
  for (const TopoDS_Face& f : offs)
    if (!carry(f, false))
      return why = "sides facing two ways", TopoDS_Face();
  for (const TopoDS_Face& f : lines)
    if (!carry(f, true))
      return why = "sides facing two ways", TopoDS_Face();
  // (What parted two pieces of the one sheet goes.)
  for (size_t i = 0; i < ring.size(); ++i)
    for (size_t j = i + 1; j < ring.size(); ++j)
      if (ring[i].e.IsSame(ring[j].e) && ring[i].e.Orientation() != ring[j].e.Orientation() && ring[i].p.Distance(ring[j].q) < 1e-6 && ring[i].q.Distance(ring[j].p) < 1e-6)
      {
        ring.erase(ring.begin() + (long)j), ring.erase(ring.begin() + (long)i), goes.erase(goes.begin() + (long)j), goes.erase(goes.begin() + (long)i), --i;
        break;
      }
  // Their curves there. A side that ends by the fold, a hair from it but far in the parameters, is led on to where the next one
  // starts over its last bit: an area counts what a loop leaves open.
  for (size_t i = 0; i < ring.size(); ++i)
  {
    Side&  s = ring[i];
    double a, b, led[2] = {0, 0};
    BRep_Tool::Range(s.e, a, b);
    const bool up = s.e.Orientation() == TopAbs_FORWARD;
    for (int k = 0; k < 2; ++k) // (its start, its end)
    {
      gp_Pnt2d& mine = k == 0 ? s.p : s.q;
      double    best = 1e300, to = 0;
      for (const Side& n : ring)
        if (&n != &s && (k == 0 ? n.to.IsSame(s.from) : n.from.IsSame(s.to)))
          if (const gp_Pnt2d& y = k == 0 ? n.q : n.p; y.Distance(mine) < best)
            best = y.Distance(mine), to = y.Y();
      if (best < 0.1 && mine.Y() < to)
        led[(k == 0) == up ? 0 : 1] = to - mine.Y(), mine.SetY(to);
    }
    auto at = [&, i](double r) {
      gp_Pnt2d     x = goes[i](r);
      const double h = 0.02 * (b - a), l = std::max(0.0, 1 - (r - a) / h), m = std::max(0.0, 1 - (b - r) / h);
      x.SetY(x.Y() + led[0] * l * l * l * l + led[1] * m * m * m * m);
      return x;
    };
    std::vector<double> ks;
    for (int j = 0; j <= 8; ++j)
      ks.push_back(a + (b - a) * j / 8);
    if (led[0] > 0)
      ks.insert(ks.end(), {a + 0.005 * (b - a), a + 0.01 * (b - a), a + 0.02 * (b - a)});
    if (led[1] > 0)
      ks.insert(ks.end(), {b - 0.005 * (b - a), b - 0.01 * (b - a), b - 0.02 * (b - a)});
    std::sort(ks.begin(), ks.end());
    double off = 0;
    for (int round = 0;; ++round)
    {
      const int                          m = (int)ks.size();
      occ::handle<TColgp_HArray1OfPnt2d> q = new TColgp_HArray1OfPnt2d(1, m);
      occ::handle<TColStd_HArray1OfReal> r = new TColStd_HArray1OfReal(1, m);
      for (int j = 1; j <= m; ++j)
        r->SetValue(j, ks[(size_t)j - 1]), q->SetValue(j, at(ks[(size_t)j - 1]));
      Geom2dAPI_Interpolate g(q, r, false, 1e-15);
      g.Perform();
      if (!g.IsDone())
        return why = "a side not carried over", TopoDS_Face();
      s.pc = g.Curve();
      std::vector<double> next = {ks[0]};
      off = 0;
      for (size_t j = 0; j + 1 < ks.size(); ++j)
      {
        double here = 0;
        for (const double k : {0.0, 0.3, 0.5, 1.0})
        {
          const double   z = ks[j] + k * (ks[j + 1] - ks[j]);
          const gp_Pnt2d x = at(z), y = s.pc->Value(z), was = goes[i](z);
          const gp_Pnt   P = all->Value(y.X(), y.Y());
          here = std::max(here, P.Distance(all->Value(x.X(), x.Y())));
          off  = std::max(off, P.Distance(all->Value(was.X(), was.Y())));
        }
        if (here > 3e-8)
          next.push_back(0.5 * (ks[j] + ks[j + 1]));
        next.push_back(ks[j + 1]);
      }
      if (next.size() == ks.size())
        break;
      if (round == 12 || next.size() > 2000)
        return why = "a side not carried over", TopoDS_Face();
      ks = std::move(next);
    }
    if (off > 1e-7 + 2 * std::max(BRep_Tool::Tolerance(s.from), BRep_Tool::Tolerance(s.to)))
      return why = "a side led too away", TopoDS_Face();
    const double tol = BRep_Tool::Tolerance(s.e) + (off > 1e-7 ? 1.05 * off : 0.0);
    bld.UpdateEdge(s.e, s.pc, all, TopLoc_Location(), tol);
    bld.UpdateVertex(s.from, tol), bld.UpdateVertex(s.to, tol);
  }
  const TopoDS_Face f = face_round(all, ring, 1e-4);
  if (f.IsNull())
    return why = "not one face", f;
  return TopoDS::Face(f.Oriented(facing < 0 ? TopAbs_REVERSED : TopAbs_FORWARD));
}

// A face's outline in its parameters, each edge in up to 256 straight pieces: where it is inside along a line of constant u.
struct Outline
{
  std::vector<std::pair<gp_Pnt2d, gp_Pnt2d>> pieces;
  explicit Outline(const TopoDS_Face& f)
  {
    for (TopExp_Explorer w(f.Oriented(TopAbs_FORWARD), TopAbs_EDGE); w.More(); w.Next())
    {
      double                          a, b;
      const occ::handle<Geom2d_Curve> c = curve_in(TopoDS::Edge(w.Current()), f, a, b);
      if (c.IsNull())
        continue;
      const int n    = c->IsKind(STANDARD_TYPE(Geom2d_Line)) ? 1 : 256;
      gp_Pnt2d  from = c->Value(a);
      for (int i = 1; i <= n; ++i)
      {
        const gp_Pnt2d to = c->Value(a + (b - a) * i / n);
        pieces.emplace_back(from, to), from = to;
      }
    }
  }
  // (An odd crossing, a gap at a corner: all of the line counts, so no point of the face is left out.)
  std::vector<std::pair<double, double>> at(double u) const
  {
    std::vector<double> v;
    for (const auto& [p, q] : pieces)
      if ((p.X() <= u) != (q.X() <= u))
        v.push_back(p.Y() + (q.Y() - p.Y()) * (u - p.X()) / (q.X() - p.X()));
    if (v.size() % 2 == 1)
      return {{-1e300, 1e300}};
    std::sort(v.begin(), v.end());
    std::vector<std::pair<double, double>> runs;
    for (size_t i = 0; i + 1 < v.size(); i += 2)
      runs.emplace_back(v[i], v[i + 1]);
    return runs;
  }
};

// Whether the cavity's faces, but those in the opening, all stay well inside the part: points on them nowhere further
// apart than the wall is thick, each at least 0.7 of it from every kept face, so that nothing between them gets out.
bool well_inside(const std::vector<TopoDS_Face>& inner, const std::vector<Kept>& kept, double t)
{
  std::vector<gp_Pnt> net;
  for (const TopoDS_Face& f : inner)
  {
    const BRepAdaptor_Surface on(f);
    double                    u0, u1, v0, v1, du = 0, dv = 0;
    BRepTools::UVBounds(f, u0, u1, v0, v1);
    for (int i = 0; i < 81; ++i)
    {
      gp_Pnt p;
      gp_Vec a, b;
      on.D1(u0 + (u1 - u0) * (i % 9) / 8.0, v0 + (v1 - v0) * (i / 9) / 8.0, p, a, b);
      du = std::max(du, a.Magnitude()), dv = std::max(dv, b.Magnitude());
    }
    const double nu = std::ceil(1.2 * du * (u1 - u0) / (0.7 * t)), nv = std::ceil(1.2 * dv * (v1 - v0) / (0.7 * t));
    if (!(nu >= 1 && nv >= 1 && nu * nv < 40000))
      return false;
    const Outline in(f);
    for (int i = 0; i < (int)nu; ++i)
    {
      const double                                 u    = u0 + (u1 - u0) * (i + 0.5) / nu;
      const std::vector<std::pair<double, double>> runs = in.at(u);
      for (int j = 0; j < (int)nv; ++j)
        if (const double v = v0 + (v1 - v0) * (j + 0.5) / nv; std::any_of(runs.begin(), runs.end(), [&](const auto& r) { return v > r.first && v < r.second; }))
          net.push_back(on.Value(u, v));
    }
    for (TopExp_Explorer x(f, TopAbs_EDGE); x.More(); x.Next())
    {
      if (BRep_Tool::Degenerated(TopoDS::Edge(x.Current())))
        continue;
      const BRepAdaptor_Curve c(TopoDS::Edge(x.Current()));
      const double            a = c.FirstParameter(), b = c.LastParameter();
      double                  d = 0;
      for (int i = 0; i <= 16; ++i)
      {
        gp_Pnt p;
        gp_Vec v;
        c.D1(a + (b - a) * i / 16.0, p, v), d = std::max(d, v.Magnitude());
      }
      const double n = std::ceil(1.2 * d * (b - a) / (0.5 * t));
      if (!(n < 40000))
        return false;
      for (int i = 0; i <= (int)n; ++i)
        net.push_back(c.Value(a + (b - a) * i / std::max(1.0, n)));
    }
  }
  std::vector<char> ok(kept.size(), 0);
  OSD_Parallel::For(0, (int)kept.size(), [&](int k) {
    try
    {
      Bnd_Box box;
      BRepBndLib::Add(kept[(size_t)k].face, box);
      box.Enlarge(0.7 * t);
      const Spread                                spread(kept[(size_t)k].face);
      const occ::handle<Geom_Surface>             s = BRep_Tool::Surface(kept[(size_t)k].face);
      std::unique_ptr<GeomAPI_ProjectPointOnSurf> foot;
      for (const gp_Pnt& p : net)
      {
        if (box.IsOut(p))
          continue;
        if (spread.in)
        {
          if (spread.from(p) < 0.7 * t)
            return;
          continue;
        }
        // (The whole surface is nowhere further off than the face.)
        if (!foot)
          foot = std::make_unique<GeomAPI_ProjectPointOnSurf>(p, s);
        else
          foot->Perform(p);
        if (foot->IsDone() && foot->NbPoints() > 0 && foot->LowerDistance() >= 0.7 * t)
          continue;
        BRepExtrema_DistShapeShape dd(BRepBuilderAPI_MakeVertex(p).Vertex(), kept[(size_t)k].face);
        if (!dd.IsDone() || dd.NbSolution() < 1 || dd.Value() < 0.7 * t)
          return;
      }
      ok[(size_t)k] = 1;
    }
    catch (const Standard_Failure&)
    {
    }
  });
  return std::all_of(ok.begin(), ok.end(), [](char x) { return x != 0; });
}

// Brings a face's inner loops that lie a whole turn beside its outer one on a closed surface back into it. (The fuse may leave
// a window's curves so, and the face then counts as broken.)
static void loops_in_turn(const TopoDS_Shape& shape)
{
  TopTools_IndexedDataMapOfShapeListOfShape at;
  TopExp::MapShapesAndAncestors(shape, TopAbs_EDGE, TopAbs_FACE, at);
  for (TopExp_Explorer x(shape, TopAbs_FACE); x.More(); x.Next())
  {
    const TopoDS_Face               f = TopoDS::Face(x.Current().Oriented(TopAbs_FORWARD));
    TopLoc_Location                 place;
    const occ::handle<Geom_Surface> on = BRep_Tool::Surface(f, place);
    if (f.NbChildren() < 2 || on.IsNull() || (!on->IsUPeriodic() && !on->IsVPeriodic()))
      continue;
    TopoDS_Shape rim;
    double       u0 = 0, u1 = 0, v0 = 0, v1 = 0;
    for (TopoDS_Iterator w(f); w.More(); w.Next())
    {
      double a0, a1, b0, b1;
      if (w.Value().ShapeType() != TopAbs_WIRE)
        continue;
      BRepTools::UVBounds(f, TopoDS::Wire(w.Value()), a0, a1, b0, b1);
      if (rim.IsNull() || (a1 - a0) * (b1 - b0) > (u1 - u0) * (v1 - v0))
        rim = w.Value(), u0 = a0, u1 = a1, v0 = b0, v1 = b1;
    }
    for (TopoDS_Iterator w(f); w.More(); w.Next())
    {
      if (w.Value().ShapeType() != TopAbs_WIRE || w.Value().IsSame(rim))
        continue;
      double a0, a1, b0, b1;
      BRepTools::UVBounds(f, TopoDS::Wire(w.Value()), a0, a1, b0, b1);
      const double   du = on->IsUPeriodic() ? on->UPeriod() * std::round((u0 + u1 - a0 - a1) / 2 / on->UPeriod()) : 0;
      const double   dv = on->IsVPeriodic() ? on->VPeriod() * std::round((v0 + v1 - b0 - b1) / 2 / on->VPeriod()) : 0;
      const double   s  = 1e-6;
      const auto     in = [&](double u, double v) { return a0 + u > u0 - s && a1 + u < u1 + s && b0 + v > v0 - s && b1 + v < v1 + s; };
      bool           ok = (du != 0 || dv != 0) && !in(0, 0) && in(du, dv);
      // (Another face on the surface goes by the same curves.)
      for (TopExp_Explorer e(w.Value(), TopAbs_EDGE); e.More() && ok; e.Next())
        for (const TopoDS_Shape& g : at.FindFromKey(e.Current()))
        {
          TopLoc_Location there;
          ok = ok && (g.IsSame(f) || BRep_Tool::Surface(TopoDS::Face(g), there) != on || !there.IsEqual(place)) && !seam_in(TopoDS::Edge(e.Current()), f);
        }
      if (!ok)
        continue;
      ShapeIMap edges;
      TopExp::MapShapes(w.Value(), TopAbs_EDGE, edges);
      for (int i = 1; i <= edges.Extent(); ++i)
      {
        double                          from, to;
        const TopoDS_Edge&              e = TopoDS::Edge(edges(i));
        const occ::handle<Geom2d_Curve> c = curve_in(e, f, from, to);
        if (c.IsNull())
          continue;
        const occ::handle<Geom2d_Curve> moved = occ::down_cast<Geom2d_Curve>(c->Copy());
        moved->Translate(gp_Vec2d(du, dv));
        BRep_Builder().UpdateEdge(e, moved, f, BRep_Tool::Tolerance(e));
      }
    }
  }
}

// The part without its cavity, no cut made: a removed face gets the cavity's openings in it as holes, and the cavity's
// other faces join the part's own. False where they don't plainly make one part (the cut then tells).
bool hollowed(const TopoDS_Shape& solid, const TopoDS_Shape& cavity, const std::vector<TopoDS_Shape>& removed, const std::vector<Kept>& kept, double t,
              TopoDS_Shape& wall, BRepTools_History& history)
{
  TopExp_Explorer only(solid, TopAbs_SOLID);
  if (!only.More() || only.Current().Orientation() != TopAbs_FORWARD)
    return false;
  const TopoDS_Shape part = only.Current();
  if (only.Next(); only.More())
    return false;
  std::vector<std::vector<TopoDS_Face>> mouths(removed.size());
  std::vector<TopoDS_Face>              inner;
  for (TopExp_Explorer x(cavity, TopAbs_FACE); x.More(); x.Next())
  {
    const TopoDS_Face&        f = TopoDS::Face(x.Current());
    const BRepAdaptor_Surface on(f);
    bool                      open = false;
    for (size_t k = 0; k < removed.size() && !open && on.GetType() == GeomAbs_Plane; ++k)
    {
      const BRepAdaptor_Surface at(TopoDS::Face(removed[k]));
      gp_Pnt                    p;
      gp_Dir                    n;
      if (at.GetType() != GeomAbs_Plane || !at.Plane().Axis().IsParallel(on.Plane().Axis(), 1e-9) || at.Plane().Distance(on.Plane().Location()) > 1e-9 || !point_in(f, p, n))
        continue;
      if (BRepClass_FaceClassifier(TopoDS::Face(removed[k]), p, 1e-7).State() == TopAbs_IN)
        mouths[k].push_back(f), open = true;
    }
    if (!open)
      inner.push_back(f);
  }
  if (inner.empty() || std::all_of(mouths.begin(), mouths.end(), [](const auto& m) { return m.empty(); }) || !well_inside(inner, kept, t))
    return false;
  BRep_Builder bld;
  TopoDS_Solid out;
  bld.MakeSolid(out);
  bool joined = false;
  for (TopExp_Explorer s(part, TopAbs_SHELL); s.More(); s.Next())
  {
    if (s.Current().Orientation() != TopAbs_FORWARD)
      return false;
    TopoDS_Shell sh;
    bool         here = false;
    bld.MakeShell(sh);
    for (TopExp_Explorer x(s.Current(), TopAbs_FACE); x.More(); x.Next())
    {
      const TopoDS_Face& f = TopoDS::Face(x.Current());
      size_t             k = 0;
      while (k < removed.size() && (mouths[k].empty() || !removed[k].IsSame(f)))
        ++k;
      if (k == removed.size())
      {
        bld.Add(sh, f);
        continue;
      }
      const TopoDS_Shape fwd  = f.Oriented(TopAbs_FORWARD);
      TopoDS_Shape       ring = fwd.EmptyCopied();
      for (TopoDS_Iterator w(fwd); w.More(); w.Next())
        bld.Add(ring, w.Value());
      for (const TopoDS_Face& m : mouths[k])
      {
        // (An island in the opening: more than one face is left of this one.)
        if (m.NbChildren() != 1)
          return false;
        for (TopExp_Explorer w(m, TopAbs_WIRE); w.More(); w.Next())
          bld.Add(ring, f.Orientation() == TopAbs_REVERSED ? w.Current() : w.Current().Reversed());
      }
      ring.Orientation(f.Orientation());
      bld.Add(sh, ring);
      history.AddModified(f, ring);
      here = true;
    }
    if (here && joined)
      return false;
    if (here)
      for (const TopoDS_Face& f : inner)
        bld.Add(sh, f.Reversed());
    joined = joined || here;
    if (!BRep_Tool::IsClosed(sh))
      return false;
    sh.Closed(true);
    bld.Add(out, sh);
  }
  if (!joined || !BRepCheck_Analyzer(out).IsValid())
    return false;
  wall = out;
  return true;
}

// What a try of the sheets found out for the next: `settled`, one without the sheets that bound no cavity is no use (some fold
// and all were made, or the faces' own offsets fail); `waits`, none folds, so not its turn yet; `fault`, the faces any of whose
// sheets it broke at (empty: not known); `dead`, which kept faces' sheets bound no cavity, once looked for.
struct Tried
{
  bool                     settled = false, waits = false;
  std::vector<TopoDS_Face> fault;
  std::vector<char>        dead;
  bool                     nothing = false; // (all the sheets there, and every cell they cut the wall's)
  bool                     early   = false; // (the slabs still to come)
  bool                     large = false;                // (a large part: first without the sheets that bound no cavity)
  bool                     costly = false;               // (a sheet of many spans: those that may bound the cavity, or none)
  uint64_t                 making = UINT64_MAX;          // (given up for good when making the sheets takes more steps)
  bool                     after_slabs = false;          // (nothing here the slabs don't build sooner)
};

// A flat side of the cavity level with an outer face it meets is one face with it, as live has them (a cavity that opens
// through a step as high as the wall is thick); the part's own faces stay as they are. The merge's history, those outer
// faces in `outer`, or none.
static occ::handle<BRepTools_History> join_level_sides(const TopoDS_Shape& solid, const occ::handle<BRepTools_History>& history, TopoDS_Shape& wall, ShapeIMap& outer)
{
  ShapeIMap own;
  for (TopExp_Explorer x(solid, TopAbs_FACE); x.More(); x.Next())
  {
    const NCollection_List<TopoDS_Shape> now = history->Modified(x.Current());
    if (now.IsEmpty() && !history->IsRemoved(x.Current()))
      own.Add(x.Current());
    for (const TopoDS_Shape& f : now)
      own.Add(f);
  }
  const auto level = [&](const TopoDS_Shape& a, const TopoDS_Shape& b) {
    if (own.Contains(a) == own.Contains(b))
      return false;
    const BRepAdaptor_Surface p(TopoDS::Face(a)), q(TopoDS::Face(b));
    if (p.GetType() != GeomAbs_Plane || q.GetType() != GeomAbs_Plane)
      return false;
    const auto out = [](const BRepAdaptor_Surface& on, const TopoDS_Shape& f) {
      const gp_Pln pl = on.Plane();
      const gp_Dir n  = pl.XAxis().Direction().Crossed(pl.YAxis().Direction());
      return f.Orientation() == TopAbs_REVERSED ? n.Reversed() : n;
    };
    return out(p, a).IsEqual(out(q, b), 1e-9) && p.Plane().Distance(q.Plane().Location()) < 1e-9;
  };
  TopTools_IndexedDataMapOfShapeListOfShape by;
  TopExp::MapShapesAndAncestors(wall, TopAbs_EDGE, TopAbs_FACE, by);
  std::vector<TopoDS_Shape> stay, joined;
  for (int i = 1; i <= by.Extent(); ++i)
    if (by(i).Extent() == 2 && level(by(i).First(), by(i).Last()))
      joined.push_back(own.Contains(by(i).First()) ? by(i).First() : by(i).Last());
    else
      stay.push_back(by.FindKey(i));
  if (joined.empty())
    return {};
  ShapeUpgrade_UnifySameDomain un(wall, true, true, false);
  for (const TopoDS_Shape& e : stay)
    un.KeepShape(e);
  un.Build();
  const TopoDS_Shape one = un.Shape();
  const double       was = volume_of(wall);
  if (one.IsNull() || one.ShapeType() != wall.ShapeType() || !BRepCheck_Analyzer(one).IsValid() || std::abs(volume_of(one) - was) > 1e-6 * was)
    return {};
  for (const TopoDS_Shape& f : joined)
    for (const TopoDS_Shape& g : un.History()->Modified(f))
      outer.Add(g);
  wall = one;
  return un.History();
}

// `less`: without the sheets that bound no cavity.
// The sheets a removed face opens the part by: its plane, cylinder or cone run on past it by `run` (one wider than half a
// turn in two), a free-form one as it is, where the part turns off it everywhere (a wall can't end past it).
static bool opening_sheets(const TopoDS_Shape& solid, const TopoDS_Face& f, double run, std::vector<Sheet>& sheets)
{
  const BRepAdaptor_Surface on(f, false);
  const auto                kind = on.GetType();
  double                    u0, u1, v0, v1;
  BRepTools::UVBounds(f, u0, u1, v0, v1);
  double     on_v[2] = {run, run}; // (how far past each end)
  const auto add     = [&](double a, double b) {
    BRepBuilderAPI_MakeFace mf(BRep_Tool::Surface(f), a, b, v0 - on_v[0], v1 + on_v[1], 1e-9);
    if (mf.IsDone())
      sheets.push_back({mf.Face(), TopoDS_Face(), 0});
    return mf.IsDone();
  };
  if (kind == GeomAbs_Plane)
    return add(u0 - run, u1 + run);
  if (kind == GeomAbs_Cylinder || kind == GeomAbs_Cone)
  {
    double r = kind == GeomAbs_Cylinder ? on.Cylinder().Radius() : 0;
    if (kind == GeomAbs_Cone)
    {
      // (No further than the cone's tip, where it closes by itself.)
      const double sn = std::sin(on.Cone().SemiAngle()), r0 = on.Cone().RefRadius() + v0 * sn, r1 = on.Cone().RefRadius() + v1 * sn, tip = -on.Cone().RefRadius() / sn;
      if (r0 * r1 <= 0)
        return false;
      if (std::abs(r0) < std::abs(r1))
        on_v[0] = std::min(run, v0 - tip > 0 ? v0 - tip : run);
      else
        on_v[1] = std::min(run, tip - v1 > 0 ? tip - v1 : run);
      r = std::min(std::abs(r0), std::abs(r1));
    }
    const double more = std::min(run / r, std::max(0.0, M_PI - 0.5 * (u1 - u0)));
    // (Not past an end along which its neighbours run into it smoothly: the walls end in their rims there.)
    ShapeAncMap  by;
    TopExp::MapShapesAndAncestors(solid, TopAbs_EDGE, TopAbs_FACE, by);
    bool         rims[2] = {false, false}, sharp[2] = {false, false};
    for (TopExp_Explorer e(f, TopAbs_EDGE); e.More(); e.Next())
    {
      const TopoDS_Edge&              x = TopoDS::Edge(e.Current());
      double                          a, b;
      const occ::handle<Geom2d_Curve> c = curve_in(x, f, a, b);
      const int                       i = by.FindIndex(x);
      if (c.IsNull() || i == 0 || by(i).Extent() != 2 || std::abs(c->Value(a).X() - c->Value(b).X()) > 1e-6)
        continue;
      for (int k = 0; k < 2; ++k)
        if (std::abs(c->Value(a).X() - (k == 0 ? u0 : u1)) < 1e-6)
        {
          double lo, hi;
          normals_apart(x, TopoDS::Face(by(i).First()), TopoDS::Face(by(i).Last()), lo, hi);
          (hi <= 1 ? rims : sharp)[k] = true;
        }
    }
    u0 -= rims[0] && !sharp[0] ? 0 : more, u1 += rims[1] && !sharp[1] ? 0 : more;
    return u1 - u0 < 0.95 * M_PI ? add(u0, u1) : add(u0, 0.5 * (u0 + u1)) && add(0.5 * (u0 + u1), u1);
  }
  const bool ring = kind == GeomAbs_Torus && u1 - u0 > 2 * M_PI - 1e-6 && v1 - v0 < M_PI;
  if (!ring && ((on.IsUClosed() && u1 - u0 > 0.95 * (on.LastUParameter() - on.FirstUParameter())) || (on.IsVClosed() && v1 - v0 > 0.95 * (on.LastVParameter() - on.FirstVParameter()))))
    return false;
  ShapeAncMap ef;
  TopExp::MapShapesAndAncestors(solid, TopAbs_EDGE, TopAbs_FACE, ef);
  for (TopExp_Explorer e(f, TopAbs_EDGE); e.More(); e.Next())
  {
    const TopoDS_Edge& x = TopoDS::Edge(e.Current());
    if (BRep_Tool::Degenerated(x))
      continue;
    const int i = ef.FindIndex(x);
    if (i == 0 || ef(i).Extent() != 2)
      return false;
    const TopoDS_Face A = TopoDS::Face(ef(i).First()), B = TopoDS::Face(ef(i).Last());
    if (A.IsSame(B)) // (its seam)
      continue;
    // (Where a neighbour runs into it smoothly, the wall ends in its rim from that very edge.)
    double lo, hi;
    normals_apart(x, A, B, lo, hi);
    if (hi > 1 && !outward_edge(x, A, B))
      return false;
  }
  if (ring)
  {
    on_v[0] = on_v[1] = 0;
    return add(0, M_PI) && add(M_PI, 2 * M_PI);
  }
  sheets.push_back({f, TopoDS_Face(), 0});
  return true;
}

// Where a kept face runs on smoothly into a removed one all the way round an edge (`none`: it doesn't), its wall ends in a
// flat rim, normal to it there: a plane, cylinder or cone round the edge, a circle, from `run` outside the part to `t`
// inside, in halves.
static bool ring_at_opening(const TopoDS_Edge& e, const TopoDS_Face& kept, const TopoDS_Face& removed, double run, double t, std::vector<Sheet>& sheets, bool& none)
{
  double lo, hi;
  normals_apart(e, kept, removed, lo, hi);
  none = hi > 1;
  if (none)
    return false;
  const BRepAdaptor_Curve c(e);
  if (c.GetType() != GeomAbs_Circle)
    return false;
  double                          s0, s1;
  const occ::handle<Geom2d_Curve> on = curve_in(e, kept, s0, s1);
  const BRepAdaptor_Surface       k(kept, false);
  const gp_Ax2                    ax = c.Circle().Position();
  const double                    r  = c.Circle().Radius();
  double                          up = 0, out = 0; // the way into the part, along the axis and off it
  for (int i = 0; i < 8; ++i)
  {
    const gp_Pnt2d q = on->Value(s0 + (s1 - s0) * (i + 0.5) / 8);
    gp_Pnt         p;
    gp_Vec         du, dv;
    k.D1(q.X(), q.Y(), p, du, dv);
    gp_Vec w = du.Crossed(dv);
    if (w.Magnitude() < 1e-20)
      return false;
    w.Normalize();
    if (kept.Orientation() != TopAbs_REVERSED)
      w.Reverse();
    const double u = w.Dot(gp_Vec(ax.Direction())), o = w.Dot(gp_Vec(ax.Location(), p)) / r;
    if (i > 0 && std::hypot(u - up, o - out) > 1e-4)
      return false;
    up = u, out = o;
  }
  // (Both its ends on this side of the axis.)
  const double x0 = out * -run + r < 0 ? -r / out : -run, x1 = out * t + r < 0 ? -r / out : t;
  occ::handle<Geom_Surface> s;
  double                    v0 = x0, v1 = x1;
  if (std::abs(out) < 1e-4)
    s = new Geom_CylindricalSurface(gp_Ax3(ax), r), v0 = std::min(x0 * up, x1 * up), v1 = std::max(x0 * up, x1 * up);
  else if (std::abs(up) < 1e-4)
  {
    // (A ring of a plane.)
    const double a = std::min(r + x0 * out, r + x1 * out), b = std::max(r + x0 * out, r + x1 * out);
    BRepBuilderAPI_MakeFace f(gp_Pln(gp_Ax3(ax)), BRepBuilderAPI_MakeWire(BRepBuilderAPI_MakeEdge(gp_Circ(ax, b)).Edge()).Wire(), true);
    if (!f.IsDone())
      return false;
    if (a > 1e-7)
      f.Add(TopoDS::Wire(BRepBuilderAPI_MakeWire(BRepBuilderAPI_MakeEdge(gp_Circ(ax, a)).Edge()).Wire().Reversed()));
    sheets.push_back({f.Face(), kept, 0, true, {}, true});
  }
  else
  {
    const double way = up > 0 ? 1 : -1;
    s                = new Geom_ConicalSurface(gp_Ax3(ax), std::atan(out / up), r);
    v0 = std::min(x0 * way, x1 * way), v1 = std::max(x0 * way, x1 * way);
  }
  const size_t from = s.IsNull() ? sheets.size() - 1 : sheets.size();
  for (int h = 0; h < 2 && !s.IsNull(); ++h)
  {
    const BRepBuilderAPI_MakeFace f(s, M_PI * h, M_PI * (h + 1), v0, v1, 1e-9);
    if (!f.IsDone())
      return false;
    sheets.push_back({f.Face(), kept, 0, true, {}, true});
  }
  // (Its way out: off the removed face.)
  TopoDS_Edge er;
  for (TopExp_Explorer x(removed, TopAbs_EDGE); x.More(); x.Next())
    if (x.Current().IsSame(e))
      er = TopoDS::Edge(x.Current());
  const BRepAdaptor_Surface rs(removed);
  double                    r0, r1;
  const gp_Pnt2d            q = curve_in(e, removed, r0, r1)->Value(0.5 * (s0 + s1));
  gp_Pnt                    p;
  gp_Vec                    du, dv, d1;
  rs.D1(q.X(), q.Y(), p, du, dv);
  const gp_Vec n = du.Crossed(dv) * (removed.Orientation() == TopAbs_REVERSED ? -1 : 1);
  c.D1(0.5 * (s0 + s1), p, d1);
  const gp_Vec into = n.Crossed(d1) * (er.Orientation() == TopAbs_REVERSED ? -1 : 1);
  if (into.Magnitude() < 1e-20)
    return false;
  for (size_t i = from; i < sheets.size(); ++i)
  {
    double u, v;
    if (s.IsNull())
      ElSLib::Parameters(gp_Pln(gp_Ax3(ax)), p, u, v);
    else
      ElSLib::CylinderParameters(gp_Ax3(ax), r, p, u, v), v = 0;
    BRepAdaptor_Surface(sheets[i].face, false).D1(u, v, p, du, dv);
    sheets[i].outward = du.Crossed(dv).Dot(into) > 0 ? -1 : 1;
  }
  return true;
}

// The cells of a split, each hollow in the cell it lies in: OCCT can find a hollow that lies round a small cell with a cone's
// tip "inside" that cell. Such a one goes to the smallest other cell round it, or to none if it is the space outside.
static std::vector<TopoDS_Shape> cells_of(const TopoDS_Shape& split)
{
  const auto box = [](const TopoDS_Shape& s) {
    Bnd_Box b;
    BRepBndLib::Add(s, b, false);
    return b;
  };
  const auto round = [](const Bnd_Box& a, const Bnd_Box& b) { // (whether a lies round b)
    if (a.IsVoid() || b.IsVoid())
      return false;
    const gp_Pnt p = a.CornerMin(), q = a.CornerMax(), l = b.CornerMin(), h = b.CornerMax();
    return p.X() < l.X() && p.Y() < l.Y() && p.Z() < l.Z() && q.X() > h.X() && q.Y() > h.Y() && q.Z() > h.Z();
  };
  std::vector<TopoDS_Shape> cells;
  std::vector<Bnd_Box>      boxes; // (each one's first shell is its outer one)
  std::vector<TopoDS_Shape> stray;
  BRep_Builder              bb;
  for (TopExp_Explorer c(split, TopAbs_SOLID); c.More(); c.Next())
  {
    TopoDS_Iterator   own(c.Current());
    TopoDS_Solid      r;
    const Bnd_Box     mine = own.More() ? box(own.Value()) : Bnd_Box();
    const size_t      had  = stray.size();
    bb.MakeSolid(r);
    for (bool first = true; own.More(); own.Next(), first = false)
      if (!first && round(box(own.Value()), mine))
        stray.push_back(own.Value());
      else
        bb.Add(r, own.Value());
    cells.push_back(stray.size() > had ? TopoDS_Shape(r) : c.Current());
    boxes.push_back(mine);
  }
  for (const TopoDS_Shape& s : stray)
  {
    const Bnd_Box b  = box(s);
    int           at = -1;
    for (int k = 0; k < (int)cells.size(); ++k)
      if (round(boxes[k], b) && (at < 0 || boxes[k].SquareExtent() < boxes[at].SquareExtent()))
        at = k;
    if (at < 0)
      continue;
    TopoDS_Solid r;
    bb.MakeSolid(r);
    for (TopoDS_Iterator x(cells[at]); x.More(); x.Next())
      bb.Add(r, x.Value());
    bb.Add(r, s), cells[at] = r;
  }
  return cells;
}

// A cone's piece that comes to the tip between two edges with no degenerate edge there (the general fuse leaves it out
// where the cone's own sheet ran on past its tip): the piece with that edge; null for any other face.
static TopoDS_Shape with_its_tip(const TopoDS_Shape& face)
{
  const TopoDS_Face         f = TopoDS::Face(face.Oriented(TopAbs_FORWARD));
  const BRepAdaptor_Surface s(f, false);
  if (s.GetType() != GeomAbs_Cone)
    return {};
  const gp_Pnt tip = s.Cone().Apex();
  BRep_Builder bb;
  TopoDS_Shape nf  = f.EmptyCopied();
  bool         has = false;
  for (TopoDS_Iterator w(f); w.More(); w.Next())
  {
    std::vector<gp_Pnt2d> in, out;
    TopoDS_Vertex         at;
    bool                  there = false;
    if (w.Value().ShapeType() == TopAbs_WIRE)
      for (TopoDS_Iterator x(w.Value()); x.More(); x.Next())
      {
        const TopoDS_Edge   e = TopoDS::Edge(x.Value());
        const TopoDS_Vertex a = TopExp::FirstVertex(e, true), b = TopExp::LastVertex(e, true);
        double              p = 0, q = 0;
        const auto          c = curve_in(e, f, p, q);
        there                 = there || BRep_Tool::Degenerated(e);
        if (c.IsNull() || BRep_Tool::Degenerated(e))
          continue;
        const bool back = e.Orientation() == TopAbs_REVERSED;
        for (const bool end : {false, true})
          if (const TopoDS_Vertex& v = end ? b : a; !v.IsNull() && BRep_Tool::Pnt(v).Distance(tip) <= BRep_Tool::Tolerance(v))
            (end ? in : out).push_back(c->Value(end == back ? p : q)), at = v;
      }
    if (there || in.size() != 1 || out.size() != 1 || std::abs(in[0].X() - out[0].X()) < 1e-9 || std::abs(in[0].Y() - out[0].Y()) > 1e-6)
    {
      bb.Add(nf, w.Value());
      continue;
    }
    const double wide = out[0].X() - in[0].X();
    TopoDS_Edge  none;
    bb.MakeEdge(none);
    bb.UpdateEdge(none, new Geom2d_Line(in[0], gp_Dir2d(wide, 0)), f, BRep_Tool::Tolerance(at));
    bb.Add(none, at.Oriented(TopAbs_FORWARD)), bb.Add(none, at.Oriented(TopAbs_REVERSED));
    bb.Range(none, f, 0, std::abs(wide)), bb.Degenerated(none, true);
    TopoDS_Shape nw = w.Value().EmptyCopied();
    for (TopoDS_Iterator x(w.Value()); x.More(); x.Next())
      bb.Add(nw, x.Value());
    bb.Add(nw, none), nw.Closed(true), bb.Add(nf, nw);
    has = true;
  }
  return has ? nf : TopoDS_Shape();
}

// While the sheets are made: past `limit` the work stops there, and no other try follows (`settled`).
struct ScopedMaking
{
  const uint64_t whole = t_work->limit;
  bool&          settled;
  ScopedMaking(uint64_t limit, bool& settled_) : settled(settled_) { t_work->limit = limit; }
  ~ScopedMaking()
  {
    settled       = settled || t_work->hit;
    t_work->limit = whole;
  }
  ScopedMaking(const ScopedMaking&)            = delete;
  ScopedMaking& operator=(const ScopedMaking&) = delete;
};

static bool by_sheets(const TopoDS_Shape& solid, const std::vector<TopoDS_Shape>& removed, double t, TopoDS_Shape& result, occ::handle<BRepTools_History>& history,
                      std::vector<std::pair<TopoDS_Shape, TopoDS_Shape>>& faces, std::string& why, bool folding, bool less, Tried& tried)
{
  const bool dbg  = std::getenv("NOSHAPE_SHELL_DEBUG") != nullptr;
  auto       last = std::chrono::steady_clock::now();
  auto       lap  = [&](const char* what) {
    const auto now = std::chrono::steady_clock::now();
    if (dbg)
      std::fprintf(stderr, "sheets: %s %.0f ms, %llu steps\n", what, std::chrono::duration<double, std::milli>(now - last).count(), t_work != nullptr ? (unsigned long long)t_work->used : 0ull);
    last = now;
  };
  ShapeIMap rm;
  for (const TopoDS_Shape& f : removed)
    rm.Add(f);
  std::vector<Sheet> sheets;
  std::vector<Kept>  faces_kept;
  TopoDS_Compound    kept;
  BRep_Builder       bld;
  bld.MakeCompound(kept);
  // (As far as two faces' offsets take to meet round a sharp edge, 8.8 walls where 13 degrees are left between them.)
  double      run   = 4 * t;
  ShapeAncMap sharp;
  TopExp::MapShapesAndAncestors(solid, TopAbs_EDGE, TopAbs_FACE, sharp);
  for (int i = 1; i <= sharp.Extent(); ++i)
  {
    const TopoDS_Edge& e = TopoDS::Edge(sharp.FindKey(i));
    if (BRep_Tool::Degenerated(e) || sharp(i).Extent() != 2 || sharp(i).First().IsSame(sharp(i).Last()) || rm.Contains(sharp(i).First()) || rm.Contains(sharp(i).Last()))
      continue;
    const TopoDS_Face A = TopoDS::Face(sharp(i).First()), B = TopoDS::Face(sharp(i).Last());
    double            lo, hi;
    normals_apart(e, A, B, lo, hi);
    if (hi > 140 && hi < 172 && inward_edge(e, A, B))
      run = std::max(run, t * (1 + 1.1 * std::tan(hi * M_PI / 360)));
  }
  for (TopExp_Explorer x(solid, TopAbs_FACE); x.More(); x.Next())
  {
    const TopoDS_Face& f = TopoDS::Face(x.Current());
    if (!rm.Contains(f))
    {
      bld.Add(kept, f);
      faces_kept.emplace_back();
      Kept& K = faces_kept.back();
      if (!kept_of(f, t, run, K, why))
        return tried.settled = true, false;
      // (A cone cut in two along its seam: one sheet all the way round is both pieces'.)
      if (K.all_round && std::any_of(faces_kept.begin(), faces_kept.end() - 1, [&](const Kept& O) { return O.all_round && !O.gone && one_cone(K, O); }))
        K.gone = K.dead = true;
      if (auto b = occ::down_cast<Geom_BSplineSurface>(K.base); dbg && K.opened >= 0 && !b.IsNull())
        std::fprintf(stderr, "sheets:   opened: %d u spans, %d v spans, C%d C%d\n", b->NbUKnots() - 1, b->NbVKnots() - 1, b->IsCNu(1) ? (b->IsCNu(2) ? 2 : 1) : 0, b->IsCNv(1) ? (b->IsCNv(2) ? 2 : 1) : 0);
      if (dbg)
        std::fprintf(stderr, "sheets:   face %zu %s box %.4f..%.4f %.4f..%.4f opened %d\n", faces_kept.size() - 1, K.base->DynamicType()->Name(), K.box[0], K.box[1], K.box[2], K.box[3], K.opened);
      continue;
    }
    if (!opening_sheets(solid, f, run, sheets))
      return tried.settled = true, why = "a removed face not run on", false;
  }
  // (Round the tip of a crack the hollow keeps a wall's length away, and no face's offset is there: a boss over a rounded side.)
  for (int i = 1; i <= sharp.Extent(); ++i)
    if (const ShapeList& of = sharp(i); of.Extent() == 2 && !of.First().IsSame(of.Last()) && !rm.Contains(of.First()) && !rm.Contains(of.Last())
        && !BRep_Tool::Degenerated(TopoDS::Edge(sharp.FindKey(i)))
        && crack_between(TopoDS::Edge(sharp.FindKey(i)), TopoDS::Face(of.First()), TopoDS::Face(of.Last()), solid, t) && !space_around_walls(faces_kept, removed, t))
      return tried.settled = true, why = "a crack in the part", false;
  uint64_t looked = 0; // (the steps that took)
  std::optional<ScopedMaking> making;
  if (less)
  {
    if (tried.dead.empty())
    {
      mark_dead(faces_kept, removed, t);
      for (const Kept& K : faces_kept)
        tried.dead.push_back(K.dead);
    }
    for (size_t k = 0; k < faces_kept.size(); ++k)
      faces_kept[k].dead = tried.dead[k] || faces_kept[k].gone;
    if (std::none_of(faces_kept.begin(), faces_kept.end(), [](const Kept& K) { return K.dead && !K.gone; }))
      return tried.settled = true, false;
    if (std::all_of(faces_kept.begin(), faces_kept.end(), [](const Kept& K) { return K.dead || K.gone; }))
      return why = "no wall bounds a cavity", tried.settled = tried.nothing = true, false;
    // (Broken again where it was with all of them: after the other ways.)
    if (folding && !tried.fault.empty() && std::none_of(faces_kept.begin(), faces_kept.end(), [&](const Kept& K) {
          return K.dead && std::any_of(tried.fault.begin(), tried.fault.end(), [&](const TopoDS_Face& f) { return K.face.IsSame(f); });
        }))
    {
      if (dbg)
        std::fprintf(stderr, "sheets: none it broke at bounds no cavity: after the other ways\n");
      return tried.waits = true, false;
    }
    for (size_t k = 0; dbg && k < faces_kept.size(); ++k)
      if (faces_kept[k].dead)
        std::fprintf(stderr, "sheets:   face %zu's offset bounds no cavity\n", k);
    lap("dead");
    looked = t_work != nullptr ? t_work->used.load() : 0;
  }
  if (t_work != nullptr && looked + tried.making > looked && looked + tried.making < t_work->limit)
    making.emplace(looked + tried.making, tried.settled);
  for (size_t k = 0; k < faces_kept.size(); ++k)
    if (!faces_kept[k].dead && foot_of_solid_bar(faces_kept[k].face, t))
    {
      faces_kept[k].dead = true;
      if (dbg)
        std::fprintf(stderr, "sheets:   face %zu at the foot of a solid bar\n", k);
    }
  const auto broke_at = [&](std::initializer_list<const Kept*> by) {
    tried.fault.clear();
    for (const Kept* K : by)
      tried.fault.push_back(K->face);
    return false;
  };
  // (Rings between two faces closed round them: their sheets end on one common edge where the faces run into each other
  // within 8 degrees anywhere.)
  std::vector<std::vector<Cut2d>>           cuts(faces_kept.size());
  std::list<Weld>                           welds;
  std::vector<std::array<const Weld*, 2>>   rims(faces_kept.size(), {nullptr, nullptr});
  std::vector<std::array<int, 2>>           rim_side(faces_kept.size(), {0, 0});
  TopTools_IndexedDataMapOfShapeListOfShape ef;
  TopExp::MapShapesAndUniqueAncestors(solid, TopAbs_EDGE, TopAbs_FACE, ef);
  // (The edges two kept faces run on smoothly over, neither's offset folding there.)
  Beside                                    beside;
  ShapeIMap&                                smooth = beside.smooth;
  beside.faces = &ef;
  std::map<int, std::vector<TopoDS_Vertex>> corner_of;
  ShapeIMap                                 corner_ids;
  auto                                      corners = [&](const TopoDS_Vertex& v) -> std::vector<TopoDS_Vertex>& { return corner_of[corner_ids.Add(v)]; };
  for (int i = 1; i <= ef.Extent(); ++i)
  {
    const TopoDS_Edge& e = TopoDS::Edge(ef.FindKey(i));
    if (ef.FindFromIndex(i).Extent() != 2 || BRep_Tool::Degenerated(e) || TopExp::FirstVertex(e).IsSame(TopExp::LastVertex(e)))
      continue;
    double lo, hi;
    normals_apart(e, TopoDS::Face(ef.FindFromIndex(i).First()), TopoDS::Face(ef.FindFromIndex(i).Last()), lo, hi);
    bool regular = hi <= 1;
    int  kept_ones = 0;
    for (const TopoDS_Shape& f : ef.FindFromIndex(i))
      for (const Kept& K : faces_kept)
        if (regular && !K.dead && K.face.IsSame(f))
        {
          ++kept_ones;
          double                          s0, s1;
          const occ::handle<Geom2d_Curve> c = curve_in(e, K.face, s0, s1);
          for (int j = 0; j <= 16 && regular; ++j)
          {
            const gp_Pnt2d x = K.on(c->Value(s0 + (s1 - s0) * j / 16));
            regular          = kept_length(K, x.X(), x.Y()) >= REGULAR;
          }
        }
    if (regular && kept_ones == 2)
      smooth.Add(e);
  }
  // (A closed face opens in its fold, clear of where a closed one it goes on smoothly from crosses itself.)
  for (Kept& K : faces_kept)
  {
    if (K.dead || (!K.closed[0] && !K.closed[1]))
      continue;
    std::function<double(double)> clear;
    for (int i = 1; i <= ef.Extent() && K.closed[0] != K.closed[1]; ++i)
    {
      const TopoDS_Edge& e = TopoDS::Edge(ef.FindKey(i));
      if (ef.FindFromIndex(i).Extent() != 2 || BRep_Tool::Degenerated(e) || !TopExp::FirstVertex(e).IsSame(TopExp::LastVertex(e)))
        continue;
      const TopoDS_Shape &a = ef.FindFromIndex(i).First(), &b = ef.FindFromIndex(i).Last();
      if (!K.face.IsSame(a) && !K.face.IsSame(b))
        continue;
      for (const Kept& B : faces_kept)
      {
        if (B.dead || B.face.IsSame(K.face) || !B.face.IsSame(K.face.IsSame(a) ? b : a) || B.closed[0] == B.closed[1] || !smooth_somewhere(e, K.face, B.face, 8))
          continue;
        Folds F;
        if (!folds_of(B, F, why))
          return broke_at({&B});
        if (F.islands.empty())
          continue;
        double                          s0, s1;
        const int                       ck = K.closed[0] ? 0 : 1, cb = B.closed[0] ? 0 : 1;
        const double                    pk = K.own[2 * ck + 1] - K.own[2 * ck], pb = B.own[2 * cb + 1] - B.own[2 * cb];
        const occ::handle<Geom2d_Curve> on = curve_in(e, K.face, s0, s1), to = curve_in(e, B.face, s0, s1);
        const auto                      was = clear;
        clear                               = [=](double x) {
          double near_by = was ? was(x) : 1e300, off = 1e300, at = 0;
          for (int j = 0; j <= 400; ++j)
          {
            const double s = s0 + (s1 - s0) * j / 400, d = std::abs(std::remainder(on->Value(s).Coord(ck + 1) - x, pk));
            if (d < off)
              off = d, at = to->Value(s).Coord(cb + 1);
          }
          // (0 where it is within one, else to the nearer of its ends.)
          for (const Island& is : F.islands)
          {
            const double half = 0.5 * (is.x1 - is.x0);
            near_by           = std::min(near_by, std::abs(std::remainder(at - is.x0 - half, pb)) - half);
          }
          return near_by * pk / pb;
        };
      }
    }
    if (!open_at_fold(K, why, false, clear))
      return broke_at({&K});
  }
  // (Closed faces that go on smoothly from one another are opened on one line.)
  for (bool more = true; more;)
  {
    more = false;
    for (int i = 1; i <= ef.Extent() && !more; ++i)
    {
      const TopoDS_Edge& e = TopoDS::Edge(ef.FindKey(i));
      if (ef.FindFromIndex(i).Extent() != 2 || BRep_Tool::Degenerated(e) || !TopExp::FirstVertex(e).IsSame(TopExp::LastVertex(e)))
        continue;
      Kept* on[2] = {nullptr, nullptr};
      for (Kept& K : faces_kept)
        for (int w = 0; w < 2; ++w)
          if (!K.dead && K.face.IsSame(w == 0 ? ef.FindFromIndex(i).First() : ef.FindFromIndex(i).Last()))
            on[w] = &K;
      if (on[0] == nullptr || on[1] == nullptr || (on[0]->opened >= 0) == (on[1]->opened >= 0))
        continue;
      const Kept& A = *on[on[0]->opened >= 0 ? 0 : 1];
      Kept&       B = *on[on[0]->opened >= 0 ? 1 : 0];
      if (B.closed[0] == B.closed[1] || !smooth_somewhere(e, A.face, B.face, 8))
        continue;
      double at;
      if (!opened_on(e, A, at))
        continue;
      double                          s0, s1;
      const int                       c = B.closed[0] ? 0 : 1;
      const occ::handle<Geom2d_Curve> pc = curve_in(e, B.face, s0, s1);
      if (!open_at(B, c, pc->Value(at).Coord(c + 1), why))
        return broke_at({&B});
      more = true;
    }
    for (size_t k = 0; k < faces_kept.size() && !more; ++k)
      if (Kept& K = faces_kept[k]; !K.dead && (K.closed[0] || K.closed[1]))
      {
        if (!open_at_fold(K, why, true))
          return broke_at({&K});
        more = K.opened >= 0;
        if (more || K.closed[0] == K.closed[1])
          continue;
        // (One that ends smoothly along a part of its way opens where that is furthest off.)
        const int           c      = K.closed[0] ? 0 : 1;
        const double        period = K.own[2 * c + 1] - K.own[2 * c];
        // (To a face whose offset bounds nothing no sheet runs on.)
        const auto gone_in = [&](const TopoDS_Shape& f) {
          return std::any_of(faces_kept.begin(), faces_kept.end(), [&](const Kept& X) { return X.dead && X.face.IsSame(f); });
        };
        std::vector<double>              at;
        std::vector<std::vector<double>> ways; // (each smooth edge's, not taken back into the turn)
        for (int i = 1; i <= ef.Extent(); ++i)
        {
          const TopoDS_Edge& e = TopoDS::Edge(ef.FindKey(i));
          if (ef.FindFromIndex(i).Extent() != 2 || BRep_Tool::Degenerated(e))
            continue;
          const TopoDS_Shape &a = ef.FindFromIndex(i).First(), &b = ef.FindFromIndex(i).Last();
          if (a.IsSame(b) || (!a.IsSame(K.face) && !b.IsSame(K.face)) || gone_in(a) || gone_in(b) || !smooth_somewhere(e, TopoDS::Face(a), TopoDS::Face(b), 8))
            continue;
          double                          s0, s1;
          const occ::handle<Geom2d_Curve> pc = curve_in(e, K.face, s0, s1);
          // (Of a ring only one round a window in it.)
          if (TopExp::FirstVertex(e).IsSame(TopExp::LastVertex(e)) && (pc.IsNull() || std::abs(pc->Value(s1).Coord(c + 1) - pc->Value(s0).Coord(c + 1)) > 0.5 * period))
            continue;
          ways.emplace_back();
          for (int j = 0; j <= 64 && !pc.IsNull(); ++j)
          {
            ways.back().push_back(pc->Value(s0 + (s1 - s0) * j / 64).Coord(c + 1));
            at.push_back(K.own[2 * c] + std::fmod(std::fmod(ways.back().back() - K.own[2 * c], period) + period, period));
          }
        }
        if (at.empty())
          continue;
        std::sort(at.begin(), at.end());
        double gap = at.front() + period - at.back(), mid = at.back() + 0.5 * gap;
        for (size_t j = 1; j < at.size(); ++j)
          if (at[j] - at[j - 1] > gap)
            gap = at[j] - at[j - 1], mid = 0.5 * (at[j] + at[j - 1]);
        // (All the way round: at a corner no smooth edge runs across, or one's end is left on the other side of the opening.)
        if (gap < 0.05 * period)
        {
          const auto from    = [&](double x, double u) { return x - u - period * std::round((x - u) / period); };
          const auto crossed = [&](double u) {
            return std::any_of(ways.begin(), ways.end(), [&](const std::vector<double>& w) {
              for (size_t j = 1; j < w.size(); ++j)
                if (const double d0 = from(w[j - 1], u), d1 = from(w[j], u); std::abs(d0) > 1e-6 && std::abs(d1) > 1e-6 && (d0 < 0) != (d1 < 0) && std::abs(d1 - d0) < 0.5 * period)
                  return true;
              return false;
            });
          };
          std::vector<double> ends;
          for (const std::vector<double>& w : ways)
            if (!w.empty())
              ends.push_back(w.front()), ends.push_back(w.back());
          const auto clear = std::find_if_not(ends.begin(), ends.end(), crossed);
          if (clear != ends.end())
            mid = *clear;
        }
        if (std::getenv("NOSHAPE_SHELL_DEBUG"))
          std::fprintf(stderr, "sheets:   opened off its smooth edges at %.4f, gap %.4f\n", mid, gap);
        if (!open_at(K, c, mid, why))
          return broke_at({&K});
        more = K.opened >= 0;
      }
  }
  part_alike(faces_kept, ef);
  for (Kept& K : faces_kept)
  {
    Folds F;
    if (!K.dead && !folds_of(K, F, why))
      return broke_at({&K});
    K.curls = F.any && !F.strips.empty();
    K.folds = K.dead || F.any;
  }
  const auto free_tube = [](const Kept& K) {
    return (K.closed[0] || K.closed[1] || K.opened >= 0) && BRepAdaptor_Surface(K.face, false).GetType() > GeomAbs_Torus;
  };
  const bool plain = std::none_of(faces_kept.begin(), faces_kept.end(), [&](const Kept& K) { return K.folds || free_tube(K); });
  tried.costly = std::any_of(faces_kept.begin(), faces_kept.end(), [](const Kept& K) {
    const auto b = occ::down_cast<Geom_BSplineSurface>(K.base);
    return !b.IsNull() && std::max(b->NbUPoles(), b->NbVPoles()) > 100;
  });
  if (folding && plain)
    return tried.settled = tried.waits = true, why = "no face's offset folds, none is a free-form tube", false;
  // (Opened at a face that isn't flat, or at one narrower than its walls, which stays shut, with only small rounds whose
  // offsets are gone altogether: the slabs take half the time.)
  const auto stays_shut = [&](const TopoDS_Shape& f) {
    GProp_GProps area, border;
    BRepGProp::SurfaceProperties(f, area, 1e-3);
    BRepGProp::LinearProperties(f, border);
    return area.Mass() < 0.8 * t * border.Mass();
  };
  if (folding && !less && !tried.large && faces_kept.size() < 40
      && std::none_of(faces_kept.begin(), faces_kept.end(), [&](const Kept& K) { return K.dead || K.curls || free_tube(K); })
      && (std::any_of(removed.begin(), removed.end(), [](const TopoDS_Shape& f) { return BRepAdaptor_Surface(TopoDS::Face(f), false).GetType() != GeomAbs_Plane; })
          || (!removed.empty() && std::all_of(removed.begin(), removed.end(), stays_shut)))
      && !space_around_walls(faces_kept, removed, t))
    return tried.after_slabs = tried.settled = tried.waits = true, why = "only small rounds fold away: after the slabs", false;
  // (All of a chain link's 82 sheets cut by one another took 70 s, the 10 that bound its cavity 2; a screw's thread by its
  // other faces' 37 sheets three minutes.)
  if (folding && !less && !tried.large && (tried.costly || faces_kept.size() >= 40))
  {
    // (Opened at a face that isn't flat it is left to the other ways: a valve's 11 sheets by its conical seat had OCCT walk
    // one curve for minutes, where no step is counted.)
    if (std::any_of(removed.begin(), removed.end(), [](const TopoDS_Shape& f) { return BRepAdaptor_Surface(TopoDS::Face(f), false).GetType() != GeomAbs_Plane; }))
      return tried.settled = true, why = "a large part opened at a face that isn't flat", false;
    return tried.large = true, false;
  }
  for (Kept& K : faces_kept)
    if (!K.dead)
      end_at_corners(K, run, [&](const TopoDS_Edge& e) {
      for (const TopoDS_Shape& f : ef.FindFromKey(e))
        for (const Kept& o : faces_kept)
          if (!f.IsSame(K.face) && o.face.IsSame(f) && !o.folds)
            return o.face;
      return TopoDS_Face();
    });
  // (Where a face ends smoothly on two others with a gap between them, each of those runs on through it.)
  for (const Kept& A : faces_kept)
  {
    struct Side
    {
      Kept*  next;
      int    along;
      double line, r[2], at[2]; // (its two ends along the line, in the face's and the next one's parameters)
      int    way;
    };
    std::vector<Side> sides;
    for (TopExp_Explorer x(A.face, TopAbs_EDGE); x.More() && !A.dead; x.Next())
      for (Kept& B : faces_kept)
      {
        const TopoDS_Edge& e = TopoDS::Edge(x.Current());
        if (!smooth.Contains(e) || &A == &B || B.dead || B.base->IsKind(STANDARD_TYPE(Geom_BSplineSurface)))
          continue;
        const auto& two = ef.FindFromKey(e);
        if (!B.face.IsSame(two.First()) && !B.face.IsSame(two.Last()))
          continue;
        double         s0, s1;
        const auto     a = curve_in(e, A.face, s0, s1), b = curve_in(e, B.face, s0, s1);
        const gp_Vec2d da(a->Value(s0), a->Value(s1)), db(b->Value(s0), b->Value(s1));
        const int      c = std::abs(da.X()) > std::abs(da.Y()) ? 0 : 1, w = std::abs(db.X()) > std::abs(db.Y()) ? 0 : 1;
        if (std::abs(da.Coord(2 - c)) > 1e-6 * std::abs(da.Coord(c + 1)) || std::abs(db.Coord(2 - w)) > 1e-6 * std::abs(db.Coord(w + 1)))
          continue;
        const bool back = da.Coord(c + 1) < 0;
        Side       l{&B, c, a->Value(s0).Coord(2 - c), {}, {}, w};
        for (int j = 0; j < 2; ++j)
        {
          const double s = (j == 0) != back ? s0 : s1;
          l.r[j] = a->Value(s).Coord(c + 1), l.at[j] = b->Value(s).Coord(w + 1);
        }
        sides.push_back(l);
      }
    for (const Side& l : sides)
      for (int j = 0; j < 2; ++j)
      {
        double gap = 1e300;
        Kept*  other = nullptr;
        for (const Side& o : sides)
          if (&o != &l && o.along == l.along && std::abs(o.line - l.line) < 1e-6 * (A.own[3 - 2 * l.along] - A.own[2 - 2 * l.along]))
            if (const double g = j == 0 ? l.r[0] - o.r[1] : o.r[0] - l.r[1]; g > -1e-9 && g < gap)
              gap = g, other = o.next;
        if (gap > 1e299 || gap < 1e-9)
          continue;
        Kept&        B    = *l.next;
        const int    w    = l.way;
        // (Two of one surface meet halfway: one over the other the fuse gets their pieces wrong.)
        const double rate = gap * (l.at[1] - l.at[0]) / (l.r[1] - l.r[0]) * (j == 0 ? -1 : 1), half = l.at[j] + 0.5 * rate;
        if (B.box[2 * w] < half && half < B.box[2 * w + 1] && one_surface(B, *other))
          continue;
        const double more = rate * (one_surface(B, *other) ? 0.5 : 1.05), to = l.at[j] + more;
        double       b[4];
        B.base->Bounds(b[0], b[1], b[2], b[3]);
        const bool   round = w == 0 ? B.base->IsUPeriodic() : B.base->IsVPeriodic();
        const double least = round ? B.box[2 * w + 1] - 0.95 * (b[2 * w + 1] - b[2 * w]) : b[2 * w];
        const double most  = round ? B.box[2 * w] + 0.95 * (b[2 * w + 1] - b[2 * w]) : b[2 * w + 1];
        if (more < 0)
          B.box[2 * w] = std::min(B.box[2 * w], std::max(to, least));
        else
          B.box[2 * w + 1] = std::max(B.box[2 * w + 1], std::min(to, most));
      }
  }
  if (space_around_walls(faces_kept, removed, t))
    for (Kept& K : faces_kept)
      K.beside = &beside;
  // (How far a wall's rim beside the opening goes back past its edge: outward it would cut up the part there.)
  const double back = space_around_walls(faces_kept, removed, t) ? 0.0137 * t : run;
  // (And up past the wall's own height: beside the edge's end another face's offset may lie higher.)
  const double high = space_around_walls(faces_kept, removed, t) ? 1.5137 * t : t;
  for (int i = 1; i <= ef.Extent(); ++i)
  {
    const TopoDS_Edge& e = TopoDS::Edge(ef.FindKey(i));
    if (ef.FindFromIndex(i).Extent() != 2 || BRep_Tool::Degenerated(e))
      continue;
    int at[2] = {-1, -1};
    for (size_t k = 0; k < faces_kept.size(); ++k)
      for (int w = 0; w < 2; ++w)
        if (faces_kept[k].face.IsSame(w == 0 ? ef.FindFromIndex(i).First() : ef.FindFromIndex(i).Last()))
          at[w] = (int)k;
    if ((at[0] >= 0 && faces_kept[(size_t)at[0]].dead) || (at[1] >= 0 && faces_kept[(size_t)at[1]].dead))
      continue;
    if (!TopExp::FirstVertex(e).IsSame(TopExp::LastVertex(e)))
    {
      double lo, hi;
      normals_apart(e, TopoDS::Face(ef.FindFromIndex(i).First()), TopoDS::Face(ef.FindFromIndex(i).Last()), lo, hi);
      if (hi > 1 || (at[0] < 0 && at[1] < 0))
        continue;
      // (Where either's offset folds there, what is left of each runs on.)
      bool   regular = true;
      double s0 = 0, s1 = 0;
      for (int k = 0; k < 2; ++k)
        if (at[k] >= 0)
        {
          const Kept&                     K = faces_kept[(size_t)at[k]];
          const occ::handle<Geom2d_Curve> c = curve_in(e, K.face, s0, s1);
          for (int j = 0; j <= 16 && regular; ++j)
          {
            const gp_Pnt2d x = K.on(c->Value(s0 + (s1 - s0) * j / 16));
            regular          = kept_length(K, x.X(), x.Y()) >= REGULAR;
          }
        }
      if (!regular)
        continue;
      const double more = 4 * run / std::max(1e-12, GCPnts_AbscissaPoint::Length(BRepAdaptor_Curve(e))) * (s1 - s0);
      if (at[0] >= 0 && at[1] >= 0)
      {
        // (Each at its own points off the edge: apart by what the faces' normals differ there.)
        std::function<gp_Pnt2d(double)> c[2];
        for (int k = 0; k < 2; ++k)
        {
          const Kept&                     K = faces_kept[(size_t)at[k]];
          const occ::handle<Geom2d_Curve> l = curve_in(e, K.face, s0, s1);
          const gp_Pnt2d                  m = l->Value(0.5 * (s0 + s1));
          c[k]                              = run_on(l, s0, s1);
          // (Where its face is opened past it, a turn on.)
          if (const gp_Vec2d turn(m, K.on(m)); turn.Magnitude() > 0)
            c[k] = [l = c[k], turn](double s) { return l(s).Translated(turn); };
        }
        const BRepAdaptor_Curve edge(e);
        double                  gap = 0;
        for (int j = 0; j <= 64; ++j)
        {
          gp_Pnt p[2];
          for (int k = 0; k < 2; ++k)
          {
            const gp_Pnt2d x = c[k](s0 + (s1 - s0) * j / 64);
            p[k]             = faces_kept[(size_t)at[k]].off->Value(x.X(), x.Y());
          }
          // (The faces' curves needn't run at one pace along it.)
          gp_Pnt y;
          gp_Vec T;
          edge.D1(s0 + (s1 - s0) * j / 64, y, T);
          gap = std::max(gap, gp_Vec(p[0], p[1]).Crossed(T.Normalized()).Magnitude());
        }
        if (dbg)
          std::fprintf(stderr, "sheets:   smooth edge, %.3f degrees, gap %.2e m\n", hi, gap);
        // One edge for both: on the first's curve, the second's at its pace.
        const Kept *KA = &faces_kept[(size_t)at[0]], *KB = &faces_kept[(size_t)at[1]];
        auto        beside = [&](double s) {
          const gp_Pnt2d xa = c[0](s);
          const gp_Pnt   pa = KA->off->Value(xa.X(), xa.Y());
          const double   h  = 1e-4 * (s1 - s0);
          double         q  = s;
          for (int it = 0; it < 20; ++it)
          {
            auto on = [&](double x) { const gp_Pnt2d y = c[1](x); return KB->off->Value(y.X(), y.Y()); };
            const gp_Vec T = gp_Vec(on(q - h), on(q + h)) / (2 * h);
            const double d = gp_Vec(on(q), pa).Dot(T) / std::max(1e-300, T.SquareMagnitude());
            q += d;
            if (std::abs(d) < 1e-10 * (s1 - s0))
              break;
          }
          return c[1](q);
        };
        const double                    off = 1.5 * gap + 2e-7;
        const occ::handle<Geom_Curve>   l   = line_on(KA->off, c[0], s0, s1);
        const occ::handle<Geom2d_Curve> pc[2] = {line_in(KA->off, c[0], s0, s1), line_in(KB->off, beside, s0, s1)};
        if (l.IsNull() || pc[0].IsNull() || pc[1].IsNull())
          return why = "an offsets' common line not fitted", broke_at({KA, KB});
        TopoDS_Edge one;
        bld.MakeEdge(one, l, off);
        bld.Range(one, s0, s1);
        const TopoDS_Vertex own[2] = {TopExp::FirstVertex(e), TopExp::LastVertex(e)};
        bool                past[2][2];
        for (int j = 0; j < 2; ++j)
        {
          // (Its ends shared with the next smooth edges'; where a face goes on along another there, its sheet's end too.)
          const gp_Pnt   p = l->Value(j == 0 ? s0 : s1);
          TopoDS_Vertex  v;
          for (TopoDS_Vertex& q : corners(own[j]))
            if (const double d = BRep_Tool::Pnt(q).Distance(p); v.IsNull() && d < 1e-3 * t)
              v = q, bld.UpdateVertex(v, 1.1 * d + off);
          if (v.IsNull())
            bld.MakeVertex(v, p, off), corners(own[j]).push_back(v);
          bld.Add(one, v.Oriented(j == 0 ? TopAbs_FORWARD : TopAbs_REVERSED));
          for (int k = 0; k < 2; ++k)
          {
            int n = 0;
            for (TopExp_Explorer x(faces_kept[(size_t)at[k]].face, TopAbs_EDGE); x.More(); x.Next())
              if (smooth.Contains(x.Current()) && (TopExp::FirstVertex(TopoDS::Edge(x.Current())).IsSame(own[j]) || TopExp::LastVertex(TopoDS::Edge(x.Current())).IsSame(own[j])))
                ++n;
            past[k][j] = n < 2;
          }
        }
        for (int k = 0; k < 2; ++k)
        {
          bool open[2];
          for (int j = 0; j < 2; ++j)
            open[j] = past[k][j] && goes_on_across(faces_kept[(size_t)at[k]], c[k], j == 0 ? s0 : s1, (j == 0 ? -1 : 1) * (s1 - s0), 0.05 * t);
          double drawn[2] = {s0, s1};
          for (int j = 0; j < 2; ++j)
          {
            const auto in = [&](int f, double s) {
              const Kept&    F = faces_kept[(size_t)at[f]];
              const gp_Pnt2d x = c[f](s);
              return x.X() > F.box[0] && x.X() < F.box[1] && x.Y() > F.box[2] && x.Y() < F.box[3];
            };
            const double from = drawn[j], step = (j == 0 ? -more : more) / 1024;
            for (int i = 1; open[j] && i <= 1024 && in(1 - k, from + step * i) && in(k, from + step * (i + 1)); ++i)
              drawn[j] = from + step * i;
          }
          std::function<gp_Pnt2d(double)> on = c[k];
          for (int j = 0; j < 2; ++j)
            if (past[k][j] && !open[j])
              on = run_beside(faces_kept[(size_t)at[k]], on, j == 0 ? s0 : s1, (j == 0 ? -1 : 1) * (s1 - s0), 4 * t, t);
          if (dbg)
            for (int j = 0; j < 2; ++j)
              if (const double e = j == 0 ? s0 - more : s1 + more; on(e).Distance(c[k](e)) > 0)
                std::fprintf(stderr, "sheets:   face %d's smooth edge runs on beside it (end %d)\n", at[k], j);
          if (dbg && (open[0] || open[1]))
            std::fprintf(stderr, "sheets:   face %d goes on across its smooth edge's line (%d %d)\n", at[k], (int)open[0], (int)open[1]);
          cuts[(size_t)at[k]].push_back({on, s0 - more, s1 + more, off, one, pc[k], s0, s1, {past[k][0], past[k][1]}, {open[0], open[1]}, {drawn[0], drawn[1]}});
        }
        continue;
      }
      // (By the opening: a wall from the edge, as deep as the shell's.)
      const size_t                    k = (size_t)(at[0] >= 0 ? at[0] : at[1]);
      const Kept&                     K = faces_kept[k];
      const auto                      c = run_on(curve_in(e, K.face, s0, s1), s0, s1);
      cuts[k].push_back({c, s0 - more, s1 + more});
      if (Cut2d line{{}, s0 - more, s1 + more}; !K.folds && space_around_walls(faces_kept, removed, t) && back_behind(K, c, s0, s1, TopoDS::Face(at[0] >= 0 ? ef.FindFromIndex(i).Last() : ef.FindFromIndex(i).First()), t, line))
      {
        if (dbg)
          std::fprintf(stderr, "sheets:   face %zu goes on past its smooth edge by the opening: back from behind its plane\n", k);
        cuts[k].push_back(line);
      }
      const occ::handle<Geom_Curve> c3 = BRep_Tool::Curve(e, s0, s1);
      Sheet                         wall{TopoDS_Face(), K.face, 0, true, {}, true};
      const double                  sa = s0, sb = s1;
      const auto                    lines = [&, sa, sb](double s, gp_Pnt& p, gp_Vec& w) {
        const double   x = std::clamp(s, sa, sb);
        const gp_Pnt2d q = c(x);
        gp_Vec         d1, du, dv;
        gp_Pnt         y;
        c3->D1(x, p, d1);
        p.Translate(d1 * (s - x));
        K.base->D1(q.X(), q.Y(), y, du, dv);
        w = du.Crossed(dv);
        if (w.Magnitude() < 1e-20)
          return false;
        w.Normalize();
        if (K.face.Orientation() != TopAbs_REVERSED)
          w.Reverse();
        return true;
      };
      const auto fits = [&](const std::vector<double>& bends) { return lines_sheet(lines, s0 - more, s1 + more, -back, high, wall.face, bends); };
      // (Past its ends straight on: outward, and where one fit over the bends there doesn't come close enough; inward only
      // after the other ways, its sheets' fuse can take half a minute to no cavity.)
      const bool around = space_around_walls(faces_kept, removed, t);
      if (around || !fits({}))
      {
        const bool later = (folding || tried.early) && !around;
        if (later || !fits({s0, s1}))
          return tried.waits = tried.waits || later, why = "a wall from a smooth edge failed", broke_at({&K});
      }
      // (Its way out: off the removed face.)
      {
        const TopoDS_Face R = TopoDS::Face(at[0] >= 0 ? ef.FindFromIndex(i).Last() : ef.FindFromIndex(i).First());
        gp_Pnt            y;
        gp_Vec            du, dv, eu, ev, d1;
        BRepAdaptor_Surface rs(R);
        double              r0, r1;
        const gp_Pnt2d      ra = curve_in(e, R, r0, r1)->Value(0.5 * (s0 + s1));
        rs.D1(ra.X(), ra.Y(), y, eu, ev);
        gp_Vec n = eu.Crossed(ev);
        if (n.Magnitude() < 1e-20)
          return why = "a wall from a smooth edge failed", broke_at({&K});
        if (R.Orientation() == TopAbs_REVERSED)
          n.Reverse();
        TopoDS_Edge er;
        for (TopExp_Explorer x(R, TopAbs_EDGE); x.More(); x.Next())
          if (x.Current().IsSame(e))
            er = TopoDS::Edge(x.Current());
        c3->D1(0.5 * (s0 + s1), y, d1);
        const gp_Vec into = n.Crossed(d1) * (er.Orientation() == TopAbs_REVERSED ? -1 : 1);
        BRepAdaptor_Surface es(wall.face, false);
        double              a0, a1, b0, b1;
        BRepTools::UVBounds(wall.face, a0, a1, b0, b1);
        es.D1(0.5 * (a0 + a1), 0.5 * (b0 + b1), y, eu, ev);
        wall.outward = eu.Crossed(ev).Dot(into) > 0 ? -1 : 1;
      }
      sheets.push_back(wall);
      continue;
    }
    if ((at[0] < 0) != (at[1] < 0))
    {
      const Kept& K = faces_kept[(size_t)std::max(at[0], at[1])];
      bool        none;
      if (!ring_at_opening(e, K.face, TopoDS::Face(at[0] >= 0 ? ef.FindFromIndex(i).Last() : ef.FindFromIndex(i).First()), back, t, sheets, none) && !none)
        return why = "a smooth ring at the opening not round", broke_at({&K});
      continue;
    }
    if (at[0] < 0 || at[1] < 0 || !smooth_somewhere(e, faces_kept[(size_t)at[0]].face, faces_kept[(size_t)at[1]].face, 8))
      continue;
    const Kept &A = faces_kept[(size_t)at[0]], &B = faces_kept[(size_t)at[1]];
    auto        rim_of = [&](Weld& w, int k) {
      const Kept&  K = k == 0 ? A : B;
      const int    r = end_at(e, K);
      rims[(size_t)at[k]][(size_t)r]     = &w;
      rim_side[(size_t)at[k]][(size_t)r] = k;
    };
    if (A.opened >= 0 || B.opened >= 0)
    {
      // Where either folds, each stretch between folds ends on its own.
      double                    s0, s1;
      occ::handle<Geom2d_Curve> pc[2] = {curve_in(e, A.face, s0, s1), curve_in(e, B.face, s0, s1)};
      const double              whole = s1 - s0;
      auto                      regular = [&](double s) {
        s = s > s1 ? s - whole : s;
        const gp_Pnt2d a = A.on(pc[0]->Value(s)), b = B.on(pc[1]->Value(s));
        return before_fold(A, a.X(), a.Y()) && before_fold(B, b.X(), b.Y());
      };
      constexpr int N     = 96;
      int           first = 0;
      while (first < N && regular(s0 + whole * first / N))
        ++first;
      // (Not across the line either is opened on.)
      std::vector<double> breaks;
      for (const Kept* K : {&A, &B})
        if (double x; opened_on(e, *K, x))
          breaks.push_back(x);
      if (dbg)
        std::fprintf(stderr, "sheets:   ring of faces %d %d: opened %d %d, closed %d%d %d%d, first %d, %zu breaks %.5f %.5f of %.5f..%.5f\n", at[0], at[1], A.opened, B.opened, (int)A.closed[0], (int)A.closed[1], (int)B.closed[0], (int)B.closed[1], first,
                     breaks.size(), breaks.empty() ? 0.0 : breaks.front(), breaks.empty() ? 0.0 : breaks.back(), s0, s1);
      // (Round one of them and off the other's line: the one's end, a loop in the other's sheet.)
      if (const int k = A.closed[0] != A.closed[1] ? 0 : 1, o = 1 - k; first == N && breaks.empty() && (k == 0 ? A : B).closed[0] != (k == 0 ? A : B).closed[1] && !(k == 0 ? B : A).closed[0] && !(k == 0 ? B : A).closed[1])
      {
        welds.emplace_back();
        Weld& w = welds.back();
        if (!weld_of(e, A, B, w, why))
          return broke_at({&A, &B});
        if (!cut_weld(w, A, B))
          return why = "a smooth ring not round its faces", broke_at({&A, &B});
        rim_of(w, k);
        for (size_t j = 0; j < w.parts.size(); ++j)
          cuts[(size_t)at[o]].push_back({run_on(w.pc[o], w.cuts[j], w.cuts[j + 1]), w.cuts[j], w.cuts[j + 1], 1.5 * w.gap + 2e-7, w.parts[j], w.pc[o], w.cuts[j], w.cuts[j + 1], {false, false}});
        continue;
      }
      if (first == N && (breaks.empty() || std::abs(breaks.front() - breaks.back()) > 1e-6 * whole))
        return why = "a closed face folds off its smooth end", broke_at({&A, &B});
      auto edge_of = [&](double in, double out) {
        for (int k = 0; k < 60; ++k)
          (regular(0.5 * (in + out)) ? in : out) = 0.5 * (in + out);
        return in;
      };
      std::vector<std::array<double, 2>> stretches;
      if (first == N)
        stretches.push_back({breaks.front(), breaks.front() + whole});
      else
        for (int j = first + 1, from = -1; j <= first + N; ++j)
        {
          const bool is = j < first + N && regular(s0 + whole * j / N);
          if (is && from < 0)
            from = j;
          if (is || from < 0)
            continue;
          stretches.push_back({edge_of(s0 + whole * from / N, s0 + whole * (from - 1) / N), edge_of(s0 + whole * (j - 1) / N, s0 + whole * j / N)});
          from = -1;
        }
      // (A hair apart where one is broken: each side's parameters are its own.)
      const double hair = 1e-6 * whole;
      if (first == N)
        stretches[0][0] += hair, stretches[0][1] -= hair;
      else
        for (const double x : breaks)
          for (size_t k = 0; k < stretches.size(); ++k)
            for (const double y : {x, x + whole})
              if (y > stretches[k][0] + 2 * hair && y < stretches[k][1] - 2 * hair)
                stretches.push_back({y + hair, stretches[k][1]}), stretches[k][1] = y - hair;
      for (const std::array<double, 2>& stretch : stretches)
      {
        const double part[2] = {stretch[0], stretch[1]};
        if (dbg)
          std::fprintf(stderr, "sheets:   ring from %.4f to %.4f of %.4f..%.4f\n", part[0], part[1], s0, s1);
        welds.emplace_back();
        Weld& w = welds.back();
        // (By a fold the two offsets part more than they do elsewhere: ended a little before it there.)
        double less = 0;
        bool   met  = weld_of(e, A, B, w, why, part);
        for (const double by : {0.005, 0.01, 0.02, 0.04})
        {
          if (met)
            break;
          less                  = by * (part[1] - part[0]);
          const double inner[2] = {part[0] + less, part[1] - less};
          w                     = Weld();
          met                   = weld_of(e, A, B, w, why, inner);
        }
        if (!met)
          return broke_at({&A, &B});
        if (dbg)
          std::fprintf(stderr, "sheets:   ring part solved, %.4f short\n", less);
        if (dbg)
          std::fprintf(stderr, "sheets:   ring part's gap %.2e\n", w.gap);
        const double more = 0.15 * (part[1] - part[0]) + less, off = 1.5 * w.gap + 2e-7;
        TopoDS_Edge  one;
        bld.MakeEdge(one, w.c3, off);
        bld.Range(one, w.s0, w.s1);
        // (Once round, from the line a side is opened on back to it: closed there, and nothing runs on.)
        const bool    round   = first == N && less == 0;
        const gp_Pnt  tips[2] = {w.c3->Value(w.s0), w.c3->Value(w.s1)};
        TopoDS_Vertex v;
        for (int j = 0; j < 2; ++j)
        {
          if (j == 0 || !round)
            bld.MakeVertex(v, tips[j], off + (round ? tips[0].Distance(tips[1]) : 0));
          bld.Add(one, v.Oriented(j == 0 ? TopAbs_FORWARD : TopAbs_REVERSED));
        }
        for (int k = 0; k < 2; ++k)
          cuts[(size_t)at[k]].push_back({run_on(w.pc[k], w.s0, w.s1), w.s0 - more, w.s1 + more, off, one, w.pc[k], w.s0, w.s1, {!round, !round}});
      }
      continue;
    }
    if (A.closed[0] == A.closed[1] || B.closed[0] == B.closed[1])
      continue;
    welds.emplace_back();
    Weld& w = welds.back();
    if (!weld_of(e, A, B, w, why))
      return broke_at({&A, &B});
    if (!cut_weld(w, A, B))
      return why = "a smooth ring not round its faces", broke_at({&A, &B});
    for (int k = 0; k < 2; ++k)
      rim_of(w, k);
  }
  // (One not ended past its end no longer bounds the sheet: the next one from its other end does, run on there.)
  for (std::vector<Cut2d>& of : cuts)
    for (size_t i = 0; i < of.size(); ++i)
      for (int j = 0; j < 2 && !of[i].one.IsNull(); ++j)
        for (size_t o = 0; o < of.size() && of[i].open[1 - j] && !of[i].past[j]; ++o)
          for (int w = 0; w < 2 && o != i && !of[o].one.IsNull(); ++w)
            if (const TopoDS_Vertex v = j == 0 ? TopExp::FirstVertex(of[i].one) : TopExp::LastVertex(of[i].one); v.IsSame(w == 0 ? TopExp::FirstVertex(of[o].one) : TopExp::LastVertex(of[o].one)))
              of[o].past[w] = true;
  for (size_t k = 0; k < faces_kept.size(); ++k)
    if (faces_kept[k].dead)
      continue;
    else if (rims[k][0] != nullptr || rims[k][1] != nullptr ? !halves_of(faces_kept[k], rims[k].data(), rim_side[k].data(), sheets, why) : !sheets_of(faces_kept[k], cuts[k], run, sheets, why))
      return broke_at({&faces_kept[k]});
  meet_at_corners(sheets, 0.03 * t);
  if (!end_at_mitres(sheets, faces_kept, why))
    return broke_at({});
  on_their_own(sheets, faces_kept);
  // (Coplanar faces' offsets: one sheet over them all.)
  auto out_of = [](const Sheet& q) {
    gp_Pnt p;
    gp_Vec du, dv;
    double a, b, c, d;
    BRepTools::UVBounds(q.face, a, b, c, d);
    BRepAdaptor_Surface(q.face, false).D1(0.5 * (a + b), 0.5 * (c + d), p, du, dv);
    return du.Crossed(dv) * q.outward;
  };
  for (size_t i = 0; i < sheets.size(); ++i)
    for (size_t j = i + 1; j < sheets.size();)
    {
      auto a = occ::down_cast<Geom_Plane>(BRep_Tool::Surface(sheets[i].face)), b = occ::down_cast<Geom_Plane>(BRep_Tool::Surface(sheets[j].face));
      auto whole = [&](const Sheet& q) {
        for (size_t k = 0; k < faces_kept.size(); ++k)
          if (faces_kept[k].face.IsSame(q.source))
            return cuts[k].empty();
        return true;
      };
      if (a.IsNull() || b.IsNull() || !whole(sheets[i]) || !whole(sheets[j]) || out_of(sheets[i]).Dot(out_of(sheets[j])) < 0 || !a->Pln().Axis().Direction().IsParallel(b->Pln().Axis().Direction(), 1e-9) || a->Pln().Distance(b->Pln().Location()) > 1e-9)
      {
        ++j;
        continue;
      }
      double u0 = 1e300, u1 = -1e300, v0 = 1e300, v1 = -1e300;
      for (const size_t k : {i, j})
        for (TopExp_Explorer v(sheets[k].face, TopAbs_VERTEX); v.More(); v.Next())
        {
          double u, w;
          ElSLib::Parameters(a->Pln(), BRep_Tool::Pnt(TopoDS::Vertex(v.Current())), u, w);
          u0 = std::min(u0, u), u1 = std::max(u1, u), v0 = std::min(v0, w), v1 = std::max(v1, w);
        }
      sheets[i].face = BRepBuilderAPI_MakeFace(a, u0, u1, v0, v1, 1e-9).Face();
      sheets.erase(sheets.begin() + (long)j);
    }
  // (Two halves of a closed face meet twice, a turn apart: on one surface their common line would have one place for both.)
  for (size_t j = 1; j < sheets.size(); ++j)
  {
    const occ::handle<Geom_Surface> on = BRep_Tool::Surface(sheets[j].face);
    if ((on->IsUPeriodic() || on->IsVPeriodic()) &&
        std::any_of(sheets.begin(), sheets.begin() + (long)j, [&](const Sheet& q) { return BRep_Tool::Surface(q.face) == on; }))
      sheets[j].face = TopoDS::Face(BRepBuilderAPI_Copy(sheets[j].face, true).Shape());
  }
  lap("made");
  if (making && t_work->hit)
    return why = "the sheets take too long to make", false;
  making.reset();
  tried.settled = !plain;
  NCollection_List<TopoDS_Shape> args;
  own_surfaces(sheets);
  for (const Sheet& s : sheets)
    args.Append(s.face);
  // The sheets cut by one another: each one's pieces make up all of it, or a cavity's side would be open (the fuse drops
  // a piece it can't close, by a mitre a hair off a corner): again a little looser.
  // First in the surface's own parameters, by its edges alone: where a sheet's pieces make up all of it there, they do in
  // space (whose area takes a second over a run-on's many spans).
  auto flat_area = [](const TopoDS_Shape& f) {
    const TopoDS_Face face = TopoDS::Face(f.Oriented(TopAbs_FORWARD));
    double            sum  = 0;
    for (TopExp_Explorer x(face, TopAbs_EDGE); x.More(); x.Next())
    {
      const TopoDS_Edge& e = TopoDS::Edge(x.Current());
      if (e.Orientation() != TopAbs_FORWARD && e.Orientation() != TopAbs_REVERSED)
        continue;
      double                          a, b;
      const occ::handle<Geom2d_Curve> c = curve_in(e, face, a, b);
      if (c.IsNull())
        continue;
      const Geom2dAdaptor_Curve  on(c, a, b);
      const int                  spans = on.NbIntervals(GeomAbs_CN);
      NCollection_Array1<double> at(1, spans + 1);
      on.Intervals(at, GeomAbs_CN);
      const int split = on.GetType() == GeomAbs_Line ? 1 : 4, points = 8;
      math_Vector where(1, points), weight(1, points);
      math::GaussPoints(points, where), math::GaussWeights(points, weight);
      double way = 0;
      for (int k = 0; k < spans * split; ++k)
      {
        const double s0 = at(k / split + 1), h = (at(k / split + 2) - s0) / split;
        for (int i = 1; i <= points; ++i)
        {
          gp_Pnt2d p;
          gp_Vec2d d;
          on.D1(s0 + h * (k % split + 0.5 + where(i) / 2), p, d);
          way += weight(i) * h / 2 * (p.X() * d.Y() - p.Y() * d.X()) / 2;
        }
      }
      sum += e.Orientation() == TopAbs_REVERSED ? -way : way;
    }
    return sum;
  };
  std::vector<double> flat;
  for (const Sheet& s : sheets)
    flat.push_back(flat_area(s.face));
  // (In space to a tolerance: over a run-on's many spans the plain integral is off by 5 %.)
  ShapeIMap           measured;
  std::vector<double> areas;
  auto                measure = [&](const NCollection_List<TopoDS_Shape>& fs) {
    for (const TopoDS_Shape& f : fs)
      measured.Add(f);
    const int had = (int)areas.size();
    areas.resize((size_t)measured.Extent());
    OSD_Parallel::For(had, measured.Extent(), [&](const int i) {
      GProp_GProps g;
      BRepGProp::SurfaceProperties(measured(i + 1), g, 1e-4);
      areas[(size_t)i] = g.Mass();
    });
  };
  auto area = [&](const TopoDS_Shape& f) { return areas[(size_t)measured.FindIndex(f) - 1]; };
  // (Of what the fuse loses of a sheet, what matters is what would be a cavity's side: inside the part, no nearer than the
  // wall to any kept face.)
  // (`part`: of its area, what is lost; pieces that don't account for that are none: false.)
  auto gone_of = [&](size_t k, const NCollection_List<TopoDS_Shape>& left, double part, std::vector<gp_Pnt>& out) {
    BRepTopAdaptor_FClass2d                               on(sheets[k].face, 1e-9);
    std::vector<std::unique_ptr<BRepTopAdaptor_FClass2d>> pieces;
    for (const TopoDS_Shape& f : left)
      pieces.push_back(std::make_unique<BRepTopAdaptor_FClass2d>(TopoDS::Face(f), 1e-9));
    double a0, a1, b0, b1;
    BRepTools::UVBounds(sheets[k].face, a0, a1, b0, b1);
    constexpr int N = 40;
    int           gone = 0, held = 0;
    work_steps(50);
    for (int i = 0; i < N; ++i)
      for (int j = 0; j < N; ++j)
      {
        const gp_Pnt2d x(a0 + (a1 - a0) * (i + 0.5) / N, b0 + (b1 - b0) * (j + 0.5) / N);
        if (on.Perform(x) != TopAbs_IN)
          continue;
        ++held;
        if (std::any_of(pieces.begin(), pieces.end(), [&](const auto& f) { return f->Perform(x) != TopAbs_OUT; }))
        {
          // (Too few lost, were all the others.)
          if ((double)(N * N - held) / (N * N) < 0.5 * part - 0.02)
            return false;
          continue;
        }
        ++gone, --held;
        out.push_back(BRep_Tool::Surface(sheets[k].face)->Value(x.X(), x.Y()));
      }
    if (dbg)
      std::fprintf(stderr, "sheets:   sheet %zu: %d of %d points lost\n", k, gone, gone + held);
    return (double)gone / std::max(1, gone + held) >= 0.5 * part - 0.02;
  };
  std::vector<Bnd_Box> boxes; // (each kept face's, with the wall)
  for (const Kept& K : faces_kept)
  {
    boxes.emplace_back();
    BRepBndLib::Add(K.face, boxes.back(), false);
    boxes.back().Enlarge(t);
  }
  BRepClass3d_SolidClassifier in(solid);
  // (Asked of the part alone, so once a point: each looser fuse loses many of the same ones.)
  std::map<std::array<double, 3>, bool> asked_before;
  auto                                  matters = [&](const std::vector<gp_Pnt>& points) {
    const auto at = [](const gp_Pnt& q) { return std::array<double, 3>{q.X(), q.Y(), q.Z()}; };
    for (const gp_Pnt& q : points)
      if (const auto b = asked_before.find(at(q)); b != asked_before.end() && b->second)
        return true;
    // (Whether any of them matters: spread out, the first that does comes soon.)
    size_t step = std::max<size_t>(1, (size_t)(0.618 * (double)points.size()));
    while (std::gcd(step, points.size()) > 1)
      ++step;
    size_t last_near = 0;
    for (size_t n = 0; n < points.size(); ++n)
    {
      const gp_Pnt& q            = points[n * step % points.size()];
      const auto [before, fresh] = asked_before.try_emplace(at(q), false);
      if (!fresh)
        continue;
      in.Perform(q, 1e-9);
      if (in.State() != TopAbs_IN)
        continue;
      const TopoDS_Shape v        = BRepBuilderAPI_MakeVertex(q).Vertex();
      bool               near_one = false;
      for (size_t i = 0; i < faces_kept.size() && !near_one; ++i)
      {
        const size_t f = (last_near + i) % faces_kept.size(); // (the last point's first)
        if (boxes[f].IsOut(q))
          continue;
        if (work_steps(10))
          return true;
        BRepExtrema_DistShapeShape dd(v, faces_kept[f].face);
        if (near_one = dd.IsDone() && dd.NbSolution() > 0 && dd.Value() < t - 5e-6 && on_its_side(dd, faces_kept[f].face, q, faces_kept[f].beside); near_one)
          last_near = f;
      }
      if (near_one)
        continue;
      if (dbg)
        std::fprintf(stderr, "sheets:     lost at %.3f %.3f %.3f\n", q.X() * 1e3, q.Y() * 1e3, q.Z() * 1e3);
      before->second = true;
      return true;
    }
    return false;
  };
  std::unique_ptr<BOPAlgo_Builder>            gf;
  int                                         lost = -1;
  std::vector<NCollection_List<TopoDS_Shape>> parts(sheets.size()); // (each sheet's)
  std::vector<double>                         whole(sheets.size(), 0);  // (its area, where its pieces' tells)
  std::vector<bool>                           all_there(sheets.size());
  auto parts_of = [&](size_t k) {
    const NCollection_List<TopoDS_Shape>& m    = gf->Modified(sheets[k].face);
    double                                sum  = 0, off = 0;
    bool                                  back = false;
    for (const TopoDS_Shape& x : m)
    {
      const double a = flat_area(x);
      sum += a, back = back || a < 0;
    }
    all_there[k] = m.IsEmpty() || (!back && std::abs(sum - flat[k]) < 1e-4 * flat[k]);
    if (all_there[k])
      return m;
    NCollection_List<TopoDS_Shape> fs;
    fs.Append(sheets[k].face);
    for (const TopoDS_Shape& x : m)
      fs.Append(x);
    measure(fs);
    whole[k] = area(sheets[k].face), sum = 0, back = false;
    for (const TopoDS_Shape& x : m)
      sum += area(x), back = back || area(x) < 0;
    if (!back && std::abs(sum - whole[k]) < 1e-4 * whole[k])
      return m;
    NCollection_List<TopoDS_Shape> out;
    const bool                     ok = traced(sheets[k].face, *gf, out);
    measure(out);
    for (const TopoDS_Shape& x : out)
      off += area(x);
    if (dbg)
      std::fprintf(stderr, "sheets:   sheet %zu's parts %d with %.3f of %.3f mm2; traced %d: %d with %.3f\n", k, m.Extent(), sum * 1e6, whole[k] * 1e6, (int)ok, out.Extent(), off * 1e6);
    return ok && (back || std::abs(off - whole[k]) < std::abs(sum - whole[k]) - 1e-4 * whole[k]) ? out : m;
  };
  for (const TopoDS_Vertex& v : corners_nearly_met(sheets, solid, dbg))
    args.Append(v);
  for (const double looser : {0.0, 1e-6, 3e-6, 1e-5})
  {
    gf = std::make_unique<BOPAlgo_Builder>();
    gf->SetArguments(args);
    gf->SetFuzzyValue(looser);
    gf->SetNonDestructive(true); // (or a try's tolerances stay on the sheets for the next)
    gf->SetRunParallel(true);
    gf->Perform();
    if (gf->HasErrors())
      continue;
    lap("fuse");
    lost = -1;
    std::vector<std::pair<double, size_t>> asked; // (part lost, sheet)
    for (size_t k = 0; k < sheets.size() && lost < 0; ++k)
    {
      const NCollection_List<TopoDS_Shape>& m   = parts[k] = parts_of(k);
      double                                sum = 0;
      if (all_there[k])
        continue;
      for (const TopoDS_Shape& x : m)
        sum += area(x);
      if (dbg && std::abs(sum - whole[k]) > 1e-3 * whole[k])
        std::fprintf(stderr, "sheets:   sheet %zu in %d parts: %.3f of %.3f mm2 (looser by %.0e)\n", k, m.Extent(), sum * 1e6, whole[k] * 1e6, looser);
      if (sum > whole[k] * (1 + 1e-2))
        lost = (int)k;
      else if (sum < whole[k] * (1 - 1e-2))
        asked.push_back({1 - sum / whole[k], k});
    }
    lap("pieces");
    // (The most lost first, and what tells quickest for all of them before the part is asked.)
    std::sort(asked.rbegin(), asked.rend());
    std::vector<std::vector<gp_Pnt>> gone(asked.size());
    for (size_t a = 0; a < asked.size() && lost < 0; ++a)
      if (!gone_of(asked[a].second, parts[asked[a].second], asked[a].first, gone[a]))
        lost = (int)asked[a].second;
    lap("gone");
    std::vector<gp_Pnt> all;
    for (const std::vector<gp_Pnt>& g : gone)
      all.insert(all.end(), g.begin(), g.end());
    if (lost < 0 && matters(all))
      lost = (int)asked[0].second;
    lap("losses");
    if (lost < 0)
      break;
  }
  if (gf->HasErrors() || lost >= 0)
    return why = "a sheet lost where the others cut it", false;
  for (const NCollection_List<TopoDS_Shape>& m : parts)
    for (const TopoDS_Shape& x : m)
      without_stray_poles(TopoDS::Face(x));
  NCollection_List<TopoDS_Shape> pieces;
  {
    ShapeIMap once;
    for (size_t k = 0; k < sheets.size(); ++k)
    {
      if (parts[k].IsEmpty() && !gf->IsDeleted(sheets[k].face) && once.Add(sheets[k].face) == once.Extent())
        pieces.Append(sheets[k].face);
      for (const TopoDS_Shape& x : parts[k])
        if (!once.Contains(x))
          once.Add(x), pieces.Append(x);
    }
  }
  BOPAlgo_MakerVolume mv;
  mv.SetArguments(pieces);
  mv.SetIntersect(false);
  mv.SetAvoidInternalShapes(true); // (what ends inside a cell: no wall of it)
  mv.SetRunParallel(true);
  mv.Perform();
  lap("split");
  if (mv.HasErrors())
    return why = "the sheets don't split space", false;
  // Each cell in the cavity where it lies on the inner side of each of its sheets (or past where faces meet at an inward
  // corner), and a point just off each of its faces, inside it, is inside the part and further than the wall from every
  // kept face (but at the opening's edges, where the wall ends).
  const double                eps = 1e-3 * t;
  const char* const           PARTED = "a hollow the sheets don't bound all round";
  std::vector<TopoDS_Shape>   cavity, partly;
  const bool                  any_folds = std::any_of(faces_kept.begin(), faces_kept.end(), [](const Kept& K) { return K.folds; });
  const bool                  outside   = space_around_walls(faces_kept, removed, t);
  std::vector<TopoDS_Shape>   doubtful; // (outward, left in the wall though most of its sides are further than the wall)
  std::vector<TopoDS_Shape>   crumbs;
  int                         cells = 0, mixed = 0, slivers = 0;
  bool                        torn = false; // (a cell part hollow, part wall: a sheet that should part it isn't there)
  ShapeIMap                   open_parts, inward, ended;
  for (const TopoDS_Shape& f : removed)
    TopExp::MapShapes(f, open_parts), TopExp::MapShapes(f, ended);
  for (const Kept& K : faces_kept)
    if (K.folds)
      TopExp::MapShapes(K.face, ended);
  for (int i = 1; i <= ef.Extent(); ++i)
    if (ef.FindFromIndex(i).Extent() == 2 && inward_edge(TopoDS::Edge(ef.FindKey(i)), TopoDS::Face(ef.FindFromIndex(i).First()), TopoDS::Face(ef.FindFromIndex(i).Last())))
      TopExp::MapShapes(ef.FindKey(i), inward);
  std::map<int, int> sheet_of; // (each split face's sheet)
  ShapeIMap          split;
  for (size_t k = 0; k < sheets.size(); ++k)
  {
    const NCollection_List<TopoDS_Shape>& m = parts[k];
    if (m.IsEmpty())
      sheet_of[split.Add(sheets[k].face)] = (int)k;
    for (const TopoDS_Shape& x : m)
      sheet_of[split.Add(x)] = (int)k;
  }
  Spreads spread;
  for (const Kept& K : faces_kept)
    spread.push_back(std::make_unique<Spread>(K.face));
  Webs webs{in, {}};
  for (const TopoDS_Shape& f : removed)
    if (outside)
      BRepBndLib::Add(f, webs.opened.emplace_back());
  for (const TopoDS_Shape& cell : cells_of(mv.Shape()))
  {
    int beyond = 0, within = 0, out = 0, behind = 0, past = 0;
    for (TopExp_Explorer x(cell, TopAbs_FACE); x.More() && (dbg || !outside || within + out + behind == 0); x.Next())
    {
      gp_Pnt p;
      gp_Dir n;
      if (!point_in(TopoDS::Face(x.Current()), p, n))
        continue;
      const gp_Pnt q = p.Translated(gp_Vec(n) * -eps);
      in.Perform(q, 1e-9);
      if (in.State() != TopAbs_IN)
      {
        ++out;
        continue;
      }
      const TopoDS_Shape v = BRepBuilderAPI_MakeVertex(q).Vertex();
      bool               near_one = false, passed = false, side = false, close = false;
      const auto         sh = sheet_of.find(split.FindIndex(x.Current()));
      for (size_t k = 0; k < faces_kept.size() && !near_one; ++k)
      {
        const bool own = sh != sheet_of.end() && faces_kept[k].face.IsSame(sheets[(size_t)sh->second].source);
        if (boxes[k].IsOut(q) && !own)
          continue;
        if (work_steps(10))
          return why = SPENT, false;
        if (!own && spread[k]->further(q, 1.01 * t))
          continue;
        if (const auto below = spread[k]->straight(q, t))
        {
          near_one = below->first < t - 1e-2 * eps && !below->second && !webs.between(spread[k]->below(q), q);
          close    = close || below->first < 1.01 * t;
          continue;
        }
        BRepExtrema_DistShapeShape dd(v, faces_kept[k].face);
        if (!dd.IsDone() || dd.NbSolution() < 1)
          return why = "a point's distance failed", false;
        const TopoDS_Shape on = dd.SupportOnShape2(1);
        near_one              = dd.Value() < t - 1e-2 * eps && !open_parts.Contains(on) && on_its_side(dd, faces_kept[k].face, q, faces_kept[k].beside) && !webs.between(dd, q);
        close                 = close || dd.Value() < 1.01 * t;
        passed                = passed || (own && inward.Contains(on));
        side                  = side || (own && ended.Contains(on) && !on.IsSame(faces_kept[k].face));
      }
      // (The way a sheet faces tells only where no other face's sheet goes on from it: by the opening or a fold.)
      // (Further than the wall from every face it is past them all, whichever way it faces.)
      if (sh != sheet_of.end() && (close || passed) && sheets[(size_t)sh->second].outward != 0 && (passed || side || sheets[(size_t)sh->second].beyond))
      {
        const gp_Dir own = x.Current().Orientation() == TopAbs_REVERSED ? n.Reversed() : n;
        // (Of two sheets in one plane the piece is the other's: that may face the other way.)
        const auto   as = occ::down_cast<Geom_Plane>(BRep_Tool::Surface(TopoDS::Face(x.Current()))), of = occ::down_cast<Geom_Plane>(BRep_Tool::Surface(sheets[(size_t)sh->second].face));
        const int    way = !as.IsNull() && !of.IsNull() && as->Axis().Direction().Dot(of->Axis().Direction()) * (as->Position().Direct() == of->Position().Direct() ? 1 : -1) < 0 ? -1 : 1;
        if (own.XYZ().Dot(n.XYZ()) * sheets[(size_t)sh->second].outward * way < 0)
          ++(passed ? past : behind);
      }
      near_one ? ++within : ++beyond;
      if (dbg && (near_one || behind > 0) && sh != sheet_of.end())
        std::fprintf(stderr, "sheets:     cell %d face of sheet %d %s at %.3f %.3f %.3f\n", cells, sh->second, near_one ? "near" : "behind", q.X() * 1e3, q.Y() * 1e3, q.Z() * 1e3);
    }
    if (dbg)
    {
      Bnd_Box b;
      BRepBndLib::AddOptimal(cell, b, false, false);
      double x0, y0, z0, x1, y1, z1;
      b.Get(x0, y0, z0, x1, y1, z1);
      std::fprintf(stderr, "sheets:   cell %d: %.4f mm3 beyond %d within %d out %d behind %d, %.3f..%.3f %.3f..%.3f %.3f..%.3f of", cells, volume_of(cell) * 1e9, beyond, within, out, behind, x0 * 1e3, x1 * 1e3, y0 * 1e3, y1 * 1e3, z0 * 1e3, z1 * 1e3);
      for (TopExp_Explorer x(cell, TopAbs_FACE); x.More(); x.Next())
        std::fprintf(stderr, " %d", sheet_of.count(split.FindIndex(x.Current())) ? sheet_of[split.FindIndex(x.Current())] : -1);
      std::fprintf(stderr, "\n");
    }
    // (A crumb behind a sheet that runs on past an inward corner, there but by its edge: no hollow of live's. One with
    // two sides or more in common with the hollow is a piece of it, below: left solid it's a fin in the hollow.)
    const bool crumb = past > 0 && !removed.empty() && volume_of(cell) < 1e-2 * t * t * t;
    slivers += crumb;
    // (Outward, one that small past an edge of the opening, a hair from the wall on one side: as most of its sides are.)
    // (Or all the space round the wall, where at a corner of the opening one face's wall ends in the next one's side run on.)
    const bool most = outside && within > 0 && out + behind == 0 && (beyond > 10 * within || (beyond > 2 * within && volume_of(cell) < t * t * t));
    if (beyond > 0 && (within + out + behind == 0 || most))
      (crumb ? crumbs : cavity).push_back(cell);
    else if (beyond > 0 && within + out > 0)
    {
      ++mixed;
      torn = torn || (within > 0 && !outside && volume_of(cell) > 1e-2 * t * t * t);
      if (beyond > within + out && outside && !crumb)
        doubtful.push_back(cell);
      if (beyond > within + out && !outside && !crumb)
      {
        // (Before the slabs what the other cells are tells which way comes next.)
        if (!tried.early && has_room(cell, faces_kept, t))
          return why = PARTED, false;
        partly.push_back(cell);
      }
    }
    ++cells;
  }
  ShapeIMap sides;
  for (const TopoDS_Shape& c : cavity)
    TopExp::MapShapes(c, TopAbs_FACE, sides);
  std::vector<TopoDS_Shape> joined;
  for (bool more = !crumbs.empty(); more;)
  {
    more = false;
    for (size_t i = 0; i < crumbs.size();)
    {
      int common = 0;
      for (TopExp_Explorer x(crumbs[i], TopAbs_FACE); x.More(); x.Next())
        common += sides.Contains(x.Current());
      if (dbg)
        std::fprintf(stderr, "sheets:   a crumb of %.4f mm3, %d sides in common with the hollow\n", volume_of(crumbs[i]) * 1e9, common);
      if (common < 2)
      {
        ++i;
        continue;
      }
      TopExp::MapShapes(crumbs[i], TopAbs_FACE, sides);
      joined.push_back(crumbs[i]), crumbs.erase(crumbs.begin() + (long)i), more = true;
    }
  }
  // (Not one that has the hollow touch itself along an edge.)
  const size_t    hollow = cavity.size();
  const ShapeIMap before = joined.empty() ? ShapeIMap() : pinched_edges(cavity);
  for (bool more = !joined.empty(); more;)
  {
    more = false;
    cavity.resize(hollow);
    cavity.insert(cavity.end(), joined.begin(), joined.end());
    const ShapeIMap pinched = pinched_edges(cavity);
    for (size_t i = 0; i < joined.size();)
    {
      bool at = false;
      for (TopExp_Explorer x(joined[i], TopAbs_EDGE); x.More() && !at; x.Next())
        at = pinched.Contains(x.Current()) && !before.Contains(x.Current());
      if (dbg && at)
        std::fprintf(stderr, "sheets:   the crumb of %.4f mm3 pinches the hollow\n", volume_of(joined[i]) * 1e9);
      if (at)
        joined.erase(joined.begin() + (long)i), more = true;
      else
        ++i;
    }
  }
  lap("told");
  if (dbg)
  {
    std::fprintf(stderr, "sheets: %zu sheets, %d cells, %zu in the cavity (", sheets.size(), cells, cavity.size());
    for (const TopoDS_Shape& c : cavity)
      std::fprintf(stderr, " %.4f", volume_of(c) * 1e9);
    std::fprintf(stderr, " mm3), %d with both\n", mixed);
  }
  // (After the slabs these same sheets may build it, a holed cone's ring; with no hollow at all only fewer of them may.)
  if (torn && tried.early && cavity.empty())
    return why = "a hollow no sheet parts from its wall", false;
  tried.waits = tried.waits || (torn && tried.early);
  const auto thick = [&] { return too_thick(cavity, solid, faces_kept, spread, inward, open_parts, outside, t, webs); };
  if (cavity.empty())
  {
    // (Before the slabs, all of them made: with fewer the same cells join, none of them a hollow either. But not where some
    // of the part is more than a wall from its faces: a cell of the hollow was read as wall.)
    const bool walls_only = !outside && !less && mixed == 0 && !thick();
    tried.settled = tried.settled || (walls_only && tried.early && slivers == 0);
    return tried.nothing = walls_only, why = "no cavity", false;
  }
  // (A boss over a rounded side of the part, a crack below it: by its tip no face's offset bounds the hollow.)
  if (std::any_of(partly.begin(), partly.end(), [&](const TopoDS_Shape& c) { return has_room(c, faces_kept, t); }))
    return why = PARTED, false;
  if (thick()
      || std::any_of(doubtful.begin(), doubtful.end(), [&](const TopoDS_Shape& c) { return too_thick({}, c, faces_kept, spread, inward, open_parts, outside, t, webs); }))
    return why = "a wall thicker than asked", false;
  // (Where faces fold, slivers they leave sealed off from the opening stay solid, as in live: its hose at 2.5 mm. A hollow
  // with room is one of its own.)
  if (!removed.empty() && any_folds && !outside)
  {
    std::vector<TopoDS_Shape> open, rest = cavity;
    ShapeIMap                 reached;
    auto                      opens = [&](const TopoDS_Shape& c) {
      for (TopExp_Explorer x(c, TopAbs_FACE); x.More(); x.Next())
      {
        const auto k = sheet_of.find(split.FindIndex(x.Current()));
        if (reached.Contains(x.Current()) || (k != sheet_of.end() && sheets[(size_t)k->second].source.IsNull()))
          return true;
      }
      return false;
    };
    for (bool more = true; more;)
    {
      more = false;
      for (size_t k = 0; k < rest.size();)
      {
        if (!opens(rest[k]))
        {
          ++k;
          continue;
        }
        TopExp::MapShapes(rest[k], TopAbs_FACE, reached);
        open.push_back(rest[k]), rest.erase(rest.begin() + (long)k), more = true;
      }
    }
    if (open.empty())
      return why = "no cavity at the opening", false;
    const size_t at_opening = open.size();
    // (No sliver, however shallow, where no offset runs back over itself: one that folds as a whole bounds nothing.)
    const bool curls = std::any_of(faces_kept.begin(), faces_kept.end(), [](const Kept& K) { return K.curls; });
    std::copy_if(rest.begin(), rest.end(), std::back_inserter(open), [&](const TopoDS_Shape& c) { return !curls || has_room(c, faces_kept, t); });
    if (dbg)
      std::fprintf(stderr, "sheets: %zu cells open, %zu sealed off, %zu of them with room\n", at_opening, rest.size(), open.size() - at_opening);
    cavity = std::move(open);
  }
  lap("not thick");
  // (Outward by a face its neighbours run into smoothly a wall ends as thin as that face runs on over it.)
  // (Nor is a side any where the cavity is on both sides of it.)
  ShapeIMap ending, seen, within;
  if (outside)
  {
    for (const TopoDS_Shape& c : cavity)
      for (TopExp_Explorer x(c, TopAbs_FACE); x.More(); x.Next())
        if (const auto k = sheet_of.find(split.FindIndex(x.Current())); k != sheet_of.end() && (sheets[(size_t)k->second].source.IsNull() || sheets[(size_t)k->second].rim))
          TopExp::MapShapes(x.Current(), ending);
        else if (const int n = seen.Extent(); seen.Add(x.Current()) <= n)
          within.Add(x.Current());
  }
  OpenedAt angled; // (the opening's edges where the faces meet at an angle; by a tangent one the wall ends flat)
  for (int i = 1; i <= ef.Extent() && !outside; ++i)
    if (ef.FindFromIndex(i).Extent() == 2 && open_parts.Contains(ef.FindKey(i)) && !BRep_Tool::Degenerated(TopoDS::Edge(ef.FindKey(i))) &&
        !smooth_somewhere(TopoDS::Edge(ef.FindKey(i)), TopoDS::Face(ef.FindFromIndex(i).First()), TopoDS::Face(ef.FindFromIndex(i).Last()), 1))
    {
      const TopoDS_Face first = TopoDS::Face(ef.FindFromIndex(i).First()), last = TopoDS::Face(ef.FindFromIndex(i).Last());
      const bool        fore  = std::any_of(removed.begin(), removed.end(), [&](const TopoDS_Shape& g) { return g.IsSame(first); });
      angled.Bind(ef.FindKey(i), {fore ? first : last, outer_corner(TopoDS::Edge(ef.FindKey(i)), fore ? last : first, fore ? first : last)});
    }
  if (too_thin(cavity, faces_kept, spread, open_parts, angled, ending, within, t))
    return why = "a wall thinner than asked", false;
  lap("not thin");
  // The cavity's own faces: those of one cell only.
  std::map<int, int> uses;
  ShapeIMap          all;
  for (const TopoDS_Shape& c : cavity)
    for (TopExp_Explorer x(c, TopAbs_FACE); x.More(); x.Next())
      ++uses[all.Add(x.Current())];
  std::vector<TopoDS_Face> own;
  for (const TopoDS_Shape& c : cavity)
    for (TopExp_Explorer x(c, TopAbs_FACE); x.More(); x.Next())
      if (uses[all.FindIndex(x.Current())] == 1)
        own.push_back(TopoDS::Face(x.Current()));
  std::vector<TopoDS_Face> openings;
  for (const TopoDS_Face& f : own)
    if (const auto k = sheet_of.find(split.FindIndex(f)); k != sheet_of.end() && sheets[(size_t)k->second].source.IsNull())
      openings.push_back(f);
  if (left_closed(removed, openings, faces_kept, inward, open_parts, t))
    return why = "a removed face left closed", false;
  // (A closed face's two halves that touch: one face.)
  std::vector<TopoDS_Face> in_whole = own;
  int                      wholes   = 0;
  {
    std::vector<const Geom_Surface*> round(own.size(), nullptr);
    std::map<int, std::vector<size_t>> by_edge;
    ShapeIMap                          edges;
    for (size_t i = 0; i < own.size(); ++i)
    {
      const auto k = sheet_of.find(split.FindIndex(own[i]));
      if (k == sheet_of.end() || sheets[(size_t)k->second].round.IsNull())
        continue;
      round[i] = sheets[(size_t)k->second].round.get();
      for (TopExp_Explorer x(own[i], TopAbs_EDGE); x.More(); x.Next())
        by_edge[edges.Add(x.Current())].push_back(i);
    }
    std::vector<size_t> group(own.size());
    std::iota(group.begin(), group.end(), (size_t)0);
    for (const auto& [e, at] : by_edge)
      for (const size_t i : at)
        if (round[i] == round[at[0]] && group[i] != group[at[0]])
        {
          const size_t was = group[i], now = group[at[0]];
          std::replace(group.begin(), group.end(), was, now);
        }
    std::map<size_t, std::vector<size_t>> groups;
    for (size_t i = 0; i < own.size(); ++i)
      if (round[i] != nullptr)
        groups[group[i]].push_back(i);
    for (const auto& [g, at] : groups)
    {
      std::vector<TopoDS_Face> half;
      for (const size_t i : at)
        half.push_back(own[i]);
      const TopoDS_Face f = half.size() < 2 ? TopoDS_Face() : whole_of(half, sheets[(size_t)sheet_of[split.FindIndex(half[0])]].round);
      if (dbg && half.size() > 1)
        std::fprintf(stderr, "sheets: %zu pieces of a round face, one again %d\n", half.size(), (int)!f.IsNull());
      if (f.IsNull())
        continue;
      ++wholes;
      for (const size_t i : at)
        in_whole[i] = f;
    }
  }
  // (A folding face's offset and the straight sheet that goes on from its fold: one face, as an offset run on is.)
  const std::vector<TopoDS_Face> in_round = in_whole;
  int                            run_ons  = 0;
  {
    std::map<int, std::vector<size_t>> by_sheet;
    for (size_t i = 0; i < own.size(); ++i)
      if (const auto k = sheet_of.find(split.FindIndex(own[i])); k != sheet_of.end())
        by_sheet[k->second].push_back(i);
    auto touch = [](const TopoDS_Shape& a, const TopoDS_Shape& b) {
      ShapeIMap m;
      TopExp::MapShapes(a, TopAbs_EDGE, m);
      for (TopExp_Explorer x(b, TopAbs_EDGE); x.More(); x.Next())
        if (x.Current().Orientation() != TopAbs_INTERNAL && m.Contains(x.Current()))
          return true;
      return false;
    };
    for (const auto& [kb, straight] : by_sheet)
      if (sheets[(size_t)kb].beyond)
        for (const auto& [ka, bent] : by_sheet)
        {
          if (sheets[(size_t)ka].beyond || sheets[(size_t)ka].source.IsNull() || !sheets[(size_t)ka].source.IsSame(sheets[(size_t)kb].source))
            continue;
          // (The pieces of both that hang together with the first straight one.)
          std::vector<size_t> at = {straight[0]};
          for (size_t j = 0; j < at.size(); ++j)
            for (const std::vector<size_t>* more : {&straight, &bent})
              for (const size_t i : *more)
                if (std::find(at.begin(), at.end(), i) == at.end() && touch(own[at[j]], own[i]))
                  at.push_back(i);
          std::vector<TopoDS_Face> offs, lines;
          for (const size_t i : at)
          {
            std::vector<TopoDS_Face>& to = std::find(straight.begin(), straight.end(), i) != straight.end() ? lines : offs;
            if (std::none_of(to.begin(), to.end(), [&](const TopoDS_Face& f) { return f.IsSame(in_whole[i]); }))
              to.push_back(in_whole[i]);
          }
          if (offs.empty())
            continue;
          std::string       off;
          const TopoDS_Face f = past_its_fold(offs, lines, off);
          if (dbg)
            std::fprintf(stderr, "sheets: a fold's %zu + %zu pieces, one face %d %s\n", offs.size(), lines.size(), (int)!f.IsNull(), off.c_str());
          if (f.IsNull())
            continue;
          ++run_ons;
          for (const size_t i : at)
            in_whole[i] = f;
          break;
        }
  }
  // (Without the edges inside a face where another sheet ended in it: they bound nothing and mislead OCCT's point-in-solid
  // test; a cone's piece with its tip. A face that stands at several places stays one face.)
  NCollection_DataMap<TopoDS_Shape, TopoDS_Shape, TopTools_ShapeMapHasher> bare;
  const auto bared = [&](std::vector<TopoDS_Face> fs) {
    for (TopoDS_Face& f : fs)
    {
      if (!bare.IsBound(f))
      {
        const TopoDS_Shape c = without_inner_edges(f), w = with_its_tip(c.IsNull() ? f : TopoDS::Face(c));
        bare.Bind(f, w.IsNull() ? c : w);
      }
      if (const TopoDS_Shape& b = bare.Find(f); !b.IsNull())
        f = TopoDS::Face(b.Oriented(f.Orientation()));
    }
    return fs;
  };
  const std::vector<TopoDS_Face> own_bare = bared(own), round_bare = bared(in_round);
  in_whole = bared(in_whole);
  // (Each hollow a solid of its own: the faces joined by their edges.)
  auto hollow_of = [&](const std::vector<TopoDS_Face>& fs) -> TopoDS_Shape {
    ShapeIMap                in, by_edge;
    std::vector<TopoDS_Face> left;
    for (const TopoDS_Face& f : fs)
      if (!in.Contains(f))
        in.Add(f), left.push_back(f);
    std::vector<TopoDS_Shape> hollows;
    while (!left.empty())
    {
      TopoDS_Shell sh;
      bld.MakeShell(sh);
      by_edge.Clear();
      for (bool more = true; more;)
      {
        more = false;
        for (size_t i = 0; i < left.size();)
        {
          bool beside = by_edge.IsEmpty();
          for (TopExp_Explorer x(left[i], TopAbs_EDGE); x.More() && !beside; x.Next())
            beside = by_edge.Contains(x.Current());
          if (!beside)
          {
            ++i;
            continue;
          }
          TopExp::MapShapes(left[i], TopAbs_EDGE, by_edge);
          bld.Add(sh, left[i]), left.erase(left.begin() + (long)i), more = true;
        }
      }
      sh.Closed(true);
      TopoDS_Solid h;
      bld.MakeSolid(h), bld.Add(h, sh);
      hollows.push_back(h);
    }
    if (hollows.size() == 1)
      return hollows[0];
    // (One round a void of the part's has two shells.)
    if (std::any_of(hollows.begin(), hollows.end(), [](const TopoDS_Shape& h) { return volume_of(h) < 0; }))
    {
      TopoDS_Shell sh;
      bld.MakeShell(sh);
      for (int i = 1; i <= in.Extent(); ++i)
        bld.Add(sh, in(i));
      sh.Closed(true);
      TopoDS_Solid h;
      bld.MakeSolid(h), bld.Add(h, sh);
      return TopoDS_Shape(h);
    }
    TopoDS_Compound all;
    bld.MakeCompound(all);
    for (const TopoDS_Shape& h : hollows)
      bld.Add(all, h);
    return TopoDS_Shape(all);
  };
  // (Its faces one for each surface again, where the wall is valid with them so.)
  std::unique_ptr<BRepAlgoAPI_Cut>              cut;
  std::unique_ptr<ShapeUpgrade_UnifySameDomain> un;
  double                                        all_of = 0;
  occ::handle<BRepTools_History>                direct;
  result.Nullify();
  for (int as_one = run_ons > 0 ? 3 : wholes > 0 ? 2 : 1; as_one >= 0; --as_one)
  {
    if (as_one == 2 && wholes == 0)
      continue;
    if (as_one < 3)
      in_whole = as_one == 2 ? round_bare : own_bare;
    TopoDS_Shape one = hollow_of(in_whole);
    loops_in_turn(one);
    un.reset();
    if (as_one > 0)
    {
      un = std::make_unique<ShapeUpgrade_UnifySameDomain>(one, true, true, false);
      un->Build();
      one = un->Shape();
      loops_in_turn(one);
    }
    if (one.IsNull())
      continue;
    lap("one");
    direct = new BRepTools_History;
    if (hollowed(solid, one, removed, faces_kept, t, result, *direct))
    {
      if (dbg)
        std::fprintf(stderr, "sheets: cavity %d put in without a cut, %.6f + %.6f of %.6f mm3\n", as_one, volume_of(result) * 1e9, volume_of(one) * 1e9, volume_of(solid) * 1e9);
      break;
    }
    direct.Nullify();
    lap("direct");
    all_of          = all_of != 0 ? all_of : volume_of(solid);
    auto       c    = std::make_unique<BRepAlgoAPI_Cut>(solid, one);
    const bool good = !c->HasErrors() && BRepCheck_Analyzer(c->Shape()).IsValid() && std::abs(volume_of(c->Shape()) + volume_of(one) - all_of) < 1e-3 * all_of;
    if (dbg)
    {
      ShapeIMap m;
      TopExp::MapShapes(one, TopAbs_FACE, m);
      std::fprintf(stderr, "sheets: cavity %s %.4f mm3 valid %d, %d faces; cut %d\n", as_one > 2 ? "run on" : as_one > 1 ? "whole" : as_one > 0 ? "joined" : "plain", volume_of(one) * 1e9, (int)BRepCheck_Analyzer(one).IsValid(), m.Extent(), (int)good);
    }
    if (!good)
      continue;
    cut = std::move(c), result = cut->Shape();
    break;
  }
  if (result.IsNull())
  {
    // (The same sheets, asked for again after the slabs, end the same way.)
    if (tried.early && !less)
      tried.settled = true;
    return why = "the cavity's cut failed", false;
  }
  lap("cavity");
  history = new BRepTools_History;
  history->Merge(cut ? cut->History() : direct);
  ShapeIMap                            outer;
  const occ::handle<BRepTools_History> level = join_level_sides(solid, history, result, outer);
  if (!level.IsNull())
    history->Merge(level);
  if (!removed.empty() && !outside)
    drop_loose(result, faces_kept, history);
  // (Each inner face from the kept face whose sheet it is.)
  {
    ShapeIMap walls, taken;
    TopExp::MapShapes(result, TopAbs_FACE, walls);
    for (size_t i = 0; i < own.size(); ++i)
    {
      const auto k = sheet_of.find(split.FindIndex(own[i]));
      if (k == sheet_of.end() || sheets[(size_t)k->second].source.IsNull())
        continue;
      NCollection_List<TopoDS_Shape> now, end;
      if (un)
        now = un->History()->Modified(in_whole[i]);
      if (now.IsEmpty())
        now.Append(in_whole[i]);
      for (const TopoDS_Shape& f : now)
      {
        const NCollection_List<TopoDS_Shape> m = cut ? cut->Modified(f) : NCollection_List<TopoDS_Shape>();
        if (m.IsEmpty())
          end.Append(f);
        for (const TopoDS_Shape& g : m)
          end.Append(g);
      }
      if (!level.IsNull())
      {
        NCollection_List<TopoDS_Shape> then;
        for (const TopoDS_Shape& f : end)
        {
          const NCollection_List<TopoDS_Shape> m = level->Modified(f);
          if (m.IsEmpty())
            then.Append(f);
          for (const TopoDS_Shape& g : m)
            then.Append(g);
        }
        end = then;
      }
      for (const TopoDS_Shape& f : end)
        if (walls.Contains(f) && !outer.Contains(f) && !taken.Contains(f))
          taken.Add(f), history->AddGenerated(sheets[(size_t)k->second].source, f), faces.push_back({f, sheets[(size_t)k->second].source});
    }
  }
  lap("cut");
  ends_with_its_faces(result, faces);
  if (dbg)
    std::fprintf(stderr, "sheets: wall %.4f mm3 valid %d\n", volume_of(result) * 1e9, (int)BRepCheck_Analyzer(result).IsValid());
  return true;
}

// Whether the face's offset may bound no cavity: every one of a few points over it lies nearer than the wall to a kept face.
// (A sheet that bounds one says so by its first points, where looking for them all takes a tenth of a second.)
static bool may_be_dead(const TopoDS_Face& f, const std::vector<std::pair<TopoDS_Face, Bnd_Box>>& kept, Spreads& spread, double t)
{
  const auto near_to = [&](const gp_Pnt& p, size_t k) {
    if (kept[k].second.Distance(Bnd_Box(p, p)) >= t)
      return false;
    if (!spread[k])
      spread[k] = std::make_unique<Spread>(kept[k].first);
    if (spread[k]->at_least(p) >= 0.999 * t || spread[k]->further(p, t))
      return false;
    work_steps(10);
    if (!spread[k]->at.empty())
      return spread[k]->from(p) < 0.999 * t;
    const BRepExtrema_DistShapeShape d(BRepBuilderAPI_MakeVertex(p).Vertex(), kept[k].first);
    return d.IsDone() && d.Value() < 0.999 * t;
  };
  const BRepAdaptor_Surface on(f);
  BRepTopAdaptor_FClass2d   in(f, 1e-9);
  double                    u0, u1, v0, v1;
  BRepTools::UVBounds(f, u0, u1, v0, v1);
  size_t last = 0;
  for (int i = 0; i < 81; ++i)
  {
    // (Its middle first.)
    const int      m = (i + 40) % 81;
    const gp_Pnt2d q(u0 + (u1 - u0) * (m % 9 + 0.5) / 9, v0 + (v1 - v0) * (m / 9 + 0.5) / 9);
    gp_Pnt         p;
    gp_Vec         du, dv;
    if (in.Perform(q) == TopAbs_OUT)
      continue;
    on.D1(q.X(), q.Y(), p, du, dv);
    const gp_Vec n = du.Crossed(dv);
    if (n.Magnitude() < 1e-20)
      continue;
    p.Translate(n.Normalized() * (f.Orientation() == TopAbs_REVERSED ? t : -t));
    bool covered = near_to(p, last);
    for (size_t k = 0; k < kept.size() && !covered; ++k)
      if (k != last && near_to(p, k))
        covered = true, last = k;
    if (!covered)
      return false;
  }
  return true;
}

TopoDS_Shape without_inner_edges(const TopoDS_Shape& face)
{
  const auto inside = [](const TopoDS_Shape& x) { return x.Orientation() == TopAbs_INTERNAL || x.Orientation() == TopAbs_EXTERNAL; };
  bool       has    = false;
  for (TopoDS_Iterator w(face); w.More() && !has; w.Next())
  {
    has = inside(w.Value());
    for (TopoDS_Iterator x(w.Value()); x.More() && !has; x.Next())
      has = inside(x.Value());
  }
  if (!has)
    return {};
  BRep_Builder bb;
  TopoDS_Shape nf = face.EmptyCopied();
  // (Children as placed (orientation and location composed): Add undoes the parent's own.)
  for (TopoDS_Iterator w(face); w.More(); w.Next())
  {
    if (inside(w.Value()) || w.Value().ShapeType() != TopAbs_WIRE)
      continue;
    TopoDS_Shape nw = w.Value().EmptyCopied();
    int          n  = 0;
    for (TopoDS_Iterator x(w.Value()); x.More(); x.Next())
      if (!inside(x.Value()))
        bb.Add(nw, x.Value()), ++n;
    if (n == 0)
      continue;
    nw.Closed(w.Value().Closed());
    bb.Add(nf, nw);
  }
  return nf;
}

// Whether a kept free-form face has a side drawn together in a point: its offset has no plain normal there, and a fuse
// asks for it so often that it takes half a minute.
static bool free_form_pole(const TopoDS_Shape& solid, const std::vector<TopoDS_Shape>& removed)
{
  for (TopExp_Explorer f(solid, TopAbs_FACE); f.More(); f.Next())
  {
    if (std::any_of(removed.begin(), removed.end(), [&](const TopoDS_Shape& r) { return r.IsSame(f.Current()); }))
      continue;
    if (BRepAdaptor_Surface(TopoDS::Face(f.Current()), false).GetType() <= GeomAbs_Torus)
      continue;
    for (TopExp_Explorer e(f.Current(), TopAbs_EDGE); e.More(); e.Next())
      if (BRep_Tool::Degenerated(TopoDS::Edge(e.Current())))
        return true;
  }
  return false;
}

bool shell_by_sheets(const TopoDS_Shape& solid, const std::vector<TopoDS_Shape>& removed, double t, TopoDS_Shape& result,
                     occ::handle<BRepTools_History>& history, std::vector<std::pair<TopoDS_Shape, TopoDS_Shape>>& faces, std::string& why, SheetTry which, SheetTries& left)
{
  // (A sheet that can't be made may be one the cavity never comes to. All of them first: a sheet run on past its face can
  // bound the cavity where the face's own offset doesn't. Where nothing folds the ordinary ways, a tenth of a second
  // quicker, come first; after them the second try is made even with all the sheets there.)
  const bool folding = which == SheetTry::Folding, fewer = left.fewer;
  Tried      tried;
  tried.early  = which == SheetTry::Early;
  tried.making = left.making;
  // (A surface OCCT throws on, one that isn't smooth or has no normal somewhere, is none this way builds.)
  const auto by = [&](bool leave) {
    try
    {
      return by_sheets(solid, removed, t, result, history, faces, why, folding, leave, tried);
    }
    catch (const Standard_Failure& e)
    {
      // (A kept face with a crease has no offset, and no other way builds its wall: a minute of slabs came to the same error.)
      if (std::strstr(e.GetMessageString(), "no C1") != nullptr)
        throw;
      why = std::string("threw ") + e.GetMessageString(), tried.settled = true;
      return false;
    }
  };
  if (which == SheetTry::Early && free_form_pole(solid, removed))
    return why = "a free-form face with a pole: after the slabs", false;
  if (folding || left.all)
  {
    if (by(false))
      return true;
    if (tried.large)
    {
      if (by(true))
        return true;
      if (!tried.costly && std::none_of(tried.dead.begin(), tried.dead.end(), [](char d) { return d; }))
      {
        const bool ok = by(false);
        left          = {false, false, {}};
        return ok;
      }
      // (With all of them only after the other ways, and briefly: a valve's took 35 s to no body.)
      left       = {!tried.costly, false, {}, tried.nothing};
      left.large = true;
      return false;
    }
    left = {tried.waits, tried.waits || !tried.settled, {}, tried.nothing};
    left.large = tried.costly;
    left.after_slabs = tried.after_slabs;
    // (A large part's: fewer of them were tried first.)
    if (tried.waits || tried.settled || tried.nothing || !fewer || which == SheetTry::Early)
      return false;
  }
  tried.dead = left.dead;
  if (folding && !tried.fault.empty())
  {
    // (Before the other ways only if the sheet it broke at may be one to leave out; else the same would break again.)
    ShapeIMap rm;
    for (const TopoDS_Shape& f : removed)
      rm.Add(f);
    std::vector<std::pair<TopoDS_Face, Bnd_Box>> kept;
    for (TopExp_Explorer x(solid, TopAbs_FACE); x.More(); x.Next())
      if (!rm.Contains(x.Current()))
        kept.emplace_back(TopoDS::Face(x.Current()), Bnd_Box()), BRepBndLib::Add(x.Current(), kept.back().second);
    Spreads spread(kept.size());
    if (std::none_of(tried.fault.begin(), tried.fault.end(), [&](const TopoDS_Face& f) { return may_be_dead(f, kept, spread, t); }))
    {
      if (std::getenv("NOSHAPE_SHELL_DEBUG"))
        std::fprintf(stderr, "sheets: the sheet it broke at bounds the cavity: after the other ways\n");
      return false;
    }
  }
  const bool ok = by(true);
  left          = {false, tried.waits, tried.dead, tried.nothing};
  return ok;
}

// Whether more than two of the kept faces are free-form: their offsets meet slowly, a second a pair (seven of them 25 s,
// more than all the other ways take; a spring's 18 extruded curves 7 s to no body).
static bool many_free_form(const TopoDS_Shape& part, const ShapeIMap& removed)
{
  int free = 0;
  for (TopExp_Explorer x(part, TopAbs_FACE); x.More(); x.Next())
    if (!removed.Contains(x.Current()))
    {
      const GeomAbs_SurfaceType k = BRepAdaptor_Surface(TopoDS::Face(x.Current()), false).GetType();
      free += k == GeomAbs_BezierSurface || k == GeomAbs_BSplineSurface || k == GeomAbs_OffsetSurface || k == GeomAbs_SurfaceOfExtrusion;
    }
  return free > 2;
}

// How a face bends across its edge there, 1/m: more than 0 to its outer side (a hollow face).
static double bend_across(const TopoDS_Edge& e, const TopoDS_Face& f, double at)
{
  double a, b;
  const occ::handle<Geom2d_Curve> on = BRep_Tool::CurveOnSurface(e, f, a, b);
  if (on.IsNull())
    return 0;
  gp_Pnt2d q;
  gp_Vec2d along;
  on->D1(a + (b - a) * at, q, along);
  gp_Pnt p;
  gp_Vec su, sv, suu, svv, suv;
  BRep_Tool::Surface(f)->D2(q.X(), q.Y(), p, su, sv, suu, svv, suv);
  gp_Vec n = su.Crossed(sv);
  gp_Vec T = su * along.X() + sv * along.Y();
  if (n.Magnitude() < 1e-20 || T.Magnitude() < 1e-20)
    return 0;
  const double area = n.Magnitude();
  n.Normalize(), T.Normalize();
  const gp_Vec across = n.Crossed(T);
  const double u = across.Crossed(sv).Dot(n) / area, v = su.Crossed(across).Dot(n) / area;
  const double bend = suu.Dot(n) * u * u + 2 * suv.Dot(n) * u * v + svv.Dot(n) * v * v;
  return f.Orientation() == TopAbs_REVERSED ? -bend : bend;
}

bool corner_runs_on_bent(const TopoDS_Shape& part, const std::vector<TopoDS_Shape>& removed, double t)
{
  ShapeIMap rm;
  for (const TopoDS_Shape& f : removed)
    rm.Add(f);
  if (many_free_form(part, rm))
    return false;
  ShapeAncMap ef;
  TopExp::MapShapesAndAncestors(part, TopAbs_EDGE, TopAbs_FACE, ef);
  for (int i = 1; i <= ef.Extent(); ++i)
  {
    const TopoDS_Edge& e = TopoDS::Edge(ef.FindKey(i));
    if (ef.FindFromIndex(i).Extent() != 2 || BRep_Tool::Degenerated(e))
      continue;
    const TopoDS_Face &a = TopoDS::Face(ef.FindFromIndex(i).First()), &b = TopoDS::Face(ef.FindFromIndex(i).Last());
    if (a.IsSame(b) || rm.Contains(a) || rm.Contains(b))
      continue;
    const auto hollow = [&](const TopoDS_Face& f) {
      const GeomAbs_SurfaceType k = BRepAdaptor_Surface(f, false).GetType();
      return k != GeomAbs_Plane && k != GeomAbs_Cylinder && (bend_across(e, f, 0.25) * t > 1e-3 || bend_across(e, f, 0.6) * t > 1e-3);
    };
    if ((hollow(a) || hollow(b)) && outward_edge(e, a, b))
      return true;
  }
  return false;
}

bool opens_smoothly(const TopoDS_Shape& part, const std::vector<TopoDS_Shape>& removed, bool any)
{
  ShapeIMap rm;
  for (const TopoDS_Shape& f : removed)
    rm.Add(f);
  if (!any && many_free_form(part, rm))
    return false;
  ShapeAncMap ef;
  TopExp::MapShapesAndAncestors(part, TopAbs_EDGE, TopAbs_FACE, ef);
  for (int i = 1; i <= ef.Extent(); ++i)
  {
    if (ef.FindFromIndex(i).Extent() != 2 || BRep_Tool::Degenerated(TopoDS::Edge(ef.FindKey(i))) || rm.Contains(ef.FindFromIndex(i).First()) == rm.Contains(ef.FindFromIndex(i).Last()))
      continue;
    // (By a free-form opening the slabs end no wall early: ten of ten such Shells are right by them.)
    const TopoDS_Face &a = TopoDS::Face(ef.FindFromIndex(i).First()), &b = TopoDS::Face(ef.FindFromIndex(i).Last());
    const TopoDS_Face&        opening = rm.Contains(a) ? a : b;
    const BRepAdaptor_Surface on(opening, false);
    if (!any && on.GetType() > GeomAbs_Cone)
      continue;
    // (Nor by a hollow one, a bend's inside: it curls up over the wall's end.)
    if (!any && on.GetType() != GeomAbs_Plane &&
        (on.GetType() == GeomAbs_Cylinder ? on.Cylinder().Position().Direct() : on.Cone().Position().Direct()) == (opening.Orientation() == TopAbs_REVERSED))
      continue;
    double lo, hi;
    normals_apart(TopoDS::Edge(ef.FindKey(i)), a, b, lo, hi);
    if (hi <= 1)
      return true;
  }
  return false;
}

// Whether an outward wall has a point further off than it is thick where no edge lets it: nearest to the inside of a kept
// face or to an edge its faces run on over smoothly (a slab's end left standing past its neighbours' offsets).
bool sticks_out(const TopoDS_Shape& part, const std::vector<TopoDS_Shape>& removed, const TopoDS_Shape& wall, double t)
{
  ShapeIMap rm, own;
  for (const TopoDS_Shape& f : removed)
    rm.Add(f);
  std::vector<TopoDS_Face> kept;
  for (TopExp_Explorer x(part, TopAbs_FACE); x.More(); x.Next())
    if (own.Add(x.Current()); !rm.Contains(x.Current()))
      kept.push_back(TopoDS::Face(x.Current()));
  ShapeAncMap ef;
  TopExp::MapShapesAndAncestors(part, TopAbs_EDGE, TopAbs_FACE, ef);
  std::vector<Bnd_Box> boxes(kept.size());
  Spreads              spread(kept.size()); // (not a free-form face's, of many points)
  for (size_t k = 0; k < kept.size(); ++k)
    if (BRepBndLib::Add(kept[k], boxes[k]); BRepAdaptor_Surface(kept[k], false).GetType() <= GeomAbs_Torus)
      spread[k] = std::make_unique<Spread>(kept[k]);
  std::vector<TopoDS_Face> faces;
  for (TopExp_Explorer x(wall, TopAbs_FACE); x.More(); x.Next())
    if (!own.Contains(x.Current()))
      faces.push_back(TopoDS::Face(x.Current()));
  // (Where two kept faces meet sharply the wall fills the corner between their offsets, over a round next to it too: by a
  // knife's edge many times as far out as it is thick.)
  std::vector<std::pair<TopoDS_Edge, Bnd_Box>> corners;
  for (int e = 1; e <= ef.Extent(); ++e)
  {
    const TopoDS_Edge& on = TopoDS::Edge(ef.FindKey(e));
    if (ef(e).Extent() != 2 || BRep_Tool::Degenerated(on) || rm.Contains(ef(e).First()) || rm.Contains(ef(e).Last()) ||
        smooth_somewhere(on, TopoDS::Face(ef(e).First()), TopoDS::Face(ef(e).Last()), 8))
      continue;
    corners.emplace_back(on, Bnd_Box());
    BRepBndLib::Add(on, corners.back().second);
  }
  const auto in_a_sharp_corner = [&](const TopoDS_Shape& v, const gp_Pnt& p) {
    return std::any_of(corners.begin(), corners.end(), [&](const auto& corner) {
      const auto& [on, box] = corner;
      if (Bnd_Box(p, p).Distance(box) > 12 * t)
        return false;
      const BRepExtrema_DistShapeShape d(v, on);
      if (!d.IsDone() || d.NbSolution() < 1)
        return false;
      double at;
      if (d.SupportTypeShape2(1) == BRepExtrema_IsOnEdge)
        d.ParOnEdgeS2(1, at);
      else if (d.SupportTypeShape2(1) == BRepExtrema_IsVertex)
        at = BRep_Tool::Parameter(TopoDS::Vertex(d.SupportOnShape2(1)), on);
      else
        return false;
      const auto&  fs = ef.FindFromKey(on);
      const gp_Vec way(d.PointOnShape2(1), p), A = outward_at(on, TopoDS::Face(fs.First()), at), B = outward_at(on, TopoDS::Face(fs.Last()), at);
      if (A.Magnitude() < 1e-12 || B.Magnitude() < 1e-12)
        return false;
      const double a = way.Dot(A) / A.Magnitude(), b = way.Dot(B) / B.Magnitude(), tip = 0.5 * (A.Normalized() + B.Normalized()).Magnitude();
      return a > 0 && b > 0 && a < t + 1e-6 && b < t + 1e-6 && way.Magnitude() * tip < 1.05 * t;
    });
  };
  std::atomic<int> past{0};
  const auto       look = [&](const gp_Pnt& p) {
    const TopoDS_Shape                     v = BRepBuilderAPI_MakeVertex(p).Vertex();
    std::vector<std::pair<double, size_t>> by;
    for (size_t j = 0; j < kept.size(); ++j)
      if (const double d = Bnd_Box(p, p).Distance(boxes[j]); d < 4 * t)
        by.emplace_back(d, j);
    std::sort(by.begin(), by.end());
    double       least = 1e300;
    TopoDS_Shape at;
    bool         inside = false;
    for (const auto& [away, j] : by)
    {
      if (away >= least || least <= 1.05 * t)
        break;
      if (spread[j] && spread[j]->further(p, std::min(least, 4 * t)))
        continue;
      if (const auto below = spread[j] ? spread[j]->straight(p, t) : std::nullopt)
      {
        if (below->first < least)
          least = below->first, at = kept[j], inside = true;
        continue;
      }
      const BRepExtrema_DistShapeShape d(v, kept[j]);
      if (!d.IsDone() || d.NbSolution() < 1 || d.Value() >= least)
        continue;
      least = d.Value(), at = d.SupportOnShape2(1), inside = d.SupportTypeShape2(1) == BRepExtrema_IsInFace;
    }
    if (least <= 1.05 * t || least > 4 * t || at.IsNull())
      return;
    if (!inside && at.ShapeType() == TopAbs_EDGE)
      if (const int e = ef.FindIndex(at); e > 0 && ef(e).Extent() == 2 && !rm.Contains(ef(e).First()) && !rm.Contains(ef(e).Last()))
        inside = smooth_somewhere(TopoDS::Edge(at), TopoDS::Face(ef(e).First()), TopoDS::Face(ef(e).Last()), 8);
    // (By the opening the wall ends its own way.)
    if (!inside || std::any_of(removed.begin(), removed.end(), [&](const TopoDS_Shape& r) {
          const BRepExtrema_DistShapeShape d(v, r);
          return d.IsDone() && d.NbSolution() > 0 && d.Value() < least + 0.25 * t;
        }))
      return;
    if (in_a_sharp_corner(v, p))
      return;
    if (++past == 1 && std::getenv("NOSHAPE_SHELL_DEBUG"))
      std::fprintf(stderr, "shell: the wall sticks out at %.4f %.4f %.4f mm, %.4f mm off the part\n", p.X() * 1e3, p.Y() * 1e3, p.Z() * 1e3, least * 1e3);
  };
  OSD_Parallel::For(0, (int)faces.size(), [&](int i) {
    const TopoDS_Face&        f = faces[(size_t)i];
    const BRepAdaptor_Surface on(f);
    BRepTopAdaptor_FClass2d   in(f, 1e-9);
    double                    u0, u1, v0, v1;
    BRepTools::UVBounds(f, u0, u1, v0, v1);
    constexpr int N = 5;
    for (int k = 0; k < N * N && past.load(std::memory_order_relaxed) == 0; ++k)
    {
      const gp_Pnt2d uv(u0 + (u1 - u0) * (k % N + 0.5) / N, v0 + (v1 - v0) * (k / N + 0.5) / N);
      if (in.Perform(uv) != TopAbs_IN)
        continue;
      look(on.Value(uv.X(), uv.Y()));
    }
  });
  // (And just over each kept face's own wall: a small face's may be filled where no point of a wide side beyond it tells,
  // the mouth of a chamfered hole.)
  OSD_Parallel::For(0, (int)kept.size(), [&](int i) {
    const TopoDS_Face&          f = kept[(size_t)i];
    const BRepAdaptor_Surface   on(f, false);
    BRepTopAdaptor_FClass2d     in(f, 1e-9);
    BRepClass3d_SolidClassifier filled(wall);
    double                      u0, u1, v0, v1;
    BRepTools::UVBounds(f, u0, u1, v0, v1);
    constexpr int N = 3;
    for (int k = 0; k < N * N && past.load(std::memory_order_relaxed) == 0; ++k)
    {
      const gp_Pnt2d uv(u0 + (u1 - u0) * (k % N + 0.5) / N, v0 + (v1 - v0) * (k / N + 0.5) / N);
      if (in.Perform(uv) != TopAbs_IN)
        continue;
      gp_Pnt p;
      gp_Vec du, dv;
      on.D1(uv.X(), uv.Y(), p, du, dv);
      const gp_Vec n = du.Crossed(dv) * (f.Orientation() == TopAbs_REVERSED ? -1 : 1);
      if (n.Magnitude() < 1e-20)
        continue;
      p.Translate(n.Normalized() * (1.1 * t));
      filled.Perform(p, 1e-7);
      if (filled.State() == TopAbs_IN)
        look(p);
    }
  });
  return past > 0;
}

std::vector<double> sheet_distances(const TopoDS_Face& face, const std::vector<gp_Pnt>& points, bool threads)
{
  const Spread        spread(face);
  std::vector<double> out(points.size());
  OSD_Parallel::For(0, (int)points.size(), [&](int i) { out[(size_t)i] = std::max(spread.at_least(points[(size_t)i]), spread.at.empty() ? 0.0 : spread.from(points[(size_t)i])); }, !threads);
  return out;
}
} // namespace noshape
