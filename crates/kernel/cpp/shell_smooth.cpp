// The inner wall of a Shell from its smoothly joined kept faces: their simple offset is one whole sheet. A strip along each
// of its edges at an opening, in the sheet's own direction, takes it past the opening; the openings' faces cut it. Sheets
// that meet at a sharp convex edge run past each other and cut each other.
#include "shell_smooth.hpp"
#include "shell_sheets.hpp"

#include <algorithm>
#include <array>
#include <cmath>
#include <iterator>
#include <map>
#include <memory>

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
#include <BRepBuilderAPI_MakeFace.hxx>
#include <Geom_Plane.hxx>
#include <Precision.hxx>
#include <BRep_Builder.hxx>
#include <BRep_Tool.hxx>
#include <BSplCLib.hxx>
#include <Bnd_Box.hxx>
#include <Geom2d_BSplineCurve.hxx>
#include <Geom2d_Line.hxx>
#include <GeomAPI_Interpolate.hxx>
#include <Geom_BSplineCurve.hxx>
#include <Geom_BSplineSurface.hxx>
#include <Geom_OffsetSurface.hxx>
#include <Geom_RectangularTrimmedSurface.hxx>
#include <Geom_TrimmedCurve.hxx>
#include <IntTools_Context.hxx>
#include <NCollection_Array1.hxx>
#include <NCollection_Array2.hxx>
#include <NCollection_DataMap.hxx>
#include <NCollection_HArray1.hxx>
#include <NCollection_Map.hxx>
#include <Standard_Failure.hxx>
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

// What a strip runs past: an opening, or outwards the offset of the kept face beyond a sharp edge.
struct Opening
{
  TopoDS_Face plain; // (facing its own surface's way)
  bool        turned;
  double      level; // (how far out of the part it lies)
  double      reach; // (how far the strips along it go that way)
};

// One edge of an opening: the sheet's edge that is its offset, on the sheet's face `on`, the offset of `kept`.
struct Mouth
{
  int         opening;
  TopoDS_Edge edge, own;
  TopoDS_Face on, kept;
};

constexpr int              ROWS = 4; // (of a strip's points past its edge)
using Across = std::array<gp_Pnt, ROWS + 1>;

// Where the strips on both sides of a vertex of the sheet's edge meet.
struct Corner
{
  std::vector<std::pair<int, int>> mouths; // (which mouth, and which end of it)
  gp_Vec                           way;
  Across                           points;
  TopoDS_Edge                      side;
};

