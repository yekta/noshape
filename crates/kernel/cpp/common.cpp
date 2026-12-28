// Shapes, lists, topology exploration, validation and history building.
#include <Geom2d_Line.hxx>
#include <Geom2d_TrimmedCurve.hxx>
#include <Geom_BSplineSurface.hxx>
#include <numeric>
#include <cstdlib>
#include "internal.hpp"
#include <BRepLib.hxx>
#include <BRepBuilderAPI_MakeVertex.hxx>
#include <BRepExtrema_DistShapeShape.hxx>
#include <ShapeUpgrade_UnifySameDomain.hxx>
#include <BRep_CurveRepresentation.hxx>
#include <BRep_TEdge.hxx>
#include <BRep_GCurve.hxx>

#include <Adaptor3d_TopolTool.hxx>
#include <GeomAPI_PointsToBSplineSurface.hxx>
#include <GeomAdaptor_Curve.hxx>
#include <GeomAdaptor_Surface.hxx>
#include <IntCurveSurface_HInter.hxx>
#include <NCollection_Array2.hxx>
#include <ProjLib_ProjectedCurve.hxx>
#include <Geom_BSplineCurve.hxx>
#include <Geom_TrimmedCurve.hxx>
#include <IntPatch_Intersection.hxx>
#include <IntPolyh_Couple.hxx>
#include <IntPolyh_Edge.hxx>
#include <IntPolyh_MaillageAffinage.hxx>
#include <IntPolyh_Point.hxx>
#include <IntPolyh_SectionLine.hxx>
#include <IntPolyh_StartPoint.hxx>
#include <IntPolyh_Triangle.hxx>
#include <mutex>
#include <chrono>
#include <thread>
#include <map>
#include <fstream>
#include <cstdlib>
#include <csignal>
#include <cstring>
#include <OSD_ThreadPool.hxx>
#ifdef __linux__
#include <dlfcn.h>
#include <link.h>
#endif
#if defined(__APPLE__)
#include <mach/mach.h>
#include <pthread.h>
#endif
#if defined(__linux__) || defined(__APPLE__)
#include <execinfo.h>
#endif
#ifndef _WIN32
#include <unistd.h> // write() in the crash guard's messages (macOS doesn't get it through other headers)
#endif
#ifdef __linux__
  #include <ucontext.h>
// The program's own code (GNU linkers define these).
extern "C" char __executable_start;
extern "C" char etext;
#endif

#include <atomic>
#include <cmath>

#include <BOPAlgo_ArgumentAnalyzer.hxx>
#include <BRepCheck_Analyzer.hxx>
#include <GProp_GProps.hxx>
#include <BRep_Tool.hxx>
#include <Poly_Triangulation.hxx>
#include <Bnd_Box.hxx>
#include <BRepGProp.hxx>
#include <array>
#include <Geom_Surface.hxx>
#include <Geom2d_Curve.hxx>
#include <Geom2d_TrimmedCurve.hxx>
#include <Geom2d_BSplineCurve.hxx>
#include <Geom_SurfaceOfLinearExtrusion.hxx>
#include <Geom_SurfaceOfRevolution.hxx>
#include <Geom_ElementarySurface.hxx>
#include <Geom_SweptSurface.hxx>
#include <Geom_RectangularTrimmedSurface.hxx>
#include <Geom_ToroidalSurface.hxx>
#include <Geom_CylindricalSurface.hxx>
#include <Geom_SphericalSurface.hxx>
#include <Geom_ConicalSurface.hxx>
#include <Geom_OffsetSurface.hxx>
#include <BRepAdaptor_Curve.hxx>
#include <BRepLProp_CLProps.hxx>
#include <BRepAdaptor_Surface.hxx>
#include <BRepMesh_IncrementalMesh.hxx>
#include <Precision.hxx>
#include <BRepBndLib.hxx>
#include <gp_Lin.hxx>
#include <BRepBuilderAPI_Copy.hxx>
#include <BRepTools.hxx>
#include <BRepTools_WireExplorer.hxx>
#include <TopoDS.hxx>
#include <BRep_Builder.hxx>
#include <TopoDS_Shell.hxx>
#include <ShapeFix_Shape.hxx>
#include <ShapeFix_Shell.hxx>
#include <ShapeFix_ShapeTolerance.hxx>
#include <TopExp_Explorer.hxx>
#include <TopoDS_Compound.hxx>
#include <TopoDS_Iterator.hxx>
#include <OSD_Parallel.hxx>
#include <BRepAlgoAPI_Cut.hxx>
#include <BRepPrimAPI_MakeBox.hxx>
#include <Standard_ProgramError.hxx>
#include <OSD_ThreadPool.hxx>
#include <Geom_Line.hxx>
#include <Geom_Plane.hxx>
#include <NCollection_IncAllocator.hxx>

#include <algorithm>
#include <sstream>

extern "C" int noshape_should_break();

