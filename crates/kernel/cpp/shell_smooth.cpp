// The inner wall of a Shell whose kept faces all run smoothly into each other: their simple offset is one whole sheet. A
// strip along each of its open edges, in the sheet's own direction, takes it past the opening; the openings' faces cut it.
#include "shell_smooth.hpp"
#include "shell_sheets.hpp"

#include <algorithm>
#include <array>
#include <cmath>
#include <iterator>
#include <map>

#include <BOPAlgo_Builder.hxx>
#include <BOPTools_AlgoTools.hxx>
#include <BRepAdaptor_Curve.hxx>
#include <BRepAdaptor_Curve2d.hxx>
#include <BRepAdaptor_Surface.hxx>
#include <BRepBndLib.hxx>
#include <BRepBuilderAPI_MakeVertex.hxx>
#include <BRepCheck_Analyzer.hxx>
#include <BRepExtrema_DistShapeShape.hxx>
#include <BRepLProp_SLProps.hxx>
#include <BRepTools.hxx>
#include <BRepTools_Modification.hxx>
#include <BRepTools_Modifier.hxx>
#include <BRep_Builder.hxx>
#include <BRep_Tool.hxx>
#include <BSplCLib.hxx>
#include <Bnd_Box.hxx>
#include <Geom2d_BSplineCurve.hxx>
#include <Geom2d_Line.hxx>
#include <GeomAPI_Interpolate.hxx>
#include <Geom_BSplineCurve.hxx>
#include <Geom_BSplineSurface.hxx>
#include <Geom_Line.hxx>
#include <Geom_OffsetSurface.hxx>
#include <Geom_Plane.hxx>
#include <Geom_RectangularTrimmedSurface.hxx>
#include <Geom_TrimmedCurve.hxx>
#include <IntTools_Context.hxx>
#include <NCollection_Array1.hxx>
#include <NCollection_Array2.hxx>
#include <NCollection_HArray1.hxx>
#include <TopExp.hxx>
#include <TopExp_Explorer.hxx>
#include <TopoDS.hxx>
#include <TopoDS_Edge.hxx>
#include <TopoDS_Iterator.hxx>
#include <TopoDS_Vertex.hxx>
#include <TopoDS_Wire.hxx>

