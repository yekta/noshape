// Parasolid transmit files (XT): writer for text (.x_t) and neutral binary
// (.x_b), schema SCH_1200000_12006, the version the published "Parasolid XT
// Format Reference" asks external writers to use (every later Parasolid
// reads it).
//
// Each shape becomes a body. A solid body has the infinite void region, one
// solid region per OCCT solid and one void region per cavity; every face is a
// back face of its solid region's shell and a front face of the void side's
// shell. Surfaces and curves are written as planes, cylinders, cones,
// spheres, tori, lines, circles and ellipses where they are, otherwise as
// non-periodic B-splines; surfaces of revolution are spun surfaces (periodic
// like Parasolid's own: a revolved spline is one face, Onshape G21), extruded
// ellipses and splines are swept surfaces (Parasolid's own), other surfaces
// of extrusion and offset are converted first (same parameterisation), a
// face going round a B-spline surface that is periodic (or closed with a
// tangent seam) has it periodic (live's smooth loft), and other faces closed
// on a B-spline surface are split (an XT B-surface attached to a face may be
// periodic, not closed). Seam and degenerate edges of the periodic surfaces
// are dropped: an XT cylinder face is bounded by its two circles alone.
//
// Edges whose curve lies on both faces within Parasolid's precision (1e-8 m)
// are accurate. OCCT's approximated intersections (crossing cylinders: 4e-8)
// get a curve refitted through exact intersection points, as Parasolid's own
// intersection edges are exact (Onshape G21: the tolerant edges cost +0.03 mm³
// on the crossing cylinders' volume). Edges that still miss are tolerant: no
// edge curve, each fin carries a trimmed SP-curve (the OCCT pcurve on the XT
// surface), and their vertices are tolerant too. Accurate edges at tolerant
// vertices carry trimmed curves.
//
// Senses: an edge runs along its curve; the face normal is the outward normal
// (solid) or the OCCT face normal (sheet), and face->sense says whether it
// agrees with the XT surface's natural normal (computed from the XT
// definition: a cone's points away from its axis). Fins follow the OCCT edge
// orientation in the face, which keeps the face on their left.

#include "internal.hpp"

#include <algorithm>

#include <BRepAdaptor_Surface.hxx>
#include <BRepBuilderAPI_Copy.hxx>
#include <BRepTools_Modifier.hxx>
#include <BRepTools_Modification.hxx>
#include <Geom_OffsetSurface.hxx>
#include <ShapeCustom_SweptToElementary.hxx>
#include <BRepClass3d.hxx>
#include <BRepLProp_SLProps.hxx>
#include <BRepTools.hxx>
#include <TopoDS_Iterator.hxx>
#include <BRep_Tool.hxx>
#include <Bnd_Box.hxx>
#include <Poly_Triangulation.hxx>
#include <Geom2dConvert.hxx>
#include <Geom2d_BSplineCurve.hxx>
#include <Geom2d_TrimmedCurve.hxx>
#include <GeomConvert.hxx>
#include <Geom_BSplineCurve.hxx>
#include <Geom_BSplineSurface.hxx>
#include <Geom_Circle.hxx>
#include <BRepBuilderAPI_MakeEdge.hxx>
#include <ElCLib.hxx>
#include <ShapeFix_Edge.hxx>
#include <gp_Lin.hxx>
#include <Geom_ConicalSurface.hxx>
#include <Geom_CylindricalSurface.hxx>
#include <Geom_Ellipse.hxx>
#include <Geom_Line.hxx>
#include <Geom_Plane.hxx>
#include <Geom_BezierCurve.hxx>
#include <Geom_SurfaceOfLinearExtrusion.hxx>
#include <Precision.hxx>
#include <GeomAPI_Interpolate.hxx>
#include <math_Gauss.hxx>
#include <math_Matrix.hxx>
#include <math_Vector.hxx>
#include <Geom_RectangularTrimmedSurface.hxx>
#include <Geom_SurfaceOfRevolution.hxx>
#include <Geom_SphericalSurface.hxx>
#include <Geom_ToroidalSurface.hxx>
#include <Geom_TrimmedCurve.hxx>
#include <BRepCheck_Analyzer.hxx>
#include <BRepLib.hxx>
#include <BRep_Builder.hxx>
#include <GeomAPI_ProjectPointOnCurve.hxx>
#include <Geom2d_Line.hxx>
#include <ShapeBuild_ReShape.hxx>
#include <ShapeCustom.hxx>
#include <ShapeFix_Face.hxx>
#include <TopoDS_Compound.hxx>
#include <TopoDS_Shell.hxx>
#include <TopoDS_Solid.hxx>
#include <TopoDS_Wire.hxx>
#include <ShapeUpgrade_ClosedEdgeDivide.hxx>
#include <ShapeUpgrade_ClosedFaceDivide.hxx>
#include <ShapeUpgrade_FaceDivide.hxx>
#include <ShapeUpgrade_ShapeDivide.hxx>
#include <ShapeUpgrade_SplitSurface.hxx>
#include <ShapeUpgrade_WireDivide.hxx>
#include <NCollection_Map.hxx>
#include <TopTools_ShapeMapHasher.hxx>
#include <TopExp.hxx>
#include <TopExp_Explorer.hxx>
#include <TopoDS.hxx>

#include <cmath>
#include <cstdint>
#include <array>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <ctime>
#include <functional>
#include <fstream>
#include <sstream>
#include <map>
#include <string>
#include <vector>

namespace noshape {

namespace {

// ---------------------------------------------------------------- nodes

// Field types of the schema: d int, p pointer, f double, v vector, c char,
// l logical, u byte, n short.
struct Field
{
  char      type;
  long long i    = 0;
  double    x[6] = {0, 0, 0, 0, 0, 0}; // a vector's 3, a box's x, y and z intervals
  bool      null = false;
};

Field fd(long long v)
{
  Field f{'d'};
  f.i = v;
  return f;
}
Field fp(int v)
{
  Field f{'p'};
  f.i = v;
  return f;
}
Field fu(int v)
{
  Field f{'u'};
  f.i = v;
  return f;
}
Field fn(int v)
{
  Field f{'n'};
  f.i = v;
  return f;
}
Field fc(char v)
{
  Field f{'c'};
  f.i = v;
  return f;
}
Field fl(bool v)
{
  Field f{'l'};
  f.i = v ? 1 : 0;
  return f;
}
Field ff(double v)
{
  Field f{'f'};
  f.x[0] = v;
  return f;
}
Field ff_null()
{
  Field f{'f'};
  f.null = true;
  return f;
}
Field fv_null()
{
  Field f{'v'};
  f.null = true;
  return f;
}
Field fv(const gp_XYZ& v)
{
  Field f{'v'};
  f.x[0] = v.X();
  f.x[1] = v.Y();
  f.x[2] = v.Z();
  return f;
}

struct Node
{
  int                type  = 0;
  int                index = 0;
  bool               variable = false; // the last fields form the variable-length array
  int                var_count = 0;
  std::vector<Field> fields;
  // Fields a version has and the base schema doesn't, by name (a BODY's boundary_mesh): set by to_version.
  std::map<std::string, Field> extra = {};
};

// Node layouts per version (shared with the reader): the base schema and
// the node types each Parasolid version lays out differently.
struct FieldSpec
{
  std::string name;
  char        type = 'd';
  int         n    = 0;
};
struct BaseType
{
  const char*            name;
  std::vector<FieldSpec> fields;
};
#include "xt_schema.inc"

// The Export dialog's Parasolid versions (live G36: Onshape's file of each
// version names the body's schema in its first line; the 12.0 schema is
// the one the "Parasolid XT Format Reference" documents).
struct XtVersion
{
  const char* name;
  const char* schema;
};

// The writing modeller's id (major minor build), the same in every
// version's file (live G36: "modeller version 3801231", FRU 38.1.231).
const char* const kModeller = "3801231";
// MESH (a mesh body's geometry) and the first version that has it: older ones refuse a mesh part (live: 28.0's export
// "The selected Parasolid version does not support the current geometry contents.", 28.1 and 30.0 write the mesh).
const int kMeshNode       = 201;
const int kFirstMeshCode  = 28100;
const XtVersion kVersions[] = {
  {"38.1", "SCH_3801231_38101"}, {"37.1", "SCH_3701000_37102"}, {"37.0", "SCH_3700000_36001"},
  {"36.0", "SCH_3600000_36001"}, {"35.1", "SCH_3501000_35102"}, {"34.1", "SCH_3401000_34101"},
  {"34.0", "SCH_3400000_34001"}, {"33.1", "SCH_3301000_33103"}, {"33.0", "SCH_3300000_32001"},
  {"32.1", "SCH_3201000_32001"}, {"32.0", "SCH_3200000_32001"}, {"31.1", "SCH_3101000_31100"},
  {"31.0", "SCH_3100000_31001"}, {"30.1", "SCH_3001000_30100"}, {"30.0", "SCH_3000000_30000"},
  {"29.1", "SCH_2901000_28101"}, {"29.0", "SCH_2900000_28101"}, {"28.1", "SCH_2801000_28101"},
  {"28.0", "SCH_2800000_28002"}, {"27.1", "SCH_2701000_26105"}, {"27.0", "SCH_2700000_26105"},
  {"26.1", "SCH_2601000_26105"}, {"26.0", "SCH_2600000_25001"}, {"25.1", "SCH_2501000_25001"},
  {"25.0", "SCH_2500000_25001"}, {"12.0", "SCH_1200000_12006"},
};

XtVersion xt_version(const std::string& name)
{
  for (const XtVersion& v : kVersions)
    if (name == v.name)
      return v;
  if (name.empty())
    return kVersions[0];
  fail_invalid("unknown Parasolid version " + name);
  return kVersions[0];
}

// The layout code of a schema (as the reader computes it: 38101 -> 38100).
int schema_code(const XtVersion& v)
{
  const std::string s  = v.schema;
  const long long   sc = std::atoll(s.substr(s.rfind('_') + 1).c_str());
  return (int)(sc / 1000 * 1000 + sc % 1000 / 100 * 100);
}

// Our nodes (base-schema layouts) laid out as version `v` lays them out:
// fields by name, the ones the version adds 0 / null (as Onshape's files
// have them, live G36), the ones it drops left out.
std::vector<Node> to_version(std::vector<Node> nodes, const XtVersion& v)
{
  const int                                    code = schema_code(v);
  std::map<int, const std::vector<FieldSpec>*> layouts;
  // Versions before the base schema's (12.0: v9's) differ from it on their own, not on top of later ones.
  for (const auto& [c, types] : version_schemas())
    if (c <= code && (c >= 12000 || code < 12000))
      for (const auto& [t, f] : types)
        layouts[t] = &f;
  if (layouts.empty())
    return nodes;
  const auto& base = base_schema();
  for (Node& n : nodes)
  {
    auto lt = layouts.find(n.type);
    auto bt = base.find(n.type);
    if (lt == layouts.end() || bt == base.end())
      continue;
    const std::vector<FieldSpec>& bf = bt->second.fields;
    // Each base field's values (a variable-length one takes the rest).
    std::map<std::string, std::vector<Field>> by_name;
    size_t                                    at = 0;
    for (const FieldSpec& f : bf)
    {
      const size_t k = f.n == 1 ? n.fields.size() - std::min(at, n.fields.size()) : (size_t)std::max(1, f.n);
      std::vector<Field> vals(n.fields.begin() + (long)std::min(at, n.fields.size()), n.fields.begin() + (long)std::min(at + k, n.fields.size()));
      by_name[f.name] = std::move(vals);
      at += k;
    }
    for (const auto& [name, f] : n.extra)
      by_name[name] = {f};
    std::vector<Field> out;
    for (const FieldSpec& f : *lt->second)
    {
      auto it = by_name.find(f.name);
      int  have = 0;
      if (it != by_name.end())
      {
        out.insert(out.end(), it->second.begin(), it->second.end());
        // A fixed array this version makes longer (37.0's 17 legal
        // owners): the rest as zero / false.
        if (f.n <= 1 || (int)it->second.size() >= f.n)
          continue;
        have = (int)it->second.size();
      }
      const int k = std::max(1, f.n == 1 ? 0 : f.n);
      for (int i = have; i < k && f.n != 1; ++i)
        switch (f.type)
        {
          case 'f':
            out.push_back(ff_null());
            break;
          case 'v':
            out.push_back(fv_null());
            break;
          case 'c':
            out.push_back(fc('?'));
            break;
          case 'l':
            out.push_back(fl(false));
            break;
          case 'u':
            out.push_back(fu(0));
            break;
          case 'p':
            out.push_back(fp(0));
            break;
          default:
            out.push_back(fd(0));
        }
    }
    n.fields = std::move(out);
  }
  return nodes;
}

std::string num(double v)
{
  if (v == 0)
    return "0";
  char t[40];
  for (int prec = 1; prec <= 17; ++prec)
  {
    std::snprintf(t, sizeof t, "%.*g", prec, v);
    if (std::strtod(t, nullptr) == v)
      break;
  }
  // Exponents as Parasolid writes them: 1e3, 1e-8.
  std::string r = t;
  const size_t e = r.find('e');
  if (e != std::string::npos)
  {
    std::string m = r.substr(0, e), x = r.substr(e + 1);
    const bool  neg = x[0] == '-';
    if (x[0] == '-' || x[0] == '+')
      x.erase(0, 1);
    x.erase(0, std::min(x.find_first_not_of('0'), x.size() - 1));
    r = m + "e" + (neg ? "-" : "") + x;
  }
  return r;
}

std::string text_body(const std::vector<Node>& nodes, const XtVersion& v, const char* kind = "TRANSMIT FILE")
{
  // A part file with a MESH names the first version that reads one (live's 28.1, 30.0 and 38.1 files alike).
  const bool        mesh     = std::string(kind) == "TRANSMIT FILE" && std::any_of(nodes.begin(), nodes.end(), [](const Node& n) { return n.type == kMeshNode; });
  const std::string kVersion = std::string(": ") + kind + " created by modeller version " + kModeller + (mesh ? " minimum version 2801000" : "");
  const std::string kSchema  = v.schema;
  std::string       s        = "T";
  auto        put = [&](const std::string& t) {
    s += t;
    s += ' ';
  };
  put(std::to_string(kVersion.size()));
  s += kVersion;
  put(std::to_string(kSchema.size()));
  s += kSchema;
  put("0");
  for (const Node& n : nodes)
  {
    put(std::to_string(n.type));
    if (n.variable)
      put(std::to_string(n.var_count));
    put(std::to_string(n.index));
    for (const Field& f : n.fields)
    {
      if (f.null)
      {
        s += '?';
        continue;
      }
      switch (f.type)
      {
        case 'c':
          s += (char)f.i;
          break;
        case 'l':
          s += f.i ? 'T' : 'F';
          break;
        case 'f':
          put(num(f.x[0]));
          break;
        case 'v':
          for (int k = 0; k < 3; ++k)
            put(num(f.x[k]));
          break;
        case 'b':
          for (int k = 0; k < 6; ++k)
            put(num(f.x[k]));
          break;
        default:
          put(std::to_string(f.i));
      }
    }
  }
  put("1");
  put("0");
  // Records of about 80 characters, broken before a separating space (a
  // record's trailing spaces are ignored on reading, leading ones are not).
  std::string out;
  size_t      line = 0;
  for (char ch : s)
  {
    if (ch == ' ' && line >= 72)
    {
      out += '\n';
      line = 0;
    }
    out += ch;
    ++line;
  }
  while (!out.empty() && out.back() == ' ')
    out.pop_back();
  out += '\n';
  return out;
}

struct Bin
{
  std::string s;
  // A bare binary's byte order (little-endian, as Windows writers write it); the neutral binary is big-endian.
  bool little = false;
  void u8(int v) { s += static_cast<char>(v & 0xff); }
  void bytes(uint64_t v, int n)
  {
    for (int k = 0; k < n; ++k)
      u8((int)(v >> (8 * (little ? k : n - 1 - k))));
  }
  void i16(int v) { bytes((uint64_t)(uint16_t)v, 2); }
  void i32(long long v) { bytes((uint64_t)(uint32_t)v, 4); }
  void f64(double v)
  {
    uint64_t b;
    std::memcpy(&b, &v, 8);
    bytes(b, 8);
  }
  void ptr(long long index)
  {
    if (index < 32767)
      i16((int)index + 1);
    else
    {
      i16(-(int)(index % 32767 + 1));
      i16((int)(index / 32767));
    }
  }
};

std::string binary_body(const std::vector<Node>& nodes, const XtVersion& v, bool bare = false)
{
  const std::string kVersion  = std::string(": TRANSMIT FILE created by modeller version ") + kModeller;
  const std::string kSchema   = v.schema;
  const double      kNullReal = -3.14158e13;
  Bin               b;
  b.little = bare;
  // Neutral: "PS\0\0" and a 16-bit length; bare: 'B' and a 32-bit one.
  if (bare)
  {
    b.s = "B";
    b.i32((long long)kVersion.size());
  }
  else
  {
    b.s = std::string("PS\0\0", 4);
    b.i16((int)kVersion.size());
  }
  b.s += kVersion;
  b.i32((long long)kSchema.size());
  b.s += kSchema;
  b.i32(0);
  for (const Node& n : nodes)
  {
    b.i16(n.type);
    if (n.variable)
      b.i32(n.var_count);
    b.ptr(n.index);
    for (const Field& f : n.fields)
      switch (f.type)
      {
        case 'd':
          b.i32(f.i);
          break;
        case 'p':
          b.ptr(f.i);
          break;
        case 'n':
          b.i16((int)f.i);
          break;
        case 'u':
        case 'c':
        case 'l':
          b.u8((int)f.i);
          break;
        case 'f':
          b.f64(f.null ? kNullReal : f.x[0]);
          break;
        case 'v':
          for (int k = 0; k < 3; ++k)
            b.f64(f.null ? kNullReal : f.x[k]);
          break;
        case 'b':
          for (int k = 0; k < 6; ++k)
            b.f64(f.null ? kNullReal : f.x[k]);
          break;
      }
  }
  b.i16(1);
  b.ptr(0);
  return b.s;
}

// The header as Onshape's exports have it (live G25/G36: one key per line,
// unknown machine fields, the file name, a UTC date; part 2 names the
// writing modeller's schema whatever the body's version).
std::string header(bool binary, const std::string& path, const std::string& application, const char* guise = "transmit")
{
  const size_t      slash = path.find_last_of("/\\");
  const std::string file  = slash == std::string::npos ? path : path.substr(slash + 1);
  char              date[40];
  {
    const std::time_t now = std::time(nullptr);
    std::tm           tm{};
#ifdef _WIN32
    gmtime_s(&tm, &now);
#else
    gmtime_r(&now, &tm);
#endif
    std::strftime(date, sizeof date, "%Y-%m-%dT%H:%M:%S (UTC)", &tm);
  }
  std::string h;
  h += "**ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz**************************\n";
  h += "**PARASOLID !\"#$%&'()*+,-./:;<=>?@[\\]^_`{|}~0123456789**************************\n";
  h += "**PART1;\nMC=unknown;\nMC_MODEL=unknown;\nMC_ID=unknown;\nOS=unknown;\nOS_RELEASE=unknown;\n";
  h += "FRU=" + application + ";\nAPPL=" + application + ";\nSITE=unknown;\nUSER=unknown;\n";
  h += std::string("FORMAT=") + (binary ? "binary" : "text") + ";\nGUISE=" + guise + ";\n";
  h += "KEY=" + file + ";\nFILE=" + file + ";\nDATE=" + date + ";\n";
  h += std::string("**PART2;\nSCH=") + kVersions[0].schema + ";\nUSFLD_SIZE=0;\n";
  h += "**PART3;\n";
  h += "**END_OF_HEADER*****************************************************************\n";
  return h;
}

// ---------------------------------------------------------------- geometry

// An XT surface: its node, how OCCT (u, v) map to XT (u, v) (u' = su u + ou,
// v' = sv v; swapped first for spun surfaces, whose XT u runs along the
// profile), and its natural normal at a point.
struct XSurface
{
  int                                       index = 0;
  double                                    su = 1, ou = 0, sv = 1;
  bool                                      swap = false;
  // A B-surface's range as written (an offset's basis's), when the face's OCCT surface is periodic: a fin's
  // curve on it is moved into it by whole periods.
  bool                                      bounded = false;
  double                                    bu0 = 0, bu1 = 0, bv0 = 0, bv1 = 0;
  std::function<gp_Vec(const gp_Pnt&, double, double)> natural; // point, OCCT u, v
};

// A closed edge's exact points on its two faces' intersection (the last the first), with their (u, v) on each face's
// surface and the intersection's direction there, as Parasolid writes a tolerant ring: an INTERSECTION curve.
struct Chart
{
  int                   face[2] = {0, 0};
  std::vector<gp_Pnt>   p;
  std::vector<gp_Pnt2d> uv[2];
  std::vector<gp_Vec>   tangent;
  double                chordal = 0, angular = 0;
};

struct Writer
{
  std::vector<Node>     nodes;
  std::map<int, size_t> pos; // node index -> position in `nodes`
  int                   next_index = 1;
  int                   next_id    = 1;
  int                   schema     = 0; // the written version's schema code (0: the base schema's)
  // Solid mesh bodies' meshes (points in metres, 0-based triangles), for the .xmm_txt written beside the file; null:
  // mesh bodies go as planar facets.
  struct Mesh
  {
    std::vector<gp_Pnt>             pts;
    std::vector<std::array<int, 3>> tris;
  };
  std::vector<Mesh>* meshes = nullptr;

  int alloc() { return next_index++; }

  Node& add(int type, int index)
  {
    pos[index] = nodes.size();
    nodes.push_back(Node{type, index});
    return nodes.back();
  }

  Node& node(int index) { return nodes[pos.at(index)]; }

  // Common leading fields of curves and surfaces.
  static void geom_head(Node& n, int id, int owner, char sense)
  {
    n.fields = {fd(id), fp(0), fp(owner), fp(0), fp(0), fp(0), fc(sense)};
  }

