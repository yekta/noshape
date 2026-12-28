// Corner faces of a fillet that runs over smaller corner fillets, made the way
// Parasolid makes them (Onshape G24/G25). A loop of edges filleted with R
// whose corners are cylinders of radius Rc < R leaves, at each corner, a
// face between the two R cylinders, the Rc cylinder and the corner of the
// face the loop bounds. Parasolid's face there is a rolling-ball blend of
// radius Rc between the two R cylinders: the ball's centre runs along the
// intersection of the two cylinders offset inwards by R - Rc (an ellipse),
// each section is a circle of radius Rc normal to it, the face's sides are
// ellipses on the R cylinders and it closes in a point at the corner.
// (Onshape's corner face areas match to 1e-7; the section points of five
// cases to their 1e-4 mm accuracy.) OCCT fills the same corner with a patch
// that sags (3-24 mm³ off on those cases), so after OCCT's fillet the patch is
// replaced: same topology, the face and its two side edges get the exact
// geometry (a rational B-spline: cubic along the spine, the circle arcs as
// exact quadratic sections, like Parasolid's export of the face). Also the
// loop's fillet round a cylinder at an angle to its face (a drafted corner):
// `Rolling`.

#include "internal.hpp"

#include <BRepAdaptor_Curve.hxx>
#include <BRepAdaptor_Surface.hxx>
#include <BRepBuilderAPI_Copy.hxx>
#include <BRepBuilderAPI_MakeEdge.hxx>
#include <BRepBuilderAPI_MakeFace.hxx>
#include <BRepCheck_Analyzer.hxx>
#include <BRepLib.hxx>
#include <BRepTools_ReShape.hxx>
#include <BRep_Builder.hxx>
#include <BRep_Tool.hxx>
#include <ElCLib.hxx>
#include <Geom2d_Line.hxx>
#include <ShapeAnalysis_Surface.hxx>
#include <GeomAPI.hxx>
#include <GeomAPI_ExtremaCurveCurve.hxx>
#include <GeomAPI_Interpolate.hxx>
#include <GeomAPI_ProjectPointOnCurve.hxx>
#include <Geom_BoundedCurve.hxx>
#include <Geom_Circle.hxx>
#include <Geom_Plane.hxx>
#include <Geom_SphericalSurface.hxx>
#include <GeomLib.hxx>
#include <Precision.hxx>
#include <Geom_BSplineCurve.hxx>
#include <Geom_BSplineSurface.hxx>
#include <ShapeFix_Edge.hxx>
#include <TopExp_Explorer.hxx>
#include <TopoDS_Iterator.hxx>
#include <gp_Lin2d.hxx>
#include <gp_Cylinder.hxx>
#include <gp_Lin.hxx>

#include <math_Gauss.hxx>
#include <math_Matrix.hxx>

#include <algorithm>
#include <array>
#include <cmath>

namespace noshape {

namespace {

struct Cyl
{
  gp_Ax1      axis;
  double      radius = 0;
  TopoDS_Face face;
};

bool cylinder_of(const TopoDS_Face& f, Cyl& c)
{
  BRepAdaptor_Surface a(f, false);
  if (a.GetType() != GeomAbs_Cylinder)
    return false;
  c.axis   = a.Cylinder().Axis();
  c.radius = a.Cylinder().Radius();
  c.face   = f;
  return true;
}

// The corner: the R cylinders' axes meet at q; the Rc cylinder's axis is
// l0 from q along b (in the axes' plane), n is normal to that plane towards
// the corner's point.
struct Corner
{
  gp_Pnt q;
  gp_Vec b, n;
  double l0 = 0, R = 0, Rc = 0;
  // Where the spine starts: 0 when the Rc cylinder is square to the R axes, else where its slanted axis meets the
  // spine (a drafted block's corners, live 1831).
  double th0 = 0;
  Cyl    c1, c2;