namespace noshape {
namespace {

constexpr int    DEGREE  = 5;
constexpr double FIT_TOL = 5e-8;

// The spline's knots once more with each one's multiplicity: C1 at the inner ones, as an offset is.
std::vector<double> flat_knots(const std::vector<double>& knots)
{
  std::vector<double> flat(DEGREE + 1, knots.front());
  for (size_t i = 1; i + 1 < knots.size(); ++i)
    flat.insert(flat.end(), DEGREE - 1, knots[i]);
  flat.insert(flat.end(), DEGREE + 1, knots.back());
  return flat;
}

std::vector<double> greville_points(const std::vector<double>& flat)
{
  std::vector<double> points;
  for (size_t i = 0; i + DEGREE + 1 < flat.size(); ++i)
  {
    double sum = 0;
    for (int k = 1; k <= DEGREE; ++k)
      sum += flat[i + k];
    points.push_back(std::clamp(sum / DEGREE, flat.front(), flat.back()));
  }
  return points;
}

// `rows` rows of points, one after another at each parameter, to the poles of the splines through them.
bool interpolate(const std::vector<double>& flat, const std::vector<double>& params, int rows, std::vector<double>& points)
{
  int                        bad = 0;
  NCollection_Array1<double> knots(flat[0], 1, (int)flat.size()), at(params[0], 1, (int)params.size());
  NCollection_Array1<int>    order(1, (int)params.size());
  order.Init(0);
  BSplCLib::Interpolate(DEGREE, knots, at, order, 3 * rows, points[0], bad);
  return bad == 0;
}

occ::handle<Geom_BSplineSurface> spline_through(const Geom_Surface& S, const std::vector<double> (&knots)[2])
{
  const std::vector<double> flat[2] = {flat_knots(knots[0]), flat_knots(knots[1])};
  const std::vector<double> at[2]   = {greville_points(flat[0]), greville_points(flat[1])};
  const int                 nu = (int)at[0].size(), nv = (int)at[1].size();
  if ((double)nu * nv > 4e5)
    return {};
  const size_t        size = (size_t)nu * nv * 3;
  std::vector<double> by_u(size), by_v(size);
  for (int i = 0; i < nu; ++i)
    for (int j = 0; j < nv; ++j)
    {
      const gp_Pnt p = S.Value(at[0][i], at[1][j]);
      for (int c = 0; c < 3; ++c)
        by_u[((size_t)i * nv + j) * 3 + c] = p.Coord(c + 1);
    }
  if (!interpolate(flat[0], at[0], nv, by_u))
    return {};
  for (int i = 0; i < nu; ++i)
    for (int j = 0; j < nv; ++j)
      for (int c = 0; c < 3; ++c)
        by_v[((size_t)j * nu + i) * 3 + c] = by_u[((size_t)i * nv + j) * 3 + c];
  if (!interpolate(flat[1], at[1], nu, by_v))
    return {};
  NCollection_Array2<gp_Pnt> poles(1, nu, 1, nv);
  for (int i = 0; i < nu; ++i)
    for (int j = 0; j < nv; ++j)
    {
      const double* p = &by_v[((size_t)j * nu + i) * 3];
      poles(i + 1, j + 1).SetCoord(p[0], p[1], p[2]);
    }
  const int                  ku = (int)knots[0].size(), kv = (int)knots[1].size();
  NCollection_Array1<double> uk(knots[0][0], 1, ku), vk(knots[1][0], 1, kv);
  NCollection_Array1<int>    um(1, ku), vm(1, kv);
  um.Init(DEGREE - 1), vm.Init(DEGREE - 1);
  um(1) = um(ku) = vm(1) = vm(kv) = DEGREE + 1;
  return new Geom_BSplineSurface(poles, uk, vk, um, vm, DEGREE, DEGREE);
}

// An offset surface over a range of its parameters as a spline at the same parameters, within FIT_TOL: OCCT's own
// conversion took over 90 s for one part's faces. Spans that are off are halved.
occ::handle<Geom_BSplineSurface> fitted(const Geom_OffsetSurface& S, const double (&range)[4])
{
  occ::handle<Geom_Surface> base = S.BasisSurface();
  while (base->IsKind(STANDARD_TYPE(Geom_RectangularTrimmedSurface)))
    base = occ::down_cast<Geom_RectangularTrimmedSurface>(base)->BasisSurface();
  const auto          spline = occ::down_cast<Geom_BSplineSurface>(base);
  std::vector<double> knots[2];
  for (int way = 0; way < 2; ++way)
  {
    const double from = range[2 * way], to = range[2 * way + 1], least = 1e-6 * (to - from);
    knots[way] = {from};
    const int n = spline.IsNull() ? 0 : way ? spline->NbVKnots() : spline->NbUKnots();
    for (int i = 1; i <= n; ++i)
    {
      const double k = way ? spline->VKnot(i) : spline->UKnot(i);
      if (k > knots[way].back() + least && k < to - least)
        knots[way].push_back(k);
    }
    knots[way].push_back(to);
  }
  for (int round = 0; round < 5; ++round)
  {
    const occ::handle<Geom_BSplineSurface> made = spline_through(S, knots);
    if (made.IsNull())
      return {};
    bool              fits    = true;
    std::vector<char> halve[2] = {std::vector<char>(knots[0].size()), std::vector<char>(knots[1].size())};
    for (size_t i = 0; i + 1 < knots[0].size(); ++i)
      for (size_t j = 0; j + 1 < knots[1].size(); ++j)
        for (const double a : {.04, .37, .81})
          for (const double b : {.04, .37, .81})
          {
            const double u = knots[0][i] + (knots[0][i + 1] - knots[0][i]) * a, v = knots[1][j] + (knots[1][j + 1] - knots[1][j]) * b;
            if (made->Value(u, v).Distance(S.Value(u, v)) <= FIT_TOL)
              continue;
            halve[0][i] = halve[1][j] = 1;
            fits                      = false;
          }
    if (fits)
      return made;
    for (int way = 0; way < 2; ++way)
    {
      std::vector<double> finer;
      for (size_t i = 0; i < knots[way].size(); ++i)
      {
        finer.push_back(knots[way][i]);
        if (halve[way][i])
          finer.push_back(0.5 * (knots[way][i] + knots[way][i + 1]));
      }
      knots[way] = finer;
    }
  }
  return {};
}

// The offset surfaces of a sheet as splines, its edges as they are; one that isn't fitted stays.
class OffsetsAsSplines : public BRepTools_Modification
{
  std::map<const void*, occ::handle<Geom_Surface>> made;