  int knot_nodes(const NCollection_Array1<double>& knots, const NCollection_Array1<int>& mults, int& mult_index)
  {
    mult_index = alloc();
    Node& m    = add(127, mult_index);
    m.variable = true;
    m.var_count = mults.Length();
    for (int i = mults.Lower(); i <= mults.Upper(); ++i)
      m.fields.push_back(fn(mults(i)));
    const int k = alloc();
    Node&     kn = add(128, k);
    kn.variable  = true;
    kn.var_count = knots.Length();
    for (int i = knots.Lower(); i <= knots.Upper(); ++i)
      kn.fields.push_back(ff(knots(i)));
    return k;
  }

  int vertices_node(const std::vector<double>& v)
  {
    const int i = alloc();
    Node&     n = add(45, i);
    n.variable  = true;
    n.var_count = (int)v.size();
    for (double x : v)
      n.fields.push_back(ff(x));
    return i;
  }

  // B_CURVE + NURBS_CURVE from a non-periodic B-spline (3D or 2D poles).
  int b_curve(int owner, const std::vector<double>& poles, int dim, bool rational, int degree, int npoles,
              const NCollection_Array1<double>& knots, const NCollection_Array1<int>& mults, bool closed, bool periodic = false)
  {
    const int idx = alloc(), id = next_id++;
    const int nurbs = alloc();
    const int verts = vertices_node(poles);
    int       mult  = 0;
    const int kn    = knot_nodes(knots, mults, mult);
    Node&     nc    = add(136, nurbs);
    nc.fields       = {fn(degree), fd(npoles), fn(dim), fd(knots.Length()), fu(1), fl(periodic), fl(closed || periodic), fl(rational),
                       fu(1),      fp(verts),  fp(mult), fp(kn)};
    Node& b = add(134, idx);
    geom_head(b, id, owner, '+');
    b.fields.push_back(fp(nurbs));
    b.fields.push_back(fp(0));
    return idx;
  }

  // `periodic`: c is a periodic curve made non-periodic in Parasolid's form
  // (unclamped, its first degree poles repeated at the end), as the surfaces.
  int b_curve_3d(int owner, const occ::handle<Geom_BSplineCurve>& c, bool periodic = false)
  {
    const bool          rat = c->IsRational();
    std::vector<double> p;
    for (int i = 1; i <= c->NbPoles(); ++i)
    {
      const gp_Pnt q = c->Pole(i);
      const double w = rat ? c->Weight(i) : 1.0;
      p.insert(p.end(), {q.X() * w, q.Y() * w, q.Z() * w});
      if (rat)
        p.push_back(w);
    }
    return b_curve(owner, p, rat ? 4 : 3, rat, c->Degree(), c->NbPoles(), c->Knots(), c->Multiplicities(), c->IsClosed(), periodic);
  }
};

occ::handle<Geom_BSplineCurve> to_bspline(const occ::handle<Geom_Curve>& c, double f, double l)
{
  occ::handle<Geom_BSplineCurve> b = GeomConvert::CurveToBSplineCurve(new Geom_TrimmedCurve(c, f, l));
  if (b->IsPeriodic())
  {
    b->SetNotPeriodic();
    b->Segment(f, l);
  }
  return b;
}

occ::handle<Geom_Surface> basis_surface(occ::handle<Geom_Surface> s)
{
  while (auto t = occ::down_cast<Geom_RectangularTrimmedSurface>(s))
    s = t->BasisSurface();
  return s;
}

occ::handle<Geom_Curve> basis_curve(occ::handle<Geom_Curve> c)
{
  while (auto t = occ::down_cast<Geom_TrimmedCurve>(c))
    c = t->BasisCurve();
  return c;
}

// A surface of revolution written as an XT spun surface: its profile is a
// curve the writer keeps with its parameterisation.
bool spun(const occ::handle<Geom_Surface>& s)
{
  auto r = occ::down_cast<Geom_SurfaceOfRevolution>(s);
  if (r.IsNull())
    return false;
  const occ::handle<Geom_Curve> c = basis_curve(r->BasisCurve());
  return !occ::down_cast<Geom_Line>(c).IsNull() || !occ::down_cast<Geom_Circle>(c).IsNull() || !occ::down_cast<Geom_Ellipse>(c).IsNull() ||
         !occ::down_cast<Geom_BSplineCurve>(c).IsNull() || !occ::down_cast<Geom_BezierCurve>(c).IsNull();
}

occ::handle<Geom_BSplineCurve> ring_bspline(const occ::handle<Geom_Curve>& curve, double f, double l);

// A swept surface's section as a periodic curve when it closes with a tangent seam (live's closed sketch spline
// extruded, request 1836: one face, ring edges), else as it is.
occ::handle<Geom_Curve> swept_section(const occ::handle<Geom_SurfaceOfLinearExtrusion>& e)
{
  const occ::handle<Geom_Curve> c = basis_curve(e->BasisCurve());
  if (c->IsPeriodic())
    return c;
  occ::handle<Geom_BSplineCurve> p = ring_bspline(c, c->FirstParameter(), c->LastParameter());
  return p.IsNull() ? c : p;
}

// A surface of linear extrusion written as an XT swept surface (Parasolid's own for an extruded ellipse or spline:
// live samples dx-nist-assembly, closed-spline-live): its section a curve the writer keeps with its parameterisation.
bool swept(const occ::handle<Geom_Surface>& s)
{
  auto e = occ::down_cast<Geom_SurfaceOfLinearExtrusion>(s);
  if (e.IsNull())
    return false;
  const occ::handle<Geom_Curve> c = basis_curve(e->BasisCurve());
  return !occ::down_cast<Geom_Ellipse>(c).IsNull() || !occ::down_cast<Geom_BSplineCurve>(c).IsNull() || !occ::down_cast<Geom_BezierCurve>(c).IsNull();
}

bool periodic_analytic(const occ::handle<Geom_Surface>& s)
{
  return !occ::down_cast<Geom_CylindricalSurface>(s).IsNull() || !occ::down_cast<Geom_ConicalSurface>(s).IsNull() ||
         !occ::down_cast<Geom_SphericalSurface>(s).IsNull() || !occ::down_cast<Geom_ToroidalSurface>(s).IsNull() || spun(s) ||
         // (Swept round a periodic section: an extruded ellipse's face goes round without a seam.)
         (swept(s) && swept_section(occ::down_cast<Geom_SurfaceOfLinearExtrusion>(s))->IsPeriodic());
}

constexpr double kPrecision = 1e-8; // Parasolid linear precision (metres)

// The face's B-spline surface made periodic where the face goes all the way
// round it (Parasolid's periodic B-surface: one face, no seam, like live's
// smooth loft): a periodic direction, or a closed one whose seam is tangent.
// Null when it has none, or a periodic direction the face doesn't go round.
occ::handle<Geom_BSplineSurface> periodic_bsurface(const occ::handle<Geom_Surface>& s, const TopoDS_Face& F, bool& up, bool& vp, RoundSplines round = RoundSplines::Parasolid)
{
  up = vp = false;
  occ::handle<Geom_BSplineSurface> b = occ::down_cast<Geom_BSplineSurface>(s);
  if (b.IsNull())
    return nullptr;
  bool seam = false;
  for (TopExp_Explorer ee(F, TopAbs_EDGE); ee.More() && !seam; ee.Next())
    seam = BRep_Tool::IsClosed(TopoDS::Edge(ee.Current()), F);
  if (!seam)
    return nullptr;
  double fu0, fu1, fv0, fv1, u0, u1, v0, v1;
  BRepTools::UVBounds(F, fu0, fu1, fv0, fv1);
  b->Bounds(u0, u1, v0, v1);
  const bool round_u = fu1 - fu0 > u1 - u0 - 1e-9, round_v = fv1 - fv0 > v1 - v0 - 1e-9;
  if ((b->IsUPeriodic() && !round_u) || (b->IsVPeriodic() && !round_v))
    return nullptr;
  // ACIS: a closed seam kinked by under kAcisSeamKink (our sweep's single-span sections: cf-hose-routing's hose walls
  // 0.41 to 1.98 mrad, core's SWEEP-SEAM-KINK; lead 11-17) is made tangent: the pole rows beside it take the mean of
  // their two end derivatives, moving no pole over kAcisSeamMove (SAT is written in millimetres: 1 um, a tenth of
  // live's 1e-5 m linear band). (Not Parasolid: its knot removal still fails there, and live dropped hoses written
  // with such walls periodic, 2452.)
  constexpr double kAcisSeamKink = 2e-3; // rad
  constexpr double kAcisSeamMove = 1e-3; // mm
  auto smooth_seam = [&](bool in_u) {
    const int deg = in_u ? b->UDegree() : b->VDegree(), np = in_u ? b->NbUPoles() : b->NbVPoles();
    const int nq = in_u ? b->NbVPoles() : b->NbUPoles();
    const int nk = in_u ? b->NbUKnots() : b->NbVKnots();
    if ((in_u ? b->IsUPeriodic() : b->IsVPeriodic()) || np < 4 || (in_u ? b->UMultiplicity(1) : b->VMultiplicity(1)) != deg + 1 ||
        (in_u ? b->UMultiplicity(nk) : b->VMultiplicity(nk)) != deg + 1)
      return;
    auto P = [&](int i, int j) { return in_u ? b->Pole(i, j) : b->Pole(j, i); };
    auto W = [&](int i, int j) { return in_u ? b->Weight(i, j) : b->Weight(j, i); };
    auto K = [&](int i) { return in_u ? b->UKnot(i) : b->VKnot(i); };
    const double h0 = K(2) - K(1), h1 = K(nk) - K(nk - 1);
    gp_XYZ lo(1e300, 1e300, 1e300), hi(-1e300, -1e300, -1e300);
    for (int i = 1; i <= np; ++i)
      for (int j = 1; j <= nq; ++j)
      {
        const gp_XYZ q = P(i, j).XYZ();
        lo.SetCoord(std::min(lo.X(), q.X()), std::min(lo.Y(), q.Y()), std::min(lo.Z(), q.Z()));
        hi.SetCoord(std::max(hi.X(), q.X()), std::max(hi.Y(), q.Y()), std::max(hi.Z(), q.Z()));
      }
    const double              size = (hi - lo).Modulus();
    std::vector<gp_Pnt>       first(nq + 1), last(nq + 1);
    double                    moved = 0;
    for (int j = 1; j <= nq; ++j)
    {
      if (P(1, j).Distance(P(np, j)) > kPrecision || std::abs(W(2, j) - W(np - 1, j)) > 1e-12 * W(2, j))
        return;
      const gp_Vec d0 = gp_Vec(P(1, j), P(2, j)) / h0, d1 = gp_Vec(P(np - 1, j), P(np, j)) / h1;
      first[j] = P(2, j), last[j] = P(np - 1, j);
      if (d0.Magnitude() < 1e-12 * size && d1.Magnitude() < 1e-12 * size)
        continue;
      if (d0.Magnitude() < 1e-12 * size || d1.Magnitude() < 1e-12 * size || d0.Angle(d1) > kAcisSeamKink)
        return;
      const gp_Vec g = (d0 + d1) / 2;
      first[j] = P(1, j).Translated(g * h0), last[j] = P(np, j).Translated(-g * h1);
      moved = std::max({moved, first[j].Distance(P(2, j)), last[j].Distance(P(np - 1, j))});
    }
    if (moved == 0 || moved > kAcisSeamMove)
      return;
    b = occ::down_cast<Geom_BSplineSurface>(b->Copy());
    for (int j = 1; j <= nq; ++j)
    {
      in_u ? b->SetPole(2, j, first[j]) : b->SetPole(j, 2, first[j]);
      in_u ? b->SetPole(np - 1, j, last[j]) : b->SetPole(j, np - 1, last[j]);
    }
  };
  if (round == RoundSplines::Acis && round_u)
    smooth_seam(true);
  if (round == RoundSplines::Acis && round_v)
    smooth_seam(false);
  // A closed direction is periodic when its seam is tangent (C1).
  auto tangent_seam = [&](bool in_u) {
    for (int i = 0; i <= 8; ++i)
    {
      const double t = in_u ? v0 + (v1 - v0) * i / 8 : u0 + (u1 - u0) * i / 8;
      gp_Pnt       p0, p1;
      gp_Vec       a0, b0, a1, b1;
      in_u ? b->D1(u0, t, p0, a0, b0) : b->D1(t, v0, p0, b0, a0);
      in_u ? b->D1(u1, t, p1, a1, b1) : b->D1(t, v1, p1, b1, a1);
      if (p0.Distance(p1) > kPrecision || (a0 - a1).Magnitude() > 1e-6 * std::max(1.0, a0.Magnitude()))
        return false;
    }
    return true;
  };
  // Closed: the end rows of poles coincide and their weights agree (OCCT's IsUClosed wants the weights equal to the
  // last digit: c2-rings-loft's loft walls 6e-12 apart were split, read back as two faces each). Made equal below.
  auto closed = [&](bool in_u) {
    const int n = in_u ? b->NbVPoles() : b->NbUPoles(), last = in_u ? b->NbUPoles() : b->NbVPoles();
    for (int i = 1; i <= n; ++i)
    {
      const int    r0 = in_u ? 1 : i, c0 = in_u ? i : 1, r1 = in_u ? last : i, c1 = in_u ? i : last;
      const double w0 = b->Weight(r0, c0), w1 = b->Weight(r1, c1);
      if (b->Pole(r0, c0).Distance(b->Pole(r1, c1)) > kPrecision || std::abs(w0 - w1) > 1e-9 * std::max(w0, w1))
        return false;
    }
    return true;
  };
  occ::handle<Geom_BSplineSurface> ps = occ::down_cast<Geom_BSplineSurface>(b->Copy());
  up = round_u && (b->IsUPeriodic() || (closed(true) && tangent_seam(true)));
  vp = round_v && (b->IsVPeriodic() || (closed(false) && tangent_seam(false)));
  for (int i = 1; up && !b->IsUPeriodic() && i <= ps->NbVPoles(); ++i)
    ps->SetWeight(ps->NbUPoles(), i, ps->Weight(1, i));
  for (int i = 1; vp && !b->IsVPeriodic() && i <= ps->NbUPoles(); ++i)
    ps->SetWeight(i, ps->NbVPoles(), ps->Weight(i, 1));
  // ACIS keeps the clamped knots (its periodic form over them, as live's own SAT).
  if (round == RoundSplines::Acis)
    return up || vp ? ps : nullptr;
  // Periodic only when the seam knot comes down (a smooth seam): one left at full multiplicity is no smooth
  // periodic surface and Parasolid drops the body (exchange suite, cf-hose-routing's swept hoses: degree-12
  // single-span sections); such a face is split instead.
  try
  {
    if (up && !ps->IsUPeriodic())
    {
      ps->SetUPeriodic();
      up = ps->UMultiplicity(1) <= 1 || ps->RemoveUKnot(1, ps->UMultiplicity(1) - 1, kPrecision);
      if (!up)
        ps = occ::down_cast<Geom_BSplineSurface>(b->Copy());
    }
    if (vp && !ps->IsVPeriodic())
    {
      ps->SetVPeriodic();
      vp = ps->VMultiplicity(1) <= 1 || ps->RemoveVKnot(1, ps->VMultiplicity(1) - 1, kPrecision);
      if (!vp)
      {
        ps = occ::down_cast<Geom_BSplineSurface>(b->Copy());
        if (up)
        {
          ps->SetUPeriodic();
          ps->RemoveUKnot(1, ps->UMultiplicity(1) - 1, kPrecision);
        }
      }
    }
  }
  catch (const Standard_Failure&)
  {
    up = vp = false;
  }
  if (!up && !vp)
    return nullptr;
  return ps;
}

// Whether face `F` on `fs` goes round without a seam: an analytic periodic surface, or (`round`) a B-surface written
// round, or an offset of one (a Shell's wall restored as its offset: offsets_restored).
bool periodic_face(const occ::handle<Geom_Surface>& fs, const TopoDS_Face& F, RoundSplines round)
{
  bool up, vp;
  if (periodic_analytic(fs))
    return true;
  if (round == RoundSplines::Split)
    return false;
  if (auto off = occ::down_cast<Geom_OffsetSurface>(fs))
    return !periodic_bsurface(basis_surface(off->BasisSurface()), F, up, vp, round).IsNull();
  return !periodic_bsurface(fs, F, up, vp, round).IsNull();
}

// A closed edge's B-spline as a ring edge's curve (Parasolid writes a closed
// spline edge whole, without a vertex: live 1836): periodic already, or closed
// with a tangent seam (G1) and made so. Null for anything else (it is split).
occ::handle<Geom_BSplineCurve> ring_bspline(const occ::handle<Geom_Curve>& curve, double f, double l)
{
  occ::handle<Geom_BSplineCurve> b = occ::down_cast<Geom_BSplineCurve>(basis_curve(curve));
  if (b.IsNull() || b->Value(f).Distance(b->Value(l)) > kPrecision)
    return nullptr;
  if (b->IsPeriodic())
    return std::abs(l - f - b->Period()) < 1e-9 * std::max(1.0, b->Period()) ? occ::down_cast<Geom_BSplineCurve>(b->Copy()) : nullptr;
  const double u0 = b->FirstParameter(), u1 = b->LastParameter();
  if (std::abs(f - u0) > 1e-9 || std::abs(l - u1) > 1e-9)
    return nullptr;
  gp_Pnt p0, p1;
  gp_Vec d0, d1;
  b->D1(u0, p0, d0);
  b->D1(u1, p1, d1);
  // Tangent at the seam: the same direction (G1; an approximated fillet's edge round an ellipse runs on at another
  // speed there, motor-mount-jack: 1e-4 apart, angle 0).
  if (d0.Magnitude() < 1e-12 || d1.Magnitude() < 1e-12 || d0.Angle(d1) > 1e-6)
    return nullptr;
  occ::handle<Geom_BSplineCurve> p = occ::down_cast<Geom_BSplineCurve>(b->Copy());
  try
  {
    p->SetPeriodic();
    // (A seam knot that won't come down stays: Parasolid takes such a ring, motor-mount-jack's fillet edges round an
    // ellipse, live 2332; only a surface's must come down.)
    p->RemoveKnot(1, p->Multiplicity(1) - 1, kPrecision);
  }
  catch (const Standard_Failure&)
  {
    return nullptr;
  }
  return p;
}

// ---------------------------------------------------------------- body

struct XFin
{
  int  index = 0, loop = 0, forward = 0, backward = 0, vertex = 0, other = 0, edge = 0, curve = 0, next_at_vx = 0;
  bool positive = true;
  bool dummy    = false;
  bool isolated = false; // the single fin of an isolated loop (a cone's apex)
  int  face     = -1;    // XFace index
  TopoDS_Edge occ;    // as used in the face
};

struct BodyWriter
{
  Writer& w;
  int     body;
  bool    solid_body;

  ShapeIMap faces, edges, vertices;
  ShapeAncMap edge_faces; // every face's edges -> the faces they bound
  std::vector<int>       face_idx, face_surface, face_shell, face_front;
  std::vector<XSurface>  surfaces;
  std::vector<char>      face_sense;
  std::vector<std::vector<int>> face_loops;
  std::vector<XFin>      fins;
  std::vector<std::vector<int>> edge_fins; // per edge: fin indices into `fins`
  std::vector<int>       edge_idx, vertex_idx, vertex_point;
  std::vector<double>    edge_tol, vertex_tol; // 0 = accurate
  std::vector<int>       edge_curve;
  std::vector<occ::handle<Geom_Curve>> edge_fit;          // refitted curves (same range), or null
  std::vector<Chart>                   edge_chart;        // closed edges written as intersections, or empty
  std::map<int, gp_XYZ>                vertex_fit;        // vertex index -> point on refitted ends
  std::vector<int>       chain_surface, chain_curve, chain_point; // boundary chains (node indices)

  BodyWriter(Writer& w_, int body_, bool solid_) : w(w_), body(body_), solid_body(solid_) {}

  Node& node(int index) { return w.node(index); }
  Node& add(int type, int index) { return w.add(type, index); }

  // ---- surfaces

  // The direction a cone's seam takes in the file: that of a coaxial cylinder it shares an edge with (the
  // seams of cf-o-ring-generator's chamfer cones lay 22.5° off their cylinders': live's import cut each circle
  // between them in two, at both seams), else the cone's own. `turn`: the angle from the cone's X to it about X × Y.
  gp_Dir seam_direction(const TopoDS_Face& f, const gp_Ax3& a, double& turn) const
  {
    turn = 0;
    const gp_Dir n = a.XDirection().Crossed(a.YDirection());
    for (TopExp_Explorer ex(f, TopAbs_EDGE); ex.More(); ex.Next())
    {
      const TopoDS_Edge& e = TopoDS::Edge(ex.Current());
      if (BRep_Tool::Degenerated(e) || !edge_faces.Contains(e))
        continue;
      for (const TopoDS_Shape& g : edge_faces.FindFromKey(e))
      {
        if (g.IsSame(f))
          continue;
        TopLoc_Location                         loc;
        const occ::handle<Geom_CylindricalSurface> c = occ::down_cast<Geom_CylindricalSurface>(basis_surface(BRep_Tool::Surface(TopoDS::Face(g), loc)));
        if (c.IsNull())
          continue;
        const gp_Ax3 ca = c->Position().Transformed(loc.Transformation());
        if (std::abs(ca.Direction().Dot(n)) < 1 - 1e-12 || gp_Lin(a.Axis()).Distance(ca.Location()) > kPrecision)
          continue;
        gp_XYZ x = ca.XDirection().XYZ() - n.XYZ() * ca.XDirection().XYZ().Dot(n.XYZ());
        if (x.Modulus() < 1e-9)
          continue;
        const gp_Dir to(x);
        turn = a.XDirection().AngleWithRef(to, n);
        return to;
      }
    }
    return a.XDirection();
  }

