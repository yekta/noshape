// I/O: BREP (text, binary), STEP (with XCAF names/colors), IGES.
//
// All STEP/IGES exchange happens in OCCT's default session unit (millimeter);
// unit conversion is done by the Rust layer.
#include "internal.hpp"
#include <BRepBuilderAPI_Copy.hxx>
#include <BRepBuilderAPI_Sewing.hxx>
#include <BRepBuilderAPI_MakeSolid.hxx>
#include <BRepBuilderAPI_NurbsConvert.hxx>
#include <BRepBuilderAPI_Transform.hxx>
#include <Geom_BSplineCurve.hxx>
#include <Geom_BSplineSurface.hxx>
#include <Geom2d_Curve.hxx>
#include <Geom2dAPI_Interpolate.hxx>
#include <ElSLib.hxx>
#include <BRepAdaptor_Curve.hxx>
#include <BRepBuilderAPI_MakeEdge.hxx>
#include <BRepCheck_Analyzer.hxx>
#include <ShapeFix_Shape.hxx>
#include <ShapeUpgrade_ShapeDivideAngle.hxx>
#include <ShapeUpgrade_ShapeDivideClosed.hxx>
#include <BRepTools_ReShape.hxx>
#include <BRepBuilderAPI_MakeVertex.hxx>
#include <BRepLib.hxx>
#include <Geom_Line.hxx>
#include <Geom_Plane.hxx>
#include <Geom_ElementarySurface.hxx>
#include <Geom_RectangularTrimmedSurface.hxx>
#include <Geom_SurfaceOfLinearExtrusion.hxx>
#include <Geom_TrimmedCurve.hxx>
#include <Geom_OffsetCurve.hxx>
#include <Geom_OffsetSurface.hxx>
#include <Geom_Conic.hxx>
#include <Geom_SurfaceOfRevolution.hxx>
#include <ShapeCustom.hxx>
#include <GeomConvert_ApproxCurve.hxx>
#include <optional>
#include <TopExp.hxx>
#include <gp_Lin.hxx>
#include <BRepAdaptor_Surface.hxx>
#include <Geom2d_BSplineCurve.hxx>
#include <Geom2d_Line.hxx>
#include <Geom2d_TrimmedCurve.hxx>
#include <Geom2d_Conic.hxx>
#include <Geom2d_OffsetCurve.hxx>
#include <Precision.hxx>
#include <ShapeFix_Edge.hxx>
#include <ShapeFix_Solid.hxx>
#include <TopExp_Explorer.hxx>
#include <algorithm>
#include <numeric>
#include <array>
#include <cstring>
#include <iterator>
#include <type_traits>
#include <unordered_set>
#include <regex>

#include <BRepTools.hxx>
#include <BRep_Builder.hxx>
#include <BRep_CurveRepresentation.hxx>
#include <BRep_TEdge.hxx>
#include <BRep_TFace.hxx>
#include <BRep_TVertex.hxx>
#include <BRep_PointRepresentation.hxx>
#include <BinTools_ShapeSet.hxx>
#include <TopLoc_Datum3D.hxx>
#include <TopoDS_Iterator.hxx>
#include <IFSelect_ReturnStatus.hxx>
#include <Message.hxx>
#include <Message_Messenger.hxx>
#include <Message_PrinterOStream.hxx>
#include <IGESControl_Reader.hxx>
#include <IGESCAFControl_Reader.hxx>
#include <Transfer_Binder.hxx>
#include <Transfer_TransientProcess.hxx>
#include <XSControl_TransferReader.hxx>
#include <XSControl_WorkSession.hxx>
#include <IGESControl_Writer.hxx>
#include <IGESData_GlobalSection.hxx>
#include <IGESData_IGESEntity.hxx>
#include <Interface_InterfaceModel.hxx>
#include <IGESData_IGESModel.hxx>
#include <IGESBasic_Name.hxx>
#include <IGESBasic_SingularSubfigure.hxx>
#include <IGESBasic_SubfigureDef.hxx>
#include <IGESGeom_TransformationMatrix.hxx>
#include <IGESGraph_Color.hxx>
#include <IGESSolid_EdgeList.hxx>
#include <IGESSolid_Face.hxx>
#include <IGESSolid_Loop.hxx>
#include <IGESSolid_ManifoldSolid.hxx>
#include <IGESSolid_Shell.hxx>
#include <IGESSolid_VertexList.hxx>
#include <TransferBRep.hxx>
#include <TransferBRep_ShapeMapper.hxx>
#include <Transfer_FinderProcess.hxx>
#include <TCollection_HAsciiString.hxx>
#include <ctime>
#include <Quantity_Color.hxx>
#include <BOPAlgo_Builder.hxx>
#include <BOPTools_AlgoTools.hxx>
#include <BOPTools_AlgoTools2D.hxx>
#include <BRepTools_History.hxx>
#include <IntTools_Context.hxx>
#include <BRepBndLib.hxx>
#include <BRepGProp.hxx>
#include <GProp_GProps.hxx>
#include <GeomAPI_ProjectPointOnCurve.hxx>
#include <STEPCAFControl_Reader.hxx>
#include <chrono>
#include <cstdlib>
#include <DESTEP_Parameters.hxx>
#include <STEPCAFControl_Writer.hxx>
#include <STEPControl_Reader.hxx>
#include <StepShape_ManifoldSolidBrep.hxx>
#include <STEPControl_Writer.hxx>
#include <TDF_Label.hxx>
#include <TDataStd_Name.hxx>
#include <TDocStd_Document.hxx>
#include <TopoDS_Compound.hxx>
#include <TopoDS_Iterator.hxx>
#include <XCAFApp_Application.hxx>
#include <XCAFDoc_ColorTool.hxx>
#include <XCAFDoc_DocumentTool.hxx>
#include <XCAFDoc_ShapeTool.hxx>
#include <XCAFDoc_DimTolTool.hxx>
#include <XCAFDoc_Dimension.hxx>
#include <XCAFDoc_Datum.hxx>
#include <XCAFDimTolObjects_DimensionObject.hxx>
#include <XCAFDimTolObjects_DatumObject.hxx>
#include <TCollection_HAsciiString.hxx>
#include <gp_Trsf.hxx>
#include <gp_Vec2d.hxx>

#include <fstream>
#include <sstream>