  occ::handle<Geom_Surface> spline_of(const TopoDS_Face& F, TopLoc_Location& L)
  {
    const occ::handle<Geom_Surface>& S      = BRep_Tool::Surface(F, L);
    const auto                       offset = occ::down_cast<Geom_OffsetSurface>(S);
    if (offset.IsNull())
      return {};
    const auto known = made.find(F.TShape().get());
    if (known != made.end())
      return known->second;
    double range[4], all[4];
    BRepTools::UVBounds(F, range[0], range[1], range[2], range[3]);
    offset->Bounds(all[0], all[1], all[2], all[3]);
    bool inside = true;
    for (int way = 0; way < 2; ++way)
    {
      double &    from = range[2 * way], &to = range[2 * way + 1];
      const double more = 1e-3 * (to - from), low = all[2 * way], high = all[2 * way + 1];
      inside &= from >= low - 1e-3 * more && to <= high + 1e-3 * more;
      from = std::max(low, from - more), to = std::min(high, to + more);
    }
    occ::handle<Geom_Surface> r;
    if (inside)
      r = fitted(*offset, range);
    return made[F.TShape().get()] = r;
  }

public:
  bool NewSurface(const TopoDS_Face& F, occ::handle<Geom_Surface>& S, TopLoc_Location& L, double& tol, bool& turned_wires, bool& turned_face) override
  {
    S   = spline_of(F, L);
    tol = BRep_Tool::Tolerance(F);
    turned_wires = turned_face = false;
    return !S.IsNull();
  }
  bool NewCurve(const TopoDS_Edge&, occ::handle<Geom_Curve>&, TopLoc_Location&, double&) override { return false; }
  bool NewPoint(const TopoDS_Vertex&, gp_Pnt&, double&) override { return false; }
  bool NewCurve2d(const TopoDS_Edge& E, const TopoDS_Face& F, const TopoDS_Edge&, const TopoDS_Face&, occ::handle<Geom2d_Curve>& C, double& tol) override
  {
    TopLoc_Location L;
    if (spline_of(F, L).IsNull())
      return false;
    double w0, w1;
    C   = BRep_Tool::CurveOnSurface(E, F, w0, w1);
    tol = BRep_Tool::Tolerance(E);
    return !C.IsNull();
  }
  bool          NewParameter(const TopoDS_Vertex&, const TopoDS_Edge&, double&, double&) override { return false; }
  GeomAbs_Shape Continuity(const TopoDS_Edge& E, const TopoDS_Face& A, const TopoDS_Face& B, const TopoDS_Edge&, const TopoDS_Face&, const TopoDS_Face&) override
  {
    return BRep_Tool::Continuity(E, A, B);
  }
};

// An edge's tolerance raised to how far its own curve and those on its faces lie apart: up to 0.6 µm at an offset's.
void cover_gaps(const TopoDS_Shape& sheet)
{
  ShapeAncMap faces;
  TopExp::MapShapesAndUniqueAncestors(sheet, TopAbs_EDGE, TopAbs_FACE, faces);
  for (int i = 1; i <= faces.Extent(); ++i)
  {
    const TopoDS_Edge& e = TopoDS::Edge(faces.FindKey(i));
    if (BRep_Tool::Degenerated(e))
      continue;
    double                        w0, w1, apart = 0;
    const occ::handle<Geom_Curve> c = BRep_Tool::Curve(e, w0, w1);
    if (c.IsNull())
      continue;
    for (const TopoDS_Shape& f : faces(i))
    {
      const BRepAdaptor_Curve2d on(e, TopoDS::Face(f));
      const BRepAdaptor_Surface s(TopoDS::Face(f), false);
      for (int k = 0; k <= 64; ++k)
      {
        const double   w = w0 + (w1 - w0) * k / 64;
        const gp_Pnt2d q = on.Value(w);
        apart            = std::max(apart, s.Value(q.X(), q.Y()).Distance(c->Value(w)));
      }
    }
    if (apart > BRep_Tool::Tolerance(e))
      BRep_Builder().UpdateEdge(e, apart * 1.05 + 1e-9);
  }
}

double largest_edge_tolerance(const TopoDS_Shape& s)
{
  double most = 0;
  for (TopExp_Explorer e(s, TopAbs_EDGE); e.More(); e.Next())
    most = std::max(most, BRep_Tool::Tolerance(TopoDS::Edge(e.Current())));
  return most;
}

// Whether the faces hang together by their edges: two skins apart would leave two walls.
bool in_one_piece(const TopoDS_Shell& open)
{
  ShapeAncMap faces;
  TopExp::MapShapesAndUniqueAncestors(open, TopAbs_EDGE, TopAbs_FACE, faces);
  ShapeIMap                 all, seen;
  std::vector<TopoDS_Shape> todo;
  TopExp::MapShapes(open, TopAbs_FACE, all);
  if (all.IsEmpty())
    return false;
  seen.Add(all(1));
  todo.push_back(all(1));
  while (!todo.empty())
  {
    const TopoDS_Shape f = todo.back();
    todo.pop_back();
    for (TopExp_Explorer e(f, TopAbs_EDGE); e.More(); e.Next())
      for (const TopoDS_Shape& g : faces.FindFromKey(e.Current()))
        if (!seen.Contains(g))
          seen.Add(g), todo.push_back(g);
  }
  return seen.Extent() == all.Extent();
}

TopAbs_Orientation way_round(const TopoDS_Shape& face, const TopoDS_Shape& edge)
{
  for (TopExp_Explorer e(face, TopAbs_EDGE); e.More(); e.Next())
    if (e.Current().IsSame(edge))
      return e.Current().Orientation();
  return TopAbs_FORWARD;
}

// One edge of an opening: the sheet's edge that is its offset, on the sheet's face `on`, the offset of `kept`.
struct Mouth
{
  TopoDS_Edge edge, own;
  TopoDS_Face on, kept;
};

// A strip's side at a vertex of the sheet, kept to join it to the strip of an adjoining opening.
struct Side
{
  int                opening;
  TopoDS_Edge        edge;
  TopoDS_Face        kept;
  TopAbs_Orientation in_strip;
  gp_Vec             out, into; // (past the opening; along the strip)
};

// The edge's curve from w0 to w1 as it is, if it is a spline without weights.
occ::handle<Geom_BSplineCurve> own_spline(const occ::handle<Geom_Curve>& c, double w0, double w1)
{
  occ::handle<Geom_Curve> base = c;
  while (base->IsKind(STANDARD_TYPE(Geom_TrimmedCurve)))
    base = occ::down_cast<Geom_TrimmedCurve>(base)->BasisCurve();
  const auto spline = occ::down_cast<Geom_BSplineCurve>(base);
  if (spline.IsNull() || spline->IsRational() || spline->IsPeriodic())
    return {};
  const auto part = occ::down_cast<Geom_BSplineCurve>(spline->Copy());
  if (w0 < part->FirstParameter() - 1e-12 || w1 > part->LastParameter() + 1e-12)
    return {};
  part->Segment(w0, w1);
  return part;
}

occ::handle<Geom_BSplineCurve> through(const std::vector<gp_Pnt>& points, const std::vector<double>& params)
{
  const occ::handle<NCollection_HArray1<gp_Pnt>> at = new NCollection_HArray1<gp_Pnt>(1, (int)points.size());
  const occ::handle<NCollection_HArray1<double>> by = new NCollection_HArray1<double>(1, (int)points.size());
  for (int i = 0; i < (int)points.size(); ++i)
    at->SetValue(i + 1, points[(size_t)i]), by->SetValue(i + 1, params[(size_t)i]);
  GeomAPI_Interpolate g(at, by, false, 1e-9);
  g.Perform();
  return g.IsDone() ? g.Curve() : occ::handle<Geom_BSplineCurve>();
}

// Two splines over the same range brought to one degree and the same knots.
bool alike(Geom_BSplineCurve& a, Geom_BSplineCurve& b)
{
  const int degree = std::max(a.Degree(), b.Degree());
  a.IncreaseDegree(degree);
  b.IncreaseDegree(degree);
  const double least = 1e-9 * (a.LastParameter() - a.FirstParameter());
  const NCollection_Array1<double> ka = a.Knots(), kb = b.Knots();
  const NCollection_Array1<int>    ma = a.Multiplicities(), mb = b.Multiplicities();
  a.InsertKnots(kb, mb, least, false);
  b.InsertKnots(ka, ma, least, false);
  return a.NbPoles() == b.NbPoles() && a.NbKnots() == b.NbKnots();
}

struct Sheet
{
  const TopoDS_Shape&          shell;
  const TopoDS_Shell&          open;
  const ShapeIMap&             removed;
  BRepOffset_MakeSimpleOffset& offset;
  const double                 t;
  std::string&                 why;

