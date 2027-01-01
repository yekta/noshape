// Tessellation: one BRepMesh call, then flat buffers filled in a single pass.
#include <condition_variable>
#include <BRepBuilderAPI_Copy.hxx>
#include <mutex>
#include <optional>
#include <unordered_map>
#include <unordered_set>
#include "internal.hpp"
#include "planar_cdt.hpp"

#include <BRepAdaptor_Curve.hxx>
#include <BRepMesh_Context.hxx>
#include <BRepMesh_FaceDiscret.hxx>
#include <BRepMesh_IncrementalMesh.hxx>
#include <BRepMesh_EdgeDiscret.hxx>
#include <BRepMesh_ModelPreProcessor.hxx>
#include <BRepTools.hxx>
#include <TopExp_Explorer.hxx>
#include <BRepMesh_MeshAlgoFactory.hxx>
#include <BRepMesh_DefaultRangeSplitter.hxx>
#include <BRepMesh_DelaunayBaseMeshAlgo.hxx>
#include <BRepMesh_DelaunayNodeInsertionMeshAlgo.hxx>
#include <BRepMesh_ShapeTool.hxx>
#include <IMeshTools_CurveTessellator.hxx>
#include <IMeshData_Curve.hxx>
#include <IMeshData_Edge.hxx>
#include <IMeshData_Face.hxx>
#include <IMeshData_PCurve.hxx>
#include <IMeshData_Wire.hxx>
#include <IMeshTools_MeshAlgo.hxx>
#include <IMeshTools_MeshAlgoFactory.hxx>
#include <IMeshData_Model.hxx>
#include <IMeshTools_ModelAlgo.hxx>
#include <IMeshTools_Parameters.hxx>
#include <Precision.hxx>
#include <Standard_Failure.hxx>

#include <BRep_Tool.hxx>
#include <GCPnts_TangentialDeflection.hxx>
#include <Poly.hxx>
#include <Poly_Polygon3D.hxx>
#include <Poly_PolygonOnTriangulation.hxx>
#include <Poly_Triangle.hxx>
#include <OSD_Parallel.hxx>
#include <Poly_Triangulation.hxx>
#include <TopLoc_Location.hxx>

#include <algorithm>
#include <tuple>
#include <utility>
#include <vector>
#include <BRepAdaptor_Surface.hxx>
#include <Geom_BSplineCurve.hxx>
#include <chrono>
#include <functional>
#include <atomic>
#include <NCollection_DataMap.hxx>
#include <TopoDS_Compound.hxx>
#include <TopoDS.hxx>
#include <gp_Circ.hxx>
#include <BRep_Builder.hxx>
#include <Geom_BSplineSurface.hxx>
#include <GeomLib.hxx>
#include <Bnd_Box2d.hxx>
#include <Geom_Line.hxx>
#include <array>
#include <deque>
#include <cstdlib>