namespace noshape {

namespace {

// Data exchange uses process-wide static parameters and a singleton XCAF
// application; serialize it.
std::mutex& xde_mutex()
{
  static std::mutex m;
  return m;
}

// OCCT data exchange prints progress/statistics to stdout through the default
// messenger; a library must not write to stdout, so remove its printers once.
void quiet_messenger()
{
  static std::once_flag once;
  const LockedSection locked_section_59;
  std::call_once(once, []() {
    const occ::handle<Message_Messenger>& m = Message::DefaultMessenger();
    if (!m.IsNull())
      m->RemovePrinters(STANDARD_TYPE(Message_PrinterOStream));
  });
}

std::string path_str(rust::Str p) { return std::string(p.data(), p.size()); }

// A name as UTF-8. A file's byte 0x80-0x9F (no Latin-1 character) is Windows-1252's, as live reads it
// (asm-tvc-mount's servo "Pe\x87a" is "Pe‡a"); the rest are Unicode (a byte above 0x7F was a raw 0x87 and failed
// the whole import as not UTF-8).
std::string utf8_name(const TCollection_ExtendedString& es)
{
  static const char32_t cp1252[32] = {0x20AC, 0xFFFD, 0x201A, 0x0192, 0x201E, 0x2026, 0x2020, 0x2021, 0x02C6, 0x2030, 0x0160,
                                      0x2039, 0x0152, 0xFFFD, 0x017D, 0xFFFD, 0xFFFD, 0x2018, 0x2019, 0x201C, 0x201D, 0x2022,
                                      0x2013, 0x2014, 0x02DC, 0x2122, 0x0161, 0x203A, 0x0153, 0xFFFD, 0x017E, 0x0178};
  std::string out;
  const int   n = es.Length();
  for (int i = 1; i <= n; ++i)
  {
    char32_t c = es.Value(i);
    if (c >= 0xD800 && c < 0xDC00 && i < n && es.Value(i + 1) >= 0xDC00 && es.Value(i + 1) < 0xE000)
      c = 0x10000 + ((c - 0xD800) << 10) + (char32_t(es.Value(++i)) - 0xDC00);
    else if (c >= 0xD800 && c < 0xE000)
      c = 0xFFFD;
    else if (c >= 0x80 && c < 0xA0)
      c = cp1252[c - 0x80];
    if (c < 0x80)
      out += char(c);
    else if (c < 0x800)
    {
      out += char(0xC0 | (c >> 6));
      out += char(0x80 | (c & 0x3F));
    }
    else if (c < 0x10000)
    {
      out += char(0xE0 | (c >> 12));
      out += char(0x80 | ((c >> 6) & 0x3F));
      out += char(0x80 | (c & 0x3F));
    }
    else
    {
      out += char(0xF0 | (c >> 18));
      out += char(0x80 | ((c >> 12) & 0x3F));
      out += char(0x80 | ((c >> 6) & 0x3F));
      out += char(0x80 | (c & 0x3F));
    }
  }
  return out;
}

std::string label_name(const TDF_Label& l)
{
  occ::handle<TDataStd_Name> n;
  if (!l.FindAttribute(TDataStd_Name::GetID(), n))
    return std::string();
  return utf8_name(n->Get());
}

// A label's own name: none when XDE made one up, for an unnamed instance (its link, "=>[0:1:1:2]") or an unnamed shape
// (its type, "SOLID"), so the part is named by its product, as live (asm-corexy's Pulley_GT2-6mm-20T_bore_5_001: FreeCAD's
// three solids of one product).
std::string own_name(const TDF_Label& l)
{
  std::string n = label_name(l);
  for (const char* t : {"COMPOUND", "COMPSOLID", "SOLID", "SHELL", "FACE", "WIRE", "EDGE", "VERTEX", "SHAPE"})
    if (n == t)
      return std::string();
  return n.rfind("=>[", 0) == 0 ? std::string() : n;
}

bool label_color(const occ::handle<XCAFDoc_ColorTool>& ct, const TDF_Label& l,
                 const TopoDS_Shape& s, Quantity_Color& c)
{
  if (ct->GetColor(l, XCAFDoc_ColorSurf, c) || ct->GetColor(l, XCAFDoc_ColorGen, c))
    return true;
  if (!s.IsNull() && (ct->GetColor(s, XCAFDoc_ColorSurf, c) || ct->GetColor(s, XCAFDoc_ColorGen, c)))
    return true;
  return false;
}

struct Leaf
{
  TopoDS_Shape   shape;
  std::string    name;
  bool           hasColor = false;
  Quantity_Color color;
  // Faces with their own colour (TopExp::MapShapes order).
  std::vector<std::pair<int, Quantity_Color>> faceColors;
  // Solids with their own colour (TopExp_Explorer order): their parts' colours.
  std::vector<std::pair<int, Quantity_Color>> solidColors;
};

// The faces and solids of `s` with a colour of their own, from its label's sub-shape labels. A solid's colour (on
// the solid or its shell: a STEP MANIFOLD_SOLID_BREP's style) is its part's, never its faces' (live: a part
// appearance; Mac-mini-2024.step's two solids under one product had every face coloured, so a part appearance set
// later changed nothing, psui P0 11-23); a face's own style is its face appearance. (Looking each face up by shape
// searched the whole document: quadratic in the parts, 2.9 s of 4.3 s for 2000.)
void sub_colors(const occ::handle<XCAFDoc_ColorTool>& ct, const TDF_Label& ref, const TopoDS_Shape& s, Leaf& leaf)
{
  ShapeIMap faces;
  TopExp::MapShapes(s, TopAbs_FACE, faces);
  std::vector<TopoDS_Shape> solid_order;
  for (TopExp_Explorer e(s, TopAbs_SOLID); e.More(); e.Next())
    solid_order.push_back(e.Current());
  // A shell's solid (its colour is the solid's).
  ShapeAncMap shell_solids;
  TopExp::MapShapesAndAncestors(s, TopAbs_SHELL, TopAbs_SOLID, shell_solids);
  NCollection_Sequence<TDF_Label> subs;
  XCAFDoc_ShapeTool::GetSubShapes(ref, subs);
  std::vector<std::pair<int, Quantity_Color>> found, solid_found;
  const auto solid_index = [&](const TopoDS_Shape& so) {
    for (size_t k = 0; k < solid_order.size(); ++k)
      if (solid_order[k].IsSame(so))
        return (int)k;
    return -1;
  };
  for (int k = 1; k <= subs.Length(); ++k)
  {
    Quantity_Color fc;
    if (!(ct->GetColor(subs(k), XCAFDoc_ColorSurf, fc) || ct->GetColor(subs(k), XCAFDoc_ColorGen, fc)))
      continue;
    const TopoDS_Shape sub = XCAFDoc_ShapeTool::GetShape(subs(k));
    std::vector<int>   of_solids;
    for (TopExp_Explorer e(sub, TopAbs_SOLID); e.More(); e.Next())
      of_solids.push_back(solid_index(e.Current()));
    if (sub.ShapeType() == TopAbs_SHELL && shell_solids.Contains(sub))
      for (NCollection_List<TopoDS_Shape>::Iterator it(shell_solids.FindFromKey(sub)); it.More(); it.Next())
        of_solids.push_back(solid_index(it.Value()));
    if (!of_solids.empty())
    {
      for (int so : of_solids)
        if (so >= 0)
          solid_found.emplace_back(so, fc);
      continue;
    }
    // A sub-shape label holds one face or several (a compound of faces, a sheet's shell).
    for (TopExp_Explorer e(sub, TopAbs_FACE); e.More(); e.Next())
    {
      const int i = faces.FindIndex(e.Current());
      if (i > 0)
        found.emplace_back(i - 1, fc);
    }
  }
  const auto first_each = [](std::vector<std::pair<int, Quantity_Color>>& v) {
    std::stable_sort(v.begin(), v.end(), [](const auto& x, const auto& y) { return x.first < y.first; });
    v.erase(std::unique(v.begin(), v.end(), [](const auto& x, const auto& y) { return x.first == y.first; }), v.end());
  };
  first_each(found);
  first_each(solid_found);
  leaf.faceColors  = std::move(found);
  leaf.solidColors = std::move(solid_found);
}

void collect(const occ::handle<XCAFDoc_ShapeTool>& st, const occ::handle<XCAFDoc_ColorTool>& ct,
             const TDF_Label& label, const TopLoc_Location& loc, const std::string& inheritedName,
             bool inheritedHasColor, const Quantity_Color& inheritedColor, std::vector<Leaf>& out,
             int depth)
{
  if (depth > 64)
    return;
  TDF_Label ref = label;
  TopLoc_Location here = loc;
  if (XCAFDoc_ShapeTool::IsReference(label))
  {
    XCAFDoc_ShapeTool::GetReferredShape(label, ref);
    here = loc * XCAFDoc_ShapeTool::GetLocation(label);
  }
  std::string name = own_name(label);
  if (name.empty())
    name = own_name(ref);
  if (name.empty())
    name = inheritedName;
  Quantity_Color c        = inheritedColor;
  bool           hasColor = inheritedHasColor;
  {
    Quantity_Color c2;
    if (label_color(ct, label, TopoDS_Shape(), c2) || label_color(ct, ref, TopoDS_Shape(), c2))
    {
      c        = c2;
      hasColor = true;
    }
  }
  if (XCAFDoc_ShapeTool::IsAssembly(ref))
  {
    NCollection_Sequence<TDF_Label> comps;
    XCAFDoc_ShapeTool::GetComponents(ref, comps, false);
    for (int i = 1; i <= comps.Length(); ++i)
      collect(st, ct, comps(i), here, name, hasColor, c, out, depth + 1);
    return;
  }
  TopoDS_Shape s = XCAFDoc_ShapeTool::GetShape(ref);
  if (s.IsNull())
    return;
  Leaf leaf;
  leaf.shape = here.IsIdentity() ? s : s.Moved(here);
  leaf.name  = name;
  // The part's own label (`ref`) is its shape's label: no search by shape
  // (that walks every shape of the document, per part).
  Quantity_Color c3;
  if (label_color(ct, ref, TopoDS_Shape(), c3))
  {
    c        = c3;
    hasColor = true;
  }
  leaf.hasColor = hasColor;
  leaf.color    = c;
  // Face colours sit on the prototype's sub-shape labels; a placed copy
  // keeps their order.
  sub_colors(ct, ref, s, leaf);
  out.push_back(leaf);
}

// The largest distance between an edge and its pcurve on `f` (sampled).
double pcurve_deviation(const TopoDS_Edge& e, const TopoDS_Face& f, int n = 64)
{
  double                          a, b;
  const occ::handle<Geom2d_Curve> pc = BRep_Tool::CurveOnSurface(e, f, a, b);
  if (pc.IsNull())
    return -1;
  const BRepAdaptor_Curve   c(e);
  const BRepAdaptor_Surface s(f, false);
  double                    m = 0;
  for (int k = 0; k <= n; ++k)
  {
    const double   t = a + (b - a) * k / n;
    const gp_Pnt2d q = pc->Value(t);
    m                = std::max(m, s.Value(q.X(), q.Y()).Distance(c.Value(t)));
  }
  return m;
}

// The B-spline pcurve moved onto the boundary iso of `S` it runs along (all
// its poles within a thousandth of the parameter range of it), or null.
occ::handle<Geom2d_Curve> snapped_to_iso(const occ::handle<Geom2d_Curve>& c, const occ::handle<Geom_Surface>& S)
{
  occ::handle<Geom2d_Curve> basis = c;
  while (auto tc = occ::down_cast<Geom2d_TrimmedCurve>(basis))
    basis = tc->BasisCurve();
  const auto bs = occ::down_cast<Geom2d_BSplineCurve>(basis);
  if (bs.IsNull())
    return {};
  double u0, u1, v0, v1;
  S->Bounds(u0, u1, v0, v1);
  for (int axis = 0; axis < 2; ++axis)
    for (const double iso : axis ? std::array<double, 2>{v0, v1} : std::array<double, 2>{u0, u1})
    {
      if (Precision::IsInfinite(iso))
        continue;
      const double eps      = 1e-3 * (axis ? v1 - v0 : u1 - u0);
      bool         near_iso = true, already = true;
      for (int k = 1; k <= bs->NbPoles() && near_iso; ++k)
      {
        const double x = axis ? bs->Pole(k).Y() : bs->Pole(k).X();
        near_iso       = std::abs(x - iso) < eps;
        already        = already && x == iso;
      }
      if (!near_iso || already)
        continue;
      const auto out = occ::down_cast<Geom2d_BSplineCurve>(bs->Copy());
      for (int k = 1; k <= out->NbPoles(); ++k)
      {
        gp_Pnt2d p = out->Pole(k);
        if (axis)
          p.SetY(iso);
        else
          p.SetX(iso);
        out->SetPole(k, p);
      }
      return occ::handle<Geom2d_Curve>(out);
    }
  return {};
}

// The edge's curve on a cylinder, cone, sphere or torus through its 3D curve's points' parameters (closed form), at the
// 3D curve's own parameters: the edge's curves on its other faces still agree with it point for point. Starting in
// the period of `from` (its old curve's start). Null when it can't be interpolated.
occ::handle<Geom2d_Curve> elementary_pcurve(const TopoDS_Edge& e, const BRepAdaptor_Surface& s, const gp_Pnt2d& from)
{
  const BRepAdaptor_Curve c(e);
  const double            a = c.FirstParameter(), b = c.LastParameter();
  const int               n = c.GetType() == GeomAbs_BSplineCurve ? std::clamp(4 * c.NbPoles() + 1, 65, 801) : 65;
  occ::handle<NCollection_HArray1<gp_Pnt2d>> uv = new NCollection_HArray1<gp_Pnt2d>(1, n);
  occ::handle<NCollection_HArray1<double>>   ts = new NCollection_HArray1<double>(1, n);
  gp_Pnt2d                                   last = from;
  for (int k = 0; k < n; ++k)
  {
    const double t = a + (b - a) * k / (n - 1);
    const gp_Pnt q = c.Value(t);
    double       u = 0, v = 0;
    switch (s.GetType())
    {
      case GeomAbs_Cylinder: ElSLib::Parameters(s.Cylinder(), q, u, v); break;
      case GeomAbs_Cone: ElSLib::Parameters(s.Cone(), q, u, v); break;
      case GeomAbs_Sphere: ElSLib::Parameters(s.Sphere(), q, u, v); break;
      case GeomAbs_Torus: ElSLib::Parameters(s.Torus(), q, u, v); break;
      default: return nullptr;
    }
    // (Unwrapped: each within half a period of the last.)
    if (s.IsUPeriodic())
      u += std::round((last.X() - u) / s.UPeriod()) * s.UPeriod();
    if (s.IsVPeriodic())
      v += std::round((last.Y() - v) / s.VPeriod()) * s.VPeriod();
    last.SetCoord(u, v);
    uv->SetValue(k + 1, last);
    ts->SetValue(k + 1, t);
  }
  try
  {
    Geom2dAPI_Interpolate in(uv, ts, false, 1e-12);
    in.Perform();
    return in.IsDone() ? occ::handle<Geom2d_Curve>(in.Curve()) : nullptr;
  }
  catch (const Standard_Failure&)
  {
    return nullptr;
  }
}

// A STEP file without p-curves (Onshape's own, ours): the reader projects each edge onto its face loosely, 3.6 µm
// off on cf-spur-gear's involute flanks (surfaces of extrusion), 7.6 µm on its chamfer cones (live's file: 2e-5 m
// uncertainty), and the faces bounded by them lose area (the 32-tooth gear -0.3 mm² and -0.7 mm², live's file
// -1.0). On curved faces an edge whose p-curve strays from it is projected again, a thousand times tighter; kept when
// twice as close.
void refine_freeform_pcurves(const std::vector<TopoDS_Shape>& shapes)
{
  ShapeIMap faces;
  for (const TopoDS_Shape& s : shapes)
    TopExp::MapShapes(s, TopAbs_FACE, faces);
  BRep_Builder B;
  for (int i = 1; i <= faces.Extent(); ++i)
  {
    const TopoDS_Face         f    = TopoDS::Face(faces(i).Oriented(TopAbs_FORWARD));
    const GeomAbs_SurfaceType type = BRepAdaptor_Surface(f, false).GetType();
    switch (type)
    {
      case GeomAbs_BSplineSurface:
      case GeomAbs_BezierSurface:
      case GeomAbs_SurfaceOfExtrusion:
      case GeomAbs_SurfaceOfRevolution:
      case GeomAbs_OffsetSurface:
      case GeomAbs_Cylinder:
      case GeomAbs_Cone:
      case GeomAbs_Sphere:
      case GeomAbs_Torus:
        break;
      default:
        continue;
    }
    TopLoc_Location                 loc;
    const occ::handle<Geom_Surface> S = BRep_Tool::Surface(f, loc);
    if (S.IsNull())
      continue;
    const bool analytic = type == GeomAbs_Cylinder || type == GeomAbs_Cone || type == GeomAbs_Sphere || type == GeomAbs_Torus;
    const bool round    = type == GeomAbs_Cylinder || type == GeomAbs_Cone;
    // (A small face: projecting onto NIST's healed cap screw's 1300-pole thread surfaces takes 0.15-0.25 s an edge
    // and brings nothing closer; the gear's surfaces have up to 155.)
    if (const auto bs = occ::down_cast<Geom_BSplineSurface>(S); !bs.IsNull() && bs->NbUPoles() * bs->NbVPoles() > 200)
      continue;
    for (TopExp_Explorer e(f, TopAbs_EDGE); e.More(); e.Next())
    {
      const TopoDS_Edge ed = TopoDS::Edge(e.Current());
      TopLoc_Location   cl;
      double            c0, c1;
      if (BRep_Tool::Degenerated(ed) || BRep_Tool::IsClosed(ed, f) || BRep_Tool::Curve(ed, cl, c0, c1).IsNull())
        continue;
      // (Lines and circles on a cylinder or cone are its isos, projected exactly; on an analytic face a few points
      // first: a filleted part's many tori.)
      if (const GeomAbs_CurveType ct = BRepAdaptor_Curve(ed).GetType(); round && (ct == GeomAbs_Line || ct == GeomAbs_Circle))
        continue;
      if (analytic && pcurve_deviation(ed, f, 4) < 1e-7)
        continue;
      // (Not a long spline: projecting NIST's healed cap screw's 848-pole thread edges again takes 0.1-0.3 s each and
      // doesn't bring them closer; the gear's involutes have 67 poles.)
      if (const auto bs = occ::down_cast<Geom_BSplineCurve>(BRep_Tool::Curve(ed, cl, c0, c1)); !bs.IsNull() && bs->NbPoles() > 200)
        continue;
      const double before = pcurve_deviation(ed, f);
      if (!(before > 1e-7))
        continue;
      double                          a, b;
      const occ::handle<Geom2d_Curve> old = BRep_Tool::CurveOnSurface(ed, f, a, b);
      bool                            better;
      if (analytic)
      {
        // (In closed form, not by OCCT's projection: the gear's 288 such edges in a few ms, not 0.15 s.)
        const occ::handle<Geom2d_Curve> pc = elementary_pcurve(ed, BRepAdaptor_Surface(f, false), old->Value(a));
        if (pc.IsNull())
          continue;
        B.UpdateEdge(ed, pc, S, loc, 0.);
        B.Range(ed, S, loc, c0, c1);
        better = pcurve_deviation(ed, f) < before / 2;
      }
      else
      {
        B.UpdateEdge(ed, occ::handle<Geom2d_Curve>(), S, loc, 0.);
        ShapeFix_Edge fx;
        better = fx.FixAddPCurve(ed, f, false, before / 1000) && pcurve_deviation(ed, f) < before / 2;
      }
      if (!better)
      {
        B.UpdateEdge(ed, old, S, loc, 0.);
        B.Range(ed, S, loc, a, b);
      }
    }
  }
}

namespace
{
bool is_closed_shell(const TopoDS_Shell& sh)
{
  NCollection_IndexedDataMap<TopoDS_Shape, NCollection_List<TopoDS_Shape>, TopTools_ShapeMapHasher> ef;
  TopExp::MapShapesAndAncestors(sh, TopAbs_EDGE, TopAbs_FACE, ef);
  bool closed = ef.Extent() > 0;
  for (int i = 1; i <= ef.Extent() && closed; ++i)
  {
    const TopoDS_Edge& ed = TopoDS::Edge(ef.FindKey(i));
    const int          n  = ef(i).Extent();
    closed = BRep_Tool::Degenerated(ed) || n == 2 || (n == 1 && BRep_Tool::IsClosed(ed, TopoDS::Face(ef(i).First())));
  }
  return closed;
}

// A part's open shells whose faces meet within 0.1 µm but don't share their edges (the NEMA 17 STEP's screws, a
// MANIFOLD_SOLID_BREP read as one open shell of 250 faces, or as one shell per face; live reads solids), sewn shut
// into one shell: the same faces in the same order (face colours go by index), or nothing when sewing leaves them
// open, in several shells, or changes the face count.
std::optional<TopoDS_Shell> sewn_shut(const TopoDS_Shape& open_shells)
{
  ShapeIMap faces;
  TopExp::MapShapes(open_shells, TopAbs_FACE, faces);
  BRepBuilderAPI_Sewing sew(1e-4); // mm (the reader's unit): 0.1 µm
  for (int i = 1; i <= faces.Extent(); ++i)
    sew.Add(faces(i));
  sew.Perform();
  TopoDS_Shell sewn;
  int          shells = 0;
  for (TopExp_Explorer e(sew.SewedShape(), TopAbs_SHELL); e.More(); e.Next(), ++shells)
    sewn = TopoDS::Shell(e.Current());
  ShapeIMap in_sewn;
  if (shells == 1)
    TopExp::MapShapes(sewn, TopAbs_FACE, in_sewn);
  if (shells != 1 || !BRep_Tool::IsClosed(sewn) || in_sewn.Extent() != faces.Extent())
    return std::nullopt;
  std::vector<TopoDS_Shape> oriented(in_sewn.Extent() + 1);
  for (TopExp_Explorer e(sewn, TopAbs_FACE); e.More(); e.Next())
    oriented[in_sewn.FindIndex(e.Current())] = e.Current();
  TopoDS_Shell out;
  BRep_Builder b;
  b.MakeShell(out);
  for (int i = 1; i <= faces.Extent(); ++i)
  {
    const int k = in_sewn.FindIndex(sew.IsModifiedSubShape(faces(i)) ? sew.ModifiedSubShape(faces(i)) : faces(i));
    if (k == 0)
      return std::nullopt;
    b.Add(out, oriented[k]);
  }
  out.Closed(true);
  BRepBuilderAPI_MakeSolid ms(out);
  if (!ms.IsDone())
    return std::nullopt;
  TopoDS_Solid so = ms.Solid();
  BRepLib::OrientClosedSolid(so);
  if (!BRepCheck_Analyzer(so).IsValid())
    return std::nullopt;
  return out;
}
} // namespace

// A surface model's closed shells as solids (a FreeCAD STEP: SHELL_BASED_SURFACE_MODEL of one CLOSED_SHELL, no
// MANIFOLD_SOLID_BREP; live reads it as a solid part: asm-infento-subs' shaft, lever, halfClutch): each shell outside a
// solid whose every edge bounds two of its faces (or is a seam or degenerate), made a solid facing out. Open shells
// stay surfaces unless they sew shut (`sew`: once their pcurves are fixed); the faces and their order (and colours) stay. A shape of mesh faces (a tessellated shell: Onshape's
// STEP of a mesh part) is made a mesh body as the mesh import makes it.
void solids_from_closed_shells(std::vector<TopoDS_Shape>& shapes, bool sew)
{
  for (TopoDS_Shape& s : shapes)
  {
    if (s.IsNull())
      continue;
    if (has_mesh_faces(s))
    {
      if (!sew)
        s = mesh_rebodied(s);
      continue;
    }
    ShapeIMap in_solid;
    for (TopExp_Explorer e(s, TopAbs_SOLID); e.More(); e.Next())
      TopExp::MapShapes(e.Current(), TopAbs_SHELL, in_solid);
    const occ::handle<BRepTools_ReShape> rs  = new BRepTools_ReShape;
    bool                                 any = false;
    std::vector<TopoDS_Shell>            open;
    for (TopExp_Explorer e(s, TopAbs_SHELL); e.More(); e.Next())
    {
      const TopoDS_Shell sh = TopoDS::Shell(e.Current());
      if (in_solid.Contains(sh) || rs->IsRecorded(sh))
        continue;
      try
      {
        if (!is_closed_shell(sh))
        {
          open.push_back(sh);
          continue;
        }
        ShapeFix_Solid     fix;
        const TopoDS_Solid so = fix.SolidFromShell(sh);
        if (so.IsNull())
          continue;
        rs->Replace(sh, so);
        any = true;
      }
      catch (const Standard_Failure&)
      {
      }
    }
    if (sew && !open.empty())
    {
      try
      {
        TopoDS_Compound all;
        BRep_Builder    b;
        b.MakeCompound(all);
        for (const TopoDS_Shell& sh : open)
          b.Add(all, sh);
        const std::optional<TopoDS_Shell> shut = sewn_shut(all);
        ShapeFix_Solid                    fix;
        const TopoDS_Solid                so = shut ? fix.SolidFromShell(*shut) : TopoDS_Solid();
        if (!so.IsNull())
        {
          rs->Replace(open[0], so);
          for (size_t i = 1; i < open.size(); ++i)
            rs->Remove(open[i]);
          any = true;
        }
      }
      catch (const Standard_Failure&)
      {
      }
    }
    if (any)
      s = rs->Apply(s);
  }
}

// STEP files carry no pcurves for most edges and OCCT's projection goes
// wrong next to a surface's pole: on I1's blends (rational B-spline
// patches that close to a point at one u) the edges along v = 0 / 1 got
// pcurves drifting to v = 0.9958 towards the pole, the pole's degenerate
// edge followed, and each face lost a sliver (13.18188 mm² of live's
// 13.20006). On faces with a degenerate edge, the edges meeting it are
// projected again when they're off, moved onto the boundary iso they run
// along, and the degenerate edges then span their neighbours' ends.
void fix_pole_pcurves(const std::vector<TopoDS_Shape>& shapes)
{
  ShapeIMap faces;
  for (const TopoDS_Shape& s : shapes)
    TopExp::MapShapes(s, TopAbs_FACE, faces);
  BRep_Builder B;
  for (int i = 1; i <= faces.Extent(); ++i)
  {
    const TopoDS_Face f = TopoDS::Face(faces(i).Oriented(TopAbs_FORWARD));
    ShapeIMap         poles;
    for (TopExp_Explorer e(f, TopAbs_EDGE); e.More(); e.Next())
      if (BRep_Tool::Degenerated(TopoDS::Edge(e.Current())))
        poles.Add(TopExp::FirstVertex(TopoDS::Edge(e.Current())));
    if (poles.IsEmpty())
      continue;
    TopLoc_Location                 loc;
    const occ::handle<Geom_Surface> S = BRep_Tool::Surface(f, loc);
    if (S.IsNull())
      continue;
    bool changed = false;
    for (TopExp_Explorer e(f, TopAbs_EDGE); e.More(); e.Next())
    {
      const TopoDS_Edge ed = TopoDS::Edge(e.Current());
      TopLoc_Location cl;
      double          c0, c1;
      if (BRep_Tool::Degenerated(ed) || BRep_Tool::IsClosed(ed, f) || BRep_Tool::Curve(ed, cl, c0, c1).IsNull())
        continue;
      if (!poles.Contains(TopExp::FirstVertex(ed)) && !poles.Contains(TopExp::LastVertex(ed)))
        continue;
      double                          a, b;
      const occ::handle<Geom2d_Curve> old = BRep_Tool::CurveOnSurface(ed, f, a, b);
      if (old.IsNull())
        continue;
      const auto put = [&](const occ::handle<Geom2d_Curve>& c, double first, double last) {
        B.UpdateEdge(ed, c, S, loc, 0.);
        B.Range(ed, S, loc, first, last);
      };
      const double before = pcurve_deviation(ed, f);
      if (before > 1e-5)
      {
        B.UpdateEdge(ed, occ::handle<Geom2d_Curve>(), S, loc, 0.);
        ShapeFix_Edge fx;
        if (!fx.FixAddPCurve(ed, f, false, 1e-7) || !(pcurve_deviation(ed, f) < before / 2))
          put(old, a, b);
      }
      double                          a2, b2;
      const occ::handle<Geom2d_Curve> c    = BRep_Tool::CurveOnSurface(ed, f, a2, b2);
      const double                    good = pcurve_deviation(ed, f);
      if (const occ::handle<Geom2d_Curve> iso = snapped_to_iso(c, S))
      {
        put(iso, a2, b2);
        if (!(pcurve_deviation(ed, f) < std::max(2 * good, 1e-6)))
          put(c, a2, b2);
      }
      double a3, b3;
      if (BRep_Tool::CurveOnSurface(ed, f, a3, b3) == old)
        continue;
      changed = true;
      // Tolerances only grow: the pcurve on the edge's other face may need
      // the old one.
      const double tol = 1.1 * pcurve_deviation(ed, f);
      if (tol > BRep_Tool::Tolerance(ed))
      {
        B.UpdateEdge(ed, tol);
        for (TopoDS_Iterator v(ed); v.More(); v.Next())
          B.UpdateVertex(TopoDS::Vertex(v.Value()), tol);
      }
    }
    if (!changed)
      continue;
    std::vector<gp_Pnt2d> ends; // the other edges' (u, v) at a pole
    for (TopExp_Explorer e(f, TopAbs_EDGE); e.More(); e.Next())
    {
      const TopoDS_Edge& ed = TopoDS::Edge(e.Current());
      double             a, b;
      const occ::handle<Geom2d_Curve> c = BRep_Tool::Degenerated(ed) ? nullptr : BRep_Tool::CurveOnSurface(ed, f, a, b);
      if (c.IsNull())
        continue;
      if (poles.Contains(TopExp::FirstVertex(ed)))
        ends.push_back(c->Value(a));
      if (poles.Contains(TopExp::LastVertex(ed)))
        ends.push_back(c->Value(b));
    }
    const auto nearest = [&](const gp_Pnt2d& p) {
      gp_Pnt2d best = ends.front();
      for (const gp_Pnt2d& q : ends)
        if (q.SquareDistance(p) < best.SquareDistance(p))
          best = q;
      return best;
    };
    for (TopExp_Explorer e(f, TopAbs_EDGE); e.More(); e.Next())
    {
      const TopoDS_Edge& d = TopoDS::Edge(e.Current());
      double             a, b;
      const occ::handle<Geom2d_Curve> c = BRep_Tool::Degenerated(d) ? BRep_Tool::CurveOnSurface(d, f, a, b) : nullptr;
      if (c.IsNull() || ends.empty())
        continue;
      const gp_Pnt2d p = nearest(c->Value(a)), q = nearest(c->Value(b));
      if (p.Distance(q) < 1e-12)
        continue;
      B.UpdateEdge(d, new Geom2d_Line(p, gp_Dir2d(gp_Vec2d(p, q))), f, BRep_Tool::Tolerance(d));
      B.Range(d, 0, p.Distance(q));
    }
  }
}

// Where a face's loops touch: the vertices of one loop lying inside an edge of another. Only touches that close a
// ring (two loops touching twice, or loops touching around a cycle, shared vertices counted) can split the face into
// more than one area; empty otherwise, or when a loop's vertex lies on another's without being shared (an unsewn
// face, left as it is).
std::vector<gp_Pnt> loop_touch_points(const TopoDS_Face& f)
{
  std::vector<TopoDS_Shape> ws;
  for (TopExp_Explorer w(f, TopAbs_WIRE); w.More(); w.Next())
    ws.push_back(w.Current());
  if (ws.size() < 2)
    return {};
  std::vector<ShapeIMap> vs(ws.size());
  double tv_max = 0;
  for (size_t i = 0; i < ws.size(); ++i)
  {
    TopExp::MapShapes(ws[i], TopAbs_VERTEX, vs[i]);
    for (int k = 1; k <= vs[i].Extent(); ++k)
      tv_max = std::max(tv_max, BRep_Tool::Tolerance(TopoDS::Vertex(vs[i](k))));
  }
  struct BoxedEdge
  {
    TopoDS_Edge e;
    Bnd_Box     box;
  };
  std::vector<std::vector<BoxedEdge>> edges(ws.size());
  std::vector<Bnd_Box>                wire_boxes(ws.size());
  for (size_t i = 0; i < ws.size(); ++i)
    for (TopExp_Explorer x(ws[i], TopAbs_EDGE); x.More(); x.Next())
    {
      const TopoDS_Edge e = TopoDS::Edge(x.Current());
      if (BRep_Tool::Degenerated(e))
        continue;
      Bnd_Box box;
      BRepBndLib::Add(e, box);
      box.Enlarge(BRep_Tool::Tolerance(e) + tv_max);
      wire_boxes[i].Add(box);
      edges[i].push_back({e, box});
    }
  std::vector<size_t> root(ws.size());
  std::iota(root.begin(), root.end(), 0);
  const auto find = [&](size_t a) {
    while (root[a] != a)
      a = root[a] = root[root[a]];
    return a;
  };
  bool       ring  = false;
  const auto touch = [&](size_t a, size_t b) {
    const size_t ra = find(a), rb = find(b);
    ring            = ring || ra == rb;
    root[ra]        = rb;
  };
  std::vector<gp_Pnt> points;
  for (size_t i = 0; i < ws.size(); ++i)
    for (size_t j = 0; j < ws.size(); ++j)
    {
      if (i == j || wire_boxes[i].IsOut(wire_boxes[j]))
        continue;
      for (int k = 1; k <= vs[j].Extent(); ++k)
      {
        const TopoDS_Vertex v = TopoDS::Vertex(vs[j](k));
        if (vs[i].Contains(v))
        {
          if (i < j)
            touch(i, j);
          continue;
        }
        const gp_Pnt p = BRep_Tool::Pnt(v);
        if (wire_boxes[i].IsOut(p))
          continue;
        for (const BoxedEdge& be : edges[i])
        {
          if (be.box.IsOut(p))
            continue;
          const double                  tol = BRep_Tool::Tolerance(v) + BRep_Tool::Tolerance(be.e);
          double                        c0, c1;
          const occ::handle<Geom_Curve> c = BRep_Tool::Curve(be.e, c0, c1);
          if (c.IsNull())
            continue;
          GeomAPI_ProjectPointOnCurve pj(p, c, c0, c1);
          if (pj.NbPoints() == 0 || pj.LowerDistance() > tol)
            continue;
          if (c->Value(c0).Distance(p) <= tol || c->Value(c1).Distance(p) <= tol)
            return {};
          touch(i, j);
          points.push_back(p);
          break;
        }
      }
    }
  if (!ring)
    return {};
  return points;
}

} // namespace

// ---------------------------------------------------------------- BREP

void write_brep_file(const OcShape& s, rust::Str path)
{
  require_non_null(s.shape, "shape");
  const LockedSection locked_section_171;
  std::lock_guard<std::shared_mutex> lock(mesh_mutex());
  if (!BRepTools::Write(s.shape, path_str(path).c_str(), false, false,
                        TopTools_FormatVersion_CURRENT))
    fail_io("could not write BREP file " + path_str(path));
}

std::unique_ptr<OcShape> read_brep_file(rust::Str path)
{
  TopoDS_Shape s;
  BRep_Builder b;
  if (!BRepTools::Read(s, path_str(path).c_str(), b) || s.IsNull())
    fail_io("could not read BREP file " + path_str(path));
  return wrap(s);
}

rust::Vec<uint8_t> brep_to_bytes(const OcShape& s)
{
  require_non_null(s.shape, "shape");
  std::ostringstream os;
  {
    const LockedSection locked_section_191;
    std::lock_guard<std::shared_mutex> lock(mesh_mutex());
    BRepTools::Write(s.shape, os, false, false, TopTools_FormatVersion_CURRENT);
  }
  const std::string  str = os.str();
  rust::Vec<uint8_t> v;
  v.reserve(str.size());
  for (char c : str)
    v.push_back(static_cast<uint8_t>(c));
  return v;
}

std::unique_ptr<OcShape> brep_from_bytes(rust::Slice<const uint8_t> bytes)
{
  std::string        str(reinterpret_cast<const char*>(bytes.data()), bytes.size());
  std::istringstream is(str);
  TopoDS_Shape       s;
  BRep_Builder       b;
  BRepTools::Read(s, is, b);
  if (s.IsNull())
    fail_io("could not parse BREP data");
  return wrap(s);
}

namespace
{
constexpr std::string_view KEPT_MARKS = "NSKEPT01";

ShapeIMap all_edges(const std::vector<TopoDS_Shape>& shapes)
{
  ShapeIMap edges;
  for (const TopoDS_Shape& s : shapes)
    TopExp::MapShapes(s, TopAbs_EDGE, edges);
  return edges;
}

// The edges' kept marks, which BinTools leaves out, after its bytes: one byte an edge (MapShapes order), then the word.
// (Reopened from the kept results, c2-hunting-knife's lofted handle had lost the vertices at its guides' ends.)
std::string kept_marks(const std::vector<TopoDS_Shape>& shapes)
{
  const ShapeIMap edges = all_edges(shapes);
  std::string marks;
  for (int i = 1; i <= edges.Extent(); ++i)
    marks.push_back(static_cast<char>((kept_edge(edges(i)) ? 1 : 0) | (kept_ends(edges(i)) ? 2 : 0)));
  if (marks.find_first_not_of('\0') == std::string::npos)
    return {};
  return marks.append(KEPT_MARKS);
}

// (The bytes before them.)
std::string_view read_kept_marks(const std::vector<TopoDS_Shape>& shapes, std::string_view bytes)
{
  if (bytes.size() < KEPT_MARKS.size() || bytes.substr(bytes.size() - KEPT_MARKS.size()) != KEPT_MARKS)
    return bytes;
  bytes.remove_suffix(KEPT_MARKS.size());
  const ShapeIMap edges = all_edges(shapes);
  const auto      n = static_cast<size_t>(edges.Extent());
  if (bytes.size() < n)
    return bytes;
  const std::string_view marks = bytes.substr(bytes.size() - n);
  for (size_t i = 0; i < n; ++i)
  {
    if (marks[i] & 1)
      mark_kept_edge(edges(static_cast<int>(i) + 1));
    if (marks[i] & 2)
      mark_kept_ends(edges(static_cast<int>(i) + 1));
  }
  return bytes.substr(0, bytes.size() - n);
}

constexpr std::string_view EXACT_NUMBERS = "NSEXACT1";

// gp_Trsf as it lies in memory: its form and its matrix have no setters of their own.
struct TrsfParts
{
  double                scale;
  int                   form;
  int                   unused;
  std::array<double, 9> matrix;
  std::array<double, 3> shift;
};
static_assert(sizeof(TrsfParts) == sizeof(gp_Trsf) && std::is_trivially_copyable_v<gp_Trsf>);

// What BinTools computes anew as it reads: every direction (made one long again), a system's other axes from two of
// them, and a location's transformation. The last digits come out otherwise, and what is built on them drifts. Goes
// over those numbers in the same order for a shape and for what was read of it: writing notes the ones reading would
// change, reading puts those back.
class ExactNumbers
{
public:
  ExactNumbers() = default;
  explicit ExactNumbers(std::string_view noted)
      : reading(true),
        in(noted)
  {
  }

