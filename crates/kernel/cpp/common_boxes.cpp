// What two solids share, computed box by box: OCCT's common of two whole free-form bodies can come back empty, cut open or
// with a volume that isn't its own, where the same bodies cut to a box give the right piece.
#include "internal.hpp"
#include <BRepAlgoAPI_Common.hxx>
#include <BRepBndLib.hxx>
#include <BRepBuilderAPI_Copy.hxx>
#include <BRepCheck_Analyzer.hxx>
#include <BRepMesh_IncrementalMesh.hxx>
#include <BRepPrimAPI_MakeBox.hxx>
#include <BRep_Builder.hxx>
#include <BRep_Tool.hxx>
#include <Bnd_Box.hxx>
#include <GProp_GProps.hxx>
#include <Poly_Triangulation.hxx>
#include <TopExp_Explorer.hxx>
#include <TopoDS.hxx>
#include <TopoDS_Compound.hxx>
#include <algorithm>
#include <array>
#include <cmath>
#include <numeric>
#include <vector>

namespace noshape {
namespace
{
constexpr int    most_boxes = 64;
constexpr int    most_cuts  = 10;
constexpr double closeness  = 0.02; // of the volumes by OCCT and by the mesh

using List = NCollection_List<TopoDS_Shape>;

// The two solids inside one box, and what they share there.
struct Cell
{
  TopoDS_Shape          a, t, common;
  std::array<double, 3> lo{}, hi{};
  int                   cuts   = 0;
  double                volume = 0, doubt = 0;
};

TopoDS_Shape common_of(const TopoDS_Shape& a, const TopoDS_Shape& t)
{
  List args, tools;
  args.Append(a);
  tools.Append(t);
  BRepAlgoAPI_Common c;
  c.SetArguments(args);
  c.SetTools(tools);
  c.SetRunParallel(bop_parallel());
  c.Build(new_cancel_indicator()->Start());
  fail_if_cancelled();
  return c.HasErrors() || !c.IsDone() || c.Shape().IsNull() || !BRepCheck_Analyzer(c.Shape()).IsValid() ? TopoDS_Shape() : c.Shape();
}

bool has_solid(const TopoDS_Shape& s) { return TopExp_Explorer(s, TopAbs_SOLID).More(); }

double mesh_volume(const TopoDS_Shape& s, double deflection)
{
  const TopoDS_Shape c = BRepBuilderAPI_Copy(s, true, false).Shape();
  BRepMesh_IncrementalMesh(c, deflection, false, 0.2);
  double v = 0;
  for (TopExp_Explorer x(c, TopAbs_FACE); x.More(); x.Next())
  {
    TopLoc_Location at;
    const auto      mesh = BRep_Tool::Triangulation(TopoDS::Face(x.Current()), at);
    if (mesh.IsNull())
      return 0;
    for (int i = 1; i <= mesh->NbTriangles(); ++i)
    {
      int    n[3];
      gp_XYZ p[3];
      mesh->Triangle(i).Get(n[0], n[1], n[2]);
      for (int k = 0; k < 3; ++k)
        p[k] = mesh->Node(n[k]).Transformed(at.Transformation()).XYZ();
      v += p[0].Dot(p[1].Crossed(p[2])) / (x.Current().Orientation() == TopAbs_REVERSED ? -6 : 6);
    }
  }
  return v;
}

// The box the two could share; false where there is none.
bool bound(Cell& c)
{
  Bnd_Box box[2];
  double  lo[2][3], hi[2][3];
  for (int k = 0; k < 2; ++k)
  {
    BRepBndLib::AddOptimal(k == 0 ? c.a : c.t, box[k], false, false);
    if (box[k].IsVoid())
      return false;
    box[k].Get(lo[k][0], lo[k][1], lo[k][2], hi[k][0], hi[k][1], hi[k][2]);
  }
  for (size_t d = 0; d < 3; ++d)
  {
    c.lo[d] = std::max(lo[0][d], lo[1][d]);
    c.hi[d] = std::min(hi[0][d], hi[1][d]);
    if (c.hi[d] - c.lo[d] < Precision::Confusion())
      return false;
  }
  return true;
}

// The cell's common, where OCCT's is right by points and lines.
bool solve(Cell& c, double deflection)
{
  c.common = common_of(c.a, c.t);
  if (c.common.IsNull())
    return false;
  if (!has_solid(c.common))
    return lines_agree(c.a, c.t, {});
  c.volume = volume_props(c.common).Mass();
  if (c.volume <= 0 || !common_agrees(c.a, c.t, c.common))
    return false;
  c.doubt = std::abs(mesh_volume(c.common, deflection) - c.volume);
  return true;
}

// The cell cut in two across its longest side, elsewhere or across the next one where a half doesn't come out right.
bool halve(const Cell& c, std::vector<Cell>& out)
{
  if (c.cuts >= most_cuts)
    return false;
  std::array<size_t, 3> side{0, 1, 2};
  std::sort(side.begin(), side.end(), [&](size_t i, size_t j) { return c.hi[i] - c.lo[i] > c.hi[j] - c.lo[j]; });
  const double margin = 1e-3 * std::hypot(c.hi[0] - c.lo[0], c.hi[1] - c.lo[1], c.hi[2] - c.lo[2]);
  for (const size_t d : {side[0], side[1]})
    for (const double at : {0.5037, 0.4371, 0.5713, 0.3639, 0.6397})
    {
      const double cut = c.lo[d] + (c.hi[d] - c.lo[d]) * at;
      Cell         half[2];
      const bool   right = std::all_of(std::begin(half), std::end(half), [&](Cell& h) {
        double lo[3], hi[3];
        for (size_t k = 0; k < 3; ++k)
        {
          lo[k] = c.lo[k] - margin;
          hi[k] = c.hi[k] + margin;
        }
        (&h == &half[0] ? hi : lo)[d] = cut;
        const TopoDS_Shape box = BRepPrimAPI_MakeBox(gp_Pnt(lo[0], lo[1], lo[2]), gp_Pnt(hi[0], hi[1], hi[2])).Shape();
        h.a                    = common_of(c.a, box);
        h.t                    = h.a.IsNull() ? h.a : common_of(c.t, box);
        h.cuts                 = c.cuts + 1;
        return !h.t.IsNull();
      });
      if (!right)
        continue;
      for (Cell& h : half)
      {
        h.a = tight_copy(h.a);
        h.t = tight_copy(h.t);
        if (bound(h))
          out.push_back(h);
      }
      return true;
    }
  return false;
}
} // namespace

std::unique_ptr<OcShape> common_in_boxes(const OcShape& a, const OcShape& t)
{
  require_non_null(a.shape, "shape");
  require_non_null(t.shape, "shape");
  const char* const why = "no common in boxes";
  Cell              whole;
  whole.a = tight_copy(a.shape);
  whole.t = tight_copy(t.shape);
  if (!bound(whole))
    fail_op(why);
  const double      deflection = 1.5e-5 * std::hypot(whole.hi[0] - whole.lo[0], whole.hi[1] - whole.lo[1], whole.hi[2] - whole.lo[2]);
  std::vector<Cell> open, right;
  int               solved = 0;
  if (!halve(whole, open))
    fail_op(why);
  // Halved until each box's common is right, then on where OCCT's volume and the mesh's differ most, till they add up.
  for (;;)
  {
    while (!open.empty())
    {
      Cell c = open.back();
      open.pop_back();
      if (++solved > most_boxes)
        fail_op(why);
      if (solve(c, deflection))
        right.push_back(c);
      else if (!halve(c, open))
        fail_op(why);
    }
    const auto   sum   = [&](double Cell::*of) { return std::accumulate(right.begin(), right.end(), 0.0, [&](double s, const Cell& c) { return s + c.*of; }); };
    const double doubt = sum(&Cell::doubt);
    if (doubt <= closeness * sum(&Cell::volume))
      break;
    const auto worst = std::max_element(right.begin(), right.end(), [](const Cell& x, const Cell& y) { return x.doubt < y.doubt; });
    const Cell c     = *worst;
    right.erase(worst);
    if (!halve(c, open))
      fail_op(why);
  }
  BRep_Builder              bb;
  TopoDS_Compound           all;
  std::vector<TopoDS_Shape> solids;
  bb.MakeCompound(all);
  for (const Cell& c : right)
    for (TopExp_Explorer x(c.common, TopAbs_SOLID); x.More(); x.Next())
    {
      solids.push_back(x.Current());
      bb.Add(all, x.Current());
    }
  // (Once more over the whole, for what a cut lost.)
  if (solids.empty() || !lines_agree(whole.a, whole.t, solids))
    fail_op(why);
  return wrap(all);
}
} // namespace noshape
