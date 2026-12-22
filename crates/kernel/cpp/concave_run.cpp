// (The solid between a plane, the walls below it and the rounds of a ball rolling along them: blend_direct.cpp's tool.)
#include "internal.hpp"
#include <BOPTools_AlgoTools.hxx>
#include <BRepBuilderAPI_Copy.hxx>
#include <BRepTools_History.hxx>
#include <BRepTopAdaptor_FClass2d.hxx>
#include <Geom2d_BSplineCurve.hxx>
#include <Geom2d_Line.hxx>
#include <BRepCheck_Analyzer.hxx>
#include <BRepClass3d_SolidClassifier.hxx>
#include <BRepGProp.hxx>
#include <BRepLib.hxx>
#include <BRepTools.hxx>
#include <BRep_Builder.hxx>
#include <BRepBuilderAPI_MakeVertex.hxx>
#include <BRepExtrema_DistShapeShape.hxx>
#include <BRep_Tool.hxx>
#include <BSplCLib.hxx>
#include <GProp_GProps.hxx>
#include <GeomAPI_ProjectPointOnCurve.hxx>
#include <GeomAdaptor_Surface.hxx>
#include <Geom_BSplineCurve.hxx>
#include <Geom_BSplineSurface.hxx>
#include <Geom_CylindricalSurface.hxx>
#include <Geom_Line.hxx>
#include <Geom_Plane.hxx>
#include <NCollection_IndexedMap.hxx>
#include <OSD_Parallel.hxx>
#include <ShapeFix_Edge.hxx>
#include <TopExp.hxx>
#include <TopExp_Explorer.hxx>
#include <TopoDS.hxx>
#include <TopoDS_Face.hxx>
#include <gp_Cylinder.hxx>
#include <gp_Pln.hxx>

#include <algorithm>
#include <array>
#include <atomic>
#include <cmath>
#include <map>
#include <optional>
#include <string>
#include <vector>

namespace noshape
{
// One solid for a concave round of radius `r` along plane `top` and the walls below it: a tube (a prism's side), a
// transition beside it, a free-form wall round to the other transition and tube. The ball rolls on each wall's own
// surface (run on past its edges); where it leaves the tube for the transition a patch turns with it, and the rounds
// of the transition and the wall meet in a mitre (live's c2-impeller-loft Fillet 6).
namespace
{
using Pts = std::vector<gp_Pnt>;

void need(bool ok, const char* why)
{
  if (!ok)
    fail_op(std::string("concave run: ") + why);
}

// A cubic through n points at even parameters, its ends not-a-knot; `dim` numbers a point.
void fit(int n, int dim, double* x)
{
  NCollection_Array1<double> flat(1, n + 4), at(1, n);
  NCollection_Array1<int>    order(1, n);
  int                        j = 1;
  for (int i = 0; i < n; ++i)
  {
    at(i + 1)    = double(i) / (n - 1);
    order(i + 1) = 0;
    if (i == 1 || i == n - 2)
      continue;
    for (int m = 0; m < (i == 0 || i == n - 1 ? 4 : 1); ++m)
      flat(j++) = double(i) / (n - 1);
  }
  int bad = 0;
  BSplCLib::Interpolate(3, flat, at, order, dim, x[0], bad);
  need(!bad, "a curve that won't interpolate");
}

void fit_knots(int n, NCollection_Array1<double>& k, NCollection_Array1<int>& m)
{
  int j = 1;
  for (int i = 0; i < n; ++i)
    if (i != 1 && i != n - 2)
    {
      k(j)   = double(i) / (n - 1);
      m(j++) = i == 0 || i == n - 1 ? 4 : 1;
    }
}

occ::handle<Geom_BSplineCurve> through(const Pts& q)
{
  const int           n = (int)q.size();
  std::vector<double> x;
  for (const gp_Pnt& p : q)
    x.insert(x.end(), {p.X(), p.Y(), p.Z()});
  fit(n, 3, x.data());
  NCollection_Array1<gp_Pnt> a(1, n);
  for (int i = 0; i < n; ++i)
    a(i + 1) = gp_Pnt(x[3 * i], x[3 * i + 1], x[3 * i + 2]);
  NCollection_Array1<double> k(1, n - 2);
  NCollection_Array1<int>    m(1, n - 2);
  fit_knots(n, k, m);
  return new Geom_BSplineCurve(a, k, m, 3);
}

template <class F>
Pts sampled(const F& f, int n)
{
  Pts q;
  for (int i = 0; i <= n; ++i)
    q.push_back(f(double(i) / n));
  return q;
}

template <class F>
occ::handle<Geom_BSplineSurface> surface_through(int n, int m, const F& f)
{
  std::vector<double> x(3 * n * m);
  for (int i = 0; i < n; ++i)
    for (int j = 0; j < m; ++j)
    {
      const gp_Pnt p = f(double(i) / (n - 1), double(j) / (m - 1));
      double*      a = &x[3 * (i * m + j)];
      a[0]           = p.X();
      a[1]           = p.Y();
      a[2]           = p.Z();
    }
  fit(n, 3 * m, x.data());
  for (int i = 0; i < n; ++i)
    fit(m, 3, &x[3 * i * m]);
  NCollection_Array2<gp_Pnt> a(1, n, 1, m);
  for (int i = 0; i < n; ++i)
    for (int j = 0; j < m; ++j)
    {
      const double* p = &x[3 * (i * m + j)];
      a(i + 1, j + 1) = gp_Pnt(p[0], p[1], p[2]);
    }
  NCollection_Array1<double> ku(1, n - 2), kv(1, m - 2);
  NCollection_Array1<int>    mu(1, n - 2), mv(1, m - 2);
  fit_knots(n, ku, mu);
  fit_knots(m, kv, mv);
  return new Geom_BSplineSurface(a, ku, kv, mu, mv, 3, 3);
}

// `s` run on by its own polynomials past both u ends, by `by` of its range; the same surface over the old range.
occ::handle<Geom_BSplineSurface> run_on_u(const occ::handle<Geom_BSplineSurface>& s, double by)
{
  const int p = s->UDegree(), n = s->NbUPoles();
  need(!s->IsUPeriodic() && !s->IsURational() && !s->IsVRational() && s->UMultiplicity(1) == p + 1 && s->UMultiplicity(s->NbUKnots()) == p + 1, "a wall's surface that can't run on");
  NCollection_Array1<double> k(1, n + p + 1);
  s->UKnotSequence(k);
  const double         lo = k(1) - by * (k(n + 1) - k(1)), hi = k(n + 1) + by * (k(n + 1) - k(1));
  auto                 now = [&](int i) { return i <= p + 1 ? lo : i > n ? hi : k(i); };
  const auto           out = occ::down_cast<Geom_BSplineSurface>(s->Copy());
  for (int j = 1; j <= s->NbVPoles(); ++j)
  {
    // The blossom of the span from knot `at` on: de Boor's steps, each at its own argument.
    auto blossom = [&](int at, int i) {
      std::vector<gp_XYZ> d(p + 1);
      for (int a = 0; a <= p; ++a)
        d[a] = s->Pole(at - p + a, j).XYZ();
      for (int l = 1; l <= p; ++l)
        for (int a = p; a >= l; --a)
        {
          const double x = k(at - p + a), y = k(at + a - l + 1), t = (now(i + l) - x) / (y - x);
          d[a] = d[a - 1] * (1 - t) + d[a] * t;
        }
      return gp_Pnt(d[p]);
    };
    for (int i = 1; i <= p + 1; ++i)
      out->SetPole(i, j, blossom(p + 1, i));
    for (int i = std::max(p + 2, n - p); i <= n; ++i)
      out->SetPole(i, j, blossom(n, i));
  }
  out->SetUKnot(1, lo);
  out->SetUKnot(out->NbUKnots(), hi);
  return out;
}

// A wall the ball rolls on, and the parameters of its last contact.
struct Wall
{
  GeomAdaptor_Surface s; // (its span kept: a fifth of the surface's own time)
  double              u = 0, v = 0;