  // Arcs of one circle closing a loop on their own (a circle cut where its faces' seams meet it, at two points
  // when they differ: cf-o-ring-generator's chamfer cones) are one ring edge, as Parasolid writes it (no seams, no
  // vertex: live.x_t); written as arcs, live's import kept their vertices (27/30/8 for 27/26/0, live 2411). The ring
  // is one edge for both faces (`rings`), with curves on them.
  std::map<std::vector<const void*>, TopoDS_Edge> rings;

  void whole_ring(std::vector<TopoDS_Edge>& cycle)
  {
    if (cycle.size() < 2)
      return;
    double                         f0, l0;
    const occ::handle<Geom_Circle> c = occ::down_cast<Geom_Circle>(basis_curve(BRep_Tool::Curve(cycle[0], f0, l0)));
    if (c.IsNull())
      return;
    std::vector<const void*> key;
    for (const TopoDS_Edge& e : cycle)
    {
      double                         f, l;
      const occ::handle<Geom_Circle> o = occ::down_cast<Geom_Circle>(basis_curve(BRep_Tool::Curve(e, f, l)));
      if (o.IsNull() || o->Location().Distance(c->Location()) > kPrecision || std::abs(o->Radius() - c->Radius()) > kPrecision ||
          std::abs(std::abs(o->Axis().Direction().Dot(c->Axis().Direction())) - 1) > 1e-12 || edge_faces.FindFromKey(e).Extent() != 2)
        return;
      // (Between planes and periodic analytic faces only: a B-surface closed with a seam is written split there,
      // its arcs' vertices kept.)
      for (const TopoDS_Shape& g : edge_faces.FindFromKey(e))
      {
        TopLoc_Location                 loc;
        const occ::handle<Geom_Surface> s = basis_surface(BRep_Tool::Surface(TopoDS::Face(g), loc));
        if (occ::down_cast<Geom_Plane>(s).IsNull() && !periodic_analytic(s))
          return;
      }
      key.push_back(e.TShape().get());
    }
    std::sort(key.begin(), key.end());
    // Every face along the arcs has them as a loop of their own; else a face beside keeps the arcs and the ring
    // wouldn't be shared with it (cf-snap-hook's hook tips: a disc's two arcs in a longer loop of the torus beside,
    // read back as 13 sheets).
    for (const TopoDS_Shape& g : edge_faces.FindFromKey(cycle[0]))
    {
      bool whole = false;
      for (const auto& other : exchange_loops(TopoDS::Face(g), RoundSplines::Parasolid))
      {
        std::vector<const void*> k;
        for (const TopoDS_Edge& e : other)
          k.push_back(e.TShape().get());
        std::sort(k.begin(), k.end());
        whole = whole || k == key;
      }
      if (!whole)
        return;
    }
    auto it = rings.find(key);
    if (it == rings.end())
    {
      TopoDS_Edge ring = BRepBuilderAPI_MakeEdge(c->Circ());
      for (const TopoDS_Shape& g : edge_faces.FindFromKey(cycle[0]))
        ShapeFix_Edge().FixAddPCurve(ring, TopoDS::Face(g), false);
      it = rings.emplace(key, ring).first;
    }
    // The loop's way round: the first arc's direction at its start against the ring's there.
    gp_Pnt p;
    gp_Vec arc, along;
    const bool back = cycle[0].Orientation() == TopAbs_REVERSED;
    BRep_Tool::Curve(cycle[0], f0, l0)->D1(back ? l0 : f0, p, arc);
    if (back)
      arc.Reverse();
    c->D1(ElCLib::Parameter(c->Circ(), p), p, along);
    TopoDS_Edge ring = it->second;
    ring.Orientation(arc.Dot(along) > 0 ? TopAbs_FORWARD : TopAbs_REVERSED);
    cycle = {ring};
  }

  // Arcs of one circle or ellipse meeting at a vertex only they use once the seams are dropped (a periodic face's pieces
  // joined across the seam: seam_pieces_joined) are one arc, as Parasolid has it; shared by both faces (`arcs`, by the
  // arcs it covers, so the faces' loops fuse them in any order to the same edge).
  std::map<std::vector<const void*>, TopoDS_Edge> arcs;
  std::map<const void*, std::vector<const void*>> covers;
  NCollection_IndexedDataMap<TopoDS_Shape, NCollection_List<TopoDS_Shape>, TopTools_ShapeMapHasher> kept_at; // vertex -> kept edges

  static occ::handle<Geom_Conic> conic_of(const TopoDS_Edge& e)
  {
    double f, l;
    const occ::handle<Geom_Curve> c = basis_curve(BRep_Tool::Curve(e, f, l));
    if (occ::down_cast<Geom_Circle>(c).IsNull() && occ::down_cast<Geom_Ellipse>(c).IsNull())
      return occ::handle<Geom_Conic>();
    return occ::down_cast<Geom_Conic>(c);
  }

  // (One circle, or one ellipse: a cylinder's section by a slanted plane, crash957's drafted cut.)
  static bool same_conic(const occ::handle<Geom_Conic>& a, const occ::handle<Geom_Conic>& b)
  {
    if (a->Location().Distance(b->Location()) > kPrecision || std::abs(a->Axis().Direction().Dot(b->Axis().Direction())) < 1 - 1e-12)
      return false;
    const occ::handle<Geom_Circle> ca = occ::down_cast<Geom_Circle>(a), cb = occ::down_cast<Geom_Circle>(b);
    if (!ca.IsNull() || !cb.IsNull())
      return !ca.IsNull() && !cb.IsNull() && std::abs(ca->Radius() - cb->Radius()) <= kPrecision;
    const occ::handle<Geom_Ellipse> ea = occ::down_cast<Geom_Ellipse>(a), eb = occ::down_cast<Geom_Ellipse>(b);
    return std::abs(ea->MajorRadius() - eb->MajorRadius()) <= kPrecision && std::abs(ea->MinorRadius() - eb->MinorRadius()) <= kPrecision &&
           std::abs(ea->XAxis().Direction().Dot(eb->XAxis().Direction())) >= 1 - 1e-12;
  }

  void fused_arcs(std::vector<TopoDS_Edge>& cycle)
  {
    for (bool again = true; again && cycle.size() > 2;)
    {
      again = false;
      for (size_t k = 0; k < cycle.size() && !again; ++k)
      {
        const TopoDS_Edge a = cycle[k], b = cycle[(k + 1) % cycle.size()];
        const occ::handle<Geom_Conic> ca = conic_of(a), cb = conic_of(b);
        if (ca.IsNull() || cb.IsNull() || a.IsSame(b) || !same_conic(ca, cb))
          continue;
        const TopoDS_Vertex v = TopExp::LastVertex(a, true);
        if (!v.IsSame(TopExp::FirstVertex(b, true)) || !kept_at.Contains(v) || kept_at.FindFromKey(v).Extent() != 2)
          continue;
        // (Both between the same two faces.)
        std::vector<const void*> fa, fb;
        for (const TopoDS_Shape& g : edge_faces.FindFromKey(a))
          fa.push_back(g.TShape().get());
        for (const TopoDS_Shape& g : edge_faces.FindFromKey(b))
          fb.push_back(g.TShape().get());
        std::sort(fa.begin(), fa.end());
        std::sort(fb.begin(), fb.end());
        if (fa != fb || fa.size() != 2)
          continue;
        auto of = [&](const TopoDS_Edge& e) {
          auto c = covers.find(e.TShape().get());
          return c == covers.end() ? std::vector<const void*>{e.TShape().get()} : c->second;
        };
        std::vector<const void*> key = of(a), kb = of(b);
        key.insert(key.end(), kb.begin(), kb.end());
        std::sort(key.begin(), key.end());
        auto it = arcs.find(key);
        if (it == arcs.end())
        {
          // Along the circle from the first arc's start to the second's end (or back).
          const TopoDS_Vertex s0 = TopExp::FirstVertex(a, true), s1 = TopExp::LastVertex(b, true);
          if (s0.IsSame(s1))
            continue;
          gp_Pnt p;
          gp_Vec d;
          double f, l;
          BRep_Tool::Curve(a, f, l)->D1(a.Orientation() == TopAbs_REVERSED ? l : f, p, d);
          if (a.Orientation() == TopAbs_REVERSED)
            d.Reverse();
          gp_Pnt q;
          gp_Vec along;
          const occ::handle<Geom_Circle> cc = occ::down_cast<Geom_Circle>(ca);
          ca->D1(cc.IsNull() ? ElCLib::Parameter(occ::down_cast<Geom_Ellipse>(ca)->Elips(), p) : ElCLib::Parameter(cc->Circ(), p), q, along);
          BRepBuilderAPI_MakeEdge mk(occ::down_cast<Geom_Curve>(ca->Copy()), d.Dot(along) > 0 ? s0 : s1, d.Dot(along) > 0 ? s1 : s0);
          if (!mk.IsDone())
            continue;
          TopoDS_Edge arc = mk.Edge();
          for (const TopoDS_Shape& g : edge_faces.FindFromKey(a))
            ShapeFix_Edge().FixAddPCurve(arc, TopoDS::Face(g), false);
          const NCollection_List<TopoDS_Shape> both = edge_faces.FindFromKey(a);
          edge_faces.Add(arc, both);
          covers[arc.TShape().get()] = key;
          it                         = arcs.emplace(key, arc).first;
        }
        TopoDS_Edge arc = it->second;
        arc.Orientation(TopExp::FirstVertex(arc).IsSame(TopExp::FirstVertex(a, true)) ? TopAbs_FORWARD : TopAbs_REVERSED);
        cycle[k] = arc;
        cycle.erase(cycle.begin() + (std::ptrdiff_t)((k + 1) % cycle.size()));
        again = true;
      }
    }
  }

  XSurface surface_of(const TopoDS_Face& f, int face_index)
  {
    TopLoc_Location           loc;
    occ::handle<Geom_Surface> s = basis_surface(BRep_Tool::Surface(f, loc));
    if (!loc.IsIdentity())
      s = occ::down_cast<Geom_Surface>(s->Transformed(loc.Transformation()));
    XSurface  xs;
    const int idx = w.alloc(), id = w.next_id++;
    xs.index      = idx;
    chain_surface.push_back(idx);
    auto head = [&](int type) -> Node& {
      Node& n = add(type, idx);
      Writer::geom_head(n, id, face_index, '+');
      return n;
    };
    if (auto p = occ::down_cast<Geom_Plane>(s))
    {
      const gp_Ax3 a = p->Position();
      const gp_XYZ n = a.XDirection().XYZ().Crossed(a.YDirection().XYZ());
      Node&        nd = head(50);
      nd.fields.insert(nd.fields.end(), {fv(a.Location().XYZ()), fv(n), fv(a.XDirection().XYZ())});
      xs.natural = [n](const gp_Pnt&, double, double) { return gp_Vec(n); };
      return xs;
    }
    if (auto c = occ::down_cast<Geom_CylindricalSurface>(s))
    {
      const gp_Ax3 a = c->Position();
      const gp_XYZ ax = a.XDirection().XYZ().Crossed(a.YDirection().XYZ());
      if (!a.Direct())
        xs.sv = -1; // the XT axis is the other way
      Node& nd = head(51);
      nd.fields.insert(nd.fields.end(), {fv(a.Location().XYZ()), fv(ax), ff(c->Radius()), fv(a.XDirection().XYZ())});
      const gp_Pnt o = a.Location();
      xs.natural     = [o, ax](const gp_Pnt& q, double, double) {
        gp_Vec r(o, q);
        return r - gp_Vec(ax) * r.Dot(gp_Vec(ax));
      };
      return xs;
    }
    if (auto c = occ::down_cast<Geom_ConicalSurface>(s))
    {
      // XT: R = P + v A + (X cos u + Y sin u)(r + v tan a), Y = A x X, A the
      // way the cone widens (as Onshape and NX write cones; the XT
      // reference's formula has the opposite sign).
      const gp_Ax3 a     = c->Position();
      const double alpha = c->SemiAngle();
      const gp_XYZ z     = a.Direction().XYZ();
      const gp_XYZ A     = alpha > 0 ? z : z.Reversed();
      double       turn  = 0;
      const gp_XYZ X     = seam_direction(f, a, turn).XYZ();
      // XT u turns about A; OCCT's about Z (or -Z when indirect).
      const bool same_turn = (A.Dot(a.XDirection().XYZ().Crossed(a.YDirection().XYZ())) > 0);
      xs.su                = same_turn ? 1 : -1;
      xs.ou                = -xs.su * turn;
      xs.sv                = alpha > 0 ? std::cos(alpha) : -std::cos(alpha);
      const double h       = std::abs(alpha);
      Node&        nd      = head(52);
      nd.fields.insert(nd.fields.end(), {fv(a.Location().XYZ()), fv(A), ff(c->RefRadius()), ff(std::sin(h)), ff(std::cos(h)), fv(X)});
      const gp_Pnt o = a.Location();
      const double t = std::tan(h);
      xs.natural     = [o, A, t](const gp_Pnt& q, double, double) {
        gp_Vec r(o, q);
        gp_Vec radial = r - gp_Vec(A) * r.Dot(gp_Vec(A));
        if (radial.Magnitude() > 0)
          radial.Normalize();
        return radial - gp_Vec(A) * t;
      };
      return xs;
    }
    if (auto sp = occ::down_cast<Geom_SphericalSurface>(s))
    {
      const gp_Ax3 a = sp->Position();
      const gp_XYZ A = a.XDirection().XYZ().Crossed(a.YDirection().XYZ());
      if (!a.Direct())
        xs.sv = -1;
      Node& nd = head(53);
      nd.fields.insert(nd.fields.end(), {fv(a.Location().XYZ()), ff(sp->Radius()), fv(A), fv(a.XDirection().XYZ())});
      const gp_Pnt o = a.Location();
      xs.natural     = [o](const gp_Pnt& q, double, double) { return gp_Vec(o, q); };
      return xs;
    }
    if (auto t = occ::down_cast<Geom_ToroidalSurface>(s))
    {
      const gp_Ax3 a = t->Position();
      const gp_XYZ A = a.XDirection().XYZ().Crossed(a.YDirection().XYZ());
      if (!a.Direct())
        xs.sv = -1;
      Node& nd = head(54);
      nd.fields.insert(nd.fields.end(), {fv(a.Location().XYZ()), fv(A), ff(t->MajorRadius()), ff(t->MinorRadius()), fv(a.XDirection().XYZ())});
      const gp_Pnt o = a.Location();
      const double R = t->MajorRadius();
      xs.natural     = [o, A, R](const gp_Pnt& q, double, double) {
        gp_Vec r(o, q);
        gp_Vec radial = r - gp_Vec(A) * r.Dot(gp_Vec(A));
        if (radial.Magnitude() > 0)
          radial.Normalize();
        return gp_Vec(gp_Pnt(o.XYZ() + radial.XYZ() * R), q);
      };
      return xs;
    }
    if (spun(s))
    {
      // R(u, v) = Z(u) + (C(u) - Z(u)) cos v + A x (C(u) - Z(u)) sin v: OCCT's
      // revolution with u and v swapped (same turning sense about A).
      auto                          r = occ::down_cast<Geom_SurfaceOfRevolution>(s);
      const gp_Ax1                  a = r->Axis();
      const occ::handle<Geom_Curve> c = basis_curve(r->BasisCurve());
      const gp_XYZ                  A = a.Direction().XYZ(), O = a.Location().XYZ();
      double                        u0, u1, v0, v1;
      BRepTools::UVBounds(f, u0, u1, v0, v1);
      const double cf = c->IsPeriodic() || Precision::IsInfinite(c->FirstParameter()) ? v0 : c->FirstParameter();
      const double cl = c->IsPeriodic() || Precision::IsInfinite(c->LastParameter()) ? v1 : c->LastParameter();
      bool         closed = false;
      const int    prof   = curve_node(body, c, cf, cl, closed);
      auto radial = [&](const gp_XYZ& q) { return q - O - A * (q - O).Dot(A); };
      // Degeneracies where the profile meets the axis at an end.
      const gp_XYZ pf = c->Value(cf).XYZ(), pl = c->Value(cl).XYZ();
      const bool   df = radial(pf).Modulus() < kPrecision, dl = radial(pl).Modulus() < kPrecision;
      // x_axis when the profile is planar in a plane through the axis.
      gp_XYZ x;
      for (int i = 0; i <= 8 && x.Modulus() < 1e-12; ++i)
      {
        const gp_XYZ rq = radial(c->Value(cf + (cl - cf) * (0.5 + i / 17.0)).XYZ());
        if (rq.Modulus() > kPrecision)
          x = rq.Normalized();
      }
      bool planar = x.Modulus() > 0.5;
      for (int i = 0; i <= 32 && planar; ++i)
        planar = std::abs((c->Value(cf + (cl - cf) * i / 32.0).XYZ() - O).Dot(A.Crossed(x))) < kPrecision;
      Node& nd = head(68);
      nd.fields.insert(nd.fields.end(), {fp(prof), fv(O), fv(A), df ? fv(pf) : fv_null(), dl ? fv(pl) : fv_null(), df ? ff(cf) : ff_null(),
                                         dl ? ff(cl) : ff_null(), planar ? fv(x) : fv_null(), ff_null()});
      depend(prof, idx);
      xs.swap    = true;
      xs.natural = [r](const gp_Pnt&, double u, double v) {
        gp_Pnt q;
        gp_Vec du, dv;
        r->D1(u, v, q, du, dv);
        return dv.Crossed(du);
      };
      return xs;
    }
    if (swept(s))
    {
      // R(u, v) = C(u) + v D: OCCT's linear extrusion, the same parameters (scale null, as Parasolid writes it).
      auto                          e = occ::down_cast<Geom_SurfaceOfLinearExtrusion>(s);
      const occ::handle<Geom_Curve> c = swept_section(e);
      double                        u0, u1, v0, v1;
      BRepTools::UVBounds(f, u0, u1, v0, v1);
      const double cf = c->IsPeriodic() || Precision::IsInfinite(c->FirstParameter()) ? u0 : c->FirstParameter();
      const double cl = c->IsPeriodic() || Precision::IsInfinite(c->LastParameter()) ? u1 : c->LastParameter();
      bool         closed = false;
      const int    sec    = curve_node(body, c, cf, cl, closed);
      Node&        nd     = head(67);
      nd.fields.insert(nd.fields.end(), {fp(sec), fv(e->Direction().XYZ()), ff_null()});
      depend(sec, idx);
      xs.natural = [e](const gp_Pnt&, double u, double v) {
        gp_Pnt q;
        gp_Vec du, dv;
        e->D1(u, v, q, du, dv);
        return du.Crossed(dv);
      };
      return xs;
    }
    // An offset of a B-surface (offsets_restored): the basis its own B_SURFACE (the body's, periodic where the face
    // goes round it), the offset Parasolid's OFFSET_SURF over it (live's hose: sense +, check U, not a true offset,
    // no scale).
    if (auto off = occ::down_cast<Geom_OffsetSurface>(s))
    {
      const int                        basis = w.alloc();
      const occ::handle<Geom_BSplineSurface> b = b_surface(basis_surface(off->BasisSurface()), f, basis, w.next_id++, body);
      xs.bounded = true;
      b->Bounds(xs.bu0, xs.bu1, xs.bv0, xs.bv1);
      chain_surface.push_back(basis);
      Node& nd = head(60);
      nd.fields.insert(nd.fields.end(), {fc('U'), fl(false), fp(basis), ff(off->Offset()), ff_null()});
      depend(basis, idx);
      xs.natural = [b](const gp_Pnt&, double u, double v) {
        gp_Pnt q;
        gp_Vec du, dv;
        b->D1(u, v, q, du, dv);
        return du.Crossed(dv);
      };
      return xs;
    }
    // Anything else: a B-spline surface (b_surface).
    const occ::handle<Geom_BSplineSurface> b = b_surface(s, f, idx, id, face_index);
    xs.bounded = true;
    b->Bounds(xs.bu0, xs.bu1, xs.bv0, xs.bv1);
    xs.natural = [b](const gp_Pnt&, double u, double v) {
      gp_Pnt q;
      gp_Vec du, dv;
      b->D1(u, v, q, du, dv);
      return du.Crossed(dv);
    };
    return xs;
  }

  // A B_SURFACE node `idx` (owner `owner`) for `s`, periodic where face `f` goes round it (Parasolid's form:
  // unclamped, its first degree rows of poles repeated at the end), otherwise over the face's range (other closed
  // faces were split beforehand). The B-spline written.
  occ::handle<Geom_BSplineSurface> b_surface(const occ::handle<Geom_Surface>& s, const TopoDS_Face& f, int idx, int id, int owner)
  {
    bool                             up = false, vp = false;
    occ::handle<Geom_BSplineSurface> b = periodic_bsurface(s, f, up, vp);
    if (up)
      b->SetUNotPeriodic();
    if (vp)
      b->SetVNotPeriodic();
    if (b.IsNull())
      b = occ::down_cast<Geom_BSplineSurface>(s);
    if (b.IsNull() || b->IsUPeriodic() || b->IsVPeriodic())
    {
      double u0, u1, v0, v1;
      BRepTools::UVBounds(f, u0, u1, v0, v1);
      b = GeomConvert::SurfaceToBSplineSurface(new Geom_RectangularTrimmedSurface(s, u0, u1, v0, v1));
      if (b->IsUPeriodic())
      {
        b->SetUNotPeriodic();
        b->Segment(u0, u1, v0, v1);
      }
      if (b->IsVPeriodic())
      {
        b->SetVNotPeriodic();
        b->Segment(u0, u1, v0, v1);
      }
    }
    const bool          rat = b->IsURational() || b->IsVRational();
    std::vector<double> p;
    for (int i = 1; i <= b->NbUPoles(); ++i)
      for (int j = 1; j <= b->NbVPoles(); ++j) // v varies fastest
      {
        const gp_Pnt q  = b->Pole(i, j);
        const double wt = rat ? b->Weight(i, j) : 1.0;
        p.insert(p.end(), {q.X() * wt, q.Y() * wt, q.Z() * wt});
        if (rat)
          p.push_back(wt);
      }
    const int nurbs = w.alloc();
    const int verts = w.vertices_node(p);
    int       um = 0, vm = 0;
    const int uk = w.knot_nodes(b->UKnots(), b->UMultiplicities(), um);
    const int vk = w.knot_nodes(b->VKnots(), b->VMultiplicities(), vm);
    Node&     ns = w.add(126, nurbs);
    ns.fields    = {fl(up), fl(vp), fn(b->UDegree()), fn(b->VDegree()), fd(b->NbUPoles()), fd(b->NbVPoles()), fu(1), fu(1),
                    fd(b->NbUKnots()), fd(b->NbVKnots()), fl(rat), fl(up || b->IsUClosed()), fl(vp || b->IsVClosed()), fu(1),
                    fn(rat ? 4 : 3), fp(verts), fp(um), fp(vm), fp(uk), fp(vk)};
    Node& nd = w.add(124, idx);
    Writer::geom_head(nd, id, owner, '+');
    nd.fields.push_back(fp(nurbs));
    nd.fields.push_back(fp(0));
    return b;
  }