  BRep_Builder                                      build;
  BRepTools_Modifier                                splines;
  ShapeAncMap                                       beside; // (the part's edges with their faces)
  TopoDS_Shell                                      sheet;
  std::vector<std::pair<TopoDS_Shape, TopoDS_Face>> parts; // (the sheet's faces with the kept face each goes on from)
  ShapeIMap                                         ends;  // (the strips' far edges)
  std::map<const void*, std::vector<Side>>          corners;

  Sheet(const TopoDS_Shape& shell, const TopoDS_Shell& open, const ShapeIMap& removed, BRepOffset_MakeSimpleOffset& offset, double t, std::string& why)
      : shell(shell), open(open), removed(removed), offset(offset), t(t), why(why)
  {
  }

  bool no(const char* reason)
  {
    why = reason;
    return false;
  }

  bool between_openings(const TopoDS_Shape& e) const
  {
    const ShapeList& fl = beside.FindFromKey(e);
    return removed.Contains(fl.First()) && removed.Contains(fl.Last());
  }

  TopoDS_Shape image(const TopoDS_Shape& x)
  {
    const TopoDS_Shape moved = offset.Generated(x.Oriented(TopAbs_FORWARD));
    if (moved.IsNull())
      return moved;
    const TopoDS_Shape made = splines.ModifiedShape(moved);
    if (made.IsNull())
      return made;
    return made.Oriented(made.Orientation() == moved.Orientation() ? x.Orientation() : TopAbs::Reverse(x.Orientation()));
  }

  void add(const TopoDS_Shape& face, const TopoDS_Face& kept)
  {
    build.Add(sheet, face);
    parts.push_back({face, kept});
  }

  bool offsets()
  {
    const occ::handle<OffsetsAsSplines> made = new OffsetsAsSplines();
    splines.Init(offset.GetResultShape());
    splines.Perform(made);
    if (!splines.IsDone())
      return no("the offsets' splines failed");
    cover_gaps(splines.ModifiedShape(offset.GetResultShape()));
    TopExp::MapShapesAndUniqueAncestors(shell, TopAbs_EDGE, TopAbs_FACE, beside);
    build.MakeShell(sheet);
    for (TopoDS_Iterator f(open, false); f.More(); f.Next())
    {
      const TopoDS_Shape m = image(f.Value());
      if (m.IsNull() || m.ShapeType() != TopAbs_FACE)
        return no("a face has no offset");
      add(m, TopoDS::Face(f.Value()));
    }
    return true;
  }

  bool mouths_of(const TopoDS_Face& opening, std::vector<Mouth>& mouths)
  {
    for (TopExp_Explorer e(opening, TopAbs_EDGE); e.More(); e.Next())
    {
      const ShapeList& fl = beside.FindFromKey(e.Current());
      if (between_openings(e.Current())) // (or its own seam)
        continue;
      if (fl.Extent() != 2 || BRep_Tool::Degenerated(TopoDS::Edge(e.Current())))
        return no("an opening's edge isn't between two faces");
      const TopoDS_Face  kept = TopoDS::Face(removed.Contains(fl.First()) ? fl.Last() : fl.First());
      const TopoDS_Shape edge = image(e.Current()), on = image(kept);
      if (edge.IsNull() || edge.ShapeType() != TopAbs_EDGE || on.IsNull())
        return no("an opening's edge has no offset");
      mouths.push_back({TopoDS::Edge(edge.Oriented(TopAbs_FORWARD)), TopoDS::Edge(e.Current().Oriented(TopAbs_FORWARD)), TopoDS::Face(on), kept});
    }
    return true;
  }