namespace noshape {

namespace {
// The boundary of `f` in its parameter plane: each wire's nodes once round as a ring of indices into `uv` / `xyz`,
// the edges' pcurves told their nodes' indices (1-based, in the face's triangulation to come). False when a wire
// self-intersects or has a degenerated edge, or (unless `seams`) an edge on the face twice.
bool face_rings(const IMeshData::IFaceHandle& f, bool seams, std::vector<cdt::Pt>& uv, std::vector<gp_Pnt>& xyz, std::vector<std::vector<int>>& rings)
{
  auto same = [&](int node, const gp_Pnt2d& q) { return std::abs(uv[(size_t)node].x - q.X()) + std::abs(uv[(size_t)node].y - q.Y()) < 1e-12; };
  for (int w = 0; w < f->WiresNb(); ++w)
  {
    const IMeshData::IWireHandle& W = f->GetWire(w);
    if (W->IsSet(IMeshData_SelfIntersectingWire))
      return false;
    std::vector<int> ring;
    int              first = -1;
    for (int e = 0; e < W->EdgesNb(); ++e)
    {
      const IMeshData::IEdgeHandle E = W->GetEdge(e);
      const TopAbs_Orientation     o = W->GetEdgeOrientation(e);
      // One pcurve on this face (a seam's two, each with its own nodes), run one way.
      const int pcurves = E->GetPCurves(f.get()).Extent();
      if ((o != TopAbs_FORWARD && o != TopAbs_REVERSED) || E->GetDegenerated() || (pcurves != 1 && !(seams && pcurves == 2)))
        return false;
      const IMeshData::IPCurveHandle& P = E->GetPCurve(f.get(), o);
      const IMeshData::ICurveHandle&  C = E->GetCurve();
      const int                       n = P->ParametersNb();
      if (n < 2 || C->ParametersNb() != n)
        return false;
      for (int k = 0; k < n; ++k)
      {
        // The points run along the edge; a reversed edge runs the wire backwards.
        const int      idx = o == TopAbs_REVERSED ? n - 1 - k : k;
        const gp_Pnt2d q   = P->GetPoint(idx);
        int            node;
        if (k == 0 && !ring.empty() && same(ring.back(), q))
          node = ring.back(); // the vertex shared with the edge before
        else if (k == n - 1 && e == W->EdgesNb() - 1 && first >= 0 && same(first, q))
          node = first; // back at the wire's start
        else
        {
          node = (int)uv.size();
          uv.push_back({q.X(), q.Y()});
          xyz.push_back(C->GetPoint(idx));
          ring.push_back(node);
          if (first < 0)
            first = node;
        }
        // Poly_PolygonOnTriangulation of the edge: its nodes in the face's triangulation.
        P->GetIndex(idx) = node + 1;
      }
    }
    rings.push_back(std::move(ring));
  }
  return !rings.empty();
}

// The face's triangulation from nodes and counter-clockwise triangles (indices from 0).
void write_face(const IMeshData::IFaceHandle& f, const std::vector<cdt::Pt>& uv, const std::vector<gp_Pnt>& xyz, const std::vector<int>& tris)
{
  occ::handle<Poly_Triangulation> T = new Poly_Triangulation((int)uv.size(), (int)(tris.size() / 3), true);
  for (size_t i = 0; i < uv.size(); ++i)
  {
    T->SetNode((int)i + 1, xyz[i]);
    T->SetUVNode((int)i + 1, gp_Pnt2d(uv[i].x, uv[i].y));
  }
  for (size_t t = 0; t < tris.size(); t += 3)
    T->SetTriangle((int)(t / 3) + 1, Poly_Triangle(tris[t] + 1, tris[t + 1] + 1, tris[t + 2] + 1));
  BRepMesh_ShapeTool::AddInFace(f->GetFace(), T);
}

// The cells of an export's grid on a sphere or torus over the parameter box [u0, u1] × [v0, v1] (live 2335,
// Parasolid's facetter on knob-jason's fillets: 81 × 688 and 41 × 565 cells on its R 11.5 and R 7.76 tori at
// Coarse): along each direction the fewest equal steps whose chord sags by at most half the chord tolerance `tol`
// on the direction's largest circle (u: the face's widest parallel, v: the tube or the sphere), and turns by at most
// `ang`.
// The axis a sphere, torus or surface of revolution of a circle or ellipse turns about and the radius of the curve it
// sweeps (cf-o-ring-generator's revolved ellipses, which live meshes on a grid as tori); false for any other surface.
bool swept_circle(const BRepAdaptor_Surface& s, gp_Ax1& axis, double& r)
{
  switch (s.GetType())
  {
    case GeomAbs_Torus:
      axis = s.Torus().Axis(), r = s.Torus().MinorRadius();
      return true;
    case GeomAbs_Sphere:
      axis = s.Sphere().Position().Axis(), r = s.Sphere().Radius();
      return true;
    case GeomAbs_SurfaceOfRevolution:
      axis = s.AxeOfRevolution();
      // A revolved ellipse (the generator's o-rings: live's 72 × 72 at 5°) by its tightest curvature radius b² / a.
      switch (s.BasisCurve()->GetType())
      {
        case GeomAbs_Circle:
          r = s.BasisCurve()->Circle().Radius();
          return true;
        case GeomAbs_Ellipse:
        {
          const gp_Elips e = s.BasisCurve()->Ellipse();
          r                = e.MinorRadius() * e.MinorRadius() / e.MajorRadius();
          return true;
        }
        default:
          return false;
      }
    default:
      return false;
  }
}

void export_grid(const BRepAdaptor_Surface& s, double u0, double u1, double v0, double v1, double tol, double ang, int& nu, int& nv)
{
  gp_Ax1 axis;
  double r = 0;
  if (!swept_circle(s, axis, r))
  {
    nu = nv = 1;
    return;
  }
  // The face's widest parallel: its points' greatest distance from the axis.
  const gp_Lin line(axis);
  double       ru = 0;
  for (int k = 0; k <= 512; ++k)
    ru = std::max(ru, line.Distance(s.Value(u0, v0 + (v1 - v0) * k / 512)));
  // The angle a chord of a circle of radius `radius` may span: sagging tol / 2, turning ang.
  auto step = [&](double radius) { return std::min(ang, radius > tol / 2 ? 2 * std::acos(1 - tol / 2 / radius) : 3.14159265358979323846); };
  auto cells = [](double range, double st) { return (int)std::clamp(std::ceil(range / st - 1e-9), 1.0, 65536.0); };
  nu = cells(u1 - u0, step(ru));
  nv = cells(v1 - v0, step(r));
  // More than 1024 steps along either direction: the powers of two above them, both ways (knob-jason's tori at
  // Fine: R 11.5 161 × 1376 → 256 × 2048, R 7.76 81 × 1130 → 128 × 2048; pulley02's groove at Coarse 181 × 1617 →
  // 256 × 2048; knob-jason's R 11.5 at Medium, 114 × 973, stays).
  if (nu > 1024 || nv > 1024)
  {
    auto pow2 = [](int n) { int p = 1; while (p < n) p *= 2; return p; };
    nu = pow2(nu), nv = pow2(nv);
  }
}

// A B-spline face's grid lines along one direction (u when `in_u`) over [a, b], the other direction's [c0, c1]: per
// knot span, steps of equal turn of the surface normal, as many as keep each within `ang` and its chord's sag within
// `tol` / 2 on the 9 iso lines across (live's facets of cf-hose-routing's periodic cubic hoses: 32 spans of 11.25°
// round each tube, 3 equal steps in each at 5°). Spans that hardly turn join the next. Empty when the face is too
// fine for a grid.
std::vector<double> spline_lines(const BRepAdaptor_Surface& S, bool in_u, double a, double b, double c0, double c1, double tol, double ang)
{
  std::vector<double> knots{a};
  if (S.GetType() == GeomAbs_BSplineSurface)
  {
    const int                  nk = in_u ? S.NbUKnots() : S.NbVKnots();
    NCollection_Array1<double> k(1, nk);
    if (in_u)
      S.BSpline()->UKnots(k);
    else
      S.BSpline()->VKnots(k);
    for (int i = 1; i <= nk; ++i)
      if (k(i) > a + 1e-9 * (b - a) && k(i) < b - 1e-9 * (b - a))
        knots.push_back(k(i));
  }
  // An extruded B-spline curve's knots along it (u).
  if (S.GetType() == GeomAbs_SurfaceOfExtrusion && in_u && S.BasisCurve()->GetType() == GeomAbs_BSplineCurve)
  {
    const occ::handle<Geom_BSplineCurve> c = S.BasisCurve()->BSpline();
    for (int i = 1; i <= c->NbKnots(); ++i)
      if (c->Knot(i) > a + 1e-9 * (b - a) && c->Knot(i) < b - 1e-9 * (b - a))
        knots.push_back(c->Knot(i));
  }
  knots.push_back(b);
  if (knots.size() > 4097)
    return {};
  constexpr int kIso = 9, kSamples = 24;
  auto normal = [&](double t, double c, gp_Pnt& p, gp_Dir& n) {
    gp_Vec du, dv;
    S.D1(in_u ? t : c, in_u ? c : t, p, du, dv);
    const gp_Vec x = du.Crossed(dv);
    if (!(x.SquareMagnitude() > 1e-20 * du.SquareMagnitude() * dv.SquareMagnitude()))
      return false;
    n = gp_Dir(x);
    return true;
  };
  // Each sample interval's steps (turn over the angle a step may span on its radius), the most of the iso lines'.
  auto step = [&](double radius) { return std::min(ang, radius > tol / 2 ? 2 * std::acos(1 - tol / 2 / radius) : 3.14159265358979323846); };
  std::vector<double> t, w;
  for (size_t s = 0; s + 1 < knots.size(); ++s)
    for (int i = 0; i < kSamples; ++i)
    {
      const double t0 = knots[s] + (knots[s + 1] - knots[s]) * i / kSamples, t1 = knots[s] + (knots[s + 1] - knots[s]) * (i + 1) / kSamples;
      double most = 0;
      for (int j = 0; j < kIso; ++j)
      {
        const double c = c0 + (c1 - c0) * j / (kIso - 1);
        gp_Pnt p0, p1;
        gp_Dir n0, n1;
        if (!normal(t0, c, p0, n0) || !normal(t1, c, p1, n1))
          continue;
        const double turn = n0.Angle(n1);
        if (turn > 1e-12)
          most = std::max(most, turn / step(p0.Distance(p1) / turn));
      }
      t.push_back(t0);
      w.push_back(most);
    }
  t.push_back(b);
  // Lines at equal steps within each run of spans ending in one that turns.
  std::vector<double> lines{a};
  size_t from = 0;
  for (size_t s = 0; s + 1 < knots.size(); ++s)
  {
    const size_t to = (s + 1) * kSamples;
    double span = 0, run = 0;
    for (size_t i = s * kSamples; i < to; ++i)
      span += w[i];
    if (span < 1.0 / 16 && s + 2 < knots.size())
      continue;
    for (size_t i = from; i < to; ++i)
      run += w[i];
    const int n = std::max(1, (int)std::ceil(run - 1e-9));
    double acc = 0;
    size_t i = from;
    for (int k = 1; k < n; ++k)
    {
      const double target = run * k / n;
      while (i + 1 < to && acc + w[i] < target)
        acc += w[i++];
      lines.push_back(t[i] + (t[i + 1] - t[i]) * (w[i] > 0 ? (target - acc) / w[i] : 0));
    }
    lines.push_back(t[to]);
    from = to;
    if (lines.size() > 65536)
      return {};
  }
  return lines;
}

// An export's sphere, torus, revolved circle, B-spline face or extruded curve as live's facetter makes it: the
// boundary nodes and the nodes of its grid (`export_grid`'s, `spline_lines`') that lie inside the face (a quarter cell
// clear of its boundary along both directions), triangulated in the parameters scaled to lengths (a B-spline's and an
// extrusion's in its grid's indices; planar_cdt); a seam's two sides are a whole ring's ends. The export's BRepMesh deflection and angle are twice Parasolid's (mesh.rs). False (nothing
// written) when the face isn't clean.
bool grid_face(const IMeshData::IFaceHandle& f, const IMeshTools_Parameters& prm)
{
  std::vector<cdt::Pt>          uv;
  std::vector<gp_Pnt>           xyz;
  std::vector<std::vector<int>> rings;
  if (!face_rings(f, true, uv, xyz, rings))
    return false;
  const BRepAdaptor_Surface& S = *f->GetSurface();
  double u0 = uv[0].x, u1 = u0, v0 = uv[0].y, v1 = v0;
  for (const cdt::Pt& q : uv)
  {
    u0 = std::min(u0, q.x), u1 = std::max(u1, q.x);
    v0 = std::min(v0, q.y), v1 = std::max(v1, q.y);
  }
  std::vector<double> us, vs;
  const double        tol = prm.Deflection / 2, ang = prm.Angle / 2;
  const bool extrusion = S.GetType() == GeomAbs_SurfaceOfExtrusion;
  const bool spline    = S.GetType() == GeomAbs_BSplineSurface || S.GetType() == GeomAbs_BezierSurface || extrusion;
  if (spline)
  {
    us = spline_lines(S, true, u0, u1, v0, v1, tol, ang);
    vs = spline_lines(S, false, v0, v1, u0, u1, tol, ang);
  }
  else
  {
    int nu = 1, nv = 1;
    export_grid(S, u0, u1, v0, v1, tol, ang, nu, nv);
    for (int i = 0; i <= nu; ++i)
      us.push_back(u0 + (u1 - u0) * i / nu);
    for (int j = 0; j <= nv; ++j)
      vs.push_back(v0 + (v1 - v0) * j / nv);
  }
  if (us.size() < 2 || vs.size() < 2 || (double)us.size() * (double)vs.size() > 3e7)
    return false;
  const int nu = (int)us.size() - 1, nv = (int)vs.size() - 1;
  // Grid nodes inside: on each row between the boundary's crossings (even-odd), likewise on each column.
  std::vector<std::pair<cdt::Pt, cdt::Pt>> seg;
  for (const auto& r : rings)
    for (size_t k = 0; k < r.size(); ++k)
      seg.emplace_back(uv[(size_t)r[k]], uv[(size_t)r[(k + 1) % r.size()]]);
  const size_t      w = (size_t)nu - 1;
  std::vector<char> in((size_t)(nu - 1) * (size_t)(nv - 1), 0);
  std::vector<double> xs;
  auto spans = [&](bool rows, int line, double at) {
    xs.clear();
    for (const auto& [a, b] : seg)
    {
      const double ay = rows ? a.y : a.x, by = rows ? b.y : b.x, ax = rows ? a.x : a.y, bx = rows ? b.x : b.y;
      if ((ay <= at) != (by <= at))
        xs.push_back(ax + (at - ay) * (bx - ax) / (by - ay));
    }
    std::sort(xs.begin(), xs.end());
    const std::vector<double>& g = rows ? us : vs;
    const int                  n = rows ? nu : nv;
    for (size_t k = 0; k + 1 < xs.size(); k += 2)
      for (int i = std::max(1, (int)(std::lower_bound(g.begin(), g.end(), xs[k]) - g.begin())); i < n && g[(size_t)i] <= xs[k + 1]; ++i)
      {
        const double quarter = std::min(g[(size_t)i] - g[(size_t)i - 1], g[(size_t)i + 1] - g[(size_t)i]) / 4;
        if (g[(size_t)i] >= xs[k] + quarter && g[(size_t)i] <= xs[k + 1] - quarter)
          in[rows ? (size_t)(line - 1) * w + (size_t)(i - 1) : (size_t)(i - 1) * w + (size_t)(line - 1)] |= rows ? 1 : 2;
      }
  };
  for (int j = 1; j < nv; ++j)
    spans(true, j, vs[(size_t)j]);
  for (int i = 1; i < nu; ++i)
    spans(false, i, us[(size_t)i]);
  const size_t ring_nodes = uv.size();
  for (int j = 1; j < nv; ++j)
    for (int i = 1; i < nu; ++i)
      if (in[(size_t)(j - 1) * w + (size_t)(i - 1)] == 3)
      {
        const double u = us[(size_t)i], v = vs[(size_t)j];
        uv.push_back({u, v});
        xyz.push_back(S.Value(u, v));
      }
  // The outer ring first: the largest.
  auto area = [&](const std::vector<int>& r) {
    double a = 0;
    for (size_t k = 0, j = r.size() - 1; k < r.size(); j = k++)
      a += uv[(size_t)r[j]].x * uv[(size_t)r[k]].y - uv[(size_t)r[k]].x * uv[(size_t)r[j]].y;
    return std::abs(a);
  };
  size_t outer = 0;
  for (size_t k = 1; k < rings.size(); ++k)
    if (area(rings[k]) > area(rings[outer]))
      outer = k;
  std::swap(rings[0], rings[outer]);
  gp_Pnt p;
  gp_Vec su, sv;
  S.D1((u0 + u1) / 2, (v0 + v1) / 2, p, su, sv);
  const double lu = su.Magnitude(), lv = sv.Magnitude();
  if (!(lu > 0) || !(lv > 0))
    return false;
  // (A B-spline face's grid in its lines' indices, each cell a unit square: its cells are far from square in lengths
  // (cf-hose-routing's 0.17 × 10 mm), where a boundary node between two rows fans across the tube.)
  auto index = [](const std::vector<double>& g, double x) {
    const size_t i = (size_t)std::clamp<std::ptrdiff_t>(std::upper_bound(g.begin(), g.end(), x) - g.begin() - 1, 0, (std::ptrdiff_t)g.size() - 2);
    return (double)i + (x - g[i]) / (g[i + 1] - g[i]);
  };
  std::vector<cdt::Pt> plane = uv;
  for (cdt::Pt& q : plane)
    q = spline ? cdt::Pt{index(us, q.x), index(vs, q.y)} : cdt::Pt{q.x * lu, q.y * lv};
  std::vector<int> tris;
  if (!cdt::triangulate(plane, rings, tris, ring_nodes))
    return false;
  // An extrusion's grid has no rows inside (its rulings are straight): its triangles span the boundary's nodes, so
  // each is kept only on the surface (a fan round a hole may cut across the curve).
  if (extrusion)
  {
    const double dev = f->GetDeflection();
    auto         off = [&](const cdt::Pt& q, const gp_XYZ& m) { return S.Value(q.x, q.y).Distance(gp_Pnt(m)) > dev; };
    for (size_t t = 0; t < tris.size(); t += 3)
    {
      const size_t   a = (size_t)tris[t], b = (size_t)tris[t + 1], c = (size_t)tris[t + 2];
      const cdt::Pt& pa = uv[a];
      const cdt::Pt& pb = uv[b];
      const cdt::Pt& pc = uv[c];
      auto           mid = [&](const cdt::Pt& p, const cdt::Pt& q) { return cdt::Pt{(p.x + q.x) / 2, (p.y + q.y) / 2}; };
      if (off({(pa.x + pb.x + pc.x) / 3, (pa.y + pb.y + pc.y) / 3}, (xyz[a].XYZ() + xyz[b].XYZ() + xyz[c].XYZ()) / 3) ||
          off(mid(pa, pb), (xyz[a].XYZ() + xyz[b].XYZ()) / 2) || off(mid(pb, pc), (xyz[b].XYZ() + xyz[c].XYZ()) / 2) ||
          off(mid(pc, pa), (xyz[c].XYZ() + xyz[a].XYZ()) / 2))
        return false;
    }
  }
  write_face(f, uv, xyz, tris);
  return true;
}

// The boundary nodes of `f` triangulated in its parameter plane (constrained
// Delaunay, no other nodes) into the face's triangulation; false (nothing
// written) when the face has fewer than `min_nodes` of them or isn't clean
// (self-intersecting or seam wires, a ring the triangulation refuses).
// `curved`: a curved surface, triangulated in its parameters scaled to
// lengths and kept only when every triangle's centre and edge midpoints lie
// within the face's deflection of the surface.
bool cdt_face(const IMeshData::IFaceHandle& f, size_t min_nodes, bool curved)
{
  size_t total = 0;
  for (int w = 0; w < f->WiresNb(); ++w)
  {
    const IMeshData::IWireHandle& W = f->GetWire(w);
    for (int e = 0; e < W->EdgesNb(); ++e)
      total += (size_t)W->GetEdge(e)->GetPCurve(f.get(), W->GetEdgeOrientation(e))->ParametersNb();
  }
  if (total < min_nodes)
    return false;
  std::vector<cdt::Pt>          uv;
  std::vector<gp_Pnt>           xyz;
  std::vector<std::vector<int>> rings;
  uv.reserve(total);
  xyz.reserve(total);
  if (!face_rings(f, false, uv, xyz, rings))
    return false;
  // The outer ring first: the largest.
  auto area = [&](const std::vector<int>& r) {
    double s = 0;
    for (size_t k = 0, j = r.size() - 1; k < r.size(); j = k++)
      s += uv[(size_t)r[j]].x * uv[(size_t)r[k]].y - uv[(size_t)r[k]].x * uv[(size_t)r[j]].y;
    return std::abs(s);
  };
  size_t outer = 0;
  for (size_t k = 1; k < rings.size(); ++k)
    if (area(rings[k]) > area(rings[outer]))
      outer = k;
  std::swap(rings[0], rings[outer]);
  // Curved: triangulated in the parameters scaled to lengths at the
  // domain's centre (a thin band stays thin, not a sliver of the unit
  // square), kept only where the triangles lie on the surface.
  std::vector<cdt::Pt> plane = uv;
  if (curved)
  {
    double u0 = uv[0].x, u1 = u0, v0 = uv[0].y, v1 = v0;
    for (const cdt::Pt& q : uv)
    {
      u0 = std::min(u0, q.x), u1 = std::max(u1, q.x);
      v0 = std::min(v0, q.y), v1 = std::max(v1, q.y);
    }
    gp_Pnt p;
    gp_Vec du, dv;
    f->GetSurface()->D1((u0 + u1) / 2, (v0 + v1) / 2, p, du, dv);
    const double su = du.Magnitude(), sv = dv.Magnitude();
    if (!(su > 0) || !(sv > 0))
      return false;
    for (cdt::Pt& q : plane)
      q = {q.x * su, q.y * sv};
  }
  std::vector<int> tris;
  if (!cdt::triangulate(plane, rings, tris))
    return false;
  if (curved)
  {
    const BRepAdaptor_Surface& S   = *f->GetSurface();
    const double               tol = f->GetDeflection();
    auto off = [&](int a, int b, double wa, double wb) {
      const cdt::Pt& p = uv[(size_t)a];
      const cdt::Pt& q = uv[(size_t)b];
      const gp_XYZ   m = xyz[(size_t)a].XYZ() * wa + xyz[(size_t)b].XYZ() * wb;
      return S.Value(p.x * wa + q.x * wb, p.y * wa + q.y * wb).Distance(gp_Pnt(m)) > tol;
    };
    for (size_t t = 0; t < tris.size(); t += 3)
    {
      const int a = tris[t], b = tris[t + 1], c = tris[t + 2];
      const cdt::Pt& pa = uv[(size_t)a];
      const cdt::Pt& pb = uv[(size_t)b];
      const cdt::Pt& pc = uv[(size_t)c];
      const gp_Pnt   centre((xyz[(size_t)a].XYZ() + xyz[(size_t)b].XYZ() + xyz[(size_t)c].XYZ()) / 3);
      if (S.Value((pa.x + pb.x + pc.x) / 3, (pa.y + pb.y + pc.y) / 3).Distance(centre) > tol || off(a, b, 0.5, 0.5) || off(b, c, 0.5, 0.5) || off(c, a, 0.5, 0.5))
        return false;
    }
  }
  write_face(f, uv, xyz, tris);
  return true;
}

// A planar face (any size: BRepMesh took 35-68 ms on a 144-node disk) through our
// constrained Delaunay triangulation (planar_cdt.hpp) of BRepMesh's own
// boundary nodes: the same triangles as BRepMesh's (Delaunay, no inner
// nodes on a plane) without BRepMesh's per-link bookkeeping (the 400-hole
// plate's faces 1.4 s → 0.1 s). Any face it can't take
// (self-intersecting or seam wires, a ring it refuses) goes to `fallback`
// (BRepMesh's own planar algorithm).
// Planar faces PlanarCdtAlgo gave to BRepMesh's algorithm, counted per meshing (mesh_prepare reports them; tests).
using FallbackCount = std::shared_ptr<std::atomic<size_t>>;

class PlanarCdtAlgo : public IMeshTools_MeshAlgo
{
public:
  PlanarCdtAlgo(const occ::handle<IMeshTools_MeshAlgo>& fallback, FallbackCount fallbacks) : myFallback(fallback), myFallbacks(std::move(fallbacks)) {}

  void Perform(const IMeshData::IFaceHandle& f, const IMeshTools_Parameters& prm, const Message_ProgressRange& range) override
  {
    bool done = false;
    try
    {
      done = triangulate(f);
    }
    catch (const Standard_Failure&)
    {
    }
    if (!done)
    {
      ++*myFallbacks;
      myFallback->Perform(f, prm, range);
    }
  }

private:
  static constexpr size_t MIN_NODES = 3;

  static bool triangulate(const IMeshData::IFaceHandle& f) { return cdt_face(f, MIN_NODES, false); }

  occ::handle<IMeshTools_MeshAlgo> myFallback;
  FallbackCount                    myFallbacks;
};

// A curved face bounded by long rails of edge nodes and nothing to fill
// between them (an imported screw's thread: helical crest, root and flank
// bands, two helix edges of 2300-3000 nodes each and short ends): BRepMesh's
// Delaunay took 0.5-5 s a face in the long thin parameter strip (its circle
// cells crowded by the slivers' circumcircles, then the deflection
// control); the NIST assembly's fine mesh 10-15 s. The boundary nodes
// triangulated as on a plane in the parameters scaled to lengths
// (`cdt_face`, curved), kept when the triangles lie on the surface within
// the face's deflection, else `fallback`.
class BandCdtAlgo : public IMeshTools_MeshAlgo
{
public:
  explicit BandCdtAlgo(const occ::handle<IMeshTools_MeshAlgo>& fallback) : myFallback(fallback) {}

  void Perform(const IMeshData::IFaceHandle& f, const IMeshTools_Parameters& prm, const Message_ProgressRange& range) override
  {
    bool done = false;
    try
    {
      done = cdt_face(f, MIN_NODES, true);
    }
    catch (const Standard_Failure&)
    {
    }
    if (!done)
      myFallback->Perform(f, prm, range);
  }

private:
  // Only faces with many boundary nodes: smaller ones mesh fast as they are,
  // and usually need inner nodes.
  static constexpr size_t MIN_NODES = 1000;

