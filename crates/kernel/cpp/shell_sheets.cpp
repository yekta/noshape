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
#include <numeric>
#include <vector>

#include <BOPAlgo_MakerVolume.hxx>
#include <BOPAlgo_Splitter.hxx>
#include <BRepBuilderAPI_MakePolygon.hxx>
#include <Bnd_Box.hxx>
#include <GCPnts_AbscissaPoint.hxx>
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
#include <BRepTools.hxx>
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
namespace
{
using ShapeIMap = NCollection_IndexedMap<TopoDS_Shape, TopTools_ShapeMapHasher>;

struct Sheet
{
  TopoDS_Face face;
  TopoDS_Face source;      // (null: a removed plane)
  int         outward = 0; // the way its own normal points out of the part (0: either)
};

double volume_of(const TopoDS_Shape& s)
{
  GProp_GProps g;
  BRepGProp::VolumeProperties(s, g);
  return g.Mass();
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
};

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
    // (Each open side by its end span's polynomial, else along its tangents, else not.)
    for (int side = 0; side < 4; ++side)
    {
      if (k.closed[side / 2])
        continue;
      occ::handle<Geom_BSplineSurface> from = occ::down_cast<Geom_BSplineSurface>(np->Copy());
      if (side > 1)
        from->ExchangeUV();
      occ::handle<Geom_BSplineSurface> ext = quad::continued_u(from, run, side % 2 == 1);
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
  double                    s0 = 0, s1 = 0;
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

bool weld_of(const TopoDS_Edge& e, const Kept& A, const Kept& B, Weld& w, std::string& why)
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
  struct Pt
  {
    double   s;
    gp_Pnt   p;
    gp_Pnt2d uv[2];
  };
  auto at = [&](double s, Pt& x) {
    gp_Pnt C;
    gp_Vec T;
    c->D1(s, C, T);
    if (T.Magnitude() < 1e-300)
      return false;
    T.Normalize();
    x.s = s;
    for (int k = 0; k < 2; ++k)
      x.uv[k] = from[k]->Value(s);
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
      for (int k = 0; k < 2; ++k)
        x.uv[k].SetCoord(x.uv[k].X() + y[2 * k] / col[2 * k].Magnitude(), x.uv[k].Y() + y[2 * k + 1] / col[2 * k + 1].Magnitude());
    }
    return false;
  };
  std::vector<Pt> pts;
  for (int i = 0; i <= 32; ++i)
  {
    Pt x;
    if (!at(w.s0 + (w.s1 - w.s0) * i / 32, x))
      return why = "a smooth edge's offset not found", false;
    pts.push_back(x);
  }
  for (int round = 0; round < 6; ++round)
  {
    const int                          n  = (int)pts.size();
    occ::handle<TColgp_HArray1OfPnt>   h3 = new TColgp_HArray1OfPnt(1, n);
    occ::handle<TColStd_HArray1OfReal> hs = new TColStd_HArray1OfReal(1, n);
    for (int i = 0; i < n; ++i)
      h3->SetValue(i + 1, pts[(size_t)i].p), hs->SetValue(i + 1, pts[(size_t)i].s);
    GeomAPI_Interpolate i3(h3, hs, false, 1e-15);
    i3.Perform();
    if (!i3.IsDone())
      return why = "a smooth edge's offset not fitted", false;
    w.c3 = i3.Curve();
    for (int k = 0; k < 2; ++k)
    {
      occ::handle<TColgp_HArray1OfPnt2d> h2 = new TColgp_HArray1OfPnt2d(1, n);
      for (int i = 0; i < n; ++i)
        h2->SetValue(i + 1, pts[(size_t)i].uv[k]);
      Geom2dAPI_Interpolate i2(h2, hs, false, 1e-15);
      i2.Perform();
      if (!i2.IsDone())
        return why = "a smooth edge's offset not fitted", false;
      w.pc[k] = i2.Curve();
    }
    std::vector<Pt> next = {pts.front()};
    for (size_t i = 0; i + 1 < pts.size(); ++i)
    {
      const double s   = 0.5 * (pts[i].s + pts[i + 1].s);
      double       err = 0;
      for (int k = 0; k < 2; ++k)
      {
        const gp_Pnt2d q = w.pc[k]->Value(s);
        err              = std::max(err, K[k]->off->Value(q.X(), q.Y()).Distance(w.c3->Value(s)));
      }
      Pt x;
      if (err > 2e-8)
      {
        if (!at(s, x))
          return why = "a smooth edge's offset not found", false;
        next.push_back(x);
      }
      next.push_back(pts[i + 1]);
    }
    if (next.size() == pts.size())
      return true;
    pts = std::move(next);
  }
  return why = "a smooth edge's offset not fitted", false;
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
      if (ip.Curve()->Value(m).Distance(on(m)) > 5e-8)
        next.push_back(m);
      next.push_back(at[i + 1]);
    }
    if (next.size() == at.size())
      return ip.Curve();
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
  auto         regular = [&](double w, double x) { return (c == 0 ? kept_length(K, x, w) : kept_length(K, w, x)) >= REGULAR; };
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