namespace noshape {

// ---------------------------------------------------------------- errors

void fail_invalid(const std::string& msg) { throw std::runtime_error("invalid: " + msg); }
void fail_op(const std::string& msg) { throw std::runtime_error("failed: " + msg); }

thread_local Deadline* t_deadline = nullptr;
thread_local std::atomic<bool>* t_spent = nullptr;
static_assert(sizeof(std::atomic<bool>) == 1, "a Rust AtomicBool is one byte");

size_t set_budget_scope(size_t flag)
{
  const size_t previous = reinterpret_cast<size_t>(t_spent);
  t_spent               = reinterpret_cast<std::atomic<bool>*>(flag);
  return previous;
}
thread_local WorkBudget* t_work = nullptr;

double steady_seconds()
{
  return std::chrono::duration<double>(std::chrono::steady_clock::now().time_since_epoch()).count();
}

double deadline_now(const Deadline& d)
{
#ifdef __linux__
  timespec ts{};
  if (d.clock != CLOCK_MONOTONIC && clock_gettime(d.clock, &ts) == 0)
    return (double)ts.tv_sec + (double)ts.tv_nsec * 1e-9;
#elif defined(__APPLE__)
  // (The budgeted thread's, read from any thread: pool workers check its deadline too.)
  if (d.thread != 0)
  {
    thread_basic_info_data_t info{};
    mach_msg_type_number_t   n = THREAD_BASIC_INFO_COUNT;
    if (thread_info((thread_act_t)d.thread, THREAD_BASIC_INFO, (thread_info_t)&info, &n) == KERN_SUCCESS)
      return (double)(info.user_time.seconds + info.system_time.seconds) + (double)(info.user_time.microseconds + info.system_time.microseconds) * 1e-6;
  }
#elif defined(NOSHAPE_THREAD_CLOCK)
  double cpu = 0;
  if (d.thread != 0 && win_thread_cpu_seconds(d.thread, cpu))
    return cpu;
#endif
  return steady_seconds();
}

#if defined(__APPLE__)
void use_thread_clock(Deadline& d) { d.thread = (uintptr_t)pthread_mach_thread_np(pthread_self()); }
void release_thread_clock(Deadline& d) { d.thread = 0; }
#elif defined(NOSHAPE_THREAD_CLOCK)
void use_thread_clock(Deadline& d) { d.thread = win_this_thread(); }
void release_thread_clock(Deadline& d)
{
  win_close_thread(d.thread);
  d.thread = 0;
}
#endif

namespace {
std::atomic<double> g_working_scale{1.0};
}

double working_scale() { return g_working_scale.load(std::memory_order_relaxed); }

namespace {
thread_local bool t_blend_retries = true;
thread_local uint8_t t_chamfer_starts = 0;
thread_local bool t_blend_split_raw = false;
// (Whether a blend since set_blend_split_raw returned its split round as built.)
thread_local bool t_blend_raw_returned = false;
}

bool blend_retries() { return t_blend_retries; }

void set_blend_retries(bool on) { t_blend_retries = on; }

uint8_t chamfer_starts() { return t_chamfer_starts; }

void set_chamfer_starts(uint8_t mode) { t_chamfer_starts = mode; }

bool blend_split_raw() { return t_blend_split_raw; }

void set_blend_split_raw(bool on)
{
  t_blend_split_raw = on;
  if (on)
    t_blend_raw_returned = false;
}
bool blend_raw_returned() { return t_blend_raw_returned; }
void note_blend_raw_returned() { t_blend_raw_returned = true; }

void set_working_scale(double k)
{
  if (!(k > 0) || !std::isfinite(k))
    fail_invalid("working scale must be positive");
  g_working_scale.store(k, std::memory_order_relaxed);
}
void fail_unsupported(const std::string& msg) { throw std::runtime_error("unsupported: " + msg); }
void fail_io(const std::string& msg) { throw std::runtime_error("io: " + msg); }

// Exclusive to write triangulations onto the model's shapes (BRepMesh, exports, the mesh cache), shared to read them
// while nothing re-meshes (the HLR's polygonal pass).
std::shared_mutex& mesh_mutex()
{
  static std::shared_mutex m;
  return m;
}

// ---------------------------------------------------------------- OcShape

static void walk_fev(const TopoDS_Shape& x, ShapeIMap& f, ShapeIMap& e, ShapeIMap& v)
{
  switch (x.ShapeType())
  {
    case TopAbs_FACE: {
      const int n = f.Extent();
      if (f.Add(x) <= n)
        return; // met before, with its sub-shapes
      break;
    }
    case TopAbs_EDGE: {
      const int n = e.Extent();
      if (e.Add(x) <= n)
        return;
      break;
    }
    case TopAbs_VERTEX:
      v.Add(x);
      return;
    default:
      break;
  }
  for (TopoDS_Iterator it(x); it.More(); it.Next())
    walk_fev(it.Value(), f, e, v);
}

void unique_ancestors(const TopoDS_Shape& s, TopAbs_ShapeEnum kind, TopAbs_ShapeEnum ancestor_kind, ShapeAncMap& m)
{
  // As TopExp::MapShapesAndUniqueAncestors (the same keys, order and lists),
  // the lists' nodes from one bump allocator: half its time was malloc.
  const occ::handle<NCollection_IncAllocator> alloc = new NCollection_IncAllocator();
  const ShapeList                             empty(alloc);
  // (Seconds on a knurl's 50 k faces: stopped on a cancel.)
  int n = 0;
  for (TopExp_Explorer a(s, ancestor_kind); a.More(); a.Next())
  {
    if ((++n & 0x3FF) == 0)
      fail_if_cancelled();
    const TopoDS_Shape& anc = a.Current();
    for (TopExp_Explorer x(anc, kind); x.More(); x.Next())
    {
      ShapeList& l    = m(m.Add(x.Current(), empty));
      bool       seen = false;
      for (ShapeList::Iterator it(l); it.More() && !seen; it.Next())
        seen = anc.IsSame(it.Value());
      if (!seen)
        l.Append(anc);
    }
  }
  for (TopExp_Explorer x(s, kind, ancestor_kind); x.More(); x.Next())
    m.Add(x.Current(), empty);
}

void map_fev(const TopoDS_Shape& s, ShapeIMap& f, ShapeIMap& e, ShapeIMap& v)
{
  if (!s.IsNull())
    walk_fev(s, f, e, v);
}

const ShapeIMap& OcShape::map(TopAbs_ShapeEnum kind) const
{
  const int k = static_cast<int>(kind);
  if (kind == TopAbs_FACE || kind == TopAbs_EDGE || kind == TopAbs_VERTEX)
  {
    const LockedSection locked_section_149;
    std::call_once(myFevFlag, [&]() { map_fev(shape, myMaps[TopAbs_FACE], myMaps[TopAbs_EDGE], myMaps[TopAbs_VERTEX]); });
    return myMaps[k];
  }
  const LockedSection locked_section_152;
  std::call_once(myFlags[k], [&]() {
    if (!shape.IsNull())
      TopExp::MapShapes(shape, kind, myMaps[k]);
  });
  return myMaps[k];
}

void face_box(const TopoDS_Shape& f, Bnd_Box& b)
{
  TopLoc_Location loc;
  if (!occ::down_cast<Geom_Plane>(BRep_Tool::Surface(TopoDS::Face(f), loc)).IsNull())
  {
    bool lines = true;
    for (TopExp_Explorer e(f, TopAbs_EDGE); e.More() && lines; e.Next())
    {
      const TopoDS_Edge&            ed = TopoDS::Edge(e.Current());
      double                        a, c;
      TopLoc_Location               l;
      const occ::handle<Geom_Curve> cu = BRep_Tool::Curve(ed, l, a, c);
      lines = !cu.IsNull() && cu->IsKind(STANDARD_TYPE(Geom_Line)) && !BRep_Tool::Degenerated(ed);
    }
    if (lines)
    {
      Bnd_Box vb;
      for (TopExp_Explorer v(f, TopAbs_VERTEX); v.More(); v.Next())
      {
        const TopoDS_Vertex& vx = TopoDS::Vertex(v.Current());
        Bnd_Box              one;
        one.Add(BRep_Tool::Pnt(vx));
        one.Enlarge(BRep_Tool::Tolerance(vx));
        vb.Add(one);
      }
      if (!vb.IsVoid())
      {
        b.Add(vb);
        return;
      }
    }
  }
  BRepBndLib::Add(f, b, false);
}

const std::vector<Bnd_Box>& OcShape::face_boxes() const
{
  const LockedSection locked_section_196;
  std::call_once(myBoxesFlag, [&]() {
    const ShapeIMap& f = map(TopAbs_FACE);
    myBoxes.resize((size_t)f.Extent());
    for (int i = 1; i <= f.Extent(); ++i)
      face_box(f(i), myBoxes[(size_t)i - 1]);
    myBoxesReady.store(true);
  });
  return myBoxes;
}

void OcShape::adopt_fev(std::array<ShapeIMap, 3>&& m)
{
  const LockedSection locked_section_208;
  std::call_once(myFevFlag, [&]() {
    myMaps[TopAbs_FACE]   = std::move(m[0]);
    myMaps[TopAbs_EDGE]   = std::move(m[1]);
    myMaps[TopAbs_VERTEX] = std::move(m[2]);
  });
}

void OcShape::adopt_face_boxes(std::vector<Bnd_Box>&& b)
{
  const LockedSection locked_section_217;
  std::call_once(myBoxesFlag, [&]() {
    myBoxes = std::move(b);
    myBoxesReady.store(true);
  });
}

// The faces' boxes of `out` from `from`'s where they are the same faces
// (made once when `from` has them), the others made here.
void inherit_face_boxes(const OcShape& from, OcShape& out)
{
  if (!from.has_face_boxes())
    return;
  const ShapeIMap&            was = from.map(TopAbs_FACE);
  const std::vector<Bnd_Box>& wb  = from.face_boxes();
  const ShapeIMap&            now = out.map(TopAbs_FACE);
  std::vector<Bnd_Box>        b((size_t)now.Extent());
  for (int i = 1; i <= now.Extent(); ++i)
  {
    const int k = was.FindIndex(now(i));
    if (k > 0)
      b[(size_t)i - 1] = wb[(size_t)k - 1];
    else
      face_box(now(i), b[(size_t)i - 1]);
  }
  out.adopt_face_boxes(std::move(b));
}

std::unique_ptr<OcShape> wrap(const TopoDS_Shape& s) { return std::make_unique<OcShape>(s); }

// ---------------------------------------------------------------- conversions

gp_Dir to_dir(const P3& p, const char* what)
{
  const double n = std::sqrt(p.x * p.x + p.y * p.y + p.z * p.z);
  if (!(n > 1e-12))
    fail_invalid(std::string(what) + " must be a non-zero vector");
  return gp_Dir(p.x / n, p.y / n, p.z / n);
}

gp_Ax3 to_ax3(const PlaneF& p)
{
  gp_Dir n = to_dir(p.normal, "plane normal");
  gp_Dir x = to_dir(p.xdir, "plane x direction");
  if (n.IsParallel(x, 1e-9))
    fail_invalid("plane x direction is parallel to its normal");
  // Orthogonalize x against n.
  gp_Vec xv(x.XYZ() - n.XYZ() * x.XYZ().Dot(n.XYZ()));
  return gp_Ax3(to_pnt(p.origin), n, gp_Dir(xv));
}

gp_Ax2 to_ax2(const PlaneF& p)
{
  gp_Ax3 a = to_ax3(p);
  return gp_Ax2(a.Location(), a.Direction(), a.XDirection());
}

gp_Pln to_pln(const PlaneF& p) { return gp_Pln(to_ax3(p)); }

PlaneF from_ax3(const gp_Ax3& a)
{
  return PlaneF{from_pnt(a.Location()), from_dir(a.XDirection()), from_dir(a.Direction())};
}

TopAbs_ShapeEnum to_kind(uint8_t k)
{
  if (k > TopAbs_SHAPE)
    fail_invalid("invalid shape type code");
  return static_cast<TopAbs_ShapeEnum>(k);
}

void require_non_null(const TopoDS_Shape& s, const char* what)
{
  if (s.IsNull())
    fail_invalid(std::string(what) + " is a null shape");
}

const TopoDS_Face& as_face(const TopoDS_Shape& s, const char* what)
{
  require_non_null(s, what);
  if (s.ShapeType() != TopAbs_FACE)
    fail_invalid(std::string(what) + " must be a face");
  return TopoDS::Face(s);
}

const TopoDS_Edge& as_edge(const TopoDS_Shape& s, const char* what)
{
  require_non_null(s, what);
  if (s.ShapeType() != TopAbs_EDGE)
    fail_invalid(std::string(what) + " must be an edge");
  return TopoDS::Edge(s);
}

const TopoDS_Vertex& as_vertex(const TopoDS_Shape& s, const char* what)
{
  require_non_null(s, what);
  if (s.ShapeType() != TopAbs_VERTEX)
    fail_invalid(std::string(what) + " must be a vertex");
  return TopoDS::Vertex(s);
}

TopoDS_Wire as_wire(const TopoDS_Shape& s, const char* what)
{
  require_non_null(s, what);
  if (s.ShapeType() == TopAbs_WIRE)
    return TopoDS::Wire(s);
  BRep_Builder b;
  TopoDS_Wire  w;
  b.MakeWire(w);
  if (s.ShapeType() == TopAbs_EDGE)
  {
    b.Add(w, s);
    return w;
  }
  if (s.ShapeType() == TopAbs_COMPOUND)
  {
    // A compound holding exactly one wire, or a set of edges already in order.
    int nw = 0;
    TopoDS_Wire one;
    for (TopExp_Explorer e(s, TopAbs_WIRE); e.More(); e.Next())
    {
      ++nw;
      one = TopoDS::Wire(e.Current());
    }
    if (nw == 1)
      return one;
  }
  fail_invalid(std::string(what) + " must be a wire or an edge");
}

std::vector<TopoDS_Shape> to_vec(const OcShapeList& l) { return l.items; }

ShapeList to_list(const std::vector<TopoDS_Shape>& v)
{
  ShapeList l;
  for (const auto& s : v)
    l.Append(s);
  return l;
}

TopoDS_Shape compound_of(const std::vector<TopoDS_Shape>& v)
{
  BRep_Builder    b;
  TopoDS_Compound c;
  b.MakeCompound(c);
  for (const auto& s : v)
    if (!s.IsNull())
      b.Add(c, s);
  return c;
}

TopoDS_Shape simplify_compound(const TopoDS_Shape& s)
{
  if (s.IsNull() || s.ShapeType() != TopAbs_COMPOUND)
    return s;
  TopoDS_Iterator it(s);
  if (!it.More())
    return s;
  TopoDS_Shape first = it.Value();
  it.Next();
  if (it.More())
    return s;
  return first;
}

// ---------------------------------------------------------------- history

static const TopAbs_ShapeEnum kHistKinds[] = {TopAbs_SOLID, TopAbs_FACE, TopAbs_EDGE,
                                              TopAbs_VERTEX};

HistoryBuilder::HistoryBuilder(const std::vector<TopoDS_Shape>& args, const TopoDS_Shape& output, const std::vector<const OcShape*>* sources, std::array<ShapeIMap, 3>* out_maps)
    : myArgs(args),
      myOut(std::make_unique<OcShape>(output))
{
  if (out_maps != nullptr)
  {
    myOut->adopt_fev(std::move(*out_maps));
  }
  for (size_t i = 0; i < myArgs.size(); ++i)
  {
    const OcShape* src = sources != nullptr && i < sources->size() ? (*sources)[i] : nullptr;
    // The same shape, orientation too (MapShapes keeps the first occurrence's).
    if (src != nullptr && src->shape.IsEqual(myArgs[i]))
      myArgMaps.push_back(src);
    else
    {
      myOwnArgMaps.push_back(std::make_unique<OcShape>(myArgs[i]));
      myArgMaps.push_back(myOwnArgMaps.back().get());
    }
  }
}

void HistoryBuilder::push(uint32_t arg, uint8_t in_kind, uint32_t in_index, uint8_t rel,
                          const TopoDS_Shape& out)
{
  HistRec r;
  r.arg      = arg;
  r.in_kind  = in_kind;
  r.in_index = in_index;
  r.relation = rel;
  if (rel == REL_DELETED || out.IsNull())
  {
    r.out_kind  = 8;
    r.out_index = UINT32_MAX;
    myRecs.push_back(r);
    return;
  }
  const TopAbs_ShapeEnum ok = out.ShapeType();
  if (ok == TopAbs_COMPOUND || ok == TopAbs_SHELL || ok == TopAbs_WIRE)
  {
    // Expand containers into their faces / edges.
    TopAbs_ShapeEnum sub = ok == TopAbs_WIRE ? TopAbs_EDGE : TopAbs_FACE;
    for (TopExp_Explorer e(out, sub); e.More(); e.Next())
      push(arg, in_kind, in_index, rel, e.Current());
    if (ok == TopAbs_COMPOUND)
      for (TopExp_Explorer e(out, TopAbs_EDGE, TopAbs_FACE); e.More(); e.Next())
        push(arg, in_kind, in_index, rel, e.Current());
    return;
  }
  const int idx = myOut->map(ok).FindIndex(out);
  if (idx <= 0)
    return; // not part of the final result
  r.out_kind  = static_cast<uint8_t>(ok);
  r.out_index = static_cast<uint32_t>(idx - 1);
  myRecs.push_back(r);
}

void HistoryBuilder::add_history(const BRepTools_History* h)
{
  for (uint32_t ai = 0; ai < myArgs.size(); ++ai)
  {
    if (myArgs[ai].IsNull())
      continue;
    for (TopAbs_ShapeEnum k : kHistKinds)
    {
      const ShapeIMap& in = myArgMaps[ai]->map(k);
      for (int i = 1; i <= in.Extent(); ++i)
      {
        const TopoDS_Shape& s     = in(i);
        bool                found = false;
        if (h != nullptr)
        {
          if (h->IsRemoved(s))
          {
            push(ai, (uint8_t)k, (uint32_t)(i - 1), REL_DELETED, TopoDS_Shape());
            found = true;
          }
          // Each input's images by their index in the output: the history's lists may come in another
          // order run to run (unify's maps; the same records), and records in a stable order make the result
          // reproducible (bool's replays compare them).
          const auto by_output = [this](size_t from) {
            std::stable_sort(myRecs.begin() + static_cast<std::ptrdiff_t>(from), myRecs.end(), [](const HistRec& x, const HistRec& y) {
              return std::make_pair(x.out_kind, x.out_index) < std::make_pair(y.out_kind, y.out_index);
            });
          };
          const size_t mod_from = myRecs.size();
          const ShapeList& images  = h->Modified(s);
          for (NCollection_List<TopoDS_Shape>::Iterator it(images); it.More(); it.Next())
          {
            push(ai, (uint8_t)k, (uint32_t)(i - 1), REL_MODIFIED, it.Value());
            found = true;
          }
          by_output(mod_from);
          // An edge's kept marks on its images (an op rebuilding it): a split on purpose on every piece, kept ends only
          // on an edge rebuilt whole (a vertex an op splits it at isn't one to keep).
          if (k == TopAbs_EDGE && !images.IsEmpty())
          {
            const bool edge = kept_edge(s), ends = images.Extent() == 1 && kept_ends(s);
            for (NCollection_List<TopoDS_Shape>::Iterator it(images); it.More() && (edge || ends); it.Next())
              if (!it.Value().IsNull() && it.Value().ShapeType() == TopAbs_EDGE)
              {
                if (edge)
                  mark_kept_edge(it.Value());
                if (ends)
                  mark_kept_ends(it.Value());
              }
          }
          const size_t gen_from = myRecs.size();
          for (NCollection_List<TopoDS_Shape>::Iterator it(h->Generated(s)); it.More(); it.Next())
            push(ai, (uint8_t)k, (uint32_t)(i - 1), REL_GENERATED, it.Value());
          by_output(gen_from);
        }
        if (!found)
        {
          const int oi = myOut->map(k).FindIndex(s);
          if (oi > 0)
          {
            HistRec r{ai, (uint8_t)k, (uint32_t)(i - 1), REL_KEPT, (uint8_t)k, (uint32_t)(oi - 1)};
            myRecs.push_back(r);
          }
        }
      }
    }
  }
}

void HistoryBuilder::add_kept() { add_history(nullptr); }

ShapeList images_of(const occ::handle<BRepTools_History>& h, const TopoDS_Shape& s)
{
  ShapeList r;
  if (s.IsNull())
    return r;
  if (h.IsNull())
  {
    r.Append(s);
    return r;
  }
  if (h->IsRemoved(s))
    return r;
  const ShapeList& m = h->Modified(s);
  if (m.IsEmpty())
    r.Append(s);
  else
    r = m;
  return r;
}

void HistoryBuilder::add_mapped(uint32_t arg, uint8_t relation,
                                const std::function<ShapeList(const TopoDS_Shape&)>& fn)
{
  if (arg >= myArgs.size())
    return;
  for (TopAbs_ShapeEnum k : {TopAbs_FACE, TopAbs_EDGE, TopAbs_VERTEX})
  {
    const ShapeIMap& in = myArgMaps[arg]->map(k);
    for (int i = 1; i <= in.Extent(); ++i)
    {
      ShapeList r;
      try
      {
        r = fn(in(i));
      }
      catch (const Standard_Failure&)
      {
        continue;
      }
      for (ShapeList::Iterator it(r); it.More(); it.Next())
        if (!it.Value().IsNull())
          push(arg, (uint8_t)k, (uint32_t)(i - 1), relation, it.Value());
    }
  }
}

void HistoryBuilder::add_cap(uint32_t arg, uint8_t relation, const TopoDS_Shape& cap)
{
  if (arg >= myArgs.size() || cap.IsNull())
    return;
  uint8_t  in_kind  = TopAbs_FACE;
  uint32_t in_index = 0;
  if (myArgMaps[arg]->map(TopAbs_FACE).Extent() == 0)
  {
    in_kind = TopAbs_WIRE;
    if (myArgMaps[arg]->map(TopAbs_WIRE).Extent() == 0)
      in_kind = TopAbs_EDGE;
  }
  for (TopExp_Explorer e(cap, TopAbs_FACE); e.More(); e.Next())
    push(arg, in_kind, in_index, relation, e.Current());
}

OpOut HistoryBuilder::finish()
{
  // The result's OcShape with the maps the records needed (its first
  // queries would make them again).
  OpOut o;
  o.shape   = std::move(myOut);
  o.history = std::move(myRecs);
  return o;
}

OpOut make_result(const std::vector<TopoDS_Shape>& args, const TopoDS_Shape& out,
                  const BRepTools_History* h, const std::vector<const OcShape*>* sources,
                  std::array<ShapeIMap, 3>* out_maps)
{
  HistoryBuilder hb(args, out, sources, out_maps);
  hb.add_history(h);
  return hb.finish();
}

// ---------------------------------------------------------------- shape basics

std::unique_ptr<OcShape> shape_null() { return std::make_unique<OcShape>(); }

std::unique_ptr<OcShape> shape_clone(const OcShape& s) { return wrap(s.shape); }

uint8_t shape_type(const OcShape& s)
{
  if (s.shape.IsNull())
    return TopAbs_SHAPE;
  return static_cast<uint8_t>(s.shape.ShapeType());
}

bool shape_is_null(const OcShape& s) { return s.shape.IsNull(); }

uint8_t shape_orientation(const OcShape& s)
{
  if (s.shape.IsNull())
    return 0;
  return static_cast<uint8_t>(s.shape.Orientation());
}

uint8_t edge_orientation_in(const OcShape& face, const OcShape& edge)
{
  // (Edges are handed out FORWARD: the way a face runs along one is its use in the face's wires, the face's own
  // orientation composed.)
  for (TopExp_Explorer x(face.shape, TopAbs_EDGE); x.More(); x.Next())
    if (x.Current().IsSame(edge.shape))
      return static_cast<uint8_t>(x.Current().Orientation());
  fail_invalid("the edge isn't one of the face's");
}

std::unique_ptr<OcShape> shape_oriented(const OcShape& s, uint8_t orientation)
{
  if (orientation > TopAbs_EXTERNAL)
    fail_invalid("invalid orientation code");
  require_non_null(s.shape, "shape");
  return wrap(s.shape.Oriented(static_cast<TopAbs_Orientation>(orientation)));
}

uint64_t shape_hash(const OcShape& s)
{
  if (s.shape.IsNull())
    return 0;
  return static_cast<uint64_t>(std::hash<TopoDS_Shape>{}(s.shape));
}

uint64_t shape_partner_hash(const OcShape& s)
{
  return s.shape.IsNull() ? 0 : static_cast<uint64_t>(reinterpret_cast<uintptr_t>(s.shape.TShape().get()));
}

rust::Vec<double> shape_location(const OcShape& s)
{
  const gp_Trsf     t = s.shape.Location().Transformation();
  rust::Vec<double> m;
  m.reserve(12);
  for (int r = 1; r <= 3; ++r)
    for (int c = 1; c <= 4; ++c)
      m.push_back(t.Value(r, c));
  return m;
}

std::unique_ptr<OcShape> shape_unlocated(const OcShape& s)
{
  return wrap(s.shape.Located(TopLoc_Location()));
}

std::unique_ptr<OcShape> shape_place(const OcShape& s)
{
  TopoDS_Compound c;
  BRep_Builder().MakeCompound(c);
  return wrap(c.Located(s.shape.Location(), false).Oriented(s.shape.Orientation()));
}

std::unique_ptr<OcShape> shape_at_place(const OcShape& s, const OcShape& place)
{
  return wrap(s.shape.Located(place.shape.Location(), false).Oriented(place.shape.Orientation()));
}

std::unique_ptr<OcShape> shape_unplaced(const OcShape& s)
{
  return wrap(s.shape.Located(TopLoc_Location()).Oriented(TopAbs_FORWARD));
}

bool shape_is_same(const OcShape& a, const OcShape& b) { return a.shape.IsSame(b.shape); }
bool shape_is_equal(const OcShape& a, const OcShape& b) { return a.shape.IsEqual(b.shape); }
bool shape_is_partner(const OcShape& a, const OcShape& b) { return a.shape.IsPartner(b.shape); }

uint32_t sub_count(const OcShape& s, uint8_t kind)
{
  return static_cast<uint32_t>(s.map(to_kind(kind)).Extent());
}

// A sub-shape as handed out: an edge FORWARD, so its start and end, its
// parameters, tangents and curve all run the curve's way (Parasolid's
// edge direction, live "fs (10-26 b)"); stored as the first face using it
// happened to orient it, a reversed edge gave start = curve(last). Other
// kinds as stored.
static TopoDS_Shape handed_out(const TopoDS_Shape& x)
{
  return x.ShapeType() == TopAbs_EDGE ? x.Oriented(TopAbs_FORWARD) : x;
}

std::unique_ptr<OcShape> sub_shape(const OcShape& s, uint8_t kind, uint32_t index)
{
  const ShapeIMap& m = s.map(to_kind(kind));
  if (index >= static_cast<uint32_t>(m.Extent()))
    fail_invalid("sub-shape index out of range");
  return wrap(handed_out(m(static_cast<int>(index) + 1)));
}

std::unique_ptr<OcShapeList> sub_shapes(const OcShape& s, uint8_t kind)
{
  const ShapeIMap& m = s.map(to_kind(kind));
  auto             l = std::make_unique<OcShapeList>();
  l->items.reserve(m.Extent());
  for (int i = 1; i <= m.Extent(); ++i)
    l->items.push_back(handed_out(m(i)));
  return l;
}

int64_t index_of(const OcShape& s, const OcShape& sub, uint8_t kind)
{
  if (sub.shape.IsNull())
    return -1;
  const int i = s.map(to_kind(kind)).FindIndex(sub.shape);
  return i > 0 ? i - 1 : -1;
}


Csr ancestor_map(const OcShape& s, uint8_t kind, uint8_t ancestor_kind)
{
  const std::pair<std::vector<uint32_t>, std::vector<uint32_t>>& m = ancestors_cached(s, to_kind(kind), to_kind(ancestor_kind));
  Csr out;
  out.offsets.reserve(m.first.size());
  for (uint32_t v : m.first)
    out.offsets.push_back(v);
  out.values.reserve(m.second.size());
  for (uint32_t v : m.second)
    out.values.push_back(v);
  return out;
}

// For every ancestor, the sub-shapes of `kind` in it (as
// TopExp::MapShapesAndAncestors finds them), as (sub-shape, ancestor) index
// pairs sorted: the rows of the map, each ancestor once, in order.
static std::pair<std::vector<uint32_t>, std::vector<uint32_t>> ancestor_map_uncached(const OcShape& s, TopAbs_ShapeEnum k, TopAbs_ShapeEnum ak)
{
  const KernelTimer timer(k == TopAbs_EDGE && ak == TopAbs_FACE     ? "ancestors.edge_face"
                          : k == TopAbs_VERTEX && ak == TopAbs_FACE ? "ancestors.vertex_face"
                          : k == TopAbs_VERTEX && ak == TopAbs_EDGE ? "ancestors.vertex_edge"
                                                                    : "ancestors.other");
  const ShapeIMap&                           km = s.map(k);
  const ShapeIMap&                           am = s.map(ak);
  std::vector<std::pair<uint32_t, uint32_t>> pairs;
  for (int a = 1; a <= am.Extent(); ++a)
    for (TopExp_Explorer x(am(a), k); x.More(); x.Next())
    {
      const int i = km.FindIndex(x.Current());
      if (i > 0)
        pairs.emplace_back((uint32_t)i - 1, (uint32_t)a - 1);
    }
  std::sort(pairs.begin(), pairs.end());
  pairs.erase(std::unique(pairs.begin(), pairs.end()), pairs.end());
  std::pair<std::vector<uint32_t>, std::vector<uint32_t>> out;
  out.first.assign((size_t)km.Extent() + 1, 0);
  out.second.reserve(pairs.size());
  for (const auto& [i, a] : pairs)
  {
    ++out.first[(size_t)i + 1];
    out.second.push_back(a);
  }
  for (size_t i = 1; i < out.first.size(); ++i)
    out.first[i] += out.first[i - 1];
  return out;
}

using Csr32 = std::pair<std::vector<uint32_t>, std::vector<uint32_t>>;

static Csr32 csr_of(std::vector<std::pair<uint32_t, uint32_t>>& pairs, int rows)
{
  std::sort(pairs.begin(), pairs.end());
  pairs.erase(std::unique(pairs.begin(), pairs.end()), pairs.end());
  Csr32 out;
  out.first.assign((size_t)rows + 1, 0);
  out.second.reserve(pairs.size());
  for (const auto& [i, a] : pairs)
  {
    ++out.first[(size_t)i + 1];
    out.second.push_back(a);
  }
  for (size_t i = 1; i < out.first.size(); ++i)
    out.first[i] += out.first[i - 1];
  return out;
}

// Edge -> faces and vertex -> faces together (the naming asks for both): one
// walk of each face's edges and their vertices, the rows as
// ancestor_map_uncached makes them.
static std::pair<Csr32, Csr32> edge_and_vertex_faces(const OcShape& s)
{
  const KernelTimer                          timer("ancestors.edge_vertex_face");
  const ShapeIMap&                           fm = s.map(TopAbs_FACE);
  const ShapeIMap&                           em = s.map(TopAbs_EDGE);
  const ShapeIMap&                           vm = s.map(TopAbs_VERTEX);
  std::vector<std::pair<uint32_t, uint32_t>> pe, pv;
  uint32_t                                   a = 0;
  std::function<void(const TopoDS_Shape&)>   visit = [&](const TopoDS_Shape& x) {
    if (x.ShapeType() == TopAbs_VERTEX)
    {
      const int i = vm.FindIndex(x);
      if (i > 0)
        pv.emplace_back((uint32_t)i - 1, a);
      return;
    }
    if (x.ShapeType() == TopAbs_EDGE)
    {
      const int i = em.FindIndex(x);
      if (i > 0)
        pe.emplace_back((uint32_t)i - 1, a);
    }
    for (TopoDS_Iterator it(x); it.More(); it.Next())
      visit(it.Value());
  };
  for (int f = 1; f <= fm.Extent(); ++f)
  {
    a = (uint32_t)f - 1;
    for (TopoDS_Iterator it(fm(f)); it.More(); it.Next())
      visit(it.Value());
  }
  return {csr_of(pe, em.Extent()), csr_of(pv, vm.Extent())};
}

const std::pair<std::vector<uint32_t>, std::vector<uint32_t>>& ancestors_cached(const OcShape& s, TopAbs_ShapeEnum kind, TopAbs_ShapeEnum ancestor_kind)
{
  const int key = (int)kind * 16 + (int)ancestor_kind;
  {
    const LockedSection locked_section_769;
    std::lock_guard<std::mutex> g(s.myAncestorsLock);
    auto                        it = s.myAncestors.find(key);
    if (it != s.myAncestors.end())
      return it->second;
  }
  if (ancestor_kind == TopAbs_FACE && (kind == TopAbs_EDGE || kind == TopAbs_VERTEX))
  {
    auto                        both = edge_and_vertex_faces(s);
    const LockedSection locked_section_777;
    std::lock_guard<std::mutex> g(s.myAncestorsLock);
    s.myAncestors.emplace((int)TopAbs_EDGE * 16 + (int)TopAbs_FACE, std::move(both.first));
    s.myAncestors.emplace((int)TopAbs_VERTEX * 16 + (int)TopAbs_FACE, std::move(both.second));
    return s.myAncestors.find(key)->second;
  }
  auto                        m = ancestor_map_uncached(s, kind, ancestor_kind);
  const LockedSection locked_section_783;
  std::lock_guard<std::mutex> g(s.myAncestorsLock);
  // std::map's entries stay where they are: the reference outlives the lock.
  return s.myAncestors.emplace(key, std::move(m)).first->second;
}

// Whether an edge is an OCCT seam: it closes every face it bounds on itself
// (twice in the face's wire, BRep_Tool::IsClosed). Parasolid has no such edge.
bool is_seam(const TopoDS_Edge& e, const NCollection_List<TopoDS_Shape>* faces)
{
  if (faces == nullptr || faces->IsEmpty())
    return false;
  for (NCollection_List<TopoDS_Shape>::Iterator it(*faces); it.More(); it.Next())
    if (!BRep_Tool::IsClosed(e, TopoDS::Face(it.Value())))
      return false;
  return true;
}

// Onshape's (Parasolid's) edges and vertices among OCCT's: seams and
// degenerated edges (a sphere's poles) aren't edges there; a vertex is one if
// it ends a shown edge that isn't closed, has no edge (a point), or is a
// cone's or a B-spline face's apex (live: a drill tip is a vertex; a cylinder's
// circles, a ring's and a sphere have none). Flags in MapShapes order, the edges' then the
// vertices'.
// Made once per shape from its cached ancestor maps (the naming made the
// edge / vertex -> face ones): the display asked twice a regeneration, each
// time mapping the 1600-face fin plate's ancestors three times (~70 ms).
namespace {
// Two copies of one B-spline curve (an import's closed curve split at a seam into pieces each holding the whole curve).
bool same_bspline(const occ::handle<Geom_Curve>& a, const occ::handle<Geom_Curve>& b, double tol)
{
  auto basis = [](occ::handle<Geom_Curve> c) {
    while (const auto t = occ::down_cast<Geom_TrimmedCurve>(c))
      c = t->BasisCurve();
    return occ::down_cast<Geom_BSplineCurve>(c);
  };
  const occ::handle<Geom_BSplineCurve> p = basis(a), q = basis(b);
  if (p.IsNull() || q.IsNull() || p->Degree() != q->Degree() || p->NbPoles() != q->NbPoles() || p->NbKnots() != q->NbKnots() || p->IsRational() != q->IsRational())
    return false;
  for (int i = 1; i <= p->NbKnots(); ++i)
    if (std::abs(p->Knot(i) - q->Knot(i)) > 1e-12 || p->Multiplicity(i) != q->Multiplicity(i))
      return false;
  for (int i = 1; i <= p->NbPoles(); ++i)
    if (p->Pole(i).Distance(q->Pole(i)) > tol || std::abs(p->Weight(i) - q->Weight(i)) > 1e-12)
      return false;
  return true;
}

// Two faces on one elementary surface held apart (each its own copy): the same kind, frame and radii, their
// parameters alike.
bool same_frame(const TopoDS_Face& a, const TopoDS_Face& b)
{
  const BRepAdaptor_Surface x(a, false), y(b, false);
  if (x.GetType() != y.GetType())
    return false;
  auto same_ax3 = [](const gp_Ax3& p, const gp_Ax3& q) {
    return p.Location().Distance(q.Location()) <= 1e-12 && p.Direction().IsEqual(q.Direction(), 1e-12) && p.XDirection().IsEqual(q.XDirection(), 1e-12) &&
           p.YDirection().IsEqual(q.YDirection(), 1e-12);
  };
  auto same = [](double p, double q) { return std::abs(p - q) <= 1e-12 * std::max(1.0, std::abs(p)); };
  switch (x.GetType())
  {
  case GeomAbs_Cylinder:
    return same_ax3(x.Cylinder().Position(), y.Cylinder().Position()) && same(x.Cylinder().Radius(), y.Cylinder().Radius());
  case GeomAbs_Cone:
    return same_ax3(x.Cone().Position(), y.Cone().Position()) && same(x.Cone().RefRadius(), y.Cone().RefRadius()) && same(x.Cone().SemiAngle(), y.Cone().SemiAngle());
  case GeomAbs_Torus:
    return same_ax3(x.Torus().Position(), y.Torus().Position()) && same(x.Torus().MajorRadius(), y.Torus().MajorRadius()) && same(x.Torus().MinorRadius(), y.Torus().MinorRadius());
  case GeomAbs_Sphere:
    return same_ax3(x.Sphere().Position(), y.Sphere().Position()) && same(x.Sphere().Radius(), y.Sphere().Radius());
  default:
    return false;
  }
}

} // namespace

// A B-spline or a Bézier curve (one span of one).
static bool is_spline(const GeomAbs_CurveType t)
{
  return t == GeomAbs_BSplineCurve || t == GeomAbs_BezierCurve;
}

rust::Vec<uint8_t> shown_topology(const OcShape& s)
{
  const LockedSection locked_section_811;
  std::call_once(s.myShownFlag, [&]() {
    const KernelTimer timer("shown_topology.make");
    const ShapeIMap&  em = s.map(TopAbs_EDGE);
    const ShapeIMap&  vm = s.map(TopAbs_VERTEX);
    const ShapeIMap&  fm = s.map(TopAbs_FACE);
    const auto&       ef = ancestors_cached(s, TopAbs_EDGE, TopAbs_FACE);
    const auto&       ve = ancestors_cached(s, TopAbs_VERTEX, TopAbs_EDGE);
    const auto&       vf = ancestors_cached(s, TopAbs_VERTEX, TopAbs_FACE);
    std::vector<uint8_t>& out = s.myShown;
    out.reserve((size_t)(em.Extent() + vm.Extent()));
    // Faces of one periodic surface OCCT split only at its seam (a cut's helical strip round a cylinder, once a turn):
    // one face, as live's (Parasolid has no seam); the edges between them on the seam aren't edges either.
    std::vector<uint32_t>& fj = s.myFaceJoins;
    fj.resize((size_t)fm.Extent());
    std::iota(fj.begin(), fj.end(), 0u);
    auto froot = [&](uint32_t x) {
      while (fj[x] != x)
        x = fj[x] = fj[fj[x]];
      return x;
    };
    std::vector<bool> joining(em.Extent() + 1, false);
    // Whether a seam of a face other than fa and fb ends at v.
    auto seam_ends_at = [&](const TopoDS_Vertex& v, int e, const TopoDS_Face& fa, const TopoDS_Face& fb) {
      const int vi = vm.FindIndex(v);
      for (uint32_t k = vi > 0 ? ve.first[(size_t)vi - 1] : 0; vi > 0 && k < ve.first[(size_t)vi]; ++k)
      {
        const int x = (int)ve.second[k] + 1;
        for (uint32_t m = ef.first[(size_t)x - 1]; x != e && m < ef.first[(size_t)x]; ++m)
        {
          const TopoDS_Face& f = TopoDS::Face(fm((int)ef.second[m] + 1));
          if (!f.IsSame(fa) && !f.IsSame(fb) && BRep_Tool::IsClosed(TopoDS::Edge(em(x)), f))
            return true;
        }
      }
      return false;
    };
    // Whether fa and fb, pieces of one freeform wall (the same surface type, not an analytic one: not a fillet's torus
    // and the plane it runs onto, pipeflange-steven's Fillet 2), meet without a crease along e.
    auto smooth_along = [](const TopoDS_Edge& e, const TopoDS_Face& fa, const TopoDS_Face& fb) {
      const GeomAbs_SurfaceType ta = BRepAdaptor_Surface(fa, false).GetType(), tb = BRepAdaptor_Surface(fb, false).GetType();
      if (ta != tb || ta == GeomAbs_Plane || ta == GeomAbs_Cylinder || ta == GeomAbs_Cone || ta == GeomAbs_Sphere || ta == GeomAbs_Torus)
        return false;
      for (const double t : {0.25, 0.5, 0.75})
      {
        gp_Vec n[2];
        for (int k = 0; k < 2; ++k)
        {
          const TopoDS_Face&        face = k == 0 ? fa : fb;
          double                    a, b;
          occ::handle<Geom2d_Curve> pc = BRep_Tool::CurveOnSurface(e, face, a, b);
          if (pc.IsNull())
            return false;
          const gp_Pnt2d uv = pc->Value(a + (b - a) * t);
          gp_Pnt         q;
          gp_Vec         du, dv;
          BRepAdaptor_Surface(face).D1(uv.X(), uv.Y(), q, du, dv);
          n[k] = du.Crossed(dv);
        }
        const double m = n[0].Magnitude() * n[1].Magnitude();
        if (m < 1e-24 || n[0].Crossed(n[1]).Magnitude() > 1e-3 * m)
          return false;
      }
      return true;
    };
    for (int i = 1; i <= em.Extent(); ++i)
    {
      std::vector<uint32_t> two(ef.second.begin() + ef.first[(size_t)i - 1], ef.second.begin() + ef.first[(size_t)i]);
      std::sort(two.begin(), two.end());
      two.erase(std::unique(two.begin(), two.end()), two.end());
      if (two.size() != 2)
        continue;
      const TopoDS_Edge& e  = TopoDS::Edge(em(i));
      const TopoDS_Face& fa = TopoDS::Face(fm((int)two[0] + 1));
      const TopoDS_Face& fb = TopoDS::Face(fm((int)two[1] + 1));
      // (Not an edge every unify keeps, though OCCT's seam lies there: c2-impeller-loft's Extrude impellerraum, its sides
      // of the face's two R32.5 arcs that meet on the tube's seam, two faces in live.)
      if (kept_edge(e))
        continue;
      // An edge carrying seams on across a wall (both its ends where other faces' seams end, its faces meeting smoothly
      // along it: a thickened sheet's side wall, cut where the sheet's seam was): one face in live, Parasolid has no seam
      // to cut it (c2-surf-workshop-cpcurves' Thicken 1, Part 3 5/8/4).
      TopoDS_Vertex ea, eb;
      TopExp::Vertices(e, ea, eb);
      if (!ea.IsNull() && !eb.IsNull() && !ea.IsSame(eb) && seam_ends_at(ea, i, fa, fb) && seam_ends_at(eb, i, fa, fb) &&
          smooth_along(e, fa, fb))
      {
        joining[(size_t)i] = true;
        const uint32_t ra = froot(two[0]), rb = froot(two[1]);
        fj[std::max(ra, rb)] = std::min(ra, rb);
        continue;
      }
      TopLoc_Location    la, lb;
      const occ::handle<Geom_Surface> sa = BRep_Tool::Surface(fa, la), sb = BRep_Tool::Surface(fb, lb);
      if (sa.IsNull() || sb.IsNull() || ((sa != sb || !la.IsEqual(lb)) && !same_frame(fa, fb)))
        continue;
      // On the seam: an iso line of the periodic parameter at its period's start, or where the two faces' curves of
      // it lie whole periods apart (a seam of the surface the faces were cut from in another frame: infento's tyre
      // tread across its r169 cylinder at u = π, one face in live).
      // (The edge as the face holds it: on one surface the two faces' curves of it are its two, the edge closed on each.)
      auto iso = [&](const TopoDS_Face& face) {
        TopoDS_Edge held = e;
        for (TopExp_Explorer x(face, TopAbs_EDGE); x.More(); x.Next())
          if (x.Current().IsSame(e))
          {
            held = TopoDS::Edge(x.Current());
            break;
          }
        double                    f, l;
        occ::handle<Geom2d_Curve> pc = BRep_Tool::CurveOnSurface(held, face, f, l);
        while (const auto t = occ::down_cast<Geom2d_TrimmedCurve>(pc))
          pc = t->BasisCurve();
        // (A B-spline whose poles all share one u or v is that iso line: a projection's, c2-fan-blade-sweep's thread
        // hole on the offset bolt's cylinder.)
        const auto bs = occ::down_cast<Geom2d_BSplineCurve>(pc);
        if (bs.IsNull())
          return occ::down_cast<Geom2d_Line>(pc);
        const gp_Pnt2d p = bs->Pole(1), q = bs->Pole(bs->NbPoles());
        auto           level = [&](bool u) {
          for (int k = 2; k <= bs->NbPoles(); ++k)
            if (std::abs(u ? bs->Pole(k).X() - p.X() : bs->Pole(k).Y() - p.Y()) > 1e-9)
              return false;
          return true;
        };
        if (q.Y() != p.Y() && level(true))
          return occ::handle<Geom2d_Line>(new Geom2d_Line(p, gp_Dir2d(0, q.Y() > p.Y() ? 1 : -1)));
        if (q.X() != p.X() && level(false))
          return occ::handle<Geom2d_Line>(new Geom2d_Line(p, gp_Dir2d(q.X() > p.X() ? 1 : -1, 0)));
        return occ::handle<Geom2d_Line>();
      };
      const auto line = iso(fa), other = iso(fb);
      if (line.IsNull())
        continue;
      double u1, u2, v1, v2;
      sa->Bounds(u1, u2, v1, v2);
      const gp_Pnt2d o = line->Location();
      const gp_Dir2d d = line->Direction();
      auto on_start = [](double x, double x0, double period) {
        const double r = std::fmod(x - x0, period);
        return std::min(std::abs(r), period - std::abs(r)) <= 1e-9 * std::max(1.0, period);
      };
      auto periods_apart = [&](bool u, double period) {
        if (other.IsNull())
          return false;
        const double a = u ? o.X() : o.Y(), b = u ? other->Location().X() : other->Location().Y();
        const double db = u ? other->Direction().X() : other->Direction().Y();
        return std::abs(db) < 1e-12 && std::abs(a - b) > 0.5 * period && on_start(a, b, period);
      };
      const bool u_iso = sa->IsUPeriodic() && std::abs(d.X()) < 1e-12, v_iso = sa->IsVPeriodic() && std::abs(d.Y()) < 1e-12;
      const bool u_seam = u_iso && (on_start(o.X(), u1, sa->UPeriod()) || periods_apart(true, sa->UPeriod()));
      const bool v_seam = v_iso && (on_start(o.Y(), v1, sa->VPeriod()) || periods_apart(false, sa->VPeriod()));
      if (!u_seam && !v_seam)
        continue;
      joining[(size_t)i] = true;
      const uint32_t ra = froot(two[0]), rb = froot(two[1]);
      fj[std::max(ra, rb)] = std::min(ra, rb);
    }
    for (uint32_t& j : fj)
      j = froot(j);
    // Edges that bound no face, only lie inside them (INTERNAL: a Boolean leaves an edge ending inside a face so;
    // Parasolid's faces don't keep one: asm's a2e4a2 Extrude 5, a hole's old seam across its new face, 2 edges and 2
    // vertices more than live).
    std::vector<uint8_t> bounds(em.Extent() + 1, 0);
    for (int f = 1; f <= fm.Extent(); ++f)
      for (TopExp_Explorer x(fm(f), TopAbs_EDGE); x.More(); x.Next())
      {
        const int j = em.FindIndex(x.Current());
        if (j > 0)
          bounds[(size_t)j] |= x.Current().Orientation() == TopAbs_FORWARD || x.Current().Orientation() == TopAbs_REVERSED ? 2 : 1;
      }
    std::vector<bool> open(em.Extent() + 1, false);
    for (int i = 1; i <= em.Extent(); ++i)
    {
      const TopoDS_Edge& e = TopoDS::Edge(em(i));
      // A seam closes every face it bounds on itself: two curves on its surface, or (a plane's, with one) the face
      // running along both its sides (a thickened tube's cap cut where the sheet's seam was: cpcurves' Thicken 1, live
      // 4/4/0).
      auto both_sides = [&](const TopoDS_Face& f) {
        bool fwd = false, rev = false;
        for (TopExp_Explorer x(f, TopAbs_EDGE); x.More(); x.Next())
          if (x.Current().IsSame(e))
          {
            fwd = fwd || x.Current().Orientation() == TopAbs_FORWARD;
            rev = rev || x.Current().Orientation() == TopAbs_REVERSED;
          }
        return fwd && rev;
      };
      bool seam = ef.first[(size_t)i] > ef.first[(size_t)i - 1];
      for (uint32_t k = ef.first[(size_t)i - 1]; k < ef.first[(size_t)i] && seam; ++k)
      {
        const TopoDS_Face& f = TopoDS::Face(fm((int)ef.second[k] + 1));
        seam = BRep_Tool::IsClosed(e, f) || both_sides(f);
      }
      const bool    inside = bounds[(size_t)i] == 1;
      const bool    shown = !BRep_Tool::Degenerated(e) && !seam && !inside && !joining[(size_t)i];
      TopoDS_Vertex a, b;
      TopExp::Vertices(e, a, b);
      open[i] = shown && !a.IsSame(b);
      out.push_back(shown ? 1 : 0);
    }
    // Pieces of one edge split only for a seam (OCCT's periodic face needs a vertex there; Parasolid's has no seam): a
    // vertex with exactly two shown edges, both between the same two faces and going on from each other, and a seam
    // through it, is no vertex, its two pieces one edge (live 2069: bushing2's notched end arcs).
    std::vector<uint32_t>& joins = s.myJoins;
    joins.resize((size_t)em.Extent());
    for (int i = 0; i < em.Extent(); ++i)
      joins[(size_t)i] = (uint32_t)i;
    auto root = [&](uint32_t x) {
      while (joins[x] != x)
        x = joins[x] = joins[joins[x]];
      return x;
    };
    std::vector<bool> joint(vm.Extent() + 1, false), kept(vm.Extent() + 1, false);
    auto faces_of = [&](int j) {
      std::vector<uint32_t> f(ef.second.begin() + ef.first[(size_t)j - 1], ef.second.begin() + ef.first[(size_t)j]);
      for (uint32_t& x : f)
        x = fj[x];
      std::sort(f.begin(), f.end());
      f.erase(std::unique(f.begin(), f.end()), f.end());
      return f;
    };
    // Whether edge j is a seam closing face f, a B-surface closed but not periodic that way.
    auto closure_seam = [&](int j, uint32_t f) {
      const TopoDS_Edge& s = TopoDS::Edge(em(j));
      if (out[(size_t)j - 1] != 0 || BRep_Tool::Degenerated(s))
        return false;
      const TopoDS_Face& face = TopoDS::Face(fm((int)f + 1));
      if (!BRep_Tool::IsClosed(s, face))
        return false;
      const BRepAdaptor_Surface su(face, false);
      if (su.GetType() != GeomAbs_BSplineSurface && su.GetType() != GeomAbs_BezierSurface)
        return false;
      return (su.IsUClosed() && !su.IsUPeriodic()) || (su.IsVClosed() && !su.IsVPeriodic());
    };
    auto closes_any = [&](int j) {
      for (uint32_t q = ef.first[(size_t)j - 1]; q < ef.first[(size_t)j]; ++q)
        if (closure_seam(j, ef.second[q]))
          return true;
      return false;
    };
    // Whether a seam through vertex i closes one of edge e's faces, a B-surface closed but not periodic that way, and
    // starts at a vertex shown (its closure at a profile's vertex, not a ring's), followed past the vertices of rings
    // that cut it later (c2-hunting-knife's Split 4: rings round the handle between the Revolve 1 ring and its profile).
    auto crosses_closure = [&](int i, int e) {
      for (uint32_t k = ve.first[(size_t)i - 1]; k < ve.first[(size_t)i]; ++k)
      {
        const int j = (int)ve.second[k] + 1;
        bool      on_e = false;
        for (uint32_t q = ef.first[(size_t)j - 1]; q < ef.first[(size_t)j] && !on_e; ++q)
          on_e = std::find(ef.second.begin() + ef.first[(size_t)e - 1], ef.second.begin() + ef.first[(size_t)e], ef.second[q]) != ef.second.begin() + ef.first[(size_t)e]
                 && closure_seam(j, ef.second[q]);
        if (!on_e)
          continue;
        int from = i, seam = j;
        for (int step = 0; step < 64; ++step)
        {
          TopoDS_Vertex a, b;
          TopExp::Vertices(TopoDS::Edge(em(seam)), a, b);
          const int o = vm.FindIndex(a.IsSame(vm(from)) ? b : a);
          if (o <= 0 || o == i)
            break;
          int next = 0;
          for (uint32_t m = ve.first[(size_t)o - 1]; m < ve.first[(size_t)o]; ++m)
          {
            const int x = (int)ve.second[m] + 1;
            if (open[(size_t)x])
              return true;
            if (next == 0 && x != seam && closes_any(x))
              next = x;
          }
          if (next == 0)
            break;
          from = o;
          seam = next;
        }
      }
      return false;
    };
    for (int i = 1; i <= vm.Extent(); ++i)
    {
      const uint32_t e0 = ve.first[(size_t)i - 1], e1 = ve.first[(size_t)i];
      std::vector<int> two;
      int              seams = 0;
      bool             other = false, across = false;
      for (uint32_t k = e0; k < e1; ++k)
      {
        const int j = (int)ve.second[k] + 1;
        if (std::find(two.begin(), two.end(), j) != two.end())
          continue;
        if (out[(size_t)j - 1] != 0)
          two.push_back(j);
        else if (BRep_Tool::Degenerated(TopoDS::Edge(em(j))))
          other = true;
        else
        {
          ++seams;
          across = across || joining[(size_t)j];
        }
      }
      if (other || two.size() != 2 || !open[two[0]] || !open[two[1]])
        continue;
      // A vertex made to stay (a loft's guide end on its profiles: live shows it, OCCT's seam or not).
      if (kept_ends(em(two[0])) && kept_ends(em(two[1])))
        continue;
      // Two edges that close a loop between the same two faces (both their ends shared): one ring, seam or not (an
      // IGES writer's halves of a slot's outline, live's motor-mount: its model has rings).
      TopoDS_Vertex a0, a1, b0, b1;
      TopExp::Vertices(TopoDS::Edge(em(two[0])), a0, a1);
      TopExp::Vertices(TopoDS::Edge(em(two[1])), b0, b1);
      const bool loop = (a0.IsSame(b0) && a1.IsSame(b1)) || (a0.IsSame(b1) && a1.IsSame(b0));
      const std::vector<uint32_t> fa = faces_of(two[0]), fb = faces_of(two[1]);
      // (Or both a sheet's free edges of one face cut across its seam: c2-surf-workshop-cpcurves' Delete face 2, a split
      // tube's half, its split loop one edge in live, 1/3/2. Not its own boundary's iso lines, a loft's profile edges
      // meeting at the profile's vertex: c2-surf-workshop-knifehandle's Loft 1, live 1/2/3.)
      auto iso_on = [&](int j) {
        const TopoDS_Face&        f = TopoDS::Face(fm((int)ef.second[ef.first[(size_t)j - 1]] + 1));
        double                    a, b;
        occ::handle<Geom2d_Curve> pc = BRep_Tool::CurveOnSurface(TopoDS::Edge(em(j)), f, a, b);
        while (const auto t = occ::down_cast<Geom2d_TrimmedCurve>(pc))
          pc = t->BasisCurve();
        if (const auto l = occ::down_cast<Geom2d_Line>(pc))
          return std::abs(l->Direction().X()) < 1e-9 || std::abs(l->Direction().Y()) < 1e-9;
        const auto bs = occ::down_cast<Geom2d_BSplineCurve>(pc);
        if (bs.IsNull())
          return false;
        bool same_u = true, same_v = true;
        for (int k = 2; k <= bs->NbPoles(); ++k)
        {
          same_u = same_u && std::abs(bs->Pole(k).X() - bs->Pole(1).X()) <= 1e-9;
          same_v = same_v && std::abs(bs->Pole(k).Y() - bs->Pole(1).Y()) <= 1e-9;
        }
        return same_u || same_v;
      };
      const bool cut_across = fa.size() == 1 && seams > 0 && !(iso_on(two[0]) && iso_on(two[1]));
      if (fa != fb || !(fa.size() == 2 || cut_across))
        continue;
      // A ring round a B-surface closed but not periodic (a loft through a chain of curves, closed where it starts at a
      // profile's vertex) keeps a vertex where it crosses the closure: Parasolid's edge doesn't run across it
      // (c2-hunting-knife's Revolve 1: the sphere's cut round the loft handle, live 10/27/19).
      if (loop && seams > 0 && crosses_closure(i, two[0]))
      {
        kept[(size_t)i] = true;
        continue;
      }
      // No seam through it: only B-spline or ellipse pieces the curve tests below find one curve, a seam a unify took
      // away with them left apart (c2-rings-loft's Extrude 5: 7 edges more than live), never a sketch's arcs or lines of
      // one curve, which live keeps apart (c2-impeller-loft's Loft Gehäuse: 3 arcs round its end, 10 edges). A Bézier
      // piece is a B-spline of one span (a Shell's offset section in pieces, bool sweep seed 2262: 7 edges more).
      bool sections = false;
      if (seams == 0 && !loop)
      {
        const GeomAbs_CurveType ta = BRepAdaptor_Curve(TopoDS::Edge(em(two[0]))).GetType(), tb = BRepAdaptor_Curve(TopoDS::Edge(em(two[1]))).GetType();
        const bool              spline = is_spline(ta) && is_spline(tb);
        if (!spline && (ta != tb || ta != GeomAbs_Ellipse))
          continue;
        // Two sections of the same two analytic faces (their intersection one algebraic curve: OCCT approximated it in
        // pieces, their ends a degree apart, where a unify took away the face edge that ended them): one edge in live
        // (infento's tyre: a tread's rounds on its torus, 23 vertices more than live).
        if (spline)
        {
          auto analytic = [&](int j) {
            for (uint32_t k = ef.first[(size_t)j - 1]; k < ef.first[(size_t)j]; ++k)
              switch (BRepAdaptor_Surface(TopoDS::Face(fm((int)ef.second[k] + 1)), false).GetType())
              {
              case GeomAbs_Plane:
              case GeomAbs_Cylinder:
              case GeomAbs_Cone:
              case GeomAbs_Sphere:
              case GeomAbs_Torus:
                break;
              default:
                return false;
              }
            return ef.first[(size_t)j] > ef.first[(size_t)j - 1];
          };
          sections = analytic(two[0]) && analytic(two[1]);
        }
        // Else only where a unify took a seam away (a periodic face): between two faces with none live keeps the
        // vertices (c2-parting-line-draft-parting-line's Split 3: a parting extrusion's sections with its draft faces,
        // 13/34/24).
        auto periodic = [&](int j) {
          for (uint32_t k = ef.first[(size_t)j - 1]; k < ef.first[(size_t)j]; ++k)
          {
            const BRepAdaptor_Surface su(TopoDS::Face(fm((int)ef.second[k] + 1)), false);
            if (su.IsUPeriodic() || su.IsVPeriodic())
              return true;
          }
          return false;
        };
        if (!sections && !periodic(two[0]))
          continue;
      }
      // Going on from each other: their directions away from the vertex opposite.
      const TopoDS_Vertex& v = TopoDS::Vertex(vm(i));
      auto away = [&](int j) {
        const TopoDS_Edge& e = TopoDS::Edge(em(j));
        BRepAdaptor_Curve  c(e);
        const double       t = BRep_Tool::Parameter(v, e);
        gp_Pnt             p;
        gp_Vec             d;
        c.D1(t, p, d);
        return std::abs(t - c.FirstParameter()) < std::abs(t - c.LastParameter()) ? d : d.Reversed();
      };
      const gp_Vec a = away(two[0]), b = away(two[1]);
      if (a.Magnitude() < 1e-12 || b.Magnitude() < 1e-12 || a.Normalized().Dot(b.Normalized()) > (sections ? -std::cos(0.05) : -1 + 1e-9))
        continue;
      // Pieces of one curve (OCCT splits an edge into pieces of its curve; a circle may be made again), not two curves
      // meeting smoothly at a real vertex (a twisted vase's profile segments where its side's seam starts).
      {
        TopLoc_Location                 la, lb;
        double                          f, l;
        const occ::handle<Geom_Curve>   ca = BRep_Tool::Curve(TopoDS::Edge(em(two[0])), la, f, l);
        const occ::handle<Geom_Curve>   cb = BRep_Tool::Curve(TopoDS::Edge(em(two[1])), lb, f, l);
        // (Across faces split at their surface's seam the pieces are one curve however OCCT made them: its section of a
        // cut is a curve on each side.)
        bool                            one = loop || across || sections || (!ca.IsNull() && !cb.IsNull() && la.IsEqual(lb) && (ca == cb || same_bspline(ca, cb, 1e-9)));
        if (!one)
        {
          BRepAdaptor_Curve xa(TopoDS::Edge(em(two[0]))), xb(TopoDS::Edge(em(two[1])));
          if (xa.GetType() == GeomAbs_Circle && xb.GetType() == GeomAbs_Circle)
          {
            const gp_Circ p = xa.Circle(), q = xb.Circle();
            const double  tol = 1e-9 * std::max(1.0, p.Radius());
            one = p.Location().Distance(q.Location()) <= tol && std::abs(p.Radius() - q.Radius()) <= tol && p.Axis().Direction().IsParallel(q.Axis().Direction(), 1e-9);
          }
          // Pieces of one ellipse or line OCCT made apart either side of the seam (c2-rings-loft's Extrude 5: an engraving
          // cut into its ring's cylinder and cone across their seam, 7 edges more than live).
          if (!one && xa.GetType() == GeomAbs_Ellipse && xb.GetType() == GeomAbs_Ellipse)
          {
            const gp_Elips p = xa.Ellipse(), q = xb.Ellipse();
            const double   tol = 1e-9 * std::max(1.0, p.MajorRadius());
            one = p.Location().Distance(q.Location()) <= tol && std::abs(p.MajorRadius() - q.MajorRadius()) <= tol &&
                  std::abs(p.MinorRadius() - q.MinorRadius()) <= tol && p.Axis().Direction().IsParallel(q.Axis().Direction(), 1e-9) &&
                  p.XAxis().Direction().IsParallel(q.XAxis().Direction(), 1e-9);
          }
          if (!one && xa.GetType() == GeomAbs_Line && xb.GetType() == GeomAbs_Line)
          {
            const gp_Lin p = xa.Line(), q = xb.Line();
            one = p.Direction().IsParallel(q.Direction(), 1e-9) && p.Distance(q.Location()) <= 1e-9 * std::max(1.0, gp_Vec(p.Location().XYZ()).Magnitude());
          }
          // A section OCCT approximates on each side of the seam (two B-splines, one curve in live: Parasolid's
          // periodic faces have no seam; c2-rings-loft's slots through its rounds): their curvatures agree there, unlike
          // a profile's segments that only meet tangentially.
          if (!one && is_spline(xa.GetType()) && is_spline(xb.GetType()))
          {
            auto curvature = [&](BRepAdaptor_Curve& c, int j) {
              BRepLProp_CLProps pr(c, BRep_Tool::Parameter(v, TopoDS::Edge(em(j))), 2, 1e-9);
              return pr.Curvature();
            };
            const double k0 = curvature(xa, two[0]), k1 = curvature(xb, two[1]);
            one = std::abs(k0 - k1) <= 0.02 * std::max(k0, k1);
          }
        }
        if (!one)
          continue;
      }
      joint[(size_t)i] = true;
      const uint32_t ra = root((uint32_t)two[0] - 1), rb = root((uint32_t)two[1] - 1);
      joins[std::max(ra, rb)] = std::min(ra, rb);
    }
    for (uint32_t& j : joins)
      j = root(j);
    // Where a curve's pieces, joined through the seam, meet again: a ring, no vertex (a STEP ring circle read as two
    // pieces, live's clamp-hms: live shows none).
    for (int i = 1; i <= vm.Extent(); ++i)
    {
      std::vector<int> shown_edges;
      for (uint32_t k = ve.first[(size_t)i - 1]; k < ve.first[(size_t)i]; ++k)
      {
        const int j = (int)ve.second[k] + 1;
        if (out[(size_t)j - 1] != 0 && std::find(shown_edges.begin(), shown_edges.end(), j) == shown_edges.end())
          shown_edges.push_back(j);
      }
      if (!joint[(size_t)i] && !kept[(size_t)i] && shown_edges.size() == 2 && joins[(size_t)shown_edges[0] - 1] == joins[(size_t)shown_edges[1] - 1])
        joint[(size_t)i] = true;
    }
    for (int i = 1; i <= vm.Extent(); ++i)
    {
      const uint32_t e0 = ve.first[(size_t)i - 1], e1 = ve.first[(size_t)i];
      // (A vertex on no edge: a free point's, shown; one a Boolean left inside a face where two faces touch at a point
      // isn't, Parasolid has none: c2-replace-face-exercise's Replace face 1, 2 per refilleted corner.)
      bool           shown = e0 == e1 && vf.first[(size_t)i - 1] == vf.first[(size_t)i], anyEdge = false;
      if (joint[(size_t)i])
      {
        out.push_back(0);
        continue;
      }
      for (uint32_t k = e0; k < e1 && !shown; ++k)
      {
        const int j = (int)ve.second[k] + 1;
        shown       = open[j];
        anyEdge     = anyEdge || out[(size_t)j - 1] != 0;
      }
      // A B-spline face drawn to a point keeps it (live c2-loft-paths-guides' Loft 1: a dome to a sketch point, 3/2/1): a
      // pole, on a degenerated edge; not where only seams cross (a ring's B-surface round both ways: cf-o-ring-generator's
      // elliptic rings, live 1/0/0).
      bool pole = false;
      for (uint32_t k = e0; k < e1 && !pole; ++k)
        pole = BRep_Tool::Degenerated(TopoDS::Edge(em((int)ve.second[k] + 1)));
      if (!shown && !anyEdge && pole)
        for (uint32_t k = vf.first[(size_t)i - 1]; k < vf.first[(size_t)i] && !shown; ++k)
        {
          const GeomAbs_SurfaceType t = BRepAdaptor_Surface(TopoDS::Face(fm((int)vf.second[k] + 1)), false).GetType();
          shown = t == GeomAbs_Cone || t == GeomAbs_BSplineSurface || t == GeomAbs_BezierSurface;
        }
      out.push_back(shown ? 1 : 0);
    }
  });
  rust::Vec<uint8_t> out;
  out.reserve(s.myShown.size());
  for (uint8_t v : s.myShown)
    out.push_back(v);
  return out;
}

rust::Vec<uint32_t> face_joins(const OcShape& s)
{
  (void)shown_topology(s);
  rust::Vec<uint32_t> out;
  out.reserve(s.myFaceJoins.size());
  for (uint32_t v : s.myFaceJoins)
    out.push_back(v);
  return out;
}

rust::Vec<uint32_t> edge_joins(const OcShape& s)
{
  (void)shown_topology(s);
  rust::Vec<uint32_t> out;
  out.reserve(s.myJoins.size());
  for (uint32_t v : s.myJoins)
    out.push_back(v);
  return out;
}

rust::Vec<uint32_t> adjacent_faces(const OcShape& s, uint32_t face_index)
{
  const ShapeIMap& fm = s.map(TopAbs_FACE);
  if (face_index >= static_cast<uint32_t>(fm.Extent()))
    fail_invalid("face index out of range");
  ShapeAncMap anc;
  TopExp::MapShapesAndAncestors(s.shape, TopAbs_EDGE, TopAbs_FACE, anc);
  const TopoDS_Shape&   f = fm(static_cast<int>(face_index) + 1);
  std::vector<uint32_t> res;
  for (TopExp_Explorer e(f, TopAbs_EDGE); e.More(); e.Next())
  {
    const NCollection_List<TopoDS_Shape>* l = anc.Seek(e.Current());
    if (l == nullptr)
      continue;
    for (NCollection_List<TopoDS_Shape>::Iterator it(*l); it.More(); it.Next())
    {
      if (it.Value().IsSame(f))
        continue;
      const int ai = fm.FindIndex(it.Value());
      if (ai > 0)
        res.push_back(static_cast<uint32_t>(ai - 1));
    }
  }
  std::sort(res.begin(), res.end());
  res.erase(std::unique(res.begin(), res.end()), res.end());
  rust::Vec<uint32_t> out;
  for (uint32_t v : res)
    out.push_back(v);
  return out;
}

// Whether two of `faces` (indices) that share an edge could lie on one surface: the same surface, or planes, cylinders,
// cones, spheres or tori that coincide (within 1e-6 of the part's size), i.e. whether a unify could merge two of them.
bool faces_may_share_surface(const OcShape& s, rust::Slice<const uint32_t> faces)
{
  const ShapeIMap& fm = s.map(TopAbs_FACE);
  ShapeIMap        mine;
  for (const uint32_t i : faces)
    if (i < static_cast<uint32_t>(fm.Extent()))
      mine.Add(fm(static_cast<int>(i) + 1));
  if (mine.Extent() < 2)
    return false;
  Bnd_Box box;
  BRepBndLib::Add(s.shape, box);
  const double tol = box.IsVoid() ? 1e-9 : 1e-6 * std::sqrt(box.SquareExtent());
  auto same = [tol](const TopoDS_Face& a, const TopoDS_Face& b) {
    TopLoc_Location la, lb;
    if (BRep_Tool::Surface(a, la) == BRep_Tool::Surface(b, lb) && la.IsEqual(lb))
      return true;
    const BRepAdaptor_Surface sa(a, false), sb(b, false);
    if (sa.GetType() != sb.GetType())
      return false;
    auto axes = [tol](const gp_Ax1& x, const gp_Ax1& y) { return x.IsParallel(y, 1e-6) && gp_Lin(x).Distance(y.Location()) < tol; };
    switch (sa.GetType())
    {
      case GeomAbs_Plane:
        return sa.Plane().Axis().IsParallel(sb.Plane().Axis(), 1e-6) && sa.Plane().Distance(sb.Plane().Location()) < tol;
      case GeomAbs_Cylinder:
        return std::abs(sa.Cylinder().Radius() - sb.Cylinder().Radius()) < tol && axes(sa.Cylinder().Axis(), sb.Cylinder().Axis());
      case GeomAbs_Cone:
        return std::abs(sa.Cone().SemiAngle() - sb.Cone().SemiAngle()) < 1e-6 && sa.Cone().Apex().Distance(sb.Cone().Apex()) < tol && axes(sa.Cone().Axis(), sb.Cone().Axis());
      case GeomAbs_Sphere:
        return std::abs(sa.Sphere().Radius() - sb.Sphere().Radius()) < tol && sa.Sphere().Location().Distance(sb.Sphere().Location()) < tol;
      case GeomAbs_Torus:
        return std::abs(sa.Torus().MajorRadius() - sb.Torus().MajorRadius()) < tol && std::abs(sa.Torus().MinorRadius() - sb.Torus().MinorRadius()) < tol
               && sa.Torus().Location().Distance(sb.Torus().Location()) < tol && sa.Torus().Axis().IsParallel(sb.Torus().Axis(), 1e-6);
      default:
        return false;
    }
  };
  ShapeAncMap ef;
  TopExp::MapShapesAndUniqueAncestors(s.shape, TopAbs_EDGE, TopAbs_FACE, ef);
  for (int i = 1; i <= ef.Extent(); ++i)
  {
    const ShapeList& fs = ef(i);
    if (fs.Extent() == 2 && mine.Contains(fs.First()) && mine.Contains(fs.Last()) && same(TopoDS::Face(fs.First()), TopoDS::Face(fs.Last())))
      return true;
  }
  return false;
}

std::unique_ptr<OcShapeList> children(const OcShape& s)
{
  auto l = std::make_unique<OcShapeList>();
  if (s.shape.IsNull())
    return l;
  for (TopoDS_Iterator it(s.shape); it.More(); it.Next())
    l->items.push_back(it.Value());
  return l;
}

std::unique_ptr<OcShape> make_compound(const OcShapeList& l) { return wrap(compound_of(l.items)); }

// A shell of these faces as they are (shared edges stay shared; nothing sewn).
std::unique_ptr<OcShape> make_shell(const OcShapeList& l)
{
  BRep_Builder b;
  TopoDS_Shell sh;
  b.MakeShell(sh);
  for (const TopoDS_Shape& f : l.items)
  {
    if (f.ShapeType() != TopAbs_FACE)
      fail_invalid("a shell takes faces");
    b.Add(sh, f);
  }
  return wrap(sh);
}

std::unique_ptr<OcShapeList> list_new() { return std::make_unique<OcShapeList>(); }
void list_push(OcShapeList& l, const OcShape& s)
{
  l.items.push_back(s.shape);
  l.sources.resize(l.items.size() - 1, nullptr);
  l.sources.push_back(&s);
}
size_t list_len(const OcShapeList& l) { return l.items.size(); }

std::unique_ptr<OcShape> list_get(const OcShapeList& l, size_t i)
{
  if (i >= l.items.size())
    fail_invalid("list index out of range");
  return wrap(l.items[i]);
}

bool is_valid(const OcShape& s)
{
  if (s.shape.IsNull())
    return false;
  if (has_mesh_faces(s.shape))
    return mesh_valid(s.shape);
  BRepCheck_Analyzer a(s.shape);
  return a.IsValid();
}

bool is_valid_on_pool(const OcShape& s) { return !s.shape.IsNull() && BRepCheck_Analyzer(s.shape, true, true).IsValid(); }

bool faces_valid(const OcShape& s, rust::Slice<const uint32_t> faces)
{
  if (s.shape.IsNull())
    return false;
  ShapeIMap all;
  TopExp::MapShapes(s.shape, TopAbs_FACE, all);
  NCollection_IndexedDataMap<TopoDS_Shape, NCollection_List<TopoDS_Shape>, TopTools_ShapeMapHasher> e2f;
  TopExp::MapShapesAndAncestors(s.shape, TopAbs_EDGE, TopAbs_FACE, e2f);
  ShapeIMap around;
  for (const uint32_t i : faces)
  {
    if ((int)i >= all.Extent())
      return false;
    const TopoDS_Shape& f = all((int)i + 1);
    around.Add(f);
    for (TopExp_Explorer x(f, TopAbs_EDGE); x.More(); x.Next())
      if (const NCollection_List<TopoDS_Shape>* fs = e2f.Seek(x.Current()))
        for (const TopoDS_Shape& g : *fs)
          around.Add(g);
  }
  BRep_Builder    b;
  TopoDS_Compound c;
  b.MakeCompound(c);
  for (int i = 1; i <= around.Extent(); ++i)
    b.Add(c, around(i));
  BRepCheck_Analyzer a(c);
  return a.IsValid();
}

// Props' second, coarser run (props_bounds): segments twice as long, OCCT's adaptive integrator 1000 times looser.
thread_local bool t_props_coarse = false;
NOSHAPE_THREAD_SCOPE(t_props_coarse);

namespace {

// ---- integrals over faces that wrap a periodic surface more than once
// (a thread's crest between two helices: u spans 16 turns). OCCT's
// integrators take the inner integral of Green's formula across the face's
// whole u range with a fixed number of points and get these wrong (Gauss
// +14 mm³ on a McMaster screw, adaptive ±1); here the inner integral uses
// the period, and every integral is split into short Gauss segments.

// Ten moments: ∫1, ∫x, ∫y, ∫z, ∫x², ∫y², ∫z², ∫xy, ∫yz, ∫zx (over the
// volume, by the divergence theorem, or over the area). The McMaster screw:
// 254.418923 mm³ (Onshape 254.40378; OCCT Gauss 268.69, adaptive 254.1–255.7).
using Moments = std::array<double, 10>;

constexpr double kGaussX[8] = {-0.9602898564975363, -0.7966664774136267, -0.5255324099163290, -0.1834346424956498,
                               0.1834346424956498,  0.5255324099163290,  0.7966664774136267,  0.9602898564975363};
constexpr double kGaussW[8] = {0.1012285362903763, 0.2223810344533745, 0.3137066458778873, 0.3626837833783620,
                               0.3626837833783620, 0.3137066458778873, 0.2223810344533745, 0.1012285362903763};

// A face OCCT's integrators get wrong: wrapping a periodic surface more
// than once (a thread's crest). Such a solid is integrated here whole, its
// many-span flanks too (OCCT's Gauss and adaptive disagree on those).
// A face of a u-periodic surface whose u runs past the surface's own period.
bool past_period(const TopoDS_Face& f)
{
  TopLoc_Location                 l;
  const occ::handle<Geom_Surface> s = BRep_Tool::Surface(f, l);
  if (s.IsNull() || !s->IsUPeriodic())
    return false;
  double u0, u1, v0, v1, s0, s1, t0, t1;
  BRepTools::UVBounds(f, u0, u1, v0, v1);
  s->Bounds(s0, s1, t0, t1);
  const double eps = 1e-9 * s->UPeriod();
  return u0 < s0 - eps || u1 > s0 + s->UPeriod() + eps;
}

bool hard_to_integrate(const TopoDS_Face& f)
{
  TopLoc_Location                 l;
  const occ::handle<Geom_Surface> s = BRep_Tool::Surface(f, l);
  if (s.IsNull() || !s->IsUPeriodic())
    return false;
  double u0, u1, v0, v1;
  BRepTools::UVBounds(f, u0, u1, v0, v1);
  return u1 - u0 > 1.01 * s->UPeriod();
}

// g(u, v): the moments' integrands times the area element (volume: F·(Su×Sv)
// with div F the moment's function; area: the function times |Su×Sv|).
void integrand(const BRepAdaptor_Surface& s, double u, double v, bool volume, const gp_XYZ& o, Moments& g)
{
  gp_Pnt p;
  gp_Vec su, sv;
  s.D1(u, v, p, su, sv);
  const gp_Vec n = su.Crossed(sv);
  const double x = p.X() - o.X(), y = p.Y() - o.Y(), z = p.Z() - o.Z();
  if (volume)
  {
    g = {(x * n.X() + y * n.Y() + z * n.Z()) / 3, x * x / 2 * n.X(), y * y / 2 * n.Y(), z * z / 2 * n.Z(), x * x * x / 3 * n.X(),
         y * y * y / 3 * n.Y(), z * z * z / 3 * n.Z(), x * x * y / 2 * n.X(), y * y * z / 2 * n.Y(), z * z * x / 2 * n.Z()};
    return;
  }
  const double a = n.Magnitude();
  g              = {a, x * a, y * a, z * a, x * x * a, y * y * a, z * z * a, x * y * a, y * z * a, z * x * a};
}

// Segments of at most `step` over a length (a hair over a whole number of
// steps is that number: π / (π/8) is 8, not 9).
int segments(double length, double step)
{
  return std::max(1, (int)std::ceil(std::abs(length) / step - 1e-9));
}

// ∫ g(u, v) du over [a, b] in segments of at most `step`, split first at
// `breaks` (the surface's u knots: g is only C0 or C1 there, and a segment
// across one integrates to second order only: a NURBS sphere read back from
// Rhino, +4e-5 of its volume).
Moments inner(const BRepAdaptor_Surface& s, double a, double b, double v, double step, bool volume, const gp_XYZ& o,
              const std::vector<double>& breaks)
{
  Moments             out{};
  std::vector<double> pts{a};
  for (double k : breaks)
    if (k > std::min(a, b) + 1e-12 && k < std::max(a, b) - 1e-12)
      pts.push_back(k);
  pts.push_back(b);
  std::sort(pts.begin() + 1, pts.end() - 1);
  if (b < a)
    std::reverse(pts.begin() + 1, pts.end() - 1);
  for (size_t piece = 0; piece + 1 < pts.size(); ++piece)
  {
    const double pa = pts[piece], pb = pts[piece + 1];
    const int    n  = segments(pb - pa, step);
    for (int k = 0; k < n; ++k)
    {
      const double s0 = pa + (pb - pa) * k / n, h = (pb - pa) / n;
      for (int i = 0; i < 8; ++i)
      {
        Moments g;
        integrand(s, s0 + h * (kGaussX[i] + 1) / 2, v, volume, o, g);
        for (int j = 0; j < 10; ++j)
          out[(size_t)j] += g[(size_t)j] * kGaussW[i] * h / 2;
      }
    }
  }
  return out;
}

// `inner` on a B-spline surface of many u spans from one start, at the same points and with the same sums: a row's
// poles (v fixed) are reduced once and each span's basis functions are kept, where the surface's own evaluation starts
// anew at every span (c2-hunting-knife's lofts: 0.9 s of volumes).
class SpanRows
{
  static constexpr int kMax = 26;  // (OCCT's highest degree and one)
  using Pole = std::array<double, 4>;
  struct Direction
  {
    int                 degree = 0;
    std::vector<double> flat;  // knots, each as often as its multiplicity
    double              period = 0;

