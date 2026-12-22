// A Shell's wall from its faces' offset sheets: each kept face's offset surface, run on past the face, and the removed
// planes split space into cells; those whose points lie further than the wall from every kept face are the cavity. No
// sheet lies on a face of the part (slabs' outer sides do, which OCCT's Booleans cut wrongly on free-form faces), and
// corners may appear and vanish, which by_quadrics' one-to-one corners can't.
#include "shell_sheets.hpp"

#include <chrono>
#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <functional>
#include <algorithm>
#include <array>
#include <list>
#include <map>
#include <memory>
#include <numeric>
#include <set>
#include <vector>

#include <BOPAlgo_Builder.hxx>
#include <BOPAlgo_BuilderFace.hxx>
#include <BOPAlgo_MakerVolume.hxx>
#include <BOPAlgo_Splitter.hxx>
#include <BRepBuilderAPI_MakeEdge.hxx>
#include <BRepBuilderAPI_MakePolygon.hxx>
#include <BRepBuilderAPI_MakeWire.hxx>
#include <Bnd_Box.hxx>
#include <GCPnts_AbscissaPoint.hxx>
#include <math_Gauss.hxx>
#include <math_Matrix.hxx>
#include <gp_Lin.hxx>
#include <gp_Pln.hxx>
#include <BRepAdaptor_Curve.hxx>
#include <BRepAdaptor_Surface.hxx>
#include <BRepAlgoAPI_Cut.hxx>
#include <BRepAlgoAPI_Section.hxx>
#include <BRepBndLib.hxx>
#include <BRepBuilderAPI_MakeFace.hxx>
#include <BRepBuilderAPI_MakeVertex.hxx>
#include <BRepCheck_Analyzer.hxx>
#include <BRepCheck_Result.hxx>
#include <BRepClass3d_SolidClassifier.hxx>
#include <BRepClass_FaceClassifier.hxx>
#include <BRepExtrema_DistShapeShape.hxx>
#include <BRepGProp.hxx>
#include <BRepOffset.hxx>
#include <BRepBuilderAPI_Copy.hxx>
#include <BRepMesh_IncrementalMesh.hxx>
#include <BRepTools.hxx>
#include <Poly_Triangulation.hxx>
#include <BRepTopAdaptor_FClass2d.hxx>
#include <BRep_Builder.hxx>
#include <BRep_Tool.hxx>
#include <ElSLib.hxx>
#include <GProp_GProps.hxx>
#include <Geom2dAPI_Interpolate.hxx>
#include <Geom2d_Line.hxx>
#include <GeomAPI_Interpolate.hxx>
#include <GeomLProp_SLProps.hxx>
#include <Geom_BSplineSurface.hxx>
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
};

double volume_of(const TopoDS_Shape& s)
{
  GProp_GProps g;
  BRepGProp::VolumeProperties(s, g, 1e-7);
  return g.Mass();
}

// UF3-TEMP: a solid's volume about several points: the same where its boundary is closed.
void closed_volume(const TopoDS_Shape& x, const char* what)
{
  std::vector<TopoDS_Shape> fs;
  for (TopExp_Explorer e(x, TopAbs_FACE); e.More(); e.Next())
    fs.push_back(e.Current());
  double v[4];
  for (int k = 0; k < 4; ++k)
    v[k] = faces_volume_precise(fs, gp_XYZ(0.03 + (k == 1 ? 0.1 : 0), k == 2 ? 0.1 : 0, 0.006 + (k == 3 ? 0.1 : 0))) * 1e9;
  std::fprintf(stderr, "sheets: closed %s %.4f; 100 mm along x %+.4f y %+.4f z %+.4f\n", what, v[0], v[1] - v[0], v[2] - v[0], v[3] - v[0]);
  Bnd_Box box;
  BRepBndLib::Add(x, box);
  double b[6];
  box.Get(b[0], b[1], b[2], b[3], b[4], b[5]);
  const gp_XYZ c((b[0] + b[3]) / 2, (b[1] + b[4]) / 2, (b[2] + b[5]) / 2);
  std::fprintf(stderr, "sheets: closed %s about its middle %.4f %.4f %.4f: %.4f; as shown %.4f\n", what, c.X() * 1e3, c.Y() * 1e3, c.Z() * 1e3, faces_volume_precise(fs, c) * 1e9, volume_props(x).Mass() * 1e9);
  for (size_t i = 0; i < fs.size(); ++i)
  {
    const double p = faces_volume_precise({fs[i]}, gp_XYZ(0.03, 0, 0.006)) * 1e9, q = faces_volume_precise({fs[i]}, c) * 1e9, r = faces_volume_precise({fs[i]}, gp_XYZ(0.13, 0, 0.006)) * 1e9;
    GProp_GProps g;
    BRepGProp::SurfaceProperties(fs[i], g, 1e-7);
    // (About two points it differs by a third of their distance along the face's flux.)
    if (std::string(what) == "wall")
      std::fprintf(stderr, "sheets: closed face %zu area %.4f: %.4f %.4f %.4f type %d\n", i, g.Mass() * 1e6, p, q, r, (int)BRepAdaptor_Surface(TopoDS::Face(fs[i]), false).GetType());
  }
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

bool point_in(const TopoDS_Face& f, gp_Pnt& p, gp_Dir& n);
// The faces of a closed shell that go on from one another on one sheet (`sheet`: a face's, -1 none) as one face each,
// where they make one: `now` is each such face's.
TopoDS_Shell joined_on_sheets(const TopoDS_Shell& shell, const std::function<int(const TopoDS_Shape&)>& sheet, std::vector<std::pair<TopoDS_Shape, TopoDS_Shape>>& now)
{
  std::vector<TopoDS_Face>                  fs;
  TopTools_IndexedDataMapOfShapeListOfShape of;
  TopExp::MapShapesAndUniqueAncestors(shell, TopAbs_EDGE, TopAbs_FACE, of);
  ShapeIMap at;
  for (TopExp_Explorer x(shell, TopAbs_FACE); x.More(); x.Next())
    if (at.Add(x.Current()) > (int)fs.size())
      fs.push_back(TopoDS::Face(x.Current()));
  std::vector<int> group(fs.size());
  std::iota(group.begin(), group.end(), 0);
  const std::function<int(int)> root = [&](int i) { return group[(size_t)i] == i ? i : group[(size_t)i] = root(group[(size_t)i]); };
  for (int i = 1; i <= of.Extent(); ++i)
  {
    if (of.FindFromIndex(i).Extent() != 2 || BRep_Tool::Degenerated(TopoDS::Edge(of.FindKey(i))))
      continue;
    const int a = at.FindIndex(of.FindFromIndex(i).First()) - 1, b = at.FindIndex(of.FindFromIndex(i).Last()) - 1;
    if (const int k = sheet(fs[(size_t)a]); k >= 0 && k == sheet(fs[(size_t)b]) && fs[(size_t)a].Orientation() == fs[(size_t)b].Orientation())
      group[(size_t)root(a)] = root(b);
  }
  if (std::getenv("NOSHAPE_SHELL_DEBUG")) // UF3-TEMP
    for (int i = 1; i <= of.Extent(); ++i)
    {
      std::string l;
      int         same = 0;
      for (const TopoDS_Shape& f : of.FindFromIndex(i))
      {
        int n = 0;
        for (TopExp_Explorer q(f, TopAbs_EDGE); q.More(); q.Next())
          n += q.Current().IsSame(of.FindKey(i)) ? (q.Current().Orientation() == TopAbs_FORWARD ? 1 : 10) : 0;
        gp_Pnt p;
        gp_Dir d;
        if (sheet(f) != 1 && point_in(TopoDS::Face(f), p, d))
          l += " [uses " + std::to_string(n) + " at " + std::to_string(p.X() * 1e3) + " " + std::to_string(p.Y() * 1e3) + " " + std::to_string(p.Z() * 1e3) + "]";
        else
          l += " [uses " + std::to_string(n) + "]";
        l += " " + std::to_string(sheet(f)) + (fs[(size_t)at.FindIndex(f) - 1].Orientation() == TopAbs_REVERSED ? "R" : "F"), same += sheet(f) == 1;
      }
      if (same < 2)
        continue;
      BRepAdaptor_Curve c(TopoDS::Edge(of.FindKey(i)));
      const gp_Pnt      m = c.Value(0.5 * (c.FirstParameter() + c.LastParameter()));
      std::fprintf(stderr, "sheets:   pair:%s, %.3f mm at %.3f %.3f %.3f\n", l.c_str(), GCPnts_AbscissaPoint::Length(c) * 1e3, m.X() * 1e3, m.Y() * 1e3, m.Z() * 1e3);
    }
  BRep_Builder bld;
  TopoDS_Shell out;
  bld.MakeShell(out);
  for (int g = 0; g < (int)fs.size(); ++g)
  {
    std::vector<TopoDS_Face> own;
    for (size_t i = 0; i < fs.size(); ++i)
      if (root((int)i) == g)
        own.push_back(fs[i]);
    TopoDS_Face one;
    if (own.size() > 1)
    {
      std::map<int, std::pair<int, TopoDS_Shape>> uses;
      double                                      tol = 0;
      for (const TopoDS_Face& f : own)
      {
        tol = std::max(tol, BRep_Tool::Tolerance(f));
        for (TopExp_Explorer x(f.Oriented(TopAbs_FORWARD), TopAbs_EDGE); x.More(); x.Next())
        {
          auto& u = uses[of.FindIndex(x.Current())];
          ++u.first, u.second = x.Current();
        }
      }
      NCollection_List<TopoDS_Shape> edges;
      for (const auto& [i, u] : uses)
        if (u.first == 1)
          edges.Append(u.second);
      TopLoc_Location                 loc;
      const occ::handle<Geom_Surface> su = BRep_Tool::Surface(own.front(), loc);
      TopoDS_Face                     whole;
      bld.MakeFace(whole, su, loc, tol);
      BOPAlgo_BuilderFace bf;
      bf.SetFace(whole);
      bf.SetShapes(edges);
      bf.Perform();
      if (!bf.HasErrors() && bf.Areas().Extent() == 1)
      {
        one = TopoDS::Face(bf.Areas().First().Oriented(own.front().Orientation()));
        int count = 0;
        for (TopExp_Explorer x(one, TopAbs_EDGE); x.More(); x.Next())
          ++count;
        if (count != edges.Extent() || !BRepCheck_Analyzer(one).IsValid())
          one.Nullify();
      }
      if (std::getenv("NOSHAPE_SHELL_DEBUG"))
        std::fprintf(stderr, "sheets:   sheet %d: %zu faces as one: %d (%d areas, %d edges)\n", sheet(own.front()), own.size(), (int)!one.IsNull(), bf.Areas().Extent(), edges.Extent());
    }
    for (const TopoDS_Face& f : own)
      if (one.IsNull())
        bld.Add(out, f);
      else
        now.emplace_back(f, one);
    if (!one.IsNull())
      bld.Add(out, one);
  }
  out.Closed(true);
  return out;
}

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
  TopoDS_Face               face;
  occ::handle<Geom_Surface> base, off;
  double                    d;
  double                    own[4], box[4];
  bool                      closed[2] = {false, false};
  bool                      folds     = false;
  // (A closed way opened at a fold, `from` on: the face's own parameters below it stand a `period` on.)
  int                       opened = -1;
  double                    from = 0, period = 0;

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
    if (!BRep_Tool::IsClosed(e, f))
      continue;
    double                          a, b;
    const occ::handle<Geom2d_Curve> c = BRep_Tool::CurveOnSurface(e, f, a, b);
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
    if (std::getenv("NOSHAPE_SHELL_DEBUG")) // UF3-TEMP
      for (int w = 0; w < 2; ++w)
      {
        std::string l;
        for (int i = 1; i <= (w ? np->NbVKnots() : np->NbUKnots()) && l.size() < 200; ++i)
          l += " " + std::to_string(w ? np->VKnot(i) : np->UKnot(i)).substr(0, 8) + "x" + std::to_string(w ? np->VMultiplicity(i) : np->UMultiplicity(i));
        std::fprintf(stderr, "sheets:   %s degree %d closed %d knots%s\n", w ? "v" : "u", w ? np->VDegree() : np->UDegree(), (int)k.closed[w], l.c_str());
      }
  }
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
  k.off = BRepOffset::Surface(g, d, st);
  if (k.off.IsNull() || st == BRepOffset_Degenerated)
    return why = "a face's offset degenerate", false;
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
    double          worst = 0, at_s = 0;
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
        worst = err, at_s = s;
      Pt x;
      if (err > fit + 0.6 * std::max(pts[i].gap, pts[i + 1].gap))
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
    if (round > 6 && std::getenv("NOSHAPE_SHELL_DEBUG")) // UF3-TEMP
      std::fprintf(stderr, "sheets:   weld round %d worst %.1e at s %.6f of %.6f..%.6f\n", round, worst, at_s, w.s0, w.s1);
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
    from[k] = BRep_Tool::CurveOnSurface(e, K[k]->face, a, b);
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
  return fitted(w, K, at, 2e-8, why);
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