  // ---- curves

  // A vertex's point (moved onto refitted edge ends).
  gp_Pnt vertex_pnt(int vi) const
  {
    auto it = vertex_fit.find(vi);
    return it != vertex_fit.end() ? gp_Pnt(it->second) : BRep_Tool::Pnt(TopoDS::Vertex(vertices(vi + 1)));
  }

  // Edge i's curve: the refitted one, or the edge's own.
  occ::handle<Geom_Curve> curve_of(const TopoDS_Edge& e, int i, double& f, double& l) const
  {
    if (!edge_fit[i].IsNull())
    {
      f = edge_fit[i]->FirstParameter();
      l = edge_fit[i]->LastParameter();
      return edge_fit[i];
    }
    return curve_of(e, f, l);
  }

  // The edge's 3D curve (location applied, trims removed) and its range.
  static occ::handle<Geom_Curve> curve_of(const TopoDS_Edge& e, double& f, double& l)
  {
    occ::handle<Geom_Curve> c = BRep_Tool::Curve(e, f, l);
    while (auto t = occ::down_cast<Geom_TrimmedCurve>(c))
      c = t->BasisCurve();
    return c;
  }

  // Curve node for an accurate edge's curve; `closed` set if a B-spline had to
  // be closed (it then needs a trimmed curve to sit on the edge).
  int curve_node(int owner, const occ::handle<Geom_Curve>& c, double f, double l, bool& closed)
  {
    closed = false;
    auto head = [&](int type, int idx) -> Node& {
      Node& n = add(type, idx);
      Writer::geom_head(n, w.next_id++, owner, '+');
      return n;
    };
    int idx = 0;
    if (auto ln = occ::down_cast<Geom_Line>(c))
    {
      idx      = w.alloc();
      Node& nd = head(30, idx);
      nd.fields.insert(nd.fields.end(), {fv(ln->Position().Location().XYZ()), fv(ln->Position().Direction().XYZ())});
    }
    else if (auto ci = occ::down_cast<Geom_Circle>(c))
    {
      idx            = w.alloc();
      const gp_Ax2 a = ci->Position();
      Node&        nd = head(31, idx);
      nd.fields.insert(nd.fields.end(), {fv(a.Location().XYZ()), fv(a.Direction().XYZ()), fv(a.XDirection().XYZ()), ff(ci->Radius())});
    }
    else if (auto el = occ::down_cast<Geom_Ellipse>(c))
    {
      idx            = w.alloc();
      const gp_Ax2 a = el->Position();
      Node&        nd = head(32, idx);
      nd.fields.insert(nd.fields.end(), {fv(a.Location().XYZ()), fv(a.Direction().XYZ()), fv(a.XDirection().XYZ()), ff(el->MajorRadius()), ff(el->MinorRadius())});
    }
    else if (occ::handle<Geom_BSplineCurve> r = ring_bspline(c, f, l))
    {
      r->SetNotPeriodic();
      idx = w.b_curve_3d(owner, r, true);
    }
    else
    {
      occ::handle<Geom_BSplineCurve> b = to_bspline(c, f, l);
      closed                           = b->IsClosed();
      idx                              = w.b_curve_3d(owner, b);
    }
    chain_curve.push_back(idx);
    return idx;
  }

  int geometric_owner(int owner, int shared)
  {
    const int g = w.alloc();
    Node&     n = add(141, g);
    n.fields    = {fp(owner), fp(g), fp(g), fp(shared)};
    return g;
  }

  // Add a dependant to `shared`'s ring of geometric owners.
  void depend(int shared, int dependant)
  {
    const int g    = geometric_owner(dependant, shared);
    Field&    head = node(shared).fields[5];
    if (head.i == 0)
    {
      head.i = g;
      return;
    }
    // Insert g after the head in the ring.
    const int h    = (int)head.i;
    const int next = (int)node(h).fields[1].i;
    node(g).fields[1].i    = next;
    node(g).fields[2].i    = h;
    node(h).fields[1].i    = g;
    node(next).fields[2].i = g;
  }

  // A face's OCCT (u, v) as its XT surface's (as fin_curve maps a pcurve's poles).
  gp_Pnt2d xt_uv(int face, gp_Pnt2d q) const
  {
    const XSurface&                 xs = surfaces[face];
    TopLoc_Location                 sl;
    const occ::handle<Geom_Surface> s = BRep_Tool::Surface(TopoDS::Face(faces(face + 1)), sl);
    if (xs.bounded && !xs.swap && !s.IsNull())
    {
      const auto into = [](double x, double lo, double hi, double per) {
        return per <= 0 || (x >= lo && x <= hi) ? x : x - std::floor((x - lo) / per) * per;
      };
      q.SetCoord(s->IsUPeriodic() ? into(q.X(), xs.bu0, xs.bu1, s->UPeriod()) : q.X(), s->IsVPeriodic() ? into(q.Y(), xs.bv0, xs.bv1, s->VPeriod()) : q.Y());
    }
    const double qu = xs.swap ? q.Y() : q.X(), qv = xs.swap ? q.X() : q.Y();
    return gp_Pnt2d(xs.su * qu + xs.ou, xs.sv * qv);
  }

  // An INTERSECTION through a chart (its LIMITs at the first point, as live's rings), its surfaces in the order that
  // makes the curve run along the edge: their natural normals' cross product. From 30.0 on with its INTERSECTION_DATA.
  int intersection_curve(int owner, const Chart& ch)
  {
    int          k0 = 0;
    const gp_Vec n0 = surfaces[ch.face[0]].natural(ch.p[0], ch.uv[0][0].X(), ch.uv[0][0].Y());
    const gp_Vec n1 = surfaces[ch.face[1]].natural(ch.p[0], ch.uv[1][0].X(), ch.uv[1][0].Y());
    if (n0.Crossed(n1).Dot(ch.tangent[0]) < 0)
      k0 = 1;
    const int k1 = 1 - k0, n = (int)ch.p.size();
    const int chart = w.alloc(), limit = w.alloc(), idx = w.alloc();
    {
      Node& c     = add(40, chart);
      c.variable  = true;
      c.var_count = n;
      c.fields    = {ff(0), ff(1), fd(n), ff(ch.chordal), ff(ch.angular), ff_null(), ff_null()};
      for (const gp_Pnt& p : ch.p)
        c.fields.push_back(fv(p.XYZ()));
    }
    {
      Node& lm     = add(41, limit);
      lm.variable  = true;
      lm.var_count = 1;
      lm.fields    = {fc('H'), fv(ch.p[0].XYZ())};
    }
    const int s0 = surfaces[ch.face[k0]].index, s1 = surfaces[ch.face[k1]].index;
    {
      Node& x = add(38, idx);
      Writer::geom_head(x, w.next_id++, owner, '+');
      x.fields.insert(x.fields.end(), {fp(s0), fp(s1), fp(chart), fp(limit), fp(limit)});
    }
    if (w.schema >= 30000)
    {
      const int data = w.alloc();
      Node&     d    = add(204, data);
      d.variable     = true;
      d.var_count    = 4 * n;
      d.fields       = {fu(4)};
      for (int j = 0; j < n; ++j)
      {
        const gp_Pnt2d a = xt_uv(ch.face[k0], ch.uv[k0][j]), b = xt_uv(ch.face[k1], ch.uv[k1][j]);
        for (const double v : {a.X(), a.Y(), b.X(), b.Y()})
          d.fields.push_back(ff(v));
      }
      node(idx).extra["intersection_data"] = fp(data);
    }
    chain_curve.push_back(idx);
    depend(s0, idx);
    depend(s1, idx);
    return idx;
  }

  int trimmed(int owner, int basis, const gp_Pnt& p1, const gp_Pnt& p2, double t1, double t2)
  {
    const int idx = w.alloc();
    Node&     n   = add(133, idx);
    Writer::geom_head(n, w.next_id++, owner, '+');
    n.fields.insert(n.fields.end(), {fp(basis), fv(p1.XYZ()), fv(p2.XYZ()), ff(t1), ff(t2)});
    chain_curve.push_back(idx);
    depend(basis, idx);
    return idx;
  }

  // Trimmed SP-curve of a tolerant edge's fin: the OCCT pcurve on the face's
  // XT surface, run along the fin (Parasolid's convention, as NX writes
  // them): on a negative fin, a B-curve of negative sense trimmed from its
  // end back to its start.
  int fin_curve(int fin_node, const TopoDS_Edge& e, int face, bool positive)
  {
    const TopoDS_Face& F = TopoDS::Face(faces(face + 1));
    double             f, l;
    TopoDS_Edge        ef = e;
    ef.Orientation(TopAbs_FORWARD);
    occ::handle<Geom2d_Curve> pc = BRep_Tool::CurveOnSurface(ef, F, f, l);
    if (pc.IsNull())
      fail_op("parasolid: edge without a curve on its face");
    occ::handle<Geom2d_BSplineCurve> b = Geom2dConvert::CurveToBSplineCurve(new Geom2d_TrimmedCurve(pc, f, l));
    if (b->IsPeriodic())
    {
      b->SetNotPeriodic();
      b->Segment(f, l);
    }
    const XSurface&     xs  = surfaces[face];
    // On a periodic surface written over one range (an offset's B-surface basis over the face's), the curve in the
    // period that range holds (c2-rings-loft's Shell walls: a fin a period off, the edge rebuilt from it 9 mm away).
    TopLoc_Location                 sl;
    const occ::handle<Geom_Surface> occ_s = BRep_Tool::Surface(F, sl);
    if (xs.bounded && !xs.swap && !occ_s.IsNull())
    {
      const gp_Pnt2d mid = b->Value((b->FirstParameter() + b->LastParameter()) / 2);
      const auto     into = [](double x, double lo, double hi, double per) {
        if (per <= 0 || (x >= lo && x <= hi))
          return 0.0;
        return -std::floor((x - lo) / per) * per;
      };
      const double du = occ_s->IsUPeriodic() ? into(mid.X(), xs.bu0, xs.bu1, occ_s->UPeriod()) : 0.0;
      const double dv = occ_s->IsVPeriodic() ? into(mid.Y(), xs.bv0, xs.bv1, occ_s->VPeriod()) : 0.0;
      if (du != 0 || dv != 0)
        b->Translate(gp_Vec2d(du, dv));
    }
    const bool          rat = b->IsRational();
    std::vector<double> p;
    for (int i = 1; i <= b->NbPoles(); ++i)
    {
      const gp_Pnt2d q  = b->Pole(i);
      const double   wt = rat ? b->Weight(i) : 1.0;
      const double   qu = xs.swap ? q.Y() : q.X(), qv = xs.swap ? q.X() : q.Y();
      const double   u = xs.su * qu + xs.ou, v = xs.sv * qv;
      p.insert(p.end(), {u * wt, v * wt});
      if (rat)
        p.push_back(wt);
    }
    const int bc = w.b_curve(0, p, rat ? 3 : 2, rat, b->Degree(), b->NbPoles(), b->Knots(), b->Multiplicities(), false);
    const int sp = w.alloc();
    Node&     n  = add(137, sp);
    Writer::geom_head(n, w.next_id++, body, positive ? '+' : '-');
    n.fields.insert(n.fields.end(), {fp(xs.index), fp(bc), fp(0), ff_null()});
    chain_curve.push_back(sp);
    depend(xs.index, sp);
    TopLoc_Location           loc;
    occ::handle<Geom_Surface> surf = BRep_Tool::Surface(F, loc);
    auto at = [&](double t) { return surf->Value(pc->Value(t).X(), pc->Value(t).Y()).Transformed(loc.Transformation()); };
    return positive ? trimmed(fin_node, sp, at(f), at(l), f, l) : trimmed(fin_node, sp, at(l), at(f), l, f);
  }

  // The point on both faces' surfaces in the plane through x0 normal to t
  // (Newton from the pcurves' (u, v)).
  static bool on_both(const BRepAdaptor_Surface& a1, const BRepAdaptor_Surface& a2, gp_Pnt2d& p1, gp_Pnt2d& p2, const gp_Pnt& x0,
                      const gp_Vec& t, gp_Pnt& out)
  {
    double u1 = p1.X(), v1 = p1.Y(), u2 = p2.X(), v2 = p2.Y();
    for (int it = 0; it < 40; ++it)
    {
      gp_Pnt q1, q2;
      gp_Vec s1u, s1v, s2u, s2v;
      a1.D1(u1, v1, q1, s1u, s1v);
      a2.D1(u2, v2, q2, s2u, s2v);
      const gp_Vec d(q2, q1);
      const double g = t.Dot(gp_Vec(x0, q1));
      math_Matrix  J(1, 4, 1, 4);
      math_Vector  F(1, 4), X(1, 4);
      for (int k = 1; k <= 3; ++k)
      {
        J(k, 1) = s1u.Coord(k);
        J(k, 2) = s1v.Coord(k);
        J(k, 3) = -s2u.Coord(k);
        J(k, 4) = -s2v.Coord(k);
        F(k)    = -d.Coord(k);
      }
      J(4, 1) = t.Dot(s1u);
      J(4, 2) = t.Dot(s1v);
      J(4, 3) = J(4, 4) = 0;
      F(4)              = -g;
      math_Gauss G(J);
      if (!G.IsDone())
        return false;
      G.Solve(F, X);
      u1 += X(1), v1 += X(2), u2 += X(3), v2 += X(4);
      if (d.Magnitude() < 1e-14 && std::abs(g) < 1e-14 && X.Norm() < 1e-12)
      {
        out = a1.Value(u1, v1);
        p1.SetCoord(u1, v1);
        p2.SetCoord(u2, v2);
        return true;
      }
    }
    return false;
  }

  // An edge's curve through exact intersection points of its two faces (same
  // parameter range; ends in the normal planes through its vertices), or null
  // when that doesn't come within a tenth of Parasolid's precision.
  static occ::handle<Geom_Curve> refit(const TopoDS_Edge& e, const TopoDS_Face& F1, const TopoDS_Face& F2)
  {
    double                    f, l, f1, l1, f2, l2;
    occ::handle<Geom_Curve>   c  = BRep_Tool::Curve(e, f, l); // location applied
    occ::handle<Geom2d_Curve> q1 = BRep_Tool::CurveOnSurface(e, F1, f1, l1), q2 = BRep_Tool::CurveOnSurface(e, F2, f2, l2);
    if (c.IsNull() || q1.IsNull() || q2.IsNull() || F1.IsSame(F2) || std::abs(f1 - f) + std::abs(l1 - l) + std::abs(f2 - f) + std::abs(l2 - l) > 1e-9 * (1 + std::abs(l - f)))
      return {};
    const BRepAdaptor_Surface a1(F1, false), a2(F2, false);
    const gp_Pnt              vf = BRep_Tool::Pnt(TopExp::FirstVertex(e)), vl = BRep_Tool::Pnt(TopExp::LastVertex(e));
    // Exact point at t, from x0 (the curve's point, or a vertex at the ends).
    auto exact = [&](double t, const gp_Pnt* x0, gp_Pnt& out) {
      gp_Pnt p;
      gp_Vec d;
      c->D1(t, p, d);
      if (d.Magnitude() < 1e-12)
        return false;
      gp_Pnt2d p1 = q1->Value(t), p2 = q2->Value(t);
      // (Newton may run off a surface's domain and its evaluation throw: an offset face's edge, cf-hose-routing.)
      try
      {
        return on_both(a1, a2, p1, p2, x0 ? *x0 : p, d.Normalized(), out);
      }
      catch (const Standard_Failure&)
      {
        return false;
      }
    };
    for (int n = 64; n <= 1024; n *= 2)
    {
      occ::handle<NCollection_HArray1<gp_Pnt>> P = new NCollection_HArray1<gp_Pnt>(1, n + 1);
      occ::handle<NCollection_HArray1<double>> T = new NCollection_HArray1<double>(1, n + 1);
      for (int j = 0; j <= n; ++j)
      {
        const double t = j == n ? l : f + (l - f) * j / n;
        gp_Pnt       o;
        if (!exact(t, j == 0 ? &vf : j == n ? &vl : nullptr, o))
          return {};
        P->SetValue(j + 1, o);
        T->SetValue(j + 1, t);
      }
      GeomAPI_Interpolate in(P, T, false, 1e-12);
      in.Perform();
      if (!in.IsDone())
        return {};
      occ::handle<Geom_BSplineCurve> b = in.Curve();
      double                         dev = 0;
      for (int j = 0; j < 2 * n && dev <= kPrecision / 10; ++j)
      {
        const double t = f + (l - f) * (j + 0.5) / (2 * n);
        gp_Pnt       o;
        const gp_Pnt x0 = b->Value(t);
        if (!exact(t, &x0, o))
          return {};
        dev = std::max(dev, o.Distance(x0));
      }
      if (dev <= kPrecision / 10)
        return b;
    }
    return {};
  }

  // on_both for a chart point: steps halved until the residual drops, the point taken when it's within a tenth of the
  // precision (it isn't where two walls meet tangent, as cf-hose-routing's joints do: no chart, the edge stays tolerant).
  static bool on_both_damped(const BRepAdaptor_Surface& a1, const BRepAdaptor_Surface& a2, gp_Pnt2d& p1, gp_Pnt2d& p2, const gp_Pnt& x0,
                             const gp_Vec& t, gp_Pnt& out)
  {
    double x[4] = {p1.X(), p1.Y(), p2.X(), p2.Y()};
    auto   residual = [&](const double* y, gp_Pnt& q1, gp_Pnt& q2, gp_Vec* s) {
      if (s)
      {
        a1.D1(y[0], y[1], q1, s[0], s[1]);
        a2.D1(y[2], y[3], q2, s[2], s[3]);
      }
      else
      {
        q1 = a1.Value(y[0], y[1]);
        q2 = a2.Value(y[2], y[3]);
      }
      const double g = t.Dot(gp_Vec(x0, q1));
      return q1.SquareDistance(q2) + g * g;
    };
    gp_Pnt q1, q2;
    gp_Vec s[4];
    double r = residual(x, q1, q2, s);
    for (int it = 0; it < 60 && r > 1e-28; ++it)
    {
      const gp_Vec d(q2, q1);
      math_Matrix  J(1, 4, 1, 4);
      math_Vector  F(1, 4), X(1, 4);
      for (int k = 1; k <= 3; ++k)
      {
        J(k, 1) = s[0].Coord(k);
        J(k, 2) = s[1].Coord(k);
        J(k, 3) = -s[2].Coord(k);
        J(k, 4) = -s[3].Coord(k);
        F(k)    = -d.Coord(k);
      }
      J(4, 1) = t.Dot(s[0]);
      J(4, 2) = t.Dot(s[1]);
      J(4, 3) = J(4, 4) = 0;
      F(4)              = -t.Dot(gp_Vec(x0, q1));
      math_Gauss G(J);
      if (!G.IsDone())
        break;
      G.Solve(F, X);
      bool better = false;
      for (double lambda = 1; lambda > 1e-4 && !better; lambda /= 2)
      {
        const double y[4] = {x[0] + lambda * X(1), x[1] + lambda * X(2), x[2] + lambda * X(3), x[3] + lambda * X(4)};
        gp_Pnt       r1, r2;
        const double ry = residual(y, r1, r2, nullptr);
        if (ry < r)
        {
          std::copy(y, y + 4, x);
          better = true;
        }
      }
      if (!better)
        break;
      r = residual(x, q1, q2, s);
    }
    if (r > kPrecision * kPrecision / 100)
      return false;
    p1.SetCoord(x[0], x[1]);
    p2.SetCoord(x[2], x[3]);
    out = q1;
    return true;
  }