    // x's span, x brought within the period.
    int span(double& x) const
    {
      const double first = flat[(size_t)degree];
      if (period > 0)
        x -= period * std::floor((x - first) / period);
      return (int)(std::upper_bound(flat.begin() + degree, flat.end() - 1 - degree, std::max(x, first)) - flat.begin()) - 1;
    }

    // The basis functions that aren't 0 on `span` at x, and their derivatives.
    void basis(int span, double x, double* n, double* d) const
    {
      double lower[kMax], left[kMax], right[kMax];
      n[0] = lower[0] = 1;
      for (int j = 1; j <= degree; ++j)
      {
        if (j == degree)
          std::copy(n, n + j, lower);
        left[j]  = x - flat[(size_t)(span + 1 - j)];
        right[j] = flat[(size_t)(span + j)] - x;
        double saved = 0;
        for (int r = 0; r < j; ++r)
        {
          const double t = n[r] / (right[r + 1] + left[j - r]);
          n[r]           = saved + right[r + 1] * t;
          saved          = left[j - r] * t;
        }
        n[j] = saved;
      }
      for (int r = 0; r <= degree; ++r)
      {
        double v = 0;
        if (r > 0)
          v += lower[r - 1] / (flat[(size_t)(span + r)] - flat[(size_t)(span + r - degree)]);
        if (r < degree)
          v -= lower[r] / (flat[(size_t)(span + r + 1)] - flat[(size_t)(span + r + 1 - degree)]);
        d[r] = v * degree;
      }
    }
  };
  struct Piece
  {
    double              to = 0;
    int                 span = 0;
    std::vector<double> weights, values;  // per 8 points: their weights; each basis function at them, then its derivative
  };
  Direction           u_, v_;
  int                 rows_ = 0;
  std::vector<Pole>   poles_;  // (x, y, z times the weight, the weight), the v poles of each u pole in a row
  double              start_, step_;
  std::vector<Piece>  pieces_;  // from start_, knot to knot
  std::vector<Pole>   at_, dv_;
  std::vector<double> filled_;
  Piece               last_;
  bool                rational_ = false;
  double              sums_[10][8];