  // The side of a strip at its vertex v, a line to `to`; the one the strip beside it made there if there is one.
  bool side_at(const TopoDS_Vertex& v, const gp_Pnt& to, ShapeIMap& at, std::vector<TopoDS_Edge>& sides, TopoDS_Edge& side)
  {
    if (const int i = at.FindIndex(v))
    {
      side               = sides[(size_t)i - 1];
      const double apart = BRep_Tool::Pnt(TopExp::LastVertex(side)).Distance(to);
      if (apart > 0.02 * t)
        return no("two strips part at a corner");
      build.UpdateVertex(TopExp::LastVertex(side), apart * 1.01 + 1e-9);
      build.UpdateEdge(side, apart * 1.01 + 1e-9);
      return true;
    }
    const gp_Pnt from = BRep_Tool::Pnt(v);
    const gp_Vec way(from, to);
    TopoDS_Vertex end;
    build.MakeVertex(end, to, 1e-9);
    build.MakeEdge(side, new Geom_Line(from, gp_Dir(way)), std::max(1e-9, BRep_Tool::Tolerance(v)));
    build.Add(side, v.Oriented(TopAbs_FORWARD));
    build.Add(side, end.Oriented(TopAbs_REVERSED));
    build.Range(side, 0, way.Magnitude());
    at.Add(v);
    sides.push_back(side);
    return true;
  }

  // The strips along the opening's edges, as far past it as its farthest offset falls short of it and half a wall more.
  bool strips_of(int opening)
  {
    const TopoDS_Face  face   = TopoDS::Face(removed(opening));
    const TopoDS_Face  plain  = TopoDS::Face(face.Oriented(TopAbs_FORWARD));
    const bool         turned = (face.Orientation() == TopAbs_REVERSED) != (shell.Orientation() == TopAbs_REVERSED);
    std::vector<Mouth> mouths;
    if (!mouths_of(face, mouths))
      return false;
    const BRepAdaptor_Surface outer(plain, false);
    // Out of the part at a parameter of the opening's own edge.
    const auto out_at = [&](const Mouth& m, double w, gp_Dir& out) {
      const gp_Pnt2d    q = BRepAdaptor_Curve2d(m.own, plain).Value(w);
      BRepLProp_SLProps p(outer, q.X(), q.Y(), 1, 1e-9);
      if (!p.IsNormalDefined())
        return false;
      out = turned ? p.Normal().Reversed() : p.Normal();
      return true;
    };
    double shortest = 0;
    for (const Mouth& m : mouths)
    {
      const BRepAdaptor_Curve moved(m.edge), own(m.own);
      for (int i = 0; i <= 16; ++i)
      {
        const double w = moved.FirstParameter() + (moved.LastParameter() - moved.FirstParameter()) * i / 16;
        gp_Dir       out;
        if (!out_at(m, w, out))
          return no("an opening has no normal at its edge");
        shortest = std::min(shortest, gp_Vec(own.Value(w), moved.Value(w)).Dot(gp_Vec(out)));
      }
    }
    const double reach = 0.5 * t - shortest;
    // The way on at a parameter of an edge's offset: in the sheet's tangent plane, steepest towards the opening.
    const auto way_on = [&](const Mouth& m, double w, gp_Vec& way) {
      gp_Dir            out;
      const gp_Pnt2d    q = BRepAdaptor_Curve2d(m.edge, m.on).Value(w);
      BRepLProp_SLProps p(BRepAdaptor_Surface(m.on), q.X(), q.Y(), 1, 1e-9);
      if (!out_at(m, w, out) || !p.IsNormalDefined())
        return false;
      const gp_Vec n(p.Normal()), s = gp_Vec(out) - n * n.Dot(gp_Vec(out));
      way = s * (reach / std::max(0.05, s.SquareMagnitude()));
      return true;
    };
    ShapeIMap                at;
    std::vector<TopoDS_Edge> sides;
    for (const Mouth& m : mouths)
      if (!strip(opening, m, way_on, at, sides))
        return false;
    return true;
  }

