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
#include <vector>

#include <BOPAlgo_MakerVolume.hxx>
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
  TopoDS_Face source; // (null: a removed plane)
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
  occ::handle<Geom_Surface> off;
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
    out.push_back({f, K.face});
  }
  return true;
}

// A kept face's offset sheets, run on past it: closed ways halved, planes a rectangle.
bool sheets_of(const Kept& K, std::vector<Sheet>& out, std::string& why)
{
  const int nu = K.closed[0] ? 2 : 1, nv = K.closed[1] ? 2 : 1;
  for (int i = 0; i < nu; ++i)
    for (int j = 0; j < nv; ++j)
    {
      const double            du = (K.box[1] - K.box[0]) / nu, dv = (K.box[3] - K.box[2]) / nv;
      BRepBuilderAPI_MakeFace mf(K.off, K.box[0] + du * i, K.box[0] + du * (i + 1), K.box[2] + dv * j, K.box[2] + dv * (j + 1), 1e-9);
      if (!mf.IsDone())
        return why = "an offset sheet failed", false;
      out.push_back({mf.Face(), K.face});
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
    sheets.push_back({mf.Face(), TopoDS_Face()});
  }
  // (Rings between two faces closed round them: their sheets end on one common edge where the faces run into each other
  // within 8 degrees anywhere.)
  std::list<Weld>                           welds;
  std::vector<std::array<const Weld*, 2>>   rims(faces_kept.size(), {nullptr, nullptr});
  std::vector<std::array<int, 2>>           rim_side(faces_kept.size(), {0, 0});
  TopTools_IndexedDataMapOfShapeListOfShape ef;
  TopExp::MapShapesAndUniqueAncestors(solid, TopAbs_EDGE, TopAbs_FACE, ef);
  for (int i = 1; i <= ef.Extent(); ++i)
  {
    const TopoDS_Edge& e = TopoDS::Edge(ef.FindKey(i));
    if (ef.FindFromIndex(i).Extent() != 2 || BRep_Tool::Degenerated(e) || !TopExp::FirstVertex(e).IsSame(TopExp::LastVertex(e)))
      continue;
    int at[2] = {-1, -1};
    for (size_t k = 0; k < faces_kept.size(); ++k)
      for (int w = 0; w < 2; ++w)
        if (faces_kept[k].face.IsSame(w == 0 ? ef.FindFromIndex(i).First() : ef.FindFromIndex(i).Last()))
          at[w] = (int)k;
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
    if (rims[k][0] != nullptr || rims[k][1] != nullptr ? !halves_of(faces_kept[k], rims[k].data(), rim_side[k].data(), sheets, why) : !sheets_of(faces_kept[k], sheets, why))
      return false;
  if (dbg && !welds.empty())
    for (size_t k = 0; k < sheets.size(); ++k)
      faults(sheets[k].face, ("sheet " + std::to_string(k)).c_str());
  // (Coplanar faces' offsets: one sheet over them all.)
  for (size_t i = 0; i < sheets.size(); ++i)
    for (size_t j = i + 1; j < sheets.size();)
    {
      auto a = occ::down_cast<Geom_Plane>(BRep_Tool::Surface(sheets[i].face)), b = occ::down_cast<Geom_Plane>(BRep_Tool::Surface(sheets[j].face));
      if (a.IsNull() || b.IsNull() || !a->Pln().Axis().Direction().IsParallel(b->Pln().Axis().Direction(), 1e-9) || a->Pln().Distance(b->Pln().Location()) > 1e-9)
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
  // Each cell in the cavity where a point just off each of its faces, inside it, is inside the part and further than
  // the wall from every kept face.
  const double               eps = 1e-3 * t;
  std::vector<TopoDS_Shape>  cavity;
  BRepClass3d_SolidClassifier in(solid);
  int                        cells = 0, mixed = 0;
  for (TopExp_Explorer c(mv.Shape(), TopAbs_SOLID); c.More(); c.Next(), ++cells)
  {
    int  beyond = 0, within = 0, out = 0;
    for (TopExp_Explorer x(c.Current(), TopAbs_FACE); x.More() && within + out == 0; x.Next())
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
      BRepExtrema_DistShapeShape dd(BRepBuilderAPI_MakeVertex(q).Vertex(), kept);
      if (!dd.IsDone())
        return why = "a point's distance failed", false;
      dd.Value() < t - 1e-2 * eps ? ++within : ++beyond;
    }
    if (dbg)
      std::fprintf(stderr, "sheets:   cell %d: %.4f mm3 beyond %d within %d out %d\n", cells, volume_of(c.Current()) * 1e9, beyond, within, out);
    if (beyond > 0 && within + out == 0)
      cavity.push_back(c.Current());
    else if (beyond > 0)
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