  occ::handle<IMeshTools_MeshAlgo> myFallback;
};

// A cylindrical or conical face bounded by two arcs (or circles) of
// constant height and straight edges along the axis (a hole, a chamfer, a
// band between two planes): the two rings of BRepMesh's own edge nodes
// joined by triangles, no inner nodes. Both surfaces are straight along
// their height, so the triangles lie on the surface between the rings,
// whose sampling (the edges' angular deflection) BRepMesh's Delaunay kept
// as well; without its per-link bookkeeping (the 400-hole plate's 800 such
// faces were ~28 % of its display meshing). A cone ending at its apex (a
// drill point: a degenerated edge there) is a fan from its rim to the apex
// (BRepMesh filled such a 1 mm cone with 275k triangles: a user's gripper
// housing, lead 11-18); a side's inner nodes (a seam the edge mesher split)
// split the triangle beside it. Any other face (curved trimming) goes to
// `fallback`.
// NOSHAPE_MESH_NO_STRIPS=1 turns it off (tests compare both).
class StripAlgo : public IMeshTools_MeshAlgo
{
public:
  /// `grid`: inner rows allowed (a torus, curved along v); cylinders and
  /// cones are straight along v and take the rims alone.
  StripAlgo(const occ::handle<IMeshTools_MeshAlgo>& fallback, bool grid) : myFallback(fallback), myGrid(grid) {}

  void Perform(const IMeshData::IFaceHandle& f, const IMeshTools_Parameters& prm, const Message_ProgressRange& range) override
  {
    bool done = false;
    try
    {
      done = triangulate(f, myGrid);
    }
    catch (const Standard_Failure&)
    {
    }
    if (!done)
      myFallback->Perform(f, prm, range);
  }

private:
  struct Node
  {
    double u;
    gp_Pnt p;
  };

  static bool triangulate(const IMeshData::IFaceHandle& f, bool grid)
  {
    // The pcurves' points: the face's two constant-v rings (rims) and its
    // constant-u sides (seams or straight / arc edges at umin and umax).
    struct Side
    {
      IMeshData::IPCurveHandle P;
      IMeshData::ICurveHandle  C;
      int                      n;
      bool                     apex;
    };
    std::vector<Side> sides;
    const occ::handle<BRepAdaptor_Surface>& S = f->GetSurface();
    double            umin = 0, umax = 0, span = 0;
    bool              any  = false;
    for (int w = 0; w < f->WiresNb(); ++w)
    {
      const IMeshData::IWireHandle& W = f->GetWire(w);
      if (W->IsSet(IMeshData_SelfIntersectingWire))
        return false;
      for (int e = 0; e < W->EdgesNb(); ++e)
      {
        const IMeshData::IEdgeHandle E = W->GetEdge(e);
        // A degenerated edge: a cone's apex (its nodes are the surface's point there).
        if (E->GetDegenerated() && (grid || S.IsNull()))
          return false;
        const IMeshData::IPCurveHandle& P = E->GetPCurve(f.get(), W->GetEdgeOrientation(e));
        const int                       n = P->ParametersNb();
        if (n < 2 || (!E->GetDegenerated() && E->GetCurve()->ParametersNb() != n))
          return false;
        for (int k = 0; k < n; ++k)
        {
          const gp_Pnt2d q = P->GetPoint(k);
          umin             = any ? std::min(umin, q.X()) : q.X();
          umax             = any ? std::max(umax, q.X()) : q.X();
          any              = true;
        }
        sides.push_back({P, E->GetCurve(), n, E->GetDegenerated()});
      }
    }
    if (!any || sides.size() < 2 || sides.size() > 64)
      return false;
    for (const Side& sd : sides)
      for (int k = 1; k < sd.n; ++k)
      {
        const gp_Pnt2d a = sd.P->GetPoint(0), b = sd.P->GetPoint(k);
        span             = std::max(span, std::max(std::abs(a.X() - b.X()), std::abs(a.Y() - b.Y())));
      }
    const double tol = 1e-9 * std::max(1.0, std::max(span, umax - umin));
    // u is an angle on these surfaces: an imported seam can be off by ~1e-6 (a gripper's cone, lead 11-18).
    const double utol = std::max(tol, 1e-6);
    // (height, nodes) of the rims; (u, (v, point)) of the sides.
    std::vector<std::pair<double, std::vector<Node>>>                       rims;
    std::vector<std::pair<double, std::vector<std::pair<double, gp_Pnt>>>> cols;
    for (const Side& sd : sides)
    {
      double v0 = sd.P->GetPoint(0).Y(), v1 = v0, u0 = sd.P->GetPoint(0).X(), u1 = u0;
      for (int k = 1; k < sd.n; ++k)
      {
        v0 = std::min(v0, sd.P->GetPoint(k).Y());
        v1 = std::max(v1, sd.P->GetPoint(k).Y());
        u0 = std::min(u0, sd.P->GetPoint(k).X());
        u1 = std::max(u1, sd.P->GetPoint(k).X());
      }
      if (v1 - v0 <= tol)
      {
        auto it = std::find_if(rims.begin(), rims.end(), [&](const auto& r) { return std::abs(r.first - v0) <= tol; });
        if (it == rims.end())
          it = rims.insert(rims.end(), {v0, {}});
        for (int k = 0; k < sd.n; ++k)
        {
          const gp_Pnt2d q = sd.P->GetPoint(k);
          it->second.push_back({q.X(), sd.apex ? S->Value(q.X(), q.Y()) : sd.C->GetPoint(k)});
        }
      }
      else if (u1 - u0 <= utol && !sd.apex)
      {
        auto it = std::find_if(cols.begin(), cols.end(), [&](const auto& c) { return std::abs(c.first - u0) <= utol; });
        if (it == cols.end())
          it = cols.insert(cols.end(), {u0, {}});
        for (int k = 0; k < sd.n; ++k)
          it->second.push_back({sd.P->GetPoint(k).Y(), sd.C->GetPoint(k)});
      }
      else
        return false;
    }
    if (rims.size() != 2 || cols.size() > 2)
      return false;
    if (rims[0].first > rims[1].first)
      std::swap(rims[0], rims[1]);
    const double vlo = rims[0].first, vhi = rims[1].first;
    // Each rim sorted by u, shared ends once, from umin to umax.
    for (auto& r : rims)
    {
      std::vector<Node>& nodes = r.second;
      std::sort(nodes.begin(), nodes.end(), [](const Node& a, const Node& b) { return a.u < b.u; });
      std::vector<Node> unique;
      for (const Node& nd : nodes)
        if (unique.empty() || nd.u - unique.back().u > utol)
          unique.push_back(nd);
      if (unique.size() < 2 || std::abs(unique.front().u - umin) > utol || std::abs(unique.back().u - umax) > utol)
        return false;
      nodes = std::move(unique);
    }
    // Each side at umin or umax, sorted by v, from vlo to vhi; on a torus both
    // sides with the same heights: the grid's rows.
    std::vector<double> rows;
    for (auto& c : cols)
    {
      if (std::abs(c.first - umin) > utol && std::abs(c.first - umax) > utol)
        return false;
      auto& pts = c.second;
      std::sort(pts.begin(), pts.end(), [](const auto& a, const auto& b) { return a.first < b.first; });
      std::vector<std::pair<double, gp_Pnt>> unique;
      for (const auto& pt : pts)
        if (unique.empty() || pt.first - unique.back().first > tol)
          unique.push_back(pt);
      if (unique.size() < 2 || std::abs(unique.front().first - vlo) > tol || std::abs(unique.back().first - vhi) > tol)
        return false;
      pts = std::move(unique);
      if (!grid)
        continue;
      std::vector<double> heights;
      for (const auto& pt : pts)
        heights.push_back(pt.first);
      if (rows.empty())
        rows = std::move(heights);
      else if (heights.size() != rows.size() || !std::equal(rows.begin(), rows.end(), heights.begin(), [&](double a, double b) { return std::abs(a - b) <= tol; }))
        return false;
    }
    if (rows.empty())
      rows = {vlo, vhi};
    const std::vector<Node>& lo = rims[0].second;
    const std::vector<Node>& hi = rims[1].second;
    // A rim all at one point: the apex.
    const auto collapsed = [](const std::vector<Node>& r) {
      return std::all_of(r.begin(), r.end(), [&](const Node& nd) { return nd.p.Distance(r.front().p) <= Precision::Confusion(); });
    };
    const bool lo_apex = collapsed(lo), hi_apex = collapsed(hi);
    if ((lo_apex || hi_apex) && (grid || (lo_apex ? lo : hi).size() != 2 || (lo_apex && hi_apex)))
      return false;
    occ::handle<Poly_Triangulation> T;
    std::function<int(const gp_Pnt2d&)> node_of;
    std::vector<std::vector<int>> side_ids;
    if (!grid || rows.size() == 2)
    {
      // No inner rows (cylinders, cones): zip the rims (counter-clockwise in
      // uv), advancing on the rim whose next node comes first. A fan to an
      // apex (its two nodes, at umin and umax, one point): each rim segment
      // with the nearer of them, no triangle between the two.
      const int nlo = (int)lo.size(), nhi = (int)hi.size();
      std::vector<std::array<int, 3>> tris;
      int i = 0, j = 0;
      if (lo_apex)
      {
        for (; j < nhi - 1; ++j)
          tris.push_back({2 * j < nhi - 1 ? 1 : 2, nlo + j + 2, nlo + j + 1});
        i = nlo - 1;
      }
      if (hi_apex)
      {
        for (; i < nlo - 1; ++i)
          tris.push_back({i + 1, i + 2, 2 * i < nlo - 1 ? nlo + 1 : nlo + 2});
        j = nhi - 1;
      }
      while (i < nlo - 1 || j < nhi - 1)
      {
        const bool on_lo = j == nhi - 1 || (i < nlo - 1 && lo[(size_t)i + 1].u <= hi[(size_t)j + 1].u);
        if (on_lo)
        {
          tris.push_back({i + 1, i + 2, nlo + j + 1});
          ++i;
        }
        else
        {
          tris.push_back({i + 1, nlo + j + 2, nlo + j + 1});
          ++j;
        }
      }
      // A side's inner points (a seam the edge mesher split): the triangle on
      // the side's segment split into a fan from its third node.
      int nodes = nlo + nhi;
      for (const auto& c : cols)
      {
        const bool       left = std::abs(c.first - umin) <= utol;
        const int        a = left ? 1 : nlo, b = left ? nlo + 1 : nlo + nhi;
        std::vector<int> ids{a};
        for (size_t k = 1; k + 1 < c.second.size(); ++k)
          ids.push_back(++nodes);
        ids.push_back(b);
        if (ids.size() > 2)
        {
          const auto has = [&](const std::array<int, 3>& t, int r) { return (t[r] == a && t[(r + 1) % 3] == b) || (t[r] == b && t[(r + 1) % 3] == a); };
          auto it = std::find_if(tris.begin(), tris.end(), [&](const auto& t) { return has(t, 0) || has(t, 1) || has(t, 2); });
          if (it == tris.end())
            return false;
          const std::array<int, 3> t = *it;
          tris.erase(it);
          int r = 0;
          while (!has(t, r))
            ++r;
          std::vector<int> run = ids;
          if (t[r] == b)
            std::reverse(run.begin(), run.end());
          for (size_t k = 0; k + 1 < run.size(); ++k)
            tris.push_back({run[k], run[k + 1], t[(r + 2) % 3]});
        }
        side_ids.push_back(std::move(ids));
      }
      T = new Poly_Triangulation(nodes, (int)tris.size(), true);
      for (int k = 0; k < nlo; ++k)
      {
        T->SetNode(k + 1, lo[(size_t)k].p);
        T->SetUVNode(k + 1, gp_Pnt2d(lo[(size_t)k].u, vlo));
      }
      for (int k = 0; k < nhi; ++k)
      {
        T->SetNode(nlo + k + 1, hi[(size_t)k].p);
        T->SetUVNode(nlo + k + 1, gp_Pnt2d(hi[(size_t)k].u, vhi));
      }
      for (size_t c = 0; c < cols.size(); ++c)
        for (size_t k = 1; k + 1 < cols[c].second.size(); ++k)
        {
          T->SetNode(side_ids[c][k], cols[c].second[k].second);
          T->SetUVNode(side_ids[c][k], gp_Pnt2d(cols[c].first, cols[c].second[k].first));
        }
      for (size_t k = 0; k < tris.size(); ++k)
        T->SetTriangle((int)k + 1, Poly_Triangle(tris[k][0], tris[k][1], tris[k][2]));
      node_of = [&lo, &hi, &cols, &side_ids, vlo, vhi, nlo, tol, utol](const gp_Pnt2d& q) -> int {
        if (std::abs(q.Y() - vlo) <= tol || std::abs(q.Y() - vhi) <= tol)
        {
          const bool               low = std::abs(q.Y() - vlo) <= tol;
          const std::vector<Node>& r   = low ? lo : hi;
          auto it = std::lower_bound(r.begin(), r.end(), q.X() - utol, [](const Node& a, double u) { return a.u < u; });
          if (it == r.end() || std::abs(it->u - q.X()) > utol)
            return -1;
          return (int)(it - r.begin()) + (low ? 1 : nlo + 1);
        }
        for (size_t c = 0; c < cols.size(); ++c)
        {
          if (std::abs(q.X() - cols[c].first) > utol)
            continue;
          const auto& pts = cols[c].second;
          auto it = std::lower_bound(pts.begin(), pts.end(), q.Y() - tol, [](const auto& a, double v) { return a.first < v; });
          if (it != pts.end() && std::abs(it->first - q.Y()) <= tol)
            return side_ids[c][(size_t)(it - pts.begin())];
        }
        return -1;
      };
    }
    else
    {
      // Inner rows (a torus band): a grid, the rims' u by the sides' v,
      // inner nodes on the surface, two triangles per cell.
      if (!grid || lo.size() != hi.size() || cols.size() != 2)
        return false;
      for (size_t i = 0; i < lo.size(); ++i)
        if (std::abs(lo[i].u - hi[i].u) > utol)
          return false;
      if (S.IsNull())
        return false;
      const auto& left  = std::abs(cols[0].first - umin) <= utol ? cols[0].second : cols[1].second;
      const auto& right = std::abs(cols[0].first - umin) <= utol ? cols[1].second : cols[0].second;
      const int   n = (int)lo.size(), k = (int)rows.size();
      T             = new Poly_Triangulation(n * k, 2 * (n - 1) * (k - 1), true);
      for (int j = 0; j < k; ++j)
        for (int i = 0; i < n; ++i)
        {
          const double u = lo[(size_t)i].u, v = rows[(size_t)j];
          gp_Pnt       p;
          if (j == 0)
            p = lo[(size_t)i].p;
          else if (j == k - 1)
            p = hi[(size_t)i].p;
          else if (i == 0)
            p = left[(size_t)j].second;
          else if (i == n - 1)
            p = right[(size_t)j].second;
          else
            p = S->Value(u, v);
          T->SetNode(j * n + i + 1, p);
          T->SetUVNode(j * n + i + 1, gp_Pnt2d(u, v));
        }
      int t = 0;
      for (int j = 0; j + 1 < k; ++j)
        for (int i = 0; i + 1 < n; ++i)
        {
          const int a = j * n + i + 1, b = a + 1, c = a + n + 1, d = a + n;
          T->SetTriangle(++t, Poly_Triangle(a, b, c));
          T->SetTriangle(++t, Poly_Triangle(a, c, d));
        }
      node_of = [&lo, &rows, n, tol, utol](const gp_Pnt2d& q) -> int {
        auto r = std::lower_bound(rows.begin(), rows.end(), q.Y() - tol);
        auto c = std::lower_bound(lo.begin(), lo.end(), q.X() - utol, [](const Node& a, double u) { return a.u < u; });
        if (r == rows.end() || std::abs(*r - q.Y()) > tol || c == lo.end() || std::abs(c->u - q.X()) > utol)
          return -1;
        return (int)(r - rows.begin()) * n + (int)(c - lo.begin()) + 1;
      };
    }
    // Every pcurve point's node in this triangulation (the edges' polygons).
    std::vector<std::pair<IMeshData::IPCurveHandle, std::vector<int>>> indices;
    for (const Side& sd : sides)
    {
      std::vector<int> idx((size_t)sd.n);
      for (int k = 0; k < sd.n; ++k)
        if ((idx[(size_t)k] = node_of(sd.P->GetPoint(k))) < 0)
          return false;
      indices.push_back({sd.P, std::move(idx)});
    }
    for (auto& [P, idx] : indices)
      for (int k = 0; k < (int)idx.size(); ++k)
        P->GetIndex(k) = idx[(size_t)k];
    BRepMesh_ShapeTool::AddInFace(f->GetFace(), T);
    return true;
  }