// The poles of the curve of degree ROWS through points evenly apart.
Across poles_through(const Across& at)
{
  static constexpr double BY[3][ROWS + 2] = {{-13, 48, -36, 16, -3, 12}, {13, -64, 120, -64, 13, 18}, {-3, 16, -36, 48, -13, 12}};
  Across                  poles = at;
  for (int i = 0; i < 3; ++i)
  {
    gp_XYZ sum(0, 0, 0);
    for (int k = 0; k <= ROWS; ++k)
      sum += at[(size_t)k].XYZ() * (BY[i][k] / BY[i][ROWS + 1]);
    poles[(size_t)i + 1] = gp_Pnt(sum);
  }
  return poles;
}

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
  const TopoDS_Shell&          open; // (this sheet's kept faces)
  const ShapeIMap&             removed;
  BRepOffset_MakeSimpleOffset& offset;
  const double                 t;
  const bool                   outward;
  std::string&                 why;

  BRep_Builder                                      build;
  BRepTools_Modifier                                splines;
  ShapeAncMap                                       beside; // (the part's edges with their faces)
  ShapeIMap                                         own;    // (this sheet's kept faces)
  TopoDS_Shell                                      sheet;
  std::vector<std::pair<TopoDS_Shape, TopoDS_Face>> parts; // (the sheet's faces with the kept face each goes on from)
  std::vector<Opening>                              openings;
  std::vector<Mouth>                                mouths;
  std::map<const void*, Corner>                     corners;

  Sheet(const TopoDS_Shape& shell, const TopoDS_Shell& open, const ShapeIMap& removed, BRepOffset_MakeSimpleOffset& offset, double t, bool outward,
        std::string& why)
      : shell(shell), open(open), removed(removed), offset(offset), t(t), outward(outward), why(why)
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
      own.Add(f.Value());
    }
    return true;
  }

  bool mouths_of(const TopoDS_Face& opening, int number)
  {
    for (TopExp_Explorer e(opening, TopAbs_EDGE); e.More(); e.Next())
    {
      const ShapeList& fl = beside.FindFromKey(e.Current());
      const TopoDS_Face kept = TopoDS::Face(fl.First().IsSame(opening) ? fl.Last() : fl.First());
      if (!own.Contains(kept)) // (another sheet's, another opening or its own seam)
        continue;
      if (fl.Extent() != 2 || BRep_Tool::Degenerated(TopoDS::Edge(e.Current())))
        return no("an opening's edge isn't between two faces");
      const TopoDS_Shape edge = image(e.Current()), on = image(kept);
      if (edge.IsNull() || edge.ShapeType() != TopAbs_EDGE || on.IsNull())
        return no("an opening's edge has no offset");
      mouths.push_back({number, TopoDS::Edge(edge.Oriented(TopAbs_FORWARD)), TopoDS::Edge(e.Current().Oriented(TopAbs_FORWARD)), TopoDS::Face(on), kept});
    }
    return true;
  }

  // Out of the part at a parameter of the opening's own edge.
  bool out_at(const Mouth& m, double w, gp_Vec& out) const
  {
    const Opening&    o = openings[(size_t)m.opening];
    const gp_Pnt2d    q = BRepAdaptor_Curve2d(m.own, o.plain).Value(w);
    BRepLProp_SLProps p(BRepAdaptor_Surface(o.plain, false), q.X(), q.Y(), 1, 1e-9);
    if (!p.IsNormalDefined())
      return false;
    out = gp_Vec(o.turned ? p.Normal().Reversed() : p.Normal());
    return true;
  }

  // The strips' way at a parameter of an edge's offset: in the sheet's tangent plane, steepest towards the opening.
  bool steepest(const Mouth& m, double w, gp_Vec& way, gp_Vec& n, gp_Vec& out) const
  {
    const gp_Pnt2d    q = BRepAdaptor_Curve2d(m.edge, m.on).Value(w);
    BRepLProp_SLProps p(BRepAdaptor_Surface(m.on), q.X(), q.Y(), 1, 1e-9);
    if (!out_at(m, w, out) || !p.IsNormalDefined())
      return false;
    n              = gp_Vec(p.Normal());
    const gp_Vec s = out - n * n.Dot(out);
    way            = s * (openings[(size_t)m.opening].reach / std::max(0.05, s.SquareMagnitude()));
    return true;
  }

  // The openings with their edges; a strip goes as far past its opening as the farthest offset falls short and half a wall more.
  bool find_mouths()
  {
    ShapeIMap past = removed;
    for (TopExp_Explorer e(open, TopAbs_EDGE); outward && e.More(); e.Next())
      for (const TopoDS_Shape& f : beside.FindFromKey(e.Current()))
        if (!own.Contains(f))
          past.Add(f);
    for (int i = 1; i <= past.Extent(); ++i)
    {
      const TopoDS_Face face  = TopoDS::Face(past(i));
      const size_t      first = mouths.size();
      const double      level = removed.Contains(face) ? 0 : t;
      openings.push_back(
        {TopoDS::Face(face.Oriented(TopAbs_FORWARD)), (face.Orientation() == TopAbs_REVERSED) != (shell.Orientation() == TopAbs_REVERSED), level, 0});
      if (!mouths_of(face, i - 1))
        return false;
      double shortest = level;
      for (size_t k = first; k < mouths.size(); ++k)
      {
        const BRepAdaptor_Curve moved(mouths[k].edge), own(mouths[k].own);
        for (int j = 0; j <= 16; ++j)
        {
          const double w = moved.FirstParameter() + (moved.LastParameter() - moved.FirstParameter()) * j / 16;
          gp_Vec       out;
          if (!out_at(mouths[k], w, out))
            return no("an opening has no normal at its edge");
          shortest = std::min(shortest, gp_Vec(own.Value(w), moved.Value(w)).Dot(out));
        }
      }
      openings.back().reach = 0.5 * t + level - shortest;
    }
    return true;
  }

  // The direction in which the edge between two faces of the sheet runs out at its vertex v.
  bool seam_out(const Mouth& a, const Mouth& b, const TopoDS_Vertex& v, gp_Vec& way) const
  {
    ShapeIMap others;
    TopExp::MapShapes(b.on, TopAbs_EDGE, others);
    const bool alone = &a == &b; // (the sheet's own sharp edge that ends here)
    for (TopExp_Explorer e(a.on, TopAbs_EDGE); e.More(); e.Next())
    {
      const TopoDS_Edge edge = TopoDS::Edge(e.Current().Oriented(TopAbs_FORWARD));
      TopoDS_Vertex     v0, v1;
      TopExp::Vertices(edge, v0, v1);
      if (!others.Contains(edge) || v0.IsSame(v1) || !(v0.IsSame(v) || v1.IsSame(v)) || (alone && edge.IsSame(a.edge)))
        continue;
      const BRepAdaptor_Curve c(edge);
      gp_Pnt                  p;
      c.D1(v0.IsSame(v) ? c.FirstParameter() : c.LastParameter(), p, way);
      if (way.Magnitude() < 1e-12)
        return false;
      way = way.Normalized() * (v0.IsSame(v) ? -1 : 1);
      return true;
    }
    return false;
  }

  // The way the two strips at a vertex share: on along the edge between their faces, or past both openings that meet there.
  bool way_at(const TopoDS_Vertex& v, Corner& c) const
  {
    const Mouth &a = mouths[(size_t)c.mouths.front().first], &b = mouths[(size_t)c.mouths.back().first];
    const auto   end = [](const Mouth& m, int last) { double w[2]; BRep_Tool::Range(m.edge, w[0], w[1]); return w[last]; };
    gp_Vec       way_b, n, m, out_a, out_b;
    if (!steepest(a, end(a, c.mouths[0].second), c.way, n, out_a) || !steepest(b, end(b, c.mouths.back().second), way_b, m, out_b))
      return false;
    const double ra = openings[(size_t)a.opening].reach, rb = openings[(size_t)b.opening].reach;
    if (a.opening == b.opening)
    {
      gp_Vec on;
      if ((c.mouths.size() == 1 || !a.on.IsSame(b.on)) && seam_out(a, b, v, on) && on.Dot(out_a) > 0.3)
        c.way = on * (ra / on.Dot(out_a));
      return true;
    }
    const gp_Vec p = out_a - n * n.Dot(out_a), q = out_b - n * n.Dot(out_b);
    const double pp = p.Dot(p), pq = p.Dot(q), qq = q.Dot(q), det = pp * qq - pq * pq;
    if (det > 1e-2 * pp * qq)
      c.way = p * ((ra * qq - rb * pq) / det) + q * ((rb * pp - ra * pq) / det);
    else if (pq < 0)
      return false;
    else if (way_b.Magnitude() > c.way.Magnitude())
      c.way = way_b;
    return c.way.Magnitude() < 8 * std::max(ra, rb);
  }

  // From a parameter of an edge's offset on over the kept face's own surface, and straight on where that ends.
  bool walk(const Mouth& m, const occ::handle<Geom_Surface>& moved, double w, const gp_Pnt& from, const gp_Vec& way, const gp_Vec& n, Across& at) const
  {
    for (int j = 0; j <= ROWS; ++j)
      at[(size_t)j] = from.Translated(way * ((double)j / ROWS));
    if (moved.IsNull())
      return false;
    const gp_Vec on = way.Normalized(), aside = n.Crossed(on);
    double       u0, u1, v0, v1;
    moved->Bounds(u0, u1, v0, v1);
    const auto within = [](double x, double lo, double hi, bool round) { return round || (x > lo - 1e-7 * (hi - lo) && x < hi + 1e-7 * (hi - lo)); };
    // The surface's point at a part of the way, found from q, and the straight way on from there.
    const auto point = [&](double part, gp_Pnt2d& q, gp_Pnt& p, gp_Vec& ahead) {
      const gp_Pnt to = from.Translated(way * part);
      for (int turn = 0; turn < 20; ++turn)
      {
        gp_Vec du, dv;
        moved->D1(q.X(), q.Y(), p, du, dv);
        const gp_Vec so(to, p);
        const double e = so.Dot(on), f = so.Dot(aside), a = du.Dot(on), b = dv.Dot(on), c = du.Dot(aside), d = dv.Dot(aside), det = a * d - b * c;
        if (std::abs(det) < 1e-6 * du.Magnitude() * dv.Magnitude())
          return false;
        ahead = (du * d - dv * c) * (way.Magnitude() / det);
        if (std::max(std::abs(e), std::abs(f)) < 1e-10)
          return within(q.X(), u0, u1, moved->IsUPeriodic()) && within(q.Y(), v0, v1, moved->IsVPeriodic()) && p.Distance(to) < 0.5 * way.Magnitude();
        q.SetCoord(q.X() - (e * d - f * b) / det, q.Y() - (a * f - c * e) / det);
      }
      return false;
    };
    gp_Pnt2d q = BRepAdaptor_Curve2d(m.own, m.kept).Value(w);
    gp_Pnt   p;
    gp_Vec   ahead;
    if (!point(0, q, p, ahead))
      return true;
    double done = 0;
    for (int j = 1; j <= ROWS; ++j)
    {
      gp_Pnt2d next = q;
      gp_Pnt   there;
      gp_Vec   then;
      if (done < (double)(j - 1) / ROWS || !point((double)j / ROWS, next, there, then))
      {
        if (done == (double)(j - 1) / ROWS)
          for (double step = 0.5 / ROWS; step > 1e-6; step /= 2)
          {
            next = q;
            if (point(done + step, next, there, then))
              done += step, q = next, p = there, ahead = then;
          }
        at[(size_t)j] = p.Translated(ahead * ((double)j / ROWS - done));
        continue;
      }
      done = (double)j / ROWS, q = next, p = there, ahead = then;
      at[(size_t)j] = p;
    }
    return true;
  }

  // The offset of a kept face's whole surface, past the face's edges.
  occ::handle<Geom_Surface> whole(const Mouth& m) const
  {
    occ::handle<Geom_Surface> base = BRep_Tool::Surface(m.kept);
    while (base->IsKind(STANDARD_TYPE(Geom_RectangularTrimmedSurface)))
      base = occ::down_cast<Geom_RectangularTrimmedSurface>(base)->BasisSurface();
    double w0, w1;
    BRep_Tool::Range(m.edge, w0, w1);
    const double   w  = 0.5 * (w0 + w1);
    const gp_Pnt   at = BRepAdaptor_Curve(m.edge).Value(w);
    const gp_Pnt2d q  = BRepAdaptor_Curve2d(m.own, m.kept).Value(w);
    for (const double by : {t, -t})
    {
      const occ::handle<Geom_Surface> moved = new Geom_OffsetSurface(base, by);
      if (moved->Value(q.X(), q.Y()).Distance(at) < 0.01 * t)
        return moved;
    }
    return {};
  }

  bool strips()
  {
    if (!find_mouths())
      return false;
    std::vector<occ::handle<Geom_Surface>> moved;
    for (size_t i = 0; i < mouths.size(); ++i)
    {
      try
      {
        moved.push_back(whole(mouths[i]));
      }
      catch (const Standard_Failure&)
      {
        moved.push_back({});
      }
      TopoDS_Vertex v[2];
      TopExp::Vertices(mouths[i].edge, v[0], v[1]);
      for (int last = 0; last < 2; ++last)
        corners[v[last].TShape().get()].mouths.push_back({(int)i, last});
    }
    for (const Mouth& m : mouths)
    {
      TopoDS_Vertex v[2];
      TopExp::Vertices(m.edge, v[0], v[1]);
      for (const TopoDS_Vertex& at : v)
      {
        Corner& c = corners[at.TShape().get()];
        if (!c.side.IsNull())
          continue;
        if (c.mouths.size() > 2)
          return no("more than two of the openings' edges meet");
        if (!way_at(at, c))
          return no("two openings meet too sharply");
        if (!side_of(at, c, moved))
          return no("a strip's side failed");
      }
    }
    for (size_t i = 0; i < mouths.size(); ++i)
      if (!strip(mouths[i], moved[i]))
        return false;
    return true;
  }

  // The strips' side at a vertex: the mean of the two surfaces' ways on.
  bool side_of(const TopoDS_Vertex& v, Corner& c, const std::vector<occ::handle<Geom_Surface>>& moved)
  {
    const gp_Pnt from = BRep_Tool::Pnt(v);
    int          found = 0;
    for (const auto& [i, last] : c.mouths)
    {
      const Mouth& m = mouths[(size_t)i];
      double       w[2];
      gp_Vec       way, n, out;
      Across       at;
      BRep_Tool::Range(m.edge, w[0], w[1]);
      if (!steepest(m, w[last], way, n, out))
        return false;
      const bool there = walks(m, moved[(size_t)i], w[last], from, c.way, n, at);
      for (size_t j = 0; j <= ROWS; ++j)
        c.points[j] = there && found ? gp_Pnt((c.points[j].XYZ() + at[j].XYZ()) / 2) : there || &m == &mouths[(size_t)c.mouths[0].first] ? at[j] : c.points[j];
      found += there;
    }
    NCollection_Array1<gp_Pnt> poles(1, ROWS + 1);
    const Across               by = poles_through(c.points);
    for (int j = 0; j <= ROWS; ++j)
      poles(j + 1) = by[(size_t)j];
    NCollection_Array1<double> knots(1, 2);
    knots(1) = 0, knots(2) = 1;
    NCollection_Array1<int> all(1, 2);
    all.Init(ROWS + 1);
    TopoDS_Vertex end;
    build.MakeVertex(end, c.points[ROWS], 1e-9);
    build.MakeEdge(c.side, new Geom_BSplineCurve(poles, knots, all, ROWS), std::max(1e-9, BRep_Tool::Tolerance(v)));
    build.Add(c.side, v.Oriented(TopAbs_FORWARD));
    build.Add(c.side, end.Oriented(TopAbs_REVERSED));
    build.Range(c.side, 0, 1);
    return true;
  }

  bool walks(const Mouth& m, const occ::handle<Geom_Surface>& moved, double w, const gp_Pnt& from, const gp_Vec& way, const gp_Vec& n, Across& at) const
  {
    try
    {
      return walk(m, moved, w, from, way, n, at);
    }
    catch (const Standard_Failure&)
    {
      return false;
    }
  }

  bool strip(const Mouth& m, const occ::handle<Geom_Surface>& moved)
  {
    double                         w0, w1;
    const occ::handle<Geom_Curve>  along = BRep_Tool::Curve(m.edge, w0, w1);
    occ::handle<Geom_BSplineCurve> first = own_spline(along, w0, w1);
    TopoDS_Vertex                  v0, v1;
    TopExp::Vertices(m.edge, v0, v1);
    const bool    ring = v0.IsSame(v1); // (one edge all round: its strip's two sides are one seam)
    const Corner &c0 = corners[v0.TShape().get()], &c1 = corners[v1.TShape().get()];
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
    std::vector<gp_Pnt> from;
    for (const double w : params)
      from.push_back(along->Value(w));
    std::vector<Across> at(params.size());
    if (!rows(m, moved, params, from, c0, c1, at) && !rows(m, {}, params, from, c0, c1, at))
      return no("an opening runs along the wall at its edge");
    if (first.IsNull())
      first = through(from, params);
    std::array<occ::handle<Geom_BSplineCurve>, ROWS + 1> line = {first};
    for (size_t j = 1; j <= ROWS; ++j)
    {
      std::vector<gp_Pnt> row;
      for (const Across& a : at)
        row.push_back(a[j]);
      line[j] = through(row, params);
      if (first.IsNull() || line[j].IsNull() || !alike(*first, *line[j]))
        return no("a strip's long side failed");
    }
    const occ::handle<Geom_BSplineCurve>& last = line[ROWS];
    NCollection_Array2<gp_Pnt>            poles(1, first->NbPoles(), 1, ROWS + 1);
    for (int i = 1; i <= first->NbPoles(); ++i)
    {
      Across through_it;
      for (size_t j = 0; j <= ROWS; ++j)
        through_it[j] = line[j]->Pole(i);
      through_it = poles_through(through_it);
      for (int j = 0; j <= ROWS; ++j)
        poles(i, j + 1) = through_it[(size_t)j];
    }
    NCollection_Array1<double> across(1, 2);
    across(1) = 0, across(2) = 1;
    NCollection_Array1<int> all(1, 2);
    all.Init(ROWS + 1);
    const occ::handle<Geom_BSplineSurface> strip_on =
      new Geom_BSplineSurface(poles, first->Knots(), across, first->Multiplicities(), all, first->Degree(), ROWS);
    double apart = 0;
    for (int i = 0; i < 200; ++i)
    {
      const double w = w0 + (w1 - w0) * (i + .5) / 200;
      apart          = std::max(apart, first->Value(w).Distance(along->Value(w)));
    }
    if (apart > 0.02 * t)
      return no("a strip leaves its edge");
    build.UpdateEdge(m.edge, std::max(BRep_Tool::Tolerance(m.edge), apart * 1.1 + 1e-9));

    const TopoDS_Edge &s0 = c0.side, &s1 = c1.side;
    TopoDS_Edge        end;
    build.MakeEdge(end, last, 1e-9);
    build.Add(end, TopExp::LastVertex(s0).Oriented(TopAbs_FORWARD));
    build.Add(end, TopExp::LastVertex(s1).Oriented(TopAbs_REVERSED));
    build.Range(end, w0, w1);

    TopoDS_Face face;
    build.MakeFace(face, strip_on, 1e-9);
    build.NaturalRestriction(face, true);
    const auto lengthwise = [&](const TopoDS_Edge& e, double v) {
      build.UpdateEdge(e, new Geom2d_Line(gp_Pnt2d(0, v), gp_Dir2d(1, 0)), face, BRep_Tool::Tolerance(e));
      build.Range(e, face, w0, w1);
    };
    lengthwise(m.edge, 0);
    lengthwise(end, 1);
    const auto across_at = [&](double u) -> occ::handle<Geom2d_Curve> { return new Geom2d_Line(gp_Pnt2d(u, 0), gp_Dir2d(0, 1)); };
    if (ring)
      build.UpdateEdge(s0, across_at(w1), across_at(w0), face, BRep_Tool::Tolerance(s0));
    else
    {
      build.UpdateEdge(s0, across_at(w0), face, BRep_Tool::Tolerance(s0));
      build.UpdateEdge(s1, across_at(w1), face, BRep_Tool::Tolerance(s1));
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
    add(face.Oriented(TopAbs::Reverse(way_round(m.on, m.edge))), m.kept);
    return true;
  }

  // The sheet's free edges, all beyond an opening or another sheet.
  ShapeIMap ends() const
  {
    NCollection_DataMap<TopoDS_Shape, int, TopTools_ShapeMapHasher> times;
    for (TopExp_Explorer e(sheet, TopAbs_EDGE); e.More(); e.Next())
    {
      if (BRep_Tool::Degenerated(TopoDS::Edge(e.Current())))
        continue;
      if (int* n = times.ChangeSeek(e.Current()))
        ++*n;
      else
        times.Bind(e.Current(), 1);
    }
    ShapeIMap free;
    for (TopExp_Explorer e(sheet, TopAbs_EDGE); e.More(); e.Next())
      if (const int* n = times.Seek(e.Current()); n != nullptr && *n == 1)
        free.Add(e.Current());
    return free;
  }

  // The points across a strip at each parameter of its edge, on from the edge and from corner to corner.
  bool rows(const Mouth& m, const occ::handle<Geom_Surface>& moved, const std::vector<double>& params, const std::vector<gp_Pnt>& from, const Corner& c0,
            const Corner& c1, std::vector<Across>& at) const
  {
    const double reach = openings[(size_t)m.opening].reach;
    gp_Vec       n, out, way0, way1;
    if (!steepest(m, params.front(), way0, n, out) || !steepest(m, params.back(), way1, n, out))
      return false;
    std::vector<gp_Vec> outs;
    for (size_t i = 0; i < params.size(); ++i)
    {
      const double part = (params[i] - params.front()) / (params.back() - params.front());
      gp_Vec       way;
      if (!steepest(m, params[i], way, n, out))
        return false;
      way += (c0.way - way0) * (1 - part) + (c1.way - way1) * part;
      way -= n * n.Dot(way);
      if (way.Dot(out) < 0.2 * reach || way.Magnitude() < 0.1 * t)
        return false;
      way *= reach / way.Dot(out);
      if (!walks(m, moved, params[i], from[i], way, n, at[i]) && !moved.IsNull())
        return false;
      outs.push_back(out);
    }
    const Across a0 = at.front(), a1 = at.back();
    for (size_t i = 0; i < params.size(); ++i)
    {
      const double part = (params[i] - params.front()) / (params.back() - params.front());
      for (size_t j = 1; j <= ROWS; ++j)
        at[i][j].Translate(gp_Vec(a0[j], c0.points[j]) * (1 - part) + gp_Vec(a1[j], c1.points[j]) * part);
      if (gp_Vec(from[i], at[i][ROWS]).Dot(outs[i]) < reach - 0.3 * t)
        return false;
      if (i && gp_Vec(at[i - 1][ROWS], at[i][ROWS]).Dot(gp_Vec(from[i - 1], from[i])) <= 0)
        return false; // (the strip folds over)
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

// Each opening's plane round the opening, well past the wall, and within its holes: bounded by the opening's own edges.
bool planes_past(const TopoDS_Shape& shell, const ShapeIMap& removed, double t, const Sheet& s, std::vector<TopoDS_Shell>& planes)
{
  const BRep_Builder build;
  Bnd_Box            box;
  BRepBndLib::Add(shell, box, false);
  const double size = std::sqrt(box.SquareExtent()) + 4 * t;
  for (int i = 1; i <= removed.Extent(); ++i)
  {
    const TopoDS_Face         f = TopoDS::Face(removed(i).Oriented(TopAbs_FORWARD));
    const BRepAdaptor_Surface on(f);
    if (on.GetType() != GeomAbs_Plane)
      return false;
    for (TopExp_Explorer e(f, TopAbs_EDGE); e.More(); e.Next())
      if (s.between_openings(e.Current()))
        return false;
    build.MakeShell(planes.emplace_back());
    const TopoDS_Wire outer = BRepTools::OuterWire(f);
    const double      u = 0.5 * (on.FirstUParameter() + on.LastUParameter()), v = 0.5 * (on.FirstVParameter() + on.LastVParameter());
    for (TopoDS_Iterator w(f); w.More(); w.Next())
    {
      if (w.Value().ShapeType() != TopAbs_WIRE)
        continue;
      TopoDS_Face past;
      if (w.Value().IsSame(outer))
        past = BRepBuilderAPI_MakeFace(on.Plane(), u - size, u + size, v - size, v + size).Face();
      else
        build.MakeFace(past, new Geom_Plane(on.Plane()), Precision::Confusion());
      build.Add(past, w.Value().Reversed());
      build.Add(planes.back(), past.Oriented(removed(i).Orientation()));
    }
  }
  return true;
}

// Whether an opening's plane cut the wall's sheets where no rim is.
bool cut_elsewhere(const SmoothWall& wall, const std::vector<std::pair<TopoDS_Face, TopoDS_Face>>& mouths)
{
  ShapeIMap rims, walls;
  for (const auto& [face, p] : wall.rims)
    TopExp::MapShapes(p, TopAbs_EDGE, rims);
  for (const auto& [p, kept] : wall.inner)
    TopExp::MapShapes(p, TopAbs_EDGE, walls);
  for (const auto& [face, p] : mouths)
    for (TopExp_Explorer e(p, TopAbs_EDGE); e.More(); e.Next())
      if (walls.Contains(e.Current()) && !rims.Contains(e.Current()))
        return true;
  return false;
}

} // namespace

std::vector<SmoothGroup> smooth_groups(const TopoDS_Shell& open, const ShapeIMap& sharp, double by)
{
  ShapeIMap   faces;
  ShapeAncMap over;
  for (TopoDS_Iterator f(open, false); f.More(); f.Next())
    faces.Add(f.Value());
  TopExp::MapShapesAndUniqueAncestors(open, TopAbs_EDGE, TopAbs_FACE, over);
  std::vector<SmoothGroup> groups;
  ShapeIMap                taken;
  const BRep_Builder       build;
  for (int first = 1; first <= faces.Extent(); ++first)
  {
    if (taken.Contains(faces(first)))
      continue;
    groups.emplace_back();
    TopoDS_Shell& one = groups.back().open;
    build.MakeShell(one);
    int next = taken.Add(faces(first));
    for (; next <= taken.Extent(); ++next)
    {
      const TopoDS_Shape face = taken(next);
      build.Add(one, face);
      for (TopExp_Explorer e(face, TopAbs_EDGE); e.More(); e.Next())
        if (!sharp.Contains(e.Current()))
          for (const TopoDS_Shape& f : over.FindFromKey(e.Current()))
            taken.Add(faces(faces.FindIndex(f)));
    }
    groups.back().offset.Initialize(one, by);
    groups.back().offset.Perform();
  }
  return groups;
}

bool smooth_wall(const TopoDS_Shape& shell, const TopoDS_Shell& open, const ShapeIMap& removed, std::vector<SmoothGroup>& groups, double t, bool outward,
                 SmoothWall& out, std::string& why)
{
  const auto no = [&](const char* reason) {
    why = reason;
    return false;
  };
  if (!in_one_piece(open))
    return no("the kept faces are in several pieces");
  std::vector<std::unique_ptr<Sheet>> sheets;
  for (SmoothGroup& g : groups)
  {
    sheets.push_back(std::make_unique<Sheet>(shell, g.open, removed, g.offset, t, outward, why));
    if (!sheets.back()->offsets() || !sheets.back()->strips())
      return false;
  }

  BRep_Builder build;
  TopoDS_Shell lids;
  build.MakeShell(lids);
  for (TopoDS_Iterator f(shell, false); f.More(); f.Next())
    if (removed.Contains(f.Value()))
      build.Add(lids, f.Value());
  // (Outwards the rim lies round the opening, on its plane.)
  std::vector<TopoDS_Shell> planes;
  if (outward && !planes_past(shell, removed, t, *sheets.front(), planes))
    return no("an outward wall's openings are curved or touch each other");
  BOPAlgo_Builder cut;
  for (const auto& s : sheets)
    cut.AddArgument(s->sheet);
  if (!outward)
    cut.AddArgument(lids);
  for (const TopoDS_Shell& p : planes)
    cut.AddArgument(p);
  cut.SetRunParallel(false);
  cut.SetNonDestructive(true);
  cut.Perform();
  if (cut.HasErrors())
    return no("the openings' cut failed");

  const occ::handle<IntTools_Context>              context = new IntTools_Context();
  std::vector<std::pair<TopoDS_Face, TopoDS_Face>> sheet, mouths;
  NCollection_Map<TopoDS_Shape, TopTools_ShapeMapHasher> seen;
  ShapeIMap                                              cut_edges, past, own_edges;
  for (const auto& s : sheets)
  {
    ShapeIMap edges;
    for (const auto& [face, kept] : s->parts)
      for (const TopoDS_Face& p : pieces_of(cut, face, context))
        sheet.push_back({p, kept}), TopExp::MapShapes(p, TopAbs_EDGE, edges);
    // (Where two sheets meet they cut each other.)
    for (int i = 1; i <= edges.Extent(); ++i)
      if (!seen.Add(edges(i)))
        cut_edges.Add(edges(i));
  }
  for (int i = 1; i <= removed.Extent(); ++i)
    for (TopExp_Explorer f(outward ? TopoDS_Shape(planes[(size_t)i - 1]) : removed(i), TopAbs_FACE); f.More(); f.Next())
      for (const TopoDS_Face& p : pieces_of(cut, f.Current(), context))
        mouths.push_back({TopoDS::Face(removed(i)), p});

  // The sheets' pieces past an opening or another sheet: from the free edges on, over every edge but the cut's.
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
  for (const auto& s : sheets)
  {
    const ShapeIMap free = s->ends();
    for (int i = 1; i <= free.Extent(); ++i)
      add_with_pieces(cut, free(i), ends);
  }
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
      if (!sheets.front()->between_openings(e.Current()))
        add_with_pieces(cut, e.Current(), own_edges);

  std::vector<gp_Pnt> cavity;
  TopoDS_Shell        closed;
  build.MakeShell(closed);
  for (TopoDS_Iterator f(open, false); f.More(); f.Next())
    build.Add(closed, outward ? f.Value().Reversed() : f.Value());
  for (const auto& [p, kept] : sheet)
  {
    if (past.Contains(p))
      continue;
    spread_over(p, t, cavity);
    const TopoDS_Face inner = TopoDS::Face(outward ? TopoDS_Shape(p) : p.Reversed());
    build.Add(closed, inner);
    out.inner.push_back({inner, kept});
  }
  double wall = t * (1 - 1e-3);
  for (const auto& s : sheets)
    wall = std::min(wall, t * (1 - 1e-3) - largest_edge_tolerance(s->sheet));
  for (TopoDS_Iterator f(open, false); f.More(); f.Next())
    if (too_near(cavity, TopoDS::Face(f.Value()), wall))
      return no("the offsets come too near another face");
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
    return no("the wall doesn't close");
  if (outward && cut_elsewhere(out, mouths))
    return no("an opening's plane meets the wall elsewhere");
  closed.Closed(true);
  build.MakeSolid(out.wall);
  build.Add(out.wall, closed.Oriented(shell.Orientation()));
  if (largest_edge_tolerance(out.wall) > std::max(largest_edge_tolerance(shell), 0.05 * t))
    return no("the wall's edges are too loose");
  return BRepCheck_Analyzer(out.wall).IsValid() || no("the wall is invalid");
}

} // namespace noshape