  gp_Pnt spine(double th) const { return q.Translated(b * (l0 * std::cos(th)) + n * ((R - Rc) * std::sin(th))); }
  // Unit normal of cylinder c at the ball centre s (from its axis).
  static gp_Vec contact(const Cyl& c, const gp_Pnt& s)
  {
    const gp_Vec d(c.axis.Direction()), as(c.axis.Location(), s);
    return (as - d * as.Dot(d)).Normalized();
  }
};

// The section at spine angle th: its end points on the two cylinders, its
// middle (arc midpoint), the middle control point and the weight (cos of
// half the arc).
struct Section
{
  gp_Pnt a, c, mid, m;
  double w = 1;
};

// The ball's section about centre s, radius r, from its contact along u1 to its contact along u2.
Section section_between(const gp_Pnt& s, const gp_Vec& u1, const gp_Vec& u2, double r)
{
  Section x;
  x.a              = s.Translated(u1 * r);
  x.c              = s.Translated(u2 * r);
  x.w              = std::sqrt(std::max(0.0, (1 + std::max(-1.0, std::min(1.0, u1.Dot(u2)))) / 2));
  const gp_Vec bis = u1 + u2;
  if (bis.Magnitude() < 1e-12 || x.w < 1e-9)
  {
    x.mid = x.m = x.a;
    return x;
  }
  x.mid = s.Translated(bis.Normalized() * r);
  x.m   = s.Translated(bis.Normalized() * (r / x.w));
  return x;
}

Section section_at(const Corner& k, double th)
{
  const gp_Pnt s = k.spine(th);
  return section_between(s, Corner::contact(k.c1, s), Corner::contact(k.c2, s), k.Rc);
}

// The face as a rational B-spline over [t0, t1] (along the spine) x [0, 1] (the section's arc, from its first contact
// to its second) through n + 1 exact sections; null if it strays more than `tol` from the exact sections between them.
template <class At> occ::handle<Geom_BSplineSurface> blend_surface(const At& section, double t0, double t1, int n, double tol)
{
  occ::handle<NCollection_HArray1<gp_Pnt>> p0 = new NCollection_HArray1<gp_Pnt>(1, n + 1), p1 = new NCollection_HArray1<gp_Pnt>(1, n + 1),
                                           p2 = new NCollection_HArray1<gp_Pnt>(1, n + 1), pw = new NCollection_HArray1<gp_Pnt>(1, n + 1);
  occ::handle<NCollection_HArray1<double>> t = new NCollection_HArray1<double>(1, n + 1);
  for (int i = 0; i <= n; ++i)
  {
    const double  th = t0 + (t1 - t0) * i / n;
    const Section x  = section(th);
    t->SetValue(i + 1, th);
    p0->SetValue(i + 1, x.a);
    p1->SetValue(i + 1, gp_Pnt(x.m.XYZ() * x.w)); // homogeneous
    p2->SetValue(i + 1, x.c);
    pw->SetValue(i + 1, gp_Pnt(x.w, 0, 0));
  }
  auto interpolate = [&t](const occ::handle<NCollection_HArray1<gp_Pnt>>& p) {
    GeomAPI_Interpolate in(p, t, false, 1e-15);
    in.Perform();
    return in.IsDone() ? in.Curve() : occ::handle<Geom_BSplineCurve>();
  };
  const auto c0 = interpolate(p0), c1 = interpolate(p1), c2 = interpolate(p2), cw = interpolate(pw);
  if (c0.IsNull() || c1.IsNull() || c2.IsNull() || cw.IsNull() || c0->NbPoles() != cw->NbPoles() || c1->NbPoles() != cw->NbPoles() ||
      c2->NbPoles() != cw->NbPoles())
    return {};
  const int                  nu = c0->NbPoles();
  NCollection_Array2<gp_Pnt> poles(1, nu, 1, 3);
  NCollection_Array2<double> weights(1, nu, 1, 3);
  for (int i = 1; i <= nu; ++i)
  {
    const double w = cw->Pole(i).X();
    if (!(w > 1e-6))
      return {};
    poles(i, 1)   = c0->Pole(i);
    poles(i, 2)   = gp_Pnt(c1->Pole(i).XYZ() / w);
    poles(i, 3)   = c2->Pole(i);
    weights(i, 1) = weights(i, 3) = 1;
    weights(i, 2) = w;
  }
  NCollection_Array1<double> vk(1, 2);
  NCollection_Array1<int>    vm(1, 2);
  vk(1) = 0, vk(2) = 1, vm(1) = vm(2) = 3;
  occ::handle<Geom_BSplineSurface> surf = new Geom_BSplineSurface(poles, weights, c0->Knots(), vk, c0->Multiplicities(), vm, 3, 2);
  for (int i = 0; i < n; ++i)
  {
    const double  th = t0 + (t1 - t0) * (i + 0.5) / n;
    const Section x  = section(th);
    if (surf->Value(th, 0).Distance(x.a) > tol || surf->Value(th, 1).Distance(x.c) > tol || surf->Value(th, 0.5).Distance(x.mid) > tol)
      return {};
  }
  return surf;
}

// e's curve on a cylinder, moved by whole turns to where old's lies.
void same_turn(const TopoDS_Edge& e, const TopoDS_Edge& old, const TopoDS_Face& on, double tol)
{
  if (BRepAdaptor_Surface(on, false).GetType() != GeomAbs_Cylinder)
    return;
  double     f, l, of, ol;
  const auto c = BRep_Tool::CurveOnSurface(e, on, f, l), oc = BRep_Tool::CurveOnSurface(old, on, of, ol);
  if (c.IsNull() || oc.IsNull())
    return;
  const double turns = std::round((oc->Value((of + ol) / 2).X() - c->Value((f + l) / 2).X()) / (2 * M_PI));
  if (turns != 0)
    BRep_Builder().UpdateEdge(e, occ::down_cast<Geom2d_Curve>(c->Translated(gp_Vec2d(turns * 2 * M_PI, 0))), on, tol);
}

// F as a ball at rest: three edges, all on cylinders of one radius whose axes meet, F's corners where the ball touches
// between them (a corner as round as the edge, its walls leaning: OCCT rolls a patch there that sags). The sphere's face.
TopoDS_Face resting_ball(const TopoDS_Face& F, const ShapeAncMap& e2f, double tol, double etol)
{
  if (BRepAdaptor_Surface(F, false).GetType() != GeomAbs_BSplineSurface)
    return {};
  std::vector<Cyl> cyls;
  for (TopExp_Explorer ee(F, TopAbs_EDGE); ee.More(); ee.Next())
  {
    if (BRep_Tool::Degenerated(TopoDS::Edge(ee.Current())))
      continue;
    for (const TopoDS_Shape& g : e2f.FindFromKey(ee.Current()))
      if (!g.IsSame(F))
      {
        cyls.emplace_back();
        if (!cylinder_of(TopoDS::Face(g), cyls.back()))
          return {};
      }
  }
  if (cyls.size() != 3)
    return {};
  const double R = cyls[0].radius;
  const gp_Vec d0(cyls[0].axis.Direction()), d1(cyls[1].axis.Direction()), w(cyls[1].axis.Location(), cyls[0].axis.Location());
  const double b = d0.Dot(d1), den = 1 - b * b;
  if (den < 1e-6)
    return {};
  const gp_Pnt q = cyls[0].axis.Location().Translated(d0 * ((b * d1.Dot(w) - d0.Dot(w)) / den));
  for (const Cyl& c : cyls)
    if (std::abs(c.radius - R) > tol || gp_Lin(c.axis).Distance(q) > tol)
      return {};
  // Corner i lies between cylinders i and i + 1, square to both axes, on F's side.
  std::array<gp_Vec, 3> to;
  gp_Vec                middle(0, 0, 0);
  for (int i = 0; i < 3; ++i)
  {
    to[i] = gp_Vec(cyls[i].axis.Direction()).Crossed(gp_Vec(cyls[(i + 1) % 3].axis.Direction()));
    if (to[i].Magnitude() < 1e-3)
      return {};
    to[i].Normalize();
    bool found = false;
    for (TopExp_Explorer ev(F, TopAbs_VERTEX); ev.More() && !found; ev.Next())
      for (double sign : {1.0, -1.0})
        if (!found && q.Translated(to[i] * (sign * R)).Distance(BRep_Tool::Pnt(TopoDS::Vertex(ev.Current()))) < tol * 10)
          to[i] *= sign, found = true;
    if (!found)
      return {};
    middle += to[i];
  }
  if (to[0].Crossed(to[1]).Dot(to[2]) < 0)
    std::swap(to[0], to[2]);
  const double turn = to[0].Crossed(to[1]).Dot(to[2]);
  if (turn < 1e-3)
    return {};
  const gp_Vec  side = to[0] - middle * (to[0].Dot(middle) / middle.SquareMagnitude());
  BRep_Builder  bb;
  TopoDS_Vertex v[3];
  for (int i = 0; i < 3; ++i)
    bb.MakeVertex(v[i], q.Translated(to[i] * R), etol);
  TopoDS_Face nf;
  bb.MakeFace(nf, new Geom_SphericalSurface(gp_Ax3(q, gp_Dir(side), gp_Dir(-middle)), R), etol);
  TopoDS_Wire wire;
  bb.MakeWire(wire);
  for (int i = 0; i < 3; ++i)
  {
    const gp_Vec &          x = to[i], &y = to[(i + 1) % 3];
    BRepBuilderAPI_MakeEdge me(new Geom_Circle(gp_Ax2(q, gp_Dir(x.Crossed(y)), gp_Dir(x)), R), v[i], v[(i + 1) % 3], 0, x.Angle(y));
    if (!me.IsDone())
      return {};
    TopoDS_Edge e = me.Edge();
    ShapeFix_Edge().FixAddPCurve(e, nf, false, etol);
    bb.SameParameter(e, false);
    BRepLib::SameParameter(e, etol);
    bb.Add(wire, e);
  }
  wire.Closed(true);
  bb.Add(nf, wire);
  return nf;
}

// F's corner, if F is such a corner face: three edges, on two cylinders of one
// radius R whose axes meet and on a cylinder of radius Rc < R normal to
// their plane, with the vertices where the rolling ball puts them.
bool corner_of(const TopoDS_Face& F, const ShapeAncMap& e2f, double tol, Corner& k)
{
  {
    BRepAdaptor_Surface a(F, false);
    if (a.GetType() == GeomAbs_Plane || a.GetType() == GeomAbs_Cylinder || a.GetType() == GeomAbs_Cone || a.GetType() == GeomAbs_Sphere ||
        a.GetType() == GeomAbs_Torus)
      return false;
  }
  std::vector<Cyl> cyls;
  int              edges = 0;
  for (TopExp_Explorer ee(F, TopAbs_EDGE); ee.More(); ee.Next())
  {
    const TopoDS_Edge& e = TopoDS::Edge(ee.Current());
    if (BRep_Tool::Degenerated(e))
      continue;
    ++edges;
    for (const TopoDS_Shape& g : e2f.FindFromKey(e))
    {
      Cyl c;
      if (!g.IsSame(F) && cylinder_of(TopoDS::Face(g), c))
        cyls.push_back(c);
    }
  }
  if (edges != 3 || cyls.size() != 3)
    return false;
  // The two of equal radius, and the smaller one.
  int small = -1;
  for (int i = 0; i < 3; ++i)
  {
    const Cyl &x = cyls[(i + 1) % 3], &y = cyls[(i + 2) % 3];
    if (std::abs(x.radius - y.radius) < tol && cyls[i].radius < x.radius - tol)
      small = i;
  }
  if (small < 0)
    return false;
  k.c1 = cyls[(small + 1) % 3];
  k.c2 = cyls[(small + 2) % 3];
  k.R  = k.c1.radius;
  k.Rc = cyls[small].radius;
  const gp_Vec d1(k.c1.axis.Direction()), d2(k.c2.axis.Direction());
  gp_Vec       n = d1.Crossed(d2);
  if (n.Magnitude() < 1e-6)
    return false;
  n.Normalize();
  // Where the axes meet.
  const gp_Vec w0(k.c2.axis.Location(), k.c1.axis.Location());
  const double bb = d1.Dot(d2), dd = d1.Dot(w0), ee = d2.Dot(w0), den = 1 - bb * bb;
  k.q             = k.c1.axis.Location().Translated(d1 * ((bb * ee - dd) / den));
  if (gp_Lin(k.c2.axis).Distance(k.q) > tol)
    return false;
  const Cyl& cc = cyls[small];
  // b: from q towards the Rc axis, in the axes' plane; the spine's half-width there l0 (R - Rc from both R axes).
  const gp_Vec dl(cc.axis.Direction());
  gp_Vec       ql(k.q, cc.axis.Location());
  ql -= dl * ql.Dot(dl);
  const gp_Vec inplane = ql - n * ql.Dot(n);
  if (inplane.Magnitude() < tol)
    return false;
  k.b               = inplane.Normalized();
  const double sin1 = k.b.Crossed(d1).Magnitude(), sin2 = k.b.Crossed(d2).Magnitude();
  if (sin1 < 1e-6 || std::abs(sin1 - sin2) > 1e-7)
    return false;
  k.l0 = (k.R - k.Rc) / sin1;
  // The Rc axis lies in the plane of b and n (the bisector); where it meets the spine (u / l0)² + (v / (R - Rc))² = 1.
  const gp_Vec side = k.b.Crossed(n);
  const gp_Vec qp(k.q, cc.axis.Location());
  if (std::abs(dl.Dot(side)) > 1e-7 || std::abs(qp.Dot(side)) > tol)
    return false;
  // (In units of R - Rc.)
  const double h = k.R - k.Rc, L = k.l0 / h, u0 = qp.Dot(k.b) / h, v0 = qp.Dot(n) / h, du = dl.Dot(k.b), dv = dl.Dot(n);
  const double qa = du * du / (L * L) + dv * dv, qb = 2 * (u0 * du / (L * L) + v0 * dv), qc = u0 * u0 / (L * L) + v0 * v0 - 1,
               disc = qb * qb - 4 * qa * qc;
  // (Square to the axes the line touches the spine at 0: a double root, rounding may make it slightly negative.)
  if (disc < -1e-4 || qa < 1e-12)
    return false;
  std::vector<double> starts;
  for (double sgn : {-1.0, 1.0})
  {
    const double t = (-qb + sgn * std::sqrt(std::max(0.0, disc))) / (2 * qa);
    starts.push_back(std::atan2(v0 + t * dv, (u0 + t * du) / L));
  }
  // n towards the face's point; F's vertices where the ball puts them.
  std::vector<gp_Pnt> vs;
  for (TopExp_Explorer ev(F, TopAbs_VERTEX); ev.More(); ev.Next())
  {
    const gp_Pnt p = BRep_Tool::Pnt(TopoDS::Vertex(ev.Current()));
    bool         dup = false;
    for (const gp_Pnt& v : vs)
      dup = dup || v.Distance(p) < tol;
    if (!dup)
      vs.push_back(p);
  }
  if (vs.size() != 3)
    return false;
  for (int sign : {1, -1})
    for (double th : starts)
    {
      // (The other side of the plane: the spine angle mirrored.)
      k.n             = n * sign;
      k.th0           = sign * th;
      const Section b = section_at(k, k.th0), t = section_at(k, M_PI / 2);
      int           found = 0;
      for (const gp_Pnt& want : {b.a, b.c, t.a})
        for (const gp_Pnt& v : vs)
          found += v.Distance(want) < tol * 10;
      if (found == 3 && k.th0 < M_PI / 2 - 1e-6 && k.th0 > -M_PI / 4)
        return true;
    }
  return false;
}

// The same face where the neighbours aren't two equal cylinders (a round of varying radius along a loop): the ball of the
// corner cylinder's radius Rc touching both rounds, found numerically, from the end of the corner cylinder to the point
// where the two rounds run out on the loop's face (there both have that face's normal). The spine's angle is taken
// about q as Corner's.
struct Rolled
{
  BRepAdaptor_Surface a, b;
  double              rc = 0; // signed: the ball's centre is a contact minus rc times the face's outward normal
  double              sa = 1, sb = 1;
  gp_Pnt              q;
  gp_Vec              x, y; // the spine about q: q + x cos th + y sin th for a flat one
  static constexpr int                   N = 64;
  std::vector<std::array<double, 4>> seeds;