  template <class WayOn> bool strip(int opening, const Mouth& m, const WayOn& way_on, ShapeIMap& at, std::vector<TopoDS_Edge>& sides)
  {
    double                        w0, w1;
    const occ::handle<Geom_Curve> along = BRep_Tool::Curve(m.edge, w0, w1);
    occ::handle<Geom_BSplineCurve> first = own_spline(along, w0, w1);
    // (Its own knots among the points: where a sheet's edge bends.)
    std::vector<double> at_params = {w0};
    for (int i = 2; !first.IsNull() && i < first->NbKnots(); ++i)
      at_params.push_back(first->Knot(i));
    at_params.push_back(w1);
    const int           each = (int)std::ceil(48.0 / (double)(at_params.size() - 1));
    std::vector<double> params;
    for (size_t i = 0; i + 1 < at_params.size(); ++i)
      for (int k = 0; k < each; ++k)
        params.push_back(at_params[i] + (at_params[i + 1] - at_params[i]) * k / each);
    params.push_back(w1);
    std::vector<gp_Pnt> from, to;
    for (const double w : params)
    {
      gp_Vec way;
      if (!way_on(m, w, way) || way.Magnitude() < 0.1 * t)
        return no("an opening runs along the wall at its edge");
      from.push_back(along->Value(w));
      to.push_back(from.back().Translated(way));
    }
    if (first.IsNull())
      first = through(from, params);
    const occ::handle<Geom_BSplineCurve> last = through(to, params);
    if (first.IsNull() || last.IsNull() || !alike(*first, *last))
      return no("a strip's long side failed");
    NCollection_Array2<gp_Pnt> poles(1, first->NbPoles(), 1, 2);
    for (int i = 1; i <= first->NbPoles(); ++i)
      poles(i, 1) = first->Pole(i), poles(i, 2) = last->Pole(i);
    NCollection_Array1<double> across(1, 2);
    across(1) = 0, across(2) = 1;
    NCollection_Array1<int> twice(1, 2);
    twice.Init(2);
    const occ::handle<Geom_BSplineSurface> ruled =
      new Geom_BSplineSurface(poles, first->Knots(), across, first->Multiplicities(), twice, first->Degree(), 1);
    double apart = 0;
    for (int i = 0; i < 200; ++i)
    {
      const double w = w0 + (w1 - w0) * (i + .5) / 200;
      apart          = std::max(apart, first->Value(w).Distance(along->Value(w)));
    }
    if (apart > 0.02 * t)
      return no("a strip leaves its edge");
    build.UpdateEdge(m.edge, std::max(BRep_Tool::Tolerance(m.edge), apart * 1.1 + 1e-9));

    TopoDS_Vertex v0, v1;
    TopoDS_Edge   s0, s1, end;
    TopExp::Vertices(m.edge, v0, v1);
    const bool ring = v0.IsSame(v1); // (one edge all round: its strip's two sides are one seam)
    if (!side_at(v0, last->Value(w0), at, sides, s0) || !side_at(v1, last->Value(w1), at, sides, s1))
      return false;
    build.MakeEdge(end, last, 1e-9);
    build.Add(end, TopExp::LastVertex(s0).Oriented(TopAbs_FORWARD));
    build.Add(end, TopExp::LastVertex(s1).Oriented(TopAbs_REVERSED));
    build.Range(end, w0, w1);
    ends.Add(end);

    TopoDS_Face face;
    build.MakeFace(face, ruled, 1e-9);
    build.NaturalRestriction(face, true);
    const auto lengthwise = [&](const TopoDS_Edge& e, double v) {
      build.UpdateEdge(e, new Geom2d_Line(gp_Pnt2d(0, v), gp_Dir2d(1, 0)), face, BRep_Tool::Tolerance(e));
      build.Range(e, face, w0, w1);
    };
    lengthwise(m.edge, 0);
    lengthwise(end, 1);
    // (A side's own parameter is its length; across the strip it runs from 0 to 1.)
    const auto across_at = [&](const TopoDS_Edge& e, double u) -> occ::handle<Geom2d_Curve> {
      double f, l;
      BRep_Tool::Range(e, f, l);
      NCollection_Array1<gp_Pnt2d> line(1, 2);
      line(1) = gp_Pnt2d(u, 0), line(2) = gp_Pnt2d(u, 1);
      NCollection_Array1<double> k(1, 2);
      k(1) = f, k(2) = l;
      return new Geom2d_BSplineCurve(line, k, twice, 1);
    };
    if (ring)
      build.UpdateEdge(s0, across_at(s0, w1), across_at(s0, w0), face, BRep_Tool::Tolerance(s0));
    else
    {
      build.UpdateEdge(s0, across_at(s0, w0), face, BRep_Tool::Tolerance(s0));
      build.UpdateEdge(s1, across_at(s1, w1), face, BRep_Tool::Tolerance(s1));
    }
    TopoDS_Wire wire;
    build.MakeWire(wire);
    build.Add(wire, m.edge);
    build.Add(wire, s1);
    build.Add(wire, end.Oriented(TopAbs_REVERSED));
    build.Add(wire, s0.Oriented(TopAbs_REVERSED));
    wire.Closed(true);
    build.Add(face, wire);
    // (The way round of the sheet: the edge they share the other way in the strip than in the sheet's face.)
    const TopoDS_Shape strip = face.Oriented(TopAbs::Reverse(way_round(m.on, m.edge)));
    add(strip, m.kept);
    for (int last_one = 0; last_one < 2 && !ring; ++last_one)
    {
      const TopoDS_Edge& side = last_one ? s1 : s0;
      gp_Pnt             p;
      gp_Vec             into;
      along->D1(last_one ? w1 : w0, p, into);
      corners[(last_one ? v1 : v0).TShape().get()].push_back({opening, side, m.kept, way_round(strip, side),
                                                              gp_Vec(BRep_Tool::Pnt(TopExp::FirstVertex(side)), BRep_Tool::Pnt(TopExp::LastVertex(side))),
                                                              last_one ? -into : into});
    }
    return true;
  }