  void fill(Piece& piece, double a, double b) const
  {
    piece.to    = b;
    double mid  = (a + b) / 2;
    const double was = mid;
    piece.span  = u_.span(mid);
    const double shift = mid - was;
    const int    n = segments(b - a, step_), k1 = u_.degree + 1;
    piece.weights.resize((size_t)(8 * n));
    piece.values.resize((size_t)(16 * n * k1));
    double values[2 * kMax];
    for (int k = 0; k < n; ++k)
    {
      const double s0 = a + (b - a) * k / n, h = (b - a) / n;
      for (int i = 0; i < 8; ++i)
      {
        piece.weights[(size_t)(8 * k + i)] = kGaussW[i] * h / 2;
        u_.basis(piece.span, s0 + h * (kGaussX[i] + 1) / 2 + shift, values, values + k1);
        for (int r = 0; r < 2 * k1; ++r)
          piece.values[(size_t)(8 * (2 * k1 * k + r) + i)] = values[r];
      }
    }
  }

  void add(const Piece& piece, const double* nv, const double* dv, int vspan, bool volume, const gp_XYZ& o)
  {
    const int k1 = u_.degree + 1, q1 = v_.degree + 1, first = piece.span - u_.degree;
    for (int i = first; i < first + k1; ++i)
    {
      if (filled_[(size_t)i] != 0)
        continue;
      filled_[(size_t)i] = 1;
      Pole         p{}, d{};
      const Pole*  row = &poles_[(size_t)(i * rows_ + vspan - v_.degree)];
      for (int j = 0; j < q1; ++j)
        for (size_t c = 0; c < 4; ++c)
        {
          p[c] += row[j][c] * nv[j];
          d[c] += row[j][c] * dv[j];
        }
      at_[(size_t)i] = p;
      dv_[(size_t)i] = d;
    }
    for (size_t at = 0; at < piece.weights.size(); at += 8)
    {
      // The point, its derivatives along u and v, each (x, y, z, weight), at 8 points side by side.
      double        p[4][8]{}, su[4][8]{}, sv[4][8]{};
      const double* n = &piece.values[at * (size_t)(2 * k1)];
      for (int r = 0; r < k1; ++r)
      {
        const Pole &  a = at_[(size_t)(first + r)], &b = dv_[(size_t)(first + r)];
        const double *f = n + 8 * r, *d = n + 8 * (k1 + r);
        for (size_t c = 0; c < (rational_ ? 4u : 3u); ++c)
          for (int i = 0; i < 8; ++i)
          {
            p[c][i] += a[c] * f[i];
            su[c][i] += a[c] * d[i];
            sv[c][i] += b[c] * f[i];
          }
      }
      if (rational_)
        for (int c = 0; c < 3; ++c)
          for (int i = 0; i < 8; ++i)
          {
            const double w = 1 / p[3][i];
            p[c][i] *= w;
            su[c][i] = (su[c][i] - p[c][i] * su[3][i]) * w;
            sv[c][i] = (sv[c][i] - p[c][i] * sv[3][i]) * w;
          }
      const double* w = &piece.weights[at];
      for (int i = 0; i < 8; ++i)
      {
        // (`integrand`'s formulas.)
        const double x = p[0][i] - o.X(), y = p[1][i] - o.Y(), z = p[2][i] - o.Z();
        const double nx = (su[1][i] * sv[2][i] - su[2][i] * sv[1][i]) * w[i], ny = (su[2][i] * sv[0][i] - su[0][i] * sv[2][i]) * w[i],
                     nz = (su[0][i] * sv[1][i] - su[1][i] * sv[0][i]) * w[i];
        const double a = volume ? 0 : std::sqrt(nx * nx + ny * ny + nz * nz);
        sums_[0][i] += volume ? (x * nx + y * ny + z * nz) / 3 : a;
        sums_[1][i] += x * (volume ? x / 2 * nx : a);
        sums_[2][i] += y * (volume ? y / 2 * ny : a);
        sums_[3][i] += z * (volume ? z / 2 * nz : a);
        sums_[4][i] += x * x * (volume ? x / 3 * nx : a);
        sums_[5][i] += y * y * (volume ? y / 3 * ny : a);
        sums_[6][i] += z * z * (volume ? z / 3 * nz : a);
        sums_[7][i] += x * y * (volume ? x / 2 * nx : a);
        sums_[8][i] += y * z * (volume ? y / 2 * ny : a);
        sums_[9][i] += z * x * (volume ? z / 2 * nz : a);
      }
    }
  }

public:
  // Along u from `start` to `end`, cut at `breaks` and into steps of at most `step`.
  SpanRows(const occ::handle<Geom_BSplineSurface>& surface, double start, double end, double step, const std::vector<double>& breaks)
      : start_(start), step_(step)
  {
    occ::handle<Geom_BSplineSurface> b = occ::down_cast<Geom_BSplineSurface>(surface->Copy());
    u_.period = b->IsUPeriodic() ? b->UPeriod() : 0;
    v_.period = b->IsVPeriodic() ? b->VPeriod() : 0;
    b->SetUNotPeriodic();
    b->SetVNotPeriodic();
    u_.degree = b->UDegree();
    v_.degree = b->VDegree();
    u_.flat.assign(b->UKnotSequence().begin(), b->UKnotSequence().end());
    v_.flat.assign(b->VKnotSequence().begin(), b->VKnotSequence().end());
    rows_ = b->NbVPoles();
    rational_ = b->IsURational() || b->IsVRational();
    for (int i = 1; i <= b->NbUPoles(); ++i)
      for (int j = 1; j <= rows_; ++j)
      {
        const gp_Pnt p = b->Pole(i, j);
        const double w = b->Weight(i, j);
        poles_.push_back({p.X() * w, p.Y() * w, p.Z() * w, w});
      }
    at_.resize((size_t)b->NbUPoles());
    dv_.resize((size_t)b->NbUPoles());
    filled_.resize((size_t)b->NbUPoles());
    std::vector<double> cuts;
    for (double k : breaks)
      if (k > start + 1e-12 && k < end)
        cuts.push_back(k);
    std::sort(cuts.begin(), cuts.end());
    double from = start;
    for (double k : cuts)
    {
      if (k <= from)
        continue;
      fill(pieces_.emplace_back(), from, k);
      from = k;
    }
  }