  // A closed edge's chart (live's tolerant hose rings: INTERSECTION of the offset wall and the cap plane, 20 points):
  // exact points of its faces' surfaces' intersection near the edge, or empty when Newton fails, a point strays past
  // the edge's tolerance or the surfaces meet at less than 6 degrees.
  static Chart chart_of(const TopoDS_Edge& e, const TopoDS_Face& F1, const TopoDS_Face& F2)
  {
    double                    f, l, f1, l1, f2, l2;
    occ::handle<Geom_Curve>   c  = BRep_Tool::Curve(e, f, l);
    occ::handle<Geom2d_Curve> q1 = BRep_Tool::CurveOnSurface(e, F1, f1, l1), q2 = BRep_Tool::CurveOnSurface(e, F2, f2, l2);
    if (c.IsNull() || q1.IsNull() || q2.IsNull() || F1.IsSame(F2) || std::abs(f1 - f) + std::abs(l1 - l) + std::abs(f2 - f) + std::abs(l2 - l) > 1e-9 * (1 + std::abs(l - f)))
      return {};
    const BRepAdaptor_Surface a1(F1, false), a2(F2, false);
    const double              tol = 2 * BRep_Tool::Tolerance(e);
    // The exact point at t (its (u, v) on each surface and the intersection's direction there, along the edge's).
    auto exact = [&](double t, gp_Pnt& o, gp_Pnt2d& p1, gp_Pnt2d& p2, gp_Vec& dir) {
      gp_Pnt p;
      gp_Vec d;
      c->D1(t, p, d);
      p1 = q1->Value(t), p2 = q2->Value(t);
      try
      {
        if (d.Magnitude() < 1e-12 || !on_both_damped(a1, a2, p1, p2, p, d.Normalized(), o) || o.Distance(p) > tol)
          return false;
        gp_Pnt x;
        gp_Vec u1, v1, u2, v2;
        a1.D1(p1.X(), p1.Y(), x, u1, v1);
        a2.D1(p2.X(), p2.Y(), x, u2, v2);
        const gp_Vec n1 = u1.Crossed(v1), n2 = u2.Crossed(v2);
        if (n1.Magnitude() < 1e-12 || n2.Magnitude() < 1e-12)
          return false;
        dir = n1.Normalized().Crossed(n2.Normalized());
        if (dir.Magnitude() < std::sin(6 * M_PI / 180))
          return false;
        dir.Normalize();
        if (dir.Dot(d) < 0)
          dir.Reverse();
        return true;
      }
      catch (const Standard_Failure&)
      {
        return false;
      }
    };
    constexpr int n = 19;
    Chart         ch;
    for (int j = 0; j < n; ++j)
    {
      gp_Pnt   o;
      gp_Pnt2d p1, p2;
      gp_Vec   dir;
      if (!exact(f + (l - f) * j / n, o, p1, p2, dir))
        return {};
      ch.p.push_back(o);
      ch.uv[0].push_back(p1);
      ch.uv[1].push_back(p2);
      ch.tangent.push_back(dir);
    }
    for (int j = 0; j < n; ++j)
    {
      gp_Pnt   o;
      gp_Pnt2d p1, p2;
      gp_Vec   dir;
      if (!exact(f + (l - f) * (j + 0.5) / n, o, p1, p2, dir))
        return {};
      const gp_Pnt mid((ch.p[j].XYZ() + ch.p[(j + 1) % n].XYZ()) / 2);
      ch.chordal = std::max(ch.chordal, mid.Distance(o));
      ch.angular = std::max(ch.angular, ch.tangent[j].Angle(ch.tangent[(j + 1) % n]));
    }
    ch.p.push_back(ch.p[0]);
    ch.uv[0].push_back(ch.uv[0][0]);
    ch.uv[1].push_back(ch.uv[1][0]);
    ch.tangent.push_back(ch.tangent[0]);
    return ch;
  }

  // Largest distance between the edge's curve and its faces (same parameter).
  static double deviation(const TopoDS_Edge& e, const std::vector<TopoDS_Face>& fs)
  {
    double                  f, l;
    occ::handle<Geom_Curve> c = BRep_Tool::Curve(e, f, l);
    if (c.IsNull())
      return 1e9;
    double dev = 0;
    for (const TopoDS_Face& F : fs)
    {
      double                    pf, pl;
      occ::handle<Geom2d_Curve> pc = BRep_Tool::CurveOnSurface(e, F, pf, pl);
      if (pc.IsNull())
        return 1e9;
      TopLoc_Location           loc;
      occ::handle<Geom_Surface> s = BRep_Tool::Surface(F, loc);
      for (int i = 0; i <= 20; ++i)
      {
        const double   t  = f + (l - f) * i / 20.0;
        const gp_Pnt2d uv = pc->Value(pf + (pl - pf) * i / 20.0);
        dev               = std::max(dev, c->Value(t).Distance(s->Value(uv.X(), uv.Y()).Transformed(loc.Transformation())));
      }
    }
    return dev;
  }

  // ---- topology

  void write(const TopoDS_Shape& shape)
  {
    // Shells: (OCCT shell, solid region or 0, void region, inner?) per shell.
    struct ShellIn
    {
      TopoDS_Shape shell;
      int          solid_region = 0, void_region = 0, back = 0, front = 0;
    };
    std::vector<ShellIn> shells;
    std::vector<int>     regions; // in chain order, the infinite void first
    std::vector<char>    region_type;
    const int            infinite = w.alloc();
    regions.push_back(infinite);
    region_type.push_back('V');
    if (solid_body)
    {
      std::vector<int> cavities;
      for (TopExp_Explorer ex(shape, TopAbs_SOLID); ex.More(); ex.Next())
      {
        const TopoDS_Solid& so    = TopoDS::Solid(ex.Current());
        const TopoDS_Shell  outer = BRepClass3d::OuterShell(so);
        const int           r     = w.alloc();
        regions.push_back(r);
        region_type.push_back('S');
        for (TopExp_Explorer es(so, TopAbs_SHELL); es.More(); es.Next())
        {
          ShellIn si{es.Current(), r, infinite};
          if (!outer.IsNull() && !es.Current().IsSame(outer))
          {
            si.void_region = w.alloc();
            cavities.push_back(si.void_region);
          }
          shells.push_back(si);
        }
      }
      for (int c : cavities)
      {
        regions.push_back(c);
        region_type.push_back('V');
      }
    }
    else
    {
      for (TopExp_Explorer es(shape, TopAbs_SHELL); es.More(); es.Next())
        shells.push_back({es.Current(), 0, infinite});
      for (TopExp_Explorer ef(shape, TopAbs_FACE, TopAbs_SHELL); ef.More(); ef.Next())
        shells.push_back({ef.Current(), 0, infinite});
    }
    if (shells.empty())
      fail_invalid("parasolid: the shape has no faces");
    for (auto& si : shells)
    {
      si.back  = w.alloc();
      si.front = solid_body ? w.alloc() : si.back;
    }

    // Faces as oriented in their shells.
    std::vector<int> face_shell_of; // index into shells
    for (size_t k = 0; k < shells.size(); ++k)
      for (TopExp_Explorer ef(shells[k].shell, TopAbs_FACE); ef.More(); ef.Next())
        if (faces.Add(ef.Current()) > (int)face_shell_of.size())
          face_shell_of.push_back((int)k);
    const int nf = faces.Extent();
    face_idx.resize(nf);
    for (int i = 0; i < nf; ++i)
      face_idx[i] = w.alloc();

    for (int fi = 0; fi < nf; ++fi)
      TopExp::MapShapesAndAncestors(faces(fi + 1), TopAbs_EDGE, TopAbs_FACE, edge_faces);
    // Fins (seams of periodic surfaces and degenerate edges dropped), in loops.
    face_loops.resize(nf);
    for (int fi = 0; fi < nf; ++fi)
      for (const auto& cycle : exchange_loops(TopoDS::Face(faces(fi + 1)), RoundSplines::Parasolid))
        for (const TopoDS_Edge& e : cycle)
          for (const TopoDS_Vertex& v : {TopExp::FirstVertex(e), TopExp::LastVertex(e)})
          {
            if (!kept_at.Contains(v))
              kept_at.Add(v, NCollection_List<TopoDS_Shape>());
            NCollection_List<TopoDS_Shape>& l = kept_at.ChangeFromKey(v);
            bool seen = false;
            for (const TopoDS_Shape& x : l)
              seen = seen || x.IsSame(e);
            if (!seen)
              l.Append(e);
          }
    for (int fi = 0; fi < nf; ++fi)
      for (auto cycle : exchange_loops(TopoDS::Face(faces(fi + 1)), RoundSplines::Parasolid))
      {
        whole_ring(cycle);
        fused_arcs(cycle);
        const size_t first = fins.size();
        for (const TopoDS_Edge& e : cycle)
        {
          XFin fin;
          fin.index    = w.alloc();
          fin.positive = e.Orientation() == TopAbs_FORWARD;
          fin.face     = fi;
          fin.occ      = e;
          fins.push_back(fin);
        }
        const int    loop = w.alloc();
        const size_t n    = cycle.size();
        for (size_t k = 0; k < n; ++k)
        {
          XFin& x    = fins[first + k];
          x.loop     = loop;
          x.forward  = fins[first + (k + 1) % n].index;
          x.backward = fins[first + (k + n - 1) % n].index;
        }
        face_loops[fi].push_back(loop);
        face_loops[fi].push_back(fins[first].index); // (loop, first fin) pairs
      }
    // A cone face reaching its apex has the apex as an isolated loop (Parasolid
    // rejects the face otherwise: Onshape G13).
    std::vector<std::pair<int, TopoDS_Vertex>> apexes;
    for (int fi = 0; fi < nf; ++fi)
    {
      const TopoDS_Face& F = TopoDS::Face(faces(fi + 1));
      TopLoc_Location    loc;
      if (occ::down_cast<Geom_ConicalSurface>(basis_surface(BRep_Tool::Surface(F, loc))).IsNull())
        continue;
      for (TopExp_Explorer ee(F, TopAbs_EDGE); ee.More(); ee.Next())
        if (BRep_Tool::Degenerated(TopoDS::Edge(ee.Current())))
          apexes.emplace_back(fi, TopExp::FirstVertex(TopoDS::Edge(ee.Current())));
    }

    // Edges and vertices of the kept fins.
    for (size_t k = 0; k < fins.size(); ++k)
    {
      TopoDS_Edge e = fins[k].occ;
      e.Orientation(TopAbs_FORWARD);
      const int ei = edges.Add(e);
      if (ei > (int)edge_fins.size())
        edge_fins.emplace_back();
      edge_fins[ei - 1].push_back((int)k);
      fins[k].edge = ei;
    }
    const int ne = edges.Extent();
    edge_idx.resize(ne);
    edge_tol.assign(ne, 0.0);
    edge_fit.assign(ne, occ::handle<Geom_Curve>());
    edge_chart.assign(ne, Chart());
    for (int i = 0; i < ne; ++i)
    {
      edge_idx[i] = w.alloc();
      const TopoDS_Edge& e = TopoDS::Edge(edges(i + 1));
      vertices.Add(TopExp::FirstVertex(e));
      vertices.Add(TopExp::LastVertex(e));
      if (edge_fins[i].size() > 2)
        fail_unsupported("parasolid: non-manifold edge");
      if (edge_fins[i].size() == 2 && fins[edge_fins[i][0]].positive == fins[edge_fins[i][1]].positive)
        fail_op("parasolid: an edge is used twice the same way");
      std::vector<TopoDS_Face> fs;
      for (int k : edge_fins[i])
        fs.push_back(TopoDS::Face(faces(fins[k].face + 1)));
      const double dev = deviation(e, fs);
      if (dev > kPrecision && fs.size() == 2 && TopExp::FirstVertex(e).IsSame(TopExp::LastVertex(e)))
      {
        edge_chart[i] = chart_of(e, fs[0], fs[1]);
        for (int k = 0; k < 2 && !edge_chart[i].p.empty(); ++k)
          edge_chart[i].face[k] = fins[edge_fins[i][k]].face;
      }
      if (dev > kPrecision && fs.size() == 2 && edge_chart[i].p.empty() && !(edge_fit[i] = refit(e, fs[0], fs[1])).IsNull())
        for (int end = 0; end < 2; ++end)
        {
          // The vertex moves onto the refitted end (exact points, closer than its tolerance).
          const TopoDS_Vertex v   = end ? TopExp::LastVertex(e) : TopExp::FirstVertex(e);
          const gp_Pnt        p   = edge_fit[i]->Value(end ? edge_fit[i]->LastParameter() : edge_fit[i]->FirstParameter());
          const int           vi  = vertices.FindIndex(v) - 1;
          if (p.Distance(BRep_Tool::Pnt(v)) > BRep_Tool::Tolerance(v))
          {
            // Dropped: its other end isn't read (NIST's cap screws crashed).
            edge_fit[i].Nullify();
            break;
          }
          if (!vertex_fit.count(vi))
            vertex_fit[vi] = p.XYZ();
        }
      if (dev > kPrecision && edge_fit[i].IsNull() && edge_chart[i].p.empty())
        edge_tol[i] = std::max(BRep_Tool::Tolerance(e), 2 * dev);
    }
    for (auto& [fi, v] : apexes)
      vertices.Add(v);
    const int nv = vertices.Extent();
    vertex_idx.resize(nv);
    vertex_tol.assign(nv, 0.0);
    // Ring edges (a whole circle or ellipse) have no vertex, as Parasolid
    // writes them (live: a cylinder's caps are 2 edges and 0 vertices): their
    // vertex is left out when no other edge or apex uses it.
    std::vector<bool> ring(nv, true);
    for (auto& [fi, v] : apexes)
      ring[vertices.FindIndex(v) - 1] = false;
    for (int i = 0; i < ne; ++i)
    {
      const TopoDS_Edge& e  = TopoDS::Edge(edges(i + 1));
      const TopoDS_Vertex a = TopExp::FirstVertex(e), b = TopExp::LastVertex(e);
      double                  f, l;
      occ::handle<Geom_Curve> c = BRep_Tool::Curve(e, f, l);
      while (auto t = occ::down_cast<Geom_TrimmedCurve>(c))
        c = t->BasisCurve();
      const bool conic = (!occ::down_cast<Geom_Circle>(c).IsNull() || !occ::down_cast<Geom_Ellipse>(c).IsNull()) && std::abs(l - f - 2 * M_PI) < 1e-9;
      const bool whole = a.IsSame(b) && edge_tol[i] == 0 && edge_fit[i].IsNull() && (conic || !edge_chart[i].p.empty() || !ring_bspline(c, f, l).IsNull());
      if (!whole)
      {
        ring[vertices.FindIndex(a) - 1] = false;
        ring[vertices.FindIndex(b) - 1] = false;
      }
    }
    for (int i = 0; i < nv; ++i)
      vertex_idx[i] = ring[i] ? 0 : w.alloc();
    for (auto& [fi, v] : apexes)
    {
      XFin x;
      x.index    = w.alloc();
      x.loop     = w.alloc();
      x.forward  = x.backward = x.index;
      x.isolated = true;
      x.face     = fi;
      x.vertex   = vertex_idx[vertices.FindIndex(v) - 1];
      x.occ      = TopoDS_Edge();
      face_loops[fi].push_back(x.loop);
      face_loops[fi].push_back(x.index);
      fins.push_back(x);
    }
    // Tolerant vertices: at tolerant edges, or off an accurate edge's curve end.
    for (int i = 0; i < ne; ++i)
    {
      const TopoDS_Edge& e = TopoDS::Edge(edges(i + 1));
      double             f, l;
      occ::handle<Geom_Curve> c = curve_of(e, i, f, l);
      for (int end = 0; end < 2; ++end)
      {
        const TopoDS_Vertex v  = end ? TopExp::LastVertex(e) : TopExp::FirstVertex(e);
        const int           vi = vertices.FindIndex(v) - 1;
        double              gap = c.IsNull() ? 1e9 : c->Value(end ? l : f).Distance(vertex_pnt(vi));
        if (edge_tol[i] > 0 || gap > kPrecision / 2) // accurate vertices: half the resolution
          vertex_tol[vi] = std::max({vertex_tol[vi], BRep_Tool::Tolerance(v), edge_tol[i], 2 * gap});
      }
    }

    // Dummy fins for edges with one face (sheets), then each edge's two fins.
    for (int i = 0; i < ne; ++i)
    {
      if (edge_fins[i].size() == 1)
      {
        XFin d;
        d.index    = w.alloc();
        d.dummy    = true;
        d.positive = !fins[edge_fins[i][0]].positive;
        d.edge     = i + 1;
        d.occ      = fins[edge_fins[i][0]].occ;
        edge_fins[i].push_back((int)fins.size());
        fins.push_back(d);
      }
      XFin& a = fins[edge_fins[i][0]];
      XFin& b = fins[edge_fins[i][1]];
      a.other = b.index;
      b.other = a.index;
      const TopoDS_Edge& e = TopoDS::Edge(edges(i + 1));
      for (int k : edge_fins[i])
      {
        XFin& x = fins[k];
        // The fin's forward vertex: the edge's end for a positive fin.
        const TopoDS_Vertex v = x.positive ? TopExp::LastVertex(e) : TopExp::FirstVertex(e);
        x.vertex              = vertex_idx[vertices.FindIndex(v) - 1];
      }
    }
    std::vector<int> vertex_fin(nv, 0);
    for (auto& x : fins)
    {
      if (x.dummy)
        continue;
      if (x.isolated)
      {
        const int vi   = (int)(std::find(vertex_idx.begin(), vertex_idx.end(), x.vertex) - vertex_idx.begin());
        x.next_at_vx   = vertex_fin[vi];
        vertex_fin[vi] = x.index;
        continue;
      }
      const TopoDS_Edge& e  = TopoDS::Edge(edges(x.edge));
      const int          vi = vertices.FindIndex(x.positive ? TopExp::LastVertex(e) : TopExp::FirstVertex(e)) - 1;
      if (!vertex_idx[vi])
        continue;
      x.next_at_vx   = vertex_fin[vi];
      vertex_fin[vi] = x.index;
    }

    // Surfaces and face senses.
    face_sense.resize(nf);
    for (int fi = 0; fi < nf; ++fi)
    {
      const TopoDS_Face& F = TopoDS::Face(faces(fi + 1));
      surfaces.push_back(surface_of(F, face_idx[fi]));
      double u0, u1, v0, v1;
      BRepTools::UVBounds(F, u0, u1, v0, v1);
      BRepAdaptor_Surface ad(F);
      double              best = 0;
      for (double s : {0.5, 0.37, 0.71, 0.13})
      {
        const double      u = u0 + (u1 - u0) * s, v = v0 + (v1 - v0) * s;
        BRepLProp_SLProps pr(ad, u, v, 1, 1e-12);
        if (!pr.IsNormalDefined())
          continue;
        gp_Vec n = pr.Normal();
        if (F.Orientation() == TopAbs_REVERSED)
          n.Reverse();
        const gp_Vec nat = surfaces.back().natural(pr.Value(), u, v);
        if (nat.Magnitude() > 0)
        {
          best = n.Dot(nat.Normalized());
          if (std::abs(best) > 1e-3)
            break;
        }
      }
      if (std::abs(best) < 1e-3)
        fail_op("parasolid: no surface normal on a face");
      face_sense[fi] = best > 0 ? '+' : '-';
    }

    // Curves: accurate edges carry theirs (trimmed at tolerant vertices or
    // when closed), tolerant edges' fins carry trimmed SP-curves.
    edge_curve.assign(ne, 0);
    for (int i = 0; i < ne; ++i)
    {
      const TopoDS_Edge& e = TopoDS::Edge(edges(i + 1));
      if (edge_tol[i] > 0)
      {
        for (int k : edge_fins[i])
          if (!fins[k].dummy)
            fins[k].curve = fin_curve(fins[k].index, e, fins[k].face, fins[k].positive);
        continue;
      }
      if (!edge_chart[i].p.empty())
      {
        edge_curve[i] = intersection_curve(edge_idx[i], edge_chart[i]);
        continue;
      }
      double                  f, l;
      occ::handle<Geom_Curve> c = curve_of(e, i, f, l);
      const int               vf = vertices.FindIndex(TopExp::FirstVertex(e)) - 1;
      const int               vl = vertices.FindIndex(TopExp::LastVertex(e)) - 1;
      const bool              trim_ends = vertex_tol[vf] > 0 || vertex_tol[vl] > 0;
      bool                    closed    = false;
      const int               cn        = curve_node(trim_ends ? body : edge_idx[i], c, f, l, closed);
      if (!trim_ends && !closed)
      {
        edge_curve[i] = cn;
        continue;
      }
      if (c->IsPeriodic())
      {
        // parm_1 in the base range [0, period).
        const double period = c->Period(), shift = std::floor(f / period) * period;
        edge_curve[i]       = trimmed(edge_idx[i], cn, c->Value(f), c->Value(l), f - shift, l - shift);
      }
      else
        edge_curve[i] = trimmed(edge_idx[i], cn, c->Value(f), c->Value(l), f, l);
    }

    // ---- nodes
    const int hi_id_placeholder = 0;
    (void)hi_id_placeholder;
    for (size_t r = 0; r < regions.size(); ++r)
    {
      int first_shell = 0, last = 0;
      for (auto& si : shells)
      {
        int sh = 0;
        if (si.solid_region == regions[r])
          sh = si.back;
        else if (si.void_region == regions[r])
          sh = si.front;
        if (!sh || sh == last)
          continue;
        if (!first_shell)
          first_shell = sh;
        last = sh;
      }
      Node& n  = add(19, regions[r]);
      n.fields = {fd(w.next_id++), fp(0), fp(body), fp(r + 1 < regions.size() ? regions[r + 1] : 0), fp(r ? regions[r - 1] : 0), fp(first_shell), fc(region_type[r])};
    }
    // Shells: chained per region in `shells` order.
    std::map<int, std::vector<int>> region_shells;
    for (auto& si : shells)
    {
      if (si.solid_region)
        region_shells[si.solid_region].push_back(si.back);
      if (std::find(region_shells[si.void_region].begin(), region_shells[si.void_region].end(), si.front) == region_shells[si.void_region].end())
        region_shells[si.void_region].push_back(si.front);
    }
    auto next_in = [&](int region, int sh) {
      const auto& v = region_shells[region];
      auto        it = std::find(v.begin(), v.end(), sh);
      return (it != v.end() && it + 1 != v.end()) ? *(it + 1) : 0;
    };
    // Faces of each XT shell (back and front chains).
    std::map<int, std::vector<int>> back_faces, front_faces;
    for (int fi = 0; fi < nf; ++fi)
    {
      const ShellIn& si = shells[face_shell_of[fi]];
      back_faces[si.back].push_back(fi);
      front_faces[si.front].push_back(fi);
    }
    for (auto& si : shells)
    {
      const std::vector<int> ids = solid_body ? std::vector<int>{si.back, si.front} : std::vector<int>{si.back};
      for (int sh : ids)
      {
        const bool  back_side = sh == si.back && solid_body;
        const int   region    = back_side ? si.solid_region : si.void_region;
        const auto& bf        = back_faces[sh];
        const auto& ff_       = front_faces[sh];
        Node&       n         = add(13, sh);
        const int   shell_body = (!solid_body || back_side) ? body : 0;
        n.fields = {fd(w.next_id++), fp(0), fp(shell_body), fp(next_in(region, sh)), fp(bf.empty() ? 0 : face_idx[bf[0]]), fp(0), fp(0), fp(region), fp(ff_.empty() ? 0 : face_idx[ff_[0]])};
      }
    }
    for (int fi = 0; fi < nf; ++fi)
    {
      const ShellIn& si   = shells[face_shell_of[fi]];
      const auto&    bf   = back_faces[si.back];
      const auto&    frf  = front_faces[si.front];
      auto           pos  = std::find(bf.begin(), bf.end(), fi) - bf.begin();
      auto           fpos = std::find(frf.begin(), frf.end(), fi) - frf.begin();
      const int      next = pos + 1 < (long)bf.size() ? face_idx[bf[pos + 1]] : 0;
      const int      prev = pos > 0 ? face_idx[bf[pos - 1]] : 0;
      const int      nfr  = fpos + 1 < (long)frf.size() ? face_idx[frf[fpos + 1]] : 0;
      const int      pfr  = fpos > 0 ? face_idx[frf[fpos - 1]] : 0;
      const auto&    lp   = face_loops[fi];
      Node&          n    = add(14, face_idx[fi]);
      n.fields = {fd(w.next_id++), fp(0), ff_null(), fp(next), fp(prev), fp(lp.empty() ? 0 : lp[0]), fp(si.back), fp(surfaces[fi].index), fc(face_sense[fi]), fp(0), fp(0), fp(nfr), fp(pfr), fp(si.front)};
      for (size_t k = 0; k < lp.size(); k += 2)
      {
        Node& L  = add(15, lp[k]);
        L.fields = {fd(w.next_id++), fp(0), fp(lp[k + 1]), fp(face_idx[fi]), fp(k + 2 < lp.size() ? lp[k + 2] : 0)};
      }
    }
    for (const XFin& x : fins)
    {
      Node& n  = add(17, x.index);
      // An isolated fin's sense is null ('?'), as Parasolid writes it (Onshape G13d: '+' is rejected).
      n.fields = {fp(0), fp(x.loop), fp(x.forward), fp(x.backward), fp(x.vertex), fp(x.other), fp(x.isolated ? 0 : edge_idx[x.edge - 1]), fp(x.curve), fp(x.next_at_vx), fc(x.isolated ? '?' : x.positive ? '+' : '-')};
    }
    for (int i = 0; i < ne; ++i)
    {
      const XFin& a  = fins[edge_fins[i][0]];
      const XFin& b  = fins[edge_fins[i][1]];
      Node&       n  = add(16, edge_idx[i]);
      n.fields       = {fd(w.next_id++), fp(0), edge_tol[i] > 0 ? ff(edge_tol[i]) : ff_null(), fp(a.positive ? a.index : b.index), fp(i ? edge_idx[i - 1] : 0), fp(i + 1 < ne ? edge_idx[i + 1] : 0), fp(edge_curve[i]), fp(0), fp(0), fp(body)};
    }
    std::vector<int> kept; // the vertices written (not rings')
    for (int i = 0; i < nv; ++i)
      if (vertex_idx[i])
        kept.push_back(i);
    for (size_t k = 0; k < kept.size(); ++k)
    {
      const int i  = kept[k];
      const int pt = w.alloc();
      Node&     p  = add(29, pt);
      p.fields     = {fd(w.next_id++), fp(0), fp(vertex_idx[i]), fp(0), fp(0), fv(vertex_pnt(i).XYZ())};
      chain_point.push_back(pt);
      Node& n  = add(18, vertex_idx[i]);
      n.fields = {fd(w.next_id++), fp(0), fp(vertex_fin[i]), fp(k ? vertex_idx[kept[k - 1]] : 0), fp(k + 1 < kept.size() ? vertex_idx[kept[k + 1]] : 0), fp(pt), vertex_tol[i] > 0 ? ff(vertex_tol[i]) : ff_null(), fp(body)};
    }
    // Boundary geometry chains (next, previous: fields 3 and 4).
    auto chain = [&](const std::vector<int>& v) {
      for (size_t k = 0; k < v.size(); ++k)
      {
        node(v[k]).fields[3].i = k + 1 < v.size() ? v[k + 1] : 0;
        node(v[k]).fields[4].i = k ? v[k - 1] : 0;
      }
      return v.empty() ? 0 : v[0];
    };
    const int bs = chain(chain_surface), bc = chain(chain_curve), bp = chain(chain_point);
    int first_solid_shell = 0;
    for (auto& si : shells)
      if (!first_solid_shell)
        first_solid_shell = si.back;
    Node& n  = add(12, body);
    n.fields = {fd(w.next_id - 1), fp(0), fp(0), fp(0), fp(0), fp(0), fp(0), ff(1000), ff(1e-8), fp(0), fp(0), fp(0), fu(1), fp(0), fu(solid_body ? 1 : 3), fu(1),
                fp(first_solid_shell), fp(bs), fp(bc), fp(bp), fp(infinite), fp(ne ? edge_idx[0] : 0), fp(kept.empty() ? 0 : vertex_idx[kept[0]])};
  }
};

// OCCT 8.0.1's BRepTools_Modifier::CreateOtherVertices asks NewCurve2d with a
// null new face ("does this pcurve change?"), which SweptToElementary then
// reads (a crash on parts of the NIST assembly). Answer as it would: a copied
// pcurve, so changed. And on a face it doesn't convert (a sphere or torus beside a converted one), an edge copied
// there makes it read its null swept surface (a crash: cf-snap-hook's Parasolid and ACIS export): just the copy, as it
// does on the other faces.
class SafeSweptToElementary : public ShapeCustom_SweptToElementary
{
public:
  // (A spindle torus too, which OCCT leaves a revolution: written whole as live writes cf-snap-hook's hole rounds.)
  bool NewSurface(const TopoDS_Face& F, occ::handle<Geom_Surface>& S, TopLoc_Location& L, double& Tol, bool& RevWires, bool& RevFace) override
  {
    if (ShapeCustom_SweptToElementary::NewSurface(F, S, L, Tol, RevWires, RevFace))
      return true;
    const auto sp = spindle_torus(F);
    if (!sp)
      return false;
    L        = sp->loc;
    S        = sp->torus;
    Tol      = BRep_Tool::Tolerance(F);
    RevWires = RevFace = sp->mirror;
    return true;
  }
  bool NewCurve2d(const TopoDS_Edge& E, const TopoDS_Face& F, const TopoDS_Edge& NewE, const TopoDS_Face& NewF, occ::handle<Geom2d_Curve>& C, double& Tol) override
  {
    if (const auto sp = spindle_torus(F))
    {
      double f, l;
      const auto c = BRep_Tool::CurveOnSurface(E, F, f, l);
      if (c.IsNull())
        return false;
      C   = spindle_pcurve(*sp, c);
      Tol = BRep_Tool::Tolerance(E);
      return true;
    }
    TopLoc_Location loc;
    const occ::handle<Geom_Surface> S = BRep_Tool::Surface(F, loc);
    const bool swept = !S.IsNull() && S->IsKind(STANDARD_TYPE(Geom_SweptSurface));
    if (!NewF.IsNull() && swept)
      return ShapeCustom_SweptToElementary::NewCurve2d(E, F, NewE, NewF, C, Tol);
    if (!NewF.IsNull() && E.IsSame(NewE))
      return false;
    double f, l;
    C = BRep_Tool::CurveOnSurface(E, F, f, l);
    if (!C.IsNull())
      C = occ::down_cast<Geom2d_Curve>(C->Copy());
    Tol = BRep_Tool::Tolerance(E);
    return true;
  }
};

TopoDS_Shape swept_to_elementary(const TopoDS_Shape& s)
{
  occ::handle<SafeSweptToElementary>                                       se = new SafeSweptToElementary();
  NCollection_DataMap<TopoDS_Shape, TopoDS_Shape, TopTools_ShapeMapHasher> context;
  BRepTools_Modifier                                                       md;
  return ShapeCustom::ApplyModifier(s, se, context, md);
}

// Prepare a shape for XT: elementary surfaces where swept/revolved ones are,
// B-splines for the other swept and offset surfaces (same parameterisation),
// revolved ones too unless `keep_spun` (and all of them when one has a profile
// the writer can't keep), and faces closed on a surface that isn't periodic
// split (B-surfaces going round are kept as `round` writes them; offset surfaces with `offsets`).
// Faces given new surfaces (`surfaces`, by the forward face), their edges' curves on them kept as they are.
class FaceSurfaces : public BRepTools_Modification
{
public:
  NCollection_DataMap<TopoDS_Shape, occ::handle<Geom_Surface>, TopTools_ShapeMapHasher> surfaces;

