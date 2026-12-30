// noshape's own Boolean (crates/brep, docs/BOOLEAN-SPEEDUP.md phase 3): the arguments as flat bodies, the
// result and its history back as shapes. op_boolean tries it (NOSHAPE_BOOL_RUST=0: never); it declines
// anything but solids bounded by planes and cylinders, and OCCT runs as before.
#include "internal.hpp"

#include <chrono>
#include <condition_variable>
#include <deque>
#include <functional>
#include <mutex>
#include <unordered_map>
#include <optional>
#include <thread>
#include <csignal>
#include <cstdlib>

#include <BOPAlgo_Alerts.hxx>
#include <BOPAlgo_PaveFiller.hxx>
#include <BRepAlgoAPI_Common.hxx>
#include <NCollection_DataMap.hxx>
#include <BRepAlgoAPI_Cut.hxx>
#include <BRepAlgoAPI_Fuse.hxx>
#include <BRepBuilderAPI_MakeEdge.hxx>
#include <BRep_Builder.hxx>
#include <BRep_TEdge.hxx>
#include <BRep_Tool.hxx>
#include <BRepCheck_Analyzer.hxx>
#include <BRepCheck_Result.hxx>
#include <BRepCheck_Shell.hxx>
#include <BRepCheck_Solid.hxx>
#include <BRepAdaptor_Curve.hxx>
#include <BRepClass_FaceClassifier.hxx>
#include <NCollection_IndexedDataMap.hxx>
#include <TopTools_IndexedDataMapOfShapeListOfShape.hxx>
#include <TopTools_ShapeMapHasher.hxx>
#include <BRepTools_WireExplorer.hxx>
#include <BRepLib.hxx>
#include <BRepBndLib.hxx>
#include <BRepAdaptor_Surface.hxx>
#include <BRepBuilderAPI_MakeFace.hxx>
#include <BndLib_Add3dCurve.hxx>
#include <GeomAdaptor_Curve.hxx>
#include <Bnd_Box.hxx>
#include <BRepTopAdaptor_FClass2d.hxx>
#include <GeomConvert_BSplineSurfaceToBezierSurface.hxx>
#include <GeomAPI.hxx>
#include <GeomProjLib.hxx>
#include <Geom_OffsetCurve.hxx>
#include <GProp_GProps.hxx>
#include <BRepGProp.hxx>
#include <ShapeAnalysis_Surface.hxx>
#include <IntSurf_PntOn2S.hxx>
#include <NCollection_List.hxx>
#include <BRepExtrema_DistShapeShape.hxx>
#include <BRepTools.hxx>
#include <TopExp_Explorer.hxx>
#include <BRepTools_History.hxx>
#include <BRepTools_ReShape.hxx>
#include <ElCLib.hxx>
#include <ElSLib.hxx>
#include <gp_Torus.hxx>
#include <Geom2d_Line.hxx>
#include <gp_Circ.hxx>
#include <gp_Lin.hxx>
#include <gp_Pln.hxx>
#include <gp_Ax22d.hxx>
#include <Geom2dAPI_Interpolate.hxx>
#include <gp_Ax2d.hxx>
#include <IntRes2d_IntersectionPoint.hxx>
#include <Geom2d_Circle.hxx>
#include <Geom2dAPI_InterCurveCurve.hxx>
#include <Geom2dAPI_ProjectPointOnCurve.hxx>
#include <Geom_Circle.hxx>
#include <Geom_Ellipse.hxx>
#include <Geom_Conic.hxx>
#include <GeomAdaptor_Surface.hxx>
#include <Geom_Hyperbola.hxx>
#include <Geom_Parabola.hxx>
#include <Geom_BSplineCurve.hxx>
#include <Geom_BSplineSurface.hxx>
#include <GeomConvert.hxx>
#include <Geom_BezierSurface.hxx>
#include <Geom_BezierCurve.hxx>
#include <Geom_OffsetSurface.hxx>
#include <GeomConvert_ApproxSurface.hxx>
#include <Geom_ToroidalSurface.hxx>
#include <Geom_RectangularTrimmedSurface.hxx>
#include <Geom_SphericalSurface.hxx>
#include <Geom_SurfaceOfLinearExtrusion.hxx>
#include <Geom_SurfaceOfRevolution.hxx>
#include <GeomAPI_Interpolate.hxx>
#include <Geom2d_BSplineCurve.hxx>
#include <Geom2d_TrimmedCurve.hxx>
#include <Geom2dConvert.hxx>
#include <GeomAPI_ProjectPointOnCurve.hxx>
#include <BSplCLib.hxx>
#include <IntTools_Curve.hxx>
#include <IntTools_FaceFace.hxx>
#include <OSD_Parallel.hxx>
#include <Standard_ConstructionError.hxx>
#include <Standard_Failure.hxx>
#include <array>
#include <algorithm>
#include <map>
#include <BOPTools_AlgoTools.hxx>
#include <BOPTools_AlgoTools2D.hxx>
#include <gp_Elips.hxx>
#include <Geom_ConicalSurface.hxx>
#include <Geom_CylindricalSurface.hxx>
#include <Geom_Line.hxx>
#include <GeomLib_IsPlanarSurface.hxx>
#include <Geom_Plane.hxx>
#include <Geom_TrimmedCurve.hxx>
#include <set>
#include <TopExp.hxx>
#include <TopoDS.hxx>
#include <Precision.hxx>
#include <TopoDS_Compound.hxx>
#include <TopoDS_Iterator.hxx>
#include <TopoDS_Shell.hxx>
#include <TopoDS_Solid.hxx>
#include <TopoDS_Wire.hxx>

// boolean.cpp: this thread's cancel flag, budget deadline or memory watch says stop.
extern "C" int noshape_should_break();

namespace noshape {

bool rust_boolean_on() { return brep_enabled(); }
bool boolean_no_tree() { return brep_no_tree(); }

namespace {
// While a caller tries noshape's Boolean one way before another (RustLenient): a decline returns, even in the
// replay's strict mode; why, for the caller.
thread_local int t_lenient = 0;
} // namespace

RustLenient::RustLenient() { ++t_lenient; }
RustLenient::~RustLenient() { --t_lenient; }
std::string rust_last_decline() { return std::string(brep_last_decline()); }

occ::handle<Geom_Surface> as_plane(const occ::handle<Geom_Surface>& s, const TopoDS_Face& f)
{
  occ::handle<Geom_Surface> base = s;
  while (const occ::handle<Geom_RectangularTrimmedSurface> tr = occ::down_cast<Geom_RectangularTrimmedSurface>(base))
    base = tr->BasisSurface();
  // (Also a revolution: a line square to its axis turned, a flat ring OCCT keeps as one (c2-housing-draft's
  // Rotieren 1); not one closing on a seam, an edge twice in it (a revolved base's top disc).)
  const bool revolution = !occ::down_cast<Geom_SurfaceOfRevolution>(base).IsNull();
  if (occ::down_cast<Geom_BSplineSurface>(base).IsNull() && occ::down_cast<Geom_BezierSurface>(base).IsNull() && occ::down_cast<Geom_SurfaceOfLinearExtrusion>(base).IsNull() && !revolution)
    return s;
  if (revolution)
    for (TopExp_Explorer x(f, TopAbs_EDGE); x.More(); x.Next())
      if (BRep_Tool::IsClosed(TopoDS::Edge(x.Current()), f))
        return s;
  // (Each surface once: every conversion of a body tested all its free-form faces again, 121 ms of c2-hunting-knife's
  // fillets' acceptance checks. The surface kept with its answer, so its address isn't reused while known.)
  static std::mutex memo_mutex;
  static std::unordered_map<const Standard_Transient*, std::pair<occ::handle<Geom_Surface>, occ::handle<Geom_Plane>>> memo;
  {
    const std::lock_guard<std::mutex> lock(memo_mutex);
    if (const auto it = memo.find(base.get()); it != memo.end())
      return it->second.second.IsNull() ? s : occ::handle<Geom_Surface>(occ::down_cast<Geom_Surface>(it->second.second->Copy()));
  }
  occ::handle<Geom_Plane> plane;
  if (const GeomLib_IsPlanarSurface planar(base, Precision::Confusion()); planar.IsPlanar())
  {
    // (Its normal the surface's own, so the face stays the same way round.)
    double u0 = 0, u1 = 0, v0 = 0, v1 = 0;
    base->Bounds(u0, u1, v0, v1);
    const auto at = [](double a, double b, double k) { return Precision::IsInfinite(a) || Precision::IsInfinite(b) ? 0.0 : a + k * (b - a); };
    for (const double k : {0.5, 0.25, 0.75})
    {
      gp_Pnt p;
      gp_Vec du, dv;
      base->D1(at(u0, u1, k), at(v0, v1, k), p, du, dv);
      const gp_Vec n = du.Crossed(dv);
      if (n.Magnitude() < 1e-12)
        continue;
      const gp_Ax3 a = planar.Plan().Position();
      const gp_Dir z = a.XDirection().Crossed(a.YDirection());
      plane          = new Geom_Plane(gp_Ax3(a.Location(), n.Dot(gp_Vec(z)) < 0 ? z.Reversed() : z, a.XDirection()));
      break;
    }
  }
  {
    const std::lock_guard<std::mutex> lock(memo_mutex);
    if (memo.size() >= 4096)
      memo.clear();
    memo.emplace(base.get(), std::make_pair(base, plane));
  }
  return plane.IsNull() ? s : occ::handle<Geom_Surface>(occ::down_cast<Geom_Surface>(plane->Copy()));
}

// A B-spline face lying on a cylinder (a thread's inner face swept on its shaft's: asm-hand-drill-pinslot's Sweep 1):
// that cylinder, its normal the surface's own way (left-handed where that is inward), all 81 points of the face's
// parameter box within 1e-7 of it; else `s`.
occ::handle<Geom_Surface> as_cylinder(const occ::handle<Geom_Surface>& s, const TopoDS_Face& f)
{
  occ::handle<Geom_Surface> base = s;
  while (const occ::handle<Geom_RectangularTrimmedSurface> tr = occ::down_cast<Geom_RectangularTrimmedSurface>(base))
    base = tr->BasisSurface();
  if (occ::down_cast<Geom_BSplineSurface>(base).IsNull() && occ::down_cast<Geom_BezierSurface>(base).IsNull())
    return s;
  double u0 = 0, u1 = 0, v0 = 0, v1 = 0;
  BRepTools::UVBounds(f, u0, u1, v0, v1);
  auto at = [&](double a, double b, gp_Pnt& p, gp_Vec& n) {
    gp_Vec du, dv;
    base->D1(u0 + a * (u1 - u0), v0 + b * (v1 - v0), p, du, dv);
    n = du.Crossed(dv);
    return n.Magnitude() > 1e-12 && (n.Normalize(), true);
  };
  gp_Pnt p1, p2;
  gp_Vec n1, n2;
  if (!at(0.25, 0.3, p1, n1) || !at(0.75, 0.7, p2, n2))
    return s;
  const gp_Vec d = n1.Crossed(n2);
  if (d.Magnitude() < 1e-3)
    return s;
  const gp_Dir axis(d);
  // The normals' lines meet the axis: their closest points, seen along it.
  const gp_Vec a1 = n1 - gp_Vec(axis) * n1.Dot(gp_Vec(axis)), a2 = n2 - gp_Vec(axis) * n2.Dot(gp_Vec(axis));
  const gp_Vec w(p1, p2);
  const double den = a1.Crossed(a2).Dot(gp_Vec(axis));
  if (std::abs(den) < 1e-12)
    return s;
  const gp_Pnt c = p1.Translated(a1 * (w.Crossed(a2).Dot(gp_Vec(axis)) / den));
  const gp_Lin line(c, axis);
  const double r = line.Distance(p1);
  if (r < 1e-6)
    return s;
  bool inward = false;
  for (int i = 0; i <= 8; ++i)
    for (int j = 0; j <= 8; ++j)
    {
      gp_Pnt p;
      gp_Vec n;
      if (!at(i / 8.0, j / 8.0, p, n) || std::abs(line.Distance(p) - r) > Precision::Confusion() || std::abs(n.Dot(gp_Vec(axis))) > 1e-6)
        return s;
      const gp_Vec radial = gp_Vec(c, p) - gp_Vec(axis) * gp_Vec(c, p).Dot(gp_Vec(axis));
      const bool   in     = n.Dot(radial) < 0;
      if (i + j > 0 && in != inward)
        return s;
      inward = in;
    }
  gp_Ax3 frame(c, axis, gp_Dir(gp_Vec(c, p1) - gp_Vec(axis) * gp_Vec(c, p1).Dot(gp_Vec(axis))));
  if (inward)
    frame.YReverse();
  return new Geom_CylindricalSurface(frame, r);
}

namespace {

// Declines (the replay's strict mode, or NOSHAPE_BOOL_FALLBACK=0: fails at once, the reason in the error).
bool decline(const char* why)
{
  if (why != nullptr)
    brep_decline(why);
  if ((brep_strict() || brep_no_fallback()) && t_lenient == 0)
  {
    // (Also on stderr: a feature's FeatureScript may put its own message on the error.)
    if (brep_no_fallback())
      std::fprintf(stderr, "noshape's Boolean declined: %s\n", rust_last_decline().c_str());
    fail_unsupported("noshape's Boolean declined: " + rust_last_decline());
  }
  return false;
}

// Inputs with a larger tolerance are tolerant shapes: OCCT's. (Points are one within the largest tolerance of
// all the inputs, where OCCT goes by each point's own: kept small, as 1e-3 merged points 0.2 mm apart that OCCT
// keeps apart.)
constexpr double kMaxTol = 1e-5;
// The Rust Boolean's grey band, in tolerances (noshape_brep::GREY).
constexpr double GREY_TOL = 4.0;

occ::handle<Geom_Curve> basis_of(const occ::handle<Geom_Curve>& c)
{
  occ::handle<Geom_Curve> b = c;
  while (true)
  {
    occ::handle<Geom_TrimmedCurve> t = occ::down_cast<Geom_TrimmedCurve>(b);
    if (t.IsNull())
      return b;
    b = t->BasisCurve();
  }
}

// An ellipse or circle as a cubic B-spline through 129 of its points at its own parameters over one turn from
// `start` (within ~1e-11 of it; its parameters the conic's), else null: the curve swept into an extruded face.
occ::handle<Geom_BSplineCurve> conic_as_bspline(const occ::handle<Geom_Curve>& c, double start)
{
  if (occ::down_cast<Geom_Ellipse>(c).IsNull() && occ::down_cast<Geom_Circle>(c).IsNull())
    return occ::handle<Geom_BSplineCurve>();
  const int                                n   = 128;
  occ::handle<NCollection_HArray1<gp_Pnt>> pts = new NCollection_HArray1<gp_Pnt>(1, n + 1);
  occ::handle<NCollection_HArray1<double>> prm = new NCollection_HArray1<double>(1, n + 1);
  for (int k = 0; k <= n; ++k)
  {
    const double t = start + 2 * M_PI * k / n;
    pts->SetValue(k + 1, c->Value(t));
    prm->SetValue(k + 1, t);
  }
  GeomAPI_Interpolate fit(pts, prm, false, 1e-12);
  fit.Perform();
  return fit.IsDone() ? fit.Curve() : occ::handle<Geom_BSplineCurve>();
}

// A curve's part from `f` to `l` as a cubic B-spline through its points at its own parameters (129 of them; 33 on each
// piece between `breaks`, joined there by knots of multiplicity 3: an offset's corners in curvature), else null where
// it misses the curve by over 1e-9 m between them.
static occ::handle<Geom_BSplineCurve> interpolated_part(const occ::handle<Geom_Curve>& c, double f, double l, const std::vector<double>& breaks)
{
  // (Breaks a millionth of the range from another or an end left out: a piece that short has points too close to fit.)
  const double        gap = 1e-6 * (l - f);
  std::vector<double> at{f};
  for (const double t : breaks)
    if (t > at.back() + gap && t < l - gap)
      at.push_back(t);
  at.push_back(l);
  const int           n = at.size() > 2 ? 32 : 128;
  std::vector<gp_Pnt> poles;
  std::vector<double> ks{f};
  std::vector<int>    ms{4};
  for (size_t k = 0; k + 1 < at.size(); ++k)
  {
    const double                             a = at[k], b = at[k + 1];
    occ::handle<NCollection_HArray1<gp_Pnt>> pts = new NCollection_HArray1<gp_Pnt>(1, n + 1);
    occ::handle<NCollection_HArray1<double>> prm = new NCollection_HArray1<double>(1, n + 1);
    for (int q = 0; q <= n; ++q)
    {
      const double t = a + (b - a) * q / n;
      pts->SetValue(q + 1, c->Value(t));
      prm->SetValue(q + 1, t);
    }
    occ::handle<Geom_BSplineCurve> piece;
    try
    {
      GeomAPI_Interpolate fit(pts, prm, false, 1e-12);
      fit.Perform();
      if (!fit.IsDone())
        return occ::handle<Geom_BSplineCurve>();
      piece = fit.Curve();
    }
    catch (const Standard_Failure&)
    {
      return occ::handle<Geom_BSplineCurve>();
    }
    for (int q = 0; q < n; ++q)
    {
      const double t = a + (b - a) * (q + 0.5) / n;
      if (piece->Value(t).Distance(c->Value(t)) > 1e-9)
        return occ::handle<Geom_BSplineCurve>();
    }
    if (at.size() == 2)
      return piece;
    if (piece->Degree() != 3 || piece->IsRational())
      return occ::handle<Geom_BSplineCurve>();
    // (Its poles, the first where the piece before ended; its inner knots, then its end.)
    for (int q = k == 0 ? 1 : 2; q <= piece->NbPoles(); ++q)
      poles.push_back(piece->Pole(q));
    for (int q = 2; q < piece->NbKnots(); ++q)
    {
      ks.push_back(piece->Knot(q));
      ms.push_back(piece->Multiplicity(q));
    }
    ks.push_back(b);
    ms.push_back(k + 2 == at.size() ? 4 : 3);
  }
  NCollection_Array1<double> kk(1, static_cast<int>(ks.size()));
  NCollection_Array1<int>    mm(1, static_cast<int>(ms.size()));
  for (size_t k = 0; k < ks.size(); ++k)
  {
    kk.SetValue(static_cast<int>(k + 1), ks[k]);
    mm.SetValue(static_cast<int>(k + 1), ms[k]);
  }
  NCollection_Array1<gp_Pnt> pp(1, static_cast<int>(poles.size()));
  for (size_t k = 0; k < poles.size(); ++k)
    pp.SetValue(static_cast<int>(k + 1), poles[k]);
  return new Geom_BSplineCurve(pp, kk, mm, 3);
}

// A hyperbola's, parabola's or offset curve's part from `f` to `l` as a cubic B-spline at its own parameters (its
// parameters the curve's; null where that misses it by over 1e-9 m): an input's edge on one (a plane's section of a
// cone; a Move face's offset of an imported corner, a piece a span of its basis), the curve an extruded face sweeps
// (Shell's slabs of those, the walls on such corners).
occ::handle<Geom_BSplineCurve> part_as_bspline(const occ::handle<Geom_Curve>& c, double f, double l)
{
  std::vector<double> breaks;
  if (const occ::handle<Geom_OffsetCurve> off = occ::down_cast<Geom_OffsetCurve>(c))
  {
    if (const occ::handle<Geom_BSplineCurve> bs = occ::down_cast<Geom_BSplineCurve>(basis_of(off->BasisCurve())))
      for (int k = 1; k <= bs->NbKnots(); ++k)
        breaks.push_back(bs->Knot(k));
    return interpolated_part(c, f, l, breaks);
  }
  if (occ::down_cast<Geom_Hyperbola>(c).IsNull() && occ::down_cast<Geom_Parabola>(c).IsNull())
    return occ::handle<Geom_BSplineCurve>();
  return interpolated_part(c, f, l, breaks);
}

void push3(rust::Vec<double>& v, const gp_XYZ& p)
{
  v.push_back(p.X());
  v.push_back(p.Y());
  v.push_back(p.Z());
}

// NURBS for the Rust side (`b.nurbs`, back to back; returns where it starts): a curve as 0, its dimension,
// degree, knot count (each knot as often as its multiplicity), pole count, rational, then its knots, poles and
// weights; a surface as 1, its degrees, knot counts, pole counts, rational, knots (u, v), poles (row by row, u
// first), weights. Periodic ones made non-periodic first (the same curve, the same parameters).
double push_nurbs(rust::Vec<double>& out, const occ::handle<Geom_BSplineCurve>& c0, const TopLoc_Location& loc)
{
  occ::handle<Geom_BSplineCurve> c = occ::down_cast<Geom_BSplineCurve>(c0->Copy());
  if (c->IsPeriodic())
    c->SetNotPeriodic();
  if (!loc.IsIdentity())
    c->Transform(loc.Transformation());
  const double at = static_cast<double>(out.size());
  const NCollection_Array1<double>& k = c->KnotSequence();
  out.push_back(0);
  out.push_back(3);
  out.push_back(c->Degree());
  out.push_back(k.Length());
  out.push_back(c->NbPoles());
  out.push_back(c->IsRational() ? 1 : 0);
  for (int i = k.Lower(); i <= k.Upper(); ++i)
    out.push_back(k(i));
  for (int i = 1; i <= c->NbPoles(); ++i)
    push3(out, c->Pole(i).XYZ());
  if (c->IsRational())
    for (int i = 1; i <= c->NbPoles(); ++i)
      out.push_back(c->Weight(i));
  return at;
}

// A curve on a face's parameter plane, its parameters kept: a B-spline or a line (as a degree 1 one over
// `first`..`last`); null for others.
double push_nurbs2(rust::Vec<double>& out, const occ::handle<Geom2d_Curve>& c0, double first, double last)
{
  occ::handle<Geom2d_Curve> c = c0;
  while (const occ::handle<Geom2d_TrimmedCurve> t = occ::down_cast<Geom2d_TrimmedCurve>(c))
    c = t->BasisCurve();
  const double at = static_cast<double>(out.size());
  if (const occ::handle<Geom2d_Line> l = occ::down_cast<Geom2d_Line>(c))
  {
    const gp_Pnt2d a = l->Value(first), z = l->Value(last);
    for (const double x : {0.0, 2.0, 1.0, 4.0, 2.0, 0.0, first, first, last, last, a.X(), a.Y(), 0.0, z.X(), z.Y(), 0.0})
      out.push_back(x);
    return at;
  }
  occ::handle<Geom2d_BSplineCurve> b = occ::down_cast<Geom2d_BSplineCurve>(c);
  if (b.IsNull())
    return -1;
  b = occ::down_cast<Geom2d_BSplineCurve>(b->Copy());
  if (b->IsPeriodic())
    b->SetNotPeriodic();
  const NCollection_Array1<double>& k = b->KnotSequence();
  for (const double x : {0.0, 2.0, (double)b->Degree(), (double)k.Length(), (double)b->NbPoles(), b->IsRational() ? 1.0 : 0.0})
    out.push_back(x);
  for (int i = k.Lower(); i <= k.Upper(); ++i)
    out.push_back(k(i));
  for (int i = 1; i <= b->NbPoles(); ++i)
  {
    out.push_back(b->Pole(i).X());
    out.push_back(b->Pole(i).Y());
    out.push_back(0);
  }
  if (b->IsRational())
    for (int i = 1; i <= b->NbPoles(); ++i)
      out.push_back(b->Weight(i));
  return at;
}

double push_nurbs_surface(rust::Vec<double>& out, const occ::handle<Geom_BSplineSurface>& s0, const TopLoc_Location& loc)
{
  occ::handle<Geom_BSplineSurface> s = occ::down_cast<Geom_BSplineSurface>(s0->Copy());
  if (s->IsUPeriodic())
    s->SetUNotPeriodic();
  if (s->IsVPeriodic())
    s->SetVNotPeriodic();
  if (!loc.IsIdentity())
    s->Transform(loc.Transformation());
  const double at = static_cast<double>(out.size());
  const NCollection_Array1<double>& ku = s->UKnotSequence();
  const NCollection_Array1<double>& kv = s->VKnotSequence();
  const bool                        rational = s->IsURational() || s->IsVRational();
  for (const double x : {1.0, (double)s->UDegree(), (double)s->VDegree(), (double)ku.Length(), (double)kv.Length(), (double)s->NbUPoles(), (double)s->NbVPoles(), rational ? 1.0 : 0.0})
    out.push_back(x);
  for (int i = ku.Lower(); i <= ku.Upper(); ++i)
    out.push_back(ku(i));
  for (int i = kv.Lower(); i <= kv.Upper(); ++i)
    out.push_back(kv(i));
  for (int i = 1; i <= s->NbUPoles(); ++i)
    for (int j = 1; j <= s->NbVPoles(); ++j)
      push3(out, s->Pole(i, j).XYZ());
  if (rational)
    for (int i = 1; i <= s->NbUPoles(); ++i)
      for (int j = 1; j <= s->NbVPoles(); ++j)
        out.push_back(s->Weight(i, j));
  return at;
}

// Offset surface `off` (a B-spline's) as a B-spline within 1e-7 of it over face `f`'s parameter range (grown by a
// thousandth, within the surface's), on the same parameters; null where OCCT's approximation doesn't get there.
static occ::handle<Geom_BSplineSurface> offset_as_bspline(const occ::handle<Geom_OffsetSurface>& off, const TopoDS_Face& f)
{
  double u0, u1, v0, v1, a0, a1, b0, b1;
  BRepTools::UVBounds(f, u0, u1, v0, v1);
  // (Kept for the surface and the face's parameters, the most recent first: the same offset face goes through one
  // Boolean after another (c2-impeller-loft's shell: a third of Boolean 2's time fitting it again).)
  struct Fit
  {
    occ::handle<Geom_OffsetSurface>  off;
    std::array<double, 4>            uv;
    occ::handle<Geom_BSplineSurface> fit;
  };
  static std::mutex      fits_lock;
  static std::deque<Fit> fits;
  const std::array<double, 4> uv{u0, u1, v0, v1};
  {
    const LockedSection               locked_section_fits;
    const std::lock_guard<std::mutex> lock(fits_lock);
    for (auto it = fits.begin(); it != fits.end(); ++it)
      if (it->off == off && it->uv == uv)
      {
        Fit hit = *it;
        fits.erase(it);
        fits.push_front(hit);
        return hit.fit;
      }
  }
  off->Bounds(a0, a1, b0, b1);
  const double du = 1e-3 * (u1 - u0), dv = 1e-3 * (v1 - v0);
  occ::handle<Geom_BSplineSurface> made;
  try
  {
    const occ::handle<Geom_RectangularTrimmedSurface> part = new Geom_RectangularTrimmedSurface(off, std::max(a0, u0 - du), std::min(a1, u1 + du), std::max(b0, v0 - dv), std::min(b1, v1 + dv));
    GeomConvert_ApproxSurface fit(part, 1e-7, GeomAbs_C1, GeomAbs_C1, 9, 9, 200, 0);
    if (fit.IsDone() && fit.HasResult() && fit.MaxError() <= 1e-7)
      made = fit.Surface();
  }
  catch (const Standard_Failure&)
  {
  }
  const LockedSection               locked_section_fits;
  const std::lock_guard<std::mutex> lock(fits_lock);
  fits.push_front(Fit{off, uv, made});
  if (fits.size() > 64)
    fits.pop_back();
  return made;
}

// `s` as a flat body (its maps' indices are the body's), or why not.
// `s` as a flat body (its maps' indices are the body's), or why not.
const char* to_body(const OcShape& s, BrepBody& b, double& max_tol)
{
  const ShapeIMap& fm = s.map(TopAbs_FACE);
  const ShapeIMap& em = s.map(TopAbs_EDGE);
  const ShapeIMap& vm = s.map(TopAbs_VERTEX);
  const ShapeIMap& sm = s.map(TopAbs_SOLID);
  // (Or an edge alone: a line's common with a solid; or faces alone: sheets apart.)
  if ((sm.Extent() == 0 || fm.Extent() == 0) && !(sm.Extent() == 0 && fm.Extent() == 0 && em.Extent() == 1) && !(sm.Extent() == 0 && fm.Extent() > 0))
    return "no solid";
  b.vertices.reserve(3 * vm.Extent());
  for (int i = 1; i <= vm.Extent(); ++i)
  {
    const TopoDS_Vertex& v = TopoDS::Vertex(vm(i));
    const gp_Pnt         p = BRep_Tool::Pnt(v);
    max_tol                = std::max(max_tol, BRep_Tool::Tolerance(v));
    b.vertex_tol.push_back(BRep_Tool::Tolerance(v));
    b.vertices.push_back(p.X());
    b.vertices.push_back(p.Y());
    b.vertices.push_back(p.Z());
  }
  b.edges.reserve(2 * em.Extent());
  for (int i = 1; i <= em.Extent(); ++i)
  {
    const TopoDS_Edge e = TopoDS::Edge(em(i).Oriented(TopAbs_FORWARD));
    if (BRep_Tool::Degenerated(e))
    {
      // A cone's apex.
      TopoDS_Vertex v1, v2;
      TopExp::Vertices(e, v1, v2);
      if (v1.IsNull() || !v1.IsSame(v2))
        return "a degenerate edge";
      b.curves.push_back(2);
      for (int k = 0; k < 10; ++k)
        b.curves.push_back(0);
      // (One per edge, as `curves`: an ellipse after an apex read another edge's minor radius, 0 there: "degenerate".)
      b.ellipse_minor.push_back(0);
      b.edges.push_back(static_cast<uint32_t>(vm.FindIndex(v1) - 1));
      b.edges.push_back(static_cast<uint32_t>(vm.FindIndex(v1) - 1));
      b.edge_tol.push_back(BRep_Tool::Tolerance(e));
      continue;
    }
    TopLoc_Location               loc;
    double                        f = 0, l = 0;
    const occ::handle<Geom_Curve> c = BRep_Tool::Curve(e, loc, f, l);
    if (c.IsNull())
      return "an edge without a curve";
    const occ::handle<Geom_Curve>        bc   = basis_of(c);
    const occ::handle<Geom_Circle>       circ = occ::down_cast<Geom_Circle>(bc);
    // (A Bézier curve (Shell's slabs of B-spline faces have them): as the B-spline it is, the same parameters.)
    const occ::handle<Geom_BezierCurve>  bzc  = occ::down_cast<Geom_BezierCurve>(bc);
    // (A hyperbola or parabola: a B-spline of it, its parameters.)
    occ::handle<Geom_BSplineCurve> bsc = bzc.IsNull() ? occ::down_cast<Geom_BSplineCurve>(bc) : GeomConvert::CurveToBSplineCurve(bzc);
    if (bsc.IsNull())
      bsc = part_as_bspline(bc, f, l);
    const occ::handle<Geom_Ellipse>      ell  = occ::down_cast<Geom_Ellipse>(bc);
    if (occ::down_cast<Geom_Line>(bc).IsNull() && circ.IsNull() && bsc.IsNull() && ell.IsNull())
      return !occ::down_cast<Geom_Ellipse>(bc).IsNull() ? "an ellipse edge" : !occ::down_cast<Geom_Conic>(bc).IsNull() ? "a conic edge" : "a curved edge";
    TopoDS_Vertex v1, v2;
    TopExp::Vertices(e, v1, v2);
    if (v1.IsNull() || v2.IsNull())
      return "an edge without vertices";
    // (A closed B-spline: the whole of a closed curve, one vertex where it starts.)
    const bool closed_bs = !bsc.IsNull() && bsc->IsClosed() && std::abs(f - bsc->FirstParameter()) < 1e-12 && std::abs(l - bsc->LastParameter()) < 1e-12;
    // (A circle or ellipse round from its one vertex: a whole turn, or short of one by less than the vertex's tolerance
    // along it (c2-impeller-loft's after its chamfer 26: 1.2e-7 of a turn short).)
    const double radius    = !circ.IsNull() ? circ->Radius() : !ell.IsNull() ? ell->MajorRadius() : 0;
    const bool   whole_turn = std::abs(l - f - 2 * M_PI) <= 1e-9 || radius * std::abs(l - f - 2 * M_PI) <= BRep_Tool::Tolerance(v1);
    if (v1.IsSame(v2) && !closed_bs && ((circ.IsNull() && ell.IsNull()) || !whole_turn))
      return "a closed edge";
    b.ellipse_minor.push_back(ell.IsNull() ? 0 : ell->MinorRadius());
    if (!bsc.IsNull())
    {
      // A B-spline: kind 5, where its NURBS starts, its parameters from the edge's start to its end.
      b.curves.push_back(5);
      b.curves.push_back(push_nurbs(b.nurbs, bsc, loc));
      b.curves.push_back(f);
      b.curves.push_back(l);
      for (int k = 0; k < 7; ++k)
        b.curves.push_back(0);
    }
    else if (!ell.IsNull())
    {
      // An ellipse: kind 3, its frame (its parameter OCCT's), major radius (the minor in `ellipse_minor`).
      const gp_Elips g = ell->Elips().Transformed(loc.Transformation());
      b.curves.push_back(3);
      push3(b.curves, g.Location().XYZ());
      push3(b.curves, g.Axis().Direction().XYZ());
      push3(b.curves, g.XAxis().Direction().XYZ());
      b.curves.push_back(g.MajorRadius());
    }
    else if (circ.IsNull())
      for (int k = 0; k < 11; ++k)
        b.curves.push_back(0);
    else
    {
      const gp_Circ g = circ->Circ().Transformed(loc.Transformation());
      b.curves.push_back(1);
      push3(b.curves, g.Location().XYZ());
      push3(b.curves, g.Axis().Direction().XYZ());
      push3(b.curves, g.XAxis().Direction().XYZ());
      b.curves.push_back(g.Radius());
    }
    max_tol = std::max(max_tol, BRep_Tool::Tolerance(e));
    b.edge_tol.push_back(BRep_Tool::Tolerance(e));
    b.edges.push_back(static_cast<uint32_t>(vm.FindIndex(v1) - 1));
    b.edges.push_back(static_cast<uint32_t>(vm.FindIndex(v2) - 1));
  }
  b.face_loops.push_back(0);
  b.loop_uses.push_back(0);
  std::vector<int>  seen(em.Extent() + 1, 0);
  std::vector<bool> seen_reversed(em.Extent() + 1, false);
  for (int i = 1; i <= fm.Extent(); ++i)
  {
    const TopoDS_Face&                    f = TopoDS::Face(fm(i));
    TopLoc_Location                       loc;
    occ::handle<Geom_Surface>             surf = BRep_Tool::Surface(f, loc);
    // (A trimmed surface's own: the same parameters.)
    while (const occ::handle<Geom_RectangularTrimmedSurface> tr = occ::down_cast<Geom_RectangularTrimmedSurface>(surf))
      surf = tr->BasisSurface();
    surf = as_plane(surf, f);
    // (An offset surface (Shell's slabs): the plane, cylinder, cone, ... OCCT keeps as its equivalent; else a
    // B-spline within 1e-7 of it over the face's parameters (the same parameters, so its curves on it stay).)
    if (const occ::handle<Geom_OffsetSurface> off = occ::down_cast<Geom_OffsetSurface>(surf))
    {
      if (occ::handle<Geom_Surface> eq = off->Surface(); !eq.IsNull())
      {
        // (Its equivalent may be trimmed: Move face's offset of a face on an extrusion, a trimmed extrusion.)
        while (const occ::handle<Geom_RectangularTrimmedSurface> tr = occ::down_cast<Geom_RectangularTrimmedSurface>(eq))
          eq = tr->BasisSurface();
        surf = eq;
      }
      else if (const occ::handle<Geom_BSplineSurface> fit = offset_as_bspline(off, f); !fit.IsNull())
        surf = fit;
    }
    const occ::handle<Geom_Plane>         pl   = occ::down_cast<Geom_Plane>(surf);
    const occ::handle<Geom_CylindricalSurface> cyl = occ::down_cast<Geom_CylindricalSurface>(surf);
    const occ::handle<Geom_ConicalSurface>     con = occ::down_cast<Geom_ConicalSurface>(surf);
    const occ::handle<Geom_BezierSurface>      bzs = occ::down_cast<Geom_BezierSurface>(surf);
    const occ::handle<Geom_BSplineSurface>     bss = bzs.IsNull() ? occ::down_cast<Geom_BSplineSurface>(surf) : GeomConvert::SurfaceToBSplineSurface(bzs);
    const occ::handle<Geom_ToroidalSurface>    tor = occ::down_cast<Geom_ToroidalSurface>(surf);
    const occ::handle<Geom_SphericalSurface>   sph = occ::down_cast<Geom_SphericalSurface>(surf);
    const occ::handle<Geom_SurfaceOfLinearExtrusion> ext = occ::down_cast<Geom_SurfaceOfLinearExtrusion>(surf);
    const occ::handle<Geom_SurfaceOfRevolution>      rvl = occ::down_cast<Geom_SurfaceOfRevolution>(surf);
    // (A sweep of a B-spline only; an extrusion's ellipse or circle as one.)
    occ::handle<Geom_BSplineCurve> swept = occ::down_cast<Geom_BSplineCurve>(basis_of(!ext.IsNull() ? ext->BasisCurve() : !rvl.IsNull() ? rvl->BasisCurve() : occ::handle<Geom_Curve>()));
    // (The turn the face's parameters are on: a face from pi to 3 pi starts its turn at pi. A revolution's profile
    // is along v: cf-snap-hook's revolved arcs, tori kept as revolutions.)
    if (swept.IsNull() && (!ext.IsNull() || !rvl.IsNull()))
    {
      double u0 = 0, u1 = 0, v0 = 0, v1 = 0;
      BRepTools::UVBounds(f, u0, u1, v0, v1);
      const double a0 = ext.IsNull() ? v0 : u0, a1 = ext.IsNull() ? v1 : u1;
      const bool   first = a0 > -1e-9 && a1 < 2 * M_PI + 1e-9;
      swept = conic_as_bspline(basis_of(!ext.IsNull() ? ext->BasisCurve() : rvl->BasisCurve()), first || a1 - a0 > 2 * M_PI + 1e-9 ? 0.0 : a0);
    }
    // (A hyperbola's or parabola's over the face's range of it, a little more either side.)
    if (swept.IsNull() && !ext.IsNull())
    {
      double u0 = 0, u1 = 0, v0 = 0, v1 = 0;
      BRepTools::UVBounds(f, u0, u1, v0, v1);
      const double m = 0.01 * (u1 - u0);
      swept = part_as_bspline(basis_of(ext->BasisCurve()), u0 - m, u1 + m);
    }
    const bool free = !bss.IsNull() || !tor.IsNull() || !sph.IsNull() || ((!ext.IsNull() || !rvl.IsNull()) && !swept.IsNull());
    if (pl.IsNull() && cyl.IsNull() && con.IsNull() && !free)
    {
      const GeomAbs_SurfaceType t = GeomAdaptor_Surface(surf).GetType();
      return t == GeomAbs_Torus ? "a torus face" : t == GeomAbs_Sphere ? "a sphere face" : t == GeomAbs_OffsetSurface ? "an offset face" : t == GeomAbs_SurfaceOfRevolution ? "a face of revolution" : t == GeomAbs_SurfaceOfExtrusion ? "an extruded face" : "a curved face";
    }
    if (f.Orientation() != TopAbs_FORWARD && f.Orientation() != TopAbs_REVERSED)
      return "an internal face";
    max_tol   = std::max(max_tol, BRep_Tool::Tolerance(f));
    b.face_tol.push_back(BRep_Tool::Tolerance(f));
    bool flip = false;
    if (!pl.IsNull())
    {
      // Its normal X × Y (a left-handed frame's is minus its axis).
      const gp_Pln  p = pl->Pln().Transformed(loc.Transformation());
      const gp_Ax3& a = p.Position();
      b.surfaces.push_back(0);
      push3(b.surfaces, p.Location().XYZ());
      push3(b.surfaces, a.XDirection().Crossed(a.YDirection()).XYZ());
      for (int k = 0; k < 5; ++k)
        b.surfaces.push_back(0);
    }
    else if (!bss.IsNull())
    {
      // A B-spline: kind 3, where its NURBS starts; its edges' curves on it below.
      b.surfaces.push_back(3);
      b.surfaces.push_back(push_nurbs_surface(b.nurbs, bss, loc));
      for (int k = 0; k < 10; ++k)
        b.surfaces.push_back(0);
    }
    else if (!tor.IsNull() || !sph.IsNull())
    {
      // A torus (4) or sphere (5): origin, x and y directions, size (negative: a left-handed frame), a torus's
      // minor radius; its parameters OCCT's.
      const gp_Ax3 a = !tor.IsNull() ? tor->Torus().Transformed(loc.Transformation()).Position() : sph->Sphere().Transformed(loc.Transformation()).Position();
      const double h = a.Direct() ? 1.0 : -1.0;
      b.surfaces.push_back(!tor.IsNull() ? 4 : 5);
      push3(b.surfaces, a.Location().XYZ());
      push3(b.surfaces, a.XDirection().XYZ());
      push3(b.surfaces, a.YDirection().XYZ());
      b.surfaces.push_back(h * (!tor.IsNull() ? tor->MajorRadius() : sph->Radius()));
      b.surfaces.push_back(!tor.IsNull() ? tor->MinorRadius() : 0);
    }
    else if (!ext.IsNull())
    {
      // A B-spline swept along a direction (6): where its NURBS starts, the direction.
      b.surfaces.push_back(6);
      b.surfaces.push_back(push_nurbs(b.nurbs, swept, loc));
      push3(b.surfaces, ext->Direction().Transformed(loc.Transformation()).XYZ());
      for (int k = 0; k < 7; ++k)
        b.surfaces.push_back(0);
    }
    else if (!rvl.IsNull())
    {
      // A B-spline revolved (7): where its NURBS starts, the axis.
      const gp_Ax1 ax = rvl->Axis().Transformed(loc.Transformation());
      b.surfaces.push_back(7);
      b.surfaces.push_back(push_nurbs(b.nurbs, swept, loc));
      push3(b.surfaces, ax.Location().XYZ());
      push3(b.surfaces, ax.Direction().XYZ());
      for (int k = 0; k < 4; ++k)
        b.surfaces.push_back(0);
    }
    else if (!con.IsNull())
    {
      // As a cylinder's below; its half-angle the other way about a left-handed frame's axis.
      const gp_Cone c = con->Cone().Transformed(loc.Transformation());
      const gp_Ax3& a = c.Position();
      b.surfaces.push_back(2);
      push3(b.surfaces, c.Location().XYZ());
      push3(b.surfaces, a.XDirection().Crossed(a.YDirection()).XYZ());
      push3(b.surfaces, a.XDirection().XYZ());
      b.surfaces.push_back(c.RefRadius());
      b.surfaces.push_back(a.Direct() ? c.SemiAngle() : -c.SemiAngle());
      flip = !a.Direct();
    }
    else
    {
      // A left-handed frame is the right-handed one about the other way of its axis, with the normal
      // inward (the face the other way round).
      const gp_Cylinder c = cyl->Cylinder().Transformed(loc.Transformation());
      const gp_Ax3&     a = c.Position();
      b.surfaces.push_back(1);
      push3(b.surfaces, c.Location().XYZ());
      push3(b.surfaces, a.XDirection().Crossed(a.YDirection()).XYZ());
      push3(b.surfaces, a.XDirection().XYZ());
      b.surfaces.push_back(c.Radius());
      b.surfaces.push_back(0);
      flip = !a.Direct();
    }
    b.reversed.push_back((f.Orientation() == TopAbs_REVERSED) != flip);
    for (TopoDS_Iterator wi(f); wi.More(); wi.Next())
    {
      // (A vertex inside it (INTERNAL, on no wire: Shell's slabs of a part with one) left out: OCCT's result keeps
      // none in the faces it splits either (shfall a7bdd15b); any difference shows in the result's counts.)
      if (wi.Value().ShapeType() == TopAbs_VERTEX)
        continue;
      if (wi.Value().ShapeType() != TopAbs_WIRE)
        return "a vertex in a face";
      for (TopoDS_Iterator ei(wi.Value()); ei.More(); ei.Next())
      {
        const TopoDS_Shape& e = ei.Value();
        const int           k = em.FindIndex(e);
        if (k <= 0)
          return "an internal edge";
        // An edge inside the face (INTERNAL): noshape's Boolean keeps it inside the face's piece it lies in.
        if (e.Orientation() != TopAbs_FORWARD && e.Orientation() != TopAbs_REVERSED)
        {
          if (e.Orientation() == TopAbs_EXTERNAL)
            return "an external edge";
          b.face_inner_edges.push_back(static_cast<uint32_t>(i - 1));
          b.face_inner_edges.push_back(static_cast<uint32_t>(k - 1));
          continue;
        }
        // A seam (twice in a cylinder's or cone's face) once each way. In a plane's a slit, once each way: a flat closed
        // B-spline's seam, taken as its plane here or already in the file (britatap's cut, its tool's cap).
        const bool reversed = e.Orientation() == TopAbs_REVERSED;
        if (seen[k] == i && (!pl.IsNull() ? seen_reversed[k] == reversed : (cyl.IsNull() && con.IsNull() && !free) || BRep_Tool::IsClosed(TopoDS::Edge(e), f) == false))
          return "an edge twice in a face";
        seen[k] = i;
        seen_reversed[k] = reversed;
        b.uses.push_back(static_cast<uint32_t>(2 * (k - 1) + (reversed ? 1 : 0)));
      }
      // (A wire of edges inside it alone: no loop.)
      if (b.loop_uses.back() != static_cast<uint32_t>(b.uses.size()))
        b.loop_uses.push_back(static_cast<uint32_t>(b.uses.size()));
    }
    b.face_loops.push_back(static_cast<uint32_t>(b.loop_uses.size() - 1));
    if (free)
    {
      // Its edges' curves on it (face, edge, a seam's other one, where its NURBS starts, the edge's parameters).
      const TopoDS_Face ff = TopoDS::Face(f.Oriented(TopAbs_FORWARD));
      ShapeIMap         done;
      for (TopExp_Explorer x(ff, TopAbs_EDGE); x.More(); x.Next())
      {
        const TopoDS_Edge e = TopoDS::Edge(x.Current().Oriented(TopAbs_FORWARD));
        if (done.Contains(e))
          continue;
        done.Add(e);
        const bool closed = BRep_Tool::IsClosed(e, ff);
        for (int second = 0; second < (closed ? 2 : 1); ++second)
        {
          double                          a = 0, z = 0;
          const occ::handle<Geom2d_Curve> pc = BRep_Tool::CurveOnSurface(second ? TopoDS::Edge(e.Reversed()) : e, ff, a, z);
          if (pc.IsNull())
            return "an edge without its curve on a face";
          const double at = push_nurbs2(b.nurbs, pc, a, z);
          if (at < 0)
            return "a curve on a free-form face other than a line or B-spline";
          for (const double v : {(double)(i - 1), (double)(em.FindIndex(e) - 1), (double)second, at, a, z})
            b.pcurves.push_back(v);
        }
      }
    }
  }
  b.solid_shells.push_back(0);
  b.shell_faces.push_back(0);
  for (int i = 1; i <= sm.Extent(); ++i)
  {
    for (TopoDS_Iterator si(sm(i)); si.More(); si.Next())
    {
      if (si.Value().ShapeType() != TopAbs_SHELL)
        return "a solid of other than shells";
      for (TopoDS_Iterator fi(si.Value()); fi.More(); fi.Next())
      {
        const int k = fm.FindIndex(fi.Value());
        if (k <= 0)
          return "a shell's face not mapped";
        b.faces_of_shells.push_back(static_cast<uint32_t>(k - 1));
      }
      b.shell_faces.push_back(static_cast<uint32_t>(b.faces_of_shells.size()));
    }
    b.solid_shells.push_back(static_cast<uint32_t>(b.shell_faces.size() - 1));
  }
  if (sm.Extent() > 0 && b.faces_of_shells.size() != static_cast<size_t>(fm.Extent()))
    return "faces outside the solids";
  return nullptr;
}

} // namespace

rust::String brep_body_of(const OcShape& s, BrepBody& out)
{
  // (Called noexcept from Rust: an exception would terminate the process.)
  try
  {
    double      tol = 0;
    const char* why = to_body(s, out, tol);
    return rust::String(why != nullptr ? why : "");
  }
  catch (...)
  {
    return rust::String("OCCT threw converting it");
  }
}

static gp_Pnt2d next_uv(const occ::handle<ShapeAnalysis_Surface>& q, const occ::handle<Geom_Surface>& s, const gp_Pnt2d& uv, const gp_Pnt& p);

namespace
{

// `s` as a flat body, from its cache (made here the first time).
const char* cached_body(const OcShape& s, BrepBody& b, double& max_tol)
{
  if (std::getenv("NOSHAPE_BREP_NOCACHE") != nullptr)
    return to_body(s, b, max_tol);
  {
    const LockedSection locked_section_253;
    const std::lock_guard<std::mutex> lock(s.myBrepLock);
    if (s.myBrepWhy != nullptr)
      return s.myBrepWhy;
    if (s.myBrep)
    {
      b       = *s.myBrep;
      max_tol = std::max(max_tol, s.myBrepTol);
      return nullptr;
    }
  }
  // A result of this Boolean's, its body not remapped yet (rust_boolean_keep).
  std::function<std::shared_ptr<const BrepBody>(const OcShape&)> lazy;
  {
    const LockedSection locked_section_266;
    const std::lock_guard<std::mutex> lock(s.myBrepLock);
    std::swap(lazy, s.myBrepLazy);
  }
  if (lazy)
    if (std::shared_ptr<const BrepBody> kept = lazy(s))
    {
      const LockedSection locked_section_272;
      const std::lock_guard<std::mutex> lock(s.myBrepLock);
      if (!s.myBrep)
        s.myBrep = kept;
      b       = *s.myBrep;
      max_tol = std::max(max_tol, s.myBrepTol);
      return nullptr;
    }
  double      tol = 0;
  const char* why = to_body(s, b, tol);
  const LockedSection locked_section_281;
  const std::lock_guard<std::mutex> lock(s.myBrepLock);
  if (why != nullptr)
    s.myBrepWhy = why;
  else if (!s.myBrep)
  {
    s.myBrep    = std::make_shared<BrepBody>(b);
    s.myBrepTol = tol;
  }
  max_tol = std::max(max_tol, tol);
  return why;
}

// Shapes freed on a thread of their own (one, for the process's life: its queue is never destroyed).
void free_later(std::vector<TopoDS_Shape>&& shapes)
{
  struct Queue
  {
    std::mutex                             m;
    std::condition_variable                cv;
    std::deque<std::vector<TopoDS_Shape>> items;
  };
  static Queue* const q = [] {
    Queue* made = new Queue();
    std::thread([made] {
      for (;;)
      {
        std::vector<TopoDS_Shape> next;
        {
          std::unique_lock<std::mutex> lock(made->m);
          made->cv.wait(lock, [made] { return !made->items.empty(); });
          next = std::move(made->items.front());
          made->items.pop_front();
        }
        next.clear();
      }
    }).detach();
    return made;
  }();
  {
    const std::lock_guard<std::mutex> lock(q->m);
    q->items.push_back(std::move(shapes));
  }
  q->cv.notify_one();
}

// Set once the process exits: Windows runs the exiting thread's thread_local destructors after the atexit handlers,
// inside its shutdown, where no thread can be started (the freer's first start threw out of ~Built: the CLI's exit
// code 0xC0000409 after a user's E2 printed its result).
std::atomic<bool> g_exiting{false};

void watch_exit()
{
  static std::once_flag once;
  std::call_once(once, [] { std::atexit([] { g_exiting.store(true); }); });
}

// This thread's last result (its flat body, the shapes built for its entities, the tolerance), for
// rust_boolean_keep.
struct Built
{
  BrepBody                  body;
  std::vector<TopoDS_Shape> v, e, f, s;
  // Per face: the target's own (argument 0's), as it was.
  std::vector<char>         target_face;
  double                    tol = 0;
  bool                      set = false;
  Built() { watch_exit(); }
  Built(const Built&)            = delete;
  Built& operator=(const Built&) = delete;
  Built(Built&&)                 = default;
  Built& operator=(Built&&)      = default;
  // (The thread's exit frees them otherwise, and a regeneration waits for that: the cancelled 45 / 45 knurl's
  // FeatureScript thread spent 60-180 ms freeing its last Boolean's faces, CANCEL-LATENCY.)
  ~Built()
  {
    std::vector<TopoDS_Shape> all;
    for (std::vector<TopoDS_Shape>* x : {&v, &e, &f, &s})
    {
      all.insert(all.end(), std::make_move_iterator(x->begin()), std::make_move_iterator(x->end()));
      x->clear();
    }
    if (all.empty())
      return;
    // (At the exit, left to it: nothing to gain freeing them, and no thread to free them on.)
    if (g_exiting.load())
    {
      static_cast<void>(new std::vector<TopoDS_Shape>(std::move(all)));
      return;
    }
    try
    {
      free_later(std::move(all));
    }
    catch (...)
    {
      // (No freer thread: freed here as `all` goes.)
    }
  }
};
thread_local Built t_built;

gp_Pnt point_of(const BrepBody& b, uint32_t v)
{
  return gp_Pnt(b.vertices[3 * v], b.vertices[3 * v + 1], b.vertices[3 * v + 2]);
}

const TopoDS_Shape& input(const std::vector<const OcShape*>& srcs, uint32_t arg, TopAbs_ShapeEnum kind, uint32_t index)
{
  return srcs[arg]->map(kind)(static_cast<int>(index) + 1);
}

// An ellipse's edge as OCCT makes it (BOPAlgo_PaveFiller::MakeBlocks): on its section's curve, its parameters
// within the part of it the edge is in, its curves on the two faces (made over that part).
struct EllEdge
{
  occ::handle<Geom_Curve>   curve;
  TopoDS_Face               face[2];
  occ::handle<Geom2d_Curve> pcurve[2];
  double                    t0 = 0, t1 = 0, tol = 0;
  // OCCT's ellipse round the other way (its axis against ours): the edge runs from its end to its start.
  bool reversed = false;
  // Made straight between its vertices instead (a few tolerances long): its curves on the faces projected.
  bool straight = false;
  // Ours where OCCT's section is a circle: its curves on the faces projected.
  bool own = false;
};

// OCCT's sections of pairs of the arguments' faces (arg, face, arg, face; the earlier argument's first).
using Sections = std::map<std::array<uint32_t, 4>, std::vector<IntTools_Curve>>;

// A ring torus's face: its extent along each axis over its UV bounds, exact there (a little larger than the face
// where it is trimmed off them; OCCT's optimal box searches it, most of c2-rings-loft's wedge cut's time). Along a
// direction, (R + r cos v) cos(u - phi) rho + r c sin v: the u extreme of cos(u - phi) is the same for every v, then
// a cos v + b sin v over v0..v1.
static bool torus_box(const TopoDS_Face& f, Bnd_Box& box)
{
  const BRepAdaptor_Surface s(f, false);
  if (s.GetType() != GeomAbs_Torus)
    return false;
  double u0 = 0, u1 = 0, v0 = 0, v1 = 0;
  BRepTools::UVBounds(f, u0, u1, v0, v1);
  const gp_Torus t = s.Torus();
  const double   R = t.MajorRadius(), r = t.MinorRadius();
  if (!(R > r && r > 0) || u1 - u0 > 2 * M_PI + 1e-9 || v1 - v0 > 2 * M_PI + 1e-9 || u1 < u0 || v1 < v0)
    return false;
  const gp_Ax3& ax = t.Position();
  const gp_XYZ  o = ax.Location().XYZ(), x = ax.XDirection().XYZ(), y = ax.YDirection().XYZ(), z = ax.Direction().XYZ();
  // (Whether angle `a` is in lo..hi, a turn either way.)
  const auto in = [](double a, double lo, double hi) { return lo + std::remainder(a - lo - M_PI, 2 * M_PI) + M_PI <= hi; };
  // (The greatest of p cos w + q sin w over lo..hi.)
  const auto most = [&](double p, double q, double lo, double hi) {
    double m = std::max(p * std::cos(lo) + q * std::sin(lo), p * std::cos(hi) + q * std::sin(hi));
    if (in(std::atan2(q, p), lo, hi))
      m = std::max(m, std::hypot(p, q));
    return m;
  };
  double lo[3], hi[3];
  for (int k = 0; k < 3; ++k)
  {
    const double a = x.Coord(k + 1), b = y.Coord(k + 1), c = z.Coord(k + 1), rho = std::hypot(a, b);
    const double phi = std::atan2(b, a);
    // (cos(u - phi)'s greatest and least over u0..u1.)
    const double cu0 = std::cos(u0 - phi), cu1 = std::cos(u1 - phi);
    const double cmax = in(phi, u0, u1) ? 1.0 : std::max(cu0, cu1), cmin = in(phi + M_PI, u0, u1) ? -1.0 : std::min(cu0, cu1);
    hi[k] = o.Coord(k + 1) + R * rho * cmax + most(r * rho * cmax, r * c, v0, v1);
    lo[k] = o.Coord(k + 1) + R * rho * cmin - most(-r * rho * cmin, -r * c, v0, v1);
  }
  // (Padded as OCCT's optimal box is.)
  const double pad = Precision::Confusion();
  box.Update(lo[0] - pad, lo[1] - pad, lo[2] - pad, hi[0] + pad, hi[1] + pad, hi[2] + pad);
  return true;
}

// A B-spline face's own extent along each axis, from its Bezier patches: their poles hold them (weights positive), and
// their corners are points of the surface, the face's where they lie in it (OCCT's optimal box swarm-searched
// c2-impeller-loft's Loft 5 face for 150 ms). The best point of the face so far starts from its edges' (on the
// surface); a patch whose poles can't beat it by `eps` is done, others are halved, the likeliest first. False where
// that runs long (a face trimmed well inside its patches): OCCT's then.
static bool spline_face_box(const TopoDS_Face& f, Bnd_Box& box)
{
  occ::handle<Geom_Surface> s = BRep_Tool::Surface(f);
  if (const occ::handle<Geom_RectangularTrimmedSurface> t = occ::down_cast<Geom_RectangularTrimmedSurface>(s); !t.IsNull())
    s = t->BasisSurface();
  const occ::handle<Geom_BSplineSurface> bs = occ::down_cast<Geom_BSplineSurface>(s);
  if (bs.IsNull())
    return false;
  // (Poles (wx, wy, wz, w) row by row in u.)
  struct Patch
  {
    int                                nu = 0, nv = 0, depth = 0;
    std::vector<std::array<double, 4>> p;
    double                             u0 = 0, u1 = 0, v0 = 0, v1 = 0;
  };
  double u0 = 0, u1 = 0, v0 = 0, v1 = 0, a0 = 0, a1 = 0, b0 = 0, b1 = 0;
  BRepTools::UVBounds(f, u0, u1, v0, v1);
  bs->Bounds(a0, a1, b0, b1);
  const double pc = Precision::PConfusion();
  if (u0 < a0 - pc || u1 > a1 + pc || v0 < b0 - pc || v1 > b1 + pc)
    return false;
  u0 = std::max(u0, a0), u1 = std::min(u1, a1), v0 = std::max(v0, b0), v1 = std::min(v1, b1);
  if (u1 - u0 <= pc || v1 - v0 <= pc)
    return false;
  std::vector<Patch> start;
  try
  {
    GeomConvert_BSplineSurfaceToBezierSurface conv(bs, u0, u1, v0, v1, pc);
    if (conv.NbUPatches() * conv.NbVPatches() > 4000)
      return false;
    NCollection_Array1<double> uk(1, conv.NbUPatches() + 1), vk(1, conv.NbVPatches() + 1);
    conv.UKnots(uk);
    conv.VKnots(vk);
    for (int i = 1; i <= conv.NbUPatches(); ++i)
      for (int j = 1; j <= conv.NbVPatches(); ++j)
      {
        const occ::handle<Geom_BezierSurface> b = conv.Patch(i, j);
        Patch                                 q;
        q.nu = b->NbUPoles(), q.nv = b->NbVPoles();
        q.u0 = uk(i), q.u1 = uk(i + 1), q.v0 = vk(j), q.v1 = vk(j + 1);
        for (int k = 1; k <= q.nu; ++k)
          for (int l = 1; l <= q.nv; ++l)
          {
            const gp_Pnt P = b->Pole(k, l);
            const double w = b->Weight(k, l);
            if (!(w > 0))
              return false;
            q.p.push_back({P.X() * w, P.Y() * w, P.Z() * w, w});
          }
        start.push_back(std::move(q));
      }
  }
  catch (const Standard_Failure&)
  {
    return false;
  }
  // (The face's edges: points of the surface along their curves on it.)
  Bnd_Box on;
  for (TopExp_Explorer x(f, TopAbs_EDGE); x.More(); x.Next())
  {
    const TopoDS_Edge& e  = TopoDS::Edge(x.Current());
    double             c0 = 0, c1 = 0;
    const occ::handle<Geom2d_Curve> c = BRep_Tool::CurveOnSurface(e, f, c0, c1);
    if (c.IsNull())
      return false;
    for (int k = 0; k <= 16; ++k)
    {
      const gp_Pnt2d uv = c->Value(c0 + (c1 - c0) * k / 16);
      on.Add(s->Value(uv.X(), uv.Y()));
    }
  }
  if (on.IsVoid())
    return false;
  double edge[6], side[6];
  on.Get(edge[0], edge[1], edge[2], edge[3], edge[4], edge[5]);
  // (Halved at the middle of u or v, by de Casteljau on the homogeneous poles.)
  const auto halve = [](const Patch& a, Patch& l, Patch& r) {
    const bool in_u = a.depth % 2 == 0;
    l = a, r = a;
    l.depth = r.depth = a.depth + 1;
    const int                          n = in_u ? a.nu : a.nv, m = in_u ? a.nv : a.nu;
    std::vector<std::array<double, 4>> w(n);
    const auto at = [&](int i, int j) { return in_u ? i * a.nv + j : j * a.nv + i; };
    for (int j = 0; j < m; ++j)
    {
      for (int i = 0; i < n; ++i)
        w[i] = a.p[at(i, j)];
      for (int k = 0; k < n; ++k)
      {
        l.p[at(k, j)]         = w[0];
        r.p[at(n - 1 - k, j)] = w[n - 1 - k];
        for (int i = 0; i + 1 < n - k; ++i)
          for (int c = 0; c < 4; ++c)
            w[i][c] = 0.5 * (w[i][c] + w[i + 1][c]);
      }
    }
    if (in_u)
      l.u1 = r.u0 = 0.5 * (a.u0 + a.u1);
    else
      l.v1 = r.v0 = 0.5 * (a.v0 + a.v1);
  };
  const double                           eps = 1e-8;
  std::optional<BRepTopAdaptor_FClass2d> cls;
  int                                    halved = 0, classified = 0;
  for (int k = 0; k < 3; ++k)
    for (const double sg : {-1.0, 1.0})
    {
      double     best  = sg * edge[sg < 0 ? k : k + 3];
      const auto bound = [&](const Patch& q) {
        double b = -RealLast();
        for (const std::array<double, 4>& h : q.p)
          b = std::max(b, sg * h[k] / h[3]);
        return b;
      };
      const auto                              less = [](const std::pair<double, Patch>& a, const std::pair<double, Patch>& b) { return a.first < b.first; };
      std::vector<std::pair<double, Patch>> todo;
      for (const Patch& q : start)
        todo.emplace_back(bound(q), q);
      std::make_heap(todo.begin(), todo.end(), less);
      while (!todo.empty() && todo.front().first > best + eps)
      {
        std::pop_heap(todo.begin(), todo.end(), less);
        const Patch q = std::move(todo.back().second);
        todo.pop_back();
        const int corner[4] = {0, q.nv - 1, (q.nu - 1) * q.nv, q.nu * q.nv - 1};
        for (int c = 0; c < 4; ++c)
        {
          const std::array<double, 4>& h = q.p[corner[c]];
          if (sg * h[k] / h[3] <= best + eps)
            continue;
          if (++classified > 64)
            return false;
          if (!cls)
            cls.emplace(f, pc);
          if (cls->Perform(gp_Pnt2d(c < 2 ? q.u0 : q.u1, c % 2 == 0 ? q.v0 : q.v1)) != TopAbs_OUT)
            best = sg * h[k] / h[3];
        }
        if (bound(q) <= best + eps)
          continue;
        if (++halved > 400)
          return false;
        Patch l, r;
        halve(q, l, r);
        for (Patch* c : {&l, &r})
        {
          const double b = bound(*c);
          todo.emplace_back(b, std::move(*c));
          std::push_heap(todo.begin(), todo.end(), less);
        }
      }
      side[sg < 0 ? k : k + 3] = sg * best;
    }
  // (Padded as OCCT's optimal box is.)
  const double pad = Precision::Confusion();
  box.Update(side[0] - pad, side[1] - pad, side[2] - pad, side[3] + pad, side[4] + pad, side[5] + pad);
  return true;
}

// During one of noshape's own Booleans (rust_boolean): its arguments, and the sections of free-form faces it
// asked for (brep_occt_sections), by id: the curve and its two faces (in the order of its curves on them).
// Faces' own extents (BRepBndLib::AddOptimal, without tolerances), each made once for a Boolean's sections (a face in
// many pairs: hat8's union boxed its grip faces 1300 times, 18 % of it), on any thread.
struct ExactBoxes
{
  // (Each face's once: the threads sectioning pairs ahead asked for one face at once and each worked it out, a
  // B-spline face's optimal box a swarm search of 40-70 ms: tpd's fillet cut 481 ms of them, 115 once each.)
  struct Entry
  {
    std::once_flag once;
    Bnd_Box        box;
  };
  std::mutex                                                                          m;
  NCollection_DataMap<TopoDS_Shape, std::shared_ptr<Entry>, TopTools_ShapeMapHasher> boxes;
  // The Boolean's arguments as shapes (the boxes kept on the one a face is of too), or none.
  const std::vector<const OcShape*>* srcs = nullptr;
  Bnd_Box                            of(const TopoDS_Face& f)
  {
    std::shared_ptr<Entry> e;
    {
      const std::lock_guard<std::mutex> lock(m);
      if (const std::shared_ptr<Entry>* x = boxes.Seek(f))
        e = *x;
      else
        e = *boxes.Bound(f, std::make_shared<Entry>());
    }
    std::call_once(e->once, [&] {
      const OcShape* owner = nullptr;
      if (srcs != nullptr)
        for (const OcShape* x : *srcs)
          if (x != nullptr && x->map(TopAbs_FACE).Contains(f))
          {
            owner = x;
            break;
          }
      if (owner != nullptr)
      {
        const std::lock_guard<std::mutex> lock(owner->myExactLock);
        if (const Bnd_Box* k = owner->myExactBoxes.Seek(f))
        {
          e->box = *k;
          return;
        }
      }
      if (!torus_box(f, e->box) && !spline_face_box(f, e->box))
        BRepBndLib::AddOptimal(f, e->box, false, false);
      if (owner != nullptr)
      {
        const std::lock_guard<std::mutex> lock(owner->myExactLock);
        owner->myExactBoxes.Bind(f, e->box);
      }
    });
    return e->box;
  }
};

struct FreeSections
{
  const std::vector<const OcShape*>*                     srcs = nullptr;
  ExactBoxes                                             exact;
  std::vector<std::pair<std::array<TopoDS_Face, 2>, IntTools_Curve>> curves;
  // Sections moved from others (brep_occt_moved), by id (the same as `curves`'): built when an edge takes one.
  struct Moved
  {
    uint32_t from;
    gp_Trsf  move;
    // Whether the faces' order is the other way round from the section's moved from's (arguments ordered), and
    // which faces are that section's own (another argument's face both pairs share: its curves move too).
    bool swap;
    bool same[2];
  };
  std::vector<std::optional<Moved>> moved;
  // The section `id`, built if it is a moved one.
  const std::pair<std::array<TopoDS_Face, 2>, IntTools_Curve>& curve(uint32_t id);
  // OCCT's sections made ahead (brep_occt_ahead) or when asked for, by pair (the earlier argument's face first),
  // off_shared_edges applied.
  std::map<std::array<uint32_t, 4>, std::vector<IntTools_Curve>> ahead;
};

// Face f's degenerate edge at degenerate edge e's vertex: its curve on f and range.
occ::handle<Geom2d_Curve> degenerate_pcurve(const TopoDS_Edge& e, const TopoDS_Face& f, double& a, double& z)
{
  const TopoDS_Vertex ev = TopExp::FirstVertex(e);
  if (ev.IsNull())
    return occ::handle<Geom2d_Curve>();
  for (TopExp_Explorer x(f, TopAbs_EDGE); x.More(); x.Next())
  {
    const TopoDS_Edge   o = TopoDS::Edge(x.Current());
    const TopoDS_Vertex v = TopExp::FirstVertex(o);
    if (!BRep_Tool::Degenerated(o) || v.IsNull() || BRep_Tool::Pnt(v).Distance(BRep_Tool::Pnt(ev)) > BRep_Tool::Tolerance(v) + BRep_Tool::Tolerance(ev))
      continue;
    if (occ::handle<Geom2d_Curve> pc = BRep_Tool::CurveOnSurface(o, f, a, z); !pc.IsNull())
      return pc;
  }
  return occ::handle<Geom2d_Curve>();
}

// Edge `e`'s curve on face `f` (over its own 3D curve's parameters) from the face's own edge lying along it (an
// edge of another argument coincident with it, which the Boolean made one): that edge's, its parameters mapped
// onto `e`'s (they correspond affinely, checked along it); null if none does.
occ::handle<Geom2d_Curve> coincident_pcurve(const TopoDS_Edge& e, const TopoDS_Face& f, double tol)
{
  double                        ea = 0, eb = 0;
  const occ::handle<Geom_Curve> ec = BRep_Tool::Curve(e, ea, eb);
  if (ec.IsNull())
    return occ::handle<Geom2d_Curve>();
  for (TopExp_Explorer x(f, TopAbs_EDGE); x.More(); x.Next())
  {
    const TopoDS_Edge             o = TopoDS::Edge(x.Current());
    double                        oa = 0, ob = 0, ca = 0, cb = 0;
    const occ::handle<Geom_Curve> oc = BRep_Tool::Curve(o, oa, ob);
    if (oc.IsNull() || BRep_Tool::IsClosed(o, f))
      continue;
    const occ::handle<Geom2d_Curve> pc = BRep_Tool::CurveOnSurface(o, f, ca, cb);
    if (pc.IsNull())
      continue;
    // Where e's ends are on o's curve, then e's points between against o's there.
    double p[2];
    bool   ok = true;
    for (int k = 0; k < 2 && ok; ++k)
    {
      GeomAPI_ProjectPointOnCurve pr(ec->Value(k == 0 ? ea : eb), oc, oa, ob);
      ok = pr.NbPoints() > 0 && pr.LowerDistance() <= tol;
      if (ok)
        p[k] = pr.LowerDistanceParameter();
    }
    if (!ok || std::abs(p[1] - p[0]) < 1e-12)
      continue;
    const double al = (p[1] - p[0]) / (eb - ea);
    for (int k = 1; k < 8 && ok; ++k)
    {
      const double t = ea + (eb - ea) * k / 8;
      ok = ec->Value(t).Distance(oc->Value(p[0] + al * (t - ea))) <= tol;
    }
    if (!ok)
      continue;
    occ::handle<Geom2d_BSplineCurve> bs = Geom2dConvert::CurveToBSplineCurve(new Geom2d_TrimmedCurve(pc, std::min(p[0], p[1]), std::max(p[0], p[1])));
    if (bs.IsNull())
      continue;
    if (al < 0)
      bs->Reverse();
    NCollection_Array1<double> knots = bs->Knots();
    BSplCLib::Reparametrize(ea, eb, knots);
    bs->SetKnots(knots);
    return bs;
  }
  return occ::handle<Geom2d_Curve>();
}

// A circle about a surface of revolution's own axis lying on it (a round's edge on a boss's revolved face): its curve
// on face `f`, the line along u at the circle's v (OCCT's projection of it took 30 ms each); null otherwise.
static occ::handle<Geom2d_Curve> parallel_pcurve(const TopoDS_Edge& e, const TopoDS_Face& f, double tol)
{
  double                  a = 0, z = 0;
  TopLoc_Location         el, fl;
  occ::handle<Geom_Curve> c = BRep_Tool::Curve(e, el, a, z);
  while (const occ::handle<Geom_TrimmedCurve> tc = occ::down_cast<Geom_TrimmedCurve>(c))
    c = tc->BasisCurve();
  const occ::handle<Geom_Circle>  ci = occ::down_cast<Geom_Circle>(c);
  const occ::handle<Geom_Surface> s  = BRep_Tool::Surface(f, fl);
  occ::handle<Geom_Surface>       base = s;
  while (const occ::handle<Geom_RectangularTrimmedSurface> tr = occ::down_cast<Geom_RectangularTrimmedSurface>(base))
    base = tr->BasisSurface();
  const occ::handle<Geom_SurfaceOfRevolution> rev = occ::down_cast<Geom_SurfaceOfRevolution>(base);
  if (ci.IsNull() || rev.IsNull())
    return occ::handle<Geom2d_Curve>();
  // (The circle in the surface's own frame; its angle and u turn the same way round or opposite ways.)
  const gp_Circ k  = ci->Circ().Transformed((fl.Inverted() * el).Transformation());
  const gp_Ax1  ax = rev->Axis();
  if (!k.Axis().IsParallel(ax, 1e-9) || gp_Lin(ax).Distance(k.Location()) > tol)
    return occ::handle<Geom2d_Curve>();
  const double   sgn = k.Axis().Direction().Dot(ax.Direction()) > 0 ? 1.0 : -1.0;
  const gp_Pnt2d uv  = ShapeAnalysis_Surface(s).ValueOfUV(ElCLib::Value(a, k), tol);
  double         umin = 0, umax = 0, vmin = 0, vmax = 0;
  BRepTools::UVBounds(f, umin, umax, vmin, vmax);
  // (Its angles within the face's: a whole turn's from one side of the seam to the other.)
  const double eps = 1e-9 * (1 + std::abs(umin) + std::abs(umax));
  for (const double turn : {0.0, 2 * M_PI, -2 * M_PI})
  {
    const double u0 = uv.X() + turn, u1 = u0 + sgn * (z - a);
    if (std::min(u0, u1) < umin - eps || std::max(u0, u1) > umax + eps)
      continue;
    bool on = true;
    for (int j = 0; j <= 8 && on; ++j)
    {
      const double t = a + (z - a) * j / 8;
      on = s->Value(u0 + sgn * (t - a), uv.Y()).Distance(ElCLib::Value(t, k)) <= tol;
    }
    if (!on)
      return occ::handle<Geom2d_Curve>();
    return new Geom2d_Line(gp_Pnt2d(u0 - sgn * a, uv.Y()), gp_Dir2d(sgn, 0));
  }
  return occ::handle<Geom2d_Curve>();
}

// A line lying on a surface of revolution within `bound` (a rib's edge along a revolved cavity's wall it touches,
// c2-housing-draft's Rotieren 1): its curve on face `f`, straight between its points' (u, v) at 1 to 64 even steps of
// its own parameters, the fewest whose middles are as close as those points, and in `dev` how far it is from the
// surface (its tolerance, as OCCT's projection raises it); null otherwise. (OCCT's projection took 5 ms each.)
static occ::handle<Geom2d_Curve> revolution_line_pcurve(const TopoDS_Edge& e, const TopoDS_Face& f, double bound, double& dev)
{
  double                  a = 0, z = 0;
  TopLoc_Location         el, fl;
  occ::handle<Geom_Curve> c = BRep_Tool::Curve(e, el, a, z);
  while (const occ::handle<Geom_TrimmedCurve> tc = occ::down_cast<Geom_TrimmedCurve>(c))
    c = tc->BasisCurve();
  const occ::handle<Geom_Line>    li = occ::down_cast<Geom_Line>(c);
  const occ::handle<Geom_Surface> s  = BRep_Tool::Surface(f, fl);
  occ::handle<Geom_Surface>       base = s;
  while (const occ::handle<Geom_RectangularTrimmedSurface> tr = occ::down_cast<Geom_RectangularTrimmedSurface>(base))
    base = tr->BasisSurface();
  if (li.IsNull() || occ::down_cast<Geom_SurfaceOfRevolution>(base).IsNull() || z - a < 1e-12)
    return occ::handle<Geom2d_Curve>();
  const gp_Lin          l = li->Lin().Transformed((fl.Inverted() * el).Transformation());
  ShapeAnalysis_Surface sas(s);
  double                umin = 0, umax = 0, vmin = 0, vmax = 0;
  BRepTools::UVBounds(f, umin, umax, vmin, vmax);
  const double eps    = 1e-9 * (1 + std::abs(umin) + std::abs(umax));
  const double period = base->IsUPeriodic() ? base->UPeriod() : 0.0;
  const double tol_e  = BRep_Tool::Tolerance(e);
  // (Each point's u the turn nearest the one before, the first's nearest the face's middle.)
  std::vector<gp_Pnt2d> uv;
  const auto at = [&](double t) {
    gp_Pnt2d q = sas.ValueOfUV(ElCLib::Value(t, l), 0.01 * tol_e);
    if (period > 0)
    {
      const double prev = uv.empty() ? 0.5 * (umin + umax) : uv.back().X();
      q.SetX(q.X() + period * std::round((prev - q.X()) / period));
    }
    return q;
  };
  const auto off = [&](const gp_XY& q, double t) { return s->Value(q.X(), q.Y()).Distance(ElCLib::Value(t, l)); };
  for (int n = 1; n <= 64; n *= 2)
  {
    uv.clear();
    for (int j = 0; j <= n; ++j)
      uv.push_back(at(a + (z - a) * j / n));
    double knots_off = 0, mids_off = 0;
    bool   inside    = true;
    for (int j = 0; j <= n; ++j)
    {
      knots_off = std::max(knots_off, off(uv[j].XY(), a + (z - a) * j / n));
      inside    = inside && uv[j].X() >= umin - eps && uv[j].X() <= umax + eps;
    }
    for (int j = 0; j < n; ++j)
      mids_off = std::max(mids_off, off(0.5 * (uv[j].XY() + uv[j + 1].XY()), a + (z - a) * (j + 0.5) / n));
    if (!inside || knots_off > bound)
      return occ::handle<Geom2d_Curve>();
    if (mids_off > knots_off + 0.1 * tol_e)
      continue;
    dev = std::max(knots_off, mids_off);
    NCollection_Array1<gp_Pnt2d> poles(1, n + 1);
    NCollection_Array1<double>   knots(1, n + 1);
    NCollection_Array1<int>      mults(1, n + 1);
    for (int j = 0; j <= n; ++j)
    {
      poles(j + 1) = uv[j];
      knots(j + 1) = a + (z - a) * j / n;
      mults(j + 1) = j == 0 || j == n ? 2 : 1;
    }
    return new Geom2d_BSplineCurve(poles, knots, mults, 1);
  }
  return occ::handle<Geom2d_Curve>();
}

// How far edge `e`'s curve on face `f` lies from its own curve, at 16 even steps: OCCT's projection's curve on an
// extrusion came out 2.5 mm off a tool's edge lying on it within 1.2e-6 (c2-impeller-loft's Fillet 3 cut).
static double pcurve_off(const TopoDS_Edge& e, const TopoDS_Face& f)
{
  double                          a = 0, z = 0, c0 = 0, c1 = 0;
  const occ::handle<Geom_Curve>   c  = BRep_Tool::Curve(e, a, z);
  const occ::handle<Geom2d_Curve> pc = BRep_Tool::CurveOnSurface(e, f, c0, c1);
  TopLoc_Location                 fl;
  const occ::handle<Geom_Surface> s = BRep_Tool::Surface(f, fl);
  if (c.IsNull() || pc.IsNull() || s.IsNull())
    return 0;
  double worst = 0;
  for (int j = 0; j <= 16; ++j)
  {
    const double   t = a + (z - a) * j / 16;
    const gp_Pnt2d q = pc->Value(t);
    worst            = std::max(worst, s->Value(q.X(), q.Y()).Transformed(fl.Transformation()).Distance(c->Value(t)));
  }
  return worst;
}

// Edge `e`'s curve on face `f` where its own curve lies on the surface within 10 `tol`: straight between its points'
// (u, v) (each found from the one before) at 2 to 256 even steps of its parameters, the fewest whose middles are as
// close as those points (within 0.1 `tol`), and in `dev` how far it is from the curve; null otherwise.
static occ::handle<Geom2d_Curve> sampled_pcurve(const TopoDS_Edge& e, const TopoDS_Face& f, double tol, double& dev)
{
  double                          a = 0, z = 0;
  const occ::handle<Geom_Curve>   c = BRep_Tool::Curve(e, a, z);
  TopLoc_Location                 fl;
  const occ::handle<Geom_Surface> s = BRep_Tool::Surface(f, fl);
  if (c.IsNull() || s.IsNull() || z - a < 1e-12)
    return occ::handle<Geom2d_Curve>();
  const gp_Trsf         to_s = fl.Transformation().Inverted();
  const occ::handle<ShapeAnalysis_Surface> sas = new ShapeAnalysis_Surface(s);
  const auto            at3   = [&](double t) { return c->Value(t).Transformed(to_s); };
  const auto            off   = [&](const gp_XY& q, double t) { return s->Value(q.X(), q.Y()).Distance(at3(t)); };
  std::vector<gp_Pnt2d> uv;
  for (int n = 2; n <= 256; n *= 2)
  {
    uv.clear();
    uv.push_back(sas->ValueOfUV(at3(a), 0.01 * tol));
    for (int j = 1; j <= n; ++j)
      uv.push_back(next_uv(sas, s, uv.back(), at3(a + (z - a) * j / n)));
    double knots_off = 0, mids_off = 0;
    for (int j = 0; j <= n; ++j)
      knots_off = std::max(knots_off, off(uv[j].XY(), a + (z - a) * j / n));
    if (knots_off > 10 * tol)
      return occ::handle<Geom2d_Curve>();
    for (int j = 0; j < n; ++j)
      mids_off = std::max(mids_off, off(0.5 * (uv[j].XY() + uv[j + 1].XY()), a + (z - a) * (j + 0.5) / n));
    if (mids_off > knots_off + 0.1 * tol && n < 256)
      continue;
    if (mids_off > 10 * tol)
      return occ::handle<Geom2d_Curve>();
    dev = std::max(knots_off, mids_off);
    // (On a surface closed one way, moved by whole turns to the face where its middle lies beside it: the second half
    // of a ring's side runs from 3/4 of a turn to 5/4, the point found on it from 0 to 1.)
    double u0 = 0, u1 = 0, v0 = 0, v1 = 0;
    BRepTools::UVBounds(f, u0, u1, v0, v1);
    const auto turn = [](double at, double lo, double hi, double period) {
      const double eps = 1e-9 * (1 + std::abs(lo) + std::abs(hi));
      return at >= lo - eps && at <= hi + eps ? 0.0 : period * std::round((0.5 * (lo + hi) - at) / period);
    };
    const gp_XY by(s->IsUPeriodic() ? turn(uv[n / 2].X(), u0, u1, s->UPeriod()) : 0, s->IsVPeriodic() ? turn(uv[n / 2].Y(), v0, v1, s->VPeriod()) : 0);
    NCollection_Array1<gp_Pnt2d> poles(1, n + 1);
    NCollection_Array1<double>   knots(1, n + 1);
    NCollection_Array1<int>      mults(1, n + 1);
    for (int j = 0; j <= n; ++j)
    {
      poles(j + 1) = uv[j].XY() + by;
      knots(j + 1) = a + (z - a) * j / n;
      mults(j + 1) = j == 0 || j == n ? 2 : 1;
    }
    return new Geom2d_BSplineCurve(poles, knots, mults, 1);
  }
  return occ::handle<Geom2d_Curve>();
}

thread_local FreeSections* t_free = nullptr;
NOSHAPE_THREAD_SCOPE(t_free);
// The sections a RustSectionsShared keeps (by the arguments they were made of), or none.
thread_local RustSectionsShared* t_shared_sections = nullptr;

// A section's tolerance as the pave filler gives it: its own, at least the faces' (ToleranceFF), at least 5e-6
// unless both faces are planes, cylinders, cones, spheres or tori.
double section_tol(const IntTools_Curve& ic, const TopoDS_Face& fa, const TopoDS_Face& fb)
{
  auto analytic = [](const TopoDS_Face& f) {
    const GeomAbs_SurfaceType t = GeomAdaptor_Surface(BRep_Tool::Surface(f)).GetType();
    return t == GeomAbs_Plane || t == GeomAbs_Cylinder || t == GeomAbs_Cone || t == GeomAbs_Sphere || t == GeomAbs_Torus;
  };
  const double ff = std::max(BRep_Tool::Tolerance(fa), BRep_Tool::Tolerance(fb));
  return std::max(ic.Tolerance(), analytic(fa) && analytic(fb) ? ff : std::max(ff, 5e-6));
}

double turns(double x)
{
  return std::fmod(std::fmod(x, 2 * M_PI) + 2 * M_PI, 2 * M_PI);
}

const char* ellipse_edge(const BrepResult& r, const std::vector<const OcShape*>& srcs, size_t i, const gp_Pnt& p0,
                         const gp_Pnt& p1, bool closed, double tol, Sections& sections, EllEdge& out)
{
  const uint32_t*         ef = &r.ellipse_faces[4 * i];
  std::array<uint32_t, 4> key{ef[0], ef[1], ef[2], ef[3]};
  if (std::make_pair(key[2], key[3]) < std::make_pair(key[0], key[1]))
    key = {ef[2], ef[3], ef[0], ef[1]};
  const TopoDS_Face fa = TopoDS::Face(input(srcs, key[0], TopAbs_FACE, key[1]));
  const TopoDS_Face fb = TopoDS::Face(input(srcs, key[2], TopAbs_FACE, key[3]));
  auto              it = sections.find(key);
  if (it == sections.end())
  {
    // As the pave filler asks (approximated curves on both faces, its approximation tolerance).
    IntTools_FaceFace ff;
    ff.SetParameters(true, true, true, 1e-7);
    ff.Perform(fa, fb);
    if (!ff.IsDone())
      return "an ellipse OCCT doesn't make";
    std::vector<IntTools_Curve> lines;
    for (const IntTools_Curve& c : ff.Lines())
      lines.push_back(c);
    it = sections.emplace(key, std::move(lines)).first;
  }
  const double* cv = &r.body.curves[11 * i];
  const gp_Pnt  ctr(cv[1], cv[2], cv[3]);
  const gp_Dir  n(cv[4], cv[5], cv[6]);
  // OCCT's conic is ours within the model's tolerance (centre, and the axis over the conic's size; compilers round
  // OCCT's and ours differently by some ulps, MSVC's more than GCC's), the parameters within that tolerance along it.
  auto same = [&](const gp_Pnt& c, const gp_Dir& a, double size) {
    return c.Distance(ctr) <= tol && a.Dot(n) > 0 && a.XYZ().Subtracted(n.XYZ()).Modulus() * size <= tol;
  };
  if (cv[0] == 4)
  {
    // A hyperbola's branch (not closed): the piece of OCCT's that holds it.
    for (const IntTools_Curve& ic : it->second)
    {
      const occ::handle<Geom_Curve>     c  = ic.Curve();
      const occ::handle<Geom_Hyperbola> hy = occ::down_cast<Geom_Hyperbola>(basis_of(c));
      if (hy.IsNull())
        continue;
      const gp_Hypr g = hy->Hypr();
      if (!same(g.Location(), g.Axis().Direction(), g.MajorRadius()))
        continue;
      const double first = c->FirstParameter(), last = c->LastParameter();
      const double t0 = ElCLib::Parameter(g, p0), t1 = ElCLib::Parameter(g, p1);
      // (Its speed is at least its minor radius.)
      const double eps = std::max(1e-9, tol / g.MinorRadius());
      if (!(t1 > t0) || t0 < first - eps || t1 > last + eps)
        continue;
      out.curve     = hy;
      out.face[0]   = fa;
      out.face[1]   = fb;
      out.pcurve[0] = ic.FirstCurve2d();
      out.pcurve[1] = ic.SecondCurve2d();
      out.t0        = t0;
      out.t1        = t1;
      out.tol       = std::max({ic.Tolerance(), BRep_Tool::Tolerance(fa), BRep_Tool::Tolerance(fb)});
      return nullptr;
    }
    // OCCT's approximated (a B-spline from a cone's apex, fuzz seed 1860's mirror): its piece through both our ends,
    // as its Boolean's edge.
    for (const IntTools_Curve& ic : it->second)
    {
      const occ::handle<Geom_Curve> c = ic.Curve();
      if (occ::down_cast<Geom_BSplineCurve>(basis_of(c)).IsNull())
        continue;
      const double                first = c->FirstParameter(), last = c->LastParameter();
      GeomAPI_ProjectPointOnCurve a(p0, c, first, last), b(p1, c, first, last);
      if (a.NbPoints() == 0 || b.NbPoints() == 0 || a.LowerDistance() > tol || b.LowerDistance() > tol)
        continue;
      const double ta = a.LowerDistanceParameter(), tb = b.LowerDistanceParameter();
      if (std::abs(tb - ta) < 1e-9)
        continue;
      out.curve     = c;
      out.face[0]   = fa;
      out.face[1]   = fb;
      out.pcurve[0] = ic.FirstCurve2d();
      out.pcurve[1] = ic.SecondCurve2d();
      out.t0        = std::min(ta, tb);
      out.t1        = std::max(ta, tb);
      out.reversed  = tb < ta;
      out.tol       = std::max({ic.Tolerance(), BRep_Tool::Tolerance(fa), BRep_Tool::Tolerance(fb)});
      return nullptr;
    }
    return "a hyperbola unlike OCCT's sections";
  }
  if (cv[0] == 6)
  {
    // A parabola (not closed): the piece of OCCT's that holds it.
    for (const IntTools_Curve& ic : it->second)
    {
      const occ::handle<Geom_Curve>    c  = ic.Curve();
      const occ::handle<Geom_Parabola> pa = occ::down_cast<Geom_Parabola>(basis_of(c));
      if (pa.IsNull())
        continue;
      const gp_Parab g = pa->Parab();
      if (!same(g.Location(), g.Axis().Direction(), std::max(p0.Distance(ctr), p1.Distance(ctr))))
        continue;
      const double first = c->FirstParameter(), last = c->LastParameter();
      double       t0 = ElCLib::Parameter(g, p0), t1 = ElCLib::Parameter(g, p1);
      // (Its speed is at least 1.)
      const double eps = std::max(1e-9, tol);
      if (!(t1 > t0) || t0 < first - eps || t1 > last + eps)
        continue;
      t0            = std::max(t0, first);
      t1            = std::min(t1, last);
      out.curve     = pa;
      out.face[0]   = fa;
      out.face[1]   = fb;
      out.pcurve[0] = ic.FirstCurve2d();
      out.pcurve[1] = ic.SecondCurve2d();
      out.t0        = t0;
      out.t1        = t1;
      out.tol       = std::max({ic.Tolerance(), BRep_Tool::Tolerance(fa), BRep_Tool::Tolerance(fb)});
      return nullptr;
    }
    return "a parabola unlike OCCT's sections";
  }
  for (const IntTools_Curve& ic : it->second)
  {
    const occ::handle<Geom_Curve>   c  = ic.Curve();
    const occ::handle<Geom_Ellipse> el = occ::down_cast<Geom_Ellipse>(basis_of(c));
    if (el.IsNull())
      continue;
    const gp_Elips g = el->Elips();
    // (OCCT's round the other way (its axis against ours): the same curve, its part from our end to our start.)
    const bool back = g.Axis().Direction().Dot(n) < 0;
    if (!same(g.Location(), back ? g.Axis().Direction().Reversed() : g.Axis().Direction(), g.MajorRadius()))
      continue;
    const gp_Pnt& e0 = back ? p1 : p0;
    const gp_Pnt& e1 = back ? p0 : p1;
    const double first = c->FirstParameter(), last = c->LastParameter();
    // Parameters within the tolerance along it (its speed is at least its minor radius): a start just short of a
    // turn past OCCT's first is at its first (a closed one starting where OCCT's does), ends just outside OCCT's
    // range at its ends.
    const double eps = std::max(1e-9, tol / g.MinorRadius());
    double       t0  = first + turns(ElCLib::Parameter(g, e0) - first);
    if (t0 > 2 * M_PI + first - eps || (t0 > last + eps && t0 - 2 * M_PI >= first - eps))
      t0 -= 2 * M_PI;
    double d = turns(ElCLib::Parameter(g, e1) - t0);
    if (closed || d < 1e-12)
      d = 2 * M_PI;
    if (t0 < first - eps || t0 + d > last + eps)
      continue;
    if (t0 < first)
      t0 = first;
    if (t0 + d > last)
      d = last - t0;
    // An end just short of an axis' end (an edge tangent to the ellipse there, its crossing found to 1e-6 by the
    // Boolean where OCCT's is exact): declined.
    for (const double t : {t0, t0 + d})
    {
      const double off = std::abs(t - M_PI_2 * std::round(t / M_PI_2));
      if (off > 1e-9 && off < 1e-5)
        return "an ellipse ending nearly at an axis";
    }
    out.curve     = el;
    out.face[0]   = fa;
    out.face[1]   = fb;
    out.pcurve[0] = ic.FirstCurve2d();
    out.pcurve[1] = ic.SecondCurve2d();
    out.t0        = t0;
    out.t1        = t0 + d;
    out.reversed  = back;
    // The pave filler's section tolerance: the curve's and the faces' (PerformFF; MakeBlocks adds the tangential
    // one, which CorrectToleranceOfSE takes off again).
    out.tol = std::max({ic.Tolerance(), BRep_Tool::Tolerance(fa), BRep_Tool::Tolerance(fb)});
    return nullptr;
  }
  if (std::getenv("NOSHAPE_BOOL_DEBUG"))
  {
    std::fprintf(stderr, "ellipse: ours c (%g %g %g) n (%g %g %g)\n", ctr.X(), ctr.Y(), ctr.Z(), n.X(), n.Y(), n.Z());
    for (const IntTools_Curve& ic : it->second)
    {
      const occ::handle<Geom_Ellipse> el = occ::down_cast<Geom_Ellipse>(basis_of(ic.Curve()));
      if (el.IsNull())
        continue;
      const gp_Elips g = el->Elips();
      std::fprintf(stderr, "  occt c (%g %g %g) n (%g %g %g) x (%g %g %g) [%g, %g]\n", g.Location().X(), g.Location().Y(), g.Location().Z(), g.Axis().Direction().X(), g.Axis().Direction().Y(), g.Axis().Direction().Z(), g.XAxis().Direction().X(), g.XAxis().Direction().Y(), g.XAxis().Direction().Z(), ic.Curve()->FirstParameter(), ic.Curve()->LastParameter());
      const double t = ic.Curve()->FirstParameter();
      const gp_Pnt q = ic.Curve()->Value(t);
      const gp_Pnt2d u1 = ic.FirstCurve2d().IsNull() ? gp_Pnt2d() : ic.FirstCurve2d()->Value(t), u2 = ic.SecondCurve2d().IsNull() ? gp_Pnt2d() : ic.SecondCurve2d()->Value(t);
      std::fprintf(stderr, "    start (%g %g %g) uv1 (%g %g) uv2 (%g %g)\n", q.X(), q.Y(), q.Z(), u1.X(), u1.Y(), u2.X(), u2.Y());
    }
  }
  // OCCT's circle where ours is an ellipse: IntAna_QuadQuadGeo makes a plane's section of a cylinder a circle while
  // the tilt's sine is under the tolerance over the radius, live an ellipse (c2-genesis-trunk-hanger's snap-holes:
  // 6.3e-4 rad on 0.2 mm rounds). Ours then, its curves on the faces projected.
  const double minor = r.ellipse_minor[i];
  const gp_Dir xd(cv[7], cv[8], cv[9]);
  for (const IntTools_Curve& ic : it->second)
  {
    const occ::handle<Geom_Circle> ci = occ::down_cast<Geom_Circle>(basis_of(ic.Curve()));
    if (ci.IsNull() || ci->Circ().Location().Distance(ctr) > tol || std::abs(ci->Radius() - minor) > tol)
      continue;
    const occ::handle<Geom_Ellipse> el = new Geom_Ellipse(gp_Elips(gp_Ax2(ctr, n, xd), cv[10], minor));
    const double t0 = ElCLib::Parameter(el->Elips(), p0);
    double       d  = turns(ElCLib::Parameter(el->Elips(), p1) - t0);
    if (closed || d < 1e-12)
      d = 2 * M_PI;
    out.curve   = el;
    out.face[0] = fa;
    out.face[1] = fb;
    out.t0      = t0;
    out.t1      = t0 + d;
    out.own     = true;
    out.tol     = std::max({ic.Tolerance(), BRep_Tool::Tolerance(fa), BRep_Tool::Tolerance(fb)});
    return nullptr;
  }
  return "an ellipse unlike OCCT's sections";
}

// A piece `e` of the argument's edge (r.edge_origin[k]) on the input's face `src`: the input edge's curves on that
// face (one, or a seam's two), set on `e` (the same parameters).
// The curves on a cone of wire `w`'s new degenerate edges (its apex made anew, or a piece of it where the cone is
// split through its apex): along the apex from where the edge into its vertex ends to where the one out starts,
// the way the wire runs it (its parameter the surface's angle, as OCCT's: OCCT's are lines along u).
const char* apex_pcurves(const TopoDS_Wire& w, const occ::handle<Geom_Surface>& s, const TopLoc_Location& loc, BRep_Builder& bb)
{
  std::vector<TopoDS_Edge> es;
  for (TopoDS_Iterator it(w, false, false); it.More(); it.Next())
    es.push_back(TopoDS::Edge(it.Value()));
  auto end2d = [&](const TopoDS_Edge& e, bool at_start, gp_Pnt2d& p) {
    double                          f = 0, l = 0;
    const occ::handle<Geom2d_Curve> c = BRep_Tool::CurveOnSurface(e, s, loc, f, l);
    if (c.IsNull())
      return false;
    p = c->Value((e.Orientation() == TopAbs_REVERSED) != at_start ? f : l);
    return true;
  };
  for (size_t j = 0; j < es.size(); ++j)
  {
    const TopoDS_Edge& e = es[j];
    double             f = 0, l = 0;
    if (!BRep_Tool::Degenerated(e) || !BRep_Tool::CurveOnSurface(e, s, loc, f, l).IsNull())
      continue;
    // Its neighbours: the edge whose run ends at its vertex, the one whose run starts there (a reversed face's
    // wire lists its edges the other way round).
    const TopoDS_Vertex v = TopExp::FirstVertex(e);
    const TopoDS_Edge*  into = nullptr;
    const TopoDS_Edge*  from = nullptr;
    int                 n_into = 0, n_from = 0;
    for (const TopoDS_Edge& x : es)
    {
      if (BRep_Tool::Degenerated(x))
        continue;
      if (TopExp::LastVertex(x, true).IsSame(v))
        into = &x, ++n_into;
      if (TopExp::FirstVertex(x, true).IsSame(v))
        from = &x, ++n_from;
    }
    gp_Pnt2d a, z;
    if (n_into != 1 || n_from != 1 || !end2d(*into, false, a) || !end2d(*from, true, z))
      return "a degenerate edge without its neighbours' curves";
    if (std::abs(a.Y() - z.Y()) > 1e-9 || std::abs(a.X() - z.X()) < 1e-12)
      return "a degenerate edge between its neighbours' curves";
    // Its own way: from `a` to `z` run forwards, from `z` to `a` reversed.
    const bool     fwd = e.Orientation() != TopAbs_REVERSED;
    const gp_Pnt2d p0 = fwd ? a : z, p1 = fwd ? z : a;
    const double   sg = p1.X() > p0.X() ? 1.0 : -1.0;
    bb.UpdateEdge(e, new Geom2d_Line(gp_Pnt2d(0, p0.Y()), gp_Dir2d(sg, 0)), s, loc, BRep_Tool::Tolerance(e));
    bb.Range(e, s, loc, sg * p0.X(), sg * p1.X());
  }
  return nullptr;
}

const char* piece_pcurve(const BrepResult& r, const std::vector<const OcShape*>& srcs, size_t k, const TopoDS_Face& src, const TopoDS_Edge& e,
                         const occ::handle<Geom_Surface>& s, const TopLoc_Location& loc, BRep_Builder& bb)
{
  if (r.edge_origin[3 * k] != 1)
    return "a new edge without its curve on a face";
  const TopoDS_Edge se = TopoDS::Edge(input(srcs, r.edge_origin[3 * k + 1], TopAbs_EDGE, r.edge_origin[3 * k + 2]).Oriented(TopAbs_FORWARD));
  const TopoDS_Face sf = TopoDS::Face(src.Oriented(TopAbs_FORWARD));
  double            a = 0, z = 0;
  const occ::handle<Geom2d_Curve> pf = BRep_Tool::CurveOnSurface(se, sf, a, z);
  if (pf.IsNull())
  {
    // A piece of another argument's edge lying on the face: its curve there projected, as the pave filler's
    // (MakePCurves on the input face; the piece's tolerance to the projection's).
    BOPTools_AlgoTools2D::BuildPCurveForEdgeOnFace(e, sf);
    double b0 = 0, b1 = 0;
    if (BRep_Tool::CurveOnSurface(e, sf, b0, b1).IsNull())
      return "an input edge without its curve on a face";
    return nullptr;
  }
  if (BRep_Tool::IsClosed(se, sf))
    bb.UpdateEdge(e, pf, BRep_Tool::CurveOnSurface(TopoDS::Edge(se.Reversed()), sf, a, z), s, loc, BRep_Tool::Tolerance(e));
  else
    bb.UpdateEdge(e, pf, s, loc, BRep_Tool::Tolerance(e));
  // (A new degenerate edge has no curve of its own: its range is its curve's on the face.)
  if (BRep_Tool::Degenerated(e))
    bb.Range(e, s, loc, a, z);
  return nullptr;
}

// An ellipse's curve on its face `src` (one of the two it is the section of), set on `e` on surface `s`, as
// BOPTools_AlgoTools::MakePCurve: moved by turns to the face.
const char* ellipse_pcurve(const EllEdge& x, const TopoDS_Face& src, const TopoDS_Edge& e, const occ::handle<Geom_Surface>& s,
                           const TopLoc_Location& loc, BRep_Builder& bb)
{
  // (Made straight: the section's curves on the faces go by its parameters, not the line's.)
  if (x.straight || x.own)
  {
    BOPTools_AlgoTools2D::BuildPCurveForEdgeOnFace(e, TopoDS::Face(src.Oriented(TopAbs_FORWARD)));
    double a = 0, z = 0;
    return BRep_Tool::CurveOnSurface(e, s, loc, a, z).IsNull() ? "a short section's curve on a face" : nullptr;
  }
  for (int j = 0; j < 2; ++j)
    if (!x.curve.IsNull() && x.face[j].IsSame(src))
    {
      if (x.pcurve[j].IsNull())
        return "an ellipse without its curve on a face";
      occ::handle<Geom2d_Curve> adjusted;
      BOPTools_AlgoTools2D::AdjustPCurveOnFace(TopoDS::Face(x.face[j].Oriented(TopAbs_FORWARD)), x.t0, x.t1, x.pcurve[j], adjusted);
      bb.UpdateEdge(e, adjusted, s, loc, BRep_Tool::Tolerance(e));
      return nullptr;
    }
  // (On a third face (a piece a few tolerances long merged with that face's: three knurl faces' curves into one
  // vertex; or lying on it, shfall 11018c66): its curve there projected, as for a new edge, where the projection
  // keeps within the edge's tolerance of it.)
  if (!x.curve.IsNull())
  {
    try
    {
      const double tol = BRep_Tool::Tolerance(e);
      BOPTools_AlgoTools2D::BuildPCurveForEdgeOnFace(e, TopoDS::Face(src.Oriented(TopAbs_FORWARD)));
      double a = 0, z = 0, c0 = 0, c1 = 0;
      const occ::handle<Geom2d_Curve> pc = BRep_Tool::CurveOnSurface(e, s, loc, a, z);
      const occ::handle<Geom_Curve>   c3 = BRep_Tool::Curve(e, c0, c1);
      bool                            ok = !pc.IsNull() && !c3.IsNull();
      for (int i = 0; ok && i <= 16; ++i)
      {
        const double   t = a + (z - a) * i / 16.0;
        const gp_Pnt2d q = pc->Value(t);
        ok = s->Value(q.X(), q.Y()).Transformed(loc.Transformation()).Distance(c3->Value(t)) <= tol + 1e-7;
      }
      if (ok)
        return nullptr;
    }
    catch (const Standard_Failure&)
    {
    }
  }
  return "an ellipse on another face";
}

// An argument's containers as OCCT's BOP collects them (BOPAlgo_BOP's CollectContainers): itself if a wire, shell
// or compsolid, else those inside its compounds.
void collect_containers(const TopoDS_Shape& s, uint32_t arg, std::vector<std::pair<uint32_t, TopoDS_Shape>>& out)
{
  const TopAbs_ShapeEnum t = s.ShapeType();
  if (t == TopAbs_WIRE || t == TopAbs_SHELL || t == TopAbs_COMPSOLID)
  {
    out.emplace_back(arg, s);
    return;
  }
  if (t != TopAbs_COMPOUND)
    return;
  for (TopoDS_Iterator it(s); it.More(); it.Next())
    collect_containers(it.Value(), arg, out);
}

// A sheet result's faces as OCCT's BOP gives them (BOPAlgo_BOP::BuildShape): each input shell's pieces in connected
// groups, a shell each (faces turned by OCCT's own rule, the shell as its input's), a shell holding no more than
// another dropped; then the faces in none, bare.
void sheet_shells(const BrepResult& r, const std::vector<const OcShape*>& srcs, const std::vector<TopoDS_Face>& fs, BRep_Builder& bb, TopoDS_Compound& out)
{
  std::vector<std::pair<uint32_t, TopoDS_Shape>> shells;
  for (uint32_t a = 0; a < srcs.size(); ++a)
    collect_containers(srcs[a]->shape, a, shells);
  // Each input face's pieces in the result (Kept or Modified), by result index.
  std::map<std::pair<uint32_t, uint32_t>, std::vector<uint32_t>> pieces;
  for (uint32_t i = 0; i < fs.size(); ++i)
    pieces[{r.face_origin[3 * i + 1], r.face_origin[3 * i + 2]}].push_back(i);
  for (size_t k = 0; k + 5 < r.history.size(); k += 6)
    if (r.history[k] == 1 && r.history[k + 3] == 0 && r.history[k + 4] == 1)
      pieces[{r.history[k + 1], r.history[k + 2]}].push_back(r.history[k + 5]);
  for (auto& [_, v] : pieces)
  {
    std::sort(v.begin(), v.end());
    v.erase(std::unique(v.begin(), v.end()), v.end());
  }
  std::vector<TopoDS_Shape> made;
  for (const auto& [a, sc] : shells)
  {
    TopoDS_Compound rc;
    bb.MakeCompound(rc);
    std::vector<char> added(fs.size(), 0);
    for (TopoDS_Iterator it(sc); it.More(); it.Next())
    {
      const int fi = srcs[a]->map(TopAbs_FACE).FindIndex(it.Value());
      const auto p = fi > 0 ? pieces.find({a, static_cast<uint32_t>(fi - 1)}) : pieces.end();
      if (p == pieces.end())
        continue;
      for (const uint32_t i : p->second)
        if (!added[i])
        {
          added[i] = 1;
          bb.Add(rc, fs[i]);
        }
    }
    NCollection_List<TopoDS_Shape> blocks;
    BOPTools_AlgoTools::MakeConnexityBlocks(rc, TopAbs_EDGE, TopAbs_FACE, blocks);
    for (const TopoDS_Shape& block : blocks)
    {
      TopoDS_Shape sh;
      BOPTools_AlgoTools::MakeContainer(TopAbs_SHELL, sh);
      for (TopoDS_Iterator it(block); it.More(); it.Next())
        bb.Add(sh, it.Value());
      BOPTools_AlgoTools::OrientFacesOnShell(sh);
      sh.Orientation(sc.Orientation());
      made.push_back(sh);
    }
  }
  // (OCCT's RemoveDuplicates: a shell whose faces are all in another goes.)
  std::vector<ShapeIMap> faces_of(made.size());
  for (size_t i = 0; i < made.size(); ++i)
    TopExp::MapShapes(made[i], TopAbs_FACE, faces_of[i]);
  std::vector<char> gone(made.size(), 0);
  auto within = [&](size_t x, size_t y) {
    for (int k = 1; k <= faces_of[x].Extent(); ++k)
      if (!faces_of[y].Contains(faces_of[x](k)))
        return false;
    return true;
  };
  for (size_t i = 0; i < made.size(); ++i)
    for (size_t j = i + 1; j < made.size() && !gone[i]; ++j)
    {
      if (gone[j])
        continue;
      if (within(j, i))
        gone[j] = 1;
      else if (within(i, j))
        gone[i] = 1;
    }
  ShapeIMap kept;
  for (size_t i = 0; i < made.size(); ++i)
    if (!gone[i])
    {
      bb.Add(out, made[i]);
      TopExp::MapShapes(made[i], TopAbs_FACE, kept);
    }
  for (const TopoDS_Face& f : fs)
    if (!kept.Contains(f))
      bb.Add(out, f);
}

// The result's shapes and history: `out`, `hist`; or why not.
const char* build(const BrepResult& r, const std::vector<const OcShape*>& srcs, double tol, TopoDS_Shape& result, occ::handle<BRepTools_History>& hist)
{
  const BrepBody& b = r.body;
  BRep_Builder    bb;
  const size_t    nv = b.vertices.size() / 3, ne = b.edges.size() / 2, nf = b.reversed.size();
  std::vector<TopoDS_Vertex> vs(nv);
  for (size_t i = 0; i < nv; ++i)
  {
    if (r.vertex_origin[3 * i] == 0)
      vs[i] = TopoDS::Vertex(input(srcs, r.vertex_origin[3 * i + 1], TopAbs_VERTEX, r.vertex_origin[3 * i + 2]).Oriented(TopAbs_FORWARD));
    else
      bb.MakeVertex(vs[i], point_of(b, static_cast<uint32_t>(i)), i < b.vertex_tol.size() ? std::max(tol, b.vertex_tol[i]) : tol);
  }
  // Edges: the input's own, a piece on its curve, or new on a line, circle or ellipse.
  std::vector<TopoDS_Edge> es(ne);
  // (Edges made on OCCT's curve round the other way: from our end to our start, every use the other way.)
  std::vector<char> flipped(ne, 0);
  std::vector<EllEdge>     ells(ne);
  Sections                 sections;
  // (New straight edges in a row, each going on where the one before it ends (a section's pieces between the faces
  // that cross it): one line for the row, through its ends, each the right way along it, as OCCT's pieces of its
  // section share its curve; each made through its own ends turned up to 1e-5 rad from the next (its vertices 2e-7
  // off the line) and the unify left the row in pieces.)
  std::vector<occ::handle<Geom_Line>> row_line(ne);
  {
    auto straight = [&](size_t i) { return r.edge_origin[3 * i] > 1 && b.curves[11 * i] == 0 && b.edges[2 * i] != b.edges[2 * i + 1]; };
    auto pnt      = [&](uint32_t v) { return point_of(b, v); };
    std::vector<std::vector<uint32_t>> at(nv);
    for (size_t i = 0; i < ne; ++i)
      if (straight(i))
        for (int k = 0; k < 2; ++k)
          at[b.edges[2 * i + k]].push_back(static_cast<uint32_t>(i));
    std::vector<uint32_t> up(ne);
    for (size_t i = 0; i < ne; ++i)
      up[i] = static_cast<uint32_t>(i);
    auto find = [&](uint32_t i) {
      while (up[i] != i)
        i = up[i] = up[up[i]];
      return i;
    };
    for (size_t v = 0; v < nv; ++v)
    {
      if (at[v].size() != 2)
        continue;
      const uint32_t i = at[v][0], j = at[v][1];
      const gp_Pnt   o = pnt(static_cast<uint32_t>(v));
      const gp_Pnt   a = pnt(b.edges[2 * i] == v ? b.edges[2 * i + 1] : b.edges[2 * i]);
      const gp_Pnt   z = pnt(b.edges[2 * j] == v ? b.edges[2 * j + 1] : b.edges[2 * j]);
      const gp_Vec   da(o, a), dz(o, z);
      if (da.Magnitude() < 1e-12 || dz.Magnitude() < 1e-12 || da.Dot(dz) >= 0 || da.Crossed(dz).Magnitude() > 1e-5 * da.Magnitude() * dz.Magnitude())
        continue;
      up[find(i)] = find(j);
    }
    std::map<uint32_t, std::vector<uint32_t>> rows;
    for (size_t i = 0; i < ne; ++i)
      if (straight(i))
        rows[find(static_cast<uint32_t>(i))].push_back(static_cast<uint32_t>(i));
    for (const auto& [root, row] : rows)
    {
      if (row.size() < 2)
        continue;
      // Its ends: the two vertices farthest apart along the first piece's way.
      const gp_Pnt a0 = pnt(b.edges[2 * row[0]]);
      const gp_Dir d0(gp_Vec(a0, pnt(b.edges[2 * row[0] + 1])));
      gp_Pnt lo = a0, hi = a0;
      double tl = 0, th = 0;
      for (const uint32_t e : row)
        for (int k = 0; k < 2; ++k)
        {
          const gp_Pnt q = pnt(b.edges[2 * e + k]);
          const double t = gp_Vec(a0, q).Dot(gp_Vec(d0));
          if (t < tl)
            tl = t, lo = q;
          if (t > th)
            th = t, hi = q;
        }
      if (lo.Distance(hi) < 1e-9)
        continue;
      const gp_Lin line(lo, gp_Dir(gp_Vec(lo, hi)));
      bool         on = true;
      for (const uint32_t e : row)
        for (int k = 0; k < 2; ++k)
        {
          const uint32_t v = b.edges[2 * e + k];
          on = on && line.Distance(pnt(v)) <= BRep_Tool::Tolerance(vs[v]);
        }
      if (!on)
        continue;
      const occ::handle<Geom_Line> fwd = new Geom_Line(line), back = new Geom_Line(gp_Lin(lo, line.Direction().Reversed()));
      for (const uint32_t e : row)
        row_line[e] = gp_Vec(pnt(b.edges[2 * e]), pnt(b.edges[2 * e + 1])).Dot(gp_Vec(line.Direction())) > 0 ? fwd : back;
    }
  }
  // (Each loop checks the cancel every 256: the 45 / 45 knurl's result took over a second to build after it.)
  for (size_t i = 0; i < ne; ++i)
  {
    if ((i & 0xFF) == 0xFF)
      fail_if_cancelled();
    const uint32_t kind = r.edge_origin[3 * i];
    if (kind == 0)
    {
      es[i] = TopoDS::Edge(input(srcs, r.edge_origin[3 * i + 1], TopAbs_EDGE, r.edge_origin[3 * i + 2]).Oriented(TopAbs_FORWARD));
      continue;
    }
    const uint32_t          v0 = b.edges[2 * i], v1 = b.edges[2 * i + 1];
    const gp_Pnt            p0 = point_of(b, v0), p1 = point_of(b, v1);
    const double*           cv = &b.curves[11 * i];
    occ::handle<Geom_Curve> c;
    TopLoc_Location         loc;
    double                  f = 0, l = 0, tol_e = tol;
    // A piece's ends at its edge's own: its parameters there (as OCCT keeps them).
    std::optional<double> at0, at1;
    if (kind == 1)
    {
      const TopoDS_Edge src = TopoDS::Edge(input(srcs, r.edge_origin[3 * i + 1], TopAbs_EDGE, r.edge_origin[3 * i + 2]).Oriented(TopAbs_FORWARD));
      if (BRep_Tool::Degenerated(src))
      {
        // A cone's apex OCCT makes anew (another argument through it): a new degenerate edge at the new vertex,
        // its curve on the cone the input's (piece_pcurve).
        if (v0 != v1)
          return "a degenerate edge between two vertices";
        TopoDS_Edge e;
        bb.MakeEdge(e);
        bb.Degenerated(e, true);
        bb.Add(e, vs[v0].Oriented(TopAbs_FORWARD));
        bb.Add(e, vs[v1].Oriented(TopAbs_REVERSED));
        es[i] = e;
        continue;
      }
      c = BRep_Tool::Curve(src, loc, f, l);
      tol_e                 = BRep_Tool::Tolerance(src);
      TopoDS_Vertex a, z;
      TopExp::Vertices(src, a, z);
      const bool closed = a.IsSame(z);
      // (Within its tolerance: a vertex merged with another argument's keeps the edge's parameter, as OCCT's
      // pave does; an ellipse's piece got 2π - 3e-9 by projection.)
      const double merged = std::max(1e-12, std::min(BRep_Tool::Tolerance(a.IsNull() ? z : a), 1e-6));
      if (!a.IsNull() && BRep_Tool::Pnt(a).Distance(p0) < merged)
        at0 = f;
      if (!z.IsNull() && BRep_Tool::Pnt(z).Distance(p1) < merged && !(closed && v0 != v1))
        at1 = l;
    }
    else if (cv[0] == 0)
      c = row_line[i].IsNull() ? occ::handle<Geom_Curve>(new Geom_Line(p0, gp_Dir(gp_Vec(p0, p1)))) : occ::handle<Geom_Curve>(row_line[i]);
    else if (cv[0] == 5)
    {
      // A piece of OCCT's section of a free-form face (as an ellipse's: its curve, its curves on the faces).
      const uint32_t id = r.edge_section[i];
      if (t_free == nullptr || id >= t_free->curves.size())
        return "a section not OCCT's";
      const auto& [faces, ic] = t_free->curve(id);
      EllEdge& x  = ells[i];
      x.curve     = ic.Curve();
      x.face[0]   = faces[0];
      x.face[1]   = faces[1];
      x.pcurve[0] = ic.FirstCurve2d();
      x.pcurve[1] = ic.SecondCurve2d();
      x.t0        = cv[2];
      x.t1        = cv[3];
      x.tol       = section_tol(ic, faces[0], faces[1]);
      c           = x.curve;
      tol_e       = x.tol;
      // At its own ends OCCT's paves are its bounds exactly (PutBoundPaveOnCurve; the Boolean's ends there were
      // found to ~1e-8).
      const double cf = c->FirstParameter(), cl = c->LastParameter();
      for (double* t : {&x.t0, &x.t1})
      {
        const double bound = *t - cf < cl - *t ? cf : cl;
        if (c->Value(*t).Distance(c->Value(bound)) <= tol_e)
          *t = bound;
      }
      const double need = tol_e + 1e-12;
      for (const uint32_t v : {v0, v1})
        if (BRep_Tool::Tolerance(vs[v]) < need)
        {
          if (r.vertex_origin[3 * v] == 0)
            return "an argument's vertex on a section";
          bb.UpdateVertex(vs[v], need);
        }
    }
    else if (cv[0] == 3 || cv[0] == 4 || cv[0] == 6)
    {
      // OCCT's own section of the two faces: its ellipse and the part of it this piece is in (OCCT's curves on
      // the faces are made over the part), the curves on the faces.
      const char* why = ellipse_edge(r, srcs, i, p0, p1, v0 == v1, tol, sections, ells[i]);
      if (why != nullptr)
        return why;
      c     = ells[i].curve;
      tol_e = ells[i].tol;
      // Its vertices' tolerances to the section's (BOPTools_AlgoTools::MakeEdge; CorrectToleranceOfSE may take
      // 1e-12 off again; an argument's vertex OCCT would replace by a new one).
      const double need = tol_e + 1e-12;
      for (const uint32_t v : {v0, v1})
        if (BRep_Tool::Tolerance(vs[v]) < need)
        {
          if (r.vertex_origin[3 * v] == 0)
            return "an argument's vertex on an ellipse";
          bb.UpdateVertex(vs[v], need);
        }
    }
    else
    {
      const gp_Pnt ctr(cv[1], cv[2], cv[3]);
      const gp_Dir n(cv[4], cv[5], cv[6]);
      // In the frame of the surface it is a section of (its parameter the cylinder's or cone's angle), as
      // OCCT's section circles: every piece of a circle on one frame. (Each from 0 at its start made
      // unify_same_domain merge a cylinder's arcs into a face more than a turn round: qa's RUST-MIRROR-NOTCH,
      // RUST-HALF-POCKET-3.) Else its parameter 0 at the start.
      gp_Vec x(ctr, p0);
      x -= gp_Vec(n) * x.Dot(gp_Vec(n));
      const gp_Vec own(cv[7], cv[8], cv[9]);
      if (own.Magnitude() > 0.5 && std::abs(own.Dot(gp_Vec(n))) < 1e-9)
        x = own;
      c = new Geom_Circle(gp_Ax2(ctr, n, gp_Dir(x)), cv[10]);
      f = 0;
    }
    const occ::handle<Geom_Curve> bc = basis_of(c);
    double                        t0 = 0, t1 = 0;
    if (cv[0] == 5 && !occ::down_cast<Geom_Conic>(bc).IsNull())
    {
      // A piece of OCCT's conic section (the Boolean went by a cubic through it): at its vertices, within the
      // turn from its start.
      const occ::handle<Geom_Conic> cn = occ::down_cast<Geom_Conic>(bc);
      auto par = [&](const gp_Pnt& p) {
        if (const occ::handle<Geom_Circle> ci = occ::down_cast<Geom_Circle>(cn))
          return ElCLib::Parameter(ci->Circ(), p);
        if (const occ::handle<Geom_Ellipse> el = occ::down_cast<Geom_Ellipse>(cn))
          return ElCLib::Parameter(el->Elips(), p);
        if (const occ::handle<Geom_Hyperbola> hy = occ::down_cast<Geom_Hyperbola>(cn))
          return ElCLib::Parameter(hy->Hypr(), p);
        if (const occ::handle<Geom_Parabola> pa = occ::down_cast<Geom_Parabola>(cn))
          return ElCLib::Parameter(pa->Parab(), p);
        return cv[2];
      };
      // (A hyperbola's or parabola's parameter goes on, not round.)
      const bool open = !occ::down_cast<Geom_Hyperbola>(cn).IsNull() || !occ::down_cast<Geom_Parabola>(cn).IsNull();
      t0       = open ? par(p0) : cv[2] + std::remainder(par(p0) - cv[2], 2 * M_PI);
      t1       = open ? par(p1) : cv[3] + std::remainder(par(p1) - cv[3], 2 * M_PI);
      if (v0 == v1 && !open)
        t1 = t0 + 2 * M_PI;
      ells[i].t0 = t0;
      ells[i].t1 = t1;
    }
    else if (cv[0] == 5)
    {
      // (The Boolean's own parameters: a B-spline's, or OCCT's section's.)
      t0 = ells[i].curve.IsNull() ? cv[2] : ells[i].t0;
      t1 = ells[i].curve.IsNull() ? cv[3] : ells[i].t1;
    }
    else if (const occ::handle<Geom_Ellipse> el = occ::down_cast<Geom_Ellipse>(bc); !el.IsNull() && kind == 1)
    {
      // A piece of an argument's ellipse: as a circle's, from its start through the turn to its end.
      const gp_Elips g = el->Elips().Transformed(loc.Transformation());
      t0               = at0 ? *at0 : f + std::fmod(std::fmod(ElCLib::Parameter(g, p0) - f, 2 * M_PI) + 2 * M_PI, 2 * M_PI);
      double d         = std::fmod(std::fmod(ElCLib::Parameter(g, p1) - t0, 2 * M_PI) + 2 * M_PI, 2 * M_PI);
      if (v0 == v1 || d < 1e-12)
        d = 2 * M_PI;
      t1 = t0 + d;
      // An end just short of an axis' end (an edge tangent to the ellipse there, its crossing found to 1e-6 by
      // the Boolean where OCCT's is exact): declined.
      for (const double t : {at0 ? -1.0 : t0, at1 ? -1.0 : t1})
      {
        const double off = std::abs(t - M_PI_2 * std::round(t / M_PI_2));
        if (t >= 0 && off > 1e-9 && off < 1e-5)
          return "a piece of an ellipse ending nearly at an axis";
      }
    }
    else if (!occ::down_cast<Geom_Ellipse>(bc).IsNull() || !occ::down_cast<Geom_Hyperbola>(bc).IsNull() || !occ::down_cast<Geom_Parabola>(bc).IsNull() ||
             (cv[0] == 4 && c == ells[i].curve && !occ::down_cast<Geom_BSplineCurve>(bc).IsNull()))
    {
      if (kind != 2)
        return "a piece of an ellipse";
      t0 = ells[i].t0;
      t1 = ells[i].t1;
    }
    else if (const occ::handle<Geom_Circle> circ = occ::down_cast<Geom_Circle>(bc); !circ.IsNull())
    {
      const gp_Circ g = circ->Circ().Transformed(loc.Transformation());
      // (At its edge's start: from there (its angle a rounding below the start went a turn on).)
      t0              = at0 ? *at0 : f + std::fmod(std::fmod(ElCLib::Parameter(g, p0) - f, 2 * M_PI) + 2 * M_PI, 2 * M_PI);
      double d        = std::fmod(std::fmod(ElCLib::Parameter(g, p1) - t0, 2 * M_PI) + 2 * M_PI, 2 * M_PI);
      if (v0 == v1 || d < 1e-12)
        d = 2 * M_PI;
      t1 = t0 + d;
    }
    else if (const occ::handle<Geom_Line> ln = occ::down_cast<Geom_Line>(bc); !ln.IsNull())
    {
      const gp_Lin g = ln->Lin().Transformed(loc.Transformation());
      t0             = ElCLib::Parameter(g, p0);
      t1             = ElCLib::Parameter(g, p1);
    }
    else
    {
      if (std::getenv("NOSHAPE_BOOL_DEBUG"))
        std::fprintf(stderr, "build: edge %zu kind %u curve kind %g on a %s\n", i, kind, cv[0], bc.IsNull() ? "null" : bc->DynamicType()->Name());
      return "an edge on a curve of another kind";
    }
    if (at0)
      t0 = *at0;
    if (at1)
      t1 = *at1;
    // (A piece a few tolerances long whose ends' parameters on its curve came out the wrong way (a knurl section's
    // 0.3 um piece by three faces' vertices): straight between its vertices, as the Boolean put it in the faces.)
    if (!(t0 < t1) && p0.Distance(p1) > 1e-12 && p0.Distance(p1) <= 100 * tol)
    {
      c                = new Geom_Line(p0, gp_Dir(gp_Vec(p0, p1)));
      loc              = TopLoc_Location();
      t0               = 0;
      t1               = p0.Distance(p1);
      ells[i].straight = true;
    }
    if (!(t0 < t1))
      return "an edge against its curve";
    TopoDS_Edge e;
    bb.MakeEdge(e, c, loc, tol_e);
    flipped[i] = !ells[i].curve.IsNull() && ells[i].reversed && c == ells[i].curve;
    bb.Add(e, vs[flipped[i] ? v1 : v0].Oriented(TopAbs_FORWARD));
    bb.Add(e, vs[flipped[i] ? v0 : v1].Oriented(TopAbs_REVERSED));
    bb.Range(e, t0, t1);
    es[i] = e;
  }
  std::vector<TopoDS_Face> fs(nf);
  for (size_t i = 0; i < nf; ++i)
  {
    if ((i & 0xFF) == 0xFF)
      fail_if_cancelled();
    const uint32_t kind = r.face_origin[3 * i];
    const TopoDS_Face& src = TopoDS::Face(input(srcs, r.face_origin[3 * i + 1], TopAbs_FACE, r.face_origin[3 * i + 2]));
    TopLoc_Location                 loc;
    const occ::handle<Geom_Surface> s0  = BRep_Tool::Surface(src, loc);
    // On its input face's surface: the input's edges have their curves there already. (Never change an input
    // shape: other threads may be reading it.)
    const occ::handle<Geom_Surface>& s = s0;
    // (A B-spline that is a plane, read as one (to_body): new edges' curves on it projected, as OCCT keeps its
    // surface.)
    const bool as_flat = as_plane(s0, src) != s0;
    const occ::handle<Geom_CylindricalSurface> cs = occ::down_cast<Geom_CylindricalSurface>(s);
    const occ::handle<Geom_ConicalSurface>     cn = occ::down_cast<Geom_ConicalSurface>(s);
    const bool                                 round = !cs.IsNull() || !cn.IsNull();
    const gp_Ax3 frame = !cs.IsNull() ? cs->Position().Transformed(loc.Transformation()) : !cn.IsNull() ? cn->Position().Transformed(loc.Transformation()) : gp_Ax3();
    // The face's way round against its surface's normal (to_body: a left-handed cylinder's or cone's is
    // inward), by its surface's own kind under a trim as to_body reads it (a sheet metal flange's bend on a
    // trimmed left-handed cylinder came out the other way round: RUST-SM-CUT-VOLUME).
    occ::handle<Geom_Surface> base = s;
    while (const occ::handle<Geom_RectangularTrimmedSurface> tr = occ::down_cast<Geom_RectangularTrimmedSurface>(base))
      base = tr->BasisSurface();
    const occ::handle<Geom_CylindricalSurface> bcs = occ::down_cast<Geom_CylindricalSurface>(base);
    const occ::handle<Geom_ConicalSurface>     bcn = occ::down_cast<Geom_ConicalSurface>(base);
    const bool left = !bcs.IsNull() ? !bcs->Position().Transformed(loc.Transformation()).Direct() : !bcn.IsNull() && !bcn->Position().Transformed(loc.Transformation()).Direct();
    const bool rev  = b.reversed[i] != left;
    const bool inner_loop = i < r.face_inner.size() && r.face_inner[i] != 0;
    if (kind == 0)
    {
      if (inner_loop)
        return "an edge inside an unchanged face";
      // A cut's tool face is the result's the other way round.
      fs[i] = (src.Orientation() == TopAbs_REVERSED) == rev ? src : TopoDS::Face(src.Reversed());
      continue;
    }
    TopoDS_Face                     f;
    bb.MakeFace(f, s, loc, BRep_Tool::Tolerance(src));
    const bool free_form = occ::down_cast<Geom_Plane>(s).IsNull() && occ::down_cast<Geom_CylindricalSurface>(s).IsNull() && occ::down_cast<Geom_ConicalSurface>(s).IsNull();
    if (free_form)
    {
      // Its edges' curves on it: OCCT's for its sections, its input edges' own for their pieces (the same
      // parameters).
      std::vector<int> uses(ne, 0);
      for (uint32_t k = b.loop_uses[b.face_loops[i]]; k < b.loop_uses[b.face_loops[i + 1]]; ++k)
        ++uses[b.uses[k] / 2];
      for (size_t k = 0; k < ne; ++k)
      {
        if (uses[k] == 0 || r.edge_origin[3 * k] == 0)
          continue;
        if (b.curves[11 * k] == 5 && r.edge_section[k] != UINT32_MAX)
        {
          if (const char* why = ellipse_pcurve(ells[k], src, es[k], s, loc, bb))
            return why;
          continue;
        }
        if (r.edge_origin[3 * k] != 1)
        {
          // (On an elementary surface under its trim (a torus, a sphere, a trimmed cylinder or cone) OCCT's projection is
          // exact (ProjLib's): there too, as OCCT's builder makes it; an arc's parts across a torus's seam and a
          // plane's ellipse on a trimmed cylinder, the private dock's.)
          const bool analytic = !occ::down_cast<Geom_ToroidalSurface>(base).IsNull() || !occ::down_cast<Geom_SphericalSurface>(base).IsNull() || !occ::down_cast<Geom_CylindricalSurface>(base).IsNull() || !occ::down_cast<Geom_ConicalSurface>(base).IsNull() || !occ::down_cast<Geom_Plane>(base).IsNull();
          if (!as_flat && !analytic)
            return "a new edge on a free-form face";
          BOPTools_AlgoTools2D::BuildPCurveForEdgeOnFace(es[k], TopoDS::Face(src.Oriented(TopAbs_FORWARD)));
          continue;
        }
        const TopoDS_Edge se = TopoDS::Edge(input(srcs, r.edge_origin[3 * k + 1], TopAbs_EDGE, r.edge_origin[3 * k + 2]).Oriented(TopAbs_FORWARD));
        const TopoDS_Face sf = TopoDS::Face(src.Oriented(TopAbs_FORWARD));
        double            a = 0, z = 0;
        occ::handle<Geom2d_Curve> pf = BRep_Tool::CurveOnSurface(se, sf, a, z);
        // (Another argument's edge coincident with one of this face's: that one's curve on it.)
        if (pf.IsNull() && !BRep_Tool::IsClosed(se, sf))
          pf = coincident_pcurve(es[k], sf, 1e-7 + BRep_Tool::Tolerance(es[k]));
        if (pf.IsNull() && !BRep_Tool::IsClosed(se, sf))
          pf = parallel_pcurve(es[k], sf, 1e-7 + BRep_Tool::Tolerance(es[k]));
        // (An edge without its curve on it (another argument's edge inside or along it, an INTERNAL one): projected,
        // as OCCT's builder makes it.)
        if (pf.IsNull())
        {
          // (A line on a surface of revolution: made straight in its parameters, its tolerance to cover it.)
          double dev = 0;
          if (const occ::handle<Geom2d_Curve> rl = BRep_Tool::IsClosed(se, sf) ? occ::handle<Geom2d_Curve>() : revolution_line_pcurve(es[k], sf, 1e-6, dev); !rl.IsNull())
          {
            bb.UpdateEdge(es[k], rl, s, loc, std::max(BRep_Tool::Tolerance(es[k]), 1.05 * dev + 1e-12));
            continue;
          }
          // (A degenerate edge has no curve of its own to project: another argument's at this face's own (two half
          // cones' apexes at one point), this face's.)
          if (!BRep_Tool::Degenerated(es[k]))
          {
            // (Off its curve past its tolerance (the projection raises it): made from its points instead, where
            // they lie on the surface.)
            const double tol_k = BRep_Tool::Tolerance(es[k]);
            BOPTools_AlgoTools2D::BuildPCurveForEdgeOnFace(es[k], sf);
            if (pcurve_off(es[k], sf) > tol_k)
              if (const occ::handle<Geom2d_Curve> sp = sampled_pcurve(es[k], sf, tol_k, dev); !sp.IsNull())
              {
                bb.UpdateEdge(es[k], sp, s, loc, std::max(tol_k, 1.05 * dev + 1e-12));
                occ::down_cast<BRep_TEdge>(es[k].TShape())->Tolerance(std::max(tol_k, 1.05 * dev + 1e-12));
              }
            continue;
          }
          pf = degenerate_pcurve(se, sf, a, z);
          if (pf.IsNull())
            return "a degenerate edge off its face";
        }
        if (BRep_Tool::IsClosed(se, sf))
          bb.UpdateEdge(es[k], pf, BRep_Tool::CurveOnSurface(TopoDS::Edge(se.Reversed()), sf, a, z), s, loc, BRep_Tool::Tolerance(es[k]));
        else
          bb.UpdateEdge(es[k], pf, s, loc, BRep_Tool::Tolerance(es[k]));
        // (A new degenerate edge has no curve of its own: its range is its curve's on the face; a piece of a pole
        // (a sphere's, curves coming to it) the part of that curve the Boolean gave it.)
        if (BRep_Tool::Degenerated(es[k]))
        {
          if (b.curves[11 * k + 1] == 1.0)
          {
            if (!(b.curves[11 * k + 2] < b.curves[11 * k + 3]))
              return "a piece of a pole against its curve";
            a = b.curves[11 * k + 2];
            z = b.curves[11 * k + 3];
          }
          bb.Range(es[k], s, loc, a, z);
        }
      }
    }
    // Its edges' curves on a cylinder or cone (a plane's are made below).
    if (round)
    {
      const gp_Cylinder cyl = cs.IsNull() ? gp_Cylinder() : cs->Cylinder().Transformed(loc.Transformation());
      const gp_Cone     con = cn.IsNull() ? gp_Cone() : cn->Cone().Transformed(loc.Transformation());
      auto params = [&](const gp_Pnt& p, double& u, double& v) {
        if (!cs.IsNull())
          ElSLib::Parameters(cyl, p, u, v);
        else
          ElSLib::Parameters(con, p, u, v);
      };
      const gp_Dir      up  = frame.XDirection().Crossed(frame.YDirection());
      const double      eps = 1e-7;
      std::vector<int>  uses(ne, 0);
      for (uint32_t k = b.loop_uses[b.face_loops[i]]; k < b.loop_uses[b.face_loops[i + 1]]; ++k)
        ++uses[b.uses[k] / 2];
      // The input's own edges: their curves on the surface (one without any: declined).
      double umin = r.face_u0[i];
      bool   placed = false;
      for (size_t k = 0; k < ne; ++k)
      {
        double f0 = 0, f1 = 0;
        occ::handle<Geom2d_Curve> pc;
        if (uses[k] == 0 || r.edge_origin[3 * k] != 0)
          continue;
        if ((pc = BRep_Tool::CurveOnSurface(es[k], s0, loc, f0, f1)).IsNull())
          return "an input edge without its curve on a face";
        if (BRep_Tool::IsClosed(es[k], s0, loc))
          continue;
        // Its angles: from where the Boolean's start, by whole turns to where the input's edges' curves are
        // (not a seam's: it lies at either end; not an apex's: it spans them).
        // (Nor one along the seam's line, a whole turn from the start: either side's (c2-fan-blade-sweep's Boolean 2: a
        // bolt's shank cut into a helical band, the seam's line in pieces at u 0 and at 2π, each its own edge).)
        if (const double ua = pc->Value(f0).X(), uz = pc->Value(f1).X(); std::abs(ua - uz) < eps && std::abs(std::remainder(ua - umin, 2 * M_PI)) < eps)
          continue;
        if (!placed && !BRep_Tool::Degenerated(es[k]))
        {
          const double um = pc->Value(0.5 * (f0 + f1)).X();
          umin += 2 * M_PI * std::floor((um - umin) / (2 * M_PI));
          placed = true;
        }
      }
      // A piece of an edge with two curves on this surface that this face uses once (between two faces on it,
      // once a seam): both, as OCCT's piece keeps them (the model's merging of faces goes by them).
      auto two_curves = [&](size_t k) -> std::optional<TopoDS_Edge> {
        // (Not this face's own seam, which it uses both ways: below.)
        if (r.edge_origin[3 * k] != 1 || uses[k] != 1)
          return std::nullopt;
        const TopoDS_Edge se = TopoDS::Edge(input(srcs, r.edge_origin[3 * k + 1], TopAbs_EDGE, r.edge_origin[3 * k + 2]).Oriented(TopAbs_FORWARD));
        if (BRep_Tool::Degenerated(se) || !BRep_Tool::IsClosed(se, s0, loc))
          return std::nullopt;
        return se;
      };
      // With no input edge of its own to go by: by the angles of its input face, which holds it (and whose
      // curves those pieces keep).
      if (!placed)
      {
        double u1 = 0, u2 = 0, v1 = 0, v2 = 0;
        BRepTools::UVBounds(src, u1, u2, v1, v2);
        umin += 2 * M_PI * std::floor((0.5 * (u1 + u2) - umin) / (2 * M_PI));
      }
      // A rounding off a whole turn (an angle from a seam's point a rounding off its axis): the turn, where OCCT's
      // seams are (a seam's curve at u = -3e-16 failed the PVZ writer's trimming, PVZ-RUST-BOOL).
      if (const double turn = 2 * M_PI * std::round(umin / (2 * M_PI)); std::abs(umin - turn) < 1e-12)
        umin = turn;
      const double umax = umin + 2 * M_PI;
      for (size_t k = 0; k < ne; ++k)
      {
        if (uses[k] == 0 || r.edge_origin[3 * k] == 0)
          continue;
        const TopoDS_Edge& e = es[k];
        // (A new degenerate edge: once its wire is made, apex_pcurves.)
        if (BRep_Tool::Degenerated(e))
          continue;
        if (const std::optional<TopoDS_Edge> se = two_curves(k))
        {
          double                          a0 = 0, a1 = 0;
          const occ::handle<Geom2d_Curve> pf = BRep_Tool::CurveOnSurface(*se, s0, loc, a0, a1);
          const occ::handle<Geom2d_Curve> pr = BRep_Tool::CurveOnSurface(TopoDS::Edge(se->Reversed()), s0, loc, a0, a1);
          // The one this face uses (by the way round it uses the edge) must be in its angles.
          bool back = false;
          for (uint32_t q = b.loop_uses[b.face_loops[i]]; q < b.loop_uses[b.face_loops[i + 1]]; ++q)
            if (b.uses[q] / 2 == k)
              back = (b.uses[q] % 2 == 1) != rev;
          const double um = (back ? pr : pf)->Value(0.5 * (a0 + a1)).X();
          if (um < umin - eps || um > umax + eps)
            return "a piece of a seam on the other side of its face";
          bb.UpdateEdge(e, pf, pr, s, loc, BRep_Tool::Tolerance(e));
          continue;
        }
        double             f0 = 0, f1 = 0;
        TopLoc_Location               el;
        const occ::handle<Geom_Curve> c  = BRep_Tool::Curve(e, el, f0, f1);
        const occ::handle<Geom_Curve> bc = basis_of(c);
        // u in the face's range (none: an edge outside it).
        auto shift = [&](double lo, double hi) -> std::optional<double> {
          const double n = std::ceil((umin - eps - lo) / (2 * M_PI));
          if (hi + n * 2 * M_PI > umax + eps)
            return std::nullopt;
          return n * 2 * M_PI;
        };
        // A pcurve off its edge by more than the edge's tolerance (a line across the generators, a few micrometres
        // long; another argument's arc a little off the axis): straight between its points' (u, v) at 1 to 64 even
        // steps instead, the fewest whose middles are as close as those points, its tolerance raised to cover it
        // (c2-gamma-imported's Boolean 1 by per-pair tolerances).
        auto off_edge = [&](const occ::handle<Geom2d_Curve>& pc) {
          double worst = 0;
          for (int j = 0; j <= 4; ++j)
          {
            const double   t = f0 + (f1 - f0) * j / 4;
            const gp_Pnt2d q = pc->Value(t);
            worst = std::max(worst, s->Value(q.X(), q.Y()).Transformed(loc.Transformation()).Distance(c->Value(t).Transformed(el.Transformation())));
          }
          return worst > BRep_Tool::Tolerance(e);
        };
        auto chord_pcurve = [&]() -> const char* {
          const auto at3 = [&](double t) { return c->Value(t).Transformed(el.Transformation()); };
          // (Off it within the tolerance and its vertices' added, OCCT's rule for two shapes meeting: a cylinder's seam
          // piece on a shell's corner round, 0.18 um off at the end where OCCT's section of the two stops, qa
          // BOOL-ADD-FLUSH-CYLINDER-SHELLED-BOX.)
          double vtol = 0;
          for (TopoDS_Iterator x(e); x.More(); x.Next())
            if (x.Value().ShapeType() == TopAbs_VERTEX)
              vtol = std::max(vtol, BRep_Tool::Tolerance(TopoDS::Vertex(x.Value())));
          const double reach = tol + vtol;
          const auto off = [&](const gp_XY& q, double t) { return s->Value(q.X(), q.Y()).Transformed(loc.Transformation()).Distance(at3(t)); };
          std::vector<gp_Pnt2d> uv;
          for (int n = 1; n <= 64; n *= 2)
          {
            uv.clear();
            for (int j = 0; j <= n; ++j)
            {
              double pu = 0, pv = 0;
              params(at3(f0 + (f1 - f0) * j / n), pu, pv);
              const double near_u = uv.empty() ? 0.5 * (umin + umax) : uv.back().X();
              uv.emplace_back(pu + 2 * M_PI * std::round((near_u - pu) / (2 * M_PI)), pv);
            }
            double knots_off = 0, mids_off = 0;
            for (int j = 0; j <= n; ++j)
              knots_off = std::max(knots_off, off(uv[j].XY(), f0 + (f1 - f0) * j / n));
            for (int j = 0; j < n; ++j)
              mids_off = std::max(mids_off, off(0.5 * (uv[j].XY() + uv[j + 1].XY()), f0 + (f1 - f0) * (j + 0.5) / n));
            if (knots_off > reach)
              return "an edge off its cylinder or cone";
            if (mids_off > knots_off + 0.1 * BRep_Tool::Tolerance(e) && n < 64)
              continue;
            for (const gp_Pnt2d& q : uv)
              if (q.X() < umin - eps || q.X() > umax + eps)
                return "an edge outside its face's range";
            NCollection_Array1<gp_Pnt2d> poles(1, n + 1);
            NCollection_Array1<double>   knots(1, n + 1);
            NCollection_Array1<int>      mults(1, n + 1);
            for (int j = 0; j <= n; ++j)
            {
              poles(j + 1) = uv[j];
              knots(j + 1) = f0 + (f1 - f0) * j / n;
              mults(j + 1) = j == 0 || j == n ? 2 : 1;
            }
            bb.UpdateEdge(e, new Geom2d_BSplineCurve(poles, knots, mults, 1), s, loc, std::max(BRep_Tool::Tolerance(e), 1.05 * std::max(knots_off, mids_off) + 1e-12));
            return nullptr;
          }
          return "an edge off its cylinder or cone";
        };
        double u = 0, v = 0;
        if (b.curves[11 * k] == 5 && r.edge_section[k] != UINT32_MAX)
        {
          if (const char* why = ellipse_pcurve(ells[k], src, e, s, loc, bb))
            return why;
          continue;
        }
        if ((!occ::down_cast<Geom_Ellipse>(bc).IsNull() || !occ::down_cast<Geom_Hyperbola>(bc).IsNull() || !occ::down_cast<Geom_Parabola>(bc).IsNull() || b.curves[11 * k] == 5) && r.edge_origin[3 * k] == 1)
        {
          if (const char* why = piece_pcurve(r, srcs, k, src, e, s, loc, bb))
            return why;
          continue;
        }
        if (!occ::down_cast<Geom_Ellipse>(bc).IsNull() || !occ::down_cast<Geom_Hyperbola>(bc).IsNull() || !occ::down_cast<Geom_Parabola>(bc).IsNull() ||
            (b.curves[11 * k] == 4 && !ells[k].curve.IsNull() && !occ::down_cast<Geom_BSplineCurve>(bc).IsNull()))
        {
          if (const char* why = ellipse_pcurve(ells[k], src, e, s, loc, bb))
            return why;
          continue;
        }
        if (const occ::handle<Geom_Circle> circ = occ::down_cast<Geom_Circle>(bc); !circ.IsNull())
        {
          const gp_Circ g  = circ->Circ().Transformed(el.Transformation());
          const double  sg = g.Axis().Direction().Dot(up) > 0 ? 1.0 : -1.0;
          params(ElCLib::Value(0, g), u, v);
          const double a = u + sg * f0, z = u + sg * f1;
          const std::optional<double> sh = shift(std::min(a, z), std::max(a, z));
          if (!sh)
            return "an edge outside its face's range";
          u += *sh;
          const occ::handle<Geom2d_Curve> pc = new Geom2d_Line(gp_Pnt2d(u, v), gp_Dir2d(sg, 0));
          if (off_edge(pc))
          {
            if (const char* why = chord_pcurve())
              return why;
            continue;
          }
          bb.UpdateEdge(e, pc, s, loc, BRep_Tool::Tolerance(e));
          continue;
        }
        const occ::handle<Geom_Line> gl = occ::down_cast<Geom_Line>(bc);
        if (gl.IsNull())
          return "an edge of another kind on a cylinder or cone";
        const gp_Lin g = gl->Lin().Transformed(el.Transformation());
        // Along the generator: v changes as the line's parameter does, one way or the other.
        // (Its angle from its middle: a cone's generator may start at the apex.)
        double u1 = 0, v1 = 0, um = 0, vm = 0;
        params(g.Location(), u, v);
        params(g.Location().Translated(gp_Vec(g.Direction())), u1, v1);
        params(ElCLib::Value(0.5 * (f0 + f1), g), um, vm);
        u = um;
        const double dv = v1 > v ? 1.0 : -1.0;
        const std::optional<double> sh = shift(u, u);
        if (!sh)
          return "an edge outside its face's range";
        u += *sh;
        // On the seam's line the edge has both of the seam's curves (the faces either side of it each take one).
        const bool on_seam = std::abs(u - umin) < eps || std::abs(u - umax) < eps;
        if (on_seam)
          u = umin;
        if (!on_seam)
        {
          const occ::handle<Geom2d_Curve> pc = new Geom2d_Line(gp_Pnt2d(u, v), gp_Dir2d(0, dv));
          if (off_edge(pc))
          {
            if (const char* why = chord_pcurve())
              return why;
            continue;
          }
          bb.UpdateEdge(e, pc, s, loc, BRep_Tool::Tolerance(e));
          continue;
        }
        // A seam: the way up on the face's right, the way down on its left.
        const double left = u, right = u + 2 * M_PI;
        const occ::handle<Geom2d_Curve> c_up   = new Geom2d_Line(gp_Pnt2d(dv > 0 ? right : left, v), gp_Dir2d(0, dv));
        const occ::handle<Geom2d_Curve> c_down = new Geom2d_Line(gp_Pnt2d(dv > 0 ? left : right, v), gp_Dir2d(0, dv));
        bb.UpdateEdge(e, c_up, c_down, s, loc, BRep_Tool::Tolerance(e));
      }
    }
    // Built on the surface's side: a reversed face's edges the other way round, in the same order; a face
    // going round (using its seam twice) a left-handed cylinder or cone (a mirrored one: its angles run the
    // other way from ours) in the opposite order. As OCCT's: unify_same_domain goes by the order of a seam's
    // uses (Shell's slab fuses; a part mirrored onto itself kept its hole wall in two, RUST-MIRROR-EXTRA-FACE).
    // A part of a mirrored one keeps ours (the other way, halfmir's half walls merged into a reversed face).
    std::vector<uint32_t> used;
    for (uint32_t q = b.loop_uses[b.face_loops[i]]; q < b.loop_uses[b.face_loops[i + 1]]; ++q)
      used.push_back(b.uses[q] / 2);
    std::sort(used.begin(), used.end());
    const bool mirrored = round && !frame.Direct() && std::adjacent_find(used.begin(), used.end()) != used.end();
    for (uint32_t l = b.face_loops[i]; l < b.face_loops[i + 1]; ++l)
    {
      const uint32_t u0 = b.loop_uses[l], u1 = b.loop_uses[l + 1];
      // (The edges inside it: INTERNAL, as OCCT's builder leaves an edge ending inside a face; a wire for each
      // connected run of them, as OCCT's: two apart in one wire were BRepCheck's NotConnected, the face's wires
      // then unorientable (c2-impeller-loft's flange fuse: its Shell's offset wall carries two).)
      if (inner_loop && l + 1 == b.face_loops[i + 1])
      {
        std::vector<uint32_t> run(u1 - u0);
        for (uint32_t k = 0; k < u1 - u0; ++k)
          run[k] = k;
        std::function<uint32_t(uint32_t)> top = [&](uint32_t k) { return run[k] == k ? k : run[k] = top(run[k]); };
        for (uint32_t x = 0; x < u1 - u0; ++x)
          for (uint32_t y = x + 1; y < u1 - u0; ++y)
          {
            TopoDS_Vertex xa, xb, ya, yb;
            TopExp::Vertices(es[b.uses[u0 + x] / 2], xa, xb);
            TopExp::Vertices(es[b.uses[u0 + y] / 2], ya, yb);
            if (xa.IsSame(ya) || xa.IsSame(yb) || xb.IsSame(ya) || xb.IsSame(yb))
              run[top(x)] = top(y);
          }
        for (uint32_t r0 = 0; r0 < u1 - u0; ++r0)
        {
          if (top(r0) != r0)
            continue;
          TopoDS_Wire wi;
          bb.MakeWire(wi);
          for (uint32_t k = 0; k < u1 - u0; ++k)
            if (top(k) == r0)
              bb.Add(wi, es[b.uses[u0 + k] / 2].Oriented(TopAbs_INTERNAL));
          bb.Add(f, wi);
        }
        continue;
      }
      // (A loop through one vertex twice, no edge twice (a hole touching the boundary at a point): on a reversed
      // face its edges in the other order too, so that each starts where the one before ends, as OCCT's; a
      // simple loop either way.)
      bool pinched = false;
      if (rev && u1 - u0 <= 256)
      {
        std::vector<TopoDS_Vertex> starts;
        std::vector<uint32_t>      seen;
        for (uint32_t k = u0; k < u1; ++k)
        {
          const TopoDS_Edge& e = es[b.uses[k] / 2];
          starts.push_back(TopExp::FirstVertex(TopoDS::Edge(e.Oriented((b.uses[k] % 2 == 1) != (flipped[b.uses[k] / 2] != 0) ? TopAbs_REVERSED : TopAbs_FORWARD)), true));
          seen.push_back(b.uses[k] / 2);
        }
        std::sort(seen.begin(), seen.end());
        const bool twice = std::adjacent_find(seen.begin(), seen.end()) != seen.end();
        for (size_t x = 0; x < starts.size() && !twice && !pinched; ++x)
          for (size_t y = x + 1; y < starts.size() && !pinched; ++y)
            pinched = starts[x].IsSame(starts[y]);
      }
      std::vector<TopoDS_Edge> seq;
      for (uint32_t k = 0; k < u1 - u0; ++k)
      {
        const uint32_t u    = b.uses[mirrored || pinched ? u1 - 1 - k : u0 + k];
        const bool     back = ((u % 2 == 1) != rev) != (flipped[u / 2] != 0);
        seq.push_back(TopoDS::Edge(es[u / 2].Oriented(back ? TopAbs_REVERSED : TopAbs_FORWARD)));
      }
      // A loop through one vertex twice, no edge twice (a hole touching the boundary at a point): a wire each side
      // of that vertex, as OCCT's builder makes them (one wire through it twice is a bad orientation to BRepCheck,
      // and OCCT's operations on such a result crashed: fuzz seed 1144).
      std::vector<std::vector<TopoDS_Edge>> wires;
      {
        std::vector<uint32_t> ids;
        for (uint32_t k = u0; k < u1; ++k)
          ids.push_back(b.uses[k] / 2);
        std::sort(ids.begin(), ids.end());
        const bool twice = std::adjacent_find(ids.begin(), ids.end()) != ids.end();
        std::vector<TopoDS_Edge>   st;
        std::vector<TopoDS_Vertex> sv;
        for (const TopoDS_Edge& e : seq)
        {
          const TopoDS_Vertex v = TopExp::FirstVertex(e, true);
          if (!twice && seq.size() <= 256 && !v.IsSame(TopExp::LastVertex(e, true)))
            for (size_t j = 0; j < sv.size(); ++j)
              if (sv[j].IsSame(v))
              {
                wires.emplace_back(st.begin() + j, st.end());
                st.resize(j);
                sv.resize(j);
                break;
              }
          st.push_back(e);
          // (A closed edge (a pole's degenerate one, a whole circle) starts and ends at one vertex: not a pinch.)
          sv.push_back(v.IsSame(TopExp::LastVertex(e, true)) ? TopoDS_Vertex() : v);
        }
        wires.push_back(st);
      }
      for (const std::vector<TopoDS_Edge>& es_w : wires)
      {
        if (es_w.empty())
          continue;
        TopoDS_Wire ww;
        bb.MakeWire(ww);
        for (const TopoDS_Edge& e : es_w)
          bb.Add(ww, e);
        if (round)
          if (const char* why = apex_pcurves(ww, s, loc, bb))
            return why;
        ww.Closed(true);
        bb.Add(f, ww);
      }
    }
    // On a plane, the curves of the edges it made stored, as OCCT's pieces have them (mass properties integrate along
    // them, and each query of the face without them projects every edge again: c2-sm-corner-break's std queries on a
    // big face 30-120 us each).
    // (An ellipse's and a free-form section's always: its tolerance goes by them, below.)
    if (!round && !free_form)
    {
      std::vector<size_t> plain;
      for (uint32_t k = b.loop_uses[b.face_loops[i]]; k < b.loop_uses[b.face_loops[i + 1]]; ++k)
      {
        const uint32_t ek = b.uses[k] / 2;
        if (r.edge_origin[3 * ek] == 1 && (b.curves[11 * ek] == 3 || b.curves[11 * ek] == 5))
        {
          if (const char* why = piece_pcurve(r, srcs, ek, src, es[ek], s, loc, bb))
            return why;
        }
        else if (r.edge_origin[3 * ek] != 0 && (b.curves[11 * ek] == 3 || b.curves[11 * ek] == 4 || b.curves[11 * ek] == 6 || (b.curves[11 * ek] == 5 && r.edge_section[ek] != UINT32_MAX)))
        {
          if (const char* why = ellipse_pcurve(ells[ek], src, es[ek], s, loc, bb))
            return why;
        }
        else if (r.edge_origin[3 * ek] != 0)
          plain.push_back(ek);
      }
      // (A big plane's on all threads: each edge once, its own, the plane only read; a knurl's faces hold thousands.)
      std::sort(plain.begin(), plain.end());
      plain.erase(std::unique(plain.begin(), plain.end()), plain.end());
      OSD_Parallel::For(0, static_cast<int>(plain.size()), [&](int k) { BRepLib::BuildPCurveForEdgeOnPlane(es[plain[(size_t)k]], f); }, plain.size() < 256);
    }
    fs[i] = rev ? TopoDS::Face(f.Reversed()) : f;
  }
  // A new edge on a made plane whose ends lie off it by more than its tolerance (a tolerant vertex the section runs
  // through, off a slightly tilted plane): past 10x its tolerance declined. OCCT runs its section on the planes' exact
  // intersection and its result there differs (fuzz seed 1144's Shell common b997c4c3, 22x: ours, its edge's tolerance
  // raised to cover it, was valid but 0.036 % in volume off, and a later sheet metal extrude crashed on it; on OCCT's
  // result it doesn't). Within 10x, each end off it within its own vertex's tolerance, the edge and its vertices take
  // the distance as tolerance (qa's cli-suppress-segv Shell 2: a piece-fixed slab's 5e-6 vertex 2.4x off, OCCT's fuse
  // of its 16 slabs 1.9 s, ours 0.24 s). An end off past its vertex's tolerance declines (bool-corpus 234646df: two
  // faces at an angle overlapping by 1.1e-6, OCCT merges the sliver, ours split it).
  // An argument's own vertex isn't changed, the part before still has it: noted here, copied below.
  NCollection_IndexedDataMap<TopoDS_Shape, double, TopTools_ShapeMapHasher> grown;
  {
    ShapeIMap made, given;
    for (size_t i = 0; i < vs.size(); ++i)
      if (r.vertex_origin[3 * i] == 0)
        given.Add(vs[i]);
    for (size_t k = 0; k < ne; ++k)
      if (r.edge_origin[3 * k] != 0)
        made.Add(es[k]);
    for (size_t i = 0; i < nf; ++i)
    {
      if (r.face_origin[3 * i] == 0)
        continue;
      TopLoc_Location               loc;
      const occ::handle<Geom_Plane> pl = occ::down_cast<Geom_Plane>(BRep_Tool::Surface(fs[i], loc));
      if (pl.IsNull())
        continue;
      const gp_Pln p = pl->Pln().Transformed(loc.Transformation());
      for (TopExp_Explorer x(fs[i], TopAbs_EDGE); x.More(); x.Next())
      {
        const TopoDS_Edge& e = TopoDS::Edge(x.Current());
        if (!made.Contains(e) || BRep_Tool::Degenerated(e))
          continue;
        TopoDS_Vertex a, z;
        TopExp::Vertices(e, a, z);
        double dev = 0;
        bool   own = true;
        for (const TopoDS_Vertex& v : {a, z})
          if (!v.IsNull())
          {
            const double d = p.Distance(BRep_Tool::Pnt(v));
            dev = std::max(dev, d);
            own = own && (d <= BRep_Tool::Tolerance(e) || d <= BRep_Tool::Tolerance(v));
          }
        if (dev <= BRep_Tool::Tolerance(e))
          continue;
        if (!own || dev > 10 * BRep_Tool::Tolerance(e))
          return "an edge off a plane past its tolerance";
        const double need = dev * (1 + 1e-6) + 1e-12;
        for (const TopoDS_Vertex& v : {a, z})
          if (!v.IsNull() && BRep_Tool::Tolerance(v) < need)
          {
            if (double* g = grown.ChangeSeek(v))
              *g = std::max(*g, need);
            else if (given.Contains(v))
              grown.Add(v, need);
            else
              bb.UpdateVertex(v, need);
          }
        bb.UpdateEdge(e, need);
      }
    }
  }
  // Made faces of cylinders and cones, all their curves set (a later face on the same surface may have set one
  // of an edge they share): one across its surface's seam angle (its angles over a multiple of 2π, though no
  // seam bounds it) declines, OCCT's unify having gone wrong on it after a mirror (halfmir2's half pocket: a
  // reversed face); so does one whose curves span more than a turn (an invalid face).
  for (size_t i = 0; i < nf; ++i)
  {
    if ((i & 0xFF) == 0xFF)
      fail_if_cancelled();
    if (r.face_origin[3 * i] == 0)
      continue;
    TopLoc_Location loc;
    const occ::handle<Geom_Surface> sf = BRep_Tool::Surface(fs[i], loc);
    // Every edge of a made face off a plane with its curve on it: OCCT projects a missing one when it meets it, and
    // its projection onto a cone's or sphere's pole crashed inside its threaded builder (CRASH-1092, a Shell's slab
    // Boolean after ours). Declined instead.
    if (occ::down_cast<Geom_Plane>(sf).IsNull())
      for (TopExp_Explorer x(fs[i], TopAbs_EDGE); x.More(); x.Next())
      {
        double f0 = 0, f1 = 0;
        if (BRep_Tool::CurveOnSurface(TopoDS::Edge(x.Current()), fs[i], f0, f1).IsNull())
          return "an edge without its curve on a curved face";
      }
    if (occ::down_cast<Geom_CylindricalSurface>(sf).IsNull() && occ::down_cast<Geom_ConicalSurface>(sf).IsNull())
      continue;
    double a = 0, z = 0, v1 = 0, v2 = 0;
    BRepTools::UVBounds(fs[i], a, z, v1, v2);
    // (An end a rounding past a whole turn, 1e-7 radians or the tolerance round the axis: not across it (a thread's
    // helical face going round between rulings 3e-7 rad apart).)
    const occ::handle<Geom_CylindricalSurface> scyl = occ::down_cast<Geom_CylindricalSurface>(sf);
    const double radius = !scyl.IsNull() ? scyl->Radius() : occ::down_cast<Geom_ConicalSurface>(sf)->RefRadius();
    const double round_off = radius > 1e-9 ? std::max(1e-7, tol / radius) : 1e-7;
    // (Within its input face's own angles across it: as that face was (a gear's flank face over u 3.4 .. 9.1).)
    if (z - a < 2 * M_PI - 1e-6 && std::floor((a + round_off) / (2 * M_PI)) != std::floor((z - round_off) / (2 * M_PI)))
    {
      double sa = 0, sz = 0, sv1 = 0, sv2 = 0;
      BRepTools::UVBounds(TopoDS::Face(input(srcs, r.face_origin[3 * i + 1], TopAbs_FACE, r.face_origin[3 * i + 2])), sa, sz, sv1, sv2);
      // (Its curves past the input's angles by up to a thousand tolerances round the axis: OCCT's section hooking
      // out over the face's edge into its end, as OCCT's own result has it (learning-center-michael's ring cut).)
      const double past = radius > 1e-9 ? std::max(round_off, 1000 * tol / radius) : round_off;
      if (a < sa - past || z > sz + past)
        return "a piece across its surface's seam angle";
    }
    // (Past a turn within its edges' tolerance round the axis: OCCT's section's curve on it ending off the seam by
    // its own error, as OCCT's own (c2-helical-sweep's thread across the bar's seam, 1e-4 rad on a 5.8 um edge).)
    double etol = 0;
    for (TopExp_Explorer x(fs[i], TopAbs_EDGE); x.More(); x.Next())
      etol = std::max(etol, BRep_Tool::Tolerance(TopoDS::Edge(x.Current())));
    if (z - a > 2 * M_PI + (radius > 1e-9 ? std::max(1e-6, etol / radius) : 1e-6))
      return "a face's curves over more than a turn";
  }
  // The arguments' corners to be widened, copied with the edges and faces they are on; `copied` holds each kept shape
  // of the arguments and its copy.
  std::vector<std::pair<TopoDS_Shape, TopoDS_Shape>> copied;
  BRepTools_ReShape                                  wider;
  auto widen = [&](auto& x, bool kept) {
    const TopoDS_Shape to = grown.IsEmpty() || x.IsNull() ? TopoDS_Shape(x) : wider.Apply(x);
    if (to.IsSame(x))
      return;
    if (kept)
      copied.emplace_back(x, to);
    static_cast<TopoDS_Shape&>(x) = to;
  };
  for (int i = 1; i <= grown.Extent(); ++i)
    wider.CopyVertex(TopoDS::Vertex(grown.FindKey(i)), grown(i));
  if (!grown.IsEmpty())
  {
    for (size_t i = 0; i < vs.size(); ++i)
      widen(vs[i], r.vertex_origin[3 * i] == 0);
    for (size_t i = 0; i < es.size(); ++i)
      widen(es[i], r.edge_origin[3 * i] == 0);
    for (size_t i = 0; i < fs.size(); ++i)
      widen(fs[i], r.face_origin[3 * i] == 0);
  }
  TopoDS_Compound out;
  bb.MakeCompound(out);
  std::vector<TopoDS_Solid> sol(b.solid_shells.size() - 1);
  for (size_t s = 0; s + 1 < b.solid_shells.size(); ++s)
  {
    if (r.solid_origin[3 * s] == 0)
    {
      sol[s] = TopoDS::Solid(input(srcs, r.solid_origin[3 * s + 1], TopAbs_SOLID, r.solid_origin[3 * s + 2]));
      widen(sol[s], true);
      bb.Add(out, sol[s]);
      continue;
    }
    bb.MakeSolid(sol[s]);
    for (uint32_t h = b.solid_shells[s]; h < b.solid_shells[s + 1]; ++h)
    {
      TopoDS_Shell sh;
      bb.MakeShell(sh);
      for (uint32_t k = b.shell_faces[h]; k < b.shell_faces[h + 1]; ++k)
        bb.Add(sh, fs[b.faces_of_shells[k]]);
      sh.Closed(true);
      bb.Add(sol[s], sh);
    }
    bb.Add(out, sol[s]);
  }
  // A sheet's result: its faces, in shells where its inputs had them (as OCCT's).
  if (b.solid_shells.size() <= 1)
    sheet_shells(r, srcs, fs, bb, out);
  // A result of edges alone (a line's common with a solid).
  if (nf == 0)
    for (const TopoDS_Edge& e : es)
      bb.Add(out, e);
  t_built.v.assign(vs.begin(), vs.end());
  t_built.e.assign(es.begin(), es.end());
  t_built.f.assign(fs.begin(), fs.end());
  t_built.s.assign(sol.begin(), sol.end());
  static const TopAbs_ShapeEnum kinds[] = {TopAbs_SOLID, TopAbs_FACE, TopAbs_EDGE, TopAbs_VERTEX};
  auto output = [&](uint32_t kind, uint32_t i) -> TopoDS_Shape {
    switch (kind)
    {
      case 0:
        return sol[i];
      case 1:
        return fs[i];
      case 2:
        return es[i];
      default:
        return vs[i];
    }
  };
  hist = new BRepTools_History();
  for (size_t k = 0; k + 5 < r.history.size(); k += 6)
  {
    const uint32_t*     h  = &r.history[k];
    const TopoDS_Shape& in = input(srcs, h[1], kinds[h[0]], h[2]);
    if (h[3] == 2)
      hist->Remove(in);
    else if (h[3] == 0)
      hist->AddModified(in, output(h[4], h[5]));
    else
      hist->AddGenerated(in, output(h[4], h[5]));
  }
  for (const auto& [in, to] : copied)
    if (hist->Modified(in).IsEmpty())
      hist->AddModified(in, to);
  result = out;
  return nullptr;
}

} // namespace

bool rust_decline(const char* why) { return decline(why); }

namespace {
// A motion keeping face `f`'s plane, cylinder or cone, in the face's parameters: a rotation and a translation of
// them (checked at three points); none for other surfaces or where it isn't one.
std::optional<gp_Trsf2d> params_moved(const TopoDS_Face& f, const gp_Trsf& move)
{
  const occ::handle<Geom_Surface> sf = BRep_Tool::Surface(f);
  const GeomAdaptor_Surface       ad(sf);
  const gp_Pnt2d                  uv[3] = {gp_Pnt2d(0, 0), gp_Pnt2d(1e-3, 0), gp_Pnt2d(0, 1e-3)};
  gp_Pnt2d                        to[3];
  for (int i = 0; i < 3; ++i)
  {
    const gp_Pnt q = sf->Value(uv[i].X(), uv[i].Y()).Transformed(move);
    double       u = 0, v = 0;
    if (ad.GetType() == GeomAbs_Plane)
      ElSLib::Parameters(ad.Plane(), q, u, v);
    else if (ad.GetType() == GeomAbs_Cylinder)
      ElSLib::Parameters(ad.Cylinder(), q, u, v);
    else if (ad.GetType() == GeomAbs_Cone)
      ElSLib::Parameters(ad.Cone(), q, u, v);
    else
      return std::nullopt;
    // (Angles: the first's turn kept for the others.)
    if (i > 0 && ad.GetType() != GeomAbs_Plane)
      u = to[0].X() + std::remainder(u - to[0].X(), 2 * M_PI);
    to[i] = gp_Pnt2d(u, v);
  }
  const gp_Vec2d d(to[0], to[1]);
  gp_Trsf2d      t;
  t.SetRotation(gp::Origin2d(), std::atan2(d.Y(), d.X()));
  t.SetTranslationPart(gp_Vec2d(to[0].XY()));
  for (int i = 0; i < 3; ++i)
    if (uv[i].Transformed(t).Distance(to[i]) > 1e-9)
      return std::nullopt;
  return t;
}
} // namespace

const std::pair<std::array<TopoDS_Face, 2>, IntTools_Curve>& FreeSections::curve(uint32_t id)
{
  if (id < moved.size() && moved[id])
  {
    const Moved m = *moved[id];
    moved[id].reset();
    const IntTools_Curve&           ic   = curve(m.from).second;
    const occ::handle<Geom_Curve>   c    = ic.Curve().IsNull() ? occ::handle<Geom_Curve>() : occ::down_cast<Geom_Curve>(ic.Curve()->Transformed(m.move));
    occ::handle<Geom2d_Curve>       c2[2] = {ic.FirstCurve2d(), ic.SecondCurve2d()};
    if (m.swap)
      std::swap(c2[0], c2[1]);
    for (int k = 0; k < 2; ++k)
      if (m.same[k] && !c2[k].IsNull())
      {
        // (Its curve on another argument's face both pairs share: moved in its parameters; else left out, the
        // build makes it.)
        const std::optional<gp_Trsf2d> t = params_moved(curves[id].first[k], m.move);
        c2[k] = t ? occ::down_cast<Geom2d_Curve>(c2[k]->Transformed(*t)) : occ::handle<Geom2d_Curve>();
        // (On a cylinder or cone, its angles by whole turns into the surface's [0, 2π), as OCCT's own curves; the
        // ones moved here don't cross the seam.)
        const GeomAbs_SurfaceType st = GeomAdaptor_Surface(BRep_Tool::Surface(curves[id].first[k])).GetType();
        if (!c2[k].IsNull() && (st == GeomAbs_Cylinder || st == GeomAbs_Cone))
        {
          const double um = c2[k]->Value(0.5 * (c2[k]->FirstParameter() + c2[k]->LastParameter())).X();
          const double turn = 2 * M_PI * std::floor(um / (2 * M_PI));
          if (turn != 0)
          {
            gp_Trsf2d sh;
            sh.SetTranslation(gp_Vec2d(-turn, 0));
            c2[k] = occ::down_cast<Geom2d_Curve>(c2[k]->Transformed(sh));
          }
        }
      }
    curves[id].second = IntTools_Curve(c, c2[0], c2[1], ic.Tolerance(), ic.TangentialTolerance());
  }
  return curves[id];
}

static rust::Vec<uint32_t> occt_moved(rust::Slice<const uint32_t> ids, uint32_t a_arg, uint32_t a_face, uint32_t b_arg, uint32_t b_face, rust::Slice<const double> moved)
{
  rust::Vec<uint32_t> out;
  if (t_free == nullptr || t_free->srcs == nullptr || moved.size() != 16)
    return out;
  const std::pair<uint32_t, uint32_t> a{a_arg, a_face}, b{b_arg, b_face};
  const std::pair<uint32_t, uint32_t> ca{static_cast<uint32_t>(moved[0]), static_cast<uint32_t>(moved[1])}, cb{static_cast<uint32_t>(moved[2]), static_cast<uint32_t>(moved[3])};
  const bool        swap = b < a, cswap = cb < ca;
  const TopoDS_Face fa   = TopoDS::Face(input(*t_free->srcs, swap ? b_arg : a_arg, TopAbs_FACE, swap ? b_face : a_face));
  const TopoDS_Face fb   = TopoDS::Face(input(*t_free->srcs, swap ? a_arg : b_arg, TopAbs_FACE, swap ? a_face : b_face));
  gp_Trsf           move;
  move.SetValues(moved[4], moved[5], moved[6], moved[13], moved[7], moved[8], moved[9], moved[14], moved[10], moved[11], moved[12], moved[15]);
  // (The faces in argument order, each with the role it has: a face the moved-from pair has too is its own.)
  const std::pair<uint32_t, uint32_t> first = swap ? b : a, second = swap ? a : b;
  const std::pair<uint32_t, uint32_t> cfirst = swap ? cb : ca, csecond = swap ? ca : cb;
  for (const uint32_t id : ids)
  {
    if (id >= t_free->curves.size())
      return rust::Vec<uint32_t>();
    out.push_back(static_cast<uint32_t>(t_free->curves.size()));
    t_free->curves.push_back({{fa, fb}, IntTools_Curve()});
    t_free->moved.push_back(FreeSections::Moved{id, move, swap != cswap, {first == cfirst, second == csecond}});
  }
  return out;
}

namespace
{
// A face on an extrusion of a B-spline: the profile, the direction, the profile's range and the distances along the
// direction the face spans; the face's own parameters at c(u) + d w: (u, at + w per), the two swapped where `swap`
// (a B-spline face straight along its u). A surface of linear extrusion's are (u, w).
struct Extruded
{
  occ::handle<Geom_BSplineCurve> c;
  gp_Dir                         d;
  double                         u0 = 0, u1 = 0, v0 = 0, v1 = 0;
  double                         at = 0, per = 1;
  bool                           swap = false;

  gp_Pnt2d uv(double u, double w) const
  {
    const double s = at + w * per;
    return swap ? gp_Pnt2d(s, u) : gp_Pnt2d(u, s);
  }
  bool plain() const { return !swap && at == 0 && per == 1; }
};

// The curve on an extrusion's face of its ruling at `u` from distance `w0` on, `sign` the way the 3D curve runs along
// the direction, the 3D curve's parameters `t0` to `t1`.
occ::handle<Geom2d_Curve> on_ruling(const Extruded& e, double u, double w0, double sign, double t0, double t1)
{
  if (e.plain())
    return new Geom2d_Line(gp_Pnt2d(u, w0), gp_Dir2d(0, sign));
  NCollection_Array1<gp_Pnt2d> poles(1, 2);
  poles(1) = e.uv(u, w0 + sign * t0);
  poles(2) = e.uv(u, w0 + sign * t1);
  NCollection_Array1<double> knots(1, 2);
  knots(1) = t0;
  knots(2) = t1;
  NCollection_Array1<int> mults(1, 2);
  mults.Init(2);
  return new Geom2d_BSplineCurve(poles, knots, mults, 1);
}

// The curve on an extrusion's face of its profile moved `w` along the direction (the profile's parameters).
occ::handle<Geom2d_Curve> on_profile(const Extruded& e, double w)
{
  return new Geom2d_Line(e.uv(0, w), e.swap ? gp_Dir2d(0, 1) : gp_Dir2d(1, 0));
}

// A B-spline face straight along one of its directions: each line of poles that way the first one moved by t_j D, the
// same t_j for all and the weights the same along it, t_j linear in that way's Greville points (the face's parameter
// there linear in the distance): an extrusion of the first line of poles across along D (an imported wall).
std::optional<Extruded> bspline_extruded(const TopoDS_Face& f, const occ::handle<Geom_BSplineSurface>& s)
{
  for (const bool along_u : {false, true})
  {
    const int ni = along_u ? s->NbVPoles() : s->NbUPoles(), nj = along_u ? s->NbUPoles() : s->NbVPoles();
    if (nj < 2 || ni < 2 || (along_u ? s->IsUPeriodic() || s->IsVPeriodic() : s->IsVPeriodic() || s->IsUPeriodic()))
      continue;
    auto P = [&](int i, int j) { return along_u ? s->Pole(j, i) : s->Pole(i, j); };
    auto W = [&](int i, int j) { return along_u ? s->Weight(j, i) : s->Weight(i, j); };
    const gp_Vec D(P(1, 1), P(1, nj));
    double       size = 0;
    for (int i = 1; i <= ni; ++i)
      size = std::max(size, gp_Vec(P(1, 1), P(i, 1)).Magnitude());
    size = std::max(size, D.Magnitude());
    const double tol = 1e-12 * std::max(size, 1.0);
    if (D.Magnitude() <= 1e3 * tol)
      continue;
    std::vector<double> t(static_cast<size_t>(nj) + 1);
    bool                ok = true;
    for (int j = 1; j <= nj && ok; ++j)
    {
      t[(size_t)j] = gp_Vec(P(1, 1), P(1, j)).Dot(D) / D.SquareMagnitude();
      for (int i = 1; i <= ni && ok; ++i)
        ok = (gp_Vec(P(i, 1), P(i, j)) - D * t[(size_t)j]).Magnitude() <= tol && ((!s->IsURational() && !s->IsVRational()) || std::abs(W(i, j) - W(i, 1)) <= 1e-12 * W(i, 1));
    }
    if (!ok)
      continue;
    // Greville points of the straight way's knots: t_j = a + b xi_j.
    const int                 q = along_u ? s->UDegree() : s->VDegree();
    NCollection_Array1<double> flat(1, nj + q + 1);
    along_u ? s->UKnotSequence(flat) : s->VKnotSequence(flat);
    std::vector<double> xi(static_cast<size_t>(nj) + 1);
    for (int j = 1; j <= nj; ++j)
    {
      double sum = 0;
      for (int k = 1; k <= q; ++k)
        sum += flat(j + k);
      xi[(size_t)j] = sum / q;
    }
    if (std::abs(xi[(size_t)nj] - xi[1]) < 1e-15)
      continue;
    const double b = (t[(size_t)nj] - t[1]) / (xi[(size_t)nj] - xi[1]), a = t[1] - b * xi[1];
    for (int j = 1; j <= nj && ok; ++j)
      ok = std::abs(t[(size_t)j] - (a + b * xi[(size_t)j])) <= 1e-12;
    if (!ok || std::abs(b) < 1e-15)
      continue;
    // The profile: the first line of poles across, with that way's knots.
    NCollection_Array1<gp_Pnt> poles(1, ni);
    NCollection_Array1<double> weights(1, ni);
    for (int i = 1; i <= ni; ++i)
    {
      poles(i)   = P(i, 1);
      weights(i) = W(i, 1);
    }
    const bool rational = along_u ? s->IsVRational() : s->IsURational();
    occ::handle<Geom_BSplineCurve> c = rational ? new Geom_BSplineCurve(poles, weights, along_u ? s->VKnots() : s->UKnots(), along_u ? s->VMultiplicities() : s->UMultiplicities(), along_u ? s->VDegree() : s->UDegree())
                                                : new Geom_BSplineCurve(poles, along_u ? s->VKnots() : s->UKnots(), along_u ? s->VMultiplicities() : s->UMultiplicities(), along_u ? s->VDegree() : s->UDegree());
    // S = c(across) + (a + b straight) D: the distance w = |D| (a + b straight).
    Extruded x{c, gp_Dir(D)};
    x.swap = along_u;
    x.per  = 1 / (b * D.Magnitude());
    x.at   = -a / b;
    double fu0, fu1, fv0, fv1;
    BRepTools::UVBounds(f, fu0, fu1, fv0, fv1);
    const double c0 = along_u ? fv0 : fu0, c1 = along_u ? fv1 : fu1, s0 = along_u ? fu0 : fv0, s1 = along_u ? fu1 : fv1;
    x.u0 = std::max(c0, c->FirstParameter());
    x.u1 = std::min(c1, c->LastParameter());
    const double w0 = (s0 - x.at) / x.per, w1 = (s1 - x.at) / x.per;
    x.v0 = std::min(w0, w1);
    x.v1 = std::max(w0, w1);
    if (!(x.u0 < x.u1) || !(x.v0 < x.v1))
      return std::nullopt;
    return x;
  }
  return std::nullopt;
}

std::optional<Extruded> extruded(const TopoDS_Face& f)
{
  const occ::handle<Geom_Surface> sf = BRep_Tool::Surface(f);
  if (const occ::handle<Geom_BSplineSurface> bs = occ::down_cast<Geom_BSplineSurface>(sf))
    return bspline_extruded(f, bs);
  const occ::handle<Geom_SurfaceOfLinearExtrusion> e = occ::down_cast<Geom_SurfaceOfLinearExtrusion>(sf);
  if (e.IsNull())
    return std::nullopt;
  const occ::handle<Geom_BSplineCurve> c = occ::down_cast<Geom_BSplineCurve>(basis_of(e->BasisCurve()));
  if (c.IsNull() || c->IsPeriodic())
    return std::nullopt;
  Extruded x{c, e->Direction()};
  BRepTools::UVBounds(f, x.u0, x.u1, x.v0, x.v1);
  x.u0 = std::max(x.u0, c->FirstParameter());
  x.u1 = std::min(x.u1, c->LastParameter());
  if (!(x.u0 < x.u1) || !(x.v0 < x.v1))
    return std::nullopt;
  return x;
}

// `c` seen along `d` (its poles' coordinates on the frame across it): the same B-spline in that plane.
occ::handle<Geom2d_BSplineCurve> flat(const occ::handle<Geom_BSplineCurve>& c, const gp_Ax2& frame)
{
  NCollection_Array1<gp_Pnt2d> poles(1, c->NbPoles());
  for (int i = 1; i <= c->NbPoles(); ++i)
  {
    const gp_Vec w(frame.Location(), c->Pole(i));
    poles(i) = gp_Pnt2d(w.Dot(gp_Vec(frame.XDirection())), w.Dot(gp_Vec(frame.YDirection())));
  }
  if (c->IsRational())
    return new Geom2d_BSplineCurve(poles, *c->Weights(), c->Knots(), c->Multiplicities(), c->Degree());
  return new Geom2d_BSplineCurve(poles, c->Knots(), c->Multiplicities(), c->Degree());
}

// Where two curves in a plane cross (the parameters on each), none where they overlap; false where they do.
bool crossings2d(const occ::handle<Geom2d_Curve>& a, const occ::handle<Geom2d_Curve>& b, std::vector<std::pair<double, double>>& out)
{
  // (Two B-splines along one stretch, found by three points of one in a row on the other: the intersector takes
  // 150-440 ms over an impeller's coinciding extrusion profiles to say they overlap.)
  if (!occ::down_cast<Geom2d_BSplineCurve>(a).IsNull() && !occ::down_cast<Geom2d_BSplineCurve>(b).IsNull())
  {
    const double a0 = a->FirstParameter(), a1 = a->LastParameter();
    int          run = 0;
    for (int k = 1; k < 16 && run < 3; ++k)
    {
      Geom2dAPI_ProjectPointOnCurve pr(a->Value(a0 + (a1 - a0) * k / 16), b);
      run = pr.NbPoints() > 0 && pr.LowerDistance() <= 1e-9 ? run + 1 : 0;
    }
    if (run >= 3)
      return false;
  }
  Geom2dAPI_InterCurveCurve x(a, b, 1e-9);
  if (x.NbSegments() > 0)
    return false;
  for (int i = 1; i <= x.NbPoints(); ++i)
  {
    const IntRes2d_IntersectionPoint& p = x.Intersector().Point(i);
    out.emplace_back(p.ParamOnFirst(), p.ParamOnSecond());
  }
  // (A crossing the intersector's sampling misses, shallow and close to another (a profile crossing a tool's circle
  // twice 0.3 mm apart, chamfer 26: found on Linux, missed on macOS): the B-spline's signed distance from the circle or
  // line scanned, 64 points a span, each sign change with no crossing in it bisected.)
  const occ::handle<Geom2d_BSplineCurve> sb = occ::down_cast<Geom2d_BSplineCurve>(b);
  const occ::handle<Geom2d_Circle>       ca = occ::down_cast<Geom2d_Circle>(a);
  const occ::handle<Geom2d_Line>         la = occ::down_cast<Geom2d_Line>(a);
  if (!sb.IsNull() && (!ca.IsNull() || !la.IsNull()))
  {
    const auto side = [&](double u) {
      const gp_Pnt2d q = sb->Value(u);
      return !ca.IsNull() ? q.Distance(ca->Circ2d().Location()) - ca->Circ2d().Radius() : gp_Vec2d(la->Lin2d().Location(), q).Crossed(gp_Vec2d(la->Lin2d().Direction()));
    };
    const auto on_a = [&](const gp_Pnt2d& q) { return !ca.IsNull() ? ElCLib::Parameter(ca->Circ2d(), q) : ElCLib::Parameter(la->Lin2d(), q); };
    const int    per = 64;
    const double zero = 1e-12;
    double       u0 = sb->FirstParameter(), f0 = side(u0);
    for (int k = 1; k < sb->NbKnots(); ++k)
      for (int i = 1; i <= per; ++i)
      {
        const double u1 = sb->Knot(k) + (sb->Knot(k + 1) - sb->Knot(k)) * i / per, f1 = side(u1);
        if (std::abs(f1) <= zero)
          continue;
        if (std::abs(f0) > zero && (f0 < 0) != (f1 < 0) && std::none_of(out.begin(), out.end(), [&](const std::pair<double, double>& c) { return c.second >= u0 && c.second <= u1; }))
        {
          double lo = u0, hi = u1;
          for (int it = 0; it < 200 && hi - lo > 1e-16 * (1 + std::abs(hi)); ++it)
          {
            const double mid = 0.5 * (lo + hi);
            ((side(mid) < 0) == (f0 < 0) ? lo : hi) = mid;
          }
          const double u = 0.5 * (lo + hi);
          out.emplace_back(on_a(sb->Value(u)), u);
        }
        u0 = u1, f0 = f1;
      }
  }
  return true;
}

// A ruling of extrusion `e` at profile parameter `u` over its face's heights, its curve on the extrusion.
IntTools_Curve ruling(const Extruded& e, double u, const occ::handle<Geom2d_Curve>& on_other, bool extrusion_first)
{
  const occ::handle<Geom_Curve>   line = new Geom_TrimmedCurve(new Geom_Line(e.c->Value(u), e.d), e.v0, e.v1);
  const occ::handle<Geom2d_Curve> on_e = on_ruling(e, u, 0, 1, e.v0, e.v1);
  IntTools_Curve                  ic(line, extrusion_first ? on_e : on_other, extrusion_first ? on_other : on_e, Precision::Confusion());
  return ic;
}
} // namespace

// A section given point by point (`at`: its parameter -> the point and its parameters on the two faces) from `t0` to
// `t1`: cubics through n + 1 of them at their own parameters, its curves on the faces likewise (angles carried on by
// turns), n doubled from `n0` until they are within 1e-8 of the points between (up to 1024); false where they
// aren't.
bool interpolated(const std::function<bool(double, gp_Pnt&, gp_Pnt2d&, gp_Pnt2d&)>& at, double t0, double t1, int n0, IntTools_Curve& out)
{
  auto near_turn = [](double x, double to) { return x + 2 * M_PI * std::round((to - x) / (2 * M_PI)); };
  for (int n = n0; n <= 1024; n *= 2)
  {
    occ::handle<NCollection_HArray1<gp_Pnt>>   p3 = new NCollection_HArray1<gp_Pnt>(1, n + 1);
    occ::handle<NCollection_HArray1<gp_Pnt2d>> pa = new NCollection_HArray1<gp_Pnt2d>(1, n + 1);
    occ::handle<NCollection_HArray1<gp_Pnt2d>> pb = new NCollection_HArray1<gp_Pnt2d>(1, n + 1);
    occ::handle<NCollection_HArray1<double>>   pr = new NCollection_HArray1<double>(1, n + 1);
    for (int k = 0; k <= n; ++k)
    {
      const double t = t0 + (t1 - t0) * k / n;
      gp_Pnt       x;
      gp_Pnt2d     a, b;
      if (!at(t, x, a, b))
        return false;
      if (k > 0)
      {
        a.SetX(near_turn(a.X(), pa->Value(k).X()));
        b.SetX(near_turn(b.X(), pb->Value(k).X()));
      }
      p3->SetValue(k + 1, x);
      pa->SetValue(k + 1, a);
      pb->SetValue(k + 1, b);
      pr->SetValue(k + 1, t);
    }
    GeomAPI_Interpolate   f3(p3, pr, false, 1e-12);
    Geom2dAPI_Interpolate fa(pa, pr, false, 1e-12), fb(pb, pr, false, 1e-12);
    f3.Perform();
    fa.Perform();
    fb.Perform();
    if (!f3.IsDone() || !fa.IsDone() || !fb.IsDone())
      return false;
    double err = 0;
    for (int k = 0; k < n && err <= 1e-8; ++k)
    {
      const double t = t0 + (t1 - t0) * (k + 0.5) / n;
      gp_Pnt       x;
      gp_Pnt2d     a, b;
      if (!at(t, x, a, b))
        return false;
      const gp_Pnt2d ca = fa.Curve()->Value(t), cb = fb.Curve()->Value(t);
      err = std::max({err, x.Distance(f3.Curve()->Value(t)), gp_Pnt2d(near_turn(a.X(), ca.X()), a.Y()).Distance(ca), gp_Pnt2d(near_turn(b.X(), cb.X()), b.Y()).Distance(cb)});
    }
    if (err <= 1e-8)
    {
      out = IntTools_Curve(f3.Curve(), fa.Curve(), fb.Curve(), std::max(Precision::Confusion(), err));
      return true;
    }
  }
  return false;
}

// A plane against a B-spline face with one span of degree 2 across it (a variable round's arcs: c2-tpd-fillet-variable's
// Fillet 1, 62 plane / round pairs at 12 ms of OCCT's marching each): along the face the plane meets each arc where a
// quadratic is nought, so the section is exact point by point, each branch of roots across the face's range
// interpolated; an arc lying in the plane (the round's end on the face it starts from) and a side lying in it (the
// round tangent to the face it runs on) are the face's own iso curves. All within both faces' parameter boxes, as
// OCCT's. False where the face isn't one, lies in the plane, or two roots meet inside the range (OCCT's then).
bool plane_tube_sections(const TopoDS_Face& fa, const TopoDS_Face& fb, std::vector<IntTools_Curve>& out)
{
  const occ::handle<Geom_Plane> pa = occ::down_cast<Geom_Plane>(BRep_Tool::Surface(fa)), pb = occ::down_cast<Geom_Plane>(BRep_Tool::Surface(fb));
  if (pa.IsNull() == pb.IsNull())
    return false;
  const bool         p_first = !pa.IsNull();
  const TopoDS_Face& f       = p_first ? fb : fa;
  occ::handle<Geom_Surface> base = BRep_Tool::Surface(f);
  while (const occ::handle<Geom_RectangularTrimmedSurface> t = occ::down_cast<Geom_RectangularTrimmedSurface>(base))
    base = t->BasisSurface();
  const occ::handle<Geom_BSplineSurface> S = occ::down_cast<Geom_BSplineSurface>(base);
  if (S.IsNull())
    return false;
  // (Which way the one quadratic span goes: across v, or across u.)
  const bool across_v = S->VDegree() == 2 && S->NbVKnots() == 2;
  if (!across_v && !(S->UDegree() == 2 && S->NbUKnots() == 2))
    return false;
  const gp_Pln P = (p_first ? pa : pb)->Pln();
  const gp_Vec n(P.Axis().Direction());
  const double d = n.Dot(gp_Vec(P.Location().XYZ()));
  // The plane's distance times the weight at each pole, a row of three across: along the face, B-spline functions.
  const int                    na = across_v ? S->NbUPoles() : S->NbVPoles();
  NCollection_Array1<gp_Pnt>   rows(1, na);
  double                       scale = 0;
  for (int i = 1; i <= na; ++i)
  {
    double c[3];
    for (int j = 1; j <= 3; ++j)
    {
      const int    iu = across_v ? i : j, iv = across_v ? j : i;
      const double w  = S->Weight(iu, iv);
      c[j - 1]        = w * (n.Dot(gp_Vec(S->Pole(iu, iv).XYZ())) - d);
      scale           = std::max(scale, std::abs(c[j - 1]));
    }
    rows(i) = gp_Pnt(c[0], c[1], c[2]);
  }
  if (scale < 1e-12)
    return false;
  NCollection_Array1<double> knots(1, across_v ? S->NbUKnots() : S->NbVKnots());
  NCollection_Array1<int>    mults(1, knots.Length());
  if (across_v)
  {
    S->UKnots(knots);
    S->UMultiplicities(mults);
  }
  else
  {
    S->VKnots(knots);
    S->VMultiplicities(mults);
  }
  const int                         deg = across_v ? S->UDegree() : S->VDegree();
  const occ::handle<Geom_BSplineCurve> A = new Geom_BSplineCurve(rows, knots, mults, deg, across_v ? S->IsUPeriodic() : S->IsVPeriodic());
  double u0 = 0, u1 = 0, v0 = 0, v1 = 0;
  BRepTools::UVBounds(f, u0, u1, v0, v1);
  const double s0 = across_v ? u0 : v0, s1 = across_v ? u1 : v1;
  const double k0 = across_v ? S->VKnot(1) : S->UKnot(1), k1 = across_v ? S->VKnot(2) : S->UKnot(2);
  const double ta = ((across_v ? v0 : u0) - k0) / (k1 - k0), tb = ((across_v ? v1 : u1) - k0) / (k1 - k0);
  // (A side of the face in the plane all along (a round tangent to the face it runs on): the root there everywhere,
  // that side a section of its own (below); the quadratic's other root alone.)
  bool side0 = true, side1 = true;
  for (int i = 1; i <= na; ++i)
  {
    side0 = side0 && std::abs(rows(i).X()) <= 1e-9 * scale;
    side1 = side1 && std::abs(rows(i).Z()) <= 1e-9 * scale;
  }
  if (side0 && side1)
    return false;
  // The quadratic's real roots at `s` (one where it is linear).
  auto roots = [&](double s) {
    const gp_Pnt        c = A->Value(s);
    const double        p = c.X() - 2 * c.Y() + c.Z(), q = 2 * (c.Y() - c.X()), r = c.X();
    std::vector<double> t;
    if (side0 || side1)
    {
      // (a (1-t)^2 + 2b t(1-t) + c t^2 with a = 0: t (2b (1-t) + c t); with c = 0: (1-t)(a (1-t) + 2b t).)
      const double den = side0 ? 2 * c.Y() - c.Z() : c.X() - 2 * c.Y();
      // (Not the side again: a double root there where the face is tangent to the plane along it.)
      if (std::abs(den) > 1e-12 * scale)
        if (const double o = side0 ? 2 * c.Y() / den : c.X() / den; std::abs(o - (side0 ? 0.0 : 1.0)) > 1e-9)
          t.push_back(o);
      return t;
    }
    if (std::abs(p) <= 1e-12 * scale)
    {
      if (std::abs(q) > 1e-12 * scale)
        t.push_back(-r / q);
      return t;
    }
    const double disc = q * q - 4 * p * r;
    if (disc < 0)
      return t;
    // (The root away from cancellation, then the other from their product.)
    const double big = -0.5 * (q + (q < 0 ? -1 : 1) * std::sqrt(disc));
    t.push_back(big / p);
    if (std::abs(big) > 1e-300)
      t.push_back(r / big);
    return t;
  };
  const double slack = 1e-9 * (tb - ta);
  // (Within the plane face's parameter box too, as OCCT's sections are.)
  double pu0 = 0, pu1 = 0, pv0 = 0, pv1 = 0;
  BRepTools::UVBounds(p_first ? fa : fb, pu0, pu1, pv0, pv1);
  const double pe = 1e-9 * std::max(pu1 - pu0, pv1 - pv0);
  auto point = [&](double sx, double t) {
    const double w = k0 + (k1 - k0) * t;
    return across_v ? S->Value(sx, w) : S->Value(w, sx);
  };
  auto on_plane = [&](const gp_Pnt& x) {
    double pu = 0, pv = 0;
    ElSLib::Parameters(P, x, pu, pv);
    return pu >= pu0 - pe && pu <= pu1 + pe && pv >= pv0 - pe && pv <= pv1 + pe;
  };
  auto in_range = [&](double s) {
    int n = 0;
    for (const double t : roots(s))
      n += t >= ta - slack && t <= tb + slack && on_plane(point(s, std::clamp(t, ta, tb)));
    return n;
  };
  // Where an arc lies in the plane (a round's end on the face it starts from, at a knot or the face's bound): that arc,
  // the section there; the samples step around it.
  auto flat_at = [&](double sx) {
    const gp_Pnt c = A->Value(sx);
    return std::max({std::abs(c.X()), std::abs(c.Y()), std::abs(c.Z())}) <= 1e-9 * scale;
  };
  std::vector<double> flats;
  for (int i = 1; i <= knots.Length(); ++i)
    if (knots(i) >= s0 - 1e-12 && knots(i) <= s1 + 1e-12 && flat_at(knots(i)))
      flats.push_back(std::clamp(knots(i), s0, s1));
  for (const double sx : {s0, s1})
    if (flat_at(sx) && std::find_if(flats.begin(), flats.end(), [&](double f) { return std::abs(f - sx) <= 1e-12; }) == flats.end())
      flats.push_back(sx);
  auto near_flat = [&](double sx) { return std::any_of(flats.begin(), flats.end(), [&](double f) { return std::abs(sx - f) <= 1e-9 * (s1 - s0); }); };
  // (Samples close enough for the plane face too: four across its width, its area over its box's diagonal (a slot's
  // end face, 0.3 mm wide, turned in its plane, across a ring's 68 mm round), up to 4096; else OCCT's.)
  double along = 0;
  for (int i = 1; i <= 64; ++i)
    along += point(s0 + (s1 - s0) * (i - 1) / 64, 0.5 * (ta + tb)).Distance(point(s0 + (s1 - s0) * i / 64, 0.5 * (ta + tb)));
  GProp_GProps area;
  BRepGProp::SurfaceProperties(p_first ? fa : fb, area);
  const double narrow = std::min({pu1 - pu0, pv1 - pv0, area.Mass() / std::hypot(pu1 - pu0, pv1 - pv0)});
  if (!(narrow > 0) || 4 * along / narrow > 4096)
    return false;
  const int m = std::max({64, 16 * (knots.Length() - 1), static_cast<int>(std::ceil(4 * along / narrow))});
  auto g = [&](double side, double sx) {
    const gp_Pnt c = A->Value(sx);
    return (1 - side) * (1 - side) * c.X() + 2 * side * (1 - side) * c.Y() + side * side * c.Z();
  };
  auto in_t = [&](double sx) {
    int n = 0;
    for (const double t : roots(sx))
      n += t >= ta - slack && t <= tb + slack;
    return n;
  };
  // (A step in which the plane crosses a side of the face (not one lying in it) with its roots in the range as many at
  // both ends: a run shorter than the step (the plane across a narrow round); unless an arc lying in the plane is in
  // the step (c2-tpd-fillet-variable's rounds cut at their ends' arcs).)
  auto crosses_unseen = [&](double a, double b) {
    if (near_flat(a) || near_flat(b) || std::any_of(flats.begin(), flats.end(), [&](double f) { return f >= a && f <= b; }))
      return false;
    int crossed = 0;
    for (const double side : {ta, tb})
      crossed += !((side == ta && side0) || (side == tb && side1)) && (g(side, a) < 0) != (g(side, b) < 0);
    return crossed > 0 && in_t(a) == in_t(b);
  };
  // The samples: m steps, those such a crossing is in cut in 64, twice at most.
  std::vector<double> ss(m + 1);
  for (int i = 0; i <= m; ++i)
    ss[(size_t)i] = s0 + (s1 - s0) * i / m;
  for (int pass = 0; pass < 2; ++pass)
  {
    std::vector<double> finer{ss[0]};
    for (size_t i = 1; i < ss.size(); ++i)
    {
      if (crosses_unseen(ss[i - 1], ss[i]))
        for (int q = 1; q < 64; ++q)
          finer.push_back(ss[i - 1] + (ss[i] - ss[i - 1]) * q / 64);
      finer.push_back(ss[i]);
    }
    ss.swap(finer);
  }
  // (Never two roots in the range: no branch folds back or crosses another inside the face (OCCT's then).)
  for (const double sx : ss)
    if (!near_flat(sx) && in_range(sx) > 1)
      return false;
  // The runs with one root in the range, their ends bisected where it crosses ta or tb.
  auto edge = [&](double a, double b) {
    const bool ia = in_range(a) == 1;
    for (int it = 0; it < 80 && b - a > 1e-14 * (1 + std::abs(s0) + std::abs(s1)); ++it)
    {
      const double mid = 0.5 * (a + b);
      ((in_range(mid) == 1) == ia ? a : b) = mid;
    }
    return ia ? a : b;
  };
  std::vector<std::pair<double, double>> runs;
  double start = s0;
  bool   in    = in_range(s0) == 1;
  for (size_t i = 1; i < ss.size(); ++i)
  {
    const double s = ss[i], prev = ss[i - 1];
    if ((in_range(s) == 1) == in)
      continue;
    const double at = edge(prev, s);
    if (in)
      runs.emplace_back(start, at);
    start = at;
    in    = !in;
  }
  if (in)
    runs.emplace_back(start, s1);
  // (A run shorter than the samples' step (a plane nearly along the arcs crosses the face within one: c2-rings-loft's
  // slots across its ring's 68 mm round, 35 um of it): where the plane crosses a side of the face inside the plane
  // face's box a run ends, and a step whose roots in the range are as many at both ends crosses no side; else OCCT's.)
  // (Nor a fold between two samples (the plane all but touching the arcs: its section a cap about where two roots
  // meet, their branch steep there) where the two roots at the sample that has them span part of the range.)
  for (size_t i = 1; i < ss.size() && !side0 && !side1; ++i)
  {
    const double a = ss[i - 1], b = ss[i];
    if (near_flat(a) || near_flat(b))
      continue;
    const std::vector<double> ra = roots(a), rb = roots(b);
    if ((ra.size() == 2) == (rb.size() == 2))
      continue;
    const std::vector<double>& r = ra.size() == 2 ? ra : rb;
    if (std::max(r[0], r[1]) >= ta - slack && std::min(r[0], r[1]) <= tb + slack)
      return false;
  }
  for (size_t i = 1; i < ss.size(); ++i)
    if (crosses_unseen(ss[i - 1], ss[i]))
      return false;
  for (const double side : {ta, tb})
  {
    if ((side == ta && side0) || (side == tb && side1))
      continue;
    for (size_t i = 1; i < ss.size(); ++i)
    {
      double a = ss[i - 1], b = ss[i];
      const double ga = g(side, a), gb = g(side, b);
      if ((ga < 0) == (gb < 0) || near_flat(a) || near_flat(b) || std::any_of(flats.begin(), flats.end(), [&](double f) { return f >= a && f <= b; }))
        continue;
      for (int it = 0; it < 80 && b - a > 1e-14 * (1 + std::abs(s0) + std::abs(s1)); ++it)
      {
        const double mid = 0.5 * (a + b);
        ((g(side, mid) < 0) == (ga < 0) ? a : b) = mid;
      }
      const double at = 0.5 * (a + b);
      if (on_plane(point(at, side)) && std::none_of(runs.begin(), runs.end(), [&](const auto& r) { return std::abs(r.first - at) <= 1e-9 * (s1 - s0) || std::abs(r.second - at) <= 1e-9 * (s1 - s0); }))
        return false;
    }
  }
  std::vector<IntTools_Curve> found;
  // An iso curve of the face lying in the plane (`along_s`: at the across parameter `fixed`; else at `s` = `fixed`),
  // from `a` to `b` of its own parameter: the face's own curve there, exact, its curve on the plane projected.
  auto iso = [&](bool along_s, double fixed, double a, double b) {
    const bool                    by_u = along_s == across_v;
    const occ::handle<Geom_Curve> c3   = new Geom_TrimmedCurve(by_u ? S->VIso(fixed) : S->UIso(fixed), a, b);
    const occ::handle<Geom2d_Curve> on_s = by_u ? occ::handle<Geom2d_Curve>(new Geom2d_Line(gp_Pnt2d(0, fixed), gp_Dir2d(1, 0))) : occ::handle<Geom2d_Curve>(new Geom2d_Line(gp_Pnt2d(fixed, 0), gp_Dir2d(0, 1)));
    const occ::handle<Geom2d_Curve> on_p = GeomProjLib::Curve2d(c3, a, b, p_first ? pa : pb);
    if (on_p.IsNull())
      return false;
    found.emplace_back(c3, p_first ? on_p : on_s, p_first ? on_s : on_p, Precision::Confusion());
    return true;
  };
  // That side, where the face has it, within the plane face's box.
  for (const int side : {0, 1})
  {
    if (!(side == 0 ? side0 : side1) || std::abs((side == 0 ? ta : tb) - side) > slack)
      continue;
    auto inside = [&](double sx) { return on_plane(point(sx, side)); };
    auto cut = [&](double a, double b) {
      const bool ia = inside(a);
      for (int it = 0; it < 80 && b - a > 1e-14 * (1 + std::abs(s0) + std::abs(s1)); ++it)
      {
        const double mid = 0.5 * (a + b);
        (inside(mid) == ia ? a : b) = mid;
      }
      return ia ? a : b;
    };
    std::vector<std::pair<double, double>> along;
    double start = s0;
    bool   in    = inside(s0);
    for (int i = 1; i <= m; ++i)
    {
      const double sx = s0 + (s1 - s0) * i / m, prev = s0 + (s1 - s0) * (i - 1) / m;
      if (inside(sx) == in)
        continue;
      const double at_cut = cut(prev, sx);
      if (in)
        along.emplace_back(start, at_cut);
      start = at_cut;
      in    = !in;
    }
    if (in)
      along.emplace_back(start, s1);
    for (const auto& [a, b] : along)
    {
      if (b - a <= 1e-9 * (s1 - s0))
        continue;
      if (!iso(true, k0 + (k1 - k0) * side, a, b))
        return false;
    }
  }
  for (const double sx : flats)
  {
    // (Its runs within the plane face's box.)
    auto inside = [&](double t) { return on_plane(point(sx, t)); };
    auto cut = [&](double a, double b) {
      const bool ia = inside(a);
      for (int it = 0; it < 80 && b - a > 1e-14; ++it)
      {
        const double mid = 0.5 * (a + b);
        (inside(mid) == ia ? a : b) = mid;
      }
      return ia ? a : b;
    };
    double start = ta;
    bool   in    = inside(ta);
    std::vector<std::pair<double, double>> arcs;
    for (int i = 1; i <= 64; ++i)
    {
      const double t = ta + (tb - ta) * i / 64, prev = ta + (tb - ta) * (i - 1) / 64;
      if (inside(t) == in)
        continue;
      const double at_cut = cut(prev, t);
      if (in)
        arcs.emplace_back(start, at_cut);
      start = at_cut;
      in    = !in;
    }
    if (in)
      arcs.emplace_back(start, tb);
    for (const auto& [a, b] : arcs)
      if (b - a > 1e-9 * (tb - ta) && !iso(false, sx, k0 + (k1 - k0) * a, k0 + (k1 - k0) * b))
        return false;
  }
  for (const auto& [a, b] : runs)
  {
    if (b - a <= 1e-9 * (s1 - s0))
      continue;
    // (The root in the range, or nearest it at the run's ends.)
    auto at = [&](double s, gp_Pnt& x, gp_Pnt2d& g, gp_Pnt2d& c) {
      double best = 0, gap = RealLast();
      for (const double t : roots(s))
      {
        const double off = t < ta ? ta - t : t > tb ? t - tb : 0.0;
        if (off < gap)
          gap = off, best = t;
      }
      if (gap > 1e-6 * (tb - ta))
        return false;
      const double w  = k0 + (k1 - k0) * std::clamp(best, ta, tb);
      const double su = across_v ? s : w, sv = across_v ? w : s;
      x               = S->Value(su, sv);
      double pu = 0, pv = 0;
      ElSLib::Parameters(P, x, pu, pv);
      const gp_Pnt2d on_s(su, sv), on_p(pu, pv);
      g = p_first ? on_p : on_s;
      c = p_first ? on_s : on_p;
      return true;
    };
    IntTools_Curve ic;
    if (!interpolated(at, a, b, 8, ic))
      return false;
    found.push_back(ic);
  }
  out.insert(out.end(), found.begin(), found.end());
  return true;
}

// A section given point by point, as interpolated()'s, fitted by least squares instead: B-splines of degree 5 over
// spans of equal length along the section (its chords through the points), one solve for the curve and both its
// curves on the faces, its ends on the section's, the spans doubled from 1 until the points halfway between those
// fitted to are within 1e-8 too (the curves on the faces' misses times `ka` and `kb`; up to 64 spans). Where the
// curve on face `side` (0 or 1) crosses one of `lines` (u, then v: the B-spline face's knots of little continuity, the
// section's kinks) a piece ends and the next one starts there. A few spans, as OCCT's approximation gives, where
// interpolation carries one a point (the Boolean's work on a curve grows with its spans). False where it can't.
static bool fitted(const std::function<bool(double, gp_Pnt&, gp_Pnt2d&, gp_Pnt2d&)>& at, double t0, double t1, IntTools_Curve& out, double ka, double kb, const std::vector<std::pair<int, double>>& lines = {}, int side = 1)
{
  static constexpr int p = 5;
  // (Well inside the section's 1e-7 tolerance: at 1e-7 a later forced SameParameter (a blend's face refaced,
  // c2-hunting-knife's Fillet 2) fitted the edges' curves on the faces again, and their faces' integrals then changed
  // under a mirror: its Mirror 1 kept its halves apart, 31 faces for live's 22.)
  const double  tol = 1e-8;
  using Row         = std::array<double, 7>;
  auto near_turn    = [](double x, double to) { return x + 2 * M_PI * std::round((to - x) / (2 * M_PI)); };
  auto eval         = [&](double t, const Row* before, Row& r) {
    gp_Pnt   x;
    gp_Pnt2d a, b;
    if (!at(t, x, a, b))
      return false;
    r = {x.X(), x.Y(), x.Z(), before ? near_turn(a.X(), (*before)[3]) : a.X(), a.Y(), before ? near_turn(b.X(), (*before)[5]) : b.X(), b.Y()};
    return true;
  };
  // The basis functions not nought at `t` over `s` equal spans of [0, hi]: the first one's index, their values.
  auto basis = [&](int s, double hi, double t, double* nb) {
    const double h    = hi / s;
    const int    j    = std::clamp(int(t / h), 0, s - 1);
    auto         knot = [&](int i) { return h * std::clamp(i - p, 0, s); };
    double       left[p + 1], right[p + 1];
    nb[0] = 1;
    for (int d = 1; d <= p; ++d)
    {
      left[d]      = t - knot(j + p + 1 - d);
      right[d]     = knot(j + p + d) - t;
      double saved = 0;
      for (int r = 0; r < d; ++r)
      {
        const double tmp = nb[r] / (right[r + 1] + left[d - r]);
        nb[r]            = saved + right[r + 1] * tmp;
        saved            = left[d - r] * tmp;
      }
      nb[d] = saved;
    }
    return j;
  };
  struct Piece
  {
    std::vector<Row> poles;
    int              s   = 1;
    double           len = 0, err = 0;
  };
  // One piece from `ta` to `tb`, its first point turned as `before`.
  auto piece = [&](double ta, double tb, const Row* before, Piece& pc) {
    int              s = 1, g = (p + 1) * s;
    double           was = 0;
    std::vector<Row> pts(g + 1), mids(g);
    for (int k = 0; k <= g; ++k)
      if (!eval(ta + (tb - ta) * k / g, k ? &pts[k - 1] : before, pts[k]))
        return false;
    for (;;)
    {
      for (int k = 0; k < g; ++k)
        if (!eval(ta + (tb - ta) * (k + 0.5) / g, &pts[k], mids[k]))
          return false;
      // The section's own length along it its parameter: the curve as smooth as the section, whatever `t`'s steps.
      std::vector<double> tau(2 * g + 1, 0.0);
      for (int k = 1; k <= 2 * g; ++k)
      {
        const Row& u = k % 2 ? pts[k / 2] : mids[k / 2 - 1];
        const Row& v = k % 2 ? mids[k / 2] : pts[k / 2];
        tau[k]       = tau[k - 1] + std::hypot(v[0] - u[0], v[1] - u[1], v[2] - u[2]);
      }
      const double hi = tau[2 * g];
      if (!(hi > 0))
        return false;
      // Normal equations for the poles but the two end ones (the piece's ends), dense: at most 67 unknowns.
      const int           n = s + p, nf = n - 2;
      std::vector<double> A(nf * nf, 0.0), B(nf * 7, 0.0);
      double              nb[p + 1];
      for (int k = 0; k <= g; ++k)
      {
        const int j = basis(s, hi, tau[2 * k], nb);
        Row       r = pts[k];
        for (int i = 0; i <= p; ++i)
          for (int c = 0; c < 7; ++c)
            r[c] -= (j + i == 0 ? nb[i] * pts[0][c] : 0) + (j + i == n - 1 ? nb[i] * pts[g][c] : 0);
        for (int i = 0; i <= p; ++i)
        {
          const int fi = j + i - 1;
          if (fi < 0 || fi >= nf)
            continue;
          for (int c = 0; c < 7; ++c)
            B[fi * 7 + c] += nb[i] * r[c];
          for (int q = 0; q <= p; ++q)
          {
            const int fq = j + q - 1;
            if (fq >= 0 && fq < nf)
              A[fi * nf + fq] += nb[i] * nb[q];
          }
        }
      }
      // Cholesky, then the two triangular solves for all seven coordinates.
      for (int i = 0; i < nf; ++i)
        for (int q = 0; q <= i; ++q)
        {
          double v = A[i * nf + q];
          for (int r = 0; r < q; ++r)
            v -= A[i * nf + r] * A[q * nf + r];
          if (q < i)
            A[i * nf + q] = v / A[q * nf + q];
          else if (v > 1e-300)
            A[i * nf + i] = std::sqrt(v);
          else
            return false;
        }
      for (int c = 0; c < 7; ++c)
      {
        for (int i = 0; i < nf; ++i)
        {
          double v = B[i * 7 + c];
          for (int r = 0; r < i; ++r)
            v -= A[i * nf + r] * B[r * 7 + c];
          B[i * 7 + c] = v / A[i * nf + i];
        }
        for (int i = nf - 1; i >= 0; --i)
        {
          double v = B[i * 7 + c];
          for (int r = i + 1; r < nf; ++r)
            v -= A[r * nf + i] * B[r * 7 + c];
          B[i * 7 + c] = v / A[i * nf + i];
        }
      }
      pc.poles.assign(n, Row{});
      pc.poles[0]     = pts[0];
      pc.poles[n - 1] = pts[g];
      for (int i = 0; i < nf; ++i)
        for (int c = 0; c < 7; ++c)
          pc.poles[i + 1][c] = B[i * 7 + c];
      double err   = 0;
      auto   check = [&](double t, const Row& r) {
        const int j = basis(s, hi, t, nb);
        Row       v{};
        for (int i = 0; i <= p; ++i)
          for (int c = 0; c < 7; ++c)
            v[c] += nb[i] * pc.poles[j + i][c];
        err = std::max({err, std::hypot(v[0] - r[0], v[1] - r[1], v[2] - r[2]), ka * std::hypot(v[3] - r[3], v[4] - r[4]), kb * std::hypot(v[5] - r[5], v[6] - r[6])});
      };
      for (int k = 0; k < g; ++k)
      {
        check(tau[2 * k], pts[k]);
        check(tau[2 * k + 1], mids[k]);
      }
      if (err <= tol)
      {
        pc.s = s, pc.len = hi, pc.err = err;
        return true;
      }
      // (Smooth points come within a third or less a doubling from 8 spans on; a kink's don't.)
      if (s == 64 || (s >= 8 && err > was / 3))
        return false;
      was = err;
      std::vector<Row> finer(2 * g + 1);
      for (int k = 0; k < g; ++k)
        finer[2 * k] = pts[k], finer[2 * k + 1] = mids[k];
      finer[2 * g] = pts[g];
      pts.swap(finer);
      s *= 2;
      g *= 2;
      mids.assign(g, Row{});
    }
  };
  // The pieces' ends: where the curve on face `side` crosses a line, found on 64 steps then halving.
  std::vector<double> cuts{t0};
  if (!lines.empty())
  {
    const int col = side ? 5 : 3, n = 64;
    Row       prev, r;
    if (!eval(t0, nullptr, prev))
      return false;
    for (int k = 1; k <= n; ++k)
    {
      const double ta = t0 + (t1 - t0) * (k - 1) / n, tb = t0 + (t1 - t0) * k / n;
      if (!eval(tb, &prev, r))
        return false;
      std::vector<double> here;
      for (const auto& [d, v] : lines)
      {
        if ((prev[col + d] - v) * (r[col + d] - v) >= 0)
          continue;
        double a = ta, b = tb;
        for (int it = 0; it < 40; ++it)
        {
          Row m;
          if (!eval(0.5 * (a + b), &prev, m))
            return false;
          ((m[col + d] - v) * (prev[col + d] - v) > 0 ? a : b) = 0.5 * (a + b);
        }
        here.push_back(0.5 * (a + b));
      }
      std::sort(here.begin(), here.end());
      for (const double t : here)
        if (t - cuts.back() > 1e-6 * (t1 - t0) && t1 - t > 1e-6 * (t1 - t0))
          cuts.push_back(t);
      prev = r;
    }
  }
  cuts.push_back(t1);
  std::vector<Piece> pieces(cuts.size() - 1);
  for (size_t i = 0; i < pieces.size(); ++i)
    if (!piece(cuts[i], cuts[i + 1], i ? &pieces[i - 1].poles.back() : nullptr, pieces[i]))
      return false;
  // The pieces joined: their shared ends one pole, a knot of multiplicity p there.
  int nk = 1, np = 1;
  for (const Piece& pc : pieces)
    nk += pc.s, np += pc.s + p - 1;
  NCollection_Array1<gp_Pnt>   p3(1, np);
  NCollection_Array1<gp_Pnt2d> pa(1, np), pb(1, np);
  NCollection_Array1<double>   knots(1, nk);
  NCollection_Array1<int>      mults(1, nk);
  int                          ip = 1, ik = 1;
  double                       base = 0, err = 0;
  knots(1) = 0, mults(1) = p + 1;
  for (size_t i = 0; i < pieces.size(); ++i)
  {
    const Piece& pc = pieces[i];
    for (size_t q = i ? 1 : 0; q < pc.poles.size(); ++q, ++ip)
    {
      const Row& r = pc.poles[q];
      p3(ip)       = gp_Pnt(r[0], r[1], r[2]);
      pa(ip)       = gp_Pnt2d(r[3], r[4]);
      pb(ip)       = gp_Pnt2d(r[5], r[6]);
    }
    for (int q = 1; q <= pc.s; ++q)
    {
      ++ik;
      knots(ik) = q == pc.s ? base + pc.len : base + pc.len * q / pc.s;
      mults(ik) = q < pc.s ? 1 : i + 1 < pieces.size() ? p : p + 1;
    }
    base += pc.len;
    err = std::max(err, pc.err);
  }
  out = IntTools_Curve(new Geom_BSplineCurve(p3, knots, mults, p), new Geom2d_BSplineCurve(pa, knots, mults, p), new Geom2d_BSplineCurve(pb, knots, mults, p), std::max(Precision::Confusion(), err));
  return true;
}

// fitted() without cuts first (the face's knots of little continuity are mostly smooth joins), then cut at its C0 knots,
// then at its C1 ones too (`lines`: the direction plus 2 where a knot is C0).
static bool fitted_section(const std::function<bool(double, gp_Pnt&, gp_Pnt2d&, gp_Pnt2d&)>& at, double t0, double t1, IntTools_Curve& out, double ka, double kb, const std::vector<std::pair<int, double>>& lines, int side)
{
  if (fitted(at, t0, t1, out, ka, kb, {}, side))
    return true;
  std::vector<std::pair<int, double>> corners, all;
  for (const auto& [d, v] : lines)
  {
    if (d >= 2)
      corners.emplace_back(d - 2, v);
    all.emplace_back(d % 2, v);
  }
  return (!corners.empty() && fitted(at, t0, t1, out, ka, kb, corners, side)) || (all.size() > corners.size() && fitted(at, t0, t1, out, ka, kb, all, side));
}

// A plane, a cylinder or a cone against a B-spline face (not a pair plane_tube_sections takes): the zero set of the analytic
// surface's signed distance over the B-spline face's parameter box (a hair wider, as OCCT's). Its poles all on one
// side of the plane, or all inside the cylinder: none. Else the distance on a grid of four cells a knot span each way
// (8 to 256 a way), its sign changes along the cells' sides found exactly and joined cell by cell (a saddle by the
// cell's middle), each chain of them a section: a curve fitted through them the guide, each point of it brought onto
// the analytic surface by Newton's steps along the distance's gradient, fitted (fitted_section, within 1e-8) over the
// stretches inside the analytic face's box a tenth wider each way. c2-rings-loft's pattern cut and
// c2-tpd-fillet-variable's fillet tools: 0.3-2.5 ms a pair where OCCT's marching took 4-10 (c2-config-parts-nuts' thread
// against its chamfer cones: 15-25). False where a side's or a
// cell's distances leave room for zeros they don't show (a tangency, a loop inside a cell): OCCT's then.
static bool analytic_freeform_sections(const TopoDS_Face& fa, const TopoDS_Face& fb, std::vector<IntTools_Curve>& out)
{
  static const bool debug = std::getenv("NOSHAPE_FREE_DEBUG") != nullptr;
  const auto        t_in  = std::chrono::steady_clock::now();
  auto              ms    = [&] { return std::chrono::duration<double, std::milli>(std::chrono::steady_clock::now() - t_in).count(); };
  auto              why   = [&](int k) {
    if (debug)
      std::fprintf(stderr, "free sections: declined %d after %.2f ms\n", k, ms());
    return false;
  };
  static const bool off = (std::getenv("NOSHAPE_FREE_SECTIONS") != nullptr && std::string(std::getenv("NOSHAPE_FREE_SECTIONS")) == "0")
                          || (std::getenv("NOSHAPE_OWN_SECTIONS") != nullptr && std::string(std::getenv("NOSHAPE_OWN_SECTIONS")) == "0");
  if (off)
    return why(1);
  const BRepAdaptor_Surface ka(fa, false), kb(fb, false);
  // (A cylinder's sections with c2-rings-loft's loft, taken so, left its pattern cut non-manifold: planes and cones only
  // for now.)
  const auto                analytic = [](GeomAbs_SurfaceType t) { return t == GeomAbs_Plane || t == GeomAbs_Cone; };
  if (analytic(ka.GetType()) == analytic(kb.GetType()))
    return why(2);
  const bool                 p_first = analytic(ka.GetType());
  const BRepAdaptor_Surface& K       = p_first ? ka : kb;
  const TopoDS_Face&         ff      = p_first ? fb : fa;
  const TopoDS_Face&         fp      = p_first ? fa : fb;
  occ::handle<Geom_Surface>  base    = BRep_Tool::Surface(ff);
  while (const occ::handle<Geom_RectangularTrimmedSurface> t = occ::down_cast<Geom_RectangularTrimmedSurface>(base))
    base = t->BasisSurface();
  const occ::handle<Geom_BSplineSurface> S = occ::down_cast<Geom_BSplineSurface>(base);
  if (S.IsNull())
    return why(3);
  // The analytic surface's signed distance, its gradient, and a point's parameters on it.
  // (A cone's: its distance across its line in the plane through the axis, (rho - r(h)) cos a, nothing on the other
  // nappe (rho = r(h) < 0 has no point).)
  const bool        plane = K.GetType() == GeomAbs_Plane, cone = K.GetType() == GeomAbs_Cone;
  const gp_Pln      P     = plane ? K.Plane() : gp_Pln();
  const gp_Cylinder Y     = plane || cone ? gp_Cylinder() : K.Cylinder();
  const gp_Cone     C     = cone ? K.Cone() : gp_Cone();
  const gp_Ax1      axis  = cone ? C.Axis() : Y.Axis();
  const gp_XYZ      n = P.Axis().Direction().XYZ(), o = axis.Location().XYZ(), ax = axis.Direction().XYZ();
  const double      d = n.Dot(P.Location().XYZ()), r = cone ? C.RefRadius() : Y.Radius();
  const double      cos_a = cone ? std::cos(C.SemiAngle()) : 1, sin_a = cone ? std::sin(C.SemiAngle()) : 0;
  auto              off_axis = [&](const gp_XYZ& x) {
    const gp_XYZ w = x - o;
    return w - ax * ax.Dot(w);
  };
  auto dist = [&](const gp_XYZ& x) {
    if (plane)
      return n.Dot(x) - d;
    const double rho = off_axis(x).Modulus();
    return cone ? rho * cos_a - (r * cos_a + ax.Dot(x - o) * sin_a) : rho - r;
  };
  auto grad = [&](const gp_XYZ& x) -> gp_XYZ {
    if (plane)
      return n;
    const gp_XYZ q = off_axis(x);
    const double m = q.Modulus();
    return m > 0 ? q / m * cos_a - ax * sin_a : gp_XYZ(0, 0, 0);
  };
  auto params_on = [&](const gp_Pnt& x, double& pu, double& pv) {
    if (plane)
      ElSLib::Parameters(P, x, pu, pv);
    else if (cone)
      ElSLib::Parameters(C, x, pu, pv);
    else
      ElSLib::Parameters(Y, x, pu, pv);
  };
  // (A B-spline lies within its poles' hull: all on one side of the plane, or all inside the cylinder (the hull's
  // farthest from the axis is a pole), no section.)
  double lo = std::numeric_limits<double>::max(), hi = -lo, size = 0;
  for (int i = 1; i <= S->NbUPoles(); ++i)
    for (int j = 1; j <= S->NbVPoles(); ++j)
    {
      const double g = dist(S->Pole(i, j).XYZ());
      lo = std::min(lo, g), hi = std::max(hi, g), size = std::max(size, S->Pole(i, j).XYZ().Modulus());
    }
  if ((plane && lo > 0) || hi < 0)
  {
    if (debug)
      std::fprintf(stderr, "free sections: none by its poles\n");
    return true;
  }
  double u0, u1, v0, v1, su0, su1, sv0, sv1;
  BRepTools::UVBounds(ff, u0, u1, v0, v1);
  S->Bounds(su0, su1, sv0, sv1);
  {
    const double hair = 2 * std::max(BRep_Tool::MaxTolerance(fa, TopAbs_EDGE), BRep_Tool::MaxTolerance(fb, TopAbs_EDGE));
    u0 = std::max(u0 - hair, su0), u1 = std::min(u1 + hair, su1), v0 = std::max(v0 - hair, sv0), v1 = std::min(v1 + hair, sv1);
  }
  if (!(u1 > u0) || !(v1 > v0))
    return why(2);
  // The grid: four cells a knot span (8 to 256 a way), eight or sixteen where four leave room for zeros.
  auto params = [](const NCollection_Array1<double>& knots, double a, double b, int per, std::vector<double>& at) {
    at.push_back(a);
    for (int k = knots.Lower(); k < knots.Upper(); ++k)
    {
      const double k0 = std::max(a, knots(k)), k1 = std::min(b, knots(k + 1));
      if (!(k1 > k0))
        continue;
      for (int q = 1; q <= per; ++q)
        at.push_back(k0 + (k1 - k0) * q / per);
    }
    if (at.back() < b)
      at.push_back(b);
    while (at.size() < 9)
    {
      std::vector<double> twice{at[0]};
      for (size_t k = 1; k < at.size(); ++k)
        twice.push_back(0.5 * (at[k - 1] + at[k])), twice.push_back(at[k]);
      at = std::move(twice);
    }
  };
  const double        scale = std::max(size, 1e-3);
  auto                f     = [&](double u, double v) { return dist(S->Value(u, v).XYZ()); };
  std::vector<double> us, vs, F;
  int                 nu = 0, nv = 0;
  auto                at_ij = [&](int i, int j) -> double& { return F[(size_t)i * nv + j]; };
  // (Room for zeros the grid doesn't show: the distance's second derivative along each way at each node (from its
  // neighbours, steps unequal) four times over, a quadratic along a side without a sign change reaching nought
  // between its ends, or one over a cell without one dipping through its corners' mean at its middle: a tangency or a
  // loop the cells miss.)
  auto bend = [&](int i, int j, bool along_u) {
    const std::vector<double>& t = along_u ? us : vs;
    const int                  k = along_u ? i : j, m = along_u ? nu : nv;
    double                     b = 0;
    for (int c = std::max(k - 1, 1); c <= std::min(k + 1, m - 2); ++c)
    {
      const double h1 = t[(size_t)c] - t[(size_t)c - 1], h2 = t[(size_t)c + 1] - t[(size_t)c];
      const double f0 = along_u ? at_ij(c - 1, j) : at_ij(i, c - 1), f1 = along_u ? at_ij(c, j) : at_ij(i, c), f2 = along_u ? at_ij(c + 1, j) : at_ij(i, c + 1);
      b = std::max(b, std::abs(2 * ((f2 - f1) / h2 - (f1 - f0) / h1) / (h1 + h2)));
    }
    return 4 * b;
  };
  auto room = [&]() {
    for (int i = 0; i < nu; ++i)
      for (int j = 0; j < nv; ++j)
        for (const bool along_u : {true, false})
        {
          const int i2 = along_u ? i + 1 : i, j2 = along_u ? j : j + 1;
          if (i2 >= nu || j2 >= nv || (at_ij(i, j) >= 0) != (at_ij(i2, j2) >= 0))
            continue;
          const double h = along_u ? us[(size_t)i2] - us[(size_t)i] : vs[(size_t)j2] - vs[(size_t)j];
          const double c = std::max(bend(i, j, along_u), bend(i2, j2, along_u));
          const double r = std::sqrt(std::abs(at_ij(i, j))) + std::sqrt(std::abs(at_ij(i2, j2)));
          if (c * h * h / 2 >= r * r)
            return true;
        }
    for (int i = 0; i + 1 < nu; ++i)
      for (int j = 0; j + 1 < nv; ++j)
      {
        const double c[4] = {at_ij(i, j), at_ij(i + 1, j), at_ij(i + 1, j + 1), at_ij(i, j + 1)};
        const bool   pos  = c[0] >= 0;
        if ((c[1] >= 0) != pos || (c[2] >= 0) != pos || (c[3] >= 0) != pos)
          continue;
        const double hu = us[(size_t)i + 1] - us[(size_t)i], hv = vs[(size_t)j + 1] - vs[(size_t)j];
        double       cu = 0, cv = 0;
        for (int a = i; a <= i + 1; ++a)
          for (int b = j; b <= j + 1; ++b)
            cu = std::max(cu, bend(a, b, true)), cv = std::max(cv, bend(a, b, false));
        if ((cu * hu * hu + cv * hv * hv) / 8 >= 0.25 * std::abs(c[0] + c[1] + c[2] + c[3]))
          return true;
      }
    return false;
  };
  bool open = true;
  for (int per = 4; per <= 16 && open; per *= 2)
  {
    us.clear(), vs.clear();
    params(S->UKnots(), u0, u1, per, us);
    params(S->VKnots(), v0, v1, per, vs);
    nu = static_cast<int>(us.size()), nv = static_cast<int>(vs.size());
    if (nu > 257 || nv > 257 || (size_t)nu * nv > 16384)
      return why(3);
    F.assign((size_t)nu * nv, 0.0);
    for (int i = 0; i < nu; ++i)
      for (int j = 0; j < nv; ++j)
        at_ij(i, j) = f(us[(size_t)i], vs[(size_t)j]);
    open = room();
  }
  if (open)
    return why(4);
  // Each side's crossing (where the sign changes along it), exactly: sides along u (i, j)-(i+1, j) as 2 (i nv + j),
  // along v (i, j)-(i, j+1) as 2 (i nv + j) + 1.
  std::map<long, gp_Pnt2d> cross;
  auto                     root = [&](gp_Pnt2d a, gp_Pnt2d b, double fa_, double fb_) {
    for (int it = 0; it < 80; ++it)
    {
      const double   s = fa_ / (fa_ - fb_);
      const gp_Pnt2d m(a.X() + (b.X() - a.X()) * std::min(std::max(s, 0.05), 0.95), a.Y() + (b.Y() - a.Y()) * std::min(std::max(s, 0.05), 0.95));
      const double   fm = f(m.X(), m.Y());
      if (std::abs(fm) <= 1e-14 * scale || a.Distance(b) <= 1e-15 * (u1 - u0 + v1 - v0))
        return m;
      if ((fm >= 0) == (fa_ >= 0))
        a = m, fa_ = fm;
      else
        b = m, fb_ = fm;
    }
    return gp_Pnt2d(0.5 * (a.X() + b.X()), 0.5 * (a.Y() + b.Y()));
  };
  auto side = [&](int i, int j, bool along_u) -> long {
    const int i2 = along_u ? i + 1 : i, j2 = along_u ? j : j + 1;
    const long key = 2L * ((long)i * nv + j) + (along_u ? 0 : 1);
    if ((at_ij(i, j) >= 0) == (at_ij(i2, j2) >= 0))
      return -1;
    if (cross.find(key) == cross.end())
      cross[key] = root(gp_Pnt2d(us[(size_t)i], vs[(size_t)j]), gp_Pnt2d(us[(size_t)i2], vs[(size_t)j2]), at_ij(i, j), at_ij(i2, j2));
    return key;
  };
  // Segments cell by cell, joined into chains at the crossings they share.
  std::map<long, std::vector<long>> next;
  for (int i = 0; i + 1 < nu; ++i)
    for (int j = 0; j + 1 < nv; ++j)
    {
      const long s[4] = {side(i, j, true), side(i + 1, j, false), side(i, j + 1, true), side(i, j, false)};
      std::vector<long> on;
      for (const long k : s)
        if (k >= 0)
          on.push_back(k);
      auto join = [&](long a, long b) { next[a].push_back(b), next[b].push_back(a); };
      if (on.size() == 2)
        join(on[0], on[1]);
      else if (on.size() == 4)
      {
        // (A saddle: the corners on the middle's side joined round it.)
        const bool mid = f(0.5 * (us[(size_t)i] + us[(size_t)i + 1]), 0.5 * (vs[(size_t)j] + vs[(size_t)j + 1])) >= 0;
        if ((at_ij(i, j) >= 0) == mid)
          join(s[0], s[1]), join(s[2], s[3]);
        else
          join(s[0], s[3]), join(s[1], s[2]);
      }
      else if (!on.empty())
        return why(6);
    }
  // (Where the surfaces meet within a few degrees of touching: a grazing section, OCCT's (c2-rings-loft's up-to
  // cylinder 0.1 mm off its loft).)
  for (const auto& [k, q] : cross)
  {
    gp_Pnt p;
    gp_Vec du, dv;
    S->D1(q.X(), q.Y(), p, du, dv);
    const gp_Vec nf = du.Crossed(dv);
    if (!(nf.Magnitude() > 0) || std::abs(nf.Normalized().XYZ().Dot(grad(p.XYZ()))) > 0.999)
      return why(9);
  }
  std::vector<std::vector<gp_Pnt2d>> chains;
  std::set<long>                     used;
  auto walk = [&](long from) {
    std::vector<gp_Pnt2d> c{cross[from]};
    used.insert(from);
    long at = from;
    for (;;)
    {
      long to = -1;
      for (const long k : next[at])
        if (used.count(k) == 0)
          to = k;
      if (to < 0)
      {
        // (Closed: back to its start.)
        if (next[at].size() == 2 && std::find(next[at].begin(), next[at].end(), from) != next[at].end() && c.size() > 2)
          c.push_back(cross[from]);
        break;
      }
      used.insert(to);
      c.push_back(cross[to]);
      at = to;
    }
    chains.push_back(std::move(c));
  };
  for (const auto& [k, nb] : next)
    if (nb.size() == 1 && used.count(k) == 0)
      walk(k);
  for (const auto& [k, nb] : next)
    if (used.count(k) == 0)
      walk(k);
  // Each chain: its guide (through its crossings by their distances in space), each point of it brought onto the plane.
  double pu0, pu1, pv0, pv1;
  BRepTools::UVBounds(fp, pu0, pu1, pv0, pv1);
  {
    const double du = 0.1 * (pu1 - pu0), dv = 0.1 * (pv1 - pv0);
    pu0 -= du, pu1 += du, pv0 -= dv, pv1 += dv;
    if (!plane && pu1 - pu0 >= 2 * M_PI)
      pu0 = -1e300, pu1 = 1e300;
  }
  // The B-spline's knots of little continuity (C1, or C0 as 2 + the direction): the section's kinks, where its
  // fitted pieces end.
  std::vector<std::pair<int, double>> lines;
  for (int d = 0; d < 2; ++d)
  {
    const int deg = d ? S->VDegree() : S->UDegree(), nk = d ? S->NbVKnots() : S->NbUKnots();
    for (int q = 2; q < nk; ++q)
    {
      const int mult = d ? S->VMultiplicity(q) : S->UMultiplicity(q);
      if (mult >= deg - 1)
        lines.emplace_back(mult >= deg ? d + 2 : d, d ? S->VKnot(q) : S->UKnot(q));
    }
  }
  for (const std::vector<gp_Pnt2d>& c : chains)
  {
    if (c.size() < 2)
      return why(7);
    const int                                  m = static_cast<int>(c.size());
    occ::handle<NCollection_HArray1<gp_Pnt2d>> pts = new NCollection_HArray1<gp_Pnt2d>(1, m);
    occ::handle<NCollection_HArray1<double>>   ts  = new NCollection_HArray1<double>(1, m);
    double                                     len = 0;
    for (int k = 0; k < m; ++k)
    {
      if (k > 0)
      {
        const double step = S->Value(c[(size_t)k].X(), c[(size_t)k].Y()).Distance(S->Value(c[(size_t)k - 1].X(), c[(size_t)k - 1].Y()));
        if (!(step > 1e-12 * scale))
          return why(8);
        len += step;
      }
      pts->SetValue(k + 1, c[(size_t)k]);
      ts->SetValue(k + 1, len);
    }
    occ::handle<Geom2d_Curve> guide;
    if (m == 2)
      guide = new Geom2d_Line(c[0], gp_Dir2d(gp_Vec2d(c[0], c[1])));
    else
    {
      Geom2dAPI_Interpolate ip(pts, ts, false, 1e-12);
      ip.Perform();
      if (!ip.IsDone())
        return why(9);
      guide = ip.Curve();
    }
    const double chord = m == 2 ? c[0].Distance(c[1]) / len : 1;
    // (The B-spline face's size in space a unit of its parameters along the chain: its curve on the face fitted to
    // what that is in space, as the section's own.)
    double k = 0;
    for (const size_t q : {(size_t)0, c.size() / 2, c.size() - 1})
    {
      gp_Pnt p;
      gp_Vec du, dv;
      S->D1(c[q].X(), c[q].Y(), p, du, dv);
      k = std::max({k, du.Magnitude(), dv.Magnitude()});
    }
    auto         at    = [&](double t, gp_Pnt& x, gp_Pnt2d& a, gp_Pnt2d& b) {
      gp_Pnt2d q = guide->Value(t * chord);
      for (int it = 0; it < 12; ++it)
      {
        gp_Pnt p;
        gp_Vec du, dv;
        S->D1(q.X(), q.Y(), p, du, dv);
        const gp_XYZ gr = grad(p.XYZ());
        const double g = dist(p.XYZ()), gu = gr.Dot(du.XYZ()), gv = gr.Dot(dv.XYZ()), g2 = gu * gu + gv * gv;
        if (std::abs(g) <= 1e-14 * scale)
          break;
        if (!(g2 > 0))
          return false;
        q.SetCoord(q.X() - g * gu / g2, q.Y() - g * gv / g2);
      }
      x = S->Value(q.X(), q.Y());
      if (std::abs(dist(x.XYZ())) > 1e-12 * scale)
        return false;
      double pu = 0, pv = 0;
      params_on(x, pu, pv);
      a = p_first ? gp_Pnt2d(pu, pv) : q;
      b = p_first ? q : gp_Pnt2d(pu, pv);
      return true;
    };
    // The stretches within the plane face's box: by its crossings at the chain's points, then halving between.
    auto inside = [&](double t) {
      gp_Pnt   x;
      gp_Pnt2d a, b;
      if (!at(t, x, a, b))
        return false;
      const gp_Pnt2d& pp = p_first ? a : b;
      // (A cylinder's angle by whole turns into its box.)
      const double pu = plane ? pp.X() : pp.X() + 2 * M_PI * std::ceil((pu0 - pp.X()) / (2 * M_PI));
      return pu >= pu0 && pu <= pu1 && pp.Y() >= pv0 && pp.Y() <= pv1;
    };
    std::vector<double> marks;
    for (int k = 1; k <= m; ++k)
    {
      marks.push_back(ts->Value(k));
      if (k < m)
        for (int q = 1; q < 4; ++q)
          marks.push_back(ts->Value(k) + (ts->Value(k + 1) - ts->Value(k)) * q / 4);
    }
    double start = -1;
    bool   was   = false;
    for (size_t k = 0; k < marks.size(); ++k)
    {
      const bool now = inside(marks[k]);
      if (k > 0 && now != was)
      {
        double a = marks[k - 1], b = marks[k];
        for (int it = 0; it < 50; ++it)
          (inside(0.5 * (a + b)) == was ? a : b) = 0.5 * (a + b);
        const double edge = was ? a : b;
        if (now)
          start = edge;
        else if (start >= 0)
        {
          IntTools_Curve ic;
          if (edge - start > 1e-9 * len && !fitted_section(at, start, edge, ic, p_first ? 1 : k, p_first ? k : 1, lines, p_first ? 1 : 0))
            return why(10);
          if (edge - start > 1e-9 * len)
            out.push_back(ic);
          start = -1;
        }
      }
      else if (k == 0 && now)
        start = marks[0];
      was = now;
    }
    if (was && start >= 0 && len - start > 1e-9 * len)
    {
      IntTools_Curve ic;
      if (!fitted_section(at, start, len, ic, p_first ? 1 : k, p_first ? k : 1, lines, p_first ? 1 : 0))
        return why(11);
      out.push_back(ic);
    }
  }
  if (debug)
    std::fprintf(stderr, "free sections: %zu curves from %zu chains, grid %d x %d, %.2f ms\n", out.size(), chains.size(), nu, nv, ms());
  return true;
}


// A plane or a sphere against a torus face (c2-rings-loft's ring against its patterned prongs: ~300 plane / torus pairs
// of OCCT's marching; learning-center-michael's rounds against planes along their axes and balls): round the axis at
// angle u the other surface meets the tube's circle where A + B cos v + C sin v = 0 (A = a0 + a1 c, B = b0 + b1 c, C
// = c0 for c = cos(u - psi)), two branches v = phi +- acos(-A / rho), exact point by point; each run of a branch
// within both faces' boxes (OCCT's: a plane's a tenth wider) interpolated. A run ends where the other surface crosses
// a side of the face (found exactly) or leaves the other face's box (bisected). Where the branches meet inside the face,
// the same by v round the tube (u = psi +- acos(c)). False where they meet both ways (all but tangent to the tube), or
// a plane is across the axis or holds it or a sphere's centre is on it (the sections circles: OCCT's then). A cylinder
// along the axis (c2-config-parts-sprockets' tooth gaps against its rim's rounds: 92 pairs of OCCT's marching, ~7 ms
// each): by v round the tube only, u = psi +- acos((w^2 + e^2 - rho^2) / (2 w e)) at w = R + r cos v, fitted.
bool torus_sections(const TopoDS_Face& fa, const TopoDS_Face& fb, std::vector<IntTools_Curve>& out)
{
  auto bare = [](const TopoDS_Face& face) {
    occ::handle<Geom_Surface> b = BRep_Tool::Surface(face);
    while (const occ::handle<Geom_RectangularTrimmedSurface> t = occ::down_cast<Geom_RectangularTrimmedSurface>(b))
      b = t->BasisSurface();
    return b;
  };
  // (A torus, or a circle's arc revolved about an axis in its plane (a torus OCCT keeps as a revolution: c2-housing-draft's
  // and cf-snap-hook's revolved arcs): that torus, its angle round the tube phi + sv times the arc's parameter.)
  auto torus_of = [](const occ::handle<Geom_Surface>& s, gp_Torus& T, double& phi, double& sv) {
    phi = 0, sv = 1;
    if (const occ::handle<Geom_ToroidalSurface> t = occ::down_cast<Geom_ToroidalSurface>(s))
    {
      T = t->Torus();
      return true;
    }
    const occ::handle<Geom_SurfaceOfRevolution> rv = occ::down_cast<Geom_SurfaceOfRevolution>(s);
    if (rv.IsNull())
      return false;
    occ::handle<Geom_Curve> bc = rv->BasisCurve();
    while (const occ::handle<Geom_TrimmedCurve> t = occ::down_cast<Geom_TrimmedCurve>(bc))
      bc = t->BasisCurve();
    const occ::handle<Geom_Circle> ci = occ::down_cast<Geom_Circle>(bc);
    if (ci.IsNull())
      return false;
    const gp_Circ C = ci->Circ();
    const gp_Ax1  A = rv->Axis();
    const gp_XYZ  D = A.Direction().XYZ(), w = C.Location().XYZ() - A.Location().XYZ(), N = C.Axis().Direction().XYZ();
    const double  h = w.Dot(D);
    const gp_XYZ  rad = w - D * h;
    const double  R = rad.Modulus(), r = C.Radius();
    if (!(R > 0) || !(r > 0) || std::abs(N.Dot(D)) > 1e-12 || std::abs(w.Dot(N)) > 1e-12 * (R + r))
      return false;
    const gp_XYZ X = rad / R, Xc = C.XAxis().Direction().XYZ(), Yc = C.YAxis().Direction().XYZ();
    phi = std::atan2(Xc.Dot(D), Xc.Dot(X));
    sv  = Yc.Dot(D * std::cos(phi) - X * std::sin(phi)) > 0 ? 1 : -1;
    T   = gp_Torus(gp_Ax3(gp_Pnt(A.Location().XYZ() + D * h), gp_Dir(D), gp_Dir(X)), R, r);
    return true;
  };
  const occ::handle<Geom_Surface> sa = bare(fa), sb = bare(fb);
  gp_Torus                        tor_a, tor_b;
  double                          phi_a = 0, sv_a = 1, phi_b = 0, sv_b = 1;
  const bool                      t_a = torus_of(sa, tor_a, phi_a, sv_a), t_b = torus_of(sb, tor_b, phi_b, sv_b);
  if (t_a == t_b)
    return false;
  const bool                               p_first = t_b;
  const occ::handle<Geom_Plane>            pl      = occ::down_cast<Geom_Plane>(p_first ? sa : sb);
  const occ::handle<Geom_SphericalSurface> sp      = occ::down_cast<Geom_SphericalSurface>(p_first ? sa : sb);
  const occ::handle<Geom_CylindricalSurface> cy    = occ::down_cast<Geom_CylindricalSurface>(p_first ? sa : sb);
  if (pl.IsNull() && sp.IsNull() && cy.IsNull())
    return false;
  const TopoDS_Face& f   = p_first ? fb : fa;
  const gp_Torus     T   = p_first ? tor_b : tor_a;
  const double       phi = p_first ? phi_b : phi_a, sv = p_first ? sv_b : sv_a;
  const gp_Ax3   ax = T.Position();
  const double   R = T.MajorRadius(), r = T.MinorRadius();
  if (!(r > 0) || !(R > 0))
    return false;
  const gp_Pln    P  = pl.IsNull() ? gp_Pln() : pl->Pln();
  const gp_Sphere   Sp = sp.IsNull() ? gp_Sphere() : sp->Sphere();
  const gp_Cylinder Cy = cy.IsNull() ? gp_Cylinder() : cy->Cylinder();
  double            a0 = 0, a1 = 0, b0 = 0, b1 = 0, c0 = 0, psi = 0;
  // (A cylinder: its axis's distance from the torus's and its radius.)
  double e = 0, rho_c = 0;
  if (!pl.IsNull())
  {
    // (n . x = d at the tube's point: base + R h c + (r h c) cos v + (r nz) sin v.)
    const gp_XYZ n  = P.Axis().Direction().XYZ();
    const double nx = n.Dot(ax.XDirection().XYZ()), ny = n.Dot(ax.YDirection().XYZ()), nz = n.Dot(ax.Direction().XYZ());
    const double h = std::hypot(nx, ny), base = n.Dot(ax.Location().XYZ()) - n.Dot(P.Location().XYZ());
    if (h < 1e-9 || (std::abs(nz) < 1e-9 && std::abs(base) < 1e-9 * R))
      return false;
    psi = std::atan2(ny, nx), a0 = base, a1 = R * h, b1 = r * h, c0 = r * nz;
  }
  else if (!cy.IsNull())
  {
    // (Only along the axis: the circle of radius w = R + r cos v round the axis meets it where cos(u - psi) =
    // (w^2 + e^2 - rho^2) / (2 w e).)
    const gp_XYZ D = Cy.Axis().Direction().XYZ(), d = Cy.Location().XYZ() - ax.Location().XYZ();
    if (std::abs(std::abs(D.Dot(ax.Direction().XYZ())) - 1) > 1e-12)
      return false;
    const double dx = d.Dot(ax.XDirection().XYZ()), dy = d.Dot(ax.YDirection().XYZ());
    e = std::hypot(dx, dy), rho_c = Cy.Radius();
    if (e < 1e-9 * R || !(rho_c > 0))
      return false;
    psi = std::atan2(dy, dx);
  }
  else
  {
    // (|x - S|^2 = rho^2 at the tube's point, D the torus's centre less the sphere's: |D|^2 + R^2 + r^2 - rho^2 +
    // 2 R hD c + 2 r (R + hD c) cos v + 2 r Dz sin v.)
    const gp_XYZ D  = ax.Location().XYZ() - Sp.Location().XYZ();
    const double dx = D.Dot(ax.XDirection().XYZ()), dy = D.Dot(ax.YDirection().XYZ()), dz = D.Dot(ax.Direction().XYZ());
    const double hd = std::hypot(dx, dy), rho = Sp.Radius();
    if (hd < 1e-9 * R || !(rho > 0))
      return false;
    psi = std::atan2(dy, dx), a0 = D.SquareModulus() + R * R + r * r - rho * rho, a1 = 2 * R * hd, b0 = 2 * r * R, b1 = 2 * r * hd, c0 = 2 * r * dz;
  }
  double u0 = 0, u1 = 0, v0 = 0, v1 = 0;
  BRepTools::UVBounds(f, u0, u1, v0, v1);
  {
    // (A revolution's v as the torus's.)
    const double w0 = phi + sv * v0, w1 = phi + sv * v1;
    v0 = std::min(w0, w1), v1 = std::max(w0, w1);
  }
  // (The face away from the axis (a revolved arc's spindle torus, R < r: its outer part).)
  if (R <= r)
  {
    const bool   across = std::floor((v1 - M_PI) / (2 * M_PI)) > std::floor((v0 - M_PI) / (2 * M_PI)) || std::remainder(v0 - M_PI, 2 * M_PI) == 0;
    const double lo     = across ? -1.0 : std::min(std::cos(v0), std::cos(v1));
    if (!(R + r * lo > 1e-6 * (R + r)))
      return false;
  }
  if (!(u1 > u0) || !(v1 > v0) || v1 - v0 > 2 * M_PI + 1e-9 || u1 - u0 > 2 * M_PI + 1e-9)
    return false;
  // (A plane face's box widened a tenth each way, as OCCT's against a quadric (CorrectPlaneBoundaries), a sphere
  // face's by twice its edges' tolerance; the torus face's as it is.)
  double pu0 = 0, pu1 = 0, pv0 = 0, pv1 = 0;
  BRepTools::UVBounds(p_first ? fa : fb, pu0, pu1, pv0, pv1);
  if (!pl.IsNull())
  {
    const double du = 0.1 * (pu1 - pu0), dv = 0.1 * (pv1 - pv0);
    pu0 -= du, pu1 += du, pv0 -= dv, pv1 += dv;
  }
  else
  {
    const double tol = 2 * BRep_Tool::MaxTolerance(p_first ? fa : fb, TopAbs_EDGE), eu = tol / (sp.IsNull() ? Cy.Radius() : Sp.Radius()), ev = sp.IsNull() ? tol : eu;
    pu0 -= eu, pu1 += eu, pv0 -= ev, pv1 += ev;
  }
  const double pe = 1e-9 * std::max(pu1 - pu0, pv1 - pv0), ve = 1e-12;
  // A + B cos v + C sin v at u; the branch's v (branch -1 or +1), false where the circle misses the plane.
  auto abc = [&](double u, double& A, double& B, double& C) {
    const double c = std::cos(u - psi);
    A = a0 + a1 * c, B = b0 + b1 * c, C = c0;
  };
  // (The point's parameters on the other surface, a sphere's angle by whole turns into its face's box.)
  auto params_on = [&](const gp_Pnt& x, double& pu, double& pv) {
    if (!pl.IsNull())
      return ElSLib::Parameters(P, x, pu, pv);
    if (!cy.IsNull())
      ElSLib::Parameters(Cy, x, pu, pv);
    else
      ElSLib::Parameters(Sp, x, pu, pv);
    pu += 2 * M_PI * std::ceil((pu0 - pu) / (2 * M_PI));
  };
  // (v as the face's range has it, the turn nearest `to` where two do (a whole tube's seam).)
  auto wrap = [&](double v, double to) {
    double best = v, gap = RealLast();
    for (int turn = -3; turn <= 3; ++turn)
      if (const double w = v + 2 * M_PI * turn; w >= v0 - ve && w <= v1 + ve && std::abs(w - to) < gap)
        gap = std::abs(w - to), best = w;
    return gap < RealLast() ? best : RealLast();
  };
  auto branch = [&](int k, double u, double& v, double to = 0) {
    double A, B, C;
    abc(u, A, B, C);
    const double rho = std::hypot(B, C), q = -A / rho;
    if (!(std::abs(q) <= 1 + 1e-12))
      return false;
    v = wrap(std::atan2(C, B) + k * std::acos(std::clamp(q, -1.0, 1.0)), to);
    return true;
  };
  auto point = [&](double u, double v) { return ElSLib::TorusValue(u, v, ax, R, r); };
  auto on_plane = [&](const gp_Pnt& x) {
    double pu = 0, pv = 0;
    params_on(x, pu, pv);
    return pu >= pu0 - pe && pu <= pu1 + pe && pv >= pv0 - pe && pv <= pv1 + pe;
  };
  auto in_range = [&](int k, double u) {
    double v = 0;
    return branch(k, u, v) && v <= v1 + ve && on_plane(point(u, v));
  };
  // The u where a run may end: the face's ends, where the plane crosses its sides v = v0 and v = v1, where the branches
  // meet (A^2 = B^2 + C^2), and where a branch leaves the plane face's box (bisected between samples).
  // By u: runs of each branch round the axis.
  auto by_u = [&](std::vector<IntTools_Curve>& found) {
    if (!cy.IsNull())
      return false;
    std::vector<double> cuts{u0, u1};
    auto add_cos = [&](double c) {
      if (std::abs(c) > 1)
        return;
      const double a = std::acos(c);
      for (const double w : {psi + a, psi - a})
        for (int turn = -2; turn <= 2; ++turn)
          if (const double u = w + 2 * M_PI * turn; u > u0 && u < u1)
            cuts.push_back(u);
    };
    for (const double vs : {v0, v1})
      add_cos(-(a0 + b0 * std::cos(vs) + c0 * std::sin(vs)) / (a1 + b1 * std::cos(vs)));
    {
      // ((a0 + a1 c)^2 = (b0 + b1 c)^2 + c0^2 in c = cos(u - psi).)
      const double qa = a1 * a1 - b1 * b1, qb = 2 * (a0 * a1 - b0 * b1), qc = a0 * a0 - b0 * b0 - c0 * c0;
      const double disc = qb * qb - 4 * qa * qc;
      if (disc >= 0)
        for (const double sg : {-1.0, 1.0})
          add_cos((-qb + sg * std::sqrt(disc)) / (2 * qa));
    }
    std::sort(cuts.begin(), cuts.end());
    {
      const std::vector<double> sides = cuts;
      for (size_t i = 0; i + 1 < sides.size(); ++i)
        for (const int k : {-1, 1})
        {
          const int m = 64;
          for (int j = 1; j <= m; ++j)
          {
            double a = sides[i] + (sides[i + 1] - sides[i]) * (j - 1) / m, b = sides[i] + (sides[i + 1] - sides[i]) * j / m;
            double va = 0, vb = 0;
            if (!branch(k, a, va) || !branch(k, b, vb) || va > v1 + ve || vb > v1 + ve)
              continue;
            const bool ia = on_plane(point(a, va));
            if (ia == on_plane(point(b, vb)))
              continue;
            for (int it = 0; it < 80 && b - a > 1e-14 * (1 + std::abs(u0) + std::abs(u1)); ++it)
            {
              const double mid = 0.5 * (a + b);
              double       vm  = 0;
              if (!branch(k, mid, vm) || vm > v1 + ve)
                return false;
              (on_plane(point(mid, vm)) == ia ? a : b) = mid;
            }
            cuts.push_back(0.5 * (a + b));
          }
        }
    }
    std::sort(cuts.begin(), cuts.end());
    for (const int k : {-1, 1})
    {
      // Its runs: the pieces between cuts with the branch in range at their middles, joined end to end.
      std::vector<std::pair<double, double>> runs;
      for (size_t i = 0; i + 1 < cuts.size(); ++i)
      {
        const double a = cuts[i], b = cuts[i + 1];
        if (b - a <= 1e-12 * (u1 - u0) || !in_range(k, 0.5 * (a + b)))
          continue;
        if (!runs.empty() && std::abs(runs.back().second - a) <= 1e-12 * (u1 - u0))
          runs.back().second = b;
        else
          runs.emplace_back(a, b);
      }
      for (const auto& [a, b] : runs)
      {
        // (Not to where the branches meet: steep there in u.)
        for (const double e : {a, b})
        {
          double A, B, C;
          abc(e, A, B, C);
          if (std::abs(A) > (1 - 1e-6) * std::hypot(B, C))
            return false;
        }
        double vmid = 0;
        if (!branch(k, 0.5 * (a + b), vmid, 0.5 * (v0 + v1)))
          return false;
        auto at = [&](double u, gp_Pnt& x, gp_Pnt2d& g, gp_Pnt2d& c) {
          double v = 0;
          if (!branch(k, u, v, vmid) || v > v1 + ve)
            return false;
          x         = point(u, v);
          double pu = 0, pv = 0;
          params_on(x, pu, pv);
          const gp_Pnt2d on_t(u, sv * (v - phi)), on_p(pu, pv);
          g = p_first ? on_p : on_t;
          c = p_first ? on_t : on_p;
          return true;
        };
        IntTools_Curve ic;
        if (!interpolated(at, a, b, 8, ic))
          return false;
        found.push_back(ic);
      }
    }
    return true;
  };
  // (Where those fail, the branches meeting within the face (a plane all but holding the axis: its sections loops round
  // the tube, cf-snap-hook's drafted sides): by v, the circle at v round the axis meeting the other surface where
  // c = cos(u - psi) = -(a0 + b0 cos v + c0 sin v) / (a1 + b1 cos v), two branches u = psi +- acos(c), the same way.)
  auto by_v = [&](std::vector<IntTools_Curve>& found) {
    if (cy.IsNull() && !(a1 > 0))
      return false;
    const double ue     = 1e-12;
    auto         cos_at = [&](double v) {
      if (cy.IsNull())
        return -(a0 + b0 * std::cos(v) + c0 * std::sin(v)) / (a1 + b1 * std::cos(v));
      const double w = R + r * std::cos(v);
      return (w * w + e * e - rho_c * rho_c) / (2 * w * e);
    };
    auto         ubranch = [&](int k, double v, double& u, double to = 0) {
      const double c = cos_at(v);
      if (!(std::abs(c) <= 1 + 1e-12))
        return false;
      const double w = psi + k * std::acos(std::clamp(c, -1.0, 1.0));
      double       gap = RealLast();
      u                = RealLast();
      for (int turn = -3; turn <= 3; ++turn)
        if (const double x = w + 2 * M_PI * turn; x >= u0 - ue && x <= u1 + ue && std::abs(x - to) < gap)
          gap = std::abs(x - to), u = x;
      return true;
    };
    auto in_v = [&](int k, double v) {
      double u = 0;
      return ubranch(k, v, u) && u <= u1 + ue && on_plane(point(u, v));
    };
    // The v where a run may end: the face's sides, where the other surface crosses its ends u = u0 and u = u1, where the
    // branches meet (c = +-1), and where a branch leaves the other face's box (bisected between samples).
    std::vector<double> cuts{v0, v1};
    auto                add_trig = [&](double A, double B, double C) {
      const double rho = std::hypot(B, C);
      if (!(rho > 0) || std::abs(A) > rho)
        return;
      const double phi = std::atan2(C, B), d = std::acos(std::clamp(-A / rho, -1.0, 1.0));
      for (const double w : {phi + d, phi - d})
        for (int turn = -2; turn <= 2; ++turn)
          if (const double v = w + 2 * M_PI * turn; v > v0 && v < v1)
            cuts.push_back(v);
    };
    // (A cylinder's: where w is the root of w^2 - 2 w e c + e^2 - rho^2 = 0 (c = cos(u - psi)), cos v = (w - R) / r.)
    auto add_w = [&](double w) {
      if (w > 0)
        add_trig((R - w) / r, 1, 0);
    };
    for (const double us : {u0, u1})
    {
      const double cu = std::cos(us - psi);
      if (cy.IsNull())
        add_trig(a0 + a1 * cu, b0 + b1 * cu, c0);
      else if (const double disc = rho_c * rho_c - e * e * (1 - cu * cu); disc >= 0)
        for (const double sg : {-1.0, 1.0})
          add_w(e * cu + sg * std::sqrt(disc));
    }
    for (const double sg : {-1.0, 1.0})
      if (cy.IsNull())
        add_trig(a0 + sg * a1, b0 + sg * b1, c0);
      else
        for (const double w : {e + sg * rho_c, rho_c - e})
          add_w(w);
    std::sort(cuts.begin(), cuts.end());
    {
      const std::vector<double> sides = cuts;
      for (size_t i = 0; i + 1 < sides.size(); ++i)
        for (const int k : {-1, 1})
        {
          const int m = 64;
          for (int j = 1; j <= m; ++j)
          {
            double a = sides[i] + (sides[i + 1] - sides[i]) * (j - 1) / m, b = sides[i] + (sides[i + 1] - sides[i]) * j / m;
            double ua = 0, ub = 0;
            if (!ubranch(k, a, ua) || !ubranch(k, b, ub) || ua > u1 + ue || ub > u1 + ue)
              continue;
            const bool ia = on_plane(point(ua, a));
            if (ia == on_plane(point(ub, b)))
              continue;
            for (int it = 0; it < 80 && b - a > 1e-14 * (1 + std::abs(v0) + std::abs(v1)); ++it)
            {
              const double mid = 0.5 * (a + b);
              double       um  = 0;
              if (!ubranch(k, mid, um) || um > u1 + ue)
                return false;
              (on_plane(point(um, mid)) == ia ? a : b) = mid;
            }
            cuts.push_back(0.5 * (a + b));
          }
        }
    }
    std::sort(cuts.begin(), cuts.end());
    for (const int k : {-1, 1})
    {
      std::vector<std::pair<double, double>> runs;
      for (size_t i = 0; i + 1 < cuts.size(); ++i)
      {
        const double a = cuts[i], b = cuts[i + 1];
        if (b - a <= 1e-12 * (v1 - v0) || !in_v(k, 0.5 * (a + b)))
          continue;
        if (!runs.empty() && std::abs(runs.back().second - a) <= 1e-12 * (v1 - v0))
          runs.back().second = b;
        else
          runs.emplace_back(a, b);
      }
      for (const auto& [a, b] : runs)
      {
        // (Not to where the branches meet: steep there in v.)
        if (std::abs(cos_at(a)) > 1 - 1e-6 || std::abs(cos_at(b)) > 1 - 1e-6)
          return false;
        double umid = 0;
        if (!ubranch(k, 0.5 * (a + b), umid, 0.5 * (u0 + u1)))
          return false;
        auto at = [&](double v, gp_Pnt& x, gp_Pnt2d& g, gp_Pnt2d& c) {
          double u = 0;
          if (!ubranch(k, v, u, umid) || u > u1 + ue)
            return false;
          x         = point(u, v);
          double pu = 0, pv = 0;
          params_on(x, pu, pv);
          const gp_Pnt2d on_t(u, sv * (v - phi)), on_p(pu, pv);
          g = p_first ? on_p : on_t;
          c = p_first ? on_t : on_p;
          return true;
        };
        // (A cylinder's fitted: interpolated, its many spans cost the Boolean more than the marching saved.)
        IntTools_Curve ic;
        if (!(!cy.IsNull() && fitted(at, a, b, ic, 1, 1)) && !interpolated(at, a, b, 8, ic))
          return false;
        found.push_back(ic);
      }
    }
    return true;
  };
  std::vector<IntTools_Curve> found;
  if (!by_u(found))
  {
    found.clear();
    if (!by_v(found))
      return false;
  }
  out.insert(out.end(), found.begin(), found.end());
  return true;
}

// Where a surface generated along a cone's axis (an extrusion along it, a cylinder beside it) meets the cone: each
// generator at the height where the cone's radius is its distance from the axis (`gen`: the parameter -> the
// generator's point at height 0 of its own surface, its direction, its parameters there; `on_gen`: its curve on the
// surface by the height along it), the generating face's parameters from `t0` to `t1`.
bool lifted(const gp_Cone& K, const std::function<gp_Pnt(double)>& gen, const gp_Dir& d, const std::function<gp_Pnt2d(double, double)>& on_gen,
            double t0, double t1, int n0, bool gen_first, IntTools_Curve& out)
{
  const gp_Dir A    = K.Axis().Direction();
  const double tana = std::tan(K.SemiAngle()), up = d.Dot(A);
  if (std::abs(tana) < 1e-9 || std::abs(std::abs(up) - 1) > 1e-12)
    return false;
  auto at = [&](double t, gp_Pnt& x, gp_Pnt2d& g, gp_Pnt2d& c) {
    const gp_Pnt P = gen(t);
    const gp_Vec w(K.Location(), P);
    const double z0 = w.Dot(gp_Vec(A)), rho = (w - gp_Vec(A) * z0).Magnitude();
    const double s  = ((rho - K.RefRadius()) / tana - z0) / up;
    x               = P.Translated(gp_Vec(d) * s);
    double u = 0, v = 0;
    ElSLib::Parameters(K, x, u, v);
    const gp_Pnt2d cg = on_gen(t, s), cc(u, v);
    g = gen_first ? cg : cc;
    c = gen_first ? cc : cg;
    return true;
  };
  return interpolated(at, t0, t1, n0, out);
}

// A surface of revolution about some axis seen in its meridian half-plane (distance from the axis, height along it):
// a plane across the axis (z = h), a cylinder (r = R), a cone (r = R + z k), a sphere or torus (a circle about (c, h),
// radius m; a sphere's c 0). `axis` is the surface's own where it has one (a plane's and a sphere's are free).
struct Meridian
{
  enum Kind { Across, Along, Slope, Round } kind;
  double h = 0, r = 0, k = 0, c = 0, m = 0;
};

struct Revolved
{
  occ::handle<Geom_Surface> s;
  std::optional<gp_Ax1>     axis;   // its own axis (none: a plane's)
  std::optional<gp_Dir>     normal; // a plane's
};

// A surface of revolution whose profile is a circle in a plane through its axis (a torus OCCT keeps as the revolve
// made it: cf-snap-hook's body against its Fillet 5 tools' tori, 40-56 ms of OCCT's marching a pair for 35-38 curve
// pieces of two circles): its axis and that circle.
std::optional<std::pair<gp_Ax1, gp_Circ>> revolved_circle(const occ::handle<Geom_Surface>& s)
{
  const occ::handle<Geom_SurfaceOfRevolution> r = occ::down_cast<Geom_SurfaceOfRevolution>(s);
  if (r.IsNull())
    return std::nullopt;
  occ::handle<Geom_Curve> c = r->BasisCurve();
  while (const occ::handle<Geom_TrimmedCurve> t = occ::down_cast<Geom_TrimmedCurve>(c))
    c = t->BasisCurve();
  const occ::handle<Geom_Circle> ci = occ::down_cast<Geom_Circle>(c);
  if (ci.IsNull())
    return std::nullopt;
  const gp_Ax1  ax = r->Axis();
  const gp_Circ k  = ci->Circ();
  const gp_Dir  n  = k.Axis().Direction();
  if (std::abs(n.Dot(ax.Direction())) > 1e-12 || std::abs(gp_Vec(ax.Location(), k.Location()).Dot(gp_Vec(n))) > 1e-12)
    return std::nullopt;
  return std::make_pair(ax, k);
}

// Such a surface's own angle frame: from the axis towards its profile's centre.
gp_Ax3 revolved_frame(const gp_Ax1& ax, const gp_Circ& k)
{
  const gp_Vec w = gp_Vec(ax.Location(), k.Location());
  const gp_Vec r = w - gp_Vec(ax.Direction()) * w.Dot(gp_Vec(ax.Direction()));
  return gp_Ax3(ax.Location(), ax.Direction(), gp_Dir(r));
}

std::optional<Revolved> revolved(const TopoDS_Face& f)
{
  occ::handle<Geom_Surface> s = BRep_Tool::Surface(f);
  while (const occ::handle<Geom_RectangularTrimmedSurface> t = occ::down_cast<Geom_RectangularTrimmedSurface>(s))
    s = t->BasisSurface();
  if (const occ::handle<Geom_Plane> p = occ::down_cast<Geom_Plane>(s))
    return Revolved{s, std::nullopt, p->Pln().Axis().Direction()};
  if (const occ::handle<Geom_SphericalSurface> p = occ::down_cast<Geom_SphericalSurface>(s))
    return Revolved{s, p->Position().Axis(), std::nullopt};
  if (const occ::handle<Geom_CylindricalSurface> p = occ::down_cast<Geom_CylindricalSurface>(s))
    return Revolved{s, p->Axis(), std::nullopt};
  if (const occ::handle<Geom_ConicalSurface> p = occ::down_cast<Geom_ConicalSurface>(s))
    return Revolved{s, p->Axis(), std::nullopt};
  if (const occ::handle<Geom_ToroidalSurface> p = occ::down_cast<Geom_ToroidalSurface>(s))
    return Revolved{s, p->Axis(), std::nullopt};
  if (const std::optional<std::pair<gp_Ax1, gp_Circ>> rc = revolved_circle(s))
    return Revolved{s, rc->first, std::nullopt};
  return std::nullopt;
}

// `x`'s meridian about the axis `ax` (heights from its location along its direction).
Meridian meridian_of(const Revolved& x, const gp_Ax1& ax)
{
  const gp_Pnt o = ax.Location();
  const gp_Vec a(ax.Direction());
  auto height = [&](const gp_Pnt& p) { return gp_Vec(o, p).Dot(a); };
  if (const occ::handle<Geom_Plane> p = occ::down_cast<Geom_Plane>(x.s))
    return Meridian{Meridian::Across, height(p->Location())};
  if (const occ::handle<Geom_SphericalSurface> p = occ::down_cast<Geom_SphericalSurface>(x.s))
    return Meridian{Meridian::Round, height(p->Location()), 0, 0, 0, p->Radius()};
  if (const occ::handle<Geom_CylindricalSurface> p = occ::down_cast<Geom_CylindricalSurface>(x.s))
    return Meridian{Meridian::Along, 0, p->Radius()};
  if (const occ::handle<Geom_ConicalSurface> p = occ::down_cast<Geom_ConicalSurface>(x.s))
  {
    // (Its radius grows along its own axis direction; along `ax`, the same way or the other.)
    const double k = std::tan(p->SemiAngle()) * (p->Axis().Direction().Dot(ax.Direction()) > 0 ? 1 : -1);
    const double z0 = height(p->Location());
    return Meridian{Meridian::Slope, 0, p->RefRadius() - k * z0, k};
  }
  if (const std::optional<std::pair<gp_Ax1, gp_Circ>> rc = revolved_circle(x.s))
  {
    const gp_Vec w = gp_Vec(o, rc->second.Location());
    return Meridian{Meridian::Round, w.Dot(a), 0, 0, (w - a * w.Dot(a)).Magnitude(), rc->second.Radius()};
  }
  const occ::handle<Geom_ToroidalSurface> t = occ::down_cast<Geom_ToroidalSurface>(x.s);
  return Meridian{Meridian::Round, height(t->Location()), 0, 0, t->MajorRadius(), t->MinorRadius()};
}

// Where two meridians meet in the half-plane: (r, z) with r > 0, one where they touch; none where they are one (OCCT's
// then).
std::optional<std::vector<std::pair<double, double>>> meridians_meet(const Meridian& p, const Meridian& q, double tol, bool* touched = nullptr)
{
  std::vector<std::pair<double, double>> out;
  auto as_line = [](const Meridian& m, gp_Pnt2d& at, gp_Dir2d& d) {
    if (m.kind == Meridian::Across)
      at = gp_Pnt2d(0, m.h), d = gp_Dir2d(1, 0);
    else if (m.kind == Meridian::Along)
      at = gp_Pnt2d(m.r, 0), d = gp_Dir2d(0, 1);
    else
      at = gp_Pnt2d(m.r, 0), d = gp_Dir2d(m.k, 1);
  };
  const bool pr = p.kind == Meridian::Round, qr = q.kind == Meridian::Round;
  if (!pr && !qr)
  {
    gp_Pnt2d a, b;
    gp_Dir2d da, db;
    as_line(p, a, da);
    as_line(q, b, db);
    const double den = da.Crossed(db);
    if (std::abs(den) < 1e-12)
      return std::abs(gp_Vec2d(a, b).Crossed(gp_Vec2d(da))) <= tol ? std::nullopt : std::make_optional(out); // (one line: coincident)
    const double t = gp_Vec2d(a, b).Crossed(gp_Vec2d(db)) / den;
    out.emplace_back(a.X() + t * da.X(), a.Y() + t * da.Y());
  }
  else if (pr != qr)
  {
    const Meridian& l = pr ? q : p;
    const Meridian& c = pr ? p : q;
    gp_Pnt2d a;
    gp_Dir2d d;
    as_line(l, a, d);
    const gp_Vec2d w(gp_Pnt2d(c.c, c.h), a);
    const double   b = w.Dot(gp_Vec2d(d)), cc = w.SquareMagnitude() - c.m * c.m, disc = b * b - cc;
    if (disc < -2 * tol * c.m)
      return out;
    // (Tangent: the one circle they touch along, where OCCT's marching took seconds and broke it into pieces (a
    // user's 0.4 mm rib rounds inside their cylinder: 4.9 s a pair on Windows, as OCCT's own one curve on Linux).)
    if (disc <= 2 * tol * c.m)
    {
      out.emplace_back(a.X() - b * d.X(), a.Y() - b * d.Y());
      if (touched != nullptr)
        *touched = true;
    }
    else
      for (const double sg : {-1.0, 1.0})
      {
        const double t = -b + sg * std::sqrt(disc);
        out.emplace_back(a.X() + t * d.X(), a.Y() + t * d.Y());
      }
  }
  else
  {
    const gp_Pnt2d a(p.c, p.h), b(q.c, q.h);
    const double   dd = a.Distance(b);
    if (dd < 1e-12)
      return std::abs(p.m - q.m) <= tol ? std::nullopt : std::make_optional(out);
    if (dd > p.m + q.m + tol || dd < std::abs(p.m - q.m) - tol)
      return out;
    const double   x = (dd * dd + p.m * p.m - q.m * q.m) / (2 * dd), y2 = p.m * p.m - x * x;
    const gp_Vec2d u = gp_Vec2d(a, b) / dd, n(-u.Y(), u.X());
    const gp_Pnt2d mid(a.X() + u.X() * x, a.Y() + u.Y() * x);
    if (y2 <= 2 * tol * std::max(p.m, q.m))
    {
      out.push_back({mid.X(), mid.Y()}); // (tangent: the one circle, as above)
      if (touched != nullptr)
        *touched = true;
    }
    else
      for (const double sg : {-1.0, 1.0})
        out.emplace_back(mid.X() + n.X() * sg * std::sqrt(y2), mid.Y() + n.Y() * sg * std::sqrt(y2));
  }
  std::vector<std::pair<double, double>> pos;
  for (const auto& rz : out)
    if (rz.first > tol)
      pos.push_back(rz);
  return pos;
}

// Point `q`'s parameters on the cylinder, cone, sphere or torus `s`.
void revolved_params(const occ::handle<Geom_Surface>& s, const gp_Pnt& q, double& u, double& v)
{
  if (const auto cy = occ::down_cast<Geom_CylindricalSurface>(s))
    ElSLib::Parameters(cy->Cylinder(), q, u, v);
  else if (const auto cn = occ::down_cast<Geom_ConicalSurface>(s))
    ElSLib::Parameters(cn->Cone(), q, u, v);
  else if (const auto sp = occ::down_cast<Geom_SphericalSurface>(s))
    ElSLib::Parameters(sp->Sphere(), q, u, v);
  else if (const auto to = occ::down_cast<Geom_ToroidalSurface>(s))
    ElSLib::Parameters(to->Torus(), q, u, v);
  else if (const std::optional<std::pair<gp_Ax1, gp_Circ>> rc = revolved_circle(s))
  {
    // (Its angle about the axis from the profile's plane, then the profile's parameter at the point turned back.)
    const gp_Ax3 f = revolved_frame(rc->first, rc->second);
    const gp_Vec w(f.Location(), q);
    u = std::atan2(w.Dot(gp_Vec(f.YDirection())), w.Dot(gp_Vec(f.XDirection())));
    if (u < 0)
      u += 2 * M_PI;
    v = ElCLib::Parameter(rc->second, q.Rotated(rc->first, -u));
  }
}

// A circle's curve on face surface `s` (a plane: a circle in its coordinates; else a line across its angles at one
// height, the angle's way by the surface's own parameters, a turn on where angle `lo` is the face's least at `t`).
occ::handle<Geom2d_Curve> circle_on(const occ::handle<Geom_Surface>& s, const occ::handle<Geom_Circle>& c, double lo, double t)
{
  if (const occ::handle<Geom_Plane> p = occ::down_cast<Geom_Plane>(s))
  {
    const gp_Ax3 pos = p->Pln().Position();
    auto         to2 = [&](const gp_Vec& v) { return gp_XY(v.Dot(gp_Vec(pos.XDirection())), v.Dot(gp_Vec(pos.YDirection()))); };
    const gp_XY  ctr = to2(gp_Vec(pos.Location(), c->Circ().Location()));
    const gp_XY  x = to2(gp_Vec(c->Circ().XAxis().Direction())), y = to2(gp_Vec(c->Circ().YAxis().Direction()));
    return new Geom2d_Circle(gp_Ax22d(gp_Pnt2d(ctr), gp_Dir2d(x), gp_Dir2d(y)), c->Radius());
  }
  double u0 = 0, v0 = 0, u1 = 0, v1 = 0;
  revolved_params(s, c->Value(0), u0, v0);
  revolved_params(s, c->Value(0.1), u1, v1);
  const double way = std::remainder(u1 - u0, 2 * M_PI) > 0 ? 1 : -1;
  u0 -= 2 * M_PI * std::floor((u0 + way * t - lo) / (2 * M_PI));
  return new Geom2d_Line(gp_Pnt2d(u0, v0), gp_Dir2d(way, 0));
}

// Two surfaces of revolution about one axis (planes across it, cylinders, cones, spheres, tori) meet in circles
// where their meridians cross: those, exact. False where they aren't (another axis, coincident surfaces).
bool coaxial_sections(const TopoDS_Face& fa, const TopoDS_Face& fb, std::vector<IntTools_Curve>& out, bool* touched = nullptr)
{
  const std::optional<Revolved> a = revolved(fa), b = revolved(fb);
  if (!a || !b)
    return false;
  // (Not two planes or two analytic faces the Boolean makes itself: a torus or sphere among them.)
  auto free = [](const Revolved& x) { return !occ::down_cast<Geom_ToroidalSurface>(x.s).IsNull() || !occ::down_cast<Geom_SphericalSurface>(x.s).IsNull() || revolved_circle(x.s); };
  if (!free(*a) && !free(*b))
    return false;
  // (The axis: either's own, a sphere's the one its angles go round, where its circles are lines across its parameters.)
  const double tol = Precision::Confusion();
  const std::optional<gp_Ax1> ax = a->axis ? a->axis : b->axis;
  auto on_axis = [&](const gp_Pnt& p) { return gp_Vec(ax->Location(), p).Crossed(gp_Vec(ax->Direction())).Magnitude() <= 1e-9; };
  for (const Revolved* x : {&*a, &*b})
  {
    if (x->axis && (!x->axis->Direction().IsParallel(ax->Direction(), 1e-12) || !on_axis(x->axis->Location())))
      return false;
    if (x->normal && !x->normal->IsParallel(ax->Direction(), 1e-12))
      return false;
  }
  const Meridian ma = meridian_of(*a, *ax), mb = meridian_of(*b, *ax);
  const std::optional<std::vector<std::pair<double, double>>> rz = meridians_meet(ma, mb, tol, touched);
  if (!rz)
    return false;
  // (Each circle starts where the sphere's or torus's angles do, its seam, as OCCT's; else anywhere.)
  gp_Dir x0 = gp_Ax3(ax->Location(), ax->Direction()).XDirection();
  for (const Revolved* x : {&*a, &*b})
  {
    gp_Ax3 pos;
    if (const auto t = occ::down_cast<Geom_ToroidalSurface>(x->s))
      pos = t->Position();
    else if (const auto sp = occ::down_cast<Geom_SphericalSurface>(x->s))
      pos = sp->Position();
    else if (const std::optional<std::pair<gp_Ax1, gp_Circ>> rc = revolved_circle(x->s))
      pos = revolved_frame(rc->first, rc->second);
    else
      continue;
    const gp_Vec v = gp_Vec(pos.XDirection()) - gp_Vec(ax->Direction()) * gp_Vec(pos.XDirection()).Dot(gp_Vec(ax->Direction()));
    if (v.Magnitude() > 1e-9)
    {
      x0 = gp_Dir(v);
      break;
    }
  }
  // (Only circles within both faces' heights, the range of the parameter across their angles, as OCCT's.)
  auto within = [&](const TopoDS_Face& f, const Revolved& x, const gp_Pnt& q) {
    if (x.normal)
      return true;
    double u0 = 0, u1 = 0, v0 = 0, v1 = 0, u = 0, v = 0;
    BRepTools::UVBounds(f, u0, u1, v0, v1);
    revolved_params(x.s, q, u, v);
    if (!occ::down_cast<Geom_ToroidalSurface>(x.s).IsNull() || revolved_circle(x.s))
      v = v0 + std::fmod(std::fmod(v - v0 + 1e-9, 2 * M_PI) + 2 * M_PI, 2 * M_PI) - 1e-9;
    return v >= v0 - 1e-9 && v <= v1 + 1e-9;
  };
  for (const auto& [r, z] : *rz)
  {
    const gp_Pnt                   centre = ax->Location().Translated(gp_Vec(ax->Direction()) * z);
    const occ::handle<Geom_Circle> c      = new Geom_Circle(gp_Ax2(centre, ax->Direction(), x0), r);
    if (!within(fa, *a, c->Value(0)) || !within(fb, *b, c->Value(0)))
      continue;
    // (The arcs within both faces' angles, as OCCT's: each face's (start, length) along the circle.)
    double lo[2] = {0, 0};
    std::vector<std::pair<double, double>> arcs = {{0, 2 * M_PI}};
    for (int i = 0; i < 2; ++i)
    {
      const Revolved& x = i == 0 ? *a : *b;
      if (x.normal)
        continue;
      double u0 = 0, u1 = 0, v0 = 0, v1 = 0, us = 0, v = 0, ut = 0;
      BRepTools::UVBounds(i == 0 ? fa : fb, u0, u1, v0, v1);
      lo[i] = u0;
      if (u1 - u0 >= 2 * M_PI - 1e-9)
        continue;
      revolved_params(x.s, c->Value(0), us, v);
      revolved_params(x.s, c->Value(0.1), ut, v);
      const bool   up    = std::remainder(ut - us, 2 * M_PI) > 0;
      const double start = std::fmod(std::fmod(up ? u0 - us : us - u1, 2 * M_PI) + 2 * M_PI, 2 * M_PI);
      std::vector<std::pair<double, double>> kept;
      for (const auto& [s0, len] : arcs)
        for (const double k : {-2 * M_PI, 0.0, 2 * M_PI})
        {
          const double from = std::max(s0, start + k), to = std::min(s0 + len, start + k + (u1 - u0));
          if (to - from > 1e-9)
            kept.emplace_back(from, to - from);
        }
      arcs = kept;
    }
    for (const auto& [from, len] : arcs)
    {
      const double mid = from + len / 2;
      const occ::handle<Geom_Curve> arc = len >= 2 * M_PI - 1e-9 ? occ::handle<Geom_Curve>(c) : occ::handle<Geom_Curve>(new Geom_TrimmedCurve(c, from, from + len));
      out.emplace_back(arc, circle_on(a->s, c, lo[0], mid), circle_on(b->s, c, lo[1], mid), tol);
    }
  }
  return true;
}

// Points of the face's own surface along its edges' curves on it: inside its exact extent (a box the exact one
// holds), each edge's in 17.
static Bnd_Box edge_points_box(const TopoDS_Face& f)
{
  Bnd_Box                         on;
  const occ::handle<Geom_Surface> s = BRep_Tool::Surface(f);
  if (s.IsNull())
    return on;
  for (TopExp_Explorer x(f, TopAbs_EDGE); x.More(); x.Next())
  {
    double                          c0 = 0, c1 = 0;
    const occ::handle<Geom2d_Curve> c = BRep_Tool::CurveOnSurface(TopoDS::Edge(x.Current()), f, c0, c1);
    if (c.IsNull())
      return Bnd_Box();
    for (int k = 0; k <= 16; ++k)
    {
      const gp_Pnt2d uv = c->Value(c0 + (c1 - c0) * k / 16);
      on.Add(s->Value(uv.X(), uv.Y()));
    }
  }
  return on;
}

// Faces whose boxes overlap only in a slab across an axis no thicker than their tolerances (a Mac mini body's walls
// on the z = 6.9 mm top of its base's 432 grip faces, each pair 60 ms of OCCT's marching to a curve outside the wall):
// they meet only in that slab, so along a curve only where an edge of each lies there along one curve, or a face
// touches it inside. Neither: no section (their touching points are the edges' own). True with none then.
static bool apart_across_slab(const TopoDS_Face& fa, const TopoDS_Face& fb, ExactBoxes& exact)
{
  Bnd_Box ba, bb;
  BRepBndLib::Add(fa, ba, false);
  BRepBndLib::Add(fb, bb, false);
  if (ba.IsVoid() || bb.IsVoid())
    return false;
  double a[6], b[6];
  ba.Get(a[0], a[1], a[2], a[3], a[4], a[5]);
  bb.Get(b[0], b[1], b[2], b[3], b[4], b[5]);
  // (Coarse boxes first (a B-spline's overshoots by its poles); then the faces' own extents, without tolerances.)
  int axis = -1;
  for (int k = 0; k < 3; ++k)
    if (std::min(a[k + 3], b[k + 3]) - std::max(a[k], b[k]) <= ba.GetGap() + bb.GetGap() + 1e-5)
      axis = k;
  if (axis < 0)
    return false;
  const double tol = BRep_Tool::MaxTolerance(fa, TopAbs_EDGE) + BRep_Tool::MaxTolerance(fb, TopAbs_EDGE) + Precision::Confusion();
  // (Points of both faces already overlapping past the tolerance across it: their exact extents do too, not worked
  // out (an impeller's offset face against each blade's torus: 46 ms).)
  if (const Bnd_Box ia = edge_points_box(fa), ib = edge_points_box(fb); !ia.IsVoid() && !ib.IsVoid())
  {
    double p[6], q[6];
    ia.Get(p[0], p[1], p[2], p[3], p[4], p[5]);
    ib.Get(q[0], q[1], q[2], q[3], q[4], q[5]);
    const double inner = std::min(p[axis + 3], q[axis + 3]) - std::max(p[axis], q[axis]);
    if (inner > tol)
      return false;
    // (Not apart, so a face flat in the slab is all that is left: a plane's extent first, a B-spline's only if the
    // plane isn't (an impeller's B-spline face against each blade's flat side: 36 ms).)
    if (inner >= -Precision::Confusion())
    {
      const bool plane_b = !occ::down_cast<Geom_Plane>(BRep_Tool::Surface(fb)).IsNull();
      for (const TopoDS_Face* f : {plane_b ? &fb : &fa, plane_b ? &fa : &fb})
      {
        double e[6];
        exact.of(*f).Get(e[0], e[1], e[2], e[3], e[4], e[5]);
        if (e[axis + 3] - e[axis] <= 2 * tol)
          return false;
      }
    }
  }
  ba = exact.of(fa);
  bb = exact.of(fb);
  ba.Get(a[0], a[1], a[2], a[3], a[4], a[5]);
  bb.Get(b[0], b[1], b[2], b[3], b[4], b[5]);
  const double overlap = std::min(a[axis + 3], b[axis + 3]) - std::max(a[axis], b[axis]);
  // (Apart: nothing. OCCT's section is of the faces' own surfaces, which their exact extents keep apart: the hunting
  // knife's blade faces and their mirror images, 38 um apart with 21 um tolerances each, 150 ms of OCCT's marching a
  // pair for no curve.)
  if (overlap < -tol || overlap < -Precision::Confusion())
    return true;
  // (A face flat in the slab: the other's edges on it are sections.)
  if (overlap > tol || a[axis + 3] - a[axis] <= 2 * tol || b[axis + 3] - b[axis] <= 2 * tol)
    return false;
  const double lo = std::max(a[axis], b[axis]) - tol, hi = std::min(a[axis + 3], b[axis + 3]) + tol;
  const auto   in_slab = [&](const gp_Pnt& p) { return p.Coord(axis + 1) >= lo && p.Coord(axis + 1) <= hi; };
  // Each face's edges in the slab (their curves), none inside it.
  const auto in_it = [&](const TopoDS_Face& f, std::vector<std::pair<occ::handle<Geom_Curve>, std::array<double, 3>>>& edges) {
    for (TopExp_Explorer x(f, TopAbs_EDGE); x.More(); x.Next())
    {
      const TopoDS_Edge& e = TopoDS::Edge(x.Current());
      if (BRep_Tool::Degenerated(e))
        continue;
      double                        c0 = 0, c1 = 0;
      const occ::handle<Geom_Curve> c = BRep_Tool::Curve(e, c0, c1);
      if (c.IsNull())
        return false;
      int in = 0;
      for (int k = 1; k < 16; ++k)
        in += in_slab(c->Value(c0 + (c1 - c0) * k / 16));
      if (in > 0)
        edges.push_back({c, {c0, c1, BRep_Tool::Tolerance(e)}});
    }
    double u0 = 0, u1 = 0, v0 = 0, v1 = 0;
    BRepTools::UVBounds(f, u0, u1, v0, v1);
    const occ::handle<Geom_Surface>        s = BRep_Tool::Surface(f);
    std::optional<BRepTopAdaptor_FClass2d> cls;
    for (int i = 1; i < 8; ++i)
      for (int j = 1; j < 8; ++j)
      {
        const gp_Pnt2d uv(u0 + (u1 - u0) * i / 8, v0 + (v1 - v0) * j / 8);
        if (!in_slab(s->Value(uv.X(), uv.Y())))
          continue;
        if (!cls)
          cls.emplace(f, Precision::PConfusion());
        if (cls->Perform(uv) == TopAbs_IN)
          return false;
      }
    return true;
  };
  std::vector<std::pair<occ::handle<Geom_Curve>, std::array<double, 3>>> ea, eb;
  if (!in_it(fa, ea) || !in_it(fb, eb))
    return false;
  // (Two edges along one curve: a common stretch, OCCT's to find.)
  for (const auto& [ca, ra] : ea)
    for (const auto& [cb, rb] : eb)
    {
      int near_both = 0;
      for (int k = 1; k < 16 && near_both < 2; ++k)
      {
        GeomAPI_ProjectPointOnCurve pr(ca->Value(ra[0] + (ra[1] - ra[0]) * k / 16), cb, rb[0], rb[1]);
        near_both = pr.NbPoints() > 0 && pr.LowerDistance() <= ra[2] + rb[2] + tol ? near_both + 1 : 0;
      }
      if (near_both >= 2)
        return false;
    }
  return true;
}

// A curved face resting on a plane: on one side of it, touching it along edges of its own (a Mac mini base's 432 grip
// faces under the body's bottom, each 60 ms of OCCT's marching): those edges, exact. False where the face's box reaches
// across the plane, no edge lies in it, or a point inside the face comes within tolerance (OCCT's then).
static bool resting_on_plane(const TopoDS_Face& fa, const TopoDS_Face& fb, std::vector<IntTools_Curve>& out, ExactBoxes& exact)
{
  const occ::handle<Geom_Plane> pa = occ::down_cast<Geom_Plane>(BRep_Tool::Surface(fa)), pb = occ::down_cast<Geom_Plane>(BRep_Tool::Surface(fb));
  if (pa.IsNull() == pb.IsNull())
    return false;
  const bool         p_first = !pa.IsNull();
  const TopoDS_Face& f       = p_first ? fb : fa;
  const gp_Pln       P       = (p_first ? pa : pb)->Pln();
  const double       t       = std::max(BRep_Tool::Tolerance(p_first ? fa : fb), Precision::Confusion());
  const occ::handle<Geom_Surface> sf = BRep_Tool::Surface(f);
  std::vector<IntTools_Curve>     found;
  for (TopExp_Explorer x(f, TopAbs_EDGE); x.More(); x.Next())
  {
    const TopoDS_Edge& e  = TopoDS::Edge(x.Current());
    const double       te = std::max(t, BRep_Tool::Tolerance(e));
    double             c0 = 0, c1 = 0, q0 = 0, q1 = 0;
    if (BRep_Tool::Degenerated(e))
      continue;
    const occ::handle<Geom_Curve> c = BRep_Tool::Curve(e, c0, c1);
    if (c.IsNull())
      return false;
    // (Its ends aside: an edge down to the plane touches it at one.)
    int in = 0;
    for (int k = 1; k < 16; ++k)
      in += std::abs(P.Distance(c->Value(c0 + (c1 - c0) * k / 16))) <= te;
    if (in == 0)
      continue;
    // (Partly in it: a touch OCCT's sections decide.)
    const occ::handle<Geom2d_Curve> on = BRep_Tool::CurveOnSurface(e, f, q0, q1);
    if (in < 15 || on.IsNull() || std::abs(q0 - c0) > 1e-12 || std::abs(q1 - c1) > 1e-12)
      return false;
    const occ::handle<Geom2d_Curve> on_p = GeomAPI::To2d(c, P);
    if (on_p.IsNull())
      return false;
    found.emplace_back(new Geom_TrimmedCurve(c, c0, c1), p_first ? on_p : on, p_first ? on : on_p, te);
  }
  if (found.empty())
    return false;
  const double slack = t + BRep_Tool::MaxTolerance(f, TopAbs_EDGE);
  const auto   reach = [&](const Bnd_Box& b, double& lo, double& hi) {
    double x0, y0, z0, x1, y1, z1;
    b.Get(x0, y0, z0, x1, y1, z1);
    lo = RealLast(), hi = RealFirst();
    for (int k = 0; k < 8; ++k)
    {
      const double d = P.SignedDistance(gp_Pnt(k & 1 ? x1 : x0, k & 2 ? y1 : y0, k & 4 ? z1 : z0));
      lo = std::min(lo, d);
      hi = std::max(hi, d);
    }
  };
  double lo = 0, hi = 0;
  // (Points of it already on both sides past the slack: its exact extent too, not worked out.)
  if (const Bnd_Box on = edge_points_box(f); !on.IsVoid())
  {
    reach(on, lo, hi);
    if (lo < -slack && hi > slack)
      return false;
  }
  // (On one side of it, by its own extent without tolerances: a B-spline's box by its poles reached 3.5 mm over a
  // grip face's plane.)
  const Bnd_Box box = exact.of(f);
  if (box.IsVoid())
    return false;
  reach(box, lo, hi);
  const bool   above = std::abs(lo) <= slack, below = std::abs(hi) <= slack;
  if (above == below)
    return false;
  // (Inside the face, away from its edges: a bump touching the plane there would be a section of its own.)
  double u0 = 0, u1 = 0, v0 = 0, v1 = 0;
  BRepTools::UVBounds(f, u0, u1, v0, v1);
  std::optional<BRepTopAdaptor_FClass2d> cls;
  for (int i = 1; i < 8; ++i)
    for (int j = 1; j < 8; ++j)
    {
      const gp_Pnt2d uv(u0 + (u1 - u0) * i / 8, v0 + (v1 - v0) * j / 8);
      if (std::abs(P.Distance(sf->Value(uv.X(), uv.Y()))) > 2 * slack)
        continue;
      if (!cls)
        cls.emplace(f, Precision::PConfusion());
      if (cls->Perform(uv) == TopAbs_IN)
        return false;
    }
  out.insert(out.end(), found.begin(), found.end());
  return true;
}

// Two spheres off each other's axes meet in a circle across the line through their centres: that circle, exact, its
// curves on the two spheres projected (OCCT's IntTools_FaceFace walked each such pair for 2-4 ms: cf-surface-pattern's
// stamp cuts, 609 sphere pairs a cut). None where they're apart; false where they're concentric or touch (OCCT's).
static bool sphere_sections(const TopoDS_Face& fa, const TopoDS_Face& fb, std::vector<IntTools_Curve>& out)
{
  TopLoc_Location                                  la, lb;
  const occ::handle<Geom_SphericalSurface>         sa = occ::down_cast<Geom_SphericalSurface>(BRep_Tool::Surface(fa, la));
  const occ::handle<Geom_SphericalSurface>         sb = occ::down_cast<Geom_SphericalSurface>(BRep_Tool::Surface(fb, lb));
  if (sa.IsNull() || sb.IsNull())
    return false;
  const gp_Sphere A = sa->Sphere().Transformed(la.Transformation()), B = sb->Sphere().Transformed(lb.Transformation());
  const gp_Vec    w(A.Location(), B.Location());
  const double    d = w.Magnitude(), ra = A.Radius(), rb = B.Radius();
  const double    tol = Precision::Confusion();
  if (d <= tol)
    return false;
  if (d > ra + rb + tol || d < std::abs(ra - rb) - tol)
    return true;
  if (d > ra + rb - tol || d < std::abs(ra - rb) + tol)
    return false;
  const double s   = (d * d + ra * ra - rb * rb) / (2 * d);
  const double rho = std::sqrt(std::max(0.0, ra * ra - s * s));
  const gp_Dir n(w);
  const occ::handle<Geom_Circle> circ = new Geom_Circle(gp_Ax2(A.Location().Translated(gp_Vec(n) * s), n), rho);
  // (OCCT's sections are its faces' parameter boxes': the circle's latitudes clear of a face's are no section there;
  // where they come within `band` of its bounds, or the face isn't a whole turn round, OCCT's.)
  const gp_Pnt c0   = circ->Location();
  const double band = 100 * tol;
  auto         inside = [&](const TopoDS_Face& f, const gp_Sphere& S) -> int {
    double u0, u1, v0, v1;
    BRepTools::UVBounds(f, u0, u1, v0, v1);
    if (u1 - u0 < 2 * M_PI - 1e-9)
      return -1;
    const gp_Dir z    = S.Position().Direction();
    const double hc   = gp_Vec(S.Location(), c0).Dot(gp_Vec(z));
    const double nz   = gp_Vec(n).Dot(gp_Vec(z));
    const double half = rho * std::sqrt(std::max(0.0, 1 - nz * nz));
    const double r    = S.Radius();
    const double lo = std::asin(std::clamp((hc - half) / r, -1.0, 1.0)), hi = std::asin(std::clamp((hc + half) / r, -1.0, 1.0));
    const double g = band / r;
    if (hi < v0 - g || lo > v1 + g)
      return 0;
    if (std::abs(lo - v0) <= g || std::abs(hi - v0) <= g || std::abs(lo - v1) <= g || std::abs(hi - v1) <= g)
      return -1;
    return 1;
  };
  const int ia = inside(fa, A), ib = inside(fb, B);
  if (ia < 0 || ib < 0)
    return false;
  if (ia == 0 || ib == 0)
    return true;
  // (Cut where it crosses either sphere's seam, as OCCT's: each piece's curves on the spheres within their parameter
  // boxes. Within `band` of a seam's plane without crossing it, OCCT's: the Boolean takes such a pass as touching the
  // face's edge (cf-surface-pattern's stamps: 2.3 um).)
  std::vector<double> cuts;
  const gp_Dir        e1 = circ->Position().XDirection(), e2 = circ->Position().YDirection();
  for (const gp_Sphere* S : {&A, &B})
  {
    const gp_Vec x(S->Position().XDirection()), y(S->Position().YDirection()), oc(S->Location(), c0);
    const double a = oc.Dot(y), b = rho * gp_Vec(e1).Dot(y), c = rho * gp_Vec(e2).Dot(y), R = std::hypot(b, c);
    if (std::abs(std::abs(a) - R) <= band)
      return false;
    if (std::abs(a) > R)
      continue;
    const double phi = std::atan2(c, b), w = std::acos(-a / R);
    for (const double t : {phi + w, phi - w})
    {
      const double xt = oc.Dot(x) + rho * (std::cos(t) * gp_Vec(e1).Dot(x) + std::sin(t) * gp_Vec(e2).Dot(x));
      if (xt <= tol)
        continue;
      cuts.push_back(std::fmod(std::fmod(t, 2 * M_PI) + 2 * M_PI, 2 * M_PI));
    }
  }
  std::sort(cuts.begin(), cuts.end());
  for (size_t k = 1; k < cuts.size(); ++k)
    if (cuts[k] - cuts[k - 1] <= 1e-9)
      return false;
  if (cuts.size() > 1 && cuts.front() + 2 * M_PI - cuts.back() <= 1e-9)
    return false;
  std::vector<std::pair<double, double>> arcs;
  for (size_t k = 0; k < cuts.size(); ++k)
    arcs.emplace_back(cuts[k], k + 1 < cuts.size() ? cuts[k + 1] : cuts[0] + 2 * M_PI);
  if (arcs.empty())
    arcs.emplace_back(0, 2 * M_PI);
  // (Each sphere's curve in its own frame, the piece brought back by its face's location, moved a turn so its middle
  // is in the face's parameters.)
  double reached = 1e-7;
  auto   on      = [&](const occ::handle<Geom_SphericalSurface>& S, const TopLoc_Location& L, const TopoDS_Face& f, double t0, double t1) -> occ::handle<Geom2d_Curve> {
    const occ::handle<Geom_Curve> c = L.IsIdentity() ? occ::handle<Geom_Curve>(circ) : occ::down_cast<Geom_Curve>(circ->Transformed(L.Transformation().Inverted()));
    double                        t = 1e-7;
    occ::handle<Geom2d_Curve>     r = GeomProjLib::Curve2d(c, t0, t1, S, t);
    if (r.IsNull())
      return r;
    reached = std::max(reached, t);
    double u0, u1, v0, v1;
    BRepTools::UVBounds(f, u0, u1, v0, v1);
    const double u = r->Value(0.5 * (t0 + t1)).X();
    r->Translate(gp_Vec2d(2 * M_PI * std::floor((u0 - u) / (2 * M_PI) + 1), 0));
    return r;
  };
  for (const auto& [t0, t1] : arcs)
  {
    const occ::handle<Geom2d_Curve> ca = on(sa, la, fa, t0, t1), cb = on(sb, lb, fb, t0, t1);
    if (ca.IsNull() || cb.IsNull())
      return false;
    const occ::handle<Geom_Curve> arc = cuts.empty() ? occ::handle<Geom_Curve>(circ) : occ::handle<Geom_Curve>(new Geom_TrimmedCurve(circ, t0, t1));
    out.emplace_back(arc, ca, cb, reached, reached);
  }
  return true;
}

// An extrusion against a cylinder across its direction, a sphere (c2-rings-loft's Extrude 5: a sketch's quadratic
// splines extruded across the ring) or a cone or surface of revolution about an axis across its direction
// (c2-valve-config's Extrude 3: the body's revolved profile, 23 of OCCT's walks, 5-21 ms each, and 68 empty cone pairs):
// each ruling p(u) + w d meets it where A w^2 + B w + C = 0 (|(p + w d - O) across the axis|^2 = r^2, r the cone's or
// the profile's radius at the ruling's height, a
// sphere's |p + w d - O|^2 = r^2), two branches, exact point by point; each run of a branch
// within the extrusion's heights and the other face's box (ends bisected between samples, 32 a span of the profile),
// cut where its angle passes the other surface's own seam (as OCCT's), interpolated. False where a run ends where the
// branches meet (a ruling tangent to the quadric) or crosses a knot of the profile.
static bool quadric_across(const Extruded& e, bool e_first, const TopoDS_Face& other, std::vector<IntTools_Curve>& out)
{
  occ::handle<Geom_Surface> s = BRep_Tool::Surface(other);
  while (const occ::handle<Geom_RectangularTrimmedSurface> t = occ::down_cast<Geom_RectangularTrimmedSurface>(s))
    s = t->BasisSurface();
  const occ::handle<Geom_CylindricalSurface> cy = occ::down_cast<Geom_CylindricalSurface>(s);
  const occ::handle<Geom_SphericalSurface>   sp = occ::down_cast<Geom_SphericalSurface>(s);
  const occ::handle<Geom_SurfaceOfRevolution> rv = occ::down_cast<Geom_SurfaceOfRevolution>(s);
  const occ::handle<Geom_ConicalSurface>      kc = occ::down_cast<Geom_ConicalSurface>(s);
  if (cy.IsNull() && sp.IsNull() && rv.IsNull() && kc.IsNull())
    return false;
  const gp_Cylinder Cy = cy.IsNull() ? gp_Cylinder() : cy->Cylinder();
  const gp_Sphere   Sp = sp.IsNull() ? gp_Sphere() : sp->Sphere();
  const gp_Cone     Kc = kc.IsNull() ? gp_Cone() : kc->Cone();
  const gp_Ax1      Ax = !rv.IsNull() ? rv->Axis() : !cy.IsNull() ? Cy.Axis() : !kc.IsNull() ? Kc.Axis() : gp_Ax1();
  const gp_XYZ      O  = !sp.IsNull() ? Sp.Location().XYZ() : Ax.Location().XYZ();
  const gp_XYZ      ax = !sp.IsNull() ? gp_XYZ() : Ax.Direction().XYZ();
  auto              across = [&](const gp_XYZ& v) { return !sp.IsNull() ? v : v - ax * v.Dot(ax); };
  const gp_XYZ      dd = across(e.d.XYZ());
  const double      A  = dd.SquareModulus();
  if (!(A > 1e-12))
    return false;
  double ou0 = 0, ou1 = 0, ov0 = 0, ov1 = 0;
  BRepTools::UVBounds(other, ou0, ou1, ov0, ov1);
  if (!(ou1 > ou0) || !(ov1 > ov0) || ou1 - ou0 > 2 * M_PI + 1e-9)
    return false;
  // A surface of revolution: the rulings across its axis (each at one height), its profile's height strictly one way
  // over the face's parameters (one point of it at a height), its radius and angle there.
  const occ::handle<Geom_Curve> prof = rv.IsNull() ? occ::handle<Geom_Curve>() : rv->BasisCurve();
  const gp_Dir                  ref  = Ax.Direction().IsParallel(gp::DX(), 1e-6) ? gp_Dir(gp::DY()) : gp_Dir(gp_Vec(Ax.Direction()).Crossed(gp_Vec(gp::DX())));
  const gp_Dir                  ref2(gp_Vec(Ax.Direction()).Crossed(gp_Vec(ref)));
  auto height = [&](double v) { return (prof->Value(v).XYZ() - O).Dot(ax); };
  double h0 = 0, h1 = 0;
  // (A cone's or revolution's rulings across its axis: each at one height.)
  if ((!rv.IsNull() || !kc.IsNull()) && std::abs(e.d.XYZ().Dot(ax)) > 1e-12)
    return false;
  if (!rv.IsNull())
  {
    if (prof.IsNull())
      return false;
    h0 = height(ov0), h1 = height(ov1);
    const int    m    = 256;
    const double sign = h1 > h0 ? 1 : -1;
    double       prev = h0;
    for (int j = 1; j <= m; ++j)
    {
      const double h = height(ov0 + (ov1 - ov0) * j / m);
      if (!((h - prev) * sign > 0))
        return false;
      prev = h;
    }
  }
  // (The profile's parameter at height h: Newton within a bracket that bisects where a step leaves it, from the last
  // one found; false outside the face's.)
  double last_v = 0.5 * (ov0 + ov1);
  auto   at_height = [&](double h, double& v) {
    if ((h - h0) * (h - h1) > 0)
      return false;
    const bool   up = h1 > h0;
    const double eps = 1e-15 * (1 + std::abs(ov0) + std::abs(ov1));
    double       a = ov0, b = ov1, x = last_v;
    for (int it = 0; it < 100; ++it)
    {
      gp_Pnt p;
      gp_Vec d1;
      prof->D1(x, p, d1);
      const double f = (p.XYZ() - O).Dot(ax) - h, df = d1.XYZ().Dot(ax);
      if (f == 0)
        break;
      ((f < 0) == up ? a : b) = x;
      double next = df != 0 ? x - f / df : 0.5 * (a + b);
      if (!(next > a && next < b))
        next = 0.5 * (a + b);
      const bool done = std::abs(next - x) <= eps || b - a <= eps;
      x               = next;
      if (done)
        break;
    }
    v = last_v = x;
    return true;
  };
  auto angle_of = [&](const gp_XYZ& x) { const gp_XYZ m = across(x - O); return std::atan2(m.Dot(ref2.XYZ()), m.Dot(ref.XYZ())); };
  // (A ruling's radius to meet: the cylinder's or sphere's, the cone's or the profile's at the ruling's height; false
  // past the profile's ends or the cone's apex.)
  auto radius_at = [&](double u, double& r) {
    if (!kc.IsNull())
    {
      r = Kc.RefRadius() + (e.c->Value(u).XYZ() - O).Dot(ax) * std::tan(Kc.SemiAngle());
      return r > 0;
    }
    if (rv.IsNull())
    {
      r = !cy.IsNull() ? Cy.Radius() : Sp.Radius();
      return r > 0;
    }
    double v = 0;
    if (!at_height((e.c->Value(u).XYZ() - O).Dot(ax), v))
      return false;
    r = across(prof->Value(v).XYZ() - O).Modulus();
    return r > 0;
  };
  const double ve = 1e-9 * std::max({1.0, std::abs(e.v0), std::abs(e.v1)}), oe = 1e-9 * std::max({1.0, std::abs(ov0), std::abs(ov1)});
  // (The other face's parameters of a point, as the surface gives them (a revolution's angle from its profile's).)
  auto raw_params = [&](const gp_Pnt& x, double& pu, double& pv) {
    if (!rv.IsNull())
    {
      if (!at_height((x.XYZ() - O).Dot(ax), pv))
        pv = (((x.XYZ() - O).Dot(ax) < std::min(h0, h1)) == (h1 > h0)) ? ov0 : ov1;
      pu = angle_of(x.XYZ()) - angle_of(prof->Value(pv).XYZ());
      pu -= 2 * M_PI * std::floor(pu / (2 * M_PI));
    }
    else if (!kc.IsNull())
      ElSLib::Parameters(Kc, x, pu, pv);
    else if (cy.IsNull())
      ElSLib::Parameters(Sp, x, pu, pv);
    else
      ElSLib::Parameters(Cy, x, pu, pv);
  };
  // (Its angle by whole turns into the face's box.)
  auto params_on = [&](const gp_Pnt& x, double& pu, double& pv) {
    raw_params(x, pu, pv);
    pu += 2 * M_PI * std::ceil((ou0 - 1e-9 - pu) / (2 * M_PI));
  };
  auto disc_at = [&](double u, double& B, double& C) {
    double r = 0;
    if (!radius_at(u, r))
      return -1.0;
    const gp_XYZ m = across(e.c->Value(u).XYZ() - O);
    B = 2 * m.Dot(dd), C = m.SquareModulus() - r * r;
    return B * B - 4 * A * C;
  };
  auto branch = [&](int k, double u, double& w) {
    double       B = 0, C = 0;
    const double disc = disc_at(u, B, C);
    if (!(disc >= 0))
      return false;
    w = (-B + k * std::sqrt(disc)) / (2 * A);
    return true;
  };
  auto valid = [&](int k, double u) {
    double w = 0;
    if (!branch(k, u, w) || w < e.v0 - ve || w > e.v1 + ve)
      return false;
    double pu = 0, pv = 0;
    params_on(e.c->Value(u).Translated(gp_Vec(e.d) * w), pu, pv);
    return pu <= ou1 + 1e-9 && pv >= ov0 - oe && pv <= ov1 + oe;
  };
  // (Meeting: the discriminant all but nought against B^2 there.)
  auto meeting = [&](double u) {
    double       B = 0, C = 0;
    const double disc = disc_at(u, B, C);
    return std::abs(disc) <= 1e-6 * std::max(B * B, std::abs(4 * A * C)) + 1e-300;
  };
  int spans = 0;
  for (int i = 1; i < e.c->NbKnots(); ++i)
    if (e.c->Knot(i + 1) > e.u0 && e.c->Knot(i) < e.u1)
      ++spans;
  const int                   n = std::max(256, 32 * spans);
  std::vector<IntTools_Curve> found;
  for (const int k : {-1, 1})
  {
    std::vector<std::pair<double, double>> runs;
    double                                 prev = e.u0, start = e.u0;
    bool                                   in = valid(k, e.u0);
    for (int j = 1; j <= n; ++j)
    {
      const double u = e.u0 + (e.u1 - e.u0) * j / n;
      if (valid(k, u) == in)
      {
        prev = u;
        continue;
      }
      double a = prev, b = u;
      for (int it = 0; it < 100 && b - a > 1e-15 * (1 + std::abs(e.u0) + std::abs(e.u1)); ++it)
      {
        const double mid = 0.5 * (a + b);
        (valid(k, mid) == in ? a : b) = mid;
      }
      const double cut = 0.5 * (a + b);
      if (in)
        runs.emplace_back(start, cut);
      start = cut, in = !in, prev = u;
    }
    if (in)
      runs.emplace_back(start, e.u1);
    // (Each run cut where the angle round the other surface's axis passes a whole turn, its own seam, as OCCT cuts its
    // curves whatever turn the face's angles start at: a curve each side.)
    auto raw = [&](double u) {
      double w = 0, pu = 0, pv = 0;
      branch(k, u, w);
      raw_params(e.c->Value(u).Translated(gp_Vec(e.d) * w), pu, pv);
      return pu;
    };
    std::vector<std::pair<double, double>> pieces;
    for (const auto& [a, b] : runs)
    {
      double    from = a;
      const int m    = 64;
      for (int j = 1; j <= m; ++j)
      {
        double       lo = a + (b - a) * (j - 1) / m, hi = a + (b - a) * j / m;
        const double p0 = raw(lo);
        if (std::abs(raw(hi) - p0) <= M_PI)
          continue;
        for (int it = 0; it < 100 && hi - lo > 1e-15 * (1 + std::abs(a) + std::abs(b)); ++it)
        {
          const double mid = 0.5 * (lo + hi);
          (std::abs(raw(mid) - p0) <= M_PI ? lo : hi) = mid;
        }
        pieces.emplace_back(from, 0.5 * (lo + hi));
        from = 0.5 * (lo + hi);
      }
      pieces.emplace_back(from, b);
    }
    for (const auto& [a, b] : pieces)
    {
      if (b - a <= 1e-12 * (e.u1 - e.u0))
        continue;
      // (Shorter than the confusion tolerance: a touch, no curve (genesis-trunk-hanger's fillet cuts: a ruling grazing a
      // cylinder for 0.1 nm, whose fit through points closer than its own tolerance threw).)
      {
        double wa = 0, wm = 0, wb = 0;
        if (branch(k, a, wa) && branch(k, 0.5 * (a + b), wm) && branch(k, b, wb))
        {
          const gp_Pnt pa = e.c->Value(a).Translated(gp_Vec(e.d) * wa), pm = e.c->Value(0.5 * (a + b)).Translated(gp_Vec(e.d) * wm), pb = e.c->Value(b).Translated(gp_Vec(e.d) * wb);
          if (pa.Distance(pm) + pm.Distance(pb) < Precision::Confusion())
            continue;
        }
      }
      if (meeting(a) || meeting(b))
        return false;
      // (Not across a knot of the profile: one interpolated curve follows its kinks too slowly.)
      for (int i = 2; i < e.c->NbKnots(); ++i)
        if (e.c->Knot(i) > a && e.c->Knot(i) < b)
          return false;
      // (Its angles on the turn its middle's are in the face's box: a piece from the seam starts on it.)
      double turn_at = 0, mv = 0;
      {
        double w = 0;
        branch(k, 0.5 * (a + b), w);
        params_on(e.c->Value(0.5 * (a + b)).Translated(gp_Vec(e.d) * w), turn_at, mv);
      }
      auto at = [&, k, turn_at](double u, gp_Pnt& x, gp_Pnt2d& g, gp_Pnt2d& c) {
        double w = 0;
        if (!branch(k, u, w))
          return false;
        x         = e.c->Value(u).Translated(gp_Vec(e.d) * w);
        double pu = 0, pv = 0;
        params_on(x, pu, pv);
        pu += 2 * M_PI * std::round((turn_at - pu) / (2 * M_PI));
        const gp_Pnt2d on_e = e.uv(u, w), on_o(pu, pv);
        g = e_first ? on_e : on_o;
        c = e_first ? on_o : on_e;
        return true;
      };
      IntTools_Curve ic;
      if (!interpolated(at, a, b, 8, ic))
        return false;
      found.push_back(ic);
    }
  }
  out.insert(out.end(), found.begin(), found.end());
  return true;
}

// noshape's own sections of faces `fa` and `fb`, as OCCT's IntTools_Curve gives them (the curve, its curves on `fa` and
// `fb` in their own parameters (the same parameter), its tolerance): an extrusion against a plane across its
// direction (the profile moved there), a cylinder along it or another extrusion along it (rulings where the profiles
// cross, seen along it). Exact, where OCCT's approximates; false where it isn't one of those (OCCT's then).
bool own_sections(const TopoDS_Face& fa, const TopoDS_Face& fb, std::vector<IntTools_Curve>& out)
{
  static const bool off = std::getenv("NOSHAPE_OWN_SECTIONS") != nullptr && std::string(std::getenv("NOSHAPE_OWN_SECTIONS")) == "0";
  if (off)
    return false;
  if (coaxial_sections(fa, fb, out))
    return true;
  out.clear();
  if (sphere_sections(fa, fb, out))
    return true;
  out.clear();
  if (plane_tube_sections(fa, fb, out))
    return true;
  out.clear();
  if (torus_sections(fa, fb, out))
    return true;
  const std::optional<Extruded> xa = extruded(fa), xb = extruded(fb);
  // A cone and a surface generated along its axis: that surface lifted onto it.
  const occ::handle<Geom_ConicalSurface> ka = occ::down_cast<Geom_ConicalSurface>(BRep_Tool::Surface(fa)), kb = occ::down_cast<Geom_ConicalSurface>(BRep_Tool::Surface(fb));
  if (!ka.IsNull() || !kb.IsNull())
  {
    const gp_Cone      K       = (!ka.IsNull() ? ka : kb)->Cone();
    const bool         g_first = ka.IsNull();
    const TopoDS_Face& g       = g_first ? fa : fb;
    IntTools_Curve     ic;
    if (const std::optional<Extruded>& x = g_first ? xa : xb)
    {
      // (Across its axis: each ruling at one height, meeting the cone's circle there.)
      if (std::abs(x->d.Dot(K.Axis().Direction())) <= 1e-12)
        return quadric_across(*x, g_first, g_first ? fb : fa, out);
      if (!lifted(K, [&](double u) { return x->c->Value(u); }, x->d, [&](double u, double s) { return x->uv(u, s); }, x->u0, x->u1, std::max(32, 8 * (x->c->NbKnots() - 1)), g_first, ic))
        return false;
      out.push_back(ic);
      return true;
    }
    if (const occ::handle<Geom_CylindricalSurface> cy = occ::down_cast<Geom_CylindricalSurface>(BRep_Tool::Surface(g)))
    {
      const gp_Cylinder Y = cy->Cylinder();
      double            a0 = 0, a1 = 0, h0 = 0, h1 = 0;
      BRepTools::UVBounds(g, a0, a1, h0, h1);
      if (!lifted(K, [&](double a) { return ElSLib::Value(a, 0, Y); }, Y.Axis().Direction(), [](double a, double s) { return gp_Pnt2d(a, s); }, a0, a1, 64, g_first, ic))
        return false;
      out.push_back(ic);
      return true;
    }
    return false;
  }
  if (!xa && !xb)
    return false;
  const bool                      e_first = xa.has_value();
  const Extruded&                 e       = e_first ? *xa : *xb;
  const TopoDS_Face&              other   = e_first ? fb : fa;
  const occ::handle<Geom_Surface> so      = BRep_Tool::Surface(other);
  const gp_Ax2                    frame(gp::Origin(), e.d);
  const double                    along   = 1e-12;
  // A plane across it: the profile, if it lies across the direction too, moved to the plane's height.
  if (const occ::handle<Geom_Plane> pl = occ::down_cast<Geom_Plane>(so))
  {
    const gp_Pln P = pl->Pln();
    const gp_Dir n = P.Axis().Direction();
    // Along the plane (the direction in it): rulings where the profile, seen along the direction, crosses the plane's
    // trace (exact lines, as Parasolid's, where OCCT's approximates them: an imported wall's window cut 0.6 um bowed).
    if (std::abs(n.Dot(e.d)) <= along)
    {
      const gp_Vec   w(frame.Location(), P.Location());
      const gp_Dir   across = n.Crossed(e.d);
      const gp_Pnt2d o(w.Dot(gp_Vec(frame.XDirection())), w.Dot(gp_Vec(frame.YDirection())));
      std::vector<std::pair<double, double>> at;
      if (!crossings2d(new Geom2d_Line(o, gp_Dir2d(across.Dot(frame.XDirection()), across.Dot(frame.YDirection()))), flat(e.c, frame), at))
        return false;
      const gp_Dir2d up(e.d.Dot(P.XAxis().Direction()), e.d.Dot(P.YAxis().Direction()));
      for (const auto& [_, u] : at)
      {
        if (u < e.u0 - 1e-9 || u > e.u1 + 1e-9)
          continue;
        double pu = 0, pv = 0;
        ElSLib::Parameters(P, e.c->Value(u), pu, pv);
        out.push_back(ruling(e, u, new Geom2d_Line(gp_Pnt2d(pu, pv), up), e_first));
      }
      return true;
    }
    if (std::abs(std::abs(n.Dot(e.d)) - 1) > along)
      return false;
    const double h = gp_Vec(e.c->Pole(1).XYZ()).Dot(gp_Vec(e.d));
    for (int i = 2; i <= e.c->NbPoles(); ++i)
      if (std::abs(gp_Vec(e.c->Pole(i).XYZ()).Dot(gp_Vec(e.d)) - h) > 1e-10)
        return false;
    double v = gp_Vec(P.Location().XYZ()).Dot(gp_Vec(e.d)) - h;
    if (v < e.v0 - Precision::Confusion() || v > e.v1 + Precision::Confusion())
      return true;
    v = std::clamp(v, e.v0, e.v1);
    occ::handle<Geom_BSplineCurve> moved = occ::down_cast<Geom_BSplineCurve>(e.c->Copy());
    moved->Translate(gp_Vec(e.d) * v);
    const occ::handle<Geom_Curve>   curve = new Geom_TrimmedCurve(moved, e.u0, e.u1);
    const occ::handle<Geom2d_Curve> on_e  = on_profile(e, v);
    const occ::handle<Geom2d_Curve> on_p  = flat(moved, P.Position().Ax2());
    out.emplace_back(curve, e_first ? on_e : on_p, e_first ? on_p : on_e, Precision::Confusion());
    return true;
  }
  // A cylinder along it: rulings where the profile crosses its circle.
  if (const occ::handle<Geom_CylindricalSurface> cs = occ::down_cast<Geom_CylindricalSurface>(so))
  {
    const gp_Cylinder C = cs->Cylinder();
    const double      up = C.Axis().Direction().Dot(e.d);
    if (std::abs(std::abs(up) - 1) > along)
      return quadric_across(e, e_first, other, out);
    const gp_Vec   w(frame.Location(), C.Location());
    const gp_Pnt2d centre(w.Dot(gp_Vec(frame.XDirection())), w.Dot(gp_Vec(frame.YDirection())));
    std::vector<std::pair<double, double>> at;
    if (!crossings2d(new Geom2d_Circle(gp_Ax2d(centre, gp_Dir2d(1, 0)), C.Radius()), flat(e.c, frame), at))
      return false;
    for (const auto& [_, u] : at)
    {
      if (u < e.u0 - 1e-9 || u > e.u1 + 1e-9)
        continue;
      double a = 0, h0 = 0;
      ElSLib::Parameters(C, e.c->Value(u), a, h0);
      out.push_back(ruling(e, u, new Geom2d_Line(gp_Pnt2d(a, h0), gp_Dir2d(0, up > 0 ? 1 : -1)), e_first));
    }
    return true;
  }
  if (!occ::down_cast<Geom_SphericalSurface>(so).IsNull() || !occ::down_cast<Geom_SurfaceOfRevolution>(so).IsNull())
    return quadric_across(e, e_first, other, out);
  // Another extrusion along it: rulings where the profiles cross.
  if (xa && xb)
  {
    const double same = xa->d.Dot(xb->d);
    if (std::abs(std::abs(same) - 1) > along)
      return false;
    std::vector<std::pair<double, double>> at;
    if (!crossings2d(flat(xa->c, frame), flat(xb->c, frame), at))
      return false;
    for (const auto& [ua, ub] : at)
    {
      if (ua < xa->u0 - 1e-9 || ua > xa->u1 + 1e-9 || ub < xb->u0 - 1e-9 || ub > xb->u1 + 1e-9)
        continue;
      const double w0 = gp_Vec(xb->c->Value(ub), xa->c->Value(ua)).Dot(gp_Vec(xb->d));
      out.push_back(ruling(*xa, ua, on_ruling(*xb, ub, w0, same > 0 ? 1 : -1, xa->v0, xa->v1), true));
    }
    return true;
  }
  return false;
}

// A face's surface over its UV box (a thousandth wider each way) as a B-spline, and its poles, which hold it (weights
// positive). Exact conversions of surfaces periodic neither way only: planes, Béziers and B-splines, extrusions of
// lines, Bézier and B-spline curves.
struct Hull
{
  occ::handle<Geom_BSplineSurface> s;
  std::vector<gp_XYZ>              p;
  int                              depth = 0;
};

static void hull_poles(Hull& h)
{
  const NCollection_Array2<gp_Pnt>& p = h.s->Poles();
  h.p.clear();
  for (int i = p.LowerRow(); i <= p.UpperRow(); ++i)
    for (int j = p.LowerCol(); j <= p.UpperCol(); ++j)
      h.p.push_back(p(i, j).XYZ());
}

static std::optional<Hull> face_hull(const TopoDS_Face& f)
{
  TopLoc_Location           loc;
  occ::handle<Geom_Surface> s = BRep_Tool::Surface(f, loc);
  if (s.IsNull())
    return std::nullopt;
  while (const occ::handle<Geom_RectangularTrimmedSurface> r = occ::down_cast<Geom_RectangularTrimmedSurface>(s))
    s = r->BasisSurface();
  const GeomAbs_SurfaceType t = GeomAdaptor_Surface(s).GetType();
  if (t != GeomAbs_Plane && t != GeomAbs_BezierSurface && t != GeomAbs_BSplineSurface && t != GeomAbs_SurfaceOfExtrusion)
    return std::nullopt;
  if (s->IsUPeriodic() || s->IsVPeriodic())
    return std::nullopt;
  if (t == GeomAbs_SurfaceOfExtrusion)
  {
    occ::handle<Geom_Curve> c = occ::down_cast<Geom_SurfaceOfLinearExtrusion>(s)->BasisCurve();
    while (const occ::handle<Geom_TrimmedCurve> r = occ::down_cast<Geom_TrimmedCurve>(c))
      c = r->BasisCurve();
    const GeomAbs_CurveType ct = GeomAdaptor_Curve(c).GetType();
    if (ct != GeomAbs_Line && ct != GeomAbs_BezierCurve && ct != GeomAbs_BSplineCurve)
      return std::nullopt;
  }
  double u0 = 0, u1 = 0, v0 = 0, v1 = 0, su0 = 0, su1 = 0, sv0 = 0, sv1 = 0;
  BRepTools::UVBounds(f, u0, u1, v0, v1);
  s->Bounds(su0, su1, sv0, sv1);
  const double du = 1e-3 * (u1 - u0), dv = 1e-3 * (v1 - v0);
  u0 -= du, u1 += du, v0 -= dv, v1 += dv;
  u0 = std::max(u0, su0), u1 = std::min(u1, su1), v0 = std::max(v0, sv0), v1 = std::min(v1, sv1);
  if (!(u1 > u0) || !(v1 > v0))
    return std::nullopt;
  Hull h;
  try
  {
    h.s = GeomConvert::SurfaceToBSplineSurface(new Geom_RectangularTrimmedSurface(s, u0, u1, v0, v1));
  }
  catch (const Standard_Failure&)
  {
    return std::nullopt;
  }
  if (h.s.IsNull())
    return std::nullopt;
  // (Our own copy: a conversion may hand back the face's surface, which other threads evaluate and this moves.)
  h.s = occ::down_cast<Geom_BSplineSurface>(h.s->Copy());
  if (h.s->IsURational() || h.s->IsVRational())
    for (int i = 1; i <= h.s->NbUPoles(); ++i)
      for (int j = 1; j <= h.s->NbVPoles(); ++j)
        if (!(h.s->Weight(i, j) > 0))
          return std::nullopt;
  if (!loc.IsIdentity())
    h.s->Transform(loc.Transformation());
  hull_poles(h);
  return h;
}

// A patch halved across its longer direction (its control polygon's longest column or row: a closed row's ends meet).
static std::array<Hull, 2> hull_halves(const Hull& h)
{
  const int nu = h.s->NbUPoles(), nv = h.s->NbVPoles();
  double    lu = 0, lv = 0;
  for (int j = 0; j < nv; ++j)
  {
    double l = 0;
    for (int i = 1; i < nu; ++i)
      l += (h.p[static_cast<size_t>(i * nv + j)] - h.p[static_cast<size_t>((i - 1) * nv + j)]).Modulus();
    lu = std::max(lu, l);
  }
  for (int i = 0; i < nu; ++i)
  {
    double l = 0;
    for (int j = 1; j < nv; ++j)
      l += (h.p[static_cast<size_t>(i * nv + j)] - h.p[static_cast<size_t>(i * nv + j - 1)]).Modulus();
    lv = std::max(lv, l);
  }
  double u0 = 0, u1 = 0, v0 = 0, v1 = 0;
  h.s->Bounds(u0, u1, v0, v1);
  std::array<Hull, 2> out;
  for (int k = 0; k < 2; ++k)
  {
    out[k].s     = occ::down_cast<Geom_BSplineSurface>(h.s->Copy());
    out[k].depth = h.depth + 1;
    if (lu >= lv)
      out[k].s->Segment(k == 0 ? u0 : (u0 + u1) / 2, k == 0 ? (u0 + u1) / 2 : u1, v0, v1);
    else
      out[k].s->Segment(u0, u1, k == 0 ? v0 : (v0 + v1) / 2, k == 0 ? (v0 + v1) / 2 : v1);
    hull_poles(out[k]);
  }
  return out;
}

// Faces apart by more than twice their tolerances where neither their boxes nor a slab shows it (c2-hunting-knife's
// Chamfer 1: a blade face and the chamfer's B-spline 21 um apart across a slanted gap, 55 ms of OCCT's marching for no
// curve): two patches (face_hull) are apart when their poles are, along an axis, either patch's normal at its middle,
// or the line between their poles' centres; else the larger is halved across its longer direction and each half
// tried, the closest pair first, up to 400 halvings. Only "apart" is proved: anything else is OCCT's.
static bool hulls_apart(const TopoDS_Face& fa, const TopoDS_Face& fb)
{
  // (The faces' own tolerances: this stands for their face / face section only, whose curves lie on both surfaces; their
  // edges and vertices are met as their own tolerances say elsewhere. c2-hunting-knife's Mirror 1: a blade face and its
  // image 21.6 um apart, their 5 um vertices 11 um apart, 79 ms of OCCT's marching for no curve.)
  const double margin = 2 * (BRep_Tool::Tolerance(fa) + BRep_Tool::Tolerance(fb)) + Precision::Confusion();
  // (A vertex of one within the margin of one of the other's: touching there, as far as this can tell.)
  std::vector<gp_Pnt> vb;
  for (TopExp_Explorer x(fb, TopAbs_VERTEX); x.More(); x.Next())
    vb.push_back(BRep_Tool::Pnt(TopoDS::Vertex(x.Current())));
  for (TopExp_Explorer x(fa, TopAbs_VERTEX); x.More(); x.Next())
  {
    const gp_Pnt p = BRep_Tool::Pnt(TopoDS::Vertex(x.Current()));
    for (const gp_Pnt& q : vb)
      if (p.SquareDistance(q) <= margin * margin)
        return false;
  }
  std::optional<Hull> ha = face_hull(fa), hb = face_hull(fb);
  if (!ha || !hb)
    return false;
  const auto normal = [](const Hull& h) {
    double u0 = 0, u1 = 0, v0 = 0, v1 = 0;
    h.s->Bounds(u0, u1, v0, v1);
    gp_Pnt p;
    gp_Vec du, dv;
    h.s->D1((u0 + u1) / 2, (v0 + v1) / 2, p, du, dv);
    return du.Crossed(dv).XYZ();
  };
  const auto centre = [](const Hull& h) {
    gp_XYZ c(0, 0, 0);
    for (const gp_XYZ& q : h.p)
      c += q;
    return c / static_cast<double>(h.p.size());
  };
  // How far apart two patches' poles are, at least (the largest gap along those axes; below 0: not shown apart).
  const auto gap = [&](const Hull& a, const Hull& b) {
    const gp_XYZ axes[] = {gp_XYZ(1, 0, 0), gp_XYZ(0, 1, 0), gp_XYZ(0, 0, 1), centre(b) - centre(a), normal(a), normal(b)};
    double       best = -1e300;
    for (gp_XYZ n : axes)
    {
      const double len = n.Modulus();
      if (!(len > 1e-300))
        continue;
      n /= len;
      double a0 = 1e300, a1 = -1e300, b0 = 1e300, b1 = -1e300;
      for (const gp_XYZ& q : a.p)
        a0 = std::min(a0, q.Dot(n)), a1 = std::max(a1, q.Dot(n));
      for (const gp_XYZ& q : b.p)
        b0 = std::min(b0, q.Dot(n)), b1 = std::max(b1, q.Dot(n));
      best = std::max({best, b0 - a1, a0 - b1});
    }
    return best;
  };
  const auto size = [](const Hull& h) {
    Bnd_Box box;
    for (const gp_XYZ& q : h.p)
      box.Add(gp_Pnt(q));
    return box.SquareExtent();
  };
  // A patch's corners (its corner poles: a B-spline's own points there) and middle.
  const auto points = [](const Hull& h) {
    double u0 = 0, u1 = 0, v0 = 0, v1 = 0;
    h.s->Bounds(u0, u1, v0, v1);
    const int nv = h.s->NbVPoles();
    return std::array<gp_XYZ, 5>{h.p.front(), h.p[static_cast<size_t>(nv - 1)], h.p[h.p.size() - static_cast<size_t>(nv)], h.p.back(), h.s->Value((u0 + u1) / 2, (v0 + v1) / 2).XYZ()};
  };
  const auto close_by = [&](const Hull& a, const Hull& b) {
    const std::array<gp_XYZ, 5> pa = points(a), pb = points(b);
    for (const gp_XYZ& p : pa)
      for (const gp_XYZ& q : pb)
        if ((p - q).SquareModulus() <= margin * margin)
          return true;
    return false;
  };
  // (A patch whose parameters span next to nothing either way: no halving it further.)
  const auto narrow = [](const Hull& h) {
    double u0 = 0, u1 = 0, v0 = 0, v1 = 0;
    h.s->Bounds(u0, u1, v0, v1);
    return u1 - u0 <= 1e-9 * std::max(1.0, std::abs(u0)) || v1 - v0 <= 1e-9 * std::max(1.0, std::abs(v0));
  };
  // (Past 8 halvings, each patch's surface points (corners, middle) beyond the other's poles on both sides along its
  // middle normal by more than the margin: crossing, as far as this can tell. A knurl's crossing B-splines ran out the
  // 400 halvings, k25-15's 532 pairs 473 ms; the knife's apart pairs are shown by then.)
  const auto straddles = [&](const Hull& a, const Hull& b) {
    gp_XYZ       n   = normal(a);
    const double len = n.Modulus();
    if (!(len > 1e-300))
      return false;
    n /= len;
    double lo = 1e300, hi = -1e300;
    for (const gp_XYZ& q : a.p)
      lo = std::min(lo, q.Dot(n)), hi = std::max(hi, q.Dot(n));
    bool above = false, below = false;
    for (const gp_XYZ& q : points(b))
      above = above || q.Dot(n) > hi + margin, below = below || q.Dot(n) < lo - margin;
    return above && below;
  };
  const auto crossing = [&](const Hull& a, const Hull& b) { return std::min(a.depth, b.depth) >= 8 && straddles(a, b) && straddles(b, a); };
  // The closest pair first (by its gap), so a touching pair's patches shrink to the margin soon.
  struct Pair
  {
    double gap;
    Hull   a, b;
  };
  const auto later = [](const Pair& x, const Pair& y) { return x.gap > y.gap; };
  std::vector<Pair> todo;
  const auto        push = [&](Hull&& a, Hull&& b) {
    const double g = gap(a, b);
    if (g > margin)
      return;
    todo.push_back(Pair{g, std::move(a), std::move(b)});
    std::push_heap(todo.begin(), todo.end(), later);
  };
  int left = 400;
  try
  {
    push(std::move(*ha), std::move(*hb));
    while (!todo.empty())
    {
      std::pop_heap(todo.begin(), todo.end(), later);
      Pair x = std::move(todo.back());
      todo.pop_back();
      // (Points of the surfaces (the patches' corners and middles) within the margin, patches within the margin both,
      // or halved 30 times: touching, as far as this can tell.)
      const double sa = size(x.a), sb = size(x.b);
      if (--left < 0 || crossing(x.a, x.b) || close_by(x.a, x.b) || (sa <= 16 * margin * margin && sb <= 16 * margin * margin) || std::max(x.a.depth, x.b.depth) >= 30 || narrow(x.a) || narrow(x.b))
        return false;
      if (sa >= sb)
        for (Hull& h : hull_halves(x.a))
          push(std::move(h), Hull(x.b));
      else
        for (Hull& h : hull_halves(x.b))
          push(Hull(x.a), std::move(h));
    }
  }
  catch (const Standard_Failure&)
  {
    return false;
  }
  return true;
}

// A face of revolution and a face its revolved curve passes by (c2-valve-config's body, a B-spline revolved, against its
// pattern's drafted holes: 4-16 ms of OCCT's marching a pair for no curve): seen round the axis, (distance from it,
// height along it), the other face's box clear of every piece's box of the curve over the face's v range, by more than
// hulls_apart's margin (boxes in the axis's frame: a box's square there holds the shape, so this only proves "apart").
static bool apart_round_axis(const TopoDS_Face& fa, const TopoDS_Face& fb)
{
  const double margin = 2 * (BRep_Tool::Tolerance(fa) + BRep_Tool::Tolerance(fb)) + Precision::Confusion();
  for (const bool a_round : {true, false})
  {
    const BRepAdaptor_Surface s(a_round ? fa : fb, true);
    if (s.GetType() != GeomAbs_SurfaceOfRevolution)
      continue;
    const gp_Ax3  frame(s.AxeOfRevolution().Location(), s.AxeOfRevolution().Direction());
    gp_Trsf       to;
    to.SetTransformation(frame);
    // (Distance from the axis and height ranges of a box's square in the axis's frame.)
    struct Shadow
    {
      double r0, r1, z0, z1;
    };
    auto shadow = [&](const Bnd_Box& b) {
      double x0 = 0, y0 = 0, z0 = 0, x1 = 0, y1 = 0, z1 = 0;
      b.Get(x0, y0, z0, x1, y1, z1);
      Bnd_Box l;
      for (int k = 0; k < 8; ++k)
        l.Add(gp_Pnt(k & 1 ? x1 : x0, k & 2 ? y1 : y0, k & 4 ? z1 : z0).Transformed(to));
      l.Get(x0, y0, z0, x1, y1, z1);
      const double dx = x0 > 0 ? x0 : x1 < 0 ? -x1 : 0, dy = y0 > 0 ? y0 : y1 < 0 ? -y1 : 0;
      return Shadow{std::hypot(dx, dy), std::hypot(std::max(-x0, x1), std::max(-y0, y1)), z0, z1};
    };
    Bnd_Box other;
    BRepBndLib::AddOptimal(a_round ? fb : fa, other, false, false);
    if (other.IsVoid())
      return false;
    const Shadow o = shadow(other);
    const occ::handle<Adaptor3d_Curve> c = s.BasisCurve();
    const double v0 = s.FirstVParameter(), v1 = s.LastVParameter();
    if (c.IsNull() || !(v1 > v0) || Precision::IsInfinite(v0) || Precision::IsInfinite(v1))
      return false;
    const int n = 32;
    for (int k = 0; k < n; ++k)
    {
      Bnd_Box piece;
      BndLib_Add3dCurve::AddOptimal(*c, v0 + (v1 - v0) * k / n, v0 + (v1 - v0) * (k + 1) / n, 0, piece);
      const Shadow p = shadow(piece);
      if (p.r0 <= o.r1 + margin && o.r0 <= p.r1 + margin && p.z0 <= o.z1 + margin && o.z0 <= p.z1 + margin)
        return false;
    }
    return true;
  }
  return false;
}

// A cylinder, cone, sphere or torus face and a free-form one (face_hull) apart where every piece of the latter's hull,
// halved as hulls_apart's, is in the former's axis frame off its face's heights, distances from the axis or angles,
// or farther from its surface than the margin (c2-config-parts-nuts' thread against its nut's chamfers and rounds: 40
// of OCCT's marchings, ~7 ms each, for no curve). Only "apart" is proved: anything else is OCCT's.
static bool apart_from_round(const TopoDS_Face& fa, const TopoDS_Face& fb)
{
  const double margin = 2 * (BRep_Tool::Tolerance(fa) + BRep_Tool::Tolerance(fb)) + Precision::Confusion();
  for (const bool a_round : {true, false})
  {
    const TopoDS_Face&        rf = a_round ? fa : fb;
    const BRepAdaptor_Surface s(rf, false);
    const GeomAbs_SurfaceType t = s.GetType();
    if (t != GeomAbs_Cylinder && t != GeomAbs_Cone && t != GeomAbs_Sphere && t != GeomAbs_Torus)
      continue;
    std::optional<Hull> hull = face_hull(a_round ? fb : fa);
    if (!hull)
      return false;
    const gp_Ax3 pos = t == GeomAbs_Cylinder ? s.Cylinder().Position() : t == GeomAbs_Cone ? s.Cone().Position() : t == GeomAbs_Sphere ? s.Sphere().Position() : s.Torus().Position();
    double       u0 = 0, u1 = 0, v0 = 0, v1 = 0;
    BRepTools::UVBounds(rf, u0, u1, v0, v1);
    // (Cos and sin of the angles over [a, b]: their ends and the quarter turns between.)
    const auto trig = [](double a, double b, double& clo, double& chi, double& slo, double& shi) {
      clo = std::min(std::cos(a), std::cos(b)), chi = std::max(std::cos(a), std::cos(b));
      slo = std::min(std::sin(a), std::sin(b)), shi = std::max(std::sin(a), std::sin(b));
      for (double q = std::ceil(a / (M_PI / 2)) * (M_PI / 2); q <= b; q += M_PI / 2)
      {
        const long k = std::lround(q / (M_PI / 2)) % 4;
        const int  m = static_cast<int>(k < 0 ? k + 4 : k);
        if (m == 0)
          chi = 1;
        else if (m == 1)
          shi = 1;
        else if (m == 2)
          clo = -1;
        else
          slo = -1;
      }
    };
    // (The face's distances from the axis and heights; the surface's big and small radius, its slope.)
    double rlo = 0, rhi = 0, zlo = 0, zhi = 0, big = 0, small = 0, slope = 0, cos_a = 1;
    if (t == GeomAbs_Cylinder)
      big = s.Cylinder().Radius(), rlo = rhi = big, zlo = v0, zhi = v1;
    else if (t == GeomAbs_Cone)
    {
      big = s.Cone().RefRadius(), slope = std::tan(s.Cone().SemiAngle()), cos_a = std::cos(s.Cone().SemiAngle());
      zlo = v0 * cos_a, zhi = v1 * cos_a;
      rlo = std::min(big + zlo * slope, big + zhi * slope), rhi = std::max(big + zlo * slope, big + zhi * slope);
      if (!(rlo >= 0))
        return false;
    }
    else
    {
      double clo = 0, chi = 0, slo = 0, shi = 0;
      trig(v0, v1, clo, chi, slo, shi);
      big = t == GeomAbs_Sphere ? 0 : s.Torus().MajorRadius(), small = t == GeomAbs_Sphere ? s.Sphere().Radius() : s.Torus().MinorRadius();
      if (t == GeomAbs_Torus && !(big > small))
        return false;
      rlo = big + small * clo, rhi = big + small * chi, zlo = small * slo, zhi = small * shi;
    }
    if (!(u1 > u0) || !(v1 > v0) || Precision::IsInfinite(zlo) || Precision::IsInfinite(zhi))
      return false;
    gp_Trsf to;
    to.SetTransformation(pos);
    const bool turns = pos.Direct() && u1 - u0 < 2 * M_PI;
    // (A piece apart: its poles' box in the axis frame, its distances from the axis and heights against the face's,
    // its angles against the face's, its distance from the surface's section through the axis.)
    const auto apart = [&](const Hull& h) {
      double x0 = 1e300, y0 = 1e300, z0 = 1e300, x1 = -1e300, y1 = -1e300, z1 = -1e300;
      for (const gp_XYZ& q : h.p)
      {
        gp_XYZ l = q;
        to.Transforms(l);
        x0 = std::min(x0, l.X()), y0 = std::min(y0, l.Y()), z0 = std::min(z0, l.Z());
        x1 = std::max(x1, l.X()), y1 = std::max(y1, l.Y()), z1 = std::max(z1, l.Z());
      }
      const double dx = x0 > 0 ? x0 : x1 < 0 ? -x1 : 0, dy = y0 > 0 ? y0 : y1 < 0 ? -y1 : 0;
      const double r0 = std::hypot(dx, dy), r1 = std::hypot(std::max(-x0, x1), std::max(-y0, y1));
      if (r0 > rhi + margin || r1 < rlo - margin || z0 > zhi + margin || z1 < zlo - margin)
        return true;
      if (turns && r0 > margin)
      {
        const double mid = std::atan2(0.5 * (y0 + y1), 0.5 * (x0 + x1));
        double       a0 = 1e300, a1 = -1e300;
        for (int k = 0; k < 4; ++k)
        {
          const double a = std::remainder(std::atan2(k & 2 ? y1 : y0, k & 1 ? x1 : x0) - mid, 2 * M_PI);
          a0 = std::min(a0, a), a1 = std::max(a1, a);
        }
        const double widen = std::asin(std::min(1.0, margin / r0)) + 1e-12;
        const double f0 = u0 - widen, f1 = u1 + widen, shift = 2 * M_PI * std::floor((mid + a0 - f0) / (2 * M_PI));
        if (f1 - f0 < 2 * M_PI && mid + a0 > f1 + shift && mid + a1 < f0 + shift + 2 * M_PI)
          return true;
      }
      const auto off0 = [](double lo, double hi) { return lo > 0 ? lo : hi < 0 ? -hi : 0.0; };
      double     lo = 0, hi = 0;
      if (t == GeomAbs_Cylinder)
        lo = r0 - big, hi = r1 - big;
      else if (t == GeomAbs_Cone)
      {
        const double a = big + z0 * slope, b = big + z1 * slope;
        lo = (r0 - std::max(a, b)) * cos_a, hi = (r1 - std::min(a, b)) * cos_a;
      }
      else
      {
        const double q0 = r0 - big, q1 = r1 - big;
        lo = std::hypot(off0(q0, q1), off0(z0, z1)) - small;
        hi = std::hypot(std::max(std::abs(q0), std::abs(q1)), std::max(std::abs(z0), std::abs(z1))) - small;
      }
      return lo > margin || hi < -margin;
    };
    const auto size = [](const Hull& h) {
      Bnd_Box box;
      for (const gp_XYZ& q : h.p)
        box.Add(gp_Pnt(q));
      return box.SquareExtent();
    };
    std::vector<Hull> todo;
    todo.push_back(std::move(*hull));
    int left = 1000;
    try
    {
      while (!todo.empty())
      {
        Hull h = std::move(todo.back());
        todo.pop_back();
        if (apart(h))
          continue;
        if (--left < 0 || h.depth >= 30 || size(h) <= 16 * margin * margin)
          return false;
        for (Hull& half : hull_halves(h))
          todo.push_back(std::move(half));
      }
    }
    catch (const Standard_Failure&)
    {
      return false;
    }
    return true;
  }
  return false;
}

// A plane against a ruled B-spline side with one of its rails in the plane, clear of the plane's face (a wedge swept about
// a quarter tube's axis against the tube's flat sides: OCCT's intersection finds nothing there, bool-corpus's bent-tube
// cuts). Along a ruling the distance goes evenly from one rail to the other: beside the rail in the plane, the section is
// the ruling where the other rail crosses it, one at most where its poles change sides once. False for anything else.
static bool plane_ruled_sections(const TopoDS_Face& fa, const TopoDS_Face& fb, std::vector<IntTools_Curve>& out)
{
  const occ::handle<Geom_Plane> pa = occ::down_cast<Geom_Plane>(BRep_Tool::Surface(fa)), pb = occ::down_cast<Geom_Plane>(BRep_Tool::Surface(fb));
  if (pa.IsNull() == pb.IsNull())
    return false;
  const bool                 p_first = !pa.IsNull();
  const TopoDS_Face &        fp = p_first ? fa : fb, &fr = p_first ? fb : fa;
  occ::handle<Geom_Surface>  base = BRep_Tool::Surface(fr);
  while (const occ::handle<Geom_RectangularTrimmedSurface> t = occ::down_cast<Geom_RectangularTrimmedSurface>(base))
    base = t->BasisSurface();
  const occ::handle<Geom_BSplineSurface> S = occ::down_cast<Geom_BSplineSurface>(base);
  if (S.IsNull() || S->IsURational() || S->IsVRational() || S->IsUPeriodic() || S->IsVPeriodic())
    return false;
  const bool across_u = S->UDegree() == 1 && S->NbUPoles() == 2;
  if (!across_u && !(S->VDegree() == 1 && S->NbVPoles() == 2))
    return false;
  const gp_Pln P = (p_first ? pa : pb)->Pln();
  const gp_XYZ n = P.Axis().Direction().XYZ();
  const double d = n.Dot(P.Location().XYZ()), in_plane = 1e-8, clear = 10 * Precision::Confusion();
  const int    count = across_u ? S->NbVPoles() : S->NbUPoles();
  auto         pole  = [&](int rail, int i) { return across_u ? S->Pole(rail, i) : S->Pole(i, rail); };
  auto         flat  = [&](int rail) {
    for (int i = 1; i <= count; ++i)
      if (std::abs(n.Dot(pole(rail, i).XYZ()) - d) > in_plane)
        return false;
    return true;
  };
  const int rail = flat(1) ? 1 : flat(2) ? 2 : 0;
  if (rail == 0 || flat(3 - rail))
    return false;
  Bnd_Box face_box, rail_box;
  BRepBndLib::AddOptimal(fp, face_box, false, true);
  for (int i = 1; i <= count; ++i)
    rail_box.Add(pole(rail, i));
  if (face_box.IsVoid() || face_box.Distance(rail_box) <= clear)
    return false;
  int    changes = 0;
  double before  = 0;
  for (int i = 1; i <= count; ++i)
  {
    const double g = n.Dot(pole(3 - rail, i).XYZ()) - d;
    if (std::abs(g) <= in_plane)
      return false;
    changes += before * g < 0 ? 1 : 0;
    before = g;
  }
  if (changes > 1)
    return false;
  if (changes == 0)
    return true;
  double u0, u1, v0, v1, a0, a1, b0, b1;
  S->Bounds(u0, u1, v0, v1);
  BRepTools::UVBounds(fr, a0, a1, b0, b1);
  // (`c`: across the rulings; `w`: along them.)
  const double c0 = across_u ? v0 : u0, c1 = across_u ? v1 : u1, w0 = across_u ? std::max(u0, a0) : std::max(v0, b0), w1 = across_u ? std::min(u1, a1) : std::min(v1, b1);
  auto         at    = [&](double w, double c) { return across_u ? S->Value(w, c) : S->Value(c, w); };
  const double other = rail == 1 ? (across_u ? u1 : v1) : (across_u ? u0 : v0);
  auto         side  = [&](double c) { return n.Dot(at(other, c).XYZ()) - d; };
  double       lo = c0, hi = c1;
  const bool   low = side(lo) < 0;
  for (int it = 0; it < 200 && hi - lo > 1e-16 * (1 + std::abs(hi)); ++it)
  {
    const double mid                    = 0.5 * (lo + hi);
    ((side(mid) < 0) == low ? lo : hi) = mid;
  }
  const double c = 0.5 * (lo + hi), f0 = across_u ? b0 : a0, f1 = across_u ? b1 : a1, edge = 1e-6 * (c1 - c0);
  if (std::abs(c - f0) <= edge || std::abs(c - f1) <= edge)
    return false;
  if (c < f0 || c > f1)
    return true;
  const gp_Pnt x0 = at(w0, c), x1 = at(w1, c);
  const double len = x0.Distance(x1);
  if (len <= clear)
    return false;
  // (Each curve by the length along the line.)
  auto between = [&](const gp_Pnt2d& p, const gp_Pnt2d& q) -> occ::handle<Geom2d_Curve> {
    NCollection_Array1<gp_Pnt2d> poles(1, 2);
    NCollection_Array1<double>   knots(1, 2);
    NCollection_Array1<int>      mults(1, 2);
    poles(1) = p, poles(2) = q, knots(1) = 0, knots(2) = len, mults(1) = mults(2) = 2;
    return new Geom2d_BSplineCurve(poles, knots, mults, 1);
  };
  double pu0, pv0, pu1, pv1;
  ElSLib::Parameters(P, x0, pu0, pv0);
  ElSLib::Parameters(P, x1, pu1, pv1);
  const occ::handle<Geom2d_Curve> on_p = between(gp_Pnt2d(pu0, pv0), gp_Pnt2d(pu1, pv1));
  const occ::handle<Geom2d_Curve> on_r = across_u ? between(gp_Pnt2d(w0, c), gp_Pnt2d(w1, c)) : between(gp_Pnt2d(c, w0), gp_Pnt2d(c, w1));
  const occ::handle<Geom_Curve>   line = new Geom_TrimmedCurve(new Geom_Line(x0, gp_Dir(gp_Vec(x0, x1))), 0, len);
  out.emplace_back(line, p_first ? on_p : on_r, p_first ? on_r : on_p, Precision::Confusion());
  return true;
}

// Our Boolean's own sections: own_sections, else a face resting on a plane, faces meeting only in a slab or apart by
// their hulls (not OCCT's hook: its pave filler takes those cases' curves untried).
static bool boolean_sections(const TopoDS_Face& fa, const TopoDS_Face& fb, std::vector<IntTools_Curve>& out, ExactBoxes& exact)
{
  // (One of our own that can't be built is OCCT's section, not a decline: genesis-trunk-hanger's fillet cuts, a construction
  // error in a cylinder's section with an extrusion, 4 cuts to OCCT, 5.5 s.)
  try
  {
    if (own_sections(fa, fb, out))
      return true;
  }
  catch (const Standard_Failure&)
  {
  }
  out.clear();
  if (plane_ruled_sections(fa, fb, out))
    return true;
  out.clear();
  if (analytic_freeform_sections(fa, fb, out))
    return true;
  out.clear();
  // (Only with a free-form face: OCCT's sections of planes, cylinders, cones and spheres are analytic and quick (a plate's
  // holes paid the exact boxes for nothing).)
  const auto free_form = [](const TopoDS_Face& f) { return BRepAdaptor_Surface(f, false).GetType() > GeomAbs_Sphere; };
  if (!free_form(fa) && !free_form(fb))
    return false;
  if (resting_on_plane(fa, fb, out, exact))
    return true;
  // (A proof of "apart" that can't be built proves nothing: OCCT's section then. c2 shell-hang Shell 3: two slabs'
  // extrusion faces whose hull OCCT wouldn't make, a construction error that declined the whole slab fuse, 1.1 s.)
  try
  {
    return apart_across_slab(fa, fb, exact) || apart_round_axis(fa, fb) || apart_from_round(fa, fb) || hulls_apart(fa, fb);
  }
  catch (const Standard_Failure&)
  {
    return false;
  }
}

// The point of `s` nearest `p` from `uv` by Newton's steps, on a bound where the step passes one that isn't a period's
// (OCCT's NextValueOfUV leaves its own steps past a bound, and where |Su x Sv|^2 < 1e-10, and searches the whole
// surface instead: 0.4 ms a point on a thread's 0.4 mm wide B-spline flat); OCCT's where these stall.
static gp_Pnt2d next_uv(const occ::handle<ShapeAnalysis_Surface>& q, const occ::handle<Geom_Surface>& s, const gp_Pnt2d& uv, const gp_Pnt& p)
{
  double u0 = 0, u1 = 0, v0 = 0, v1 = 0;
  s->Bounds(u0, u1, v0, v1);
  const bool up = s->IsUPeriodic(), vp = s->IsVPeriodic();
  double     u = uv.X(), v = uv.Y();
  for (int i = 0; i < 20; ++i)
  {
    gp_Pnt x;
    gp_Vec su, sv;
    s->D1(u, v, x, su, sv);
    const gp_Vec r(x, p);
    const double a = su.Dot(su), b = su.Dot(sv), c = sv.Dot(sv), det = a * c - b * b;
    if (!(det > 1e-12 * a * c))
      break;
    const double ru = r.Dot(su), rv = r.Dot(sv);
    double       du = (c * ru - b * rv) / det, dv = (a * rv - b * ru) / det;
    if (!up && (u + du < u0 || u + du > u1))
    {
      du = (u + du < u0 ? u0 : u1) - u;
      dv = (rv - b * du) / c;
    }
    else if (!vp && (v + dv < v0 || v + dv > v1))
    {
      dv = (v + dv < v0 ? v0 : v1) - v;
      du = (ru - b * dv) / a;
    }
    u = up ? u + du : std::clamp(u + du, u0, u1);
    v = vp ? v + dv : std::clamp(v + dv, v0, v1);
    if ((su * du + sv * dv).Magnitude() <= 1e-13)
      return gp_Pnt2d(u, v);
  }
  return q->NextValueOfUV(uv, p, 1e-10);
}

// `uv` moved by whole periods of `s` to within half of one of `last`.
static gp_Pnt2d same_turn(const occ::handle<Geom_Surface>& s, const gp_Pnt2d& uv, const gp_Pnt2d& last)
{
  auto near_last = [](double x, double at, double period) { return x - period * std::round((x - at) / period); };
  return gp_Pnt2d(s->IsUPeriodic() ? near_last(uv.X(), last.X(), s->UPeriod()) : uv.X(),
                  s->IsVPeriodic() ? near_last(uv.Y(), last.Y(), s->VPeriod()) : uv.Y());
}

// OCCT's section of two faces, one of them free-form, brought onto both surfaces where its approximation is coarse
// (its tolerance past 1e-5 m: a sphere's section with a B-spline face, cf-surface-pattern's, 2.4e-4 m off them,
// our grey band about a face's boundary then millimetres wide): 129 of its points (from its own parameters, its
// curves on the faces as the first guesses) projected onto both surfaces in turn until within 1e-9 of each, the
// curve and its curves on the faces fitted through them by chord length; where the fit strays from the surfaces
// between two points past 1e-7, their middle brought onto both too and the fit made again (up to five rounds: a
// section OCCT gave 0.26 off, fitted through 129 points, wandered 3 mm between them); each point on the turn of the one
// before it (0.14 mm from a sphere's pole a step went a whole turn round it: the fit 0.28 mm off there); its tolerance
// what the fit is off them between its points. Else (a point not brought onto both, the fit no tighter) the section as OCCT has it.
static IntTools_Curve refined_section(const IntTools_Curve& ic, const TopoDS_Face& fa, const TopoDS_Face& fb)
{
  auto analytic = [](const TopoDS_Face& f) {
    const GeomAbs_SurfaceType t = GeomAdaptor_Surface(BRep_Tool::Surface(f)).GetType();
    return t == GeomAbs_Plane || t == GeomAbs_Cylinder || t == GeomAbs_Cone || t == GeomAbs_Sphere || t == GeomAbs_Torus;
  };
  const occ::handle<Geom_Curve>   c  = ic.Curve();
  const occ::handle<Geom2d_Curve> c1 = ic.FirstCurve2d(), c2 = ic.SecondCurve2d();
  if (ic.Tolerance() <= 1e-5 || c.IsNull() || c1.IsNull() || c2.IsNull() || (analytic(fa) && analytic(fb)))
    return ic;
  const occ::handle<Geom_Surface> sa = BRep_Tool::Surface(fa), sb = BRep_Tool::Surface(fb);
  const occ::handle<ShapeAnalysis_Surface> qa = new ShapeAnalysis_Surface(sa), qb = new ShapeAnalysis_Surface(sb);
  struct OnBoth
  {
    gp_Pnt   p;
    gp_Pnt2d a, b;
  };
  // (A point and its places on the faces, from guesses, on the turn of `la` and `lb`: on both within 1e-9, else false.)
  auto onto = [&](gp_Pnt m, gp_Pnt2d pa, gp_Pnt2d pb, const gp_Pnt2d& la, const gp_Pnt2d& lb, OnBoth& out) {
    pa         = next_uv(qa, sa, pa, m);
    pb         = next_uv(qb, sb, pb, m);
    double gap = 1;
    for (int it = 0; it < 50 && gap > 1e-9; ++it)
    {
      const gp_Pnt xa = sa->Value(pa.X(), pa.Y()), xb = sb->Value(pb.X(), pb.Y());
      gap = xa.Distance(xb);
      m   = gp_Pnt((xa.XYZ() + xb.XYZ()) / 2);
      pa  = next_uv(qa, sa, pa, m);
      pb  = next_uv(qb, sb, pb, m);
    }
    out = OnBoth{m, same_turn(sa, pa, la), same_turn(sb, pb, lb)};
    return gap <= 1e-8;
  };
  const int           n = 128;
  const double        t0 = c->FirstParameter(), t1 = c->LastParameter();
  std::vector<OnBoth> ps;
  for (int k = 0; k <= n; ++k)
  {
    const double   t  = t0 + (t1 - t0) * k / n;
    const gp_Pnt2d ga = c1->Value(t), gb = c2->Value(t);
    OnBoth         x;
    if (!onto(c->Value(t), ga, gb, k == 0 ? ga : ps.back().a, k == 0 ? gb : ps.back().b, x))
      return ic;
    ps.push_back(x);
  }
  occ::handle<Geom_Curve>   nc;
  occ::handle<Geom2d_Curve> na, nb;
  double                    tol = 0;
  for (int round = 0;; ++round)
  {
    const int m = static_cast<int>(ps.size());
    occ::handle<NCollection_HArray1<gp_Pnt>>   pts = new NCollection_HArray1<gp_Pnt>(1, m);
    occ::handle<NCollection_HArray1<gp_Pnt2d>> ua  = new NCollection_HArray1<gp_Pnt2d>(1, m), ub = new NCollection_HArray1<gp_Pnt2d>(1, m);
    // (By chord length: OCCT's parameters can bunch, the cubic through them waving between.)
    occ::handle<NCollection_HArray1<double>> prm = new NCollection_HArray1<double>(1, m);
    for (int k = 0; k < m; ++k)
    {
      pts->SetValue(k + 1, ps[k].p);
      ua->SetValue(k + 1, ps[k].a);
      ub->SetValue(k + 1, ps[k].b);
      prm->SetValue(k + 1, k == 0 ? 0.0 : prm->Value(k) + ps[k].p.Distance(ps[k - 1].p));
      if (k > 0 && !(prm->Value(k + 1) > prm->Value(k)))
        return ic;
    }
    // (Points the fits take as one, 1e-12 apart, throw: the section as OCCT has it. c2 shell-hang Shell 3's slab
    // fuse, two extrusion faces' section with its points on one bunched in parameter.)
    try
    {
      GeomAPI_Interpolate   f3(pts, prm, false, 1e-12);
      Geom2dAPI_Interpolate fa2(ua, prm, false, 1e-12), fb2(ub, prm, false, 1e-12);
      f3.Perform();
      fa2.Perform();
      fb2.Perform();
      if (!f3.IsDone() || !fa2.IsDone() || !fb2.IsDone())
        return ic;
      nc = f3.Curve();
      na = fa2.Curve();
      nb = fb2.Curve();
    }
    catch (const Standard_ConstructionError&)
    {
      return ic;
    }
    tol = 0;
    std::vector<double> off(static_cast<size_t>(m - 1));
    for (int k = 0; k + 1 < m; ++k)
    {
      const double   t   = 0.5 * (prm->Value(k + 1) + prm->Value(k + 2));
      const gp_Pnt   p   = nc->Value(t);
      const gp_Pnt2d qa2 = na->Value(t), qb2 = nb->Value(t);
      off[(size_t)k]     = std::max(sa->Value(qa2.X(), qa2.Y()).Distance(p), sb->Value(qb2.X(), qb2.Y()).Distance(p));
      tol                = std::max(tol, off[(size_t)k]);
    }
    if (tol <= 1e-7 || round == 5)
      break;
    // (A middle not brought onto both: the fit as it is.)
    std::vector<OnBoth> more;
    bool                all = true;
    for (int k = 0; k + 1 < m && all; ++k)
    {
      more.push_back(ps[(size_t)k]);
      if (off[(size_t)k] <= 1e-7)
        continue;
      const double t = 0.5 * (prm->Value(k + 1) + prm->Value(k + 2));
      OnBoth       x;
      all = onto(gp_Pnt((ps[(size_t)k].p.XYZ() + ps[(size_t)k + 1].p.XYZ()) / 2), na->Value(t), nb->Value(t), ps[(size_t)k].a, ps[(size_t)k].b, x);
      more.push_back(x);
    }
    if (!all)
      break;
    more.push_back(ps.back());
    ps = std::move(more);
  }
  tol = std::max(tol, 1e-7);
  if (!(tol < 0.5 * ic.Tolerance()))
    return ic;
  return IntTools_Curve(nc, na, nb, tol, ic.TangentialTolerance());
}

// The extent along a cylinder's axis of face `ff` (its box's corners), the cylinder face's own [v0, v1] in it.
static std::pair<double, double> along_axis(const gp_Cylinder& cy, const TopoDS_Face& ff, double v0, double v1)
{
  Bnd_Box box;
  BRepBndLib::Add(ff, box);
  double lo = v0, hi = v1;
  if (box.IsVoid())
    return {lo, hi};
  double xmin, ymin, zmin, xmax, ymax, zmax;
  box.Get(xmin, ymin, zmin, xmax, ymax, zmax);
  for (const double x : {xmin, xmax})
    for (const double y : {ymin, ymax})
      for (const double z : {zmin, zmax})
      {
        double u = 0, v = 0;
        ElSLib::Parameters(cy, gp_Pnt(x, y, z), u, v);
        lo = std::min(lo, v);
        hi = std::max(hi, v);
      }
  return {lo, hi};
}

// The section of a whole cylinder's face (the first face where `cyl_first`) made long enough to hold the free-form
// face's along its axis, and the free-form face; none where the faces aren't those or OCCT finds none.
static std::optional<std::vector<IntTools_Curve>> long_cylinder_section(const TopoDS_Face& fa, const TopoDS_Face& fb, bool cyl_first)
{
  const TopoDS_Face& fc = cyl_first ? fa : fb;
  const TopoDS_Face& ff = cyl_first ? fb : fa;
  const occ::handle<Geom_CylindricalSurface> cs = occ::down_cast<Geom_CylindricalSurface>(BRep_Tool::Surface(fc));
  if (cs.IsNull())
    return std::nullopt;
  double u0 = 0, u1 = 0, v0 = 0, v1 = 0;
  BRepTools::UVBounds(fc, u0, u1, v0, v1);
  const auto [lo, hi] = along_axis(cs->Cylinder(), ff, v0, v1);
  const double margin = 0.1 * (hi - lo) + 1e-6;
  BRepBuilderAPI_MakeFace mk(cs, u0, u1, lo - margin, hi + margin, Precision::Confusion());
  if (!mk.IsDone())
    return std::nullopt;
  IntTools_FaceFace again;
  again.SetParameters(true, true, true, 1e-7);
  if (cyl_first)
    again.Perform(mk.Face(), ff);
  else
    again.Perform(ff, mk.Face());
  if (!again.IsDone() || again.Lines().IsEmpty())
    return std::nullopt;
  std::vector<IntTools_Curve> out;
  for (const IntTools_Curve& ic : again.Lines())
    out.push_back(refined_section(ic, cyl_first ? mk.Face() : ff, cyl_first ? ff : mk.Face()));
  return out;
}

// A whole cylinder's face and a B-spline face reaching past its rims along its axis (a thread round its bolt's shaft):
// the long cylinder's section at once, where OCCT's of the face as it is leaves out the part past the last seam crossing
// and sections_past_seam then asks again (c2-helical-sweep's Sweep 1 cut: 18 ms each of its two flanks' sections, its
// longest).
static std::optional<std::vector<IntTools_Curve>> seam_first(const TopoDS_Face& fa, const TopoDS_Face& fb)
{
  for (const bool cyl_first : {true, false})
  {
    const TopoDS_Face& fc = cyl_first ? fa : fb;
    const TopoDS_Face& ff = cyl_first ? fb : fa;
    const occ::handle<Geom_CylindricalSurface> cs = occ::down_cast<Geom_CylindricalSurface>(BRep_Tool::Surface(fc));
    if (cs.IsNull() || BRepAdaptor_Surface(ff, false).GetType() != GeomAbs_BSplineSurface)
      continue;
    double u0 = 0, u1 = 0, v0 = 0, v1 = 0;
    BRepTools::UVBounds(fc, u0, u1, v0, v1);
    if (std::abs(u1 - u0 - 2 * M_PI) > 1e-9)
      continue;
    const auto [lo, hi] = along_axis(cs->Cylinder(), ff, v0, v1);
    if (lo >= v0 - 1e-6 && hi <= v1 + 1e-6)
      continue;
    return long_cylinder_section(fa, fb, cyl_first);
  }
  return std::nullopt;
}

// A whole cylinder's face (going round, its seam an edge of it) against a free-form face: OCCT's section of the two
// left out its last part, from the last crossing of the seam to the cylinder's rim (c2-fan-blade-sweep's thread on
// the bolt's shaft: its flanks' helices one turn short, so the thread fell outside the bolt, live's overlap lost).
// Where a curve ends on that seam inside the face, with no other curve going on from there: the section again, of
// the free-form face and the cylinder made long enough to hold it; the Boolean cuts its curves to the faces.
static std::optional<std::vector<IntTools_Curve>> sections_past_seam(const TopoDS_Face& fa, const TopoDS_Face& fb, const std::vector<IntTools_Curve>& lines)
{
  for (const bool cyl_first : {true, false})
  {
    const TopoDS_Face& fc = cyl_first ? fa : fb;
    const TopoDS_Face& ff = cyl_first ? fb : fa;
    const occ::handle<Geom_CylindricalSurface> cs = occ::down_cast<Geom_CylindricalSurface>(BRep_Tool::Surface(fc));
    if (cs.IsNull() || BRepAdaptor_Surface(ff, false).GetType() != GeomAbs_BSplineSurface)
      continue;
    double u0 = 0, u1 = 0, v0 = 0, v1 = 0;
    BRepTools::UVBounds(fc, u0, u1, v0, v1);
    if (std::abs(u1 - u0 - 2 * M_PI) > 1e-9)
      continue;
    const gp_Cylinder cy  = cs->Cylinder();
    const double      tol = 1e-6;
    // (A curve's end on the seam, inside the face's length, that no other curve's end meets.)
    std::vector<gp_Pnt> ends;
    for (const IntTools_Curve& ic : lines)
      // (A curve of no length (OCCT's where the missing part starts) ends nowhere.)
      if (!ic.Curve().IsNull() && ic.Curve()->Value(ic.Curve()->FirstParameter()).Distance(ic.Curve()->Value(ic.Curve()->LastParameter())) > tol)
        for (const double t : {ic.Curve()->FirstParameter(), ic.Curve()->LastParameter()})
          ends.push_back(ic.Curve()->Value(t));
    bool dangling = false;
    for (size_t k = 0; k < ends.size() && !dangling; ++k)
    {
      double u = 0, v = 0;
      ElSLib::Parameters(cy, ends[k], u, v);
      const double r = cy.Radius();
      const bool on_seam = std::min(std::abs(u - u0), std::abs(2 * M_PI - std::abs(u - u0))) * r <= tol || std::abs(u - u1) * r <= tol;
      if (!on_seam || v <= v0 + tol || v >= v1 - tol)
        continue;
      int meets = 0;
      for (size_t j = 0; j < ends.size(); ++j)
        meets += j != k && ends[j].Distance(ends[k]) <= tol;
      dangling = meets == 0;
    }
    if (!dangling)
      return std::nullopt;
    return long_cylinder_section(fa, fb, cyl_first);
  }
  return std::nullopt;
}

static std::vector<IntTools_Curve> off_shared_edges(const TopoDS_Face& fa, const TopoDS_Face& fb, const std::vector<IntTools_Curve>& lines);

// The knot spans of B-spline face `f` (within its parameter box) whose poles' box meets another face's: a face of
// 390 x 256 poles is walked whole for 0.3-2.4 s where a few of its spans come near the other. Any other face is its
// own box, whole.
struct NearSpans
{
  TopoDS_Face                      face;
  occ::handle<Geom_BSplineSurface> s;
  Bnd_Box                          own;
  std::vector<double>              ku, kv;
  std::vector<Bnd_Box>             boxes;
  double                           r[4]{};
  int                              i0 = 0, i1 = -1, j0 = 0, j1 = -1;

  static constexpr int LEAST_SPANS = 1000;

  explicit NearSpans(const TopoDS_Face& f) : face(f)
  {
    const double tol = BRep_Tool::Tolerance(f) + 1e-6;
    s                = occ::down_cast<Geom_BSplineSurface>(BRep_Tool::Surface(f));
    if (!s.IsNull() && (s->IsUPeriodic() || s->IsVPeriodic() || (s->NbUKnots() - 1) * (s->NbVKnots() - 1) < LEAST_SPANS))
      s.Nullify();
    if (s.IsNull())
    {
      BRepBndLib::Add(f, own, false);
      own.Enlarge(tol);
      return;
    }
    BRepTools::UVBounds(f, r[0], r[1], r[2], r[3]);
    std::vector<int> pu, pv;
    for (int i = 1, p = 0; i <= s->NbUKnots(); ++i)
      ku.push_back(s->UKnot(i)), pu.push_back(p += s->UMultiplicity(i));
    for (int j = 1, p = 0; j <= s->NbVKnots(); ++j)
      kv.push_back(s->VKnot(j)), pv.push_back(p += s->VMultiplicity(j));
    const int nu = static_cast<int>(ku.size()) - 1, nv = static_cast<int>(kv.size()) - 1;
    boxes.resize(static_cast<size_t>(nu) * static_cast<size_t>(nv));
    i0 = 0, i1 = nu - 1, j0 = 0, j1 = nv - 1;
    while (i0 < i1 && ku[i0 + 1] <= r[0])
      ++i0;
    while (i1 > i0 && ku[i1] >= r[1])
      --i1;
    while (j0 < j1 && kv[j0 + 1] <= r[2])
      ++j0;
    while (j1 > j0 && kv[j1] >= r[3])
      --j1;
    for (int i = i0; i <= i1; ++i)
      for (int j = j0; j <= j1; ++j)
      {
        Bnd_Box& b = at(i, j);
        for (int a = pu[i] - s->UDegree(); a <= pu[i]; ++a)
          for (int c = pv[j] - s->VDegree(); c <= pv[j]; ++c)
            b.Add(s->Pole(a, c));
        b.Enlarge(tol);
      }
  }

  Bnd_Box& at(int i, int j) { return boxes[static_cast<size_t>(i) * (kv.size() - 1) + static_cast<size_t>(j)]; }

  Bnd_Box box()
  {
    if (s.IsNull())
      return own;
    Bnd_Box all;
    for (int i = i0; i <= i1; ++i)
      for (int j = j0; j <= j1; ++j)
        all.Add(at(i, j));
    return all;
  }

  // Keeps the spans that meet `other`; false where none does.
  bool keep(const Bnd_Box& other)
  {
    if (s.IsNull())
      return !own.IsOut(other);
    int a0 = i1 + 1, a1 = -1, c0 = j1 + 1, c1 = -1;
    for (int i = i0; i <= i1; ++i)
      for (int j = j0; j <= j1; ++j)
        if (!at(i, j).IsOut(other))
          a0 = std::min(a0, i), a1 = std::max(a1, i), c0 = std::min(c0, j), c1 = std::max(c1, j);
    if (a1 < 0)
      return false;
    i0 = a0, i1 = a1, j0 = c0, j1 = c1;
    return true;
  }

  // The kept spans and one more each way, as a face of the same surface.
  TopoDS_Face part() const
  {
    if (s.IsNull())
      return face;
    const int    nu = static_cast<int>(ku.size()) - 1, nv = static_cast<int>(kv.size()) - 1;
    const double u0 = std::max(r[0], ku[std::max(0, i0 - 1)]), u1 = std::min(r[1], ku[std::min(nu, i1 + 2)]);
    const double v0 = std::max(r[2], kv[std::max(0, j0 - 1)]), v1 = std::min(r[3], kv[std::min(nv, j1 + 2)]);
    if (u0 <= r[0] && u1 >= r[1] && v0 <= r[2] && v1 >= r[3])
      return face;
    BRepBuilderAPI_MakeFace mk(s, u0, u1, v0, v1, Precision::Confusion());
    if (!mk.IsDone())
      return face;
    TopoDS_Face o = mk.Face();
    BRep_Builder().UpdateFace(o, BRep_Tool::Tolerance(face));
    return o;
  }
};

// Whether a section's parameter runs evenly enough to be used: OCCT joins the pieces of a long one by their speeds, and
// one on cut faces ran 14,000 times faster at its start than on the whole (13 mm in 1e-5 of its range).
static bool even_speed(const IntTools_Curve& ic)
{
  const occ::handle<Geom_BSplineCurve> c = occ::down_cast<Geom_BSplineCurve>(ic.Curve());
  if (c.IsNull())
    return true;
  double fastest = 0, all = 0;
  gp_Pnt was = c->Value(c->FirstParameter());
  for (int i = 1; i < c->NbKnots(); ++i)
  {
    const gp_Pnt x = c->Value(c->Knot(i + 1));
    const double d = x.Distance(was);
    all += d;
    fastest = std::max(fastest, d / (c->Knot(i + 1) - c->Knot(i)));
    was     = x;
  }
  return fastest * (c->LastParameter() - c->FirstParameter()) <= 100 * all;
}

// OCCT's section of two faces, as it has it: over the parameters where a large B-spline face comes near the other (none
// where its poles show the two apart); over the whole faces where that fails or its curve runs unevenly. Nullopt where
// OCCT doesn't finish.
static std::optional<std::vector<IntTools_Curve>> occt_section(const TopoDS_Face& fa, const TopoDS_Face& fb)
{
  auto made = [](const TopoDS_Face& a, const TopoDS_Face& b) -> std::optional<std::vector<IntTools_Curve>> {
    IntTools_FaceFace ff;
    ff.SetParameters(true, true, true, 1e-7);
    ff.Perform(a, b);
    if (!ff.IsDone())
      return std::nullopt;
    std::vector<IntTools_Curve> out;
    for (const IntTools_Curve& ic : ff.Lines())
      out.push_back(ic);
    return out;
  };
  NearSpans a(fa), b(fb);
  if (a.s.IsNull() && b.s.IsNull())
    return made(fa, fb);
  for (int k = 0; k < 4; ++k)
    if (!a.keep(b.box()) || !b.keep(a.box()))
      return std::vector<IntTools_Curve>();
  const TopoDS_Face pa = a.part(), pb = b.part();
  if (pa.IsSame(fa) && pb.IsSame(fb))
    return made(fa, fb);
  if (auto lines = made(pa, pb); lines && std::all_of(lines->begin(), lines->end(), even_speed))
    return lines;
  return made(fa, fb);
}

static void occt_ahead(rust::Slice<const uint32_t> pairs)
{
  if (t_free == nullptr || t_free->srcs == nullptr)
    return;
  const KernelTimer timer("boolean.rust.sections_ahead");
  // The faces found here (the arguments' maps made as they are first asked for); each pair's section on its own
  // thread, kept where it is done (else made again when asked for, failing or throwing there as before).
  struct Job
  {
    std::array<uint32_t, 4>     key;
    TopoDS_Face                 fa, fb;
    bool                        done = false;
    std::vector<IntTools_Curve> lines;
  };
  std::vector<Job> jobs;
  for (size_t i = 0; i + 3 < pairs.size(); i += 4)
  {
    std::pair<uint32_t, uint32_t> a{pairs[i], pairs[i + 1]}, b{pairs[i + 2], pairs[i + 3]};
    if (b < a)
      std::swap(a, b);
    const std::array<uint32_t, 4> key{a.first, a.second, b.first, b.second};
    if (t_free->ahead.count(key) != 0)
      continue;
    jobs.push_back(Job{key, TopoDS::Face(input(*t_free->srcs, a.first, TopAbs_FACE, a.second)), TopoDS::Face(input(*t_free->srcs, b.first, TopAbs_FACE, b.second)), false, {}});
  }
  FreeSections* const fs = t_free;
  OSD_Parallel::For(0, static_cast<int>(jobs.size()), [&](int k) {
    // (None started once the caller's budget or cancel says stop.)
    if (noshape_should_break() != 0)
      return;
    try
    {
      if (boolean_sections(jobs[k].fa, jobs[k].fb, jobs[k].lines, fs->exact))
      {
        jobs[k].lines = off_shared_edges(jobs[k].fa, jobs[k].fb, jobs[k].lines);
        jobs[k].done  = true;
        return;
      }
      jobs[k].lines.clear();
      if (std::optional<std::vector<IntTools_Curve>> first = seam_first(jobs[k].fa, jobs[k].fb))
      {
        jobs[k].lines = off_shared_edges(jobs[k].fa, jobs[k].fb, *first);
        jobs[k].done  = true;
        return;
      }
      const std::optional<std::vector<IntTools_Curve>> made = occt_section(jobs[k].fa, jobs[k].fb);
      if (!made)
        return;
      for (const IntTools_Curve& ic : *made)
        jobs[k].lines.push_back(refined_section(ic, jobs[k].fa, jobs[k].fb));
      if (std::optional<std::vector<IntTools_Curve>> past = sections_past_seam(jobs[k].fa, jobs[k].fb, jobs[k].lines))
        jobs[k].lines = std::move(*past);
      jobs[k].lines = off_shared_edges(jobs[k].fa, jobs[k].fb, jobs[k].lines);
      jobs[k].done  = true;
    }
    catch (const Standard_Failure&)
    {
      jobs[k].lines.clear();
    }
  });
  for (Job& j : jobs)
    if (j.done)
      t_free->ahead.emplace(j.key, std::move(j.lines));
}

// The sections occt_ahead makes for faces `a` and `b` (each a face shape), as edges of their curves: what the Boolean
// gets from OCCT for that pair (brep_replay::free_sections_vs_occt checks noshape's marcher against them). None where
// OCCT throws.
std::unique_ptr<OcShape> face_pair_sections(const OcShape& a, const OcShape& b)
{
  require_non_null(a.shape, "first face");
  require_non_null(b.shape, "second face");
  const TopoDS_Face           fa = TopoDS::Face(a.shape), fb = TopoDS::Face(b.shape);
  std::vector<IntTools_Curve> lines;
  ExactBoxes                  exact;
  try
  {
    if (boolean_sections(fa, fb, lines, exact))
      lines = off_shared_edges(fa, fb, lines);
    else if (std::optional<std::vector<IntTools_Curve>> first = seam_first(fa, fb))
      lines = off_shared_edges(fa, fb, *first);
    else
    {
      lines.clear();
      if (const std::optional<std::vector<IntTools_Curve>> made = occt_section(fa, fb))
      {
        for (const IntTools_Curve& ic : *made)
          lines.push_back(refined_section(ic, fa, fb));
        if (std::optional<std::vector<IntTools_Curve>> past = sections_past_seam(fa, fb, lines))
          lines = std::move(*past);
        lines = off_shared_edges(fa, fb, lines);
      }
    }
  }
  catch (const Standard_Failure&)
  {
    lines.clear();
  }
  TopoDS_Compound c;
  BRep_Builder    bb;
  bb.MakeCompound(c);
  for (const IntTools_Curve& ic : lines)
  {
    double f = 0, l = 0;
    gp_Pnt p, q;
    if (ic.Curve().IsNull() || !ic.Bounds(f, l, p, q))
      continue;
    BRepBuilderAPI_MakeEdge me(ic.Curve(), f, l);
    if (me.IsDone())
      bb.Add(c, me.Edge());
  }
  return wrap(c);
}

// OCCT's face/face section of `fa` and `fb` walked from start points between `ends` (where the faces' boundaries
// meet): each two's middle brought onto both surfaces (alternately projected until on both within 1e-7; else
// none from there). A curve whose middle lies on one found before is dropped.
static std::vector<IntTools_Curve> seeded_sections(const TopoDS_Face& fa, const TopoDS_Face& fb, rust::Slice<const double> ends)
{
  std::vector<IntTools_Curve> out;
  const occ::handle<Geom_Surface> sa = BRep_Tool::Surface(fa), sb = BRep_Tool::Surface(fb);
  // (The first projection a search over each surface, then Newton's steps from the parameters before (a fresh search
  // each step was most of a small knurl's Boolean; OCCT's steps 0.8 ms each on an offset surface and a 671-pole
  // extrusion, c2-impeller-loft's Boolean Flansch+Gehäuse 54 ms for one seed).)
  const occ::handle<ShapeAnalysis_Surface> qa = new ShapeAnalysis_Surface(sa), qb = new ShapeAnalysis_Surface(sb);
  NCollection_List<IntSurf_PntOn2S> seeds;
  const size_t                      n = ends.size() / 3;
  for (size_t i = 0; i < n; ++i)
    for (size_t j = i + 1; j < n; ++j)
    {
      gp_Pnt   m((ends[3 * i] + ends[3 * j]) / 2, (ends[3 * i + 1] + ends[3 * j + 1]) / 2, (ends[3 * i + 2] + ends[3 * j + 2]) / 2);
      gp_Pnt2d ua = qa->ValueOfUV(m, 1e-9), ub = qb->ValueOfUV(sa->Value(ua.X(), ua.Y()), 1e-9);
      double   gap = 1, best = 1;
      // (Up to 400 steps: a shell's inner corner round and a cylinder along the wall's top, 50 left it over 0.1 um
      // off, qa BOOL-ADD-FLUSH-CYLINDER-SHELLED-BOX. Stopped once 5 steps in a row come no closer: the surfaces'
      // nearest points, apart (c2-impeller-loft's Fillet 4: 7.9 mm every step, 400 steps on an offset surface 1.5 s).)
      for (int k = 0, still = 0; k < 400 && gap > 1e-9 && still < 5; ++k)
      {
        const gp_Pnt pa = sa->Value(ua.X(), ua.Y()), pb = sb->Value(ub.X(), ub.Y());
        gap = pa.Distance(pb);
        still = gap < best * (1 - 1e-6) ? 0 : still + 1;
        best  = std::min(best, gap);
        m   = gp_Pnt((pa.XYZ() + pb.XYZ()) / 2);
        ua  = next_uv(qa, sa, ua, m);
        ub  = next_uv(qb, sb, ub, m);
      }
      if (gap > 1e-7)
        continue;
      IntSurf_PntOn2S p;
      p.SetValue(m, ua.X(), ua.Y(), ub.X(), ub.Y());
      seeds.Append(p);
    }
  if (seeds.IsEmpty())
    return out;
  IntTools_FaceFace ff;
  ff.SetParameters(true, true, true, 1e-7);
  ff.SetList(seeds);
  ff.Perform(fa, fb);
  if (!ff.IsDone())
    return out;
  for (const IntTools_Curve& ic : ff.Lines())
  {
    const occ::handle<Geom_Curve> c = ic.Curve();
    if (c.IsNull())
      continue;
    const gp_Pnt mid = c->Value((c->FirstParameter() + c->LastParameter()) / 2);
    const bool   seen = std::any_of(out.begin(), out.end(), [&](const IntTools_Curve& o) {
      GeomAPI_ProjectPointOnCurve pc(mid, o.Curve());
      return pc.NbPoints() > 0 && pc.LowerDistance() <= 1e-7;
    });
    if (!seen)
      out.push_back(refined_section(ic, fa, fb));
  }
  if (!out.empty())
    return out;
  // (Still none where the faces' edges say they cross: two quadrics' analytic section ignores the seeds (a hole's wall
  // and a corner round's cylinder at right angles, isaac-ball's Fastened 43). On their surfaces over each face's
  // parameter box grown by a tenth each way (a period at most); the Boolean keeps what lies on the faces.)
  auto grown = [](const TopoDS_Face& f) {
    const occ::handle<Geom_Surface> sf = BRep_Tool::Surface(f);
    double                          u0, u1, v0, v1;
    BRepTools::UVBounds(f, u0, u1, v0, v1);
    double du = 0.1 * (u1 - u0), dv = 0.1 * (v1 - v0);
    if (sf->IsUPeriodic() && u1 - u0 + 2 * du > sf->UPeriod())
      du = 0.5 * (sf->UPeriod() - (u1 - u0));
    if (sf->IsVPeriodic() && v1 - v0 + 2 * dv > sf->VPeriod())
      dv = 0.5 * (sf->VPeriod() - (v1 - v0));
    BRepBuilderAPI_MakeFace mk(sf, u0 - du, u1 + du, v0 - dv, v1 + dv, Precision::Confusion());
    return mk.IsDone() ? TopoDS::Face(mk.Shape()) : TopoDS_Face();
  };
  const TopoDS_Face ga = grown(fa), gb = grown(fb);
  if (ga.IsNull() || gb.IsNull())
    return out;
  IntTools_FaceFace wide;
  wide.SetParameters(true, true, true, 1e-7);
  wide.Perform(ga, gb);
  if (!wide.IsDone())
    return out;
  for (const IntTools_Curve& ic : wide.Lines())
    if (!ic.Curve().IsNull())
      out.push_back(ic);
  return out;
}

// Two faces sharing an edge, one argument's on the other's (the same curve: c2-impeller-loft's flange profile taken
// from the shell's inner wall's top edge, 2.3 um off that wall in places): OCCT's walking lines run along it and turn
// off it down the faces' real crossing. The stretch along it is the edges' own (their pieces come from the edges);
// each part that turns off is a section from where it leaves (its back-extrapolated meeting with the edge, a point of
// the line there), its tolerance reaching the edge (OCCT's pave on it).
static std::vector<IntTools_Curve> off_shared_edges(const TopoDS_Face& fa, const TopoDS_Face& fb, const std::vector<IntTools_Curve>& lines)
{
  struct Shared
  {
    occ::handle<Geom_Curve> c;
    double                  t0, t1;
    // (Its points at 64 even steps: where a point's nearest is looked for.)
    std::vector<std::pair<double, gp_Pnt>> at;
  };
  struct Near
  {
    TopoDS_Edge             e;
    occ::handle<Geom_Curve> c;
    double                  t0 = 0, t1 = 0;
    Bnd_Box                 box;
  };
  // (fb's edges with their boxes: an edge of fa's with a point outside one, grown by the tolerances, isn't on it.)
  std::vector<Near> bs;
  for (TopExp_Explorer xb(fb, TopAbs_EDGE); xb.More(); xb.Next())
  {
    Near b;
    b.e = TopoDS::Edge(xb.Current());
    if (BRep_Tool::Degenerated(b.e) || (b.c = BRep_Tool::Curve(b.e, b.t0, b.t1)).IsNull())
      continue;
    BndLib_Add3dCurve::Add(GeomAdaptor_Curve(b.c, b.t0, b.t1), 0.0, b.box);
    bs.push_back(std::move(b));
  }
  std::vector<Shared> shared;
  for (TopExp_Explorer xa(fa, TopAbs_EDGE); xa.More(); xa.Next())
  {
    const TopoDS_Edge& ea = TopoDS::Edge(xa.Current());
    double             a0 = 0, a1 = 0;
    const occ::handle<Geom_Curve> ca = BRep_Tool::Degenerated(ea) ? occ::handle<Geom_Curve>() : BRep_Tool::Curve(ea, a0, a1);
    if (ca.IsNull())
      continue;
    const gp_Pnt mid = ca->Value(0.5 * (a0 + a1));
    for (const Near& b : bs)
    {
      if (b.e.IsSame(ea))
        continue;
      const occ::handle<Geom_Curve>& cb = b.c;
      const double b0 = b.t0, b1 = b.t1;
      const double reach = BRep_Tool::Tolerance(ea) + BRep_Tool::Tolerance(b.e) + Precision::Confusion();
      Bnd_Box      grown = b.box;
      grown.Enlarge(reach + 1e-3 * std::sqrt(b.box.SquareExtent()));
      if (grown.IsOut(mid))
        continue;
      bool on = true;
      for (int k = 1; k < 8 && on; ++k)
      {
        GeomAPI_ProjectPointOnCurve pr(ca->Value(a0 + (a1 - a0) * k / 8), cb, b0, b1);
        on = pr.NbPoints() > 0 && pr.LowerDistance() <= reach;
      }
      if (on)
      {
        Shared e{ca, a0, a1, {}};
        for (int k = 0; k <= 64; ++k)
          e.at.emplace_back(a0 + (a1 - a0) * k / 64, ca->Value(a0 + (a1 - a0) * k / 64));
        shared.push_back(std::move(e));
        break;
      }
    }
  }
  if (shared.empty())
    return lines;
  // (A point's distance from them: Newton's steps along each from its nearest step to the foot of the perpendicular,
  // OCCT's projection where they don't settle (it searched the whole curve each time: the impeller's flange, 1650
  // points 125 ms); the ends too.)
  const auto off = [&](const gp_Pnt& p) {
    double d = RealLast();
    for (const Shared& e : shared)
    {
      d = std::min({d, p.Distance(e.c->Value(e.t0)), p.Distance(e.c->Value(e.t1))});
      size_t from = 0;
      for (size_t k = 1; k < e.at.size(); ++k)
        if (p.SquareDistance(e.at[k].second) < p.SquareDistance(e.at[from].second))
          from = k;
      double t       = e.at[from].first;
      bool   settled = false;
      for (int i = 0; i < 30 && !settled; ++i)
      {
        gp_Pnt q;
        gp_Vec d1, d2;
        e.c->D2(t, q, d1, d2);
        const gp_Vec w(p, q);
        const double h = d1.Dot(d1) + w.Dot(d2);
        if (!(h > 0))
          break;
        const double next = std::clamp(t - w.Dot(d1) / h, e.t0, e.t1);
        settled           = std::abs(next - t) <= 1e-12 * (e.t1 - e.t0);
        t                 = next;
      }
      if (settled)
        d = std::min(d, p.Distance(e.c->Value(t)));
      else if (GeomAPI_ProjectPointOnCurve pr(p, e.c, e.t0, e.t1); pr.NbPoints() > 0)
        d = std::min(d, pr.LowerDistance());
    }
    return d;
  };
  // (Along it: within 10 um (the impeller's lines stray up to 2.3 um off the edge, as its wall does).)
  const double             reach = 1e-5;
  std::vector<IntTools_Curve> out;
  for (const IntTools_Curve& ic : lines)
  {
    const occ::handle<Geom_Curve> c = ic.Curve();
    if (c.IsNull())
    {
      out.push_back(ic);
      continue;
    }
    const double      f = c->FirstParameter(), l = c->LastParameter();
    const int         n = 128;
    const auto        at = [&](int k) { return f + (l - f) * k / n; };
    std::vector<char> along(n + 1);
    int               count = 0;
    for (int k = 0; k <= n; ++k)
      count += along[k] = off(c->Value(at(k))) <= reach ? 1 : 0;
    if (count == 0)
    {
      out.push_back(ic);
      continue;
    }
    if (count == n + 1)
      continue;
    // Where it turns off, from the sample along it (`in`) toward the one off it (`out_`).
    const auto leaves = [&](double in, double out_) {
      double a = in, b = out_;
      for (int i = 0; i < 50; ++i)
      {
        const double m = 0.5 * (a + b);
        if (off(c->Value(m)) <= reach)
          a = m;
        else
          b = m;
      }
      // (Its meeting with the edge: the line off it extrapolated back, its point nearest the edge, the line's point
      // nearest that.)
      const double step = (out_ - in) / 8;
      const gp_Pnt p    = c->Value(b), q = c->Value(b + step);
      gp_Vec       u(q, p);
      if (u.Magnitude() <= gp::Resolution())
        return b;
      u.Normalize();
      double best = RealLast(), s_best = 0;
      for (int j = 0; j <= 200; ++j)
      {
        const double s = 4 * reach * j / 200;
        const double d = off(p.Translated(u * s));
        if (d < best)
        {
          best   = d;
          s_best = s;
        }
      }
      GeomAPI_ProjectPointOnCurve pr(p.Translated(u * s_best), c, std::min(in, b), std::max(in, b));
      return pr.NbPoints() > 0 ? pr.LowerDistanceParameter() : b;
    };
    for (int i0 = 0; i0 <= n;)
    {
      if (along[i0])
      {
        ++i0;
        continue;
      }
      int i1 = i0;
      while (i1 < n && !along[i1 + 1])
        ++i1;
      const double t0 = i0 > 0 ? leaves(at(i0 - 1), at(i0)) : f;
      const double t1 = i1 < n ? leaves(at(i1 + 1), at(i1)) : l;
      i0              = i1 + 1;
      if (t1 - t0 <= Precision::PConfusion())
        continue;
      double tol = ic.Tolerance();
      for (const double t : {t0, t1})
        if (t != f && t != l)
          tol = std::max(tol, 1.5 * off(c->Value(t)));
      const occ::handle<Geom2d_Curve> p0 = ic.FirstCurve2d(), p1 = ic.SecondCurve2d();
      out.emplace_back(new Geom_TrimmedCurve(c, t0, t1), p0.IsNull() ? p0 : occ::handle<Geom2d_Curve>(new Geom2d_TrimmedCurve(p0, t0, t1)),
                       p1.IsNull() ? p1 : occ::handle<Geom2d_Curve>(new Geom2d_TrimmedCurve(p1, t0, t1)), tol, ic.TangentialTolerance());
    }
  }
  return out;
}

// A section OCCT cut in two within 2 to 20 um of its end (its walk started again beside a cutter's corner): the piece
// taken into the other, whose last pole goes to the piece's end, a knot put in 100 um from it first (off the faces by
// under 0.1 um there, else left as OCCT made them). Else the cut stays a vertex on the faces' edges there.
static void rejoin_stubs(const TopoDS_Face& fa, const TopoDS_Face& fb, std::vector<IntTools_Curve>& lines)
{
  constexpr double at_most = 2e-5, at_least = 2e-6, same = 2e-7;
  const auto end_of = [](const IntTools_Curve& ic, bool last) {
    const occ::handle<Geom_Curve> c = ic.Curve();
    return c->Value(last ? c->LastParameter() : c->FirstParameter());
  };
  for (size_t i = 0; i < lines.size(); ++i)
  {
    const occ::handle<Geom_Curve> c = lines[i].Curve();
    if (c.IsNull() || lines[i].FirstCurve2d().IsNull() || lines[i].SecondCurve2d().IsNull())
      continue;
    const double t0 = c->FirstParameter(), t1 = c->LastParameter();
    const gp_Pnt p0 = c->Value(t0);
    if (p0.Distance(c->Value(t1)) < at_least || p0.Distance(c->Value(t1)) > at_most || p0.Distance(c->Value(0.5 * (t0 + t1))) > at_most)
      continue;
    for (const bool last : {false, true})
    {
      const gp_Pnt q = end_of(lines[i], last), p = end_of(lines[i], !last);
      size_t       met = 0, j = 0;
      bool         j_last = false;
      for (size_t k = 0; k < lines.size(); ++k)
        for (const bool e : {false, true})
          if (k != i && !lines[k].Curve().IsNull() && end_of(lines[k], e).Distance(q) <= same)
          {
            ++met;
            j      = k;
            j_last = e;
          }
      if (met != 1)
        continue;
      const occ::handle<Geom_BSplineCurve>   c3 = occ::down_cast<Geom_BSplineCurve>(lines[j].Curve());
      const occ::handle<Geom2d_BSplineCurve> a2 = occ::down_cast<Geom2d_BSplineCurve>(lines[j].FirstCurve2d());
      const occ::handle<Geom2d_BSplineCurve> b2 = occ::down_cast<Geom2d_BSplineCurve>(lines[j].SecondCurve2d());
      if (c3.IsNull() || a2.IsNull() || b2.IsNull() || c3->IsPeriodic() || a2->IsPeriodic() || b2->IsPeriodic())
        continue;
      const double f = c3->FirstParameter(), l = c3->LastParameter(), end = j_last ? l : f;
      gp_Pnt       at;
      gp_Vec       d, ds;
      c3->D1(end, at, d);
      c->D1(last ? t1 : t0, at, ds);
      if (d.Magnitude() < 1e-12 || ds.Magnitude() < 1e-12 || std::abs(d.Dot(ds)) < 0.999 * d.Magnitude() * ds.Magnitude())
        continue;
      // (Onward past the end, not back over it.)
      if (gp_Vec(q, p).Dot(j_last ? d : -d) <= 0)
        continue;
      const double step = 1e-4 / d.Magnitude(), knot = j_last ? l - step : f + step;
      if (step >= 0.5 * (l - f))
        continue;
      const auto moved2 = [&](const occ::handle<Geom2d_BSplineCurve>& of, const occ::handle<Geom2d_Curve>& stub) {
        occ::handle<Geom2d_BSplineCurve> n = occ::down_cast<Geom2d_BSplineCurve>(of->Copy());
        n->InsertKnot(knot);
        const gp_Vec2d by(stub->Value(last ? t1 : t0), stub->Value(last ? t0 : t1));
        const int      pole = j_last ? n->NbPoles() : 1;
        n->SetPole(pole, n->Pole(pole).Translated(by));
        return n;
      };
      const occ::handle<Geom_BSplineCurve> n3 = occ::down_cast<Geom_BSplineCurve>(c3->Copy());
      n3->InsertKnot(knot);
      n3->SetPole(j_last ? n3->NbPoles() : 1, p);
      const occ::handle<Geom2d_BSplineCurve> na = moved2(a2, lines[i].FirstCurve2d()), nb = moved2(b2, lines[i].SecondCurve2d());
      const occ::handle<Geom_Surface>        sa = BRep_Tool::Surface(fa), sb = BRep_Tool::Surface(fb);
      bool                                   on = true;
      for (int k = 0; k <= 16 && on; ++k)
      {
        const double   t = end + (knot - end) * k / 16.0;
        const gp_Pnt   x = n3->Value(t);
        const gp_Pnt2d u = na->Value(t), v = nb->Value(t);
        on = x.Distance(sa->Value(u.X(), u.Y())) <= 1e-7 && x.Distance(sb->Value(v.X(), v.Y())) <= 1e-7;
      }
      if (!on)
        continue;
      lines[j] = IntTools_Curve(n3, na, nb, lines[j].Tolerance(), lines[j].TangentialTolerance());
      lines.erase(lines.begin() + static_cast<std::ptrdiff_t>(i));
      --i;
      break;
    }
  }
}

static rust::String occt_sections(uint32_t a_arg, uint32_t a_face, uint32_t b_arg, uint32_t b_face, rust::Slice<const double> ends, BrepSections& out)
{
  if (t_free == nullptr || t_free->srcs == nullptr)
    return rust::String("no Boolean running");
  // As the pave filler asks (approximated curves on both faces, its approximation tolerance), the earlier
  // argument's face first.
  const bool        swap = std::make_pair(b_arg, b_face) < std::make_pair(a_arg, a_face);
  const TopoDS_Face fa   = TopoDS::Face(input(*t_free->srcs, swap ? b_arg : a_arg, TopAbs_FACE, swap ? b_face : a_face));
  const TopoDS_Face fb   = TopoDS::Face(input(*t_free->srcs, swap ? a_arg : b_arg, TopAbs_FACE, swap ? a_face : b_face));
  const KernelTimer timer("boolean.rust.sections");
  std::vector<IntTools_Curve> lines;
  const auto made = t_free->ahead.find(swap ? std::array<uint32_t, 4>{b_arg, b_face, a_arg, a_face} : std::array<uint32_t, 4>{a_arg, a_face, b_arg, b_face});
  if (ends.size() >= 6)
  {
    try
    {
      lines = seeded_sections(fa, fb, ends);
    }
    catch (const Standard_Failure&)
    {
      return rust::String("OCCT's section failed");
    }
    lines = off_shared_edges(fa, fb, lines);
  }
  // (Kept for the Boolean's later rounds (boolean_with: again with vertices merged), whose input faces are these.)
  else if (made != t_free->ahead.end())
    lines = made->second;
  else if (boolean_sections(fa, fb, lines, t_free->exact))
  {
    lines = off_shared_edges(fa, fb, lines);
    t_free->ahead.emplace(swap ? std::array<uint32_t, 4>{b_arg, b_face, a_arg, a_face} : std::array<uint32_t, 4>{a_arg, a_face, b_arg, b_face}, lines);
  }
  else
  {
    lines.clear();
    std::optional<std::vector<IntTools_Curve>> made;
    // (Called from Rust: an OCCT exception, a cancelled run's break hook's, must not get out.)
    try
    {
      made = occt_section(fa, fb);
    }
    catch (const Standard_Failure&)
    {
      return rust::String("OCCT's section failed");
    }
    if (!made)
      return rust::String("OCCT's section failed");
    for (const IntTools_Curve& ic : *made)
      lines.push_back(refined_section(ic, fa, fb));
    try
    {
      if (std::optional<std::vector<IntTools_Curve>> past = sections_past_seam(fa, fb, lines))
        lines = std::move(*past);
    }
    catch (const Standard_Failure&)
    {
      return rust::String("OCCT's section failed");
    }
    lines = off_shared_edges(fa, fb, lines);
    t_free->ahead.emplace(swap ? std::array<uint32_t, 4>{b_arg, b_face, a_arg, a_face} : std::array<uint32_t, 4>{a_arg, a_face, b_arg, b_face}, lines);
  }
  try
  {
    rejoin_stubs(fa, fb, lines);
  }
  catch (const Standard_Failure&)
  {
    return rust::String("OCCT's section failed");
  }
  for (const IntTools_Curve& ic : lines)
  {
    const occ::handle<Geom_Curve> c = ic.Curve();
    if (c.IsNull())
      continue;
    const double first = c->FirstParameter(), last = c->LastParameter();
    occ::handle<Geom_BSplineCurve> bs = occ::down_cast<Geom_BSplineCurve>(basis_of(c));
    if (bs.IsNull() && !occ::down_cast<Geom_Conic>(basis_of(c)).IsNull())
    {
      // A circle or ellipse (a torus's section by a plane): for the Boolean's geometry a cubic through 65 of its
      // points at its own parameters (within ~1e-10 of it); the edge is built on the conic itself.
      const int                         n = 64;
      occ::handle<NCollection_HArray1<gp_Pnt>> pts = new NCollection_HArray1<gp_Pnt>(1, n + 1);
      occ::handle<NCollection_HArray1<double>> prm = new NCollection_HArray1<double>(1, n + 1);
      for (int k = 0; k <= n; ++k)
      {
        const double t = first + (last - first) * k / n;
        pts->SetValue(k + 1, c->Value(t));
        prm->SetValue(k + 1, t);
      }
      GeomAPI_Interpolate fit(pts, prm, false, 1e-12);
      fit.Perform();
      if (!fit.IsDone())
        return rust::String("a section OCCT makes as a conic");
      bs = fit.Curve();
    }
    if (bs.IsNull())
    {
      // A line as a degree 1 B-spline over its range (the same parameters).
      const occ::handle<Geom_Line> l = occ::down_cast<Geom_Line>(basis_of(c));
      if (l.IsNull())
        return rust::String("a section OCCT makes as a conic");
      NCollection_Array1<gp_Pnt> poles(1, 2);
      poles(1) = l->Value(first);
      poles(2) = l->Value(last);
      NCollection_Array1<double> knots(1, 2);
      knots(1) = first;
      knots(2) = last;
      NCollection_Array1<int> mults(1, 2);
      mults(1) = 2;
      mults(2) = 2;
      bs       = new Geom_BSplineCurve(poles, knots, mults, 1);
    }
    const occ::handle<Geom2d_Curve> p0 = swap ? ic.SecondCurve2d() : ic.FirstCurve2d();
    const occ::handle<Geom2d_Curve> p1 = swap ? ic.FirstCurve2d() : ic.SecondCurve2d();
    if (p0.IsNull() || p1.IsNull())
      return rust::String("a section without its curves on the faces");
    const double at3 = push_nurbs(out.nurbs, bs, TopLoc_Location());
    // (On a plane, cylinder or cone the Boolean maps the 3D curve itself: a curve it can't take there is moot.)
    auto analytic = [](const TopoDS_Face& f) {
      const occ::handle<Geom_Surface> g = BRep_Tool::Surface(f);
      return !occ::down_cast<Geom_Plane>(g).IsNull() || !occ::down_cast<Geom_CylindricalSurface>(g).IsNull() || !occ::down_cast<Geom_ConicalSurface>(g).IsNull();
    };
    const occ::handle<Geom2d_Curve> dummy = new Geom2d_Line(gp_Pnt2d(0, 0), gp_Dir2d(1, 0));
    double at0 = push_nurbs2(out.nurbs, p0, first, last);
    if (at0 < 0 && analytic(swap ? fb : fa))
      at0 = push_nurbs2(out.nurbs, dummy, first, last);
    double at1 = push_nurbs2(out.nurbs, p1, first, last);
    if (at1 < 0 && analytic(swap ? fa : fb))
      at1 = push_nurbs2(out.nurbs, dummy, first, last);
    if (at0 < 0 || at1 < 0)
      return rust::String("a section without its curves on the faces");
    const double id = static_cast<double>(t_free->curves.size());
    t_free->curves.push_back({{fa, fb}, ic});
    t_free->moved.emplace_back();
    for (const double v : {id, first, last, at3, at0, at1, section_tol(ic, fa, fb), ic.Tolerance()})
      out.curves.push_back(v);
  }
  return rust::String("");
}

// A fault raised in the next section on this thread (tests: crash_inside_kernel's kind 20).
static thread_local bool t_fault_in_occt_section = false;

// The callbacks noshape's Boolean makes (cxx calls them noexcept: an exception out of one terminated the process, the
// sheet metal louver's tools' fuse, SM-LOUVER-KERNEL-ABORT): one thrown in OCCT is a failed section, so a decline. One
// that faults too (IntPatch_WLine::ComputeVertexParameters on a fillet's loft, USER-FLOW-3's asymmetric Fillet 1).
rust::String brep_occt_sections(uint32_t a_arg, uint32_t a_face, uint32_t b_arg, uint32_t b_face, rust::Slice<const double> ends, BrepSections& out)
{
  rust::String why;
  if (!run_guarded([&] {
        if (t_fault_in_occt_section)
        {
          t_fault_in_occt_section = false;
          std::raise(SIGSEGV);
        }
        why = occt_sections(a_arg, a_face, b_arg, b_face, ends, out);
      }))
    return rust::String("OCCT's section threw");
  return why;
}

std::string fault_inside_occt_section()
{
  BrepSections out;
  t_fault_in_occt_section = true;
  return std::string(brep_occt_sections(0, 0, 0, 0, rust::Slice<const double>(), out));
}

rust::Vec<uint32_t> brep_occt_moved(rust::Slice<const uint32_t> ids, uint32_t a_arg, uint32_t a_face, uint32_t b_arg, uint32_t b_face, rust::Slice<const double> moved)
{
  try
  {
    return occt_moved(ids, a_arg, a_face, b_arg, b_face, moved);
  }
  catch (...)
  {
    return rust::Vec<uint32_t>();
  }
}

// Whether planar face `f`, all its edges lines or arcs, is valid as BRepCheck's wire and face checks have it: each
// wire closed end to end, no two of its edges crossing or overlapping (but neighbours at their shared vertex), one
// outer wire the face's way round and the others inside it the other way, none inside another. An arc as chords no
// farther off it than a thousandth of its radius, two edges' chords apart by more than the tolerance and their sags.
// False where it can't tell (another curve, a wire not explored whole, edges all but touching).
bool planar_valid(const TopoDS_Face& f)
{
  TopLoc_Location                 loc;
  const occ::handle<Geom_Plane>   pl = occ::down_cast<Geom_Plane>(BRep_Tool::Surface(f, loc));
  if (pl.IsNull())
    return false;
  const gp_Pln p   = pl->Pln().Transformed(loc.Transformation());
  const auto   at2 = [&](const TopoDS_Vertex& v) {
    double u = 0, w = 0;
    ElSLib::Parameters(p, BRep_Tool::Pnt(v), u, w);
    return gp_XY(u, w);
  };
  // (A line, or a chord of an arc: its edge, how far the arc strays from it, the edge's vertex at each end that is
  // one.)
  struct Seg
  {
    gp_XY  a, b;
    size_t edge;
    double sag;
    TopoDS_Vertex va, vb;
  };
  double most_sag = 0;
  std::vector<Seg>                 segs;
  std::vector<std::vector<gp_XY>> polys;
  size_t                           edges = 0;
  double                           eps = Precision::Confusion();
  for (TopoDS_Iterator wi(f); wi.More(); wi.Next())
  {
    if (wi.Value().ShapeType() != TopAbs_WIRE)
      return false;
    const TopoDS_Wire& w = TopoDS::Wire(wi.Value());
    int                n = 0;
    for (TopoDS_Iterator ei(w); ei.More(); ei.Next())
      ++n;
    std::vector<gp_XY> poly;
    TopoDS_Vertex      first, last;
    int                seen = 0;
    for (BRepTools_WireExplorer we(w, f); we.More(); we.Next(), ++seen)
    {
      const TopoDS_Edge& e = we.Current();
      double             c0 = 0, c1 = 0;
      const occ::handle<Geom_Curve> c = BRep_Tool::Curve(e, c0, c1);
      if (c.IsNull())
        return false;
      const occ::handle<Geom_Circle> circ = occ::down_cast<Geom_Circle>(basis_of(c));
      if (occ::down_cast<Geom_Line>(basis_of(c)).IsNull() && (circ.IsNull() || std::abs(circ->Axis().Direction().Dot(p.Axis().Direction())) < 1 - 1e-12))
        return false;
      TopoDS_Vertex v0, v1;
      TopExp::Vertices(e, v0, v1, true);
      if (v0.IsNull() || v1.IsNull() || !(c0 < c1))
        return false;
      // (The curve's ends on its vertices and in the plane, as BRepCheck_Edge and BRepCheck_Vertex have them.)
      const double te = BRep_Tool::Tolerance(e);
      for (const auto& [v, t] : {std::pair(TopExp::FirstVertex(e), c0), std::pair(TopExp::LastVertex(e), c1)})
        if (c->Value(t).Distance(BRep_Tool::Pnt(v)) > BRep_Tool::Tolerance(v) || p.Distance(c->Value(t)) > te)
          return false;
      if (!last.IsNull() && !last.IsSame(v0))
        return false;
      if (first.IsNull())
        first = v0;
      last = v1;
      eps  = std::max(eps, std::max(BRep_Tool::Tolerance(v0), BRep_Tool::Tolerance(e)));
      const size_t edge = edges++;
      if (circ.IsNull())
      {
        segs.push_back({at2(v0), at2(v1), edge, 0.0, v0, v1});
        poly.push_back(at2(v0));
        continue;
      }
      // (Its chords from the wire's start of it, their ends at its vertices.)
      const double r = circ->Radius(), step = 2 * std::acos(1 - 1e-3);
      if (p.Distance(circ->Location()) > te || r <= eps)
        return false;
      const int    nc  = std::max(1, static_cast<int>(std::ceil((c1 - c0) / step)));
      const double sag = r * (1 - std::cos(0.5 * (c1 - c0) / nc));
      const bool   rev = e.Orientation() == TopAbs_REVERSED;
      most_sag         = std::max(most_sag, sag);
      gp_XY prev       = at2(v0);
      for (int k = 1; k <= nc; ++k)
      {
        gp_XY q = at2(v1);
        if (k < nc)
        {
          double qu = 0, qv = 0;
          ElSLib::Parameters(p, c->Value(rev ? c1 - (c1 - c0) * k / nc : c0 + (c1 - c0) * k / nc), qu, qv);
          q = gp_XY(qu, qv);
        }
        segs.push_back({prev, q, edge, sag, k == 1 ? v0 : TopoDS_Vertex(), k == nc ? v1 : TopoDS_Vertex()});
        poly.push_back(prev);
        prev = q;
      }
    }
    if (seen != n || first.IsNull() || !last.IsSame(first))
      return false;
    polys.push_back(std::move(poly));
  }
  if (polys.empty())
    return false;
  // (Segments in x order: each against the ones whose x ranges meet.)
  std::vector<size_t> order(segs.size());
  for (size_t i = 0; i < order.size(); ++i)
    order[i] = i;
  const auto lo_x = [&](size_t i) { return std::min(segs[i].a.X(), segs[i].b.X()); };
  std::sort(order.begin(), order.end(), [&](size_t i, size_t j) { return lo_x(i) < lo_x(j); });
  const auto cross = [](const gp_XY& o, const gp_XY& a, const gp_XY& b) { return (a - o) ^ (b - o); };
  for (size_t x = 0; x < order.size(); ++x)
  {
    const Seg&   s  = segs[order[x]];
    const double hx = std::max(s.a.X(), s.b.X()) + eps + 2 * most_sag;
    for (size_t y = x + 1; y < order.size() && lo_x(order[y]) <= hx; ++y)
    {
      const Seg& t = segs[order[y]];
      // (An arc's chords against each other: one arc, not crossing itself.)
      if (s.edge == t.edge)
        continue;
      const double m = eps + s.sag + t.sag;
      if (std::min(s.a.Y(), s.b.Y()) > std::max(t.a.Y(), t.b.Y()) + m || std::min(t.a.Y(), t.b.Y()) > std::max(s.a.Y(), s.b.Y()) + m)
        continue;
      // (Neighbours at a shared vertex: only folding back on each other is wrong.)
      const auto same   = [](const TopoDS_Vertex& x, const TopoDS_Vertex& y) { return !x.IsNull() && x.IsSame(y); };
      const bool shared = same(s.va, t.va) || same(s.va, t.vb) || same(s.vb, t.va) || same(s.vb, t.vb);
      const gp_XY ds = s.b - s.a, dt = t.b - t.a;
      const double ls = ds.Modulus(), lt = dt.Modulus();
      if (ls <= eps || lt <= eps)
        return false;
      if (shared)
      {
        // (Along one line and turned back onto each other: an end to end pair pointing apart, a pair from or to the
        // same vertex pointing alike.)
        const bool end_to_end = same(s.vb, t.va) || same(s.va, t.vb);
        if (std::abs((ds ^ dt) / (ls * lt)) <= 1e-9 && (end_to_end ? (ds * dt) < 0 : (ds * dt) > 0))
          return false;
        continue;
      }
      // (Apart by more than the tolerance: each other's ends on one side of the other's line, or their spans apart.)
      const double d1 = cross(s.a, s.b, t.a) / ls, d2 = cross(s.a, s.b, t.b) / ls;
      const double d3 = cross(t.a, t.b, s.a) / lt, d4 = cross(t.a, t.b, s.b) / lt;
      if ((d1 > m && d2 > m) || (d1 < -m && d2 < -m) || (d3 > m && d4 > m) || (d3 < -m && d4 < -m))
        continue;
      // (Along one line: apart if their projections don't meet.)
      if (std::abs(d1) <= m && std::abs(d2) <= m)
      {
        const gp_XY  u  = ds / ls;
        const double t0 = (t.a - s.a) * u, t1 = (t.b - s.a) * u;
        if (std::max(t0, t1) < -m || std::min(t0, t1) > ls + m)
          continue;
      }
      return false;
    }
  }
  // Orientation: the face's normal way round, one outer wire, the rest inside it and turned.
  const bool rev   = f.Orientation() == TopAbs_REVERSED;
  const auto area  = [](const std::vector<gp_XY>& q) {
    double a = 0;
    for (size_t i = 0; i < q.size(); ++i)
      a += q[i] ^ q[(i + 1) % q.size()];
    return 0.5 * a;
  };
  const auto inside = [](const std::vector<gp_XY>& q, const gp_XY& pt) {
    bool in = false;
    for (size_t i = 0, j = q.size() - 1; i < q.size(); j = i++)
      if ((q[i].Y() > pt.Y()) != (q[j].Y() > pt.Y()) && pt.X() < (q[j].X() - q[i].X()) * (pt.Y() - q[i].Y()) / (q[j].Y() - q[i].Y()) + q[i].X())
        in = !in;
    return in;
  };
  // (A point on or near a wire's chords: can't tell which side.)
  const auto clear = [&](const std::vector<gp_XY>& q, const gp_XY& pt) {
    for (size_t i = 0, j = q.size() - 1; i < q.size(); j = i++)
    {
      const gp_XY  d = q[i] - q[j];
      const double l = d.SquareModulus(), t = l > 0 ? std::clamp((pt - q[j]) * d / l, 0.0, 1.0) : 0.0;
      if ((q[j] + d * t - pt).Modulus() <= eps + most_sag)
        return false;
    }
    return true;
  };
  int outer = -1;
  for (size_t i = 0; i < polys.size(); ++i)
  {
    const double a = rev ? -area(polys[i]) : area(polys[i]);
    if (a > 0)
    {
      if (outer >= 0)
        return false;
      outer = static_cast<int>(i);
    }
  }
  if (outer < 0)
    return false;
  for (size_t i = 0; i < polys.size(); ++i)
  {
    if (static_cast<int>(i) == outer)
      continue;
    if (!clear(polys[static_cast<size_t>(outer)], polys[i][0]) || !inside(polys[static_cast<size_t>(outer)], polys[i][0]))
      return false;
    for (size_t j = 0; j < polys.size(); ++j)
      if (j != i && static_cast<int>(j) != outer && ((most_sag > 0 && !clear(polys[j], polys[i][0])) || inside(polys[j], polys[i][0])))
        return false;
  }
  return true;
}

// The result's check as BRepCheck_Analyzer's, cheaper where it has planar faces of lines and arcs with many edges (a
// louver's sheet with its slots: 12 of a 14 ms fuse in the wire pair checks): the topology as BRepCheck's, those faces by
// planar_valid, the others by BRepCheck face by face.
static bool cheaply_valid(const TopoDS_Shape& out, bool parallel, ShapeIMap& flagged);

namespace
{
thread_local bool t_target_checked = false;
NOSHAPE_THREAD_SCOPE(t_target_checked);
// Whether this thread's last Boolean of ours checked its whole result (rust_last_checked).
thread_local bool t_full_checked = false;
}

bool rust_last_checked() { return t_full_checked; }

// Whether `s`'s shells, and its solids with them, check clean (BRepCheck_Shell's and BRepCheck_Solid's: closed, oriented,
// the faces joined), its faces taken as they are.
bool shells_valid(const TopoDS_Shape& s)
{
  const auto clean = [](const NCollection_List<BRepCheck_Status>& l) {
    for (const BRepCheck_Status st : l)
      if (st != BRepCheck_NoError)
        return false;
    return true;
  };
  for (TopExp_Explorer so(s, TopAbs_SOLID); so.More(); so.Next())
  {
    for (TopExp_Explorer sh(so.Current(), TopAbs_SHELL); sh.More(); sh.Next())
    {
      const occ::handle<BRepCheck_Shell> r = new BRepCheck_Shell(TopoDS::Shell(sh.Current()));
      r->InContext(so.Current());
      if (!clean(r->Status()) || !clean(r->StatusOnShape(so.Current())))
        return false;
    }
    if (!clean(occ::handle<BRepCheck_Solid>(new BRepCheck_Solid(TopoDS::Solid(so.Current())))->Status()))
      return false;
  }
  for (TopExp_Explorer sh(s, TopAbs_SHELL, TopAbs_SOLID); sh.More(); sh.Next())
    if (!clean(occ::handle<BRepCheck_Shell>(new BRepCheck_Shell(TopoDS::Shell(sh.Current())))->Status()))
      return false;
  return true;
}

RustTargetChecked::RustTargetChecked() { t_target_checked = true; }
RustTargetChecked::~RustTargetChecked() { t_target_checked = false; }

struct RustSectionsShared::Kept
{
  std::vector<TopoDS_Shape>                                       args;
  std::map<std::array<uint32_t, 4>, std::vector<IntTools_Curve>> ahead;
};
RustSectionsShared::RustSectionsShared() : kept(std::make_unique<Kept>()) { t_shared_sections = this; }
RustSectionsShared::~RustSectionsShared() { t_shared_sections = nullptr; }

// The result's check where its target was checked before: the faces `fs` (the result's, in `r`'s order) other than
// the target's left as they were, then the shells.
// The faces of `s` the analyzer `an` flags: their own status, or a wire's, edge's or vertex's of theirs, alone or in
// any context.
static void flagged_faces(const BRepCheck_Analyzer& an, const TopoDS_Shape& s, ShapeIMap& flagged)
{
  const auto bad = [&](const TopoDS_Shape& x) {
    const occ::handle<BRepCheck_Result>& r = an.Result(x);
    if (r.IsNull())
      return false;
    for (const BRepCheck_Status st : r->Status())
      if (st != BRepCheck_NoError)
        return true;
    for (r->InitContextIterator(); r->MoreShapeInContext(); r->NextShapeInContext())
      for (const BRepCheck_Status st : r->StatusOnShape())
        if (st != BRepCheck_NoError)
          return true;
    return false;
  };
  for (TopExp_Explorer fx(s, TopAbs_FACE); fx.More(); fx.Next())
  {
    bool b = bad(fx.Current());
    for (const TopAbs_ShapeEnum t : {TopAbs_WIRE, TopAbs_EDGE, TopAbs_VERTEX})
      for (TopExp_Explorer x(fx.Current(), t); x.More() && !b; x.Next())
        b = bad(x.Current());
    if (b)
      flagged.Add(fx.Current());
  }
}

// `any`: every argument's faces left as they were, not only the target's (an input's own face is checked as it was
// made: c2-impeller-loft's 92 checks are 1836 of their 2888 faces).
static bool made_valid(const TopoDS_Shape& out, const BrepResult& r, const std::vector<TopoDS_Shape>& fs, bool parallel, ShapeIMap& flagged, bool any)
{
  TopoDS_Compound made;
  BRep_Builder    bb;
  bb.MakeCompound(made);
  for (size_t i = 0; i < fs.size(); ++i)
    if (r.face_origin[3 * i] != 0 || (!any && r.face_origin[3 * i + 1] != 0))
      bb.Add(made, fs[i]);
  if (!cheaply_valid(made, parallel, flagged))
  {
    if (!flagged.IsEmpty())
      return false;
    const BRepCheck_Analyzer an(made, true, parallel);
    if (!an.IsValid())
    {
      flagged_faces(an, made, flagged);
      return false;
    }
  }
  return shells_valid(out);
}

static bool result_valid(const TopoDS_Shape& out, bool parallel, ShapeIMap& flagged)
{
  // (Ours says valid, or, its shells clean, which faces aren't (c2-gamma-imported's Boolean 2: two lens slivers, the
  // whole 946-face part's second check 140 ms); where it can't (a shell's edge it counts once), the whole BRepCheck's.)
  if (cheaply_valid(out, parallel, flagged))
    return true;
  if (!flagged.IsEmpty())
    return false;
  const BRepCheck_Analyzer an(out, true, parallel);
  if (an.IsValid())
    return true;
  flagged_faces(an, out, flagged);
  return false;
}

// `out` checked again after its tolerances were raised (`was`: its edges' and vertices' before): the faces flagged
// before and those with an edge or vertex raised, then the shells (c2-gamma-imported's Boolean 2: two lens slivers
// flagged, the whole 946-face part's second check 140 ms); the whole part's check where that finds a fault (or
// nothing was flagged).
static bool valid_after_raise(const TopoDS_Shape& out, const ShapeIMap& flagged,
                              const NCollection_DataMap<TopoDS_Shape, double, TopTools_ShapeMapHasher>& was, bool parallel)
{
  if (!flagged.IsEmpty())
  {
    const auto raised = [&](const TopoDS_Shape& x) {
      const double* t = was.Seek(x);
      const double  now = x.ShapeType() == TopAbs_EDGE ? BRep_Tool::Tolerance(TopoDS::Edge(x)) : BRep_Tool::Tolerance(TopoDS::Vertex(x));
      return t == nullptr || now != *t;
    };
    TopoDS_Compound again;
    BRep_Builder    bb;
    bb.MakeCompound(again);
    for (TopExp_Explorer fx(out, TopAbs_FACE); fx.More(); fx.Next())
    {
      bool b = flagged.Contains(fx.Current());
      for (const TopAbs_ShapeEnum t : {TopAbs_EDGE, TopAbs_VERTEX})
        for (TopExp_Explorer x(fx.Current(), t); x.More() && !b; x.Next())
          b = raised(x.Current());
      if (b)
        bb.Add(again, fx.Current());
    }
    if (BRepCheck_Analyzer(again, true, parallel).IsValid() && shells_valid(out))
      return true;
  }
  return BRepCheck_Analyzer(out, true, parallel).IsValid();
}

static bool cheaply_valid(const TopoDS_Shape& out, bool parallel, ShapeIMap& flagged)
{
  size_t many = 0;
  std::vector<TopoDS_Face> faces;
  std::vector<char>        simple;
  for (TopExp_Explorer x(out, TopAbs_FACE); x.More(); x.Next())
  {
    const TopoDS_Face& f = TopoDS::Face(x.Current());
    bool               lines = !occ::down_cast<Geom_Plane>(BRep_Tool::Surface(f)).IsNull();
    size_t             n     = 0;
    // (Lines only, each a wire's own (no edge inside it, INTERNAL or EXTERNAL: BRepCheck's for that face).)
    for (TopExp_Explorer e(f, TopAbs_EDGE); lines && e.More(); e.Next(), ++n)
    {
      double                        c0 = 0, c1 = 0;
      const occ::handle<Geom_Curve> c  = BRep_Tool::Curve(TopoDS::Edge(e.Current()), c0, c1);
      const TopAbs_Orientation      o  = e.Current().Orientation();
      lines = !c.IsNull() && (!occ::down_cast<Geom_Line>(basis_of(c)).IsNull() || !occ::down_cast<Geom_Circle>(basis_of(c)).IsNull()) && (o == TopAbs_FORWARD || o == TopAbs_REVERSED);
    }
    faces.push_back(f);
    simple.push_back(lines ? 1 : 0);
    if (lines)
      many += n;
  }
  if (many < 64)
    return false;
  // (The shells as the analyzer has them: where each edge is used by two faces the opposite ways round (a seam a
  // face's own twice; in a sheet by one or two) and the faces are joined, so; else BRepCheck_Shell's and
  // BRepCheck_Solid's own (a seam another face meets too).)
  const auto clean = [](const NCollection_List<BRepCheck_Status>& l) {
    for (const BRepCheck_Status st : l)
      if (st != BRepCheck_NoError)
        return false;
    return true;
  };
  for (TopExp_Explorer sx(out, TopAbs_SHELL); sx.More(); sx.Next())
  {
    TopoDS_Shape solid;
    for (TopExp_Explorer so(out, TopAbs_SOLID); so.More() && solid.IsNull(); so.Next())
      for (TopExp_Explorer sh(so.Current(), TopAbs_SHELL); sh.More() && solid.IsNull(); sh.Next())
        if (sh.Current().IsSame(sx.Current()))
          solid = so.Current();
    NCollection_IndexedDataMap<TopoDS_Shape, std::array<int, 3>, TopTools_ShapeMapHasher> uses;
    std::vector<int> group;
    const auto       root = [&](int x) {
      while (group[x] != x)
        x = group[x] = group[group[x]];
      return x;
    };
    bool simple_uses = true;
    int  nf          = 0;
    for (TopExp_Explorer fx(sx.Current(), TopAbs_FACE); fx.More(); fx.Next(), ++nf)
    {
      group.push_back(nf);
      for (TopExp_Explorer ex(fx.Current(), TopAbs_EDGE); ex.More(); ex.Next())
      {
        const TopoDS_Edge& e = TopoDS::Edge(ex.Current());
        if (!uses.Contains(e))
          uses.Add(e, {0, 0, nf});
        std::array<int, 3>& u = uses.ChangeFromKey(e);
        group[root(nf)] = root(u[2]);
        if (BRep_Tool::Degenerated(e) || e.Orientation() == TopAbs_INTERNAL || e.Orientation() == TopAbs_EXTERNAL)
          continue;
        if (BRep_Tool::IsClosed(e, TopoDS::Face(fx.Current())))
          simple_uses = simple_uses && u[0] == 0 && u[1] == 0 && u[2] == nf;
        else
          u[e.Orientation() == TopAbs_FORWARD ? 0 : 1] += 1;
      }
    }
    for (int k = 1; k <= uses.Extent() && simple_uses; ++k)
    {
      const std::array<int, 3>& u = uses(k);
      simple_uses = solid.IsNull() ? u[0] <= 1 && u[1] <= 1 : u[0] == u[1] && u[0] <= 1;
    }
    for (int k = 1; k < nf && simple_uses; ++k)
      simple_uses = root(k) == root(0);
    if (simple_uses)
      continue;
    const occ::handle<BRepCheck_Shell> r = new BRepCheck_Shell(TopoDS::Shell(sx.Current()));
    if (!clean(r->Status()))
      return false;
    if (solid.IsNull())
      continue;
    r->InContext(solid);
    if (!clean(r->StatusOnShape(solid)) || !clean(occ::handle<BRepCheck_Solid>(new BRepCheck_Solid(TopoDS::Solid(solid)))->Status()))
      return false;
  }
  // (Each face on its own: on all threads, as BRepCheck_Analyzer's own; the ones that aren't valid `flagged`.)
  std::vector<char> bad(faces.size(), 0);
  OSD_Parallel::For(0, static_cast<int>(faces.size()), [&](int i) {
    const size_t k = static_cast<size_t>(i);
    bad[k] = (simple[k] && planar_valid(faces[k])) || BRepCheck_Analyzer(faces[k], true, false).IsValid() ? 0 : 1;
  }, !parallel);
  for (size_t k = 0; k < faces.size(); ++k)
    if (bad[k] != 0)
      flagged.Add(faces[k]);
  return flagged.IsEmpty();
}

void brep_occt_ahead(rust::Slice<const uint32_t> pairs)
{
  try
  {
    occt_ahead(pairs);
  }
  catch (...)
  {
  }
}

// A curve as brep_bridge's push_curve lays it out from `d[at]` (`at` moved past it): its degree, its knots without
// repeats and their multiplicities, its poles (x y z) and its weights if rational; false if malformed.
struct FlatCurve
{
  int                 degree = 0;
  std::vector<double> knots;
  std::vector<int>    mults;
  std::vector<gp_Pnt> poles;
  std::vector<double> weights;
};

static bool flat_curve(rust::Slice<const double> d, size_t& at, FlatCurve& c)
{
  if (at + 6 > d.size() || d[at + 1] != 3.0)
    return false;
  c.degree             = static_cast<int>(d[at + 2]);
  const size_t nk      = static_cast<size_t>(d[at + 3]);
  const size_t np      = static_cast<size_t>(d[at + 4]);
  const bool rational  = d[at + 5] != 0;
  const size_t end     = at + 6 + nk + 3 * np + (rational ? np : 0);
  if (c.degree < 1 || np < 2 || nk != np + static_cast<size_t>(c.degree) + 1 || end > d.size())
    return false;
  const double* k = &d[at + 6];
  for (size_t i = 0; i < nk; ++i)
  {
    if (i > 0 && k[i] < k[i - 1])
      return false;
    if (i > 0 && k[i] == k[i - 1])
      ++c.mults.back();
    else
    {
      c.knots.push_back(k[i]);
      c.mults.push_back(1);
    }
  }
  const double* p = k + nk;
  for (size_t i = 0; i < np; ++i)
    c.poles.emplace_back(p[3 * i], p[3 * i + 1], p[3 * i + 2]);
  if (rational)
    c.weights.assign(p + 3 * np, p + 4 * np);
  at = end;
  return true;
}

// noshape's own section of faces a and b (the marcher's, brep::march::own) kept as OCCT's are (t_free's curves, its
// id for the Boolean's edges): its curve and its curves on the faces as B-splines, checked at 17 points to lie on
// them (each face's surface at its curve on it within twice its accuracy, at least 1 um).
static rust::Vec<double> own_section(uint32_t a_arg, uint32_t a_face, uint32_t b_arg, uint32_t b_face, rust::Slice<const double> d)
{
  rust::Vec<double> out;
  if (t_free == nullptr || t_free->srcs == nullptr || d.size() < 3)
    return out;
  const double t0 = d[0], t1 = d[1], accuracy = d[2];
  size_t       at = 3;
  FlatCurve    c[3];
  for (FlatCurve& x : c)
    if (!flat_curve(d, at, x))
      return out;
  auto array = [](const auto& v) {
    NCollection_Array1<std::decay_t<decltype(v[0])>> a(1, static_cast<int>(v.size()));
    for (size_t i = 0; i < v.size(); ++i)
      a(static_cast<int>(i) + 1) = v[i];
    return a;
  };
  auto planar = [](const std::vector<gp_Pnt>& v) {
    NCollection_Array1<gp_Pnt2d> a(1, static_cast<int>(v.size()));
    for (size_t i = 0; i < v.size(); ++i)
      a(static_cast<int>(i) + 1) = gp_Pnt2d(v[i].X(), v[i].Y());
    return a;
  };
  occ::handle<Geom_BSplineCurve>   c3;
  occ::handle<Geom2d_BSplineCurve> on[2];
  try
  {
    c3 = c[0].weights.empty() ? new Geom_BSplineCurve(array(c[0].poles), array(c[0].knots), array(c[0].mults), c[0].degree)
                              : new Geom_BSplineCurve(array(c[0].poles), array(c[0].weights), array(c[0].knots), array(c[0].mults), c[0].degree);
    for (int i = 0; i < 2; ++i)
    {
      const FlatCurve& x = c[i + 1];
      on[i] = x.weights.empty() ? new Geom2d_BSplineCurve(planar(x.poles), array(x.knots), array(x.mults), x.degree)
                                : new Geom2d_BSplineCurve(planar(x.poles), array(x.weights), array(x.knots), array(x.mults), x.degree);
    }
  }
  catch (const Standard_Failure&)
  {
    return out;
  }
  const TopoDS_Face fa = TopoDS::Face(input(*t_free->srcs, a_arg, TopAbs_FACE, a_face));
  const TopoDS_Face fb = TopoDS::Face(input(*t_free->srcs, b_arg, TopAbs_FACE, b_face));
  const occ::handle<Geom_Surface> s[2] = {BRep_Tool::Surface(fa), BRep_Tool::Surface(fb)};
  const double within = std::max(2 * accuracy, 1e-6);
  for (int k = 0; k <= 16; ++k)
  {
    const double t = t0 + (t1 - t0) * k / 16;
    const gp_Pnt p = c3->Value(t);
    for (int i = 0; i < 2; ++i)
    {
      const gp_Pnt2d q = on[i]->Value(t);
      if (s[i].IsNull() || s[i]->Value(q.X(), q.Y()).Distance(p) > within)
        return out;
    }
  }
  const IntTools_Curve ic(occ::handle<Geom_Curve>(c3), occ::handle<Geom2d_Curve>(on[0]), occ::handle<Geom2d_Curve>(on[1]), std::max(accuracy, Precision::Confusion()));
  out.push_back(static_cast<double>(t_free->curves.size()));
  out.push_back(section_tol(ic, fa, fb));
  t_free->curves.push_back({{fa, fb}, ic});
  t_free->moved.emplace_back();
  return out;
}

rust::Vec<double> brep_own_section(uint32_t a_arg, uint32_t a_face, uint32_t b_arg, uint32_t b_face, rust::Slice<const double> data)
{
  try
  {
    return own_section(a_arg, a_face, b_arg, b_face, data);
  }
  catch (...)
  {
    return rust::Vec<double>();
  }
}

// Whether a solid is inside out (its faces' normals pointing in): a planar face whose plane holds the solid's
// vertices at one extreme says it cheaply, its normal pointing away from them, or at them with its box there too;
// none such: its volume's sign.
bool solid_inside_out(const TopoDS_Shape& solid)
{
  ShapeIMap vertices;
  TopExp::MapShapes(solid, TopAbs_VERTEX, vertices);
  std::vector<gp_Pnt> points;
  points.reserve(vertices.Extent());
  double tol = Precision::Confusion();
  for (int i = 1; i <= vertices.Extent(); ++i)
  {
    const TopoDS_Vertex& v = TopoDS::Vertex(vertices(i));
    points.push_back(BRep_Tool::Pnt(v));
    tol = std::max(tol, BRep_Tool::Tolerance(v));
  }
  Bnd_Box box;
  for (TopExp_Explorer e(solid, TopAbs_FACE); e.More(); e.Next())
  {
    const TopoDS_Face&      f     = TopoDS::Face(e.Current());
    occ::handle<Geom_Plane> plane = occ::down_cast<Geom_Plane>(BRep_Tool::Surface(f));
    if (plane.IsNull())
      continue;
    const gp_Ax3& ax = plane->Position();
    gp_Dir        n  = ax.XDirection().Crossed(ax.YDirection());
    if (f.Orientation() == TopAbs_REVERSED)
      n.Reverse();
    const double d = gp_Vec(plane->Location().XYZ()).Dot(n);
    double lo = d, hi = d;
    for (const gp_Pnt& p : points)
    {
      const double x = gp_Vec(p.XYZ()).Dot(n);
      lo = std::min(lo, x);
      hi = std::max(hi, x);
    }
    if (hi - lo <= 2 * tol)
      continue;
    if (d >= hi - tol)
      return false;
    if (d > lo + tol)
      continue;
    // At the vertices' extreme, unless a curved face bulges past it (its box says).
    if (box.IsVoid())
    {
      BRepBndLib::Add(solid, box, false);
      for (TopExp_Explorer x(solid, TopAbs_EDGE); x.More(); x.Next())
        tol = std::max(tol, BRep_Tool::Tolerance(TopoDS::Edge(x.Current())));
      for (TopExp_Explorer x(solid, TopAbs_FACE); x.More(); x.Next())
        tol = std::max(tol, BRep_Tool::Tolerance(TopoDS::Face(x.Current())));
    }
    double x0, y0, z0, x1, y1, z1;
    box.Get(x0, y0, z0, x1, y1, z1);
    double blo = d;
    for (int c = 0; c < 8; ++c)
      blo = std::min(blo, gp_Vec(c & 1 ? x1 : x0, c & 2 ? y1 : y0, c & 4 ? z1 : z0).Dot(n));
    if (d <= blo + 3 * tol)
      return true;
  }
  // Its volume's sign: by a few points a face where that is far from nothing, else and before it's called inside out
  // integrated to 5 % (OCCT's adaptive integration: cf-surface-pattern's B-spline part took 220 ms a check).
  TopoDS_Compound nothing;
  BRep_Builder().MakeCompound(nothing);
  if (const rust::Vec<double> v = volume_change_within(OcShape(nothing), OcShape(solid), -1, 100000); v.size() == 2 && v[0] > 5 * v[1])
    return false;
  GProp_GProps g;
  BRepGProp::VolumeProperties(solid, g, 0.05, true);
  return g.Mass() < 0;
}

bool shape_inside_out(const OcShape& s)
{
  for (TopExp_Explorer e(s.shape, TopAbs_SOLID); e.More(); e.Next())
    if (solid_inside_out(e.Current()))
      return true;
  return false;
}

// The edges of its solids' shells on one face only (not a seam or a degenerated edge): a hole in a solid.
size_t shape_open_edges(const OcShape& s)
{
  size_t open = 0;
  for (TopExp_Explorer so(s.shape, TopAbs_SOLID); so.More(); so.Next())
  {
    for (TopExp_Explorer x(so.Current(), TopAbs_SHELL); x.More(); x.Next())
    {
      NCollection_IndexedDataMap<TopoDS_Shape, NCollection_List<TopoDS_Shape>, TopTools_ShapeMapHasher> ef;
      TopExp::MapShapesAndAncestors(x.Current(), TopAbs_EDGE, TopAbs_FACE, ef);
      for (int i = 1; i <= ef.Extent(); ++i)
      {
        const TopoDS_Edge& ed = TopoDS::Edge(ef.FindKey(i));
        if (ef(i).Extent() == 1 && !BRep_Tool::Degenerated(ed) && !BRep_Tool::IsClosed(ed, TopoDS::Face(ef(i).First())))
          ++open;
      }
    }
  }
  return open;
}

// Whether a solid's shell has an edge on its boundary once: a hole in it (an edge inside a face, INTERNAL, isn't: a
// Shell's slab union keeps them, shell-corpus 8b2df1c30cfd75db). OCCT's checker calls such a solid valid.
bool solid_has_open_edge(const OcShape& s)
{
  for (TopExp_Explorer so(s.shape, TopAbs_SOLID); so.More(); so.Next())
    for (TopExp_Explorer sh(so.Current(), TopAbs_SHELL); sh.More(); sh.Next())
    {
      NCollection_DataMap<TopoDS_Shape, int, TopTools_ShapeMapHasher> uses;
      for (TopExp_Explorer e(sh.Current(), TopAbs_EDGE); e.More(); e.Next())
      {
        const TopAbs_Orientation o = e.Current().Orientation();
        if ((o != TopAbs_FORWARD && o != TopAbs_REVERSED) || BRep_Tool::Degenerated(TopoDS::Edge(e.Current())))
          continue;
        if (int* n = uses.ChangeSeek(e.Current()))
          ++*n;
        else
          uses.Bind(e.Current(), 1);
      }
      for (NCollection_DataMap<TopoDS_Shape, int, TopTools_ShapeMapHasher>::Iterator it(uses); it.More(); it.Next())
        if (it.Value() == 1)
          return true;
    }
  return false;
}

// Two arguments of edges alone (a fill pattern's probes: an instance's circle against a boundary's line) whose lines
// and circles can't run together along a length: lines not on one line, circles not one circle, a line not all but
// tangent to a circle in its plane. Their common is empty, as OCCT's (crossing points aren't a common of edges).
static bool edges_apart(const OcShape& a, const OcShape& b)
{
  if (a.map(TopAbs_FACE).Extent() != 0 || b.map(TopAbs_FACE).Extent() != 0 || a.map(TopAbs_EDGE).Extent() == 0 || b.map(TopAbs_EDGE).Extent() == 0)
    return false;
  const ShapeIMap& ea = a.map(TopAbs_EDGE);
  const ShapeIMap& eb = b.map(TopAbs_EDGE);
  for (int i = 1; i <= ea.Extent(); ++i)
    for (int j = 1; j <= eb.Extent(); ++j)
    {
      const TopoDS_Edge& x = TopoDS::Edge(ea(i));
      const TopoDS_Edge& y = TopoDS::Edge(eb(j));
      if (BRep_Tool::Degenerated(x) || BRep_Tool::Degenerated(y))
        return false;
      const double            reach = std::max(1e-6, 100 * (BRep_Tool::Tolerance(x) + BRep_Tool::Tolerance(y)));
      const BRepAdaptor_Curve cx(x), cy(y);
      const GeomAbs_CurveType tx = cx.GetType(), ty = cy.GetType();
      if ((tx != GeomAbs_Line && tx != GeomAbs_Circle) || (ty != GeomAbs_Line && ty != GeomAbs_Circle))
        return false;
      if (tx == GeomAbs_Line && ty == GeomAbs_Line)
      {
        const gp_Lin l = cx.Line(), m = cy.Line();
        if (l.Direction().IsParallel(m.Direction(), 1e-6) && l.Distance(m.Location()) <= reach)
          return false;
        continue;
      }
      if (tx == GeomAbs_Circle && ty == GeomAbs_Circle)
      {
        const gp_Circ c = cx.Circle(), d = cy.Circle();
        if (c.Location().Distance(d.Location()) <= reach && std::abs(c.Radius() - d.Radius()) <= reach && c.Axis().Direction().IsParallel(d.Axis().Direction(), 1e-6))
          return false;
        continue;
      }
      const gp_Lin  l = tx == GeomAbs_Line ? cx.Line() : cy.Line();
      const gp_Circ c = tx == GeomAbs_Circle ? cx.Circle() : cy.Circle();
      const gp_Pln  plane(c.Location(), c.Axis().Direction());
      const bool    in_plane = std::abs(l.Direction().Dot(c.Axis().Direction())) <= 1e-6 && plane.Distance(l.Location()) <= reach;
      if (in_plane && std::abs(l.Distance(c.Location()) - c.Radius()) <= reach)
        return false;
    }
  return true;
}

// A Shell's slab Boolean (quick_boolean's; the replay's of one, set_boolean_slab): ours, its one band.
static thread_local bool t_slab = false;
NOSHAPE_THREAD_SCOPE(t_slab);

static bool rust_boolean_tried(uint8_t op, const std::vector<TopoDS_Shape>& args, std::vector<const OcShape*>& srcs,
                               std::vector<std::unique_ptr<OcShape>>& own, TopoDS_Shape& out,
                               occ::handle<BRepTools_History>& hist, double fuzzy, bool touching_only, bool scaled_inputs,
                               bool or_plain);

// An exception inside it (an OCCT call on a shape it made: Standard_NullObject in asm-scissor-lift's Hole 2) declines,
// so OCCT's Boolean runs; a stop (cancelled, over the memory budget, the replay's strict decline) stays one.
bool rust_boolean(uint8_t op, const std::vector<TopoDS_Shape>& args, std::vector<const OcShape*>& srcs,
                  std::vector<std::unique_ptr<OcShape>>& own, TopoDS_Shape& out, occ::handle<BRepTools_History>& hist,
                  double fuzzy, bool touching_only, bool scaled_inputs, bool or_plain)
{
  try
  {
    return rust_boolean_tried(op, args, srcs, own, out, hist, fuzzy, touching_only, scaled_inputs, or_plain);
  }
  catch (const Standard_Failure&)
  {
    out.Nullify();
    hist.Nullify();
    return decline("an exception inside it");
  }
}

static bool rust_boolean_tried(uint8_t op, const std::vector<TopoDS_Shape>& args, std::vector<const OcShape*>& srcs,
                               std::vector<std::unique_ptr<OcShape>>& own, TopoDS_Shape& out,
                               occ::handle<BRepTools_History>& hist, double fuzzy, bool touching_only, bool scaled_inputs,
                               bool or_plain)
{
  t_full_checked = false;
  // A stale regeneration's Boolean stops (as OCCT's does through its progress indicator).
  const std::atomic<bool>* cancel = thread_cancel_flag();
  auto stop = [&] {
    if (cancel != nullptr && cancel->load(std::memory_order_relaxed))
      fail_op("cancelled");
  };
  stop();
  // A sheet cut by 64 sheets or more: ours says its untouched edges and vertices Modified, as OCCT's path does where it
  // cuts scaled copies (op_boolean's ScaledInputs); where it doesn't scale, OCCT's.
  if (op == 1 && args.size() > 64 && (working_scale() == 1.0 || std::getenv("NOSHAPE_BOOL_NO_SCALE") != nullptr)
      && std::none_of(args.begin(), args.end(), [](const TopoDS_Shape& a) { return TopExp_Explorer(a, TopAbs_SOLID).More(); }))
    return decline("a sheet cut by many sheets, unscaled");
  srcs.resize(args.size(), nullptr);
  for (size_t i = 0; i < args.size(); ++i)
    if (srcs[i] == nullptr || !srcs[i]->shape.IsEqual(args[i]))
    {
      own.push_back(std::make_unique<OcShape>(args[i]));
      srcs[i] = own.back().get();
    }
  if (op == 2 && args.size() == 2 && edges_apart(*srcs[0], *srcs[1]))
  {
    BRep_Builder    bb;
    TopoDS_Compound empty;
    bb.MakeCompound(empty);
    out  = empty;
    hist = new BRepTools_History();
    for (const OcShape* x : srcs)
      for (const TopAbs_ShapeEnum t : {TopAbs_EDGE, TopAbs_VERTEX})
      {
        const ShapeIMap& m = x->map(t);
        for (int k = 1; k <= m.Extent(); ++k)
          hist->Remove(m(k));
      }
    t_built.set = false;
    return true;
  }
  // A tool that's inside out (a mirror's image not turned back: c2-sm-louver's Mirror 2 cutter, its volume below
  // zero): ours classifies every point against its faces' normals the wrong way round and declines late ("no clean
  // ray", 0.35 s; OCCT takes it as it is). Declined first; found once a shape. (An object inside out is taken alike:
  // a fuse of one, OCCT's result.)
  for (size_t i = 1; i < args.size(); ++i)
  {
    int inside_out = srcs[i]->myInsideOut.load(std::memory_order_relaxed);
    if (inside_out < 0)
    {
      inside_out = 0;
      for (TopExp_Explorer e(args[i], TopAbs_SOLID); e.More() && inside_out == 0; e.Next())
        inside_out = solid_inside_out(e.Current()) ? 1 : 0;
      srcs[i]->myInsideOut.store(inside_out, std::memory_order_relaxed);
    }
    if (inside_out == 1)
      return decline("an inside-out tool");
  }
  std::vector<BrepBody> bodies(args.size());
  double                max_tol = 0;
  {
    const KernelTimer timer("boolean.rust.convert");
    for (size_t i = 0; i < args.size(); ++i)
      if (const char* why = cached_body(*srcs[i], bodies[i], max_tol))
        return decline(why);
  }
  // A line's common with a solid whose vertices alone are tolerant (model-core's rays at bodies with a few):
  // those vertices are judged by their own tolerances here (far from the line, else declined), the rest by the
  // edges' and faces'.
  if (max_tol > kMaxTol && args.size() == 2 && srcs[0]->map(TopAbs_FACE).Extent() == 0 && srcs[0]->map(TopAbs_EDGE).Extent() == 1)
  {
    double ef = 0;
    for (const OcShape* x : srcs)
    {
      const ShapeIMap& em = x->map(TopAbs_EDGE);
      for (int k = 1; k <= em.Extent(); ++k)
        ef = std::max(ef, BRep_Tool::Tolerance(TopoDS::Edge(em(k))));
      const ShapeIMap& fm = x->map(TopAbs_FACE);
      for (int k = 1; k <= fm.Extent(); ++k)
        ef = std::max(ef, BRep_Tool::Tolerance(TopoDS::Face(fm(k))));
    }
    const ShapeIMap& lv = srcs[0]->map(TopAbs_VERTEX);
    for (int k = 1; k <= lv.Extent(); ++k)
      ef = std::max(ef, BRep_Tool::Tolerance(TopoDS::Vertex(lv(k))));
    if (ef <= kMaxTol && lv.Extent() == 2)
    {
      const gp_Pnt a = BRep_Tool::Pnt(TopoDS::Vertex(lv(1))), z = BRep_Tool::Pnt(TopoDS::Vertex(lv(2)));
      const gp_Vec d(a, z);
      const ShapeIMap& sv = srcs[1]->map(TopAbs_VERTEX);
      for (int k = 1; k <= sv.Extent(); ++k)
      {
        const TopoDS_Vertex& v  = TopoDS::Vertex(sv(k));
        const double         vt = BRep_Tool::Tolerance(v);
        if (vt <= kMaxTol)
          continue;
        const gp_Pnt p = BRep_Tool::Pnt(v);
        const double t = std::clamp(gp_Vec(a, p).Dot(d) / d.SquareMagnitude(), 0.0, 1.0);
        // (Within ten times the two tolerances: the Rust side's grey zone.)
        if (p.Distance(a.Translated(d * t)) <= 10 * (vt + std::max(ef, 1e-7)))
          return decline("a tolerant vertex near the line");
      }
      max_tol = ef;
    }
  }
  // A sheet's shells are rebuilt as OCCT's (sheet_shells); its wires and compsolids aren't.
  for (size_t i = 0; i < args.size(); ++i)
  {
    if (srcs[i]->map(TopAbs_SOLID).Extent() > 0 || srcs[i]->map(TopAbs_FACE).Extent() == 0)
      continue;
    std::vector<std::pair<uint32_t, TopoDS_Shape>> cs;
    collect_containers(args[i], static_cast<uint32_t>(i), cs);
    if (std::any_of(cs.begin(), cs.end(), [](const auto& c) { return c.second.ShapeType() != TopAbs_SHELL; }))
      return decline("a sheet of wires");
  }
  // Tolerant sub-shapes that meet no other argument where their tolerance would matter: each sub-shape of another
  // argument near one (their boxes, grown by the grey band of the tolerances, meeting) is on it exactly (within the
  // rest's tolerance: OCCT and the Boolean put them together alike) or clearly apart (past the grey band of the two
  // tolerances, which OCCT merges within); then the Boolean goes by the rest's tolerance. Else declined.
  if (max_tol > kMaxTol && args.size() >= 2)
  {
    double rest = 0;
    auto   tol_of = [](const TopoDS_Shape& x) {
      return x.ShapeType() == TopAbs_VERTEX ? BRep_Tool::Tolerance(TopoDS::Vertex(x)) : x.ShapeType() == TopAbs_EDGE ? BRep_Tool::Tolerance(TopoDS::Edge(x)) : BRep_Tool::Tolerance(TopoDS::Face(x));
    };
    std::vector<std::pair<size_t, TopoDS_Shape>> tolerant;
    for (size_t i = 0; i < args.size(); ++i)
      for (const TopAbs_ShapeEnum t : {TopAbs_VERTEX, TopAbs_EDGE, TopAbs_FACE})
      {
        const ShapeIMap& m = srcs[i]->map(t);
        for (int k = 1; k <= m.Extent(); ++k)
        {
          const double tx = tol_of(m(k));
          if (tx <= kMaxTol)
            rest = std::max(rest, tx);
          else
            tolerant.emplace_back(i, m(k));
        }
      }
    const double exact   = 2 * std::max(rest, 1e-7);
    // (Tolerant vertices and edges alone: noshape's Boolean goes by each one's own tolerance, OCCT's rule, the
    // Boolean's by the rest.)
    // (Tolerant faces: each with nothing of another argument in its grey band, the vertices and edges by their own
    // rule as above; a Shell slab fuse's part has hundreds of tolerant vertices and edges and a face or two of
    // 1e-5 (OCCT's nominal; their real 1e-7).)
    // (A tolerant face up to half a millimetre goes by its own tolerance too (noshape's Boolean has each face's:
    // Shell's slab faces of 7.5e-5 with another slab's vertex 6.7e-5 off them).)
    tolerant.erase(std::remove_if(tolerant.begin(), tolerant.end(), [&](const auto& x) { return x.second.ShapeType() != TopAbs_FACE || tol_of(x.second) <= 5e-4; }), tolerant.end());
    bool reaches = tolerant.size() > 64;
    std::vector<Bnd_Box> whole(args.size());
    for (size_t i = 0; i < args.size() && !reaches; ++i)
      BRepBndLib::Add(srcs[i]->shape, whole[i]);
    for (const auto& [i, x] : tolerant)
    {
      if (reaches)
        break;
      const double tx = tol_of(x);
      Bnd_Box      b;
      BRepBndLib::Add(x, b);
      b.Enlarge(GREY_TOL * (tx + kMaxTol));
      for (size_t j = 0; j < args.size() && !reaches; ++j)
      {
        if (j == i || b.IsOut(whole[j]))
          continue;
        for (const TopAbs_ShapeEnum t : {TopAbs_VERTEX, TopAbs_EDGE, TopAbs_FACE})
        {
          const ShapeIMap& m = srcs[j]->map(t);
          for (int q = 1; q <= m.Extent() && !reaches; ++q)
          {
            Bnd_Box yb;
            BRepBndLib::Add(m(q), yb);
            if (b.IsOut(yb))
              continue;
            BRepExtrema_DistShapeShape dist(x, m(q));
            const double d = dist.IsDone() ? dist.Value() : 0.0;
            // (The other's own tolerance up to the ordinary: a tolerant vertex or edge goes by its rule.)
            reaches = !dist.IsDone() || (d > exact && d <= (std::getenv("NOSHAPE_X_FT") ? 1.5 : GREY_TOL) * (tx + std::min(tol_of(m(q)), kMaxTol)));
          }
        }
      }
    }
    if (!reaches)
      max_tol = rest;
  }
  if (max_tol > kMaxTol)
    return decline("a tolerant input");
  // Arguments sharing sub-shapes (a joint's tools made from the part's faces): each shared vertex, edge and face of a
  // later argument named with the first one's it is (kind 0 vertex, 1 edge, 2 face; argument, index; the first's
  // argument, index), so ours keeps it as it is (OCCT's Kept). (One map of every argument's so far: a pattern's
  // thousand instances against each other took seconds pair by pair.)
  std::vector<uint32_t> shared;
  {
    const TopAbs_ShapeEnum kinds[] = {TopAbs_VERTEX, TopAbs_EDGE, TopAbs_FACE};
    for (uint32_t kind = 0; kind < 3; ++kind)
    {
      NCollection_DataMap<TopoDS_Shape, std::pair<uint32_t, uint32_t>, TopTools_ShapeMapHasher> first;
      for (size_t i = 0; i < args.size(); ++i)
      {
        const ShapeIMap& m = srcs[i]->map(kinds[kind]);
        for (int k = 1; k <= m.Extent(); ++k)
        {
          if (const std::pair<uint32_t, uint32_t>* at = first.Seek(m(k)))
          {
            if (at->first != i)
              shared.insert(shared.end(), {kind, static_cast<uint32_t>(i), static_cast<uint32_t>(k - 1), at->first, at->second});
          }
          else
            first.Bind(m(k), {static_cast<uint32_t>(i), static_cast<uint32_t>(k - 1)});
        }
      }
    }
  }
  // Kept as they are where everything at them is shared (an edge whose faces are all shared, in every argument, its
  // vertices with only such edges; a face with only such edges): OCCT keeps those. Where two other arguments' faces
  // on different planes meet one, their section reaches it and OCCT remakes it (Modified, at the same place: it never
  // changes an input's tolerance), with the edges and faces on it: ours remakes it too; where they only touch it (their
  // section is it), OCCT keeps it, ours too (788f0e94: two plates sharing an edge, fused). Where only faces on one plane
  // meet it, OCCT keeps or remakes it as its rounding falls (corpus2 4006f865 kept, 1b2319a3 one corner remade, its
  // mirror image kept), and other surfaces aren't read here: ours remakes it, the same shapes at the same places (lead
  // 11-17; the replay's "shared shapes relabelled"). Sheets' are declined (corpus2 1230858b: our sheets' faces turned
  // otherwise than OCCT's).
  if (!shared.empty())
  {
    NCollection_DataMap<TopoDS_Shape, int, TopTools_ShapeMapHasher> in_args;
    for (size_t i = 0; i < args.size(); ++i)
      for (const TopAbs_ShapeEnum t : {TopAbs_VERTEX, TopAbs_EDGE, TopAbs_FACE})
      {
        const ShapeIMap& m = srcs[i]->map(t);
        for (int k = 1; k <= m.Extent(); ++k)
          if (int* n = in_args.ChangeSeek(m(k)))
            ++*n;
          else
            in_args.Bind(m(k), 1);
      }
    auto is_shared = [&](const TopoDS_Shape& x) {
      const int* n = in_args.Seek(x);
      return n != nullptr && *n > 1;
    };
    std::vector<TopTools_IndexedDataMapOfShapeListOfShape> ef(args.size()), vf(args.size()), ve(args.size());
    for (size_t i = 0; i < args.size(); ++i)
    {
      TopExp::MapShapesAndAncestors(args[i], TopAbs_EDGE, TopAbs_FACE, ef[i]);
      TopExp::MapShapesAndAncestors(args[i], TopAbs_VERTEX, TopAbs_FACE, vf[i]);
      TopExp::MapShapesAndAncestors(args[i], TopAbs_VERTEX, TopAbs_EDGE, ve[i]);
    }
    auto all_of = [&](const std::vector<TopTools_IndexedDataMapOfShapeListOfShape>& anc, const TopoDS_Shape& x, const auto& ok) {
      for (const TopTools_IndexedDataMapOfShapeListOfShape& m : anc)
        if (const NCollection_List<TopoDS_Shape>* l = m.Seek(x))
          for (const TopoDS_Shape& y : *l)
            if (!ok(y))
              return false;
      return true;
    };
    auto faces_shared = [&](const TopoDS_Shape& e) { return is_shared(e) && all_of(ef, e, is_shared); };
    auto vertex_kept  = [&](const TopoDS_Shape& v) { return is_shared(v) && all_of(ve, v, faces_shared); };
    auto edge_kept    = [&](const TopoDS_Shape& e) {
      TopoDS_Vertex v0, v1;
      TopExp::Vertices(TopoDS::Edge(e), v0, v1);
      return faces_shared(e) && (v0.IsNull() || vertex_kept(v0)) && (v1.IsNull() || vertex_kept(v1));
    };
    auto face_kept = [&](const TopoDS_Shape& f) {
      for (TopExp_Explorer x(f, TopAbs_EDGE); x.More(); x.Next())
        if (!edge_kept(x.Current()))
          return false;
      return true;
    };
    // 1: on one plane; 0: not; -1: other surfaces.
    auto one_plane = [](const TopoDS_Face& a, const TopoDS_Face& b) {
      const BRepAdaptor_Surface sa(a, false), sb(b, false);
      if (sa.GetType() != GeomAbs_Plane || sb.GetType() != GeomAbs_Plane)
        return -1;
      const gp_Pln pa = sa.Plane(), pb = sb.Plane();
      return pa.Axis().Direction().IsParallel(pb.Axis().Direction(), 1e-9) && pa.Distance(pb.Location()) <= 1e-7 ? 1 : 0;
    };
    // Two faces on different planes, each with `x` on its boundary, meeting only there (or, at a vertex, along a
    // shared edge at it): their section is `x` itself and doesn't reach past it (two plates touching along a shared
    // edge, each one's faces either side of it: OCCT keeps both as they were). A straight edge's planes meet along its
    // line; at a vertex, a micrometre either way along the planes' line is in neither face or on a shared edge.
    auto touch_only = [&](const TopoDS_Shape& x, bool vertex, const TopoDS_Face& fa, const TopoDS_Face& fb) {
      if (!vertex)
        return BRepAdaptor_Curve(TopoDS::Edge(x)).GetType() == GeomAbs_Line;
      const gp_Pnt v = BRep_Tool::Pnt(TopoDS::Vertex(x));
      const gp_Vec d = gp_Vec(BRepAdaptor_Surface(fa, false).Plane().Axis().Direction()).Crossed(gp_Vec(BRepAdaptor_Surface(fb, false).Plane().Axis().Direction()));
      if (d.Magnitude() < 1e-9)
        return false;
      const gp_Vec u = d.Normalized();
      // (Along a shared straight edge leaving the vertex that way.)
      auto along_shared = [&](const gp_Vec& w) {
        for (size_t i = 0; i < args.size(); ++i)
          if (const NCollection_List<TopoDS_Shape>* l = ve[i].Seek(x))
            for (const TopoDS_Shape& e : *l)
            {
              if (!is_shared(e) || BRepAdaptor_Curve(TopoDS::Edge(e)).GetType() != GeomAbs_Line)
                continue;
              TopoDS_Vertex v0, v1;
              TopExp::Vertices(TopoDS::Edge(e), v0, v1);
              const TopoDS_Vertex& other = v0.IsSame(x) ? v1 : v0;
              if (other.IsNull())
                continue;
              const gp_Vec g(v, BRep_Tool::Pnt(other));
              if (g.Magnitude() > 0 && g.Normalized().Crossed(w).Magnitude() < 1e-9 && g.Dot(w) > 0)
                return true;
            }
        return false;
      };
      for (const double side : {1.0, -1.0})
      {
        const gp_Pnt q = v.Translated(u * (side * 1e-6));
        const auto in = [&](const TopoDS_Face& f) {
          const TopAbs_State st = BRepClass_FaceClassifier(f, q, 1e-7).State();
          return st == TopAbs_IN || st == TopAbs_ON;
        };
        if (in(fa) && in(fb) && !along_shared(u * side))
          return false;
      }
      return true;
    };
    // 2: faces on different planes touch it only (any others on one plane); 1: only faces on one plane meet it; 0: a
    // section may reach it; -1: unknown.
    auto quiet = [&](const TopoDS_Shape& x, bool vertex) {
      std::vector<std::pair<size_t, TopoDS_Face>> own;
      for (size_t i = 0; i < args.size(); ++i)
        if (const NCollection_List<TopoDS_Shape>* l = (vertex ? vf[i] : ef[i]).Seek(x))
          for (const TopoDS_Shape& f : *l)
            if (!is_shared(f))
              own.emplace_back(i, TopoDS::Face(f));
      bool unknown = false, reach = false, touch = false;
      for (size_t a = 0; a < own.size(); ++a)
        for (size_t b = a + 1; b < own.size(); ++b)
          if (own[a].first != own[b].first)
          {
            const int p = one_plane(own[a].second, own[b].second);
            if (p < 0)
              unknown = true;
            else if (p == 0 && touch_only(x, vertex, own[a].second, own[b].second))
              touch = true;
            else if (p == 0)
              reach = true;
          }
      return unknown ? -1 : reach ? 0 : touch ? 2 : 1;
    };
    const bool sheets = std::any_of(srcs.begin(), srcs.end(), [](const auto& x) { return x->map(TopAbs_SOLID).Extent() == 0; });
    const TopAbs_ShapeEnum kinds[] = {TopAbs_VERTEX, TopAbs_EDGE, TopAbs_FACE};
    std::vector<uint32_t> steady;
    for (size_t k = 0; k + 4 < shared.size(); k += 5)
    {
      const TopoDS_Shape& x = input(srcs, shared[k + 1], kinds[shared[k]], shared[k + 2]);
      const int q = shared[k] < 2 ? quiet(x, shared[k] == 0) : 0;
      if ((shared[k] == 0 ? vertex_kept(x) : shared[k] == 1 ? edge_kept(x) : face_kept(x)) || q == 2)
        steady.insert(steady.end(), shared.begin() + static_cast<std::ptrdiff_t>(k), shared.begin() + static_cast<std::ptrdiff_t>(k + 5));
      else if (sheets && shared[k] < 2 && q != 0)
        return decline("a shared shape of sheets OCCT may keep or remake");
    }
    shared = std::move(steady);
  }
  // Two points are one within both their tolerances (OCCT's rule; a fuzzy Boolean adds its value to each).
  const double tol = 2 * (std::max(max_tol, 1e-7) + fuzzy);
  BrepResult   r;
  t_built.set = false;
  FreeSections free;
  free.srcs       = &srcs;
  free.exact.srcs = &srcs;
  t_free          = &free;
  RustSectionsShared::Kept* const kept = t_shared_sections != nullptr ? t_shared_sections->kept.get() : nullptr;
  const bool same_args = kept != nullptr && kept->args.size() == args.size() && std::equal(args.begin(), args.end(), kept->args.begin(), [](const TopoDS_Shape& x, const TopoDS_Shape& y) { return x.IsEqual(y); });
  if (same_args)
    free.ahead = std::move(kept->ahead);
  struct Reset
  {
    FreeSections&                   free;
    RustSectionsShared::Kept* const kept;
    const std::vector<TopoDS_Shape>& args;
    ~Reset()
    {
      t_free = nullptr;
      if (kept == nullptr)
        return;
      kept->args  = args;
      kept->ahead = std::move(free.ahead);
    }
  } reset{free, kept, args};
  {
    const KernelTimer     timer("boolean.rust.brep");
    const RustMemoryWatch watch;
    if (!brep_boolean(op, rust::Slice<const BrepBody>(bodies.data(), bodies.size()), rust::Slice<const uint32_t>(shared.data(), shared.size()), tol, fuzzy, static_cast<uint8_t>((touching_only ? 1 : 0) | (scaled_inputs ? 2 : 0) | (t_slab || brep_slab() ? 4 : 0) | (or_plain ? 8 : 0) | (kept != nullptr ? 16 : 0) | (same_args ? 32 : 0)), r))
    {
      // (Declined "cancelled": stopped, not handed to OCCT; so past the memory budget, with OCCT's error.)
      stop();
      if (RustMemoryWatch::over())
        fail_op("operation stopped: it needed more than " + std::to_string(RustMemoryWatch::budget_mb()) + " MB of memory");
      return decline(nullptr);
    }
  }
  const KernelTimer timer("boolean.rust.build");
  stop();
  if (const char* why = build(r, srcs, max_tol > 0 ? max_tol : 1e-7, out, hist))
    return decline(why);
  // (Stopped while building (the cancel flag, a budget's deadline): OCCT's path stops at once with its error.)
  stop();
  if (noshape_should_break() != 0)
    return decline(nullptr);
  // The result as OCCT's checker sees it, up to 2000 faces and 256 wires a face (a bigger one's check costs seconds:
  // the knurl's 2 s; its wires' check goes by pairs: a plate's face with 1739 holes 0.4 s): an invalid one declines
  // and OCCT builds the Boolean (invalid results of ours, fed into later OCCT operations, crashed them: fuzz seed
  // 1144's mirror fuse and Shell common).
  size_t most_wires = 0;
  for (const TopoDS_Shape& f : t_built.f)
  {
    size_t n = 0;
    for (TopoDS_Iterator it(f); it.More(); it.Next())
      ++n;
    most_wires = std::max(most_wires, n);
  }
  const bool full_check = r.face_origin.size() / 3 <= 2000 && most_wires <= 256;
  // (An edge's range a rounding past its curve on a face (a hyperbola's piece whose end went to its vertex, 1e-6 on,
  // its curve on the cone OCCT's B-spline to the old end): narrowed to what its curves on its faces cover, as OCCT's
  // (an invalid range otherwise). Where the result is checked.)
  if (full_check)
  {
    TopTools_IndexedDataMapOfShapeListOfShape ef;
    TopExp::MapShapesAndAncestors(out, TopAbs_EDGE, TopAbs_FACE, ef);
    BRep_Builder fix;
    for (int k = 1; k <= ef.Extent(); ++k)
    {
      const TopoDS_Edge e = TopoDS::Edge(ef.FindKey(k));
      if (BRep_Tool::Degenerated(e))
        continue;
      double a = 0, z = 0;
      BRep_Tool::Range(e, a, z);
      double lo = a, hi = z;
      for (const TopoDS_Shape& fc : ef.FindFromIndex(k))
      {
        double c0 = 0, c1 = 0;
        const occ::handle<Geom2d_Curve> c = BRep_Tool::CurveOnSurface(e, TopoDS::Face(fc), c0, c1);
        if (c.IsNull() || c->IsPeriodic())
          continue;
        lo = std::max(lo, c->FirstParameter());
        hi = std::min(hi, c->LastParameter());
      }
      const double slack = 1e-5 * (1 + std::abs(a) + std::abs(z));
      if ((lo > a || hi < z) && lo - a <= slack && z - hi <= slack && lo < hi)
        fix.Range(e, lo, hi);
    }
  }
  // (A big one's on all threads: a 300-face gear fuse's took 0.2 s on one, half the Boolean's time.)
  // (Invalid: first its new edges' and vertices' tolerances raised to what they cover (a sheet's coincident edge's
  // curve on a fillet patch 40 um off it; an input edge's piece 1.1 um off its curves), as OCCT's builder ends,
  // its arguments left as they are (CorrectTolerances, CorrectShapeTolerances); then checked again.)
  std::optional<KernelTimer> check_timer(std::in_place, "boolean.rust.check");
  // (The target checked as the step before's result (a cut one tool at a time): its faces left as they were aren't
  // checked again; the made ones and the tool's are, then the shells.)
  ShapeIMap  flagged;
  bool same = false;
  for (size_t i = 0; i < t_built.f.size() && !same; ++i)
    same = r.face_origin[3 * i] == 0;
  const bool parallel = t_built.f.size() > 32;
  const bool valid    = !full_check || (t_target_checked || same ? made_valid(out, r, t_built.f, parallel, flagged, !t_target_checked) : result_valid(out, parallel, flagged));
  check_timer.reset();
  if (!valid)
  {
    NCollection_IndexedMap<TopoDS_Shape, TopTools_ShapeMapHasher> theirs;
    for (const OcShape* x : srcs)
      for (const TopAbs_ShapeEnum t : {TopAbs_VERTEX, TopAbs_EDGE, TopAbs_FACE})
      {
        const ShapeIMap& m = x->map(t);
        for (int k = 1; k <= m.Extent(); ++k)
          theirs.Add(m(k));
      }
    NCollection_DataMap<TopoDS_Shape, double, TopTools_ShapeMapHasher> was;
    for (TopExp_Explorer x(out, TopAbs_EDGE); x.More(); x.Next())
      was.Bind(x.Current(), BRep_Tool::Tolerance(TopoDS::Edge(x.Current())));
    for (TopExp_Explorer x(out, TopAbs_VERTEX); x.More(); x.Next())
      was.Bind(x.Current(), BRep_Tool::Tolerance(TopoDS::Vertex(x.Current())));
    BOPTools_AlgoTools::CorrectTolerances(out, theirs, 0.05, t_built.f.size() > 32);
    BOPTools_AlgoTools::CorrectShapeTolerances(out, theirs, t_built.f.size() > 32);
    if (!valid_after_raise(out, flagged, was, t_built.f.size() > 32))
      return decline("an invalid result");
  }
  if (solid_has_open_edge(OcShape(out)))
    return decline("a result with an open edge");
  t_full_checked = full_check;
  stop();
  if (noshape_should_break() != 0)
    return decline(nullptr);
  // (Past that: each made face on a cylinder or cone its wires closed on its surface (a curve's piece on the wrong
  // part of its curve on the face left a Ø25 x 25 knurl's cylinder pieces open there: an invalid result, 0.6 % of
  // its volume off).)
  if (!full_check)
    for (size_t i = 0; i < t_built.f.size(); ++i)
    {
      if (r.face_origin[3 * i] == 0)
        continue;
      const TopoDS_Face&               f = TopoDS::Face(t_built.f[i]);
      TopLoc_Location                  loc;
      const occ::handle<Geom_Surface>& sf = BRep_Tool::Surface(f, loc);
      const occ::handle<Geom_CylindricalSurface> cs = occ::down_cast<Geom_CylindricalSurface>(sf);
      const occ::handle<Geom_ConicalSurface>     cn = occ::down_cast<Geom_ConicalSurface>(sf);
      if (cs.IsNull() && cn.IsNull())
        continue;
      // (Angles to lengths at its largest radius.)
      double u0 = 0, u1 = 0, v0 = 0, v1 = 0;
      BRepTools::UVBounds(f, u0, u1, v0, v1);
      const auto   cone_r = [&](double v) { return std::abs(cn->RefRadius() + v * std::sin(cn->SemiAngle())); };
      const double radius = !cs.IsNull() ? cs->Radius() : std::max(cone_r(v0), cone_r(v1));
      for (TopExp_Explorer wx(f, TopAbs_WIRE); wx.More(); wx.Next())
      {
        gp_Pnt2d first, last;
        bool     started = false;
        for (BRepTools_WireExplorer we(TopoDS::Wire(wx.Current()), f); we.More(); we.Next())
        {
          const TopoDS_Edge& e = we.Current();
          double a = 0, z = 0;
          const occ::handle<Geom2d_Curve> pc = BRep_Tool::CurveOnSurface(e, f, a, z);
          if (pc.IsNull())
            return decline("an edge without its curve on a curved face");
          const bool     fwd = e.Orientation() != TopAbs_REVERSED;
          const gp_Pnt2d p0 = pc->Value(fwd ? a : z), p1 = pc->Value(fwd ? z : a);
          const double   reach = 10 * (BRep_Tool::Tolerance(e) + tol);
          if (started && (std::abs(p0.X() - last.X()) * radius > reach || std::abs(p0.Y() - last.Y()) > reach))
            return decline("a face's curves don't close");
          if (!started)
            first = p0;
          started = true;
          last    = p1;
        }
        if (started && (std::abs(first.X() - last.X()) * radius > 10 * tol + 1e-6 || std::abs(first.Y() - last.Y()) > 10 * tol + 1e-6))
          return decline("a face's curves don't close");
      }
    }
  // (A result with free-form faces isn't kept as a body: the next Boolean converts it, curves on faces and all;
  // nor one with ellipses, hyperbolas or parabolas: converted, they are OCCT's curves, frame and parameters.)
  for (size_t i = 0; i < r.body.surfaces.size(); i += 12)
    if (r.body.surfaces[i] >= 3)
      return true;
  for (size_t i = 0; i < r.body.curves.size(); i += 11)
    if (r.body.curves[i] == 3 || r.body.curves[i] == 4 || r.body.curves[i] == 6)
      return true;
  t_built.target_face.assign(r.face_origin.size() / 3, 0);
  for (size_t i = 0; i < t_built.target_face.size(); ++i)
    t_built.target_face[i] = r.face_origin[3 * i] == 0 && r.face_origin[3 * i + 1] == 0;
  t_built.body = std::move(r.body);
  t_built.tol  = max_tol;
  t_built.set  = true;
  return true;
}

namespace
{
// `done`'s body in `out`'s own order (its maps'), or none when they don't match.
std::shared_ptr<const BrepBody> kept_body(const OcShape& out, const Built& done)
{
  const KernelTimer timer("boolean.rust.keep");
  const BrepBody&   b = done.body;
  // The body in `out`'s own order (its maps').
  const ShapeIMap& vm = out.map(TopAbs_VERTEX);
  const ShapeIMap& em = out.map(TopAbs_EDGE);
  const ShapeIMap& fm = out.map(TopAbs_FACE);
  const ShapeIMap& sm = out.map(TopAbs_SOLID);
  const size_t nv = b.vertices.size() / 3, ne = b.edges.size() / 2, nf = b.reversed.size(), ns = b.solid_shells.size() - 1;
  if (static_cast<size_t>(vm.Extent()) != nv || static_cast<size_t>(em.Extent()) != ne || static_cast<size_t>(fm.Extent()) != nf
      || static_cast<size_t>(sm.Extent()) != ns)
    return nullptr;
  auto order = [](const ShapeIMap& m, const std::vector<TopoDS_Shape>& built, std::vector<uint32_t>& at) {
    at.resize(built.size());
    for (size_t i = 0; i < built.size(); ++i)
    {
      const int k = m.FindIndex(built[i]);
      if (k <= 0)
        return false;
      at[i] = static_cast<uint32_t>(k - 1);
    }
    return true;
  };
  std::vector<uint32_t> av, ae, af, as;
  if (!order(vm, done.v, av) || !order(em, done.e, ae) || !order(fm, done.f, af) || !order(sm, done.s, as))
    return nullptr;
  auto c = std::make_shared<BrepBody>();
  std::vector<double> vx(3 * nv), cu(11 * ne), su(12 * nf);
  std::vector<uint32_t> ed(2 * ne);
  for (size_t i = 0; i < nv; ++i)
    for (int k = 0; k < 3; ++k)
      vx[3 * av[i] + k] = b.vertices[3 * i + k];
  for (size_t i = 0; i < ne; ++i)
  {
    ed[2 * ae[i]]     = av[b.edges[2 * i]];
    ed[2 * ae[i] + 1] = av[b.edges[2 * i + 1]];
    for (int k = 0; k < 11; ++k)
      cu[11 * ae[i] + k] = b.curves[11 * i + k];
  }
  std::vector<size_t> face_of(nf);
  for (size_t i = 0; i < nf; ++i)
  {
    face_of[af[i]] = i;
    for (int k = 0; k < 12; ++k)
      su[12 * af[i] + k] = b.surfaces[12 * i + k];
  }
  for (double x : vx)
    c->vertices.push_back(x);
  for (uint32_t x : ed)
    c->edges.push_back(x);
  for (double x : cu)
    c->curves.push_back(x);
  for (double x : su)
    c->surfaces.push_back(x);
  // (The B-spline edges' curves: the curves above index into it as they are.)
  c->nurbs = b.nurbs;
  c->face_loops.push_back(0);
  c->loop_uses.push_back(0);
  for (size_t j = 0; j < nf; ++j)
  {
    const size_t i = face_of[j];
    c->reversed.push_back(b.reversed[i]);
    for (uint32_t l = b.face_loops[i]; l < b.face_loops[i + 1]; ++l)
    {
      for (uint32_t k = b.loop_uses[l]; k < b.loop_uses[l + 1]; ++k)
        c->uses.push_back(2 * ae[b.uses[k] / 2] + b.uses[k] % 2);
      c->loop_uses.push_back(static_cast<uint32_t>(c->uses.size()));
    }
    c->face_loops.push_back(static_cast<uint32_t>(c->loop_uses.size() - 1));
  }
  std::vector<size_t> solid_of(ns);
  for (size_t i = 0; i < ns; ++i)
    solid_of[as[i]] = i;
  c->solid_shells.push_back(0);
  c->shell_faces.push_back(0);
  for (size_t j = 0; j < ns; ++j)
  {
    const size_t i = solid_of[j];
    for (uint32_t h = b.solid_shells[i]; h < b.solid_shells[i + 1]; ++h)
    {
      for (uint32_t k = b.shell_faces[h]; k < b.shell_faces[h + 1]; ++k)
        c->faces_of_shells.push_back(af[b.faces_of_shells[k]]);
      c->shell_faces.push_back(static_cast<uint32_t>(c->faces_of_shells.size()));
    }
    c->solid_shells.push_back(static_cast<uint32_t>(c->shell_faces.size() - 1));
  }
  return c;
}
} // namespace

std::shared_ptr<const UnifyScope> rust_unify_scope(const OcShape& target)
{
  if (!t_built.set)
    return nullptr;
  const KernelTimer timer("boolean.rust.unify_scope");
  auto              sc = std::make_shared<UnifyScope>();
  ShapeIMap         out_v, out_e, changed, changed_edges;
  for (const TopoDS_Shape& v : t_built.v)
    out_v.Add(v);
  for (const TopoDS_Shape& e : t_built.e)
    out_e.Add(e);
  // The faces the target didn't have as they are (pieces, the tools', new): their vertices are seeds, and
  // so are those of the target's edges the result lost.
  for (size_t i = 0; i < t_built.f.size(); ++i)
    if (!t_built.target_face[i])
      changed.Add(t_built.f[i]);
  for (int i = 1; i <= changed.Extent(); ++i)
  {
    for (TopExp_Explorer x(changed(i), TopAbs_VERTEX); x.More(); x.Next())
      sc->seeds.Add(x.Current());
    for (TopExp_Explorer x(changed(i), TopAbs_EDGE); x.More(); x.Next())
      changed_edges.Add(x.Current());
  }
  const ShapeIMap& te = target.map(TopAbs_EDGE);
  for (int k = 1; k <= te.Extent(); ++k)
    if (!out_e.Contains(te(k)))
      for (TopExp_Explorer x(te(k), TopAbs_VERTEX); x.More(); x.Next())
        if (out_v.Contains(x.Current()))
          sc->seeds.Add(x.Current());
  // Where to look: those faces, and every face at a seed or across an edge of one of them.
  BRep_Builder bb;
  bb.MakeCompound(sc->faces);
  for (const TopoDS_Shape& f : t_built.f)
  {
    bool in = changed.Contains(f);
    for (TopExp_Explorer x(f, TopAbs_EDGE); x.More() && !in; x.Next())
      in = changed_edges.Contains(x.Current());
    for (TopExp_Explorer x(f, TopAbs_VERTEX); x.More() && !in; x.Next())
      in = sc->seeds.Contains(x.Current());
    if (in)
      bb.Add(sc->faces, f);
  }
  return sc;
}

void rust_boolean_keep(const OcShape& out)
{
  if (!t_built.set)
    return;
  t_built.set = false;
  // Remapped on first use (cached_body): the model's unify usually makes a new shape of it first.
  auto done = std::make_shared<Built>();
  std::swap(*done, t_built);
  const LockedSection locked_section_918;
  const std::lock_guard<std::mutex> lock(out.myBrepLock);
  out.myBrepTol  = done->tol;
  out.myBrepLazy = [done](const OcShape& o) { return kept_body(o, *done); };
}

} // namespace noshape

namespace noshape {

namespace {
thread_local bool t_quick_ours = false;

// OCCT's intersection of a Shell's slabs, given up once their edges are cut by one another, before the faces are (most of
// the time), where edges run along one another: pieces too small to be edges, no valid range on them. No such union was
// whole (housing-draft's 60 slabs: 46 s, now 11), and none of the 19 Shells looked at that build has both warnings.
struct SlabFiller : BOPAlgo_PaveFiller
{
protected:
  void PerformVF(const Message_ProgressRange& range) override
  {
    if (HasWarning(STANDARD_TYPE(BOPAlgo_AlertBadPositioning)) && HasWarning(STANDARD_TYPE(BOPAlgo_AlertTooSmallEdge)))
      AddError(new BOPAlgo_AlertIntersectionFailed);
    else
      BOPAlgo_PaveFiller::PerformVF(range);
  }
};
}

bool quick_boolean_ours() { return t_quick_ours; }

bool quick_boolean(uint8_t op, const ShapeList& args, const ShapeList& tools, bool parallel, TopoDS_Shape& out,
                   occ::handle<BRepTools_History>& hist, bool slab_union, QuickWhich which)
{
  const auto                t0 = std::chrono::steady_clock::now();
  t_quick_ours = false;
  std::vector<TopoDS_Shape> all;
  for (const TopoDS_Shape& x : args)
    all.push_back(x);
  for (const TopoDS_Shape& x : tools)
    all.push_back(x);
  const char* path = "direct";
  bool        done = false;
  // (Not in the replay's strict mode: that is for op_boolean's.)
  if (which != QuickWhich::Occt && args.Extent() == 1 && rust_boolean_on() && !brep_strict())
  {
    std::vector<const OcShape*>           srcs;
    std::vector<std::unique_ptr<OcShape>> own;
    const KernelTimer                     timer("boolean.rust.direct");
    // (Outside a work bound: its checks on this thread depend on which of its parallel tasks ran here.)
    WorkBudget* const work = t_work;
    t_slab                 = true;
    t_work                 = nullptr;
    try
    {
      done = rust_boolean(op, all, srcs, own, out, hist);
    }
    catch (...)
    {
      t_slab = false;
      t_work = work;
      throw;
    }
    t_slab = false;
    t_work = work;
    t_quick_ours = done;
    if (done)
      path = "direct_rust";
    else if (std::getenv("NOSHAPE_SHELL_DEBUG"))
      std::fprintf(stderr, "quick_boolean: op %d of %d shapes: noshape's declined: %s\n", (int)op, (int)all.size(), rust_last_decline().c_str());
    // (NOSHAPE_BOOL_FALLBACK=0: a failed Boolean, as OCCT's failing; its caller goes on as it does then.)
    if (!done && (brep_no_fallback() || which == QuickWhich::Ours))
      return false;
  }
  if (!done)
  {
    // OCCT at the working scale (ScaledInputs: a fuzz shell's slab common
    // took 30 s in metres, 0.8 s in mm; SHELL-SLOW).
    std::unique_ptr<ScaledInputs> sc;
    ShapeList                     sargs = args, stools = tools;
    if (working_scale() != 1.0 && std::getenv("NOSHAPE_BOOL_NO_SCALE") == nullptr)
    {
      sc = std::make_unique<ScaledInputs>(working_scale());
      sargs.Clear();
      stools.Clear();
      for (const TopoDS_Shape& x : args)
        sargs.Append(sc->scale(x));
      for (const TopoDS_Shape& x : tools)
        stools.Append(sc->scale(x));
    }
    SlabFiller                                    slabs;
    std::unique_ptr<BRepAlgoAPI_BooleanOperation> b;
    if (op == 0 && slab_union && which == QuickWhich::Occt)
    {
      ShapeList both = sargs;
      for (const TopoDS_Shape& x : stools)
        both.Append(x);
      slabs.SetArguments(both);
      slabs.SetRunParallel(parallel);
      slabs.Perform(new_cancel_indicator()->Start());
      if (slabs.HasErrors())
      {
        if (std::getenv("NOSHAPE_SHELL_DEBUG"))
          std::fprintf(stderr, "slabs: OCCT's intersection of %d gave up\n", both.Extent());
        return false;
      }
      b = std::make_unique<BRepAlgoAPI_Fuse>(slabs);
    }
    else if (op == 0)
      b = std::make_unique<BRepAlgoAPI_Fuse>();
    else if (op == 1)
      b = std::make_unique<BRepAlgoAPI_Cut>();
    else
      b = std::make_unique<BRepAlgoAPI_Common>();
    b->SetArguments(sargs);
    b->SetTools(stools);
    b->SetRunParallel(parallel);
    b->Build(new_cancel_indicator()->Start());
    if (b->HasErrors() || !b->IsDone())
      return false;
    out  = b->Shape();
    hist = b->History();
    // (A Shell's walls and its part, whose overlap OCCT lost: a chamfered tube with two oval holes.)
    if (op == 2 && sargs.Extent() == 1 && stools.Extent() == 1 && !TopExp_Explorer(out, TopAbs_SOLID).More()
        && common_found_again(*b, sargs.First(), stools.First(), sc ? working_scale() : 1, parallel, out, hist))
      path = "direct_again";
    if (sc)
    {
      out                                    = sc->unscale(out, hist);
      occ::handle<BRepTools_History> whole = sc->hist;
      whole->Merge(hist);
      hist = whole;
    }
  }
  if (brep_recording())
  {
    const double ms = std::chrono::duration<double, std::milli>(std::chrono::steady_clock::now() - t0).count();
    OcShapeList  a, t;
    a.items.assign(all.begin(), all.begin() + args.Extent());
    t.items.assign(all.begin() + args.Extent(), all.end());
    brep_record_direct(op, a, t, make_result(all, out, hist.get()), parallel, ms, std::string(path) + (slab_union ? "_slab_union" : ""));
  }
  return true;
}

const char* brep_body_cached(const OcShape& s, BrepBody& b, double& max_tol) { return cached_body(s, b, max_tol); }

} // namespace noshape

// OCCT patch 0028's hook (IntTools_FaceFace::Perform, every face / face section OCCT makes, its pave filler's too):
// a round touching a coaxial cylinder, cone, sphere or torus along one circle, that exact circle, where OCCT's marching
// near the tangency took seconds and broke it into pieces (a user's rib rounds, 4.9 s a pair on Windows); a plane
// containing an extrusion's direction, its rulings (below). Any other pair: 0, OCCT's own section as before.
extern "C" int noshape_face_face(const TopoDS_Face& theF1, const TopoDS_Face& theF2, NCollection_Sequence<IntTools_Curve>& theCurves)
{
  // (NOSHAPE_BOOL_OWN_FACE_FACE=0: OCCT's own everywhere, to compare.)
  static const bool off = std::getenv("NOSHAPE_BOOL_OWN_FACE_FACE") != nullptr && std::string(std::getenv("NOSHAPE_BOOL_OWN_FACE_FACE")) == "0";
  if (off)
    return 0;
  try
  {
    std::vector<IntTools_Curve> lines;
    bool                        touched = false;
    bool                        ours    = noshape::coaxial_sections(theF1, theF2, lines, &touched) && touched && !lines.empty();
    // A plane containing an extrusion's direction (a surface of linear extrusion, or a B-spline face straight along a
    // direction: an imported wall): the rulings there, exact lines as Parasolid's, where OCCT's marching bowed them (a
    // user's window cut through a Mac mini's corner wall, 10.0012 mm for 10). (Not a plane across one: from our curves
    // there (a gear's end face on its extruded teeth) OCCT's pave filler built broken results, cf-spur-gear's cuts.)
    if (!ours)
    {
      lines.clear();
      const occ::handle<Geom_Plane>          q1 = occ::down_cast<Geom_Plane>(BRep_Tool::Surface(theF1)), q2 = occ::down_cast<Geom_Plane>(BRep_Tool::Surface(theF2));
      const std::optional<noshape::Extruded> x  = q1.IsNull() == q2.IsNull() ? std::nullopt : q1.IsNull() ? noshape::extruded(theF1) : noshape::extruded(theF2);
      ours = x && std::abs((q1.IsNull() ? q2 : q1)->Pln().Axis().Direction().Dot(x->d)) <= 1e-12 && noshape::own_sections(theF1, theF2, lines);
    }
    if (!ours)
      return 0;
    const noshape::KernelTimer timer("occt.own_face_face");
    // (Bounded, as OCCT's own: its pave filler drops a curve without bounds, so a whole circle is a trimmed one; an
    // unbounded one left a full round's torus whole where live splits it along the bore.)
    for (IntTools_Curve& c : lines)
    {
      if (!c.HasBounds() && !c.Curve().IsNull() && !Precision::IsInfinite(c.Curve()->FirstParameter()) && !Precision::IsInfinite(c.Curve()->LastParameter()))
        c.SetCurves(new Geom_TrimmedCurve(c.Curve(), c.Curve()->FirstParameter(), c.Curve()->LastParameter()), c.FirstCurve2d(), c.SecondCurve2d());
      theCurves.Append(c);
    }
    return 1;
  }
  catch (...)
  {
    return 0;
  }
}