  // ∫ g(u, v) du from the start to `to` (not before it).
  Moments to(double to, double v, bool volume, const gp_XYZ& o)
  {
    double    nv[kMax], dv[kMax];
    const int vspan = v_.span(v);
    v_.basis(vspan, v, nv, dv);
    std::fill(filled_.begin(), filled_.end(), 0);
    std::fill(&sums_[0][0], &sums_[0][0] + 80, 0.0);
    double from = start_;
    for (const Piece& piece : pieces_)
    {
      if (piece.to >= to - 1e-12)
        break;
      add(piece, nv, dv, vspan, volume, o);
      from = piece.to;
    }
    fill(last_, from, to);
    add(last_, nv, dv, vspan, volume, o);
    Moments out{};
    for (size_t j = 0; j < 10; ++j)
      out[j] = std::accumulate(sums_[j], sums_[j] + 8, 0.0);
    return out;
  }
};

// ∫ g(u, v) dv over [a, b] at `u`, as inner along u.
Moments inner_v(const BRepAdaptor_Surface& s, double a, double b, double u, double step, bool volume, const gp_XYZ& o,
                const std::vector<double>& breaks)
{
  Moments             out{};
  std::vector<double> pts{a};
  for (double k : breaks)
    if (k > std::min(a, b) + 1e-12 && k < std::max(a, b) - 1e-12)
      pts.push_back(k);
  pts.push_back(b);
  std::sort(pts.begin() + 1, pts.end() - 1);
  if (b < a)
    std::reverse(pts.begin() + 1, pts.end() - 1);
  for (size_t piece = 0; piece + 1 < pts.size(); ++piece)
  {
    const double pa = pts[piece], pb = pts[piece + 1];
    const int    n  = segments(pb - pa, step);
    for (int k = 0; k < n; ++k)
    {
      const double s0 = pa + (pb - pa) * k / n, h = (pb - pa) / n;
      for (int i = 0; i < 8; ++i)
      {
        Moments g;
        integrand(s, u, s0 + h * (kGaussX[i] + 1) / 2, volume, o, g);
        for (int j = 0; j < 10; ++j)
          out[(size_t)j] += g[(size_t)j] * kGaussW[i] * h / 2;
      }
    }
  }
  return out;
}

// The surface's parameter values where it's less than C2 along u (`along_u`)
// or v (B-spline knots, a sweep's section knots), repeated a period either
// side on a periodic surface.
// The knots of the B-spline curve an extrusion (along u) or revolution (along v) sweeps: none where it isn't one.
std::vector<double> swept_knots(const BRepAdaptor_Surface& s, bool along_u)
{
  std::vector<double> out;
  const GeomAbs_SurfaceType k = s.GetType();
  if (!((k == GeomAbs_SurfaceOfExtrusion && along_u) || (k == GeomAbs_SurfaceOfRevolution && !along_u)))
    return out;
  const occ::handle<Adaptor3d_Curve> c = s.BasisCurve();
  if (c.IsNull() || c->GetType() != GeomAbs_BSplineCurve)
    return out;
  const occ::handle<Geom_BSplineCurve> b = c->BSpline();
  for (int i = 1; i <= b->NbKnots(); ++i)
    out.push_back(b->Knot(i));
  return out;
}

// A B-spline surface's own knots along u or v (empty on any other surface).
std::vector<double> bspline_knots(const BRepAdaptor_Surface& s, bool along_u)
{
  std::vector<double> out;
  if (s.GetType() != GeomAbs_BSplineSurface)
    return out;
  const occ::handle<Geom_BSplineSurface> b = s.BSpline();
  for (int i = 1; i <= (along_u ? b->NbUKnots() : b->NbVKnots()); ++i)
    out.push_back(along_u ? b->UKnot(i) : b->VKnot(i));
  return out;
}

std::vector<double> surface_breaks(const BRepAdaptor_Surface& s, bool along_u)
{
  // (A swept B-spline's every knot: an interpolated cubic is C2 at all of them, no C2 breaks, and the integral ran
  // across 88 spans in 16 steps: the prism of a Shell wall's offset curve 8e-5 short in volume, the impeller's inlet.)
  if (std::vector<double> kn = swept_knots(s, along_u); kn.size() > 2)
    return kn;
  std::vector<double> out, t = bspline_knots(s, along_u);
  if (t.empty())
  {
    const int n = along_u ? s.NbUIntervals(GeomAbs_C2) : s.NbVIntervals(GeomAbs_C2);
    if (n <= 1)
      return out;
    NCollection_Array1<double> c2(1, n + 1);
    if (along_u)
      s.UIntervals(c2, GeomAbs_C2);
    else
      s.VIntervals(c2, GeomAbs_C2);
    t.assign(c2.begin(), c2.end());
  }
  if (t.size() <= 2)
    return out;
  const bool   per    = along_u ? s.IsUPeriodic() : s.IsVPeriodic();
  const double period = per ? (along_u ? s.UPeriod() : s.VPeriod()) : 0;
  for (double x : t)
    for (int k = per ? -1 : 0; k <= (per ? 1 : 0); ++k)
      out.push_back(x + k * period);
  return out;
}

// Gaps in a face's boundary: where an edge's pcurve ends away from where
// the next edge's starts (a tolerant vertex of an import: g50's shell, 0.02
// mm). Parasolid closes them with straight (u, v) segments, so face areas
// and volumes count the sliver between; OCCT's integrators skip them and
// get a result that depends on where u is measured from (F18 of g50:
// -0.0617 mm², live 82.8478429). Each gap: from the end (u, v) of one edge
// to the start of the next, in the face's forward orientation. Gaps that
// are no gap in space (ends a period apart) are not counted.
std::vector<std::pair<gp_Pnt2d, gp_Pnt2d>> uv_gaps(const TopoDS_Face& face)
{
  std::vector<std::pair<gp_Pnt2d, gp_Pnt2d>> out;
  const TopoDS_Face f = TopoDS::Face(face.Oriented(TopAbs_FORWARD));
  TopLoc_Location   loc;
  const occ::handle<Geom_Surface> S = BRep_Tool::Surface(f, loc);
  if (S.IsNull())
    return out;
  const double uper = S->IsUPeriodic() ? S->UPeriod() : 0, vper = S->IsVPeriodic() ? S->VPeriod() : 0;
  for (TopExp_Explorer w(f, TopAbs_WIRE); w.More(); w.Next())
  {
    std::vector<std::pair<gp_Pnt2d, gp_Pnt2d>> ends;
    for (BRepTools_WireExplorer we(TopoDS::Wire(w.Current()), f); we.More(); we.Next())
    {
      const TopoDS_Edge& e = we.Current();
      double             a, b;
      const occ::handle<Geom2d_Curve> c = BRep_Tool::CurveOnSurface(e, f, a, b);
      if (c.IsNull())
        return {};
      if (e.Orientation() == TopAbs_REVERSED)
        std::swap(a, b);
      ends.emplace_back(c->Value(a), c->Value(b));
    }
    for (size_t i = 0; i < ends.size() && ends.size() > 1; ++i)
    {
      const gp_Pnt2d p = ends[i].second, q = ends[(i + 1) % ends.size()].first;
      const double   du = std::abs(q.X() - p.X()), dv = std::abs(q.Y() - p.Y());
      if ((uper > 0 && du > uper / 4) || (vper > 0 && dv > vper / 4))
        continue;
      const double gap = S->Value(p.X(), p.Y()).Distance(S->Value(q.X(), q.Y()));
      if (gap > 1e-9 && gap < 1e-3)
        out.emplace_back(p, q);
    }
  }
  return out;
}

// A cylinder's or cone's face: the gaps between its curves' ends as `face_moments` closes them along its axis, each
// end's u a whole number of turns from the other's taken off (H repeats over a turn), those under 1e-9 m too (a
// pattern cut's cone faces 2e-8 rad apart at two corners read 7e-8 of their volume over). False when one is no small
// gap: an open wire (a sheet metal hem's half-turn cylinder face, its far edge missing, read 0 for -30.6 mm³).
bool turn_gaps(const TopoDS_Face& face, std::vector<std::pair<gp_Pnt2d, gp_Pnt2d>>& out)
{
  const TopoDS_Face f = TopoDS::Face(face.Oriented(TopAbs_FORWARD));
  TopLoc_Location   loc;
  const occ::handle<Geom_Surface> S = BRep_Tool::Surface(f, loc);
  if (S.IsNull() || !S->IsUPeriodic())
    return false;
  const double uper = S->UPeriod();
  for (TopExp_Explorer w(f, TopAbs_WIRE); w.More(); w.Next())
  {
    std::vector<std::pair<gp_Pnt2d, gp_Pnt2d>> ends;
    for (BRepTools_WireExplorer we(TopoDS::Wire(w.Current()), f); we.More(); we.Next())
    {
      const TopoDS_Edge& e = we.Current();
      double             a, b;
      const occ::handle<Geom2d_Curve> c = BRep_Tool::CurveOnSurface(e, f, a, b);
      if (c.IsNull())
        return false;
      if (e.Orientation() == TopAbs_REVERSED)
        std::swap(a, b);
      ends.emplace_back(c->Value(a), c->Value(b));
    }
    for (size_t i = 0; i < ends.size(); ++i)
    {
      const gp_Pnt2d p = ends[i].second;
      gp_Pnt2d       q = ends[(i + 1) % ends.size()].first;
      q.SetX(q.X() - std::round((q.X() - p.X()) / uper) * uper);
      if (std::abs(q.X() - p.X()) > uper / 4 || S->Value(p.X(), p.Y()).Distance(S->Value(q.X(), q.Y())) >= 1e-3)
        return false;
      if (q.X() != p.X())
        out.emplace_back(p, q);
    }
  }
  return true;
}

// The face's moments by Green's formula: ∬ g du dv = ∮ G dv, G(u, v) = ∫ g du
// from the face's lowest u (on a u-periodic surface whole periods once, then
// the remainder). Segments: a sixteenth of a period, or half a knot span.
double props_eps(double eps)
{
  return t_props_coarse ? eps * 1e3 : eps;
}

// Whether forward face `f` is bounded by its parameter box [u0, u1] × [v0, v1] alone: one wire, every edge's curve on
// the face running along one of the box's sides (a B-spline patch as a STEP or IGES writer, a loft or a sweep leaves
// it), no gaps.
bool bounded_by_its_box(const TopoDS_Face& f, double u0, double u1, double v0, double v1)
{
  int wires = 0;
  for (TopExp_Explorer w(f, TopAbs_WIRE); w.More(); w.Next())
    ++wires;
  if (wires != 1)
    return false;
  const double eu = 1e-6 * std::abs(u1 - u0), ev = 1e-6 * std::abs(v1 - v0);
  for (TopExp_Explorer ee(f, TopAbs_EDGE); ee.More(); ee.Next())
  {
    double                          a, b;
    const occ::handle<Geom2d_Curve> c = BRep_Tool::CurveOnSurface(TopoDS::Edge(ee.Current()), f, a, b);
    if (c.IsNull())
      return false;
    bool on[4] = {true, true, true, true};
    for (int k = 0; k <= 4; ++k)
    {
      const gp_Pnt2d q = c->Value(a + (b - a) * k / 4);
      on[0] = on[0] && std::abs(q.X() - u0) < eu, on[1] = on[1] && std::abs(q.X() - u1) < eu;
      on[2] = on[2] && std::abs(q.Y() - v0) < ev, on[3] = on[3] && std::abs(q.Y() - v1) < ev;
    }
    if (!on[0] && !on[1] && !on[2] && !on[3])
      return false;
  }
  return uv_gaps(f).empty();
}

// [a, b] cut at the knots inside it and into pieces of at most `step`.
std::vector<double> pieces(double a, double b, const std::vector<double>& knots, double step)
{
  std::vector<double> cuts{a};
  for (double k : knots)
    if (k > a + 1e-12 * std::max(1.0, std::abs(b - a)) && k < b - 1e-12 * std::max(1.0, std::abs(b - a)))
      cuts.push_back(k);
  cuts.push_back(b);
  std::sort(cuts.begin(), cuts.end());
  cuts.erase(std::unique(cuts.begin(), cuts.end()), cuts.end());
  std::vector<double> out{a};
  for (size_t i = 0; i + 1 < cuts.size(); ++i)
  {
    const int n = segments(cuts[i + 1] - cuts[i], step);
    for (int k = 1; k <= n; ++k)
      out.push_back(cuts[i] + (cuts[i + 1] - cuts[i]) * k / n);
  }
  return out;
}

Moments face_moments(const TopoDS_Face& face, bool volume, const gp_XYZ& o = gp_XYZ())
{
  const TopoDS_Face   f = TopoDS::Face(face.Oriented(TopAbs_FORWARD));
  BRepAdaptor_Surface s(f, false);
  double              u0, u1, v0, v1;
  BRepTools::UVBounds(f, u0, u1, v0, v1);
  const bool   uper = s.IsUPeriodic(), vper = s.IsVPeriodic();
  const double period = uper ? s.UPeriod() : 0;
  const auto   step   = [](bool per, double p, int spans, double lo, double hi) {
    if (per)
      return p / 16;
    return std::max(hi - lo, 1e-300) / (2 * std::max(1, spans));
  };
  const int    nus = s.GetType() == GeomAbs_BSplineSurface ? s.NbUIntervals(GeomAbs_C2) : std::max(4, (int)swept_knots(s, true).size() - 1);
  const int    nvs = s.GetType() == GeomAbs_BSplineSurface ? s.NbVIntervals(GeomAbs_C2) : std::max(4, (int)swept_knots(s, false).size() - 1);
  const double ustep = step(uper, period, nus, s.FirstUParameter(), s.LastUParameter());
  const double vstep = step(vper, vper ? s.VPeriod() : 0, nvs, s.FirstVParameter(), s.LastVParameter());
  const double coarse = t_props_coarse ? 2.0 : 1.0;
  const double ust    = coarse * std::min(ustep, std::max(u1 - u0, 1e-300) / 4) / 2; // halved: converged to 1e-7 relative on a threaded screw
  const double vst    = coarse * std::min(vstep, std::max(v1 - v0, 1e-300) / 4) / 2;
  const std::vector<double> ubreaks = surface_breaks(s, true), vbreaks = surface_breaks(s, false);
  std::unique_ptr<SpanRows> rows;
  if (s.GetType() == GeomAbs_BSplineSurface && ubreaks.size() > 2)
    rows = std::make_unique<SpanRows>(s.BSpline(), u0, uper ? u0 + period : u1, ust, ubreaks);
  const auto along = [&](double to, double v) {
    return rows && to > u0 ? rows->to(to, v, volume, o) : inner(s, u0, to, v, ust, volume, o, ubreaks);
  };
  const auto G = [&](double u, double v) {
    const double turns = uper ? std::floor((u - u0) / period) : 0;
    Moments      out   = along(u - turns * period, v);
    if (turns != 0)
    {
      const Moments full = along(u0 + period, v);
      for (int j = 0; j < 10; ++j)
        out[(size_t)j] += turns * full[(size_t)j];
    }
    return out;
  };
  // A B-surface bounded by its parameter box (not periodic): the double integral over the box, split at every knot
  // both ways (the integrand is smooth within a span), 4 or 8 points a piece. Exact to the knots where Green's line
  // integral runs 8 points across many (live.igs' cf-spur-gear flanks: 45 C2 knots, 0.4 % short), and fewer
  // evaluations.
  if ((s.GetType() == GeomAbs_BSplineSurface || s.GetType() == GeomAbs_BezierSurface) && !uper && !vper && bounded_by_its_box(f, u0, u1, v0, v1))
  {
    std::vector<double> uk, vk;
    if (s.GetType() == GeomAbs_BSplineSurface)
    {
      const occ::handle<Geom_BSplineSurface> b = s.BSpline();
      for (int i = 1; i <= b->NbUKnots(); ++i)
        uk.push_back(b->UKnot(i));
      for (int i = 1; i <= b->NbVKnots(); ++i)
        vk.push_back(b->VKnot(i));
    }
    constexpr double kX4[4] = {-0.8611363115940526, -0.3399810435848563, 0.3399810435848563, 0.8611363115940526};
    constexpr double kW4[4] = {0.3478548451374538, 0.6521451548625461, 0.6521451548625461, 0.3478548451374538};
    // (4 points a piece for a polynomial of degree 3 or less, as most spans are; 8 for higher degrees and rational
    // surfaces: cf-hose-routing's degree-12 walls, cf-wave-spring's rational sweep.)
    const bool   rational = s.GetType() == GeomAbs_BSplineSurface && (s.IsURational() || s.IsVRational());
    const bool   fine_u = rational || s.UDegree() > 3, fine_v = rational || s.VDegree() > 3;
    const int    nu = fine_u ? 8 : 4, nv = fine_v ? 8 : 4;
    const double* xu = fine_u ? kGaussX : kX4;
    const double* wu = fine_u ? kGaussW : kW4;
    const double* xv = fine_v ? kGaussX : kX4;
    const double* wv = fine_v ? kGaussW : kW4;
    const std::vector<double> us = pieces(u0, u1, uk, ust), vs = pieces(v0, v1, vk, vst);
    Moments box{};
    for (size_t i = 0; i + 1 < us.size(); ++i)
      for (size_t j = 0; j + 1 < vs.size(); ++j)
      {
        const double hu = us[i + 1] - us[i], hv = vs[j + 1] - vs[j];
        for (int a = 0; a < nu; ++a)
          for (int b = 0; b < nv; ++b)
          {
            Moments g;
            integrand(s, us[i] + hu * (xu[a] + 1) / 2, vs[j] + hv * (xv[b] + 1) / 2, volume, o, g);
            for (int m = 0; m < 10; ++m)
              box[(size_t)m] += g[(size_t)m] * wu[a] * wv[b] * hu * hv / 4;
          }
      }
    if (volume && face.Orientation() == TopAbs_REVERSED)
      for (double& m : box)
        m = -m;
    if (!volume && box[0] < 0)
      for (double& m : box)
        m = -m;
    return box;
  }
  // A cylinder's or cone's face: ∬ g du dv = -∮ H du, H(u, v) = ∫ g dv from the face's lowest v, a polynomial along the
  // axis: 8 points a point of the boundary, not the arc round it (a thread's crest going round 7 times: whole turns).
  std::vector<std::pair<gp_Pnt2d, gp_Pnt2d>> vgaps;
  const bool along_v = uper && !vper && (s.GetType() == GeomAbs_Cylinder || s.GetType() == GeomAbs_Cone) &&
                       uv_gaps(f).empty() && turn_gaps(f, vgaps);
  Moments total{};
  for (TopExp_Explorer ee(f, TopAbs_EDGE); ee.More(); ee.Next())
  {
    const TopoDS_Edge& e = TopoDS::Edge(ee.Current());
    // Only the boundary counts: an internal edge (a union along a tangent
    // cylinder leaves one in the face; DIN 985 M48's hex flats) bounds
    // nothing and would add its line integral once (-0.2165 mm² a flat).
    if (e.Orientation() == TopAbs_INTERNAL || e.Orientation() == TopAbs_EXTERNAL)
      continue;
    double             a, b;
    const occ::handle<Geom2d_Curve> c = BRep_Tool::CurveOnSurface(e, f, a, b);
    if (c.IsNull())
      continue;
    if (e.Orientation() == TopAbs_REVERSED)
      std::swap(a, b);
    // Pieces between the pcurve's knots (its parameterization may be very
    // uneven), each cut into segments short in both u and v (sampled: an edge
    // may wind and come back).
    std::vector<double> cuts{std::min(a, b), std::max(a, b)};
    {
      occ::handle<Geom2d_Curve> basis = c;
      while (auto tc = occ::down_cast<Geom2d_TrimmedCurve>(basis))
        basis = tc->BasisCurve();
      if (auto bs = occ::down_cast<Geom2d_BSplineCurve>(basis))
        for (int k = 1; k <= bs->NbKnots(); ++k)
          if (bs->Knot(k) > cuts[0] && bs->Knot(k) < cuts[1])
            cuts.push_back(bs->Knot(k));
      // Where the pcurve crosses the surface's knots: the integrand of the
      // boundary integral is only C0 or C1 across them.
      const double lo = cuts[0], hi = cuts[1];
      const int    ns = 64;
      for (int k = 0; k < ns; ++k)
      {
        const double ta = lo + (hi - lo) * k / ns, tb = lo + (hi - lo) * (k + 1) / ns;
        const gp_Pnt2d pa = c->Value(ta), pb = c->Value(tb);
        for (int axis = 0; axis < 2; ++axis)
          for (double kv : axis ? vbreaks : ubreaks)
          {
            const double fa = (axis ? pa.Y() : pa.X()) - kv, fb = (axis ? pb.Y() : pb.X()) - kv;
            if (!(fa * fb < 0))
              continue;
            double x = ta, y = tb, fx = fa;
            for (int it = 0; it < 60; ++it)
            {
              const double m  = (x + y) / 2;
              const double fm = (axis ? c->Value(m).Y() : c->Value(m).X()) - kv;
              if ((fm < 0) == (fx < 0))
              {
                x  = m;
                fx = fm;
              }
              else
                y = m;
            }
            cuts.push_back((x + y) / 2);
          }
      }
      std::sort(cuts.begin(), cuts.end());
      cuts.erase(std::unique(cuts.begin(), cuts.end(), [&](double p, double q) { return q - p <= 1e-12 * std::max(1.0, hi - lo); }), cuts.end());
      if (b < a)
        std::reverse(cuts.begin(), cuts.end());
    }
    for (size_t piece = 0; piece + 1 < cuts.size(); ++piece)
    {
      const double p0 = cuts[piece], p1 = cuts[piece + 1];
      double       du = 0, dv = 0;
      for (int k = 0; k < 16; ++k)
      {
        const gp_Pnt2d p = c->Value(p0 + (p1 - p0) * k / 16), q = c->Value(p0 + (p1 - p0) * (k + 1) / 16);
        du += std::abs(q.X() - p.X());
        dv += std::abs(q.Y() - p.Y());
      }
      const int n = std::min(20000, segments(2 * (du / ust + dv / vst), 1.0));
      for (int k = 0; k < n; ++k)
      {
        const double t0 = p0 + (p1 - p0) * k / n, h = (p1 - p0) / n;
        for (int i = 0; i < 8; ++i)
        {
          gp_Pnt2d     q;
          gp_Vec2d     d;
          const double t = t0 + h * (kGaussX[i] + 1) / 2;
          c->D1(t, q, d);
          if (along_v)
          {
            if (d.X() == 0)
              continue;
            // (One segment: along the axis the integrand is a polynomial of degree 4 at most, which 8 points take exactly.)
            const Moments g = inner_v(s, v0, q.Y(), q.X(), std::numeric_limits<double>::infinity(), volume, o, vbreaks);
            for (int j = 0; j < 10; ++j)
              total[(size_t)j] -= g[(size_t)j] * d.X() * kGaussW[i] * h / 2;
            continue;
          }
          // (Nothing along a u-isoline: its G would cost a whole inner integral for a zero term.)
          if (d.Y() == 0)
            continue;
          const Moments g = G(q.X(), q.Y());
          for (int j = 0; j < 10; ++j)
            total[(size_t)j] += g[(size_t)j] * d.Y() * kGaussW[i] * h / 2;
        }
      }
    }
  }
  // Along v every gap closed: H is far from 0 away from v0.
  for (const auto& [p, q] : vgaps)
    for (int i = 0; i < 8; ++i)
    {
      const double  t = (kGaussX[i] + 1) / 2;
      const Moments g = inner_v(s, v0, p.Y() + (q.Y() - p.Y()) * t, p.X() + (q.X() - p.X()) * t,
                                std::numeric_limits<double>::infinity(), volume, o, vbreaks);
      for (int j = 0; j < 10; ++j)
        total[(size_t)j] -= g[(size_t)j] * (q.X() - p.X()) * kGaussW[i] / 2;
    }
  // The boundary's gaps, closed with straight (u, v) segments.
  for (const auto& [p, q] : uv_gaps(f))
    for (int i = 0; i < 8 && q.Y() != p.Y(); ++i)
    {
      const double  t = (kGaussX[i] + 1) / 2;
      const Moments g = G(p.X() + (q.X() - p.X()) * t, p.Y() + (q.Y() - p.Y()) * t);
      for (int j = 0; j < 10; ++j)
        total[(size_t)j] += g[(size_t)j] * (q.Y() - p.Y()) * kGaussW[i] / 2;
    }
  if (volume && face.Orientation() == TopAbs_REVERSED)
    for (double& m : total)
      m = -m;
  if (!volume && total[0] < 0) // the area is positive whatever the loops' direction
    for (double& m : total)
      m = -m;
  return total;
}

// `work(i)` for each of `n` faces, on OCCT's pool from 64 `slow` ones (a knurl's 10k B-spline faces). In batches: a loop keeps
// the threads it found free at its start, and a part's volume and area are measured at once. A cancelled
// regeneration's: the faces left skipped, then stopped (seconds on a knurl's).
void for_each_face(size_t n, size_t slow, const std::function<void(size_t)>& work)
{
  constexpr size_t         batch  = 256;
  const std::atomic<bool>* cancel = thread_cancel_flag();
  const auto stop   = [&] { return cancel != nullptr && cancel->load(std::memory_order_relaxed); };
  const bool coarse = t_props_coarse; // (the caller's; each of the pool's threads has its own)
  for (size_t from = 0; from < n && !stop(); from += batch)
    OSD_Parallel::For((int)from, (int)std::min(n, from + batch), [&](int i) {
      if (stop())
        return;
      const bool before = t_props_coarse;
      t_props_coarse    = coarse;
      try
      {
        work((size_t)i);
      }
      catch (...)
      {
        t_props_coarse = before;
        throw;
      }
      t_props_coarse = before;
    }, slow < 64);
  if (stop())
    fail_op("cancelled");
}

// What a face's integral reads: its surface, its edges, their curves on it and in space, and the curves' ranges. A
// builder that changes a face in place (UpdateFace, UpdateEdge) puts other ones there; one that changes the surface
// itself moves its frame or bounds, or swaps what it's swept or offset from.
struct FaceGeometry
{
  std::vector<occ::handle<Standard_Transient>> curves; // the surface first
  std::vector<TopoDS_Shape>                    edges;
  std::vector<double>                          numbers;

  explicit FaceGeometry(const TopoDS_Face& f)
  {
    TopLoc_Location at;
    curves.push_back(BRep_Tool::Surface(f, at));
    note(at.Transformation());
    note_made_from(occ::down_cast<Geom_Surface>(curves.front()));
    numbers.push_back(BRep_Tool::NaturalRestriction(f));
    for (TopExp_Explorer x(f, TopAbs_EDGE); x.More(); x.Next())
    {
      edges.push_back(x.Current());
      const TopLoc_Location on = at.Predivided(x.Current().Location());
      for (const occ::handle<BRep_CurveRepresentation>& rep : occ::down_cast<BRep_TEdge>(x.Current().TShape())->Curves())
      {
        const occ::handle<BRep_GCurve> c = occ::down_cast<BRep_GCurve>(rep);
        if (c.IsNull())
          continue;
        if (c->IsCurve3D())
        {
          curves.push_back(c->Curve3D());
          note(c->Location().Transformation());
        }
        else if (c->IsCurveOnSurface(occ::down_cast<Geom_Surface>(curves.front()), on))
        {
          curves.push_back(c->PCurve());
          if (c->IsCurveOnClosedSurface())
            curves.push_back(c->PCurve2());
        }
        else
          continue;
        numbers.push_back(c->First());
        numbers.push_back(c->Last());
      }
    }
  }

  void note(const gp_Trsf& t)
  {
    for (int i = 1; i <= 3; ++i)
      for (int j = 1; j <= 4; ++j)
        numbers.push_back(t.Value(i, j));
  }

  void note_made_from(const occ::handle<Geom_Surface>& s)
  {
    if (s.IsNull())
      return;
    double b[4];
    s->Bounds(b[0], b[1], b[2], b[3]);
    numbers.insert(numbers.end(), b, b + 4);
    if (const auto e = occ::down_cast<Geom_ElementarySurface>(s); !e.IsNull())
    {
      gp_Trsf t;
      t.SetTransformation(e->Position());
      note(t);
    }
    else if (const auto w = occ::down_cast<Geom_SweptSurface>(s); !w.IsNull())
      curves.push_back(w->BasisCurve());
    else if (const auto o = occ::down_cast<Geom_OffsetSurface>(s); !o.IsNull())
      note_basis(o->BasisSurface());
    else if (const auto r = occ::down_cast<Geom_RectangularTrimmedSurface>(s); !r.IsNull())
      note_basis(r->BasisSurface());
  }

  void note_basis(const occ::handle<Geom_Surface>& s)
  {
    curves.push_back(s);
    note_made_from(s);
  }

  bool operator==(const FaceGeometry& b) const
  {
    return curves == b.curves && numbers == b.numbers
           && std::equal(edges.begin(), edges.end(), b.edges.begin(), b.edges.end(), [](const TopoDS_Shape& x, const TopoDS_Shape& y) { return x.IsEqual(y); });
  }
};

// Faces' volume moments kept with the centre they were taken about and what they were taken from: after a small cut
// only the faces it changed are integrated again. Faces nothing else holds any more leave with their display meshes
// (`drop_unheld_shapes`), looked for when the faces kept have doubled.
struct KeptMoments
{
  struct Kept
  {
    gp_XYZ       o;
    FaceGeometry of;
    Moments      m;
  };
  static constexpr int most = 50000;
  std::mutex lock;
  NCollection_DataMap<TopoDS_Shape, Kept> faces;
  int after = 0; // faces left by the last drop

