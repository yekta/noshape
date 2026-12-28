// Blends built with no cut (BLEND-DIRECT, handoff/blend.md): the part less its blend tools, the tools' touch curves
// put on the part's faces in 2D, only the real intersections computed, each face split and the kept pieces sewn.

#include "internal.hpp"
#include "offset_quad.hpp"
#include <OSD_Parallel.hxx>
#include <Geom2d_BSplineCurve.hxx>
#include <NCollection_HArray1.hxx>
#include <Geom2dAPI_Interpolate.hxx>
#include <ShapeAnalysis_Surface.hxx>
#include <ShapeAnalysis_Curve.hxx>
#include <ShapeFix_Edge.hxx>

#include <chrono>
#include <exception>
#include <array>
#include <mutex>
#include <optional>
#include <set>

#include <BOPAlgo_BuilderFace.hxx>
#include <BRepBuilderAPI_MakeVertex.hxx>
#include <BRepExtrema_DistShapeShape.hxx>
#include <Bnd_Box2d.hxx>
#include <BndLib_Add2dCurve.hxx>
#include <ElCLib.hxx>
#include <gp_Circ.hxx>
#include <BOPTools_AlgoTools3D.hxx>
#include <BRepAdaptor_Curve.hxx>
#include <BRepAdaptor_Surface.hxx>
#include <GeomAdaptor_Surface.hxx>
#include <Extrema_GenLocateExtPS.hxx>
#include <Geom_OffsetSurface.hxx>
#include <Geom_BSplineSurface.hxx>
#include <Geom_RectangularTrimmedSurface.hxx>
#include <Geom_SurfaceOfLinearExtrusion.hxx>
#include <Geom2dAdaptor_Curve.hxx>
#include <GeomInt_IntSS.hxx>
#include <BRepBndLib.hxx>
#include <BRepBuilderAPI_Copy.hxx>
#include <BRepBuilderAPI_MakeEdge.hxx>
#include <BRepBuilderAPI_MakeSolid.hxx>
#include <BRepBuilderAPI_Sewing.hxx>
#include <BRepCheck.hxx>
#include <BRepCheck_Analyzer.hxx>
#include <BRepCheck_Result.hxx>
#include <BRepClass3d_SolidClassifier.hxx>
#include <BRepGProp.hxx>
#include <BRepLib.hxx>
#include <BRepTools.hxx>
#include <BRepTools_WireExplorer.hxx>
#include <BRepTopAdaptor_FClass2d.hxx>
#include <BRep_Builder.hxx>
#include <BRep_Tool.hxx>
#include <Geom2dAPI_InterCurveCurve.hxx>
#include <IntRes2d_IntersectionSegment.hxx>
#include <Geom2d_Curve.hxx>
#include <Geom2d_TrimmedCurve.hxx>
#include <GeomAPI_ProjectPointOnCurve.hxx>
#include <GeomAPI_IntCS.hxx>
#include <GeomAPI_ProjectPointOnSurf.hxx>
#include <Geom_TrimmedCurve.hxx>
#include <GeomLib.hxx>
#include <GeomProjLib.hxx>
#include <Geom2d_Line.hxx>
#include <Geom_Circle.hxx>
#include <Geom_BoundedCurve.hxx>
#include <Geom_Curve.hxx>
#include <IntTools_Context.hxx>
#include <Precision.hxx>
#include <TopExp.hxx>
#include <TopExp_Explorer.hxx>
#include <TopoDS.hxx>
#include <gp_Cylinder.hxx>
#include <gp_Pln.hxx>