  struct At
  {
    gp_Pnt p;
    gp_Vec du, dv, n, nu, nv;
  };
  static bool eval(const BRepAdaptor_Surface& f, double sign, double u, double v, At& e)
  {
    gp_Vec uu, vv, uv;
    f.D2(u, v, e.p, e.du, e.dv, uu, vv, uv);
    const gp_Vec m = e.du.Crossed(e.dv);
    const double l = m.Magnitude();
    if (!(l > 1e-300))
      return false;
    e.n       = m * (sign / l);
    auto part = [&](const gp_Vec& d) { return d * (sign / l) - e.n * (e.n.Dot(d) * sign / l); };
    e.nu      = part(uu.Crossed(e.dv) + e.du.Crossed(uv));
    e.nv      = part(uv.Crossed(e.dv) + e.du.Crossed(vv));
    return true;
  }
  // The contacts at spine angle th, from the guess in `w` (Newton).
  bool solve(double th, std::array<double, 4>& w) const
  {
    const double xx = x.SquareMagnitude(), yy = y.SquareMagnitude();
    const gp_Vec plane = y * (std::cos(th) / yy) - x * (std::sin(th) / xx);
    for (int it = 0; it < 30; ++it)
    {
      At e, f;
      if (!eval(a, sa, w[0], w[1], e) || !eval(b, sb, w[2], w[3], f))
        return false;
      const gp_Pnt s   = e.p.Translated(e.n * -rc);
      const gp_Vec gap(f.p.Translated(f.n * -rc), s), cu = e.du - e.nu * rc, cv = e.dv - e.nv * rc, du = f.nu * rc - f.du, dv = f.nv * rc - f.dv;
      math_Matrix  m(1, 4, 1, 4);
      math_Vector  r(1, 4), d(1, 4);
      const gp_Vec col[4] = {cu, cv, du, dv};
      const double size   = std::abs(rc);
      for (int j = 0; j < 4; ++j)
      {
        for (int i = 0; i < 3; ++i)
          m(i + 1, j + 1) = col[j].Coord(i + 1) / size;
        m(4, j + 1) = j < 2 ? plane.Dot(col[j]) : 0;
      }
      for (int i = 0; i < 3; ++i)
        r(i + 1) = -gap.Coord(i + 1) / size;
      r(4) = -plane.Dot(gp_Vec(q, s));
      math_Gauss g(m, 1e-30);
      if (!g.IsDone())
        return false;
      g.Solve(r, d);
      for (int j = 0; j < 4; ++j)
        w[j] += d(j + 1);
      const double step = (e.du * d(1) + e.dv * d(2)).Magnitude() + (f.du * d(3) + f.dv * d(4)).Magnitude();
      if (!(step < 1e3 * size))
        return false;
      // (Close to the point where the rounds meet the ball's place along them is only good to the last digits' noise.)
      if (step < (it < 12 ? 1e-10 : 1e-7) * size)
        return true;
    }
    return false;
  }
  bool section(double th, Section& out) const
  {
    const double          at = std::max(0.0, std::min((double)N, th / (M_PI / 2) * N));
    const int             i  = std::min(N - 1, (int)at);
    std::array<double, 4> w;
    for (int j = 0; j < 4; ++j)
      w[j] = seeds[i][j] + (seeds[i + 1][j] - seeds[i][j]) * (at - i);
    At e, f;
    if ((th < M_PI / 2 - 1e-9 && !solve(th, w)) || !eval(a, sa, w[0], w[1], e) || !eval(b, sb, w[2], w[3], f))
      return false;
    const gp_Pnt s = e.p.Translated(e.n * -rc);
    out            = th < M_PI / 2 - 1e-9 ? section_between(s, e.n * (rc > 0 ? 1 : -1), f.n * (rc > 0 ? 1 : -1), std::abs(rc))
                                          : section_between(s, e.n * (rc > 0 ? 1 : -1), e.n * (rc > 0 ? 1 : -1), std::abs(rc));
    return true;
  }
};

// F as such a corner: three edges, one on a cylinder that ends in it, the other two on rounds with one normal where they
// meet and the cylinder's normals where it ends.
bool rolled_of(const TopoDS_Face& F, const ShapeAncMap& e2f, double tol, Rolled& k)
{
  if (BRepAdaptor_Surface(F, false).GetType() != GeomAbs_BSplineSurface)
    return false;
  std::vector<std::pair<TopoDS_Edge, TopoDS_Face>> sides;
  for (TopExp_Explorer ee(F, TopAbs_EDGE); ee.More(); ee.Next())
  {
    const TopoDS_Edge& e = TopoDS::Edge(ee.Current());
    if (BRep_Tool::Degenerated(e))
      continue;
    for (const TopoDS_Shape& g : e2f.FindFromKey(e))
      if (!g.IsSame(F))
        sides.emplace_back(e, TopoDS::Face(g));
  }
  if (sides.size() != 3)
    return false;
  auto normal = [](const BRepAdaptor_Surface& s, const TopoDS_Face& f, const gp_Pnt2d& uv, double& sign, Rolled::At& e) {
    sign = f.Orientation() == TopAbs_REVERSED ? -1 : 1;
    return Rolled::eval(s, sign, uv.X(), uv.Y(), e);
  };
  // The corner's cylinder is the smallest: only its ball fits between the other two.
  std::vector<std::pair<double, int>> cyls;
  for (int c = 0; c < 3; ++c)
    if (Cyl x; cylinder_of(sides[c].second, x))
      cyls.emplace_back(x.radius, c);
  if (cyls.empty())
    return false;
  const int c = std::min_element(cyls.begin(), cyls.end())->second;
  Cyl       cyl;
  cylinder_of(sides[c].second, cyl);
  const auto &     A = sides[(c + 1) % 3], &B = sides[(c + 2) % 3];
  TopoDS_Vertex    va, vb, t;
  if (A.second.IsSame(B.second) || !TopExp::CommonVertex(sides[c].first, A.first, va) || !TopExp::CommonVertex(sides[c].first, B.first, vb) ||
      !TopExp::CommonVertex(A.first, B.first, t))
    return false;
  k.a = BRepAdaptor_Surface(A.second, false);
  k.b = BRepAdaptor_Surface(B.second, false);
  const gp_Pnt2d a0 = BRep_Tool::Parameters(va, A.second), a1 = BRep_Tool::Parameters(t, A.second), b0 = BRep_Tool::Parameters(vb, B.second),
                 b1 = BRep_Tool::Parameters(t, B.second);
  Rolled::At ea, eb, ta, tb;
  if (!normal(k.a, A.second, a0, k.sa, ea) || !normal(k.b, B.second, b0, k.sb, eb) || !normal(k.a, A.second, a1, k.sa, ta) ||
      !normal(k.b, B.second, b1, k.sb, tb))
    return false;
  const gp_Vec d(cyl.axis.Direction()), am(cyl.axis.Location(), ea.p), bm(cyl.axis.Location(), eb.p);
  const gp_Vec ra = am - d * am.Dot(d), rb = bm - d * bm.Dot(d);
  k.rc = ra.Dot(ea.n) > 0 ? cyl.radius : -cyl.radius;
  const double slack = 1e-3, size = cyl.radius; // the rounds' fitted normals
  if (std::getenv("NOSHAPE_VB_DEBUG"))
    std::fprintf(stderr, "rolled corner: rc %.6g, normals off %.3g %.3g, at the point %.3g, apart %.3g, tol %.3g\n", k.rc, (ra / k.rc - ea.n).Magnitude(),
                 (rb / k.rc - eb.n).Magnitude(), (ta.n - tb.n).Magnitude(), ta.p.Distance(tb.p), tol);
  if ((ra / k.rc - ea.n).Magnitude() > slack || (rb / k.rc - eb.n).Magnitude() > slack || (ta.n - tb.n).Magnitude() > slack ||
      ta.p.Distance(tb.p) > tol * 10)
    return false;
  const gp_Pnt c0 = cyl.axis.Location().Translated(d * (0.5 * (am.Dot(d) + bm.Dot(d)))), c1 = ta.p.Translated(ta.n * -k.rc);
  const gp_Vec up(c0, c1);
  k.y = ta.n * up.Dot(ta.n);
  k.x = k.y - up;
  k.q = c1.Translated(k.y * -1);
  if (k.y.Magnitude() < slack * size || k.x.Magnitude() < slack * size)
    return false;
  k.seeds.assign(1, {a0.X(), a0.Y(), b0.X(), b0.Y()});
  bool ok = k.solve(0, k.seeds[0]);
  for (int i = 1; i < Rolled::N && ok; ++i)
  {
    std::array<double, 4> w = k.seeds.back();
    if (i > 1)
      for (int j = 0; j < 4; ++j)
        w[j] += w[j] - k.seeds[i - 2][j];
    ok = k.solve(M_PI / 2 * i / Rolled::N, w);
    k.seeds.push_back(w);
  }
  k.seeds.push_back({a1.X(), a1.Y(), b1.X(), b1.Y()});
  if (std::getenv("NOSHAPE_VB_DEBUG"))
    std::fprintf(stderr, "rolled corner: Rc %.9g, solved %d of %d\n", k.rc, (int)k.seeds.size() - 1, Rolled::N);
  return ok;
}

// Endpoints of an edge, first to last.
std::pair<gp_Pnt, gp_Pnt> ends(const TopoDS_Edge& e)
{
  return {BRep_Tool::Pnt(TopExp::FirstVertex(e)), BRep_Tool::Pnt(TopExp::LastVertex(e))};
}

// A fillet R along a planar face P's loop where the loop runs round a cylinder S at an angle to P (a drafted block's
// slanted corner round under its top loop, live 1686 (c)): Parasolid's face there is the R ball rolling on P and S,
// its centre on the ellipse where their offsets meet; four-sided: the end arcs of the loop's cylinders on either side,
// an ellipse on P, a curve on S. OCCT leaves two patches meeting in a degenerated edge whose vertex lies off P (0.9 mm
// on 1686 (c)); they become that one face.
struct Rolling
{
  gp_Pnt o;     // on S's axis
  gp_Vec x, y;  // square to the axis, x towards the first end's centre
  gp_Vec d, np; // S's axis, P's outward normal
  double rs = 0, R = 0, D = 0, sweep = 0;
  double sp = 1, ss = 1; // +1: the ball inside the part (a convex edge), -1 in the air; S's normal from its axis or to it