  bool crowded(int more)
  {
    const std::lock_guard<std::mutex> locked(lock);
    return faces.Extent() + more > std::min<int>(most, std::max(256, 2 * after));
  }
};

KeptMoments& kept_moments()
{
  static KeptMoments kept;
  return kept;
}

thread_local uint64_t t_face_integrals = 0;

// Each face's moments, in the faces' order: summed, the same as one by one.
std::vector<Moments> each_moments(const std::vector<TopoDS_Face>& fs, bool volume, const gp_XYZ& o = gp_XYZ())
{
  std::vector<Moments> each(fs.size());
  const bool           keep = volume && !t_props_coarse && fs.size() <= (size_t)KeptMoments::most / 2;
  std::vector<size_t>  open;
  KeptMoments&         kept = kept_moments();
  std::vector<FaceGeometry> now;
  if (keep)
  {
    now.reserve(fs.size());
    for (const TopoDS_Face& f : fs)
      now.emplace_back(f);
    const std::lock_guard<std::mutex> locked(kept.lock);
    for (size_t i = 0; i < fs.size(); ++i)
      if (const KeptMoments::Kept* k = kept.faces.Seek(fs[i]); k != nullptr && k->o.X() == o.X() && k->o.Y() == o.Y() && k->o.Z() == o.Z() && k->of == now[i])
        each[i] = k->m;
      else
        open.push_back(i);
  }
  else
    for (size_t i = 0; i < fs.size(); ++i)
      open.push_back(i);
  t_face_integrals += open.size();
  for_each_face(open.size(), open.size(), [&](size_t k) { each[open[k]] = face_moments(fs[open[k]], volume, o); });
  if (keep && !open.empty())
  {
    if (kept.crowded((int)open.size()))
      drop_unheld_shapes();
    const std::lock_guard<std::mutex> locked(kept.lock);
    if (kept.faces.Extent() + (int)open.size() > KeptMoments::most)
    {
      kept.faces.Clear();
      kept.after = 0;
    }
    for (size_t i : open)
      kept.faces.Bind(fs[i], {o, std::move(now[i]), each[i]});
  }
  return each;
}

// Moments about `o` as moments about the origin.
Moments unshift(const Moments& m, const gp_XYZ& o)
{
  const double x = o.X(), y = o.Y(), z = o.Z(), v = m[0];
  return {v,
          m[1] + x * v,
          m[2] + y * v,
          m[3] + z * v,
          m[4] + 2 * x * m[1] + x * x * v,
          m[5] + 2 * y * m[2] + y * y * v,
          m[6] + 2 * z * m[3] + z * z * v,
          m[7] + x * m[2] + y * m[1] + x * y * v,
          m[8] + y * m[3] + z * m[2] + y * z * v,
          m[9] + z * m[1] + x * m[3] + z * x * v};
}

// Moments as properties (inertia about the origin, as BRepGProp keeps it).
struct MomentProps : GProp_GProps
{
  explicit MomentProps(const Moments& m) : GProp_GProps(gp::Origin())
  {
    dim     = m[0];
    g       = dim != 0 ? gp_Pnt(m[1] / dim, m[2] / dim, m[3] / dim) : gp::Origin();
    inertia = gp_Mat(gp_XYZ(m[5] + m[6], -m[7], -m[9]), gp_XYZ(-m[7], m[4] + m[6], -m[8]), gp_XYZ(-m[9], -m[8], m[4] + m[5]));
  }
};

// The shape's faces split into those OCCT integrates and those it doesn't.
bool split_wrapping(const TopoDS_Shape& s, TopoDS_Compound& rest, std::vector<TopoDS_Face>& wrapping)
{
  BRep_Builder B;
  B.MakeCompound(rest);
  for (TopExp_Explorer e(s, TopAbs_FACE); e.More(); e.Next())
  {
    const TopoDS_Face& f = TopoDS::Face(e.Current());
    if (hard_to_integrate(f) || !uv_gaps(f).empty())
      wrapping.push_back(f);
    else
      B.Add(rest, f);
  }
  return !wrapping.empty();
}

} // namespace

// Whether every face lies on a plane, cylinder, cone, sphere or torus (where
// OCCT's adaptive integrator controls its error; on B-spline surfaces and
// sweeps it can be far off: a curvature fillet's extruded B-spline section
// read +30 mm³).
static bool analytic_only(const TopoDS_Shape& s)
{
  for (TopExp_Explorer e(s, TopAbs_FACE); e.More(); e.Next())
    switch (BRepAdaptor_Surface(TopoDS::Face(e.Current()), false).GetType())
    {
      case GeomAbs_Plane:
      case GeomAbs_Cylinder:
      case GeomAbs_Cone:
      case GeomAbs_Sphere:
      case GeomAbs_Torus:
        break;
      default:
        return false;
    }
  return true;
}

double faces_volume_precise(const std::vector<TopoDS_Shape>& fs, const gp_XYZ& o)
{
  double v = 0;
  for (const TopoDS_Shape& f : fs)
    v += face_moments(TopoDS::Face(f), true, o)[0];
  return v;
}

static thread_local uint64_t t_volume_integrals = 0;
uint64_t volume_integrals() { return t_volume_integrals; }
void note_volume_integral() { ++t_volume_integrals; }
uint64_t face_integrals() { return t_face_integrals; }

std::mutex& kept_moments_mutex() { return kept_moments().lock; }

void count_kept_faces(KeyCounts& held)
{
  for (NCollection_DataMap<TopoDS_Shape, KeptMoments::Kept>::Iterator it(kept_moments().faces); it.More(); it.Next())
    ++held[it.Key().TShape().get()];
}

void count_kept_edges(KeyCounts& held)
{
  for (NCollection_DataMap<TopoDS_Shape, KeptMoments::Kept>::Iterator it(kept_moments().faces); it.More(); it.Next())
    for (const TopoDS_Shape& e : it.Value().of.edges)
      ++held[e.TShape().get()];
}

void drop_kept_moments(const DeadShapes& dead)
{
  KeptMoments&              kept = kept_moments();
  std::vector<TopoDS_Shape> gone;
  const auto                is_dead = [&](const TopoDS_Shape& s) { return dead.count(s.TShape().get()) != 0; };
  for (NCollection_DataMap<TopoDS_Shape, KeptMoments::Kept>::Iterator it(kept.faces); it.More(); it.Next())
    if (is_dead(it.Key()) || std::any_of(it.Value().of.edges.begin(), it.Value().of.edges.end(), is_dead))
      gone.push_back(it.Key());
  for (const TopoDS_Shape& f : gone)
    kept.faces.UnBind(f);
  kept.after = kept.faces.Extent();
}

size_t kept_moments_about(double x, double y, double z, double within)
{
  KeptMoments&                      kept = kept_moments();
  const std::lock_guard<std::mutex> locked(kept.lock);
  size_t                            n = 0;
  for (NCollection_DataMap<TopoDS_Shape, KeptMoments::Kept>::Iterator it(kept.faces); it.More(); it.Next())
    n += (it.Value().o - gp_XYZ(x, y, z)).Modulus() <= within;
  return n;
}

GProp_GProps volume_props(const TopoDS_Shape& s)
{
  ++t_volume_integrals;
  // A sheet's open shells and loose faces enclose nothing (OCCT's OnlyClosed), whichever integral is taken below:
  // only solids and closed shells count.
  bool open = false;
  for (TopExp_Explorer e(s, TopAbs_SHELL, TopAbs_SOLID); e.More() && !open; e.Next())
    open = !BRep_Tool::IsClosed(e.Current());
  open = open || TopExp_Explorer(s, TopAbs_FACE, TopAbs_SHELL).More();
  // (A mesh body's open pieces, its tessellation's gaps, still count: an imported PVZ's volume.)
  if (open && !has_mesh_faces(s))
  {
    BRep_Builder    b;
    TopoDS_Compound kept;
    b.MakeCompound(kept);
    for (TopExp_Explorer e(s, TopAbs_SOLID); e.More(); e.Next())
      b.Add(kept, e.Current());
    for (TopExp_Explorer e(s, TopAbs_SHELL, TopAbs_SOLID); e.More(); e.Next())
      if (BRep_Tool::IsClosed(e.Current()))
        b.Add(kept, e.Current());
    return TopoDS_Iterator(kept).More() ? volume_props(kept) : GProp_GProps();
  }
  TopoDS_Compound          rest;
  std::vector<TopoDS_Face> wrapping;
  // Faces OCCT doesn't integrate (wrapping, with gaps) or integrates loosely
  // (B-spline, extruded and other non-analytic surfaces: a conic fillet
  // +0.0013 mm³, a variable fillet -0.0165, a curvature fillet +0.030 of the
  // exact volume, live oracle F4-F6): every face by the segmented Gauss
  // integral.
  if (!has_mesh_faces(s) && (split_wrapping(s, rest, wrapping) || !analytic_only(s)))
  {
    // Every face by the same divergence field: OCCT's per-face terms use
    // other fields, so they can't be mixed with these. The field is centred
    // on the shape's box: with gaps between faces (a tolerant import) the
    // result depends on that centre, and so doesn't change when the part
    // moves.
    Bnd_Box box;
    BRepBndLib::Add(s, box);
    gp_XYZ o;
    if (!box.IsVoid())
    {
      double a0, b0, c0, a1, b1, c1;
      box.Get(a0, b0, c0, a1, b1, c1);
      o = gp_XYZ((a0 + a1) / 2, (b0 + b1) / 2, (c0 + c1) / 2);
    }
    std::vector<TopoDS_Face> fs;
    for (TopExp_Explorer e(s, TopAbs_FACE); e.More(); e.Next())
      fs.push_back(TopoDS::Face(e.Current()));
    Moments m{};
    for (const Moments& f : each_moments(fs, true, o))
      for (int j = 0; j < 10; ++j)
        m[(size_t)j] += f[(size_t)j];
    return MomentProps(unshift(m, o));
  }
  // Mesh faces: OCCT integrates their triangulation (exact for a mesh).
  GProp_GProps out;
  if (has_mesh_faces(s))
  {
    BRepGProp::VolumeProperties(s, out);
    return out;
  }
  // Analytic faces only: the adaptive integrator, whose error is controlled
  // there (a Ø6 hole through a Ø40 cylinder: plain Gauss −0.41 mm³); to
  // 1e-12 where a face's u runs past its surface's period (its 1e-7 read a
  // cylinder wall on [5.30, 11.58] 8.6e-6 off, the same wall on [2.16, 8.44]
  // right: one part, two volumes by where a unify left its seam,
  // SEAM-MOVER-UNIFY-VOLUME).
  bool past = false;
  for (TopExp_Explorer e(s, TopAbs_FACE); e.More() && !past; e.Next())
    past = past_period(TopoDS::Face(e.Current()));
  BRepGProp::VolumeProperties(s, out, props_eps(past ? 1e-12 : 1e-7), true);
  return out;
}

// For the mass properties shown (centre of mass, inertia): OCCT's adaptive
// integrator controls the error of the mass only, and at volume_props'
// 1e-7 a revolved tube's Ixy read -870 mm⁵ for 0 and its Ixx / Iyy differed
// by 1.7e-5 (qa MASS-INERTIA-APPROX); at 1e-12 they are exact to 1e-10. Not
// for every volume: 1e-12 costs ~0.85 ms more a face (1e-10 on big parts).
GProp_GProps volume_props_precise(const TopoDS_Shape& s, const GProp_GProps* made)
{
  TopoDS_Compound          rest;
  std::vector<TopoDS_Face> wrapping;
  if (has_mesh_faces(s) || split_wrapping(s, rest, wrapping) || !analytic_only(s))
    return made ? *made : volume_props(s);
  ++t_volume_integrals;
  int faces = 0;
  for (TopExp_Explorer e(s, TopAbs_FACE); e.More(); e.Next())
    ++faces;
  GProp_GProps out;
  BRepGProp::VolumeProperties(s, out, props_eps(faces <= 1000 ? 1e-12 : 1e-10), true);
  return out;
}

GProp_GProps surface_props(const TopoDS_Shape& s)
{
  GProp_GProps out;
  if (has_mesh_faces(s))
  {
    BRepGProp::SurfaceProperties(s, out); // the triangulation's area
    return out;
  }
  TopoDS_Compound          rest;
  std::vector<TopoDS_Face> wrapping;
  split_wrapping(s, rest, wrapping);
  // OCCT's adaptive integrator controls its error on analytic faces only: on
  // extruded B-spline sections it is far off (a conic fillet, rho 0.7:
  // -0.235 mm² of 8747.53; a curvature fillet: -0.915 mm²; live's bounds are
  // ±0.2). Those faces take the segmented Gauss integral too.
  TopoDS_Compound analytic;
  BRep_Builder    B;
  B.MakeCompound(analytic);
  for (TopoDS_Iterator it(rest); it.More(); it.Next())
    if (analytic_only(it.Value()))
      B.Add(analytic, it.Value());
    else
      wrapping.push_back(TopoDS::Face(it.Value()));
  out = GProp_GProps(gp::Origin());
  if (analytic.NbChildren())
    BRepGProp::SurfaceProperties(analytic, out, props_eps(1e-7), true);
  for (const Moments& m : each_moments(wrapping, false))
    out.Add(MomentProps(m));
  return out;
}

// A face's area where its surface's area element is a function of one parameter alone: g(v) du dv on a surface turned
// about an axis by u (a plane, cylinder, cone, sphere, torus, surface of revolution, or an offset of one), h(u) du dv
// on an extrusion (or an offset of one). By Green's theorem the area is then the integral of u g(v) dv (-v h(u) du)
// round its boundary, along its curves on the face: g read off the surface at the face's first u (OCCT's adaptive
// integral of a revolved round's corner 7 ms, an offset of one 13-25: cf-snap-hook's qLargest over 200 faces, 33
// times quicker). -1 for another surface, a boundary with gaps, or one that doesn't close in the face's parameters.
static double revolved_area(const TopoDS_Face& face)
{
  const TopoDS_Face         f = TopoDS::Face(face.Oriented(TopAbs_FORWARD));
  TopLoc_Location           loc;
  occ::handle<Geom_Surface> S = BRep_Tool::Surface(f, loc);
  // (Not across gaps in its boundary: face_moments closes them as Parasolid, by straight (u, v) segments.)
  if (S.IsNull() || !uv_gaps(f).empty())
    return -1;
  auto untrimmed = [](occ::handle<Geom_Surface> x) {
    while (const occ::handle<Geom_RectangularTrimmedSurface> t = occ::down_cast<Geom_RectangularTrimmedSurface>(x))
      x = t->BasisSurface();
    return x;
  };
  S = untrimmed(S);
  occ::handle<Geom_Surface> base = S;
  if (const occ::handle<Geom_OffsetSurface> o = occ::down_cast<Geom_OffsetSurface>(S))
    base = untrimmed(o->BasisSurface());
  bool by_v;
  if (occ::down_cast<Geom_ElementarySurface>(base) || occ::down_cast<Geom_SurfaceOfRevolution>(base))
    by_v = true;
  else if (occ::down_cast<Geom_SurfaceOfLinearExtrusion>(base))
    by_v = false;
  else
    return -1;
  double u0, u1, v0, v1;
  BRepTools::UVBounds(f, u0, u1, v0, v1);
  const auto g = [&](double x) {
    gp_Pnt P;
    gp_Vec Su, Sv;
    S->D1(by_v ? u0 : x, by_v ? x : v0, P, Su, Sv);
    return Su.Crossed(Sv).Magnitude();
  };
  // (u g(v) v' (v h(u) u') along a curve on the face: 8 Gauss points on each of 8 pieces of each span between its
  // knots; the closing check's g(v) v' alike.)
  const std::vector<double> breaks = surface_breaks(BRepAdaptor_Surface(f, false), !by_v);
  double                    sum = 0, closing = 0, scale = 0;
  auto                      along = [&](const std::function<gp_Pnt2d(double, gp_Vec2d&)>& c, const std::vector<double>& cuts) {
    for (size_t i = 0; i + 1 < cuts.size(); ++i)
      for (int k = 0; k < 8; ++k)
      {
        const double a = cuts[i] + (cuts[i + 1] - cuts[i]) * k / 8, b = cuts[i] + (cuts[i + 1] - cuts[i]) * (k + 1) / 8;
        for (int j = 0; j < 8; ++j)
        {
          gp_Vec2d       d;
          const gp_Pnt2d p  = c(a + (b - a) * (kGaussX[j] + 1) / 2, d);
          const double   w  = kGaussW[j] * (b - a) / 2;
          const double   gv = by_v ? g(p.Y()) * d.Y() : g(p.X()) * d.X();
          sum += w * (by_v ? p.X() : p.Y()) * gv;
          closing += w * gv;
          scale += std::abs(w * gv);
        }
      }
  };
  for (TopExp_Explorer ee(f, TopAbs_EDGE); ee.More(); ee.Next())
  {
    const TopoDS_Edge& e = TopoDS::Edge(ee.Current());
    if (e.Orientation() == TopAbs_INTERNAL || e.Orientation() == TopAbs_EXTERNAL)
      continue;
    double                          a, b;
    const occ::handle<Geom2d_Curve> c = BRep_Tool::CurveOnSurface(e, f, a, b);
    if (c.IsNull())
      return -1;
    std::vector<double> cuts{a, b};
    occ::handle<Geom2d_Curve> basis = c;
    while (const occ::handle<Geom2d_TrimmedCurve> tc = occ::down_cast<Geom2d_TrimmedCurve>(basis))
      basis = tc->BasisCurve();
    if (const occ::handle<Geom2d_BSplineCurve> bs = occ::down_cast<Geom2d_BSplineCurve>(basis))
      for (int k = 1; k <= bs->NbKnots(); ++k)
        if (bs->Knot(k) > a && bs->Knot(k) < b)
          cuts.push_back(bs->Knot(k));
    // (And where it crosses the surface's knots across g's parameter: g only C1 or C0 there.)
    for (const double kv : breaks)
      for (int k = 0; k < 64; ++k)
      {
        double       x = a + (b - a) * k / 64, y = a + (b - a) * (k + 1) / 64;
        const auto   at = [&](double t) { const gp_Pnt2d q = c->Value(t); return (by_v ? q.Y() : q.X()) - kv; };
        const double fx = at(x);
        if (!(fx * at(y) < 0))
          continue;
        for (int it = 0; it < 60; ++it)
        {
          const double m = 0.5 * (x + y);
          ((at(m) < 0) == (fx < 0) ? x : y) = m;
        }
        cuts.push_back(0.5 * (x + y));
      }
    std::sort(cuts.begin(), cuts.end());
    if (e.Orientation() == TopAbs_REVERSED)
      std::reverse(cuts.begin(), cuts.end());
    along([&](double t, gp_Vec2d& d) { gp_Pnt2d p; c->D1(t, p, d); return p; }, cuts);
  }
  if (!(scale > 0) || std::abs(closing) > 1e-9 * scale)
    return -1;
  const double k = loc.IsIdentity() ? 1.0 : loc.Transformation().ScaleFactor();
  return std::abs(sum) * k * k;
}

// The area of `s`'s faces: revolved_area's where it has one, else the surface properties' mass.
double area_fast(const OcShape& s)
{
  require_non_null(s.shape, "shape");
  if (has_mesh_faces(s.shape))
    return surface_props(s.shape).Mass();
  std::vector<TopoDS_Face> fs;
  for (TopExp_Explorer x(s.shape, TopAbs_FACE); x.More(); x.Next())
    fs.push_back(TopoDS::Face(x.Current()));
  // (A plane's or a cylinder's takes less than handing it to another thread.)
  const auto          slow = std::count_if(fs.begin(), fs.end(), [](const TopoDS_Face& f) { return !analytic_only(f); });
  std::vector<double> each(fs.size());
  for_each_face(fs.size(), (size_t)slow, [&](size_t i) {
    const double a = revolved_area(fs[i]);
    each[i]        = a >= 0 ? a : surface_props(fs[i]).Mass();
  });
  return std::accumulate(each.begin(), each.end(), 0.0);
}

static bool self_intersects_unbudgeted(const TopoDS_Shape& shape);

// Bounded by work, not time (a CPU second found less on a slower or busier machine, the sweep then standing or not):
// past SELF_INTER_WORK steps nothing is found and the sweep stands, as live's (asm-hand-drill-pinslot's Sweep 2: OCCT's
// analysis of a 20-turn thread's sweep ran for minutes, live's sweep 28 ms; ~1.3 s on an M-series Mac). The dock's
// filleted step, the most a finished check took in tests, takes 33250. NOSHAPE_WORK_TRACE=1 prints its steps.
constexpr uint64_t SELF_INTER_WORK = 200000;

bool self_intersects(const OcShape& s)
{
  if (s.shape.IsNull())
    return false;
  bool faulty = false, spent = false;
  const int r = run_budgeted(blend_budget_seconds(), [&] {
    const ScopedWork work(SELF_INTER_WORK);
    faulty = self_intersects_unbudgeted(s.shape);
    spent  = work.w.hit;
    if (std::getenv("NOSHAPE_WORK_TRACE"))
      std::fprintf(stderr, "work: self_intersects %llu steps%s\n", (unsigned long long)work.w.used, spent ? " (spent)" : "");
  });
  if (r == 2)
    fail_op("cancelled");
  return r == 0 && !spent && faulty;
}

static bool self_intersects_unbudgeted(const TopoDS_Shape& shape)
{
  BOPAlgo_ArgumentAnalyzer a;
  a.SetShape1(shape);
  a.ArgumentTypeMode()   = false;
  a.SelfInterMode()      = true;
  a.SmallEdgeMode()      = false;
  a.RebuildFaceMode()    = false;
  a.TangentMode()        = false;
  a.MergeVertexMode()    = false;
  a.MergeEdgeMode()      = false;
  a.ContinuityMode()     = false;
  a.CurveOnSurfaceMode() = false;
  try
  {
    a.Perform(new_cancel_indicator()->Start());
  }
  catch (const Standard_Failure&)
  {
    return false;
  }
  return a.HasFaulty();
}

std::unique_ptr<OcShape> fix_shape(const OcShape& s, double tolerance)
{
  require_non_null(s.shape, "shape");
  // (On its own copy: it changes tolerances and vertices in place, also those of faces shared with other bodies.)
  const OwnCopy               own(s);
  occ::handle<ShapeFix_Shape> fix = new ShapeFix_Shape(own.shape().shape);
  if (tolerance > 0)
  {
    fix->SetPrecision(tolerance);
    fix->SetMaxTolerance(std::max(tolerance * 10.0, 1e-3));
  }
  fix->Perform();
  return wrap(fix->Shape());
}

// A copy of the shape with its tolerances set to `tolerance`, then raised only where its curves and surfaces need it.
std::unique_ptr<OcShape> tighten_tolerances(const OcShape& s, double tolerance)
{
  require_non_null(s.shape, "shape");
  TopoDS_Shape out = BRepBuilderAPI_Copy(s.shape).Shape();
  ShapeFix_ShapeTolerance().SetTolerance(out, tolerance);
  BRepLib::SameParameter(out, tolerance, true);
  BRepLib::UpdateTolerances(out, false);
  return wrap(out);
}

// A part of several solids, or of a solid whose one shell is pieces meeting at no edge (live2 q-step-twopiece: one STEP
// solid of two separate blocks), as one solid per piece: live's import makes a part of each.
// A solid of several shells (voids) is one piece; a part with anything besides solids, or a piece that isn't closed,
// stays as it is.
ShapePieces connected_pieces(const OcShape& s)
{
  require_non_null(s.shape, "shape");
  const ShapeIMap& fm = s.map(TopAbs_FACE);
  auto             as_is = [&] {
    ShapePieces one;
    one.shapes = std::make_unique<OcShapeList>();
    one.shapes->items.push_back(s.shape);
    for (int i = 0; i < fm.Extent(); ++i)
      one.face_piece.push_back(0), one.face_index.push_back((uint32_t)i);
    return one;
  };
  std::vector<TopoDS_Shape> solids;
  for (TopExp_Explorer e(s.shape, TopAbs_SOLID); e.More(); e.Next())
    solids.push_back(e.Current());
  int in_solids = 0;
  for (const TopoDS_Shape& x : solids)
    for (TopExp_Explorer f(x, TopAbs_FACE); f.More(); f.Next())
      ++in_solids;
  if (solids.empty() || in_solids != fm.Extent())
    return as_is();
  BRep_Builder              b;
  std::vector<TopoDS_Shape> pieces;
  std::vector<uint32_t>     from; // each piece's solid
  for (size_t si = 0; si < solids.size(); ++si)
  {
    const TopoDS_Shape& solid = solids[si];
    std::vector<TopoDS_Shape> shells;
    for (TopoDS_Iterator it(solid); it.More(); it.Next())
      shells.push_back(it.Value());
    if (shells.size() != 1)
    {
      pieces.push_back(solid), from.push_back((uint32_t)si);
      continue;
    }
    ShapeIMap faces;
    TopExp::MapShapes(shells[0], TopAbs_FACE, faces);
    // Faces joined by an edge they share (a degenerate edge joins nothing).
    std::vector<int> parent((size_t)faces.Extent());
    std::iota(parent.begin(), parent.end(), 0);
    std::function<int(int)> root = [&](int i) { return parent[(size_t)i] == i ? i : parent[(size_t)i] = root(parent[(size_t)i]); };
    ShapeAncMap ef;
    TopExp::MapShapesAndAncestors(shells[0], TopAbs_EDGE, TopAbs_FACE, ef);
    for (int i = 1; i <= ef.Extent(); ++i)
    {
      if (BRep_Tool::Degenerated(TopoDS::Edge(ef.FindKey(i))))
        continue;
      int first = -1;
      for (const TopoDS_Shape& f : ef(i))
      {
        const int k = faces.FindIndex(f) - 1;
        if (first < 0)
          first = k;
        else
          parent[(size_t)root(k)] = root(first);
      }
    }
    std::map<int, int> piece_of;
    for (int i = 0; i < faces.Extent(); ++i)
      piece_of.emplace(root(i), (int)piece_of.size());
    if (piece_of.size() < 2)
    {
      pieces.push_back(solid), from.push_back((uint32_t)si);
      continue;
    }
    std::vector<TopoDS_Shell> sh(piece_of.size());
    for (TopoDS_Shell& x : sh)
      b.MakeShell(x);
    for (int i = 0; i < faces.Extent(); ++i)
      b.Add(sh[(size_t)piece_of[root(i)]], faces(i + 1));
    for (TopoDS_Shell& x : sh)
    {
      if (!BRep_Tool::IsClosed(x))
        return as_is();
      x.Closed(true);
      TopoDS_Solid piece;
      b.MakeSolid(piece);
      b.Add(piece, x);
      BRepLib::OrientClosedSolid(piece);
      pieces.push_back(piece), from.push_back((uint32_t)si);
    }
  }
  if (pieces.size() < 2)
    return as_is();
  ShapePieces out;
  out.shapes = std::make_unique<OcShapeList>();
  for (uint32_t k : from)
    out.piece_solid.push_back(k);
  std::vector<ShapeIMap> maps(pieces.size());
  for (size_t k = 0; k < pieces.size(); ++k)
  {
    out.shapes->items.push_back(pieces[k]);
    TopExp::MapShapes(pieces[k], TopAbs_FACE, maps[k]);
  }
  for (int i = 1; i <= fm.Extent(); ++i)
  {
    size_t k = 0;
    while (k < maps.size() && !maps[k].Contains(fm(i)))
      ++k;
    if (k == maps.size())
      return as_is();
    out.face_piece.push_back((uint32_t)k);
    out.face_index.push_back((uint32_t)(maps[k].FindIndex(fm(i)) - 1));
  }
  return out;
}

std::unique_ptr<OcShape> orient_faces_consistently(const OcShape& s)
{
  require_non_null(s.shape, "shape");
  // Every face in one shell, turned to agree with its neighbours across the edges they share (one shell per
  // connected piece).
  BRep_Builder b;
  TopoDS_Shell shell;
  b.MakeShell(shell);
  int n = 0;
  for (TopExp_Explorer f(s.shape, TopAbs_FACE); f.More(); f.Next(), ++n)
    b.Add(shell, f.Current());
  if (n == 0)
    return wrap(s.shape);
  occ::handle<ShapeFix_Shell> fix = new ShapeFix_Shell();
  fix->FixFaceOrientation(shell, Standard_True, Standard_False);
  return wrap(fix->Shape());
}

rust::String dump_shape(const OcShape& s)
{
  std::ostringstream os;
  if (s.shape.IsNull())
    os << "<null shape>";
  else
    BRepTools::Dump(s.shape, os);
  return rust::String(os.str());
}

} // namespace noshape

namespace noshape {
thread_local int locked_sections = 0;
thread_local int mutex_holds     = 0;
} // namespace noshape

#if defined(__SANITIZE_ADDRESS__) && defined(__linux__) && defined(__x86_64__)
  #include <sanitizer/asan_interface.h>
namespace noshape {
// AddressSanitizer builds (the GUARD-SEGV-MALLOC-DEADLOCK hunt): a guard or
// budget jump abandons frames whose stack poisoning ASan can't clear on a
// big thread stack (the regen thread's 256 MB: "ignoring requested
// __asan_handle_no_return"), and their reuse then reads as a false
// stack-use-after-scope. Unpoisoned from the interrupted stack pointer up.
void asan_unpoison_abandoned(const void* uctx)
{
  const ucontext_t* uc = static_cast<const ucontext_t*>(uctx);
  if (uc == nullptr)
    return;
  const uintptr_t sp = (uintptr_t)uc->uc_mcontext.gregs[REG_RSP];
  pthread_attr_t  a;
  if (pthread_getattr_np(pthread_self(), &a) != 0)
    return;
  void*  base = nullptr;
  size_t size = 0;
  pthread_attr_getstack(&a, &base, &size);
  pthread_attr_destroy(&a);
  const uintptr_t hi = (uintptr_t)base + size;
  if (sp >= (uintptr_t)base && sp < hi)
    __asan_unpoison_memory_region((void*)sp, hi - sp);
}
} // namespace noshape
#else
namespace noshape {
inline void asan_unpoison_abandoned(const void*) {}
} // namespace noshape
#endif