  bool NewSurface(const TopoDS_Face& F, occ::handle<Geom_Surface>& S, TopLoc_Location& L, double& Tol, bool& RevWires, bool& RevFace) override
  {
    const TopoDS_Shape key = F.Oriented(TopAbs_FORWARD);
    if (!surfaces.IsBound(key))
      return false;
    S = surfaces(key);
    BRep_Tool::Surface(F, L);
    Tol      = BRep_Tool::Tolerance(F);
    RevWires = RevFace = false;
    return true;
  }
  bool NewCurve(const TopoDS_Edge&, occ::handle<Geom_Curve>&, TopLoc_Location&, double&) override { return false; }
  bool NewPoint(const TopoDS_Vertex&, gp_Pnt&, double&) override { return false; }
  bool NewCurve2d(const TopoDS_Edge& E, const TopoDS_Face& F, const TopoDS_Edge& NewE, const TopoDS_Face&, occ::handle<Geom2d_Curve>& C, double& Tol) override
  {
    if (!surfaces.IsBound(F.Oriented(TopAbs_FORWARD)) && E.IsSame(NewE))
      return false;
    double f, l;
    C = BRep_Tool::CurveOnSurface(E, F, f, l);
    if (C.IsNull())
      return false;
    C   = occ::down_cast<Geom2d_Curve>(C->Copy());
    Tol = BRep_Tool::Tolerance(E);
    return true;
  }
  bool NewParameter(const TopoDS_Vertex&, const TopoDS_Edge&, double&, double&) override { return false; }
  GeomAbs_Shape Continuity(const TopoDS_Edge& E, const TopoDS_Face& F1, const TopoDS_Face& F2, const TopoDS_Edge&, const TopoDS_Face&, const TopoDS_Face&) override
  {
    return BRep_Tool::Continuity(E, F1, F2);
  }
};

// An offset face whose surface is a plane, cylinder, cone, sphere or torus (OCCT's equivalent of an offset of one), or a
// circle turned about an axis (the offset circle turned), as that surface, the same (u, v): a Shell's wall over a round
// (cf-snap-hook) written as live writes it, a torus (before, OFFSET_SURF that won't go round, cut in two). Within 1e-9 m
// at a 5 x 5 grid of the face's domain.
TopoDS_Shape offsets_as_surfaces(const TopoDS_Shape& s)
{
  occ::handle<FaceSurfaces> mod = new FaceSurfaces;
  for (TopExp_Explorer ef(s, TopAbs_FACE); ef.More(); ef.Next())
  {
    const TopoDS_Face F = TopoDS::Face(ef.Current().Oriented(TopAbs_FORWARD));
    TopLoc_Location   loc;
    const auto        off = occ::down_cast<Geom_OffsetSurface>(BRep_Tool::Surface(F, loc));
    if (off.IsNull() || mod->surfaces.IsBound(F))
      continue;
    std::vector<occ::handle<Geom_Surface>> candidates;
    if (const occ::handle<Geom_Surface> same = off->Surface(); !same.IsNull())
      candidates.push_back(same);
    if (const auto sr = occ::down_cast<Geom_SurfaceOfRevolution>(off->BasisSurface()))
    {
      occ::handle<Geom_Curve> basis = sr->BasisCurve();
      while (const auto t = occ::down_cast<Geom_TrimmedCurve>(basis))
        basis = t->BasisCurve();
      if (const auto circle = occ::down_cast<Geom_Circle>(basis))
        for (const double r : {circle->Radius() + off->Offset(), circle->Radius() - off->Offset()})
          if (r > Precision::Confusion())
          {
            gp_Circ c = circle->Circ();
            c.SetRadius(r);
            candidates.push_back(new Geom_SurfaceOfRevolution(new Geom_Circle(c), sr->Axis()));
          }
    }
    double u0, u1, v0, v1;
    BRepTools::UVBounds(F, u0, u1, v0, v1);
    for (const occ::handle<Geom_Surface>& c : candidates)
    {
      double worst = 0;
      for (int i = 0; i <= 4; ++i)
        for (int j = 0; j <= 4; ++j)
        {
          const double u = u0 + (u1 - u0) * i / 4, v = v0 + (v1 - v0) * j / 4;
          worst          = std::max(worst, c->Value(u, v).Distance(off->Value(u, v)));
        }
      if (worst < 1e-9)
      {
        mod->surfaces.Bind(F, c);
        break;
      }
    }
  }
  if (mod->surfaces.IsEmpty())
    return s;
  BRepTools_Modifier m(s, mod);
  return m.IsDone() ? m.ModifiedShape(s) : s;
}

// A closed B-surface face that won't go round periodic, made by approximating another face's surface offset over
// that surface's own (u, v) (a Shell's wall: cf-hose-routing's inner walls, degree-12 sections of the outer walls'
// offsets; Parasolid dropped their bodies periodic, live 2452 / 2975): that offset itself, as Parasolid writes it
// (live's own hose: OFFSET_SURF over the outer wall). Within 1e-7 at a 9 x 9 grid of its domain, else left.
TopoDS_Shape offsets_restored(const TopoDS_Shape& s)
{
  occ::handle<FaceSurfaces> mod = new FaceSurfaces;
  std::vector<TopoDS_Face>  bsurfs;
  for (TopExp_Explorer ef(s, TopAbs_FACE); ef.More(); ef.Next())
    if (!occ::down_cast<Geom_BSplineSurface>(BRep_Tool::Surface(TopoDS::Face(ef.Current()))).IsNull())
      bsurfs.push_back(TopoDS::Face(ef.Current().Oriented(TopAbs_FORWARD)));
  for (const TopoDS_Face& F : bsurfs)
  {
    TopLoc_Location                         lf;
    const occ::handle<Geom_BSplineSurface> sf = occ::down_cast<Geom_BSplineSurface>(BRep_Tool::Surface(F, lf));
    bool                                    up, vp, seam = false;
    for (TopExp_Explorer ee(F, TopAbs_EDGE); ee.More() && !seam; ee.Next())
      seam = BRep_Tool::IsClosed(TopoDS::Edge(ee.Current()), F);
    if (!seam || !periodic_bsurface(sf, F, up, vp).IsNull() || mod->surfaces.IsBound(F))
      continue;
    double u0, u1, v0, v1;
    BRepTools::UVBounds(F, u0, u1, v0, v1);
    for (const TopoDS_Face& G : bsurfs)
    {
      TopLoc_Location                         lg;
      const occ::handle<Geom_BSplineSurface> sg = occ::down_cast<Geom_BSplineSurface>(BRep_Tool::Surface(G, lg));
      if (G.IsSame(F) || !lg.IsEqual(lf) || mod->surfaces.IsBound(G))
        continue;
      double a0, a1, b0, b1;
      sg->Bounds(a0, a1, b0, b1);
      if (u0 < a0 - 1e-9 || u1 > a1 + 1e-9 || v0 < b0 - 1e-9 || v1 > b1 + 1e-9)
        continue;
      // The offset at each sample: along G's normal, the same everywhere, nothing across.
      std::vector<double> ds;
      double              across = 0;
      for (int i = 0; i <= 8 && across < 1e-7; ++i)
        for (int j = 0; j <= 8 && across < 1e-7; ++j)
        {
          const double u = u0 + (u1 - u0) * i / 8, v = v0 + (v1 - v0) * j / 8;
          gp_Pnt       q;
          gp_Vec       du, dv;
          sg->D1(u, v, q, du, dv);
          const gp_Vec n = du.Crossed(dv);
          if (n.Magnitude() < 1e-12)
          {
            across = 1;
            break;
          }
          const gp_Vec d(q, sf->Value(u, v));
          const double along = d.Dot(n) / n.Magnitude();
          across             = std::max(across, (d - n.Normalized() * along).Magnitude());
          ds.push_back(along);
        }
      if (across >= 1e-7 || ds.empty())
        continue;
      const auto [lo, hi] = std::minmax_element(ds.begin(), ds.end());
      const double d      = (*lo + *hi) / 2;
      if (*hi - *lo > 2e-7 || std::abs(d) < 1e-6)
        continue;
      // (Kept only where it evaluates everywhere: a basis with a pole or a kink has no normal there.)
      try
      {
        const occ::handle<Geom_OffsetSurface> off = new Geom_OffsetSurface(sg, d, true);
        for (int i = 0; i <= 16; ++i)
          for (int j = 0; j <= 16; ++j)
          {
            gp_Pnt q;
            gp_Vec du, dv;
            off->D1(u0 + (u1 - u0) * i / 16, v0 + (v1 - v0) * j / 16, q, du, dv);
          }
        mod->surfaces.Bind(F, off);
      }
      catch (const Standard_Failure&)
      {
        continue;
      }
      if (std::getenv("NOSHAPE_XT_DEBUG"))
        std::fprintf(stderr, "xt-debug offset restored: %g\n", d);
      break;
    }
  }
  if (mod->surfaces.IsEmpty())
    return s;
  BRepTools_Modifier m(s, mod);
  return m.IsDone() ? m.ModifiedShape(s) : s;
}

using ShapeSet = NCollection_Map<TopoDS_Shape, TopTools_ShapeMapHasher>;

// Closed faces cut in two, only those in `faces`.
class CutFaces : public ShapeUpgrade_ClosedFaceDivide
{
public:
  explicit CutFaces(const ShapeSet& faces) : faces(faces)
  {
    SetNbSplitPoints(1);
    SetWireDivideTool(nullptr);
  }
  bool SplitSurface(const double area) override { return faces.Contains(myFace) && ShapeUpgrade_ClosedFaceDivide::SplitSurface(area); }

private:
  ShapeSet faces;
};

// Closed edges cut in two, only those in `edges`.
class CutEdges : public ShapeUpgrade_ClosedEdgeDivide
{
public:
  explicit CutEdges(const ShapeSet& edges) : edges(edges) {}
  bool Compute(const TopoDS_Edge& e) override
  {
    Clear();
    return edges.Contains(e) && ShapeUpgrade_ClosedEdgeDivide::Compute(e);
  }

private:
  ShapeSet edges;
};

TopoDS_Shape faces_cut(const TopoDS_Shape& s, const ShapeSet& faces)
{
  ShapeUpgrade_ShapeDivide d(s);
  d.SetSplitFaceTool(new CutFaces(faces));
  d.Perform();
  return d.Result();
}

TopoDS_Shape edges_cut(const TopoDS_Shape& s, const ShapeSet& edges)
{
  occ::handle<ShapeUpgrade_WireDivide> w = new ShapeUpgrade_WireDivide;
  w->SetEdgeDivideTool(new CutEdges(edges));
  occ::handle<ShapeUpgrade_FaceDivide> f = new ShapeUpgrade_FaceDivide;
  f->SetWireDivideTool(w);
  f->SetSplitSurfaceTool(nullptr);
  ShapeUpgrade_ShapeDivide d(s);
  d.SetSplitFaceTool(f);
  d.Perform();
  return d.Result();
}

TopoDS_Shape prepared(const TopoDS_Shape& s, bool keep_spun, RoundSplines round, bool offsets)
{
  TopoDS_Shape r = swept_to_elementary(offsets_as_surfaces(s));
  for (TopExp_Explorer ef(r, TopAbs_FACE); ef.More() && keep_spun; ef.Next())
  {
    TopLoc_Location                 loc;
    const occ::handle<Geom_Surface> fs = basis_surface(BRep_Tool::Surface(TopoDS::Face(ef.Current()), loc));
    keep_spun = occ::down_cast<Geom_SurfaceOfRevolution>(fs).IsNull() || spun(fs);
    // A profile reaching the axis (a pole: a degenerated edge) isn't kept spun.
    for (TopExp_Explorer ee(ef.Current(), TopAbs_EDGE); ee.More() && keep_spun && !occ::down_cast<Geom_SurfaceOfRevolution>(fs).IsNull(); ee.Next())
      keep_spun = !BRep_Tool::Degenerated(TopoDS::Edge(ee.Current()));
  }
  // (Extrusions of ellipses and splines stay: XT swept surfaces, exact. The others are written as B-surfaces. For XT
  // (`offsets`) offset surfaces stay too, written as Parasolid's OFFSET_SURF over their basis's B-surface:
  // approximated, the edges along them came out tolerant with curves on them that no longer fit; c2-rings-loft's Shell
  // walls read back 303 mm³ for 441. ACIS and JT, which share this, take them as B-surfaces: rings-loft's SAT failed.
  // ACIS writes extrusions as B-surfaces too, converted here so that one going round is one face: motor-mount-jack's
  // extruded slots read back split at their seams, 24 faces for 16.)
  r = ShapeCustom::ConvertToBSpline(r, round == RoundSplines::Acis, !keep_spun, !offsets, false);
  if (offsets)
    r = offsets_restored(r);
  // Faces closed on a surface that isn't periodic are cut in two, only they (cf-snap-hook's x_t read back 136 faces for
  // 128 when one such face had every closed face cut).
  ShapeSet split;
  for (TopExp_Explorer ef(r, TopAbs_FACE); ef.More(); ef.Next())
  {
    const TopoDS_Face& F = TopoDS::Face(ef.Current());
    TopLoc_Location    loc;
    if (periodic_face(basis_surface(BRep_Tool::Surface(F, loc)), F, round))
      continue;
    for (TopExp_Explorer ee(F, TopAbs_EDGE); ee.More(); ee.Next())
      if (BRep_Tool::IsClosed(TopoDS::Edge(ee.Current()), F))
      {
        split.Add(F);
        break;
      }
  }
  if (!split.IsEmpty())
    r = faces_cut(r, split);
  // A closed edge needs a periodic curve (circle, ellipse): an XT trimmed
  // curve on an open basis may not start where it ends (Onshape G13: the
  // closed intersection loops of two cylinders). Split the others, only them (cf-hose-routing: one tolerant end ring
  // had all of a hose's rings cut).
  ShapeSet cut;
  NCollection_IndexedDataMap<TopoDS_Shape, NCollection_List<TopoDS_Shape>, TopTools_ShapeMapHasher> ef;
  TopExp::MapShapesAndAncestors(r, TopAbs_EDGE, TopAbs_FACE, ef);
  for (TopExp_Explorer ee(r, TopAbs_EDGE); ee.More(); ee.Next())
  {
    const TopoDS_Edge& e = TopoDS::Edge(ee.Current());
    if (cut.Contains(e) || BRep_Tool::Degenerated(e) || !TopExp::FirstVertex(e).IsSame(TopExp::LastVertex(e)))
      continue;
    double                  f, l;
    occ::handle<Geom_Curve> c = BRep_Tool::Curve(e, f, l);
    while (auto t = occ::down_cast<Geom_TrimmedCurve>(c))
      c = t->BasisCurve();
    bool closed = c.IsNull() || (occ::down_cast<Geom_Circle>(c).IsNull() && occ::down_cast<Geom_Ellipse>(c).IsNull() && ring_bspline(c, f, l).IsNull());
    // (Nor one off its faces by more than the precision: a tolerant edge has no curve of its own, and Parasolid
    // dropped the hoses whose inner walls' end rings were such, closed on one vertex: live 2975, 3016; split, 3054.
    // Kept whole when written as live writes its own hose's rings, an intersection of its two faces.)
    if (!closed && ef.Contains(e))
      for (NCollection_List<TopoDS_Shape>::Iterator it(ef.FindFromKey(e)); it.More() && !closed; it.Next())
      {
        const TopoDS_Face&              F = TopoDS::Face(it.Value());
        double                          pf, pl;
        const occ::handle<Geom2d_Curve> pc = BRep_Tool::CurveOnSurface(e, F, pf, pl);
        TopLoc_Location                 loc;
        const occ::handle<Geom_Surface> sf = BRep_Tool::Surface(F, loc);
        if (pc.IsNull() || sf.IsNull())
          continue;
        occ::handle<Geom_Curve> c3 = BRep_Tool::Curve(e, f, l);
        for (int i = 0; i <= 20 && !closed; ++i)
        {
          const gp_Pnt2d uv = pc->Value(pf + (pl - pf) * i / 20.0);
          closed = c3->Value(f + (l - f) * i / 20.0).Distance(sf->Value(uv.X(), uv.Y()).Transformed(loc.Transformation())) > kPrecision;
        }
      }
    if (closed && ef.Contains(e) && ef.FindFromKey(e).Extent() == 2)
    {
      const std::vector<TopoDS_Face> fs = {TopoDS::Face(ef.FindFromKey(e).First()), TopoDS::Face(ef.FindFromKey(e).Last())};
      closed = BodyWriter::deviation(e, fs) <= kPrecision || BodyWriter::chart_of(e, fs[0], fs[1]).p.empty();
    }
    if (closed)
      cut.Add(e);
  }
  if (!cut.IsEmpty())
    r = edges_cut(r, cut);
  return r;
}

} // namespace

// ---------------------------------------------------------------- shared with other B-rep writers

TopoDS_Shape exchange_prepared(const TopoDS_Shape& s, bool keep_spun, RoundSplines round)
{
  return prepared(s, keep_spun, round, false);
}

occ::handle<Geom_BSplineSurface> exchange_periodic_bsurface(const TopoDS_Face& F, RoundSplines round, bool& up, bool& vp)
{
  TopLoc_Location                  loc;
  occ::handle<Geom_BSplineSurface> b = periodic_bsurface(basis_surface(BRep_Tool::Surface(F, loc)), F, up, vp, round);
  if (!b.IsNull() && !loc.IsIdentity())
    b = occ::down_cast<Geom_BSplineSurface>(b->Transformed(loc.Transformation()));
  return b;
}

bool exchange_periodic_analytic(const TopoDS_Face& f)
{
  TopLoc_Location loc;
  return periodic_analytic(basis_surface(BRep_Tool::Surface(f, loc)));
}

std::vector<std::vector<TopoDS_Edge>> exchange_loops(const TopoDS_Face& F, RoundSplines round)
{
  TopLoc_Location                 loc;
  const occ::handle<Geom_Surface> fs = basis_surface(BRep_Tool::Surface(F, loc));
  const bool periodic = periodic_face(fs, F, round);
  std::vector<TopoDS_Edge> mine;
  // A seam is used twice by the face (once each way); an edge on the seam line used once bounds the face (live
  // exchange suite: c2-housing-draft's drafted cone face starting at its seam).
  std::vector<TopoDS_Shape> all;
  for (TopExp_Explorer ee(F, TopAbs_EDGE); ee.More(); ee.Next())
    all.push_back(ee.Current());
  const auto twice = [&all](const TopoDS_Shape& e) { return std::count_if(all.begin(), all.end(), [&e](const TopoDS_Shape& x) { return x.IsSame(e); }) > 1; };
  for (TopExp_Explorer ee(F, TopAbs_EDGE); ee.More(); ee.Next())
  {
    const TopoDS_Edge& e = TopoDS::Edge(ee.Current());
    if (BRep_Tool::Degenerated(e))
      continue;
    if (BRep_Tool::IsClosed(e, F) && twice(e))
    {
      if (periodic)
        continue;
      fail_unsupported("export: a seam on a face that isn't periodic");
    }
    mine.push_back(e);
  }
  // Chain by vertices: an edge runs from its first to its last vertex (as used in the face).
  std::vector<std::vector<TopoDS_Edge>> out;
  std::vector<bool>                     used(mine.size(), false);
  for (size_t a = 0; a < mine.size(); ++a)
  {
    if (used[a])
      continue;
    std::vector<TopoDS_Edge> cycle{mine[a]};
    used[a]                   = true;
    const TopoDS_Vertex start = TopExp::FirstVertex(mine[a], true);
    TopoDS_Vertex       end   = TopExp::LastVertex(mine[a], true);
    size_t              at    = a;
    while (!end.IsSame(start))
    {
      size_t pick = mine.size();
      for (size_t k = 1; k <= mine.size() && pick == mine.size(); ++k)
      {
        const size_t b = (at + k) % mine.size(); // prefer the wire's own order
        if (!used[b] && TopExp::FirstVertex(mine[b], true).IsSame(end))
          pick = b;
      }
      if (pick == mine.size())
        fail_op("export: a face boundary doesn't close");
      used[pick] = true;
      cycle.push_back(mine[pick]);
      end = TopExp::LastVertex(mine[pick], true);
      at  = pick;
    }
    out.push_back(cycle);
  }
  return out;
}

std::string parasolid_binary_body(const TopoDS_Shape& prepared, std::vector<TopoDS_Face>& faces)
{
  Writer    w;
  const int body = w.alloc(); // the root node: index 1
  bool      solid = TopExp_Explorer(prepared, TopAbs_SOLID).More();
  BodyWriter bw(w, body, solid);
  bw.write(prepared);
  faces.clear();
  for (int i = 1; i <= bw.faces.Extent(); ++i)
    faces.push_back(TopoDS::Face(bw.faces(i)));
  // Embedded in other formats: the 12.0 layouts, as before.
  return binary_body(w.nodes, xt_version("12.0"));
}

// A base-schema field's position in a node (the fields before it fixed-size).
size_t base_field(int type, const std::string& name)
{
  const std::vector<FieldSpec>& f = base_schema().at(type).fields;
  for (size_t i = 0; i < f.size(); ++i)
    if (f[i].name == name)
      return i;
  fail_invalid("no field " + name);
  return 0;
}

// Names and colours as Parasolid attributes, as Onshape writes them (live
// samples/dx-asm-xt-<v>.x_t; qa ASM-XT-ROUNDTRIP-NAMES): the definitions
// SDL/TYSA_NAME (8017) and SDL/TYSA_COLOUR_2 (8040) once, chained; per owner
// its ATTRIBUTEs (chained from its attributes_groups, and per definition) on
// a CHAR_VALUES / REAL_VALUES node, listed in its attribute_chains LIST.
struct AttrWriter
{
  Writer&            w;
  int                name_def = 0, colour_def = 0, last_def = 0;