  Wall(const occ::handle<Geom_Surface>& surface, const gp_Pnt& by, const std::array<double, 4>& box) : s(surface)
  {
    double best = 1e100;
    for (int i = 0; i <= 80; ++i)
      for (int j = 0; j <= 40; ++j)
      {
        const double a = box[0] + (box[1] - box[0]) * i / 80, b = box[2] + (box[3] - box[2]) * j / 40;
        if (const double d = s.Value(a, b).SquareDistance(by); d < best)
        {
          best = d;
          u    = a;
          v    = b;
        }
      }
  }

  // The foot of `c`, and the unit normal there on its side.
  gp_Pnt foot(const gp_Pnt& c, gp_Vec& n)
  {
    gp_Pnt p;
    gp_Vec a, b;
    for (int i = 0; i < 60; ++i)
    {
      s.D1(u, v, p, a, b);
      const gp_Vec d(p, c);
      const double aa = a * a, ab = a * b, bb = b * b, x = d * a, y = d * b, det = aa * bb - ab * ab;
      const double du = (x * bb - y * ab) / det, dv = (y * aa - x * ab) / det;
      u += du;
      v += dv;
      if (std::abs(du) * std::sqrt(aa) + std::abs(dv) * std::sqrt(bb) < 1e-15)
        break;
    }
    s.D1(u, v, p, a, b);
    n = a.Crossed(b);
    n.Normalize();
    if (gp_Vec(p, c) * n < 0)
      n.Reverse();
    return p;
  }

  // How far `q` is off it, to the side of `up`.
  double height(const gp_Pnt& q, const gp_Vec& up)
  {
    gp_Vec       n, a, b;
    gp_Pnt       p;
    const gp_Pnt f = foot(q, n);
    s.D1(u, v, p, a, b);
    n = a.Crossed(b);
    n.Normalize();
    return gp_Vec(f, q) * (n * up < 0 ? -n : n);
  }
};

// The ball's path on the plane (its contact `z` r above the centre) and a wall, by its length from `c0`.
struct Path
{
  struct At
  {
    gp_Pnt c, foot;
    gp_Vec h;       // from the centre to the contact, level
    double low;     // the contact's angle over the level
    double u, v;
  };
  struct Station
  {
    double u, v;
    gp_Pnt c;
    gp_Vec t;
  };
  Wall                  w;
  gp_Pnt                c0;
  gp_Vec                z, way;
  double                r, step;
  std::map<int, Station> stations;

  At solve(const gp_Pnt& from, const gp_Vec& dir)
  {
    At           o;
    gp_Vec       n;
    const gp_Vec e = z.Crossed(dir);
    double       q = 0;
    for (int i = 0;; ++i)
    {
      o.c            = from.Translated(e * q);
      o.foot         = w.foot(o.c, n);
      const double f = gp_Vec(o.foot, o.c) * n - r;
      if (std::abs(f) < 1e-14 || i == 60)
      {
        need(std::abs(f) < 1e-10, "a ball that settles on no wall");
        break;
      }
      q -= f / (n * e);
    }
    const gp_Vec d(o.c, o.foot);
    o.h = d - z * (d * z);
    o.low = std::atan2(d * z, o.h.Magnitude());
    o.h.Normalize();
    o.u = w.u;
    o.v = w.v;
    return o;
  }
  gp_Vec tangent(const At& o, const gp_Vec& like) const
  {
    const gp_Vec t = z.Crossed(o.h);
    return t * like < 0 ? -t : t;
  }
  At at(double s)
  {
    const int i = (int)std::lround(s / step);
    need(std::abs(i) < 100000, "a path without end");
    if (stations.empty())
    {
      const At o  = solve(c0, way);
      stations[0] = {w.u, w.v, o.c, tangent(o, way)};
    }
    const int g = i < 0 ? -1 : 1;
    int       j = i;
    while (!stations.count(j))
      j -= g;
    for (;; j += g)
    {
      const Station& x = stations.at(j);
      w.u              = x.u;
      w.v              = x.v;
      if (j == i)
        return solve(x.c.Translated(x.t * (s - i * step)), x.t);
      const gp_Vec t = x.t;
      const At     o = solve(x.c.Translated(t * (g * step)), t);
      stations[j + g] = {w.u, w.v, o.c, tangent(o, t)};
    }
  }
  gp_Pnt top(double s) { return at(s).c.Translated(z * r); }
  gp_Pnt on(const At& o, double a) const { return o.c.Translated((o.h * std::cos(a) + z * std::sin(a)) * r); }
  gp_Pnt on(double s, double a) { return on(at(s), a); }
};

template <class F>
double bisect(const F& f, double a, double b, const char* why)
{
  const double fa = f(a);
  need(fa * f(b) < 0, why);
  for (int i = 0; i < 60; ++i)
  {
    const double m = (a + b) / 2;
    (f(m) * fa > 0 ? a : b) = m;
  }
  return (a + b) / 2;
}

// The part's new vertices, edges and faces: shared where they meet, so that nothing is sewn.
struct Builder
{
  using Use = std::pair<TopoDS_Edge, bool>;
  // What a round's strip takes of a part's edge.
  struct Taken
  {
    double        from, to;
    TopoDS_Vertex at_from, at_to;
  };
  BRep_Builder                                                                     b;
  std::vector<TopoDS_Face>                                                         made;
  std::vector<std::string>                                                         labels;
  NCollection_IndexedDataMap<TopoDS_Shape, std::vector<Taken>, TopTools_ShapeMapHasher> taken;
  NCollection_IndexedDataMap<TopoDS_Shape, std::vector<TopoDS_Edge>, TopTools_ShapeMapHasher> left; // the pieces kept of those