namespace noshape
{
namespace
{

using HHist = occ::handle<BRepTools_History>;

bool debug() { return std::getenv("NOSHAPE_BLEND_DIRECT_DEBUG") != nullptr; }

// Whether two blend faces meet only tangentially along a circle both end on (the rounds of a tangent chain, one after
// another): their section is that circle, which their bounds already carry (IntSS takes ~5 ms over two tori there).
bool tangent_along_shared_circle(const TopoDS_Face& a, const TopoDS_Face& b, double tol, double angle = 1e-6)
{
  std::vector<gp_Circ> circles;
  for (TopExp_Explorer x(a, TopAbs_EDGE); x.More(); x.Next())
    if (BRepAdaptor_Curve c(TopoDS::Edge(x.Current())); c.GetType() == GeomAbs_Circle)
      circles.push_back(c.Circle());
  for (TopExp_Explorer x(b, TopAbs_EDGE); x.More(); x.Next())
  {
    BRepAdaptor_Curve c(TopoDS::Edge(x.Current()));
    if (c.GetType() != GeomAbs_Circle)
      continue;
    const gp_Circ cb = c.Circle();
    for (const gp_Circ& ca : circles)
    {
      if (ca.Location().Distance(cb.Location()) > tol || std::abs(ca.Radius() - cb.Radius()) > tol || !ca.Axis().Direction().IsParallel(cb.Axis().Direction(), 1e-7))
        continue;
      // Tangent there: the faces' normals at a point of the circle agree (up to sign).
      const gp_Pnt p = ElCLib::Value(c.FirstParameter(), cb);
      GeomAPI_ProjectPointOnSurf pa(p, BRep_Tool::Surface(a)), pb(p, BRep_Tool::Surface(b));
      if (pa.NbPoints() == 0 || pb.NbPoints() == 0 || pa.LowerDistance() > tol || pb.LowerDistance() > tol)
        continue;
      double ua, va, ub, vb;
      pa.LowerDistanceParameters(ua, va);
      pb.LowerDistanceParameters(ub, vb);
      gp_Pnt q;
      gp_Vec a1, a2, b1, b2;
      BRep_Tool::Surface(a)->D1(ua, va, q, a1, a2);
      BRep_Tool::Surface(b)->D1(ub, vb, q, b1, b2);
      const gp_Vec na = a1.Crossed(a2), nb = b1.Crossed(b2);
      if (na.Magnitude() > 0 && nb.Magnitude() > 0 && na.IsParallel(nb, angle))
        return true;
    }
  }
  return false;
}

// Whether two tori about one axis (the rounds round one corner of a part) don't meet: their circles in a plane through it
// lie apart or one inside the other (IntSS: 50-75 ms each for a user's ribs).
bool coaxial_tori_apart(const TopoDS_Face& a, const TopoDS_Face& b, double tol)
{
  const BRepAdaptor_Surface sa(a, false), sb(b, false);
  if (sa.GetType() != GeomAbs_Torus || sb.GetType() != GeomAbs_Torus)
    return false;
  const gp_Torus ta = sa.Torus(), tb = sb.Torus();
  if (!ta.Axis().IsParallel(tb.Axis(), 1e-9) || gp_Lin(ta.Axis()).Distance(tb.Location()) > 0.1 * tol ||
      ta.MajorRadius() <= ta.MinorRadius() || tb.MajorRadius() <= tb.MinorRadius())
    return false;
  const double up = gp_Vec(ta.Location(), tb.Location()).Dot(gp_Vec(ta.Axis().Direction()));
  const double d  = std::hypot(up, ta.MajorRadius() - tb.MajorRadius());
  return d > ta.MinorRadius() + tb.MinorRadius() + tol || d < std::abs(ta.MinorRadius() - tb.MinorRadius()) - tol;
}

// Whether two blend faces end on one curve (a conic round's pieces end to end, c2-surf-workshop-knifehandle's Fillet 2:
// the long rounds and the ones carried on past the tip share their conic end section): their section is that curve.
bool share_end_curve(const TopoDS_Face& a, const TopoDS_Face& b, double tol)
{
  const auto points = [](const TopoDS_Edge& e) {
    BRepAdaptor_Curve c(e);
    const double      f = c.FirstParameter(), l = c.LastParameter();
    return std::array<gp_Pnt, 3>{c.Value(f), c.Value(0.5 * (f + l)), c.Value(l)};
  };
  for (TopExp_Explorer x(a, TopAbs_EDGE); x.More(); x.Next())
  {
    const auto pa = points(TopoDS::Edge(x.Current()));
    if (pa[0].Distance(pa[2]) < tol)
      continue;
    for (TopExp_Explorer y(b, TopAbs_EDGE); y.More(); y.Next())
    {
      const auto pb = points(TopoDS::Edge(y.Current()));
      const bool same = pa[1].Distance(pb[1]) < tol && ((pa[0].Distance(pb[0]) < tol && pa[2].Distance(pb[2]) < tol) || (pa[0].Distance(pb[2]) < tol && pa[2].Distance(pb[0]) < tol));
      if (same)
        return true;
      // (One's section a part of the other's from a shared end: the round carried on past the tip trimmed where the
      // part's crease crosses it, the long one still whole there.)
      const auto along = [&](const TopoDS_Edge& e, const std::array<gp_Pnt, 3>& p) {
        const BRepAdaptor_Curve c(e);
        ShapeAnalysis_Curve     sa;
        gp_Pnt                  proj;
        double                  t;
        return std::all_of(p.begin(), p.end(), [&](const gp_Pnt& q) { return sa.Project(c, q, tol, proj, t, false) < tol; });
      };
      const bool shared_end = pa[0].Distance(pb[0]) < tol || pa[0].Distance(pb[2]) < tol || pa[2].Distance(pb[0]) < tol || pa[2].Distance(pb[2]) < tol;
      if (shared_end && pb[0].Distance(pb[2]) > tol && (along(TopoDS::Edge(x.Current()), pb) || along(TopoDS::Edge(y.Current()), pa)))
        return true;
    }
  }
  return false;
}

// Whether two faces lie on one plane or one cylinder.
bool same_surface(const TopoDS_Face& a, const TopoDS_Face& b, double tol)
{
  const BRepAdaptor_Surface sa(a, false), sb(b, false);
  // (A surface of revolution or extrusion may be another's cylinder or cone: a boss's wall revolved, its round's tool's
  // side a cylinder; those by their points.)
  const auto swept = [](GeomAbs_SurfaceType k) { return k == GeomAbs_SurfaceOfRevolution || k == GeomAbs_SurfaceOfExtrusion; };
  const auto round = [](GeomAbs_SurfaceType k) { return k == GeomAbs_Cylinder || k == GeomAbs_Cone; };
  const bool by_points = (swept(sa.GetType()) && (swept(sb.GetType()) || round(sb.GetType()))) || (swept(sb.GetType()) && round(sa.GetType()));
  if (sa.GetType() != sb.GetType() && !by_points)
    return false;
  // (Turned about one axis or not the same: the axes first, cheap; a projection onto a surface of revolution takes ~ms.)
  if (by_points)
  {
    const auto axis = [](const BRepAdaptor_Surface& x) -> std::optional<gp_Ax1> {
      switch (x.GetType())
      {
        case GeomAbs_Cylinder: return x.Cylinder().Axis();
        case GeomAbs_Cone: return x.Cone().Axis();
        case GeomAbs_SurfaceOfRevolution: return x.AxeOfRevolution();
        default: return std::nullopt;
      }
    };
    const std::optional<gp_Ax1> xa = axis(sa), xb = axis(sb);
    if (xa && xb && (!xa->Direction().IsParallel(xb->Direction(), 1e-9) || gp_Lin(*xa).Distance(xb->Location()) > tol))
      return false;
  }
  if (sa.GetType() == GeomAbs_Plane)
  {
    // (Within 1e-8 rad, 0.01 µm over a metre: a line tool's side, its normal from the part's normals at the edge, is
    // ~2e-9 rad off the face it lies on: c2-impeller-loft's flange pocket floor.)
    const gp_Pln pa = sa.Plane(), pb = sb.Plane();
    if (pa.Axis().Direction().IsParallel(pb.Axis().Direction(), 1e-8) && pa.Distance(pb.Location()) < tol)
      return true;
    // (Or a lofted side's plane, fitted to its sections' points, within 1e-6 rad and its corners on the other: a ball's
    // run onto a free-form face beside its edge, ~1e-7 rad off over its few mm, c2-surf-workshop-britatap's Fillet 1.)
    if (!pa.Axis().Direction().IsParallel(pb.Axis().Direction(), 1e-6))
      return false;
    for (TopExp_Explorer x(a, TopAbs_VERTEX); x.More(); x.Next())
      if (pb.Distance(BRep_Tool::Pnt(TopoDS::Vertex(x.Current()))) > tol)
        return false;
    return true;
  }
  if (sa.GetType() == GeomAbs_Cylinder && sb.GetType() == GeomAbs_Cylinder)
  {
    const gp_Cylinder ca = sa.Cylinder(), cb = sb.Cylinder();
    return std::abs(ca.Radius() - cb.Radius()) < tol && ca.Axis().Direction().IsParallel(cb.Axis().Direction(), 1e-9) &&
           gp_Lin(ca.Axis()).Distance(cb.Location()) < tol;
  }
  if (!by_points && sa.GetType() != GeomAbs_Cone && sa.GetType() != GeomAbs_Torus && sa.GetType() != GeomAbs_Sphere)
    return false;
  // (Others: one face's points at its parameter box's corners and middle on the other's surface, normals parallel;
  // either way round: a revolved arc's surface ends with its arc, so the bigger face's points can fall off it.)
  const auto on = [tol](const TopoDS_Face& from, const TopoDS_Face& onto) {
    double u0, u1, v0, v1;
    BRepTools::UVBounds(from, u0, u1, v0, v1);
    const occ::handle<Geom_Surface> gf = BRep_Tool::Surface(from), go = BRep_Tool::Surface(onto);
    for (const auto& [u, v] : {std::make_pair(u0, v0), std::make_pair(u1, v0), std::make_pair(u0, v1), std::make_pair(u1, v1),
                               std::make_pair(0.5 * (u0 + u1), 0.5 * (v0 + v1))})
    {
      gp_Pnt q;
      gp_Vec du, dv;
      gf->D1(u, v, q, du, dv);
      GeomAPI_ProjectPointOnSurf pr(q, go);
      if (pr.NbPoints() == 0 || pr.LowerDistance() > tol)
        return false;
      double uo, vo;
      pr.LowerDistanceParameters(uo, vo);
      gp_Pnt qo;
      gp_Vec duo, dvo;
      go->D1(uo, vo, qo, duo, dvo);
      const gp_Vec nf = du.Crossed(dv), no = duo.Crossed(dvo);
      if (nf.Magnitude() < 1e-300 || no.Magnitude() < 1e-300 || !gp_Dir(nf).IsParallel(gp_Dir(no), 1e-7))
        return false;
    }
    return true;
  };
  return on(b, a) || on(a, b);
}

// A projector onto face `f`'s surface made once (its search grid takes ms on a dense or an offset surface, and a
// loop projected hundreds of points: c2-impeller-loft's flange round, 2.3 s), over the surface's own bounds (the
// face's, a span past them, where those are infinite).
std::array<double, 4> projector_bounds(const TopoDS_Face& f)
{
  const occ::handle<Geom_Surface> s = BRep_Tool::Surface(f);
  double                          a0, a1, b0, b1, u0, u1, v0, v1;
  s->Bounds(a0, a1, b0, b1);
  BRepTools::UVBounds(f, u0, u1, v0, v1);
  if (Precision::IsInfinite(a0))
    a0 = u0 - (u1 - u0);
  if (Precision::IsInfinite(a1))
    a1 = u1 + (u1 - u0);
  if (Precision::IsInfinite(b0))
    b0 = v0 - (v1 - v0);
  if (Precision::IsInfinite(b1))
    b1 = v1 + (v1 - v0);
  return {a0, a1, b0, b1};
}

std::unique_ptr<GeomAPI_ProjectPointOnSurf> projector(const TopoDS_Face& f)
{
  const auto [a0, a1, b0, b1] = projector_bounds(f);
  auto p                      = std::make_unique<GeomAPI_ProjectPointOnSurf>();
  p->Init(BRep_Tool::Surface(f), a0, a1, b0, b1);
  return p;
}

// Free-form face `t`'s points for lies_on, with its du x dv there: on a 12 x 12 grid of its parameters, inside it. None
// unless `t` is free-form or extruded (a run-on round's side, extruded along its edge, on the B-spline wall
// it rolls on: c2-surf-workshop-knifehandle's Fillet 3). (Once a face: made again for every part face it was tried on,
// with that face's classifier, they took 2 of the 20 ms of c2-hunting-knife's Fillet 5.)
std::vector<std::pair<gp_Pnt, gp_Vec>> lies_on_samples(const TopoDS_Face& t)
{
  std::vector<std::pair<gp_Pnt, gp_Vec>> out;
  const GeomAbs_SurfaceType               k = BRepAdaptor_Surface(t, false).GetType();
  if (k != GeomAbs_BSplineSurface && k != GeomAbs_BezierSurface && k != GeomAbs_SurfaceOfExtrusion)
    return out;
  const TopoDS_Face               tf = TopoDS::Face(t.Oriented(TopAbs_FORWARD));
  double                          u0, u1, v0, v1;
  BRepTools::UVBounds(tf, u0, u1, v0, v1);
  BRepTopAdaptor_FClass2d         in_t(tf, 1e-9);
  const occ::handle<Geom_Surface> st = BRep_Tool::Surface(tf);
  constexpr int                   N  = 12;
  for (int a = 0; a < N; ++a)
    for (int c = 0; c < N; ++c)
    {
      const gp_Pnt2d uv(u0 + (u1 - u0) * (a + 0.5) / N, v0 + (v1 - v0) * (c + 0.5) / N);
      if (in_t.Perform(uv, false) != TopAbs_IN)
        continue;
      gp_Pnt q;
      gp_Vec du, dv;
      st->D1(uv.X(), uv.Y(), q, du, dv);
      out.emplace_back(q, du.Crossed(dv));
    }
  return out;
}

// Boxes round a B-spline surface's poles, one per span (its p+1 x q+1 poles hold the span), its knots first refined to
// at least 64 spans each way (the same surface: a loft's single span across held the whole wall in each box): no point
// of the surface lies nearer a point than the nearest box. Empty when `s` is not a non-periodic B-spline.
struct SpanBox
{
  double x0, y0, z0, x1, y1, z1;
  double u0, u1, v0, v1;
  double distance2(const gp_Pnt& q) const
  {
    const double dx = std::max({x0 - q.X(), 0.0, q.X() - x1}), dy = std::max({y0 - q.Y(), 0.0, q.Y() - y1}), dz = std::max({z0 - q.Z(), 0.0, q.Z() - z1});
    return dx * dx + dy * dy + dz * dz;
  }
};
std::vector<SpanBox> span_boxes(occ::handle<Geom_Surface> s, double v0, double v1)
{
  std::vector<SpanBox> out;
  if (const occ::handle<Geom_RectangularTrimmedSurface> tr = occ::down_cast<Geom_RectangularTrimmedSurface>(s))
    s = tr->BasisSurface();
  // (A wall pulled from a spline: its band over [v0, v1], in the same parameters.)
  if (const occ::handle<Geom_SurfaceOfLinearExtrusion> ex = occ::down_cast<Geom_SurfaceOfLinearExtrusion>(s))
  {
    const occ::handle<Geom_BSplineCurve> c = occ::down_cast<Geom_BSplineCurve>(ex->BasisCurve());
    if (c.IsNull() || c->IsPeriodic() || !(v1 > v0) || v1 - v0 > 1e3)
      return out;
    const gp_Vec                d(ex->Direction());
    const int                   n = c->NbPoles();
    NCollection_Array2<gp_Pnt>  poles(1, n, 1, 2);
    NCollection_Array2<double>  weights(1, n, 1, 2);
    for (int i = 1; i <= n; ++i)
      for (const int k : {1, 2})
      {
        poles(i, k)   = c->Pole(i).Translated(d * (k == 1 ? v0 : v1));
        weights(i, k) = c->Weight(i);
      }
    NCollection_Array1<double> vk(1, 2);
    NCollection_Array1<int>    vm(1, 2);
    vk(1) = v0, vk(2) = v1, vm(1) = vm(2) = 2;
    s = new Geom_BSplineSurface(poles, weights, c->Knots(), vk, c->Multiplicities(), vm, c->Degree(), 1);
  }
  occ::handle<Geom_BSplineSurface> b = occ::down_cast<Geom_BSplineSurface>(s);
  if (b.IsNull() || b->IsUPeriodic() || b->IsVPeriodic())
    return out;
  b = occ::down_cast<Geom_BSplineSurface>(b->Copy());
  constexpr int spans = 64;
  for (const bool u : {true, false})
  {
    const int nk = u ? b->NbUKnots() : b->NbVKnots();
    if (nk - 1 >= spans)
      continue;
    const int per = (spans + nk - 2) / (nk - 1);
    std::vector<double> at;
    for (int k = 1; k < nk; ++k)
    {
      const double k0 = u ? b->UKnot(k) : b->VKnot(k), k1 = u ? b->UKnot(k + 1) : b->VKnot(k + 1);
      for (int m = 1; m < per; ++m)
        at.push_back(k0 + (k1 - k0) * m / per);
    }
    for (const double t : at)
      u ? b->InsertUKnot(t, 1, 0) : b->InsertVKnot(t, 1, 0);
  }
  const int p = b->UDegree(), q = b->VDegree();
  const NCollection_Array1<double>&ku = b->UKnotSequence(), &kv = b->VKnotSequence();
  for (int i = 1; i + p <= b->NbUPoles(); ++i)
    for (int j = 1; j + q <= b->NbVPoles(); ++j)
    {
      Bnd_Box box;
      for (int a = i; a <= i + p; ++a)
        for (int c = j; c <= j + q; ++c)
          box.Add(b->Pole(a, c));
      double x0, y0, z0, x1, y1, z1;
      box.Get(x0, y0, z0, x1, y1, z1);
      out.push_back({x0, y0, z0, x1, y1, z1, ku(i + p), ku(i + p + 1), kv(j + q), kv(j + q + 1)});
    }
  return out;
}

// The nearest point to `q` of a B-spline surface `s` among its span boxes `near`: Newton from the nearest box, then from
// each other box that comes nearer than the best foot so far and isn't beside one. None where Newton fails or many do.
std::optional<gp_Pnt2d> foot_by_boxes(const occ::handle<Geom_Surface>& s, const std::vector<const SpanBox*>& near_q, const gp_Pnt& q)
{
  std::vector<gp_Pnt2d> feet;
  std::optional<gp_Pnt2d> best;
  double                  best2 = 0;
  const auto beside = [](double x, double a, double b) { return x >= a - 1.01 * (b - a) && x <= b + 1.01 * (b - a); };
  for (int tries = 0; tries < 12; ++tries)
  {
    const SpanBox* next = nullptr;
    double         near2 = 0, mid2 = 0;
    for (const SpanBox* b : near_q)
    {
      const double d = b->distance2(q);
      if ((best && d >= best2) || (next != nullptr && d > near2))
        continue;
      if (std::any_of(feet.begin(), feet.end(), [&](const gp_Pnt2d& f) { return beside(f.X(), b->u0, b->u1) && beside(f.Y(), b->v0, b->v1); }))
        continue;
      const double m = q.SquareDistance(gp_Pnt(0.5 * (b->x0 + b->x1), 0.5 * (b->y0 + b->y1), 0.5 * (b->z0 + b->z1)));
      if (next != nullptr && d == near2 && m >= mid2)
        continue;
      next = b, near2 = d, mid2 = m;
    }
    if (next == nullptr)
      return best;
    const gp_Pnt2d mid(0.5 * (next->u0 + next->u1), 0.5 * (next->v0 + next->v1));
    gp_Pnt2d       uv = mid;
    if (!quad::newton_foot(s, q.XYZ(), uv))
      return std::nullopt;
    const double d2 = q.SquareDistance(s->Value(uv.X(), uv.Y()));
    feet.push_back(mid);
    feet.push_back(uv);
    if (!best || d2 < best2)
      best = uv, best2 = d2;
  }
  return std::nullopt;
}

// A face's surface's span boxes, made when a tool first asks for them and shared by all tools (52 rims on one loft each
// made the same boxes again, 2 of 9.5 s).
struct FaceHull
{
  std::once_flag       once;
  std::vector<SpanBox> boxes;
  const std::vector<SpanBox>& of(const TopoDS_Face& f, const occ::handle<Geom_Surface>& s)
  {
    std::call_once(once, [&] {
      double u0, u1, v0, v1;
      BRepTools::UVBounds(f, u0, u1, v0, v1);
      const double margin = 0.1 * (v1 - v0);
      boxes = span_boxes(s, v0 - margin, v1 + margin);
    });
    return boxes;
  }
};

// Whether a free-form face (its lies_on_samples `ts`: a lofted tool's side) lies on part face `g` where it covers it: of
// its sample points over `g` near its surface (within 50 atol: farther ones are other parts of the face), at least three
// and every one within `atol`, normals within 0.05 rad (a loft's side spans a wall's planes and cylinders, each only
// approximately: c2-variable-fillet-faceblend's held face blend, ~0.005 mm and ~0.009 rad off; a ball's side lofted over
// a small round's tight curve, c2-surf-workshop-knifehandle's Fillet 2 on the tip's round, 0.0014 mm and 0.04 rad off).
// Its largest distance in `dev`. (`gbox`: `g`'s box; points off it are not projected. `pg`: a projector onto `g`'s surface, `in_g` its
// classifier, each made here when null; `hull`: its surface's span boxes, made with them: a point farther from them than
// the reach (and a fiftieth) is not projected (c2-impeller-loft's Fillet 3: 50 of a run-on side's 75 ms projected onto the loft's
// 111-pole wall points millimetres off it). `taken`: the points found on a part face before, skipped (no other face holds
// them; c2-hunting-knife's Fillet 5 classified a side's points on its own face against the next cylinder, 2 ms); the
// points on `g` added when it lies on it.)
bool lies_on(const std::vector<std::pair<gp_Pnt, gp_Vec>>& ts, const TopoDS_Face& g, const Bnd_Box& gbox, double atol, double& dev,
             std::unique_ptr<GeomAPI_ProjectPointOnSurf>& pg, std::unique_ptr<BRepTopAdaptor_FClass2d>& in_g,
             FaceHull& hull, std::vector<bool>& taken)
{
  const TopoDS_Face               gf = TopoDS::Face(g.Oriented(TopAbs_FORWARD));
  const occ::handle<Geom_Surface> sg = BRep_Tool::Surface(gf);
  // (An offset face's points projected onto its basis surface, the offset's at that foot: its normals are the basis's,
  // so the nearest point is at the same parameters (c2-impeller-loft's housing, 131 of a run-on round's points: the
  // same distances to 1e-16 in 31 ms, not 95 ms through the offset's own evaluations).)
  const occ::handle<Geom_OffsetSurface> off = occ::down_cast<Geom_OffsetSurface>(sg);
  const occ::handle<Geom_Surface>       base = off ? off->BasisSurface() : sg;
  Bnd_Box                         near_g = gbox;
  near_g.Enlarge(50 * atol);
  std::vector<size_t> on;
  dev = 0;
  taken.resize(ts.size());
  // One point, its nearest on `g`'s surface at (ug, vg), d away: off the face, on it, or failing it.
  enum class At { Off, On, Fails };
  auto at = [&](size_t k, double ug, double vg, double d) {
    if (d > 50 * atol)
      return At::Off;
    if (!in_g)
      in_g = std::make_unique<BRepTopAdaptor_FClass2d>(gf, 1e-9);
    if (in_g->Perform(gp_Pnt2d(ug, vg), true) != TopAbs_IN)
      return At::Off;
    gp_Pnt qg;
    gp_Vec dug, dvg;
    sg->D1(ug, vg, qg, dug, dvg);
    const gp_Vec ng = dug.Crossed(dvg), nt = ts[k].second;
    return d > atol || nt.Magnitude() < 1e-300 || ng.Magnitude() < 1e-300 || !gp_Dir(nt).IsParallel(gp_Dir(ng), 0.05) ? At::Fails : At::On;
  };
  // (On a B-spline surface by its boxes first: a projection evaluates its whole grid, 0.6 ms a point on a lofted handle,
  // c2-hunting-knife's Fillet 8, 80 ms to find a side off it. Only what they leave open, and the farthest point on the
  // face, for its distance, are projected.)
  std::vector<size_t>                    open;
  std::vector<const SpanBox*>            near_t, near_q;
  bool                                   boxed = false, any_boxes = false;
  std::vector<std::pair<size_t, double>> found;
  double                                 most = 0;
  for (size_t k = 0; k < ts.size(); ++k)
  {
    const gp_Pnt& q = ts[k].first;
    if (taken[k] || near_g.IsOut(q))
      continue;
    // (An offset surface's points within its offset of the basis'.)
    const double reach = 51 * atol + (off ? std::abs(off->Offset()) : 0.0);
    // (The boxes any of the points can reach, once: a rim's ball meets a few of a loft's thousands.)
    if (!boxed)
    {
      boxed = true;
      const std::vector<SpanBox>& all = hull.of(gf, base);
      any_boxes = !all.empty();
      Bnd_Box pts;
      for (const auto& [p, n] : ts)
        pts.Add(p);
      pts.Enlarge(reach);
      for (const SpanBox& b : all)
      {
        Bnd_Box sb;
        sb.Update(b.x0, b.y0, b.z0, b.x1, b.y1, b.z1);
        if (!pts.IsOut(sb))
          near_t.push_back(&b);
      }
    }
    near_q.clear();
    for (const SpanBox* b : near_t)
      if (b->distance2(q) <= reach * reach)
        near_q.push_back(b);
    if (any_boxes && near_q.empty())
      continue;
    const std::optional<gp_Pnt2d> uv = any_boxes ? foot_by_boxes(base, near_q, q) : std::nullopt;
    if (!uv)
    {
      open.push_back(k);
      continue;
    }
    const double d = q.Distance(sg->Value(uv->X(), uv->Y()));
    switch (at(k, uv->X(), uv->Y(), d))
    {
      case At::Fails: return false;
      case At::Off: break;
      case At::On:
        found.emplace_back(k, d);
        most = std::max(most, d);
    }
  }
  for (const auto& [k, d] : found)
    if (d < most - std::max(1e-6 * most, 1e-9 * atol))
      on.push_back(k);
    else
      open.push_back(k);
  std::sort(open.begin(), open.end());
  for (const size_t k : open)
  {
    if (!pg)
    {
      const auto [a0, a1, b0, b1] = projector_bounds(gf);
      pg = std::make_unique<GeomAPI_ProjectPointOnSurf>();
      pg->Init(base, a0, a1, b0, b1);
    }
    GeomAPI_ProjectPointOnSurf& pr = *pg;
    const gp_Pnt&               q  = ts[k].first;
    pr.Perform(q);
    if (!pr.IsDone() || pr.NbPoints() == 0)
      continue;
    double ug, vg;
    pr.LowerDistanceParameters(ug, vg);
    const double d = off ? q.Distance(sg->Value(ug, vg)) : pr.LowerDistance();
    switch (at(k, ug, vg, d))
    {
      case At::Fails: return false;
      case At::Off: break;
      case At::On:
        dev = std::max(dev, d);
        on.push_back(k);
    }
  }
  if (on.size() < 3)
    return false;
  for (const size_t k : on)
    taken[k] = true;
  return true;
}

// A curve to split a face by: its 3D curve and its curve in the face's parameters, over [f, l].
struct Cut
{
  occ::handle<Geom_Curve>   c3;
  occ::handle<Geom2d_Curve> c2;
  double                    f = 0, l = 0;
  // At least this edge tolerance (a blend's touch edge: OCCT's, which later Shells read as its tangency's slack).
  double                    tol = 0;
  // The tool whose section it is, where known.
  size_t                    tool = SIZE_MAX;
};

// Whether every cut runs along the face's own boundary (a blend held to the face's edge takes it whole: a pocket's
// rim under c2-variable-fillet-faceblend's hold lines): nothing to split.
bool cuts_on_boundary(const TopoDS_Face& f, const std::vector<Cut>& cuts, double tol)
{
  TopoDS_Compound edges;
  BRep_Builder    b;
  b.MakeCompound(edges);
  for (TopExp_Explorer x(f, TopAbs_EDGE); x.More(); x.Next())
    b.Add(edges, x.Current());
  for (const Cut& c : cuts)
    for (const double t : {0.25, 0.5, 0.75})
    {
      BRepExtrema_DistShapeShape d(BRepBuilderAPI_MakeVertex(c.c3->Value(c.f + (c.l - c.f) * t)).Vertex(), edges);
      if (!d.IsDone() || d.Value() > std::max(10 * tol, c.tol))
        return false;
    }
  return !cuts.empty();
}

struct Split
{
  double        t;
  TopoDS_Vertex v;
};

// The vertex at `p` among `known` (within tol), or a new one.
TopoDS_Vertex vertex_at(const gp_Pnt& p, double merge, double tol, std::vector<TopoDS_Vertex>& known)
{
  const TopoDS_Vertex* best = nullptr;
  double               d    = merge;
  for (const TopoDS_Vertex& v : known)
    if (const double dv = BRep_Tool::Pnt(v).Distance(p); dv < d)
    {
      d    = dv;
      best = &v;
    }
  if (best != nullptr)
  {
    // (Its tolerance takes in the point: two faces' curves meeting their shared edge a hair apart.)
    if (1.01 * d > BRep_Tool::Tolerance(*best))
      BRep_Builder().UpdateVertex(*best, 1.01 * d);
    return *best;
  }
  TopoDS_Vertex v;
  BRep_Builder().MakeVertex(v, p, tol);
  known.push_back(v);
  return v;
}

// An edge on `face` over [t0, t1] of a cut, between v0 and v1.
TopoDS_Edge cut_edge(const Cut& c, double t0, double t1, const TopoDS_Vertex& v0, const TopoDS_Vertex& v1,
                     const TopoDS_Face& face, double tol)
{
  BRepBuilderAPI_MakeEdge mk(c.c3, v0, v1, t0, t1);
  if (!mk.IsDone())
    return TopoDS_Edge();
  TopoDS_Edge  e = mk.Edge();
  BRep_Builder b;
  b.UpdateEdge(e, c.c2, face, tol);
  b.Range(e, face, t0, t1);
  // (Its curve on the face is the projection's or the intersection's own: made to agree with the 3D curve.)
  b.SameRange(e, false);
  b.SameParameter(e, false);
  BRepLib::SameParameter(e, tol);
  if (!BRep_Tool::SameParameter(e))
    return TopoDS_Edge();
  if (c.tol > BRep_Tool::Tolerance(e))
    b.UpdateEdge(e, c.tol);
  return e;
}

// Sorted split parameters, those closer than `dt` merged.
void tidy(std::vector<Split>& s, double dt)
{
  std::sort(s.begin(), s.end(), [](const Split& a, const Split& b) { return a.t < b.t; });
  std::vector<Split> out;
  for (const Split& x : s)
    if (out.empty() || x.t - out.back().t > dt)
      out.push_back(x);
  s = out;
}

// A face's parameter plane: its boundary's curves, inside tests, crossings.
struct Domain
{
  TopoDS_Face face;
  struct Bound
  {
    TopoDS_Edge               e;
    occ::handle<Geom2d_Curve> c2;
    double                    f, l;
    std::vector<Split>        at;
  };
  std::vector<Bound>                       bounds;
  std::vector<double>                      shifts{0.0};
  double                                   u0 = 0, period = 0, tol2 = 1e-12;
  std::unique_ptr<BRepTopAdaptor_FClass2d> cls;