#ifdef __linux__
// Every pthread mutex the program's own code (OCCT, the bridge, std::mutex)
// takes is counted per thread, and every pthread_once it runs: while one is
// held the CPU budget doesn't jump and the crash guard doesn't resume (qa
// GUARD-SEGV-MALLOC-DEADLOCK: the v0.4.13 CLI waited on a mutex it owned
// itself). These definitions take the executable's references; the C
// library's are called through dlsym(RTLD_NEXT). Shared libraries keep
// theirs.
namespace {
using MutexFn = int (*)(pthread_mutex_t*);
using TimedFn = int (*)(pthread_mutex_t*, const struct timespec*);
using ClockFn = int (*)(pthread_mutex_t*, clockid_t, const struct timespec*);
using OnceFn  = int (*)(pthread_once_t*, void (*)());
std::atomic<MutexFn> real_lock{nullptr}, real_trylock{nullptr}, real_unlock{nullptr};
std::atomic<TimedFn> real_timedlock{nullptr};
std::atomic<ClockFn> real_clocklock{nullptr};
std::atomic<OnceFn>  real_once{nullptr};

template <class F>
F next_symbol(std::atomic<F>& slot, const char* name)
{
  F f = slot.load(std::memory_order_acquire);
  if (f == nullptr)
  {
    f = reinterpret_cast<F>(dlsym(RTLD_NEXT, name));
    slot.store(f, std::memory_order_release);
  }
  return f;
}

__attribute__((constructor(101))) void resolve_mutex_functions()
{
  next_symbol(real_lock, "pthread_mutex_lock");
  next_symbol(real_trylock, "pthread_mutex_trylock");
  next_symbol(real_unlock, "pthread_mutex_unlock");
  next_symbol(real_timedlock, "pthread_mutex_timedlock");
  next_symbol(real_clocklock, "pthread_mutex_clocklock");
  next_symbol(real_once, "pthread_once");
}
} // namespace

extern "C" int pthread_mutex_lock(pthread_mutex_t* m)
{
  const int r = next_symbol(real_lock, "pthread_mutex_lock")(m);
  if (r == 0)
    ++noshape::mutex_holds;
  return r;
}

extern "C" int pthread_mutex_trylock(pthread_mutex_t* m)
{
  const int r = next_symbol(real_trylock, "pthread_mutex_trylock")(m);
  if (r == 0)
    ++noshape::mutex_holds;
  return r;
}

extern "C" int pthread_mutex_timedlock(pthread_mutex_t* m, const struct timespec* t)
{
  const int r = next_symbol(real_timedlock, "pthread_mutex_timedlock")(m, t);
  if (r == 0)
    ++noshape::mutex_holds;
  return r;
}

extern "C" int pthread_mutex_clocklock(pthread_mutex_t* m, clockid_t c, const struct timespec* t)
{
  const int r = next_symbol(real_clocklock, "pthread_mutex_clocklock")(m, c, t);
  if (r == 0)
    ++noshape::mutex_holds;
  return r;
}

extern "C" int pthread_mutex_unlock(pthread_mutex_t* m)
{
  const int r = next_symbol(real_unlock, "pthread_mutex_unlock")(m);
  if (r == 0 && noshape::mutex_holds > 0)
    --noshape::mutex_holds;
  return r;
}

extern "C" int pthread_once(pthread_once_t* o, void (*init)())
{
  ++noshape::mutex_holds;
  const int r = next_symbol(real_once, "pthread_once")(o, init);
  --noshape::mutex_holds;
  return r;
}
#endif

#ifndef _WIN32
#ifdef __APPLE__
// Darwin's private sigreturn (libsystem_kernel; what its longjmp clears the alternate stack state with).
extern "C" int __sigreturn(void* uctx, int infostyle, uintptr_t token);
#endif
namespace noshape {

thread_local sigjmp_buf* crash_guard  = nullptr;
thread_local int         crash_signal = 0;

namespace {
struct sigaction g_previous[32];

// Set by the terminate handler just before its abort().
thread_local volatile bool terminating = false;
std::terminate_handler     g_previous_terminate = nullptr;

// The C library's code (where malloc / free run), found at install.
uintptr_t g_libc_lo = 0, g_libc_hi = 0;
bool      g_guard_trace = false;

// The faulting instruction (Linux; 0 elsewhere: no C library check there).
uintptr_t fault_pc([[maybe_unused]] const void* ctx)
{
#if defined(__linux__) && (defined(__x86_64__) || defined(__aarch64__))
  const ucontext_t* uc = static_cast<const ucontext_t*>(ctx);
  if (uc == nullptr)
    return 0;
  #if defined(__x86_64__)
  return (uintptr_t)uc->uc_mcontext.gregs[REG_RIP];
  #else
  return (uintptr_t)uc->uc_mcontext.pc;
  #endif
#else
  return 0;
#endif
}

void on_crash(int sig, siginfo_t* info, void* ctx)
{
  if (sigjmp_buf* env = crash_guard)
  {
    // A fault inside the C library may hold malloc's arena lock (or its heap
    // is corrupt: glibc's own abort): after a jump the next allocation waits
    // forever (qa GUARD-SEGV-MALLOC-DEADLOCK). Not recovered: the process
    // fails as without the guard, at once rather than frozen.
    // (A signal raised on purpose, raise() / abort(), si_code <= 0, is
    // delivered in the C library too: still recovered.)
    // Nor one while this thread holds a kernel lock (LockedSection).
    const uintptr_t pc   = fault_pc(ctx);
    const bool      libc = info != nullptr && info->si_code > 0 && pc != 0 && pc >= g_libc_lo && pc < g_libc_hi;
    // An abort() neither: glibc's own heap checks ("free(): invalid
    // pointer", ...) abort from inside malloc, possibly with its lock held.
    // (std::terminate's abort, an OCCT exception through a noexcept frame,
    // stays recovered: its handler marks it.)
    const bool abort_raw = sig == SIGABRT && !terminating;
    terminating          = false;
    if (libc || abort_raw || locked_sections > 0 || mutex_holds > 0)
    {
      static const char in_libc[]  = "noshape: the kernel crashed inside the C library; not recoverable\n";
      static const char in_lock[]  = "noshape: the kernel crashed holding a lock; not recoverable\n";
      static const char aborted[]  = "noshape: the kernel aborted; not recoverable\n";
      [[maybe_unused]] const ssize_t w = libc               ? write(2, in_libc, sizeof in_libc - 1)
                                         : abort_raw      ? write(2, aborted, sizeof aborted - 1)
                                                          : write(2, in_lock, sizeof in_lock - 1);
      crash_guard = nullptr;
#if defined(__linux__) || defined(__APPLE__)
      // Where, always (not async-signal-safe, but the process is ending anyway): a fatal exit seen once in CI
      // (macOS, 11-01 "holding a lock" in the custom-feature tests) says where next time.
      {
        void*     frames[64];
        const int n = backtrace(frames, 64);
        backtrace_symbols_fd(frames, n, 2);
      }
#endif
      signal(sig, SIG_DFL);
      raise(sig);
      return;
    }
    crash_guard  = nullptr;
    crash_signal = sig;
    asan_unpoison_abandoned(ctx);
#if defined(__linux__) || defined(__APPLE__)
    // NOSHAPE_GUARD_TRACE=1: the recovered ones too (where the kernel faults).
    if (g_guard_trace)
    {
      static const char head[] = "noshape: the kernel crashed; recovered:\n";
      [[maybe_unused]] const ssize_t w = write(2, head, sizeof head - 1);
      void*     frames[64];
      const int n = backtrace(frames, 64);
      backtrace_symbols_fd(frames, n, 2);
    }
#endif
#ifdef __APPLE__
    // What Darwin's mask-restoring longjmp does besides the mask (not saved: noshape_occt.hpp): the thread off its
    // alternate signal stack again (the handler runs SA_ONSTACK; left on, the next fault's handler runs on the
    // faulting stack). libplatform's _sigunaltstack.
    if (info != nullptr)
      __sigreturn(nullptr, (int)0x80000000 /* UC_RESET_ALT_STACK */, 0);
#endif
    siglongjmp(*env, 1);
  }
  // Not in a kernel call: the previous handler, or the default action
  // (returning re-raises the fault).
  const struct sigaction& prev = g_previous[sig];
  if (prev.sa_flags & SA_SIGINFO)
  {
    if (prev.sa_sigaction != nullptr)
    {
      prev.sa_sigaction(sig, info, ctx);
      return;
    }
  }
  else if (prev.sa_handler == SIG_IGN)
    return;
  else if (prev.sa_handler != SIG_DFL && prev.sa_handler != nullptr)
  {
    prev.sa_handler(sig);
    return;
  }
  signal(sig, SIG_DFL);
}
} // namespace

void install_crash_guard()
{
  static std::once_flag once;
  const LockedSection locked_section_1492;
  std::call_once(once, [] {
    if (std::getenv("NOSHAPE_NO_CRASH_GUARD") != nullptr)
      return;
    g_guard_trace = std::getenv("NOSHAPE_GUARD_TRACE") != nullptr;
#if defined(__linux__) || defined(__APPLE__)
    // backtrace() loads its unwinder (allocating) the first time: done here, so a fatal exit's trace doesn't
    // allocate inside a fault taken with malloc's lock held (glibc's abort in free).
    {
      void* frames[4];
      [[maybe_unused]] const int n = backtrace(frames, 4);
    }
#endif
#ifdef __linux__
    Dl_info di{};
    if (dladdr(reinterpret_cast<void*>(&malloc), &di) != 0 && di.dli_fbase != nullptr)
    {
      struct Find
      {
        const void* base;
        uintptr_t   lo, hi;
      } find{di.dli_fbase, 0, 0};
      dl_iterate_phdr(
        [](dl_phdr_info* info, size_t, void* data) {
          Find* f = static_cast<Find*>(data);
          if ((const void*)info->dlpi_addr != f->base)
            return 0;
          for (int k = 0; k < info->dlpi_phnum; ++k)
          {
            const ElfW(Phdr)& ph = info->dlpi_phdr[k];
            if (ph.p_type == PT_LOAD && (ph.p_flags & PF_X))
            {
              f->lo = info->dlpi_addr + ph.p_vaddr;
              f->hi = f->lo + ph.p_memsz;
            }
          }
          return 1;
        },
        &find);
      g_libc_lo = find.lo;
      g_libc_hi = find.hi;
    }
#endif
    g_previous_terminate = std::set_terminate([] {
      terminating = true;
      // Inside a guard: its SIGABRT taken here, without abort(): on a thread that blocks SIGABRT (every thread made from
      // a macOS GCD worker) abort() can't raise it, and glibc's then sets SIGABRT's default action for the process;
      // macOS's blocks nearly every signal in every thread (sigprocmask).
      if (crash_guard != nullptr)
        on_crash(SIGABRT, nullptr, nullptr);
      if (g_previous_terminate != nullptr)
        g_previous_terminate();
      std::abort();
    });
    for (int sig : {SIGSEGV, SIGBUS, SIGFPE, SIGILL, SIGABRT})
    {
      struct sigaction sa;
      std::memset(&sa, 0, sizeof sa);
      sa.sa_sigaction = on_crash;
      // Nothing blocked while it runs: the guards' sigsetjmp doesn't save the mask for its jump to restore.
      sa.sa_flags     = SA_SIGINFO | SA_ONSTACK | SA_NODEFER;
      sigemptyset(&sa.sa_mask);
      sigaction(sig, &sa, &g_previous[sig]);
    }
  });
}

} // namespace noshape
#endif

namespace noshape {
namespace {
// OCCT's projection of a curve onto a face one floating point step wide: its walk over the face's width in tenths stood
// still (SHELL-ENDLESS-ISO-CHECK, OCCT patch 0044).
std::string curve_onto_a_sliver()
{
  NCollection_Array2<gp_Pnt> p(1, 6, 1, 6);
  for (int i = 1; i <= 6; ++i)
    for (int j = 1; j <= 6; ++j)
      p(i, j) = gp_Pnt(0.01 * i, 0.01 * j, 0.004 * std::sin(i * 0.9) * std::cos(j * 0.7));
  const occ::handle<Geom_BSplineSurface> s(GeomAPI_PointsToBSplineSurface(p).Surface());
  const double                           v0 = 0.00623, v1 = std::nextafter(v0, 1.0);
  const occ::handle<GeomAdaptor_Surface> on(new GeomAdaptor_Surface(s, 0.1, 0.9, v0, v1));
  const occ::handle<GeomAdaptor_Curve>   c(new GeomAdaptor_Curve(s->VIso(v0), 0.2, 0.8));
  const int reason = run_budgeted(1.0, [&] {
    ProjLib_ProjectedCurve proj(on);
    proj.Load(1e-7);
    proj.Perform(c);
  });
  return reason == 0 ? "projected" : "projection took too long";
}

// OCCT's section of two cylinders whose faces have no width where the cylinders meet: its walk took steps of nothing
// (OCCT patch 0046).
std::string cylinders_of_no_width()
{
  const double r = 6.5, q = 13.2, a = 0.336;
  const gp_Ax3 up(gp_Pnt(0, 0, 0), gp_Dir(0, 0, 1), gp_Dir(1, 0, 0));
  const gp_Ax3 along(gp_Pnt(0, q + r * std::cos(a), 0), gp_Dir(1, 0, 0), gp_Dir(0, 1, 0));
  const occ::handle<Geom_CylindricalSurface> s1(new Geom_CylindricalSurface(up, r));
  const occ::handle<Geom_CylindricalSurface> s2(new Geom_CylindricalSurface(along, q));
  const double                               u = M_PI / 2 - a;
  const occ::handle<GeomAdaptor_Surface>     f1(new GeomAdaptor_Surface(s1, u, u, -50, 50));
  const occ::handle<GeomAdaptor_Surface>     f2(new GeomAdaptor_Surface(s2, 0, 0.1, -50, 50));
  const int reason = run_budgeted(1.0, [&] {
    const occ::handle<Adaptor3d_TopolTool> d1(new Adaptor3d_TopolTool(f1)), d2(new Adaptor3d_TopolTool(f2));
    IntPatch_Intersection                  section;
    section.Perform(f1, d1, f2, d2, 1e-4, 1e-4, true, true, true);
  });
  return reason == 0 ? "intersected" : "intersection took too long";
}
} // namespace
} // namespace noshape

namespace noshape {
void crash_inside_kernel(uint8_t kind)
{
#ifdef _WIN32
  // Real faults: Windows' raise() goes to the C runtime's signals, not to
  // structured exceptions.
  volatile int  zero = 0;
  volatile int* null = nullptr;
  if (kind == 1)
    zero = 1 / zero;
  else if (kind == 0)
    *null = 1;
#endif
  if (kind == 1)
    std::raise(SIGFPE);
  else if (kind == 2)
    // An OCCT exception through a noexcept frame (OCCT 8's gp_Dir of a zero
    // vector): std::terminate, abort.
    [](double x) noexcept { (void)gp_Dir(x, 0, 0); }(0.0);
  else if (kind == 8)
  {
    // A fault inside a budgeted op (qa CLI-SUPPRESS-SEGV): the crash guard
    // takes it past run_budgeted's frame.
    run_budgeted(5.0, [] { std::raise(SIGSEGV); });
  }
  else if (kind == 13)
  {
    // The same through run_guarded: the thread's deadline (run_budgeted's, on its dead frame) put back (CRASH-1388).
    Deadline* const before = t_deadline;
    const bool      ok     = run_guarded([] { run_budgeted(5.0, [] { std::raise(SIGSEGV); }); });
    fail_op(std::string(ok ? "no fault" : "fault") + (t_deadline == before ? ", deadline restored" : ", a deadline left behind"));
  }
  else if (kind == 14)
    // Outside any budget: no deadline (after kind 8 recovered past one).
    fail_op(t_deadline == nullptr ? "no deadline" : "a deadline left behind");
  else if (kind == 15)
  {
    // A fault inside a ScopedWork (a Draft's, HLR's): its bound, on the dead frame, put back as well. Left behind, the
    // next stop check on the thread wrote into the stack there (the display mesher's garbage indices).
    WorkBudget* const before = t_work;
    const bool        ok     = run_guarded([] {
      const ScopedWork work(1000);
      std::raise(SIGSEGV);
    });
    fail_op(std::string(ok ? "no fault" : "fault") + (t_work == before ? ", work bound restored" : ", a work bound left behind"));
  }
  else if (kind == 16)
  {
    // A fault inside a unify keeping edges (unify_keeping): its keep map, on the dead frame, put back by the guard.
    const ShapeIMap keep;
    t_unify_keep = &keep;
    std::raise(SIGSEGV);
  }
  else if (kind == 17)
    fail_op(t_unify_keep == nullptr ? "no keep map" : "a keep map left behind");
  else if (kind == 18)
  {
    const bool ok = run_guarded([] {
      const ShapeIMap keep;
      t_unify_keep = &keep;
      std::raise(SIGSEGV);
    });
    fail_op(std::string(ok ? "no fault" : "fault") + (t_unify_keep == nullptr ? ", keep map restored" : ", a keep map left behind"));
  }
  else if (kind == 19)
  {
    fault_inside_unify_keeping();
    fail_op("no fault");
  }
  else if (kind == 20)
    fail_op(fault_inside_occt_section());
  else if (kind == 3)
  {
    // A loop that never ends, under a 0.3 s budget (run_budgeted).
    volatile double x = 0;
    if (run_budgeted(0.3, [&] {
          for (;;)
            x = x + 1;
        }) == 1)
      fail_op("spin took too long");
  }
  else if (kind == 4)
  {
    // Endless allocation under short budgets (qa BUDGET-LONGJMP): a jump
    // out of malloc / free would leave the heap locked; every budget must
    // end with the heap usable.
    for (int i = 0; i < 10; ++i)
      run_budgeted(0.05, [] {
        for (;;)
        {
          std::vector<double>* v = new std::vector<double>(64 + (size_t)std::rand() % 4096, 1.0);
          delete v;
        }
      });
    std::vector<double> after(1 << 16, 2.0);
    if (after.back() == 2.0)
      fail_op("allocation took too long");
  }
  else if (kind == 22)
    fail_op(curve_onto_a_sliver());
  else if (kind == 23)
    fail_op(cylinders_of_no_width());
  else if (kind == 25)
  {
    // A budget of a minute whose job keeps ever more memory, with room for 200 MB: ended by the memory, long before
    // its time and before 4 GB; the next one on this thread runs as ever.
    std::vector<std::vector<char>> kept;
    t_memory_limit  = size_t(200) << 20;
    const int first = run_budgeted(60, [&] {
      while (kept.size() < 4096)
      {
        kept.emplace_back(size_t(1) << 20, char(1));
        if (kept.size() % 50 == 0)
          std::this_thread::sleep_for(std::chrono::milliseconds(20));
        if (noshape_should_break())
          throw Standard_ProgramError("stopped");
      }
    });
    t_memory_limit    = 0;
    const size_t held = kept.size();
    kept.clear();
    bool      built  = false;
    const int second = run_budgeted(60, [&] {
      BRepAlgoAPI_Cut cut(BRepPrimAPI_MakeBox(10, 10, 10).Shape(), BRepPrimAPI_MakeBox(5, 5, 5).Shape());
      built = cut.IsDone() && !cut.Shape().IsNull();
    });
    fail_op("budgets " + std::to_string(first) + " " + std::to_string(second) + (held < 4096 ? ", in time" : ", too late") + (built ? ", then built" : ", then nothing"));
  }
  else if (kind == 26)
  {
    // A roof beside a thin flat face through its ridge: each of the ridge's large triangles in turn may double the
    // roof's mesh (5.2 million triangles without a limit). Then the same with hardly any time.
    NCollection_Array2<gp_Pnt> poles(1, 3, 1, 2);
    for (int k = 1; k <= 2; ++k)
    {
      const double z = k == 1 ? -100 : 100;
      poles(1, k)    = gp_Pnt(0, -100, z);
      poles(2, k)    = gp_Pnt(100, 0, z);
      poles(3, k)    = gp_Pnt(0, 100, z);
    }
    NCollection_Array1<double> uk(1, 3), vk(1, 2);
    NCollection_Array1<int>    um(1, 3), vm(1, 2);
    uk(1) = 0, uk(2) = 0.47, uk(3) = 1, vk(1) = 0, vk(2) = 1;
    um(1) = 2, um(2) = 1, um(3) = 2, vm(1) = 2, vm(2) = 2;
    const occ::handle<Geom_Surface>      roof(new Geom_BSplineSurface(poles, uk, vk, um, vm, 1, 1));
    const occ::handle<Geom_Surface>      flat(new Geom_Plane(gp_Ax3(gp_Pnt(100, 0, 0), gp_Dir(0, 1, 0), gp_Dir(0, 0, 1))));
    const occ::handle<Adaptor3d_Surface> f1(new GeomAdaptor_Surface(roof, 0, 1, 0, 1));
    const occ::handle<Adaptor3d_Surface> f2(new GeomAdaptor_Surface(flat, -90, 90, -90, 90));
    const auto mesh = [&] {
      IntPolyh_MaillageAffinage both(f1, 6, 200, f2, 150, 150, 0);
      both.FillArrayOfPnt(1);
      both.FillArrayOfPnt(2);
      both.CommonBox();
      both.FillArrayOfTriangles(1);
      both.FillArrayOfTriangles(2);
      both.FillArrayOfEdges(1);
      both.FillArrayOfEdges(2);
      both.TrianglesDeflectionsRefinementBSB();
      return both.GetArrayOfTriangles(1).NbItems();
    };
    const int triangles = mesh();
    const int reason    = run_budgeted(0.002, [&] { mesh(); });
    fail_op("mesh " + std::to_string(triangles) + ", then stopped " + std::to_string(reason));
  }
  else if (kind == 27)
  {
    // A line that lies along a wavy face straight along it, a hair off: OCCT searches an exact meeting from every
    // crossing its polygons find, until the caller's bound for these searches is spent (patch 0054).
    NCollection_Array2<gp_Pnt> poles(1, 9, 1, 4);
    for (int i = 1; i <= 9; ++i)
      for (int k = 1; k <= 4; ++k)
        poles(i, k) = gp_Pnt(10 * i, 10 * k, i % 2 == 0 ? 3 : 0);
    NCollection_Array1<double> uk(1, 7), vk(1, 2);
    NCollection_Array1<int>    um(1, 7), vm(1, 2);
    for (int i = 1; i <= 7; ++i)
      uk(i) = i, um(i) = i == 1 || i == 7 ? 4 : 1;
    vk(1) = 0, vk(2) = 1, vm(1) = vm(2) = 4;
    const occ::handle<Geom_BSplineSurface> wavy(new Geom_BSplineSurface(poles, uk, vk, um, vm, 3, 3));
    const gp_Pnt                           at = wavy->Value(3.4, 0);
    const occ::handle<Adaptor3d_Surface>   face(new GeomAdaptor_Surface(wavy));
    const occ::handle<Adaptor3d_Curve>     line(
      new GeomAdaptor_Curve(new Geom_Line(gp_Pnt(at.X(), 10, at.Z() - 1e-5), gp_Dir(0, 30, 2e-5)), 0, 30));
    const auto searches = [&](uint64_t limit) {
      ScopedWork work(UINT64_MAX);
      work.w.exact_limit = limit;
      IntCurveSurface_HInter meet;
      meet.Perform(line, face);
      return std::to_string(work.w.exact.load()) + (work.w.hit ? " stopped" : " free");
    };
    const std::string all = searches(UINT64_MAX);
    fail_op("searches " + all + ", " + searches(3));
  }
#ifdef __linux__
  else if (kind == 5)
  {
    // A budget running out inside an OCCT thread pool loop (qa
    // BOP-PAIRS-GPF): it stops each thread's share, and the call goes on only
    // once every share has ended.
    // A pool of its own: the default one may have no thread free (other
    // tests' parallel Booleans), and a job of this thread alone is a serial
    // loop the budget does stop (kind 7).
    static const occ::handle<OSD_ThreadPool> pool = new OSD_ThreadPool(4);
    std::atomic<int>                         done{0};
    const int                                n = 4096;
    OSD_ThreadPool::Launcher                 launcher(*pool, 4);
    const int                                reason = run_budgeted(0.05, [&] {
      launcher.Perform(0, n, [&](int, int i) {
        // Arithmetic only (a clock read would put the pc in the vDSO, where
        // the budget never jumps): a few ms each.
        volatile double x = i;
        for (int k = 0; k < 1000000; ++k)
          x = x * 1.0000001 + 1e-9;
        ++done;
      });
      volatile double y = 0;
      for (long k = 0; k < 40000000000L; ++k)
        y = y * 1.0000001 + 1e-9;
    });
    const int at = done.load();
    std::this_thread::sleep_for(std::chrono::milliseconds(50));
    fail_op("budget " + std::to_string(reason) + (at < n ? " inside the loop" : " after it") + (done.load() == at ? ", all ended" : ", some still run"));
  }
  else if (kind == 24)
  {
    // OCCT's pairs under a budget: on as many threads as without one; under a count of work on this one alone.
    const auto here = [] {
      const int was = noshape_bop_set_pairs_parallel_here(-1);
      noshape_bop_set_pairs_parallel_here(was);
      return was;
    };
    const int outside = here();
    int       budget = -2, work = -2;
    run_budgeted(5.0, [&] {
      budget = here();
      const ScopedWork one(1000000);
      work = here();
    });
    fail_op("pairs " + std::string(budget == outside ? "as outside" : "changed") + ", work " + std::to_string(work) + (here() == outside ? ", put back" : ", left"));
  }
  else if (kind == 21)
  {
    // One item of a pool loop never ends, on whichever thread it runs: the launcher waits for it without using any CPU
    // (SHELL-ENDLESS-ISO-CHECK).
    static const occ::handle<OSD_ThreadPool> pool = new OSD_ThreadPool(4);
    std::string                              said;
    for (int endless = 0; endless < 4; ++endless)
    {
      std::atomic<int>         done{0};
      OSD_ThreadPool::Launcher launcher(*pool, 4);
      const int                reason = run_budgeted(0.05, [&] {
        launcher.Perform(0, 4, [&](int, int i) {
          volatile double x = i;
          while (i == endless)
            x = x * 1.0000001 + 1e-9;
          ++done;
        });
      });
      said += std::to_string(reason) + "/" + std::to_string(done.load()) + " ";
    }
    fail_op("budgets " + said);
  }
  else if (kind == 10)
  {
    // A fault holding a kernel lock: not recovered either.
    run_guarded([&] {
      const LockedSection held;
      std::raise(SIGSEGV);
    });
    fail_op("survived a fault holding a lock");
  }
  else if (kind == 12)
  {
    // The guard and malloc (qa GUARD-SEGV-MALLOC-DEADLOCK): a heap chunk's
    // header overwritten, then freed inside a guarded call: glibc aborts from
    // inside free(). Recovered, the next allocation could wait forever on the
    // arena lock; not recovered, the process dies of SIGABRT.
    run_guarded([&] {
      void* const              p    = std::malloc(64);
      volatile const uintptr_t head = reinterpret_cast<uintptr_t>(p) - sizeof(size_t);
      *reinterpret_cast<volatile size_t*>(head) = 0x12345;
      std::free(p);
    });
    fail_op("survived freeing a corrupt chunk");
  }
  else if (kind == 11)
  {
    // A fault holding a plain mutex (as OCCT's own): not recovered.
    static std::mutex m;
    run_guarded([&] {
      std::lock_guard<std::mutex> g(m);
      std::raise(SIGSEGV);
    });
    fail_op("survived a fault holding a mutex");
  }
  else if (kind == 9)
  {
    // A fault inside the C library (memset through a null pointer): not
    // recovered, the process dies (GUARD-SEGV-MALLOC-DEADLOCK).
    void* (*volatile set)(void*, int, size_t) = &memset;
    run_guarded([&] { set(nullptr, 0, 64); });
    fail_op("survived a fault inside the C library");
  }
  else if (kind == 7)
  {
    // A pool job of this thread alone (as OCCT's serial BOPTools_Parallel
    // loops are): the budget still stops it inside.
    std::atomic<int>         done{0};
    OSD_ThreadPool::Launcher alone(*OSD_ThreadPool::DefaultPool(), 1);
    const int                reason = run_budgeted(0.05, [&] {
      alone.Perform(0, 4, [&](int, int i) {
        volatile double x = i;
        for (long k = 0; k < 2000000000L; ++k)
          x = x * 1.0000001 + 1e-9;
        ++done;
      });
    });
    fail_op("budget " + std::to_string(reason) + " after " + std::to_string(done.load()) + " of 4");
  }
#endif
  else
    std::raise(SIGSEGV);
}
} // namespace noshape