  gp_Pnt centre(double phi) const
  {
    const gp_Vec radial = x * std::cos(phi) + y * std::sin(phi);
    const gp_Pnt q      = o.Translated(radial * rs);
    return q.Translated(d * ((D - np.Dot(gp_Vec(q.XYZ()))) / np.Dot(d)));
  }
  // At t in [0, 1] along the spine: from the contact on P to the contact on S.
  Section section(double t) const
  {
    const double phi    = sweep * t;
    const gp_Vec radial = x * std::cos(phi) + y * std::sin(phi);
    return section_between(centre(phi), np * sp, radial * (sp * ss), R);
  }
};

// A face's outward normal at the middle of its parameter range.
gp_Vec outward(const TopoDS_Face& f)
{
  BRepAdaptor_Surface a(f);
  gp_Pnt              p;
  gp_Vec              du, dv;
  a.D1(0.5 * (a.FirstUParameter() + a.LastUParameter()), 0.5 * (a.FirstVParameter() + a.LastVParameter()), p, du, dv);
  gp_Vec n = du.Crossed(dv);
  if (n.Magnitude() < 1e-300)
    return n;
  n.Normalize();
  return f.Orientation() == TopAbs_REVERSED ? -n : n;
}

// The two patches about the degenerated edge `dg` and what bounds them: f1's and f2's edges with the end cylinder
// beside it (c), with P (p) and with S (s).
struct RollPair
{
  Rolling     k;
  TopoDS_Face f1, f2, p, s, c1, c2;
  TopoDS_Edge e1c, e2c, e1p, e2p, e1s, e2s;
  TopoDS_Vertex mid;
};

bool rolling_pair(const TopoDS_Edge& dg, const ShapeAncMap& e2f, double tol, RollPair& r)
{
  auto no = [](const char* why) {
    if (std::getenv("NOSHAPE_VB_DEBUG"))
      std::fprintf(stderr, "rolling corner: %s\n", why);
    return false;
  };
  std::vector<TopoDS_Face> fs;
  for (const TopoDS_Shape& g : e2f.FindFromKey(dg))
    if (std::none_of(fs.begin(), fs.end(), [&](const TopoDS_Face& f) { return f.IsSame(g); }))
      fs.push_back(TopoDS::Face(g));
  if (fs.size() != 2)
    return no("not two faces");
  r.f1  = fs[0];
  r.f2  = fs[1];
  r.mid = TopExp::FirstVertex(dg);
  auto elementary = [](const TopoDS_Face& f) {
    const GeomAbs_SurfaceType t = BRepAdaptor_Surface(f, false).GetType();
    return t == GeomAbs_Plane || t == GeomAbs_Cylinder || t == GeomAbs_Cone || t == GeomAbs_Sphere || t == GeomAbs_Torus;
  };
  if (elementary(r.f1) || elementary(r.f2))
    return no("an elementary face");
  // Each patch's edges and the faces across them.
  auto across = [&](const TopoDS_Face& f) {
    std::vector<std::pair<TopoDS_Edge, TopoDS_Face>> out;
    for (TopExp_Explorer ee(f, TopAbs_EDGE); ee.More(); ee.Next())
    {
      const TopoDS_Edge& e = TopoDS::Edge(ee.Current());
      if (BRep_Tool::Degenerated(e) || std::any_of(out.begin(), out.end(), [&](const auto& x) { return x.first.IsSame(e); }))
        continue;
      TopoDS_Face nb;
      for (const TopoDS_Shape& g : e2f.FindFromKey(e))
        if (!g.IsSame(f))
          nb = TopoDS::Face(g);
      out.emplace_back(e, nb);
    }
    return out;
  };
  const auto a1 = across(r.f1), a2 = across(r.f2);
  if (a1.size() != 3 || a2.size() != 3)
    return no("not three edges each");
  auto in = [](const std::vector<std::pair<TopoDS_Edge, TopoDS_Face>>& a, const TopoDS_Face& f) {
    return std::any_of(a.begin(), a.end(), [&](const auto& x) { return !x.second.IsNull() && x.second.IsSame(f); });
  };
  auto sort = [&](const std::vector<std::pair<TopoDS_Edge, TopoDS_Face>>& a, const std::vector<std::pair<TopoDS_Edge, TopoDS_Face>>& other,
                  TopoDS_Edge& ec, TopoDS_Edge& ep, TopoDS_Edge& es, TopoDS_Face& c) {
    for (const auto& [e, nb] : a)
    {
      if (nb.IsNull())
        return false;
      const GeomAbs_SurfaceType t = BRepAdaptor_Surface(nb, false).GetType();
      if (t == GeomAbs_Plane && in(other, nb))
        ep = e, r.p = nb;
      else if (t == GeomAbs_Cylinder && in(other, nb))
        es = e, r.s = nb;
      else if (t == GeomAbs_Cylinder)
        ec = e, c = nb;
    }
    return !ec.IsNull() && !ep.IsNull() && !es.IsNull();
  };
  if (!sort(a1, a2, r.e1c, r.e1p, r.e1s, r.c1) || !sort(a2, a1, r.e2c, r.e2p, r.e2s, r.c2))
    return no("not a plane, a shared cylinder and an end cylinder");
  Cyl c1, c2, s;
  if (!cylinder_of(r.c1, c1) || !cylinder_of(r.c2, c2) || !cylinder_of(r.s, s) || std::abs(c1.radius - c2.radius) > tol)
    return no("end radii");
  Rolling& k = r.k;
  k.R        = c1.radius;
  k.np       = outward(r.p);
  if (k.np.Magnitude() < 0.5)
    return false;
  const double p0 = k.np.Dot(gp_Vec(BRepAdaptor_Surface(r.p, false).Plane().Location().XYZ()));
  k.d             = gp_Vec(s.axis.Direction());
  k.o = s.axis.Location();
  if (std::abs(k.np.Dot(k.d)) < 1e-3)
    return no("S along P");
  auto radial = [&](const gp_Pnt& q) {
    const gp_Vec oq(k.o, q);
    return oq - k.d * oq.Dot(k.d);
  };
  {
    BRepAdaptor_Surface sa(r.s);
    const gp_Pnt        q = sa.Value(0.5 * (sa.FirstUParameter() + sa.LastUParameter()), 0.5 * (sa.FirstVParameter() + sa.LastVParameter()));
    k.ss                  = outward(r.s).Dot(radial(q)) > 0 ? 1 : -1;
  }
  // The ball's centres at the ends: on the end cylinders' axes, under their end arcs.
  auto centre_of = [](const TopoDS_Edge& arc, const Cyl& c) {
    BRepAdaptor_Curve ac(arc);
    const gp_Pnt      m = ac.Value(0.5 * (ac.FirstParameter() + ac.LastParameter()));
    const gp_Vec      d(c.axis.Direction()), am(c.axis.Location(), m);
    return c.axis.Location().Translated(d * am.Dot(d));
  };
  const gp_Pnt q0 = centre_of(r.e1c, c1), q1 = centre_of(r.e2c, c2);
  k.sp            = k.np.Dot(gp_Vec(q0.XYZ())) < p0 ? 1 : -1;
  k.D             = p0 - k.sp * k.R;
  k.rs            = s.radius - k.sp * k.ss * k.R;
  if (!(k.rs > 0))
    return no("S's offset");
  const gp_Vec r0 = radial(q0), r1 = radial(q1);
  if (std::abs(r0.Magnitude() - k.rs) > tol || std::abs(r1.Magnitude() - k.rs) > tol)
  {
    if (std::getenv("NOSHAPE_VB_DEBUG"))
      std::fprintf(stderr, "rolling corner: ends %.9g %.9g, spine radius %.9g\n", r0.Magnitude(), r1.Magnitude(), k.rs);
    return no("the ends off the spine's cylinder");
  }
  // The exact ends: where the wall beside each end cylinder is tangent to S, the radial square to S's axis and to
  // that cylinder's (OCCT's end arcs are fitted).
  auto tangent = [&](const Cyl& c, const gp_Vec& like) {
    gp_Vec n = k.d.Crossed(gp_Vec(c.axis.Direction()));
    if (n.Magnitude() < 1e-9)
      return like.Normalized();
    n.Normalize();
    return n.Dot(like) < 0 ? -n : n;
  };
  const gp_Vec n0 = tangent(c1, r0), n1 = tangent(c2, r1);
  k.x             = n0;
  k.y             = k.d.Crossed(k.x);
  k.sweep         = std::atan2(n1.Dot(k.y), n1.Dot(k.x));
  if (std::getenv("NOSHAPE_VB_DEBUG"))
    std::fprintf(stderr, "rolling corner: OCCT's ends %.3g / %.3g off (tol %.3g)\n", k.centre(0).Distance(q0), k.centre(k.sweep).Distance(q1), tol);
  if (std::abs(k.sweep) < 1e-6 || k.centre(0).Distance(q0) > tol || k.centre(k.sweep).Distance(q1) > tol)
  {
    if (std::getenv("NOSHAPE_VB_DEBUG"))
      std::fprintf(stderr, "rolling corner: sweep %.9g, ends %.3g %.3g off\n", k.sweep, k.centre(0).Distance(q0), k.centre(k.sweep).Distance(q1));
    return no("the ends off the spine");
  }
  // The patches' own corners where the ball puts them.
  const Section b = k.section(0), e = k.section(1);
  auto          at = [&](const TopoDS_Edge& x, const gp_Pnt& p, const gp_Pnt& q) {
    const auto [u, v] = ends(x);
    return (u.Distance(p) < tol && v.Distance(q) < tol) || (u.Distance(q) < tol && v.Distance(p) < tol);
  };
  return at(r.e1c, b.a, b.c) && at(r.e2c, e.a, e.c) ? true : no("the end arcs' ends");
}

// Where a loop's round is hardly larger than the corner's, OCCT's patch has a fourth edge on the loop's face P: its
// rounds A and B stop short of the point where they run out on P. The next such corner with both carried on to that
// point and the edge gone (the patch's sides only drawn: exact_vertex_blends puts the face there); null if there is none.
TopoDS_Shape closed_corner(const TopoDS_Shape& s, occ::handle<BRepTools_History>& history)
{
  ShapeAncMap e2f;
  TopExp::MapShapesAndAncestors(s, TopAbs_EDGE, TopAbs_FACE, e2f);
  auto across = [&](const TopoDS_Edge& e, const TopoDS_Face& f) {
    for (const TopoDS_Shape& g : e2f.FindFromKey(e))
      if (!g.IsSame(f))
        return TopoDS::Face(g);
    return TopoDS_Face();
  };
  // One round: its edges with the patch (e) and with P (rim), the rim's line in its surface and where that ends.
  struct Round
  {
    TopoDS_Face               f;
    TopoDS_Edge               e, rim;
    TopoDS_Vertex             start, end, past;
    occ::handle<Geom_Surface> surf;
    gp_Lin2d                  line;
    double                    t = 0, t_far = 0;
    gp_Pnt2d                  uv0;
  };
  BRep_Builder bb;
  for (TopExp_Explorer ef(s, TopAbs_FACE); ef.More(); ef.Next())
  {
    const TopoDS_Face& F = TopoDS::Face(ef.Current());
    if (BRepAdaptor_Surface(F, false).GetType() != GeomAbs_BSplineSurface)
      continue;
    TopoDS_Edge              ec, ep;
    TopoDS_Face              P;
    std::vector<TopoDS_Edge> es;
    double                   rc = 0;
    for (TopExp_Explorer ee(F, TopAbs_EDGE); ee.More(); ee.Next())
      if (const TopoDS_Edge& e = TopoDS::Edge(ee.Current()); !BRep_Tool::Degenerated(e))
      {
        es.push_back(e);
        const TopoDS_Face g = across(e, F);
        Cyl               c;
        if (g.IsNull())
          continue;
        if (BRepAdaptor_Surface(g, false).GetType() == GeomAbs_Plane)
          ep = e, P = g;
        else if (cylinder_of(g, c) && (rc == 0 || c.radius < rc))
          ec = e, rc = c.radius;
      }
    if (es.size() != 4 || ec.IsNull() || ep.IsNull())
      continue;
    const double small = BRep_Tool::Pnt(TopExp::FirstVertex(ep)).Distance(BRep_Tool::Pnt(TopExp::LastVertex(ep)));
    if (small > 0.25 * rc)
      continue;
    std::vector<Round> two;
    for (const TopoDS_Edge& e : es)
    {
      Round r;
      if (e.IsSame(ec) || e.IsSame(ep) || !TopExp::CommonVertex(e, ec, r.start) || !TopExp::CommonVertex(e, ep, r.end))
        continue;
      r.e = e;
      r.f = across(e, F);
      TopLoc_Location at;
      if (r.f.IsNull() || (r.surf = BRep_Tool::Surface(r.f, at), !at.IsIdentity()))
        continue;
      for (TopExp_Explorer x(r.f, TopAbs_EDGE); x.More(); x.Next())
        if (TopoDS_Vertex v; !x.Current().IsSame(e) && across(TopoDS::Edge(x.Current()), r.f).IsSame(P) &&
                             (TopExp::FirstVertex(TopoDS::Edge(x.Current())).IsSame(r.end) || TopExp::LastVertex(TopoDS::Edge(x.Current())).IsSame(r.end)))
          r.rim = TopoDS::Edge(x.Current().Oriented(TopAbs_FORWARD));
      if (r.rim.IsNull())
        continue;
      double     f, l;
      const auto pc = occ::down_cast<Geom2d_Line>(BRep_Tool::CurveOnSurface(r.rim, r.f, f, l));
      if (pc.IsNull())
        continue;
      const bool first = TopExp::FirstVertex(r.rim).IsSame(r.end);
      r.past            = first ? TopExp::LastVertex(r.rim) : TopExp::FirstVertex(r.rim);
      r.line           = pc->Lin2d();
      r.t              = first ? f : l;
      r.t_far          = first ? l : f;
      r.uv0            = BRep_Tool::Parameters(r.start, r.f);
      two.push_back(r);
    }
    if (two.size() != 2 || two[0].f.IsSame(two[1].f) || two[0].past.IsSame(two[1].past))
      continue;
    // Where the two rims meet, each carried on along its own line.
    auto meet = [&]() {
      for (int it = 0; it < 30; ++it)
      {
        gp_Pnt p[2];
        gp_Vec d[2];
        for (int i = 0; i < 2; ++i)
        {
          gp_Vec         du, dv;
          const gp_Pnt2d uv = ElCLib::Value(two[i].t, two[i].line);
          two[i].surf->D1(uv.X(), uv.Y(), p[i], du, dv);
          d[i] = du * two[i].line.Direction().X() + dv * two[i].line.Direction().Y();
        }
        const gp_Vec gap(p[0], p[1]);
        const double aa = d[0].Dot(d[0]), ab = -d[0].Dot(d[1]), bb2 = d[1].Dot(d[1]), ga = gap.Dot(d[0]), gb = -gap.Dot(d[1]), den = aa * bb2 - ab * ab;
        if (!(den > 1e-12 * aa * bb2))
          return false;
        const double s0 = (ga * bb2 - gb * ab) / den, s1 = (gb * aa - ga * ab) / den;
        two[0].t += s0;
        two[1].t += s1;
        if (std::abs(s0) * std::sqrt(aa) + std::abs(s1) * std::sqrt(bb2) < 1e-10 * rc)
          return gap.Magnitude() < 1e-5 * rc;
      }
      return false;
    };
    const Round was[2] = {two[0], two[1]};
    if (!meet())
      continue;
    occ::handle<BRepTools_ReShape> wider = new BRepTools_ReShape;
    bool                           ok = true, wide = false;
    for (int i = 0; i < 2 && ok; ++i)
    {
      Round&         r  = two[i];
      const gp_Pnt2d uv = ElCLib::Value(r.t, r.line);
      double         u0, u1, v0, v1;
      r.surf->Bounds(u0, u1, v0, v1);
      const auto bs  = occ::down_cast<Geom_BSplineSurface>(r.surf);
      const bool inu = std::abs(r.line.Direction().X()) > 0.5;
      const bool below = inu ? uv.X() < u0 : uv.Y() < v0, above = inu ? uv.X() > u1 : uv.Y() > v1;
      if (bs.IsNull() || !(below || above))
        continue;
      occ::handle<Geom_BoundedSurface> longer = occ::down_cast<Geom_BoundedSurface>(bs->Copy());
      GeomLib::ExtendSurfByLength(longer, 2 * small, 2, inu, above);
      double a0, a1, b0, b1;
      longer->Bounds(a0, a1, b0, b1);
      ok = uv.X() > a0 - 1e-9 && uv.X() < a1 + 1e-9 && uv.Y() > b0 - 1e-9 && uv.Y() < b1 + 1e-9;
      for (int k = 0; k <= 4 && ok; ++k)
      {
        const double u = u0 + (u1 - u0) * k / 4, v = v0 + (v1 - v0) * (4 - k) / 4;
        ok             = longer->Value(u, v).Distance(bs->Value(u, v)) < 1e-9 * rc;
      }
      if (!ok)
        break;
      TopoDS_Face nf = TopoDS::Face(r.f.EmptyCopied().Oriented(TopAbs_FORWARD));
      bb.UpdateFace(nf, longer, TopLoc_Location(), BRep_Tool::Tolerance(r.f));
      for (TopExp_Explorer x(r.f, TopAbs_EDGE); x.More(); x.Next())
      {
        double            f, l;
        const TopoDS_Edge e = TopoDS::Edge(x.Current().Oriented(TopAbs_FORWARD));
        if (BRep_Tool::IsClosed(e, r.f))
          ok = false; // (a seam: a round doesn't have one)
        else
          bb.UpdateEdge(e, BRep_Tool::CurveOnSurface(e, r.f, f, l), longer, TopLoc_Location(), BRep_Tool::Tolerance(e));
      }
      for (TopoDS_Iterator w(r.f.Oriented(TopAbs_FORWARD)); w.More(); w.Next())
        bb.Add(nf, w.Value());
      wider->Replace(r.f.Oriented(TopAbs_FORWARD), nf);
      r.f    = nf;
      r.surf = longer;
      wide   = true;
    }
    if (!ok || !meet())
      continue;
    TopoDS_Shape out = s;
    history          = new BRepTools_History;
    if (wide)
    {
      out = wider->Apply(s);
      history->Merge(wider->History());
    }
    occ::handle<BRepTools_ReShape> rs  = new BRepTools_ReShape;
    const double                   tol = std::max(1e-7 * rc, Precision::Confusion());
    TopoDS_Vertex                  T;
    {
      const gp_Pnt2d uv = ElCLib::Value(two[0].t, two[0].line);
      bb.MakeVertex(T, two[0].surf->Value(uv.X(), uv.Y()), std::max(tol, 1e-5 * rc));
    }
    auto drawn = [&](const Round& r, const occ::handle<Geom2d_Curve>& c, double f, double l, const TopoDS_Vertex& a, const TopoDS_Vertex& b) {
      TopoDS_Edge e;
      bb.MakeEdge(e);
      bb.UpdateEdge(e, c, r.f, tol);
      bb.Range(e, f, l);
      bb.Add(e, a.Oriented(TopAbs_FORWARD));
      bb.Add(e, b.Oriented(TopAbs_REVERSED));
      ok = ok && BRepLib::BuildCurve3d(e, tol);
      return e;
    };
    for (int i = 0; i < 2 && ok; ++i)
    {
      const Round&                    r  = two[i];
      const gp_Pnt2d                  uv = ElCLib::Value(r.t, r.line);
      const occ::handle<Geom2d_Curve> rl = new Geom2d_Line(r.line);
      if (std::abs(r.t - r.t_far) < 1e-9 || (r.t - r.t_far) * (was[i].t - r.t_far) < 0)
        ok = false;
      else
        rs->Replace(r.rim, r.t < r.t_far ? drawn(r, rl, r.t, r.t_far, T, r.past) : drawn(r, rl, r.t_far, r.t, r.past, T));
      const TopoDS_Edge               e     = TopoDS::Edge(r.e.Oriented(TopAbs_FORWARD));
      const bool                      first = TopExp::FirstVertex(e).IsSame(r.end);
      const gp_Pnt2d                  p = first ? uv : r.uv0, q = first ? r.uv0 : uv;
      const occ::handle<Geom2d_Curve> side = new Geom2d_Line(p, gp_Dir2d(gp_Vec2d(p, q)));
      rs->Replace(e, drawn(r, side, 0, p.Distance(q), first ? T : r.start, first ? r.start : T));
      rs->Replace(r.end.Oriented(TopAbs_FORWARD), T);
    }
    if (!ok)
      continue;
    rs->Remove(ep);
    out = rs->Apply(out);
    history->Merge(rs->History());
    if (std::getenv("NOSHAPE_VB_DEBUG"))
      std::fprintf(stderr, "rolled corner: closed over %.4g\n", small);
    return out;
  }
  return {};
}

// A round with a varying radius on the straight edge of two flat faces: Parasolid's sections lie square to the edge
// (a box's top, 9.5 mm turning into 4 mm: Onshape's volume within 0.04 mm³). OCCT's face keeps both contact lines, but
// its sections lean between them. The same faces with the exact surface, and the points where such a contact line ends
// on another round's moved to where the two now meet; null if there is no such face.
TopoDS_Shape square_sections(const TopoDS_Shape& part, occ::handle<BRepTools_History>& history)
{
  BRepBuilderAPI_Copy copy(part, false);
  const TopoDS_Shape  s = copy.Shape();
  ShapeAncMap         e2f, v2e;
  TopExp::MapShapesAndAncestors(s, TopAbs_EDGE, TopAbs_FACE, e2f);
  TopExp::MapShapesAndAncestors(s, TopAbs_VERTEX, TopAbs_EDGE, v2e);
  struct Contact
  {
    TopoDS_Edge             edge;
    TopoDS_Face             flat;
    occ::handle<Geom_Plane> plane;
    double                  u = 0;
  };
  BRep_Builder         bb;
  std::vector<Contact> moved;
  for (TopExp_Explorer ef(s, TopAbs_FACE); ef.More(); ef.Next())
  {
    const TopoDS_Face&               F = TopoDS::Face(ef.Current());
    TopLoc_Location                  at;
    occ::handle<Geom_BSplineSurface> S = occ::down_cast<Geom_BSplineSurface>(BRep_Tool::Surface(F, at));
    if (S.IsNull() || !at.IsIdentity())
      continue;
    double u0, u1, w0, w1;
    S->Bounds(u0, u1, w0, w1);
    std::vector<Contact>                                               sides;
    std::vector<std::pair<TopoDS_Edge, occ::handle<Geom2d_Curve>>>     drawn;
    const Contact*                                                     low  = nullptr;
    const Contact*                                                     high = nullptr;
    for (TopExp_Explorer ee(F, TopAbs_EDGE); ee.More(); ee.Next())
    {
      const TopoDS_Edge&         E = TopoDS::Edge(ee.Current());
      double                     t0, t1;
      occ::handle<Geom2d_Curve>  c = BRep_Tool::CurveOnSurface(E, F, t0, t1);
      if (c.IsNull())
        continue;
      drawn.emplace_back(E, c);
      const gp_Pnt2d a = c->Value(t0), b = c->Value(t1);
      const double   eps = 1e-5 * (u1 - u0);
      if (std::abs(a.X() - b.X()) > eps || (std::abs(a.X() - u0) > eps && std::abs(a.X() - u1) > eps)
          || std::abs(a.Y() - t0) > 0.01 * (w1 - w0) || std::abs(b.Y() - t1) > 0.01 * (w1 - w0))
        continue;
      for (const TopoDS_Shape& g : e2f.FindFromKey(E))
      {
        TopLoc_Location         l;
        occ::handle<Geom_Plane> P = occ::down_cast<Geom_Plane>(BRep_Tool::Surface(TopoDS::Face(g), l));
        if (!P.IsNull() && l.IsIdentity())
          sides.push_back({E, TopoDS::Face(g), P, std::abs(a.X() - u0) <= eps ? u0 : u1});
      }
    }
    for (const Contact& c : sides)
      (c.u == u0 ? low : high) = &c;
    if (!low || !high)
      continue;
    const gp_Vec n0(low->plane->Axis().Direction()), n1(high->plane->Axis().Direction());
    gp_Vec       d = n0.Crossed(n1);
    if (d.Magnitude() < 1e-3)
      continue;
    d.Normalize();
    // The faces' common line, and along it both contacts' distance from it: a cubic in a parameter that runs evenly.
    const gp_Pnt a0 = S->Value(u0, w0);
    const gp_Vec in = n0.Crossed(d);
    const gp_Pnt o  = a0.Translated(in * (gp_Vec(a0, high->plane->Location()).Dot(n1) / in.Dot(n1)));
    const auto   along = [&](const gp_Pnt& p) { return gp_Vec(o, p).Dot(d); };
    const auto   away  = [&](const gp_Pnt& p) { return gp_Vec(o, p).Crossed(d).Magnitude(); };
    double       y0 = 0, y1 = 0;
    // OCCT's contact on one of the faces may run ahead near a corner: the other one gives the cubic, and the other lies on it to 1 %.
    std::array<double, 4> t{};
    const auto            fits = [&](double from) {
      constexpr int N     = 32;
      const auto    basis = [](double x) { const double y = 1 - x; return std::array<double, 4>{y * y * y, 3 * x * y * y, 3 * x * x * y, x * x * x}; };
      const auto    law   = [&](double x) { const auto b = basis(x); return b[0] * t[0] + b[1] * t[1] + b[2] * t[2] + b[3] * t[3]; };
      const auto    point = [&](double u, int i) { return S->Value(u, w0 + (w1 - w0) * i / N); };
      double        aa = 0, ab = 0, cc = 0, ra = 0, rb = 0;
      t = {away(point(from, 0)), 0, 0, away(point(from, N))}, y0 = along(point(from, 0)), y1 = along(point(from, N));
      const double size = std::max(t[0], t[3]);
      if (std::abs(t[0] - t[3]) < 1e-4 * size)
        return false;
      for (int i = 1; i < N; ++i)
      {
        const auto   b = basis(double(i) / N);
        const double r = away(point(from, i)) - law(double(i) / N);
        aa += b[1] * b[1], ab += b[1] * b[2], cc += b[2] * b[2], ra += b[1] * r, rb += b[2] * r;
      }
      const double det = aa * cc - ab * ab;
      t[1] = (ra * cc - rb * ab) / det, t[2] = (rb * aa - ra * ab) / det;
      if (t[1] <= 0 || t[2] <= 0)
        return false;
      for (int i = 0; i <= N; ++i)
        for (double u : {u0, u1})
        {
          const gp_Pnt p = point(u, i);
          if (std::abs(away(p) - law((along(p) - y0) / (y1 - y0))) > (u == from ? 1e-4 : 1e-2) * size)
            return false;
        }
      return true;
    };
    if (!fits(u0) && !fits(u1))
      continue;
    gp_Vec s0 = d.Crossed(gp_Vec(o, a0)).Crossed(d), s1 = d.Crossed(gp_Vec(o, S->Value(u1, w0))).Crossed(d);
    s0.Normalize(), s1.Normalize();
    NCollection_Array2<gp_Pnt> P(1, 3, 1, 4);
    NCollection_Array2<double> W(1, 3, 1, 4);
    for (int j = 0; j < 4; ++j)
    {
      const gp_Pnt m = o.Translated(d * (y0 + (y1 - y0) * j / 3));
      P(1, j + 1) = m.Translated(s0 * t[j]), P(2, j + 1) = m, P(3, j + 1) = m.Translated(s1 * t[j]);
      W(1, j + 1) = W(3, j + 1) = 1, W(2, j + 1) = std::sin(s0.Angle(s1) / 2);
    }
    NCollection_Array1<double> ku(1, 2), kw(1, 2);
    NCollection_Array1<int>    mu(1, 2), mw(1, 2);
    ku(1) = u0, ku(2) = u1, kw(1) = w0, kw(2) = w1;
    mu.Init(3), mw.Init(4);
    occ::handle<Geom_BSplineSurface> X = new Geom_BSplineSurface(P, W, ku, kw, mu, mw, 2, 3);
    const double                     etol = std::max(BRep_Tool::Tolerance(F), 1e-7);
    for (const Contact& c : sides)
      bb.UpdateEdge(c.edge, X->UIso(c.u), BRep_Tool::Tolerance(c.edge));
    bb.UpdateFace(F, X, at, etol);
    for (const auto& [E, c] : drawn)
    {
      double     e0, e1;
      const auto side = std::find_if(sides.begin(), sides.end(), [&, &E = E](const Contact& x) { return x.edge.IsSame(E); });
      BRep_Tool::Range(E, e0, e1);
      if (side == sides.end())
      {
        bb.UpdateEdge(E, c, X, at, BRep_Tool::Tolerance(E));
        bb.Range(E, X, at, e0, e1);
        continue;
      }
      bb.UpdateEdge(E, occ::handle<Geom2d_Curve>(new Geom2d_Line(gp_Pnt2d(side->u, 0), gp_Dir2d(0, 1))), X, at, BRep_Tool::Tolerance(E));
      bb.UpdateEdge(E, GeomAPI::To2d(X->UIso(side->u), side->plane->Pln()), side->plane, TopLoc_Location(), BRep_Tool::Tolerance(E));
      bb.Range(E, std::max(e0, w0), std::min(e1, w1));
      moved.push_back(*side);
    }
  }
  if (moved.empty())
    return {};
  for (const Contact& c : moved)
    for (TopoDS_Iterator iv(c.edge); iv.More(); iv.Next())
    {
      const TopoDS_Vertex& V = TopoDS::Vertex(iv.Value());
      double               t0, t1, f0, f1;
      const occ::handle<Geom_Curve> C = BRep_Tool::Curve(c.edge, t0, t1);
      if (C->Value(C->FirstParameter()).Distance(BRep_Tool::Pnt(V)) < 1e-6 || C->Value(C->LastParameter()).Distance(BRep_Tool::Pnt(V)) < 1e-6)
        continue;
      TopoDS_Edge other;
      for (TopExp_Explorer ee(c.flat, TopAbs_EDGE); ee.More() && other.IsNull(); ee.Next())
        for (TopoDS_Iterator iw(ee.Current()); iw.More(); iw.Next())
          if (iw.Value().IsSame(V) && !ee.Current().IsSame(c.edge))
            other = TopoDS::Edge(ee.Current());
      const occ::handle<Geom_Curve> D = other.IsNull() ? occ::handle<Geom_Curve>() : BRep_Tool::Curve(other, f0, f1);
      if (D.IsNull())
        continue;
      const auto reach = [](const occ::handle<Geom_Curve>& g, double& a, double& b) {
        const double more = (b - a) / 10;
        const bool   ends = !occ::down_cast<Geom_BoundedCurve>(g).IsNull();
        a = ends ? std::max(a - more, g->FirstParameter()) : a - more, b = ends ? std::min(b + more, g->LastParameter()) : b + more;
      };
      reach(C, t0, t1), reach(D, f0, f1);
      GeomAPI_ExtremaCurveCurve cross(C, D, t0, t1, f0, f1);
      double                    best = Precision::Infinite();
      gp_Pnt                    to;
      for (int i = 1; i <= cross.NbExtrema(); ++i)
      {
        gp_Pnt p, q;
        cross.Points(i, p, q);
        if (cross.Distance(i) < 1e-6 && p.Distance(BRep_Tool::Pnt(V)) < best)
          best = p.Distance(BRep_Tool::Pnt(V)), to = p;
      }
      if (cross.NbExtrema() == 0 || Precision::IsInfinite(best))
        continue;
      NCollection_IndexedMap<TopoDS_Shape, TopTools_ShapeMapHasher> round;
      for (const TopoDS_Shape& e : v2e.FindFromKey(V))
        for (const TopoDS_Shape& f : e2f.FindFromKey(e))
          round.Add(f);
      std::vector<gp_Pnt2d> were;
      for (int i = 1; i <= round.Extent(); ++i)
        were.push_back(BRep_Tool::Parameters(V, TopoDS::Face(round(i))));
      bb.UpdateVertex(V, to, BRep_Tool::Tolerance(V));
      for (int i = 1; i <= round.Extent(); ++i)
      {
        const TopoDS_Face&                 f = TopoDS::Face(round(i));
        const occ::handle<Geom_Surface>    g = BRep_Tool::Surface(f);
        const occ::handle<ShapeAnalysis_Surface> on = new ShapeAnalysis_Surface(g);
        const gp_Pnt2d                     uv = on->NextValueOfUV(were[(size_t)i - 1], to, 1e-7);
        if (g->Value(uv.X(), uv.Y()).Distance(to) < 1e-6)
          bb.UpdateVertex(V, uv.X(), uv.Y(), f, BRep_Tool::Tolerance(V));
      }
      for (const TopoDS_Shape& e : v2e.FindFromKey(V))
      {
        const TopoDS_Edge             E = TopoDS::Edge(e.Oriented(TopAbs_FORWARD));
        double                        e0, e1;
        occ::handle<Geom_Curve>       G = BRep_Tool::Curve(E, e0, e1);
        if (G.IsNull())
          continue;
        const bool first = TopExp::FirstVertex(E).IsSame(V);
        double     a = e0, b = e1;
        reach(G, a, b);
        GeomAPI_ProjectPointOnCurve foot(to, G, a, b);
        if (foot.NbPoints() > 0 && foot.LowerDistance() < 1e-4)
          bb.Range(E, first ? foot.LowerDistanceParameter() : e0, first ? e1 : foot.LowerDistanceParameter());
      }
    }
  history = new BRepTools_History;
  for (TopAbs_ShapeEnum k : {TopAbs_FACE, TopAbs_EDGE, TopAbs_VERTEX})
  {
    NCollection_IndexedMap<TopoDS_Shape, TopTools_ShapeMapHasher> all;
    TopExp::MapShapes(part, k, all);
    for (int i = 1; i <= all.Extent(); ++i)
      history->AddModified(all(i), copy.ModifiedShape(all(i)));
  }
  return s;
}

TopoDS_Shape corners_exact(const TopoDS_Shape& part, occ::handle<BRepTools_History>& history, bool rolled)
{
  history.Nullify();
  TopoDS_Shape                   s = part;
  occ::handle<BRepTools_History> closing;
  for (int i = 0; rolled && i < 1000; ++i)
  {
    occ::handle<BRepTools_History> h;
    TopoDS_Shape                   x;
    try
    {
      x = closed_corner(s, h);
    }
    catch (const Standard_Failure&)
    {
    }
    if (x.IsNull())
      break;
    s = x;
    if (closing.IsNull())
      closing = h;
    else
      closing->Merge(h);
  }
  ShapeAncMap e2f;
  TopExp::MapShapesAndAncestors(s, TopAbs_EDGE, TopAbs_FACE, e2f);
  occ::handle<BRepTools_ReShape> rs = new BRepTools_ReShape;
  BRep_Builder                   bb;
  int                            replaced = 0;
  for (TopExp_Explorer ef(s, TopAbs_FACE); ef.More(); ef.Next())
  {
    const TopoDS_Face& F = TopoDS::Face(ef.Current());
    Corner             k;
    try
    {
      // Tolerances relative to the largest adjacent cylinder.
      double R = 0;
      for (TopExp_Explorer ee(F, TopAbs_EDGE); ee.More() && R == 0; ee.Next())
        if (e2f.Contains(ee.Current()))
          for (const TopoDS_Shape& g : e2f.FindFromKey(ee.Current()))
          {
            Cyl c;
            if (!g.IsSame(F) && cylinder_of(TopoDS::Face(g), c))
              R = std::max(R, c.radius);
          }
      if (R <= 0)
        continue;
      // Recognising the corner: OCCT's geometry is good to its tolerances
      // (absolute, so coarse on parts in metres); the new geometry to 1e-7 R.
      double vtol = 0;
      for (TopExp_Explorer ev(F, TopAbs_VERTEX); ev.More(); ev.Next())
        vtol = std::max(vtol, BRep_Tool::Tolerance(TopoDS::Vertex(ev.Current())));
      const double dtol = std::max(R * 1e-5, vtol);
      const double tol  = R * 1e-7;
      occ::handle<Geom_BSplineSurface> surf;
      gp_Pnt                           centre; // the ball's, midway
      const double                     etol = std::max(tol, Precision::Confusion()); // edge / vertex tolerances
      TopoDS_Face                      nf   = resting_ball(F, e2f, dtol, etol);
      if (!nf.IsNull())
      {
      }
      else if (corner_of(F, e2f, dtol, k))
      {
        for (int n = 64; n <= 256 && surf.IsNull(); n *= 2)
          surf = blend_surface([&k](double th) { return section_at(k, th); }, k.th0, M_PI / 2, n, tol * 0.25);
        centre = k.spine(0.5 * (k.th0 + M_PI / 2));
      }
      else if (Rolled g; rolled && rolled_of(F, e2f, dtol, g))
      {
        k.th0   = 0;
        k.Rc    = g.rc;
        bool ok = true;
        // (The rounds are fitted surfaces themselves: 1e-6 of their size.)
        for (int n = 32; n <= 256 && surf.IsNull() && ok; n *= 2)
          surf = blend_surface(
            [&](double th) {
              Section x;
              ok = ok && g.section(th, x);
              return x;
            },
            0, M_PI / 2, n, tol * 10);
        if (std::getenv("NOSHAPE_VB_DEBUG"))
          std::fprintf(stderr, "rolled corner: sections %s, face %s\n", ok ? "found" : "missing", surf.IsNull() ? "not fitted" : "fitted");
        const std::array<double, 4>& w = g.seeds[Rolled::N / 2];
        Rolled::At                   e;
        if (!ok || !Rolled::eval(g.a, g.sa, w[0], w[1], e))
          continue;
        centre = e.p.Translated(e.n * -g.rc);
      }
      if (nf.IsNull())
      {
        if (surf.IsNull())
          continue;
        BRepBuilderAPI_MakeFace mf(surf, k.th0, M_PI / 2, 0, 1, etol);
        if (!mf.IsDone())
          continue;
        nf = mf.Face();
        // Outward: away from the ball's centre.
        BRepAdaptor_Surface an(nf, false);
        gp_Pnt              p;
        gp_Vec              du, dv;
        const double mid = 0.5 * (k.th0 + M_PI / 2);
        an.D1(mid, 0.5, p, du, dv);
        gp_Vec nn = du.Crossed(dv);
        if (nf.Orientation() == TopAbs_REVERSED)
          nn.Reverse();
        if (nn.Dot(gp_Vec(centre, p)) * k.Rc < 0)
          nf.Reverse();
      }
      // Each new edge replaces the old edge with the same ends; it gets a
      // pcurve on the old edge's other face. Recorded only if the whole
      // corner works.
      std::vector<std::pair<TopoDS_Shape, TopoDS_Shape>> subs;
      auto recorded = [&](const TopoDS_Shape& x) {
        if (rs->IsRecorded(x))
          return true;
        // A new vertex keeps at least the old one's tolerance: the untouched
      // edges at it end within that.
      // Vertices are replaced as FORWARD shapes (TopExp::LastVertex gives a
      // REVERSED one; ReShape composes orientations).
      for (auto& [o, n] : subs)
        if (o.ShapeType() == TopAbs_VERTEX)
          o.Orientation(TopAbs_FORWARD), n.Orientation(TopAbs_FORWARD);
      for (const auto& [o, n] : subs)
        if (o.ShapeType() == TopAbs_VERTEX)
          bb.UpdateVertex(TopoDS::Vertex(n), std::max(BRep_Tool::Tolerance(TopoDS::Vertex(n)), BRep_Tool::Tolerance(TopoDS::Vertex(o))));
      for (const auto& [o, n] : subs)
          if (o.IsSame(x))
            return true;
        return false;
      };
      bool ok = true;
      for (TopExp_Explorer ne(nf, TopAbs_EDGE); ne.More() && ok; ne.Next())
      {
        TopoDS_Edge e = TopoDS::Edge(ne.Current());
        if (BRep_Tool::Degenerated(e))
        {
          const TopoDS_Vertex nv = TopExp::FirstVertex(e);
          for (TopExp_Explorer ov(F, TopAbs_VERTEX); ov.More(); ov.Next())
            if (BRep_Tool::Pnt(TopoDS::Vertex(ov.Current())).Distance(BRep_Tool::Pnt(nv)) < dtol * 10 && !recorded(ov.Current()))
              subs.emplace_back(ov.Current(), nv);
          continue;
        }
        e.Orientation(TopAbs_FORWARD);
        const auto  ne_ends = ends(e);
        TopoDS_Edge old;
        bool        same = true;
        for (TopExp_Explorer oe(F, TopAbs_EDGE); oe.More(); oe.Next())
        {
          const TopoDS_Edge& o = TopoDS::Edge(oe.Current());
          if (BRep_Tool::Degenerated(o))
            continue;
          const auto oe_ends = ends(o);
          if (oe_ends.first.Distance(ne_ends.first) < dtol * 10 && oe_ends.second.Distance(ne_ends.second) < dtol * 10)
            old = o, same = true;
          else if (oe_ends.first.Distance(ne_ends.second) < dtol * 10 && oe_ends.second.Distance(ne_ends.first) < dtol * 10)
            old = o, same = false;
        }
        if (old.IsNull())
        {
          ok = false;
          break;
        }
        TopoDS_Face nb;
        for (const TopoDS_Shape& g : e2f.FindFromKey(old))
          if (!g.IsSame(F))
            nb = TopoDS::Face(g);
        if (nb.IsNull())
        {
          ok = false;
          break;
        }
        ShapeFix_Edge sfe;
        sfe.FixAddPCurve(e, nb, false, etol);
        double f, l;
        if (BRep_Tool::CurveOnSurface(e, nb, f, l).IsNull())
        {
          ok = false;
          break;
        }
        same_turn(e, old, nb, etol);
        bb.SameParameter(e, false);
        BRepLib::SameParameter(e, etol);
        old.Orientation(TopAbs_FORWARD);
        subs.emplace_back(old, same ? e : TopoDS::Edge(e.Reversed()));
        for (int end = 0; end < 2; ++end)
        {
          const TopoDS_Vertex ov = end ? TopExp::LastVertex(old) : TopExp::FirstVertex(old);
          const TopoDS_Vertex nv = (end == 1) == same ? TopExp::LastVertex(e) : TopExp::FirstVertex(e);
          if (!ov.IsSame(nv) && !recorded(ov))
            subs.emplace_back(ov, nv);
        }
      }
      if (!ok)
        continue;
      for (const auto& [o, n] : subs)
        rs->Replace(o, n);
      rs->Replace(F, nf);
      ++replaced;
    }
    catch (const Standard_Failure&)
    {
    }
  }
  for (TopExp_Explorer ed(s, TopAbs_EDGE); ed.More(); ed.Next())
  {
    const TopoDS_Edge& dg = TopoDS::Edge(ed.Current());
    if (!BRep_Tool::Degenerated(dg) || !e2f.Contains(dg) || rs->IsRecorded(dg))
      continue;
    try
    {
      RollPair pr;
      // OCCT's end arcs are good to their vertices' tolerances (not the degenerated edge's: that is what's wrong).
      double R = 0, vtol = 0;
      {
        RollPair probe;
        if (!rolling_pair(dg, e2f, 1e300, probe))
          continue;
        R = probe.k.R;
        for (const TopoDS_Edge& e : {probe.e1c, probe.e2c})
          for (TopExp_Explorer ev(e, TopAbs_VERTEX); ev.More(); ev.Next())
            vtol = std::max(vtol, BRep_Tool::Tolerance(TopoDS::Vertex(ev.Current())));
      }
      const double dtol = std::max(R * 1e-5, vtol), tol = R * 1e-7;
      if (!rolling_pair(dg, e2f, dtol, pr) || rs->IsRecorded(pr.f1) || rs->IsRecorded(pr.f2))
        continue;
      if (std::getenv("NOSHAPE_VB_DEBUG"))
        std::fprintf(stderr, "rolling corner: R %g, sweep %g\n", pr.k.R, pr.k.sweep);
      const Rolling&                   k = pr.k;
      occ::handle<Geom_BSplineSurface> surf;
      for (int n = 16; n <= 256 && surf.IsNull(); n *= 2)
        surf = blend_surface([&k](double t) { return k.section(t); }, 0, 1, n, tol * 0.25);
      if (surf.IsNull())
        continue;
      const double            etol = std::max(tol, Precision::Confusion());
      BRepBuilderAPI_MakeFace mf(surf, 0, 1, 0, 1, etol);
      if (!mf.IsDone())
        continue;
      TopoDS_Face nf = mf.Face();
      {
        BRepAdaptor_Surface an(nf, false);
        gp_Pnt              p;
        gp_Vec              du, dv;
        an.D1(0.5, 0.5, p, du, dv);
        gp_Vec nn = du.Crossed(dv);
        if (nf.Orientation() == TopAbs_REVERSED)
          nn.Reverse();
        // Outward: away from the ball's centre, or towards it where the ball is in the air.
        if (k.sp * nn.Dot(gp_Vec(k.centre(k.sweep / 2), p)) < 0)
          nf.Reverse();
      }
      // The end arcs replace OCCT's; the edge on P replaces its two there (and the edge on S S's two), the second
      // of each pair and the degenerated edge going with the patches.
      auto outer = [&](const TopoDS_Edge& e, int& end) {
        const TopoDS_Vertex a = TopExp::FirstVertex(e), b = TopExp::LastVertex(e);
        end                   = a.IsSame(pr.mid) ? 1 : 0;
        return end ? b : a;
      };
      std::vector<std::pair<TopoDS_Shape, TopoDS_Shape>> subs;
      std::vector<TopoDS_Shape>                          gone{pr.f2};
      bool                                               ok = true;
      for (TopExp_Explorer ne(nf, TopAbs_EDGE); ne.More() && ok; ne.Next())
      {
        TopoDS_Edge e = TopoDS::Edge(ne.Current());
        e.Orientation(TopAbs_FORWARD);
        const auto [na, nb] = ends(e);
        auto       at_point     = [&](const gp_Pnt& p, const gp_Pnt& q) { return p.Distance(q) < dtol * 10; };
        TopoDS_Edge old, second;
        TopoDS_Face on;
        bool        same = true;
        for (const auto& [o, f] : {std::pair{pr.e1c, pr.c1}, std::pair{pr.e2c, pr.c2}})
        {
          TopoDS_Edge of = TopoDS::Edge(o.Oriented(TopAbs_FORWARD));
          const auto [oa, ob] = ends(of);
          if ((at_point(oa, na) && at_point(ob, nb)) || (at_point(oa, nb) && at_point(ob, na)))
            old = of, on = f, same = at_point(oa, na);
        }
        int end1 = 0, end2 = 0;
        for (const auto& [o1, o2, f] : {std::tuple{pr.e1p, pr.e2p, pr.p}, std::tuple{pr.e1s, pr.e2s, pr.s}})
        {
          if (!old.IsNull())
            break;
          TopoDS_Edge   of = TopoDS::Edge(o1.Oriented(TopAbs_FORWARD)), os = TopoDS::Edge(o2.Oriented(TopAbs_FORWARD));
          const gp_Pnt  p1 = BRep_Tool::Pnt(outer(of, end1)), p2 = BRep_Tool::Pnt(outer(os, end2));
          if ((at_point(p1, na) && at_point(p2, nb)) || (at_point(p1, nb) && at_point(p2, na)))
          {
            old = of, second = os, on = f;
            // The new edge runs from old's outer vertex the way old does.
            same = end1 == 0 ? at_point(p1, na) : at_point(p1, nb);
          }
        }
        if (old.IsNull() || on.IsNull())
        {
          ok = false;
          break;
        }
        ShapeFix_Edge sfe;
        sfe.FixAddPCurve(e, on, false, etol);
        double f0, f1;
        if (BRep_Tool::CurveOnSurface(e, on, f0, f1).IsNull())
        {
          ok = false;
          break;
        }
        bb.SameParameter(e, false);
        BRepLib::SameParameter(e, etol);
        const TopoDS_Edge en = same ? e : TopoDS::Edge(e.Reversed());
        subs.emplace_back(old, en);
        // Each old outer vertex -> the new one at its place.
        std::vector<TopoDS_Vertex> olds;
        if (second.IsNull())
          olds = {TopExp::FirstVertex(old), TopExp::LastVertex(old)};
        else
        {
          olds = {outer(old, end1), outer(second, end2)};
          gone.push_back(second);
        }
        for (const TopoDS_Vertex& ov : olds)
        {
          const gp_Pnt  op = BRep_Tool::Pnt(ov);
          TopoDS_Vertex nv = at_point(op, na) ? TopExp::FirstVertex(e) : TopExp::LastVertex(e);
          if (ov.IsSame(nv) || std::any_of(subs.begin(), subs.end(), [&](const auto& x) { return x.first.IsSame(ov); }))
            continue;
          subs.emplace_back(ov, nv);
        }
      }
      if (!ok)
        continue;
      for (auto& [o, n] : subs)
        if (o.ShapeType() == TopAbs_VERTEX)
        {
          o.Orientation(TopAbs_FORWARD), n.Orientation(TopAbs_FORWARD);
          bb.UpdateVertex(TopoDS::Vertex(n), std::max(BRep_Tool::Tolerance(TopoDS::Vertex(n)), BRep_Tool::Tolerance(TopoDS::Vertex(o))));
        }
      for (const auto& [o, n] : subs)
        rs->Replace(o, n);
      for (const TopoDS_Shape& g : gone)
        rs->Remove(g);
      rs->Replace(pr.f1, nf);
      ++replaced;
    }
    catch (const Standard_Failure&)
    {
    }
  }
  if (replaced == 0)
    return part;
  try
  {
    const TopoDS_Shape out = rs->Apply(s);
    if (out.IsNull() || !BRepCheck_Analyzer(out).IsValid())
      return part;
    history = rs->History();
    if (!closing.IsNull())
    {
      closing->Merge(history);
      history = closing;
    }
    return out;
  }
  catch (const Standard_Failure&)
  {
    return part;
  }
}

} // namespace

TopoDS_Shape exact_vertex_blends(const TopoDS_Shape& part, occ::handle<BRepTools_History>& history, bool rolled)
{
  try
  {
    occ::handle<BRepTools_History> sides, corners;
    const TopoDS_Shape             square = rolled ? square_sections(part, sides) : TopoDS_Shape();
    const TopoDS_Shape             out    = square.IsNull() ? square : corners_exact(square, corners, true);
    if (!out.IsNull() && BRepCheck_Analyzer(out).IsValid())
    {
      history = sides;
      if (!corners.IsNull())
        history->Merge(corners);
      return out;
    }
  }
  catch (const Standard_Failure&)
  {
  }
  return corners_exact(part, history, rolled);
}

} // namespace noshape