// A curve in a sheet's parameters to end it on, from a to b.
struct Cut2d
{
  std::function<gp_Pnt2d(double)> at;
  double                          a, b;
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
bool sheets_of(const Kept& K, const std::vector<Cut2d>& cuts, double run, std::vector<Sheet>& out, std::string& why)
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
    std::vector<Cut2d> all = cuts;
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
      const occ::handle<Geom2d_Curve> pc = i2.Curve();
      all.push_back({[pc](double s) { return pc->Value(s); }, F.along.front(), F.along.back()});
      if (!q.last[r])
        continue;
      Sheet ext{TopoDS_Face(), K.face, 0};
      if (!lines_sheet(
            [&](double s, gp_Pnt& p, gp_Vec& w) {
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
            },
            F.along.front(), F.along.back(), 0, run, ext.face))
        return why = "a folded face not run on", false;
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
      out.push_back(ext);
    }
    BRepBuilderAPI_MakeFace mf(K.off, K.box[0], K.box[1], K.box[2], K.box[3], 1e-9);
    if (!mf.IsDone())
      return why = "an offset sheet failed", false;
    BOPAlgo_Splitter sp;
    sp.AddArgument(mf.Face());
    BRep_Builder bld;
    for (const Cut2d& k : all)
    {
      const occ::handle<Geom_Curve> l = line_on(K.off, k.at, k.a, k.b);
      if (l.IsNull())
        return why = "a sheet's end not fitted", false;
      TopoDS_Edge   e;
      TopoDS_Vertex v0, v1;
      bld.MakeVertex(v0, l->Value(k.a), 1e-7), bld.MakeVertex(v1, l->Value(k.b), 1e-7);
      bld.MakeEdge(e, l, 1e-7);
      bld.Range(e, k.a, k.b);
      bld.Add(e, v0.Oriented(TopAbs_FORWARD)), bld.Add(e, v1.Oriented(TopAbs_REVERSED));
      sp.AddTool(e);
    }
    sp.Perform();
    if (sp.HasErrors())
      return why = "a sheet not ended", false;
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
        in.Perform(K.face, x, 1e-9);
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