  bool init(const TopoDS_Face& f, double tol)
  {
    face = TopoDS::Face(f.Oriented(TopAbs_FORWARD));
    const BRepAdaptor_Surface sa(face, false);
    double                    u1, v0, v1;
    BRepTools::UVBounds(face, u0, u1, v0, v1);
    if (sa.IsUPeriodic())
    {
      period = sa.UPeriod();
      shifts = {-period, 0.0, period};
    }
    tol2 = std::max(std::min(sa.UResolution(tol), sa.VResolution(tol)), 1e-12);
    for (TopExp_Explorer x(face, TopAbs_EDGE); x.More(); x.Next())
    {
      const TopoDS_Edge e = TopoDS::Edge(x.Current());
      double            cf, cl;
      const occ::handle<Geom2d_Curve> c2 = BRep_Tool::CurveOnSurface(e, face, cf, cl);
      if (c2.IsNull())
        return false;
      bounds.push_back({e, c2, cf, cl, {}});
    }
    cls = std::make_unique<BRepTopAdaptor_FClass2d>(face, tol2);
    return true;
  }

  // `c2` moved into the face's period (by its middle).
  occ::handle<Geom2d_Curve> into_period(const occ::handle<Geom2d_Curve>& c2, double f, double l) const
  {
    if (period == 0)
      return c2;
    const double k = std::floor((c2->Value(0.5 * (f + l)).X() - u0) / period);
    return k == 0 ? c2 : occ::down_cast<Geom2d_Curve>(c2->Translated(gp_Vec2d(-k * period, 0)));
  }

  // The shift that puts `uv` inside the face, if one does.
  std::optional<double> inside(const gp_Pnt2d& uv) const
  {
    for (double sh : shifts)
      if (cls->Perform(gp_Pnt2d(uv.X() + sh, uv.Y()), false) == TopAbs_IN)
        return sh;
    return std::nullopt;
  }