  int definition(const std::string& id, int type_id, const std::vector<int>& actions, const std::vector<bool>& owners, int field)
  {
    const int ident = w.alloc();
    {
      Node& s    = w.add(79, ident);
      s.variable = true;
      s.var_count = (int)id.size();
      for (char c : id)
        s.fields.push_back(fc(c));
    }
    const int d = w.alloc();
    {
      Node& n     = w.add(80, d);
      n.variable  = true;
      n.var_count = 1;
      n.fields    = {fp(0), fp(ident), fd(type_id)};
      for (int a : actions)
        n.fields.push_back(fu(a));
      n.fields.push_back(fp(0)); // field_names
      for (bool o : owners)
        n.fields.push_back(fl(o));
      n.fields.push_back(fu(field));
    }
    if (last_def)
      w.node(last_def).fields[0] = fp(d);
    last_def = d;
    return d;
  }

  // Live's flags: a name on any of the first 13 owner types, a colour on
  // the first three (assembly, instance, body).
  int names()
  {
    if (!name_def)
      name_def = definition("SDL/TYSA_NAME", 8017, {0, 0, 0, 0, 0, 0, 0, 0}, {true, true, true, true, true, true, true, true, true, true, true, true, true, false}, 3);
    return name_def;
  }
  int colours()
  {
    if (!colour_def)
      colour_def = definition("SDL/TYSA_COLOUR_2", 8040, {0, 0, 0, 0, 3, 5, 0, 0}, {true, true, true, false, false, false, false, false, false, false, false, false, false, false}, 2);
    return colour_def;
  }