// A weld going round both its faces, in parts from side line to side line of either.
bool cut_weld(Weld& w, const Kept& A, const Kept& B)
{
  const Kept* K[2] = {&A, &B};
  w.cuts           = {w.s0, w.s1};
  for (int k = 0; k < 2; ++k)
  {
    const int    c   = K[k]->closed[0] ? 0 : 1;
    const double mid = 0.5 * (K[k]->own[2 * c] + K[k]->own[2 * c + 1]);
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
  w.cuts.erase(std::unique(w.cuts.begin(), w.cuts.end(), [&](double a, double b) { return b - a < 1e-6 * (w.s1 - w.s0); }), w.cuts.end());
  BRep_Builder bld;
  for (size_t i = 0; i < w.cuts.size(); ++i)
  {
    TopoDS_Vertex v;
    bld.MakeVertex(v, w.c3->Value(w.cuts[i]), 1e-7);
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
    if (round > 8 && std::getenv("NOSHAPE_SHELL_DEBUG")) // UF3-TEMP
    {
      std::string l;
      double      worst = 0;
      for (size_t i = 0; i + 1 < at.size(); ++i)
        if (const double m = 0.5 * (at[i] + at[i + 1]), e = ip.Curve()->Value(m).Distance(on(m)); e > 1e-8)
          worst = std::max(worst, e), l += l.size() < 120 ? " " + std::to_string(m) : "";
      std::fprintf(stderr, "sheets:   line round %d: %zu points, worst %.1e at%s (%.6f..%.6f)\n", round, at.size(), worst, l.c_str(), a, b);
    }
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
  const double lo = K.own[2 * c], hi = K.own[2 * c + 1], mid = 0.5 * (lo + hi), on[3] = {lo, mid, hi};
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
    if (iso.IsNull() && std::getenv("NOSHAPE_SHELL_DEBUG")) // UF3-TEMP
      for (int j = 0; j <= 8; ++j)
      {
        const gp_Pnt2d x = uv(on[i], h[0][i] + (h[1][i] - h[0][i]) * j / 8);
        const gp_Pnt   y = K.off->Value(x.X(), x.Y());
        std::fprintf(stderr, "sheets:   side line %d %.5f %.5f: %.4f %.4f %.4f\n", i, x.X(), x.Y(), y.X() * 1e3, y.Y() * 1e3, y.Z() * 1e3);
      }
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
    out.push_back({f, K.face, K.face.Orientation() == TopAbs_REVERSED ? -1 : 1});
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

struct Folds
{
  bool                any = false;
  int                 across = 0;
  std::vector<double> along;
  std::vector<Strip>  strips;
};

constexpr double REGULAR = 1e-3;
// (Where a sheet that folds ends: live's end 0.9 um of the offset's own length short of the fold, and the straight one
// leaves there; never nearer than a hundredth of the length kept, as at the fold itself the parameters are no measure.)
constexpr double ENDS  = 1e-2;
constexpr double SHORT = 0.9e-6;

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

bool folds_of(const Kept& K, Folds& F, std::string& why)
{
  int           votes[2] = {0, 0};
  constexpr int N        = 24;
  for (int i = 0; i <= N; ++i)
    for (int j = 0; j <= N; ++j)
    {
      int w;
      if (kept_length(K, K.own[0] + (K.own[1] - K.own[0]) * i / N, K.own[2] + (K.own[3] - K.own[2]) * j / N, &w) < REGULAR)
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
    constexpr int M    = 48;
    bool          was  = false;
    double        prev = c0;
    for (int j = 0; j <= M; ++j)
    {
      const double x  = c0 + (c1 - c0) * j / M;
      const bool   is = regular(w, x);
      if (is && !was)
        spans.push_back({j == 0 ? c0 : edge(x, prev), c1, j != 0, false});
      else if (!is && was)
        spans.back().hi = edge(prev, x), spans.back().f1 = true;
      was = is, prev = x;
    }
    // (A sliver by the face's side: none.)
    spans.erase(std::remove_if(spans.begin(), spans.end(), [&](const Span& q) { return q.hi - q.lo < 1e-4 * (c1 - c0); }), spans.end());
    const bool own = w >= K.own[2 * o] - 1e-12 && w <= K.own[2 * o + 1] + 1e-12;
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
      return why = "a face's offset folds over part of its way", false;
  }
  return true;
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

// A closed face whose offset folds along it, opened in the middle of its widest fold.
bool open_at_fold(Kept& K, std::string& why)
{
  Folds F;
  if (!folds_of(K, F, why))
    return false;
  if (!F.any || F.strips.empty())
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
  if (hi - lo < 1e-6 * period)
    return why = "a closed face's fold not along it", false;
  double at = 0.5 * (lo + hi);
  if (at >= K.own[2 * c + 1])
    at -= period;
  occ::handle<Geom_Surface> g;
  const bool                round = c == 0 ? K.base->IsUPeriodic() : K.base->IsVPeriodic(); // (it runs on by itself)
  if (round)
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
  K.base = g, K.off = BRepOffset::Surface(g, K.d, st);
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
};

// A sheet of lines from `on(w)` along `way(w)`, from x0 to x1 along them, w from a to b (a plane where they lie in one).
bool lines_sheet(const std::function<bool(double, gp_Pnt&, gp_Vec&)>& on, double a, double b, double x0, double x1, TopoDS_Face& out)
{
  std::vector<double> at;
  for (int i = 0; i <= 8; ++i)
    at.push_back(a + (b - a) * i / 8);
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
    GeomAPI_Interpolate i0(h[0], hs, false, 1e-15), i1(h[1], hs, false, 1e-15);
    i0.Perform(), i1.Perform();
    if (!i0.IsDone() || !i1.IsDone())
      return false;
    const occ::handle<Geom_BSplineCurve> c0 = i0.Curve(), c1 = i1.Curve();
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
    const int nu = K.closed[0] ? 2 : 1, nv = K.closed[1] ? 2 : 1;
    for (int i = 0; i < nu; ++i)
      for (int j = 0; j < nv; ++j)
      {
        const double            du = (K.box[1] - K.box[0]) / nu, dv = (K.box[3] - K.box[2]) / nv;
        BRepBuilderAPI_MakeFace mf(K.off, K.box[0] + du * i, K.box[0] + du * (i + 1), K.box[2] + dv * j, K.box[2] + dv * (j + 1), 1e-9);
        if (!mf.IsDone())
          return why = "an offset sheet failed", false;
        out.push_back({mf.Face(), K.face, outward});
      }
    return true;
  }
  if (!F.any)
    F.strips.emplace_back();
  const int                c = F.across, o = 1 - c;
  auto                     uv = [&](double along, double across) { return c == 0 ? gp_Pnt2d(across, along) : gp_Pnt2d(along, across); };
  BRepClass_FaceClassifier in;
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
      if (F.strips.size() < 2 || (x.Coord(c + 1) > q.lo[std::min(row, q.lo.size() - 1)] && x.Coord(c + 1) < q.hi[std::min(row, q.hi.size() - 1)]))
        all.push_back(k);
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
              if (r == 0)
                w.Reverse();
              p = K.off->Value(x.X(), x.Y());
              return true;
            };
      gp_Pnt tip[2];
      gp_Vec way[2];
      if (!lines_sheet(lines, F.along.front(), F.along.back(), 0, run, ext.face) || !lines(F.along.front(), tip[0], way[0]) || !lines(F.along.back(), tip[1], way[1]))
        return why = "a folded face not run on", false;
      for (int k = 0; k < 2; ++k)
        tip[k].Translate(way[k] * run);
      // (Its way out: the face's normal at the fold.)
      {
        const gp_Pnt2d x = pc->Value(0.5 * (F.along.front() + F.along.back()));
        gp_Pnt         y;
        gp_Vec         du, dv;
        K.base->D1(x.X(), x.Y(), y, du, dv);
        const gp_Vec         n = du.Crossed(dv) * outward;
        BRepAdaptor_Surface  e(ext.face, false);
        gp_Vec               eu, ev;
        double               a0, a1, b0, b1;
        BRepTools::UVBounds(ext.face, a0, a1, b0, b1);
        e.D1(0.5 * (a0 + a1), 0.5 * (b0 + b1), y, eu, ev);
        ext.outward = eu.Crossed(ev).Dot(n) > 0 ? 1 : -1;
      }
      exts.push_back({ext, all.size() - 1, {tip[0], tip[1]}});
    }
    BRepBuilderAPI_MakeFace mf(K.off, K.box[0], K.box[1], K.box[2], K.box[3], 1e-9);
    if (!mf.IsDone())
      return why = "an offset sheet failed", false;
    BOPAlgo_Splitter sp;
    sp.AddArgument(mf.Face());
    BRep_Builder                                bld;
    std::vector<std::pair<TopoDS_Edge, double>> ends;
    std::vector<TopoDS_Edge> plain(all.size());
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
        plain[(size_t)(&cut - all.data())] = e;
        if (cut.gap > 1e-7)
          ends.emplace_back(e, cut.gap);
        return true;
      };
      const double a = last_within(mid, cut.a), b = last_within(mid, cut.b);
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
      std::fprintf(stderr, "sheets:   ending a sheet on %zu\n", all.size());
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
    for (int i = 1; i < 8; ++i)
      for (int j = 1; j < 8; ++j)
      {
        double w = K.own[2 * o] + (K.own[2 * o + 1] - K.own[2 * o]) * i / 8, lo = K.own[2 * c], hi = K.own[2 * c + 1];
        if (F.any)
        {
          const size_t k = (size_t)(std::lower_bound(F.along.begin(), F.along.end(), w) - F.along.begin());
          w = F.along[std::min(k, F.along.size() - 1)], lo = q.lo[std::min(k, q.lo.size() - 1)], hi = q.hi[std::min(k, q.hi.size() - 1)];
        }
        const gp_Pnt2d x = uv(w, lo + (hi - lo) * j / 8);
        in.Perform(K.face, K.own_of(x), 1e-9);
        if (in.State() != TopAbs_IN)
          continue;
        for (int k = 1; k <= pieces.Extent(); ++k)
        {
          in.Perform(TopoDS::Face(pieces(k)), x, 1e-9);
          if (in.State() == TopAbs_IN)
            ++votes[(size_t)k];
        }
      }
    const int best = (int)(std::max_element(votes.begin(), votes.end()) - votes.begin());
    if (best == 0 || votes[(size_t)best] == 0)
      return why = "a sheet's own piece not found", false;
    if (std::getenv("NOSHAPE_SHELL_DEBUG"))
      std::fprintf(stderr, "sheets:   ended by %zu, %d pieces, votes %d of %d\n", all.size(), pieces.Extent(), votes[(size_t)best], std::accumulate(votes.begin(), votes.end(), 0));
    // (As the sheet itself is, not as the splitter turned it.)
    out.push_back({TopoDS::Face(pieces(best).Oriented(TopAbs_FORWARD)), K.face, outward});
    // (What runs on past a fold from the very edge this ends on there.)
    ShapeIMap edges;
    TopExp::MapShapes(pieces(best), TopAbs_EDGE, edges);
    for (Ext& x : exts)
    {
      const TopoDS_Edge&             e     = plain[x.cut];
      NCollection_List<TopoDS_Shape> parts = sp.Modified(e);
      if (parts.IsEmpty())
        parts.Append(e);
      // (At the sheet's own side a fold goes back on itself, a bit of that side then counted in: the long part alone.)
      TopoDS_Edge own;
      double      longest = 0, whole = 0;
      for (const TopoDS_Shape& p : parts)
        if (edges.Contains(p))
        {
          GProp_GProps g;
          BRepGProp::LinearProperties(p, g);
          whole += g.Mass();
          if (g.Mass() > longest)
            longest = g.Mass(), own = TopoDS::Edge(edges(edges.FindIndex(p)).Oriented(TopAbs_FORWARD));
        }
      if (own.IsNull() || whole - longest > 1e-2 * whole)
        return why = "a fold's edge not one: " + std::to_string(longest * 1e3) + " of " + std::to_string(whole * 1e3) + " mm, " + std::to_string(parts.Size()) + " parts", false;
      if (!sheet_from_edge(x.sheet.face, own, x.tip[0], x.tip[1]))
        return why = "no sheet from a fold's edge", false;
      out.push_back(x.sheet);
    }
  }
  return true;
}