  void shape(const TopoDS_Shape& s)
  {
    location(s.Location());
    if (!shapes.insert(s.TShape().get()).second)
      return;
    if (s.ShapeType() == TopAbs_FACE)
      face(*static_cast<const BRep_TFace*>(s.TShape().get()));
    else if (s.ShapeType() == TopAbs_EDGE)
      edge(*static_cast<const BRep_TEdge*>(s.TShape().get()));
    else if (s.ShapeType() == TopAbs_VERTEX)
      vertex(*static_cast<const BRep_TVertex*>(s.TShape().get()));
    for (TopoDS_Iterator it(s, false, false); it.More(); it.Next())
      shape(it.Value());
  }

  // The notes, with how many numbers were gone over and how long they are; none when reading changes nothing.
  std::string notes() const
  {
    if (out.empty())
      return {};
    std::string all = out;
    append(all, count);
    append(all, static_cast<uint64_t>(all.size()));
    return all.append(EXACT_NUMBERS);
  }

  uint64_t gone_over() const { return count; }
  bool     all_used() const { return in.empty(); }

private:
  bool                            reading = false;
  std::string_view                in;
  std::string                     out;
  uint64_t                        count = 0;
  std::unordered_set<const void*> shapes, geometry, datums;

  template <class T>
  static void append(std::string& to, const T& value)
  {
    static_assert(std::is_trivially_copyable_v<T>);
    to.append(reinterpret_cast<const char*>(&value), sizeof(T));
  }

  // One value: `as_read` gives what reading makes of it, `put` takes the exact one.
  template <class T, class AsRead, class Put>
  void value(const T& v, AsRead as_read, Put put)
  {
    const uint64_t at = count++;
    if (!reading)
    {
      const T read = as_read();
      if (std::memcmp(&v, &read, sizeof(T)) == 0)
        return;
      append(out, at);
      append(out, v);
      return;
    }
    if (in.size() < sizeof(at) + sizeof(T) || std::memcmp(in.data(), &at, sizeof(at)) != 0)
      return;
    T exact = v;
    std::memcpy(static_cast<void*>(&exact), in.data() + sizeof(at), sizeof(T));
    in.remove_prefix(sizeof(at) + sizeof(T));
    put(exact);
  }

  static gp_Dir read_again(const gp_Dir& d)
  {
    gp_Dir r(gp_Dir::D::X);
    r.SetCoord(d.X(), d.Y(), d.Z());
    return r;
  }

  static gp_Dir2d read_again(const gp_Dir2d& d)
  {
    gp_Dir2d r(gp_Dir2d::D::X);
    r.SetCoord(d.X(), d.Y());
    return r;
  }

  static gp_Ax3 read_again(const gp_Ax3& a)
  {
    const gp_Dir z = read_again(a.Direction()), x = read_again(a.XDirection()), y = read_again(a.YDirection());
    gp_Ax3       r(a.Location(), z, x);
    if (y.DotCross(z, x) < 0)
      r.YReverse();
    return r;
  }

  static gp_Ax2 read_again(const gp_Ax2& a)
  {
    return gp_Ax2(a.Location(), read_again(a.Direction()), read_again(a.XDirection()));
  }

  static gp_Ax22d read_again(const gp_Ax22d& a)
  {
    return gp_Ax22d(a.Location(), read_again(a.XDirection()), read_again(a.YDirection()));
  }

  static TrsfParts parts(const gp_Trsf& t)
  {
    TrsfParts p;
    std::memcpy(&p, &t, sizeof(p));
    p.unused = 0;
    return p;
  }

  static gp_Trsf read_again(const gp_Trsf& t)
  {
    gp_Trsf r;
    r.SetValues(t.Value(1, 1), t.Value(1, 2), t.Value(1, 3), t.Value(1, 4), t.Value(2, 1), t.Value(2, 2), t.Value(2, 3),
                t.Value(2, 4), t.Value(3, 1), t.Value(3, 2), t.Value(3, 3), t.Value(3, 4));
    return r;
  }

  template <class T, class Put>
  void axes(const T& v, Put put)
  {
    value(v, [&] { return read_again(v); }, put);
  }

  void location(const TopLoc_Location& l)
  {
    if (l.IsIdentity())
      return;
    location(l.NextLocation());
    const occ::handle<TopLoc_Datum3D>& datum = l.FirstDatum();
    if (datums.insert(datum.get()).second)
      value(
        parts(datum->Trsf()),
        [&] { return parts(read_again(datum->Trsf())); },
        [&](const TrsfParts& exact) { set(datum->Trsf(), exact); });
    if (!reading)
      return;
    // A location keeps the product of its chain from here on.
    gp_Trsf product = datum->Trsf().Powered(l.FirstPower());
    if (!l.NextLocation().IsIdentity())
      product.PreMultiply(l.NextLocation().Transformation());
    set(l.Transformation(), parts(product));
  }

  // (Of what was just read, which nothing else holds yet.)
  static void set(const gp_Trsf& t, const TrsfParts& exact)
  {
    std::memcpy(static_cast<void*>(const_cast<gp_Trsf*>(&t)), &exact, sizeof(exact));
  }

  void face(const BRep_TFace& f)
  {
    location(f.Location());
    top(f.Surface());
  }

  void edge(const BRep_TEdge& e)
  {
    for (NCollection_List<occ::handle<BRep_CurveRepresentation>>::Iterator it(e.Curves()); it.More(); it.Next())
    {
      const occ::handle<BRep_CurveRepresentation>& c = it.Value();
      if (c->IsCurve3D())
      {
        if (c->Curve3D().IsNull())
          continue;
        location(c->Location());
        top(c->Curve3D());
      }
      else if (c->IsCurveOnSurface())
      {
        location(c->Location());
        top(c->Surface());
        top(c->PCurve());
        if (c->IsCurveOnClosedSurface())
          top(c->PCurve2());
      }
      else if (c->IsRegularity())
      {
        location(c->Location());
        location(c->Location2());
        top(c->Surface());
        top(c->Surface2());
      }
    }
  }

  // (A vertex may lie on a curve no edge has any more: one joined with another's.)
  void vertex(const BRep_TVertex& v)
  {
    for (const occ::handle<BRep_PointRepresentation>& p : v.Points())
    {
      location(p->Location());
      if (p->IsPointOnCurve())
        top(p->Curve());
      else if (p->IsPointOnCurveOnSurface())
      {
        top(p->PCurve());
        top(p->Surface());
      }
      else if (p->IsPointOnSurface())
      {
        // (BinTools reads its two parameters the other way round.)
        value(
          std::array{p->Parameter(), p->Parameter2()},
          [&] { return std::array{p->Parameter2(), p->Parameter()}; },
          [&](const std::array<double, 2>& exact) {
            p->Parameter(exact[0]);
            p->Parameter2(exact[1]);
          });
        top(p->Surface());
      }
    }
  }

  // (A basis is never looked up here: the shape may use one by itself too, and reading makes two of it.)
  template <class T>
  void top(const occ::handle<T>& g)
  {
    if (!g.IsNull() && geometry.insert(g.get()).second)
      numbers(g);
  }

  void numbers(const occ::handle<Geom_Surface>& s)
  {
    if (const auto elementary = occ::down_cast<Geom_ElementarySurface>(s); !elementary.IsNull())
      axes(elementary->Position(), [&](const gp_Ax3& a) { elementary->SetPosition(a); });
    else if (const auto trimmed = occ::down_cast<Geom_RectangularTrimmedSurface>(s); !trimmed.IsNull())
      numbers(trimmed->BasisSurface());
    else if (const auto offset = occ::down_cast<Geom_OffsetSurface>(s); !offset.IsNull())
      numbers(offset->BasisSurface());
    else if (const auto extrusion = occ::down_cast<Geom_SurfaceOfLinearExtrusion>(s); !extrusion.IsNull())
      swept(extrusion);
    else if (const auto revolution = occ::down_cast<Geom_SurfaceOfRevolution>(s); !revolution.IsNull())
      swept(revolution);
  }

  template <class T>
  void swept(const occ::handle<T>& s)
  {
    numbers(s->BasisCurve());
    axes(s->Direction(), [&](const gp_Dir& d) { s->SetDirection(d); });
  }

  void numbers(const occ::handle<Geom_Curve>& c)
  {
    if (const auto line = occ::down_cast<Geom_Line>(c); !line.IsNull())
      axes(line->Position().Direction(), [&](const gp_Dir& d) { line->SetDirection(d); });
    else if (const auto conic = occ::down_cast<Geom_Conic>(c); !conic.IsNull())
      axes(conic->Position(), [&](const gp_Ax2& a) { conic->SetPosition(a); });
    else if (const auto trimmed = occ::down_cast<Geom_TrimmedCurve>(c); !trimmed.IsNull())
      numbers(trimmed->BasisCurve());
    else if (const auto offset = occ::down_cast<Geom_OffsetCurve>(c); !offset.IsNull())
    {
      numbers(offset->BasisCurve());
      axes(offset->Direction(), [&](const gp_Dir& d) { offset->SetDirection(d); });
    }
  }

  void numbers(const occ::handle<Geom2d_Curve>& c)
  {
    if (const auto line = occ::down_cast<Geom2d_Line>(c); !line.IsNull())
      axes(line->Direction(), [&](const gp_Dir2d& d) { line->SetDirection(d); });
    else if (const auto conic = occ::down_cast<Geom2d_Conic>(c); !conic.IsNull())
      axes(conic->Position(), [&](const gp_Ax22d& a) { conic->SetAxis(a); });
    else if (const auto trimmed = occ::down_cast<Geom2d_TrimmedCurve>(c); !trimmed.IsNull())
      numbers(trimmed->BasisCurve());
    else if (const auto offset = occ::down_cast<Geom2d_OffsetCurve>(c); !offset.IsNull())
      numbers(offset->BasisCurve());
  }
};

std::string exact_numbers(const std::vector<TopoDS_Shape>& shapes)
{
  ExactNumbers numbers;
  for (const TopoDS_Shape& s : shapes)
    numbers.shape(s);
  return numbers.notes();
}

// Takes the last `T` off `bytes`.
template <class T>
std::optional<T> last(std::string_view& bytes)
{
  if (bytes.size() < sizeof(T))
    return std::nullopt;
  T value;
  std::memcpy(&value, bytes.data() + bytes.size() - sizeof(T), sizeof(T));
  bytes.remove_suffix(sizeof(T));
  return value;
}

// `bytes`: all but the kept marks.
void read_exact_numbers(const std::vector<TopoDS_Shape>& shapes, std::string_view bytes)
{
  if (bytes.size() < EXACT_NUMBERS.size() || bytes.substr(bytes.size() - EXACT_NUMBERS.size()) != EXACT_NUMBERS)
    return;
  bytes.remove_suffix(EXACT_NUMBERS.size());
  const auto size = last<uint64_t>(bytes);
  if (!size || bytes.size() < *size)
    fail_io("the shape's exact numbers are cut off");
  bytes             = bytes.substr(bytes.size() - *size);
  const auto  count = last<uint64_t>(bytes);
  ExactNumbers numbers(bytes);
  for (const TopoDS_Shape& s : shapes)
    numbers.shape(s);
  if (!count || numbers.gone_over() != *count || !numbers.all_used())
    fail_io("the shape's exact numbers belong to another shape");
}

// One set of shapes as BinTools writes it (one shape: BinTools::Write's very bytes), then what it leaves out: what
// several of them have in common is in it once, and theirs in common again when read.
std::string write_shapes(const std::vector<TopoDS_Shape>& shapes, bool with_triangles)
{
  std::ostringstream os(std::ios::out | std::ios::binary);
  {
    const LockedSection locked_section_219;
    std::lock_guard<std::shared_mutex> lock(mesh_mutex());
    BinTools_ShapeSet                  set;
    set.SetWithTriangles(with_triangles);
    set.SetWithNormals(false);
    set.SetFormatNb(BinTools_FormatVersion_CURRENT);
    for (const TopoDS_Shape& s : shapes)
      set.Add(s);
    set.Write(os);
    for (const TopoDS_Shape& s : shapes)
      set.Write(s, os);
    os << exact_numbers(shapes);
  }
  return os.str() + kept_marks(shapes);
}

std::vector<TopoDS_Shape> read_shapes(const std::string& bytes, size_t count)
{
  std::istringstream is(bytes, std::ios::in | std::ios::binary);
  BinTools_ShapeSet  set;
  set.Read(is);
  std::vector<TopoDS_Shape> shapes(count);
  for (TopoDS_Shape& s : shapes)
  {
    set.ReadSubs(s, is, set.NbShapes());
    if (s.IsNull() || !is)
      fail_io("could not parse binary BREP data");
  }
  read_exact_numbers(shapes, read_kept_marks(shapes, bytes));
  return shapes;
}

rust::Vec<uint8_t> to_rust(std::string_view bytes)
{
  rust::Vec<uint8_t> v;
  v.reserve(bytes.size());
  for (char c : bytes)
    v.push_back(static_cast<uint8_t>(c));
  return v;
}

// What a shape is made of that another may be made of too: its parts, the curves and surfaces they lie on and the steps
// they are placed by.
class Parts
{
public:
  explicit Parts(const TopoDS_Shape& s) { shape(s); }