  // Where two curves cross (both ways round a periodic face); false on an overlap.
  bool cross(const occ::handle<Geom2d_Curve>& a, double af, double al, const occ::handle<Geom2d_Curve>& b, double bf,
             double bl, const std::function<void(double, double)>& hit) const
  {
    for (double sh : shifts)
    {
      const occ::handle<Geom2d_Curve> bb = sh == 0 ? b : occ::down_cast<Geom2d_Curve>(b->Translated(gp_Vec2d(sh, 0)));
      // (Two curves whose boxes stand apart don't cross: 52 rims' cuts on one face each met every other's, 2 of 9.5 s.)
      Bnd_Box2d ba, bx;
      BndLib_Add2dCurve::Add(Geom2dAdaptor_Curve(a, af, al), tol2, ba);
      BndLib_Add2dCurve::Add(Geom2dAdaptor_Curve(bb, bf, bl), tol2, bx);
      if (ba.IsOut(bx))
        continue;
      const occ::handle<Geom2d_TrimmedCurve> ta = new Geom2d_TrimmedCurve(a, af, al), tb = new Geom2d_TrimmedCurve(bb, bf, bl);
      Geom2dAPI_InterCurveCurve ix(ta, tb, tol2);
      // (An overlap is one along most of `a`; a short tangent zone (a run-out meeting an edge at a shallow angle:
      // c2-variable-fillet-faceblend's under its walls) is one crossing, at its middle.)
      for (int k = 1; k <= ix.Intersector().NbSegments(); ++k)
      {
        const IntRes2d_IntersectionSegment& sg = ix.Intersector().Segment(k);
        if (!sg.HasFirstPoint() || !sg.HasLastPoint())
          return false;
        const double p0 = sg.FirstPoint().ParamOnFirst(), p1 = sg.LastPoint().ParamOnFirst();
        if (std::abs(p1 - p0) > 0.1 * std::abs(al - af))
          return false;
        hit(0.5 * (p0 + p1), 0.5 * (sg.FirstPoint().ParamOnSecond() + sg.LastPoint().ParamOnSecond()));
      }
      for (int k = 1; k <= ix.NbPoints(); ++k)
      {
        const IntRes2d_IntersectionPoint& ip = ix.Intersector().Point(k);
        hit(ip.ParamOnFirst(), ip.ParamOnSecond());
      }
    }
    return true;
  }
};

// `face` split by `cuts` (curves on its surface, ends on its boundary or inside it): the pieces, or none when it
// can't. A cut's end within `snap` of a boundary edge splits that edge there.
std::vector<TopoDS_Face> split_face(const TopoDS_Face& face_in, const std::vector<Cut>& cuts_in, double tol, double snap,
                                    std::vector<TopoDS_Vertex>& vertices)
{
  Domain d;
  if (!d.init(face_in, tol))
    return {};
  const TopoDS_Face&               face   = d.face;
  std::vector<Domain::Bound>&      bounds = d.bounds;
  std::vector<Cut>                 cuts   = cuts_in;
  std::vector<std::vector<Split>>  cut_at(cuts.size());
  for (size_t i = 0; i < cuts.size(); ++i)
  {
    cuts[i].c2 = d.into_period(cuts[i].c2, cuts[i].f, cuts[i].l);
    cut_at[i].push_back({cuts[i].f, vertex_at(cuts[i].c3->Value(cuts[i].f), snap, tol, vertices)});
    cut_at[i].push_back({cuts[i].l, vertex_at(cuts[i].c3->Value(cuts[i].l), snap, tol, vertices)});
  }
  // A crossing at a cut's end is that end (a run-out meets the boundary tangentially: its end is the better point).
  auto near_end = [&](size_t i, const gp_Pnt& p) -> const Split* {
    for (const Split& e : {cut_at[i][0], cut_at[i][1]})
      if (BRep_Tool::Pnt(e.v).Distance(p) < snap)
        return &cut_at[i][&e == &cut_at[i][0] ? 0 : 1];
    return nullptr;
  };
  // A cut along the face's own edge, or along another cut (two tools' end caps on one line): left out.
  {
    std::vector<bool> drop(cuts.size(), false);
    // (Or within `snap` of the boundary all along: a held blend's hold line, lofted, a few µm off the rim it follows.)
    TopoDS_Compound bound_edges;
    BRep_Builder    bb;
    bb.MakeCompound(bound_edges);
    for (const Domain::Bound& bd : bounds)
      bb.Add(bound_edges, bd.e);
    // (Within a fiftieth of its own length at most: a short touch curve near a narrow face's edge is a real cut, the
    // 0.43 mm round's edge on the side face at c2-surf-workshop-knifehandle's tip in Fillet 2.)
    auto along_boundary = [&](const Cut& c) {
      const double within = std::min(snap, 0.02 * c.c3->Value(c.f).Distance(c.c3->Value(c.l)));
      for (const double t : {0.1, 0.3, 0.5, 0.7, 0.9})
      {
        BRepExtrema_DistShapeShape dd(BRepBuilderAPI_MakeVertex(c.c3->Value(c.f + (c.l - c.f) * t)).Vertex(), bound_edges);
        if (!dd.IsDone() || dd.Value() > within)
          return false;
      }
      return true;
    };
    std::vector<int> why(cuts.size(), 0);
    for (size_t i = 0; i < cuts.size(); ++i)
    {
      drop[i] = along_boundary(cuts[i]);
      why[i]  = drop[i] ? 1 : 0;
      // (Shorter than the snap, its ends one vertex: a tool's end section just over the face's edge.)
      if (!drop[i] && cut_at[i][0].v.IsSame(cut_at[i][1].v) && cuts[i].c3->Value(0.5 * (cuts[i].f + cuts[i].l)).Distance(BRep_Tool::Pnt(cut_at[i][0].v)) < snap)
        drop[i] = true, why[i] = 1;
      for (const Domain::Bound& bd : bounds)
        if (!drop[i] && !d.cross(cuts[i].c2, cuts[i].f, cuts[i].l, bd.c2, bd.f, bd.l, [](double, double) {}))
          drop[i] = true, why[i] = 2;
      for (size_t j = 0; j < i && !drop[i]; ++j)
        if (!drop[j] && !d.cross(cuts[i].c2, cuts[i].f, cuts[i].l, cuts[j].c2, cuts[j].f, cuts[j].l, [](double, double) {}))
          drop[i] = true, why[i] = 3 + (int)j;
    }
    if (debug())
      for (size_t i = 0; i < cuts.size(); ++i)
        if (drop[i])
          std::fprintf(stderr, "    cut %zu dropped: %s (snap %.3e mm)\n", i, why[i] == 1 ? "along the boundary" : why[i] == 2 ? "along a boundary curve" : "along an earlier cut", snap * 1e3);
    if (debug())
      for (size_t i = 0; i < cuts.size(); ++i)
      {
        const gp_Pnt a = cuts[i].c3->Value(cuts[i].f), z = cuts[i].c3->Value(cuts[i].l);
        std::fprintf(stderr, "    cut %zu (%.3f %.3f %.3f) -> (%.3f %.3f %.3f) dropped %d\n", i, a.X() * 1e3, a.Y() * 1e3, a.Z() * 1e3, z.X() * 1e3, z.Y() * 1e3, z.Z() * 1e3, (int)drop[i]);
      }
    std::vector<Cut>                kept;
    std::vector<std::vector<Split>> kept_at;
    for (size_t i = 0; i < cuts.size(); ++i)
      if (!drop[i])
      {
        kept.push_back(cuts[i]);
        kept_at.push_back(cut_at[i]);
      }
    cuts   = kept;
    cut_at = kept_at;
  }
  for (size_t i = 0; i < cuts.size(); ++i)
  {
    // Its ends on the boundary.
    for (int end = 0; end < 2; ++end)
    {
      const gp_Pnt p = BRep_Tool::Pnt(cut_at[i][(size_t)end].v);
      // (On a corner of the face: that corner's own vertex, the cut joined to the boundary there; a new one at the same
      // point left it dangling, c2-surf-workshop-britatap's Fillet 1 on the bridge patches.)
      bool corner = false;
      for (const Domain::Bound& bd : bounds)
      {
        TopoDS_Vertex vf, vl;
        TopExp::Vertices(TopoDS::Edge(bd.e), vf, vl);
        for (const TopoDS_Vertex& v : {vf, vl})
          if (!corner && !v.IsNull() && BRep_Tool::Pnt(v).Distance(p) < snap)
          {
            cut_at[i][(size_t)end].v = v;
            corner = true;
          }
      }
      if (corner)
        continue;
      for (Domain::Bound& bd : bounds)
      {
        double                        f, l;
        const occ::handle<Geom_Curve> c = BRep_Tool::Curve(bd.e, f, l);
        if (c.IsNull())
          continue;
        GeomAPI_ProjectPointOnCurve pr(p, c, f, l);
        if (pr.NbPoints() == 0 || pr.LowerDistance() >= snap)
          continue;
        const TopoDS_Vertex& v = cut_at[i][(size_t)end].v;
        if (1.01 * pr.LowerDistance() > BRep_Tool::Tolerance(v))
          BRep_Builder().UpdateVertex(v, 1.01 * pr.LowerDistance());
        bd.at.push_back({pr.LowerDistanceParameter(), v});
      }
    }
    // Whether the cut runs within `snap` of boundary curve `c` from t to its nearer end: a crossing there is that end
    // (a round run on past a crease, tangent to the face past it: its side meets the crease tangentially, crossing
    // it 0.2 mm short of the corner on c2-surf-workshop-knifehandle's Fillet 3, an extra kinked vertex; on its input
    // in features_c the side leaves the crease from its start, 12 um off it 0.89 mm on, 48 % of the cut's chord).
    auto along_to_end = [&](size_t i, double t, const occ::handle<Geom_Curve>& c, double f, double l) {
      const double e = (t - cuts[i].f) < (cuts[i].l - t) ? cuts[i].f : cuts[i].l;
      if (c.IsNull() || cuts[i].c3->Value(t).Distance(cuts[i].c3->Value(e)) > 0.5 * cuts[i].c3->Value(cuts[i].f).Distance(cuts[i].c3->Value(cuts[i].l)))
        return false;
      double worst = 0;
      for (int k = 1; k <= 8; ++k)
      {
        GeomAPI_ProjectPointOnCurve pr(cuts[i].c3->Value(t + (e - t) * k / 8.0), c, f, l);
        worst = std::max(worst, pr.NbPoints() == 0 ? 1e9 : pr.LowerDistance());
      }
      return worst <= snap;
    };
    std::vector<Split> extra;
    for (Domain::Bound& bd : bounds)
      if (!d.cross(cuts[i].c2, cuts[i].f, cuts[i].l, bd.c2, bd.f, bd.l, [&](double t, double s) {
            const gp_Pnt p = cuts[i].c3->Value(t);
            if (const Split* e = near_end(i, p))
            {
              // (A closed cut starting beside the seam still ends at it: whole, it ran a hair past the face's parameters.)
              if (cut_at[i][0].v.IsSame(cut_at[i][1].v))
              {
                BRep_Builder().UpdateVertex(e->v, 1.01 * BRep_Tool::Pnt(e->v).Distance(p));
                extra.push_back({t, e->v});
              }
              return;
            }
            double                        bf, bl;
            const occ::handle<Geom_Curve> bc = BRep_Tool::Curve(bd.e, bf, bl);
            if (along_to_end(i, t, bc, bf, bl))
              return;
            const TopoDS_Vertex v = vertex_at(p, snap, tol, vertices);
            extra.push_back({t, v});
            bd.at.push_back({s, v});
          }))
        return {};
    for (size_t j = i + 1; j < cuts.size(); ++j)
      if (!d.cross(cuts[i].c2, cuts[i].f, cuts[i].l, cuts[j].c2, cuts[j].f, cuts[j].l, [&](double t, double s) {
            const TopoDS_Vertex v = vertex_at(cuts[i].c3->Value(t), snap, tol, vertices);
            extra.push_back({t, v});
            cut_at[j].push_back({s, v});
          }))
        return {};
    cut_at[i].insert(cut_at[i].end(), extra.begin(), extra.end());
  }
  BRep_Builder         b;
  ShapeList            edges;
  // The cuts' pieces inside the face, both ways round.
  for (size_t i = 0; i < cuts.size(); ++i)
  {
    tidy(cut_at[i], 1e-9 * (1 + std::abs(cuts[i].l - cuts[i].f)));
    for (size_t k = 0; k + 1 < cut_at[i].size(); ++k)
    {
      const double t0 = cut_at[i][k].t, t1 = cut_at[i][k + 1].t;
      if (cut_at[i][k].v.IsSame(cut_at[i][k + 1].v) && (t1 - t0) < 1e-6 * (cuts[i].l - cuts[i].f))
        continue;
      // (Nor the end of one past a crossing taken for the same vertex: a mitred corner's.)
      if (cut_at[i][k].v.IsSame(cut_at[i][k + 1].v) && cuts[i].c3->Value(t0).Distance(cuts[i].c3->Value(t1)) < snap
          && cuts[i].c3->Value(0.5 * (t0 + t1)).Distance(BRep_Tool::Pnt(cut_at[i][k].v)) < snap)
        continue;
      Cut                         c  = cuts[i];
      const std::optional<double> sh = d.inside(c.c2->Value(0.5 * (t0 + t1)));
      if (!sh)
        continue;
      if (*sh != 0)
        c.c2 = occ::down_cast<Geom2d_Curve>(c.c2->Translated(gp_Vec2d(*sh, 0)));
      const TopoDS_Edge e = cut_edge(c, t0, t1, cut_at[i][k].v, cut_at[i][k + 1].v, face, tol);
      if (e.IsNull())
        return {};
      edges.Append(e.Oriented(TopAbs_FORWARD));
      edges.Append(e.Oriented(TopAbs_REVERSED));
    }
  }
  if (edges.IsEmpty())
    return {face_in};
  // The boundary's edges, split where cuts end on them (a seam once, both ways round).
  std::vector<bool> done(bounds.size(), false);
  for (size_t m = 0; m < bounds.size(); ++m)
  {
    if (done[m])
      continue;
    std::vector<size_t> uses;
    std::vector<Split>  at;
    for (size_t o = m; o < bounds.size(); ++o)
      if (bounds[o].e.IsSame(bounds[m].e))
      {
        done[o] = true;
        uses.push_back(o);
        at.insert(at.end(), bounds[o].at.begin(), bounds[o].at.end());
      }
    const Domain::Bound& bd = bounds[m];
    if (at.empty())
    {
      for (size_t o : uses)
        edges.Append(bounds[o].e);
      continue;
    }
    TopoDS_Vertex vf, vl;
    TopExp::Vertices(TopoDS::Edge(bd.e.Oriented(TopAbs_FORWARD)), vf, vl);
    at.push_back({bd.f, vf});
    at.push_back({bd.l, vl});
    tidy(at, 1e-9 * (1 + std::abs(bd.l - bd.f)));
    // (The ends stay the edge's own.)
    at.front().v = vf;
    at.back().v  = vl;
    for (size_t k = 0; k + 1 < at.size(); ++k)
    {
      TopoDS_Edge piece = TopoDS::Edge(bd.e.Oriented(TopAbs_FORWARD).EmptyCopied());
      piece.Orientation(TopAbs_FORWARD);
      b.Add(piece, at[k].v.Oriented(TopAbs_FORWARD));
      b.Add(piece, at[k + 1].v.Oriented(TopAbs_REVERSED));
      b.Range(piece, at[k].t, at[k + 1].t);
      b.UpdateVertex(at[k].v, at[k].t, piece, BRep_Tool::Tolerance(at[k].v));
      b.UpdateVertex(at[k + 1].v, at[k + 1].t, piece, BRep_Tool::Tolerance(at[k + 1].v));
      // (Its curves on the faces checked over its own range: the input's can stray where BRepCheck's samples missed it,
      // 38 um on c2-surf-workshop-knifehandle's blade crease near the tip.)
      ShapeFix_Edge().FixSameParameter(piece);
      for (size_t o : uses)
        edges.Append(bounds[o].e.Orientation() == TopAbs_REVERSED ? piece.Reversed() : piece);
    }
  }
  BOPAlgo_BuilderFace bf;
  bf.SetFace(face);
  bf.SetShapes(edges);
  bf.SetContext(new IntTools_Context());
  bf.Perform();
  if (bf.HasErrors())
    return {};
  std::vector<TopoDS_Face> out;
  for (ShapeList::Iterator it(bf.Areas()); it.More(); it.Next())
  {
    TopoDS_Face f = TopoDS::Face(it.Value());
    out.push_back(face_in.Orientation() == TopAbs_REVERSED ? TopoDS::Face(f.Reversed()) : f);
  }
  return out;
}

// A point inside `f` and its outward normal there.
bool point_in(const TopoDS_Face& f, gp_Pnt& p, gp_Vec& n, const occ::handle<IntTools_Context>& ctx)
{
  gp_Pnt2d uv;
  if (BOPTools_AlgoTools3D::PointInFace(f, p, uv, ctx) != 0)
  {
    // (A cusp-shaped piece, two edges tangent at its corners: a step in from an edge's middle.)
    const TopoDS_Face        fw = TopoDS::Face(f.Oriented(TopAbs_FORWARD));
    BRepTopAdaptor_FClass2d  cls(fw, 1e-12);
    bool                     found = false;
    for (TopExp_Explorer x(fw, TopAbs_EDGE); x.More() && !found; x.Next())
    {
      const TopoDS_Edge e = TopoDS::Edge(x.Current());
      double            cf, cl;
      const occ::handle<Geom2d_Curve> c2 = BRep_Tool::CurveOnSurface(e, fw, cf, cl);
      if (c2.IsNull())
        continue;
      gp_Pnt2d m;
      gp_Vec2d t;
      c2->D1(0.5 * (cf + cl), m, t);
      if (t.Magnitude() < 1e-300)
        continue;
      if (e.Orientation() == TopAbs_REVERSED)
        t.Reverse();
      const gp_Vec2d left(-t.Y(), t.X());
      const double   len = c2->Value(cf).Distance(c2->Value(cl)) + 1e-300;
      for (double step : {1e-3, 1e-4, 1e-5, 1e-6})
      {
        const gp_Pnt2d q = m.Translated(left.Normalized() * (step * len));
        if (cls.Perform(q) == TopAbs_IN)
        {
          uv    = q;
          found = true;
          break;
        }
      }
    }
    if (!found)
      return false;
  }
  const BRepAdaptor_Surface s(f, false);
  gp_Pnt q;
  gp_Vec du, dv;
  s.D1(uv.X(), uv.Y(), q, du, dv);
  p = q;
  n = du.Crossed(dv);
  if (n.Magnitude() < 1e-300)
    return false;
  n.Normalize();
  if (f.Orientation() == TopAbs_REVERSED)
    n.Reverse();
  return true;
}

// A curve's curve on `surf` from its points' feet, each from the last, interpolated at the curve's own parameters; null
// where a foot is more than `gap` off (where GeomProjLib's projection fails).
occ::handle<Geom2d_Curve> curve_by_feet(const occ::handle<Geom_Curve>& c3, double f, double l, const occ::handle<Geom_Surface>& surf, double gap)
{
  ShapeAnalysis_Surface                      sas(surf);
  constexpr int                              N = 32;
  occ::handle<NCollection_HArray1<gp_Pnt2d>> uv = new NCollection_HArray1<gp_Pnt2d>(1, N + 1);
  occ::handle<NCollection_HArray1<double>>   ts = new NCollection_HArray1<double>(1, N + 1);
  gp_Pnt2d                                   last;
  for (int k = 0; k <= N; ++k)
  {
    const double t = f + (l - f) * k / N;
    const gp_Pnt2d was = last;
    last               = k == 0 ? sas.ValueOfUV(c3->Value(t), 1e-9) : sas.NextValueOfUV(last, c3->Value(t), 1e-9);
    // (Round a periodic surface the same way as the last foot: one on the far side of the seam swung the curve through
    // them back across the face, 51 mm off, the contact loop round c2-surf-workshop-knifehandle's handle in Fillet 1.)
    if (k > 0 && surf->IsUPeriodic())
      last.SetX(last.X() - surf->UPeriod() * std::round((last.X() - was.X()) / surf->UPeriod()));
    if (k > 0 && surf->IsVPeriodic())
      last.SetY(last.Y() - surf->VPeriod() * std::round((last.Y() - was.Y()) / surf->VPeriod()));
    if (sas.Gap() > gap)
    {
      if (debug())
        std::fprintf(stderr, "    curve by feet: point %d/%d %.3e mm off (allowed %.3e)\n", k, N, sas.Gap() * 1e3, gap * 1e3);
      return nullptr;
    }
    uv->SetValue(k + 1, last);
    ts->SetValue(k + 1, t);
  }
  Geom2dAPI_Interpolate ip(uv, ts, false, 1e-9);
  ip.Perform();
  if (!ip.IsDone())
    return nullptr;
  return occ::handle<Geom2d_Curve>(ip.Curve());
}

// `c` cut where it crosses the seam of a surface closed without being periodic (a loft's), each piece with its curve on
// its own side: projected whole, its curve there swung back across the face past the seam. `c` itself where it doesn't, or without `cut`.
std::vector<Cut> at_the_seam(const Cut& c, const occ::handle<Geom_Surface>& surf, bool cut)
{
  if (!cut)
    return {c};
  const bool u = surf->IsUClosed() && !surf->IsUPeriodic(), v = !u && surf->IsVClosed() && !surf->IsVPeriodic();
  if (!u && !v)
    return {c};
  double u0, u1, v0, v1;
  surf->Bounds(u0, u1, v0, v1);
  const double          lo = u ? u0 : v0, hi = u ? u1 : v1, round = hi - lo;
  ShapeAnalysis_Surface sas(surf);
  auto foot = [&](double t) { return sas.ValueOfUV(c.c3->Value(t), 1e-9); };
  auto across = [&](const gp_Pnt2d& p) { return u ? p.X() : p.Y(); };
  constexpr int       N = 64;
  std::vector<double> at{c.f};
  double              last = across(foot(c.f)), t0 = c.f;
  for (int k = 1; k <= N; ++k)
  {
    const double t = c.f + (c.l - c.f) * k / N, x = across(foot(t));
    if (std::abs(x - last) > 0.5 * round)
    {
      double a = t0, b = t;
      for (int i = 0; i < 50 && b - a > 1e-12 * (c.l - c.f); ++i)
      {
        const double m = 0.5 * (a + b);
        (std::abs(across(foot(m)) - last) > 0.5 * round ? b : a) = m;
      }
      at.push_back(0.5 * (a + b));
    }
    last = x;
    t0   = t;
  }
  at.push_back(c.l);
  if (at.size() == 2)
    return {c};
  std::vector<Cut> out;
  for (size_t i = 0; i + 1 < at.size(); ++i)
  {
    Cut p = c;
    p.f   = at[i];
    p.l   = at[i + 1];
    if (p.l - p.f < 1e-9 * (c.l - c.f))
      continue;
    occ::handle<NCollection_HArray1<gp_Pnt2d>> uv   = new NCollection_HArray1<gp_Pnt2d>(1, N + 1);
    occ::handle<NCollection_HArray1<double>>   ts   = new NCollection_HArray1<double>(1, N + 1);
    std::vector<gp_Pnt2d>                      q(N + 1);
    for (int k = 0; k <= N; ++k)
      q[k] = foot(p.f + (p.l - p.f) * k / N);
    // (From the middle outwards: a point on the seam has a foot on both sides.)
    auto beside = [&](int k, int from) {
      double x = across(q[k]);
      const double w = across(q[from]);
      if (std::abs(x - w) > 0.5 * round)
        x = w > 0.5 * (lo + hi) ? hi : lo;
      u ? q[k].SetX(x) : q[k].SetY(x);
    };
    for (int k = N / 2 + 1; k <= N; ++k)
      beside(k, k - 1);
    for (int k = N / 2 - 1; k >= 0; --k)
      beside(k, k + 1);
    for (int k = 0; k <= N; ++k)
    {
      uv->SetValue(k + 1, q[k]);
      ts->SetValue(k + 1, p.f + (p.l - p.f) * k / N);
    }
    Geom2dAPI_Interpolate ip(uv, ts, false, 1e-9);
    ip.Perform();
    if (!ip.IsDone())
      return {c};
    p.c2 = ip.Curve();
    out.push_back(p);
  }
  return out;
}

// `e`'s 3D curve and its curve on `face` (projected when it has none there).
bool cut_of(const TopoDS_Edge& e, const TopoDS_Face& face, Cut& c)
{
  double f, l;
  c.c3 = BRep_Tool::Curve(e, f, l);
  if (c.c3.IsNull())
  {
    if (debug())
      std::fprintf(stderr, "    cut_of: an edge with no 3D curve\n");
    return false;
  }
  c.f = f;
  c.l = l;
  double f2, l2;
  c.c2 = BRep_Tool::CurveOnSurface(e, face, f2, l2);
  if (!c.c2.IsNull() && std::abs(f2 - f) < 1e-9 && std::abs(l2 - l) < 1e-9)
    return true;
  // A circle about a surface of revolution's own axis: a line of constant v there, its u the circle's angle (a projection
  // onto a revolved surface takes ~3 ms: cf-snap-hook's Fillet 5, 16 of them).
  const BRepAdaptor_Surface sf(face, false);
  if (sf.GetType() == GeomAbs_SurfaceOfRevolution)
    if (const occ::handle<Geom_Circle> circle = occ::down_cast<Geom_Circle>(c.c3); !circle.IsNull())
    {
      const gp_Ax1 ax = sf.AxeOfRevolution();
      const gp_Ax1 ca = circle->Axis();
      const double tol = std::max(BRep_Tool::Tolerance(e), 1e-9);
      if (ca.Direction().IsParallel(ax.Direction(), 1e-9) && gp_Lin(ax).Distance(ca.Location()) < tol)
      {
        const occ::handle<Geom_Surface> surf = BRep_Tool::Surface(face);
        GeomAPI_ProjectPointOnSurf      pr(c.c3->Value(f), surf);
        if (pr.NbPoints() > 0 && pr.LowerDistance() < tol)
        {
          double u0, v0;
          pr.LowerDistanceParameters(u0, v0);
          gp_Pnt q;
          gp_Vec du, dv, t;
          surf->D1(u0, v0, q, du, dv);
          c.c3->D1(f, q, t);
          const double s = du.Dot(t) < 0 ? -1.0 : 1.0;
          const occ::handle<Geom2d_Curve> line(new Geom2d_Line(gp_Pnt2d(u0 - s * f, v0), gp_Dir2d(s, 0)));
          const double                    m = 0.5 * (f + l);
          const gp_Pnt2d                  uv = line->Value(m);
          if (surf->Value(uv.X(), uv.Y()).Distance(c.c3->Value(m)) < tol)
          {
            c.c2 = line;
            return true;
          }
        }
      }
    }
  c.c2 = GeomProjLib::Curve2d(c.c3, f, l, BRep_Tool::Surface(face));
  if (!c.c2.IsNull())
    return true;
  // Else its points' feet (c2-surf-workshop-knifehandle's Fillet 2 at the tip: a touch curve on a side face carried past
  // its edges, where the projection failed).
  c.c2 = curve_by_feet(c.c3, f, l, BRep_Tool::Surface(face), std::max(1e3 * BRep_Tool::Tolerance(e), 1e-6 * c.c3->Value(f).Distance(c.c3->Value(l))));
  return !c.c2.IsNull();
}

// Each vertex's tolerance raised to what it needs: its distance to its edges' ends (3D curves and curves on faces).
void fit_vertex_tolerances(const TopoDS_Shape& s)
{
  ShapeAncMap ef;
  TopExp::MapShapesAndUniqueAncestors(s, TopAbs_EDGE, TopAbs_FACE, ef);
  BRep_Builder b;
  for (int i = 1; i <= ef.Extent(); ++i)
  {
    const TopoDS_Edge& e = TopoDS::Edge(ef.FindKey(i));
    if (BRep_Tool::Degenerated(e))
      continue;
    for (TopExp_Explorer x(e, TopAbs_VERTEX); x.More(); x.Next())
    {
      const TopoDS_Vertex v = TopoDS::Vertex(x.Current());
      const gp_Pnt        p = BRep_Tool::Pnt(v);
      const double        t = BRep_Tool::Parameter(v, e);
      double              need = BRep_Tool::Tolerance(v);
      double              f, l;
      if (const occ::handle<Geom_Curve> c = BRep_Tool::Curve(e, f, l); !c.IsNull())
        need = std::max(need, 1.01 * c->Value(t).Distance(p));
      for (ShapeList::Iterator it(ef(i)); it.More(); it.Next())
      {
        const TopoDS_Face& face = TopoDS::Face(it.Value());
        for (const TopoDS_Edge& side : {e, TopoDS::Edge(e.Reversed())})
        {
          const occ::handle<Geom2d_Curve> pc = BRep_Tool::CurveOnSurface(side, face, f, l);
          if (pc.IsNull())
            continue;
          const gp_Pnt2d uv = pc->Value(BRep_Tool::Parameter(v, side, face));
          need              = std::max(need, 1.01 * BRep_Tool::Surface(face)->Value(uv.X(), uv.Y()).Distance(p));
        }
      }
      if (need > BRep_Tool::Tolerance(v))
        b.UpdateVertex(v, need);
    }
  }
}

// What BRepCheck finds wrong in `s` (debug output).
void print_check(const TopoDS_Shape& s)
{
  const BRepCheck_Analyzer an(s);
  for (TopAbs_ShapeEnum k : {TopAbs_VERTEX, TopAbs_EDGE, TopAbs_WIRE, TopAbs_FACE, TopAbs_SHELL, TopAbs_SOLID})
    for (TopExp_Explorer x(s, k); x.More(); x.Next())
    {
      const occ::handle<BRepCheck_Result> res = an.Result(x.Current());
      if (res.IsNull())
        continue;
      for (res->InitContextIterator(); res->MoreShapeInContext(); res->NextShapeInContext())
        for (const BRepCheck_Status st : res->StatusOnShape())
          if (st != BRepCheck_NoError)
          {
            std::ostringstream os;
            BRepCheck::Print(st, os);
            const TopoDS_Shape& ctx = res->ContextualShape();
            Bnd_Box bb;
            BRepBndLib::Add(x.Current(), bb);
            double a, b2, c, d, e, f;
            bb.Get(a, b2, c, d, e, f);
            std::fprintf(stderr, "  check: %s in %s [%.3f %.3f %.3f .. %.3f %.3f %.3f]: %s", TopAbs::ShapeTypeToString(k), TopAbs::ShapeTypeToString(ctx.ShapeType()), a * 1e3, b2 * 1e3, c * 1e3, d * 1e3, e * 1e3, f * 1e3, os.str().c_str());
            if (k == TopAbs_WIRE && ctx.ShapeType() == TopAbs_FACE)
              for (BRepTools_WireExplorer we(TopoDS::Wire(x.Current()), TopoDS::Face(ctx)); we.More(); we.Next())
              {
                double                          cf, cl;
                const occ::handle<Geom2d_Curve> pc = BRep_Tool::CurveOnSurface(we.Current(), TopoDS::Face(ctx), cf, cl);
                if (pc.IsNull())
                  continue;
                gp_Pnt2d p0 = pc->Value(cf), p1 = pc->Value(cl);
                if (we.Current().Orientation() == TopAbs_REVERSED)
                  std::swap(p0, p1);
                std::fprintf(stderr, "    uv (%.6f %.6f) -> (%.6f %.6f) tol %.2e\n", p0.X(), p0.Y(), p1.X(), p1.Y(), BRep_Tool::Tolerance(we.CurrentVertex()));
              }
          }
    }
}

} // namespace

std::pair<TopoDS_Shape, occ::handle<BRepTools_History>> blend_direct(const TopoDS_Shape& P, const std::vector<TopoDS_Shape>& tools,
                                                                     const std::vector<TopoDS_Shape>& rim, bool checked_after, bool mitred, bool adding)
{
  const KernelTimer timer("blend.direct");
  const bool        dbg = debug();
  auto              no  = [&](const char* why) {
    if (dbg)
      std::fprintf(stderr, "blend direct: %s\n", why);
    fail_op(std::string("direct blend: ") + why);
  };
  if (tools.empty() || tools.size() != rim.size())
    no("one rim edge a tool");
  Bnd_Box pb;
  BRepBndLib::Add(P, pb);
  const double size = std::sqrt(pb.SquareExtent());
  const double tol  = 1e-7 * size;
  // Where curves meet the same point (OCCT's blend faces are ~1e-6 m off their supports).
  double snap = (std::getenv("BD_SNAP") ? std::atof(std::getenv("BD_SNAP")) : 1e-4) * size;
  ShapeIMap    pfaces;
  TopExp::MapShapes(P, TopAbs_FACE, pfaces);
  ShapeAncMap pef;
  TopExp::MapShapesAndUniqueAncestors(P, TopAbs_EDGE, TopAbs_FACE, pef);
  std::vector<Bnd_Box> pboxes(pfaces.Extent() + 1);
  for (int i = 1; i <= pfaces.Extent(); ++i)
    BRepBndLib::Add(pfaces(i), pboxes[i]);
  // Each tool's blend faces, and the curves it puts on the part's faces.
  std::optional<KernelTimer> t_tools;
  t_tools.emplace("blend.direct.tools");
  std::vector<std::vector<TopoDS_Face>> blends(tools.size()), strip_faces(tools.size());
  std::map<int, std::vector<Cut>>       on_part;
  std::vector<std::vector<Cut>>         on_blend;
  std::vector<std::vector<int>>         coincident(tools.size());
  // A lofted side on part faces it only approximates: (side, part face) and how far off it is.
  std::vector<std::tuple<TopoDS_Face, int, double>> approx;
  auto on_face = [&](const TopoDS_Face& t, int j, double& slack) {
    slack = 0;
    if (same_surface(t, TopoDS::Face(pfaces(j)), 10 * tol))
      return true;
    for (const auto& [a, aj, d] : approx)
      if (aj == j && a.IsSame(t))
      {
        slack = d;
        return true;
      }
    return false;
  };
  // Planar faces where two tools meet (a held blend's pieces, end to end): inside the blends' region, no blend and no
  // cut.
  ShapeIMap                             internal;
  std::set<std::pair<size_t, size_t>>   meet; // (tools meeting there, lower first)
  {
    std::vector<std::pair<size_t, TopoDS_Face>> planes;
    for (size_t i = 0; i < tools.size(); ++i)
      for (TopExp_Explorer x(tools[i], TopAbs_FACE); x.More(); x.Next())
        if (BRepAdaptor_Surface(TopoDS::Face(x.Current()), false).GetType() == GeomAbs_Plane)
          planes.emplace_back(i, TopoDS::Face(x.Current()));
    for (size_t a = 0; a < planes.size(); ++a)
      for (size_t b = a + 1; b < planes.size(); ++b)
      {
        if (planes[a].first == planes[b].first)
          continue;
        // (Within 1e-6 rad: at a chain's vertex each piece's end section is a hair inside its own edge, an arc's ~1e-8
        // rad round.)
        const gp_Pln pa = BRepAdaptor_Surface(planes[a].second, false).Plane(), pb = BRepAdaptor_Surface(planes[b].second, false).Plane();
        if (!pa.Axis().Direction().IsParallel(pb.Axis().Direction(), 1e-6) || pa.Distance(pb.Location()) > 10 * tol)
          continue;
        Bnd_Box ba, bb;
        BRepBndLib::Add(planes[a].second, ba);
        BRepBndLib::Add(planes[b].second, bb);
        // (Not two tools' strips on one part face: those lie on it.)
        bool on_part_face = false;
        for (int j = 1; j <= pfaces.Extent() && !on_part_face; ++j)
          on_part_face = same_surface(planes[a].second, TopoDS::Face(pfaces(j)), 10 * tol);
        if (ba.IsOut(bb) || on_part_face)
          continue;
        internal.Add(planes[a].second);
        internal.Add(planes[b].second);
        meet.insert(std::minmax(planes[a].first, planes[b].first));
      }
    if (dbg && !internal.IsEmpty())
      std::fprintf(stderr, "blend direct: %d faces where tools meet\n", internal.Extent());
  }
  // Each tool face's part faces: on the same surface, or (a free-form side) lying on one, how far off. The tools in
  // parallel, each with its own projectors and classifiers (c2-hunting-knife's Fillet 5: 6 of its 15 ms one tool after
  // another); read below in the same order.
  struct Lies
  {
    int    j;
    bool   approx;
    double dev;
  };
  std::vector<std::vector<std::vector<Lies>>> lies(tools.size());
  std::vector<std::exception_ptr>             lies_failed(tools.size());
  std::vector<FaceHull>                       hl(pfaces.Extent() + 1);
  OSD_Parallel::For(0, (int)tools.size(), [&](int ti) {
    const size_t i = (size_t)ti;
    try
    {
      std::vector<std::unique_ptr<GeomAPI_ProjectPointOnSurf>> pj(pfaces.Extent() + 1);
      std::vector<std::unique_ptr<BRepTopAdaptor_FClass2d>>    cl(pfaces.Extent() + 1);
      for (TopExp_Explorer x(tools[i], TopAbs_FACE); x.More(); x.Next())
      {
        std::vector<Lies>& out = lies[i].emplace_back();
        const TopoDS_Face  t   = TopoDS::Face(x.Current());
        if (internal.Contains(t))
          continue;
        std::optional<std::vector<std::pair<gp_Pnt, gp_Vec>>> samples;
        std::vector<bool>                                     taken;
        Bnd_Box fb;
        BRepBndLib::Add(t, fb);
        fb.Enlarge(5e-3 * size);
        for (int j = 1; j <= pfaces.Extent(); ++j)
        {
          // (Only faces its box reaches: the generic same-surface test projects points, ~ms a pair.)
          if (fb.IsOut(pboxes[j]))
            continue;
          if (same_surface(t, TopoDS::Face(pfaces(j)), 10 * tol))
          {
            out.push_back({j, false, 0});
            continue;
          }
          if (!samples)
            samples = lies_on_samples(t);
          double dev = 0;
          if (lies_on(*samples, TopoDS::Face(pfaces(j)), pboxes[j], 1e-4 * size, dev, pj[j], cl[j], hl[j], taken))
            out.push_back({j, true, dev});
        }
      }
    }
    catch (...)
    {
      lies_failed[i] = std::current_exception();
    }
  });
  // The tools' curves on the part's faces, in order; those on a face a side only approximates (`within`: how
  // near it) get their curve on it below, side by side.
  struct Touch
  {
    int    j;
    Cut    c;
    double within = 0;
  };
  std::vector<Touch> touches;
  // (One projector per part face, made when first needed.)
  std::vector<std::unique_ptr<GeomAPI_ProjectPointOnSurf>> projectors(pfaces.Extent() + 1);
  for (size_t i = 0; i < tools.size(); ++i)
  {
    // (A tool's failure where its turn came one tool after another.)
    if (lies_failed[i])
      std::rethrow_exception(lies_failed[i]);
    ShapeIMap strips;
    size_t    fi = 0;
    for (TopExp_Explorer x(tools[i], TopAbs_FACE); x.More(); x.Next())
    {
      const TopoDS_Face t = TopoDS::Face(x.Current());
      const std::vector<Lies>& found = lies[i][fi++];
      if (internal.Contains(t))
        continue;
      bool on = false;
      for (const Lies& l : found)
      {
        if (l.approx)
        {
          approx.emplace_back(t, l.j, l.dev);
          if (dbg)
            std::fprintf(stderr, "blend direct: tool %zu's side lies on part face %d within %.2e mm\n", i, l.j, l.dev * 1e3);
        }
        on = true;
        if (std::find(coincident[i].begin(), coincident[i].end(), l.j) == coincident[i].end())
          coincident[i].push_back(l.j);
      }
      if (on)
        strips.Add(t);
      else
        blends[i].push_back(t);
    }
    if (blends[i].empty() || strips.IsEmpty())
      no("a tool with no blend face or none on the part");
    // Its sides on both faces of the edge it rounds: one off its face would leave the round to be cut against that
    // face, tangent to it along the spring line (seconds of intersection for a build that can't close: c2-hunting-
    // knife's Fillet 8 on a lean lofted handle, 6.9 s).
    // (Or on a face beside it, across an edge of it: its balls rolled on onto that face, c2-surf-workshop-britatap's
    // Fillet 1 onto the bridge patches.)
    auto of_rim = [&](const TopoDS_Shape& g) {
      const ShapeList* rf = pef.Seek(rim[i]);
      if (!rf)
        return false;
      for (ShapeList::Iterator it(*rf); it.More(); it.Next())
        if (it.Value().IsSame(g))
          return true;
      return false;
    };
    auto beside = [&](const TopoDS_Shape& f) {
      for (TopExp_Explorer x(f, TopAbs_EDGE); x.More(); x.Next())
        if (const ShapeList* fl = pef.Seek(x.Current()))
          for (ShapeList::Iterator it(*fl); it.More(); it.Next())
            if (const int j = pfaces.FindIndex(it.Value()); j > 0 && !it.Value().IsSame(f) && !of_rim(it.Value()) && std::find(coincident[i].begin(), coincident[i].end(), j) != coincident[i].end())
              return true;
      return false;
    };
    if (const ShapeList* rf = pef.Seek(rim[i]))
      for (ShapeList::Iterator it(*rf); it.More(); it.Next())
        if (const int j = pfaces.FindIndex(it.Value()); j > 0 && std::find(coincident[i].begin(), coincident[i].end(), j) == coincident[i].end() && !beside(it.Value()))
          no("a tool's side off a face of its edge");
    // A strip's edges where the tool's other face there is off its surface (a blend, an end cap): onto every part face
    // of that surface.
    ShapeAncMap tef;
    TopExp::MapShapesAndUniqueAncestors(tools[i], TopAbs_EDGE, TopAbs_FACE, tef);
    for (int s = 1; s <= strips.Extent(); ++s)
    {
      strip_faces[i].push_back(TopoDS::Face(strips(s)));
      for (TopExp_Explorer x(strips(s), TopAbs_EDGE); x.More(); x.Next())
      {
        const TopoDS_Edge e = TopoDS::Edge(x.Current());
        if (BRep_Tool::Degenerated(e))
          continue;
        // (Not between two strips where one only approximates its faces: that corner is the part's own edge, its
        // approximate copy no cut.)
        auto approximate = [&](const TopoDS_Shape& f) {
          return std::any_of(approx.begin(), approx.end(), [&](const auto& a) { return std::get<0>(a).IsSame(f); });
        };
        bool off = false;
        if (const ShapeList* fl = tef.Seek(e))
          for (ShapeList::Iterator it(*fl); it.More(); it.Next())
            off = off || (!it.Value().IsSame(strips(s)) && !internal.Contains(it.Value()) && !same_surface(TopoDS::Face(it.Value()), TopoDS::Face(strips(s)), 10 * tol) &&
                          !(strips.Contains(it.Value()) && (approximate(it.Value()) || approximate(strips(s)))));
        if (!off)
          continue;
        for (int j : coincident[i])
        {
          const TopoDS_Face g = TopoDS::Face(pfaces(j));
          double            slack = 0;
          if (!on_face(TopoDS::Face(strips(s)), j, slack))
            continue;
          Bnd_Box eb;
          BRepBndLib::Add(e, eb);
          if (eb.IsOut(pboxes[j]))
            continue;
          Cut c;
          // (On a face the side only approximates, its near stretches' curves below: all of it, run on past the face's
          // surface at a corner, has none there, live USER-FLOW-3's Fillet 1.)
          if (slack > 0)
            c.c3 = BRep_Tool::Curve(e, c.f, c.l);
          if (slack > 0 ? c.c3.IsNull() : !cut_of(e, g, c))
            no("a touch curve with no curve on its face");
          c.tol = std::max(BRep_Tool::Tolerance(e), 1.5 * slack);
          if (slack == 0)
          {
            touches.push_back({j, c});
            continue;
          }
          // (On a face the side only approximates: the stretches of the curve near its surface, each projected; a
          // loop round a wall would also bring the opposite wall's stretch onto a plane.)
          const occ::handle<Geom_Surface> sg = BRep_Tool::Surface(g);
          if (!projectors[j])
            projectors[j] = projector(g);
          GeomAPI_ProjectPointOnSurf* const pr = projectors[j].get();
          constexpr int                   M  = 400;
          double                          from = 0;
          bool                            open = false;
          // (Each point's foot searched from the last one's first, over the projector's bounds: a foot that near is
          // nearer than the threshold wherever the nearest one is; else the projector's search. Its global search for all
          // 401 points was 154 of c2-surf-workshop-knifehandle's Fillet 2's 191 ms of tools.)
          const double            reach = 5e-3 * size;
          const auto [a0, a1, b0, b1]  = projector_bounds(g);
          const GeomAdaptor_Surface ga(sg, a0, a1, b0, b1);
          Extrema_GenLocateExtPS  loc(ga, 1e-12, 1e-12);
          bool                    seeded = false;
          double                  su = 0, sv = 0;
          for (int m = 0; m <= M; ++m)
          {
            const double t = c.f + (c.l - c.f) * m / M;
            const gp_Pnt q = c.c3->Value(t);
            bool         close = false;
            if (seeded)
            {
              loc.Perform(q, su, sv, true);
              close = loc.IsDone() && loc.SquareDistance() < reach * reach;
              if (close)
                loc.Point().Parameter(su, sv);
            }
            if (!close)
            {
              pr->Perform(q);
              close  = pr->IsDone() && pr->NbPoints() > 0 && pr->LowerDistance() < reach;
              seeded = pr->IsDone() && pr->NbPoints() > 0;
              if (seeded)
                pr->LowerDistanceParameters(su, sv);
            }
            if (close && !open)
              from = m == 0 ? c.f : c.f + (c.l - c.f) * (m - 1) / M;
            if ((!close || m == M) && open)
            {
              Cut part = c;
              part.f   = from;
              part.l   = close ? c.l : t;
              // (Run on past a mitred corner: from where it leaves the face, not a reach past it, whose feet on the
              // face's border bent its curve there, crossing the corner's edge 0.16 mm off, live USER-FLOW-3's Fillet 1.)
              if (mitred)
              {
                const double most = std::max(5 * slack, 5 * tol), dt = (c.l - c.f) / M;
                auto         on   = [&](double x) {
                  pr->Perform(c.c3->Value(x));
                  return pr->IsDone() && pr->NbPoints() > 0 && pr->LowerDistance() < most;
                };
                auto leaves = [&](double end, double step) {
                  double in = end;
                  while (!on(in) && in + step > part.f && in + step < part.l)
                    in += step;
                  double out = in == end ? end : in - step;
                  for (int k = 0; k < 40 && in != out; ++k)
                    (on(0.5 * (in + out)) ? in : out) = 0.5 * (in + out);
                  return in;
                };
                const double f = leaves(part.f, dt), l = leaves(part.l, -dt);
                if (l - f < 1e-9 * (c.l - c.f) || !on(0.5 * (f + l)))
                {
                  open = close;
                  continue;
                }
                part.f = f;
                part.l = l;
              }
              // (Its ends a step past the reach.)
              const double dt = (c.l - c.f) / M;
              touches.push_back({j, part, reach + std::max(c.c3->Value(part.f).Distance(c.c3->Value(part.f + dt)), c.c3->Value(part.l - dt).Distance(c.c3->Value(part.l)))});
            }
            open = close;
          }
        }
      }
    }
  }
  OSD_Parallel::For(0, (int)touches.size(), [&](int n) {
    Touch& t = touches[(size_t)n];
    if (t.within <= 0)
      return;
    try
    {
      const occ::handle<Geom_Surface> sg = BRep_Tool::Surface(TopoDS::Face(pfaces(t.j)));
      t.c.c2 = GeomProjLib::Curve2d(t.c.c3, t.c.f, t.c.l, sg);
      if (t.c.c2.IsNull())
        t.c.c2 = curve_by_feet(t.c.c3, t.c.f, t.c.l, sg, t.within);
    }
    catch (...)
    {
      t.c.c2.Nullify();
    }
  });
  for (const Touch& t : touches)
  {
    if (t.c.c2.IsNull())
      no("a touch curve with no curve on its face");
    for (const Cut& p : at_the_seam(t.c, BRep_Tool::Surface(TopoDS::Face(pfaces(t.j))), adding))
      on_part[t.j].push_back(p);
  }
  t_tools.reset();
  // (A side only approximating its faces: its curves' ends and the run-outs' twice as loose.)
  if (!approx.empty())
    snap *= 2;
  // (Two rounds mitred at a corner reach its edge a little apart: one vertex between, as live's, 0.023 mm on
  // USER-FLOW-3's Fillet 1.)
  if (mitred)
    snap *= 2;
  const occ::handle<IntTools_Context> ctx = new IntTools_Context();
  // (A clean ray first, as for the tools; OCCT's classifier only where no ray was clean.)
  std::unique_ptr<BRepClass3d_SolidClassifier> in_part;
  std::unique_ptr<RayClassifier>               rays_part;
  const double                                 eps = 1e-5 * size;
  auto in_p = [&](const gp_Pnt& q) {
    const KernelTimer  t1("blend.direct.classify.part");
    if (!rays_part)
      rays_part = std::make_unique<RayClassifier>(P, tol, 10 * tol);
    const TopAbs_State by_rays = rays_part->Perform(q);
    if (by_rays == TopAbs_IN || by_rays == TopAbs_OUT)
      return by_rays == TopAbs_IN;
    if (!in_part)
      in_part = std::make_unique<BRepClass3d_SolidClassifier>(P);
    in_part->Perform(q, tol);
    return in_part->State() == TopAbs_IN;
  };
  // Each tool taken away (it lies in the part: a convex edge's round) or added (outside it: a concave edge's): by a
  // point just inside it beside a face it shares with the part.
  std::vector<bool> added(tools.size(), false);
  // By a part face the strip lies on, at a point inside it: the tool's outward normal there along the part's (a taken
  // tool's) or against it (an added one's). None when unsure.
  std::map<int, std::unique_ptr<BRepTopAdaptor_FClass2d>> part_cls;
  auto added_by_face = [&](size_t i, const TopoDS_Face& t, const gp_Pnt& q, const gp_Vec& n) -> std::optional<bool> {
    for (int j : coincident[i])
    {
      double slack = 0;
      if (!on_face(t, j, slack))
        continue;
      const TopoDS_Face          g = TopoDS::Face(pfaces(j));
      double u, v;
      // (By the face's span boxes where it has them: a projection searches all of a loft, 9 ms a rim.)
      const occ::handle<Geom_Surface> sg = BRep_Tool::Surface(g);
      std::vector<const SpanBox*>     boxes;
      for (const SpanBox& b : hl[j].of(g, sg))
        if (b.distance2(q) <= std::pow(10 * tol + slack, 2))
          boxes.push_back(&b);
      if (const std::optional<gp_Pnt2d> uv = boxes.empty() ? std::nullopt : foot_by_boxes(sg, boxes, q); uv && q.Distance(sg->Value(uv->X(), uv->Y())) <= 10 * tol + slack)
        u = uv->X(), v = uv->Y();
      else
      {
        GeomAPI_ProjectPointOnSurf pr(q, sg);
        if (pr.NbPoints() == 0 || pr.LowerDistance() > 10 * tol + slack)
          continue;
        pr.LowerDistanceParameters(u, v);
      }
      std::unique_ptr<BRepTopAdaptor_FClass2d>& cls = part_cls[j];
      if (!cls)
        cls = std::make_unique<BRepTopAdaptor_FClass2d>(g, 1e-9);
      if (cls->Perform(gp_Pnt2d(u, v), false) != TopAbs_IN)
        continue;
      gp_Pnt o;
      gp_Vec du, dv;
      BRep_Tool::Surface(g)->D1(u, v, o, du, dv);
      gp_Vec ng = du.Crossed(dv);
      if (ng.Magnitude() < 1e-300)
        continue;
      ng.Normalize();
      if (g.Orientation() == TopAbs_REVERSED)
        ng.Reverse();
      const double c = n.Dot(ng);
      if (std::abs(c) > 0.9)
        return c < 0;
    }
    return std::nullopt;
  };
  for (size_t i = 0; i < tools.size(); ++i)
  {
    // (Where the strip lies on the part: inside it on one side and out on the other; past the part's face both are out.)
    bool known = false;
    for (TopExp_Explorer x(tools[i], TopAbs_FACE); x.More() && !known; x.Next())
    {
      const TopoDS_Face t = TopoDS::Face(x.Current());
      if (std::find(blends[i].begin(), blends[i].end(), t) != blends[i].end())
        continue;
      const TopoDS_Face        fw = TopoDS::Face(t.Oriented(TopAbs_FORWARD));
      double                   u0, u1, v0, v1;
      BRepTools::UVBounds(fw, u0, u1, v0, v1);
      BRepTopAdaptor_FClass2d  cls(fw, 1e-9);
      const BRepAdaptor_Surface sf(fw, false);
      for (int k = 0; k < 25 && !known; ++k)
      {
        const gp_Pnt2d uv(u0 + (u1 - u0) * ((k % 5) + 0.5) / 5, v0 + (v1 - v0) * ((k / 5) + 0.5) / 5);
        if (cls.Perform(uv, false) != TopAbs_IN)
          continue;
        gp_Pnt q;
        gp_Vec du, dv;
        sf.D1(uv.X(), uv.Y(), q, du, dv);
        gp_Vec n = du.Crossed(dv);
        if (n.Magnitude() < 1e-300)
          continue;
        n.Normalize();
        if (t.Orientation() == TopAbs_REVERSED)
          n.Reverse();
        if (const std::optional<bool> by_face = added_by_face(i, t, q, n))
        {
          added[i] = *by_face;
          known    = true;
          break;
        }
        const bool in_inner = in_p(q.Translated(n * -eps)), in_outer = in_p(q.Translated(n * eps));
        if (in_inner == in_outer)
          continue;
        added[i] = in_outer;
        known    = true;
      }
    }
    // (No grid point on a strip (a thin ring on a plane, its parameter box mostly hole): a point inside each.)
    for (TopExp_Explorer x(tools[i], TopAbs_FACE); x.More() && !known; x.Next())
    {
      const TopoDS_Face t = TopoDS::Face(x.Current());
      gp_Pnt            q;
      gp_Vec            n;
      if (std::find(blends[i].begin(), blends[i].end(), t) != blends[i].end() || !point_in(t, q, n, ctx))
        continue;
      if (const std::optional<bool> by_face = added_by_face(i, t, q, n))
      {
        added[i] = *by_face;
        known    = true;
        break;
      }
      const bool in_inner = in_p(q.Translated(n * -eps)), in_outer = in_p(q.Translated(n * eps));
      if (in_inner != in_outer)
      {
        added[i] = in_outer;
        known    = true;
      }
    }
    if (!known)
      no("a tool with no point beside the part");
  }
  // A strip off the part's faces where the tool's own material side is the result's (a removed tool's end cap inside the
  // material, on a part face's plane past that face): one of its faces too.
  for (size_t i = 0; i < tools.size(); ++i)
    for (const TopoDS_Face& t : strip_faces[i])
    {
      gp_Pnt p;
      gp_Vec n;
      if (point_in(t, p, n, ctx) && in_p(p.Translated(n * eps)) != added[i])
        blends[i].push_back(t);
    }
  // The blends against the part's other faces and each other: real intersections.
  std::vector<TopoDS_Face> all_blends;
  std::vector<size_t>      blend_tool;
  for (size_t i = 0; i < tools.size(); ++i)
    for (const TopoDS_Face& f : blends[i])
    {
      all_blends.push_back(f);
      blend_tool.push_back(i);
    }
  on_blend.resize(all_blends.size());
  // Each face's parameter plane, made once.
  std::map<const TopoDS_TShape*, std::unique_ptr<Domain>> domains;
  bool frozen = false; // (while the sections run in parallel: only looked up)
  auto domain_of = [&](const TopoDS_Face& f) -> const Domain* {
    if (frozen)
    {
      const auto it = domains.find(f.TShape().get());
      return it == domains.end() || it->second->face.IsNull() ? nullptr : it->second.get();
    }
    std::unique_ptr<Domain>& d = domains[f.TShape().get()];
    if (!d)
    {
      d = std::make_unique<Domain>();
      if (!d->init(f, tol))
        d->face.Nullify();
    }
    return d->face.IsNull() ? nullptr : d.get();
  };
  auto section = [&](const TopoDS_Face& a, const TopoDS_Face& bface, std::vector<Cut>& on_a, std::vector<Cut>& on_b,
                     const std::vector<TopoDS_Vertex>* run_to) {
    if (coaxial_tori_apart(a, bface, tol))
      return true;
    // The surfaces' intersection within the faces' parameter boxes (each curve then trimmed to both faces).
    auto bounded = [](const TopoDS_Face& f) {
      double u0, u1, v0, v1;
      BRepTools::UVBounds(f, u0, u1, v0, v1);
      const double du = 1e-3 * (u1 - u0), dv = 1e-3 * (v1 - v0);
      return occ::handle<GeomAdaptor_Surface>(new GeomAdaptor_Surface(BRep_Tool::Surface(f), u0 - du, u1 + du, v0 - dv, v1 + dv));
    };
    GeomInt_IntSS ss;
    const auto    t_ss = std::chrono::steady_clock::now();
    ss.Perform(bounded(a), bounded(bface), tol, true, true, true);
    if (!ss.IsDone())
    {
      if (dbg)
        std::fprintf(stderr, "  IntSS not done\n");
      return false;
    }
    if (dbg)
      std::fprintf(stderr, "  section (%d x %d): %d lines, %.1f ms\n", (int)BRepAdaptor_Surface(a).GetType(), (int)BRepAdaptor_Surface(bface).GetType(), ss.NbLines(), std::chrono::duration<double, std::milli>(std::chrono::steady_clock::now() - t_ss).count());
    const Domain* pa = domain_of(a);
    const Domain* pb = domain_of(bface);
    if (pa == nullptr || pb == nullptr)
    {
      if (dbg)
        std::fprintf(stderr, "  no domain for the %s\n", pa == nullptr ? "part face" : "blend");
      return false;
    }
    const Domain &da = *pa, &db = *pb;
    // (A section edge as loose as the blend's own edges, as OCCT's Boolean leaves it.)
    double slack = 0;
    for (const Domain::Bound& bd : db.bounds)
      slack = std::max(slack, BRep_Tool::Tolerance(bd.e));
    for (int n = 1; n <= ss.NbLines(); ++n)
    {
      occ::handle<Geom_Curve> c3 = ss.Line(n);
      if (c3.IsNull() || !ss.HasLineOnS1(n) || !ss.HasLineOnS2(n))
      {
        if (dbg)
          std::fprintf(stderr, "  line %d with no curve on a face\n", n);
        return false;
      }
      // (Two blends' pieces that only touch at a corner both run into, the held contact of the corner piece between them:
      // a crossing just past that point (0.08 mm, c2-surf-workshop-knifehandle's Fillet 1 at its cap's bumps) is no
      // section.)
      if (run_to != nullptr)
      {
        auto at_shared_corner = [&](const gp_Pnt& p) {
          for (TopExp_Explorer x(a, TopAbs_VERTEX); x.More(); x.Next())
          {
            const gp_Pnt q = BRep_Tool::Pnt(TopoDS::Vertex(x.Current()));
            if (q.Distance(p) > 1e-3 * size)
              continue;
            for (TopExp_Explorer y(bface, TopAbs_VERTEX); y.More(); y.Next())
              if (BRep_Tool::Pnt(TopoDS::Vertex(y.Current())).Distance(q) < snap)
                return true;
          }
          return false;
        };
        if (at_shared_corner(c3->Value(c3->FirstParameter())) && at_shared_corner(c3->Value(c3->LastParameter())))
        {
          if (dbg)
            std::fprintf(stderr, "  line %d: a touch at a corner both blends run into\n", n);
          continue;
        }
      }
      occ::handle<Geom2d_Curve> la = ss.LineOnS1(n), lb = ss.LineOnS2(n);
      // Two blends tangent to each other where they meet a face they both touch: their section stops short of the
      // crossing of their touch curves there; it runs on to it.
      if (run_to != nullptr)
      {
        bool longer = false;
        for (const bool after : {false, true})
        {
          const gp_Pnt end = c3->Value(after ? c3->LastParameter() : c3->FirstParameter());
          const TopoDS_Vertex* best = nullptr;
          double               d    = 1e-3 * size;
          for (const TopoDS_Vertex& v : *run_to)
            if (const double dv = BRep_Tool::Pnt(v).Distance(end); dv < d)
            {
              d    = dv;
              best = &v;
            }
          occ::handle<Geom_BoundedCurve> bc = occ::down_cast<Geom_BoundedCurve>(c3);
          if (best == nullptr || d < snap || bc.IsNull())
            continue;
          // (Past the crossing already, it is cut there below: carried back to it, it would double back on itself.)
          if (GeomAPI_ProjectPointOnCurve on(BRep_Tool::Pnt(*best), c3); on.NbPoints() > 0 && on.LowerDistance() < 0.1 * snap)
            continue;
          bc = occ::down_cast<Geom_BoundedCurve>(bc->Copy());
          GeomLib::ExtendCurveToPoint(bc, BRep_Tool::Pnt(*best), 1, after);
          c3     = bc;
          longer = true;
        }
        if (longer)
        {
          la = GeomProjLib::Curve2d(c3, c3->FirstParameter(), c3->LastParameter(), BRep_Tool::Surface(a));
          lb = GeomProjLib::Curve2d(c3, c3->FirstParameter(), c3->LastParameter(), BRep_Tool::Surface(bface));
          if (la.IsNull() || lb.IsNull())
            return false;
        }
      }
      // A blend running out onto a part face at a shallow angle: the section stops short of the blend's boundary (its
      // touch curve) where that crosses the face (c2-variable-fillet-faceblend's run-out under the wall, ~0.06 mm); it
      // runs on to that crossing.
      if (run_to == nullptr)
      {
        const occ::handle<Geom_Curve>   c3_was = c3;
        const occ::handle<Geom2d_Curve> la_was = la, lb_was = lb;
        bool                            longer = false;
        for (const bool after : {false, true})
        {
          const gp_Pnt end  = c3->Value(after ? c3->LastParameter() : c3->FirstParameter());
          gp_Pnt       best;
          double       d    = 1e-3 * size;
          bool         near_bound = false;
          for (const Domain::Bound& bd : db.bounds)
          {
            double                        bf, bl;
            const occ::handle<Geom_Curve> bc = BRep_Tool::Curve(bd.e, bf, bl);
            if (bc.IsNull())
              continue;
            GeomAPI_ProjectPointOnCurve on(end, bc, bf, bl);
            if (on.NbPoints() == 0 || on.LowerDistance() >= 1e-3 * size)
              continue;
            if (on.LowerDistance() < snap)
            {
              near_bound = false;
              d          = 0;
              break;
            }
            near_bound = true;
            GeomAPI_IntCS ics(new Geom_TrimmedCurve(bc, bf, bl), BRep_Tool::Surface(a));
            for (int k = 1; ics.IsDone() && k <= ics.NbPoints(); ++k)
              if (const double dk = ics.Point(k).Distance(end); dk < d)
              {
                d    = dk;
                best = ics.Point(k);
              }
          }
          occ::handle<Geom_BoundedCurve> bc = occ::down_cast<Geom_BoundedCurve>(c3);
          if (!near_bound || d >= 1e-3 * size || d < snap || bc.IsNull())
            continue;
          bc = occ::down_cast<Geom_BoundedCurve>(bc->Copy());
          GeomLib::ExtendCurveToPoint(bc, best, 1, after);
          c3     = bc;
          longer = true;
        }
        if (longer)
        {
          la = GeomProjLib::Curve2d(c3, c3->FirstParameter(), c3->LastParameter(), BRep_Tool::Surface(a));
          lb = GeomProjLib::Curve2d(c3, c3->FirstParameter(), c3->LastParameter(), BRep_Tool::Surface(bface));
          // (Where it won't project, the section as it was.)
          if (la.IsNull() || lb.IsNull())
          {
            c3 = c3_was;
            la = la_was;
            lb = lb_was;
          }
        }
      }
      // A curve on a face whose parameter doesn't follow the line's (a plane's circle on a cylinder running the other
      // way round, its seam on the face's edge): projected again, by its points' feet, each from the last (GeomProjLib's
      // starts on the seam at 2 pi and stays there: 3.5 mm off in three_rounds_at_a_box_corner_meet_in_a_sphere). Not a
      // projection's own error (cf-snap-hook's Fillet 6: 1e-6 of the round's size off, its reprojection 320 ms of 430).
      for (occ::handle<Geom2d_Curve>* c2 : {&la, &lb})
      {
        const occ::handle<Geom_Surface> sf  = BRep_Tool::Surface(c2 == &la ? a : bface);
        bool                            off = false;
        for (const double w : {0.25, 0.5, 0.75})
        {
          const double   t  = c3->FirstParameter() + w * (c3->LastParameter() - c3->FirstParameter());
          const gp_Pnt2d uv = (*c2)->Value(t);
          off               = off || sf->Value(uv.X(), uv.Y()).Distance(c3->Value(t)) > 1e-3 * size;
        }
        if (!off)
          continue;
        if (dbg)
          std::fprintf(stderr, "  line %d: its curve on the %s face strays: projected again\n", n, c2 == &la ? "part's" : "blend's");
        *c2 = curve_by_feet(c3, c3->FirstParameter(), c3->LastParameter(), sf, 1e-6 * size);
        if (c2->IsNull())
          *c2 = GeomProjLib::Curve2d(c3, c3->FirstParameter(), c3->LastParameter(), sf);
        if (c2->IsNull())
          return false;
      }
      const double f = c3->FirstParameter(), l = c3->LastParameter();
      const occ::handle<Geom2d_Curve> ca = da.into_period(la, f, l), cb = db.into_period(lb, f, l);
      // Its pieces inside both faces: split where it crosses either's boundary (the second's first: a blend's boundary
      // is crossed square, the part's face's may be touched).
      std::vector<std::pair<double, int>> at{{f, 2}, {l, 2}};
      bool                                overlap = false;
      for (const Domain::Bound& bd : db.bounds)
        if (!db.cross(cb, f, l, bd.c2, bd.f, bd.l, [&](double t, double) { at.push_back({t, 0}); }))
          overlap = true;
      for (const Domain::Bound& bd : da.bounds)
        if (!da.cross(ca, f, l, bd.c2, bd.f, bd.l, [&](double t, double) { at.push_back({t, 1}); }))
          overlap = true;
      // (A line along a face's own edge (a tool's end cap meeting a face its edge lies on): nothing to put on either.)
      if (overlap)
        continue;
      std::sort(at.begin(), at.end(), [](const auto& x, const auto& y) { return x.first < y.first; });
      std::vector<std::pair<double, int>> kept;
      for (const auto& x : at)
      {
        if (!kept.empty() && c3->Value(x.first).Distance(c3->Value(kept.back().first)) < snap)
        {
          if (x.second < kept.back().second)
            kept.back() = x;
          continue;
        }
        kept.push_back(x);
      }
      for (size_t k = 0; k + 1 < kept.size(); ++k)
      {
        const double t0 = kept[k].first, t1 = kept[k + 1].first, tm = 0.5 * (t0 + t1);
        const std::optional<double> sa = da.inside(ca->Value(tm)), sb = db.inside(cb->Value(tm));
        if (!sa || !sb)
          continue;
        const occ::handle<Geom2d_Curve> pa = *sa == 0 ? ca : occ::down_cast<Geom2d_Curve>(ca->Translated(gp_Vec2d(*sa, 0)));
        const occ::handle<Geom2d_Curve> pb = *sb == 0 ? cb : occ::down_cast<Geom2d_Curve>(cb->Translated(gp_Vec2d(*sb, 0)));
        on_a.push_back(Cut{c3, pa, t0, t1, slack});
        on_b.push_back(Cut{c3, pb, t0, t1, slack});
      }
    }
    return true;
  };
  // The part's faces a tool's faces can cross: those beside its supports (sharing an edge with one), then those a cut
  // runs on to from there.
  std::vector<ShapeIMap> near_support(tools.size());
  ShapeAncMap            e2f;
  TopExp::MapShapesAndUniqueAncestors(P, TopAbs_EDGE, TopAbs_FACE, e2f);
  {
    for (size_t i = 0; i < tools.size(); ++i)
      for (int j : coincident[i])
        for (TopExp_Explorer x(pfaces(j), TopAbs_EDGE); x.More(); x.Next())
          if (const ShapeList* fl = e2f.Seek(x.Current()))
            for (ShapeList::Iterator it(*fl); it.More(); it.Next())
              near_support[i].Add(it.Value());
  }
  // The blends' sections with the part's faces near them: each pair on its own (OCCT's pool; the faces' parameter
  // planes made first, then only read), put on the faces in the pairs' order (cf-snap-hook's Fillet 6: 85 sections).
  struct Pair
  {
    int    j;
    size_t k;
    bool   ok = false;
    std::vector<Cut> on_a{}, on_b{};
  };
  std::vector<Pair>                pairs;
  std::set<std::pair<int, size_t>> paired;
  for (size_t k = 0; k < all_blends.size(); ++k)
  {
    Bnd_Box bb;
    BRepBndLib::Add(all_blends[k], bb);
    const size_t i = blend_tool[k];
    for (int j = 1; j <= pfaces.Extent(); ++j)
    {
      if (bb.IsOut(pboxes[j]) || std::find(coincident[i].begin(), coincident[i].end(), j) != coincident[i].end() || !near_support[i].Contains(pfaces(j)))
        continue;
      domain_of(TopoDS::Face(pfaces(j)));
      domain_of(all_blends[k]);
      pairs.push_back(Pair{j, k});
      paired.insert({j, k});
    }
  }
  for (size_t done = 0; done < pairs.size();)
  {
    const KernelTimer t1("blend.direct.sections");
    frozen = true;
    OSD_Parallel::For((int)done, (int)pairs.size(), [&](int n) {
      Pair& pr = pairs[(size_t)n];
      try
      {
        // (Rounds about one axis, one ending where the other does: IntSS took 150-210 ms for each such pair.)
        const TopoDS_Face& g = TopoDS::Face(pfaces(pr.j));
        const bool         tori = BRepAdaptor_Surface(g, false).GetType() == GeomAbs_Torus && BRepAdaptor_Surface(all_blends[pr.k], false).GetType() == GeomAbs_Torus;
        pr.ok = (tori && tangent_along_shared_circle(g, all_blends[pr.k], tol)) || section(g, all_blends[pr.k], pr.on_a, pr.on_b, nullptr);
      }
      catch (...)
      {
        pr.ok = false;
      }
    });
    frozen = false;
    // A cut that ends on an edge of its face runs on across it (a round over a slot's wall, on the slot's floor).
    const size_t last = pairs.size();
    for (; done < last; ++done)
    {
      const int    j = pairs[done].j;
      const size_t k = pairs[done].k, i = blend_tool[k];
      Bnd_Box      bb;
      for (const Cut& c : pairs[done].on_a)
        for (const double t : {c.f, c.l})
        {
          const gp_Pnt        p = c.c3->Value(t);
          const TopoDS_Vertex v = BRepBuilderAPI_MakeVertex(p);
          for (TopExp_Explorer x(pfaces(j), TopAbs_EDGE); x.More(); x.Next())
          {
            const ShapeList* fl = e2f.Seek(x.Current());
            if (fl == nullptr || fl->Extent() < 2)
              continue;
            std::vector<int> across;
            for (ShapeList::Iterator it(*fl); it.More(); it.Next())
              if (const int g = pfaces.FindIndex(it.Value()); g != j && paired.count({g, k}) == 0 && std::find(coincident[i].begin(), coincident[i].end(), g) == coincident[i].end())
                across.push_back(g);
            if (across.empty())
              continue;
            BRepExtrema_DistShapeShape d(v, x.Current());
            if (!d.IsDone() || d.Value() >= snap)
              continue;
            if (bb.IsVoid())
              BRepBndLib::Add(all_blends[k], bb);
            for (const int g : across)
            {
              paired.insert({g, k});
              if (bb.IsOut(pboxes[g]))
                continue;
              domain_of(TopoDS::Face(pfaces(g)));
              pairs.push_back(Pair{g, k});
            }
          }
        }
    }
  }
  // Whether a blend's boundary edge runs along an edge of part face `g` (a held blend's hold line on the pocket's rim:
  // the blend meets the pocket's wall only there, tangent to the top, and their section fails along it).
  auto meets_along_edge = [&](const TopoDS_Face& g, const TopoDS_Face& blend) {
    TopoDS_Compound gedges;
    BRep_Builder    bb;
    bb.MakeCompound(gedges);
    for (TopExp_Explorer x(g, TopAbs_EDGE); x.More(); x.Next())
      bb.Add(gedges, x.Current());
    for (TopExp_Explorer x(blend, TopAbs_EDGE); x.More(); x.Next())
    {
      double                        f, l;
      const occ::handle<Geom_Curve> c = BRep_Tool::Curve(TopoDS::Edge(x.Current()), f, l);
      if (c.IsNull())
        continue;
      bool along = true;
      for (const double t : {0.2, 0.5, 0.8})
      {
        BRepExtrema_DistShapeShape d(BRepBuilderAPI_MakeVertex(c->Value(f + (l - f) * t)).Vertex(), gedges);
        along = along && d.IsDone() && d.Value() < snap;
      }
      if (along)
        return true;
    }
    return false;
  };
  // Whether part face `j` supports another tool whose rim runs on from tool `i`'s, tangent, at a vertex they share: the
  // tangent chain's next support, which tool i's blend touches only at that vertex and whose section with it fails
  // (asm-welding-config's Fillet 5: a line's round beside the next B-spline edge's extruded side).
  auto supports_next_in_chain = [&](int j, size_t i) {
    for (size_t i2 = 0; i2 < tools.size(); ++i2)
    {
      if (i2 == i || std::find(coincident[i2].begin(), coincident[i2].end(), j) == coincident[i2].end())
        continue;
      for (TopExp_Explorer a(rim[i], TopAbs_VERTEX); a.More(); a.Next())
        for (TopExp_Explorer b(rim[i2], TopAbs_VERTEX); b.More(); b.Next())
        {
          if (!a.Current().IsSame(b.Current()))
            continue;
          const TopoDS_Vertex& v = TopoDS::Vertex(a.Current());
          const TopoDS_Edge &  e1 = TopoDS::Edge(rim[i]), &e2 = TopoDS::Edge(rim[i2]);
          gp_Pnt               q;
          gp_Vec               t1, t2;
          BRepAdaptor_Curve(e1).D1(BRep_Tool::Parameter(v, e1), q, t1);
          BRepAdaptor_Curve(e2).D1(BRep_Tool::Parameter(v, e2), q, t2);
          if (t1.Magnitude() > 0 && t2.Magnitude() > 0 && t1.IsParallel(t2, 1e-6))
            return true;
        }
    }
    return false;
  };
  for (Pair& pr : pairs)
  {
    if (!pr.ok && supports_next_in_chain(pr.j, blend_tool[pr.k]))
    {
      if (dbg)
        std::fprintf(stderr, "blend direct: part face %d supports blend %zu's tangent neighbour: they touch only at its end\n", pr.j, pr.k);
      continue;
    }
    if (!pr.ok && meets_along_edge(TopoDS::Face(pfaces(pr.j)), all_blends[pr.k]))
    {
      if (dbg)
        std::fprintf(stderr, "blend direct: part face %d meets blend %zu only along an edge\n", pr.j, pr.k);
      continue;
    }
    if (!pr.ok)
    {
      if (dbg)
        std::fprintf(stderr, "blend direct: section of part face %d (kind %d) with blend %zu (kind %d) failed\n", pr.j, (int)BRepAdaptor_Surface(TopoDS::Face(pfaces(pr.j))).GetType(), pr.k, (int)BRepAdaptor_Surface(all_blends[pr.k]).GetType());
      no("a blend's section with the part");
    }
    std::vector<Cut>& a = on_part[pr.j];
    for (Cut& c : pr.on_a)
      c.tool = blend_tool[pr.k];
    a.insert(a.end(), pr.on_a.begin(), pr.on_a.end());
    on_blend[pr.k].insert(on_blend[pr.k].end(), pr.on_b.begin(), pr.on_b.end());
  }
  // Inside a tool / the part.
  // (Made when first asked: rays answer most points.)
  std::vector<std::unique_ptr<BRepClass3d_SolidClassifier>> in_tool(tools.size());
  std::vector<Bnd_Box> tool_boxes(tools.size());
  for (size_t i = 0; i < tools.size(); ++i)
  {
    BRepBndLib::Add(tools[i], tool_boxes[i]);
    tool_boxes[i].Enlarge(snap);
  }
  // Inside another tool of the same kind (taken away / added).
  // (A clean ray decides: OCCT's classifier puts a family of points inside a lofted tool now and then, its ray through
  // one of the tool's edges (c2-variable-fillet-faceblend's pocket walls); OCCT's only where no ray was clean.)
  std::vector<std::unique_ptr<RayClassifier>> rays_in(tools.size());
  // Whether `p`, just off part face `j`, is beside one of tool `i`'s strips on that face (where the tool meets the face:
  // its blends cross only the part's other faces).
  std::map<const TopoDS_TShape*, std::unique_ptr<BRepTopAdaptor_FClass2d>> strip_cls;
  auto beside_strip = [&](const gp_Pnt& p, size_t i, int j) {
    for (const TopoDS_Face& t : strip_faces[i])
    {
      double slack = 0;
      if (!on_face(t, j, slack))
        continue;
      const TopoDS_Face          fw = TopoDS::Face(t.Oriented(TopAbs_FORWARD));
      GeomAPI_ProjectPointOnSurf pr(p, BRep_Tool::Surface(fw));
      double u, v;
      if (pr.NbPoints() > 0 && pr.LowerDistance() <= 2 * eps + slack)
        pr.LowerDistanceParameters(u, v);
      else
      {
        // (The projection can miss the foot beside `p` on a lofted side that runs all round, giving only the far wall's.)
        ShapeAnalysis_Surface near_by(BRep_Tool::Surface(fw));
        near_by.ValueOfUV(p, 0.1 * eps).Coord(u, v);
        if (near_by.Value(u, v).Distance(p) > 2 * eps + slack)
          continue;
      }
      std::unique_ptr<BRepTopAdaptor_FClass2d>& cls = strip_cls[t.TShape().get()];
      if (!cls)
        cls = std::make_unique<BRepTopAdaptor_FClass2d>(fw, 1e-9);
      if (cls->Perform(gp_Pnt2d(u, v), false) == TopAbs_IN)
        return true;
    }
    return false;
  };
  auto inside_kind = [&](const gp_Pnt& p, size_t skip, bool add, int j = 0) {
    for (size_t i = 0; i < tools.size(); ++i)
      if (i != skip && added[i] == add && !tool_boxes[i].IsOut(p))
      {
        if (j > 0 && std::find(coincident[i].begin(), coincident[i].end(), j) != coincident[i].end())
        {
          if (beside_strip(p, i, j))
            return true;
          // (A side can leave the face between its strip's ends: a ball on a torus' rim covers the face with nothing on
          // it, c2-impeller-loft's flange scallops.)
          if (!add)
            continue;
        }
        const KernelTimer t1("blend.direct.classify.tool");
        // (A ray ~0.1 ms, OCCT's classifier ~3 on a lofted tool.)
        if (!rays_in[i])
          rays_in[i] = std::make_unique<RayClassifier>(tools[i], tol, 10 * tol);
        const TopAbs_State by_rays = rays_in[i]->Perform(p);
        if (by_rays == TopAbs_IN)
          return true;
        if (by_rays == TopAbs_OUT)
          continue;
        if (!in_tool[i])
          in_tool[i] = std::make_unique<BRepClass3d_SolidClassifier>(tools[i]);
        in_tool[i]->Perform(p, tol);
        if (in_tool[i]->State() == TopAbs_IN)
          return true;
      }
    return false;
  };
  std::vector<TopoDS_Vertex>   vertices;
  HHist                        h = new BRepTools_History();
  // (A loft's side only approximating its faces: its blend's other boundary, a hold line, is as loose against the part's
  // edge there, ~0.01 mm on c2-variable-fillet-faceblend's pocket rim.)
  const double                 sew_tol = approx.empty() ? 10 * tol : 1e-4 * size;
  BRepBuilderAPI_Sewing        sew(sew_tol);
  std::vector<std::pair<TopoDS_Shape, TopoDS_Face>> made; // (from, piece)
  // A mitred corner's vertex: on the part's edge there, midway between where the two rounds reach it (live's: USER-FLOW-
  // 3's Fillet 1, 17.472 between 17.460 and 17.483).
  if (mitred)
  {
    ShapeIMap rims;
    for (const TopoDS_Shape& e : rim)
      rims.Add(e);
    ShapeIMap pedges;
    TopExp::MapShapes(P, TopAbs_EDGE, pedges);
    for (int m = 1; m <= pedges.Extent(); ++m)
    {
      const TopoDS_Edge e = TopoDS::Edge(pedges(m));
      TopoDS_Vertex     a, z;
      TopExp::Vertices(e, a, z);
      double                        f, l;
      const occ::handle<Geom_Curve> c = BRep_Tool::Curve(e, f, l);
      if (rims.Contains(e) || c.IsNull())
        continue;
      for (const TopoDS_Vertex& v : {a, z})
      {
        int at = 0;
        for (const TopoDS_Shape& r : rim)
          for (TopExp_Explorer x(r, TopAbs_VERTEX); x.More(); x.Next())
            at += x.Current().IsSame(v) ? 1 : 0;
        if (at != 2)
          continue;
        double lo = 1e300, hi = -1e300;
        for (const auto& [j, cuts] : on_part)
          for (const Cut& cut : cuts)
            for (const double t : {cut.f, cut.l})
            {
              GeomAPI_ProjectPointOnCurve pr(cut.c3->Value(t), c, f, l);
              if (pr.NbPoints() == 0 || pr.LowerDistance() > snap)
                continue;
              lo = std::min(lo, pr.LowerDistanceParameter());
              hi = std::max(hi, pr.LowerDistanceParameter());
            }
        if (lo < hi && c->Value(lo).Distance(c->Value(hi)) < snap)
        {
          vertices.push_back(BRepBuilderAPI_MakeVertex(c->Value(0.5 * (lo + hi))).Vertex());
          // (Taking in both rounds' crossings with the edge, with some to spare.)
          BRep_Builder().UpdateVertex(vertices.back(), 0.75 * c->Value(lo).Distance(c->Value(hi)));
        }
      }
    }
    if (dbg)
      for (const TopoDS_Vertex& v : vertices)
        std::fprintf(stderr, "blend direct: a mitre's corner at %.4f %.4f %.4f\n", BRep_Tool::Pnt(v).X() * 1e3, BRep_Tool::Pnt(v).Y() * 1e3, BRep_Tool::Pnt(v).Z() * 1e3);
  }
  // The part's faces: split where curves fall on them, the pieces kept outside every tool.
  Bnd_Box tb;
  for (const TopoDS_Shape& t : tools)
    BRepBndLib::Add(t, tb);
  for (int j = 1; j <= pfaces.Extent(); ++j)
  {
    const TopoDS_Face g = TopoDS::Face(pfaces(j));
    if (tb.IsOut(pboxes[j]))
    {
      sew.Add(g);
      continue;
    }
    const auto it = on_part.find(j);
    std::vector<TopoDS_Face> pieces;
    {
      const KernelTimer t1("blend.direct.split");
      pieces = it == on_part.end() ? std::vector<TopoDS_Face>{g} : split_face(g, it->second, tol, snap, vertices);
      if (pieces.empty() && it != on_part.end() && cuts_on_boundary(g, it->second, tol))
        pieces = {g};
      // (Two rounds' cuts leaving a corner within some um of each other come out wrong: what one tool cuts inside another
      // is gone anyway, so the face split again without those.)
      if (it != on_part.end() && it->second.size() > 1 && tools.size() > 1
          && !std::all_of(pieces.begin(), pieces.end(), [](const TopoDS_Face& p) { return BRepCheck_Analyzer(p).IsValid(); }))
      {
        std::vector<Cut> outer;
        for (const Cut& c : it->second)
        {
          const bool covered = c.tool != SIZE_MAX && !added[c.tool]
                               && inside_kind(c.c3->Value(c.f + 0.25 * (c.l - c.f)), c.tool, false) && inside_kind(c.c3->Value(0.5 * (c.f + c.l)), c.tool, false)
                               && inside_kind(c.c3->Value(c.f + 0.75 * (c.l - c.f)), c.tool, false);
          if (!covered)
            outer.push_back(c);
        }
        if (outer.size() < it->second.size())
          if (std::vector<TopoDS_Face> again = split_face(g, outer, tol, snap, vertices); !again.empty())
            pieces = again;
      }
    }
    if (dbg)
      std::fprintf(stderr, "blend direct: part face %d (%d): %zu curves, %zu pieces\n", j, (int)BRepAdaptor_Surface(g).GetType(), it == on_part.end() ? 0 : it->second.size(), pieces.size());
    if (pieces.empty())
      no("a part face that wouldn't split");
    int kept = 0;
    for (const TopoDS_Face& piece : pieces)
    {
      gp_Pnt p;
      gp_Vec n;
      if (dbg)
      {
        GProp_GProps gp;
        BRepGProp::SurfaceProperties(piece, gp);
        std::fprintf(stderr, "  piece area %.6f mm2, valid %d\n", gp.Mass() * 1e6, (int)BRepCheck_Analyzer(piece).IsValid());
        if (!BRepCheck_Analyzer(piece).IsValid())
          print_check(piece);
      }
      // (A piece with no area: where a tool's side runs out on a part face's edge, c2-surf-workshop-knifehandle's Fillet
      // 2 at the tip.)
      {
        GProp_GProps gp;
        BRepGProp::SurfaceProperties(piece, gp);
        if (gp.Mass() < tol * tol)
        {
          if (dbg)
            std::fprintf(stderr, "    dropped: no area\n");
          continue;
        }
      }
      if (!point_in(piece, p, n, ctx))
        no("a piece with no point inside");
      // (A piece on a taken tool's face goes with it (just inside the material); one an added tool covers, too (just
      // outside).)
      if (inside_kind(p.Translated(n * -eps), tools.size(), false, j) || inside_kind(p.Translated(n * eps), tools.size(), true, j))
      {
        if (dbg)
          std::fprintf(stderr, "    dropped: its point (%.3f %.3f %.3f) is in a tool\n", p.X() * 1e3, p.Y() * 1e3, p.Z() * 1e3);
        continue;
      }
      ++kept;
      sew.Add(piece);
      if (!piece.IsSame(g))
        made.push_back({g, piece});
    }
    if (kept == 0)
      h->Remove(g);
  }
  // Blends against each other (after the part's faces: their touch curves' crossings are known), each pair on its own as
  // the part's.
  std::vector<Pair> blend_pairs;
  {
    std::vector<Bnd_Box> bboxes(all_blends.size());
    for (size_t k = 0; k < all_blends.size(); ++k)
      BRepBndLib::Add(all_blends[k], bboxes[k]);
    for (size_t k = 0; k < all_blends.size(); ++k)
      for (size_t m = k + 1; m < all_blends.size(); ++m)
      {
        if (blend_tool[m] == blend_tool[k] || bboxes[k].IsOut(bboxes[m]))
          continue;
        domain_of(all_blends[k]);
        domain_of(all_blends[m]);
        blend_pairs.push_back(Pair{(int)m, k});
      }
  }
  {
    const KernelTimer t_bb("blend.direct.section.blends");
    frozen = true;
    OSD_Parallel::For(0, (int)blend_pairs.size(), [&](int n) {
      Pair&        pr = blend_pairs[(size_t)n];
      const size_t k = pr.k, m = (size_t)pr.j;
      try
      {
        // (Two pieces of a held blend, end to end: they meet along their shared section, its slope there each loft's
        // own.)
        const bool ends_meet = meet.count(std::minmax(blend_tool[k], blend_tool[m])) > 0;
        if (ends_meet ? tangent_along_shared_circle(all_blends[k], all_blends[m], 100 * tol, M_PI / 2) || share_end_curve(all_blends[k], all_blends[m], 100 * tol)
                      : tangent_along_shared_circle(all_blends[k], all_blends[m], tol))
        {
          if (dbg)
            std::fprintf(stderr, "  section of blends %zu and %zu: tangent along their shared circle\n", k, m);
          pr.ok = true;
          return;
        }
        pr.ok = section(all_blends[k], all_blends[m], pr.on_a, pr.on_b, &vertices);
      }
      catch (...)
      {
        pr.ok = false;
      }
    });
    frozen = false;
  }
  for (const Pair& pr : blend_pairs)
  {
    if (!pr.ok)
      no("two blends' section");
    on_blend[pr.k].insert(on_blend[pr.k].end(), pr.on_a.begin(), pr.on_a.end());
    on_blend[(size_t)pr.j].insert(on_blend[(size_t)pr.j].end(), pr.on_b.begin(), pr.on_b.end());
  }
  for (size_t k = 0; k < all_blends.size(); ++k)
  {
    std::vector<TopoDS_Face> pieces;
    {
      const KernelTimer t1("blend.direct.split");
      pieces = on_blend[k].empty() ? std::vector<TopoDS_Face>{all_blends[k]} : split_face(all_blends[k], on_blend[k], tol, snap, vertices);
    }
    if (dbg)
      std::fprintf(stderr, "blend direct: blend %zu of tool %zu: %zu curves, %zu pieces\n", k, blend_tool[k], on_blend[k].size(), pieces.size());
    if (pieces.empty())
      no("a blend face that wouldn't split");
    for (const TopoDS_Face& piece : pieces)
    {
      gp_Pnt p;
      gp_Vec n;
      if (!point_in(piece, p, n, ctx))
        no("a blend piece with no point inside");
      // A taken tool's face is kept where the material is beside it, an added one's where air is (just outside the tool,
      // and not inside another of its kind: two tools' faces on one plane go).
      const size_t i = blend_tool[k];
      const gp_Pnt q = p.Translated(n * eps);
      if (in_p(q) == added[i] || inside_kind(q, i, added[i]))
        continue;
      // (A tool's flat end cap thinner than the sewing tolerance: the sewing shuts it.)
      if (BRepAdaptor_Surface(piece, false).GetType() == GeomAbs_Plane)
      {
        GProp_GProps ga, gl;
        BRepGProp::SurfaceProperties(piece, ga);
        BRepGProp::LinearProperties(piece, gl);
        if (2 * ga.Mass() < sew_tol * gl.Mass())
          continue;
      }
      // (A taken tool's faces face out of it, into what is left: turned round.)
      const TopoDS_Face f = added[i] ? piece : TopoDS::Face(piece.Reversed());
      sew.Add(f);
      made.push_back({rim[blend_tool[k]], f});
    }
  }
  {
    const KernelTimer t2("blend.direct.sew");
    sew.Perform();
  }
  if (dbg)
    for (int i = 1; i <= sew.NbFreeEdges(); ++i)
    {
      Bnd_Box bb;
      BRepBndLib::Add(sew.FreeEdge(i), bb);
      double a, b2, c, d, e, f;
      bb.Get(a, b2, c, d, e, f);
      std::fprintf(stderr, "  free edge [%.4f %.4f %.4f .. %.4f %.4f %.4f]\n", a * 1e3, b2 * 1e3, c * 1e3, d * 1e3, e * 1e3, f * 1e3);
    }
  TopoDS_Shell shell;
  int          shells = 0;
  for (TopExp_Explorer x(sew.SewedShape(), TopAbs_SHELL); x.More(); x.Next())
  {
    shell = TopoDS::Shell(x.Current());
    ++shells;
  }
  if (shells != 1)
    no("the faces didn't sew into one shell");
  BRepBuilderAPI_MakeSolid ms(shell);
  if (!ms.IsDone())
    no("no solid");
  TopoDS_Solid solid = ms.Solid();
  BRepLib::OrientClosedSolid(solid);
  fit_vertex_tolerances(solid);
  BRepLib::UpdateTolerances(solid);
  // (Smooth edges marked so: a blend's touch edges are G1, as OCCT's blends and Booleans mark them for later Shells.)
  BRepLib::EncodeRegularity(solid, 1e-4);
  bool valid = checked_after;
  if (!checked_after)
  {
    const KernelTimer t1("blend.direct.check");
    valid = BRepCheck_Analyzer(solid).IsValid();
  }
  if (!valid)
  {
    if (dbg)
      print_check(solid);
    no("an invalid solid");
  }
  // History: the part's faces' pieces Modified, the blends Generated from their rim edges, through the sewing.
  for (const auto& [from, piece] : made)
  {
    const TopoDS_Shape s = sew.IsModified(piece) ? sew.Modified(piece) : piece;
    if (from.ShapeType() == TopAbs_EDGE)
      h->AddGenerated(from, s);
    else
      h->AddModified(from, s);
  }
  for (int j = 1; j <= pfaces.Extent(); ++j)
    if (sew.IsModified(pfaces(j)))
      h->AddModified(pfaces(j), sew.Modified(pfaces(j)));
  if (dbg)
  {
    GProp_GProps g;
    BRepGProp::VolumeProperties(solid, g);
    double tv = 0, te = 0;
    for (TopExp_Explorer x(solid, TopAbs_VERTEX); x.More(); x.Next())
      tv = std::max(tv, BRep_Tool::Tolerance(TopoDS::Vertex(x.Current())));
    for (TopExp_Explorer x(solid, TopAbs_EDGE); x.More(); x.Next())
      te = std::max(te, BRep_Tool::Tolerance(TopoDS::Edge(x.Current())));
    std::fprintf(stderr, "blend direct: largest tolerances: vertex %.3e, edge %.3e\n", tv, te);
    std::fprintf(stderr, "blend direct: %d faces, volume %.6f\n", [&] { ShapeIMap m; TopExp::MapShapes(solid, TopAbs_FACE, m); return m.Extent(); }(), g.Mass() * 1e9);
  }
  return {solid, h};
}

OpOut op_blend_direct(const OcShape& part, const OcShapeList& tools_in, const OcShapeList& rims, bool mitred, bool adding)
{
  require_non_null(part.shape, "part");
  {
    std::vector<TopoDS_Shape> all{part.shape};
    all.insert(all.end(), tools_in.items.begin(), tools_in.items.end());
    dump_op("blend_direct", compound_of(all), to_vec(rims), "blend_direct");
  }
  // (On a copy: the pieces' vertices get parameters on new edges. The same sub-shapes in the same order.)
  BRepBuilderAPI_Copy             copy(part.shape, true, false);
  const TopoDS_Shape              P     = copy.Shape();
  std::vector<TopoDS_Shape>       rim   = to_vec(rims);
  for (TopoDS_Shape& e : rim)
    e = copy.ModifiedShape(e);
  const auto [solid, h] = blend_direct(P, to_vec(tools_in), rim, false, mitred, adding);
  return make_result({P}, solid, h.get());
}

} // namespace noshape
