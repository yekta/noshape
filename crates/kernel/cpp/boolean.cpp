// Booleans, split, unify, enclose, transforms, sections, projections.
#include <thread>
#include <tuple>
#include <chrono>
#include <csignal>
#include <cstdio>
#include <cstdlib>
#include <string>
#include <sstream>
#if defined(_WIN32)
#ifndef NOMINMAX
#define NOMINMAX
#endif
#ifndef WIN32_LEAN_AND_MEAN
#define WIN32_LEAN_AND_MEAN
#endif
#include <windows.h>
#include <psapi.h>
#ifdef _MSC_VER
#pragma comment(lib, "psapi.lib")
#endif
#elif defined(__APPLE__)
#include <mach/mach.h>
#include <sys/sysctl.h>
#else
#include <unistd.h>
#endif
#if defined(__linux__) && defined(__GLIBC__)
#include <malloc.h>
#endif
#include "internal.hpp"
#include <NCollection_HArray1.hxx>
#include <Geom2dAPI_Interpolate.hxx>
#include <Precision.hxx>
#include <GeomAPI_ExtremaCurveCurve.hxx>
#include <GeomAdaptor_Curve.hxx>
#include <GCPnts_QuasiUniformDeflection.hxx>
#include <BOPAlgo_Alerts.hxx>
#include <BOPAlgo_BuilderFace.hxx>
#include <BOPTools_AlgoTools2D.hxx>
#include <ShapeAnalysis_Curve.hxx>
#include <BRepAlgo.hxx>
#include <ShapeAnalysis_FreeBounds.hxx>
#include <BRepTopAdaptor_FClass2d.hxx>
#include <GeomAPI_IntCS.hxx>
#include <GeomAPI_IntSS.hxx>
#include <NCollection_HSequence.hxx>

#include <BOPAlgo_MakerVolume.hxx>
#include <BRepAlgoAPI_Common.hxx>
#include <BRepAlgoAPI_Cut.hxx>
#include <BRepAlgoAPI_Fuse.hxx>
#include <BRepAlgoAPI_Section.hxx>
#include <BRepAlgoAPI_Splitter.hxx>
#include <Message_ProgressIndicator.hxx>
#include <Message_ProgressScope.hxx>
#include <BRepBndLib.hxx>
#include <BRepBuilderAPI_Sewing.hxx>
#include <unordered_map>
#include <BRepBuilderAPI_ModifyShape.hxx>
#include <BRepTools_TrsfModification.hxx>
#include <BRepCheck_Analyzer.hxx>
#include <Geom2d_BSplineCurve.hxx>
#include <Geom2d_TrimmedCurve.hxx>
#include <Geom2dConvert.hxx>
#include <GeomConvert.hxx>
#include <BRepBuilderAPI_GTransform.hxx>
#include <BRepBuilderAPI_MakeFace.hxx>
#include <BRepBuilderAPI_Transform.hxx>
#include <BRepGProp.hxx>
#include <BRepPrimAPI_MakeBox.hxx>
#include <BRepPrimAPI_MakePrism.hxx>
#include <OSD_Parallel.hxx>
#include <BRep_Tool.hxx>
#include <Geom2d_Curve.hxx>
#include <GProp_GProps.hxx>
#include <Geom_CylindricalSurface.hxx>
#include <Geom_Line.hxx>
#include <Geom_Plane.hxx>
#include <Geom_Surface.hxx>
#include <TopExp.hxx>
#include <TopoDS.hxx>
#include <BRepOffsetAPI_NormalProjection.hxx>
#include <BRepProj_Projection.hxx>
#include <Bnd_Box.hxx>
#include <math_Gauss.hxx>
#include <math_Jacobi.hxx>
#include <math_Matrix.hxx>
#include <math_Vector.hxx>
#include <BndLib_Add3dCurve.hxx>
#include <GeomLib_IsPlanarSurface.hxx>
#include <Geom_BSplineCurve.hxx>
#include <Geom_BezierCurve.hxx>
#include <Geom_ElementarySurface.hxx>
#include <Geom_SweptSurface.hxx>
#include <Geom_RectangularTrimmedSurface.hxx>
#include <GeomAdaptor_Surface.hxx>
#include <ShapeUpgrade_UnifySameDomain.hxx>
#include <TopExp_Explorer.hxx>
#include <gp_GTrsf.hxx>
#include <gp_Trsf.hxx>

#include <BRepAdaptor_Curve.hxx>
#include <NCollection_Array1.hxx>
#include <BRepLib.hxx>
#include <BOPTools_AlgoTools.hxx>
#include <IntCurvesFace_Intersector.hxx>
#include <IntCurvesFace_ShapeIntersector.hxx>
#include <IntTools_Context.hxx>
#include <GeomAPI_ProjectPointOnSurf.hxx>
#include <BRepClass3d_SolidClassifier.hxx>
#include <BRepGProp_Domain.hxx>
#include <BRepGProp_Face.hxx>
#include <BRepGProp_Vinert.hxx>
#include <BOPTools_AlgoTools3D.hxx>
#include <BOPAlgo_Builder.hxx>
#include <TopAbs.hxx>
#include <TopoDS_Iterator.hxx>
#include <gp_Cylinder.hxx>
#include <gp_Lin.hxx>
#include <ElSLib.hxx>
#include <GeomProjLib.hxx>
#include <BRepFeat_SplitShape.hxx>
#include <Geom_TrimmedCurve.hxx>
#include <BRepTools_History.hxx>
#include <BRepTools_Modification.hxx>
#include <BRepTools_Modifier.hxx>
#include <Geom_SurfaceOfRevolution.hxx>
#include <ShapeCustom_SweptToElementary.hxx>
#include <GeomConvert_SurfToAnaSurf.hxx>
#include <ShapeAnalysis_Surface.hxx>
#include <ShapeBuild_ReShape.hxx>
#include <ShapeFix_Face.hxx>
#include <ShapeFix_FixSmallFace.hxx>
#include <Geom_BSplineSurface.hxx>
#include <Geom_BezierSurface.hxx>
#include <BRepTools.hxx>
#include <BRepAdaptor_Surface.hxx>
#include <BRepBuilderAPI_MakeVertex.hxx>
#include <BRepExtrema_DistShapeShape.hxx>
#include <BRepClass_FaceClassifier.hxx>
#include <BRepTools_ReShape.hxx>
#include <Geom_Circle.hxx>
#include <Geom_SurfaceOfLinearExtrusion.hxx>
#include <gp_Ax2d.hxx>
#include <gp_Trsf2d.hxx>
#include <gp_Vec2d.hxx>
#include <Geom2d_Line.hxx>
#include <Geom2dAdaptor_Curve.hxx>
#include <math.hxx>
#include <math_Vector.hxx>
#include <BRepBuilderAPI_MakeEdge.hxx>
#include <ShapeFix_Edge.hxx>
#include <ShapeAnalysis_Edge.hxx>
#include <BRep_TEdge.hxx>
#include <BRep_TVertex.hxx>
#include <Geom_Ellipse.hxx>
#include <Geom_Hyperbola.hxx>
#include <GeomAPI_ProjectPointOnCurve.hxx>
#include <BRep_Builder.hxx>
#include <TColStd_PackedMapOfInteger.hxx>
#include <NCollection_DataMap.hxx>
#include <TopTools_ShapeMapHasher.hxx>
#include <TopTools_IndexedMapOfShape.hxx>
#include <deque>
#include <array>
#include <mutex>
#include <condition_variable>
#include <memory>
#include <optional>
#include <algorithm>
#include <limits>
#include <ElCLib.hxx>
#include <GCPnts_AbscissaPoint.hxx>
#include <BOPDS_DS.hxx>
#include <BOPAlgo_PaveFiller.hxx>
#include <ShapeFix_ShapeTolerance.hxx>
#include <TopoDS_Compound.hxx>
#include <BRepMesh_IncrementalMesh.hxx>
#include <IMeshData_Status.hxx>
#include <IMeshTools_Parameters.hxx>
#include <BRepBuilderAPI_Copy.hxx>
#include <Geom_SphericalSurface.hxx>
#include <Geom_ToroidalSurface.hxx>
#include <BRepTools_WireExplorer.hxx>
#include <Geom_ConicalSurface.hxx>
#include <BRepExtrema_SelfIntersection.hxx>
#include <BRepExtrema_ShapeProximity.hxx>
#include <TopoDS_Wire.hxx>
#include <NCollection_IndexedDataMap.hxx>
#include <functional>
#include <set>
#include <numeric>
#include <map>
#include <TopoDS_Shell.hxx>
#include <TopoDS_Solid.hxx>
#include <atomic>

namespace noshape {

// The machine's physical memory in MB (0 when unknown).
static uint64_t physical_memory_mb()
{
#if defined(_WIN32)
  MEMORYSTATUSEX m;
  m.dwLength = sizeof m;
  return GlobalMemoryStatusEx(&m) ? (uint64_t)(m.ullTotalPhys >> 20) : 0;
#elif defined(__APPLE__)
  uint64_t size = 0;
  size_t   len  = sizeof size;
  return sysctlbyname("hw.memsize", &size, &len, nullptr, 0) == 0 ? size >> 20 : 0;
#else
  const long pages = sysconf(_SC_PHYS_PAGES), page = sysconf(_SC_PAGESIZE);
  return pages > 0 && page > 0 ? ((uint64_t)pages * (uint64_t)page) >> 20 : 0;
#endif
}

// The process's resident memory in bytes (0 when unknown).
static size_t resident_bytes()
{
#if defined(_WIN32)
  PROCESS_MEMORY_COUNTERS c;
  return GetProcessMemoryInfo(GetCurrentProcess(), &c, sizeof c) ? (size_t)c.WorkingSetSize : 0;
#elif defined(__APPLE__)
  mach_task_basic_info_data_t info;
  mach_msg_type_number_t      n = MACH_TASK_BASIC_INFO_COUNT;
  return task_info(mach_task_self(), MACH_TASK_BASIC_INFO, (task_info_t)&info, &n) == KERN_SUCCESS ? (size_t)info.resident_size : 0;
#else
  FILE* f = std::fopen("/proc/self/statm", "r");
  if (f == nullptr)
    return 0;
  long size = 0, resident = 0;
  const int got = std::fscanf(f, "%ld %ld", &size, &resident);
  std::fclose(f);
  return got == 2 ? (size_t)resident * (size_t)sysconf(_SC_PAGESIZE) : 0;
#endif
}

namespace {

using HHist = occ::handle<BRepTools_History>;

// The thread's cancel flag (set_thread_cancel): a Rust AtomicBool, read by
// the booleans' progress indicator so a stale regeneration stops inside OCCT.
thread_local const std::atomic<bool>* t_cancel = nullptr;

bool cancelled(const std::atomic<bool>* flag)
{
  return flag != nullptr && flag->load(std::memory_order_relaxed);
}

// Memory budget of one boolean (lead 10-25, the user's Diamond knurl: 148
// crossing helical tools took 17 GB and ran on): the process's resident
// memory may grow by this much while an operation builds, then the
// operation stops with an error. Set from Rust before each boolean
// (NOSHAPE_BOOLEAN_MEMORY_MB, default set_memory_budget_mb's: std::getenv on Windows reads the
// CRT's copy of the environment and misses changes made after startup).
std::atomic<uint64_t> g_memory_budget_mb{8192};

size_t memory_budget() { return (size_t)g_memory_budget_mb.load() << 20; }

// With NOSHAPE_WORK_TRACE: an operation's growth (sampled every 50 ms) when past 128 MB, to see how far the
// budget is from real work.
void trace_growth(const char* what, size_t peak)
{
  static const bool on = std::getenv("NOSHAPE_WORK_TRACE") != nullptr;
  if (on && peak >= (size_t(128) << 20))
    std::fprintf(stderr, "%s: %zu MB growth (budget %zu MB)\n", what, peak >> 20, memory_budget() >> 20);
}

// Set when an operation ran out of its budget (also on a pool thread); the
// operation then fails (fail_if_cancelled) instead of trying another way.
std::atomic<bool> g_over_budget{false};

// Stops a build when the thread's cancel flag is set or when the process
// grew past the memory budget since the build started (checked every 50
// ms). It shows nothing.
class CancelIndicator : public Message_ProgressIndicator
{
public:
  explicit CancelIndicator(const std::atomic<bool>* flag) : myFlag(flag), myStart(resident_bytes()) {}
  // (With NOSHAPE_KERNEL_PROFILE: the time to here goes to the step OCCT last showed.)
  ~CancelIndicator() override
  {
    Show(nullptr);
    trace_growth("occt build", myPeak);
  }
  bool UserBreak() override
  {
    if (work_step() || (t_work != nullptr && t_work->hit) || budget_spent() || cancelled(myFlag) || myOver)
      return true;
    const auto now = std::chrono::steady_clock::now();
    // (A CPU clock is a system call: every 5 ms.)
    if (myDeadline != nullptr && now - myDeadlineChecked >= std::chrono::milliseconds(5))
    {
      myDeadlineChecked = now;
      if (deadline_now(*myDeadline) > myDeadline->at)
      {
        myDeadline->hit.store(true);
        return true;
      }
    }
    if (now - myChecked < std::chrono::milliseconds(50))
      return false;
    myChecked = now;
    const size_t rss = resident_bytes();
    if (rss > myStart)
      myPeak = std::max(myPeak, rss - myStart);
    if (rss > myStart && rss - myStart > memory_budget())
    {
      myOver = true;
      g_over_budget.store(true);
    }
    return myOver;
  }
  // With NOSHAPE_KERNEL_PROFILE: each of OCCT's named steps' time (from one progress report to the next, to the
  // innermost named step shown), as "occt: <step>".
  void Show(const Message_ProgressScope& scope, const bool) override { Show(&scope); }

private:
  void Show(const Message_ProgressScope* scope)
  {
    if (!kernel_profile_on())
      return;
    const char* name = nullptr;
    for (const Message_ProgressScope* s = scope; s != nullptr && name == nullptr; s = s->Parent())
      name = s->Name();
    const std::lock_guard<std::mutex> g(myStepLock);
    const auto                        now = kernel_profile_now();
    if (!myStep.empty())
      kernel_profile_add_named(("occt: " + myStep).c_str(), now - myStepStart);
    myStepStart = now;
    myStep      = name != nullptr ? name : "";
  }

  const std::atomic<bool>*              myFlag;
  Deadline*                             myDeadline = t_deadline;
  size_t                                myStart;
  size_t                                myPeak = 0;
  bool                                  myOver = false;
  std::chrono::steady_clock::time_point myChecked = std::chrono::steady_clock::now();
  std::mutex                            myStepLock;
  std::string                           myStep;
  std::chrono::steady_clock::duration   myStepStart{};
  std::chrono::steady_clock::time_point myDeadlineChecked{};
};

} // namespace

// A progress indicator for an OCCT build that takes one: stopped by the
// thread's cancel flag, the memory budget and a budget's deadline.
occ::handle<Message_ProgressIndicator> new_cancel_indicator()
{
  return new CancelIndicator(t_cancel);
}

// OCCT patch 0007's hook (blend walking, the fillet builder's stripes and
// vertices, Draft's faces; they take no progress indicator): the deadline of
// a budget off Linux has passed, or the thread's cancel flag is set.
ScaledInputs::ScaledInputs(double k)
{
  S.SetScale(gp_Pnt(0, 0, 0), k);
  Sinv.SetScale(gp_Pnt(0, 0, 0), 1.0 / k);
}

TopoDS_Shape ScaledInputs::scale(const TopoDS_Shape& x)
{
  const TopLoc_Location l    = x.Location();
  const TopoDS_Shape    base = x.Located(TopLoc_Location()).Oriented(TopAbs_FORWARD);
  int                   j    = 0;
  if (const int* found = index.Seek(base))
    j = *found;
  else
  {
    BRepBuilderAPI_Transform tr(base, S, true);
    if (!tr.IsDone())
      fail_op("scaling a Boolean input failed");
    Entry e;
    e.copy = tr.Shape();
    for (TopAbs_ShapeEnum k : {TopAbs_SOLID, TopAbs_FACE, TopAbs_EDGE, TopAbs_VERTEX})
      TopExp::MapShapes(base, k, e.subs);
    for (int i = 1; i <= e.subs.Extent(); ++i)
      e.images.push_back(tr.ModifiedShape(e.subs(i)));
    entries.push_back(std::move(e));
    j = (int)entries.size() - 1;
    index.Bind(base, j);
  }
  const Entry&          e = entries[(size_t)j];
  const TopLoc_Location k(S * l.Transformation() * Sinv);
  for (TopAbs_ShapeEnum t : {TopAbs_SOLID, TopAbs_FACE, TopAbs_EDGE, TopAbs_VERTEX})
  {
    ShapeIMap subs;
    TopExp::MapShapes(x, t, subs);
    for (int i = 1; i <= subs.Extent(); ++i)
    {
      const TopoDS_Shape& y = subs(i);
      const int           m = e.subs.FindIndex(y.Located(l.Inverted() * y.Location()));
      if (m == 0)
        continue;
      TopoDS_Shape r = e.images[(size_t)m - 1].Moved(k);
      if (y.Orientation() != e.subs(m).Orientation())
        r.Reverse();
      hist->AddModified(y, r);
    }
  }
  return e.copy.Moved(k).Oriented(x.Orientation());
}

TopoDS_Shape ScaledInputs::unscale(const TopoDS_Shape& r, occ::handle<BRepTools_History>& h) const
{
  BRepBuilderAPI_Transform tr(r, Sinv, true);
  if (!tr.IsDone())
    fail_op("scaling a Boolean result back failed");
  if (h.IsNull())
    h = new BRepTools_History();
  h->Merge(new BRepTools_History(to_list(std::vector<TopoDS_Shape>{r}), tr));
  return tr.Shape();
}

namespace {
// What a pool job's workers take from the thread that launched it (OCCT patch 0010): its cancel flag and CPU
// deadline, so the break hooks stop OCCT's parallel face / face intersections of a cancelled Boolean on the
// pool's threads too.
// The deadline's clock where it is the launching thread's CPU time: that clock and the steady clock when the job
// started (`cpu0`, `wall0`), the job's time counted as the launcher's, which waits for it without using any CPU
// (SECTIONS-AHEAD-HANG: OCCT's sections ahead ran on, the deadline never reached).
// And the launcher's Boolean switches (noshape's Boolean or OCCT's, its sections, the Part Studio's settings:
// brep_thread_settings), so a worker's part runs as the launcher's would: a Shell's two quadric tries, the first on
// whichever thread took it, ran noshape's Boolean on a worker where the launcher had set OCCT's (44 faces against 28,
// as the scheduler picked: macOS and Windows CI, 12-12).
struct PoolContext
{
  const std::atomic<bool>* cancel;
  Deadline*                deadline;
  std::atomic<bool>*       spent;
  double                   cpu0, wall0;
  double                   left; // CPU seconds until the launcher's budget would jump (-1: it has none)
  const PoolContext*       clock;
  uint32_t                 settings;
  WorkBudget*              work; // (when put back, the thread's own)
};
thread_local PoolContext        t_pool_context{nullptr, nullptr, nullptr, 0, 0, -1, nullptr, 0, nullptr};
thread_local const PoolContext* t_pool_clock = nullptr; // the job this thread is running a part of
} // namespace

extern "C" void* noshape_pool_capture()
{
  const uint32_t    settings = brep_thread_settings();
  WorkBudget* const work     = t_work;
  if (t_cancel == nullptr && t_deadline == nullptr && t_spent == nullptr && settings == 0 && work == nullptr)
    return nullptr;
  double            left     = -1;
#ifdef __linux__
  if (budget_jmp != nullptr)
    left = std::max(0.0, budget_limit - thread_cpu_seconds());
#endif
  t_pool_context = {t_cancel, t_deadline, t_spent, t_deadline != nullptr ? deadline_now(*t_deadline) : 0, steady_seconds(), left, nullptr, settings, work};
  return &t_pool_context;
}

extern "C" void* noshape_pool_enter(void* context)
{
  if (context == nullptr)
    return nullptr;
  const PoolContext* c  = static_cast<const PoolContext*>(context);
  PoolContext* previous = new PoolContext{t_cancel, t_deadline, t_spent, 0, 0, -1, t_pool_clock, set_brep_thread_settings(c->settings), t_work};
  t_cancel              = c->cancel;
  t_deadline            = c->deadline;
  t_spent               = c->spent;
  t_pool_clock          = c;
  if (c->work != nullptr)
    t_work = c->work;
  return previous;
}

// One thread's share of the job it entered (OCCT patch 0045).
extern "C" void noshape_pool_share(void (*share)(void*), void* arg)
{
#ifdef __linux__
  if (t_pool_clock != nullptr && t_pool_clock->left >= 0)
  {
    const int reason = run_pool_share(t_pool_clock->left, [&] { share(arg); });
    if (reason == 0)
      return;
    if (reason == 1)
    {
      if (t_deadline != nullptr)
        t_deadline->hit.store(true);
      mark_spent();
    }
    throw Standard_ProgramError(reason == 1 ? "a budget ran out in a parallel loop" : "cancelled in a parallel loop");
  }
#endif
  share(arg);
}

extern "C" void noshape_pool_leave(void* previous)
{
  if (previous == nullptr)
    return;
  const PoolContext* p = static_cast<const PoolContext*>(previous);
  t_cancel             = p->cancel;
  t_deadline           = p->deadline;
  t_spent              = p->spent;
  t_pool_clock         = p->clock;
  t_work               = p->work;
  set_brep_thread_settings(p->settings);
  delete p;
}

namespace {
// Where the process's resident memory stood when this thread's noshape Boolean started (0: none running), and
// whether it has grown past the budget since.
thread_local size_t t_rust_rss_start = 0;
thread_local bool   t_rust_over      = false;
thread_local size_t t_rust_peak      = 0;
} // namespace

RustMemoryWatch::RustMemoryWatch() : myPrevious(t_rust_rss_start)
{
  t_rust_rss_start = std::max<size_t>(resident_bytes(), 1);
  t_rust_over      = false;
  t_rust_peak      = 0;
}

RustMemoryWatch::~RustMemoryWatch()
{
  trace_growth("noshape boolean", t_rust_peak);
  t_rust_rss_start = myPrevious;
}

bool RustMemoryWatch::over() { return t_rust_over; }

size_t RustMemoryWatch::budget_mb() { return memory_budget() >> 20; }

thread_local size_t t_memory_limit = 0;

// The process's memory as the system charges it: on a Mac also what it compressed, which isn't resident.
static size_t charged_bytes()
{
#if defined(__APPLE__)
  task_vm_info_data_t    info;
  mach_msg_type_number_t n = TASK_VM_INFO_COUNT;
  if (task_info(mach_task_self(), TASK_VM_INFO, (task_info_t)&info, &n) == KERN_SUCCESS)
    return (size_t)info.phys_footprint;
#endif
  return resident_bytes();
}

void watch_memory(Deadline& d, const Deadline* outer)
{
  static const size_t half = (size_t)(physical_memory_mb() / 2) << 20;
  const size_t        most = half > 0 ? std::min(half, memory_budget()) : memory_budget();
  d.memory_start           = outer != nullptr && outer->memory_start > 0 ? outer->memory_start : charged_bytes();
  d.memory_limit           = t_memory_limit > 0 ? t_memory_limit : most;
}

// The indicator's memory budget is only looked at between OCCT's pairs: one pair of a Shell's slabs filled 10 GB
// (SHELL-NUTS-MEMORY). Looked at five times a second, by whichever thread comes first.
bool over_time_limited_memory(Deadline& d, double now)
{
  double next = d.memory_next.load(std::memory_order_relaxed);
  if (d.memory_start == 0 || now < next || !d.memory_next.compare_exchange_strong(next, now + 0.2))
    return false;
  const size_t has = charged_bytes();
  return has > d.memory_start && has - d.memory_start > d.memory_limit;
}

extern "C" int noshape_exact_work()
{
  WorkBudget* const w = t_work;
  if (w == nullptr || w->exact_limit == 0)
    return 0;
  if (!w->hit && w->exact.fetch_add(1, std::memory_order_relaxed) >= w->exact_limit)
    w->hit = true;
  return w->hit && !w->between ? 1 : 0;
}

extern "C" int noshape_should_break()
{
  if (work_step() || budget_spent())
    return 1;
  Deadline* const d = t_deadline;
  if (cancelled(t_cancel))
    return 1;
  if (t_rust_rss_start != 0)
  {
    // (A process's size is a file read on Linux: every 50 ms.)
    thread_local double next_rss = 0;
    const double        now      = steady_seconds();
    if (!t_rust_over && now >= next_rss)
    {
      next_rss         = now + 0.05;
      const size_t rss = resident_bytes();
      if (rss > t_rust_rss_start)
        t_rust_peak = std::max(t_rust_peak, rss - t_rust_rss_start);
      t_rust_over = rss > t_rust_rss_start && rss - t_rust_rss_start > memory_budget();
    }
    if (t_rust_over)
      return 1;
  }
  if (d == nullptr)
    return 0;
  if (d->hit.load(std::memory_order_relaxed))
    return 1;
  // Called at every math solve (patch 0008): the deadline's CPU clock is a
  // system call, so read once a millisecond (the steady clock is cheap).
  thread_local double next = 0;
  const double        now  = steady_seconds();
  if (now < next)
    return 0;
  next = now + 1e-3;
  if (over_time_limited_memory(*d, now))
  {
    d->hit.store(true);
    return 1;
  }
  const PoolContext* const job = t_pool_clock;
  const double             at  = job != nullptr && job->deadline == d ? std::max(deadline_now(*d), job->cpu0 + (now - job->wall0)) : deadline_now(*d);
  if (at > d->at)
  {
    d->hit.store(true);
    return 1;
  }
  return 0;
}

namespace {

// Build `algo`, stoppable through the thread's cancel flag and the memory
// budget.
// OCCT patch 0001 (BOPAlgo_Builder_3.cxx): the next boolean on this thread,
// if a cut of solids, is built from its faces' classification without the
// split solids of the target and the tools.
extern "C" void noshape_bop_cut_by_faces(bool on);

// Sets it for one scope (cleared on any exit, so later booleans run as usual).
struct CutByFaces
{
  explicit CutByFaces(bool on) { noshape_bop_cut_by_faces(on); }
  ~CutByFaces() { noshape_bop_cut_by_faces(false); }
  CutByFaces(const CutByFaces&)            = delete;
  CutByFaces& operator=(const CutByFaces&) = delete;
};

template <class A> void build_cancellable(A& algo)
{
  occ::handle<CancelIndicator> pi = new CancelIndicator(t_cancel);
  algo.Build(pi->Start());
}

// Build `algo`, stoppable through `flag` (a pool thread has no thread flag)
// and the memory budget; never throws (the caller checks the flags).
template <class A> void build_with(A& algo, const std::atomic<bool>* flag)
{
  occ::handle<CancelIndicator> pi = new CancelIndicator(flag);
  algo.Build(pi->Start());
}

// A cancelled Boolean's builder (its pave filler: most of a big Boolean's memory) freed on a thread of its own, so
// the worker is free at once (freeing the 45 / 45 knurl's took up to a second after the user's cancel).
template <class P> void free_elsewhere(P& p)
{
  try
  {
    std::thread([q = std::move(p)]() mutable { [[maybe_unused]] P r = std::move(q); }).detach();
  }
  catch (...)
  {
    // (No thread: freed by the caller as before.)
  }
}

// Hands what it holds to free_elsewhere when its scope is left after a cancel (the unwinding freed a whole knurl's
// copy, history and unify maps on the worker: half a second after the cancel). Declared after them.
template <class... P> struct FreeIfCancelled
{
  std::tuple<P&...> held;
  explicit FreeIfCancelled(P&... p) : held(p...) {}
  ~FreeIfCancelled()
  {
    if (cancelled(t_cancel))
      std::apply([](auto&... p) { (free_elsewhere(p), ...); }, held);
  }
};

} // namespace

void fail_if_cancelled()
{
  if (cancelled(t_cancel))
    fail_op("cancelled");
  if (g_over_budget.load())
    fail_op("operation stopped: it needed more than " + std::to_string(memory_budget() >> 20) + " MB of memory");
}

namespace {
// BRepTools_History's constructor from an algorithm, stopping on a cancel: on the 45 / 45 knurl's cut it ran
// for seconds over the 50 k argument shapes after the build (each AddGenerated also searches the shape's list
// of modifications), past a cancel.
template <class Algo>
HHist cancellable_history(const std::vector<TopoDS_Shape>& args, Algo& algo)
{
  ShapeIMap all;
  for (const TopoDS_Shape& x : args)
    if (!x.IsNull())
      TopExp::MapShapes(x, all);
  HHist h = new BRepTools_History();
  for (int i = 1; i <= all.Extent(); ++i)
  {
    if ((i & 0xFF) == 0)
      fail_if_cancelled();
    const TopoDS_Shape& s = all(i);
    if (!BRepTools_History::IsSupportedType(s))
      continue;
    if (algo.IsDeleted(s))
      h->Remove(s);
    int k = 0;
    for (const TopoDS_Shape& m : algo.Modified(s))
    {
      if ((++k & 0xFF) == 0)
        fail_if_cancelled();
      h->AddModified(s, m);
    }
    for (const TopoDS_Shape& g : algo.Generated(s))
    {
      if ((++k & 0xFF) == 0)
        fail_if_cancelled();
      h->AddGenerated(s, g);
    }
  }
  return h;
}

void apply_opts(BRepAlgoAPI_BuilderAlgo& a, const BoolOpts& o)
{
  a.SetRunParallel(o.parallel && bop_parallel());
  a.SetUseOBB(o.obb);
  if (o.fuzzy > 0)
    a.SetFuzzyValue(o.fuzzy);
  switch (o.glue)
  {
    case 1:
    case 3: // checked: see op_boolean
      a.SetGlue(BOPAlgo_GlueShift);
      break;
    case 2:
      a.SetGlue(BOPAlgo_GlueFull);
      break;
    default:
      a.SetGlue(BOPAlgo_GlueOff);
  }
  a.SetNonDestructive(true);
  a.SetToFillHistory(true);
}

void check_all(const std::vector<TopoDS_Shape>& v, const char* what)
{
  for (const auto& s : v)
    require_non_null(s, what);
}

std::vector<TopoDS_Shape> concat(const std::vector<TopoDS_Shape>& a,
                                 const std::vector<TopoDS_Shape>& b)
{
  std::vector<TopoDS_Shape> r = a;
  r.insert(r.end(), b.begin(), b.end());
  return r;
}


// NOSHAPE_UNIFY_LOCAL=0: the whole shape always.
bool unify_local_on()
{
  static const bool on = [] {
    const char* v = std::getenv("NOSHAPE_UNIFY_LOCAL");
    return v == nullptr || std::string(v) != "0";
  }();
  return on;
}

// Whether two adjacent faces lie on one surface, or two edges meeting at a
// vertex of only those two lie on one line, i.e. whether
// ShapeUpgrade_UnifySameDomain could change anything. Linear in the shape;
// unifying a shape it would leave unchanged costs seconds on large results
// (a part with 1000 patterned ribs: 14 s). With a scope: only there.
// Whether a B-spline surface's poles lie well off one plane, so the surface can't be planar (a planar one has all its
// poles in its plane): OCCT's planarity check samples the surface (c2-hunting-knife's lofted faces, 12 ms a unify).
bool poles_off_plane(const occ::handle<Geom_Surface>& g)
{
  const occ::handle<Geom_BSplineSurface> b = occ::down_cast<Geom_BSplineSurface>(g);
  if (b.IsNull())
    return false;
  const NCollection_Array2<gp_Pnt>& p = b->Poles();
  const gp_Pnt                      p0 = p(p.LowerRow(), p.LowerCol());
  gp_Pnt                            p1 = p0;
  for (int i = p.LowerRow(); i <= p.UpperRow(); ++i)
    for (int j = p.LowerCol(); j <= p.UpperCol(); ++j)
      if (p0.SquareDistance(p(i, j)) > p0.SquareDistance(p1))
        p1 = p(i, j);
  const gp_Vec a(p0, p1);
  const double size = a.Magnitude();
  if (size < 1e-9)
    return false;
  gp_Vec n;
  for (int i = p.LowerRow(); i <= p.UpperRow(); ++i)
    for (int j = p.LowerCol(); j <= p.UpperCol(); ++j)
    {
      const gp_Vec c = a.Crossed(gp_Vec(p0, p(i, j)));
      if (c.SquareMagnitude() > n.SquareMagnitude())
        n = c;
    }
  if (n.Magnitude() < 1e-3 * size * size)
    return false;
  n.Normalize();
  for (int i = p.LowerRow(); i <= p.UpperRow(); ++i)
    for (int j = p.LowerCol(); j <= p.UpperCol(); ++j)
      if (std::abs(gp_Vec(p0, p(i, j)).Dot(n)) > std::max(1e-3 * size, 1e-4))
        return true;
  return false;
}

// Two planar faces sharing an edge whose normals differ by more than 1e-9 rad still lie on one plane when, across
// both (each one's vertices on the other's plane, the tilt over their box), they part by no more than live's zero
// length (1e-8 m): a face through STL Mesh points (float coordinates) beside its exact copy (asm-scissor-lift
// 264eb3's Linear pattern 1: three tab tops 3e-7 rad off WAGO's face).
bool planes_meet_within_zero_length(const TopoDS_Face& a, const gp_Pln& pa, const TopoDS_Face& b, const gp_Pln& pb, bool either_way)
{
  double ang = pa.Axis().Direction().Angle(pb.Axis().Direction());
  if (either_way)
    ang = std::min(ang, M_PI - ang);
  if (ang > 1e-5)
    return false;
  const auto on = [](const TopoDS_Face& f, const gp_Pln& p) {
    for (TopExp_Explorer x(f, TopAbs_VERTEX); x.More(); x.Next())
      if (p.Distance(BRep_Tool::Pnt(TopoDS::Vertex(x.Current()))) > 1e-8)
        return false;
    return true;
  };
  Bnd_Box box;
  BRepBndLib::Add(a, box, false);
  BRepBndLib::Add(b, box, false);
  return !box.IsVoid() && ang * std::sqrt(box.SquareExtent()) <= 1e-8 && on(a, pb) && on(b, pa);
}

bool same_domain_candidates(const TopoDS_Shape& s, const UnifyScope* sc = nullptr)
{
  const TopoDS_Shape& where = sc != nullptr ? TopoDS_Shape(sc->faces) : s;
  ShapeAncMap         ef;
  unique_ancestors(where, TopAbs_EDGE, TopAbs_FACE, ef);
  auto plane_of = [](const TopoDS_Face& f, gp_Pln& pl) {
    TopLoc_Location                 loc;
    const occ::handle<Geom_Surface> g = BRep_Tool::Surface(f, loc);
    occ::handle<Geom_Plane>         p = occ::down_cast<Geom_Plane>(g);
    if (p.IsNull())
      return false;
    pl = p->Pln().Transformed(loc.Transformation());
    return true;
  };
  NCollection_DataMap<const Standard_Transient*, bool> planarity;
  auto planar = [&](const occ::handle<Geom_Surface>& g) {
    if (const bool* known = planarity.Seek(g.get()))
      return *known;
    const bool r = !poles_off_plane(g) && GeomLib_IsPlanarSurface(g, Precision::Confusion()).IsPlanar();
    planarity.Bind(g.get(), r);
    return r;
  };
  for (int i = 1; i <= ef.Extent(); ++i)
  {
    const ShapeList& fs = ef(i);
    if (fs.Extent() != 2)
      continue;
    const TopoDS_Face a = TopoDS::Face(fs.First()), b = TopoDS::Face(fs.Last());
    TopLoc_Location   la, lb;
    const occ::handle<Geom_Surface> ga = BRep_Tool::Surface(a, la), gb = BRep_Tool::Surface(b, lb);
    if (ga == gb && la.IsEqual(lb))
      return true;
    gp_Pln pa, pb;
    const bool planar_a = plane_of(a, pa), planar_b = plane_of(b, pb);
    if (planar_a && planar_b)
    {
      if ((pa.Axis().Direction().IsParallel(pb.Axis().Direction(), 1e-9) && pa.Distance(pb.Location()) < 1e-7) ||
          planes_meet_within_zero_length(a, pa, b, pb, true))
        return true;
      continue;
    }
    if (planar_a || planar_b)
      continue;
    // Two curved faces: the same kind of surface may be one domain. Free-form ones (B-splines, ...) on different
    // surfaces only if both are planar: USD's IsSameDomain (the knurl's 10k B-spline faces made every unify of it
    // run a USD that merges nothing).
    if (ga->DynamicType() == gb->DynamicType())
    {
      if (ga->IsKind(STANDARD_TYPE(Geom_ElementarySurface)) || ga->IsKind(STANDARD_TYPE(Geom_SweptSurface)) ||
          ga->IsKind(STANDARD_TYPE(Geom_RectangularTrimmedSurface)))
        return true;
      if (planar(ga) && planar(gb))
        return true;
    }
  }
  // Collinear edges that could merge: a vertex shared by exactly two
  // straight edges on one line.
  ShapeAncMap ve;
  unique_ancestors(where, TopAbs_VERTEX, TopAbs_EDGE, ve);
  for (int i = 1; i <= ve.Extent(); ++i)
  {
    const ShapeList& es = ve(i);
    if (es.Extent() != 2 || (sc != nullptr && !sc->seeds.Contains(ve.FindKey(i))))
      continue;
    // (Their curves as stored and their locations once: the located curve taken from BRep_Tool::Curve(e, f, l) moved
    // again by the location put an edge in a located shape off its line, c2-sm-louver's Extrude 3, whose sheet's edge
    // then stayed in three. Through trims too.)
    double                  f1, l1, f2, l2;
    TopLoc_Location         l1o, l2o;
    occ::handle<Geom_Curve> c1 = BRep_Tool::Curve(TopoDS::Edge(es.First()), l1o, f1, l1);
    occ::handle<Geom_Curve> c2 = BRep_Tool::Curve(TopoDS::Edge(es.Last()), l2o, f2, l2);
    if (c1.IsNull() || c2.IsNull())
      continue;
    while (const auto t = occ::down_cast<Geom_TrimmedCurve>(c1))
      c1 = t->BasisCurve();
    while (const auto t = occ::down_cast<Geom_TrimmedCurve>(c2))
      c2 = t->BasisCurve();
    occ::handle<Geom_Line> a = occ::down_cast<Geom_Line>(c1), b = occ::down_cast<Geom_Line>(c2);
    if (a.IsNull() != b.IsNull())
      continue;
    if (a.IsNull())
    {
      // USD joins circles of one circle and straight B-splines / Beziers (two poles) only.
      auto straight = [](const occ::handle<Geom_Curve>& c) {
        const occ::handle<Geom_BSplineCurve> b = occ::down_cast<Geom_BSplineCurve>(c);
        const occ::handle<Geom_BezierCurve>  z = occ::down_cast<Geom_BezierCurve>(c);
        return b.IsNull() && z.IsNull() ? true : (!b.IsNull() ? b->NbPoles() : z->NbPoles()) == 2;
      };
      if (c1->DynamicType() == c2->DynamicType() && straight(c1) && straight(c2))
        return true;
      continue;
    }
    const gp_Lin la = a->Lin().Transformed(l1o.Transformation()), lb = b->Lin().Transformed(l2o.Transformation());
    if (la.Direction().IsParallel(lb.Direction(), 1e-9) && la.Distance(lb.Location()) < 1e-7)
      return true;
  }
  return false;
}

// A planar face's plane, its normal along the face's outside (the face's
// orientation applied).
bool outer_plane(const TopoDS_Face& f, gp_Pln& pl)
{
  TopLoc_Location                 loc;
  const occ::handle<Geom_Plane>   p = occ::down_cast<Geom_Plane>(BRep_Tool::Surface(f, loc));
  if (p.IsNull())
    return false;
  pl = p->Pln().Transformed(loc.Transformation());
  if (f.Orientation() == TopAbs_REVERSED)
    pl = gp_Pln(gp_Ax3(pl.Location(), pl.Axis().Direction().Reversed(), pl.XAxis().Direction()));
  return true;
}

// Points along an edge in its orientation (`n` samples, its end excluded).
void edge_samples(const TopoDS_Edge& e, int n, std::vector<gp_Pnt>& out)
{
  BRepAdaptor_Curve c(e);
  const double      f = c.FirstParameter(), l = c.LastParameter();
  const bool        rev = e.Orientation() == TopAbs_REVERSED;
  for (int i = 0; i < n; ++i)
  {
    const double u = (double)i / n;
    out.push_back(c.Value(rev ? l + (f - l) * u : f + (l - f) * u));
  }
}

// What UnifySameDomain does for planes, in linear time: each connected
// group of coplanar, same-facing planar faces becomes one face bounded by
// the group's boundary edges (wires walked through a vertex map), then
// chains of collinear straight edges through vertices of only those two
// edges become one edge. Groups it can't rebuild simply (a vertex where the
// boundary touches itself, seam edges, more than one outer loop) and
// curved faces are left to UnifySameDomain. UnifySameDomain re-fixes every
// merged face, O(edges²) per face: 3.6 s for 1000 full-width fins, whose
// side faces merge into two combs of 6000 edges.
TopoDS_Shape merge_planar(const TopoDS_Shape& s, HHist& hist, const UnifyScope* sc = nullptr, UnifyScope* next = nullptr)
{
  // With a scope: its faces only (the groups are there), its seeds' edges.
  const TopoDS_Shape& where = sc != nullptr ? TopoDS_Shape(sc->faces) : s;
  std::unique_ptr<KernelTimer> lap = std::make_unique<KernelTimer>("merge.maps");
  ShapeIMap           faces;
  TopExp::MapShapes(where, TopAbs_FACE, faces);
  const int           nf = faces.Extent();
  std::vector<char>   planar((size_t)nf + 1, 0);
  std::vector<gp_Pln> pl((size_t)nf + 1);
  for (int i = 1; i <= nf; ++i)
  {
    if ((i & 0xFF) == 0)
      fail_if_cancelled();
    planar[(size_t)i] = outer_plane(TopoDS::Face(faces(i)), pl[(size_t)i]);
  }
  ShapeAncMap ef;
  unique_ancestors(where, TopAbs_EDGE, TopAbs_FACE, ef);
  std::vector<int> up((size_t)nf + 1);
  for (int i = 0; i <= nf; ++i)
    up[(size_t)i] = i;
  std::function<int(int)> root = [&](int i) { return up[(size_t)i] == i ? i : up[(size_t)i] = root(up[(size_t)i]); };
  for (int i = 1; i <= ef.Extent(); ++i)
  {
    const ShapeList& fs = ef(i);
    if (fs.Extent() != 2 || kept_edge(ef.FindKey(i)))
      continue;
    const int a = faces.FindIndex(fs.First()), b = faces.FindIndex(fs.Last());
    if (a == b || !planar[(size_t)a] || !planar[(size_t)b])
      continue;
    const gp_Pln &pa = pl[(size_t)a], &pb = pl[(size_t)b];
    if ((pa.Axis().Direction().IsEqual(pb.Axis().Direction(), 1e-9) && pa.Distance(pb.Location()) < 1e-7) ||
        planes_meet_within_zero_length(TopoDS::Face(faces(a)), pa, TopoDS::Face(faces(b)), pb, false))
      up[(size_t)root(a)] = root(b);
  }
  std::map<int, std::vector<int>> groups;
  for (int i = 1; i <= nf; ++i)
    groups[root(i)].push_back(i);
  fail_if_cancelled();
  lap = std::make_unique<KernelTimer>("merge.groups");
  occ::handle<BRepTools_ReShape> rs = new BRepTools_ReShape();
  // As UnifySameDomain records it: every merged face modified into the new
  // one, inner edges and vertices removed.
  HHist                          h = new BRepTools_History();
  std::vector<TopoDS_Shape>      gone; // inner edges and vertices of merged groups
  bool                           any = false;
  // Face -> the merged face it became (null: merged into another's).
  NCollection_DataMap<TopoDS_Shape, TopoDS_Shape, TopTools_ShapeMapHasher> merged_into;
  BRep_Builder                   B;
  for (const auto& [r, g] : groups)
  {
    if (g.size() < 2)
      continue;
    fail_if_cancelled();
    // The group's edges as the faces use them (orientations composed with
    // the faces': all face the same way), and how often.
    ShapeIMap        em;
    std::vector<int> count;
    std::vector<TopoDS_Edge> oriented;
    bool             ok = true;
    for (int fi : g)
      for (TopExp_Explorer ex(faces(fi), TopAbs_EDGE); ex.More(); ex.Next())
      {
        const int k = em.Add(ex.Current());
        if (k > (int)count.size())
        {
          count.push_back(0);
          oriented.push_back(TopoDS::Edge(ex.Current()));
        }
        ++count[(size_t)k - 1];
        if (count[(size_t)k - 1] == 2 && ex.Current().Orientation() == oriented[(size_t)k - 1].Orientation())
          ok = false; // the same edge twice the same way: a seam
        if (count[(size_t)k - 1] > 2 || BRep_Tool::Degenerated(TopoDS::Edge(ex.Current())))
          ok = false;
      }
    if (!ok)
      continue;
    // The boundary: edges used once, walked into loops by their oriented
    // start vertex.
    NCollection_IndexedDataMap<TopoDS_Shape, std::vector<int>, TopTools_ShapeMapHasher> from;
    std::vector<int> boundary;
    for (int k = 0; k < (int)count.size(); ++k)
      if (count[(size_t)k] == 1)
      {
        boundary.push_back(k);
        const TopoDS_Vertex v = TopExp::FirstVertex(oriented[(size_t)k], true);
        const int           j = from.Add(v, {});
        from(j).push_back(k);
      }
    for (int j = 1; j <= from.Extent() && ok; ++j)
      ok = from(j).size() == 1; // the boundary touches itself here
    if (!ok || boundary.empty())
      continue;
    std::vector<char>                     used(count.size(), 0);
    std::vector<std::vector<TopoDS_Edge>> loops;
    for (int k0 : boundary)
    {
      if (used[(size_t)k0])
        continue;
      std::vector<TopoDS_Edge> loop;
      int                      k = k0;
      while (ok && !used[(size_t)k])
      {
        used[(size_t)k] = 1;
        loop.push_back(oriented[(size_t)k]);
        const TopoDS_Vertex end = TopExp::LastVertex(oriented[(size_t)k], true);
        const std::vector<int>* next = from.Seek(end);
        if (next == nullptr)
          ok = false;
        else
          k = (*next)[0];
      }
      if (!ok || k != k0)
      {
        ok = false;
        break;
      }
      loops.push_back(std::move(loop));
    }
    if (!ok)
      continue;
    // Outer loop: counterclockwise about the outside normal.
    const gp_Pln& p = pl[(size_t)g[0]];
    const gp_Ax3  ax = p.Position();
    std::vector<double> area;
    for (const auto& loop : loops)
    {
      std::vector<gp_Pnt> pts;
      for (const TopoDS_Edge& e : loop)
      {
        TopLoc_Location loc;
        double          f, l;
        const occ::handle<Geom_Curve> c = BRep_Tool::Curve(e, loc, f, l);
        edge_samples(e, !c.IsNull() && c->IsKind(STANDARD_TYPE(Geom_Line)) ? 1 : 16, pts);
      }
      double a = 0;
      for (size_t i = 0; i < pts.size(); ++i)
      {
        const gp_Vec d0(ax.Location(), pts[i]), d1(ax.Location(), pts[(i + 1) % pts.size()]);
        const double u0 = d0.Dot(ax.XDirection()), v0 = d0.Dot(ax.YDirection());
        const double u1 = d1.Dot(ax.XDirection()), v1 = d1.Dot(ax.YDirection());
        a += u0 * v1 - u1 * v0;
      }
      // gp_Ax3 may be left-handed: then (X, Y) turn the other way about the normal.
      area.push_back(ax.Direct() ? a : -a);
    }
    int outer = -1, outers = 0;
    for (size_t i = 0; i < area.size(); ++i)
      if (area[i] > 0)
        outer = (int)i, ++outers;
    if (outers != 1)
      continue;
    // The merged face on the surface of the group's face with the most edges
    // (its edges' pcurves are there already: the 400-fin plate's front face
    // has 800), in its orientation.
    int lead = g[0], most = -1;
    for (int fi : g)
    {
      int n = 0;
      for (TopExp_Explorer ex(faces(fi), TopAbs_EDGE); ex.More(); ex.Next())
        ++n;
      if (n > most)
        most = n, lead = fi;
    }
    const TopoDS_Face& f0  = TopoDS::Face(faces(lead));
    const bool         rev = f0.Orientation() == TopAbs_REVERSED;
    TopLoc_Location    loc;
    const occ::handle<Geom_Surface>& surf = BRep_Tool::Surface(f0, loc);
    TopoDS_Face        nf_;
    B.MakeFace(nf_, surf, loc, BRep_Tool::Tolerance(f0));
    auto add_loop = [&](const std::vector<TopoDS_Edge>& loop) {
      TopoDS_Wire w;
      B.MakeWire(w);
      for (const TopoDS_Edge& e : loop)
        B.Add(w, rev ? e.Reversed() : TopoDS_Shape(e));
      w.Closed(true);
      B.Add(nf_, w);
    };
    add_loop(loops[(size_t)outer]);
    for (size_t i = 0; i < loops.size(); ++i)
      if ((int)i != outer)
        add_loop(loops[i]);
    for (const auto& loop : loops)
      for (const TopoDS_Edge& e : loop)
      {
        double f, l;
        bool   stored = false;
        BRep_Tool::CurveOnSurface(e, surf, loc, f, l, &stored);
        if (!stored)
          BRepLib::BuildPCurveForEdgeOnPlane(e, nf_);
      }
    if (rev)
      nf_.Reverse();
    rs->Replace(faces(g[0]), nf_);
    for (size_t i = 1; i < g.size(); ++i)
      rs->Remove(faces(g[i]));
    merged_into.Bind(faces(g[0]), nf_);
    for (size_t i = 1; i < g.size(); ++i)
      merged_into.Bind(faces(g[i]), TopoDS_Shape());
    for (int fi : g)
      h->AddModified(faces(fi), nf_);
    // Inner edges, and vertices only they used, disappear.
    ShapeIMap kept_v;
    for (int k : boundary)
    {
      kept_v.Add(TopExp::FirstVertex(oriented[(size_t)k]));
      kept_v.Add(TopExp::LastVertex(oriented[(size_t)k]));
    }
    for (int k = 0; k < (int)count.size(); ++k)
      if (count[(size_t)k] == 2)
      {
        gone.push_back(em(k + 1));
        for (const TopoDS_Vertex& v : {TopExp::FirstVertex(oriented[(size_t)k]), TopExp::LastVertex(oriented[(size_t)k])})
          if (!kept_v.Contains(v))
            gone.push_back(v);
      }
    any = true;
  }
  fail_if_cancelled();
  lap            = std::make_unique<KernelTimer>("merge.rebuild");
  TopoDS_Shape r = s;
  // One solid of one shell: the shell rebuilt with the merged faces (ReShape
  // copied the whole part: most of the time on the 400-fin plate).
  TopoDS_Shape solid, shell;
  int          nsolid = 0, nshell = 0;
  for (TopExp_Explorer e(s, TopAbs_SOLID); e.More(); e.Next(), ++nsolid)
    solid = e.Current();
  if (nsolid == 1 && s.ShapeType() == TopAbs_SOLID)
    for (TopoDS_Iterator it(solid); it.More(); it.Next(), ++nshell)
      shell = it.Value();
  if (any && nshell == 1 && shell.ShapeType() == TopAbs_SHELL)
  {
    TopoDS_Shell ns;
    B.MakeShell(ns);
    for (TopoDS_Iterator it(shell); it.More(); it.Next())
    {
      const TopoDS_Shape* m = merged_into.Seek(it.Value());
      if (m == nullptr)
        B.Add(ns, it.Value());
      else if (!m->IsNull())
        B.Add(ns, *m);
    }
    ns.Closed(shell.Closed());
    TopoDS_Solid so;
    B.MakeSolid(so);
    B.Add(so, ns); // (the faces as the shell's iterator gives them: already in the solid's orientation)
    r = so;
    for (const TopoDS_Shape& x : gone)
      if (!h->IsRemoved(x))
        h->Remove(x);
    if (hist.IsNull())
      hist = new BRepTools_History();
    hist->Merge(h);
  }
  else if (any)
  {
    r = rs->Apply(s);
    for (const TopoDS_Shape& x : gone)
      if (!h->IsRemoved(x))
        h->Remove(x);
    if (hist.IsNull())
      hist = new BRepTools_History();
    hist->Merge(h);
  }
  // The scope's faces as they are now, and its seeds with the vertices of
  // the inner edges gone.
  TopoDS_Compound where2;
  ShapeIMap       seeds2;
  if (sc != nullptr)
  {
    B.MakeCompound(where2);
    for (TopoDS_Iterator it(sc->faces); it.More(); it.Next())
    {
      const TopoDS_Shape* m = merged_into.Seek(it.Value());
      if (m == nullptr)
        B.Add(where2, it.Value());
      else if (!m->IsNull())
        B.Add(where2, m->Oriented(it.Value().Orientation()));
    }
    seeds2 = sc->seeds;
    for (const TopoDS_Shape& x : gone)
      if (x.ShapeType() == TopAbs_EDGE)
        for (TopExp_Explorer v(x, TopAbs_VERTEX); v.More(); v.Next())
          seeds2.Add(v.Current());
    if (next != nullptr)
    {
      next->faces = where2;
      next->seeds = seeds2;
    }
  }
  // Collinear straight edges through vertices of only those two.
  fail_if_cancelled();
  lap = std::make_unique<KernelTimer>("merge.edges");
  if (sc != nullptr && std::getenv("NOSHAPE_BOOL_DEBUG"))
  {
    int n = 0;
    for (TopoDS_Iterator it(where2); it.More(); it.Next())
      ++n;
    std::fprintf(stderr, "unify scope: %d faces, %d seeds\n", n, seeds2.Extent());
  }
  ShapeAncMap ve, ef2;
  unique_ancestors(sc != nullptr ? TopoDS_Shape(where2) : r, TopAbs_VERTEX, TopAbs_EDGE, ve);
  unique_ancestors(sc != nullptr ? TopoDS_Shape(where2) : r, TopAbs_EDGE, TopAbs_FACE, ef2);
  // (Or a curve within 1e-7 m of its chord, as the chord: gamma's Boolean 2 keeps 20 um of a 12 mm round past where
  // it meets a 52 mm line between the same two planes, 1.7e-8 m off it; live's edge is one line.)
  auto line_of = [](const TopoDS_Edge& e, gp_Lin& lin) {
    TopLoc_Location                loc;
    double                         f, l;
    const occ::handle<Geom_Curve>  g = BRep_Tool::Curve(e, loc, f, l);
    const occ::handle<Geom_Line>   c = occ::down_cast<Geom_Line>(g);
    if (!c.IsNull())
    {
      lin = c->Lin().Transformed(loc.Transformation());
      return true;
    }
    if (g.IsNull())
      return false;
    const gp_Pnt a = g->Value(f), b = g->Value(l);
    if (a.Distance(b) <= 1e-7)
      return false;
    const gp_Lin chord(a, gp_Dir(gp_Vec(a, b)));
    for (int i = 1; i < 16; ++i)
      if (chord.Distance(g->Value(f + (l - f) * i / 16)) > 1e-7)
        return false;
    lin = chord.Transformed(loc.Transformation());
    return true;
  };
  auto planar_faces_of = [&](const TopoDS_Shape& e) {
    const ShapeList* fs = ef2.Seek(e);
    if (fs == nullptr || fs->Extent() != 2)
      return false;
    gp_Pln p;
    for (ShapeList::Iterator it(*fs); it.More(); it.Next())
      if (!outer_plane(TopoDS::Face(it.Value()), p))
        return false;
    return true;
  };
  ShapeIMap mergeable; // vertices
  for (int i = 1; i <= ve.Extent(); ++i)
  {
    const ShapeList& es = ve(i);
    if (es.Extent() != 2 || (sc != nullptr && !seeds2.Contains(ve.FindKey(i))) || (t_unify_keep != nullptr && t_unify_keep->Contains(ve.FindKey(i))))
      continue;
    const TopoDS_Edge e1 = TopoDS::Edge(es.First()), e2 = TopoDS::Edge(es.Last());
    gp_Lin l1, l2;
    if (e1.IsSame(e2) || (kept_ends(e1) && kept_ends(e2)) || !line_of(e1, l1) || !line_of(e2, l2))
      continue;
    // One line, or the vertex within 1e-7 m of the line joining the edges' far ends, between them (Rib 1's 0.224 mm
    // piece on from a 8.338 mm one turns 3.2e-5 rad: live joins them).
    const TopoDS_Vertex v       = TopoDS::Vertex(ve.FindKey(i));
    const auto          far_end = [&](const TopoDS_Edge& e) {
      const TopoDS_Vertex f = TopExp::FirstVertex(e);
      return BRep_Tool::Pnt(f.IsSame(v) ? TopExp::LastVertex(e) : f);
    };
    const gp_Pnt pv = BRep_Tool::Pnt(v), pa = far_end(e1), pb = far_end(e2);
    const bool   one_line = l1.Direction().IsParallel(l2.Direction(), 1e-9) && l1.Distance(l2.Location()) <= 1e-7;
    if (!one_line && (pa.Distance(pb) <= 1e-7 || gp_Vec(pv, pa).Dot(gp_Vec(pv, pb)) >= 0 || gp_Lin(pa, gp_Dir(gp_Vec(pa, pb))).Distance(pv) > 1e-7))
      continue;
    const ShapeList *f1 = ef2.Seek(e1), *f2 = ef2.Seek(e2);
    if (f1 == nullptr || f2 == nullptr || f1->Extent() != 2 || f2->Extent() != 2 || !planar_faces_of(e1) || !planar_faces_of(e2))
      continue;
    const bool same = (f1->First().IsSame(f2->First()) && f1->Last().IsSame(f2->Last())) || (f1->First().IsSame(f2->Last()) && f1->Last().IsSame(f2->First()));
    if (same)
      mergeable.Add(ve.FindKey(i));
  }
  if (mergeable.IsEmpty())
    return r;
  // Chains: edges joined through mergeable vertices.
  ShapeIMap        edges;
  std::vector<int> eup;
  for (int i = 1; i <= mergeable.Extent(); ++i)
    for (ShapeList::Iterator it(ve.FindFromKey(mergeable(i))); it.More(); it.Next())
      if (edges.Add(it.Value()) > (int)eup.size())
        eup.push_back((int)eup.size());
  std::function<int(int)> eroot = [&](int i) { return eup[(size_t)i] == i ? i : eup[(size_t)i] = eroot(eup[(size_t)i]); };
  for (int i = 1; i <= mergeable.Extent(); ++i)
  {
    const ShapeList& es = ve.FindFromKey(mergeable(i));
    eup[(size_t)eroot(edges.FindIndex(es.First()) - 1)] = eroot(edges.FindIndex(es.Last()) - 1);
  }
  std::map<int, std::vector<int>> chains;
  for (int i = 0; i < edges.Extent(); ++i)
    chains[eroot(i)].push_back(i);
  occ::handle<BRepTools_ReShape> rs2 = new BRepTools_ReShape();
  HHist                          h2  = new BRepTools_History();
  std::vector<TopoDS_Shape>      gone2;
  for (const auto& [c, members] : chains)
  {
    // The chain's two end vertices; a closed chain (a full loop of one
    // line) can't be.
    std::vector<TopoDS_Vertex> ends;
    for (int m : members)
    {
      const TopoDS_Edge e = TopoDS::Edge(edges(m + 1));
      for (const TopoDS_Vertex& v : {TopExp::FirstVertex(e), TopExp::LastVertex(e)})
      {
        if (mergeable.Contains(v))
        {
          bool seen = false;
          for (const auto& g2 : gone2)
            seen = seen || g2.IsSame(v);
          if (!seen)
            gone2.push_back(v);
        }
        else
          ends.push_back(v);
      }
    }
    if (ends.size() != 2)
      return r;
    const TopoDS_Edge e0 = TopoDS::Edge(edges(members[0] + 1));
    gp_Lin            lin;
    line_of(TopoDS::Edge(e0.Oriented(TopAbs_FORWARD)), lin);
    // Along the first edge's own direction.
    const gp_Pnt a = BRep_Tool::Pnt(ends[0]), b = BRep_Tool::Pnt(ends[1]);
    const bool   ab = gp_Vec(a, b).Dot(gp_Vec(lin.Direction())) > 0;
    BRepBuilderAPI_MakeEdge mk(ab ? ends[0] : ends[1], ab ? ends[1] : ends[0]);
    if (!mk.IsDone())
      return r;
    const TopoDS_Edge ne = mk.Edge();
    for (ShapeList::Iterator it(ef2.FindFromKey(e0)); it.More(); it.Next())
      BRepLib::BuildPCurveForEdgeOnPlane(ne, TopoDS::Face(it.Value()));
    rs2->Replace(e0.Oriented(TopAbs_FORWARD), ne);
    for (size_t i = 1; i < members.size(); ++i)
      rs2->Remove(edges(members[i] + 1));
    for (int m : members)
      h2->AddModified(edges(m + 1), ne);
  }
  const TopoDS_Shape r2 = rs2->Apply(r);
  // The faces rebuilt around the new edges.
  {
    const occ::handle<BRepTools_History> rebuilt = rs2->History();
    for (TopExp_Explorer e(r, TopAbs_FACE); e.More(); e.Next())
      for (ShapeList::Iterator it(rebuilt->Modified(e.Current())); it.More(); it.Next())
        if (!h2->Modified(e.Current()).Contains(it.Value()))
          h2->AddModified(e.Current(), it.Value());
  }
  for (const TopoDS_Shape& v : gone2)
    if (!h2->IsRemoved(v))
      h2->Remove(v);
  if (hist.IsNull())
    hist = new BRepTools_History();
  hist->Merge(h2);
  if (sc != nullptr && next != nullptr)
  {
    // The scope's faces rebuilt around the new edges; the new edges' ends.
    const occ::handle<BRepTools_History> rebuilt = rs2->History();
    ShapeIMap                            now;
    for (TopoDS_Iterator it(where2); it.More(); it.Next())
    {
      const ShapeList& m = rebuilt->Modified(it.Value());
      now.Add(m.IsEmpty() ? it.Value() : m.First().Oriented(it.Value().Orientation()));
    }
    BRep_Builder B2;
    B2.MakeCompound(next->faces);
    for (int i = 1; i <= now.Extent(); ++i)
      B2.Add(next->faces, now(i));
    for (const auto& [c, members] : chains)
      for (int m : members)
        for (TopExp_Explorer v(edges(m + 1), TopAbs_VERTEX); v.More(); v.Next())
          next->seeds.Add(v.Current());
  }
  return r2;
}

// Chains of collinear straight edges through vertices of only those two edges, between the same two faces (of any
// surface: pcurves straight between their ends' points), as one edge. USD joins edges only within 1e-12 rad of the
// chain's chord (c2-gamma-imported's Boolean 2: two 2 mm lines 1e-12 m apart between a plane and the round USD merged
// from two quarter cylinders; live's edge is one).
TopoDS_Shape join_collinear_lines(const TopoDS_Shape& s, HHist& hist)
{
  const KernelTimer timer("unify.join_lines");
  ShapeAncMap ve, ef;
  TopExp::MapShapesAndUniqueAncestors(s, TopAbs_VERTEX, TopAbs_EDGE, ve);
  TopExp::MapShapesAndUniqueAncestors(s, TopAbs_EDGE, TopAbs_FACE, ef);
  auto line_of = [](const TopoDS_Edge& e, gp_Lin& lin) {
    TopLoc_Location               loc;
    double                        f, l;
    const occ::handle<Geom_Line>  c = occ::down_cast<Geom_Line>(BRep_Tool::Curve(e, loc, f, l));
    if (c.IsNull())
      return false;
    lin = c->Lin().Transformed(loc.Transformation());
    return true;
  };
  auto faces_ok = [&](const TopoDS_Edge& e) {
    const ShapeList* fs = ef.Seek(e);
    if (fs == nullptr || fs->Extent() != 2)
      return false;
    for (const TopoDS_Shape& f : *fs)
      if (BRep_Tool::IsClosed(e, TopoDS::Face(f)))
        return false;
    return true;
  };
  ShapeIMap mergeable;
  for (int i = 1; i <= ve.Extent(); ++i)
  {
    const ShapeList& es = ve(i);
    if (es.Extent() != 2 || (t_unify_keep != nullptr && t_unify_keep->Contains(ve.FindKey(i))))
      continue;
    const TopoDS_Edge e1 = TopoDS::Edge(es.First()), e2 = TopoDS::Edge(es.Last());
    gp_Lin            l1, l2;
    if (e1.IsSame(e2) || kept_edge(e1) || kept_edge(e2) || (kept_ends(e1) && kept_ends(e2)) || !line_of(e1, l1) || !line_of(e2, l2))
      continue;
    if (!l1.Direction().IsParallel(l2.Direction(), 1e-9) || l1.Distance(l2.Location()) > 1e-7 || !faces_ok(e1) || !faces_ok(e2))
      continue;
    const TopoDS_Vertex v       = TopoDS::Vertex(ve.FindKey(i));
    auto                far_end = [&](const TopoDS_Edge& e) {
      const TopoDS_Vertex f = TopExp::FirstVertex(e);
      return BRep_Tool::Pnt(f.IsSame(v) ? TopExp::LastVertex(e) : f);
    };
    const gp_Pnt pv = BRep_Tool::Pnt(v);
    if (gp_Vec(pv, far_end(e1)).Dot(gp_Vec(pv, far_end(e2))) >= 0)
      continue;
    const ShapeList &f1 = ef.FindFromKey(e1), &f2 = ef.FindFromKey(e2);
    if ((f1.First().IsSame(f2.First()) && f1.Last().IsSame(f2.Last())) || (f1.First().IsSame(f2.Last()) && f1.Last().IsSame(f2.First())))
      mergeable.Add(v);
  }
  if (mergeable.IsEmpty())
    return s;
  ShapeIMap        edges;
  std::vector<int> eup;
  for (int i = 1; i <= mergeable.Extent(); ++i)
    for (ShapeList::Iterator it(ve.FindFromKey(mergeable(i))); it.More(); it.Next())
      if (edges.Add(it.Value()) > (int)eup.size())
        eup.push_back((int)eup.size());
  std::function<int(int)> eroot = [&](int i) { return eup[(size_t)i] == i ? i : eup[(size_t)i] = eroot(eup[(size_t)i]); };
  for (int i = 1; i <= mergeable.Extent(); ++i)
  {
    const ShapeList& es = ve.FindFromKey(mergeable(i));
    eup[(size_t)eroot(edges.FindIndex(es.First()) - 1)] = eroot(edges.FindIndex(es.Last()) - 1);
  }
  std::map<int, std::vector<int>> chains;
  for (int i = 0; i < edges.Extent(); ++i)
    chains[eroot(i)].push_back(i);
  occ::handle<BRepTools_ReShape> rs = new BRepTools_ReShape();
  HHist                          h  = new BRepTools_History();
  std::vector<TopoDS_Shape>      gone;
  bool                           any = false;
  for (const auto& [c, members] : chains)
  {
    std::vector<TopoDS_Vertex> ends;
    std::vector<TopoDS_Edge>   end_edges;
    for (int m : members)
    {
      const TopoDS_Edge e = TopoDS::Edge(edges(m + 1));
      for (const TopoDS_Vertex& v : {TopExp::FirstVertex(e), TopExp::LastVertex(e)})
        if (!mergeable.Contains(v))
        {
          ends.push_back(v);
          end_edges.push_back(e);
        }
    }
    if (ends.size() != 2)
      continue;
    // (Along the first piece's own direction: it is replaced as the faces use it.)
    gp_Lin l0;
    line_of(TopoDS::Edge(edges(members[0] + 1)), l0);
    if (gp_Vec(BRep_Tool::Pnt(ends[0]), BRep_Tool::Pnt(ends[1])).Dot(gp_Vec(l0.Direction())) < 0)
    {
      std::swap(ends[0], ends[1]);
      std::swap(end_edges[0], end_edges[1]);
    }
    const gp_Pnt a = BRep_Tool::Pnt(ends[0]), b = BRep_Tool::Pnt(ends[1]);
    const double len = a.Distance(b);
    if (len <= 1e-7)
      continue;
    BRepBuilderAPI_MakeEdge mk(ends[0], ends[1]);
    if (!mk.IsDone())
      continue;
    TopoDS_Edge ne = mk.Edge();
    double      nf, nl;
    BRep_Tool::Range(ne, nf, nl);
    // Each face's pcurve straight from the ends' points on it (where the old pieces meet in it, a ruling of the surface
    // there: checked at the middle and the quarters).
    BRep_Builder bb;
    bool         ok = true;
    for (ShapeList::Iterator it(ef.FindFromKey(edges(members[0] + 1))); it.More() && ok; it.Next())
    {
      const TopoDS_Face& F = TopoDS::Face(it.Value());
      gp_Pnt2d           uv[2];
      for (int k = 0; k < 2 && ok; ++k)
      {
        double                          pf, pl;
        const occ::handle<Geom2d_Curve> pc = BRep_Tool::CurveOnSurface(end_edges[k], F, pf, pl);
        if (pc.IsNull())
        {
          ok = false;
          break;
        }
        uv[k] = pc->Value(BRep_Tool::Parameter(ends[k], end_edges[k]));
      }
      if (!ok || uv[0].Distance(uv[1]) <= gp::Resolution())
      {
        ok = false;
        break;
      }
      const occ::handle<Geom2d_Line> pl2 = new Geom2d_Line(uv[0], gp_Dir2d(gp_Vec2d(uv[0], uv[1])));
      const double                   k2  = uv[0].Distance(uv[1]) / (nl - nf);
      TopLoc_Location                sl;
      const occ::handle<Geom_Surface> S = BRep_Tool::Surface(F, sl);
      for (double t : {0.25, 0.5, 0.75})
      {
        const gp_Pnt2d q = pl2->Value(k2 * (nl - nf) * t);
        if (S->Value(q.X(), q.Y()).Transformed(sl.Transformation()).Distance(a.Translated(gp_Vec(a, b) * t)) > 1e-7)
          ok = false;
      }
      if (!ok)
        break;
      // (The edge's parameter the pcurve's from nf on: planes and rulings of cylinders and cones run at speed 1.)
      if (std::abs(k2 - 1) > 1e-9)
      {
        ok = false;
        break;
      }
      const occ::handle<Geom2d_Curve> pc = new Geom2d_Line(gp_Pnt2d(uv[0].XY() - pl2->Lin2d().Direction().XY() * nf), pl2->Lin2d().Direction());
      bb.UpdateEdge(ne, pc, F, BRep_Tool::Tolerance(ne));
    }
    if (!ok)
      continue;
    bb.Range(ne, nf, nl);
    const TopoDS_Edge e0 = TopoDS::Edge(edges(members[0] + 1));
    rs->Replace(e0.Oriented(TopAbs_FORWARD), ne);
    for (size_t i = 1; i < members.size(); ++i)
      rs->Remove(edges(members[i] + 1));
    for (int m : members)
    {
      h->AddModified(edges(m + 1), ne);
      for (TopExp_Explorer x(edges(m + 1), TopAbs_VERTEX); x.More(); x.Next())
        if (mergeable.Contains(x.Current()) && std::find_if(gone.begin(), gone.end(), [&](const TopoDS_Shape& g) { return g.IsSame(x.Current()); }) == gone.end())
          gone.push_back(x.Current());
    }
    any = true;
  }
  if (!any)
    return s;
  const TopoDS_Shape r = rs->Apply(s);
  {
    const occ::handle<BRepTools_History> rebuilt = rs->History();
    for (TopExp_Explorer e(s, TopAbs_FACE); e.More(); e.Next())
      for (ShapeList::Iterator it(rebuilt->Modified(e.Current())); it.More(); it.Next())
      {
        if (!BRepCheck_Analyzer(it.Value()).IsValid())
          return s;
        if (!h->Modified(e.Current()).Contains(it.Value()))
          h->AddModified(e.Current(), it.Value());
      }
  }
  for (const TopoDS_Shape& v : gone)
    if (!h->IsRemoved(v))
      h->Remove(v);
  if (hist.IsNull())
    hist = new BRepTools_History();
  hist->Merge(h);
  return r;
}

// Optional ShapeUpgrade_UnifySameDomain post-processing, composing history
// (skipped when it could change nothing; planar faces and straight edges
// merged first by merge_planar).
TopoDS_Shape unify_in(const TopoDS_Shape& s0, HHist& hist, const UnifyScope* sc, bool* clean);
// The shape with the edges of its faces on closed surfaces copies of their own.
TopoDS_Shape own_closed_surface_edges(const TopoDS_Shape& s, HHist& h);
// unify_in, where it joined edges at one of `inputs` (a Boolean's inputs' vertices) that no face merge freed, again
// keeping those: Parasolid's merge after a Boolean joins edges only at vertices the Boolean made or freed.
TopoDS_Shape unify_keeping_inputs(const TopoDS_Shape& s0, HHist& hist, const UnifyScope* sc, bool* clean, const ShapeIMap* inputs);

// Whether two adjacent faces on one kind of periodic surface (cylinders,
// cones, ...) could be merged: there USD's result can depend on where their
// wires start (below).
bool round_candidates(const TopoDS_Shape& s, const UnifyScope* sc)
{
  const TopoDS_Shape& where = sc != nullptr ? TopoDS_Shape(sc->faces) : s;
  ShapeAncMap         ef;
  unique_ancestors(where, TopAbs_EDGE, TopAbs_FACE, ef);
  for (int i = 1; i <= ef.Extent(); ++i)
  {
    const ShapeList& fs = ef(i);
    if (fs.Extent() != 2)
      continue;
    const TopoDS_Face a = TopoDS::Face(fs.First()), b = TopoDS::Face(fs.Last());
    TopLoc_Location   la, lb;
    const occ::handle<Geom_Surface> ga = BRep_Tool::Surface(a, la), gb = BRep_Tool::Surface(b, lb);
    if (!ga.IsNull() && !gb.IsNull() && ga->DynamicType() == gb->DynamicType() && (ga->IsUPeriodic() || ga->IsVPeriodic()))
      return true;
  }
  return false;
}

// `s` with each wire of its faces on a periodic surface listed from its k-th
// edge on (the history of the change in `h`); null when no wire is that long.
TopoDS_Shape rotate_round_wires(const TopoDS_Shape& s, int k, HHist& h)
{
  occ::handle<BRepTools_ReShape> rs = new BRepTools_ReShape();
  BRep_Builder                   bb;
  bool                           any = false;
  for (TopExp_Explorer fx(s, TopAbs_FACE); fx.More(); fx.Next())
  {
    const TopoDS_Face&              f = TopoDS::Face(fx.Current());
    TopLoc_Location                 l;
    const occ::handle<Geom_Surface> g = BRep_Tool::Surface(f, l);
    if (g.IsNull() || !(g->IsUPeriodic() || g->IsVPeriodic()))
      continue;
    for (TopoDS_Iterator w(f); w.More(); w.Next())
    {
      std::vector<TopoDS_Shape> es;
      for (TopoDS_Iterator e(w.Value(), false, false); e.More(); e.Next())
        es.push_back(e.Value());
      if ((int)es.size() <= k)
        continue;
      std::rotate(es.begin(), es.begin() + k, es.end());
      TopoDS_Wire nw;
      bb.MakeWire(nw);
      for (const TopoDS_Shape& e : es)
        bb.Add(nw, e);
      nw.Closed(w.Value().Closed());
      // The edges are in the old wire's frame: without its location a mirrored part's edges lost their pcurves and
      // USD crashed (sweep seed 897).
      nw.Location(w.Value().Location());
      rs->Replace(w.Value().Oriented(TopAbs_FORWARD), nw);
      any = true;
    }
  }
  if (!any)
    return TopoDS_Shape();
  const TopoDS_Shape r = rs->Apply(s);
  h                    = rs->History();
  return r;
}

// ShapeUpgrade_UnifySameDomain where faces on one periodic surface would
// merge. Its result there depends on where their wires start (a notched
// cylinder fused with its mirror: 3 of 8 starts of one seamed wire, OCCT's own
// among them, gave a solid of 2/3 its volume, a merged face more than a turn
// round; a half pocket mirrored onto itself: 2 of 4 starts of a half cylinder's
// wire lost 2/3 of the pocket), and it changes its input's shared edges in
// place: qa's RUST-MIRROR-NOTCH and RUST-HALF-POCKET-3 (the Rust Boolean's wires
// start elsewhere than OCCT's). So: on a copy, the volume kept, else again with
// those wires started further on; none keeping it: not unified.
// `s` with the sub-shapes of its compounds, solids and shells in reverse
// order (the same faces).
TopoDS_Shape faces_reversed(const TopoDS_Shape& s)
{
  if (s.ShapeType() == TopAbs_FACE || s.ShapeType() > TopAbs_FACE)
    return s;
  std::vector<TopoDS_Shape> kids;
  for (TopoDS_Iterator it(s, false, false); it.More(); it.Next())
    kids.push_back(it.Value());
  TopoDS_Shape r = s.EmptyCopied();
  BRep_Builder B;
  for (auto x = kids.rbegin(); x != kids.rend(); ++x)
    B.Add(r, faces_reversed(*x));
  r.Closed(s.Closed());
  return r;
}

// Faces' volume integrals (faces_volume) kept, each as its FORWARD face's, about one point.
struct FaceVolumes
{
  gp_Pnt                                                             at;
  NCollection_DataMap<TopoDS_Shape, double, TopTools_ShapeMapHasher> of;
};

// The volume of faces `fs`, each as its solid uses it: a solid's volume is the sum of its faces' shares (one
// integral per face), so two solids sharing all but a few faces differ by those faces' shares, the ones of one
// reversed. Each integral about one point (OCCT's: the faces' vertices' middle), on all threads, added in order: the
// same sum as BRepGProp::VolumeProperties of their compound (c2-config-parts-standoffs' thread unify: 37 faces,
// 360 ms on one thread).
// (`known`: each face's integral kept, as its FORWARD face's, about the point the last call without `at_known` took
// (its faces' vertices' middle: the integrals' error grows with their distance from it); with `at_known`, about that
// point, the kept ones taken from there: a USD try's whole volume is the changed faces' integrals its check took plus
// the rest's (c2-config-parts-standoffs' thread common: all 30 faces changed, the volume another 163 ms).)
double faces_volume(const std::vector<TopoDS_Shape>& fs, FaceVolumes* known = nullptr, bool at_known = false)
{
  if (fs.empty())
    return 0;
  gp_XYZ xyz(0, 0, 0);
  int    nv = 0;
  for (const TopoDS_Shape& f : fs)
    for (TopExp_Explorer x(f, TopAbs_VERTEX); x.More(); x.Next(), ++nv)
      xyz += BRep_Tool::Pnt(TopoDS::Vertex(x.Current())).XYZ();
  if (known != nullptr && nv > 0)
  {
    const gp_Pnt c(xyz / nv);
    if (!(at_known && !known->of.IsEmpty()) && (known->of.IsEmpty() || !known->at.IsEqual(c, 0.0)))
    {
      known->of.Clear();
      known->at = c;
    }
    const auto sign = [](const TopoDS_Shape& f) { return f.Orientation() == TopAbs_REVERSED ? -1.0 : 1.0; };
    std::vector<double> share(fs.size(), 0.0);
    std::vector<int>    todo;
    for (size_t i = 0; i < fs.size(); ++i)
    {
      if (fs[i].Orientation() != TopAbs_FORWARD && fs[i].Orientation() != TopAbs_REVERSED)
        continue;
      if (const double* v = known->of.Seek(fs[i]))
        share[i] = sign(fs[i]) * *v;
      else
        todo.push_back(static_cast<int>(i));
    }
    OSD_Parallel::For(0, static_cast<int>(todo.size()), [&](int k) {
      const TopoDS_Face& f = TopoDS::Face(fs[todo[k]]);
      TopLoc_Location    l;
      if (BRep_Tool::Surface(f, l).IsNull())
        return;
      BRepGProp_Face   bf(f);
      BRepGProp_Vinert g;
      g.SetLocation(known->at);
      if (f.NbChildren() == 0)
        g.Perform(bf);
      else
      {
        BRepGProp_Domain bd(f);
        g.Perform(bf, bd);
      }
      share[todo[k]] = g.Mass();
    });
    for (const int i : todo)
      known->of.Bind(fs[i], sign(fs[i]) * share[i]);
    double v = 0;
    for (const double x : share)
      v += x;
    return v;
  }
  if (nv == 0)
  {
    TopoDS_Compound c;
    BRep_Builder    B;
    B.MakeCompound(c);
    for (const TopoDS_Shape& f : fs)
      B.Add(c, f);
    GProp_GProps g;
    BRepGProp::VolumeProperties(c, g);
    return g.Mass();
  }
  const gp_Pnt        at(xyz / nv);
  std::vector<double> share(fs.size(), 0.0);
  OSD_Parallel::For(0, static_cast<int>(fs.size()), [&](int i) {
    const TopoDS_Face& f = TopoDS::Face(fs[i]);
    TopLoc_Location    l;
    if (BRep_Tool::Surface(f, l).IsNull() || (f.Orientation() != TopAbs_FORWARD && f.Orientation() != TopAbs_REVERSED))
      return;
    BRepGProp_Face   bf(f);
    BRepGProp_Vinert g;
    g.SetLocation(at);
    if (f.NbChildren() == 0)
      g.Perform(bf);
    else
    {
      BRepGProp_Domain bd(f);
      g.Perform(bf, bd);
    }
    share[i] = g.Mass();
  });
  double v = 0;
  for (const double x : share)
    v += x;
  return v;
}

// What a face's volume share depends on, as a value: its orientation, surface and, for each edge use in order, the
// edge, its orientation, range and curve on the face at both ends. USD edits its input in place (a notched cylinder
// fused with its mirror: the same face, the same edges, another share), so a face of its result is the input's own
// only if this didn't change.
struct FaceShare
{
  TopAbs_Orientation    orientation = TopAbs_FORWARD;
  const Standard_Transient* surface = nullptr;
  std::vector<double>       uses;
  std::vector<const void*>  edges;
  bool operator==(const FaceShare& o) const
  {
    return orientation == o.orientation && surface == o.surface && uses == o.uses && edges == o.edges;
  }
};

FaceShare face_share(const TopoDS_Shape& f)
{
  FaceShare       r;
  const TopoDS_Face face = TopoDS::Face(f);
  TopLoc_Location l;
  r.orientation = f.Orientation();
  r.surface     = BRep_Tool::Surface(face, l).get();
  for (TopExp_Explorer x(f, TopAbs_EDGE); x.More(); x.Next())
  {
    const TopoDS_Edge& e = TopoDS::Edge(x.Current());
    r.edges.push_back(e.TShape().get());
    r.uses.push_back((double)e.Orientation());
    double a, b;
    const occ::handle<Geom2d_Curve> c = BRep_Tool::CurveOnSurface(e, face, a, b);
    r.uses.push_back(a);
    r.uses.push_back(b);
    if (c.IsNull())
      continue;
    for (double t : {a, b})
    {
      const gp_Pnt2d p = c->Value(t);
      r.uses.push_back(p.X());
      r.uses.push_back(p.Y());
    }
  }
  return r;
}

// Twice the signed area edge `e` (forward) sweeps about `o` in the plane (x, y), the boundary term of Green's
// theorem; null on a curve this doesn't integrate.
std::optional<double> swept_area(const TopoDS_Edge& e, const gp_Pnt& o, const gp_Dir& x, const gp_Dir& y)
{
  const BRepAdaptor_Curve c(e);
  const GeomAbs_CurveType t = c.GetType();
  if (t != GeomAbs_Line && t != GeomAbs_Circle && t != GeomAbs_Ellipse && t != GeomAbs_BSplineCurve && t != GeomAbs_BezierCurve)
    return std::nullopt;
  const int n = c.NbIntervals(GeomAbs_CN);
  NCollection_Array1<double> knots(1, n + 1);
  c.Intervals(knots, GeomAbs_CN);
  math_Vector gp(1, 10), gw(1, 10);
  math::GaussPoints(10, gp);
  math::GaussWeights(10, gw);
  double r = 0;
  for (int i = 1; i <= n; ++i)
  {
    const double a = knots(i), b = knots(i + 1);
    const int    pieces = (t == GeomAbs_Circle || t == GeomAbs_Ellipse) ? std::max(1, (int)std::ceil((b - a) / (M_PI / 4))) : 1;
    for (int k = 0; k < pieces; ++k)
    {
      const double u0 = a + (b - a) * k / pieces, u1 = a + (b - a) * (k + 1) / pieces;
      const double m = (u0 + u1) / 2, h = (u1 - u0) / 2;
      for (int j = 1; j <= 10; ++j)
      {
        gp_Pnt p;
        gp_Vec v;
        c.D1(m + h * gp(j), p, v);
        const gp_Vec d(o, p);
        r += gw(j) * h * (d.Dot(gp_Vec(x)) * v.Dot(gp_Vec(y)) - d.Dot(gp_Vec(y)) * v.Dot(gp_Vec(x)));
      }
    }
  }
  return r;
}

// `fs` without the faces on one plane whose volume shares cancel. A plane face's share about the integrals' centre
// is its plane's distance from it times its signed area over 3, and the area a sum over its edge uses (Green), in
// which an edge's uses both ways cancel: a face USD only re-edged against its old self differs by its changed
// edges only (cf-spur-gear's Boolean 2: the gear's caps, 261 edges, 30 ms an integral, four integrals a try).
std::vector<TopoDS_Shape> without_cancelling_planes(const std::vector<TopoDS_Shape>& fs, double diag)
{
  struct Plane
  {
    const Standard_Transient* surface;
    TopLoc_Location           loc;
    std::vector<size_t>       faces;
  };
  std::vector<Plane> planes;
  for (size_t i = 0; i < fs.size(); ++i)
  {
    TopLoc_Location                 l;
    const occ::handle<Geom_Surface> g = BRep_Tool::Surface(TopoDS::Face(fs[i]), l);
    if (g.IsNull() || g->DynamicType() != STANDARD_TYPE(Geom_Plane))
      continue;
    auto p = std::find_if(planes.begin(), planes.end(), [&](const Plane& q) { return q.surface == g.get() && q.loc.IsEqual(l); });
    if (p == planes.end())
      planes.push_back({g.get(), l, {i}});
    else
      p->faces.push_back(i);
  }
  std::vector<bool> drop(fs.size(), false);
  for (const Plane& plane : planes)
  {
    if (plane.faces.size() < 2)
      continue;
    struct Use
    {
      const Standard_Transient* curve;
      TopLoc_Location           loc;
      double                    a, b;
      int                       net;
      TopoDS_Edge               edge;
    };
    std::vector<Use> uses;
    bool             ok = true;
    for (size_t i : plane.faces)
      for (TopExp_Explorer x(fs[i], TopAbs_EDGE); ok && x.More(); x.Next())
      {
        const TopoDS_Edge& e = TopoDS::Edge(x.Current());
        if (BRep_Tool::Degenerated(e))
          continue;
        const int net = e.Orientation() == TopAbs_FORWARD ? 1 : e.Orientation() == TopAbs_REVERSED ? -1 : 0;
        TopLoc_Location l;
        double          a, b;
        const occ::handle<Geom_Curve> c = BRep_Tool::Curve(e, l, a, b);
        if (c.IsNull())
        {
          ok = false;
          break;
        }
        auto u = std::find_if(uses.begin(), uses.end(), [&](const Use& q) { return q.curve == c.get() && q.a == a && q.b == b && q.loc.IsEqual(l); });
        if (u == uses.end())
          uses.push_back({c.get(), l, a, b, net, TopoDS::Edge(e.Oriented(TopAbs_FORWARD))});
        else
          u->net += net;
      }
    if (!ok)
      continue;
    const gp_Ax3    frame = BRepAdaptor_Surface(TopoDS::Face(fs[plane.faces[0]]), false).Plane().Position();
    double          area  = 0;
    for (const Use& u : uses)
    {
      if (u.net == 0)
        continue;
      const std::optional<double> a = swept_area(u.edge, frame.Location(), frame.XDirection(), frame.YDirection());
      if (!a)
      {
        ok = false;
        break;
      }
      area += u.net * *a;
    }
    if (!ok || std::abs(area) > 1e-13 * diag * diag)
      continue;
    for (size_t i : plane.faces)
      drop[i] = true;
  }
  std::vector<TopoDS_Shape> r;
  for (size_t i = 0; i < fs.size(); ++i)
    if (!drop[i])
      r.push_back(fs[i]);
  return r;
}

// How much USD's result `out` changed the volume of `s`, on the faces it changed only (the knurl: 14 of its
// 10,376 faces merged, two whole-solid integrals of B-spline faces were most of op_boolean's unify): the faces
// of `s` whose images in its input it removed or changed, against the faces of `out` that took their place.
// `image`: a face of `s` in USD's input as the input uses it (null: not found); `share`: its face_share before
// USD ran. Null when a face of `s` has no image: the whole volumes then.
// What a USD try changed, as a value: the faces of `s` it changed (their indices) and, for each face that took their
// place, its surface, orientation, edge count and where its vertices are. Two tries of one key changed the volume
// alike (cf-spur-gear's and pipeflange's rejected merges: the same merge from three wire starts).
struct ChangeKey
{
  std::vector<size_t>      old;
  std::vector<std::string> made;
  bool operator==(const ChangeKey& o) const { return old == o.old && made == o.made; }
};

// The surfaces share_mirrored_extrusions made this thread's last call for pieces of one spline.
thread_local std::vector<occ::handle<Geom_Surface>> t_joined_pieces;

// Whether faces `a` and `b` bound one region of one surface: each one's edges the other's or along them (USD joined
// edges along a face beside the faces it merged, the face itself as it was).
static bool same_region(const TopoDS_Face& a, const TopoDS_Face& b)
{
  TopLoc_Location la, lb;
  if (a.Orientation() != b.Orientation() || BRep_Tool::Surface(a, la) != BRep_Tool::Surface(b, lb) || !la.IsEqual(lb))
    return false;
  int wa = 0, wb = 0;
  for (TopExp_Explorer x(a, TopAbs_WIRE); x.More(); x.Next())
    ++wa;
  for (TopExp_Explorer x(b, TopAbs_WIRE); x.More(); x.Next())
    ++wb;
  if (wa != wb)
    return false;
  const auto along = [](const TopoDS_Face& f, const TopoDS_Face& g) {
    ShapeIMap ge;
    TopExp::MapShapes(g, TopAbs_EDGE, ge);
    std::vector<std::pair<TopoDS_Edge, Bnd_Box>> others;
    for (TopExp_Explorer x(f, TopAbs_EDGE); x.More(); x.Next())
    {
      const TopoDS_Edge& e = TopoDS::Edge(x.Current());
      if (ge.Contains(e))
        continue;
      double                          f0 = 0, f1 = 0;
      const occ::handle<Geom_Curve> c = BRep_Tool::Curve(e, f0, f1);
      if (c.IsNull())
        return false;
      if (others.empty())
        for (int i = 1; i <= ge.Extent(); ++i)
        {
          Bnd_Box box;
          BRepBndLib::Add(ge(i), box);
          box.Enlarge(BRep_Tool::Tolerance(TopoDS::Edge(ge(i))));
          others.emplace_back(TopoDS::Edge(ge(i)), box);
        }
      for (int k = 1; k <= 5; ++k)
      {
        const gp_Pnt p  = c->Value(f0 + (f1 - f0) * k / 6);
        bool         on = false;
        for (size_t i = 0; i < others.size() && !on; ++i)
        {
          if (others[i].second.IsOut(p))
            continue;
          double                          g0 = 0, g1 = 0;
          const occ::handle<Geom_Curve> oc = BRep_Tool::Curve(others[i].first, g0, g1);
          if (oc.IsNull())
            continue;
          GeomAPI_ProjectPointOnCurve pr(p, oc, g0, g1);
          on = pr.NbPoints() > 0 && pr.LowerDistance() <= std::max({BRep_Tool::Tolerance(e), BRep_Tool::Tolerance(others[i].first), Precision::Confusion()});
        }
        if (!on)
          return false;
      }
    }
    return true;
  };
  return along(a, b) && along(b, a);
}

std::optional<double> usd_volume_change(const std::vector<TopoDS_Shape>& sf, const std::vector<TopoDS_Shape>& image,
                                        const std::vector<FaceShare>& share, const TopoDS_Shape& out, double diag,
                                        std::optional<std::pair<ChangeKey, double>>* memo = nullptr, FaceVolumes* known = nullptr)
{
  ShapeIMap outf;
  for (TopExp_Explorer x(out, TopAbs_FACE); x.More(); x.Next())
    outf.Add(x.Current());
  std::vector<TopoDS_Shape> before, before_img, after;
  ShapeIMap                 kept;
  for (size_t i = 0; i < sf.size(); ++i)
  {
    if (image[i].IsNull())
      return std::nullopt;
    const int k = outf.FindIndex(image[i]);
    if (k > 0 && face_share(outf.FindKey(k)) == share[i])
      kept.Add(image[i]);
    else
    {
      before.push_back(sf[i]);
      before_img.push_back(image[i]);
    }
  }
  for (TopExp_Explorer x(out, TopAbs_FACE); x.More(); x.Next())
    if (!kept.Contains(x.Current()))
      after.push_back(x.Current());
  ChangeKey key;
  if (memo != nullptr)
  {
    for (size_t i = 0; i < sf.size(); ++i)
      if (!kept.Contains(image[i]))
        key.old.push_back(i);
    for (const TopoDS_Shape& f : after)
    {
      TopLoc_Location l;
      char            buf[256];
      double          sx = 0, sy = 0, sz = 0;
      int             nv = 0, ne = 0;
      for (TopExp_Explorer v(f, TopAbs_VERTEX); v.More(); v.Next(), ++nv)
      {
        const gp_Pnt p = BRep_Tool::Pnt(TopoDS::Vertex(v.Current()));
        sx += p.X();
        sy += p.Y();
        sz += p.Z();
      }
      for (TopExp_Explorer e(f, TopAbs_EDGE); e.More(); e.Next())
        ++ne;
      // (The vertices' sum to 1e-9 of the part: the tries' vertices differ in their last bits.)
      const double q = std::max(1e-9 * diag, 1e-15);
      // (Its surface by kind and the point at the middle of its parameters, not by handle: each try's merged faces get
      // surfaces of their own, so the same merge never matched (cf-surface-pattern's Surface Pattern 3: 13 merged faces,
      // three tries of each of two unifies, 175 ms a check).)
      const occ::handle<Geom_Surface> g = BRep_Tool::Surface(TopoDS::Face(f), l);
      double                          u0 = 0, u1 = 0, v0 = 0, v1 = 0;
      BRepTools::UVBounds(TopoDS::Face(f), u0, u1, v0, v1);
      const gp_Pnt mid = g.IsNull() ? gp_Pnt() : g->Value(0.5 * (u0 + u1), 0.5 * (v0 + v1)).Transformed(l.Transformation());
      const double qm  = std::max(1e-7 * diag, 1e-15);
      std::snprintf(buf, sizeof buf, "%s %d %d %d %lld %lld %lld %lld %lld %lld", g.IsNull() ? "-" : g->DynamicType()->Name(), (int)f.Orientation(), ne, nv, std::llround(sx / q), std::llround(sy / q),
                    std::llround(sz / q), std::llround(mid.X() / qm), std::llround(mid.Y() / qm), std::llround(mid.Z() / qm));
      key.made.emplace_back(buf);
    }
    std::sort(key.made.begin(), key.made.end());
    if (*memo && (*memo)->first == key)
      return (*memo)->second;
  }
  // Faces merged on a surface share_mirrored_extrusions made for pieces of one extruded spline: the volume is the same
  // there, and their integrals would only add the rule's error (c2-impeller-loft's Boolean 1: 1.8e-12 m³, past 1e-9 of
  // its box). (Not any surface: merges on others the check rejects are ones live doesn't make, cf-surface-pattern's
  // Surface Pattern 3.)
  // (A face USD only joined edges along, the same region of the same surface: no change, its two integrals left out
  // (c2-config-parts-standoffs' thread flanks beside a merged face: 28 edges, 40-120 ms each).)
  {
    std::vector<bool>         gone(after.size(), false);
    std::vector<TopoDS_Shape> left;
    for (size_t i = 0; i < before.size(); ++i)
    {
      size_t j = 0;
      while (j < after.size() && (gone[j] || !same_region(TopoDS::Face(after[j]), TopoDS::Face(before_img[i]))))
        ++j;
      if (j < after.size())
        gone[j] = true;
      else
        left.push_back(before[i]);
    }
    before = std::move(left);
    std::vector<TopoDS_Shape> after_kept;
    for (size_t j = 0; j < after.size(); ++j)
      if (!gone[j])
        after_kept.push_back(after[j]);
    after = std::move(after_kept);
  }
  auto one_surface = [](const TopoDS_Shape& f, const std::vector<TopoDS_Shape>& others) {
    TopLoc_Location                 l;
    const occ::handle<Geom_Surface> g = BRep_Tool::Surface(TopoDS::Face(f), l);
    if (g.IsNull() || std::none_of(t_joined_pieces.begin(), t_joined_pieces.end(), [&](const occ::handle<Geom_Surface>& j) { return j == g; }))
      return false;
    for (const TopoDS_Shape& o : others)
    {
      TopLoc_Location lo;
      if (BRep_Tool::Surface(TopoDS::Face(o), lo) == g && lo.IsEqual(l))
        return true;
    }
    return false;
  };
  std::vector<TopoDS_Shape> before_left, after_left;
  for (const TopoDS_Shape& f : before)
    if (!one_surface(f, after))
      before_left.push_back(f);
  for (const TopoDS_Shape& f : after)
    if (!one_surface(f, before))
      after_left.push_back(f);
  after = std::move(after_left);
  for (const TopoDS_Shape& f : before_left)
    after.push_back(f.Reversed());
  const double change = faces_volume(without_cancelling_planes(after, diag), known);
  if (memo != nullptr)
    *memo = std::make_pair(key, change);
  return change;
}

// A cylinder's face USD merged round onto itself along a piece of a circle (a band and its end, the end across the
// band's seam angle: the arc between them is the end's top at one turn and the band's bottom at the next, kept as a
// closed edge; asm-hand-drill-pinslot's e53bba): its seam moved to a plain stretch of the band, where one of its loops
// has a vertex and the other runs along one circle's arc (split there, in its other face too), the arc and the old
// seam then inside the face and dropped. Parasolid's face has no seam; noshape's Boolean declines one off a ruling and
// OCCT's fuses of the face came out invalid. The shape as it was where that can't be done or isn't valid.
TopoDS_Shape recut_arc_seams(const TopoDS_Shape& s, HHist& hist)
{
  TopoDS_Shape out = s;
  for (int round = 0; round < 8; ++round)
  {
    TopoDS_Face F;
    TopoDS_Edge E;
    for (TopExp_Explorer f(out, TopAbs_FACE); f.More() && F.IsNull(); f.Next())
    {
      const TopoDS_Face& g = TopoDS::Face(f.Current());
      if (BRepAdaptor_Surface(g, false).GetType() != GeomAbs_Cylinder)
        continue;
      for (TopExp_Explorer e(g, TopAbs_EDGE); e.More(); e.Next())
      {
        const TopoDS_Edge& x = TopoDS::Edge(e.Current());
        if (!BRep_Tool::Degenerated(x) && BRep_Tool::IsClosed(x, g) && BRepAdaptor_Curve(x).GetType() == GeomAbs_Circle)
        {
          F = g;
          E = x;
          break;
        }
      }
    }
    if (F.IsNull())
      return out;
    const TopoDS_Face               ff = TopoDS::Face(F.Oriented(TopAbs_FORWARD));
    TopLoc_Location                 loc;
    const occ::handle<Geom_Surface> S = BRep_Tool::Surface(ff, loc);
    if (!loc.IsIdentity() || !S->IsUPeriodic())
      return out;
    const double P = S->UPeriod();
    // The face's other edges as it uses them (the old seam lines: closed lines; E), each with its curve on the face.
    struct Use
    {
      TopoDS_Edge               e; // as the face's wire holds it
      occ::handle<Geom2d_Curve> pc;
      double                    a, b;
      gp_Pnt2d                  p0, p1; // its ends in the face's parameters, along the use
    };
    std::vector<Use> uses;
    std::vector<TopoDS_Edge> dropped;
    for (TopExp_Explorer w(ff, TopAbs_WIRE); w.More(); w.Next())
      for (BRepTools_WireExplorer we(TopoDS::Wire(w.Current()), ff); we.More(); we.Next())
      {
        const TopoDS_Edge& x = we.Current();
        if (x.IsSame(E) || (BRep_Tool::IsClosed(x, ff) && BRepAdaptor_Curve(x).GetType() == GeomAbs_Line))
        {
          if (std::none_of(dropped.begin(), dropped.end(), [&](const TopoDS_Edge& d) { return d.IsSame(x); }))
            dropped.push_back(x);
          continue;
        }
        if (BRep_Tool::IsClosed(x, ff))
          return out; // another seam-like edge: not this case
        Use u;
        u.e  = x;
        u.pc = BRep_Tool::CurveOnSurface(x, ff, u.a, u.b);
        if (u.pc.IsNull())
          return out;
        const bool rev = x.Orientation() == TopAbs_REVERSED;
        u.p0           = u.pc->Value(rev ? u.b : u.a);
        u.p1           = u.pc->Value(rev ? u.a : u.b);
        uses.push_back(u);
      }
    if (dropped.size() != 2)
      return out;
    // The loops the rest makes (by shared vertices): two, each going once round.
    std::vector<int> loop(uses.size(), -1);
    int              nloops = 0;
    for (size_t i = 0; i < uses.size(); ++i)
    {
      if (loop[i] >= 0)
        continue;
      std::vector<size_t> stack = {i};
      loop[i]                   = nloops;
      while (!stack.empty())
      {
        const size_t k = stack.back();
        stack.pop_back();
        TopoDS_Vertex k0, k1;
        TopExp::Vertices(uses[k].e, k0, k1);
        for (size_t j = 0; j < uses.size(); ++j)
        {
          if (loop[j] >= 0)
            continue;
          TopoDS_Vertex j0, j1;
          TopExp::Vertices(uses[j].e, j0, j1);
          if (j0.IsSame(k0) || j0.IsSame(k1) || j1.IsSame(k0) || j1.IsSame(k1))
          {
            loop[j] = nloops;
            stack.push_back(j);
          }
        }
      }
      ++nloops;
    }
    if (nloops != 2)
      return out;
    // E's loop: the one an end of E's is on; the other's vertices are the candidates for the new seam's angle.
    TopoDS_Vertex ea, eb;
    TopExp::Vertices(E, ea, eb);
    int eloop = -1;
    for (size_t i = 0; i < uses.size() && eloop < 0; ++i)
    {
      TopoDS_Vertex a, b;
      TopExp::Vertices(uses[i].e, a, b);
      if (a.IsSame(ea) || a.IsSame(eb) || b.IsSame(ea) || b.IsSame(eb))
        eloop = loop[i];
    }
    if (eloop < 0)
      return out;
    double ea_u0, ea_u1;
    {
      double                          a, b;
      const occ::handle<Geom2d_Curve> pe = BRep_Tool::CurveOnSurface(TopoDS::Edge(E.Oriented(TopAbs_FORWARD)), ff, a, b);
      if (pe.IsNull())
        return out;
      ea_u0 = std::min(pe->Value(a).X(), pe->Value(b).X());
      ea_u1 = std::max(pe->Value(a).X(), pe->Value(b).X());
    }
    auto mod = [&](double u, double base) { return base + std::fmod(std::fmod(u - base, P) + P, P); };
    // A circle's arc on E's loop (constant v) with a vertex of the other loop well inside its angles, away from E's.
    int    split = -1;
    double us    = 0;
    for (size_t i = 0; i < uses.size() && split < 0; ++i)
    {
      if (loop[i] != eloop || BRepAdaptor_Curve(uses[i].e).GetType() != GeomAbs_Circle || std::abs(uses[i].p0.Y() - uses[i].p1.Y()) > 1e-9)
        continue;
      const double lo = std::min(uses[i].p0.X(), uses[i].p1.X()), hi = std::max(uses[i].p0.X(), uses[i].p1.X());
      const double margin = 0.05 * (hi - lo);
      for (size_t j = 0; j < uses.size() && split < 0; ++j)
      {
        if (loop[j] == eloop)
          continue;
        for (const gp_Pnt2d& q : {uses[j].p0, uses[j].p1})
        {
          const double u = mod(q.X(), lo);
          const double ue = mod(0.5 * (ea_u0 + ea_u1), lo);
          if (u > lo + margin && u < hi - margin && !(ue > lo && ue < hi))
          {
            split = (int)i;
            us    = u;
            break;
          }
        }
      }
    }
    if (split < 0)
      return out;
    // The arc in two at us (its circle's own parameter there), the seam's line from there to the other loop's vertex.
    const Use&                    sp = uses[(size_t)split];
    const TopoDS_Edge             ef = TopoDS::Edge(sp.e.Oriented(TopAbs_FORWARD));
    double                        c0, c1;
    const occ::handle<Geom_Curve> cc = BRep_Tool::Curve(ef, c0, c1);
    if (cc.IsNull())
      return out;
    const gp_Pnt  pb = S->Value(us, sp.p0.Y());
    double        cs = 0;
    {
      GeomAPI_ProjectPointOnCurve pr(pb, cc, c0, c1);
      if (pr.NbPoints() == 0 || pr.LowerDistance() > 1e-7)
        return out;
      cs = pr.LowerDistanceParameter();
    }
    double v_other = 0;
    TopoDS_Vertex vt;
    for (size_t j = 0; j < uses.size() && vt.IsNull(); ++j)
    {
      if (loop[j] == eloop)
        continue;
      TopoDS_Vertex a, b;
      TopExp::Vertices(TopoDS::Edge(uses[j].e.Oriented(TopAbs_FORWARD)), a, b);
      const bool rev = uses[j].e.Orientation() == TopAbs_REVERSED;
      for (int k = 0; k < 2 && vt.IsNull(); ++k)
      {
        const gp_Pnt2d q = k == 0 ? uses[j].p0 : uses[j].p1;
        if (std::abs(mod(q.X(), us - 0.5 * P) - us) < 1e-9)
        {
          vt      = (k == 0) != rev ? a : b;
          v_other = q.Y();
        }
      }
    }
    if (vt.IsNull())
      return out;
    BRep_Builder  bb;
    TopoDS_Vertex vb;
    bb.MakeVertex(vb, pb, std::max(BRep_Tool::Tolerance(ef), 1e-7));
    TopoDS_Vertex s0, s1;
    TopExp::Vertices(ef, s0, s1);
    BRepBuilderAPI_MakeEdge m1(cc, s0, vb, c0, cs), m2(cc, vb, s1, cs, c1);
    if (!m1.IsDone() || !m2.IsDone())
      return out;
    TopoDS_Edge h1 = m1.Edge(), h2 = m2.Edge();
    // (Their curves on the arc's other faces: its own, trimmed.)
    ShapeAncMap ef_map;
    TopExp::MapShapesAndAncestors(out, TopAbs_EDGE, TopAbs_FACE, ef_map);
    const NCollection_List<TopoDS_Shape>* around = ef_map.Seek(ef);
    if (around == nullptr)
      return out;
    for (const TopoDS_Shape& g : *around)
    {
      const TopoDS_Face gf = TopoDS::Face(g.Oriented(TopAbs_FORWARD));
      if (gf.IsSame(ff))
        continue;
      double                          a, b;
      const occ::handle<Geom2d_Curve> pg = BRep_Tool::CurveOnSurface(ef, gf, a, b);
      if (pg.IsNull())
        return out;
      bb.UpdateEdge(h1, pg, gf, BRep_Tool::Tolerance(ef));
      bb.Range(h1, gf, c0, cs);
      bb.UpdateEdge(h2, pg, gf, BRep_Tool::Tolerance(ef));
      bb.Range(h2, gf, cs, c1);
    }
    // The seam: the line from vb up (or down) to vt, its curves on the face at us and us + P.
    const gp_Pnt  pt = BRep_Tool::Pnt(vt);
    const double  len = pb.Distance(pt);
    if (len < 1e-7)
      return out;
    BRepBuilderAPI_MakeEdge ml(new Geom_Line(pb, gp_Dir(gp_Vec(pb, pt))), vb, vt, 0.0, len);
    if (!ml.IsDone())
      return out;
    TopoDS_Edge  L  = ml.Edge();
    const double dv = (v_other - sp.p0.Y()) / len;
    occ::handle<Geom2d_Line> left = new Geom2d_Line(gp_Pnt2d(us, sp.p0.Y()), gp_Dir2d(0, dv > 0 ? 1 : -1));
    occ::handle<Geom2d_Line> right = new Geom2d_Line(gp_Pnt2d(us + P, sp.p0.Y()), gp_Dir2d(0, dv > 0 ? 1 : -1));
    // The face again on its own copy of the surface (the edges' curves on the old one untouched), the other edges'
    // curves a whole number of turns over into [us, us + P).
    TopoDS_Face nf;
    bb.MakeFace(nf, occ::down_cast<Geom_Surface>(S->Copy()), BRep_Tool::Tolerance(ff));
    // (The old seam's way: its forward use on the right going the line's way.)
    bb.UpdateEdge(L, right, left, nf, BRep_Tool::Tolerance(ef));
    bb.Range(L, nf, 0.0, len);
    TopoDS_Wire wire;
    bb.MakeWire(wire);
    auto add = [&](const TopoDS_Edge& x, const occ::handle<Geom2d_Curve>& pc, double a, double b) {
      const gp_Pnt2d m  = pc->Value(0.5 * (a + b));
      const double   sh = mod(m.X(), us) - m.X();
      occ::handle<Geom2d_Curve> moved = occ::down_cast<Geom2d_Curve>(pc->Translated(gp_Vec2d(sh, 0)));
      TopoDS_Edge xe = TopoDS::Edge(x.Oriented(TopAbs_FORWARD));
      bb.UpdateEdge(xe, moved, nf, BRep_Tool::Tolerance(xe));
      bb.Range(xe, nf, a, b);
      bb.Add(wire, xe.Oriented(x.Orientation()));
    };
    for (size_t i = 0; i < uses.size(); ++i)
    {
      if ((int)i == split)
      {
        // (Its halves, the face's curve of the arc trimmed, in the arc's way along the wire.)
        add(TopoDS::Edge(h1.Oriented(sp.e.Orientation())), sp.pc, c0, cs);
        add(TopoDS::Edge(h2.Oriented(sp.e.Orientation())), sp.pc, cs, c1);
        continue;
      }
      add(uses[i].e, uses[i].pc, uses[i].a, uses[i].b);
    }
    bb.Add(wire, L.Oriented(TopAbs_FORWARD));
    bb.Add(wire, L.Oriented(TopAbs_REVERSED));
    bb.Add(nf, wire);
    nf.Orientation(F.Orientation());
    if (!BRepCheck_Analyzer(nf).IsValid())
      return out;
    // In the shape: the face, and the arc (in its other faces) by its halves.
    BRepTools_ReShape rs;
    rs.Replace(F, nf);
    TopoDS_Compound halves;
    bb.MakeCompound(halves);
    bb.Add(halves, h1);
    bb.Add(halves, h2);
    rs.Replace(ef, halves);
    const TopoDS_Shape next = rs.Apply(out);
    if (next.IsNull())
      return out;
    // (Checked where it changed: the face and the arc's other faces, valid, their volume share the same.)
    std::vector<TopoDS_Shape> before = {F}, after = {rs.Value(F)};
    for (const TopoDS_Shape& g : *around)
      if (!g.IsSame(F))
      {
        before.push_back(g);
        after.push_back(rs.Value(g));
      }
    for (const TopoDS_Shape& g : after)
      if (g.IsNull() || !BRepCheck_Analyzer(g).IsValid())
        return out;
    const double v0 = faces_volume(before), v1 = faces_volume(after);
    if (std::abs(v1 - v0) > 1e-7 * std::max(std::abs(v0), 1e-12))
      return out;
    if (hist.IsNull())
      hist = new BRepTools_History();
    hist->Merge(rs.History());
    out = next;
  }
  return out;
}

// Whether every face USD's `u` made of two or more of `in`'s is on an elementary surface.
static bool merges_elementary(const TopoDS_Shape& in, ShapeUpgrade_UnifySameDomain& u)
{
  const occ::handle<BRepTools_History> h = u.History();
  if (h.IsNull())
    return false;
  NCollection_DataMap<TopoDS_Shape, int, TopTools_ShapeMapHasher> from;
  for (TopExp_Explorer x(in, TopAbs_FACE); x.More(); x.Next())
    for (const TopoDS_Shape& m : h->Modified(x.Current()))
      if (int* n = from.ChangeSeek(m))
        ++*n;
      else
        from.Bind(m, 1);
  for (NCollection_DataMap<TopoDS_Shape, int, TopTools_ShapeMapHasher>::Iterator it(from); it.More(); it.Next())
  {
    if (it.Value() < 2)
      continue;
    occ::handle<Geom_Surface> g = BRep_Tool::Surface(TopoDS::Face(it.Key()));
    while (const occ::handle<Geom_RectangularTrimmedSurface> t = occ::down_cast<Geom_RectangularTrimmedSurface>(g))
      g = t->BasisSurface();
    if (g.IsNull() || !g->IsKind(STANDARD_TYPE(Geom_ElementarySurface)))
      return false;
  }
  return true;
}

// Whether every face USD made of two or more lies, at each piece's points (its vertices and a 5 x 5 grid over its
// parameters), within `tol` of the merged face's surface.
static bool pieces_within(const TopoDS_Shape& in, ShapeUpgrade_UnifySameDomain& u, double tol)
{
  const occ::handle<BRepTools_History> h = u.History();
  if (h.IsNull())
    return false;
  NCollection_DataMap<TopoDS_Shape, ShapeList, TopTools_ShapeMapHasher> from;
  for (TopExp_Explorer x(in, TopAbs_FACE); x.More(); x.Next())
    for (const TopoDS_Shape& m : h->Modified(x.Current()))
    {
      if (ShapeList* l = from.ChangeSeek(m))
        l->Append(x.Current());
      else
        from.Bind(m, ShapeList{x.Current()});
    }
  for (NCollection_DataMap<TopoDS_Shape, ShapeList, TopTools_ShapeMapHasher>::Iterator it(from); it.More(); it.Next())
  {
    if (it.Value().Extent() < 2)
      continue;
    const occ::handle<Geom_Surface> g = BRep_Tool::Surface(TopoDS::Face(it.Key()));
    if (g.IsNull())
      return false;
    for (const TopoDS_Shape& piece : it.Value())
    {
      const TopoDS_Face&  f = TopoDS::Face(piece);
      std::vector<gp_Pnt> pts;
      for (TopExp_Explorer v(f, TopAbs_VERTEX); v.More(); v.Next())
        pts.push_back(BRep_Tool::Pnt(TopoDS::Vertex(v.Current())));
      double u0 = 0, u1 = 0, v0 = 0, v1 = 0;
      BRepTools::UVBounds(f, u0, u1, v0, v1);
      BRepAdaptor_Surface sf(f);
      for (int i = 0; i < 5; ++i)
        for (int j = 0; j < 5; ++j)
          pts.push_back(sf.Value(u0 + (u1 - u0) * (i + 0.5) / 5, v0 + (v1 - v0) * (j + 0.5) / 5));
      for (const gp_Pnt& p : pts)
      {
        GeomAPI_ProjectPointOnSurf pr(p, g);
        if (!pr.IsDone() || pr.NbPoints() == 0 || pr.LowerDistance() > tol)
          return false;
      }
    }
  }
  return true;
}

// Whether a usd_kept_volume on this thread since unify_in reset it found the faces' order doesn't change USD's
// rejected merge (the same one three times running).
thread_local bool t_usd_order_moot = false;

// Whether the faces of `out` not in `in` (those USD merged) are valid on their own (c2-config-parts-screws' Sweep 1:
// two pieces of the shank's cylinder between thread turns merged into a face with unorientable wires, the volume kept).
// (`image` and `sf`: each face of the input in `in`, and the input's own, untouched by USD.)
static bool new_faces_valid(const TopoDS_Shape& in, const TopoDS_Shape& out, const std::vector<TopoDS_Shape>& image, const std::vector<TopoDS_Shape>& sf)
{
  ShapeIMap had;
  TopExp::MapShapes(in, TopAbs_FACE, had);
  // (And the faces kept beside them: their shared edges can come back changed in place (c2-impeller-loft's Bohrungssitz
  // fuse: the rod's two seamed cylinder faces left with open wires).)
  ShapeIMap touched;
  for (TopExp_Explorer x(out, TopAbs_FACE); x.More(); x.Next())
    if (!had.Contains(x.Current()))
    {
      if (!BRepCheck_Analyzer(x.Current()).IsValid())
        return false;
      TopExp::MapShapes(x.Current(), TopAbs_EDGE, touched);
    }
  for (TopExp_Explorer x(out, TopAbs_FACE); x.More(); x.Next())
  {
    if (!had.Contains(x.Current()))
      continue;
    bool beside = false;
    for (TopExp_Explorer e(x.Current(), TopAbs_EDGE); e.More() && !beside; e.Next())
      beside = touched.Contains(e.Current());
    if (!beside || BRepCheck_Analyzer(x.Current()).IsValid())
      continue;
    // (Unless it was so in the input already: an invalid fuse's (c2-sm-louver's), USD's merge beside it kept.)
    size_t i = 0;
    while (i < image.size() && !image[i].IsSame(x.Current()))
      ++i;
    if (i == image.size() || BRepCheck_Analyzer(sf[i]).IsValid())
      return false;
  }
  return true;
}

TopoDS_Shape usd_kept_volume(const TopoDS_Shape& s, HHist& hist)
{
  // The volume of `s` only when the check needs it (one integral of every face: 14 s of the knurl's unify):
  // a change past 1e-9 of the box's volume is past 1e-9 of the solid's, one under 1e-12 of it is the integrals'
  // noise (the knurl's 14 merged faces: 1.0e-14 of its box).
  std::unique_ptr<KernelTimer> lap = std::make_unique<KernelTimer>("usd.box");
  Bnd_Box                      box;
  BRepBndLib::Add(s, box, false);
  const double diag = box.IsVoid() ? 0 : std::sqrt(box.SquareExtent());
  const double bv   = diag * diag * diag;
  // A bound on the solids' volume: a change past 1e-9 of it is past 1e-9 of theirs (cf-spur-gear's flat gear, its
  // rejected merges: 6.7e-8 of its volume, 1.1e-10 of its box's diagonal cubed; the volume then cost 128 ms).
  double most = std::numeric_limits<double>::infinity();
  if (!box.IsVoid() && TopExp_Explorer(s, TopAbs_SOLID).More())
  {
    double x0, y0, z0, x1, y1, z1;
    box.Get(x0, y0, z0, x1, y1, z1);
    int solids = 0;
    for (TopExp_Explorer x(s, TopAbs_SOLID); x.More(); x.Next())
      ++solids;
    most = solids * (x1 - x0) * (y1 - y0) * (z1 - z0);
  }
  lap.reset();
  std::vector<TopoDS_Shape> sf;
  for (TopExp_Explorer x(s, TopAbs_FACE); x.More(); x.Next())
    sf.push_back(x.Current());
  // (Its faces' integrals, the changed ones' the last check took reused.)
  FaceVolumes known;
  std::optional<double> v0;
  auto volume0 = [&] {
    if (!v0)
    {
      const KernelTimer timer("usd.volume");
      v0 = faces_volume(sf, &known, true);
    }
    return *v0;
  };
  // |The solids' volume| within 2 %, for bounds on a change (a fraction of it): OCCT's adaptive integrals at 1 %, a
  // fifth of the exact ones' time on c2-config-parts-standoffs' thread flanks; the exact one when it has it.
  std::optional<double> scale;
  auto                  volume_scale = [&] {
    if (v0)
      return std::abs(*v0);
    if (!scale)
    {
      GProp_GProps g;
      const double err = BRepGProp::VolumeProperties(s, g, 1e-2, false);
      scale            = err >= 0 && err <= 2e-2 && g.Mass() != 0 ? std::abs(g.Mass()) * (1 - 2e-2) : std::abs(volume0());
    }
    return *scale;
  };
  // Each face of `s` in the copy USD gets (through `rotated`, the wires' rotation, when given) as `in` uses it,
  // and its face_share.
  auto images = [&](const BRepBuilderAPI_Copy& cp, const HHist& rotated, const TopoDS_Shape& in,
                    std::vector<TopoDS_Shape>& image, std::vector<FaceShare>& share) {
    ShapeIMap inf;
    for (TopExp_Explorer x(in, TopAbs_FACE); x.More(); x.Next())
      inf.Add(x.Current());
    image.assign(sf.size(), TopoDS_Shape());
    share.assign(sf.size(), FaceShare());
    for (size_t i = 0; i < sf.size(); ++i)
    {
      TopoDS_Shape f = cp.ModifiedShape(sf[i]);
      if (!rotated.IsNull() && !f.IsNull())
      {
        const ShapeList& m = rotated->Modified(f);
        if (!m.IsEmpty())
          f = m.First();
      }
      const int k = f.IsNull() ? 0 : inf.FindIndex(f);
      if (k == 0)
        continue;
      image[i] = inf.FindKey(k);
      share[i] = face_share(image[i]);
    }
  };
  auto keeps_volume = [&](const std::optional<double>& change, const TopoDS_Shape& out) {
    double d;
    if (change)
    {
      d = *change;
      if (std::abs(d) > 1e-9 * bv)
        return false;
      if (std::abs(d) <= 1e-12 * bv)
        return true;
      if (std::abs(d) > 1e-9 * most)
        return false;
    }
    else
    {
      GProp_GProps g1;
      BRepGProp::VolumeProperties(out, g1);
      d = g1.Mass() - volume0();
    }
    return std::abs(d) <= 1e-9 * volume_scale();
  };
  // USD's result depends on the order of the faces too (a notched cylinder
  // fused with its mirror, qa OCCT-MIRROR-OVERCOUNT: one order of the same
  // faces merged to 4, the other gave 4/3 the volume from every start).
  std::optional<std::pair<int, double>> last_reject;
  std::optional<std::pair<ChangeKey, double>> memo;
  int                                   repeats = 0;
  for (int k = 0; k < 16; ++k)
  {
    fail_if_cancelled();
    lap = std::make_unique<KernelTimer>("usd.copy");
    auto                 cpp = std::make_unique<BRepBuilderAPI_Copy>(s, false, false);
    BRepBuilderAPI_Copy& cp  = *cpp;
    TopoDS_Shape         in  = cp.Shape();
    HHist                hc;
    HHist                hr;
    const FreeIfCancelled<std::unique_ptr<BRepBuilderAPI_Copy>, TopoDS_Shape, HHist, HHist> held(cpp, in, hc, hr);
    hc = cancellable_history(std::vector<TopoDS_Shape>{s}, cp);
    carry_kept_marks(s, [&](const TopoDS_Shape& x) { return std::vector<TopoDS_Shape>{cp.ModifiedShape(x)}; });
    if (k >= 8)
      in = faces_reversed(in);
    if (k % 8 > 0)
    {
      const TopoDS_Shape before_rotation = in;
      in = rotate_round_wires(in, k % 8, hr);
      if (!in.IsNull() && !hr.IsNull())
        carry_kept_marks(before_rotation, [&](const TopoDS_Shape& x) {
          std::vector<TopoDS_Shape> out;
          for (const TopoDS_Shape& m : hr->Modified(x))
            out.push_back(m);
          return out;
        });
      if (in.IsNull())
      {
        if (k >= 8)
          break;
        k = 7;
        continue;
      }
    }
    fail_if_cancelled();
    lap = std::make_unique<KernelTimer>("usd.shares");
    std::vector<TopoDS_Shape> image;
    std::vector<FaceShare>    share;
    images(cp, hr, in, image, share);
    fail_if_cancelled();
    lap = std::make_unique<KernelTimer>("usd.build");
    auto                          up = std::make_unique<ShapeUpgrade_UnifySameDomain>(in, true, true, false);
    ShapeUpgrade_UnifySameDomain& u  = *up;
    const FreeIfCancelled<std::unique_ptr<ShapeUpgrade_UnifySameDomain>> held_u(up);
    keep_marked_edges(u, in);
    u.Build();
    fail_if_cancelled();
    lap = std::make_unique<KernelTimer>("usd.check");
    // (No face merged, only edges, leaving a face invalid: no order of the faces merges one, so none is tried
    // (c2-impeller-loft's Remove Bohrung Ansaugflansch: the rod's faces broken three times, ~30 ms each).)
    int merged_faces = 0;
    for (TopExp_Explorer x(u.Shape(), TopAbs_FACE); x.More(); x.Next())
      ++merged_faces;
    if (merged_faces == (int)sf.size() && !new_faces_valid(in, u.Shape(), image, sf))
    {
      t_usd_order_moot = true;
      break;
    }
    const std::optional<double> change = usd_volume_change(sf, image, share, u.Shape(), diag, &memo, &known);
    // (Or every merged piece on its merged face's surface itself (within 1e-7 m), each an elementary surface, within
    // 1e-8 of the volume: the change then only its edges', as 850efe's Extrude 5, coaxial cylinders of one radius in
    // pieces, 3e-9 of its volume; live one face each.)
    const double need  = change ? std::abs(*change) : 0;
    // (Or, on any surface, every merged piece on its merged face's within 1e-7 m and the volume within 1e-7: the change
    // the integrals' error, below anything live shows (c2-config-parts-nuts' thread pieces merged back, 1.1e-8 of the
    // nut: three tries and a pass without it, ~40 ms).)
    const auto   roomy = [&] {
      return change && ((need <= 1e-8 * volume_scale() && (need == 0 || (merges_elementary(in, u) && pieces_within(in, u, Precision::Confusion()))))
                        || (need <= 1e-7 * volume_scale() && pieces_within(in, u, Precision::Confusion())));
    };
    if ((!keeps_volume(change, u.Shape()) && !roomy()) || !new_faces_valid(in, u.Shape(), image, sf))
    {
      // (The same merge rejected three times running: the faces' order doesn't change it here, so neither will the
      // rest: cf-spur-gear's Boolean 2 tried eight, 86 ms each. A notched cylinder fused with its mirror is kept at
      // its third.)
      int nf = 0;
      for (TopExp_Explorer x(u.Shape(), TopAbs_FACE); x.More(); x.Next())
        ++nf;
      const bool same = change && last_reject && last_reject->first == nf && std::abs(last_reject->second - *change) <= 1e-12 * bv;
      repeats         = same ? repeats + 1 : 1;
      if (repeats >= 3)
      {
        t_usd_order_moot = true;
        break;
      }
      last_reject = change ? std::optional<std::pair<int, double>>({nf, *change}) : std::nullopt;
      continue;
    }
    fail_if_cancelled();
    lap = std::make_unique<KernelTimer>("usd.history");
    if (hist.IsNull())
      hist = new BRepTools_History();
    hist->Merge(hc);
    if (!hr.IsNull())
      hist->Merge(hr);
    if (!u.History().IsNull())
      hist->Merge(u.History());
    carry_kept_marks(in, u);
    return u.Shape();
  }
  // No start keeps it (two half cones meeting at their apex: a blind hole's
  // drill tip mirrored onto itself, qa's MIRROR-BLIND-HOLE-FACES; every start
  // gave an invalid solid, and with it the box's planes stayed split too):
  // the rest unified, the faces on cones with an apex kept apart, else every
  // pair on one kind of periodic surface.
  for (int pass = 0; pass < 2; ++pass)
  {
    BRepBuilderAPI_Copy cp(s, false, false);
    const TopoDS_Shape  in = cp.Shape();
    HHist               hc = new BRepTools_History(to_list(std::vector<TopoDS_Shape>{s}), cp);
    carry_kept_marks(s, [&](const TopoDS_Shape& x) { return std::vector<TopoDS_Shape>{cp.ModifiedShape(x)}; });
    ShapeUpgrade_UnifySameDomain u(in, true, true, false);
    keep_marked_edges(u, in);
    ShapeAncMap                  ef;
    unique_ancestors(in, TopAbs_EDGE, TopAbs_FACE, ef);
    bool kept = false;
    for (int i = 1; i <= ef.Extent(); ++i)
    {
      const ShapeList& fs = ef(i);
      if (fs.Extent() != 2)
        continue;
      const TopoDS_Face a = TopoDS::Face(fs.First()), b = TopoDS::Face(fs.Last());
      TopLoc_Location   la, lb;
      const occ::handle<Geom_Surface> ga = BRep_Tool::Surface(a, la), gb = BRep_Tool::Surface(b, lb);
      if (ga.IsNull() || gb.IsNull() || ga->DynamicType() != gb->DynamicType() || !(ga->IsUPeriodic() || ga->IsVPeriodic()))
        continue;
      auto apex = [](const TopoDS_Face& f) {
        for (TopExp_Explorer x(f, TopAbs_EDGE); x.More(); x.Next())
          if (BRep_Tool::Degenerated(TopoDS::Edge(x.Current())))
            return true;
        return false;
      };
      if (pass == 0 && (BRepAdaptor_Surface(a, false).GetType() != GeomAbs_Cone || !(apex(a) || apex(b))))
        continue;
      u.KeepShape(ef.FindKey(i));
      kept = true;
    }
    if (!kept)
      continue;
    std::vector<TopoDS_Shape> image;
    std::vector<FaceShare>    share;
    images(cp, HHist(), in, image, share);
    u.Build();
    if (!keeps_volume(usd_volume_change(sf, image, share, u.Shape(), diag, &memo, &known), u.Shape()) || !new_faces_valid(in, u.Shape(), image, sf))
      continue;
    if (hist.IsNull())
      hist = new BRepTools_History();
    hist->Merge(hc);
    if (!u.History().IsNull())
      hist->Merge(u.History());
    carry_kept_marks(in, u);
    return u.Shape();
  }
  return s;
}

// NOSHAPE_UNIFY_CHECK=1: a scoped unify is checked against the whole one
// (counts and volume; tests).
void check_scoped_unify(const TopoDS_Shape& s0, const TopoDS_Shape& got)
{
  static const bool on = std::getenv("NOSHAPE_UNIFY_CHECK") != nullptr;
  if (!on)
    return;
  HHist              h;
  const TopoDS_Shape want = unify_in(s0, h, nullptr, nullptr);
  int                n[2][3] = {};
  for (int k = 0; k < 2; ++k)
    for (int j = 0; j < 3; ++j)
    {
      ShapeIMap m;
      TopExp::MapShapes(k == 0 ? got : want, j == 0 ? TopAbs_FACE : j == 1 ? TopAbs_EDGE : TopAbs_VERTEX, m);
      n[k][j] = m.Extent();
    }
  GProp_GProps a, b;
  BRepGProp::VolumeProperties(got, a);
  BRepGProp::VolumeProperties(want, b);
  if (n[0][0] != n[1][0] || n[0][1] != n[1][1] || n[0][2] != n[1][2] || std::abs(a.Mass() - b.Mass()) > 1e-9 * std::abs(b.Mass()))
  {
    std::fprintf(stderr, "UNIFY SCOPED MISMATCH: faces %d/%d edges %d/%d vertices %d/%d volume %.12g/%.12g\n", n[0][0], n[1][0], n[0][1], n[1][1], n[0][2], n[1][2], a.Mass(), b.Mass());
    std::abort();
  }
}

TopoDS_Shape unify(const TopoDS_Shape& s0, HHist& hist)
{
  return unify_in(s0, hist, nullptr, nullptr);
}

// A fault raised in the next unify_keeping on this thread, its keep map set (tests: crash_inside_kernel's kind 19).
thread_local bool t_fault_in_unify_keeping = false;

// The unify with edges joined at none of `keep`.
static TopoDS_Shape unify_keeping(const TopoDS_Shape& s0, HHist& h, const UnifyScope* sc, bool* clean, const ShapeIMap& keep)
{
  const ShapeIMap* was = t_unify_keep;
  t_unify_keep         = &keep;
  if (t_fault_in_unify_keeping)
  {
    t_fault_in_unify_keeping = false;
    std::raise(SIGSEGV);
  }
  try
  {
    TopoDS_Shape r = unify_in(s0, h, sc, clean);
    t_unify_keep   = was;
    return r;
  }
  catch (...)
  {
    t_unify_keep = was;
    throw;
  }
}

} // namespace

void fault_inside_unify_keeping()
{
  const TopoDS_Shape box = BRepPrimAPI_MakeBox(1.0, 1.0, 1.0).Shape();
  ShapeIMap          keep;
  TopExp::MapShapes(box, TopAbs_VERTEX, keep);
  HHist h;
  t_fault_in_unify_keeping = true;
  unify_keeping(box, h, nullptr, nullptr, keep);
}

namespace {

// (c2-parting-line-draft-parting-line's Rib 1: BOTTOM's side wall edge, in two at its own vertex far from the ribs,
// stays two as live's; the rib's corner on the base, the Boolean's, goes.)
TopoDS_Shape unify_keeping_inputs(const TopoDS_Shape& s0, HHist& hist, const UnifyScope* sc, bool* clean, const ShapeIMap* inputs)
{
  // An input vertex the unify joins edges at without freeing it has two edges: those kept from the start, one unify
  // (c2-gamma-imported's second whole unify, 0.7 s), unless the unify frees one of them (then the two below).
  if (inputs != nullptr && !inputs->IsEmpty())
  {
    ShapeAncMap ve;
    TopExp::MapShapesAndUniqueAncestors(s0, TopAbs_VERTEX, TopAbs_EDGE, ve);
    ShapeIMap two;
    for (int i = 1; i <= ve.Extent(); ++i)
      if (ve(i).Extent() == 2 && inputs->Contains(ve.FindKey(i)))
        two.Add(ve.FindKey(i));
    if (!two.IsEmpty())
    {
      HHist              h;
      bool               c = false;
      const TopoDS_Shape r = unify_keeping(s0, h, sc, clean != nullptr ? &c : nullptr, two);
      // (One freed between its two faces merged is gone with its edges: none to join there either.)
      ShapeIMap now;
      TopExp::MapShapes(r, TopAbs_VERTEX, now);
      bool freed = false;
      for (int i = 1; i <= two.Extent() && !freed && !h.IsNull(); ++i)
        if (now.Contains(two(i)))
          for (const TopoDS_Shape& e : ve.FindFromKey(two(i)))
            freed = freed || h->IsRemoved(e);
      if (!freed)
      {
        if (!h.IsNull())
        {
          if (hist.IsNull())
            hist = new BRepTools_History();
          hist->Merge(h);
        }
        if (clean != nullptr)
          *clean = c;
        return r;
      }
    }
  }
  HHist        h;
  bool         c = false;
  TopoDS_Shape r = unify_in(s0, h, sc, clean != nullptr ? &c : nullptr);
  if (inputs != nullptr && !inputs->IsEmpty() && !r.IsSame(s0) && !h.IsNull())
  {
    ShapeIMap now;
    TopExp::MapShapes(r, TopAbs_VERTEX, now);
    ShapeAncMap ve;
    TopExp::MapShapesAndUniqueAncestors(s0, TopAbs_VERTEX, TopAbs_EDGE, ve);
    ShapeIMap keep;
    for (int i = 1; i <= ve.Extent(); ++i)
    {
      const TopoDS_Shape& v = ve.FindKey(i);
      if (now.Contains(v) || !inputs->Contains(v) || !h->Modified(v).IsEmpty())
        continue;
      // (Freed: an edge at it gone between faces merged.)
      bool freed = false;
      for (const TopoDS_Shape& e : ve(i))
        freed = freed || h->IsRemoved(e);
      if (!freed)
        keep.Add(v);
    }
    if (!keep.IsEmpty())
    {
      h = HHist();
      r = unify_keeping(s0, h, sc, clean != nullptr ? &c : nullptr, keep);
    }
  }
  if (!h.IsNull())
  {
    if (hist.IsNull())
      hist = new BRepTools_History();
    hist->Merge(h);
  }
  if (clean != nullptr)
    *clean = c;
  return r;
}

ShapeIMap input_vertices(const OcShapeList& args, const OcShapeList& tools)
{
  ShapeIMap ins;
  for (const OcShapeList* l : {&args, &tools})
    for (const TopoDS_Shape& x : l->items)
      TopExp::MapShapes(x, TopAbs_VERTEX, ins);
  return ins;
}

// Two faces on one cylinder meeting at a full ring, each a band closed at
// its far end by one circle (a circle extruded both ways from its plane: the
// halves' axes and seams point opposite ways, live's frames), stay two after
// OCCT's unify, which can't move a seam (qa CYL-UNIFY-OPPOSITE; live one
// face). Merged here: one face on the first band's surface over both, its far
// circle, a new circle at the second band's far end (put into that end's cap
// face), one new seam. The shape unchanged when there's no such pair or the
// merge doesn't come out valid with the same volume. `vol`: the shape's volume where known (below 0 not yet).
// One pair's merge (merge_cylinder_bands): the face over both bands, b's far circle and what replaces it.
struct BandMerge
{
  TopoDS_Face              a, b, F;
  TopoDS_Edge              end;
  TopoDS_Shape             end_new;
  std::vector<TopoDS_Edge> far_pieces, gone;
};

// The merges with one rebuild of the shape; null unless what they changed comes out valid with the same volume.
// (Only what changed checked and integrated, against the whole shape's twice a pair before (c2-impeller-loft's
// Extrude Bohrungssitz Ansaugflansch: its B-spline faces, 1 s): the new faces each, the shells as they join; the
// volume the changed faces' shares after less before, one integral each as the whole shape's.)
static TopoDS_Shape apply_band_merges(const TopoDS_Shape& s, const std::vector<BandMerge>& ms, HHist& hist, double& vol)
{
  occ::handle<BRepTools_ReShape> rs = new BRepTools_ReShape;
  for (const BandMerge& m : ms)
  {
    rs->Replace(m.a.Oriented(TopAbs_FORWARD), m.F);
    rs->Remove(m.b);
    rs->Replace(m.end.Oriented(TopAbs_FORWARD), m.end_new);
  }
  const TopoDS_Shape out = rs->Apply(s);
  if (out.IsNull())
    return {};
  ShapeIMap before, after;
  TopExp::MapShapes(s, TopAbs_FACE, before);
  TopExp::MapShapes(out, TopAbs_FACE, after);
  std::vector<TopoDS_Shape> changed;
  bool                      valid = true;
  for (TopExp_Explorer x(out, TopAbs_FACE); x.More() && valid; x.Next())
    if (!before.Contains(x.Current()))
    {
      changed.push_back(x.Current());
      valid = BRepCheck_Analyzer(x.Current()).IsValid();
    }
  if (!valid || !shells_valid(out))
    return {};
  for (TopExp_Explorer x(s, TopAbs_FACE); x.More(); x.Next())
    if (!after.Contains(x.Current()))
      changed.push_back(x.Current().Reversed());
  const double dv = faces_volume(changed);
  // The solid's volume only where the box doesn't settle it: a change under 1e-12 of the box's diagonal cubed is the
  // integrals' noise, as usd_kept_volume's (c2-gamma-imported's Boolean 1, 2805 faces: 180 ms, its merges 1e-19).
  if (vol < 0)
  {
    Bnd_Box box;
    BRepBndLib::Add(s, box, false);
    const double diag = box.IsVoid() ? 0 : std::sqrt(box.SquareExtent());
    if (std::abs(dv) > 1e-12 * diag * diag * diag)
    {
      GProp_GProps g0;
      BRepGProp::VolumeProperties(s, g0);
      vol = g0.Mass();
    }
  }
  // (Within the integration's noise: a seam moved round a torus cap reads 2e-7 apart, the PEM FH4 stud's.)
  if (vol >= 0 && std::abs(dv) > 1e-6 * std::abs(vol))
    return {};
  if (hist.IsNull())
    hist = new BRepTools_History();
  // ReShape's (the caps it rebuilt), each b onto its new face too.
  HHist h = rs->History();
  if (h.IsNull())
    h = new BRepTools_History();
  for (const BandMerge& m : ms)
  {
    if (h->Modified(m.a).IsEmpty())
      h->AddModified(m.a, m.F);
    h->AddModified(m.b, m.F);
    for (const TopoDS_Edge& e : m.far_pieces)
      h->AddModified(m.end, e);
    for (const TopoDS_Edge& e : m.gone)
      h->Remove(e);
  }
  hist->Merge(h);
  if (vol >= 0)
    vol += dv;
  return out;
}

TopoDS_Shape merge_cylinder_bands(const TopoDS_Shape& s, HHist& hist, double vol = -1)
{
  ShapeAncMap ef;
  unique_ancestors(s, TopAbs_EDGE, TopAbs_FACE, ef);
  ShapeIMap              busy;
  std::vector<BandMerge> batch;
  auto cyl_of = [](const TopoDS_Face& f, gp_Cylinder& c) {
    TopLoc_Location                      loc;
    occ::handle<Geom_CylindricalSurface> cs = occ::down_cast<Geom_CylindricalSurface>(BRep_Tool::Surface(f, loc));
    if (cs.IsNull())
      return false;
    c = cs->Cylinder().Transformed(loc.Transformation());
    return true;
  };
  // A band: one wire, one seam, the far end one closed circle, the rest the
  // ring shared with `other`.
  struct Band
  {
    TopoDS_Edge              seam, end;
    std::vector<TopoDS_Edge> ring;
  };
  auto band_of = [&](const TopoDS_Face& f, const TopoDS_Face& other, Band& b) {
    int wires = 0;
    for (TopoDS_Iterator w(f); w.More(); w.Next())
      ++wires;
    if (wires != 1)
      return false;
    for (TopExp_Explorer x(f, TopAbs_EDGE); x.More(); x.Next())
    {
      const TopoDS_Edge& e = TopoDS::Edge(x.Current());
      if (BRep_Tool::IsClosed(e, f))
      {
        if (!b.seam.IsNull() && !b.seam.IsSame(e))
          return false;
        b.seam = e;
        continue;
      }
      const ShapeList* fl = ef.Seek(e);
      if (fl == nullptr || fl->Extent() != 2)
        return false;
      if (fl->First().IsSame(other) || fl->Last().IsSame(other))
      {
        if (kept_edge(e))
          return false;
        bool seen = false;
        for (const TopoDS_Edge& r : b.ring)
          seen = seen || r.IsSame(e);
        if (!seen)
          b.ring.push_back(e);
      }
      else if (b.end.IsNull())
        b.end = e;
      else if (!b.end.IsSame(e))
        return false;
    }
    if (b.seam.IsNull() || b.end.IsNull() || b.ring.empty())
      return false;
    TopoDS_Vertex v0, v1;
    TopExp::Vertices(b.end, v0, v1);
    BRepAdaptor_Curve c(b.end);
    return !v0.IsNull() && v0.IsSame(v1) && c.GetType() == GeomAbs_Circle;
  };
  for (int i = 1; i <= ef.Extent(); ++i)
  {
    if (ef(i).Extent() != 2 || kept_edge(ef.FindKey(i)))
      continue;
    const TopoDS_Face a = TopoDS::Face(ef(i).First()), b = TopoDS::Face(ef(i).Last());
    gp_Cylinder       ca, cb;
    if (a.IsSame(b) || busy.Contains(a) || busy.Contains(b) || !cyl_of(a, ca) || !cyl_of(b, cb))
      continue;
    const double r = ca.Radius();
    if (!ca.Axis().Direction().IsParallel(cb.Axis().Direction(), 1e-12) || std::abs(cb.Radius() - r) > 1e-9 * r
        || gp_Lin(ca.Axis()).Distance(cb.Location()) > 1e-9 * (1 + r))
      continue;
    Band ba, bb;
    if (!band_of(a, b, ba) || !band_of(b, a, bb))
      continue;
    TopLoc_Location                 la;
    const occ::handle<Geom_Surface> ga = BRep_Tool::Surface(a, la);
    double                          u0, u1, va0, va1;
    BRepTools::UVBounds(a, u0, u1, va0, va1);
    if (std::abs(u1 - u0 - 2 * M_PI) > 1e-9)
      continue;
    auto v_of = [&](const TopoDS_Edge& e) {
      BRepAdaptor_Curve c(e);
      double            u, v;
      ElSLib::Parameters(ca, c.Value(c.FirstParameter()), u, v);
      return v;
    };
    const double v_af = v_of(ba.end), v_bf = v_of(bb.end);
    const double lo = std::min(v_af, v_bf), hi = std::max(v_af, v_bf);
    if (!(hi - lo > 1e-9))
      continue;
    // a's far circle's vertex on a's seam (u0).
    TopoDS_Vertex a_v0, a_v1;
    TopExp::Vertices(ba.end, a_v0, a_v1);
    double au, av;
    ElSLib::Parameters(ca, BRep_Tool::Pnt(a_v0), au, av);
    if (std::abs(std::remainder(au - u0, 2 * M_PI)) > 1e-7)
      continue;
    const gp_Ax3& A = ca.Position();
    BRep_Builder  B;
    const double  tol = std::max(BRep_Tool::Tolerance(ba.end), BRep_Tool::Tolerance(bb.end));
    // b's far circle in a's frame: its parameter is a's u, its vertex on a's seam. A cap that isn't a plane (a round,
    // an imported stud's torus) keeps its own vertex on it too, its seam's end: the circle in two there.
    TopoDS_Face cap;
    if (const ShapeList* caps = ef.Seek(bb.end))
      for (ShapeList::Iterator it(*caps); it.More(); it.Next())
        if (!it.Value().IsSame(b) && BRepAdaptor_Surface(TopoDS::Face(it.Value()), false).GetType() != GeomAbs_Plane)
          cap = TopoDS::Face(it.Value());
    TopoDS_Vertex b_v0, b_v1;
    TopExp::Vertices(bb.end, b_v0, b_v1);
    double bu, bv;
    ElSLib::Parameters(ca, BRep_Tool::Pnt(b_v0), bu, bv);
    bu = u0 + std::fmod(std::fmod(bu - u0, 2 * M_PI) + 2 * M_PI, 2 * M_PI);
    const bool split = !cap.IsNull() && bu - u0 > 1e-7 && u0 + 2 * M_PI - bu > 1e-7;
    TopoDS_Vertex vb;
    if (!cap.IsNull() && !split)
      vb = b_v0;
    else
      B.MakeVertex(vb, ElSLib::Value(u0, v_bf, ca), tol);
    const gp_Dir             n = gp_Dir(gp_Vec(A.XDirection()).Crossed(gp_Vec(A.YDirection())));
    occ::handle<Geom_Circle> circ =
      new Geom_Circle(gp_Ax2(A.Location().Translated(gp_Vec(A.Direction()) * v_bf), n, A.XDirection()), r);
    // Its pieces in u order (one, or two split at b's old vertex).
    std::vector<TopoDS_Edge> b_far;
    std::vector<std::pair<double, double>> spans{{u0, u0 + 2 * M_PI}};
    if (split)
      spans = {{u0, bu}, {bu, u0 + 2 * M_PI}};
    for (const auto& [p0, p1] : spans)
    {
      TopoDS_Edge e;
      B.MakeEdge(e, circ, tol);
      B.Add(e, (p0 == u0 ? vb : b_v0).Oriented(TopAbs_FORWARD));
      B.Add(e, (p1 == u0 + 2 * M_PI ? vb : b_v0).Oriented(TopAbs_REVERSED));
      B.Range(e, p0, p1);
      b_far.push_back(e);
    }
    // The seam, from the low circle's vertex up.
    const TopoDS_Vertex    v_lo = v_af < v_bf ? a_v0 : vb, v_hi = v_af < v_bf ? vb : a_v0;
    occ::handle<Geom_Line> line = new Geom_Line(ElSLib::Value(u0, lo, ca), A.Direction());
    TopoDS_Edge            seam;
    B.MakeEdge(seam, line, tol);
    B.Add(seam, v_lo.Oriented(TopAbs_FORWARD));
    B.Add(seam, v_hi.Oriented(TopAbs_REVERSED));
    B.Range(seam, 0, hi - lo);
    TopoDS_Face F;
    B.MakeFace(F, ga, la, BRep_Tool::Tolerance(a));
    for (size_t k = 0; k < b_far.size(); ++k)
    {
      B.UpdateEdge(b_far[k], new Geom2d_Line(gp_Pnt2d(0, v_bf), gp_Dir2d(1, 0)), F, tol);
      B.Range(b_far[k], F, spans[k].first, spans[k].second);
    }
    B.UpdateEdge(seam, new Geom2d_Line(gp_Pnt2d(u0 + 2 * M_PI, lo), gp_Dir2d(0, 1)),
                 new Geom2d_Line(gp_Pnt2d(u0, lo), gp_Dir2d(0, 1)), F, tol);
    B.Range(seam, F, 0, hi - lo);
    // a's far circle keeps its curve on a's surface (F's).
    double                          f2, l2;
    const TopoDS_Edge               a_far = TopoDS::Edge(ba.end.Oriented(TopAbs_FORWARD));
    const occ::handle<Geom2d_Curve> pa    = BRep_Tool::CurveOnSurface(a_far, a, f2, l2);
    if (pa.IsNull())
      continue;
    const bool  a_up = pa->Value(f2 + 0.25 * (l2 - f2)).X() > pa->Value(f2).X();
    const bool  a_low = v_af < v_bf;
    TopoDS_Wire W;
    B.MakeWire(W);
    // Bottom with u growing, the seam up at u0 + 2 pi, the top back, the seam down at u0.
    if (a_low)
      B.Add(W, a_up ? a_far : TopoDS::Edge(a_far.Reversed()));
    else
      for (const TopoDS_Edge& e : b_far)
        B.Add(W, e);
    B.Add(W, seam.Oriented(TopAbs_FORWARD));
    if (a_low)
      for (auto e = b_far.rbegin(); e != b_far.rend(); ++e)
        B.Add(W, e->Reversed());
    else
      B.Add(W, a_up ? TopoDS::Edge(a_far.Reversed()) : a_far);
    B.Add(W, seam.Oriented(TopAbs_REVERSED));
    B.Add(F, W);
    if (!BRepCheck_Analyzer(F).IsValid())
      continue;
    // b's far circle in its cap, with the old one's sense (on a cap that isn't a plane, with its curve on it).
    BRepAdaptor_Curve old_c(bb.end);
    const bool        same = old_c.Circle().Axis().Direction().Dot(gp_Vec(n)) > 0;
    bool              on_cap = true;
    TopoDS_Compound   b_new;
    B.MakeCompound(b_new);
    // The old circle's curve on the cap (a line in its (u, v)) run by the new circle's parameter, over the old one's
    // range (the cap's wire closes through it); else projected.
    auto on_cap_curve = [&](double p0, double p1) -> occ::handle<Geom2d_Curve> {
      double                    t0, t1, c0, c1;
      occ::handle<Geom2d_Curve> pc = BRep_Tool::CurveOnSurface(TopoDS::Edge(bb.end.Oriented(TopAbs_FORWARD)), cap, t0, t1);
      while (const auto t = occ::down_cast<Geom2d_TrimmedCurve>(pc))
        pc = t->BasisCurve();
      occ::handle<Geom_Curve> c3 = BRep_Tool::Curve(bb.end, c0, c1);
      while (const auto t = occ::down_cast<Geom_TrimmedCurve>(c3))
        c3 = t->BasisCurve();
      const auto ln = occ::down_cast<Geom2d_Line>(pc);
      const auto oc = occ::down_cast<Geom_Circle>(c3);
      if (ln.IsNull() || oc.IsNull() || !BRep_Tool::SameParameter(bb.end) || !BRep_Tool::SameRange(bb.end))
        return {};
      const double m  = (p0 + p1) / 2;
      double       tm = ElCLib::Parameter(oc->Circ(), circ->Value(m));
      const double sg = std::remainder(ElCLib::Parameter(oc->Circ(), circ->Value(m + 1e-3)) - tm, 2 * M_PI) > 0 ? 1.0 : -1.0;
      while (tm < t0)
        tm += 2 * M_PI;
      while (tm > t1)
        tm -= 2 * M_PI;
      const gp_Lin2d L = ln->Lin2d();
      return new Geom2d_Line(gp_Pnt2d(L.Location().XY() + L.Direction().XY() * (tm - sg * m)), sg > 0 ? L.Direction() : L.Direction().Reversed());
    };
    for (size_t k = 0; k < b_far.size(); ++k)
    {
      const TopoDS_Edge& e = b_far[k];
      if (!cap.IsNull())
      {
        if (const auto pc = on_cap_curve(spans[k].first, spans[k].second); !pc.IsNull())
        {
          B.UpdateEdge(e, pc, cap, tol);
          B.Range(e, cap, spans[k].first, spans[k].second);
        }
        else
        {
          ShapeFix_Edge fix;
          fix.FixAddPCurve(e, cap, false, tol);
          on_cap = on_cap && !fix.Status(ShapeExtend_FAIL);
        }
      }
      B.Add(b_new, same ? e : TopoDS::Edge(e.Reversed()));
    }
    if (!on_cap)
      continue;
    BandMerge m{a, b, F, bb.end, b_far.size() == 1 ? TopoDS_Shape(same ? b_far[0] : TopoDS::Edge(b_far[0].Reversed())) : TopoDS_Shape(b_new), b_far, {ba.seam, bb.seam}};
    m.gone.insert(m.gone.end(), ba.ring.begin(), ba.ring.end());
    // (A pair with a face of one already taken, b's cap among them, waits for the next look.)
    const ShapeList* at_end = ef.Seek(bb.end);
    bool             untaken = at_end != nullptr;
    if (at_end != nullptr)
      for (ShapeList::Iterator it(*at_end); it.More() && untaken; it.Next())
        untaken = !busy.Contains(it.Value());
    if (!untaken)
      continue;
    busy.Add(a);
    busy.Add(b);
    for (ShapeList::Iterator it(*at_end); it.More(); it.Next())
      busy.Add(it.Value());
    batch.push_back(std::move(m));
  }
  if (batch.empty())
    return s;
  // All the pairs with one rebuild, else one at a time; the shape changed, look again.
  if (const TopoDS_Shape out = apply_band_merges(s, batch, hist, vol); !out.IsNull())
    return merge_cylinder_bands(out, hist, vol);
  for (const BandMerge& m : batch)
    if (const TopoDS_Shape out = apply_band_merges(s, {m}, hist, vol); !out.IsNull())
      return merge_cylinder_bands(out, hist, vol);
  return s;
}

// A face bounded otherwise (its seam moved) covers what it did: only the integration's noise (a hole the wrong way
// round would add its area). One face's area, not the solid's volume twice (motor-mount-jack's pattern: 41 ms).
// A face's parameter-domain area, ∮ u dv over its edges' curves on it (Green), each edge by a 16-point Gauss rule per
// knot span: on faces whose edges' curves are the same up to whole turns, equal to rounding however coarse the rule.
static double uv_area(const TopoDS_Face& f)
{
  math_Vector gp(1, 16), gw(1, 16);
  math::GaussPoints(16, gp);
  math::GaussWeights(16, gw);
  double sum = 0;
  for (TopExp_Explorer x(f, TopAbs_EDGE); x.More(); x.Next())
  {
    const TopoDS_Edge&              e = TopoDS::Edge(x.Current());
    double                          a, b;
    const occ::handle<Geom2d_Curve> pc = BRep_Tool::CurveOnSurface(e, f, a, b);
    if (pc.IsNull())
      return std::numeric_limits<double>::quiet_NaN();
    Geom2dAdaptor_Curve ac(pc, a, b);
    // (Every knot span on its own: a rule across spans of a C2 spline isn't exact, and the faces' period shifts then
    // don't cancel: cf-straight-spline's shaft kept its seam.)
    const int           n = ac.NbIntervals(GeomAbs_CN);
    NCollection_Array1<double> cuts(1, n + 1);
    ac.Intervals(cuts, GeomAbs_CN);
    double edge = 0;
    for (int i = 1; i <= n; ++i)
    {
      const double t0 = cuts(i), t1 = cuts(i + 1), h = 0.5 * (t1 - t0);
      for (int k = 1; k <= 16; ++k)
      {
        gp_Pnt2d p;
        gp_Vec2d d;
        pc->D1(t0 + h * (gp(k) + 1), p, d);
        edge += gw(k) * h * p.X() * d.Y();
      }
    }
    sum += e.Orientation() == TopAbs_REVERSED ? -edge : edge;
  }
  return sum;
}

static bool same_area(const TopoDS_Face& a, const TopoDS_Face& f)
{
  // Surfaces of revolution of one kind (cylinders, cones, tori): a face turned about the axis keeps its area, so equal
  // parameter-domain areas accept quickly (a tube's face with holes bounded by B-spline rims: 8 ms a face adaptively;
  // learning-center-michael's rounded holes' tori, 10 of Fillet 2's 90 ms).
  TopLoc_Location l0, l1;
  const occ::handle<Geom_Surface> s0 = BRep_Tool::Surface(a, l0), s1 = BRep_Tool::Surface(f, l1);
  auto kind = [](const occ::handle<Geom_Surface>& g) {
    return !occ::down_cast<Geom_CylindricalSurface>(g).IsNull() ? 1 : !occ::down_cast<Geom_ConicalSurface>(g).IsNull() ? 2 : !occ::down_cast<Geom_ToroidalSurface>(g).IsNull() ? 3 : 0;
  };
  if (const int k = kind(s0); k != 0 && k == kind(s1))
  {
    const double d0 = std::abs(uv_area(a)), d1 = std::abs(uv_area(f));
    // (Within 1e-6, tighter than the measure's 1e-5 below: the Gauss rule isn't exact on approximated curves, a
    // rounded hole's torus reads 5e-7 apart. Else measured: a move rebuilds some edges' curves a little,
    // cf-straight-spline's shafts.)
    if (std::isfinite(d0) && std::isfinite(d1) && std::abs(d1 - d0) <= 1e-6 * d0)
      return true;
  }
  // (Adaptively, to 1e-7: the fixed rule was 1e-3 off on a tube's face with holes bounded by joined B-spline rims.)
  GProp_GProps g0, g1;
  BRepGProp::SurfaceProperties(a, g0, 1e-7);
  BRepGProp::SurfaceProperties(f, g1, 1e-7);
  return std::abs(g1.Mass() - g0.Mass()) <= 1e-5 * std::abs(g0.Mass());
}

// Whether the faces of `out` that use any of `edges` are valid (a face and edges replaced in a valid solid: the other
// faces are as they were; the whole solid's check was 5 ms a move on motor-mount-jack's tube).
static bool valid_around(const TopoDS_Shape& out, const std::vector<TopoDS_Shape>& edges)
{
  for (TopExp_Explorer fx(out, TopAbs_FACE); fx.More(); fx.Next())
  {
    bool uses = false;
    for (TopExp_Explorer ex(fx.Current(), TopAbs_EDGE); ex.More() && !uses; ex.Next())
      for (const TopoDS_Shape& e : edges)
        uses = uses || ex.Current().IsSame(e);
    if (uses && !BRepCheck_Analyzer(fx.Current()).IsValid())
      return false;
  }
  return true;
}

// `S` (a cylinder, cone or torus, located) with its frame turned about its axis so that its u = 0 lies towards `p`.
occ::handle<Geom_ElementarySurface> turned_to(const occ::handle<Geom_Surface>& S, const gp_Pnt& p)
{
  const occ::handle<Geom_ElementarySurface> el = occ::down_cast<Geom_ElementarySurface>(S->Copy());
  if (el.IsNull())
    return el;
  const gp_Ax3 a = el->Position();
  gp_Vec       d(a.Location(), p);
  d -= gp_Vec(a.Direction()) * d.Dot(gp_Vec(a.Direction()));
  if (d.Magnitude() < 1e-12)
    return {};
  gp_Ax3 b(a.Location(), a.Direction(), gp_Dir(d));
  if (!a.Direct())
    b.YReverse();
  el->SetPosition(b);
  return el;
}

// (u, v) of `p` on a cylinder, cone or torus.
gp_Pnt2d elementary_uv(const occ::handle<Geom_ElementarySurface>& S, const gp_Pnt& p)
{
  double u = 0, v = 0;
  if (auto c = occ::down_cast<Geom_CylindricalSurface>(S); !c.IsNull())
    ElSLib::Parameters(c->Cylinder(), p, u, v);
  else if (auto t = occ::down_cast<Geom_ToroidalSurface>(S); !t.IsNull())
    ElSLib::Parameters(t->Torus(), p, u, v);
  else if (auto k = occ::down_cast<Geom_ConicalSurface>(S); !k.IsNull())
    ElSLib::Parameters(k->Cone(), p, u, v);
  return gp_Pnt2d(u, v);
}

// A hole's cylinder between two rims, each the edge of a coaxial torus or cone (a rounded rim, a countersink) or of a
// plane, where a torus's or cone's seam ends mid-way on its outer loop and splits it (learning-center-michael's
// Fillet 2: both rims' tori, live's 99 / 54 edges / vertices, ours 103 / 58; pipeflange-steven's Fillet 2: a
// countersink's rim on the top face in two arcs, live's 79 / 40, ours 81 / 42; Parasolid's faces have no seams): the
// seams moved together to an angle where the tori's and cones' outer loops all have a vertex, the rims' vertices with
// them; join_loop_pieces then joins the pieces. The shape as it was where none applies or where the faces don't come
// out valid with their areas.
TopoDS_Shape rim_chain_seams(const TopoDS_Shape& s, HHist& hist)
{
  ShapeAncMap ef;
  TopExp::MapShapesAndUniqueAncestors(s, TopAbs_EDGE, TopAbs_FACE, ef);
  for (TopExp_Explorer fx(s, TopAbs_FACE); fx.More(); fx.Next())
  {
    const TopoDS_Face   cf = TopoDS::Face(fx.Current().Oriented(TopAbs_FORWARD));
    const occ::handle<Geom_CylindricalSurface> cs = occ::down_cast<Geom_CylindricalSurface>(BRep_Tool::Surface(cf));
    if (cs.IsNull())
      continue;
    const gp_Cylinder ca = cs->Cylinder();
    // Its seams and its two rims (closed circles round its axis), nothing else.
    std::vector<TopoDS_Edge> cseams, rims;
    bool                     only = true;
    ShapeIMap                seen;
    for (TopExp_Explorer x(cf, TopAbs_EDGE); x.More() && only; x.Next())
    {
      const TopoDS_Edge& e = TopoDS::Edge(x.Current());
      if (seen.Contains(e))
        continue;
      seen.Add(e);
      if (BRep_Tool::IsClosed(e, cf))
      {
        cseams.push_back(e);
        continue;
      }
      TopoDS_Vertex v0, v1;
      TopExp::Vertices(e, v0, v1);
      BRepAdaptor_Curve c(e);
      only = !v0.IsNull() && v0.IsSame(v1) && c.GetType() == GeomAbs_Circle && c.Circle().Axis().Direction().IsParallel(ca.Axis().Direction(), 1e-9);
      rims.push_back(e);
    }
    if (!only || cseams.size() != 1 || rims.size() != 2)
      continue;
    // Each rim's other face: a torus or cone about the same axis with a seam, or a plane.
    struct Side
    {
      TopoDS_Edge                         rim;
      TopoDS_Face                         face;
      occ::handle<Geom_ElementarySurface> ts; // null: a plane
      std::vector<TopoDS_Edge>            seams, rest;
      std::vector<std::pair<double, TopoDS_Vertex>> at; // the outer loop's vertices off the seams, by angle
    };
    std::vector<Side> sides;
    for (const TopoDS_Edge& rim : rims)
    {
      const ShapeList* fs = ef.Seek(rim);
      if (fs == nullptr || fs->Extent() != 2)
        break;
      const TopoDS_Face tf = TopoDS::Face((fs->First().IsSame(cf) ? fs->Last() : fs->First()).Oriented(TopAbs_FORWARD));
      const occ::handle<Geom_Surface> gs = BRep_Tool::Surface(tf);
      if (!occ::down_cast<Geom_Plane>(gs).IsNull())
      {
        sides.push_back(Side{rim, tf, {}, {}, {}, {}});
        continue;
      }
      occ::handle<Geom_ElementarySurface> ts = occ::down_cast<Geom_ToroidalSurface>(gs);
      if (ts.IsNull())
        ts = occ::down_cast<Geom_ConicalSurface>(gs);
      if (ts.IsNull() || !ts->Position().Axis().IsParallel(ca.Axis(), 1e-9) || gp_Lin(ca.Axis()).Distance(ts->Position().Location()) > 1e-9 * (1 + ca.Radius()))
        break;
      Side sd{rim, tf, ts, {}, {}, {}};
      for (TopExp_Explorer x(tf, TopAbs_EDGE); x.More(); x.Next())
      {
        const TopoDS_Edge& e = TopoDS::Edge(x.Current());
        if (e.IsSame(rim) || std::any_of(sd.seams.begin(), sd.seams.end(), [&](const TopoDS_Edge& q) { return q.IsSame(e); }) || std::any_of(sd.rest.begin(), sd.rest.end(), [&](const TopoDS_Edge& q) { return q.IsSame(e); }))
          continue;
        (BRep_Tool::IsClosed(e, tf) ? sd.seams : sd.rest).push_back(e);
      }
      if (sd.seams.size() != 1 || sd.rest.empty())
        break;
      ShapeIMap on_seam, rest_v;
      TopExp::MapShapes(sd.seams[0], TopAbs_VERTEX, on_seam);
      for (const TopoDS_Edge& e : sd.rest)
        TopExp::MapShapes(e, TopAbs_VERTEX, rest_v);
      for (int i = 1; i <= rest_v.Extent(); ++i)
        if (!on_seam.Contains(rest_v(i)))
          sd.at.push_back({elementary_uv(cs, BRep_Tool::Pnt(TopoDS::Vertex(rest_v(i)))).X(), TopoDS::Vertex(rest_v(i))});
      sides.push_back(sd);
    }
    if (sides.size() != 2)
      continue;
    // Only where a torus's seam ends between two pieces of one curve (smooth, both on the same other face): what the
    // move undoes.
    auto splits = [&](const Side& sd) {
      TopoDS_Vertex a0, a1;
      TopExp::Vertices(sd.seams[0], a0, a1);
      for (const TopoDS_Vertex& j : {a0, a1})
      {
        std::vector<gp_Vec>       ds;
        std::vector<TopoDS_Shape> others;
        for (const TopoDS_Edge& e : sd.rest)
          for (TopExp_Explorer w(e, TopAbs_VERTEX); w.More(); w.Next())
            if (w.Current().IsSame(j))
            {
              BRepAdaptor_Curve c(e);
              gp_Pnt            p;
              gp_Vec            d;
              c.D1(BRep_Tool::Parameter(TopoDS::Vertex(w.Current()), e), p, d);
              ds.push_back(d);
              if (const ShapeList* fs = ef.Seek(e))
                for (ShapeList::Iterator it(*fs); it.More(); it.Next())
                  if (!it.Value().IsSame(sd.face))
                    others.push_back(it.Value());
              break;
            }
        if (ds.size() == 2 && others.size() == 2 && others[0].IsSame(others[1]) && ds[0].Magnitude() > 1e-12 && ds[1].Magnitude() > 1e-12
            && ds[0].Crossed(ds[1]).Magnitude() <= 1e-6 * ds[0].Magnitude() * ds[1].Magnitude())
          return true;
      }
      return false;
    };
    if (!(sides[0].ts.IsNull() ? false : splits(sides[0])) && !(sides[1].ts.IsNull() ? false : splits(sides[1])))
      continue;
    // The angle the seamed sides' outer loops all have a vertex at, nearest the seam.
    const double old   = elementary_uv(cs, BRep_Tool::Pnt(TopExp::FirstVertex(cseams[0]))).X();
    const int    first = sides[0].ts.IsNull() ? 1 : 0;
    double       theta = 0, best = std::numeric_limits<double>::infinity();
    TopoDS_Vertex V[2];
    for (const auto& [a0, v0] : sides[(size_t)first].at)
    {
      TopoDS_Vertex v1;
      if (!sides[(size_t)(1 - first)].ts.IsNull())
      {
        for (const auto& [a1, x1] : sides[(size_t)(1 - first)].at)
          if (std::abs(std::remainder(a0 - a1, 2 * M_PI)) < 1e-9)
            v1 = x1;
        if (v1.IsNull())
          continue;
      }
      if (std::abs(std::remainder(a0 - old, 2 * M_PI)) < best)
      {
        best          = std::abs(std::remainder(a0 - old, 2 * M_PI));
        theta         = a0;
        V[first]      = v0;
        V[1 - first]  = v1;
      }
    }
    if (V[first].IsNull() || best < 1e-9)
      continue;
    const gp_Pnt toward = cs->Value(theta, 0);
    const occ::handle<Geom_ElementarySurface> cn = turned_to(cs, toward);
    if (cn.IsNull())
      continue;
    BRep_Builder B;
    double       tol = BRep_Tool::Tolerance(cf);
    for (const Side& sd : sides)
      tol = std::max({tol, BRep_Tool::Tolerance(sd.face), BRep_Tool::Tolerance(sd.rim)});
    TopoDS_Face Fc;
    B.MakeFace(Fc, cn, tol);
    // The rims, from the turned cylinder (their parameter its u): a vertex at u = 0.
    double      vc[2];
    TopoDS_Edge R[2];
    TopoDS_Vertex VR[2];
    for (int i = 0; i < 2; ++i)
    {
      vc[i] = elementary_uv(cn, BRepAdaptor_Curve(sides[(size_t)i].rim).Value(0)).Y();
      B.MakeVertex(VR[i], cn->Value(0, vc[i]), tol);
      B.MakeEdge(R[i], cn->VIso(vc[i]), tol);
      B.Add(R[i], VR[i].Oriented(TopAbs_FORWARD));
      B.Add(R[i], VR[i].Oriented(TopAbs_REVERSED));
      B.Range(R[i], 0, 2 * M_PI);
      B.UpdateEdge(R[i], new Geom2d_Line(gp_Pnt2d(0, vc[i]), gp_Dir2d(1, 0)), Fc, tol);
      B.Range(R[i], Fc, 0, 2 * M_PI);
    }
    const int lo = vc[0] < vc[1] ? 0 : 1, hi = 1 - lo;
    TopoDS_Edge cseam;
    B.MakeEdge(cseam, cn->UIso(0), tol);
    B.Add(cseam, VR[lo].Oriented(TopAbs_FORWARD));
    B.Add(cseam, VR[hi].Oriented(TopAbs_REVERSED));
    B.Range(cseam, vc[lo], vc[hi]);
    B.UpdateEdge(cseam, new Geom2d_Line(gp_Pnt2d(2 * M_PI, 0), gp_Dir2d(0, 1)), new Geom2d_Line(gp_Pnt2d(0, 0), gp_Dir2d(0, 1)), Fc, tol);
    B.Range(cseam, Fc, vc[lo], vc[hi]);
    {
      TopoDS_Wire W;
      B.MakeWire(W);
      B.Add(W, R[lo]);
      B.Add(W, cseam.Oriented(TopAbs_FORWARD));
      B.Add(W, R[hi].Reversed());
      B.Add(W, cseam.Oriented(TopAbs_REVERSED));
      W.Closed(true);
      B.Add(Fc, W);
    }
    // Each torus: turned so its u = 0 lies at the vertex; its rim, a seam from the rim's vertex to the outer loop's,
    // the loop's own curves moved by the turn.
    TopoDS_Face Ft[2];
    TopoDS_Edge tseam[2];
    bool        ok = true;
    for (int i = 0; i < 2 && ok; ++i)
    {
      const Side& sd = sides[(size_t)i];
      if (sd.ts.IsNull())
        continue;
      const occ::handle<Geom_ElementarySurface> tn = turned_to(sd.ts, BRep_Tool::Pnt(V[i]));
      if (tn.IsNull())
      {
        ok = false;
        break;
      }
      B.MakeFace(Ft[i], tn, tol);
      // The old curves' u and v: the rim's v and the vertex's (u, v) on the old face as its curves have them.
      double                    f2, l2;
      occ::handle<Geom2d_Curve> rpc = BRep_Tool::CurveOnSurface(sd.rim, sd.face, f2, l2);
      if (rpc.IsNull())
      {
        ok = false;
        break;
      }
      const double v_rim = rpc->Value(f2).Y();
      double       uV = 0, vV = 0;
      bool         found = false;
      for (const TopoDS_Edge& e : sd.rest)
      {
        TopoDS_Vertex a0, a1;
        TopExp::Vertices(e, a0, a1);
        if (!(a0.IsSame(V[i]) || a1.IsSame(V[i])))
          continue;
        const occ::handle<Geom2d_Curve> pc = BRep_Tool::CurveOnSurface(e, sd.face, f2, l2);
        if (pc.IsNull())
          continue;
        const gp_Pnt2d q = pc->Value(BRep_Tool::Parameter(V[i], e));
        uV               = q.X();
        vV               = q.Y();
        found            = true;
        break;
      }
      if (!found)
      {
        ok = false;
        break;
      }
      // The rim on this torus: its parameter (the cylinder's turned u) against the torus's turned u.
      const double t1  = 1.0;
      const double ut1 = std::remainder(elementary_uv(tn, BRepAdaptor_Curve(R[i]).Value(t1)).X(), 2 * M_PI);
      const bool   same = std::abs(ut1 - t1) < 1e-6;
      if (!same && std::abs(ut1 + t1) > 1e-6)
      {
        ok = false;
        break;
      }
      const occ::handle<Geom2d_Line> rl = same ? new Geom2d_Line(gp_Pnt2d(0, v_rim), gp_Dir2d(1, 0)) : new Geom2d_Line(gp_Pnt2d(2 * M_PI, v_rim), gp_Dir2d(-1, 0));
      B.UpdateEdge(R[i], rl, Ft[i], tol);
      B.Range(R[i], Ft[i], 0, 2 * M_PI);
      const TopoDS_Edge plus_u = same ? R[i] : TopoDS::Edge(R[i].Reversed());
      // The seam: the turned torus's meridian at u = 0 (its parameter v), from the lower v to the higher.
      const bool   up = vV > v_rim;
      const double va = std::min(vV, v_rim), vb = std::max(vV, v_rim);
      B.MakeEdge(tseam[i], tn->UIso(0), tol);
      B.Add(tseam[i], (up ? VR[i] : V[i]).Oriented(TopAbs_FORWARD));
      B.Add(tseam[i], (up ? V[i] : VR[i]).Oriented(TopAbs_REVERSED));
      B.Range(tseam[i], va, vb);
      B.UpdateEdge(tseam[i], new Geom2d_Line(gp_Pnt2d(2 * M_PI, 0), gp_Dir2d(0, 1)), new Geom2d_Line(gp_Pnt2d(0, 0), gp_Dir2d(0, 1)), Ft[i], tol);
      B.Range(tseam[i], Ft[i], va, vb);
      // The outer loop's curves, turned and put in [0, 2 pi).
      for (const TopoDS_Edge& e : sd.rest)
      {
        occ::handle<Geom2d_Curve> pc = BRep_Tool::CurveOnSurface(e, sd.face, f2, l2);
        if (pc.IsNull())
        {
          ok = false;
          break;
        }
        const double um = pc->Value(0.5 * (f2 + l2)).X() - uV;
        const double k  = std::floor(um / (2 * M_PI));
        pc              = occ::down_cast<Geom2d_Curve>(pc->Translated(gp_Vec2d(-uV - 2 * M_PI * k, 0)));
        B.UpdateEdge(e, pc, Ft[i], BRep_Tool::Tolerance(e));
        B.Range(e, Ft[i], f2, l2);
      }
      if (!ok)
        break;
      // The loop from V as the old face ran it.
      std::vector<TopoDS_Edge> uses;
      for (TopoDS_Iterator w(sd.face); w.More(); w.Next())
        for (TopoDS_Iterator x(w.Value()); x.More(); x.Next())
          for (const TopoDS_Edge& e : sd.rest)
            if (x.Value().IsSame(e))
              uses.push_back(TopoDS::Edge(x.Value()));
      std::vector<TopoDS_Edge> chain;
      TopoDS_Vertex            at = V[i];
      std::vector<bool>        used(uses.size(), false);
      do
      {
        size_t next = uses.size();
        for (size_t j = 0; j < uses.size() && next == uses.size(); ++j)
          if (!used[j] && TopExp::FirstVertex(uses[j], true).IsSame(at))
            next = j;
        if (next == uses.size())
        {
          ok = false;
          break;
        }
        used[next] = true;
        chain.push_back(uses[next]);
        at = TopExp::LastVertex(uses[next], true);
      } while (!at.IsSame(V[i]));
      if (!ok || chain.size() != uses.size())
      {
        ok = false;
        break;
      }
      TopoDS_Wire W;
      B.MakeWire(W);
      if (up)
      {
        B.Add(W, plus_u);
        B.Add(W, tseam[i].Oriented(TopAbs_FORWARD));
        for (const TopoDS_Edge& e : chain)
          B.Add(W, e);
        B.Add(W, tseam[i].Oriented(TopAbs_REVERSED));
      }
      else
      {
        B.Add(W, plus_u.Reversed());
        B.Add(W, tseam[i].Oriented(TopAbs_REVERSED));
        for (const TopoDS_Edge& e : chain)
          B.Add(W, e);
        B.Add(W, tseam[i].Oriented(TopAbs_FORWARD));
      }
      W.Closed(true);
      B.Add(Ft[i], W);
      ok = same_area(sd.face, Ft[i]);
    }
    // (The new faces checked in the solid, valid_around's.)
    if (!ok || !same_area(cf, Fc))
      continue;
    occ::handle<BRepTools_ReShape> rs = new BRepTools_ReShape;
    rs->Replace(cf, Fc);
    std::vector<TopoDS_Shape> around{R[0], R[1], cseam};
    for (int i = 0; i < 2; ++i)
      if (sides[(size_t)i].ts.IsNull())
      {
        // A plane keeps its face, the rim swapped for the new one (the same way round).
        const bool same = BRepAdaptor_Curve(sides[(size_t)i].rim).Circle().Axis().Direction().Dot(BRepAdaptor_Curve(R[i]).Circle().Axis().Direction()) > 0;
        rs->Replace(sides[(size_t)i].rim.Oriented(TopAbs_FORWARD), same ? R[i] : TopoDS::Edge(R[i].Reversed()));
      }
      else
      {
        rs->Replace(sides[(size_t)i].face, Ft[i]);
        around.push_back(tseam[i]);
      }
    const TopoDS_Shape out = rs->Apply(s);
    if (out.IsNull() || !valid_around(out, around))
      continue;
    if (hist.IsNull())
      hist = new BRepTools_History();
    HHist h = new BRepTools_History();
    h->AddModified(cf, Fc);
    for (int i = 0; i < 2; ++i)
    {
      h->AddModified(sides[(size_t)i].rim, R[i]);
      if (sides[(size_t)i].ts.IsNull())
        continue;
      h->AddModified(sides[(size_t)i].face, Ft[i]);
      h->Remove(sides[(size_t)i].seams[0]);
    }
    h->Remove(cseams[0]);
    hist->Merge(h);
    return rim_chain_seams(out, hist);
  }
  return s;
}

// A cylinder face's seam moved: its face `a`, the new face `F`, its end circles each with what replaces it in the part
// (as the part uses it), the seams that go.
struct BandMove
{
  TopoDS_Face                                      a, F;
  std::vector<std::pair<TopoDS_Edge, TopoDS_Edge>> ends;
  std::vector<TopoDS_Edge>                         seams;
};

// The seams `moves` moved in `s` with one rebuild of the part (faces with no edge in common). Null where the faces
// around the new end circles don't come out valid.
TopoDS_Shape apply_band_moves(const TopoDS_Shape& s, const std::vector<BandMove>& moves, HHist& hist)
{
  occ::handle<BRepTools_ReShape> rs = new BRepTools_ReShape;
  std::vector<TopoDS_Shape>      made;
  for (const BandMove& m : moves)
  {
    rs->Replace(m.a, m.F);
    for (const auto& [old, ring] : m.ends)
    {
      rs->Replace(old.Oriented(TopAbs_FORWARD), ring);
      made.push_back(ring);
    }
  }
  const TopoDS_Shape out = rs->Apply(s);
  if (out.IsNull() || !valid_around(out, made))
    return {};
  if (hist.IsNull())
    hist = new BRepTools_History();
  HHist h = rs->History();
  if (h.IsNull())
    h = new BRepTools_History();
  for (const BandMove& m : moves)
  {
    if (h->Modified(m.a).IsEmpty())
      h->AddModified(m.a, m.F);
    for (const TopoDS_Edge& e : m.seams)
      h->Remove(e);
  }
  hist->Merge(h);
  return out;
}

// A cylinder face between one end circle and a chain of other edges round the axis whose seam splits the chain (a
// shaft's band below spline slots, a run-out crossing the seam, cf-straight-spline; live's faces have no seams, its
// run-out is one edge): the seam moved to run from the circle to the chain's vertex nearest it, the circle's vertex
// with it; join_loop_pieces then joins what the old seam split. Null where it doesn't apply or doesn't come out valid
// with the same area (`ef` the part's edges' faces).
std::optional<BandMove> seam_vertex_face(const TopoDS_Face& a, const gp_Cylinder& ca, const std::vector<TopoDS_Edge>& seams, const TopoDS_Edge& end,
                                         const std::vector<TopoDS_Edge>& rest, const ShapeAncMap& ef)
{
  auto uv = [&ca](const gp_Pnt& p) {
    double u, v;
    ElSLib::Parameters(ca, p, u, v);
    return gp_Pnt2d(u, v);
  };
  BRepAdaptor_Curve ec(end);
  const double      v_ring = uv(ec.Value(ec.FirstParameter())).Y();
  ShapeIMap         seam_v, chain_v;
  for (const TopoDS_Edge& e : seams)
    TopExp::MapShapes(e, TopAbs_VERTEX, seam_v);
  for (const TopoDS_Edge& e : rest)
    TopExp::MapShapes(e, TopAbs_VERTEX, chain_v);
  // A joint of the chain: two chain edges on the same other face going on smoothly, pieces of one curve (where OCCT's
  // seam split it; not a corner, nor where a line runs on tangent from an ellipse).
  auto joint = [&](const TopoDS_Vertex& x) {
    std::vector<gp_Vec>       ds;
    std::vector<TopoDS_Shape> others;
    for (const TopoDS_Edge& e : rest)
      for (TopExp_Explorer w(e, TopAbs_VERTEX); w.More(); w.Next())
        if (w.Current().IsSame(x))
        {
          BRepAdaptor_Curve c(e);
          gp_Pnt            p;
          gp_Vec            d;
          c.D1(BRep_Tool::Parameter(TopoDS::Vertex(w.Current()), e), p, d);
          ds.push_back(d);
          if (const ShapeList* fs = ef.Seek(e))
            for (ShapeList::Iterator it(*fs); it.More(); it.Next())
              if (!it.Value().IsSame(a))
                others.push_back(it.Value());
          break;
        }
    return ds.size() == 2 && others.size() == 2 && others[0].IsSame(others[1]) && ds[0].Magnitude() > 1e-12 && ds[1].Magnitude() > 1e-12
           && ds[0].Crossed(ds[1]).Magnitude() <= 1e-6 * ds[0].Magnitude() * ds[1].Magnitude();
  };
  for (int i = 1; i <= seam_v.Extent(); ++i)
    if (chain_v.Contains(seam_v(i)) && !joint(TopoDS::Vertex(seam_v(i))))
      return {};
  // The loop round the axis: the chain edges joined to where the seam meets them (not a hole's loop, which the seam
  // can't end on: bushing2-0-joshua's window through the wall lies nearer the circle than the notched end).
  ShapeIMap round_v;
  for (int i = 1; i <= seam_v.Extent(); ++i)
    if (chain_v.Contains(seam_v(i)))
      round_v.Add(seam_v(i));
  for (bool grew = true; grew;)
  {
    grew = false;
    for (const TopoDS_Edge& e : rest)
    {
      TopoDS_Vertex e0, e1;
      TopExp::Vertices(e, e0, e1);
      if (e0.IsNull() || e1.IsNull() || round_v.Contains(e0) == round_v.Contains(e1))
        continue;
      round_v.Add(e0);
      round_v.Add(e1);
      grew = true;
    }
  }
  // An edge of the chain along the axis at angle `alpha` (all of it on that line).
  auto along = [&](const TopoDS_Edge& e, double alpha) {
    BRepAdaptor_Curve c(e);
    for (int k = 0; k <= 8; ++k)
      if (std::abs(std::remainder(uv(c.Value(c.FirstParameter() + (c.LastParameter() - c.FirstParameter()) * k / 8.0)).X() - alpha, 2 * M_PI)) >= 1e-6)
        return false;
    return true;
  };
  // (No chain edge runs at a candidate's angle between its ends: it would sit on the seam, on one side of it or the
  // other; but one along the axis from the candidate itself goes on from the seam, its side known below.)
  auto clear_at = [&](double alpha, const TopoDS_Vertex& x) {
    for (const TopoDS_Edge& e : rest)
    {
      TopoDS_Vertex e0, e1;
      TopExp::Vertices(e, e0, e1);
      if ((x.IsSame(e0) || x.IsSame(e1)) && along(e, alpha))
        continue;
      BRepAdaptor_Curve c(e);
      for (int k = 1; k < 32; ++k)
        if (std::abs(std::remainder(uv(c.Value(c.FirstParameter() + (c.LastParameter() - c.FirstParameter()) * k / 32.0)).X() - alpha, 2 * M_PI)) < 1e-6)
          return false;
    }
    return true;
  };
  // Nothing of the chain between the circle and x at x's angle: no sample there, nor two samples either side of it
  // (bushing2-0-joshua's window through the wall crosses it between samples).
  auto open_to = [&](const TopoDS_Vertex& x) {
    const gp_Pnt2d px = uv(BRep_Tool::Pnt(x));
    for (const TopoDS_Edge& e : rest)
    {
      BRepAdaptor_Curve c(e);
      double            du0 = 0;
      for (int k = 0; k <= 32; ++k)
      {
        const gp_Pnt2d p  = uv(c.Value(c.FirstParameter() + (c.LastParameter() - c.FirstParameter()) * k / 32.0));
        const double   du = std::remainder(p.X() - px.X(), 2 * M_PI);
        const bool     between = (p.Y() - v_ring) * (px.Y() - p.Y()) > 0;
        if (between && ((k > 0 && k < 32 && std::abs(du) < 1e-3) || (k > 0 && std::abs(du) > 1e-9 && std::abs(du0) > 1e-9 && du * du0 < 0 && std::abs(du - du0) < M_PI)))
          return false;
        du0 = du;
      }
    }
    return true;
  };
  TopoDS_Vertex V;
  double        best = std::numeric_limits<double>::infinity();
  for (int i = 1; i <= chain_v.Extent(); ++i)
  {
    const TopoDS_Vertex& x = TopoDS::Vertex(chain_v(i));
    const double         d = std::abs(uv(BRep_Tool::Pnt(x)).Y() - v_ring);
    if (!seam_v.Contains(x) && round_v.Contains(x) && d < best - 1e-12 && !joint(x) && clear_at(uv(BRep_Tool::Pnt(x)).X(), x) && open_to(x))
    {
      best = d;
      V    = x;
    }
  }
  if (V.IsNull() || best < 1e-9)
    return {};
  const gp_Pnt2d pV    = uv(BRep_Tool::Pnt(V));
  const double   alpha = pV.X();
  const bool     up    = pV.Y() > v_ring;
  const gp_Ax3& A = ca.Position();
  BRep_Builder  B;
  double        tol = std::max(BRep_Tool::Tolerance(a), BRep_Tool::Tolerance(end));
  const gp_Dir  n   = gp_Dir(gp_Vec(A.XDirection()).Crossed(gp_Vec(A.YDirection())));
  // (The end circle as it was, framed so its parameter is the cylinder's u: rebuilt from the cylinder, its radius a
  // nanometre off the Boolean's moved a pin's union by 6e-4 mm³.)
  const gp_Circ oc = ec.Circle();
  const gp_Circ rc(gp_Ax2(oc.Location(), n, A.XDirection()), oc.Radius());
  TopoDS_Vertex vr;
  B.MakeVertex(vr, ElCLib::Value(alpha, rc), tol);
  TopoDS_Edge ring;
  B.MakeEdge(ring, new Geom_Circle(rc), tol);
  B.Add(ring, vr.Oriented(TopAbs_FORWARD));
  B.Add(ring, vr.Oriented(TopAbs_REVERSED));
  B.Range(ring, alpha, alpha + 2 * M_PI);
  TopoDS_Edge seam;
  B.MakeEdge(seam, new Geom_Line(ElCLib::Value(alpha, rc), up ? A.Direction() : A.Direction().Reversed()), tol);
  B.Add(seam, vr.Oriented(TopAbs_FORWARD));
  B.Add(seam, V.Oriented(TopAbs_REVERSED));
  B.Range(seam, 0, std::abs(pV.Y() - v_ring));
  TopoDS_Face F;
  TopLoc_Location la;
  B.MakeFace(F, occ::down_cast<Geom_Surface>(BRep_Tool::Surface(a, la)->Copy()), la, BRep_Tool::Tolerance(a));
  B.UpdateEdge(ring, new Geom2d_Line(gp_Pnt2d(0, v_ring), gp_Dir2d(1, 0)), F, tol);
  B.Range(ring, F, alpha, alpha + 2 * M_PI);
  // Going up the face's material is on the circle's +u side: up the seam at alpha + 2 pi, back down at alpha.
  const occ::handle<Geom2d_Line> hi = new Geom2d_Line(gp_Pnt2d(alpha + 2 * M_PI, v_ring), gp_Dir2d(0, up ? 1 : -1));
  const occ::handle<Geom2d_Line> lo = new Geom2d_Line(gp_Pnt2d(alpha, v_ring), gp_Dir2d(0, up ? 1 : -1));
  B.UpdateEdge(seam, up ? hi : lo, up ? lo : hi, F, tol);
  B.Range(seam, F, 0, std::abs(pV.Y() - v_ring));
  for (const TopoDS_Edge& e : rest)
  {
    double                    f2, l2;
    occ::handle<Geom2d_Curve> pc = BRep_Tool::CurveOnSurface(e, a, f2, l2);
    if (pc.IsNull())
      return {};
    const double um = pc->Value(0.5 * (f2 + l2)).X();
    const double k  = std::floor((alpha + 2 * M_PI - um) / (2 * M_PI));
    if (k != 0)
      pc = occ::down_cast<Geom2d_Curve>(pc->Translated(gp_Vec2d(2 * M_PI * k, 0)));
    B.UpdateEdge(e, pc, F, BRep_Tool::Tolerance(e));
    B.Range(e, F, f2, l2);
  }
  // The other edges as the face uses them, in loops: the one through V into the outer wire, the rest holes.
  std::vector<TopoDS_Edge> uses;
  for (TopoDS_Iterator w(a); w.More(); w.Next())
    for (TopoDS_Iterator x(w.Value()); x.More(); x.Next())
      for (const TopoDS_Edge& e : rest)
        if (x.Value().IsSame(e))
          uses.push_back(TopoDS::Edge(x.Value()));
  std::vector<bool> used(uses.size(), false);
  auto              loop_from = [&](size_t at, std::vector<TopoDS_Edge>& out) {
    const TopoDS_Vertex start = TopExp::FirstVertex(uses[at], true);
    while (true)
    {
      used[at] = true;
      out.push_back(uses[at]);
      const TopoDS_Vertex last = TopExp::LastVertex(uses[at], true);
      if (last.IsSame(start))
        return true;
      size_t next = uses.size();
      for (size_t j = 0; j < uses.size() && next == uses.size(); ++j)
        if (!used[j] && TopExp::FirstVertex(uses[j], true).IsSame(last))
          next = j;
      if (next == uses.size())
        return false;
      at = next;
    }
  };
  size_t from_v = uses.size();
  for (size_t k = 0; k < uses.size(); ++k)
    if (TopExp::FirstVertex(uses[k], true).IsSame(V))
    {
      if (from_v != uses.size())
        return {};
      from_v = k;
    }
  std::vector<TopoDS_Edge> chain;
  if (from_v == uses.size() || !loop_from(from_v, chain))
    return {};
  // An edge along the axis from V on the new seam's line: on the side the wire leaves V by (from the ring up the seam
  // at alpha + 2 pi, so on at alpha + 2 pi; from a ring above, down at alpha) or comes back to V by (the other).
  for (const TopoDS_Edge* e : {&chain.front(), &chain.back()})
  {
    if (!along(*e, alpha))
      continue;
    double                    f2, l2;
    occ::handle<Geom2d_Curve> pc = BRep_Tool::CurveOnSurface(*e, F, f2, l2);
    if (pc.IsNull())
      return {};
    const double want = (e == &chain.front()) == up ? alpha + 2 * M_PI : alpha;
    pc = occ::down_cast<Geom2d_Curve>(pc->Translated(gp_Vec2d(want - pc->Value(0.5 * (f2 + l2)).X(), 0)));
    B.UpdateEdge(*e, pc, F, BRep_Tool::Tolerance(*e));
    B.Range(*e, F, f2, l2);
  }
  TopoDS_Wire W;
  B.MakeWire(W);
  B.Add(W, up ? ring : TopoDS::Edge(ring.Reversed()));
  B.Add(W, seam.Oriented(TopAbs_FORWARD));
  for (const TopoDS_Edge& e : chain)
    B.Add(W, e);
  B.Add(W, seam.Oriented(TopAbs_REVERSED));
  W.Closed(true);
  B.Add(F, W);
  for (size_t k = 0; k < uses.size(); ++k)
  {
    if (used[k])
      continue;
    std::vector<TopoDS_Edge> loop;
    if (!loop_from(k, loop))
      return {};
    TopoDS_Wire hole;
    B.MakeWire(hole);
    for (const TopoDS_Edge& e : loop)
      B.Add(hole, e);
    hole.Closed(true);
    B.Add(F, hole);
  }
  if (!BRepCheck_Analyzer(F).IsValid() || !same_area(a, F))
    return {};
  const bool same = BRepAdaptor_Curve(end).Circle().Axis().Direction().Dot(gp_Vec(n)) > 0;
  return BandMove{a, F, {{end, same ? ring : TopoDS::Edge(ring.Reversed())}}, seams};
}

// Cylinder band `a` (between the end circles `ends`, its seams `seams`, its other edges `rest`) with its seam moved to
// angle `alpha`, the end circles' vertices with it (`la` its surface's location). None where the face doesn't come out
// valid with the same area.
std::optional<BandMove> band_seam_face(const TopoDS_Face& a, TopLoc_Location la, const gp_Cylinder& ca, const std::vector<TopoDS_Edge>& seams,
                                       const std::vector<TopoDS_Edge>& ends, const std::vector<TopoDS_Edge>& rest, double alpha)
{
  bool ok = true;
  const double  r = ca.Radius();
  const gp_Ax3& A = ca.Position();
  auto          v_of = [&](const TopoDS_Edge& e) {
    BRepAdaptor_Curve c(e);
    double            u, v;
    ElSLib::Parameters(ca, c.Value(c.FirstParameter()), u, v);
    return v;
  };
  const bool   first_low = v_of(ends[0]) < v_of(ends[1]);
  const double lo = v_of(ends[first_low ? 0 : 1]), hi = v_of(ends[first_low ? 1 : 0]);
  BRep_Builder B;
  double       tol = BRep_Tool::Tolerance(a);
  for (const TopoDS_Edge& e : ends)
    tol = std::max(tol, BRep_Tool::Tolerance(e));
  // The end circles again, their vertex at alpha, their parameter the cylinder's u.
  const gp_Dir n = gp_Dir(gp_Vec(A.XDirection()).Crossed(gp_Vec(A.YDirection())));
  auto         ring = [&](double v, TopoDS_Vertex& vx) {
    B.MakeVertex(vx, ElSLib::Value(alpha, v, ca), tol);
    occ::handle<Geom_Circle> circ = new Geom_Circle(gp_Ax2(A.Location().Translated(gp_Vec(A.Direction()) * v), n, A.XDirection()), r);
    TopoDS_Edge              e;
    B.MakeEdge(e, circ, tol);
    B.Add(e, vx.Oriented(TopAbs_FORWARD));
    B.Add(e, vx.Oriented(TopAbs_REVERSED));
    B.Range(e, alpha, alpha + 2 * M_PI);
    return e;
  };
  TopoDS_Vertex     vlo, vhi;
  const TopoDS_Edge low = ring(lo, vlo), top = ring(hi, vhi);
  occ::handle<Geom_Line> line = new Geom_Line(ElSLib::Value(alpha, lo, ca), A.Direction());
  TopoDS_Edge            seam;
  B.MakeEdge(seam, line, tol);
  B.Add(seam, vlo.Oriented(TopAbs_FORWARD));
  B.Add(seam, vhi.Oriented(TopAbs_REVERSED));
  B.Range(seam, 0, hi - lo);
  // (On a copy of the surface: the edges keep their curves on the old face, whatever comes of this.)
  TopoDS_Face F;
  B.MakeFace(F, occ::down_cast<Geom_Surface>(BRep_Tool::Surface(a, la)->Copy()), la, BRep_Tool::Tolerance(a));
  B.UpdateEdge(low, new Geom2d_Line(gp_Pnt2d(0, lo), gp_Dir2d(1, 0)), F, tol);
  B.Range(low, F, alpha, alpha + 2 * M_PI);
  B.UpdateEdge(top, new Geom2d_Line(gp_Pnt2d(0, hi), gp_Dir2d(1, 0)), F, tol);
  B.Range(top, F, alpha, alpha + 2 * M_PI);
  B.UpdateEdge(seam, new Geom2d_Line(gp_Pnt2d(alpha + 2 * M_PI, lo), gp_Dir2d(0, 1)), new Geom2d_Line(gp_Pnt2d(alpha, lo), gp_Dir2d(0, 1)), F, tol);
  B.Range(seam, F, 0, hi - lo);
  TopoDS_Wire W;
  B.MakeWire(W);
  B.Add(W, low);
  B.Add(W, seam.Oriented(TopAbs_FORWARD));
  B.Add(W, top.Reversed());
  B.Add(W, seam.Oriented(TopAbs_REVERSED));
  B.Add(F, W);
  // The other edges, as the face uses them, a whole number of turns into (alpha, alpha + 2 pi), in loops.
  std::vector<TopoDS_Edge> uses;
  for (TopoDS_Iterator w(a); w.More(); w.Next())
    for (TopoDS_Iterator x(w.Value()); x.More(); x.Next())
      for (const TopoDS_Edge& e : rest)
        if (x.Value().IsSame(e))
          uses.push_back(TopoDS::Edge(x.Value()));
  for (const TopoDS_Edge& e : rest)
  {
    double                    f2, l2;
    occ::handle<Geom2d_Curve> pc = BRep_Tool::CurveOnSurface(e, a, f2, l2);
    const double              um = pc->Value(0.5 * (f2 + l2)).X();
    const double              k  = std::floor((alpha + 2 * M_PI - um) / (2 * M_PI));
    if (k != 0)
      pc = occ::down_cast<Geom2d_Curve>(pc->Translated(gp_Vec2d(2 * M_PI * k, 0)));
    B.UpdateEdge(e, pc, F, BRep_Tool::Tolerance(e));
    B.Range(e, F, f2, l2);
  }
  std::vector<bool> used(uses.size(), false);
  for (size_t k = 0; k < uses.size() && ok; ++k)
  {
    if (used[k])
      continue;
    TopoDS_Wire hole;
    B.MakeWire(hole);
    size_t              at    = k;
    const TopoDS_Vertex start = TopExp::FirstVertex(uses[k], true);
    while (ok)
    {
      used[at] = true;
      B.Add(hole, uses[at]);
      const TopoDS_Vertex end = TopExp::LastVertex(uses[at], true);
      if (end.IsSame(start))
        break;
      size_t next = uses.size();
      for (size_t j = 0; j < uses.size() && next == uses.size(); ++j)
        if (!used[j] && TopExp::FirstVertex(uses[j], true).IsSame(end))
          next = j;
      if (next == uses.size())
        ok = false;
      at = next;
    }
    hole.Closed(true);
    B.Add(F, hole);
  }
  if (!ok || !BRepCheck_Analyzer(F).IsValid() || !same_area(a, F))
    return {};
  BandMove m{a, F, {}, seams};
  for (size_t k = 0; k < 2; ++k)
  {
    const TopoDS_Edge& made = (k == 0) == first_low ? low : top;
    const bool         same = BRepAdaptor_Curve(ends[k]).Circle().Axis().Direction().Dot(gp_Vec(n)) > 0;
    m.ends.emplace_back(ends[k], same ? made : TopoDS::Edge(made.Reversed()));
  }
  return m;
}

// Cylinder band `a` of `s` with its seam moved to angle `alpha` (band_seam_face). Null where it doesn't come out valid
// with the same area.
TopoDS_Shape band_seam_to(const TopoDS_Shape& s, const TopoDS_Face& a, TopLoc_Location la, const gp_Cylinder& ca, const std::vector<TopoDS_Edge>& seams,
                          const std::vector<TopoDS_Edge>& ends, const std::vector<TopoDS_Edge>& rest, double alpha, HHist& hist)
{
  const std::optional<BandMove> m = band_seam_face(a, la, ca, seams, ends, rest, alpha);
  return m ? apply_band_moves(s, {*m}, hist) : TopoDS_Shape();
}

} // namespace

// Face `a` of `s`, a cylinder band between two end circles, with its seam at angle `alpha` (band_seam_to). Null where
// it isn't such a band or the move doesn't come out valid.
TopoDS_Shape band_seam_at(const TopoDS_Shape& s, const TopoDS_Face& face, double alpha, HHist& hist)
{
  const TopoDS_Face                    a = TopoDS::Face(face.Oriented(TopAbs_FORWARD));
  TopLoc_Location                      la;
  occ::handle<Geom_CylindricalSurface> cs = occ::down_cast<Geom_CylindricalSurface>(BRep_Tool::Surface(a, la));
  if (cs.IsNull())
    return {};
  const gp_Cylinder        ca = cs->Cylinder().Transformed(la.Transformation());
  std::vector<TopoDS_Edge> seams, ends, rest;
  ShapeIMap                seen;
  for (TopExp_Explorer x(a, TopAbs_EDGE); x.More(); x.Next())
  {
    const TopoDS_Edge& e = TopoDS::Edge(x.Current());
    if (seen.Contains(e))
      continue;
    seen.Add(e);
    if (BRep_Tool::IsClosed(e, a))
    {
      seams.push_back(e);
      continue;
    }
    TopoDS_Vertex v0, v1;
    TopExp::Vertices(e, v0, v1);
    BRepAdaptor_Curve c(e);
    if (!v0.IsNull() && v0.IsSame(v1) && c.GetType() == GeomAbs_Circle && c.Circle().Axis().Direction().IsParallel(ca.Axis().Direction(), 1e-9))
      ends.push_back(e);
    else
      rest.push_back(e);
  }
  if (seams.empty() || ends.size() != 2)
    return {};
  return band_seam_to(s, a, la, ca, seams, ends, rest, alpha, hist);
}

namespace {

// A cylinder band between two end circles whose seam runs into its other edges (a hole through a tube across the
// tube's seam: the hole's loops split where the seam meets them, dx's CUT-CLOSED-EDGES-SPLIT; Parasolid's faces have no
// seams, live's loops are whole): the seam moved to the widest angle no other edge reaches, the end circles' vertices
// with it, the other edges the face's inner wires. One face at a time; the shape unchanged where nothing applies or
// the result isn't valid with the same area.
TopoDS_Shape move_seams_off_holes(const TopoDS_Shape& s0, HHist& hist)
{
  // Passes over the faces, not those tried before and the same since (held, so their addresses stay theirs); a pass's
  // moves made with one rebuild of the part (faces sharing no edge; wire-clip's Boolean 2: 26 moves, each a rebuild
  // and a pass before), one by one where together they don't come out valid. The part's edges' faces mapped once a
  // pass, where needed.
  TopoDS_Shape              s = s0;
  std::set<const void*>     tried;
  std::vector<TopoDS_Shape> held;
  for (bool again = true; again;)
  {
    again = false;
    ShapeAncMap           ef;
    std::vector<BandMove> batch;
    ShapeIMap             busy;
    for (TopExp_Explorer fx(s, TopAbs_FACE); fx.More(); fx.Next())
    {
      if (!tried.insert(fx.Current().TShape().get()).second)
        continue;
      held.push_back(fx.Current());
      const TopoDS_Face                    a = TopoDS::Face(fx.Current().Oriented(TopAbs_FORWARD));
      TopLoc_Location                      la;
      occ::handle<Geom_CylindricalSurface> cs = occ::down_cast<Geom_CylindricalSurface>(BRep_Tool::Surface(a, la));
      if (cs.IsNull())
        continue;
      const gp_Cylinder ca = cs->Cylinder().Transformed(la.Transformation());
      // Its seams, end circles (closed edges round the axis) and the rest.
      std::vector<TopoDS_Edge> seams, ends, rest;
      ShapeIMap                seen;
      bool                     ok = true;
      for (TopExp_Explorer x(a, TopAbs_EDGE); x.More() && ok; x.Next())
      {
        const TopoDS_Edge& e = TopoDS::Edge(x.Current());
        if (seen.Contains(e))
          continue;
        seen.Add(e);
        if (BRep_Tool::IsClosed(e, a))
        {
          seams.push_back(e);
          continue;
        }
        TopoDS_Vertex v0, v1;
        TopExp::Vertices(e, v0, v1);
        BRepAdaptor_Curve c(e);
        if (!v0.IsNull() && v0.IsSame(v1) && c.GetType() == GeomAbs_Circle && c.Circle().Axis().Direction().IsParallel(ca.Axis().Direction(), 1e-9))
          ends.push_back(e);
        else
          rest.push_back(e);
      }
      if (seams.empty() || ends.empty() || ends.size() > 2 || rest.empty())
        continue;
      // Only where a seam meets the other edges.
      ShapeIMap rest_v;
      for (const TopoDS_Edge& e : rest)
        for (TopExp_Explorer v(e, TopAbs_VERTEX); v.More(); v.Next())
          rest_v.Add(v.Current());
      bool touches = false;
      for (const TopoDS_Edge& e : seams)
        for (TopExp_Explorer v(e, TopAbs_VERTEX); v.More() && !touches; v.Next())
          touches = rest_v.Contains(v.Current());
      if (!touches)
        continue;
      double u0, u1, v0f, v1f;
      BRepTools::UVBounds(a, u0, u1, v0f, v1f);
      if (std::abs(u1 - u0 - 2 * M_PI) > 1e-9)
        continue;
      // (A face sharing an edge with one moved in this pass: the next pass.)
      bool shares = false;
      for (TopExp_Explorer x(a, TopAbs_EDGE); x.More() && !shares; x.Next())
        shares = busy.Contains(x.Current());
      if (shares)
      {
        tried.erase(fx.Current().TShape().get());
        continue;
      }
      auto add = [&](std::optional<BandMove> m) {
        if (!m)
          return;
        for (TopExp_Explorer x(a, TopAbs_EDGE); x.More(); x.Next())
          busy.Add(x.Current());
        batch.push_back(std::move(*m));
      };
      if (ends.size() == 1)
      {
        if (ef.IsEmpty())
          TopExp::MapShapesAndUniqueAncestors(s, TopAbs_EDGE, TopAbs_FACE, ef);
        add(seam_vertex_face(a, ca, seams, ends[0], rest, ef));
        continue;
      }
      // The angles the other edges cover (their curves on the face, sampled): the new seam in the widest gap.
      std::vector<double> us;
      for (const TopoDS_Edge& e : rest)
      {
        double                          f2, l2;
        const occ::handle<Geom2d_Curve> pc = BRep_Tool::CurveOnSurface(e, a, f2, l2);
        if (pc.IsNull())
        {
          ok = false;
          break;
        }
        for (int k = 0; k <= 32; ++k)
          us.push_back(u0 + std::fmod(std::fmod(pc->Value(f2 + (l2 - f2) * k / 32.0).X() - u0, 2 * M_PI) + 2 * M_PI, 2 * M_PI));
      }
      if (!ok || us.empty())
        continue;
      std::sort(us.begin(), us.end());
      double gap = us.front() + 2 * M_PI - us.back(), alpha = us.back() + gap / 2;
      for (size_t k = 0; k + 1 < us.size(); ++k)
        if (us[k + 1] - us[k] > gap)
        {
          gap   = us[k + 1] - us[k];
          alpha = us[k] + gap / 2;
        }
      if (gap < 1e-3)
        continue;
      add(band_seam_face(a, la, ca, seams, ends, rest, alpha));
    }
    if (batch.empty())
      continue;
    again                  = true;
    const TopoDS_Shape out = apply_band_moves(s, batch, hist);
    if (!out.IsNull())
    {
      s = out;
      continue;
    }
    for (const BandMove& m : batch)
      if (const TopoDS_Shape one = apply_band_moves(s, {m}, hist); !one.IsNull())
        s = one;
  }
  return s;
}

// BRepCheck's verdict on a whole part, in parallel (cf-spur-gear's Boolean 2: 160 ms a check, two of them in its
// unify), but on this thread for a part with an edge or vertex looser than a hundredth of it: BRepCheck_Face's
// classification of such a face segfaults on the pool's threads (CRASH-3388).
bool valid_whole(const TopoDS_Shape& s)
{
  Bnd_Box box;
  BRepBndLib::Add(s, box);
  const double loose = box.IsVoid() ? 0 : 1e-2 * std::sqrt(box.SquareExtent());
  bool         tight = loose > 0;
  for (TopExp_Explorer x(s, TopAbs_EDGE); tight && x.More(); x.Next())
    tight = BRep_Tool::Tolerance(TopoDS::Edge(x.Current())) <= loose;
  for (TopExp_Explorer x(s, TopAbs_VERTEX); tight && x.More(); x.Next())
    tight = BRep_Tool::Tolerance(TopoDS::Vertex(x.Current())) <= loose;
  BudgetHold hold;
  return BRepCheck_Analyzer(s, true, tight).IsValid();
}

// Whether `s`, `s0` with faces replaced, is valid: its faces not in `s0` (valid_whole's check of them), then its shells
// (the whole part's check was 100 ms of c2-wire-clip-imported's unify, twice).
bool changed_faces_valid(const TopoDS_Shape& s0, const TopoDS_Shape& s)
{
  ShapeIMap before;
  TopExp::MapShapes(s0, TopAbs_FACE, before);
  TopoDS_Compound made;
  BRep_Builder    B;
  B.MakeCompound(made);
  for (TopExp_Explorer x(s, TopAbs_FACE); x.More(); x.Next())
    if (!before.Contains(x.Current()))
      B.Add(made, x.Current());
  return valid_whole(made) && shells_valid(s);
}

// Whether this thread's unify is op_unify_precise's (merge_cylinder_groups' volume check by the segmented integrals).
thread_local bool t_precise_cylinder_merge = false;
NOSHAPE_THREAD_SCOPE(t_precise_cylinder_merge);
// Whether this thread's unify is of a shape known valid (OcShape::myCheckedValid): a merge's result checked where it
// changed it.
thread_local bool t_unify_input_valid = false;
NOSHAPE_THREAD_SCOPE(t_unify_input_valid);
// op_unify's record of the faces and edges own_closed_surface_edges made (copies, the shape's own as they were) on
// this thread, which its check of the faces the unify changed passes over; none on a pool's worker (its faces checked).
thread_local ShapeIMap* t_unify_copies = nullptr;

// Faces on one cylinder whose frames differ (seams apart, either hand: a hole through a boss in a mirrored plate,
// the plate's two half walls and the boss's), or any such faces with `any_frame` (after USD: those it left apart),
// sharing edges, the group's edges used once two closed chains round it or one loop on a part of it: OCCT's unify
// merges them by the first face's frame and leaves an open wire (38b2cd00) or stops at two faces (live 1767: each
// hole's wall one face). Merged here, on a copy: one face on the first one's surface, its curves on it the
// boundary's (projected, a turn from the seam), round it one new seam where both chains have a vertex at one angle.
// The shape unchanged where there's no such group or the merge doesn't come out valid with the same volume.
// merge_cylinder_groups' merges, each checked valid as a whole part with `each_valid`.
static TopoDS_Shape merge_cylinder_groups_with(const TopoDS_Shape& s0, HHist& hist, bool any_frame, bool each_valid, TopoDS_Shape* copied = nullptr)
{
  auto cyl_of = [](const TopoDS_Face& f, gp_Cylinder& c) {
    TopLoc_Location           l;
    occ::handle<Geom_Surface> su = BRep_Tool::Surface(f, l);
    // (Or one trimmed: Extrude 2's coaxial cylinder pieces on 850efe.)
    while (const auto t = occ::down_cast<Geom_RectangularTrimmedSurface>(su))
      su = t->BasisSurface();
    occ::handle<Geom_CylindricalSurface> cs = occ::down_cast<Geom_CylindricalSurface>(su);
    if (cs.IsNull())
      return false;
    c = cs->Cylinder().Transformed(l.Transformation());
    return true;
  };
  // How far a face's cylinder's frame is from the face (its box's middle), and whether that is far past the face's size.
  auto off_frame = [&cyl_of](const TopoDS_Face& f) {
    gp_Cylinder c;
    cyl_of(f, c);
    Bnd_Box b;
    BRepBndLib::Add(f, b, false);
    double x0, y0, z0, x1, y1, z1;
    b.Get(x0, y0, z0, x1, y1, z1);
    return c.Location().Distance(gp_Pnt(0.5 * (x0 + x1), 0.5 * (y0 + y1), 0.5 * (z0 + z1)));
  };
  auto frame_far = [&off_frame](const TopoDS_Face& f) {
    Bnd_Box b;
    BRepBndLib::Add(f, b, false);
    return !b.IsVoid() && off_frame(f) > 100 * std::sqrt(b.SquareExtent());
  };
  auto same_cyl = [](const gp_Cylinder& a, const gp_Cylinder& b) {
    const double r = a.Radius();
    return a.Axis().Direction().IsParallel(b.Axis().Direction(), 1e-12) && std::abs(a.Radius() - b.Radius()) <= 1e-9 * r
           && gp_Lin(a.Axis()).Distance(b.Location()) <= 1e-9 * (1 + r);
  };
  // An edge's curve on a group's first surface `ga` (its range within a bounded curve's: a B-spline edge can reach a
  // rounding past its curve's end, and a trimmed curve there throws).
  occ::handle<Geom_Surface> ga;
  TopLoc_Location           la;
  // (In `ga`'s own frame: a placed face's surface is its untransformed one, imported parts' (c2-gamma-imported).)
  auto project = [&ga, &la](occ::handle<Geom_Curve> c3, double f, double l) -> occ::handle<Geom2d_Curve> {
    if (c3.IsNull())
      return nullptr;
    if (!la.IsIdentity())
      c3 = occ::down_cast<Geom_Curve>(c3->Transformed(la.Transformation().Inverted()));
    if (!c3->IsPeriodic())
    {
      f = std::max(f, c3->FirstParameter());
      l = std::min(l, c3->LastParameter());
    }
    if (!(l > f))
      return nullptr;
    return GeomProjLib::Curve2d(new Geom_TrimmedCurve(c3, f, l), f, l, ga);
  };
  auto same_frame = [](const gp_Cylinder& a, const gp_Cylinder& b) {
    const gp_Ax3 &x = a.Position(), &y = b.Position();
    return x.Direction().IsEqual(y.Direction(), 1e-12) && x.XDirection().IsEqual(y.XDirection(), 1e-12) && x.Direct() == y.Direct();
  };
  // The groups (in `s`), first: none whose frames differ, nothing to do (no copy).
  auto groups_of = [&](const TopoDS_Shape& s, const ShapeAncMap& ef, const ShapeIMap& fm) {
    std::vector<std::vector<int>> out;
    std::vector<char>             seen((size_t)fm.Extent() + 1, 0);
    for (int i = 1; i <= fm.Extent(); ++i)
    {
      gp_Cylinder c0;
      if (seen[(size_t)i] || !cyl_of(TopoDS::Face(fm(i)), c0))
        continue;
      std::vector<int> g{i};
      seen[(size_t)i] = 1;
      bool apart = false;
      for (size_t k = 0; k < g.size(); ++k)
        for (TopExp_Explorer x(fm(g[k]), TopAbs_EDGE); x.More(); x.Next())
          if (const ShapeList* fs = kept_edge(x.Current()) ? nullptr : ef.Seek(x.Current()))
            for (const TopoDS_Shape& f : *fs)
            {
              const int   j = fm.FindIndex(f);
              gp_Cylinder cj;
              if (j == 0 || seen[(size_t)j] || !cyl_of(TopoDS::Face(f), cj) || !same_cyl(c0, cj))
                continue;
              seen[(size_t)j] = 1;
              apart           = apart || !same_frame(c0, cj);
              g.push_back(j);
            }
      // (First the member whose frame is nearest its face: the merged face goes on its surface; a frame far along the
      // axis, 178 m on asm-pattern-std's Extrude 11, leaves the parameters too coarse.)
      if (g.size() > 1 && std::any_of(g.begin(), g.end(), [&](int j) { return frame_far(TopoDS::Face(fm(j))); }))
        std::stable_sort(g.begin(), g.end(), [&](int x, int y) { return off_frame(TopoDS::Face(fm(x))) < off_frame(TopoDS::Face(fm(y))) - 1e-6; });
      if (g.size() > 1 && (apart || any_frame))
        out.push_back(g);
    }
    (void)s;
    return out;
  };
  {
    ShapeAncMap ef;
    unique_ancestors(s0, TopAbs_EDGE, TopAbs_FACE, ef);
    ShapeIMap fm;
    TopExp::MapShapes(s0, TopAbs_FACE, fm);
    if (groups_of(s0, ef, fm).empty())
      return s0;
  }
  BRepBuilderAPI_Copy cp(s0, true, false);
  carry_kept_marks(s0, [&](const TopoDS_Shape& x) { return std::vector<TopoDS_Shape>{cp.ModifiedShape(x)}; });
  TopoDS_Shape        s     = cp.Shape();
  HHist               local = new BRepTools_History(to_list(std::vector<TopoDS_Shape>{s0}), cp);
  if (copied != nullptr)
    *copied = s;
  bool                any   = false;
  // Groups whose merge failed, by their faces (held, so their addresses stay theirs): not tried again in later rounds
  // while their faces are the same (isaac's Mirror 1: 470 retries of 43 groups), unless the whole part was what failed.
  std::set<std::vector<const void*>> failed;
  std::vector<TopoDS_Shape>          failed_faces;
  bool                               one_by_one = each_valid;
  for (int round = 0; round < 64; ++round)
  {
    ShapeAncMap ef;
    unique_ancestors(s, TopAbs_EDGE, TopAbs_FACE, ef);
    ShapeIMap fm;
    TopExp::MapShapes(s, TopAbs_FACE, fm);
    bool merged = false;
    // (The round's groups merged one after another on the maps above, not a round each (c2-wire-clip-imported's
    // Boolean 2: the maps of its 946 faces again for each of 37 groups); a group with a face a merge of this round
    // changed (merged, or rebuilt round a moved circle) waits for the next round's maps.)
    std::set<const void*> changed;
    auto                  note = [&](const std::vector<int>& g, const std::vector<std::pair<TopoDS_Edge, TopoDS_Edge>>& swaps) {
      for (int j : g)
        changed.insert(fm(j).TShape().get());
      for (const auto& [from, to] : swaps)
        if (const ShapeList* us = ef.Seek(from))
          for (const TopoDS_Shape& u : *us)
            changed.insert(u.TShape().get());
    };
    // The round's merges, applied at once at its end (where nothing needs the part after each); the part's box.
    occ::handle<BRepTools_ReShape>                                 batch;
    std::vector<std::pair<std::vector<TopoDS_Shape>, TopoDS_Face>> batched;
    std::unique_ptr<Bnd_Box>                                       part_box;
    auto flush = [&]() {
      if (batch.IsNull())
        return;
      const TopoDS_Shape out = batch->Apply(s);
      HHist              h   = batch->History();
      batch.Nullify();
      if (out.IsNull())
      {
        one_by_one = true;
        batched.clear();
        return;
      }
      if (h.IsNull())
        h = new BRepTools_History();
      for (const auto& [faces, F] : batched)
        for (size_t k = 1; k < faces.size(); ++k)
          h->AddModified(faces[k], F);
      batched.clear();
      local->Merge(h);
      s = out;
      part_box.reset();
    };
    for (const std::vector<int>& g : groups_of(s, ef, fm))
    {
      if (std::any_of(g.begin(), g.end(), [&](int j) { return changed.count(fm(j).TShape().get()) != 0; }))
        continue;
      std::vector<const void*> members;
      for (int j : g)
        members.push_back(fm(j).TShape().get());
      std::sort(members.begin(), members.end());
      if (failed.count(members))
        continue;
      bool                        whole_failed = false, done = false, later = false;
      const std::function<void()> remember = [&]() {
        if (done || whole_failed || later)
          return;
        failed.insert(members);
        for (int j : g)
          failed_faces.push_back(fm(j));
      };
      struct OnExit
      {
        const std::function<void()>& f;
        ~OnExit() { f(); }
      } on_exit{remember};
      gp_Cylinder C;
      const TopoDS_Face a = TopoDS::Face(fm(g[0]));
      cyl_of(a, C);
      // The boundary: the group's edges in one face of it only, not a seam of it.
      std::map<const void*, int> uses;
      for (int j : g)
      {
        ShapeIMap em;
        TopExp::MapShapes(fm(j), TopAbs_EDGE, em);
        for (int k = 1; k <= em.Extent(); ++k)
          uses[em(k).TShape().get()] += BRep_Tool::IsClosed(TopoDS::Edge(em(k)), TopoDS::Face(fm(j))) ? 2 : 1;
      }
      std::vector<TopoDS_Edge> bnd;
      for (int j : g)
      {
        ShapeIMap em;
        TopExp::MapShapes(fm(j), TopAbs_EDGE, em);
        for (int k = 1; k <= em.Extent(); ++k)
          if (uses[em(k).TShape().get()] == 1)
            bnd.push_back(TopoDS::Edge(em(k).Oriented(TopAbs_FORWARD)));
      }
      // Closed chains of them.
      auto ends = [](const TopoDS_Edge& e, TopoDS_Vertex& p, TopoDS_Vertex& q) { TopExp::Vertices(e, p, q); };
      std::vector<std::vector<int>> chains;
      std::vector<char>             used(bnd.size(), 0);
      bool                          closed = true;
      for (size_t k = 0; k < bnd.size(); ++k)
      {
        if (used[k])
          continue;
        std::vector<int> ch{(int)k};
        used[k] = 1;
        TopoDS_Vertex v0, end;
        ends(bnd[k], v0, end);
        while (!end.IsSame(v0))
        {
          int next = -1;
          for (size_t m = 0; m < bnd.size() && next < 0; ++m)
          {
            TopoDS_Vertex p, q;
            ends(bnd[m], p, q);
            if (used[m])
              continue;
            if (p.IsSame(end))
            {
              next = (int)m;
              end  = q;
            }
            else if (q.IsSame(end))
            {
              next = (int)m;
              end  = p;
            }
          }
          if (next < 0)
            break;
          used[(size_t)next] = 1;
          ch.push_back(next);
        }
        closed = closed && end.IsSame(v0);
        chains.push_back(ch);
      }
      // A chain's edges in its order, each with whether it runs forward.
      auto walk = [&](const std::vector<int>& ch) {
        std::vector<std::pair<TopoDS_Edge, bool>> out;
        TopoDS_Vertex                             v0, end;
        ends(bnd[(size_t)ch[0]], v0, end);
        out.emplace_back(bnd[(size_t)ch[0]], true);
        for (size_t i = 1; i < ch.size(); ++i)
        {
          TopoDS_Vertex p, q;
          ends(bnd[(size_t)ch[i]], p, q);
          const bool fwd = p.IsSame(end);
          end            = fwd ? q : p;
          out.emplace_back(bnd[(size_t)ch[i]], fwd);
        }
        return out;
      };
      // More loops than two: those that don't go round the axis are the merged face's holes, the two that do its outer
      // wire (a rod run alongside a block and through it, fused with its mirror image: its ends and where it enters the
      // block, sweep seed 345).
      std::vector<std::vector<int>> holes;
      if (closed && chains.size() > 2)
      {
        auto goes_round = [&](const std::vector<int>& ch) {
          const gp_Ax3& ax    = C.Position();
          double        total = 0, last = 0;
          bool          first = true;
          for (const auto& [e, fwd] : walk(ch))
          {
            double                        f, l;
            const occ::handle<Geom_Curve> c3 = BRep_Tool::Curve(e, f, l);
            if (c3.IsNull())
              continue;
            for (int i = 0; i <= 16; ++i)
            {
              const gp_XYZ d = c3->Value(fwd ? f + (l - f) * i / 16 : l - (l - f) * i / 16).XYZ() - ax.Location().XYZ();
              const double a = std::atan2(d.Dot(ax.YDirection().XYZ()), d.Dot(ax.XDirection().XYZ()));
              total += first ? 0 : std::remainder(a - last, 2 * M_PI);
              last  = a;
              first = false;
            }
          }
          return std::abs(total) > M_PI;
        };
        std::vector<std::vector<int>> rounds;
        for (const std::vector<int>& ch : chains)
          (goes_round(ch) ? rounds : holes).push_back(ch);
        if (rounds.size() == 2)
          chains = rounds;
      }
      if (!closed || chains.empty() || chains.size() > 2)
        continue;
      // (A copy of it: the boundary's edges are the shape's, and their curves on a's own surface would replace a's, left
      // wrong where the merge isn't kept: isaac's Mirror 1, 24 faces invalid, a third of the part lost, 14 s.)
      ga = BRep_Tool::Surface(a, la);
      while (const auto t = occ::down_cast<Geom_RectangularTrimmedSurface>(ga))
        ga = t->BasisSurface();
      ga = occ::down_cast<Geom_Surface>(ga->Copy());
      double tol = 1e-7;
      for (const TopoDS_Edge& e : bnd)
        tol = std::max(tol, BRep_Tool::Tolerance(e));
      // A boundary edge's curve on its own face of the group in `a`'s cylinder's parameters: u turned or not and
      // shifted by the frames' angle, v turned or not and shifted along the axis.
      std::map<const void*, int> owner;
      for (int j : g)
        for (TopExp_Explorer x(fm(j), TopAbs_EDGE); x.More(); x.Next())
          if (uses[x.Current().TShape().get()] == 1)
            owner[x.Current().TShape().get()] = j;
      auto mapped = [&](const TopoDS_Edge& e) -> occ::handle<Geom2d_Curve> {
        const auto o = owner.find(e.TShape().get());
        gp_Cylinder Cj;
        if (o == owner.end() || !cyl_of(TopoDS::Face(fm(o->second)), Cj))
          return nullptr;
        double                          f, l;
        const occ::handle<Geom2d_Curve> on = BRep_Tool::CurveOnSurface(e, TopoDS::Face(fm(o->second)), f, l);
        if (on.IsNull())
          return nullptr;
        const gp_XYZ xa = C.Position().XDirection().XYZ(), ya = C.Position().YDirection().XYZ(), za = C.Position().Direction().XYZ();
        const gp_XYZ xj = Cj.Position().XDirection().XYZ(), yj = Cj.Position().YDirection().XYZ(), zj = Cj.Position().Direction().XYZ();
        // (u turned where yj is xj a quarter turn the other way round in a's (x, y): either frame may be left-handed.)
        const double du = std::atan2(xj.Dot(ya), xj.Dot(xa)), dv = (Cj.Location().XYZ() - C.Location().XYZ()).Dot(za);
        const double su = yj.Dot(xa * -std::sin(du) + ya * std::cos(du)) >= 0 ? 1 : -1, sv = zj.Dot(za) >= 0 ? 1 : -1;
        occ::handle<Geom2d_Curve> c2 = occ::down_cast<Geom2d_Curve>(on->Copy());
        if (su < 0)
          c2->Mirror(gp_Ax2d(gp::Origin2d(), gp_Dir2d(0, 1)));
        if (sv < 0)
          c2->Mirror(gp_Ax2d(gp::Origin2d(), gp_Dir2d(1, 0)));
        c2->Translate(gp_Vec2d(du, dv));
        return c2;
      };
      // Boundary circles made again with their vertices elsewhere (below), and the ones they replace, everywhere at once.
      std::vector<std::pair<TopoDS_Edge, TopoDS_Edge>> swaps;
      // The merged face in place of the group's, kept where valid with the same volume.
      auto replace_by = [&](const TopoDS_Face& F) {
        if (!BRepCheck_Analyzer(F).IsValid())
          return false;
        // (Not round more than once: c2-fan-blade-sweep's thread land, 9 strips one face of 7.7 turns, valid alone but
        // its next cut OCCT's and invalid.)
        double u0f, u1f, v0f, v1f;
        BRepTools::UVBounds(F, u0f, u1f, v0f, v1f);
        if (u1f - u0f > 2 * M_PI + 1e-6)
          return false;
        const bool                     batched_here = !one_by_one;
        occ::handle<BRepTools_ReShape> rs;
        TopoDS_Shape                   out;
        if (!batched_here)
        {
          flush();
          rs = new BRepTools_ReShape;
          for (const auto& [from, to] : swaps)
            rs->Replace(from, to);
          rs->Replace(a.Oriented(TopAbs_FORWARD), F);
          for (size_t k = 1; k < g.size(); ++k)
            rs->Remove(fm(g[k]));
          out = rs->Apply(s);
          if (out.IsNull())
            return false;
          if (each_valid && !valid_whole(out))
          {
            whole_failed = true;
            return false;
          }
        }
        // The volume kept: the new face's share of it against the group's faces' (one integral of each side; the
        // whole solid's integral is noisier than the change: 2.9e-7 of it on a part fused with its mirror, 11ed9bd7,
        // where the faces' shares agree to 1e-11 mm³), within 1e-9 of the box's volume.
        std::vector<TopoDS_Shape> before;
        for (int j : g)
          before.push_back(fm(j));
        if (!part_box)
        {
          part_box = std::make_unique<Bnd_Box>();
          BRepBndLib::Add(s, *part_box, false);
        }
        const Bnd_Box& box = *part_box;
        const double bv = box.IsVoid() ? 0 : std::pow(std::sqrt(box.SquareExtent()), 3);
        // (OCCT's integrals; in op_unify_precise's unify, where they disagree, the segmented ones about the box's
        // middle: GProp is loose on faces a Boolean's B-spline intersection curves bound, c2-impeller-loft's chamfer 26,
        // 2.9 mm³ off. Elsewhere its verdict, as OCCT's unify: knurl grooves' cylinder pieces merged by the segmented
        // check changed the Booleans' results.)
        // (Where a member's frame is far from its face, in one call, the new face reversed with the group's: OCCT
        // integrates about the shapes' rough centre, which that frame moves between calls, and a cylinder sector's share
        // with it (asm-pattern-std's Extrude 11); then adaptively, the default being loose on B-spline bounded faces.)
        std::vector<TopoDS_Shape> both = before;
        both.push_back(F.Oriented(TopAbs::Reverse(a.Orientation())));
        auto adaptive_volume = [&]() {
          TopoDS_Compound c;
          BRep_Builder    cb;
          cb.MakeCompound(c);
          for (const TopoDS_Shape& f : both)
            cb.Add(c, f);
          GProp_GProps g;
          BRepGProp::VolumeProperties(c, g, 1e-9);
          return g.Mass();
        };
        // (Give or take what the faces' edges' curves on them stray from the edges, times their lengths and the
        // part's size: the pieces' own are approximate, 0.25 um on 850efe's ellipses, and the new face's are theirs.)
        auto slack = [&]() {
          double sl = 0;
          for (const TopoDS_Shape& f : both)
            for (TopExp_Explorer x(f, TopAbs_EDGE); x.More(); x.Next())
            {
              const TopoDS_Edge&              e = TopoDS::Edge(x.Current());
              double                          f0, l0, f1, l1;
              const occ::handle<Geom_Curve>   c3 = BRep_Tool::Curve(e, f0, l0);
              const occ::handle<Geom2d_Curve> c2 = BRep_Tool::CurveOnSurface(e, TopoDS::Face(f), f1, l1);
              TopLoc_Location                 ls;
              const occ::handle<Geom_Surface> su = BRep_Tool::Surface(TopoDS::Face(f), ls);
              if (c3.IsNull() || c2.IsNull() || su.IsNull())
                continue;
              double dev = 0, len = 0;
              gp_Pnt prev;
              for (int i = 0; i <= 16; ++i)
              {
                const double   t = f0 + (l0 - f0) * i / 16;
                const gp_Pnt2d q = c2->Value(t);
                const gp_Pnt   p = c3->Value(t);
                dev              = std::max(dev, su->Value(q.X(), q.Y()).Transformed(ls.Transformation()).Distance(p));
                if (i > 0)
                  len += p.Distance(prev);
                prev = p;
              }
              sl += dev * len;
            }
          return sl * std::sqrt(box.SquareExtent()) / 3;
        };
        // (The group's and the new face's shares together, about one point: each alone moves with its own.)
        if (std::abs(faces_volume(both)) > 1e-9 * bv && std::abs(adaptive_volume()) > 1e-9 * bv + slack())
        {
          double x0, y0, z0, x1, y1, z1;
          box.Get(x0, y0, z0, x1, y1, z1);
          const gp_XYZ o(0.5 * (x0 + x1), 0.5 * (y0 + y1), 0.5 * (z0 + z1));
          if (!t_precise_cylinder_merge || std::abs(faces_volume_precise({F.Oriented(a.Orientation())}, o) - faces_volume_precise(before, o)) > 1e-9 * bv)
            return false;
        }
        if (batched_here)
        {
          if (batch.IsNull())
            batch = new BRepTools_ReShape;
          for (const auto& [from, to] : swaps)
            batch->Replace(from, to);
          batch->Replace(a.Oriented(TopAbs_FORWARD), F);
          for (size_t k = 1; k < g.size(); ++k)
            batch->Remove(fm(g[k]));
          batched.emplace_back(std::vector<TopoDS_Shape>(before.begin(), before.end()), F);
          return true;
        }
        HHist h = rs->History();
        if (h.IsNull())
          h = new BRepTools_History();
        for (size_t k = 1; k < g.size(); ++k)
          h->AddModified(fm(g[k]), F);
        local->Merge(h);
        s = out;
        part_box.reset();
        return true;
      };
      if (chains.size() == 1)
      {
        // One loop: a part of the cylinder (a half hole's wall in two inputs' faces). Its curves with u continuous
        // round it, counter-clockwise; none where it goes round the cylinder.
        std::vector<TopoDS_Edge> loop;
        {
          const std::vector<int>& ch = chains[0];
          std::vector<char>       done(ch.size(), 0);
          TopoDS_Vertex           v0, at;
          ends(bnd[(size_t)ch[0]], v0, at);
          loop.push_back(bnd[(size_t)ch[0]]);
          done[0] = 1;
          for (size_t n = 1; n < ch.size(); ++n)
            for (size_t k = 0; k < ch.size(); ++k)
            {
              if (done[k])
                continue;
              TopoDS_Vertex p, q;
              ends(bnd[(size_t)ch[k]], p, q);
              if (p.IsSame(at) || q.IsSame(at))
              {
                loop.push_back(TopoDS::Edge(bnd[(size_t)ch[k]].Oriented(p.IsSame(at) ? TopAbs_FORWARD : TopAbs_REVERSED)));
                at      = p.IsSame(at) ? q : p;
                done[k] = 1;
                break;
              }
            }
          if (loop.size() != ch.size())
            continue;
        }
        // The merged face from its edges' curves on the first face's surface: projected, else (`by_map`) their own
        // curves moved into its parameters, exact where a projected B-spline edge misses by more than its tolerance.
        auto build = [&](bool by_map) {
          std::map<const void*, occ::handle<Geom2d_Curve>> pc;
          gp_Pnt2d                                         prev, first;
          double                                           prev_tol = 0, first_tol = 0;
          bool                                             ok = true;
          // Two curves' ends meeting: in the surface's parameters, or on it within the two edges' tolerances (a Boolean's
          // intersection curve ends at its vertex within its own: c2-impeller-loft's chamfer 26, 6 µm).
          auto meet = [&](const gp_Pnt2d& p, const gp_Pnt2d& q, double t) {
            return p.Distance(q) <= 1e-6 || ga->Value(p.X(), p.Y()).Distance(ga->Value(q.X(), q.Y())) <= t;
          };
          for (size_t n = 0; n < loop.size() && ok; ++n)
          {
            const TopoDS_Edge             e = TopoDS::Edge(loop[n].Oriented(TopAbs_FORWARD));
            double                        f, l;
            const occ::handle<Geom_Curve> c3 = BRep_Tool::Curve(e, f, l);
            occ::handle<Geom2d_Curve>     c2 = by_map ? mapped(e) : project(c3, f, l);
            if (c2.IsNull())
            {
              ok = false;
              break;
            }
            const bool fwd = loop[n].Orientation() != TopAbs_REVERSED;
            if (n > 0)
            {
              const double k = std::round((prev.X() - c2->Value(fwd ? f : l).X()) / (2 * M_PI));
              if (k != 0)
                c2->Translate(gp_Vec2d(k * 2 * M_PI, 0));
              ok = meet(c2->Value(fwd ? f : l), prev, BRep_Tool::Tolerance(e) + prev_tol);
            }
            else
            {
              first     = c2->Value(fwd ? f : l);
              first_tol = BRep_Tool::Tolerance(e);
            }
            prev                 = c2->Value(fwd ? l : f);
            prev_tol             = BRep_Tool::Tolerance(e);
            pc[e.TShape().get()] = c2;
          }
          if (!ok || !meet(first, prev, first_tol + prev_tol))
            return false;
          // Its area's sign in (u, v): counter-clockwise for a face on the surface's side.
          double area = 0;
          for (const TopoDS_Edge& e : loop)
          {
            double f, l;
            BRep_Tool::Range(e, f, l);
            const occ::handle<Geom2d_Curve>& c2 = pc[e.TShape().get()];
            for (int k = 0; k < 32; ++k)
            {
              const bool     fwd = e.Orientation() != TopAbs_REVERSED;
              const double   t0 = fwd ? f + (l - f) * k / 32 : l - (l - f) * k / 32, t1 = fwd ? f + (l - f) * (k + 1) / 32 : l - (l - f) * (k + 1) / 32;
              const gp_Pnt2d p = c2->Value(t0), q = c2->Value(t1);
              area += p.X() * q.Y() - q.X() * p.Y();
            }
          }
          BRep_Builder B;
          TopoDS_Face  F;
          B.MakeFace(F, ga, la, BRep_Tool::Tolerance(a));
          for (const TopoDS_Edge& e : loop)
            B.UpdateEdge(TopoDS::Edge(e.Oriented(TopAbs_FORWARD)), pc[e.TShape().get()], F, tol);
          TopoDS_Wire W;
          B.MakeWire(W);
          if (area > 0)
            for (const TopoDS_Edge& e : loop)
              B.Add(W, e);
          else
            for (auto it = loop.rbegin(); it != loop.rend(); ++it)
              B.Add(W, it->Reversed());
          B.Add(F, W);
          return replace_by(F);
        };
        if (!build(false) && !build(true))
          continue;
        merged = any = done = true;
        note(g, swaps);
        if (one_by_one)
          break;
        continue;
      }
      auto uv = [&](const gp_Pnt& p) {
        double u, v;
        ElSLib::Parameters(C, p, u, v);
        return gp_Pnt2d(u, v);
      };
      // A vertex of each chain at one angle: the seam's ends (of several such pairs, the one whose lower vertex comes
      // first by its point: the same seam whichever face's frame is the reference, OCCT's result's or ours).
      TopoDS_Vertex                               vb, vt;
      std::tuple<long long, long long, long long> best;
      std::vector<std::tuple<std::tuple<long long, long long, long long>, TopoDS_Vertex, TopoDS_Vertex>> pairs;
      auto key = [](const gp_Pnt& r) { return std::make_tuple(std::llround(r.X() * 1e9), std::llround(r.Y() * 1e9), std::llround(r.Z() * 1e9)); };
      for (int k : chains[0])
        for (TopExp_Explorer x(bnd[(size_t)k], TopAbs_VERTEX); x.More(); x.Next())
          for (int m : chains[1])
            for (TopExp_Explorer y(bnd[(size_t)m], TopAbs_VERTEX); y.More(); y.Next())
            {
              const gp_Pnt p = BRep_Tool::Pnt(TopoDS::Vertex(x.Current())), q = BRep_Tool::Pnt(TopoDS::Vertex(y.Current()));
              if (std::abs(std::remainder(uv(p).X() - uv(q).X(), 2 * M_PI)) >= 1e-9)
                continue;
              const auto kk = key(uv(p).Y() < uv(q).Y() ? p : q);
              pairs.emplace_back(kk, TopoDS::Vertex(x.Current()), TopoDS::Vertex(y.Current()));
              if (vb.IsNull() || kk < best)
              {
                best = kk;
                vb   = TopoDS::Vertex(x.Current());
                vt   = TopoDS::Vertex(y.Current());
              }
            }
      // (A whole circle against the other chain with its vertices at other angles: stacked bands of one cylinder from
      // two inputs, their frames a quarter turn apart (c2-gamma-imported's bolt holes, live one face each): the circle made
      // again from the other chain's first vertex (by its point), its curves on its other faces projected, used in its
      // place.)
      const auto whole = [&](int c) {
        if (chains[(size_t)c].size() != 1)
          return false;
        const TopoDS_Edge&            e = bnd[(size_t)chains[(size_t)c][0]];
        double                        f = 0, l = 0;
        const occ::handle<Geom_Curve> cv = BRep_Tool::Curve(e, f, l);
        return BRep_Tool::IsClosed(e) && !occ::down_cast<Geom_Circle>(cv).IsNull() && std::abs(l - f - 2 * M_PI) < 1e-9;
      };
      // A whole circle of the boundary made again from its point at `at`'s angle, its curves on its other faces projected;
      // null where that fails, or where one of those faces was merged or rebuilt earlier this round (`later`: next round).
      const auto remake = [&](int c, const gp_Pnt& at) -> TopoDS_Edge {
        const TopoDS_Edge              e1 = bnd[(size_t)chains[(size_t)c][0]];
        double                         f1 = 0, l1 = 0;
        const occ::handle<Geom_Circle> circ  = occ::down_cast<Geom_Circle>(BRep_Tool::Curve(e1, f1, l1));
        const double                   t0    = f1 + std::remainder(ElCLib::Parameter(circ->Circ(), at) - f1, 2 * M_PI);
        const ShapeList*               users = ef.Seek(e1);
        BRepBuilderAPI_MakeEdge        mk(circ, t0, t0 + 2 * M_PI);
        if (!mk.IsDone() || users == nullptr)
          return TopoDS_Edge();
        for (const TopoDS_Shape& u : *users)
          later = later || changed.count(u.TShape().get()) != 0;
        if (later)
          return TopoDS_Edge();
        TopoDS_Edge  moved = mk.Edge();
        BRep_Builder bb;
        bb.UpdateEdge(moved, BRep_Tool::Tolerance(e1));
        for (const TopoDS_Shape& u : *users)
        {
          if (std::find_if(g.begin(), g.end(), [&](int j) { return fm(j).IsSame(u); }) != g.end())
            continue;
          const TopoDS_Face               uf = TopoDS::Face(u);
          TopLoc_Location                 lu;
          const occ::handle<Geom_Surface> su  = BRep_Tool::Surface(uf, lu);
          const occ::handle<Geom_Curve>   c3  = occ::down_cast<Geom_Curve>(circ->Transformed(lu.Transformation().Inverted()));
          const occ::handle<Geom2d_Curve> pc2 = c3.IsNull() ? nullptr : GeomProjLib::Curve2d(c3, t0, t0 + 2 * M_PI, su);
          if (pc2.IsNull())
            return TopoDS_Edge();
          bb.UpdateEdge(moved, pc2, uf, BRep_Tool::Tolerance(e1));
        }
        BRepLib::SameParameter(moved, BRep_Tool::Tolerance(e1));
        swaps.emplace_back(e1, moved);
        bnd[(size_t)chains[(size_t)c][0]] = moved;
        return moved;
      };
      const int moving = vb.IsNull() ? (whole(1) ? 1 : whole(0) ? 0 : -1) : -1;
      if (moving >= 0)
      {
        const int                                   fixed = 1 - moving;
        TopoDS_Vertex                               p0;
        std::tuple<long long, long long, long long> first;
        for (int k : chains[(size_t)fixed])
          for (TopExp_Explorer x(bnd[(size_t)k], TopAbs_VERTEX); x.More(); x.Next())
          {
            const auto kk = key(BRep_Tool::Pnt(TopoDS::Vertex(x.Current())));
            if (p0.IsNull() || kk < first)
            {
              first = kk;
              p0    = TopoDS::Vertex(x.Current());
            }
          }
        const TopoDS_Edge moved = p0.IsNull() ? TopoDS_Edge() : remake(moving, BRep_Tool::Pnt(p0));
        if (later)
          continue;
        if (!moved.IsNull())
        {
          TopoDS_Vertex p1, q1;
          TopExp::Vertices(moved, p1, q1);
          vb = fixed == 0 ? p0 : p1;
          vt = fixed == 0 ? p1 : p0;
        }
      }
      if (vb.IsNull())
        continue;
      gp_Pnt2d         qb, qt;
      std::vector<int> lowc, upc;
      double           u0 = 0;
      const auto       place = [&](const TopoDS_Vertex& x, const TopoDS_Vertex& y) {
        vb   = x;
        vt   = y;
        qb   = uv(BRep_Tool::Pnt(vb));
        qt   = uv(BRep_Tool::Pnt(vt));
        lowc = chains[0];
        upc  = chains[1];
        if (qb.Y() > qt.Y())
        {
          std::swap(lowc, upc);
          std::swap(vb, vt);
          std::swap(qb, qt);
        }
        u0 = qb.X();
      };
      place(vb, vt);
      // Whether the boundary meets the seam between its ends: a vertex on it, or an edge passing its angle (sampled on
      // its 3D curve). No face has its seam there (c2-helical-sweep's thread land, 17 ms of projection for nothing).
      auto crosses_seam = [&]() {
        for (const TopoDS_Edge& e : bnd)
        {
          double                        f, l;
          const occ::handle<Geom_Curve> c3 = BRep_Tool::Curve(e, f, l);
          if (c3.IsNull())
            return false;
          for (TopExp_Explorer x(e, TopAbs_VERTEX); x.More(); x.Next())
          {
            const TopoDS_Vertex& w = TopoDS::Vertex(x.Current());
            if (w.IsSame(vb) || w.IsSame(vt))
              continue;
            const gp_Pnt2d q = uv(BRep_Tool::Pnt(w));
            const double   t = BRep_Tool::Tolerance(w);
            if (std::abs(std::remainder(q.X() - u0, 2 * M_PI)) * C.Radius() <= t && q.Y() > qb.Y() + t && q.Y() < qt.Y() - t)
              return true;
          }
          double pd = 0, pv = 0;
          for (int i = 0; i <= 64; ++i)
          {
            double u = 0, v = 0;
            ElSLib::Parameters(C, c3->Value(f + (l - f) * i / 64), u, v);
            const double d = std::remainder(u - u0, 2 * M_PI);
            if (i > 0 && std::abs(d - pd) < 1 && std::min(std::abs(d), std::abs(pd)) > 1e-7 && (d > 0) != (pd > 0))
            {
              const double vc = pv + (v - pv) * pd / (pd - d);
              if (vc > qb.Y() + 1e-7 && vc < qt.Y() - 1e-7)
                return true;
            }
            pd = d;
            pv = v;
          }
        }
        return false;
      };
      // (Else another pair at one angle whose seam passes no vertex nor edge: 850efe's r4 band, slots cut at both ends
      // on two of its rulings' angles, its lowest pair joining the slots' far ends along their sides.)
      if (crosses_seam())
      {
        std::stable_sort(pairs.begin(), pairs.end(), [](const auto& x, const auto& y) { return std::get<0>(x) < std::get<0>(y); });
        bool clear = false;
        for (size_t n = 0; n < pairs.size() && moving < 0 && !clear; ++n)
        {
          place(std::get<1>(pairs[n]), std::get<2>(pairs[n]));
          clear = !crosses_seam();
        }
        // (Else, both ends whole circles: both made again from the middle of the widest angle no hole reaches, the seam
        // there (a rod alongside a block and through it fused with its mirror, its hole on the circles' angle, seed 345).)
        if (!clear && !holes.empty() && whole(0) && whole(1))
        {
          std::vector<double> at;
          for (const std::vector<int>& h : holes)
            for (int k : h)
            {
              double                        f, l;
              const occ::handle<Geom_Curve> c3 = BRep_Tool::Curve(bnd[(size_t)k], f, l);
              for (int i = 0; !c3.IsNull() && i <= 32; ++i)
                at.push_back(std::fmod(uv(c3->Value(f + (l - f) * i / 32)).X() + 4 * M_PI, 2 * M_PI));
            }
          std::sort(at.begin(), at.end());
          double us = 0, gap = 0;
          for (size_t i = 0; i < at.size(); ++i)
          {
            const double next = i + 1 < at.size() ? at[i + 1] : at[0] + 2 * M_PI;
            if (next - at[i] > gap)
            {
              gap = next - at[i];
              us  = at[i] + gap / 2;
            }
          }
          const gp_Pnt      p  = ElSLib::Value(us, 0, C);
          const TopoDS_Edge m0 = gap > 1e-3 ? remake(0, p) : TopoDS_Edge();
          const TopoDS_Edge m1 = m0.IsNull() ? TopoDS_Edge() : remake(1, p);
          if (later)
            continue;
          if (!m1.IsNull())
          {
            place(TopExp::FirstVertex(m0), TopExp::FirstVertex(m1));
            clear = !crosses_seam();
          }
        }
        if (!clear)
          continue;
      }
      // Each boundary edge's curve on the new face, its u within a turn from the seam by its middle, its ends checked.
      std::map<const void*, occ::handle<Geom2d_Curve>> pc;
      bool                                             projected = true;
      for (const TopoDS_Edge& e : bnd)
      {
        double                        f, l;
        const occ::handle<Geom_Curve> c3 = BRep_Tool::Curve(e, f, l);
        // (Its own face's curve moved onto `a`'s parameters first: a projection approximates, 11 um off on 850efe's
        // ellipses, the merged face's volume then 1e-10 m³ off its pieces'.)
        occ::handle<Geom2d_Curve> c2;
        for (int pass = 0; pass < 2 && c2.IsNull(); ++pass)
        {
          c2 = pass == 0 ? mapped(e) : project(c3, f, l);
          if (c2.IsNull())
            continue;
          const double k = std::floor((c2->Value(0.5 * (f + l)).X() - u0) / (2 * M_PI));
          if (k != 0)
            c2->Translate(gp_Vec2d(-k * 2 * M_PI, 0));
          for (const double t : {f, l})
          {
            const gp_Pnt2d q = c2->Value(t);
            if (ga->Value(q.X(), q.Y()).Transformed(la.Transformation()).Distance(c3->Value(t)) > tol)
              c2.Nullify();
            if (c2.IsNull())
              break;
          }
        }
        if (c2.IsNull())
        {
          projected = false;
          break;
        }
        pc[e.TShape().get()] = c2;
      }
      if (!projected)
        continue;
      // A chain from its seam vertex, the way u goes (up: growing).
      auto chain_from = [&](const std::vector<int>& ch, const TopoDS_Vertex& v, bool up, std::vector<TopoDS_Edge>& out) {
        std::vector<std::pair<int, bool>> starts;
        for (size_t m = 0; m < ch.size(); ++m)
        {
          TopoDS_Vertex p, q;
          ends(bnd[(size_t)ch[m]], p, q);
          if (p.IsSame(v))
            starts.push_back({(int)m, true});
          if (q.IsSame(v))
            starts.push_back({(int)m, false});
        }
        for (const auto& [m0, f0] : starts)
        {
          out.clear();
          std::vector<char> done(ch.size(), 0);
          int               m   = m0;
          bool              fwd = f0, ok = true;
          TopoDS_Vertex     at  = v;
          for (size_t n = 0; n < ch.size(); ++n)
          {
            done[(size_t)m]     = 1;
            const TopoDS_Edge e = bnd[(size_t)ch[(size_t)m]];
            TopoDS_Vertex     p, q;
            ends(e, p, q);
            out.push_back(TopoDS::Edge(e.Oriented(fwd ? TopAbs_FORWARD : TopAbs_REVERSED)));
            at = fwd ? q : p;
            if (n + 1 == ch.size())
              break;
            int next = -1;
            for (size_t k = 0; k < ch.size() && next < 0; ++k)
            {
              if (done[k])
                continue;
              TopoDS_Vertex a2, b2;
              ends(bnd[(size_t)ch[k]], a2, b2);
              if (a2.IsSame(at))
              {
                next = (int)k;
                fwd  = true;
              }
              else if (b2.IsSame(at))
              {
                next = (int)k;
                fwd  = false;
              }
            }
            if (next < 0)
            {
              ok = false;
              break;
            }
            m = next;
          }
          if (!ok || !at.IsSame(v))
            continue;
          // (Its way by its first edge across rulings: one along a ruling, a slot's side, goes neither way; 850efe.)
          double d = 0;
          for (size_t n = 0; n < out.size() && std::abs(d) <= 1e-9; ++n)
          {
            double f, l;
            BRep_Tool::Range(out[n], f, l);
            const occ::handle<Geom2d_Curve>& c2 = pc[out[n].TShape().get()];
            d = c2->Value(0.75 * l + 0.25 * f).X() - c2->Value(0.25 * l + 0.75 * f).X();
            if (out[n].Orientation() == TopAbs_REVERSED)
              d = -d;
          }
          if (std::abs(d) > 1e-9 && (d > 0) == up)
            return true;
        }
        return false;
      };
      std::vector<TopoDS_Edge> low, upper;
      if (!chain_from(lowc, vb, true, low) || !chain_from(upc, vt, false, upper))
        continue;
      // The lower chain from u0 to u0 + 2 pi, the upper back: each curve moved by turns to go on from the one before
      // (by its middle alone, one along the seam's ruling, a slot's side at a chain's end, would be a turn off).
      bool turned = true;
      for (const auto& [es, start] : {std::make_pair(&low, u0), std::make_pair(&upper, u0 + 2 * M_PI)})
      {
        double at = start;
        for (size_t n = 0; n < es->size(); ++n)
        {
          const TopoDS_Edge& e = (*es)[n];
          double             f, l;
          BRep_Tool::Range(e, f, l);
          occ::handle<Geom2d_Curve>& c2  = pc[e.TShape().get()];
          const bool                 fwd = e.Orientation() != TopAbs_REVERSED;
          const double               u   = c2->Value(fwd ? f : l).X();
          const double               du  = n == 0 ? at - u : 2 * M_PI * std::round((at - u) / (2 * M_PI));
          if (std::abs(du) > 1e-9)
            c2->Translate(gp_Vec2d(du, 0));
          at = c2->Value(fwd ? l : f).X();
        }
        turned = turned && std::abs(at - (start == u0 ? u0 + 2 * M_PI : u0)) <= 1e-6;
      }
      if (!turned)
        continue;
      BRep_Builder B;
      TopoDS_Face  F;
      B.MakeFace(F, ga, la, BRep_Tool::Tolerance(a));
      for (const TopoDS_Edge& e : bnd)
        B.UpdateEdge(e, pc[e.TShape().get()], F, tol);
      // The seam: up the axis (a's v) from the lower vertex.
      const double len = qt.Y() - qb.Y();
      TopoDS_Edge  seam;
      B.MakeEdge(seam, new Geom_Line(BRep_Tool::Pnt(vb), C.Axis().Direction()), tol);
      B.Add(seam, vb.Oriented(TopAbs_FORWARD));
      B.Add(seam, vt.Oriented(TopAbs_REVERSED));
      B.Range(seam, 0, len);
      B.UpdateEdge(seam, new Geom2d_Line(gp_Pnt2d(u0 + 2 * M_PI, qb.Y()), gp_Dir2d(0, 1)), new Geom2d_Line(gp_Pnt2d(u0, qb.Y()), gp_Dir2d(0, 1)), F, tol);
      B.Range(seam, F, 0, len);
      TopoDS_Wire W;
      B.MakeWire(W);
      for (const TopoDS_Edge& e : low)
        B.Add(W, e);
      B.Add(W, seam.Oriented(TopAbs_FORWARD));
      for (const TopoDS_Edge& e : upper)
        B.Add(W, e);
      B.Add(W, seam.Oriented(TopAbs_REVERSED));
      B.Add(F, W);
      // The holes, clockwise in (u, v) inside the outer wire's counter-clockwise.
      for (const std::vector<int>& h : holes)
      {
        const auto            es = walk(h);
        std::vector<gp_Pnt2d> at;
        for (const auto& [e, fwd] : es)
        {
          double f, l;
          BRep_Tool::Range(e, f, l);
          for (int i = 0; i < 8; ++i)
            at.push_back(pc[e.TShape().get()]->Value(fwd ? f + (l - f) * i / 8 : l - (l - f) * i / 8));
        }
        double area = 0;
        for (size_t i = 0; i < at.size(); ++i)
          area += at[i].X() * at[(i + 1) % at.size()].Y() - at[(i + 1) % at.size()].X() * at[i].Y();
        TopoDS_Wire H;
        B.MakeWire(H);
        if (area < 0)
          for (const auto& [e, fwd] : es)
            B.Add(H, e.Oriented(fwd ? TopAbs_FORWARD : TopAbs_REVERSED));
        else
          for (auto it = es.rbegin(); it != es.rend(); ++it)
            B.Add(H, it->first.Oriented(it->second ? TopAbs_REVERSED : TopAbs_FORWARD));
        B.Add(F, H);
      }
      if (!replace_by(F))
        continue;
      merged = any = done = true;
      note(g, swaps);
      if (one_by_one)
        break;
    }
    flush();
    if (!merged)
      break;
  }
  if (!any)
    return s0;
  if (hist.IsNull())
    hist = new BRepTools_History();
  hist->Merge(local);
  return s;
}

// `base`, when given: the shape the result's unchanged faces are faces of (the copy the merges were made on, or `s0`).
TopoDS_Shape merge_cylinder_groups(const TopoDS_Shape& s0, HHist& hist, bool any_frame, TopoDS_Shape* base = nullptr)
{
  // (The part checked once, at the end, not after each group's merge: c2-hunting-knife's Mirror 1, its 15 hole and wall
  // halves, 15 checks of the whole knife. Where the end isn't valid, again with each merge checked.)
  HHist              h;
  TopoDS_Shape       copied;
  const TopoDS_Shape fast = merge_cylinder_groups_with(s0, h, any_frame, false, &copied);
  if (base != nullptr)
    *base = s0;
  if (fast.IsSame(s0))
    return s0;
  if (changed_faces_valid(copied, fast))
  {
    if (hist.IsNull())
      hist = h;
    else
      hist->Merge(h);
    if (base != nullptr)
      *base = copied;
    return fast;
  }
  const TopoDS_Shape one_by_one = merge_cylinder_groups_with(s0, hist, any_frame, true, &copied);
  if (base != nullptr && !one_by_one.IsSame(s0))
    *base = copied;
  return one_by_one;
}

// Adjacent faces on two surfaces of linear extrusion that are one surface: one's (u, v) the other's (u, k v + c), k
// = ±1 (a mirrored half's: the curve in the mirror plane extruded the other way, c2-hunting-knife's edge strip, live one
// face). The second rebuilt on the first's surface (its curves mapped; for k = -1 its wire and side turned over, the
// material where it was), so OCCT's unify merges them. The shape unchanged when there's no such pair or the result
// isn't valid.
TopoDS_Shape share_mirrored_extrusions(const TopoDS_Shape& s, HHist& hist)
{
  t_joined_pieces.clear();
  ShapeAncMap ef;
  unique_ancestors(s, TopAbs_EDGE, TopAbs_FACE, ef);
  occ::handle<BRepTools_ReShape>                         rs = new BRepTools_ReShape;
  NCollection_Map<TopoDS_Shape, TopTools_ShapeMapHasher> moved, bases;
  // (A face put on another's surface, and that other.)
  NCollection_DataMap<TopoDS_Shape, TopoDS_Shape, TopTools_ShapeMapHasher> onto;
  BRep_Builder                                           B;
  // (Its curve's length in its parameter; 0: no surface of linear extrusion.)
  const auto span = [](const TopoDS_Face& f) {
    TopLoc_Location l;
    const auto      e = occ::down_cast<Geom_SurfaceOfLinearExtrusion>(BRep_Tool::Surface(f, l));
    return e.IsNull() ? 0.0 : e->BasisCurve()->LastParameter() - e->BasisCurve()->FirstParameter();
  };
  // The pairs, those on a longer curve first: onto its surface, which can take several (a flange's wall drawn as a piece
  // of a spline, a strip on the whole spline at each side of it under a boss's round).
  std::vector<std::pair<double, int>> pairs;
  for (int i = 1; i <= ef.Extent(); ++i)
  {
    const ShapeList& fs = ef(i);
    if (fs.Extent() != 2 || fs.First().IsSame(fs.Last()) || kept_edge(ef.FindKey(i)))
      continue;
    const double sa = span(TopoDS::Face(fs.First())), sb = span(TopoDS::Face(fs.Last()));
    if (sa > 0 && sb > 0)
      pairs.emplace_back(std::max(sa, sb), i);
  }
  std::stable_sort(pairs.begin(), pairs.end(), [](const auto& x, const auto& y) { return x.first > y.first; });
  // (Again while a face goes onto another: its neighbours can follow it, a wall in pieces on copies of one surface.)
  for (int onto_before = -1; onto_before != onto.Extent();)
  {
    onto_before = onto.Extent();
    for (const auto& [longer, i] : pairs)
    {
      TopoDS_Face a = TopoDS::Face(ef(i).First()), b = TopoDS::Face(ef(i).Last());
      if (moved.Contains(a) || moved.Contains(b))
        continue;
      if (onto.IsBound(b) || (!onto.IsBound(a) && !bases.Contains(a) && (bases.Contains(b) || span(a) < longer * (1 - 1e-9))))
        std::swap(a, b);
      if (onto.IsBound(b) || bases.Contains(b))
        continue;
      if (onto.IsBound(a))
        a = TopoDS::Face(onto.Find(a));
      // (Compared where they are: a mirror's image placed by a location, c2-hunting-knife's Mirror 1; the face is made
      // again on the first one's surface and location.)
      TopLoc_Location                 la, lb;
      const occ::handle<Geom_Surface> raw_a = BRep_Tool::Surface(a, la), raw_b = BRep_Tool::Surface(b, lb);
      if (raw_a.IsNull() || raw_b.IsNull() || (raw_a == raw_b && la.IsEqual(lb)))
        continue;
      const auto ea = occ::down_cast<Geom_SurfaceOfLinearExtrusion>(BRep_Tool::Surface(a));
      const auto eb = occ::down_cast<Geom_SurfaceOfLinearExtrusion>(BRep_Tool::Surface(b));
      if (ea.IsNull() || eb.IsNull() || !ea->Direction().IsParallel(eb->Direction(), 1e-12))
        continue;
      const double k = ea->Direction().Dot(eb->Direction()) > 0 ? 1.0 : -1.0;
      double       u0, u1, v0, v1;
      BRepTools::UVBounds(b, u0, u1, v0, v1);
      Bnd_Box box;
      BRepBndLib::Add(b, box);
      const double tol = 1e-9 * std::max(1.0, std::sqrt(box.SquareExtent()));
      // b's u on a's curve, u_a = sigma u_b + tau: the same (sigma 1, tau 0), or pieces of one curve meeting at an end
      // of each, run the same way or the other (c2-impeller-loft's spline split between two extrudes, its mirror's
      // piece reversed; live one face).
      const occ::handle<Geom_Curve>& ca = ea->BasisCurve();
      const double                   fa_ = ca->FirstParameter(), la_ = ca->LastParameter();
      double                         sigma = 0, tau = 0, c = 0;
      const std::array<std::pair<double, double>, 9> tries{{{1, 0}, {1, fa_ - u0}, {1, fa_ - u1}, {1, la_ - u0}, {1, la_ - u1}, {-1, fa_ + u0}, {-1, fa_ + u1}, {-1, la_ + u0}, {-1, la_ + u1}}};
      for (const auto& [sg, tu] : tries)
      {
        const double cc = gp_Vec(ca->Value(tu + sg * (u0 + u1) / 2), eb->BasisCurve()->Value((u0 + u1) / 2)).Dot(gp_Vec(ea->Direction()));
        bool         same = true;
        for (int iu = 0; iu <= 8 && same; ++iu)
          for (int iv = 0; iv <= 2 && same; ++iv)
          {
            const double u = u0 + (u1 - u0) * iu / 8, v = v0 + (v1 - v0) * iv / 2;
            same = eb->Value(u, v).Distance(ea->Value(tu + sg * u, k * v + cc)) <= tol;
          }
        if (same)
        {
          sigma = sg;
          tau   = tu;
          c     = cc;
          break;
        }
      }
      bool closed = false;
      for (TopExp_Explorer x(b, TopAbs_EDGE); x.More() && !closed; x.Next())
        closed = BRep_Tool::IsClosed(TopoDS::Edge(x.Current()), b);
      if (sigma == 0 || closed)
        continue;
      // b's range on a's curve; past its ends (pieces of one curve, each the extruded face of its own): one surface on
      // the two curves joined, both faces made again on it.
      const double lo = std::min(tau + sigma * u0, tau + sigma * u1), hi = std::max(tau + sigma * u0, tau + sigma * u1);
      const double pt = 1e-9 * std::max(1.0, la_ - fa_);
      occ::handle<Geom_Surface> ga = raw_a;
      const bool                inside = lo >= fa_ - pt && hi <= la_ + pt;
      if (!inside)
      {
        if (bases.Contains(a))
          continue;
        const auto ba = occ::down_cast<Geom_BSplineCurve>(ca), bb = occ::down_cast<Geom_BSplineCurve>(eb->BasisCurve());
        if (ba.IsNull() || bb.IsNull())
          continue;
        // b's curve as a piece of a's: reversed for sigma -1, its knots moved onto a's parameter, moved along the
        // direction onto a's curve.
        occ::handle<Geom_BSplineCurve> piece = occ::down_cast<Geom_BSplineCurve>(bb->Copy());
        if (sigma < 0)
          piece->Reverse();
        const double d = sigma > 0 ? tau : tau - (bb->FirstParameter() + bb->LastParameter());
        if (d != 0)
        {
          NCollection_Array1<double> knots(1, piece->NbKnots());
          piece->Knots(knots);
          for (int q = knots.Lower(); q <= knots.Upper(); ++q)
            knots(q) += d;
          piece->SetKnots(knots);
        }
        piece->Translate(gp_Vec(ea->Direction()) * -c);
        occ::handle<Geom_BSplineCurve> joined;
        if (std::abs(piece->LastParameter() - ba->FirstParameter()) <= pt && piece->EndPoint().Distance(ba->StartPoint()) <= tol)
          joined = concat_shifted<Geom_BSplineCurve, gp_Pnt, NCollection_Array1<gp_Pnt>>(piece, ba);
        else if (std::abs(ba->LastParameter() - piece->FirstParameter()) <= pt && ba->EndPoint().Distance(piece->StartPoint()) <= tol)
          joined = concat_shifted<Geom_BSplineCurve, gp_Pnt, NCollection_Array1<gp_Pnt>>(ba, piece);
        if (joined.IsNull())
          continue;
        // (Pieces of one spline join inside a span of it: the knot between them goes. Copies of a curve end to end (a
        // pattern's arcs, cf-surface-pattern's Surface Pattern 3, live faces apart) keep it.)
        int at = 0;
        for (int q = 2; q < joined->NbKnots() && at == 0; ++q)
          if (std::abs(joined->Knot(q) - (piece->LastParameter() <= ba->FirstParameter() + pt ? ba->FirstParameter() : ba->LastParameter())) <= pt)
            at = q;
        if (at == 0 || !joined->RemoveKnot(at, 0, tol))
          continue;
        ga = new Geom_SurfaceOfLinearExtrusion(joined, ea->Direction());
        t_joined_pieces.push_back(ga);
      }
      // `f` made again on ga (where a is) with its curves mapped by t, turned over where t does.
      auto remade = [&](const TopoDS_Face& f, const gp_Trsf2d& t, bool flip) -> TopoDS_Shape {
        const TopLoc_Location to_f = f.Location().Inverted();
        TopoDS_Face           F;
        B.MakeFace(F, ga, to_f * la, BRep_Tool::Tolerance(f));
        const TopoDS_Face ff = TopoDS::Face(f.Oriented(TopAbs_FORWARD));
        for (TopoDS_Iterator w(ff); w.More(); w.Next())
        {
          std::vector<TopoDS_Edge> es;
          for (TopExp_Explorer x(w.Value(), TopAbs_EDGE); x.More(); x.Next())
          {
            const TopoDS_Edge e = TopoDS::Edge(x.Current());
            double            f0, f1;
            const auto        pc = BRep_Tool::CurveOnSurface(e, ff, f0, f1);
            if (pc.IsNull())
              return TopoDS_Shape();
            double g0, g1;
            if (BRep_Tool::CurveOnSurface(e, ga, la, g0, g1).IsNull())
            {
              B.UpdateEdge(e, occ::down_cast<Geom2d_Curve>(pc->Transformed(t)), ga, la, BRep_Tool::Tolerance(e));
              B.Range(e, ga, la, f0, f1);
            }
            const TopoDS_Edge here = TopoDS::Edge(e.Moved(to_f));
            es.push_back(flip ? TopoDS::Edge(here.Reversed()) : here);
          }
          if (flip)
            std::reverse(es.begin(), es.end());
          TopoDS_Wire W;
          B.MakeWire(W);
          for (const TopoDS_Edge& e : es)
            B.Add(W, e);
          W.Closed(BRep_Tool::IsClosed(W));
          B.Add(F, W);
        }
        return flip ? F.Reversed() : TopoDS_Shape(F);
      };
      const TopoDS_Shape fa = inside ? TopoDS_Shape() : remade(TopoDS::Face(a), gp_Trsf2d(), false);
      if (!inside && fa.IsNull())
        continue;
      // b's (u, v) to a's (sigma u + tau, k v + c).
      gp_Trsf2d t;
      if (sigma > 0 && k > 0)
        t.SetTranslation(gp_Vec2d(tau, c));
      else if (sigma > 0)
      {
        gp_Trsf2d m;
        m.SetMirror(gp_Ax2d(gp_Pnt2d(0, c / 2), gp_Dir2d(1, 0)));
        t.SetTranslation(gp_Vec2d(tau, 0));
        t.Multiply(m);
      }
      else if (k < 0)
        t.SetMirror(gp_Pnt2d(tau / 2, c / 2));
      else
      {
        gp_Trsf2d m;
        m.SetMirror(gp_Ax2d(gp_Pnt2d(tau / 2, 0), gp_Dir2d(0, 1)));
        t.SetTranslation(gp_Vec2d(0, c));
        t.Multiply(m);
      }
      const TopoDS_Shape fb = remade(TopoDS::Face(b), t, sigma * k < 0);
      if (fb.IsNull())
        continue;
      if (!inside)
        rs->Replace(TopoDS::Face(a.Oriented(TopAbs_FORWARD)), fa);
      rs->Replace(TopoDS::Face(b.Oriented(TopAbs_FORWARD)), fb);
      if (inside)
      {
        bases.Add(a);
        onto.Bind(b, a);
        continue;
      }
      moved.Add(a);
      moved.Add(b);
    }
  }
  if (moved.IsEmpty() && onto.IsEmpty())
    return s;
  const TopoDS_Shape out = rs->Apply(s);
  if (out.IsNull() || !BRepCheck_Analyzer(out).IsValid())
    return s;
  if (hist.IsNull())
    hist = new BRepTools_History();
  if (const HHist h = rs->History(); !h.IsNull())
    hist->Merge(h);
  return out;
}

// Adjacent faces on equal tori or spheres (one frame, the same radii) given one surface, on a copy: OCCT's unify
// tells two tori are one only by intersecting them, which it can't (pulley02's groove: two rounds, each half its
// height, on one torus, live one face); with one surface it merges them. The shape unchanged when there's no such
// pair.
TopoDS_Shape share_equal_surfaces(const TopoDS_Shape& s, HHist& hist)
{
  ShapeAncMap ef;
  unique_ancestors(s, TopAbs_EDGE, TopAbs_FACE, ef);
  auto frame_of = [](const TopoDS_Face& f, gp_Ax3& ax, double& r1, double& r2) {
    TopLoc_Location                 loc;
    const occ::handle<Geom_Surface> g = BRep_Tool::Surface(f, loc);
    if (const occ::handle<Geom_ToroidalSurface> t = occ::down_cast<Geom_ToroidalSurface>(g); !t.IsNull())
    {
      const gp_Torus x = t->Torus().Transformed(loc.Transformation());
      ax = x.Position(), r1 = x.MajorRadius(), r2 = x.MinorRadius();
      return 1;
    }
    if (const occ::handle<Geom_SphericalSurface> p = occ::down_cast<Geom_SphericalSurface>(g); !p.IsNull())
    {
      const gp_Sphere x = p->Sphere().Transformed(loc.Transformation());
      ax = x.Position(), r1 = x.Radius(), r2 = 0;
      return 2;
    }
    return 0;
  };
  const double tol = Precision::Confusion();
  std::vector<std::pair<TopoDS_Shape, TopoDS_Shape>> pairs;
  for (int i = 1; i <= ef.Extent(); ++i)
  {
    const ShapeList& fs = ef(i);
    if (fs.Extent() != 2 || fs.First().IsSame(fs.Last()) || kept_edge(ef.FindKey(i)))
      continue;
    const TopoDS_Face a = TopoDS::Face(fs.First()), b = TopoDS::Face(fs.Last());
    TopLoc_Location   la, lb;
    if (BRep_Tool::Surface(a, la) == BRep_Tool::Surface(b, lb) && la.IsEqual(lb))
      continue;
    gp_Ax3 xa, xb;
    double a1, a2, b1, b2;
    const int ka = frame_of(a, xa, a1, a2), kb = frame_of(b, xb, b1, b2);
    if (ka == 0 || ka != kb || std::abs(a1 - b1) > tol || std::abs(a2 - b2) > tol || xa.Location().Distance(xb.Location()) > tol ||
        !xa.Direction().IsEqual(xb.Direction(), 1e-9) || !xa.XDirection().IsEqual(xb.XDirection(), 1e-9) || xa.Direct() != xb.Direct())
      continue;
    pairs.emplace_back(a, b);
  }
  if (pairs.empty())
    return s;
  BRepBuilderAPI_Copy cp(s, true, false);
  carry_kept_marks(s, [&](const TopoDS_Shape& x) { return std::vector<TopoDS_Shape>{cp.ModifiedShape(x)}; });
  const TopoDS_Shape  out = cp.Shape();
  // Each face's surface: its first partner's, followed through chains of them.
  NCollection_DataMap<TopoDS_Shape, TopoDS_Shape, TopTools_ShapeMapHasher> to;
  auto root = [&](TopoDS_Shape f) {
    while (const TopoDS_Shape* n = to.Seek(f))
      f = *n;
    return f;
  };
  for (const auto& [a, b] : pairs)
  {
    const TopoDS_Shape ra = root(cp.ModifiedShape(a)), rb = root(cp.ModifiedShape(b));
    if (!ra.IsSame(rb))
      to.Bind(rb, ra);
  }
  BRep_Builder bld;
  for (NCollection_DataMap<TopoDS_Shape, TopoDS_Shape, TopTools_ShapeMapHasher>::Iterator it(to); it.More(); it.Next())
  {
    const TopoDS_Face f = TopoDS::Face(it.Key()), g = TopoDS::Face(root(it.Key()));
    if (!f.Location().IsIdentity() || !g.Location().IsIdentity())
      continue;
    TopLoc_Location   lg;
    const occ::handle<Geom_Surface> sg = BRep_Tool::Surface(g, lg);
    // Its edges' curves on it, kept by surface: read off the old one, put on the new one (the same parameters).
    struct OnFace
    {
      TopoDS_Edge                e;
      occ::handle<Geom2d_Curve> c1, c2;
      double                     a, b;
    };
    std::vector<OnFace> curves;
    ShapeIMap           seen;
    for (TopExp_Explorer x(f, TopAbs_EDGE); x.More(); x.Next())
    {
      if (seen.Contains(x.Current()))
        continue;
      seen.Add(x.Current());
      OnFace o;
      o.e  = TopoDS::Edge(x.Current().Oriented(TopAbs_FORWARD));
      o.c1 = BRep_Tool::CurveOnSurface(o.e, f, o.a, o.b);
      if (o.c1.IsNull())
        return s;
      if (BRep_Tool::IsClosed(o.e, f))
      {
        double a2, b2;
        o.c2 = BRep_Tool::CurveOnSurface(TopoDS::Edge(o.e.Reversed()), f, a2, b2);
      }
      curves.push_back(o);
    }
    bld.UpdateFace(f, sg, lg, BRep_Tool::Tolerance(f));
    for (const OnFace& o : curves)
    {
      if (o.c2.IsNull())
        bld.UpdateEdge(o.e, o.c1, sg, lg, BRep_Tool::Tolerance(o.e));
      else
        bld.UpdateEdge(o.e, o.c1, o.c2, sg, lg, BRep_Tool::Tolerance(o.e));
      bld.Range(o.e, sg, lg, o.a, o.b);
    }
  }
  if (hist.IsNull())
    hist = new BRepTools_History();
  hist->Merge(new BRepTools_History(to_list({s}), cp));
  return out;
}

// Two faces on one cone meeting along two of its lines, each running from
// the apex (a degenerate edge) to arcs of one circle: a drill tip cut in half
// and mirrored (or patterned) back onto itself. OCCT's unify gives an invalid
// solid there from every wire start (qa MIRROR-BLIND-HOLE-FACES; live one
// face). Merged here, on a copy: one face on the first one's surface over the
// whole turn, one of the two lines its seam, a new degenerate edge at the
// apex. The shape unchanged when there's no such pair or the merge doesn't
// come out valid with the same volume.
TopoDS_Shape merge_apex_cones(const TopoDS_Shape& s, HHist& hist)
{
  ShapeAncMap ef;
  unique_ancestors(s, TopAbs_EDGE, TopAbs_FACE, ef);
  auto cone_of = [](const TopoDS_Face& f, gp_Cone& c) {
    TopLoc_Location                  loc;
    occ::handle<Geom_ConicalSurface> cs = occ::down_cast<Geom_ConicalSurface>(BRep_Tool::Surface(f, loc));
    if (cs.IsNull())
      return false;
    c = cs->Cone().Transformed(loc.Transformation());
    return true;
  };
  // A half: one wire of a degenerate edge, two lines shared with `other`, the
  // rest arcs of circles.
  struct Half
  {
    TopoDS_Edge              apex;
    std::vector<TopoDS_Edge> lines, arcs;
  };
  auto half_of = [](const ShapeAncMap& m, const TopoDS_Face& f, const TopoDS_Face& other, Half& h) {
    int wires = 0;
    for (TopoDS_Iterator w(f); w.More(); w.Next())
      ++wires;
    if (wires != 1)
      return false;
    auto add = [](std::vector<TopoDS_Edge>& l, const TopoDS_Edge& e) {
      for (const TopoDS_Edge& x : l)
        if (x.IsSame(e))
          return;
      l.push_back(e);
    };
    for (TopExp_Explorer x(f, TopAbs_EDGE); x.More(); x.Next())
    {
      const TopoDS_Edge& e = TopoDS::Edge(x.Current());
      if (BRep_Tool::Degenerated(e))
      {
        if (!h.apex.IsNull() && !h.apex.IsSame(e))
          return false;
        h.apex = e;
        continue;
      }
      const ShapeList* fl = m.Seek(e);
      if (fl == nullptr || fl->Extent() != 2)
        return false;
      const GeomAbs_CurveType t = BRepAdaptor_Curve(e).GetType();
      if (fl->First().IsSame(other) || fl->Last().IsSame(other))
      {
        if (t != GeomAbs_Line || kept_edge(e))
          return false;
        add(h.lines, e);
      }
      else
      {
        if (t != GeomAbs_Circle)
          return false;
        add(h.arcs, e);
      }
    }
    return !h.apex.IsNull() && h.lines.size() == 2 && !h.arcs.empty();
  };
  for (int i = 1; i <= ef.Extent(); ++i)
  {
    if (ef(i).Extent() != 2)
      continue;
    const TopoDS_Face a0 = TopoDS::Face(ef(i).First()), b0 = TopoDS::Face(ef(i).Last());
    gp_Cone           ca, cb;
    if (a0.IsSame(b0) || !cone_of(a0, ca) || !cone_of(b0, cb))
      continue;
    const double tol0 = std::max(BRep_Tool::Tolerance(a0), BRep_Tool::Tolerance(b0));
    if (ca.Apex().Distance(cb.Apex()) > tol0 || !ca.Axis().Direction().IsParallel(cb.Axis().Direction(), 1e-9)
        || std::abs(std::abs(ca.SemiAngle()) - std::abs(cb.SemiAngle())) > 1e-9)
      continue;
    Half h0, h1;
    if (!half_of(ef, a0, b0, h0) || !half_of(ef, b0, a0, h1))
      continue;
    // On a copy from here (the edges get curves on the new face).
    BRepBuilderAPI_Copy cp(s, false, false);
    carry_kept_marks(s, [&](const TopoDS_Shape& x) { return std::vector<TopoDS_Shape>{cp.ModifiedShape(x)}; });
    const TopoDS_Shape  c = cp.Shape();
    auto                image = [&](const TopoDS_Shape& x) {
      TopoDS_Shape r = cp.ModifiedShape(x);
      return x.Orientation() == r.Orientation() ? r : r.Reversed();
    };
    const TopoDS_Face a = TopoDS::Face(image(a0)), b = TopoDS::Face(image(b0));
    ShapeAncMap       ec;
    unique_ancestors(c, TopAbs_EDGE, TopAbs_FACE, ec);
    Half ha, hb;
    if (!half_of(ec, a, b, ha) || !half_of(ec, b, a, hb))
      continue;
    cone_of(a, ca);
    TopLoc_Location                 la;
    const occ::handle<Geom_Surface> ga  = BRep_Tool::Surface(a, la);
    const double                    tol = std::max(BRep_Tool::Tolerance(a), BRep_Tool::Tolerance(b));
    auto                            uv  = [&](const gp_Pnt& p) {
      double u, v;
      ElSLib::Parameters(ca, p, u, v);
      return std::make_pair(u, v);
    };
    double u_apex, v_apex;
    std::tie(u_apex, v_apex) = uv(ca.Apex());
    // The seam: the first line, at u0 (its point off the apex).
    const TopoDS_Edge seam = ha.lines[0];
    BRepAdaptor_Curve sc(seam);
    const double      sf = sc.FirstParameter(), sl = sc.LastParameter();
    const gp_Pnt      sp = sc.Value(sf).Distance(ca.Apex()) > sc.Value(sl).Distance(ca.Apex()) ? sc.Value(sf) : sc.Value(sl);
    const double      u0 = uv(sp).first;
    auto              in_turn = [&](double u) { return u0 + std::fmod(std::fmod(u - u0, 2 * M_PI) + 2 * M_PI, 2 * M_PI); };
    // The arcs: v constant (the same for all), u along the parameter (slope +-1).
    struct Arc
    {
      TopoDS_Edge e;
      double      lo, hi, slope, at0;
    };
    std::vector<Arc> arcs;
    bool             ok = true;
    double           v_base = 0;
    for (const std::vector<TopoDS_Edge>* l : {&ha.arcs, &hb.arcs})
      for (const TopoDS_Edge& e : *l)
      {
        BRepAdaptor_Curve cc(e);
        const double      f = cc.FirstParameter(), l2 = cc.LastParameter(), m = 0.5 * (f + l2);
        const auto        pf = uv(cc.Value(f)), pm = uv(cc.Value(m));
        const double      um = in_turn(pm.first);
        const double      d  = std::remainder(pm.first - pf.first, 2 * M_PI);
        const double      slope = d > 0 ? 1.0 : -1.0;
        if (std::abs(std::abs(d) - (m - f)) > 1e-7 || std::abs(pf.second - pm.second) > tol || (!arcs.empty() && std::abs(pm.second - v_base) > tol)
            || ElSLib::Value(pm.first, pm.second, ca).Distance(cc.Value(m)) > tol)
          ok = false;
        v_base = pm.second;
        // u at the parameter t: um + slope (t - m).
        const double ua = um + slope * (f - m), ub = um + slope * (l2 - m);
        arcs.push_back({e, std::min(ua, ub), std::max(ua, ub), slope, um - slope * m});
      }
    if (!ok)
      continue;
    std::sort(arcs.begin(), arcs.end(), [](const Arc& x, const Arc& y) { return x.lo < y.lo; });
    // The arcs end to end over the turn.
    double at = u0;
    for (const Arc& x : arcs)
    {
      ok = ok && std::abs(x.lo - at) < 1e-7;
      at = x.hi;
    }
    if (!ok || std::abs(at - (u0 + 2 * M_PI)) > 1e-7)
      continue;
    // The seam's v along its parameter (slope +-1).
    const double sv0 = uv(sc.Value(sf)).second, sv1 = uv(sc.Value(sl)).second;
    if (std::abs(std::abs(sv1 - sv0) - (sl - sf)) > 1e-7)
      continue;
    const double s_slope = sv1 > sv0 ? 1.0 : -1.0, s_at0 = sv0 - s_slope * sf;
    TopoDS_Vertex apex_v, apex_w;
    TopExp::Vertices(ha.apex, apex_v, apex_w);
    if (apex_v.IsNull())
      continue;
    BRep_Builder B;
    TopoDS_Face  F;
    B.MakeFace(F, ga, la, BRep_Tool::Tolerance(a));
    for (const Arc& x : arcs)
    {
      B.UpdateEdge(x.e, new Geom2d_Line(gp_Pnt2d(x.at0, v_base), gp_Dir2d(x.slope, 0)), F, tol);
    }
    // Going up the right side (u0 + 2 pi) is the seam's forward use when its v grows with its parameter.
    const occ::handle<Geom2d_Curve> right = new Geom2d_Line(gp_Pnt2d(u0 + 2 * M_PI, s_at0), gp_Dir2d(0, s_slope));
    const occ::handle<Geom2d_Curve> left  = new Geom2d_Line(gp_Pnt2d(u0, s_at0), gp_Dir2d(0, s_slope));
    if (s_slope > 0)
      B.UpdateEdge(seam, right, left, F, tol);
    else
      B.UpdateEdge(seam, left, right, F, tol);
    TopoDS_Edge deg;
    B.MakeEdge(deg);
    B.Add(deg, apex_v.Oriented(TopAbs_FORWARD));
    B.Add(deg, apex_v.Oriented(TopAbs_REVERSED));
    B.Degenerated(deg, true);
    B.UpdateEdge(deg, new Geom2d_Line(gp_Pnt2d(0, v_apex), gp_Dir2d(1, 0)), F, tol);
    B.Range(deg, u0, u0 + 2 * M_PI);
    // Counterclockwise in (u, v): up the right side, back along the top, down the left.
    const TopoDS_Edge up   = TopoDS::Edge(seam.Oriented(s_slope > 0 ? TopAbs_FORWARD : TopAbs_REVERSED));
    const TopoDS_Edge down = TopoDS::Edge(up.Reversed());
    TopoDS_Wire       W;
    B.MakeWire(W);
    auto arc_along = [](const Arc& x, bool rising) { return TopoDS::Edge(x.e.Oriented((x.slope > 0) == rising ? TopAbs_FORWARD : TopAbs_REVERSED)); };
    if (v_apex > v_base)
    {
      for (const Arc& x : arcs)
        B.Add(W, arc_along(x, true));
      B.Add(W, up);
      B.Add(W, deg.Oriented(TopAbs_REVERSED));
      B.Add(W, down);
    }
    else
    {
      B.Add(W, deg.Oriented(TopAbs_FORWARD));
      B.Add(W, up);
      for (auto x = arcs.rbegin(); x != arcs.rend(); ++x)
        B.Add(W, arc_along(*x, false));
      B.Add(W, down);
    }
    W.Closed(true);
    B.Add(F, W);
    if (!BRepCheck_Analyzer(F).IsValid())
      continue;
    occ::handle<BRepTools_ReShape> rs = new BRepTools_ReShape;
    rs->Replace(a.Oriented(TopAbs_FORWARD), F);
    rs->Remove(b);
    const TopoDS_Shape out = rs->Apply(c);
    if (out.IsNull() || !BRepCheck_Analyzer(out).IsValid())
      continue;
    GProp_GProps g0, g1;
    BRepGProp::VolumeProperties(s, g0);
    BRepGProp::VolumeProperties(out, g1);
    if (std::abs(g1.Mass() - g0.Mass()) > 1e-9 * std::abs(g0.Mass()))
      continue;
    if (hist.IsNull())
      hist = new BRepTools_History();
    hist->Merge(new BRepTools_History(to_list(std::vector<TopoDS_Shape>{s}), cp));
    HHist h = rs->History();
    if (h.IsNull())
      h = new BRepTools_History();
    if (h->Modified(a).IsEmpty())
      h->AddModified(a, F);
    h->AddModified(b, F);
    h->AddModified(ha.apex, deg);
    h->AddModified(hb.apex, deg);
    h->Remove(ha.lines[1]);
    hist->Merge(h);
    // One pair at a time: the shape changed, look again.
    return merge_apex_cones(out, hist);
  }
  return s;
}

// Two faces on one cylinder that USD leaves apart, sharing one chain of
// edges (a notched cylinder fused with its mirror: a patch of the mirror's
// wall filling the notch's bay in the other's, qa OCCT-MIRROR-OVERCOUNT; live
// one face): on a copy, the first face's wire with that chain replaced by the
// second's other edges (lines along the axis and circles round it), on the
// first's surface. The shape unchanged when there's no such pair or the
// merge doesn't come out valid with the same volume.
TopoDS_Shape merge_cylinder_patches(const TopoDS_Shape& s, HHist& hist, bool valid_known = false)
{
  ShapeAncMap ef;
  unique_ancestors(s, TopAbs_EDGE, TopAbs_FACE, ef);
  auto cyl_of = [](const TopoDS_Face& f, gp_Cylinder& c) {
    TopLoc_Location                      loc;
    occ::handle<Geom_CylindricalSurface> cs = occ::down_cast<Geom_CylindricalSurface>(BRep_Tool::Surface(f, loc));
    if (cs.IsNull())
      return false;
    c = cs->Cylinder().Transformed(loc.Transformation());
    return true;
  };
  auto one_wire = [](const TopoDS_Face& f, TopoDS_Wire& w) {
    int n = 0;
    for (TopoDS_Iterator it(f); it.More(); it.Next(), ++n)
      w = TopoDS::Wire(it.Value());
    return n == 1;
  };
  // The edges of `f`'s wire in order, oriented as `f` (oriented) runs them.
  auto ordered = [](const TopoDS_Face& f, const TopoDS_Wire& w) {
    std::vector<TopoDS_Edge> l;
    for (BRepTools_WireExplorer we(w, f); we.More(); we.Next())
      l.push_back(we.Current());
    return l;
  };
  // Each pair both ways (the first one's u range must take the second's edges).
  for (int q = 0; q < 2 * ef.Extent(); ++q)
  {
    const int i = q / 2 + 1;
    if (ef(i).Extent() != 2 || kept_edge(ef.FindKey(i)))
      continue;
    const TopoDS_Face a0 = TopoDS::Face(q % 2 == 0 ? ef(i).First() : ef(i).Last()), b0 = TopoDS::Face(q % 2 == 0 ? ef(i).Last() : ef(i).First());
    gp_Cylinder       ca, cb;
    if (a0.IsSame(b0) || !cyl_of(a0, ca) || !cyl_of(b0, cb))
      continue;
    const double r = ca.Radius();
    if (!ca.Axis().Direction().IsParallel(cb.Axis().Direction(), 1e-12) || std::abs(cb.Radius() - r) > 1e-9 * r
        || gp_Lin(ca.Axis()).Distance(cb.Location()) > 1e-9 * (1 + r))
      continue;
    TopoDS_Wire wa0, wb0;
    if (!one_wire(a0, wa0) || !one_wire(b0, wb0))
      continue;
    // (Decided on the part itself; copied only to build the face (the whole part's copy, 37 ms on
    // c2-wire-clip-imported's, was made for each pair looked at).)
    std::vector<TopoDS_Edge> ea = ordered(a0, wa0), eb = ordered(b0, wb0);
    auto shared = [&](const TopoDS_Edge& e, const std::vector<TopoDS_Edge>& other) {
      return std::any_of(other.begin(), other.end(), [&](const TopoDS_Edge& x) { return x.IsSame(e); });
    };
    // Each list turned to end with its one run of shared edges.
    auto chain_last = [&](std::vector<TopoDS_Edge>& l, const std::vector<TopoDS_Edge>& other) {
      const size_t n = l.size();
      int          runs = 0;
      size_t       start = 0;
      for (size_t k = 0; k < n; ++k)
        if (!shared(l[k], other) && shared(l[(k + 1) % n], other))
        {
          ++runs;
          start = (k + 1) % n;
        }
      if (runs != 1)
        return false;
      size_t end = start;
      while (shared(l[end % n], other))
        ++end;
      std::rotate(l.begin(), l.begin() + (long)(end % n), l.end());
      return true;
    };
    if (ea.size() < 2 || eb.size() < 2 || !chain_last(ea, eb) || !chain_last(eb, ea))
      continue;
    std::vector<TopoDS_Edge> merged, own_a, from_b;
    for (const TopoDS_Edge& e : ea)
      if (!shared(e, eb))
        own_a.push_back(e);
    for (const TopoDS_Edge& e : eb)
      if (!shared(e, ea))
        from_b.push_back(e);
    if (own_a.empty() || from_b.empty())
      continue;
    // a's surface and its u range; b's edges as lines (u fixed) and circles
    // (v fixed) on it.
    cyl_of(a0, ca);
    TopLoc_Location                 la;
    const occ::handle<Geom_Surface> ga = BRep_Tool::Surface(a0, la);
    double                          u0, u1, v0, v1;
    BRepTools::UVBounds(a0, u0, u1, v0, v1);
    const double tol = std::max(BRep_Tool::Tolerance(a0), BRep_Tool::Tolerance(b0));
    auto         uv  = [&](const gp_Pnt& p) {
      double u, v;
      ElSLib::Parameters(ca, p, u, v);
      return std::make_pair(u, v);
    };
    // u moved by turns into a's range (false when it can't be).
    auto into = [&](double& u) {
      u = u0 + std::fmod(std::fmod(u - u0, 2 * M_PI) + 2 * M_PI, 2 * M_PI);
      if (u > u1 + 1e-9 && u - 2 * M_PI >= u0 - 1e-9)
        u -= 2 * M_PI;
      return u >= u0 - 1e-9 && u <= u1 + 1e-9;
    };
    std::vector<occ::handle<Geom2d_Curve>> on_a;
    bool                                   ok = true;
    for (const TopoDS_Edge& e : from_b)
    {
      BRepAdaptor_Curve cc(e);
      const double      f = cc.FirstParameter(), l = cc.LastParameter(), m = 0.5 * (f + l);
      auto              pf = uv(cc.Value(f)), pm = uv(cc.Value(m));
      if (ElSLib::Value(pm.first, pm.second, ca).Distance(cc.Value(m)) > tol)
      {
        ok = false;
        break;
      }
      occ::handle<Geom2d_Curve> c2;
      if (cc.GetType() == GeomAbs_Line && std::abs(std::remainder(pm.first - pf.first, 2 * M_PI)) < 1e-9)
      {
        double um = pm.first;
        const double dv = pm.second - pf.second, slope = dv > 0 ? 1.0 : -1.0;
        if (!into(um) || std::abs(std::abs(dv) - (m - f)) > 1e-7)
          ok = false;
        c2 = new Geom2d_Line(gp_Pnt2d(um, pm.second - slope * m), gp_Dir2d(0, slope));
      }
      else if (cc.GetType() == GeomAbs_Circle && std::abs(pm.second - pf.second) < tol)
      {
        double       um = pm.first;
        const double du = std::remainder(pm.first - pf.first, 2 * M_PI), slope = du > 0 ? 1.0 : -1.0;
        if (!into(um) || std::abs(std::abs(du) - (m - f)) > 1e-7 || std::min(um + slope * (f - m), um + slope * (l - m)) < u0 - 1e-9
            || std::max(um + slope * (f - m), um + slope * (l - m)) > u1 + 1e-9)
          ok = false;
        c2 = new Geom2d_Line(gp_Pnt2d(um - slope * m, pm.second), gp_Dir2d(slope, 0));
      }
      else
        ok = false;
      if (!ok)
        break;
      on_a.push_back(c2);
    }
    if (!ok)
      continue;
    // On a copy from here (the second's edges get curves on the new face).
    BRepBuilderAPI_Copy cp(s, false, false);
    const TopoDS_Shape  c     = cp.Shape();
    carry_kept_marks(s, [&](const TopoDS_Shape& x) { return std::vector<TopoDS_Shape>{cp.ModifiedShape(x)}; });
    auto                image = [&](const TopoDS_Shape& x) {
      TopoDS_Shape y = cp.ModifiedShape(x);
      return x.Orientation() == y.Orientation() ? y : y.Reversed();
    };
    const TopoDS_Face a = TopoDS::Face(image(a0)), b = TopoDS::Face(image(b0));
    for (std::vector<TopoDS_Edge>* l : {&ea, &eb, &own_a, &from_b})
      for (TopoDS_Edge& e : *l)
        e = TopoDS::Edge(image(e));
    TopoDS_Face  TF;
    BRep_Builder B;
    B.MakeFace(TF, ga, la, BRep_Tool::Tolerance(a));
    for (size_t k = 0; k < from_b.size(); ++k)
      B.UpdateEdge(from_b[k], on_a[k], TF, tol);
    // As a's TShape has them (a's orientation in the shell undone).
    const bool  flip = a.Orientation() == TopAbs_REVERSED;
    TopoDS_Wire W;
    B.MakeWire(W);
    for (const std::vector<TopoDS_Edge>* l : {&own_a, &from_b})
      for (const TopoDS_Edge& e : *l)
        B.Add(W, flip ? e.Reversed() : TopoDS_Shape(e));
    W.Closed(true);
    B.Add(TF, flip ? W.Reversed() : TopoDS_Shape(W));
    if (!BRepCheck_Analyzer(TF).IsValid())
      continue;
    occ::handle<BRepTools_ReShape> rs = new BRepTools_ReShape;
    rs->Replace(a.Oriented(TopAbs_FORWARD), TF);
    rs->Remove(b);
    // (An invalid input can't come out valid: no merge, at the cost of one check, not one per pair (c2-sm-louver's
    // invalid 1382-face fuse: 304 checks, 121 s).)
    if (!valid_known)
    {
      if (!BRepCheck_Analyzer(s).IsValid())
        return s;
      valid_known = true;
    }
    const TopoDS_Shape out = rs->Apply(c);
    if (out.IsNull() || !BRepCheck_Analyzer(out).IsValid())
      continue;
    GProp_GProps g0, g1;
    BRepGProp::VolumeProperties(s, g0);
    BRepGProp::VolumeProperties(out, g1);
    if (std::abs(g1.Mass() - g0.Mass()) > 1e-9 * std::abs(g0.Mass()))
      continue;
    if (hist.IsNull())
      hist = new BRepTools_History();
    hist->Merge(new BRepTools_History(to_list(std::vector<TopoDS_Shape>{s}), cp));
    HHist h = rs->History();
    if (h.IsNull())
      h = new BRepTools_History();
    if (h->Modified(a).IsEmpty())
      h->AddModified(a, TF);
    h->AddModified(b, TF);
    for (const TopoDS_Edge& e : ea)
      if (shared(e, eb))
        h->Remove(e);
    hist->Merge(h);
    // One pair at a time: the shape changed, look again (it is valid).
    return merge_cylinder_patches(out, hist, true);
  }
  return s;
}

// The unify, looking only in `sc` when given (UnifyScope); `clean` (when
// given) says whether the result has nothing more to merge.
TopoDS_Shape unify_faces_in(const TopoDS_Shape& s0, HHist& hist, const UnifyScope* sc, bool* clean);
TopoDS_Shape unify_seams_in(const TopoDS_Shape& s0, HHist& hist, const UnifyScope* sc, bool* clean);

// A loop's pieces left meeting at vertices of just two curved edges between the same two faces (where a seam crossed
// it): one edge, the pieces' curves (3D and on both faces) concatenated exactly, their parameters kept. `s` when
// there are none or the result isn't valid.
// Whether some u-periodic face has a curved edge ending at u = 0 of its surface where the face has no seam: the only
// place join_loop_pieces joins. Linear, no maps (most bodies have none: a hole's circle ends on its seam).
// Edges `a` and `b` arcs of one circle (where a blend kept a vertex between them: stef-radijator's chamfered hole).
bool one_circle(const TopoDS_Edge& a, const TopoDS_Edge& b)
{
  BRepAdaptor_Curve ca(a), cb(b);
  if (ca.GetType() != GeomAbs_Circle || cb.GetType() != GeomAbs_Circle)
    return false;
  const gp_Circ x = ca.Circle(), y = cb.Circle();
  // (At least OCCT's confusion: a blend built at the working scale comes back with 1e-10 m edges, and a full round's
  // two halves, a hair smaller, have centres 1.5e-9 m apart: clamp-guillem's slot.)
  const double tol = std::max({BRep_Tool::Tolerance(a), BRep_Tool::Tolerance(b), Precision::Confusion()});
  return x.Location().Distance(y.Location()) <= tol && std::abs(x.Radius() - y.Radius()) <= tol && x.Axis().Direction().IsParallel(y.Axis().Direction(), 1e-9);
}

// Whether join_loop_pieces joins arcs of one ellipse: only for a blend's edges (op_join_edges), not in a unify.
thread_local bool t_join_ellipses = false;
NOSHAPE_THREAD_SCOPE(t_join_ellipses);

// Whether a joined conic's curves on its faces follow it exactly (a Shell's), not as near as OCCT projects them.
thread_local bool t_join_exact = false;
NOSHAPE_THREAD_SCOPE(t_join_exact);

// `c`'s curve from `a` to `b` on a cylinder, cone, sphere or torus, through its own points there, at `like`'s periods:
// OCCT's projection of a whole ellipse on a cylinder is 3 µm off, and the walls with it. Null on other surfaces.
occ::handle<Geom2d_Curve> curve_on_elementary(const occ::handle<Geom_Curve>& c, double a, double b, const occ::handle<Geom_Surface>& g, const occ::handle<Geom2d_Curve>& like)
{
  const GeomAdaptor_Surface s(g);
  const auto                at = [&](const gp_Pnt& p, double& u, double& v) {
    switch (s.GetType())
    {
      case GeomAbs_Cylinder: ElSLib::Parameters(s.Cylinder(), p, u, v); return true;
      case GeomAbs_Cone: ElSLib::Parameters(s.Cone(), p, u, v); return true;
      case GeomAbs_Sphere: ElSLib::Parameters(s.Sphere(), p, u, v); return true;
      case GeomAbs_Torus: ElSLib::Parameters(s.Torus(), p, u, v); return true;
      default: return false;
    }
  };
  // The way on the surface at `t`, from the curve's own.
  const auto way = [&](double t, const gp_Pnt2d& q, gp_Vec2d& d) {
    gp_Pnt p, o;
    gp_Vec along, du, dv;
    c->D1(t, p, along);
    g->D1(q.X(), q.Y(), o, du, dv);
    const double uu = du.Dot(du), uv = du.Dot(dv), vv = dv.Dot(dv), det = uu * vv - uv * uv;
    if (!(det > 1e-12 * uu * vv))
      return false;
    const double x = along.Dot(du), y = along.Dot(dv);
    d = gp_Vec2d((x * vv - y * uv) / det, (y * uu - x * uv) / det);
    return true;
  };
  const int                                    n = 160;
  occ::handle<NCollection_HArray1<gp_Pnt2d>>   points = new NCollection_HArray1<gp_Pnt2d>(1, n + 1);
  occ::handle<NCollection_HArray1<double>>     params = new NCollection_HArray1<double>(1, n + 1);
  for (int i = 0; i <= n; ++i)
  {
    const double t = a + (b - a) * i / n;
    double       u, v;
    if (!at(c->Value(t), u, v))
      return {};
    const gp_Pnt2d last = i == 0 ? like->Value(a) : points->Value(i);
    if (g->IsUPeriodic())
      u += std::round((last.X() - u) / g->UPeriod()) * g->UPeriod();
    if (g->IsVPeriodic())
      v += std::round((last.Y() - v) / g->VPeriod()) * g->VPeriod();
    points->SetValue(i + 1, gp_Pnt2d(u, v));
    params->SetValue(i + 1, t);
  }
  gp_Vec2d from, to;
  if (!way(a, points->Value(1), from) || !way(b, points->Value(n + 1), to))
    return {};
  Geom2dAPI_Interpolate through(points, params, false, 1e-12);
  through.Load(from, to, false);
  through.Perform();
  return through.IsDone() ? occ::handle<Geom2d_Curve>(through.Curve()) : occ::handle<Geom2d_Curve>();
}

// Edges `a` and `b` arcs of one ellipse (a full round's two halves across a strip, cut apart where they met: isaac-ball
// 3c5c58's Fillet 1 on a tilted plane; live's is one edge).
bool one_ellipse(const TopoDS_Edge& a, const TopoDS_Edge& b)
{
  if (!t_join_ellipses)
    return false;
  BRepAdaptor_Curve ca(a), cb(b);
  if (ca.GetType() != GeomAbs_Ellipse || cb.GetType() != GeomAbs_Ellipse)
    return false;
  const gp_Elips x = ca.Ellipse(), y = cb.Ellipse();
  const double   tol = std::max({BRep_Tool::Tolerance(a), BRep_Tool::Tolerance(b), Precision::Confusion()});
  return x.Location().Distance(y.Location()) <= tol && std::abs(x.MajorRadius() - y.MajorRadius()) <= tol && std::abs(x.MinorRadius() - y.MinorRadius()) <= tol &&
         x.Axis().Direction().IsParallel(y.Axis().Direction(), 1e-9) && x.XAxis().Direction().IsParallel(y.XAxis().Direction(), 1e-9);
}

// Edges `a` and `b` arcs of one hyperbola (a cut's section of a cone by a plane along its axis, split where the cut's
// tool faces met: c2-genesis-trunk-hanger's Rib 1 on a snap's boss; live's is one edge).
bool one_hyperbola(const TopoDS_Edge& a, const TopoDS_Edge& b)
{
  BRepAdaptor_Curve ca(a), cb(b);
  if (ca.GetType() != GeomAbs_Hyperbola || cb.GetType() != GeomAbs_Hyperbola)
    return false;
  const gp_Hypr x = ca.Hyperbola(), y = cb.Hyperbola();
  const double  tol = std::max({BRep_Tool::Tolerance(a), BRep_Tool::Tolerance(b), Precision::Confusion()});
  return x.Location().Distance(y.Location()) <= tol && std::abs(x.MajorRadius() - y.MajorRadius()) <= tol && std::abs(x.MinorRadius() - y.MinorRadius()) <= tol &&
         x.XAxis().Direction().IsEqual(y.XAxis().Direction(), 1e-9) && x.YAxis().Direction().IsParallel(y.YAxis().Direction(), 1e-9);
}

// Two B-spline edges meeting smoothly at `v` (OCCT's pieces of one intersection curve, split where it turns: a hole's
// rim through a tube's wall in three, HOLE-RIM-PIECES; Parasolid's is one closed edge).
bool smooth_pieces(const TopoDS_Edge& a, const TopoDS_Edge& b, const TopoDS_Vertex& v)
{
  BRepAdaptor_Curve ca(a), cb(b);
  if (ca.GetType() != GeomAbs_BSplineCurve || cb.GetType() != GeomAbs_BSplineCurve)
    return false;
  gp_Pnt pa, pb;
  gp_Vec ta, tb;
  ca.D1(BRep_Tool::Parameter(v, a), pa, ta);
  cb.D1(BRep_Tool::Parameter(v, b), pb, tb);
  if (ta.Magnitude() < 1e-12 || tb.Magnitude() < 1e-12)
    return false;
  return ta.Crossed(tb).Magnitude() <= 1e-6 * ta.Magnitude() * tb.Magnitude();
}

// A section's piece from OCCT's march with two points only: its chord.
bool is_chord(const TopoDS_Edge& e)
{
  BRepAdaptor_Curve c(e);
  return c.GetType() == GeomAbs_BSplineCurve && c.Degree() == 1 && c.NbPoles() == 2;
}

// The way `n` goes at its vertex `v`, along `d`: its 3D derivative, and the ones of its curves on `on`, for speed one.
bool way_at(const TopoDS_Edge& n, const TopoDS_Vertex& v, const gp_Vec& d, const TopoDS_Face (&on)[2], gp_Vec& t, gp_Vec2d (&t2)[2])
{
  BRepAdaptor_Curve c(n);
  if (c.GetType() != GeomAbs_BSplineCurve || is_chord(n))
    return false;
  const double at = BRep_Tool::Parameter(v, n);
  gp_Pnt       p;
  c.D1(at, p, t);
  const double speed = t.Magnitude() * (t.Dot(d) < 0 ? -1 : 1);
  if (std::abs(speed) < 1e-12)
    return false;
  t /= speed;
  for (int k = 0; k < 2; ++k)
  {
    if (on[k].IsNull())
      continue;
    double                          a, b;
    const occ::handle<Geom2d_Curve> g = BRep_Tool::CurveOnSurface(n, on[k], a, b);
    if (g.IsNull())
      return false;
    gp_Pnt2d q;
    g->D1(at, q, t2[k]);
    t2[k] /= speed;
  }
  return true;
}

// Whether `v` parts a chord from the B-spline piece it goes on in, the arc between them within the chord's tolerance
// (c2 rims52: the 0.18 mm of a hole's rim between its seam and where OCCT's march started).
bool chord_joint(const TopoDS_Edge& a, const TopoDS_Edge& b, const TopoDS_Vertex& v)
{
  if (is_chord(a) == is_chord(b))
    return false;
  const TopoDS_Edge& x = is_chord(a) ? a : b;
  const TopoDS_Edge& n = is_chord(a) ? b : a;
  TopoDS_Vertex      v0, v1;
  TopExp::Vertices(x, v0, v1);
  const gp_Vec d(BRep_Tool::Pnt(v0), BRep_Tool::Pnt(v1));
  const double len = d.Magnitude();
  gp_Vec       t;
  gp_Vec2d     none[2];
  if (len < 1e-9 || !way_at(n, v, d, {TopoDS_Face(), TopoDS_Face()}, t, none))
    return false;
  return t.Dot(d) > 0.95 * len && t.Crossed(d).Magnitude() <= 4 * BRep_Tool::Tolerance(x);
}

// The chord `x` between two pieces of its loop as the arc they go on in: a cubic with their ways at its ends, in
// space and on the faces `on`, from 0 to its length; false where it isn't within the chord's tolerance of the faces.
bool rounded_chord(const TopoDS_Edge& x, const TopoDS_Face (&on)[2], const ShapeAncMap& ve, const ShapeAncMap& ef,
                   occ::handle<Geom_BSplineCurve>& c, occ::handle<Geom2d_BSplineCurve> (&c2)[2])
{
  TopoDS_Vertex v[2];
  TopExp::Vertices(x, v[0], v[1]);
  const gp_Pnt p[2] = {BRep_Tool::Pnt(v[0]), BRep_Tool::Pnt(v[1])};
  const gp_Vec d(p[0], p[1]);
  const double len = d.Magnitude();
  gp_Vec       t[2];
  gp_Vec2d     t2[2][2];
  for (int e = 0; e < 2; ++e)
  {
    const ShapeList* es    = ve.Seek(v[e]);
    bool             found = false;
    if (es == nullptr)
      return false;
    for (ShapeList::Iterator it(*es); it.More() && !found; it.Next())
    {
      const ShapeList* fs = ef.Seek(it.Value());
      found = !it.Value().IsSame(x) && fs != nullptr && fs->Extent() == 2
              && ((fs->First().IsSame(on[0]) && fs->Last().IsSame(on[1])) || (fs->First().IsSame(on[1]) && fs->Last().IsSame(on[0])))
              && way_at(TopoDS::Edge(it.Value().Oriented(TopAbs_FORWARD)), v[e], d, on, t[e], t2[e]) && t[e].Dot(d) > 0.95 * len
              && t[e].Crossed(d).Magnitude() <= 4 * BRep_Tool::Tolerance(x);
    }
    if (!found)
      return false;
  }
  NCollection_Array1<double> knots(1, 2);
  NCollection_Array1<int>    mults(1, 2);
  knots(1) = 0;
  knots(2) = len;
  mults(1) = mults(2) = 4;
  NCollection_Array1<gp_Pnt> poles(1, 4);
  poles(1) = p[0];
  poles(2) = p[0].Translated(t[0] * (len / 3));
  poles(3) = p[1].Translated(t[1] * (-len / 3));
  poles(4) = p[1];
  c        = new Geom_BSplineCurve(poles, knots, mults, 3);
  for (int k = 0; k < 2; ++k)
  {
    double                          a, b;
    const occ::handle<Geom2d_Curve> g = BRep_Tool::CurveOnSurface(x, on[k], a, b);
    if (g.IsNull())
      return false;
    const gp_Pnt2d               q0 = g->Value(a), q1 = g->Value(b);
    NCollection_Array1<gp_Pnt2d> at(1, 4);
    at(1) = q0;
    at(2) = q0.Translated(t2[0][k] * (len / 3));
    at(3) = q1.Translated(t2[1][k] * (-len / 3));
    at(4) = q1;
    c2[k] = new Geom2d_BSplineCurve(at, knots, mults, 3);
    const BRepAdaptor_Surface s(on[k], false);
    for (int m = 1; m < 8; ++m)
    {
      const gp_Pnt2d q = c2[k]->Value(len * m / 8);
      if (s.Value(q.X(), q.Y()).Distance(c->Value(len * m / 8)) > BRep_Tool::Tolerance(x))
        return false;
    }
  }
  return true;
}

bool loop_joint_candidates(const TopoDS_Shape& s)
{
  {
    ShapeAncMap ve;
    TopExp::MapShapesAndUniqueAncestors(s, TopAbs_VERTEX, TopAbs_EDGE, ve);
    for (int i = 1; i <= ve.Extent(); ++i)
      if (ve(i).Extent() == 2
          && (one_circle(TopoDS::Edge(ve(i).First()), TopoDS::Edge(ve(i).Last())) ||
              (!legacy_topology() && (one_ellipse(TopoDS::Edge(ve(i).First()), TopoDS::Edge(ve(i).Last())) || one_hyperbola(TopoDS::Edge(ve(i).First()), TopoDS::Edge(ve(i).Last())) || smooth_pieces(TopoDS::Edge(ve(i).First()), TopoDS::Edge(ve(i).Last()), TopoDS::Vertex(ve.FindKey(i)))
                                       || chord_joint(TopoDS::Edge(ve(i).First()), TopoDS::Edge(ve(i).Last()), TopoDS::Vertex(ve.FindKey(i)))))))
        return true;
  }
  for (TopExp_Explorer fx(s, TopAbs_FACE); fx.More(); fx.Next())
  {
    const TopoDS_Face&              f = TopoDS::Face(fx.Current());
    const occ::handle<Geom_Surface> g = BRep_Tool::Surface(f);
    if (g.IsNull() || !g->IsUPeriodic())
      continue;
    ShapeIMap seam_v;
    for (TopExp_Explorer x(f, TopAbs_EDGE); x.More(); x.Next())
      if (BRep_Tool::IsClosed(TopoDS::Edge(x.Current()), f))
        for (TopExp_Explorer v(x.Current(), TopAbs_VERTEX); v.More(); v.Next())
          seam_v.Add(v.Current());
    for (TopExp_Explorer x(f, TopAbs_EDGE); x.More(); x.Next())
    {
      const TopoDS_Edge& e = TopoDS::Edge(x.Current());
      if (BRep_Tool::Degenerated(e) || BRep_Tool::IsClosed(e, f))
        continue;
      TopoDS_Vertex v0, v1;
      TopExp::Vertices(e, v0, v1);
      if (v0.IsNull() || v0.IsSame(v1) || BRepAdaptor_Curve(e).GetType() == GeomAbs_Line)
        continue;
      for (const TopoDS_Vertex& v : {v0, v1})
        if (!seam_v.Contains(v) && std::abs(std::remainder(BRep_Tool::Parameters(v, f).X(), g->UPeriod())) < 1e-7)
          return true;
    }
  }
  return false;
}

// `refit`: the joined edge's curves on its faces checked against its 3D curve, its tolerance what they need (an
// imported STEP's pieces: their curves on the faces don't follow the 3D curve's parameter exactly).
TopoDS_Shape join_loop_pieces(const TopoDS_Shape& s, HHist& hist, bool refit = false)
{
  {
    const KernelTimer timer("unify.loop_check");
    if (!loop_joint_candidates(s))
      return s;
  }
  const KernelTimer timer("unify.loop_pieces");
  ShapeAncMap       ve, ef;
  unique_ancestors(s, TopAbs_VERTEX, TopAbs_EDGE, ve);
  // The joints: two curved edges, neither a seam, on the same two faces.
  std::vector<int> joints;
  ShapeIMap        chords; // (pieces that only join as the arcs they stand for)
  bool             mapped = false;
  for (int i = 1; i <= ve.Extent(); ++i)
  {
    const ShapeList& es = ve(i);
    if (es.Extent() != 2)
      continue;
    const TopoDS_Edge a = TopoDS::Edge(es.First()), b = TopoDS::Edge(es.Last());
    if (a.IsSame(b) || BRep_Tool::Degenerated(a) || BRep_Tool::Degenerated(b) || BRepAdaptor_Curve(a).GetType() == GeomAbs_Line || BRepAdaptor_Curve(b).GetType() == GeomAbs_Line)
      continue;
    if ((kept_ends(a) && kept_ends(b)) || (t_unify_keep != nullptr && t_unify_keep->Contains(ve.FindKey(i))))
      continue;
    if (!mapped)
    {
      unique_ancestors(s, TopAbs_EDGE, TopAbs_FACE, ef);
      mapped = true;
    }
    const ShapeList *fa = ef.Seek(a), *fb = ef.Seek(b);
    if (fa == nullptr || fb == nullptr || fa->Extent() != 2 || fb->Extent() != 2 || fa->First().IsSame(fa->Last()))
      continue;
    if (!((fa->First().IsSame(fb->First()) && fa->Last().IsSame(fb->Last())) || (fa->First().IsSame(fb->Last()) && fa->Last().IsSame(fb->First()))))
      continue;
    if (BRep_Tool::IsClosed(a, TopoDS::Face(fa->First())) || BRep_Tool::IsClosed(a, TopoDS::Face(fa->Last())) || BRep_Tool::IsClosed(b, TopoDS::Face(fa->First())) || BRep_Tool::IsClosed(b, TopoDS::Face(fa->Last())))
      continue;
    // Only where a seam split the loop (at u = 0, a whole period, of a periodic face's surface, OCCT's seams' place),
    // two arcs of one circle, ellipse or hyperbola meet alone, or two B-spline pieces meet smoothly.
    bool at_seam = false;
    for (const TopoDS_Shape& fx : {fa->First(), fa->Last()})
    {
      const TopoDS_Face&              f = TopoDS::Face(fx);
      const occ::handle<Geom_Surface> g = BRep_Tool::Surface(f);
      if (g.IsNull() || !g->IsUPeriodic())
        continue;
      const gp_Pnt2d uv = BRep_Tool::Parameters(TopoDS::Vertex(ve.FindKey(i)), f);
      at_seam = at_seam || std::abs(std::remainder(uv.X(), g->UPeriod())) < 1e-7;
    }
    if (at_seam || one_circle(a, b) || (!legacy_topology() && (one_ellipse(a, b) || one_hyperbola(a, b) || smooth_pieces(a, b, TopoDS::Vertex(ve.FindKey(i))))))
      joints.push_back(i);
    else if (!legacy_topology() && chord_joint(a, b, TopoDS::Vertex(ve.FindKey(i))))
    {
      joints.push_back(i);
      chords.Add(is_chord(a) ? a : b);
    }
  }
  if (joints.empty())
    return s;
  ShapeIMap joint_v;
  for (int i : joints)
    joint_v.Add(ve.FindKey(i));
  occ::handle<BRepTools_ReShape> rs = new BRepTools_ReShape();
  BRep_Builder                   B;
  ShapeIMap                      used;
  std::vector<std::pair<std::vector<TopoDS_Edge>, TopoDS_Edge>> made;
  for (int i : joints)
  {
    const TopoDS_Vertex j = TopoDS::Vertex(ve.FindKey(i));
    if (used.Contains(ve(i).First()))
      continue;
    // Back from j to the chain's start (a vertex that isn't a joint, or j again: a closed chain).
    TopoDS_Vertex start = j;
    TopoDS_Edge   prev  = TopoDS::Edge(ve(i).First());
    for (int guard = 0; guard < 1000; ++guard)
    {
      TopoDS_Vertex v0, v1;
      TopExp::Vertices(prev, v0, v1);
      const TopoDS_Vertex other = v0.IsSame(start) ? v1 : v0;
      if (!joint_v.Contains(other) || other.IsSame(j))
      {
        start = joint_v.Contains(other) ? j : other;
        break;
      }
      const ShapeList& es = ve.FindFromKey(other);
      prev  = TopoDS::Edge(es.First().IsSame(prev) ? es.Last() : es.First());
      start = other;
    }
    // Forward from start, by the edge back there (a corner has others on the same faces).
    std::vector<TopoDS_Edge> chain;
    TopoDS_Vertex            at = start;
    TopoDS_Edge              last;
    for (int guard = 0; guard < 1000; ++guard)
    {
      const ShapeList* es = ve.Seek(at);
      if (es == nullptr)
        break;
      TopoDS_Edge next;
      for (ShapeList::Iterator it(*es); it.More() && next.IsNull(); it.Next())
        if (!used.Contains(it.Value()) && (chain.empty() ? it.Value().IsSame(prev) : joint_v.Contains(at)) && !it.Value().IsSame(last))
        {
          const ShapeList* fl = ef.Seek(it.Value());
          const ShapeList* f0 = chain.empty() ? fl : ef.Seek(chain.front());
          if (fl != nullptr && f0 != nullptr && fl->Extent() == 2 && (fl->First().IsSame(f0->First()) || fl->First().IsSame(f0->Last())) && (fl->Last().IsSame(f0->First()) || fl->Last().IsSame(f0->Last())))
            next = TopoDS::Edge(it.Value());
        }
      if (next.IsNull())
        break;
      used.Add(next);
      TopoDS_Edge e = TopoDS::Edge(next.Oriented(TopAbs_FORWARD));
      if (!TopExp::FirstVertex(e).IsSame(at))
        e.Reverse();
      chain.push_back(e);
      last = next;
      at   = TopExp::LastVertex(e, true);
      if (at.IsSame(start) || !joint_v.Contains(at))
        break;
    }
    if (chain.size() < 2)
      continue;
    const TopoDS_Face F[2] = {TopoDS::Face(ef.FindFromKey(chain[0]).First()), TopoDS::Face(ef.FindFromKey(chain[0]).Last())};
    occ::handle<Geom_BSplineCurve>   c3;
    occ::handle<Geom2d_BSplineCurve> c2[2];
    double                                                 tol = 0;
    bool                                                   ok  = true;
    for (const TopoDS_Edge& e : chain)
    {
      tol = std::max(tol, BRep_Tool::Tolerance(e));
      const bool                    rev = e.Orientation() == TopAbs_REVERSED;
      const TopoDS_Edge             ef_ = TopoDS::Edge(e.Oriented(TopAbs_FORWARD));
      double                        a = 0, b = 0;
      TopLoc_Location               el;
      const occ::handle<Geom_Curve> c = BRep_Tool::Curve(ef_, el, a, b);
      if (c.IsNull())
      {
        ok = false;
        break;
      }
      occ::handle<Geom_BSplineCurve> bs = GeomConvert::CurveToBSplineCurve(new Geom_TrimmedCurve(occ::down_cast<Geom_Curve>(c->Transformed(el.Transformation())), a, b));
      occ::handle<Geom2d_BSplineCurve> round2[2];
      const bool                       round = chords.Contains(e);
      if (round && !rounded_chord(ef_, F, ve, ef, bs, round2))
      {
        ok = false;
        break;
      }
      if (rev)
        bs->Reverse();
      // Each piece's curve on the faces with the same parameter (its 3D one's), a whole number of periods on.
      occ::handle<Geom2d_BSplineCurve> b2[2];
      for (int k = 0; k < 2 && ok; ++k)
      {
        double                          f2, l2;
        const occ::handle<Geom2d_Curve> p = BRep_Tool::CurveOnSurface(ef_, F[k], f2, l2);
        if (p.IsNull() || std::abs(f2 - a) > 1e-9 || std::abs(l2 - b) > 1e-9)
        {
          ok = false;
          break;
        }
        b2[k] = round ? round2[k] : Geom2dConvert::CurveToBSplineCurve(new Geom2d_TrimmedCurve(p, f2, l2));
        if (rev)
          b2[k]->Reverse();
        if (!c2[k].IsNull())
        {
          const occ::handle<Geom_Surface> g  = BRep_Tool::Surface(F[k]);
          const gp_Pnt2d                  e0 = c2[k]->EndPoint(), s0 = b2[k]->StartPoint();
          const double pu = g->IsUPeriodic() ? g->UPeriod() : 0, pv = g->IsVPeriodic() ? g->VPeriod() : 0;
          const double ku = pu > 0 ? std::round((e0.X() - s0.X()) / pu) : 0, kv = pv > 0 ? std::round((e0.Y() - s0.Y()) / pv) : 0;
          if (ku != 0 || kv != 0)
            b2[k]->Translate(gp_Vec2d(ku * pu, kv * pv));
          // (Apart in the parameters but not in space: a full round's halves, a hair smaller, have centres 1.5e-9 m apart,
          // 2e-7 rad on a 7.5 mm cylinder.)
          const gp_Pnt2d s1 = b2[k]->StartPoint();
          if (s1.Distance(e0) > 1e-7 && g->Value(s1.X(), s1.Y()).Distance(g->Value(e0.X(), e0.Y())) > std::max(tol, Precision::Confusion()))
            ok = false;
        }
      }
      if (!ok)
        break;
      if (!c3.IsNull() && bs->StartPoint().Distance(c3->EndPoint()) > tol + Precision::Confusion())
      {
        ok = false;
        break;
      }
      c3 = c3.IsNull() ? bs : concat_shifted<Geom_BSplineCurve, gp_Pnt, NCollection_Array1<gp_Pnt>>(c3, bs);
      for (int k = 0; k < 2; ++k)
        c2[k] = c2[k].IsNull() ? b2[k] : concat_shifted<Geom2d_BSplineCurve, gp_Pnt2d, NCollection_Array1<gp_Pnt2d>>(c2[k], b2[k]);
      if (!ok)
        break;
    }
    if (!ok)
      continue;
    occ::handle<Geom_Curve>   curve = c3;
    occ::handle<Geom2d_Curve> on[2] = {c2[0], c2[1]};
    double                    p0 = c3->FirstParameter(), p1 = c3->LastParameter();
    const TopoDS_Vertex vs = TopExp::FirstVertex(chain.front(), true), vl = TopExp::LastVertex(chain.back(), true);
    // Arcs of one circle: one circle again, its curves on the faces projected (a plane's a circle, a cylinder's a
    // line), so the edge stays analytic (the B-spline's integrals moved a pin-and-plate union's volume 3e-7).
    {
      gp_Circ circ;
      bool    one = true;
      double  len = 0;
      for (size_t k = 0; k < chain.size() && one; ++k)
      {
        BRepAdaptor_Curve ck(chain[k]);
        one = ck.GetType() == GeomAbs_Circle;
        if (!one)
          break;
        const gp_Circ c = ck.Circle();
        if (k == 0)
          circ = c;
        else
          one = c.Location().Distance(circ.Location()) <= std::max(tol, Precision::Confusion()) && std::abs(c.Radius() - circ.Radius()) <= std::max(tol, Precision::Confusion()) && c.Axis().Direction().IsParallel(circ.Axis().Direction(), 1e-9);
        len += GCPnts_AbscissaPoint::Length(ck);
      }
      if (one)
      {
        // Along the chain: the first piece's way from vs.
        BRepAdaptor_Curve c0(TopoDS::Edge(chain.front().Oriented(TopAbs_FORWARD)));
        gp_Pnt            q;
        gp_Vec            d;
        const bool        fwd = chain.front().Orientation() != TopAbs_REVERSED;
        c0.D1(fwd ? c0.FirstParameter() : c0.LastParameter(), q, d);
        if (!fwd)
          d.Reverse();
        const gp_Pnt Pv = BRep_Tool::Pnt(vs);
        gp_Pnt       cq;
        gp_Vec       cd;
        ElCLib::D1(ElCLib::Parameter(circ, Pv), circ, cq, cd);
        if (cd.Dot(d) < 0)
          circ = gp_Circ(gp_Ax2(circ.Location(), circ.Axis().Direction().Reversed(), circ.XAxis().Direction()), circ.Radius());
        const double                  a  = ElCLib::Parameter(circ, Pv), b = a + len / circ.Radius();
        const occ::handle<Geom_Curve> cc = new Geom_Circle(circ);
        occ::handle<Geom2d_Curve>     pc[2];
        for (int k = 0; k < 2 && one; ++k)
        {
          const occ::handle<Geom_Surface> g = BRep_Tool::Surface(F[k]);
          pc[k]                            = GeomProjLib::Curve2d(new Geom_TrimmedCurve(cc, a, b), a, b, g);
          one                              = !pc[k].IsNull();
          if (!one)
            break;
          const gp_Pnt2d want = c2[k]->Value(c2[k]->FirstParameter()), got = pc[k]->Value(a);
          const double   du   = g->IsUPeriodic() ? std::round((want.X() - got.X()) / g->UPeriod()) * g->UPeriod() : 0;
          const double   dv   = g->IsVPeriodic() ? std::round((want.Y() - got.Y()) / g->VPeriod()) * g->VPeriod() : 0;
          if (du != 0 || dv != 0)
            pc[k]->Translate(gp_Vec2d(du, dv));
          one = pc[k]->Value(a).Distance(want) < 1e-6 && g->Value(pc[k]->Value(0.5 * (a + b)).X(), pc[k]->Value(0.5 * (a + b)).Y()).Distance(cc->Value(0.5 * (a + b))) <= tol;
        }
        if (one)
        {
          curve = cc;
          on[0] = pc[0];
          on[1] = pc[1];
          p0    = a;
          p1    = b;
        }
      }
    }
    // `cc` from `a` to `b` on both faces (projected, as many periods on as the pieces'), within `hair` of it there.
    const auto onto_faces = [&](const occ::handle<Geom_Curve>& cc, double a, double b, double hair, occ::handle<Geom2d_Curve> (&pc)[2]) {
      for (int k = 0; k < 2; ++k)
      {
        const occ::handle<Geom_Surface> g = BRep_Tool::Surface(F[k]);
        pc[k]                            = GeomProjLib::Curve2d(new Geom_TrimmedCurve(cc, a, b), a, b, g);
        if (pc[k].IsNull())
          return false;
        const gp_Pnt2d want = c2[k]->Value(c2[k]->FirstParameter()), got = pc[k]->Value(a);
        const double   du   = g->IsUPeriodic() ? std::round((want.X() - got.X()) / g->UPeriod()) * g->UPeriod() : 0;
        const double   dv   = g->IsVPeriodic() ? std::round((want.Y() - got.Y()) / g->VPeriod()) * g->VPeriod() : 0;
        if (du != 0 || dv != 0)
          pc[k]->Translate(gp_Vec2d(du, dv));
        if (t_join_exact)
          if (const occ::handle<Geom2d_Curve> near_ = curve_on_elementary(cc, a, b, g, pc[k]); !near_.IsNull())
            pc[k] = near_;
        for (int m = 0; m <= 8; ++m)
        {
          const double t = a + (b - a) * m / 8;
          if (g->Value(pc[k]->Value(t).X(), pc[k]->Value(t).Y()).Distance(cc->Value(t)) > hair)
            return false;
        }
      }
      return true;
    };
    // Arcs of one ellipse: one ellipse, its curves on the faces projected, its tolerance what they need (a full round's
    // halves a hair apart, merged on one's cylinder: isaac-ball 3c5c58's Fillet 1, the other half's arc ~1e-6 m off it).
    bool   fit       = refit;
    double fit_limit = RealLast(); // (the tolerance a rebuilt ellipse may need: past it, the pieces stay)
    if (!legacy_topology() && curve == c3)
    {
      bool one = true;
      for (size_t k = 1; k < chain.size() && one; ++k)
        one = one_ellipse(chain[0], chain[k]);
      if (one)
      {
        gp_Elips el = BRepAdaptor_Curve(chain[0]).Ellipse();
        // Along the chain: the first piece's way from vs.
        BRepAdaptor_Curve c0(TopoDS::Edge(chain.front().Oriented(TopAbs_FORWARD)));
        gp_Pnt            q;
        gp_Vec            d;
        const bool        fwd = chain.front().Orientation() != TopAbs_REVERSED;
        c0.D1(fwd ? c0.FirstParameter() : c0.LastParameter(), q, d);
        if (!fwd)
          d.Reverse();
        const gp_Pnt Pv = BRep_Tool::Pnt(vs), Pl = BRep_Tool::Pnt(vl);
        gp_Pnt       eq;
        gp_Vec       ed;
        ElCLib::D1(ElCLib::Parameter(el, Pv), el, eq, ed);
        if (ed.Dot(d) < 0)
          el = gp_Elips(gp_Ax2(el.Location(), el.Axis().Direction().Reversed(), el.XAxis().Direction()), el.MajorRadius(), el.MinorRadius());
        const double a = ElCLib::Parameter(el, Pv);
        double       b = ElCLib::Parameter(el, Pl);
        while (b <= a + 1e-12)
          b += 2 * M_PI;
        const occ::handle<Geom_Curve> ce = new Geom_Ellipse(el);
        // (Within 1e-4 of its length: a hair, not another curve.)
        const double              hair = 1e-4 * el.MajorRadius() * 2 * M_PI + tol;
        occ::handle<Geom2d_Curve> pc[2];
        if (onto_faces(ce, a, b, hair, pc))
        {
          curve = ce;
          on[0] = pc[0];
          on[1] = pc[1];
          p0    = a;
          p1        = b;
          fit       = true;
          fit_limit = hair;
        }
      }
    }
    // Arcs of one hyperbola: one hyperbola, as the ellipse's.
    if (!legacy_topology() && curve == c3)
    {
      bool   one = BRepAdaptor_Curve(chain[0]).GetType() == GeomAbs_Hyperbola;
      double len = 0;
      for (size_t k = 0; k < chain.size() && one; ++k)
      {
        one = one_hyperbola(chain[0], chain[k]);
        len += GCPnts_AbscissaPoint::Length(BRepAdaptor_Curve(chain[k]));
      }
      if (one)
      {
        gp_Hypr           h = BRepAdaptor_Curve(chain[0]).Hyperbola();
        BRepAdaptor_Curve c0(TopoDS::Edge(chain.front().Oriented(TopAbs_FORWARD)));
        gp_Pnt            q;
        gp_Vec            d;
        const bool        fwd = chain.front().Orientation() != TopAbs_REVERSED;
        c0.D1(fwd ? c0.FirstParameter() : c0.LastParameter(), q, d);
        if (!fwd)
          d.Reverse();
        const gp_Pnt Pv = BRep_Tool::Pnt(vs), Pl = BRep_Tool::Pnt(vl);
        gp_Pnt       hq;
        gp_Vec       hd;
        ElCLib::D1(ElCLib::Parameter(h, Pv), h, hq, hd);
        if (hd.Dot(d) < 0)
          h = gp_Hypr(gp_Ax2(h.Location(), h.Axis().Direction().Reversed(), h.XAxis().Direction()), h.MajorRadius(), h.MinorRadius());
        const double                  a = ElCLib::Parameter(h, Pv), b = ElCLib::Parameter(h, Pl);
        const occ::handle<Geom_Curve> ch   = new Geom_Hyperbola(h);
        const double                  hair = 1e-4 * len + tol;
        occ::handle<Geom2d_Curve>     pc[2];
        if (b > a && onto_faces(ch, a, b, hair, pc))
        {
          curve     = ch;
          on[0]     = pc[0];
          on[1]     = pc[1];
          p0        = a;
          p1        = b;
          fit       = true;
          fit_limit = hair;
        }
      }
    }
    TopoDS_Edge E;
    B.MakeEdge(E, curve, tol);
    B.Add(E, vs.Oriented(TopAbs_FORWARD));
    B.Add(E, vl.Oriented(TopAbs_REVERSED));
    B.Range(E, p0, p1);
    for (int k = 0; k < 2; ++k)
    {
      B.UpdateEdge(E, on[k], F[k], tol);
      B.Range(E, F[k], p0, p1);
    }
    if (!ok)
      continue;
    B.SameRange(E, true);
    B.SameParameter(E, true);
    if (fit)
    {
      B.SameParameter(E, false);
      BRepLib::SameParameter(E, tol);
      if (BRep_Tool::Tolerance(E) > fit_limit)
        continue;
    }
    rs->Replace(chain.front().Oriented(TopAbs_FORWARD), chain.front().Orientation() == TopAbs_REVERSED ? TopoDS::Edge(E.Reversed()) : E);
    for (size_t k = 1; k < chain.size(); ++k)
      rs->Remove(chain[k].Oriented(TopAbs_FORWARD));
    made.emplace_back(chain, E);
  }
  if (made.empty())
    return s;
  const TopoDS_Shape out = rs->Apply(s);
  std::vector<TopoDS_Shape> joined;
  for (const auto& m : made)
    joined.push_back(m.second);
  // (A joint's vertex is the two pieces' alone: only the faces along the joined edges change.)
  if (out.IsNull() || !valid_around(out, joined))
    return s;
  if (hist.IsNull())
    hist = new BRepTools_History();
  HHist h = rs->History();
  if (h.IsNull())
    h = new BRepTools_History();
  for (const auto& [chain, E] : made)
    for (size_t k = 1; k < chain.size(); ++k)
      h->AddModified(chain[k].Oriented(TopAbs_FORWARD), E);
  hist->Merge(h);
  return out;
}

// `out`'s solids in the order of the input's they came from (by their faces, through `hist`): a unify mustn't reorder
// a Boolean's pieces, later features name them by place (qa MIRROR-PIECE-ORDER-CHANGE: Mirror 3's five pieces another
// way round once a unify that merged only edges was kept). `out` when it has fewer than two solids or keeps the order.
TopoDS_Shape keep_solid_order(const TopoDS_Shape& in, const TopoDS_Shape& out, const HHist& hist)
{
  std::vector<TopoDS_Shape> solids;
  for (TopExp_Explorer x(out, TopAbs_SOLID); x.More(); x.Next())
    solids.push_back(x.Current());
  if (solids.size() < 2 || out.ShapeType() != TopAbs_COMPOUND)
    return out;
  // Each result face: the first input solid one of its sources is in.
  NCollection_DataMap<TopoDS_Shape, int, TopTools_ShapeMapHasher> rank;
  int                                                            k = 0;
  for (TopExp_Explorer x(in, TopAbs_SOLID); x.More(); x.Next(), ++k)
    for (TopExp_Explorer f(x.Current(), TopAbs_FACE); f.More(); f.Next())
    {
      ShapeList imgs;
      if (!hist.IsNull() && hist->IsRemoved(f.Current()))
        continue;
      if (!hist.IsNull())
        imgs = hist->Modified(f.Current());
      if (imgs.IsEmpty())
        imgs.Append(f.Current());
      for (ShapeList::Iterator it(imgs); it.More(); it.Next())
        if (!rank.IsBound(it.Value()))
          rank.Bind(it.Value(), k);
    }
  std::vector<std::pair<int, size_t>> order;
  for (size_t i = 0; i < solids.size(); ++i)
  {
    int r = std::numeric_limits<int>::max();
    for (TopExp_Explorer f(solids[i], TopAbs_FACE); f.More(); f.Next())
      if (const int* x = rank.Seek(f.Current()))
        r = std::min(r, *x);
    order.emplace_back(r, i);
  }
  std::stable_sort(order.begin(), order.end());
  bool same = true;
  for (size_t i = 0; i < order.size(); ++i)
    same = same && order[i].second == i;
  if (same)
    return out;
  // (Only the solids' order: anything else in the compound after them.)
  TopoDS_Compound c;
  BRep_Builder    B;
  B.MakeCompound(c);
  for (const auto& [r, i] : order)
    B.Add(c, solids[i]);
  for (TopoDS_Iterator it(out); it.More(); it.Next())
    if (it.Value().ShapeType() != TopAbs_SOLID && it.Value().ShapeType() != TopAbs_COMPSOLID)
      B.Add(c, it.Value());
  return c;
}

namespace {
// Pairs of faces still meeting across an edge (not a seam) on one cylinder or cone: USD's result depends on the faces'
// order. `all`: every pair, else the first.
std::vector<std::pair<TopoDS_Shape, TopoDS_Shape>> faces_apart(const TopoDS_Shape& s, bool all)
{
  std::vector<std::pair<TopoDS_Shape, TopoDS_Shape>> out;
  // (Cones too: a valve's conical seat cut in two by a tool, its pieces left apart by OCCT's unify in our faces'
  // order where OCCT's own result's merged.)
  ShapeIMap faces;
  TopExp::MapShapes(s, TopAbs_FACE, faces);
  std::vector<std::optional<gp_Cylinder>> cyl(faces.Extent() + 1);
  std::vector<std::optional<gp_Cone>>     cone(faces.Extent() + 1);
  bool                                    any = false;
  for (int i = 1; i <= faces.Extent(); ++i)
  {
    BRepAdaptor_Surface a(TopoDS::Face(faces(i)), false);
    if (a.GetType() == GeomAbs_Cylinder)
    {
      cyl[i] = a.Cylinder();
      any    = true;
    }
    else if (a.GetType() == GeomAbs_Cone)
    {
      cone[i] = a.Cone();
      any     = true;
    }
  }
  if (!any)
    return out;
  ShapeAncMap ef;
  TopExp::MapShapesAndUniqueAncestors(s, TopAbs_EDGE, TopAbs_FACE, ef);
  for (int i = 1; i <= ef.Extent(); ++i)
  {
    const auto& fs = ef(i);
    if (fs.Extent() != 2)
      continue;
    const int  a = faces.FindIndex(fs.First()), b = faces.FindIndex(fs.Last());
    if (cyl[a] && cyl[b])
    {
      const gp_Lin la(cyl[a]->Axis()), lb(cyl[b]->Axis());
      const double tol = 1e-9 * std::max(1.0, cyl[a]->Radius());
      if (std::abs(cyl[a]->Radius() - cyl[b]->Radius()) <= tol && la.Direction().IsParallel(lb.Direction(), 1e-9) && la.Distance(lb.Location()) <= tol)
      {
        out.emplace_back(fs.First(), fs.Last());
        if (!all)
          return out;
        continue;
      }
    }
    if (cone[a] && cone[b])
    {
      const double tol = 1e-9 * std::max(1.0, cone[a]->RefRadius());
      if (std::abs(cone[a]->SemiAngle() - cone[b]->SemiAngle()) <= 1e-12 && cone[a]->Apex().Distance(cone[b]->Apex()) <= tol &&
          cone[a]->Axis().Direction().IsParallel(cone[b]->Axis().Direction(), 1e-9))
      {
        out.emplace_back(fs.First(), fs.Last());
        if (!all)
          return out;
      }
    }
  }
  return out;
}

// Two faces of one cylinder or cone meeting only along straight lines of it (along the axis, through a cone's apex)
// whose turns about the axis add up past a full one: joined they'd wrap more than once, which no face can.
bool wraps_past_a_turn(const TopoDS_Face& a, const TopoDS_Face& b)
{
  BRepAdaptor_Surface sa(a, false);
  if (sa.GetType() != GeomAbs_Cylinder && sa.GetType() != GeomAbs_Cone)
    return false;
  const gp_Ax1 axis = sa.GetType() == GeomAbs_Cylinder ? sa.Cylinder().Axis() : sa.Cone().Axis();
  int shared = 0;
  for (TopExp_Explorer x(a, TopAbs_EDGE); x.More(); x.Next())
  {
    bool both = false;
    for (TopExp_Explorer y(b, TopAbs_EDGE); y.More() && !both; y.Next())
      both = x.Current().IsSame(y.Current());
    if (!both)
      continue;
    ++shared;
    BRepAdaptor_Curve c(TopoDS::Edge(x.Current()));
    if (c.GetType() != GeomAbs_Line)
      return false;
    const gp_Lin l = c.Line();
    if (sa.GetType() == GeomAbs_Cylinder ? !l.Direction().IsParallel(axis.Direction(), 1e-9) : l.Distance(sa.Cone().Apex()) > 1e-9 * std::max(1.0, sa.Cone().RefRadius()))
      return false;
  }
  if (shared == 0)
    return false;
  double u0, u1, v0, v1, w0, w1, z0, z1;
  BRepTools::UVBounds(a, u0, u1, v0, v1);
  BRepTools::UVBounds(b, w0, w1, z0, z1);
  // (Exactly a full turn may still merge: c2-valve-config's conical seat, a 3/4 and a 1/4 turn, closes with a seam.)
  return (u1 - u0) + (w1 - w0) > 2 * M_PI + 1e-9;
}

// Two faces of one cylinder or cone on frames of opposite hands (a bore's two faces meeting along circles, one
// reversed on a right-handed frame, one on a left-handed: c2-impeller-loft's Remove Bohrung Ansaugflansch, 3 tries,
// 330 ms): USD merges neither way round, whatever the order.
bool frames_differ(const TopoDS_Face& a, const TopoDS_Face& b)
{
  auto direct = [](const TopoDS_Face& f) {
    BRepAdaptor_Surface s(f, false);
    return s.GetType() == GeomAbs_Cylinder ? s.Cylinder().Direct() : s.GetType() == GeomAbs_Cone ? s.Cone().Direct() : true;
  };
  return direct(a) != direct(b);
}

bool cylinder_faces_apart(const TopoDS_Shape& s)
{
  return !faces_apart(s, false).empty();
}

// Pairs of faces the reordered unify left apart in every order it tried (unify_in): a later result whose apart pairs
// are all such gets no tries, which would merge nothing there (c2-housing-draft: 3 tries, 110 ms, on each Boolean of
// its part). Known by their faces' boxes and areas, since the faces come back rebuilt on every Boolean; bounded.
struct StuckPairs
{
  using Key = std::array<double, 14>;
  std::mutex      lock;
  std::deque<Key> keys;
  static constexpr size_t cap = 512;
  static std::array<double, 7> face_key(const TopoDS_Shape& f)
  {
    Bnd_Box b;
    BRepBndLib::Add(f, b, false);
    GProp_GProps g;
    BRepGProp::SurfaceProperties(f, g);
    double x0 = 0, y0 = 0, z0 = 0, x1 = 0, y1 = 0, z1 = 0;
    if (!b.IsVoid())
      b.Get(x0, y0, z0, x1, y1, z1);
    return {x0, y0, z0, x1, y1, z1, g.Mass()};
  }
  static Key key(const std::pair<TopoDS_Shape, TopoDS_Shape>& p)
  {
    std::array<double, 7> a = face_key(p.first), b = face_key(p.second);
    if (b < a)
      std::swap(a, b);
    Key k;
    std::copy(a.begin(), a.end(), k.begin());
    std::copy(b.begin(), b.end(), k.begin() + 7);
    return k;
  }
  static bool same(const Key& a, const Key& b)
  {
    for (size_t i = 0; i < a.size(); ++i)
      if (std::abs(a[i] - b[i]) > 1e-9 * (1e-3 + std::abs(a[i])))
        return false;
    return true;
  }
  bool known(const Key& k) const
  {
    return std::any_of(keys.begin(), keys.end(), [&](const Key& q) { return same(q, k); });
  }
  bool all_known(const std::vector<std::pair<TopoDS_Shape, TopoDS_Shape>>& ps)
  {
    std::vector<Key> ks;
    for (const auto& p : ps)
      ks.push_back(key(p));
    const std::lock_guard<std::mutex> g(lock);
    return !ks.empty() && std::all_of(ks.begin(), ks.end(), [&](const Key& k) { return known(k); });
  }
  void add(const std::vector<std::pair<TopoDS_Shape, TopoDS_Shape>>& ps)
  {
    std::vector<Key> ks;
    for (const auto& p : ps)
      ks.push_back(key(p));
    const std::lock_guard<std::mutex> g(lock);
    for (const Key& k : ks)
      if (!known(k))
      {
        keys.push_back(k);
        if (keys.size() > cap)
          keys.pop_front();
      }
  }
};
StuckPairs& stuck_pairs()
{
  static StuckPairs s;
  return s;
}

// The shape with each shell's faces in another order (`k` 1: reversed; 2, 3: the reversed and the plain order
// turned by half), the same faces; null where it isn't solids.
TopoDS_Shape faces_reordered(const TopoDS_Shape& s0, int k)
{
  BRep_Builder bb;
  auto         solid = [&](const TopoDS_Solid& so) {
    TopoDS_Solid out;
    bb.MakeSolid(out);
    for (TopoDS_Iterator it(so, false, false); it.More(); it.Next())
    {
      if (it.Value().ShapeType() != TopAbs_SHELL)
        return TopoDS_Solid();
      std::vector<TopoDS_Shape> fs;
      for (TopoDS_Iterator f(it.Value(), false, false); f.More(); f.Next())
        fs.push_back(f.Value());
      if (k == 1 || k == 2)
        std::reverse(fs.begin(), fs.end());
      if (k >= 2)
        std::rotate(fs.begin(), fs.begin() + fs.size() / 2, fs.end());
      TopoDS_Shell sh;
      bb.MakeShell(sh);
      for (const TopoDS_Shape& f : fs)
        bb.Add(sh, f);
      sh.Closed(it.Value().Closed());
      sh.Orientation(it.Value().Orientation());
      bb.Add(out, sh);
    }
    out.Orientation(so.Orientation());
    return out;
  };
  if (s0.ShapeType() == TopAbs_SOLID)
    return solid(TopoDS::Solid(s0));
  if (s0.ShapeType() != TopAbs_COMPOUND)
    return TopoDS_Shape();
  TopoDS_Compound c;
  bb.MakeCompound(c);
  for (TopoDS_Iterator it(s0, false, false); it.More(); it.Next())
  {
    if (it.Value().ShapeType() != TopAbs_SOLID)
      return TopoDS_Shape();
    const TopoDS_Solid so = solid(TopoDS::Solid(it.Value()));
    if (so.IsNull())
      return TopoDS_Shape();
    bb.Add(c, so);
  }
  return c;
}

int face_count(const TopoDS_Shape& s)
{
  ShapeIMap m;
  TopExp::MapShapes(s, TopAbs_FACE, m);
  return m.Extent();
}
} // namespace

TopoDS_Shape unify_in(const TopoDS_Shape& s0, HHist& hist, const UnifyScope* sc, bool* clean)
{
  if (legacy_topology())
    return unify_faces_in(s0, hist, sc, clean);
  // (Faces on one cylinder USD left apart: again with the faces in other orders (a part mirrored over a hole on the
  // mirror plane: its wall left in 4 pieces in 20 of the 24 orders of the half's faces, RUST-MIRROR-SPLIT-FACES), the
  // fewest faces kept where valid and of the same volume; each try with the history as it came.)
  auto copy = [](const HHist& h) {
    HHist c;
    if (!h.IsNull())
    {
      c = new BRepTools_History();
      c->Merge(h);
    }
    return c;
  };
  const bool   may    = cylinder_faces_apart(s0);
  const HHist  before = may ? copy(hist) : HHist();
  t_usd_order_moot    = false;
  TopoDS_Shape r      = unify_seams_in(s0, hist, sc, clean);
  // (Where USD's merge was rejected the same in every start, other orders give the same: c2-housing-draft's Bohrung 1
  // and Rotieren 1, three futile tries each, 50-90 ms.)
  const bool order_moot = t_usd_order_moot;
  // (Not for an invalid input (c2-sm-louver's fuse): a reordered try is kept only valid, and it gives none, after
  // three more passes.)
  std::vector<std::pair<TopoDS_Shape, TopoDS_Shape>> apart = may && !r.IsSame(s0) ? faces_apart(r, true) : std::vector<std::pair<TopoDS_Shape, TopoDS_Shape>>();
  // (Not the pairs no order can merge: two faces meeting only along lines of their surface, whose turns about the axis
  // add up past a full one: c2-helical-sweep's thread strips, a turn each, 77 ms of retries; two on frames of opposite hands.)
  // (NOSHAPE_UNIFY_RETRY_ALL=1: every pair retried, as before, to compare.)
  static const bool retry_all = std::getenv("NOSHAPE_UNIFY_RETRY_ALL") != nullptr;
  if (!retry_all)
    apart.erase(std::remove_if(apart.begin(), apart.end(), [](const std::pair<TopoDS_Shape, TopoDS_Shape>& p) { return wraps_past_a_turn(TopoDS::Face(p.first), TopoDS::Face(p.second)) || frames_differ(TopoDS::Face(p.first), TopoDS::Face(p.second)); }), apart.end());
  if (!apart.empty() && order_moot)
    stuck_pairs().add(apart);
  else if (!apart.empty() && !stuck_pairs().all_known(apart) && BRepCheck_Analyzer(s0).IsValid())
  {
    const KernelTimer timer("unify.reordered");
    // (The volumes only for a try with fewer faces: c2-valve-config's Extrude 2, its tries' integrals of the body's
    // revolved B-spline faces were most of the unify.)
    std::optional<double> v0;
    auto volume = [](const TopoDS_Shape& x) {
      GProp_GProps g;
      BRepGProp::VolumeProperties(x, g);
      return g.Mass();
    };
    for (int k = 1; k <= 3 && cylinder_faces_apart(r); ++k)
    {
      const TopoDS_Shape sk = faces_reordered(s0, k);
      if (sk.IsNull())
        break;
      HHist              hk = copy(before);
      bool               ck = false;
      const TopoDS_Shape rk = unify_seams_in(sk, hk, sc, clean != nullptr ? &ck : nullptr);
      // (A try that merges nothing ends them: no later order merged after one didn't, over the saved parity and
      // ticket documents 12-04; c2-valve-config's Extrude 2 and Circular pattern 1, three futile tries each.)
      if (face_count(rk) >= face_count(r))
        break;
      if (!v0)
        v0 = volume(r);
      if (std::abs(volume(rk) - *v0) <= 1e-9 * std::abs(*v0) && BRepCheck_Analyzer(rk).IsValid())
      {
        r    = rk;
        hist = hk;
        if (clean != nullptr)
          *clean = ck;
      }
    }
    // What no order merged.
    stuck_pairs().add(faces_apart(r, true));
  }
  return r.IsSame(s0) ? r : keep_solid_order(s0, r, hist);
}

TopoDS_Shape unify_seams_in(const TopoDS_Shape& s0, HHist& hist, const UnifyScope* sc, bool* clean)
{
  const TopoDS_Shape s = unify_faces_in(s0, hist, sc, clean);
  if (!TopExp_Explorer(s, TopAbs_SOLID).More())
    return s;
  TopoDS_Shape moved;
  {
    const KernelTimer timer("unify.seams");
    moved = move_seams_off_holes(s, hist);
  }
  // (Also where an earlier unify moved the seam: the pieces a later cut left.)
  const TopoDS_Shape joined = join_loop_pieces(moved, hist);
  if (clean != nullptr && !joined.IsSame(s))
    *clean = false;
  return joined;
}

TopoDS_Shape unify_faces_in(const TopoDS_Shape& s0, HHist& hist, const UnifyScope* sc, bool* clean)
{
  if (clean != nullptr)
    *clean = false;
  std::unique_ptr<KernelTimer> lap = std::make_unique<KernelTimer>("unify.candidates");
  if (!same_domain_candidates(s0, sc))
  {
    if (sc != nullptr)
      check_scoped_unify(s0, s0);
    if (clean != nullptr)
      *clean = true;
    return s0;
  }
  fail_if_cancelled();
  lap = std::make_unique<KernelTimer>("unify.merge_planar");
  UnifyScope         next;
  const TopoDS_Shape s = merge_planar(s0, hist, sc, &next);
  fail_if_cancelled();
  lap                  = std::make_unique<KernelTimer>("unify.candidates_again");
  // (Not again on the same shape: c2-hunting-knife's Fillet 8, 15 ms.)
  if (!(sc == nullptr && s.IsSame(s0)) && !same_domain_candidates(s, sc != nullptr ? &next : nullptr))
  {
    if (sc != nullptr)
      check_scoped_unify(s0, s);
    if (clean != nullptr)
      *clean = true;
    return s;
  }
  fail_if_cancelled();
  lap = std::make_unique<KernelTimer>("unify.bands");
  // (A failure inside it (OCCT's projection): the shape as it was; its history is merged only at its end.)
  TopoDS_Shape groups = s;
  try
  {
    groups = merge_cylinder_groups(s, hist, false);
  }
  catch (const Standard_Failure&)
  {
    groups = s;
  }
  const TopoDS_Shape s0b = merge_apex_cones(merge_cylinder_bands(groups, hist), hist);
  // The rest, on `s1` with its own history `hist`.
  auto rest = [&](const TopoDS_Shape& s1, HHist& hist) -> TopoDS_Shape {
    fail_if_cancelled();
    lap                   = std::make_unique<KernelTimer>("unify.usd");
    if (TopExp_Explorer(s1, TopAbs_SOLID).More() && round_candidates(s1, sc != nullptr ? &next : nullptr))
    {
      const TopoDS_Shape s2 = recut_arc_seams(usd_kept_volume(s1, hist), hist);
      fail_if_cancelled();
      lap                   = std::make_unique<KernelTimer>("unify.patches");
      const TopoDS_Shape s3 = merge_cylinder_patches(s2, hist);
      // Faces on one cylinder USD left apart (one frame, its result depending on the faces' order and wires' starts:
      // a Shell fuse's walls, 1b121fc3, a face more on ours than on OCCT's), merged as those whose frames differ.
      fail_if_cancelled();
      // (Its own history, merged only where its result is kept: valid, as USD's edges after it can leave it invalid
      // (a Shell's common with hyperbola edges, 14218a58: OCCT's result 42 faces valid, ours then 41 invalid).)
      TopoDS_Shape s4 = s3;
      TopoDS_Shape base;
      HHist        h4;
      try
      {
        s4 = merge_cylinder_groups(s3, h4, true, &base);
      }
      catch (const Standard_Failure&)
      {
        return s3;
      }
      if (s4.IsSame(s3))
        return s3;
      // (Their boundaries' pieces now between one face on each side: joined as USD joins edges.)
      ShapeUpgrade_UnifySameDomain u(s4, true, false, false);
      keep_marked_edges(u, s4);
      u.Build();
      carry_kept_marks(s4, u);
      fail_if_cancelled();
      // (On a valid input, its changed faces and its shells checked: the whole part's check was 144 ms of
      // c2-gamma-imported's unify.)
      if (!(t_unify_input_valid ? changed_faces_valid(base, u.Shape()) : valid_whole(u.Shape())))
        return s3;
      if (hist.IsNull())
        hist = new BRepTools_History();
      if (!h4.IsNull())
        hist->Merge(h4);
      if (!u.History().IsNull())
        hist->Merge(u.History());
      return u.Shape();
    }
    fail_if_cancelled();
    HHist                        own;
    const TopoDS_Shape           s1o = own_closed_surface_edges(s1, own);
    ShapeUpgrade_UnifySameDomain u(s1o, true, true, false);
    keep_marked_edges(u, s1o);
    u.Build();
    carry_kept_marks(s1o, u);
    fail_if_cancelled();
    if (!own.IsNull() || !u.History().IsNull())
    {
      if (hist.IsNull())
        hist = new BRepTools_History();
      if (!own.IsNull())
        hist->Merge(own);
      if (!u.History().IsNull())
        hist->Merge(u.History());
    }
    return u.Shape();
  };
  // Equal tori and spheres on one surface first, kept where the result is valid (a Shell's common, 14218a58: USD's
  // merge then left it invalid).
  HHist              hs;
  const TopoDS_Shape shared = share_equal_surfaces(share_mirrored_extrusions(s0b, hs), hs);
  if (!shared.IsSame(s0b))
  {
    HHist              ht;
    const TopoDS_Shape r = join_collinear_lines(rest(shared, ht), ht);
    if (BRepCheck_Analyzer(r).IsValid())
    {
      if (hist.IsNull())
        hist = new BRepTools_History();
      hist->Merge(hs);
      if (!ht.IsNull())
        hist->Merge(ht);
      return r;
    }
  }
  // (Also where the rest changed nothing: lines between faces merged before it.)
  return join_collinear_lines(rest(s0b, hist), hist);
}

} // namespace

namespace
{

double volume_of(const TopoDS_Shape& x)
{
  GProp_GProps g;
  BRepGProp::VolumeProperties(x, g);
  return std::abs(g.Mass());
}

// The union's volume is the sum of the inputs': they only touch.
// The cut of `tools` lying inside `args` and apart: the result's volume is theirs less the tools' (to a thousandth of
// the smallest tool: the integration's noise with B-spline faces is ~1e-5 of the part).
bool cut_volumes_add_up(const std::vector<TopoDS_Shape>& args, const std::vector<TopoDS_Shape>& tools, const TopoDS_Shape& result)
{
  double va = 0, vt = 0, smallest = std::numeric_limits<double>::infinity();
  for (const TopoDS_Shape& x : args)
    va += volume_of(x);
  for (const TopoDS_Shape& x : tools)
  {
    const double v = volume_of(x);
    vt += v;
    smallest = std::min(smallest, v);
  }
  return !tools.empty() && smallest > 0 && std::abs(volume_of(result) - (va - vt)) <= 1e-3 * smallest;
}

// Whether each tool's vertices, and points along its edges, are in or on one of `args`: OCCT's glued cut takes a
// tool's whole volume all the same when it pokes out of the part (a pattern's copy of a cut face past the part's
// side, seed 1703) or into a hole already there (a hole's copy overlapping it, seed 2100).
bool tools_within_args(const std::vector<TopoDS_Shape>& args, const std::vector<TopoDS_Shape>& tools)
{
  std::vector<Bnd_Box>                                     boxes(args.size());
  std::vector<std::unique_ptr<BRepClass3d_SolidClassifier>> in_a(args.size());
  for (size_t i = 0; i < args.size(); ++i)
  {
    BRepBndLib::Add(args[i], boxes[i]);
    boxes[i].Enlarge(Precision::Confusion());
  }
  const auto inside = [&](const gp_Pnt& p, double tol) {
    for (size_t i = 0; i < args.size(); ++i)
    {
      if (boxes[i].IsOut(p))
        continue;
      if (!in_a[i])
        in_a[i] = std::make_unique<BRepClass3d_SolidClassifier>(args[i]);
      in_a[i]->Perform(p, tol);
      if (in_a[i]->State() == TopAbs_IN || in_a[i]->State() == TopAbs_ON)
        return true;
    }
    return false;
  };
  for (const TopoDS_Shape& x : tools)
  {
    TopTools_IndexedMapOfShape vs, es;
    TopExp::MapShapes(x, TopAbs_VERTEX, vs);
    TopExp::MapShapes(x, TopAbs_EDGE, es);
    for (int k = 1; k <= vs.Extent(); ++k)
    {
      const TopoDS_Vertex& v = TopoDS::Vertex(vs(k));
      if (!inside(BRep_Tool::Pnt(v), std::max(BRep_Tool::Tolerance(v), Precision::Confusion())))
        return false;
    }
    for (int k = 1; k <= es.Extent(); ++k)
    {
      const TopoDS_Edge& e = TopoDS::Edge(es(k));
      if (BRep_Tool::Degenerated(e))
        continue;
      const BRepAdaptor_Curve c(e);
      const double            tol = std::max(BRep_Tool::Tolerance(e), Precision::Confusion());
      for (const double f : {0.125, 0.375, 0.625, 0.875})
        if (!inside(c.Value(c.FirstParameter() + f * (c.LastParameter() - c.FirstParameter())), tol))
          return false;
    }
  }
  return true;
}

// Whether the solids a glued fuse left apart don't touch: glue that merged nothing (tools overlapping each other,
// c2-rings-loft's chamfered tips) leaves them all apart, whose volumes add up all the same.
static bool apart_solids_dont_touch(const TopoDS_Shape& result)
{
  std::vector<TopoDS_Shape> solids;
  for (TopExp_Explorer e(result, TopAbs_SOLID); e.More(); e.Next())
    solids.push_back(e.Current());
  if (solids.size() < 2)
    return true;
  std::vector<Bnd_Box> boxes(solids.size());
  for (size_t i = 0; i < solids.size(); ++i)
  {
    BRepBndLib::Add(solids[i], boxes[i], false);
    boxes[i].Enlarge(Precision::Confusion());
  }
  for (size_t i = 0; i < solids.size(); ++i)
    for (size_t j = i + 1; j < solids.size(); ++j)
    {
      if (boxes[i].IsOut(boxes[j]))
        continue;
      BRepExtrema_DistShapeShape d(solids[i], solids[j]);
      if (!d.IsDone() || d.Value() <= Precision::Confusion())
        return false;
    }
  return true;
}

bool volumes_add_up(const std::vector<TopoDS_Shape>& inputs, const TopoDS_Shape& result)
{
  double sum = 0;
  for (const TopoDS_Shape& x : inputs)
    sum += volume_of(x);
  return std::abs(volume_of(result) - sum) <= 1e-7 * std::max(sum, 1e-12) && apart_solids_dont_touch(result);
}

void for_sub_shapes(const TopoDS_Shape& s, const std::function<void(const TopoDS_Shape&)>& f)
{
  for (TopAbs_ShapeEnum k : {TopAbs_FACE, TopAbs_EDGE, TopAbs_VERTEX})
  {
    ShapeIMap m;
    TopExp::MapShapes(s, k, m);
    for (int i = 1; i <= m.Extent(); ++i)
      f(m(i));
  }
}

// Fuse many tools that reach into the arguments (pattern instances through a
// part): each tool minus the arguments (small independent cuts, in
// parallel), then a glue fuse of what is left, which only touches the
// arguments. One fuse of all the tools at once is quadratic in their number
// (every tool's intersection walks the vertices all the others left on the
// shared faces: 50 s for 1000 ribs through a block, 4.5 s this way). False
// when it doesn't apply (a cut failed, the volumes don't add up).
bool fuse_trimmed(const std::vector<TopoDS_Shape>& a, const std::vector<TopoDS_Shape>& t, const BoolOpts& opts, TopoDS_Shape& out, HHist& hist)
{
  const int                                     n = (int)t.size();
  std::vector<TopoDS_Shape>                     trimmed((size_t)n);
  std::vector<std::unique_ptr<BRepAlgoAPI_Cut>> cuts((size_t)n);
  std::vector<char>                             failed((size_t)n, 0);
  const ShapeList                               args = to_list(a);
  const std::atomic<bool>*                      flag = t_cancel;
  OSD_Parallel::For(0, n, [&](int i) {
    if (cancelled(flag))
    {
      failed[(size_t)i] = 1;
      return;
    }
    auto                 c = std::make_unique<BRepAlgoAPI_Cut>();
    ShapeList one;
    one.Append(t[(size_t)i]);
    c->SetArguments(one);
    c->SetTools(args);
    c->SetRunParallel(false);
    c->SetNonDestructive(true);
    c->SetToFillHistory(true);
    c->Build();
    if (c->HasErrors() || !c->IsDone())
      failed[(size_t)i] = 1;
    else
      trimmed[(size_t)i] = c->Shape();
    cuts[(size_t)i] = std::move(c);
  });
  std::vector<TopoDS_Shape> rest;
  for (int i = 0; i < n; ++i)
  {
    if (failed[(size_t)i])
      return false;
    TopExp_Explorer e(trimmed[(size_t)i], TopAbs_SOLID);
    if (e.More())
      rest.push_back(trimmed[(size_t)i]);
  }
  if (rest.empty())
    return false;
  BRepAlgoAPI_Fuse f;
  f.SetArguments(args);
  f.SetTools(to_list(rest));
  BoolOpts glue = opts;
  glue.glue     = 1;
  apply_opts(f, glue);
  build_cancellable(f);
  if (f.HasErrors() || !f.IsDone() || !volumes_add_up(concat(a, rest), f.Shape()))
    return false;
  // History from the original inputs: the arguments as the fuse has them;
  // a tool's sub-shapes through its cut, then through the fuse.
  occ::handle<BRepTools_History> h2 = new BRepTools_History(to_list(concat(a, rest)), f);
  HHist                          h  = new BRepTools_History();
  auto through_fuse = [&](const TopoDS_Shape& s, const TopoDS_Shape& x, bool generated) {
    // Where `x` (a stage-1 image of `s`) ends up; false if the fuse removed it.
    bool kept = false;
    if (!h2->IsRemoved(x))
    {
      const ShapeList& m = h2->Modified(x);
      if (m.IsEmpty())
      {
        kept = true;
        if (!x.IsSame(s))
          generated ? h->AddGenerated(s, x) : h->AddModified(s, x);
      }
      for (ShapeList::Iterator it(m); it.More(); it.Next())
      {
        kept = true;
        generated ? h->AddGenerated(s, it.Value()) : h->AddModified(s, it.Value());
      }
    }
    for (ShapeList::Iterator it(h2->Generated(x)); it.More(); it.Next())
      h->AddGenerated(s, it.Value());
    return kept;
  };
  for (const TopoDS_Shape& x : a)
    for_sub_shapes(x, [&](const TopoDS_Shape& s) {
      if (h2->IsRemoved(s))
        h->Remove(s);
      for (ShapeList::Iterator it(h2->Modified(s)); it.More(); it.Next())
        h->AddModified(s, it.Value());
      for (ShapeList::Iterator it(h2->Generated(s)); it.More(); it.Next())
        h->AddGenerated(s, it.Value());
    });
  for (int i = 0; i < n; ++i)
  {
    BRepAlgoAPI_Cut& c = *cuts[(size_t)i];
    for_sub_shapes(t[(size_t)i], [&](const TopoDS_Shape& s) {
      if (c.IsDeleted(s))
      {
        h->Remove(s);
        return;
      }
      const ShapeList& m1   = c.Modified(s);
      bool                        kept = false;
      if (m1.IsEmpty())
        kept = through_fuse(s, s, false);
      for (ShapeList::Iterator it(m1); it.More(); it.Next())
        kept |= through_fuse(s, it.Value(), false);
      for (ShapeList::Iterator it(c.Generated(s)); it.More(); it.Next())
        through_fuse(s, it.Value(), true);
      if (!kept)
        h->Remove(s);
    });
  }
  out  = f.Shape();
  hist = h;
  return true;
}

// A pattern's checked glue with fewer instances than this reaching into the arguments: the plain fuse at once, not
// fuse_trimmed's (the plain fuse of so few isn't slow).
static constexpr size_t plain_fuse_tools = 16;

// fuse_trimmed with noshape's own Boolean throughout: each tool cut by the arguments, then the arguments fused with
// what is left of the tools (they only touch now). False (nothing done) where any of them declines. `srcs`: the
// arguments' and tools' shapes as the plain fuse had them (their bodies converted once: c2-impeller-loft's nine seats
// converted its part ten times, 0.4 s each), or none.
bool rust_fuse_trimmed(const std::vector<TopoDS_Shape>& a, const std::vector<TopoDS_Shape>& t, const std::vector<const OcShape*>& srcs, const BoolOpts& opts, TopoDS_Shape& out, HHist& hist)
{
  auto src = [&](size_t k) { return k < srcs.size() ? srcs[k] : nullptr; };
  const RustLenient lenient;
  const size_t n = t.size();
  std::vector<TopoDS_Shape> trimmed(n);
  std::vector<HHist>        cuts(n);
  // (In parallel, as fuse_trimmed's cuts: each thread's Boolean is its own.)
  std::vector<char>        failed(n, 0);
  // (Each failed cut's reason: a thread's own, said again on the caller's.)
  std::vector<std::string> whys(n);
  const std::atomic<bool>* flag = t_cancel;
  OSD_Parallel::For(0, static_cast<int>(n), [&](int i) {
    if (cancelled(flag))
    {
      failed[static_cast<size_t>(i)] = 1;
      return;
    }
    try
    {
      const RustLenient                     lenient_here;
      std::vector<TopoDS_Shape>             in{t[static_cast<size_t>(i)]};
      std::vector<const OcShape*>           rs{src(a.size() + static_cast<size_t>(i))};
      std::vector<std::unique_ptr<OcShape>> own;
      in.insert(in.end(), a.begin(), a.end());
      for (size_t k = 0; k < a.size(); ++k)
        rs.push_back(src(k));
      if (!rust_boolean(1, in, rs, own, trimmed[static_cast<size_t>(i)], cuts[static_cast<size_t>(i)], opts.fuzzy, false))
      {
        failed[static_cast<size_t>(i)] = 1;
        whys[static_cast<size_t>(i)]   = rust_last_decline();
      }
    }
    catch (...)
    {
      failed[static_cast<size_t>(i)] = 1;
      whys[static_cast<size_t>(i)]   = "a cut failed";
    }
  });
  fail_if_cancelled();
  for (size_t i = 0; i < n; ++i)
    if (failed[i])
    {
      rust_decline(whys[i].c_str());
      return false;
    }
  std::vector<TopoDS_Shape> rest;
  for (size_t i = 0; i < n; ++i)
    if (TopExp_Explorer e(trimmed[i], TopAbs_SOLID); e.More())
      rest.push_back(trimmed[i]);
  if (rest.empty())
    return false;
  TopoDS_Shape                          fused;
  HHist                                 h2;
  std::vector<const OcShape*>           rs;
  std::vector<std::unique_ptr<OcShape>> own;
  for (size_t k = 0; k < a.size(); ++k)
    rs.push_back(src(k));
  if (!rust_boolean(0, concat(a, rest), rs, own, fused, h2, opts.fuzzy, true) || !volumes_add_up(concat(a, rest), fused))
    return false;
  // History from the original inputs, as fuse_trimmed's: the arguments as the fuse has them; a tool's sub-shapes
  // through its cut, then through the fuse.
  HHist h    = new BRepTools_History();
  auto  thru = [&](const TopoDS_Shape& s, const TopoDS_Shape& x, bool generated) {
    bool kept = false;
    if (!h2->IsRemoved(x))
    {
      const ShapeList& m = h2->Modified(x);
      if (m.IsEmpty())
      {
        kept = true;
        if (!x.IsSame(s))
          generated ? h->AddGenerated(s, x) : h->AddModified(s, x);
      }
      for (ShapeList::Iterator it(m); it.More(); it.Next())
      {
        kept = true;
        generated ? h->AddGenerated(s, it.Value()) : h->AddModified(s, it.Value());
      }
    }
    for (ShapeList::Iterator it(h2->Generated(x)); it.More(); it.Next())
      h->AddGenerated(s, it.Value());
    return kept;
  };
  for (const TopoDS_Shape& x : a)
    for_sub_shapes(x, [&](const TopoDS_Shape& s) {
      if (h2->IsRemoved(s))
        h->Remove(s);
      for (ShapeList::Iterator it(h2->Modified(s)); it.More(); it.Next())
        h->AddModified(s, it.Value());
      for (ShapeList::Iterator it(h2->Generated(s)); it.More(); it.Next())
        h->AddGenerated(s, it.Value());
    });
  for (size_t i = 0; i < n; ++i)
  {
    const HHist& c = cuts[i];
    for_sub_shapes(t[i], [&](const TopoDS_Shape& s) {
      if (c->IsRemoved(s))
      {
        h->Remove(s);
        return;
      }
      const ShapeList& m1   = c->Modified(s);
      bool             kept = false;
      if (m1.IsEmpty())
        kept = thru(s, s, false);
      for (ShapeList::Iterator it(m1); it.More(); it.Next())
        kept |= thru(s, it.Value(), false);
      for (ShapeList::Iterator it(c->Generated(s)); it.More(); it.Next())
        thru(s, it.Value(), true);
      if (!kept)
        h->Remove(s);
    });
  }
  out  = fused;
  hist = h;
  return true;
}

// One stage of a staged boolean: where each sub-shape of its inputs went.
struct Stage
{
  HHist     hist;
  ShapeIMap inputs; // the stage's input sub-shapes (faces, edges, vertices)
};

Stage stage_of(const std::vector<TopoDS_Shape>& inputs, const HHist& h)
{
  Stage st;
  st.hist = h;
  for (const TopoDS_Shape& x : inputs)
    for_sub_shapes(x, [&](const TopoDS_Shape& s) { st.inputs.Add(s); });
  return st;
}

// History from the original inputs through stages run one after another;
// a sub-shape a stage didn't take as input passes it unchanged (a later
// stage's histories only know their own inputs: per-slab fuses).
HHist compose(const std::vector<TopoDS_Shape>& originals, const std::vector<std::vector<Stage>>& stages)
{
  HHist h = new BRepTools_History();
  for (const TopoDS_Shape& o : originals)
    for_sub_shapes(o, [&](const TopoDS_Shape& s) {
      // (shape, generated) images, stage by stage.
      std::vector<std::pair<TopoDS_Shape, bool>> cur{{s, false}};
      for (const std::vector<Stage>& level : stages)
      {
        std::vector<std::pair<TopoDS_Shape, bool>> next;
        for (const auto& [x, gen] : cur)
        {
          const Stage* st = nullptr;
          for (const Stage& c : level)
            if (c.inputs.Contains(x))
            {
              st = &c;
              break;
            }
          if (st == nullptr)
          {
            next.emplace_back(x, gen);
            continue;
          }
          if (!st->hist->IsRemoved(x))
          {
            const ShapeList& m = st->hist->Modified(x);
            if (m.IsEmpty())
              next.emplace_back(x, gen);
            for (ShapeList::Iterator it(m); it.More(); it.Next())
              next.emplace_back(it.Value(), gen);
          }
          for (ShapeList::Iterator it(st->hist->Generated(x)); it.More(); it.Next())
            next.emplace_back(it.Value(), true);
        }
        // Dedupe (a face split and merged again comes back once).
        cur.clear();
        for (const auto& n : next)
        {
          bool seen = false;
          for (const auto& c : cur)
            seen = seen || (c.first.IsSame(n.first) && c.second == n.second);
          if (!seen)
            cur.push_back(n);
        }
      }
      bool kept = false;
      for (const auto& [y, gen] : cur)
      {
        if (gen)
          h->AddGenerated(s, y);
        else
        {
          kept = true;
          if (!y.IsSame(s))
            h->AddModified(s, y);
        }
      }
      if (!kept)
        h->Remove(s);
    });
  return h;
}

// The union of `all` two at a time, a balanced tree of OCCT fuses, and its history from `all`. False when one fails.
bool fuse_tree(const std::vector<TopoDS_Shape>& all, const BoolOpts& opts, TopoDS_Shape& out, HHist& hist)
{
  std::vector<TopoDS_Shape>       level = all;
  std::vector<std::vector<Stage>> stages;
  const std::atomic<bool>*        flag = t_cancel;
  WorkBudget* const               work = t_work;
  while (level.size() > 1)
  {
    // (A level's pairs at once, each fuse on one thread, as the slab glue's (a third off cli-fillet2-segv's Shell 2
    // redo of 33 slabs, SPEED-FILLET2-SEGV-SLAB-PAIRS); a level of one pair in parallel within.)
    const size_t              np = level.size() / 2;
    std::vector<TopoDS_Shape> next(np);
    std::vector<Stage>        st(np);
    std::vector<char>         ok(np, 0);
    // Under a work bound the pairs' steps count towards it wherever they run, and the first pair failing stops the rest.
    std::atomic<uint64_t> steps{0};
    std::atomic<bool>     failed{false};
    const uint64_t        left      = work == nullptr || work->used >= work->limit ? 0 : work->limit - work->used;
    const auto            fuse_pair = [&](int j) {
      const std::vector<TopoDS_Shape> pair{level[2 * (size_t)j], level[2 * (size_t)j + 1]};
      WorkBudget                      share;
      share.limit  = left;
      share.shared = &steps;
      share.stop   = &failed;
      WorkBudget* const before = t_work;
      struct Back
      {
        WorkBudget* const before;
        ~Back() { t_work = before; }
      } back{before};
      if (work != nullptr && np > 1)
        t_work = &share;
      try
      {
        BRepAlgoAPI_Fuse f;
        f.SetArguments(to_list(std::vector<TopoDS_Shape>{pair[0]}));
        f.SetTools(to_list(std::vector<TopoDS_Shape>{pair[1]}));
        apply_opts(f, opts);
        if (np > 1)
          f.SetRunParallel(false);
        build_with(f, flag);
        if (cancelled(flag) || f.HasErrors() || !f.IsDone())
        {
          failed.store(true);
          return;
        }
        st[(size_t)j]   = stage_of(pair, new BRepTools_History(to_list(pair), f));
        next[(size_t)j] = f.Shape();
        ok[(size_t)j]   = 1;
      }
      catch (const Standard_Failure&)
      {
        failed.store(true);
      }
    };
    if (np > 1)
      OSD_Parallel::For(0, (int)np, fuse_pair);
    else
      fuse_pair(0);
    if (work != nullptr && np > 1)
    {
      work->used += steps.load();
      if (work->used > work->limit)
        work->hit = true;
    }
    if (cancelled(flag) || std::find(ok.begin(), ok.end(), 0) != ok.end())
      return false;
    if (level.size() % 2 == 1)
      next.push_back(level.back());
    stages.push_back(std::move(st));
    level = std::move(next);
  }
  out  = level[0];
  hist = compose(all, stages);
  return true;
}

// Whether some two of `tools` meet (their boxes) somewhere outside `target`'s box: big cutters of a pattern reaching
// past the part into each other (c2-valve-config's handles, 2 m long cones meeting below it). A cut by them all at once
// has their crossings out there to build; one at a time (rust_cut_one_by_one) has none.
bool tools_meet_outside(const TopoDS_Shape& target, const std::vector<TopoDS_Shape>& tools)
{
  Bnd_Box tb;
  BRepBndLib::Add(target, tb, false);
  if (tb.IsVoid())
    return false;
  std::vector<Bnd_Box> boxes(tools.size());
  for (size_t i = 0; i < tools.size(); ++i)
    BRepBndLib::Add(tools[i], boxes[i], false);
  double x0, y0, z0, x1, y1, z1;
  tb.Get(x0, y0, z0, x1, y1, z1);
  for (size_t i = 0; i < tools.size(); ++i)
    for (size_t j = i + 1; j < tools.size(); ++j)
    {
      if (boxes[i].IsVoid() || boxes[j].IsVoid() || boxes[i].IsOut(boxes[j]))
        continue;
      double a0, b0, c0, a1, b1, c1, d0, e0, f0, d1, e1, f1;
      boxes[i].Get(a0, b0, c0, a1, b1, c1);
      boxes[j].Get(d0, e0, f0, d1, e1, f1);
      const double lo[3] = {std::max(a0, d0), std::max(b0, e0), std::max(c0, f0)};
      const double hi[3] = {std::min(a1, d1), std::min(b1, e1), std::min(c1, f1)};
      if (lo[0] < x0 || lo[1] < y0 || lo[2] < z0 || hi[0] > x1 || hi[1] > y1 || hi[2] > z1)
        return true;
    }
  return false;
}

// A cut by several tools as one cut each with noshape's Boolean, one after another, where their pieces inside the
// target keep apart: each step taken by it, no step touching (removing or changing) a face, edge or vertex an earlier
// tool left, and each tool's faces left in the part (its walls) clear of the earlier ones' boxes. Then the result is
// the cut by them all at once, and the history (composed through the steps) is too. False (nothing done) otherwise.
bool rust_cut_one_by_one(const TopoDS_Shape& target, const std::vector<TopoDS_Shape>& tools, const BoolOpts& opts, TopoDS_Shape& out, HHist& hist)
{
  const RustLenient               lenient;
  TopoDS_Shape                    cur = target;
  std::vector<std::vector<Stage>> stages;
  std::vector<Bnd_Box>            walls;
  ShapeIMap                       left; // what the earlier tools left in the part: faces, their edges and vertices
  for (const TopoDS_Shape& tool : tools)
  {
    fail_if_cancelled();
    const std::vector<TopoDS_Shape>       in{cur, tool};
    std::vector<const OcShape*>           rs;
    std::vector<std::unique_ptr<OcShape>> own;
    TopoDS_Shape                          next;
    HHist                                 h;
    {
      std::optional<RustTargetChecked> checked;
      if (!stages.empty())
        checked.emplace();
      if (!rust_boolean(1, in, rs, own, next, h, opts.fuzzy, false))
        return false;
    }
    for (int k = 1; k <= left.Extent(); ++k)
      if (h->IsRemoved(left(k)) || !h->Modified(left(k)).IsEmpty())
        return rust_decline("tools meeting inside the target");
    // The tool's faces in the part: its walls.
    ShapeIMap mine;
    for (TopExp_Explorer f(tool, TopAbs_FACE); f.More(); f.Next())
    {
      if (h->IsRemoved(f.Current()))
        continue;
      const ShapeList& m = h->Modified(f.Current());
      if (m.IsEmpty())
        mine.Add(f.Current());
      for (ShapeList::Iterator it(m); it.More(); it.Next())
        mine.Add(it.Value());
    }
    Bnd_Box wall;
    for (int k = 1; k <= mine.Extent(); ++k)
    {
      BRepBndLib::Add(mine(k), wall, false);
      for (TopAbs_ShapeEnum t : {TopAbs_FACE, TopAbs_EDGE, TopAbs_VERTEX})
        for (TopExp_Explorer x(mine(k), t); x.More(); x.Next())
          left.Add(x.Current());
    }
    if (!wall.IsVoid())
    {
      wall.Enlarge(1e-6);
      for (const Bnd_Box& w : walls)
        if (!w.IsOut(wall))
          return rust_decline("tools meeting inside the target");
      walls.push_back(wall);
    }
    stages.push_back({stage_of(in, h)});
    cur = next;
  }
  std::vector<TopoDS_Shape> all{target};
  all.insert(all.end(), tools.begin(), tools.end());
  out  = cur;
  hist = compose(all, stages);
  // (compose has faces, edges and vertices: the solids through the steps too, from the one that takes each in, as
  // OCCT's cut by them all says: the target's Modified, a tool's Deleted.)
  auto solids = [&](const TopoDS_Shape& in, size_t from) {
    for (TopExp_Explorer x(in, TopAbs_SOLID); x.More(); x.Next())
    {
      std::vector<TopoDS_Shape> cur{x.Current()};
      for (size_t k = from; k < stages.size() && !cur.empty(); ++k)
      {
        std::vector<TopoDS_Shape> next;
        for (const TopoDS_Shape& y : cur)
        {
          const HHist& sh = stages[k][0].hist;
          if (sh->IsRemoved(y))
            continue;
          const ShapeList& m = sh->Modified(y);
          if (m.IsEmpty())
            next.push_back(y);
          for (ShapeList::Iterator it(m); it.More(); it.Next())
            next.push_back(it.Value());
        }
        cur = std::move(next);
      }
      if (cur.empty())
        hist->Remove(x.Current());
      for (const TopoDS_Shape& y : cur)
        if (!y.IsSame(x.Current()))
          hist->AddModified(x.Current(), y);
    }
  };
  solids(target, 0);
  for (size_t i = 0; i < tools.size(); ++i)
    solids(tools[i], i);
  return true;
}

// Solids that meet only on shared faces (the same TShape in both, as the
// splitter leaves the cuts between slabs) joined into one: their faces
// without the shared ones, one closed shell. Null when the parts aren't
// like that (an edge not used by exactly two faces, a part of several
// solids); then a glue fuse joins them.
TopoDS_Shape join_on_shared_faces(const std::vector<TopoDS_Shape>& parts, std::vector<TopoDS_Shape>& shared)
{
  ShapeIMap                 fm;
  std::vector<int>          count;
  std::vector<TopoDS_Shape> oriented;
  for (const TopoDS_Shape& p : parts)
  {
    int solids = 0;
    for (TopExp_Explorer e(p, TopAbs_SOLID); e.More(); e.Next())
      ++solids;
    if (solids != 1)
      return TopoDS_Shape();
    for (TopExp_Explorer e(p, TopAbs_FACE); e.More(); e.Next())
    {
      const int k = fm.Add(e.Current());
      if (k > (int)count.size())
      {
        count.push_back(0);
        oriented.push_back(e.Current());
      }
      if (++count[(size_t)k - 1] > 2)
        return TopoDS_Shape();
      if (count[(size_t)k - 1] == 2 && e.Current().Orientation() == oriented[(size_t)k - 1].Orientation())
        return TopoDS_Shape(); // a shared face must face opposite ways
    }
  }
  BRep_Builder B;
  TopoDS_Shell sh;
  B.MakeShell(sh);
  for (size_t k = 0; k < count.size(); ++k)
  {
    if (count[k] == 1)
      B.Add(sh, oriented[k]);
    else
      shared.push_back(oriented[k]);
  }
  // Closed: every edge used twice (a seam twice by its face).
  NCollection_IndexedDataMap<TopoDS_Shape, int, TopTools_ShapeMapHasher> uses;
  for (TopExp_Explorer f(sh, TopAbs_FACE); f.More(); f.Next())
    for (TopExp_Explorer e(f.Current(), TopAbs_EDGE); e.More(); e.Next())
    {
      const int i = uses.Add(e.Current(), 0);
      ++uses(i);
    }
  for (int i = 1; i <= uses.Extent(); ++i)
    if (uses(i) != 2 && !BRep_Tool::Degenerated(TopoDS::Edge(uses.FindKey(i))))
      return TopoDS_Shape();
  sh.Closed(true);
  TopoDS_Solid so;
  B.MakeSolid(so);
  B.Add(so, sh);
  return so;
}

// A glue fuse of many tools that only touch one target (pattern instances
// on a part), in slabs: the target cut by planes between groups of tools,
// each slab fused with its own tools (in parallel), the slabs glued back
// together and unified (the cuts vanish). One fuse of all the tools is
// superlinear: the target's long faces and edges collect every instance's
// intersections (1000 full-width fins on a block: 7.7 s and 3.6 s of unify;
// in 16 slabs 2.7 s). False when it doesn't apply: too few tools, no gaps
// between them, a step failing or the volumes not adding up.
bool fuse_slabs(const TopoDS_Shape& target, const std::vector<TopoDS_Shape>& t, const BoolOpts& opts, TopoDS_Shape& out, HHist& hist)
{
  const int n = (int)t.size();
  if (n < 128)
    return false;
  // The tools' boxes; the axis along which they leave the most gaps.
  std::vector<Bnd_Box> boxes((size_t)n);
  for (int i = 0; i < n; ++i)
  {
    BRepBndLib::Add(t[(size_t)i], boxes[(size_t)i], false);
    if (boxes[(size_t)i].IsVoid())
      return false;
  }
  Bnd_Box tb;
  BRepBndLib::Add(target, tb, false);
  if (tb.IsVoid())
    return false;
  auto lo = [&](int i, int ax) {
    double x[6];
    boxes[(size_t)i].Get(x[0], x[1], x[2], x[3], x[4], x[5]);
    return x[ax];
  };
  auto hi = [&](int i, int ax) {
    double x[6];
    boxes[(size_t)i].Get(x[0], x[1], x[2], x[3], x[4], x[5]);
    return x[3 + ax];
  };
  const double gap_tol = 1e-6 * std::sqrt(tb.SquareExtent());
  int                 best_axis = -1;
  std::vector<int>    best_order;
  std::vector<int>    best_cuts; // index in the order where a gap starts a new group
  for (int ax = 0; ax < 3; ++ax)
  {
    std::vector<int> order((size_t)n);
    for (int i = 0; i < n; ++i)
      order[(size_t)i] = i;
    std::sort(order.begin(), order.end(), [&](int p, int q) { return lo(p, ax) < lo(q, ax); });
    std::vector<int> cuts;
    double           reach = hi(order[0], ax);
    for (int k = 1; k < n; ++k)
    {
      if (lo(order[(size_t)k], ax) > reach + gap_tol)
        cuts.push_back(k);
      reach = std::max(reach, hi(order[(size_t)k], ax));
    }
    if (cuts.size() > best_cuts.size())
      best_axis = ax, best_order = order, best_cuts = cuts;
  }
  if (best_axis < 0 || best_cuts.empty())
    return false;
  // About 64 tools per slab, at most 32 slabs, cut at the gaps nearest to
  // equal counts.
  const int        slabs = std::min(32, std::max(2, (n + 63) / 64));
  std::vector<int> chosen;
  for (int s = 1; s < slabs; ++s)
  {
    const int want = s * n / slabs;
    auto      it   = std::lower_bound(best_cuts.begin(), best_cuts.end(), want);
    if (it == best_cuts.end())
      it = std::prev(it);
    if (it != best_cuts.begin() && std::abs(*std::prev(it) - want) < std::abs(*it - want))
      it = std::prev(it);
    if (chosen.empty() || *it > chosen.back())
      chosen.push_back(*it);
  }
  if (chosen.empty())
    return false;
  const int ax = best_axis;
  // The cut planes, halfway across each gap.
  gp_Dir dir(ax == 0 ? 1 : 0, ax == 1 ? 1 : 0, ax == 2 ? 1 : 0);
  std::vector<double> at;
  ShapeList           planes;
  const double        size = std::sqrt(tb.SquareExtent()) * 2 + 1;
  for (int c : chosen)
  {
    double reach = -1e300;
    for (int k = 0; k < c; ++k)
      reach = std::max(reach, hi(best_order[(size_t)k], ax));
    const double x = 0.5 * (reach + lo(best_order[(size_t)c], ax));
    at.push_back(x);
    gp_Pnt o(0, 0, 0);
    o.SetCoord(ax + 1, x);
    planes.Append(BRepBuilderAPI_MakeFace(gp_Pln(o, dir), -size, size, -size, size).Face());
  }
  const std::atomic<bool>* flag = t_cancel;
  BRepAlgoAPI_Splitter     sp;
  ShapeList                one;
  one.Append(target);
  sp.SetArguments(one);
  sp.SetTools(planes);
  sp.SetRunParallel(bop_parallel());
  sp.SetNonDestructive(true);
  build_with(sp, flag);
  if (sp.HasErrors() || !sp.IsDone() || cancelled(flag))
    return false;
  HHist h1 = new BRepTools_History(one, sp);
  // The target's pieces and the tools by slab.
  const int                              nslab = (int)at.size() + 1;
  auto                                   slab_of = [&](double x) { return (int)(std::upper_bound(at.begin(), at.end(), x) - at.begin()); };
  std::vector<std::vector<TopoDS_Shape>> pieces((size_t)nslab), tools((size_t)nslab);
  for (TopExp_Explorer e(sp.Shape(), TopAbs_SOLID); e.More(); e.Next())
  {
    Bnd_Box b;
    BRepBndLib::Add(e.Current(), b, false);
    double x[6];
    b.Get(x[0], x[1], x[2], x[3], x[4], x[5]);
    pieces[(size_t)slab_of(0.5 * (x[ax] + x[3 + ax]))].push_back(e.Current());
  }
  for (int i = 0; i < n; ++i)
    tools[(size_t)slab_of(0.5 * (lo(i, ax) + hi(i, ax)))].push_back(t[(size_t)i]);
  // Each slab with its tools: glue when they only touch, else trimmed.
  std::vector<TopoDS_Shape> res((size_t)nslab);
  std::vector<HHist>        hs((size_t)nslab);
  std::vector<char>         failed((size_t)nslab, 0);
  OSD_Parallel::For(0, nslab, [&](int k) {
    const auto& p = pieces[(size_t)k];
    const auto& q = tools[(size_t)k];
    if (cancelled(flag) || (p.empty() && q.empty()))
    {
      failed[(size_t)k] = !(p.empty() && q.empty());
      return;
    }
    if (p.empty() || q.empty())
    {
      // Nothing to fuse: the pieces (or free tools) as they are.
      res[(size_t)k] = compound_of(p.empty() ? q : p);
      hs[(size_t)k]  = new BRepTools_History();
      return;
    }
    BRepAlgoAPI_Fuse f;
    f.SetArguments(to_list(p));
    f.SetTools(to_list(q));
    f.SetGlue(BOPAlgo_GlueShift);
    f.SetUseOBB(opts.obb);
    f.SetRunParallel(false);
    f.SetNonDestructive(true);
    f.SetToFillHistory(true);
    build_with(f, flag);
    if (cancelled(flag))
    {
      failed[(size_t)k] = 1;
      return;
    }
    if (!f.HasErrors() && f.IsDone() && !cancelled(flag) && volumes_add_up(concat(p, q), f.Shape()))
    {
      res[(size_t)k] = f.Shape();
      hs[(size_t)k]  = new BRepTools_History(to_list(concat(p, q)), f);
      return;
    }
    TopoDS_Shape r;
    HHist        h;
    if (fuse_trimmed(p, q, opts, r, h))
    {
      res[(size_t)k] = r;
      hs[(size_t)k]  = h;
    }
    else
      failed[(size_t)k] = 1;
  });
  for (char f : failed)
    if (f)
      return false;
  if (cancelled(flag))
    return false;
  std::vector<Stage> level2;
  std::vector<TopoDS_Shape> parts;
  for (int k = 0; k < nslab; ++k)
  {
    if (res[(size_t)k].IsNull())
      continue;
    level2.push_back(stage_of(concat(pieces[(size_t)k], tools[(size_t)k]), hs[(size_t)k]));
    parts.push_back(res[(size_t)k]);
  }
  if (parts.size() < 2)
    return false;
  // The slabs back together: they share the cut faces. (An abort is
  // checked between these steps: each takes ~0.1 s on a 2000-face part.)
  std::vector<TopoDS_Shape> shared;
  const TopoDS_Shape        joined = join_on_shared_faces(parts, shared);
  if (cancelled(flag))
    return false;
  if (!joined.IsNull() && volumes_add_up(concat({target}, t), joined))
  {
    if (cancelled(flag))
      return false;
    HHist h3 = new BRepTools_History();
    for (const TopoDS_Shape& f : shared)
      h3->Remove(f);
    std::vector<std::vector<Stage>> stages;
    stages.push_back({stage_of({target}, h1)});
    stages.push_back(std::move(level2));
    stages.push_back({stage_of(shared, h3)});
    hist = compose(concat({target}, t), stages);
    if (cancelled(flag))
      return false;
    out = unify(joined, hist);
    return true;
  }
  BRepAlgoAPI_Fuse g;
  g.SetArguments(to_list({parts[0]}));
  g.SetTools(to_list(std::vector<TopoDS_Shape>(parts.begin() + 1, parts.end())));
  g.SetGlue(BOPAlgo_GlueShift);
  g.SetRunParallel(bop_parallel());
  g.SetNonDestructive(true);
  g.SetToFillHistory(true);
  build_cancellable(g);
  if (g.HasErrors() || !g.IsDone() || cancelled(flag) || !volumes_add_up(concat({target}, t), g.Shape()))
    return false;
  HHist h3 = new BRepTools_History(to_list(parts), g);
  std::vector<std::vector<Stage>> stages;
  stages.push_back({stage_of({target}, h1)});
  stages.push_back(std::move(level2));
  stages.push_back({stage_of(parts, h3)});
  hist = compose(concat({target}, t), stages);
  if (cancelled(flag))
    return false;
  // Without the cuts: unified (the caller's unify then finds nothing).
  out = unify(g.Shape(), hist);
  return true;
}

} // namespace

// Planes between groups of boxes for slab-wise work: along the axis where
// the boxes leave the most gaps, about `per_slab` boxes a slab (at most 32
// slabs), halfway across the gaps nearest to equal counts. False when the
// boxes leave no gap.
static bool slab_planes(const std::vector<Bnd_Box>& boxes, const Bnd_Box& whole, int per_slab, int& axis, std::vector<double>& at, ShapeList& planes)
{
  const int n = (int)boxes.size();
  auto      lo = [&](int i, int ax) {
    double x[6];
    boxes[(size_t)i].Get(x[0], x[1], x[2], x[3], x[4], x[5]);
    return x[ax];
  };
  auto hi = [&](int i, int ax) {
    double x[6];
    boxes[(size_t)i].Get(x[0], x[1], x[2], x[3], x[4], x[5]);
    return x[3 + ax];
  };
  int              best_axis = -1;
  std::vector<int> best_order, best_cuts;
  for (int ax = 0; ax < 3; ++ax)
  {
    std::vector<int> order((size_t)n);
    for (int i = 0; i < n; ++i)
      order[(size_t)i] = i;
    std::sort(order.begin(), order.end(), [&](int p, int q) { return lo(p, ax) < lo(q, ax); });
    std::vector<int> cuts;
    double           r = hi(order[0], ax);
    for (int k = 1; k < n; ++k)
    {
      if (lo(order[(size_t)k], ax) > r)
        cuts.push_back(k);
      r = std::max(r, hi(order[(size_t)k], ax));
    }
    if (cuts.size() > best_cuts.size())
      best_axis = ax, best_order = order, best_cuts = cuts;
  }
  if (best_axis < 0 || best_cuts.empty())
    return false;
  const int        slabs = std::min(32, std::max(2, (n + per_slab - 1) / per_slab));
  std::vector<int> chosen;
  for (int s = 1; s < slabs; ++s)
  {
    const int want = s * n / slabs;
    auto      it   = std::lower_bound(best_cuts.begin(), best_cuts.end(), want);
    if (it == best_cuts.end())
      it = std::prev(it);
    if (it != best_cuts.begin() && std::abs(*std::prev(it) - want) < std::abs(*it - want))
      it = std::prev(it);
    if (chosen.empty() || *it > chosen.back())
      chosen.push_back(*it);
  }
  axis = best_axis;
  gp_Dir       dir(axis == 0 ? 1 : 0, axis == 1 ? 1 : 0, axis == 2 ? 1 : 0);
  const double size = std::sqrt(whole.SquareExtent()) * 2 + 1;
  for (int c : chosen)
  {
    double r = -1e300;
    for (int k = 0; k < c; ++k)
      r = std::max(r, hi(best_order[(size_t)k], axis));
    const double x = 0.5 * (r + lo(best_order[(size_t)c], axis));
    at.push_back(x);
    gp_Pnt o(0, 0, 0);
    o.SetCoord(axis + 1, x);
    planes.Append(BRepBuilderAPI_MakeFace(gp_Pln(o, dir), -size, size, -size, size).Face());
  }
  return true;
}

// Fillets / chamfers of many edges far apart (400 hole rims of a plate) in
// slabs: the part cut by planes in the gaps between the edges' reach, each
// slab blended on its own (in parallel), the slabs joined on their shared
// cut faces and the cuts merged away. One OCCT blend of all the edges costs
// ~11 ms an edge on the plate (4.3 s for 400, Onshape 0.4 s): every edge's
// blend works against the whole of the long faces. False when it doesn't
// apply (few edges, no gaps, a slab failing); the caller then blends whole.
bool blend_in_slabs(const TopoDS_Shape& target, const std::vector<TopoDS_Edge>& edges, double reach, const SlabBlend& blend,
                    TopoDS_Shape& out, occ::handle<BRepTools_History>& hist)
{
  const int n = (int)edges.size();
  if (n < 48)
    return false;
  std::vector<Bnd_Box> boxes((size_t)n);
  for (int i = 0; i < n; ++i)
  {
    BRepBndLib::Add(edges[(size_t)i], boxes[(size_t)i], false);
    if (boxes[(size_t)i].IsVoid())
      return false;
    boxes[(size_t)i].Enlarge(reach);
  }
  Bnd_Box tb;
  BRepBndLib::Add(target, tb, false);
  if (tb.IsVoid())
    return false;
  int                 ax = 0;
  std::vector<double> at;
  ShapeList           planes;
  if (!slab_planes(boxes, tb, 24, ax, at, planes))
    return false;
  const std::atomic<bool>* flag = t_cancel;
  BRepAlgoAPI_Splitter     sp;
  ShapeList                one;
  one.Append(target);
  sp.SetArguments(one);
  sp.SetTools(planes);
  sp.SetRunParallel(bop_parallel());
  sp.SetNonDestructive(true);
  build_with(sp, flag);
  if (sp.HasErrors() || !sp.IsDone() || cancelled(flag))
    return false;
  HHist                     h1 = new BRepTools_History(one, sp);
  std::vector<TopoDS_Shape> pieces;
  for (TopExp_Explorer e(sp.Shape(), TopAbs_SOLID); e.More(); e.Next())
    pieces.push_back(e.Current());
  std::vector<ShapeIMap> piece_shapes(pieces.size());
  for (size_t k = 0; k < pieces.size(); ++k)
    for (TopAbs_ShapeEnum t : {TopAbs_FACE, TopAbs_EDGE, TopAbs_VERTEX})
      TopExp::MapShapes(pieces[k], t, piece_shapes[k]);
  // The image of a sub-shape of the part in piece k (null if none there).
  auto image_in = [&](size_t k, const TopoDS_Shape& x) {
    const ShapeList& m = h1->Modified(x);
    if (m.IsEmpty())
      return piece_shapes[k].Contains(x) ? x : TopoDS_Shape();
    for (ShapeList::Iterator it(m); it.More(); it.Next())
      if (piece_shapes[k].Contains(it.Value()))
        return it.Value();
    return TopoDS_Shape();
  };
  // Each edge to the piece holding it (whole: no plane crosses its reach).
  std::vector<std::vector<int>> mine(pieces.size());
  for (int i = 0; i < n; ++i)
  {
    if (h1->Modified(edges[(size_t)i]).Extent() > 1)
      return false;
    int owner = -1;
    for (size_t k = 0; k < pieces.size() && owner < 0; ++k)
      if (!image_in(k, edges[(size_t)i]).IsNull())
        owner = (int)k;
    if (owner < 0)
      return false;
    mine[(size_t)owner].push_back(i);
  }
  std::vector<TopoDS_Shape> res(pieces.size());
  std::vector<HHist>        hs(pieces.size());
  std::vector<char>         failed(pieces.size(), 0);
  OSD_Parallel::For(0, (int)pieces.size(), [&](int k) {
    if (cancelled(flag))
    {
      failed[(size_t)k] = 1;
      return;
    }
    if (mine[(size_t)k].empty())
    {
      res[(size_t)k] = pieces[(size_t)k];
      hs[(size_t)k]  = new BRepTools_History();
      return;
    }
    try
    {
      const auto image = [&](const TopoDS_Shape& x) { return image_in((size_t)k, x); };
      if (!blend(pieces[(size_t)k], mine[(size_t)k], image, res[(size_t)k], hs[(size_t)k]))
        failed[(size_t)k] = 1;
    }
    catch (...)
    {
      failed[(size_t)k] = 1;
    }
  });
  for (char f : failed)
    if (f)
      return false;
  std::vector<TopoDS_Shape> shared;
  const TopoDS_Shape        joined = join_on_shared_faces(res, shared);
  if (joined.IsNull())
    return false;
  std::vector<Stage> level2;
  for (size_t k = 0; k < pieces.size(); ++k)
    level2.push_back(stage_of({pieces[k]}, hs[k]));
  HHist h3 = new BRepTools_History();
  for (const TopoDS_Shape& f : shared)
    h3->Remove(f);
  std::vector<std::vector<Stage>> stages;
  stages.push_back({stage_of({target}, h1)});
  stages.push_back(std::move(level2));
  stages.push_back({stage_of(shared, h3)});
  HHist h = compose({target}, stages);
  if (cancelled(flag))
    return false;
  const TopoDS_Shape r = unify(joined, h);
  // The whole joined part (806 faces for 400 holes): checked in parallel.
  if (!BRepCheck_Analyzer(r, true, true).IsValid())
    return false;
  out  = r;
  hist = h;
  return true;
}

// A cut by many tools apart from each other (400 holes through a plate) in
// slabs: the target cut by planes in the gaps between the tools, each slab
// cut by its own tools in parallel, the slabs joined on their shared cut
// faces and unified. One cut of all the tools is superlinear: the target's
// long faces collect every tool's intersections (400 holes: 0.9 s, in 16
// slabs ~0.3 s). False when it doesn't apply.
static bool cut_slabs(const TopoDS_Shape& target, const std::vector<TopoDS_Shape>& t, const BoolOpts& opts, TopoDS_Shape& out, HHist& hist)
{
  const int n = (int)t.size();
  if (n < 64)
    return false;
  Bnd_Box tb;
  BRepBndLib::Add(target, tb, false);
  if (tb.IsVoid())
    return false;
  const double         gap = 1e-6 * std::sqrt(tb.SquareExtent());
  std::vector<Bnd_Box> boxes((size_t)n);
  for (int i = 0; i < n; ++i)
  {
    BRepBndLib::Add(t[(size_t)i], boxes[(size_t)i], false);
    if (boxes[(size_t)i].IsVoid())
      return false;
    boxes[(size_t)i].Enlarge(gap);
  }
  int                 ax = 0;
  std::vector<double> at;
  ShapeList           planes;
  if (!slab_planes(boxes, tb, 25, ax, at, planes))
    return false;
  const std::atomic<bool>*     flag = t_cancel;
  std::unique_ptr<KernelTimer> lap  = std::make_unique<KernelTimer>("slabs.split");
  BRepAlgoAPI_Splitter         sp;
  ShapeList                one;
  one.Append(target);
  sp.SetArguments(one);
  sp.SetTools(planes);
  sp.SetRunParallel(bop_parallel());
  sp.SetNonDestructive(true);
  build_with(sp, flag);
  if (sp.HasErrors() || !sp.IsDone() || cancelled(flag))
    return false;
  HHist      h1      = new BRepTools_History(one, sp);
  const int  nslab   = (int)at.size() + 1;
  auto       slab_of = [&](double x) { return (int)(std::upper_bound(at.begin(), at.end(), x) - at.begin()); };
  auto       mid     = [&](const Bnd_Box& b) {
    double x[6];
    b.Get(x[0], x[1], x[2], x[3], x[4], x[5]);
    return 0.5 * (x[ax] + x[3 + ax]);
  };
  std::vector<std::vector<TopoDS_Shape>> pieces((size_t)nslab), tools((size_t)nslab);
  for (TopExp_Explorer e(sp.Shape(), TopAbs_SOLID); e.More(); e.Next())
  {
    Bnd_Box b;
    BRepBndLib::Add(e.Current(), b, false);
    pieces[(size_t)slab_of(mid(b))].push_back(e.Current());
  }
  for (int i = 0; i < n; ++i)
    tools[(size_t)slab_of(mid(boxes[(size_t)i]))].push_back(t[(size_t)i]);
  std::vector<TopoDS_Shape> res((size_t)nslab);
  std::vector<HHist>        hs((size_t)nslab);
  std::vector<char>         failed((size_t)nslab, 0);
  lap = std::make_unique<KernelTimer>("slabs.cuts");
  OSD_Parallel::For(0, nslab, [&](int k) {
    const auto& p = pieces[(size_t)k];
    const auto& q = tools[(size_t)k];
    if (cancelled(flag))
    {
      failed[(size_t)k] = 1;
      return;
    }
    if (p.empty())
      return;
    if (q.empty())
    {
      res[(size_t)k] = compound_of(p);
      hs[(size_t)k]  = new BRepTools_History();
      return;
    }
    BRepAlgoAPI_Cut c;
    c.SetArguments(to_list(p));
    c.SetTools(to_list(q));
    c.SetUseOBB(opts.obb);
    c.SetRunParallel(false);
    c.SetNonDestructive(true);
    c.SetToFillHistory(true);
    build_with(c, flag);
    if (c.HasErrors() || !c.IsDone())
    {
      failed[(size_t)k] = 1;
      return;
    }
    // Checked here, a slab at a time in parallel: the whole part's check
    // (its faces with 400 hole loops) cost ~300 ms.
    if (!BRepCheck_Analyzer(c.Shape()).IsValid())
    {
      failed[(size_t)k] = 1;
      return;
    }
    res[(size_t)k] = c.Shape();
    hs[(size_t)k]  = new BRepTools_History(to_list(concat(p, q)), c);
  });
  for (char f : failed)
    if (f)
      return false;
  std::vector<Stage>        level2;
  std::vector<TopoDS_Shape> parts;
  for (int k = 0; k < nslab; ++k)
  {
    if (res[(size_t)k].IsNull())
      continue;
    level2.push_back(stage_of(concat(pieces[(size_t)k], tools[(size_t)k]), hs[(size_t)k]));
    parts.push_back(res[(size_t)k]);
  }
  std::vector<TopoDS_Shape> shared;
  lap                              = std::make_unique<KernelTimer>("slabs.join");
  const TopoDS_Shape        joined = parts.size() < 2 ? TopoDS_Shape() : join_on_shared_faces(parts, shared);
  if (joined.IsNull())
    return false;
  lap      = std::make_unique<KernelTimer>("slabs.history");
  HHist h3 = new BRepTools_History();
  for (const TopoDS_Shape& f : shared)
    h3->Remove(f);
  std::vector<std::vector<Stage>> stages;
  stages.push_back({stage_of({target}, h1)});
  stages.push_back(std::move(level2));
  stages.push_back({stage_of(shared, h3)});
  HHist h = compose(concat({target}, t), stages);
  if (cancelled(flag))
    return false;
  lap                  = std::make_unique<KernelTimer>("slabs.unify");
  const TopoDS_Shape r = unify(joined, h);
  lap                  = std::make_unique<KernelTimer>("slabs.check");
  // The slabs were checked; joined on their shared faces and unified, the
  // part must still be closed.
  int solids = 0;
  for (TopExp_Explorer e(r, TopAbs_SOLID); e.More(); e.Next())
    ++solids;
  if (solids != 1 || !closed_and_oriented(r))
    return false;
  out  = r;
  hist = h;
  return true;
}

// Holes straight through a plate (big-plate: 400 Extrude Remove circles):
// each tool a circle prism (a cylinder and two caps square to it) passing
// clean through two opposite planar faces of the target and touching nothing
// else, so the result is the target with each hole's circles as new inner
// loops of those two faces and the tool's cylinder between them as the
// hole's wall. Built directly (no boolean: OCCT's cut of 400 tools in slabs
// spent ~1.7 s of CPU). False when it doesn't apply; the caller cuts as usual.
static bool cut_through_holes(const TopoDS_Shape& target, const std::vector<TopoDS_Shape>& t, TopoDS_Shape& out, HHist& hist)
{
  auto no = [](int why) {
    if (std::getenv("NOSHAPE_BOOL_DEBUG"))
      std::fprintf(stderr, "through holes: no (%d)\n", why);
    return false;
  };
  if (t.size() < 2)
    return no(1);
  TopoDS_Shape solid;
  int          nsolid = 0;
  for (TopExp_Explorer e(target, TopAbs_SOLID); e.More(); e.Next(), ++nsolid)
    solid = e.Current();
  if (nsolid != 1)
    return no(2);
  TopoDS_Shape shell;
  int          nshell = 0;
  for (TopoDS_Iterator it(solid); it.More(); it.Next(), ++nshell)
    shell = it.Value();
  if (nshell != 1 || shell.ShapeType() != TopAbs_SHELL)
    return no(3);
  ShapeIMap faces;
  TopExp::MapShapes(solid, TopAbs_FACE, faces);
  Bnd_Box all;
  BRepBndLib::Add(solid, all, false);
  if (all.IsVoid())
    return no(4);
  const double tol = 1e-7 * std::max(1.0, std::sqrt(all.SquareExtent()));
  std::vector<Bnd_Box> fbox((size_t)faces.Extent());
  for (int i = 1; i <= faces.Extent(); ++i)
  {
    BRepBndLib::Add(faces(i), fbox[(size_t)i - 1], false);
    fbox[(size_t)i - 1].Enlarge(tol);
  }

  struct Hole
  {
    TopoDS_Face                             side;
    std::vector<TopoDS_Shape>               caps;
    occ::handle<Geom_CylindricalSurface>    cyl; // in world coordinates
    int                                     fa = 0, fb = 0; // target faces (indices) it passes through
    double                                  va = 0, vb = 0; // their positions on the cylinder's v
    TopoDS_Face                             wall;
    TopoDS_Edge                             ea, eb; // the wall's circles on fa, fb
  };
  std::vector<Hole> holes(t.size());
  gp_Dir            d;
  for (size_t k = 0; k < t.size(); ++k)
  {
    Hole& h = holes[k];
    int   nf = 0;
    for (TopExp_Explorer e(t[k], TopAbs_FACE); e.More(); e.Next(), ++nf)
    {
      const TopoDS_Face&  f = TopoDS::Face(e.Current());
      BRepAdaptor_Surface s(f, false);
      if (s.GetType() == GeomAbs_Cylinder && h.side.IsNull())
        h.side = f;
      else if (s.GetType() == GeomAbs_Plane)
        h.caps.push_back(f);
      else
        return no(5);
    }
    if (nf != 3 || h.side.IsNull() || h.caps.size() != 2)
      return no(6);
    double u0, u1, v0, v1;
    BRepTools::UVBounds(h.side, u0, u1, v0, v1);
    if (u1 - u0 < 2 * M_PI - 1e-9)
      return no(7);
    TopLoc_Location                      loc;
    occ::handle<Geom_CylindricalSurface> c = occ::down_cast<Geom_CylindricalSurface>(BRep_Tool::Surface(h.side, loc));
    if (c.IsNull())
      return no(8);
    h.cyl = loc.IsIdentity() ? c : occ::down_cast<Geom_CylindricalSurface>(c->Transformed(loc.Transformation()));
    const gp_Dir z = h.cyl->Position().Direction();
    if (k == 0)
      d = z;
    else if (!z.IsParallel(d, 1e-12))
      return no(9);
    for (const TopoDS_Shape& cap : h.caps)
      if (!BRepAdaptor_Surface(TopoDS::Face(cap), false).Plane().Axis().Direction().IsParallel(z, 1e-12))
        return no(10);
  }

  // The target's faces each hole meets: exactly two, planar, square to the
  // holes, the hole's caps beyond both; nothing else near it.
  NCollection_DataMap<int, std::vector<size_t>> on_face;
  for (size_t k = 0; k < holes.size(); ++k)
  {
    Hole&        h = holes[k];
    const gp_Ax3 ax = h.cyl->Position();
    const double r  = h.cyl->Radius();
    Bnd_Box      tb;
    BRepBndLib::Add(h.side, tb, false);
    tb.Enlarge(tol);
    std::vector<int> met;
    for (int i = 1; i <= faces.Extent(); ++i)
      if (!fbox[(size_t)i - 1].IsOut(tb))
        met.push_back(i);
    if (met.size() != 2)
      return no(11);
    double vs[2];
    for (int j = 0; j < 2; ++j)
    {
      BRepAdaptor_Surface s(TopoDS::Face(faces(met[(size_t)j])), false);
      if (s.GetType() != GeomAbs_Plane || !s.Plane().Axis().Direction().IsParallel(d, 1e-12))
        return no(12);
      vs[j] = gp_Vec(ax.Location(), s.Plane().Location()).Dot(gp_Vec(ax.Direction()));
    }
    if (std::abs(vs[0] - vs[1]) <= 10 * tol)
      return no(13);
    double cv[2];
    for (int j = 0; j < 2; ++j)
      cv[j] = gp_Vec(ax.Location(), BRepAdaptor_Surface(TopoDS::Face(h.caps[(size_t)j]), false).Plane().Location()).Dot(gp_Vec(ax.Direction()));
    const double lo = std::min(vs[0], vs[1]), hi = std::max(vs[0], vs[1]);
    // Caps on or beyond both faces (a sketch on the top face cut through all
    // starts on it).
    if (!(std::min(cv[0], cv[1]) < lo + 10 * tol && std::max(cv[0], cv[1]) > hi - 10 * tol))
      return no(14);
    h.fa = vs[0] < vs[1] ? met[0] : met[1];
    h.fb = vs[0] < vs[1] ? met[1] : met[0];
    h.va = lo;
    h.vb = hi;
    // The circles lie inside their faces, clear of the faces' edges.
    for (int j = 0; j < 2; ++j)
    {
      const int          fi = j == 0 ? h.fa : h.fb;
      const TopoDS_Face& f  = TopoDS::Face(faces(fi));
      const gp_Pnt       c  = ax.Location().Translated(gp_Vec(ax.Direction()) * (j == 0 ? lo : hi));
      Bnd_Box            cb;
      cb.Add(c);
      BRepClass_FaceClassifier fc(f, c, tol);
      if (fc.State() != TopAbs_IN)
        return no(15);
      for (TopExp_Explorer e(f, TopAbs_EDGE); e.More(); e.Next())
      {
        Bnd_Box eb;
        BRepBndLib::Add(e.Current(), eb, false);
        if (eb.Distance(cb) > r + 10 * tol)
          continue;
        BRepExtrema_DistShapeShape dist(BRepBuilderAPI_MakeVertex(c).Vertex(), e.Current());
        if (!dist.IsDone() || dist.Value() <= r + 10 * tol)
          return no(16);
      }
    }
    for (int fi : {h.fa, h.fb})
    {
      if (!on_face.IsBound(fi))
        on_face.Bind(fi, {});
      on_face.ChangeFind(fi).push_back(k);
    }
  }
  // Holes apart from each other.
  {
    std::vector<std::pair<double, size_t>> order;
    gp_Dir                                 x = gp_Ax2(gp_Pnt(0, 0, 0), d).XDirection();
    for (size_t k = 0; k < holes.size(); ++k)
      order.emplace_back(gp_Vec(holes[k].cyl->Location().XYZ()).Dot(gp_Vec(x)), k);
    std::sort(order.begin(), order.end());
    for (size_t i = 0; i < order.size(); ++i)
      for (size_t j = i + 1; j < order.size(); ++j)
      {
        const Hole& a = holes[order[i].second];
        const Hole& b = holes[order[j].second];
        if (order[j].first - order[i].first > a.cyl->Radius() + b.cyl->Radius() + 10 * tol)
          break;
        const double dd = gp_Lin(a.cyl->Axis()).Distance(b.cyl->Location());
        if (dd <= a.cyl->Radius() + b.cyl->Radius() + 10 * tol && (a.fa == b.fa || a.fb == b.fb || a.fa == b.fb || a.fb == b.fa))
          return no(17);
      }
  }

  // The walls: the tools' cylinders between the two faces, facing the axis.
  BRep_Builder B;
  for (Hole& h : holes)
  {
    BRepBuilderAPI_MakeFace mf(h.cyl, 0, 2 * M_PI, h.va, h.vb, tol);
    if (!mf.IsDone())
      return no(18);
    TopoDS_Face wall = mf.Face();
    for (TopExp_Explorer e(wall, TopAbs_EDGE); e.More(); e.Next())
    {
      const TopoDS_Edge& ed = TopoDS::Edge(e.Current());
      if (BRep_Tool::IsClosed(ed, wall))
        continue;
      BRepAdaptor_Curve c(ed);
      if (c.GetType() != GeomAbs_Circle)
        return no(19);
      const double v = gp_Vec(h.cyl->Location(), c.Circle().Location()).Dot(gp_Vec(h.cyl->Position().Direction()));
      (std::abs(v - h.va) < std::abs(v - h.vb) ? h.ea : h.eb) = ed;
    }
    if (h.ea.IsNull() || h.eb.IsNull())
      return no(20);
    // Outward from the material: towards the axis.
    BRepAdaptor_Surface s(wall);
    gp_Pnt              p;
    gp_Vec              du, dv;
    s.D1(0.5, 0.5 * (h.va + h.vb), p, du, dv);
    gp_Vec n = du.Crossed(dv);
    if (wall.Orientation() == TopAbs_REVERSED)
      n.Reverse();
    if (n.Dot(gp_Vec(gp_Lin(h.cyl->Axis()).Normal(p).Direction())) > 0)
      wall.Reverse();
    h.wall = wall;
  }

  // The two faces of each hole with its circles as inner loops.
  HHist                                                                   h = new BRepTools_History();
  NCollection_DataMap<TopoDS_Shape, TopoDS_Shape, TopTools_ShapeMapHasher> replaced;
  for (NCollection_DataMap<int, std::vector<size_t>>::Iterator it(on_face); it.More(); it.Next())
  {
    const TopoDS_Face& f   = TopoDS::Face(faces(it.Key()));
    const TopoDS_Face  fwd = TopoDS::Face(f.Oriented(TopAbs_FORWARD));
    TopoDS_Face        nfc = TopoDS::Face(fwd.EmptyCopied());
    for (TopoDS_Iterator w(fwd); w.More(); w.Next())
      B.Add(nfc, w.Value());
    for (size_t k : it.Value())
    {
      Hole&              ho = holes[k];
      const TopoDS_Edge& e  = it.Key() == ho.fa ? ho.ea : ho.eb;
      BRepLib::BuildPCurveForEdgeOnPlane(e, nfc);
      // The loop runs against the wall's use of the circle (one closed,
      // oriented shell), in the face's own (forward) terms.
      TopAbs_Orientation in_wall = TopAbs_FORWARD;
      for (TopExp_Explorer x(ho.wall, TopAbs_EDGE); x.More(); x.Next())
        if (x.Current().IsSame(e))
          in_wall = x.Current().Orientation();
      const TopAbs_Orientation against = TopAbs::Reverse(in_wall);
      TopoDS_Wire              w;
      B.MakeWire(w);
      B.Add(w, e.Oriented(f.Orientation() == TopAbs_REVERSED ? TopAbs::Reverse(against) : against));
      w.Closed(true);
      B.Add(nfc, w);
    }
    nfc.Orientation(f.Orientation());
    replaced.Bind(f, nfc);
    h->AddModified(f, nfc);
  }
  TopoDS_Shell ns;
  B.MakeShell(ns);
  for (TopoDS_Iterator it(shell); it.More(); it.Next())
  {
    const TopoDS_Shape* r = replaced.Seek(it.Value());
    B.Add(ns, r != nullptr ? r->Oriented(it.Value().Orientation()) : it.Value());
  }
  for (const Hole& ho : holes)
  {
    B.Add(ns, ho.wall);
    h->AddModified(ho.side, ho.wall);
    for (const TopoDS_Shape& cap : ho.caps)
      h->Remove(cap);
    h->AddGenerated(TopoDS::Face(faces(ho.fa)), ho.ea);
    h->AddGenerated(TopoDS::Face(faces(ho.fb)), ho.eb);
  }
  ns.Closed(true);
  TopoDS_Solid so;
  B.MakeSolid(so);
  B.Add(so, ns); // (the faces as the shell's iterator gives them: already in the solid's orientation)
  if (!closed_and_oriented(so))
    return no(21);
  out  = so;
  hist = h;
  return true;
}


// Two solids meeting on planar faces of one plane, in pairs whose outlines are the same edge for edge, each solid on
// its own side of the plane (a part split on a plane, its halves drafted about it and fused again: cf-part-draft's
// Part Draft 3, two 153-face halves on z 0, 1.9 s of OCCT's). The fuse is the two shells sewn along those outlines,
// without those faces. False when it doesn't apply; the caller fuses as usual.
static bool fuse_glued(const TopoDS_Shape& target, const TopoDS_Shape& tool, TopoDS_Shape& out, HHist& hist)
{
  auto only = [](const TopoDS_Shape& s, TopAbs_ShapeEnum k, TopoDS_Shape& one) {
    int n = 0;
    for (TopExp_Explorer e(s, k); e.More(); e.Next(), ++n)
      one = e.Current();
    return n == 1;
  };
  TopoDS_Shape sa, sb, sha, shb;
  if (!only(target, TopAbs_SOLID, sa) || !only(tool, TopAbs_SOLID, sb) || !only(sa, TopAbs_SHELL, sha) || !only(sb, TopAbs_SHELL, shb))
    return false;
  // (Not two that share a vertex already: OCCT keeps or rebuilds those as its own rules say.)
  {
    ShapeIMap va;
    TopExp::MapShapes(sa, TopAbs_VERTEX, va);
    for (TopExp_Explorer x(sb, TopAbs_VERTEX); x.More(); x.Next())
      if (va.Contains(x.Current()))
        return false;
  }
  // Each planar face's plane, its normal outward.
  struct Flat
  {
    TopoDS_Face face;
    gp_Pln      pln;
    gp_Dir      n;
  };
  auto flats = [](const TopoDS_Shape& s) {
    std::vector<Flat> v;
    for (TopExp_Explorer x(s, TopAbs_FACE); x.More(); x.Next())
    {
      const TopoDS_Face&  f = TopoDS::Face(x.Current());
      BRepAdaptor_Surface su(f, false);
      if (su.GetType() != GeomAbs_Plane)
        continue;
      const gp_Pln pl = su.Plane();
      gp_Dir       n  = pl.Axis().Direction();
      // (A mirrored plane's axes are left-handed: its surface's normal the other way (the mirrored half of
      // asm-isaac-ball's GearLab herringbone gear).)
      if ((f.Orientation() == TopAbs_REVERSED) == pl.Position().Direct())
        n.Reverse();
      v.push_back({f, pl, n});
    }
    return v;
  };
  const std::vector<Flat> fa = flats(sa), fb = flats(sb);
  double tol = 1e-7;
  for (const TopoDS_Shape* sh : {&sa, &sb})
    for (TopExp_Explorer x(*sh, TopAbs_EDGE); x.More(); x.Next())
      tol = std::max(tol, BRep_Tool::Tolerance(TopoDS::Edge(x.Current())));
  // The faces facing each other on one plane, in pairs with the same outline; no other planar face of either on it
  // (a herringbone gear's halves: the core's section and each tooth's end, asm-isaac-ball's Gear Lab).
  const Flat* p0 = nullptr;
  for (const Flat& x : fa)
    for (const Flat& y : fb)
      if (p0 == nullptr && x.n.Dot(y.n) < -1 + 1e-12 && x.pln.Distance(y.pln.Location()) <= tol)
        p0 = &x;
  if (p0 == nullptr)
    return false;
  const gp_Pln pl = p0->pln;
  const gp_Dir n  = p0->n;
  // (By its vertices: a herringbone's tooth end lies on it to 1.3e-8 m, its own plane 1e-5 rad off.)
  auto on = [&](const Flat& x) {
    if (!x.pln.Axis().Direction().IsParallel(pl.Axis().Direction(), 1e-3))
      return false;
    for (TopExp_Explorer v(x.face, TopAbs_VERTEX); v.More(); v.Next())
      if (pl.Distance(BRep_Tool::Pnt(TopoDS::Vertex(v.Current()))) > 2 * tol)
        return false;
    return true;
  };
  std::vector<const Flat*> ona, onb;
  for (const Flat& x : fa)
    if (on(x))
      ona.push_back(&x);
  for (const Flat& x : fb)
    if (on(x))
      onb.push_back(&x);
  if (ona.size() != onb.size() || std::any_of(ona.begin(), ona.end(), [&](const Flat* x) { return x->n.Dot(n) < 0; })
      || std::any_of(onb.begin(), onb.end(), [&](const Flat* x) { return x->n.Dot(n) > 0; }))
    return false;
  // The same outline: each of b's edges one of a's, by its ends and its middle.
  auto mid = [](const TopoDS_Edge& e) {
    BRepAdaptor_Curve c(e);
    return c.Value(0.5 * (c.FirstParameter() + c.LastParameter()));
  };
  auto same_outline = [&](const TopoDS_Face& fa_, const TopoDS_Face& fb_) {
    ShapeIMap ea, eb;
    TopExp::MapShapes(fa_, TopAbs_EDGE, ea);
    TopExp::MapShapes(fb_, TopAbs_EDGE, eb);
    if (ea.Extent() != eb.Extent() || ea.Extent() == 0)
      return false;
    std::vector<char> used((size_t)ea.Extent() + 1);
    for (int j = 1; j <= eb.Extent(); ++j)
    {
      const TopoDS_Edge& e  = TopoDS::Edge(eb(j));
      const gp_Pnt       b0 = BRep_Tool::Pnt(TopExp::FirstVertex(e)), b1 = BRep_Tool::Pnt(TopExp::LastVertex(e)), bm = mid(e);
      bool               found = false;
      for (int i = 1; i <= ea.Extent() && !found; ++i)
      {
        if (used[(size_t)i])
          continue;
        const TopoDS_Edge& d  = TopoDS::Edge(ea(i));
        const double       t  = 2 * tol;
        const gp_Pnt       a0 = BRep_Tool::Pnt(TopExp::FirstVertex(d)), a1 = BRep_Tool::Pnt(TopExp::LastVertex(d));
        if (((a0.Distance(b0) <= t && a1.Distance(b1) <= t) || (a0.Distance(b1) <= t && a1.Distance(b0) <= t)) && mid(d).Distance(bm) <= t)
          found = used[(size_t)i] = 1;
      }
      if (!found)
        return false;
    }
    return true;
  };
  // (Each of a's paired with the first of b's left whose box is its own and whose outline is the same.)
  std::vector<std::pair<const Flat*, const Flat*>> pairs;
  std::vector<char>                                taken(onb.size());
  for (const Flat* x : ona)
  {
    Bnd_Box bx;
    BRepBndLib::Add(x->face, bx, false);
    bx.Enlarge(2 * tol);
    const Flat* match = nullptr;
    for (size_t j = 0; j < onb.size() && match == nullptr; ++j)
    {
      if (taken[j])
        continue;
      Bnd_Box by;
      BRepBndLib::Add(onb[j]->face, by, false);
      if (bx.IsOut(by) || !same_outline(x->face, onb[j]->face))
        continue;
      taken[j] = 1;
      match    = onb[j];
    }
    if (match == nullptr)
      return false;
    pairs.emplace_back(x, match);
  }
  ShapeIMap glued_faces;
  for (const auto& [x, y] : pairs)
  {
    glued_faces.Add(x->face);
    glued_faces.Add(y->face);
  }
  // (A face at the plane placed by a location and the face across the plane on its free-form surface: not glued (the
  // glued result keeps the location, and the unify then leaves the two halves of a curved side apart: a located side
  // and its mirror image). Across a herringbone's plane its flanks are other surfaces, its tips one cylinder: glued.)
  {
    ShapeAncMap efa, efb;
    TopExp::MapShapesAndUniqueAncestors(sa, TopAbs_EDGE, TopAbs_FACE, efa);
    TopExp::MapShapesAndUniqueAncestors(sb, TopAbs_EDGE, TopAbs_FACE, efb);
    // Each outline edge's middle and the face at it other than the glued ones.
    auto beside = [&](const ShapeAncMap& ef) {
      std::vector<std::pair<gp_Pnt, TopoDS_Face>> v;
      for (int i = 1; i <= ef.Extent(); ++i)
      {
        const ShapeList& fs = ef(i);
        if (std::none_of(fs.begin(), fs.end(), [&](const TopoDS_Shape& f) { return glued_faces.Contains(f); }))
          continue;
        for (const TopoDS_Shape& f : fs)
          if (!glued_faces.Contains(f))
            v.emplace_back(mid(TopoDS::Edge(ef.FindKey(i))), TopoDS::Face(f));
      }
      return v;
    };
    const auto ba = beside(efa), bb = beside(efb);
    auto on_surface_of = [&](const TopoDS_Face& f, const TopoDS_Face& g) {
      TopLoc_Location            l;
      const Handle(Geom_Surface) su = BRep_Tool::Surface(f, l);
      if (su.IsNull())
        return false;
      const Handle(Geom_RectangularTrimmedSurface) tr = Handle(Geom_RectangularTrimmedSurface)::DownCast(su);
      if ((tr.IsNull() ? su : tr->BasisSurface())->IsKind(STANDARD_TYPE(Geom_ElementarySurface)))
        return false;
      const Handle(Geom_Surface) at = l.IsIdentity() ? su : Handle(Geom_Surface)::DownCast(su->Transformed(l.Transformation()));
      for (TopExp_Explorer v(g, TopAbs_VERTEX); v.More(); v.Next())
      {
        const gp_Pnt q = BRep_Tool::Pnt(TopoDS::Vertex(v.Current()));
        if (pl.Distance(q) <= 10 * tol)
          continue;
        GeomAPI_ProjectPointOnSurf pr(q, at);
        return pr.NbPoints() > 0 && pr.LowerDistance() <= 10 * tol;
      }
      return false;
    };
    for (const auto& [m, f] : ba)
      for (const auto& [n, g] : bb)
        if (m.Distance(n) <= 2 * tol && (!f.Location().IsIdentity() || !g.Location().IsIdentity()) && on_surface_of(f, g))
          return false;
  }
  // Each on its own side: its box in the plane's frame, and its vertices on the plane the glued faces'.
  gp_Trsf to_plane;
  to_plane.SetTransformation(gp_Ax3(pl.Location(), n));
  auto side = [&](const TopoDS_Shape& s, bool below) {
    Bnd_Box box;
    BRepBndLib::Add(s.Moved(TopLoc_Location(to_plane)), box, false);
    double x0, y0, z0, x1, y1, z1;
    box.Get(x0, y0, z0, x1, y1, z1);
    if (below ? z1 > 10 * tol + box.GetGap() : z0 < -10 * tol - box.GetGap())
      return false;
    ShapeIMap fv;
    for (int i = 1; i <= glued_faces.Extent(); ++i)
      TopExp::MapShapes(glued_faces(i), TopAbs_VERTEX, fv);
    for (TopExp_Explorer x(s, TopAbs_VERTEX); x.More(); x.Next())
      if (!fv.Contains(x.Current()) && pl.Distance(BRep_Tool::Pnt(TopoDS::Vertex(x.Current()))) <= 2 * tol)
        return false;
    // (Nor an edge on the plane but the glued faces': two halves of a pocket wall meeting the top on the plane touch
    // there too, an edge OCCT's fuse shares and the sewing leaves doubled (crash957's Mirror, its Chamfer 3 lost).)
    ShapeIMap fe;
    for (int i = 1; i <= glued_faces.Extent(); ++i)
      TopExp::MapShapes(glued_faces(i), TopAbs_EDGE, fe);
    for (TopExp_Explorer x(s, TopAbs_EDGE); x.More(); x.Next())
    {
      const TopoDS_Edge& e = TopoDS::Edge(x.Current());
      if (fe.Contains(e) || BRep_Tool::Degenerated(e))
        continue;
      if (pl.Distance(BRep_Tool::Pnt(TopExp::FirstVertex(e))) <= 2 * tol && pl.Distance(BRep_Tool::Pnt(TopExp::LastVertex(e))) <= 2 * tol
          && pl.Distance(mid(e)) <= 2 * tol)
        return false;
    }
    return true;
  };
  if (!side(sa, true) || !side(sb, false))
    return false;
  // Sewn: each shell without its glued faces, joined along their outlines.
  BRep_Builder b;
  TopoDS_Shell s1, s2;
  b.MakeShell(s1);
  b.MakeShell(s2);
  for (TopoDS_Iterator x(sha); x.More(); x.Next())
    if (!glued_faces.Contains(x.Value()))
      b.Add(s1, x.Value());
  for (TopoDS_Iterator x(shb); x.More(); x.Next())
    if (!glued_faces.Contains(x.Value()))
      b.Add(s2, x.Value());
  BRepBuilderAPI_Sewing sew(2 * tol, true, false, false, false);
  sew.Add(s1);
  sew.Add(s2);
  sew.Perform();
  if (sew.NbFreeEdges() != 0 || sew.NbMultipleEdges() != 0)
    return false;
  TopoDS_Shape shell;
  if (!only(sew.SewedShape(), TopAbs_SHELL, shell))
    return false;
  TopoDS_Solid sol;
  b.MakeSolid(sol);
  TopoDS_Shell closed = TopoDS::Shell(shell);
  closed.Closed(true);
  b.Add(sol, closed);
  BRepLib::OrientClosedSolid(sol);
  if (!BRepCheck_Analyzer(sol).IsValid())
    return false;
  // (As OCCT's fuse records it: both solids deleted, and what touches the outline (its vertices, the edges at them,
  // the faces of those edges) modified even where the sewing kept it.)
  hist = new BRepTools_History();
  hist->Remove(sa);
  hist->Remove(sb);
  ShapeIMap touch;
  for (int i = 1; i <= glued_faces.Extent(); ++i)
    TopExp::MapShapes(glued_faces(i), TopAbs_VERTEX, touch);
  for (const TopoDS_Shape* sh : {&sa, &sb})
  {
    ShapeAncMap ve, ef;
    TopExp::MapShapesAndUniqueAncestors(*sh, TopAbs_VERTEX, TopAbs_EDGE, ve);
    TopExp::MapShapesAndUniqueAncestors(*sh, TopAbs_EDGE, TopAbs_FACE, ef);
    for (int i = 1, n = touch.Extent(); i <= n; ++i)
      if (const ShapeList* es = touch(i).ShapeType() == TopAbs_VERTEX ? ve.Seek(touch(i)) : nullptr)
        for (ShapeList::Iterator e(*es); e.More(); e.Next())
        {
          touch.Add(e.Value());
          for (ShapeList::Iterator f(ef.FindFromKey(e.Value())); f.More(); f.Next())
            touch.Add(f.Value());
        }
  }
  for (const TopoDS_Shape* sh : {&sa, &sb})
    for (const TopAbs_ShapeEnum k : {TopAbs_FACE, TopAbs_EDGE, TopAbs_VERTEX})
    {
      ShapeIMap m;
      TopExp::MapShapes(*sh, k, m);
      for (int i = 1; i <= m.Extent(); ++i)
      {
        const TopoDS_Shape& x = m(i);
        const TopoDS_Shape  y = sew.IsModifiedSubShape(x) ? sew.ModifiedSubShape(x) : x;
        if (glued_faces.Contains(x))
          hist->Remove(x);
        else if (!y.IsSame(x) || touch.Contains(x))
          hist->AddModified(x, y);
      }
    }
  out = sol;
  return true;
}

// A tool standing on a planar face of the target (a boss extruded from a
// sketch on the face): one of its planar faces lies in the face's plane,
// facing it, inside it and clear of its edges, and the rest of the tool is
// on the face's outer side touching nothing else. The fuse is the target
// with the cap's outline as a new inner loop of the face and the tool's
// other faces added (no boolean: live's 30-feature part spent ~6 ms of CPU
// in each boss's). False when it doesn't apply; the caller fuses as usual.
static bool fuse_on_face(const TopoDS_Shape& target, const OcShape* src, const TopoDS_Shape& tool, TopoDS_Shape& out, HHist& hist)
{
  auto no = [](int why) {
    if (std::getenv("NOSHAPE_BOOL_DEBUG"))
      std::fprintf(stderr, "fuse on face: no (%d)\n", why);
    return false;
  };
  auto only = [](const TopoDS_Shape& s, TopAbs_ShapeEnum k, TopoDS_Shape& one) {
    int n = 0;
    for (TopExp_Explorer e(s, k); e.More(); e.Next(), ++n)
      one = e.Current();
    return n == 1;
  };
  TopoDS_Shape solid, shell, tsolid, tshell;
  if (!only(target, TopAbs_SOLID, solid) || !only(solid, TopAbs_SHELL, shell) || !only(tool, TopAbs_SOLID, tsolid) || !only(tsolid, TopAbs_SHELL, tshell))
    return no(1);
  // The target's faces and their boxes: its OcShape's when it has one.
  if (src != nullptr && !src->shape.IsSame(target))
    src = nullptr;
  ShapeIMap own_faces;
  if (src == nullptr)
    TopExp::MapShapes(solid, TopAbs_FACE, own_faces);
  const ShapeIMap&     faces = src != nullptr ? src->map(TopAbs_FACE) : own_faces;
  std::vector<Bnd_Box> boxes;
  if (src != nullptr)
    boxes = src->face_boxes();
  else
  {
    boxes.resize((size_t)faces.Extent());
    for (int i = 1; i <= faces.Extent(); ++i)
      face_box(faces(i), boxes[(size_t)i - 1]);
  }
  Bnd_Box all;
  for (const Bnd_Box& b : boxes)
    all.Add(b);
  BRepBndLib::Add(tsolid, all, false);
  if (all.IsVoid())
    return no(2);
  const double tol = 1e-7 * std::max(1.0, std::sqrt(all.SquareExtent()));
  auto outward = [](const TopoDS_Face& f, gp_Pln& pl) {
    BRepAdaptor_Surface s(f, false);
    if (s.GetType() != GeomAbs_Plane)
      return false;
    pl       = s.Plane();
    gp_Dir n = pl.Position().Direct() ? pl.Axis().Direction() : pl.Axis().Direction().Reversed();
    if (f.Orientation() == TopAbs_REVERSED)
      n.Reverse();
    pl = gp_Pln(pl.Location(), n);
    return true;
  };
  // The tool's cap on a face of the target (each target face's plane found
  // once).
  std::vector<int8_t> planar((size_t)faces.Extent(), -1);
  std::vector<gp_Pln> planes((size_t)faces.Extent());
  TopoDS_Face         cap, face;
  gp_Pln              fpl;
  for (TopExp_Explorer e(tsolid, TopAbs_FACE); e.More() && face.IsNull(); e.Next())
  {
    const TopoDS_Face& c = TopoDS::Face(e.Current());
    gp_Pln             cpl;
    if (!outward(c, cpl))
      continue;
    int nw = 0;
    for (TopoDS_Iterator w(c); w.More(); w.Next())
      ++nw;
    if (nw != 1)
      continue;
    Bnd_Box cb;
    BRepBndLib::Add(c, cb, false);
    for (int i = 1; i <= faces.Extent(); ++i)
    {
      const TopoDS_Face& f = TopoDS::Face(faces(i));
      int8_t&            known = planar[(size_t)i - 1];
      if (known < 0)
        known = outward(f, planes[(size_t)i - 1]) ? 1 : 0;
      const gp_Pln& pl = planes[(size_t)i - 1];
      if (known == 1 && pl.Axis().Direction().Dot(cpl.Axis().Direction()) < -1 + 1e-12 && pl.Distance(cpl.Location()) <= tol)
      {
        if (boxes[(size_t)i - 1].IsOut(cb))
          continue;
        cap  = c;
        face = f;
        fpl  = pl;
        break;
      }
    }
  }
  if (face.IsNull())
    return no(3);
  const gp_Dir n(fpl.Axis().Direction());
  // The rest of the tool on the face's outer side.
  for (TopExp_Explorer v(tsolid, TopAbs_VERTEX); v.More(); v.Next())
    if (gp_Vec(fpl.Location(), BRep_Tool::Pnt(TopoDS::Vertex(v.Current()))).Dot(gp_Vec(n)) < -tol)
      return no(4);
  // Nothing of the target but the face near the tool (boxes), the cap inside
  // the face and clear of its edges.
  Bnd_Box tb;
  BRepBndLib::Add(tsolid, tb, false);
  tb.Enlarge(tol);
  for (int i = 1; i <= faces.Extent(); ++i)
    if (!faces(i).IsSame(face) && !boxes[(size_t)i - 1].IsOut(tb))
      return no(5);
  {
    TopExp_Explorer v(cap, TopAbs_VERTEX);
    gp_Pnt          p;
    if (v.More())
      p = BRep_Tool::Pnt(TopoDS::Vertex(v.Current()));
    else
    {
      TopExp_Explorer ed(cap, TopAbs_EDGE);
      if (!ed.More())
        return no(6);
      BRepAdaptor_Curve c(TopoDS::Edge(ed.Current()));
      p = c.Value(c.FirstParameter());
    }
    BRepClass_FaceClassifier fc(face, p, tol);
    if (fc.State() != TopAbs_IN)
      return no(7);
    for (TopExp_Explorer e(face, TopAbs_EDGE); e.More(); e.Next())
    {
      Bnd_Box eb;
      BRepBndLib::Add(e.Current(), eb, false);
      if (eb.IsOut(tb))
        continue;
      BRepExtrema_DistShapeShape dist(cap, e.Current());
      if (!dist.IsDone() || dist.Value() <= 10 * tol)
        return no(8);
    }
  }
  // The face with the cap's outline as an inner loop, run against the
  // tool's own use of its edges (the shell stays closed and oriented).
  BRep_Builder      B;
  const TopoDS_Face fwd = TopoDS::Face(face.Oriented(TopAbs_FORWARD));
  TopoDS_Face       nf  = TopoDS::Face(fwd.EmptyCopied());
  for (TopoDS_Iterator w(fwd); w.More(); w.Next())
    B.Add(nf, w.Value());
  TopoDS_Wire hole;
  B.MakeWire(hole);
  for (TopExp_Explorer e(cap, TopAbs_EDGE); e.More(); e.Next())
  {
    // e as the cap uses it; the face uses it as the cap does (the cap and
    // the face face each other), in the face's forward terms.
    const TopoDS_Edge ed = TopoDS::Edge(e.Current());
    BRepLib::BuildPCurveForEdgeOnPlane(ed, nf);
    B.Add(hole, face.Orientation() == TopAbs_REVERSED ? ed.Reversed() : TopoDS_Shape(ed));
  }
  hole.Closed(true);
  B.Add(nf, hole);
  nf.Orientation(face.Orientation());
  TopoDS_Shell ns;
  B.MakeShell(ns);
  for (TopoDS_Iterator it(shell); it.More(); it.Next())
    B.Add(ns, it.Value().IsSame(face) ? nf.Oriented(it.Value().Orientation()) : it.Value());
  for (TopoDS_Iterator it(tshell); it.More(); it.Next())
    if (!it.Value().IsSame(cap))
      B.Add(ns, it.Value());
  ns.Closed(true);
  TopoDS_Solid so;
  B.MakeSolid(so);
  B.Add(so, ns); // (the faces as the shell's iterator gives them: already in the solid's orientation)
  if (!closed_and_oriented(so))
    return no(9);
  HHist h = new BRepTools_History();
  h->AddModified(face, nf);
  h->Remove(cap);
  out  = so;
  hist = h;
  return true;
}

// A Boolean of one small tool with a large target, done where they meet
// (docs/BOOLEAN-SPEEDUP.md phase 2): the target's faces the tool's box
// reaches and one ring of their neighbours go through OCCT's general fuse
// with the tool; the pieces are kept or dropped by where they lie (a target
// piece against the tool, a tool piece against the target, a piece the two
// share by whether their faces point the same way); every other face stays as
// it is (Kept). OCCT's Boolean walks the whole part several times (~1 ms a
// face: a fin fused to the 400-fin plate's 1600 faces took 1.8 s). False
// when it doesn't apply (NOSHAPE_BOOL_LOCAL=0: never); the caller runs the
// whole Boolean.
static bool local_boolean(const TopoDS_Shape& target, const OcShape* src, const TopoDS_Shape& tool, int op, TopoDS_Shape& out, HHist& hist, std::shared_ptr<const UnifyScope>& scope, std::array<ShapeIMap, 3>& out_maps)
{
  auto no = [](int why) {
    if (std::getenv("NOSHAPE_BOOL_DEBUG"))
      std::fprintf(stderr, "local boolean: no (%d)\n", why);
    return false;
  };
  if (op != 0 && op != 1)
    return no(1);
  {
    const char* off = std::getenv("NOSHAPE_BOOL_LOCAL");
    if (off != nullptr && std::string(off) == "0")
      return no(2);
  }
  auto only = [](const TopoDS_Shape& x, TopAbs_ShapeEnum k, TopoDS_Shape& one) {
    int n = 0;
    for (TopExp_Explorer it(x, k); it.More(); it.Next(), ++n)
      one = it.Current();
    return n == 1;
  };
  TopoDS_Shape solid, shell, tsolid;
  if (!only(target, TopAbs_SOLID, solid) || !only(solid, TopAbs_SHELL, shell) || !only(tool, TopAbs_SOLID, tsolid))
    return no(3);
  std::unique_ptr<KernelTimer> lap = std::make_unique<KernelTimer>("local.maps");
  // The target's maps and face boxes: its OcShape's (the regeneration's
  // naming and auto scope made them), else built here.
  if (src != nullptr && !src->shape.IsSame(target))
    src = nullptr;
  ShapeIMap own_faces;
  if (src == nullptr)
    TopExp::MapShapes(solid, TopAbs_FACE, own_faces);
  const ShapeIMap& faces = src != nullptr ? src->map(TopAbs_FACE) : own_faces;
  int tool_faces = 0;
  for (TopExp_Explorer it(tsolid, TopAbs_FACE); it.More(); it.Next())
    ++tool_faces;
  // Worth it only on a part much bigger than the tool.
  if (faces.Extent() < 200 || faces.Extent() < 8 * tool_faces)
    return no(4);
  std::vector<Bnd_Box> boxes;
  if (src != nullptr)
    boxes = src->face_boxes();
  else
  {
    boxes.resize((size_t)faces.Extent());
    for (int i = 1; i <= faces.Extent(); ++i)
      face_box(faces(i), boxes[(size_t)i - 1]);
  }
  Bnd_Box all;
  for (const Bnd_Box& b : boxes)
    all.Add(b);
  const double tol = 1e-7 * std::max(1.0, std::sqrt(all.SquareExtent()));
  Bnd_Box tb;
  BRepBndLib::Add(tsolid, tb, false);
  tb.Enlarge(10 * tol);
  // Edge -> faces of the target.
  ShapeAncMap ef;
  const ShapeIMap* edges = nullptr;
  const std::pair<std::vector<uint32_t>, std::vector<uint32_t>>* csr = nullptr;
  if (src != nullptr)
  {
    edges = &src->map(TopAbs_EDGE);
    csr   = &ancestors_cached(*src, TopAbs_EDGE, TopAbs_FACE);
  }
  else
    unique_ancestors(solid, TopAbs_EDGE, TopAbs_FACE, ef);
  auto faces_of = [&](const TopoDS_Shape& e, auto&& f) {
    if (csr == nullptr)
    {
      if (const ShapeList* fl = ef.Seek(e))
        for (ShapeList::Iterator it(*fl); it.More(); it.Next())
          f(it.Value());
      return;
    }
    const int k = edges->FindIndex(e);
    if (k > 0)
      for (uint32_t j = csr->first[(size_t)k - 1]; j < csr->first[(size_t)k]; ++j)
        f(faces((int)csr->second[j] + 1));
  };
  // The faces the tool reaches, and their neighbours.
  ShapeIMap reached, region;
  for (int i = 1; i <= faces.Extent(); ++i)
    if (!boxes[(size_t)i - 1].IsOut(tb))
      reached.Add(faces(i));
  if (reached.Extent() == 0 || reached.Extent() * 4 > faces.Extent())
    return no(5);
  // Big planar faces the tool only touches stay out of the general fuse
  // (rebuilding the 400-fin plate's 800-edge front and back faces was most
  // of the time, and their ring of neighbours is the whole part): the tool
  // whole box on their inner side, no face of it lying on them over an area. Their
  // edges the fuse splits are put back below.
  // The corners of the tool's box (a curved tool bulges past its vertices).
  std::vector<gp_Pnt> tv;
  {
    double x0, y0, z0, x1, y1, z1;
    tb.Get(x0, y0, z0, x1, y1, z1);
    for (int c = 0; c < 8; ++c)
      tv.emplace_back(c & 1 ? x1 : x0, c & 2 ? y1 : y0, c & 4 ? z1 : z0);
  }
  auto out_of_fuse = [&](const TopoDS_Face& f) {
    int n = 0;
    for (TopExp_Explorer e(f, TopAbs_EDGE); e.More() && n < 64; e.Next())
      ++n;
    gp_Pln pl;
    if (n < 64 || !outer_plane(f, pl))
      return false;
    for (const gp_Pnt& p : tv)
      if (gp_Vec(pl.Location(), p).Dot(gp_Vec(pl.Axis().Direction())) > 20 * tol)
        return false;
    Bnd_Box fb;
    BRepBndLib::Add(f, fb, false);
    for (TopExp_Explorer x(tsolid, TopAbs_FACE); x.More(); x.Next())
    {
      gp_Pln tp;
      if (!outer_plane(TopoDS::Face(x.Current()), tp) || !tp.Axis().Direction().IsParallel(pl.Axis().Direction(), 1e-9) || pl.Distance(tp.Location()) > 10 * tol)
        continue;
      // On the plane: overlapping in a line at most.
      Bnd_Box xb;
      BRepBndLib::Add(x.Current(), xb, false);
      double a0, b0, c0, a1, b1, c1, d0, e0, g0, d1, e1, g1;
      fb.Get(a0, b0, c0, a1, b1, c1);
      xb.Get(d0, e0, g0, d1, e1, g1);
      const double ox = std::min(a1, d1) - std::max(a0, d0), oy = std::min(b1, e1) - std::max(b0, e0), oz = std::min(c1, g1) - std::max(c0, g0);
      int thick = 0;
      for (double o : {ox, oy, oz})
        thick += o > 100 * tol ? 1 : 0;
      if (thick >= 2)
        return false;
    }
    return true;
  };
  ShapeIMap left_out;
  auto      in_fuse = [&](const TopoDS_Shape& f) {
    if (left_out.Contains(f))
      return false;
    if (region.Contains(f))
      return true;
    if (out_of_fuse(TopoDS::Face(f)))
    {
      left_out.Add(f);
      return false;
    }
    return true;
  };
  for (int i = 1; i <= reached.Extent(); ++i)
  {
    if (!in_fuse(reached(i)))
      continue;
    region.Add(reached(i));
    for (TopExp_Explorer e(reached(i), TopAbs_EDGE); e.More(); e.Next())
      faces_of(e.Current(), [&](const TopoDS_Shape& x) {
        if (in_fuse(x))
          region.Add(x);
      });
  }
  if (region.Extent() == 0)
    return no(5);
  // The region's boundary: edges it shares with the faces left alone.
  ShapeIMap boundary;
  for (int i = 1; i <= region.Extent(); ++i)
    for (TopExp_Explorer e(region(i), TopAbs_EDGE); e.More(); e.Next())
      faces_of(e.Current(), [&](const TopoDS_Shape& x) {
        if (!region.Contains(x))
          boundary.Add(e.Current());
      });
  lap = std::make_unique<KernelTimer>("local.gf");
  // OCCT's general fuse of the region's faces and the tool.
  BRep_Builder    B;
  TopoDS_Compound rc;
  B.MakeCompound(rc);
  for (int i = 1; i <= region.Extent(); ++i)
    B.Add(rc, region(i));
  BOPAlgo_Builder gf;
  {
    ShapeList args;
    args.Append(rc);
    args.Append(tsolid);
    gf.SetArguments(args);
  }
  gf.SetNonDestructive(true);
  gf.SetRunParallel(false);
  gf.SetToFillHistory(true);
  gf.Perform();
  if (gf.HasErrors())
    return no(6);
  // Outside faces whose boundary edges the fuse split: the pieces in place
  // of the edge (only planar faces kept out above can have them).
  NCollection_DataMap<TopoDS_Shape, TopoDS_Shape, TopTools_ShapeMapHasher> patched;
  {
    occ::handle<IntTools_Context> ctx = new IntTools_Context();
    ShapeIMap                     touched;
    for (int i = 1; i <= boundary.Extent(); ++i)
      if (!gf.Modified(boundary(i)).IsEmpty())
        faces_of(boundary(i), [&](const TopoDS_Shape& x) {
          if (!region.Contains(x))
            touched.Add(x);
        });
    for (int i = 1; i <= touched.Extent(); ++i)
    {
      const TopoDS_Face& f   = TopoDS::Face(touched(i));
      gp_Pln             pl;
      if (!outer_plane(f, pl))
        return no(7);
      const TopoDS_Face fwd = TopoDS::Face(f.Oriented(TopAbs_FORWARD));
      TopoDS_Face       nf  = TopoDS::Face(fwd.EmptyCopied());
      for (TopoDS_Iterator w(fwd); w.More(); w.Next())
      {
        TopoDS_Wire nw;
        B.MakeWire(nw);
        for (TopoDS_Iterator x(w.Value()); x.More(); x.Next())
        {
          const ShapeList& im = gf.Modified(x.Value());
          if (im.IsEmpty())
          {
            B.Add(nw, x.Value());
            continue;
          }
          for (ShapeList::Iterator it(im); it.More(); it.Next())
          {
            TopoDS_Edge piece = TopoDS::Edge(it.Value());
            piece.Orientation(TopAbs_FORWARD);
            if (BOPTools_AlgoTools::IsSplitToReverse(piece, TopoDS::Edge(x.Value().Oriented(TopAbs_FORWARD)), ctx))
              piece.Reverse();
            if (x.Value().Orientation() == TopAbs_REVERSED)
              piece.Reverse();
            BRepLib::BuildPCurveForEdgeOnPlane(piece, nf);
            B.Add(nw, piece);
          }
        }
        nw.Closed(true);
        B.Add(nf, nw);
      }
      nf.Orientation(f.Orientation());
      patched.Bind(f, nf);
    }
  }
  auto images = [&](const TopoDS_Shape& f) {
    ShapeList l = gf.Modified(f);
    if (l.IsEmpty() && !gf.IsDeleted(f))
      l.Append(f);
    return l;
  };
  lap = std::make_unique<KernelTimer>("local.pieces");
  // Pieces of the tool's faces.
  ShapeIMap of_tool;
  for (TopExp_Explorer x(tsolid, TopAbs_FACE); x.More(); x.Next())
  {
    const ShapeList im = images(x.Current());
    for (ShapeList::Iterator it(im); it.More(); it.Next())
      of_tool.Add(it.Value());
  }
  // Pieces both sides share (coincident faces).
  ShapeIMap of_target;
  for (int i = 1; i <= region.Extent(); ++i)
  {
    const ShapeList im = images(region(i));
    for (ShapeList::Iterator it(im); it.More(); it.Next())
      of_target.Add(it.Value());
  }
  auto normal_of = [](const TopoDS_Face& f, const gp_Pnt& p) {
    BRepAdaptor_Surface s(f);
    double              u, v;
    GeomAPI_ProjectPointOnSurf pr(p, BRep_Tool::Surface(f));
    if (pr.NbPoints() == 0)
      return gp_Vec();
    pr.LowerDistanceParameters(u, v);
    gp_Pnt q;
    gp_Vec du, dv;
    s.D1(u, v, q, du, dv);
    gp_Vec n = du.Crossed(dv);
    if (f.Orientation() == TopAbs_REVERSED)
      n.Reverse();
    return n;
  };
  occ::handle<IntTools_Context> context = new IntTools_Context();
  auto                          inner_point = [&](const TopoDS_Face& f, gp_Pnt& p) {
    gp_Pnt2d uv;
    return BOPTools_AlgoTools3D::PointInFace(f, p, uv, context) == 0;
  };
  BRepClass3d_SolidClassifier in_tool(tsolid);
  // Inside the target: rays (OCCT's solid classifier traced every face of
  // the 1600-face part for each point, 1.6 s; loading all 1600 into its shape
  // intersector, 40 ms).
  RayClassifier target_rays(faces, std::move(boxes), tol, 10 * tol);
  // The target's faces' pieces.
  NCollection_DataMap<TopoDS_Shape, ShapeList, TopTools_ShapeMapHasher> kept;
  ShapeIMap                                                             keep;
  for (int i = 1; i <= region.Extent(); ++i)
  {
    const TopoDS_Face& f = TopoDS::Face(region(i));
    ShapeList          k;
    const ShapeList    im = images(f);
    for (ShapeList::Iterator it(im); it.More(); it.Next())
    {
      const TopoDS_Face piece = TopoDS::Face(it.Value());
      // A piece never crosses the tool's boundary: with a vertex out of the
      // tool's box it lies outside the tool (no point inside a face of 800
      // edges to look for).
      if (!of_tool.Contains(piece))
      {
        bool out_of_box = false;
        for (TopExp_Explorer v(piece, TopAbs_VERTEX); v.More() && !out_of_box; v.Next())
          out_of_box = tb.IsOut(BRep_Tool::Pnt(TopoDS::Vertex(v.Current())));
        if (out_of_box)
        {
          k.Append(piece);
          keep.Add(piece);
          continue;
        }
      }
      gp_Pnt p;
      if (!inner_point(piece, p))
        return no(8);
      bool shared = false, same = false;
      for (TopExp_Explorer x(tsolid, TopAbs_FACE); x.More() && !shared; x.Next())
      {
        const ShapeList tim = images(x.Current());
        for (ShapeList::Iterator jt(tim); jt.More(); jt.Next())
          if (jt.Value().IsSame(piece))
          {
            shared = true;
            same   = normal_of(f, p).Dot(normal_of(TopoDS::Face(x.Current()), p)) > 0;
          }
      }
      bool take;
      if (shared)
        take = op == 0 ? same : !same;
      else
      {
        in_tool.Perform(p, tol);
        if (in_tool.State() == TopAbs_ON)
          return no(9);
        take = in_tool.State() == TopAbs_OUT;
      }
      if (take)
      {
        const TopoDS_Shape oriented = piece;
        k.Append(oriented);
        keep.Add(oriented);
      }
    }
    kept.Bind(f, k);
  }
  lap = std::make_unique<KernelTimer>("local.tool_pieces");
  // The tool's faces' pieces (a cut keeps those inside the target, turned).
  for (TopExp_Explorer x(tsolid, TopAbs_FACE); x.More(); x.Next())
  {
    const TopoDS_Face& f = TopoDS::Face(x.Current());
    ShapeList          k;
    const ShapeList    im = images(f);
    for (ShapeList::Iterator it(im); it.More(); it.Next())
    {
      if (of_target.Contains(it.Value()))
        continue; // shared: decided with the target's
      const TopoDS_Face piece = TopoDS::Face(it.Value());
      gp_Pnt            p;
      if (!inner_point(piece, p))
        return no(10);
      const TopAbs_State st = target_rays.Perform(p);
      if (st != TopAbs_IN && st != TopAbs_OUT)
        return no(11);
      const bool take = op == 0 ? st == TopAbs_OUT : st == TopAbs_IN;
      if (take)
      {
        const TopoDS_Shape oriented = op == 0 ? TopoDS_Shape(piece) : piece.Reversed();
        k.Append(oriented);
        keep.Add(oriented);
      }
    }
    kept.Bind(f, k);
  }
  lap = std::make_unique<KernelTimer>("local.shell");
  // The shell: the faces left alone and the pieces kept.
  TopoDS_Shell ns;
  B.MakeShell(ns);
  for (TopoDS_Iterator it(shell); it.More(); it.Next())
    if (!region.Contains(it.Value()))
    {
      const TopoDS_Shape* p = patched.Seek(it.Value());
      B.Add(ns, p != nullptr ? p->Oriented(it.Value().Orientation()) : it.Value());
    }
  for (int i = 1; i <= keep.Extent(); ++i)
    B.Add(ns, keep(i));
  ns.Closed(true);
  TopoDS_Solid so;
  B.MakeSolid(so);
  B.Add(so, ns); // (the faces as the shell's iterator gives them: already in the solid's orientation)
  if (!closed_and_oriented(so))
    return no(12);
  // As OCCT's own Boolean: no BRepCheck of the result (the 400-fin plate's
  // front face, 800 edges, took ~1 s).
  lap = std::make_unique<KernelTimer>("local.history");
  // History: OCCT's general fuse's, kept to what the result holds.
  // The result's maps (make_result's history keeps them for the result).
  std::array<ShapeIMap, 3> rm;
  map_fev(so, rm[0], rm[1], rm[2]);
  struct InResult
  {
    const std::array<ShapeIMap, 3>& m;
    bool Contains(const TopoDS_Shape& x) const
    {
      const TopAbs_ShapeEnum t = x.ShapeType();
      return t == TopAbs_FACE ? m[0].Contains(x) : t == TopAbs_EDGE ? m[1].Contains(x) : t == TopAbs_VERTEX && m[2].Contains(x);
    }
  } in_result{rm};
  HHist                     h = new BRepTools_History();
  std::vector<TopoDS_Shape> inputs;
  for (int i = 1; i <= region.Extent(); ++i)
    inputs.push_back(region(i));
  inputs.push_back(tsolid);
  ShapeIMap seen;
  for (const TopoDS_Shape& in : inputs)
    for (TopAbs_ShapeEnum k : {TopAbs_FACE, TopAbs_EDGE, TopAbs_VERTEX})
      for (TopExp_Explorer x(in, k); x.More(); x.Next())
      {
        const TopoDS_Shape& s = x.Current();
        if (seen.Contains(s))
          continue;
        seen.Add(s);
        bool any = in_result.Contains(s);
        for (ShapeList::Iterator it(gf.Modified(s)); it.More(); it.Next())
          if (in_result.Contains(it.Value()) && !it.Value().IsSame(s))
          {
            h->AddModified(s, it.Value());
            any = true;
          }
        for (ShapeList::Iterator it(gf.Generated(s)); it.More(); it.Next())
          if (in_result.Contains(it.Value()))
            h->AddGenerated(s, it.Value());
        if (!any)
          h->Remove(s);
      }
  for (NCollection_DataMap<TopoDS_Shape, TopoDS_Shape, TopTools_ShapeMapHasher>::Iterator it(patched); it.More(); it.Next())
    h->AddModified(it.Key(), it.Value());
  // As OCCT records it: both input solids replaced by the new one.
  h->Remove(solid);
  h->Remove(tsolid);
  // A target the unify found nothing to merge in: where in the result it
  // can (UnifyScope): the new faces (pieces kept, faces patched), the
  // vertices of the edges made or removed, and the faces at those.
  if (src != nullptr && src->myUnifyClean && unify_local_on())
  {
    lap                            = std::make_unique<KernelTimer>("local.unify_scope");
    auto             sc            = std::make_shared<UnifyScope>();
    const ShapeIMap& old_edges     = src->map(TopAbs_EDGE);
    ShapeIMap        local;
    for (int i = 1; i <= keep.Extent(); ++i)
      local.Add(keep(i));
    for (NCollection_DataMap<TopoDS_Shape, TopoDS_Shape, TopTools_ShapeMapHasher>::Iterator it(patched); it.More(); it.Next())
      local.Add(it.Value());
    const int new_faces = local.Extent();
    for (int i = 1; i <= new_faces; ++i)
      for (TopExp_Explorer e(local(i), TopAbs_EDGE); e.More(); e.Next())
        if (!old_edges.Contains(e.Current()))
          for (TopExp_Explorer v(e.Current(), TopAbs_VERTEX); v.More(); v.Next())
            sc->seeds.Add(v.Current());
    auto removed = [&](const TopoDS_Shape& f) {
      for (TopExp_Explorer e(f, TopAbs_EDGE); e.More(); e.Next())
        if (!in_result.Contains(e.Current()))
          for (TopExp_Explorer v(e.Current(), TopAbs_VERTEX); v.More(); v.Next())
            sc->seeds.Add(v.Current());
    };
    for (int i = 1; i <= region.Extent(); ++i)
      removed(region(i));
    for (NCollection_DataMap<TopoDS_Shape, TopoDS_Shape, TopTools_ShapeMapHasher>::Iterator it(patched); it.More(); it.Next())
      removed(it.Key());
    // A kept piece's old edges now join it to another face than before (a
    // box fused flush to the plate's end: the front face meets the box's
    // across the edge it shared with the end face): the faces across them,
    // and their vertices (two collinear edges may now share both faces).
    const auto& ef_old = ancestors_cached(*src, TopAbs_EDGE, TopAbs_FACE);
    for (int i = 1; i <= keep.Extent(); ++i)
      for (TopExp_Explorer e(keep(i), TopAbs_EDGE); e.More(); e.Next())
      {
        for (TopExp_Explorer v(e.Current(), TopAbs_VERTEX); v.More(); v.Next())
          sc->seeds.Add(v.Current());
        const int k = old_edges.FindIndex(e.Current());
        if (k > 0)
          for (uint32_t j = ef_old.first[(size_t)k - 1]; j < ef_old.first[(size_t)k]; ++j)
          {
            const TopoDS_Shape& f = faces((int)ef_old.second[j] + 1);
            if (!region.Contains(f) && !patched.IsBound(f))
              local.Add(f);
          }
      }
    // The target's faces at the seeds that the result keeps as they were.
    const auto&      vf = ancestors_cached(*src, TopAbs_VERTEX, TopAbs_FACE);
    const ShapeIMap& tv = src->map(TopAbs_VERTEX);
    for (int i = 1; i <= sc->seeds.Extent(); ++i)
    {
      const int k = tv.FindIndex(sc->seeds(i));
      if (k > 0)
        for (uint32_t j = vf.first[(size_t)k - 1]; j < vf.first[(size_t)k]; ++j)
        {
          const TopoDS_Shape& f = faces((int)vf.second[j] + 1);
          if (!region.Contains(f) && !patched.IsBound(f))
            local.Add(f);
        }
    }
    // In the result's order and orientations (as the whole unify would see them).
    BRep_Builder B2;
    B2.MakeCompound(sc->faces);
    ShapeIMap added;
    for (TopExp_Explorer x(so, TopAbs_FACE); x.More(); x.Next())
      if (local.Contains(x.Current()) && !added.Contains(x.Current()))
      {
        added.Add(x.Current());
        B2.Add(sc->faces, x.Current());
      }
    scope = sc;
  }
  out_maps = std::move(rm);
  out      = so;
  hist     = h;
  return true;
}

// The result's facets back as mesh faces; `hist` becomes the history from
// the original (unfaceted) inputs.
static TopoDS_Shape remesh_facets(const TopoDS_Shape& res, MeshFacets& facets, HHist& hist)
{
  if (facets.source.empty())
    return res;
  occ::handle<BRepTools_History> back;
  const TopoDS_Shape             out = unfacet_mesh(res, facets, back);
  const occ::handle<BRepTools_History> h = facets.to_facets;
  h->Merge(hist);
  if (!back.IsNull())
    h->Merge(back);
  hist = h;
  return out;
}

void set_thread_cancel(size_t flag)
{
  t_cancel = reinterpret_cast<const std::atomic<bool>*>(flag);
}

// Whether tools `t` are one shape placed by the powers of one motion, in order (t[i] at R^i from t[0]: a circular or
// linear pattern's instances), within `reach` over the first one's box `box`.
static bool is_power_pattern(const std::vector<TopoDS_Shape>& t, const Bnd_Box& box, double reach)
{
  if (t.size() < 2 || box.IsVoid())
    return false;
  for (const TopoDS_Shape& s : t)
    if (s.TShape() != t[0].TShape() || s.Orientation() != t[0].Orientation())
      return false;
  const gp_Trsf back = t[0].Location().Transformation().Inverted();
  const gp_Trsf step = t[1].Location().Transformation().Multiplied(back);
  double x0, y0, z0, x1, y1, z1;
  box.Get(x0, y0, z0, x1, y1, z1);
  for (size_t i = 2; i < t.size(); ++i)
  {
    const gp_Trsf at = t[i].Location().Transformation().Multiplied(back), want = step.Powered((int)i);
    for (const double x : {x0, x1})
      for (const double y : {y0, y1})
        for (const double z : {z0, z1})
          if (gp_Pnt(x, y, z).Transformed(at).Distance(gp_Pnt(x, y, z).Transformed(want)) > reach)
            return false;
  }
  return true;
}

// Tools that can't touch each other, gathered into compounds: OCCT never
// intersects the parts of one argument with each other, and most of a cut
// with many tools is spent on tool pairs whose boxes meet but which are apart
// (the user's Diagonal knurl: 74 parallel helical grooves, over 95 % of the
// candidate pairs, 29 s -> 11 s). Decided on mesh copies (the parts keep no
// triangulation): two tools share a group only when no faces of theirs come
// within twice the mesh deflection, so tools that touch or cross never do.
static std::vector<TopoDS_Shape> group_disjoint(const std::vector<TopoDS_Shape>& t)
{
  const int n = (int)t.size();
  if (n < 8)
    return t;
  // (Sheets: their meshes' check misses two flat faces sharing an edge, which grouped stayed apart in the fuse, both
  // kept, the edge twice: a parity document's 12 sheets, 47 edges where one fuse of them all gives 16.)
  for (const TopoDS_Shape& s : t)
    if (!TopExp_Explorer(s, TopAbs_SOLID).More())
      return t;
  Bnd_Box all;
  for (const TopoDS_Shape& s : t)
    BRepBndLib::Add(s, all, false);
  if (all.IsVoid())
    return t;
  const double defl = 1e-4 * std::sqrt(all.SquareExtent());
  // Boxes first: two tools whose boxes, widened by what the mesh and the check reach, don't meet can't overlap there,
  // so only tools with such a neighbour are meshed (the meshing was most of the time: 48 % of the Y Ribs feature's
  // warm regeneration, OCCT's Delaunay on its tori).
  std::vector<Bnd_Box> boxes((size_t)n);
  for (int i = 0; i < n; ++i)
  {
    BRepBndLib::Add(t[(size_t)i], boxes[(size_t)i], false);
    boxes[(size_t)i].Enlarge(3 * defl);
  }
  std::vector<char> close((size_t)n, 0);
  for (int i = 0; i < n; ++i)
    for (int j = i + 1; j < n; ++j)
      if (!boxes[(size_t)i].IsOut(boxes[(size_t)j]))
        close[(size_t)i] = close[(size_t)j] = 1;
  TopoDS_Compound copies;
  BRep_Builder    bb;
  bb.MakeCompound(copies);
  NCollection_DataMap<TopoDS_Shape, int, TopTools_ShapeMapHasher> owner;
  // A pattern's instances share one shape, placed: meshed once (a mesh is kept in the shape's own frame), each
  // instance its placed copy (cf-surface-pattern's 85 spheres: their grouping 4.7 s -> 1.7 s).
  NCollection_DataMap<occ::handle<TopoDS_TShape>, TopoDS_Shape> meshed;
  std::vector<TopoDS_Shape>                                     placed((size_t)n);
  for (int i = 0; i < n; ++i)
  {
    if (!close[(size_t)i])
      continue;
    fail_if_cancelled();
    const TopoDS_Shape& x    = t[(size_t)i];
    const TopoDS_Shape* base = meshed.Seek(x.TShape());
    if (base == nullptr)
    {
      const TopoDS_Shape m = BRepBuilderAPI_Copy(x.Located(TopLoc_Location()), true, false).Shape();
      BRepMesh_IncrementalMesh(m, defl, false, 0.5);
      base = meshed.Bound(x.TShape(), m);
    }
    const TopoDS_Shape c = base->Located(x.Location()).Oriented(x.Orientation());
    for (TopExp_Explorer f(c, TopAbs_FACE); f.More(); f.Next())
      owner.Bind(f.Current(), i);
    bb.Add(copies, c);
    placed[(size_t)i] = c;
  }
  std::vector<std::vector<char>> conflict((size_t)n, std::vector<char>((size_t)n, 0));
  // On a thread of its own, so a cancel needn't wait for it (one OCCT call over every tool's mesh without a break
  // hook: cf-surface-pattern's 85 tools, 0.6 s): the worker leaves it to finish alone. False if it failed.
  const auto off_thread = [](std::function<bool()> work) {
    struct Job
    {
      std::mutex              m;
      std::condition_variable cv;
      bool                    done = false, ok = false;
    };
    auto job = std::make_shared<Job>();
    std::thread([job, work = std::move(work)] {
      bool ok = false;
      try
      {
        ok = work();
      }
      catch (...)
      {
      }
      const std::lock_guard<std::mutex> g(job->m);
      job->ok   = ok;
      job->done = true;
      job->cv.notify_all();
    }).detach();
    std::unique_lock<std::mutex> l(job->m);
    while (!job->cv.wait_for(l, std::chrono::milliseconds(5), [&] { return job->done; }))
    {
      l.unlock();
      fail_if_cancelled();
      l.lock();
    }
    return job->ok;
  };
  // A pattern's instances placed by the powers of one motion (a circular or linear pattern): tools i and j meet as
  // tools 0 and j - i do, so tool 0 alone is checked against the others (scissor-lift's 18 tooth gaps: every pair
  // checked was 473 of the gear's 4000 ms).
  if (is_power_pattern(t, boxes[0], 1e-3 * defl))
  {
    TopoDS_Compound others;
    bb.MakeCompound(others);
    for (int k = 1; k < n; ++k)
      if (!placed[(size_t)k].IsNull() && !boxes[0].IsOut(boxes[(size_t)k]))
        bb.Add(others, placed[(size_t)k]);
    if (!placed[0].IsNull() && TopoDS_Iterator(others).More())
    {
      std::shared_ptr<BRepExtrema_ShapeProximity> sp;
      try
      {
        sp = std::make_shared<BRepExtrema_ShapeProximity>(placed[0], others, 2 * defl);
      }
      catch (const Standard_Failure&)
      {
        return t;
      }
      if (!off_thread([sp] {
            sp->Perform();
            return sp->IsDone();
          }))
        return t;
      std::vector<char> meets((size_t)n, 0);
      for (NCollection_DataMap<int, TColStd_PackedMapOfInteger>::Iterator it(sp->OverlapSubShapes2()); it.More(); it.Next())
        if (const int* k = owner.Seek(sp->GetSubShape2(it.Key())); k != nullptr && !it.Value().IsEmpty())
          meets[(size_t)*k] = 1;
      for (int i = 0; i < n; ++i)
        for (int j = i + 1; j < n; ++j)
          conflict[(size_t)i][(size_t)j] = conflict[(size_t)j][(size_t)i] = meets[(size_t)(j - i)];
    }
  }
  // (None meshed: no two can meet, one group.)
  else if (!owner.IsEmpty())
  {
    std::shared_ptr<BRepExtrema_SelfIntersection> si;
    try
    {
      si = std::make_shared<BRepExtrema_SelfIntersection>(copies, 2 * defl);
    }
    catch (const Standard_Failure&)
    {
      return t;
    }
    if (!off_thread([si] {
          si->Perform();
          return si->IsDone();
        }))
      return t;
    try
    {
      for (NCollection_DataMap<int, TColStd_PackedMapOfInteger>::Iterator it(si->OverlapElements()); it.More(); it.Next())
      {
        const int* a = owner.Seek(si->GetSubShape(it.Key()));
        for (TColStd_PackedMapOfInteger::Iterator j(it.Value()); j.More(); j.Next())
        {
          const int* b = owner.Seek(si->GetSubShape(j.Key()));
          if (a != nullptr && b != nullptr && *a != *b)
            conflict[(size_t)*a][(size_t)*b] = conflict[(size_t)*b][(size_t)*a] = 1;
        }
      }
    }
    catch (const Standard_Failure&)
    {
      return t;
    }
  }
  // Greedy colouring: each tool joins the first group it touches nothing in.
  std::vector<std::vector<int>> groups;
  for (int i = 0; i < n; ++i)
  {
    auto g = std::find_if(groups.begin(), groups.end(), [&](const std::vector<int>& m) {
      return std::none_of(m.begin(), m.end(), [&](int j) { return conflict[(size_t)i][(size_t)j] != 0; });
    });
    if (g == groups.end())
      groups.push_back({i});
    else
      g->push_back(i);
  }
  if ((int)groups.size() == n)
    return t;
  std::vector<TopoDS_Shape> out;
  for (const std::vector<int>& g : groups)
  {
    if (g.size() == 1)
    {
      out.push_back(t[(size_t)g[0]]);
      continue;
    }
    TopoDS_Compound c;
    bb.MakeCompound(c);
    for (int i : g)
      bb.Add(c, t[(size_t)i]);
    out.push_back(c);
  }
  return out;
}

extern "C" void noshape_bop_set_pairs_parallel(int on); // OCCT patch 0004

void set_bop_pairs_parallel(bool on) { noshape_bop_set_pairs_parallel(on ? 1 : 0); }

// The default: 8 GB on every machine, so a result never depends on the machine (lead 11-21). The gate's corpora
// grow by 0.3 GB at most (NOSHAPE_WORK_TRACE=1 prints growth past 128 MB); a diamond knurl's subtract took 5.9 GB
// and its 17 GB runaway stops. Only a machine too small to hold 8 GB more (under 11 GB) stops sooner, at 3/4 of its
// memory, where the operation would otherwise run it out.
void set_memory_budget_mb(uint64_t mb)
{
  const uint64_t room = physical_memory_mb() / 4 * 3;
  g_memory_budget_mb.store(mb > 0 ? mb : room > 0 ? std::min<uint64_t>(8192, room) : 8192);
}

namespace
{
// The way this thread's last op_boolean went (the Boolean corpus records it).
thread_local const char* t_bool_path = "";
} // namespace

rust::String last_boolean_path()
{
  return rust::String(t_bool_path);
}

namespace
{

// `s` with its location put into its geometry: a fresh copy, its sub-shapes
// in the same map order (a history by index holds for both).
TopoDS_Shape bake_location(const TopoDS_Shape& s)
{
  if (s.Location().IsIdentity())
    return s;
  BRepBuilderAPI_Transform tr(s.Located(TopLoc_Location()), s.Location().Transformation(), true);
  return tr.IsDone() ? tr.Shape() : TopoDS_Shape();
}

// Whether a Boolean of solids can have come out with `r`'s volume: a union
// no bigger than its inputs together nor smaller than the biggest, a cut no
// bigger than its target, a common no bigger than either side.
bool volume_possible(uint8_t op, const std::vector<TopoDS_Shape>& a, const std::vector<TopoDS_Shape>& t, const TopoDS_Shape& r)
{
  double va = 0, vt = 0, big = 0;
  for (const TopoDS_Shape& x : a)
  {
    fail_if_cancelled();
    const double v = volume_of(x);
    va += v;
    big = std::max(big, v);
  }
  for (const TopoDS_Shape& x : t)
  {
    const double v = volume_of(x);
    vt += v;
    big = std::max(big, v);
  }
  const double v = volume_of(r), tol = 1e-7 * std::max(va + vt, 1e-12);
  switch (op)
  {
    case 0:
      return v <= va + vt + tol && v >= big - tol;
    case 1:
      // (Nor less than the tools take: c2-config-parts-nuts' thread cut retried came back 121.4 mm³ from a 143.9 mm³
      // nut and an 11.9 mm³ thread.)
      return v <= va + tol && v >= va - vt - tol;
    default:
      return v <= std::min(va, vt) + tol;
  }
}

// Whether a face of `r` not among `inputs`' (a split piece, a new face) is inside out: its signed area below zero by
// more than 1e-5 of its box's diagonal squared (its loops the wrong way round, which BRepCheck lets through; a sliver's
// integration noise below that: halter's round, -1.6e-4 mm² over 14 mm), where no input face on its surface is (a fuzz
// part's solid inside out, its pieces alike).
bool inside_out_faces(const std::vector<TopoDS_Shape>& inputs, const TopoDS_Shape& r)
{
  auto area = [](const TopoDS_Shape& f) {
    GProp_GProps g;
    BRepGProp::SurfaceProperties(f, g);
    return g.Mass();
  };
  TopTools_IndexedMapOfShape had;
  for (const TopoDS_Shape& x : inputs)
    TopExp::MapShapes(x, TopAbs_FACE, had);
  for (TopExp_Explorer e(r, TopAbs_FACE); e.More(); e.Next())
  {
    if (had.Contains(e.Current()))
      continue;
    fail_if_cancelled();
    const double a = area(e.Current());
    if (a >= 0)
      continue;
    Bnd_Box bx;
    BRepBndLib::Add(e.Current(), bx);
    if (bx.IsVoid() || a >= -1e-5 * bx.SquareExtent())
      continue;
    const Geom_Surface* s = BRep_Tool::Surface(TopoDS::Face(e.Current())).get();
    bool                inherited = false;
    for (int i = 1; i <= had.Extent() && !inherited; ++i)
      inherited = BRep_Tool::Surface(TopoDS::Face(had(i))).get() == s && area(had(i)) < 0;
    if (!inherited)
      return true;
  }
  return false;
}

// Whether a union `r` of `inputs` lost the biggest one's body: its box not holding that one's (boxes from the faces'
// own bounds: a union's pieces of a face may box tighter, so only a sign), and its volume more than 5 % short of it.
bool union_lost_a_body(const std::vector<TopoDS_Shape>& inputs, const TopoDS_Shape& r)
{
  Bnd_Box rb;
  BRepBndLib::Add(r, rb, false);
  bool held = !rb.IsVoid();
  if (held)
    rb.Enlarge(1e-6 * std::sqrt(rb.SquareExtent()));
  for (const TopoDS_Shape& x : inputs)
  {
    Bnd_Box xb;
    BRepBndLib::Add(x, xb, false);
    double a0, b0, c0, a1, b1, c1;
    if (xb.IsVoid())
      continue;
    xb.Get(a0, b0, c0, a1, b1, c1);
    held = held && !rb.IsOut(gp_Pnt(a0, b0, c0)) && !rb.IsOut(gp_Pnt(a1, b1, c1));
  }
  if (held)
    return false;
  double big = 0;
  for (const TopoDS_Shape& x : inputs)
    big = std::max(big, volume_of(x));
  return volume_of(r) < 0.95 * big;
}

// New edges on a free-form face whose curve on a face misses them by more than 0.1 mm and 10 times the inputs' loosest
// edge, OCCT's tolerance raised to cover it (c2-impeller-loft's Fillet 3 cut: inputs 2.2e-4, a section's curve on the
// loft 2.55 mm off, every later Boolean on that body slow): projected again from the 3D curve, the edge and its new
// vertices tightened to match. (Not analytic faces' sections nor closer ones: OCCT's curves within its tolerance
// there, the volume moved off OCCT's, a valve handle's cone cut by 2e-7.)
void mend_loose_sections(const TopoDS_Shape& res, const std::vector<TopoDS_Shape>& inputs)
{
  ShapeIMap old;
  double    loose = 0;
  for (const TopoDS_Shape& x : inputs)
  {
    TopExp::MapShapes(x, TopAbs_EDGE, old);
    TopExp::MapShapes(x, TopAbs_VERTEX, old);
  }
  for (int i = 1; i <= old.Extent(); ++i)
    if (old(i).ShapeType() == TopAbs_EDGE)
      loose = std::max(loose, BRep_Tool::Tolerance(TopoDS::Edge(old(i))));
  const double cap = 10 * std::max(loose, Precision::Confusion());
  ShapeAncMap ef;
  TopExp::MapShapesAndUniqueAncestors(res, TopAbs_EDGE, TopAbs_FACE, ef);
  BRep_Builder bb;
  ShapeIMap    mended;
  for (int i = 1; i <= ef.Extent(); ++i)
  {
    const TopoDS_Edge& e = TopoDS::Edge(ef.FindKey(i));
    if (old.Contains(e) || BRep_Tool::Tolerance(e) <= cap || BRep_Tool::Degenerated(e) || !BRep_Tool::IsGeometric(e))
      continue;
    bool seam = false, free = false;
    for (const TopoDS_Shape& f : ef(i))
    {
      seam = seam || BRep_Tool::IsClosed(e, TopoDS::Face(f));
      free = free || BRepAdaptor_Surface(TopoDS::Face(f), false).GetType() >= GeomAbs_BezierSurface;
    }
    if (seam || !free)
      continue;
    ShapeAnalysis_Edge sae;
    double             before = 0;
    for (const TopoDS_Shape& f : ef(i))
    {
      double dev = 0;
      sae.CheckSameParameter(e, TopoDS::Face(f), dev);
      before = std::max(before, dev);
    }
    if (before <= std::max(cap, 1e-4))
      continue;
    // (Each face's curve, kept to put back.)
    std::vector<std::pair<TopoDS_Face, occ::handle<Geom2d_Curve>>> was;
    double                                                      f0 = 0, l0 = 0;
    for (const TopoDS_Shape& f : ef(i))
      was.emplace_back(TopoDS::Face(f), BRep_Tool::CurveOnSurface(e, TopoDS::Face(f), f0, l0));
    const double tol = BRep_Tool::Tolerance(e);
    double       after = 0;
    bool         ok    = true;
    for (const auto& [f, c] : was)
    {
      ShapeFix_Edge sfe;
      // (Taken off directly: ShapeFix's FixRemovePCurve keeps one that meets the edge's ends, as these do.)
      bb.UpdateEdge(e, occ::handle<Geom2d_Curve>(), f, tol);
      ok = ok && sfe.FixAddPCurve(e, f, false, std::max(loose, Precision::Confusion())) && !sfe.Status(ShapeExtend_FAIL);
      double dev = 0;
      if (ok)
        sae.CheckSameParameter(e, f, dev);
      after = std::max(after, dev);
    }
    if (!ok || after >= 0.5 * before)
    {
      for (const auto& [f, c] : was)
        if (!c.IsNull())
          bb.UpdateEdge(e, c, f, tol);
      continue;
    }
    occ::handle<BRep_TEdge>::DownCast(e.TShape())->Tolerance(std::max({1.05 * after, loose, Precision::Confusion()}));
    mended.Add(e);
  }
  if (mended.IsEmpty())
    return;
  // Their vertices: as tight as their edges and their curves' ends allow.
  ShapeAncMap ve;
  TopExp::MapShapesAndUniqueAncestors(res, TopAbs_VERTEX, TopAbs_EDGE, ve);
  for (int i = 1; i <= ve.Extent(); ++i)
  {
    const TopoDS_Vertex& v = TopoDS::Vertex(ve.FindKey(i));
    if (old.Contains(v) || std::none_of(ve(i).begin(), ve(i).end(), [&](const TopoDS_Shape& e) { return mended.Contains(e); }))
      continue;
    const gp_Pnt p    = BRep_Tool::Pnt(v);
    double       need = Precision::Confusion();
    for (const TopoDS_Shape& x : ve(i))
    {
      const TopoDS_Edge& e = TopoDS::Edge(x);
      need                 = std::max(need, BRep_Tool::Tolerance(e));
      if (BRep_Tool::Degenerated(e))
        continue;
      const BRepAdaptor_Curve c(e);
      for (const double t : {c.FirstParameter(), c.LastParameter()})
        need = std::max(need, 1.05 * p.Distance(c.Value(t)));
      const int k = ef.FindIndex(e);
      if (k == 0)
        continue;
      for (const TopoDS_Shape& f : ef(k))
      {
        const BRepAdaptor_Curve cf(e, TopoDS::Face(f));
        for (const double t : {cf.FirstParameter(), cf.LastParameter()})
          need = std::max(need, 1.05 * p.Distance(cf.Value(t)));
      }
    }
    if (need < BRep_Tool::Tolerance(v))
      occ::handle<BRep_TVertex>::DownCast(v.TShape())->Tolerance(need);
  }
}

bool all_solids(const std::vector<TopoDS_Shape>& l)
{
  for (const TopoDS_Shape& x : l)
    if (!TopExp_Explorer(x, TopAbs_SOLID).More())
      return false;
  return true;
}

// An edge of `s` bounding more than two faces.
bool non_manifold(const TopoDS_Shape& s)
{
  ShapeAncMap ef;
  TopExp::MapShapesAndUniqueAncestors(s, TopAbs_EDGE, TopAbs_FACE, ef);
  for (int i = 1; i <= ef.Extent(); ++i)
    if (ef(i).Extent() > 2)
      return true;
  return false;
}

// `r`'s volume less `a`'s and `t`'s, from the faces they don't share only (a face in both, its place and side the
// same, adds as much to each): those faces close up, so they are measured about one point (BRepGProp's own sum).
double volume_change(const std::vector<TopoDS_Shape>& a, const std::vector<TopoDS_Shape>& t, const TopoDS_Shape& r)
{
  NCollection_DataMap<TopoDS_Shape, int, TopTools_ShapeMapHasher> fwd, rvs;
  auto count = [&](const TopoDS_Shape& s, int by) {
    for (TopExp_Explorer x(s, TopAbs_FACE); x.More(); x.Next())
    {
      const TopAbs_Orientation o = x.Current().Orientation();
      if (o != TopAbs_FORWARD && o != TopAbs_REVERSED)
        continue;
      auto& m = o == TopAbs_FORWARD ? fwd : rvs;
      if (int* n = m.ChangeSeek(x.Current()))
        *n += by;
      else
        m.Bind(x.Current(), by);
    }
  };
  for (const TopoDS_Shape& x : a)
    count(x, -1);
  for (const TopoDS_Shape& x : t)
    count(x, -1);
  count(r, 1);
  // (In the shapes' own order, each face as often as it is in one and not the other: the inputs' turned over.)
  TopoDS_Compound c;
  BRep_Builder    bb;
  bb.MakeCompound(c);
  auto add = [&](const TopoDS_Shape& s, bool input) {
    for (TopExp_Explorer x(s, TopAbs_FACE); x.More(); x.Next())
    {
      const TopAbs_Orientation o = x.Current().Orientation();
      if (o != TopAbs_FORWARD && o != TopAbs_REVERSED)
        continue;
      int* n = (o == TopAbs_FORWARD ? fwd : rvs).ChangeSeek(x.Current());
      if (n == nullptr || (input ? *n >= 0 : *n <= 0))
        continue;
      *n += input ? 1 : -1;
      bb.Add(c, input ? x.Current().Reversed() : x.Current());
    }
  };
  add(r, false);
  for (const TopoDS_Shape& x : a)
    add(x, true);
  for (const TopoDS_Shape& x : t)
    add(x, true);
  GProp_GProps g;
  BRepGProp::VolumeProperties(c, g);
  return g.Mass();
}

// The sum of `xs`' box volumes: no more than their volumes'.
double box_volumes(const std::vector<TopoDS_Shape>& xs)
{
  double v = 0;
  for (const TopoDS_Shape& x : xs)
  {
    Bnd_Box b;
    BRepBndLib::Add(x, b);
    if (b.IsVoid())
      continue;
    double x0 = 0, y0 = 0, z0 = 0, x1 = 0, y1 = 0, z1 = 0;
    b.Get(x0, y0, z0, x1, y1, z1);
    v += (x1 - x0) * (y1 - y0) * (z1 - z0);
  }
  return v;
}

// Whether `r` is what the Boolean gives for solids that don't overlap: a
// union of their volume together, a cut of the target's, an empty common.
bool no_interaction(uint8_t op, const std::vector<TopoDS_Shape>& a, const std::vector<TopoDS_Shape>& t, const TopoDS_Shape& r)
{
  // (First the volume the faces that changed make, against ten times the tolerance below at the inputs' boxes: a
  // 1355-face part's whole volume took 0.7 s after its 0.3 s cut, a private document's.)
  const double most = 1e-8 * std::max(box_volumes(a) + box_volumes(t), 1e-12);
  if (std::abs(op == 2 ? volume_of(r) : volume_change(a, op == 0 ? t : std::vector<TopoDS_Shape>(), r)) > most)
    return false;
  // (Volumes of big parts take seconds: a cancel is looked at between them.)
  double va = 0, vt = 0;
  for (const TopoDS_Shape& x : a)
  {
    fail_if_cancelled();
    va += volume_of(x);
  }
  for (const TopoDS_Shape& x : t)
  {
    fail_if_cancelled();
    vt += volume_of(x);
  }
  fail_if_cancelled();
  const double v = volume_of(r), tol = 1e-9 * std::max(va + vt, 1e-12);
  switch (op)
  {
    case 0:
      return std::abs(v - (va + vt)) <= tol;
    case 1:
      return std::abs(v - va) <= tol;
    default:
      return v <= tol;
  }
}

// Whether two solids share material beside a crossing of their faces: where two faces cross at an angle, the insides of
// both solids meet. Told by points inside both, so a crossing they only touch along, or a sliver, doesn't count. Where
// `found` has solids, only material outside them counts. `unit`: a metre in the shapes' scale.
bool share_beside_crossing(BOPDS_DS& ds, const TopoDS_Shape& a, const TopoDS_Shape& t, const TopoDS_Shape& found, double unit = 1)
{
  constexpr size_t most_curves = 64;
  constexpr int    most_points = 7;
  // (The crossings as found, not the edges made of them: a corner known to 1 mm swallows those.)
  struct Crossing
  {
    occ::handle<Geom_Curve> curve;
    double                  from, to, length, tolerance;
    TopoDS_Face             face[2];
  };
  const bool                                   some = TopExp_Explorer(found, TopAbs_SOLID).More();
  ShapeIMap                                    kept;
  std::unique_ptr<BRepClass3d_SolidClassifier> in_found;
  const occ::handle<IntTools_Context>          ctx = new IntTools_Context;
  if (some)
    TopExp::MapShapes(found, TopAbs_EDGE, kept);
  // (Material beside a crossing whose edges bound the common isn't lost.)
  auto bounds = [&](const BOPDS_Curve& c) {
    if (!some || c.PaveBlocks().IsEmpty())
      return false;
    for (const occ::handle<BOPDS_PaveBlock>& pb : c.PaveBlocks())
    {
      int e = -1, same = -1;
      if (!ds.RealPaveBlock(pb)->HasEdge(e))
        return false;
      if (!kept.Contains(ds.Shape(ds.HasShapeSD(e, same) ? same : e)))
        return false;
    }
    return true;
  };
  std::vector<Crossing> crossings;
  for (BOPDS_InterfFF& ff : ds.InterfFF())
  {
    int f0, f1;
    ff.Indices(f0, f1);
    for (const BOPDS_Curve& c : ff.Curves())
    {
      const IntTools_Curve& ic = c.Curve();
      if (ic.Curve().IsNull() || bounds(c))
        continue;
      Crossing x{ic.Curve(), ic.Curve()->FirstParameter(), ic.Curve()->LastParameter(), 0, ic.Tolerance(), {TopoDS::Face(ds.Shape(f0)), TopoDS::Face(ds.Shape(f1))}};
      gp_Pnt   ends[2];
      if (ic.HasBounds())
        ic.Bounds(x.from, x.to, ends[0], ends[1]);
      if (Precision::IsInfinite(x.from) || Precision::IsInfinite(x.to))
        continue;
      const GeomAdaptor_Curve whole(x.curve, x.from, x.to);
      x.length = GCPnts_AbscissaPoint::Length(whole, 1e-6);
      crossings.push_back(std::move(x));
    }
  }
  std::sort(crossings.begin(), crossings.end(), [](const Crossing& x, const Crossing& y) { return x.length > y.length; });
  if (crossings.size() > most_curves)
    crossings.resize(most_curves);
  Bnd_Box box[2];
  BRepBndLib::Add(a, box[0]);
  BRepBndLib::Add(t, box[1]);
  const double                                 size = std::sqrt(std::min(box[0].SquareExtent(), box[1].SquareExtent()));
  std::unique_ptr<BRepClass3d_SolidClassifier> in[2];
  for (const Crossing& x : crossings)
  {
    fail_if_cancelled();
    const double depth = std::max({5e-6 * unit, 3e-5 * size, 2 * x.tolerance});
    for (int i = 0; i < most_points; ++i)
    {
      const gp_Pnt p = x.curve->Value(x.from + (x.to - x.from) * (i + 0.5) / most_points);
      gp_Vec       out[2];
      bool         known = true;
      for (int k = 0; k < 2 && known; ++k)
      {
        ShapeAnalysis_Surface on(BRep_Tool::Surface(x.face[k]));
        const gp_Pnt2d        uv = on.ValueOfUV(p, Precision::Confusion());
        gp_Pnt                q;
        BRepGProp_Face(x.face[k]).Normal(uv.X(), uv.Y(), q, out[k]);
        known = out[k].Magnitude() > 1e-12 && (!some || ctx->IsPointInOnFace(x.face[k], uv));
        if (known)
          out[k].Normalize();
      }
      // (As deep in one as in the other; nearly back to back, the shared wedge is too thin to look into.)
      const double wide = known ? 1 + out[0].Dot(out[1]) : 0;
      if (wide < 1e-2 || out[0].Crossed(out[1]).Magnitude() < 1e-3)
        continue;
      const gp_Pnt q  = p.Translated((out[0] + out[1]) * (-depth / wide));
      bool         is = !box[0].IsOut(q) && !box[1].IsOut(q);
      for (int k = 0; k < 2 && is; ++k)
      {
        if (!in[k])
          in[k] = std::make_unique<BRepClass3d_SolidClassifier>(k == 0 ? a : t);
        in[k]->Perform(q, Precision::Confusion());
        is = in[k]->State() == TopAbs_IN;
      }
      if (is && some)
      {
        if (!in_found)
          in_found = std::make_unique<BRepClass3d_SolidClassifier>(found);
        in_found->Perform(q, Precision::Confusion());
        is = in_found->State() == TopAbs_OUT;
      }
      if (is)
        return true;
    }
  }
  return false;
}

// Every tolerance of `c` as small as its curves and surfaces allow.
void tighten(const TopoDS_Shape& c)
{
  ShapeFix_ShapeTolerance().SetTolerance(c, Precision::Confusion());
  BRepLib::SameParameter(c, Precision::Confusion(), true);
  BRepLib::UpdateTolerances(c, true);
}

} // namespace

// (The copy's sub-shapes come in the same order.)
TopoDS_Shape tight_copy(const TopoDS_Shape& s)
{
  const TopoDS_Shape c = BRepBuilderAPI_Copy(s).Shape();
  tighten(c);
  return c;
}

// Whether the solids `r` hold together what two solids share, along lines over their box and over all the two could share.
// The point classifier alone puts some points outside a body inside it (1,024 points turned a right body down), so a line
// counts only where the classifier says so too.
bool lines_agree(const TopoDS_Shape& a, const TopoDS_Shape& t, const std::vector<TopoDS_Shape>& r, double unit)
{
  constexpr int                            most_lines = 64;
  const double                             least      = 1e-5 * unit;
  const size_t                             n          = r.size() + 2;
  std::vector<TopoDS_Shape>                of{a, t};
  std::vector<BRepClass3d_SolidClassifier> in(n);
  std::vector<IntCurvesFace_ShapeIntersector> on(n);
  Bnd_Box                                  box[3];
  double                                   lo[3][3], hi[3][3];
  of.insert(of.end(), r.begin(), r.end());
  for (size_t k = 0; k < n; ++k)
  {
    in[k].Load(of[k]);
    on[k].Load(of[k], Precision::Confusion());
    if (k < 2)
      BRepBndLib::Add(of[k], box[k]);
    else
      BRepBndLib::AddOptimal(of[k], box[2], false, false);
  }
  const bool some = !box[2].IsVoid();
  if (box[0].IsVoid() || box[1].IsVoid() || some == r.empty())
    return false;
  for (int k = 0; k < (some ? 3 : 2); ++k)
    box[k].Get(lo[k][0], lo[k][1], lo[k][2], hi[k][0], hi[k][1], hi[k][2]);
  auto where = [&](size_t k, const gp_Pnt& p) {
    if (k < 2 && box[k].IsOut(p))
      return TopAbs_OUT;
    in[k].Perform(p, Precision::Confusion());
    return in[k].State();
  };
  using Stretches = std::vector<std::pair<double, double>>;
  // Where a line is inside a body, added to `is`; nothing where it only touches one of its faces.
  auto inside = [&](size_t k, const gp_Lin& line, double length, Stretches& is) {
    on[k].Perform(line, 0, length);
    std::vector<double> at;
    for (int i = 1; on[k].IsDone() && i <= on[k].NbPnt(); ++i)
      at.push_back(on[k].WParameter(i));
    std::sort(at.begin(), at.end());
    at.erase(std::unique(at.begin(), at.end(), [](double x, double y) { return y - x < Precision::Confusion(); }), at.end());
    for (size_t i = 0; i + 1 < at.size(); i += 2)
      is.emplace_back(at[i], at[i + 1]);
    return on[k].IsDone() && at.size() % 2 == 0;
  };
  auto fraction = [](int i, int base) {
    double v = 0, f = 1;
    for (; i > 0; i /= base)
      v += (f /= base) * (i % base);
    return v;
  };
  int lines = 0, read = 0;
  for (int d = 0; d < 3; ++d)
    for (int i = some ? 1 : most_lines + 1; i <= 2 * most_lines; ++i)
    {
      fail_if_cancelled();
      // (Over all the solids could share too, for a piece left out.)
      const bool own = i <= most_lines;
      double     x[3];
      for (int e = 0; e < 3; ++e)
      {
        const double from = own ? lo[2][e] : std::max(lo[0][e], lo[1][e]), to = own ? hi[2][e] : std::min(hi[0][e], hi[1][e]);
        x[e] = from + (to - from) * fraction(i, e == (d + 1) % 3 ? 2 : 3);
      }
      const double from = std::min(lo[0][d], lo[1][d]) - 1e-3 * unit, to = std::max(hi[0][d], hi[1][d]) + 1e-3 * unit;
      x[d]              = from;
      const gp_Lin line(gp_Pnt(x[0], x[1], x[2]), gp_Dir(d == 0, d == 1, d == 2));
      ++lines;
      Stretches of_a, of_t, of_r, both;
      if (!inside(0, line, to - from, of_a) || (!of_a.empty() && !inside(1, line, to - from, of_t)))
        continue;
      bool crossed = true;
      for (size_t k = 2; crossed && k < n; ++k)
        crossed = inside(k, line, to - from, of_r);
      if (!crossed)
        continue;
      ++read;
      for (const auto& p : of_a)
        for (const auto& q : of_t)
          if (std::min(p.second, q.second) > std::max(p.first, q.first))
            both.emplace_back(std::max(p.first, q.first), std::min(p.second, q.second));
      std::vector<double> cuts;
      for (const Stretches* s : {&both, &of_r})
        for (const auto& p : *s)
          cuts.insert(cuts.end(), {p.first, p.second});
      std::sort(cuts.begin(), cuts.end());
      auto holds = [](const Stretches& s, double w) { return std::any_of(s.begin(), s.end(), [&](const auto& p) { return p.first < w && w < p.second; }); };
      for (size_t c = 0; c + 1 < cuts.size(); ++c)
      {
        const double mid = (cuts[c] + cuts[c + 1]) / 2;
        if (cuts[c + 1] - cuts[c] < least || holds(both, mid) == holds(of_r, mid))
          continue;
        const gp_Pnt       p  = line.Location().Translated(gp_Vec(line.Direction()) * mid);
        const TopAbs_State sa = where(0, p), st = where(1, p);
        TopAbs_State       sr = TopAbs_OUT;
        for (size_t k = 2; k < n && sr == TopAbs_OUT; ++k)
          sr = where(k, p);
        if (sa != TopAbs_ON && st != TopAbs_ON && sr != TopAbs_ON && (sr == TopAbs_IN) != (sa == TopAbs_IN && st == TopAbs_IN))
          return false;
      }
    }
  return 2 * read > lines;
}

// Whether `r` is what two solids share: on both sides of the middle of each of its faces (small pieces show there only),
// and along lines.
bool common_agrees(const TopoDS_Shape& a, const TopoDS_Shape& t, const TopoDS_Shape& r, double unit)
{
  constexpr double            steps[] = {5e-6, 1e-6, 3e-7};
  const TopoDS_Shape          of[2]   = {a, t};
  BRepClass3d_SolidClassifier in[2]   = {BRepClass3d_SolidClassifier(a), BRepClass3d_SolidClassifier(t)};
  Bnd_Box                     box[2];
  for (int k = 0; k < 2; ++k)
    BRepBndLib::Add(of[k], box[k]);
  auto where = [&](int k, const gp_Pnt& p) {
    if (box[k].IsOut(p))
      return TopAbs_OUT;
    in[k].Perform(p, Precision::Confusion());
    return in[k].State();
  };
  const occ::handle<IntTools_Context> ctx = new IntTools_Context;
  for (TopExp_Explorer f(r, TopAbs_FACE); f.More(); f.Next())
  {
    fail_if_cancelled();
    gp_Pnt   p, q;
    gp_Pnt2d uv;
    gp_Vec   out;
    if (BOPTools_AlgoTools3D::PointInFace(TopoDS::Face(f.Current()), p, uv, ctx) != 0)
      return false;
    BRepGProp_Face(TopoDS::Face(f.Current())).Normal(uv.X(), uv.Y(), q, out);
    if (out.Magnitude() < 1e-12)
      return false;
    for (const double side : {-1.0, 1.0})
    {
      // (Nearer too: a sliver may be thinner than the first step.)
      const bool right = std::any_of(std::begin(steps), std::end(steps), [&](double step) {
        const gp_Pnt       x  = p.Translated(out.Normalized() * (side * step * unit));
        const TopAbs_State sa = where(0, x), st = where(1, x);
        if (sa == TopAbs_ON || st == TopAbs_ON)
          return step == steps[0];
        return (sa == TopAbs_IN && st == TopAbs_IN) == (side < 0);
      });
      if (!right)
        return false;
    }
  }
  return lines_agree(a, t, {r}, unit);
}

namespace
{

// The body two solids share, sewn from the pieces of their faces that lie inside the other: OCCT hands out whole bodies
// only, so one open edge among the pieces loses them all. Null unless they close, the body is valid and points agree.
TopoDS_Shape common_of_pieces(BRepAlgoAPI_BooleanOperation& b, const TopoDS_Shape& a, const TopoDS_Shape& t, HHist& hist, double unit = 1)
{
  if (!b.Builder())
    return {};
  const auto&                         images  = b.Builder()->Images();
  const auto&                         shared  = b.Builder()->ShapesSD();
  const TopoDS_Shape                  side[2] = {a, t};
  const occ::handle<IntTools_Context> ctx     = new IntTools_Context;
  BRepClass3d_SolidClassifier         in[2]   = {BRepClass3d_SolidClassifier(a), BRepClass3d_SolidClassifier(t)};
  Bnd_Box                             box[2];
  BRepBndLib::Add(a, box[0]);
  BRepBndLib::Add(t, box[1]);
  auto where = [&](int k, const gp_Pnt& p) {
    if (box[k].IsOut(p))
      return TopAbs_OUT;
    in[k].Perform(p, Precision::Confusion());
    return in[k].State();
  };
  const double depth = std::max(1e-6 * unit, 1e-6 * std::sqrt(std::min(box[0].SquareExtent(), box[1].SquareExtent())));
  std::vector<std::pair<TopoDS_Shape, TopoDS_Face>> pieces;
  for (int k = 0; k < 2; ++k)
    for (TopExp_Explorer x(side[k], TopAbs_FACE); x.More(); x.Next())
    {
      fail_if_cancelled();
      const TopoDS_Face& f = TopoDS::Face(x.Current());
      Bnd_Box            fb;
      BRepBndLib::Add(f, fb);
      if (fb.IsOut(box[1 - k]))
        continue;
      ShapeList split;
      if (const ShapeList* l = images.Seek(f))
        split = *l;
      else
        split.Append(f);
      for (const TopoDS_Shape& one : split)
      {
        const TopoDS_Shape* twin  = shared.Seek(one);
        TopoDS_Face         piece = TopoDS::Face(twin ? *twin : one);
        gp_Pnt              p;
        gp_Pnt2d            uv;
        if (BOPTools_AlgoTools3D::PointInFace(piece, p, uv, ctx) != 0)
          return {};
        if (BOPTools_AlgoTools::IsSplitToReverse(piece, f, ctx))
          piece.Reverse();
        TopAbs_State at = where(1 - k, p);
        // (A face both solids have bounds the shared body once, where both lie on the same side of it.)
        if (at == TopAbs_ON && k == 0)
        {
          gp_Pnt q;
          gp_Vec out;
          BRepGProp_Face(piece).Normal(uv.X(), uv.Y(), q, out);
          if (out.Magnitude() < 1e-12)
            return {};
          at = where(1, p.Translated(out.Normalized() * -depth));
        }
        if (at == TopAbs_IN)
          pieces.emplace_back(f, piece);
      }
    }
  if (pieces.empty())
    return {};
  for (const double tol : {1e-6, 1e-5})
  {
    BRepBuilderAPI_Sewing sew(tol * unit);
    for (const auto& x : pieces)
      sew.Add(x.second);
    sew.Perform();
    fail_if_cancelled();
    if (sew.NbFreeEdges() != 0 || sew.NbMultipleEdges() != 0 || sew.SewedShape().IsNull())
      continue;
    BRep_Builder              bb;
    std::vector<TopoDS_Shape> solids;
    size_t                    faces = 0, held = 0;
    for (TopExp_Explorer f(sew.SewedShape(), TopAbs_FACE); f.More(); f.Next())
      ++faces;
    for (TopExp_Explorer x(sew.SewedShape(), TopAbs_SHELL); x.More(); x.Next())
    {
      TopoDS_Shell shell = TopoDS::Shell(x.Current());
      for (TopoDS_Iterator f(shell); f.More(); f.Next())
        ++held;
      shell.Closed(true);
      TopoDS_Solid solid;
      bb.MakeSolid(solid);
      bb.Add(solid, shell);
      BRepLib::OrientClosedSolid(solid);
      solids.push_back(solid);
    }
    if (solids.empty() || held != faces)
      continue;
    TopoDS_Compound r;
    bb.MakeCompound(r);
    for (const TopoDS_Shape& x : solids)
      bb.Add(r, x);
    if (!BRepCheck_Analyzer(r).IsValid() || !volume_possible(2, {a}, {t}, r) || volume_of(r) <= 0 || !common_agrees(a, t, r, unit))
      continue;
    // Every input shape goes to what is left of it in the body, or is gone.
    ShapeIMap left, all;
    TopExp::MapShapes(r, left);
    TopExp::MapShapes(a, all);
    TopExp::MapShapes(t, all);
    NCollection_DataMap<TopoDS_Shape, ShapeList, TopTools_ShapeMapHasher> of_face;
    for (const auto& [f, piece] : pieces)
    {
      if (!of_face.IsBound(f))
        of_face.Bind(f, ShapeList());
      of_face.ChangeFind(f).Append(piece);
    }
    hist = new BRepTools_History();
    for (int i = 1; i <= all.Extent(); ++i)
    {
      const TopoDS_Shape& o = all(i);
      if (!BRepTools_History::IsSupportedType(o))
        continue;
      ShapeList now;
      if (o.ShapeType() == TopAbs_SOLID)
        for (const TopoDS_Shape& x : solids)
          now.Append(x);
      else
      {
        const ShapeList* l = o.ShapeType() == TopAbs_FACE ? of_face.Seek(o) : images.Seek(o);
        ShapeList        from;
        if (l)
          from = *l;
        else if (o.ShapeType() != TopAbs_FACE)
          from.Append(o);
        for (const TopoDS_Shape& x : from)
        {
          const TopoDS_Shape* twin = shared.Seek(x);
          const TopoDS_Shape  s    = twin ? *twin : x;
          const TopoDS_Shape  m    = o.ShapeType() == TopAbs_FACE ? sew.Modified(s) : sew.ModifiedSubShape(s);
          if (left.Contains(m))
            now.Append(m);
        }
      }
      if (now.IsEmpty())
        hist->Remove(o);
      for (const TopoDS_Shape& m : now)
        if (!m.IsSame(o))
          hist->AddModified(o, m);
    }
    return r;
  }
  return {};
}
} // namespace

bool common_found_again(BRepAlgoAPI_BooleanOperation& b, const TopoDS_Shape& a, const TopoDS_Shape& t, double unit, bool parallel, TopoDS_Shape& out,
                        occ::handle<BRepTools_History>& hist)
{
  if (b.DSFiller() == nullptr || !share_beside_crossing(*b.DSFiller()->PDS(), a, t, out, unit))
    return false;
  HHist        whole = new BRepTools_History();
  TopoDS_Shape tight[2];
  for (int k = 0; k < 2; ++k)
  {
    const TopoDS_Shape& s = k == 0 ? a : t;
    BRepBuilderAPI_Copy copy(s);
    tight[k] = copy.Shape();
    whole->Merge(new BRepTools_History(to_list(std::vector<TopoDS_Shape>{s}), copy));
    tighten(tight[k]);
  }
  BRepAlgoAPI_Common again;
  again.SetArguments(to_list(std::vector<TopoDS_Shape>{tight[0]}));
  again.SetTools(to_list(std::vector<TopoDS_Shape>{tight[1]}));
  again.SetRunParallel(parallel);
  again.Build(new_cancel_indicator()->Start());
  fail_if_cancelled();
  if (again.HasErrors() || !again.IsDone())
    return false;
  TopoDS_Shape r = again.Shape();
  HHist        h;
  if (volume_of(r) > 0 && BRepCheck_Analyzer(r).IsValid() && volume_possible(2, {tight[0]}, {tight[1]}, r)
      && !share_beside_crossing(*again.DSFiller()->PDS(), tight[0], tight[1], r, unit)
      && common_agrees(tight[0], tight[1], r, unit))
    h = again.History();
  else
    r = common_of_pieces(again, tight[0], tight[1], h, unit);
  if (r.IsNull())
    return false;
  whole->Merge(h);
  out  = r;
  hist = whole;
  return true;
}

namespace
{

// Whether some solid of `t` reaches into one of `a`: a point just inside a
// face of a tool (at its middle) inside an argument.
bool tools_reach_in(const std::vector<TopoDS_Shape>& a, const std::vector<TopoDS_Shape>& t)
{
  // (Each solid's classifier is built once, and only for points in an argument's box: cf-snap-hook's cuts that miss
  // took 0.4 s each in classifiers rebuilt per face.)
  std::vector<Bnd_Box>                                     boxes(a.size());
  std::vector<std::unique_ptr<BRepClass3d_SolidClassifier>> in_a(a.size());
  for (size_t i = 0; i < a.size(); ++i)
    BRepBndLib::Add(a[i], boxes[i]);
  for (const TopoDS_Shape& x : t)
  {
    Bnd_Box bx;
    BRepBndLib::Add(x, bx);
    const double eps = 1e-6 * std::sqrt(bx.SquareExtent());
    if (std::all_of(boxes.begin(), boxes.end(), [&](const Bnd_Box& b) { return b.IsOut(bx); }))
      continue;
    std::unique_ptr<BRepClass3d_SolidClassifier> in_x;
    for (TopExp_Explorer fx(x, TopAbs_FACE); fx.More(); fx.Next())
    {
      // (Each face classifies against whole solids: seconds on a knurl's 10k faces, so a cancel looks here.)
      fail_if_cancelled();
      const TopoDS_Face& f = TopoDS::Face(fx.Current());
      double             u0, u1, v0, v1;
      BRepTools::UVBounds(f, u0, u1, v0, v1);
      BRepGProp_Face gf(f);
      gp_Pnt         p;
      gp_Vec         n;
      gf.Normal(0.5 * (u0 + u1), 0.5 * (v0 + v1), p, n);
      if (n.Magnitude() < 1e-12)
        continue;
      // Into the tool (BRepGProp_Face's normal is the face's outward one).
      const gp_Pnt q = p.Translated(-n.Normalized() * eps);
      std::vector<size_t> inside;
      for (size_t i = 0; i < a.size(); ++i)
        if (!boxes[i].IsOut(q))
          inside.push_back(i);
      if (inside.empty())
        continue;
      if (!in_x)
        in_x = std::make_unique<BRepClass3d_SolidClassifier>(x);
      in_x->Perform(q, eps * 1e-3);
      if (in_x->State() != TopAbs_IN)
        continue;
      for (const size_t i : inside)
      {
        if (!in_a[i])
          in_a[i] = std::make_unique<BRepClass3d_SolidClassifier>(a[i]);
        in_a[i]->Perform(q, eps * 1e-3);
        if (in_a[i]->State() == TopAbs_IN)
          return true;
      }
    }
  }
  return false;
}

} // namespace

// After a Boolean that grew the process by more than 512 MB: what it freed
// handed back to the system (glibc keeps freed memory in its per-thread
// arenas, so each big Boolean started from the last one's peak: the app grew
// to 16.7 GB over a knurl document's regenerations, lead 10-30).
size_t process_resident_bytes() { return resident_bytes(); }

void trim_if_grown(size_t start)
{
#if defined(__linux__) && defined(__GLIBC__)
  const size_t now = resident_bytes();
  if (now > start && now - start > (size_t(512) << 20))
    malloc_trim(0);
#else
  (void)start;
#endif
}

struct TrimAfter
{
  size_t start = resident_bytes();
  TrimAfter() = default;
  TrimAfter(const TrimAfter&)            = delete;
  TrimAfter& operator=(const TrimAfter&) = delete;
  ~TrimAfter() { trim_if_grown(start); }
};

// A Boolean's solid without its faces narrower than Parasolid's 1e-5 m, as live's (live/bool/q-union-merge: the step
// face between two blocks' tops 0.1 to 10 um apart is gone, the tops stay two faces; at 20 um it stays; asm-isaac-ball
// e54410's 2 um step). Such a face: one wire of two long edges within 1e-5 m of each other all along and short ones (at
// most 1e-5 m long) between their ends. (A face as narrow only in part stays: a04711's 0.05 mm² wedge, 1 to 110 um
// wide, kept by live.) Its first long edge then stands for both, its short edges go and their ends join; the result
// kept only valid. A lens too: one wire of two edges between the same two vertices, within 1e-5 m of each other all
// along (c2-gamma-imported's Boolean 2: two r 1 mm holes meeting 5 um off-centre, live's circles one edge).
static TopoDS_Shape drop_strip_faces(const TopoDS_Shape& s, HHist& hist, std::vector<TopoDS_Vertex>& joined)
{
  constexpr double tol = 1e-5 * (1 + 1e-9);
  if (!TopExp_Explorer(s, TopAbs_SOLID).More() || TopExp_Explorer(s, TopAbs_FACE, TopAbs_SHELL).More())
    return s;
  auto length = [](const TopoDS_Edge& e) { return GCPnts_AbscissaPoint::Length(BRepAdaptor_Curve(e)); };
  // The largest distance from `a`'s points to `b`, past `tol` soon given up.
  auto apart = [&](const TopoDS_Edge& a, const TopoDS_Edge& b) {
    BRepAdaptor_Curve  ca(a), cb(b);
    ShapeAnalysis_Curve sa;
    double             worst = 0;
    for (int i = 0; i <= 8 && worst <= tol; ++i)
    {
      gp_Pnt proj;
      double par;
      const gp_Pnt p = ca.Value(ca.FirstParameter() + (ca.LastParameter() - ca.FirstParameter()) * i / 8);
      worst          = std::max(worst, sa.Project(cb, p, Precision::Confusion(), proj, par, true));
    }
    return worst;
  };
  auto plane_out = [](const TopoDS_Face& f) {
    const gp_Ax3 at = BRepAdaptor_Surface(f, false).Plane().Position();
    return at.Direct() == (f.Orientation() != TopAbs_REVERSED) ? at.Direction() : at.Direction().Reversed();
  };
  // (Its maps only once a face may be one: most results have none.)
  ShapeAncMap ef, ve;
  bool        mapped = false;
  occ::handle<BRepTools_ReShape> rs = new BRepTools_ReShape();
  ShapeIMap                      touched;
  std::vector<TopoDS_Vertex>     made;
  BRep_Builder                   bb;
  int                            dropped = 0;
  // (Lenses side by side share their ends: the second takes the first's joined vertices.)
  NCollection_DataMap<TopoDS_Shape, TopoDS_Vertex, TopTools_ShapeMapHasher> lensv;
  for (TopExp_Explorer fx(s, TopAbs_FACE); fx.More(); fx.Next())
  {
    const TopoDS_Face& f = TopoDS::Face(fx.Current());
    // (Cheap first: every vertex of it near another of it.)
    ShapeIMap vs;
    TopExp::MapShapes(f, TopAbs_VERTEX, vs);
    const bool lens = vs.Extent() == 2;
    if (!lens && (vs.Extent() < 4 || vs.Extent() % 2 != 0))
      continue;
    bool paired = true;
    for (int i = 1; i <= vs.Extent() && paired && !lens; ++i)
    {
      const gp_Pnt p    = BRep_Tool::Pnt(TopoDS::Vertex(vs(i)));
      bool         close = false;
      for (int j = 1; j <= vs.Extent() && !close; ++j)
        close = j != i && p.Distance(BRep_Tool::Pnt(TopoDS::Vertex(vs(j)))) <= tol;
      paired = close;
    }
    if (!paired)
      continue;
    int nw = 0;
    for (TopExp_Explorer wx(f, TopAbs_WIRE); wx.More(); wx.Next())
      ++nw;
    if (nw != 1)
      continue;
    std::vector<TopoDS_Edge> lng, shrt;
    bool                     ok = true;
    for (TopExp_Explorer ex(f, TopAbs_EDGE); ex.More() && ok; ex.Next())
    {
      const TopoDS_Edge& e = TopoDS::Edge(ex.Current());
      ok                   = !BRep_Tool::Degenerated(e) && !BRep_Tool::IsClosed(e, f) && !touched.Contains(e);
      if (ok)
        (length(e) <= tol ? shrt : lng).push_back(e);
      ok = ok && lng.size() <= 2;
    }
    if (!ok || lng.size() != 2 || shrt.empty() != lens || lng[0].IsSame(lng[1]))
      continue;
    if (!mapped)
    {
      TopExp::MapShapesAndUniqueAncestors(s, TopAbs_EDGE, TopAbs_FACE, ef);
      TopExp::MapShapesAndAncestors(s, TopAbs_VERTEX, TopAbs_EDGE, ve);
      mapped = true;
    }
    const TopoDS_Edge &keep = lng[0], &drop = lng[1];
    const int          ik = ef.FindIndex(keep), id = ef.FindIndex(drop);
    if (ik == 0 || id == 0 || ef(ik).Extent() != 2 || ef(id).Extent() != 2)
      continue;
    const TopoDS_Face f1 = TopoDS::Face(ef(ik).First().IsSame(f) ? ef(ik).Last() : ef(ik).First());
    const TopoDS_Face f2 = TopoDS::Face(ef(id).First().IsSame(f) ? ef(id).Last() : ef(id).First());
    if (f1.IsSame(f2) || f1.IsSame(f) || f2.IsSame(f))
      continue;
    // (Between two planes only: live keeps e54410's 2.3 um flat between two cylinders, Extrude 17.)
    if (!lens && (BRepAdaptor_Surface(f1, false).GetType() != GeomAbs_Plane || BRepAdaptor_Surface(f2, false).GetType() != GeomAbs_Plane))
      continue;
    // (A step only, as live's, between planes that face the same way: the PEM S nut's 7 um flat between two of its planes
    // 138 degrees apart is one of live's 92 faces, and a foil's walls stand between two that face away from each other.)
    if (!lens && !plane_out(f1).IsEqual(plane_out(f2), 1e-6))
      continue;
    const double d = std::max(apart(keep, drop), apart(drop, keep));
    if (d > tol)
      continue;
    TopoDS_Vertex a0, a1, b0, b1;
    TopExp::Vertices(keep, a0, a1);
    TopExp::Vertices(drop, b0, b1);
    if (a0.IsSame(a1) || b0.IsSame(b1))
      continue;
    const gp_Pnt pa0 = BRep_Tool::Pnt(a0), pa1 = BRep_Tool::Pnt(a1);
    const bool   same = pa0.Distance(BRep_Tool::Pnt(b0)) <= pa0.Distance(BRep_Tool::Pnt(b1));
    const TopoDS_Vertex m0 = same ? b0 : b1, m1 = same ? b1 : b0;
    for (const TopoDS_Shape& x : {TopoDS_Shape(a0), TopoDS_Shape(a1), TopoDS_Shape(m0), TopoDS_Shape(m1)})
      ok = ok && (!touched.Contains(x) || (lens && lensv.IsBound(x)));
    if (!ok)
      continue;
    // The joined ends: each keep's vertex where it was, wide enough for the dropped one's edges, with its parameters
    // on those edges.
    TopoDS_Vertex nv[2];
    const TopoDS_Vertex olds[2][2] = {{a0, m0}, {a1, m1}};
    for (int k = 0; k < 2; ++k)
    {
      const TopoDS_Vertex &va = olds[k][0], &vb = olds[k][1];
      const double         t  = std::max(BRep_Tool::Tolerance(va), BRep_Tool::Tolerance(vb) + BRep_Tool::Pnt(va).Distance(BRep_Tool::Pnt(vb))) * (1 + 1e-9);
      if (lens && lensv.IsBound(va))
      {
        nv[k] = lensv(va);
        bb.UpdateVertex(nv[k], std::max(t, BRep_Tool::Tolerance(nv[k])));
      }
      else
        nv[k] = rs->CopyVertex(va, t);
      if (lens)
        lensv.Bind(va, nv[k]);
      const int iv            = ve.FindIndex(vb);
      for (const TopoDS_Shape& e : iv ? ve(iv) : ShapeList())
      {
        double par;
        if (BRep_Tool::Parameter(vb, TopoDS::Edge(e), par))
          bb.UpdateVertex(nv[k], par, TopoDS::Edge(e), t);
      }
    }
    TopoDS_Edge ne = TopoDS::Edge(keep.Oriented(TopAbs_FORWARD).EmptyCopied());
    bb.Add(ne, nv[0].Oriented(TopAbs_FORWARD));
    bb.Add(ne, nv[1].Oriented(TopAbs_REVERSED));
    bb.UpdateEdge(ne, std::max(BRep_Tool::Tolerance(keep), BRep_Tool::Tolerance(drop) + d) * (1 + 1e-9));
    // (Its curve on the dropped edge's face too.)
    ShapeFix_Edge().FixAddPCurve(ne, f2, false, BRep_Tool::Tolerance(ne));
    // (In the dropped edge's period on a periodic face: c2-gamma-imported's second lens, on a hole's cylinder, got one
    // a turn away, the cylinder's wire then open.)
    {
      double                          da = 0, db = 0, na = 0, nb = 0;
      const occ::handle<Geom2d_Curve> pd = BRep_Tool::CurveOnSurface(drop, f2, da, db);
      const occ::handle<Geom2d_Curve> pn = BRep_Tool::CurveOnSurface(ne, f2, na, nb);
      const BRepAdaptor_Surface       sf(f2, false);
      if (!pd.IsNull() && !pn.IsNull() && (sf.IsUPeriodic() || sf.IsVPeriodic()))
      {
        const gp_Vec2d off(pn->Value(na), pd->Value(same ? da : db));
        const double   ku = sf.IsUPeriodic() ? std::round(off.X() / sf.UPeriod()) : 0, kv = sf.IsVPeriodic() ? std::round(off.Y() / sf.VPeriod()) : 0;
        if (ku != 0 || kv != 0)
        {
          const occ::handle<Geom2d_Curve> moved = occ::down_cast<Geom2d_Curve>(pn->Copy());
          moved->Translate(gp_Vec2d(ku * (sf.IsUPeriodic() ? sf.UPeriod() : 0), kv * (sf.IsVPeriodic() ? sf.VPeriod() : 0)));
          bb.UpdateEdge(ne, moved, f2, BRep_Tool::Tolerance(ne));
        }
      }
    }
    made.push_back(nv[0]);
    made.push_back(nv[1]);
    rs->Replace(keep.Oriented(TopAbs_FORWARD), ne);
    rs->Replace(drop.Oriented(TopAbs_FORWARD), (same ? ne : TopoDS::Edge(ne.Reversed())));
    for (int k = 0; k < 2; ++k)
    {
      rs->Replace(olds[k][0].Oriented(TopAbs_FORWARD), nv[k].Oriented(TopAbs_FORWARD));
      rs->Replace(olds[k][1].Oriented(TopAbs_FORWARD), nv[k].Oriented(TopAbs_FORWARD));
    }
    for (const TopoDS_Edge& e : shrt)
      rs->Remove(e);
    rs->Remove(f);
    for (const TopoDS_Shape& x : {TopoDS_Shape(keep), TopoDS_Shape(drop), TopoDS_Shape(a0), TopoDS_Shape(a1), TopoDS_Shape(m0), TopoDS_Shape(m1), TopoDS_Shape(f1), TopoDS_Shape(f2)})
      touched.Add(x);
    for (const TopoDS_Edge& e : shrt)
      touched.Add(e);
    ++dropped;
  }
  if (dropped == 0)
    return s;
  const TopoDS_Shape out = rs->Apply(s);
  int                n0 = 0, n1 = 0;
  for (TopExp_Explorer x(s, TopAbs_SOLID); x.More(); x.Next())
    ++n0;
  for (TopExp_Explorer x(out, TopAbs_SOLID); x.More(); x.Next())
    ++n1;
  // (Its changed faces and its shells checked: the whole part's check was 280 ms of c2-gamma-imported's Boolean 2.)
  if (out.IsNull() || n0 != n1 || !changed_faces_valid(s, out))
    return s;
  if (hist.IsNull())
    hist = new BRepTools_History();
  hist->Merge(rs->History());
  // (The ends joined before, as they are now, and these.)
  for (TopoDS_Vertex& v : joined)
  {
    const TopoDS_Shape now = rs->Value(v);
    if (!now.IsNull() && now.ShapeType() == TopAbs_VERTEX)
      v = TopoDS::Vertex(now);
  }
  joined.insert(joined.end(), made.begin(), made.end());
  return out;
}

static TopoDS_Shape collapse_short_edges(const TopoDS_Shape& out, HHist& hist, const std::vector<TopoDS_Vertex>& joined)
{
  constexpr double tol    = 1e-5 * (1 + 1e-9);
  auto             length = [](const TopoDS_Edge& e) { return GCPnts_AbscissaPoint::Length(BRepAdaptor_Curve(e)); };
  BRep_Builder     bb;
  // A straight edge of at most 1e-5 m left at a joined end between two planes (the step's other side's jog:
  // e54410's 1.2 and 2 um edges, live's none): its ends one.
  ShapeAncMap ef2, ve2;
  TopExp::MapShapesAndUniqueAncestors(out, TopAbs_EDGE, TopAbs_FACE, ef2);
  TopExp::MapShapesAndAncestors(out, TopAbs_VERTEX, TopAbs_EDGE, ve2);
  ShapeIMap at;
  for (const TopoDS_Vertex& v : joined)
    at.Add(v);
  occ::handle<BRepTools_ReShape> r2 = new BRepTools_ReShape();
  ShapeIMap                      used;
  int                            collapsed = 0;
  for (int i = 1; i <= ef2.Extent(); ++i)
  {
    const TopoDS_Edge& e = TopoDS::Edge(ef2.FindKey(i));
    if (ef2(i).Extent() != 2 || BRep_Tool::Degenerated(e) || BRepAdaptor_Curve(e).GetType() != GeomAbs_Line || length(e) > tol)
      continue;
    TopoDS_Vertex v0, v1;
    TopExp::Vertices(e, v0, v1);
    if (v0.IsSame(v1) || (!at.Contains(v0) && !at.Contains(v1)) || used.Contains(v0) || used.Contains(v1))
      continue;
    if (BRepAdaptor_Surface(TopoDS::Face(ef2(i).First()), false).GetType() != GeomAbs_Plane
        || BRepAdaptor_Surface(TopoDS::Face(ef2(i).Last()), false).GetType() != GeomAbs_Plane)
      continue;
    const TopoDS_Vertex& stay = at.Contains(v0) ? v0 : v1;
    const TopoDS_Vertex& go   = stay.IsSame(v0) ? v1 : v0;
    const double         t    = std::max(BRep_Tool::Tolerance(stay), BRep_Tool::Tolerance(go) + BRep_Tool::Pnt(stay).Distance(BRep_Tool::Pnt(go))) * (1 + 1e-9);
    const TopoDS_Vertex  nv   = r2->CopyVertex(stay, t);
    const int            iv   = ve2.FindIndex(go);
    for (const TopoDS_Shape& x : iv ? ve2(iv) : ShapeList())
    {
      double par;
      if (!x.IsSame(e) && BRep_Tool::Parameter(go, TopoDS::Edge(x), par))
        bb.UpdateVertex(nv, par, TopoDS::Edge(x), t);
    }
    r2->Replace(stay.Oriented(TopAbs_FORWARD), nv.Oriented(TopAbs_FORWARD));
    r2->Replace(go.Oriented(TopAbs_FORWARD), nv.Oriented(TopAbs_FORWARD));
    r2->Remove(e);
    used.Add(v0);
    used.Add(v1);
    ++collapsed;
  }
  if (collapsed == 0)
    return out;
  const TopoDS_Shape out2 = r2->Apply(out);
  if (out2.IsNull() || !changed_faces_valid(out, out2))
    return out;
  hist->Merge(r2->History());
  return out2;
}

// A fuse's slits filled: two planar faces facing each other across 1e-7..1e-5 m take the prism between them where they
// overlap, as live (c2-gamma-imported's Boolean 2: two imported bodies 5 um apart, their faces' tolerances 1e-7; ours
// left a slit of 121 mm2 of faces and the walls by it in pieces); where a fill's end meets a wall, the step's two
// vertices across the gap one, as live's. `s` itself where none or the fill fails.
static TopoDS_Shape without_slits(const TopoDS_Shape& s, HHist& hist)
{
  constexpr double most = 1e-5 * (1 + 1e-9), least = 1e-7;
  struct Flat
  {
    TopoDS_Face f;
    gp_Pln      pl;
    Bnd_Box     box;
  };
  std::vector<Flat> flats;
  for (TopExp_Explorer x(s, TopAbs_FACE); x.More(); x.Next())
  {
    Flat a{TopoDS::Face(x.Current()), gp_Pln(), Bnd_Box()};
    if (!outer_plane(a.f, a.pl))
      continue;
    BRepBndLib::Add(a.f, a.box);
    a.box.Enlarge(most);
    flats.push_back(a);
  }
  if (flats.size() < 2 || flats.size() > 20000)
    return s;
  const KernelTimer timer("boolean.slits");
  // By the planes' direction (one sign) to a micro-radian, along it by place: only planes at most `most` apart compared.
  std::map<std::array<long long, 3>, std::vector<std::pair<double, size_t>>> along;
  for (size_t i = 0; i < flats.size(); ++i)
  {
    gp_Dir d = flats[i].pl.Axis().Direction();
    if (d.X() < -1e-6 || (d.X() <= 1e-6 && (d.Y() < -1e-6 || (d.Y() <= 1e-6 && d.Z() < 0))))
      d.Reverse();
    along[{std::llround(d.X() * 1e6), std::llround(d.Y() * 1e6), std::llround(d.Z() * 1e6)}].push_back({gp_Vec(d).Dot(gp_Vec(flats[i].pl.Location().XYZ())), i});
  }
  // A slit is filled only where it is walled in: each side of the fill on a wall of the result running across it
  // (live keeps a slit open where it meets a round or an open slot).
  const auto walled = [&](const TopoDS_Shape& face, const gp_Dir& n0, double g) {
    for (TopExp_Explorer e(face, TopAbs_EDGE); e.More(); e.Next())
    {
      BRepAdaptor_Curve cu(TopoDS::Edge(e.Current()));
      if (cu.GetType() != GeomAbs_Line)
        return false;
      const gp_Pnt m = cu.Value(0.5 * (cu.FirstParameter() + cu.LastParameter())), top = m.Translated(gp_Vec(n0) * g);
      bool on = false;
      for (const Flat& w : flats)
        if (!on && std::abs(w.pl.Axis().Direction().Dot(n0)) <= 1e-9 && w.pl.Distance(m) <= least && w.pl.Distance(top) <= least
            && !w.box.IsOut(m) && !w.box.IsOut(top))
          on = true;
      if (!on)
        return false;
    }
    return true;
  };
  ShapeList           prisms;
  std::vector<gp_Pnt> corners;
  for (auto& [key, group] : along)
  {
    std::sort(group.begin(), group.end());
    for (size_t gi = 0; gi < group.size(); ++gi)
    for (size_t gj = gi + 1; gj < group.size() && group[gj].first - group[gi].first <= most; ++gj)
    {
      const Flat &a = flats[group[gi].second], &b0 = flats[group[gj].second];
      const gp_Dir na = a.pl.Axis().Direction(), nb = b0.pl.Axis().Direction();
      if (a.box.IsOut(b0.box) || !na.IsOpposite(nb, 1e-9))
        continue;
      // (Either way round: the one whose outside faces the other first.)
      const bool  ab = gp_Vec(a.pl.Location(), b0.pl.Location()).Dot(gp_Vec(na)) > 0;
      const Flat& f0 = ab ? a : b0;
      const Flat& b  = ab ? b0 : a;
      const gp_Dir n0 = f0.pl.Axis().Direction();
      // b in front of f0, across the gap.
      const double g = gp_Vec(f0.pl.Location(), b.pl.Location()).Dot(gp_Vec(n0));
      if (g < least || g > most)
        continue;
      gp_Trsf back;
      back.SetTranslation(gp_Vec(n0) * -g);
      BRepAlgoAPI_Common common(f0.f, BRepBuilderAPI_Transform(b.f, back, true).Shape());
      if (!common.IsDone() || common.HasErrors())
        return s;
      for (TopExp_Explorer c(common.Shape(), TopAbs_FACE); c.More(); c.Next())
      {
        GProp_GProps p;
        BRepGProp::SurfaceProperties(c.Current(), p);
        if (p.Mass() <= most * most || !walled(c.Current(), n0, g))
          continue;
        BRepPrimAPI_MakePrism prism(c.Current(), gp_Vec(n0) * g);
        if (!prism.IsDone())
          return s;
        prisms.Append(prism.Shape());
        for (TopExp_Explorer v(prism.Shape(), TopAbs_VERTEX); v.More(); v.Next())
          corners.push_back(BRep_Tool::Pnt(TopoDS::Vertex(v.Current())));
      }
    }
  }
  if (prisms.IsEmpty())
    return s;
  ShapeList args;
  args.Append(s);
  BRepAlgoAPI_Fuse fuse;
  fuse.SetArguments(args);
  fuse.SetTools(prisms);
  fuse.SetRunParallel(false);
  fuse.Build();
  if (!fuse.IsDone() || fuse.HasErrors())
    return s;
  const TopoDS_Shape out = fuse.Shape();
  int                n0 = 0, n1 = 0;
  for (TopExp_Explorer x(s, TopAbs_SOLID); x.More(); x.Next())
    ++n0;
  for (TopExp_Explorer x(out, TopAbs_SOLID); x.More(); x.Next())
    ++n1;
  if (out.IsNull() || n1 == 0 || n1 > n0 || !changed_faces_valid(s, out))
    return s;
  if (hist.IsNull())
    hist = new BRepTools_History();
  hist->Merge(fuse.History());
  // (The fills' edges across the gap, at a step a fill's end leaves at a wall or along a wall's corner: their ends one,
  // as live's.)
  std::vector<TopoDS_Vertex> joined;
  ShapeIMap                  vs;
  TopExp::MapShapes(out, TopAbs_VERTEX, vs);
  for (int i = 1; i <= vs.Extent(); ++i)
  {
    const gp_Pnt p = BRep_Tool::Pnt(TopoDS::Vertex(vs(i)));
    if (std::any_of(corners.begin(), corners.end(), [&](const gp_Pnt& c) { return c.Distance(p) <= least; }))
      joined.push_back(TopoDS::Vertex(vs(i)));
  }
  return collapse_short_edges(out, hist, joined);
}

static TopoDS_Shape without_strips(const TopoDS_Shape& s, HHist& hist)
{
  static const bool keep = std::getenv("NOSHAPE_BOOL_KEEP_STRIPS") != nullptr;
  if (keep)
    return s;
  const KernelTimer timer("boolean.strips");
  // (Again while it drops one: two strips sharing a face are dropped one at a time, as e54410's step and the 1.2 um
  // wide piece of a bottom next to it.)
  TopoDS_Shape               out = s;
  std::vector<TopoDS_Vertex> joined;
  for (int pass = 0; pass < 4; ++pass)
  {
    const TopoDS_Shape again = drop_strip_faces(out, hist, joined);
    if (again.IsSame(out))
      break;
    out = again;
  }
  return joined.empty() ? out : collapse_short_edges(out, hist, joined);
}

namespace
{
double face_area(const TopoDS_Shape& f)
{
  GProp_GProps p;
  BRepGProp::SurfaceProperties(f, p);
  return p.Mass();
}

// Where a line along a cylinder face's axis crosses its boundary: at `v` on the face, `t` on edge `e`.
struct TurnCut
{
  double      v;
  TopoDS_Edge e;
  double      t;
};

// A line on face `f` at `u` from `a` to `b` (a.v < b.v).
struct TurnChord
{
  TopoDS_Face f;
  double      u;
  TurnCut     a, b;
};

// `x` with `chords` cutting their faces, built directly: the crossed edges in pieces at the crossings, each cut face
// the regions its boundary and lines enclose, `hist` the pieces; null where a face isn't one loop or a crossing falls
// on a vertex (BRepFeat's then).
TopoDS_Shape turns_cut(const TopoDS_Shape& x, const std::vector<TurnChord>& chords, occ::handle<BRepTools_History>& hist)
{
  BRep_Builder B;
  using EdgeCuts = std::vector<std::pair<double, TopoDS_Vertex>>;
  NCollection_DataMap<TopoDS_Shape, EdgeCuts, TopTools_ShapeMapHasher> cuts;
  // Each line's ends a new vertex on the crossed edge (one where two faces' lines cross an edge at one point).
  const auto vertex_at = [&](const TurnCut& c, const TopoDS_Face& f, double u) -> TopoDS_Vertex {
    double a = 0, b = 0;
    BRep_Tool::Range(c.e, a, b);
    const BRepAdaptor_Curve curve(c.e);
    const gp_Pnt            p   = curve.Value(c.t);
    const double            tol = BRep_Tool::Tolerance(c.e);
    if (p.Distance(curve.Value(a)) <= 4 * tol || p.Distance(curve.Value(b)) <= 4 * tol)
      return TopoDS_Vertex();
    if (!cuts.IsBound(c.e))
      cuts.Bind(c.e, EdgeCuts());
    EdgeCuts& on = cuts.ChangeFind(c.e);
    for (const auto& [t, v] : on)
      if (std::abs(t - c.t) <= 1e-9 * std::max(1.0, std::abs(b - a)))
        return v;
    TopoDS_Vertex   v;
    TopLoc_Location loc;
    const gp_Pnt    q = BRep_Tool::Surface(f, loc)->Value(u, c.v).Transformed(loc.Transformation());
    B.MakeVertex(v, p, std::max(tol, 2 * p.Distance(q)));
    on.emplace_back(c.t, v);
    return v;
  };
  std::vector<std::pair<TopoDS_Vertex, TopoDS_Vertex>> ends;
  for (const TurnChord& c : chords)
  {
    const TopoDS_Vertex va = vertex_at(c.a, c.f, c.u), vb = vertex_at(c.b, c.f, c.u);
    if (va.IsNull() || vb.IsNull() || va.IsSame(vb))
      return TopoDS_Shape();
    ends.emplace_back(va, vb);
  }
  BRepTools_ReShape                    rs;
  const occ::handle<BRepTools_History> h = new BRepTools_History();
  // Each crossed edge's pieces, in order along it.
  NCollection_DataMap<TopoDS_Shape, std::vector<TopoDS_Edge>, TopTools_ShapeMapHasher> pieces;
  for (NCollection_DataMap<TopoDS_Shape, EdgeCuts, TopTools_ShapeMapHasher>::Iterator it(cuts); it.More(); it.Next())
  {
    const TopoDS_Edge e = TopoDS::Edge(it.Key().Oriented(TopAbs_FORWARD));
    EdgeCuts          on = it.Value();
    std::sort(on.begin(), on.end(), [](const auto& p, const auto& q) { return p.first < q.first; });
    double a = 0, b = 0;
    BRep_Tool::Range(e, a, b);
    std::vector<std::pair<double, TopoDS_Vertex>> stops{{a, TopExp::FirstVertex(e)}};
    stops.insert(stops.end(), on.begin(), on.end());
    stops.emplace_back(b, TopExp::LastVertex(e));
    std::vector<TopoDS_Edge> es;
    TopoDS_Compound          all;
    B.MakeCompound(all);
    for (size_t k = 0; k + 1 < stops.size(); ++k)
    {
      TopoDS_Edge p = TopoDS::Edge(e.EmptyCopied());
      p.Orientation(TopAbs_FORWARD);
      B.Add(p, stops[k].second.Oriented(TopAbs_FORWARD));
      B.Add(p, stops[k + 1].second.Oriented(TopAbs_REVERSED));
      B.Range(p, stops[k].first, stops[k + 1].first);
      es.push_back(p);
      B.Add(all, p);
      h->AddModified(e, p);
    }
    rs.Replace(e, all);
    pieces.Bind(e, es);
  }
  // Each cut face's regions: along its loop, at a line's end across the line to its other end, until back.
  std::map<int, std::vector<size_t>> by_face;
  ShapeIMap                          faces;
  for (size_t i = 0; i < chords.size(); ++i)
    by_face[faces.Add(chords[i].f.Oriented(TopAbs_FORWARD))].push_back(i);
  for (const auto& [fi, mine] : by_face)
  {
    const TopoDS_Face f = TopoDS::Face(faces(fi));
    int               wires = 0;
    TopoDS_Wire       w;
    for (TopoDS_Iterator it(f); it.More(); it.Next(), ++wires)
      w = TopoDS::Wire(it.Value());
    if (wires != 1)
      return TopoDS_Shape();
    std::vector<TopoDS_Edge> loop;
    for (BRepTools_WireExplorer we(w, f); we.More(); we.Next())
    {
      const TopoDS_Edge& e = we.Current();
      if (BRep_Tool::IsClosed(e, f))
        return TopoDS_Shape();
      const std::vector<TopoDS_Edge>* ps = pieces.Seek(e);
      if (ps == nullptr)
      {
        loop.push_back(e);
        continue;
      }
      if (e.Orientation() == TopAbs_REVERSED)
        for (auto p = ps->rbegin(); p != ps->rend(); ++p)
          loop.push_back(TopoDS::Edge(p->Reversed()));
      else
        loop.insert(loop.end(), ps->begin(), ps->end());
    }
    // The lines, and at each end the other end and the line from this end.
    const double                    tol = std::max(BRep_Tool::Tolerance(f), Precision::Confusion());
    TopLoc_Location                 loc;
    const occ::handle<Geom_Surface> surf = BRep_Tool::Surface(f, loc);
    NCollection_DataMap<TopoDS_Shape, std::pair<TopoDS_Vertex, TopoDS_Edge>, TopTools_ShapeMapHasher> across;
    for (size_t i : mine)
    {
      const TurnChord& c = chords[i];
      const auto& [va, vb] = ends[i];
      TopoDS_Edge      e;
      const gp_Pnt p0 = surf->Value(c.u, c.a.v).Transformed(loc.Transformation());
      const gp_Pnt p1 = surf->Value(c.u, c.a.v + 1).Transformed(loc.Transformation());
      B.MakeEdge(e, new Geom_Line(p0, gp_Dir(gp_Vec(p0, p1))), tol);
      B.Add(e, va.Oriented(TopAbs_FORWARD));
      B.Add(e, vb.Oriented(TopAbs_REVERSED));
      B.UpdateEdge(e, new Geom2d_Line(gp_Pnt2d(c.u, c.a.v), gp_Dir2d(0, 1)), f, tol);
      B.Range(e, 0, c.b.v - c.a.v);
      if (across.IsBound(va) || across.IsBound(vb))
        return TopoDS_Shape();
      across.Bind(va, {vb, e});
      across.Bind(vb, {va, TopoDS::Edge(e.Reversed())});
    }
    // The loop's runs from one line's end to the next.
    std::vector<size_t> starts;
    for (size_t k = 0; k < loop.size(); ++k)
      if (across.IsBound(TopExp::FirstVertex(loop[k], true)))
        starts.push_back(k);
    if (starts.size() != 2 * mine.size())
      return TopoDS_Shape();
    NCollection_DataMap<TopoDS_Shape, size_t, TopTools_ShapeMapHasher> run_from;
    for (size_t r = 0; r < starts.size(); ++r)
      run_from.Bind(TopExp::FirstVertex(loop[starts[r]], true), r);
    std::vector<bool> used(starts.size(), false);
    TopoDS_Compound   regions;
    B.MakeCompound(regions);
    size_t            count = 0;
    for (size_t r0 = 0; r0 < starts.size(); ++r0)
    {
      if (used[r0])
        continue;
      TopoDS_Wire rw;
      B.MakeWire(rw);
      for (size_t r = r0; !used[r];)
      {
        used[r]          = true;
        const size_t end = starts[(r + 1) % starts.size()];
        for (size_t k = starts[r]; k != end; k = (k + 1) % loop.size())
          B.Add(rw, loop[k]);
        const auto& [to, line] = across.Find(TopExp::FirstVertex(loop[end], true));
        B.Add(rw, line);
        r = run_from.Find(to);
        if (r != r0 && used[r])
          return TopoDS_Shape();
      }
      rw.Closed(true);
      TopoDS_Face region;
      B.MakeFace(region, surf, loc, BRep_Tool::Tolerance(f));
      B.Add(region, rw);
      B.Add(regions, region);
      h->AddModified(f, region);
      ++count;
    }
    // (One loop cut by lines that don't cross: a region more than lines.)
    if (count != mine.size() + 1)
      return TopoDS_Shape();
    rs.Replace(f, regions);
  }
  const TopoDS_Shape out = rs.Apply(x);
  if (out.IsNull())
    return TopoDS_Shape();
  for (TopAbs_ShapeEnum k : {TopAbs_SOLID, TopAbs_SHELL})
    for (TopExp_Explorer e(x, k); e.More(); e.Next())
      if (const TopoDS_Shape now = rs.Value(e.Current()); !now.IsNull() && !now.IsSame(e.Current()))
        h->AddModified(e.Current(), now);
  hist = h;
  return out;
}

// `x` with its cylinder faces going round the axis more than once (a thread's flat crest swept round it 7 times on the
// exact cylinder, nuts Sweep 1) divided into pieces under a turn by lines along the axis, `hist` its history; `x`
// itself (`hist` null) where it has none or the division fails. OCCT's Booleans lose same-domain parts of such a face
// (that cut removed 26 mm3 for live's 8.6) and noshape's takes a cylinder face only between lines along its axis.
TopoDS_Shape divided_turns(const TopoDS_Shape& x, occ::handle<BRepTools_History>& hist)
{
  hist.Nullify();
  std::vector<TurnChord> chords;
  for (TopExp_Explorer fe(x, TopAbs_FACE); fe.More(); fe.Next())
  {
    const TopoDS_Face& f = TopoDS::Face(fe.Current());
    TopLoc_Location    loc;
    if (occ::down_cast<Geom_CylindricalSurface>(BRep_Tool::Surface(f, loc)).IsNull())
      continue;
    double u0 = 0, u1 = 0, v0 = 0, v1 = 0;
    BRepTools::UVBounds(f, u0, u1, v0, v1);
    if (u1 - u0 <= 2 * M_PI + 1e-9)
      continue;
    BRepTopAdaptor_FClass2d         inside(f, Precision::PConfusion());
    const int                       n = static_cast<int>(std::ceil((u1 - u0) / (2 * M_PI))) + 1;
    for (int k = 1; k < n; ++k)
    {
      // (Where the line u crosses the face's boundary: each edge's curve on it sampled, its crossings bisected.)
      const double        u = u0 + (u1 - u0) * k / n;
      std::vector<TurnCut> vs;
      for (TopExp_Explorer ee(f, TopAbs_EDGE); ee.More(); ee.Next())
      {
        const TopoDS_Edge&               e = TopoDS::Edge(ee.Current());
        double                           a = 0, b = 0;
        const occ::handle<Geom2d_Curve> pc = BRep_Tool::CurveOnSurface(e, f, a, b);
        if (pc.IsNull())
          return x;
        const int m  = 64;
        double    ta = a, da = pc->Value(a).X() - u;
        for (int j = 1; j <= m; ++j)
        {
          // (A point on the line counts as past it: a crossing there found once, at that point.)
          const double tb = a + (b - a) * j / m, db = pc->Value(tb).X() - u;
          if ((da < 0) != (db < 0))
          {
            double lo = ta, hi = tb, dlo = da;
            for (int it = 0; it < 60; ++it)
            {
              const double mid = 0.5 * (lo + hi), dm = pc->Value(mid).X() - u;
              ((dm < 0) == (dlo < 0) ? lo : hi) = mid;
              if ((dm < 0) == (dlo < 0))
                dlo = dm;
            }
            vs.push_back({pc->Value(0.5 * (lo + hi)).Y(), e, 0.5 * (lo + hi)});
          }
          ta = tb;
          da = db;
        }
      }
      std::sort(vs.begin(), vs.end(), [](const TurnCut& p, const TurnCut& q) { return p.v < q.v; });
      if (vs.size() % 2 != 0)
        return x;
      for (size_t i = 0; i + 1 < vs.size(); ++i)
        if (inside.Perform(gp_Pnt2d(u, 0.5 * (vs[i].v + vs[i + 1].v))) == TopAbs_IN)
          chords.push_back({f, u, vs[i], vs[i + 1]});
    }
  }
  if (chords.empty())
    return x;
  if (const TopoDS_Shape out = turns_cut(x, chords, hist); !out.IsNull())
    return out;
  std::vector<std::pair<TopoDS_Face, TopoDS_Edge>> lines;
  for (const TurnChord& c : chords)
  {
    // (Its curve on the face the line itself: the face's own parameters, never a projection's other period.)
    const occ::handle<Geom_Surface> s = BRep_Tool::Surface(c.f);
    const TopoDS_Edge e = BRepBuilderAPI_MakeEdge(s->Value(c.u, c.a.v), s->Value(c.u, c.b.v));
    BRep_Builder().UpdateEdge(e, new Geom2d_Line(gp_Pnt2d(c.u, c.a.v), gp_Dir2d(0, 1)), c.f, std::max(BRep_Tool::Tolerance(c.f), Precision::Confusion()));
    lines.emplace_back(c.f, e);
  }
  try
  {
    BRepFeat_SplitShape split(x);
    for (const auto& [f, e] : lines)
      split.Add(e, f);
    split.Build();
    if (!split.IsDone())
      return x;
    const TopoDS_Shape out = split.Shape();
    int                before = 0, after = 0;
    for (TopExp_Explorer e(x, TopAbs_FACE); e.More(); e.Next())
      ++before;
    for (TopExp_Explorer e(out, TopAbs_FACE); e.More(); e.Next())
      ++after;
    if (after != before + static_cast<int>(lines.size()) || !BRepCheck_Analyzer(out).IsValid())
      return x;
    // (Each divided face's pieces its area: the solid's volume, whose integrals over a thread take a second, can't
    // change, only a piece go missing or be the wrong side of its lines.)
    ShapeIMap divided;
    for (const auto& [f, e] : lines)
      divided.Add(f);
    for (int i = 1; i <= divided.Extent(); ++i)
    {
      double sum = 0;
      for (const TopoDS_Shape& p : split.Modified(divided(i)))
        sum += face_area(p);
      const double was = face_area(divided(i));
      if (std::abs(sum - was) > 1e-4 * was)
        return x;
    }
    hist = new BRepTools_History();
    for (TopAbs_ShapeEnum k : {TopAbs_SOLID, TopAbs_FACE, TopAbs_EDGE, TopAbs_VERTEX})
    {
      ShapeIMap m;
      TopExp::MapShapes(x, k, m);
      for (int i = 1; i <= m.Extent(); ++i)
      {
        const ShapeList& images = split.Modified(m(i));
        if (images.IsEmpty() || (images.Extent() == 1 && images.First().IsSame(m(i))))
          continue;
        for (const TopoDS_Shape& p : images)
          hist->AddModified(m(i), p);
      }
    }
    return out;
  }
  catch (const Standard_Failure&)
  {
    hist.Nullify();
    return x;
  }
}

// A Boolean's inputs with divided_turns' pieces, and its result's records turned back into the inputs'.
struct TurnsDivided
{
  OcShapeList                                 args, tools;
  std::vector<std::unique_ptr<OcShape>>       own;
  std::vector<const OcShape*>                 originals;
  std::vector<occ::handle<BRepTools_History>> hists;
  bool                                        any = false;

  TurnsDivided(const OcShapeList& a, const OcShapeList& t)
  {
    for (const auto& [from, to] : {std::pair<const OcShapeList*, OcShapeList*>{&a, &args}, {&t, &tools}})
      for (size_t i = 0; i < from->items.size(); ++i)
      {
        const TopoDS_Shape&            x   = from->items[i];
        const OcShape*                 src = i < from->sources.size() ? from->sources[i] : nullptr;
        occ::handle<BRepTools_History> h;
        const TopoDS_Shape             d = divided_turns(x, h);
        hists.push_back(h);
        if (h.IsNull())
        {
          to->items.push_back(x);
          to->sources.push_back(src);
          originals.push_back(src);
          continue;
        }
        any = true;
        own.push_back(std::make_unique<OcShape>(d));
        to->items.push_back(d);
        to->sources.push_back(own.back().get());
        if (src == nullptr || !src->shape.IsEqual(x))
        {
          own.push_back(std::make_unique<OcShape>(x));
          src = own.back().get();
        }
        originals.push_back(src);
      }
  }

  // A piece's records are its input's (kept: modified); an input in pieces is deleted only where all of them are; the
  // dividing lines and their ends have none.
  OpOut back(OpOut r) const
  {
    static const TopAbs_ShapeEnum kinds[] = {TopAbs_SOLID, TopAbs_FACE, TopAbs_EDGE, TopAbs_VERTEX};
    rust::Vec<HistRec>            recs;
    for (uint32_t ai = 0; ai < hists.size(); ++ai)
    {
      if (hists[ai].IsNull())
      {
        for (const HistRec& x : r.history)
          if (x.arg == ai)
            recs.push_back(x);
        continue;
      }
      const OcShape& was = *originals[ai];
      const OcShape& now = *(ai < args.items.size() ? args.sources[ai] : tools.sources[ai - args.items.size()]);
      // Per kind: each piece's input and whether it is that input unchanged; each input's piece count.
      std::map<uint8_t, std::vector<std::pair<int, bool>>> owner;
      std::map<uint8_t, std::vector<int>>                  pieces;
      for (TopAbs_ShapeEnum k : kinds)
      {
        auto& o = owner[static_cast<uint8_t>(k)];
        auto& n = pieces[static_cast<uint8_t>(k)];
        o.assign(static_cast<size_t>(now.map(k).Extent()), {-1, false});
        n.assign(static_cast<size_t>(was.map(k).Extent()), 0);
        for (int j = 1; j <= was.map(k).Extent(); ++j)
        {
          const ShapeList images = images_of(hists[ai], was.map(k)(j));
          for (const TopoDS_Shape& p : images)
            if (const int d = now.map(k).FindIndex(p); d > 0)
            {
              o[static_cast<size_t>(d - 1)] = {j - 1, images.Extent() == 1 && p.IsSame(was.map(k)(j))};
              ++n[static_cast<size_t>(j - 1)];
            }
        }
      }
      std::vector<HistRec>                      mine;
      std::map<std::pair<uint8_t, uint32_t>, int> deleted;
      for (const HistRec& x : r.history)
      {
        if (x.arg != ai)
          continue;
        const auto it = owner.find(x.in_kind);
        if (it == owner.end() || x.in_index >= it->second.size() || it->second[x.in_index].first < 0)
          continue;
        const auto [j, whole] = it->second[x.in_index];
        HistRec y             = x;
        y.in_index            = static_cast<uint32_t>(j);
        if (!whole && x.relation == REL_DELETED)
        {
          ++deleted[{x.in_kind, y.in_index}];
          continue;
        }
        if (!whole && x.relation == REL_KEPT)
          y.relation = REL_MODIFIED;
        mine.push_back(y);
      }
      for (const auto& [key, count] : deleted)
        if (count == pieces[key.first][key.second])
          mine.push_back(HistRec{ai, key.first, key.second, REL_DELETED, 8, UINT32_MAX});
      const auto rank = [](const HistRec& x) {
        const int kind = static_cast<int>(std::find(std::begin(kinds), std::end(kinds), static_cast<TopAbs_ShapeEnum>(x.in_kind)) - std::begin(kinds));
        const int rel  = x.relation == REL_DELETED ? 0 : x.relation == REL_MODIFIED ? 1 : x.relation == REL_GENERATED ? 2 : 3;
        return std::make_tuple(kind, x.in_index, rel, x.out_kind, x.out_index);
      };
      std::stable_sort(mine.begin(), mine.end(), [&](const HistRec& x, const HistRec& y) { return rank(x) < rank(y); });
      mine.erase(std::unique(mine.begin(), mine.end(), [&](const HistRec& x, const HistRec& y) { return rank(x) == rank(y); }), mine.end());
      for (const HistRec& x : mine)
        recs.push_back(x);
    }
    r.history = std::move(recs);
    return r;
  }

  // `r` with the pieces of one divided face it has side by side one face again, the lines between them gone and the
  // pieces of one edge those leave one edge (nuts Sweep 1's thread root: live's one face, its flanks' edges one each).
  // `r` itself where it has none or the joined part isn't valid with its faces' areas.
  OpOut rejoined(OpOut r) const
  {
    if (!r.shape || r.shape->shape.IsNull())
      return r;
    try
    {
      const OcShape&   res = *r.shape;
      const ShapeIMap& rf  = res.map(TopAbs_FACE);
      const int        nf  = rf.Extent();
      // Each result face's input faces (arg, index + 1; negative where that face wasn't divided), sorted: pieces of
      // one divided face side by side have the same ones (a cylinder of both inputs, its pieces each from both:
      // c2-config-parts-standoffs' Revolve 2).
      std::vector<std::vector<std::pair<uint32_t, int>>> from(static_cast<size_t>(nf));
      for (const HistRec& x : r.history)
      {
        if (x.in_kind != TopAbs_FACE || x.out_kind != TopAbs_FACE || x.out_index >= from.size() || (x.relation != REL_MODIFIED && x.relation != REL_KEPT))
          continue;
        const bool split = x.arg < hists.size() && !hists[x.arg].IsNull() && static_cast<int>(x.in_index) < originals[x.arg]->map(TopAbs_FACE).Extent()
                        && images_of(hists[x.arg], originals[x.arg]->map(TopAbs_FACE)(static_cast<int>(x.in_index) + 1)).Extent() > 1;
        const std::pair<uint32_t, int> me{x.arg, (static_cast<int>(x.in_index) + 1) * (split ? 1 : -1)};
        auto&                          o = from[x.out_index];
        if (std::find(o.begin(), o.end(), me) == o.end())
          o.insert(std::upper_bound(o.begin(), o.end(), me), me);
      }
      const auto divided = [&from](int i) {
        const auto& o = from[static_cast<size_t>(i)];
        return std::any_of(o.begin(), o.end(), [](const std::pair<uint32_t, int>& p) { return p.second > 0; });
      };
      std::vector<int> up(static_cast<size_t>(nf));
      std::iota(up.begin(), up.end(), 0);
      const auto root = [&up](int i) {
        while (up[static_cast<size_t>(i)] != i)
          i = up[static_cast<size_t>(i)] = up[static_cast<size_t>(up[static_cast<size_t>(i)])];
        return i;
      };
      // The lines: an edge of two pieces of one face, on its surface, along its axis.
      ShapeAncMap ef;
      TopExp::MapShapesAndUniqueAncestors(res.shape, TopAbs_EDGE, TopAbs_FACE, ef);
      ShapeIMap lines;
      for (int i = 1; i <= ef.Extent(); ++i)
      {
        if (ef(i).Extent() != 2)
          continue;
        const TopoDS_Face& f1 = TopoDS::Face(ef(i).First());
        const TopoDS_Face& f2 = TopoDS::Face(ef(i).Last());
        const int          a = rf.FindIndex(f1) - 1, b = rf.FindIndex(f2) - 1;
        if (a < 0 || b < 0 || !divided(a) || from[static_cast<size_t>(a)] != from[static_cast<size_t>(b)] || f1.Orientation() != f2.Orientation())
          continue;
        TopLoc_Location l1, l2;
        if (BRep_Tool::Surface(f1, l1) != BRep_Tool::Surface(f2, l2) || !(l1 == l2))
          continue;
        const TopoDS_Edge& e = TopoDS::Edge(ef.FindKey(i));
        double             t0 = 0, t1 = 0;
        const occ::handle<Geom2d_Curve> pc = BRep_Tool::CurveOnSurface(e, f1, t0, t1);
        if (pc.IsNull() || BRep_Tool::IsClosed(e, f1))
          continue;
        const double u = pc->Value(t0).X();
        if (std::abs(pc->Value(t1).X() - u) > 1e-9 || std::abs(pc->Value(0.5 * (t0 + t1)).X() - u) > 1e-9)
          continue;
        lines.Add(e);
        up[static_cast<size_t>(root(a))] = root(b);
      }
      if (lines.IsEmpty())
        return r;
      // Pieces of one edge: two edges of one curve, one after the other, at a line's end with no other edge, along the
      // same faces (pieces counted as their face) with the same curves on them.
      ShapeAncMap ve;
      TopExp::MapShapesAndUniqueAncestors(res.shape, TopAbs_VERTEX, TopAbs_EDGE, ve);
      const ShapeIMap& re = res.map(TopAbs_EDGE);
      std::vector<int> eup(static_cast<size_t>(re.Extent()));
      std::iota(eup.begin(), eup.end(), 0);
      const auto eroot = [&eup](int i) {
        while (eup[static_cast<size_t>(i)] != i)
          i = eup[static_cast<size_t>(i)] = eup[static_cast<size_t>(eup[static_cast<size_t>(i)])];
        return i;
      };
      // An edge's faces as (face or its group, curve on it), in order.
      const auto along = [&](const TopoDS_Edge& e) {
        std::vector<std::pair<int, const Geom2d_Curve*>> fs;
        for (const TopoDS_Shape& f : ef.FindFromKey(e))
        {
          double a = 0, b = 0;
          fs.emplace_back(root(rf.FindIndex(f) - 1), BRep_Tool::CurveOnSurface(e, TopoDS::Face(f), a, b).get());
        }
        std::sort(fs.begin(), fs.end());
        return fs;
      };
      for (int i = 1; i <= lines.Extent(); ++i)
        for (TopExp_Explorer vx(lines(i), TopAbs_VERTEX); vx.More(); vx.Next())
        {
          std::vector<TopoDS_Edge> two;
          for (const TopoDS_Shape& e : ve.FindFromKey(vx.Current()))
            if (!lines.Contains(e))
              two.push_back(TopoDS::Edge(e));
          if (two.size() != 2 || BRep_Tool::Degenerated(two[0]) || BRep_Tool::Degenerated(two[1]))
            continue;
          TopLoc_Location                 l1, l2;
          double                          a = 0, b = 0;
          const occ::handle<Geom_Curve> c = BRep_Tool::Curve(two[0], l1, a, b);
          if (c.IsNull() || c != BRep_Tool::Curve(two[1], l2, a, b) || !(l1 == l2))
            continue;
          if (along(two[0]) != along(two[1]))
            continue;
          eup[static_cast<size_t>(eroot(re.FindIndex(two[0]) - 1))] = eroot(re.FindIndex(two[1]) - 1);
        }
      // Each chain of pieces one edge on their curve from the first's start to the last's end.
      std::map<int, std::vector<int>> chains;
      for (int i = 0; i < re.Extent(); ++i)
        chains[eroot(i)].push_back(i);
      BRep_Builder                                                 B;
      BRepTools_ReShape                                            rs;
      NCollection_DataMap<TopoDS_Shape, TopoDS_Shape, TopTools_ShapeMapHasher> joined;
      for (const auto& [top, chain] : chains)
      {
        if (chain.size() < 2)
          continue;
        std::vector<std::tuple<double, double, TopoDS_Edge>> ps;
        for (int i : chain)
        {
          const TopoDS_Edge e = TopoDS::Edge(re(i + 1).Oriented(TopAbs_FORWARD));
          double            a = 0, b = 0;
          BRep_Tool::Range(e, a, b);
          ps.emplace_back(a, b, e);
        }
        std::sort(ps.begin(), ps.end(), [](const auto& x, const auto& y) { return std::get<0>(x) < std::get<0>(y); });
        bool ok = true;
        for (size_t k = 1; k < ps.size() && ok; ++k)
          ok = std::abs(std::get<0>(ps[k]) - std::get<1>(ps[k - 1])) <= 1e-9 * std::max(1.0, std::abs(std::get<1>(ps[k - 1])))
            && TopExp::FirstVertex(std::get<2>(ps[k])).IsSame(TopExp::LastVertex(std::get<2>(ps[k - 1])));
        const TopoDS_Vertex v0 = TopExp::FirstVertex(std::get<2>(ps.front())), v1 = TopExp::LastVertex(std::get<2>(ps.back()));
        if (!ok || v0.IsSame(v1))
          continue;
        TopoDS_Edge e = TopoDS::Edge(std::get<2>(ps.front()).EmptyCopied());
        e.Orientation(TopAbs_FORWARD);
        B.Add(e, v0.Oriented(TopAbs_FORWARD));
        B.Add(e, v1.Oriented(TopAbs_REVERSED));
        B.Range(e, std::get<0>(ps.front()), std::get<1>(ps.back()));
        for (size_t k = 0; k < ps.size(); ++k)
        {
          joined.Bind(std::get<2>(ps[k]), e);
          if (k == 0)
            rs.Replace(std::get<2>(ps[k]), e);
          else
            rs.Remove(std::get<2>(ps[k]));
        }
      }
      // Each group's pieces one face on their surface, bounded by their edges but the lines, those chained into wires.
      std::map<int, std::vector<int>> groups;
      for (int i = 0; i < nf; ++i)
        groups[root(i)].push_back(i);
      for (const auto& [top, group] : groups)
      {
        if (group.size() < 2)
          continue;
        const TopoDS_Face   p0 = TopoDS::Face(rf(group.front() + 1).Oriented(TopAbs_FORWARD));
        TopLoc_Location     loc;
        double              tol = 0;
        std::vector<TopoDS_Edge> es;
        ShapeIMap                added;
        for (int i : group)
        {
          tol = std::max(tol, BRep_Tool::Tolerance(TopoDS::Face(rf(i + 1))));
          for (TopExp_Explorer x(rf(i + 1).Oriented(TopAbs_FORWARD), TopAbs_EDGE); x.More(); x.Next())
          {
            if (lines.Contains(x.Current()))
              continue;
            const TopoDS_Shape* j = joined.Seek(x.Current());
            if (j == nullptr)
              es.push_back(TopoDS::Edge(x.Current()));
            else if (!added.Contains(*j))
            {
              added.Add(*j);
              es.push_back(TopoDS::Edge(j->Oriented(x.Current().Orientation())));
            }
          }
        }
        TopoDS_Face f;
        B.MakeFace(f, BRep_Tool::Surface(p0, loc), loc, tol);
        std::vector<bool> used(es.size(), false);
        for (size_t i = 0; i < es.size(); ++i)
        {
          if (used[i])
            continue;
          TopoDS_Wire w;
          B.MakeWire(w);
          const TopoDS_Vertex start = TopExp::FirstVertex(es[i], true);
          for (size_t cur = i;;)
          {
            used[cur] = true;
            B.Add(w, es[cur]);
            const TopoDS_Vertex v = TopExp::LastVertex(es[cur], true);
            if (v.IsSame(start))
              break;
            size_t next = es.size(), count = 0;
            for (size_t k = 0; k < es.size(); ++k)
              if (!used[k] && TopExp::FirstVertex(es[k], true).IsSame(v))
                next = k, ++count;
            if (count != 1)
              return r;
            cur = next;
          }
          w.Closed(true);
          B.Add(f, w);
        }
        for (int i : group)
          if (i == group.front())
            rs.Replace(p0, f);
          else
            rs.Remove(rf(i + 1).Oriented(TopAbs_FORWARD));
        for (int i : group)
          joined.Bind(rf(i + 1).Oriented(TopAbs_FORWARD), f);
      }
      const TopoDS_Shape out = rs.Apply(res.shape);
      if (out.IsNull())
        return r;
      // (Valid where it changed: the joined faces and those with a joined edge.)
      ShapeIMap made;
      for (NCollection_DataMap<TopoDS_Shape, TopoDS_Shape, TopTools_ShapeMapHasher>::Iterator it(joined); it.More(); it.Next())
        made.Add(it.Value());
      TopoDS_Compound touched;
      B.MakeCompound(touched);
      for (TopExp_Explorer fe(out, TopAbs_FACE); fe.More(); fe.Next())
      {
        bool mine = made.Contains(fe.Current());
        for (TopExp_Explorer ee(fe.Current(), TopAbs_EDGE); ee.More() && !mine; ee.Next())
          mine = made.Contains(ee.Current());
        if (mine)
          B.Add(touched, fe.Current());
      }
      if (!BRepCheck_Analyzer(touched).IsValid())
        return r;
      // (Each joined face its pieces' area, as divided_turns checks.)
      for (const auto& [top, group] : groups)
      {
        const TopoDS_Shape* f = group.size() < 2 ? nullptr : joined.Seek(rf(group.front() + 1).Oriented(TopAbs_FORWARD));
        if (f == nullptr)
          continue;
        double sum = 0;
        for (int i : group)
          sum += face_area(rf(i + 1));
        const double now = face_area(*f);
        if (std::abs(sum - now) > 1e-4 * sum)
          return r;
      }
      // The records onto the joined part: a piece's onto its face or edge, a line's and its ends' gone.
      OpOut                                     j{std::make_unique<OcShape>(out), {}};
      const occ::handle<BRepTools_History>      h = rs.History();
      std::set<std::tuple<uint32_t, uint8_t, uint32_t, uint8_t, uint8_t, uint32_t>> seen;
      for (const HistRec& x : r.history)
      {
        std::vector<TopoDS_Shape> to;
        if (x.out_index == UINT32_MAX || x.out_kind > TopAbs_VERTEX || static_cast<int>(x.out_index) >= res.map(static_cast<TopAbs_ShapeEnum>(x.out_kind)).Extent())
          to.push_back(TopoDS_Shape());
        else
        {
          const TopoDS_Shape& s = res.map(static_cast<TopAbs_ShapeEnum>(x.out_kind))(static_cast<int>(x.out_index) + 1);
          if (const TopoDS_Shape* p = joined.Seek(s.Oriented(TopAbs_FORWARD)))
            to.push_back(*p);
          else if (h->IsRemoved(s))
            continue;
          else if (const ShapeList& m = h->Modified(s); !m.IsEmpty())
            to.insert(to.end(), m.begin(), m.end());
          else
            to.push_back(s);
        }
        for (const TopoDS_Shape& t : to)
        {
          HistRec y = x;
          if (!t.IsNull())
          {
            const int k = j.shape->map(static_cast<TopAbs_ShapeEnum>(x.out_kind)).FindIndex(t);
            if (k <= 0)
              continue;
            y.out_index = static_cast<uint32_t>(k - 1);
            if (y.relation == REL_KEPT && !t.IsSame(res.map(static_cast<TopAbs_ShapeEnum>(x.out_kind))(static_cast<int>(x.out_index) + 1)))
              y.relation = REL_MODIFIED;
          }
          if (seen.insert({y.arg, y.in_kind, y.in_index, y.relation, y.out_kind, y.out_index}).second)
            j.history.push_back(y);
        }
      }
      return j;
    }
    catch (const Standard_Failure&)
    {
      return r;
    }
  }
};
} // namespace

static OpOut op_boolean_built(uint8_t op, const OcShapeList& args, const OcShapeList& tools, const BoolOpts& opts);

// A torus whose tube reaches just to its axis (a disc swept round an axis on its own edge, a bead round the end of a slot
// as wide as it) has one point for the whole turn there. Where a cut runs through that point the new face has no edge along
// it and isn't valid: it gets the collapsed one, from where one of its edges comes to the point to where the next leaves.
static void close_horn_points(const TopoDS_Shape& s)
{
  for (TopExp_Explorer x(s, TopAbs_FACE); x.More(); x.Next())
  {
    const TopoDS_Face         f = TopoDS::Face(x.Current().Oriented(TopAbs_FORWARD));
    const BRepAdaptor_Surface a(f, false);
    if (a.GetType() != GeomAbs_Torus)
      continue;
    const gp_Torus t   = a.Torus();
    const double   tol = Precision::Confusion();
    if (std::abs(t.MajorRadius() - t.MinorRadius()) > tol)
      continue;
    for (TopoDS_Iterator w(f); w.More(); w.Next())
    {
      if (w.Value().ShapeType() != TopAbs_WIRE)
        continue;
      struct End
      {
        gp_Pnt2d      uv;
        TopoDS_Vertex at;
      };
      std::vector<End> in, out;
      bool             collapsed = false;
      for (TopoDS_Iterator i(w.Value()); i.More(); i.Next())
      {
        const TopoDS_Edge e = TopoDS::Edge(i.Value());
        collapsed           = collapsed || BRep_Tool::Degenerated(e);
        double                          from = 0, to = 0;
        const occ::handle<Geom2d_Curve> c = BRep_Tool::CurveOnSurface(e, f, from, to);
        if (c.IsNull())
          continue;
        const bool    back = e.Orientation() == TopAbs_REVERSED;
        TopoDS_Vertex first, last;
        TopExp::Vertices(e, first, last, true);
        if (first.IsNull() || last.IsNull())
          continue;
        const auto at_point = [&](const TopoDS_Vertex& v) { return BRep_Tool::Pnt(v).Distance(t.Location()) < std::max(tol, BRep_Tool::Tolerance(v)); };
        if (at_point(first))
          out.push_back({c->Value(back ? to : from), first});
        if (at_point(last))
          in.push_back({c->Value(back ? from : to), last});
      }
      if (collapsed || in.size() != 1 || out.size() != 1 || !in[0].at.IsSame(out[0].at))
        continue;
      const gp_Pnt2d p = in[0].uv, q = out[0].uv;
      if (std::abs(p.Y() - q.Y()) > 1e-6 || std::abs(p.X() - q.X()) < 1e-9)
        continue;
      BRep_Builder B;
      TopoDS_Edge  e;
      B.MakeEdge(e);
      B.Add(e, in[0].at.Oriented(TopAbs_FORWARD));
      B.Add(e, in[0].at.Oriented(TopAbs_REVERSED));
      B.Degenerated(e, true);
      B.UpdateEdge(e, new Geom2d_Line(gp_Pnt2d(0, p.Y()), gp_Dir2d(1, 0)), f, tol);
      B.Range(e, std::min(p.X(), q.X()), std::max(p.X(), q.X()));
      TopoDS_Wire on = TopoDS::Wire(w.Value().Oriented(TopAbs_FORWARD));
      const bool  turned = w.Value().Orientation() == TopAbs_REVERSED;
      const bool  free   = on.Free();
      on.Free(true);
      B.Add(on, e.Oriented((q.X() > p.X()) != turned ? TopAbs_FORWARD : TopAbs_REVERSED));
      on.Free(free);
    }
  }
}

OpOut op_boolean(uint8_t op, const OcShapeList& args, const OcShapeList& tools,
                 const BoolOpts& opts)
{
  const TurnsDivided turns(args, tools);
  OpOut r = turns.any ? turns.rejoined(turns.back(op_boolean_built(op, turns.args, turns.tools, opts))) : op_boolean_built(op, args, tools, opts);
  if (r.shape && !opts.unify)
  {
    r.shape->myInputVertices = std::make_shared<const ShapeIMap>(input_vertices(args, tools));
  }
  if (r.shape)
  {
    ShapeIMap inputs;
    for (const OcShapeList* l : {&turns.args, &turns.tools})
      for (const TopoDS_Shape& x : l->items)
        TopExp::MapShapes(x, TopAbs_EDGE, inputs);
    circles_on_revolutions(r.shape->shape, inputs);
    close_horn_points(r.shape->shape);
  }
  return r;
}

namespace
{
// An argument's B-spline face lying on another argument's cylinder (a thread swept on its shaft, its inner face on the
// shaft's: asm-hand-drill-pinslot's Sweep 1; OCCT's fuse of the two cut the shaft in three, live's keeps one).
bool on_anothers_cylinder(const std::vector<TopoDS_Shape>& all)
{
  // A face's outward normal at its parameters' middle.
  auto normal_at = [](const TopoDS_Face& f, gp_Pnt& p, gp_Vec& n) {
    double u0 = 0, u1 = 0, v0 = 0, v1 = 0;
    BRepTools::UVBounds(f, u0, u1, v0, v1);
    BRepGProp_Face gf(f);
    gf.Normal(0.5 * (u0 + u1), 0.5 * (v0 + v1), p, n);
    return n.Magnitude() > 1e-12;
  };
  for (size_t i = 0; i < all.size(); ++i)
  {
    std::vector<TopoDS_Face> others;
    for (size_t j = 0; j < all.size(); ++j)
      if (j != i)
        for (TopExp_Explorer e(all[j], TopAbs_FACE); e.More(); e.Next())
          if (BRepAdaptor_Surface(TopoDS::Face(e.Current())).GetType() == GeomAbs_Cylinder)
            others.push_back(TopoDS::Face(e.Current()));
    if (others.empty())
      continue;
    for (TopExp_Explorer e(all[i], TopAbs_FACE); e.More(); e.Next())
    {
      const TopoDS_Face&                         f = TopoDS::Face(e.Current());
      TopLoc_Location                            loc;
      const occ::handle<Geom_Surface>            s = BRep_Tool::Surface(f, loc);
      const occ::handle<Geom_CylindricalSurface> c = occ::down_cast<Geom_CylindricalSurface>(as_cylinder(s, f));
      if (c.IsNull())
        continue;
      const gp_Cylinder g = c->Cylinder().Transformed(loc.Transformation());
      gp_Pnt            p;
      gp_Vec            n;
      if (!normal_at(f, p, n))
        continue;
      Bnd_Box fb;
      BRepBndLib::Add(f, fb);
      // (On it, over it and facing it: touching it from the other side, as a thread its shaft.)
      for (const TopoDS_Face& o : others)
      {
        const gp_Cylinder oc = BRepAdaptor_Surface(o).Cylinder();
        if (std::abs(oc.Radius() - g.Radius()) > Precision::Confusion() || !oc.Axis().Direction().IsParallel(g.Axis().Direction(), 1e-6)
            || gp_Lin(oc.Axis()).Distance(g.Location()) > Precision::Confusion())
          continue;
        Bnd_Box ob;
        BRepBndLib::Add(o, ob);
        if (fb.IsOut(ob))
          continue;
        gp_Pnt q;
        gp_Vec m;
        if (!normal_at(o, q, m))
          continue;
        // (The two normals radial at their points: opposite ways round the axis.)
        const gp_Dir ax = oc.Axis().Direction();
        const gp_Vec rp = gp_Vec(oc.Location(), p) - gp_Vec(ax) * gp_Vec(oc.Location(), p).Dot(gp_Vec(ax));
        const gp_Vec rq = gp_Vec(oc.Location(), q) - gp_Vec(ax) * gp_Vec(oc.Location(), q).Dot(gp_Vec(ax));
        if (n.Dot(rp) * m.Dot(rq) < 0)
          return true;
      }
    }
  }
  return false;
}
} // namespace

static OpOut op_boolean_built(uint8_t op, const OcShapeList& args, const OcShapeList& tools, const BoolOpts& opts)
{
  const TrimAfter trim_after;
  t_bool_path = "occt";
  // The inputs' OcShapes for the history (their maps are made already).
  std::vector<const OcShape*> srcs = args.sources;
  srcs.resize(args.items.size(), nullptr);
  srcs.insert(srcs.end(), tools.sources.begin(), tools.sources.end());
  if (args.items.empty())
    fail_invalid("boolean needs at least one argument");
  if (tools.items.empty())
    fail_invalid("boolean needs at least one tool");
  check_all(args.items, "boolean argument");
  check_all(tools.items, "boolean tool");
  g_over_budget.store(false);
  auto make = [op]() -> std::unique_ptr<BRepAlgoAPI_BooleanOperation> {
    switch (op)
    {
      case 0:
        return std::make_unique<BRepAlgoAPI_Fuse>();
      case 1:
        return std::make_unique<BRepAlgoAPI_Cut>();
      case 2:
        return std::make_unique<BRepAlgoAPI_Common>();
      default:
        fail_invalid("unknown boolean operation");
    }
  };
  std::unique_ptr<BRepAlgoAPI_BooleanOperation> b = make();
  // Mesh bodies take part as planar facets (see facet_mesh).
  MeshFacets                facets;
  std::vector<TopoDS_Shape> a, t;
  {
    const KernelTimer timer("boolean.inputs");
    for (const TopoDS_Shape& x : args.items)
      a.push_back(facet_mesh(x, facets));
    for (const TopoDS_Shape& x : tools.items)
      t.push_back(facet_mesh(x, facets));
  }
  // A face pattern's checked cut by tools that are compounds of solids (an instance's separate pieces) cuts by their
  // solids: the grouping of tools apart and the cut from the faces' classification go by tools
  // (FACE-PATTERN-30-CUT-SLOW: 29 compounds of 3 took 117 s, their 87 solids 1.9 s). The history still names the
  // tools' own sub-shapes. (Other cuts keep their tools: a compound of 900 holes has its own paths.)
  if (op == 1 && opts.glue == 4 && facets.source.empty())
  {
    std::vector<TopoDS_Shape> flat;
    for (const TopoDS_Shape& x : t)
    {
      std::vector<TopoDS_Shape> solids;
      int                       others = 0;
      if (x.ShapeType() == TopAbs_COMPOUND)
        for (TopoDS_Iterator it(x); it.More(); it.Next())
          (it.Value().ShapeType() == TopAbs_SOLID ? solids.push_back(it.Value()) : (void)++others);
      if (solids.size() >= 2 && others == 0)
        flat.insert(flat.end(), solids.begin(), solids.end());
      else
        flat.push_back(x);
    }
    t = std::move(flat);
  }
  // Many touching tools into one solid (patterns): in slabs.
  if (op == 0 && opts.glue == 3 && a.size() == 1 && facets.source.empty())
  {
    TopoDS_Shape out;
    HHist        h;
    const bool   done = fuse_slabs(a[0], t, opts, out, h);
    fail_if_cancelled();
    if (done)
      t_bool_path = "fuse_slabs";
    if (done)
    {
      out = without_strips(out, h);
      if (op == 0)
        out = without_slits(out, h);
      return make_result(concat(args.items, tools.items), out, h.get(), &srcs);
    }
  }
  // A tool standing on a face of the target (a boss): built directly.
  // Two solids meeting on a whole planar face each (fuse_glued): first where either has free-form faces (noshape's
  // Boolean's slow part: cf-part-draft's halves 1.2 s), else once it has declined (it is quicker on the rest).
  const bool glue_case = op == 0 && a.size() == 1 && t.size() == 1 && facets.source.empty() && opts.fuzzy <= 0 && !opts.unify;
  auto       free_form = [](const TopoDS_Shape& x) {
    for (TopExp_Explorer f(x, TopAbs_FACE); f.More(); f.Next())
      switch (BRepAdaptor_Surface(TopoDS::Face(f.Current()), false).GetType())
      {
        case GeomAbs_Plane:
        case GeomAbs_Cylinder:
        case GeomAbs_Cone:
        case GeomAbs_Sphere:
        case GeomAbs_Torus:
          break;
        default:
          return true;
      }
    return false;
  };
  const bool glue_first = glue_case && (free_form(a[0]) || free_form(t[0]));
  auto       glued      = [&]() -> std::optional<OpOut> {
    TopoDS_Shape out;
    HHist        h;
    bool         done = false;
    {
      const KernelTimer timer("boolean.glued");
      done = fuse_glued(a[0], t[0], out, h);
    }
    if (!done)
      return std::nullopt;
    t_bool_path = "glued";
    out = without_strips(out, h);
    if (op == 0)
      out = without_slits(out, h);
    return make_result(concat(args.items, tools.items), out, h.get(), &srcs);
  };
  if (glue_first)
    if (std::optional<OpOut> r = glued())
      return std::move(*r);
  if (op == 0 && a.size() == 1 && t.size() == 1 && facets.source.empty())
  {
    TopoDS_Shape out;
    HHist        h;
    bool         done = false;
    {
      const KernelTimer timer("boolean.on_face");
      done = fuse_on_face(a[0], args.sources.empty() ? nullptr : args.sources[0], t[0], out, h);
    }
    if (done)
      t_bool_path = "on_face";
    if (done)
    {
      out = without_strips(out, h);
      if (op == 0)
        out = without_slits(out, h);
      return make_result(concat(args.items, tools.items), out, h.get(), &srcs);
    }
  }
  // One tool where it meets a large target: the faces it reaches only.
  if ((op == 0 || op == 1) && a.size() == 1 && t.size() == 1 && facets.source.empty() && opts.fuzzy <= 0 && opts.glue == 0)
  {
    TopoDS_Shape                      out;
    HHist                             h;
    std::shared_ptr<const UnifyScope> scope;
    std::array<ShapeIMap, 3>          maps;
    bool                              done = false;
    {
      const KernelTimer timer("boolean.local");
      done = local_boolean(a[0], args.sources.empty() ? nullptr : args.sources[0], t[0], op, out, h, scope, maps);
    }
    if (done)
    {
      t_bool_path = "local";
      // (Its scope and maps not for a result without strips: the whole unify then.)
      const TopoDS_Shape made = out;
      out                     = without_strips(out, h);
      if (op == 0)
        out = without_slits(out, h);
      const bool stripped     = !out.IsSame(made);
      if (stripped)
        scope.reset();
      // Where the unify (here or op_unify's) has to look (UnifyScope).
      bool clean = false;
      if (opts.unify)
      {
        const ShapeIMap ins = input_vertices(args, tools);
        out                 = unify_keeping_inputs(out, h, scope.get(), &clean, &ins);
      }
      std::unique_ptr<KernelTimer> lap = std::make_unique<KernelTimer>("boolean.local_result");
      OpOut r = make_result(concat(args.items, tools.items), out, h.get(), &srcs, opts.unify || stripped ? nullptr : &maps);
      if (opts.unify)
        r.shape->myUnifyClean = clean;
      else
        r.shape->myUnifyScope = scope;
      if (!args.sources.empty() && args.sources[0] != nullptr)
        inherit_face_boxes(*args.sources[0], *r.shape);
      return r;
    }
  }
  // Holes straight through a plate: built directly.
  if (op == 1 && a.size() == 1 && facets.source.empty())
  {
    TopoDS_Shape out;
    HHist        h;
    bool         done = false;
    {
      const KernelTimer timer("boolean.through_holes");
      done = cut_through_holes(a[0], t, out, h);
    }
    if (done)
      t_bool_path = "through_holes";
    if (done)
    {
      out = without_strips(out, h);
      if (op == 0)
        out = without_slits(out, h);
      return make_result(concat(args.items, tools.items), out, h.get(), &srcs);
    }
  }
  // A pattern's checked glue whose instances noshape's Boolean found reaching into the arguments.
  bool reach_in = false;
  // noshape's own Boolean (crates/brep) where it takes the inputs.
  if (rust_boolean_on() && (!facets.source.empty() || opts.fuzzy > 1e-6))
    rust_decline("fuzzy or a mesh body");
  else if (rust_boolean_on())
  {
    // (An exception there, in its Boolean or in shaping its result: a decline, OCCT's below.)
    try
    {
      TopoDS_Shape                          out;
      HHist                                 h;
      std::vector<const OcShape*>           rs = srcs;
      std::vector<std::unique_ptr<OcShape>> own;
      bool                                  done       = false;
      bool                                  one_by_one = false;
      // (Asked to cut scaled copies, OCCT's path below would: its history has the object's entities all Modified.)
      const bool scaled_inputs = opts.scaled && working_scale() != 1.0 && std::getenv("NOSHAPE_BOOL_NO_SCALE") == nullptr;
      {
        const KernelTimer timer("boolean.rust");
        // (A pattern's checked glue: OCCT's result is the plain Boolean's only where the instances just touch; where
        // they reach into the arguments, OCCT's is fuse_trimmed's: so is ours then, noshape's Boolean throughout.)
        const bool checked = op == 0 && opts.glue == 3 && t.size() > 1;
        if (checked)
        {
          {
            // (Too few for the plain fuse to be slow: where they overlap, the same run goes on as the plain fuse (below),
            // its sections made once (c2-impeller-loft's Bohrungssitz seats: two runs, 0.2 s).)
            const RustLenient lenient;
            done = rust_boolean(op, concat(a, t), rs, own, out, h, opts.fuzzy, true, false, t.size() < plain_fuse_tools);
          }
          reach_in = !done && rust_last_decline() == "pattern instances overlapping";
          // (Too few for the plain fuse to be slow: the plain fuse at once, as OCCT's below (plain_at_once), apart or
          // not (c2-impeller-loft's Bohrungssitz seats 0.9 s trimmed -> 0.25 s). Its faces may stay split where the
          // instances reach in (bool-corpus 58c61d5ddca8047a: 65, the trimmed fuse's 56); the feature's unify merges
          // them (lead 11-25: a gate exception at the Boolean only).)
          if (reach_in && t.size() >= plain_fuse_tools)
          {
            const KernelTimer trim("boolean.rust.trimmed");
            done = rust_fuse_trimmed(a, t, rs, opts, out, h);
          }
          // (Instances overlapping one another too, so the trimmed ones don't just touch: OCCT's fuse_trimmed fails
          // there (their volumes don't add up) and OCCT runs the plain fuse; so does ours.)
          if (reach_in && !done)
            done = rust_boolean(op, concat(a, t), rs, own, out, h, opts.fuzzy, false);
          if (!done)
            rust_decline(nullptr);
        }
        else
        {
          // (Big cutters meeting each other past the part: one at a time, where their pieces in it keep apart.)
          if (op == 1 && a.size() == 1 && t.size() >= 2 && t.size() <= 16 && opts.glue == 0 && !opts.tools_touch && tools_meet_outside(a[0], t))
          {
            const KernelTimer one("boolean.rust.one_by_one");
            done       = rust_cut_one_by_one(a[0], t, opts, out, h);
            one_by_one = done;
            if (done)
              rs = srcs;
          }
          if (!done)
            done = rust_boolean(op, concat(a, t), rs, own, out, h, opts.fuzzy, false, scaled_inputs);
          // (Its cutters all at once taken for a non-manifold result where one at a time they aren't: c2-valve-config's
          // drafted holes, one of them through a notch's wall; OCCT's cut there loses an edge live keeps.)
          if (!done && !one_by_one && op == 1 && a.size() == 1 && t.size() >= 2 && t.size() <= 16 && opts.glue == 0 && !opts.tools_touch &&
              rust_last_decline() == "a non-manifold result")
          {
            const KernelTimer one("boolean.rust.one_by_one");
            rs         = srcs;
            own.clear();
            done       = rust_cut_one_by_one(a[0], t, opts, out, h);
            one_by_one = done;
          }
        }
      }
      if (done)
      {
        t_bool_path = "rust";
        // A target known to have nothing to merge: the unify (here or op_unify's) looks only where it changed.
        std::shared_ptr<const UnifyScope> scope;
        const TopoDS_Shape made = out;
        out                     = without_strips(out, h);
        if (op == 0)
          out = without_slits(out, h);
        const bool stripped     = !out.IsSame(made);
        if (!stripped && !one_by_one && rs[0] != nullptr && rs[0]->myUnifyClean && unify_local_on())
          scope = rust_unify_scope(*rs[0]);
        bool clean = false;
        const TopoDS_Shape pre = out;
        if (opts.unify)
        {
          const ShapeIMap ins = input_vertices(args, tools);
          out                 = unify_keeping_inputs(out, h, scope.get(), scope ? &clean : nullptr, &ins);
        }
        std::unique_ptr<KernelTimer> lap = std::make_unique<KernelTimer>("boolean.rust.result");
        OpOut r = make_result(concat(args.items, tools.items), out, h.get(), &rs);
        lap.reset();
        r.shape->myCheckedValid = !one_by_one && !reach_in && rust_last_checked();
        if (opts.unify && scope)
          r.shape->myUnifyClean = clean;
        // (A whole unify that left it as it was: op_unify's would too (cf-surface-pattern's Surface Pattern 3: its
        // merges rejected, the same unify again).)
        else if (opts.unify && out.IsSame(pre))
          r.shape->myUnifyClean = true;
        if (!opts.unify)
        {
          r.shape->myUnifyScope = scope;
          if (!stripped)
            rust_boolean_keep(*r.shape);
        }
        return r;
      }
    }
    catch (const Standard_Failure&)
    {
      t_bool_path = "occt";
      rust_decline("an exception inside it");
    }
  }
  if (glue_case && !glue_first)
    if (std::optional<OpOut> r = glued())
      return std::move(*r);
  // Many tools apart from each other cut out of one solid (holes): in slabs.
  if (op == 1 && opts.unify && a.size() == 1 && facets.source.empty())
  {
    TopoDS_Shape out;
    HHist        h;
    const bool   done = cut_slabs(a[0], t, opts, out, h);
    fail_if_cancelled();
    if (done)
      t_bool_path = "cut_slabs";
    if (done)
    {
      out = without_strips(out, h);
      if (op == 0)
        out = without_slits(out, h);
      return make_result(concat(args.items, tools.items), out, h.get(), &srcs);
    }
  }
  // Many tools (not a pattern's checked glue, which handles its own): the
  // ones apart from each other as one argument each group.
  const size_t n_tools = t.size();
  // A cut by many tools at the working scale (KNURL-MEMORY; ScaledInputs).
  std::unique_ptr<ScaledInputs> scaled;
  // (Not every Boolean: scaling all those of 9+ tools made the corpus 25 %
  // slower and changed 7 of 974; the cases that gain are hard ones.)
  if ((opts.scaled || (op == 1 && n_tools >= 64 && opts.glue == 0)) && facets.source.empty() && working_scale() != 1.0 && std::getenv("NOSHAPE_BOOL_NO_SCALE") == nullptr)
  {
    scaled = std::make_unique<ScaledInputs>(working_scale());
    for (TopoDS_Shape& x : a)
      x = scaled->scale(x);
    for (TopoDS_Shape& x : t)
      x = scaled->scale(x);
  }
  // (The tree below fuses the tools one by one: OCCT's fuses of the groups two at a time lost a tool's volume (Shell's
  // 47 slabs, bf976715: 5.755e-5 m³ against 6.154e-5); the groups speed up one Boolean of them all.)
  const std::vector<TopoDS_Shape> each = t;
  if (opts.glue != 3 && facets.source.empty())
    t = group_disjoint(t);
  b->SetArguments(to_list(a));
  b->SetTools(to_list(t));
  BoolOpts first = opts;
  if (first.glue == 3 && op != 0) // glue is for fusing touching shapes only
    first.glue = 0;
  // (Instances reaching into the arguments, too few for the plain fuse to be slow: the plain fuse at once. The glued
  // one can't be right, and fuse_trimmed's is only kept where OCCT's volumes add up, which its integration of
  // free-form faces can miss by a percent: c2-impeller-loft's nine seats, 0.7 s of glued fuses before the plain one.)
  const bool plain_at_once = first.glue == 3 && reach_in && t.size() < plain_fuse_tools;
  if (plain_at_once)
    first.glue = 0;
  if (first.glue == 4) // (a cut by tools inside the part: checked below)
    first.glue = op == 1 ? 1 : 0;
  // Many tools (a knurl's 148 crossing grooves): OCCT's intersection of the
  // pairs runs in parallel.
  first.parallel = first.parallel || n_tools >= 8;
  apply_opts(*b, first);
  // Many tools crossing each other (a diamond knurl's two families of
  // grooves: the groups above touch): the cut is built from the faces'
  // classification. OCCT's split solids of the target and of every tool
  // (each cut up by the crossing ones) took minutes and gigabytes, and a cut
  // keeps none of the tools'.
  // Big free-form tools overlapping each other fused (qa MIRROR-HANG-402: a Part mirror's Add with Merge with all
  // over 11 overlapping copies of a 38-face free-form part): OCCT's one fuse of them intersects every pair at once
  // (220 s, then BOPAlgo_AlertBuilderFailed); two at a time in a balanced tree gave live's solid in 33 s (a loaded
  // box). Small ones stay one fuse (the tree was up to 7 times slower on the corpus's 3-10 tool fuses).
  TopoDS_Shape tree;
  HHist        tree_hist;
  bool         by_tree = false;
  auto heavy = [&] {
    int  faces = 0;
    bool free  = false;
    for (const TopoDS_Shape& x : concat(a, t))
      for (TopExp_Explorer f(x, TopAbs_FACE); f.More(); f.Next(), ++faces)
        if (!free)
          switch (BRepAdaptor_Surface(TopoDS::Face(f.Current()), false).GetType())
          {
            case GeomAbs_Plane:
            case GeomAbs_Cylinder:
            case GeomAbs_Cone:
            case GeomAbs_Sphere:
            case GeomAbs_Torus:
              break;
            default:
              free = true;
          }
    return free && faces >= 100;
  };
  if (op == 0 && first.glue == 0 && !plain_at_once && facets.source.empty() && t.size() >= 3 && heavy() && !boolean_no_tree())
  {
    // At the working scale (in metres OCCT's fuses of those parts failed).
    std::vector<TopoDS_Shape>     all = concat(a, each);
    std::unique_ptr<ScaledInputs> sc;
    if (!scaled && working_scale() != 1.0 && std::getenv("NOSHAPE_BOOL_NO_SCALE") == nullptr)
    {
      sc = std::make_unique<ScaledInputs>(working_scale());
      for (TopoDS_Shape& x : all)
        x = sc->scale(x);
    }
    {
      const KernelTimer timer("boolean.tree");
      by_tree = fuse_tree(all, first, tree, tree_hist);
    }
    fail_if_cancelled();
    if (by_tree)
    {
      t_bool_path = "occt_tree";
      if (sc)
        scaled = std::move(sc);
    }
  }
  bool by_faces = op == 1 && n_tools >= 8 && t.size() >= 2 && t.size() < n_tools;
  if (!by_tree)
  {
    const KernelTimer timer("boolean.build");
    const CutByFaces scope(by_faces);
    build_cancellable(*b);
  }
  if (cancelled(t_cancel))
    free_elsewhere(b);
  fail_if_cancelled();
  if (!by_tree && by_faces && (b->HasErrors() || !b->IsDone()))
  {
    by_faces = false;
    // As usual, with the split solids.
    b = make();
    b->SetArguments(to_list(a));
    b->SetTools(to_list(t));
    apply_opts(*b, first);
    build_cancellable(*b);
    fail_if_cancelled();
  }
  // Checked glue (patterns): GlueShift is only right when the arguments
  // merely touch; then the union's volume is the sum of theirs. Tools that
  // reach into the arguments: trimmed first (fuse_trimmed). Otherwise (a
  // cut, overlapping tools) the boolean runs again without glue.
  HHist        hist = tree_hist;
  TopoDS_Shape res  = tree;
  const FreeIfCancelled<HHist, TopoDS_Shape> held(hist, res);
  if (!by_tree && first.glue == 3 && (b->HasErrors() || !b->IsDone() || !volumes_add_up(concat(a, t), b->Shape())))
  {
    const bool trimmed = t.size() > 1 && fuse_trimmed(a, t, opts, res, hist);
    fail_if_cancelled();
    if (trimmed)
    {
      t_bool_path = "trimmed";
      res  = without_strips(res, hist);
      if (op == 0)
        res = without_slits(res, hist);
      if (opts.unify)
      {
        const ShapeIMap ins = input_vertices(args, tools);
        res                 = unify_keeping_inputs(res, hist, nullptr, nullptr, &ins);
      }
      res = remesh_facets(res, facets, hist);
      return make_result(concat(args.items, tools.items), res, hist.get(), &srcs);
    }
    else
    {
      BoolOpts plain = opts;
      plain.glue     = 0;
      plain.parallel = first.parallel;
      b              = make();
      b->SetArguments(to_list(a));
      b->SetTools(to_list(t));
      apply_opts(*b, plain);
      build_cancellable(*b);
    }
  }
  // A checked glue cut: kept when each tool's vertices are in or on the part and the part lost each tool's whole volume
  // (a glued cut gone wrong leaves some of a tool), else again without glue.
  if (!by_tree && opts.glue == 4 && op == 1 && (b->HasErrors() || !b->IsDone() || !tools_within_args(a, each) || !cut_volumes_add_up(a, each, b->Shape())))
  {
    fail_if_cancelled();
    BoolOpts plain = opts;
    plain.glue     = 0;
    plain.parallel = first.parallel;
    b              = make();
    b->SetArguments(to_list(a));
    b->SetTools(to_list(t));
    apply_opts(*b, plain);
    // Again from the faces' classification when the first cut was (FACE-PATTERN-30-CUT-SLOW: without it OCCT's split
    // solids of 87 pattern tools took 141 s, with it 1.1 s).
    {
      const CutByFaces scope(by_faces);
      build_cancellable(*b);
    }
    if (by_faces && (b->HasErrors() || !b->IsDone()))
    {
      by_faces = false;
      b        = make();
      b->SetArguments(to_list(a));
      b->SetTools(to_list(t));
      apply_opts(*b, plain);
      build_cancellable(*b);
    }
  }
  fail_if_cancelled();
  if (!by_tree && (b->HasErrors() || !b->IsDone()))
    fail_op("boolean failed: " + algo_errors(*b));
  if (!by_tree)
  {
    const KernelTimer timer("boolean.history");
    hist = cancellable_history(concat(a, t), *b);
    // Built from the faces (patch 0001's CutByFaces), the result's solids are none of the target's images, and
    // the history says the target was deleted; the usual build (and noshape's Boolean) says Modified, which the
    // Rust Boolean's replay and the naming go by: each target solid Modified to the result's solids holding
    // its faces or their pieces.
    if (by_faces)
      for (const TopoDS_Shape& arg : a)
        for (TopExp_Explorer sx(arg, TopAbs_SOLID); sx.More(); sx.Next())
        {
          const TopoDS_Shape& S = sx.Current();
          if (!hist->IsRemoved(S))
            continue;
          ShapeIMap own;
          for (TopExp_Explorer fx(S, TopAbs_FACE); fx.More(); fx.Next())
          {
            own.Add(fx.Current());
            for (const TopoDS_Shape& m : hist->Modified(fx.Current()))
              own.Add(m);
          }
          for (TopExp_Explorer rx(b->Shape(), TopAbs_SOLID); rx.More(); rx.Next())
          {
            bool holds = false;
            for (TopExp_Explorer fx(rx.Current(), TopAbs_FACE); fx.More() && !holds; fx.Next())
              holds = own.Contains(fx.Current());
            if (holds)
              hist->AddModified(S, rx.Current());
          }
        }
  }
  if (!by_tree)
    res = b->Shape();
  // The builder's data (its pave filler: most of a big Boolean's memory)
  // freed before the unify and the checks below, and handed back: a diamond
  // knurl's subtract held 8 GB through its 30 s unify.
  const bool merged_within = !by_tree && op == 2 && b->HasWarning(STANDARD_TYPE(BOPAlgo_AlertAcquiredSelfIntersection));
  // An empty common of two solids whose faces cross where they share material: OCCT lost the shared body, without a
  // word (it hands out whole pieces, and one open edge among them leaves none). Or it lost one of several.
  const bool lost        = !by_tree && op == 2 && args.items.size() == 1 && tools.items.size() == 1 && all_solids({args.items[0], tools.items[0]})
                           && b->DSFiller() != nullptr && share_beside_crossing(*b->DSFiller()->PDS(), args.items[0], tools.items[0], res);
  const bool lost_part   = lost && TopExp_Explorer(res, TopAbs_SOLID).More();
  const bool lost_common = lost && !lost_part;
  b.reset();
  trim_if_grown(trim_after.start);
  fail_if_cancelled();
  // A located input (a pattern's instance: moved, not copied) that OCCT got
  // wrong: a circular Part pattern x2 of a half plate whose blind hole's drill
  // tip sits on the axis came out 94 mm³ bigger than both halves and invalid;
  // with the rotation put into the copy's geometry it is right. Checked by
  // volume where that is cheap (a few tools); a result that can't be right
  // is built again on copies with their locations baked in.
  std::vector<TopoDS_Shape> inputs = concat(args.items, tools.items);
  auto located = [](const std::vector<TopoDS_Shape>& l) {
    return std::any_of(l.begin(), l.end(), [](const TopoDS_Shape& x) { return !x.Location().IsIdentity(); });
  };
  if (!by_tree && n_tools <= 8 && first.glue == 0 && facets.source.empty() && (located(args.items) || located(tools.items)) && all_solids(inputs)
      && !volume_possible(op, args.items, tools.items, res))
  {
    std::vector<TopoDS_Shape> a2, t2;
    for (const TopoDS_Shape& x : args.items)
      a2.push_back(bake_location(x));
    for (const TopoDS_Shape& x : tools.items)
      t2.push_back(bake_location(x));
    const bool baked = std::none_of(a2.begin(), a2.end(), [](const TopoDS_Shape& x) { return x.IsNull(); })
                       && std::none_of(t2.begin(), t2.end(), [](const TopoDS_Shape& x) { return x.IsNull(); });
    if (baked)
    {
      std::unique_ptr<BRepAlgoAPI_BooleanOperation> b2 = make();
      b2->SetArguments(to_list(a2));
      b2->SetTools(to_list(t2));
      apply_opts(*b2, first);
      build_cancellable(*b2);
      fail_if_cancelled();
      if (!b2->HasErrors() && b2->IsDone() && volume_possible(op, a2, t2, b2->Shape()))
      {
        t_bool_path = "occt_baked";
        inputs      = concat(a2, t2);
        hist        = cancellable_history(inputs, *b2);
        res         = b2->Shape();
      }
    }
  }
  // OCCT finding no interaction between solids that overlap (two cylinders
  // 1 mm apart standing on one plane, qa OCCT-UNION-OFFSET-CYL: the union came
  // back as the two, the cut as the target, the common empty; with their
  // bottoms 1 µm apart, right): again with a fuzzy value, kept when it does
  // interact and can be right.
  if (t_bool_path == std::string("occt") && n_tools <= 8 && first.glue == 0 && first.fuzzy <= 0 && facets.source.empty() && all_solids(inputs)
      && no_interaction(op, args.items, tools.items, res) && (tools_reach_in(args.items, tools.items) || tools_reach_in(tools.items, args.items)))
  {
    for (const double fz : {1e-7, 1e-6})
    {
      BoolOpts fuzzy = first;
      fuzzy.fuzzy    = fz;
      std::unique_ptr<BRepAlgoAPI_BooleanOperation> b2 = make();
      b2->SetArguments(to_list(args.items));
      b2->SetTools(to_list(tools.items));
      apply_opts(*b2, fuzzy);
      build_cancellable(*b2);
      fail_if_cancelled();
      if (b2->HasErrors() || !b2->IsDone() || no_interaction(op, args.items, tools.items, b2->Shape()) || !volume_possible(op, args.items, tools.items, b2->Shape()))
        continue;
      t_bool_path = "occt_fuzzy";
      inputs      = concat(args.items, tools.items);
      hist        = cancellable_history(inputs, *b2);
      res         = b2->Shape();
      break;
    }
  }
  // An empty common where OCCT merged edges or corners of one solid through their tolerances: solids that do overlap
  // come out so too (a box's corner 1 mm wide lost the 40 mm³ it shares with another), so the caller can't take it
  // as "apart" (noshape_kernel::common_sure).
  // First on copies with tight tolerances, where nothing merges.
  if (t_bool_path == std::string("occt") && all_solids(inputs)
      && (lost_part || ((merged_within || lost_common) && no_interaction(op, args.items, tools.items, res))))
  {
    t_bool_path        = lost_part ? "occt_part" : lost_common ? "occt_lost" : "occt_doubtful";
    const double least = lost_part ? volume_of(res) * (1 + 1e-6) : 0;
    std::vector<TopoDS_Shape> a2, t2;
    std::transform(args.items.begin(), args.items.end(), std::back_inserter(a2), tight_copy);
    std::transform(tools.items.begin(), tools.items.end(), std::back_inserter(t2), tight_copy);
    std::unique_ptr<BRepAlgoAPI_BooleanOperation> b2 = make();
    b2->SetArguments(to_list(a2));
    b2->SetTools(to_list(t2));
    apply_opts(*b2, first);
    build_cancellable(*b2);
    fail_if_cancelled();
    if (!b2->HasErrors() && b2->IsDone() && BRepCheck_Analyzer(b2->Shape()).IsValid() && !no_interaction(op, a2, t2, b2->Shape())
        && volume_possible(op, a2, t2, b2->Shape()) && volume_of(b2->Shape()) > least
        && !(lost && share_beside_crossing(*b2->DSFiller()->PDS(), a2[0], t2[0], b2->Shape()))
        && !(lost && !common_agrees(a2[0], t2[0], b2->Shape())))
    {
      t_bool_path = "occt_tight";
      inputs      = concat(a2, t2);
      hist        = cancellable_history(inputs, *b2);
      res         = b2->Shape();
    }
    else if (lost && !b2->HasErrors() && b2->IsDone())
    {
      HHist              sewn_hist;
      const TopoDS_Shape sewn = common_of_pieces(*b2, a2[0], t2[0], sewn_hist);
      if (!sewn.IsNull() && volume_of(sewn) > least)
      {
        t_bool_path = "occt_sewn";
        inputs      = concat(a2, t2);
        hist        = sewn_hist;
        res         = sewn;
      }
    }
  }
  // A cut by several tools leaving an edge on more than two faces where no input has one (cf-straight-spline: a slot's
  // flat side and its run-out's cone touch along the profile edge, and OCCT keeps the cone's half inside the slot;
  // live's part is manifold): again with the tools fused first, kept when that is manifold.
  if (op == 1 && n_tools > 1 && facets.source.empty() && all_solids(inputs) && non_manifold(res)
      && std::none_of(inputs.begin(), inputs.end(), [](const TopoDS_Shape& x) { return non_manifold(x); }))
  {
    const KernelTimer               timer("boolean.fused_tools");
    const std::vector<TopoDS_Shape> a2(inputs.begin(), inputs.begin() + static_cast<long>(inputs.size() - n_tools));
    const std::vector<TopoDS_Shape> t2(inputs.begin() + static_cast<long>(inputs.size() - n_tools), inputs.end());
    BoolOpts                        plain = first;
    plain.glue                            = 0;
    BRepAlgoAPI_Fuse                fuse;
    fuse.SetArguments(to_list({t2[0]}));
    fuse.SetTools(to_list(std::vector<TopoDS_Shape>(t2.begin() + 1, t2.end())));
    apply_opts(fuse, plain);
    build_cancellable(fuse);
    fail_if_cancelled();
    if (!fuse.HasErrors() && fuse.IsDone())
    {
      BRepAlgoAPI_Cut cut;
      cut.SetArguments(to_list(a2));
      cut.SetTools(to_list({fuse.Shape()}));
      apply_opts(cut, plain);
      build_cancellable(cut);
      fail_if_cancelled();
      if (!cut.HasErrors() && cut.IsDone() && !non_manifold(cut.Shape()) && volume_possible(op, a2, t2, cut.Shape()))
      {
        t_bool_path = "occt_fused_tools";
        HHist h     = cancellable_history(t2, fuse);
        h->Merge(cancellable_history(concat(a2, {fuse.Shape()}), cut));
        hist = h;
        res  = cut.Shape();
      }
    }
  }
  // Still an edge on more than two faces where no input has one (asm-isaac-ball a04711's Extrude 4: two tools meeting
  // the part in a spot so nearly degenerate that OCCT kept 421.8 of its 423 mm³; live's part is 213.95 and manifold, as
  // OCCT's cut of the same inputs written out as text and read back, their last digits rounded; a fuzzy value of 10 um
  // instead merges a face away): again on such copies, kept when manifold and possible, its history taken back to the
  // inputs (a shape OCCT keeps, its copy).
  if (op == 1 && t_bool_path == std::string("occt") && first.glue == 0 && first.fuzzy <= 0 && facets.source.empty() && all_solids(inputs)
      && non_manifold(res) && std::none_of(inputs.begin(), inputs.end(), [](const TopoDS_Shape& x) { return non_manifold(x); }))
  {
    const KernelTimer         timer("boolean.rounded_copies");
    std::vector<TopoDS_Shape> copies;
    for (const TopoDS_Shape& x : inputs)
    {
      std::stringstream ss;
      BRepTools::Write(x, ss, false, false, TopTools_FormatVersion_CURRENT);
      TopoDS_Shape back;
      BRep_Builder bb;
      BRepTools::Read(back, ss, bb);
      copies.push_back(back);
    }
    ShapeIMap orig, copy;
    for (size_t i = 0; i < inputs.size(); ++i)
    {
      TopExp::MapShapes(inputs[i], orig);
      TopExp::MapShapes(copies[i], copy);
    }
    if (orig.Extent() == copy.Extent())
    {
      const size_t                                   na = inputs.size() - n_tools;
      std::unique_ptr<BRepAlgoAPI_BooleanOperation> b2 = make();
      b2->SetArguments(to_list(std::vector<TopoDS_Shape>(copies.begin(), copies.begin() + static_cast<long>(na))));
      b2->SetTools(to_list(std::vector<TopoDS_Shape>(copies.begin() + static_cast<long>(na), copies.end())));
      apply_opts(*b2, first);
      build_cancellable(*b2);
      fail_if_cancelled();
      const std::vector<TopoDS_Shape> ca(copies.begin(), copies.begin() + static_cast<long>(na)), ct(copies.begin() + static_cast<long>(na), copies.end());
      if (!b2->HasErrors() && b2->IsDone() && !non_manifold(b2->Shape()) && volume_possible(op, ca, ct, b2->Shape()))
      {
        HHist h = new BRepTools_History();
        for (int i = 1; i <= orig.Extent(); ++i)
        {
          if ((i & 0xFF) == 0)
            fail_if_cancelled();
          const TopoDS_Shape &o = orig(i), &c = copy(i);
          if (!BRepTools_History::IsSupportedType(o))
            continue;
          if (b2->IsDeleted(c))
          {
            h->Remove(o);
            continue;
          }
          const auto& m = b2->Modified(c);
          for (const TopoDS_Shape& x : m)
            h->AddModified(o, x);
          if (m.IsEmpty())
            h->AddModified(o, c);
          for (const TopoDS_Shape& g : b2->Generated(c))
            h->AddGenerated(o, g);
        }
        t_bool_path = "occt_rounded_copies";
        hist        = h;
        res         = b2->Shape();
      }
    }
  }
  // A fuse come out invalid where an argument's free-form face lies on another's cylinder, touching it from outside
  // (asm-hand-drill-pinslot's thread on its shaft: OCCT's fuse cut the shaft in three): again with OCCT's glue for
  // shapes that touch, kept when valid and the volumes add up (one shaft, as live's).
  if (op == 0 && !scaled && t_bool_path == std::string("occt") && first.glue == 0 && first.fuzzy <= 0 && facets.source.empty() && all_solids(inputs)
      && on_anothers_cylinder(inputs) && !BRepCheck_Analyzer(res).IsValid())
  {
    const KernelTimer timer("boolean.glued_on_cylinder");
    BoolOpts          glued = first;
    glued.glue              = 1;
    std::unique_ptr<BRepAlgoAPI_BooleanOperation> b2 = make();
    b2->SetArguments(to_list(args.items));
    b2->SetTools(to_list(tools.items));
    apply_opts(*b2, glued);
    build_cancellable(*b2);
    fail_if_cancelled();
    // (Kept only where the tools touch the arguments: the glue takes an overlap for a touch too, its volumes then
    // adding up all the same (asm-hand-drill-pinslot's e53bba Extrude 11: a tool ending on the part's own cylinder, 3
    // of its 14 mm3 inside, the whole tool added). By the tools' points (vertices, edges' and faces' middles) in an
    // argument by more than 1e-5 of their size (0.5 um here): OCCT's common of the thread and its shaft, 0.08 mm3 into it (live 0.08
    // short of the sum), came out 35.6 of the thread's 51.6.)
    auto only_touch = [&]() {
      std::vector<gp_Pnt> pts;
      for (const TopoDS_Shape& t : tools.items)
      {
        for (TopExp_Explorer v(t, TopAbs_VERTEX); v.More(); v.Next())
          pts.push_back(BRep_Tool::Pnt(TopoDS::Vertex(v.Current())));
        for (TopExp_Explorer e(t, TopAbs_EDGE); e.More(); e.Next())
          if (!BRep_Tool::Degenerated(TopoDS::Edge(e.Current())))
          {
            const BRepAdaptor_Curve c(TopoDS::Edge(e.Current()));
            pts.push_back(c.Value(0.5 * (c.FirstParameter() + c.LastParameter())));
          }
        const occ::handle<IntTools_Context> ctx = new IntTools_Context;
        for (TopExp_Explorer f(t, TopAbs_FACE); f.More(); f.Next())
        {
          gp_Pnt   p;
          gp_Pnt2d uv;
          if (BOPTools_AlgoTools3D::PointInFace(TopoDS::Face(f.Current()), p, uv, ctx) == 0)
            pts.push_back(p);
        }
      }
      Bnd_Box box;
      for (const TopoDS_Shape& a : args.items)
        BRepBndLib::Add(a, box);
      const double reach = box.IsVoid() ? 1e-7 : 1e-5 * std::sqrt(box.SquareExtent());
      for (const TopoDS_Shape& a : args.items)
      {
        BRepClass3d_SolidClassifier in(a);
        for (const gp_Pnt& p : pts)
        {
          in.Perform(p, reach);
          if (in.State() == TopAbs_IN)
            return false;
        }
      }
      return true;
    };
    if (!b2->HasErrors() && b2->IsDone() && volumes_add_up(inputs, b2->Shape()) && BRepCheck_Analyzer(b2->Shape()).IsValid() && only_touch())
    {
      t_bool_path = "occt_glued";
      inputs      = concat(args.items, tools.items);
      hist        = cancellable_history(inputs, *b2);
      res         = b2->Shape();
    }
  }
  // A union that lost an argument's body (core's walls on c2-impeller-loft: OCCT's exact fuse of the housing and its
  // nine seats came back invalid, 2 cm³ of the housing's 96): its box no longer holding the biggest argument's (cheap),
  // then its volume short of that argument's by more than OCCT's integration of free-form faces can miss (a percent and
  // a half on that housing). Again with a fuzzy value, kept when valid and whole; else no result rather than a wrong one.
  // (One with no solid at all is boolean_once's to try again glued.)
  if (op == 0 && !scaled && facets.source.empty() && all_solids(inputs) && TopExp_Explorer(res, TopAbs_SOLID).More() && union_lost_a_body(inputs, res))
  {
    bool mended = false;
    for (const double fz : {1e-7, 1e-6})
    {
      BoolOpts fuzzy = first;
      fuzzy.glue     = 0;
      fuzzy.fuzzy    = std::max(first.fuzzy, fz);
      std::unique_ptr<BRepAlgoAPI_BooleanOperation> b2 = make();
      b2->SetArguments(to_list(args.items));
      b2->SetTools(to_list(tools.items));
      apply_opts(*b2, fuzzy);
      build_cancellable(*b2);
      fail_if_cancelled();
      if (b2->HasErrors() || !b2->IsDone() || union_lost_a_body(concat(args.items, tools.items), b2->Shape()) || !BRepCheck_Analyzer(b2->Shape()).IsValid())
        continue;
      t_bool_path = "occt_fuzzy";
      inputs      = concat(args.items, tools.items);
      hist        = cancellable_history(inputs, *b2);
      res         = b2->Shape();
      mended      = true;
      break;
    }
    if (!mended)
      fail_op("boolean failed: the union lost one of its parts");
  }
  // A result with a face inside out (c2-genesis-trunk-hanger "1.5": a round fading to a point, its tip's faces a
  // micrometre off the part's; OCCT's cut came out valid, 89 mm³ bigger than the part, two of its split faces inside
  // out): again with a fuzzy value, kept when none is and its volume can be right; else no result rather than a wrong
  // one (DECISIONS 40a38bc83e).
  if (!scaled && n_tools <= 8 && facets.source.empty() && all_solids(inputs) && inside_out_faces(inputs, res))
  {
    bool mended = false;
    for (const double fz : {1e-7, 1e-6})
    {
      BoolOpts fuzzy = first;
      fuzzy.glue     = 0;
      fuzzy.fuzzy    = std::max(first.fuzzy, fz);
      std::unique_ptr<BRepAlgoAPI_BooleanOperation> b2 = make();
      b2->SetArguments(to_list(args.items));
      b2->SetTools(to_list(tools.items));
      apply_opts(*b2, fuzzy);
      build_cancellable(*b2);
      fail_if_cancelled();
      const std::vector<TopoDS_Shape> ins = concat(args.items, tools.items);
      if (b2->HasErrors() || !b2->IsDone() || inside_out_faces(ins, b2->Shape()) || !volume_possible(op, args.items, tools.items, b2->Shape()))
        continue;
      t_bool_path = "occt_fuzzy";
      inputs      = ins;
      hist        = cancellable_history(inputs, *b2);
      res         = b2->Shape();
      mended      = true;
      break;
    }
    // (Two solids' common once more on tight copies, else sewn from their faces' pieces.)
    if (!mended && op == 2 && args.items.size() == 1 && tools.items.size() == 1)
    {
      const std::vector<TopoDS_Shape> a2{tight_copy(args.items[0])}, t2{tight_copy(tools.items[0])};
      const std::vector<TopoDS_Shape> ins   = concat(a2, t2);
      BoolOpts                        plain = first;
      plain.glue                            = 0;
      std::unique_ptr<BRepAlgoAPI_BooleanOperation> b2 = make();
      b2->SetArguments(to_list(a2));
      b2->SetTools(to_list(t2));
      apply_opts(*b2, plain);
      build_cancellable(*b2);
      fail_if_cancelled();
      if (!b2->HasErrors() && b2->IsDone())
      {
        HHist        h;
        TopoDS_Shape r    = b2->Shape();
        const bool   good = volume_of(r) > 0 && BRepCheck_Analyzer(r).IsValid() && !inside_out_faces(ins, r) && volume_possible(op, a2, t2, r)
                          && !share_beside_crossing(*b2->DSFiller()->PDS(), a2[0], t2[0], r) && common_agrees(a2[0], t2[0], r);
        if (good)
          h = cancellable_history(ins, *b2);
        else
          r = common_of_pieces(*b2, a2[0], t2[0], h);
        if (!r.IsNull())
        {
          t_bool_path = good ? "occt_tight" : "occt_sewn";
          inputs      = ins;
          hist        = h;
          res         = r;
          mended      = true;
        }
      }
    }
    if (!mended)
      fail_op("boolean failed: a face of the result came out inside out");
  }
  {
    const KernelTimer timer("boolean.mend");
    mend_loose_sections(res, inputs);
  }
  if (opts.unify)
  {
    const KernelTimer timer("boolean.unify");
    const ShapeIMap   ins = input_vertices(args, tools);
    res                   = unify_keeping_inputs(res, hist, nullptr, nullptr, &ins);
  }
  if (scaled)
  {
    const KernelTimer timer("boolean.unscale");
    res          = scaled->unscale(res, hist);
    HHist  whole = scaled->hist;
    whole->Merge(hist);
    hist = whole;
  }
  if (facets.source.empty())
    res = without_strips(res, hist);
  if (op == 0)
    res = without_slits(res, hist);
  res = remesh_facets(res, facets, hist);
  const KernelTimer timer("boolean.result");
  return make_result(inputs, res, hist.get(), &srcs);
}

namespace
{
// One solid split by one face covering its whole section (a convex polygon holding the projection of the solid's box,
// or a curved face whose sweep's walls miss the solid): the solid's common with the half-space on the face's side and
// its cut by it, by noshape's Boolean, with OCCT's Splitter's history (the tool face Modified into the section faces).
// False where it doesn't apply or declines.
bool split_by_plane_tried(const TopoDS_Shape& a, const TopoDS_Shape& tool, TopoDS_Shape& out, HHist& hist);

// (An exception inside it: declined, OCCT's Splitter runs.)
bool split_by_plane_ours(const TopoDS_Shape& a, const TopoDS_Shape& tool, TopoDS_Shape& out, HHist& hist)
{
  try
  {
    return split_by_plane_tried(a, tool, out, hist);
  }
  catch (const Standard_Failure&)
  {
    out.Nullify();
    hist = HHist();
    return rust_decline("an exception inside it");
  }
}

// A point's normal on a face's surface (as its surface has it, not the face), at the point's projection on it.
bool surface_normal_near(const TopoDS_Face& x, const gp_Pnt& p, gp_Vec& n)
{
  GeomAPI_ProjectPointOnSurf pr(p, BRep_Tool::Surface(x));
  if (!pr.IsDone() || pr.NbPoints() == 0)
    return false;
  double u, v;
  pr.LowerDistanceParameters(u, v);
  gp_Pnt q;
  BRepGProp_Face(TopoDS::Face(x.Oriented(TopAbs_FORWARD))).Normal(u, v, q, n);
  return n.Magnitude() > 1e-30;
}

// Whether a point lies on an edge's curve within its range.
bool on_edge(const TopoDS_Edge& e, const gp_Pnt& p, double tol)
{
  double                          f, l;
  const occ::handle<Geom_Curve> c = BRep_Tool::Curve(e, f, l);
  if (c.IsNull())
    return false;
  GeomAPI_ProjectPointOnCurve pr(p, c, f, l);
  return pr.NbPoints() > 0 && pr.LowerDistance() <= tol;
}

// Whether lines from a face's edges, all one way, meet a solid (a sweep's walls would cut into it).
class SweepWalls
{
public:
  SweepWalls(const TopoDS_Shape& solid, const TopoDS_Face& f)
  {
    for (TopExp_Explorer x(solid, TopAbs_FACE); x.More(); x.Next())
      myFaces.emplace_back(TopoDS::Face(x.Current()));
    constexpr int N = 8;
    for (TopExp_Explorer x(f, TopAbs_EDGE); x.More(); x.Next())
    {
      const TopoDS_Edge& e = TopoDS::Edge(x.Current());
      if (BRep_Tool::Degenerated(e))
        continue;
      const BRepAdaptor_Curve c(e);
      myStart = std::max(myStart, BRep_Tool::Tolerance(e) + 1e-6);
      for (int i = 0; i < N; ++i)
        myFrom.push_back(c.Value(c.FirstParameter() + (c.LastParameter() - c.FirstParameter()) * (i + 0.47) / N));
    }
  }

  bool meet(const gp_Dir& d)
  {
    for (const gp_Pnt& p : myFrom)
      for (Face& g : myFaces)
        if (g.meets(gp_Lin(p, d), myStart))
          return true;
    return false;
  }

private:
  struct Face
  {
    TopoDS_Face                                face;
    std::vector<Bnd_Box>                       boxes;
    std::unique_ptr<IntCurvesFace_Intersector> exact;

    // (A B-spline face by its knot spans' poles: few lines need the surface itself.)
    explicit Face(const TopoDS_Face& f) : face(f)
    {
      TopLoc_Location                        l;
      const occ::handle<Geom_BSplineSurface> s = occ::down_cast<Geom_BSplineSurface>(BRep_Tool::Surface(f, l));
      const double                           tol = BRep_Tool::Tolerance(f) + Precision::Confusion();
      if (s.IsNull() || s->IsUPeriodic() || s->IsVPeriodic())
      {
        boxes.resize(1);
        BRepBndLib::Add(f, boxes[0], false);
        boxes[0].Enlarge(tol);
        return;
      }
      double u0, u1, v0, v1;
      BRepTools::UVBounds(f, u0, u1, v0, v1);
      int pu = 0;
      for (int i = 1; i < s->NbUKnots(); ++i)
      {
        pu += s->UMultiplicity(i);
        if (s->UKnot(i + 1) <= u0 || s->UKnot(i) >= u1)
          continue;
        int pv = 0;
        for (int j = 1; j < s->NbVKnots(); ++j)
        {
          pv += s->VMultiplicity(j);
          if (s->VKnot(j + 1) <= v0 || s->VKnot(j) >= v1)
            continue;
          Bnd_Box b;
          for (int m = pu - s->UDegree(); m <= pu; ++m)
            for (int n = pv - s->VDegree(); n <= pv; ++n)
              b.Add(s->Pole(m, n).Transformed(l.Transformation()));
          b.Enlarge(tol);
          boxes.push_back(b);
        }
      }
    }

    bool meets(const gp_Lin& line, double from)
    {
      if (std::all_of(boxes.begin(), boxes.end(), [&](const Bnd_Box& b) { return b.IsVoid() || misses(line, b); }))
        return false;
      if (!exact)
        exact = std::make_unique<IntCurvesFace_Intersector>(face, Precision::Confusion());
      exact->Perform(line, from, Precision::Infinite());
      return exact->IsDone() && exact->NbPnt() > 0;
    }

    static bool misses(const gp_Lin& line, const Bnd_Box& b)
    {
      double lo[3], hi[3], t0 = 0, t1 = Precision::Infinite();
      b.Get(lo[0], lo[1], lo[2], hi[0], hi[1], hi[2]);
      for (int k = 0; k < 3; ++k)
      {
        const double p = line.Location().Coord(k + 1), d = line.Direction().Coord(k + 1);
        if (std::abs(d) < 1e-14)
        {
          if (p < lo[k] || p > hi[k])
            return true;
          continue;
        }
        const double x = (lo[k] - p) / d, y = (hi[k] - p) / d;
        t0 = std::max(t0, std::min(x, y));
        t1 = std::min(t1, std::max(x, y));
      }
      return t0 > t1;
    }
  };

  std::vector<Face>   myFaces;
  std::vector<gp_Pnt> myFrom;
  double              myStart = 0;
};

// The half-space of a curved face: the face swept past the solid along its surface's normal at its middle, or against it
// (`back`), where every normal of its surface leans that way (one sheet over the sweep's plane). Its walls and far end
// must miss the solid, checked on the Booleans' histories.
bool free_half_space(const TopoDS_Shape& a, const TopoDS_Face& f, TopoDS_Shape& h, TopoDS_Face& hbase, bool& back)
{
  double u0, u1, v0, v1;
  BRepTools::UVBounds(f, u0, u1, v0, v1);
  const BRepGProp_Face sf(TopoDS::Face(f.Oriented(TopAbs_FORWARD)));
  gp_Pnt               q;
  gp_Vec               d;
  sf.Normal(0.5 * (u0 + u1), 0.5 * (v0 + v1), q, d);
  if (d.Magnitude() <= 1e-30)
    return rust_decline("a split by a face without a normal");
  d.Normalize();
  // (Where the face's edges lie on the solid's planar faces (a parting sheet ending on a part's end walls), swept within
  // their planes: else its walls cut into the solid there; c2-parting-line-draft-parting-line's Split 3.)
  std::vector<gp_Dir> walls;
  for (TopExp_Explorer ex(f, TopAbs_EDGE); ex.More(); ex.Next())
  {
    const BRepAdaptor_Curve c(TopoDS::Edge(ex.Current()));
    const double            tol = BRep_Tool::Tolerance(TopoDS::Edge(ex.Current())) + Precision::Confusion();
    for (TopExp_Explorer fx(a, TopAbs_FACE); fx.More(); fx.Next())
    {
      const TopoDS_Face&  g = TopoDS::Face(fx.Current());
      BRepAdaptor_Surface gs(g, false);
      if (gs.GetType() != GeomAbs_Plane)
        continue;
      const gp_Pln pl = gs.Plane();
      bool         on = true;
      for (int k = 0; k <= 4 && on; ++k)
        on = pl.Distance(c.Value(c.FirstParameter() + (c.LastParameter() - c.FirstParameter()) * k / 4)) <= tol;
      if (!on)
        continue;
      BRepClass_FaceClassifier fc(g, c.Value(0.5 * (c.FirstParameter() + c.LastParameter())), tol);
      if (fc.State() != TopAbs_IN && fc.State() != TopAbs_ON)
        continue;
      const gp_Dir n = pl.Axis().Direction();
      if (std::none_of(walls.begin(), walls.end(), [&](const gp_Dir& w) { return w.IsParallel(n, 1e-9); }))
        walls.push_back(n);
    }
  }
  if (walls.size() > 2)
    return rust_decline("a split's sheet ends on three walls");
  if (walls.size() == 1)
    d -= gp_Vec(walls[0]) * d.Dot(gp_Vec(walls[0]));
  if (walls.size() == 2)
  {
    const gp_Vec along = gp_Vec(walls[0]).Crossed(gp_Vec(walls[1]));
    d                  = along * (along.Dot(d) < 0 ? -1.0 : 1.0);
  }
  if (d.Magnitude() <= 0.1)
    return rust_decline("a split's sheet leans along its walls");
  d.Normalize();
  constexpr int N = 8;
  for (int i = 0; i <= N; ++i)
    for (int j = 0; j <= N; ++j)
    {
      gp_Vec m;
      sf.Normal(u0 + (u1 - u0) * i / N, v0 + (v1 - v0) * j / N, q, m);
      if (m.Magnitude() <= 1e-30 || m.Dot(d) < 0.1 * m.Magnitude())
        return rust_decline("a split's sheet turns too far to sweep");
    }
  // (Swept the way its walls miss the solid; a wall on a planar face can't be told by lines.)
  back = false;
  if (walls.empty())
  {
    SweepWalls sweep(a, f);
    back = sweep.meet(gp_Dir(d));
    if (back && sweep.meet(gp_Dir(d.Reversed())))
      return rust_decline("a split's sweep meets the solid both ways");
    if (back)
      d.Reverse();
  }
  Bnd_Box bb;
  BRepBndLib::Add(a, bb, false);
  BRepBndLib::Add(f, bb, false);
  if (bb.IsVoid())
    return rust_decline("a split without a box");
  BRepPrimAPI_MakePrism hp(f, d * (2 * std::sqrt(bb.SquareExtent()) + 1e-3), false, true);
  if (!hp.IsDone())
    return rust_decline("a split's sweep");
  h     = hp.Shape();
  hbase = TopoDS::Face(hp.FirstShape());
  return !hbase.IsNull();
}

bool split_by_plane_tried(const TopoDS_Shape& a, const TopoDS_Shape& tool, TopoDS_Shape& out, HHist& hist)
{
  if (!rust_boolean_on() || a.ShapeType() != TopAbs_SOLID || tool.ShapeType() != TopAbs_FACE)
    return false;
  const TopoDS_Face   f = TopoDS::Face(tool);
  BRepAdaptor_Surface su(f, false);
  TopoDS_Shape        h;
  TopoDS_Face         hbase;
  const bool          planar = su.GetType() == GeomAbs_Plane;
  bool                back   = false;
  if (!planar && !free_half_space(a, f, h, hbase, back))
    return false;
  if (planar)
  {
    // A convex polygon: one wire of straight edges turning one way.
    ShapeIMap wires;
    TopExp::MapShapes(f, TopAbs_WIRE, wires);
    if (wires.Extent() != 1)
      return rust_decline("a split by a plane with holes");
    const gp_Pln        pl = su.Plane();
    const gp_Dir        n  = pl.Axis().Direction();
    std::vector<gp_Pnt> poly;
    for (BRepTools_WireExplorer w(TopoDS::Wire(wires(1)), f); w.More(); w.Next())
    {
      if (BRepAdaptor_Curve(w.Current()).GetType() != GeomAbs_Line)
        return rust_decline("a split by a plane with a bent edge");
      poly.push_back(BRep_Tool::Pnt(w.CurrentVertex()));
    }
    if (poly.size() < 3)
      return rust_decline("a split by a plane without corners");
    int turn = 0;
    for (size_t i = 0; i < poly.size(); ++i)
    {
      const gp_Vec u(poly[i], poly[(i + 1) % poly.size()]), v(poly[(i + 1) % poly.size()], poly[(i + 2) % poly.size()]);
      const double c = u.Crossed(v).Dot(gp_Vec(n));
      if (std::abs(c) <= 1e-18)
        continue;
      const int sg = c > 0 ? 1 : -1;
      if (turn != 0 && sg != turn)
        return rust_decline("a split by a plane not convex");
      turn = sg;
    }
    // The solid's box, its corners on the plane inside the polygon.
    Bnd_Box bb;
    BRepBndLib::Add(a, bb, false);
    if (bb.IsVoid())
      return rust_decline("a split without a box");
    double x0, y0, z0, x1, y1, z1;
    bb.Get(x0, y0, z0, x1, y1, z1);
    for (int k = 0; k < 8; ++k)
    {
      const gp_Pnt c((k & 1) ? x1 : x0, (k & 2) ? y1 : y0, (k & 4) ? z1 : z0);
      const gp_Pnt q = c.Translated(gp_Vec(n) * -gp_Vec(pl.Location(), c).Dot(gp_Vec(n)));
      BRepClass_FaceClassifier fc(f, q, Precision::Confusion());
      if (fc.State() != TopAbs_IN && fc.State() != TopAbs_ON)
        return rust_decline("a split by a plane that ends inside the box");
    }
    // The half-space: a square on the plane past the box, swept along the normal past it.
    const double size = 2 * std::sqrt(bb.SquareExtent()) + 1;
    const gp_Pnt mid  = gp_Pnt((x0 + x1) / 2, (y0 + y1) / 2, (z0 + z1) / 2);
    const gp_Pnt o    = mid.Translated(gp_Vec(n) * -gp_Vec(pl.Location(), mid).Dot(gp_Vec(n)));
    const gp_Pln sq(gp_Ax3(o, n, pl.Position().XDirection()));
    const TopoDS_Face base = BRepBuilderAPI_MakeFace(sq, -size, size, -size, size).Face();
    BRepPrimAPI_MakePrism hp(base, gp_Vec(n) * size, false, true);
    if (!hp.IsDone())
      return rust_decline("a split's sweep");
    h = hp.Shape();
    for (TopExp_Explorer e(h, TopAbs_FACE); e.More(); e.Next())
    {
      BRepAdaptor_Surface hs(TopoDS::Face(e.Current()), false);
      if (hs.GetType() == GeomAbs_Plane && std::abs(gp_Vec(hs.Plane().Location(), o).Dot(gp_Vec(n))) <= 1e-12 * size &&
          hs.Plane().Axis().Direction().IsParallel(n, 1e-12))
        hbase = TopoDS::Face(e.Current());
    }
    if (hbase.IsNull())
      return rust_decline("a split's sweep without its base");
  }
  TopoDS_Shape                          parts[2];
  HHist                                 hs[2];
  // (The cut takes the common's sections: the same faces' (c2-surf-workshop-knifehandle's Fillet 3, B-spline faces').)
  const RustSectionsShared              sections;
  std::vector<const OcShape*>           srcs;
  std::vector<std::unique_ptr<OcShape>> own;
  for (int k = 0; k < 2; ++k)
  {
    // (The normal's side first.)
    const bool common = (k == 0) != back;
    if (!rust_boolean(common ? 2 : 1, {a, h}, srcs, own, parts[k], hs[k], 0.0, false))
      return rust_decline(((common ? "a split's common: " : "a split's cut: ") + rust_last_decline()).c_str());
    if (!TopExp_Explorer(parts[k], TopAbs_SOLID).More())
      return rust_decline("a split's half without a solid");
  }
  // (A curved face's sweep: its walls and far end gone from both, the solid split by the face alone.)
  // (A wall lying on one of the solid's planar faces (swept within it): kept only as that face's image.)
  auto as_solids = [&](const HHist& x, const TopoDS_Shape& w) {
    const NCollection_List<TopoDS_Shape>& m = x->Modified(w);
    if (m.IsEmpty() || !x->Generated(w).IsEmpty())
      return false;
    for (const TopoDS_Shape& r : m)
    {
      bool found = false;
      for (TopExp_Explorer fx(a, TopAbs_FACE); fx.More() && !found; fx.Next())
        for (const TopoDS_Shape& y : x->Modified(fx.Current()))
          found = found || y.IsSame(r);
      if (!found)
        return false;
    }
    return true;
  };
  for (TopExp_Explorer e(h, TopAbs_FACE); e.More() && !planar; e.Next())
    if (!e.Current().IsSame(hbase))
      for (const HHist& x : hs)
        if (x.IsNull() || !(x->IsRemoved(e.Current()) || as_solids(x, e.Current())))
          return rust_decline("a split's sweep left a wall");
  // The halves share their cut faces, edges and vertices, as OCCT's Splitter's (the display meshes faces shared between
  // bodies once, and names go by them): the cut's replaced by the common's, matched by place.
  occ::handle<BRepTools_History> moved;
  {
    if (hs[0].IsNull() || hs[1].IsNull())
      return false;
    std::vector<TopoDS_Face> cuts[2];
    for (int k = 0; k < 2; ++k)
      for (ShapeList::Iterator it(hs[k]->Modified(hbase)); it.More(); it.Next())
        cuts[k].push_back(TopoDS::Face(it.Value()));
    // (Each of the common's matched in the cut's; the cut's others are the solid's own faces on the plane (a board's top
    // around the parts standing on it: cf-fix-pcb), not shared.)
    if (cuts[0].empty() || cuts[0].size() > cuts[1].size())
      return rust_decline("a split's cut faces, their number");
    auto props = [](const TopoDS_Face& x) {
      GProp_GProps g;
      BRepGProp::SurfaceProperties(x, g);
      return std::make_pair(g.Mass(), g.CentreOfMass());
    };
    auto tol_of = [](const TopoDS_Shape& x, const TopoDS_Shape& y) { return 2 * (BRep_Tool::MaxTolerance(x, TopAbs_VERTEX) + BRep_Tool::MaxTolerance(y, TopAbs_VERTEX)) + 1e-9; };
    occ::handle<BRepTools_ReShape> rs = new BRepTools_ReShape;
    std::vector<std::pair<double, gp_Pnt>> p2;
    for (const TopoDS_Face& x : cuts[1])
      p2.push_back(props(x));
    std::vector<char> used(cuts[1].size(), 0);
    for (const TopoDS_Face& f1 : cuts[0])
    {
      const auto [a1, c1] = props(f1);
      // (On a curved face the two halves' borders are fitted apart: as much area as the band between them holds.)
      GProp_GProps rim;
      if (!planar)
        BRepGProp::LinearProperties(f1, rim);
      const double band  = std::min(rim.Mass() * BRep_Tool::MaxTolerance(f1, TopAbs_EDGE), 1e-3 * a1);
      size_t       found = cuts[1].size();
      for (size_t i = 0; i < cuts[1].size() && found == cuts[1].size(); ++i)
        if (!used[i] && std::abs(p2[i].first - a1) <= std::max(1e-9 * std::max(a1, p2[i].first), band) && p2[i].second.Distance(c1) <= tol_of(f1, cuts[1][i]))
          found = i;
      if (found == cuts[1].size())
        return rust_decline("a split's cut faces, no match");
      used[found]           = 1;
      const TopoDS_Face& f2 = cuts[1][found];
      const double       tol = tol_of(f1, f2);
      ShapeIMap          v1s, e1s;
      TopExp::MapShapes(f1, TopAbs_VERTEX, v1s);
      TopExp::MapShapes(f1, TopAbs_EDGE, e1s);
      NCollection_DataMap<TopoDS_Shape, TopoDS_Shape, TopTools_ShapeMapHasher> vmap;
      for (TopExp_Explorer x(f2, TopAbs_VERTEX); x.More(); x.Next())
      {
        if (vmap.IsBound(x.Current()))
          continue;
        const gp_Pnt p = BRep_Tool::Pnt(TopoDS::Vertex(x.Current()));
        int          found = 0;
        // (The nearest: a section's edge can be shorter than the tolerance, c2-knifehandle's Fillet 2.)
        double best = tol;
        for (int i = 1; i <= v1s.Extent(); ++i)
          if (const double d = BRep_Tool::Pnt(TopoDS::Vertex(v1s(i))).Distance(p); d <= best)
            found = i, best = d;
        if (found == 0)
          return rust_decline("a split's vertex, no match");
        vmap.Bind(x.Current(), v1s(found));
        rs->Replace(x.Current().Oriented(TopAbs_FORWARD), v1s(found).Oriented(TopAbs_FORWARD));
      }
      for (TopExp_Explorer x(f2, TopAbs_EDGE); x.More(); x.Next())
      {
        const TopoDS_Edge e2 = TopoDS::Edge(x.Current().Oriented(TopAbs_FORWARD));
        if (rs->IsRecorded(e2))
          continue;
        TopoDS_Vertex a2v, b2v;
        TopExp::Vertices(e2, a2v, b2v);
        BRepAdaptor_Curve ca(e2);
        const gp_Pnt      m2 = ca.Value(0.5 * (ca.FirstParameter() + ca.LastParameter()));
        int               found = 0;
        bool              same  = true;
        for (int i = 1; i <= e1s.Extent() && found == 0; ++i)
        {
          const TopoDS_Edge e1 = TopoDS::Edge(e1s(i).Oriented(TopAbs_FORWARD));
          TopoDS_Vertex     a1v, b1v;
          TopExp::Vertices(e1, a1v, b1v);
          BRepAdaptor_Curve cb(e1);
          // (A curved face's section edges are each Boolean's own B-splines, parametrised apart: the middle on the curve.)
          if (cb.Value(0.5 * (cb.FirstParameter() + cb.LastParameter())).Distance(m2) > tol && (planar || !on_edge(e1, m2, tol + 2 * (BRep_Tool::Tolerance(e1) + BRep_Tool::Tolerance(e2)))))
            continue;
          if (a1v.IsSame(vmap.Find(a2v)) && b1v.IsSame(vmap.Find(b2v)))
            found = i, same = true;
          else if (a1v.IsSame(vmap.Find(b2v)) && b1v.IsSame(vmap.Find(a2v)))
            found = i, same = false;
        }
        if (found == 0)
          return rust_decline("a split's edge, no match");
        rs->Replace(e2, e1s(found).Oriented(same ? TopAbs_FORWARD : TopAbs_REVERSED));
      }
      // (Its normal the way the cut's own face's was.)
      BRepAdaptor_Surface sa(f1, false), sb(f2, false);
      gp_Vec              na, nb;
      if (!planar && !(surface_normal_near(f1, c1, na) && surface_normal_near(f2, c1, nb)))
        return false;
      const bool alike = planar ? sa.Plane().Axis().Direction().Dot(sb.Plane().Axis().Direction()) > 0 : na.Dot(nb) > 0;
      rs->Replace(f2.Oriented(TopAbs_FORWARD), f1.Oriented(alike ? TopAbs_FORWARD : TopAbs_REVERSED));
    }
    parts[1] = rs->Apply(parts[1]);
    moved    = rs->History();
    // (The common's edges on the cut's curved faces: their curves on those faces, each Boolean's surfaces its own.)
    for (TopExp_Explorer fx(parts[1], TopAbs_FACE); fx.More(); fx.Next())
      for (TopExp_Explorer ex(fx.Current(), TopAbs_EDGE); ex.More(); ex.Next())
      {
        const TopoDS_Edge& e = TopoDS::Edge(ex.Current());
        const TopoDS_Face& f = TopoDS::Face(fx.Current());
        double             t0, t1;
        if (!rs->IsNewShape(e) || !BRep_Tool::CurveOnSurface(e, f, t0, t1).IsNull())
          continue;
        ShapeFix_Edge fix;
        if (!fix.FixAddPCurve(e, f, false, BRep_Tool::Tolerance(e)) && fix.Status(ShapeExtend_FAIL))
          return false;
        fix.FixSameParameter(e);
      }
  }
  // Where the cut's own history's images went in the sharing.
  auto shared = [&](const TopoDS_Shape& x, const std::function<void(const TopoDS_Shape&)>& add) {
    if (moved.IsNull() || !moved->IsSupportedType(x) || (moved->Modified(x).IsEmpty() && !moved->IsRemoved(x)))
    {
      add(x);
      return;
    }
    for (ShapeList::Iterator it(moved->Modified(x)); it.More(); it.Next())
      add(it.Value());
  };
  // The history: an argument's sub-shape kept where either kept it, its images in both, removed where both removed it;
  // the tool face into the half-space's base face's images; its edges and vertices gone.
  hist = new BRepTools_History();
  for (TopAbs_ShapeEnum kind : {TopAbs_FACE, TopAbs_EDGE, TopAbs_VERTEX})
  {
    ShapeIMap m;
    TopExp::MapShapes(a, kind, m);
    for (int i = 1; i <= m.Extent(); ++i)
    {
      bool removed = true;
      for (int k = 0; k < 2; ++k)
      {
        const HHist& x = hs[k];
        if (x.IsNull())
        {
          removed = false;
          continue;
        }
        if (!x->IsRemoved(m(i)))
          removed = false;
        for (ShapeList::Iterator it(x->Modified(m(i))); it.More(); it.Next())
          shared(it.Value(), [&](const TopoDS_Shape& y) { hist->AddModified(m(i), y); });
        for (ShapeList::Iterator it(x->Generated(m(i))); it.More(); it.Next())
          shared(it.Value(), [&](const TopoDS_Shape& y) { hist->AddGenerated(m(i), y); });
      }
      // (Kept by the cut and rebuilt by the sharing: its new self.)
      if (!hs[1]->IsRemoved(m(i)) && hs[1]->Modified(m(i)).IsEmpty() && !moved.IsNull() && moved->IsSupportedType(m(i)) && !moved->Modified(m(i)).IsEmpty())
        for (ShapeList::Iterator it(moved->Modified(m(i))); it.More(); it.Next())
          hist->AddModified(m(i), it.Value());
      if (removed)
        hist->Remove(m(i));
    }
  }
  // (The shared cut faces once, the common's; the cut's own besides.)
  for (ShapeList::Iterator it(hs[0]->Modified(hbase)); it.More(); it.Next())
    hist->AddModified(f, it.Value());
  for (ShapeList::Iterator it(hs[1]->Modified(hbase)); it.More(); it.Next())
    if (moved.IsNull() || !moved->IsRemoved(it.Value()))
      shared(it.Value(), [&](const TopoDS_Shape& y) {
        bool dup = false;
        for (ShapeList::Iterator jt(hist->Modified(f)); jt.More() && !dup; jt.Next())
          dup = jt.Value().IsSame(y);
        if (!dup)
          hist->AddModified(f, y);
      });
  for (int k = 0; k < 2; ++k)
    for (ShapeList::Iterator it(hs[k]->Generated(hbase)); it.More(); it.Next())
      shared(it.Value(), [&](const TopoDS_Shape& y) { hist->AddGenerated(f, y); });
  for (TopAbs_ShapeEnum kind : {TopAbs_EDGE, TopAbs_VERTEX})
    for (TopExp_Explorer e(f, kind); e.More(); e.Next())
      hist->Remove(e.Current());
  BRep_Builder    b;
  TopoDS_Compound c;
  b.MakeCompound(c);
  for (const TopoDS_Shape& p : parts)
    for (TopExp_Explorer e(p, TopAbs_SOLID); e.More(); e.Next())
      b.Add(c, e.Current());
  out = c;
  return true;
}
} // namespace

// `shape`'s faces split along `edges`, each lying on its faces within `tol` (cut where it crosses their edges, each piece's
// curve on its face projected) and ending on their boundaries: in 2D, no curve checked against another face (a blend's
// touch curves on its walls: c2-impeller-loft's Fillet 1, its general split ~270 ms of 9 edge-face intersections).
OpOut op_split_on(const OcShape& shape, const OcShapeList& edges, double tol)
{
  require_non_null(shape.shape, "shape");
  if (edges.items.empty())
    fail_invalid("split needs at least one edge");
  const KernelTimer   timer("split.on");
  ShapeIMap           faces;
  TopExp::MapShapes(shape.shape, TopAbs_FACE, faces);
  BRepFeat_SplitShape        sp(shape.shape);
  BRep_Builder               b;
  std::vector<TopoDS_Vertex> ends;
  // Boxes of the part's faces and edges, widened by `tol`: a piece's host and a curve's crossings only among those near.
  auto boxes = [&](const ShapeIMap& m) {
    std::vector<Bnd_Box> bs(m.Extent() + 1);
    for (int j = 1; j <= m.Extent(); ++j)
    {
      BRepBndLib::Add(m(j), bs[j]);
      bs[j].Enlarge(tol);
    }
    return bs;
  };
  ShapeIMap pedges;
  TopExp::MapShapes(shape.shape, TopAbs_EDGE, pedges);
  const std::vector<Bnd_Box> fbox = boxes(faces), ebox = boxes(pedges);
  // Where a curve crosses the part's edges, beyond its ends: each piece between lies on one face (a touch circle round a
  // hole over its two half-cylinders, a contact line over B-spline patches: core's native blends).
  auto crossings = [&](const occ::handle<Geom_Curve>& c3, double f, double l, double etol) {
    std::vector<double> ts;
    Bnd_Box             cb;
    BndLib_Add3dCurve::Add(GeomAdaptor_Curve(c3, f, l), tol, cb);
    const gp_Pnt pf = c3->Value(f), pl = c3->Value(l);
    for (int j = 1; j <= pedges.Extent(); ++j)
    {
      const TopoDS_Edge& pe = TopoDS::Edge(pedges(j));
      if (ebox[j].IsOut(cb) || BRep_Tool::Degenerated(pe))
        continue;
      double                        ef, el;
      const occ::handle<Geom_Curve> ec = BRep_Tool::Curve(pe, ef, el);
      if (ec.IsNull())
        continue;
      GeomAPI_ExtremaCurveCurve x(c3, ec, f, l, ef, el);
      if (x.NbExtrema() == 0 || x.Extrema().IsParallel())
        continue;
      const double thr = std::max({tol, etol, BRep_Tool::Tolerance(pe)});
      for (int k = 1; k <= x.NbExtrema(); ++k)
      {
        if (x.Distance(k) > thr)
          continue;
        double t, u;
        x.Parameters(k, t, u);
        const gp_Pnt p = c3->Value(t);
        if (p.Distance(pf) > thr && p.Distance(pl) > thr)
          ts.push_back(t);
      }
    }
    std::sort(ts.begin(), ts.end());
    std::vector<double> kept{f};
    for (double t : ts)
      if (t > f && t < l && c3->Value(t).Distance(c3->Value(kept.back())) > std::max(tol, etol))
        kept.push_back(t);
    kept.push_back(l);
    return kept;
  };
  // The face a point lies on within `tol`, the nearest: 0 when none.
  auto host = [&](const gp_Pnt& p) {
    const TopoDS_Vertex mid  = BRepBuilderAPI_MakeVertex(p);
    int                 on   = 0;
    double              best = tol;
    for (int j = 1; j <= faces.Extent(); ++j)
    {
      if (fbox[j].IsOut(p))
        continue;
      BRepExtrema_DistShapeShape d(mid, faces(j));
      if (d.IsDone() && d.Value() <= best)
      {
        best = d.Value();
        on   = j;
      }
    }
    return on;
  };
  for (const TopoDS_Shape& x : edges.items)
  {
    const TopoDS_Edge e = TopoDS::Edge(x);
    double            ef, el;
    const occ::handle<Geom_Curve> c3 = BRep_Tool::Curve(e, ef, el);
    if (c3.IsNull())
      fail_invalid("an edge without a curve");
    const std::vector<double> xs = crossings(c3, ef, el, BRep_Tool::Tolerance(e));
    bool                      hosted = false;
    for (size_t xi = 0; xi + 1 < xs.size(); ++xi)
    {
      const double f = xs[xi], l = xs[xi + 1];
      // (A piece off every face, over a hole the curve passes or past the part's end, splits nothing.)
      const int on = host(c3->Value(0.5 * (f + l)));
      if (on == 0 || host(c3->Value(0.75 * f + 0.25 * l)) != on || host(c3->Value(0.25 * f + 0.75 * l)) != on)
        continue;
      hosted = true;
      const TopoDS_Face               face = TopoDS::Face(faces(on));
      double                          reached = 0;
      occ::handle<Geom2d_Curve> c2 = GeomProjLib::Curve2d(c3, f, l, BRep_Tool::Surface(face), reached);
      // (Else its points' feet, each from the last, interpolated at its own parameters: a loft's touch curve on the
      // sheet c2-surf-workshop-mutualtrim's Fillet 1 rounds, where the projection failed.)
      if (c2.IsNull())
      {
        ShapeAnalysis_Surface sas(BRep_Tool::Surface(face));
        constexpr int         N = 32;
        occ::handle<NCollection_HArray1<gp_Pnt2d>> uv = new NCollection_HArray1<gp_Pnt2d>(1, N + 1);
        occ::handle<NCollection_HArray1<double>>   ts = new NCollection_HArray1<double>(1, N + 1);
        gp_Pnt2d                                   last;
        bool                                       on = true;
        for (int k = 0; k <= N && on; ++k)
        {
          const double t = f + (l - f) * k / N;
          last           = k == 0 ? sas.ValueOfUV(c3->Value(t), 1e-9) : sas.NextValueOfUV(last, c3->Value(t), 1e-9);
          on             = sas.Gap() <= tol;
          reached        = std::max(reached, sas.Gap());
          uv->SetValue(k + 1, last);
          ts->SetValue(k + 1, t);
        }
        if (on)
        {
          Geom2dAPI_Interpolate ip(uv, ts, false, 1e-9);
          ip.Perform();
          if (ip.IsDone())
            c2 = occ::handle<Geom2d_Curve>(ip.Curve());
        }
      }
      if (c2.IsNull())
        fail_op("an edge with no curve on its face");
      // A vertex at `p`: the one already there (two lofts' touch curves meeting mid-face chain into one cut).
      auto vertex_at = [&](const gp_Pnt& p, double vtol) {
        for (const TopoDS_Vertex& w : ends)
          if (BRep_Tool::Pnt(w).Distance(p) <= tol)
            return w;
        TopoDS_Vertex v;
        b.MakeVertex(v, p, std::max(vtol, tol));
        ends.push_back(v);
        return v;
      };
      // Where its curve on a periodic face crosses the face's seam: cut there, the piece past it a period over.
      std::vector<double>             cuts{f, l};
      const occ::handle<Geom_Surface> surf = BRep_Tool::Surface(face);
      double                          u0, u1, v0, v1;
      BRepTools::UVBounds(face, u0, u1, v0, v1);
      if (surf->IsUPeriodic())
      {
        const double per = surf->UPeriod();
        auto         out = [&](double t) { return c2->Value(t).X() < u0 - 1e-9 * per || c2->Value(t).X() > u1 + 1e-9 * per; };
        constexpr int N = 64;
        for (int k = 0; k < N; ++k)
        {
          double ta = f + (l - f) * k / N, tb = f + (l - f) * (k + 1) / N;
          if (out(ta) == out(tb))
            continue;
          const bool oa = out(ta);
          for (int it = 0; it < 60; ++it)
          {
            const double tm = 0.5 * (ta + tb);
            (out(tm) == oa ? ta : tb) = tm;
          }
          cuts.push_back(0.5 * (ta + tb));
        }
      }
      std::sort(cuts.begin(), cuts.end());
      const double etol = std::max({BRep_Tool::Tolerance(e), reached, tol * 0.1});
      for (size_t k = 0; k + 1 < cuts.size(); ++k)
      {
        const double t0 = cuts[k], t1 = cuts[k + 1];
        if (t1 - t0 <= 1e-12 * (l - f))
          continue;
        occ::handle<Geom2d_Curve> pc = c2;
        if (surf->IsUPeriodic())
        {
          const double per = surf->UPeriod(), um = c2->Value(0.5 * (t0 + t1)).X();
          const double sh  = um < u0 ? per * std::ceil((u0 - um) / per) : um > u1 ? -per * std::ceil((um - u1) / per) : 0.0;
          if (sh != 0)
            pc = occ::down_cast<Geom2d_Curve>(c2->Translated(gp_Vec2d(sh, 0)));
        }
        TopoDS_Edge piece;
        b.MakeEdge(piece, c3, etol);
        const TopoDS_Vertex a  = vertex_at(c3->Value(t0), etol), z = vertex_at(c3->Value(t1), etol);
        b.Add(piece, a.Oriented(TopAbs_FORWARD));
        b.Add(piece, z.Oriented(TopAbs_REVERSED));
        b.Range(piece, t0, t1);
        b.UpdateEdge(piece, pc, face, etol);
        b.Range(piece, face, t0, t1);
        b.UpdateVertex(a, t0, piece, etol);
        // (Its end as the reversed vertex: a closed piece's one vertex as given would set its start twice, a range of no length.)
        b.UpdateVertex(TopoDS::Vertex(z.Oriented(TopAbs_REVERSED)), t1, piece, etol);
        sp.Add(piece, face);
      }
    }
    if (!hosted)
      fail_op("an edge on none of the faces");
  }
  sp.Build();
  if (!sp.IsDone())
    fail_op("split along edges failed");
  // (A closed edge round a face it wraps, a sheet's touch loop: split as a hole, a face of no area. The general fuse
  // instead, the edges its tools: c2-surf-workshop-mutualtrim's Fillet 1.)
  auto no_area = [](const TopoDS_Shape& s) {
    for (TopExp_Explorer x(s, TopAbs_FACE); x.More(); x.Next())
    {
      GProp_GProps p;
      BRepGProp::SurfaceProperties(x.Current(), p);
      Bnd_Box box;
      BRepBndLib::Add(x.Current(), box);
      if (box.IsVoid() || std::abs(p.Mass()) <= 1e-6 * box.SquareExtent())
        return true;
    }
    return false;
  };
  if (no_area(sp.Shape()))
  {
    BRepAlgoAPI_Splitter gf;
    ShapeList            args, tools;
    args.Append(shape.shape);
    for (const TopoDS_Shape& x : edges.items)
      tools.Append(x);
    gf.SetArguments(args);
    gf.SetTools(tools);
    gf.SetFuzzyValue(tol);
    gf.SetNonDestructive(true);
    gf.Build();
    if (gf.IsDone() && !gf.HasErrors() && !no_area(gf.Shape()))
    {
      HHist hist = new BRepTools_History(args, gf);
      return make_result({shape.shape}, gf.Shape(), hist.get());
    }
  }
  HHist hist = new BRepTools_History(to_list({shape.shape}), sp);
  return make_result({shape.shape}, sp.Shape(), hist.get());
}

namespace {

// A tool edge on one of the shape's faces: the edge with its curve there (the tool's own, else a copy with its points'
// feet fitted) and where it meets the face's boundary (its parameters, the vertices there).
struct OnFace
{
  TopoDS_Edge                                   tool, edge;
  TopoDS_Face                                   face;
  std::vector<std::pair<double, TopoDS_Vertex>> cuts;
};

// The edge's curve on `face` from its own curve on it, else from its points' feet (from the middle out, each from the
// last: continuous across a seam) interpolated; the distance between the two within `tol` (as `dev`), else null.
occ::handle<Geom2d_Curve> curve_on(const TopoDS_Edge& e, const TopoDS_Face& face, double tol, double& dev, bool& own)
{
  double                          f, l;
  const occ::handle<Geom_Curve>   c3 = BRep_Tool::Curve(e, f, l);
  TopLoc_Location                 loc;
  const occ::handle<Geom_Surface> surf = BRep_Tool::Surface(face, loc);
  if (c3.IsNull() || !loc.IsIdentity())
    return nullptr;
  occ::handle<Geom2d_Curve> c2;
  {
    double                          p0, p1;
    const occ::handle<Geom2d_Curve> c = BRep_Tool::CurveOnSurface(e, face, p0, p1);
    own = !c.IsNull() && std::abs(p0 - f) <= 1e-9 * (l - f) && std::abs(p1 - l) <= 1e-9 * (l - f);
    if (own)
      c2 = c;
  }
  if (c2.IsNull())
  {
    // (Each sample's foot on its own, then whole periods added along a closed surface's direction to keep them
    // continuous: stepping from the middle's foot, on a seam, the next went round the other side.)
    const occ::handle<ShapeAnalysis_Surface> sas = new ShapeAnalysis_Surface(surf);
    const int                                n   = 64;
    NCollection_Array1<gp_Pnt2d>             uv(1, n + 1);
    NCollection_Array1<double>               ts(1, n + 1);
    double                                   u0, u1, v0, v1;
    surf->Bounds(u0, u1, v0, v1);
    const double pu = surf->IsUPeriodic() ? surf->UPeriod() : surf->IsUClosed() ? u1 - u0 : 0;
    const double pv = surf->IsVPeriodic() ? surf->VPeriod() : surf->IsVClosed() ? v1 - v0 : 0;
    for (int k = 0; k <= n; ++k)
    {
      ts(k + 1) = f + (l - f) * k / n;
      gp_Pnt2d q = sas->ValueOfUV(c3->Value(ts(k + 1)), tol);
      if (k > 0)
      {
        const gp_Pnt2d& was = uv(k);
        if (pu > 0)
          q.SetX(q.X() + pu * std::round((was.X() - q.X()) / pu));
        if (pv > 0)
          q.SetY(q.Y() + pv * std::round((was.Y() - q.Y()) / pv));
      }
      uv(k + 1) = q;
    }
    Geom2dAPI_Interpolate ip(new NCollection_HArray1<gp_Pnt2d>(uv), new NCollection_HArray1<double>(ts), false, 1e-12);
    ip.Perform();
    if (!ip.IsDone())
      return nullptr;
    c2 = ip.Curve();
  }
  dev = 0;
  for (int k = 0; k < 96; ++k)
  {
    const double   t = f + (l - f) * (k + 0.37) / 96;
    const gp_Pnt2d q = c2->Value(t);
    dev              = std::max(dev, surf->Value(q.X(), q.Y()).Distance(c3->Value(t)));
  }
  return dev <= 10 * tol ? c2 : nullptr;
}

// A curve's points from f to l, its chords within about `defl` of it (GCPnts' quasi-uniform deflection; ends included).
static std::vector<gp_Pnt> chord_points(const occ::handle<Geom_Curve>& c, double f, double l, double defl)
{
  std::vector<gp_Pnt>           out;
  GeomAdaptor_Curve             ad(c, f, l);
  GCPnts_QuasiUniformDeflection pts(ad, defl, f, l);
  if (pts.IsDone() && pts.NbPoints() >= 2)
    for (int k = 1; k <= pts.NbPoints(); ++k)
      out.push_back(pts.Value(k));
  else
    for (int k = 0; k <= 64; ++k)
      out.push_back(c->Value(f + (l - f) * k / 64));
  return out;
}

// A line or circle (under any trims): OCCT's extremum between two of them is analytic (Extrema_ExtElC).
static bool elementary(occ::handle<Geom_Curve> c)
{
  while (const auto t = occ::down_cast<Geom_TrimmedCurve>(c))
    c = t->BasisCurve();
  return !occ::down_cast<Geom_Line>(c).IsNull() || !occ::down_cast<Geom_Circle>(c).IsNull();
}

// The least distance between segments p0p1 and q0q1 (Ericson, Real-Time Collision Detection 5.1.9).
static double segment_distance(const gp_Pnt& p0, const gp_Pnt& p1, const gp_Pnt& q0, const gp_Pnt& q1)
{
  const gp_Vec d1(p0, p1), d2(q0, q1), r(q0, p0);
  const double a = d1.SquareMagnitude(), e = d2.SquareMagnitude(), f = d2.Dot(r);
  double       s = 0, t = 0;
  if (a <= 1e-300 && e <= 1e-300)
    return p0.Distance(q0);
  if (a <= 1e-300)
    t = std::clamp(f / e, 0.0, 1.0);
  else
  {
    const double c = d1.Dot(r);
    if (e <= 1e-300)
      s = std::clamp(-c / a, 0.0, 1.0);
    else
    {
      const double b = d1.Dot(d2), den = a * e - b * b;
      s = den > 1e-300 ? std::clamp((b * f - c * e) / den, 0.0, 1.0) : 0.0;
      t = (b * s + f) / e;
      if (t < 0)
        t = 0, s = std::clamp(-c / a, 0.0, 1.0);
      else if (t > 1)
        t = 1, s = std::clamp((b - c) / a, 0.0, 1.0);
    }
  }
  return gp_Pnt(p0.XYZ() + s * d1.XYZ()).Distance(gp_Pnt(q0.XYZ() + t * d2.XYZ()));
}

// The least distance between two polylines.
static double polyline_distance(const std::vector<gp_Pnt>& p, const std::vector<gp_Pnt>& q)
{
  double best = RealLast();
  for (size_t i = 0; i + 1 < p.size(); ++i)
    for (size_t k = 0; k + 1 < q.size(); ++k)
      best = std::min(best, segment_distance(p[i], p[i + 1], q[k], q[k + 1]));
  return best;
}

// One shape's faces split by edges lying on them (each on one face; c2-hunting-knife's Split 4: four rings round its
// handle, each closed on its face's seam): each edge cut where it meets its face's boundary, the boundary edges cut
// there, and each face touched made again from its edges by OCCT's BuilderFace, as OCCT's splitter does after finding
// the same (its edge / face tests projected points onto the handle's B-spline face: 2.1 s). False where an edge lies on
// no face, crosses another, ends inside its face, or the result loses area or isn't valid.
bool split_by_edges_on_faces(const TopoDS_Shape& shape, const std::vector<TopoDS_Shape>& tools, double tol, TopoDS_Shape& out, HHist& hist)
{
  // (Why it declined, with NOSHAPE_SPLIT_DEBUG.)
  auto no = [](int line) {
    if (std::getenv("NOSHAPE_SPLIT_DEBUG") != nullptr)
      std::fprintf(stderr, "split by edges declined at boolean.cpp:%d\n", line);
    return false;
  };
  if (shape.ShapeType() != TopAbs_SOLID)
    return no(__LINE__);
  ShapeIMap faces;
  TopExp::MapShapes(shape, TopAbs_FACE, faces);
  std::vector<Bnd_Box> boxes((size_t)faces.Extent() + 1);
  for (int j = 1; j <= faces.Extent(); ++j)
  {
    BRepBndLib::Add(faces(j), boxes[(size_t)j]);
    boxes[(size_t)j].Enlarge(tol);
  }
  BRep_Builder                   b;
  std::vector<OnFace>            on;
  std::vector<Bnd_Box>           tool_boxes;
  occ::handle<BRepTools_History> h = new BRepTools_History;
  NCollection_DataMap<TopoDS_Shape, TopoDS_Shape, TopTools_ShapeMapHasher> copies;
  auto copy_of = [&](const TopoDS_Vertex& v) {
    if (const TopoDS_Shape* c = copies.Seek(v))
      return TopoDS::Vertex(*c);
    TopoDS_Vertex c;
    b.MakeVertex(c, BRep_Tool::Pnt(v), BRep_Tool::Tolerance(v));
    copies.Bind(v, c);
    h->AddModified(v, c);
    return c;
  };
  for (const TopoDS_Shape& t : tools)
    for (TopExp_Explorer x(t, TopAbs_EDGE); x.More(); x.Next())
    {
      const TopoDS_Edge e = TopoDS::Edge(x.Current().Oriented(TopAbs_FORWARD));
      if (BRep_Tool::Degenerated(e))
        return no(__LINE__);
      double                        f, l;
      const occ::handle<Geom_Curve> c3 = BRep_Tool::Curve(e, f, l);
      if (c3.IsNull())
        return no(__LINE__);
      // Its face: the one it has a curve on (OCCT makes one up on any plane: the one it lies on), else the nearest to
      // its middle within `tol`.
      int                       at = 0;
      double                    dev = 0;
      bool                      own = false;
      occ::handle<Geom2d_Curve> c2;
      for (int j = 1; j <= faces.Extent() && at == 0; ++j)
      {
        double p0, p1;
        if (boxes[(size_t)j].IsOut(c3->Value(f)) || BRep_Tool::CurveOnSurface(e, TopoDS::Face(faces(j)), p0, p1).IsNull())
          continue;
        c2 = curve_on(e, TopoDS::Face(faces(j)), tol, dev, own);
        if (!c2.IsNull())
          at = j;
      }
      if (at == 0)
      {
        const gp_Pnt mid  = c3->Value(0.5 * (f + l));
        double       best = tol;
        for (int j = 1; j <= faces.Extent(); ++j)
        {
          if (boxes[(size_t)j].IsOut(mid))
            continue;
          BRepExtrema_DistShapeShape d(BRepBuilderAPI_MakeVertex(mid).Vertex(), faces(j));
          if (d.IsDone() && d.NbSolution() > 0 && d.Value() <= best)
            best = d.Value(), at = j;
        }
        if (at == 0)
          return no(__LINE__);
        c2 = curve_on(e, TopoDS::Face(faces(at)), tol, dev, own);
        if (c2.IsNull())
          return no(__LINE__);
      }
      OnFace o;
      o.tool = e;
      o.face = TopoDS::Face(faces(at));
      // (A copy, on copies of its vertices: OCCT's splitter gives the tools' edges and vertices Modified.)
      TopoDS_Vertex v0, v1;
      TopExp::Vertices(e, v0, v1);
      if (v0.IsNull() || v1.IsNull())
        return no(__LINE__);
      const TopoDS_Vertex w0 = copy_of(v0), w1 = copy_of(v1);
      if (own && dev <= BRep_Tool::Tolerance(e))
        BOPTools_AlgoTools::MakeSplitEdge(e, w0, f, w1, l, o.edge);
      else
      {
        // (Carrying its curve on its face.)
        const double etol = std::max({BRep_Tool::Tolerance(e), dev, 0.1 * tol});
        if (std::max(BRep_Tool::Pnt(v0).Distance(c3->Value(f)), BRep_Tool::Pnt(v1).Distance(c3->Value(l))) > etol)
          return no(__LINE__);
        b.MakeEdge(o.edge, c3, etol);
        b.Add(o.edge, w0.Oriented(TopAbs_FORWARD));
        b.Add(o.edge, w1.Oriented(TopAbs_REVERSED));
        b.Range(o.edge, f, l);
        b.UpdateEdge(o.edge, c2, o.face, etol);
        b.Range(o.edge, o.face, f, l);
      }
      Bnd_Box box;
      BRepBndLib::Add(o.edge, box);
      box.Enlarge(tol);
      tool_boxes.push_back(box);
      on.push_back(o);
    }
  if (on.empty())
    return no(__LINE__);
  // (No two cross or touch, at a vertex they share too: OCCT's splitter there.)
  for (size_t i = 0; i < on.size(); ++i)
    for (size_t k = i + 1; k < on.size(); ++k)
    {
      if (tool_boxes[i].IsOut(tool_boxes[k]))
        continue;
      double                        f1, l1, f2, l2;
      const occ::handle<Geom_Curve> a = BRep_Tool::Curve(on[i].edge, f1, l1), c = BRep_Tool::Curve(on[k].edge, f2, l2);
      // Other than lines and circles: ends within tol, or polylines farther apart than tol and their chords' sag,
      // decide before OCCT's global extremum, which never ends on some pairs (c2-config-parts-screws' Split 3).
      if (!elementary(a) || !elementary(c))
      {
        const gp_Pnt a0 = a->Value(f1), a1 = a->Value(l1), c0 = c->Value(f2), c1 = c->Value(l2);
        if (std::min({a0.Distance(c0), a0.Distance(c1), a1.Distance(c0), a1.Distance(c1)}) <= tol)
          return no(__LINE__);
        const double defl = std::max(tol, 1e-3 * std::sqrt(std::max(tool_boxes[i].SquareExtent(), tool_boxes[k].SquareExtent())));
        if (polyline_distance(chord_points(a, f1, l1, defl), chord_points(c, f2, l2, defl)) > tol + 4 * defl)
          continue;
      }
      GeomAPI_ExtremaCurveCurve ex(a, c, f1, l1, f2, l2);
      if (ex.Extrema().IsParallel())
        return no(__LINE__);
      for (int n = 1; n <= ex.NbExtrema(); ++n)
        if (ex.Distance(n) <= tol)
          return no(__LINE__);
    }
  // Where each meets its face's boundary: at its ends (on its own vertices) and across it (on new vertices).
  NCollection_DataMap<TopoDS_Shape, std::vector<std::pair<double, TopoDS_Vertex>>, TopTools_ShapeMapHasher> bcuts;
  std::vector<TopoDS_Vertex> made;
  auto vertex_at = [&](const gp_Pnt& p) {
    for (const TopoDS_Vertex& w : made)
      if (BRep_Tool::Pnt(w).Distance(p) <= BRep_Tool::Tolerance(w))
        return w;
    TopoDS_Vertex v;
    b.MakeVertex(v, p, tol);
    made.push_back(v);
    return v;
  };
  for (OnFace& o : on)
  {
    double                        f, l;
    const occ::handle<Geom_Curve> c3 = BRep_Tool::Curve(o.edge, f, l);
    TopoDS_Vertex                 v0, v1;
    TopExp::Vertices(o.edge, v0, v1);
    const Bnd_Box& tb = tool_boxes[(size_t)(&o - on.data())];
    ShapeIMap      bound;
    TopExp::MapShapes(o.face, TopAbs_EDGE, bound);
    bool ends_met[2] = {false, false};
    for (int k = 1; k <= bound.Extent(); ++k)
    {
      const TopoDS_Edge B = TopoDS::Edge(bound(k).Oriented(TopAbs_FORWARD));
      if (BRep_Tool::Degenerated(B))
        continue;
      Bnd_Box bb;
      BRepBndLib::Add(B, bb);
      if (bb.IsOut(tb))
        continue;
      double                        b0, b1;
      const occ::handle<Geom_Curve> cb = BRep_Tool::Curve(B, b0, b1);
      if (cb.IsNull())
        return no(__LINE__);
      TopoDS_Vertex w0, w1;
      TopExp::Vertices(B, w0, w1);
      std::vector<std::pair<double, TopoDS_Vertex>>& onb = bcuts.IsBound(B) ? bcuts.ChangeFind(B) : *bcuts.Bound(B, {});
      auto on_boundary = [&](double s, const TopoDS_Vertex& v) {
        // (At one of the boundary edge's own vertices: the same vertex, else no cut of it.)
        for (const TopoDS_Vertex& w : {w0, w1})
          if (!w.IsNull() && BRep_Tool::Pnt(w).Distance(BRep_Tool::Pnt(v)) <= BRep_Tool::Tolerance(w) + BRep_Tool::Tolerance(v))
            return w.IsSame(v);
        if (std::none_of(onb.begin(), onb.end(), [&](const auto& x) { return x.second.IsSame(v); }))
          onb.push_back({s, v});
        return true;
      };
      // Its ends on the boundary edge.
      ShapeAnalysis_Curve sac;
      for (int end = 0; end < 2; ++end)
      {
        const TopoDS_Vertex& v = end == 0 ? v0 : v1;
        gp_Pnt               proj;
        double               s;
        const double         d = sac.Project(cb, BRep_Tool::Pnt(v), tol, proj, s, b0, b1, true);
        if (d > BRep_Tool::Tolerance(v))
          continue;
        if (!on_boundary(s, v))
          return no(__LINE__);
        ends_met[end] = true;
      }
      // Across it.
      GeomAPI_ExtremaCurveCurve ex(c3, cb, f, l, b0, b1);
      if (ex.Extrema().IsParallel())
        return no(__LINE__);
      for (int n = 1; n <= ex.NbExtrema(); ++n)
      {
        if (ex.Distance(n) > tol)
          continue;
        double u, s;
        ex.Parameters(n, u, s);
        gp_Pnt pu, ps;
        ex.Points(n, pu, ps);
        if (pu.Distance(BRep_Tool::Pnt(v0)) <= BRep_Tool::Tolerance(v0) || pu.Distance(BRep_Tool::Pnt(v1)) <= BRep_Tool::Tolerance(v1))
          continue;
        TopoDS_Vertex v;
        for (const TopoDS_Vertex& w : {w0, w1})
          if (v.IsNull() && !w.IsNull() && BRep_Tool::Pnt(w).Distance(pu) <= BRep_Tool::Tolerance(w))
            v = w;
        if (v.IsNull())
        {
          // (A new vertex: Generated by the two edges, as OCCT's history has their crossings.)
          v = vertex_at(ps);
          h->AddGenerated(o.tool, v);
          h->AddGenerated(B, v);
        }
        if (!on_boundary(s, v))
          return no(__LINE__);
        o.cuts.push_back({u, v});
      }
    }
    // (An open edge ends on its face's boundary at both ends; a closed one anywhere.)
    if (!v0.IsSame(v1) && !(ends_met[0] && ends_met[1]))
      return no(__LINE__);
  }
  // The boundary edges cut, each piece with all its curves (on each face it bounds).
  NCollection_DataMap<TopoDS_Shape, NCollection_List<TopoDS_Shape>, TopTools_ShapeMapHasher> images;
  ShapeIMap redo;
  for (const OnFace& o : on)
    redo.Add(o.face);
  ShapeAncMap edge_faces;
  TopExp::MapShapesAndAncestors(shape, TopAbs_EDGE, TopAbs_FACE, edge_faces);
  for (NCollection_DataMap<TopoDS_Shape, std::vector<std::pair<double, TopoDS_Vertex>>, TopTools_ShapeMapHasher>::Iterator it(bcuts); it.More(); it.Next())
  {
    std::vector<std::pair<double, TopoDS_Vertex>> cs = it.Value();
    if (cs.empty())
      continue;
    const TopoDS_Edge B = TopoDS::Edge(it.Key());
    double            b0, b1;
    BRep_Tool::Range(B, b0, b1);
    TopoDS_Vertex w0, w1;
    TopExp::Vertices(B, w0, w1);
    std::sort(cs.begin(), cs.end(), [](const auto& x, const auto& y) { return x.first < y.first; });
    cs.insert(cs.begin(), {b0, w0});
    cs.push_back({b1, w1});
    NCollection_List<TopoDS_Shape>& pieces = *images.Bound(B, {});
    for (size_t k = 0; k + 1 < cs.size(); ++k)
    {
      if (!(cs[k + 1].first - cs[k].first > 1e-9 * (b1 - b0)))
        return no(__LINE__);
      TopoDS_Edge piece;
      BOPTools_AlgoTools::MakeSplitEdge(B, cs[k].second, cs[k].first, cs[k + 1].second, cs[k + 1].first, piece);
      pieces.Append(piece);
      h->AddModified(B, piece);
    }
    if (const NCollection_List<TopoDS_Shape>* fs = edge_faces.Seek(B))
      for (NCollection_List<TopoDS_Shape>::Iterator f(*fs); f.More(); f.Next())
        redo.Add(f.Value());
  }
  // The tool edges cut where they cross.
  std::vector<std::pair<TopoDS_Face, TopoDS_Edge>> inside;
  for (OnFace& o : on)
  {
    if (o.cuts.empty())
    {
      inside.push_back({o.face, o.edge});
      h->AddModified(o.tool, o.edge);
      continue;
    }
    double f, l;
    BRep_Tool::Range(o.edge, f, l);
    TopoDS_Vertex v0, v1;
    TopExp::Vertices(o.edge, v0, v1);
    std::sort(o.cuts.begin(), o.cuts.end(), [](const auto& x, const auto& y) { return x.first < y.first; });
    o.cuts.insert(o.cuts.begin(), {f, v0});
    o.cuts.push_back({l, v1});
    for (size_t k = 0; k + 1 < o.cuts.size(); ++k)
    {
      if (!(o.cuts[k + 1].first - o.cuts[k].first > 1e-9 * (l - f)))
        return no(__LINE__);
      TopoDS_Edge piece;
      BOPTools_AlgoTools::MakeSplitEdge(o.edge, o.cuts[k].second, o.cuts[k].first, o.cuts[k + 1].second, o.cuts[k + 1].first, piece);
      inside.push_back({o.face, piece});
      h->AddModified(o.tool, piece);
    }
  }
  // Each face touched made again from its edges (as OCCT's BuildSplitFaces gives them).
  const occ::handle<IntTools_Context>                                                     ctx = new IntTools_Context;
  NCollection_DataMap<TopoDS_Shape, NCollection_List<TopoDS_Shape>, TopTools_ShapeMapHasher> made_faces;
  for (int i = 1; i <= redo.Extent(); ++i)
  {
    const TopoDS_Face              F  = TopoDS::Face(redo(i));
    const TopoDS_Face              FF = TopoDS::Face(F.Oriented(TopAbs_FORWARD));
    NCollection_List<TopoDS_Shape>                         es;
    NCollection_Map<TopoDS_Shape, TopTools_ShapeMapHasher> fence;
    for (TopExp_Explorer x(FF, TopAbs_EDGE); x.More(); x.Next())
    {
      const TopoDS_Edge&       E   = TopoDS::Edge(x.Current());
      const TopAbs_Orientation ori = E.Orientation();
      const NCollection_List<TopoDS_Shape>* im = images.Seek(E);
      NCollection_List<TopoDS_Shape>        one;
      if (im == nullptr)
        one.Append(E);
      const bool closed = BRep_Tool::IsClosed(E, FF) && !BRep_Tool::Degenerated(E);
      for (NCollection_List<TopoDS_Shape>::Iterator p(im != nullptr ? *im : one); p.More(); p.Next())
      {
        TopoDS_Shape s = p.Value();
        if (ori == TopAbs_INTERNAL || ori == TopAbs_EXTERNAL || (closed && im != nullptr))
        {
          if (closed && !fence.Add(s))
            continue;
          es.Append(s.Oriented(TopAbs_FORWARD));
          es.Append(s.Oriented(TopAbs_REVERSED));
          continue;
        }
        es.Append(s.Oriented(ori));
      }
    }
    for (const auto& [face, e] : inside)
      if (face.IsSame(F))
      {
        // (Its curve on the face moved by whole periods into the face's own: a fitted ring's continuous across the
        // seam, its piece past the seam a turn out.)
        double                          t0, t1;
        const occ::handle<Geom2d_Curve> c2 = BRep_Tool::CurveOnSurface(e, FF, t0, t1);
        if (c2.IsNull())
          return no(__LINE__);
        occ::handle<Geom2d_Curve> moved;
        BOPTools_AlgoTools2D::AdjustPCurveOnFace(FF, t0, t1, c2, moved, ctx);
        if (!moved.IsNull() && moved != c2)
        {
          b.UpdateEdge(e, moved, FF, BRep_Tool::Tolerance(e));
          b.Range(e, FF, t0, t1);
        }
        es.Append(e.Oriented(TopAbs_FORWARD));
        es.Append(e.Oriented(TopAbs_REVERSED));
      }
    BOPAlgo_BuilderFace bf;
    bf.SetFace(F);
    bf.SetShapes(es);
    bf.SetContext(ctx);
    bf.Perform();
    if (bf.HasErrors() || bf.Areas().IsEmpty())
      return no(__LINE__);
    // (Their areas in the face's parameters adding up to its, none a sliver.)
    NCollection_List<TopoDS_Shape>& to     = *made_faces.Bound(F, {});
    const double                    before = uv_area(FF);
    double                          after  = 0;
    for (NCollection_List<TopoDS_Shape>::Iterator x(bf.Areas()); x.More(); x.Next())
    {
      TopoDS_Shape nf = x.Value();
      if (F.Orientation() == TopAbs_REVERSED)
        nf.Orientation(TopAbs_REVERSED);
      const double a = uv_area(TopoDS::Face(x.Value().Oriented(TopAbs_FORWARD)));
      if (!(a > 1e-9 * std::abs(before)))
        return no(__LINE__);
      after += a;
      to.Append(nf);
      h->AddModified(F, nf);
    }
    if (std::getenv("NOSHAPE_SPLIT_DEBUG") != nullptr)
      std::fprintf(stderr, "split by edges: face %d in %d, area in its parameters %.12g -> %.12g\n", i, bf.Areas().Extent(), before, after);
    if (!(before > 0) || std::abs(after - before) > 1e-9 * before)
      return no(__LINE__);
  }
  // The solid again, its shells' faces those made where they were made again. (The iterators hand the faces out
  // turned by their shell's and the solid's orientations: the new shells and solid stay forward. A revolve's shell
  // is reversed in its solid: given its orientation again, the solid came out inside out.)
  TopoDS_Solid so;
  b.MakeSolid(so);
  for (TopoDS_Iterator s(shape); s.More(); s.Next())
  {
    if (s.Value().ShapeType() != TopAbs_SHELL)
      return no(__LINE__);
    TopoDS_Shell sh;
    b.MakeShell(sh);
    for (TopoDS_Iterator f(s.Value()); f.More(); f.Next())
    {
      const NCollection_List<TopoDS_Shape>* im = made_faces.Seek(f.Value());
      if (im == nullptr)
      {
        b.Add(sh, f.Value());
        continue;
      }
      for (NCollection_List<TopoDS_Shape>::Iterator x(*im); x.More(); x.Next())
        b.Add(sh, x.Value());
    }
    sh.Closed(BRep_Tool::IsClosed(sh));
    b.Add(so, sh);
  }
  if (!BRepCheck_Analyzer(so).IsValid())
    return no(__LINE__);
  TopoDS_Compound c;
  b.MakeCompound(c);
  b.Add(c, so);
  h->AddModified(shape, so);
  out  = c;
  hist = h;
  return true;
}
} // namespace

namespace
{
// A split's new edges whose 2D curves on a periodic face lie whole periods off their neighbours' ends (a thread's
// crest band, many turns long in u, cut at its end: the cut's curve 11 turns away on one build, not on another),
// moved back onto them; kept only where the result checks valid then.
TopoDS_Shape with_shifted_curves_back(const TopoDS_Shape& res, const std::vector<TopoDS_Shape>& inputs)
{
  ShapeIMap old;
  for (const TopoDS_Shape& x : inputs)
    TopExp::MapShapes(x, TopAbs_EDGE, old);
  struct Moved
  {
    TopoDS_Edge             e;
    TopoDS_Face             f;
    Handle(Geom2d_Curve)    was;
  };
  std::vector<Moved> moved;
  BRep_Builder       bb;
  for (TopExp_Explorer fe(res, TopAbs_FACE); fe.More(); fe.Next())
  {
    const TopoDS_Face          f   = TopoDS::Face(fe.Current());
    const Handle(Geom_Surface) srf = BRep_Tool::Surface(f);
    if (srf.IsNull() || !srf->IsUPeriodic())
      continue;
    const double period = srf->UPeriod();
    for (TopExp_Explorer we(f, TopAbs_WIRE); we.More(); we.Next())
    {
      std::vector<TopoDS_Edge> es;
      std::vector<gp_Pnt2d>    a, b;
      for (BRepTools_WireExplorer w(TopoDS::Wire(we.Current()), f); w.More(); w.Next())
      {
        gp_Pnt2d p0, p1;
        BRep_Tool::UVPoints(w.Current(), f, p0, p1);
        if (w.Current().Orientation() == TopAbs_REVERSED)
          std::swap(p0, p1);
        es.push_back(w.Current());
        a.push_back(p0);
        b.push_back(p1);
      }
      const size_t n = es.size();
      if (n < 3)
        continue;
      for (size_t i = 0; i < n; ++i)
      {
        const TopoDS_Edge& e = es[i];
        if (old.Contains(e) || BRep_Tool::IsClosed(e, f))
          continue;
        const gp_Pnt2d& before = b[(i + n - 1) % n];
        const gp_Pnt2d& after  = a[(i + 1) % n];
        const double    k      = std::round((before.X() - a[i].X()) / period);
        if (k == 0 || std::round((after.X() - b[i].X()) / period) != k)
          continue;
        const gp_Vec2d by(k * period, 0);
        if (a[i].Translated(by).Distance(before) > 1e-6 || b[i].Translated(by).Distance(after) > 1e-6)
          continue;
        double                     t0, t1;
        const Handle(Geom2d_Curve) pc = BRep_Tool::CurveOnSurface(e, f, t0, t1);
        if (pc.IsNull())
          continue;
        moved.push_back({e, f, pc});
        bb.UpdateEdge(e, Handle(Geom2d_Curve)::DownCast(pc->Translated(by)), f, BRep_Tool::Tolerance(e));
        a[i].Translate(by);
        b[i].Translate(by);
      }
    }
  }
  if (moved.empty() || BRepCheck_Analyzer(res).IsValid())
    return res;
  for (auto it = moved.rbegin(); it != moved.rend(); ++it)
    bb.UpdateEdge(it->e, it->was, it->f, BRep_Tool::Tolerance(it->e));
  return res;
}
} // namespace

// A split's solids with those that came out inside out turned round, where the pieces then make up the parts split;
// else the split fails (a piece whose faces point in is a hollow or half a part: SOLID-NEGATIVE-VOLUME).
static TopoDS_Shape pieces_right_way_out(const TopoDS_Shape& res, const std::vector<TopoDS_Shape>& parts)
{
  // (Exactly: plain Gauss is 3 % off on a face of 390 x 256 poles.)
  auto volume = [](const TopoDS_Shape& s) {
    std::vector<TopoDS_Shape> faces;
    for (TopExp_Explorer x(s, TopAbs_FACE); x.More(); x.Next())
      if (x.Current().Orientation() == TopAbs_FORWARD || x.Current().Orientation() == TopAbs_REVERSED)
        faces.push_back(x.Current());
    return faces_volume_precise(faces, gp_XYZ());
  };
  ShapeIMap pieces;
  TopExp::MapShapes(res, TopAbs_SOLID, pieces);
  if (pieces.IsEmpty() || !all_solids(parts))
    return res;
  ShapeIMap turned;
  double   sum = 0, whole = 0;
  for (int i = 1; i <= pieces.Extent(); ++i)
    if (solid_inside_out(pieces(i)))
      turned.Add(pieces(i));
  if (turned.IsEmpty())
    return res;
  for (int i = 1; i <= pieces.Extent(); ++i)
    sum += std::abs(volume(pieces(i)));
  for (const TopoDS_Shape& p : parts)
    whole += std::abs(volume(p));
  if (std::abs(sum - whole) > 1e-3 * whole)
    fail_op("split failed: a piece came out inside out");
  auto again = [&](const auto& self, const TopoDS_Shape& s) -> TopoDS_Shape {
    if (s.ShapeType() != TopAbs_COMPOUND)
      return turned.Contains(s) ? s.Reversed() : s;
    TopoDS_Compound c;
    BRep_Builder    bb;
    bb.MakeCompound(c);
    for (TopoDS_Iterator it(s); it.More(); it.Next())
      bb.Add(c, self(self, it.Value()));
    return c;
  };
  return again(again, res);
}

OpOut op_split(const OcShapeList& args, const OcShapeList& tools, const BoolOpts& opts)
{
  if (args.items.empty())
    fail_invalid("split needs at least one argument");
  if (tools.items.empty())
    fail_invalid("split needs at least one tool");
  check_all(args.items, "split argument");
  check_all(tools.items, "split tool");
  if (std::getenv("NOSHAPE_DUMP_OPS") != nullptr)
  {
    std::ostringstream p;
    p.precision(17);
    p << "split args " << args.items.size() << " tools " << tools.items.size() << " fuzzy " << opts.fuzzy << " unify " << (int)opts.unify;
    dump_op("split", compound_of(concat(args.items, tools.items)), {}, p.str());
  }
  MeshFacets                facets;
  std::vector<TopoDS_Shape> a, t;
  for (const TopoDS_Shape& x : args.items)
    a.push_back(facet_mesh(x, facets));
  for (const TopoDS_Shape& x : tools.items)
    t.push_back(facet_mesh(x, facets));
  // A solid split by one planar face across it: noshape's Boolean (cf-fix-pcb's 328-face board: OCCT's 470 ms).
  if (a.size() == 1 && t.size() == 1 && facets.source.empty() && opts.fuzzy <= 0 && std::getenv("NOSHAPE_SPLIT_OCCT") == nullptr)
  {
    TopoDS_Shape out;
    HHist        h;
    bool         done = false;
    {
      const KernelTimer timer("split.ours");
      done = split_by_plane_ours(a[0], t[0], out, h);
    }
    if (done)
    {
      if (opts.unify)
      {
        const KernelTimer timer("split.ours.unify");
        out = unify(out, h);
      }
      const KernelTimer timer("split.ours.result");
      return make_result(concat(args.items, tools.items), with_shifted_curves_back(out, concat(args.items, tools.items)), h.get());
    }
  }
  // One shape split by edges drawn on its faces (sections: c2-hunting-knife's Split 4, four rings round its handle
  // across its faces, OCCT's splitter 2.2 s): each cut where it crosses the shape's edges, its pieces split onto the
  // faces they lie on (op_split_on); OCCT's splitter where that fails.
  bool only_edges = a.size() == 1 && facets.source.empty() && opts.fuzzy <= 0 && std::getenv("NOSHAPE_SPLIT_OCCT") == nullptr;
  double edge_tol = Precision::Confusion();
  for (const TopoDS_Shape& x : t)
  {
    TopExp_Explorer f(x, TopAbs_FACE), v(x, TopAbs_VERTEX, TopAbs_EDGE);
    only_edges = only_edges && !f.More() && !v.More() && TopExp_Explorer(x, TopAbs_EDGE).More();
    for (TopExp_Explorer e(x, TopAbs_EDGE); e.More(); e.Next())
      edge_tol = std::max(edge_tol, BRep_Tool::Tolerance(TopoDS::Edge(e.Current())));
  }
  if (only_edges)
  {
    const KernelTimer timer("split.on_edges");
    TopoDS_Shape      out;
    HHist             h;
    bool              done = false;
    try
    {
      done = split_by_edges_on_faces(a[0], t, edge_tol, out, h);
    }
    catch (const Standard_Failure&)
    {
      done = false;
    }
    if (done)
      return make_result(concat(args.items, tools.items), with_shifted_curves_back(out, concat(args.items, tools.items)), h.get());
  }
  std::unique_ptr<BRepAlgoAPI_Splitter> sp;
  auto split = [&]() {
    sp = std::make_unique<BRepAlgoAPI_Splitter>();
    sp->SetArguments(to_list(a));
    sp->SetTools(to_list(t));
    apply_opts(*sp, opts);
    build_cancellable(*sp);
    if (sp->HasErrors() || !sp->IsDone())
      fail_op("split failed: " + algo_errors(*sp));
  };
  split();
  auto inside_out = [](const TopoDS_Shape& s) {
    ShapeIMap solids;
    TopExp::MapShapes(s, TopAbs_SOLID, solids);
    for (int i = 1; i <= solids.Extent(); ++i)
      if (solid_inside_out(solids(i)))
        return true;
    return false;
  };
  // (A part inside out itself isn't cut at all, the wall left loose inside it: split again turned round.)
  if (inside_out(sp->Shape()))
  {
    bool turned = false;
    for (TopoDS_Shape& x : a)
      if (x.ShapeType() == TopAbs_SOLID && solid_inside_out(x))
        x.Reverse(), turned = true;
    if (turned)
      split();
  }
  HHist        hist = new BRepTools_History(to_list(concat(a, t)), *sp);
  TopoDS_Shape res  = pieces_right_way_out(sp->Shape(), a);
  if (opts.unify)
    res = unify(res, hist);
  res = remesh_facets(res, facets, hist);
  return make_result(concat(args.items, tools.items), with_shifted_curves_back(res, concat(args.items, tools.items)), hist.get());
}

namespace
{
thread_local const char* t_unify_path = "";
} // namespace

rust::String last_unify_path() { return rust::String(t_unify_path); }

OpOut op_unify_precise(const OcShape& s)
{
  struct Flag
  {
    Flag() { t_precise_cylinder_merge = true; }
    ~Flag() { t_precise_cylinder_merge = false; }
    Flag(const Flag&)            = delete;
    Flag& operator=(const Flag&) = delete;
  } flag;
  return op_unify(s);
}

OpOut op_unify_whole(const OcShape& s)
{
  require_non_null(s.shape, "shape");
  HHist        hist;
  TopoDS_Shape res = unify(s.shape, hist);
  return make_result({s.shape}, res, hist.get());
}

// The kernel's unify of a whole shape (op_unify's), for the kernel's own operations.
TopoDS_Shape rim_chain_seams_joined(const TopoDS_Shape& s, HHist& hist)
{
  TopoDS_Shape moved;
  {
    const KernelTimer timer("seams.rim_chain");
    moved = rim_chain_seams(s, hist);
  }
  const KernelTimer timer("seams.join");
  return moved.IsSame(s) ? s : join_loop_pieces(moved, hist);
}

bool fuse_tree_scaled(const std::vector<TopoDS_Shape>& all, bool parallel, TopoDS_Shape& out, HHist& hist)
{
  BoolOpts opts{};
  opts.parallel = parallel;
  std::vector<TopoDS_Shape>     in = all;
  std::unique_ptr<ScaledInputs> sc;
  if (working_scale() != 1.0 && std::getenv("NOSHAPE_BOOL_NO_SCALE") == nullptr)
  {
    sc = std::make_unique<ScaledInputs>(working_scale());
    for (TopoDS_Shape& x : in)
      x = sc->scale(x);
  }
  if (!fuse_tree(in, opts, out, hist))
    return false;
  if (sc)
  {
    out        = sc->unscale(out, hist);
    HHist whole = sc->hist;
    whole->Merge(hist);
    hist = whole;
  }
  return true;
}

TopoDS_Shape unify_shape(const TopoDS_Shape& s, HHist& hist)
{
  return unify(s, hist);
}

// Only the pieces of loops joined (join_loop_pieces: where a seam or a blend left a vertex between two pieces of one
// curve), nothing unified; none in a studio saved before (legacy topology).
OpOut op_join_edges(const OcShape& s)
{
  require_non_null(s.shape, "shape");
  struct Flag
  {
    Flag() { t_join_ellipses = true; }
    ~Flag() { t_join_ellipses = false; }
    Flag(const Flag&)            = delete;
    Flag& operator=(const Flag&) = delete;
  } flag;
  HHist              hist;
  const TopoDS_Shape res = legacy_topology() ? s.shape : join_loop_pieces(s.shape, hist);
  return make_result({s.shape}, res, hist.get());
}

// `s` with the pieces of one curve joined where nothing else meets them (op_join_edges'), those `before` has split there
// already left as they are (a Shell's: Parasolid's edge is one).
TopoDS_Shape new_pieces_joined(const TopoDS_Shape& s, const TopoDS_Shape& before, HHist& hist)
{
  if (legacy_topology())
    return s;
  std::vector<gp_Pnt> split;
  ShapeAncMap         ve;
  TopExp::MapShapesAndUniqueAncestors(before, TopAbs_VERTEX, TopAbs_EDGE, ve);
  for (int i = 1; i <= ve.Extent(); ++i)
    if (ve(i).Extent() == 2)
      split.push_back(BRep_Tool::Pnt(TopoDS::Vertex(ve.FindKey(i))));
  // (Nor two ellipses or hyperbolas a hair apart: they stay two.)
  const auto apart = [](const TopoDS_Edge& a, const TopoDS_Edge& b) {
    const BRepAdaptor_Curve ca(a), cb(b);
    if (ca.GetType() != cb.GetType() || (ca.GetType() != GeomAbs_Ellipse && ca.GetType() != GeomAbs_Hyperbola))
      return false;
    const auto off = [](const auto& x, const auto& y) {
      const double hair = 1e-6 * x.MajorRadius();
      return x.Location().Distance(y.Location()) > hair || std::abs(x.MajorRadius() - y.MajorRadius()) > hair || std::abs(x.MinorRadius() - y.MinorRadius()) > hair ||
             !x.Axis().Direction().IsParallel(y.Axis().Direction(), 1e-6) || !x.XAxis().Direction().IsParallel(y.XAxis().Direction(), 1e-6);
    };
    return ca.GetType() == GeomAbs_Ellipse ? off(ca.Ellipse(), cb.Ellipse()) : off(ca.Hyperbola(), cb.Hyperbola());
  };
  ShapeAncMap now;
  ShapeIMap   keep;
  TopExp::MapShapesAndUniqueAncestors(s, TopAbs_VERTEX, TopAbs_EDGE, now);
  for (int i = 1; i <= now.Extent(); ++i)
  {
    if (now(i).Extent() != 2)
      continue;
    const TopoDS_Vertex v = TopoDS::Vertex(now.FindKey(i));
    const TopoDS_Edge   a = TopoDS::Edge(now(i).First()), b = TopoDS::Edge(now(i).Last());
    if (BRep_Tool::Degenerated(a) || BRep_Tool::Degenerated(b) || apart(a, b) ||
        std::any_of(split.begin(), split.end(), [&, p = BRep_Tool::Pnt(v)](const gp_Pnt& q) { return p.Distance(q) <= 1e-6 + BRep_Tool::Tolerance(v); }))
      keep.Add(v);
  }
  struct Scope
  {
    const ShapeIMap* was = t_unify_keep;
    explicit Scope(const ShapeIMap* k) { t_join_ellipses = t_join_exact = true, t_unify_keep = k; }
    ~Scope() { t_join_ellipses = t_join_exact = false, t_unify_keep = was; }
    Scope(const Scope&)            = delete;
    Scope& operator=(const Scope&) = delete;
  } scope(&keep);
  return join_loop_pieces(s, hist);
}

OpOut op_unify_edges(const OcShape& s)
{
  require_non_null(s.shape, "shape");
  ShapeUpgrade_UnifySameDomain u(s.shape, true, false, false);
  keep_marked_edges(u, s.shape);
  u.Build();
  carry_kept_marks(s.shape, u);
  fail_if_cancelled();
  if (!BRepCheck_Analyzer(u.Shape()).IsValid())
    return make_result({s.shape}, s.shape, nullptr);
  HHist hist = new BRepTools_History();
  if (!u.History().IsNull())
    hist->Merge(u.History());
  return make_result({s.shape}, u.Shape(), hist.get());
}

// Faces narrower than `width` (two edges between the same vertices at most `width` apart) removed, their edges merged
// (ShapeFix_FixSmallFace); unchanged when the result isn't one valid shape.
OpOut op_remove_strip_faces(const OcShape& s, double width)
{
  require_non_null(s.shape, "shape");
  ShapeFix_FixSmallFace fx;
  fx.Init(s.shape);
  fx.SetPrecision(width);
  fx.SetMaxTolerance(width * 10);
  fx.Perform();
  const TopoDS_Shape r = fx.FixShape();
  fail_if_cancelled();
  if (r.IsNull() || !BRepCheck_Analyzer(r).IsValid())
    return make_result({s.shape}, s.shape, nullptr);
  HHist hist = new BRepTools_History();
  if (!fx.Context().IsNull() && !fx.Context()->History().IsNull())
    hist->Merge(fx.Context()->History());
  return make_result({s.shape}, r, hist.get());
}

// Edges shorter than `len` whose middle is within `len` of one of `pts` collapsed into one vertex at their middle, its
// tolerance reaching both old ends, as Parasolid leaves a blend's sliver end (c2-hunting-knife's Chamfer 1: a strip
// 0.011 mm wide where the chamfer meets the slope ends in one vertex, live 2462's JZQ). Edges between two faces;
// unchanged when the result isn't valid.
// Edge `e` (forward, its faces `faces`) rebuilt on curve `g`, which it lies on within `tol`: g's range between e's
// vertices, along e, the vertices widened to reach g's ends, pcurves made again; recorded in `rs`.
bool edge_on_curve(const TopoDS_Edge& e, occ::handle<Geom_Curve> g, const ShapeList& faces, const occ::handle<BRepTools_ReShape>& rs, double tol)
{
  BRep_Builder            B;
  const BRepAdaptor_Curve c(e);
  TopoDS_Vertex v0, v1;
  TopExp::Vertices(e, v0, v1);
  GeomAPI_ProjectPointOnCurve p0(BRep_Tool::Pnt(v0), g), p1(BRep_Tool::Pnt(v1), g);
  if (p0.NbPoints() == 0 || p1.NbPoints() == 0)
    return false;
  double a = p0.LowerDistanceParameter(), b = p1.LowerDistanceParameter();
  // Along the old curve, compared at its middle (a degree-elevated rational arc's ends may have no tangent: the Shell's
  // exact quarter circles, tickets/cli-fillet-hang's Fillet 2, came out the long way round).
  const double              mid = 0.5 * (c.FirstParameter() + c.LastParameter());
  GeomAPI_ProjectPointOnCurve pm(c.Value(mid), g);
  if (pm.NbPoints() == 0)
    return false;
  gp_Pnt q;
  gp_Vec d, d_old;
  g->D1(pm.LowerDistanceParameter(), q, d);
  c.D1(mid, q, d_old);
  if (d.Dot(d_old) < 0)
  {
    a = g->ReversedParameter(a);
    b = g->ReversedParameter(b);
    g = g->Reversed();
  }
  if (b <= a && !g->IsPeriodic())
    return false;
  while (b <= a)
    b += g->Period();
  const double gap = std::max(BRep_Tool::Pnt(v0).Distance(g->Value(a)), BRep_Tool::Pnt(v1).Distance(g->Value(b)));
  const double te  = std::max(BRep_Tool::Tolerance(e), 1.5 * gap);
  TopoDS_Edge  ne;
  B.MakeEdge(ne, g, te);
  // The vertices widened to reach the new curve's ends.
  auto vertex = [&](const TopoDS_Vertex& v) {
    const TopoDS_Shape fv = v.Oriented(TopAbs_FORWARD);
    if (rs->IsRecorded(fv))
      return TopoDS::Vertex(rs->Value(fv));
    if (BRep_Tool::Tolerance(v) >= te)
      return v;
    TopoDS_Vertex nv;
    B.MakeVertex(nv, BRep_Tool::Pnt(v), te);
    rs->Replace(fv, nv);
    return nv;
  };
  B.Add(ne, vertex(v0).Oriented(TopAbs_FORWARD));
  B.Add(ne, vertex(v1).Oriented(TopAbs_REVERSED));
  B.Range(ne, a, b);
  ShapeFix_Edge fix;
  ShapeIMap     done;
  for (const TopoDS_Shape& f : faces)
  {
    const TopoDS_Face& F = TopoDS::Face(f);
    const int seen = done.Extent();
    if (done.Add(F) <= seen)
      continue;
    // (A seam gets both its pcurves: a thickened cylinder's offset side, c2-surfaces-lofts-projected's Thicken 1.)
    fix.FixAddPCurve(ne, F, BRep_Tool::IsClosed(e, F), tol);
    // (On a periodic surface the new pcurve in the old one's period, else the face's wire breaks there.)
    double                    of = 0, ol = 0, nf = 0, nl = 0;
    occ::handle<Geom2d_Curve> oc = BRep_Tool::CurveOnSurface(e, F, of, ol), nc = BRep_Tool::CurveOnSurface(ne, F, nf, nl);
    if (oc.IsNull() || nc.IsNull())
      continue;
    const BRepAdaptor_Surface S(F, false);
    // A seam's two pcurves each in its old one's period (else the face's wire doesn't close).
    auto period_shift = [&](const occ::handle<Geom2d_Curve>& o, double o0, const occ::handle<Geom2d_Curve>& n, double n0) {
      const gp_Vec2d off(o->Value(o0).XY() - n->Value(n0).XY());
      return gp_Vec2d(S.IsUPeriodic() ? std::round(off.X() / S.UPeriod()) * S.UPeriod() : 0.0, S.IsVPeriodic() ? std::round(off.Y() / S.VPeriod()) * S.VPeriod() : 0.0);
    };
    if (BRep_Tool::IsClosed(e, F))
    {
      double                    of2 = 0, ol2 = 0, nf2 = 0, nl2 = 0;
      const TopoDS_Edge         er = TopoDS::Edge(e.Reversed()), nr = TopoDS::Edge(ne.Reversed());
      occ::handle<Geom2d_Curve> oc2 = BRep_Tool::CurveOnSurface(er, F, of2, ol2), nc2 = BRep_Tool::CurveOnSurface(nr, F, nf2, nl2);
      if (oc2.IsNull() || nc2.IsNull() || !BRep_Tool::IsClosed(ne, F))
        continue;
      // (Matched by where they lie, the old forward one perhaps the new reversed one.)
      const bool swap = oc->Value(of).Distance(nc2->Value(nf2)) + oc2->Value(of2).Distance(nc->Value(nf)) < oc->Value(of).Distance(nc->Value(nf)) + oc2->Value(of2).Distance(nc2->Value(nf2)) - 1e-9;
      const occ::handle<Geom2d_Curve> a1 = swap ? nc2 : nc, a2 = swap ? nc : nc2;
      const double                    s1 = swap ? nf2 : nf, s2 = swap ? nf : nf2;
      const occ::handle<Geom2d_Curve> m1 = occ::down_cast<Geom2d_Curve>(a1->Translated(period_shift(oc, of, a1, s1)));
      const occ::handle<Geom2d_Curve> m2 = occ::down_cast<Geom2d_Curve>(a2->Translated(period_shift(oc2, of2, a2, s2)));
      B.UpdateEdge(ne, m1, m2, F, BRep_Tool::Tolerance(ne));
      continue;
    }
    const gp_Vec2d            off(oc->Value(of).XY() - nc->Value(nf).XY());
    const double              du  = S.IsUPeriodic() ? std::round(off.X() / S.UPeriod()) * S.UPeriod() : 0.0;
    const double              dv  = S.IsVPeriodic() ? std::round(off.Y() / S.VPeriod()) * S.VPeriod() : 0.0;
    if (du == 0.0 && dv == 0.0)
      continue;
    occ::handle<Geom2d_Curve> moved = occ::down_cast<Geom2d_Curve>(nc->Translated(gp_Vec2d(du, dv)));
    B.UpdateEdge(ne, moved, F, BRep_Tool::Tolerance(ne));
  }
  fix.FixSameParameter(ne);
  fix.FixVertexTolerance(ne);
  rs->Replace(e, ne);
  return true;
}

// The edges with their middle within `tol` of one of `pts` lying within `tol` of one of `conics` (11 numbers each:
// centre, normal, major axis direction, major and minor radius), rebuilt on it on the same vertices with their
// pcurves anew: a blend's contact curves built as B-splines where they are conics (c2-hunting-knife's Fillet 3: a
// rolling ball between a plane and a cylinder touches each along an ellipse, as live's). The shape unchanged where the
// result isn't valid: the faces around the edges and widened vertices checked (`s` valid, the rest as it was; the whole
// solid's check took 4 of the 6 ms here on c2-hunting-knife's Fillet 3).
OpOut op_canonical_edges(const OcShape& s, rust::Slice<const double> pts, rust::Slice<const double> conics, double tol)
{
  std::vector<gp_Pnt> at;
  for (size_t i = 0; i + 2 < pts.size(); i += 3)
    at.emplace_back(pts[i], pts[i + 1], pts[i + 2]);
  std::vector<occ::handle<Geom_Curve>> candidates;
  for (size_t i = 0; i + 10 < conics.size(); i += 11)
  {
    const double* q = &conics[i];
    const gp_Ax2  ax(gp_Pnt(q[0], q[1], q[2]), gp_Dir(q[3], q[4], q[5]), gp_Dir(q[6], q[7], q[8]));
    // (Only a true circle: live's tip contact on c2-hunting-knife, 3.5001 x 3.5, is an ellipse.)
    if (q[9] - q[10] <= 1e-9 * q[9])
      candidates.push_back(occ::handle<Geom_Curve>(new Geom_Circle(gp_Circ(ax, q[10]))));
    else
      candidates.push_back(occ::handle<Geom_Curve>(new Geom_Ellipse(gp_Elips(ax, q[9], q[10]))));
  }
  ShapeAncMap ef;
  TopExp::MapShapesAndAncestors(s.shape, TopAbs_EDGE, TopAbs_FACE, ef);
  occ::handle<BRepTools_ReShape> rs = new BRepTools_ReShape;
  BRep_Builder                   B;
  bool                           any = false;
  for (int i = 1; i <= ef.Extent(); ++i)
  {
    const TopoDS_Edge e = TopoDS::Edge(ef.FindKey(i).Oriented(TopAbs_FORWARD));
    if (BRep_Tool::Degenerated(e))
      continue;
    const BRepAdaptor_Curve c(e);
    const GeomAbs_CurveType type = c.GetType();
    if (type == GeomAbs_Line || type == GeomAbs_Circle || type == GeomAbs_Ellipse)
      continue;
    const double f0 = c.FirstParameter(), f1 = c.LastParameter();
    const gp_Pnt mid = c.Value(0.5 * (f0 + f1));
    if (std::none_of(at.begin(), at.end(), [&](const gp_Pnt& p) { return p.Distance(mid) <= tol; }))
      continue;
    bool seam = false;
    for (const TopoDS_Shape& f : ef(i))
      seam = seam || BRep_Tool::IsClosed(e, TopoDS::Face(f));
    if (seam)
      continue;
    occ::handle<Geom_Curve> g;
    for (const occ::handle<Geom_Curve>& cand : candidates)
    {
      bool on = true;
      for (int k = 0; k <= 8 && on; ++k)
      {
        GeomAPI_ProjectPointOnCurve pr(c.Value(f0 + (f1 - f0) * k / 8.0), cand);
        on = pr.NbPoints() > 0 && pr.LowerDistance() <= tol;
      }
      if (on)
      {
        g = occ::down_cast<Geom_Curve>(cand->Copy());
        break;
      }
    }
    if (g.IsNull() || !edge_on_curve(e, g, ef(i), rs, tol))
      continue;
    any = true;
  }
  if (!any)
    return make_result({s.shape}, s.shape, nullptr);
  const TopoDS_Shape out = rs->Apply(s.shape);
  if (out.IsNull())
    return make_result({s.shape}, s.shape, nullptr);
  ShapeIMap changed;
  for (TopAbs_ShapeEnum k : {TopAbs_EDGE, TopAbs_VERTEX})
    for (TopExp_Explorer x(s.shape, k); x.More(); x.Next())
      if (rs->IsRecorded(x.Current().Oriented(TopAbs_FORWARD)))
        changed.Add(rs->Value(x.Current().Oriented(TopAbs_FORWARD)));
  TopoDS_Compound around;
  B.MakeCompound(around);
  for (TopExp_Explorer f(out, TopAbs_FACE); f.More(); f.Next())
  {
    bool touched = false;
    for (TopAbs_ShapeEnum k : {TopAbs_EDGE, TopAbs_VERTEX})
      for (TopExp_Explorer x(f.Current(), k); x.More() && !touched; x.Next())
        touched = changed.Contains(x.Current());
    if (touched)
      B.Add(around, f.Current());
  }
  if (!BRepCheck_Analyzer(around).IsValid())
    return make_result({s.shape}, s.shape, nullptr);
  return make_result({s.shape}, out, rs->History().get());
}

OpOut op_collapse_short_edges(const OcShape& s, rust::Slice<const double> pts, double len)
{
  if (pts.size() % 3 != 0)
    fail_invalid("points must be triples");
  require_non_null(s.shape, "shape");
  ShapeIMap es;
  TopExp::MapShapes(s.shape, TopAbs_EDGE, es);
  NCollection_IndexedDataMap<TopoDS_Shape, NCollection_List<TopoDS_Shape>, TopTools_ShapeMapHasher> ef;
  TopExp::MapShapesAndUniqueAncestors(s.shape, TopAbs_EDGE, TopAbs_FACE, ef);
  occ::handle<BRepTools_ReShape> rs = new BRepTools_ReShape;
  BRep_Builder                   bb;
  ShapeIMap                      used;
  int                            n = 0;
  for (int i = 1; i <= es.Extent(); ++i)
  {
    const TopoDS_Edge e = TopoDS::Edge(es(i));
    if (BRep_Tool::Degenerated(e))
      continue;
    GProp_GProps gp;
    BRepGProp::LinearProperties(e, gp);
    const NCollection_List<TopoDS_Shape>* fl = ef.Seek(e);
    if (gp.Mass() >= len || fl == nullptr || fl->Extent() != 2)
      continue;
    TopoDS_Vertex v1, v2;
    TopExp::Vertices(e, v1, v2);
    if (v1.IsNull() || v2.IsNull() || v1.IsSame(v2) || used.Contains(v1) || used.Contains(v2))
      continue;
    const gp_Pnt p1 = BRep_Tool::Pnt(v1), p2 = BRep_Tool::Pnt(v2);
    const gp_Pnt pm(0.5 * (p1.XYZ() + p2.XYZ()));
    bool         asked = false;
    for (size_t j = 0; j + 2 < pts.size() && !asked; j += 3)
      asked = pm.Distance(gp_Pnt(pts[j], pts[j + 1], pts[j + 2])) <= len;
    if (!asked)
      continue;
    TopoDS_Vertex vm;
    bb.MakeVertex(vm, gp_Pnt(0.5 * (p1.XYZ() + p2.XYZ())), 0.5 * p1.Distance(p2) + std::max(BRep_Tool::Tolerance(v1), BRep_Tool::Tolerance(v2)));
    rs->Replace(v1.Oriented(TopAbs_FORWARD), vm.Oriented(TopAbs_FORWARD));
    rs->Replace(v2.Oriented(TopAbs_FORWARD), vm.Oriented(TopAbs_FORWARD));
    rs->Remove(e);
    used.Add(v1);
    used.Add(v2);
    ++n;
  }
  if (n == 0)
    return make_result({s.shape}, s.shape, nullptr);
  try
  {
    const TopoDS_Shape out = rs->Apply(s.shape);
    if (out.IsNull() || !BRepCheck_Analyzer(out).IsValid())
      return make_result({s.shape}, s.shape, nullptr);
    return make_result({s.shape}, out, rs->History().get());
  }
  catch (const Standard_Failure&)
  {
    return make_result({s.shape}, s.shape, nullptr);
  }
}

// Edges between the same two faces joined where they meet tangentially at a vertex near one of `pts`, their curves
// concatenated (a line and the B-spline section running on from it); every other vertex kept.
static double edge_chord(const TopoDS_Edge& e)
{
  TopoDS_Vertex v0, v1;
  TopExp::Vertices(e, v0, v1);
  return v0.IsNull() || v1.IsNull() ? 0.0 : BRep_Tool::Pnt(v0).Distance(BRep_Tool::Pnt(v1));
}

static bool same_faces(const NCollection_IndexedDataMap<TopoDS_Shape, NCollection_List<TopoDS_Shape>, TopTools_ShapeMapHasher>& ef,
                       const TopoDS_Edge& a, const TopoDS_Edge& b)
{
  const NCollection_List<TopoDS_Shape>*fa = ef.Seek(a), *fb = ef.Seek(b);
  if (fa == nullptr || fb == nullptr || fa->Extent() != fb->Extent())
    return false;
  for (NCollection_List<TopoDS_Shape>::Iterator i(*fa); i.More(); i.Next())
  {
    bool found = false;
    for (NCollection_List<TopoDS_Shape>::Iterator j(*fb); j.More() && !found; j.Next())
      found = i.Value().IsSame(j.Value());
    if (!found)
      return false;
  }
  return true;
}

OpOut op_join_edges_at(const OcShape& s, rust::Slice<const double> pts, double tol, double max_turn)
{
  require_non_null(s.shape, "shape");
  if (pts.size() % 3 != 0)
    fail_invalid("points must be triples");
  ShapeIMap vs;
  TopExp::MapShapes(s.shape, TopAbs_VERTEX, vs);
  std::vector<bool> free(vs.Extent() + 1, false);
  for (int i = 1; i <= vs.Extent(); ++i)
  {
    const gp_Pnt p = BRep_Tool::Pnt(TopoDS::Vertex(vs(i)));
    for (size_t j = 0; j < pts.size() && !free[i]; j += 3)
      free[i] = p.Distance(gp_Pnt(pts[j], pts[j + 1], pts[j + 2])) <= tol;
  }
  // A straight section (an approximation, so not "linear" to OCCT's unify) running on from a line there: a line.
  NCollection_IndexedDataMap<TopoDS_Shape, NCollection_List<TopoDS_Shape>, TopTools_ShapeMapHasher> ve, ef;
  TopExp::MapShapesAndUniqueAncestors(s.shape, TopAbs_VERTEX, TopAbs_EDGE, ve);
  TopExp::MapShapesAndUniqueAncestors(s.shape, TopAbs_EDGE, TopAbs_FACE, ef);
  occ::handle<BRepTools_ReShape> rs = new BRepTools_ReShape;
  bool                           straightened = false;
  std::vector<TopoDS_Vertex>     moved;
  for (int i = 1; i <= vs.Extent(); ++i)
  {
    const NCollection_List<TopoDS_Shape>* es = free[i] ? ve.Seek(vs(i)) : nullptr;
    if (es == nullptr || es->Extent() != 2)
      continue;
    TopoDS_Edge a = TopoDS::Edge(es->First()), b = TopoDS::Edge(es->Last());
    // (Two lines: the shorter is the section, an exact one from our Boolean turned by 1e-7 where OCCT's approximates.)
    const bool lines = BRepAdaptor_Curve(a).GetType() == GeomAbs_Line && BRepAdaptor_Curve(b).GetType() == GeomAbs_Line;
    if (lines ? edge_chord(b) > edge_chord(a) : BRepAdaptor_Curve(b).GetType() == GeomAbs_Line)
      std::swap(a, b);
    BRepAdaptor_Curve ca(a), cb(b);
    if (ca.GetType() != GeomAbs_Line || BRep_Tool::Degenerated(b) || (lines && !same_faces(ef, a, b)))
      continue;
    TopoDS_Vertex b0, b1;
    TopExp::Vertices(b, b0, b1);
    const gp_Pnt p0 = BRep_Tool::Pnt(b0), p1 = BRep_Tool::Pnt(b1);
    if (p0.Distance(p1) <= tol)
      continue;
    const double turn = std::min(gp_Vec(p0, p1).Angle(gp_Vec(ca.Line().Direction())), gp_Vec(p0, p1).Angle(-gp_Vec(ca.Line().Direction())));
    if (turn > std::max(1e-4, max_turn))
      continue;
    // Turned by more than 1e-4 (up to `max_turn`): put on the line's own extension, its far end the projection of the
    // section's, a new far vertex's tolerance reaching where it was (a rim chamfer's tool run on along a wall,
    // c2-impeller-loft's Chamfer Stevenrohr Halterung: 6 um off over 3.5 mm; live's line runs on). The section must lie
    // within that of the line, else within its tolerance of its chord.
    // Also when its far end lies on the line's extension within tolerance: unify merges only exactly collinear lines.
    const bool    at0    = b0.IsSame(vs(i));
    const gp_Pnt  away   = at0 ? p1 : p0;
    const gp_Lin  along  = ca.Line();
    const gp_Pnt  on     = ElCLib::Value(ElCLib::Parameter(along, away), along);
    const bool    turned = turn > 1e-4 || away.Distance(on) <= std::max(tol, BRep_Tool::Tolerance(b));
    const double  reach  = turned ? away.Distance(on) : 0.0;
    const gp_Lin  chord  = turned ? along : gp_Lin(p0, gp_Dir(gp_Vec(p0, p1)));
    const double  dev    = std::max({tol, BRep_Tool::Tolerance(b), 1.01 * reach});
    bool          straight = true;
    for (int k = 1; k < 16 && straight; ++k)
      straight = chord.Distance(cb.Value(cb.FirstParameter() + (cb.LastParameter() - cb.FirstParameter()) * k / 16.0)) <= dev;
    const NCollection_List<TopoDS_Shape>* fs = ef.Seek(b);
    if (!straight || fs == nullptr)
      continue;
    if (turned)
    {
      // One line from the line's other end to the new far vertex, in the line's sense, in place of both.
      const TopoDS_Vertex& vold = at0 ? b1 : b0;
      TopoDS_Vertex        vfar;
      BRep_Builder().MakeVertex(vfar, on, BRep_Tool::Tolerance(vold) + dev);
      TopoDS_Vertex a0, a1;
      TopExp::Vertices(TopoDS::Edge(a.Oriented(TopAbs_FORWARD)), a0, a1);
      const bool          ends_here = a1.IsSame(vs(i));
      const TopoDS_Vertex v0 = ends_here ? TopoDS::Vertex(a0.Oriented(TopAbs_FORWARD)) : vfar;
      const TopoDS_Vertex v1 = ends_here ? vfar : TopoDS::Vertex(a1.Oriented(TopAbs_FORWARD));
      gp_Lin              L  = along;
      if (ElCLib::Parameter(L, BRep_Tool::Pnt(v1)) < ElCLib::Parameter(L, BRep_Tool::Pnt(v0)))
        L.Reverse();
      BRepBuilderAPI_MakeEdge mk(new Geom_Line(L), v0, v1, ElCLib::Parameter(L, BRep_Tool::Pnt(v0)), ElCLib::Parameter(L, BRep_Tool::Pnt(v1)));
      const NCollection_List<TopoDS_Shape>* fa = ef.Seek(a);
      if (!mk.IsDone() || fa == nullptr)
        continue;
      TopoDS_Edge        line  = mk.Edge();
      const TopoDS_Edge  af    = TopoDS::Edge(a.Oriented(TopAbs_FORWARD));
      const TopoDS_Vertex other = ends_here ? a0 : a1;
      const double        etol  = std::max(dev, BRep_Tool::Tolerance(a));
      for (NCollection_List<TopoDS_Shape>::Iterator f(*fa); f.More(); f.Next())
      {
        const TopoDS_Face face = TopoDS::Face(f.Value());
        ShapeFix_Edge().FixAddPCurve(line, face, false, dev);
        // (A projection onto a periodic surface may land a period away from the line's own pcurve.)
        double                          p0, p1, q0, q1;
        const occ::handle<Geom2d_Curve> pa = BRep_Tool::CurveOnSurface(af, face, p0, p1);
        const occ::handle<Geom2d_Curve> pl = BRep_Tool::CurveOnSurface(line, face, q0, q1);
        if (pa.IsNull() || pl.IsNull())
          continue;
        const occ::handle<Geom_Surface> S  = BRep_Tool::Surface(face);
        const gp_Pnt2d                  ua = pa->Value(BRep_Tool::Parameter(other, af, face));
        const gp_Pnt2d                  ul = pl->Value(BRep_Tool::Parameter(other, line, face));
        const double du = S->IsUPeriodic() ? std::round((ua.X() - ul.X()) / S->UPeriod()) * S->UPeriod() : 0.0;
        const double dv = S->IsVPeriodic() ? std::round((ua.Y() - ul.Y()) / S->VPeriod()) * S->VPeriod() : 0.0;
        if (du != 0.0 || dv != 0.0)
          BRep_Builder().UpdateEdge(line, occ::down_cast<Geom2d_Curve>(pl->Translated(gp_Vec2d(du, dv))), face, etol);
      }
      BRep_Builder().UpdateEdge(line, etol);
      rs->Replace(vold.Oriented(TopAbs_FORWARD), vfar);
      rs->Replace(a.Oriented(TopAbs_FORWARD), line);
      rs->Remove(b);
      moved.push_back(vfar);
      straightened = true;
      continue;
    }
    BRepBuilderAPI_MakeEdge mk(TopoDS::Vertex(b0.Oriented(TopAbs_FORWARD)), TopoDS::Vertex(b1.Oriented(TopAbs_FORWARD)));
    if (!mk.IsDone())
      continue;
    TopoDS_Edge line = mk.Edge();
    for (NCollection_List<TopoDS_Shape>::Iterator f(*fs); f.More(); f.Next())
      ShapeFix_Edge().FixAddPCurve(line, TopoDS::Face(f.Value()), false, dev);
    BRep_Builder().UpdateEdge(line, dev);
    rs->Replace(b.Oriented(TopAbs_FORWARD), line);
    straightened = true;
  }
  const TopoDS_Shape in = straightened ? rs->Apply(s.shape) : s.shape;
  ShapeUpgrade_UnifySameDomain u(in, true, false, false);
  for (int i = 1; i <= vs.Extent(); ++i)
    if (!free[i])
      u.KeepShape(vs(i));
  for (const TopoDS_Vertex& v : moved)
    u.KeepShape(v);
  keep_marked_edges(u, in);
  u.Build();
  carry_kept_marks(in, u);
  if (!BRepCheck_Analyzer(u.Shape()).IsValid())
    return make_result({s.shape}, s.shape, nullptr);
  HHist hist = new BRepTools_History();
  if (straightened && !rs->History().IsNull())
    hist->Merge(rs->History());
  if (!u.History().IsNull())
    hist->Merge(u.History());
  return make_result({s.shape}, u.Shape(), hist.get());
}

OpOut op_join_across_closure(const OcShape& s, const OcShape& face)
{
  require_non_null(s.shape, "shape");
  const auto      none = [&] { return make_result({s.shape}, s.shape, nullptr); };
  TopLoc_Location loc;
  const occ::handle<Geom_Surface> surf = BRep_Tool::Surface(as_face(face.shape, "face"), loc);
  const auto                      bs   = occ::down_cast<Geom_BSplineSurface>(surf);
  if (bs.IsNull())
    return none();
  double u0, u1, v0, v1;
  bs->Bounds(u0, u1, v0, v1);
  // (Set for each way the surface closes without being periodic in turn, till pieces meet across it.)
  bool   in_u = true;
  double lo = u0, hi = u1, period = 1.0, tol = 0.0, mid = 0.0;
  BRepBuilderAPI_Copy cp(s.shape, false, false);
  const TopoDS_Shape  c  = cp.Shape();
  HHist               hc = new BRepTools_History(to_list(std::vector<TopoDS_Shape>{s.shape}), cp);
  carry_kept_marks(s.shape, [&](const TopoDS_Shape& x) { return std::vector<TopoDS_Shape>{cp.ModifiedShape(x)}; });
  const auto piece = [&](const TopoDS_Shape& f) {
    TopLoc_Location l;
    return BRep_Tool::Surface(TopoDS::Face(f), l) == surf && l.IsEqual(loc);
  };
  // The parameter across the closure of an edge's middle on a piece.
  const auto across = [&](const TopoDS_Edge& e, const TopoDS_Face& f) {
    double                           a, b;
    const occ::handle<Geom2d_Curve> pc = BRep_Tool::CurveOnSurface(e, f, a, b);
    if (pc.IsNull())
      return std::nan("");
    const gp_Pnt2d m = pc->Value(0.5 * (a + b));
    return in_u ? m.X() : m.Y();
  };
  ShapeAncMap ef;
  unique_ancestors(c, TopAbs_EDGE, TopAbs_FACE, ef);
  // Each closure edge with its piece at the high end and its piece at the low end.
  std::vector<std::tuple<TopoDS_Edge, TopoDS_Face, TopoDS_Face>> joins;
  ShapeIMap                                                     used;
  for (const bool way_u : {true, false})
  {
    if (!joins.empty() || !(way_u ? bs->IsUClosed() && !bs->IsUPeriodic() : bs->IsVClosed() && !bs->IsVPeriodic()))
      continue;
    in_u   = way_u;
    lo     = in_u ? u0 : v0;
    hi     = in_u ? u1 : v1;
    period = hi - lo;
    tol    = 1e-7 * period;
    mid    = 0.5 * (lo + hi);
    used.Clear();
    for (int i = 1; i <= ef.Extent(); ++i)
    {
      const ShapeList& fs = ef(i);
      if (fs.Extent() != 2 || !piece(fs.First()) || !piece(fs.Last()) || fs.First().IsSame(fs.Last()))
        continue;
      const TopoDS_Edge& e = TopoDS::Edge(ef.FindKey(i));
      TopoDS_Face        f = TopoDS::Face(fs.First()), g = TopoDS::Face(fs.Last());
      const auto         at_end = [&](double x) { return std::abs(x - lo) < tol || std::abs(x - hi) < tol; };
      if (!at_end(across(e, f)) || !at_end(across(e, g)) || used.Contains(f) || used.Contains(g))
        continue;
      // (Its curve on the surface one, at either end, for both: the high piece the one whose other edges lie above the
      // middle.)
      const auto mean = [&](const TopoDS_Face& h) {
        double sum = 0.0;
        int    n   = 0;
        for (TopExp_Explorer ex(h, TopAbs_EDGE); ex.More(); ex.Next())
          if (!ex.Current().IsSame(e))
          {
            sum += across(TopoDS::Edge(ex.Current()), h);
            ++n;
          }
        return n == 0 ? mid : sum / n;
      };
      const double mf = mean(f), mg = mean(g);
      if ((mf - mid) * (mg - mid) >= 0.0)
        continue;
      if (mf < mid)
        std::swap(f, g);
      used.Add(f);
      used.Add(g);
      joins.emplace_back(e, f, g);
    }
  }
  if (joins.empty())
    return none();
  const occ::handle<Geom_BSplineSurface> per = occ::down_cast<Geom_BSplineSurface>(bs->Copy());
  in_u ? per->SetUPeriodic() : per->SetVPeriodic();
  double p0, p1, q0, q1;
  per->Bounds(p0, p1, q0, q1);
  if (std::abs((in_u ? p0 : q0) - lo) > 1e-9 * period || std::abs((in_u ? p1 : q1) - hi) > 1e-9 * period)
    return none();
  occ::handle<BRepTools_ReShape> rs = new BRepTools_ReShape;
  BRep_Builder                   B;
  // A piece on the periodic surface, its curves on it below the middle (the low piece's) or at the low end (the high
  // piece's) moved a period up.
  const auto rebuilt = [&](const TopoDS_Face& f, const TopoDS_Edge& join, bool low) {
    TopoDS_Face g;
    B.MakeFace(g, per, loc, BRep_Tool::Tolerance(f));
    for (TopoDS_Iterator it(f.Oriented(TopAbs_FORWARD)); it.More(); it.Next())
      B.Add(g, it.Value());
    g.Orientation(f.Orientation());
    for (TopExp_Explorer ex(f, TopAbs_EDGE); ex.More(); ex.Next())
    {
      const TopoDS_Edge&        e = TopoDS::Edge(ex.Current());
      double                    a, b;
      occ::handle<Geom2d_Curve> pc = BRep_Tool::CurveOnSurface(e, f, a, b);
      if (pc.IsNull() || (BRep_Tool::IsClosed(e, f) && !e.IsSame(join)))
        return TopoDS_Face();
      // (The edge where the surface closes: its curve at the piece's own end.)
      if (BRep_Tool::IsClosed(e, f) && std::abs(across(e, f) - (low ? lo : hi)) > tol)
        pc = BRep_Tool::CurveOnSurface(TopoDS::Edge(e.Reversed()), f, a, b);
      const double x = in_u ? pc->Value(0.5 * (a + b)).X() : pc->Value(0.5 * (a + b)).Y();
      if (low ? x < mid : std::abs(x - lo) < tol)
      {
        pc = occ::down_cast<Geom2d_Curve>(pc->Copy());
        pc->Translate(gp_Vec2d(in_u ? period : 0.0, in_u ? 0.0 : period));
      }
      B.UpdateEdge(e, pc, g, BRep_Tool::Tolerance(e));
      B.Range(e, g, a, b);
    }
    return g;
  };
  ShapeIMap gone;
  for (const auto& [e, f, g] : joins)
  {
    const TopoDS_Face nf = rebuilt(f, e, false), ng = rebuilt(g, e, true);
    if (nf.IsNull() || ng.IsNull())
      return none();
    rs->Replace(f, nf);
    rs->Replace(g, ng);
    gone.Add(e);
    TopExp::MapShapes(e, TopAbs_VERTEX, gone);
  }
  const TopoDS_Shape           in = rs->Apply(c);
  ShapeUpgrade_UnifySameDomain u(in, true, true, false);
  ShapeIMap                    all;
  TopExp::MapShapes(in, TopAbs_EDGE, all);
  TopExp::MapShapes(in, TopAbs_VERTEX, all);
  for (int i = 1; i <= all.Extent(); ++i)
    if (!gone.Contains(all(i)))
      u.KeepShape(all(i));
  keep_marked_edges(u, in);
  u.Build();
  carry_kept_marks(in, u);
  if (!BRepCheck_Analyzer(u.Shape()).IsValid())
    return none();
  // The rails' pieces either side of where it closed one edge again (their curves concatenated), as live's.
  // (A closed loft is C0 where it closes: britatap's rails turned 2e-4 rad there.)
  // (On a copy: the unify changes the edges it keeps in place, a failed join left the merged faces invalid.)
  BRepBuilderAPI_Copy cu(u.Shape(), false, false);
  carry_kept_marks(u.Shape(), [&](const TopoDS_Shape& x) { return std::vector<TopoDS_Shape>{cu.ModifiedShape(x)}; });
  HHist                        hu = new BRepTools_History(to_list(std::vector<TopoDS_Shape>{u.Shape()}), cu);
  ShapeUpgrade_UnifySameDomain r(cu.Shape(), true, false, true);
  r.SetAngularTolerance(1e-3);
  ShapeIMap                    vs;
  TopExp::MapShapes(u.Shape(), TopAbs_VERTEX, vs);
  for (int i = 1; i <= vs.Extent(); ++i)
    if (!gone.Contains(vs(i)))
      r.KeepShape(cu.ModifiedShape(vs(i)));
  keep_marked_edges(r, cu.Shape());
  r.Build();
  carry_kept_marks(cu.Shape(), r);
  // (The joined rail's curve on a periodic neighbour can land a period off its wire: its faces fixed.)
  TopoDS_Shape                     rails = r.Shape();
  occ::handle<ShapeBuild_ReShape> fixed = new ShapeBuild_ReShape;
  if (!BRepCheck_Analyzer(rails).IsValid())
  {
    for (TopExp_Explorer ex(rails, TopAbs_FACE); ex.More(); ex.Next())
      if (!BRepCheck_Analyzer(ex.Current()).IsValid())
      {
        ShapeFix_Face sf(TopoDS::Face(ex.Current()));
        sf.SetContext(fixed);
        sf.Perform();
      }
    rails = fixed->Apply(rails);
  }
  const bool joined = BRepCheck_Analyzer(rails).IsValid();
  HHist hist = new BRepTools_History();
  hist->Merge(hc);
  if (!rs->History().IsNull())
    hist->Merge(rs->History());
  if (!u.History().IsNull())
    hist->Merge(u.History());
  if (joined)
    hist->Merge(hu);
  if (joined && !r.History().IsNull())
    hist->Merge(r.History());
  if (joined && !fixed->History().IsNull())
    hist->Merge(fixed->History());
  return make_result({s.shape}, joined ? rails : u.Shape(), hist.get());
}

OpOut op_merge_on_surfaces(const OcShape& s, const OcShapeList& ons, double tol)
{
  require_non_null(s.shape, "shape");
  std::vector<std::pair<occ::handle<Geom_Surface>, TopLoc_Location>> on;
  for (const TopoDS_Shape& o : ons.items)
  {
    TopLoc_Location loc;
    on.emplace_back(BRep_Tool::Surface(as_face(o, "face"), loc), loc);
  }
  BRepBuilderAPI_Copy            cp(s.shape, false, false);
  const TopoDS_Shape             c  = cp.Shape();
  HHist                          hc = new BRepTools_History(to_list(std::vector<TopoDS_Shape>{s.shape}), cp);
  carry_kept_marks(s.shape, [&](const TopoDS_Shape& x) { return std::vector<TopoDS_Shape>{cp.ModifiedShape(x)}; });
  ShapeIMap faces;
  TopExp::MapShapes(c, TopAbs_FACE, faces);
  occ::handle<BRepTools_ReShape> rs = new BRepTools_ReShape;
  // Each face's surface group (0: none).
  std::vector<int> group(faces.Extent() + 1, 0);
  BRep_Builder     B;
  for (int i = 1; i <= faces.Extent(); ++i)
  {
    const TopoDS_Face&        f = TopoDS::Face(faces(i));
    TopLoc_Location           floc;
    occ::handle<Geom_Surface> fs = BRep_Tool::Surface(f, floc);
    if (fs.IsNull() || fs->IsKind(STANDARD_TYPE(Geom_ElementarySurface)))
      continue;
    double u0, u1, v0, v1;
    BRepTools::UVBounds(f, u0, u1, v0, v1);
    for (size_t k = 0; k < on.size(); ++k)
    {
      const auto& [os, oloc] = on[k];
      if (os == fs && oloc.IsEqual(floc))
      {
        group[i] = (int)k + 1;
        break;
      }
      occ::handle<Geom_Surface> a = fs, b = os;
      while (const auto t = occ::down_cast<Geom_RectangularTrimmedSurface>(a))
        a = t->BasisSurface();
      while (const auto t = occ::down_cast<Geom_RectangularTrimmedSurface>(b))
        b = t->BasisSurface();
      if (a->DynamicType() != b->DynamicType())
        continue;
      // (Five points inside the face on the other surface; its normal's way there at the middle one.)
      bool lies = true, same_way = true, same_uv = true;
      for (const auto& [su, sv] : {std::pair{0.5, 0.5}, {0.25, 0.25}, {0.75, 0.25}, {0.25, 0.75}, {0.75, 0.75}})
      {
        gp_Pnt p;
        gp_Vec du, dv;
        fs->D1(u0 + (u1 - u0) * su, v0 + (v1 - v0) * sv, p, du, dv);
        p.Transform(floc.Transformation());
        same_uv = same_uv && os->Value(u0 + (u1 - u0) * su, v0 + (v1 - v0) * sv).Transformed(oloc.Transformation()).Distance(p) <= tol;
        GeomAPI_ProjectPointOnSurf pr(p.Transformed(oloc.Transformation().Inverted()), os);
        if (!pr.IsDone() || pr.NbPoints() == 0 || pr.LowerDistance() > tol)
        {
          lies = false;
          break;
        }
        if (su == 0.5)
        {
          double pu, pv;
          pr.LowerDistanceParameters(pu, pv);
          gp_Pnt q;
          gp_Vec qu, qv;
          os->D1(pu, pv, q, qu, qv);
          const gp_Vec n1 = du.Crossed(dv).Transformed(floc.Transformation());
          const gp_Vec n2 = qu.Crossed(qv).Transformed(oloc.Transformation());
          lies     = n1.Magnitude() > 1e-300 && n2.Magnitude() > 1e-300;
          same_way = n1.Dot(n2) > 0;
        }
      }
      if (!lies)
        continue;
      group[i]          = (int)k + 1;
      const double ftol = BRep_Tool::Tolerance(f);
      TopoDS_Face  g;
      B.MakeFace(g, os, oloc, ftol);
      for (TopoDS_Iterator it(f.Oriented(TopAbs_FORWARD)); it.More(); it.Next())
        B.Add(g, same_way ? it.Value() : it.Value().Reversed());
      g.Orientation(same_way ? f.Orientation() : TopAbs::Reverse(f.Orientation()));
      // (A copy of the surface, the same points at the same parameters: the edges' curves on it hold. Projected
      // again they took 0.23 s of c2-impeller-loft's Fillet 3.)
      for (TopExp_Explorer ex(g, TopAbs_EDGE); ex.More(); ex.Next())
      {
        const TopoDS_Edge& e = TopoDS::Edge(ex.Current());
        double             a, b;
        if (same_uv && same_way && !BRep_Tool::IsClosed(e, f) && !BRep_Tool::CurveOnSurface(e, f, a, b).IsNull())
        {
          B.UpdateEdge(e, BRep_Tool::CurveOnSurface(e, f, a, b), g, BRep_Tool::Tolerance(e));
          B.Range(e, g, a, b);
          continue;
        }
        ShapeFix_Edge().FixAddPCurve(e, g, BRep_Tool::IsClosed(e, f), ftol);
      }
      BRepLib::SameParameter(g, ftol, true);
      rs->Replace(f, g);
      break;
    }
  }
  // Only where two faces of one group meet.
  ShapeAncMap ef;
  unique_ancestors(c, TopAbs_EDGE, TopAbs_FACE, ef);
  bool any = false;
  for (int i = 1; i <= ef.Extent() && !any; ++i)
  {
    const ShapeList& fs = ef(i);
    const int        a  = fs.Extent() == 2 ? group[faces.FindIndex(fs.First())] : 0;
    any                 = a != 0 && a == group[faces.FindIndex(fs.Last())];
  }
  if (!any)
    return make_result({s.shape}, s.shape, nullptr);
  const TopoDS_Shape in = rs->Apply(c);
  // (Edges joined only at the ends of the edges between two faces of one group, nowhere else: a 0.05 mm edge on the
  // housing face c2-impeller-loft's Fillet 3 extends stays.)
  ShapeIMap                    free;
  ShapeUpgrade_UnifySameDomain u(in, true, true, false);
  for (int i = 1; i <= ef.Extent(); ++i)
  {
    const ShapeList& fs = ef(i);
    const int        a  = fs.Extent() == 2 ? group[faces.FindIndex(fs.First())] : 0;
    if (a != 0 && a == group[faces.FindIndex(fs.Last())])
      TopExp::MapShapes(ef.FindKey(i), TopAbs_VERTEX, free);
    else if (!fs.IsEmpty() && group[faces.FindIndex(fs.First())] == 0 && group[faces.FindIndex(fs.Last())] == 0)
      u.KeepShape(ef.FindKey(i));
  }
  ShapeIMap                    vs;
  TopExp::MapShapes(in, TopAbs_VERTEX, vs);
  for (int i = 1; i <= vs.Extent(); ++i)
    if (!free.Contains(vs(i)))
      u.KeepShape(vs(i));
  keep_marked_edges(u, in);
  u.Build();
  carry_kept_marks(in, u);
  // (Only edges between faces on one surface go: the same points bounded, so a valid result has the same volume. Its
  // integrals were no check: the precise ones of c2-impeller-loft's housing faces took 3.4 s, OCCT's adaptive ones
  // on the faces alone were 15 % apart.)
  if (!BRepCheck_Analyzer(u.Shape()).IsValid())
    return make_result({s.shape}, s.shape, nullptr);
  auto on_surface = [&](const TopoDS_Face& f) {
    TopLoc_Location                 l;
    const occ::handle<Geom_Surface> g = BRep_Tool::Surface(f, l);
    for (const auto& [os, oloc] : on)
      if (g == os && l.IsEqual(oloc))
        return true;
    return false;
  };
  // The vertices left between pieces of one curve along a merged face stay: Parasolid's pieces there are its own
  // edges (c2-impeller-loft's Fillet 3: the chamfers' three edges on the x 5 face, live's too).
  ShapeAncMap ve, re;
  unique_ancestors(u.Shape(), TopAbs_VERTEX, TopAbs_EDGE, ve);
  unique_ancestors(u.Shape(), TopAbs_EDGE, TopAbs_FACE, re);
  auto merged = [&](const TopoDS_Shape& e) {
    const ShapeList* fs = re.Seek(e);
    if (fs == nullptr)
      return false;
    for (ShapeList::Iterator f(*fs); f.More(); f.Next())
      if (on_surface(TopoDS::Face(f.Value())))
        return true;
    return false;
  };
  for (int i = 1; i <= ve.Extent(); ++i)
  {
    const ShapeList& es = ve(i);
    if (es.Extent() == 2 && (merged(es.First()) || merged(es.Last())))
    {
      mark_kept_ends(es.First());
      mark_kept_ends(es.Last());
    }
  }
  HHist hist = new BRepTools_History();
  hist->Merge(hc);
  if (!rs->History().IsNull())
    hist->Merge(rs->History());
  if (!u.History().IsNull())
    hist->Merge(u.History());
  return make_result({s.shape}, u.Shape(), hist.get());
}

std::optional<SpindleTorus> spindle_torus(const TopoDS_Face& F)
{
  TopLoc_Location loc;
  const auto      sr = occ::down_cast<Geom_SurfaceOfRevolution>(BRep_Tool::Surface(F, loc));
  if (sr.IsNull())
    return std::nullopt;
  occ::handle<Geom_Curve> basis = sr->BasisCurve();
  while (const auto t = occ::down_cast<Geom_TrimmedCurve>(basis))
    basis = t->BasisCurve();
  const auto circle = occ::down_cast<Geom_Circle>(basis);
  if (circle.IsNull())
    return std::nullopt;
  const gp_Circ c    = circle->Circ();
  const gp_Ax1  axis = sr->Axis();
  const gp_Lin  line(axis);
  const double  major = line.Distance(c.Location());
  if (!c.Position().IsCoplanar(axis, Precision::Confusion(), Precision::Angular()) || major <= Precision::Confusion() || major > c.Radius())
    return std::nullopt;
  for (TopExp_Explorer e(F, TopAbs_EDGE); e.More(); e.Next())
    if (BRep_Tool::IsClosed(TopoDS::Edge(e.Current()), F))
      return std::nullopt;
  const gp_Pnt o = ElCLib::Value(ElCLib::Parameter(line, c.Location()), line);
  const gp_Dir z = axis.Direction(), x(gp_Vec(o, c.Location()));
  const gp_Dir xc = c.XAxis().Direction(), yc = c.YAxis().Direction();
  const double phi    = std::atan2(xc.Dot(z), xc.Dot(x));
  const bool   mirror = xc.Crossed(yc).Dot(x.Crossed(z)) < 0;
  return SpindleTorus{new Geom_ToroidalSurface(gp_Torus(gp_Ax3(o, z, x), major, c.Radius())), loc, phi, mirror};
}

occ::handle<Geom2d_Curve> spindle_pcurve(const SpindleTorus& sp, const occ::handle<Geom2d_Curve>& c)
{
  gp_Trsf2d t;
  if (sp.mirror)
    t.SetMirror(gp_Ax2d(gp_Pnt2d(0, sp.phi / 2), gp_Dir2d(1, 0)));
  else
    t.SetTranslation(gp_Vec2d(0, sp.phi));
  return occ::down_cast<Geom2d_Curve>(c->Transformed(t));
}

namespace
{
// Surfaces of revolution that are a torus, sphere, cylinder or cone made those (an IGES writer's revolved faces: a
// torus in quarters, each its own surface, which UnifySameDomain doesn't merge). OCCT's modification for the
// revolutions only, its pcurve copy fixed for faces it doesn't change (it read a null surface for a torus face next
// to a converted one).
class RevolutionToElementary : public ShapeCustom_SweptToElementary
{
public:
  static bool revolution(const occ::handle<Geom_Surface>& s) { return !s.IsNull() && s->IsKind(STANDARD_TYPE(Geom_SurfaceOfRevolution)); }

  bool NewSurface(const TopoDS_Face& F, occ::handle<Geom_Surface>& S, TopLoc_Location& L, double& Tol, bool& RevWires, bool& RevFace) override
  {
    if (!revolution(BRep_Tool::Surface(F)))
      return false;
    if (ShapeCustom_SweptToElementary::NewSurface(F, S, L, Tol, RevWires, RevFace))
      return true;
    const auto sp = spindle_torus(F);
    if (!sp)
      return false;
    L        = sp->loc;
    S        = sp->torus;
    Tol      = BRep_Tool::Tolerance(F);
    RevWires = sp->mirror;
    RevFace  = sp->mirror;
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
    if (revolution(BRep_Tool::Surface(F)))
      return ShapeCustom_SweptToElementary::NewCurve2d(E, F, NewE, NewF, C, Tol);
    if (E.IsSame(NewE))
      return false;
    double f, l;
    C = BRep_Tool::CurveOnSurface(E, F, f, l);
    if (C.IsNull())
      return false;
    C   = occ::down_cast<Geom2d_Curve>(C->Copy());
    Tol = BRep_Tool::Tolerance(E);
    return true;
  }
};

bool same_bspline_surface(const occ::handle<Geom_Surface>& a, const occ::handle<Geom_Surface>& b, double tol);

// How far an imported B-spline surface may lie off its best-fit plane, cylinder, cone, sphere or torus and still be made
// that surface, as live's import makes it (12-20: a torus patch 9.5 um off its fit is a torus, 10.6 um a spline; a
// cylinder 9.1 um / 10.4 um; fuzz 2ada6f's torus halves 1 um).
constexpr double IMPORT_ANALYTIC_GAP = 1e-5;

namespace
{
// A plane (`q` on it, normal `a`), cylinder (`a` its axis through `q`, radius `r1`), cone (radius `r1` at `q`, half-angle
// `r2`), sphere (centre `q`, radius `r1`) or torus (centre `q`, axis `a`, radii `r1` and `r2`).
struct Quadric
{
  enum Kind
  {
    Plane,
    Cylinder,
    Cone,
    Sphere,
    Torus
  } kind;
  gp_XYZ q, a;
  double r1 = 0, r2 = 0;

  double distance(const gp_XYZ& p) const
  {
    const gp_XYZ d = p - q;
    const double h = d.Dot(a), rho = (d - a * h).Modulus();
    switch (kind)
    {
      case Plane:
        return h;
      case Cylinder:
        return rho - r1;
      case Cone:
        return (rho - r1 - h * std::tan(r2)) * std::cos(r2);
      case Sphere:
        return d.Modulus() - r1;
      default:
        return std::hypot(rho - r1, h) - r2;
    }
  }
};

// Two unit vectors square to `a`.
std::pair<gp_XYZ, gp_XYZ> square_to(const gp_XYZ& a)
{
  const gp_XYZ e1 = (std::abs(a.X()) < 0.9 ? gp_XYZ(1, 0, 0) : gp_XYZ(0, 1, 0)).Crossed(a).Normalized();
  return {e1, a.Crossed(e1)};
}

// `m` moved by `x` in the slots its kind fits: the point along e1, e2 and the axis, the axis tilted along e1 and e2, the
// two radii (or the cone's angle).
Quadric moved(const Quadric& m, const std::vector<int>& slots, const double* x)
{
  const auto [e1, e2] = square_to(m.a);
  Quadric    n = m;
  gp_XYZ     tilt(0, 0, 0);
  for (std::size_t k = 0; k < slots.size(); ++k)
    switch (slots[k])
    {
      case 0: n.q += e1 * x[k]; break;
      case 1: n.q += e2 * x[k]; break;
      case 2: n.q += m.a * x[k]; break;
      case 3: tilt += e1 * x[k]; break;
      case 4: tilt += e2 * x[k]; break;
      case 5: n.r1 += x[k]; break;
      default: n.r2 += x[k]; break;
    }
  n.a = (m.a + tilt).Normalized();
  return n;
}

double sum_squares(const Quadric& m, const std::vector<gp_XYZ>& pts)
{
  double e = 0;
  for (const gp_XYZ& p : pts)
    e += m.distance(p) * m.distance(p);
  return e;
}

// `m` fitted to `pts` by least squares (Levenberg-Marquardt, numeric derivatives; `scale` the points' size).
Quadric least_squares(Quadric m, const std::vector<gp_XYZ>& pts, double scale)
{
  static const std::vector<int> slots_of[] = {{2, 3, 4}, {0, 1, 3, 4, 5}, {0, 1, 3, 4, 5, 6}, {0, 1, 2, 5}, {0, 1, 2, 3, 4, 5, 6}};
  const std::vector<int>&       slots = slots_of[m.kind];
  const int                     n     = (int)slots.size();
  double                        err = sum_squares(m, pts), lambda = 1e-3;
  for (int it = 0; it < 50; ++it)
  {
    std::vector<double> r(pts.size()), J(pts.size() * n);
    for (std::size_t i = 0; i < pts.size(); ++i)
      r[i] = m.distance(pts[i]);
    for (int k = 0; k < n; ++k)
    {
      double       x[7] = {};
      const bool   angle = slots[k] == 3 || slots[k] == 4 || (slots[k] == 6 && m.kind == Quadric::Cone);
      const double h     = angle ? 1e-7 : 1e-7 * scale;
      x[k]               = h;
      const Quadric mk   = moved(m, slots, x);
      for (std::size_t i = 0; i < pts.size(); ++i)
        J[i * n + k] = (mk.distance(pts[i]) - r[i]) / h;
    }
    double JtJ[7][7] = {}, Jtr[7] = {};
    for (std::size_t i = 0; i < pts.size(); ++i)
      for (int k = 0; k < n; ++k)
      {
        Jtr[k] += J[i * n + k] * r[i];
        for (int l = 0; l < n; ++l)
          JtJ[k][l] += J[i * n + k] * J[i * n + l];
      }
    bool stepped = false;
    for (int tries = 0; tries < 12; ++tries, lambda *= 10)
    {
      double A[7][8];
      for (int k = 0; k < n; ++k)
      {
        for (int l = 0; l < n; ++l)
          A[k][l] = JtJ[k][l] + (k == l ? lambda * std::max(JtJ[k][k], 1e-300) : 0);
        A[k][n] = -Jtr[k];
      }
      bool solved = true;
      for (int c = 0; c < n && solved; ++c)
      {
        int piv = c;
        for (int k = c + 1; k < n; ++k)
          if (std::abs(A[k][c]) > std::abs(A[piv][c]))
            piv = k;
        solved = std::abs(A[piv][c]) > 1e-300;
        if (!solved)
          break;
        std::swap(A[c], A[piv]);
        for (int k = 0; k < n; ++k)
          if (k != c)
          {
            const double f = A[k][c] / A[c][c];
            for (int l = c; l <= n; ++l)
              A[k][l] -= f * A[c][l];
          }
      }
      if (!solved)
        continue;
      double x[7] = {};
      for (int k = 0; k < n; ++k)
        x[k] = A[k][n] / A[k][k];
      const Quadric next = moved(m, slots, x);
      const double  e    = sum_squares(next, pts);
      if (e >= err)
        continue;
      stepped = err - e > 1e-12 * err;
      m       = next;
      err     = e;
      lambda  = std::max(lambda / 100, 1e-12);
      break;
    }
    if (!stepped)
      break;
  }
  return m;
}
} // namespace

// The plane, cylinder, cone, sphere or torus (in that order, the first) that a B-spline surface over [u0, u1] x [v0, v1]
// lies within `tol` of, fitted by least squares to its 31 x 31 points, as live's import takes them (its fit's radii
// within 2 um of ours). Null if none; `gap`, the farthest point's distance.
static occ::handle<Geom_Surface> fit_analytic(const occ::handle<Geom_Surface>& s, double u0, double u1, double v0, double v1, double tol, double& gap)
{
  gap                   = RealLast();
  constexpr int       n = 31;
  std::vector<gp_XYZ> pts, nrm;
  Bnd_Box             box;
  for (int i = 0; i < n; ++i)
    for (int j = 0; j < n; ++j)
    {
      gp_Pnt p;
      gp_Vec du, dv;
      s->D1(u0 + (u1 - u0) * i / (n - 1), v0 + (v0 == v1 ? 0 : (v1 - v0) * j / (n - 1)), p, du, dv);
      pts.push_back(p.XYZ());
      box.Add(p);
      const gp_Vec c = du.Crossed(dv);
      if (c.Magnitude() > 1e-12 * std::max(1.0, du.Magnitude() * dv.Magnitude()))
        nrm.push_back(c.XYZ().Normalized());
      else
        nrm.push_back(gp_XYZ(0, 0, 0));
    }
  const double scale = std::sqrt(box.SquareExtent());
  if (scale < Precision::Confusion())
    return nullptr;
  gp_XYZ c(0, 0, 0);
  for (const gp_XYZ& p : pts)
    c += p;
  c /= (double)pts.size();
  const auto smallest = [](math_Matrix& M, int size, math_Vector& v) {
    math_Jacobi J(M);
    if (!J.IsDone())
      return false;
    int lo = 1;
    for (int r = 2; r <= size; ++r)
      if (J.Value(r) < J.Value(lo))
        lo = r;
    J.Vector(lo, v);
    return true;
  };
  std::vector<Quadric> guesses;
  // A plane: the points' least spread.
  {
    math_Matrix C(1, 3, 1, 3, 0.0);
    for (const gp_XYZ& p : pts)
      for (int r = 1; r <= 3; ++r)
        for (int k = 1; k <= 3; ++k)
          C(r, k) += (p - c).Coord(r) * (p - c).Coord(k);
    math_Vector v(1, 3);
    if (smallest(C, 3, v))
      guesses.push_back({Quadric::Plane, c, gp_XYZ(v(1), v(2), v(3)).Normalized()});
  }
  // An axis that the normals' lines all meet (the linear complex of lines meeting it), then the profile round it.
  {
    math_Matrix M(1, 6, 1, 6, 0.0);
    for (std::size_t i = 0; i < pts.size(); ++i)
    {
      if (nrm[i].SquareModulus() == 0)
        continue;
      const gp_XYZ m = ((pts[i] - c) / scale).Crossed(nrm[i]);
      const double w[6] = {m.X(), m.Y(), m.Z(), nrm[i].X(), nrm[i].Y(), nrm[i].Z()};
      for (int r = 0; r < 6; ++r)
        for (int k = 0; k < 6; ++k)
          M(r + 1, k + 1) += w[r] * w[k];
    }
    math_Vector v(1, 6);
    const gp_XYZ dir = smallest(M, 6, v) ? gp_XYZ(v(1), v(2), v(3)) : gp_XYZ(0, 0, 0);
    if (dir.Modulus() > 1e-6)
    {
      const gp_XYZ a = dir.Normalized(), q = c + dir.Crossed(gp_XYZ(v(4), v(5), v(6))) / dir.SquareModulus() * scale;
      double       sh = 0, sr = 0, shh = 0, shr = 0, sx = 0;
      math_Matrix  K(1, 3, 1, 3, 0.0);
      math_Vector  kb(1, 3, 0.0);
      for (const gp_XYZ& p : pts)
      {
        const double h = (p - q).Dot(a), rho = ((p - q) - a * h).Modulus();
        sh += h, sr += rho, shh += h * h, shr += h * rho, sx += rho * rho + h * h;
        const double row[3] = {rho, h, 1};
        for (int r = 0; r < 3; ++r)
        {
          for (int k = 0; k < 3; ++k)
            K(r + 1, k + 1) += row[r] * row[k];
          kb(r + 1) -= row[r] * (rho * rho + h * h);
        }
      }
      const double np = (double)pts.size(), hm = sh / np, rm = sr / np;
      guesses.push_back({Quadric::Cylinder, q, a, rm});
      const double var = shh / np - hm * hm;
      if (var > 1e-12 * scale * scale)
      {
        const double k = (shr / np - hm * rm) / var;
        if (std::abs(k) > 1e-9)
          guesses.push_back({Quadric::Cone, q + a * hm, a, rm, std::atan(k)});
      }
      math_Gauss g(K);
      if (g.IsDone())
      {
        math_Vector x(1, 3);
        g.Solve(kb, x);
        const double R = -x(1) / 2, h0 = -x(2) / 2, r2 = R * R + h0 * h0 - x(3);
        if (r2 > 0 && R > std::sqrt(r2))
          guesses.push_back({Quadric::Torus, q + a * h0, a, R, std::sqrt(r2)});
      }
    }
  }
  // A sphere: |p|^2 + D.p + F = 0 (about the centroid, scaled).
  {
    math_Matrix K(1, 4, 1, 4, 0.0);
    math_Vector kb(1, 4, 0.0);
    for (const gp_XYZ& p : pts)
    {
      const gp_XYZ d = (p - c) / scale;
      const double row[4] = {d.X(), d.Y(), d.Z(), 1};
      for (int r = 0; r < 4; ++r)
      {
        for (int k = 0; k < 4; ++k)
          K(r + 1, k + 1) += row[r] * row[k];
        kb(r + 1) -= row[r] * d.SquareModulus();
      }
    }
    math_Gauss g(K);
    if (g.IsDone())
    {
      math_Vector x(1, 4);
      g.Solve(kb, x);
      const gp_XYZ o  = gp_XYZ(x(1), x(2), x(3)) / -2;
      const double r2 = o.SquareModulus() - x(4);
      if (r2 > 0 && std::sqrt(r2) < 1e3)
        guesses.push_back({Quadric::Sphere, c + o * scale, gp_XYZ(0, 0, 1), std::sqrt(r2) * scale});
    }
  }
  std::stable_sort(guesses.begin(), guesses.end(), [](const Quadric& x, const Quadric& y) { return x.kind < y.kind; });
  const auto farthest = [&](const Quadric& m) {
    double d = 0;
    for (const gp_XYZ& p : pts)
      d = std::max(d, std::abs(m.distance(p)));
    return d;
  };
  for (const Quadric& g : guesses)
  {
    if (farthest(g) > 1e-4 * scale + 30 * tol)
      continue;
    const Quadric m = least_squares(g, pts, scale);
    gap             = farthest(m);
    if (gap > tol)
      continue;
    // The seam in the widest gap that the surface leaves round the axis; at its middle when it goes all the way round
    // (its own seam's edges then away from it: 2ada6f's halves merge).
    const auto   square = square_to(m.a);
    const gp_XYZ e1 = square.first, e2 = square.second;
    const auto   angle = [&](const gp_XYZ& p) { return std::atan2((p - m.q).Dot(e2), (p - m.q).Dot(e1)); };
    std::vector<double> th;
    for (const gp_XYZ& p : pts)
      th.push_back(angle(p));
    std::sort(th.begin(), th.end());
    // (A gap twice the samples' spacing round a whole turn, not between them.)
    const double least = 4 * M_PI / (n - 1);
    double       seam = angle(s->Value((u0 + u1) / 2, (v0 + v1) / 2).XYZ()), widest = th.front() + 2 * M_PI - th.back();
    if (widest > least)
      seam = th.back() + widest / 2;
    for (std::size_t k = 1; k < th.size(); ++k)
      if (th[k] - th[k - 1] > std::max(widest, least))
        widest = th[k] - th[k - 1], seam = th[k - 1] + widest / 2;
    const gp_XYZ x = e1 * std::cos(seam) + e2 * std::sin(seam);
    const gp_Ax3 ax(gp_Pnt(m.q), gp_Dir(m.a), gp_Dir(x));
    switch (m.kind)
    {
      case Quadric::Plane:
        return new Geom_Plane(ax);
      case Quadric::Cylinder:
        if (m.r1 > Precision::Confusion())
          return new Geom_CylindricalSurface(ax, m.r1);
        break;
      case Quadric::Cone:
        if (m.r1 > Precision::Confusion() && std::abs(m.r2) > 1e-6 && std::abs(m.r2) < M_PI / 2 - 1e-6)
          return new Geom_ConicalSurface(ax, m.r2, m.r1);
        break;
      case Quadric::Sphere:
        if (m.r1 > Precision::Confusion())
          return new Geom_SphericalSurface(ax, m.r1);
        break;
      default:
        if (m.r2 > Precision::Confusion() && m.r1 > m.r2)
          return new Geom_ToroidalSurface(ax, m.r1, m.r2);
        break;
    }
  }
  return nullptr;
}

// `nf`'s edges (those of `f`, on `s`) given pcurves on `a`: their pcurves on `s` carried over point by point, as a
// fuzzed STEP's edges can lie off both surfaces and meet only within their vertices' tolerance (2ada6f's torus halves:
// a 0.7 mm vertex; projecting their 3D curves leaves the wire open). False, nothing kept, for a seam, a wire winding
// round `a`, a carry off by more than `tol`.
static bool carry_pcurves(const TopoDS_Face& f, const occ::handle<Geom_Surface>& s, const occ::handle<Geom_Surface>& a, const TopLoc_Location& loc,
                          double tol, const TopoDS_Face& nf)
{
  const occ::handle<ShapeAnalysis_Surface> sa = new ShapeAnalysis_Surface(a);
  const double pu = a->IsUPeriodic() ? a->UPeriod() : 0, pv = a->IsVPeriodic() ? a->VPeriod() : 0;
  const auto   wrap_to = [&](gp_Pnt2d q, const gp_Pnt2d& to) {
    if (pu > 0)
      q.SetX(q.X() + pu * std::round((to.X() - q.X()) / pu));
    if (pv > 0)
      q.SetY(q.Y() + pv * std::round((to.Y() - q.Y()) / pv));
    return q;
  };
  struct Carried
  {
    TopoDS_Edge               e;
    occ::handle<Geom2d_Curve> pc;
    double                    tol;
  };
  std::vector<Carried> out;
  const TopoDS_Face    ff = TopoDS::Face(f.Oriented(TopAbs_FORWARD));
  for (TopoDS_Iterator w(f.Oriented(TopAbs_FORWARD)); w.More(); w.Next())
  {
    bool     any = false;
    gp_Pnt2d start, end;
    for (BRepTools_WireExplorer x(TopoDS::Wire(w.Value()), ff); x.More(); x.Next())
    {
      const TopoDS_Edge& e = x.Current();
      double             c0, c1;
      const occ::handle<Geom2d_Curve> pc = BRep_Tool::CurveOnSurface(e, ff, c0, c1);
      // (Closed on `s` when another face on `s` also holds it, as 2ada6f's two halves do: a seam only if twice in `f`.)
      int uses = 0;
      for (TopExp_Explorer y(f, TopAbs_EDGE); y.More(); y.Next())
        uses += y.Current().IsSame(e);
      if (pc.IsNull() || uses > 1)
        return false;
      constexpr int                 n   = 16;
      const bool                    rev = e.Orientation() == TopAbs_REVERSED;
      NCollection_Array1<gp_Pnt2d> uv(1, n + 1);
      NCollection_Array1<double>   ts(1, n + 1);
      for (int k = 0; k <= n; ++k)
      {
        const int i = rev ? n - k : k;
        ts(i + 1)   = c0 + (c1 - c0) * i / n;
        const gp_Pnt2d p = pc->Value(ts(i + 1));
        gp_Pnt2d       q = sa->ValueOfUV(s->Value(p.X(), p.Y()), tol);
        if (k > 0)
          q = wrap_to(q, uv(rev ? i + 2 : i));
        else if (any)
          q = wrap_to(q, end);
        uv(i + 1) = q;
      }
      Geom2dAPI_Interpolate ip(new NCollection_HArray1<gp_Pnt2d>(uv), new NCollection_HArray1<double>(ts), false, 1e-12);
      ip.Perform();
      if (!ip.IsDone())
        return false;
      const occ::handle<Geom2d_Curve> c(ip.Curve());
      double                          dev = 0, off = BRep_Tool::Tolerance(e);
      const bool                      deg = BRep_Tool::Degenerated(e);
      const BRepAdaptor_Curve         c3 = deg ? BRepAdaptor_Curve() : BRepAdaptor_Curve(e);
      for (int k = 0; k < 64; ++k)
      {
        const double   t = c0 + (c1 - c0) * (k + 0.37) / 64;
        const gp_Pnt2d p = pc->Value(t), q = c->Value(t);
        const gp_Pnt   on = a->Value(q.X(), q.Y());
        dev = std::max(dev, on.Distance(s->Value(p.X(), p.Y())));
        if (!deg)
          off = std::max(off, on.Transformed(loc.Transformation()).Distance(c3.Value(t)));
      }
      if (dev > tol)
        return false;
      if (!any)
        start = uv(rev ? n + 1 : 1);
      end = uv(rev ? 1 : n + 1);
      any = true;
      out.push_back({e, c, off > BRep_Tool::Tolerance(e) ? 1.5 * off : off});
    }
    if (!any || wrap_to(start, end).Distance(start) > 1e-9)
      return false;
  }
  BRep_Builder b;
  for (const Carried& c : out)
  {
    b.UpdateEdge(c.e, c.pc, nf, c.tol);
    double c0, c1;
    BRep_Tool::Range(c.e, c0, c1);
    for (const auto& [v, t] : {std::pair{TopExp::FirstVertex(c.e), c0}, std::pair{TopExp::LastVertex(c.e), c1}})
    {
      const gp_Pnt2d q = c.pc->Value(t);
      const double   d = a->Value(q.X(), q.Y()).Transformed(loc.Transformation()).Distance(BRep_Tool::Pnt(v));
      if (d > BRep_Tool::Tolerance(v))
        b.UpdateVertex(v, d);
    }
  }
  if (BRepCheck_Analyzer(nf).IsValid())
    return true;
  for (const Carried& c : out)
    b.UpdateEdge(c.e, occ::handle<Geom2d_Curve>(), nf, 0);
  return false;
}

// B-spline faces that are a plane, cylinder, cone, sphere or torus within `tol` (an IGES writer's rational torus
// quarters, live's o-ring), rebuilt on that surface: their edges kept, pcurves projected. `fitted` (live's import): the
// surface its least-squares fit (fit_analytic), the pcurves carried over. `reshape` maps them.
TopoDS_Shape bspline_faces_analytic(const TopoDS_Shape& shape, double tol, bool fitted, const occ::handle<BRepTools_ReShape>& reshape)
{
  const auto bspline = [](const occ::handle<Geom_Surface>& s) {
    return !s.IsNull() && (s->IsKind(STANDARD_TYPE(Geom_BSplineSurface)) || s->IsKind(STANDARD_TYPE(Geom_BezierSurface)));
  };
  // (`fitted`: each surface, and its copies (an IGES or fuzzed STEP's pieces of one), fitted once over all their faces'
  // span, so that those faces take one surface and merge.)
  struct Fit
  {
    occ::handle<Geom_Surface> s, a;
    std::array<double, 4>     span;
    double                    gap = -1;
  };
  std::vector<Fit> fits;
  const auto       fit_of = [&](const occ::handle<Geom_Surface>& s) -> Fit* {
    for (Fit& x : fits)
      if (x.s == s || same_bspline_surface(x.s, s, 1e-9))
        return &x;
    return nullptr;
  };
  for (TopExp_Explorer e(shape, TopAbs_FACE); fitted && e.More(); e.Next())
  {
    const TopoDS_Face&              f = TopoDS::Face(e.Current());
    const occ::handle<Geom_Surface> s = BRep_Tool::Surface(f);
    if (!bspline(s))
      continue;
    double u0, u1, v0, v1;
    BRepTools::UVBounds(f, u0, u1, v0, v1);
    if (Fit* x = fit_of(s))
      x->span = {std::min(x->span[0], u0), std::max(x->span[1], u1), std::min(x->span[2], v0), std::max(x->span[3], v1)};
    else
      fits.push_back({s, nullptr, {u0, u1, v0, v1}});
  }
  bool any = false;
  for (TopExp_Explorer e(shape, TopAbs_FACE); e.More(); e.Next())
  {
    const TopoDS_Face&              f = TopoDS::Face(e.Current());
    TopLoc_Location                 loc;
    const occ::handle<Geom_Surface> s = BRep_Tool::Surface(f, loc);
    if (!bspline(s) || reshape->IsRecorded(f))
      continue;
    occ::handle<Geom_Surface> a;
    double                    gap = 0;
    if (fitted)
    {
      Fit* x = fit_of(s);
      if (!x)
        continue;
      if (x->gap < 0)
        x->a = fit_analytic(x->s, x->span[0], x->span[1], x->span[2], x->span[3], tol, x->gap);
      // (A copy each: faces sharing one surface would share their edges' pcurves on it.)
      a   = x->a.IsNull() ? nullptr : occ::down_cast<Geom_Surface>(x->a->Copy());
      gap = x->gap;
    }
    else
    {
      GeomConvert_SurfToAnaSurf conv(s);
      a   = conv.ConvertToAnalytical(tol);
      gap = conv.Gap();
    }
    if (a.IsNull() || gap > tol)
      continue;
    // The same side out: the new surface's normal against the old one's at the face's middle.
    double u0, u1, v0, v1;
    BRepTools::UVBounds(f, u0, u1, v0, v1);
    gp_Pnt p;
    gp_Vec du, dv;
    s->D1((u0 + u1) / 2, (v0 + v1) / 2, p, du, dv);
    const occ::handle<ShapeAnalysis_Surface> sa = new ShapeAnalysis_Surface(a);
    const gp_Pnt2d                           uv = sa->ValueOfUV(p, tol);
    gp_Pnt                                   q;
    gp_Vec                                   au, av;
    a->D1(uv.X(), uv.Y(), q, au, av);
    const bool   flip = du.Crossed(dv).Dot(au.Crossed(av)) < 0;
    BRep_Builder b;
    TopoDS_Face  nf;
    b.MakeFace(nf, a, loc, std::max(BRep_Tool::Tolerance(f), gap));
    for (TopoDS_Iterator w(f.Oriented(TopAbs_FORWARD)); w.More(); w.Next())
      b.Add(nf, flip ? w.Value().Reversed() : w.Value());
    TopoDS_Face out = nf;
    if (!fitted || !carry_pcurves(f, s, a, loc, 2 * tol, nf))
    {
      ShapeFix_Face fix(nf);
      fix.FixOrientationMode() = 0;
      fix.Perform();
      out = fix.Face();
    }
    if (flip)
      out.Reverse();
    if (f.Orientation() == TopAbs_REVERSED)
      out.Reverse();
    reshape->Replace(f, out);
    any = true;
  }
  return any ? reshape->Apply(shape) : shape;
}

// Whether two faces lie on one plane, or (`periodic`) one cylinder, cone, sphere or torus (the cheap test before a merge).
// Two copies of one B-spline surface (an IGES writer's pieces of a periodic one, each its own entity).
bool same_bspline_surface(const occ::handle<Geom_Surface>& a, const occ::handle<Geom_Surface>& b, double tol)
{
  const auto p = occ::down_cast<Geom_BSplineSurface>(a), q = occ::down_cast<Geom_BSplineSurface>(b);
  if (p.IsNull() || q.IsNull() || p->UDegree() != q->UDegree() || p->VDegree() != q->VDegree() || p->NbUPoles() != q->NbUPoles() || p->NbVPoles() != q->NbVPoles() ||
      p->NbUKnots() != q->NbUKnots() || p->NbVKnots() != q->NbVKnots())
    return false;
  for (int i = 1; i <= p->NbUKnots(); ++i)
    if (std::abs(p->UKnot(i) - q->UKnot(i)) > 1e-12 || p->UMultiplicity(i) != q->UMultiplicity(i))
      return false;
  for (int i = 1; i <= p->NbVKnots(); ++i)
    if (std::abs(p->VKnot(i) - q->VKnot(i)) > 1e-12 || p->VMultiplicity(i) != q->VMultiplicity(i))
      return false;
  for (int i = 1; i <= p->NbUPoles(); ++i)
    for (int j = 1; j <= p->NbVPoles(); ++j)
      if (p->Pole(i, j).Distance(q->Pole(i, j)) > tol || std::abs(p->Weight(i, j) - q->Weight(i, j)) > 1e-12)
        return false;
  return true;
}

occ::handle<Geom_Surface> untrimmed(occ::handle<Geom_Surface> s)
{
  while (const auto t = occ::down_cast<Geom_RectangularTrimmedSurface>(s))
    s = t->BasisSurface();
  return s;
}

// A cylinder, cone, sphere or torus a face is on through a trim (a STEP reader's): the whole surface, else null.
occ::handle<Geom_Surface> round_under_trim(const occ::handle<Geom_Surface>& s)
{
  const occ::handle<Geom_Surface> b = untrimmed(s);
  return b != s && occ::down_cast<Geom_ElementarySurface>(b) && !occ::down_cast<Geom_Plane>(b) ? b : occ::handle<Geom_Surface>();
}

// Two copies of one torus, parametrised alike (an IGES writer's quarters of a fillet's: pulley02-maxwell).
bool same_torus(const occ::handle<Geom_Surface>& a, const occ::handle<Geom_Surface>& b, double tol)
{
  const auto p = occ::down_cast<Geom_ToroidalSurface>(untrimmed(a)), q = occ::down_cast<Geom_ToroidalSurface>(untrimmed(b));
  if (p.IsNull() || q.IsNull())
    return false;
  const gp_Ax3 &x = p->Position(), &y = q->Position();
  constexpr double ang = 1e-9;
  return x.Location().Distance(y.Location()) < tol && x.Direction().IsEqual(y.Direction(), ang) && x.XDirection().IsEqual(y.XDirection(), ang) &&
         x.YDirection().IsEqual(y.YDirection(), ang) && std::abs(p->MajorRadius() - q->MajorRadius()) < tol && std::abs(p->MinorRadius() - q->MinorRadius()) < tol;
}

// Adjacent faces on copies of one B-spline surface or torus put on one of them (UnifySameDomain merges B-spline faces
// only on one surface, tori only so: its IntPatch test has no torus-torus case), and faces on a trimmed cylinder, cone, sphere or torus on the whole one (merge_cylinder_bands takes
// only those): each face's pcurves registered on it, an edge where two pieces meet across the surface's period a seam
// with both. In place: `shape` is a copy of the part's.
bool share_bspline_surfaces(const TopoDS_Shape& shape)
{
  ShapeIMap fmap;
  TopExp::MapShapes(shape, TopAbs_FACE, fmap);
  ShapeAncMap ef;
  TopExp::MapShapesAndAncestors(shape, TopAbs_EDGE, TopAbs_FACE, ef);
  std::vector<int> parent(fmap.Extent() + 1);
  std::iota(parent.begin(), parent.end(), 0);
  std::function<int(int)> root = [&](int x) { return parent[x] == x ? x : parent[x] = root(parent[x]); };
  auto surface = [](const TopoDS_Shape& f, TopLoc_Location& l) { return BRep_Tool::Surface(TopoDS::Face(f), l); };
  bool any = false;
  for (int i = 1; i <= ef.Extent(); ++i)
  {
    const auto& fs = ef(i);
    if (fs.Extent() != 2 || fs.First().IsSame(fs.Last()))
      continue;
    TopLoc_Location la, lb;
    const auto      ga = surface(fs.First(), la), gb = surface(fs.Last(), lb);
    if (ga == gb || !la.IsEqual(lb) || !(same_bspline_surface(ga, gb, 1e-9) || same_torus(ga, gb, 1e-9)))
      continue;
    parent[root(fmap.FindIndex(fs.Last()))] = root(fmap.FindIndex(fs.First()));
    any = true;
  }
  std::vector<bool> trimmed(parent.size(), false);
  for (int i = 1; i <= fmap.Extent(); ++i)
  {
    TopLoc_Location l;
    trimmed[(size_t)i] = !round_under_trim(surface(fmap(i), l)).IsNull();
    any                = any || trimmed[(size_t)i];
  }
  if (!any)
    return false;
  BRep_Builder b;
  // Per edge, the pcurve already on the group's surface and the edge's orientation in that face.
  std::map<std::pair<const TopoDS_TShape*, const Geom_Surface*>, std::pair<occ::handle<Geom2d_Curve>, TopAbs_Orientation>> on;
  std::vector<int> size(parent.size(), 0), order;
  for (int i = 1; i <= fmap.Extent(); ++i)
    ++size[(size_t)root(i)];
  // Each group's own face first (its pcurves are on the surface already).
  for (int pass = 0; pass < 2; ++pass)
    for (int i = 1; i <= fmap.Extent(); ++i)
      if ((size[(size_t)root(i)] > 1 || trimmed[(size_t)i]) && (root(i) == i) == (pass == 0))
        order.push_back(i);
  for (const int i : order)
  {
    const int r = root(i);
    TopLoc_Location lr, lf;
    occ::handle<Geom_Surface> rep = surface(fmap(r), lr);
    // (On its own copy of the whole surface: a neighbour on the same one may run its curves from another start. A group's
    // first face's copy, the others then on it.)
    if (const auto whole = round_under_trim(rep); !whole.IsNull())
      rep = occ::down_cast<Geom_Surface>(whole->Copy());
    // (Forward: a seam's two curves read as the edge's orientation in it says, as they're put back.)
    const TopoDS_Face               f   = TopoDS::Face(fmap(i).Oriented(TopAbs_FORWARD));
    const occ::handle<Geom_Surface> own = surface(f, lf);
    // This face's pcurves on its own surface, read before it changes.
    std::vector<std::tuple<TopoDS_Edge, occ::handle<Geom2d_Curve>, occ::handle<Geom2d_Curve>, double, double>> curves;
    for (TopExp_Explorer e(f, TopAbs_EDGE); e.More(); e.Next())
    {
      const TopoDS_Edge ed = TopoDS::Edge(e.Current());
      double            f0, f1;
      const auto        c  = BRep_Tool::CurveOnSurface(ed, f, f0, f1);
      const auto        c2 = BRep_Tool::IsClosed(ed, f) ? BRep_Tool::CurveOnSurface(TopoDS::Edge(ed.Reversed()), f, f0, f1) : occ::handle<Geom2d_Curve>();
      if (c.IsNull())
        return false;
      curves.emplace_back(ed, c, c2, f0, f1);
    }
    if (own != rep)
      b.UpdateFace(f, rep, lr, BRep_Tool::Tolerance(f));
    for (const auto& [ed, c, c2, f0, f1] : curves)
    {
      const double tol = BRep_Tool::Tolerance(ed);
      if (!c2.IsNull())
      {
        // A seam of this face already: both on the group's surface.
        b.UpdateEdge(ed, ed.Orientation() == TopAbs_FORWARD ? c : c2, ed.Orientation() == TopAbs_FORWARD ? c2 : c, rep, lr, tol);
        b.Range(ed, rep, lr, f0, f1);
        continue;
      }
      const auto key = std::make_pair(ed.TShape().get(), rep.get());
      auto       it  = on.find(key);
      if (it == on.end())
      {
        // (With its own range: a STEP edge's curve on a face needn't run over its 3D curve's.)
        b.UpdateEdge(ed, c, rep, lr, tol);
        b.Range(ed, rep, lr, f0, f1);
        on[key] = {c, ed.Orientation()};
        continue;
      }
      // Met before from another piece: the same place in (u, v), or across the period (a seam of the merged face).
      const auto& [other, oo] = it->second;
      const double m          = (f0 + f1) / 2;
      if (other->Value(m).Distance(c->Value(m)) <= 1e-9)
        continue;
      const bool first = oo == TopAbs_FORWARD;
      b.UpdateEdge(ed, first ? other : c, first ? c : other, rep, lr, tol);
    }
  }
  return true;
}

bool same_surface(const TopoDS_Face& a, const TopoDS_Face& b, bool periodic)
{
  if (periodic)
  {
    // One surface (pieces of one B-spline put on it: share_bspline_surfaces).
    TopLoc_Location la, lb;
    const auto      ga = BRep_Tool::Surface(a, la), gb = BRep_Tool::Surface(b, lb);
    if (!ga.IsNull() && ga == gb && la.IsEqual(lb))
      return true;
  }
  const BRepAdaptor_Surface sa(a, false), sb(b, false);
  if (sa.GetType() != sb.GetType() || (!periodic && sa.GetType() != GeomAbs_Plane))
    return false;
  constexpr double tol = 1e-7, ang = 1e-9;
  switch (sa.GetType())
  {
    case GeomAbs_Plane:
    {
      const gp_Pln p = sa.Plane(), q = sb.Plane();
      return p.Axis().Direction().IsParallel(q.Axis().Direction(), ang) && p.Distance(q.Location()) < tol;
    }
    case GeomAbs_Cylinder:
    {
      const gp_Cylinder p = sa.Cylinder(), q = sb.Cylinder();
      return std::abs(p.Radius() - q.Radius()) < tol && p.Axis().IsCoaxial(q.Axis(), ang, tol);
    }
    case GeomAbs_Cone:
    {
      const gp_Cone p = sa.Cone(), q = sb.Cone();
      return p.Apex().Distance(q.Apex()) < tol && std::abs(p.SemiAngle() - q.SemiAngle()) < ang && p.Axis().Direction().IsParallel(q.Axis().Direction(), ang);
    }
    case GeomAbs_Sphere:
      return sa.Sphere().Location().Distance(sb.Sphere().Location()) < tol && std::abs(sa.Sphere().Radius() - sb.Sphere().Radius()) < tol;
    case GeomAbs_Torus:
    {
      const gp_Torus p = sa.Torus(), q = sb.Torus();
      return p.Axis().IsCoaxial(q.Axis(), ang, tol) && p.Location().Distance(q.Location()) < tol && std::abs(p.MajorRadius() - q.MajorRadius()) < tol &&
             std::abs(p.MinorRadius() - q.MinorRadius()) < tol;
    }
    default:
      return false;
  }
}
} // namespace

namespace
{
// The shape with the edges of its faces on closed surfaces (cylinders, cones, ...) copies of their own: OCCT's unify
// replaces such edges' pcurves in place, even on a face it leaves as it was, which left the part a Boolean cut (kept by
// the regeneration, sharing its edges) invalid (bool sweep seeds 3336, 3382).
TopoDS_Shape own_closed_surface_edges(const TopoDS_Shape& s, HHist& h)
{
  ShapeIMap edges;
  for (TopExp_Explorer x(s, TopAbs_FACE); x.More(); x.Next())
  {
    // (By the surface's type: a cylinder face's surface can be a trimmed one, not closed itself.)
    const TopoDS_Face&              f = TopoDS::Face(x.Current());
    const occ::handle<Geom_Surface> g = BRep_Tool::Surface(f);
    if (g.IsNull())
      continue;
    const GeomAbs_SurfaceType t = BRepAdaptor_Surface(f, false).GetType();
    if (t == GeomAbs_Cylinder || t == GeomAbs_Cone || t == GeomAbs_Sphere || t == GeomAbs_Torus || g->IsUClosed() || g->IsVClosed())
      TopExp::MapShapes(f, TopAbs_EDGE, edges);
  }
  if (edges.IsEmpty())
    return s;
  BRep_Builder                         b;
  const occ::handle<BRepTools_ReShape> rs = new BRepTools_ReShape();
  for (int i = 1; i <= edges.Extent(); ++i)
  {
    const TopoDS_Shape fw = edges(i).Oriented(TopAbs_FORWARD);
    TopoDS_Shape       c  = fw.EmptyCopied();
    for (TopoDS_Iterator v(fw); v.More(); v.Next())
      b.Add(c, v.Value());
    if (kept_edge(fw))
      mark_kept_edge(c);
    if (kept_ends(fw))
      mark_kept_ends(c);
    rs->Replace(fw, c);
  }
  const TopoDS_Shape r = rs->Apply(s);
  h                    = rs->History();
  if (t_unify_copies != nullptr)
  {
    TopExp::MapShapes(r, TopAbs_FACE, *t_unify_copies);
    for (int i = 1; i <= edges.Extent(); ++i)
      t_unify_copies->Add(rs->Value(edges(i).Oriented(TopAbs_FORWARD)));
  }
  return r;
}
} // namespace

namespace
{
// A rigid map T of face `f`'s (u, v) onto surface `s`'s, s(T(u, v)) = f's surface at (u, v) at nine points inside f:
// a shift, or a mirror where `flips` (a mirrored copy of a torus or revolved surface runs its (u, v) the other way).
bool uv_onto(const TopoDS_Face& f, const occ::handle<Geom_Surface>& s, const TopLoc_Location& sl, gp_Trsf2d& T, bool& flips)
{
  TopLoc_Location                 fl;
  const occ::handle<Geom_Surface> fs = BRep_Tool::Surface(f, fl);
  double                          u0, u1, v0, v1;
  BRepTools::UVBounds(f, u0, u1, v0, v1);
  const gp_Trsf  to_s = sl.Transformation().Inverted() * fl.Transformation();
  auto           at   = [&](double a, double b) { return gp_Pnt2d(u0 + (u1 - u0) * a, v0 + (v1 - v0) * b); };
  const gp_Pnt2d mid  = at(0.5, 0.5);
  GeomAPI_ProjectPointOnSurf pr(fs->Value(mid.X(), mid.Y()).Transformed(to_s), s);
  if (!pr.IsDone() || pr.NbPoints() == 0 || pr.LowerDistance() > 1e-7)
    return false;
  double mu, mv;
  pr.LowerDistanceParameters(mu, mv);
  for (const auto& [su, sv] : {std::pair{1, 1}, {-1, 1}, {1, -1}, {-1, -1}})
  {
    gp_Trsf2d m;
    if (su < 0 && sv < 0)
      m.SetMirror(gp::Origin2d());
    else if (su < 0)
      m.SetMirror(gp_Ax2d(gp::Origin2d(), gp_Dir2d(0, 1)));
    else if (sv < 0)
      m.SetMirror(gp_Ax2d(gp::Origin2d(), gp_Dir2d(1, 0)));
    gp_Trsf2d t;
    t.SetTranslation(mid.Transformed(m), gp_Pnt2d(mu, mv));
    const gp_Trsf2d c  = t * m;
    bool            ok = true;
    for (const double a : {0.2, 0.5, 0.8})
      for (const double b : {0.2, 0.5, 0.8})
      {
        const gp_Pnt2d p = at(a, b), q = p.Transformed(c);
        ok = ok && s->Value(q.X(), q.Y()).Distance(fs->Value(p.X(), p.Y()).Transformed(to_s)) <= 1e-7;
      }
    if (ok)
    {
      T     = c;
      flips = su * sv < 0;
      return true;
    }
  }
  return false;
}
} // namespace

OpOut op_merge_coincident_revolutions(const OcShape& s)
{
  require_non_null(s.shape, "shape");
  auto kind = [](const TopoDS_Shape& f) {
    const occ::handle<Geom_Surface> g = untrimmed(BRep_Tool::Surface(TopoDS::Face(f)));
    return g.IsNull() ? 0 : g->IsKind(STANDARD_TYPE(Geom_ToroidalSurface)) ? 1 : g->IsKind(STANDARD_TYPE(Geom_SurfaceOfRevolution)) ? 2
                     : g->IsKind(STANDARD_TYPE(Geom_CylindricalSurface))  ? 3
                                                                             : 0;
  };
  BRepBuilderAPI_Copy cp(s.shape, false, false);
  const TopoDS_Shape  c  = cp.Shape();
  HHist               hc = new BRepTools_History(to_list(std::vector<TopoDS_Shape>{s.shape}), cp);
  carry_kept_marks(s.shape, [&](const TopoDS_Shape& x) { return std::vector<TopoDS_Shape>{cp.ModifiedShape(x)}; });
  ShapeIMap faces;
  TopExp::MapShapes(c, TopAbs_FACE, faces);
  ShapeAncMap ef;
  unique_ancestors(c, TopAbs_EDGE, TopAbs_FACE, ef);
  // Each face's group (its first face's index; 0: none), and how a face moved onto the group's surface maps onto it.
  const int              n = faces.Extent();
  std::vector<int>       group(n + 1, 0);
  std::vector<bool>      moved(n + 1, false), flipped(n + 1, false);
  std::vector<gp_Trsf2d> uv(n + 1);
  // Each group's surface (the whole one under a trim: a pipe's torus is trimmed to its face) at its first face's index.
  std::vector<occ::handle<Geom_Surface>> surf(n + 1);
  std::vector<TopLoc_Location>           surf_loc(n + 1);
  bool                                   any = false;
  for (int i = 1; i <= n; ++i)
  {
    if (group[i] != 0 || kind(faces(i)) == 0)
      continue;
    group[i] = i;
    TopLoc_Location                 sl;
    const occ::handle<Geom_Surface> own = BRep_Tool::Surface(TopoDS::Face(faces(i)), sl);
    const occ::handle<Geom_Surface> S   = untrimmed(own);
    surf[i]                             = S;
    surf_loc[i]                         = sl;
    moved[i]                            = S != own;
    bool             joined             = false;
    std::vector<int> todo{i};
    while (!todo.empty())
    {
      const int f = todo.back();
      todo.pop_back();
      for (TopExp_Explorer e(faces(f), TopAbs_EDGE); e.More(); e.Next())
      {
        const ShapeList* fs = ef.Seek(e.Current());
        if (fs == nullptr || fs->Extent() != 2)
          continue;
        const int j = faces.FindIndex(fs->First().IsSame(faces(f)) ? fs->Last() : fs->First());
        if (j == 0 || group[j] != 0 || kind(faces(j)) != kind(faces(i)))
          continue;
        TopLoc_Location                 l;
        const occ::handle<Geom_Surface> js = BRep_Tool::Surface(TopoDS::Face(faces(j)), l);
        bool                            flips = false;
        if (untrimmed(js) == S && l.IsEqual(sl))
          moved[j] = js != S;
        else if (uv_onto(TopoDS::Face(faces(j)), S, sl, uv[j], flips))
          moved[j] = true;
        else
          continue;
        group[j]   = i;
        flipped[j] = flips;
        joined     = true;
        todo.push_back(j);
      }
    }
    // (A face alone stays on its own surface.)
    moved[i] = moved[i] && joined;
    any      = any || joined;
  }
  if (!any)
    return make_result({s.shape}, s.shape, nullptr);
  BRep_Builder B;
  // Per edge, its curve on the group's surface and its orientation in the face that put it there.
  std::map<std::pair<const TopoDS_TShape*, const Geom_Surface*>, std::pair<occ::handle<Geom2d_Curve>, TopAbs_Orientation>> on;
  for (int i = 1; i <= n; ++i)
  {
    if (group[i] == 0 || moved[i])
      continue;
    const TopoDS_Face f = TopoDS::Face(faces(i).Oriented(TopAbs_FORWARD));
    for (TopExp_Explorer e(f, TopAbs_EDGE); e.More(); e.Next())
    {
      const TopoDS_Edge ed = TopoDS::Edge(e.Current());
      double            a, b;
      if (!BRep_Tool::IsClosed(ed, f))
        on[{ed.TShape().get(), surf[group[i]].get()}] = {BRep_Tool::CurveOnSurface(ed, f, a, b), ed.Orientation()};
    }
  }
  occ::handle<BRepTools_ReShape>      rs = new BRepTools_ReShape;
  std::map<const TopoDS_TShape*, int> group_of;
  for (int i = 1; i <= n; ++i)
  {
    if (group[i] == 0)
      continue;
    if (!moved[i])
    {
      group_of[faces(i).TShape().get()] = group[i];
      continue;
    }
    const occ::handle<Geom_Surface>& S  = surf[group[i]];
    const TopLoc_Location&           sl = surf_loc[group[i]];
    const TopoDS_Face                f  = TopoDS::Face(faces(i).Oriented(TopAbs_FORWARD));
    TopoDS_Face                     g;
    B.MakeFace(g, S, sl, BRep_Tool::Tolerance(f));
    for (TopoDS_Iterator w(f); w.More(); w.Next())
      B.Add(g, flipped[i] ? w.Value().Reversed() : w.Value());
    g.Orientation(flipped[i] ? TopAbs_REVERSED : TopAbs_FORWARD);
    // Whole periods along the surface to meet a face already on it across an edge (the map lands a face's middle within
    // the surface's first period: the other half of a revolve met its first a turn away), the other edges seams.
    gp_Trsf2d T = uv[i];
    for (TopExp_Explorer e(f, TopAbs_EDGE); e.More(); e.Next())
    {
      const TopoDS_Edge ed = TopoDS::Edge(e.Current());
      const auto        it = on.find({ed.TShape().get(), S.get()});
      if (it == on.end() || BRep_Tool::IsClosed(ed, f))
        continue;
      double     f0, f1;
      const auto c1 = BRep_Tool::CurveOnSurface(ed, f, f0, f1);
      if (c1.IsNull())
        break;
      const double   mid = (f0 + f1) / 2;
      const gp_Pnt2d a = it->second.first->Value(mid), p = c1->Value(mid).Transformed(T);
      const double   du = S->IsUPeriodic() ? std::round((a.X() - p.X()) / S->UPeriod()) * S->UPeriod() : 0.0;
      const double   dv = S->IsVPeriodic() ? std::round((a.Y() - p.Y()) / S->VPeriod()) * S->VPeriod() : 0.0;
      gp_Trsf2d      shift;
      shift.SetTranslation(gp_Vec2d(du, dv));
      T = shift * T;
      break;
    }
    for (TopExp_Explorer e(f, TopAbs_EDGE); e.More(); e.Next())
    {
      const TopoDS_Edge ed = TopoDS::Edge(e.Current());
      double            f0, f1;
      const auto        c1 = BRep_Tool::CurveOnSurface(ed, f, f0, f1);
      if (c1.IsNull())
        return make_result({s.shape}, s.shape, nullptr);
      const occ::handle<Geom2d_Curve> m1  = occ::down_cast<Geom2d_Curve>(c1->Transformed(T));
      const TopAbs_Orientation        o   = flipped[i] ? TopAbs::Reverse(ed.Orientation()) : ed.Orientation();
      const double                    tol = BRep_Tool::Tolerance(ed);
      if (BRep_Tool::IsClosed(ed, f))
      {
        // A seam of this face: both its curves mapped.
        const auto c2 = BRep_Tool::CurveOnSurface(TopoDS::Edge(ed.Reversed()), f, f0, f1);
        if (c2.IsNull())
          return make_result({s.shape}, s.shape, nullptr);
        const occ::handle<Geom2d_Curve> m2 = occ::down_cast<Geom2d_Curve>(c2->Transformed(T));
        B.UpdateEdge(ed, o == TopAbs_FORWARD ? m1 : m2, o == TopAbs_FORWARD ? m2 : m1, S, sl, tol);
        B.Range(ed, S, sl, f0, f1);
        continue;
      }
      const auto key = std::make_pair(ed.TShape().get(), S.get());
      const auto it  = on.find(key);
      if (it == on.end())
      {
        B.UpdateEdge(ed, m1, S, sl, tol);
        B.Range(ed, S, sl, f0, f1);
        on[key] = {m1, o};
        continue;
      }
      // Met before from another face of the group: the same place in (u, v), or across the period (a seam of the merged face).
      const auto& [other, oo] = it->second;
      const double mid        = (f0 + f1) / 2;
      if (other->Value(mid).Distance(m1->Value(mid)) <= 1e-7)
        continue;
      const bool first = oo == TopAbs_FORWARD;
      B.UpdateEdge(ed, first ? other : m1, first ? m1 : other, S, sl, tol);
      B.Range(ed, S, sl, f0, f1);
    }
    rs->Replace(f, g);
    group_of[g.TShape().get()] = group[i];
  }
  const TopoDS_Shape in = rs->Apply(c);
  // Only edges between two faces of one group go, and the vertices only they reach.
  ShapeAncMap re;
  unique_ancestors(in, TopAbs_EDGE, TopAbs_FACE, re);
  auto group_at = [&](const TopoDS_Shape& f) {
    const auto it = group_of.find(f.TShape().get());
    return it == group_of.end() ? 0 : it->second;
  };
  ShapeUpgrade_UnifySameDomain u(in, true, true, false);
  ShapeIMap                    free;
  for (int i = 1; i <= re.Extent(); ++i)
  {
    const ShapeList& fs = re(i);
    const int        a  = fs.Extent() == 2 ? group_at(fs.First()) : 0;
    if (a != 0 && a == group_at(fs.Last()))
      TopExp::MapShapes(re.FindKey(i), TopAbs_VERTEX, free);
    else
      u.KeepShape(re.FindKey(i));
  }
  ShapeIMap vs;
  TopExp::MapShapes(in, TopAbs_VERTEX, vs);
  for (int i = 1; i <= vs.Extent(); ++i)
    if (!free.Contains(vs(i)))
      u.KeepShape(vs(i));
  keep_marked_edges(u, in);
  u.Build();
  carry_kept_marks(in, u);
  if (!BRepCheck_Analyzer(u.Shape()).IsValid())
    return make_result({s.shape}, s.shape, nullptr);
  HHist hist = new BRepTools_History();
  hist->Merge(hc);
  if (!rs->History().IsNull())
    hist->Merge(rs->History());
  if (!u.History().IsNull())
    hist->Merge(u.History());
  return make_result({s.shape}, u.Shape(), hist.get());
}

// Every face on a cylinder, cone, sphere or torus bounded, its seams left out, by loops that close (each vertex begins
// as many of its edges as it ends): a Parasolid face has no seams (a cylinder merged across a thread's helix pieces is
// bounded through its seam: NIST's cap screw).
bool closes_without_seams(const TopoDS_Shape& s)
{
  for (TopExp_Explorer fx(s, TopAbs_FACE); fx.More(); fx.Next())
  {
    const TopoDS_Face& f    = TopoDS::Face(fx.Current());
    const auto         type = BRepAdaptor_Surface(f, false).GetType();
    if (type != GeomAbs_Cylinder && type != GeomAbs_Cone && type != GeomAbs_Sphere && type != GeomAbs_Torus)
      continue;
    NCollection_DataMap<TopoDS_Shape, int, TopTools_ShapeMapHasher> balance;
    for (TopExp_Explorer ee(f, TopAbs_EDGE); ee.More(); ee.Next())
    {
      const TopoDS_Edge& e = TopoDS::Edge(ee.Current());
      if (BRep_Tool::Degenerated(e) || BRep_Tool::IsClosed(e, f))
        continue;
      const TopoDS_Vertex a = TopExp::FirstVertex(e, true), b = TopExp::LastVertex(e, true);
      if (a.IsNull() || b.IsNull())
        return false;
      if (!balance.IsBound(a))
        balance.Bind(a, 0);
      if (!balance.IsBound(b))
        balance.Bind(b, 0);
      ++balance.ChangeFind(a);
      --balance.ChangeFind(b);
    }
    for (NCollection_DataMap<TopoDS_Shape, int, TopTools_ShapeMapHasher>::Iterator it(balance); it.More(); it.Next())
      if (it.Value() != 0)
        return false;
  }
  return true;
}

MergedFaces merge_same_surface_faces(const OcShape& s, bool periodic, rust::Slice<const uint32_t> styled_faces)
{
  require_non_null(s.shape, "shape");
  const ShapeIMap& fm = s.map(TopAbs_FACE);
  auto             as_is = [&] {
    MergedFaces out;
    out.shape = wrap(s.shape);
    for (int i = 0; i < fm.Extent(); ++i)
      out.face_map.push_back((uint32_t)i);
    return out;
  };
  // Revolved faces as the surfaces they are (periodic: IGES); the faces' map goes through it.
  TopoDS_Shape                        shape     = s.shape;
  occ::handle<RevolutionToElementary> rev       = new RevolutionToElementary;
  BRepTools_Modifier                  mod;
  bool                                converted = false;
  if (periodic)
  {
    bool any_rev = false;
    for (int i = 1; i <= fm.Extent() && !any_rev; ++i)
      any_rev = RevolutionToElementary::revolution(BRep_Tool::Surface(TopoDS::Face(fm(i))));
    if (any_rev)
    {
      mod.Init(shape);
      mod.Perform(rev);
      if (mod.IsDone() && BRepCheck_Analyzer(mod.ModifiedShape(shape)).IsValid())
      {
        shape     = mod.ModifiedShape(shape);
        converted = true;
      }
    }
  }
  // B-spline faces on analytic surfaces (IGES too), within live's import tolerance (IMPORT_ANALYTIC_GAP).
  const occ::handle<BRepTools_ReShape> reshape = new BRepTools_ReShape;
  bool                                 rebuilt = false;
  if (periodic)
  {
    const TopoDS_Shape r = bspline_faces_analytic(shape, legacy_import_analytic() ? 1e-7 : IMPORT_ANALYTIC_GAP, !legacy_import_analytic(), reshape);
    if (!r.IsSame(shape) && BRepCheck_Analyzer(r).IsValid())
    {
      shape   = r;
      rebuilt = true;
    }
  }
  // Pieces of one B-spline surface or torus on one (on a copy: the part as read stays as it is).
  std::unique_ptr<BRepBuilderAPI_Copy> copy;
  if (periodic)
  {
    auto c = std::make_unique<BRepBuilderAPI_Copy>(shape, false);
    if (share_bspline_surfaces(c->Shape()) && BRepCheck_Analyzer(c->Shape()).IsValid())
    {
      shape = c->Shape();
      copy  = std::move(c);
    }
  }
  auto converted_face = [&](const TopoDS_Shape& f) {
    TopoDS_Shape g = converted ? mod.ModifiedShape(f) : f;
    g              = rebuilt ? reshape->Value(g) : g;
    return copy ? copy->Modified(g).First() : g;
  };
  ShapeAncMap ef;
  TopExp::MapShapesAndAncestors(shape, TopAbs_EDGE, TopAbs_FACE, ef);
  // Faces with a colour of their own keep their edges (live import-fidelity-1123: the USB-C's 140 styled faces).
  NCollection_Map<TopoDS_Shape, TopTools_ShapeMapHasher> styled;
  for (const uint32_t k : styled_faces)
    if ((int)k < fm.Extent())
      styled.Add(converted_face(fm((int)k + 1)));
  // Only across edges between faces on one analytic surface: the others kept (a healed thread's B-spline faces merged
  // into one whose boundary doesn't close).
  bool                                                   any = false;
  NCollection_Map<TopoDS_Shape, TopTools_ShapeMapHasher> keep;
  for (int i = 1; i <= ef.Extent(); ++i)
  {
    const auto& faces = ef(i);
    const bool  merge = faces.Extent() == 2 && !faces.First().IsSame(faces.Last()) && same_surface(TopoDS::Face(faces.First()), TopoDS::Face(faces.Last()), periodic) && !styled.Contains(faces.First()) && !styled.Contains(faces.Last());
    any               = any || merge;
    if (!merge)
      keep.Add(ef.FindKey(i));
  }
  if (!any && !converted && !rebuilt && !copy)
    return as_is();
  ShapeUpgrade_UnifySameDomain u(shape, true, true, false);
  u.KeepShapes(keep);
  keep_marked_edges(u, shape);
  if (any)
  {
    u.Build();
    carry_kept_marks(shape, u);
  }
  // (A merge that leaves a face it can't close: the part as read.)
  const TopoDS_Shape merged = any ? u.Shape() : shape;
  if (!BRepCheck_Analyzer(merged).IsValid())
    return as_is();
  // A whole torus or sphere merged into a face with no boundary at all: made again with its seams (the volume reads
  // nothing without them), the solid turned outward.
  const occ::handle<BRepTools_ReShape> whole  = new BRepTools_ReShape;
  bool                                 remade = false;
  for (TopExp_Explorer e(merged, TopAbs_FACE); e.More(); e.Next())
  {
    const TopoDS_Face& f = TopoDS::Face(e.Current());
    if (TopoDS_Iterator(f).More() || whole->IsRecorded(f))
      continue;
    TopLoc_Location                 loc;
    const occ::handle<Geom_Surface> g = BRep_Tool::Surface(f, loc);
    BRepBuilderAPI_MakeFace         mf(g, BRep_Tool::Tolerance(f));
    if (!mf.IsDone())
      return as_is();
    TopoDS_Face nf = mf.Face();
    nf.Location(loc);
    nf.Orientation(f.Orientation());
    whole->Replace(f, nf);
    remade = true;
  }
  TopoDS_Shape result = merged;
  if (remade)
  {
    result = whole->Apply(result);
    for (TopExp_Explorer e(result, TopAbs_SOLID); e.More(); e.Next())
    {
      TopoDS_Solid so = TopoDS::Solid(e.Current());
      BRepLib::OrientClosedSolid(so);
    }
    if (!BRepCheck_Analyzer(result).IsValid())
      return as_is();
  }
  // A loop the merged faces' old seam left in two pieces of one curve: one edge again (c2-fan-blade-sweep's STEP: 120
  // edges for live's 119).
  HHist joined;
  if (periodic && any)
  {
    const TopoDS_Shape j = join_loop_pieces(result, joined);
    if (!j.IsSame(result) && BRepCheck_Analyzer(j).IsValid())
      result = j;
    else
      joined.Nullify();
  }
  // Pieces whose curves on the faces run over other ranges than their 3D curve (a STEP edge's needn't be the same:
  // join_loop_pieces leaves those): on a copy whose edges take their curve's range, joined if that comes out valid
  // with fewer edges (c2-fan-blade-sweep's blade, 120 edges for live's 119). `ranged_face`: a face's copy and join.
  NCollection_DataMap<TopoDS_Shape, TopoDS_Shape, TopTools_ShapeMapHasher> ranged_face;
  if (periodic && any)
  {
    BRepBuilderAPI_Copy ranged(result, true, false);
    for (TopExp_Explorer e(ranged.Shape(), TopAbs_EDGE); e.More(); e.Next())
    {
      const TopoDS_Edge& x = TopoDS::Edge(e.Current());
      if (BRep_Tool::SameRange(x) && BRep_Tool::SameParameter(x))
        continue;
      BRepLib::SameRange(x);
      BRepLib::SameParameter(x, Precision::Confusion());
    }
    HHist              again;
    const TopoDS_Shape j = join_loop_pieces(ranged.Shape(), again, true);
    ShapeIMap          before, after;
    TopExp::MapShapes(result, TopAbs_EDGE, before);
    TopExp::MapShapes(j, TopAbs_EDGE, after);
    if (!j.IsSame(ranged.Shape()) && after.Extent() < before.Extent() && BRepCheck_Analyzer(j).IsValid())
    {
      for (TopExp_Explorer f(result, TopAbs_FACE); f.More(); f.Next())
      {
        TopoDS_Shape x = ranged.ModifiedShape(f.Current());
        if (!again.IsNull() && !again->Modified(x).IsEmpty())
          x = again->Modified(x).First();
        ranged_face.Bind(f.Current(), x);
      }
      result = j;
    }
  }
  // Two bands of one cylinder meeting at a full ring, their seams apart (a STEP writer's pieces of one face: the PEM
  // FH4 stud's shank, c2-gamma-imported): one face, as live's.
  HHist bands;
  if (periodic)
  {
    const TopoDS_Shape b = merge_cylinder_bands(result, bands);
    if (!b.IsSame(result))
      result = b;
    else
      bands.Nullify();
  }
  // A merged periodic face Parasolid couldn't bound: the part merged across planes only.
  if (periodic && !closes_without_seams(result) && closes_without_seams(s.shape))
    return merge_same_surface_faces(s, false, styled_faces);
  MergedFaces out;
  out.shape = wrap(result);
  ShapeIMap nm;
  TopExp::MapShapes(result, TopAbs_FACE, nm);
  const occ::handle<BRepTools_History> h = any ? u.History() : occ::handle<BRepTools_History>();
  for (int i = 1; i <= fm.Extent(); ++i)
  {
    TopoDS_Shape f = converted_face(fm(i));
    if (!h.IsNull() && !h->Modified(f).IsEmpty())
      f = h->Modified(f).First();
    f = whole->Value(f);
    if (!joined.IsNull() && !joined->Modified(f).IsEmpty())
      f = joined->Modified(f).First();
    if (const TopoDS_Shape* r = ranged_face.Seek(f))
      f = *r;
    if (!bands.IsNull() && !bands->Modified(f).IsEmpty())
      f = bands->Modified(f).First();
    const int k = nm.FindIndex(f);
    out.face_map.push_back(k > 0 ? (uint32_t)(k - 1) : UINT32_MAX);
  }
  return out;
}

OpOut op_unify(const OcShape& s)
{
  require_non_null(s.shape, "shape");
  // Known to have nothing to merge (an earlier unify found nothing), or
  // where to look (a local Boolean's result: UnifyScope).
  const std::vector<const OcShape*> srcs{&s};
  if (s.myUnifyClean && unify_local_on())
  {
    t_unify_path          = "known";
    OpOut r              = make_result({s.shape}, s.shape, nullptr, &srcs);
    inherit_face_boxes(s, *r.shape);
    r.shape->myUnifyClean = true;
    return r;
  }
  const UnifyScope* sc = unify_local_on() ? s.myUnifyScope.get() : nullptr;
  t_unify_path         = sc != nullptr ? "scoped" : "whole";
  dump_op("unify", s.shape, {}, sc != nullptr ? "unify scoped" : "unify whole");
  HHist        hist;
  bool         clean = false;
  TopoDS_Shape res;
  ShapeIMap    copies;
  try
  {
    struct InputValid
    {
      explicit InputValid(bool v, ShapeIMap* c)
      {
        t_unify_input_valid = v;
        t_unify_copies      = c;
      }
      ~InputValid()
      {
        t_unify_input_valid = false;
        t_unify_copies      = nullptr;
      }
    } const input_valid(s.myCheckedValid, &copies);
    res = unify_keeping_inputs(s.shape, hist, sc, &clean, s.myInputVertices.get());
  }
  catch (const Standard_Failure& f)
  {
    // (USD building a wire that never closes, bounded by OCCT patch 0032 (an invalid thread's faces, c2-config-parts-
    // screws' Revolve 9: 15 GB): nothing merged, the shape as it came.)
    if (std::string(f.GetMessageString()) != "noshape: a wire that never closes")
      throw;
    res   = s.shape;
    hist  = HHist();
    clean = false;
  }
  // A face the unify made or re-bounded (new, or with an edge new to the shape) that isn't valid on its own: nothing
  // merged, the shape as it came (c2-lora-enclosure-ribs' Battery Remove: a plane of 28 edges invalid, the cut valid).
  // An invalid shape merges as USD does (an_invalid_fuse_result_unifies_as_usd). (Faces and edges only copied by
  // own_closed_surface_edges are the shape's own: checked, they were 295 ms of hat15's Mac mini union, 0.4.97's 0.)
  if (!res.IsSame(s.shape))
  {
    const KernelTimer check("unify.check");
    ShapeIMap         had_f, had_e;
    TopExp::MapShapes(s.shape, TopAbs_FACE, had_f);
    TopExp::MapShapes(s.shape, TopAbs_EDGE, had_e);
    const auto had = [&](const ShapeIMap& m, const TopoDS_Shape& x) { return m.Contains(x) || copies.Contains(x); };
    std::vector<TopoDS_Shape> changed;
    for (TopExp_Explorer x(res, TopAbs_FACE); x.More(); x.Next())
    {
      bool is = !had(had_f, x.Current());
      for (TopExp_Explorer e(x.Current(), TopAbs_EDGE); e.More() && !is; e.Next())
        is = !had(had_e, e.Current());
      if (is)
        changed.push_back(x.Current());
    }
    // (On all threads: cf-drive-train-generator's 14 unifies checked 0.7 s of faces one by one.)
    std::atomic<bool> ok{true};
    BudgetHold        hold;
    OSD_Parallel::For(0, static_cast<int>(changed.size()), [&](int i) {
      const TopoDS_Face& f = TopoDS::Face(changed[static_cast<size_t>(i)]);
      if (ok.load(std::memory_order_relaxed) && !planar_valid(f) && !BRepCheck_Analyzer(f).IsValid())
        ok.store(false, std::memory_order_relaxed);
    });
    if (!ok.load() && BRepCheck_Analyzer(s.shape).IsValid())
    {
      res   = s.shape;
      hist  = HHist();
      clean = false;
    }
  }
  std::unique_ptr<KernelTimer> lap = std::make_unique<KernelTimer>("unify.result");
  OpOut        r     = make_result({s.shape}, res, hist.get(), &srcs);
  r.shape->myUnifyClean = clean;
  lap = std::make_unique<KernelTimer>("unify.boxes");
  inherit_face_boxes(s, *r.shape);
  // The caller keeps the input when nothing merged: it knows too.
  if (clean && res.IsSame(s.shape))
    s.myUnifyClean = true;
  return r;
}

// Whether every face of a body takes a mesh: a loop that leaves its face and comes back within a vertex's tolerance
// passes BRepCheck and doesn't.
static bool meshes_whole(const TopoDS_Shape& s)
{
  Bnd_Box box;
  BRepBndLib::Add(s, box, false);
  if (box.IsVoid())
    return false;
  BRepBuilderAPI_Copy   copy(s, false, false);
  IMeshTools_Parameters p;
  p.Deflection = 1e-3 * std::sqrt(box.SquareExtent());
  p.Angle      = 0.3;
  p.InParallel = bop_parallel();
  BRepMesh_IncrementalMesh mesh(copy.Shape(), p);
  return (mesh.GetStatusFlags() & (IMeshData_OpenWire | IMeshData_SelfIntersectingWire | IMeshData_Failure)) == 0;
}

static int solids_in(const TopoDS_Shape& s)
{
  int n = 0;
  for (TopExp_Explorer e(s, TopAbs_SOLID); e.More(); e.Next())
    ++n;
  return n;
}

// The regions between shapes, built at `scale` times their size. Null, with `why`, where OCCT finds none.
static TopoDS_Shape volumes_between(const std::vector<TopoDS_Shape>& shapes, double scale, HHist& hist, std::string& why)
{
  std::vector<TopoDS_Shape>     in = shapes;
  std::unique_ptr<ScaledInputs> sc;
  if (scale != 1.0)
  {
    sc = std::make_unique<ScaledInputs>(scale);
    for (TopoDS_Shape& x : in)
      x = sc->scale(x);
  }
  BOPAlgo_MakerVolume mv;
  mv.SetArguments(to_list(in));
  mv.SetIntersect(true);
  mv.SetRunParallel(bop_parallel());
  mv.Perform();
  if (mv.HasErrors())
    why = "enclose failed: " + algo_errors(mv);
  else if (solids_in(mv.Shape()) == 0)
    why = "selections do not enclose a region";
  if (!why.empty())
    return {};
  hist = new BRepTools_History(to_list(in), mv);
  if (!sc)
    return mv.Shape();
  const TopoDS_Shape res   = sc->unscale(mv.Shape(), hist);
  HHist              whole = sc->hist;
  whole->Merge(hist);
  hist = whole;
  return res;
}

OpOut op_enclose(const OcShapeList& shapes)
{
  if (shapes.items.empty())
    fail_invalid("enclose needs shapes");
  check_all(shapes.items, "enclose input");
  HHist              hist;
  std::string        why;
  const TopoDS_Shape res = volumes_between(shapes.items, 1.0, hist, why);
  if (res.IsNull())
    fail_op(why);
  // Two sheets that cross in a small loop over a third shape meet it twice within a hair, and in metres both places
  // become one vertex: at ten times the size they stay two.
  if (!BRepCheck_Analyzer(res).IsValid() || !meshes_whole(res))
  {
    HHist              larger_hist;
    const TopoDS_Shape larger = volumes_between(shapes.items, 10.0, larger_hist, why);
    if (!larger.IsNull() && BRepCheck_Analyzer(larger).IsValid() && meshes_whole(larger))
    {
      GProp_GProps before, after;
      BRepGProp::VolumeProperties(res, before, 1e-4);
      BRepGProp::VolumeProperties(larger, after, 1e-4);
      if (std::abs(after.Mass() - before.Mass()) <= 1e-3 * std::abs(before.Mass()))
        return make_result(shapes.items, larger, larger_hist.get());
    }
  }
  return make_result(shapes.items, res, hist.get());
}

static gp_Trsf trsf_of(rust::Slice<const double> m)
{
  if (m.size() != 12)
    fail_invalid("transform matrix must have 12 values (3x4 row-major)");
  for (double v : m)
    if (!std::isfinite(v))
      fail_invalid("transform matrix contains non-finite values");
  gp_Trsf t;
  t.SetValues(m[0], m[1], m[2], m[3], m[4], m[5], m[6], m[7], m[8], m[9], m[10], m[11]);
  return t;
}

namespace
{
// A mirror of a shape (its TShape T at location L): the mirrored copy of T,
// made once per T and mirror, at M·L·M⁻¹ (a rigid motion). The mirrored
// instances of a pattern then share one TShape like the pattern's own, so a
// boolean intersects one pair of congruent instances once (OCCT patch
// 0001).
struct MirrorCopy
{
  TopoDS_Shape              base; // T at the identity (keeps T alive)
  gp_Trsf                   m;
  TopoDS_Shape              copy;
  ShapeIMap                 subs;     // base's faces, edges, vertices, solids
  std::vector<TopoDS_Shape> mirrored; // their images in copy
};

bool same_trsf(const gp_Trsf& a, const gp_Trsf& b)
{
  for (int r = 1; r <= 3; ++r)
    for (int c = 1; c <= 4; ++c)
      if (std::abs(a.Value(r, c) - b.Value(r, c)) > 1e-12)
        return false;
  return true;
}

// A transformed copy that makes each surface the original's faces share once (OCCT's makes one per face: a mirrored
// copy's seam pieces of one surface no longer read as one face, c2-fan-blade-sweep's Mirror 3).
class SharedSurfaceTrsf : public BRepTools_TrsfModification
{
public:
  explicit SharedSurfaceTrsf(const gp_Trsf& t)
      : BRepTools_TrsfModification(t)
  {
  }

  bool NewSurface(const TopoDS_Face& F, occ::handle<Geom_Surface>& S, TopLoc_Location& L, double& Tol, bool& RevWires, bool& RevFace) override
  {
    if (!BRepTools_TrsfModification::NewSurface(F, S, L, Tol, RevWires, RevFace))
      return false;
    TopLoc_Location                  fl;
    const occ::handle<Geom_Surface>& orig = BRep_Tool::Surface(F, fl);
    for (const Made& x : myMade[orig.get()])
      if (x.loc.IsEqual(fl))
      {
        S = x.surface;
        return true;
      }
    myMade[orig.get()].push_back({fl, S, orig});
    return true;
  }

private:
  struct Made
  {
    TopLoc_Location           loc;
    occ::handle<Geom_Surface> surface;
    occ::handle<Geom_Surface> orig; // (kept alive: its address is the key)
  };
  std::unordered_map<const Geom_Surface*, std::vector<Made>> myMade;
};

class SharedSurfaceTransform : public BRepBuilderAPI_ModifyShape
{
public:
  SharedSurfaceTransform(const TopoDS_Shape& s, const gp_Trsf& t)
  {
    myModification = new SharedSurfaceTrsf(t);
    DoModif(s);
  }
};

std::shared_ptr<const MirrorCopy> mirror_copy(const TopoDS_Shape& base, const gp_Trsf& m)
{
  static std::mutex                                     mu;
  static std::vector<std::shared_ptr<const MirrorCopy>> cache;
  {
    const LockedSection locked_section_3220;
    std::lock_guard<std::mutex> g(mu);
    for (const auto& c : cache)
      if (c->base.IsEqual(base) && same_trsf(c->m, m))
        return c;
  }
  SharedSurfaceTransform tr(base, m);
  if (!tr.IsDone())
    fail_op("transform failed");
  auto c  = std::make_shared<MirrorCopy>();
  c->base = base;
  c->m    = m;
  c->copy = tr.Shape();
  for (TopAbs_ShapeEnum k : {TopAbs_SOLID, TopAbs_FACE, TopAbs_EDGE, TopAbs_VERTEX})
    TopExp::MapShapes(base, k, c->subs);
  for (int i = 1; i <= c->subs.Extent(); ++i)
    c->mirrored.push_back(tr.ModifiedShape(c->subs(i)));
  const LockedSection locked_section_3236;
  std::lock_guard<std::mutex> g(mu);
  if (cache.size() >= 16)
    cache.erase(cache.begin());
  cache.push_back(c);
  return c;
}

OpOut mirror_instance(const TopoDS_Shape& s, const gp_Trsf& m)
{
  const TopLoc_Location             l = s.Location();
  const std::shared_ptr<const MirrorCopy> c = mirror_copy(s.Located(TopLoc_Location()), m);
  const TopLoc_Location             k(m * l.Transformation() * m.Inverted());
  HHist                             hist = new BRepTools_History();
  for (TopAbs_ShapeEnum t : {TopAbs_SOLID, TopAbs_FACE, TopAbs_EDGE, TopAbs_VERTEX})
  {
    ShapeIMap subs;
    TopExp::MapShapes(s, t, subs);
    for (int i = 1; i <= subs.Extent(); ++i)
    {
      const TopoDS_Shape& x = subs(i);
      const int           j = c->subs.FindIndex(x.Located(l.Inverted() * x.Location()));
      if (j == 0)
        continue;
      TopoDS_Shape r = c->mirrored[(size_t)j - 1].Moved(k);
      if (x.Orientation() != c->subs(j).Orientation())
        r.Reverse();
      hist->AddModified(x, r);
    }
  }
  return make_result({s}, c->copy.Moved(k), hist.get());
}
} // namespace

OpOut op_transform(const OcShape& s, rust::Slice<const double> m, bool copy)
{
  require_non_null(s.shape, "shape");
  gp_Trsf t = trsf_of(m);
  if (has_mesh_faces(s.shape))
  {
    HHist              hist = new BRepTools_History();
    const TopoDS_Shape r    = transform_mesh(s.shape, t, *hist);
    return make_result({s.shape}, r, hist.get());
  }
  if (!copy && t.IsNegative() && std::abs(std::abs(t.ScaleFactor()) - 1.) <= TopLoc_Location::ScalePrec())
    return mirror_instance(s.shape, t);
  BRepBuilderAPI_Transform tr(s.shape, t, copy);
  if (!tr.IsDone())
    fail_op("transform failed");
  std::vector<TopoDS_Shape> args{s.shape};
  HHist                     hist = new BRepTools_History(to_list(args), tr);
  return make_result(args, tr.Shape(), hist.get());
}

namespace
{
// An affine map of a body bounded by planes and straight edges: planes stay planes and lines lines (Onshape's;
// BRepBuilderAPI_GTransform converts everything to B-splines first).
class AffinePlanar : public BRepTools_Modification
{
public:
  explicit AffinePlanar(const gp_GTrsf& g)
      : myG(g)
  {
    const gp_Mat& a = g.VectorialPart();
    for (int c = 1; c <= 3; ++c)
      myScale = std::max(myScale, gp_XYZ(a(1, c), a(2, c), a(3, c)).Modulus());
  }

  static bool applies(const TopoDS_Shape& s, const gp_GTrsf& g)
  {
    if (g.VectorialPart().Determinant() <= 0.0)
      return false;
    for (TopExp_Explorer x(s, TopAbs_FACE); x.More(); x.Next())
      if (plane_of(TopoDS::Face(x.Current())).IsNull())
        return false;
    for (TopExp_Explorer x(s, TopAbs_EDGE); x.More(); x.Next())
      if (line_of(TopoDS::Edge(x.Current())).IsNull())
        return false;
    return true;
  }

  bool NewSurface(const TopoDS_Face& F, occ::handle<Geom_Surface>& S, TopLoc_Location& L, double& Tol, bool& RevWires, bool& RevFace) override
  {
    S        = new Geom_Plane(new_plane(F));
    L        = TopLoc_Location();
    Tol      = BRep_Tool::Tolerance(F) * myScale;
    RevWires = false;
    RevFace  = false;
    return true;
  }

  bool NewCurve(const TopoDS_Edge& E, occ::handle<Geom_Curve>& C, TopLoc_Location& L, double& Tol) override
  {
    const gp_Lin l = new_line(E);
    C              = new Geom_Line(l);
    L              = TopLoc_Location();
    Tol            = BRep_Tool::Tolerance(E) * myScale;
    return true;
  }

  bool NewPoint(const TopoDS_Vertex& V, gp_Pnt& P, double& Tol) override
  {
    gp_XYZ p = BRep_Tool::Pnt(V).XYZ();
    myG.Transforms(p);
    P   = gp_Pnt(p);
    Tol = BRep_Tool::Tolerance(V) * myScale;
    return true;
  }

  bool NewCurve2d(const TopoDS_Edge& E, const TopoDS_Face& F, const TopoDS_Edge&, const TopoDS_Face&, occ::handle<Geom2d_Curve>& C, double& Tol) override
  {
    const gp_Ax3 a = new_plane(F);
    const gp_Lin l = new_line(E);
    double       u, v;
    ElSLib::Parameters(gp_Pln(a), l.Location(), u, v);
    const gp_XYZ d = l.Direction().XYZ();
    C              = new Geom2d_Line(gp_Pnt2d(u, v), gp_Dir2d(d.Dot(a.XDirection().XYZ()), d.Dot(a.YDirection().XYZ())));
    Tol            = BRep_Tool::Tolerance(E) * myScale;
    return true;
  }

  bool NewParameter(const TopoDS_Vertex& V, const TopoDS_Edge& E, double& P, double& Tol) override
  {
    P   = BRep_Tool::Parameter(V, E) * stretch(E);
    Tol = BRep_Tool::Tolerance(V) * myScale;
    return true;
  }

  GeomAbs_Shape Continuity(const TopoDS_Edge& E, const TopoDS_Face& F1, const TopoDS_Face& F2, const TopoDS_Edge&, const TopoDS_Face&, const TopoDS_Face&) override
  {
    return BRep_Tool::Continuity(E, F1, F2);
  }

private:
  static occ::handle<Geom_Plane> plane_of(const TopoDS_Face& f)
  {
    TopLoc_Location           l;
    occ::handle<Geom_Surface> s = BRep_Tool::Surface(f, l);
    if (auto t = occ::down_cast<Geom_RectangularTrimmedSurface>(s))
      s = t->BasisSurface();
    return occ::down_cast<Geom_Plane>(s);
  }

  static occ::handle<Geom_Line> line_of(const TopoDS_Edge& e)
  {
    TopLoc_Location         l;
    double                  f, g;
    occ::handle<Geom_Curve> c = BRep_Tool::Curve(e, l, f, g);
    if (auto t = occ::down_cast<Geom_TrimmedCurve>(c))
      c = t->BasisCurve();
    return occ::down_cast<Geom_Line>(c);
  }

  gp_XYZ map_vector(const gp_XYZ& d) const
  {
    gp_XYZ v = d;
    v.Multiply(myG.VectorialPart());
    return v;
  }

  gp_XYZ map_point(const gp_XYZ& p) const
  {
    gp_XYZ q = p;
    myG.Transforms(q);
    return q;
  }

  // The face's plane mapped: its origin and axes the images of the original's (the same handedness).
  gp_Ax3 new_plane(const TopoDS_Face& f) const
  {
    TopLoc_Location l;
    BRep_Tool::Surface(f, l);
    const gp_Ax3 a = plane_of(f)->Position().Transformed(l.Transformation());
    const gp_XYZ x = map_vector(a.XDirection().XYZ()), y = map_vector(a.YDirection().XYZ());
    gp_Ax3       n(gp_Pnt(map_point(a.Location().XYZ())), gp_Dir(x.Crossed(y)), gp_Dir(x));
    if (!a.Direct())
      n.ZReverse();
    return n;
  }

  // The edge's line mapped, its parameter t at the image of the original's point at t / stretch.
  gp_Lin new_line(const TopoDS_Edge& e) const
  {
    TopLoc_Location l;
    double          f, g;
    BRep_Tool::Curve(e, l, f, g);
    const gp_Lin a = line_of(e)->Lin().Transformed(l.Transformation());
    return gp_Lin(gp_Pnt(map_point(a.Location().XYZ())), gp_Dir(map_vector(a.Direction().XYZ())));
  }

  double stretch(const TopoDS_Edge& e) const
  {
    TopLoc_Location l;
    double          f, g;
    BRep_Tool::Curve(e, l, f, g);
    return map_vector(line_of(e)->Lin().Transformed(l.Transformation()).Direction().XYZ()).Modulus();
  }

  gp_GTrsf myG;
  double   myScale = 0.0;
};
} // namespace

OpOut op_gtransform(const OcShape& s, rust::Slice<const double> m)
{
  require_non_null(s.shape, "shape");
  if (m.size() != 12)
    fail_invalid("transform matrix must have 12 values (3x4 row-major)");
  gp_GTrsf g;
  for (int r = 0; r < 3; ++r)
  {
    for (int c = 0; c < 3; ++c)
      g.SetValue(r + 1, c + 1, m[r * 4 + c]);
    g.SetValue(r + 1, 4, m[r * 4 + 3]);
  }
  g.SetForm();
  if (has_mesh_faces(s.shape))
  {
    HHist              hist = new BRepTools_History();
    const TopoDS_Shape r    = gtransform_mesh(s.shape, g, *hist);
    return make_result({s.shape}, r, hist.get());
  }
  if (AffinePlanar::applies(s.shape, g))
  {
    BRepTools_Modifier md(s.shape, new AffinePlanar(g));
    if (md.IsDone())
    {
      HHist hist = new BRepTools_History();
      for (TopAbs_ShapeEnum k : {TopAbs_SOLID, TopAbs_FACE, TopAbs_EDGE, TopAbs_VERTEX})
      {
        ShapeIMap m;
        TopExp::MapShapes(s.shape, k, m);
        for (int i = 1; i <= m.Extent(); ++i)
        {
          TopoDS_Shape r = md.ModifiedShape(m(i));
          if (!r.IsNull() && !r.IsSame(m(i)) && r.ShapeType() == k)
            hist->AddModified(m(i), r);
        }
      }
      return make_result({s.shape}, md.ModifiedShape(s.shape), hist.get());
    }
  }
  BRepBuilderAPI_GTransform tr(s.shape, g, true);
  if (!tr.IsDone())
    fail_op("general transform failed");
  std::vector<TopoDS_Shape> args{s.shape};
  HHist                     hist = new BRepTools_History();
  for (TopAbs_ShapeEnum k : {TopAbs_SOLID, TopAbs_FACE, TopAbs_EDGE, TopAbs_VERTEX})
  {
    ShapeIMap m;
    TopExp::MapShapes(s.shape, k, m);
    for (int i = 1; i <= m.Extent(); ++i)
    {
      TopoDS_Shape r = tr.ModifiedShape(m(i));
      if (!r.IsNull() && !r.IsSame(m(i)) && r.ShapeType() == k)
        hist->AddModified(m(i), r);
    }
  }
  return make_result(args, tr.Shape(), hist.get());
}

namespace
{
// set_call_budget's: the CPU seconds a section may take (0: no limit).
thread_local double t_call_budget = 0;
// set_section_work's: the steps of work a section may take (0: no limit), and the last such section's.
thread_local uint64_t t_section_work = 0;
thread_local uint64_t t_last_section_work = 0;
} // namespace

double set_call_budget(double seconds)
{
  const double was = t_call_budget;
  t_call_budget    = seconds > 0 ? seconds : 0;
  return was;
}

uint64_t set_section_work(uint64_t steps)
{
  const uint64_t was = t_section_work;
  t_section_work     = steps;
  return was;
}

uint64_t last_section_work() { return t_last_section_work; }

namespace
{
// k::with_work's bounds, innermost last: each with the bound and the pairs setting it replaced.
struct RustWork
{
  WorkBudget  w;
  WorkBudget* outer;
  int         pairs;
};
thread_local std::vector<std::unique_ptr<RustWork>> t_rust_work;
} // namespace

// A work bound on this thread until work_end (k::with_work), its OCCT pairs serial; the pool's threads count too.
void work_begin(uint64_t steps)
{
  auto r     = std::make_unique<RustWork>();
  r->w.limit = steps;
  r->outer   = t_work;
  r->pairs   = noshape_bop_set_pairs_parallel_here(0);
  t_work     = &r->w;
  t_rust_work.push_back(std::move(r));
}

// The steps taken since the matching work_begin; the outer bound back.
uint64_t work_end()
{
  if (t_rust_work.empty())
    return 0;
  const std::unique_ptr<RustWork> r = std::move(t_rust_work.back());
  t_rust_work.pop_back();
  noshape_bop_set_pairs_parallel_here(r->pairs);
  t_work = r->outer;
  return r->w.used;
}

static OpOut op_section_unbudgeted(const OcShape& a, const OcShape& b, bool parallel = true)
{
  require_non_null(a.shape, "first shape");
  require_non_null(b.shape, "second shape");
  BRepAlgoAPI_Section sec(a.shape, b.shape, false);
  sec.Approximation(true);
  sec.ComputePCurveOn1(true);
  sec.ComputePCurveOn2(true);
  sec.SetRunParallel(parallel && bop_parallel());
  // Its inputs as they were if a budget stops it (see run_budgeted); stopped
  // through its progress indicator off Linux.
  sec.SetNonDestructive(true);
  build_cancellable(sec);
  if (sec.HasErrors() || !sec.IsDone())
    fail_op("section failed: " + algo_errors(sec));
  std::vector<TopoDS_Shape> args{a.shape, b.shape};
  HHist                     hist = new BRepTools_History(to_list(args), sec);
  return make_result(args, sec.Shape(), hist.get());
}

// Under set_call_budget's limit when one is set (the collision checks of
// std's editing logic: a section of two of a fuzz body's curved faces took
// up to 28 s, qa MIRROR-HANG-402).
OpOut op_section(const OcShape& a, const OcShape& b)
{
  // Under set_section_work's bound: serial (every step on this thread, counted), stopped once past it. The same
  // answer on a fast or a busy machine, unlike a CPU budget (core's DRAFT-NONDETERMINISTIC sweep).
  if (t_section_work > 0)
  {
    WorkBudget        w;
    WorkBudget* const outer = t_work;
    w.limit                 = t_section_work;
    t_work                  = &w;
    const int pairs         = noshape_bop_set_pairs_parallel_here(0);
    const auto restore      = [&] {
      noshape_bop_set_pairs_parallel_here(pairs);
      t_work              = outer;
      t_last_section_work = w.used;
    };
    OpOut out;
    try
    {
      out = op_section_unbudgeted(a, b, false);
    }
    catch (...)
    {
      restore();
      if (w.hit)
        fail_op("section took too much work");
      throw;
    }
    restore();
    if (w.hit)
      fail_op("section took too much work");
    return out;
  }
  if (t_call_budget <= 0)
    return op_section_unbudgeted(a, b);
  OpOut     out;
  const int r = run_budgeted(t_call_budget, [&] { out = op_section_unbudgeted(a, b); });
  if (r == 1)
    fail_op("section took too long");
  if (r == 2)
    fail_op("cancelled");
  return out;
}

std::unique_ptr<OcShape> section_plane(const OcShape& s, const PlaneF& plane)
{
  require_non_null(s.shape, "shape");
  BRepAlgoAPI_Section sec(s.shape, to_pln(plane), false);
  sec.Approximation(true);
  // (With pcurves OCCT checks each curve's tolerance on them, not by projecting points on a B-spline face, an Extrema
  // grid each: c2-surf-intro's Profile for Tail Fin 300 ms -> 24.)
  sec.ComputePCurveOn1(true);
  sec.ComputePCurveOn2(true);
  sec.SetRunParallel(bop_parallel());
  build_cancellable(sec);
  if (sec.HasErrors() || !sec.IsDone())
    fail_op("plane section failed: " + algo_errors(sec));
  return wrap(sec.Shape());
}

std::unique_ptr<OcShape> section_caps(const OcShape& s, const PlaneF& plane)
{
  require_non_null(s.shape, "shape");
  Bnd_Box b;
  BRepBndLib::Add(s.shape, b, false);
  if (b.IsVoid())
    fail_invalid("shape has no geometry");
  const double D  = std::sqrt(b.SquareExtent()) + 1.0;
  gp_Pln       pl = to_pln(plane);
  double       x0, y0, z0, x1, y1, z1;
  b.Get(x0, y0, z0, x1, y1, z1);
  gp_Pnt c(0.5 * (x0 + x1), 0.5 * (y0 + y1), 0.5 * (z0 + z1));
  // Center (u, v) of the box projected on the plane.
  gp_Vec       oc(pl.Location(), c);
  const double u = oc.Dot(gp_Vec(pl.XAxis().Direction()));
  const double v = oc.Dot(gp_Vec(pl.YAxis().Direction()));
  BRepBuilderAPI_MakeFace mf(pl, u - D, u + D, v - D, v + D);
  if (!mf.IsDone())
    fail_op("could not build section plane face");
  BRepAlgoAPI_Common com(s.shape, mf.Face());
  if (com.HasErrors() || !com.IsDone())
    fail_op("section caps failed: " + algo_errors(com));
  return wrap(com.Shape());
}

// Curves to project: every wire (including face boundaries) and every edge
// that is not part of a wire, so compounds of curves or faces are accepted
// (BRepProj_Projection itself only takes a single edge or wire).
static std::vector<TopoDS_Shape> projectable_curves(const TopoDS_Shape& s)
{
  std::vector<TopoDS_Shape> out;
  if (s.ShapeType() == TopAbs_EDGE || s.ShapeType() == TopAbs_WIRE)
  {
    out.push_back(s);
    return out;
  }
  for (TopExp_Explorer e(s, TopAbs_WIRE); e.More(); e.Next())
    out.push_back(e.Current());
  for (TopExp_Explorer e(s, TopAbs_EDGE, TopAbs_WIRE); e.More(); e.Next())
    out.push_back(e.Current());
  return out;
}

// `projected` (edges a projection made on `target`) where `target` is one face on a linear extrusion and an edge lies in
// a plane square to its direction: that edge on the exact section, the extrusion's curve projected into the plane
// (a B-spline's poles), between the same ends. OCCT's projection approximates it (c2-hunting-knife's Split 3: live's
// guide one cubic, ours a degree-5 curve 1-2 um off it, its parameters another).
static TopoDS_Shape exact_on_extrusion(const TopoDS_Shape& projected, const TopoDS_Shape& target)
{
  ShapeIMap faces;
  TopExp::MapShapes(target, TopAbs_FACE, faces);
  if (faces.Extent() != 1)
    return projected;
  TopLoc_Location                 loc;
  occ::handle<Geom_Surface>       s = BRep_Tool::Surface(TopoDS::Face(faces(1)), loc);
  if (const auto t = occ::down_cast<Geom_RectangularTrimmedSurface>(s); !t.IsNull())
    s = t->BasisSurface();
  const occ::handle<Geom_SurfaceOfLinearExtrusion> ex = occ::down_cast<Geom_SurfaceOfLinearExtrusion>(s);
  if (ex.IsNull())
    return projected;
  const gp_Trsf tr = loc.Transformation();
  const gp_Dir  dir = ex->Direction().Transformed(tr);
  occ::handle<Geom_Curve> basis = occ::down_cast<Geom_Curve>(ex->BasisCurve()->Transformed(tr));
  BRepTools_ReShape rs;
  bool              changed = false;
  for (TopExp_Explorer x(projected, TopAbs_EDGE); x.More(); x.Next())
  {
    const TopoDS_Edge e = TopoDS::Edge(x.Current());
    BRepAdaptor_Curve  c(e);
    const double       f = c.FirstParameter(), l = c.LastParameter();
    const gp_Pnt       a = c.Value(f), b = c.Value(l);
    const double       h = gp_Vec(a.XYZ()).Dot(gp_Vec(dir));
    const double       tol = std::max(1e-9, 1e-7 * a.Distance(b));
    bool               flat = true;
    for (int i = 1; i < 8 && flat; ++i)
      flat = std::abs(gp_Vec(c.Value(f + (l - f) * i / 8).XYZ()).Dot(gp_Vec(dir)) - h) <= tol;
    if (!flat || std::abs(gp_Vec(b.XYZ()).Dot(gp_Vec(dir)) - h) > tol)
      continue;
    const occ::handle<Geom_Plane> plane = new Geom_Plane(gp_Pnt(gp_Vec(dir).XYZ() * h), dir);
    const occ::handle<Geom_Curve> sec   = GeomProjLib::ProjectOnPlane(basis, plane, dir, true);
    if (sec.IsNull())
      continue;
    GeomAPI_ProjectPointOnCurve pa(a, sec), pb(b, sec);
    if (pa.NbPoints() == 0 || pb.NbPoints() == 0 || pa.LowerDistance() > 1e-6 * (1 + a.Distance(b)) || pb.LowerDistance() > 1e-6 * (1 + a.Distance(b)))
      continue;
    double u0 = pa.LowerDistanceParameter(), u1 = pb.LowerDistanceParameter();
    const bool reversed = u0 > u1;
    if (reversed)
      std::swap(u0, u1);
    BRepBuilderAPI_MakeEdge mk(sec, u0, u1);
    if (!mk.IsDone())
      continue;
    const TopoDS_Edge ne = mk.Edge();
    rs.Replace(e, ne.Oriented(reversed == (e.Orientation() == TopAbs_REVERSED) ? TopAbs_FORWARD : TopAbs_REVERSED));
    changed = true;
  }
  return changed ? rs.Apply(projected) : projected;
}

namespace {
// Edges joined into wires, a compound of them in `out` (nothing where there are none).
void as_wires(const occ::handle<NCollection_HSequence<TopoDS_Shape>>& edges, TopoDS_Shape& out)
{
  if (edges->IsEmpty())
    return;
  const occ::handle<NCollection_HSequence<TopoDS_Shape>> wires = ShapeAnalysis_FreeBounds::ConnectEdgesToWires(edges, Precision::Confusion(), true);
  if (wires.IsNull() || wires->IsEmpty())
    return;
  BRep_Builder    b;
  TopoDS_Compound w;
  b.MakeCompound(w);
  for (int i = 1; i <= wires->Length(); ++i)
    b.Add(w, wires->Value(i));
  out = w;
}

// The sweep plane (through `o`, normal `n`, the line along `t` over [lo, hi]) on one cylinder, cone or sphere face:
// the surfaces' own intersection (exact conics) cut where the sweep's ends cross it, each part inside the face; false
// where that isn't so (a part leaving the face or crossing its seam, a curve the reach doesn't bound): the section then.
// (OCCT's section of one cone face took 8.6 ms: a hex socket on a screw head, c2-config-parts-screws' Split 3.)
bool sweep_on_elementary(const TopoDS_Shape& target, const gp_Pnt& o, const gp_Dir& t, const gp_Dir& n, double lo, double hi, NCollection_HSequence<TopoDS_Shape>& edges)
{
  TopoDS_Face face;
  for (TopExp_Explorer x(target, TopAbs_FACE); x.More(); x.Next())
  {
    if (!face.IsNull())
      return false;
    face = TopoDS::Face(x.Current());
  }
  if (face.IsNull())
    return false;
  const BRepAdaptor_Surface sa(face, false);
  if (sa.GetType() != GeomAbs_Cylinder && sa.GetType() != GeomAbs_Cone && sa.GetType() != GeomAbs_Sphere)
    return false;
  const occ::handle<Geom_Surface> s = BRep_Tool::Surface(face);
  GeomAPI_IntSS                   ss(new Geom_Plane(gp_Ax3(o, n, t)), s, Precision::Confusion());
  if (!ss.IsDone())
    return false;
  const auto along = [&](const gp_Pnt& p) { return gp_Vec(o, p).Dot(gp_Vec(t)); };
  const auto within = [&](const gp_Pnt& p) {
    const double a = along(p);
    return a >= lo && a <= hi;
  };
  ShapeAnalysis_Surface   sas(s);
  BRepTopAdaptor_FClass2d inside(face, Precision::PConfusion());
  double                  u0f, u1f, v0f, v1f;
  BRepTools::UVBounds(face, u0f, u1f, v0f, v1f);
  for (int i = 1; i <= ss.NbLines(); ++i)
  {
    const occ::handle<Geom_Curve> c = ss.Line(i);
    const bool                    periodic = c->IsPeriodic();
    const double                  f = c->FirstParameter(), l = periodic ? f + c->Period() : c->LastParameter();
    const bool                    open[2] = {!periodic && Precision::IsInfinite(f), !periodic && Precision::IsInfinite(l)};
    std::vector<double>           us;
    for (double h : {lo, hi})
    {
      GeomAPI_IntCS cs(c, new Geom_Plane(gp_Ax3(o.Translated(gp_Vec(t) * h), t)));
      if (!cs.IsDone() || cs.NbSegments() > 0)
        return false;
      for (int k = 1; k <= cs.NbPoints(); ++k)
      {
        double a, b, u;
        cs.Parameters(k, a, b, u);
        us.push_back(periodic ? ElCLib::InPeriod(u, f, l) : u);
      }
    }
    std::sort(us.begin(), us.end());
    // (An unbounded end within the reach: a line along the sweep, the projection degenerate there.)
    if ((open[0] && within(c->Value(us.empty() ? 0.0 : us.front() - 1.0))) || (open[1] && !us.empty() && within(c->Value(us.back() + 1.0))))
      return false;
    if (!open[0])
      us.insert(us.begin(), f);
    if (!open[1])
      us.push_back(l);
    for (size_t k = 0; k + 1 < us.size(); ++k)
    {
      const double a = us[k], b = us[k + 1];
      if (b - a <= 1e-12 * (1 + std::abs(b)) || !within(c->Value(0.5 * (a + b))))
        continue;
      // (Wholly off the face (the cone's other nappe's branch): none; partly: the section.)
      constexpr int N = 16;
      int           in = 0, off = 0;
      double        last_u = 0;
      for (int j = 1; j < N; ++j)
      {
        const gp_Pnt p  = c->Value(a + (b - a) * j / N);
        gp_Pnt2d     uv = sas.ValueOfUV(p, Precision::Confusion());
        if (sas.Gap() > 1e-7)
          return false;
        if (s->IsUPeriodic())
          uv.SetX(ElCLib::InPeriod(uv.X(), u0f, u0f + s->UPeriod()));
        const TopAbs_State st = inside.Perform(uv);
        (st == TopAbs_IN ? in : off) += 1;
        if (st == TopAbs_ON || (in > 1 && std::abs(uv.X() - last_u) > 1.0))
          return false;
        last_u = uv.X();
      }
      if (in == 0)
        continue;
      if (off > 0)
        return false;
      BRepBuilderAPI_MakeEdge me(c, a, b);
      if (!me.IsDone())
        return false;
      edges.Append(me.Edge());
    }
  }
  return true;
}

// A straight edge projected along `d`: the target's section by the plane through it along `d` (parametrized as
// BRepProj_Projection's sweep of it: X along the line, Y along `d`) where it lies within the line's reach, as
// BRepProj's, whose sweep's edges then lie off the target (their tests against a B-spline face were most of
// c2-hunting-knife's 160 ms a projection). Nothing where the plane or the line's reach misses the target's box (an
// empty section); `false` where it doesn't apply.
bool project_line_along(const TopoDS_Shape& item, const TopoDS_Shape& target, const gp_Dir& d, TopoDS_Shape& out)
{
  out.Nullify();
  TopoDS_Edge e;
  for (TopExp_Explorer x(item, TopAbs_EDGE); x.More(); x.Next())
  {
    if (!e.IsNull())
      return false;
    e = TopoDS::Edge(x.Current());
  }
  if (e.IsNull())
    return false;
  const BRepAdaptor_Curve c(e);
  if (c.GetType() != GeomAbs_Line)
    return false;
  const gp_Dir t = c.Line().Direction();
  if (t.IsParallel(d, 1e-9))
    return false;
  const gp_Pnt o = c.Value(c.FirstParameter());
  const double s1 = gp_Vec(o, c.Value(c.LastParameter())).Dot(gp_Vec(t));
  const gp_Dir n  = gp_Vec(t).Crossed(gp_Vec(d));
  Bnd_Box      box;
  BRepBndLib::Add(target, box);
  if (box.IsVoid())
    return false;
  double x0, y0, z0, x1, y1, z1;
  box.Get(x0, y0, z0, x1, y1, z1);
  const double big = std::numeric_limits<double>::max();
  double       along[2] = {big, -big}, off[2] = {big, -big};
  for (int k = 0; k < 8; ++k)
  {
    const gp_Vec v(o, gp_Pnt((k & 1) ? x1 : x0, (k & 2) ? y1 : y0, (k & 4) ? z1 : z0));
    along[0] = std::min(along[0], v.Dot(gp_Vec(t))), along[1] = std::max(along[1], v.Dot(gp_Vec(t)));
    off[0] = std::min(off[0], v.Dot(gp_Vec(n))), off[1] = std::max(off[1], v.Dot(gp_Vec(n)));
  }
  const double lo = std::min(0.0, s1), hi = std::max(0.0, s1);
  if (off[0] > 0 || off[1] < 0 || along[0] > hi || along[1] < lo)
    return true;
  if (occ::handle<NCollection_HSequence<TopoDS_Shape>> own = new NCollection_HSequence<TopoDS_Shape>; sweep_on_elementary(target, o, t, n, lo, hi, *own))
  {
    as_wires(own, out);
    return true;
  }
  // (Faces only, as BRepProj gives its section.)
  TopoDS_Shape faces = target;
  if (target.ShapeType() == TopAbs_COMPOUND)
  {
    BRep_Builder    b;
    TopoDS_Compound f;
    b.MakeCompound(f);
    for (TopExp_Explorer x(target, TopAbs_FACE); x.More(); x.Next())
      b.Add(f, x.Current());
    faces = f;
  }
  else if (target.ShapeType() != TopAbs_FACE && target.ShapeType() != TopAbs_SHELL && target.ShapeType() != TopAbs_SOLID && target.ShapeType() != TopAbs_COMPSOLID)
    return false;
  BRepAlgoAPI_Section sec(faces, gp_Pln(gp_Ax3(o, n, t)), false);
  sec.Approximation(true);
  sec.ComputePCurveOn1(true);
  sec.ComputePCurveOn2(true);
  sec.Build();
  if (!sec.IsDone())
    return true;
  // (The plane's section edges within the line's reach, the sweep's; one past it cut at its ends, as BRepProj's.)
  occ::handle<NCollection_HSequence<TopoDS_Shape>> edges = new NCollection_HSequence<TopoDS_Shape>;
  for (TopExp_Explorer x(sec.Shape(), TopAbs_EDGE); x.More(); x.Next())
  {
    Bnd_Box eb;
    BRepBndLib::Add(x.Current(), eb);
    double a0, b0, c0, a1, b1, c1;
    eb.Get(a0, b0, c0, a1, b1, c1);
    double reach[2] = {big, -big};
    for (int k = 0; k < 8; ++k)
    {
      const double at = gp_Vec(o, gp_Pnt((k & 1) ? a1 : a0, (k & 2) ? b1 : b0, (k & 4) ? c1 : c0)).Dot(gp_Vec(t));
      reach[0] = std::min(reach[0], at), reach[1] = std::max(reach[1], at);
    }
    if (reach[0] > hi || reach[1] < lo)
      continue;
    if (reach[0] > lo && reach[1] < hi)
    {
      edges->Append(x.Current());
      continue;
    }
    // (Past the line's reach (a hex socket's short line over a screw head's whole cone: BRepProj took 20-35 ms a
    // line): the edge's parts within it, cut where the sweep's ends cross it.)
    const TopoDS_Edge& se = TopoDS::Edge(x.Current());
    double             f, l;
    const occ::handle<Geom_Curve> g = BRep_Tool::Curve(se, f, l);
    TopoDS_Face        face;
    if (g.IsNull() || !sec.HasAncestorFaceOn1(se, face))
      return false;
    double                              pf, pl;
    const occ::handle<Geom2d_Curve>     pc = BRep_Tool::CurveOnSurface(se, face, pf, pl);
    if (pc.IsNull() || std::abs(pf - f) > 1e-9 || std::abs(pl - l) > 1e-9)
      return false;
    const auto along_at = [&](double u) { return gp_Vec(o, g->Value(u)).Dot(gp_Vec(t)); };
    constexpr int       N = 64;
    std::vector<double> cuts{f};
    for (int k = 1; k <= N; ++k)
    {
      double u0 = f + (l - f) * (k - 1) / N, u1 = f + (l - f) * k / N;
      for (double h : {lo, hi})
      {
        double a0 = along_at(u0) - h, a1 = along_at(u1) - h;
        if ((a0 < 0) == (a1 < 0))
          continue;
        double v0 = u0, v1 = u1;
        for (int i = 0; i < 60 && v1 - v0 > 1e-15 * (1 + std::abs(v1)); ++i)
        {
          const double m = 0.5 * (v0 + v1);
          ((along_at(m) - h < 0) == (a0 < 0) ? v0 : v1) = m;
        }
        cuts.push_back(0.5 * (v0 + v1));
      }
    }
    cuts.push_back(l);
    std::sort(cuts.begin(), cuts.end());
    BRep_Builder bb;
    for (size_t i = 0; i + 1 < cuts.size(); ++i)
    {
      const double u0 = cuts[i], u1 = cuts[i + 1], mid = along_at(0.5 * (u0 + u1));
      if (u1 - u0 <= 1e-12 * (1 + std::abs(l - f)) || mid < lo || mid > hi)
        continue;
      BRepBuilderAPI_MakeEdge me(g, u0, u1);
      if (!me.IsDone())
        return false;
      TopoDS_Edge ne = me.Edge();
      bb.UpdateEdge(ne, pc, face, BRep_Tool::Tolerance(se));
      bb.Range(ne, face, u0, u1);
      edges->Append(ne);
    }
  }
  as_wires(edges, out);
  return true;
}
} // namespace

namespace {
// A projection's sliver where it meets the target's boundary at a tangent: two short edges sharing both ends, one of
// them on a boundary edge (c2-surf-workshop-britatap's Touch screen split: the line's section stopped 0.12 mm short of
// the face's corner where its top circle touches the section's plane, the gap closed by a short line and an arc of
// that circle). The arc dropped and the line joined to the curve: one edge to the corner, as live's.
TopoDS_Shape without_tangent_slivers(const TopoDS_Shape& r, const TopoDS_Shape& target)
{
  std::vector<TopoDS_Edge> es;
  for (TopExp_Explorer x(r, TopAbs_EDGE); x.More(); x.Next())
    es.push_back(TopoDS::Edge(x.Current()));
  if (es.size() < 3)
    return r;
  std::vector<double> len(es.size());
  double              total = 0;
  for (size_t i = 0; i < es.size(); ++i)
  {
    if (BRep_Tool::Degenerated(es[i]))
      return r;
    len[i] = GCPnts_AbscissaPoint::Length(BRepAdaptor_Curve(es[i]));
    total += len[i];
  }
  const auto ends = [](const TopoDS_Edge& e, gp_Pnt& a, gp_Pnt& b) {
    TopoDS_Vertex v0, v1;
    TopExp::Vertices(e, v0, v1);
    if (v0.IsNull() || v1.IsNull())
      return false;
    a = BRep_Tool::Pnt(v0), b = BRep_Tool::Pnt(v1);
    return true;
  };
  const auto on_boundary = [&](const TopoDS_Edge& e) {
    const BRepAdaptor_Curve c(e);
    for (TopExp_Explorer x(target, TopAbs_EDGE); x.More(); x.Next())
    {
      double                        f, l;
      const occ::handle<Geom_Curve> bc = BRep_Tool::Curve(TopoDS::Edge(x.Current()), f, l);
      if (bc.IsNull())
        continue;
      bool all = true;
      for (int k = 0; k <= 4 && all; ++k)
      {
        gp_Pnt proj;
        double at;
        all = ShapeAnalysis_Curve().Project(bc, c.Value(c.FirstParameter() + (c.LastParameter() - c.FirstParameter()) * k / 4), 1e-9, proj, at, f, l, false) <= 1e-7;
      }
      if (all)
        return true;
    }
    return false;
  };
  constexpr double gap = 1e-6;
  size_t           drop = es.size();
  for (size_t i = 0; i < es.size() && drop == es.size(); ++i)
    for (size_t j = 0; j < es.size() && drop == es.size(); ++j)
    {
      gp_Pnt a0, a1, b0, b1;
      if (i == j || len[i] > 0.01 * total || len[j] > 0.01 * total || !ends(es[i], a0, a1) || !ends(es[j], b0, b1))
        continue;
      const bool same = (a0.Distance(b0) <= gap && a1.Distance(b1) <= gap) || (a0.Distance(b1) <= gap && a1.Distance(b0) <= gap);
      if (same && a0.Distance(a1) > gap && on_boundary(es[j]) && !on_boundary(es[i]))
        drop = j;
    }
  if (drop == es.size())
    return r;
  occ::handle<NCollection_HSequence<TopoDS_Shape>> kept = new NCollection_HSequence<TopoDS_Shape>;
  for (size_t i = 0; i < es.size(); ++i)
    if (i != drop)
      kept->Append(es[i]);
  const occ::handle<NCollection_HSequence<TopoDS_Shape>> wires = ShapeAnalysis_FreeBounds::ConnectEdgesToWires(kept, gap, false);
  if (wires.IsNull() || wires->IsEmpty())
    return r;
  BRep_Builder    b;
  TopoDS_Compound out;
  b.MakeCompound(out);
  for (int i = 1; i <= wires->Length(); ++i)
  {
    const TopoDS_Wire w = TopoDS::Wire(wires->Value(i));
    int               n = 0;
    for (TopExp_Explorer x(w, TopAbs_EDGE); x.More(); x.Next())
      ++n;
    if (n == 1)
    {
      for (TopExp_Explorer x(w, TopAbs_EDGE); x.More(); x.Next())
        b.Add(out, x.Current());
      continue;
    }
    const TopoDS_Edge one = BRepAlgo::ConcatenateWireC0(w);
    if (one.IsNull())
      return r;
    b.Add(out, one);
  }
  return out;
}
} // namespace

std::unique_ptr<OcShape> concat_edges(const OcShapeList& edges)
{
  BRep_Builder b;
  TopoDS_Wire  w;
  b.MakeWire(w);
  int n = 0;
  for (const TopoDS_Shape& e : edges.items)
  {
    b.Add(w, as_edge(e, "edge"));
    ++n;
  }
  if (n == 0)
    fail_invalid("concat_edges: no edges");
  if (n == 1)
    return wrap(edges.items.front());
  const TopoDS_Edge one = BRepAlgo::ConcatenateWireC0(w);
  if (one.IsNull())
    fail_op("concat_edges: the edges don't chain");
  return wrap(one);
}

std::unique_ptr<OcShape> project_along(const OcShape& curves, const OcShape& target, P3 dir)
{
  require_non_null(curves.shape, "curves");
  require_non_null(target.shape, "target");
  const gp_Dir              d     = to_dir(dir, "projection direction");
  if (std::getenv("NOSHAPE_DUMP_OPS") != nullptr)
  {
    std::ostringstream p;
    p.precision(17);
    p << "project_along dir " << d.X() << " " << d.Y() << " " << d.Z();
    dump_op("project_along", compound_of({curves.shape, target.shape}), {}, p.str());
  }
  std::vector<TopoDS_Shape> items = projectable_curves(curves.shape);
  if (items.empty())
    fail_invalid("nothing to project: the curves contain no edges");
  std::vector<TopoDS_Shape> results;
  const bool occt_only = std::getenv("NOSHAPE_PROJECT_OCCT") != nullptr;
  for (const auto& c : items)
  {
    TopoDS_Shape r;
    if (occt_only || !project_line_along(c, target.shape, d, r))
    {
      BRepProj_Projection pr(c, target.shape, d);
      if (!pr.IsDone())
        continue;
      r = pr.Shape();
    }
    if (!r.IsNull())
      results.push_back(exact_on_extrusion(without_tangent_slivers(r, target.shape), target.shape));
  }
  if (results.empty())
    fail_op("projection failed (curves do not project onto the target)");
  return wrap(results.size() == 1 ? results[0] : compound_of(results));
}

std::unique_ptr<OcShape> project_normal(const OcShape& curves, const OcShape& target)
{
  require_non_null(curves.shape, "curves");
  require_non_null(target.shape, "target");
  std::vector<TopoDS_Shape> items = projectable_curves(curves.shape);
  if (items.empty())
    fail_invalid("nothing to project: the curves contain no edges");
  BRepOffsetAPI_NormalProjection np(target.shape);
  for (const auto& c : items)
    np.Add(c);
  np.Build();
  if (!np.IsDone())
    fail_op("normal projection failed");
  return wrap(np.Shape());
}

} // namespace noshape

namespace noshape {
const std::atomic<bool>* thread_cancel_flag()
{
  return t_cancel;
}
} // namespace noshape