  occ::handle<IMeshTools_MeshAlgo> myFallback;
  bool                             myGrid;
};

// Planar faces through PlanarCdtAlgo (BRepMesh's own algorithm below its
// threshold and as its fallback; not Delabella, which crashed on macOS arm64),
// cylinders, cones and tori through StripAlgo, every curved face StripAlgo
// doesn't take through BandCdtAlgo, then BRepMesh's own.
class PlanarCdtAlgoFactory : public IMeshTools_MeshAlgoFactory
{
public:
  explicit PlanarCdtAlgoFactory(FallbackCount fallbacks) : myFallbacks(std::move(fallbacks)) {}

  occ::handle<IMeshTools_MeshAlgo> GetAlgo(const GeomAbs_SurfaceType type, const IMeshTools_Parameters& prm) const override
  {
    if (type == GeomAbs_Plane)
      return new PlanarCdtAlgo(myDefault->GetAlgo(type, prm), myFallbacks);
    const bool bands = std::getenv("NOSHAPE_MESH_NO_BANDS") == nullptr;
    occ::handle<IMeshTools_MeshAlgo> own = myDefault->GetAlgo(type, prm);
    if (bands)
      own = new BandCdtAlgo(own);
    if ((type == GeomAbs_Cylinder || type == GeomAbs_Cone || type == GeomAbs_Torus) && std::getenv("NOSHAPE_MESH_NO_STRIPS") == nullptr)
      return new StripAlgo(own, type == GeomAbs_Torus);
    return own;
  }

private:
  occ::handle<IMeshTools_MeshAlgoFactory> myDefault = new BRepMesh_MeshAlgoFactory();
  FallbackCount                           myFallbacks;
};

// An export's sphere or torus GridAlgo can't take: `export_grid`'s nodes, through BRepMesh's Delaunay.
class ExportGridSplitter : public BRepMesh_DefaultRangeSplitter
{
public:
  Handle(IMeshData::ListOfPnt2d) GenerateSurfaceNodes(const IMeshTools_Parameters& prm) const override
  {
    const auto [u0, u1] = GetRangeU();
    const auto [v0, v1] = GetRangeV();
    int nu = 1, nv = 1;
    export_grid(*GetSurface(), u0, u1, v0, v1, prm.Deflection / 2, prm.Angle / 2, nu, nv);
    const occ::handle<NCollection_IncAllocator> alloc = new NCollection_IncAllocator(IMeshData::MEMORY_BLOCK_SIZE_HUGE);
    Handle(IMeshData::ListOfPnt2d) nodes = new IMeshData::ListOfPnt2d(alloc);
    for (int j = 1; j < nv; ++j)
      for (int i = 1; i < nu; ++i)
        nodes->Append(gp_Pnt2d(u0 + (u1 - u0) * i / nu, v0 + (v1 - v0) * j / nv));
    return nodes;
  }
};

// An export's sphere, torus or revolved circle: `grid_face`, else `fallback`; a B-spline face or an extruded curve
// `grid_face`, else `plain`; any other revolution `plain`.
class GridAlgo : public IMeshTools_MeshAlgo
{
public:
  GridAlgo(const occ::handle<IMeshTools_MeshAlgo>& fallback, const occ::handle<IMeshTools_MeshAlgo>& plain) : myFallback(fallback), myPlain(plain) {}

  void Perform(const IMeshData::IFaceHandle& f, const IMeshTools_Parameters& prm, const Message_ProgressRange& range) override
  {
    // A surface of revolution of anything but a circle: as the display meshes it; a B-spline face as that too when
    // its grid fails.
    gp_Ax1                    axis;
    double                    r      = 0;
    const GeomAbs_SurfaceType type   = f->GetSurface()->GetType();
    const bool                spline = type == GeomAbs_BSplineSurface || type == GeomAbs_BezierSurface || type == GeomAbs_SurfaceOfExtrusion;
    if (!spline && !swept_circle(*f->GetSurface(), axis, r))
    {
      myPlain->Perform(f, prm, range);
      return;
    }
    bool done = false;
    try
    {
      done = grid_face(f, prm);
    }
    catch (const Standard_Failure&)
    {
    }
    if (done)
      return;
    if (spline)
    {
      myPlain->Perform(f, prm, range);
      return;
    }
    if (std::getenv("NOSHAPE_MESH_DEBUG"))
      std::fprintf(stderr, "mesh: an export grid face went to BRepMesh\n");
    myFallback->Perform(f, prm, range);
  }

private:
  occ::handle<IMeshTools_MeshAlgo> myFallback, myPlain;
};

// The circle of a planar face bounded by one wire of circular arcs about one centre (a disk: a pin's cap), else false.
bool disk_circle(const TopoDS_Face& F, gp_Circ& circ)
{
  if (BRepAdaptor_Surface(F, false).GetType() != GeomAbs_Plane)
    return false;
  int wires = 0;
  for (TopExp_Explorer w(F, TopAbs_WIRE); w.More(); w.Next())
    ++wires;
  if (wires != 1)
    return false;
  bool first = true;
  for (TopExp_Explorer e(F, TopAbs_EDGE); e.More(); e.Next())
  {
    BRepAdaptor_Curve C(TopoDS::Edge(e.Current()));
    if (C.GetType() != GeomAbs_Circle)
      return false;
    const gp_Circ c   = C.Circle();
    const double  tol = 1e-9 * std::max(1.0, c.Radius());
    if (first)
      circ = c;
    else if (c.Location().Distance(circ.Location()) > tol || std::abs(c.Radius() - circ.Radius()) > tol)
      return false;
    first = false;
  }
  return !first;
}

// An export's planar disk (`disk_circle`) as live's facetter caps a pin: a fan about its centre (batch 44
// doc-pin-block: the R5 pin's file 4n triangles and 2n + 2 vertices); any other face as `fallback`.
class FanCapAlgo : public IMeshTools_MeshAlgo
{
public:
  explicit FanCapAlgo(const occ::handle<IMeshTools_MeshAlgo>& fallback) : myFallback(fallback) {}

  void Perform(const IMeshData::IFaceHandle& f, const IMeshTools_Parameters& prm, const Message_ProgressRange& range) override
  {
    bool done = false;
    try
    {
      done = fan(f);
    }
    catch (const Standard_Failure&)
    {
    }
    if (!done)
      myFallback->Perform(f, prm, range);
  }

private:
  static bool fan(const IMeshData::IFaceHandle& f)
  {
    gp_Circ c;
    if (!disk_circle(f->GetFace(), c))
      return false;
    std::vector<cdt::Pt>          uv;
    std::vector<gp_Pnt>           xyz;
    std::vector<std::vector<int>> rings;
    if (!face_rings(f, false, uv, xyz, rings) || rings.size() != 1 || rings[0].size() < 3)
      return false;
    const std::vector<int>& r = rings[0];
    // The centre as the rim's mean (its points equally spaced), in the rim's own frames.
    cdt::Pt mid{0.0, 0.0};
    gp_XYZ  at(0.0, 0.0, 0.0);
    double  area = 0.0;
    for (size_t i = 0; i < r.size(); ++i)
    {
      const cdt::Pt& a = uv[(size_t)r[i]];
      const cdt::Pt& b = uv[(size_t)r[(i + 1) % r.size()]];
      mid.x += a.x / (double)r.size();
      mid.y += a.y / (double)r.size();
      at += xyz[(size_t)r[i]].XYZ() / (double)r.size();
      area += a.x * b.y - b.x * a.y;
    }
    const int centre = (int)uv.size();
    uv.push_back(mid);
    xyz.push_back(gp_Pnt(at));
    std::vector<int> tris;
    for (size_t i = 0; i < r.size(); ++i)
    {
      const int a = r[i];
      const int b = r[(i + 1) % r.size()];
      tris.insert(tris.end(), {centre, area > 0.0 ? a : b, area > 0.0 ? b : a});
    }
    write_face(f, uv, xyz, tris);
    return true;
  }

  occ::handle<IMeshTools_MeshAlgo> myFallback;
};

// An export's BRepMesh pre-processing, then each full circle bounding a planar disk (`disk_circle`) in an even number
// of equal segments, its count rounded up as live's facetter splits a pin's rim (batch 44 doc-pin-block: 30 at
// Coarse, where a hole's rim keeps 29, live 2994).
class EvenDiskRims : public IMeshTools_ModelAlgo
{
protected:
  bool performInternal(const occ::handle<IMeshData_Model>& model, const IMeshTools_Parameters& prm, const Message_ProgressRange& range) override
  {
    if (!myBase->Perform(model, prm, range))
      return false;
    for (int e = 0; e < model->EdgesNb(); ++e)
    {
      try
      {
        even(model->GetEdge(e));
      }
      catch (const Standard_Failure&)
      {
      }
    }
    return true;
  }

private:
  static void even(const IMeshData::IEdgeHandle& E)
  {
    const IMeshData::ICurveHandle& C = E->GetCurve();
    const int                      n = C->ParametersNb() - 1;
    if (n < 3 || n % 2 == 0 || E->IsFree() || E->GetDegenerated())
      return;
    BRepAdaptor_Curve A(E->GetEdge());
    const double      t0 = A.FirstParameter();
    const double      t1 = A.LastParameter();
    if (A.GetType() != GeomAbs_Circle || std::abs(t1 - t0 - 2.0 * std::acos(-1.0)) > 1e-9)
      return;
    bool disk = false;
    for (int i = 0; i < E->PCurvesNb() && !disk; ++i)
    {
      gp_Circ c;
      const IMeshData::IFaceHandle F(E->GetPCurve(i)->GetFace());
      disk = disk_circle(F->GetFace(), c);
    }
    if (!disk)
      return;
    C->Clear(false);
    for (int i = 0; i < E->PCurvesNb(); ++i)
      E->GetPCurve(i)->Clear(false);
    for (int k = 0; k <= n + 1; ++k)
    {
      const double t = t0 + (t1 - t0) * k / (n + 1);
      C->AddPoint(A.Value(t), t);
    }
    BRepMesh_EdgeDiscret::Tessellate2d(E, true);
  }

  occ::handle<IMeshTools_ModelAlgo> myBase{new BRepMesh_ModelPreProcessor()};
};

// The export path (`exact`): spheres, tori, revolved circles, B-spline faces and extruded curves on their grids (an
// extruded curve's node insertion zig-zagged its normals across the face: a user's printed STEP tab, lead 11-10);
// every other face as the display meshes it.
class ExportAlgoFactory : public IMeshTools_MeshAlgoFactory
{
public:
  explicit ExportAlgoFactory(FallbackCount fallbacks) : myOwn(new PlanarCdtAlgoFactory(std::move(fallbacks))) {}

  occ::handle<IMeshTools_MeshAlgo> GetAlgo(const GeomAbs_SurfaceType type, const IMeshTools_Parameters& prm) const override
  {
    if (type == GeomAbs_Torus || type == GeomAbs_Sphere || type == GeomAbs_SurfaceOfRevolution || type == GeomAbs_BSplineSurface ||
        type == GeomAbs_BezierSurface || type == GeomAbs_SurfaceOfExtrusion)
      return new GridAlgo(new BRepMesh_DelaunayNodeInsertionMeshAlgo<ExportGridSplitter, BRepMesh_DelaunayBaseMeshAlgo>(), myOwn->GetAlgo(type, prm));
    if (type == GeomAbs_Plane)
      return new FanCapAlgo(myOwn->GetAlgo(type, prm));
    return myOwn->GetAlgo(type, prm);
  }

private:
  occ::handle<IMeshTools_MeshAlgoFactory> myOwn;
};

// BRepMesh's model post-processing without its deflection estimate
// (BRepLib::UpdateDeflection per face, ~5 % of the 400-hole plate's display
// meshing): the edges' polygons on the new triangulations (or 3D polygons of
// free edges), as BRepMesh_ModelPostProcessor commits them. The display only
// reads the triangles and these polygons, and mesh_fill drops both right
// after. NOSHAPE_MESH_BREPMESH_POST=1 uses BRepMesh's own (tests compare).
class DisplayPostProcessor : public IMeshTools_ModelAlgo
{
protected:
  bool performInternal(const occ::handle<IMeshData_Model>& model, const IMeshTools_Parameters&, const Message_ProgressRange&) override
  {
    if (model.IsNull())
      return false;
    for (int e = 0; e < model->EdgesNb(); ++e)
      commit(model->GetEdge(e));
    return true;
  }

private:
  static occ::handle<Poly_PolygonOnTriangulation> polygon(const IMeshData::IPCurveHandle& P, double deflection)
  {
    NCollection_Array1<int>    nodes(1, P->ParametersNb());
    NCollection_Array1<double> params(1, P->ParametersNb());
    for (int i = 1; i <= P->ParametersNb(); ++i)
    {
      nodes(i)  = P->GetIndex(i - 1);
      params(i) = P->GetParameter(i - 1);
    }
    occ::handle<Poly_PolygonOnTriangulation> poly = new Poly_PolygonOnTriangulation(nodes, params);
    poly->Deflection(deflection);
    return poly;
  }