  rust::Vec<uint64_t> all;

private:
  std::unordered_set<const void*> known;

  bool add(const void* part)
  {
    if (part == nullptr || !known.insert(part).second)
      return false;
    all.push_back(static_cast<uint64_t>(reinterpret_cast<uintptr_t>(part)));
    return true;
  }

  void location(TopLoc_Location l)
  {
    for (; !l.IsIdentity(); l = l.NextLocation())
      add(l.FirstDatum().get());
  }

  void curve(const BRep_CurveRepresentation& c)
  {
    // (Meshing adds and drops the others.)
    if (!c.IsCurve3D() && !c.IsCurveOnSurface() && !c.IsRegularity())
      return;
    location(c.Location());
    if (c.IsCurve3D())
    {
      add(c.Curve3D().get());
      return;
    }
    add(c.Surface().get());
    if (c.IsRegularity())
    {
      location(c.Location2());
      add(c.Surface2().get());
      return;
    }
    add(c.PCurve().get());
    if (c.IsCurveOnClosedSurface())
      add(c.PCurve2().get());
  }

  void point(const BRep_PointRepresentation& p)
  {
    location(p.Location());
    if (p.IsPointOnCurve())
      add(p.Curve().get());
    if (p.IsPointOnCurveOnSurface())
      add(p.PCurve().get());
    if (p.IsPointOnCurveOnSurface() || p.IsPointOnSurface())
      add(p.Surface().get());
  }