// The least and the greatest angle (degrees) between two faces' normals along their edge.
void normals_apart(const TopoDS_Edge& e, const TopoDS_Face& A, const TopoDS_Face& B, double& lo, double& hi)
{
  lo = 400, hi = -400;
  for (int k = 1; k < 8; ++k)
  {
    gp_Vec n[2];
    gp_Pnt p;
    int    w = 0;
    for (const TopoDS_Face& f : {A, B})
    {
      double a, b;
      const occ::handle<Geom2d_Curve> c = BRep_Tool::CurveOnSurface(e, f, a, b);
      const gp_Pnt2d q = c->Value(a + (b - a) * k / 8);
      gp_Vec du, dv;
      BRep_Tool::Surface(f)->D1(q.X(), q.Y(), p, du, dv);
      n[w] = du.Crossed(dv);
      if (f.Orientation() == TopAbs_REVERSED)
        n[w].Reverse();
      ++w;
    }
    const double g = n[0].Angle(n[1]) * 180 / M_PI;
    lo = std::min(lo, g), hi = std::max(hi, g);
  }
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
  BRep_Builder bld;
  for (size_t i = 0; i < joints.size(); ++i)
    for (size_t j = i + 1; j < joints.size(); ++j)
    {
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
    BRepClass_FaceClassifier in;
    ShapeIMap                parts;
    TopExp::MapShapes(sp.Shape(), TopAbs_FACE, parts);
    double u0, u1, v0, v1;
    BRepTools::UVBounds(sheets[i].face, u0, u1, v0, v1);
    int best = 0, most = 0;
    for (int k = 1; k <= parts.Extent(); ++k)
    {
      int n = 0;
      for (int a = 0; a < 16; ++a)
        for (int b = 0; b < 16; ++b)
        {
          const gp_Pnt2d x(u0 + (u1 - u0) * (a + 0.5) / 16, v0 + (v1 - v0) * (b + 0.5) / 16);
          in.Perform(K.face, K.own_of(x), 1e-9);
          if (in.State() != TopAbs_IN)
            continue;
          in.Perform(TopoDS::Face(parts(k)), x, 1e-9);
          n += in.State() == TopAbs_IN;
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
    const occ::handle<Geom2d_Curve> c = BRep_Tool::CurveOnSurface(e, f, a, b);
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
    const occ::handle<Geom2d_Curve> c = BRep_Tool::CurveOnSurface(e, K.face, a, b);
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
  if (std::getenv("NOSHAPE_SHELL_DEBUG")) // UF3-TEMP
    std::fprintf(stderr, "sheets:   own %.4f..%.4f %.4f..%.4f to %.4f..%.4f %.4f..%.4f\n", K.own[0], K.own[1], K.own[2], K.own[3], box[0], box[1], box[2], box[3]);
  for (int side = 0; side < 4; ++side)
    if (!K.closed[side / 2])
      K.box[side] = side % 2 == 0 ? std::max(K.box[side], box[side]) : std::min(K.box[side], box[side]);
}

// UF3-TEMP: what the checker says of a shape's parts.
void faults(const TopoDS_Shape& s, const char* what)
{
  BRepCheck_Analyzer an(s);
  if (an.IsValid())
    return;
  ShapeIMap fs;
  TopExp::MapShapes(s, TopAbs_FACE, fs);
  std::map<std::string, int> n;
  for (const TopAbs_ShapeEnum k : {TopAbs_SOLID, TopAbs_SHELL, TopAbs_FACE, TopAbs_WIRE, TopAbs_EDGE, TopAbs_VERTEX})
  {
    ShapeIMap m;
    TopExp::MapShapes(s, k, m);
    for (int i = 1; i <= m.Extent(); ++i)
    {
      const auto& r = an.Result(m(i));
      if (r.IsNull())
        continue;
      auto tell = [&](const NCollection_List<BRepCheck_Status>& l, int in) {
        for (const BRepCheck_Status st : l)
          if (st != BRepCheck_NoError)
          {
            double tol = 0;
            gp_Pnt at;
            TopExp_Explorer v(m(i), TopAbs_VERTEX);
            if (v.More())
              at = BRep_Tool::Pnt(TopoDS::Vertex(v.Current()));
            if (k == TopAbs_EDGE)
              tol = BRep_Tool::Tolerance(TopoDS::Edge(m(i)));
            if (n[std::to_string(k) + "/" + std::to_string(st)]++ < 6)
              std::fprintf(stderr, "sheets:   fault %s: kind %d no %d status %d in face %d tol %.1e at %.3f %.3f %.3f\n", what, (int)k, i, (int)st, in, tol, at.X() * 1e3, at.Y() * 1e3, at.Z() * 1e3);
          }
      };
      tell(r->Status(), 0);
      if (k > TopAbs_FACE)
        for (r->InitContextIterator(); r->MoreShapeInContext(); r->NextShapeInContext())
          tell(r->StatusOnShape(), fs.FindIndex(r->ContextualShape()));
    }
  }
}

// UF3-TEMP: the solid's edges (angle, iso) and each pair of sheets' section.
void survey(const TopoDS_Shape& solid, const std::vector<Sheet>& sheets)
{
  ShapeIMap fs;
  TopExp::MapShapes(solid, TopAbs_FACE, fs);
  TopTools_IndexedDataMapOfShapeListOfShape ef;
  TopExp::MapShapesAndUniqueAncestors(solid, TopAbs_EDGE, TopAbs_FACE, ef);
  for (int i = 1; i <= ef.Extent(); ++i)
  {
    const TopoDS_Edge& e = TopoDS::Edge(ef.FindKey(i));
    if (BRep_Tool::Degenerated(e) || ef.FindFromIndex(i).Extent() < 2)
      continue;
    const TopoDS_Face A = TopoDS::Face(ef.FindFromIndex(i).First()), B = TopoDS::Face(ef.FindFromIndex(i).Last());
    double lo, hi;
    normals_apart(e, A, B, lo, hi);
    std::fprintf(stderr, "sheets:   edge %d: faces %d %d, normals %.3f..%.3f deg\n", i, fs.FindIndex(A) - 1, fs.FindIndex(B) - 1, lo, hi);
  }
  for (size_t i = 0; i < sheets.size(); ++i)
  {
    GProp_GProps g;
    BRepGProp::SurfaceProperties(sheets[i].face, g);
    std::fprintf(stderr, "sheets:   sheet %zu of face %d (%s) %.2f mm2:", i, sheets[i].source.IsNull() ? -1 : fs.FindIndex(sheets[i].source) - 1,
                 BRep_Tool::Surface(sheets[i].face)->DynamicType()->Name(), g.Mass() * 1e6);
    for (size_t j = i + 1; j < sheets.size(); ++j)
    {
      const auto        t0 = std::chrono::steady_clock::now();
      BRepAlgoAPI_Section sec(sheets[i].face, sheets[j].face);
      GProp_GProps      l;
      int               n = 0;
      double            tol = 0;
      for (TopExp_Explorer x(sec.Shape(), TopAbs_EDGE); x.More(); x.Next(), ++n)
        tol = std::max(tol, BRep_Tool::Tolerance(TopoDS::Edge(x.Current())));
      if (n > 0)
        BRepGProp::LinearProperties(sec.Shape(), l);
      if (n > 0 || sec.HasErrors())
        std::fprintf(stderr, " %zu:%d/%.2f/%.0e/%.0fms", j, n, l.Mass() * 1e3, tol, std::chrono::duration<double, std::milli>(std::chrono::steady_clock::now() - t0).count());
    }
    std::fprintf(stderr, "\n");
  }
}
} // namespace

bool shell_by_sheets(const TopoDS_Shape& solid, const std::vector<TopoDS_Shape>& removed, double t, TopoDS_Shape& result,
                     occ::handle<BRepTools_History>& history, std::vector<std::pair<TopoDS_Shape, TopoDS_Shape>>& faces, std::string& why)
{
  const bool dbg  = std::getenv("NOSHAPE_SHELL_DEBUG") != nullptr;
  auto       last = std::chrono::steady_clock::now();
  auto       lap  = [&](const char* what) {
    const auto now = std::chrono::steady_clock::now();
    if (dbg)
      std::fprintf(stderr, "sheets: %s %.0f ms\n", what, std::chrono::duration<double, std::milli>(now - last).count());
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
  const double run = 4 * t;
  for (TopExp_Explorer x(solid, TopAbs_FACE); x.More(); x.Next())
  {
    const TopoDS_Face& f = TopoDS::Face(x.Current());
    if (!rm.Contains(f))
    {
      bld.Add(kept, f);
      faces_kept.emplace_back();
      Kept& K = faces_kept.back();
      if (!kept_of(f, t, run, K, why) || ((K.closed[0] || K.closed[1]) && !open_at_fold(K, why)))
        return false;
      if (auto b = occ::down_cast<Geom_BSplineSurface>(K.base); dbg && K.opened >= 0 && !b.IsNull())
        std::fprintf(stderr, "sheets:   opened: %d u spans, %d v spans, C%d C%d\n", b->NbUKnots() - 1, b->NbVKnots() - 1, b->IsCNu(1) ? (b->IsCNu(2) ? 2 : 1) : 0, b->IsCNv(1) ? (b->IsCNv(2) ? 2 : 1) : 0);
      if (dbg)
        std::fprintf(stderr, "sheets:   face %zu %s box %.4f..%.4f %.4f..%.4f opened %d\n", faces_kept.size() - 1, K.base->DynamicType()->Name(), K.box[0], K.box[1], K.box[2], K.box[3], K.opened);
      continue;
    }
    if (BRepAdaptor_Surface(f).GetType() != GeomAbs_Plane)
      return why = "a removed face not planar", false;
    double u0, u1, v0, v1;
    BRepTools::UVBounds(f, u0, u1, v0, v1);
    BRepBuilderAPI_MakeFace mf(BRep_Tool::Surface(f), u0 - run, u1 + run, v0 - run, v1 + run, 1e-9);
    sheets.push_back({mf.Face(), TopoDS_Face(), 0});
  }
  // (Rings between two faces closed round them: their sheets end on one common edge where the faces run into each other
  // within 8 degrees anywhere.)
  std::vector<std::vector<Cut2d>>           cuts(faces_kept.size());
  std::list<Weld>                           welds;
  std::vector<std::array<const Weld*, 2>>   rims(faces_kept.size(), {nullptr, nullptr});
  std::vector<std::array<int, 2>>           rim_side(faces_kept.size(), {0, 0});
  TopTools_IndexedDataMapOfShapeListOfShape ef;
  TopExp::MapShapesAndUniqueAncestors(solid, TopAbs_EDGE, TopAbs_FACE, ef);
  // (The edges two kept faces run on smoothly over, neither's offset folding there.)
  ShapeIMap                                 smooth;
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
        if (regular && K.face.IsSame(f))
        {
          ++kept_ones;
          double                          s0, s1;
          const occ::handle<Geom2d_Curve> c = BRep_Tool::CurveOnSurface(e, K.face, s0, s1);
          for (int j = 0; j <= 16 && regular; ++j)
          {
            const gp_Pnt2d x = K.on(c->Value(s0 + (s1 - s0) * j / 16));
            regular          = kept_length(K, x.X(), x.Y()) >= REGULAR;
          }
        }
    if (regular && kept_ones == 2)
      smooth.Add(e);
  }
  for (Kept& K : faces_kept)
  {
    Folds F;
    if (!folds_of(K, F, why))
      return false;
    K.folds = F.any;
  }
  for (Kept& K : faces_kept)
    end_at_corners(K, run, [&](const TopoDS_Edge& e) {
      for (const TopoDS_Shape& f : ef.FindFromKey(e))
        for (const Kept& o : faces_kept)
          if (!f.IsSame(K.face) && o.face.IsSame(f) && !o.folds)
            return o.face;
      return TopoDS_Face();
    });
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
          const occ::handle<Geom2d_Curve> c = BRep_Tool::CurveOnSurface(e, K.face, s0, s1);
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
          c[k] = run_on(BRep_Tool::CurveOnSurface(e, faces_kept[(size_t)at[k]].face, s0, s1), s0, s1);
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
          return why = "an offsets' common line not fitted", false;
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
          cuts[(size_t)at[k]].push_back({c[k], s0 - more, s1 + more, off, one, pc[k], s0, s1, {past[k][0], past[k][1]}});
        continue;
      }
      // (By the opening: a wall from the edge, as deep as the shell's.)
      const size_t                    k = (size_t)(at[0] >= 0 ? at[0] : at[1]);
      const Kept&                     K = faces_kept[k];
      const auto                      c = run_on(BRep_Tool::CurveOnSurface(e, K.face, s0, s1), s0, s1);
      cuts[k].push_back({c, s0 - more, s1 + more});
      const occ::handle<Geom_Curve> c3 = BRep_Tool::Curve(e, s0, s1);
      Sheet                         wall{TopoDS_Face(), K.face, 0, true};
      const double                  sa = s0, sb = s1;
      if (!lines_sheet(
            [&, sa, sb](double s, gp_Pnt& p, gp_Vec& w) {
              const double                    x = std::clamp(s, sa, sb);
              const gp_Pnt2d                  q = c(x);
              gp_Vec                          d1, du, dv;
              gp_Pnt                          y;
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
            },
            s0 - more, s1 + more, -run, t, wall.face))
        return why = "a wall from a smooth edge failed", false;
      // (Its way out: off the removed face.)
      {
        const TopoDS_Face R = TopoDS::Face(at[0] >= 0 ? ef.FindFromIndex(i).Last() : ef.FindFromIndex(i).First());
        gp_Pnt            y;
        gp_Vec            du, dv, eu, ev, d1;
        c3->D1(0.5 * (s0 + s1), y, d1);
        BRepAdaptor_Surface rs(R);
        gp_Dir              n = rs.Plane().Axis().Direction();
        if (!rs.Plane().Direct())
          n.Reverse();
        if (R.Orientation() == TopAbs_REVERSED)
          n.Reverse();
        TopoDS_Edge er;
        for (TopExp_Explorer x(R, TopAbs_EDGE); x.More(); x.Next())
          if (x.Current().IsSame(e))
            er = TopoDS::Edge(x.Current());
        const gp_Vec into = gp_Vec(n).Crossed(d1) * (er.Orientation() == TopAbs_REVERSED ? -1 : 1);
        BRepAdaptor_Surface es(wall.face, false);
        double              a0, a1, b0, b1;
        BRepTools::UVBounds(wall.face, a0, a1, b0, b1);
        es.D1(0.5 * (a0 + a1), 0.5 * (b0 + b1), y, eu, ev);
        wall.outward = eu.Crossed(ev).Dot(into) > 0 ? -1 : 1;
      }
      sheets.push_back(wall);
      continue;
    }
    if (at[0] < 0 || at[1] < 0 || !smooth_somewhere(e, faces_kept[(size_t)at[0]].face, faces_kept[(size_t)at[1]].face, 8))
      continue;
    const Kept &A = faces_kept[(size_t)at[0]], &B = faces_kept[(size_t)at[1]];
    if (A.opened >= 0 || B.opened >= 0)
    {
      // Where either folds, each stretch between folds ends on its own.
      double                    s0, s1;
      occ::handle<Geom2d_Curve> pc[2] = {BRep_Tool::CurveOnSurface(e, A.face, s0, s1), BRep_Tool::CurveOnSurface(e, B.face, s0, s1)};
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
      if (first == N)
        return why = "a closed face folds off its smooth end", false;
      auto edge_of = [&](double in, double out) {
        for (int k = 0; k < 60; ++k)
          (regular(0.5 * (in + out)) ? in : out) = 0.5 * (in + out);
        return in;
      };
      for (int j = first + 1, from = -1; j <= first + N; ++j)
      {
        const bool is = j < first + N && regular(s0 + whole * j / N);
        if (is && from < 0)
          from = j;
        if (is || from < 0)
          continue;
        if (dbg)
          std::fprintf(stderr, "sheets:   ring from %d to %d of %d\n", from, j - 1, N);
        const double part[2] = {edge_of(s0 + whole * from / N, s0 + whole * (from - 1) / N), edge_of(s0 + whole * (j - 1) / N, s0 + whole * j / N)};
        from                 = -1;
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
          return false;
        if (dbg)
          std::fprintf(stderr, "sheets:   ring part solved, %.4f short\n", less);
        if (dbg)
          std::fprintf(stderr, "sheets:   ring part's gap %.2e\n", w.gap);
        const double more = 0.02 * (part[1] - part[0]) + less, off = 1.5 * w.gap + 2e-7;
        TopoDS_Edge  one;
        bld.MakeEdge(one, w.c3, off);
        bld.Range(one, w.s0, w.s1);
        for (int j = 0; j < 2; ++j)
        {
          TopoDS_Vertex v;
          bld.MakeVertex(v, w.c3->Value(j == 0 ? w.s0 : w.s1), off);
          bld.Add(one, v.Oriented(j == 0 ? TopAbs_FORWARD : TopAbs_REVERSED));
        }
        for (int k = 0; k < 2; ++k)
          cuts[(size_t)at[k]].push_back({run_on(w.pc[k], w.s0, w.s1), w.s0 - more, w.s1 + more, off, one, w.pc[k], w.s0, w.s1, {true, true}});
      }
      continue;
    }
    if (A.closed[0] == A.closed[1] || B.closed[0] == B.closed[1])
      continue;
    if (dbg) // UF3-TEMP
    {
      std::fprintf(stderr, "sheets:   ring of %s and %s, closed %d%d %d%d, own %.4f..%.4f %.4f..%.4f and %.4f..%.4f %.4f..%.4f:", A.base->DynamicType()->Name(), B.base->DynamicType()->Name(), (int)A.closed[0],
                   (int)A.closed[1], (int)B.closed[0], (int)B.closed[1], A.own[0], A.own[1], A.own[2], A.own[3], B.own[0], B.own[1], B.own[2], B.own[3]);
      double s0, s1;
      BRep_Tool::Range(e, s0, s1);
      for (int j = 0; j < 24; ++j)
      {
        gp_Vec n[2];
        double kept[2];
        gp_Pnt p;
        for (int k = 0; k < 2; ++k)
        {
          const Kept&    K = k == 0 ? A : B;
          double         a, b;
          const gp_Pnt2d x = K.on(BRep_Tool::CurveOnSurface(e, K.face, a, b)->Value(s0 + (s1 - s0) * j / 24));
          gp_Vec         du, dv;
          K.base->D1(x.X(), x.Y(), p, du, dv);
          n[k]    = du.Crossed(dv) * (K.face.Orientation() == TopAbs_REVERSED ? -1 : 1);
          kept[k] = kept_length(K, x.X(), x.Y());
        }
        std::fprintf(stderr, " z%.2f/%.2f/%.3f/%.3f", p.Z() * 1e3, n[0].Angle(n[1]) * 180 / M_PI, kept[0], kept[1]);
      }
      std::fprintf(stderr, "\n");
    }
    welds.emplace_back();
    Weld& w = welds.back();
    if (!weld_of(e, A, B, w, why))
      return false;
    if (!cut_weld(w, A, B))
      return why = "a smooth ring not round its faces", false;
    for (int k = 0; k < 2; ++k)
    {
      const Kept&  K = k == 0 ? A : B;
      const int    o = K.closed[0] ? 1 : 0;
      const double v = w.pc[k]->Value(0.5 * (w.s0 + w.s1)).Coord(o + 1);
      const int    r = v < 0.5 * (K.own[2 * o] + K.own[2 * o + 1]) ? 0 : 1;
      rims[(size_t)at[k]][(size_t)r]     = &w;
      rim_side[(size_t)at[k]][(size_t)r] = k;
    }
  }
  for (size_t k = 0; k < faces_kept.size(); ++k)
    if (rims[k][0] != nullptr || rims[k][1] != nullptr ? !halves_of(faces_kept[k], rims[k].data(), rim_side[k].data(), sheets, why) : !sheets_of(faces_kept[k], cuts[k], run, sheets, why))
      return false;
  meet_at_corners(sheets, 0.03 * t);
  if (!end_at_mitres(sheets, faces_kept, why))
    return false;
  if (dbg)
    for (size_t k = 0; k < sheets.size(); ++k)
    {
      faults(sheets[k].face, ("sheet " + std::to_string(k)).c_str());
      double tol = 0;
      for (TopExp_Explorer x(sheets[k].face, TopAbs_EDGE); x.More(); x.Next())
      {
        const TopoDS_Edge& e = TopoDS::Edge(x.Current());
        const double       q = BRep_Tool::Tolerance(e);
        tol                  = std::max(tol, q);
        if (q < 1e-5)
          continue;
        BRepAdaptor_Curve               a(e);
        double                          s0, s1;
        const occ::handle<Geom2d_Curve> pc = BRep_Tool::CurveOnSurface(e, sheets[k].face, s0, s1);
        const occ::handle<Geom_Surface> su = BRep_Tool::Surface(sheets[k].face);
        std::fprintf(stderr, "sheets:   sheet %zu edge tolerance %.1e same %d range %.5f..%.5f:", k, q, (int)BRep_Tool::SameParameter(e), s0, s1);
        for (int i = 0; i <= 4; ++i)
        {
          const double   t0 = s0 + (s1 - s0) * i / 4;
          const gp_Pnt2d uv = pc->Value(t0);
          const gp_Pnt   y  = a.Value(t0);
          std::fprintf(stderr, " (%.4f %.4f) %.3f %.3f %.3f off %.1e", uv.X(), uv.Y(), y.X() * 1e3, y.Y() * 1e3, y.Z() * 1e3, y.Distance(su->Value(uv.X(), uv.Y())));
        }
        std::fprintf(stderr, "\n");
      }
      if (tol > 1e-6)
        std::fprintf(stderr, "sheets:   sheet %zu tolerance %.1e\n", k, tol);
    }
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
  lap("made");
  if (dbg && std::getenv("NOSHAPE_SHEETS_PAIRS")) // UF3-TEMP
    survey(solid, sheets);
  NCollection_List<TopoDS_Shape> args;
  for (const Sheet& s : sheets)
    args.Append(s.face);
  // UF3-TEMP: the edges at NOSHAPE_SHEETS_Z mm, before and after.
  auto at_z = [&](const char* when, const TopoDS_Shape& f, int k) {
    const char* z = std::getenv("NOSHAPE_SHEETS_Z");
    if (z == nullptr)
      return;
    for (TopExp_Explorer x(f, TopAbs_EDGE); x.More(); x.Next())
    {
      const TopoDS_Edge& e = TopoDS::Edge(x.Current());
      BRepAdaptor_Curve  c(e);
      const double       s0 = c.FirstParameter(), s1 = c.LastParameter();
      const gp_Pnt       m = c.Value(0.5 * (s0 + s1)), a = c.Value(s0), b = c.Value(s1);
      if (*z == 's' ? k != std::atoi(z + 1) : std::abs(m.Z() * 1e3 - std::atof(z)) > 0.02)
        continue;
      const TopoDS_Vertex va = TopExp::FirstVertex(e), vb = TopExp::LastVertex(e);
      std::fprintf(stderr, "sheets:   at z %s: sheet %d edge %p %.5f..%.5f tol %.1e, %p %.1e (%.4f %.4f %.4f) to %p %.1e (%.4f %.4f %.4f) mid (%.5f %.5f %.5f)\n", when, k, (void*)e.TShape().get(), s0, s1, BRep_Tool::Tolerance(e),
                   (void*)va.TShape().get(), BRep_Tool::Tolerance(va), a.X() * 1e3, a.Y() * 1e3, a.Z() * 1e3, (void*)vb.TShape().get(), BRep_Tool::Tolerance(vb), b.X() * 1e3, b.Y() * 1e3, b.Z() * 1e3, m.X() * 1e3, m.Y() * 1e3, m.Z() * 1e3);
    }
  };
  if (dbg)
    for (size_t k = 0; k < sheets.size(); ++k)
      at_z("in", sheets[k].face, (int)k);
  // The sheets cut by one another: each one's pieces make up all of it, or a cavity's side would be open (the fuse drops
  // a piece it can't close, by a mitre a hair off a corner): again a little looser.
  auto area = [](const TopoDS_Shape& f) {
    GProp_GProps g;
    BRepGProp::SurfaceProperties(f, g);
    return g.Mass();
  };
  std::vector<double> whole;
  for (const Sheet& s : sheets)
    whole.push_back(area(s.face));
  std::unique_ptr<BOPAlgo_Builder> gf;
  int                              lost = -1;
  for (const double looser : {0.0, 1e-6, 3e-6, 1e-5})
  {
    gf = std::make_unique<BOPAlgo_Builder>();
    gf->SetArguments(args);
    gf->SetFuzzyValue(looser);
    gf->SetRunParallel(true);
    gf->Perform();
    if (gf->HasErrors())
      continue;
    lost = -1;
    for (size_t k = 0; k < sheets.size() && lost < 0; ++k)
    {
      const NCollection_List<TopoDS_Shape>& m   = gf->Modified(sheets[k].face);
      double                                sum = m.IsEmpty() ? whole[k] : 0;
      for (const TopoDS_Shape& x : m)
        sum += area(x);
      if (dbg && std::abs(sum - whole[k]) > 1e-3 * whole[k])
        std::fprintf(stderr, "sheets:   sheet %zu in %d parts: %.3f of %.3f mm2 (looser by %.0e)\n", k, m.Extent(), sum * 1e6, whole[k] * 1e6, looser);
      if (sum < whole[k] * (1 - 1e-2))
        lost = (int)k;
    }
    if (lost < 0)
      break;
  }
  if (gf->HasErrors() || lost >= 0)
    return why = "a sheet lost where the others cut it", false;
  NCollection_List<TopoDS_Shape> pieces;
  for (TopExp_Explorer x(gf->Shape(), TopAbs_FACE); x.More(); x.Next())
    pieces.Append(x.Current());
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
  std::vector<TopoDS_Shape>   cavity;
  BRepClass3d_SolidClassifier in(solid);
  int                         cells = 0, mixed = 0;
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
    const NCollection_List<TopoDS_Shape>& m = gf->Modified(sheets[k].face);
    if (m.IsEmpty())
      sheet_of[split.Add(sheets[k].face)] = (int)k;
    for (const TopoDS_Shape& x : m)
      sheet_of[split.Add(x)] = (int)k;
  }
  if (dbg) // UF3-TEMP: loose edges where the cavity's boundary runs
  {
    for (size_t k = 0; k < sheets.size(); ++k)
      std::fprintf(stderr, "sheets:   sheet %zu in %d parts (deleted %d)\n", k, gf->Modified(sheets[k].face).Extent(), (int)gf->IsDeleted(sheets[k].face));
    for (int i = 1; i <= split.Extent(); ++i)
      at_z("out", split(i), sheet_of[i]);
    TopTools_IndexedDataMapOfShapeListOfShape of;
    for (int i = 1; i <= split.Extent(); ++i)
      TopExp::MapShapesAndUniqueAncestors(split(i), TopAbs_EDGE, TopAbs_FACE, of), at_z("fused", split(i), sheet_of[i]);
    {
      // Faces hanging from a loose edge, then those hanging from them.
      std::vector<char> off((size_t)split.Extent() + 1, 0);
      auto left = [&](int i) { int n = 0; for (const TopoDS_Shape& f : of.FindFromIndex(i)) n += !off[(size_t)split.FindIndex(f)]; return n; };
      for (int round = 1; round < 40; ++round)
      {
        std::vector<std::pair<int, int>> now;
        for (int i = 1; i <= of.Extent(); ++i)
          if (!BRep_Tool::Degenerated(TopoDS::Edge(of.FindKey(i))) && !BRep_Tool::IsClosed(TopoDS::Edge(of.FindKey(i)), TopoDS::Face(of.FindFromIndex(i).First())) && left(i) == 1)
            for (const TopoDS_Shape& f : of.FindFromIndex(i))
              if (!off[(size_t)split.FindIndex(f)])
                now.emplace_back(split.FindIndex(f), i);
        if (now.empty())
          break;
        for (const auto& [f, i] : now)
        {
          if (off[(size_t)f])
            continue;
          off[(size_t)f] = 1;
          gp_Pnt p;
          gp_Dir n;
          if (!point_in(TopoDS::Face(split(f)), p, n))
            continue;
          BRepAdaptor_Curve a(TopoDS::Edge(of.FindKey(i)));
          const gp_Pnt      q = a.Value(0.5 * (a.FirstParameter() + a.LastParameter()));
          in.Perform(p, 1e-7);
          BRepExtrema_DistShapeShape dd(BRepBuilderAPI_MakeVertex(p).Vertex(), kept);
          if (in.State() != TopAbs_OUT && dd.Value() > 0.99 * t)
            std::fprintf(stderr, "sheets:   hanging %d: sheet %d at %.3f %.3f %.3f, by an edge of %d, %.3f mm long at %.4f %.4f %.4f\n", round, sheet_of[f], p.X() * 1e3, p.Y() * 1e3, p.Z() * 1e3, of.FindFromIndex(i).Extent(),
                         GCPnts_AbscissaPoint::Length(a) * 1e3, q.X() * 1e3, q.Y() * 1e3, q.Z() * 1e3);
        }
      }
    }
    for (int i = 1; i <= of.Extent(); ++i)
    {
      const TopoDS_Edge& e = TopoDS::Edge(of.FindKey(i));
      if (of.FindFromIndex(i).Extent() != 1 || BRep_Tool::Degenerated(e))
        continue;
      BRepAdaptor_Curve a(e);
      for (int j = 1; j < 6; j += 2)
      {
        const gp_Pnt q = a.Value(a.FirstParameter() + (a.LastParameter() - a.FirstParameter()) * j / 6);
        in.Perform(q, 1e-7);
        if (in.State() == TopAbs_OUT)
          continue;
        BRepExtrema_DistShapeShape dd(BRepBuilderAPI_MakeVertex(q).Vertex(), kept);
        if (dd.Value() < t - 1e-2 * t)
          continue;
        const auto sh = sheet_of.find(split.FindIndex(of.FindFromIndex(i).First()));
        std::fprintf(stderr, "sheets:   loose edge of sheet %d, %.3f mm long, tolerance %.1e, %.4f mm off at %.3f %.3f %.3f\n", sh == sheet_of.end() ? -1 : sh->second,
                     GCPnts_AbscissaPoint::Length(a) * 1e3, BRep_Tool::Tolerance(e), dd.Value() * 1e3, q.X() * 1e3, q.Y() * 1e3, q.Z() * 1e3);
        break;
      }
    }
  }
  std::vector<Bnd_Box> boxes;
  for (const Kept& K : faces_kept)
  {
    boxes.emplace_back();
    BRepBndLib::Add(K.face, boxes.back());
    boxes.back().Enlarge(t);
  }
  for (TopExp_Explorer c(mv.Shape(), TopAbs_SOLID); c.More(); c.Next(), ++cells)
  {
    int beyond = 0, within = 0, out = 0, behind = 0;
    for (TopExp_Explorer x(c.Current(), TopAbs_FACE); x.More() && (dbg || within + out + behind == 0); x.Next())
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
      bool               near_one = false, passed = false, side = false;
      const auto         sh = sheet_of.find(split.FindIndex(x.Current()));
      for (size_t k = 0; k < faces_kept.size() && !near_one; ++k)
      {
        const bool own = sh != sheet_of.end() && faces_kept[k].face.IsSame(sheets[(size_t)sh->second].source);
        if (boxes[k].IsOut(q) && !own)
          continue;
        BRepExtrema_DistShapeShape dd(v, faces_kept[k].face);
        if (!dd.IsDone() || dd.NbSolution() < 1)
          return why = "a point's distance failed", false;
        const TopoDS_Shape on = dd.SupportOnShape2(1);
        near_one              = dd.Value() < t - 1e-2 * eps && !open_parts.Contains(on);
        passed                = passed || (own && inward.Contains(on));
        side                  = side || (own && ended.Contains(on) && !on.IsSame(faces_kept[k].face));
      }
      // (The way a sheet faces tells only where no other face's sheet goes on from it: by the opening or a fold.)
      if (sh != sheet_of.end() && sheets[(size_t)sh->second].outward != 0 && !passed && (side || sheets[(size_t)sh->second].beyond))
      {
        const gp_Dir own = x.Current().Orientation() == TopAbs_REVERSED ? n.Reversed() : n;
        if (own.XYZ().Dot(n.XYZ()) * sheets[(size_t)sh->second].outward < 0)
          ++behind;
      }
      near_one ? ++within : ++beyond;
      if (dbg && (near_one || behind > 0) && sh != sheet_of.end())
        std::fprintf(stderr, "sheets:     cell %d face of sheet %d %s at %.3f %.3f %.3f\n", cells, sh->second, near_one ? "near" : "behind", q.X() * 1e3, q.Y() * 1e3, q.Z() * 1e3);
    }
    if (dbg)
      std::fprintf(stderr, "sheets:   cell %d: %.4f mm3 beyond %d within %d out %d behind %d\n", cells, volume_of(c.Current()) * 1e9, beyond, within, out, behind);
    if (beyond > 0 && within + out + behind == 0)
      cavity.push_back(c.Current());
    else if (beyond > 0 && within + out > 0)
      ++mixed;
  }
  lap("told");
  if (dbg)
  {
    std::fprintf(stderr, "sheets: %zu sheets, %d cells, %zu in the cavity (", sheets.size(), cells, cavity.size());
    for (const TopoDS_Shape& c : cavity)
      std::fprintf(stderr, " %.4f", volume_of(c) * 1e9);
    std::fprintf(stderr, " mm3), %d with both\n", mixed);
  }
  if (cavity.empty())
    return why = "no cavity", false;
  // The cavity's own faces: those of one cell only.
  std::map<int, int> uses;
  ShapeIMap          all;
  for (const TopoDS_Shape& c : cavity)
    for (TopExp_Explorer x(c, TopAbs_FACE); x.More(); x.Next())
      ++uses[all.Add(x.Current())];
  TopoDS_Shell sh;
  bld.MakeShell(sh);
  for (const TopoDS_Shape& c : cavity)
    for (TopExp_Explorer x(c, TopAbs_FACE); x.More(); x.Next())
      if (uses[all.FindIndex(x.Current())] == 1)
        bld.Add(sh, x.Current());
  sh.Closed(true);
  std::vector<std::pair<TopoDS_Shape, TopoDS_Shape>> as_one_face;
  const TopoDS_Shell                                 tidy = joined_on_sheets(sh, [&](const TopoDS_Shape& f) {
    const auto k = sheet_of.find(split.FindIndex(f));
    return k == sheet_of.end() ? -1 : k->second;
  }, as_one_face);
  TopoDS_Solid hollow, tidied;
  bld.MakeSolid(hollow), bld.MakeSolid(tidied);
  bld.Add(hollow, sh), bld.Add(tidied, tidy);
  ShapeUpgrade_UnifySameDomain un(tidied, true, true, false);
  un.Build();
  // (Its faces one for each surface again, where the wall is valid with them so.)
  std::unique_ptr<BRepAlgoAPI_Cut> cut;
  bool                             joined = false;
  result.Nullify();
  for (const bool as_one : {true, false})
  {
    const TopoDS_Shape one = as_one ? un.Shape() : TopoDS_Shape(hollow);
    if (one.IsNull())
      continue;
    auto       c    = std::make_unique<BRepAlgoAPI_Cut>(solid, one);
    const bool good = !c->HasErrors() && BRepCheck_Analyzer(c->Shape()).IsValid();
    if (dbg)
    {
      ShapeIMap m;
      TopExp::MapShapes(one, TopAbs_FACE, m);
      std::fprintf(stderr, "sheets: cavity %s %.4f mm3 valid %d, %d faces; cut %d\n", as_one ? "joined" : "plain", volume_of(one) * 1e9, (int)BRepCheck_Analyzer(one).IsValid(), m.Extent(), (int)good);
      faults(one, as_one ? "joined" : "plain");
      if (!c->HasErrors())
        faults(c->Shape(), "wall");
    }
    if (!good)
      continue;
    cut = std::move(c), joined = as_one, result = cut->Shape();
    break;
  }
  if (result.IsNull())
    return why = "the cavity's cut failed", false;
  lap("cavity");
  history = new BRepTools_History;
  history->Merge(cut->History());
  // (Each inner face from the kept face whose sheet it is.)
  {
    ShapeIMap walls, taken;
    TopExp::MapShapes(result, TopAbs_FACE, walls);
    for (TopExp_Explorer x(sh, TopAbs_FACE); x.More(); x.Next())
    {
      const auto k = sheet_of.find(split.FindIndex(x.Current()));
      if (k == sheet_of.end() || sheets[(size_t)k->second].source.IsNull())
        continue;
      NCollection_List<TopoDS_Shape> now, end;
      if (joined)
      {
        TopoDS_Shape was = x.Current();
        for (const auto& [f, one] : as_one_face)
          if (f.IsSame(was))
            was = one;
        now = un.History()->Modified(was);
        if (now.IsEmpty())
          now.Append(was);
      }
      if (now.IsEmpty())
        now.Append(x.Current());
      for (const TopoDS_Shape& f : now)
      {
        const NCollection_List<TopoDS_Shape>& m = cut->Modified(f);
        if (m.IsEmpty())
          end.Append(f);
        for (const TopoDS_Shape& g : m)
          end.Append(g);
      }
      for (const TopoDS_Shape& f : end)
        if (walls.Contains(f) && !taken.Contains(f))
          taken.Add(f), history->AddGenerated(sheets[(size_t)k->second].source, f), faces.push_back({f, sheets[(size_t)k->second].source});
    }
  }
  lap("cut");
  if (dbg && joined) // UF3-TEMP
  {
    std::map<int, ShapeIMap> now;
    for (TopExp_Explorer x(sh, TopAbs_FACE); x.More(); x.Next())
    {
      const auto k = sheet_of.find(split.FindIndex(x.Current()));
      const NCollection_List<TopoDS_Shape>& m = un.History()->Modified(x.Current());
      if (m.IsEmpty())
        now[k == sheet_of.end() ? -1 : k->second].Add(x.Current());
      for (const TopoDS_Shape& f : m)
        now[k == sheet_of.end() ? -1 : k->second].Add(f);
    }
    std::string l;
    for (const auto& [k, m] : now)
      l += " " + std::to_string(k) + ":" + std::to_string(m.Extent());
    ShapeIMap in_wall;
    TopExp::MapShapes(result, TopAbs_FACE, in_wall);
    for (const auto& [k, m] : now)
    {
      double  area = 0;
      int     count = 0;
      Bnd_Box bx;
      for (int i = 1; i <= m.Extent(); ++i)
      {
        if (!in_wall.Contains(m(i)))
          continue;
        GProp_GProps g;
        BRepGProp::SurfaceProperties(m(i), g, 1e-7);
        area += g.Mass(), BRepBndLib::Add(m(i), bx), ++count;
      }
      if (k < 0 || bx.IsVoid())
        continue;
      double b[6];
      bx.Get(b[0], b[1], b[2], b[3], b[4], b[5]);
      std::fprintf(stderr, "sheets: area %d (%d faces) %.3f box %.2f %.2f %.2f %.2f %.2f %.2f\n", k, count, area * 1e6, b[0] * 1e3, b[1] * 1e3, b[2] * 1e3, b[3] * 1e3, b[4] * 1e3, b[5] * 1e3);
    }
    std::fprintf(stderr, "sheets: inner faces by sheet%s\n", l.c_str());
    for (const auto& [k, m] : now) // UF3-TEMP
      for (int i = 1; i <= m.Extent(); ++i)
      {
        if (!in_wall.Contains(m(i)))
          continue;
        GProp_GProps g;
        BRepGProp::SurfaceProperties(m(i), g, 1e-7);
        gp_Pnt p;
        gp_Dir n;
        if (g.Mass() * 1e6 > 12 || !point_in(TopoDS::Face(m(i)), p, n))
          continue;
        std::string by;
        TopTools_IndexedDataMapOfShapeListOfShape of;
        TopExp::MapShapesAndUniqueAncestors(result, TopAbs_EDGE, TopAbs_FACE, of);
        for (TopExp_Explorer x(m(i), TopAbs_EDGE); x.More(); x.Next())
          if (const int q = of.FindIndex(x.Current()); q > 0)
            for (const TopoDS_Shape& f : of.FindFromIndex(q))
              if (!f.IsSame(m(i)))
                for (const auto& [k2, m2] : now)
                  if (m2.Contains(f))
                    by += " " + std::to_string(k2);
        std::fprintf(stderr, "sheets: small face of sheet %d: %.4f mm2 at %.3f %.3f %.3f by sheets%s\n", k, g.Mass() * 1e6, p.X() * 1e3, p.Y() * 1e3, p.Z() * 1e3, by.c_str());
      }
  }
  ends_with_its_faces(result, faces);
  if (dbg)
  {
    std::fprintf(stderr, "sheets: wall %.4f mm3 valid %d\n", volume_of(result) * 1e9, (int)BRepCheck_Analyzer(result).IsValid());
    closed_volume(solid, "before"), closed_volume(hollow, "hollow"), closed_volume(result, "wall");
    std::fprintf(stderr, "sheets: solid before %.4f\n", volume_of(solid) * 1e9); // UF3-TEMP
    ShapeIMap rim;
    TopExp::MapShapes(result, TopAbs_EDGE, rim);
    for (int i = 1; i <= rim.Extent(); ++i)
      if (!BRep_Tool::Degenerated(TopoDS::Edge(rim(i))))
      {
        BRepAdaptor_Curve c(TopoDS::Edge(rim(i)));
        const gp_Pnt      a = c.Value(c.FirstParameter()), b = c.Value(c.LastParameter()), m = c.Value(0.5 * (c.FirstParameter() + c.LastParameter()));
        if (std::abs(a.Z() - 0.018) < 1e-6 && std::abs(b.Z() - 0.018) < 1e-6 && std::abs(m.Z() - 0.018) < 1e-6)
          std::fprintf(stderr, "sheets: rim edge %.3f %.3f mid %.3f %.3f to %.3f %.3f\n", a.X() * 1e3, a.Y() * 1e3, m.X() * 1e3, m.Y() * 1e3, b.X() * 1e3, b.Y() * 1e3);
      }
    // UF3-TEMP: the wall's thickness, measured at points of its inner faces.
    double least = 1e9, most = 0;
    int    n = 0, thin = 0, run_on = 0;
    for (const auto& [f, source] : faces)
    {
      double u0, u1, v0, v1;
      BRepTools::UVBounds(TopoDS::Face(f), u0, u1, v0, v1);
      BRepAdaptor_Surface      a(TopoDS::Face(f));
      BRepTopAdaptor_FClass2d  in2(TopoDS::Face(f), 1e-9);
      for (int i = 0; i < 6; ++i)
        for (int j = 0; j < 6; ++j)
        {
          const gp_Pnt2d q(u0 + (u1 - u0) * (i + 0.5) / 6, v0 + (v1 - v0) * (j + 0.5) / 6);
          if (in2.Perform(q) != TopAbs_IN)
            continue;
          const gp_Pnt               x = a.Value(q.X(), q.Y());
          BRepExtrema_DistShapeShape dd(BRepBuilderAPI_MakeVertex(x).Vertex(), kept);
          const double               d = dd.Value();
          ++n, least = std::min(least, d), most = std::max(most, d);
          if (d > t * 1.0005)
            ++run_on;
          if (d < t * 0.9995 && thin++ < 6)
            std::fprintf(stderr, "sheets:   thin %.4f mm at %.3f %.3f %.3f\n", d * 1e3, x.X() * 1e3, x.Y() * 1e3, x.Z() * 1e3);
        }
    }
    std::fprintf(stderr, "sheets: wall measured at %d points: %.4f to %.4f mm, %d thin, %d thicker\n", n, least * 1e3, most * 1e3, thin, run_on);
  }
  return true;
}
} // namespace noshape