  static void commit(const IMeshData::IEdgeHandle& E)
  {
    const IMeshData::ICurveHandle& C = E->GetCurve();
    if (C->ParametersNb() == 0)
      return;
    if (E->IsFree())
    {
      if (E->IsSet(IMeshData_Reused))
        return;
      NCollection_Array1<gp_Pnt> points(1, C->ParametersNb());
      NCollection_Array1<double> params(1, C->ParametersNb());
      for (int i = 1; i <= C->ParametersNb(); ++i)
      {
        points(i) = C->GetPoint(i - 1);
        params(i) = C->GetParameter(i - 1);
      }
      occ::handle<Poly_Polygon3D> poly = new Poly_Polygon3D(points, params);
      poly->Deflection(E->GetDeflection());
      BRepMesh_ShapeTool::UpdateEdge(E->GetEdge(), poly);
      return;
    }
    // The edge's pcurves per face (two on a seam), in their order.
    std::vector<std::pair<IMeshData::IFacePtr, std::vector<IMeshData::IPCurveHandle>>> faces;
    for (int i = 0; i < E->PCurvesNb(); ++i)
    {
      const IMeshData::IPCurveHandle& P    = E->GetPCurve(i);
      const IMeshData::IFacePtr&      fptr = P->GetFace();
      const IMeshData::IFaceHandle    F    = fptr;
      if (F->IsSet(IMeshData_Failure) || F->IsSet(IMeshData_Reused))
        continue;
      auto it = std::find_if(faces.begin(), faces.end(), [&](const auto& g) { return g.first == fptr; });
      if (it == faces.end())
        faces.push_back({fptr, {P}});
      else
        it->second.push_back(P);
    }
    for (const auto& [fptr, pcurves] : faces)
    {
      TopLoc_Location                        loc;
      const occ::handle<Poly_Triangulation>& tri = BRep_Tool::Triangulation(fptr->GetFace(), loc);
      if (tri.IsNull())
        continue;
      if (pcurves.size() == 2)
        BRepMesh_ShapeTool::UpdateEdge(E->GetEdge(), polygon(pcurves.front(), E->GetDeflection()), polygon(pcurves.back(), E->GetDeflection()), tri, loc);
      else
        BRepMesh_ShapeTool::UpdateEdge(E->GetEdge(), polygon(pcurves.front(), E->GetDeflection()), tri, loc);
    }
  }
};

using GivenNodes = NCollection_DataMap<TopoDS_Shape, EdgeNodes, TopTools_ShapeMapHasher>;

class GivenTessellator : public IMeshTools_CurveTessellator
{
public:
  explicit GivenTessellator(const EdgeNodes& nodes) : myNodes(nodes) {}

  int PointsNb() const override { return (int)myNodes.points.size(); }

  bool Value(const int i, gp_Pnt& p, double& t) const override
  {
    p = myNodes.points[(size_t)i - 1];
    t = myNodes.params[(size_t)i - 1];
    return true;
  }

private:
  const EdgeNodes& myNodes;
};

void split_again(const IMeshData::IEdgeHandle& E, const occ::handle<IMeshTools_CurveTessellator>& split)
{
  E->GetCurve()->Clear(false);
  for (int i = 0; i < E->PCurvesNb(); ++i)
    E->GetPCurve(i)->Clear(false);
  BRepMesh_EdgeDiscret::Tessellate3d(E, split, true);
  BRepMesh_EdgeDiscret::Tessellate2d(E, true);
}

// An export's edges: those noshape's mesher split for the face beside keep its nodes, every other as BRepMesh does.
class GivenEdges : public IMeshTools_ModelAlgo
{
public:
  explicit GivenEdges(const GivenNodes& given) : myGiven(given) {}

protected:
  bool performInternal(const occ::handle<IMeshData_Model>& model, const IMeshTools_Parameters& prm, const Message_ProgressRange& range) override
  {
    if (!myBase->Perform(model, prm, range))
      return false;
    OSD_Parallel::For(0, model->EdgesNb(), [&](int e) {
      try
      {
        again(model->GetEdge(e));
      }
      catch (const Standard_Failure&)
      {
        model->GetEdge(e)->SetStatus(IMeshData_Failure);
      }
    }, !prm.InParallel);
    return true;
  }

private:
  void again(const IMeshData::IEdgeHandle& E) const
  {
    if (E->IsFree() || E->GetDegenerated())
      return;
    if (const EdgeNodes* n = myGiven.Seek(E->GetEdge()))
      split_again(E, new GivenTessellator(*n));
  }