namespace noshape {
// NOSHAPE_DUMP_OPS=<dir>: each dumped op writes <dir>/<name>-<n>.brep (its
// input shape) and .txt (the indices of its sub-shape arguments in the
// shape's face / edge maps, then its parameters), so a crash found in a
// document becomes a kernel test (crates/kernel/tests/crash_inputs).
void dump_op(const char* name, const TopoDS_Shape& s, const std::vector<TopoDS_Shape>& subs, const std::string& params)
{
  const char* dir = std::getenv("NOSHAPE_DUMP_OPS");
  const char* only = std::getenv("NOSHAPE_DUMP_ONLY");
  if (dir == nullptr || s.IsNull() || (only != nullptr && std::string(only) != name))
    return;
  static std::atomic<int> seq{0};
  const std::string       base = std::string(dir) + "/" + name + "-" + std::to_string(seq++);
  BRepTools::Write(s, (base + ".brep").c_str());
  ShapeIMap faces, edges;
  TopExp::MapShapes(s, TopAbs_FACE, faces);
  TopExp::MapShapes(s, TopAbs_EDGE, edges);
  std::ostringstream out;
  out.precision(17);
  for (const TopoDS_Shape& x : subs)
  {
    if (x.ShapeType() == TopAbs_FACE)
      out << "face " << faces.FindIndex(x) - 1 << "\n";
    else if (x.ShapeType() == TopAbs_EDGE)
      out << "edge " << edges.FindIndex(x) - 1 << "\n";
  }
  out << params << "\n";
  std::ofstream((base + ".txt").c_str()) << out.str();
}
} // namespace noshape

#if defined(__GNUC__) || defined(__clang__)
  #include <cxxabi.h>
#endif
namespace noshape {
namespace {
struct KernelProfile
{
  std::mutex                                                  lock;
  std::map<std::string, std::pair<long, double>>              calls; // name -> (count, ms)
  void print(const std::string& label)
  {
    std::vector<std::pair<std::string, std::pair<long, double>>> rows(calls.begin(), calls.end());
    std::sort(rows.begin(), rows.end(), [](const auto& a, const auto& b) { return a.second.second > b.second.second; });
    std::fprintf(stderr, "kernel profile (NOSHAPE_KERNEL_PROFILE)%s:\n", label.c_str());
    for (const auto& [name, v] : rows)
      std::fprintf(stderr, "  %9.1f ms %7ld  %s\n", v.second, v.first, name.c_str());
  }
  ~KernelProfile() { print(""); }
};
KernelProfile& kernel_profile()
{
  static KernelProfile p;
  return p;
}
// The bridge function's name from its lambda's type ("...$op_fillet(...)::<lambda()>").
std::string bridge_name(const char* mangled)
{
#if defined(__GNUC__) || defined(__clang__)
  int   st  = 0;
  char* dem = abi::__cxa_demangle(mangled, nullptr, nullptr, &st);
  std::string n = dem != nullptr ? dem : mangled;
  std::free(dem);
#else
  // MSVC's type names are already readable (no <cxxabi.h> there).
  std::string n = mangled;
#endif
  // (Clang names the lambda "cxxbridge1$op_fillet::$_0" or "...::'lambda'()": the function's name is before it, or
  // every bridge call reads "_0" in a profile made on a Mac.)
  for (const char* lambda : {"::$_", "::'lambda"})
    if (const size_t at = n.find(lambda); at != std::string::npos)
      n.resize(at);
  const size_t paren = n.find('(');
  size_t       end   = paren == std::string::npos ? n.size() : paren;
  size_t       start = n.rfind('$', end);
  return start == std::string::npos ? n.substr(0, end) : n.substr(start + 1, end - start - 1);
}
} // namespace

void occt_statics_ready()
{
  // BRepLib::Plane(), the plane of every 2D edge (BRepLib_MakeEdge2d): two threads' first ones at once (a drawing's
  // views' exact HLR) each made it, and one freed the plane the other was using (DRAWING-HLR-SIGTRAP).
  static const bool ready = !BRepLib::Plane().IsNull();
  (void)ready;
}

namespace {
// -1: not read yet (NOSHAPE_KERNEL_PROFILE decides), else off / on (set_kernel_profile).
std::atomic<int> g_kernel_profile{-1};
} // namespace

bool kernel_profile_on()
{
  int on = g_kernel_profile.load(std::memory_order_relaxed);
  if (on < 0)
  {
    int unread = -1;
    on         = std::getenv("NOSHAPE_KERNEL_PROFILE") != nullptr ? 1 : 0;
    if (!g_kernel_profile.compare_exchange_strong(unread, on))
      on = unread;
  }
  return on == 1;
}

void set_kernel_profile(bool on)
{
  g_kernel_profile.store(on ? 1 : 0);
}

void exit_now(int32_t code)
{
  if (kernel_profile_on())
  {
    KernelProfile&              p = kernel_profile();
    std::lock_guard<std::mutex> g(p.lock);
    p.print("");
  }
  std::fflush(nullptr);
  std::_Exit(code);
}

void kernel_profile_note(rust::Str name, double ms)
{
  if (kernel_profile_on())
    kernel_profile_add_named(std::string(name).c_str(), std::chrono::duration_cast<std::chrono::steady_clock::duration>(std::chrono::duration<double, std::milli>(ms)));
}

std::chrono::steady_clock::duration kernel_profile_now()
{
#ifdef __linux__
  // cpu: this thread's CPU time; proc: the process's (OCCT's pool threads
  // too; run one test at a time).
  static const int clock = [] {
    const char* v = std::getenv("NOSHAPE_KERNEL_PROFILE");
    const std::string m = v != nullptr ? v : "";
    return m == "cpu" ? (int)CLOCK_THREAD_CPUTIME_ID : m == "proc" ? (int)CLOCK_PROCESS_CPUTIME_ID : -1;
  }();
  if (clock >= 0)
  {
    timespec ts{};
    clock_gettime((clockid_t)clock, &ts);
    return std::chrono::seconds(ts.tv_sec) + std::chrono::nanoseconds(ts.tv_nsec);
  }
#endif
  return std::chrono::steady_clock::now().time_since_epoch();
}

void kernel_profile_add_named(const char* name, std::chrono::steady_clock::duration took)
{
  KernelProfile&              p = kernel_profile();
  const LockedSection locked_section_1751;
  std::lock_guard<std::mutex> g(p.lock);
  auto&                       v = p.calls[std::string("  ") + name];
  v.first += 1;
  v.second += std::chrono::duration<double, std::milli>(took).count();
}

void kernel_profile_mark(rust::Str label)
{
  if (!kernel_profile_on())
    return;
  KernelProfile&              p = kernel_profile();
  const LockedSection locked_section_1762;
  std::lock_guard<std::mutex> g(p.lock);
  if (label.size() > 0) // an empty label drops them (a bench's setup)
    p.print(" " + std::string(label));
  p.calls.clear();
}

void kernel_profile_add(const char* what, std::chrono::steady_clock::duration took)
{
  KernelProfile&              p = kernel_profile();
  const LockedSection locked_section_1770;
  std::lock_guard<std::mutex> g(p.lock);
  auto&                       v = p.calls[bridge_name(what)];
  v.first += 1;
  v.second += std::chrono::duration<double, std::milli>(took).count();
}
} // namespace noshape

#ifdef __linux__
  #include <ctime>
  #include <pthread.h>
  #include <unistd.h>
  #include <sys/syscall.h>
namespace noshape {
thread_local sigjmp_buf*              budget_jmp    = nullptr;
thread_local double                   budget_limit  = 0;
thread_local int                      budget_reason = 0;
thread_local const std::atomic<bool>* budget_cancel = nullptr;
thread_local double                   budget_cancel_seen = -1;
thread_local int                      budget_hold   = 0;
thread_local int                      budget_depth  = 0;
thread_local void*                    budget_timer_live = nullptr;

double thread_cpu_seconds()
{
  timespec ts{};
  clock_gettime(CLOCK_THREAD_CPUTIME_ID, &ts);
  return (double)ts.tv_sec + (double)ts.tv_nsec * 1e-9;
}

clockid_t this_thread_cpu_clock()
{
  clockid_t c;
  return pthread_getcpuclockid(pthread_self(), &c) == 0 ? c : CLOCK_THREAD_CPUTIME_ID;
}

namespace {
const int budget_signal = SIGRTMIN + 3;

// Whether the interrupted instruction is the program's own code (OCCT and
// the bridge are linked in statically), not a shared library's: the C
// library's malloc / free (their arena lock), libstdc++, libm, the dynamic
// linker. A jump out of those left the arena locked (qa BUDGET-LONGJMP: a
// later free() waited forever) or the heap half updated (likely
// BOOL-THREAD-CRASH's late "silent" deaths); the next tick, 100 ms of CPU
// later, finds the thread back in OCCT.
bool in_own_code(const void* uctx)
{
  const ucontext_t* uc = static_cast<const ucontext_t*>(uctx);
  if (uc == nullptr)
    return false;
  #if defined(__x86_64__)
  const uintptr_t pc = (uintptr_t)uc->uc_mcontext.gregs[REG_RIP];
  #elif defined(__aarch64__)
  const uintptr_t pc = (uintptr_t)uc->uc_mcontext.pc;
  #else
  const uintptr_t pc = 0;
  #endif
  return pc >= (uintptr_t)&__executable_start && pc < (uintptr_t)&etext;
}

void on_budget_tick(int, siginfo_t*, void* uctx)
{
  sigjmp_buf* env = budget_jmp;
  // Not out of an OCCT thread pool job this thread launched (its workers
  // would go on using the abandoned frames: qa BOP-PAIRS-GPF,
  // BOOL-THREAD-CRASH): OCCT patch 0005 counts them. The thread's own share
  // of one has a jump of its own (run_pool_share).
  if (env == nullptr || budget_hold > 0 || mutex_holds > 0 || noshape_osd_pool_depth() > budget_depth || !in_own_code(uctx))
    return;
  // A cancel waits a grace too, the next tick (the user's cancel must free
  // the worker within ~100 ms): the deadline's indicator and hook see the
  // flag as well and stop the build by throwing, freeing what it built.
  const double now    = thread_cpu_seconds();
  const bool   over   = now > budget_limit;
  bool         cancel = budget_cancel != nullptr && budget_cancel->load(std::memory_order_relaxed);
  if (cancel && budget_cancel_seen < 0)
    budget_cancel_seen = now;
  cancel = cancel && now - budget_cancel_seen > 0.05;
  if (!over && !cancel)
    return;
  budget_jmp    = nullptr;
  budget_reason = over ? 1 : 2;
  asan_unpoison_abandoned(uctx);
  // NOSHAPE_GUARD_TRACE=1: where a budget jumped (it skips the op's
  // destructors, so what the op built leaks: MEM-RUNAWAY-508; the deadline
  // stops what checks it by throwing).
  if (g_guard_trace)
  {
    static const char head[] = "noshape: a budget jumped out of the kernel at:\n";
    [[maybe_unused]] const ssize_t w = write(2, head, sizeof head - 1);
    void*     frames[64];
    const int n = backtrace(frames, 64);
    backtrace_symbols_fd(frames, n, 2);
  }
  siglongjmp(*env, 1);
}
} // namespace

bool budget_timer_start(void*& timer)
{
  static std::once_flag once;
  const LockedSection locked_section_1844;
  std::call_once(once, [] {
    struct sigaction sa;
    std::memset(&sa, 0, sizeof sa);
    sa.sa_sigaction = on_budget_tick;
    sa.sa_flags     = SA_SIGINFO | SA_ONSTACK | SA_RESTART;
    sigemptyset(&sa.sa_mask);
    sigaction(budget_signal, &sa, nullptr);
  });
  sigevent sev;
  std::memset(&sev, 0, sizeof sev);
  sev.sigev_notify          = SIGEV_THREAD_ID;
  sev.sigev_signo           = budget_signal;
  sev._sigev_un._tid        = (pid_t)syscall(SYS_gettid);
  timer_t t;
  if (timer_create(CLOCK_THREAD_CPUTIME_ID, &sev, &t) != 0)
    return false;
  itimerspec its;
  std::memset(&its, 0, sizeof its);
  its.it_value.tv_nsec    = 100000000;
  its.it_interval.tv_nsec = 100000000;
  if (timer_settime(t, 0, &its, nullptr) != 0)
  {
    timer_delete(t);
    return false;
  }
  static_assert(sizeof(timer_t) <= sizeof(void*), "timer_t fits a pointer");
  std::memcpy(&timer, &t, sizeof t);
  return true;
}

void budget_timer_stop(void* timer)
{
  timer_t t;
  std::memcpy(&t, &timer, sizeof t);
  timer_delete(t);
}

bool share_timer_ready()
{
  struct Timer
  {
    void*      timer = nullptr;
    const bool on    = budget_timer_start(timer);
    ~Timer()
    {
      if (on)
        budget_timer_stop(timer);
    }
  };
  thread_local const Timer mine;
  return mine.on;
}
} // namespace noshape
#endif

namespace noshape {
namespace {
std::atomic<bool> g_bop_parallel{std::getenv("NOSHAPE_BOP_PARALLEL") != nullptr};
}

void set_bop_parallel(bool on)
{
  g_bop_parallel.store(on);
}

void set_occt_threads(int32_t n)
{
  // Once. (OCCT throws where another thread has the pool at that moment: waited for, 10 s at most, the pool then as it was.)
  static std::once_flag once;
  const LockedSection locked_section_1897;
  std::call_once(once, [n] {
    for (int i = 0; n > 0 && i < 10000; ++i)
      try
      {
        OSD_ThreadPool::DefaultPool()->Init(n);
        return;
      }
      catch (const Standard_ProgramError&)
      {
        std::this_thread::sleep_for(std::chrono::milliseconds(1));
      }
  });
}

bool bop_parallel()
{
  // Serial unless NOSHAPE_BOP_PARALLEL=1 (qa BOOL-THREAD-CRASH: the seed-72
  // replay died in BOPAlgo_PaveFiller::ForceInterfEF on a pool thread in 1
  // of 3 runs in parallel, 0 of 3 serial; ~35% slower on that replay). Also
  // passed from Rust (`boolean`): on Windows the C runtime's getenv doesn't
  // see a variable set in the process later (boolean_budget's set_var).
  return g_bop_parallel.load();
}
} // namespace noshape

namespace noshape {
OwnCopy::OwnCopy(const OcShape& s) : in(s)
{
  if (s.shape.IsNull())
    return;
  BRepBuilderAPI_Copy cp(s.shape, false, false);
  if (!cp.IsDone())
    return;
  auto c = std::make_unique<OcShape>(cp.Shape());
  for (const TopAbs_ShapeEnum k : {TopAbs_FACE, TopAbs_EDGE, TopAbs_VERTEX})
    if (c->map(k).Extent() != s.map(k).Extent())
      return;
  carry_kept_marks(s.shape, [&](const TopoDS_Shape& x) { return std::vector<TopoDS_Shape>{cp.ModifiedShape(x)}; });
  copy = std::move(c);
}

OcShapeList OwnCopy::subs(const OcShapeList& l) const
{
  OcShapeList out;
  for (const TopoDS_Shape& x : l.items)
  {
    TopoDS_Shape y = x;
    if (copy && !x.IsNull())
    {
      const TopAbs_ShapeEnum k = x.ShapeType();
      if (k == TopAbs_FACE || k == TopAbs_EDGE || k == TopAbs_VERTEX)
      {
        const int i = in.map(k).FindIndex(x);
        if (i > 0)
        {
          y = copy->map(k)(i);
          y.Orientation(x.Orientation());
        }
      }
    }
    out.items.push_back(y);
    out.sources.push_back(nullptr);
  }
  return out;
}

} // namespace noshape

namespace noshape {

// ---------------------------------------------------------------- kept edges

namespace
{
// The mark itself: no geometry, ignored by OCCT's readers, writers and checks (they ask each representation what it
// is). Copied with the edge's representations where OCCT copies them.
class KeepEdgeMark : public BRep_CurveRepresentation
{
public:
  KeepEdgeMark()
      : BRep_CurveRepresentation(TopLoc_Location())
  {
  }
  occ::handle<BRep_CurveRepresentation> Copy() const override { return new KeepEdgeMark(); }
  DEFINE_STANDARD_RTTI_INLINE(KeepEdgeMark, BRep_CurveRepresentation)
};

class KeepEndsMark : public BRep_CurveRepresentation
{
public:
  KeepEndsMark()
      : BRep_CurveRepresentation(TopLoc_Location())
  {
  }
  occ::handle<BRep_CurveRepresentation> Copy() const override { return new KeepEndsMark(); }
  DEFINE_STANDARD_RTTI_INLINE(KeepEndsMark, BRep_CurveRepresentation)
};

bool has_mark(const TopoDS_Shape& e, const occ::handle<Standard_Type>& type)
{
  if (e.IsNull() || e.ShapeType() != TopAbs_EDGE)
    return false;
  const occ::handle<BRep_TEdge> te = occ::down_cast<BRep_TEdge>(e.TShape());
  if (te.IsNull())
    return false;
  for (const occ::handle<BRep_CurveRepresentation>& c : te->Curves())
    if (c->IsKind(type))
      return true;
  return false;
}

void add_mark(const TopoDS_Shape& e, const occ::handle<BRep_CurveRepresentation>& mark)
{
  if (has_mark(e, mark->DynamicType()))
    return;
  const occ::handle<BRep_TEdge> te = occ::down_cast<BRep_TEdge>(e.TShape());
  if (!te.IsNull())
    te->ChangeCurves().Append(mark);
}
} // namespace

bool kept_edge(const TopoDS_Shape& e)
{
  return has_mark(e, STANDARD_TYPE(KeepEdgeMark));
}

void mark_kept_edge(const TopoDS_Shape& e)
{
  add_mark(e, new KeepEdgeMark());
}

bool kept_ends(const TopoDS_Shape& e)
{
  return has_mark(e, STANDARD_TYPE(KeepEndsMark));
}

void mark_kept_ends(const TopoDS_Shape& e)
{
  add_mark(e, new KeepEndsMark());
}

void carry_kept_marks(const TopoDS_Shape& from, const std::function<std::vector<TopoDS_Shape>(const TopoDS_Shape&)>& image)
{
  ShapeIMap edges;
  TopExp::MapShapes(from, TopAbs_EDGE, edges);
  for (int i = 1; i <= edges.Extent(); ++i)
  {
    const bool edge = kept_edge(edges(i)), ends = kept_ends(edges(i));
    if (!edge && !ends)
      continue;
    for (const TopoDS_Shape& x : image(edges(i)))
      if (!x.IsNull() && x.ShapeType() == TopAbs_EDGE)
      {
        if (edge)
          mark_kept_edge(x);
        if (ends)
          mark_kept_ends(x);
      }
  }
}

uint32_t mark_kept_edges(const OcShape& s, const OcShapeList& along, double tol, bool edge, bool ends)
{
  require_non_null(s.shape, "shape");
  TopoDS_Compound c;
  BRep_Builder    b;
  b.MakeCompound(c);
  for (const TopoDS_Shape& x : along.items)
    b.Add(c, x);
  Bnd_Box cb;
  BRepBndLib::Add(c, cb);
  if (cb.IsVoid())
    return 0;
  cb.Enlarge(tol);
  ShapeIMap edges;
  TopExp::MapShapes(s.shape, TopAbs_EDGE, edges);
  uint32_t n = 0;
  for (int i = 1; i <= edges.Extent(); ++i)
  {
    const TopoDS_Edge& e = TopoDS::Edge(edges(i));
    if (BRep_Tool::Degenerated(e) || !BRep_Tool::IsGeometric(e))
      continue;
    BRepAdaptor_Curve ac(e);
    const gp_Pnt      m = ac.Value(0.5 * (ac.FirstParameter() + ac.LastParameter()));
    if (cb.IsOut(m))
      continue;
    BRepExtrema_DistShapeShape d(BRepBuilderAPI_MakeVertex(m).Vertex(), c);
    if (d.IsDone() && d.NbSolution() > 0 && d.Value() <= tol)
    {
      if (edge)
        mark_kept_edge(e);
      if (ends)
        mark_kept_ends(e);
      ++n;
    }
  }
  return n;
}

void carry_kept_marks(const TopoDS_Shape& in, const ShapeUpgrade_UnifySameDomain& u)
{
  const occ::handle<BRepTools_History> h = u.History();
  if (h.IsNull())
    return;
  carry_kept_marks(in, [&](const TopoDS_Shape& x) {
    std::vector<TopoDS_Shape> out;
    for (const TopoDS_Shape& m : h->Modified(x))
      out.push_back(m);
    return out;
  });
}

namespace {
struct ThreadScopeVar
{
  ThreadScopeAddr addr;
  size_t          size;
};
std::vector<ThreadScopeVar>& thread_scope_vars()
{
  static std::vector<ThreadScopeVar> vars;
  return vars;
}
} // namespace

int register_thread_scope(ThreadScopeAddr addr, size_t size)
{
  size_t used = size;
  for (const ThreadScopeVar& v : thread_scope_vars())
    used += v.size;
  if (used > sizeof(ThreadScopes::bytes))
    std::abort();
  thread_scope_vars().push_back({addr, size});
  return 0;
}

ThreadScopes::ThreadScopes()
{
  size_t at = 0;
  for (const ThreadScopeVar& v : thread_scope_vars())
  {
    std::memcpy(bytes + at, v.addr(), v.size);
    at += v.size;
  }
}

void ThreadScopes::restore() const
{
  size_t at = 0;
  for (const ThreadScopeVar& v : thread_scope_vars())
  {
    std::memcpy(v.addr(), bytes + at, v.size);
    at += v.size;
  }
}

thread_local const ShapeIMap* t_unify_keep = nullptr;
NOSHAPE_THREAD_SCOPE(t_unify_keep);

void keep_marked_edges(ShapeUpgrade_UnifySameDomain& u, const TopoDS_Shape& s)
{
  if (t_unify_keep != nullptr)
    for (int i = 1; i <= t_unify_keep->Extent(); ++i)
      u.KeepShape((*t_unify_keep)(i));
  ShapeIMap edges;
  TopExp::MapShapes(s, TopAbs_EDGE, edges);
  NCollection_DataMap<TopoDS_Shape, int, TopTools_ShapeMapHasher> ends;
  for (int i = 1; i <= edges.Extent(); ++i)
  {
    if (kept_edge(edges(i)))
      u.KeepShape(edges(i));
    if (!kept_ends(edges(i)))
      continue;
    for (TopExp_Explorer x(edges(i), TopAbs_VERTEX); x.More(); x.Next())
      if (int* n = ends.ChangeSeek(x.Current()))
      {
        if (++*n == 2)
          u.KeepShape(x.Current());
      }
      else
        ends.Bind(x.Current(), 1);
  }
}

} // namespace noshape