  // `owner`'s name (ASCII; others as '?') and colour (sRGB 0–1, or none),
  // node ids from `id` on.
  void attach(int owner, const std::string& name, const double* rgb, int& id)
  {
    // An owner's attributes of a type are chained among themselves only: a chain into another part is a pointer out
    // of the part (Onshape's multi-part files have none; Onshape reads ours as "Invalid or corrupt input file").
    std::vector<int>   attrs;
    std::map<int, int> last_of_type; // definition -> its latest attribute
    auto             attr = [&](int def, int value) {
      const int a         = w.alloc();
      const int prev_type = last_of_type.count(def) ? last_of_type[def] : 0;
      {
        Node& n     = w.add(81, a);
        n.variable  = true;
        n.var_count = 1;
        n.fields    = {fd(id++), fp(def), fp(owner), fp(0), fp(attrs.empty() ? 0 : attrs.back()), fp(0), fp(prev_type), fp(value)};
      }
      if (!attrs.empty())
        w.node(attrs.back()).fields[3] = fp(a);
      if (prev_type)
        w.node(prev_type).fields[5] = fp(a);
      last_of_type[def] = a;
      attrs.push_back(a);
    };
    std::string text;
    for (unsigned char c : name)
      text += c >= 32 && c < 127 ? (char)c : '?';
    if (!text.empty())
    {
      const int def = names();
      const int v   = w.alloc();
      {
        Node& n     = w.add(84, v);
        n.variable  = true;
        n.var_count = (int)text.size();
        for (char c : text)
          n.fields.push_back(fc(c));
      }
      attr(def, v);
    }
    if (rgb)
    {
      const int def = colours();
      const int v   = w.alloc();
      {
        Node& n     = w.add(83, v);
        n.variable  = true;
        n.var_count = 3;
        for (int k = 0; k < 3; ++k)
          n.fields.push_back(ff(rgb[k]));
      }
      attr(def, v);
    }
    if (attrs.empty())
      return;
    const int list = w.alloc(), block = w.alloc();
    w.add(70, list).fields = {fd(0), fp(owner), fp(0), fp(0), fd(4), fd((long long)attrs.size()), fd(20), fd(8), fp(block), fp(block), fd(1), fl(true)};
    {
      Node& b     = w.add(74, block);
      b.variable  = true;
      b.var_count = 20;
      b.fields    = {fd((long long)attrs.size()), fp(0)};
      for (size_t k = 0; k < 20; ++k)
        b.fields.push_back(fp(k < attrs.size() ? attrs[k] : 0));
    }
    // attributes_groups, attribute_chains (BODY and ASSEMBLY alike).
    Node& o     = w.node(owner);
    o.fields[1] = fp(attrs[0]);
    o.fields[2] = fp(list);
  }
};

// Shape `i`'s name and colour from the FFI lists (NaN: no colour).
std::pair<std::string, const double*> name_colour(rust::Slice<const rust::String> names, rust::Slice<const double> colours, size_t i)
{
  const std::string name = i < names.size() ? std::string(names[i]) : std::string();
  const double*     rgb  = 3 * i + 2 < colours.size() && !std::isnan(colours[3 * i]) ? &colours[3 * i] : nullptr;
  return {name, rgb};
}

// Face `a` with seam piece `b` in the place of the seam edge it uses on one side only, `b`'s other edges' curves on
// the surface moved by the period to `a`'s side (c2-rings-loft Part 2: a 0.007 mm² cylinder triangle over a seam
// segment its 510 mm² face meets once, which UnifySameDomain leaves). Null when the pair isn't that; `apply` false
// only checks, `apply` true changes the edges' curves (on a copy).
static TopoDS_Face across_seam(const TopoDS_Face& a, const TopoDS_Face& b, bool apply)
{
  if (a.Orientation() != b.Orientation())
    return {};
  const TopoDS_Face fa = TopoDS::Face(a.Oriented(TopAbs_FORWARD)), fb = TopoDS::Face(b.Oriented(TopAbs_FORWARD));
  TopLoc_Location   la, lb;
  const occ::handle<Geom_Surface> S = BRep_Tool::Surface(fa, la), Sb = BRep_Tool::Surface(fb, lb);
  if (la != lb || fb.NbChildren() != 1 || S->DynamicType() != Sb->DynamicType())
    return {};
  // One surface, or equal copies of it (each face its own): `b`'s curves on it serve `a`.
  double bu0, bu1, bv0, bv1;
  BRepTools::UVBounds(fb, bu0, bu1, bv0, bv1);
  for (int i = 0; i <= 2 && S != Sb; ++i)
    for (int j = 0; j <= 2; ++j)
      if (S->Value(bu0 + (bu1 - bu0) * i / 2, bv0 + (bv1 - bv0) * j / 2).Distance(Sb->Value(bu0 + (bu1 - bu0) * i / 2, bv0 + (bv1 - bv0) * j / 2)) > Precision::Confusion())
        return {};
  ShapeIMap ea, eb;
  TopExp::MapShapes(fa, TopAbs_EDGE, ea);
  TopExp::MapShapes(fb, TopAbs_EDGE, eb);
  TopoDS_Edge E;
  int         shared = 0;
  for (int i = 1; i <= eb.Extent(); ++i)
    if (ea.Contains(eb(i)))
      ++shared, E = TopoDS::Edge(eb(i));
  if (shared != 1 || !BRep_Tool::IsClosed(E, fa))
    return {};
  auto uses = [&](const TopoDS_Face& f, TopoDS_Wire& w, TopoDS_Edge& e) {
    int n = 0;
    for (TopoDS_Iterator wi(f); wi.More(); wi.Next())
      for (TopoDS_Iterator ei(wi.Value()); ei.More(); ei.Next())
        if (ei.Value().IsSame(E))
          ++n, w = TopoDS::Wire(wi.Value()), e = TopoDS::Edge(ei.Value());
    return n;
  };
  TopoDS_Wire wa, wb;
  TopoDS_Edge ua, ub;
  if (uses(fa, wa, ua) != 1 || uses(fb, wb, ub) != 1 || ua.Orientation() == ub.Orientation())
    return {};
  double                            f, l;
  const occ::handle<Geom2d_Curve>   ca = BRep_Tool::CurveOnSurface(ua, fa, f, l);
  const occ::handle<Geom2d_Curve>   cb = BRep_Tool::CurveOnSurface(ub, fb, f, l);
  const BRepAdaptor_Surface         as(fa, false);
  if (ca.IsNull() || cb.IsNull())
    return {};
  const gp_Vec2d d(cb->Value((f + l) / 2), ca->Value((f + l) / 2));
  auto           period = [](double x, bool periodic, double p) { return periodic ? p * std::round(x / p) : 0.0; };
  const gp_Vec2d shift(period(d.X(), as.IsUPeriodic(), as.IsUPeriodic() ? as.UPeriod() : 0),
                       period(d.Y(), as.IsVPeriodic(), as.IsVPeriodic() ? as.VPeriod() : 0));
  if (shift.Magnitude() < 1e-9 || (d - shift).Magnitude() > 1e-7)
    return {};
  std::vector<TopoDS_Edge> loop;
  for (TopoDS_Iterator ei(wb); ei.More(); ei.Next())
    loop.push_back(TopoDS::Edge(ei.Value()));
  const size_t k = std::find_if(loop.begin(), loop.end(), [&](const TopoDS_Edge& e) { return e.IsSame(E); }) - loop.begin();
  for (const TopoDS_Edge& e : loop)
    if (!e.IsSame(E) && (BRep_Tool::IsClosed(e, fb) || BRep_Tool::CurveOnSurface(e, fb, f, l).IsNull()))
      return {};
  if (!apply)
    return fa;
  BRep_Builder bb;
  TopoDS_Wire  nw;
  bb.MakeWire(nw);
  for (TopoDS_Iterator ei(wa); ei.More(); ei.Next())
  {
    if (!ei.Value().IsSame(E))
    {
      bb.Add(nw, ei.Value());
      continue;
    }
    for (size_t j = 1; j < loop.size(); ++j)
    {
      const TopoDS_Edge&        e = loop[(k + j) % loop.size()];
      occ::handle<Geom2d_Curve> c = occ::down_cast<Geom2d_Curve>(BRep_Tool::CurveOnSurface(e, fb, f, l)->Translated(shift));
      bb.UpdateEdge(e, c, fa, BRep_Tool::Tolerance(e));
      bb.Add(nw, e);
    }
  }
  TopoDS_Face nf;
  bb.MakeFace(nf, S, la, BRep_Tool::Tolerance(fa));
  for (TopoDS_Iterator wi(fa); wi.More(); wi.Next())
    bb.Add(nf, wi.Value().IsSame(wa) ? TopoDS_Shape(nw.Oriented(wa.Orientation())) : wi.Value());
  return TopoDS::Face(nf.Oriented(a.Orientation()));
}

// Pieces of one periodic face OCCT split only at its seam (shown as one face: face_joins) as the one face Parasolid has
// (c2-housing-draft's draft cone read back as two faces, 37 for live's 36). Only the pieces and their edges merge.
TopoDS_Shape seam_pieces_joined(const TopoDS_Shape& s)
{
  const std::unique_ptr<OcShape> o  = wrap(s);
  const rust::Vec<uint32_t>      fj = face_joins(*o);
  const ShapeIMap&               fm = o->map(TopAbs_FACE);
  std::vector<bool>              piece(fj.size(), false);
  for (size_t i = 0; i < fj.size(); ++i)
    if (fj[i] != i)
      piece[i] = piece[fj[i]] = true;
  if (std::find(piece.begin(), piece.end(), true) == piece.end())
    return s;
  // Pairs across a seam edge used once by the big face (across_seam), on a copy: the edges' curves change.
  std::vector<std::pair<int, int>> across;
  for (size_t i = 0; i < fj.size(); ++i)
  {
    if (fj[i] == i || std::count(fj.begin(), fj.end(), fj[i]) != 2)
      continue;
    const int p = (int)fj[i] + 1, q = (int)i + 1;
    if (!across_seam(TopoDS::Face(fm(p)), TopoDS::Face(fm(q)), false).IsNull())
      across.emplace_back(p, q);
    else if (!across_seam(TopoDS::Face(fm(q)), TopoDS::Face(fm(p)), false).IsNull())
      across.emplace_back(q, p);
  }
  TopoDS_Shape                         base = s;
  std::vector<bool>                    left = piece;
  std::unique_ptr<BRepBuilderAPI_Copy> cp;
  if (!across.empty())
  {
    cp = std::make_unique<BRepBuilderAPI_Copy>(s, false, false);
    occ::handle<ShapeBuild_ReShape> r = new ShapeBuild_ReShape;
    for (const auto& [p, q] : across)
    {
      const TopoDS_Face A = TopoDS::Face(cp->ModifiedShape(fm(p))), B = TopoDS::Face(cp->ModifiedShape(fm(q)));
      const TopoDS_Face nf = across_seam(A, B, true);
      if (nf.IsNull())
        continue;
      r->Replace(A, nf);
      r->Remove(B);
      left[(size_t)p - 1] = left[(size_t)q - 1] = false;
    }
    base = r->Apply(cp->Shape());
    if (base.IsNull() || !BRepCheck_Analyzer(base).IsValid())
      return s;
    if (std::find(left.begin(), left.end(), true) == left.end())
      return base;
  }
  ShapeIMap mine;
  for (int i = 1; i <= fm.Extent(); ++i)
    if (left[(size_t)i - 1])
      TopExp::MapShapes(cp ? cp->ModifiedShape(fm(i)) : fm(i), TopAbs_EDGE, mine);
  ShapeUpgrade_UnifySameDomain u(base, true, true, false);
  for (TopExp_Explorer e(base, TopAbs_EDGE); e.More(); e.Next())
    if (!mine.Contains(e.Current()))
      u.KeepShape(e.Current());
  u.Build();
  const TopoDS_Shape out = u.Shape();
  return out.IsNull() || !BRepCheck_Analyzer(out).IsValid() ? base : out;
}

// A solid mesh body as Onshape writes one (live c2-hex-bookcase-derived's "imported"): a void and a solid REGION, a
// SHELL each side of one FACE with no loop on a MESH, its triangles in w.meshes (the .xmm_txt's PSM mesh rcv_index
// names).
int write_mesh_body(Writer& w, const TopoDS_Shape& s)
{
  Writer::Mesh m;
  for (TopExp_Explorer e(s, TopAbs_FACE); e.More(); e.Next())
  {
    const TopoDS_Face&                     f = TopoDS::Face(e.Current());
    TopLoc_Location                        l;
    const occ::handle<Poly_Triangulation>& t    = BRep_Tool::Triangulation(f, l);
    const int                              base = (int)m.pts.size();
    for (int i = 1; i <= t->NbNodes(); ++i)
      m.pts.push_back(t->Node(i).Transformed(l.Transformation()));
    for (int k = 1; k <= t->NbTriangles(); ++k)
    {
      int a, b, c;
      t->Triangle(k).Get(a, b, c);
      if (f.Orientation() == TopAbs_REVERSED)
        std::swap(b, c);
      m.tris.push_back({base + a - 1, base + b - 1, base + c - 1});
    }
  }
  Bnd_Box box;
  for (const gp_Pnt& q : m.pts)
    box.Add(q);
  w.meshes->push_back(std::move(m));
  w.next_id      = 1;
  const int body = w.alloc(), void_region = w.alloc(), solid_region = w.alloc(), solid_shell = w.alloc(), front_shell = w.alloc();
  const int face = w.alloc(), mesh = w.alloc();
  w.add(19, void_region).fields  = {fd(w.next_id++), fp(0), fp(body), fp(solid_region), fp(0), fp(front_shell), fc('V')};
  w.add(19, solid_region).fields = {fd(w.next_id++), fp(0), fp(body), fp(0), fp(void_region), fp(solid_shell), fc('S')};
  w.add(13, solid_shell).fields  = {fd(w.next_id++), fp(0), fp(body), fp(0), fp(face), fp(0), fp(0), fp(solid_region), fp(0)};
  w.add(13, front_shell).fields  = {fd(w.next_id++), fp(0), fp(0), fp(0), fp(0), fp(0), fp(0), fp(void_region), fp(face)};
  w.add(14, face).fields = {fd(w.next_id++), fp(0), ff_null(), fp(0), fp(0), fp(0), fp(solid_shell), fp(mesh), fc('+'), fp(0), fp(0), fp(0), fp(0), fp(front_shell)};
  double x0, y0, z0, x1, y1, z1;
  box.Get(x0, y0, z0, x1, y1, z1);
  Field b{'b'};
  const double corners[6] = {x0, x1, y0, y1, z0, z1};
  std::copy(corners, corners + 6, b.x);
  // node_id, attributes_features, owner, next, previous, geometric_owner, sense, mesh_box, transform, rcv_key, rcv_index,
  // psm_imesh, pff_imesh (38.1's layout, as live's file describes it).
  w.add(201, mesh).fields = {fd(w.next_id++), fp(0), fp(face), fp(0), fp(0), fp(0), fc('+'), b, fp(0), fp(0), fd((long long)w.meshes->size()), fp(0), fp(0)};
  Node& n  = w.add(12, body);
  n.fields = {fd(w.next_id - 1), fp(0), fp(0), fp(0), fp(0), fp(0), fp(0), ff(1000), ff(1e-8), fp(0), fp(0), fp(0), fu(1), fp(0), fu(1), fu(1),
              fp(solid_shell), fp(0), fp(0), fp(0), fp(void_region), fp(0), fp(0)};
  n.extra["boundary_mesh"] = fp(mesh);
  return body;
}

// A solid of mesh faces only (an imported STL's part): what Parasolid writes as a MESH.
bool solid_mesh_body(const TopoDS_Shape& s)
{
  if (s.IsNull() || !has_mesh_faces(s) || !TopExp_Explorer(s, TopAbs_SOLID).More())
    return false;
  for (TopExp_Explorer e(s, TopAbs_FACE); e.More(); e.Next())
    if (!is_mesh_face(TopoDS::Face(e.Current())))
      return false;
  return true;
}

// One part's BODY, as write_parasolid writes it.
int write_body(Writer& w, const TopoDS_Shape& s)
{
  require_non_null(s, "shape");
  if (has_mesh_faces(s))
  {
    if (w.meshes && solid_mesh_body(s))
      return write_mesh_body(w, s);
    MeshFacets m;
    return write_body(w, facet_mesh(s, m));
  }
  const TopoDS_Shape p = prepared(seam_pieces_joined(s), true, RoundSplines::Parasolid, true);
  bool               solid = false;
  for (TopExp_Explorer ex(p, TopAbs_SOLID); ex.More(); ex.Next())
    solid = true;
  const int body = w.alloc();
  w.next_id      = 1;
  BodyWriter bw(w, body, solid);
  bw.write(p);
  return body;
}

// write_body with the part's name / colour attributes (its node ids after the
// body's).
int write_named_body(Writer& w, AttrWriter& aw, const TopoDS_Shape& s, const std::string& name, const double* rgb)
{
  const int body = write_body(w, s);
  int       id   = w.next_id;
  aw.attach(body, name, rgb, id);
  w.node(body).fields[0] = fd(id - 1);
  w.next_id              = id;
  return body;
}

// The mesh file Parasolid writes beside a part file with mesh bodies (Onshape's zip: "a.x_t" with "a.xmm_txt"; live
// c2-hex-bookcase-derived): a POINTER_LIS_BLOCK of PSM meshes, each its positions and 1-based position indices as
// combs of 16 tooth slots, a tooth holding 2^shift values (64 vectors, 512 integers at least), the last padded.
std::vector<Node> mesh_file_nodes(const std::vector<Writer::Mesh>& meshes)
{
  Writer w;
  const int list = w.alloc();
  std::vector<int> psm;
  auto comb = [&](int type, int tooth, size_t n, int min_shift, size_t per, const std::function<Field(size_t)>& value) {
    int shift = min_shift;
    while ((size_t(16) << shift) < n)
      ++shift;
    const size_t teeth = (n + (size_t(1) << shift) - 1) >> shift;
    const int    c     = w.alloc();
    std::vector<int> ts;
    for (size_t t = 0; t < teeth; ++t)
    {
      ts.push_back(w.alloc());
      Node& T    = w.add(tooth, ts.back());
      T.variable = true;
      T.var_count = (int)((size_t(1) << shift) * per);
      for (size_t k = 0; k < (size_t(1) << shift) * per; ++k)
      {
        const size_t i = (t << shift) * per + k;
        T.fields.push_back(i < n * per ? value(i) : tooth == 192 ? ff(0) : fd(0));
      }
    }
    Node& C     = w.add(type, c);
    C.variable  = true;
    C.var_count = 16;
    C.fields    = {fu(1), fd((long long)n), fd((long long)(teeth << shift))};
    if (type == 191)
      C.fields.push_back(fd(32));
    C.fields.push_back(fd(shift));
    for (int k = 0; k < 16; ++k)
      C.fields.push_back(fp(k < (int)ts.size() ? ts[(size_t)k] : 0));
    return c;
  };
  for (const Writer::Mesh& m : meshes)
  {
    psm.push_back(w.alloc());
    const int pool = comb(193, 192, m.pts.size(), 6, 3, [&](size_t i) { return ff(m.pts[i / 3].Coord((int)(i % 3) + 1)); });
    const int idx  = comb(191, 190, 3 * m.tris.size(), 9, 1, [&](size_t i) { return fd(m.tris[i / 3][i % 3] + 1); });
    // precision, owner, position_pool, normal_pool, position_indices, normal_type, normal_indices, combs (none).
    Node& P    = w.add(189, psm.back());
    P.variable = true;
    P.fields   = {fu(1), fp(0), fp(pool), fp(0), fp(idx), fu(1), fp(0)};
  }
  Node& L     = w.add(74, list);
  L.variable  = true;
  L.var_count = (int)psm.size();
  L.fields    = {fd((long long)psm.size()), fp(0)};
  for (int i : psm)
    L.fields.push_back(fp(i));
  std::rotate(w.nodes.begin(), w.nodes.end() - 1, w.nodes.end());
  return w.nodes;
}

void write_file(const std::vector<Node>& nodes, const XtVersion& ver, bool binary, const std::string& path, const std::string& application, bool bare = false)
{
  const std::string data = header(binary, path, application) + (binary ? binary_body(nodes, ver, bare) : text_body(nodes, ver));
  std::ofstream     out(path, std::ios::binary);
  if (!out)
    fail_invalid("cannot write " + path);
  out.write(data.data(), (std::streamsize)data.size());
  if (!out)
    fail_op("writing " + path + " failed");
}

static void write_parasolid_as(const OcShapeList& shapes, rust::Slice<const rust::String> names, rust::Slice<const double> colours, rust::Str path, bool binary, bool bare,
                               rust::Str version, rust::Str application);

void write_parasolid(const OcShapeList& shapes, rust::Slice<const rust::String> names, rust::Slice<const double> colours, rust::Str path, bool binary, rust::Str version,
                     rust::Str application)
{
  write_parasolid_as(shapes, names, colours, path, binary, false, version, application);
}

void write_parasolid_bare(const OcShapeList& shapes, rust::Str path, rust::Str version, rust::Str application)
{
  write_parasolid_as(shapes, {}, {}, path, true, true, version, application);
}

static void write_parasolid_as(const OcShapeList& shapes, rust::Slice<const rust::String> names, rust::Slice<const double> colours, rust::Str path, bool binary, bool bare,
                               rust::Str version, rust::Str application)
{
  const XtVersion ver = xt_version(std::string(version));
  Writer           w;
  w.schema = schema_code(ver);
  AttrWriter       aw{w};
  std::vector<int> bodies;
  // Solid mesh bodies as meshes in a text file (their MESH and the .xmm's nodes are laid out alike from 28.1 to 38.1:
  // live's files of each), as planar facets in a binary one; a version without meshes refuses them, as live.
  std::vector<Writer::Mesh> meshes;
  if (schema_code(ver) < kFirstMeshCode && std::any_of(shapes.items.begin(), shapes.items.end(), [](const TopoDS_Shape& s) { return solid_mesh_body(s); }))
    fail_invalid("The selected Parasolid version does not support the current geometry contents.");
  if (!binary && !bare)
    w.meshes = &meshes;
  const bool       list = shapes.items.size() != 1;
  const int        root = list ? w.alloc() : 0;
  for (size_t i = 0; i < shapes.items.size(); ++i)
  {
    const auto [name, rgb] = name_colour(names, colours, i);
    bodies.push_back(write_named_body(w, aw, shapes.items[i], name, rgb));
  }
  if (list)
  {
    // Several parts: the file's root (node 1, first) lists them. Onshape's (Parasolid's) files have a PART_XMT_BLOCK
    // (live exchange suite: Onshape reported our POINTER_LIS_BLOCK root "Invalid or corrupt input file" for every
    // file of more than one part); the 12.0 schema the XT reference documents has the pointer list.
    const bool old = std::string(ver.name) == "12.0";
    Node&      n   = w.add(old ? 74 : 176, root);
    n.variable     = true;
    n.var_count    = (int)bodies.size();
    n.fields       = {fd((long long)bodies.size())};
    if (old)
      n.fields.push_back(fp(0));
    else
      for (const FieldSpec& f : part_xmt_block(version_types(schema_code(ver))))
        if (f.name != "n_entries" && f.name != "entries")
          n.fields.push_back(f.type == 'd' ? fd(0) : fp(0));
    for (int b : bodies)
      n.fields.push_back(fp(b));
    std::rotate(w.nodes.begin(), w.nodes.end() - 1, w.nodes.end());
  }
  const std::string file(path);
  write_file(to_version(std::move(w.nodes), ver), ver, binary, file, std::string(application), bare);
  const size_t      slash = file.find_last_of("/\\"), dot = file.rfind('.');
  const std::string mesh_file = (dot == std::string::npos || (slash != std::string::npos && dot < slash) ? file : file.substr(0, dot)) + ".xmm_txt";
  std::remove(mesh_file.c_str());
  if (meshes.empty())
    return;
  const std::string data = header(false, mesh_file, std::string(application), "unknown") + text_body(to_version(mesh_file_nodes(meshes), ver), ver, "MESH FILE");
  std::ofstream     out(mesh_file, std::ios::binary);
  out.write(data.data(), (std::streamsize)data.size());
  if (!out)
    fail_op("writing " + mesh_file + " failed");
}

// An assembly as Onshape exports one (live samples/dx-nist-assembly.x_t and
// dx-asm-xt-<v>.x_t; qa ASM-PARASOLID-FLAT, XT-ASM-VERSIONS): the ASSEMBLY first (node 1), each part's BODY once
// (bodies chained next / previous, ref_instance the first of its instances),
// and per placement an INSTANCE (chained in the assembly and per part) with
// its TRANSFORM (`tf`: 12 per instance, the rotation's rows each followed by
// the translation in metres; flag 1 moved, 2 turned).
void write_parasolid_assembly(const OcShapeList& parts, rust::Slice<const rust::String> names, rust::Slice<const double> colours, rust::Str root_name,
                              rust::Slice<const uint32_t> inst_part, rust::Slice<const double> tf, rust::Str path, rust::Str version, rust::Str application)
{
  const XtVersion ver = xt_version(std::string(version));
  if (tf.size() != inst_part.size() * 12)
    fail_invalid("one transform per instance");
  Writer           w;
  w.schema = schema_code(ver);
  AttrWriter       aw{w};
  const int        root = w.alloc();
  std::vector<int> bodies;
  for (size_t i = 0; i < parts.items.size(); ++i)
  {
    const auto [name, rgb] = name_colour(names, colours, i);
    bodies.push_back(write_named_body(w, aw, parts.items[i], name, rgb));
  }
  const size_t                     ni = inst_part.size();
  std::vector<int>                 inst(ni), trs(ni);
  std::vector<std::vector<size_t>> of_part(bodies.size());
  for (size_t k = 0; k < ni; ++k)
  {
    if (inst_part[k] >= bodies.size())
      fail_invalid("an instance of no part");
    inst[k] = w.alloc();
    trs[k]  = w.alloc();
    of_part[inst_part[k]].push_back(k);
  }
  long long id = 1;
  for (size_t k = 0; k < ni; ++k)
  {
    const std::vector<size_t>& same = of_part[inst_part[k]];
    const size_t               j    = (size_t)(std::find(same.begin(), same.end(), k) - same.begin());
    const double*              m    = &tf[k * 12];
    Node&                      I    = w.add(11, inst[k]);
    I.fields = {fd(id++), fp(0), fu(1), fp(bodies[inst_part[k]]), fp(trs[k]), fp(root), fp(k + 1 < ni ? inst[k + 1] : 0), fp(k > 0 ? inst[k - 1] : 0),
                fp(j + 1 < same.size() ? inst[same[j + 1]] : 0), fp(j > 0 ? inst[same[j - 1]] : 0)};
    bool turned = false;
    for (int r = 0; r < 3; ++r)
      for (int c = 0; c < 3; ++c)
        turned |= std::abs(m[r * 4 + c] - (r == c ? 1.0 : 0.0)) > 1e-15;
    const bool moved = m[3] != 0 || m[7] != 0 || m[11] != 0;
    Node&      T     = w.add(100, trs[k]);
    T.fields         = {fd(id++), fp(inst[k]), fp(0), fp(0)};
    for (int r = 0; r < 3; ++r)
      for (int c = 0; c < 3; ++c)
        T.fields.push_back(ff(m[r * 4 + c]));
    T.fields.push_back(fv(gp_XYZ(m[3], m[7], m[11])));
    T.fields.push_back(ff(1));
    T.fields.push_back(fd((moved ? 1 : 0) | (turned ? 2 : 0)));
    T.fields.push_back(fv_null());
  }
  w.add(10, root).fields = {fd(id), fp(0), fp(0), fp(0), fp(0), fp(0), fp(0), fp(0), ff(1e3), ff(1e-8), fp(0), fp(0), fp(0), fu(1), fp(0), fu(1), fp(ni ? inst[0] : 0)};
  // The assembly's name (live: its own TYSA_NAME).
  int aid = (int)id + 1;
  aw.attach(root, std::string(root_name), nullptr, aid);
  w.node(root).fields[0] = fd(aid - 1);
  const size_t ref = base_field(12, "ref_instance"), next = base_field(12, "next"), prev = base_field(12, "previous");
  for (size_t b = 0; b < bodies.size(); ++b)
  {
    Node& B = w.node(bodies[b]);
    if (!of_part[b].empty())
      B.fields.at(ref) = fp(inst[of_part[b].front()]);
    B.fields.at(next) = fp(b + 1 < bodies.size() ? bodies[b + 1] : 0);
    B.fields.at(prev) = fp(b > 0 ? bodies[b - 1] : 0);
  }
  std::vector<Node> nodes = std::move(w.nodes);
  std::stable_sort(nodes.begin(), nodes.end(), [](const Node& a, const Node& b) { return a.index < b.index; });
  write_file(to_version(std::move(nodes), ver), ver, false, std::string(path), std::string(application));
}

// ---------------------------------------------------------------- reader
//
// Reading Parasolid files (any version): xt_read.cpp.

std::unique_ptr<OcShape> read_parasolid(rust::Str path)
{
  BRep_Builder    b;
  TopoDS_Compound out;
  b.MakeCompound(out);
  for (const XtPart& p : read_xt_parts(std::string(path)))
    b.Add(out, p.shape);
  return wrap(out);
}

namespace {
StepImport import_of(const std::vector<XtPart>& parts)
{
  StepImport out;
  out.shapes = std::make_unique<OcShapeList>();
  for (const XtPart& p : parts)
  {
    out.shapes->items.push_back(p.shape);
    out.names.push_back(rust::String(p.name));
    for (double c : p.colour)
      out.colors.push_back((float)c);
    out.has_color.push_back(p.has_colour);
    out.opacity.push_back((float)p.opacity);
    for (const auto& [face, c] : p.face_colours)
    {
      out.face_part.push_back((uint32_t)(out.names.size() - 1));
      out.face_index.push_back((uint32_t)face);
      for (double v : c)
        out.face_colors.push_back((float)v);
    }
  }
  return out;
}
} // namespace

StepImport read_parasolid_parts(rust::Str path)
{
  return import_of(read_xt_parts(std::string(path)));
}

StepTree read_parasolid_tree(rust::Str path)
{
  XtTree   t = read_xt_tree(std::string(path));
  StepTree out;
  out.root  = rust::String(t.root);
  out.parts = import_of(t.parts);
  for (size_t i = 0; i < t.instances.size(); ++i)
  {
    PvzInstance inst;
    inst.part = (uint32_t)t.instances[i].first;
    inst.name = rust::String(t.names[i]);
    inst.root = rust::String(t.root);
    const gp_Trsf& m = t.instances[i].second;
    for (int r = 1; r <= 3; ++r)
      for (int k = 1; k <= 4; ++k)
        inst.transform.push_back(m.Value(r, k));
    out.instances.push_back(std::move(inst));
  }
  for (const std::string& s : t.subs)
    out.sub_names.push_back(rust::String(s));
  for (const XtChild& c : t.nest)
  {
    StepChild ch;
    ch.owner = c.owner;
    ch.part  = c.part;
    ch.sub   = c.sub;
    ch.name  = rust::String(c.name);
    for (int r = 1; r <= 3; ++r)
      for (int k = 1; k <= 4; ++k)
        ch.transform.push_back(c.local.Value(r, k));
    out.nest.push_back(std::move(ch));
  }
  return out;
}

StepImport read_rhino_parts_ffi(rust::Str path)
{
  return import_of(read_rhino_parts(std::string(path)));
}

StepImport read_native_parts_ffi(rust::Str path)
{
  return import_of(read_native_parts(std::string(path)));
}

StepImport read_native_parts_config_ffi(rust::Str path, int32_t config)
{
  return import_of(read_native_parts(std::string(path), config));
}

rust::Vec<AsmNodeF> read_native_tree_ffi(rust::Str path, rust::Str dir)
{
  rust::Vec<AsmNodeF> out;
  for (const AsmNode& n : read_native_tree(std::string(path), std::string(dir)))
  {
    AsmNodeF f;
    f.parent = n.parent;
    f.name   = rust::String(n.name);
    f.file   = rust::String(n.file);
    f.configuration = rust::String(n.configuration);
    f.config_id     = n.config_id;
    f.number        = n.number;
    for (double v : n.m)
      f.transform.push_back(v);
    f.suppressed  = n.suppressed;
    f.hidden      = n.hidden;
    f.exclude_bom = n.exclude_bom;
    f.assembly    = n.assembly;
    out.push_back(std::move(f));
  }
  return out;
}

rust::Vec<rust::String> extract_zip_ffi(rust::Str zip, rust::Str dir)
{
  rust::Vec<rust::String> out;
  for (const std::string& n : extract_zip(std::string(zip), std::string(dir)))
    out.push_back(rust::String(n));
  return out;
}

StepImport read_sat_parts_ffi(rust::Str path)
{
  return import_of(read_sat_parts(std::string(path)));
}

StepImport read_jt_parts_ffi(rust::Str path)
{
  return import_of(read_jt_parts(std::string(path)));
}

// Surfaces of linear extrusion and of revolution that are planes, cylinders, cones, spheres or tori, as those (a swept
// face that runs a neighbour on unifies with it).
std::unique_ptr<OcShape> elementary_surfaces(const OcShape& s)
{
  require_non_null(s.shape, "shape");
  return wrap(swept_to_elementary(s.shape));
}

std::unique_ptr<OcShape> shape_seam_pieces_joined(const OcShape& s)
{
  require_non_null(s.shape, "shape");
  return wrap(seam_pieces_joined(s.shape));
}

} // namespace noshape