  occ::handle<IMeshTools_ModelAlgo> myBase{new BRepMesh_EdgeDiscret()};
  const GivenNodes&                 myGiven;
};

bool straight(const TopoDS_Edge& e)
{
  TopLoc_Location l;
  double          a, b;
  const occ::handle<Geom_Curve> c = BRep_Tool::Curve(e, l, a, b);
  return !c.IsNull() && c->IsKind(STANDARD_TYPE(Geom_Line));
}

// The edges of `given` that BRepMesh split otherwise after all, or whose face it left out (their indices).
std::vector<int> edges_apart(const std::vector<std::tuple<int, TopoDS_Edge, TopoDS_Face>>& on, const GivenNodes& given)
{
  std::vector<int> apart;
  for (const auto& [k, e, f] : on)
  {
    const EdgeNodes*                       n = given.Seek(e);
    TopLoc_Location                        l;
    const occ::handle<Poly_Triangulation>& t = BRep_Tool::Triangulation(f, l);
    const occ::handle<Poly_PolygonOnTriangulation> p = t.IsNull() ? occ::handle<Poly_PolygonOnTriangulation>() : BRep_Tool::PolygonOnTriangulation(e, t, l);
    bool same = n != nullptr && !p.IsNull() && p->NbNodes() == (int)n->points.size();
    for (int i = 1; same && i <= p->NbNodes(); ++i)
      same = t->Node(p->Node(i)).Transformed(l.Transformation()).Distance(n->points[(size_t)i - 1]) < Precision::Confusion();
    if (!same)
      apart.push_back(k);
  }
  return apart;
}

// How many faces BRepMesh left without a triangle.
size_t faces_left_out(const TopoDS_Shape& meshed)
{
  size_t n = 0;
  for (TopExp_Explorer x(meshed, TopAbs_FACE); x.More(); x.Next())
  {
    TopLoc_Location l;
    n += BRep_Tool::Triangulation(TopoDS::Face(x.Current()), l).IsNull() ? 1 : 0;
  }
  return n;
}

bool contains(const TopoDS_Shape& of, const TopoDS_Shape& s)
{
  for (TopoDS_Iterator i(of); i.More(); i.Next())
    if (i.Value().IsSame(s))
      return true;
  return false;
}

struct FaceTri
{
  occ::handle<Poly_Triangulation> tri;
  RustFace                        rust; // noshape's mesher's (no tri then)
  gp_Trsf                         trsf;
  bool                            identity = true;
  bool                            reversed = false;
};

// Display meshes made before, by face and edge (TShape and location) and the
// deflections: the faces a regeneration left alone take theirs from here, and
// BRepMesh meshes only the others. It re-meshed every face of a part after
// each feature (~340 ms on the 400-fin plate, as long again when every face
// already had a mesh); the shapes' own triangulations are dropped after each
// mesh (BRepTools::Clean below), so the meshes are kept here. A set serves
// absolute deflections within 1 % of its own (the display's scale with the
// part's diagonal, which a small feature barely changes); the latest three
// sets, each up to 20 M nodes. Under mesh_mutex. NOSHAPE_MESH_CACHE=0: off.
// Edge polylines by edge, in 16 maps by the edge's hash: a big part's thousands of new ones go in a map each in
// parallel (one map took 1.3 ms of the 400-fin plate's ~14 on the perf server, in turn).
struct EdgeCache
{
  using Poly = std::shared_ptr<const std::vector<std::array<float, 3>>>;
  static constexpr size_t                                                  N = 16;
  std::array<NCollection_DataMap<TopoDS_Shape, Poly, TopTools_ShapeMapHasher>, N> maps;
  static size_t shard(const TopoDS_Shape& e)
  {
    // The hash's high bits, mixed (a TShape address's low bits are its alignment).
    return (size_t)((std::hash<TopoDS_Shape>{}(e) * 0x9E3779B97F4A7C15ull) >> 60);
  }
  bool        IsBound(const TopoDS_Shape& e) const { return maps[shard(e)].IsBound(e); }
  const Poly* Seek(const TopoDS_Shape& e) const { return maps[shard(e)].Seek(e); }
  // `edges(i)`'s polyline `polys[i - 1]` for each i in `which`, in parallel when many.
  template <class Edges>
  void bind(const Edges& edges, const std::vector<Poly>& polys, const std::vector<int>& which)
  {
    std::array<std::vector<int>, N> by;
    for (const int i : which)
      by[shard(edges(i))].push_back(i);
    OSD_Parallel::For(
      0, (int)N,
      [&](int k) {
        auto& m = maps[(size_t)k];
        m.ReSize(m.Extent() + (int)by[(size_t)k].size());
        for (const int i : by[(size_t)k])
          m.Bind(edges(i), polys[(size_t)i - 1]);
      },
      which.size() < 1024);
  }
};

struct MeshSet
{
  double lin = 0, ang = 0;
  bool   closed = false; // an export's
  NCollection_DataMap<TopoDS_Shape, occ::handle<Poly_Triangulation>, TopTools_ShapeMapHasher> faces;
  NCollection_DataMap<TopoDS_Shape, RustFace, TopTools_ShapeMapHasher>                     rust; // noshape's mesher's
  EdgeCache                                                                                   edges;
  size_t                                                                                        nodes = 0;
  // Faces kept after the last drop_unreferenced.
  size_t kept = 0;
};

// Cache keys by TShape: how many of the sets' keys hold each face or edge.
using KeyCounts = std::unordered_map<const Standard_Transient*, int>;

template <class Map>
void count_keys(const Map& map, KeyCounts& held)
{
  for (typename Map::Iterator it(map); it.More(); it.Next())
    ++held[it.Key().TShape().get()];
}

// The faces or edges only cache keys hold (a closed document's, an edit's replaced ones: no shape can meet them
// again), decided before any goes (each one dropped frees its others).
std::unordered_set<const Standard_Transient*> only_held(const KeyCounts& held)
{
  std::unordered_set<const Standard_Transient*> dead;
  for (const auto& [t, n] : held)
    if (t->GetRefCount() == n)
      dead.insert(t);
  return dead;
}

// The entries of `map` keyed by `dead` shapes go; their nodes (`nodes` of a value) summed.
template <class Map, class Nodes>
size_t drop_keys(Map& map, const std::unordered_set<const Standard_Transient*>& dead, Nodes nodes)
{
  std::vector<TopoDS_Shape> keys;
  for (typename Map::Iterator it(map); it.More(); it.Next())
    if (dead.count(it.Key().TShape().get()) != 0)
      keys.push_back(it.Key());
  size_t n = 0;
  for (const TopoDS_Shape& s : keys)
  {
    n += nodes(map.Find(s));
    map.UnBind(s);
  }
  return n;
}

// The sets' faces and edges no shape refers to any more, dropped once `m`'s faces have doubled since the last time
// (lead 11-16: each open of a 30-feature part kept its ~2 MB of faces and meshes here until the app quit). A face is
// a key in each set that meshed it (the display's deflections and a thumbnail's): all sets are looked at together.
void drop_unreferenced(std::deque<MeshSet>& sets, MeshSet& m)
{
  const size_t n = (size_t)(m.faces.Extent() + m.rust.Extent());
  if (n <= std::max<size_t>(256, 2 * m.kept))
    return;
  KeyCounts faces;
  for (const MeshSet& s : sets)
  {
    count_keys(s.faces, faces);
    count_keys(s.rust, faces);
  }
  const auto dead_faces = only_held(faces);
  for (MeshSet& s : sets)
  {
    const size_t gone = drop_keys(s.faces, dead_faces, [](const occ::handle<Poly_Triangulation>& t) { return t.IsNull() ? (size_t)0 : (size_t)t->NbNodes(); }) +
                        drop_keys(s.rust, dead_faces, [](const RustFace& r) { return (size_t)(r.n1 - r.n0); });
    s.nodes -= std::min(s.nodes, gone);
    s.kept = (size_t)(s.faces.Extent() + s.rust.Extent());
  }
  // (After the faces: their edges are free of them now.)
  KeyCounts edges;
  for (const MeshSet& s : sets)
    for (const auto& e : s.edges.maps)
      count_keys(e, edges);
  const auto dead_edges = only_held(edges);
  for (MeshSet& s : sets)
    for (auto& e : s.edges.maps)
      drop_keys(e, dead_edges, [](const EdgeCache::Poly&) { return (size_t)0; });
  if (std::getenv("NOSHAPE_MESH_DEBUG"))
    std::fprintf(stderr, "mesh cache: %zu faces, %zu kept\n", n, m.kept);
}

std::deque<MeshSet>& mesh_sets()
{
  static std::deque<MeshSet> sets;
  return sets;
}

MeshSet* mesh_set(double lin, double ang, bool closed)
{
  static const bool off = [] {
    const char* v = std::getenv("NOSHAPE_MESH_CACHE");
    return v != nullptr && std::string(v) == "0";
  }();
  if (off)
    return nullptr;
  std::deque<MeshSet>& sets = mesh_sets();
  for (MeshSet& m : sets)
    if (m.ang == ang && std::abs(m.lin - lin) <= 0.01 * lin && m.closed == closed)
    {
      if (m.nodes > 20000000)
        m = MeshSet{lin, ang, closed, {}, {}, {}, 0, 0};
      drop_unreferenced(sets, m);
      return &m;
    }
  sets.push_front(MeshSet{lin, ang, closed, {}, {}, {}, 0, 0});
  while (sets.size() > 3)
    sets.pop_back();
  return &sets.front();
}
} // namespace

size_t mesh_cache_faces(double lin, double ang)
{
  std::lock_guard<std::shared_mutex> lock(mesh_mutex());
  for (const MeshSet& m : mesh_sets())
    if (m.ang == ang && std::abs(m.lin - lin) <= 0.01 * lin)
      return (size_t)(m.faces.Extent() + m.rust.Extent());
  return 0;
}

// How many parts BRepMesh meshes at once outside the mesh lock (each in parallel inside: 36 NIST parts at once
// summed 45 s of BRepMesh against 9 s one at a time, yet sooner). NOSHAPE_MESH_CONCURRENT=<n>; by default no
// limit (the NIST import's regeneration on 16 threads: idle vibe5 one at a time 3.19-3.20 s, 8 at once
// 0.77-0.83, no limit 0.61-0.64; loaded vibe4 8.5-8.6, 2 at once 4.9, 4 3.3-4.0, 8 2.0-2.6, no limit 2.4-2.5).
struct MeshSlots
{
  std::mutex              m;
  std::condition_variable cv;
  int                     free = [] {
    const char* v = std::getenv("NOSHAPE_MESH_CONCURRENT");
    return v != nullptr && std::atoi(v) > 0 ? std::atoi(v) : 1 << 20;
  }();
};
MeshSlots& mesh_slots()
{
  static MeshSlots s;
  return s;
}
struct MeshSlot
{
  MeshSlot()
  {
    std::unique_lock<std::mutex> l(mesh_slots().m);
    mesh_slots().cv.wait(l, [] { return mesh_slots().free > 0; });
    --mesh_slots().free;
  }
  ~MeshSlot()
  {
    {
      std::lock_guard<std::mutex> l(mesh_slots().m);
      ++mesh_slots().free;
    }
    mesh_slots().cv.notify_one();
  }
  MeshSlot(const MeshSlot&)            = delete;
  MeshSlot& operator=(const MeshSlot&) = delete;
};

struct OcMeshFaces
{
  std::vector<FaceTri> faces;
};

// A triangulated face's normals as OCCT's own (BRepLib_ToolTriangulatedShape) gives them, and where it finds none for the
// size alone: it compares |du x dv| and the triangles with 1e-7 as they are, which a face under about 0.3 mm never
// reaches, and every node then got +z (a solder joint shaded flat, its steep triangles turned inside out).
void face_normals(const TopoDS_Face& f, const occ::handle<Poly_Triangulation>& tri)
{
  const occ::handle<Geom_Surface> s = BRep_Tool::Surface(TopoDS::Face(f.Located(TopLoc_Location())));
  if (!tri->HasUVNodes() || s.IsNull())
  {
    Poly::ComputeNormals(tri);
    return;
  }
  const int           nn = tri->NbNodes();
  std::vector<gp_XYZ> sums; // each node's triangles' unit normals added up, made at the first node that needs them
  gp_XY               span(0, 0);
  const auto          around = [&]() {
    sums.assign((size_t)nn + 1, gp_XYZ(0, 0, 0));
    for (int t = 1; t <= tri->NbTriangles(); ++t)
    {
      int c[3];
      tri->Triangle(t).Get(c[0], c[1], c[2]);
      const gp_XYZ a = tri->Node(c[1]).XYZ() - tri->Node(c[0]).XYZ(), b = tri->Node(c[2]).XYZ() - tri->Node(c[1]).XYZ();
      const gp_XYZ n = a ^ b;
      const double l = n.Modulus();
      if (l > 1e-9 * std::max(a.SquareModulus(), b.SquareModulus()))
        for (const int k : c)
          sums[(size_t)k] += n / l;
    }
    Bnd_Box2d box;
    for (int k = 1; k <= nn; ++k)
      box.Add(tri->UVNode(k));
    double u0, v0, u1, v1;
    box.Get(u0, v0, u1, v1);
    span = gp_XY(u1 - u0, v1 - v0);
  };
  tri->AddNormals();
  for (int k = 1; k <= nn; ++k)
  {
    const gp_Pnt2d uv = tri->UVNode(k);
    gp_Dir         n;
    if (GeomLib::NormEstim(s, uv, Precision::Confusion(), n) > 1)
    {
      if (sums.empty())
        around();
      gp_Pnt p;
      gp_Vec du, dv;
      s->D1(uv.X(), uv.Y(), p, du, dv);
      const gp_Vec c  = du.Crossed(dv);
      const double lu = du.Magnitude(), lv = dv.Magnitude(), across = lu * span.X(), along = lv * span.Y();
      const gp_XYZ& sum = sums[(size_t)k];
      // (Not at a pole, where one way has no length.)
      if (std::min(across, along) > 1e-6 * std::max(across, along) && c.Magnitude() > 1e-6 * lu * lv)
        n = gp_Dir(c);
      else
        n = sum.Modulus() > 1e-7 ? gp_Dir(sum) : gp::DZ();
    }
    tri->SetNormal(k, n);
  }
}

// `exact`: BRepMesh alone (an export at Onshape's facet tolerances: its counts follow the settings as
// Parasolid's do; noshape's display mesher doesn't take faces).
std::unique_ptr<OcMesh> mesh_prepare(const OcShape& s, double lin, double ang, bool relative,
                                     bool parallel, bool exact, double min_size, bool closed,
                                     rust::Slice<const uint32_t> ours)
{
  require_non_null(s.shape, "shape");
  if (!(lin > 0) || !std::isfinite(lin))
    fail_invalid("linear deflection must be positive");
  if (!(ang > 0) || !std::isfinite(ang))
    fail_invalid("angular deflection must be positive");
  // The shape's maps and its edges' faces, kept on its OcShape (the
  // regeneration's naming made them already): walking a 1600-face part for
  // them took ~25 ms of each display mesh.
  std::unique_ptr<KernelTimer> lap = std::make_unique<KernelTimer>("mesh.maps");
  auto m   = std::make_unique<OcMesh>(s);
  m->shape = s.shape;
  auto side = std::make_shared<OcMeshFaces>();
  side->faces.resize(m->faces.Extent());
  // Per edge (1-based) its faces' indices (0-based into m->faces).
  const auto& ef        = ancestors_cached(s, TopAbs_EDGE, TopAbs_FACE);
  auto        faces_of  = [&](int e) { return std::make_pair(ef.second.data() + ef.first[(size_t)e - 1], ef.second.data() + ef.first[(size_t)e]); };
  {
    // The mesh lock guards the mesh cache and the model's shapes (BRepMesh, the HLR and exports write
    // triangulations and polygons onto them). BRepMesh itself runs on a copy of the faces it meshes with the
    // lock released (core's profile 11-01: the NIST import's 36 parts meshed one at a time, 9.1 s of BRepMesh
    // behind 104 s of summed waits).
    std::optional<LockedSection>   locked_section_721;
    locked_section_721.emplace();
    std::unique_lock<std::shared_mutex> lock(mesh_mutex());
    IMeshTools_Parameters prm;
    prm.Deflection               = lin;
    prm.Angle                    = ang;
    prm.Relative                 = relative;
    prm.InParallel               = parallel;
    // (An STL's Minimum facet width, live 2994: its edges' segments no shorter.)
    prm.MinSize                  = std::max(Precision::Confusion(), min_size);
    // Faces whose stored triangulation already satisfies the deflection are
    // skipped by BRepMesh (mesh faces; display meshes are dropped below).
    // Not Delabella for planar faces: it dereferences null on some of them
    // on macOS arm64 (features_a pattern_instance_references_survive_upstream_edit,
    // v0.4.6 CI run 39827462890).
    const FallbackCount           fallbacks = std::make_shared<std::atomic<size_t>>(0);
    const auto                    context   = [&](const GivenNodes& given) {
      occ::handle<BRepMesh_Context> ctx = new BRepMesh_Context();
      ctx->SetFaceDiscret(new BRepMesh_FaceDiscret(exact ? occ::handle<IMeshTools_MeshAlgoFactory>(new ExportAlgoFactory(fallbacks)) : occ::handle<IMeshTools_MeshAlgoFactory>(new PlanarCdtAlgoFactory(fallbacks))));
      if (std::getenv("NOSHAPE_MESH_BREPMESH_POST") == nullptr)
        ctx->SetPostProcessor(new DisplayPostProcessor());
      if (exact)
        ctx->SetPreProcessor(new EvenDiskRims());
      if (!given.IsEmpty())
        ctx->SetEdgeDiscret(new GivenEdges(given));
      return ctx;
    };
    lap = std::make_unique<KernelTimer>("mesh.cache");
    // The faces the cache has (absolute deflections; no mesh faces, whose
    // triangulation is their geometry): only the others are meshed, alone,
    // when every edge they share with a cached face is straight (a curved
    // one is discretised for both its faces: it is meshed whole then).
    bool mesh_faces = false;
    for (int i = 1; i <= m->faces.Extent() && !mesh_faces; ++i)
      mesh_faces = is_mesh_face(TopoDS::Face(m->faces(i)));
    MeshSet*          set = relative || mesh_faces ? nullptr : mesh_set(lin, ang, closed);
    std::vector<char> fresh((size_t)m->faces.Extent() + 1, 1);
    int               nfresh = m->faces.Extent();
    if (set != nullptr)
      for (int i = 1; i <= m->faces.Extent(); ++i)
        if (set->faces.IsBound(m->faces(i)) || set->rust.IsBound(m->faces(i)))
          fresh[(size_t)i] = 0, --nfresh;
    bool partial = set != nullptr && nfresh < m->faces.Extent();
    for (int i = 1; i <= m->edges.Extent() && partial; ++i)
    {
      const TopoDS_Edge& e = TopoDS::Edge(m->edges(i));
      int                nf = 0, nc = 0;
      for (auto [f, fe] = faces_of(i); f != fe; ++f, ++nf)
        nc += fresh[(size_t)*f + 1] ? 0 : 1;
      if (nc == 0)
        continue;
      if (nc == nf)
      {
        partial = set->edges.IsBound(e); // its polyline, made with its faces
        continue;
      }
      double                        a, b;
      TopLoc_Location               l;
      const occ::handle<Geom_Curve> c = BRep_Tool::Curve(e, l, a, b);
      partial                         = !c.IsNull() && c->IsKind(STANDARD_TYPE(Geom_Line));
    }
    if (std::getenv("NOSHAPE_MESH_DEBUG"))
      std::fprintf(stderr, "mesh: %d faces, %d not cached, %s\n", m->faces.Extent(), nfresh, partial ? "partial" : set == nullptr ? "no cache" : "whole");
    TopoDS_Shape meshed = s.shape;
    if (!partial)
      std::fill(fresh.begin(), fresh.end(), 1);
    // The cached faces' meshes, taken now: the cache set may go while the lock is released (another part's
    // deflections push it out).
    std::vector<occ::handle<Poly_Triangulation>> cached_tri((size_t)m->faces.Extent() + 1);
    std::vector<std::optional<RustFace>>         cached_rust((size_t)m->faces.Extent() + 1);
    for (int i = 1; i <= m->faces.Extent() && set != nullptr; ++i)
      if (!fresh[(size_t)i])
      {
        const TopoDS_Shape& f = m->faces(i);
        if (const RustFace* r = set->rust.Seek(f))
          cached_rust[(size_t)i] = *r;
        else if (const occ::handle<Poly_Triangulation>* t = set->faces.Seek(f))
          cached_tri[(size_t)i] = *t;
      }
    // NOSHAPE_MESH_LOCKED=1: both meshers under the lock, BRepMesh's in place, as before (for comparisons).
    static const bool locked = std::getenv("NOSHAPE_MESH_LOCKED") != nullptr;
    // Faces noshape's own mesher takes (psui, mesh_rust.cpp) aren't BRepMesh's. It meshes its copy of their
    // geometry with the lock released too.
    std::vector<char>                              taken((size_t)m->faces.Extent() + 1, 0);
    std::vector<RustFace>                          rust_meshes((size_t)m->faces.Extent() + 1);
    std::vector<std::vector<std::array<float, 3>>> rust_polys((size_t)m->edges.Extent());
    const std::function<void(bool)> unlocked = [&](bool out) {
      if (out)
      {
        lock.unlock();
        locked_section_721.reset();
        return;
      }
      locked_section_721.emplace();
      lock.lock();
      // The same set, or a new one if it went meanwhile.
      if (set != nullptr)
        set = mesh_set(lin, ang, closed);
    };
    const auto rust_t0 = std::chrono::steady_clock::now();
    EdgeNodesOf nodes_of;
    const bool rust_on = !exact && !relative && !mesh_faces && rust_mesh_on();
    int        ntaken  = !rust_on ? 0 : closed ? rust_mesh_faces_closed(m->faces, m->edges, m->vertices, fresh, lin, ang, parallel, taken, rust_meshes, rust_polys, nodes_of, locked ? std::function<void(bool)>() : unlocked, ours)
                                             : rust_mesh_faces(m->faces, m->edges, m->vertices, fresh, lin, ang, parallel, taken, rust_meshes, rust_polys, locked ? std::function<void(bool)>() : unlocked);
    m->rust_faces            = (size_t)ntaken;
    if (std::getenv("NOSHAPE_MESH_DEBUG"))
      std::fprintf(stderr, "mesh: noshape's mesher took %d of %d faces in %.1f ms\n", ntaken, nfresh, std::chrono::duration<double, std::milli>(std::chrono::steady_clock::now() - rust_t0).count());
    // (A second mesh BRepMesh would make again where it failed the first time: no use, and slow.)
    if (std::any_of(ours.begin(), ours.end(), [&](uint32_t f) { return f < (uint32_t)m->faces.Extent() && fresh[(size_t)f + 1] && !taken[(size_t)f + 1]; }))
      fail_op("noshape's mesher declines a face that must be its own");
    // Their cache entries go in below one by one: room for them at once (not grown as they come).
    if (set != nullptr && ntaken > 0)
    {
      set->rust.ReSize(set->rust.Extent() + ntaken);
    }
    const auto others = [&] {
      BRep_Builder    B;
      TopoDS_Compound c;
      B.MakeCompound(c);
      for (int i = 1; i <= m->faces.Extent(); ++i)
        if (fresh[(size_t)i] && !taken[(size_t)i])
          B.Add(c, m->faces(i));
      return c;
    };
    if (partial || ntaken > 0)
      meshed = others();
    // NOSHAPE_MESH_BREPMESH_STATS=<file>: each face BRepMesh gets, meshed alone too (on a copy, the same
    // parameters), its surface type, time and triangles appended (core's breakdown of BRepMesh's share, 11-06).
    if (const char* stats = std::getenv("NOSHAPE_MESH_BREPMESH_STATS"))
    {
      static std::mutex stats_lock;
      std::string       lines;
      for (TopExp_Explorer x(meshed, TopAbs_FACE); x.More(); x.Next())
      {
        const TopoDS_Face   f = TopoDS::Face(x.Current());
        BRepAdaptor_Surface a(f, false);
        static const char*  names[] = {"plane", "cylinder", "cone", "sphere", "torus", "bezier", "bspline", "revolution", "extrusion", "offset", "other"};
        const int           t       = std::min((int)a.GetType(), 10);
        std::string         what    = names[t];
        if (a.GetType() == GeomAbs_BSplineSurface)
          what += " d" + std::to_string(a.UDegree()) + "x" + std::to_string(a.VDegree()) + " p" + std::to_string(a.NbUPoles() * a.NbVPoles());
        BRepBuilderAPI_Copy one(f, false, false);
        const auto          t0 = std::chrono::steady_clock::now();
        BRepMesh_IncrementalMesh alone;
        alone.SetShape(one.Shape());
        alone.ChangeParameters() = prm;
        alone.ChangeParameters().InParallel = false;
        alone.Perform();
        const double ms = std::chrono::duration<double, std::milli>(std::chrono::steady_clock::now() - t0).count();
        TopLoc_Location l;
        const occ::handle<Poly_Triangulation> tri = BRep_Tool::Triangulation(TopoDS::Face(one.Shape()), l);
        lines += what + "\t" + std::to_string(ms) + "\t" + std::to_string(tri.IsNull() ? 0 : tri->NbTriangles()) + "\n";
      }
      const std::lock_guard<std::mutex> g(stats_lock);
      if (FILE* out = std::fopen(stats, "a"))
      {
        std::fputs(lines.c_str(), out);
        std::fclose(out);
      }
    }
    // BRepMesh's faces on a copy (not on the model's faces, which other parts and threads may share), the lock
    // released meanwhile; a mesh body's faces (their triangulation is their geometry) as before, in place.
    std::optional<BRepBuilderAPI_Copy> copy, refined;
    if (meshed.ShapeType() != TopAbs_COMPOUND || meshed.NbChildren() > 0)
    {
      // The nodes noshape's mesher gave the edges these faces share with its own, and where they are on the copy.
      GivenNodes                                             given;
      std::vector<std::tuple<int, TopoDS_Edge, TopoDS_Face>> on;
      const auto take_copy = [&] {
        copy.emplace(meshed, false, false);
        given.Clear();
        on.clear();
        BRep_Builder B;
        for (int k = 1; closed && k <= m->edges.Extent() && ntaken > 0; ++k)
        {
          const auto [f0, f1] = faces_of(k);
          const auto theirs   = [&](uint32_t f) { return fresh[(size_t)f + 1] && !taken[(size_t)f + 1]; };
          if (std::none_of(f0, f1, theirs) || std::none_of(f0, f1, [&](uint32_t f) { return taken[(size_t)f + 1]; }) || BRep_Tool::Degenerated(TopoDS::Edge(m->edges(k))))
            continue;
          const EdgeNodes n = nodes_of(k);
          if (n.points.size() < 2)
            continue;
          const TopoDS_Edge e = TopoDS::Edge(copy->ModifiedShape(m->edges(k)));
          given.Bind(e, n);
          // (Where its curves end, as noshape's mesher has it.)
          TopoDS_Vertex a, b;
          TopExp::Vertices(e, a, b);
          for (const auto& [v, p] : {std::make_pair(a, n.points.front()), std::make_pair(b, n.points.back())})
            if (!v.IsNull() && BRep_Tool::Pnt(v).Distance(p) > 0)
              B.UpdateVertex(v, p, BRep_Tool::Tolerance(v));
          for (const uint32_t* f = f0; f != f1; ++f)
            if (theirs(*f))
              on.emplace_back(k, e, TopoDS::Face(copy->ModifiedShape(m->faces((int)*f + 1))));
        }
      };
      if (!mesh_faces && !locked)
        take_copy();
      if (copy)
      {
        lock.unlock();
        locked_section_721.reset();
      }
      std::optional<MeshSlot> slot;
      if (copy)
        slot.emplace();
      const KernelTimer timer("mesh.brepmesh");
      const auto brep_t0 = std::chrono::steady_clock::now();
      // Stopped by a cancel and by a deadline, by the wall clock (its work is on the pool), unless a tighter one
      // is set: a face it can't mesh in time (a displacement map's million-pole B-spline took it half an hour) fails
      // rather than holding the display.
      Deadline        wall;
      Deadline* const outer = t_deadline;
      wall.at               = deadline_now(wall) + 60;
      // (Put back when a stop throws out of the mesher as well: `wall` is gone then.)
      const struct PutBack
      {
        Deadline* outer;
        ~PutBack() { t_deadline = outer; }
      } put_back{outer};
      if (outer == nullptr)
        t_deadline = &wall;
      const auto stopped = [&] { return wall.hit.load() || (outer != nullptr && outer->hit.load()); };
      const auto perform = [&](const TopoDS_Shape& shape, const GivenNodes& nodes, double finer) {
        BRepMesh_IncrementalMesh mesher;
        mesher.SetShape(shape);
        mesher.ChangeParameters() = prm;
        mesher.ChangeParameters().Deflection /= finer;
        mesher.ChangeParameters().Angle /= finer;
        mesher.Perform(context(nodes), new_cancel_indicator()->Start());
      };
      perform(copy ? copy->Shape() : meshed, given, 1);
      // A face it leaves out on the nodes given, or whose edges it splits otherwise: the faces beside it are BRepMesh's
      // too, then all those round it, at last all. (Left out all the same: as it was.)
      std::vector<int> apart = edges_apart(on, given);
      if (!apart.empty())
      {
        const auto left = [&] { return std::count_if(on.begin(), on.end(), [](const auto& o) { TopLoc_Location l; return BRep_Tool::Triangulation(std::get<2>(o), l).IsNull(); }); };
        const bool split = (size_t)left() < apart.size();
        const auto before = std::make_tuple(taken, meshed, copy, given, faces_left_out(copy->Shape()));
        // (Left out on its own nodes as well, all of them: no face beside it is to blame.)
        if (!split)
        {
          BRep_Builder    B;
          TopoDS_Compound alone;
          B.MakeCompound(alone);
          for (const auto& o : on)
          {
            TopLoc_Location l;
            if (BRep_Tool::Triangulation(std::get<2>(o), l).IsNull() && !contains(alone, std::get<2>(o)))
              B.Add(alone, std::get<2>(o));
          }
          BRepBuilderAPI_Copy own(alone, false, false);
          perform(own.Shape(), GivenNodes(), 1);
          if (faces_left_out(own.Shape()) == (size_t)own.Shape().NbChildren())
            apart.clear();
        }
        for (int round = 0; round < 3 && !apart.empty() && !stopped(); ++round)
        {
          if (std::getenv("NOSHAPE_MESH_DEBUG"))
            std::fprintf(stderr, "mesh: BRepMesh keeps %zu edges' nodes no more\n", apart.size());
          for (const int k : apart)
            for (auto [f, fe] = faces_of(k); f != fe; ++f)
              taken[(size_t)*f + 1] = 0;
          for (bool more = round == 1; more;)
          {
            more = false;
            for (int k = 1; k <= m->edges.Extent(); ++k)
            {
              const auto [f0, f1] = faces_of(k);
              const auto ours     = std::count_if(f0, f1, [&](uint32_t f) { return taken[(size_t)f + 1]; });
              if (ours == 0 || ours == std::count_if(f0, f1, [&](uint32_t f) { return fresh[(size_t)f + 1]; }) || straight(TopoDS::Edge(m->edges(k))))
                continue;
              for (const uint32_t* f = f0; f != f1; ++f)
                taken[(size_t)*f + 1] = 0;
              more = true;
            }
          }
          if (round == 2)
            std::fill(taken.begin(), taken.end(), 0);
          ntaken = (int)std::count(taken.begin(), taken.end(), 1);
          unlocked(false);
          meshed = others();
          take_copy();
          unlocked(true);
          perform(copy->Shape(), given, 1);
          apart = edges_apart(on, given);
        }
        if (!split && faces_left_out(copy->Shape()) >= std::get<4>(before))
        {
          std::tie(taken, meshed, copy, given, std::ignore) = before;
          ntaken = (int)std::count(taken.begin(), taken.end(), 1);
        }
      }
      // At coarse steps a face's outline can cut through a hole beside it: BRepMesh leaves the whole face out then
      // (MESH-OPEN-242A83FE). All its faces again, finer, for their edges' nodes are shared. (At fine quality's 10
      // degrees only slivers are left out, and finer steps trade one for another.)
      size_t out = copy && prm.Angle > 0.18 ? faces_left_out(copy->Shape()) : 0;
      for (double finer = 2; out > 0 && finer <= 4 && !stopped(); finer *= 2)
      {
        // (Of the copy: the model's faces aren't read with the lock released.)
        BRepBuilderAPI_Copy again(copy->Shape(), false, false);
        GivenNodes nodes;
        for (NCollection_DataMap<TopoDS_Shape, EdgeNodes, TopTools_ShapeMapHasher>::Iterator it(given); it.More(); it.Next())
          nodes.Bind(again.ModifiedShape(it.Key()), it.Value());
        perform(again.Shape(), nodes, finer);
        const size_t still = faces_left_out(again.Shape());
        if (std::getenv("NOSHAPE_MESH_DEBUG"))
          std::fprintf(stderr, "mesh: BRepMesh left %zu faces out, %zu at steps %g times finer\n", out, still, finer);
        if (still < out && !stopped())
        {
          refined.emplace(again);
          out = still;
        }
      }
      t_deadline = outer;
      slot.reset();
      if (stopped())
        fail_op("the display mesh took too long");
      fail_if_cancelled();
      if (std::getenv("NOSHAPE_MESH_DEBUG"))
        std::fprintf(stderr, "mesh: BRepMesh meshed %d faces in %.1f ms\n", meshed.ShapeType() == TopAbs_COMPOUND ? meshed.NbChildren() : m->faces.Extent(), std::chrono::duration<double, std::milli>(std::chrono::steady_clock::now() - brep_t0).count());
      m->planar_fallbacks = fallbacks->load();
      if (std::getenv("NOSHAPE_MESH_DEBUG"))
        std::fprintf(stderr, "mesh: %zu planar faces to BRepMesh's algorithm\n", m->planar_fallbacks);
      if (copy)
      {
        locked_section_721.emplace();
        lock.lock();
        // The same set, or a new one if it went meanwhile.
        if (set != nullptr)
          set = mesh_set(lin, ang, closed);
      }
    }
    m->rust_faces = (size_t)ntaken;
    // (An edge none of whose faces is noshape's mesher's any more has BRepMesh's line.)
    for (int k = 1; closed && k <= m->edges.Extent(); ++k)
      if (const auto [f0, f1] = faces_of(k); std::none_of(f0, f1, [&](uint32_t f) { return taken[(size_t)f + 1]; }))
        rust_polys[(size_t)k - 1].clear();
    // A face's or edge's own shape BRepMesh meshed (the copy's).
    auto meshed_of = [&](const TopoDS_Shape& x) -> TopoDS_Shape {
      const TopoDS_Shape first = copy ? copy->ModifiedShape(x) : x;
      return refined ? refined->ModifiedShape(first) : first;
    };
    for (int i = 1; i <= m->faces.Extent(); ++i)
    {
      const TopoDS_Face& f = TopoDS::Face(m->faces(i));
      TopLoc_Location    loc;
      if (cached_rust[(size_t)i])
      {
        // noshape's mesher's, from the cache.
        FaceTri& ft = side->faces[i - 1];
        ft.reversed = f.Orientation() == TopAbs_REVERSED;
        ft.rust     = *cached_rust[(size_t)i];
        m->nodes += ft.rust.n1 - ft.rust.n0;
        m->indices += 3 * (size_t)(ft.rust.t1 - ft.rust.t0);
        continue;
      }
      if (!fresh[(size_t)i])
      {
        // From the cache, in the face's frame.
        const occ::handle<Poly_Triangulation>& tri = cached_tri[(size_t)i];
        if (tri.IsNull())
          continue;
        FaceTri&                               ft  = side->faces[i - 1];
        ft.reversed                                = f.Orientation() == TopAbs_REVERSED;
        ft.tri                                     = tri;
        ft.identity                                = f.Location().IsIdentity();
        if (!ft.identity)
          ft.trsf = f.Location().Transformation();
        m->nodes += tri->NbNodes();
        m->indices += 3 * (size_t)tri->NbTriangles();
        continue;
      }
      FaceTri& ft = side->faces[i - 1];
      ft.reversed = f.Orientation() == TopAbs_REVERSED;
      if (taken[(size_t)i])
      {
        // noshape's mesher's, kept for the next mesh.
        ft.rust = std::move(rust_meshes[(size_t)i]);
        const size_t nn = ft.rust.n1 - ft.rust.n0;
        m->nodes += nn;
        m->indices += 3 * (size_t)(ft.rust.t1 - ft.rust.t0);
        if (set != nullptr)
        {
          if (!set->rust.IsBound(f))
            set->nodes += nn;
          set->rust.Bind(f, ft.rust);
        }
        continue;
      }
      // BRepMesh's.
      const occ::handle<Poly_Triangulation> tri = BRep_Tool::Triangulation(TopoDS::Face(meshed_of(f)), loc);
      if (tri.IsNull())
        continue;
      if (is_mesh_face(f))
      {
        // A mesh body's face: drawn faceted (a normal per triangle), like Onshape's mesh parts.
        occ::handle<Poly_Triangulation> flat = new Poly_Triangulation(3 * tri->NbTriangles(), tri->NbTriangles(), false);
        flat->AddNormals();
        for (int k = 1; k <= tri->NbTriangles(); ++k)
        {
          int a, b, c;
          tri->Triangle(k).Get(a, b, c);
          const gp_Pnt pa = tri->Node(a), pb = tri->Node(b), pc = tri->Node(c);
          gp_Vec       n  = gp_Vec(pa, pb).Crossed(gp_Vec(pa, pc));
          if (n.Magnitude() > 0)
            n.Normalize();
          for (int j = 0; j < 3; ++j)
          {
            flat->SetNode(3 * k - 2 + j, j == 0 ? pa : j == 1 ? pb : pc);
            flat->SetNormal(3 * k - 2 + j, gp_Dir(n.Magnitude() > 0 ? n : gp_Vec(0, 0, 1)));
          }
          flat->SetTriangle(k, Poly_Triangle(3 * k - 2, 3 * k - 1, 3 * k));
        }
        ft.tri      = flat;
        ft.identity = loc.IsIdentity();
        if (!ft.identity)
          ft.trsf = loc.Transformation();
        m->nodes += flat->NbNodes();
        m->indices += 3 * (size_t)flat->NbTriangles();
        continue;
      }
      if (!tri->HasNormals())
        face_normals(f, tri);
      ft.tri      = tri;
      ft.identity = loc.IsIdentity();
      if (!ft.identity)
        ft.trsf = loc.Transformation();
      m->nodes += tri->NbNodes();
      m->indices += 3 * (size_t)tri->NbTriangles();
      // Kept for the next mesh when the face's own frame is the one the
      // triangulation came in.
      if (set != nullptr && loc.IsEqual(f.Location()))
      {
        if (!set->faces.IsBound(f))
          set->nodes += (size_t)tri->NbNodes();
        set->faces.Bind(f, tri);
      }
    }

    lap = std::make_unique<KernelTimer>("mesh.edges");
    // Edge polylines (inside the lock: reads polygons stored on edges). Each edge's made on its own, in
    // parallel (OCCT's pool, as BRepMesh's); then the new ones cached and turned to the edge's way, in turn.
    m->edge_polys.resize(m->edges.Extent());
    std::vector<char> made((size_t)m->edges.Extent(), 0); // made now (the FORWARD edge's way), not cached
    std::vector<std::vector<std::array<float, 3>>> polys((size_t)m->edges.Extent());
    auto              edge_poly = [&](int i) {
      const TopoDS_Edge& e    = TopoDS::Edge(m->edges(i));
      auto&              poly = polys[(size_t)i - 1];
      const auto [f0, f1] = faces_of(i);
      // Not edges in Onshape: not drawn, so not pickable (shown_topology): a
      // seam closes every face it bounds.
      bool seam = f0 != f1;
      for (const uint32_t* f = f0; f != f1 && seam; ++f)
        seam = BRep_Tool::IsClosed(e, TopoDS::Face(m->faces((int)*f + 1)));
      if (BRep_Tool::Degenerated(e) || seam)
        return;
      // None of its faces meshed now: its polyline from the cache.
      bool cached = set != nullptr && f0 != f1;
      for (const uint32_t* f = f0; f != f1 && cached; ++f)
        cached = !fresh[(size_t)*f + 1];
      if (cached)
        if (const auto* c = set->edges.Seek(e))
        {
          m->edge_polys[(size_t)i - 1] = *c;
          return;
        }
      made[(size_t)i - 1] = 1;
      // noshape's mesher's nodes.
      if (!rust_polys[(size_t)i - 1].empty())
      {
        poly = std::move(rust_polys[(size_t)i - 1]);
        return;
      }
      for (const uint32_t* fi = f0; fi != f1; ++fi)
      {
        // BRepMesh's faces were meshed on the copy: their polygons are its edge's.
        const bool         on_copy = copy && fresh[(size_t)*fi + 1] && !taken[(size_t)*fi + 1];
        const TopoDS_Shape fs      = on_copy ? meshed_of(m->faces((int)*fi + 1)) : m->faces((int)*fi + 1);
        const TopoDS_Shape es      = on_copy ? meshed_of(e) : TopoDS_Shape(e);
        TopLoc_Location    floc;
        const occ::handle<Poly_Triangulation> tri = BRep_Tool::Triangulation(TopoDS::Face(fs), floc);
        if (tri.IsNull())
          continue;
        // (The place its triangles are at; the view draws an edge of a placed face by its curve.)
        const TopLoc_Location eloc = closed ? floc : TopLoc_Location();
        const occ::handle<Poly_PolygonOnTriangulation> pot = BRep_Tool::PolygonOnTriangulation(TopoDS::Edge(es), tri, eloc);
        if (pot.IsNull())
          continue;
        const bool ident = eloc.IsIdentity();
        gp_Trsf    t     = ident ? gp_Trsf() : eloc.Transformation();
        poly.reserve(pot->NbNodes());
        for (int k = 1; k <= pot->NbNodes(); ++k)
        {
          const int ni = pot->Node(k);
          if (ni < 1 || ni > tri->NbNodes())
            continue;
          gp_Pnt p = tri->Node(ni);
          if (!ident)
            p.Transform(t);
          poly.push_back({(float)p.X(), (float)p.Y(), (float)p.Z()});
        }
        if (!poly.empty())
          return;
      }
      TopLoc_Location                    l3;
      const occ::handle<Poly_Polygon3D>& p3 = BRep_Tool::Polygon3D(e, l3);
      if (!p3.IsNull())
      {
        gp_Trsf t = l3.IsIdentity() ? gp_Trsf() : l3.Transformation();
        for (int k = p3->Nodes().Lower(); k <= p3->Nodes().Upper(); ++k)
        {
          gp_Pnt p = p3->Nodes().Value(k);
          if (!l3.IsIdentity())
            p.Transform(t);
          poly.push_back({(float)p.X(), (float)p.Y(), (float)p.Z()});
        }
        if (!poly.empty())
          return;
      }
      try
      {
        BRepAdaptor_Curve           c(e);
        GCPnts_TangentialDeflection d(c, ang, relative ? lin * 0.01 : lin);
        for (int k = 1; k <= d.NbPoints(); ++k)
        {
          gp_Pnt p = d.Value(k);
          poly.push_back({(float)p.X(), (float)p.Y(), (float)p.Z()});
        }
      }
      catch (const Standard_Failure&)
      {
        poly.clear();
      }
    };
    constexpr int run = 64;
    const int     ne  = m->edges.Extent();
    OSD_Parallel::For(
      0, (ne + run - 1) / run,
      [&](int c) {
        for (int i = c * run + 1; i <= std::min(ne, (c + 1) * run); ++i)
        {
          edge_poly(i);
          if (made[(size_t)i - 1])
            m->edge_polys[(size_t)i - 1] = std::make_shared<const std::vector<std::array<float, 3>>>(std::move(polys[(size_t)i - 1]));
        }
      },
      !parallel || ne < 1024); // a small part's edges stay here (mesh_rust.cpp in_chunks)
    lap = std::make_unique<KernelTimer>("mesh.edges.cache");
    m->edge_reversed.resize((size_t)ne);
    std::vector<int> fresh_edges;
    for (int i = 1; i <= ne; ++i)
    {
      const auto& poly = m->edge_polys[(size_t)i - 1];
      if (made[(size_t)i - 1] && set != nullptr)
        fresh_edges.push_back(i);
      m->edge_reversed[(size_t)i - 1] = m->edges(i).Orientation() == TopAbs_REVERSED;
      m->edge_points += poly ? poly->size() : 0;
    }
    if (set != nullptr)
      set->edges.bind(m->edges, m->edge_polys, fresh_edges);
    // The display mesh is copied out (the handles above keep it): drop it
    // from the model's faces. OCCT's booleans take their boxes from a
    // stored triangulation, enlarged by its deflection: a coarse display
    // mesh made a later boolean on the shown body 5x slower and deaf to an
    // abort for seconds (400 fins: 2.4 s -> 14 s; v0.4.8 delete-while-
    // regenerating gate). Mesh faces (no surface) keep theirs.
    lap = std::make_unique<KernelTimer>("mesh.clean");
    if (!copy)
      BRepTools::Clean(meshed);
  }
  m->cleaned  = true;
  m->faceData = side;
  return m;
}

MeshCounts mesh_counts(const OcMesh& m)
{
  MeshCounts c{};
  c.nodes       = m.nodes;
  c.indices     = m.indices;
  c.faces       = (size_t)m.faces.Extent();
  c.edge_points = m.edge_points;
  c.edges       = (size_t)m.edges.Extent();
  c.vertices    = (size_t)m.vertices.Extent();
  c.planar_fallbacks = m.planar_fallbacks;
  c.rust_faces       = m.rust_faces;
  return c;
}

// How much of a face's outline on its surface, in (u, v), BRepMesh's triangles cover: 1 for a face without a part left
// out, however short of its area ripples lower than the tolerance leave it. -1 where that isn't known.
double mesh_covers(const OcMesh& m, uint32_t face)
{
  if (!m.faceData || (size_t)face >= m.faceData->faces.size())
    return -1;
  const occ::handle<Poly_Triangulation>& tri = m.faceData->faces[face].tri;
  const TopoDS_Face                      f   = TopoDS::Face(m.faces((int)face + 1).Oriented(TopAbs_FORWARD));
  if (tri.IsNull() || !tri->HasUVNodes() || is_mesh_face(f))
    return -1;
  double covered = 0, own = 0;
  for (int k = 1; k <= tri->NbTriangles(); ++k)
  {
    int a, b, c;
    tri->Triangle(k).Get(a, b, c);
    const gp_XY o = tri->UVNode(a).XY();
    covered += std::abs((tri->UVNode(b).XY() - o).Crossed(tri->UVNode(c).XY() - o)) / 2;
  }
  gp_XY      o(0, 0);
  bool       first = true;
  const auto along = [&](const gp_XY& p, const gp_XY& q) { own += (p - o).Crossed(q - o) / 2; };
  for (TopExp_Explorer x(f, TopAbs_EDGE); x.More(); x.Next())
  {
    const TopoDS_Edge& e = TopoDS::Edge(x.Current());
    if (e.Orientation() == TopAbs_INTERNAL || e.Orientation() == TopAbs_EXTERNAL)
      continue;
    double                          a, b;
    const occ::handle<Geom2d_Curve> c = BRep_Tool::CurveOnSurface(e, f, a, b);
    if (c.IsNull())
      return -1;
    if (e.Orientation() == TopAbs_REVERSED)
      std::swap(a, b);
    constexpr int steps = 256;
    gp_XY         last  = c->Value(a).XY();
    if (first)
      o = last, first = false;
    for (int k = 1; k <= steps; ++k)
    {
      const gp_XY at = c->Value(a + (b - a) * k / steps).XY();
      along(last, at);
      last = at;
    }
  }
  for (const auto& [p, q] : uv_gaps(f))
    along(p.XY(), q.XY());
  return own != 0 ? covered / std::abs(own) : -1;
}

void mesh_fill(const OcMesh& m, rust::Slice<float> positions, rust::Slice<float> normals,
               rust::Slice<uint32_t> indices, rust::Slice<uint32_t> face_ranges,
               rust::Slice<float> edge_points, rust::Slice<uint32_t> edge_ranges,
               rust::Slice<float> vertices)
{
  const std::shared_ptr<OcMeshFaces>& side = m.faceData;
  if (!side)
    fail_invalid("mesh has no face data");
  const size_t nf = (size_t)m.faces.Extent();
  if (positions.size() != 3 * m.nodes || normals.size() != 3 * m.nodes ||
      indices.size() != m.indices || face_ranges.size() != 4 * nf ||
      edge_points.size() != 3 * m.edge_points || edge_ranges.size() != 2 * m.edge_polys.size() ||
      vertices.size() != 3 * (size_t)m.vertices.Extent())
    fail_invalid("mesh buffer sizes do not match mesh counts");

  size_t vbase = 0, ibase = 0;
  for (size_t fi = 0; fi < nf; ++fi)
  {
    const FaceTri& ft = side->faces[fi];
    face_ranges[4 * fi + 0] = (uint32_t)ibase;
    face_ranges[4 * fi + 2] = (uint32_t)vbase;
    if (const RustFace& r = ft.rust; r.out)
    {
      // noshape's mesher's: global already (a moved instance's moved here), the surface's orientation.
      // In f64 still: a moved instance's nodes rounded once, as its neighbours' are (a prism's top welds to its
      // sides bit for bit).
      const double*   nodes = r.out->nodes.data();
      const double*   norms = r.out->normals.data();
      const uint32_t* tris  = r.out->tris.data();
      const float     sgn   = ft.reversed ? -1.0f : 1.0f;
      const uint32_t  nn    = r.n1 - r.n0, nt = r.t1 - r.t0;
      for (uint32_t k = 0; k < nn; ++k)
      {
        const double* p  = nodes + 3 * (size_t)(r.n0 + k);
        const double* nv = norms + 3 * (size_t)(r.n0 + k);
        float*        pp = &positions[3 * (vbase + k)];
        float*        np = &normals[3 * (vbase + k)];
        if (r.moved)
        {
          gp_XYZ x(p[0], p[1], p[2]), d(nv[0], nv[1], nv[2]);
          r.to.Transforms(x);
          d.Multiply(r.to.HVectorialPart());
          if (r.to.IsNegative())
            d.Reverse();
          pp[0] = (float)x.X(), pp[1] = (float)x.Y(), pp[2] = (float)x.Z();
          np[0] = (float)d.X() * sgn, np[1] = (float)d.Y() * sgn, np[2] = (float)d.Z() * sgn;
        }
        else
        {
          pp[0] = (float)p[0], pp[1] = (float)p[1], pp[2] = (float)p[2];
          np[0] = (float)nv[0] * sgn, np[1] = (float)nv[1] * sgn, np[2] = (float)nv[2] * sgn;
        }
      }
      if (r.moved && r.pins)
        for (const auto& [k, x] : *r.pins)
          if (k < nn)
          {
            float* pp = &positions[3 * (vbase + k)];
            pp[0] = (float)x.X(), pp[1] = (float)x.Y(), pp[2] = (float)x.Z();
          }
      for (uint32_t t = 0; t < nt; ++t)
      {
        const uint32_t* tp = tris + 3 * (size_t)(r.t0 + t);
        uint32_t*       ip = &indices[ibase + 3 * t];
        ip[0]              = (uint32_t)vbase + tp[0];
        ip[1]              = (uint32_t)vbase + (ft.reversed ? tp[2] : tp[1]);
        ip[2]              = (uint32_t)vbase + (ft.reversed ? tp[1] : tp[2]);
      }
      face_ranges[4 * fi + 1] = 3 * nt;
      face_ranges[4 * fi + 3] = nn;
      vbase += nn;
      ibase += 3 * (size_t)nt;
      continue;
    }
    if (ft.tri.IsNull())
    {
      face_ranges[4 * fi + 1] = 0;
      face_ranges[4 * fi + 3] = 0;
      continue;
    }
    const Poly_Triangulation& tri = *ft.tri;
    const int                 nn  = tri.NbNodes();
    const int                 nt  = tri.NbTriangles();
    const bool                hasN = tri.HasNormals();
    const float               sgn  = ft.reversed ? -1.0f : 1.0f;
    for (int k = 1; k <= nn; ++k)
    {
      gp_Pnt p = tri.Node(k);
      if (!ft.identity)
        p.Transform(ft.trsf);
      float* pp = &positions[3 * (vbase + k - 1)];
      pp[0]     = (float)p.X();
      pp[1]     = (float)p.Y();
      pp[2]     = (float)p.Z();
      float* np = &normals[3 * (vbase + k - 1)];
      if (hasN)
      {
        NCollection_Vec3<float> n;
        tri.Normal(k, n);
        if (!ft.identity)
        {
          gp_Dir d(n.x(), n.y(), n.z());
          d.Transform(ft.trsf);
          n = NCollection_Vec3<float>((float)d.X(), (float)d.Y(), (float)d.Z());
        }
        float len = std::sqrt(n.x() * n.x() + n.y() * n.y() + n.z() * n.z());
        if (len > 0)
          len = 1.0f / len;
        np[0] = n.x() * len * sgn;
        np[1] = n.y() * len * sgn;
        np[2] = n.z() * len * sgn;
      }
      else
      {
        np[0] = 0;
        np[1] = 0;
        np[2] = 1;
      }
    }
    for (int t = 1; t <= nt; ++t)
    {
      int n1, n2, n3;
      tri.Triangle(t).Get(n1, n2, n3);
      if (ft.reversed)
        std::swap(n2, n3);
      uint32_t* ip = &indices[ibase + 3 * (t - 1)];
      ip[0]        = (uint32_t)(vbase + n1 - 1);
      ip[1]        = (uint32_t)(vbase + n2 - 1);
      ip[2]        = (uint32_t)(vbase + n3 - 1);
    }
    face_ranges[4 * fi + 1] = (uint32_t)(3 * nt);
    face_ranges[4 * fi + 3] = (uint32_t)nn;
    vbase += nn;
    ibase += 3 * (size_t)nt;
  }

  size_t ep = 0;
  for (size_t ei = 0; ei < m.edge_polys.size(); ++ei)
  {
    const auto&  poly       = m.edge_polys[ei];
    const size_t n          = poly ? poly->size() : 0;
    edge_ranges[2 * ei + 0] = (uint32_t)ep;
    edge_ranges[2 * ei + 1] = (uint32_t)n;
    for (size_t k = 0; k < n; ++k)
    {
      const auto& p           = (*poly)[m.edge_reversed[ei] ? n - 1 - k : k];
      edge_points[3 * ep + 0] = p[0];
      edge_points[3 * ep + 1] = p[1];
      edge_points[3 * ep + 2] = p[2];
      ++ep;
    }
  }
  for (int vi = 1; vi <= m.vertices.Extent(); ++vi)
  {
    gp_Pnt p                   = BRep_Tool::Pnt(TopoDS::Vertex(m.vertices(vi)));
    vertices[3 * (vi - 1) + 0] = (float)p.X();
    vertices[3 * (vi - 1) + 1] = (float)p.Y();
    vertices[3 * (vi - 1) + 2] = (float)p.Z();
  }
  // The buffers are filled: drop the triangulations BRepMesh stored on the
  // shape's faces and edges. The shape lives on (a regeneration's cached
  // context), and OCCT's booleans on a meshed shape are several times slower
  // (fins x400, undoing the delete of Linear pattern 2: its fuse took 12 s on
  // the shown body against 2.5 s; docs/handoff/viewport-performance.md).
  // Faces whose triangulation is their only geometry (mesh bodies) keep it
  // (BRepTools::Clean).
  if (m.cleaned)
    return; // mesh_prepare did
  const LockedSection locked_section_1121;
  std::lock_guard<std::shared_mutex> lock(mesh_mutex());
  BRepTools::Clean(m.shape);
}

bool has_triangulation(const OcShape& s)
{
  for (TopExp_Explorer e(s.shape, TopAbs_FACE); e.More(); e.Next())
  {
    const TopoDS_Face& f = TopoDS::Face(e.Current());
    TopLoc_Location    loc;
    if (!is_mesh_face(f) && !BRep_Tool::Triangulation(f, loc).IsNull())
      return true;
  }
  return false;
}

} // namespace noshape