  // Where two openings meet at an outer corner: a flat triangle between their strips.
  bool fill_corners()
  {
    for (const auto& [vertex, sides] : corners)
      for (size_t i = 0; i < sides.size(); ++i)
        for (size_t j = i + 1; j < sides.size(); ++j)
        {
          const Side &p = sides[i], &q = sides[j];
          if (p.opening == q.opening)
            continue;
          if (!(p.into.Dot(q.out) < 0) || !(q.into.Dot(p.out) < 0) || p.out.IsParallel(q.out, 1e-6))
            return no("two openings meet at a hollow corner");
          const TopoDS_Vertex v = TopExp::FirstVertex(p.edge), a = TopExp::LastVertex(p.edge), b = TopExp::LastVertex(q.edge);
          const gp_Pnt        from = BRep_Tool::Pnt(a), to = BRep_Tool::Pnt(b);
          TopoDS_Edge         end;
          build.MakeEdge(end, new Geom_Line(from, gp_Dir(gp_Vec(from, to))), 1e-9);
          build.Add(end, a.Oriented(TopAbs_FORWARD));
          build.Add(end, b.Oriented(TopAbs_REVERSED));
          build.Range(end, 0, from.Distance(to));
          ends.Add(end);
          TopoDS_Face corner;
          build.MakeFace(corner, new Geom_Plane(BRep_Tool::Pnt(v), gp_Dir(p.out.Crossed(q.out))), 1e-9);
          TopoDS_Wire wire;
          build.MakeWire(wire);
          build.Add(wire, p.edge.Oriented(TopAbs_FORWARD));
          build.Add(wire, end.Oriented(TopAbs_FORWARD));
          build.Add(wire, q.edge.Oriented(TopAbs_REVERSED));
          wire.Closed(true);
          build.Add(corner, wire);
          add(corner.Oriented(TopAbs::Reverse(p.in_strip)), p.kept);
        }
    return true;
  }
};

// The pieces of `face` in the cut, each facing its way.
std::vector<TopoDS_Face> pieces_of(const BOPAlgo_Builder& cut, const TopoDS_Shape& face, const occ::handle<IntTools_Context>& context)
{
  const TopoDS_Face        whole = TopoDS::Face(face);
  const auto*              found = cut.Images().Seek(face);
  std::vector<TopoDS_Face> pieces;
  if (found == nullptr)
    return {whole};
  for (const TopoDS_Shape& p : *found)
  {
    TopoDS_Face piece = TopoDS::Face(p);
    if (BOPTools_AlgoTools::IsSplitToReverse(piece, whole, context))
      piece.Reverse();
    pieces.push_back(piece);
  }
  return pieces;
}

void add_with_pieces(const BOPAlgo_Builder& cut, const TopoDS_Shape& edge, ShapeIMap& to)
{
  to.Add(edge);
  if (const auto* found = cut.Images().Seek(edge))
    for (const TopoDS_Shape& p : *found)
      to.Add(p);
}

// Points all over a piece of the cavity, half a wall apart.
void spread_over(const TopoDS_Face& piece, double t, std::vector<gp_Pnt>& points)
{
  double u0, u1, v0, v1;
  BRepTools::UVBounds(piece, u0, u1, v0, v1);
  const BRepAdaptor_Surface s(piece, false);
  IntTools_Context          context;
  const double              um = 0.5 * (u0 + u1), vm = 0.5 * (v0 + v1);
  const auto                steps = [&](double length) { return std::clamp((int)std::ceil(length / (0.5 * t)), 4, 24); };
  const int nu = steps(s.Value(u0, vm).Distance(s.Value(um, vm)) + s.Value(um, vm).Distance(s.Value(u1, vm)));
  const int nv = steps(s.Value(um, v0).Distance(s.Value(um, vm)) + s.Value(um, vm).Distance(s.Value(um, v1)));
  for (int i = 1; i < nu; ++i)
    for (int j = 1; j < nv; ++j)
    {
      const gp_Pnt2d q(u0 + (u1 - u0) * i / nu, v0 + (v1 - v0) * j / nv);
      if (context.IsPointInFace(piece, q))
        points.push_back(s.Value(q.X(), q.Y()));
    }
}

// Whether a point of the cavity lies nearer to a kept face than the wall: the sheet crosses itself there, or the part is
// thinner than two walls.
bool too_near(const std::vector<gp_Pnt>& cavity, const TopoDS_Face& kept, double wall)
{
  Bnd_Box box;
  BRepBndLib::Add(kept, box, false);
  box.Enlarge(wall);
  std::vector<gp_Pnt> beside;
  std::copy_if(cavity.begin(), cavity.end(), std::back_inserter(beside), [&](const gp_Pnt& p) { return !box.IsOut(p); });
  const std::vector<double> far_off = sheet_distances(kept, beside, true);
  // (A plane, cylinder, cone, sphere or torus is measured whole there: the face itself may be farther off.)
  const bool whole = BRepAdaptor_Surface(kept, false).GetType() <= GeomAbs_Torus;
  for (size_t i = 0; i < beside.size(); ++i)
  {
    if (far_off[i] >= wall)
      continue;
    if (!whole)
      return true;
    const BRepExtrema_DistShapeShape d(BRepBuilderAPI_MakeVertex(beside[i]).Vertex(), kept);
    if (d.IsDone() && d.Value() < wall)
      return true;
  }
  return false;
}

} // namespace

bool smooth_wall(const TopoDS_Shape& shell, const TopoDS_Shell& open, const ShapeIMap& removed, BRepOffset_MakeSimpleOffset& offset, double t,
                 SmoothWall& out, std::string& why)
{
  Sheet s(shell, open, removed, offset, t, why);
  if (!in_one_piece(open))
    return s.no("the kept faces are in several pieces");
  if (!s.offsets())
    return false;
  for (int i = 1; i <= removed.Extent(); ++i)
    if (!s.strips_of(i))
      return false;
  if (!s.fill_corners())
    return false;

  BRep_Builder build;
  TopoDS_Shell lids;
  build.MakeShell(lids);
  for (TopoDS_Iterator f(shell, false); f.More(); f.Next())
    if (removed.Contains(f.Value()))
      build.Add(lids, f.Value());
  BOPAlgo_Builder cut;
  cut.AddArgument(s.sheet);
  cut.AddArgument(lids);
  cut.SetRunParallel(false);
  cut.SetNonDestructive(true);
  cut.Perform();
  if (cut.HasErrors())
    return s.no("the openings' cut failed");

  const occ::handle<IntTools_Context>              context = new IntTools_Context();
  std::vector<std::pair<TopoDS_Face, TopoDS_Face>> sheet, mouths;
  for (const auto& [face, kept] : s.parts)
    for (const TopoDS_Face& p : pieces_of(cut, face, context))
      sheet.push_back({p, kept});
  for (int i = 1; i <= removed.Extent(); ++i)
    for (const TopoDS_Face& p : pieces_of(cut, removed(i), context))
      mouths.push_back({TopoDS::Face(removed(i)), p});

  // The sheet's pieces past the openings: from the strips' far edges on, over every edge but the cut's.
  ShapeIMap cut_edges, past, own_edges;
  for (const auto& [face, p] : mouths)
    TopExp::MapShapes(p, TopAbs_EDGE, cut_edges);
  ShapeAncMap over;
  for (const auto& [p, kept] : sheet)
    TopExp::MapShapesAndUniqueAncestors(p, TopAbs_EDGE, TopAbs_FACE, over);
  std::vector<TopoDS_Shape> todo;
  const auto                goes = [&](const TopoDS_Shape& e) {
    if (const ShapeList* faces = over.Seek(e))
      for (const TopoDS_Shape& f : *faces)
        if (!past.Contains(f))
          past.Add(f), todo.push_back(f);
  };
  ShapeIMap ends;
  for (int i = 1; i <= s.ends.Extent(); ++i)
    add_with_pieces(cut, s.ends(i), ends);
  for (int i = 1; i <= ends.Extent(); ++i)
    goes(ends(i));
  while (!todo.empty())
  {
    const TopoDS_Shape f = todo.back();
    todo.pop_back();
    for (TopExp_Explorer e(f, TopAbs_EDGE); e.More(); e.Next())
      if (!cut_edges.Contains(e.Current()))
        goes(e.Current());
  }
  // An opening's piece still bounded by one of its own edges is the wall's rim, the others are the cavity's mouth.
  for (int i = 1; i <= removed.Extent(); ++i)
    for (TopExp_Explorer e(removed(i), TopAbs_EDGE); e.More(); e.Next())
      if (!s.between_openings(e.Current()))
        add_with_pieces(cut, e.Current(), own_edges);

  std::vector<gp_Pnt> cavity;
  TopoDS_Shell        closed;
  build.MakeShell(closed);
  for (TopoDS_Iterator f(open, false); f.More(); f.Next())
    build.Add(closed, f.Value());
  for (const auto& [p, kept] : sheet)
  {
    if (past.Contains(p))
      continue;
    spread_over(p, t, cavity);
    const TopoDS_Face inner = TopoDS::Face(p.Reversed());
    build.Add(closed, inner);
    out.inner.push_back({inner, kept});
  }
  const double wall = t * (1 - 1e-3) - largest_edge_tolerance(s.sheet);
  for (TopoDS_Iterator f(open, false); f.More(); f.Next())
    if (too_near(cavity, TopoDS::Face(f.Value()), wall))
      return s.no("the offsets come too near another face");
  for (const auto& [face, p] : mouths)
  {
    bool rim = false;
    for (TopExp_Explorer e(p, TopAbs_EDGE); e.More() && !rim; e.Next())
      rim = own_edges.Contains(e.Current());
    if (!rim)
      continue;
    build.Add(closed, p);
    out.rims.push_back({face, p});
  }
  if (!BRep_Tool::IsClosed(closed))
    return s.no("the wall doesn't close");
  closed.Closed(true);
  build.MakeSolid(out.wall);
  build.Add(out.wall, closed.Oriented(shell.Orientation()));
  if (largest_edge_tolerance(out.wall) > std::max(largest_edge_tolerance(shell), 0.05 * t))
    return s.no("the wall's edges are too loose");
  return BRepCheck_Analyzer(out.wall).IsValid() || s.no("the wall is invalid");
}

} // namespace noshape
