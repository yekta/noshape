// A Shell's wall from its faces' offset sheets: each kept face's offset surface, run on past the face, and the removed
// planes split space into cells; those whose points lie further than the wall from every kept face are the cavity. No
// sheet lies on a face of the part (slabs' outer sides do, which OCCT's Booleans cut wrongly on free-form faces), and
// corners may appear and vanish, which by_quadrics' one-to-one corners can't.
#include "shell_sheets.hpp"

#include <chrono>
#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <map>

#include <BOPAlgo_MakerVolume.hxx>
#include <BRepAdaptor_Curve.hxx>
#include <BRepAdaptor_Surface.hxx>
#include <BRepAlgoAPI_Cut.hxx>
#include <BRepBndLib.hxx>
#include <BRepBuilderAPI_MakeFace.hxx>
#include <BRepBuilderAPI_MakeVertex.hxx>
#include <BRepCheck_Analyzer.hxx>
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
#include <GeomLProp_SLProps.hxx>
#include <Geom_BSplineSurface.hxx>
#include <Geom_OffsetSurface.hxx>
#include <Geom_Plane.hxx>
#include <ShapeUpgrade_UnifySameDomain.hxx>
#include <Standard_Failure.hxx>
#include <TopExp.hxx>
#include <TopExp_Explorer.hxx>
#include <TopoDS.hxx>
#include <TopoDS_Compound.hxx>
#include <TopoDS_Shell.hxx>
#include <TopoDS_Solid.hxx>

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

// Kept face `f`'s offset sheets, run on past it by `run`: closed ways halved, planes a rectangle.
bool sheets_of(const TopoDS_Face& f, double t, double run, std::vector<Sheet>& out, std::string& why)
{
  const double              d = f.Orientation() == TopAbs_REVERSED ? t : -t;
  occ::handle<Geom_Surface> g = BRep_Tool::Surface(f);
  double                    u0, u1, v0, v1;
  BRepTools::UVBounds(f, u0, u1, v0, v1);
  bool cu = false, cv = false;
  for (TopExp_Explorer x(f, TopAbs_EDGE); x.More(); x.Next())
  {
    const TopoDS_Edge& e = TopoDS::Edge(x.Current());
    if (!BRep_Tool::IsClosed(e, f))
      continue;
    double                          a, b;
    const occ::handle<Geom2d_Curve> c = BRep_Tool::CurveOnSurface(e, f, a, b);
    (std::abs(c->Value(a).X() - c->Value(b).X()) < std::abs(c->Value(a).Y() - c->Value(b).Y()) ? cu : cv) = true;
  }
  if (auto bs = occ::down_cast<Geom_BSplineSurface>(g); !bs.IsNull())
  {
    occ::handle<Geom_BSplineSurface> np = occ::down_cast<Geom_BSplineSurface>(bs->Copy());
    if (np->IsUPeriodic())
      np->SetUNotPeriodic();
    if (np->IsVPeriodic())
      np->SetVNotPeriodic();
    occ::handle<Geom_BSplineSurface> ext = quad::continued(np, run);
    if (ext.IsNull())
      ext = quad::linear_extension(np, run);
    g = ext.IsNull() ? np : ext;
  }
  // (The face's parameters run on by the length, within the surface's own; a closed way whole.)
  double U0, U1, V0, V1;
  g->Bounds(U0, U1, V0, V1);
  gp_Pnt p;
  gp_Vec du, dv;
  g->D1(0.5 * (u0 + u1), 0.5 * (v0 + v1), p, du, dv);
  if (du.Magnitude() < 1e-12 || dv.Magnitude() < 1e-12)
    return why = "a face's middle singular", false;
  if (!cu)
    u0 = std::max(U0, u0 - run / du.Magnitude()), u1 = std::min(U1, u1 + run / du.Magnitude());
  if (!cv)
    v0 = std::max(V0, v0 - run / dv.Magnitude()), v1 = std::min(V1, v1 + run / dv.Magnitude());
  BRepOffset_Status               st;
  const occ::handle<Geom_Surface> o = BRepOffset::Surface(g, d, st);
  if (o.IsNull() || st == BRepOffset_Degenerated)
    return why = "a face's offset degenerate", false;
  const int nu = cu ? 2 : 1, nv = cv ? 2 : 1;
  for (int i = 0; i < nu; ++i)
    for (int j = 0; j < nv; ++j)
    {
      BRepBuilderAPI_MakeFace mf(o, u0 + (u1 - u0) * i / nu, u0 + (u1 - u0) * (i + 1) / nu, v0 + (v1 - v0) * j / nv, v0 + (v1 - v0) * (j + 1) / nv, 1e-9);
      if (!mf.IsDone())
        return why = "an offset sheet failed", false;
      out.push_back({mf.Face(), f});
    }
  return true;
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
      if (!sheets_of(f, t, run, sheets, why))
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
  if (!BRepCheck_Analyzer(result).IsValid())
    return why = "the wall is invalid", false;
  return true;
}
} // namespace noshape