  TopoDS_Vertex vertex(const gp_Pnt& p)
  {
    TopoDS_Vertex v;
    b.MakeVertex(v, p, 1e-7);
    return v;
  }
  TopoDS_Edge edge(const occ::handle<Geom_Curve>& c, double f, double l, const TopoDS_Vertex& from, const TopoDS_Vertex& to)
  {
    need(c->Value(f).Distance(BRep_Tool::Pnt(from)) < 2e-7 && c->Value(l).Distance(BRep_Tool::Pnt(to)) < 2e-7, "an edge off its ends");
    TopoDS_Edge e;
    b.MakeEdge(e, c, 1e-7);
    const bool on = f < l;
    b.Add(e, (on ? from : to).Oriented(TopAbs_FORWARD));
    b.Add(e, (on ? to : from).Oriented(TopAbs_REVERSED));
    b.Range(e, std::min(f, l), std::max(f, l));
    return on ? e : TopoDS::Edge(e.Reversed());
  }
  TopoDS_Edge edge(const Pts& q, const TopoDS_Vertex& from, const TopoDS_Vertex& to)
  {
    const auto c = through(q);
    return edge(c, c->FirstParameter(), c->LastParameter(), from, to);
  }
  TopoDS_Edge line(const TopoDS_Vertex& from, const TopoDS_Vertex& to)
  {
    const gp_Pnt p = BRep_Tool::Pnt(from), q = BRep_Tool::Pnt(to);
    return edge(new Geom_Line(p, gp_Dir(gp_Vec(p, q))), 0, p.Distance(q), from, to);
  }
  // `e`'s stretch between two vertices, off the part.
  void take(const TopoDS_Edge& e, const TopoDS_Vertex& from, const TopoDS_Vertex& to)
  {
    double     f, l;
    const auto c  = BRep_Tool::Curve(e, f, l);
    const auto at = [&](const TopoDS_Vertex& v) {
      const gp_Pnt p = BRep_Tool::Pnt(v);
      if (c->Value(f).Distance(p) < 2e-7)
        return f;
      if (c->Value(l).Distance(p) < 2e-7)
        return l;
      GeomAPI_ProjectPointOnCurve on(p, c, f, l);
      // (Two faces' own edge can be a micrometre off where they cross.)
      need(on.NbPoints() > 0 && on.LowerDistance() < 2e-6, "a point off its edge");
      b.UpdateVertex(v, on.LowerDistance() + 1e-7);
      return on.LowerDistanceParameter();
    };
    const double x = at(from), y = at(to);
    Taken        k = x < y ? Taken{x, y, from, to} : Taken{y, x, to, from};
    if (std::vector<Taken>* v = taken.ChangeSeek(e))
      v->push_back(k);
    else
      taken.Add(e, {k});
  }
  // The part's edges that lost a stretch, cut to what is left (their curves on both their faces kept).
  void cut_edges()
  {
    for (int i = 1; i <= taken.Extent(); ++i)
    {
      const TopoDS_Edge   e = TopoDS::Edge(taken.FindKey(i).Oriented(TopAbs_FORWARD));
      std::vector<Taken>& t = taken(i);
      std::sort(t.begin(), t.end(), [](const Taken& a, const Taken& c) { return a.from < c.from; });
      double f, l;
      BRep_Tool::Range(e, f, l);
      std::vector<TopoDS_Edge> kept;
      double                   at   = f;
      TopoDS_Vertex            from = TopExp::FirstVertex(e);
      const double             eps  = 1e-9 * (l - f);
      const auto               keep = [&](double to, const TopoDS_Vertex& v) {
        if (to - at <= eps)
          return;
        TopoDS_Edge p = TopoDS::Edge(e.EmptyCopied());
        b.Add(p, from.Oriented(TopAbs_FORWARD));
        b.Add(p, v.Oriented(TopAbs_REVERSED));
        b.Range(p, at, to);
        kept.push_back(p);
      };
      for (const Taken& k : t)
      {
        keep(k.from, k.at_from);
        at   = k.to;
        from = k.at_to;
      }
      keep(l, TopExp::LastVertex(e));
      left.Add(e, kept);
    }
  }
  // `e` with its curve on `f`, where it has none yet, and their tolerance true.
  void lay(const TopoDS_Edge& e, const TopoDS_Face& f)
  {
    double x, y;
    if (BRep_Tool::Degenerated(e) || !BRep_Tool::CurveOnSurface(e, f, x, y).IsNull())
      return;
    const auto    s = BRep_Tool::Surface(f);
    ShapeFix_Edge fix;
    if (occ::down_cast<Geom_BSplineSurface>(s).IsNull())
      fix.FixAddPCurve(e, f, false, 1e-7);
    else
    {
      // (Each point's foot from the last one's: a search over the surface for every point took 1.5 s.)
      const auto            c = BRep_Tool::Curve(e, x, y);
      const auto            b3 = occ::down_cast<Geom_BSplineCurve>(c);
      const int             n = std::max(20, b3.IsNull() ? 0 : b3->NbKnots() + 1);
      std::array<double, 4> box;
      s->Bounds(box[0], box[1], box[2], box[3]);
      Wall                w(s, c->Value(x), box);
      std::vector<double> uv;
      for (int i = 0; i <= n; ++i)
      {
        gp_Vec       normal;
        const gp_Pnt q = c->Value(x + (y - x) * i / n);
        need(w.foot(q, normal).Distance(q) < 1e-5, "an edge off its face");
        uv.insert(uv.end(), {w.u, w.v});
      }
      fit(n + 1, 2, uv.data());
      NCollection_Array1<gp_Pnt2d> a(1, n + 1);
      for (int i = 0; i <= n; ++i)
        a(i + 1) = gp_Pnt2d(uv[2 * i], uv[2 * i + 1]);
      NCollection_Array1<double> k(1, n - 1);
      NCollection_Array1<int>    m(1, n - 1);
      fit_knots(n + 1, k, m);
      for (int i = 1; i <= n - 1; ++i)
        k(i) = x + (y - x) * k(i);
      b.UpdateEdge(e, new Geom2d_BSplineCurve(a, k, m, 3), s, TopLoc_Location(), 1e-7);
      b.Range(e, s, TopLoc_Location(), x, y);
    }
    fix.FixSameParameter(e, f);
  }
  // A tube's edges can lie any number of turns on in its parameters: `e`'s curve on `f` goes to the turn `own` is in.
  void to_turn_of(const TopoDS_Face& own, const TopoDS_Edge& e, const TopoDS_Face& f)
  {
    TopLoc_Location at;
    const auto      s = BRep_Tool::Surface(f, at);
    if (!s->IsUPeriodic())
      return;
    double     x, y, u0, u1, v0, v1;
    const auto c = BRep_Tool::CurveOnSurface(e, f, x, y);
    BRepTools::UVBounds(own, u0, u1, v0, v1);
    const double turns = std::round(((u0 + u1) / 2 - c->Value((x + y) / 2).X()) / s->UPeriod());
    if (turns == 0)
      return;
    b.UpdateEdge(e, occ::down_cast<Geom2d_Curve>(c->Translated(gp_Vec2d(turns * s->UPeriod(), 0))), s, at, BRep_Tool::Tolerance(e));
  }
  void lay_line(const TopoDS_Edge& e, const occ::handle<Geom_Surface>& s, const gp_Pnt2d& from, const gp_Dir2d& way)
  {
    b.UpdateEdge(e, new Geom2d_Line(from, way), s, TopLoc_Location(), 1e-7);
  }
  TopoDS_Face face(const char* what, const occ::handle<Geom_Surface>& s, const std::vector<Use>& uses)
  {
    TopoDS_Wire w;
    b.MakeWire(w);
    TopoDS_Face f;
    b.MakeFace(f, s, 1e-7);
    for (const auto& [e, on] : uses)
    {
      lay(e, f);
      b.Add(w, on ? e : TopoDS::Edge(e.Reversed()));
    }
    w.Closed(true);
    b.Add(f, w);
    // (Its wire round the material: turned where it runs the other way in the surface's parameters.)
    if (BRepTopAdaptor_FClass2d(f, 1e-9).PerformInfinitePoint() == TopAbs_IN)
    {
      b.MakeFace(f, s, 1e-7);
      b.Add(f, w.Reversed());
    }
    tell(what, f);
    made.push_back(f);
    labels.push_back(what);
    return f;
  }
  void tell(const char* what, const TopoDS_Face& f)
  {
    if (!std::getenv("NOSHAPE_BLEND_DIRECT_DEBUG"))
      return;
    double tol = 0;
    for (TopExp_Explorer x(f, TopAbs_EDGE); x.More(); x.Next())
      tol = std::max(tol, BRep_Tool::Tolerance(TopoDS::Edge(x.Current())));
    GProp_GProps g;
    BRepGProp::SurfaceProperties(f, g);
    std::fprintf(stderr, "concave run: %s %.4f mm2, tolerance %.1e mm, valid %d\n", what, g.Mass() * 1e6, tol * 1e3, (int)BRepCheck_Analyzer(f).IsValid());
  }
  // The part's face without its strips: what is left of its edges, and `fresh` where the rounds meet it. On `s` where
  // given: the same surface run on.
  TopoDS_Face trimmed(const char* what, const TopoDS_Face& g, const std::vector<TopoDS_Edge>& fresh, const occ::handle<Geom_Surface>& s = {})
  {
    TopoDS_Face f;
    TopLoc_Location at;
    const auto      own = BRep_Tool::Surface(g, at);
    need(s.IsNull() || at.IsIdentity(), "a wall that is placed");
    b.MakeFace(f, s.IsNull() ? own : s, at, BRep_Tool::Tolerance(g));
    std::vector<TopoDS_Edge> rest; // in the face's own sense
    for (TopExp_Explorer x(g.Oriented(TopAbs_FORWARD), TopAbs_EDGE); x.More(); x.Next())
    {
      const TopoDS_Edge e = TopoDS::Edge(x.Current());
      if (const std::vector<TopoDS_Edge>* k = left.Seek(e))
        for (const TopoDS_Edge& p : *k)
          rest.push_back(TopoDS::Edge(p.Oriented(e.Orientation())));
      else
        rest.push_back(e);
    }
    if (!s.IsNull())
      for (const TopoDS_Edge& e : rest)
      {
        double     x, y;
        const auto c = BRep_Tool::CurveOnSurface(e, g, x, y);
        need(!c.IsNull() && !BRep_Tool::IsClosed(e, g), "a wall that closes on itself");
        b.UpdateEdge(e, c, s, at, BRep_Tool::Tolerance(e));
        b.Range(e, s, at, x, y);
      }
    for (const TopoDS_Edge& e : fresh)
    {
      lay(e, f);
      to_turn_of(g, e, f);
    }
    std::vector<char> used(rest.size()), used_fresh(fresh.size());
    for (size_t i = 0; i < rest.size(); ++i)
    {
      if (used[i])
        continue;
      used[i] = 1;
      TopoDS_Wire w;
      b.MakeWire(w);
      b.Add(w, rest[i]);
      const TopoDS_Vertex start = TopExp::FirstVertex(rest[i], true);
      TopoDS_Vertex       v     = TopExp::LastVertex(rest[i], true);
      while (!v.IsSame(start))
      {
        TopoDS_Edge next;
        for (size_t k = 0; k < rest.size() && next.IsNull(); ++k)
          if (!used[k] && TopExp::FirstVertex(rest[k], true).IsSame(v))
          {
            used[k] = 1;
            next    = rest[k];
          }
        for (size_t k = 0; k < fresh.size() && next.IsNull(); ++k)
          if (!used_fresh[k])
            for (const TopAbs_Orientation o : {TopAbs_FORWARD, TopAbs_REVERSED})
              if (const TopoDS_Edge e = TopoDS::Edge(fresh[k].Oriented(o)); next.IsNull() && TopExp::FirstVertex(e, true).IsSame(v))
              {
                used_fresh[k] = 1;
                next          = e;
              }
        need(!next.IsNull(), "a face whose edges don't close");
        b.Add(w, next);
        v = TopExp::LastVertex(next, true);
      }
      w.Closed(true);
      b.Add(f, w);
    }
    need(std::all_of(used_fresh.begin(), used_fresh.end(), [](char c) { return c; }), "a round's edge off its face's");
    f.Orientation(g.Orientation());
    tell(what, f);
    return f;
  }
};

// The edges `a` and `b` share.
std::vector<TopoDS_Edge> shared(const TopoDS_Face& a, const TopoDS_Face& b)
{
  std::vector<TopoDS_Edge> out;
  for (TopExp_Explorer x(a, TopAbs_EDGE); x.More(); x.Next())
    for (TopExp_Explorer y(b, TopAbs_EDGE); y.More(); y.Next())
      if (x.Current().IsSame(y.Current()))
      {
        out.push_back(TopoDS::Edge(x.Current().Oriented(TopAbs_FORWARD)));
        break;
      }
  return out;
}

TopoDS_Edge only_shared(const TopoDS_Face& a, const TopoDS_Face& b)
{
  const auto e = shared(a, b);
  need(e.size() == 1, "two neighbours with no one edge between them");
  return e.front();
}

gp_Pnt common_point(const TopoDS_Edge& a, const TopoDS_Edge& b)
{
  TopoDS_Vertex v;
  need(TopExp::CommonVertex(a, b, v), "two edges that don't meet");
  return BRep_Tool::Pnt(v);
}

std::array<double, 4> uv_box(const TopoDS_Face& f)
{
  std::array<double, 4> b;
  BRepTools::UVBounds(f, b[0], b[1], b[2], b[3]);
  return b;
}

// What the two ends hand on to the wall's own round: its path, where it starts, and the edges beside it.
struct End
{
  std::optional<Path>        path;
  double                     start = 0, leaves = 0; // where the mitre ends, and where the contact comes onto the wall
  TopoDS_Edge                mitre, over;           // `over`: the contact on the wall run on
  TopoDS_Vertex              a2, b4, c2;
  std::vector<TopoDS_Edge>   on_plane, on_tube, on_trans, on_wall; // the rounds' edges on the part's faces
};

End corner(Builder& b, const TopoDS_Face& top, const gp_Vec& z, const TopoDS_Face& tube, const TopoDS_Face& trans, const TopoDS_Face& wall, const occ::handle<Geom_BSplineSurface>& on_wall,
           const std::array<double, 4>& on_box, double r, double back)
{
  const double      half_pi = M_PI / 2;
  const TopoDS_Edge seam = only_shared(tube, trans), foot = only_shared(top, tube), ridge = only_shared(trans, wall), edge2 = only_shared(top, trans);
  const occ::handle<Geom_CylindricalSurface> cyl = occ::down_cast<Geom_CylindricalSurface>(BRep_Tool::Surface(tube));
  need(!cyl.IsNull(), "a tube that is no cylinder");
  const gp_Pnt c1 = common_point(seam, foot), c2 = common_point(edge2, ridge);
  gp_Vec       x(cyl->Axis().Direction());
  if (x * gp_Vec(c1, c2) < 0)
    x.Reverse();
  need(std::abs(x * z) < 1e-9, "a tube not along the plane");
  {
    GProp_GProps g;
    BRepGProp::LinearProperties(seam, g);
    need(std::abs(gp_Vec(c1, g.CentreOfMass()) * x) < 1e-7, "a tube not cut square");
  }
  // The ball on the tube alone, then on the transition too.
  const gp_Pnt axis = cyl->Axis().Location();
  const double big  = cyl->Cylinder().Radius();
  gp_Vec       side(axis, c1);
  side -= x * (side * x) + z * (side * z);
  side.Normalize();
  const double down  = gp_Vec(axis, c1) * z - r; // the centre's level over the axis
  const double level = std::sqrt(std::max(0.0, (big + r) * (big + r) - down * down));
  gp_Pnt       c     = axis.Translated(x * (gp_Vec(axis, c1) * x) + z * down + side * level);
  const auto   on_trans = BRep_Tool::Surface(trans);
  // (Sought from ahead: carried on behind the seam, a transition that leaves the tube smoothly comes up there as well.)
  Wall         wt(on_trans, c.Translated(x * r), uv_box(trans));
  {
    gp_Vec     n;
    const auto over = [&](double s) {
      const gp_Pnt q = c.Translated(x * s), f = wt.foot(q, n);
      return gp_Vec(f, q) * n - r;
    };
    double s = 0;
    for (int i = 0; i < 60; ++i)
    {
      const double y = over(s), d = y / (n * x);
      s -= d;
      if (std::abs(d) < 1e-15)
        break;
    }
    need(std::abs(over(s)) < 1e-10 && std::abs(s) < r, "no ball on the tube and its transition");
    c = c.Translated(x * s);
  }
  const gp_Pnt c01 = c;
  Path         p3{wt, c01, z, {}, r, r / 60, {}};
  {
    gp_Vec       n;
    const gp_Pnt f = wt.foot(c01, n);
    gp_Vec       h(c01, f);
    h -= z * (h * z);
    h.Normalize();
    p3.way = z.Crossed(h);
    if (p3.way * x < 0)
      p3.way.Reverse();
  }
  // The transition's path up to the ball on the wall too (c12), and the wall's from there.
  const gp_Pnt at_c2 = c2;
  Wall         ww(on_wall, at_c2, on_box);
  gp_Vec       n;
  auto         over = [&](double s) {
    const gp_Pnt q = p3.at(s).c, f = ww.foot(q, n);
    return gp_Vec(f, q) * n - r;
  };
  double long3 = 0;
  {
    double s = r / 60, before = over(0);
    for (; s < 4 * r; s += r / 60)
    {
      const double now = over(s);
      if (before * now < 0)
        break;
      before = now;
    }
    need(s < 4 * r, "the transition's round never reaches the wall's");
    long3 = bisect(over, s - r / 60, s, "no ball on the transition and the wall");
  }
  const gp_Pnt c12 = p3.at(long3).c;
  over(long3);
  Path p4{ww, c12, z, {}, r, r / 60, {}};
  {
    const gp_Pnt f = p4.w.foot(c12, n);
    gp_Vec       h(c12, f);
    h -= z * (h * z);
    h.Normalize();
    p4.way = z.Crossed(h);
    if (p4.way * p3.tangent(p3.at(long3), p3.way) < 0)
      p4.way.Reverse();
  }
  // Where the transition's contact leaves it over the ridge, and the wall's comes onto the wall.
  Wall         w_on_wall = ww, w_on_trans = wt;
  const gp_Vec up_wall   = p4.at(0).h * -1, up_trans = p3.at(0).h * -1;
  auto         first = [&](const auto& f, const char* why) {
    double before = f(0.0);
    for (double s = r / 120; s < 4 * r; s += r / 120)
    {
      const double now = f(s);
      if (before * now <= 0)
        return bisect(f, s - r / 120, s, why);
      before = now;
    }
    need(false, why);
    return 0.0;
  };
  const double s2 = first([&](double s) { return w_on_wall.height(p3.at(s).foot, up_wall); }, "the transition's contact never leaves it");
  const double s4 = first([&](double s) { return w_on_trans.height(p4.at(s).foot, up_trans); }, "the wall's contact never comes onto it");
  const Path::At o2 = p3.at(s2), o4 = p4.at(s4);
  // The mitre: both rounds' points at the same angle, down to the wall's contact.
  double m3 = long3, m4 = 0;
  auto   meet = [&](double a) {
    for (int i = 0; i < 40; ++i)
    {
      const double h = r * 1e-5;
      const gp_Pnt p = p3.on(m3, a), q = p4.on(m4, a);
      const gp_Vec d3 = gp_Vec(p, p3.on(m3 + h, a)) / h, d4 = gp_Vec(q, p4.on(m4 + h, a)) / h, d(p, q);
      const double det = d3.Crossed(d4) * z, s = d.Crossed(d4) * z / det, t = d.Crossed(d3) * z / det;
      m3 += s;
      m4 += t;
      if (std::abs(s) + std::abs(t) < 1e-13)
        break;
    }
    return p4.on(m4, a);
  };
  const double end4 = bisect([&](double a) { meet(a); return a - p4.at(m4).low; }, 0.5, -1.0, "a mitre with no end");
  const gp_Pnt b3   = meet(end4);
  const double e3 = m3, e4 = m4;
  Pts          mitre{c12.Translated(z * r)};
  m3 = long3;
  m4 = 0;
  for (int i = 1; i <= 40; ++i)
    mitre.push_back(meet(half_pi + (end4 - half_pi) * i / 40));
  mitre.back() = b3;
  // Round 3's lower edge, on the wall run on, from the mitre's end to the ridge.
  Pts lower{b3};
  {
    Wall w = p4.w;
    p4.at(e4);
    w.u = p4.w.u;
    w.v = p4.w.v;
    double s = e3;
    for (int i = 1; i < 60; ++i)
    {
      const double a = end4 + (o2.low - end4) * i / 60, h = r * 1e-5;
      for (int k = 0; k < 40; ++k)
      {
        const double y = w.height(p3.on(s, a), up_wall), d = y * h / (w.height(p3.on(s + h, a), up_wall) - y);
        s -= d;
        if (std::abs(d) < 1e-14)
          break;
      }
      lower.push_back(p3.on(s, a));
    }
    lower.push_back(o2.foot);
  }
  // The tube's round, to the seam; the patch from it to round 3, set back a little along both.
  gp_Vec tf(c01, axis);
  tf -= x * (tf * x);
  tf.Normalize();
  gp_Vec h1 = tf - z * (tf * z);
  h1.Normalize();
  const double low1 = std::atan2(tf * z, tf * h1), xs = gp_Vec(c01, c1) * x, xc = xs - back;
  auto         tubed = [&](double s, double a) { return c01.Translated(x * s + (h1 * std::cos(a) + z * std::sin(a)) * r); };
  const double low_a = low1 + 0.041, set = r / 30;
  const double low_b = p3.at(-set).low + 0.0087;
  auto         back3 = [&](double t) { return set * (4 * t * t - 5 * t); };
  auto         on_a  = [&](double t) { return tubed(xs * (1 - (1 - t) * (1 - t)), half_pi + (low_a - half_pi) * t); };
  auto         on_b  = [&](double t) { return p3.on(back3(t), half_pi + (low_b - half_pi) * t); };
  const gp_Pnt a1    = c01.Translated(z * r);
  auto         patch = [&](double t, double y) {
    if (t < 1e-12)
      return a1;
    const gp_Pnt p = on_a(t), q = on_b(t);
    const double a = half_pi + (low_b - half_pi) * t, h = r * 1e-5;
    gp_Vec       d(p3.on(back3(t) - h, a), p3.on(back3(t) + h, a));
    d.Normalize();
    const double turn = x.Angle(d), k = 2.0 / 3 * std::tan(turn / 4) / std::sin(turn / 2) * p.Distance(q);
    const gp_XYZ p1 = p.XYZ() + x.XYZ() * k, q1 = q.XYZ() - d.XYZ() * k;
    const double w = 1 - y;
    return gp_Pnt(p.XYZ() * (w * w * w) + p1 * (3 * w * w * y) + q1 * (3 * w * y * y) + q.XYZ() * (y * y * y));
  };
  const gp_Pnt pb1 = tubed(xs, low1), pb1a = tubed(xs, low_a), pb2a = p3.on(-set, low_b), pb2b = p3.at(-set).foot;
  // On the transition from the tube's contact at the seam to round 3's: straight in its parameters.
  Wall wa = wt, wb = wt;
  wb.foot(pb2b, n);
  wa = Wall(on_trans, pb1, uv_box(trans));
  wa.foot(pb1, n);
  auto under = [&](double t) { return t <= 0 ? pb1 : t >= 1 ? pb2b : on_trans->Value(wa.u + (wb.u - wa.u) * t, wa.v + (wb.v - wa.v) * t); };
  auto left  = [&](double t) { return tubed(xs, low_a + (low1 - low_a) * t); };
  auto right = [&](double t) { return p3.on(-set, low_b + (p3.at(-set).low - low_b) * t); };
  auto below = [&](double t) { return patch(1, t); };
  // Vertices and edges.
  End                 out;
  const TopoDS_Vertex a0 = b.vertex(tubed(xc, half_pi)), va1 = b.vertex(a1), b0 = b.vertex(tubed(xc, low1)), b1 = b.vertex(pb1), b1a = b.vertex(pb1a), b2 = b.vertex(o2.foot),
                      b2a = b.vertex(pb2a), b2b = b.vertex(pb2b), vb3 = b.vertex(b3), v1 = b.vertex(c1);
  const TopoDS_Vertex c0 = b.vertex(c1.Translated(x * -back));
  out.a2 = b.vertex(mitre.front());
  out.b4 = b.vertex(o4.foot);
  out.c2 = b.vertex(c2);
  const TopoDS_Edge e01 = b.line(a0, va1), e12 = b.edge(sampled([&](double t) { return p3.top(long3 * t); }, 20), va1, out.a2);
  const TopoDS_Edge ea = b.edge(sampled(on_a, 40), va1, b1a), eb = b.edge(sampled(on_b, 40), va1, b2a), e_below = b.edge(sampled(below, 20), b1a, b2a), e_left = b.edge(sampled(left, 8), b1a, b1);
  const TopoDS_Edge e_right = b.edge(sampled(right, 8), b2a, b2b), e_under = b.edge(sampled(under, 20), b1, b2b);
  const TopoDS_Edge e_near = b.edge(sampled([&](double t) { return p3.at(-set + (s2 + set) * t).foot; }, 16), b2b, b2), e_lower = b.edge(lower, vb3, b2);
  out.mitre = b.edge(mitre, out.a2, vb3);
  out.over  = b.edge(sampled([&](double t) { return p4.at(e4 + (s4 - e4) * t).foot; }, 20), vb3, out.b4);
  const TopoDS_Edge e10 = b.line(b1, b0), cap = b.edge(sampled([&](double t) { return tubed(xc, half_pi + (low1 - half_pi) * t); }, 40), a0, b0), cap_top = b.line(c0, a0);
  b.take(foot, c0, v1);
  b.take(edge2, v1, out.c2);
  b.take(seam, b1, v1);
  b.take(ridge, out.c2, b2);
  const gp_Vec      to_wall(axis, c1);
  const auto        wall_arc = [&](double t) {
    const gp_Vec p = to_wall - x * (to_wall * x);
    gp_Vec       q(axis, pb1);
    q -= x * (q * x);
    const double a = p.Angle(q);
    gp_Vec       e = q - p * (p * q / p.SquareMagnitude());
    e.Normalize();
    return axis.Translated(x * (to_wall * x - back) + p * std::cos(a * t) + e * (big * std::sin(a * t)));
  };
  const TopoDS_Edge cap_wall = b.edge(sampled(wall_arc, 20), c0, b0);
  // Faces.
  const double long_most = std::max(e3, long3) + r / 100, long_least = -set * 1.6;
  const auto   round3 = surface_through(41, 41, [&](double u, double v) {
    const Path::At o = p3.at(long_least + (long_most - long_least) * u);
    return p3.on(o, half_pi + (o.low - half_pi) * v);
  });
  const auto   sliver = surface_through(21, 7, [&](double t, double y) {
    const gp_XYZ p = below(t).XYZ() * (1 - y) + under(t).XYZ() * y, q = left(y).XYZ() * (1 - t) + right(y).XYZ() * t;
    return gp_Pnt(p + q - (pb1a.XYZ() * (1 - t) + pb2a.XYZ() * t) * (1 - y) - (pb1.XYZ() * (1 - t) + pb2b.XYZ() * t) * y);
  });
  b.face("tube round", new Geom_CylindricalSurface(gp_Ax3(c01, gp_Dir(x), gp_Dir(h1 * -1)), r), {{e01, true}, {ea, true}, {e_left, true}, {e10, true}, {cap, false}});
  {
    const auto  s = surface_through(41, 21, patch);
    TopoDS_Edge point;
    b.b.MakeEdge(point);
    b.b.UpdateEdge(point, new Geom2d_Line(gp_Pnt2d(0, 0), gp_Dir2d(0, 1)), s, TopLoc_Location(), 1e-7);
    b.b.Range(point, 0, 1);
    b.b.Degenerated(point, true);
    b.b.Add(point, va1.Oriented(TopAbs_FORWARD));
    b.b.Add(point, va1.Oriented(TopAbs_REVERSED));
    b.lay_line(ea, s, gp_Pnt2d(0, 0), gp_Dir2d(1, 0)); // (Its curves meet in the point: known, not projected.)
    b.lay_line(eb, s, gp_Pnt2d(0, 1), gp_Dir2d(1, 0));
    b.face("patch", s, {{ea, false}, {point, true}, {eb, true}, {e_below, false}});
  }
  b.face("sliver", sliver, {{e_below, true}, {e_right, true}, {e_under, false}, {e_left, false}});
  b.face("transition round", round3, {{e12, true}, {out.mitre, true}, {e_lower, true}, {e_near, false}, {e_right, false}, {eb, false}});
  b.face("cap", new Geom_Plane(BRep_Tool::Pnt(c0), gp_Dir(x)), {{cap, true}, {cap_wall, false}, {cap_top, true}});
  out.on_plane = {e12, e01, cap_top};
  out.on_tube  = {e10, cap_wall};
  out.on_trans = {e_near, e_under};
  out.on_wall  = {e_lower, out.over};
  out.start  = e4;
  out.leaves = s4;
  out.path.emplace(p4);
  return out;
}
} // namespace

static TopoDS_Shape concave_run(const TopoDS_Shape& part, const TopoDS_Face& top, const std::array<TopoDS_Face, 5>& walls, const std::vector<TopoDS_Face>& beside, double r, double back,
                                BRepTools_History* h)
{
  const occ::handle<Geom_Plane> plane = occ::down_cast<Geom_Plane>(BRep_Tool::Surface(top));
  need(!plane.IsNull(), "a face that is no plane");
  gp_Vec z(plane->Pln().Axis().Direction()); // from the ball to the plane: into the part
  if (!plane->Pln().Direct())
    z.Reverse();
  if (top.Orientation() != TopAbs_REVERSED)
    z.Reverse();
  const TopoDS_Face& wall  = walls[2];
  const auto         given = occ::down_cast<Geom_BSplineSurface>(BRep_Tool::Surface(wall));
  need(!given.IsNull(), "a wall that is no B-spline");
  const auto            on  = run_on_u(given, 0.02);
  std::array<double, 4> box = uv_box(wall);
  Builder               b;
  End                   e0 = corner(b, top, z, walls[0], walls[1], wall, on, box, r, back), e1 = corner(b, top, z, walls[4], walls[3], wall, on, box, r, back);
  // The wall's round in two halves, meeting at the middle of the wall.
  const double mid  = (box[0] + box[1]) / 2;
  auto         half = [&](End& e) {
    const double u0 = e.path->at(e.leaves).u;
    double       s  = e.leaves;
    while ((e.path->at(s).u - mid) * (u0 - mid) > 0)
      s += r;
    return bisect([&](double t) { return e.path->at(t).u - mid; }, s - r, s, "a wall without a middle");
  };
  const double        l0 = half(e0), l1 = half(e1);
  const Path::At      m  = e0.path->at(l0);
  need(m.c.Distance(e1.path->at(l1).c) < 1e-7, "two rounds that don't meet");
  const TopoDS_Vertex a3 = b.vertex(m.c.Translated(z * r)), b5 = b.vertex(m.foot);
  const TopoDS_Edge   tip = b.edge(sampled([&](double t) { return e0.path->on(m, M_PI / 2 + (m.low - M_PI / 2) * t); }, 40), a3, b5);
  std::array<TopoDS_Edge, 2> tops, feet;
  for (int k = 0; k < 2; ++k)
  {
    End&         e = k ? e1 : e0;
    const double l = k ? l1 : l0, s0 = std::min(e.start, 0.0) - r / 150;
    const int    n = std::max(41, (int)(l / r * 6));
    tops[k]        = b.edge(sampled([&](double t) { return t >= 1 ? m.c.Translated(z * r) : e.path->top(l * t); }, n), e.a2, a3);
    feet[k]        = b.edge(sampled([&](double t) { return t >= 1 ? m.foot : e.path->at(e.leaves + (l - e.leaves) * t).foot; }, n), e.b4, b5);
    b.face("wall round", surface_through(n, 41, [&](double u, double v) {
             const Path::At o = u >= 1 ? m : e.path->at(s0 + (l - s0) * u);
             return e.path->on(o, M_PI / 2 + (o.low - M_PI / 2) * v);
           }),
           {{tops[k], true}, {tip, true}, {feet[k], false}, {e.over, false}, {e.mitre, false}});
  }
  // The plane's edges from one corner round to the other: the wall's own, or a sliver's between the wall and the plane.
  std::vector<TopoDS_Edge> edges;
  for (TopExp_Explorer x(top, TopAbs_EDGE); x.More(); x.Next())
    edges.push_back(TopoDS::Edge(x.Current()));
  TopoDS_Vertex at = e0.c2;
  gp_Pnt        p  = BRep_Tool::Pnt(at);
  TopoDS_Edge   last = only_shared(top, walls[1]);
  const gp_Pnt  goal = BRep_Tool::Pnt(e1.c2);
  std::vector<TopoDS_Face> gone;
  for (int k = 0; p.Distance(goal) > 2e-7; ++k)
  {
    need(k < 20, "a wall whose edges don't lead round");
    const auto next = std::find_if(edges.begin(), edges.end(), [&](const TopoDS_Edge& e) {
      return !e.IsSame(last) && (BRep_Tool::Pnt(TopExp::FirstVertex(e)).Distance(p) < 2e-7 || BRep_Tool::Pnt(TopExp::LastVertex(e)).Distance(p) < 2e-7);
    });
    need(next != edges.end(), "a wall whose edges don't lead round");
    last               = *next;
    const gp_Pnt a     = BRep_Tool::Pnt(TopExp::FirstVertex(last));
    p                  = a.Distance(p) < 2e-7 ? BRep_Tool::Pnt(TopExp::LastVertex(last)) : a;
    const TopoDS_Vertex to = p.Distance(goal) < 2e-7 ? e1.c2 : b.vertex(p);
    b.take(last, at, to);
    const auto direct = shared(top, wall);
    if (std::none_of(direct.begin(), direct.end(), [&](const TopoDS_Edge& d) { return d.IsSame(last); }))
    {
      const auto between = std::find_if(beside.begin(), beside.end(), [&](const TopoDS_Face& f) {
        const auto s = shared(top, f);
        return std::any_of(s.begin(), s.end(), [&](const TopoDS_Edge& d) { return d.IsSame(last); });
      });
      need(between != beside.end(), "an edge of the plane's away from the wall");
      b.take(only_shared(*between, wall), at, to);
      gone.push_back(*between);
    }
    at = to;
  }
  // The part's faces without what the rounds cover, the wall run on up to them.
  b.cut_edges();
  std::vector<std::pair<TopoDS_Face, TopoDS_Face>> now; // each face's new one
  const auto replace = [&](const char* what, const TopoDS_Face& f, std::vector<TopoDS_Edge> fresh, const std::vector<TopoDS_Edge>& more = {}, const occ::handle<Geom_Surface>& s = {}) {
    fresh.insert(fresh.end(), more.begin(), more.end());
    now.push_back({f, b.trimmed(what, f, fresh, s)});
  };
  replace("tube", walls[0], e0.on_tube);
  replace("tube", walls[4], e1.on_tube);
  replace("transition", walls[1], e0.on_trans);
  replace("transition", walls[3], e1.on_trans);
  e0.on_wall.insert(e0.on_wall.end(), {feet[0], feet[1]});
  replace("wall", wall, e0.on_wall, e1.on_wall, on);
  e0.on_plane.insert(e0.on_plane.end(), {tops[0], tops[1]});
  replace("plane", top, e0.on_plane, e1.on_plane);
  // Nothing else of the part in the rounds' way: points all over them, a radius apart, lie in the air of the part as it
  // was. (What stands on the plane or the walls there breaks their wires: the caller's check.)
  std::vector<gp_Pnt> points;
  for (const TopoDS_Face& f : b.made)
  {
    const std::array<double, 4> box = uv_box(f);
    const auto                  s   = BRep_Tool::Surface(f);
    const auto at    = [&](double u, double v) { return gp_Pnt2d(box[0] + (box[1] - box[0]) * u, box[2] + (box[3] - box[2]) * v); };
    const auto pnt   = [&](double u, double v) { return s->Value(at(u, v).X(), at(u, v).Y()); };
    const auto steps = [&](const gp_Pnt& p, const gp_Pnt& m, const gp_Pnt& q) { return std::clamp(int(std::ceil((p.Distance(m) + m.Distance(q)) / r)), 3, 400); };
    const int  nu = steps(pnt(0, 0.5), pnt(0.5, 0.5), pnt(1, 0.5)), nv = steps(pnt(0.5, 0), pnt(0.5, 0.5), pnt(0.5, 1));
    BRepTopAdaptor_FClass2d on(f, 1e-9);
    for (int i = 0; i < nu; ++i)
      for (int k = 0; k < nv; ++k)
        if (const double u = (i + 0.5) / nu, v = (k + 0.5) / nv; on.Perform(at(u, v)) == TopAbs_IN)
          points.push_back(pnt(u, v));
  }
  constexpr int     SHARES = 8;
  std::atomic<bool> hit    = false;
  OSD_Parallel::For(0, SHARES, [&](int share) {
    BRepClass3d_SolidClassifier was(part);
    for (size_t i = share; i < points.size() && !hit; i += SHARES)
    {
      was.Perform(points[i], 1e-7);
      if (was.State() == TopAbs_OUT)
        continue;
      // (The patch at the tube dips a few micrometres into the wall that goes there.)
      double off = 1e100;
      for (TopExp_Explorer x(part, TopAbs_SHELL); x.More(); x.Next())
        off = std::min(off, BRepExtrema_DistShapeShape(BRepBuilderAPI_MakeVertex(points[i]).Vertex(), x.Current()).Value());
      if (off > r / 100)
        hit = true;
    }
  });
  need(!hit, "another face in the way");
  TopoDS_Shell shell;
  b.b.MakeShell(shell);
  TopoDS_Solid solid;
  b.b.MakeSolid(solid);
  for (TopExp_Explorer s(part, TopAbs_SHELL); s.More(); s.Next())
  {
    bool ours = false;
    for (TopExp_Explorer f(s.Current(), TopAbs_FACE); f.More(); f.Next())
      ours = ours || f.Current().IsSame(top);
    if (!ours)
    {
      b.b.Add(solid, s.Current());
      continue;
    }
    for (TopExp_Explorer f(s.Current(), TopAbs_FACE); f.More(); f.Next())
    {
      if (std::any_of(gone.begin(), gone.end(), [&](const TopoDS_Face& g) { return g.IsSame(f.Current()); }))
      {
        h->Remove(f.Current());
        continue;
      }
      const auto n = std::find_if(now.begin(), now.end(), [&](const auto& x) { return x.first.IsSame(f.Current()); });
      b.b.Add(shell, n == now.end() ? f.Current() : n->second.Oriented(f.Current().Orientation()));
      if (n != now.end())
        h->AddModified(n->first, n->second);
    }
  }
  // Each round from the plane's edge it runs along (a corner's faces: from the tube's round to its cap).
  std::vector<TopoDS_Edge> halves;
  for (const End* e : {&e0, &e1})
    for (TopExp_Explorer x(wall, TopAbs_EDGE); x.More(); x.Next())
    {
      const TopoDS_Edge& w    = TopoDS::Edge(x.Current());
      const auto         ends = [&](const TopoDS_Vertex& v) { return BRep_Tool::Pnt(v).Distance(BRep_Tool::Pnt(e->c2)) < 2e-7; };
      if ((ends(TopExp::FirstVertex(w)) || ends(TopExp::LastVertex(w))) && std::any_of(edges.begin(), edges.end(), [&](const TopoDS_Edge& t) { return t.IsSame(w); }))
      {
        halves.push_back(w);
        break;
      }
    }
  need(halves.size() == 2, "a wall with no edge at a corner");
  size_t side = 0, half_at = 0;
  for (size_t i = 0; i < b.made.size(); ++i)
  {
    const std::string& what = b.labels[i];
    b.b.Add(shell, b.made[i]);
    if (what == "wall round")
      h->AddGenerated(halves[half_at++], b.made[i]);
    else
      h->AddGenerated(only_shared(top, what == "tube round" || what == "cap" ? walls[side ? 4 : 0] : walls[side ? 3 : 1]), b.made[i]);
    side += what == "cap";
  }
  TopoDS_Shape oriented = shell;
  BOPTools_AlgoTools::OrientFacesOnShell(oriented);
  need(BRep_Tool::IsClosed(oriented), "faces that don't close");
  oriented.Closed(true);
  b.b.Add(solid, oriented);
  need(BRepLib::OrientClosedSolid(solid), "no solid");
  return solid;
}

OpOut op_concave_run(const OcShape& part, const OcShapeList& faces, double r, double back)
{
  require_non_null(part.shape, "part");
  // (On a copy: its edges get curves on the wall run on. The same sub-shapes in the same order.)
  BRepBuilderAPI_Copy       copy(part.shape, true, false);
  std::vector<TopoDS_Face>  f;
  for (const TopoDS_Shape& x : to_vec(faces))
    f.push_back(TopoDS::Face(copy.ModifiedShape(x).Oriented(x.Orientation()))); // (it leaves the orientation out)
  if (f.size() < 6)
    fail_op("concave run: a plane and five walls");
  const occ::handle<BRepTools_History> h = new BRepTools_History;
  const TopoDS_Shape out = concave_run(copy.Shape(), f[0], {f[1], f[2], f[3], f[4], f[5]}, {f.begin() + 6, f.end()}, r, back, h.get());
  if (!BRepCheck_Analyzer(out).IsValid())
    fail_op("concave run: an invalid solid");
  return make_result({copy.Shape()}, out, h.get());
}

} // namespace noshape