// Whether the part turns inward (more than half round) at an edge between two faces, by more than a degree.
bool inward_edge(const TopoDS_Edge& e, const TopoDS_Face& A, const TopoDS_Face& B)
{
  if (BRep_Tool::Degenerated(e) || A.IsSame(B))
    return false;
  gp_Vec n[2], T;
  int    w = 0;
  for (const TopoDS_Face& f : {A, B})
  {
    double a, b;
    const occ::handle<Geom2d_Curve> c = BRep_Tool::CurveOnSurface(e, f, a, b);
    if (c.IsNull())
      return false;
    gp_Pnt2d q;
    gp_Vec2d d;
    c->D1(0.5 * (a + b), q, d);
    gp_Pnt p;
    gp_Vec du, dv;
    BRep_Tool::Surface(f)->D1(q.X(), q.Y(), p, du, dv);
    n[w] = du.Crossed(dv);
    if (n[w].Magnitude() < 1e-20)
      return false;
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
    return false;
  return n[0].Crossed(T.Normalized()).Dot(n[1]) > 0.017;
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
      if (!kept_of(f, t, run, faces_kept.back(), why))
        return false;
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
            const gp_Pnt2d x = c->Value(s0 + (s1 - s0) * j / 16);
            regular          = kept_length(K, x.X(), x.Y()) >= REGULAR;
          }
        }
      if (!regular)
        continue;
      const double more = run / std::max(1e-12, GCPnts_AbscissaPoint::Length(BRepAdaptor_Curve(e))) * (s1 - s0);
      if (at[0] >= 0 && at[1] >= 0)
      {
        welds.emplace_back();
        Weld& w = welds.back();
        if (!weld_of(e, faces_kept[(size_t)at[0]], faces_kept[(size_t)at[1]], w, why))
          return false;
        for (int k = 0; k < 2; ++k)
          cuts[(size_t)at[k]].push_back({run_on(w.pc[k], w.s0, w.s1), w.s0 - more, w.s1 + more});
        continue;
      }
      // (By the opening: a wall from the edge, as deep as the shell's.)
      const size_t                    k = (size_t)(at[0] >= 0 ? at[0] : at[1]);
      const Kept&                     K = faces_kept[k];
      const auto                      c = run_on(BRep_Tool::CurveOnSurface(e, K.face, s0, s1), s0, s1);
      cuts[k].push_back({c, s0 - more, s1 + more});
      const occ::handle<Geom_Curve> c3 = BRep_Tool::Curve(e, s0, s1);
      Sheet                         wall{TopoDS_Face(), K.face, 0};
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
    if (A.closed[0] == A.closed[1] || B.closed[0] == B.closed[1])
      continue;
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
  if (dbg)
    for (size_t k = 0; k < sheets.size(); ++k)
      faults(sheets[k].face, ("sheet " + std::to_string(k)).c_str());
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
  BOPAlgo_MakerVolume mv;
  mv.SetArguments(args);
  mv.SetIntersect(true);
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
  ShapeIMap                   open_parts, inward;
  for (const TopoDS_Shape& f : removed)
    TopExp::MapShapes(f, open_parts);
  for (int i = 1; i <= ef.Extent(); ++i)
    if (ef.FindFromIndex(i).Extent() == 2 && inward_edge(TopoDS::Edge(ef.FindKey(i)), TopoDS::Face(ef.FindFromIndex(i).First()), TopoDS::Face(ef.FindFromIndex(i).Last())))
      TopExp::MapShapes(ef.FindKey(i), inward);
  std::map<int, int> sheet_of; // (each split face's sheet)
  ShapeIMap          split;
  for (size_t k = 0; k < sheets.size(); ++k)
  {
    const NCollection_List<TopoDS_Shape>& m = mv.Modified(sheets[k].face);
    if (m.IsEmpty())
      sheet_of[split.Add(sheets[k].face)] = (int)k;
    for (const TopoDS_Shape& x : m)
      sheet_of[split.Add(x)] = (int)k;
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
      bool               near_one = false, passed = false;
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
      }
      if (sh != sheet_of.end() && sheets[(size_t)sh->second].outward != 0 && !passed)
      {
        const gp_Dir own = x.Current().Orientation() == TopAbs_REVERSED ? n.Reversed() : n;
        if (own.XYZ().Dot(n.XYZ()) * sheets[(size_t)sh->second].outward < 0)
          ++behind;
      }
      near_one ? ++within : ++beyond;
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
  TopoDS_Solid hollow;
  bld.MakeSolid(hollow);
  bld.Add(hollow, sh);
  ShapeUpgrade_UnifySameDomain un(hollow, true, true, false);
  un.Build();
  const TopoDS_Shape one = un.Shape();
  if (dbg)
    std::fprintf(stderr, "sheets: cavity %.4f mm3 valid %d, one %.4f mm3 valid %d, %d faces\n", volume_of(hollow) * 1e9, (int)BRepCheck_Analyzer(hollow).IsValid(), volume_of(one) * 1e9,
                 (int)BRepCheck_Analyzer(one).IsValid(), [&] { ShapeIMap m; TopExp::MapShapes(one, TopAbs_FACE, m); return m.Extent(); }());
  lap("cavity");
  BRepAlgoAPI_Cut cut(solid, one);
  if (cut.HasErrors())
    return why = "the cavity's cut failed", false;
  result  = cut.Shape();
  history = cut.History();
  lap("cut");
  if (dbg)
    std::fprintf(stderr, "sheets: wall %.4f mm3 valid %d\n", volume_of(result) * 1e9, (int)BRepCheck_Analyzer(result).IsValid());
  if (dbg)
    faults(hollow, "hollow"), faults(one, "one"), faults(result, "wall");
  if (!BRepCheck_Analyzer(result).IsValid())
    return why = "the wall is invalid", false;
  return true;
}
} // namespace noshape