  void shape(const TopoDS_Shape& s)
  {
    location(s.Location());
    if (!add(s.TShape().get()))
      return;
    if (s.ShapeType() == TopAbs_FACE)
    {
      const auto& face = *static_cast<const BRep_TFace*>(s.TShape().get());
      location(face.Location());
      add(face.Surface().get());
    }
    else if (s.ShapeType() == TopAbs_EDGE)
      for (const occ::handle<BRep_CurveRepresentation>& c : static_cast<const BRep_TEdge*>(s.TShape().get())->Curves())
        curve(*c);
    else if (s.ShapeType() == TopAbs_VERTEX)
      for (const occ::handle<BRep_PointRepresentation>& p : static_cast<const BRep_TVertex*>(s.TShape().get())->Points())
        point(*p);
    for (TopoDS_Iterator it(s, false, false); it.More(); it.Next())
      shape(it.Value());
  }
};
} // namespace

rust::Vec<uint8_t> bin_to_bytes(const OcShape& s, bool with_triangles)
{
  require_non_null(s.shape, "shape");
  return to_rust(write_shapes({s.shape}, with_triangles));
}

std::unique_ptr<OcShape> bin_from_bytes(rust::Slice<const uint8_t> bytes)
{
  return wrap(read_shapes(std::string(reinterpret_cast<const char*>(bytes.data()), bytes.size()), 1).front());
}

// (How many there are last.)
rust::Vec<uint8_t> bins_to_bytes(const OcShapeList& shapes)
{
  for (const TopoDS_Shape& s : shapes.items)
    require_non_null(s, "shape");
  std::string    bytes = write_shapes(shapes.items, false);
  const uint64_t count = shapes.items.size();
  bytes.append(reinterpret_cast<const char*>(&count), sizeof(count));
  return to_rust(bytes);
}

std::unique_ptr<OcShapeList> bins_from_bytes(rust::Slice<const uint8_t> bytes)
{
  std::string_view all(reinterpret_cast<const char*>(bytes.data()), bytes.size());
  const auto       count = last<uint64_t>(all);
  if (!count || *count > all.size())
    fail_io("the shapes are cut off");
  auto list   = std::make_unique<OcShapeList>();
  list->items = read_shapes(std::string(all), static_cast<size_t>(*count));
  list->sources.resize(list->items.size());
  return list;
}

// (Addresses, each once in the order of the walk: good for as long as the shape is held.)
rust::Vec<uint64_t> shape_parts(const OcShape& s)
{
  require_non_null(s.shape, "shape");
  std::shared_lock<std::shared_mutex> lock(mesh_mutex());
  return std::move(Parts(s.shape).all);
}

// ---------------------------------------------------------------- STEP

namespace
{
// NOSHAPE_IMPORT_TIMING: a reader stage's time on stderr.
struct StageClock
{
  bool                                  on = std::getenv("NOSHAPE_IMPORT_TIMING") != nullptr;
  std::chrono::steady_clock::time_point t  = std::chrono::steady_clock::now();
  void                                  lap(const char* what)
  {
    if (!on)
      return;
    const auto now = std::chrono::steady_clock::now();
    std::fprintf(stderr, "  occt %s: %.1f ms\n", what, std::chrono::duration<double, std::milli>(now - t).count());
    t = now;
  }
};
} // namespace

StepImport read_step(rust::Str path)
{
  const LockedSection locked_section_245;
  std::lock_guard<std::mutex> lock(xde_mutex());
  quiet_messenger();
  StageClock                  clock;
  const std::string           p = path_str(path);
  StepImport                  out;
  out.shapes = std::make_unique<OcShapeList>();

  occ::handle<XCAFApp_Application> app = XCAFApp_Application::GetApplication();
  occ::handle<TDocStd_Document>    doc;
  app->NewDocument("MDTV-XCAF", doc);
  bool cafOk = false;
  if (!doc.IsNull())
  {
    STEPCAFControl_Reader r;
    r.SetColorMode(true);
    r.SetNameMode(true);
    r.SetLayerMode(false);
    if (r.ReadFile(p.c_str()) != IFSelect_RetDone)
    {
      app->Close(doc);
      fail_io("could not read STEP file " + p);
    }
    clock.lap("step ReadFile");
    const bool transferred = r.Transfer(doc);
    clock.lap("step Transfer");
    if (transferred)
    {
      occ::handle<XCAFDoc_ShapeTool> st = XCAFDoc_DocumentTool::ShapeTool(doc->Main());
      occ::handle<XCAFDoc_ColorTool> ct = XCAFDoc_DocumentTool::ColorTool(doc->Main());
      NCollection_Sequence<TDF_Label> roots;
      st->GetFreeShapes(roots);
      std::vector<Leaf> leaves;
      for (int i = 1; i <= roots.Length(); ++i)
        collect(st, ct, roots(i), TopLoc_Location(), std::string(), false, Quantity_Color(),
                leaves, 0);
      for (const auto& l : leaves)
      {
        out.shapes->items.push_back(l.shape);
        out.names.push_back(rust::String(l.name));
        double r_, g_, b_;
        l.color.Values(r_, g_, b_, Quantity_TOC_sRGB);
        out.colors.push_back((float)r_);
        out.colors.push_back((float)g_);
        out.colors.push_back((float)b_);
        out.has_color.push_back(l.hasColor);
        for (const auto& [face, fc] : l.faceColors)
        {
          double fr, fg, fb;
          fc.Values(fr, fg, fb, Quantity_TOC_sRGB);
          out.face_part.push_back((uint32_t)(out.names.size() - 1));
          out.face_index.push_back((uint32_t)face);
          out.face_colors.push_back((float)fr);
          out.face_colors.push_back((float)fg);
          out.face_colors.push_back((float)fb);
        }
        for (const auto& [solid, sc] : l.solidColors)
        {
          double sr, sg, sb;
          sc.Values(sr, sg, sb, Quantity_TOC_sRGB);
          out.solid_color_part.push_back((uint32_t)(out.names.size() - 1));
          out.solid_color_index.push_back((uint32_t)solid);
          for (const double v : {sr, sg, sb})
            out.solid_colors.push_back((float)v);
        }
      }
      // Each solid's own name and body (MANIFOLD_SOLID_BREP), by its transferred shape: a split solid's pieces are
      // named "<part>__<solid>" (live2 q-step-twopiece).
      std::map<const TopoDS_TShape*, std::pair<std::string, int>> solid_names; // name, entity
      const occ::handle<XSControl_WorkSession>&     ws    = r.Reader().WS();
      const occ::handle<Transfer_TransientProcess>& tp    = ws->TransferReader()->TransientProcess();
      const occ::handle<Interface_InterfaceModel>   model = ws->Model();
      for (int i = 1; !model.IsNull() && !tp.IsNull() && i <= model->NbEntities(); ++i)
        if (const auto e = occ::down_cast<StepShape_ManifoldSolidBrep>(model->Value(i)); !e.IsNull() && !e->Name().IsNull() && !e->Name()->IsEmpty())
          if (const occ::handle<Transfer_Binder> bd = tp->Find(e); !bd.IsNull())
            if (const TopoDS_Shape sh = TransferBRep::ShapeResult(bd); !sh.IsNull())
              for (TopExp_Explorer so(sh, TopAbs_SOLID); so.More(); so.Next())
                solid_names.emplace(so.Current().TShape().get(), std::make_pair(std::string(e->Name()->ToCString()), i));
      for (size_t li = 0; li < leaves.size(); ++li)
      {
        uint32_t k = 0;
        for (TopExp_Explorer so(leaves[li].shape, TopAbs_SOLID); so.More(); so.Next(), ++k)
          if (const auto it = solid_names.find(so.Current().TShape().get()); it != solid_names.end())
          {
            out.solid_part.push_back((uint32_t)li);
            out.solid_index.push_back(k);
            out.solid_names.push_back(rust::String(it->second.first));
            out.solid_body.push_back((uint32_t)it->second.second);
          }
      }
      cafOk = !leaves.empty();
      clock.lap("step collect");
    }
    app->Close(doc);
  }
  if (!cafOk)
  {
    STEPControl_Reader r;
    if (r.ReadFile(p.c_str()) != IFSelect_RetDone)
      fail_io("could not read STEP file " + p);
    r.TransferRoots();
    for (int i = 1; i <= r.NbShapes(); ++i)
    {
      TopoDS_Shape s = r.Shape(i);
      if (s.IsNull())
        continue;
      out.shapes->items.push_back(s);
      out.names.push_back(rust::String());
      for (int k = 0; k < 3; ++k)
        out.colors.push_back(0.0f);
      out.has_color.push_back(false);
    }
  }
  if (out.shapes->items.empty())
    fail_io("STEP file contains no shapes: " + p);
  solids_from_closed_shells(out.shapes->items, false);
  fix_pole_pcurves(out.shapes->items);
  refine_freeform_pcurves(out.shapes->items);
  solids_from_closed_shells(out.shapes->items, true);
  clock.lap("step pole pcurves");
  return out;
}

// A STEP assembly as its distinct parts (prototypes, in their own
// coordinates) and every placed leaf instance (assembly import, like .pvz).
namespace
{
struct TreeWalk
{
  occ::handle<XCAFDoc_ShapeTool> st;
  occ::handle<XCAFDoc_ColorTool> ct;
  std::vector<TDF_Label>         protos;
  std::vector<Leaf>              parts;
  rust::Vec<PvzInstance>         instances;
  std::string                    root;
  // Subassembly definitions and the tree's direct children (StepTree::nest).
  std::vector<TDF_Label>         subProtos;
  rust::Vec<rust::String>        subNames;
  rust::Vec<StepChild>           nest;
};

// Row-major 3 x 4 of a location, translation in metres (OCCT works in mm).
void push_trsf(rust::Vec<double>& out, const TopLoc_Location& l)
{
  const gp_Trsf t = l.Transformation();
  for (int r = 1; r <= 3; ++r)
    for (int k = 1; k <= 4; ++k)
      out.push_back(k == 4 ? t.Value(r, k) * 1e-3 : t.Value(r, k));
}

// `owner`: the subassembly definition holding `label` (-1 the root);
// `record`: the owner is walked for the first time (its children go in
// `nest` once).
void walk_tree(TreeWalk& w, const TDF_Label& label, const TopLoc_Location& loc,
               const std::string& inheritedName, bool inheritedHasColor,
               const Quantity_Color& inheritedColor, int depth, int owner, bool record)
{
  if (depth > 64)
    return;
  TDF_Label       ref  = label;
  TopLoc_Location here = loc;
  TopLoc_Location local;
  if (XCAFDoc_ShapeTool::IsReference(label))
  {
    XCAFDoc_ShapeTool::GetReferredShape(label, ref);
    local = XCAFDoc_ShapeTool::GetLocation(label);
    here  = loc * local;
  }
  std::string name = own_name(label);
  if (name.empty())
    name = own_name(ref);
  if (name.empty())
    name = inheritedName;
  Quantity_Color c        = inheritedColor;
  bool           hasColor = inheritedHasColor;
  {
    Quantity_Color c2;
    if (label_color(w.ct, label, TopoDS_Shape(), c2) || label_color(w.ct, ref, TopoDS_Shape(), c2))
    {
      c        = c2;
      hasColor = true;
    }
  }
  if (XCAFDoc_ShapeTool::IsAssembly(ref))
  {
    int def = -1;
    for (size_t i = 0; i < w.subProtos.size(); ++i)
      if (w.subProtos[i].IsEqual(ref))
        def = (int)i;
    const bool first = def < 0;
    if (first)
    {
      def = (int)w.subProtos.size();
      w.subProtos.push_back(ref);
      const std::string defName = label_name(ref).empty() ? name : label_name(ref);
      w.subNames.push_back(rust::String(defName));
    }
    if (record)
    {
      StepChild ch;
      ch.owner = owner;
      ch.part  = -1;
      ch.sub   = def;
      ch.name  = rust::String(name);
      push_trsf(ch.transform, local);
      w.nest.push_back(std::move(ch));
    }
    NCollection_Sequence<TDF_Label> comps;
    XCAFDoc_ShapeTool::GetComponents(ref, comps, false);
    for (int i = 1; i <= comps.Length(); ++i)
      walk_tree(w, comps(i), here, name, hasColor, c, depth + 1, def, first);
    return;
  }
  TopoDS_Shape s = XCAFDoc_ShapeTool::GetShape(ref);
  if (s.IsNull())
    return;
  size_t part = w.protos.size();
  for (size_t i = 0; i < w.protos.size(); ++i)
    if (w.protos[i].IsEqual(ref))
      part = i;
  if (part == w.protos.size())
  {
    // The part as its product defines it (no placement), named after it.
    Leaf leaf;
    leaf.shape = s;
    leaf.name  = label_name(ref).empty() ? name : label_name(ref);
    Quantity_Color c3;
    if (label_color(w.ct, ref, TopoDS_Shape(), c3))
    {
      c        = c3;
      hasColor = true;
    }
    leaf.hasColor   = hasColor;
    leaf.color      = c;
    sub_colors(w.ct, ref, s, leaf);
    w.protos.push_back(ref);
    w.parts.push_back(leaf);
  }
  // Placement: row-major 3 x 4, translation in metres (OCCT works in mm).
  const gp_Trsf t = here.Transformation();
  PvzInstance   inst;
  inst.part = (uint32_t)part;
  inst.name = rust::String(name);
  inst.root = rust::String(w.root);
  for (int r = 1; r <= 3; ++r)
    for (int k = 1; k <= 4; ++k)
      inst.transform.push_back(k == 4 ? t.Value(r, k) * 1e-3 : t.Value(r, k));
  w.instances.push_back(std::move(inst));
  if (record)
  {
    StepChild ch;
    ch.owner = owner;
    ch.part  = (int)part;
    ch.sub   = -1;
    ch.name  = rust::String(name);
    push_trsf(ch.transform, local);
    w.nest.push_back(std::move(ch));
  }
}
} // namespace

StepTree read_step_tree(rust::Str path)
{
  const LockedSection locked_section_421;
  std::lock_guard<std::mutex> lock(xde_mutex());
  quiet_messenger();
  StageClock        clock;
  const std::string p = path_str(path);
  StepTree          out;
  out.parts.shapes = std::make_unique<OcShapeList>();
  occ::handle<XCAFApp_Application> app = XCAFApp_Application::GetApplication();
  occ::handle<TDocStd_Document>    doc;
  app->NewDocument("MDTV-XCAF", doc);
  if (doc.IsNull())
    fail_io("could not read STEP file " + p);
  STEPCAFControl_Reader r;
  r.SetColorMode(true);
  r.SetNameMode(true);
  r.SetLayerMode(false);
  if (r.ReadFile(p.c_str()) != IFSelect_RetDone)
  {
    app->Close(doc);
    fail_io("could not read STEP file " + p);
  }
  clock.lap("step tree ReadFile");
  if (!r.Transfer(doc))
  {
    app->Close(doc);
    fail_io("could not read STEP file " + p);
  }
  clock.lap("step tree Transfer");
  TreeWalk w;
  w.st = XCAFDoc_DocumentTool::ShapeTool(doc->Main());
  w.ct = XCAFDoc_DocumentTool::ColorTool(doc->Main());
  NCollection_Sequence<TDF_Label> roots;
  w.st->GetFreeShapes(roots);
  // Only a single root product that is an assembly makes an Assembly.
  if (roots.Length() == 1 && XCAFDoc_ShapeTool::IsAssembly(roots(1)))
  {
    out.root = rust::String(label_name(roots(1)));
    w.root   = label_name(roots(1));
    NCollection_Sequence<TDF_Label> comps;
    XCAFDoc_ShapeTool::GetComponents(roots(1), comps, false);
    Quantity_Color c;
    const bool     has = label_color(w.ct, roots(1), TopoDS_Shape(), c);
    for (int i = 1; i <= comps.Length(); ++i)
      walk_tree(w, comps(i), TopLoc_Location(), w.root, has, c, 1, -1, true);
  }
  for (const auto& l : w.parts)
  {
    out.parts.shapes->items.push_back(l.shape);
    out.parts.names.push_back(rust::String(l.name));
    double r_, g_, b_;
    l.color.Values(r_, g_, b_, Quantity_TOC_sRGB);
    out.parts.colors.push_back((float)r_);
    out.parts.colors.push_back((float)g_);
    out.parts.colors.push_back((float)b_);
    out.parts.has_color.push_back(l.hasColor);
    for (const auto& [face, fc] : l.faceColors)
    {
      double fr, fg, fb;
      fc.Values(fr, fg, fb, Quantity_TOC_sRGB);
      out.parts.face_part.push_back((uint32_t)(out.parts.names.size() - 1));
      out.parts.face_index.push_back((uint32_t)face);
      out.parts.face_colors.push_back((float)fr);
      out.parts.face_colors.push_back((float)fg);
      out.parts.face_colors.push_back((float)fb);
    }
    for (const auto& [solid, sc] : l.solidColors)
    {
      double sr, sg, sb;
      sc.Values(sr, sg, sb, Quantity_TOC_sRGB);
      out.parts.solid_color_part.push_back((uint32_t)(out.parts.names.size() - 1));
      out.parts.solid_color_index.push_back((uint32_t)solid);
      for (const double v : {sr, sg, sb})
        out.parts.solid_colors.push_back((float)v);
    }
  }
  out.instances = std::move(w.instances);
  out.sub_names = std::move(w.subNames);
  out.nest      = std::move(w.nest);
  clock.lap("step tree walk");
  app->Close(doc);
  clock.lap("step tree close");
  solids_from_closed_shells(out.parts.shapes->items, false);
  fix_pole_pcurves(out.parts.shapes->items);
  refine_freeform_pcurves(out.parts.shapes->items);
  solids_from_closed_shells(out.parts.shapes->items, true);
  clock.lap("step tree pole pcurves");
  return out;
}

namespace
{
void write_step_impl(const OcShapeList& shapes, rust::Slice<const rust::String> names,
                     rust::Slice<const float> colors, rust::Slice<const bool> has_color,
                     rust::Str path, uint8_t schema, uint8_t file_unit, bool all_bsurfaces);
} // namespace

void write_step(const OcShapeList& shapes, rust::Slice<const rust::String> names,
                rust::Slice<const float> colors, rust::Slice<const bool> has_color,
                rust::Str path, uint8_t schema, uint8_t file_unit, bool all_bsurfaces)
{
  write_step_impl(shapes, names, colors, has_color, path, schema, file_unit, all_bsurfaces);
}

rust::Vec<rust::String> read_step_pmi(rust::Str path)
{
  const LockedSection locked_section_pmi;
  std::lock_guard<std::mutex> lock(xde_mutex());
  quiet_messenger();
  const std::string                p = path_str(path);
  occ::handle<XCAFApp_Application> app = XCAFApp_Application::GetApplication();
  occ::handle<TDocStd_Document>    doc;
  app->NewDocument("MDTV-XCAF", doc);
  STEPCAFControl_Reader r;
  r.SetGDTMode(true);
  r.SetNameMode(true);
  if (r.ReadFile(p.c_str()) != IFSelect_RetDone || !r.Transfer(doc))
  {
    app->Close(doc);
    fail_io("could not read STEP file " + p);
  }
  rust::Vec<rust::String>         out;
  occ::handle<XCAFDoc_DimTolTool> dt = XCAFDoc_DocumentTool::DimTolTool(doc->Main());
  NCollection_Sequence<TDF_Label> ls;
  dt->GetDatumLabels(ls);
  for (int i = 1; i <= ls.Length(); ++i)
  {
    occ::handle<XCAFDoc_Datum> a;
    std::string                name;
    if (ls(i).FindAttribute(XCAFDoc_Datum::GetID(), a) && !a->GetObject().IsNull() && !a->GetObject()->GetName().IsNull())
      name = a->GetObject()->GetName()->ToCString();
    NCollection_Sequence<TDF_Label> f, s2;
    XCAFDoc_DimTolTool::GetRefShapeLabel(ls(i), f, s2);
    out.push_back(rust::String("datum " + name + " faces " + std::to_string(f.Length())));
  }
  ls.Clear();
  dt->GetDimensionLabels(ls);
  for (int i = 1; i <= ls.Length(); ++i)
  {
    occ::handle<XCAFDoc_Dimension> a;
    if (!ls(i).FindAttribute(XCAFDoc_Dimension::GetID(), a) || a->GetObject().IsNull())
      continue;
    occ::handle<XCAFDimTolObjects_DimensionObject> o = a->GetObject();
    NCollection_Sequence<TDF_Label>               f, s2;
    XCAFDoc_DimTolTool::GetRefShapeLabel(ls(i), f, s2);
    char buf[256];
    std::snprintf(buf, sizeof buf, "dim %d %.6g tol %.6g %.6g faces %d+%d", (int)o->GetType(), o->GetValue(), o->GetLowerTolValue(), o->GetUpperTolValue(), f.Length(), s2.Length());
    out.push_back(rust::String(buf));
  }
  app->Close(doc);
  return out;
}

namespace
{
// Left-handed elementary surfaces (a revolve's, a mirror's) made right-handed first: the writer's own DirectFaces would
// otherwise reverse the wires step_forward_wires stores forward.
TopoDS_Shape step_direct_faces(const TopoDS_Shape& in)
{
  for (TopExp_Explorer ef(in, TopAbs_FACE); ef.More(); ef.Next())
  {
    TopLoc_Location           loc;
    occ::handle<Geom_Surface> g = BRep_Tool::Surface(TopoDS::Face(ef.Current()), loc);
    if (auto t = occ::down_cast<Geom_RectangularTrimmedSurface>(g))
      g = t->BasisSurface();
    if (auto e = occ::down_cast<Geom_ElementarySurface>(g); !e.IsNull() && !e->Position().Direct())
      return ShapeCustom::DirectFaces(in);
  }
  return in;
}

// Each face's wires stored forward, their edges reversed instead. STEP's writer reorders a wire as it stands forward on
// the forward face, where a reversed wire's seam takes the other side's p-curves, and ran a torus face's circles
// backwards, its loop bounding the rest of the torus (bool's Shell case 17488d26: a round's quarter, 435.1 mm², read by
// live as the other three quarters, 1933.6 mm²).
TopoDS_Shape step_forward_wires(const TopoDS_Shape& in)
{
  occ::handle<BRepTools_ReShape> re  = new BRepTools_ReShape;
  bool                           any = false;
  for (TopExp_Explorer ef(in, TopAbs_FACE); ef.More(); ef.Next())
    for (TopoDS_Iterator iw(ef.Current().Oriented(TopAbs_FORWARD)); iw.More(); iw.Next())
    {
      if (iw.Value().ShapeType() != TopAbs_WIRE || iw.Value().Orientation() != TopAbs_REVERSED)
        continue;
      std::vector<TopoDS_Shape> edges;
      for (TopoDS_Iterator ie(iw.Value()); ie.More(); ie.Next())
        edges.push_back(ie.Value());
      BRep_Builder B;
      TopoDS_Wire  w;
      B.MakeWire(w);
      for (auto e = edges.rbegin(); e != edges.rend(); ++e)
        B.Add(w, *e);
      w.Closed(iw.Value().Closed());
      re->Replace(iw.Value(), w);
      any = true;
    }
  return any ? re->Apply(in) : in;
}

// Offset surfaces and linear extrusions as B-surfaces, as live's STEP and IGES write them (c2-rings-loft: B-spline
// surfaces, no OFFSET_SURFACE / SURFACE_OF_LINEAR_EXTRUSION, IGES 140 / 122): with no p-curves in the file (as live's) a reader projects the
// faces' boundaries onto those surfaces and missed (ours read the ring's Part 1 back at 176 mm³ for 440.8). Only a
// part that has one is converted (ConvertToBSpline copies it). With `all` (STEP preprocessing "… convert all surfaces
// to b-surfaces") every surface is one, the edges' curves kept (live-opt-pre-bsurf.step: 38 B-surfaces, its 75 LINEs).
TopoDS_Shape step_bsurfaces(const TopoDS_Shape& in, bool all)
{
  bool any = all;
  for (TopExp_Explorer ef(in, TopAbs_FACE); ef.More() && !any; ef.Next())
  {
    TopLoc_Location           loc;
    occ::handle<Geom_Surface> g = BRep_Tool::Surface(TopoDS::Face(ef.Current()), loc);
    if (auto t = occ::down_cast<Geom_RectangularTrimmedSurface>(g))
      g = t->BasisSurface();
    any = !occ::down_cast<Geom_OffsetSurface>(g).IsNull() || !occ::down_cast<Geom_SurfaceOfLinearExtrusion>(g).IsNull();
  }
  if (!any)
    return in;
  const TopoDS_Shape out = all ? ShapeCustom::ConvertToBSpline(ShapeCustom::ConvertToRevolution(in), true, true, true, true)
                              : ShapeCustom::ConvertToBSpline(in, true, false, true, false);
  // A face that runs past its new B-surface's seam (a periodic extrusion's, converted closed but not periodic: the
  // face's p-curves at u 6.05..6.52 on a 0..2π surface, c2-rings-loft's top band) gets the surface cut to the part it
  // covers, in the same parameters (made periodic first), so no reader trims it across the seam.
  BRep_Builder B;
  for (TopExp_Explorer ef(out, TopAbs_FACE); ef.More(); ef.Next())
  {
    const TopoDS_Face&             F = TopoDS::Face(ef.Current());
    TopLoc_Location                loc;
    occ::handle<Geom_BSplineSurface> b = occ::down_cast<Geom_BSplineSurface>(BRep_Tool::Surface(F, loc));
    if (b.IsNull())
      continue;
    double u0, u1, v0, v1, su0, su1, sv0, sv1;
    BRepTools::UVBounds(F, u0, u1, v0, v1);
    b->Bounds(su0, su1, sv0, sv1);
    const double eps = 1e-9 * (1 + std::max(su1 - su0, sv1 - sv0));
    const bool   pu = u0 < su0 - eps || u1 > su1 + eps, pv = v0 < sv0 - eps || v1 > sv1 + eps;
    bool seam = false;
    for (TopExp_Explorer ee(F, TopAbs_EDGE); ee.More() && !seam; ee.Next())
      seam = BRep_Tool::IsClosed(TopoDS::Edge(ee.Current()), F);
    // Only a closed direction is re-cut; an open one the face overruns by a hair keeps its bounds (c2-rings-loft's
    // loft band: u 8e-6 past an open end skipped the face, and its v across the seam was written V(0) > V(1)).
    const bool cu = pu && b->IsUClosed(), cv = pv && b->IsVClosed();
    if (seam || (!cu && !cv))
      continue;
    try
    {
      occ::handle<Geom_BSplineSurface> c = occ::down_cast<Geom_BSplineSurface>(b->Copy());
      if (cu && !c->IsUPeriodic())
        c->SetUPeriodic();
      if (cv && !c->IsVPeriodic())
        c->SetVPeriodic();
      // A face around the whole period spans it to rounding: cut exactly one.
      c->Segment(cu ? u0 : su0, cu ? std::min(u1, u0 + c->UPeriod()) : su1, cv ? v0 : sv0, cv ? std::min(v1, v0 + c->VPeriod()) : sv1);
      // A periodic surface's segment starts in its first period: the face's p-curves move by the same whole periods
      // (c2-rings-loft's band asked v -0.017..0.003, cut 0.047..0.068, and was written V(0) > V(1)).
      double a0, a1, b0, b1;
      c->Bounds(a0, a1, b0, b1);
      const gp_Vec2d shift(cu ? a0 - u0 : 0.0, cv ? b0 - v0 : 0.0);
      std::vector<std::pair<TopoDS_Edge, occ::handle<Geom2d_Curve>>> pcurves;
      for (TopExp_Explorer ee(F, TopAbs_EDGE); ee.More(); ee.Next())
      {
        double f, l;
        const TopoDS_Edge& E = TopoDS::Edge(ee.Current());
        occ::handle<Geom2d_Curve> pc = BRep_Tool::CurveOnSurface(E, F, f, l);
        if (!pc.IsNull() && shift.SquareMagnitude() > eps * eps)
        {
          pc = occ::down_cast<Geom2d_Curve>(pc->Copy());
          pc->Translate(shift);
        }
        pcurves.emplace_back(E, pc);
      }
      B.UpdateFace(F, c, loc, BRep_Tool::Tolerance(F));
      for (const auto& [E, pc] : pcurves)
        if (!pc.IsNull())
          B.UpdateEdge(E, pc, F, BRep_Tool::Tolerance(E));
    }
    catch (const Standard_Failure&)
    {
    }
  }
  return out;
}

// An edge using a small part of a long B-spline writes only that part. Healing an
// imported thread splits its helix edges, and each piece keeps the whole
// 848-pole curve: NIST's cap screw wrote 4 MB of STEP (40 such curves), and
// reading it back took 17 s, OCCT re-projecting every copy. The shape is
// copied first when an edge qualifies (exported shapes may share the
// document's geometry).
TopoDS_Shape compact_bspline_edges(const TopoDS_Shape& in)
{
  auto long_spline = [](const TopoDS_Edge& e, double& f, double& l) -> occ::handle<Geom_BSplineCurve> {
    TopLoc_Location loc;
    occ::handle<Geom_BSplineCurve> bs = occ::down_cast<Geom_BSplineCurve>(BRep_Tool::Curve(e, loc, f, l));
    if (bs.IsNull() || bs->NbPoles() < 64 || l - f > 0.75 * (bs->LastParameter() - bs->FirstParameter()))
      return {};
    return bs;
  };
  bool any = false;
  for (TopExp_Explorer ex(in, TopAbs_EDGE); ex.More() && !any; ex.Next())
  {
    double f, l;
    any = !long_spline(TopoDS::Edge(ex.Current()), f, l).IsNull();
  }
  if (!any)
    return in;
  TopoDS_Shape s = BRepBuilderAPI_Copy(in, true, false).Shape();
  BRep_Builder b;
  for (TopExp_Explorer ex(s, TopAbs_EDGE); ex.More(); ex.Next())
  {
    const TopoDS_Edge e = TopoDS::Edge(ex.Current());
    double            f, l;
    occ::handle<Geom_BSplineCurve> bs = long_spline(e, f, l);
    if (bs.IsNull())
      continue;
    occ::handle<Geom_BSplineCurve> seg = occ::down_cast<Geom_BSplineCurve>(bs->Copy());
    try
    {
      // Same parameterization: the edge's range and p-curves stay valid.
      seg->Segment(f, l);
    }
    catch (const Standard_Failure&)
    {
      continue;
    }
    TopLoc_Location loc;
    BRep_Tool::Curve(e, loc, f, l);
    b.UpdateEdge(e, seg, loc, BRep_Tool::Tolerance(e));
    b.Range(e, f, l, true);
  }
  return s;
}

} // namespace

void clamp_edge_ranges(const TopoDS_Shape& s)
{
  BRep_Builder b;
  for (TopExp_Explorer ex(s, TopAbs_EDGE); ex.More(); ex.Next())
  {
    const TopoDS_Edge& e = TopoDS::Edge(ex.Current());
    if (BRep_Tool::Degenerated(e))
      continue;
    double                  f, l;
    occ::handle<Geom_Curve> c = BRep_Tool::Curve(e, f, l);
    if (c.IsNull() || c->IsPeriodic())
      continue;
    const double nf = std::max(f, c->FirstParameter()), nl = std::min(l, c->LastParameter());
    if ((nf != f || nl != l) && nl > nf)
      b.Range(e, nf, nl);
  }
}

namespace
{
void write_step_impl(const OcShapeList& shapes, rust::Slice<const rust::String> names,
                     rust::Slice<const float> colors, rust::Slice<const bool> has_color,
                     rust::Str path, uint8_t schema, uint8_t file_unit, bool all_bsurfaces)
{
  const LockedSection locked_section_487;
  std::lock_guard<std::mutex> lock(xde_mutex());
  quiet_messenger();
  const std::string           p = path_str(path);
  if (shapes.items.empty())
    fail_invalid("nothing to export");
  occ::handle<XCAFApp_Application> app = XCAFApp_Application::GetApplication();
  occ::handle<TDocStd_Document>    doc;
  app->NewDocument("MDTV-XCAF", doc);
  if (doc.IsNull())
    fail_op("could not create XCAF document");
  occ::handle<XCAFDoc_ShapeTool> st = XCAFDoc_DocumentTool::ShapeTool(doc->Main());
  occ::handle<XCAFDoc_ColorTool> ct = XCAFDoc_DocumentTool::ColorTool(doc->Main());
  // Yards (file unit 100): OCCT has no such unit; the shapes go in a third
  // the size as feet and the file's foot unit becomes a yard (0.9144 m).
  const bool yard = file_unit == 100;
  gp_Trsf    third;
  third.SetScale(gp_Pnt(0, 0, 0), 1.0 / 3.0);
  for (size_t i = 0; i < shapes.items.size(); ++i)
  {
    require_non_null(shapes.items[i], "exported shape");
    TopoDS_Shape s = shapes.items[i];
    // A located part (a pattern instance sharing its seed's geometry) would
    // become an assembly instance of a "SOLID" product: bake the location.
    if (!s.Location().IsIdentity())
      s = BRepBuilderAPI_Transform(s.Located(TopLoc_Location()), s.Location().Transformation(), true).Shape();
    if (yard)
      s = BRepBuilderAPI_Transform(s, third, true).Shape();
    s = step_bsurfaces(compact_bspline_edges(step_forward_wires(step_direct_faces(s))), all_bsurfaces);
    TDF_Label l = st->AddShape(s, false);
    if (i < names.size() && !names[i].empty())
    {
      std::string n(names[i].data(), names[i].size());
      TDataStd_Name::Set(l, TCollection_ExtendedString(n.c_str(), true));
    }
    if (i < has_color.size() && has_color[i] && colors.size() >= 3 * (i + 1))
    {
      Quantity_Color c(colors[3 * i], colors[3 * i + 1], colors[3 * i + 2], Quantity_TOC_sRGB);
      ct->SetColor(l, c, XCAFDoc_ColorGen);
    }
  }
  STEPCAFControl_Writer w;
  w.SetColorMode(true);
  w.SetNameMode(true);
  // Shapes are in millimetres here (see io.rs); the file unit and schema are the user's.
  DESTEP_Parameters params;
  params.InitFromStatic();
  // One product per part (Onshape writes no assembly) and no p-curves.
  params.WriteAssembly       = DESTEP_Parameters::WriteMode_Assembly_Off;
  params.WriteSurfaceCurMode = false;
  // The shapes' greatest tolerance as the uncertainty (step_out.rs keeps
  // Onshape's 1e-8 m unless a part's is larger).
  params.WritePrecisionMode = DESTEP_Parameters::WriteMode_PrecisionMode_Greatest;
  switch (schema)
  {
    case 1:
      params.WriteSchema = DESTEP_Parameters::WriteMode_StepSchema_AP242DIS;
      break;
    case 2:
      params.WriteSchema = DESTEP_Parameters::WriteMode_StepSchema_AP214IS;
      break;
    case 3:
      params.WriteSchema = DESTEP_Parameters::WriteMode_StepSchema_AP203;
      break;
    default:
      break; // OCCT's default (AP214 IS)
  }
  if (yard)
    file_unit = UnitsMethods_LengthUnit_Foot;
  if (file_unit != 0)
    params.WriteUnit = static_cast<UnitsMethods_LengthUnit>(file_unit);
  bool ok = w.Perform(doc, p.c_str(), params);
  app->Close(doc);
  if (!ok)
    fail_io("could not write STEP file " + p);
  if (yard)
  {
    std::ifstream in(p, std::ios::binary);
    std::string   text((std::istreambuf_iterator<char>(in)), std::istreambuf_iterator<char>());
    in.close();
    // ( CONVERSION_BASED_UNIT('FOOT',#n) ... ) with #n = LENGTH_MEASURE_WITH_UNIT(304.8,#mm).
    const std::regex unit("CONVERSION_BASED_UNIT\\('FOOT'"), measure("LENGTH_MEASURE_WITH_UNIT\\((LENGTH_MEASURE\\()?304\\.8[0-9]*");
    if (!std::regex_search(text, unit) || !std::regex_search(text, measure))
      fail_io("could not write the yard unit in " + p);
    text = std::regex_replace(std::regex_replace(text, unit, "CONVERSION_BASED_UNIT('YARD'"), measure, "LENGTH_MEASURE_WITH_UNIT($01914.4");
    std::ofstream out(p, std::ios::binary | std::ios::trunc);
    out << text;
    if (!out)
      fail_io("could not write STEP file " + p);
  }
}

} // namespace

// ---------------------------------------------------------------- IGES

// Straight edges as lines (Onshape's Import › IGES postprocessing, "repairs linear edge translation"): an edge whose
// curve isn't a line but runs straight between its two vertices within `tol` becomes a line edge, its faces' p-curves
// refitted. The shape unchanged when nothing is straightened or the result doesn't check valid.
std::unique_ptr<OcShape> straighten_edges(const OcShape& s, double tol)
{
  require_non_null(s.shape, "shape");
  ShapeIMap es;
  TopExp::MapShapes(s.shape, TopAbs_EDGE, es);
  NCollection_IndexedDataMap<TopoDS_Shape, NCollection_List<TopoDS_Shape>, TopTools_ShapeMapHasher> ef;
  TopExp::MapShapesAndUniqueAncestors(s.shape, TopAbs_EDGE, TopAbs_FACE, ef);
  occ::handle<BRepTools_ReShape> rs(new BRepTools_ReShape);
  bool                           any = false;
  for (int i = 1; i <= es.Extent(); ++i)
  {
    const TopoDS_Edge e = TopoDS::Edge(es(i).Oriented(TopAbs_FORWARD));
    if (BRep_Tool::Degenerated(e) || BRepAdaptor_Curve(e).GetType() == GeomAbs_Line)
      continue;
    TopoDS_Vertex v0, v1;
    TopExp::Vertices(e, v0, v1);
    if (v0.IsNull() || v1.IsNull() || v0.IsSame(v1))
      continue;
    const gp_Pnt p0 = BRep_Tool::Pnt(v0), p1 = BRep_Tool::Pnt(v1);
    if (p0.Distance(p1) <= tol)
      continue;
    const gp_Lin      chord(p0, gp_Dir(gp_Vec(p0, p1)));
    BRepAdaptor_Curve c(e);
    bool              straight = true;
    for (int k = 1; k < 32 && straight; ++k)
      straight = chord.Distance(c.Value(c.FirstParameter() + (c.LastParameter() - c.FirstParameter()) * k / 32.0)) <= tol;
    if (!straight)
      continue;
    BRepBuilderAPI_MakeEdge mk(TopoDS::Vertex(v0.Oriented(TopAbs_FORWARD)), TopoDS::Vertex(v1.Oriented(TopAbs_FORWARD)));
    if (!mk.IsDone())
      continue;
    TopoDS_Edge  line = mk.Edge();
    const double dev  = std::max(tol, BRep_Tool::Tolerance(e));
    if (const NCollection_List<TopoDS_Shape>* fs = ef.Seek(e))
      for (NCollection_List<TopoDS_Shape>::Iterator f(*fs); f.More(); f.Next())
        ShapeFix_Edge().FixAddPCurve(line, TopoDS::Face(f.Value()), false, dev);
    BRep_Builder().UpdateEdge(line, dev);
    rs->Replace(e, line);
    any = true;
  }
  if (!any)
    return wrap(s.shape);
  const TopoDS_Shape out = rs->Apply(s.shape);
  if (BRepCheck_Analyzer(out).IsValid())
    return wrap(out);
  // A line's curve on a periodic face found a period off its neighbours' (a round's straight edge on its cylinder):
  // the wires' curves made to meet again, the topology as it was.
  ShapeFix_Shape fix(out);
  fix.Perform();
  const TopoDS_Shape fixed = fix.Shape();
  auto count = [](const TopoDS_Shape& x, TopAbs_ShapeEnum t) {
    ShapeIMap m;
    TopExp::MapShapes(x, t, m);
    return m.Extent();
  };
  const bool same = count(fixed, TopAbs_FACE) == count(out, TopAbs_FACE) && count(fixed, TopAbs_EDGE) == count(out, TopAbs_EDGE);
  return wrap(same && BRepCheck_Analyzer(fixed).IsValid() ? fixed : s.shape);
}

namespace
{
// A face's surface (its location applied), a rectangular trim taken off.
occ::handle<Geom_Surface> bare_surface(const TopoDS_Face& f)
{
  occ::handle<Geom_Surface> s = BRep_Tool::Surface(f);
  if (const occ::handle<Geom_RectangularTrimmedSurface> t = occ::down_cast<Geom_RectangularTrimmedSurface>(s); !t.IsNull())
    s = t->BasisSurface();
  return s;
}

// An edge's exact curve between two faces, its curves on them (same parameter), and its parameters at its first and
// last vertices (t0 > t1: the curve runs the other way).
struct ExactEdge
{
  occ::handle<Geom_Curve>   curve;
  occ::handle<Geom2d_Curve> on[2];
  double                    t0 = 0, t1 = 0;
};

// Two planes: their line. A plane and a linear extrusion of a non-rational B-spline: the basis curve carried along the
// extrusion onto the plane (an affine map, so its poles carried, the same knots), on the extrusion (u, v) = (t, the
// distance carried), on the plane the carried poles' (u, v). A plane and such an extrusion's offset (a sheet's other
// side): the same, from the basis curve's offset. Else none.
std::optional<ExactEdge> exact_between(const TopoDS_Edge& e, const TopoDS_Face (&f)[2])
{
  const occ::handle<Geom_Surface> s[2] = {bare_surface(f[0]), bare_surface(f[1])};
  const occ::handle<Geom_Plane>   pl[2] = {occ::down_cast<Geom_Plane>(s[0]), occ::down_cast<Geom_Plane>(s[1])};
  TopoDS_Vertex                   v0, v1;
  TopExp::Vertices(e, v0, v1);
  const gp_Pnt a = BRep_Tool::Pnt(v0), b = BRep_Tool::Pnt(v1);
  const double reach = std::max(1e-5, 10 * BRep_Tool::Tolerance(e));
  ExactEdge    x;
  if (!pl[0].IsNull() && !pl[1].IsNull())
  {
    const gp_Pln p0 = pl[0]->Pln(), p1 = pl[1]->Pln();
    const gp_XYZ n0 = p0.Axis().Direction().XYZ(), n1 = p1.Axis().Direction().XYZ();
    gp_XYZ       d  = n0.Crossed(n1);
    const double dd = d.SquareModulus();
    if (dd < 1e-12)
      return std::nullopt;
    const double c0 = n0.Dot(p0.Location().XYZ()), c1 = n1.Dot(p1.Location().XYZ()), k = n0.Dot(n1);
    const gp_XYZ o  = ((c0 - c1 * k) * n0 + (c1 - c0 * k) * n1) / dd;
    d.Normalize();
    if ((b.XYZ() - a.XYZ()).Dot(d) < 0)
      d.Reverse();
    x.t0    = (a.XYZ() - o).Dot(d);
    x.t1    = (b.XYZ() - o).Dot(d);
    x.curve = new Geom_Line(gp_Pnt(o), gp_Dir(d));
    for (int i = 0; i < 2; ++i)
    {
      const gp_Pln& p = i ? p1 : p0;
      double        u, v;
      ElSLib::Parameters(p, gp_Pnt(o), u, v);
      x.on[i] = new Geom2d_Line(gp_Pnt2d(u, v), gp_Dir2d(d.Dot(p.XAxis().Direction().XYZ()), d.Dot(p.YAxis().Direction().XYZ())));
    }
  }
  else
  {
    const int ip = pl[0].IsNull() ? 1 : 0;
    if (pl[ip].IsNull())
      return std::nullopt;
    occ::handle<Geom_Surface>                       other = s[1 - ip];
    const occ::handle<Geom_OffsetSurface>           off   = occ::down_cast<Geom_OffsetSurface>(other);
    if (!off.IsNull())
    {
      other = off->BasisSurface();
      if (const occ::handle<Geom_RectangularTrimmedSurface> t = occ::down_cast<Geom_RectangularTrimmedSurface>(other); !t.IsNull())
        other = t->BasisSurface();
    }
    const occ::handle<Geom_SurfaceOfLinearExtrusion> ext = occ::down_cast<Geom_SurfaceOfLinearExtrusion>(other);
    if (ext.IsNull())
      return std::nullopt;
    occ::handle<Geom_Curve> basis = ext->BasisCurve();
    if (const occ::handle<Geom_TrimmedCurve> t = occ::down_cast<Geom_TrimmedCurve>(basis); !t.IsNull())
      basis = t->BasisCurve();
    const gp_Pln pln = pl[ip]->Pln();
    const gp_XYZ n = pln.Axis().Direction().XYZ(), d = ext->Direction().XYZ(), o = pln.Location().XYZ();
    const double nd = n.Dot(d);
    // The range: the edge's ends as the surface's u (its own curve on it).
    double                          f0, l0;
    const occ::handle<Geom2d_Curve> old = BRep_Tool::CurveOnSurface(e, f[1 - ip], f0, l0);
    if (old.IsNull())
      return std::nullopt;
    if (std::abs(nd) < 1e-9)
    {
      // A plane along the extrusion: a ruling, the line along it through where the basis curve (or its offset)
      // crosses the plane; its parameter the surface's v.
      const occ::handle<Geom_Curve> cx = off.IsNull() ? basis : occ::handle<Geom_Curve>(new Geom_OffsetCurve(basis, off->Offset(), gp_Dir(d)));
      double                        t  = 0.5 * (old->Value(f0).X() + old->Value(l0).X());
      for (int it = 0; it < 50; ++it)
      {
        gp_Pnt p;
        gp_Vec dt;
        cx->D1(t, p, dt);
        const double h = n.Dot(p.XYZ() - o), slope = n.Dot(dt.XYZ());
        if (std::abs(slope) < 1e-12)
          return std::nullopt;
        t -= h / slope;
        if (std::abs(h) < 1e-15)
          break;
      }
      const gp_Pnt q = cx->Value(t);
      if (std::abs(n.Dot(q.XYZ() - o)) > 1e-12)
        return std::nullopt;
      x.t0       = old->Value(f0).Y();
      x.t1       = old->Value(l0).Y();
      x.curve    = new Geom_Line(q, gp_Dir(d));
      x.on[1 - ip] = new Geom2d_Line(gp_Pnt2d(t, 0), gp_Dir2d(0, 1));
      double pu, pv;
      ElSLib::Parameters(pln, q, pu, pv);
      x.on[ip] = new Geom2d_Line(gp_Pnt2d(pu, pv), gp_Dir2d(d.Dot(pln.XAxis().Direction().XYZ()), d.Dot(pln.YAxis().Direction().XYZ())));
    }
    else
    {
      x.t0 = old->Value(f0).X();
      x.t1 = old->Value(l0).X();
      // An extrusion's offset is the extrusion of its basis curve's offset (along the normal T x d, the same at every
      // v): that offset curve as a B-spline within 1e-10 m over the edge's range, then carried as a basis curve is.
      occ::handle<Geom_BSplineCurve> bs = occ::down_cast<Geom_BSplineCurve>(basis);
      if (!off.IsNull())
      {
        const double            lo = std::min(x.t0, x.t1), hi = std::max(x.t0, x.t1);
        GeomConvert_ApproxCurve fit(new Geom_TrimmedCurve(new Geom_OffsetCurve(basis, off->Offset(), gp_Dir(d)), lo, hi), 1e-10, GeomAbs_C2, 400, 9);
        if (!fit.HasResult() || fit.MaxError() > 1e-9)
          return std::nullopt;
        bs = fit.Curve();
      }
      if (bs.IsNull() || bs->IsRational() || bs->IsPeriodic())
        return std::nullopt;
      const int                    np = bs->NbPoles(), deg = bs->Degree();
      NCollection_Array1<gp_Pnt>   poles(1, np);
      NCollection_Array1<gp_Pnt2d> on_ext(1, np), on_plane(1, np);
      NCollection_Array1<double>   flat(1, np + deg + 1);
      bs->KnotSequence(flat);
      for (int i = 1; i <= np; ++i)
      {
        const gp_XYZ p = bs->Pole(i).XYZ();
        const double v = n.Dot(o - p) / nd;
        poles(i)       = gp_Pnt(p + v * d);
        // (u = t: the Greville abscissae as poles.)
        double g = 0;
        for (int j = i + 1; j <= i + deg; ++j)
          g += flat(j);
        on_ext(i) = gp_Pnt2d(g / deg, v);
        double pu, pv;
        ElSLib::Parameters(pln, poles(i), pu, pv);
        on_plane(i) = gp_Pnt2d(pu, pv);
      }
      NCollection_Array1<double> knots(1, bs->NbKnots());
      NCollection_Array1<int>    mults(1, bs->NbKnots());
      bs->Knots(knots);
      bs->Multiplicities(mults);
      x.curve      = new Geom_BSplineCurve(poles, knots, mults, deg);
      x.on[1 - ip] = new Geom2d_BSplineCurve(on_ext, knots, mults, deg);
      x.on[ip]     = new Geom2d_BSplineCurve(on_plane, knots, mults, deg);
    }
    if (std::min(x.t0, x.t1) < x.curve->FirstParameter() - 1e-9 || std::max(x.t0, x.t1) > x.curve->LastParameter() + 1e-9)
      return std::nullopt;
  }
  if (std::abs(x.t1 - x.t0) < 1e-9 || x.curve->Value(x.t0).Distance(a) > reach || x.curve->Value(x.t1).Distance(b) > reach)
    return std::nullopt;
  return x;
}

// Adjacent faces on one plane up to rounding put on one plane exactly, on a copy: a reader merges faces on one surface
// (live's import of its own cf-sheet-metal-model-plus sheet metal part: 58 faces; of ours 61, where three adjacent pairs'
// planes differed, by up to 0.75 um across a face). One plane: each face's vertices within 1e-6 m of the other's. None
// merges here.
TopoDS_Shape snap_coplanar(const TopoDS_Shape& in)
{
  auto pairs = [](const TopoDS_Shape& sh, bool any) {
    ShapeIMap fm;
    TopExp::MapShapes(sh, TopAbs_FACE, fm);
    NCollection_IndexedDataMap<TopoDS_Shape, NCollection_List<TopoDS_Shape>, TopTools_ShapeMapHasher> ef;
    TopExp::MapShapesAndUniqueAncestors(sh, TopAbs_EDGE, TopAbs_FACE, ef);
    std::vector<std::pair<int, int>> out;
    auto plane = [](const TopoDS_Face& f) {
      return f.Location().IsIdentity() ? occ::down_cast<Geom_Plane>(BRep_Tool::Surface(f)) : occ::handle<Geom_Plane>();
    };
    for (int i = 1; i <= ef.Extent(); ++i)
    {
      const NCollection_List<TopoDS_Shape>& fs = ef(i);
      if (fs.Extent() != 2 || fs.First().IsSame(fs.Last()))
        continue;
      const TopoDS_Face a = TopoDS::Face(fs.First()), b = TopoDS::Face(fs.Last());
      const occ::handle<Geom_Plane> pa = plane(a), pb = plane(b);
      if (pa.IsNull() || pb.IsNull())
        continue;
      const gp_Pln qa = pa->Pln(), qb = pb->Pln();
      const gp_XYZ na = qa.Axis().Direction().XYZ(), nb = qb.Axis().Direction().XYZ();
      // (The normals' angle by their cross product: 1 - cos rounds a 1e-9 rad tilt to 0.)
      const double dn = na.Crossed(nb).Modulus(), dd = std::abs(na.Dot(qb.Location().XYZ() - qa.Location().XYZ()));
      if (dn > 1e-3 || (!any && dn == 0 && dd == 0))
        continue;
      // One plane within 1e-6 m: each face's vertices that close to the other's plane.
      auto off = [](const TopoDS_Face& f, const gp_Pln& p) {
        double d = 0;
        for (TopExp_Explorer v(f, TopAbs_VERTEX); v.More(); v.Next())
          d = std::max(d, p.Distance(BRep_Tool::Pnt(TopoDS::Vertex(v.Current()))));
        return d;
      };
      if (off(b, qa) > 1e-6 || off(a, qb) > 1e-6)
        continue;
      out.emplace_back(fm.FindIndex(a), fm.FindIndex(b));
    }
    return std::make_pair(out, fm);
  };
  if (pairs(in, false).first.empty())
    return in;
  BRepBuilderAPI_Copy copy(in, true, false);
  const TopoDS_Shape  out = copy.Shape();
  const auto [ps, fm]     = pairs(out, true);
  // Faces joined by those pairs: each group on its first face's plane.
  std::vector<int> up(fm.Extent() + 1);
  for (int i = 0; i <= fm.Extent(); ++i)
    up[i] = i;
  std::function<int(int)> root = [&](int i) { return up[i] == i ? i : up[i] = root(up[i]); };
  for (const auto& [a, b] : ps)
  {
    const int ra = root(a), rb = root(b);
    up[std::max(ra, rb)] = std::min(ra, rb);
  }
  for (int i = 1; i <= fm.Extent(); ++i)
  {
    const int r = root(i);
    if (r == i)
      continue;
    const occ::handle<Geom_Plane> own = occ::down_cast<Geom_Plane>(BRep_Tool::Surface(TopoDS::Face(fm(i))));
    const gp_Pln                  ref = occ::down_cast<Geom_Plane>(BRep_Tool::Surface(TopoDS::Face(fm(r))))->Pln();
    gp_Ax3                        ax  = own->Position();
    gp_XYZ                        n   = ref.Axis().Direction().XYZ();
    if (n.Dot(ax.Direction().XYZ()) < 0)
      n.Reverse();
    // Its frame turned onto the reference's normal (handedness kept), its origin onto that plane.
    const gp_Vec turn = gp_Vec(ax.Direction()).Crossed(gp_Vec(n));
    if (turn.Magnitude() > 1e-15)
      ax.Rotate(gp_Ax1(ax.Location(), gp_Dir(turn)), std::asin(std::min(1.0, turn.Magnitude())));
    const gp_XYZ o = ax.Location().XYZ();
    ax.SetLocation(gp_Pnt(o - n * n.Dot(o - ref.Location().XYZ())));
    ax.SetDirection(gp_Dir(n));
    own->SetPosition(ax);
  }
  // The edges' tolerances to their faces' new planes (exact_edges then rebuilds the lines between them).
  BRepLib::UpdateTolerances(out, false);
  return BRepCheck_Analyzer(out).IsValid() ? out : in;
}
} // namespace

// Edges where two faces meet, rebuilt exact where the faces allow it (two planes; a plane and a B-spline extrusion):
// OCCT's approximated intersections lie up to 3e-5 m off their faces (PS-INEXACT-INTERSECTION-EDGES), and an exported
// file's readers refit them (live's import of a sheet metal part: 61 faces, its own 58). Their vertices move onto the
// exact ends. The shape unchanged when nothing is rebuilt or the result doesn't check valid.
std::unique_ptr<OcShape> exact_edges(const OcShape& s)
{
  require_non_null(s.shape, "shape");
  constexpr double   exact = 1e-7;
  const TopoDS_Shape shape = snap_coplanar(s.shape);
  ShapeIMap          es;
  TopExp::MapShapes(shape, TopAbs_EDGE, es);
  NCollection_IndexedDataMap<TopoDS_Shape, NCollection_List<TopoDS_Shape>, TopTools_ShapeMapHasher> ef, ve;
  TopExp::MapShapesAndUniqueAncestors(shape, TopAbs_EDGE, TopAbs_FACE, ef);
  TopExp::MapShapesAndUniqueAncestors(shape, TopAbs_VERTEX, TopAbs_EDGE, ve);
  struct Made
  {
    TopoDS_Edge edge;
    TopoDS_Face faces[2];
    ExactEdge   x;
  };
  std::vector<Made> made;
  for (int i = 1; i <= es.Extent(); ++i)
  {
    const TopoDS_Edge e = TopoDS::Edge(es(i).Oriented(TopAbs_FORWARD));
    if (BRep_Tool::Degenerated(e) || BRep_Tool::Tolerance(e) <= exact || !e.Location().IsIdentity())
      continue;
    TopoDS_Vertex v0, v1;
    TopExp::Vertices(e, v0, v1);
    const NCollection_List<TopoDS_Shape>* fs = ef.Seek(e);
    if (v0.IsNull() || v1.IsNull() || v0.IsSame(v1) || fs == nullptr || fs->Extent() != 2 || fs->First().IsSame(fs->Last()))
      continue;
    Made m{e, {TopoDS::Face(fs->First()), TopoDS::Face(fs->Last())}, {}};
    try
    {
      if (std::optional<ExactEdge> x = exact_between(e, m.faces))
      {
        m.x = *x;
        made.push_back(m);
      }
    }
    catch (const Standard_Failure&)
    {
    }
  }
  if (made.empty())
    return wrap(shape);
  // Each vertex at an exact edge's end: where those ends are.
  NCollection_IndexedDataMap<TopoDS_Shape, std::vector<gp_Pnt>, TopTools_ShapeMapHasher> ends;
  for (const Made& m : made)
  {
    TopoDS_Vertex v0, v1;
    TopExp::Vertices(m.edge, v0, v1);
    for (int k = 0; k < 2; ++k)
    {
      const TopoDS_Shape v = (k ? v1 : v0).Oriented(TopAbs_FORWARD);
      if (!ends.Contains(v))
        ends.Add(v, {});
      ends.ChangeFromKey(v).push_back(m.x.curve->Value(k ? m.x.t1 : m.x.t0));
    }
  }
  occ::handle<BRepTools_ReShape> rs(new BRepTools_ReShape);
  BRep_Builder                   bb;
  NCollection_DataMap<TopoDS_Shape, TopoDS_Vertex, TopTools_ShapeMapHasher> moved;
  for (int i = 1; i <= ends.Extent(); ++i)
  {
    const TopoDS_Vertex v = TopoDS::Vertex(ends.FindKey(i));
    gp_XYZ              sum(0, 0, 0);
    for (const gp_Pnt& p : ends(i))
      sum += p.XYZ();
    const gp_Pnt at(sum / double(ends(i).size()));
    // Its tolerance: to the exact ends, and to the other edges' ends there.
    double tol = exact;
    for (const gp_Pnt& p : ends(i))
      tol = std::max(tol, 1.001 * at.Distance(p));
    if (const NCollection_List<TopoDS_Shape>* es_v = ve.Seek(v))
      for (NCollection_List<TopoDS_Shape>::Iterator it(*es_v); it.More(); it.Next())
      {
        const TopoDS_Edge& e = TopoDS::Edge(it.Value());
        if (BRep_Tool::Degenerated(e) || std::any_of(made.begin(), made.end(), [&](const Made& m) { return m.edge.IsSame(e); }))
          continue;
        double                         f, l;
        const occ::handle<Geom_Curve> c = BRep_Tool::Curve(e, f, l);
        if (c.IsNull())
          continue;
        const double t = BRep_Tool::Parameter(v, e);
        tol            = std::max(tol, 1.001 * at.Distance(c->Value(t)) + BRep_Tool::Tolerance(e));
      }
    const TopoDS_Vertex nv = BRepBuilderAPI_MakeVertex(at);
    bb.UpdateVertex(nv, tol);
    moved.Bind(v, nv);
    rs->Replace(v, nv);
  }
  for (const Made& m : made)
  {
    TopoDS_Vertex v0, v1;
    TopExp::Vertices(m.edge, v0, v1);
    // Along its curve: from the vertex at the lower parameter (the edge reversed when that's its last).
    const bool  along = m.x.t0 < m.x.t1;
    TopoDS_Edge ne;
    bb.MakeEdge(ne, m.x.curve, exact);
    bb.Add(ne, moved.Find((along ? v0 : v1).Oriented(TopAbs_FORWARD)).Oriented(TopAbs_FORWARD));
    bb.Add(ne, moved.Find((along ? v1 : v0).Oriented(TopAbs_FORWARD)).Oriented(TopAbs_REVERSED));
    for (int k = 0; k < 2; ++k)
      bb.UpdateEdge(ne, m.x.on[k], m.faces[k], exact);
    bb.Range(ne, std::min(m.x.t0, m.x.t1), std::max(m.x.t0, m.x.t1));
    bb.SameParameter(ne, true);
    bb.SameRange(ne, true);
    rs->Replace(m.edge, along ? ne : TopoDS::Edge(ne.Reversed()));
  }
  const TopoDS_Shape out = rs->Apply(shape);
  return wrap(BRepCheck_Analyzer(out).IsValid() ? out : shape);
}

std::unique_ptr<OcShape> read_iges(rust::Str path)
{
  const LockedSection locked_section_578;
  std::lock_guard<std::mutex> lock(xde_mutex());
  quiet_messenger();
  const std::string           p = path_str(path);
  IGESControl_Reader          r;
  if (r.ReadFile(p.c_str()) != IFSelect_RetDone)
    fail_io("could not read IGES file " + p);
  r.TransferRoots();
  TopoDS_Shape s = r.OneShape();
  if (s.IsNull())
    fail_io("IGES file contains no shapes: " + p);
  refine_freeform_pcurves({s});
  return wrap(s);
}

// An IGES file's parts and placed instances when several of its roots are
// the same shape placed (subfigure instances: live's IGES export of an
// assembly, request 1755, round-trips as an Assembly); no instances
// otherwise. Names and colours through OCCT's XDE reader; the root's name is
// the file's sending product id. Parts in mm, placements in metres.
StepTree read_iges_tree(rust::Str path)
{
  const LockedSection         locked_section_iges_tree;
  std::lock_guard<std::mutex> lock(xde_mutex());
  quiet_messenger();
  const std::string p = path_str(path);
  StepTree          out;
  out.parts.shapes = std::make_unique<OcShapeList>();
  occ::handle<XCAFApp_Application> app = XCAFApp_Application::GetApplication();
  occ::handle<TDocStd_Document>    doc;
  app->NewDocument("MDTV-XCAF", doc);
  if (doc.IsNull())
    fail_io("could not read IGES file " + p);
  IGESCAFControl_Reader r;
  r.SetColorMode(true);
  r.SetNameMode(true);
  r.SetLayerMode(false);
  if (r.ReadFile(p.c_str()) != IFSelect_RetDone)
  {
    app->Close(doc);
    fail_io("could not read IGES file " + p);
  }
  // Onshape's (HOOPS) labels carry subscript 0, which OCCT would append
  // ("B17-29(0)"); live names the part "B17-29".
  const occ::handle<Interface_InterfaceModel> read = r.Model();
  for (int i = 1; !read.IsNull() && i <= read->NbEntities(); ++i)
    if (const occ::handle<IGESData_IGESEntity> e = occ::down_cast<IGESData_IGESEntity>(read->Value(i)); !e.IsNull() && e->HasShortLabel() && e->SubScriptNumber() == 0)
      e->SetLabel(e->ShortLabel(), -1);
  if (!r.Transfer(doc))
  {
    app->Close(doc);
    fail_io("could not read IGES file " + p);
  }
  // Each solid's name by its transferred shape, as live names it (1818):
  // its 8-character label (not a longer Name property, which XDE prefers),
  // or " DE" and its directory line when it has none. (XDE also leaves an
  // instanced solid unnamed: live's assembly IGES, 1755.)
  std::map<const TopoDS_TShape*, std::string> labelled;
  const occ::handle<Transfer_TransientProcess>& tp = r.WS()->TransferReader()->TransientProcess();
  for (int i = 1; !read.IsNull() && i <= read->NbEntities(); ++i)
    if (const occ::handle<IGESSolid_ManifoldSolid> e = occ::down_cast<IGESSolid_ManifoldSolid>(read->Value(i)); !e.IsNull())
      if (const occ::handle<Transfer_Binder> b = tp->Find(e); !b.IsNull())
        if (const TopoDS_Shape sh = TransferBRep::ShapeResult(b); !sh.IsNull())
        {
          std::string name;
          if (e->HasShortLabel())
          {
            TCollection_AsciiString n = e->ShortLabel()->String();
            n.LeftAdjust();
            n.RightAdjust();
            name = n.ToCString();
          }
          if (name.empty())
          {
            const std::string de = std::to_string(2 * i - 1);
            name = " DE" + std::string(de.size() < 9 ? 9 - de.size() : 0, ' ') + de;
          }
          labelled[sh.TShape().get()] = name;
        }
  occ::handle<XCAFDoc_ShapeTool>  st = XCAFDoc_DocumentTool::ShapeTool(doc->Main());
  occ::handle<XCAFDoc_ColorTool>  ct = XCAFDoc_DocumentTool::ColorTool(doc->Main());
  NCollection_Sequence<TDF_Label> roots;
  st->GetFreeShapes(roots);
  // Roots by their unlocated shape.
  NCollection_IndexedMap<TopoDS_Shape, TopTools_ShapeMapHasher> protos;
  std::vector<int>                                              part_of;
  for (int i = 1; i <= roots.Length(); ++i)
  {
    const TopoDS_Shape s = XCAFDoc_ShapeTool::GetShape(roots(i));
    part_of.push_back(s.IsNull() ? -1 : protos.Add(s.Located(TopLoc_Location())) - 1);
  }
  std::vector<Leaf> parts;
  const bool        shared = protos.Extent() > 0 && protos.Extent() < roots.Length();
  // Separate shapes: each a part, named and coloured (no instances).
  for (int i = 1; i <= roots.Length() && !shared; ++i)
    collect(st, ct, roots(i), TopLoc_Location(), std::string(), false, Quantity_Color(), parts, 0);
  // A subfigure of several labelled solids (live's IGES of a subassembly: a 308 of "Part 2" and "Part 3" placed by
  // one 408) is each solid a part of its own, named by its label, in the definition's order, as live imports it.
  if (!shared && !labelled.empty())
  {
    std::vector<Leaf> split;
    for (auto& l : parts)
    {
      std::vector<TopoDS_Shape> solids;
      for (TopExp_Explorer ex(l.shape, TopAbs_SOLID); ex.More(); ex.Next())
        solids.push_back(ex.Current());
      const bool each_named = solids.size() > 1 && std::all_of(solids.begin(), solids.end(), [&](const TopoDS_Shape& x) { return labelled.count(x.TShape().get()) > 0; });
      if (l.shape.ShapeType() != TopAbs_COMPOUND || !each_named)
      {
        split.push_back(std::move(l));
        continue;
      }
      ShapeIMap faces;
      TopExp::MapShapes(l.shape, TopAbs_FACE, faces);
      for (const TopoDS_Shape& x : solids)
      {
        Leaf one;
        one.shape    = x;
        one.name     = labelled[x.TShape().get()];
        one.hasColor = ct->GetColor(x, XCAFDoc_ColorGen, one.color) || ct->GetColor(x, XCAFDoc_ColorSurf, one.color);
        if (!one.hasColor)
        {
          one.hasColor = l.hasColor;
          one.color    = l.color;
        }
        ShapeIMap own;
        TopExp::MapShapes(x, TopAbs_FACE, own);
        for (const auto& [i, fc] : l.faceColors)
          if (const int k = own.FindIndex(faces(i + 1)); k > 0)
            one.faceColors.emplace_back(k - 1, fc);
        split.push_back(std::move(one));
      }
    }
    parts = std::move(split);
  }
  if (shared)
    parts.resize((size_t)protos.Extent());
  std::vector<bool> seen((size_t)protos.Extent(), false);
  for (int i = 1; i <= roots.Length() && shared; ++i)
  {
    const int k = part_of[(size_t)i - 1];
    if (k < 0)
      continue;
    const TopoDS_Shape s = XCAFDoc_ShapeTool::GetShape(roots(i));
    if (!seen[(size_t)k])
    {
      seen[(size_t)k] = true;
      Leaf& leaf      = parts[(size_t)k];
      leaf.shape      = protos(k + 1);
      // The solid's own label (an instance's is XDE's link, "=>[0:1:1:4]").
      TDF_Label ref;
      leaf.name = XCAFDoc_ShapeTool::GetReferredShape(roots(i), ref) ? label_name(ref) : label_name(roots(i));
      leaf.hasColor   = label_color(ct, roots(i), TopoDS_Shape(), leaf.color);
      // Else its solid's (an IGES solid points to its colour definition).
      for (TopExp_Explorer ex(leaf.shape, TopAbs_SOLID); ex.More() && !leaf.hasColor; ex.Next())
        leaf.hasColor = ct->GetColor(ex.Current(), XCAFDoc_ColorGen, leaf.color) || ct->GetColor(ex.Current(), XCAFDoc_ColorSurf, leaf.color);
      sub_colors(ct, roots(i), leaf.shape, leaf);
    }
    const gp_Trsf t = s.Location().Transformation();
    PvzInstance   inst;
    inst.part = (uint32_t)k;
    inst.name = rust::String(label_name(roots(i)));
    for (int row = 1; row <= 3; ++row)
      for (int c = 1; c <= 4; ++c)
        inst.transform.push_back(c == 4 ? t.Value(row, c) * 1e-3 : t.Value(row, c));
    out.instances.push_back(std::move(inst));
  }
  occ::handle<IGESData_IGESModel> model = occ::down_cast<IGESData_IGESModel>(r.WS()->Model());
  std::string                     root;
  if (!model.IsNull() && !model->GlobalSection().SendName().IsNull())
    root = model->GlobalSection().SendName()->ToCString();
  out.root = rust::String(root);
  for (auto& inst : out.instances)
    inst.root = rust::String(root);
  for (const auto& l : parts)
  {
    // XDE names a solid without a label after its type ("SOLID"; qa
    // IGES-IMPORT-NAME-SOLID) or its link ("=>[0:1:1:4]"): no name.
    bool made_up = false;
    for (const char* t : {"COMPOUND", "COMPSOLID", "SOLID", "SHELL", "FACE", "WIRE", "EDGE", "VERTEX", "SHAPE"})
      made_up = made_up || l.name == t || l.name.rfind("=>", 0) == 0;
    std::string name = made_up ? std::string() : l.name;
    for (TopExp_Explorer ex(l.shape, TopAbs_SOLID); !labelled.empty();)
    {
      // The part itself, else its (first) solid: a subfigure is a compound.
      const TopoDS_Shape& sh = ex.More() ? ex.Current() : l.shape;
      if (const auto at = labelled.find(l.shape.TShape().get()); at != labelled.end())
        name = at->second;
      else if (const auto at2 = labelled.find(sh.TShape().get()); at2 != labelled.end())
        name = at2->second;
      break;
    }
    out.parts.shapes->items.push_back(l.shape);
    out.parts.names.push_back(rust::String(name));
    double r_, g_, b_;
    l.color.Values(r_, g_, b_, Quantity_TOC_sRGB);
    out.parts.colors.push_back((float)r_);
    out.parts.colors.push_back((float)g_);
    out.parts.colors.push_back((float)b_);
    out.parts.has_color.push_back(l.hasColor);
    for (const auto& [face, fc] : l.faceColors)
    {
      double fr, fg, fb;
      fc.Values(fr, fg, fb, Quantity_TOC_sRGB);
      out.parts.face_part.push_back((uint32_t)(out.parts.names.size() - 1));
      out.parts.face_index.push_back((uint32_t)face);
      out.parts.face_colors.push_back((float)fr);
      out.parts.face_colors.push_back((float)fg);
      out.parts.face_colors.push_back((float)fb);
    }
    for (const auto& [solid, sc] : l.solidColors)
    {
      double sr, sg, sb;
      sc.Values(sr, sg, sb, Quantity_TOC_sRGB);
      out.parts.solid_color_part.push_back((uint32_t)(out.parts.names.size() - 1));
      out.parts.solid_color_index.push_back((uint32_t)solid);
      for (const double v : {sr, sg, sb})
        out.parts.solid_colors.push_back((float)v);
    }
  }
  app->Close(doc);
  refine_freeform_pcurves(out.parts.shapes->items);
  return out;
}

// Each part as Onshape's IGES (HOOPS) names and colours it (live
// qa5-iges-header.igs, dx-big-asm.igs): its name in the 8-character labels of
// its manifold solid (186), edge list (504) and vertex list (502), which
// readers take as the part's name; its colour a Color Definition (314,
// "COLOR", RGB in percent) the solid and its faces point to, one per colour.
// Returns each part's top entity (null where it has none).
std::vector<occ::handle<IGESData_IGESEntity>> name_iges_solids(IGESControl_Writer& w, const std::vector<TopoDS_Shape>& shapes, rust::Slice<const rust::String> names,
                                                              rust::Slice<const double> colours)
{
  const occ::handle<Transfer_FinderProcess>& fp = w.TransferProcess();
  std::map<std::array<double, 3>, occ::handle<IGESGraph_Color>> defined;
  std::vector<occ::handle<IGESData_IGESEntity>>                 out;
  for (size_t i = 0; i < shapes.size(); ++i)
  {
    const auto [name, rgb] = name_colour(names, colours, i);
    out.push_back(occ::down_cast<IGESData_IGESEntity>(fp->FindTransient(TransferBRep::ShapeMapper(fp, shapes[i]))));
    const occ::handle<IGESSolid_ManifoldSolid> solid = occ::down_cast<IGESSolid_ManifoldSolid>(out.back());
    if (solid.IsNull())
      continue;
    const occ::handle<IGESSolid_Shell> shell = solid->Shell();
    if (!name.empty())
    {
      // Right-aligned, subscript 0, as live's ("  Part 1       0").
      const std::string                           cut   = name.substr(0, 8);
      const occ::handle<TCollection_HAsciiString> label = new TCollection_HAsciiString((std::string(8 - cut.size(), ' ') + cut).c_str());
      solid->SetLabel(label, 0);
      // The whole name as a Name property (406 form 15) the solid points
      // to, as live's (readers take the label; live 1818).
      occ::handle<IGESBasic_Name> full = new IGESBasic_Name();
      full->Init(1, new TCollection_HAsciiString(name.c_str()));
      w.Model()->AddEntity(full);
      solid->AddProperty(full);
      if (!shell.IsNull() && shell->NbFaces() > 0 && shell->Face(1)->NbLoops() > 0 && shell->Face(1)->Loop(1)->NbEdges() > 0)
        if (const occ::handle<IGESSolid_EdgeList> edges = occ::down_cast<IGESSolid_EdgeList>(shell->Face(1)->Loop(1)->Edge(1)); !edges.IsNull())
        {
          edges->SetLabel(label, 0);
          if (!edges->StartVertexList(1).IsNull())
            edges->StartVertexList(1)->SetLabel(label, 0);
        }
    }
    if (!rgb)
      continue;
    const std::array<double, 3> key{rgb[0], rgb[1], rgb[2]};
    occ::handle<IGESGraph_Color>& colour = defined[key];
    if (colour.IsNull())
    {
      colour = new IGESGraph_Color();
      colour->Init(100.0 * rgb[0], 100.0 * rgb[1], 100.0 * rgb[2], new TCollection_HAsciiString("COLOR"));
      w.Model()->AddEntity(colour);
    }
    solid->InitColor(colour);
    for (int f = 1; !shell.IsNull() && f <= shell->NbFaces(); ++f)
      shell->Face(f)->InitColor(colour);
  }
  return out;
}

// The parts to an IGES writer in BRep mode, each with its long splines cut
// to the parts its edges use; the shapes written.
// Compatibility mode as live's (live-opt-compat.igs: 128 / 126 / 102 only, no face of revolution over 180 degrees,
// a closed face in halves): every surface and curve a B-spline.
TopoDS_Shape iges_compat_shape(const TopoDS_Shape& in)
{
  ShapeUpgrade_ShapeDivideAngle a(M_PI, BRepBuilderAPI_Copy(in, true, false).Shape());
  a.Perform();
  ShapeUpgrade_ShapeDivideClosed d(a.Result());
  d.SetNbSplitPoints(1);
  d.Perform();
  const TopoDS_Shape split = d.Result();
  try
  {
    BRepBuilderAPI_NurbsConvert conv(split, true);
    if (conv.IsDone())
      return conv.Shape();
  }
  catch (const Standard_Failure&)
  {
  }
  ShapeFix_Shape fix(split);
  fix.Perform();
  BRepBuilderAPI_NurbsConvert conv(fix.Shape(), true);
  if (!conv.IsDone())
    fail_op("IGES: NURBS conversion failed");
  return conv.Shape();
}

std::vector<TopoDS_Shape> add_iges_parts(IGESControl_Writer& w, const OcShapeList& shapes, bool compat = false)
{
  if (shapes.items.empty())
    fail_invalid("nothing to export");
  std::vector<TopoDS_Shape> written;
  for (const auto& s : shapes.items)
  {
    require_non_null(s, "exported shape");
    written.push_back(compat ? iges_compat_shape(s) : step_bsurfaces(compact_bspline_edges(s), false));
    w.AddShape(written.back());
  }
  w.ComputeModel();
  return written;
}

// IGES 5.1 laid out as Onshape's (HOOPS Exchange) export (live "qa5 iges
// header"): a Start line "File generated by <system> Version <v>", the
// Global section's product ids = the file name without extension, file name,
// system and version, 32/24/8/56/15 number limits, unit MM (flag 2), line
// weights 1000 / 1., dates YYMMDD.HHMMSS (UTC), resolution 1e-5, max
// coordinate 1e6, no author or organization; sequence numbers right-aligned
// ("S      1", not "S0000001").
void write_iges_file(IGESControl_Writer& w, const std::string& p, rust::Str system, rust::Str version)
{
  const std::string sys(system.data(), system.size()), ver(version.data(), version.size());
  std::string       file = p.substr(p.find_last_of("/\\") == std::string::npos ? 0 : p.find_last_of("/\\") + 1);
  const std::string stem = file.substr(0, file.rfind('.') == std::string::npos ? file.size() : file.rfind('.'));
  auto              h    = [](const std::string& t) { return new TCollection_HAsciiString(t.c_str()); };
  char              date[32];
  {
    const std::time_t now = std::time(nullptr);
    std::tm           tm{};
#ifdef _WIN32
    gmtime_s(&tm, &now);
#else
    gmtime_r(&now, &tm);
#endif
    std::strftime(date, sizeof date, "%y%m%d.%H%M%S", &tm);
  }
  const occ::handle<IGESData_IGESModel>& model = w.Model();
  IGESData_GlobalSection                 g     = model->GlobalSection();
  g.SetSendName(h(stem));
  g.SetFileName(h(file));
  g.SetSystemId(h(sys));
  g.SetInterfaceVersion(h(ver));
  g.SetIntegerBits(32);
  g.SetMaxPower10Single(24);
  g.SetMaxDigitsSingle(8);
  g.SetMaxPower10Double(56);
  g.SetMaxDigitsDouble(15);
  g.SetReceiveName(h(stem));
  g.SetScale(1.0);
  g.SetUnitFlag(2);
  g.SetUnitName(h("MM"));
  g.SetLineWeightGrad(1000);
  g.SetMaxLineWeight(1.0);
  g.SetDate(h(date));
  g.SetResolution(1e-5);
  g.SetMaxCoord(1e6);
  g.SetAuthorName(h(""));
  g.SetCompanyName(h(""));
  g.SetIGESVersion(9);
  g.SetDraftingStandard(0);
  g.SetLastChangeDate(h(date));
  model->SetGlobalSection(g);
  model->ClearStartSection();
  // (OCCT drops empty start lines: a space keeps the blank ones.)
  model->AddStartLine(" ");
  model->AddStartLine(("File generated by " + sys + " Version " + ver).c_str());
  model->AddStartLine(" ");
  std::ostringstream os;
  if (!w.Write(os))
    fail_io("could not write IGES file " + p);
  // The Global section exactly as Onshape's: explicit delimiters, D
  // exponents, 25 parameters (no empty application protocol).
  auto holl = [](const std::string& t) { return std::to_string(t.size()) + "H" + t; };
  const std::string global = "1H,,1H;," + holl(stem) + "," + holl(file) + "," + holl(sys) + "," + holl(ver) + ",32,24,8,56,15," + holl(stem) +
                             ",1.,2,2HMM,1000,1.,13H" + date + ",1D-05,1000000.,,,9,0,13H" + date + ";";
  // Records of 80 columns: sequence numbers right-aligned (as Onshape's),
  // the G section rebuilt, the T counts to match.
  std::istringstream in(os.str());
  std::string        line, out;
  int                counts[5] = {0, 0, 0, 0, 0}; // S G D P T
  auto               record    = [&](const std::string& body, char section) {
    const int i = std::string("SGDPT").find(section);
    const std::string n = std::to_string(++counts[i]);
    std::string       r = body.substr(0, 72);
    r.resize(72, ' ');
    out += r + section + std::string(7 - n.size(), ' ') + n + "\n";
  };
  bool global_done = false;
  while (std::getline(in, line))
  {
    if (!line.empty() && line.back() == '\r')
      line.pop_back();
    if (line.size() < 73)
      continue;
    const char section = line[72];
    if (section == 'G')
    {
      if (!global_done)
        for (size_t at = 0; at < global.size(); at += 72)
          record(global.substr(at, 72), 'G');
      global_done = true;
      continue;
    }
    if (section == 'T')
    {
      auto f = [](char c, int n) { const std::string s = std::to_string(n); return std::string(1, c) + std::string(7 - s.size(), ' ') + s; };
      record(f('S', counts[0]) + f('G', counts[1]) + f('D', counts[2]) + f('P', counts[3]), 'T');
      continue;
    }
    if (section == 'P')
    {
      // The directory back-pointer right-aligned (OCCT pads it with zeros).
      std::string body = line.substr(0, 72);
      for (size_t c = 65; c + 1 < 72 && body[c] == '0'; ++c)
        body[c] = ' ';
      record(body, section);
    }
    else if (section == 'S' || section == 'D')
      record(line.substr(0, 72), section);
  }
  std::ofstream f(p, std::ios::binary);
  f << out;
  if (!f)
    fail_io("could not write IGES file " + p);
}

// `trimmed`: the dialog's "Use compatibility mode for surfaces and curves", each face a Trimmed Surface (144) and no
// Manifold Solid (186), as live's (exchange batch 1, 11-20).
void write_iges(const OcShapeList& shapes, rust::Slice<const rust::String> names, rust::Slice<const double> colours, rust::Str path, rust::Str system,
                rust::Str version, bool trimmed)
{
  const LockedSection locked_section_600;
  std::lock_guard<std::mutex> lock(xde_mutex());
  quiet_messenger();
  IGESControl_Writer w("MM", trimmed ? 0 : 1);
  name_iges_solids(w, add_iges_parts(w, shapes, trimmed), names, colours);
  write_iges_file(w, path_str(path), system, version);
}

// An assembly as Onshape's IGES export writes one (live 1755
// dx-big-asm.igs): each part once, its solid in a Subfigure Definition (308)
// with both marked dependent, and each instance a Singular Subfigure
// Instance (408) placed by a Transformation Matrix (124). `tf`: 12 numbers an
// instance (3 rows of rotation and translation, mm).
void write_iges_assembly(const OcShapeList& shapes, rust::Slice<const rust::String> names, rust::Slice<const double> colours, rust::Slice<const uint32_t> part,
                         rust::Slice<const double> tf, rust::Str path, rust::Str system, rust::Str version)
{
  const LockedSection locked_section_iges_asm;
  std::lock_guard<std::mutex> lock(xde_mutex());
  quiet_messenger();
  IGESControl_Writer                                   w("MM", 1);
  const occ::handle<IGESData_IGESModel>&               model = w.Model();
  std::vector<occ::handle<IGESBasic_SubfigureDef>>     defs;
  for (const occ::handle<IGESData_IGESEntity>& e : name_iges_solids(w, add_iges_parts(w, shapes), names, colours))
  {
    if (e.IsNull())
      fail_io("could not write a part to IGES");
    e->InitStatus(0, 2, 2, 1);
    occ::handle<NCollection_HArray1<occ::handle<IGESData_IGESEntity>>> members = new NCollection_HArray1<occ::handle<IGESData_IGESEntity>>(1, 1);
    members->SetValue(1, e);
    occ::handle<IGESBasic_SubfigureDef> def = new IGESBasic_SubfigureDef();
    def->Init(1, occ::handle<TCollection_HAsciiString>(), members);
    def->InitStatus(0, 2, 2, 1);
    model->AddEntity(def);
    defs.push_back(def);
  }
  if (tf.size() != 12 * part.size())
    fail_invalid("instance transforms");
  for (size_t i = 0; i < part.size(); ++i)
  {
    if (part[i] >= defs.size())
      fail_invalid("instance part");
    occ::handle<NCollection_HArray2<double>> m = new NCollection_HArray2<double>(1, 3, 1, 4);
    for (int r = 0; r < 3; ++r)
      for (int c = 0; c < 4; ++c)
        m->SetValue(r + 1, c + 1, tf[12 * i + 4 * (size_t)r + (size_t)c]);
    occ::handle<IGESGeom_TransformationMatrix> place = new IGESGeom_TransformationMatrix();
    place->Init(m);
    place->InitStatus(0, 1, 2, 0);
    model->AddEntity(place);
    occ::handle<IGESBasic_SingularSubfigure> inst = new IGESBasic_SingularSubfigure();
    inst->Init(defs[part[i]], gp_XYZ(0., 0., 0.), true, 1.);
    inst->InitTransf(place);
    inst->InitStatus(0, 0, 0, 1);
    model->AddEntity(inst);
  }
  write_iges_file(w, path_str(path), system, version);
}

// A part's faces whose loops touch split into the areas they bound, as live's import makes them (Parasolid: a loop
// touches another only at a shared vertex; shell corpus 1b21da33's step ring is 2 faces of 2 edges). A general fuse of
// those faces alone with a vertex at each touch; the edges it splits go to the faces next to them too. The part as it
// was when no face splits, or the result isn't one valid part like it.
OpOut op_split_touching_loops(const OcShape& s)
{
  require_non_null(s.shape, "shape");
  BOPAlgo_Builder gf;
  ShapeIMap       touched;
  for (TopExp_Explorer x(s.shape, TopAbs_FACE); x.More(); x.Next())
  {
    const std::vector<gp_Pnt> points = loop_touch_points(TopoDS::Face(x.Current()));
    if (points.empty() || touched.Contains(x.Current()))
      continue;
    touched.Add(x.Current());
    gf.AddArgument(x.Current());
    for (const gp_Pnt& p : points)
      gf.AddArgument(BRepBuilderAPI_MakeVertex(p).Vertex());
  }
  const auto unchanged = [&] { return make_result({s.shape}, s.shape, nullptr); };
  if (touched.IsEmpty())
    return unchanged();
  gf.SetRunParallel(false);
  gf.SetNonDestructive(true);
  gf.Perform();
  if (gf.HasErrors())
    return unchanged();

  occ::handle<BRepTools_ReShape> rs   = new BRepTools_ReShape;
  occ::handle<BRepTools_History> hist = new BRepTools_History;
  const auto area = [](const TopoDS_Shape& f) { GProp_GProps g; BRepGProp::SurfaceProperties(f, g); return g.Mass(); };
  ShapeIMap split;
  double    area_before = 0, area_after = 0;
  BRep_Builder b;
  for (int i = 1; i <= touched.Extent(); ++i)
  {
    const NCollection_List<TopoDS_Shape>& im = gf.Modified(touched(i));
    if (im.Extent() < 2)
      continue;
    split.Add(touched(i));
    area_before += area(touched(i));
    TopoDS_Compound c;
    b.MakeCompound(c);
    for (NCollection_List<TopoDS_Shape>::Iterator it(im); it.More(); it.Next())
    {
      b.Add(c, it.Value());
      hist->AddModified(touched(i), it.Value());
      area_after += area(it.Value());
    }
    rs->Replace(touched(i), c);
  }
  if (split.IsEmpty())
    return unchanged();

  // The edges split, all their pieces (a piece where two loops ran together bounds no area but stays between the
  // faces next to it), with curves on those faces.
  NCollection_IndexedDataMap<TopoDS_Shape, NCollection_List<TopoDS_Shape>, TopTools_ShapeMapHasher> edge_faces;
  TopExp::MapShapesAndAncestors(s.shape, TopAbs_EDGE, TopAbs_FACE, edge_faces);
  const occ::handle<IntTools_Context>& ctx = gf.Context();
  for (int i = 1; i <= split.Extent(); ++i)
  {
    for (TopExp_Explorer x(split(i), TopAbs_EDGE); x.More(); x.Next())
    {
      const TopoDS_Edge e = TopoDS::Edge(x.Current().Oriented(TopAbs_FORWARD));
      if (rs->IsRecorded(e) || !gf.Images().IsBound(e))
        continue;
      const NCollection_List<TopoDS_Shape>& im = gf.Images().Find(e);
      if (im.Extent() == 1 && im.First().IsSame(e))
        continue;
      TopoDS_Compound pieces;
      b.MakeCompound(pieces);
      for (NCollection_List<TopoDS_Shape>::Iterator it(im); it.More(); it.Next())
      {
        TopoDS_Edge piece = TopoDS::Edge(it.Value());
        if (BOPTools_AlgoTools::IsSplitToReverse(piece, e, ctx))
          piece.Reverse();
        b.Add(pieces, piece);
        for (NCollection_List<TopoDS_Shape>::Iterator nf(edge_faces.FindFromKey(e)); nf.More(); nf.Next())
        {
          const TopoDS_Face n = TopoDS::Face(nf.Value());
          if (!split.Contains(n) && !BOPTools_AlgoTools2D::HasCurveOnSurface(piece, n))
            BOPTools_AlgoTools2D::BuildPCurveForEdgeOnFace(piece, n, ctx);
        }
      }
      rs->Replace(e, pieces);
    }
    for (TopExp_Explorer x(split(i), TopAbs_VERTEX); x.More(); x.Next())
    {
      const TopoDS_Shape                    v  = x.Current().Oriented(TopAbs_FORWARD);
      const NCollection_List<TopoDS_Shape>& im = gf.Modified(v);
      if (im.Extent() == 1 && !rs->IsRecorded(v))
        rs->Replace(v, im.First().Oriented(TopAbs_FORWARD));
    }
  }
  const TopoDS_Shape out = rs->Apply(s.shape);

  TopoDS_Compound changed;
  b.MakeCompound(changed);
  for (int i = 1; i <= split.Extent(); ++i)
    for (NCollection_List<TopoDS_Shape>::Iterator it(hist->Modified(split(i))); it.More(); it.Next())
      b.Add(changed, it.Value());
  for (TopExp_Explorer x(s.shape, TopAbs_FACE); x.More(); x.Next())
  {
    const TopoDS_Shape n = rs->Value(x.Current());
    if (split.Contains(x.Current()) || n.IsSame(x.Current()))
      continue;
    hist->AddModified(x.Current(), n);
    b.Add(changed, n);
  }
  const auto count = [](const TopoDS_Shape& x, TopAbs_ShapeEnum t) { ShapeIMap m; TopExp::MapShapes(x, t, m); return m.Extent(); };
  const auto free_edges = [](const TopoDS_Shape& x) {
    NCollection_IndexedDataMap<TopoDS_Shape, NCollection_List<TopoDS_Shape>, TopTools_ShapeMapHasher> m;
    TopExp::MapShapesAndAncestors(x, TopAbs_EDGE, TopAbs_FACE, m);
    int n = 0;
    for (int i = 1; i <= m.Extent(); ++i)
      n += m(i).Extent() == 1 && !BRep_Tool::Degenerated(TopoDS::Edge(m.FindKey(i)));
    return n;
  };
  const bool same = out.ShapeType() == s.shape.ShapeType() && count(out, TopAbs_SOLID) == count(s.shape, TopAbs_SOLID)
                    && count(out, TopAbs_SHELL) == count(s.shape, TopAbs_SHELL)
                    && count(out, TopAbs_FACE) > count(s.shape, TopAbs_FACE) && free_edges(out) == free_edges(s.shape);
  if (!same || std::abs(area_after - area_before) > 1e-2 * area_before || !BRepCheck_Analyzer(changed).IsValid())
    return unchanged();
  return make_result({s.shape}, out, hist.get());
}

} // namespace noshape
